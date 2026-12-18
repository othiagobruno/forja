//! Peca 15, lado do script: anuncios, compras, config remota, login e notificacao no modo teste do `run`, com os
//! eventos chegando em todos os scripts. Tambem roda no terminal:
//! `forja -p test_scenes/services run "$(cat test_scenes/services/proof.json)"`.
use forja_core::RunPlan;
use serde_json::Value;

fn run(plan: RunPlan, tag: &str) -> Value {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/services");
    let out = std::env::temp_dir().join(format!("forja-prova-servicos-{tag}-{}", std::process::id()));
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    r
}

#[test]
fn test_mode_answers_reach_every_script() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/services");
    let plan: RunPlan = serde_json::from_str(&std::fs::read_to_string(root.join("proof.json")).unwrap()).unwrap();
    let r = run(plan, "teste");
    assert_eq!(r["ok"], true, "{r:#}");
    // Analytics, travamento e notificacao viram linhas no Console.
    let logs = r["logs"].to_string();
    assert!(logs.contains("analytics.event") && logs.contains("crash.log") && logs.contains("notify.schedule") && logs.contains("consent.ask"), "{logs}");
}

/// bot_ad, bot_purchase e remote_set escolhem outra resposta; nome errado e produto fora do forja.json avisam.
#[test]
fn bots_choose_other_answers() {
    let bot = r#"
fn on_start() { bot_ad("failed"); bot_purchase("cancelled"); remote_set("vidas", 7); }
fn on_update(dt) {
    if time() > 0.1 && get_var("b", 0) == 0 {
        set_var("b", 1);
        show_ad("interstitial");
        buy("passe_mensal");
        set_var("v2", remote("vidas", 0));
    }
}"#;
    let plan = RunPlan { frames: 30, bot: Some(bot.into()), expect: vec![
        "get_var(\"ad_interstitial\") == \"failed\"".into(), "get_var(\"compra_passe_mensal\") == \"cancelled\"".into(),
        "get_var(\"v2\") == 7".into(), "!owns(\"passe_mensal\")".into()], ..Default::default() };
    let r = run(plan, "bot");
    let failed: Vec<_> = r["expect"].as_array().unwrap().iter().filter(|e| e["pass"] != true).collect();
    assert!(failed.is_empty(), "{r:#}");
    let plan = RunPlan { frames: 3, bot: Some("fn on_start() { buy(\"nao_existe\"); }".into()), ..Default::default() };
    let r = run(plan, "erro");
    assert!(r["errors"].to_string().contains("nao_existe") && r["errors"].to_string().contains("moedas_100"), "{r:#}");
    // Compra pedida logo antes de trocar de cena: o resultado chega na cena nova.
    let bot = r#"
fn on_update(dt) { if time() > 0.1 && load("pediu", false) == false { save("pediu", true); buy("moedas_100"); load_scene("main"); } }
fn on_purchase(id, r) { save("bot_compra", r); }"#;
    let plan = RunPlan { frames: 30, bot: Some(bot.into()), expect: vec!["load(\"bot_compra\", \"\") == \"ok\"".into()], ..Default::default() };
    let r = run(plan, "cena");
    assert_eq!(r["expect"][0]["pass"], true, "{r:#}");
}
