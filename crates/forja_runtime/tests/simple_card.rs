//! The game on a simple graphics card (card.rs) next to the same one on the card of this computer. Nobody sees on a computer what
//! only goes wrong on a phone: what had baked light was not drawn, and the physical sky, a height map of 16 bits and the terrain on
//! high closed the game.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all simple_card::
use bevy::{asset::RenderAssetUsages, image::{CompressedImageFormats, Image, ImageSampler, ImageType}, render::{renderer::RenderDevice, settings::WgpuFeatures}};
use forja_core::{RunPlan, SimpleCard, ops};
use serde_json::{Value, json};
use std::{path::{Path, PathBuf}, sync::{Arc, Mutex}};

/// A scene and the quality it runs with.
type Run = (&'static str, &'static str);

/// The first of each pair on the simple card and the second on the card of this computer: the same picture.
fn same(test: &str, root: &Path, card: SimpleCard, pairs: &[[Run; 2]]) {
    let out = std::env::temp_dir().join(format!("forja-simple-card-{test}-{}", std::process::id()));
    for [simple, normal] in pairs {
        let photos = [(*simple, Some(card)), (*normal, None)].map(|(run, card)| photo(root, run, &out, card));
        if let Some(keep) = std::env::var_os("FORJA_FOTOS") {
            for (k, p) in ["simple", "normal"].iter().zip(&photos) { let _ = std::fs::write(Path::new(&keep).join(format!("card_{test}_{}_{}_{k}.png", simple.0, simple.1)), p); }
        }
        let [a, b] = photos.map(|p| pixels(&p));
        let apart = a.chunks(4).zip(b.chunks(4)).filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 8)).count();
        assert!(a.len() == b.len() && apart * 400 < b.len() / 4, "{simple:?} on the simple card and {normal:?} here: {apart} of {} pixels are different", b.len() / 4);
        assert!(b.chunks(4).map(|p| [p[0] / 16, p[1] / 16, p[2] / 16]).collect::<std::collections::HashSet<_>>().len() > 8, "{normal:?}: the photo is almost empty");
    }
    let _ = std::fs::remove_dir_all(&out);
}

/// The PNG of one run. Whatever leaves the picture has to be in the report, and here nothing may.
fn photo(root: &Path, (scene, quality): Run, out: &Path, card: Option<SimpleCard>) -> Vec<u8> {
    let _ = std::fs::remove_dir_all(out);
    let seen = Arc::new(Mutex::new(None));
    let s = seen.clone();
    let mut plan: RunPlan = serde_json::from_value(json!({"scene": scene, "frames": 32, "screen": [320, 180], "quality": quality, "screenshots": [30]})).unwrap();
    plan.card = card;
    forja_runtime::auto::run_with(root, plan, out, move |app| {
        app.insert_resource(forja_runtime::auto::Hook(Box::new(move |w| *s.lock().unwrap() = Some(w.resource::<RenderDevice>().features()))));
    });
    let has = seen.lock().unwrap().take().unwrap_or_else(|| panic!("{scene} {quality} {card:?}: the game closed before the end"));
    if card.is_some() { assert!(!has.intersects(WgpuFeatures::TEXTURE_BINDING_ARRAY | WgpuFeatures::FLOAT32_FILTERABLE | WgpuFeatures::TEXTURE_FORMAT_16BIT_NORM), "this is not a simple card"); }
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    assert_eq!(report["errors"], json!([]), "{scene} {quality} {card:?}");
    std::fs::read(out.join("frame_00030.png")).unwrap()
}
fn pixels(png: &[u8]) -> Vec<u8> {
    Image::from_buffer(png, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::all()).unwrap().data.unwrap()
}

fn test_scenes(name: &str) -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes").join(name).canonicalize().unwrap() }
fn project(name: &str, scenes: &[(&str, Value, Vec<Value>)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("forja-simple-card-{name}-project-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Simple card", "com.test.card").unwrap();
    for (scene, settings, objects) in scenes { ops::write(&root.join(format!("scenes/{scene}.scene.json")), &json!({"settings": settings, "objects": objects}).to_string()).unwrap(); }
    root
}

#[cfg(feature = "bake")]
#[test]
fn what_has_baked_light_is_drawn() {
    let root = project("baked", &[("main", json!({"sky": "color", "sky_color": "#0000ff"}), vec![
        json!({"id": "camera", "position": [0, 6, 8], "rotation": [-40, 0, 0], "components": {"camera": {"fov": 45}}}),
        json!({"id": "sun", "rotation": [-60, 20, 0], "components": {"light": {"kind": "directional", "intensity": 10000, "shadows": true, "baked": true}}}),
        json!({"id": "floor", "static": true, "components": {"mesh": {"shape": "plane", "size": [14, 1, 14], "color": "#b0b0b0"}}}),
        json!({"id": "block", "static": true, "position": [0, 1, 0], "components": {"mesh": {"shape": "box", "size": [2, 2, 2], "color": "#c08060"}}}),
        json!({"id": "ball", "position": [3, 1, 1], "components": {"mesh": {"shape": "sphere", "size": [1, 1, 1], "color": "#d04030"}}}),
    ])]);
    forja_runtime::bake::headless(&root, "main", &Default::default(), &Default::default()).unwrap();
    same("baked", &root, SimpleCard::Phone, &[[("main", "medium"); 2], [("main", "high"); 2]]);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_physical_sky_becomes_the_gradient() {
    let scene = |sky: &str| (json!({"sky": sky, "sky_color": "#2050c0", "horizon_color": "#e0c090"}), vec![
        json!({"id": "camera", "position": [0, 2, 0], "rotation": [20, 0, 0], "components": {"camera": {"fov": 60}}}),
        json!({"id": "sun", "rotation": [-50, 150, 0], "components": {"light": {"kind": "directional", "intensity": 9000, "shadows": true}}}),
        json!({"id": "floor", "components": {"mesh": {"shape": "plane", "size": [60, 1, 60], "color": "#808080"}}}),
        json!({"id": "ball", "position": [0, 4, -8], "components": {"mesh": {"shape": "sphere", "size": [3, 3, 3], "color": "#d04030"}}}),
    ]);
    let ((a, b), (c, d)) = (scene("atmosphere"), scene("gradient"));
    let root = project("sky", &[("air", a, b), ("gradient", c, d)]);
    same("sky", &root, SimpleCard::Phone, &[[("air", "high"), ("gradient", "high")]]);
    let _ = std::fs::remove_dir_all(&root);
}

/// A shader reads a height map of 16 bits: only numbers, so it keeps them all. The ones that show a color are in image_bits.rs.
#[test]
fn an_image_of_16_bits_keeps_its_values() { same("bits", &test_scenes("shader"), SimpleCard::Phone, &[[("data16", "medium"); 2]]); }

/// A browser may take only 16 images in each shader, and the terrain needs 17 on high.
#[test]
fn where_high_does_not_fit_the_quality_is_medium() { same("terrain", &test_scenes("terrain"), SimpleCard::Browser, &[[("heightmap", "high"), ("heightmap", "medium")]]); }
