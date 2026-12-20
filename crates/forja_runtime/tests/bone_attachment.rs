//! Things held by bones (`bone_attachment`, test_scenes/animation `held`): a hat on the head and a stick in the hand of a
//! figure that waves, and a cap on one that walks, without a window. The math is in the tests of `src/bone_attachment.rs`.
//! `FORJA_FOTOS=folder` saves photos.
use forja_core::{RunPlan, ops, validate::validate};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/animation") }
fn run(name: &str, plan: RunPlan) -> Value {
    let pictures = std::env::var_os("FORJA_FOTOS").map(PathBuf::from);
    let out = pictures.as_ref().map_or_else(|| std::env::temp_dir().join(format!("forja-held-{name}-{}", std::process::id())), |p| p.join(name));
    std::fs::create_dir_all(&out).unwrap();
    let plan = RunPlan { screenshots: if pictures.is_some() { plan.screenshots } else { vec![] }, screen: [960, 540], ..plan };
    forja_runtime::auto::run(&root(), plan, &out);
    let r = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    if pictures.is_none() { let _ = std::fs::remove_dir_all(&out); }
    r
}

#[test]
fn a_hat_and_a_stick_follow_the_bones() {
    let s = ops::load_scene(&root(), "held").unwrap();
    let issues: Vec<String> = validate(&root(), &s).into_iter().map(|i| format!("{} {}", i.code, i.message)).collect();
    assert!(issues.is_empty(), "{issues:?}");
    // The lowest and the highest the stick went while the arm waves, and the farthest the hat went from the head.
    let bot = "fn on_update(dt) { let y = world_position(\"stick\").y; \
        if y < (get_var(\"low\") ?? 9.0) { set_var(\"low\", y); } if y > (get_var(\"high\") ?? -9.0) { set_var(\"high\", y); } }";
    let expect = ["get_var(\"high\") - get_var(\"low\") > 0.1", "(world_position(\"hat\").y - 1.81).abs() < 0.08", "(world_position(\"hat\").x + 0.6).abs() < 0.08",
        "(world_position(\"cap\").y - 1.8).abs() < 0.1", "(world_position(\"cap\").x - 0.6).abs() < 0.15"];
    let r = run("held", RunPlan { scene: Some("held".into()), frames: 120, bot: Some(bot.into()), expect: expect.map(Into::into).to_vec(), screenshots: vec![20, 45, 70, 95], ..Default::default() });
    assert_eq!(r["ok"], true, "{:#}", json!({"errors": r["errors"], "expect": r["expect"], "vars": r["vars"]}));
    assert!(r["errors"].as_array().is_none_or(Vec::is_empty), "{}", r["errors"]);
}

/// A wrong bone and a missing model show up in Problems, and the wrong bone in the errors of the game.
#[test]
fn a_wrong_bone_says_so() {
    let mut s = ops::load_scene(&root(), "held").unwrap();
    let edit = json!([{"id": "hat", "parent": "waves", "components": {"bone_attachment": {"bone": "Hed"}}},
        {"id": "loose", "components": {"bone_attachment": {"bone": "Head"}}}]);
    ops::upsert(&mut s, edit.as_array().unwrap()).unwrap();
    let found: Vec<(&str, String)> = validate(&root(), &s).into_iter().map(|i| (i.code, i.object)).collect();
    let count = |code: &str, id: &str| found.iter().filter(|f| f.0 == code && f.1 == id).count();
    assert_eq!((count("unknown_bone", "hat"), count("bone_attachment_without_model", "loose")), (1, 1), "{found:?}");

    // The model of the figure is swapped for one without hands: the hat goes to the new head, whose bone is 1 m up, and
    // the stick says what is missing.
    let bot = "fn on_update(dt) { if get_var(\"n\") == () { set_var(\"n\", 1); set_model(\"waves\", \"models/strands.glb\"); } }";
    let r = run("swapped", RunPlan { scene: Some("held".into()), frames: 40, bot: Some(bot.into()), expect: vec!["(world_position(\"hat\").y - 1.28).abs() < 0.08".into()], ..Default::default() });
    let errors = r["errors"].to_string();
    assert!(errors.contains("hand: the model of the parent has no bone 'RightHand' to follow") && !errors.contains("hat:"), "{errors}");
    assert_eq!(r["expect"][0]["pass"], true, "{}", r["expect"]);
}
