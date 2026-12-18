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
