//! Peca 14: os dados de data/ chegam ao script e a data e hora seguem o relogio do plano.
//! Tambem roda no terminal: `forja -p test_scenes/data run "$(cat test_scenes/data/proof.json)"`.
use forja_core::RunPlan;
use serde_json::Value;

#[test]
fn catalog_and_clock_in_run() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/data");
    let mut plan: RunPlan = serde_json::from_str(&std::fs::read_to_string(root.join("proof.json")).unwrap()).unwrap();
    plan.screenshots.clear();
    let out = std::env::temp_dir().join(format!("forja-prova-dados-{}", std::process::id()));
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    assert_eq!(r["ok"], true, "{r:#}");
}

/// Arquivo que nao existe e JSON quebrado viram erro com o nome do arquivo, sem derrubar o jogo.
#[test]
fn missing_and_broken_files_are_reported() {
    let root = std::env::temp_dir().join(format!("forja-dados-erro-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for d in ["scenes", "scripts", "data"] { std::fs::create_dir_all(root.join(d)).unwrap(); }
    std::fs::write(root.join("forja.json"), r#"{"name": "Meu Jogo", "bundle_id": "com.teste.dados", "version": "0.1.0", "start_scene": "main"}"#).unwrap();
    std::fs::write(root.join("data/ok.json"), r#"[{"id": "a"}]"#).unwrap();
    std::fs::write(root.join("data/quebrado.json"), "[\n{\"id\": }\n]").unwrap();
    std::fs::write(root.join("scripts/s.rhai"), "fn on_start() { set_var(\"a\", data(\"ok\", \"a\").id); data(\"quebrado\"); }").unwrap();
    std::fs::write(root.join("scenes/main.scene.json"), r#"{"objects": [{"id": "s", "components": {"script": {"path": "scripts/s.rhai"}}}]}"#).unwrap();
    let out = root.join(".forja/run");
    forja_runtime::auto::run(&root, RunPlan { frames: 3, expect: vec!["get_var(\"a\") == \"a\"".into(), "data_ids(\"ok\").len() == 1".into()], ..Default::default() }, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let errors = r["errors"].to_string();
    assert!(errors.contains("data/quebrado.json:2"), "{r:#}");
    assert_eq!(r["expect"].as_array().unwrap().iter().filter(|e| e["pass"] == true).count(), 2, "{r:#}");
}
