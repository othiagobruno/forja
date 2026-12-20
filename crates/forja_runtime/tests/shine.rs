//! The ready-made shaders that shine (water, wet floor, paint with sparkles) reflect the sky that the scene has, and the sun
//! only where it shines.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all shine::
use bevy::{asset::RenderAssetUsages, image::{CompressedImageFormats, Image, ImageSampler, ImageType}, prelude::*};
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};
use std::path::PathBuf;

const READY: [(&str, &str); 3] = [
    ("water", include_str!("../../forja_core/library/shaders/water.wgsl")),
    ("reflection", include_str!("../../forja_core/library/shaders/reflection.wgsl")),
    ("sparkle_paint", include_str!("../../forja_core/library/shaders/sparkle_paint.wgsl")),
];

/// One strip of floor for each file, seen almost from the side, and the color (0 to 255) in the middle of each one. The sun is low
/// and right ahead, so its glint falls there. The wall hides it.
fn strips(name: &str, sky: &str, sun: bool, wall: bool) -> [Vec3; 3] {
    let root = std::env::temp_dir().join(format!("forja-shine-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Shine", "com.test.shine").unwrap();
    let mut objects = vec![json!({"id": "camera", "position": [0, 1.2, 3], "rotation": [-8, 0, 0], "components": {"camera": {"fov": 50}}})];
    if sun { objects.push(json!({"id": "sun", "rotation": [-9, 180, 0], "components": {"light": {"kind": "directional", "intensity": 8000, "shadows": true}}})); }
    if wall { objects.push(json!({"id": "wall", "position": [0, 3, -13], "components": {"mesh": {"shape": "box", "size": [40, 6, 0.5], "color": "#808080"}}})); }
    for (i, (file, text)) in READY.iter().enumerate() {
        ops::write(&root.join(format!("shaders/{file}.wgsl")), text).unwrap();
        objects.push(json!({"id": file, "position": [i as f32 * 0.8 - 0.8, 0, -5], "components": {"mesh": {"shape": "plane", "size": [0.8, 1, 14]}, "shader": {"path": format!("shaders/{file}.wgsl")}}}));
    }
    ops::write(&root.join("scenes/main.scene.json"), &json!({"settings": {"sky": "gradient", "sky_color": sky, "horizon_color": sky}, "objects": objects}).to_string()).unwrap();
    let out = root.join("out");
    let plan: RunPlan = serde_json::from_value(json!({"frames": 14, "screen": [480, 270], "quality": "medium", "screenshots": [12]})).unwrap();
    forja_runtime::auto::run(&root, plan, &out);
    let bytes = std::fs::read(out.join("frame_00012.png")).unwrap_or_else(|e| panic!("{name}: no photo ({e})"));
    if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("shine_{name}.png")), &bytes); }
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(report["errors"], json!([]), "{name}");
    let i = Image::from_buffer(&bytes, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::all()).unwrap();
    [208, 235, 262].map(|x| (0..100).map(|k| i.get_color_at(x + k % 10, 134 + k / 10).unwrap().to_srgba().to_vec3()).sum::<Vec3>() * 2.55)
}

#[test]
fn they_reflect_the_sky_and_the_sun_only_where_it_shines() {
    let (orange, blue) = (strips("orange", "#ff9040", false, false), strips("blue", "#3070ff", false, false));
    let (sunny, shade) = (strips("sunny", "#3070ff", true, false), strips("shade", "#3070ff", true, true));
    for (i, (file, _)) in READY.iter().enumerate() {
        eprintln!("{file}: orange sky {}, blue sky {}, in the sun {}, in the shade {}", orange[i], blue[i], sunny[i], shade[i]);
        assert!(orange[i].x - orange[i].z > 60.0, "{file} does not reflect the orange sky: {}", orange[i]);
        assert!(blue[i].z - blue[i].x > 60.0, "{file} does not reflect the blue sky: {}", blue[i]);
        let glint = (sunny[i] - blue[i]).max_element();
        assert!(glint > 25.0, "{file} does not shine in the sun: {} and {}", sunny[i], blue[i]);
        assert!((shade[i] - blue[i]).abs().max_element() < glint * 0.15, "{file} shines in the shade: {} instead of {}", shade[i], blue[i]);
    }
}
