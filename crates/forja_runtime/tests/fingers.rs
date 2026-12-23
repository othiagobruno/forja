//! Two fingers at the same time: one holds the joystick (the engine's own, or one drawn by the game) and the other drags the
//! screen. The phone numbers the fingers in any order, so the second finger may have the smaller number.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

/// Runs a game with this script on the camera and these objects, on a 390 x 844 screen.
fn play(name: &str, script: &str, objects: Value, inputs: Value) -> Value {
    let root = std::env::temp_dir().join(format!("forja-fingers-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Fingers", "com.test.fingers").unwrap();
    ops::write(&root.join("scripts/fingers.rhai"), script).unwrap();
    let mut all = vec![json!({"id": "cam", "components": {"camera": {}, "script": {"path": "scripts/fingers.rhai"}}})];
    all.extend(objects.as_array().unwrap().iter().cloned());
    ops::write(&root.join("scenes/main.scene.json"), &json!({"objects": all}).to_string()).unwrap();
    let plan: RunPlan = serde_json::from_value(json!({"frames": 60, "screen": [390, 844], "inputs": inputs})).unwrap();
    let out = root.join("out");
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert!(r["errors"].as_array().is_some_and(|e| e.is_empty()), "{r:#}");
    r["vars"].clone()
}

/// touch() stays on the finger that came first. The plan numbers the fingers by their place in the list: the one that
/// drags comes later and has the smaller number, as an iPhone does half of the time.
#[test]
fn a_second_finger_does_not_take_the_place_of_the_first() {
    let v = play("first", "fn on_start() { set_var(\"far\", 0.0); }\n\
        fn on_update(dt) { let t = touch(); if t.down { set_var(\"far\", max(get_var(\"far\"), t.x)); } }", json!([]), json!([
        {"do": "touch", "frame": 20, "x": 0.8, "y": 0.5, "frames": 10, "to": [0.9, 0.5]},
        {"do": "touch", "frame": 5, "x": 0.2, "y": 0.8, "frames": 40}
    ]));
    assert!((v["far"].as_f64().unwrap() - 0.2).abs() < 0.001, "touch() jumped to the second finger: {v:#}");
}

/// A joystick inside a panel that moved and grew: the middle of the drawing is zero and its edge is 1.
#[test]
fn joystick_reads_the_finger_from_where_it_is_drawn() {
    // The panel is 200 wide at x 20 and y 100 from the top (46 below the 54 of the notch); twice as big around its middle (120, 200), the joystick of 100
    // at its middle has a radius of 100 points.
    let v = play("drawn", "fn on_start() { ui_to(\"box\", #{scale: 2.0}, 0.0); }\n\
        fn on_update(dt) { this.n = (this.n ?? 0) + 1; let a = axis(\"move\"); set_var(\"x\" + this.n, a.x); set_var(\"y\" + this.n, a.y); }", json!([
        {"id": "box", "components": {"panel": {"anchor": "top_left", "offset": [20.0, 46.0], "size": [200.0, 200.0]}}},
        {"id": "stick", "parent": "box", "components": {"joystick": {"action": "move", "anchor": "center", "offset": [0.0, 0.0], "size": 100.0}}}
    ]), json!([
        {"do": "touch", "frame": 10, "x": 120.0 / 390.0, "y": 200.0 / 844.0, "frames": 10},
        {"do": "touch", "frame": 30, "x": 170.0 / 390.0, "y": 200.0 / 844.0, "frames": 10}
    ]));
    let at = |k: &str| v[k].as_f64().unwrap_or(f64::NAN);
    assert!(at("x15").abs() < 0.01 && at("y15").abs() < 0.01, "the middle is not zero: {v:#}");
    assert!((at("x35") - 0.5).abs() < 0.02 && at("y35").abs() < 0.02, "half of the radius is not 0.5: {v:#}");
}

/// touches(): each finger keeps its number, its place and where it started, whatever the order in which the phone numbers
/// them, and also after the other one leaves. The script is the usual one: the left half walks, the right half looks around.
#[test]
fn one_finger_walks_and_another_looks_around() {
    let script = "fn on_start() { this.jobs = #{}; this.look = 0.0; this.walk = 0.0; this.most = 0; }\n\
        fn on_update(dt) {\n\
          let now = #{}; let all = touches(); this.most = max(this.most, all.len());\n\
          for t in all {\n\
            let k = \"\" + t.id; let old = this.jobs[k];\n\
            if t.start_x < 0.5 { this.walk = t.start_y - t.y; } else if old != () { this.look += t.x - old; }\n\
            now[k] = t.x;\n\
          }\n\
          this.jobs = now; set_var(\"walk\", this.walk); set_var(\"look\", this.look); set_var(\"most\", this.most); set_var(\"left\", all.len());\n\
        }";
    let walk = json!({"do": "touch", "frame": 5, "x": 0.2, "y": 0.8, "frames": 20, "to": [0.2, 0.7]});
    let look = json!({"do": "touch", "frame": 10, "x": 0.6, "y": 0.4, "frames": 40, "to": [0.9, 0.4]});
    for (name, inputs) in [("walk-look", json!([walk, look])), ("look-walk", json!([look, walk]))] {
        let v = play(name, script, json!([]), inputs);
        let at = |k: &str| v[k].as_f64().unwrap_or(f64::NAN);
        assert_eq!((v["most"].as_i64(), v["left"].as_i64()), (Some(2), Some(0)), "{name}: {v:#}");
        assert!((at("walk") - 0.095).abs() < 0.001, "{name}: the finger that walks {v:#}");
        assert!((at("look") - 0.2925).abs() < 0.001, "{name}: the finger that looks around {v:#}");
    }
}
