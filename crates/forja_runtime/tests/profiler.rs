//! U3 profiler in `forja run` (test_scenes/profiler): a script slow on purpose comes first among the files, a script
//! with a heavy frame every 2 s gives spikes marked with scripts as their biggest part, and profile.json holds the
//! frames. Also in the terminal: `forja -p test_scenes/profiler run "$(cat test_scenes/profiler/proof.json)"`.
use forja_core::RunPlan;
use serde_json::Value;

#[test]
fn slow_script_comes_first_and_spikes_are_marked() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/profiler");
    let plan: RunPlan = serde_json::from_str(&std::fs::read_to_string(root.join("proof.json")).unwrap()).unwrap();
    let out = std::env::temp_dir().join(format!("forja-prova-profiler-{}", std::process::id()));
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let file: Value = serde_json::from_str(&std::fs::read_to_string(out.join("profile.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    assert_eq!(r["ok"], true, "{:#} {:#}", r["expect"], r["errors"]);
    let p = &r["profile"];
    assert_eq!(p["script_files"][0]["file"], "scripts/slow.rhai", "{p:#}");
    assert_eq!(p["script_functions"][0]["function"], "on_update", "{p:#}");
    // The machine may be busy (other builds): extra spikes can come from anything, but the 2 heavy frames are scripts.
    let by_scripts = p["spike_frames"].as_array().unwrap().iter().filter(|s| s["biggest"] == "scripts").count();
    assert!(by_scripts >= 2, "{p:#}");
    assert!(file["frames"].as_array().unwrap().len() >= 250, "the whole run is in profile.json");
    assert_eq!(file["parts"].as_array().unwrap().len(), 7);
    assert!(p["memory"]["total_mb"].as_f64().unwrap() > 1.0);
    // No screen in the scene: screens cost nothing (what ran beside them belongs to "other"), and a scene without
    // sound shows 0 MB, not -0 MB.
    let screens = p["parts"].as_array().unwrap().iter().find(|x| x["part"] == "screens").unwrap();
    assert_eq!(screens["ms"].as_f64(), Some(0.0), "{p:#}");
    assert!(p["memory"]["sounds_mb"].as_f64().unwrap().is_sign_positive(), "{p:#}");
}

/// The data of the terrain and of the small copies only lives on the video card, and their triangles counted as 0.
#[test]
fn what_only_lives_on_the_video_card_counts_its_triangles() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/terrain");
    let plan: RunPlan = serde_json::from_value(serde_json::json!({"scene": "scatter", "frames": 40, "screenshots": [40], "screen": [640, 360], "quality": "medium", "profile": true})).unwrap();
    let out = std::env::temp_dir().join(format!("forja-profiler-card-{}", std::process::id()));
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    let d = &r["profile"]["drawing"];
    // 16 thousand tufts of 30 triangles, from which the camera sees a part; the trees, which are models, have 4 thousand.
    assert!(d["triangles"].as_u64().unwrap() > 50_000, "{d:#} {:#}", r["errors"]);
}
