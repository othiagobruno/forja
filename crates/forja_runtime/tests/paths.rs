//! Rede de caminhos, multidao e reaproveitamento de objetos: cenas geradas, so com formas simples.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

fn run(name: &str, secs: f32, objs: Vec<Value>, track: &[&str], script: &str, expect: &[&str]) -> Value {
    let root = std::env::temp_dir().join(format!("forja-rede-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Rede", "com.teste.rede").unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    ops::upsert(&mut s, &[json!({"id": "ground", "components": {"mesh": {"size": [400, 1, 400]}, "collider": {}}})]).unwrap();
    ops::upsert(&mut s, &objs).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    ops::write(&root.join("scripts/eco.rhai"), r#"fn on_start() { set_var("nasceu", get_var("nasceu", 0) + 1); }
fn on_arrive() { set_var(this.id + "_chegou", time()); } fn on_no_path() { set_var(this.id + "_sem", true); } fn on_blocked(o) { set_var(this.id + "_preso", o); }"#).unwrap();
    let bad: Vec<_> = forja_core::validate::validate(&root, &s).into_iter().filter(|i| i.level == "error").collect();
    assert!(bad.is_empty(), "{:?}", bad.iter().map(|i| &i.message).collect::<Vec<_>>());
    let plan = RunPlan { frames: (secs * 60.0) as u32, bot: Some(script.into()), expect: expect.iter().map(|s| s.to_string()).collect(), track: track.iter().map(|s| s.to_string()).collect(), ..Default::default() };
    let out = root.join("out");
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{name}: {r:#}");
    r
}
fn link(a: u32, b: u32) -> Value { json!({"a": a, "b": b}) }
/// Cruz com o centro no ponto 0: norte 1, sul 2, oeste 3, leste 4.
fn cross(side: f32, strong: i32) -> Value {
    json!({"id": "rede", "components": {"path_graph": {"points": [[0,0,0],[0,0,-30],[0,0,30],[-30,0,0],[30,0,0]], "side": side,
        "links": [link(0, 1), link(0, 2), {"a": 0, "b": 3, "priority": strong}, {"a": 0, "b": 4, "priority": strong}]}}})
}
fn block(id: &str, at: [f32; 3]) -> Value { json!({"id": id, "position": at, "components": {"mesh": {"shape": "box", "size": [1, 1, 2]}, "collider": {}, "rigidbody": {"kind": "kinematic"}, "script": {"path": "scripts/eco.rhai"}}}) }

/// Vai pelo trajeto, avisa na chegada, e diz quando nao ha caminho. Serve igual para quem nao tem corpo.
#[test]
fn travels_the_network_and_arrives() {
    run("viagem", 12.0, vec![cross(1.0, 0), block("a", [0.0, 0.5, 29.0]), json!({"id": "b", "position": [-29, 1, 0], "components": {"mesh": {"shape": "sphere", "size": [1, 1, 1]}, "script": {"path": "scripts/eco.rhai"}}}),
        json!({"id": "solta", "components": {"path_graph": {"points": [[50,0,0],[60,0,0],[70,0,0]], "links": [{"a": 0, "b": 1, "one_way": true}, {"a": 1, "b": 2, "one_way": true}]}}}), block("c", [59.0, 0.5, 0.0])],
        &[], r#"fn on_start() { travel("a", "rede", 4, 8); travel("b", "rede", [0, 0, -30], 7); travel("c", "solta", 0, 5); set_var("rota", find_path("rede", 2, 4)); set_var("viz", path_links("rede", 0).len()); }
        fn on_update(dt) { if time() < 2.0 && !going("a") { set_var("parou", true); } }"#,
        &["get_var(\"a_chegou\", 0) > 5.0", "(position(\"a\").x - 30.0).abs() < 0.3 && (position(\"a\").y - 0.5).abs() < 0.1", "get_var(\"b_chegou\", 0) > 5.0", "(position(\"b\").z + 30.0).abs() < 0.3", "get_var(\"c_sem\", false)", "!going(\"a\") && !going(\"b\")", "get_var(\"parou\", false) == false",
        "get_var(\"rota\") == [2, 0, 4]", "get_var(\"viz\") == 4", "nearest_path_point(\"rede\", [28, 0, 3]) == 4", "path_point(\"rede\", 1).z == -30.0"]);
}

/// Quatro filas num cruzamento sem semaforo: ninguem encosta em ninguem e todos passam. A ligacao com prioridade sai na frente.
#[test]
fn a_crossing_lets_everyone_through_without_touching() {
    let mut v = vec![cross(1.5, 5)];
    let mut ids = vec![];
    for k in 0..4 { for (n, d) in [("n", [0.0, -1.0]), ("s", [0.0, 1.0]), ("o", [-1.0, 0.0]), ("l", [1.0, 0.0])] {
        let r = 12.0 + k as f32 * 4.0;
        let id = format!("{n}{k}");
        v.push(block(&id, [d[0] * r, 0.5, d[1] * r]));
        ids.push(id);
    } }
    let go = ids.iter().map(|i| { let to = match &i[..1] { "n" => 2, "s" => 1, "o" => 4, _ => 3 }; format!("travel(\"{i}\", \"rede\", {to}, 7);") }).collect::<String>();
    let list = serde_json::to_string(&ids).unwrap();
    run("cruzamento", 24.0, v, &[], &format!(r#"fn on_start() {{ set_var("perto", 99.0); for i in {list} {{ look_at_center(i); }} {go} }}
        fn look_at_center(i) {{ }}
        fn on_update(dt) {{ let ids = {list}; for a in 0..ids.len() {{ for b in (a + 1)..ids.len() {{ let d = if going(ids[a]) && going(ids[b]) {{ distance(ids[a], ids[b]) }} else {{ 99.0 }}; if d < get_var("perto") {{ set_var("perto", d); set_var("quem", ids[a] + " " + ids[b]); }} }} }}
            let n = 0; for i in ids {{ if get_var(i + "_chegou", 0) > 0 {{ n += 1; }} }} set_var("foram", n); }}"#),
        &["get_var(\"foram\") == 16", "get_var(\"perto\") > 1.3", "get_var(\"o1_chegou\") < get_var(\"n1_chegou\")"]);
}

/// O script segura a ligacao como um semaforo; caixa no caminho: contorna se ha lugar, senao espera e avisa.
#[test]
fn holds_dodges_and_reports_when_blocked() {
    let lane = |id: &str, x: f32, room: f32| json!({"id": id, "position": [x, 0, 0], "components": {"path_graph": {"points": [[0,0,0],[0,0,-20],[0,0,-40]], "links": [link(0, 1), link(1, 2)], "side": 0, "room": room}}});
    let wall = |id: &str, x: f32| json!({"id": id, "position": [x, 1, -30], "components": {"mesh": {"shape": "box", "size": [1, 2, 1]}, "collider": {}, "rigidbody": {"kind": "static"}}});
    run("espera", 16.0, vec![lane("r1", 0.0, 2.0), lane("r2", 20.0, 0.0), wall("caixa1", 0.0), wall("caixa2", 20.0), block("a", [0.0, 0.5, -1.0]), block("b", [20.0, 0.5, -1.0])], &[],
        r#"fn on_start() { travel("a", "r1", 2, 5); travel("b", "r2", 2, 5); hold_path("r1", 0, 1, true); set_var("lado", 0.0); }
        fn on_update(dt) { if time() > 6.0 && time() < 6.05 { set_var("z", position("a").z); hold_path("r1", 0, 1, false); } let x = position("a").x.abs(); if x > get_var("lado") { set_var("lado", x); } }"#,
        &["get_var(\"z\") < -12.0 && get_var(\"z\") > -17.0", "get_var(\"a_chegou\", 0) > 6.0", "get_var(\"lado\") > 1.0", "position(\"a\").x.abs() < 0.2", "get_var(\"b_preso\", \"\") == \"caixa2\"", "position(\"b\").z > -29.0 && position(\"b\").z < -26.0"]);
}

/// Um veiculo de verdade anda na rede com as proprias rodas.
#[test]
fn a_real_vehicle_drives_the_network() {
    let mut v = vec![json!({"id": "rede", "components": {"path_graph": {"points": [[0,0,0],[0,0,-60],[60,0,-60],[60,0,0]], "links": [link(0,1), link(1,2), link(2,3), link(3,0)], "side": 2, "corner": 9}}}),
        json!({"id": "v", "position": [2, 1.0, -6], "components": {"mesh": {"shape": "box", "size": [1.8, 0.6, 4]}, "collider": {}, "rigidbody": {"kind": "dynamic", "mass": 1000}, "script": {"path": "scripts/eco.rhai"},
            "vehicle": {"wheels": [{"object":"w0","steer":true,"drive":false},{"object":"w1","steer":true,"drive":false},{"object":"w2","steer":false,"drive":true},{"object":"w3","steer":false,"drive":true}]}}})];
    for (i, (x, z)) in [(-0.9, -1.3), (0.9, -1.3), (-0.9, 1.3), (0.9, 1.3)].into_iter().enumerate() { v.push(json!({"id": format!("w{i}"), "parent": "v", "position": [x, -0.3, z], "components": {"mesh": {"shape": "cylinder", "size": [0.7, 0.3, 0.7]}}})); }
    run("veiculo", 30.0, v, &["v"], r#"fn on_start() { set_var("fora", 0.0); }
        fn on_update(dt) {
            if time() > 0.5 && time() < 0.52 { travel("v", "rede", 3, 12); }
            let p = position("v"); let d = 999.0;
            for s in [[2, p.z], [p.x, -58], [58, p.z]] { let e = (p.x - s[0]).abs() + (p.z - s[1]).abs(); if e < d { d = e; } }
            if time() > 1.0 && time() < 14.0 && d > get_var("fora") { set_var("fora", d); }
        }"#, &["get_var(\"v_chegou\", 0) > 8.0", "(position(\"v\").x - 58.0).abs() < 2.0 && position(\"v\").z.abs() < 5.0", "get_var(\"fora\") < 6.0"]);
}

/// take reaproveita o mesmo objeto, com o script comecando de novo; guardado, ele nao existe para ninguem.
#[test]
fn take_and_give_back_reuse_the_same_object() {
    run("guarda", 3.0, vec![json!({"id": "bola", "active": false, "tags": ["bola"], "components": {"mesh": {"shape": "sphere", "size": [1, 1, 1]}, "collider": {}, "rigidbody": {"kind": "dynamic"}, "script": {"path": "scripts/eco.rhai"}}}), json!({"id": "brilho", "parent": "bola", "position": [0, 1, 0], "components": {"mesh": {"shape": "box", "size": [0.2, 0.2, 0.2]}}})], &[],
        r#"fn on_start() { this.n = 0; this.ids = []; }
        fn on_update(dt) {
            this.n += 1;
            if this.n % 30 == 1 && this.n < 130 { this.id1 = take("bola", this.n, 5, 0); if !this.ids.contains(this.id1) { this.ids.push(this.id1); } set_velocity(this.id1, 0, -3, 0); }
            if this.n % 30 == 20 && this.n < 130 { if this.n == 20 { set_var("caiu", position(this.id1).y); set_var("filho", exists(this.id1 + "/brilho")); } give_back(this.id1); }
            if this.n == 25 { set_var("some", !exists(this.id1) && !exists(this.id1 + "/brilho") && find_tag("bola").len() == 0); }
            if this.n == 35 { set_var("voltou", exists(this.id1 + "/brilho") && position(this.id1).x == 31.0 && position(this.id1).y > 4.0 && position(this.id1).y < 4.95); }
            set_var("quantos", this.ids.len());
        }"#, &["get_var(\"quantos\") == 1", "get_var(\"caiu\") < 4.5", "get_var(\"filho\")", "get_var(\"some\")", "get_var(\"voltou\")", "get_var(\"nasceu\") == 5"]);
}

/// A multidao fica sempre do mesmo tamanho em volta da camera, com os mesmos objetos, e ninguem aparece perto demais.
#[test]
fn a_crowd_follows_the_camera_reusing_the_same_objects() {
    let mut points = vec![]; let mut links = vec![];
    for x in 0..12u32 { for z in 0..12u32 { let i = points.len() as u32; points.push(json!([x * 30, 0, z * 30])); if z > 0 { links.push(link(i, i - 1)); }
        if x > 0 { links.push(link(i, i - 12)); } } }
    run("multidao", 20.0, vec![json!({"id": "rede", "position": [-165, 0, -165], "components": {"path_graph": {"points": points, "links": links, "side": 1.5}}}),
        json!({"id": "gente", "active": false, "tags": ["gente"], "components": {"mesh": {"shape": "capsule", "size": [0.5, 1.7, 0.5]}, "script": {"path": "scripts/eco.rhai"}}}),
        json!({"id": "povo", "components": {"crowd": {"graph": "rede", "templates": ["gente"], "count": 40, "near": 15, "far": 60, "around": "centro", "speed": [2, 4]}}}), json!({"id": "centro", "position": [-120, 0, -120]})], &[],
        r#"fn on_start() { set_var("max", 0.0); set_var("salto", 99.0); this.at = #{}; }
        fn on_update(dt) {
            let c = -120.0 + time() * 12.0; if c > 100.0 { c = 100.0; } set_position("centro", c, 0, c);
            for i in find_tag("gente") {
                let p = position(i);
                if i in this.at { let o = this.at[i]; let j = (p.x - o.x).abs() + (p.z - o.z).abs(); if j > 3.0 { set_var("trocas", get_var("trocas", 0) + 1); let d = distance(i, "centro"); if d < get_var("salto") { set_var("salto", d); } } }
                this.at[i] = p;
            }
        }"#, &["find_tag(\"gente\").len() == 40", "get_var(\"nasceu\") <= 48", "get_var(\"trocas\", 0) > 30", "get_var(\"salto\") > 14.0"]);
}

/// Duas redes que se cruzam sem ponto em comum, como uma calcada que atravessa a rua: quem chega depois espera o outro
/// sair, com o tamanho de cada um na conta, e ninguem para no meio.
#[test]
fn lanes_of_different_networks_take_turns() {
    let line = |id: &str, a: [f32; 3], b: [f32; 3], side: f32| json!({"id": id, "components": {"path_graph": {"points": [a, b], "links": [link(0, 1)], "side": side, "corner": 1}}});
    let mut v = vec![line("larga", [0.0, 0.0, 40.0], [0.0, 0.0, -40.0], 2.0), line("estreita", [-20.0, 0.0, 0.0], [20.0, 0.0, 0.0], 0.5)];
    let person = |id: &str, x: f32| json!({"id": id, "position": [x, 0.9, 0], "components": {"mesh": {"shape": "capsule", "size": [0.5, 1.8, 0.5]}}});
    for i in 0..4 {
        v.push(json!({"id": format!("g{i}"), "position": [if i % 2 == 0 { 2.0 } else { -2.0 }, 0.5, if i % 2 == 0 { 12.0 + i as f32 * 4.0 } else { -12.0 - i as f32 * 4.0 }], "components": {"mesh": {"shape": "box", "size": [1.8, 1, 4]}}}));
        v.push(person(&format!("p{i}"), if i % 2 == 0 { -5.0 - i as f32 } else { 5.0 + i as f32 }));
    }
    run("faixas", 45.0, v, &[], r#"fn on_start() { for i in 0..4 { roam("g" + i, "larga", 9); roam("p" + i, "estreita", 1.5); } set_var("toques", 0); set_var("voltas", 0); this.lado = #{}; }
        fn on_update(dt) { for g in 0..4 { let a = position("g" + g); for p in 0..4 { let b = position("p" + p);
                if (a.x - b.x).abs() < 1.15 && (a.z - b.z).abs() < 2.25 { set_var("toques", get_var("toques") + 1); } } }
            for i in ["g0", "g1", "g2", "g3", "p0", "p1", "p2", "p3"] { let q = position(i); let s = if i[0] == 'g' { q.z > 0.0 } else { q.x > 0.0 }; if i in this.lado && this.lado[i] != s { set_var(i, get_var(i, 0) + 1); } this.lado[i] = s; } }"#,
        &["get_var(\"toques\") == 0", "get_var(\"g0\", 0) >= 2 && get_var(\"g1\", 0) >= 2 && get_var(\"p0\", 0) >= 1 && get_var(\"p1\", 0) >= 1 && get_var(\"p3\", 0) >= 1"]);
}

/// O numero interno de cada objeto muda com o que foi criado antes e com o que foi compilado junto. O resultado nao pode mudar.
#[test]
fn the_same_match_does_not_depend_on_internal_numbers() {
    let play = |extra: usize| {
        let mut v: Vec<Value> = (0..extra).map(|i| json!({"id": format!("extra{i}"), "position": [100 + i, 0, 100]})).collect();
        v.push(cross(2.0, 0));
        v.push(json!({"id": "passeio", "components": {"path_graph": {"points": [[-25, 0, 8], [25, 0, 8], [25, 0, -8], [-25, 0, -8]], "links": [link(0, 1), link(1, 2), link(2, 3), link(3, 0)], "side": 0.5, "corner": 1}}}));
        for i in 0..8 { v.push(block(&format!("g{i}"), [i as f32 * 3.0 - 12.0, 0.5, 2.0])); v.push(block(&format!("p{i}"), [i as f32 * 3.0 - 12.0, 0.5, 8.0])); }
        let r = run(&format!("repete{extra}"), 20.0, v, &[], r#"fn on_start() { for i in 0..8 { roam("g" + i, "rede", 7); roam("p" + i, "passeio", 2); } set_var("trilha", ""); this.n = 0; }
            fn on_update(dt) { this.n += 1; if this.n % 60 == 0 { let s = get_var("trilha"); for i in 0..8 { let a = position("g" + i); let b = position("p" + i); s += `${a.x},${a.z},${b.x},${b.z};`; } set_var("trilha", s); } }"#, &[]);
        r["vars"]["trilha"].as_str().unwrap().to_string()
    };
    let a = play(0);
    assert!(a.len() > 1000);
    assert!(a == play(7) && a == play(10), "mudou com o numero interno dos objetos");
}

/// A cena de prova: 60 veiculos com fisica e 100 pessoas, 60 segundos, nenhum contato. Tambem roda no terminal:
/// `forja -p test_scenes/paths run "$(cat test_scenes/paths/proof.json)"`.
#[test]
fn sixty_vehicles_and_a_hundred_people_never_touch() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/paths");
    let plan: RunPlan = serde_json::from_str(&std::fs::read_to_string(root.join("proof.json")).unwrap()).unwrap();
    let out = std::env::temp_dir().join(format!("forja-prova-caminhos-{}", std::process::id()));
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    assert_eq!(r["ok"], true, "{r:#}");
}
