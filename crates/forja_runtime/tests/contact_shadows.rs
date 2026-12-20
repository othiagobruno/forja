//! Thin shadows where things touch (`visual.contact_shadows`): the floor next to a thing gets dark up to the distance asked
//! for, and nothing else changes: no surface shades itself, on any kind of camera.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all contact_shadows::
use bevy::{image::Image, prelude::*};
use forja_core::{RunPlan, ops};
use forja_runtime::auto;
use serde_json::{Value, json};
use std::path::PathBuf;

const SCREEN: [u32; 2] = [640, 360];
const EYE: Vec3 = Vec3::new(0.0, 2.0, 6.0);
const TILT: f32 = -18.0;
const FOV: f32 = 40.0;
/// Height of the orthographic picture, in meters.
const TALL: f32 = 4.0;

/// A thin wall and a ball on a floor, 6 meters from the camera. The shadow of the sun ends after 2 meters (`shadow_distance`),
/// so every shade of the photo is a contact shadow. The sun comes from the left, 45 degrees high.
fn photo(name: &str, quality: &str, visual: &Value, ortho: bool) -> Image {
    let root = std::env::temp_dir().join(format!("forja-contact-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Touch", "com.test.touch").unwrap();
    let scene = json!({
        "settings": {"sky": "color", "sky_color": "#406080", "ambient_color": "#ffffff", "ambient_brightness": 100, "shadow_distance": 2.0},
        "objects": [
            {"id": "camera", "position": EYE.to_array(), "rotation": [TILT, 0, 0], "components": {"camera": if ortho { json!({"orthographic": TALL}) } else { json!({"fov": FOV}) }, "visual": visual}},
            {"id": "sun", "position": [-10, 10, 0], "components": {"light": {"kind": "directional", "intensity": 9000, "shadows": true, "target": [0, 0, 0]}}},
            {"id": "floor", "components": {"mesh": {"shape": "plane", "size": [60, 1, 60], "color": "#909090"}}},
            {"id": "wall", "position": [-0.5, 0.5, 0], "components": {"mesh": {"shape": "box", "size": [0.05, 1, 0.05], "color": "#909090"}}},
            {"id": "ball", "position": [1.2, 0.4, 0], "components": {"mesh": {"shape": "sphere", "size": [0.8, 0.8, 0.8], "color": "#909090"}}},
        ],
    });
    ops::write(&root.join("scenes/main.scene.json"), &scene.to_string()).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let plan: RunPlan = serde_json::from_value(json!({"frames": 14, "screen": SCREEN, "quality": quality, "screenshots": [12]})).unwrap();
    auto::run(&root, plan, &out);
    let bytes = std::fs::read(out.join("frame_00012.png")).unwrap_or_else(|e| panic!("{name}: no photo ({e})"));
    if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("contact_{name}.png")), &bytes); }
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(report["errors"], json!([]), "{name}");
    Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true, bevy::image::ImageSampler::Default, bevy::asset::RenderAssetUsages::all()).unwrap()
}

/// Where a point of the scene is in the photo.
fn pixel(p: Vec3, ortho: bool) -> Vec2 {
    let v = Quat::from_rotation_x(TILT.to_radians()).inverse() * (p - EYE);
    let size = UVec2::from(SCREEN).as_vec2();
    let up = if ortho { v.xy() / (TALL / 2.0) } else { v.xy() / -v.z / (FOV.to_radians() / 2.0).tan() };
    size / 2.0 + Vec2::new(up.x, -up.y) * size.y / 2.0
}

/// Mean light (0 to 1, linear) of the 7 x 3 pixels around a point of the photo: the floor behind the thin wall is a strip.
fn light(i: &Image, at: Vec2) -> f32 {
    let at = at.as_uvec2();
    (0..21).map(|k| i.get_color_at(at.x + k % 7 - 3, at.y + k / 7 - 1).unwrap().to_linear().green).sum::<f32>() / 21.0
}

#[test]
fn it_shades_the_floor_up_to_its_length_and_nothing_else() {
    let length = 0.6;
    for (name, more, ortho) in [("msaa", json!({}), false), ("fxaa", json!({"antialias": "fxaa"}), false), ("half", json!({"antialias": "fxaa", "render_scale": 0.5}), false), ("ortho", json!({}), true),
        ("taa", json!({"antialias": "taa"}), false)] {
        let (mut on, mut off) = (json!({"contact_shadows": length}), json!({}));
        for (k, v) in more.as_object().unwrap() { on[k] = v.clone(); off[k] = v.clone(); }
        let (with, without) = (photo(&format!("{name}_on"), "high", &on, ortho), photo(&format!("{name}_off"), "high", &off, ortho));
        let part = |p: Vec3| light(&with, pixel(p, ortho)) / light(&without, pixel(p, ortho));
        // The sun is 45 degrees high: the shade on the floor is 0.7 times as long as the walk to the light. It
        // starts where the wall touches the floor.
        // With half of the pixels, the strip is one pixel wide and mixes with the floor beside it.
        let dark = if name == "half" { 0.45 } else { 0.35 };
        for away in [0.1, 0.2] {
            let kept = part(Vec3::new(-0.475 + away, 0.0, -0.02));
            assert!(kept < dark, "{name}: {away} m from the wall the floor kept {kept} of its light");
        }
        let kept = part(Vec3::new(-0.475 + length * 0.85, 0.0, 0.0));
        assert!((0.98..1.02).contains(&kept), "{name}: after the end of the shade the floor kept {kept} of its light");
        for (what, p) in [("the side of the sun", Vec3::new(-0.8, 0.0, 0.0)), ("the open floor", Vec3::new(0.3, 0.0, 1.5)), ("the far floor", Vec3::new(-2.0, 0.0, if ortho { -4.0 } else { -12.0 })),
            ("the ball, where the sun hits", Vec3::new(1.2 - 0.2, 0.4 + 0.2, 0.28)), ("the top of the ball", Vec3::new(1.2, 0.78, 0.05))] {
            let kept = part(p);
            assert!((0.98..1.02).contains(&kept), "{name}: {what} changed: {kept} of its light");
        }
        // No pixel gets lighter, and the floor far from the things has no grain: the same picture, pixel by pixel. (Not with
        // TAA, which mixes the grain of the last frames. FXAA looks at the pixels around: next to a new shade it may blend the
        // edge of the wall less, and it rounds the corner between the two, more so with half of the pixels.)
        if name == "taa" { continue; }
        let slack = match name { "half" => 0.15, "fxaa" => 0.1, _ => 0.012 };
        let [w, h] = SCREEN;
        let mut most = (0.0f32, uvec2(0, 0));
        for y in 0..h { for x in 0..w {
            let (a, b) = (with.get_color_at(x, y).unwrap().to_srgba(), without.get_color_at(x, y).unwrap().to_srgba());
            let up = a.green - b.green;
            assert!(up < slack, "{name}: the pixel {x} {y} got lighter: {a:?} {b:?}");
            if (x as f32) < pixel(Vec3::new(-0.6, 0.5, 0.0), ortho).x && -up > most.0 { most = (-up, uvec2(x, y)); }
        } }
        assert!(most.0 < 0.012, "{name}: the floor on the side of the sun got darker at {}: {}", most.1, most.0);
    }
}

#[test]
fn only_the_high_quality_has_it() {
    let on = json!({"contact_shadows": 0.6});
    for quality in ["low", "medium"] {
        let (with, without) = (photo(&format!("{quality}_on"), quality, &on, false), photo(&format!("{quality}_off"), quality, &json!({}), false));
        let at = pixel(Vec3::new(-0.375, 0.0, 0.0), false);
        assert_eq!(light(&with, at), light(&without, at), "{quality}");
    }
}
