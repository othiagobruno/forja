//! Editar com o jogo rodando: a mudanca entra sem reiniciar o script nem desfazer o que o jogo fez.
use forja_core::{LiveEdit, RunPlan, ops};
use serde_json::{Value, json};

fn play(name: &str, objects: Value, script: &str, edits: Vec<(u32, Value, &[&str])>, expect: &[&str]) {
    let root = std::env::temp_dir().join(format!("forja-aovivo-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Vivo", "com.teste.vivo").unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    ops::upsert(&mut s, objects.as_array().unwrap()).unwrap();
    ops::write(&root.join("scripts/j.rhai"), script).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    // Arquivos que a cena do comeco nao usa: so chegam com a mudanca.
    ops::write(&root.join("scripts/novo.rhai"), "fn on_start() { set_var(\"novo\", get_var(\"novo\", 0) + 1); }").unwrap();
    std::fs::create_dir_all(root.join("models")).unwrap();
    std::fs::copy(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/dados/robo.glb"), root.join("models/robo.glb")).unwrap();
    let edits = edits.into_iter().map(|(frame, v, r)| LiveEdit { frame, upsert: v.as_array().unwrap().clone(), remove: r.iter().map(|s| s.to_string()).collect() }).collect();
    let out = root.join("out");
    forja_runtime::auto::run(&root, RunPlan { frames: 120, edits, expect: expect.iter().map(|s| s.to_string()).collect(), ..Default::default() }, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{name}: {r:#}");
}
fn cart(body: Value) -> Value {
    json!({"id": "a", "position": [0, 20, 0], "components": {"mesh": {"shape": "box"}, "collider": {}, "rigidbody": body, "script": {"path": "scripts/j.rhai", "params": {"n": 1}}}})
}
/// Anda a 2 m/s e conta os passos. `starts` denuncia se o script recomecou.
const WALK: &str = r#"
fn on_start() { this.steps = 0; set_var("starts", get_var("starts", 0) + 1); set_velocity("a", 2, 0, 0); }
fn on_update(dt) { this.steps += 1; set_var("steps", this.steps); set_var("n", this.params.n); }"#;

#[test]
fn change_one_number_and_the_rest_goes_on() {
    let body = json!({"kind": "dynamic", "gravity_scale": 0});
    play("eixo", json!([cart(body)]), WALK, vec![(60, json!([{"id": "a", "position": [0, 30, 0], "components": {"mesh": {"shape": "box", "color": "#00ff00"}}}]), &[])],
        // Subiu para 30, mas continuou andando em X de onde estava.
        &["(position(\"a\").y - 30.0).abs() < 0.05", "position(\"a\").x > 3.8", "get_var(\"starts\") == 1", "get_var(\"steps\") > 115"]);
}
#[test]
fn rebuilt_body_keeps_place_speed_and_script() {
    play("massa", json!([cart(json!({"kind": "dynamic", "gravity_scale": 0, "mass": 1}))]), WALK,
        vec![(60, json!([{"id": "a", "components": {"rigidbody": {"kind": "dynamic", "gravity_scale": 0, "mass": 9}, "script": {"path": "scripts/j.rhai", "params": {"n": 7}}}}]), &[])],
        &["position(\"a\").x > 3.8 && velocity(\"a\").x > 1.9", "get_var(\"starts\") == 1 && get_var(\"steps\") > 115", "get_var(\"n\") == 7"]);
}
#[test]
fn removed_and_restored_object_starts_again_once() {
    play("volta", json!([cart(json!({"kind": "dynamic", "gravity_scale": 0}))]), WALK,
        vec![(50, json!([]), &["a"]), (60, json!([cart(json!({"kind": "dynamic", "gravity_scale": 0}))]), &[])],
        &["get_var(\"starts\") == 2", "get_var(\"steps\") < 65 && get_var(\"steps\") > 50", "position(\"a\").x < 2.2"]);
}
#[test]
fn new_template_can_be_created_by_the_script() {
    let s = r#"fn on_update(dt) { if time() > 1.5 && get_var("c", "") == "" { set_var("c", create("bala", 1, 2, 3)); } }"#;
    play("molde", json!([cart(json!({"kind": "static"}))]), s, vec![(30, json!([{"id": "bala", "active": false, "components": {"mesh": {"shape": "sphere"}}}]), &[])],
        &["exists(get_var(\"c\")) && !exists(\"bala\")"]);
}
/// Objeto novo com script e modelo que o jogo ainda nao tinha: espera carregar e entra inteiro. As mudancas que
/// chegam nesse meio tempo somam, em vez de se perderem.
#[test]
fn new_object_waits_for_its_files() {
    let new = json!([{"id": "n", "position": [5, 0, 0], "components": {"script": {"path": "scripts/novo.rhai"}, "model": {"path": "models/robo.glb"}, "collider": {}}}]);
    let next = json!([{"id": "a", "position": [0, 30, 0]}, {"id": "bola", "position": [50, 12, 0], "components": {"mesh": {"shape": "sphere", "size": [0.4, 0.4, 0.4]}, "collider": {}, "rigidbody": {"kind": "dynamic"}}}]);
    play("arquivo-novo", json!([cart(json!({"kind": "dynamic", "gravity_scale": 0}))]), WALK, vec![(20, new, &[]), (21, next, &[])],
        &["get_var(\"novo\") == 1", "get_var(\"starts\") == 1", "(position(\"a\").y - 30.0).abs() < 0.05", "exists(\"bola\")",
          // O collider do modelo existe: um raio de cima bate nele.
          "raycast_from(5, 11, 0, 0, -1, 0, 30).id == \"n\""]);
}
/// Arquivo que nao existe vira erro, e o resto da mudanca entra.
#[test]
fn missing_file_is_reported_and_the_rest_lands() {
    let r = std::panic::catch_unwind(|| play("sem-arquivo", json!([cart(json!({"kind": "dynamic", "gravity_scale": 0}))]), WALK,
        vec![(20, json!([{"id": "a", "position": [0, 30, 0]}, {"id": "n", "components": {"script": {"path": "scripts/sumiu.rhai"}}}]), &[])], &["(position(\"a\").y - 30.0).abs() < 0.05"]));
    let m = r.unwrap_err().downcast_ref::<String>().cloned().unwrap_or_default();
    assert!(m.contains("arquivo 'scripts/sumiu.rhai' nao carregou") && m.contains("\"pass\": true"), "{m}");
}
