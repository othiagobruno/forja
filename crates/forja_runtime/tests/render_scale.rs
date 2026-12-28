//! The 3D drawn smaller than the screen (`visual.render_scale`, `set_render_scale`, `render_scale_min`): the picture is the same
//! one, only softer, and the screens (UI) come out equal pixel by pixel.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all render_scale::
use bevy::{image::Image, prelude::*, render::camera::MipBias};
use forja_core::{RunPlan, ops};
use forja_runtime::{auto, auto_scale::Follow, render_scale::RenderScale};
use serde_json::{Value, json};
use std::{path::{Path, PathBuf}, sync::{Arc, Mutex}};

const SCREEN: [u32; 2] = [640, 360];

/// Lamps on both sides, glass, glow, fog near the ground and a sun with shadow: each one reads the size of the image in
/// its own way. On top, a screen with text and see-through panels.
fn project(name: &str, ui_blend: &str, scale: Option<f32>) -> PathBuf {
    let root = std::env::temp_dir().join(format!("forja-scale-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Scale", "com.test.scale").unwrap();
    let mut p: Value = serde_json::from_str(&std::fs::read_to_string(root.join("forja.json")).unwrap()).unwrap();
    p["ui_blend"] = json!(ui_blend);
    ops::write(&root.join("forja.json"), &p.to_string()).unwrap();
    let mut visual = json!({"bloom_intensity": 0.3, "vignette": 0.3});
    if let Some(s) = scale { visual["render_scale"] = json!(s); }
    let lamp = |id: &str, x: f32, color: &str| json!({"id": id, "position": [x, 1.6, 1], "components": {"light": {"kind": "point", "color": color, "intensity": 300000, "range": 7}}});
    let block = |id: &str, at: [f32; 3], mesh: Value| json!({"id": id, "position": at, "components": {"mesh": mesh}});
    let panel = |id: &str, parent: Value, x: f32, color: &str| json!({"id": id, "parent": parent, "components": {"panel": {"anchor": "top_left", "offset": [x, 0], "size": [60, 60], "radius": 0, "padding": 0, "color": color, "block": false}}});
    let objects = json!([
        {"id": "camera", "position": [0, 3, 9], "rotation": [-14, 0, 0], "components": {"camera": {}, "visual": visual}},
        {"id": "sun", "rotation": [-50, 30, 0], "components": {"light": {"kind": "directional", "intensity": 2500, "shadows": true}}},
        lamp("lamp_left", -4.0, "#ff6040"), lamp("lamp_right", 4.0, "#4080ff"),
        block("floor", [0.0, 0.0, 0.0], json!({"shape": "plane", "size": [40, 1, 40], "color": "#909090"})),
        block("column_left", [-2.5, 1.0, -1.0], json!({"shape": "box", "size": [1, 2, 1], "color": "#e0e0e0"})),
        block("column_right", [2.5, 1.0, -1.0], json!({"shape": "cylinder", "size": [1, 2, 1], "color": "#e0e0e0"})),
        block("shiny", [0.0, 2.4, -1.0], json!({"shape": "sphere", "size": [0.8, 0.8, 0.8], "color": "#ffd040", "emissive": 4.0})),
        block("glass", [0.0, 0.9, 1.5], json!({"shape": "box", "size": [1.4, 1.4, 1.4], "color": "#60e0a080"})),
        {"id": "board", "components": {"panel": {"anchor": "top_left", "offset": [0, 0], "size": [130, 130], "radius": 0, "padding": 0, "color": "#405060", "block": false}}},
        panel("dark_glass", json!("board"), 0.0, "#00000080"), panel("light_glass", json!("board"), 70.0, "#ffffff80"),
        {"id": "label", "parent": "board", "components": {"text": {"text": "Scale 123", "size": 20, "anchor": "bottom", "offset": [0, -20]}}},
    ]);
    let settings = json!({"sky": "gradient", "sky_color": "#5080c0", "horizon_color": "#c0c8d0", "ambient_brightness": 120, "fog_density": 0.05, "fog_height": 1.0, "fog_thickness": 0.8, "fog_color": "#b0c0d0"});
    for (scene, extra) in [("main", "first"), ("other", "second")] {
        let mut o = objects.clone();
        o.as_array_mut().unwrap().push(json!({"id": extra, "components": {}}));
        ops::write(&root.join(format!("scenes/{scene}.scene.json")), &json!({"settings": settings, "objects": o}).to_string()).unwrap();
    }
    root
}

fn report(out: &Path) -> Value { serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).expect("the game closed without report.json")).unwrap() }

/// Scale and texture bias of the camera at the end of the run, and the report.
fn end(name: &str, bot: &str, expect: &str) -> (Option<f32>, Option<f32>, Value) {
    let root = project(name, "linear", Some(0.8));
    let plan: RunPlan = serde_json::from_value(json!({"frames": 30, "screen": SCREEN, "bot": format!("fn on_update(dt) {{ this.n = (this.n ?? 0) + 1; {bot} }}"), "expect": [expect]})).unwrap();
    let got: Arc<Mutex<(Option<f32>, Option<f32>)>> = Default::default();
    let g = got.clone();
    auto::run_with(&root, plan, &root.join("out"), move |app| {
        app.insert_resource(auto::Hook(Box::new(move |w| {
            let (s, m) = w.query_filtered::<(Option<&RenderScale>, Option<&MipBias>), With<Camera3d>>().single(w).unwrap();
            *g.lock().unwrap() = (s.map(|s| s.0), m.map(|m| m.0));
        })));
    });
    let r = report(&root.join("out"));
    let _ = std::fs::remove_dir_all(&root);
    let (s, m) = *got.lock().unwrap();
    (s, m, r)
}

#[test]
fn a_script_picks_the_scale() {
    let half = (Some(0.5), Some(-1.0));
    let own = (Some(0.8), Some(0.8f32.log2()));
    for (name, bot, expect, want) in [
        ("own", "", "exists(\"first\")", own),
        // It goes over the camera's, and a change of quality or look does not undo it.
        ("picked", "if this.n == 3 { set_render_scale(0.5); } if this.n == 6 { set_quality(\"low\"); } if this.n == 9 { set_visual(\"sunset\"); }", "exists(\"first\")", half),
        // It belongs to the device: the next scene keeps it.
        ("next_scene", "if this.n == 3 && exists(\"first\") { set_render_scale(0.5); } if this.n == 6 && exists(\"first\") { load_scene(\"other\"); }", "exists(\"second\")", half),
        ("back", "if this.n == 3 { set_render_scale(0.5); } if this.n == 6 { set_render_scale(0); }", "exists(\"first\")", own),
        ("full", "if this.n == 3 { set_render_scale(1); }", "exists(\"first\")", (None, None)),
    ] {
        let (s, m, r) = end(name, bot, expect);
        assert_eq!((s, m), want, "{name}: {r:#}");
        assert_eq!(r["ok"], true, "{name}: {r:#}");
    }
    let (s, _, r) = end("out_of_range", "if this.n == 3 { set_render_scale(2); }", "exists(\"first\")");
    assert_eq!(s, own.0, "{r:#}");
    assert!(r["errors"].to_string().contains("0.25 to 1"), "the error says what to use: {r:#}");
}

/// `render_scale_min` on a card that takes 28 ms at full size: the scale goes down by itself to where it keeps 60 frames, and
/// not below what the camera allows. The one picked in a script stays.
#[test]
fn the_scale_follows_the_card() {
    for (name, most, least, usual, bot, want) in [
        ("finds", None, Some(0.5), None, "", 0.7), ("lowest", None, Some(0.8), None, "", 0.8), ("from_the_camera", Some(0.75), Some(0.5), None, "", 0.675),
        ("picked_stays", None, Some(0.5), None, "if this.n == 3 { set_render_scale(0.9); }", 0.9), ("never", None, Some(1.0), Some(0.6), "", 1.0),
        // A camera that says nothing: a phone goes down by itself and a computer does not.
        ("phone", None, None, Some(0.8), "", 0.8), ("computer", None, None, None, "", 1.0),
    ] {
        let root = project(&format!("auto-{name}"), "linear", most);
        let file = root.join("scenes/main.scene.json");
        let mut scene: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        scene["objects"][0]["components"]["visual"]["render_scale_min"] = json!(least.unwrap_or(0.0));
        if least.is_none() { scene["objects"][0]["components"]["visual"].as_object_mut().unwrap().remove("render_scale_min"); }
        ops::write(&file, &scene.to_string()).unwrap();
        // Each frame counts as 28 ms at full size: 400 of them are more than 7 seconds. With `until` and a picture the camera is on in all.
        let plan: RunPlan = serde_json::from_value(json!({"frames": 400, "until": "false", "screenshots": [400], "screen": SCREEN, "bot": format!("fn on_update(dt) {{ this.n = (this.n ?? 0) + 1; {bot} }}"),
            "expect": [format!("abs(render_scale() - {want}) < 0.001")]})).unwrap();
        let got: Arc<Mutex<(f32, f32)>> = Default::default();
        let g = got.clone();
        auto::run_with(&root, plan, &root.join("out"), move |app| {
            let mut follow = app.world_mut().resource_mut::<Follow>();
            (follow.on, follow.usual) = (true, usual);
            follow.card = Some(|scale| { let ms = (6.0 + 22.0 * scale * scale).max(1000.0 / 60.0); (ms, ms - 5.0) });
            app.insert_resource(auto::Hook(Box::new(move |w| {
                let (s, m) = w.query_filtered::<(Option<&RenderScale>, Option<&MipBias>), With<Camera3d>>().single(w).unwrap();
                *g.lock().unwrap() = (s.map_or(1.0, |s| s.0), m.map_or(0.0, |m| m.0));
            })));
        });
        let r = report(&root.join("out"));
        let _ = std::fs::remove_dir_all(&root);
        let (scale, bias) = *got.lock().unwrap();
        assert!((scale - want).abs() < 1e-3 && (bias - want.log2()).abs() < 1e-3, "{name}: {scale}, {bias}: {r:#}");
        assert_eq!(r["ok"], true, "{name}: {r:#}");
    }
}

fn photo(name: &str, ui_blend: &str, quality: &str, scale: Option<f32>) -> Image {
    let root = project(name, ui_blend, scale);
    let plan: RunPlan = serde_json::from_value(json!({"frames": 12, "screen": SCREEN, "quality": quality, "screenshots": [10]})).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    auto::run(&root, plan, &out);
    let bytes = std::fs::read(out.join("frame_00010.png")).unwrap_or_else(|e| panic!("{name}: no photo ({e}): {:#}", report(&out)));
    if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("scale_{name}.png")), &bytes); }
    let errors = report(&out)["errors"].clone();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(errors, json!([]), "{name}");
    Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true, bevy::image::ImageSampler::Default, bevy::asset::RenderAssetUsages::all()).unwrap()
}

fn color(i: &Image, x: u32, y: u32) -> Vec3 { i.get_color_at(x, y).unwrap().to_srgba().to_vec3() * 255.0 }

/// The biggest difference (0 to 255) between the mean colors of squares of 20 pixels, and where it is: small steps on the
/// edges disappear in the mean, a lamp, a shadow or fog out of its place does not.
fn apart(a: &Image, b: &Image) -> (f32, UVec2) {
    const N: u32 = 20;
    let mean = |i: &Image, c: UVec2| (0..N * N).map(|k| color(i, c.x * N + k % N, c.y * N + k / N)).sum::<Vec3>() / (N * N) as f32;
    (0..SCREEN[0] / N * (SCREEN[1] / N)).map(|k| UVec2::new(k % (SCREEN[0] / N), k / (SCREEN[0] / N)))
        .map(|c| ((mean(a, c) - mean(b, c)).abs().max_element(), c * N)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap()
}

#[test]
fn a_smaller_image_shows_the_same_picture() {
    for (ui_blend, quality) in [("linear", "high"), ("gamma", "medium")] {
        let name = |s: &str| format!("{ui_blend}_{quality}_{s}");
        let full = photo(&name("full"), ui_blend, quality, None);
        for (n, scale) in [("75", 0.75), ("50", 0.5)] {
            let less = photo(&name(n), ui_blend, quality, Some(scale));
            let (diff, at) = apart(&full, &less);
            assert!(diff < 12.0, "{}: the square at {at} changed {diff}", name(n));
            // The screen is drawn after the enlargement: the same pixels, text included.
            for y in 0..130 { for x in 0..130 {
                let (a, b) = (color(&full, x, y), color(&less, x, y));
                assert!((a - b).abs().max_element() <= 2.0, "{}: the UI changed at {x},{y}: {a} and {b}", name(n));
            } }
            // And the 3D was really drawn smaller: the edges, below the screen, are softer.
            let softer = (130 * SCREEN[0]..SCREEN[0] * SCREEN[1]).map(|i| (i % SCREEN[0], i / SCREEN[0])).filter(|&(x, y)| (color(&full, x, y) - color(&less, x, y)).abs().max_element() > 10.0).count();
            assert!(softer > 100, "{}: only {softer} pixels changed", name(n));
        }
    }
}
