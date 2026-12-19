//! Corpo rigido como no Unity (pedidos #2, #6 e #8 do TCR): forca junto com set_velocity, giro lido e pedido no script,
//! centro de massa, collider do filho no corpo do pai e camadas de colisao. Sem janela nem placa de video.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};
use std::path::PathBuf;

/// Cena com chao, estes objetos e um script `scripts/s.rhai` (on_update com `t`); roda `frames` e confere `expect`.
fn run(name: &str, objs: Value, ignore: &[[&str; 2]], update: &str, frames: u32, expect: &[&str]) -> Value {
    let root: PathBuf = std::env::temp_dir().join(format!("forja-corpo-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Corpo", "com.teste.corpo").unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    s.objects.retain(|o| o.components.camera.is_some() || o.components.light.is_some());
    s.settings.ignore_collision = ignore.iter().map(|[a, b]| [a.to_string(), b.to_string()]).collect();
    ops::upsert(&mut s, &[json!({"id": "chao", "position": [0, -0.5, 0], "components": {"mesh": {"shape": "box", "size": [50, 1, 50]}, "collider": {}}})]).unwrap();
    ops::upsert(&mut s, objs.as_array().unwrap()).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    ops::write(&root.join("scripts/s.rhai"), &format!("fn on_start() {{ this.t = 0.0; }}\nfn on_update(dt) {{ this.t += dt; let t = this.t; {update} }}")).unwrap();
    let out = root.join("out");
    let plan = RunPlan { frames, expect: expect.iter().map(|s| s.to_string()).collect(), ..Default::default() };
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{name}: {r:#}");
    r
}

fn body(id: &str, pos: [f32; 3], size: [f32; 3], rb: Value) -> Value {
    json!({"id": id, "position": pos, "components": {"mesh": {"shape": "box", "size": size}, "collider": {}, "rigidbody": rb}})
}

/// #2: a forca do passo continua valendo com set_velocity da velocidade lida no mesmo on_update.
/// 20000 N em 900 kg: 22,2 - 9,81 = +12,4 m/s por segundo. Antes, so a gravidade (-9,8).
#[test]
fn force_survives_set_velocity_in_the_same_step() {
    let mut b = body("b", [0.0, 20.0, 0.0], [1.0, 1.0, 1.0], json!({"kind": "dynamic", "mass": 900}));
    b["components"]["script"] = json!({"path": "scripts/s.rhai"});
    run("forca", json!([b]), &[], "force(this.id, 0, 20000, 0); let v = velocity(this.id); set_velocity(this.id, v.x, v.y, v.z); if t > 0.99 && get_var(\"vy\") == () { set_var(\"vy\", velocity(this.id).y); }",
        70, &["get_var(\"vy\") > 10.5", "get_var(\"vy\") < 14.0"]);
}

/// #6c: set_angular_velocity e angular_velocity em graus por segundo, nos eixos do mundo; o pedido ja aparece no mesmo passo.
#[test]
fn angular_velocity_reads_and_sets_in_degrees() {
    let mut b = body("b", [0.0, 5.0, 0.0], [1.0, 1.0, 1.0], json!({"kind": "dynamic", "mass": 10, "gravity_scale": 0}));
    b["components"]["script"] = json!({"path": "scripts/s.rhai"});
    run("giro", json!([b]), &[], "if t < 0.05 { set_angular_velocity(this.id, 0, 90, 0); set_var(\"mesmo\", angular_velocity(this.id).y); } else { set_var(\"w\", angular_velocity(this.id).y); }",
        60, &["get_var(\"mesmo\") > 89.9 && get_var(\"mesmo\") < 90.1", "get_var(\"w\") > 88.0 && get_var(\"w\") < 90.5", "rotation(\"b\").y.abs() > 45.0"]);
}

/// #6a: torre estreita inclinada 30 graus. Com o centro de massa no pe ela volta a ficar em pe (joao-bobo); sem, tomba.
#[test]
fn low_center_of_mass_rights_the_body() {
    let tower = |id: &str, x: f32, com: Option<[f32; 3]>| {
        let mut rb = json!({"kind": "dynamic", "mass": 50});
        if let Some(c) = com { rb["center_of_mass"] = json!(c); }
        let mut b = body(id, [x, 1.1, 0.0], [0.6, 2.0, 0.6], rb);
        b["rotation"] = json!([0, 0, 30]);
        b
    };
    run("centro", json!([tower("baixo", -3.0, Some([0.0, -0.95, 0.0])), tower("meio", 3.0, None)]), &[], "", 240,
        &["rotation(\"baixo\").z.abs() < 8.0", "rotation(\"meio\").z.abs() > 60.0"]);
}

/// #6b: collider no filho (sem rigidbody) entra no corpo do pai: a "perna" de 1 m apoia no chao e o corpo para 1 m mais alto.
/// A perna segue presa 1 m abaixo (posicao local).
#[test]
fn child_collider_joins_the_parent_body() {
    let parent = body("p", [0.0, 3.0, 0.0], [1.0, 1.0, 1.0], json!({"kind": "dynamic", "mass": 20, "lock_rotation": true}));
    let leg = json!({"id": "perna", "parent": "p", "position": [0, -1, 0], "components": {"mesh": {"shape": "box", "size": [1, 1, 1]}, "collider": {}}});
    run("composto", json!([parent, leg]), &[], "", 180, &["position(\"p\").y > 1.4 && position(\"p\").y < 1.6", "position(\"perna\").y > -1.05 && position(\"perna\").y < -0.95"]);
}

/// #8: "body" passa pelo meio-fio ("curb") e cai no chao; quem nao tem camada para em cima dele. O raio com
/// layers so ve essas camadas: ["curb"] acha o meio-fio, ["body"] nao acha nada embaixo, ["default"] acha o chao.
#[test]
fn layers_pass_through_and_rays_filter() {
    let curb = json!({"id": "curb", "position": [0, 0.25, 0], "components": {"mesh": {"shape": "box", "size": [8, 0.5, 8]}, "collider": {"layer": "curb"}}});
    let mut car = body("carroceria", [-2.0, 3.0, 0.0], [1.0, 1.0, 1.0], json!({"kind": "dynamic", "mass": 10}));
    car["components"]["collider"] = json!({"layer": "body"});
    let other = body("caixa", [2.0, 3.0, 0.0], [1.0, 1.0, 1.0], json!({"kind": "dynamic", "mass": 10}));
    let eye = json!({"id": "olho", "position": [0, 10, 3], "components": {"script": {"path": "scripts/s.rhai"}}});
    let rays = "let a = raycast_from(0, 5, 3, 0, -1, 0, 20, #{layers: [\"curb\"]}); set_var(\"a\", a.id); \
        let b = raycast_from(0, 5, 3, 0, -1, 0, 20, #{layers: [\"body\"]}); set_var(\"b\", b.hit); \
        let c = raycast_from(0, 5, 3, 0, -1, 0, 20, #{layers: [\"default\"]}); set_var(\"c\", c.id); \
        let d = raycast_from(0, 5, 3, 0, -1, 0, 20); set_var(\"d\", d.id);";
    run("camadas", json!([curb, car, other, eye]), &[["curb", "body"]], rays, 150,
        &["position(\"carroceria\").y < 0.6", "position(\"caixa\").y > 0.9", "get_var(\"a\") == \"curb\"", "get_var(\"b\") == false", "get_var(\"c\") == \"chao\"", "get_var(\"d\") == \"curb\""]);
}
