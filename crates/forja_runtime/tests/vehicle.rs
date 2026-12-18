//! Dirige um carro de verdade na fisica do jogo, sem janela nem placa de video.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};
use std::path::PathBuf;

/// Roda `frames` quadros com este on_update no carro e devolve o relatorio.
fn drive(name: &str, frames: u32, update: &str, expect: &[&str]) -> Value { drive_with(name, frames, json!([]), update, expect) }
fn drive_with(name: &str, frames: u32, extra: Value, update: &str, expect: &[&str]) -> Value {
    let root: PathBuf = std::env::temp_dir().join(format!("forja-carro-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Carro", "com.teste.carro").unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    let wheel = |id: &str, x: f32, z: f32| json!({"id": id, "parent": "car", "position": [x, -0.35, z], "rotation": [0, 0, 90], "components": {"mesh": {"shape": "cylinder", "size": [0.7, 0.25, 0.7]}}});
    ops::upsert(&mut s, &[
        json!({"id": "ground", "components": {"mesh": {"size": [600, 1, 600]}}}),
        json!({"id": "car", "position": [0, 1.2, 0], "components": {"mesh": {"shape": "box", "size": [1.8, 0.6, 4]}, "collider": {}, "rigidbody": {"kind": "dynamic", "mass": 1000},
            "script": {"path": "scripts/car.rhai"}, "vehicle": {"wheels": [{"object": "fl", "steer": true}, {"object": "fr", "steer": true}, {"object": "rl", "drive": true}, {"object": "rr", "drive": true}]}}}),
        wheel("fl", -0.85, -1.3), wheel("fr", 0.85, -1.3), wheel("rl", -0.85, 1.3), wheel("rr", 0.85, 1.3),
    ]).unwrap();
    ops::upsert(&mut s, extra.as_array().unwrap()).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    ops::write(&root.join("scripts/car.rhai"), &format!("fn on_start() {{ this.t = 0.0; }}\nfn on_update(dt) {{ this.t += dt; let t = this.t; {update} }}")).unwrap();
    let out = root.join("out");
    let plan = RunPlan { frames, expect: expect.iter().map(|s| s.to_string()).collect(), track: vec!["car".into()], ..Default::default() };
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{name}: {r:#}");
    r
}

#[test]
fn rests_on_its_wheels() {
    // Chao em y=0; roda de raio 0.35 a -0.35 do centro: o corpo para em 0.70.
    drive("parado", 240, "", &["grounded(\"car\")", "position(\"car\").y > 0.66 && position(\"car\").y < 0.74", "speed(\"car\").abs() < 0.05"]);
}

#[test]
fn accelerates_straight_and_brakes() {
    drive("reta", 480, "if t < 5.0 { drive(this.id, 1, 0, 0); set_var(\"top\", speed(this.id)); } else { drive(this.id, 0, 0, 1); }",
        &["get_var(\"top\") > 18.0", "get_var(\"top\") < 30.5", "position(\"car\").x.abs() < 0.5", "position(\"car\").z < -40.0", "speed(\"car\").abs() < 0.2"]);
}

#[test]
fn steers_right_without_flipping() {
    // Mede 1.5 s depois de virar: mais tarde o carro ja fechou a volta.
    drive("curva", 180, "drive(this.id, 0.6, if t > 1.5 { 1 } else { 0 }, 0); let r = rotation(this.id); if r.z.abs() > 25.0 || r.x.abs() > 25.0 { set_var(\"flip\", true); }",
        &["get_var(\"flip\") == ()", "position(\"car\").x > 4.0", "speed(\"car\") > 3.0"]);
}

#[test]
fn reverses_and_lowers() {
    drive("re", 300, "drive(this.id, -1, 0, 0); set_ride_height(this.id, -0.12);", &["speed(\"car\") < -3.0", "position(\"car\").z > 5.0", "position(\"car\").y < 0.63"]);
}

/// Numa curva fechada o reboque, que escorrega, entra embaixo do carro. As rodas nao podem subir nele e decolar.
#[test]
fn tight_turn_with_trailer_stays_on_the_ground() {
    let trailer = json!({"id": "reboque", "position": [0, 0.75, 4.2], "components": {"mesh": {"shape": "box", "size": [1.5, 0.5, 2]}, "collider": {"friction": 0.02},
        "rigidbody": {"kind": "dynamic", "mass": 150}, "joint": {"kind": "hinge", "to": "car", "anchor": [0, 0, -2], "axis": [0, 1, 0]}}});
    drive_with("reboque", 360, json!([trailer]), "drive(this.id, if speed(this.id) < 9.0 { 0.8 } else { 0.0 }, if t > 1.2 { 0.75 } else { 0 }, 0); let y = position(this.id).y; if t > 1.0 && y > get_var(\"alto\", 0.0) { set_var(\"alto\", y); }",
        &["get_var(\"alto\") < 0.85", "position(\"car\").y > 0.5", "distance(\"car\", \"reboque\") < 4.4"]);
}

/// Carro com os campos a mais de `vehicle`, com objetos extras e os corpos acordados no fim.
fn tuned(name: &str, frames: u32, vehicle: Value, extra: Value, update: &str, expect: &[&str]) -> Value {
    let mut e = vec![json!({"id": "car", "components": {"vehicle": vehicle}})];
    e.extend(extra.as_array().unwrap().iter().cloned());
    drive_with(name, frames, Value::Array(e), update, expect)
}

#[test]
fn wheels_change_while_driving_and_it_stays_stable() {
    tuned("rodas", 420, json!({}), json!([]), "let i = this.id;
        if t < 2.0 { set_var(\"alto\", position(i).y); }
        if t > 2.0 { set_wheel(i, \"todas\", #{radius: 0.45, camber: -10, width: 1.3, offset: 0.08}); }
        drive(i, 0.6, if t > 4.0 { 0.4 } else { 0 }, 0);
        let r = rotation(i); if r.z.abs() > 20.0 || r.x.abs() > 20.0 { set_var(\"virou\", true); }",
        &["get_var(\"virou\") == ()", "position(\"car\").y > get_var(\"alto\") + 0.06", "position(\"car\").y < get_var(\"alto\") + 0.14", "speed(\"car\") > 6.0", "vehicle_info(\"car\").wheels == 4"]);
}

/// Cambagem negativa: o topo da roda cai para dentro, dos dois lados.
#[test]
fn negative_camber_tilts_the_wheels_inward() {
    tuned("cambagem", 60, json!({}), json!([]), "set_wheel(this.id, \"todas\", #{camber: -10}); set_var(\"e\", rotation(\"fl\").z); set_var(\"d\", rotation(\"fr\").z);",
        &["(get_var(\"e\") - 80.0).abs() < 0.5", "(get_var(\"d\") - 100.0).abs() < 0.5"]);
}

#[test]
fn deflated_wheel_is_slower_and_sinks() {
    let run = |name: &str, air: &str| { let r = tuned(name, 360, json!({}), json!([]), &format!("set_wheel(this.id, \"fl\", #{{pressure: {air}}}); drive(this.id, 1, 0, 0); set_var(\"v\", speed(this.id)); set_var(\"y\", position(\"fl\").y); set_var(\"ar\", vehicle_info(this.id).pressure);"), &["vehicle_info(\"car\").wheels == 4"]); (r["vars"]["v"].as_f64().unwrap(), r["vars"]["ar"].as_f64().unwrap()) };
    let (ok, flat) = (run("cheio", "1"), run("furado", "0"));
    assert!(flat.0 < ok.0 - 0.5 && flat.0 > 10.0 && flat.1 == 0.0, "cheio {ok:?}, furado {flat:?}");
}

/// Empurrao por tempo limitado feito so com script: mais forca e velocidade enquanto dura a reserva.
#[test]
fn script_can_boost_the_engine_for_a_while() {
    tuned("impulso", 480, json!({}), json!([]), "let i = this.id; if t < dt * 2.0 { this.reserva = 2.0; } drive(i, 1, 0, 0);
        let usa = t > 3.0 && this.reserva > 0.0; if usa { this.reserva -= dt; } set_vehicle(i, #{engine_force: if usa { 17000 } else { 9000 }, max_speed: if usa { 40 } else { 30 }});
        if t < 3.0 { set_var(\"antes\", speed(i)); } if t < 5.0 { set_var(\"meio\", speed(i)); } set_var(\"resta\", this.reserva);",
        &["get_var(\"meio\") > get_var(\"antes\") + 8.0", "get_var(\"resta\") <= 0.0", "vehicle_info(\"car\").gear == 5", "vehicle_info(\"car\").rpm > 5000.0"]);
}

/// A curva do motor e as marchas vem da cena: motor fraco em giro baixo arranca pior.
#[test]
fn engine_curve_and_gears_come_from_the_scene() {
    let go = |name: &str, v: Value| tuned(name, 150, v, json!([]), "drive(this.id, 1, 0, 0); set_var(\"v\", speed(this.id)); set_var(\"g\", vehicle_info(this.id).gear); set_var(\"r\", vehicle_info(this.id).rpm);", &[])["vars"].clone();
    let (flat, weak) = (go("igual", json!({})), go("fraco", json!({"engine_curve": [[0, 0.2], [0.6, 1], [1, 0.7]]})));
    assert!(weak["v"].as_f64().unwrap() < flat["v"].as_f64().unwrap() - 1.0, "{flat} {weak}");
    let one = go("marcha", json!({"gears": [1.0], "rpm": [0.1, 100]}));
    assert!(one["g"] == 1 && one["r"].as_f64().unwrap() < 101.0, "{one}");
}

/// Frear so as rodas de tras na curva joga a traseira. Com pneu que agarra, o carro volta; com slide_grip baixo e
/// estabilidade em 35 graus, segue de lado sem rodar.
#[test]
fn rear_brake_slides_and_slide_grip_decides_if_it_keeps_sliding() {
    let update = "let i = this.id; drive(i, if t < 3.0 { 1 } else { 0.8 }, if t < 3.0 { 0 } else if t < 3.7 { 0.8 } else { 0.35 }, 0); set_wheel(i, \"tras\", #{brake: if t > 3.1 && t < 3.6 { 1 } else { 0 }});
        let d = vehicle_info(i).slip; set_var(\"linha\", get_var(\"linha\", \"\") + if (t * 60.0).to_int() % 12 == 0 { \" \" + d.to_int().to_string() } else { \"\" });
        if t > 4.2 && t < 5.5 { set_var(\"media\", get_var(\"media\", 0.0) + d * dt / 1.3); } if d > get_var(\"max\", 0.0) { set_var(\"max\", d); } if rotation(i).z.abs() > 40.0 { set_var(\"virou\", true); }";
    let go = |name: &str, v: Value| { let mut b = json!({"grip": 1.6, "engine_force": 12000}); ops::merge(&mut b, &v); let r = tuned(name, 340, b, json!([]), update, &["get_var(\"virou\") == ()", "speed(\"car\") > 5.0"]); println!("{name} {}", r["vars"]); (r["vars"]["media"].as_f64().unwrap(), r["vars"]["max"].as_f64().unwrap()) };
    let (firm, loose) = (go("firme", json!({"stability": 14})), go("solto", json!({"slide_grip": 0.5, "stability": 35})));
    assert!(loose.0 > firm.0 + 10.0 && loose.1 < 75.0 && firm.0 < 12.0, "solto {loose:?}, firme {firm:?}");
}

/// Empurrao num ponto levanta so aquele canto, e a suspensao segura na volta.
#[test]
fn impulse_at_a_wheel_hops_that_corner() {
    tuned("pulo", 300, json!({}), json!([]), "if t > 2.0 && get_var(\"foi\") == () { set_var(\"foi\", true); impulse_at(this.id, world_position(\"fl\"), [0, 1800, 0]); }
        let r = rotation(this.id); if t > 2.0 && r.z.abs() > get_var(\"giro\", 0.0) { set_var(\"giro\", r.z.abs()); }",
        &["get_var(\"giro\") > 2.0", "get_var(\"giro\") < 40.0", "rotation(\"car\").z.abs() < 1.0", "vehicle_info(\"car\").wheels == 4"]);
}

/// Uma pessoa sobe no veiculo, anda junto e desce: set_physics e set_parent bastam.
#[test]
fn someone_rides_and_gets_off() {
    let person = json!([{"id": "pessoa", "position": [5, 1, 0], "components": {"collider": {"shape": "capsule", "size": [0.6, 1.8, 0.6]}, "rigidbody": {"kind": "dynamic", "lock_rotation": true}}}]);
    tuned("carona", 480, json!({}), person, "let i = this.id;
        if t > 1.0 && get_var(\"subiu\") == () { set_var(\"subiu\", true); set_physics(\"pessoa\", false); set_parent(\"pessoa\", i); set_position(\"pessoa\", 0, 1, 0); }
        drive(i, if t > 1.5 && t < 5.0 { 0.5 } else { 0 }, 0, if t > 5.0 { 1 } else { 0 });
        if t > 4.0 && t < 4.1 { set_var(\"junto\", distance(i, \"pessoa\")); }
        if t > 7.0 && get_var(\"desceu\") == () { set_var(\"desceu\", true); set_parent(\"pessoa\", \"\"); let p = position(i); set_position(\"pessoa\", p.x + 2.5, 1.2, p.z); set_physics(\"pessoa\", true); }",
        &["get_var(\"junto\") < 1.2", "position(\"pessoa\").z < -8.0", "distance(\"pessoa\", \"car\") > 2.0", "distance(\"pessoa\", \"car\") < 3.5", "position(\"pessoa\").y > 0.6"]);
}

#[test]
fn parked_car_sleeps_and_wakes_up_to_drive() {
    let r = tuned("dormindo", 240, json!({}), json!([]), "let v = velocity(this.id); if t > 2.0 { let m = v.x.abs() + v.y.abs() + v.z.abs(); if m > get_var(\"mexe\", 0.0) { set_var(\"mexe\", m); } }", &["position(\"car\").y > 0.66 && position(\"car\").y < 0.74", "vehicle_info(\"car\").gear == 0"]);
    assert_eq!(r["timing"]["bodies_awake"], 0, "{:#}", r["vars"]);
    tuned("acorda", 420, json!({}), json!([]), "if t > 4.0 { drive(this.id, 1, 0, 0); }", &["speed(\"car\") > 8.0"]);
}

/// Reboque com rodas proprias, engatado numa bola atras do carro: segue na curva sem dobrar nem tombar.
#[test]
fn trailer_with_wheels_follows_through_a_curve() {
    let w = |id: &str, x: f32| json!({"id": id, "parent": "reboque", "position": [x, -0.3, 0.2], "rotation": [0, 0, 90], "components": {"mesh": {"shape": "cylinder", "size": [0.7, 0.2, 0.7]}}});
    let trailer = json!([{"id": "reboque", "position": [0, 1.1, 4.6], "components": {"mesh": {"shape": "box", "size": [1.6, 0.5, 2.4]}, "collider": {}, "rigidbody": {"kind": "dynamic", "mass": 350},
        "joint": {"kind": "ball", "to": "car", "anchor": [0, -0.2, -2.2]}, "vehicle": {"wheels": [{"object": "re"}, {"object": "rd"}]}}}, w("re", -0.9), w("rd", 0.9)]);
    tuned("reboque2", 720, json!({}), trailer, "let i = this.id; drive(i, 0.5, if t > 3.0 { 0.5 } else { 0 }, 0);
        if t > 1.0 { let d = distance(i, \"reboque\"); if d > get_var(\"longe\", 0.0) { set_var(\"longe\", d); } if d < get_var(\"perto\", 99.0) { set_var(\"perto\", d); }
        let r = rotation(\"reboque\"); if r.z.abs() > 25.0 || r.x.abs() > 25.0 { set_var(\"virou\", true); } }",
        &["get_var(\"virou\") == ()", "get_var(\"longe\") < 5.1", "get_var(\"perto\") > 3.0", "speed(\"car\") > 5.0", "vehicle_info(\"reboque\").wheels == 2"]);
}

/// Moto: duas rodas em linha. Fica em pe parada e inclina para dentro da curva.
#[test]
fn bike_stands_still_and_leans_into_the_curve() {
    let root: PathBuf = std::env::temp_dir().join(format!("forja-moto-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Moto", "com.teste.moto").unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    let wheel = |id: &str, p: &str, z: f32| json!({"id": id, "parent": p, "position": [0, -0.35, z]});
    let bike = |id: &str, x: f32| json!({"id": id, "position": [x, 1.0, 0], "components": {"mesh": {"shape": "box", "size": [0.4, 0.8, 1.8]}, "collider": {}, "rigidbody": {"kind": "dynamic", "mass": 220},
        "vehicle": {"engine_force": 2400, "brake_force": 3000, "max_steer": 30, "balance": 45, "wheels": [{"object": format!("{id}_f"), "steer": true}, {"object": format!("{id}_t"), "drive": true}]}}});
    ops::upsert(&mut s, &[json!({"id": "ground", "components": {"mesh": {"size": [600, 1, 600]}}}), bike("moto", 0.0), bike("parada", 6.0),
        wheel("moto_f", "moto", -0.7), wheel("moto_t", "moto", 0.7), wheel("parada_f", "parada", -0.7), wheel("parada_t", "parada", 0.7)]).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    let plan = RunPlan { frames: 480, bot: Some("fn on_update(dt) { let t = time(); drive(\"moto\", if t < 3.0 { 1 } else { 0.4 }, if t > 3.5 { 0.5 } else { 0 }, 0); let r = rotation(\"moto\").z; if t < 3.4 && r.abs() > 8.0 { set_var(\"torta\", r); } set_var(\"incl\", r); if rotation(\"parada\").z.abs() > 3.0 { set_var(\"caiu\", true); } }".into()),
        expect: ["get_var(\"torta\") == ()", "get_var(\"caiu\") == ()", "get_var(\"incl\") < -8.0", "get_var(\"incl\") > -46.0", "speed(\"moto\") > 5.0", "vehicle_info(\"moto\").wheels == 2", "position(\"moto\").x > 3.0"].map(String::from).to_vec(),
        track: vec!["moto".into()], ..Default::default() };
    let out = root.join("out");
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{r:#}");
}

/// A cena de prova das pecas: roda e suspensao trocadas andando, forca e chao liso pelo script, reboque, duas rodas, porta
/// e tampa que sao partes do .glb. Tambem roda no terminal: `forja -p test_scenes/vehicle run "$(cat test_scenes/vehicle/proof.json)"`.
#[test]
fn the_vehicle_and_joint_pieces_work_together() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/vehicle");
    let bad: Vec<_> = forja_core::validate::validate(&root, &ops::load_scene(&root, "main").unwrap()).into_iter().filter(|i| i.level != "info").collect();
    assert!(bad.is_empty(), "{bad:?}");
    let plan: RunPlan = serde_json::from_str(&std::fs::read_to_string(root.join("proof.json")).unwrap()).unwrap();
    let out = std::env::temp_dir().join(format!("forja-prova-veiculo-{}", std::process::id()));
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    assert_eq!(r["ok"], true, "{r:#}");
}

/// Suspensao de uma roda so, tracao ligada pelo script e erro que diz as partes que existem.
#[test]
fn one_wheel_has_its_own_spring_and_errors_name_the_parts() {
    tuned("mola", 240, json!({"wheels": [{"object": "fl", "steer": true, "suspension_hz": 1.2}, {"object": "fr", "steer": true}, {"object": "rl"}, {"object": "rr"}]}), json!([]),
        "let i = this.id; if t > 1.0 { set_wheel(i, \"frente\", #{drive: true}); drive(i, 1, 0, 0); } if t < 1.0 { set_var(\"mola\", position(\"fr\").y - position(\"fl\").y); }
        let w = wheel_info(i, \"fl\"); set_var(\"chao\", w.ground); set_var(\"peso\", w.load); set_var(\"gira\", w.spin);",
        &["speed(\"car\") > 5.0", "get_var(\"chao\") == \"ground\"", "get_var(\"peso\") > 1200.0 && get_var(\"peso\") < 3600.0", "get_var(\"gira\") > 2.0"]);
}
