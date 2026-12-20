//! Bones that sway by themselves (`spring_bones`): the neutral scene `test_scenes/animation` `springs`, in `forja run`,
//! without a window. The numbers of the movement are in the tests of `src/springs.rs`. `FORJA_FOTOS=folder` saves photos.
use forja_core::{RunPlan, ops, validate::validate};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/animation") }
fn run(root: &Path, name: &str, plan: RunPlan) -> Value {
    let pictures = std::env::var_os("FORJA_FOTOS").map(PathBuf::from);
    let out = pictures.as_ref().map_or_else(|| std::env::temp_dir().join(format!("forja-springs-{name}-{}", std::process::id())), |p| p.join(name));
    std::fs::create_dir_all(&out).unwrap();
    let plan = RunPlan { screenshots: if pictures.is_some() { plan.screenshots } else { vec![] }, screen: [960, 540], ..plan };
    forja_runtime::auto::run(root, plan, &out);
    let r = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    if pictures.is_none() { let _ = std::fs::remove_dir_all(&out); }
    r
}

#[test]
fn heads_and_an_antenna_sway() {
    let s = ops::load_scene(&root(), "springs").unwrap();
    let issues: Vec<String> = validate(&root(), &s).into_iter().map(|i| format!("{} {}", i.code, i.message)).collect();
    assert!(issues.is_empty(), "{issues:?}");
    let r = run(&root(), "springs", RunPlan { scene: Some("springs".into()), frames: 420, screenshots: vec![30, 66, 100, 130, 200, 330, 364, 372], ..Default::default() });
    assert_eq!(r["ok"], true, "{r:#}");
    assert!(r["errors"].as_array().is_none_or(Vec::is_empty), "{}", r["errors"]);
    // Three heads of 12 bones and an antenna of 3.
    let t = &r["timing"]["spring_bones"];
    assert!(t["bones"].as_f64().is_some_and(|n| (34.0..=39.0).contains(&n)), "{t}");
    eprintln!("springs (debug): {} bones, {} ms per frame", t["bones"], t["ms_avg"]);
}

/// Wrong names and values show up in Problems and in the errors of the script, with what to use.
#[test]
fn wrong_names_say_what_to_use() {
    let mut s = ops::load_scene(&root(), "springs").unwrap();
    let edit = json!([{"id": "still", "components": {"spring_bones": {"chains": [{"bone": "Tail9", "stiffness": 1.5, "max_angle": 200}], "colliders": [{"bone": "Head", "to_bone": "Neck", "radius": 0}]}}},
        {"id": "nothing", "components": {"spring_bones": {"chains": [{"bone": "Tail1"}]}}}]);
    ops::upsert(&mut s, edit.as_array().unwrap()).unwrap();
    let found: Vec<(&str, String)> = validate(&root(), &s).into_iter().map(|i| (i.code, i.object)).collect();
    let count = |code: &str, id: &str| found.iter().filter(|f| f.0 == code && f.1 == id).count();
    assert_eq!((count("unknown_bone", "still"), count("spring_value", "still"), count("spring_without_model", "nothing")), (2, 3, 1), "{found:?}");

    let bot = "fn on_start() { set_spring(\"still\", \"Nose\", #{stiffness: 0.2}); set_spring(\"camera\", \"*\", #{wind: 1}); }";
    let r = run(&root(), "wrong", RunPlan { scene: Some("springs".into()), frames: 20, bot: Some(bot.into()), ..Default::default() });
    let errors = r["errors"].to_string();
    assert!(errors.contains("no chain that starts at") && errors.contains("Use: Tail1, LeftStrand1, RightStrand1, Tail4") && errors.contains("has no spring_bones component"), "{errors}");
}
