//! Prefabs in the game: an instance in the scene opens with its parts and its changes, and create and take copy a
//! prefab file by name; an old template in the scene (active false) still works.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

#[test]
fn instances_and_copies_of_a_prefab() {
    let root = std::env::temp_dir().join(format!("forja-prefab-run-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Prefab", "com.test.prefab").unwrap();
    ops::write(&root.join("prefabs/coin.prefab.json"), &json!({"objects": [
        {"id": "coin", "components": {"mesh": {"shape": "cylinder", "size": [1, 0.2, 1], "color": "#ffcc00"}}},
        {"id": "shine", "parent": "coin", "position": [0, 1, 0], "components": {"mesh": {"shape": "sphere", "size": [0.2, 0.2, 0.2]}}},
    ]}).to_string()).unwrap();
    let scene = json!({"objects": [
        {"id": "camera", "position": [0, 4, 9], "rotation": [-18, 0, 0], "components": {"camera": {}}},
        {"id": "c1", "prefab": "coin", "position": [3, 0, 0], "components": {"mesh": {"color": "#ff0000"}}, "overrides": {"shine": {"position": [0, 2, 0]}}},
        {"id": "bullet", "active": false, "components": {"mesh": {"shape": "sphere"}}},
    ]});
    ops::write(&root.join("scenes/main.scene.json"), &scene.to_string()).unwrap();
    let bot = r#"fn on_start() {
        set_var("a", create("coin", 1, 2, 3));
        set_var("b", take("coin", -1, 0, 0));
        set_var("old", create("bullet", 0, 5, 0));
    }"#;
    let expect = [
        "exists(\"c1/shine\") && (position(\"c1/shine\").y - 2.0).abs() < 0.01",
        "(position(\"c1\").x - 3.0).abs() < 0.01",
        "exists(get_var(\"a\") + \"/shine\") && (position(get_var(\"a\")).y - 2.0).abs() < 0.01",
        "exists(get_var(\"b\") + \"/shine\")",
        "exists(get_var(\"old\"))",
    ];
    let plan = RunPlan { frames: 10, bot: Some(bot.into()), expect: expect.iter().map(|s| s.to_string()).collect(), ..Default::default() };
    let out = root.join("out");
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{r:#}");
}

/// Test scene `test_scenes/prefabs`: instances with changes, a removed part, a prefab inside a prefab, create and take
/// from the file and an old hidden template. Also runs in the terminal:
/// `forja -p test_scenes/prefabs run "$(cat test_scenes/prefabs/proof.json)"`.
#[test]
fn test_scene_proof() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/prefabs");
    let mut plan: RunPlan = serde_json::from_str(&std::fs::read_to_string(root.join("proof.json")).unwrap()).unwrap();
    plan.screenshots.clear();
    let out = std::env::temp_dir().join(format!("forja-prefab-proof-{}", std::process::id()));
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    assert_eq!(r["ok"], true, "{r:#}");
}
