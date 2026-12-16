//! Execucao automatica sem janela: segue um roteiro, tira fotos e escreve um relatorio em JSON.
use crate::{core::{InputEvent, RunPlan}, input::Input, *};
use bevy::{app::{AppExit, ScheduleRunnerPlugin}, audio::AudioPlugin, input::touch::{TouchInput, TouchPhase}, log::LogPlugin,
    render::{RenderPlugin, render_resource::TextureFormat, settings::WgpuSettings, view::screenshot::{Screenshot, save_to_disk}}, time::TimeUpdateStrategy, window::ExitCondition, winit::WinitPlugin};
use serde_json::{Value, json};
use std::{path::{Path, PathBuf}, time::{Duration, Instant}};

#[derive(Resource)]
struct Auto { plan: RunPlan, out: PathBuf, tick: u32, drain: u32, born: Instant, ready: Option<Instant>, track: Map, shots: Vec<String> }
type Map = serde_json::Map<String, Value>;

pub fn run(project: &Path, plan: RunPlan, out: &Path) -> bool {
    let mut app = App::new();
    let draw = !plan.screenshots.is_empty();
    let mut render = RenderPlugin { synchronous_pipeline_compilation: true, ..default() };
    // Sem fotos nao precisa de placa de video: funciona em qualquer servidor.
    if !draw { render.render_creation = WgpuSettings { backends: None, ..default() }.into(); }
    app.add_plugins(DefaultPlugins
            .set(AssetPlugin { file_path: project.to_string_lossy().into(), ..default() })
            .set(WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, ..default() })
            .set(LogPlugin { filter: "error".into(), ..default() })
            .set(render).disable::<WinitPlugin>().disable::<AudioPlugin>())
        .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::ZERO))
        .insert_resource(TimeUpdateStrategy::FixedTimesteps(1))
        .insert_resource(Screen(Vec2::new(plan.screen[0] as f32, plan.screen[1] as f32)))
        .insert_resource(Sandbox)
        .insert_resource(SceneOverride(plan.scene.clone()))
        .add_plugins(ForjaPlugin);
    let img = app.world_mut().resource_mut::<Assets<Image>>().add(Image::new_target_texture(plan.screen[0], plan.screen[1], TextureFormat::Rgba8UnormSrgb, None));
    script::with(app.world(), |s| s.rng = plan.seed);
    app.insert_resource(OffscreenTarget { image: img, scale: 1.0 })
        .insert_resource(Auto { plan, out: out.into(), tick: 0, drain: 0, born: Instant::now(), ready: None, track: default(), shots: vec![] })
        .add_systems(First, inject)
        .add_systems(Last, step);
    app.run().is_success()
}

/// Entradas do proximo passo.
fn inject(a: Res<Auto>, flow: Res<Flow>, screen: Res<Screen>, mut inp: ResMut<Input>, sc: Res<script::Scripts>, mut touch: MessageWriter<TouchInput>) {
    if !matches!(*flow, Flow::Running) || a.tick >= a.plan.frames { return; }
    let t = a.tick + 1;
    {
        let mut s = sc.shared.lock().unwrap();
        inp.forced_held = std::mem::take(&mut s.bot_held);
        inp.forced_axes = std::mem::take(&mut s.bot_axes);
    }
    for (i, e) in a.plan.inputs.iter().enumerate() {
        match e {
            InputEvent::Button { frame, action, frames } => if (*frame..frame + frames.max(&1)).contains(&t) { inp.forced_held.insert(action.clone()); },
            InputEvent::Axis { frame, action, x, y, frames } => if (*frame..frame + frames.max(&1)).contains(&t) { inp.forced_axes.insert(action.clone(), Vec2::new(*x, *y)); },
            InputEvent::Touch { frame, x, y, frames, to } => {
                let n = (*frames).max(1);
                if t < *frame || t > frame + n { continue; }
                let k = (t - frame) as f32 / n as f32;
                let p = Vec2::new(*x, *y).lerp(to.map(Vec2::from).unwrap_or(Vec2::new(*x, *y)), k);
                let phase = if t == *frame { TouchPhase::Started } else if t == frame + n { TouchPhase::Ended } else { TouchPhase::Moved };
                touch.write(TouchInput { phase, position: p * screen.0, window: Entity::PLACEHOLDER, force: None, id: i as u64 });
            }
        }
    }
}

fn step(world: &mut World) {
    let failed = matches!(*world.resource::<Flow>(), Flow::Failed);
    let late = world.resource::<Auto>().born.elapsed() > Duration::from_secs(120);
    if failed || late {
        if late { script::error(world, "tempo esgotado: a execucao passou de 120 segundos".into()); }
        return finish(world);
    }
    if !running(world) { return; }
    let mut a = world.remove_resource::<Auto>().unwrap();
    // Ligado de novo quando o jogo troca de cena.
    if let Some(b) = &a.plan.bot && !script::has_bot(world) && a.tick < a.plan.frames {
        script::attach_bot(world, b);
        if !script::has_bot(world) { a.plan.bot = None; }
    }
    a.ready.get_or_insert_with(Instant::now);
    if a.tick < a.plan.frames {
        // O primeiro quadro apos o aquecimento ainda tem o tempo parado.
        if world.resource::<Time<Virtual>>().delta().is_zero() { world.insert_resource(a); return; }
        a.tick += 1;
        let t = a.tick;
        if t.is_multiple_of(10) || t == 1 {
            for id in &a.plan.track {
                let p = world.resource::<Index>().0.get(id).and_then(|e| world.get::<Transform>(*e)).map(|x| x.translation);
                a.track.entry(id.clone()).or_insert(json!([])).as_array_mut().unwrap().push(match p { Some(p) => json!([t, r(p.x), r(p.y), r(p.z)]), None => json!([t, null]) });
            }
        }
        match a.plan.until.as_ref().map(|x| script::eval(world, x)) {
            Some(Ok(true)) => { a.plan.frames = t; if !a.plan.screenshots.is_empty() { a.plan.screenshots.push(t); } }
            Some(Err(e)) => { script::error(world, format!("until: {e}")); a.plan.until = None; }
            _ => {}
        }
        if a.plan.screenshots.contains(&t) {
            let file = a.out.join(format!("frame_{t:05}.png"));
            a.shots.push(file.to_string_lossy().into());
            let img = world.resource::<OffscreenTarget>().image.clone();
            world.spawn(Screenshot::image(img)).observe(save_to_disk(file));
        }
        if t == a.plan.frames { world.resource_mut::<Time<Virtual>>().pause(); }
        world.insert_resource(a);
    } else {
        let busy = world.query::<&Screenshot>().iter(world).count() > 0;
        a.drain += 1;
        let done = !busy && a.drain > 3;
        world.insert_resource(a);
        if done { finish(world); }
    }
}
fn running(w: &World) -> bool { matches!(*w.resource::<Flow>(), Flow::Running) }
fn r(v: f32) -> f64 { (v as f64 * 1000.0).round() / 1000.0 }

fn finish(world: &mut World) {
    if world.resource::<Auto>().drain == u32::MAX { return; }
    let expect: Vec<String> = world.resource::<Auto>().plan.expect.clone();
    let checks: Vec<Value> = expect.iter().map(|x| match script::eval(world, x) {
        Ok(p) => json!({"expr": x, "pass": p}),
        Err(e) => json!({"expr": x, "pass": false, "error": e}),
    }).collect();
    // So o que mudou em relacao a cena: o resto a IA ja conhece.
    let start: HashMap<String, Vec3> = world.resource::<Current>().scene.iter().flat_map(|s| &s.objects).filter(|o| o.active).map(|o| (o.id.clone(), o.position.into())).collect();
    let alive = world.resource::<Index>().0.clone();
    let mut gone: Vec<&String> = start.keys().filter(|k| !alive.contains_key(*k)).collect();
    gone.sort();
    let gone = json!(gone);
    let mut objs: Vec<Value> = world.query::<(&Obj, &Transform, Option<&LinearVelocity>)>().iter(world)
        .filter(|(o, t, _)| start.get(&o.def.id).is_none_or(|p| p.distance(t.translation) > 0.01))
        .map(|(o, t, v)| {
            let p = t.translation;
            let mut j = json!({"id": o.def.id, "position": [r(p.x), r(p.y), r(p.z)]});
            if let Some(v) = v && v.0.length() > 0.01 { j["velocity"] = json!([r(v.x), r(v.y), r(v.z)]); }
            j
        }).collect();
    objs.sort_by_key(|o| o["id"].as_str().unwrap_or("").to_string());
    let scene = world.resource::<Current>().name.clone();
    let mut a = world.remove_resource::<Auto>().unwrap();
    let missing: Vec<String> = a.shots.iter().filter(|s| !Path::new(s).is_file()).cloned().collect();
    let sim = a.ready.map(|t| t.elapsed().as_millis() as u64);
    let rep = script::with(world, |s| {
        for m in missing { s.errors.push(format!("captura nao foi gravada: {m}")); }
        let vars: std::collections::BTreeMap<String, Value> = s.vars.iter().map(|(k, v)| (k.to_string(), rhai::serde::from_dynamic(v).unwrap_or(Value::Null))).collect();
        let ok = s.errors.is_empty() && a.tick >= a.plan.frames && checks.iter().all(|c| c["pass"] == true);
        json!({"ok": ok, "scene": scene, "frames": a.tick, "simulate_ms": sim, "errors": s.errors, "expect": checks, "vars": vars, "contacts": s.contacts,
            "sounds": s.sounds, "logs": s.logs, "screenshots": a.shots, "track": a.track, "moved_or_created": objs, "destroyed": gone})
    });
    let ok = rep["ok"] == true;
    if let Err(e) = core::ops::write(&a.out.join("report.json"), &serde_json::to_string_pretty(&rep).unwrap()) { eprintln!("{e}"); }
    a.drain = u32::MAX;
    world.insert_resource(a);
    world.write_message(if ok { AppExit::Success } else { AppExit::error() });
}
