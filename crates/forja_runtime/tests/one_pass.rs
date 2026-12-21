//! The solid objects, the sky and the see-through objects in one pass of the video card (one_pass.rs): the picture is the
//! same as in Bevy's two passes, and there are two again when something reads the picture in the middle.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all one_pass::
use bevy::{
    asset::RenderAssetUsages, image::{CompressedImageFormats, Image, ImageSampler, ImageType}, prelude::*,
    render::{Render, RenderApp, RenderSystems, render_resource::{Extent3d, TextureDimension, TextureFormat}},
};
use forja_core::{RunPlan, ops};
use forja_runtime::one_pass::OnePass;
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::PathBuf, sync::{Arc, Mutex}};

/// Solid objects near and far, one with holes, two see-through ones that cross each other and a solid one, a sun with shadow.
fn scene(settings: &Value, visual: &Value) -> Value {
    let mut objects = vec![
        json!({"id": "camera", "position": [0, 4, 12], "rotation": [-14, 0, 0], "components": {"camera": {"fov": 60}, "visual": visual}}),
        json!({"id": "sun", "rotation": [-50, 30, 0], "components": {"light": {"kind": "directional", "intensity": 6000, "shadows": true}}}),
        json!({"id": "floor", "components": {"mesh": {"shape": "plane", "size": [40, 1, 40], "color": "#90959c"}}}),
        json!({"id": "holes", "position": [-3, 1.5, 3], "components": {"mesh": {"shape": "box", "size": [2, 3, 0.2], "texture": "images/holes.png"}, "materials": {"*": {"blend": "cutout"}}}}),
        json!({"id": "blue", "position": [2, 1.5, 4], "rotation": [0, 30, 0], "components": {"mesh": {"shape": "box", "size": [3, 3, 0.2], "color": "#40c0ff60"}}}),
        json!({"id": "red", "position": [2.5, 1.5, 4], "rotation": [0, -40, 0], "components": {"mesh": {"shape": "box", "size": [3, 2, 0.2], "color": "#ff504080"}}}),
    ];
    for i in 0..16 {
        let (shape, s, z) = (["box", "sphere", "cylinder"][i % 3], 0.7 + i as f32 * 0.05, [1.5, -6.0][i / 8]);
        objects.push(json!({"id": format!("o{i}"), "position": [(i % 8) as f32 * 1.8 - 6.3, s / 2.0, z],
            "components": {"mesh": {"shape": shape, "size": [s, s, s], "color": format!("#{:02x}{:02x}60", 40 + i * 12, 230 - i * 10)}}}));
    }
    // It turns fast, for the blur of what moves.
    objects.push(json!({"id": "fan", "position": [-1, 3.5, 0], "components": {"mesh": {"shape": "box", "size": [5, 0.4, 0.4], "color": "#f0f0f0"}, "script": {"path": "scripts/fan.rhai"}}}));
    let mut all = json!({"sky": "gradient", "sky_color": "#406080", "horizon_color": "#c0c8d0"});
    for (k, v) in settings.as_object().unwrap() { all[k] = v.clone(); }
    json!({"settings": all, "objects": objects})
}

/// A photo of the scene, and how many views each frame drew in one pass.
fn photo(name: &str, quality: &str, settings: &Value, visual: &Value, off: bool) -> (Vec<u8>, Vec<usize>) {
    let root = std::env::temp_dir().join(format!("forja-one-pass-{name}-{off}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Passes", "com.test.passes").unwrap();
    ops::write(&root.join("scenes/main.scene.json"), &scene(settings, visual).to_string()).unwrap();
    ops::write(&root.join("scripts/fan.rhai"), "fn on_start() { this.a = 0.0; }\nfn on_update(dt) { this.a += dt * 720.0; set_rotation(this.id, 0, 0, this.a); }").unwrap();
    // Squares of 8 pixels, one solid and one empty.
    let pixels: Vec<u8> = (0..64 * 64).flat_map(|i| [220, 170, 60, if (i % 64 / 8 + i / 64 / 8) % 2 == 0 { 255 } else { 0 }]).collect();
    let holes = Image::new(Extent3d { width: 64, height: 64, depth_or_array_layers: 1 }, TextureDimension::D2, pixels, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::all());
    std::fs::create_dir_all(root.join("images")).unwrap();
    holes.try_into_dynamic().unwrap().save(root.join("images/holes.png")).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let plan: RunPlan = serde_json::from_value(json!({"frames": 14, "screen": [640, 360], "quality": quality, "screenshots": [12]})).unwrap();
    let seen = Arc::new(Mutex::new(BTreeSet::new()));
    let write = seen.clone();
    forja_runtime::auto::run_with(&root, plan, &out, |app| {
        let render = app.sub_app_mut(RenderApp);
        render.world_mut().resource_mut::<OnePass>().off = off;
        render.add_systems(Render, (move |one: Res<OnePass>| { write.lock().unwrap().insert(one.views()); }).in_set(RenderSystems::Cleanup));
    });
    let bytes = std::fs::read(out.join("frame_00012.png")).unwrap_or_else(|e| panic!("{name}: no photo ({e})"));
    if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("one_pass_{name}_{}.png", if off { "two" } else { "one" })), &bytes); }
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(report["errors"], json!([]), "{name}");
    let photo = Image::from_buffer(&bytes, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::all()).unwrap().data.unwrap();
    let views = seen.lock().unwrap().iter().copied().collect();
    (photo, views)
}

#[test]
fn one_pass_draws_the_same_picture_as_two() {
    // On high there is a pass for the depth before the colors, and the edges are 4 times finer (MSAA). On medium there is
    // neither, and the depth never leaves the card, unless somebody reads it later: the fog, and the blur of what moves, of what
    // is out of focus and of the edges over time.
    let cases = [
        ("high", "high", json!({}), json!({})),
        ("high_fog", "high", json!({"fog_density": 0.03}), json!({})),
        ("high_blur", "high", json!({}), json!({"motion_blur": 1})),
        ("high_taa", "high", json!({}), json!({"antialias": "taa"})),
        ("high_small", "high", json!({}), json!({"render_scale": 0.6})),
        ("medium", "medium", json!({}), json!({})),
        ("medium_msaa", "medium", json!({}), json!({"antialias": "msaa"})),
        ("medium_msaa_fog", "medium", json!({"fog_density": 0.03}), json!({"antialias": "msaa"})),
        ("medium_focus", "medium", json!({}), json!({"depth_of_field": 1, "focus_distance": 2})),
        ("medium_small", "medium", json!({}), json!({"render_scale": 0.6})),
    ];
    let mut before = Vec::new();
    for (name, quality, settings, visual) in cases {
        let ((one, n), (two, m)) = (photo(name, quality, &settings, &visual, false), photo(name, quality, &settings, &visual, true));
        assert_eq!((n.last(), &m[..]), (Some(&1), &[0][..]), "{name}: views in one pass");
        assert!(one.chunks(4).map(|p| [p[0] / 16, p[1] / 16, p[2] / 16]).collect::<BTreeSet<_>>().len() > 60, "{name}: the photo is almost empty");
        let changed = one.chunks(4).zip(two.chunks(4)).filter(|(a, b)| a != b).count();
        assert_eq!(changed, 0, "{name}: pixels that changed");
        // Each case is a picture of its own: the option did something.
        assert!(!before.contains(&one), "{name}: the same picture as another case");
        before.push(one);
    }
}

#[test]
fn whoever_reads_the_picture_in_the_middle_gets_two_passes() {
    for (name, settings, visual) in [("corners", json!({}), json!({"ambient_occlusion": 0.8})), ("air", json!({"sky": "atmosphere"}), json!({}))] {
        let (_, n) = photo(name, "high", &settings, &visual, false);
        assert_eq!(n, [0], "{name}");
    }
}
