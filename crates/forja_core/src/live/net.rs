//! O hub na rede local: uma linha JSON por patch, nos dois sentidos, so em 127.0.0.1.
//! O editor abre o servidor e grava a porta em `.forja/live.json`; o MCP (outro processo) e o
//! player no celular (por `adb reverse` ou pelo simulador) se conectam a ele.
//!
//! Conversa:
//! 1. o cliente manda `{"hello":"mcp"}` (o nome dele);
//! 2. o servidor responde `{"hello":"forja","seq":N}` (ultimo numero do hub);
//! 3. dai em diante, cada linha e um [`Patch`]. O que o cliente manda entra no hub com o `by`
//!    dele; o que o hub publica chega ao cliente, menos o proprio eco.
use super::{Change, Hub, Patch};
use serde_json::{Value, json};
use std::{io::{BufRead, BufReader, Write}, net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs},
    path::{Path, PathBuf}, sync::{Arc, atomic::{AtomicBool, Ordering}}, time::Duration};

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
    let l = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|e| format!("tempo real: nao consegui abrir a porta local: {e}"))?;
    let port = l.local_addr().map_err(|e| e.to_string())?.port();
    let file = root.join(FILE);
    crate::ops::write(&file, &json!({"port": port, "pid": std::process::id()}).to_string())?;
    let stop = Arc::new(AtomicBool::new(false));
    let s = stop.clone();
    std::thread::Builder::new().name("forja-live".into()).spawn(move || {
        for c in l.incoming() {
            if s.load(Ordering::SeqCst) { break; }
            if let Ok(c) = c { let _ = std::thread::Builder::new().name("forja-live-conn".into()).spawn(move || conn(c, hub)); }
        }
    }).map_err(|e| e.to_string())?;
    Ok(Server { port, file, stop })
}

fn conn(c: TcpStream, hub: &'static Hub) {
    let _ = c.set_nodelay(true);
    let Ok(w) = c.try_clone() else { return };
    let mut lines = BufReader::new(c).lines();
    let Some(Ok(first)) = lines.next() else { return };
    let Some(name) = serde_json::from_str::<Value>(&first).ok().and_then(|v| v["hello"].as_str().map(String::from)).filter(|n| !n.is_empty()) else {
        let _ = (&w).write_all(b"{\"error\":\"comece com {\\\"hello\\\":\\\"seu nome\\\"}\"}\n");
        return;
    };
    let (sub, rx) = hub.subscribe_id(&name);
    let since = crate::history::now_ms();
    CLIENTS.lock().unwrap_or_else(|e| e.into_inner()).push((name.clone(), since));
    if (&w).write_all(format!("{}\n", json!({"hello": "forja", "seq": hub.seq()})).as_bytes()).is_err() { hub.unsubscribe(sub); return; }
    // Saida: o que o hub publica vai para o cliente, ate a conexao cair.
    let out = w.try_clone();
    std::thread::spawn(move || {
        let Ok(mut out) = out else { return };
        for p in rx { if out.write_all(format!("{}\n", p.to_line()).as_bytes()).is_err() { break; } }
    });
    // Entrada: cada linha do cliente entra no hub com o nome dele.
    for l in lines {
        let Ok(l) = l else { break };
        if l.trim().is_empty() { continue; }
        match Patch::from_line(&l) {
            Ok(p) => { hub.forward(Patch { by: name.clone(), ..p }); }
            Err(e) => { let _ = (&w).write_all(format!("{}\n", json!({"error": e})).as_bytes()); }
        }
    }
    let _ = w.shutdown(Shutdown::Both);
    // Solta a thread de saida agora, sem esperar o proximo patch.
    hub.unsubscribe(sub);
    let mut c = CLIENTS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(i) = c.iter().position(|(n, t)| *n == name && *t == since) { c.remove(i); }
}

/// Quem esta conectado agora ao hub deste processo: (nome, desde quando em ms). Para a barra de
/// status ("celular conectado"). A latencia de cada patch e `history::now_ms() - patch.at`.
pub fn clients() -> Vec<(String, u64)> { CLIENTS.lock().unwrap_or_else(|e| e.into_inner()).clone() }
static CLIENTS: std::sync::Mutex<Vec<(String, u64)>> = std::sync::Mutex::new(Vec::new());

fn read_port(file: &Path) -> Option<u16> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()?;
    v["port"].as_u64().and_then(|p| u16::try_from(p).ok())
}

/// Conexao com o hub de um editor aberto.
pub struct Client { name: String, w: TcpStream, r: BufReader<TcpStream> }

impl Client {
    /// Conecta ao editor aberto no projeto. `None` se nao ha editor (sem `.forja/live.json`, ou a
    /// porta nao responde): quem chama segue sem tempo real, o watcher do editor cobre pelo disco.
    pub fn connect(root: &Path, name: &str) -> Option<Client> {
        let port = read_port(&root.join(FILE))?;
        Client::connect_addr(SocketAddr::from((Ipv4Addr::LOCALHOST, port)), name).ok()
    }

    /// Conecta direto a um endereco, sem `.forja/live.json`: o player no celular recebe
    /// "127.0.0.1:N" (adb reverse no emulador, localhost no simulador). So `std::net`.
    pub fn connect_addr(addr: impl ToSocketAddrs, name: &str) -> std::io::Result<Client> {
        use std::io::{Error, ErrorKind};
        let a = addr.to_socket_addrs()?.next().ok_or_else(|| Error::new(ErrorKind::InvalidInput, "endereco vazio"))?;
        let w = TcpStream::connect_timeout(&a, Duration::from_millis(500))?;
        let _ = w.set_nodelay(true);
        w.set_read_timeout(Some(Duration::from_millis(1000)))?;
        let mut c = Client { name: name.into(), r: BufReader::new(w.try_clone()?), w };
        c.w.write_all(format!("{}\n", json!({"hello": name})).as_bytes())?;
        let mut l = String::new();
        c.r.read_line(&mut l)?;
        let v: Value = serde_json::from_str(&l).map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
        if v["hello"] != "forja" { return Err(Error::new(ErrorKind::InvalidData, format!("nao e o editor da Forja: {}", l.trim()))); }
        Ok(c)
    }

    /// Manda uma mudanca. O hub do editor da o numero.
    pub fn send(&mut self, change: Change) -> Result<(), String> {
        let p = Patch { seq: 0, at: crate::history::now_ms(), by: self.name.clone(), change };
        self.w.write_all(format!("{}\n", p.to_line()).as_bytes()).map_err(|e| e.to_string())
    }

    /// Proximo patch do editor, ou `None` se nada chegou em `wait`.
    pub fn recv(&mut self, wait: Duration) -> Option<Patch> {
        self.w.set_read_timeout(Some(wait.max(Duration::from_millis(1)))).ok()?;
        loop {
            let mut l = String::new();
            if self.r.read_line(&mut l).ok()? == 0 { return None; }
            if let Ok(p) = Patch::from_line(&l) { return Some(p); }
        }
    }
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
        while hub.subscribers() > 1 && t.elapsed() < Duration::from_secs(2) { std::thread::sleep(Duration::from_millis(5)); }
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
        let t = Instant::now();
        assert!(send(&d, "mcp", Change::Script { path: "scripts/a.rhai".into(), source: "fn on_start() {}".into() }));
        // Chega ao jogo do editor e ao celular, com o autor certo.
        let p = jogo.recv_timeout(Duration::from_secs(1)).unwrap();
        assert_eq!((p.by.as_str(), p.seq), ("mcp", 1));
        let p = cel.recv(Duration::from_secs(1)).unwrap();
        eprintln!("mcp -> hub -> celular: {:?}", t.elapsed());
        assert_eq!(p.by, "mcp");
        assert!(t.elapsed() < Duration::from_millis(100), "{:?}", t.elapsed());

        // O que o celular manda entra no hub e nao volta para ele.
        cel.send(Change::Asset { path: "images/a.png".into() }).unwrap();
        assert_eq!(jogo.recv_timeout(Duration::from_secs(1)).unwrap().by, "celular");
        assert!(cel.recv(Duration::from_millis(100)).is_none(), "eco");
        assert!(clients().iter().any(|(n, _)| n == "celular"), "{:?}", clients());
        // O que o editor publica chega ao celular.
        hub.publish("editor", Change::Removed { path: "sounds/b.ogg".into() });
        assert_eq!(cel.recv(Duration::from_secs(1)).unwrap().change, Change::Removed { path: "sounds/b.ogg".into() });

        drop(srv);
        assert!(!d.join(FILE).exists(), "live.json fica para tras");
        assert!(!send(&d, "mcp", Change::Asset { path: "x".into() }), "sem editor, nao manda");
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
