//! Fog together with the finish of the image (glow, vignette, color shift): each pass goes over the image the one before it
//! left. Out of order, the game drew over the picture of the frame before, until nothing of the scene was left.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all fog::
use bevy::{image::Image, prelude::*};
use forja_core::{RunPlan, ops};
use forja_runtime::auto;
use serde_json::{Value, json};
use std::path::PathBuf;

const SCREEN: [u32; 2] = [320, 180];
const FRAMES: [u32; 2] = [8, 24];

/// A still scene in the fog, with a red box in the middle: two photos of the same run.
fn photos(name: &str, quality: &str, visual: Value) -> [Image; 2] {
    let root = std::env::temp_dir().join(format!("forja-fog-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Fog", "com.test.fog").unwrap();
    let scene = json!({
        "settings": {"sky": "gradient", "sky_color": "#5080c0", "horizon_color": "#c0c8d0", "fog_density": 0.03, "fog_color": "#b0c0d0"},
        "objects": [
            {"id": "camera", "position": [0, 1, 6], "components": {"camera": {}, "visual": visual}},
            {"id": "sun", "rotation": [-50, 30, 0], "components": {"light": {"kind": "directional", "intensity": 2500}}},
            {"id": "floor", "components": {"mesh": {"shape": "plane", "size": [40, 1, 40], "color": "#909090"}}},
            {"id": "box", "position": [0, 1, 0], "components": {"mesh": {"shape": "box", "size": [2, 2, 2], "color": "#e02010"}}},
        ],
    });
    ops::write(&root.join("scenes/main.scene.json"), &scene.to_string()).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let plan: RunPlan = serde_json::from_value(json!({"frames": FRAMES[1] + 2, "screen": SCREEN, "quality": quality, "screenshots": FRAMES})).unwrap();
    auto::run(&root, plan, &out);
    let photos = FRAMES.map(|n| {
        let bytes = std::fs::read(out.join(format!("frame_{n:05}.png"))).unwrap_or_else(|e| panic!("{name}: no photo of frame {n} ({e})"));
        if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("fog_{name}_{n}.png")), &bytes); }
        Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true, bevy::image::ImageSampler::Default, bevy::asset::RenderAssetUsages::all()).unwrap()
    });
    let _ = std::fs::remove_dir_all(&root);
    photos
}

fn color(i: &Image, x: u32, y: u32) -> Vec3 { i.get_color_at(x, y).unwrap().to_srgba().to_vec3() * 255.0 }

#[test]
fn the_finish_goes_over_the_fog() {
    for quality in ["medium", "high"] {
        let [plain, _] = photos(&format!("{quality}_plain"), quality, json!({}));
        for (name, visual) in [("vignette", json!({"vignette": 0.3})), ("all", json!({"bloom_intensity": 0.2, "vignette": 0.3, "chromatic_aberration": 0.2}))] {
            let [first, last] = photos(&format!("{quality}_{name}"), quality, visual);
            // The box is there, with the color it has without the finish.
            let (want, got) = (color(&plain, 160, 90), color(&first, 160, 90));
            assert!(want.x > want.z + 60.0, "{quality}: the box is red in the fog: {want}");
            assert!((want - got).abs().max_element() < 40.0, "{quality}, {name}: the box was {want} and came out {got}");
            // Nothing moves: every frame is drawn from the scene, never from the frame before.
            let moved = (0..SCREEN[0] * SCREEN[1]).map(|i| (i % SCREEN[0], i / SCREEN[0])).map(|(x, y)| (color(&first, x, y) - color(&last, x, y)).abs().max_element()).fold(0.0, f32::max);
            assert!(moved <= 3.0, "{quality}, {name}: frames {FRAMES:?} of a still scene differ by {moved}");
        }
    }
}
