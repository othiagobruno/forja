//! `light_shafts` of the scene: the sun lights the air, and what is in its way leaves a shade in it.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all light_shafts::
use bevy::{image::Image, prelude::*};
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};
use std::path::PathBuf;

const SCREEN: [u32; 2] = [480, 270];
const LUX: f32 = 10_000.0;
/// Half of what the camera sees from top to bottom, in radians: the 60 degrees of a camera that asks for nothing.
const LENS: f32 = std::f32::consts::PI / 6.0;

fn block(id: &str, position: [f32; 3], size: [f32; 3]) -> Value {
    json!({"id": id, "position": position, "components": {"mesh": {"shape": "box", "size": size, "color": "#000000", "roughness": 1.0}}})
}

/// A black room with a roof that has a gap of 2 meters in the middle, and the sun right above: the only light of the picture is
/// the one of the air. The camera is at one end, the wall 20 meters away.
fn photo(name: &str, quality: &str, settings: Value, visual: Value) -> Image {
    let root = std::env::temp_dir().join(format!("forja-shafts-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Shafts", "com.test.shafts").unwrap();
    let mut s = json!({"sky": "color", "sky_color": "#000000", "ambient_brightness": 0, "sky_light": 0, "fog_color": "#000000"});
    s.as_object_mut().unwrap().extend(settings.as_object().unwrap().clone());
    let mut look = json!({"tonemapping": "none"});
    look.as_object_mut().unwrap().extend(visual.as_object().unwrap().clone());
    let objects = json!([
        {"id": "camera", "position": [0, 0, 10], "components": {"camera": {}, "visual": look}},
        {"id": "sun", "rotation": [-90, 0, 0], "components": {"light": {"kind": "directional", "intensity": LUX, "shadows": true}}},
        block("wall", [0.0, 0.0, -10.5], [80.0, 60.0, 1.0]),
        block("left", [-21.0, 6.0, 0.0], [40.0, 0.5, 30.0]), block("right", [21.0, 6.0, 0.0], [40.0, 0.5, 30.0]),
        // Something in front of the shaft, 4.5 meters from the camera.
        block("near", [0.0, -1.5, 5.0], [0.6, 0.6, 1.0]),
    ]);
    ops::write(&root.join("scenes/main.scene.json"), &json!({"settings": s, "objects": objects}).to_string()).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let plan: RunPlan = serde_json::from_value(json!({"frames": 22, "screen": SCREEN, "quality": quality, "screenshots": [20]})).unwrap();
    forja_runtime::auto::run(&root, plan, &out);
    let bytes = std::fs::read(out.join("frame_00020.png")).unwrap_or_else(|e| panic!("{name}: no photo ({e})"));
    if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("shafts_{name}.png")), &bytes); }
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(report["errors"], json!([]), "{name}");
    Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true, bevy::image::ImageSampler::Default, bevy::asset::RenderAssetUsages::all()).unwrap()
}
/// The light of a place, as the graphics card counts it: twice the number is twice the light.
fn light(i: &Image, x: u32, y: u32) -> f32 { i.get_color_at(x, y).unwrap().to_linear().green }
/// Places of the photo: in the gap, above the thing in front of it; beside the gap.
const GAP: (u32, u32) = (240, 110);
const SHADE: (u32, u32) = (380, 110);

/// The light that the air gives to line `y` of the photo, on a way that goes `meters` ahead of the camera, by the numbers: the
/// sun's light, with the exposure of Bevy's camera, times what each meter gives back, times how much of it goes to this side.
/// The sun is right above: a line that looks up is closer to it, and gets more.
fn expected(strength: f32, meters: f32, y: u32) -> f32 {
    let (sun, g) = (LUX * 2f32.powf(-9.7) / 1.2, 0.55f32);
    let half = SCREEN[1] as f32 * 0.5;
    let dir = vec2(1.0, (half - y as f32 - 0.5) / half * LENS.tan()).normalize();
    strength * 0.01 * meters / dir.x * sun * (1.0 - g * g) / (4.0 * std::f32::consts::PI * (1.0 + g * g - 2.0 * g * dir.y).powf(1.5))
}

#[test]
fn the_sun_comes_in_through_a_gap() {
    for (name, quality, visual) in [("high", "high", json!({})), ("medium", "medium", json!({})), ("small", "medium", json!({"render_scale": 0.6})), ("taa", "high", json!({"antialias": "taa", "motion_blur": 0.5}))] {
        let on = photo(&format!("{name}_on"), quality, json!({"light_shafts": 1.0}), visual.clone());
        let (gap, shade, whole) = (light(&on, GAP.0, GAP.1), light(&on, SHADE.0, SHADE.1), expected(1.0, 20.0, GAP.1));
        assert!((gap / whole - 1.0).abs() < 0.08, "{name}: the light of the gap is {gap}, and {whole} was expected");
        assert!(shade < gap * 0.25, "{name}: the shade has {shade} and the light {gap}");
        // The gap is in the middle of the picture: the light on its two sides is the same.
        for x in [12, 18, 24, 32] {
            let (left, right) = (light(&on, SCREEN[0] / 2 - 1 - x, GAP.1), light(&on, SCREEN[0] / 2 + x, GAP.1));
            assert!((left / right - 1.0).abs() < 0.12, "{name}: {x} pixels to the left there is {left}, and {right} to the right");
        }
        // The light between the camera and the thing in front of the shaft, and no more: 4.5 of the 20 meters.
        let near = (0..SCREEN[1]).filter(|y| light(&on, GAP.0, *y) < gap * 0.5).collect::<Vec<_>>();
        assert!(near.len() > 10, "{name}: nothing in front of the shaft");
        let middle = near[near.len() / 2];
        let (part, whole) = (light(&on, GAP.0, middle), expected(1.0, 4.5, middle));
        assert!((part / whole - 1.0).abs() < 0.15, "{name}: the light in front of the near thing is {part}, and {whole} was expected");
        // The small picture is enlarged without taking the dark of the near thing to the wall behind it. The top of the thing,
        // which the sun hits, ends 5.5 meters from the camera, 1.2 meters below its eyes.
        let half = SCREEN[1] as f32 / 2.0;
        let edge = (half + half * 1.2 / 5.5 / LENS.tan()) as u32;
        let (above, whole) = (light(&on, GAP.0, edge - 4), expected(1.0, 20.0, edge - 4));
        assert!(above > whole * 0.85, "{name}: a dark line around the near thing: {above}, and {whole} was expected");
        if name == "high" {
            let half = light(&photo("half", quality, json!({"light_shafts": 0.5}), visual.clone()), GAP.0, GAP.1);
            assert!((half / gap - 0.5).abs() < 0.05, "half of the amount gives {half} of {gap}");
            // Thick fog: more light close to the camera, and what is far does not get to it.
            let fog = light(&photo("fog", quality, json!({"light_shafts": 1.0, "fog_density": 0.2}), visual.clone()), GAP.0, GAP.1);
            let wanted = expected(20.0, (1.0 - (-0.2f32 * 20.0).exp()) / 0.2, GAP.1);
            assert!((fog / wanted - 1.0).abs() < 0.15, "in the fog the light is {fog}, and {wanted} was expected");
        }
    }
}

#[test]
fn nothing_changes_without_it_or_on_low() {
    let same = |a: &Image, b: &Image| (0..SCREEN[0] * SCREEN[1]).all(|k| a.get_color_at(k % SCREEN[0], k / SCREEN[0]).unwrap() == b.get_color_at(k % SCREEN[0], k / SCREEN[0]).unwrap());
    let off = photo("off", "high", json!({}), json!({}));
    assert!(light(&off, GAP.0, GAP.1) < 0.001, "the room is black without the light of the air");
    assert!(same(&photo("low_off", "low", json!({}), json!({})), &photo("low_on", "low", json!({"light_shafts": 1.0}), json!({}))), "low goes without it");
}
