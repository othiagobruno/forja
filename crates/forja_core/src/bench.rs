//! Cena de estresse para `forja bench`: muitos objetos, corpos e scripts, sempre iguais, para comparar
//! o desempenho do motor antes e depois de cada mudanca (docs/TEMPO_REAL.md §2).
use crate::ops::{self, Res};
use serde_json::{Value, json};
use std::path::Path;

/// Quantos objetos de cada tipo. O padrao e a cena de referencia do time.
#[derive(Clone, Copy, Debug)]
pub struct Stress { pub objects: u32, pub bodies: u32, pub scripts: u32 }
impl Default for Stress { fn default() -> Self { Self { objects: 1500, bodies: 600, scripts: 300 } } }

const SPIN: &str = "// Gira no lugar: o custo tipico de um script por quadro.\n\
fn on_start() { this.t = 0.0; }\n\
fn on_update(dt) { this.t += dt; set_rotation(this.id, 0, this.t * 90.0, 0); }\n";

/// Objetos da cena: chao, camera, sol, corpos que caem e se empilham, objetos com script e enfeites parados.
pub fn scene(s: Stress) -> Value {
    let n = s.objects.max(s.bodies + s.scripts);
    let side = (n as f32).sqrt().ceil() as u32;
    let half = side as f32;
    let mut objs = vec![
        json!({"id": "camera", "position": [0.0, half * 1.2, half * 1.6], "rotation": [-35.0, 0.0, 0.0], "components": {"camera": {"fov": 60.0}}}),
        json!({"id": "sun", "rotation": [-50.0, 30.0, 0.0], "components": {"light": {"kind": "directional", "intensity": 6000.0, "shadows": true}}}),
        json!({"id": "ground", "components": {"mesh": {"shape": "plane", "size": [half * 2.0 + 4.0, 1.0, half * 2.0 + 4.0], "color": "#5a8f4a"}, "collider": {}}}),
    ];
    for i in 0..n {
        let (x, z) = ((i % side) as f32 * 2.0 - half + 1.0, (i / side) as f32 * 2.0 - half + 1.0);
        let o = if i < s.bodies {
            let shape = if i % 2 == 0 { "box" } else { "sphere" };
            json!({"id": format!("body_{i}"), "position": [x, 2.0 + (i % 5) as f32, z],
                "components": {"mesh": {"shape": shape, "size": [0.8, 0.8, 0.8], "color": "#d9893c"}, "rigidbody": {"kind": "dynamic"}, "collider": {}}})
        } else if i < s.bodies + s.scripts {
            json!({"id": format!("spin_{i}"), "position": [x, 0.6, z],
                "components": {"mesh": {"shape": "cylinder", "size": [0.6, 1.2, 0.6], "color": "#4a7fd9"}, "collider": {}, "script": {"path": "scripts/spin.rhai"}}})
        } else {
            json!({"id": format!("prop_{i}"), "position": [x, 0.4, z], "components": {"mesh": {"shape": "cone", "size": [0.6, 0.8, 0.6], "color": "#3f9d5a"}}})
        };
        objs.push(o);
    }
    json!({"settings": {"sky_color": "#8fd0f5"}, "objects": objs})
}

/// Grava um projeto completo com a cena de estresse em `root`.
pub fn write_project(root: &Path, s: Stress) -> Res<()> {
    let project = json!({"name": "Estresse", "bundle_id": "com.forja.bench", "start_scene": "main"});
    ops::write(&root.join("forja.json"), &serde_json::to_string_pretty(&project).unwrap())?;
    ops::write(&root.join("scenes/main.scene.json"), &serde_json::to_string(&scene(s)).unwrap())?;
    ops::write(&root.join("scripts/spin.rhai"), SPIN)
}

/// Projeto grande de referencia (docs/LEVE.md): a cena principal com 10 mil objetos, 60 cenas de mil e 200 scripts.
pub const BIG: Stress = Stress { objects: 10_000, bodies: 600, scripts: 1000 };
pub const BIG_SCENES: u32 = 60;
pub const BIG_SCRIPTS: u32 = 200;
pub fn write_big(root: &Path) -> Res<()> {
    write_project(root, BIG)?;
    let spread = |s: Stress| {
        let mut v = scene(s);
        for (i, o) in v["objects"].as_array_mut().unwrap().iter_mut().enumerate() {
            if let Some(p) = o.pointer_mut("/components/script/path") { *p = format!("scripts/s{}.rhai", i as u32 % BIG_SCRIPTS).into(); }
        }
        // Passa pela cena de verdade, para o arquivo sair igual ao que o editor grava.
        serde_json::from_value::<crate::Scene>(v).map_err(|e| e.to_string())
    };
    ops::save_scene(root, "main", &spread(BIG)?)?;
    let small = spread(Stress { objects: 1000, bodies: 50, scripts: 100 })?;
    for k in 0..BIG_SCENES { ops::save_scene(root, &format!("fase{k}"), &small)?; }
    // Scripts do tamanho de um de verdade: as funcoes extras so pesam na leitura e na checagem.
    let extra: String = (0..40).map(|j| format!("fn conta_{j}(a) {{ let x = a + {j}; if x > 10 {{ x -= 1; }} x }}\n")).collect();
    for k in 0..BIG_SCRIPTS { ops::write(&root.join(format!("scripts/s{k}.rhai")), &format!("{SPIN}{extra}"))?; }
    std::fs::remove_file(root.join("scripts/spin.rhai")).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cena_de_estresse_tem_as_quantidades_pedidas() {
        let v = scene(Stress::default());
        let s: crate::Scene = serde_json::from_value(v).expect("a cena gerada precisa ser uma cena valida");
        let count = |p: &str| s.objects.iter().filter(|o| o.id.starts_with(p)).count();
        assert_eq!((count("body_"), count("spin_"), count("prop_")), (600, 300, 600));
        assert!(s.objects.iter().filter(|o| o.id.starts_with("body_")).all(|o| o.components.rigidbody.is_some()));
    }

    #[test]
    fn projeto_gravado_abre_e_passa_na_validacao() {
        let dir = std::env::temp_dir().join(format!("forja-bench-core-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        write_project(&dir, Stress { objects: 50, bodies: 20, scripts: 10 }).unwrap();
        let scene = ops::load_scene(&dir, "main").unwrap();
        let errors: Vec<_> = crate::validate::validate(&dir, &scene).into_iter().filter(|i| i.level == "error").collect();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(errors.is_empty(), "{errors:?}");
    }
}
