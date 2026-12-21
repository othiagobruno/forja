//! Peca 30: luz assada. Cena minuscula (chao, caixa e bola fixos, sol assado): o assado grava um arquivo por regiao e o
//! mapa, a caixa faz sombra no chao, a mesma cena sai identica em dois assados ao mesmo tempo, forma sem segundo UV vai
//! para a lista de fora sem travar o assado, e no jogo os objetos fixos ganham a luz e o sol para de somar a parte difusa
//! neles. Com regioes, a luz da regiao que sai e solta da memoria. Projeto antigo (luz/<cena>/, imagens .luz) ainda
//! acende, e assar de novo grava so os nomes novos. Sem limite por tempo.
use forja_core::{RunPlan, ops};
use serde_json::json;
use std::{path::{Path, PathBuf}, sync::{Arc, Mutex, atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering}}};

static N: AtomicU32 = AtomicU32::new(0);

fn project(objs: Vec<serde_json::Value>, regions: Option<serde_json::Value>) -> PathBuf {
    let root = std::env::temp_dir().join(format!("forja-luz-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Teste", "com.teste.luz").unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    s.objects.retain(|o| o.components.camera.is_some());
    ops::upsert(&mut s, &objs).unwrap();
    if let Some(r) = regions { s.settings.regions = Some(serde_json::from_value(r).unwrap()); }
    ops::save_scene(&root, "main", &s).unwrap();
    root
}

fn small() -> Vec<serde_json::Value> {
    vec![
        json!({"id": "chao", "static": true, "components": {"mesh": {"shape": "plane", "size": [12, 1, 12], "color": "#b0b0b0"}}}),
        json!({"id": "caixa", "static": true, "position": [0, 1, 0], "components": {"mesh": {"shape": "box", "size": [2, 2, 2], "color": "#c08060"}}}),
        json!({"id": "bola", "static": true, "position": [3, 1, 3], "components": {"mesh": {"shape": "sphere", "size": [1, 1, 1]}}}),
        json!({"id": "cano", "static": true, "position": [-3, 1, 3], "components": {"mesh": {"shape": "cylinder", "size": [1, 2, 1]}}}),
        json!({"id": "sol", "rotation": [-60, 20, 0], "components": {"light": {"kind": "directional", "intensity": 10000, "shadows": true, "baked": true}}}),
    ]
}

fn bake(root: &Path) -> forja_runtime::bake::Report {
    forja_runtime::bake::headless(root, "main", &AtomicBool::new(false), &AtomicU64::new(0)).expect("assado falhou")
}

/// Texels (RGB9E5) do retangulo de um objeto, em cor linear.
fn texels(root: &Path, id: &str) -> Vec<[f32; 3]> {
    let map = forja_core::lightmap::load(root, "main").expect("sem mapa");
    let e = &map.objects[id];
    let b = std::fs::read(root.join("lightmaps/main").join(&e.file)).unwrap();
    let u = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
    let (w, h) = (u(4) as f32, u(8) as f32);
    let (x0, y0, x1, y1) = ((e.rect[0] * w) as usize, (e.rect[1] * h) as usize, (e.rect[2] * w) as usize, (e.rect[3] * h) as usize);
    let mut out = vec![];
    for y in y0 + 1..y1 - 1 { for x in x0 + 1..x1 - 1 {
        let v = u(16 + (y * w as usize + x) * 4);
        let ex = 2f32.powi((v >> 27) as i32 - 15 - 9);
        out.push([(v & 511) as f32 * ex, ((v >> 9) & 511) as f32 * ex, ((v >> 18) & 511) as f32 * ex]);
    } }
    out
}

/// Light (linear) of one place of the image of an object, from 0 to 1 along the two sides of its square.
fn light_at(root: &Path, id: &str, u: f32, v: f32) -> [f32; 3] {
    let e = forja_core::lightmap::load(root, "main").unwrap().objects[id].clone();
    let b = std::fs::read(root.join("lightmaps/main").join(&e.file)).unwrap();
    let n = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
    let (w, h) = (n(4) as f32, n(8) as f32);
    let (x, y) = ((e.rect[0] + (e.rect[2] - e.rect[0]) * u) * w, (e.rect[1] + (e.rect[3] - e.rect[1]) * v) * h);
    let c = n(16 + (y as usize * w as usize + x as usize) * 4);
    std::array::from_fn(|i| ((c >> (9 * i)) & 511) as f32 * 2f32.powi((c >> 27) as i32 - 24))
}

/// The sun hits a red wall and a gray one. The floor beside each wall gets the color of that wall, whichever object comes first in the
/// scene: the light of every ray used to come back with the color and the direction of the first triangle of all.
#[test]
fn the_light_that_bounces_has_the_color_of_what_it_hits() {
    let wall = |id: &str, x: f32, color: &str| json!({"id": id, "static": true, "position": [x, 1.5, 0], "components": {"mesh": {"shape": "box", "size": [0.5, 3, 8], "color": color}}});
    for first in ["floor", "red", "gray"] {
        let mut objs = vec![
            json!({"id": "floor", "static": true, "components": {"mesh": {"shape": "plane", "size": [20, 1, 12], "color": "#b0b0b0"}}}),
            wall("red", -5.0, "#ff0000"), wall("gray", 5.0, "#b0b0b0"),
        ];
        objs.sort_by_key(|o| o["id"] != first);
        objs.push(json!({"id": "sun", "rotation": [-45, 90, 0], "components": {"light": {"kind": "directional", "intensity": 10000, "shadows": true, "baked": true}}}));
        let root = project(objs, None);
        bake(&root);
        // How red the floor is, 80 cm away from the side of each wall that is in the sun.
        let [red, gray] = [-4.0f32, 6.0].map(|x| { let c = light_at(&root, "floor", (x + 10.0) / 20.0, 0.5); c[0] / c[1] });
        println!("{first} first: red / green of the floor beside the red wall {red:.3}, beside the gray wall {gray:.3}");
        assert!(red > gray * 1.1, "{first} first: red / green of the floor beside the red wall {red}, beside the gray wall {gray}");
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[test]
fn assa_sombra_e_igual_nas_duas_vezes() {
    let (a, b) = (project(small(), None), project(small(), None));
    // Os dois assados ao mesmo tempo, disputando os nucleos: a saida tem de ser a mesma.
    let (ra, _rb) = std::thread::scope(|s| { let x = s.spawn(|| bake(&a)); let y = s.spawn(|| bake(&b)); (x.join().unwrap(), y.join().unwrap()) });
    assert_eq!(ra.files, vec!["all.lightmap".to_string()], "{ra:?}");
    assert_eq!(ra.objects, 3, "chao, caixa e bola: {ra:?}");
    assert!(ra.skipped.contains_key("cano"), "cilindro sem segundo UV fica de fora: {ra:?}");
    assert_eq!(std::fs::read(a.join("lightmaps/main/all.lightmap")).unwrap(), std::fs::read(b.join("lightmaps/main/all.lightmap")).unwrap(), "dois assados da mesma cena diferem");
    assert_eq!(std::fs::read(a.join("lightmaps/main/grid.lightmap")).unwrap(), std::fs::read(b.join("lightmaps/main/grid.lightmap")).unwrap(), "two light grids of the same scene differ");
    let map = forja_core::lightmap::load(&a, "main").unwrap();
    assert_eq!(map.hash, forja_core::lightmap::hash(&ops::load_scene(&a, "main").unwrap(), &Default::default()));
    // Sol de 10000 lux a 60 graus: chao aberto ~ 10000 * sin(60) / pi = 2757, mais o ceu e o rebote. Na sombra da
    // caixa, so o ceu e o rebote.
    let chao = texels(&a, "chao");
    let lum = |c: &[f32; 3]| (c[0] + c[1] + c[2]) / 3.0;
    let max = chao.iter().map(lum).fold(0.0, f32::max);
    let min = chao.iter().map(lum).fold(f32::MAX, f32::min);
    assert!((2757.0..4500.0).contains(&max), "chao no sol: {max}");
    assert!(min < max * 0.4, "sem sombra da caixa no chao: min {min}, max {max}");
    for r in [&a, &b] { let _ = std::fs::remove_dir_all(r); }
}

/// Quantos objetos ganharam o Lightmap, e se o sol e o ceu pararam de somar a parte difusa neles.
fn lit(root: &Path) -> (usize, bool, bool) {
    let got: Arc<Mutex<(usize, bool, bool)>> = Default::default();
    let g = got.clone();
    let plan: RunPlan = serde_json::from_value(json!({"frames": 10})).unwrap();
    forja_runtime::auto::run_with(root, plan, &root.join("out"), move |app| {
        app.insert_resource(forja_runtime::auto::Hook(Box::new(move |w| {
            let n = w.query::<&bevy::pbr::Lightmap>().iter(w).count();
            let sun = w.query::<&bevy::prelude::DirectionalLight>().iter(w).all(|d| !d.affects_lightmapped_mesh_diffuse);
            let amb = !w.resource::<bevy::prelude::GlobalAmbientLight>().affects_lightmapped_meshes;
            *g.lock().unwrap() = (n, sun, amb);
        })));
    });
    *got.lock().unwrap()
}

#[test]
fn no_jogo_os_fixos_ganham_a_luz() {
    let root = project(small(), None);
    bake(&root);
    let (n, sun, amb) = lit(&root);
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(n, 3, "chao, caixa e bola com Lightmap");
    assert!(sun && amb, "sol e ceu ainda somam a parte difusa nos fixos (sol {sun}, ceu {amb})");
}

#[test]
fn regiao_que_sai_solta_a_luz() {
    // Duas caixas fixas a 300 m uma da outra, regioes de 40 m; a camera vai de uma para a outra.
    let objs = vec![
        json!({"id": "perto", "static": true, "position": [0, 1, 0], "components": {"mesh": {"shape": "box", "size": [2, 2, 2]}}}),
        json!({"id": "longe", "static": true, "position": [300, 1, 0], "components": {"mesh": {"shape": "box", "size": [2, 2, 2]}}}),
        json!({"id": "sol", "rotation": [-60, 20, 0], "components": {"light": {"kind": "directional", "intensity": 10000, "baked": true}}}),
        json!({"id": "viagem", "tags": ["always"], "components": {"script": {"path": "scripts/viagem.rhai"}}}),
    ];
    let root = project(objs, Some(json!({"size": 40, "load": 60})));
    ops::write(&root.join("scripts/viagem.rhai"), "fn on_start() { after(0.5, \"ir\"); }\nfn ir() { set_position(\"camera\", 300.0, 5.0, 10.0); }\n").unwrap();
    let r = bake(&root);
    assert_eq!(r.files.len(), 2, "um arquivo por regiao: {r:?}");
    let map = forja_core::lightmap::load(&root, "main").unwrap();
    let (fp, fl) = (map.objects["perto"].file.clone(), map.objects["longe"].file.clone());
    let got: Arc<Mutex<Vec<(bool, bool)>>> = Default::default();
    let g = got.clone();
    // Each change of what is loaded, whatever the frame: how many frames a scene takes to open changes from one run to the next.
    let plan: RunPlan = serde_json::from_value(json!({"frames": 120})).unwrap();
    let (a, b) = (format!("lightmaps/main/{fp}"), format!("lightmaps/main/{fl}"));
    forja_runtime::auto::run_with(&root, plan, &root.join("out"), move |app| {
        let g2 = g.clone();
        let (a2, b2) = (a.clone(), b.clone());
        app.add_systems(bevy::app::Last, move |server: bevy::prelude::Res<bevy::asset::AssetServer>| {
            let now = (server.get_handle::<bevy::image::Image>(&a2).is_some(), server.get_handle::<bevy::image::Image>(&b2).is_some());
            let mut seen = g2.lock().unwrap();
            if seen.last() != Some(&now) { seen.push(now); }
        });
        app.insert_resource(forja_runtime::auto::Hook(Box::new(move |w| {
            let s = w.resource::<bevy::asset::AssetServer>();
            g.lock().unwrap().push((s.get_handle::<bevy::image::Image>(&a).is_some(), s.get_handle::<bevy::image::Image>(&b).is_some()));
        })));
    });
    let seen = got.lock().unwrap().clone();
    let _ = std::fs::remove_dir_all(&root);
    let first = seen.iter().find(|s| **s != (false, false));
    assert_eq!((first, seen.last()), (Some(&(true, false)), Some(&(false, true))), "light of the region (near, far), first and last: {seen:?}");
}

#[test]
fn projeto_antigo_ainda_acende_e_o_novo_assado_troca_os_nomes() {
    let root = project(small(), None);
    bake(&root);
    // Como um projeto de antes de 18/12: luz/main/mapa.lightmap.json e imagens .luz.
    let (new, old) = (root.join("lightmaps/main"), root.join("luz/main"));
    std::fs::create_dir_all(&old).unwrap();
    let mut map = forja_core::lightmap::load(&root, "main").unwrap();
    map.grid = None; // it did not exist then
    for e in map.objects.values_mut() {
        let to = e.file.replace(".lightmap", ".luz");
        std::fs::rename(new.join(&e.file), old.join(&to)).unwrap_or(());
        e.file = to;
    }
    ops::write(&old.join("mapa.lightmap.json"), &serde_json::to_string(&map).unwrap()).unwrap();
    std::fs::remove_dir_all(root.join("lightmaps")).unwrap();
    assert!(forja_core::lightmap::find(&root, "main").is_some_and(|(_, d)| d == "luz/main"), "mapa antigo nao achado");
    let scene = ops::load_scene(&root, "main").unwrap();
    assert!(!forja_core::validate::validate(&root, &scene).iter().any(|i| i.code == "lightmap_old"), "luz antiga em dia virou lightmap_old");
    let (n, sun, amb) = lit(&root);
    assert_eq!((n, sun, amb), (3, true, true), "projeto antigo: os fixos sem a luz assada");
    // Assar de novo grava so os nomes novos e tira a luz antiga da cena.
    bake(&root);
    assert!(root.join("lightmaps/main/map.lightmap.json").is_file() && root.join("lightmaps/main/all.lightmap").is_file());
    assert!(!root.join("luz").exists(), "a pasta luz/ ficou depois do assado novo");
    assert_eq!(lit(&root).0, 3);
    let _ = std::fs::remove_dir_all(&root);
}

/// A closed room of 6 boxes, with a rug on its floor and a panel under its ceiling that looks down, and a lawn outside in the sun.
/// The walls go a bit into the floor, the ceiling and each other: no ray gets out between two of them. `bounces`: in forja.json.
fn closed_room(inside: Vec<serde_json::Value>, bounces: Option<u32>) -> PathBuf {
    let wall = |id: &str, at: [f32; 3], size: [f32; 3]| json!({"id": id, "static": true, "position": at, "components": {"mesh": {"shape": "box", "size": size, "color": "#c0c0c0"}}});
    let sheet = |id: &str, at: [f32; 3], rotation: [f32; 3]| json!({"id": id, "static": true, "position": at, "rotation": rotation, "components": {"mesh": {"shape": "plane", "size": [2, 1, 2], "color": "#c0c0c0"}}});
    let mut objs = vec![
        wall("floor", [0.0, -0.25, 0.0], [6.0, 0.5, 6.0]), wall("ceiling", [0.0, 3.25, 0.0], [6.0, 0.5, 6.0]),
        wall("left", [-2.75, 1.5, 0.0], [0.5, 3.2, 6.0]), wall("right", [2.75, 1.5, 0.0], [0.5, 3.2, 6.0]),
        wall("back", [0.0, 1.5, -2.75], [5.2, 3.2, 0.5]), wall("front", [0.0, 1.5, 2.75], [5.2, 3.2, 0.5]),
        sheet("rug", [0.0, 0.01, 0.0], [0.0; 3]), sheet("panel", [0.0, 2.99, 0.0], [180.0, 0.0, 0.0]), sheet("lawn", [10.0, 0.0, 0.0], [0.0; 3]),
        json!({"id": "sun", "rotation": [-50, 30, 0], "components": {"light": {"kind": "directional", "intensity": 10000, "shadows": true, "baked": true}}}),
    ];
    objs.extend(inside);
    let root = project(objs, None);
    if let Some(n) = bounces {
        let f = root.join("forja.json");
        let mut p: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        p["lightmap"]["bounces"] = json!(n);
        ops::write(&f, &p.to_string()).unwrap();
    }
    bake(&root);
    root
}
/// Mean light (linear) of the image of an object.
fn mean(root: &Path, id: &str) -> f32 { let t = texels(root, id); t.iter().map(|c| c.iter().sum::<f32>() / 3.0).sum::<f32>() / t.len().max(1) as f32 }

/// None of the sky and of the sun gets into a closed room: its floor has no light, and the same floor outside has. Before, each ray
/// that hit a wall brought half of the light of the sky with it, and a closed room was never dark.
#[test]
fn a_closed_room_gets_none_of_the_sky() {
    let root = closed_room(vec![], None);
    let (rug, lawn) = (mean(&root, "rug"), mean(&root, "lawn"));
    println!("light of the rug inside {rug:.5}, of the lawn outside {lawn:.2}");
    assert!(lawn > 1.0 && rug < lawn * 0.002, "inside {rug}, outside {lawn}");
    let _ = std::fs::remove_dir_all(&root);
}

/// A lamp shines down in a closed room: the panel under the ceiling gets only light that bounced. Each bounce adds to the ones
/// before, on the panel and on the rug under the lamp, and the two together get less from each bounce than from the one before it.
/// One of them alone may not: the light goes from the floor to the ceiling and back.
#[test]
fn the_light_bounces_as_many_times_as_the_project_says() {
    let lamp = json!({"id": "lamp", "position": [0, 2.8, 0], "rotation": [-90, 0, 0], "components": {"light": {"kind": "spot", "intensity": 100000, "range": 20, "angle": 60, "shadows": true, "baked": true}}});
    let got = [1, 2, 3].map(|n| {
        let root = closed_room(vec![lamp.clone()], Some(n));
        let (panel, rug) = (mean(&root, "panel"), mean(&root, "rug"));
        println!("{n} bounces: panel under the ceiling {panel:.3}, rug under the lamp {rug:.2}");
        let _ = std::fs::remove_dir_all(&root);
        (panel, rug)
    });
    assert!(got[0].0 > 0.0 && (1..3).all(|i| got[i].0 > got[i - 1].0 && got[i].1 > got[i - 1].1), "(panel, rug): {got:?}");
    let both = got.map(|(panel, rug)| panel + rug);
    assert!(both[2] - both[1] < both[1] - both[0], "panel and rug together: {both:?}");
}
