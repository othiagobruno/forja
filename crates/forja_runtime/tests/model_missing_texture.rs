//! A model whose texture file (an image next to it, `images[].uri`) is missing: the game still opens, without that
//! texture, and the run report says which file is missing. Before, the run waited at frame 0 until the 120 s limit.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

/// One triangle with UVs and a material that points to `tri_color.png`, which is not in the project.
fn model() -> Value {
    json!({
        "asset": {"version": "2.0"},
        "buffers": [{"byteLength": 60, "uri": "data:application/octet-stream;base64,AAAAAAAAAAAAAAAAAACAPwAAAAAAAAAAAAAAAAAAgD8AAAAAAAAAAAAAAAAAAIA/AAAAAAAAAAAAAIA/"}],
        "bufferViews": [{"buffer": 0, "byteOffset": 0, "byteLength": 36}, {"buffer": 0, "byteOffset": 36, "byteLength": 24}],
        "accessors": [
            {"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3", "min": [0, 0, 0], "max": [1, 1, 0]},
            {"bufferView": 1, "componentType": 5126, "count": 3, "type": "VEC2"}
        ],
        "images": [{"uri": "tri_color.png"}],
        "textures": [{"source": 0}],
        "materials": [{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}}],
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0, "TEXCOORD_0": 1}, "material": 0}]}],
        "nodes": [{"mesh": 0, "name": "tri"}],
        "scenes": [{"nodes": [0]}],
        "scene": 0
    })
}

#[test]
fn a_missing_texture_does_not_stop_the_game() {
    let root = std::env::temp_dir().join(format!("forja-missing-tex-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Missing texture", "com.test.missingtex").unwrap();
    ops::write(&root.join("models/tri.gltf"), &model().to_string()).unwrap();
    let scene = json!({"objects": [
        {"id": "camera", "position": [0, 1, 5], "components": {"camera": {}}},
        {"id": "tri", "components": {"model": {"path": "models/tri.gltf"}}},
    ]});
    ops::write(&root.join("scenes/main.scene.json"), &scene.to_string()).unwrap();
    // validate finds it before the game runs.
    let s = ops::load_scene(&root, "main").unwrap();
    let issues = forja_core::validate::validate(&root, &s);
    assert!(issues.iter().any(|i| i.code == "model_file_missing" && i.level == "warning" && i.message.contains("models/tri_color.png")), "{issues:?}");
    let plan = RunPlan { frames: 5, expect: vec!["exists(\"tri\")".into()], ..Default::default() };
    let out = root.join("out");
    let t = std::time::Instant::now();
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert!(t.elapsed().as_secs() < 60, "the run must not wait for the missing file: {r:#}");
    assert_eq!(r["frames"], 5, "{r:#}");
    assert_eq!(r["expect"][0]["pass"], true, "the model still appears: {r:#}");
    let errors = r["errors"].to_string();
    assert!(errors.contains("models/tri_color.png") && errors.contains("models/tri.gltf") && !errors.contains(&root.display().to_string()), "{r:#}");
}
