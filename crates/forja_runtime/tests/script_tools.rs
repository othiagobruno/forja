//! Raios, temporizadores e movimento suave vistos pelos scripts, sem janela.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

/// `script` e o arquivo inteiro do objeto "juiz". Devolve o relatorio.
fn run(name: &str, frames: u32, objects: Value, script: &str, expect: &[&str]) -> Value {
    let root = std::env::temp_dir().join(format!("forja-ferramentas-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Ferramentas", "com.teste.ferramentas").unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    ops::upsert(&mut s, objects.as_array().unwrap()).unwrap();
    ops::upsert(&mut s, &[json!({"id": "juiz", "position": [0, 50, 0], "components": {"script": {"path": "scripts/j.rhai"}}})]).unwrap();
    ops::write(&root.join("scripts/j.rhai"), script).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    let bad: Vec<_> = forja_core::validate::validate(&root, &s).into_iter().filter(|i| i.level == "error").collect();
    assert!(bad.is_empty(), "{bad:?}");
    let out = root.join("out");
    forja_runtime::auto::run(&root, RunPlan { frames, expect: expect.iter().map(|s| s.to_string()).collect(), track: vec!["a".into()], ..Default::default() }, &out);
    let r = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    r
}
fn play(name: &str, frames: u32, objects: Value, script: &str, expect: &[&str]) {
    let r = run(name, frames, objects, script, expect);
    assert_eq!(r["ok"], true, "{name}: {r:#}");
}
fn cube(id: &str, p: [f32; 3], body: &str) -> Value {
    json!({"id": id, "position": p, "components": {"mesh": {"shape": "box"}, "collider": {}, "rigidbody": {"kind": body}}})
}

#[test]
fn raycast_hits_what_is_ahead() {
    let mut sensor = cube("zona", [0.0, 20.0, -2.0], "static");
    sensor["components"]["collider"]["sensor"] = json!(true);
    let mut kid = cube("filho", [0.0, 0.0, -1.0], "static");
    kid["parent"] = json!("a");
    kid["components"].as_object_mut().unwrap().remove("rigidbody");
    let r = [("bate", "raycast(\"a\", 0, 0, -1, 50)"), ("curto", "raycast(\"a\", 0, 0, -1, 3)"), ("ponto", "raycast_from(5, 20, 0, 0, 0, -3, 50)")];
    let set: String = r.iter().map(|(k, e)| format!("set_var(\"{k}\", {e});")).collect();
    play("raio", 10, json!([cube("a", [0.0, 20.0, 0.0], "static"), kid, sensor, cube("muro", [0.0, 20.0, -10.0], "static"), cube("alvo", [0.0, 20.0, -20.0], "static"), cube("livre", [8.0, 20.0, 0.0], "static")]),
        &format!("fn on_update(dt) {{ if time() > 0.1 {{ {set} set_var(\"perto\", nearby(\"a\", 9)); set_var(\"mundo\", world_position(\"filho\")); }} }}"),
        &["get_var(\"bate\").hit && get_var(\"bate\").id == \"muro\"", "(get_var(\"bate\").distance - 9.5).abs() < 0.01", "(get_var(\"bate\").z + 9.5).abs() < 0.01 && get_var(\"bate\").normal.z > 0.99",
            "!get_var(\"curto\").hit && get_var(\"curto\").id == \"\"", "!get_var(\"ponto\").hit",
            "sees(\"a\", \"muro\") && !sees(\"a\", \"alvo\") && sees(\"a\", \"livre\")",
            "get_var(\"perto\")[0] == \"filho\" && get_var(\"perto\")[1] == \"zona\" && get_var(\"perto\")[2] == \"livre\" && get_var(\"perto\").len() == 3",
            "(get_var(\"mundo\").y - 20.0).abs() < 0.01 && (distance(\"filho\", \"muro\") - 9.0).abs() < 0.01"]);
}
#[test]
fn look_at_points_forward() {
    play("olhar", 5, json!([cube("a", [0.0, 20.0, 0.0], "static")]), "fn on_start() { look_at(\"a\", 10, 20, 0); }",
        &["forward(\"a\").x > 0.999", "(rotation(\"a\").y + 90.0).abs() < 0.1"]);
}
#[test]
fn timers_fire_on_time() {
    play("tempo", 180, json!([cube("a", [0.0, 20.0, 0.0], "static")]), r#"
        fn on_start() { this.n = 0; after(1, "uma"); after(0.5, "outra"); after(2, "nunca"); every(0.25, "bate"); }
        fn on_update(dt) { every(0.25, "bate"); if time() > 1.5 { cancel("nunca"); } if time() > 2.1 { cancel("bate"); } }
        fn uma() { set_var("uma", time()); }
        fn outra() { set_var("outra", time()); destroy("a"); }
        fn nunca() { set_var("nunca", true); }
        fn bate() { this.n += 1; set_var("n", this.n); }"#,
        &["(get_var(\"uma\") - 1.0).abs() < 0.04", "(get_var(\"outra\") - 0.5).abs() < 0.04", "!exists(\"a\")", "get_var(\"nunca\") == ()", "get_var(\"n\") == 8"]);
}
#[test]
fn wrong_names_are_explained() {
    for (name, code, text) in [("funcao", "after(1, \"nada\")", "has no function 'nada'"), ("this", "conta(); } fn conta() { this.n = 1", "this.my_function()"), ("curva", "move_to(this.id, 0, 0, 0, 1, \"lenta\")", "use linear, smooth")] {
        let r = run(name, 5, json!([]), &format!("fn on_start() {{ {code}; }}"), &[]);
        assert!(r["ok"] == false && r.to_string().contains(text), "{r:#}");
    }
}
#[test]
fn moves_turns_and_grows() {
    play("suave", 120, json!([{"id": "a", "position": [0, 20, 0], "components": {"mesh": {"shape": "box"}, "collider": {}}}, {"id": "b", "position": [5, 20, 0], "components": {"mesh": {"shape": "box"}}}]), r#"
        fn on_start() { move_to("a", 4, 20, 0, 1); rotate_to("a", 0, 90, 0, 1); scale_to("a", 2, 2, 2, 1, "back"); move_to("b", 5, 30, 0, 1, "linear"); after(0.5, "meio"); }
        fn on_update(dt) { if time() > 1.2 { set_var("topo", raycast_from(4, 25, 0, 0, -1, 0, 10)); } }
        fn meio() { set_var("meio", position("a").x); stop("b"); set_var("parou", position("b").y); }"#,
        &["(get_var(\"meio\") - 2.0).abs() < 0.2", "(position(\"a\").x - 4.0).abs() < 0.001", "(rotation(\"a\").y - 90.0).abs() < 0.1", "(position(\"b\").y - get_var(\"parou\")).abs() < 0.2", "(get_var(\"topo\").y - 21.0).abs() < 0.02"]);
}
/// Plataforma cinematica carrega quem esta em cima, sobe sem atravessar e para no lugar certo.
#[test]
fn platform_carries_bodies() {
    let mut lift = cube("a", [0.0, 5.0, 0.0], "kinematic");
    lift["scale"] = json!([4, 0.5, 4]);
    play("elevador", 240, json!([lift, cube("caixa", [0.0, 5.76, 0.0], "dynamic")]), "fn on_start() { move_to(\"a\", 0, 9, 0, 2); }",
        &["(position(\"a\").y - 9.0).abs() < 0.001", "(position(\"caixa\").y - 9.75).abs() < 0.05", "velocity(\"a\").y == 0.0"]);
}
/// Corpo dinamico vai ate o ponto, mas um muro no caminho segura.
#[test]
fn dynamic_body_respects_walls() {
    let mut wall = cube("muro", [5.0, 20.0, 0.0], "static");
    wall["scale"] = json!([1, 10, 10]);
    play("muro", 180, json!([cube("a", [0.0, 20.0, 0.0], "dynamic"), wall, cube("b", [0.0, 30.0, 0.0], "dynamic")]),
        "fn on_start() { move_to(\"a\", 10, 20, 0, 2.5); move_to(\"b\", 10, 30, 0, 2.5); } fn on_update(dt) { if time() > 2.4 && time() < 2.45 { set_var(\"a\", position(\"a\")); set_var(\"b\", position(\"b\")); } }",
        &["get_var(\"a\").x < 4.2", "get_var(\"b\").x > 9.7 && (get_var(\"b\").y - 30.0).abs() < 0.1"]);
}

/// Objeto sem script nem corpo tambem obedece, mesmo com quem esta em cima ja parado. Apagar de novo nao e erro.
#[test]
fn destroy_takes_a_plain_object_away() {
    let floor = json!({"id": "piso", "position": [30, 0, 0], "components": {"mesh": {"shape": "box", "size": [4, 1, 4]}, "collider": {}}});
    play("apaga", 360, json!([floor, cube("a", [30.0, 1.1, 0.0], "dynamic")]),
        "fn on_start() { after(5.0, \"tira\"); } fn tira() { set_var(\"antes\", position(\"a\").y); destroy(\"piso\"); destroy(\"piso\"); }",
        &["get_var(\"antes\") > 0.9", "!exists(\"piso\")", "position(\"a\").y < 0.5"]);
}
/// Nome que nunca existiu e erro de digitacao: precisa aparecer.
#[test]
fn destroy_of_an_unknown_name_is_an_error() {
    let r = run("apaga-errado", 10, json!([]), "fn on_start() { destroy(\"pisoo\"); }", &[]);
    assert!(r["errors"][0].as_str().is_some_and(|e| e.contains("'pisoo' isn't in the scene")), "{:#}", r["errors"]);
}
/// `nearby` looks again only at what moved since the last question. What the game moves by itself, what is inside of something that
/// moves, who changes parent, who comes back and who is new are found just the same: `distance` reads each object when it is asked.
#[test]
fn nearby_follows_everything_that_moves() {
    let thing = |id: &str, p: [f32; 3], parent: &str| { let mut o = json!({"id": id, "position": p, "tags": ["thing"], "components": {"mesh": {"shape": "box"}}}); if !parent.is_empty() { o["parent"] = json!(parent); } o };
    let mut all: Vec<Value> = (0..8).map(|i| thing(&format!("w{i}"), [i as f32 * 3.0 - 12.0, 20.0, 0.0], "")).collect();
    all.extend([thing("a", [0.0, 20.0, 0.0], ""), thing("arm", [4.0, 20.0, 0.0], ""), thing("hand", [5.0, 0.0, 0.0], "arm"), thing("finger", [1.0, 0.0, 0.0], "hand"), thing("still", [0.0, 25.0, 0.0], "")]);
    all.extend([thing("cart", [30.0, 20.0, 0.0], ""), thing("loose", [2.0, 20.0, 2.0], "")]);
    let mut fall = cube("fall", [1.0, 27.0, 1.0], "dynamic");
    fall["tags"] = json!(["thing"]);
    all.push(fall);
    for id in ["mold", "ball"] { let mut o = thing(id, [0.0, 0.0, 0.0], ""); o["active"] = json!(false); all.push(o); }
    play("perto", 240, json!(all), r#"
        fn on_start() {
            this.n = 0; this.checks = 0; this.wrong = ""; this.sizes = [];
            for i in 0..8 { move_to("w" + i, 12 - i * 3, 20, i, 0.5 + i * 0.4, "linear"); }
            rotate_to("arm", 0, 180, 0, 3); move_to("cart", 0, 20, 3, 2.5);
        }
        fn on_update(dt) {
            this.n += 1;
            let got = nearby("a", 6);
            if this.n == 20 { attach("loose", "cart"); }
            if this.n == 130 { detach("loose"); }
            if this.n == 25 { this.made = create("mold", 1, 20, 1); }
            if this.n == 70 { destroy(this.made); }
            if this.n % 40 == 10 { this.kept = take("ball", 2, 20, 0); }
            if this.n % 40 == 30 { give_back(this.kept); }
            if this.n % 9 != 0 { return; }
            this.checks += 1;
            if !this.sizes.contains(got.len()) { this.sizes.push(got.len()); }
            for id in find_tag("thing") { if id != "a" && (distance("a", id) <= 6.0) != got.contains(id) { this.wrong += `${this.n}:${id} `; } }
            set_var("checks", this.checks); set_var("wrong", this.wrong); set_var("sizes", this.sizes.len());
        }"#, &["get_var(\"checks\") == 26", "get_var(\"wrong\") == \"\"", "get_var(\"sizes\") >= 4"]);
}

/// set_max_fps is kept and told back, a number that makes no sense is refused, and the steps stay 60 per second.
#[test]
fn frames_per_second_asked_by_the_game() {
    let script = "fn on_start() { set_var(\"own\", max_fps()); set_max_fps(30); set_var(\"asked\", max_fps()); this.n = 0; }\nfn on_update(dt) { this.n += 1; set_var(\"dt\", dt); if this.n == 5 { set_max_fps(5); } }";
    let r = run("fps", 60, json!([]), script, &["get_var(\"own\") == 0 && get_var(\"asked\") == 30 && max_fps() == 30", "(fps() - 60.0).abs() < 1.0", "(get_var(\"dt\") - 1.0 / 60.0).abs() < 0.0001"]);
    assert!(r["expect"].as_array().unwrap().iter().all(|e| e["pass"] == true), "{r:#}");
    assert!(r["errors"].to_string().contains("set_max_fps: 5 is out of range"), "{r:#}");
}

/// screen_size().safe = [left, top, right, bottom] in points: the same area the anchors use. A wide phone lying down keeps the
/// two sides and the bottom free; a tablet keeps nothing.
#[test]
fn the_free_area_of_the_screen() {
    let root = std::env::temp_dir().join(format!("forja-safe-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Safe", "com.test.safe").unwrap();
    for (screen, want) in [([844, 390], [54, 0, 54, 20]), ([780, 1688], [0, 54, 0, 30]), ([1024, 768], [0, 0, 0, 0])] {
        let near = (0..4).map(|i| format!("(screen_size().safe[{i}] - {}.0).abs() < 0.01", want[i])).collect();
        let out = root.join(format!("out{}", screen[0]));
        forja_runtime::auto::run(&root, RunPlan { frames: 3, screen, expect: near, ..Default::default() }, &out);
        let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        assert_eq!(r["ok"], true, "{screen:?}: {r:#}");
    }
    let _ = std::fs::remove_dir_all(&root);
}
