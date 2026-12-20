//! The changes Forja makes to Bevy's shaders (shader_fix.rs) still fit the files of the Bevy in use. Runs without a
//! graphics card. Fails when a new Bevy changes one of the files: update the text in `FIXES`.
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
