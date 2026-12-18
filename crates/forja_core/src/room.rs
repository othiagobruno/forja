//! Minimal room server for multiplayer: the protocol in docs/MULTIPLAYER.md, nothing else. It relays what each player
//! sends to the others in the same room, stamps the time, keeps who owns each shared object, holds the room values
//! (score, round) so everyone sees the same, and hands everything of a player who leaves to the room host. It never
//! simulates the game.
//!
//! Made for local tests and small games: `forja room-server` runs it. One thread per connection, everything in memory.
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Players in one room.
pub const MAX_PEERS: usize = 64;
/// Largest message accepted, in bytes.
pub const MAX_MESSAGE: usize = 64 << 10;
/// Values kept per room.
pub const MAX_VARS: usize = 256;
/// Protocol version sent in `welcome`.
pub const VERSION: u32 = 1;
/// Positions from the others go out together every this many milliseconds: one message instead of one per player.
pub const BATCH_MS: f64 = 50.0;

/// What goes to one player: a ready message, or one object update to put in the next batch.
enum Out { Text(String), State(Value, f64) }
struct Peer { id: String, name: String, tx: Sender<Out> }
#[derive(Default)]
struct Room {
    /// In join order: the first one is the host.
    peers: Vec<Peer>,
    /// Objects someone took with `own` or made with `spawn`. Missing = the host owns it.
    owners: HashMap<String, String>,
    /// Objects made with `spawn`: template, starting point and whether they stay (with the host) when the maker leaves.
    spawned: HashMap<String, (String, Value, bool)>,
    /// Last state of each object, for who joins later.
    last: HashMap<String, Value>,
    /// Room values: only the server changes them, so everyone sees the same.
    vars: Map<String, Value>,
    /// Opened ahead (`open`, the MCP rooms tool): stays while empty.
    kept: bool,
}
impl Room {
    fn host(&self) -> &str { self.peers.first().map_or("", |p| p.id.as_str()) }
    fn owner<'a>(&'a self, nid: &str) -> &'a str { self.owners.get(nid).map_or(self.host(), |s| s.as_str()) }
    fn send(&self, to: &str, m: &Value) { if let Some(p) = self.peers.iter().find(|p| p.id == to) { let _ = p.tx.send(Out::Text(m.to_string())); } }
    fn others(&self, from: &str, m: &Value) { let t = m.to_string(); for p in &self.peers { if p.id != from { let _ = p.tx.send(Out::Text(t.clone())); } } }
    fn all(&self, m: &Value) { let t = m.to_string(); for p in &self.peers { let _ = p.tx.send(Out::Text(t.clone())); } }
}

#[derive(Default)]
struct Hub { rooms: HashMap<String, Room>, next: u64 }

/// A running server. Dropping it does not stop it; call `stop`.
pub struct Server { pub port: u16, stop: Arc<AtomicBool> }
impl Server {
    pub fn stop(&self) { self.stop.store(true, Ordering::Relaxed); let _ = TcpStream::connect(("127.0.0.1", self.port)); }
}

/// Starts listening on `addr` ("127.0.0.1:7777"; port 0 = any free port) and returns at once.
pub fn serve(addr: &str) -> std::io::Result<Server> {
    let l = TcpListener::bind(addr)?;
    let port = l.local_addr()?.port();
    let stop = Arc::new(AtomicBool::new(false));
    let (hub, start, quit) = (Arc::new(Mutex::new(Hub::default())), Instant::now(), stop.clone());
    std::thread::Builder::new().name("forja-room".into()).spawn(move || for s in l.incoming() {
        if quit.load(Ordering::Relaxed) { return; }
        let Ok(s) = s else { continue };
        let (hub, quit) = (hub.clone(), quit.clone());
        let _ = std::thread::Builder::new().name("forja-room-peer".into()).spawn(move || peer(s, &hub, start, &quit));
    })?;
    Ok(Server { port, stop })
}

/// One question to a room server, for tools (`forja rooms`, MCP): sends `m` and waits up to 3 s for the answer `want`.
pub fn ask(url: &str, m: &Value, want: &str) -> Result<Value, String> {
    let (mut ws, _) = tungstenite::connect(url).map_err(|e| format!("no room server answers at {url}: {e}"))?;
    if let tungstenite::stream::MaybeTlsStream::Plain(s) = ws.get_ref() { let _ = s.set_read_timeout(Some(Duration::from_secs(3))); }
    ws.send(tungstenite::Message::text(m.to_string())).map_err(|e| e.to_string())?;
    loop {
        let t = ws.read().map_err(|e| format!("the room server did not answer: {e}"))?;
        let Ok(v) = serde_json::from_str::<Value>(t.to_text().unwrap_or("")) else { continue };
        if v["t"] == want { let _ = ws.close(None); return Ok(v); }
        if v["t"] == "error" { return Err(v["why"].as_str().unwrap_or("error").into()); }
    }
}

/// Rooms of a server and who is in each; `open` first creates a room that stays while empty. With `start`, runs the
/// local server in this process when nothing answers on a 127.0.0.1 address.
pub fn rooms(url: &str, open: Option<&str>, start: bool) -> Result<Value, String> {
    static LOCAL: Mutex<Option<Server>> = Mutex::new(None);
    let mut started = false;
    if start && ask(url, &json!({"t": "rooms"}), "rooms").is_err() {
        let addr = url.trim_start_matches("ws://").trim_end_matches('/');
        if !addr.starts_with("127.0.0.1:") && !addr.starts_with("localhost:") { return Err(format!("start only runs a server on this computer (ws://127.0.0.1:port), not at {url}")); }
        let s = serve(&addr.replace("localhost", "127.0.0.1")).map_err(|e| format!("couldn't start the room server on {addr}: {e}"))?;
        *LOCAL.lock().unwrap() = Some(s);
        started = true;
    }
    if let Some(r) = open { ask(url, &json!({"t": "open", "room": r}), "opened")?; }
    let mut v = ask(url, &json!({"t": "rooms"}), "rooms")?;
    v["url"] = url.into();
    if started { v["started"] = true.into(); }
    if let Some(o) = v.as_object_mut() { o.remove("t"); }
    Ok(v)
}

fn ms(start: Instant) -> f64 { (start.elapsed().as_secs_f64() * 1000.0).round() }

fn peer(s: TcpStream, hub: &Mutex<Hub>, start: Instant, quit: &AtomicBool) {
    let _ = s.set_nodelay(true);
    let Ok(mut ws) = tungstenite::accept(s) else { return };
    let _ = ws.get_ref().set_read_timeout(Some(Duration::from_millis(5)));
    let (tx, rx): (Sender<Out>, Receiver<Out>) = channel();
    let mut me: Option<(String, String)> = None;
    let mut batch: Vec<(Value, f64)> = vec![];
    let mut flushed = 0.0;
    'run: loop {
        if quit.load(Ordering::Relaxed) { break; }
        while let Ok(o) = rx.try_recv() {
            match o {
                Out::Text(t) => if ws.send(tungstenite::Message::text(t)).is_err() { break 'run; },
                Out::State(v, t) => batch.push((v, t)),
            }
        }
        let now = ms(start);
        if !batch.is_empty() && now - flushed >= BATCH_MS {
            // Each update keeps the time it arrived: the batch time plus a few milliseconds, as its last number.
            let base = batch[0].1;
            let o: Vec<Value> = batch.drain(..).map(|(mut v, t)| { if let Some(a) = v.as_array_mut() { a.push(json!((t - base) as i64)); } v }).collect();
            flushed = now;
            if ws.send(tungstenite::Message::text(json!({"t": "state", "time": base, "o": o}).to_string())).is_err() { break; }
        }
        let _ = ws.flush();
        match ws.read() {
            Ok(tungstenite::Message::Text(t)) => {
                if t.len() > MAX_MESSAGE { let _ = tx.send(Out::Text(json!({"t": "error", "why": "message too big"}).to_string())); continue; }
                let Ok(m) = serde_json::from_str::<Value>(&t) else { let _ = tx.send(Out::Text(json!({"t": "error", "why": "not JSON"}).to_string())); continue };
                handle(&mut hub.lock().unwrap(), &mut me, &tx, &m, ms(start));
            }
            Ok(tungstenite::Message::Close(_)) => break,
            Ok(_) => {}
            Err(tungstenite::Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(_) => break,
        }
    }
    if let Some((room, id)) = me { leave(&mut hub.lock().unwrap(), &room, &id); }
}

fn leave(hub: &mut Hub, room: &str, id: &str) {
    let Some(r) = hub.rooms.get_mut(room) else { return };
    let was = r.host().to_string();
    r.peers.retain(|p| p.id != id);
    if r.peers.is_empty() { if r.kept { r.owners.clear(); r.spawned.clear(); r.last.clear(); } else { hub.rooms.remove(room); } return; }
    // What the player made leaves with them, unless it was made to stay; what they took goes back to the host.
    let theirs: Vec<(String, bool)> = r.spawned.iter().filter(|(n, _)| r.owners.get(*n).is_some_and(|o| o == id)).map(|(n, s)| (n.clone(), s.2)).collect();
    for (n, keep) in theirs {
        if keep { continue; }
        r.spawned.remove(&n);
        r.last.remove(&n);
        r.all(&json!({"t": "despawn", "nid": n}));
    }
    r.owners.retain(|_, o| o != id);
    let host = r.host().to_string();
    r.all(&json!({"t": "left", "peer": id, "host": host}));
    if host != was { r.all(&json!({"t": "host", "peer": host})); }
}

fn handle(hub: &mut Hub, me: &mut Option<(String, String)>, tx: &Sender<Out>, m: &Value, now: f64) {
    let kind = m["t"].as_str().unwrap_or("");
    let say = |v: Value| { let _ = tx.send(Out::Text(v.to_string())); };
    let err = |why: &str| say(json!({"t": "error", "why": why}));
    match kind {
        "ping" => return say(json!({"t": "pong", "c": m["c"], "time": now})),
        "open" => {
            let Some(room) = m["room"].as_str().filter(|r| !r.is_empty() && r.len() <= 64) else { return err("open needs a room name (1 to 64 characters)") };
            hub.rooms.entry(room.into()).or_default().kept = true;
            return say(json!({"t": "opened", "room": room}));
        }
        "rooms" => {
            let mut list: Vec<Value> = hub.rooms.iter().map(|(n, r)| json!({"room": n, "players": r.peers.iter().map(|p| json!({"id": p.id, "name": p.name})).collect::<Vec<_>>()})).collect();
            list.sort_by(|a, b| a["room"].as_str().cmp(&b["room"].as_str()));
            return say(json!({"t": "rooms", "list": list}));
        }
        "join" => {
            let Some(room) = m["room"].as_str().filter(|r| !r.is_empty() && r.len() <= 64) else { return err("join needs a room name (1 to 64 characters)") };
            if m["new"] == true && hub.rooms.contains_key(room) { return err(&format!("room '{room}' already exists")); }
            if let Some((r, id)) = me.take() { leave(hub, &r, &id); }
            if hub.rooms.get(room).is_some_and(|r| r.peers.len() >= MAX_PEERS) { return err("the room is full"); }
            hub.next += 1;
            let id = format!("p{}", hub.next);
            let name: String = m["name"].as_str().unwrap_or("").chars().take(32).collect();
            let r = hub.rooms.entry(room.to_string()).or_default();
            r.peers.push(Peer { id: id.clone(), name: name.clone(), tx: tx.clone() });
            let spawned: Vec<Value> = r.spawned.iter().map(|(n, (tpl, p, keep))| json!({"nid": n, "tpl": tpl, "owner": r.owner(n), "p": p, "keep": keep})).collect();
            let states: Vec<Value> = r.last.values().cloned().collect();
            r.send(&id, &json!({"t": "welcome", "v": VERSION, "room": room, "you": id, "host": r.host(), "time": now,
                "peers": r.peers.iter().map(|p| json!({"id": p.id, "name": p.name})).collect::<Vec<_>>(),
                "owners": r.owners, "spawned": spawned, "vars": r.vars, "o": states}));
            r.others(&id, &json!({"t": "joined", "peer": {"id": id, "name": name}}));
            *me = Some((room.to_string(), id));
            return;
        }
        _ => {}
    }
    let Some((room, id)) = me.clone() else { return err("join a room first") };
    if kind == "leave" { leave(hub, &room, &id); *me = None; return; }
    let Some(r) = hub.rooms.get_mut(&room) else { return };
    match kind {
        "state" => {
            // Only the owner of an object moves it.
            for s in m["o"].as_array().into_iter().flatten() {
                let Some(n) = s[0].as_str() else { continue };
                if r.owner(n) != id { continue; }
                r.last.insert(n.into(), s.clone());
                for p in &r.peers { if p.id != id { let _ = p.tx.send(Out::State(s.clone(), now)); } }
            }
        }
        "spawn" => {
            let Some(n) = m["nid"].as_str() else { return err("spawn needs nid") };
            if r.spawned.contains_key(n) { return err("that nid already exists"); }
            r.spawned.insert(n.into(), (m["tpl"].as_str().unwrap_or("").into(), m["p"].clone(), m["keep"] == true));
            r.owners.insert(n.into(), id.clone());
            r.others(&id, &json!({"t": "spawn", "nid": n, "tpl": m["tpl"], "owner": id, "p": m["p"], "keep": m["keep"] == true}));
        }
        "despawn" => {
            let Some(n) = m["nid"].as_str() else { return };
            if r.owner(n) != id { return err("only the owner removes it"); }
            r.spawned.remove(n);
            r.owners.remove(n);
            r.last.remove(n);
            r.others(&id, &json!({"t": "despawn", "nid": n}));
        }
        "own" => {
            let Some(n) = m["nid"].as_str() else { return };
            r.owners.insert(n.into(), id.clone());
            r.all(&json!({"t": "owner", "nid": n, "owner": id}));
        }
        "fix" => {
            // The host puts an object back where it should be (a respawn, a cheat): it goes to the owner.
            let Some(n) = m["nid"].as_str() else { return };
            if r.host() != id { return err("only the host corrects objects"); }
            let o = r.owner(n).to_string();
            r.send(&o, &json!({"t": "fix", "nid": n, "p": m["p"]}));
        }
        "set" | "add" => {
            let Some(k) = m["k"].as_str().filter(|k| !k.is_empty() && k.len() <= 64) else { return err("a room value needs a name (1 to 64 characters)") };
            if !r.vars.contains_key(k) && r.vars.len() >= MAX_VARS { return err("too many room values"); }
            let v = if kind == "set" { m["v"].clone() } else {
                let s = r.vars.get(k).and_then(Value::as_f64).unwrap_or(0.0) + m["n"].as_f64().unwrap_or(0.0);
                if s.fract() == 0.0 && s.abs() < 9e15 { json!(s as i64) } else { json!(s) }
            };
            r.vars.insert(k.into(), v.clone());
            r.all(&json!({"t": "var", "k": k, "v": v, "by": id}));
        }
        "msg" => {
            let out = json!({"t": "msg", "from": id, "d": m["d"]});
            match m["to"].as_str() { Some(to) => r.send(to, &out), None => r.others(&id, &out) }
        }
        _ => err(&format!("unknown message '{kind}'")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    type Ws = tungstenite::WebSocket<tungstenite::stream::MaybeTlsStream<TcpStream>>;

    fn client(port: u16) -> Ws {
        let (ws, _) = tungstenite::connect(format!("ws://127.0.0.1:{port}/")).unwrap();
        if let tungstenite::stream::MaybeTlsStream::Plain(s) = ws.get_ref() { s.set_read_timeout(Some(Duration::from_secs(3))).unwrap(); }
        ws
    }
    fn say(ws: &mut Ws, v: Value) { ws.send(tungstenite::Message::text(v.to_string())).unwrap(); }
    fn hear(ws: &mut Ws, kind: &str) -> Value {
        loop {
            let m: Value = serde_json::from_str(ws.read().unwrap().to_text().unwrap()).unwrap();
            if m["t"] == kind { return m; }
        }
    }

    #[test]
    fn rooms_authority_values_and_hand_over() {
        let s = serve("127.0.0.1:0").unwrap();
        let (mut a, mut b) = (client(s.port), client(s.port));
        say(&mut a, json!({"t": "join", "room": "r", "name": "Ana", "new": true}));
        let w = hear(&mut a, "welcome");
        assert_eq!((w["you"].as_str(), w["host"].as_str()), (Some("p1"), Some("p1")));
        say(&mut b, json!({"t": "join", "room": "r", "new": true}));
        assert_eq!(hear(&mut b, "error")["why"], "room 'r' already exists");
        say(&mut b, json!({"t": "rooms"}));
        assert_eq!(hear(&mut b, "rooms")["list"][0]["players"][0]["name"], "Ana");
        say(&mut b, json!({"t": "join", "room": "r", "name": "Bia"}));
        assert_eq!(hear(&mut b, "welcome")["host"], "p1");
        assert_eq!(hear(&mut a, "joined")["peer"]["name"], "Bia");
        // Scene objects belong to the host: a state from someone else is dropped.
        say(&mut b, json!({"t": "state", "o": [["box", 9, 9, 9, 0, 0, 0, 1]]}));
        say(&mut a, json!({"t": "state", "o": [["box", 1, 2, 3, 0, 0, 0, 1]]}));
        let st = hear(&mut b, "state");
        assert_eq!((st["o"].as_array().unwrap().len(), st["o"][0][1].as_i64()), (1, Some(1)));
        assert!(st["time"].as_f64().is_some() && st["o"][0][8].as_i64().is_some(), "{st}");
        // The server adds: both asking at once still count right.
        for _ in 0..5 { say(&mut a, json!({"t": "add", "k": "score", "n": 1})); say(&mut b, json!({"t": "add", "k": "score", "n": 2})); }
        let mut last = json!(null);
        for _ in 0..10 { last = hear(&mut b, "var"); }
        assert_eq!(last["v"], 15);
        // b takes the box: now only b moves it.
        say(&mut b, json!({"t": "own", "nid": "box"}));
        assert_eq!(hear(&mut a, "owner")["owner"], "p2");
        say(&mut a, json!({"t": "fix", "nid": "box", "p": [0, 0, 0]}));
        assert_eq!(hear(&mut b, "fix")["nid"], "box");
        say(&mut b, json!({"t": "fix", "nid": "box", "p": [0, 0, 0]}));
        assert_eq!(hear(&mut b, "error")["why"], "only the host corrects objects");
        say(&mut b, json!({"t": "spawn", "nid": "hero@p2", "tpl": "hero", "p": [0, 1, 0]}));
        say(&mut b, json!({"t": "spawn", "nid": "flag@p2", "tpl": "flag", "p": [0, 1, 0], "keep": true}));
        assert_eq!(hear(&mut a, "spawn")["owner"], "p2");
        say(&mut b, json!({"t": "msg", "d": {"hi": 1}}));
        assert_eq!(hear(&mut a, "msg")["d"]["hi"], 1);
        say(&mut a, json!({"t": "ping", "c": 5}));
        assert_eq!(hear(&mut a, "pong")["c"], 5);
        // A third joins late and gets what exists.
        let mut c = client(s.port);
        say(&mut c, json!({"t": "join", "room": "r"}));
        let w = hear(&mut c, "welcome");
        assert_eq!(w["spawned"].as_array().unwrap().len(), 2);
        assert_eq!((&w["owners"]["box"], &w["vars"]["score"]), (&json!("p2"), &json!(15)));
        // b leaves: its character goes away, the flag stays with the host, and the box goes back to the host.
        drop(b);
        assert_eq!(hear(&mut a, "despawn")["nid"], "hero@p2");
        assert_eq!(hear(&mut a, "left")["peer"], "p2");
        // The host leaves: c becomes the host.
        drop(a);
        assert_eq!(hear(&mut c, "host")["peer"], "p3");
        // The tools: a room opened ahead stays while empty.
        let url = format!("ws://127.0.0.1:{}", s.port);
        let v = rooms(&url, Some("lobby"), false).unwrap();
        assert_eq!(v["list"][0]["room"], "lobby", "{v}");
        assert_eq!(v["list"][1]["players"][0]["id"], "p3", "{v}");
        s.stop();
    }
}
