//! Multiplayer for real: the example room server and two games playing at the same time, with a bad network on
//! purpose (150 ms each way and 2% of the position updates lost). Checks rooms, authority, interpolation, prediction,
//! messages, room values, script fields and the host hand-over. And the data a game uses with 8 players.
use forja_core::{RunPlan, ops, room};
use serde_json::{Value, json};
use std::time::Duration;

const SPEED: f32 = 2.0;

fn project(name: &str, main: &str) -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!("forja-mp-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Multi", "com.teste.multi").unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    ops::upsert(&mut s, &[
        json!({"id": "hero", "active": false, "position": [0, 1, 0], "components": {"mesh": {"shape": "capsule", "size": [0.7, 1.6, 0.7], "color": "#2f6feb"},
            "net_sync": {"rate": 20, "fields": ["hp"]}, "script": {"path": "scripts/hero.rhai"}}}),
        json!({"id": "ball", "position": [3, 1, 0], "components": {"mesh": {"shape": "sphere", "size": [0.6, 0.6, 0.6], "color": "#e5484d"}, "net_sync": {"rate": 20}}}),
        json!({"id": "brain", "components": {"script": {"path": "scripts/main.rhai"}}}),
    ]).unwrap();
    ops::write(&root.join("scripts/main.rhai"), main).unwrap();
    ops::write(&root.join("scripts/hero.rhai"), &format!(r#"
fn on_start() {{ this.hp = 100; this.t = 0.0; this.moves = 0; }}
fn on_update(dt) {{
    if !net_mine(this.id) {{ set_var("seen_hp", this.hp); return; }}
    // Ours: moves at once, with no wait for the server (prediction).
    let before = position(this.id);
    this.t += dt;
    if net_is_host() {{ translate(this.id, {SPEED} * dt, 0, 0); }} else {{ translate(this.id, 0, 0, {SPEED} * dt); }}
    if this.t > 2.0 {{ this.hp = 77; }}
}}"#)).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    root
}

/// Script of one player. `first` is the one who opens the room (the host).
fn main(port: u16, first: bool) -> String {
    let (name, add_from) = if first { ("Ana", 1.5) } else { ("Bia", 1.0) };
    format!(r#"
fn on_start() {{
    this.t = 0.0; this.adds = 0; this.other = ""; this.last = (); this.speeds = []; this.jumps = 0; this.still = 0;
    net_simulate(150, 0.02);
    net_join("ws://127.0.0.1:{port}/", "proof", "{name}");
}}
fn on_net(kind, data) {{
    if kind == "joined" {{
        set_var("me", data.me); set_var("hero", net_spawn("hero", 0, 1, {z}));
        for p in data.peers {{ if p.id != data.me {{ net_send_to(p.id, "hello " + p.name); }} }}
    }}
    if kind == "peer_joined" {{ net_send_to(data.id, "hello " + data.name); }}
    if kind == "message" {{ set_var("message", data.data); }}
    if kind == "spawned" {{ this.other = data.id; set_var("other", data.id); }}
    if kind == "owner" {{ set_var("ball_owner", data.owner); }}
    if kind == "host" {{ set_var("host_now", data); }}
    if kind == "despawned" {{ set_var("gone", data); }}
}}
fn on_update(dt) {{
    this.t += dt;
    if !net_joined() {{ return; }}
    set_var("peers", net_peers().len());
    set_var("ping", net_ping());
    // A shared counter: each player adds 5 times; the server adds, so both end with 10.
    if this.adds < 5 && this.t > {add_from} + this.adds * 0.5 {{ net_add("count", 1); this.adds += 1; }}
    set_var("count", net_get("count"));
    // The ball belongs to the host until the other one takes it.
    if {take} && this.t > 3.0 && net_owner("ball") != net_me() && get_var("took", false) == false {{ net_take("ball"); set_var("took", true); }}
    if net_mine("ball") {{ if net_is_host() && get_var("took", false) == false {{ set_position("ball", 3.0 * cos(this.t), 1, 3.0 * sin(this.t)); }} else {{ set_position("ball", 0, 5, 0); }} }}
    set_var("ball_y", position("ball").y);
    // The other player's character: is it drawn smoothly? Speed per step, from 3 to 6 s.
    if this.other != "" && exists(this.other) {{
        let p = position(this.other);
        if type_of(this.last) == "map" && this.t > 3.0 && this.t < 6.0 {{
            let dx = p.x - this.last.x; let dz = p.z - this.last.z;
            let v = sqrt(dx * dx + dz * dz) / dt;
            this.speeds.push(v);
            if v > {SPEED} * 2.0 {{ this.jumps += 1; }}
            if v < {SPEED} * 0.4 {{ this.still += 1; }}
        }}
        this.last = p;
    }}
    if this.speeds.len() > 0 {{
        let lo = 1000.0; let hi = 0.0; let sum = 0.0;
        for v in this.speeds {{ if v < lo {{ lo = v; }} if v > hi {{ hi = v; }} sum += v; }}
        set_var("remote_speed", #{{min: lo, max: hi, avg: sum / this.speeds.len(), steps: this.speeds.len(), jumps: this.jumps, still: this.still}});
    }}
}}"#, z = if first { 0.0 } else { 3.0 }, take = !first)
}

fn report(out: &std::path::Path) -> Value { serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap() }

#[test]
fn two_games_in_one_room_with_a_bad_network() {
    let server = room::serve("127.0.0.1:0").unwrap();
    let port = server.port;
    let (ra, rb) = (project("a", &main(port, true)), project("b", &main(port, false)));
    let (oa, ob) = (ra.join("out"), rb.join("out"));
    let plan = |frames: u32, track: Vec<String>| RunPlan { frames, track, ..Default::default() };
    // Ana opens the room; Bia comes a second later and stays one second longer, to see Ana leave.
    let a = { let (r, o, p) = (ra.clone(), oa.clone(), plan(480, vec!["hero@p2#1".into(), "ball".into()])); std::thread::spawn(move || forja_runtime::auto::run(&r, p, &o)) };
    std::thread::sleep(Duration::from_millis(1000));
    let b = { let (r, o, p) = (rb.clone(), ob.clone(), plan(480, vec!["hero@p1#1".into(), "ball".into()])); std::thread::spawn(move || forja_runtime::auto::run(&r, p, &o)) };
    a.join().unwrap();
    b.join().unwrap();
    server.stop();
    let (a, b) = (report(&oa), report(&ob));
    let (va, vb) = (&a["vars"], &b["vars"]);
    eprintln!("Ana: {va:#}\nnet {:#}\nBia: {vb:#}\nnet {:#}", a["net"], b["net"]);
    assert_eq!(a["errors"], json!([]), "{a:#}");
    assert_eq!(b["errors"], json!([]), "{b:#}");
    // Room: the two met, and the messages went through.
    assert_eq!((&va["me"], &vb["me"]), (&json!("p1"), &json!("p2")));
    assert_eq!((&va["message"], &vb["message"]), (&json!("hello Ana"), &json!("hello Bia")));
    assert_eq!(va["other"], "hero@p2#1");
    // The server counted: the same 10 on both.
    assert_eq!((&va["count"], &vb["count"]), (&json!(10), &json!(10)));
    // Bia took the ball: Ana sees it where Bia put it.
    assert_eq!(va["ball_owner"], "p2");
    assert!((va["ball_y"].as_f64().unwrap() - 5.0).abs() < 0.05, "{}", va["ball_y"]);
    // Script field: Bia's hero lost hp, and Ana sees it.
    assert_eq!(va["seen_hp"], 77);
    // Interpolation: with 150 ms each way and lost updates, Bia's hero moves on Ana's screen at a steady speed,
    // with no jumps (a step above 2x its speed) and no stops (below 0.4x). A busy Mac can stretch one frame a little.
    let s = &va["remote_speed"];
    assert!(s["steps"].as_u64().unwrap() > 150, "{s}");
    // Both games run in real time against each other, so a busy Mac can hold one frame back and show a small jump or
    // stop that the network did not cause. Without interpolation about 2 of every 3 steps would stand still (updates
    // come 20 times per second, frames 60), so a few percent still proves it: up to 5% when both kept 60 steps per
    // second, up to 25% when the Mac fell behind real time.
    let paced = |r: &Value| r["simulate_ms"].as_f64().is_some_and(|ms| ms <= r["frames"].as_f64().unwrap_or(0.0) / 60.0 * 1000.0 * 1.08);
    let bad = s["jumps"].as_u64().unwrap() + s["still"].as_u64().unwrap();
    let most = s["steps"].as_u64().unwrap() * if paced(&a) && paced(&b) { 5 } else { 25 } / 100;
    assert!(bad <= most, "{bad} jumps and stops, at most {most}: {s} (run {} and {} ms for {} frames)", a["simulate_ms"], b["simulate_ms"], a["frames"]);
    assert!((s["avg"].as_f64().unwrap() - SPEED as f64).abs() < 0.2, "{s}");
    // Ana left: Bia is the host now, and Ana's hero went away with her.
    assert_eq!((&vb["host_now"], &vb["gone"]), (&json!("p2"), &json!("hero@p1#1")));
    assert!(a["net"]["rtt_ms"].as_f64().unwrap() > 250.0, "the delay was applied: {}", a["net"]);
    let _ = std::fs::remove_dir_all(&ra);
    let _ = std::fs::remove_dir_all(&rb);
}

/// 8 players, each sending its character 20 times per second: one game against 7 small bots that send the same
/// updates a game sends. What the game sends plus what it gets, per second.
#[test]
fn eight_players_use_little_data() {
    let server = room::serve("127.0.0.1:0").unwrap();
    let port = server.port;
    let main = format!(r#"
fn on_start() {{ this.t = 0.0; net_join("ws://127.0.0.1:{port}/", "eight", "game"); }}
fn on_net(kind, data) {{ if kind == "joined" {{ this.hero = net_spawn("hero", 0, 1, 0); }} if kind == "spawned" {{ set_var("bots", get_var("bots", 0) + 1); }} }}
fn on_update(dt) {{ this.t += dt; set_var("peers", net_peers().len()); }}"#);
    let root = project("eight", &main);
    ops::write(&root.join("scripts/hero.rhai"), "fn on_update(dt) { if net_mine(this.id) { translate(this.id, 1.5 * dt, 0, 0.7 * dt); } }").unwrap();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let bots: Vec<_> = (0..7).map(|i| {
        let stop = stop.clone();
        std::thread::spawn(move || {
            let (mut ws, _) = tungstenite::connect(format!("ws://127.0.0.1:{port}/")).unwrap();
            if let tungstenite::stream::MaybeTlsStream::Plain(s) = ws.get_ref() { s.set_read_timeout(Some(Duration::from_millis(5))).unwrap(); }
            let say = |ws: &mut tungstenite::WebSocket<_>, v: Value| ws.send(tungstenite::Message::text(v.to_string())).unwrap();
            say(&mut ws, json!({"t": "join", "room": "eight", "name": format!("bot{i}")}));
            let mut me = String::new();
            while me.is_empty() { if let Ok(m) = ws.read() && let Ok(v) = serde_json::from_str::<Value>(m.to_text().unwrap_or("")) && v["t"] == "welcome" { me = v["you"].as_str().unwrap().into(); } }
            let nid = format!("hero@{me}#1");
            say(&mut ws, json!({"t": "spawn", "nid": nid, "tpl": "hero", "p": [i, 1, 0]}));
            let t0 = std::time::Instant::now();
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                let t = t0.elapsed().as_secs_f32();
                let r = |v: f32, k: f64| (v as f64 * k).round() / k;
                let q = Quat::from_rotation_y(t);
                say(&mut ws, json!({"t": "state", "o": [[nid, r(i as f32 + t * 1.3, 100.0), 1, r(t * 0.9, 100.0), 0, r(q.y, 1000.0), 0, r(q.w, 1000.0)]]}));
                let until = std::time::Instant::now() + Duration::from_millis(50);
                while std::time::Instant::now() < until { let _ = ws.read(); }
            }
        })
    }).collect();
    std::thread::sleep(Duration::from_millis(500));
    let out = root.join("out");
    let ok = forja_runtime::auto::run(&root, RunPlan { frames: 600, ..Default::default() }, &out);
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    for b in bots { let _ = b.join(); }
    server.stop();
    let r = report(&out);
    eprintln!("8 players: {:#}\nvars {:#}\nnet_ms {}", r["net"], r["vars"], r["timing"]["net_ms_avg"]);
    assert!(ok, "{r:#}");
    assert_eq!((&r["vars"]["peers"], &r["vars"]["bots"]), (&json!(8), &json!(7)));
    let kb = r["net"]["kb_per_s"].as_f64().unwrap();
    assert!(kb < 10.0, "{kb} KB/s");
    let _ = std::fs::remove_dir_all(&root);
}

use bevy::math::Quat;

/// The animator goes over the network: the owner's parameters (a trigger too) and states reach the other player, whose
/// copy of the character goes through the same states.
#[test]
fn animator_follows_the_owner() {
    let server = room::serve("127.0.0.1:0").unwrap();
    let port = server.port;
    let anim = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/animation");
    let make = |name: &str, first: bool| {
        let root = std::env::temp_dir().join(format!("forja-mp-anim-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Multi", "com.teste.multi").unwrap();
        for d in ["models", "animations", "animators"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
            for f in std::fs::read_dir(anim.join(d)).unwrap().flatten() { std::fs::copy(f.path(), root.join(d).join(f.file_name())).unwrap(); }
        }
        let mut s = ops::load_scene(&root, "main").unwrap();
        ops::upsert(&mut s, &[
            json!({"id": "figure", "active": false, "components": {"model": {"path": "models/figure.glb", "animations_from": ["animations/locomotion.glb"]},
                "animator": {"controller": "animators/hero.animator.json"}, "net_sync": {"rate": 20}, "script": {"path": "scripts/figure.rhai"}}}),
            json!({"id": "brain", "components": {"script": {"path": "scripts/main.rhai"}}}),
        ]).unwrap();
        ops::write(&root.join("scripts/main.rhai"), &format!(r#"
fn on_start() {{ net_simulate(50, 0.0); net_join("ws://127.0.0.1:{port}/", "anim"); }}
fn on_net(kind, data) {{ if kind == "joined" && {first} {{ net_spawn("figure", 0, 0, 0); }} }}"#)).unwrap();
        // The owner plays a program; the copy on the other side writes down the states it goes through.
        ops::write(&root.join("scripts/figure.rhai"), r#"
fn on_start() { this.t = 0.0; }
fn on_update(dt) {
    let me = this.id;
    if !net_mine(me) {
        let s = state(me);
        if s != get_var("last", "") { set_var("last", s); set_var("seen", get_var("seen", "") + s + ","); }
        return;
    }
    this.t += dt;
    let t = this.t - 2.0;
    if t < 0.0 { return; }
    if t < 2.0 { set_param(me, "speed", t * 2.0); }
    if t >= 2.2 && !get_var("jumped", false) { set_var("jumped", true); set_trigger(me, "jump"); }
    if t >= 3.5 && t < 5.5 { set_param(me, "speed", 0.0); set_param(me, "wave", true); }
    if t >= 4.0 && t < 5.5 { set_param(me, "strafe", true); }
    if t >= 5.5 { set_param(me, "strafe", false); set_param(me, "wave", false); }
    let s = state(me);
    if s != get_var("last", "") { set_var("last", s); set_var("seen", get_var("seen", "") + s + ","); }
}"#).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        root
    };
    let (ra, rb) = (make("a", true), make("b", false));
    let (oa, ob) = (ra.join("out"), rb.join("out"));
    let a = { let (r, o) = (ra.clone(), oa.clone()); std::thread::spawn(move || forja_runtime::auto::run(&r, RunPlan { frames: 600, ..Default::default() }, &o)) };
    std::thread::sleep(Duration::from_millis(500));
    let b = { let (r, o) = (rb.clone(), ob.clone()); std::thread::spawn(move || forja_runtime::auto::run(&r, RunPlan { frames: 600, ..Default::default() }, &o)) };
    a.join().unwrap();
    b.join().unwrap();
    server.stop();
    let (a, b) = (report(&oa), report(&ob));
    eprintln!("owner: {}\nother: {}\nanimators: {:#}", a["vars"], b["vars"], b["animators"]);
    assert_eq!((&a["errors"], &b["errors"]), (&json!([]), &json!([])));
    let (mine, theirs) = (a["vars"]["seen"].as_str().unwrap_or(""), b["vars"]["seen"].as_str().unwrap_or(""));
    assert!(mine.contains("jump") && mine.contains("strafe"), "{mine}");
    // The copy went through the same states, in the same order.
    assert_eq!(theirs, mine);
    let _ = std::fs::remove_dir_all(&ra);
    let _ = std::fs::remove_dir_all(&rb);
}
