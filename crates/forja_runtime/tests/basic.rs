//! Regressao: a cena de teste basica, jogada do inicio ao fim por um bot.
//! Roda sem janela e sem placa de video (sem fotos), igual a `forja run`.
//!
//! Usa uma copia fixa em `tests/data/basic`, nao `test_scenes/basic`: quem abre a cena no
//! `make dev` pode mexer nela a vontade sem quebrar este teste. Se ela mudar de proposito,
//! atualize a copia junto.
//! Se quebrar, rode o mesmo roteiro pela CLI e leia o relatorio:
//!   forja -p crates/forja_runtime/tests/data/basic run "$(cat crates/forja_runtime/tests/basic_plan.json)"
use forja_core::RunPlan;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let (src, dst) = (e.path(), to.join(e.file_name()));
        if src.is_dir() { copy_dir(&src, &dst) } else { std::fs::copy(&src, &dst).unwrap(); }
    }
}

#[test]
fn cena_basica_e_vencida_pelo_bot() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let plan: RunPlan = serde_json::from_str(include_str!("basic_plan.json")).expect("basic_plan.json invalido");
    let frames = plan.frames;
    let tmp = std::env::temp_dir().join(format!("forja-basico-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    // Copia para o temporario: o jogo pode gravar save e historico na pasta do projeto.
    let project = tmp.join("basico");
    copy_dir(&manifest.join("tests/data/basic"), &project);
    let out = tmp.join("out");
    std::fs::create_dir_all(&out).unwrap();

    let ok = forja_runtime::auto::run(&project, plan, &out);
    let text = std::fs::read_to_string(out.join("report.json")).expect("o jogo fechou sem report.json");
    let _ = std::fs::remove_dir_all(&tmp);
    let rep: Value = serde_json::from_str(&text).unwrap();
    let show = || serde_json::to_string_pretty(&serde_json::json!({
        "ok": rep["ok"], "frames": rep["frames"], "errors": rep["errors"], "expect": rep["expect"], "vars": rep["vars"],
        "ultimas_posicoes_player": rep["track"]["player"].as_array().map(|a| a.iter().rev().take(5).cloned().collect::<Vec<_>>()),
    })).unwrap();

    assert!(rep["errors"].as_array().is_some_and(|e| e.is_empty()), "erros de script ou do motor:\n{}", show());
    assert!(rep["expect"].as_array().is_some_and(|c| !c.is_empty() && c.iter().all(|c| c["pass"] == true)), "verificacoes falharam:\n{}", show());
    assert_eq!(rep["vars"]["lives"], 3, "o bot perdeu vida no caminho:\n{}", show());
    // O bot venceu antes do limite: o `until` encerrou a execucao.
    assert!(rep["frames"].as_u64().is_some_and(|f| f < frames as u64), "o bot nao terminou a fase em {frames} quadros:\n{}", show());
    assert!(ok, "auto::run devolveu falha:\n{}", show());
}

/// A run is as fast as it can, and with `real_time` it follows the clock.
#[test]
fn real_time_follows_the_clock() {
    let tmp = std::env::temp_dir().join(format!("forja-clock-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    forja_core::ops::create_project(&tmp, "Clock", "com.test.clock").unwrap();
    let play = |real_time: bool| -> f64 {
        let out = tmp.join("out");
        assert!(forja_runtime::auto::run(&tmp, RunPlan { frames: 90, real_time, ..Default::default() }, &out));
        let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        assert_eq!(r["frames"], 90);
        r["simulate_ms"].as_f64().unwrap_or_else(|| panic!("no time in the report: {r:#}"))
    };
    let (fast, clock) = (play(false), play(true));
    assert!(clock > 1400.0 && fast < clock, "90 frames: {fast} ms, by the clock {clock} ms");
    let _ = std::fs::remove_dir_all(&tmp);
}

/// After a long stall the game goes on at the speed of the clock. Running faster to make up for it, it would get ahead of its
/// server and of the other player.
#[test]
fn real_time_does_not_hurry_after_a_stall() {
    use bevy::prelude::*;
    let tmp = std::env::temp_dir().join(format!("forja-stall-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    forja_core::ops::create_project(&tmp, "Stall", "com.test.stall").unwrap();
    let out = tmp.join("out");
    let plan = RunPlan { frames: 90, real_time: true, ..Default::default() };
    assert!(forja_runtime::auto::run_with(&tmp, plan, &out, |app| {
        app.add_systems(Update, |time: Res<Time<Virtual>>, mut done: Local<bool>| {
            if !*done && time.elapsed_secs() > 0.5 { *done = true; std::thread::sleep(std::time::Duration::from_secs(1)); }
        });
    }));
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let ms = r["simulate_ms"].as_f64().unwrap_or_else(|| panic!("no time in the report: {r:#}"));
    assert!(ms > 2300.0, "90 frames of the clock and a stall of 1 second took {ms} ms: the game ran faster after the stall");
    let _ = std::fs::remove_dir_all(&tmp);
}

/// A run that can end in any frame (`until`) draws them all for its last picture. With no list of pictures there is none,
/// and the camera rests, unless it smooths over time: a picture that a script takes would come before it is done.
#[test]
fn an_early_end_draws_only_for_its_pictures() {
    use bevy::prelude::*;
    use std::sync::{Arc, atomic::{AtomicU32, Ordering}};
    let tmp = std::env::temp_dir().join(format!("forja-early-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    forja_core::ops::create_project(&tmp, "Early", "com.test.early").unwrap();
    let drawn = |antialias: &str, screenshots: Vec<u32>| -> u32 {
        let mut scene = forja_core::ops::load_scene(&tmp, "main").unwrap();
        forja_core::ops::upsert(&mut scene, &[json!({"id": "camera", "components": {"visual": {"antialias": antialias}}})]).unwrap();
        forja_core::ops::save_scene(&tmp, "main", &scene).unwrap();
        let count = Arc::new(AtomicU32::new(0));
        let c = count.clone();
        let plan = RunPlan { frames: 60, until: Some("false".into()), quality: Some(forja_core::Quality::High), screenshots, ..Default::default() };
        assert!(forja_runtime::auto::run_with(&tmp, plan, &tmp.join("out"), move |app| {
            app.add_systems(Last, move |time: Res<Time<Virtual>>, cameras: Query<&Camera>| {
                if time.elapsed_secs() > 0.1 && cameras.iter().any(|c| c.is_active) { c.fetch_add(1, Ordering::Relaxed); }
            });
        }));
        count.load(Ordering::Relaxed)
    };
    let (none, all, smooth) = (drawn("msaa", vec![]), drawn("msaa", vec![10]), drawn("taa", vec![]));
    assert!(none == 0 && all > 45 && smooth > 45, "frames drawn of 60: {none} without pictures, {all} with one, {smooth} without but smoothing over time");
    let _ = std::fs::remove_dir_all(&tmp);
}

/// A plan without pictures plays without the video card. When the game itself takes a picture, the run starts over with
/// the card: the picture is there and the game played the plan once, from the start.
#[test]
fn the_video_card_waits_for_a_picture() {
    use forja_core::ops;
    let tmp = std::env::temp_dir().join(format!("forja-card-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    ops::create_project(&tmp, "Card", "com.test.card").unwrap();
    let mut scene = ops::load_scene(&tmp, "main").unwrap();
    ops::upsert(&mut scene, &[json!({"id": "ball", "components": {"mesh": {"shape": "sphere"}, "script": {"path": "scripts/ball.rhai"}}})]).unwrap();
    ops::save_scene(&tmp, "main", &scene).unwrap();
    let play = |when: &str| -> Value {
        let script = format!("fn on_start() {{ set_var(\"steps\", 0); }}\nfn on_update(dt) {{\n  set_var(\"steps\", get_var(\"steps\") + 1);\n  if {when} {{ screenshot(\"ball\"); }}\n}}\n");
        ops::write(&tmp.join("scripts/ball.rhai"), &script).unwrap();
        let out = tmp.join("out");
        assert!(forja_runtime::auto::run(&tmp, RunPlan { frames: 40, ..Default::default() }, &out));
        serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap()
    };
    let without = play("false");
    assert_eq!((&without["video_card"], &without["screenshots"]), (&json!(false), &json!([])));
    let with = play("get_var(\"steps\") == 20");
    assert_eq!(with["video_card"], true);
    let picture = with["screenshots"][0].as_str().expect("the picture is in the report");
    assert!(picture.ends_with("ball.png") && Path::new(picture).is_file(), "{picture}");
    assert_eq!((&with["frames"], &with["vars"]["steps"]), (&without["frames"], &without["vars"]["steps"]));
    let _ = std::fs::remove_dir_all(&tmp);
}
