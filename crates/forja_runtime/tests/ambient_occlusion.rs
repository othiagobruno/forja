//! Shade in corners and where things touch (`visual.ambient_occlusion`): it darkens the floor next to a box and nothing
//! else, with and without MSAA, on a smaller image and on an orthographic camera.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all ambient_occlusion::
use bevy::{image::Image, prelude::*};
use forja_core::{RunPlan, ops};
use forja_runtime::auto;
use serde_json::{Value, json};
use std::path::PathBuf;

const SCREEN: [u32; 2] = [640, 360];
const EYE: Vec3 = Vec3::new(0.0, 3.0, 8.0);
const TILT: f32 = -18.0;
const FOV: f32 = 60.0;
/// Height of the orthographic picture, in meters.
const TALL: f32 = 9.0;

/// A box on a floor under an even light (no sun): without the shade, the whole floor has one color.
fn photo(name: &str, quality: &str, visual: &Value, ortho: bool, settings: Value) -> Image {
    let root = std::env::temp_dir().join(format!("forja-ao-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Corners", "com.test.corners").unwrap();
    let mut scene = json!({
        "settings": {"sky": "color", "sky_color": "#406080", "ambient_color": "#ffffff", "ambient_brightness": 900},
        "objects": [
            {"id": "camera", "position": EYE.to_array(), "rotation": [TILT, 0, 0], "components": {"camera": if ortho { json!({"orthographic": TALL}) } else { json!({"fov": FOV}) }, "visual": visual}},
            {"id": "floor", "components": {"mesh": {"shape": "plane", "size": [60, 1, 60], "color": "#b0b0b0"}}},
            {"id": "box", "position": [0, 1, 0], "components": {"mesh": {"shape": "box", "size": [2, 2, 2], "color": "#b0b0b0"}}},
        ],
    });
    for (k, v) in settings.as_object().unwrap() { scene["settings"][k] = v.clone(); }
    ops::write(&root.join("scenes/main.scene.json"), &scene.to_string()).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let plan: RunPlan = serde_json::from_value(json!({"frames": 14, "screen": SCREEN, "quality": quality, "screenshots": [12]})).unwrap();
    auto::run(&root, plan, &out);
    let bytes = std::fs::read(out.join("frame_00012.png")).unwrap_or_else(|e| panic!("{name}: no photo ({e})"));
    if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("ao_{name}.png")), &bytes); }
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(report["errors"], json!([]), "{name}");
    Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true, bevy::image::ImageSampler::Default, bevy::asset::RenderAssetUsages::all()).unwrap()
}

/// Where a point of the scene is in the photo.
fn pixel(p: Vec3, ortho: bool) -> UVec2 {
    let v = Quat::from_rotation_x(TILT.to_radians()).inverse() * (p - EYE);
    let size = UVec2::from(SCREEN).as_vec2();
    let up = if ortho { v.xy() / (TALL / 2.0) } else { v.xy() / -v.z / (FOV.to_radians() / 2.0).tan() };
    (size / 2.0 + Vec2::new(up.x, -up.y) * size.y / 2.0).as_uvec2()
}

/// Mean light (0 to 1, linear) of the 5 x 5 pixels around a point of the scene.
fn light(i: &Image, at: UVec2) -> f32 {
    (0..25).map(|k| i.get_color_at(at.x + k % 5 - 2, at.y + k / 5 - 2).unwrap().to_linear().green).sum::<f32>() / 25.0
}

#[test]
fn it_darkens_where_things_touch_and_nothing_else() {
    let on = json!({"ambient_occlusion": 1.0});
    let small = json!({"ambient_occlusion": 1.0, "render_scale": 0.5});
    for (name, quality, visual, ortho) in [("medium", "medium", &on, false), ("high", "high", &on, false), ("half", "high", &small, false), ("ortho", "medium", &on, true)] {
        let mut off = visual.clone();
        off["ambient_occlusion"] = json!(0);
        let (with, without) = (photo(&format!("{name}_on"), quality, visual, ortho, json!({})), photo(&format!("{name}_off"), quality, &off, ortho, json!({})));
        let part = |p: Vec3| { let at = pixel(p, ortho); light(&with, at) / light(&without, at) };
        // On the floor, 10 centimeters from the box: well closed.
        let foot = part(Vec3::new(0.0, 0.0, 1.1));
        // On a small image it is softer: the shade reads a picture of half its size, where each pixel is 20 centimeters.
        assert!((0.3..if name == "half" { 0.85 } else { 0.8 }).contains(&foot), "{name}: next to the box the floor kept {foot} of its light");
        // The shade gets weaker with the distance (less on a small image) and ends: a
        // little past its 0.5 meters, nothing changes.
        let middle = part(Vec3::new(0.0, 0.0, 1.3));
        assert!(middle > foot + if name == "half" { 0.02 } else { 0.05 } && middle < 0.99, "{name}: 30 centimeters away the floor kept {middle}, and {foot} next to the box");
        for (what, p) in [("the floor 0.8 meters away", Vec3::new(0.0, 0.0, 1.8)), ("the open floor", Vec3::new(3.5, 0.0, 1.0)), ("the far floor", Vec3::new(2.5, 0.0, -12.0)),
            ("the front of the box", Vec3::new(0.0, 1.3, 1.0)), ("the top of the box", Vec3::new(0.0, 2.0, 0.2))] {
            let kept = part(p);
            assert!((0.98..1.02).contains(&kept), "{name}: {what} changed: {kept} of its light");
        }
        // Nor on the edge of the picture, where a point has nothing on one side.
        let [w, h] = SCREEN;
        for (what, at) in [("left", uvec2(2, h - 60)), ("right", uvec2(w - 3, h - 60)), ("bottom", uvec2(w / 5, h - 3)), ("bottom right", uvec2(w - 3, h - 3))] {
            let kept = light(&with, at) / light(&without, at);
            assert!((0.98..1.02).contains(&kept), "{name}: the floor on the {what} edge of the picture changed: {kept} of its light");
        }
        // No halo: the floor seen over the top of the box is meters behind it.
        let over = pixel(Vec3::new(0.0, 2.0, -1.0), ortho) - UVec2::new(0, 5);
        let kept = light(&with, over) / light(&without, over);
        assert!((0.97..1.03).contains(&kept), "{name}: behind the box the floor changed: {kept}");
    }
}

#[test]
fn low_quality_and_thick_fog_go_without_it() {
    let (on, off) = (json!({"ambient_occlusion": 1.0}), json!({}));
    // Low: the same picture. Linear fog that ends before the box: there is nothing left to shade.
    for (name, quality, settings) in [("low", "low", json!({})), ("fog", "medium", json!({"fog_start": 1.0, "fog_end": 5.0, "fog_color": "#b0c0d0"}))] {
        let (with, without) = (photo(&format!("{name}_on"), quality, &on, false, settings.clone()), photo(&format!("{name}_off"), quality, &off, false, settings));
        let at = pixel(Vec3::new(0.0, 0.0, 1.1), false);
        assert_eq!(light(&with, at), light(&without, at), "{name}");
    }
}
