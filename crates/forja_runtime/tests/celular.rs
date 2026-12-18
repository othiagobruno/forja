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
    assert_eq!(logs.iter().filter(|l| l.starts_with("celular: vibrar")).count(), 2, "{logs:?}");
    assert!(logs.iter().any(|l| l.starts_with("celular: salvar na galeria")), "{logs:?}");
    assert!(logs.iter().any(|l| l.starts_with("celular: compartilhar \"Meu Jogo\"")), "{logs:?}");
    assert!(out.join("galeria/foto.png").is_file(), "a foto nao foi para a galeria simulada");
    let _ = std::fs::remove_dir_all(&root);
}
