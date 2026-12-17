//! Os mesmos comandos para personagem, passaro, drone com corpo e bola: go_path, go_to, chase, flee e wander.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

fn run(name: &str, secs: f32, script: &str, expect: &[&str]) {
    let root = std::env::temp_dir().join(format!("forja-vida-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Vida", "com.teste.vida").unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    ops::upsert(&mut s, &[
        json!({"id": "ground", "components": {"mesh": {"size": [120, 1, 120]}}}),
        json!({"id": "muro", "position": [0, 2, -8], "components": {"mesh": {"shape": "box", "size": [8, 5, 1]}, "collider": {}, "rigidbody": {"kind": "static"}}}),
        json!({"id": "pessoa", "position": [0, 1, 0], "components": {"collider": {"shape": "capsule", "size": [0.8, 1.8, 0.8]}, "rigidbody": {"kind": "dynamic", "lock_rotation": true}, "nav_agent": {"speed": 4}, "script": {"path": "scripts/eco.rhai"}}}),
        json!({"id": "passaro", "position": [0, 3, 0], "components": {"mesh": {"shape": "cone", "size": [0.4, 0.8, 0.4]}, "script": {"path": "scripts/eco.rhai"}}}),
        json!({"id": "drone", "position": [10, 2, 10], "components": {"mesh": {"shape": "box", "size": [1, 0.3, 1]}, "collider": {}, "rigidbody": {"kind": "kinematic"}, "script": {"path": "scripts/eco.rhai"}}}),
        json!({"id": "bola", "position": [-20, 0.6, 0], "components": {"mesh": {"shape": "sphere", "size": [1, 1, 1]}, "collider": {}, "rigidbody": {"kind": "dynamic"}, "script": {"path": "scripts/eco.rhai"}}}),
    ]).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    ops::write(&root.join("scripts/eco.rhai"), "fn on_arrive() { set_var(this.id + \"_chegou\", get_var(this.id + \"_chegou\", 0) + 1); }\nfn on_collision(o) { set_var(this.id + \"_\" + o, true); }").unwrap();
    let plan = RunPlan { frames: (secs * 60.0) as u32, bot: Some(script.into()), expect: expect.iter().map(|s| s.to_string()).collect(),
        track: ["pessoa", "passaro", "drone", "bola"].map(String::from).to_vec(), ..Default::default() };
    let out = root.join("out");
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{name}: {r:#}");
}

#[test]
fn everything_follows_a_path_and_arrives_once() {
    run("caminho", 9.0, r#"fn on_start() {
            go_path("pessoa", [[0, 0, 0], [8, 0, 0], [8, 0, -14], [0, 0, -14]]);
            go_path("passaro", [[0, 3, 0], [10, 6, 0], [10, 8, -20], [0, 5, -20]], 8);
            go_path("drone", [[10, 2, 10], [20, 4, 10], [20, 4, 20]], 6);
            go_path("bola", [[-20, 0, 0], [-20, 0, 12], [-10, 0, 12]], 5);
            set_var("alto", 0.0);
        }
        fn on_update(dt) { if position("passaro").y > get_var("alto") { set_var("alto", position("passaro").y); } if going("pessoa") { set_var("ia", true); } }"#,
        &["get_var(\"ia\")", "get_var(\"pessoa_chegou\") == 1", "get_var(\"passaro_chegou\") == 1", "get_var(\"drone_chegou\") == 1", "get_var(\"bola_chegou\") == 1",
        "position(\"pessoa\").x.abs() < 1.0 && (position(\"pessoa\").z + 14.0).abs() < 1.0", "position(\"passaro\").x.abs() < 0.6 && (position(\"passaro\").z + 20.0).abs() < 0.6 && (position(\"passaro\").y - 5.0).abs() < 0.6",
        "(position(\"drone\").x - 20.0).abs() < 0.6 && (position(\"drone\").z - 20.0).abs() < 0.6", "get_var(\"alto\") > 7.0",
        "!going(\"pessoa\") && !going(\"passaro\") && !going(\"drone\") && !going(\"bola\")"]);
}

/// O passaro persegue a pessoa, que da a volta no muro; o drone foge da bola, que o persegue pelo chao.
#[test]
fn everything_chases_and_flees() {
    run("caca", 8.0, r#"fn on_update(dt) {
            go_path("pessoa", [[0, 0, 0], [8, 0, 0], [8, 0, -14], [-8, 0, -14], [-8, 0, 0], [0, 0, 0]]);
            chase("passaro", "pessoa", 1.5, 9);
            flee("drone", "bola", 6);
            follow("bola", "drone", 5);
        }"#, &["distance(\"passaro\", \"pessoa\") < 3.0", "get_var(\"passaro_chegou\") >= 1", "distance(\"drone\", \"bola\") > 20.0", "position(\"bola\").y < 1.5 && position(\"bola\").y > 0.3",
        "going(\"pessoa\") && going(\"passaro\") && going(\"drone\") && going(\"bola\")"]);
}

#[test]
fn everything_wanders_near_home_until_stopped() {
    run("passeio", 14.0, r#"fn on_start() { for id in ["pessoa", "passaro", "drone", "bola"] { wander(id, 6); } set_var("andou", 0.0); set_var("longe", 0.0); this.p = position("passaro"); }
        fn on_update(dt) {
            let p = position("passaro");
            let dx = p.x - this.p.x; let dz = p.z - this.p.z;
            set_var("andou", get_var("andou") + sqrt(dx * dx + dz * dz)); this.p = p;
            let r = sqrt(p.x * p.x + p.z * p.z);
            if r > get_var("longe") { set_var("longe", r); }
            if time() > 12.0 { for id in ["pessoa", "passaro", "drone", "bola"] { stop(id); } }
        }"#, &["get_var(\"andou\") > 25.0", "get_var(\"longe\") < 9.0", "get_var(\"longe\") > 2.0", "!going(\"passaro\") && !going(\"pessoa\") && !going(\"bola\") && !going(\"drone\")",
        "position(\"pessoa\").x.abs() < 8.0", "velocity(\"drone\").x == 0"]);
}
#[test]
fn flying_goes_over_the_wall() {
    run("muro", 5.0, r#"fn on_start() { go_to("passaro", 0, 3, -16, 6); }"#, &["get_var(\"passaro_chegou\") == 1", "(position(\"passaro\").z + 16.0).abs() < 0.5"]);
}

/// Dois corpos que a fisica nao empurra: o par so e calculado porque o script do drone tem on_collision.
#[test]
fn a_still_wall_touched_by_a_moved_body_is_heard() {
    run("ouvir", 5.0, r#"fn on_start() { go_path("drone", [[10, 2, 10], [10, 2, -8], [-10, 2, -8]], 8); }"#, &["get_var(\"drone_muro\") == true", "get_var(\"drone_chegou\") == 1"]);
}
