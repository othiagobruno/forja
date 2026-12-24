//! Troca de cena com comandos na fila: um sistema do Update que deixa um comando para um objeto da cena (o Bevy aplica
//! no fim do passo) nao pode cair no objeto que a troca acabou de apagar. Antes a troca rodava no meio do Update e, quando
//! a ordem dos sistemas punha o comando antes dela, o motor fechava com "Entity despawned" (no celular, 3 de 5 aberturas
//! do menu para a oficina). Aqui um sistema poe um componente em todos os objetos a cada quadro, como qualquer sistema do
//! Bevy ou do jogo, e o bot troca de cena a cada 2 a 5 quadros com o modelo ainda carregando (troca de modelo no mesmo
//! passo), com tela, botao e texto animando.
use bevy::prelude::*;
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

#[derive(Component)]
struct Touched;

fn scene(mark: &str) -> Vec<Value> {
    vec![
        json!({"id": mark, "components": {}}),
        json!({"id": "camera", "position": [0, 2, 6], "components": {"camera": {}}}),
        json!({"id": "figura", "components": {"model": {"path": "models/figure.glb"}}}),
        json!({"id": "tela", "components": {"panel": {"anchor": "center", "size": [300, 200], "color": "#203040"}}}),
        json!({"id": "titulo", "parent": "tela", "components": {"text": {"text": "Oficina", "size": 28, "anchor": "top"}}}),
        json!({"id": "botao", "parent": "tela", "components": {"button": {"action": "ir", "label": "Ir", "anchor": "bottom", "size": [140, 50]}}}),
    ]
}

const BOT: &str = r#"fn on_update(dt) {
    let n = get_var("n", 0) + 1; set_var("n", n);
    try { set_model("figura", if n % 2 == 0 { "models/figure.glb" } else { "models/other.glb" }); } catch {}
    try { ui_to("tela", #{offset: [0, -20], alpha: 0.6, scale: 1.1}, 0.3); } catch {}
    try { set_text("titulo", "Oficina " + n); } catch {}
    // Item dentro de outro escondido no passo da troca: o Update guarda como ele era (comando Folded, a queda do celular).
    try { set_visible("titulo", n % 2 == 0); set_visible("botao", n % 3 != 0); } catch {}
    if n < 220 && n >= get_var("next", 2) {
        let k = get_var("trocas", 0) + 1; set_var("trocas", k);
        let gaps = [2, 3, 5, 4, 2, 5, 3]; set_var("next", n + gaps[k % 7]);
        load_scene(if k % 2 == 0 { "a" } else { "b" });
    }
}"#;

#[test]
fn scene_switch_with_commands_queued_for_the_old_scene() {
    let root = std::env::temp_dir().join(format!("forja-troca-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Troca", "com.teste.troca").unwrap();
    let models = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/animation/models/figure.glb");
    std::fs::create_dir_all(root.join("models")).unwrap();
    std::fs::copy(&models, root.join("models/figure.glb")).unwrap();
    std::fs::copy(&models, root.join("models/other.glb")).unwrap();
    for n in ["a", "b"] {
        let mut s = ops::load_scene(&root, "main").unwrap();
        s.objects.clear();
        ops::upsert(&mut s, &scene(&format!("so_{n}"))).unwrap();
        ops::save_scene(&root, n, &s).unwrap();
    }
    let mut p: Value = serde_json::from_str(&std::fs::read_to_string(root.join("forja.json")).unwrap()).unwrap();
    p["start_scene"] = json!("a");
    ops::write(&root.join("forja.json"), &serde_json::to_string_pretty(&p).unwrap()).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let plan = RunPlan { frames: 300, bot: Some(BOT.into()), expect: vec!["get_var(\"trocas\") >= 40".into()], ..Default::default() };
    forja_runtime::auto::run_with(&root, plan, &out, |app| {
        app.add_systems(Update, |mut c: Commands, objs: Query<Entity, With<forja_runtime::Obj>>| {
            for e in &objs { c.entity(e).insert(Touched); }
        });
    });
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{r:#}");
}

/// A scene that opens is covered while it warms up (on phones, until its shaders are made), with the game's time stopped,
/// and the cover never reaches a frame of the game. The tests make shaders inside the frame and have no cover by themselves:
/// here it is turned on, and each warm-up keeps the 6 frames it always had, at the first scene and after a switch.
#[test]
fn a_scene_opens_covered_until_it_starts() {
    use forja_runtime::Flow;
    use std::sync::{Arc, Mutex};
    let root = std::env::temp_dir().join(format!("forja-cover-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Cover", "com.test.cover").unwrap();
    let models = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/animation/models/figure.glb");
    std::fs::create_dir_all(root.join("models")).unwrap();
    std::fs::copy(&models, root.join("models/figure.glb")).unwrap();
    for n in ["a", "b"] {
        let mut s = ops::load_scene(&root, "main").unwrap();
        s.objects.clear();
        ops::upsert(&mut s, &scene(&format!("so_{n}"))).unwrap();
        ops::save_scene(&root, n, &s).unwrap();
    }
    let mut p: Value = serde_json::from_str(&std::fs::read_to_string(root.join("forja.json")).unwrap()).unwrap();
    p["start_scene"] = json!("a");
    ops::write(&root.join("forja.json"), &serde_json::to_string_pretty(&p).unwrap()).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let bot = r#"fn on_update(dt) { let n = get_var("n", 0) + 1; set_var("n", n); if n == 5 { load_scene("b"); } }"#;
    // Each frame, at its end: the step of the scene (loading, warm-up, game), the covers, and whether the time is stopped.
    let seen: Arc<Mutex<Vec<(char, usize, bool)>>> = Default::default();
    let mine = seen.clone();
    let plan = RunPlan { frames: 20, bot: Some(bot.into()), ..Default::default() };
    forja_runtime::auto::run_with(&root, plan, &out, move |app| {
        app.insert_resource(forja_runtime::compiling::WarmCover(true));
        app.add_systems(Last, move |flow: Res<Flow>, names: Query<&Name>, time: Res<Time<Virtual>>| {
            let step = match &*flow { Flow::Warmup(_) => 'w', Flow::Running => 'g', _ => 'l' };
            let covers = names.iter().filter(|n| n.as_str() == "warm-up cover").count();
            mine.lock().unwrap().push((step, covers, time.is_paused()));
        });
    });
    let _ = std::fs::remove_dir_all(&root);
    let seen = seen.lock().unwrap();
    for (i, &(step, covers, stopped)) in seen.iter().enumerate() {
        match step {
            'w' => assert!(covers == 1 && stopped, "frame {i}, warm-up: {covers} covers, time stopped {stopped}"),
            _ => assert_eq!(covers, 0, "frame {i}, step {step}"),
        }
    }
    // The cover goes away in the frame the game starts: its time runs from that frame on (the plan stops it at its end).
    for (i, w) in seen.windows(2).enumerate().filter(|(_, w)| w[0].0 == 'w' && w[1].0 != 'w') {
        assert!(w[1].0 == 'g' && !w[1].2, "frame {}, after the warm-up: step {}, time stopped {}", i + 1, w[1].0, w[1].2);
    }
    let warmups: Vec<usize> = seen.split(|x| x.0 != 'w').map(|r| r.len()).filter(|&n| n > 0).collect();
    assert_eq!(warmups, [6, 6], "the frames of each warm-up (first scene, then the switch)");
    assert!(seen.iter().filter(|x| x.0 == 'g').count() >= 20, "the game ran");
}

/// A game with a launch screen in forja.json (`splash`) shows it from the first frame until the first scene starts: no black
/// frame while the files come or the shaders are made, and nothing of it in the game.
#[test]
fn the_launch_screen_stays_until_the_first_scene_starts() {
    use forja_runtime::Flow;
    use std::sync::{Arc, Mutex};
    let root = std::env::temp_dir().join(format!("forja-launch-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Launch", "com.test.launch").unwrap();
    std::fs::copy(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/screens/images/button_frame.png"), root.join("images/logo.png")).unwrap();
    let mut p: Value = serde_json::from_str(&std::fs::read_to_string(root.join("forja.json")).unwrap()).unwrap();
    p["splash"] = json!({"color": "#204060", "image": "images/logo.png"});
    ops::write(&root.join("forja.json"), &serde_json::to_string_pretty(&p).unwrap()).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    // Each frame, at its end: whether the game runs, the launch screens, their cameras and all the cameras of the window.
    type Seen = Vec<(bool, usize, usize, usize)>;
    let seen: Arc<Mutex<Seen>> = Default::default();
    let mine = seen.clone();
    forja_runtime::auto::run_with(&root, RunPlan { frames: 5, ..Default::default() }, &out, move |app| {
        app.insert_resource(forja_runtime::compiling::WarmCover(true));
        app.add_systems(Last, move |flow: Res<Flow>, names: Query<&Name>, cameras: Query<(), With<Camera>>| {
            let count = |n: &str| names.iter().filter(|x| x.as_str() == n).count();
            mine.lock().unwrap().push((matches!(*flow, Flow::Running), count("launch screen"), count("launch screen camera"), cameras.iter().count()));
        });
    });
    let _ = std::fs::remove_dir_all(&root);
    let seen = seen.lock().unwrap();
    let start = seen.iter().position(|x| x.0).expect("the game ran");
    assert!(start >= 6, "at least the frames of the warm-up came before the game");
    for (i, &(_, screens, own, cameras)) in seen[..start].iter().enumerate() {
        assert!(screens == 1 && own <= 1 && cameras >= 1, "frame {i}, opening: {screens} launch screens, {own} cameras of its own, {cameras} in all");
    }
    assert_eq!(seen[0].2, 1, "with no scene yet, it brings its own camera");
    assert_eq!(seen[start - 1].2, 0, "in the warm-up the camera of the scene draws it");
    for (i, x) in seen[start..].iter().enumerate() { assert_eq!((x.1, x.2), (0, 0), "frame {i} of the game"); }
}
