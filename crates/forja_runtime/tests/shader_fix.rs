//! The changes Forja makes to Bevy's shaders (shader_fix.rs) still fit the files of the Bevy in use. Runs without a
//! graphics card. Fails when a new Bevy changes one of the files: update the text in `FIXES`.
use bevy::{prelude::*, shader::{Shader, Source}};
use forja_core::RunPlan;
use std::sync::{Arc, Mutex};

#[test]
fn every_change_fits_the_bevy_in_use() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/basic");
    let out = std::env::temp_dir().join(format!("forja_shader_fix_{}", std::process::id()));
    let seen = Arc::new(Mutex::new(None));
    let s = seen.clone();
    forja_runtime::auto::run_with(&root, RunPlan { frames: 30, ..Default::default() }, &out, move |app| {
        app.insert_resource(forja_runtime::auto::Hook(Box::new(move |w| *s.lock().unwrap() = Some(forja_runtime::shader_fix::missing(w)))));
    });
    let _ = std::fs::remove_dir_all(&out);
    assert_eq!(seen.lock().unwrap().take(), Some(vec![]), "Bevy changed these files");
}

/// What uses a shader that the graphics card refuses is not in the picture. The report said that everything was fine.
#[test]
fn the_report_says_when_the_card_refuses_a_shader() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/basic");
    let out = std::env::temp_dir().join(format!("forja_shader_refused_{}", std::process::id()));
    let plan = RunPlan { frames: 30, screenshots: vec![30], screen: [160, 90], ..Default::default() };
    forja_runtime::auto::run_with(&root, plan, &out, |app| {
        app.add_systems(Update, |server: Res<AssetServer>, mut all: ResMut<Assets<Shader>>, mut done: Local<bool>| {
            let Some(h) = server.get_handle::<Shader>("embedded://bevy_pbr/render/pbr.wesl").filter(|_| !*done) else { return };
            let Some(mut s) = all.get_mut(&h) else { return };
            let Source::Wesl(code) = &s.source else { panic!("Bevy's file is not WESL") };
            // An entry point: what none of them uses is left out before the card sees it.
            s.source = Source::Wesl(format!("{code}\n@fragment\nfn forja_wrong() -> @location(0) f32 {{ return 1u; }}\n").into());
            *done = true;
        });
    });
    let report: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    let errors = report["errors"].as_array().unwrap();
    assert!(errors.iter().any(|e| e.to_string().contains("the video card refused the shader of 'pbr_")), "{errors:#?}");
    assert_eq!(report["ok"], false);
}
