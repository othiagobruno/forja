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

/// Who is playing and where the banner goes reach the phone; `no_ads` takes the banner and the interstitial away with no script for it
/// (the rewarded ad stays), and what the phone couldn't do shows up in the Console once.
#[test]
fn audience_banner_place_and_no_ads() {
    let bot = r#"
fn on_start() {
    set_audience("teen"); set_audience("teen");
    bot_native("ad.load", #{ok: false, error: "no_consent: not yet"});
    show_ad("banner", "top_right");
}
fn on_ad(kind, result) { set_var("saw_" + kind, get_var("saw_" + kind, "") + result + " "); }
fn on_update(dt) {
    let n = get_var("n", 0) + 1;
    set_var("n", n);
    ad_ready("interstitial");
    if n == 5 { set_var("before", ad_ready("rewarded")); set_var("button", ad_privacy_needed()); show_ad("interstitial"); buy("no_ads"); }
    if n == 10 { show_ad("interstitial"); show_ad("rewarded"); show_ad("banner"); hide_banner(); }
}"#;
    let expect = ["get_var(\"before\") == false && get_var(\"button\") == false", "owns(\"no_ads\")", "!ad_ready(\"interstitial\")",
        "get_var(\"saw_interstitial\") == \"closed closed \"", "get_var(\"saw_rewarded\") == \"rewarded rewarded \""];
    let plan = RunPlan { frames: 30, bot: Some(bot.into()), expect: expect.iter().map(|x| x.to_string()).collect(), ..Default::default() };
    let r = run(plan, "no-ads");
    let failed: Vec<_> = r["expect"].as_array().unwrap().iter().filter(|e| e["pass"] != true).collect();
    assert!(failed.is_empty() && r["errors"] == serde_json::json!([]), "{failed:?} {:#} {:#}", r["errors"], r["vars"]);
    let logs: Vec<&str> = r["logs"].as_array().unwrap().iter().filter_map(|l| l.as_str()).collect();
    let many = |t: &str| logs.iter().filter(|l| l.contains(t)).count();
    assert_eq!((many("audience.set"), many("no_consent"), many("ad.hide")), (1, 1, 1), "{logs:#?}");
    // The privacy message comes right after the age. It is the second one: the scene's script had asked for an ad before the bot said
    // who is playing, and that message was for someone else. The same age again asks nothing.
    let phone: Vec<&str> = logs.iter().filter_map(|l| l.strip_prefix("phone: native ")?.split(' ').next()).collect();
    let age = phone.iter().position(|n| *n == "audience.set").unwrap();
    assert_eq!((phone[age + 1], many("consent.ask")), ("consent.ask", 2), "{logs:#?}");
    // The banner of the start, where the script asked; after the purchase, none.
    assert_eq!(logs.iter().filter(|l| l.contains("ad.show") && l.contains("banner")).collect::<Vec<_>>(), [&"phone: native ad.show {\"type\":\"banner\",\"place\":\"top_right\"}"], "{logs:#?}");
    assert_eq!(logs.iter().filter(|l| l.contains("ad.show") && l.contains("interstitial")).count(), 1, "{logs:#?}");
    // Wrong names say what exists.
    let plan = RunPlan { frames: 3, bot: Some("fn on_start() { show_ad(\"banner\", \"middle\"); }".into()), ..Default::default() };
    let r = run(plan, "place");
    assert!(r["errors"].to_string().contains("middle") && r["errors"].to_string().contains("bottom_left"), "{r:#}");
}

/// Payments of the same product that arrive together, in a game whose server checks them: each one has its own receipt, and all of them are
/// finished in the store, in the order they came.
#[test]
fn payments_that_arrive_together() {
    let bot = r#"
fn on_update(dt) {
    let n = get_var("n", 0) + 1;
    set_var("n", n);
    if n == 5 { bot_late_purchase("moedas_100"); bot_late_purchase("moedas_100"); }
    if n == 10 { for i in 0..get_var("got", 0) { finish_purchase("moedas_100"); } }
}
fn on_receipt(id, r) { if id == "moedas_100" { set_var("tokens", get_var("tokens", "") + r.token + " "); } }
fn on_purchase(id, r) { if id == "moedas_100" && r == "ok" { set_var("got", get_var("got", 0) + 1); } }"#;
    // The scene itself buys one at the start.
    let plan = RunPlan { frames: 30, bot: Some(bot.into()), expect: vec!["get_var(\"got\") == 3".into()], ..Default::default() };
    let r = run(plan, "together");
    assert!(r["expect"][0]["pass"] == true && r["errors"] == serde_json::json!([]), "{:#} {:#}", r["errors"], r["vars"]);
    let finished: Vec<&str> = r["logs"].as_array().unwrap().iter().filter_map(|l| l.as_str()).filter(|l| l.contains("iap.finish") && l.contains("moedas_100")).collect();
    let tokens: Vec<&str> = r["vars"]["tokens"].as_str().unwrap().split_whitespace().collect();
    assert_eq!((finished.len(), tokens.len(), tokens.iter().collect::<std::collections::BTreeSet<_>>().len()), (3, 3, 3), "{finished:#?} {tokens:?}");
    for (l, t) in finished.iter().zip(tokens) { assert!(l.contains(&format!("\"{t}\"")), "{l} {t}"); }
}

/// The server approves the last payment first: with its receipt, finish_purchase closes that one and not the oldest.
#[test]
fn finish_the_purchase_of_a_receipt() {
    let bot = r#"
fn on_update(dt) {
    let n = get_var("n", 0) + 1;
    set_var("n", n);
    if n == 5 { bot_late_purchase("moedas_100"); bot_late_purchase("moedas_100"); }
    if n == 10 { let all = get_var("all"); while all.len() > 0 { finish_purchase("moedas_100", all.pop()); } }
}
fn on_receipt(id, r) { if id == "moedas_100" { let all = get_var("all", []); all.push(r); set_var("all", all); set_var("tokens", r.token + " " + get_var("tokens", "")); } }"#;
    let r = run(RunPlan { frames: 30, bot: Some(bot.into()), ..Default::default() }, "receipt");
    assert_eq!(r["errors"], serde_json::json!([]), "{:#}", r["vars"]);
    let finished: Vec<&str> = r["logs"].as_array().unwrap().iter().filter_map(|l| l.as_str()).filter(|l| l.contains("iap.finish") && l.contains("moedas_100")).collect();
    let tokens: Vec<&str> = r["vars"]["tokens"].as_str().unwrap().split_whitespace().collect();
    assert_eq!((finished.len(), tokens.len()), (3, 3), "{finished:#?} {tokens:?}");
    for (l, t) in finished.iter().zip(tokens) { assert!(l.contains(&format!("\"{t}\"")), "{l} {t}"); }
}

/// An on_purchase that stops with an error didn't give the product: the store isn't told, so the purchase comes again another day. The
/// other one of the same product, in the same step, was given.
#[test]
fn an_error_in_on_purchase_keeps_the_purchase_open() {
    let bot = r#"
fn on_update(dt) {
    let n = get_var("n", 0) + 1;
    set_var("n", n);
    if n == 10 { bot_late_purchase("moedas_100"); bot_late_purchase("moedas_100"); }
}
fn on_purchase(id, r) {
    if get_var("n", 0) < 10 { return; }
    set_var("given", get_var("given", 0) + 1);
    if get_var("given") == 2 { save("coins", load("nothing").coins + 100); }
}"#;
    let r = run(RunPlan { frames: 30, bot: Some(bot.into()), ..Default::default() }, "broken");
    assert!(r["errors"].to_string().contains("'moedas_100': this purchase comes again"), "{:#}", r["errors"]);
    let finished = r["logs"].as_array().unwrap().iter().filter_map(|l| l.as_str()).filter(|l| l.contains("iap.finish") && l.contains("moedas_100")).count();
    assert_eq!((finished, &r["vars"]["given"]), (2, &2.into()), "the one that the scene buys at the start and the first of the two: {:#}", r["logs"]);
}

/// A payment that comes later: "pending" now, "ok" when the store tells, in the scene that is open then. With no script that checks
/// the receipt, the engine finishes the purchase in the store by itself, once.
#[test]
fn a_purchase_paid_later() {
    let bot = r#"
fn on_start() { bot_purchase("pending"); buy("moedas_100"); }
fn on_update(dt) {
    let n = get_var("n", 0) + 1;
    set_var("n", n);
    if n == 5 { bot_late_purchase("moedas_100"); }
    if n == 10 { restore_purchases(); }
}
fn on_purchase(id, r) { set_var("got", get_var("got", "") + id + "=" + r + " "); }
fn on_restore(ids) { set_var("restored", ids); }"#;
    let expect = ["get_var(\"got\").contains(\"moedas_100=pending \") && get_var(\"got\").contains(\"moedas_100=ok \")", "get_var(\"restored\") == [\"sem_anuncios\"]"];
    let plan = RunPlan { frames: 30, bot: Some(bot.into()), expect: expect.iter().map(|x| x.to_string()).collect(), ..Default::default() };
    let r = run(plan, "late");
    let failed: Vec<_> = r["expect"].as_array().unwrap().iter().filter(|e| e["pass"] != true).collect();
    assert!(failed.is_empty() && r["errors"] == serde_json::json!([]), "{failed:?} {:#} {:#}", r["errors"], r["vars"]);
    let logs: Vec<&str> = r["logs"].as_array().unwrap().iter().filter_map(|l| l.as_str()).collect();
    let finished = |id: &str| logs.iter().filter(|l| l.contains("iap.finish") && l.contains(id)).count();
    // The scene itself buys one of each at the start. What came back with the restore is finished too: it may never have been.
    assert_eq!((finished("moedas_100"), finished("sem_anuncios")), (2, 2), "{logs:#?}");
}
