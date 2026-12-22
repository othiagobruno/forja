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

/// Tokens and receipts for the game's server, in test mode: the login event has the provider and a fake token
/// (`player()` keeps neither the token nor `test`), login_token asks again, on_receipt arrives right before
/// on_purchase "ok" (also when bot_purchase chose the answer) and finish_purchase goes to the phone.
#[test]
fn login_tokens_and_purchase_receipts() {
    let bot = r#"
fn on_start() { bot_purchase("ok"); login("google"); }
fn on_update(dt) {
    if time() > 0.1 && get_var("step", 0) == 0 { set_var("step", 1); buy("moedas_100"); login_token(); }
}
fn on_login(p) { if p != () { set_var("logins", get_var("logins", 0) + 1); set_var("tok", p.id_token); set_var("prov", p.provider); set_var("ptest", p.test); } }
fn on_receipt(id, r) { set_var("last_r", id); set_var("rtoken", r.token); set_var("rjws", r.signed_transaction); set_var("rtest", r.test); set_var("rprod", r.product); finish_purchase(id); }
fn on_purchase(id, res) {
    // Every "ok" comes right after its receipt.
    if res == "ok" { if get_var("last_r", "") != id { set_var("bad", id); } set_var("last_r", ""); set_var("oks", get_var("oks", 0) + 1); }
}"#;
    // The proof scene's own scripts also sign in and buy: at least the bot's login and login_token.
    let expect = ["get_var(\"logins\") >= 2", "get_var(\"tok\") == \"test.google.teste\"", "get_var(\"prov\") == \"google\"", "get_var(\"ptest\") == true",
        "get_var(\"oks\") >= 1 && get_var(\"bad\", \"\") == \"\"", "get_var(\"rtoken\").starts_with(\"test-purchase-\")", "get_var(\"rjws\").starts_with(\"test.jws.\")",
        "get_var(\"rtest\") == true", "get_var(\"rprod\") == \"moedas_100\"",
        "!(\"id_token\" in player()) && !(\"test\" in player()) && player().provider == \"google\""];
    let plan = RunPlan { frames: 30, bot: Some(bot.into()), expect: expect.iter().map(|x| x.to_string()).collect(), ..Default::default() };
    let r = run(plan, "tokens");
    let failed: Vec<_> = r["expect"].as_array().unwrap().iter().filter(|e| e["pass"] != true).collect();
    assert!(failed.is_empty() && r["errors"] == serde_json::json!([]), "{failed:?} {:#} {:#}", r["errors"], r["vars"]);
    assert!(r["logs"].to_string().contains("iap.finish"), "{:#}", r["logs"]);
}

/// ask_push answers in on_push_permission, and a no keeps the way to the phone's settings.
#[test]
fn the_answer_of_the_notification_permission() {
    let bot = |granted: bool| format!(r#"
fn on_start() {{ bot_native("push.ask", #{{ok: true, granted: {granted}}}); ask_push(); }}
fn on_push_permission(yes) {{ set_var("yes", yes); if !yes {{ open_settings(); }} }}
fn on_native(id, name, r) {{ set_var("ok_" + name, r.ok); }}"#);
    for granted in [true, false] {
        let plan = RunPlan { frames: 30, bot: Some(bot(granted)), expect: vec![format!("get_var(\"yes\") == {granted}"), format!("get_var(\"ok_open_settings\", false) == {}", !granted)], ..Default::default() };
        let r = run(plan, if granted { "push-yes" } else { "push-no" });
        assert!(r["expect"].as_array().unwrap().iter().all(|e| e["pass"] == true), "{r:#}");
        assert_eq!(r["logs"].to_string().contains("phone: open the settings of this game"), !granted, "{r:#}");
    }
}
