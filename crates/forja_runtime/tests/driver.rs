//! Motorista automatico dos carros na fisica de verdade, sem janela nem placa de video.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

fn car(id: &str, x: f32, z: f32) -> Vec<Value> {
    let wheel = |n: &str, x: f32, z: f32| json!({"id": format!("{id}_{n}"), "parent": id, "position": [x, -0.35, z], "rotation": [0, 0, 90], "components": {"mesh": {"shape": "cylinder", "size": [0.7, 0.25, 0.7]}}});
    let w = |n: &str| format!("{id}_{n}");
    vec![
        json!({"id": id, "position": [x, 1.0, z], "components": {"mesh": {"shape": "box", "size": [1.8, 0.6, 4]}, "collider": {"friction": 0.2}, "rigidbody": {"kind": "dynamic", "mass": 1000},
            "script": {"path": "scripts/carro.rhai"},
            "vehicle": {"wheels": [{"object": w("fl"), "steer": true}, {"object": w("fr"), "steer": true}, {"object": w("rl"), "drive": true}, {"object": w("rr"), "drive": true}]}}}),
        wheel("fl", -0.85, -1.3), wheel("fr", 0.85, -1.3), wheel("rl", -0.85, 1.3), wheel("rr", 0.85, 1.3),
    ]
}

/// Dois carros num terreno com um predio no meio; o bot manda, como num video gravado pela IA.
fn run(name: &str, secs: f32, bot: &str, expect: &[&str]) -> Value {
    let root = std::env::temp_dir().join(format!("forja-motorista-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Carro", "com.teste.motorista").unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    ops::upsert(&mut s, &[json!({"id": "ground", "components": {"mesh": {"size": [600, 1, 600]}}}),
        json!({"id": "predio", "position": [25, 5, -25], "components": {"mesh": {"shape": "box", "size": [30, 12, 30]}, "collider": {}, "rigidbody": {"kind": "static"}}})]).unwrap();
    ops::upsert(&mut s, &car("heroi", 0.0, 0.0)).unwrap();
    ops::upsert(&mut s, &car("policia", 0.0, 14.0)).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    std::fs::copy(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/dados/basico/sounds/coin.wav"), root.join("sounds/a.wav")).unwrap();
    ops::write(&root.join("scripts/carro.rhai"), "fn on_arrive() { set_var(this.id + \"_chegou\", true); }\n\
        fn on_collision(o) { if o == \"predio\" || o == \"heroi\" { set_var(\"bateu\", this.id + \" em \" + o); } }\n\
        fn on_update(dt) { let r = rotation(this.id); if r.z.abs() > 40.0 { set_var(\"capotou\", this.id); } let k = \"top_\" + this.id; let v = speed(this.id); if get_var(k) == () || get_var(k) < v { set_var(k, v); } }").unwrap();
    let plan = RunPlan { frames: (secs * 60.0) as u32, bot: Some(bot.into()), expect: expect.iter().map(|s| s.to_string()).chain(["get_var(\"capotou\") == ()".into(), "get_var(\"bateu\") == ()".into()]).collect(),
        track: vec!["heroi".into(), "policia".into()], ..Default::default() };
    let out = root.join("out");
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{name}: {r:#}");
    r
}

#[test]
fn goes_to_a_point_around_the_building_and_stops() {
    run("ponto", 14.0, "fn on_start() { drive_to(\"heroi\", [60, 0, -50]); }", &["get_var(\"heroi_chegou\") == true", "!going(\"heroi\")",
        "(position(\"heroi\").x - 60.0).abs() < 6.0", "(position(\"heroi\").z + 50.0).abs() < 6.0", "speed(\"heroi\").abs() < 0.5"]);
}

#[test]
fn follows_a_path_with_tight_corners() {
    run("caminho", 16.0, "fn on_start() { drive_path(\"heroi\", [[0, 0, 0], [0, 0, -50], [50, 0, -50], [50, 0, 0]], 22); }",
        &["get_var(\"heroi_chegou\") == true", "(position(\"heroi\").x - 50.0).abs() < 3.0", "position(\"heroi\").z.abs() < 6.0", "get_var(\"top_heroi\") > 14.0"]);
}

/// O alvo da voltas no predio: a policia nao o ve o tempo todo, e segue o rastro sem bater na parede nem nele.
#[test]
fn chases_around_the_building() {
    run("seguir_e_fugir", 20.0, "fn on_update(dt) { drive_path(\"heroi\", [[0, 0, 0], [0, 0, -50], [50, 0, -50], [50, 0, 0], [0, 0, 0]], 14); chase(\"policia\", \"heroi\"); }",
        &["going(\"heroi\") && going(\"policia\")", "distance(\"heroi\", \"policia\") < 22.0", "speed(\"heroi\") > 4.0", "speed(\"policia\") > 4.0"]);
}

#[test]
fn flees_and_the_wheel_can_be_taken_back() {
    run("fuga", 8.0, "fn on_update(dt) { if time() < 5.0 { flee(\"heroi\", \"policia\"); chase(\"policia\", \"heroi\"); } else { drive(\"heroi\", 0, 0, 1); stop(\"policia\"); } }",
        &["get_var(\"top_heroi\") > 15.0", "position(\"heroi\").z.abs() + position(\"heroi\").x.abs() > 40.0", "!going(\"heroi\") && !going(\"policia\")", "speed(\"policia\").abs() < 1.0"]);
}

/// Em camera lenta o som entra no segundo do video, nao no do jogo.
#[test]
fn sound_follows_the_video_clock_in_slow_motion() {
    let r = run("som", 4.0, "fn on_start() { this.n = 0; set_time_scale(0.5); } fn on_update(dt) { if this.n == 0 && time() > 1.5 { this.n = 1; play_sound(\"sounds/a.wav\", 1); } }", &["time() < 2.2"]);
    let t = r["sound_log"][0][0].as_f64().unwrap();
    assert!((t - 3.0).abs() < 0.1, "tocou em {t}, esperado perto de 3 s de video");
}
