//! Mapa de blocos jogando de verdade: andar sem enganchar, parar na parede, quebrar e pintar blocos.
//! `FORJA_FOTOS=pasta` tambem grava fotos.
use forja_core::{LiveEdit, RunPlan, ops, validate::{Issue, validate}};
use serde_json::{Value, json};

fn run(name: &str, objects: Value, script: &str, mut plan: RunPlan) -> (Value, Vec<Issue>) {
    let root = std::env::temp_dir().join(format!("forja-blocos-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Blocos", "com.teste.blocos").unwrap();
    std::fs::create_dir_all(root.join("images")).unwrap();
    for (f, n) in [("tilemap.png", "blocos.png"), ("character.png", "boneco.png")] { std::fs::copy(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(f), root.join("images").join(n)).unwrap(); }
    let mut s = ops::load_scene(&root, "main").unwrap();
    ops::remove(&mut s, &["ground".into()]).unwrap();
    ops::upsert(&mut s, objects.as_array().unwrap()).unwrap();
    ops::write(&root.join("scripts/j.rhai"), script).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    let issues = validate(&root, &s);
    let out = std::env::var_os("FORJA_FOTOS").map_or(root.join("out"), |p| std::path::PathBuf::from(p).join(name));
    if std::env::var_os("FORJA_FOTOS").is_none() { plan.screenshots.clear(); }
    std::fs::create_dir_all(&out).unwrap();
    forja_runtime::auto::run(&root, plan, &out);
    let report = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    (report, issues)
}
fn ok(r: &Value) { assert_eq!(r["ok"], true, "{r:#}"); }
/// Mapa com o canto de cima em x = 0, y = 0, e um jogador 2D.
fn scene(map: Value, shape: &str, at: [f32; 3]) -> Value {
    json!([{"id": "camera", "position": [8, -3, 10], "rotation": [0, 0, 0], "components": {"camera": {"orthographic": 10}}},
        {"id": "map", "components": {"tilemap": {"image": "images/blocos.png", "columns": 4, "rows": 2, "map": map, "solid_tiles": "0123"}}},
        {"id": "p", "position": at, "components": {"sprite": {"image": "images/boneco.png", "columns": 4, "rows": 2, "pixel_art": true, "width": 1.2, "height": 1.2},
            "collider": {"shape": shape, "size": [0.7, 1.0, 0.7], "friction": 0.0}, "rigidbody": {"kind": "dynamic", "lock_2d": true, "lock_rotation": true}, "script": {"path": "scripts/j.rhai"}}}])
}
/// Anda para a direita e guarda a menor velocidade e o maior pulinho depois de embalar.
const WALK: &str = r#"
fn on_update(dt) {
    let v = velocity(this.id);
    if time() > 0.6 {
        if v.x < get_var("slow", 99.0) { set_var("slow", v.x); }
        let y = position(this.id).y;
        if y > get_var("top", -99.0) { set_var("top", y); }
        if y < get_var("low", 99.0) { set_var("low", y); }
    }
    impulse(this.id, 6.0 - v.x, 0, 0);
}"#;

#[test]
fn walks_over_every_seam_without_catching() {
    for shape in ["box", "capsule", "sphere"] {
        let floor = "01".repeat(60);
        let mut rows = vec![".".repeat(120); 4];
        rows.extend([floor, "1".repeat(120)]);
        let (r, i) = run(&format!("anda-{shape}"), scene(json!(rows), shape, [1.5, -3.4, 0.0]), WALK,
            RunPlan { frames: 600, expect: vec!["get_var(\"slow\") > 5.7".into(), "get_var(\"top\") - get_var(\"low\") < 0.03".into(), "position(\"p\").x > 58".into(), "grounded(\"p\")".into()], ..Default::default() });
        ok(&r);
        assert!(i.iter().all(|i| i.level != "error"), "{i:?}");
    }
}
#[test]
fn walls_hold_and_decoration_does_not() {
    // O 4 e a nuvem, que nao bloqueia; a coluna de 2 e a parede.
    let map = json!(["..........2.....", "..........2.....", "....4.....2..5..", "....4.....2.7...", "0000000000000000", "1111111111111111"]);
    let (r, _) = run("parede", scene(map, "box", [1.5, -3.4, 0.0]), WALK, RunPlan { frames: 240, screenshots: vec![60], screen: [960, 600],
        expect: vec!["position(\"p\").x > 9.5 && position(\"p\").x < 9.7".into(), "position(\"p\").y > -3.6".into()], ..Default::default() });
    ok(&r);
}
#[test]
fn jumps_along_a_wall_and_lands_on_the_ledge() {
    let map = json!(["................", "................", "................", "......222222....", "......2.........", "0000000000000000"]);
    let s = r#"fn on_update(dt) { let v = velocity("p"); impulse("p", 5.0 - v.x, 0, 0); if grounded("p") && position("p").x > 5.0 && position("p").x < 6.0 { set_velocity("p", 5, 9, 0); } if position("p").x > 9 { set_velocity("p", 0, v.y, 0); } }"#;
    let (r, _) = run("pula", scene(map, "box", [2.5, -4.4, 0.0]), s, RunPlan { track: vec!["p".into()], frames: 200, expect: vec!["position(\"p\").y > -2.6 && position(\"p\").y < -2.4".into(), "position(\"p\").x > 8.5".into()], ..Default::default() });
    ok(&r);
}
#[test]
fn script_reads_breaks_and_builds_blocks() {
    let map = json!(["......", "......", "2..3..", "000000"]);
    let s = r#"fn on_start() {
        let c = tile_at("map", 3.5, -2.5);
        set_var("lido", [c.column, c.row, c.tile, tile("map", 1, 0), tile("map", 0, 2), tile("map", 99, 99)]);
        let m = tile_center("map", 3, 2); set_var("centro", [m.x, m.y]);
        after(1.2, "quebra");
    }
    fn quebra() { set_tile("map", 1, 3, -1); set_tile("map", 4, 2, 2); set_var("novo", tile("map", 4, 2)); set_var("buraco", tile("map", 1, 3)); }"#;
    let (r, _) = run("quebra", scene(map, "box", [1.5, -2.4, 0.0]), s, RunPlan { frames: 130, expect: vec!["position(\"p\").y < -4".into(), "raycast_from(4.5, 2, 0, 0, -1, 0, 9).y > -2.1".into()], ..Default::default() });
    ok(&r);
    assert_eq!((&r["vars"]["lido"], &r["vars"]["novo"], &r["vars"]["buraco"]), (&json!([3, 2, 3, -1, 2, -1]), &json!(2), &json!(-1)));
    assert_eq!(r["vars"]["centro"], json!([3.5, -2.5]));
    let (r, _) = run("fora", scene(json!(["0000"]), "box", [1.5, 1.0, 0.0]), "fn on_start() { set_tile(\"map\", 0, 0, 8); }", RunPlan { frames: 5, ..Default::default() });
    assert!(r["errors"].to_string().contains("the image has 0 to 7"), "{r:#}");
}
#[test]
fn painting_while_the_game_runs() {
    // O editor apaga o chao embaixo do jogador: ele cai, e o mapa continua o mesmo objeto.
    let edit = LiveEdit { frame: 60, upsert: vec![json!({"id": "map", "components": {"tilemap": {"map": ["....", "....", "....", "0..0"]}}})], remove: vec![] };
    let (r, _) = run("pinta", scene(json!(["....", "....", "....", "0000"]), "box", [1.5, -2.4, 0.0]), "fn on_update(dt) { if time() > 0.9 && time() < 1.0 { set_var(\"antes\", position(\"p\").y); } }",
        RunPlan { track: vec!["p".into()], frames: 120, edits: vec![edit], expect: vec!["get_var(\"antes\") > -2.6".into(), "position(\"p\").y < -4".into(), "tile(\"map\", 1, 3) == -1".into()], ..Default::default() });
    ok(&r);
}
#[test]
fn wrong_map_explains_the_fix() {
    let (_, i) = run("errado", scene(json!(["00#9", "0"]), "box", [0.0; 3]), "", RunPlan { frames: 2, ..Default::default() });
    let e = i.iter().find(|i| i.code == "tilemap_letter").unwrap();
    assert!(e.message.contains("'#', '9'") && e.fix.contains("'0' to '7'"), "{e:?}");
}
/// 200 x 50 blocos, quase todos cheios, com o jogador andando. Mede a simulacao, sem placa de video.
#[test]
fn big_map_is_light() {
    let rows: Vec<String> = (0..50).map(|y| (0..200).map(|x| if y < 6 { '.' } else if y == 6 { '0' } else if (x * 7 + y * 3) % 13 == 0 { '.' } else { '1' }).collect()).collect();
    let (r, _) = run("grande", scene(json!(rows), "capsule", [1.5, -5.4, 0.0]), WALK, RunPlan { frames: 1200, screenshots: vec![30], screen: [960, 600], expect: vec!["get_var(\"slow\") > 5.7".into()], ..Default::default() });
    ok(&r);
    println!("mapa 200 x 50: {}", r["timing"]);
}
