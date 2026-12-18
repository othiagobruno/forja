//! U7 physics on the relief (test_scenes/physics): balls roll down the hill, boxes rest on 22° and 12° ramps without
//! shaking, a ball dropped from 40 m doesn't go through, a car drives up a ramp and stops. Before the contact merge
//! (contacts.rs) a 1 m box on the 22° ramp slid 9.8 m down at up to 3 m/s.
//! Also in the terminal: `forja -p test_scenes/physics run "$(cat test_scenes/physics/proof.json)"`.
use forja_core::{RunPlan, ops};
use serde_json::Value;

fn run(scene_dir: &str, plan_file: &str) -> Value {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes").join(scene_dir);
    let mut plan: RunPlan = serde_json::from_str(&std::fs::read_to_string(root.join(plan_file)).unwrap()).unwrap();
    // Photos are for people (Lara, Thaís); the test only reads the numbers.
    plan.screenshots.clear();
    let scene = plan.scene.clone().unwrap();
    let bad: Vec<_> = forja_core::validate::validate(&root, &ops::load_scene(&root, &scene).unwrap()).into_iter().filter(|i| i.level != "info").collect();
    assert!(bad.is_empty(), "{scene}: {bad:?}");
    let out = std::env::temp_dir().join(format!("forja-prova-{scene}-{}", std::process::id()));
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    r
}

#[test]
fn bodies_rest_and_roll_on_the_relief() {
    let r = run("physics", "proof.json");
    assert_eq!(r["ok"], true, "{:#} {} {:#}", r["expect"], r["vars"], r["errors"]);
}

/// A character hit in the chest falls as a ragdoll (its position follows the pelvis to the floor), gets up where it
/// fell and goes back to its pose; the other one, with a cape in the wind, stays animated.
#[test]
fn ragdoll_falls_from_a_hit_and_gets_up() {
    let r = run("physics", "proof_people.json");
    assert_eq!(r["ok"], true, "{:#} {} {:#}", r["expect"], r["vars"], r["errors"]);
}

/// Ten ragdolls at once: all fall and none goes through the floor.
#[test]
fn ten_ragdolls_rest_on_the_floor() {
    let r = run("physics", "proof_ten.json");
    assert_eq!(r["ok"], true, "{:#} {} {:#}", r["expect"], r["vars"], r["errors"]);
}
