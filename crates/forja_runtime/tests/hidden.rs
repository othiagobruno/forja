//! `settings.occlusion`: the camera does not draw what is behind a wall, and nobody can tell: the picture is the same, also while
//! the camera walks and things come out from behind the houses, and their shadows stay on the ground.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all hidden::
use bevy::{asset::RenderAssetUsages, image::{CompressedImageFormats, Image, ImageSampler, ImageType}};
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};
use std::path::PathBuf;

const FRAMES: [u32; 4] = [20, 45, 70, 95];

/// A street with houses on one side and 160 small things behind them. The camera walks along it.
fn street(occlusion: bool) -> Value {
    let mut all = vec![
        json!({"id": "camera", "position": [-12, 1.7, 8], "rotation": [-4, -20, 0], "components": {"camera": {}, "script": {"path": "scripts/walk.rhai"}}}),
        json!({"id": "sun", "rotation": [-40, 160, 0], "components": {"light": {"kind": "directional", "intensity": 8000, "shadows": true}}}),
        json!({"id": "ground", "components": {"mesh": {"shape": "plane", "size": [120, 0.1, 120], "color": "#7a8a60"}}}),
    ];
    for i in 0..5 {
        let tall = 4 + i % 3;
        all.push(json!({"id": format!("house{i}"), "position": [-18 + 9 * i, tall as f32 / 2.0, -3], "components": {"mesh": {"shape": "box", "size": [7.5, tall, 6], "color": "#c08060"}}}));
    }
    for i in 0..160 {
        let (x, z) = (-24.0 + (i % 20) as f32 * 2.4, -9.0 - (i / 20) as f32 * 2.0);
        let (shape, color) = if i % 2 == 0 { ("sphere", "#4060d0") } else { ("box", "#d0c040") };
        all.push(json!({"id": format!("thing{i}"), "position": [x, 0.6, z], "rotation": [0, i * 17, 0], "components": {"mesh": {"shape": shape, "size": [1, 1.2, 1], "color": color}}}));
    }
    let mut settings = json!({"sky": "color", "sky_color": "#90b0d0"});
    if !occlusion { settings["occlusion"] = json!(false); }
    json!({"settings": settings, "objects": all})
}

/// The photos of the walk, and what the report says that the camera drew.
fn walk(name: &str, occlusion: bool, quality: &str) -> (Vec<Vec<u8>>, Value) {
    let root = std::env::temp_dir().join(format!("forja-hidden-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Hidden", "com.test.hidden").unwrap();
    ops::write(&root.join("scripts/walk.rhai"), "fn on_update(dt) { this.t = (this.t ?? 0.0) + dt; set_position(this.id, -12.0 + 9.0 * this.t, 1.7, 8.0); }").unwrap();
    ops::write(&root.join("scenes/main.scene.json"), &street(occlusion).to_string()).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    // Every frame is drawn, as in a game.
    let plan: RunPlan = serde_json::from_value(json!({"frames": FRAMES[3] + 1, "screen": [480, 270], "quality": quality, "screenshots": FRAMES, "until": "false"})).unwrap();
    forja_runtime::auto::run(&root, plan, &out);
    let shots = FRAMES.iter().map(|f| {
        let bytes = std::fs::read(out.join(format!("frame_{f:05}.png"))).unwrap_or_else(|e| panic!("{name}: no photo of {f} ({e})"));
        if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("hidden_{name}_{f}.png")), &bytes); }
        Image::from_buffer(&bytes, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::all()).unwrap().data.unwrap()
    }).collect();
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(report["errors"], json!([]), "{name}");
    (shots, report["timing"]["drawn"].clone())
}

#[test]
fn the_picture_is_the_same_without_what_is_behind_a_wall() {
    for quality in ["high", "low"] {
        let ((with, few), (without, all)) = (walk(&format!("{quality}_on"), true, quality), walk(&format!("{quality}_off"), false, quality));
        for (k, (a, b)) in with.iter().zip(&without).enumerate() {
            let far = a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
            assert!(a.len() == b.len() && far <= 1, "{quality}, frame {}: the picture changed, up to {far}", FRAMES[k]);
        }
        let n = |v: &Value, k: &str| v[k].as_f64().unwrap_or_else(|| panic!("{quality}: no '{k}' in {v}"));
        eprintln!("{quality}: {few} without {all}");
        assert!(n(&few, "hidden") > 40.0 && n(&all, "hidden") == 0.0, "{quality}: {few}, {all}");
        // The answer of a frame comes in the next one: the last frame is not counted, and the camera walks.
        assert!((n(&few, "camera") + n(&few, "hidden") - n(&all, "camera")).abs() < n(&all, "camera") * 0.01 + 0.2, "{quality}: {few}, {all}");
        assert_eq!(n(&few, "shadows"), n(&all, "shadows"), "{quality}: what is hidden still has a shadow");
    }
}
