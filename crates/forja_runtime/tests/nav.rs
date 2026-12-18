//! Achar caminho jogando de verdade: labirinto, rampa, degrau, sem caminho, parede que muda, 2D e muita gente.
//! `FORJA_FOTOS=pasta` tambem grava fotos.
use forja_core::{LiveEdit, RunPlan, ops, validate::{Issue, validate}};
use serde_json::{Value, json};

fn run(name: &str, objects: Vec<Value>, script: &str, mut plan: RunPlan) -> (Value, Vec<Issue>) {
    let root = std::env::temp_dir().join(format!("forja-nav-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Nav", "com.teste.nav").unwrap();
    std::fs::create_dir_all(root.join("images")).unwrap();
    std::fs::copy(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/tilemap.png"), root.join("images/blocos.png")).unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    ops::remove(&mut s, &["ground".into()]).unwrap();
    ops::upsert(&mut s, &objects).unwrap();
    ops::write(&root.join("scripts/j.rhai"), script).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    let issues = validate(&root, &s);
    let out = std::env::var_os("FORJA_FOTOS").map_or(root.join("out"), |p| std::path::PathBuf::from(p).join(name));
    if std::env::var_os("FORJA_FOTOS").is_none() { plan.screenshots.clear(); }
    std::fs::create_dir_all(&out).unwrap();
    forja_runtime::auto::run(&root, plan, &out);
    let report = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    (report, issues)
}
fn ok(r: &Value) { assert_eq!(r["ok"], true, "{r:#}"); }
fn block(id: &str, at: [f32; 3], size: [f32; 3]) -> Value { json!({"id": id, "position": at, "components": {"mesh": {"shape": "box", "size": size, "color": "#c9ced8"}, "collider": {}}}) }
fn floor(w: f32) -> Value { json!({"id": "floor", "position": [0, -0.5, 0], "components": {"mesh": {"shape": "box", "size": [w, 1, w], "color": "#6aa85c"}, "collider": {}}}) }
fn camera(h: f32) -> Value { json!({"id": "camera", "position": [0, h, h * 0.35], "rotation": [-70, 0, 0]}) }
fn guard(id: &str, at: [f32; 3], body: Option<&str>, nav: Value) -> Value {
    let mut c = json!({"mesh": {"shape": "capsule", "size": [0.7, 1.6, 0.7], "color": "#e5484d"}, "nav_agent": nav, "script": {"path": "scripts/j.rhai"}});
    if let Some(b) = body { c["rigidbody"] = json!({"kind": b, "lock_rotation": true}); c["collider"] = json!({"friction": 0.0}); }
    json!({"id": id, "position": at, "components": c})
}
fn player(at: [f32; 3]) -> Value { json!({"id": "p", "position": at, "components": {"mesh": {"shape": "capsule", "size": [0.7, 1.6, 0.7], "color": "#2f6feb"}}}) }
/// Labirinto desenhado em texto, uma casa = 1,2 m. Devolve as paredes e o centro de uma casa.
const MAZE: [&str; 11] = ["###########", "#s#.....#.#", "#.#.###.#.#", "#.#.#...#.#", "#.#.#.###.#", "#...#.#...#", "###.#.#.#.#", "#...#...#.#", "#.#######.#", "#........e#", "###########"];
const CELL: f32 = 1.2;
fn at(x: usize, y: usize) -> [f32; 3] { [(x as f32 - 5.0) * CELL, 0.8, (y as f32 - 5.0) * CELL] }
fn maze() -> Vec<Value> {
    let mut v = vec![floor(16.0), camera(17.0)];
    for (y, r) in MAZE.iter().enumerate() { for (x, c) in r.chars().enumerate() { if c == '#' { let p = at(x, y); v.push(block(&format!("w{x}_{y}"), [p[0], 0.75, p[2]], [CELL, 1.5, CELL])); } } }
    v
}
/// Nenhum ponto do trajeto dentro de uma parede.
fn no_walls(track: &Value) {
    for p in track.as_array().unwrap() {
        let (x, z) = (p[1].as_f64().unwrap() as f32, p[3].as_f64().unwrap() as f32);
        let (c, r) = ((x / CELL + 5.5).floor() as usize, (z / CELL + 5.5).floor() as usize);
        assert_ne!(MAZE[r].as_bytes()[c], b'#', "dentro da parede em {p}");
    }
}
const HEAR: &str = r#"fn on_arrive() { set_var("fim", "chegou"); set_var("quando", time()); set_var("vezes", get_var("vezes", 0) + 1); } fn on_no_path() { set_var("fim", "sem caminho"); }"#;

#[test]
fn chases_the_player_through_the_maze() {
    for body in [None, Some("kinematic"), Some("dynamic")] {
        let mut v = maze();
        v.extend([guard("g", at(1, 1), body, json!({"follow": "p", "speed": 4, "agent_radius": 0.35, "stop_distance": 0.8})), player(at(9, 9))]);
        let (r, i) = run(&format!("labirinto-{}", body.unwrap_or("livre")), v, HEAR, RunPlan { frames: 900, track: vec!["g".into()], show_nav: body.is_none(), screenshots: vec![30, 150, 300], screen: [900, 900],
            expect: vec!["get_var(\"fim\") == \"chegou\" && get_var(\"vezes\") == 1".into(), "distance(\"g\", \"p\") < 1".into(), "going(\"g\") == false".into(), "position(\"g\").y > 0.7 && position(\"g\").y < 0.9".into()], ..Default::default() });
        ok(&r);
        assert!(i.iter().all(|i| i.level != "error"), "{i:?}");
        no_walls(&r["track"]["g"]);
        // 10 casas de lado a lado pelo corredor: perto de 24 m a 4 m/s.
        let t = r["vars"]["quando"].as_f64().unwrap();
        println!("labirinto {body:?}: {t} s; {}", r["timing"]);
        assert!(t < 9.0, "demorou {t} s");
    }
}
#[test]
fn says_when_there_is_no_way() {
    let mut v = maze();
    v.push(block("tampa", [at(1, 3)[0], 0.75, at(1, 3)[2]], [CELL, 1.5, CELL]));
    v.push(guard("g", at(1, 1), None, json!({"agent_radius": 0.35})));
    let e = at(9, 9);
    let (r, _) = run("fechado", v.clone(), &format!("{HEAR} fn on_start() {{ go_to(this.id, {}, 0, {}); }}", e[0], e[2]), RunPlan { frames: 60, expect: vec!["get_var(\"fim\") == \"sem caminho\"".into(), "going(\"g\") == false".into()], ..Default::default() });
    ok(&r);
    // Tirar a parede no editor, com o jogo rodando: quem persegue acha o caminho sozinho.
    v.push(player(e));
    let edit = LiveEdit { frame: 90, upsert: vec![], remove: vec!["tampa".into()] };
    let (r, _) = run("abriu", v, &format!("{HEAR} fn on_start() {{ follow(this.id, \"p\", 5); }}"), RunPlan { frames: 700, edits: vec![edit], expect: vec!["get_var(\"fim\") == \"chegou\"".into()], ..Default::default() });
    ok(&r);
}
#[test]
fn waits_for_a_target_out_of_reach() {
    // Alvo em cima de um bloco alto: sem caminho, sem gastar procurando. Quando ele desce, o agente volta a seguir.
    let v = vec![floor(60.0), camera(40.0), block("alto", [12.0, 1.5, 0.0], [4.0, 3.0, 4.0]), player([12.0, 3.8, 0.0]), guard("g", [-12.0, 0.8, 0.0], Some("kinematic"), json!({"follow": "p", "speed": 5}))];
    let s = format!("{HEAR} fn on_start() {{ after(9.0, \"desce\"); }} fn desce() {{ set_var(\"antes\", get_var(\"fim\")); set_position(\"p\", 12, 0.8, 6); }}");
    let (r, _) = run("fora-de-alcance", v, &s, RunPlan { frames: 1080, expect: vec!["get_var(\"antes\") == \"sem caminho\"".into(), "get_var(\"fim\") == \"chegou\"".into()], ..Default::default() });
    ok(&r);
    println!("fora de alcance: {}", r["timing"]["nav_ms"]);
}
#[test]
fn a_new_wall_changes_the_way_at_once() {
    // Parede nova no meio do caminho reto, com uma passagem longe.
    let edit = LiveEdit { frame: 30, upsert: vec![block("nova", [0.0, 1.0, -1.5], [1.0, 2.0, 9.0])], remove: vec![] };
    let v = vec![floor(16.0), camera(17.0), guard("g", [-6.0, 0.8, 0.0], Some("kinematic"), json!({"speed": 3})), player([6.0, 0.8, 0.0])];
    let (r, _) = run("parede-nova", v, &format!("{HEAR} fn on_start() {{ go_to(this.id, 6, 0, 0); }}"), RunPlan { frames: 500, edits: vec![edit], track: vec!["g".into()], expect: vec!["get_var(\"fim\") == \"chegou\"".into()], ..Default::default() });
    ok(&r);
    let max = r["track"]["g"].as_array().unwrap().iter().map(|p| p[3].as_f64().unwrap()).fold(0.0, f64::max);
    assert!(max > 3.2, "deu a volta pela passagem: {max}");
}
#[test]
fn climbs_ramps_and_steps_but_not_cliffs() {
    // Um patamar de 2 m com rampa de um lado; o outro lado e um barranco.
    let mut ramp = block("ramp", [-3.0, 0.93, 4.0], [6.0, 0.3, 2.0]);
    ramp["rotation"] = json!([0, 0, 20]);
    let v = vec![floor(24.0), camera(20.0), block("top", [3.0, 1.0, 2.0], [6.0, 2.0, 6.0]), ramp, block("step", [-8.0, 0.1, 0.0], [2.0, 0.2, 24.0])];
    for body in ["kinematic", "dynamic"] {
        let mut v = v.clone();
        v.push(guard("g", [-10.5, 0.8, -3.0], Some(body), json!({"speed": 3})));
        let (r, _) = run(&format!("rampa-{body}"), v, &format!("{HEAR} fn on_start() {{ go_to(this.id, 4, 2, 1); }}"), RunPlan { frames: 900, track: vec!["g".into()], show_nav: body == "kinematic", screenshots: vec![200, 400], screen: [900, 900],
            expect: vec!["get_var(\"fim\") == \"chegou\"".into(), "position(\"g\").y > 2.6 && position(\"g\").y < 3.0".into()], ..Default::default() });
        ok(&r);
    }
    let v = vec![floor(24.0), camera(20.0), block("top", [3.0, 1.0, 2.0], [6.0, 2.0, 6.0]), guard("g", [-5.0, 0.8, 0.0], None, json!({}))];
    let (r, _) = run("barranco", v, &format!("{HEAR} fn on_start() {{ go_to(this.id, 4, 2, 1); }}"), RunPlan { frames: 120, expect: vec!["get_var(\"fim\") == \"sem caminho\"".into()], ..Default::default() });
    ok(&r);
}
#[test]
fn walks_in_2d_around_solid_tiles() {
    let map = json!(["222222222222", "2..2......42", "2..2..22..52", "2..2..2...42", "2.....2....2", "222222222222"]);
    let v = vec![json!({"id": "camera", "position": [6, -3, 10], "rotation": [0, 0, 0], "components": {"camera": {"orthographic": 8}}}),
        json!({"id": "map", "components": {"tilemap": {"image": "images/blocos.png", "columns": 4, "rows": 2, "map": map, "solid_tiles": "0123"}}}),
        json!({"id": "g", "position": [1.5, -1.5, 0], "components": {"mesh": {"shape": "sphere", "size": [0.7, 0.7, 0.7], "color": "#e5484d"}, "collider": {"friction": 0}, "rigidbody": {"kind": "dynamic", "lock_2d": true, "lock_rotation": true, "gravity_scale": 0}, "nav_agent": {"agent_radius": 0.35, "speed": 4, "stop_distance": 0.1}, "script": {"path": "scripts/j.rhai"}}})];
    let (r, i) = run("dois-d", v, &format!("{HEAR} fn on_start() {{ go_to(this.id, 8.5, -3.5, 0); }}"), RunPlan { frames: 400, track: vec!["g".into()], screenshots: vec![60, 150], screen: [960, 640],
        expect: vec!["get_var(\"fim\") == \"chegou\"".into(), "position(\"g\").x > 8.3 && position(\"g\").y > -3.7".into()], ..Default::default() });
    ok(&r);
    assert!(i.iter().all(|i| i.level != "error"), "{i:?}");
}
#[test]
fn twenty_at_once_stay_light() {
    let mut v = maze();
    v.push(player(at(9, 9)));
    let free: Vec<(usize, usize)> = MAZE.iter().enumerate().flat_map(|(y, r)| r.chars().enumerate().filter(|c| c.1 != '#').map(move |(x, _)| (x, y))).filter(|c| *c != (9, 9)).take(20).collect();
    for (i, (x, y)) in free.iter().enumerate() { v.push(guard(&format!("g{i}"), at(*x, *y), None, json!({"follow": "p", "speed": 3, "agent_radius": 0.35}))); }
    // O alvo anda o tempo todo: todos refazem o caminho varias vezes.
    let s = "fn on_start() { if this.id == \"g0\" { every(0.1, \"move\"); } } fn move() { let t = time(); set_position(\"p\", 4.8, 0.8, 4.8 - 4.5 * (1.0 - cos(t * 0.8))); }";
    let (r, _) = run("vinte", v, s, RunPlan { frames: 900, screenshots: vec![120], screen: [900, 900], ..Default::default() });
    ok(&r);
    println!("20 agentes: {}", r["timing"]);
    let near = (0..20).filter(|i| r["moved_or_created"].to_string().contains(&format!("\"g{i}\""))).count();
    assert!(near >= 18, "so {near} andaram");
}
#[test]
fn problems_explain_the_fix() {
    let (_, i) = run("erros", vec![guard("a", [0.0; 3], None, json!({"follow": "ninguem"})), guard("b", [0.0; 3], Some("static"), json!({"speed": 0}))], "", RunPlan { frames: 2, ..Default::default() });
    for c in ["nav_no_ground", "missing_target", "nav_static", "nav_value"] { assert!(i.iter().any(|i| i.code == c), "{c}: {i:?}"); }
}
