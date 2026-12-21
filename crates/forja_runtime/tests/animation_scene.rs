//! Cena de teste neutra `test_scenes/animation` no `forja run`, sem janela: conjuntos de animacao trocaveis em 40 figuras
//! de 2 esqueletos, mao presa a uma manivela que gira e pes na rampa (IK de 2 ossos). `FORJA_FOTOS=pasta` grava
//! fotos. Tambem roda no terminal: `forja -p test_scenes/animation run "$(cat test_scenes/animation/proof.json)"`.
use forja_core::{RunPlan, validate::validate};
use serde_json::Value;
use std::path::Path;

fn root() -> std::path::PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/animation") }

fn run(name: &str, plan: RunPlan) -> Value {
    let pictures = std::env::var_os("FORJA_FOTOS").map(std::path::PathBuf::from);
    let out = pictures.as_ref().map_or_else(|| std::env::temp_dir().join(format!("forja-animacao-{name}-{}", std::process::id())), |p| p.join(name));
    std::fs::create_dir_all(&out).unwrap();
    // Deitado, como o projeto (orientation landscape).
    let plan = RunPlan { screenshots: if pictures.is_some() { plan.screenshots } else { vec![] }, screen: [960, 540], ..plan };
    forja_runtime::auto::run(&root(), plan, &out);
    let r = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    if pictures.is_none() { let _ = std::fs::remove_dir_all(&out); }
    r
}

fn clean(scene: &str) {
    let s = forja_core::ops::load_scene(&root(), scene).unwrap();
    let issues: Vec<String> = validate(&root(), &s).into_iter().filter(|i| i.level == "error").map(|i| format!("{} {}", i.code, i.message)).collect();
    assert!(issues.is_empty(), "{scene}: {issues:?}");
}

/// 40 figuras (2 esqueletos) com as mesmas animacoes, trocando de conjunto 3 vezes pelo script.
#[test]
fn forty_figures_swap_animation_sets() {
    clean("crowd");
    let plan: RunPlan = serde_json::from_str(&std::fs::read_to_string(root().join("proof.json")).unwrap()).unwrap();
    let r = run("crowd", RunPlan { screenshots: vec![90, 210, 330, 450], ..plan });
    assert_eq!(r["ok"], true, "{r:#}");
    assert!(r["errors"].as_array().is_none_or(Vec::is_empty), "{}", r["errors"]);
    let t = &r["timing"];
    eprintln!("multidao: quadro p50 {} ms, animacao {} ms, IK {} ms, carga {} ms", t["frame_ms"]["p50"], t["animation_ms_avg"], t["ik_ms_avg"], t["load_ms"]);
    // Cada conjunto e adaptado uma vez por corpo, em segundo plano, e dividido pelas 40 figuras.
    for body in ["figure.glb", "figure_tall.glb"] {
        let dst = forja_runtime::retarget::Skel::new(&forja_runtime::retarget::parse(&std::fs::read(root().join("models").join(body)).unwrap()).unwrap().json);
        for set in ["base", "happy", "tired"] {
            let src = forja_runtime::retarget::parse(&std::fs::read(root().join(format!("animations/{set}.glb"))).unwrap()).unwrap();
            let at = std::time::Instant::now();
            let a = forja_runtime::retarget::adapt(&src, &dst).unwrap();
            assert_eq!(a.matched, a.bones, "{body} {set}: nem todo osso casou");
            eprintln!("{body} + {set}: {} animacoes, {} de {} ossos, {:.1} ms", a.clips.len(), a.matched, a.bones, at.elapsed().as_secs_f32() * 1000.0);
        }
    }
}

/// Mao na manivela girando e pes na rampa: a ponta fica em cima do alvo.
#[test]
fn hand_follows_the_crank_and_feet_stand_on_the_ramp() {
    clean("main");
    let r = run("main", RunPlan { scene: Some("main".into()), frames: 300, screenshots: vec![60, 100, 140, 200, 260], ..Default::default() });
    assert_eq!(r["ok"], true, "{r:#}");
    assert!(r["errors"].as_array().is_none_or(Vec::is_empty), "{}", r["errors"]);
    let err = r["timing"]["ik_error_cm"].as_f64().expect("o IK nao rodou");
    assert!(err < 1.0, "a ponta ficou a {err} cm do alvo");
    eprintln!("main: IK {} ms por quadro, maior erro {err} cm", r["timing"]["ik_ms_avg"]);
}

/// Switching animation by name with a blend has no visible jump. A figure waves, and at 0.66 s the script tells it to
/// walk; its right hand (an object held by `bone_attachment`) is measured every frame. With no blend the hand jumps the
/// whole way, more than a meter, in one frame. With the usual blend (0.2 s, 12 frames) the same move is spread over the
/// frames of the blend: no frame takes more than twice its even share.
#[test]
fn switching_by_name_with_a_blend_does_not_jump() {
    clean("held");
    let step = |blend: &str| {
        let bot = format!("fn on_update(dt) {{ let p = world_position(\"hand\"); let t = time(); \
            if t > 0.66 && get_var(\"switched\", false) == false {{ set_var(\"switched\", true); play_animation(\"waves\", \"walk\"{blend}); }} \
            if t > 0.3 {{ let dx = p.x - get_var(\"lx\", p.x); let dy = p.y - get_var(\"ly\", p.y); let dz = p.z - get_var(\"lz\", p.z); \
                let d = sqrt(dx * dx + dy * dy + dz * dz); let k = if t < 0.66 {{ \"before\" }} else if t < 1.1 {{ \"after\" }} else {{ \"later\" }}; \
                if d > get_var(k, 0.0) {{ set_var(k, d); }} }} \
            set_var(\"lx\", p.x); set_var(\"ly\", p.y); set_var(\"lz\", p.z); }}");
        let r = run("switch", RunPlan { scene: Some("held".into()), frames: 90, bot: Some(bot), expect: vec!["animation(\"waves\") == \"walk\"".into()], ..Default::default() });
        assert_eq!(r["ok"], true, "{r:#}");
        assert!(r["errors"].as_array().is_none_or(Vec::is_empty), "{}", r["errors"]);
        let v = |k: &str| r["vars"][k].as_f64().unwrap_or_else(|| panic!("{k}: {:#}", r["vars"]));
        (v("before"), v("after"), v("later"))
    };
    let (waving, blended, walking) = step("");
    let (_, instant, _) = step(", 0.0");
    eprintln!("hand step per frame: waving {waving:.4} m, walking {walking:.4} m, switch with the blend {blended:.4} m, with none {instant:.4} m");
    assert!(instant > 0.5, "the two poses should be far apart: {instant} m");
    let share = instant / (0.2 * 60.0);
    assert!(blended < 2.0 * share, "the blend jumps: {blended} m in one frame, the even share is {share} m");
}

/// A pose asked for in a frame is drawn in that frame: the bones of two figures, the blend shape of a face, a box, and
/// their shadows. A run that changes the pose in every frame gives, in each frame, the same photo as a run that holds that
/// pose. The engine keeps the bind groups of the meshes from one frame to the next (our copy of bevy_pbr), and their
/// buffers swap in every frame: a bind group kept with the buffers of the frame before draws the frame before, and this
/// test fails (checked with a copy whose key leaves out the buffers).
/// Both clips move the whole body: a clip that moves only some bones leaves the others where the clip before put them.
#[test]
fn a_pose_changed_every_frame_is_drawn_in_its_own_frame() {
    clean("held");
    let bot = |mode: &str| format!("fn pose(k, n) {{ set_animation_speed(\"waves\", 0.0); set_animation_speed(\"walks\", 0.0); \
            let a = if k == 0 {{ \"idle\" }} else {{ \"walk\" }}; let b = if k == 0 {{ \"walk\" }} else {{ \"idle\" }}; \
            if n % 2 == 0 {{ play_once(\"waves\", a, 0.0); play_once(\"walks\", b, 0.0); }} else {{ play_animation(\"waves\", a, 0.0); play_animation(\"walks\", b, 0.0); }} \
            if n > 5 {{ set_blend_shape(\"face\", \"smile\", if k == 0 {{ 0.0 }} else {{ 1.0 }}); set_position(\"box\", if k == 0 {{ -0.75 }} else {{ -0.45 }}, 1.85, -1.4); }} }} \
        fn on_update(dt) {{ let n = (get_var(\"n\") ?? 0) + 1; set_var(\"n\", n); pose({mode}, n); }}");
    let photos = |name: &str, mode: &str, frames: Vec<u32>| -> Vec<Vec<u8>> {
        let out = std::env::temp_dir().join(format!("forja-pose-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        std::fs::create_dir_all(&out).unwrap();
        // Restarting the clip in every frame (play_once and play_animation in turns) keeps it at its start with any timing.
        // Drawn in every frame, like a game (`until`): without it the run draws only the frames near its photos.
        let plan: RunPlan = serde_json::from_value(serde_json::json!({"scene": "held", "frames": 43, "screenshots": frames.clone(),
            "until": "false", "screen": [960, 540], "quality": "high", "bot": bot(mode), "edits": [{"frame": 1, "upsert": [
                {"id": "face", "components": {"model": {"path": "models/face.glb", "blend_shapes": {"smile": 0.0}}}, "position": [0.5, 1.45, -2.2], "rotation": [0, 180, 0]},
                {"id": "box", "components": {"mesh": {"shape": "box", "size": [0.15, 0.15, 0.15], "color": "#3070ff"}}, "position": [-0.75, 1.85, -1.4]}]}]})).unwrap();
        forja_runtime::auto::run(&root(), plan, &out);
        let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        assert!(r["errors"].as_array().is_none_or(Vec::is_empty), "{name}: {}", r["errors"]);
        let shots = frames.iter().map(|f| {
            let bytes = std::fs::read(out.join(format!("frame_{f:05}.png"))).unwrap_or_else(|e| panic!("{name}: no photo of frame {f} ({e})"));
            if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(Path::new(&keep).join(format!("pose_{name}_{f}.png")), &bytes); }
            bevy::image::Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true,
                bevy::image::ImageSampler::Default, bevy::asset::RenderAssetUsages::all()).unwrap().data.unwrap()
        }).collect();
        let _ = std::fs::remove_dir_all(&out);
        shots
    };
    let differ = |a: &[u8], b: &[u8]| a.chunks(4).zip(b.chunks(4)).filter(|(x, y)| x[..3] != y[..3]).count();
    let (first, second) = (photos("first", "0", vec![41]).remove(0), photos("second", "1", vec![41]).remove(0));
    let turns = photos("turns", "n % 2", vec![40, 41]);
    assert!(differ(&first, &second) > 20_000, "the two poses should look different: {} pixels", differ(&first, &second));
    assert_eq!(differ(&turns[0], &first), 0, "frame 40 asks for the first pose: pixels that differ from the run that holds it");
    assert_eq!(differ(&turns[1], &second), 0, "frame 41 asks for the second pose: pixels that differ from the run that holds it");
}

/// Custo do IK: a mesma multidao com 10 figuras de pes no chao e sem nenhum IK.
#[test]
fn ik_cost_in_the_crowd() {
    let plan = |scene: &str| RunPlan { scene: Some(scene.into()), frames: 300, ..Default::default() };
    let with = run("multidao-ik", plan("crowd"));
    let without = run("multidao-sem-ik", plan("crowd_no_ik"));
    let p50 = |r: &Value| r["timing"]["frame_ms"]["p50"].clone();
    eprintln!("40 figuras, 10 com IK nos pes: quadro p50 {} ms (IK {} ms); sem IK: {} ms", p50(&with), with["timing"]["ik_ms_avg"], p50(&without));
    assert!(without["timing"]["ik_ms_avg"].is_null(), "sem o componente o IK nao pode rodar");
}

/// Cena da medida de 30 personagens (scripts/bench-animation.sh): as 30 figuras animam, 18 andam pelo script e o
/// relatorio traz o tempo da animacao de esqueleto. Aqui so confere a cena; o numero sai em release no script.
#[test]
fn thirty_characters_report_skeleton_time() {
    for s in ["thirty", "thirty_ik", "thirty_empty"] { clean(s); }
    let r = run("thirty", RunPlan { scene: Some("thirty".into()), frames: 200, expect: vec!["get_var(\"trocas\") == 1".into()], screenshots: vec![200], ..Default::default() });
    assert_eq!(r["ok"], true, "{r:#}");
    assert!(r["errors"].as_array().is_none_or(Vec::is_empty), "{}", r["errors"]);
    let t = &r["timing"];
    assert_eq!(t["animated_models"], 30, "{t:#}");
    assert!(t["skeleton_ms_avg"].as_f64().is_some(), "{t:#}");
    assert_eq!(r["moved_or_created"].as_array().map(Vec::len), Some(18), "as 18 que andam saem do lugar");
    eprintln!("30 personagens (debug, sem desenho): quadro p50 {} ms, esqueleto {} ms", t["frame_ms"]["p50"], t["skeleton_ms_avg"]);
    let empty = run("trinta-vazio", RunPlan { scene: Some("thirty_empty".into()), frames: 30, ..Default::default() });
    assert!(empty["timing"]["skeleton_ms_avg"].is_null(), "sem modelo animado o relatorio nao mostra o esqueleto");
}

/// Animator (U2): a figura passa por parado, andar e correr pela velocidade (blend 1D), pula por gatilho e volta no
/// fim do pulo, anda de lado (blend 2D) e acena numa camada de cima so com o braco. Os eventos chamam as funcoes do
/// script com o nome deles. As tres cabecas provam os blend shapes: peso de partida + script, timeline e animator.
#[test]
fn animator_state_machine_layers_events_and_blend_shapes() {
    clean("animator");
    let expect = ["get_var(\"estados\") == \"move,jump,move,strafe,move,\"", "get_var(\"pulos\") == 1", "get_var(\"passos\") >= 4", "get_var(\"fim\") == \"jump\""];
    let r = run("animator", RunPlan { scene: Some("animator".into()), frames: 400, expect: expect.map(String::from).to_vec(), track: vec!["andarilho".into()],
        screenshots: vec![60, 120, 150, 260, 300, 400], ..Default::default() });
    assert_eq!(r["ok"], true, "{:#}", serde_json::json!({"errors": r["errors"], "expect": r["expect"], "vars": r["vars"], "animators": r["animators"]}));
    let a = &r["animators"]["heroi"];
    assert_eq!(a["layers"]["base"], "move", "{a:#}");
    assert_eq!(a["layers"]["arms"], "none", "{a:#}");
    let s = &r["blend_shapes"];
    assert_eq!(s["rosto_script"]["smile"], 0.6, "peso de partida da cena: {s:#}");
    let blink = s["rosto_script"]["blink"].as_f64().unwrap();
    assert!(blink > 0.0 && blink <= 1.0, "set_blend_shape do script: {s:#}");
    assert!(s["rosto_timeline"]["smile"].as_f64().unwrap() > 0.0, "a timeline move o sorriso: {s:#}");
    // Root motion: o quadril anda 1,4 m por volta para a frente (girado 90 graus: -X) e quem anda e o objeto.
    let track = r["track"]["andarilho"].as_array().expect("track");
    let x = |v: &serde_json::Value| v[1].as_f64();
    let (first, last) = (track.first().and_then(x), track.last().and_then(x));
    assert!(first.zip(last).is_some_and(|(a, b)| a - b > 4.0), "andou de {first:?} para {last:?}: {}", r["track"]);
    assert!(r["timing"]["animator_ms_avg"].as_f64().is_some(), "{:#}", r["timing"]);
    eprintln!("animator (debug): {} ms por quadro, esqueleto {} ms", r["timing"]["animator_ms_avg"], r["timing"]["skeleton_ms_avg"]);
}

/// Ragdoll (U7) com animator e root motion: o boneco anda, cai com um empurrao, fica caido sem passos (o animator
/// para junto com a animacao) e, ao levantar, volta ao estado walk e anda de novo pelo root motion.
#[test]
fn animator_with_root_motion_falls_as_ragdoll_and_walks_again() {
    clean("ragdoll_animator");
    let expect = ["get_var(\"foi_ragdoll\") == true", "get_var(\"passos_caido\") == 0", "get_var(\"passos\") >= 4", "get_var(\"estado\") == \"walk\"",
        "get_var(\"andou_depois\") > 1.5"];
    let r = run("ragdoll_animator", RunPlan { scene: Some("ragdoll_animator".into()), frames: 400, expect: expect.map(String::from).to_vec(),
        screenshots: vec![60, 150, 260, 400], ..Default::default() });
    assert_eq!(r["ok"], true, "{:#}", serde_json::json!({"errors": r["errors"], "expect": r["expect"], "vars": r["vars"], "animators": r["animators"]}));
}

/// Trocar de cena com modelos animados ainda carregando (e trocando de animacao no mesmo passo) nao pode fechar o
/// motor: o grafo de animacao chegava depois de o objeto sumir ("Entity despawned" no insert<AnimationGraphHandle>).
#[test]
fn reloading_the_scene_while_models_load_does_not_crash() {
    // Troca de animacao a cada passo e recarrega a cena varias vezes enquanto os modelos aparecem.
    for (scene, id, a, b) in [("thirty", "a0", "andar", "parado"), ("animator", "heroi", "move", "strafe")] {
        let bot = format!("fn on_update(dt) {{ let n = (get_var(\"t_n\") ?? 0) + 1; set_var(\"t_n\", n); \
            play_animation(\"{id}\", if n % 2 == 0 {{ \"{a}\" }} else {{ \"{b}\" }}); if n < 80 && n % 3 == 2 {{ load_scene(\"{scene}\"); }} }}");
        let r = run(&format!("reload_{scene}"), RunPlan { scene: Some(scene.into()), frames: 120, bot: Some(bot), ..Default::default() });
        assert_eq!(r["ok"], true, "{scene}: {:#}", serde_json::json!({"errors": r["errors"], "vars": r["vars"]}));
        assert!(r["vars"]["t_n"].as_i64().is_some_and(|n| n > 21), "{scene}: o bot nao passou da troca: {}", r["vars"]);
    }
}

/// Blend shape smile em 0, 50% e 100% (foto de perto com FORJA_FOTOS).
#[test]
fn smile_blend_shape_at_three_weights() {
    clean("faces");
    let r = run("faces", RunPlan { scene: Some("faces".into()), frames: 30, screenshots: vec![30], ..Default::default() });
    assert_eq!(r["ok"], true, "{r:#}");
    for (id, w) in [("smile_0", 0.0), ("smile_50", 0.5), ("smile_100", 1.0)] { assert_eq!(r["blend_shapes"][id]["smile"], w, "{:#}", r["blend_shapes"]); }
}

/// Medida de 30 personagens com animator (scripts/bench-animation.sh); aqui so confere a cena.
#[test]
fn thirty_characters_with_animator() {
    clean("thirty_animator");
    let r = run("thirty_animator", RunPlan { scene: Some("thirty_animator".into()), frames: 200, expect: vec!["get_var(\"trocas\") == 1".into()], screenshots: vec![200], ..Default::default() });
    assert_eq!(r["ok"], true, "{r:#}");
    assert_eq!(r["animators"].as_object().map(|m| m.len()), Some(30));
    // Aos 2,5 s as pares ligam o aceno; as impares seguem sem.
    assert_eq!(r["animators"]["a0"]["layers"]["arms"], "wave");
    assert_eq!(r["animators"]["a1"]["layers"]["arms"], "none");
    assert!(r["animators"]["a0"]["params"]["speed"].as_f64().unwrap() > 1.0);
    eprintln!("30 com animator (debug, sem desenho): quadro p50 {} ms, animator {} ms, esqueleto {} ms", r["timing"]["frame_ms"]["p50"], r["timing"]["animator_ms_avg"], r["timing"]["skeleton_ms_avg"]);
}

/// Figures seen small pose less often, by `model.animation` and by the animator; the near ones pose every frame.
#[test]
fn small_figures_pose_less_often() {
    clean("crowd_far");
    // How many of the 99 frames from 22 to 120 a box on a hand moved in (the photo at 140 holds a few frames still).
    let bot = "fn count(id) { let p = world_position(id); let was = get_var(id + \"_at\"); \
        if was != () && (was.x != p.x || was.y != p.y || was.z != p.z) { set_var(id, (get_var(id) ?? 0) + 1); } set_var(id + \"_at\", p); } \
        fn on_update(dt) { let n = (get_var(\"n\") ?? 0) + 1; set_var(\"n\", n); if n > 20 && n <= 120 { count(\"near0_hand\"); count(\"tiny0_hand\"); count(\"tiny2_hand\"); } }";
    // `profile` keeps the camera drawing every frame (without it the headless run poses everything).
    let r = run("crowd_far", RunPlan { scene: Some("crowd_far".into()), frames: 140, profile: true, bot: Some(bot.into()), screenshots: vec![140], ..Default::default() });
    assert_eq!(r["ok"], true, "{r:#}");
    assert!(r["errors"].as_array().is_none_or(Vec::is_empty), "{}", r["errors"]);
    let (v, o) = (&r["vars"], &r["timing"]["offscreen"]);
    let moved = |id: &str| v[id].as_i64().unwrap_or(0);
    eprintln!("moved in 99 frames: near {}, far {} and {} (animator); {o}", moved("near0_hand"), moved("tiny0_hand"), moved("tiny2_hand"));
    assert!(moved("near0_hand") >= 95, "the near one poses every frame: {v}");
    // 1/15 s at 60 frames per second: one frame in four, and still walking.
    for id in ["tiny0_hand", "tiny2_hand"] { assert!((20..=30).contains(&moved(id)), "{id}: {v}"); }
    // Per frame: 3 at 1/30 s skip half, 3 at 1/20 s two thirds, 3 at 1/15 s three quarters (5.75), less while they load.
    let skipped = o["skipped_avg"].as_f64().unwrap();
    assert!((4.5..=6.5).contains(&skipped), "{o}");
    assert_eq!(o["asleep_max"], 0, "all of them are seen: {o}");
}

/// Figures nobody sees do not pose their bones; facing them again, all of them move.
#[test]
fn unseen_figures_rest_and_wake_up() {
    clean("crowd_behind");
    // `profile` keeps the camera drawing every frame (without it the headless run poses everything).
    let r = run("crowd_behind", RunPlan { scene: Some("crowd_behind".into()), frames: 120, profile: true,
        expect: vec!["get_var(\"virou\") == true".into(), "animation(\"p1\") == \"andar\"".into()], ..Default::default() });
    assert_eq!(r["ok"], true, "{r:#}");
    let o = &r["timing"]["offscreen"];
    assert_eq!(o["models"], 40, "{o}");
    assert_eq!(o["asleep_max"], 40, "with the camera away, nobody is posed: {o}");
    // 1 s of 2 away, then all of them are seen (the crowd fits the view). It starts with the animations there, so the half is exact.
    let avg = o["asleep_avg"].as_f64().unwrap();
    eprintln!("asleep on average: {avg} of 40");
    assert!((18.0..=23.0).contains(&avg), "{o}");
}
