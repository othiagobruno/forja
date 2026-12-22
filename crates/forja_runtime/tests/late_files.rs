//! Models that arrive while the game plays: `forja run` waits for them, and a scene that opens in the middle finds them.
use bevy::prelude::*;
use forja_core::{RunPlan, ops};
use forja_runtime::auto;
use serde_json::{Value, json};
use std::{path::{Path, PathBuf}, sync::{Arc, Mutex}};

/// A script asks for models and the scene changes while they are still being read: the next scene has the same ones. Bevy stops to
/// read a file that nobody waits for, and kept saying that it was on its way: the scene never opened. It takes several models with
/// pictures, for some of them to be in the middle at that moment.
#[test]
fn a_scene_opens_with_the_models_that_the_last_one_was_still_reading() {
    const MODELS: usize = 8;
    let root = project("half-read", MODELS, true);
    // In the same frame, and 1 and 3 frames later: whatever the speed of this computer, some change comes in the middle.
    for gap in [0, 1, 3] {
        let bot = format!(r#"fn on_update(dt) {{ let n = get_var("n", 0) + 1; set_var("n", n);
            if n == 5 {{ for i in 0..{MODELS} {{ set_model("thing" + i, "models/m" + i + ".glb"); }} }}
            if n == {} {{ load_scene("b"); }} }}"#, 5 + gap);
        let out = root.join("out");
        std::fs::create_dir_all(&out).unwrap();
        // At the speed of the clock a run does not wait for the files, as the game of a player.
        let plan = RunPlan { scene: Some("a".into()), frames: 20, bot: Some(bot), real_time: true, timeout_s: Some(20), ..default() };
        auto::run(&root, plan, &out);
        let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        assert!(r["ok"] == true && r["scene"] == "b", "the scene changes {gap} frames after the models were asked for: {} {}", r["scene"], r["errors"]);
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// A script changes the model of an object, and the next frames already have it: a run waits for the file. Before, it played
/// hundreds of frames while the file came, and a picture or a check of those frames found no model.
#[test]
fn a_run_waits_for_the_model_that_a_script_asks_for() {
    let root = project("asked-model", 1, false);
    let seen = Arc::new(Mutex::new(0));
    let s = seen.clone();
    let bot = r#"fn on_update(dt) { let n = get_var("n", 0) + 1; set_var("n", n); if n == 5 { set_model("thing0", "models/m0.glb"); } }"#;
    let ok = auto::run_with(&root, RunPlan { scene: Some("a".into()), frames: 7, bot: Some(bot.into()), ..default() }, &root.join("out"), move |app| {
        app.insert_resource(auto::Hook(Box::new(move |w| *s.lock().unwrap() = w.query::<&Name>().iter(w).filter(|n| n.starts_with("piece_")).count())));
    });
    assert!(ok, "{}", std::fs::read_to_string(root.join("out/report.json")).unwrap_or_default());
    assert_eq!(*seen.lock().unwrap(), NODES, "2 frames after a script asked for a model, its parts are in the scene");
    let _ = std::fs::remove_dir_all(&root);
}

/// A .glb with no scene inside shows nothing. The game says it, and opens the scene again: before, the second time it waited forever
/// for that file.
#[test]
fn a_model_with_no_scene_inside_gives_an_error_and_the_scene_opens_again() {
    let root = project("no-scene", 1, false);
    glb(&root.join("models/m0.glb"), &json!({"asset": {"version": "2.0"}, "nodes": [{"name": "piece_0"}]}));
    let bot = r#"fn on_update(dt) { let n = get_var("n", 0) + 1; set_var("n", n); if n == 10 { load_scene("b"); } }"#;
    let out = root.join("out");
    auto::run(&root, RunPlan { scene: Some("b".into()), frames: 20, bot: Some(bot.into()), timeout_s: Some(20), ..default() }, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    assert_eq!((&r["frames"], &r["errors"]), (&json!(20), &json!(["model 'models/m0.glb' has no scene inside, so it doesn't show: export it again with its objects in a scene"])));
    let _ = std::fs::remove_dir_all(&root);
}

/// A project with a scene `a` of empty objects (`thing0`, `thing1`...) and a scene `b` where each one has its model.
fn project(name: &str, models: usize, pictures: bool) -> PathBuf {
    let root = std::env::temp_dir().join(format!("forja-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Late files", "com.test.late").unwrap();
    std::fs::create_dir_all(root.join("models")).unwrap();
    for i in 0..models { heavy_model(&root.join(format!("models/m{i}.glb")), pictures); }
    for (name, with) in [("a", false), ("b", true)] {
        let mut s = ops::load_scene(&root, "main").unwrap();
        s.objects.clear();
        let mut all = vec![json!({"id": "camera", "position": [0, 2, 6], "components": {"camera": {}}})];
        all.extend((0..models).map(|i| json!({"id": format!("thing{i}"), "components": if with { json!({"model": {"path": format!("models/m{i}.glb")}}) } else { json!({}) }})));
        ops::upsert(&mut s, &all).unwrap();
        ops::save_scene(&root, name, &s).unwrap();
    }
    root
}

const NODES: usize = 12000;
/// A .glb without points that takes some milliseconds to read: thousands of nodes, and maybe 3 pictures of 1 pixel.
fn heavy_model(path: &Path, pictures: bool) {
    const DOT: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR42mP4//8/AAX+Av4zEpUUAAAAAElFTkSuQmCC";
    let mut doc = json!({"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": (0..NODES).collect::<Vec<_>>()}],
        "nodes": (0..NODES).map(|i| json!({"name": format!("piece_{i}"), "translation": [i, 0, 0]})).collect::<Vec<_>>()});
    if pictures {
        doc["images"] = json!([{"uri": DOT}, {"uri": DOT}, {"uri": DOT}]);
        doc["textures"] = json!([{"source": 0}, {"source": 1}, {"source": 2}]);
        doc["materials"] = (0..3).map(|i| json!({"pbrMetallicRoughness": {"baseColorTexture": {"index": i}}})).collect();
    }
    glb(path, &doc);
}
/// A .glb with only its text.
fn glb(path: &Path, doc: &Value) {
    let mut text = doc.to_string();
    while !text.len().is_multiple_of(4) { text.push(' '); }
    let num = |n: usize| (n as u32).to_le_bytes();
    std::fs::write(path, [&b"glTF"[..], &num(2), &num(20 + text.len()), &num(text.len()), b"JSON", text.as_bytes()].concat()).unwrap();
}
