//! Animacao de um modelo usada em outro (animations_from), no `forja run`, sem janela.
//! Com `FORJA_RETARGET=<pasta>` (passos.glb so com animacoes e os personagens samba.glb, mixamo.glb e zumbi.glb,
//! convertidos do Mixamo pelo forja_import) roda tambem a multidao de 40 pedestres. `FORJA_FOTOS=pasta` grava fotos.
use forja_core::{RunPlan, ops, validate::validate};
use serde_json::{Value, json};
use std::path::Path;

fn run(name: &str, frames: u32, files: &[(&Path, &str)], objects: Value, script: &str, expect: &[&str], shots: Vec<u32>) -> (Value, Vec<String>) {
    let root = std::env::temp_dir().join(format!("forja-retarget-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Retarget", "com.teste.retarget").unwrap();
    std::fs::create_dir_all(root.join("models")).unwrap();
    for (from, to) in files { std::fs::write(root.join("models").join(to), std::fs::read(from).unwrap()).unwrap(); }
    let mut s = ops::load_scene(&root, "main").unwrap();
    ops::upsert(&mut s, objects.as_array().unwrap()).unwrap();
    ops::write(&root.join("scripts/j.rhai"), script).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    let issues = validate(&root, &s).into_iter().filter(|i| i.level == "error").map(|i| format!("{} {}", i.code, i.message)).collect();
    let pictures = std::env::var_os("FORJA_FOTOS").map(std::path::PathBuf::from);
    let out = pictures.as_ref().map_or(root.join("out"), |p| p.join(name));
    std::fs::create_dir_all(&out).unwrap();
    let screenshots = if pictures.is_some() { shots } else { vec![] };
    forja_runtime::auto::run(&root, RunPlan { frames, screenshots, expect: expect.iter().map(|s| s.to_string()).collect(), ..Default::default() }, &out);
    let report = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    (report, issues)
}

/// O robo de teste sem as animacoes dele: um .glb so com malha e esqueleto.
fn without_animations(glb: &[u8]) -> Vec<u8> {
    let n = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
    let mut j: Value = serde_json::from_slice(&glb[20..20 + n]).unwrap();
    j.as_object_mut().unwrap().remove("animations");
    let mut js = serde_json::to_vec(&j).unwrap();
    while !js.len().is_multiple_of(4) { js.push(b' '); }
    let rest = &glb[20 + n..];
    let mut out = b"glTF".to_vec();
    out.extend(2u32.to_le_bytes());
    out.extend(((12 + 8 + js.len() + rest.len()) as u32).to_le_bytes());
    out.extend((js.len() as u32).to_le_bytes());
    out.extend(0x4E4F_534Au32.to_le_bytes());
    out.extend(js);
    out.extend(rest);
    out
}

#[test]
fn model_without_animations_plays_the_ones_from_another_file() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let robo = data.join("robot.glb");
    let bare = std::env::temp_dir().join(format!("forja-boneco-{}.glb", std::process::id()));
    std::fs::write(&bare, without_animations(&std::fs::read(&robo).unwrap())).unwrap();
    let objects = json!([{"id": "camera", "position": [2.6, 2.2, -4.2], "rotation": [-14, 148, 0]},
        {"id": "a", "components": {"model": {"path": "models/boneco.glb", "animations_from": ["models/robo.glb"]}, "script": {"path": "scripts/j.rhai"}}}]);
    let script = r#"fn on_start() { play_once("a", "pular", 0.1); } fn on_animation_end(n) { set_var("end", n); set_var("when", time()); }"#;
    let (r, issues) = run("sem-animacao", 120, &[(&robo, "robo.glb"), (&bare, "boneco.glb")], objects, script, &["get_var(\"end\") == \"pular\"", "get_var(\"when\") > 0.4 && get_var(\"when\") < 1.4"], vec![20, 40]);
    let _ = std::fs::remove_file(&bare);
    assert!(issues.is_empty(), "{issues:?}");
    assert_eq!(r["ok"], true, "{:#}", r);
}

/// The scene waits for the animations of the other file while it loads, and never opens with them still on the way.
#[test]
fn a_scene_opens_with_the_animations_of_another_file_ready() {
    use bevy::prelude::{AnimationClip, AssetServer, Assets, Res, ResMut};
    use forja_runtime::{Flow, retarget::{Shared, State}};
    use std::sync::{Arc, Mutex};
    let root = std::env::temp_dir().join(format!("forja-retarget-open-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Retarget", "com.teste.retarget").unwrap();
    std::fs::create_dir_all(root.join("models")).unwrap();
    let robot = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/robot.glb")).unwrap();
    std::fs::write(root.join("models/robot.glb"), &robot).unwrap();
    std::fs::write(root.join("models/bare.glb"), without_animations(&robot)).unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    ops::upsert(&mut s, &[json!({"id": "a", "components": {"model": {"path": "models/bare.glb", "animations_from": ["models/robot.glb"]}}})]).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    // Was it on the way while the scene loaded, and after it opened?
    let seen: Arc<Mutex<(bool, bool)>> = Default::default();
    let (mine, disk) = (seen.clone(), root.clone());
    forja_runtime::auto::run_with(&root, RunPlan { frames: 10, ..Default::default() }, &root.join("out"), move |app| {
        app.add_systems(bevy::app::Last, move |flow: Res<Flow>, server: Res<AssetServer>, mut clips: ResMut<Assets<AnimationClip>>, mut shared: ResMut<Shared>| {
            let mut seen = mine.lock().unwrap();
            match &*flow {
                Flow::Files { moves, .. } => seen.0 |= !moves.is_empty(),
                Flow::Warmup(_) | Flow::Running => seen.1 |= matches!(shared.get(&server, &mut clips, Some(&disk), "models/bare.glb", "models/robot.glb"), State::Wait),
                _ => {}
            }
        });
    });
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(*seen.lock().unwrap(), (true, false), "animations on the way (while the scene loads, after it opened)");
}

#[test]
fn unknown_animation_lists_the_names_from_both_files() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let robo = data.join("robot.glb");
    let bare = std::env::temp_dir().join(format!("forja-boneco2-{}.glb", std::process::id()));
    std::fs::write(&bare, without_animations(&std::fs::read(&robo).unwrap())).unwrap();
    let objects = json!([{"id": "a", "components": {"model": {"path": "models/boneco.glb", "animations_from": ["models/robo.glb"]}, "script": {"path": "scripts/j.rhai"}}}]);
    let (r, _) = run("nome-errado", 3, &[(&robo, "robo.glb"), (&bare, "boneco.glb")], objects, r#"fn on_start() { play_animation("a", "voar"); }"#, &[], vec![]);
    let _ = std::fs::remove_file(&bare);
    let errors = r["errors"].to_string();
    assert!(errors.contains("voar") && errors.contains("pular"), "{errors}");
}

/// 40 pedestres de 3 corpos diferentes, todos com o mesmo arquivo de animacoes.
#[test]
fn crowd_of_forty_shares_one_animation_file() {
    let Some(dir) = std::env::var_os("FORJA_RETARGET").map(std::path::PathBuf::from) else { eprintln!("FORJA_RETARGET nao definido: multidao pulada"); return };
    let files: Vec<(std::path::PathBuf, &str)> = ["passos.glb", "samba.glb", "mixamo.glb", "zumbi.glb"].iter().map(|f| (dir.join(f), *f)).collect();
    let files: Vec<(&Path, &str)> = files.iter().map(|(p, f)| (p.as_path(), *f)).collect();
    // Comparacao justa: os mesmos 40 corpos e as mesmas fotos, uma vez com a animacao do proprio arquivo e outra
    // com o arquivo dividido. O zumbi nao tem animacao propria, entao a conta usa so os outros dois.
    let crowd = |shared: bool, bodies: &[&str]| {
        let mut o = vec![json!({"id": "camera", "position": [0, 9, 16], "rotation": [-28, 0, 0], "components": {"script": {"path": "scripts/j.rhai"}}}), json!({"id": "ground", "position": [0, -0.5, 0], "scale": [30, 1, 30]})];
        for i in 0..40 {
            let body = bodies[i % bodies.len()];
            let mut model = json!({"path": format!("models/{body}")});
            if shared { model["animations_from"] = json!(["models/passos.glb"]); model["animation"] = json!("walk"); } else { model["animation"] = json!("0"); }
            o.push(json!({"id": format!("p{i}"), "position": [(i % 8) as f32 * 2.0 - 7.0, 0, (i / 8) as f32 * 2.5 - 5.0], "components": {"model": model}}));
        }
        Value::Array(o)
    };
    let script = r#"
fn on_start() { for i in 0..40 { play_animation("p" + i, ["walk", "idle", "run", "dance", "hiphop"][i % 5]); } }
fn on_update(dt) { if time() > 2.0 && !get_var("troca", false) { set_var("troca", true); for i in 0..40 { play_animation("p" + i, ["dance", "walk", "hiphop", "idle", "run"][i % 5]); } } }"#;
    let two = ["samba.glb", "mixamo.glb"];
    let (own, _) = run("multidao-propria", 240, &files, crowd(false, &two), "", &[], vec![60, 180, 230]);
    let (same, _) = run("multidao-dividida", 240, &files, crowd(true, &two), "", &[], vec![60, 180, 230]);
    let (r, issues) = run("multidao", 240, &files, crowd(true, &["samba.glb", "mixamo.glb", "zumbi.glb"]), script, &["animation(\"p0\") == \"dance\"", "animation(\"p39\") == \"run\""], vec![60, 180, 230]);
    assert!(issues.is_empty(), "{issues:?}");
    assert_eq!(r["ok"], true, "{:#}", r);
    // Adaptar o arquivo a um corpo: feito uma vez por par, em segundo plano.
    let src = forja_runtime::retarget::parse(&std::fs::read(dir.join("passos.glb")).unwrap()).unwrap();
    for body in ["samba.glb", "mixamo.glb", "zumbi.glb"] {
        let dst = forja_runtime::retarget::Skel::new(&forja_runtime::retarget::parse(&std::fs::read(dir.join(body)).unwrap()).unwrap().json);
        let at = std::time::Instant::now();
        let a = forja_runtime::retarget::adapt(&src, &dst).unwrap();
        eprintln!("{body}: {} de {} ossos, {} animacoes adaptadas em {} ms", a.matched, a.bones, a.clips.len(), at.elapsed().as_millis());
    }
    let t = |x: &Value, k: &str| x["timing"][k].clone();
    eprintln!("40 com a animacao do proprio arquivo: animacao {} ms, quadro p50 {} ms, carga {} ms", t(&own, "animation_ms_avg"), own["timing"]["frame_ms"]["p50"], t(&own, "load_ms"));
    eprintln!("40 com o arquivo dividido:            animacao {} ms, quadro p50 {} ms, carga {} ms", t(&same, "animation_ms_avg"), same["timing"]["frame_ms"]["p50"], t(&same, "load_ms"));
    eprintln!("40 de 3 corpos, trocando animacoes:   animacao {} ms, quadro p50 {} ms, carga {} ms", t(&r, "animation_ms_avg"), r["timing"]["frame_ms"]["p50"], t(&r, "load_ms"));
}

/// Os 3 corpos lado a lado, na mesma animacao: nas fotos, os bracos e os pes tem de ficar iguais nos tres.
#[test]
fn three_bodies_walk_the_same_way() {
    let Some(dir) = std::env::var_os("FORJA_RETARGET").map(std::path::PathBuf::from) else { return };
    let files: Vec<(std::path::PathBuf, &str)> = ["passos.glb", "samba.glb", "mixamo.glb", "zumbi.glb"].iter().map(|f| (dir.join(f), *f)).collect();
    let files: Vec<(&Path, &str)> = files.iter().map(|(p, f)| (p.as_path(), *f)).collect();
    // De frente para a camera: parado, andando e correndo.
    let mut o = vec![json!({"id": "camera", "position": [0, 1.1, -5], "rotation": [0, 180, 0], "components": {"script": {"path": "scripts/j.rhai"}}}), json!({"id": "ground", "position": [0, -0.5, 0], "scale": [30, 1, 30]})];
    for (i, body) in ["samba.glb", "mixamo.glb", "zumbi.glb"].iter().enumerate() {
        o.push(json!({"id": format!("p{i}"), "position": [i as f32 * 1.4 - 1.4, 0, 0], "components": {"model": {"path": format!("models/{body}"), "animations_from": ["models/passos.glb"], "animation": "idle"}}}));
    }
    let script = r#"fn on_update(dt) { let a = if time() > 2.5 { "run" } else if time() > 1.2 { "walk" } else { "idle" }; for i in 0..3 { play_animation("p" + i, a); } }"#;
    let (r, issues) = run("trio", 200, &files, Value::Array(o), script, &["animation(\"p2\") == \"run\""], vec![50, 120, 190]);
    assert!(issues.is_empty(), "{issues:?}");
    assert_eq!(r["ok"], true, "{:#}", r);
}
