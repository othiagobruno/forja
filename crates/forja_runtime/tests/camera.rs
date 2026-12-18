//! U9 cameras: virtual cameras with priority, timeline marks, zone, shake from a point and see-through
//! (`test_scenes/camera`, `proof.json`). The `many` scene (200 boxes with collider, see_through on) is also run.
//! In the terminal: `forja -p test_scenes/camera run "$(cat test_scenes/camera/proof.json)"`.
use forja_core::{RunPlan, ops};
use serde_json::Value;

fn root() -> std::path::PathBuf { std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/camera") }

fn run(plan: RunPlan, name: &str) -> Value {
    let out = std::env::temp_dir().join(format!("forja-prova-camera-{name}-{}", std::process::id()));
    forja_runtime::auto::run(&root(), plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    r
}

#[test]
fn virtual_cameras_switch_follow_the_zone_and_fade_what_hides_the_target() {
    for scene in ["main", "many"] {
        let bad: Vec<_> = forja_core::validate::validate(&root(), &ops::load_scene(&root(), scene).unwrap()).into_iter().filter(|i| i.level != "info").collect();
        assert!(bad.is_empty(), "{scene}: {bad:?}");
    }
    let mut plan: RunPlan = serde_json::from_str(&std::fs::read_to_string(root().join("proof.json")).unwrap()).unwrap();
    plan.screenshots.clear();
    let r = run(plan, "main");
    assert_eq!(r["ok"], true, "{:#}", r["expect"]);
    assert!(r["errors"].as_array().is_none_or(|e| e.is_empty()), "{:#}", r["errors"]);
}

/// 200 boxes with collider around the character, game camera with see_through and a virtual camera with a zone:
/// it runs with no error and the camera keeps the target in view (the hidden-target check runs 10 times per second).
#[test]
fn two_hundred_objects_with_see_through_run_clean() {
    let plan: RunPlan = serde_json::from_value(serde_json::json!({"scene": "many", "frames": 240, "seed": 1})).unwrap();
    let r = run(plan, "many");
    assert_eq!(r["ok"], true, "{:#}", r);
    assert!(r["errors"].as_array().is_none_or(|e| e.is_empty()), "{:#}", r["errors"]);
    println!("many: {}", r["timing"]);
}
