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
