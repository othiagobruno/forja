//! Animacao por nome em modelo 3D e em sprite, sem janela.
//! `FORJA_FOTOS=pasta cargo test -p forja_runtime --test all animation::` tambem grava fotos (usa a placa de video).
use forja_core::{LiveEdit, RunPlan, ops, validate::{Issue, validate}};
use serde_json::{Value, json};

struct Out { report: Value, issues: Vec<Issue> }
fn run(name: &str, frames: u32, objects: Value, script: &str, expect: &[&str], edits: Vec<LiveEdit>, shots: Vec<u32>) -> Out {
    let root = std::env::temp_dir().join(format!("forja-anima-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Anima", "com.teste.anima").unwrap();
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    for (from, to, name) in [("robot.glb", "models", "robo.glb"), ("character.png", "images", "boneco.png")] {
        std::fs::create_dir_all(root.join(to)).unwrap();
        std::fs::copy(data.join(from), root.join(to).join(name)).unwrap();
    }
    let mut s = ops::load_scene(&root, "main").unwrap();
    ops::upsert(&mut s, objects.as_array().unwrap()).unwrap();
    ops::write(&root.join("scripts/j.rhai"), script).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    let issues = validate(&root, &s);
    let pictures = std::env::var_os("FORJA_FOTOS").map(std::path::PathBuf::from);
    let out = pictures.as_ref().map_or(root.join("out"), |p| p.join(name));
    let screenshots = if pictures.is_some() { shots } else { vec![] };
    std::fs::create_dir_all(&out).unwrap();
    forja_runtime::auto::run(&root, RunPlan { frames, edits, screenshots, expect: expect.iter().map(|s| s.to_string()).collect(), ..Default::default() }, &out);
    let report = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    Out { report, issues }
}
fn robot(extra: Value) -> Value {
    let mut m = json!({"path": "models/robo.glb"});
    ops::merge(&mut m, &extra);
    json!([{"id": "ground", "position": [0, -0.5, 0]}, {"id": "camera", "position": [2.6, 2.2, -4.2], "rotation": [-14, 148, 0]},
        {"id": "a", "components": {"model": m, "script": {"path": "scripts/j.rhai"}}}])
}
const PLAYER: &str = r#"
fn on_start() { play_animation("a", "parado"); }
fn on_update(dt) {
    let t = time();
    if t > 0.5 && t < 1.5 { play_animation("a", "andar"); }
    if t > 1.5 && get_var("jumped", false) == false { set_var("jumped", true); play_once("a", "pular", 0.1); }
}
fn on_animation_end(nome) { set_var("end", nome); set_var("when", time()); set_var("ends", get_var("ends", 0) + 1); play_animation("a", "parado"); }"#;

#[test]
fn script_changes_animation_and_hears_the_end() {
    let o = run("robo", 180, robot(json!({})), PLAYER, &["get_var(\"end\") == \"pular\" && get_var(\"ends\") == 1", "get_var(\"when\") > 2.05 && get_var(\"when\") < 2.25", "animation(\"a\") == \"parado\""], vec![], vec![10, 45, 102, 110]);
    assert_eq!((&o.report["ok"], &o.report["animations"]["a"]), (&json!(true), &json!("parado")), "{:#}", o.report);
}
#[test]
fn speed_changes_how_long_it_takes() {
    let s = r#"fn on_start() { set_animation_speed("a", 0.5); play_once("a", "pular"); } fn on_animation_end(n) { set_var("when", time()); }"#;
    let o = run("lento", 120, robot(json!({})), s, &["get_var(\"when\") > 1.15 && get_var(\"when\") < 1.35"], vec![], vec![]);
    assert_eq!(o.report["ok"], true, "{:#}", o.report);
}
#[test]
fn old_scenes_with_a_number_still_play() {
    let o = run("numero", 10, robot(json!({"animation": 1})), "", &["animation(\"a\") == \"1\""], vec![], vec![]);
    assert_eq!(o.report["ok"], true, "{:#}", o.report);
    assert!(!o.issues.iter().any(|i| i.code == "unknown_animation"));
}
#[test]
fn wrong_name_lists_the_right_ones() {
    let o = run("errado", 30, robot(json!({"animation": "correr"})), "fn on_start() { play_animation(\"a\", \"voar\"); }", &[], vec![], vec![]);
    let i = o.issues.iter().find(|i| i.code == "unknown_animation").expect("aparece em Problemas");
    assert_eq!(i.fix, "use: parado, andar, pular");
    assert!(o.report["errors"].to_string().contains("\\\"voar\\\" doesn\'t exist in models/robo.glb. Use: parado, andar, pular."), "{:#}", o.report);
    assert_eq!(o.report["frames"], 30, "o jogo nao para");
}
#[test]
fn changing_it_in_the_editor_while_playing() {
    let e = LiveEdit { frame: 20, upsert: vec![json!({"id": "a", "components": {"model": {"animation": "andar"}}})], remove: vec![] };
    let o = run("editor", 40, robot(json!({"animation": "parado"})), "", &["animation(\"a\") == \"andar\""], vec![e], vec![]);
    assert_eq!(o.report["ok"], true, "{:#}", o.report);
}
fn sprite(extra: Value) -> Value {
    let mut s = json!({"image": "images/boneco.png", "width": 2, "height": 2, "columns": 4, "rows": 2, "fps": 8, "pixel_art": true, "animations": [{"name": "andar", "from": 0, "to": 3}, {"name": "pular", "from": 4, "to": 7}]});
    ops::merge(&mut s, &extra);
    json!([{"id": "camera", "position": [0, 2, 10], "rotation": [0, 0, 0], "components": {"camera": {"orthographic": 6}}},
        {"id": "a", "position": [0, 2, 0], "components": {"sprite": s, "script": {"path": "scripts/j.rhai"}}}])
}
#[test]
fn sprite_plays_frames_by_name() {
    let s = r#"fn on_start() { after(1, "pula"); after(1, "vira"); } fn pula() { play_once("a", "pular"); } fn vira() { set_flip("a", true, false); }
        fn on_animation_end(n) { set_var("end", n); set_var("when", time()); play_animation("a", "andar"); }"#;
    let o = run("boneco", 120, sprite(json!({})), s, &["get_var(\"end\") == \"pular\" && get_var(\"when\") > 1.45 && get_var(\"when\") < 1.65", "animation(\"a\") == \"andar\""], vec![], vec![5, 15, 80]);
    assert_eq!(o.report["ok"], true, "{:#}", o.report);
    let o = run("quadros", 5, sprite(json!({"animations": [{"name": "x", "from": 6, "to": 9}], "animation": "y"})), "", &[], vec![], vec![]);
    for c in ["sprite_frames", "unknown_animation"] { assert!(o.issues.iter().any(|i| i.code == c), "{c}: {:?}", o.issues); }
}

/// Personagem que anda com nav_agent, passageiro preso num carro e carro cujo proprio model tem animacao:
/// cada um toca a sua pelo nome, e ninguem sai do caminho por causa dela.
#[test]
fn characters_animate_while_walking_and_riding() {
    let clip = json!({"path": "models/robo.glb"});
    let wheel = |id: &str, x: f32, z: f32| json!({"id": id, "parent": "carro", "position": [x, -0.35, z]});
    let objects = json!([{"id": "ground", "components": {"mesh": {"size": [200, 1, 200]}}},
        {"id": "camera", "position": [3, 3, 9], "rotation": [-14, 10, 0]},
        {"id": "a", "position": [-3, 1, 0], "components": {"model": clip, "script": {"path": "scripts/j.rhai"}, "collider": {"shape": "capsule", "size": [0.8, 2, 0.8]}, "rigidbody": {"kind": "dynamic"}, "nav_agent": {"speed": 3}}},
        {"id": "carro", "position": [4, 1, 0], "components": {"model": clip, "collider": {"shape": "box", "size": [1.8, 0.6, 4]}, "rigidbody": {"kind": "dynamic", "mass": 1000},
            "vehicle": {"wheels": [{"object": "fl", "steer": true}, {"object": "fr", "steer": true}, {"object": "rl", "drive": true}, {"object": "rr", "drive": true}]}}},
        wheel("fl", -0.85, -1.3), wheel("fr", 0.85, -1.3), wheel("rl", -0.85, 1.3), wheel("rr", 0.85, 1.3),
        {"id": "carona", "parent": "carro", "position": [0, 0.5, 0], "components": {"model": clip}}]);
    let s = r#"fn on_start() { go_to("a", -3, 0, -9); drive_to("carro", [4, 0, -40]); play_animation("carro", "parado"); this.andou = false; }
        fn on_update(dt) {
            play_animation("a", if going("a") { "andar" } else { "parado" });
            play_animation("carona", if speed("carro") > 5.0 { "pular" } else { "parado" });
            if animation("a") == "andar" { set_var("andou", true); }
            if animation("carona") == "pular" { set_var("pulou", true); }
        }"#;
    let o = run("junto", 600, objects, s, &["get_var(\"andou\") && get_var(\"pulou\")", "animation(\"a\") == \"parado\" && animation(\"carona\") == \"parado\" && animation(\"carro\") == \"parado\"",
        "(position(\"a\").z + 9.0).abs() < 1.0 && (position(\"a\").x + 3.0).abs() < 0.6", "(position(\"carro\").z + 40.0).abs() < 4.0", "position(\"carona\").x == 0 && position(\"carona\").z == 0"], vec![], vec![60, 120, 590]);
    assert_eq!(o.report["ok"], true, "{:#}", o.report);
}

/// Parte do modelo pelo nome: gira, desloca, some e volta; nome errado lista as certas.
#[test]
fn a_part_of_the_model_moves_by_name() {
    let names: Vec<String> = { let b = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/robot.glb")).unwrap(); let n = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
        let j: Value = serde_json::from_slice(&b[20..20 + n]).unwrap(); j["nodes"].as_array().unwrap().iter().filter_map(|x| x["name"].as_str().map(String::from)).collect() };
    let part = names.last().unwrap();
    let o = run("parte", 60, robot(json!({})), &format!("fn on_start() {{ set_part(\"a\", \"{part}\", #{{rotation: [0, 0, 90], position: [0, 0.3, 0], secs: 0.3}}); }}"), &[], vec![], vec![50]);
    assert_eq!(o.report["errors"], json!([]), "{:#}", o.report["errors"]);
    let o = run("parte_errada", 60, robot(json!({})), "fn on_start() { set_part(\"a\", \"porta\", #{rotation: [0, 60, 0]}); }", &[], vec![], vec![]);
    assert!(o.report["errors"][0].as_str().unwrap().contains(part.as_str()), "{:#}", o.report["errors"]);
}
