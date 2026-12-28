//! Who orders the draws (draws.rs): on the Mac the processor, elsewhere the graphics card. The picture is the same both ways.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all draws::
use bevy::{prelude::*, render::{Render, RenderApp, batching::gpu_preprocessing::GpuPreprocessingSupport}};
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};
use std::{path::PathBuf, sync::{Arc, Mutex}};

/// Different shapes, materials, a hole in a material, something see-through, a sun and two lamps with shadow, and boxes behind a wall.
fn scene() -> Value {
    let mut objects = vec![
        json!({"id": "camera", "position": [0, 5, 14], "rotation": [-14, 0, 0], "components": {"camera": {"fov": 60}}}),
        json!({"id": "sun", "rotation": [-50, 30, 0], "components": {"light": {"kind": "directional", "intensity": 6000, "shadows": true}}}),
        json!({"id": "lamp", "position": [-4, 4, 3], "components": {"light": {"kind": "point", "intensity": 400000, "range": 20, "color": "#ffb060", "shadows": true}}}),
        json!({"id": "spot", "position": [5, 6, 4], "rotation": [-70, 0, 0], "components": {"light": {"kind": "spot", "intensity": 600000, "range": 20, "color": "#60b0ff", "shadows": true}}}),
        json!({"id": "floor", "components": {"mesh": {"shape": "plane", "size": [40, 1, 40], "color": "#90959c"}}}),
        json!({"id": "wall", "position": [0, 2, -4], "components": {"mesh": {"shape": "box", "size": [10, 4, 0.5], "color": "#b08060"}}}),
        json!({"id": "glass", "position": [2, 1.5, 4], "components": {"mesh": {"shape": "box", "size": [2, 3, 0.2], "color": "#40c0ff60"}}}),
        json!({"id": "one", "active": false, "components": {"mesh": {"shape": "cylinder", "size": [0.7, 1.4, 0.7], "color": "#e0d040"}}}),
    ];
    for i in 0..24 {
        let (shape, s, z) = (["box", "sphere", "cylinder"][i % 3], 0.6 + i as f32 * 0.03, [1.5, -7.0, 4.5][i / 8]);
        objects.push(json!({"id": format!("o{i}"), "position": [(i % 8) as f32 * 1.8 - 6.3, s / 2.0, z],
            "components": {"mesh": {"shape": shape, "size": [s, s, s], "color": format!("#{:02x}{:02x}60", 40 + i * 8, 230 - i * 7)}}}));
    }
    json!({"settings": {"sky": "color", "sky_color": "#406080"}, "objects": objects})
}

/// Everything that can change in an object while the game runs, some of it in the last frame before the photo.
const CHANGES: &str = r##"fn on_update(dt) {
    this.n = (this.n ?? 0) + 1;
    if this.n == 1 { move_to("o1", -4.0, 1.0, 5.0, 0.3); rotate_to("sun", -40.0, 60.0, 0.0, 0.2); }
    if this.n == 4 { set_visible("o2", false); set_visible("o5", false); set_color("o3", "#ff2020"); destroy("o4"); }
    if this.n == 9 { set_visible("o5", true); set_color("o6", "#2020ff"); scale_to("o7", 2.0, 2.0, 2.0, 0.1); create("one", 3.0, 2.0, 6.0); }
    if this.n == 12 { create("one", -3.0, 2.5, 6.0); destroy("glass"); }
    if this.n == 17 { move_to("o8", 3.0, 3.0, 0.0, 0.02); }
    if this.n >= 18 { set_color("o10", if this.n % 2 == 0 { "#20ff20" } else { "#ff20ff" }); }
}"##;

/// A photo of the scene, and which way the game took in each frame: is it the card's?
fn photo(name: &str, asked: Option<bool>) -> (Vec<u8>, Vec<bool>) { photo_with(name, asked, None, "") }
fn photo_with(name: &str, asked: Option<bool>, simple: Option<forja_core::SimpleCard>, bot: &str) -> (Vec<u8>, Vec<bool>) {
    let root = std::env::temp_dir().join(format!("forja-draws-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Draws", "com.test.draws").unwrap();
    ops::write(&root.join("scenes/main.scene.json"), &scene().to_string()).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let plan: RunPlan = serde_json::from_value(json!({"frames": 21, "screen": [640, 360], "quality": "high", "screenshots": [20]})).unwrap();
    let plan = RunPlan { card: simple, bot: (!bot.is_empty()).then(|| bot.into()), ..plan };
    let seen = Arc::new(Mutex::new(Vec::new()));
    let write = seen.clone();
    forja_runtime::auto::run_with(&root, plan, &out, |app| {
        app.sub_app_mut(RenderApp).insert_resource(forja_runtime::draws::Asked(asked))
            .add_systems(Render, move |s: Res<GpuPreprocessingSupport>| write.lock().unwrap().push(s.is_culling_supported()));
    });
    let bytes = std::fs::read(out.join("frame_00020.png")).unwrap_or_else(|e| panic!("{name}: no photo ({e})"));
    if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("draws_{name}.png")), &bytes); }
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(report["errors"], json!([]), "{name}");
    let photo = Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true, bevy::image::ImageSampler::Default, bevy::asset::RenderAssetUsages::all()).unwrap().data.unwrap();
    let mut ways = seen.lock().unwrap().clone();
    ways.dedup();
    (photo, ways)
}

#[test]
fn both_ways_draw_the_same_picture() {
    let ((plain, usual), (processor, p), (card, c)) = (photo("usual", None), photo("processor", Some(false)), photo("card", Some(true)));
    if cfg!(target_os = "macos") { assert_eq!((usual, p, c), (vec![false], vec![false], vec![true]), "on the Mac the processor orders the draws, unless somebody asks for the card"); }
    // Something was drawn, and it is the same thing.
    assert!(plain.chunks(4).map(|p| [p[0] / 16, p[1] / 16, p[2] / 16]).collect::<std::collections::HashSet<_>>().len() > 60, "the photo is almost empty");
    for (other, what) in [(processor, "the processor's way"), (card, "the card's way")] {
        let changed = plain.chunks(4).zip(other.chunks(4)).filter(|(a, b)| a != b).count();
        assert_eq!(changed, 0, "{what}: pixels that changed");
    }
}

/// Most Android phones: the processor prepares every object, and only again what changed. Nothing old may stay in the picture.
#[test]
fn an_old_phone_shows_what_changes() {
    use forja_core::SimpleCard::{OldPhone, Phone};
    for (name, bot) in [("still", ""), ("changes", CHANGES)] {
        let [a, b] = [Phone, OldPhone].map(|c| photo_with(&format!("{name}_{c:?}"), None, Some(c), bot).0);
        let changed = a.chunks(4).zip(b.chunks(4)).filter(|(a, b)| a != b).count();
        assert_eq!(changed, 0, "{name}: pixels that changed");
    }
}
