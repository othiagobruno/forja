//! Som do jogo no `forja run`: o mesmo misturador da caixa de som, no relogio do video.
use forja_core::RunPlan;
use serde_json::Value;

/// A cena de prova: tres lacos misturados por um controle, musica que troca e segue na outra cena, som que se afasta, luz
/// na batida. No terminal: `forja -p test_scenes/sound run "$(cat test_scenes/sound/proof.json)"`.
#[test]
fn loops_mix_music_fades_and_follows_to_the_next_scene() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/sound");
    let plan: RunPlan = serde_json::from_str(&std::fs::read_to_string(root.join("proof.json")).unwrap()).unwrap();
    let out = std::env::temp_dir().join(format!("forja-prova-som-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&out);
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let wav = std::fs::metadata(out.join("audio.wav")).map(|m| m.len()).unwrap_or(0);
    let _ = std::fs::remove_dir_all(&out);
    assert_eq!(r["ok"], true, "{r:#}");
    let a = &r["audio"];
    assert!(a["music"] == "sounds/upbeat.ogg" && a["voices_max"] == 6 && a["playing"] == 1 && a["peak"].as_f64().unwrap() < 1.0, "{a}");
    // 12 s em estereo de 16 bits.
    assert!((wav as f64 - 12.0 * 48_000.0 * 4.0).abs() < 8000.0, "{wav}");
}

/// The sound of the place: an engine that passes by the camera at 30 m/s goes higher while it comes and lower while it
/// goes (Doppler), and the camera is inside a zone that echoes.
#[test]
fn a_passing_sound_bends_and_the_place_echoes() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/sound");
    let bot = "fn on_update(dt) { let d = sound_info(\"passing\").doppler; let z = world_position(\"passing\").z; \
        if z < -10.0 && (get_var(\"coming\") ?? 0.0) < d { set_var(\"coming\", d); } \
        if z > 10.0 && (get_var(\"going\") ?? 9.0) > d { set_var(\"going\", d); } }";
    let plan = RunPlan { scene: Some("place".into()), frames: 240, audio: true, bot: Some(bot.into()), ..Default::default() };
    let out = std::env::temp_dir().join(format!("forja-som-lugar-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&out);
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    assert_eq!(r["ok"], true, "{r:#}");
    let (coming, going) = (r["vars"]["coming"].as_f64().unwrap_or(0.0), r["vars"]["going"].as_f64().unwrap_or(9.0));
    eprintln!("Doppler: {coming} coming, {going} going; {}", r["audio"]);
    // 343 / (343 - 30) = 1.096 head on; a little less from the side.
    assert!((1.06..1.11).contains(&coming), "{coming}");
    assert!((0.9..0.94).contains(&going), "{going}");
    assert_eq!(r["audio"]["echo"], 0.5, "{}", r["audio"]);
}
