//! Light versions of the models (auto_lod.rs of the engine, forja_core::simplify): far away the game draws fewer triangles,
//! and the photo is the same.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all auto_lod::
use crate::model_vertices::{changed, paint, play, save};
use bevy::{asset::RenderAssetUsages, image::Image, mesh::{Indices, PrimitiveTopology}, prelude::*};
use forja_core::{ops, simplify::{Part, Version, versions}};
use serde_json::{Value, json};

/// A stone of 96 x 64 squares, 2 m wide, with bumps of every size.
fn stone() -> (Mesh, Vec<Version>) {
    let (across, down) = (96u32, 64u32);
    let place = |i: u32, j: u32| {
        let (a, b) = ((i % across) as f32 / across as f32 * std::f32::consts::TAU, j as f32 / down as f32 * std::f32::consts::PI);
        let way = Vec3::new(a.cos() * b.sin(), b.cos(), a.sin() * b.sin());
        way * (1.0 + 0.16 * (way.x * 3.0 + 1.0).sin() * (way.y * 4.0).cos() + 0.03 * (way.z * 17.0).sin() * (way.x * 13.0).sin())
    };
    let (mut points, mut normals, mut uvs, mut triangles) = (vec![], vec![], vec![], vec![]);
    for j in 0..=down { for i in 0..=across {
        // The surface turns by the places around; at the poles it looks up and down.
        let (p, east, south) = (place(i, j), place(i + 1, j) - place(i + across - 1, j), place(i, (j + 1).min(down)) - place(i, j.max(1) - 1));
        let up = if j == 0 { Vec3::Y } else if j == down { Vec3::NEG_Y } else { south.cross(east).normalize() };
        points.push(p.to_array()); normals.push((if up.dot(p) < 0.0 { -up } else { up }).to_array()); uvs.push([i as f32 / across as f32, j as f32 / down as f32]);
        if i < across && j < down { let k = j * (across + 1) + i; triangles.extend([k, k + 1, k + across + 1, k + 1, k + across + 2, k + across + 1]); }
    } }
    let light = versions(&[Part { points: &points, normals: &normals, uvs: &uvs, colors: &[], triangles: &triangles, see_through: false, holes: false }]);
    (Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs).with_inserted_indices(Indices::U32(triangles)), light)
}
/// Stones from 4 to 200 m away. The photo, and how many triangles the last frame had.
fn photo(name: &str, light: bool) -> (Image, u64) {
    let root = std::env::temp_dir().join(format!("forja-auto-lod-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Stones", "com.test.stones").unwrap();
    std::fs::create_dir_all(root.join("models")).unwrap();
    let (mesh, versions) = stone();
    assert!(versions.len() >= 3, "{} versions of a stone of 12 thousand triangles", versions.len());
    save(&root, "stone", &mesh, if light { &versions } else { &[] });
    paint(&root);
    let mut objects = vec![json!({"id": "camera", "position": [0, 2.2, 0], "rotation": [-6, 0, 0], "components": {"camera": {}}}),
        json!({"id": "sun", "rotation": [-50, 30, 0], "components": {"light": {"kind": "directional", "intensity": 6000, "shadows": true}}}),
        json!({"id": "floor", "position": [0, 0, -150], "components": {"mesh": {"shape": "plane", "size": [300, 1, 400], "color": "#909090"}}})];
    // One beside the other on the screen: the further, the more to the side.
    for (i, d) in [4.0, 7.0, 12.0, 20.0, 35.0, 60.0, 110.0, 200.0f32].into_iter().enumerate() {
        let side = [-0.45, 0.4, -0.12, 0.14, -0.3, 0.26, 0.02, -0.2][i];
        objects.push(json!({"id": format!("stone{i}"), "position": [side * d, 1.0, -d], "rotation": [20 * i, 47 * i, 0], "components": {"model": {"path": "models/stone.gltf"}}}));
    }
    ops::write(&root.join("scenes/main.scene.json"), &json!({"settings": {"sky": "gradient", "ambient_brightness": 120}, "objects": objects}).to_string()).unwrap();
    let (image, report) = play(&root, &format!("auto_lod_{name}"), [960, 540]);
    let _ = std::fs::remove_dir_all(&root);
    let n: &Value = &report["profile"]["drawing"]["triangles"];
    (image, n.as_u64().unwrap_or_else(|| panic!("no count of triangles: {report:#}")))
}

#[test]
fn far_stones_have_fewer_triangles_and_the_same_picture() {
    let ((whole, all), (light, few)) = (photo("whole", false), photo("light", true));
    assert!(all > 8 * 12_000 && few * 5 < all * 2, "{few} triangles instead of {all}");
    // One pixel in 400, on the edges of the colors.
    let (off, worst) = changed(&whole, &light);
    assert!(off < 2_500, "{off} pixels changed, the worst by {worst}, with {few} triangles instead of {all}");
}
