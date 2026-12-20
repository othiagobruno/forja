//! On the video card a model keeps short vertices (16 bits per number, vertices.rs). It has to look the same as the same
//! shape made by the engine, whose vertices are whole: in its place, with its size, its light and its image.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all model_vertices::
use bevy::{asset::RenderAssetUsages, image::Image, mesh::{Indices, VertexAttributeValues}, prelude::*, render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
use forja_core::{RunPlan, Shape, compact::{EXTENSION, Geometry}, ops, simplify::Version};
use forja_runtime::shapes::build;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const SCREEN: [u32; 2] = [640, 360];

/// The same points, normals, UVs and triangles, as a model with an image. `compact`: as `forja textures` writes it, with
/// these light versions.
pub(crate) fn save(root: &Path, name: &str, m: &Mesh, compact: Option<&[Version]>) {
    let (Some(VertexAttributeValues::Float32x3(p)), Some(VertexAttributeValues::Float32x3(n)), Some(VertexAttributeValues::Float32x2(uv)), Some(Indices::U32(ix))) =
        (m.attribute(Mesh::ATTRIBUTE_POSITION), m.attribute(Mesh::ATTRIBUTE_NORMAL), m.attribute(Mesh::ATTRIBUTE_UV_0), m.indices()) else { panic!("the shape of the engine changed") };
    let mut bin: Vec<u8> = vec![];
    for v in p.iter().chain(n).flatten().chain(uv.iter().flatten()) { bin.extend(v.to_le_bytes()); }
    for i in ix { bin.extend(i.to_le_bytes()); }
    let c = p.len();
    let side = |f: fn(f32, f32) -> f32| [0, 1, 2].map(|k| p.iter().map(|p| p[k]).reduce(f).unwrap());
    let view = |from: usize, len: usize| json!({"buffer": 0, "byteOffset": from, "byteLength": len});
    let mut doc = json!({"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0}],
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2}, "indices": 3, "material": 0}]}],
        "materials": [{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}, "metallicFactor": 0.0, "roughnessFactor": 0.7}}],
        // Past its edge the image stretches (33071), as on the shapes of the engine: by itself a model repeats it.
        "textures": [{"source": 0, "sampler": 0}], "samplers": [{"wrapS": 33071, "wrapT": 33071}], "images": [{"uri": "paint.png"}],
        "accessors": [{"bufferView": 0, "componentType": 5126, "count": c, "type": "VEC3", "min": side(f32::min), "max": side(f32::max)},
            {"bufferView": 1, "componentType": 5126, "count": c, "type": "VEC3"}, {"bufferView": 2, "componentType": 5126, "count": c, "type": "VEC2"}, {"bufferView": 3, "componentType": 5125, "count": ix.len(), "type": "SCALAR"}],
        "bufferViews": [view(0, c * 12), view(c * 12, c * 12), view(c * 24, c * 8), view(c * 32, ix.len() * 4)], "buffers": [{"uri": format!("{name}.bin")}]});
    if let Some(light) = compact {
        let g = Geometry { points: p.clone(), normals: n.clone(), uvs: [uv.clone(), vec![]], triangles: ix.clone(), light: light.iter().map(|v| (v.error, v.parts[0].clone())).collect(), ..Geometry::default() };
        bin = g.write(1.0, false).unwrap();
        (doc["bufferViews"], doc["accessors"], doc["extensionsUsed"]) = (json!([view(0, bin.len())]), json!([doc["accessors"][0]]), json!([EXTENSION]));
        doc["accessors"][0]["count"] = 2.into();
        doc["meshes"][0]["primitives"][0] = json!({"attributes": {"POSITION": 0}, "material": 0, "extensions": {EXTENSION: {"bufferView": 0}}});
    }
    doc["buffers"][0]["byteLength"] = bin.len().into();
    std::fs::write(root.join(format!("models/{name}.gltf")), doc.to_string()).unwrap();
    std::fs::write(root.join(format!("models/{name}.bin")), bin).unwrap();
}

/// The image of the models, in four colors: turned, moved or squeezed, it shows at once.
pub(crate) fn paint(root: &Path) {
    let paint: Vec<u8> = (0..64 * 64).flat_map(|i| match (i % 64 < 32, i / 64 < 32) { (true, true) => [230, 60, 50, 255], (false, true) => [60, 200, 70, 255], (true, false) => [60, 90, 230, 255], _ => [240, 220, 60, 255] }).collect();
    Image::new(Extent3d { width: 64, height: 64, depth_or_array_layers: 1 }, TextureDimension::D2, paint, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::all()).try_into_dynamic().unwrap().save(root.join("models/paint.png")).unwrap();
}
/// Plays the project for a moment at high quality: the photo of frame 20 and the report.
pub(crate) fn play(root: &Path, name: &str, screen: [u32; 2]) -> (Image, Value) {
    let plan: RunPlan = serde_json::from_value(json!({"frames": 22, "screen": screen, "quality": "high", "screenshots": [20], "profile": true})).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    forja_runtime::auto::run(root, plan, &out);
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).expect("the game closed without report.json")).unwrap();
    let bytes = std::fs::read(out.join("frame_00020.png")).unwrap_or_else(|e| panic!("{name}: no photo ({e}): {report:#}"));
    if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("{name}.png")), &bytes); }
    assert_eq!(report["errors"], json!([]), "{name}");
    (Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true, bevy::image::ImageSampler::Default, RenderAssetUsages::all()).unwrap(), report)
}
/// Pixels that changed by more than 6 levels of 255, and the biggest change.
pub(crate) fn changed(a: &Image, b: &Image) -> (u32, f32) {
    assert_eq!(a.size(), b.size());
    let color = |i: &Image, x: u32, y: u32| i.get_color_at(x, y).unwrap().to_srgba().to_vec3() * 255.0;
    (0..a.width() * a.height()).map(|k| (k % a.width(), k / a.width())).map(|(x, y)| (color(a, x, y) - color(b, x, y)).abs().max_element()).fold((0, 0.0), |(n, w), d| (n + (d > 6.0) as u32, w.max(d)))
}

fn photo(name: &str, ball: Value, block: Value, compact: bool) -> Image {
    let root = std::env::temp_dir().join(format!("forja-vertices-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Vertices", "com.test.vertices").unwrap();
    std::fs::create_dir_all(root.join("models")).unwrap();
    save(&root, "ball", &build(Shape::Sphere, [2.0; 3], 1, 0.0), compact.then_some(&[]));
    save(&root, "block", &build(Shape::Box, [1.6; 3], 1, 0.0), compact.then_some(&[]));
    paint(&root);
    let objects = json!([
        {"id": "camera", "position": [0, 2.6, 5.2], "rotation": [-18, 0, 0], "components": {"camera": {}}},
        {"id": "sun", "rotation": [-50, 30, 0], "components": {"light": {"kind": "directional", "intensity": 6000, "shadows": true}}},
        {"id": "floor", "components": {"mesh": {"shape": "plane", "size": [40, 1, 40], "color": "#909090"}}},
        {"id": "ball", "position": [-1.5, 1.0, 0], "rotation": [20, 40, 0], "components": ball}, {"id": "block", "position": [1.5, 0.8, 0], "rotation": [0, 30, 0], "components": block}]);
    ops::write(&root.join("scenes/main.scene.json"), &json!({"settings": {"sky": "gradient", "ambient_brightness": 120}, "objects": objects}).to_string()).unwrap();
    let (image, _) = play(&root, &format!("vertices_{name}"), SCREEN);
    let _ = std::fs::remove_dir_all(&root);
    image
}

#[test]
fn a_model_looks_the_same_as_the_shape_of_the_engine() {
    let shape = |shape: &str, size: f32| json!({"mesh": {"shape": shape, "size": [size, size, size], "texture": "models/paint.png"}});
    let model = |name: &str| json!({"model": {"path": format!("models/{name}.gltf")}});
    let whole = photo("shape", shape("sphere", 2.0), shape("box", 1.6), false);
    let color = |i: &Image, x: u32, y: u32| i.get_color_at(x, y).unwrap().to_srgba().to_vec3() * 255.0;
    let all = || (0..SCREEN[0] * SCREEN[1]).map(|k| (k % SCREEN[0], k / SCREEN[0]));
    // The shapes are there, in colors.
    let paint = all().filter(|&(x, y)| { let c = color(&whole, x, y); c.max_element() - c.min_element() > 80.0 }).count();
    assert!(paint > 15_000, "only {paint} pixels with color");
    // Pixels on the edge of a color may change; a point, a normal or an image out of its place changes thousands.
    for (name, compact) in [("model", false), ("compact", true)] {
        let (off, worst) = changed(&whole, &photo(name, model("ball"), model("block"), compact));
        assert!(off < 400, "{name}: {off} pixels changed, the worst by {worst}");
    }
}
