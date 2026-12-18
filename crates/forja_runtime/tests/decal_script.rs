//! add_decal and clear_decals from a script (U5): an image of the project makes a decal with no error; an image that
//! is not in the project, an unknown option or a bad color is an error on the script line.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

fn run(name: &str, script: &str) -> Value {
    let root = std::env::temp_dir().join(format!("forja-decal-script-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Decal", "com.test.decal").unwrap();
    let img = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/light/textures/decals/tire_mark.png");
    std::fs::create_dir_all(root.join("images")).unwrap();
    std::fs::copy(img, root.join("images/mark.png")).unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    ops::upsert(&mut s, &[json!({"id": "maker", "components": {"script": {"path": "scripts/maker.rhai"}}})]).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    ops::write(&root.join("scripts/maker.rhai"), script).unwrap();
    let out = root.join("out");
    forja_runtime::auto::run(&root, RunPlan { frames: 5, ..Default::default() }, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    r
}

#[test]
fn decals_from_a_script() {
    let r = run("ok", r##"fn on_start() {
        add_decal("images/mark.png", 0, 0, 0);
        for i in 0..5 { add_decal("images/mark.png", i, 0, 1, #{size: [1, 2, 3], angle: 45, color: "#ff8800", opacity: 0.5, max: 3}); }
        clear_decals();
    }"##);
    assert_eq!(r["errors"], json!([]), "{r:#}");
    for (name, script, want) in [
        ("missing", r##"fn on_start() { add_decal("images/none.png", 0, 0, 0); }"##, "isn't in the project"),
        ("option", r##"fn on_start() { add_decal("images/mark.png", 0, 0, 0, #{sise: 2}); }"##, "option 'sise' doesn't exist"),
        ("color", r##"fn on_start() { add_decal("images/mark.png", 0, 0, 0, #{color: "red"}); }"##, "invalid color"),
    ] {
        let r = run(name, script);
        assert!(r["errors"].to_string().contains(want), "{name}: {r:#}");
    }
}
