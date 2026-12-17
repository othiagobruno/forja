//! Corpos parados dormem na fisica (projetos grandes: corpo parado nao custa nada por passo), mas
//! tudo o que o jogo faz com eles precisa acorda-los. Cada caso deixa o cubo cair e assentar no chao
//! (dorme bem antes do quadro 300) e so entao mexe nele.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

fn play(name: &str, objects: Value, script: &str, expect: &[&str]) {
    let root = std::env::temp_dir().join(format!("forja-sono-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Sono", "com.teste.sono").unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    let mut all = vec![
        json!({"id": "chao", "position": [0, -0.5, 0], "components": {"mesh": {"shape": "box", "size": [40, 1, 40]}, "collider": {}}}),
        json!({"id": "a", "position": [0, 2, 0], "components": {"mesh": {"shape": "box"}, "collider": {}, "rigidbody": {"kind": "dynamic", "mass": 1}}}),
    ];
    all.extend(objects.as_array().unwrap().iter().cloned());
    ops::upsert(&mut s, &all).unwrap();
    ops::upsert(&mut s, &[json!({"id": "juiz", "components": {"script": {"path": "scripts/j.rhai"}}})]).unwrap();
    ops::write(&root.join("scripts/j.rhai"), &format!("fn on_start() {{ this.n = 0; }}\nfn on_update(dt) {{ this.n += 1; let n = this.n; {script} }}")).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    let out = root.join("out");
    forja_runtime::auto::run(&root, RunPlan { frames: 480, expect: expect.iter().map(|s| s.to_string()).collect(), track: vec!["a".into()], ..Default::default() }, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{name}: {r:#}");
}

/// Antes de mexer: o cubo ja assentou (garante que o caso testa um corpo parado, nao um caindo).
const PARADO: &str = r#"if n == 299 { set_var("y0", position("a").y); let v = velocity("a"); set_var("v0", v.x.abs() + v.y.abs() + v.z.abs()); }"#;
const ASSENTOU: &str = "(get_var(\"y0\") - 0.5).abs() < 0.05 && get_var(\"v0\") < 0.01";

#[test]
fn velocidade_do_script_acorda() {
    play("vel", json!([]), &format!("{PARADO} if n == 300 {{ set_velocity(\"a\", 3, 0, 0); }}"), &[ASSENTOU, "position(\"a\").x > 0.5"]);
}

#[test]
fn impulso_acorda() {
    play("impulso", json!([]), &format!("{PARADO} if n == 300 {{ impulse(\"a\", 0, 6, 0); }} if position(\"a\").y > get_var(\"alto\", 0.0) && n > 300 {{ set_var(\"alto\", position(\"a\").y); }}"),
        &[ASSENTOU, "get_var(\"alto\") > 1.5"]);
}

#[test]
fn mudar_a_posicao_acorda_e_ele_cai() {
    play("pos", json!([]), &format!("{PARADO} if n == 300 {{ set_position(\"a\", 0, 5, 0); }} if n == 301 {{ set_var(\"alto\", position(\"a\").y); }}"),
        &[ASSENTOU, "get_var(\"alto\") > 4.5", "(position(\"a\").y - 0.5).abs() < 0.05"]);
}

#[test]
fn batida_de_outro_corpo_acorda() {
    let b = json!({"id": "b", "position": [4, 0.5, 0], "components": {"mesh": {"shape": "box"}, "collider": {}, "rigidbody": {"kind": "dynamic", "mass": 5}}});
    play("batida", json!([b]), &format!("{PARADO} if n == 300 {{ set_velocity(\"b\", -8, 0, 0); }}"), &[ASSENTOU, "position(\"a\").x < -0.5"]);
}

#[test]
fn plataforma_cinematica_carrega_quem_dorme_em_cima() {
    // O cubo comeca em cima da plataforma (a 2 m), dorme, e a plataforma sobe 3 m.
    let p = json!({"id": "p", "position": [0, 1, 0], "components": {"mesh": {"shape": "box", "size": [4, 0.4, 4]}, "collider": {}, "rigidbody": {"kind": "kinematic"}}});
    play("plataforma", json!([p]), r#"if n == 1 { set_position("a", 0, 2.5, 0); } if n == 299 { set_var("y0", position("a").y); } if n == 300 { move_to("p", 0, 4, 0, 1.5); }"#,
        &["(get_var(\"y0\") - 1.7).abs() < 0.1", "(position(\"a\").y - 4.7).abs() < 0.2"]);
}

#[test]
fn plataforma_que_desce_deixa_cair_quem_dorme_em_cima() {
    // A plataforma sai de baixo do cubo adormecido: ele precisa acordar e cair junto.
    let p = json!({"id": "p", "position": [0, 4, 0], "components": {"mesh": {"shape": "box", "size": [4, 0.4, 4]}, "collider": {}, "rigidbody": {"kind": "kinematic"}}});
    play("desce", json!([p]), r#"if n == 1 { set_position("a", 0, 5.5, 0); } if n == 299 { set_var("y0", position("a").y); } if n == 300 { move_to("p", 0, 1.5, 0, 1.0); }"#,
        &["(get_var(\"y0\") - 4.7).abs() < 0.1", "(position(\"a\").y - 2.2).abs() < 0.2"]);
}
