//! Real-time multiplayer over one WebSocket, with the protocol in docs/MULTIPLAYER.md (any server that speaks it
//! works; `forja room-server` is a minimal one).
//!
//! - Room: the script calls net_join(url, room). Everyone in the room sees the same shared objects (`net_sync`).
//! - Authority: each shared object has one owner, who moves it. Scene objects belong to the room host (the oldest
//!   player); net_spawn objects belong to who made them; net_take asks for one. The server has the last word, and
//!   it alone changes the room values (net_set, net_add), so a score is the same for everyone.
//! - Own objects run here with no wait (the player's own character answers at once: that is the prediction). When
//!   the host corrects one (net_correct), it slides to the right place in a few frames instead of jumping.
//!   net_take is predicted too: the object is ours right away and goes back if the server gives it to someone else.
//! - The others' objects are drawn `delay` seconds in the past, between two updates (interpolation), and continue
//!   with the last speed for a moment when an update is late.
//! - Bad network on purpose (net_simulate, FORJA_NET_DELAY, FORJA_NET_LOSS): delay each way and lost updates.
//!
//! LIGHTWEIGHT: with no room joined there is no resource, no thread and no system runs.
use crate::{core::NetSync, net, *};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Instant;

/// Seconds between pings (round trip and server clock).
const PING: f64 = 1.0;
/// Seconds without updates after which a still object sends one anyway (keeps late joiners right).
const KEEP: f64 = 1.0;
/// Longest a late object keeps moving with its last speed, in seconds.
const AHEAD: f64 = 0.25;
/// Updates kept per object.
const KEPT: usize = 32;
/// Seconds a corrected object takes to slide to where the host put it.
const FIX: f32 = 0.2;

/// What the script asked, done at the end of its step.
pub enum Ask {
    Join { url: String, room: String, name: String, create: bool },
    Leave,
    Rooms(String),
    Send { to: Option<String>, data: Value },
    Spawn { tpl: String, nid: String, at: Vec3 },
    Take(String),
    Set(String, Value),
    Add(String, f64),
    Correct(String, Vec3),
    Simulate(f32, f32),
}

/// What scripts read with net_me, net_peers, net_owner... Kept in the script state, updated by the room.
#[derive(Default, Clone)]
pub struct Mirror {
    pub on: bool,
    pub me: String,
    pub host: String,
    pub peers: Vec<(String, String)>,
    /// Owners other than the host.
    pub owners: HashMap<String, String>,
    /// Room values (net_get).
    pub vars: serde_json::Map<String, Value>,
    /// For on_net(kind, data), delivered to every script in the next step.
    pub events: Vec<(&'static str, Value)>,
    /// Ids already made with net_spawn here, to number the next one.
    pub made: u64,
    /// Last round trip to the server, in milliseconds.
    pub rtt: f64,
    /// Script fields shared by each object (net_sync.fields).
    pub fields: HashMap<String, Vec<String>>,
    /// Field values that arrived from the owner, written into `this` before the object's script runs.
    pub fields_in: HashMap<String, serde_json::Map<String, Value>>,
    /// Field values of our objects that changed, sent with the next update; and the last ones sent.
    pub fields_out: HashMap<String, serde_json::Map<String, Value>>,
    pub fields_sent: HashMap<String, serde_json::Map<String, Value>>,
    /// net_simulate called before joining: used when the room opens.
    pub sim_asked: Option<(f32, f32)>,
}
impl Mirror {
    pub fn owner(&self, nid: &str) -> &str { self.owners.get(nid).map_or(self.host.as_str(), |s| s.as_str()) }
    /// Single player (no room) counts as owning everything, so the same script works with and without a room.
    pub fn mine(&self, nid: &str) -> bool { !self.on || self.me.is_empty() || self.owner(nid) == self.me }
}

/// One update of a shared object, in server milliseconds.
#[derive(Clone, Copy, Debug)]
struct Snap { t: f64, pos: Vec3, rot: Quat }

/// A shared object.
#[derive(Component)]
pub struct Synced { def: NetSync, back: f64, next: f64, sent: Option<(Vec3, Quat, f64)>, buf: VecDeque<Snap>, anim: Option<(String, bool)>, fix: Option<(Vec3, f32)>,
    /// Animator parameters and the state of each layer, as last sent.
    machine: (Vec<(String, f32)>, Vec<String>) }
/// Someone else owns it: it follows the network. Keeps the body kind to give back when it is ours again.
#[derive(Component)]
pub struct Remote { body: Option<RigidBody>, smooth: bool }

pub fn attach(world: &mut World, e: Entity, id: &str, n: &NetSync) {
    if world.contains_resource::<EditMode>() { return; }
    world.entity_mut(e).insert(Synced { def: n.clone(), back: 0.0, next: 0.0, sent: None, buf: VecDeque::new(), anim: None, fix: None, machine: default() });
    if !n.fields.is_empty() { script::with(world, |s| { s.room.fields.insert(id.into(), n.fields.clone()); }); }
}

/// Counts for the run report and the bench.
#[derive(Default, Clone, Copy, Debug)]
pub struct Stats { pub sent: u64, pub got: u64, pub bytes_out: u64, pub bytes_in: u64, pub rtt_ms: f64, pub states_in: u64, pub dropped: u64 }

#[derive(Resource)]
pub struct Room {
    url: String, room: String, name: String, create: bool,
    tx: Sender<net::Out>, rx: std::sync::Mutex<Receiver<(&'static str, net::Data)>>,
    start: Instant,
    open: bool,
    me: String, host: String, peers: Vec<(String, String)>, owners: HashMap<String, String>, vars: serde_json::Map<String, Value>,
    /// Server time minus local time, from the ping with the shortest round trip among the last ones.
    offset: Option<f64>, pings: VecDeque<(f64, f64)>, ping_at: f64,
    /// Objects made here with net_spawn, to tell the others when they are destroyed.
    made: Vec<String>,
    /// Remote spawns that wait for the end of the step: id, template, owner, place.
    spawns: Vec<(String, String, String, Vec3)>, gone: Vec<String>, fixes: Vec<(String, Vec3)>,
    /// States that arrived, applied in the step.
    states: Vec<(f64, Value)>,
    events: Vec<(&'static str, Value)>,
    changed: bool,
    /// Bad network on purpose: milliseconds added each way and share of updates lost.
    sim: (f32, f32), rng: u64, out_q: VecDeque<(f64, String)>, in_q: VecDeque<(f64, Value)>,
    /// How late updates arrive, in ms (rises fast, falls slowly). The others are drawn at least this far back, so a
    /// slow connection still draws between two updates instead of guessing ahead.
    lag: f64,
    /// Local clock in ms: the game's real-time clock (Time<Real>), read once per frame. On a device it is the wall
    /// clock; in `forja run` it walks exactly one step per frame, so what is drawn matches what the scripts see.
    clock: f64,
    /// Server clock offset as used for drawing: follows `offset` at most 0.6 ms per frame.
    off_view: Option<f64>,
    pub stats: Stats,
}

fn env(k: &str) -> f32 { std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(0.0) }

impl Room {
    fn now(&self) -> f64 { self.clock }
    /// 0 to 1, always the same sequence (splitmix64): a lost update is lost in every run.
    fn random(&mut self) -> f32 {
        self.rng = self.rng.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }
    fn send(&mut self, v: Value) {
        if droppable(&v) && self.sim.1 > 0.0 && self.random() < self.sim.1 { self.stats.dropped += 1; return; }
        let t = v.to_string();
        self.stats.sent += 1;
        self.stats.bytes_out += t.len() as u64;
        if self.sim.0 > 0.0 { let due = self.now() + self.sim.0 as f64; self.out_q.push_back((due, t)); } else { let _ = self.tx.send(net::Out::Send(tungstenite::Message::text(t))); }
    }
    fn flush(&mut self) {
        let now = self.now();
        while self.out_q.front().is_some_and(|m| m.0 <= now) {
            let (_, t) = self.out_q.pop_front().unwrap();
            let _ = self.tx.send(net::Out::Send(tungstenite::Message::text(t)));
        }
    }
    fn owner(&self, nid: &str) -> &str { self.owners.get(nid).map_or(self.host.as_str(), |s| s.as_str()) }
    fn mine(&self, nid: &str) -> bool { !self.me.is_empty() && self.owner(nid) == self.me }
    pub fn me(&self) -> &str { &self.me }
    pub fn delay(&self) -> f32 { self.sim.0 }
    /// Seconds since the connection started.
    pub fn secs(&self) -> f64 { self.start.elapsed().as_secs_f64() }
    /// How far back the others are drawn now, in ms (at least net_sync.delay).
    pub fn lag(&self) -> f64 { self.lag }

    fn hear(&mut self, m: Value) {
        let kind = m["t"].as_str().unwrap_or("");
        let peer = |v: &Value| (v["id"].as_str().unwrap_or("").to_string(), v["name"].as_str().unwrap_or("").to_string());
        let spawn = |s: &Value| (s["nid"].as_str().unwrap_or("").to_string(), s["tpl"].as_str().unwrap_or("").to_string(), s["owner"].as_str().unwrap_or("").to_string(), vec3(&s["p"]));
        match kind {
            "welcome" => {
                self.me = m["you"].as_str().unwrap_or("").into();
                self.host = m["host"].as_str().unwrap_or("").into();
                self.peers = m["peers"].as_array().into_iter().flatten().map(peer).collect();
                self.owners = m["owners"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect();
                self.vars = m["vars"].as_object().cloned().unwrap_or_default();
                if self.offset.is_none() && let Some(t) = m["time"].as_f64() { self.offset = Some(t - self.now()); }
                for s in m["spawned"].as_array().into_iter().flatten() { self.spawns.push(spawn(s)); }
                if let Some(t) = m["time"].as_f64() { for o in m["o"].as_array().into_iter().flatten() { self.states.push((t, o.clone())); } }
                self.events.push(("joined", json!({"me": self.me, "host": self.host, "room": m["room"], "peers": self.peers.iter().map(|p| json!({"id": p.0, "name": p.1})).collect::<Vec<_>>()})));
                self.changed = true;
            }
            "joined" => { let p = peer(&m["peer"]); self.events.push(("peer_joined", json!({"id": p.0, "name": p.1}))); self.peers.push(p); self.changed = true; }
            "left" => {
                let id = m["peer"].as_str().unwrap_or("").to_string();
                self.peers.retain(|p| p.0 != id);
                self.owners.retain(|_, o| *o != id);
                if let Some(h) = m["host"].as_str() { self.host = h.into(); }
                self.events.push(("peer_left", id.into()));
                self.changed = true;
            }
            "host" => { self.host = m["peer"].as_str().unwrap_or("").into(); self.events.push(("host", self.host.clone().into())); self.changed = true; }
            "owner" => {
                let (n, o) = (m["nid"].as_str().unwrap_or("").to_string(), m["owner"].as_str().unwrap_or("").to_string());
                self.events.push(("owner", json!({"id": n, "owner": o})));
                self.owners.insert(n, o);
                self.changed = true;
            }
            "spawn" => self.spawns.push(spawn(&m)),
            "despawn" => if let Some(n) = m["nid"].as_str() { self.gone.push(n.into()); self.owners.remove(n); },
            "fix" => if let Some(n) = m["nid"].as_str() { self.fixes.push((n.into(), vec3(&m["p"]))); },
            "var" => {
                let k = m["k"].as_str().unwrap_or("").to_string();
                self.vars.insert(k.clone(), m["v"].clone());
                self.events.push(("var", json!({"key": k, "value": m["v"], "by": m["by"]})));
                self.changed = true;
            }
            "rooms" => self.events.push(("rooms", m["list"].clone())),
            "state" => {
                let t = m["time"].as_f64().unwrap_or(0.0);
                if self.offset.is_none() { self.offset = Some(t - self.now()); }
                for o in m["o"].as_array().into_iter().flatten() {
                    // The server puts how many milliseconds after `time` each update arrived as the last number.
                    let mut o = o.clone();
                    let dt = match o.as_array_mut() { Some(a) if a.len() >= 9 && a.last().is_some_and(Value::is_number) => a.pop().and_then(|v| v.as_f64()).unwrap_or(0.0), _ => 0.0 };
                    self.states.push((t + dt, o));
                }
            }
            "msg" => self.events.push(("message", json!({"from": m["from"], "data": m["d"]}))),
            "pong" => if let (Some(c), Some(t)) = (m["c"].as_f64(), m["time"].as_f64()) {
                let now = self.now();
                let rtt = (now - c).max(0.0);
                if self.pings.len() >= 8 { self.pings.pop_front(); }
                self.pings.push_back((rtt, t - (c + rtt / 2.0)));
                // The shortest round trip of the last few: the least disturbed measure, and recent enough to follow a
                // game that runs a little slower than the server.
                let best = self.pings.iter().rev().take(4).min_by(|a, b| a.0.total_cmp(&b.0)).copied().unwrap();
                self.offset = Some(best.1);
                self.stats.rtt_ms = rtt;
                self.changed = true;
            },
            "error" => self.events.push(("error", m["why"].clone())),
            _ => {}
        }
    }
}

/// Only plain position updates may be lost on a bad network: the next one replaces them. Field values and
/// animations ride on the same message but are always delivered, like messages and room values.
fn droppable(m: &Value) -> bool { m["t"] == "state" && m["o"].as_array().is_some_and(|o| o.iter().all(|e| !e.as_array().is_some_and(|a| a.iter().any(Value::is_object)))) }
fn vec3(v: &Value) -> Vec3 { Vec3::new(v[0].as_f64().unwrap_or(0.0) as f32, v[1].as_f64().unwrap_or(0.0) as f32, v[2].as_f64().unwrap_or(0.0) as f32) }
/// Rounded for the wire: centimeters for positions, 3 digits for rotations. Shorter messages, same look.
fn rnd(v: f32, k: f64) -> Value { let x = (v as f64 * k).round() / k; if x.fract() == 0.0 { json!(x as i64) } else { json!(x) } }
fn pos(p: Vec3) -> [Value; 3] { [rnd(p.x, 100.0), rnd(p.y, 100.0), rnd(p.z, 100.0)] }

pub fn plugin(app: &mut App) {
    app.add_systems(FixedUpdate, step.after(script::run).after(nav::run).run_if(resource_exists::<Room>))
        .add_systems(PostUpdate, smooth.before(TransformSystems::Propagate).run_if(resource_exists::<Room>));
}

fn connect(world: &mut World, url: String, room: String, name: String, create: bool) {
    let (tx, out) = channel();
    let (emit, rx) = channel();
    let u = url.clone();
    if let Err(e) = std::thread::Builder::new().name("forja-room".into()).spawn(move || net::socket(&u, out, &|k, d| { let _ = emit.send((k, d)); })) {
        script::with(world, |s| s.room.events.push(("error", format!("couldn't open the connection: {e}").into())));
        return;
    }
    let clock = world.get_resource::<Time<Real>>().map_or(0.0, |t| t.elapsed_secs_f64() * 1000.0);
    let sim = script::with(world, |s| { s.room.on = true; s.room.sim_asked.take() }).unwrap_or((env("FORJA_NET_DELAY"), env("FORJA_NET_LOSS")));
    world.insert_resource(Room { url, room, name, create, tx, rx: std::sync::Mutex::new(rx), start: Instant::now(), open: false, me: String::new(), host: String::new(), peers: vec![],
        owners: HashMap::default(), vars: default(), offset: None, pings: VecDeque::new(), ping_at: 0.0, made: vec![], spawns: vec![], gone: vec![], fixes: vec![], states: vec![],
        events: vec![], changed: true, sim: (sim.0.clamp(0.0, 5000.0), sim.1.clamp(0.0, 1.0)), rng: 7, out_q: VecDeque::new(), in_q: VecDeque::new(), lag: 0.0, clock, off_view: None, stats: Stats::default() });
}

/// Applies what the script asked (script.rs calls it at the end of the script step).
pub fn ask(world: &mut World, a: Ask) {
    match a {
        Ask::Join { url, room, name, create } => {
            if let Some(mut r) = world.get_resource_mut::<Room>() && r.url == url {
                // Same server: just change room.
                (r.room, r.name, r.create) = (room.clone(), name.clone(), create);
                let mut m = json!({"t": "join", "room": room, "name": name});
                if create { m["new"] = true.into(); }
                r.send(m);
                return;
            }
            leave(world);
            connect(world, url, room, name, create);
        }
        Ask::Rooms(url) => {
            if world.get_resource::<Room>().is_none_or(|r| r.url != url) { leave(world); connect(world, url, String::new(), String::new(), false); }
            if let Some(mut r) = world.get_resource_mut::<Room>() { r.send(json!({"t": "rooms"})); }
        }
        Ask::Leave => { leave(world); }
        Ask::Simulate(d, l) => {
            let sim = (d.clamp(0.0, 5000.0), l.clamp(0.0, 1.0));
            match world.get_resource_mut::<Room>() { Some(mut r) => r.sim = sim, None => script::with(world, |s| s.room.sim_asked = Some(sim)) }
        }
        Ask::Take(nid) => {
            let free = world.resource::<Index>().0.get(&nid).and_then(|e| world.get::<Synced>(*e)).map(|s| s.def.transfer);
            let Some(mut r) = world.get_resource_mut::<Room>() else { return };
            // The script already counts it as ours; `changed` puts the real owners back if it can't be taken.
            r.changed = true;
            if free != Some(true) {
                r.events.push(("error", format!("net_take: '{nid}' {}", if free.is_none() { "has no net_sync" } else { "has transfer off" }).into()));
                return;
            }
            let me = r.me.clone();
            r.owners.insert(nid.clone(), me);
            r.send(json!({"t": "own", "nid": nid}));
        }
        Ask::Spawn { tpl, nid, at } => {
            let keep = world.resource::<Index>().0.get(&nid).and_then(|e| world.get::<Synced>(*e)).is_some_and(|s| s.def.on_leave == core::NetLeave::Host);
            let Some(mut r) = world.get_resource_mut::<Room>() else { return };
            r.made.push(nid.clone());
            let me = r.me.clone();
            r.owners.insert(nid.clone(), me);
            r.send(json!({"t": "spawn", "nid": nid, "tpl": tpl, "p": pos(at), "keep": keep}));
        }
        a => {
            let Some(mut r) = world.get_resource_mut::<Room>() else { return };
            match a {
                Ask::Send { to, data } => {
                    let mut m = json!({"t": "msg", "d": data});
                    if let Some(to) = to { m["to"] = to.into(); }
                    r.send(m);
                }
                Ask::Set(k, v) => r.send(json!({"t": "set", "k": k, "v": v})),
                Ask::Add(k, n) => r.send(json!({"t": "add", "k": k, "n": n})),
                Ask::Correct(nid, at) => r.send(json!({"t": "fix", "nid": nid, "p": pos(at)})),
                _ => {}
            }
        }
    }
}

/// Leaves the room and closes the connection. Shared objects go back to being plain local objects.
pub fn leave(world: &mut World) {
    let Some(mut r) = world.remove_resource::<Room>() else { return };
    r.sim = (0.0, 0.0);
    let q: Vec<String> = r.out_q.drain(..).map(|m| m.1).collect();
    for t in q { let _ = r.tx.send(net::Out::Send(tungstenite::Message::text(t))); }
    let _ = r.tx.send(net::Out::Send(tungstenite::Message::text(json!({"t": "leave"}).to_string())));
    let _ = r.tx.send(net::Out::Close);
    let back: Vec<(Entity, Option<RigidBody>, bool)> = world.query::<(Entity, &Remote)>().iter(world).map(|(e, x)| (e, x.body, x.smooth)).collect();
    for (e, b, s) in back { give_back(world, e, b, s); }
    script::with(world, |s| {
        let m = std::mem::take(&mut s.room);
        s.room = Mirror { events: m.events, made: m.made, fields: m.fields, ..default() };
        s.room.events.push(("left", Value::Null));
    });
}

fn give_back(world: &mut World, e: Entity, body: Option<RigidBody>, smooth: bool) {
    let mut w = world.entity_mut(e);
    w.remove::<Remote>();
    if let Some(b) = body { w.insert(b); }
    if smooth { w.insert(TransformInterpolation); }
}

/// The network step: what arrived, who owns what, and the updates of what is ours.
fn step(world: &mut World) {
    let t0 = Instant::now();
    let dt = world.resource::<Time<Fixed>>().timestep().as_secs_f32();
    let clock = world.resource::<Time<Real>>().elapsed_secs_f64() * 1000.0;
    world.resource_mut::<Room>().clock = clock;
    // Field values of our objects that changed in the script step.
    // Field values of our objects: what changed, and all of them for the keep-alive (an update can be lost).
    let (mut fields_out, fields_all) = script::with(world, |s| (std::mem::take(&mut s.room.fields_out), if s.room.fields.is_empty() { default() } else { s.room.fields_sent.clone() }));
    world.resource_scope(|world, mut room: Mut<Room>| {
        let r = &mut *room;
        let got: Vec<_> = r.rx.get_mut().map(|x| x.try_iter().collect()).unwrap_or_default();
        let now = r.now();
        for (kind, data) in got {
            match kind {
                "open" => {
                    r.open = true;
                    if !r.room.is_empty() {
                        let mut m = json!({"t": "join", "room": r.room, "name": r.name});
                        if r.create { m["new"] = true.into(); }
                        r.send(m);
                    }
                }
                "message" => if let net::Data::Text(t) = data {
                    r.stats.got += 1;
                    r.stats.bytes_in += t.len() as u64;
                    let Ok(m) = serde_json::from_str::<Value>(&t) else { continue };
                    if droppable(&m) && r.sim.1 > 0.0 && r.random() < r.sim.1 { r.stats.dropped += 1; continue; }
                    let due = now + r.sim.0 as f64;
                    r.in_q.push_back((due, m));
                },
                "error" => {
                    // It reconnects by itself and joins again (with a new id).
                    r.open = false;
                    r.me.clear();
                    r.changed = true;
                    r.events.push(("error", match data { net::Data::Text(t) => t.into(), _ => Value::Null }));
                }
                "closed" => { r.open = false; }
                _ => {}
            }
        }
        while r.in_q.front().is_some_and(|m| m.0 <= now) { let m = r.in_q.pop_front().unwrap().1; r.hear(m); }
        if r.open && now - r.ping_at > PING * 1000.0 { r.ping_at = now; let m = json!({"t": "ping", "c": now}); r.send(m); }

        // Objects made or removed by the others.
        for (nid, tpl, owner, at) in std::mem::take(&mut r.spawns) {
            if world.resource::<Index>().0.contains_key(&nid) { continue; }
            r.owners.insert(nid.clone(), owner);
            spawn::template(world, &tpl, &nid, at);
            if !world.resource::<Index>().0.contains_key(&nid) { r.events.push(("error", format!("there is no template '{tpl}' for '{nid}' (an object with active: false in this scene)").into())); continue; }
            script::with(world, |s| s.adopt(&nid, at));
            r.events.push(("spawned", json!({"id": nid, "owner": r.owner(&nid)})));
        }
        for nid in std::mem::take(&mut r.gone) {
            r.events.push(("despawned", nid.clone().into()));
            script::with(world, |s| s.remove(&nid));
        }
        // Ours that the script destroyed: tell the others.
        let ix = world.resource::<Index>();
        let lost: Vec<String> = r.made.iter().filter(|n| !ix.0.contains_key(*n)).cloned().collect();
        if !lost.is_empty() {
            r.made.retain(|n| !lost.contains(n));
            for n in lost { r.owners.remove(&n); r.send(json!({"t": "despawn", "nid": n})); }
        }
        // The host put one of ours somewhere else: it slides there.
        for (nid, at) in std::mem::take(&mut r.fixes) {
            if let Some(e) = world.resource::<Index>().0.get(&nid).copied() && let Some(mut s) = world.get_mut::<Synced>(e) { s.fix = Some((at, FIX)); }
        }

        // Who follows the network and who is ours.
        let mut flip: Vec<(Entity, bool)> = vec![];
        for (e, o, remote) in world.query_filtered::<(Entity, &Obj, Has<Remote>), With<Synced>>().iter(world) {
            let theirs = !r.me.is_empty() && !r.mine(&o.def.id);
            if theirs != remote { flip.push((e, theirs)); }
        }
        let render = r.offset.map(|o| now + o);
        for (e, theirs) in flip {
            if theirs {
                let body = world.get::<RigidBody>(e).copied();
                let smooth = world.get::<TransformInterpolation>(e).is_some();
                let here = world.get::<Transform>(e).map(|t| (t.translation, t.rotation));
                let mut w = world.entity_mut(e);
                w.insert(Remote { body, smooth });
                w.remove::<TransformInterpolation>();
                if body.is_some_and(|b| b.is_dynamic()) { w.insert(RigidBody::Kinematic); }
                if let Some(mut v) = w.get_mut::<LinearVelocity>() { v.0 = Vec3::ZERO; }
                if let Some(mut v) = w.get_mut::<AngularVelocity>() { v.0 = Vec3::ZERO; }
                // It starts from where it is: the first update from the new owner blends in, with no jump.
                if let (Some(mut s), Some((p, q)), Some(t)) = (w.get_mut::<Synced>(), here, render) {
                    s.buf.clear();
                    let back = s.def.delay as f64 * 1000.0;
                    s.buf.push_back(Snap { t: t - back, pos: p, rot: q });
                }
            } else {
                let x = world.get::<Remote>(e).map(|x| (x.body, x.smooth)).unwrap_or_default();
                give_back(world, e, x.0, x.1);
                if let Some(mut s) = world.get_mut::<Synced>(e) { s.buf.clear(); s.sent = None; }
            }
        }

        // Updates that arrived, into each object's line.
        let states = std::mem::take(&mut r.states);
        if !states.is_empty() {
            let mut fields_in: Vec<(String, serde_json::Map<String, Value>)> = vec![];
            for (t, o) in states {
                r.stats.states_in += 1;
                let Some(nid) = o[0].as_str() else { continue };
                let Some(e) = world.resource::<Index>().0.get(nid).copied() else { continue };
                if r.mine(nid) { continue; }
                let f = |i: usize| o[i].as_f64().unwrap_or(0.0) as f32;
                let snap = Snap { t, pos: Vec3::new(f(1), f(2), f(3)), rot: Quat::from_xyzw(f(4), f(5), f(6), f(7)).normalize() };
                if !snap.pos.is_finite() || !snap.rot.is_finite() { continue; }
                if let Some(off) = r.offset {
                    let late = (now + off - t).max(0.0);
                    r.lag += (late - r.lag) * if late > r.lag { 0.2 } else { 0.02 };
                }
                let extra = &o[8];
                if let Some(mut s) = world.get_mut::<Synced>(e) {
                    // Two updates stamped in the same millisecond (one batch): the newest replaces the other. Older: dropped.
                    match s.buf.back() {
                        Some(b) if snap.t < b.t => {}
                        Some(b) if snap.t - b.t < 1.0 => { *s.buf.back_mut().unwrap() = snap; }
                        _ => { if s.buf.len() >= KEPT { s.buf.pop_front(); } s.buf.push_back(snap); }
                    }
                }
                if let Some(m) = extra["f"].as_object() { fields_in.push((nid.into(), m.clone())); }
                if let Some(a) = extra["a"].as_str() && let Some(mut x) = world.get_mut::<anim::Anim>(e) { x.play(a, 0.2, extra["o"] == true); }
                // Animator: the owner's parameters (a trigger arrives as 1), and its state when ours went elsewhere.
                for (k, v) in extra["p"].as_object().into_iter().flatten() { if let Some(v) = v.as_f64() { let _ = animator::set_param(world, e, k, v as f32); } }
                if let Some(want) = extra["s"].as_array() {
                    let now: Vec<String> = animator::live(world, e).map(|l| l.layers.into_iter().map(|x| x.state).collect()).unwrap_or_default();
                    for (i, w) in want.iter().enumerate() {
                        if let Some(w) = w.as_str() && now.get(i).is_some_and(|n| n != w) { let _ = animator::play_state(world, e, i, w, 0.15); }
                    }
                }
            }
            if !fields_in.is_empty() {
                script::with(world, |s| for (id, m) in fields_in { s.room.fields_in.entry(id).or_default().extend(m); });
            }
        }

        // Ours: corrections, then send what moved, at each object's rate.
        if r.open && !r.me.is_empty() {
            let secs = now / 1000.0;
            let mut out = vec![];
            // Animator of our objects (parameters and states): read before the loop, it needs the world.
            let ours: Vec<Entity> = world.query_filtered::<(Entity, &Synced), Without<Remote>>().iter(world).filter(|x| x.1.def.animation).map(|x| x.0).collect();
            let lives: HashMap<Entity, animator::Live> = ours.into_iter().filter_map(|e| Some((e, animator::live(world, e)?))).collect();
            for (ent, o, mut t, mut s, a) in world.query_filtered::<(Entity, &Obj, &mut Transform, &mut Synced, Option<&anim::Anim>), Without<Remote>>().iter_mut(world) {
                if let Some((to, left)) = s.fix {
                    let k = (dt / left.max(dt)).min(1.0);
                    t.translation = t.translation.lerp(to, k);
                    s.fix = (left > dt).then_some((to, left - dt));
                }
                if secs < s.next || !r.mine(&o.def.id) { continue; }
                let (p, q) = (t.translation, t.rotation);
                let fields = fields_out.remove(&o.def.id);
                let fields = fields.as_ref();
                let clip = a.filter(|_| s.def.animation).map(|a| (a.name.clone(), a.once()));
                let keep = s.sent.is_none_or(|(_, _, at)| secs - at > KEEP);
                let live = lives.get(&ent);
                let states: Vec<String> = live.map(|l| l.layers.iter().map(|x| x.state.clone()).collect()).unwrap_or_default();
                let params: Vec<(String, f32)> = live.map(|l| l.params.clone()).unwrap_or_default();
                let changed: Vec<&(String, f32)> = params.iter().filter(|(k, v)| keep || s.machine.0.iter().find(|x| &x.0 == k).is_none_or(|x| x.1 != *v)).collect();
                let machine = !changed.is_empty() || states != s.machine.1;
                let moved = keep || s.sent.is_some_and(|(a, b, _)| a.distance(p) > 0.005 || b.angle_between(q) > 0.002) || fields.is_some() || clip != s.anim || machine;
                if !moved { continue; }
                s.next = secs + 1.0 / s.def.rate.clamp(1.0, 60.0) as f64;
                s.sent = Some((p, q, secs));
                let mut e = vec![json!(o.def.id)];
                e.extend(pos(p));
                e.extend([rnd(q.x, 1000.0), rnd(q.y, 1000.0), rnd(q.z, 1000.0), rnd(q.w, 1000.0)]);
                let mut extra = serde_json::Map::new();
                let all = if keep { fields_all.get(&o.def.id) } else { None };
                if let Some(f) = all.or(fields) { extra.insert("f".into(), f.clone().into()); }
                if (keep || clip != s.anim) && let Some((n, once)) = &clip && !n.is_empty() {
                    extra.insert("a".into(), n.clone().into());
                    if *once { extra.insert("o".into(), true.into()); }
                }
                s.anim = clip;
                if !changed.is_empty() { extra.insert("p".into(), changed.iter().map(|(k, v)| (k.clone(), rnd(*v, 1000.0))).collect::<serde_json::Map<_, _>>().into()); }
                if (keep || states != s.machine.1) && !states.is_empty() { extra.insert("s".into(), json!(states)); }
                s.machine = (params, states);
                if !extra.is_empty() { e.push(extra.into()); }
                out.push(Value::Array(e));
            }
            if !out.is_empty() { r.send(json!({"t": "state", "o": out})); }
        }
        // Fields not sent yet (the object waits for its rate) go with a later update.
        if !fields_out.is_empty() { script::with(world, |s| for (id, m) in fields_out { let e = s.room.fields_out.entry(id).or_default(); for (k, v) in m { e.entry(k).or_insert(v); } }); }
        r.flush();

        // What scripts read.
        let events = std::mem::take(&mut r.events);
        if r.changed || !events.is_empty() {
            r.changed = false;
            script::with(world, |s| {
                let m = &mut s.room;
                (m.on, m.me, m.host, m.peers, m.owners, m.vars, m.rtt) = (true, r.me.clone(), r.host.clone(), r.peers.clone(), r.owners.clone(), r.vars.clone(), r.stats.rtt_ms);
                m.events.extend(events);
            });
        }
    });
    if let Some(mut t) = world.get_resource_mut::<crate::auto::Timing>() { t.net += t0.elapsed(); }
}

/// The others' objects, drawn a little in the past between two updates.
fn smooth(mut room: ResMut<Room>, time: Res<Time<Real>>, mut q: Query<(&mut Transform, &mut Synced), With<Remote>>) {
    room.clock = time.elapsed_secs_f64() * 1000.0;
    let Some(off) = room.offset else { return };
    let view = room.clock;
    // A better clock estimate or a slower connection changes where the others are drawn little by little (under 4%
    // of their speed), never in one frame.
    let off = match room.off_view { Some(o) if (o - off).abs() < 200.0 => o + (off - o).clamp(-0.6, 0.6), _ => off };
    room.off_view = Some(off);
    let (now, lag) = (view + off, room.lag);
    for (mut t, mut s) in &mut q {
        let want = (s.def.delay.clamp(0.0, 1.0) as f64 * 1000.0).max(lag + 1000.0 / s.def.rate.clamp(1.0, 60.0) as f64 + 10.0).min(1500.0);
        s.back = if s.back <= 0.0 || (s.back - want).abs() > 300.0 { want } else { s.back + (want - s.back).clamp(-0.6, 0.6) };
        let at = now - s.back;
        let Some((pos, rot)) = sample(&mut s.buf, at) else { continue };
        t.translation = pos;
        t.rotation = rot;
    }
}

/// Where the object was at server time `at`: between the two updates around it, or ahead with the last speed.
fn sample(buf: &mut VecDeque<Snap>, at: f64) -> Option<(Vec3, Quat)> {
    while buf.len() > 2 && buf[1].t <= at { buf.pop_front(); }
    let (a, b) = match buf.len() { 0 => return None, 1 => return Some((buf[0].pos, buf[0].rot)), _ => (buf[0], buf[1]) };
    if at <= a.t { return Some((a.pos, a.rot)); }
    let span = (b.t - a.t).max(1e-3);
    // Ahead of the last update only with a speed measured over a real interval: two updates a moment apart would
    // give a huge speed (one of them sent the object hundreds of meters away).
    let ahead = if span >= 10.0 { AHEAD * 1000.0 / span } else { 0.0 };
    let k = ((at - a.t) / span).min(1.0 + ahead) as f32;
    Some((a.pos.lerp(b.pos, k), if k <= 1.0 { a.rot.slerp(b.rot, k) } else { b.rot }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_between_updates_and_a_little_ahead() {
        let s = |t: f64, x: f32| Snap { t, pos: Vec3::new(x, 0.0, 0.0), rot: Quat::IDENTITY };
        let mut b: VecDeque<Snap> = [s(0.0, 0.0), s(100.0, 1.0), s(200.0, 2.0)].into();
        assert_eq!(sample(&mut b, -10.0).unwrap().0.x, 0.0);
        assert!((sample(&mut b, 50.0).unwrap().0.x - 0.5).abs() < 1e-5);
        assert!((sample(&mut b, 150.0).unwrap().0.x - 1.5).abs() < 1e-5);
        assert_eq!(b.len(), 2, "old updates leave");
        // Late: keeps going with the last speed, up to AHEAD.
        assert!((sample(&mut b, 300.0).unwrap().0.x - 3.0).abs() < 1e-4);
        assert!((sample(&mut b, 2000.0).unwrap().0.x - (2.0 + AHEAD as f32 * 10.0)).abs() < 1e-3);
        // Two updates almost at the same time: no wild guess ahead, it waits on the last one.
        let mut b: VecDeque<Snap> = [s(0.0, 0.0), s(0.2, 0.05)].into();
        assert!((sample(&mut b, 300.0).unwrap().0.x - 0.05).abs() < 1e-5);
    }
}
