//! Peca 16 no `forja run`: inclinacao pelo bot, vibrar como linha no relatorio, galeria e compartilhar
//! simulados, e a ponte `native` com a resposta escolhida por `bot_native`. Cena neutra test_scenes/phone.
use forja_core::RunPlan;
use serde_json::Value;
use std::path::Path;

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() { copy(&p, &to.join(e.file_name())); } else { std::fs::copy(&p, to.join(e.file_name())).unwrap(); }
    }
}

#[test]
fn tilt_vibrate_gallery_share_and_native() {
    let root = std::env::temp_dir().join(format!("forja-celular-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    copy(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/phone"), &root);
    // Pacote extra de arquivos (peca 17): no computador ja esta pronto.
    std::fs::create_dir_all(root.join("images/fase2")).unwrap();
    let f = root.join("forja.json");
    let mut j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
    j["android"] = serde_json::json!({"asset_packs": [{"name": "fase2", "folders": ["images/fase2"]}]});
    std::fs::write(&f, j.to_string()).unwrap();
    let bot = r#"fn on_start() { bot_native("servico.teste", #{ok: true, valor: 7}); }
fn on_update(dt) { if time() < 1.5 { bot_axis("inclinar", 1, 0); } }"#;
    let plan = RunPlan { frames: 150, bot: Some(bot.into()), screen: [320, 480], expect: [
        // Inclinado para a direita pelo bot, a bola chega a borda e vibra uma vez.
        "position(\"bola\").x > 4.4", "get_var(\"bateu\", 0) > 0.5",
        "get_var(\"resposta_save_image\").ok == true", "get_var(\"resposta_share\").ok == true",
        "get_var(\"resposta_servico.teste\").valor == 7", "get_var(\"pedido_servico.teste\") == get_var(\"servico\")",
        "vibration() == false",
        "pack_state(\"fase2\").ready && pack_state(\"fase2\").progress == 1.0",
    ].map(String::from).to_vec(), ..Default::default() };
    let out = root.join("out");
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    assert_eq!(r["ok"], true, "{r:#}");
    let logs: Vec<&str> = r["logs"].as_array().unwrap().iter().filter_map(|l| l.as_str()).collect();
    // leve no comeco e forte na borda; o forte depois de set_vibration(false) nao vibra.
    assert_eq!(logs.iter().filter(|l| l.starts_with("phone: vibrate")).count(), 2, "{logs:?}");
    assert!(logs.iter().any(|l| l.starts_with("phone: save to gallery")), "{logs:?}");
    assert!(logs.iter().any(|l| l.starts_with("phone: share \"Meu Jogo\"")), "{logs:?}");
    assert!(out.join("gallery/foto.png").is_file(), "a foto nao foi para a galeria simulada");
    let _ = std::fs::remove_dir_all(&root);
}

/// Runs the phone scene as it is, with a bot.
fn play(bot: &str, frames: u32, expect: &[&str], tag: &str) -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/phone");
    let out = std::env::temp_dir().join(format!("forja-phone-{tag}-{}", std::process::id()));
    let plan = RunPlan { frames, bot: Some(bot.into()), screen: [320, 480], expect: expect.iter().map(|e| e.to_string()).collect(), ..Default::default() };
    forja_runtime::auto::run(&root, plan, &out);
    let r = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    r
}

/// open_url and copy_text: a line in the Console and the answer in on_native. An address that is not web or e-mail, and a
/// second link right after the first, are errors and open nothing.
#[test]
fn links_and_copied_text() {
    let bot = r#"
fn on_update(dt) {
    let n = get_var("n", 0); set_var("n", n + 1);
    if n == 3 { set_var("asked", open_url("https://example.com/privacy")); copy_text("ROOM-42 ção"); copy_text(1234); }
}
fn on_native(id, name, r) { set_var("ok_" + name, r.ok); if name == "open_url" { set_var("same", id == get_var("asked")); } }"#;
    let r = play(bot, 40, &["get_var(\"ok_open_url\") == true", "get_var(\"ok_copy_text\") == true", "get_var(\"same\") == true"], "link");
    assert_eq!(r["ok"], true, "{r:#}");
    let logs: Vec<&str> = r["logs"].as_array().unwrap().iter().filter_map(|l| l.as_str()).collect();
    for want in ["phone: open link https://example.com/privacy", "phone: copy \"ROOM-42 ção\"", "phone: copy \"1234\""] { assert!(logs.contains(&want), "{want}: {logs:?}"); }

    let bot = r#"
fn on_update(dt) {
    let n = get_var("n", 0); set_var("n", n + 1);
    if n == 3 { open_url("file:///etc/hosts"); }
    if n == 5 || n == 6 { open_url("mailto:help@example.com"); }
}"#;
    let r = play(bot, 20, &[], "badlink");
    let (errors, logs) = (r["errors"].to_string(), r["logs"].to_string());
    assert!(errors.contains("'file:///etc/hosts' can't be opened") && errors.contains("less than 1 second ago"), "{errors}");
    assert_eq!(logs.matches("open link").count(), 1, "{logs}");
}

/// on_app: every script hears that the app left the screen and that it came back, once each. bot_app does it in a run.
#[test]
fn leaving_the_screen_and_coming_back() {
    let bot = r#"
fn on_update(dt) {
    let n = get_var("n", 0); set_var("n", n + 1);
    if n == 3 { bot_app("background"); } else if n == 20 { bot_app("foreground"); } else if n == 30 { bot_app("closed"); }
}
fn on_app(state) { set_var("seen", get_var("seen", "") + state + " "); }"#;
    let r = play(bot, 40, &["get_var(\"seen\") == \"background foreground \""], "front");
    assert_eq!(r["expect"][0]["pass"], true, "{r:#}");
    assert!(r["errors"].to_string().contains("app state 'closed' doesn't exist"), "{r:#}");
}

/// device_info: a run acts like the phone of the plan, and like this computer without one.
#[test]
fn the_script_knows_the_device() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/phone");
    for (name, device, expect) in [
        ("weak", serde_json::json!({"memory_mb": 3700, "gpu": "Mali-G52", "model": "Box 4"}), "device_info().phone && device_info().platform == \"android\" && device_info().model == \"Box 4\" && device_info().api == \"vulkan\" && device_info().memory_mb == 3700 && device_info().cores == 8 && device_info().gpu == \"Mali-G52\" && device_info().quality == \"low\""),
        ("good", serde_json::json!({"memory_mb": 7500, "cores": 8, "gpu": "Adreno (TM) 740"}), "device_info().quality == \"medium\""),
        ("iphone", serde_json::json!({"platform": "ios", "memory_mb": 2900, "cores": 6, "gpu": "Apple A11 GPU"}), "device_info().platform == \"ios\" && device_info().quality == \"low\""),
        ("computer", Value::Null, "!device_info().phone && device_info().quality == \"high\" && device_info().cores > 0"),
    ] {
        let plan: RunPlan = serde_json::from_value(serde_json::json!({"frames": 5, "device": device, "expect": [expect]})).unwrap();
        let out = std::env::temp_dir().join(format!("forja-device-{name}-{}", std::process::id()));
        forja_runtime::auto::run(&root, plan, &out);
        let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        assert_eq!(r["expect"][0]["pass"], true, "{name}: {r:#}");
        let _ = std::fs::remove_dir_all(&out);
    }
}
