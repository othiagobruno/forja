//! Tween e linha do tempo no `forja run`, conferidos com `expect`, e o custo de mil tweens juntos.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

fn run(name: &str, frames: u32, objects: Value, files: &[(&str, &str)], expect: &[&str]) -> Value {
    let root = std::env::temp_dir().join(format!("forja-tween-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Tween", "com.teste.tween").unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    ops::upsert(&mut s, objects.as_array().unwrap()).unwrap();
    for (p, src) in files { ops::write(&root.join(p), src).unwrap(); }
    ops::save_scene(&root, "main", &s).unwrap();
    let bad: Vec<_> = forja_core::validate::validate(&root, &s).into_iter().filter(|i| i.level == "error").collect();
    assert!(bad.is_empty(), "{bad:?}");
    let out = root.join("out");
    forja_runtime::auto::run(&root, RunPlan { frames, expect: expect.iter().map(|s| s.to_string()).collect(), ..Default::default() }, &out);
    let r = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    r
}
fn script(id: &str, path: &str, extra: Value) -> Value {
    let mut o = json!({"id": id, "components": {"mesh": {"shape": "box", "color": "#ff0000"}, "script": {"path": path}}});
    if let Value::Object(m) = extra { for (k, v) in m { o["components"][k] = v; } }
    o
}

/// Cor, luz, atraso, repeticao, vai e volta, sequencia com paralelo, linha do tempo, stop e set_color.
#[test]
fn tweens_e_linha_do_tempo_no_run() {
    const FIM: &str = "fn on_tween_end(n) { set_var(this.id + \"_\" + n, time()); }\nfn on_timeline_end() { set_var(this.id + \"_linha\", time()); }\n";
    let juiz = r##"
        fn on_start() {
            color_to("caixa", "#0000ff", 1.0, "linear");
            light_to("luz", 5000, 0.5, "out");
            tween("moeda", "position", [4, 0, 0], 0.5, #{curve: "linear", delay: 0.5, repeat: 2, yoyo: true, name: "vai"});
            sequence("bloco", [#{field: "scale", to: 2, secs: 0.5, curve: "back"}, #{wait: 0.5},
                [#{field: "position", to: [0, 3, 0], secs: 0.5}, #{field: "alpha", to: 0.0, secs: 0.5, curve: "linear"}]]);
            move_to("parada", 10, 0, 0, 2.0, "linear");
            color_to("tinta", "#0000ff", 2.0);
        }
        fn on_update(dt) {
            if this.meio == () && time() >= 0.5 { this.meio = 1; set_var("cor_meio", color("caixa")); set_var("luz_meio", intensity("luz")); set_set(); }
            if this.parou == () && time() >= 1.0 { this.parou = 1; stop("parada"); set_color("tinta", "#00ff00"); set_var("ocupada", tweening("moeda")); }
        }
        fn set_set() { set_var("bloco_meio", alpha("bloco")); }
    "##;
    let timeline = json!({"timeline": {"tracks": [
        {"field": "position", "keys": [{"time": 0, "value": [0, 0, 0]}, {"time": 1, "value": [0, 10, 0], "curve": "linear"}]},
        {"field": "rotation", "keys": [{"time": 0, "value": [0, 0, 0]}, {"time": 1, "value": [0, 450, 0], "curve": "linear"}]},
        {"field": "color", "keys": [{"time": 0, "value": "#000000"}, {"time": 0.5, "value": "#ffffff"}]},
    ]}});
    let r = run("valores", 180, json!([
        {"id": "juiz", "components": {"script": {"path": "scripts/juiz.rhai"}}},
        {"id": "caixa", "components": {"mesh": {"shape": "box", "color": "#ff0000"}}},
        {"id": "luz", "components": {"light": {"kind": "point", "intensity": 1000}}},
        script("moeda", "scripts/fim.rhai", json!({})),
        script("bloco", "scripts/fim.rhai", json!({})),
        script("voo", "scripts/fim.rhai", timeline),
        {"id": "parada", "components": {"mesh": {"shape": "box"}}},
        {"id": "tinta", "components": {"mesh": {"shape": "box", "color": "#ff0000"}}},
    ]), &[("scripts/juiz.rhai", juiz), ("scripts/fim.rhai", FIM)], &[
        r##"color("caixa") == "#0000ff""##,
        r##"get_var("cor_meio") != "#ff0000" && get_var("cor_meio") != "#0000ff""##,
        r#"intensity("luz") == 5000.0 && get_var("luz_meio") > 1000.0 && get_var("luz_meio") < 5000.0"#,
        // Espera 0,5 s, duas idas e voltas de 1 s: acaba em 2,5 s, de volta ao comeco.
        r#"position("moeda").x.abs() < 0.001 && (get_var("moeda_vai") - 2.5).abs() < 0.05 && get_var("ocupada") == true && !tweening("moeda")"#,
        // Escala 0,5 s, espera 0,5 s, sobe e some juntos em 0,5 s.
        r#"(position("bloco").y - 3.0).abs() < 0.001 && alpha("bloco") == 0.0 && get_var("bloco_meio") == 1.0 && (get_var("bloco_sequence") - 1.5).abs() < 0.05"#,
        // Linha do tempo: 1 s, 450 graus (mais de uma volta) e a cor branca.
        r#"(position("voo").y - 10.0).abs() < 0.001"#,
        r#"(rotation("voo").y - 90.0).abs() < 0.1"#,
        r##"color("voo") == "#ffffff""##,
        r#"(get_var("voo_linha") - 1.0).abs() < 0.05"#,
        r#"position("parada").x > 4.0 && position("parada").x < 6.0"#,
        r##"color("tinta") == "#00ff00""##,
    ]);
    assert_eq!(r["errors"], json!([]), "{:#}", r["errors"]);
    let falhou: Vec<_> = r["expect"].as_array().unwrap().iter().filter(|c| c["pass"] != true).collect();
    assert!(falhou.is_empty(), "{falhou:#?}\nvars: {:#}", r["vars"]);
}

/// Erros explicados: campo, curva, opcao, valor e luz que nao existe.
#[test]
fn erros_claros() {
    for (nome, code, text) in [
        ("campo", r#"tween(this.id, "brilho", 1, 1)"#, "field 'brilho' doesn't exist; use position, rotation"),
        ("curva", r#"tween(this.id, "alpha", 0, 1, #{curve: "lenta"})"#, "curve 'lenta' doesn't exist; use linear, smooth"),
        ("opcao", r#"tween(this.id, "alpha", 0, 1, #{vezes: 2})"#, "option 'vezes' doesn't exist"),
        ("valor", r#"tween(this.id, "position", 3, 1)"#, "'position' expects [x, y, z]"),
        ("passo", r#"sequence(this.id, [#{field: "alpha", secs: 1}])"#, "the step is missing 'to'"),
        ("luz", r#"intensity(this.id)"#, "has no light"),
        ("linha", r#"play_timeline(this.id)"#, "has no timeline"),
    ] {
        let r = run(nome, 3, json!([script("a", "scripts/a.rhai", json!({}))]), &[("scripts/a.rhai", &format!("fn on_start() {{ {code}; }}"))], &[]);
        let e = r["errors"].to_string();
        assert!(e.contains(text), "{nome}: {e}");
    }
}

/// Mil objetos com tween ao mesmo tempo (elastic, vai e volta sem fim) contra os mesmos mil parados.
/// Imprime ms por quadro; o teto e folgado para nao falhar em maquina lenta.
#[test]
fn mil_tweens_custam_pouco() {
    let objs: Vec<Value> = (0..1000).map(|i| json!({"id": format!("o{i}"), "position": [i % 40, 0, i / 40]})).collect();
    let mut all = objs.clone();
    all.push(json!({"id": "juiz", "components": {"script": {"path": "scripts/j.rhai"}}}));
    let calm = "fn on_update(dt) { }";
    let busy = r#"fn on_start() { for i in 0..1000 { let id = "o" + i; tween(id, "position", [i % 40, 3, i / 40], 0.7, #{curve: "elastic", repeat: 0, yoyo: true}); } }"#;
    let frame = |name: &str, src: &str| {
        let r = run(name, 600, json!(all), &[("scripts/j.rhai", src)], &["tweening(\"o999\") || true"]);
        assert_eq!(r["errors"], json!([]), "{r:#}");
        r["timing"].clone()
    };
    let (calm, busy) = (frame("parados", calm), frame("mil", busy));
    let ms = |t: &Value, k: &str| t[k].as_f64().unwrap_or(0.0);
    println!("parados: {calm}\nmil tweens: {busy}");
    println!("animacao por quadro: {:.3} ms (parados: {:.3}); quadro medio {:.2} -> {:.2} ms", ms(&busy, "animation_ms_avg"), ms(&calm, "animation_ms_avg"), ms(&calm["frame_ms"], "avg"), ms(&busy["frame_ms"], "avg"));
    assert!(ms(&busy, "animation_ms_avg") < 2.0, "mil tweens custaram {} ms por quadro", ms(&busy, "animation_ms_avg"));
}

/// Linha do tempo que manda o sprite trocar de animacao: anda, pula uma vez em 1 s e volta a andar em 2 s.
#[test]
fn linha_do_tempo_toca_clipes() {
    let root = std::env::temp_dir().join(format!("forja-tween-clipes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Clipes", "com.teste.clipes").unwrap();
    std::fs::create_dir_all(root.join("images")).unwrap();
    std::fs::copy(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/character.png"), root.join("images/boneco.png")).unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    ops::upsert(&mut s, &[json!({"id": "heroi", "components": {
        "sprite": {"image": "images/boneco.png", "columns": 4, "rows": 2, "fps": 8, "animations": [{"name": "andar", "from": 0, "to": 3}, {"name": "pular", "from": 4, "to": 7}]},
        "script": {"path": "scripts/h.rhai"},
        "timeline": {"tracks": [{"field": "position", "keys": [{"time": 0, "value": [0, 0, 0]}, {"time": 2, "value": [6, 0, 0], "curve": "linear"}]}],
            "clips": [{"time": 0, "animation": "andar"}, {"time": 1, "animation": "pular", "once": true}, {"time": 2, "animation": "andar"}]}}})]).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    ops::write(&root.join("scripts/h.rhai"), r#"
        fn on_update(dt) {
            if this.a == () && time() >= 0.5 { this.a = 1; set_var("antes", animation(this.id)); }
            if this.b == () && time() >= 1.2 { this.b = 1; set_var("pulando", animation(this.id)); }
        }
        fn on_animation_end(n) { set_var("fim", n); set_var("quando", time()); }
        fn on_timeline_end() { set_var("linha", time()); }
    "#).unwrap();
    let bad: Vec<_> = forja_core::validate::validate(&root, &s).into_iter().filter(|i| i.level == "error").collect();
    assert!(bad.is_empty(), "{bad:?}");
    let out = root.join("out");
    let expect = [r#"get_var("antes") == "andar""#, r#"get_var("pulando") == "pular""#, r#"get_var("fim") == "pular" && get_var("quando") > 1.4 && get_var("quando") < 1.7"#,
        r#"animation("heroi") == "andar" && (get_var("linha") - 2.0).abs() < 0.05 && (position("heroi").x - 6.0).abs() < 0.001"#];
    forja_runtime::auto::run(&root, RunPlan { frames: 160, expect: expect.iter().map(|s| s.to_string()).collect(), ..Default::default() }, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let falhou: Vec<_> = r["expect"].as_array().unwrap().iter().filter(|c| c["pass"] != true).collect();
    assert!(r["errors"] == json!([]) && falhou.is_empty(), "{falhou:#?}\nerros: {}\nvars: {:#}", r["errors"], r["vars"]);
}

/// Luz piscando (tocha): light_to muda a forca base e o piscar continua por cima.
#[test]
fn light_to_em_luz_que_pisca() {
    let juiz = r#"fn on_start() { light_to("tocha", 9000, 0.5, "linear"); light_to("lampada", 9000, 0.5, "linear"); }"#;
    let r = run("tocha", 60, json!([
        {"id": "juiz", "components": {"script": {"path": "scripts/j.rhai"}}},
        {"id": "tocha", "components": {"light": {"kind": "point", "intensity": 1000, "flicker": "torch", "flicker_amount": 0.5}}},
        {"id": "lampada", "components": {"light": {"kind": "point", "intensity": 1000}}},
    ]), &[("scripts/j.rhai", juiz)], &[r#"intensity("tocha") == 9000.0"#, r#"intensity("lampada") == 9000.0"#]);
    assert_eq!(r["errors"], json!([]), "{r:#}");
    assert!(r["expect"].as_array().unwrap().iter().all(|c| c["pass"] == true), "{:#}", r["expect"]);
}
