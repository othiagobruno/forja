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
        &["get_var(\"virou\") == ()", "position(\"car\").y > get_var(\"alto\") + 0.06", "position(\"car\").y < get_var(\"alto\") + 0.14", "speed(\"car\") > 6.0", "car_info(\"car\").wheels == 4"]);
}

/// Cambagem negativa: o topo da roda cai para dentro, dos dois lados.
#[test]
fn negative_camber_tilts_the_wheels_inward() {
    tuned("cambagem", 60, json!({}), json!([]), "set_wheel(this.id, \"todas\", #{camber: -10}); set_var(\"e\", rotation(\"fl\").z); set_var(\"d\", rotation(\"fr\").z);",
        &["(get_var(\"e\") - 80.0).abs() < 0.5", "(get_var(\"d\") - 100.0).abs() < 0.5"]);
}

#[test]
fn flat_tire_is_slower_and_sinks() {
    let run = |name: &str, air: &str| { let r = tuned(name, 360, json!({}), json!([]), &format!("set_wheel(this.id, \"fl\", #{{air: {air}}}); drive(this.id, 1, 0, 0); set_var(\"v\", speed(this.id)); set_var(\"y\", position(\"fl\").y); set_var(\"ar\", car_info(this.id).air);"), &["car_info(\"car\").wheels == 4"]); (r["vars"]["v"].as_f64().unwrap(), r["vars"]["ar"].as_f64().unwrap()) };
    let (ok, flat) = (run("cheio", "1"), run("furado", "0"));
    assert!(flat.0 < ok.0 - 0.5 && flat.0 > 10.0 && flat.1 == 0.0, "cheio {ok:?}, furado {flat:?}");
}

#[test]
fn nitro_pushes_until_the_tank_is_empty() {
    tuned("nitro", 480, json!({"nitro_boost": 0.8, "nitro_seconds": 2}), json!([]), "let i = this.id; drive(i, 1, 0, 0); nitro(i, t > 3.0);
        if t < 3.0 { set_var(\"antes\", speed(i)); } if t < 5.0 { set_var(\"meio\", speed(i)); }",
        &["get_var(\"meio\") > get_var(\"antes\") + 6.0", "car_info(\"car\").nitro == 0", "car_info(\"car\").gear == 5", "car_info(\"car\").rpm > 5000.0"]);
}

/// Freio de mao na curva joga a traseira. O carro comum volta a apontar para a frente; o de drift segue de lado, sem rodar.
#[test]
fn handbrake_starts_a_drift_that_only_a_drift_car_keeps() {
    let update = "let i = this.id; drive(i, if t < 3.0 { 1 } else { 0.8 }, if t < 3.0 { 0 } else if t < 3.7 { 0.8 } else { 0.35 }, 0); handbrake(i, if t > 3.1 && t < 3.6 { 1 } else { 0 });
        let d = car_info(i).drift; set_var(\"linha\", get_var(\"linha\", \"\") + \" \" + if (t * 60.0).to_int() % 12 == 0 { d.to_int().to_string() } else { \"\" });
        if t > 4.2 && t < 5.5 { set_var(\"soma\", get_var(\"soma\", 0.0) + d * dt / 1.3); } if d > get_var(\"max\", 0.0) { set_var(\"max\", d); } if rotation(i).z.abs() > 40.0 { set_var(\"virou\", true); }";
    let go = |name: &str, drift: f32| { let r = tuned(name, 340, json!({"drift": drift, "grip": 1.6, "engine_force": 12000}), json!([]), update, &["get_var(\"virou\") == ()", "speed(\"car\") > 5.0"]); println!("{name} {}", r["vars"]); (r["vars"]["soma"].as_f64().unwrap(), r["vars"]["max"].as_f64().unwrap()) };
    let (normal, drift) = (go("firme", 0.0), go("drift", 1.0));
    assert!(drift.0 > normal.0 + 6.0 && drift.1 < 75.0 && normal.0 < 12.0, "drift {drift:?}, normal {normal:?}");
}

#[test]
fn parked_car_sleeps_and_wakes_up_to_drive() {
    let r = tuned("dormindo", 240, json!({}), json!([]), "let v = velocity(this.id); if t > 2.0 { let m = v.x.abs() + v.y.abs() + v.z.abs(); if m > get_var(\"mexe\", 0.0) { set_var(\"mexe\", m); } }", &["position(\"car\").y > 0.66 && position(\"car\").y < 0.74", "car_info(\"car\").gear == 0"]);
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
        &["get_var(\"virou\") == ()", "get_var(\"longe\") < 5.1", "get_var(\"perto\") > 3.0", "speed(\"car\") > 5.0", "car_info(\"reboque\").wheels == 2"]);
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
        "vehicle": {"engine_force": 2400, "brake_force": 3000, "max_steer": 30, "lean": 45, "wheels": [{"object": format!("{id}_f"), "steer": true}, {"object": format!("{id}_t"), "drive": true}]}}});
    ops::upsert(&mut s, &[json!({"id": "ground", "components": {"mesh": {"size": [600, 1, 600]}}}), bike("moto", 0.0), bike("parada", 6.0),
        wheel("moto_f", "moto", -0.7), wheel("moto_t", "moto", 0.7), wheel("parada_f", "parada", -0.7), wheel("parada_t", "parada", 0.7)]).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    let plan = RunPlan { frames: 480, bot: Some("fn on_update(dt) { let t = time(); drive(\"moto\", if t < 3.0 { 1 } else { 0.4 }, if t > 3.5 { 0.5 } else { 0 }, 0); let r = rotation(\"moto\").z; if t < 3.4 && r.abs() > 8.0 { set_var(\"torta\", r); } set_var(\"incl\", r); if rotation(\"parada\").z.abs() > 3.0 { set_var(\"caiu\", true); } }".into()),
        expect: ["get_var(\"torta\") == ()", "get_var(\"caiu\") == ()", "get_var(\"incl\") < -8.0", "get_var(\"incl\") > -46.0", "speed(\"moto\") > 5.0", "car_info(\"moto\").wheels == 2", "position(\"moto\").x > 3.0"].map(String::from).to_vec(),
        track: vec!["moto".into()], ..Default::default() };
    let out = root.join("out");
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{r:#}");
}
