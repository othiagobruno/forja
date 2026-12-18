//! A IA "ve" o jogo: inspect lista o que esta na tela (objetos e interface com caixa de 0 a 1) e
//! closeups recorta uma foto de perto. Sem placa de video, inspect funciona do mesmo jeito.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

fn run(name: &str, plan: Value) -> Value {
    let root = std::env::temp_dir().join(format!("forja-look-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Ver", "com.teste.ver").unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    ops::upsert(&mut s, &[json!({"id": "cubo", "position": [0, 1, 0], "components": {"mesh": {"shape": "box"}}}),
        json!({"id": "longe", "position": [0, 1, 80], "components": {"mesh": {"shape": "box"}}}),
        json!({"id": "placar", "components": {"text": {"text": "Pontos: 7", "anchor": "top"}}}),
        json!({"id": "pular", "components": {"button": {"label": "Pular", "action": "pular", "anchor": "bottom"}}}),
        json!({"id": "vida", "components": {"bar": {"value": 0.25, "anchor": "top_left"}}})]).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let plan: RunPlan = serde_json::from_value(plan).unwrap();
    forja_runtime::auto::run(&root, plan, &out);
    let r = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    r
}
fn find<'a>(l: &'a Value, id: &str) -> &'a Value { l.as_array().unwrap().iter().find(|o| o["id"] == id).unwrap_or_else(|| panic!("{id} fora de {l:#}")) }
fn xy(v: &Value) -> (f64, f64) { (v[0].as_f64().unwrap(), v[1].as_f64().unwrap()) }

#[test]
fn inspect_lists_what_is_on_screen() {
    let r = run("tela", json!({"frames": 20, "inspect": [20], "closeups": [{"frame": 20, "id": "nada"}]}));
    assert_eq!(r["errors"], json!([]), "{r:#}");
    let l = &r["inspect"][0];
    assert_eq!(l["frame"], 20);
    assert_eq!(l["camera"]["id"], "camera");
    let (x, y) = xy(&find(&l["objects"], "cubo")["center"]);
    assert!((x - 0.5).abs() < 0.05 && y > 0.3 && y < 0.7, "cubo no meio da tela: {x} {y}");
    assert!(l["objects"].as_array().unwrap().iter().all(|o| o["id"] != "longe" && o["id"] != "camera"), "atras da camera nao aparece");
    assert!(l["objects_off_screen"].as_u64().unwrap() >= 1);
    let p = find(&l["ui"], "placar");
    assert_eq!((p["kind"].as_str(), p["text"].as_str()), (Some("text"), Some("Pontos: 7")));
    assert!(xy(&p["center"]).1 < 0.2, "placar em cima");
    let b = find(&l["ui"], "pular");
    assert_eq!((b["kind"].as_str(), b["text"].as_str()), (Some("button"), Some("Pular")));
    assert!(xy(&b["center"]).1 > 0.8, "botao embaixo");
    assert_eq!(find(&l["ui"], "vida")["value"], json!(0.25));
    assert!(r["closeups"][0]["error"].as_str().unwrap().contains("isn't on the screen"), "{:#}", r["closeups"]);
}

/// Tocar no centro que o inspect deu aperta o botao.
#[test]
fn center_of_a_button_is_where_to_tap() {
    let r = run("toque", json!({"frames": 10, "inspect": [10]}));
    let (x, y) = xy(&find(&r["inspect"][0]["ui"], "pular")["center"]);
    let r = run("toque2", json!({"frames": 40, "inputs": [{"do": "touch", "frame": 20, "x": x, "y": y, "frames": 10}],
        "bot": "fn on_update(dt) { if pressed(\"pular\") { set_var(\"apertou\", true); } }", "expect": ["get_var(\"apertou\", false) == true"]}));
    assert_eq!(r["expect"][0]["pass"], true, "{r:#}");
}
