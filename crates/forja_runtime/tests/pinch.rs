//! pinch() and screen_size() in a script: two fingers moving apart zoom in, the mouse wheel off a list zooms like a
//! pinch (computer), and the screen size comes in points, aspect and pixels.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

#[test]
fn pinch_and_screen_size_reach_the_script() {
    let root = std::env::temp_dir().join(format!("forja-pinch-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Pinch", "com.test.pinch").unwrap();
    // The scale of every frame multiplies; the fingers' middle adds up.
    ops::write(&root.join("scripts/zoom.rhai"), "fn on_start() { set_var(\"zoom\", 1.0); set_var(\"mid\", 0.0); set_var(\"seen\", false); }\n\
        fn on_update(dt) {\n  let p = pinch();\n  set_var(\"zoom\", get_var(\"zoom\") * p.scale);\n  set_var(\"mid\", get_var(\"mid\") + p.dy);\n\
          if p.active { set_var(\"seen\", true); }\n  let s = screen_size();\n  set_var(\"w\", s.w); set_var(\"h\", s.h); set_var(\"aspect\", s.aspect); set_var(\"px\", s.pixels_h);\n}\n").unwrap();
    let scene = json!({"objects": [{"id": "cam", "components": {"camera": {}, "script": {"path": "scripts/zoom.rhai"}}}]});
    ops::write(&root.join("scenes/main.scene.json"), &scene.to_string()).unwrap();
    // Frames 5 to 15: two fingers go from 0.1 apart to 0.3 apart (x 0.45/0.55 -> 0.35/0.65) and both go down 0.1.
    // Frame 25: the wheel scrolls one line up = a 10% zoom in.
    let plan: RunPlan = serde_json::from_value(json!({"frames": 30, "screen": [390, 844], "inputs": [
        {"do": "touch", "frame": 5, "x": 0.45, "y": 0.5, "frames": 10, "to": [0.35, 0.6]},
        {"do": "touch", "frame": 5, "x": 0.55, "y": 0.5, "frames": 10, "to": [0.65, 0.6]},
        {"do": "scroll", "frame": 25, "x": 0.5, "y": 0.5, "dy": -40}
    ]})).unwrap();
    let out = root.join("out");
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert!(r["errors"].as_array().is_some_and(|e| e.is_empty()), "{r:#}");
    let v = |k: &str| r["vars"][k].as_f64().unwrap_or(f64::NAN);
    assert_eq!(r["vars"]["seen"], true, "{r:#}");
    // Last frame with both fingers down: 0.28 apart (the next one lifts them), 2.8 times; then the wheel adds 10%.
    assert!((v("zoom") - 3.08).abs() < 0.02, "zoom {} {r:#}", v("zoom"));
    assert!((v("mid") - 0.09).abs() < 0.01, "middle moved down 0.09: {} {r:#}", v("mid"));
    // 390 x 844 screen: 390 points wide (the short side), aspect 390 / 844, 844 pixels without a window scale.
    assert!((v("w") - 390.0).abs() < 0.5 && (v("h") - 844.0).abs() < 0.5 && (v("aspect") - 390.0 / 844.0).abs() < 0.001, "{r:#}");
    assert!((v("px") - 844.0).abs() < 0.5, "{r:#}");
}
