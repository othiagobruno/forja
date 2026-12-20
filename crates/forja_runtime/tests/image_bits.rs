//! A PNG with 16 bits per color shows the same color as one with 8 wherever it is used, and a shader that reads numbers in it gets
//! all of them (image_bits.rs).
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all image_bits::
use bevy::{asset::RenderAssetUsages, image::{CompressedImageFormats, Image, ImageSampler, ImageType}, prelude::*};
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const COLOR: &str = "// @param image texture = white The image it shows\nfn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(tex_image_level(s.uv, 0.0).rgb, 1.0); }\n";
const NUMBERS: &str = "// @param image texture linear = white The image it reads\nfn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(tex_image_level(s.uv, 0.0).rgb, 1.0); }\n";
/// The numbers on the left half and the color on the right one.
const BOTH: &str = "// @param read texture linear = white The image it reads\n// @param shown texture = white The image it shows\nfn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(select(tex_read_level(s.uv, 0.0).rgb, tex_shown_level(s.uv, 0.0).rgb, s.uv.x > 0.5), 1.0); }\n";
/// From 0.5 to 0.508 becomes from black to white.
const RAMP: &str = "// @param image texture linear = white The image it reads\nfn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(vec3((tex_image_level(s.uv, 0.0).r - 0.5) * 128.0), 1.0); }\n";

/// The photo of all of them. `card`: the one of this computer, or a simple one.
fn photo(card: Value) -> Image {
    let name = card.as_str().unwrap_or("computer").to_string();
    let root = std::env::temp_dir().join(format!("forja-image-bits-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Bits", "com.test.bits").unwrap();
    for (f, t) in [("color", COLOR), ("numbers", NUMBERS), ("both", BOTH), ("ramp", RAMP)] { ops::write(&root.join(format!("shaders/{f}.wgsl")), t).unwrap(); }
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    std::fs::create_dir_all(root.join("textures")).unwrap();
    std::fs::create_dir_all(root.join("models")).unwrap();
    // `shared` is read by one object and shown by another, and `both` is read and shown by one.
    for (from, to) in [("color_8_bits.png", "textures/8.png"), ("color_8_bits.png", "textures/read_8.png"), ("color_16_bits.png", "textures/16.png"), ("color_16_bits.png", "textures/shared.png"),
        ("color_16_bits.png", "textures/both.png"), ("ramp_16_bits.png", "textures/ramp.png"), ("plates.gltf", "models/plates.gltf")] { std::fs::copy(data.join(from), root.join(to)).unwrap(); }
    let plate = |id: &str, x: f32, y: f32, w: f32, what: Value| {
        let mut c = json!({"mesh": {"shape": "box", "size": [w, 0.9, 0.02]}});
        if let Some(t) = what.as_str() { c["mesh"]["texture"] = t.into() } else { c["shader"] = what }
        json!({"id": id, "position": [x, y, 0], "components": c})
    };
    let shader = |f: &str, params: Value| json!({"path": format!("shaders/{f}.wgsl"), "params": params});
    let objects = json!([{"id": "camera", "position": [0, 0, 6], "components": {"camera": {"fov": 50}}},
        {"id": "sun", "rotation": [-30, 20, 0], "components": {"light": {"kind": "directional", "intensity": 8000}}},
        plate("shape_8", -3.0, 1.2, 0.9, "textures/8.png".into()), plate("shape_16", -2.0, 1.2, 0.9, "textures/16.png".into()),
        {"id": "model", "position": [0, 1.2, 0], "components": {"model": {"path": "models/plates.gltf"}}},
        plate("color_8", 2.0, 1.2, 0.9, shader("color", json!({"image": "textures/8.png"}))), plate("color_16", 3.0, 1.2, 0.9, shader("color", json!({"image": "textures/16.png"}))),
        plate("read_8", -3.0, -1.2, 0.9, shader("numbers", json!({"image": "textures/read_8.png"}))),
        plate("read_shared", -2.0, -1.2, 0.9, shader("numbers", json!({"image": "textures/shared.png"}))), plate("color_shared", -1.0, -1.2, 0.9, shader("color", json!({"image": "textures/shared.png"}))),
        plate("both", 0.0, -1.2, 0.9, shader("both", json!({"read": "textures/both.png", "shown": "textures/both.png"}))),
        plate("ramp", 2.5, -1.2, 1.9, shader("ramp", json!({"image": "textures/ramp.png"})))]);
    ops::write(&root.join("scenes/main.scene.json"), &json!({"settings": {"sky": "color", "sky_color": "#202020"}, "objects": objects}).to_string()).unwrap();
    let out = root.join("out");
    let plan: RunPlan = serde_json::from_value(json!({"frames": 32, "screen": [480, 270], "quality": "medium", "screenshots": [30], "card": card})).unwrap();
    forja_runtime::auto::run(&root, plan, &out);
    let bytes = std::fs::read(out.join("frame_00030.png")).unwrap_or_else(|e| panic!("{name}: no photo ({e})"));
    if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("image_bits_{name}.png")), &bytes); }
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(report["errors"], json!([]), "{name}");
    Image::from_buffer(&bytes, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::all()).unwrap()
}

#[test]
fn an_image_of_16_bits_has_the_color_of_one_of_8() {
    for card in [Value::Null, "phone".into()] {
        let i = photo(card.clone());
        // Pixels of one meter at the distance of the plates.
        let meter = 135.0 / (6.0 * 25f32.to_radians().tan());
        let at = |x: f32, y: f32| i.get_color_at((240.0 + x * meter) as u32, (135.0 - y * meter) as u32).unwrap().to_srgba().to_vec3() * 255.0;
        // The light changes a little from one plate to the next; read the wrong way, a color is 54 to 76 brighter.
        let same = |what: &str, a: Vec3, b: Vec3| assert!((a - b).abs().max_element() < 12.0, "{card} {what}: {a} with 8 bits and {b} with 16");
        same("shape", at(-3.0, 1.2), at(-2.0, 1.2));
        same("model", at(-0.5, 1.2), at(0.5, 1.2));
        same("color in a shader", at(2.0, 1.2), at(3.0, 1.2));
        same("color of one shader, numbers of another", at(2.0, 1.2), at(-1.0, -1.2));
        same("numbers of one shader, color of another", at(-3.0, -1.2), at(-2.0, -1.2));
        same("color, both in one shader", at(2.0, 1.2), at(0.22, -1.2));
        same("numbers, both in one shader", at(-3.0, -1.2), at(-0.22, -1.2));
        assert!((at(-3.0, -1.2) - at(2.0, 1.2)).max_element() > 20.0, "{card}: the number of a color is brighter than the color");
        // 64 in the file. A simple card has half floats, with 16 numbers for them, and 8 bits would have 3.
        let steps: std::collections::BTreeSet<u8> = (0..80).map(|k| at(1.65 + k as f32 * 0.0213, -1.2).x as u8).collect();
        assert!(steps.len() > if card.is_null() { 25 } else { 12 }, "{card}: only {} steps in the ramp: {steps:?}", steps.len());
    }
}
