//! Peca 22, lado do script: baixar e soltar pacotes extras de arquivos (pack_load, pack_unload, pack_state,
//! on_pack) no `run`, onde a descida e simulada. Tambem roda no terminal:
//! `forja -p test_scenes/packs run "$(cat test_scenes/packs/proof.json)"`.
use forja_core::RunPlan;
use serde_json::Value;

fn run(plan: RunPlan, tag: &str) -> Value {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/packs");
    let out = std::env::temp_dir().join(format!("forja-prova-pacotes-{tag}-{}", std::process::id()));
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    r
}
fn failed(r: &Value) -> Vec<&Value> { r["expect"].as_array().unwrap().iter().filter(|e| e["pass"] != true).collect() }

/// Sem bot: o pacote chega no proximo passo, a fase abre com os arquivos dele e solta o pacote ao entrar.
#[test]
fn load_opens_the_level_and_unload_frees_it() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/packs");
    let plan: RunPlan = serde_json::from_str(&std::fs::read_to_string(root.join("proof.json")).unwrap()).unwrap();
    let r = run(plan, "prova");
    assert!(failed(&r).is_empty() && r["errors"].as_array().is_none_or(|e| e.is_empty()), "{r:#}");
    let logs = r["logs"].to_string();
    // O tamanho simulado e o da pasta do pacote no projeto.
    assert!(logs.contains("Pack fase2: downloading 0% (") && logs.contains("Pack fase2 ready") && logs.contains("Pack fase2 released from memory"), "{logs}");
}

/// bot_pack: descida de 1 s com o progresso subindo, e falha com o motivo para a tela de erro.
#[test]
fn bot_chooses_time_and_failure() {
    let plan = RunPlan { frames: 120, bot: Some("fn on_start() { bot_pack(\"fase2\", 1.0); }".into()), expect: [
        "get_var(\"baixando\")", "get_var(\"progresso\") > 0.0 && get_var(\"progresso\") < 1.0",
        "get_var(\"fim_fase2\") == \"ready\"", "get_var(\"na_fase2\")",
    ].map(String::from).to_vec(), ..Default::default() };
    let r = run(plan, "devagar");
    assert!(failed(&r).is_empty(), "{r:#}");
    // Console como no catalogo de textos: um aviso a cada quarto da descida.
    let logs = r["logs"].to_string();
    assert!(["downloading 25%", "downloading 50%", "downloading 75%"].iter().all(|l| logs.contains(&format!("Pack fase2: {l}"))), "{logs}");
    // Com 0,5 s de jogo o pacote ainda esta descendo: a fase nao abriu.
    let plan = RunPlan { frames: 40, bot: Some("fn on_start() { bot_pack(\"fase2\", 1.0); }".into()), expect: [
        "pack_state(\"fase2\").state == \"downloading\"", "get_var(\"fim_fase2\", \"\") == \"\"", "!get_var(\"na_fase2\", false)",
    ].map(String::from).to_vec(), ..Default::default() };
    let r = run(plan, "meio");
    assert!(failed(&r).is_empty(), "{r:#}");
    let plan = RunPlan { frames: 60, bot: Some("fn on_start() { bot_pack(\"fase2\", 0.3, \"sem internet\"); }".into()), expect: [
        "get_var(\"fim_fase2\") == \"failed\"", "get_var(\"erro\") == \"sem internet\"", "!get_var(\"na_fase2\", false)",
        "pack_state(\"fase2\").state == \"failed\"",
    ].map(String::from).to_vec(), ..Default::default() };
    let r = run(plan, "falha");
    assert!(failed(&r).is_empty(), "{r:#}");
    assert!(r["logs"].to_string().contains("Pack fase2 didn't arrive: sem internet"), "{r:#}");
}

/// Nome fora do forja.json e soltar o pacote de instalacao avisam com o que fazer.
#[test]
fn wrong_names_explain() {
    let plan = RunPlan { frames: 3, bot: Some("fn on_start() { pack_load(\"nada\"); }".into()), ..Default::default() };
    let e = run(plan, "nome")["errors"].to_string();
    assert!(e.contains("pack 'nada'") && e.contains("it has: inicio, fase2"), "{e}");
    let plan = RunPlan { frames: 3, bot: Some("fn on_start() { pack_unload(\"inicio\"); }".into()), ..Default::default() };
    let e = run(plan, "instalacao")["errors"].to_string();
    assert!(e.contains("install_time"), "{e}");
}
