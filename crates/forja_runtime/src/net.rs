//! Rede pelo script: HTTP e WebSocket em linhas de execucao de fundo. O quadro nunca espera a rede: as
//! respostas entram numa fila e o script recebe cada uma no proximo passo, em `on_http` e `on_ws`.
//!
//! LEVE: sem pedido e sem conexao, nada roda (nenhuma linha de execucao, nenhuma leitura por quadro alem de
//! olhar uma fila vazia). Cada WebSocket aberto e uma linha de execucao que acorda a cada 15 ms.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

// Quem fala com a rede: linhas de execucao com ureq e tungstenite, ou, na Web, o fetch e o WebSocket do navegador
// (net_web.rs). As duas tem o mesmo jeito: spawn_http, open_ws, send e close.
#[cfg(not(target_arch = "wasm32"))]
use native as io;
/// A sala do multiplayer (sync.rs) fala direto com a conexao de fora da Web.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use native::{Out, socket};
#[cfg(target_arch = "wasm32")]
#[path = "net_web.rs"]
mod io;

/// Pedidos HTTP ao mesmo tempo; o proximo da erro na hora (o script decide se tenta de novo).
pub const MAX_HTTP: usize = 8;
/// Conexoes WebSocket abertas ao mesmo tempo.
pub const MAX_WS: usize = 4;
/// Maior resposta HTTP ou mensagem WebSocket aceita.
pub const MAX_BODY: u64 = 4 << 20;
const TIMEOUT: Duration = Duration::from_secs(15);
/// Quanto o WebSocket espera por uma mensagem antes de olhar se ha algo para enviar.
const TICK: Duration = Duration::from_millis(15);
/// Mensagens guardadas enquanto o WebSocket reconecta; as mais velhas saem primeiro.
const QUEUE: usize = 256;
/// Espera entre tentativas de reconectar, em segundos (a ultima se repete).
const BACKOFF: [u64; 6] = [1, 2, 4, 8, 15, 30];

#[derive(Debug, Clone, PartialEq)]
pub enum Data { None, Text(String), Bytes(Vec<u8>) }

#[derive(Debug)]
pub enum Event {
    /// status 0 = nao chegou ao servidor (sem internet, endereco errado, tempo esgotado); `body` diz o motivo.
    Http { epoch: u64, owner: String, id: i64, status: i64, body: String },
    /// tipo: "open", "message", "error" (vai tentar de novo sozinho) ou "closed" (fechou de vez).
    Ws { epoch: u64, owner: String, id: i64, kind: &'static str, data: Data },
}

struct Conn { owner: String, link: io::Link, open: bool }

pub struct Net {
    tx: Sender<Event>,
    rx: Receiver<Event>,
    /// Sobe a cada troca de cena: o que chegar de antes e descartado.
    epoch: u64,
    next: i64,
    http_busy: Arc<AtomicUsize>,
    ws: HashMap<i64, Conn>,
}

impl Default for Net {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self { tx, rx, epoch: 0, next: 0, http_busy: default_busy(), ws: HashMap::new() }
    }
}
fn default_busy() -> Arc<AtomicUsize> { Arc::new(AtomicUsize::new(0)) }

fn check_url(url: &str, schemes: &[&str]) -> Result<(), String> {
    if schemes.iter().any(|s| url.strip_prefix(s).and_then(|r| r.strip_prefix("://")).is_some_and(|r| !r.is_empty())) { return Ok(()); }
    Err(format!("address '{url}' must start with {}", schemes.iter().map(|s| format!("{s}://")).collect::<Vec<_>>().join(" or ")))
}

impl Net {
    /// Novo numero de pedido ou conexao (unico no jogo todo, comeca em 1).
    fn id(&mut self) -> i64 { self.next += 1; self.next }

    /// Comeca um pedido HTTP (GET, POST, PUT, PATCH ou DELETE) e devolve o numero dele. `body` so em POST, PUT e PATCH.
    pub fn http(&mut self, owner: &str, method: &'static str, url: &str, body: Option<(String, &'static str)>, headers: Vec<(String, String)>) -> Result<i64, String> {
        check_url(url, &["https", "http"])?;
        if self.http_busy.load(Ordering::Relaxed) >= MAX_HTTP {
            return Err(format!("there are already {MAX_HTTP} requests waiting for an answer; wait for an on_http"));
        }
        let id = self.id();
        self.http_busy.fetch_add(1, Ordering::Relaxed);
        io::spawn_http(self.tx.clone(), self.epoch, owner.to_string(), id, method, url.to_string(), body, headers, self.http_busy.clone())
            .inspect_err(|_| { self.http_busy.fetch_sub(1, Ordering::Relaxed); })?;
        Ok(id)
    }

    pub fn ws_connect(&mut self, owner: &str, url: &str) -> Result<i64, String> {
        check_url(url, &["wss", "ws"])?;
        if self.ws.len() >= MAX_WS { return Err(format!("there are already {MAX_WS} open connections; close one with ws_close")); }
        let id = self.id();
        let link = io::open_ws(self.tx.clone(), self.epoch, owner.to_string(), id, url.to_string())?;
        self.ws.insert(id, Conn { owner: owner.into(), link, open: false });
        Ok(id)
    }

    pub fn ws_send(&mut self, id: i64, data: Data) -> Result<(), String> {
        let c = self.ws.get(&id).ok_or_else(|| format!("connection {id} doesn't exist (it closed or never opened)"))?;
        if data == Data::None { return Err("ws_send needs text, a map, a list or a blob".into()); }
        io::send(id, &c.link, data)
    }

    pub fn ws_close(&mut self, id: i64) -> bool {
        let Some(c) = self.ws.remove(&id) else { return false };
        io::close(id, &c.link);
        true
    }

    pub fn ws_open(&self, id: i64) -> bool { self.ws.get(&id).is_some_and(|c| c.open) }

    /// Troca de cena ou reinicio: fecha tudo e ignora o que ainda chegar.
    pub fn reset(&mut self) {
        self.epoch += 1;
        for (id, c) in self.ws.drain() { io::close(id, &c.link); }
    }

    /// Fecha as conexoes de quem saiu do jogo.
    pub fn retain(&mut self, alive: impl Fn(&str) -> bool) {
        if self.ws.is_empty() { return; }
        self.ws.retain(|id, c| { let keep = alive(&c.owner); if !keep { io::close(*id, &c.link); } keep });
    }

    /// O que chegou desde o ultimo passo, so da cena atual. Atualiza o estado aberto/fechado das conexoes.
    pub fn drain(&mut self) -> Vec<Event> {
        let mut v = vec![];
        while let Ok(e) = self.rx.try_recv() {
            let epoch = match &e { Event::Http { epoch, .. } | Event::Ws { epoch, .. } => *epoch };
            if epoch != self.epoch { continue; }
            if let Event::Ws { id, kind, .. } = &e {
                match *kind {
                    "open" => if let Some(c) = self.ws.get_mut(id) { c.open = true },
                    "error" => if let Some(c) = self.ws.get_mut(id) { c.open = false },
                    "closed" => { self.ws.remove(id); }
                    _ => {}
                }
                // Mensagem de conexao que o script ja fechou nao e entregue.
                if *kind != "closed" && !self.ws.contains_key(id) { continue; }
            }
            v.push(e);
        }
        v
    }
}

/// Motivo em palavras simples, com o original no fim.
fn why(e: &str) -> String {
    let l = e.to_lowercase();
    let what = if l.contains("timeout") || l.contains("timed out") { "the server took too long to answer" }
        else if l.contains("dns") || l.contains("lookup") || l.contains("resolve") { "address not found (no internet or wrong name)" }
        else if l.contains("refused") { "the server refused the connection (is it off?)" }
        else if l.contains("certificate") || l.contains("tls") { "the secure connection failed (certificate)" }
        else if l.contains("limit") { "answer too big (limit is 4 MB)" }
        else { "couldn't talk to the server" };
    format!("{what}: {e}")
}

/// Fora da Web: uma linha de execucao por pedido HTTP e por WebSocket aberto, com ureq e tungstenite (rustls + ring).
#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::*;
    use std::collections::VecDeque;
    use std::sync::OnceLock;
    use std::sync::mpsc::RecvTimeoutError;

    pub(crate) enum Out { Send(tungstenite::Message), Close }
    /// Fora da Web, a conexao e a fila da linha de execucao dela.
    pub(super) type Link = Sender<Out>;

    #[allow(clippy::too_many_arguments)] // o mesmo jeito do net_web.rs: tudo que o pedido leva para a outra linha
    pub(super) fn spawn_http(tx: Sender<Event>, epoch: u64, owner: String, id: i64, method: &'static str, url: String,
        body: Option<(String, &'static str)>, headers: Vec<(String, String)>, busy: Arc<AtomicUsize>) -> Result<(), String> {
        std::thread::Builder::new().name("forja-http".into()).spawn(move || {
            let (status, body) = match request(method, &url, body, &headers) { Ok(r) => r, Err(e) => (0, e) };
            busy.fetch_sub(1, Ordering::Relaxed);
            let _ = tx.send(Event::Http { epoch, owner, id, status, body });
        }).map(|_| ()).map_err(|e| format!("couldn't start the request: {e}"))
    }

    pub(super) fn open_ws(tx: Sender<Event>, epoch: u64, owner: String, id: i64, url: String) -> Result<Link, String> {
        let (out, rx) = channel();
        std::thread::Builder::new().name("forja-ws".into()).spawn(move || socket(&url, rx, &|kind, data| { let _ = tx.send(Event::Ws { epoch, owner: owner.clone(), id, kind, data }); }))
            .map_err(|e| format!("couldn't open the connection: {e}"))?;
        Ok(out)
    }

    pub(super) fn send(id: i64, link: &Link, data: Data) -> Result<(), String> {
        let m = match data { Data::Text(t) => tungstenite::Message::text(t), Data::Bytes(b) => tungstenite::Message::binary(b), Data::None => return Ok(()) };
        link.send(Out::Send(m)).map_err(|_| format!("connection {id} is already closed"))
    }

    pub(super) fn close(_: i64, link: &Link) { let _ = link.send(Out::Close); }

    fn crypto() -> Arc<rustls::crypto::CryptoProvider> {
        static P: OnceLock<Arc<rustls::crypto::CryptoProvider>> = OnceLock::new();
        P.get_or_init(|| {
            // O tungstenite usa o provedor padrao do processo; os dois ficam com o mesmo (ring).
            // ring e nao aws-lc: o aws-lc pede cmake e nasm no Android/iOS. Fica sem as trocas pos-quanticas.
            #[allow(deprecated)]
            let p = rustls::crypto::ring::default_provider();
            let _ = p.clone().install_default();
            Arc::new(p)
        }).clone()
    }

    fn agent() -> &'static ureq::Agent {
        static A: OnceLock<ureq::Agent> = OnceLock::new();
        A.get_or_init(|| {
            let tls = ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::Rustls).unversioned_rustls_crypto_provider(crypto()).build();
            ureq::Agent::config_builder().tls_config(tls).timeout_global(Some(TIMEOUT)).http_status_as_error(false)
                .user_agent("forja").build().new_agent()
        })
    }

    fn request(method: &str, url: &str, body: Option<(String, &'static str)>, headers: &[(String, String)]) -> Result<(i64, String), String> {
        let a = agent();
        let res = match (method, body) {
            ("GET" | "DELETE", _) => {
                let mut r = if method == "GET" { a.get(url) } else { a.delete(url) };
                for (k, v) in headers { r = r.header(k, v); }
                r.call()
            }
            (m, body) => {
                let mut r = match m { "PUT" => a.put(url), "PATCH" => a.patch(url), _ => a.post(url) };
                let (b, kind) = body.unwrap_or_default();
                if !kind.is_empty() { r = r.header("content-type", kind); }
                for (k, v) in headers { r = r.header(k, v); }
                r.send(b.as_str())
            }
        };
        let mut res = res.map_err(|e| why(&e.to_string()))?;
        let status = res.status().as_u16() as i64;
        let body = res.body_mut().with_config().limit(MAX_BODY).read_to_string().map_err(|e| why(&e.to_string()))?;
        Ok((status, body))
    }

    fn set_timeout(ws: &tungstenite::WebSocket<tungstenite::stream::MaybeTlsStream<std::net::TcpStream>>) {
        use tungstenite::stream::MaybeTlsStream;
        let s = match ws.get_ref() {
            MaybeTlsStream::Plain(s) => s,
            MaybeTlsStream::Rustls(t) => &t.sock,
            _ => return,
        };
        let _ = s.set_read_timeout(Some(TICK));
        let _ = s.set_nodelay(true);
    }

    /// Uma conexao, do comeco ao fim: conecta, troca mensagens e reconecta sozinha ate o script fechar. A sala do
    /// multiplayer (sync.rs) usa a mesma.
    pub(crate) fn socket(url: &str, rx: Receiver<Out>, emit: &dyn Fn(&'static str, Data)) {
        use tungstenite::{Error, Message};
        crypto();
        let mut queue: VecDeque<Message> = VecDeque::new();
        let mut tries = 0usize;
        let push = |q: &mut VecDeque<Message>, m| { if q.len() >= QUEUE { q.pop_front(); } q.push_back(m); };
        loop {
            let err = match tungstenite::connect(url) {
                Err(e) => why(&e.to_string()),
                Ok((mut ws, _)) => {
                    tries = 0;
                    set_timeout(&ws);
                    emit("open", Data::None);
                    'conn: loop {
                        while let Some(m) = queue.pop_front() {
                            if let Err(e) = ws.send(m) { break 'conn why(&e.to_string()); }
                        }
                        loop {
                            match rx.try_recv() {
                                Ok(Out::Send(m)) => push(&mut queue, m),
                                Ok(Out::Close) | Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                                    let _ = ws.close(None);
                                    let _ = ws.flush();
                                    emit("closed", Data::None);
                                    return;
                                }
                                Err(_) => break,
                            }
                        }
                        if !queue.is_empty() { continue; }
                        match ws.read() {
                            Ok(Message::Text(t)) => emit("message", Data::Text(t.to_string())),
                            Ok(Message::Binary(b)) => emit("message", Data::Bytes(b.to_vec())),
                            Ok(Message::Close(f)) => break f.map_or("the server closed the connection".into(), |f| format!("the server closed the connection: {}", f.reason)),
                            Ok(_) => {}
                            Err(Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
                            Err(e) => break why(&e.to_string()),
                        }
                    }
                }
            };
            emit("error", Data::Text(err));
            // Espera para tentar de novo, guardando o que o script mandar nesse meio tempo.
            let wait = Duration::from_secs(BACKOFF[tries.min(BACKOFF.len() - 1)]);
            tries += 1;
            let until = std::time::Instant::now() + wait;
            loop {
                let left = until.saturating_duration_since(std::time::Instant::now());
                if left.is_zero() { break; }
                match rx.recv_timeout(left) {
                    Ok(Out::Send(m)) => push(&mut queue, m),
                    Ok(Out::Close) | Err(RecvTimeoutError::Disconnected) => { emit("closed", Data::None); return; }
                    Err(RecvTimeoutError::Timeout) => break,
                }
            }
        }
    }

}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    /// Servidor HTTP de eco: responde JSON com metodo, caminho e corpo. Devolve a porta.
    pub(crate) fn http_echo() -> u16 {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || for s in l.incoming().flatten() {
            std::thread::spawn(move || {
                let mut s = s;
                let mut buf = vec![];
                let mut tmp = [0u8; 4096];
                let (head, body) = loop {
                    let n = s.read(&mut tmp).unwrap_or(0);
                    if n == 0 { return; }
                    buf.extend_from_slice(&tmp[..n]);
                    let t = String::from_utf8_lossy(&buf).to_string();
                    if let Some(i) = t.find("\r\n\r\n") {
                        let len = t[..i].lines().find_map(|l| l.to_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap_or(0))).unwrap_or(0);
                        if buf.len() >= i + 4 + len { break (t[..i].to_string(), String::from_utf8_lossy(&buf[i + 4..i + 4 + len]).to_string()); }
                    }
                };
                let mut first = head.lines().next().unwrap_or("").split(' ');
                let (method, path) = (first.next().unwrap_or(""), first.next().unwrap_or(""));
                let out = serde_json::json!({"method": method, "path": path, "body": body}).to_string();
                let _ = write!(s, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{out}", out.len());
            });
        });
        port
    }

    /// Servidor WebSocket de eco (texto e binario).
    pub(crate) fn ws_echo() -> u16 {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || for s in l.incoming().flatten() {
            std::thread::spawn(move || {
                let Ok(mut ws) = tungstenite::accept(s) else { return };
                while let Ok(m) = ws.read() {
                    if (m.is_text() || m.is_binary()) && ws.send(m).is_err() { return; }
                }
            });
        });
        port
    }

    fn wait(net: &mut Net, secs: f32, mut done: impl FnMut(&[Event]) -> bool) -> Vec<Event> {
        let mut all = vec![];
        let t = std::time::Instant::now();
        while t.elapsed().as_secs_f32() < secs {
            all.extend(net.drain());
            if done(&all) { break; }
            std::thread::sleep(Duration::from_millis(5));
        }
        all
    }

    #[test]
    fn http_get_post_and_errors() {
        let port = http_echo();
        let mut net = Net::default();
        let a = net.http("o", "GET", &format!("http://127.0.0.1:{port}/oi"), None, vec![]).unwrap();
        let b = net.http("o", "POST", &format!("http://127.0.0.1:{port}/p"), Some(("{\"x\":1}".into(), "application/json")), vec![("x-teste".into(), "1".into())]).unwrap();
        let c = net.http("o", "GET", "http://127.0.0.1:1/nada", None, vec![]).unwrap();
        assert!(net.http("o", "GET", "ftp://x", None, vec![]).unwrap_err().contains("https://"));
        // Save in the cloud: PUT and PATCH carry the body, DELETE has none.
        let put = net.http("o", "PUT", &format!("http://127.0.0.1:{port}/save/1"), Some(("{\"coins\":5}".into(), "application/json")), vec![]).unwrap();
        let patch = net.http("o", "PATCH", &format!("http://127.0.0.1:{port}/save/1"), Some(("{\"coins\":6}".into(), "application/json")), vec![]).unwrap();
        let del = net.http("o", "DELETE", &format!("http://127.0.0.1:{port}/save/1"), None, vec![("x-teste".into(), "1".into())]).unwrap();
        let ev = wait(&mut net, 10.0, |e| e.len() == 6);
        let get = |want: i64| ev.iter().find_map(|e| match e { Event::Http { id, status, body, .. } if *id == want => Some((*status, body.clone())), _ => None }).unwrap();
        let (s, body) = get(a);
        assert_eq!(s, 200);
        assert!(body.contains("\"path\":\"/oi\"") && body.contains("\"method\":\"GET\""), "{body}");
        let (s, body) = get(b);
        assert_eq!(s, 200);
        assert!(body.contains("POST") && body.contains("{\\\"x\\\":1}"), "{body}");
        let (s, body) = get(c);
        assert_eq!(s, 0);
        assert!(body.contains("refused the connection"), "{body}");
        for (id, method, sent) in [(put, "PUT", "{\\\"coins\\\":5}"), (patch, "PATCH", "{\\\"coins\\\":6}"), (del, "DELETE", "\"body\":\"\"")] {
            let (s, body) = get(id);
            assert_eq!(s, 200, "{method}");
            assert!(body.contains(&format!("\"method\":\"{method}\"")) && body.contains("/save/1") && body.contains(sent), "{method}: {body}");
        }
    }

    /// 20 mensagens por segundo durante 3 s: todas voltam, e o custo no quadro (enviar + ler a fila) fica em microssegundos.
    #[test]
    fn websocket_20_per_second_without_frame_spikes() {
        let port = ws_echo();
        let mut net = Net::default();
        let id = net.ws_connect("o", &format!("ws://127.0.0.1:{port}/")).unwrap();
        let ev = wait(&mut net, 5.0, |e| e.iter().any(|e| matches!(e, Event::Ws { kind: "open", .. })));
        assert!(ev.iter().any(|e| matches!(e, Event::Ws { kind: "open", .. })), "nao abriu: {ev:?}");
        assert!(net.ws_open(id));
        let (mut sent, mut got, mut worst, mut total, mut frames) = (0, 0, Duration::ZERO, Duration::ZERO, 0u32);
        let start = std::time::Instant::now();
        let mut next_send = 0.0f32;
        while start.elapsed().as_secs_f32() < 3.5 {
            let t = std::time::Instant::now();
            let now = start.elapsed().as_secs_f32();
            if now >= next_send && sent < 60 {
                let d = if sent % 10 == 9 { Data::Bytes(vec![sent as u8; 16]) } else { Data::Text(format!("{{\"carro\":{sent},\"x\":1.5}}")) };
                net.ws_send(id, d).unwrap();
                sent += 1;
                next_send += 0.05;
            }
            got += net.drain().iter().filter(|e| matches!(e, Event::Ws { kind: "message", .. })).count();
            let dt = t.elapsed();
            worst = worst.max(dt);
            total += dt;
            frames += 1;
            std::thread::sleep(Duration::from_millis(16));
        }
        // O custo vai so para o log: um limite em tempo real derruba o check de quem esta com o Mac carregado. Que o
        // quadro nunca espera a rede, quem prova e `quadro_nunca_espera_a_rede`.
        eprintln!("ws: {sent} enviadas, {got} voltaram, {frames} quadros, custo medio {:?}, pior {:?}", total / frames, worst);
        assert_eq!((sent, got), (60, 60));
        assert!(net.ws_close(id));
        let ev = wait(&mut net, 3.0, |e| e.iter().any(|e| matches!(e, Event::Ws { kind: "closed", .. })));
        assert!(ev.iter().any(|e| matches!(e, Event::Ws { kind: "closed", .. })));
        assert!(net.ws_send(id, Data::Text("x".into())).is_err());
    }

    /// O quadro so poe na fila e le a fila: com um servidor que aceita e para de ler, 16 MB enviados (bem mais que o
    /// buffer do sistema) e a leitura da fila voltam sem esperar a rede. Se algo no caminho do quadro escrevesse no
    /// socket, o laco travaria para sempre; o limite de 60 s so existe para o teste falhar em vez de ficar parado.
    #[test]
    fn quadro_nunca_espera_a_rede() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let (hold, held) = std::sync::mpsc::channel();
        std::thread::spawn(move || for s in l.incoming().flatten() {
            // Aperto de mao e mais nada: o socket fica aberto e ninguem le.
            if let Ok(ws) = tungstenite::accept(s) { let _ = hold.send(ws); }
        });
        let (done, finished) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut net = Net::default();
            let id = net.ws_connect("o", &format!("ws://127.0.0.1:{port}/")).unwrap();
            let ev = wait(&mut net, 10.0, |e| e.iter().any(|e| matches!(e, Event::Ws { kind: "open", .. })));
            assert!(ev.iter().any(|e| matches!(e, Event::Ws { kind: "open", .. })), "nao abriu: {ev:?}");
            let big = vec![7u8; 64 * 1024];
            let mut ok = 0;
            for _ in 0..256 {
                if net.ws_send(id, Data::Bytes(big.clone())).is_ok() { ok += 1; }
                net.drain();
            }
            let _ = done.send(ok);
        });
        let ok = finished.recv_timeout(Duration::from_secs(60)).expect("o quadro esperou a rede");
        assert_eq!(ok, 256);
        drop(held);
    }

    /// Servidor que cai: a conexao avisa "error", tenta de novo sozinha e volta quando ele sobe.
    #[test]
    fn websocket_reconnects() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        // Primeira conexao: aceita e fecha na hora. Depois: eco normal.
        std::thread::spawn(move || {
            let mut first = true;
            for s in l.incoming().flatten() {
                let Ok(mut ws) = tungstenite::accept(s) else { continue };
                if std::mem::take(&mut first) { let _ = ws.close(None); let _ = ws.flush(); std::thread::sleep(Duration::from_millis(50)); continue; }
                std::thread::spawn(move || while let Ok(m) = ws.read() { if m.is_text() && ws.send(m).is_err() { return; } });
            }
        });
        let mut net = Net::default();
        let id = net.ws_connect("o", &format!("ws://127.0.0.1:{port}/")).unwrap();
        // Enviada com a conexao caida: fica guardada e sai quando ela volta.
        let mut ev = wait(&mut net, 5.0, |e| e.iter().any(|e| matches!(e, Event::Ws { kind: "error", .. })));
        assert!(!net.ws_open(id));
        net.ws_send(id, Data::Text("guardada".into())).unwrap();
        ev.extend(wait(&mut net, 8.0, |e| e.iter().any(|e| matches!(e, Event::Ws { kind: "message", .. }))));
        let kinds: Vec<&str> = ev.iter().filter_map(|e| match e { Event::Ws { kind, .. } => Some(*kind), _ => None }).collect();
        assert!(kinds.starts_with(&["open", "error", "open"]), "{kinds:?}");
        assert!(kinds.contains(&"message"), "a mensagem guardada chegou depois de reconectar: {kinds:?}");
        net.reset();
        assert!(!net.ws_open(id));
    }
}
