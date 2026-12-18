//! O hub na rede local: uma linha JSON por patch, nos dois sentidos, so em 127.0.0.1.
//! O editor abre o servidor e grava a porta em `.forja/live.json`; o MCP (outro processo) e o
//! player no celular (por `adb reverse` ou pelo simulador) se conectam a ele.
//!
//! Conversa:
//! 1. o cliente manda `{"hello":"mcp"}` (o nome dele);
//! 2. o servidor responde `{"hello":"forja","seq":N}` (ultimo numero do hub);
//! 3. dai em diante, cada linha e um [`Patch`]. O que o cliente manda entra no hub com o `by`
//!    dele; o que o hub publica chega ao cliente, menos o proprio eco.
//!
//! O celular (modo de teste) manda mais no `hello`: `device` (nome do aparelho), `files: true`
//! (recebe o conteudo de imagem, modelo e som em [`Change::File`], e nao so o caminho) e
//! `sync: {caminho: hash}` (o que ele ja tem: o servidor manda so o que falta ou mudou, apaga o que
//! saiu e responde `{"synced": n, "bytes": b}`). Linhas `{"ping": t, "rtt": ms}` medem a latencia
//! (resposta `{"pong": t}`). Conectar, cair e reconectar viram [`Change::Peer`] no hub.
use super::{Change, Hub, Patch};
use serde_json::{Value, json};
use std::{io::{BufRead, BufReader, Write}, net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs},
    path::{Path, PathBuf}, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, time::Duration};

/// Onde o editor anota a porta.
pub const FILE: &str = ".forja/live.json";

/// Servidor aberto. Ao cair, para de aceitar conexoes e apaga o `.forja/live.json`.
pub struct Server { port: u16, file: PathBuf, stop: Arc<AtomicBool> }

impl Server {
    pub fn port(&self) -> u16 { self.port }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // Acorda o accept para a thread ver o pedido de parar.
        let _ = TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, self.port)), Duration::from_millis(100));
        // So apaga se ainda for o nosso (outro editor pode ter aberto o mesmo projeto depois).
        if read_port(&self.file) == Some(self.port) { let _ = std::fs::remove_file(&self.file); }
    }
}

/// Abre o servidor numa porta livre de 127.0.0.1 e grava `.forja/live.json` no projeto.
pub fn serve(root: &Path, hub: &'static Hub) -> Result<Server, String> {
    let l = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|e| format!("live editing: could not open the local port: {e}"))?;
    let port = l.local_addr().map_err(|e| e.to_string())?.port();
    let file = root.join(FILE);
    crate::ops::write(&file, &json!({"port": port, "pid": std::process::id()}).to_string())?;
    let stop = Arc::new(AtomicBool::new(false));
    let s = stop.clone();
    let project: PathBuf = root.into();
    std::thread::Builder::new().name("forja-live".into()).spawn(move || {
        for c in l.incoming() {
            if s.load(Ordering::SeqCst) { break; }
            let project = project.clone();
            if let Ok(c) = c { let _ = std::thread::Builder::new().name("forja-live-conn".into()).spawn(move || conn(c, hub, &project)); }
        }
    }).map_err(|e| e.to_string())?;
    Ok(Server { port, file, stop })
}

fn conn(c: TcpStream, hub: &'static Hub, root: &Path) {
    let _ = c.set_nodelay(true);
    let Ok(w) = c.try_clone() else { return };
    // Duas threads escrevem (patches e respostas de ping): uma linha inteira por vez.
    let w = Arc::new(Mutex::new(w));
    let say = |w: &Arc<Mutex<TcpStream>>, line: String| w.lock().unwrap_or_else(|e| e.into_inner()).write_all(format!("{line}\n").as_bytes()).is_ok();
    let mut lines = BufReader::new(c).lines();
    let Some(Ok(first)) = lines.next() else { return };
    let hello: Value = serde_json::from_str(&first).unwrap_or_default();
    let Some(name) = hello["hello"].as_str().map(String::from).filter(|n| !n.is_empty()) else {
        let _ = say(&w, json!({"error": "start with {\"hello\":\"your name\"}"}).to_string());
        return;
    };
    let device = hello["device"].as_str().unwrap_or(&name).to_string();
    let files = hello["files"] == true;
    let (sub, rx) = hub.subscribe_id(&name);
    let since = crate::history::now_ms();
    let id = NEXT_CONN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    peer_set(hub, Peer { name: name.clone(), device: device.clone(), since_ms: since, ping_ms: None, state: PeerState::Connected, conn: id });
    if !say(&w, json!({"hello": "forja", "seq": hub.seq()}).to_string()) { hub.unsubscribe(sub); peer_drop(hub, id); return; }
    // Sincronia inicial: so o que o cliente nao tem ou mudou. Antes da thread de saida, para nao
    // misturar com os patches (os que chegarem agora esperam na fila).
    if let Some(have) = hello["sync"].as_object() {
        let (mut n, mut bytes) = (0usize, 0usize);
        let mine = project_files(root);
        for rel in &mine {
            let Ok(b) = std::fs::read(root.join(rel)) else { continue };
            if have.get(rel).and_then(Value::as_str) == Some(file_hash(&b).as_str()) { continue; }
            n += 1;
            bytes += b.len();
            let p = Patch { seq: 0, at: crate::history::now_ms(), by: "sync".into(), change: Change::File { path: rel.clone(), data: b64(&b) } };
            if !say(&w, p.to_line()) { break; }
        }
        for gone in have.keys().filter(|k| !mine.contains(*k)) {
            let p = Patch { seq: 0, at: crate::history::now_ms(), by: "sync".into(), change: Change::Removed { path: gone.clone() } };
            let _ = say(&w, p.to_line());
        }
        let _ = say(&w, json!({"synced": n, "bytes": bytes}).to_string());
    }
    // Saida: o que o hub publica vai para o cliente, ate a conexao cair. Para quem pediu arquivos,
    // imagem, modelo e som vao com o conteudo.
    let out = w.clone();
    let project: PathBuf = root.into();
    std::thread::spawn(move || {
        for p in rx {
            let line = match &p.change {
                // Aviso de aparelho e mensagem do console sao para o editor, nao para os clientes.
                Change::Peer { .. } | Change::Log { .. } => continue,
                Change::Asset { path } if files => match std::fs::read(project.join(path)) {
                    Ok(b) => Patch { seq: p.seq, at: p.at, by: p.by.clone(), change: Change::File { path: path.clone(), data: b64(&b) } }.to_line(),
                    Err(_) => continue,
                },
                _ => p.to_line(),
            };
            if !say(&out, line) { break; }
        }
    });
    // Entrada: ping mede a latencia; o resto e patch e entra no hub com o nome do cliente.
    for l in lines {
        let Ok(l) = l else { break };
        if l.trim().is_empty() { continue; }
        if let Ok(v) = serde_json::from_str::<Value>(&l) && let Some(t) = v.get("ping") {
            let _ = say(&w, json!({"pong": t}).to_string());
            if let Some(rtt) = v["rtt"].as_u64() { peer_ping(hub, id, rtt.min(u32::MAX as u64) as u32); }
            continue;
        }
        match Patch::from_line(&l) {
            Ok(p) => { hub.forward(Patch { by: name.clone(), ..p }); }
            Err(e) => { let _ = say(&w, json!({"error": e}).to_string()); }
        }
    }
    if let Ok(w) = w.lock() { let _ = w.shutdown(Shutdown::Both); }
    // Solta a thread de saida agora, sem esperar o proximo patch.
    hub.unsubscribe(sub);
    peer_drop(hub, id);
}

/// Aparelho ligado ao hub pela rede, para a barra de status ("Celular conectado · 12 ms").
#[derive(serde::Serialize, Clone, Debug, PartialEq)]
pub struct Peer {
    /// Nome no `hello` (celular, mcp...)
    pub name: String,
    /// Nome do aparelho, como "Emulador Android (Medium_Phone_API_37.0)"
    pub device: String,
    pub since_ms: u64,
    /// Ida e volta da ultima medida, em ms (o celular mede a cada segundo)
    pub ping_ms: Option<u32>,
    pub state: PeerState,
    /// Numero unico da conexao. Nome e hora nao bastam: dois aparelhos com o mesmo nome podem entrar no
    /// mesmo milissegundo, e a latencia de um ia parar no outro.
    #[serde(skip)]
    conn: u64,
}
static NEXT_CONN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
#[derive(serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PeerState {
    Connected,
    /// Caiu ha menos de [`RECONNECT_MS`]: o aparelho costuma voltar sozinho.
    Reconnecting,
}
/// Quanto tempo um aparelho que caiu fica como "reconectando" antes de sair da lista.
pub const RECONNECT_MS: u64 = 10_000;
static PEERS: Mutex<Vec<Peer>> = Mutex::new(Vec::new());

/// Quem esta ligado ao hub deste processo, incluindo quem caiu e esta reconectando.
pub fn peers() -> Vec<Peer> { PEERS.lock().unwrap_or_else(|e| e.into_inner()).clone() }

/// Quem esta conectado agora: (nome, desde quando em ms). A latencia esta em [`peers`].
pub fn clients() -> Vec<(String, u64)> { peers().into_iter().filter(|p| p.state == PeerState::Connected).map(|p| (p.name, p.since_ms)).collect() }

fn announce(hub: &Hub, p: &Peer, state: &str) {
    // O MCP abre e fecha uma conexao por chamada: so aparelhos de verdade acordam o editor.
    if p.name == "mcp" || p.name.starts_with("mcp-") { return; }
    hub.publish("rede", Change::Peer { name: p.name.clone(), device: p.device.clone(), state: state.into() });
}
fn peer_set(hub: &Hub, p: Peer) {
    let mut v = PEERS.lock().unwrap_or_else(|e| e.into_inner());
    // O mesmo aparelho voltando substitui o "reconectando".
    v.retain(|x| !(x.name == p.name && x.device == p.device && x.state == PeerState::Reconnecting));
    v.push(p.clone());
    drop(v);
    announce(hub, &p, "connected");
}
fn peer_ping(hub: &Hub, conn: u64, rtt: u32) {
    let mut v = PEERS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = v.iter_mut().find(|p| p.conn == conn) {
        // Acorda a barra so quando a latencia muda de verdade (mais de 5 ms).
        let changed = p.ping_ms.is_none_or(|old| old.abs_diff(rtt) > 5);
        p.ping_ms = Some(rtt);
        let p = p.clone();
        drop(v);
        if changed { announce(hub, &p, "connected"); }
    }
}
fn peer_drop(hub: &'static Hub, conn: u64) {
    let mut v = PEERS.lock().unwrap_or_else(|e| e.into_inner());
    let Some(i) = v.iter().position(|p| p.conn == conn) else { return };
    v[i].state = PeerState::Reconnecting;
    let p = v[i].clone();
    drop(v);
    announce(hub, &p, "reconnecting");
    let _ = std::thread::Builder::new().name("forja-live-peer".into()).spawn(move || {
        std::thread::sleep(Duration::from_millis(RECONNECT_MS));
        let mut v = PEERS.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = v.iter().position(|x| x.conn == p.conn && x.state == PeerState::Reconnecting) {
            v.remove(i);
            drop(v);
            announce(hub, &p, "gone");
        }
    });
}

/// Arquivos do projeto que o celular precisa, relativos a raiz: forja.json e as pastas do jogo.
pub fn project_files(root: &Path) -> Vec<String> {
    let mut out = vec![];
    if root.join("forja.json").is_file() { out.push("forja.json".into()); }
    let mut stack: Vec<PathBuf> = crate::files::GAME_DIRS.iter().map(|d| root.join(d)).filter(|d| d.is_dir()).collect();
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if e.file_name().to_string_lossy().starts_with('.') { continue; }
            if p.is_dir() { stack.push(p); } else if let Ok(r) = p.strip_prefix(root) { out.push(r.to_string_lossy().replace('\\', "/")); }
        }
    }
    out.sort();
    out
}

/// Impressao digital do conteudo (FNV-1a de 64 bits, em hexa): igual no editor e no celular.
pub fn file_hash(b: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for x in b { h ^= *x as u64; h = h.wrapping_mul(0x100000001b3); }
    format!("{h:016x}-{}", b.len())
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
/// Base64 padrao, sem dependencia: arquivos do projeto no protocolo de texto.
pub fn b64(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 { s.push(if i <= c.len() { B64[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' }); }
    }
    s
}
pub fn unb64(s: &str) -> Option<Vec<u8>> {
    let val = |c: u8| B64.iter().position(|&x| x == c).map(|i| i as u32);
    let s = s.trim_end_matches('=').as_bytes();
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    for c in s.chunks(4) {
        let mut n = 0u32;
        for (i, &x) in c.iter().enumerate() { n |= val(x)? << (18 - 6 * i); }
        for i in 0..c.len().saturating_sub(1) { out.push((n >> (16 - 8 * i)) as u8); }
    }
    Some(out)
}

fn read_port(file: &Path) -> Option<u16> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()?;
    v["port"].as_u64().and_then(|p| u16::try_from(p).ok())
}

/// Conexao com o hub de um editor aberto.
pub struct Client { name: String, w: TcpStream, r: BufReader<TcpStream>, rtt: Option<u32>, synced: Option<Value> }

impl Client {
    /// Conecta ao editor aberto no projeto. `None` se nao ha editor (sem `.forja/live.json`, ou a
    /// porta nao responde): quem chama segue sem tempo real, o watcher do editor cobre pelo disco.
    pub fn connect(root: &Path, name: &str) -> Option<Client> {
        let port = read_port(&root.join(FILE))?;
        Client::connect_addr(SocketAddr::from((Ipv4Addr::LOCALHOST, port)), name).ok()
    }

    /// Conecta direto a um endereco, sem `.forja/live.json`: o player no celular recebe
    /// "127.0.0.1:N" (adb reverse no emulador, localhost no simulador). So `std::net`.
    pub fn connect_addr(addr: impl ToSocketAddrs, name: &str) -> std::io::Result<Client> { Client::connect_with(addr, json!({"hello": name})) }

    /// Como [`Client::connect_addr`], com o `hello` inteiro (device, files, sync: veja o topo do arquivo).
    pub fn connect_with(addr: impl ToSocketAddrs, hello: Value) -> std::io::Result<Client> {
        use std::io::{Error, ErrorKind};
        let name = hello["hello"].as_str().unwrap_or("").to_string();
        let a = addr.to_socket_addrs()?.next().ok_or_else(|| Error::new(ErrorKind::InvalidInput, "empty address"))?;
        let w = TcpStream::connect_timeout(&a, Duration::from_millis(500))?;
        let _ = w.set_nodelay(true);
        w.set_read_timeout(Some(Duration::from_millis(1000)))?;
        let mut c = Client { name, r: BufReader::new(w.try_clone()?), w, rtt: None, synced: None };
        c.w.write_all(format!("{hello}\n").as_bytes())?;
        let mut l = String::new();
        c.r.read_line(&mut l)?;
        let v: Value = serde_json::from_str(&l).map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
        if v["hello"] != "forja" { return Err(Error::new(ErrorKind::InvalidData, format!("this is not the Forja editor: {}", l.trim()))); }
        Ok(c)
    }

    /// Manda uma mudanca. O hub do editor da o numero.
    pub fn send(&mut self, change: Change) -> Result<(), String> {
        let p = Patch { seq: 0, at: crate::history::now_ms(), by: self.name.clone(), change };
        self.w.write_all(format!("{}\n", p.to_line()).as_bytes()).map_err(|e| e.to_string())
    }

    /// Proximo patch do editor, ou `None` se nada chegou em `wait`. Respostas de ping e o fim da
    /// sincronia sao guardados ([`Client::rtt`], [`Client::synced`]).
    pub fn recv(&mut self, wait: Duration) -> Option<Patch> {
        self.w.set_read_timeout(Some(wait.max(Duration::from_millis(1)))).ok()?;
        loop {
            let mut l = String::new();
            if self.r.read_line(&mut l).ok()? == 0 { return None; }
            if let Ok(p) = Patch::from_line(&l) { return Some(p); }
            let Ok(v) = serde_json::from_str::<Value>(&l) else { continue };
            if let Some(t) = v["pong"].as_u64() { self.rtt = Some(crate::history::now_ms().saturating_sub(t).min(u32::MAX as u64) as u32); }
            if v.get("synced").is_some() { self.synced = Some(v); }
        }
    }

    /// Mede a latencia: a resposta chega no proximo [`Client::recv`]. Manda junto a ultima medida.
    pub fn ping(&mut self) -> std::io::Result<()> {
        self.w.write_all(format!("{}\n", json!({"ping": crate::history::now_ms(), "rtt": self.rtt})).as_bytes())
    }
    /// Ida e volta da ultima medida, em ms.
    pub fn rtt(&self) -> Option<u32> { self.rtt }
    /// `{"synced": n, "bytes": b}` quando a sincronia inicial terminou.
    pub fn synced(&self) -> Option<&Value> { self.synced.as_ref() }
}

/// Atalho para quem so publica (o MCP): conecta, manda e fecha. Sem editor aberto, nao faz nada.
pub fn send(root: &Path, name: &str, change: Change) -> bool {
    Client::connect(root, name).is_some_and(|mut c| c.send(change).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn dir(test: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("forja-net-{test}-{}-{}", std::process::id(), crate::history::now_ms()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// Cada chamada do MCP abre e fecha uma conexao: nada fica para tras (assinatura nem thread).
    #[test]
    fn short_connections_leave_nothing_behind() {
        let d = dir("curtas");
        let hub: &'static Hub = Box::leak(Box::default());
        let _srv = serve(&d, hub).unwrap();
        let _editor = hub.subscribe("editor");
        for i in 0..30 { assert!(send(&d, "mcp-curto", Change::Asset { path: format!("a{i}") })); }
        let t = Instant::now();
        while hub.subscribers() > 1 && t.elapsed() < LIMIT { std::thread::sleep(Duration::from_millis(5)); }
        assert_eq!(hub.subscribers(), 1, "so o editor continua assinado");
        assert!(clients().iter().all(|(n, _)| n != "mcp-curto"));
    }

    #[test]
    fn mcp_and_phone_talk_through_the_editor_hub() {
        let d = dir("mcp");
        let hub: &'static Hub = Box::leak(Box::default());
        let jogo = hub.subscribe("jogo");
        let srv = serve(&d, hub).unwrap();
        assert_eq!(read_port(&d.join(FILE)), Some(srv.port()));

        let mut cel = Client::connect_addr(format!("127.0.0.1:{}", srv.port()), "celular").expect("celular conecta pelo endereco");
        // O aviso de "celular conectado" (Change::Peer) chega antes; os patches vem depois.
        assert!(matches!(jogo.recv_timeout(LIMIT).unwrap().change, Change::Peer { .. }));
        let t = Instant::now();
        assert!(send(&d, "mcp", Change::Script { path: "scripts/a.rhai".into(), source: "fn on_start() {}".into() }));
        // Chega ao jogo do editor e ao celular, com o autor certo.
        let p = jogo.recv_timeout(LIMIT).unwrap();
        assert_eq!(p.by, "mcp");
        let p = cel.recv(LIMIT).unwrap();
        // So para ver: com o Mac ocupado por outras compilacoes o numero varia; o custo fica no docs/BENCH.md.
        eprintln!("mcp -> hub -> celular: {:?}", t.elapsed());
        assert_eq!(p.by, "mcp");

        // O que o celular manda entra no hub e nao volta para ele.
        cel.send(Change::Asset { path: "images/a.png".into() }).unwrap();
        assert_eq!(jogo.recv_timeout(LIMIT).unwrap().by, "celular");
        assert!(cel.recv(Duration::from_millis(100)).is_none(), "eco");
        assert!(clients().iter().any(|(n, _)| n == "celular"), "{:?}", clients());
        // O que o editor publica chega ao celular.
        hub.publish("editor", Change::Removed { path: "sounds/b.ogg".into() });
        assert_eq!(cel.recv(LIMIT).unwrap().change, Change::Removed { path: "sounds/b.ogg".into() });

        drop(srv);
        assert!(!d.join(FILE).exists(), "live.json fica para tras");
        assert!(!send(&d, "mcp", Change::Asset { path: "x".into() }), "sem editor, nao manda");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Prazo maximo de cada espera nos testes: so um limite. A espera termina assim que o evento chega,
    /// entao o teste nao depende de quanto o Mac esta ocupado.
    const LIMIT: Duration = Duration::from_secs(20);

    /// Proximo aviso de aparelho (Change::Peer) que o editor recebe, pulando os outros patches.
    fn next_peer_state(rx: &std::sync::mpsc::Receiver<Arc<Patch>>) -> String {
        let t = Instant::now();
        loop {
            let left = LIMIT.checked_sub(t.elapsed()).expect("o aviso do aparelho nao chegou em 20 s");
            let p = rx.recv_timeout(left).expect("o aviso do aparelho nao chegou em 20 s");
            if let Change::Peer { state, .. } = &p.change { return state.clone(); }
        }
    }

    /// Modo de teste no celular: sincronia so do que mudou, arquivo com conteudo, latencia e o
    /// aparelho aparecendo, caindo e voltando na lista (com aviso no hub). Sem tempo fixo: cada passo espera
    /// o evento que o servidor manda depois de mudar a lista (peer_set, peer_ping e peer_drop avisam depois).
    #[test]
    fn phone_sync_files_ping_and_peers() {
        assert_eq!(unb64(&b64(b"")).unwrap(), b"");
        for n in 0..40u8 { let v: Vec<u8> = (0..n).map(|i| i.wrapping_mul(37)).collect(); assert_eq!(unb64(&b64(&v)).unwrap(), v); }
        assert_eq!(b64(b"Forja!"), "Rm9yamEh");
        let d = dir("celular");
        crate::ops::create_project(&d, "Teste", "com.teste.cel").unwrap();
        std::fs::create_dir_all(d.join("images")).unwrap();
        std::fs::write(d.join("images/a.png"), b"png-1").unwrap();
        let hub: &'static Hub = Box::leak(Box::default());
        let editor = hub.subscribe("editor");
        let srv = serve(&d, hub).unwrap();
        let addr = format!("127.0.0.1:{}", srv.port());
        // Nome de aparelho so deste teste: a lista de aparelhos e uma so no processo.
        let device = format!("Emulador Android {}", d.file_name().unwrap().to_string_lossy());
        let mine = || -> Vec<Peer> { peers().into_iter().filter(|p| p.device == device).collect() };
        // O celular ja tem a cena igual e uma imagem velha que saiu do projeto.
        let scene = std::fs::read(d.join("scenes/main.scene.json")).unwrap();
        let hello = json!({"hello": "celular", "device": device, "files": true,
            "sync": {"scenes/main.scene.json": file_hash(&scene), "images/velha.png": "x"}});
        let mut cel = Client::connect_with(&addr, hello).unwrap();
        assert_eq!(next_peer_state(&editor), "connected");
        let mut got = vec![];
        let t = Instant::now();
        while cel.synced().is_none() && t.elapsed() < LIMIT { if let Some(p) = cel.recv(Duration::from_millis(200)) { got.push(p.change); } }
        assert_eq!(cel.synced().expect("a sincronia nao terminou em 20 s")["synced"], 2, "forja.json e a imagem; a cena igual nao vai");
        assert!(got.contains(&Change::File { path: "images/a.png".into(), data: b64(b"png-1") }), "{got:?}");
        assert!(got.contains(&Change::Removed { path: "images/velha.png".into() }));
        // Imagem trocada no computador chega com o conteudo.
        std::fs::write(d.join("images/a.png"), b"png-2").unwrap();
        hub.publish("disco", Change::Asset { path: "images/a.png".into() });
        assert_eq!(cel.recv(LIMIT).expect("a imagem nova nao chegou em 20 s").change, Change::File { path: "images/a.png".into(), data: b64(b"png-2") });
        // Latencia: o celular mede no pong e manda no ping seguinte; o servidor guarda e avisa o editor.
        cel.ping().unwrap();
        let t = Instant::now();
        while cel.rtt().is_none() && t.elapsed() < LIMIT { assert!(cel.recv(Duration::from_millis(200)).is_none(), "so o pong devia chegar"); }
        assert!(cel.rtt().is_some(), "o pong nao chegou em 20 s");
        cel.ping().unwrap();
        assert_eq!(next_peer_state(&editor), "connected", "aviso da latencia nova");
        let p = mine();
        assert_eq!((p.len(), p[0].state, p[0].ping_ms.is_some()), (1, PeerState::Connected, true), "rtt no cliente: {:?}; {p:?}", cel.rtt());
        // Caiu: reconectando; voltando, um so e conectado de novo.
        drop(cel);
        assert_eq!(next_peer_state(&editor), "reconnecting");
        assert_eq!(mine().iter().map(|p| p.state).collect::<Vec<_>>(), vec![PeerState::Reconnecting]);
        let _cel = Client::connect_with(&addr, json!({"hello": "celular", "device": device})).unwrap();
        assert_eq!(next_peer_state(&editor), "connected");
        assert_eq!(mine().iter().map(|p| p.state).collect::<Vec<_>>(), vec![PeerState::Connected], "voltou: um so, conectado");
        drop(srv);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn bad_hello_is_refused() {
        let d = dir("hello");
        let hub: &'static Hub = Box::leak(Box::default());
        let srv = serve(&d, hub).unwrap();
        let mut s = TcpStream::connect((Ipv4Addr::LOCALHOST, srv.port())).unwrap();
        s.write_all(b"oi\n").unwrap();
        let mut l = String::new();
        BufReader::new(s).read_line(&mut l).unwrap();
        assert!(l.contains("error"), "{l}");
        let _ = std::fs::remove_dir_all(&d);
    }
}
