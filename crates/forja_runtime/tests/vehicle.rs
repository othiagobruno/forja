//! Dirige um carro de verdade na fisica do jogo, sem janela nem placa de video.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};
use std::path::PathBuf;

/// Roda `frames` quadros com este on_update no carro e devolve o relatorio.
fn drive(name: &str, frames: u32, update: &str, expect: &[&str]) -> Value { drive_with(name, frames, json!([]), update, expect) }
fn drive_with(name: &str, frames: u32, extra: Value, update: &str, expect: &[&str]) -> Value {
    let root: PathBuf = std::env::temp_dir().join(format!("forja-carro-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Carro", "com.teste.carro").unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    let wheel = |id: &str, x: f32, z: f32| json!({"id": id, "parent": "car", "position": [x, -0.35, z], "rotation": [0, 0, 90], "components": {"mesh": {"shape": "cylinder", "size": [0.7, 0.25, 0.7]}}});
    ops::upsert(&mut s, &[
        json!({"id": "ground", "components": {"mesh": {"size": [600, 1, 600]}}}),
        json!({"id": "car", "position": [0, 1.2, 0], "components": {"mesh": {"shape": "box", "size": [1.8, 0.6, 4]}, "collider": {}, "rigidbody": {"kind": "dynamic", "mass": 1000},
            "script": {"path": "scripts/car.rhai"}, "vehicle": {"wheels": [{"object": "fl", "steer": true}, {"object": "fr", "steer": true}, {"object": "rl", "drive": true}, {"object": "rr", "drive": true}]}}}),
        wheel("fl", -0.85, -1.3), wheel("fr", 0.85, -1.3), wheel("rl", -0.85, 1.3), wheel("rr", 0.85, 1.3),
    ]).unwrap();
    ops::upsert(&mut s, extra.as_array().unwrap()).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    ops::write(&root.join("scripts/car.rhai"), &format!("fn on_start() {{ this.t = 0.0; }}\nfn on_update(dt) {{ this.t += dt; let t = this.t; {update} }}")).unwrap();
    let out = root.join("out");
    let plan = RunPlan { frames, expect: expect.iter().map(|s| s.to_string()).collect(), track: vec!["car".into()], ..Default::default() };
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{name}: {r:#}");
    r
}

#[test]
fn rests_on_its_wheels() {
    // Chao em y=0; roda de raio 0.35 a -0.35 do centro: o corpo para em 0.70.
    drive("parado", 240, "", &["grounded(\"car\")", "position(\"car\").y > 0.66 && position(\"car\").y < 0.74", "speed(\"car\").abs() < 0.05"]);
}

#[test]
fn accelerates_straight_and_brakes() {
    drive("reta", 480, "if t < 5.0 { drive(this.id, 1, 0, 0); set_var(\"top\", speed(this.id)); } else { drive(this.id, 0, 0, 1); }",
        &["get_var(\"top\") > 18.0", "get_var(\"top\") < 30.5", "position(\"car\").x.abs() < 0.5", "position(\"car\").z < -40.0", "speed(\"car\").abs() < 0.2"]);
}

#[test]
fn steers_right_without_flipping() {
    // Mede 1.5 s depois de virar: mais tarde o carro ja fechou a volta.
    drive("curva", 180, "drive(this.id, 0.6, if t > 1.5 { 1 } else { 0 }, 0); let r = rotation(this.id); if r.z.abs() > 25.0 || r.x.abs() > 25.0 { set_var(\"flip\", true); }",
        &["get_var(\"flip\") == ()", "position(\"car\").x > 4.0", "speed(\"car\") > 3.0"]);
}

#[test]
fn reverses_and_lowers() {
    drive("re", 300, "drive(this.id, -1, 0, 0); set_ride_height(this.id, -0.12);", &["speed(\"car\") < -3.0", "position(\"car\").z > 5.0", "position(\"car\").y < 0.63"]);
}

/// Numa curva fechada o reboque, que escorrega, entra embaixo do carro. As rodas nao podem subir nele e decolar.
#[test]
fn tight_turn_with_trailer_stays_on_the_ground() {
    let trailer = json!({"id": "reboque", "position": [0, 0.75, 4.2], "components": {"mesh": {"shape": "box", "size": [1.5, 0.5, 2]}, "collider": {"friction": 0.02},
        "rigidbody": {"kind": "dynamic", "mass": 150}, "joint": {"kind": "hinge", "to": "car", "anchor": [0, 0, -2], "axis": [0, 1, 0]}}});
    drive_with("reboque", 360, json!([trailer]), "drive(this.id, if speed(this.id) < 9.0 { 0.8 } else { 0.0 }, if t > 1.2 { 0.75 } else { 0 }, 0); let y = position(this.id).y; if t > 1.0 && y > get_var(\"alto\", 0.0) { set_var(\"alto\", y); }",
        &["get_var(\"alto\") < 0.85", "position(\"car\").y > 0.5", "distance(\"car\", \"reboque\") < 4.4"]);
}
