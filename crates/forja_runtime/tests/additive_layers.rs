//! Layers that add (`additive` in a layer of the animator, test_scenes/animation `additive`), without a window. A figure
//! that plays "look" with "nod" in a layer that adds stands like one that plays "both", what the two make together worked
//! out in generate.py: the turn of the head, the arm that only the nod moves and the hips that the nod moves away. With
//! the mask ["Neck"] only the head nods. With the layer at weight 0 it stands like one that only looks.
//! `FORJA_FOTOS=folder` saves photos.
use forja_core::{RunPlan, ops, validate::validate};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/animation") }
fn run(name: &str, plan: RunPlan) -> Value {
    let pictures = std::env::var_os("FORJA_FOTOS").map(PathBuf::from);
    let out = pictures.as_ref().map_or_else(|| std::env::temp_dir().join(format!("forja-additive-{name}-{}", std::process::id())), |p| p.join(name));
    std::fs::create_dir_all(&out).unwrap();
    let plan = RunPlan { screenshots: if pictures.is_some() { plan.screenshots } else { vec![] }, screen: [960, 540], ..plan };
    forja_runtime::auto::run(&root(), plan, &out);
    let r = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    if pictures.is_none() { let _ = std::fs::remove_dir_all(&out); }
    r
}

/// How far the box on a bone of one figure is from the same box on another one, each counted from its own figure; the
/// biggest of each pair while the layer adds, then with the layer at weight 0.
const BOT: &str = r#"
fn gap(one, other, bone) {
    let a = world_position(one + "_" + bone); let fa = world_position(one);
    let b = world_position(other + "_" + bone); let fb = world_position(other);
    let x = (a.x - fa.x) - (b.x - fb.x); let y = (a.y - fa.y) - (b.y - fb.y); let z = (a.z - fa.z) - (b.z - fb.z);
    (x * x + y * y + z * z).sqrt()
}
fn most(name, v) { let was = get_var(name); if was == () || v > was { set_var(name, v); } }
fn on_update(dt) {
    let n = (get_var("n") ?? 0) + 1;
    set_var("n", n);
    if n > 20 && n < 90 {
        most("head", gap("layered", "plain", "head"));
        most("hand", gap("layered", "plain", "hand"));
        most("moved", gap("layered", "alone", "head"));
        most("masked_head", gap("masked", "neck", "head"));
        most("masked_hand", gap("masked", "alone", "hand"));
    }
    if n == 90 { set_layer_weight("layered", "nod", 0.0); set_layer_weight("masked", "nod", 0.0); }
    if n > 94 { most("off", gap("layered", "alone", "head")); most("masked_off", gap("masked", "alone", "head")); }
}
"#;

#[test]
fn a_layer_that_adds_puts_its_movement_on_top() {
    let s = ops::load_scene(&root(), "additive").unwrap();
    let issues: Vec<String> = validate(&root(), &s).into_iter().map(|i| format!("{} {}", i.code, i.message)).collect();
    assert!(issues.is_empty(), "{issues:?}");
    let expect = ["get_var(\"head\") < 0.01", "get_var(\"hand\") < 0.01", "get_var(\"moved\") > 0.03", "get_var(\"masked_head\") < 0.01",
        "get_var(\"masked_hand\") < 0.01", "get_var(\"off\") < 0.002", "get_var(\"masked_off\") < 0.002", "get_var(\"n\") >= 150"];
    let r = run("additive", RunPlan { scene: Some("additive".into()), frames: 150, bot: Some(BOT.into()), expect: expect.map(Into::into).to_vec(), screenshots: vec![30, 50, 70], ..Default::default() });
    assert_eq!(r["ok"], true, "{:#}", json!({"errors": r["errors"], "expect": r["expect"], "vars": r["vars"]}));
    assert!(r["errors"].as_array().is_none_or(Vec::is_empty), "{}", r["errors"]);
}
