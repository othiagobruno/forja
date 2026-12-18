//! Cena de estresse para `forja bench`: muitos objetos, corpos e scripts, sempre iguais, para comparar
//! o desempenho do motor antes e depois de cada mudanca (docs/REAL_TIME.md §2).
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

/// Projeto grande de referencia (docs/LIGHTWEIGHT.md): a cena principal com 10 mil objetos, 60 cenas de mil e 200 scripts.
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

/// Prova de escala (`forja bench midia`, docs/BENCH.md): um projeto com muitos modelos, texturas e sons,
/// copiados dos arquivos reais do repositorio, em tres cenas de tamanho crescente.
#[derive(Clone, Copy, Debug)]
pub struct Media { pub models: u32, pub textures: u32, pub sounds: u32 }
impl Default for Media { fn default() -> Self { Self { models: 80, textures: 900, sounds: 250 } } }

/// Cenas da prova: nome, peso na divisao das texturas e dos sons (cada cena usa a sua fatia, entao o projeto
/// inteiro e usado), fracao dos modelos que aparece e quantos objetos.
pub const MEDIA_SCENES: [(&str, u32, f32, u32); 3] = [("pequena", 1, 0.125, 200), ("media", 3, 0.5, 1000), ("cheia", 5, 1.0, 3000)];
pub fn media_model(i: u32) -> String { format!("models/m{i:03}.glb") }
pub fn media_texture(i: u32) -> String { format!("textures/t{i:03}.png") }
pub fn media_sound(i: u32) -> String { format!("sounds/s{i:03}.wav") }
/// Lado de cada textura, em pixels: metade pequena, poucas grandes, como num jogo de celular.
pub fn media_texture_side(i: u32) -> u32 { match i % 20 { 0..=9 => 256, 10..=15 => 512, 16..=18 => 1024, _ => 2048 } }

/// Fatia `[ini, fim)` de `total` que a cena `k` usa, pelo peso de cada cena.
fn slice(total: u32, k: usize) -> (u32, u32) {
    let sum: u32 = MEDIA_SCENES.iter().map(|s| s.1).sum();
    let before: u32 = MEDIA_SCENES[..k].iter().map(|s| s.1).sum();
    (total * before / sum, total * (before + MEDIA_SCENES[k].1) / sum)
}

/// Cena `k` da prova de escala: modelos repetidos, caixas com textura (todas as da fatia), sons e alguns scripts.
pub fn media_scene(m: Media, k: usize) -> Value {
    let (_, _, part, n) = MEDIA_SCENES[k];
    let (t0, t1) = slice(m.textures, k);
    let (s0, s1) = slice(m.sounds, k);
    let models = ((m.models as f32 * part).ceil() as u32).clamp(1, m.models.max(1));
    let side = (n as f32).sqrt().ceil() as u32;
    let half = side as f32 * 1.5;
    let mut objs = vec![
        json!({"id": "camera", "position": [0.0, half * 0.8, half * 1.4], "rotation": [-30.0, 0.0, 0.0], "components": {"camera": {"fov": 60.0}}}),
        json!({"id": "sun", "rotation": [-50.0, 30.0, 0.0], "components": {"light": {"kind": "directional", "intensity": 6000.0, "shadows": true}}}),
        json!({"id": "ground", "components": {"mesh": {"shape": "plane", "size": [half * 2.0 + 6.0, 1.0, half * 2.0 + 6.0], "color": "#7a7f86"}}}),
    ];
    let (mut tex, mut snd) = (t0, s0);
    for i in 0..n {
        let (x, z) = ((i % side) as f32 * 3.0 - half, (i / side) as f32 * 3.0 - half);
        let mut c = if i % 2 == 0 {
            json!({"model": {"path": media_model(i / 2 % models)}})
        } else {
            let t = if t1 > t0 { let t = tex; tex = if tex + 1 < t1 { tex + 1 } else { t0 }; Some(media_texture(t)) } else { None };
            json!({"mesh": {"shape": if i % 3 == 0 { "sphere" } else { "box" }, "size": [1.2, 1.2, 1.2], "texture": t}})
        };
        // Sons baixinhos: entram na carga e na mistura sem fazer barulho na sala.
        if i % 3 == 1 && snd < s1 { c["audio"] = json!({"path": media_sound(snd), "volume": 0.02, "looped": true}); snd += 1; }
        if i % 8 == 5 { c["script"] = json!({"path": "scripts/spin.rhai"}); }
        objs.push(json!({"id": format!("peca_{i}"), "position": [x, 0.6, z], "components": c}));
    }
    json!({"settings": {"sky_color": "#9cc7e8"}, "objects": objs})
}

/// Percurso da prova da cena pela camera (peca 20): uma faixa muito maior que a tela, com as texturas, os modelos e
/// os sons em ordem ao longo dela (cada trecho usa os seus), e a camera anda de ponta a ponta em `PATH_SECONDS`.
pub const PATH_SCENE: &str = "percurso";
pub const PATH_LENGTH: f32 = 1200.0;
pub const PATH_SECONDS: f32 = 30.0;
/// Variacoes do percurso para medir cada parte da peca 20: sem regioes (recorte pela visao e oclusao), com regioes
/// (size, load, sleep de `settings.regions`) e com regioes mais objetos longe dormindo.
pub const PATH_VARIANTS: [(&str, Option<[f32; 3]>); 3] = [(PATH_SCENE, None), ("percurso_regioes", Some([64.0, 160.0, 0.0])), ("percurso_dormir", Some([64.0, 160.0, 60.0]))];
const PATH_COLS: u32 = 12;
const PATH_STEP: f32 = 4.0;
pub fn media_path_scene(m: Media) -> Value {
    let rows = (PATH_LENGTH / PATH_STEP) as u32;
    let start = PATH_LENGTH / 2.0;
    let mut objs = vec![
        json!({"id": "camera", "position": [0.0, 10.0, start + 10.0], "rotation": [-20.0, 0.0, 0.0],
            "components": {"camera": {"fov": 60.0}, "script": {"path": format!("scripts/{PATH_SCENE}.rhai")}}}),
        json!({"id": "sun", "rotation": [-50.0, 30.0, 0.0], "components": {"light": {"kind": "directional", "intensity": 6000.0, "shadows": true}}}),
        json!({"id": "ground", "components": {"mesh": {"shape": "plane", "size": [PATH_COLS as f32 * PATH_STEP + 8.0, 1.0, PATH_LENGTH + 40.0], "color": "#7a7f86"}}}),
    ];
    let meshes = rows * PATH_COLS / 2;
    for r in 0..rows {
        let z = start - r as f32 * PATH_STEP;
        for c in 0..PATH_COLS {
            let i = r * PATH_COLS + c;
            let x = (c as f32 - (PATH_COLS - 1) as f32 / 2.0) * PATH_STEP;
            let mut comp = if i.is_multiple_of(2) {
                json!({"model": {"path": media_model(r * m.models / rows)}})
            } else {
                json!({"mesh": {"shape": if i.is_multiple_of(3) { "sphere" } else { "box" }, "size": [1.6, 1.6, 1.6], "texture": media_texture(i / 2 * m.textures / meshes)}})
            };
            if c == 3 { comp["audio"] = json!({"path": media_sound(r * m.sounds / rows), "volume": 0.02, "looped": true}); }
            if i % 8 == 5 { comp["script"] = json!({"path": "scripts/spin.rhai"}); }
            objs.push(json!({"id": format!("peca_{i}"), "position": [x, 0.8, z], "components": comp}));
        }
    }
    json!({"settings": {"sky_color": "#9cc7e8"}, "objects": objs})
}
fn path_script() -> String {
    let start = PATH_LENGTH / 2.0 + 10.0;
    let speed = (PATH_LENGTH + 20.0) / PATH_SECONDS;
    format!("// Anda de ponta a ponta do percurso, em linha reta e sempre na mesma velocidade ({speed:.1} m/s).\n\
fn on_start() {{ this.z = {start:.1}; }}\n\
fn on_update(dt) {{ this.z -= {speed:.4} * dt; set_position(this.id, 0.0, 10.0, this.z); }}\n")
}

/// Grava o projeto da prova de escala em `root`, menos os arquivos de midia (quem chama copia os reais).
pub fn write_media(root: &Path, m: Media) -> Res<()> {
    let project = json!({"name": "Escala", "bundle_id": "com.forja.escala", "start_scene": MEDIA_SCENES[0].0});
    ops::write(&root.join("forja.json"), &serde_json::to_string_pretty(&project).unwrap())?;
    for (k, (name, ..)) in MEDIA_SCENES.iter().enumerate() {
        let scene = serde_json::from_value::<crate::Scene>(media_scene(m, k)).map_err(|e| e.to_string())?;
        ops::save_scene(root, name, &scene)?;
    }
    for (name, regions) in PATH_VARIANTS {
        let mut v = media_path_scene(m);
        if let Some([size, load, sleep]) = regions { v["settings"]["regions"] = json!({"size": size, "load": load, "sleep": sleep}); }
        ops::save_scene(root, name, &serde_json::from_value::<crate::Scene>(v).map_err(|e| e.to_string())?)?;
    }
    ops::write(&root.join(format!("scripts/{PATH_SCENE}.rhai")), &path_script())?;
    ops::write(&root.join("scripts/spin.rhai"), SPIN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prova_de_escala_usa_todas_as_texturas_e_sons() {
        let m = Media::default();
        let (mut tex, mut snd, mut models) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
        for (k, (.., objects)) in MEDIA_SCENES.iter().enumerate() {
            let s: crate::Scene = serde_json::from_value(media_scene(m, k)).expect("cena valida");
            assert_eq!(s.objects.len() as u32, objects + 3);
            for c in s.objects.iter().map(|o| &o.components) {
                tex.extend(c.mesh.as_ref().and_then(|x| x.texture.clone()));
                snd.extend(c.audio.as_ref().map(|x| x.path.clone()));
                models.extend(c.model.as_ref().map(|x| x.path.clone()));
            }
        }
        assert_eq!((tex.len(), snd.len(), models.len()), (900, 250, 80));
        assert_eq!((0..900).filter(|i| media_texture_side(*i) == 2048).count(), 45);
    }

    #[test]
    fn percurso_usa_toda_a_midia_em_ordem_ao_longo_do_caminho() {
        let s: crate::Scene = serde_json::from_value(media_path_scene(Media::default())).expect("cena valida");
        let num = |p: &str| p.trim_start_matches(|c: char| !c.is_ascii_digit()).trim_end_matches(|c: char| !c.is_ascii_digit()).parse::<u32>().unwrap();
        let (mut tex, mut snd, mut models, mut last) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new(), std::collections::BTreeSet::new(), (f32::MAX, 0));
        for o in &s.objects {
            let c = &o.components;
            if let Some(t) = c.mesh.as_ref().and_then(|x| x.texture.as_ref()) {
                // Quem vem depois no caminho (z menor) nunca usa textura de antes: cada trecho tem as suas.
                assert!(o.position[2] <= last.0 && num(t) >= last.1, "{} {t}", o.id);
                last = (o.position[2], num(t));
                tex.insert(t.clone());
            }
            snd.extend(c.audio.as_ref().map(|x| x.path.clone()));
            models.extend(c.model.as_ref().map(|x| x.path.clone()));
        }
        assert_eq!((tex.len(), snd.len(), models.len()), (900, 250, 80));
        assert!(path_script().contains("set_position"));
    }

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
