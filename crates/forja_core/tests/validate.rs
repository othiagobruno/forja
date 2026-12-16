//! Cada problema que o validador conhece, com um caso que dispara e um que nao dispara.
//! A IA e o editor confiam nestes codigos para corrigir cenas sozinhos.
use forja_core::{Scene, validate::{Issue, syntax_error, validate}};
use serde_json::{Value, json};
use std::path::PathBuf;

/// Pasta temporaria propria de cada teste, apagada no fim.
struct Tmp(PathBuf);
impl Tmp {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("forja-validate-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(p.join("scripts")).unwrap();
        Tmp(p)
    }
    fn file(&self, rel: &str, text: &str) -> &Self { std::fs::write(self.0.join(rel), text).unwrap(); self }
}
impl Drop for Tmp { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

fn camera() -> Value { json!({"id": "camera", "components": {"camera": {}}}) }
fn sun() -> Value { json!({"id": "sun", "components": {"light": {"kind": "directional", "intensity": 9000, "shadows": true}}}) }
fn ground() -> Value { json!({"id": "ground", "components": {"mesh": {"shape": "box", "size": [20, 1, 20]}, "rigidbody": {"kind": "static"}, "collider": {}}}) }

/// Cena valida (camera, luz, chao) mais os objetos do teste.
fn scene(extra: Value) -> Scene { scene_only(json!([camera(), sun(), ground()]), extra) }
fn scene_only(base: Value, extra: Value) -> Scene {
    let mut objs = base.as_array().unwrap().clone();
    objs.extend(extra.as_array().unwrap().iter().cloned());
    serde_json::from_value(json!({"objects": objs})).unwrap()
}
fn codes(issues: &[Issue]) -> Vec<(&'static str, &'static str, String)> { issues.iter().map(|i| (i.level, i.code, i.object.clone())).collect() }
fn has(issues: &[Issue], level: &str, code: &str, object: &str) -> bool { issues.iter().any(|i| i.level == level && i.code == code && i.object == object) }

#[test]
fn clean_scene_has_no_issues() {
    let t = Tmp::new("clean");
    let issues = validate(&t.0, &scene(json!([])));
    assert!(issues.is_empty(), "{:?}", codes(&issues));
}

#[test]
fn every_issue_explains_the_fix() {
    let t = Tmp::new("fix");
    let s = scene(json!([{"id": "a", "parent": "nao_existe", "scale": [0, 1, 1]}]));
    let issues = validate(&t.0, &s);
    assert!(!issues.is_empty());
    for i in &issues { assert!(!i.message.is_empty() && !i.fix.is_empty(), "{i:?}"); }
}

#[test]
fn duplicate_id() {
    let t = Tmp::new("dup");
    let issues = validate(&t.0, &scene(json!([{"id": "x"}, {"id": "x"}])));
    assert_eq!(issues.iter().filter(|i| i.code == "duplicate_id").count(), 1, "{:?}", codes(&issues));
}

#[test]
fn parents_missing_and_cycles() {
    let t = Tmp::new("parents");
    let issues = validate(&t.0, &scene(json!([{"id": "orfao", "parent": "fantasma"}])));
    assert!(has(&issues, "error", "missing_parent", "orfao"), "{:?}", codes(&issues));

    let issues = validate(&t.0, &scene(json!([{"id": "a", "parent": "b"}, {"id": "b", "parent": "a"}])));
    assert!(has(&issues, "error", "parent_cycle", "a") && has(&issues, "error", "parent_cycle", "b"), "{:?}", codes(&issues));

    let issues = validate(&t.0, &scene(json!([{"id": "eu", "parent": "eu"}])));
    assert!(has(&issues, "error", "parent_cycle", "eu"), "{:?}", codes(&issues));

    // Ciclo mais acima na arvore: o filho nao pode travar o validador.
    let issues = validate(&t.0, &scene(json!([{"id": "a", "parent": "b"}, {"id": "b", "parent": "a"}, {"id": "neto", "parent": "a"}])));
    assert!(issues.iter().any(|i| i.code == "parent_cycle"), "{:?}", codes(&issues));

    let issues = validate(&t.0, &scene(json!([{"id": "pai"}, {"id": "filho", "parent": "pai"}, {"id": "neto", "parent": "filho"}])));
    assert!(issues.is_empty(), "{:?}", codes(&issues));
}

#[test]
fn colors() {
    let t = Tmp::new("colors");
    let mut s = scene(json!([
        {"id": "ok6", "components": {"mesh": {"shape": "box", "color": "#ff8800"}}},
        {"id": "ok8", "components": {"mesh": {"shape": "box", "color": "#ff880080"}}},
        {"id": "nome", "components": {"mesh": {"shape": "box", "color": "red"}}},
        {"id": "curta", "components": {"text": {"text": "oi", "color": "#fff"}}},
    ]));
    s.settings.sky_color = "azul".into();
    let issues = validate(&t.0, &s);
    assert!(has(&issues, "error", "bad_color", "nome") && has(&issues, "error", "bad_color", "curta"), "{:?}", codes(&issues));
    assert!(has(&issues, "error", "bad_color", ""), "cor de settings: {:?}", codes(&issues));
    assert!(!issues.iter().any(|i| i.object == "ok6" || i.object == "ok8"), "{:?}", codes(&issues));
}

#[test]
fn scale_size_and_mass_must_be_positive() {
    let t = Tmp::new("sizes");
    let issues = validate(&t.0, &scene(json!([
        {"id": "s0", "scale": [1, 0, 1]},
        {"id": "s-", "scale": [-1, 1, 1]},
        {"id": "m0", "components": {"mesh": {"shape": "box", "size": [1, 0, 1]}}},
        {"id": "c0", "components": {"collider": {"shape": "box", "size": [0, 1, 1]}}},
        {"id": "p0", "components": {"rigidbody": {"kind": "dynamic", "mass": 0}, "collider": {"shape": "sphere"}}},
    ])));
    assert!(has(&issues, "error", "bad_scale", "s0") && has(&issues, "error", "bad_scale", "s-"), "{:?}", codes(&issues));
    assert!(has(&issues, "error", "bad_size", "m0") && has(&issues, "error", "bad_size", "c0"), "{:?}", codes(&issues));
    assert!(has(&issues, "error", "bad_mass", "p0"), "{:?}", codes(&issues));
}

#[test]
fn physics_warnings() {
    let t = Tmp::new("physics");
    let issues = validate(&t.0, &scene(json!([
        {"id": "sem_forma", "components": {"collider": {}}},
        {"id": "com_malha", "components": {"mesh": {"shape": "box"}, "collider": {}}},
        {"id": "fantasma", "components": {"rigidbody": {"kind": "dynamic"}}},
        {"id": "pai"},
        {"id": "filho", "parent": "pai", "components": {"rigidbody": {"kind": "dynamic"}, "collider": {"shape": "box"}}},
        {"id": "filho_fixo", "parent": "pai", "components": {"rigidbody": {"kind": "kinematic"}, "collider": {"shape": "box"}}},
    ])));
    assert!(has(&issues, "error", "collider_without_shape", "sem_forma"), "{:?}", codes(&issues));
    assert!(!issues.iter().any(|i| i.object == "com_malha"), "{:?}", codes(&issues));
    assert!(has(&issues, "warning", "body_without_collider", "fantasma"), "{:?}", codes(&issues));
    assert!(has(&issues, "warning", "nested_body", "filho"), "{:?}", codes(&issues));
    assert!(!issues.iter().any(|i| i.object == "filho_fixo"), "{:?}", codes(&issues));
}

#[test]
fn cameras_and_lights() {
    let t = Tmp::new("cams");
    let issues = validate(&t.0, &scene_only(json!([sun(), ground()]), json!([])));
    assert!(has(&issues, "error", "no_camera", ""), "{:?}", codes(&issues));

    // Camera inativa (molde) nao conta.
    let issues = validate(&t.0, &scene_only(json!([sun(), ground()]), json!([{"id": "molde", "active": false, "components": {"camera": {}}}])));
    assert!(has(&issues, "error", "no_camera", ""), "{:?}", codes(&issues));

    let issues = validate(&t.0, &scene(json!([{"id": "cam2", "components": {"camera": {}}}])));
    assert!(has(&issues, "warning", "many_cameras", ""), "{:?}", codes(&issues));

    let issues = validate(&t.0, &scene(json!([{"id": "segue", "components": {"camera": {"follow": "ninguem"}}}])));
    assert!(has(&issues, "error", "missing_target", "segue"), "{:?}", codes(&issues));

    let issues = validate(&t.0, &scene_only(json!([camera(), ground()]), json!([])));
    assert!(has(&issues, "warning", "no_light", ""), "{:?}", codes(&issues));
    // Sem malha nao precisa de luz.
    let issues = validate(&t.0, &scene_only(json!([camera()]), json!([])));
    assert!(issues.is_empty(), "{:?}", codes(&issues));

    let issues = validate(&t.0, &scene(json!([{"id": "sun2", "components": {"light": {"kind": "point", "intensity": 100, "shadows": true}}}])));
    assert!(has(&issues, "warning", "mobile_shadows", ""), "{:?}", codes(&issues));
}

#[test]
fn files_paths_and_scripts() {
    let t = Tmp::new("files");
    t.file("scripts/bom.rhai", "fn on_update(dt) { let x = 1; }\n").file("scripts/ruim.rhai", "fn on_update(dt) { let x = ; }\n");
    let issues = validate(&t.0, &scene(json!([
        {"id": "bom", "components": {"script": {"path": "scripts/bom.rhai"}}},
        {"id": "ruim", "components": {"script": {"path": "scripts/ruim.rhai"}}},
        {"id": "sumiu", "components": {"audio": {"path": "sounds/nao_tem.wav"}}},
        {"id": "fora", "components": {"model": {"path": "../fora.glb"}}},
        {"id": "absoluto", "components": {"sprite": {"image": "/etc/passwd"}}},
    ])));
    assert!(!issues.iter().any(|i| i.object == "bom"), "{:?}", codes(&issues));
    let ruim = issues.iter().find(|i| i.code == "script_syntax" && i.object == "ruim").unwrap_or_else(|| panic!("{:?}", codes(&issues)));
    assert!(ruim.message.contains("line 1"), "o erro precisa da linha: {}", ruim.message);
    assert!(has(&issues, "error", "missing_file", "sumiu"), "{:?}", codes(&issues));
    assert!(has(&issues, "error", "bad_path", "fora") && has(&issues, "error", "bad_path", "absoluto"), "{:?}", codes(&issues));
}

#[test]
fn reserved_keyword_gets_a_hint() {
    let e = syntax_error("let fn = 1;").expect("deveria falhar");
    assert!(!e.is_empty());
    assert!(syntax_error("fn on_start() { this.vidas = 3; }").is_none());
    // Palavra reservada do Rhai que nao e usada pela linguagem.
    let e = syntax_error("let var = 1;").expect("var e reservada");
    assert!(e.contains("Palavra reservada"), "{e}");
}
