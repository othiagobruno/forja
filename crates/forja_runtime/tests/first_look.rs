//! The shaders of what is out of the view are made while the scene opens (first_look.rs), not when the camera turns to it.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

#[test]
fn turning_the_camera_makes_no_shader() {
    let root = std::env::temp_dir().join(format!("forja-first-look-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "First look", "com.test.firstlook").unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    s.objects.clear();
    ops::upsert(&mut s, &[
        json!({"id": "camera", "position": [0, 1, 0], "components": {"camera": {}}}),
        json!({"id": "sun", "position": [4, 8, 4], "components": {"light": {"kind": "directional", "intensity": 10000, "shadows": true}}}),
        json!({"id": "front", "position": [0, 1, -6], "components": {"mesh": {"shape": "box", "color": "#808080"}}}),
        json!({"id": "glass", "position": [-2, 1, 6], "components": {"mesh": {"shape": "sphere", "color": "#80c0ff80"}}}),
    ]).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let bot = r#"fn on_update(dt) { let n = get_var("n", 0) + 1; set_var("n", n); if n == 40 { set_rotation("camera", 0.0, 180.0, 0.0); } }"#;
    forja_runtime::auto::run_with(&root, RunPlan { frames: 70, profile: true, bot: Some(bot.into()), ..Default::default() }, &out, |_| {});
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{r:#}");
    let made = &r["timing"]["pipelines_compiled"];
    let late: Vec<&Value> = made["frames"].as_array().unwrap().iter().filter(|f| f[0].as_u64().unwrap() > 30).collect();
    assert!(late.is_empty(), "made after the camera turned: {late:?} {:#}", made["names"]);
}
