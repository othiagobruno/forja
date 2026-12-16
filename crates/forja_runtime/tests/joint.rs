//! Juntas na fisica do jogo, sem janela.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

fn play(name: &str, frames: u32, objects: Value, script: &str, expect: &[&str]) {
    let root = std::env::temp_dir().join(format!("forja-junta-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Junta", "com.teste.junta").unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    ops::upsert(&mut s, objects.as_array().unwrap()).unwrap();
    ops::upsert(&mut s, &[json!({"id": "juiz", "components": {"script": {"path": "scripts/j.rhai"}}})]).unwrap();
    ops::write(&root.join("scripts/j.rhai"), &format!("fn on_start() {{ this.n = 0; }}\nfn on_update(dt) {{ this.n += 1; let n = this.n; {script} }}")).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    let bad: Vec<_> = forja_core::validate::validate(&root, &s).into_iter().filter(|i| i.level == "error").collect();
    assert!(bad.is_empty(), "{bad:?}");
    let out = root.join("out");
    forja_runtime::auto::run(&root, RunPlan { frames, expect: expect.iter().map(|s| s.to_string()).collect(), track: vec!["a".into()], ..Default::default() }, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{name}: {r:#}");
}
/// Cubo de 1 m e 2 kg.
fn cube(id: &str, p: [f32; 3], joint: Value) -> Value {
    let mut v = json!({"id": id, "position": p, "components": {"mesh": {"shape": "box"}, "collider": {}, "rigidbody": {"kind": "dynamic", "mass": 2}}});
    if !joint.is_null() { v["components"]["joint"] = joint; }
    v
}

#[test]
fn rope_holds_and_is_cut() {
    play("corda", 300, json!([cube("a", [0.0, 6.0, 0.0], json!({"kind": "rope", "to": "teto", "to_anchor": [0, 0, 0]})), {"id": "teto", "position": [0, 8, 0], "components": {"rigidbody": {"kind": "static"}}}]),
        r#"if n == 150 { set_var("preso", position("a").y); detach("a"); }"#, &["get_var(\"preso\") > 5.8 && get_var(\"preso\") < 6.1", "position(\"a\").y < 1.0"]);
}
#[test]
fn hinge_with_motor_and_limit() {
    // Porta presa no mundo pela borda esquerda: gira sem sair do lugar e para em 90 graus.
    let door = json!({"id": "a", "position": [0, 3, 0], "components": {"mesh": {"shape": "box", "size": [2, 2, 0.2]}, "collider": {}, "rigidbody": {"kind": "dynamic", "mass": 10},
        "joint": {"kind": "hinge", "anchor": [-1, 0, 0], "axis": [0, 1, 0], "min": 0, "max": 90, "motor_speed": 60, "motor_force": 200}}});
    play("porta", 240, json!([door]), r#"if n == 60 { set_var("meio", rotation("a").y); }"#,
        &["get_var(\"meio\") > 45.0 && get_var(\"meio\") < 70.0", "(rotation(\"a\").y - 90.0).abs() < 4.0", "(position(\"a\").y - 3.0).abs() < 0.05", "(position(\"a\").x + 1.0).abs() < 0.1 && (position(\"a\").z + 1.0).abs() < 0.1"]);
}
#[test]
fn slider_is_an_elevator() {
    play("trilho", 300, json!([cube("a", [0.0, 2.0, 0.0], json!({"kind": "slider", "axis": [0, 1, 0], "min": 0, "max": 3, "motor_speed": 2}))]),
        r#"if n == 60 { set_var("sobe", position("a").y); } if n == 180 { set_var("topo", position("a").y); set_motor("a", 0); }"#,
        &["get_var(\"sobe\") > 3.6 && get_var(\"sobe\") < 4.2", "(get_var(\"topo\") - 5.0).abs() < 0.1", "(position(\"a\").y - 5.0).abs() < 0.1", "position(\"a\").x.abs() < 0.02"]);
}
#[test]
fn spring_bounces_and_settles() {
    // Em repouso a mola cede g / w^2 = 9.81 / (2*pi*1.5)^2 = 0.11 m.
    play("mola", 600, json!([cube("a", [0.0, 5.0, 0.0], json!({"kind": "spring", "to": "teto", "to_anchor": [0, 0, 0], "length": 1.0, "spring_hz": 1.5})), {"id": "teto", "position": [0, 7, 0], "components": {"rigidbody": {"kind": "static"}}}]),
        r#"let y = position("a").y; if y > get_var("alto", 0.0) { set_var("alto", y); }"#, &["get_var(\"alto\") > 5.95", "(position(\"a\").y - 5.89).abs() < 0.06", "velocity(\"a\").y.abs() < 0.05"]);
}
#[test]
fn trailer_hooks_up_and_breaks() {
    // Engata andando, puxa, e quebra quando o reboque fica pesado demais para a junta.
    let car = json!({"id": "carro", "position": [0, 3, 0], "components": {"rigidbody": {"kind": "kinematic"}}});
    play("reboque", 240, json!([car, cube("a", [0.0, 3.0, 2.0], json!({"kind": "fixed", "break_force": 400}))]),
        r#"if n == 1 { attach("a", "carro"); } set_velocity("carro", 0, 0, if n < 120 { -2 } else { 0 }); if n == 119 { set_var("atras", distance("a", "carro")); set_var("andou", position("a").z); } if n == 180 { impulse("a", 0, -300, 0); }"#,
        &["(get_var(\"atras\") - 2.0).abs() < 0.1", "get_var(\"andou\") < -1.5", "position(\"a\").y < 1.0"]);
}
#[test]
fn copies_have_their_own_joints() {
    // O molde e um gancho parado com um cubo na corda. A corda da copia tem que segurar no gancho da copia.
    let hook = json!({"id": "a", "active": false, "position": [0, 5, 0], "components": {"rigidbody": {"kind": "static"}}});
    let mut b = cube("b", [0.0, -1.5, 0.0], json!({"kind": "rope", "to": "a", "to_anchor": [0, 0, 0]}));
    b["parent"] = json!("a");
    play("copias", 180, json!([hook, b]), r#"if n == 1 { set_var("c", create("a", -3, 6, 0)); create("a", 3, 4, 0); }"#,
        &["(position(get_var(\"c\") + \"/b\").y + 1.5).abs() < 0.1", "(position(\"a#2/b\").y + 1.5).abs() < 0.1"]);
}
#[test]
fn free_motor_keeps_its_speed() {
    let fan = json!({"id": "a", "position": [0, 5, 0], "components": {"mesh": {"shape": "box", "size": [4, 0.1, 0.4]}, "collider": {}, "rigidbody": {"kind": "dynamic", "mass": 8},
        "joint": {"kind": "hinge", "motor_speed": 90}}});
    play("ventilador", 120, json!([fan]), r#"if n == 60 { set_var("a1", rotation("a").y); } if n == 90 { set_var("a2", rotation("a").y); }"#,
        &["((get_var(\"a2\") - get_var(\"a1\") + 720.0) % 360.0 - 45.0).abs() < 3.0", "(position(\"a\").y - 5.0).abs() < 0.02"]);
}
#[test]
fn loses_the_other_side() {
    play("sumiu", 180, json!([cube("a", [0.0, 4.0, 0.0], json!({"kind": "fixed", "to": "base"})), {"id": "base", "position": [0, 6, 0], "components": {"rigidbody": {"kind": "static"}}}]),
        r#"if n == 60 { set_var("antes", position("a").y); destroy("base"); }"#, &["get_var(\"antes\") > 3.95", "position(\"a\").y < 1.0"]);
}
