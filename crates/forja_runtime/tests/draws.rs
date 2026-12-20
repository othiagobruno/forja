//! Who orders the draws (draws.rs): on the Mac the processor, and the graphics card only in a scene that leaves out what is hidden.
//! The picture is the same both ways, also when the way changes with the game open.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all draws::
use bevy::{prelude::*, render::{Render, RenderApp, batching::gpu_preprocessing::GpuPreprocessingSupport}};
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};
use std::{path::PathBuf, sync::{Arc, Mutex}};

/// Different shapes, materials, a hole in a material, something see-through, a sun and two lamps with shadow, and boxes behind a wall.
fn scene(occlusion: bool) -> Value {
    let mut objects = vec![
        json!({"id": "camera", "position": [0, 5, 14], "rotation": [-14, 0, 0], "components": {"camera": {"fov": 60}}}),
        json!({"id": "sun", "rotation": [-50, 30, 0], "components": {"light": {"kind": "directional", "intensity": 6000, "shadows": true}}}),
        json!({"id": "lamp", "position": [-4, 4, 3], "components": {"light": {"kind": "point", "intensity": 400000, "range": 20, "color": "#ffb060", "shadows": true}}}),
        json!({"id": "spot", "position": [5, 6, 4], "rotation": [-70, 0, 0], "components": {"light": {"kind": "spot", "intensity": 600000, "range": 20, "color": "#60b0ff", "shadows": true}}}),
        json!({"id": "floor", "components": {"mesh": {"shape": "plane", "size": [40, 1, 40], "color": "#90959c"}}}),
        json!({"id": "wall", "position": [0, 2, -4], "components": {"mesh": {"shape": "box", "size": [10, 4, 0.5], "color": "#b08060"}}}),
        json!({"id": "glass", "position": [2, 1.5, 4], "components": {"mesh": {"shape": "box", "size": [2, 3, 0.2], "color": "#40c0ff60"}}}),
    ];
    for i in 0..24 {
        let (shape, s, z) = (["box", "sphere", "cylinder"][i % 3], 0.6 + i as f32 * 0.03, [1.5, -7.0, 4.5][i / 8]);
        objects.push(json!({"id": format!("o{i}"), "position": [(i % 8) as f32 * 1.8 - 6.3, s / 2.0, z],
            "components": {"mesh": {"shape": shape, "size": [s, s, s], "color": format!("#{:02x}{:02x}60", 40 + i * 8, 230 - i * 7)}}}));
    }
    json!({"settings": {"sky": "color", "sky_color": "#406080", "occlusion": occlusion}, "objects": objects})
}

#[test]
fn the_way_follows_the_scene_and_the_picture_is_the_same() {
    let root = std::env::temp_dir().join(format!("forja-draws-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Draws", "com.test.draws").unwrap();
    for (name, occlusion) in [("main", false), ("hidden", true)] { ops::write(&root.join(format!("scenes/{name}.scene.json")), &scene(occlusion).to_string()).unwrap(); }
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    // "until" keeps the camera on in every frame, so the change happens with the old scene still on the screen.
    let plan: RunPlan = serde_json::from_value(json!({
        "frames": 70, "screen": [640, 360], "quality": "high", "screenshots": [20, 45, 69], "until": "false",
        "bot": "fn on_update(dt) { let n = (get_var(\"n\") ?? 0) + 1; set_var(\"n\", n); if n == 25 { load_scene(\"hidden\"); } if n == 50 { load_scene(\"main\"); } }",
    })).unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let write = seen.clone();
    forja_runtime::auto::run_with(&root, plan, &out, |app| {
        app.sub_app_mut(RenderApp).add_systems(Render, move |s: Res<GpuPreprocessingSupport>| write.lock().unwrap().push(s.is_culling_supported()));
    });
    let photos: Vec<Vec<u8>> = [20, 45, 69].iter().map(|f| {
        let bytes = std::fs::read(out.join(format!("frame_{f:05}.png"))).unwrap_or_else(|e| panic!("frame {f}: no photo ({e})"));
        if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("draws_{f}.png")), &bytes); }
        Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true, bevy::image::ImageSampler::Default, bevy::asset::RenderAssetUsages::all()).unwrap().data.unwrap()
    }).collect();
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(report["errors"], json!([]));
    let mut ways = seen.lock().unwrap().clone();
    ways.dedup();
    if cfg!(target_os = "macos") { assert_eq!(ways, [false, true, false], "the card only orders the draws of the scene that leaves out what is hidden"); }
    // Something was drawn, in the three moments, and it is the same thing.
    assert!(photos[0].chunks(4).map(|p| [p[0] / 16, p[1] / 16, p[2] / 16]).collect::<std::collections::HashSet<_>>().len() > 60, "the photo is almost empty");
    for (k, what) in [(1, "the card's way"), (2, "back to the processor's")] {
        let changed = photos[0].chunks(4).zip(photos[k].chunks(4)).filter(|(a, b)| a != b).count();
        assert_eq!(changed, 0, "{what}: pixels that changed");
    }
}
