//! Collider tirado de um .glb, sem janela.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

/// Copo aberto em cima, de 2 x 2 x 2 m com a base em y = 0: um cubo unitario repetido em cinco nos, dentro de um no pai subido 1 m.
fn cup() -> Vec<u8> {
    let mut bin: Vec<u8> = vec![];
    for i in 0..8 { for b in 0..3 { bin.extend((if i >> b & 1 == 1 { 0.5f32 } else { -0.5 }).to_le_bytes()); } }
    let ix: [u16; 36] = [0, 4, 6, 0, 6, 2, 1, 3, 7, 1, 7, 5, 0, 1, 5, 0, 5, 4, 2, 6, 7, 2, 7, 3, 0, 2, 3, 0, 3, 1, 4, 5, 7, 4, 7, 6];
    for i in ix { bin.extend(i.to_le_bytes()); }
    let part = |t: [f32; 3], s: [f32; 3]| json!({"mesh": 0, "translation": t, "scale": s});
    let doc = json!({"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}],
        "nodes": [{"translation": [0, 1, 0], "children": [1, 2, 3, 4, 5]}, part([0.0, -0.9, 0.0], [2.0, 0.2, 2.0]), part([-0.9, 0.0, 0.0], [0.2, 2.0, 2.0]), part([0.9, 0.0, 0.0], [0.2, 2.0, 2.0]),
            part([0.0, 0.0, -0.9], [2.0, 2.0, 0.2]), part([0.0, 0.0, 0.9], [2.0, 2.0, 0.2])],
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "indices": 1}]}],
        "accessors": [{"bufferView": 0, "componentType": 5126, "count": 8, "type": "VEC3", "min": [-0.5, -0.5, -0.5], "max": [0.5, 0.5, 0.5]}, {"bufferView": 1, "componentType": 5123, "count": 36, "type": "SCALAR"}],
        "bufferViews": [{"buffer": 0, "byteLength": 96}, {"buffer": 0, "byteOffset": 96, "byteLength": 72}], "buffers": [{"byteLength": bin.len()}]});
    let mut js = doc.to_string().into_bytes();
    while !js.len().is_multiple_of(4) { js.push(b' '); }
    let mut out = b"glTF".to_vec();
    for n in [2, (28 + js.len() + bin.len()) as u32, js.len() as u32, 0x4E4F534A] { out.extend(n.to_le_bytes()); }
    out.extend(js);
    for n in [bin.len() as u32, 0x004E4942] { out.extend(n.to_le_bytes()); }
    out.extend(bin);
    out
}

fn play(name: &str, objects: Value, script: &str, expect: &[&str]) {
    let root = std::env::temp_dir().join(format!("forja-modelo-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Modelo", "com.teste.modelo").unwrap();
    std::fs::create_dir_all(root.join("models")).unwrap();
    std::fs::write(root.join("models/copo.glb"), cup()).unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    ops::upsert(&mut s, objects.as_array().unwrap()).unwrap();
    ops::write(&root.join("scripts/j.rhai"), script).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    let bad: Vec<_> = forja_core::validate::validate(&root, &s).into_iter().filter(|i| i.level == "error").collect();
    assert!(bad.is_empty(), "{bad:?}");
    let out = root.join("out");
    forja_runtime::auto::run(&root, RunPlan { frames: 150, expect: expect.iter().map(|s| s.to_string()).collect(), track: vec!["bola".into()], ..Default::default() }, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{name}: {r:#}");
}
fn ball(p: [f32; 3]) -> Value {
    json!({"id": "bola", "position": p, "components": {"mesh": {"shape": "sphere", "size": [0.6, 0.6, 0.6]}, "collider": {}, "rigidbody": {"kind": "dynamic"}}})
}
fn cup_at(p: [f32; 3], scale: f32, collider: Value) -> Value {
    json!({"id": "copo", "position": p, "scale": [scale, scale, scale], "components": {"model": {"path": "models/copo.glb"}, "collider": collider}})
}

#[test]
fn exact_keeps_the_hole() {
    play("exato", json!([cup_at([0.0, 10.0, 0.0], 1.0, json!({"fit": "exact"})), ball([0.0, 13.0, 0.0])]), "", &["(position(\"bola\").y - 10.5).abs() < 0.05"]);
}
#[test]
fn hull_closes_the_hole() {
    play("contorno", json!([cup_at([0.0, 10.0, 0.0], 1.0, json!({})), ball([0.0, 13.0, 0.0])]), "", &["(position(\"bola\").y - 12.3).abs() < 0.05"]);
}
/// Um modelo dinamico, com escala e script, cai no chao e sabe que pousou; a copia feita de um molde tambem.
#[test]
fn dynamic_model_lands() {
    let mut c = cup_at([0.0, 3.0, 0.0], 0.5, json!({}));
    c["components"]["rigidbody"] = json!({"kind": "dynamic"});
    c["components"]["script"] = json!({"path": "scripts/j.rhai"});
    let mut m = c.clone();
    (m["id"], m["active"]) = (json!("molde"), json!(false));
    m["components"].as_object_mut().unwrap().remove("script");
    play("cai", json!([c, m, ball([5.0, 3.0, 0.0])]), "fn on_start() { set_var(\"ar\", grounded(this.id)); set_var(\"novo\", create(\"molde\", -4, 3, 0)); }",
        &["grounded(\"copo\") && !get_var(\"ar\")", "position(\"copo\").y.abs() < 0.05", "position(get_var(\"novo\")).y.abs() < 0.05"]);
}

/// A model stays in common memory with its points and triangles only; the normals and the UVs are on the video card. An
/// exact collider asked for long after the model arrived still has the hole.
#[test]
fn a_model_keeps_only_points_and_triangles_in_common_memory() {
    use bevy::{mesh::Indices, prelude::{App, AssetServer, Assets, Last, Mesh, Res}};
    use std::sync::{Arc, Mutex};
    // The cup with normals and UVs.
    let plain = cup();
    let n = u32::from_le_bytes(plain[12..16].try_into().unwrap()) as usize;
    let (mut doc, mut bin): (Value, Vec<u8>) = (serde_json::from_slice(&plain[20..20 + n]).unwrap(), plain[28 + n..].to_vec());
    for _ in 0..8 { for x in [0.0f32, 1.0, 0.0, 0.5, 0.5] { bin.extend(x.to_le_bytes()); } }
    doc["bufferViews"].as_array_mut().unwrap().push(json!({"buffer": 0, "byteOffset": 168, "byteLength": 160, "byteStride": 20}));
    for (at, kind) in [(0, "VEC3"), (12, "VEC2")] { doc["accessors"].as_array_mut().unwrap().push(json!({"bufferView": 2, "byteOffset": at, "componentType": 5126, "count": 8, "type": kind})); }
    doc["meshes"][0]["primitives"][0]["attributes"] = json!({"POSITION": 0, "NORMAL": 2, "TEXCOORD_0": 3});
    doc["buffers"][0]["byteLength"] = bin.len().into();

    let root = std::env::temp_dir().join(format!("forja-slim-model-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Slim", "com.test.slim").unwrap();
    for d in ["models", "prefabs"] { std::fs::create_dir_all(root.join(d)).unwrap(); }
    std::fs::write(root.join("models/cup.bin"), &bin).unwrap();
    doc["buffers"][0]["uri"] = json!("cup.bin");
    std::fs::write(root.join("models/copo.gltf"), doc.to_string()).unwrap();
    let cup = |id: &str, p: [f32; 3], fit: &str| { let mut c = cup_at(p, 1.0, json!({"fit": fit})); c["id"] = json!(id); c["components"]["model"]["path"] = json!("models/copo.gltf"); c };
    ops::write(&root.join("prefabs/open.prefab.json"), &json!({"root": "open", "objects": [cup("open", [0.0; 3], "exact")]}).to_string()).unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    let mut b = ball([0.0, 16.0, 0.0]);
    b["components"]["script"] = json!({"path": "scripts/j.rhai"});
    ops::upsert(&mut s, json!([cup("closed", [9.0, 0.0, 0.0], "hull"), b]).as_array().unwrap()).unwrap();
    ops::write(&root.join("scripts/j.rhai"), "fn on_start() { after(0.3, \"make\"); }\nfn make() { create(\"open\", 0, 10, 0); }").unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    let seen: Arc<Mutex<Vec<(bool, bool, usize)>>> = Arc::default();
    let w = seen.clone();
    let plan = RunPlan { frames: 150, expect: vec!["(position(\"bola\").y - 10.5).abs() < 0.05".into()], ..Default::default() };
    forja_runtime::auto::run_with(&root, plan, &root.join("out"), move |app: &mut App| {
        app.add_systems(Last, move |all: Res<Assets<Mesh>>, server: Res<AssetServer>| {
            *w.lock().unwrap() = all.iter().filter(|(id, _)| server.get_path(*id).is_some()).map(|(_, m)| {
                let has = |a: bevy::mesh::MeshVertexAttribute| m.try_contains_attribute(a).unwrap();
                (has(Mesh::ATTRIBUTE_POSITION), has(Mesh::ATTRIBUTE_NORMAL) || has(Mesh::ATTRIBUTE_UV_0), match m.indices() { Some(Indices::U16(i)) => i.len(), _ => 0 })
            }).collect();
        });
    });
    let r: Value = serde_json::from_str(&std::fs::read_to_string(root.join("out/report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{r:#}");
    assert_eq!(*seen.lock().unwrap(), [(true, false, 36)], "points and 12 triangles, nothing else");
}
