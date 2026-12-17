//! Fumaca de pneu num carro de verdade na fisica: nada parado, nuvem na derrapagem. Sem janela.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

fn run(name: &str, update: &str, frames: u32, expect: &[&str]) -> Value {
    let root = std::env::temp_dir().join(format!("forja-pneu-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Pneu", "com.teste.pneu").unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    let wheel = |id: &str, x: f32, z: f32| json!({"id": id, "parent": "car", "position": [x, -0.35, z], "rotation": [0, 0, 90], "components": {"mesh": {"shape": "cylinder", "size": [0.7, 0.25, 0.7]}}});
    ops::upsert(&mut s, &[
        json!({"id": "ground", "components": {"mesh": {"shape": "box", "size": [600, 1, 600]}, "collider": {}}}),
        json!({"id": "car", "position": [0, 1.2, 0], "components": {"mesh": {"shape": "box", "size": [1.8, 0.6, 4]}, "collider": {}, "rigidbody": {"kind": "dynamic", "mass": 1000},
            "script": {"path": "scripts/car.rhai"}, "particles": {"preset": "tire_smoke"},
            "vehicle": {"grip": 1.3, "wheels": [{"object": "fl", "steer": true}, {"object": "fr", "steer": true}, {"object": "rl", "drive": true}, {"object": "rr", "drive": true}]}}}),
        wheel("fl", -0.85, -1.3), wheel("fr", 0.85, -1.3), wheel("rl", -0.85, 1.3), wheel("rr", 0.85, 1.3),
    ]).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    ops::write(&root.join("scripts/car.rhai"), &format!("fn on_start() {{ this.t = 0.0; set_var(\"max\", 0); }}\n\
        fn on_update(dt) {{ this.t += dt; let t = this.t; {update}\n let n = particle_count(this.id); if n > get_var(\"max\") {{ set_var(\"max\", n); }} }}")).unwrap();
    let out = root.join("out");
    let plan = RunPlan { frames, expect: expect.iter().map(|s| s.to_string()).collect(), ..Default::default() };
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{name}: {r:#}");
    r
}

#[test]
fn carro_parado_nao_solta_fumaca() {
    run("parado", "", 120, &["get_var(\"max\") == 0"]);
}

#[test]
fn derrapagem_e_freada_soltam_fumaca_das_rodas() {
    run("curva", "if t < 2.2 { drive(this.id, 1, 0, 0); } else if t < 4.0 { drive(this.id, 1, 1, 0); } else { drive(this.id, 0, 0.3, 1); }", 270,
        &["get_var(\"max\") > 40"]);
}
