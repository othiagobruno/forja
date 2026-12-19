//! `import` finds modules among the game files: the run below happens in another folder (the test's working folder
//! is the crate, not the project), reading the files the way the phone does (the game files, not the disk path).
//! Before, the module was looked for in the folder the process ran in.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

#[test]
fn import_reads_modules_from_the_game_files() {
    let root = std::env::temp_dir().join(format!("forja-modules-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Modules", "com.test.modules").unwrap();
    // From the project folder, with another module inside it.
    ops::write(&root.join("scripts/car_sound.rhai"), "import \"scripts/mix\" as mix;\nfn start(x) { mix::louder(x) + 1 }\n").unwrap();
    ops::write(&root.join("scripts/mix.rhai"), "fn louder(x) { x * 10 }\n").unwrap();
    // Next to the script that imports it (scripts/helpers.rhai).
    ops::write(&root.join("scripts/helpers.rhai"), "fn twice(x) { x * 2 }\nprivate fn hidden() { 0 }\n").unwrap();
    ops::write(&root.join("scripts/car.rhai"), "import \"scripts/car_sound\" as car_sound;\nimport \"helpers\" as h;\n\
        fn on_start() { set_var(\"n\", car_sound::start(2)); set_var(\"m\", h::twice(5)); }\n\
        fn on_update(dt) { set_var(\"u\", h::twice(get_var(\"m\"))); }\n").unwrap();
    let scene = json!({"objects": [{"id": "car", "components": {"script": {"path": "scripts/car.rhai"}}}]});
    ops::write(&root.join("scenes/main.scene.json"), &scene.to_string()).unwrap();
    // validate finds the same modules: no warning for these calls.
    let s = ops::load_scene(&root, "main").unwrap();
    let issues: Vec<_> = forja_core::validate::validate(&root, &s).into_iter().filter(|i| i.code == "unknown_function" || i.code == "wrong_arity").collect();
    assert!(issues.is_empty(), "{issues:?}");
    assert_ne!(std::env::current_dir().unwrap(), root, "the run happens in another folder");
    let plan = RunPlan { frames: 5, expect: vec!["get_var(\"n\") == 21".into(), "get_var(\"m\") == 10".into(), "get_var(\"u\") == 20".into()], ..Default::default() };
    let out = root.join("out");
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{r:#}");
}

/// Modules that import modules, at any depth: a short name is looked for next to the file that imports it, a
/// full path from the project root, at every level. 3 levels with short names, 4 with full paths and a subfolder.
/// Levels 3 and 4 import inside a function, not at the top: the call into a module carries that module's own path
/// (Rhai sets the source to the module's id, which the resolver gives as the file path), so the next import
/// still looks next to it. auto::run has no DiskRoot: modules come through the game reader (the AssetServer),
/// as in forja_player and on the phone.
#[test]
fn modules_import_modules_at_any_depth() {
    let root = std::env::temp_dir().join(format!("forja-modules-deep-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Modules", "com.test.modules").unwrap();
    let files = [
        ("scripts/main.rhai", "import \"scripts/lib/a\" as a;\nfn on_start() { set_var(\"three\", a::short()); set_var(\"four\", a::full()); }\n"),
        // Level 1: a short name and a full path.
        ("scripts/lib/a.rhai", "import \"b\" as b;\nimport \"scripts/lib/b_full\" as bf;\nfn short() { 1 + b::f() }\nfn full() { 1 + bf::f() }\n"),
        // Level 2.
        ("scripts/lib/b.rhai", "import \"c\" as c;\nfn f() { 10 + c::f() }\n"),
        ("scripts/lib/b_full.rhai", "import \"scripts/lib/c_full\" as c;\nfn f() { 10 + c::f() }\n"),
        // Level 3: the short-name chain ends here; the other goes into a subfolder, importing inside the function.
        ("scripts/lib/c.rhai", "fn f() { 100 }\n"),
        ("scripts/lib/c_full.rhai", "fn f() {\n    import \"deep/d\" as d;\n    100 + d::f()\n}\n"),
        // Level 4, in scripts/lib/deep/: its own short name looks next to it, also inside a function.
        ("scripts/lib/deep/d.rhai", "fn f() { import \"e\" as e; 1000 + e::f() }\n"),
        ("scripts/lib/deep/e.rhai", "fn f() { 10000 }\n"),
    ];
    for (p, t) in files { ops::write(&root.join(p), t).unwrap(); }
    let scene = json!({"objects": [{"id": "game", "components": {"script": {"path": "scripts/main.rhai"}}}]});
    ops::write(&root.join("scenes/main.scene.json"), &scene.to_string()).unwrap();
    let s = ops::load_scene(&root, "main").unwrap();
    let issues: Vec<_> = forja_core::validate::validate(&root, &s).into_iter().filter(|i| i.code == "unknown_function" || i.code == "wrong_arity" || i.code.contains("script")).collect();
    assert!(issues.is_empty(), "{issues:?}");
    let plan = RunPlan { frames: 5, expect: vec!["get_var(\"three\") == 111".into(), "get_var(\"four\") == 11111".into()], ..Default::default() };
    let out = root.join("out");
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{r:#}");
}
