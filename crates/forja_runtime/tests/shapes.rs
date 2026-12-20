//! The image of a shape (`mesh.texture`) stands on every one of its sides, as in a photo of the real thing: it is neither upside
//! down, nor lying down, nor as in a mirror. The proof is an image with one color in each quarter, seen by a flat camera.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all shapes::
use bevy::{asset::RenderAssetUsages, image::{CompressedImageFormats, Image, ImageSampler, ImageType}, prelude::*, render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};
use std::path::PathBuf;

const SCREEN: [u32; 2] = [600, 240];
/// Meters of the height of the picture: 40 pixels for each meter.
const HEIGHT: f32 = 6.0;

/// Photo of the objects, each one with the image of four colors and no light on it.
fn photo(name: &str, objects: Vec<Value>) -> Image {
    let root = std::env::temp_dir().join(format!("forja-shapes-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Shapes", "com.test.shapes").unwrap();
    let pixels: Vec<u8> = (0..64 * 64).flat_map(|i| match (i / 64 < 32, i % 64 < 32) {
        (true, true) => [230, 20, 20, 255],
        (true, false) => [20, 200, 20, 255],
        (false, true) => [20, 40, 230, 255],
        (false, false) => [230, 220, 20, 255],
    }).collect();
    let image = Image::new(Extent3d { width: 64, height: 64, depth_or_array_layers: 1 }, TextureDimension::D2, pixels, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::all());
    std::fs::create_dir_all(root.join("images")).unwrap();
    image.try_into_dynamic().unwrap().save(root.join("images/quarters.png")).unwrap();
    ops::write(&root.join("scripts/repeat.rhai"), "fn on_start() { set_material(\"shape1\", \"*\", #{texture_tile: 2}); }\n").unwrap();
    let mut all = vec![json!({"id": "camera", "position": [0, 0, 10], "components": {"camera": {"orthographic": HEIGHT}}})];
    for (i, mut o) in objects.into_iter().enumerate() {
        o["id"] = json!(format!("shape{i}"));
        if o["components"]["materials"]["*"]["texture"].is_null() { o["components"]["mesh"]["texture"] = json!("images/quarters.png"); }
        o["components"]["materials"]["*"]["unlit"] = json!(true);
        all.push(o);
    }
    ops::write(&root.join("scenes/main.scene.json"), &json!({"settings": {"sky": "color", "sky_color": "#808080"}, "objects": all}).to_string()).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let plan: RunPlan = serde_json::from_value(json!({"frames": 14, "screen": SCREEN, "quality": "medium", "screenshots": [12]})).unwrap();
    forja_runtime::auto::run(&root, plan, &out);
    let bytes = std::fs::read(out.join("frame_00012.png")).unwrap_or_else(|e| panic!("{name}: no photo ({e})"));
    if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("shapes_{name}.png")), &bytes); }
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(report["errors"], json!([]), "{name}");
    Image::from_buffer(&bytes, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::all()).unwrap()
}

/// The name of the color at a place of the world, in meters from the middle of the photo.
fn color(i: &Image, x: f32, y: f32) -> &'static str {
    let meter = SCREEN[1] as f32 / HEIGHT;
    let at = (Vec2::new(SCREEN[0] as f32, SCREEN[1] as f32) / 2.0 + Vec2::new(x, -y) * meter).as_uvec2();
    let c = i.get_color_at(at.x, at.y).unwrap().to_srgba().to_vec3();
    match (c.x > 0.5, c.y > 0.5, c.z > 0.5) { (true, false, false) => "red", (false, true, false) => "green", (false, false, true) => "blue", (true, true, false) => "yellow", _ => "?" }
}
/// The four colors around a place, as one reads: above from left to right, then below.
fn around(i: &Image, x: f32, y: f32, d: f32) -> [&'static str; 4] { [color(i, x - d, y + d), color(i, x + d, y + d), color(i, x - d, y - d), color(i, x + d, y - d)] }
const STANDS: [&str; 4] = ["red", "green", "blue", "yellow"];

#[test]
fn the_image_stands_on_every_side() {
    // Two rows of five. A turn around y brings each wall of a box to the camera, and a fall to the front or to the back its top or bottom.
    let shapes: [(&str, Value, [f32; 3]); 10] = [
        ("front", json!({"shape": "box", "size": [2, 2, 2]}), [0.0, 0.0, 0.0]),
        ("left wall", json!({"shape": "box", "size": [2, 2, 2]}), [0.0, 90.0, 0.0]),
        ("back", json!({"shape": "box", "size": [2, 2, 2]}), [0.0, 180.0, 0.0]),
        ("right wall", json!({"shape": "box", "size": [2, 2, 2]}), [0.0, -90.0, 0.0]),
        ("top", json!({"shape": "box", "size": [2, 2, 2]}), [90.0, 0.0, 0.0]),
        ("bottom", json!({"shape": "box", "size": [2, 2, 2]}), [-90.0, 0.0, 0.0]),
        ("ball", json!({"shape": "sphere", "size": [2, 2, 2]}), [0.0, 0.0, 0.0]),
        ("post", json!({"shape": "cylinder", "size": [2, 2, 2]}), [0.0, 0.0, 0.0]),
        ("capsule", json!({"shape": "capsule", "size": [1.4, 2, 1.4]}), [0.0, 0.0, 0.0]),
        ("floor", json!({"shape": "plane", "size": [2, 1, 2]}), [90.0, 0.0, 0.0]),
    ];
    let place = |i: usize| [(i % 5) as f32 * 2.6 - 5.2, 1.4 - (i / 5) as f32 * 2.8];
    let seen = photo("sides", shapes.iter().enumerate().map(|(i, (_, mesh, turn))| { let [x, y] = place(i); json!({"position": [x, y, 0], "rotation": turn, "components": {"mesh": mesh}}) }).collect());
    let wrong: Vec<_> = shapes.iter().enumerate().filter_map(|(i, (name, ..))| { let [x, y] = place(i); let got = around(&seen, x, y, 0.35); (got != STANDS).then_some((name, got)) }).collect();
    assert!(wrong.is_empty(), "read from left to right and from above, it has to be {STANDS:?}: {wrong:?}");
}

/// `texture_tile`: a wall of 6 m and the side of a post have images of the same size, whole from the floor up.
#[test]
fn repeats_have_the_same_size_on_every_side() {
    let wall = |x: f32, size: [f32; 3], turn: f32| json!({"position": [x, 0, 0], "rotation": [0, turn, 0], "components": {"mesh": {"shape": "box", "size": size, "texture_tile": 2}}});
    let seen = photo("repeats", vec![wall(-3.0, [6.0, 4.0, 0.4], 0.0), wall(4.0, [0.4, 4.0, 4.0], -90.0)]);
    for (x, wide) in [(-6.0, 3), (2.0, 2)] {
        for (i, k) in (0..wide).flat_map(|i| [(i, 0), (i, 1)]) {
            let at = (x + 1.0 + 2.0 * i as f32, -1.0 + 2.0 * k as f32);
            assert_eq!(around(&seen, at.0, at.1, 0.5), STANDS, "image {i} of row {k} of the wall that starts at {x} m");
        }
    }
}

/// `texture_tile` in the `materials` of a shape does the same as in its mesh: written in the scene, with the image there too, or put by
/// a script while the game runs.
#[test]
fn the_materials_of_a_shape_repeat_its_image() {
    let wall = |x: f32, more: Value| { let mut o = json!({"position": [x, 0, 0], "components": {"mesh": {"shape": "box", "size": [4, 4, 0.4]}}}); for (k, v) in more.as_object().unwrap() { o["components"][k] = v.clone(); } o };
    let seen = photo("materials", vec![wall(-4.5, json!({"materials": {"*": {"texture": "images/quarters.png", "texture_tile": 2}}})), wall(0.0, json!({"script": {"path": "scripts/repeat.rhai"}})), wall(4.5, json!({}))]);
    for (what, x) in [("in the scene", -4.5), ("by the script", 0.0)] {
        for (i, k) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            assert_eq!(around(&seen, x - 1.0 + 2.0 * i as f32, -1.0 + 2.0 * k as f32, 0.5), STANDS, "{what}: image {i} of row {k}");
        }
    }
    assert_eq!(around(&seen, 4.5, 0.0, 1.0), STANDS, "without it, one image on the whole side");
}
