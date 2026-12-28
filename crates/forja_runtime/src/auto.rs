//! Execucao automatica sem janela: segue um roteiro, tira fotos e escreve um relatorio em JSON.
use crate::{core::{InputEvent, RunPlan}, input::Input, *};
use bevy::{app::{AppExit, ScheduleRunnerPlugin}, audio::AudioPlugin, diagnostic::{DiagnosticsStore, FrameCount, update_frame_count}, input::touch::{TouchInput, TouchPhase}, log::LogPlugin,
    render::{Render, RenderApp, RenderPlugin, RenderSystems, renderer::RenderDevice, render_resource::{CachedPipelineState, PipelineCache, PipelineDescriptor, PollType, TextureFormat}, settings::WgpuSettings, view::screenshot::{Screenshot, save_to_disk}}, time::TimeUpdateStrategy, window::ExitCondition, winit::WinitPlugin};
use bevy::shader::ShaderCacheError;
use serde_json::{Value, json};
use std::{path::{Path, PathBuf}, sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering}}, time::Duration};
use bevy::platform::time::Instant;

#[derive(Resource)]
struct Auto { plan: RunPlan, out: PathBuf, tick: u32, drain: u32, born: Instant, ready: Option<Instant>, track: Map,
    /// Scenes that opened until now.
    scenes: u32,
    /// In a multiplayer room, and with `real_time`, the run keeps the time of the clock (60 steps per second), as the other
    /// players do: when the last step was due.
    pace: Option<Instant>, shots: Vec<String>, looks: Vec<Value>, close: Vec<Value>, film: std::collections::BTreeSet<u32>, filmed: u32,
    /// The game was running at the start of this frame, so its scripts ran: the frame counts even when a script
    /// asked for another scene in it (the change starts before `step` looks).
    live: bool,
    /// Playing without the video card (see `run`).
    blind: bool }
type Map = serde_json::Map<String, Value>;

/// Medidas de desempenho do relatorio (`forja bench` e `forja run`). Sem placa de video: so motor, sem desenho.
#[derive(Resource, Default)]
pub(crate) struct Timing { frames: Vec<f32>, last: Option<Instant>, script: Duration, script_t: Option<Instant>, physics: Duration, physics_t: Option<Instant>, steps: u32, anim: Duration, anim_t: Option<Instant>,
    /// Fisica por etapa: arvore de formas, pares, contatos e solver.
    parts: [Duration; 4],
    /// Achar caminho (nav_agent): tempo somado e o passo mais caro.
    nav: Duration, nav_max: Duration, nav_t: Option<Instant>,
    read: Duration,
    /// Waiting for the files that the game asked for while it played (`arrived`).
    files: Duration,
    /// Multiplayer step (sync.rs): what arrived, ownership and the updates sent.
    pub(crate) net: Duration,
    /// Render pipelines ready at the last frame, and the frames after the first in which new ones came (frame, how many).
    ready: Option<usize>, compiled: Vec<(u32, usize)>, compiled_names: Vec<(u32, Vec<String>)>,
    /// With `FORJA_PERF`: how many rows of phases there were when each frame ended (the phases of the longest frames).
    rows: Vec<usize>,
    /// Animacao de esqueleto (o passo de animacao do Bevy, por quadro, sem o IK): tempo somado e quadros.
    skel: Duration, skel_t: Option<Instant>, skel_n: u32,
    /// FORJA_SERIE=1 (prova da cena pela camera, `forja bench midia`): um ponto por segundo no relatorio.
    series: bool }
fn mark(t: &mut Option<Instant>) { *t = Some(Instant::now()); }
fn script_start(mut t: ResMut<Timing>) { mark(&mut t.script_t); }
fn script_end(mut t: ResMut<Timing>) { if let Some(s) = t.script_t.take() { t.script += s.elapsed(); } }
fn physics_start(mut t: ResMut<Timing>) { mark(&mut t.physics_t); }
fn anim_start(mut t: ResMut<Timing>) { mark(&mut t.anim_t); }
fn anim_end(mut t: ResMut<Timing>) { if let Some(s) = t.anim_t.take() { t.anim += s.elapsed(); } }
fn skel_start(mut t: ResMut<Timing>) { mark(&mut t.skel_t); }
fn skel_end(mut t: ResMut<Timing>) { if let Some(s) = t.skel_t.take() { t.skel += s.elapsed(); t.skel_n += 1; } }
fn nav_start(mut t: ResMut<Timing>) { mark(&mut t.nav_t); }
fn nav_end(mut t: ResMut<Timing>) { if let Some(s) = t.nav_t.take() { let d = s.elapsed(); t.nav += d; t.nav_max = t.nav_max.max(d); } }
fn snapshot_end(mut t: ResMut<Timing>) { if let Some(s) = t.script_t { t.read += s.elapsed(); } }
fn physics_end(mut t: ResMut<Timing>, tree: Res<avian3d::collider_tree::ColliderTreeDiagnostics>, c: Res<avian3d::collision::CollisionDiagnostics>, s: Res<avian3d::dynamics::solver::SolverDiagnostics>) {
    let solver = s.prepare_constraints + s.update_velocity_increments + s.integrate_velocities + s.warm_start + s.solve_constraints + s.integrate_positions + s.relax_velocities + s.apply_restitution + s.finalize + s.store_impulses + s.swept_ccd;
    for (a, b) in t.parts.iter_mut().zip([tree.optimize + tree.update, c.broad_phase, c.narrow_phase, solver]) { *a += b; }
    if let Some(s) = t.physics_t.take() { t.physics += s.elapsed(); t.steps += 1; } }
impl Timing {
    fn report(&self, load: Option<u64>) -> Value {
        let mut f = self.frames.clone();
        f.sort_by(f32::total_cmp);
        let at = |q: f32| f.get(((f.len() as f32 - 1.0) * q).round() as usize).copied().map(r2);
        let avg = |d: Duration| (self.steps > 0).then(|| r2(d.as_secs_f32() * 1000.0 / self.steps as f32));
        let parts: serde_json::Map<String, Value> = ["tree", "pairs", "contacts", "solver"].iter().zip(self.parts).map(|(n, d)| ((*n).into(), json!(avg(d)))).collect();
        // The 5 longest frames and their numbers: where a spike is (a capture, a model that arrives).
        let mut worst: Vec<(usize, f32)> = self.frames.iter().copied().enumerate().collect();
        worst.sort_by(|a, b| b.1.total_cmp(&a.1));
        let worst: Vec<Value> = worst.iter().take(5).map(|(i, ms)| json!([i + 2, r2(*ms)])).collect();
        // A shader compiled while playing is a spike (on the Mac Bevy waits for each one): how many, and in which frames.
        // Which ones, by name (Bevy's labels, the same name repeats with its count): what each spike compiled.
        let names: Vec<Value> = self.compiled_names.iter().map(|(t, n)| {
            let mut count: Vec<(&String, usize)> = vec![];
            for x in n { match count.iter_mut().find(|c| c.0 == x) { Some(c) => c.1 += 1, None => count.push((x, 1)) } }
            json!([t, count.iter().map(|(x, k)| if *k > 1 { format!("{x} x{k}") } else { (*x).clone() }).collect::<Vec<String>>()])
        }).collect();
        let compiled = json!({"count": self.compiled.iter().map(|c| c.1).sum::<usize>(), "frames": self.compiled.iter().take(20).map(|c| json!([c.0, c.1])).collect::<Vec<Value>>(), "names": names});
        json!({"physics_parts_ms": parts, "snapshot_ms_avg": avg(self.read), "load_ms": load, "frame_ms": {"p50": at(0.5), "p95": at(0.95), "max": f.last().copied().map(r2),
            "avg": (!f.is_empty()).then(|| r2(f.iter().sum::<f32>() / f.len() as f32)), "worst": worst}, "pipelines_compiled": compiled,
            "scripts_ms_avg": avg(self.script), "physics_ms_avg": avg(self.physics), "animation_ms_avg": avg(self.anim),
            "nav_ms": {"avg": avg(self.nav), "max": r2(self.nav_max.as_secs_f32() * 1000.0)}})
    }
    /// The phases of the 5 longest frames: the row that ended inside the frame ("before") and the next one ("after").
    fn worst_phases(&self, p: &crate::perf::Perf) -> Option<Value> {
        // Rows dropped (a run of more than 10 000 frames) or started late: the numbers would not match.
        if self.rows.len() != self.frames.len() || self.rows.last().is_some_and(|n| *n > p.rows.len()) { return None; }
        let mut w: Vec<usize> = (0..self.frames.len()).collect();
        w.sort_by(|a, b| self.frames[*b].total_cmp(&self.frames[*a]));
        let row = |k: usize| p.rows.get(k).map(|r| crate::perf::FASES.iter().zip(r).filter(|(_, v)| **v >= 0.05)
            .map(|(n, v)| ((*n).to_string(), json!(r2(*v)))).collect::<serde_json::Map<String, Value>>());
        Some(w.iter().take(5).map(|i| json!({"frame": i + 2, "before": self.rows[*i].checked_sub(1).and_then(row), "after": row(self.rows[*i])})).collect::<Vec<Value>>().into())
    }
    /// Um ponto por segundo de jogo (60 quadros): quadro medio e maior, para achar o pico de uma troca no caminho.
    fn series(&self) -> Option<Value> {
        self.series.then(|| self.frames.chunks(60).enumerate().map(|(k, f)|
            json!({"s": k, "avg_ms": r2(f.iter().sum::<f32>() / f.len() as f32), "max_ms": r2(f.iter().copied().fold(0.0, f32::max))})).collect::<Vec<Value>>().into())
    }
}
fn r2(v: f32) -> f64 { (v as f64 * 100.0).round() / 100.0 }

/// The most time that a run in the pace of the clock (`real_time`) makes up for after a slow frame: two frames.
const LATE: Duration = Duration::from_millis(33);
/// More frames than any scene takes to open.
const OPENING: u32 = 1 << 22;

/// How a run ends when it plays without the video card and the game asks for a picture.
const WANTS_CARD: u8 = 77;

/// A plan with no pictures plays without the video card: every texture and model of the scene stays out of its memory
/// (a large scene: 1.9 GB -> 0.4 GB, docs/BENCH.md). The game's scripts can still take one (`screenshot()`): the run
/// then starts over with the card. Same seed and same steps, so it gets to the same place.
pub fn run(project: &Path, plan: RunPlan, out: &Path) -> bool {
    if !pictures(&plan) {
        let end = play(project, plan.clone(), out, false, |_| {});
        if end != AppExit::from_code(WANTS_CARD) { return end.is_success(); }
    }
    play(project, plan, out, true, |_| {}).is_success()
}

/// The plan itself needs the video card. `profile` measures the whole frame, drawing included: it draws every frame
/// (off screen), as the real game does. `inspect` does not need the card.
fn pictures(p: &RunPlan) -> bool {
    p.profile || !p.screenshots.is_empty() || !p.closeups.is_empty() || p.video.is_some() || p.bot.as_deref().is_some_and(|b| b.contains("screenshot("))
}

/// The game asks for a picture. Without the video card there is none: true, and this run ends for `run` to start over.
pub fn start_over(world: &mut World) -> bool {
    let blind = world.get_resource::<Auto>().is_some_and(|a| a.blind);
    if blind { world.write_message(AppExit::from_code(WANTS_CARD)); }
    blind
}

/// Shaders that the video card refused, at the end of the last frame. Whatever uses one is not in the picture, and nothing
/// else in the report would say it.
/// The second field: render pipelines ready (compiled), for `pipelines_compiled` in the report. The third: which ones
/// were seen ready (by their place in the cache), and the names of those that came since the frame read them.
#[derive(Resource, Clone, Default)]
struct Refused(Arc<Mutex<Vec<String>>>, Arc<AtomicUsize>, Arc<Mutex<(Vec<bool>, Vec<String>)>>);
fn refused(all: Res<PipelineCache>, list: Res<Refused>) {
    let mut ready = 0;
    {
        let mut new = list.2.lock().unwrap();
        let (seen, names) = &mut *new;
        for (i, p) in all.pipelines().enumerate() {
            if !matches!(p.state, CachedPipelineState::Ok(_)) { continue; }
            ready += 1;
            if seen.len() <= i { seen.resize(i + 1, false); }
            if seen[i] { continue; }
            seen[i] = true;
            let label = match &p.descriptor {
                PipelineDescriptor::RenderPipelineDescriptor(d) => &d.label,
                PipelineDescriptor::ComputePipelineDescriptor(d) => &d.label,
                PipelineDescriptor::MeshPipelineDescriptor(d) => &d.label,
            };
            if names.len() < 400 { names.push(label.as_deref().unwrap_or("no name").to_string()); }
        }
    }
    list.1.store(ready, Ordering::Relaxed);
    let now = all.pipelines().filter_map(|p| {
        // The other errors are of files still on the way.
        let CachedPipelineState::Err(ShaderCacheError::ProcessShaderError(why) | ShaderCacheError::CreateShaderModule(why)) = &p.state else { return None };
        let name = match &p.descriptor {
            PipelineDescriptor::RenderPipelineDescriptor(d) => &d.label,
            PipelineDescriptor::ComputePipelineDescriptor(d) => &d.label,
            PipelineDescriptor::MeshPipelineDescriptor(d) => &d.label,
        };
        let why = why.lines().map(str::trim).find(|l| l.contains("rror: ")).or_else(|| why.lines().map(str::trim).find(|l| !l.is_empty())).unwrap_or_default();
        Some(format!("the video card refused the shader of '{}', so what uses it isn't drawn (the whole error is in log.txt, beside the pictures): {why}", name.as_deref().unwrap_or("no name")))
    }).collect();
    *list.0.lock().unwrap() = now;
}

/// Codigo de quem chamou, no fim do run, com o mundo ainda inteiro (assador da luz: le as malhas ja carregadas).
#[derive(Resource)]
pub struct Hook(pub Box<dyn FnMut(&mut World) + Send + Sync>);

/// Como `run`, com `setup` mexendo no App antes de rodar (recursos extras, Hook). `setup` only works once, so this run
/// does not start over: a script that mentions `screenshot(` already gets the video card.
pub fn run_with(project: &Path, plan: RunPlan, out: &Path, setup: impl FnOnce(&mut App)) -> bool {
    let draw = pictures(&plan) || mentions(&project.join("scripts"), "screenshot(", 4);
    play(project, plan, out, draw, setup).is_success()
}

fn play(project: &Path, mut plan: RunPlan, out: &Path, draw: bool, setup: impl FnOnce(&mut App)) -> AppExit {
    let mut app = App::new();
    // Foto de perto sai da captura do quadro.
    for c in &plan.closeups { if !plan.screenshots.contains(&c.frame) { plan.screenshots.push(c.frame); } }
    let film = plan.video.as_ref().map(|v| v.frames(plan.frames).collect()).unwrap_or_default();
    // Before the first picture.
    let _ = std::fs::create_dir_all(if plan.video.is_some() { out.join("video") } else { out.into() });
    let mut card = crate::thrift::settings();
    if let Some(c) = plan.card { crate::card::simple(&mut card, c); }
    // Sem fotos nao precisa de placa de video: funciona em qualquer servidor.
    if !draw { card = WgpuSettings { backends: None, ..default() }; }
    let render = RenderPlugin { synchronous_pipeline_compilation: true, render_creation: card.into(), ..default() };
    let files = crate::ready::ProjectFiles::default();
    files.open(project);
    files.look();
    crate::ready::register(&mut app, &files);
    app.add_plugins(DefaultPlugins
            .set(WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, ..default() })
            .set(LogPlugin { filter: "error".into(), ..default() })
            .set(crate::thrift::threads()).set(render)
            .set(bevy::pbr::PbrPlugin { use_gpu_instance_buffer_builder: plan.card != Some(core::SimpleCard::OldPhone), ..default() }).disable::<WinitPlugin>().disable::<AudioPlugin>())
        .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::ZERO))
        .insert_resource(TimeUpdateStrategy::FixedTimesteps(1))
        .insert_resource(Screen(Vec2::new(plan.screen[0] as f32, plan.screen[1] as f32)))
        .insert_resource(Sandbox).insert_resource(sound::SoundRoot(project.into()))
        .insert_resource(SceneOverride(plan.scene.clone()))
        .add_plugins(ForjaPlugin);
    if plan.card == Some(core::SimpleCard::OldPhone) { crate::card::by_processor(&mut app); }
    // FORJA_PERF=1: tempo por fase do quadro no relatorio (timing.fases); FORJA_PERF_GPU=1 espera a placa no fim de
    // cada quadro e da o tempo dela (gpu_espera).
    if std::env::var_os("FORJA_PERF").is_some() { crate::perf::plugin(&mut app, std::env::var_os("FORJA_PERF_GPU").is_some()); }
    let no = Refused::default();
    app.insert_resource(no.clone());
    // Sem janela nada segura o ritmo: os quadros se acumulam na fila da placa de video e ocupam centenas de MB.
    if let Some(r) = app.get_sub_app_mut(RenderApp) {
        // In the thread that draws, like the wait for a window (auto_scale.rs).
        r.add_systems(Render, (|w: &mut World| {
            let start = Instant::now();
            let _ = w.resource::<RenderDevice>().poll(PollType::wait_indefinitely());
            if let Some(w) = w.get_resource::<crate::auto_scale::Wait>() { w.add(start.elapsed()); }
        }).in_set(RenderSystems::PostCleanup)).add_systems(Render, refused.in_set(RenderSystems::Cleanup)).insert_resource(no.clone());
    }
    let img = app.world_mut().resource_mut::<Assets<Image>>().add(Image::new_target_texture(plan.screen[0], plan.screen[1], TextureFormat::Rgba8UnormSrgb, None));
    // Arquivos de dados do app (read_app_file): os do projeto em .forja/app_files, sem apagar de verdade.
    script::with(app.world(), |s| { s.rng = plan.seed; s.clock = plan.clock; s.app_dirs = vec![project.join(".forja/app_files")]; s.app_files_keep = true; s.app_prefs_dir = Some(project.join(".forja/app_prefs")); });
    let langs = core::lang::Langs::load(project, &core::ops::load_project(project).map(|p| p.main_language).unwrap_or_else(|_| "pt".into()));
    if let Some(l) = &plan.language && !langs.tables.contains_key(l) { script::error(app.world(), format!("language: the game has no languages/{l}.json")); }
    script::set_langs(app.world(), langs, plan.language.as_deref());
    for e in &plan.inputs { if let InputEvent::Key { key, .. } = e && key_code(key).is_none() { script::error(app.world(), format!("inputs: key '{key}' doesn't exist (use KeyW, ArrowUp, Space...)")); } }
    if let Some(q) = plan.quality { app.insert_resource(visual::QualityLevel(q)).insert_resource(visual::Fixed); }
    if let Some(d) = plan.device.clone() { app.insert_resource(crate::hardware::Hardware::from(d)); }
    // The same pictures on every computer, fast or slow. FORJA_AUTO_SCALE=1 lets the scale follow the graphics card, to measure.
    app.world_mut().resource_mut::<crate::auto_scale::Follow>().on = std::env::var("FORJA_AUTO_SCALE").is_ok_and(|v| v == "1");
    if (plan.audio || plan.video.is_some()) && let Err(e) = app.world_mut().resource_mut::<sound::Sounds>().record(&out.join("audio.wav")) { script::error(app.world(), format!("audio.wav: {e}")); }
    app.insert_resource(OffscreenTarget { image: img, scale: 1.0 })
        .insert_resource(Auto { plan, out: out.into(), tick: 0, drain: 0, scenes: 0, born: Instant::now(), ready: None, pace: None, track: default(), shots: vec![], looks: vec![], close: vec![], film, filmed: 0, live: false, blind: !draw })
        .add_systems(First, inject)
        .insert_resource(Timing { series: std::env::var("FORJA_SERIE").is_ok_and(|v| v == "1"), ..default() })
        .add_systems(FixedUpdate, (script_start.before(script::snapshot), snapshot_end.after(script::snapshot).before(script::run), script_end.after(script::run), anim_start.after(script::run).before(tween::run), anim_end.after(timeline::run),
            nav_start.after(script::run).after(tween::run).before(nav::run), nav_end.after(nav::run)))
        .add_systems(PostUpdate, (skel_start.before(bevy::app::AnimationSystems), skel_end.after(bevy::app::AnimationSystems).before(crate::ik::solve)))
        .add_systems(FixedPostUpdate, (physics_start.in_set(PhysicsSystems::First), physics_end.in_set(PhysicsSystems::Last)))
        .add_systems(Last, (step, arrived).chain().after(sound::tend).after(update_frame_count).before(crate::thrift::cascades));
    setup(&mut app);
    app.run()
}

/// Algum script da pasta (ate `depth` niveis) usa esta palavra.
fn mentions(dir: &Path, word: &str, depth: u8) -> bool {
    let Ok(rd) = std::fs::read_dir(dir) else { return false };
    rd.flatten().any(|e| {
        let p = e.path();
        if p.is_dir() { depth > 0 && mentions(&p, word, depth - 1) } else { p.extension().is_some_and(|x| x == "rhai") && std::fs::read_to_string(&p).is_ok_and(|t| t.contains(word)) }
    })
}

/// Tecla pelo nome do Bevy (o mesmo de `button.key`).
pub fn key_code(name: &str) -> Option<KeyCode> {
    use KeyCode::*;
    const ALL: [KeyCode; 54] = [KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
        Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9, ArrowUp, ArrowDown, ArrowLeft, ArrowRight, Space, Enter, Escape, Tab, Backspace,
        ShiftLeft, ShiftRight, ControlLeft, ControlRight, AltLeft, AltRight, SuperLeft, KeyCode::Delete, Minus];
    ALL.into_iter().find(|k| format!("{k:?}") == name)
}

/// Entradas do proximo passo.
#[allow(clippy::too_many_arguments)] // sistema do Bevy: cada parametro e um recurso
fn inject(mut a: ResMut<Auto>, flow: Res<Flow>, screen: Res<Screen>, mut inp: ResMut<Input>, hits: Res<crate::screen::Hits>, sc: Res<script::Scripts>, mut touch: MessageWriter<TouchInput>, mut keys: Option<ResMut<ButtonInput<KeyCode>>>) {
    a.live = matches!(*flow, Flow::Running);
    if !a.live || a.tick >= a.plan.frames { return; }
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
            // Tecla segurada como no computador: passa pelo mesmo caminho do teclado de verdade (joystick, botao com key).
            InputEvent::Key { frame, key, frames } => if let Some(k) = keys.as_mut() && let Some(c) = key_code(key) {
                let end = frame + frames.max(&1);
                if (*frame..end).contains(&t) { if !k.pressed(c) { k.press(c); } } else if t == end { k.release(c); }
            },
            InputEvent::Touch { frame, x, y, frames, to } => {
                let n = (*frames).max(1);
                if t < *frame || t > frame + n { continue; }
                let k = (t - frame) as f32 / n as f32;
                let p = Vec2::new(*x, *y).lerp(to.map(Vec2::from).unwrap_or(Vec2::new(*x, *y)), k);
                let phase = if t == *frame { TouchPhase::Started } else if t == frame + n { TouchPhase::Ended } else { TouchPhase::Moved };
                touch.write(TouchInput { phase, position: p * screen.0, window: Entity::PLACEHOLDER, force: None, id: i as u64 });
            }
            InputEvent::Text { frame, text } => if *frame == t { inp.typed.push_str(text); },
            InputEvent::Scroll { frame, x, y, dy } => if *frame == t { inp.scroll(Vec2::new(*x, *y) * screen.0, *dy, &hits); },
        }
    }
}

/// Pasta de saida do `forja run` (as fotos de screenshot() vao para ela).
pub fn out_dir(world: &World) -> Option<PathBuf> { world.get_resource::<Auto>().map(|a| a.out.clone()) }
/// Foto gravada fora do roteiro (screenshot): entra no relatorio e da erro se o arquivo nao aparecer.
pub fn note_capture(world: &mut World, path: &Path) { if let Some(mut a) = world.get_resource_mut::<Auto>() { a.shots.push(path.to_string_lossy().into()); } }

/// Segundos de video ate agora. Em camera lenta o relogio do jogo anda menos que o video, e o som segue o video.
pub fn clock(world: &World) -> Option<f32> { world.get_resource::<Auto>().filter(|a| a.tick > 0).map(|a| (a.tick + 1) as f32 / 60.0) }

fn step(world: &mut World) {
    let failed = matches!(*world.resource::<Flow>(), Flow::Failed);
    let limit = world.resource::<Auto>().plan.timeout();
    let late = world.resource::<Auto>().born.elapsed() > Duration::from_secs(limit as u64);
    if failed || late {
        if late {
            script::error(world, format!("time is up: the run went over {limit} seconds (raise timeout_s in the plan, up to 3600)"));
            let left = waiting(world);
            if !left.is_empty() {
                let more = if left.len() > 5 { format!(" (+{})", left.len() - 5) } else { String::new() };
                script::error(world, format!("the scene did not start: still loading {}{more}", left[..left.len().min(5)].join(", ")));
            }
        }
        return finish(world);
    }
    // The frame where a script calls load_scene still played (scripts, time): it counts, or the next frame's
    // inputs would go in twice and a plan of 120 frames would play one more per scene change.
    let running = running(world);
    if !running && !world.resource::<Auto>().live { return; }
    let mut a = world.remove_resource::<Auto>().unwrap();
    // The scene opened in this frame, and plays from the next one on. Some things in a picture follow the number of the frame
    // (where a camera that smooths over time looks inside each pixel, the grain of a blur), and a scene takes more frames to
    // open on a busy computer. So each scene starts at a number of its own, the same in every run. The jump also makes those
    // cameras forget what they saw while the scene was opening.
    if running && !a.live {
        a.scenes += 1;
        world.resource_mut::<FrameCount>().0 = a.scenes.wrapping_mul(OPENING);
    }
    // Ligado de novo quando o jogo troca de cena (depois que a cena nova abre).
    if running && let Some(b) = &a.plan.bot && !script::has_bot(world) && a.tick < a.plan.frames {
        script::attach_bot(world, b);
        if !script::has_bot(world) { a.plan.bot = None; }
    }
    a.ready.get_or_insert_with(Instant::now);
    if a.plan.show_nav { world.resource_mut::<nav::ShowArea>().on = true; }
    if a.plan.profile && !world.resource::<crate::profiler::Profiler>().on {
        let mut p = world.resource_mut::<crate::profiler::Profiler>();
        p.on = true;
        // Memoria a cada meio segundo de jogo: a mesma amostra em qualquer maquina.
        p.sample_every = Some(30);
    }
    if a.tick < a.plan.frames {
        // O primeiro quadro apos o aquecimento ainda tem o tempo parado.
        // Na pausa do mundo (set_time_scale(0)) o tempo do jogo para, mas os quadros do roteiro continuam.
        let v = world.resource::<Time<Virtual>>();
        if v.delta().is_zero() && v.relative_speed() > 0.0 { world.insert_resource(a); return; }
        a.tick += 1;
        if a.plan.real_time || world.contains_resource::<crate::sync::Room>() {
            // Each frame is due 1/60 s after the one before. A small delay is made up for in the next frames, a long one is not:
            // a game that runs faster than the clock gets ahead of its server and of the other player.
            let now = Instant::now();
            let due = a.pace.map_or(now, |p| p + Duration::from_secs_f64(1.0 / 60.0)).max(now.checked_sub(LATE).unwrap_or(now));
            if let Some(w) = due.checked_duration_since(now) { std::thread::sleep(w); }
            a.pace = Some(due);
        }
        let now = Instant::now();
        let ready = world.resource::<Refused>().1.load(Ordering::Relaxed);
        let names = std::mem::take(&mut world.resource::<Refused>().2.lock().unwrap().1);
        let rows = world.get_resource::<crate::perf::Perf>().map(|p| p.rows.len());
        let mut tm = world.resource_mut::<Timing>();
        if let Some(l) = tm.last.replace(now) {
            tm.frames.push(l.elapsed().as_secs_f32() * 1000.0);
            if let Some(n) = rows { tm.rows.push(n); }
        }
        if let Some(was) = tm.ready.replace(ready) && ready > was {
            tm.compiled.push((a.tick, ready - was));
            if tm.compiled_names.len() < 20 { tm.compiled_names.push((a.tick, names)); }
        }
        let t = a.tick;
        if t.is_multiple_of(10) || t == 1 {
            for id in &a.plan.track {
                let p = world.resource::<Index>().0.get(id).and_then(|e| world.get::<Transform>(*e)).map(|x| x.translation);
                a.track.entry(id.clone()).or_insert(json!([])).as_array_mut().unwrap().push(match p { Some(p) => json!([t, r(p.x), r(p.y), r(p.z)]), None => json!([t, null]) });
            }
        }
        // Lista de planos: cada um entra no quadro da sua hora (60 por segundo, contando o tempo do video).
        let due: Vec<core::CameraShot> = a.plan.shots.iter().filter(|s| ((s.at * 60.0).round() as u32).max(1) == t).cloned().collect();
        for s in due { rig::order(world, rig::Order::Plan(s)); }
        for e in a.plan.edits.iter().filter(|e| e.frame == t) {
            let Some(mut s) = live::latest(world) else { continue };
            if let Err(m) = core::ops::upsert(&mut s, &e.upsert).and_then(|_| core::ops::remove(&mut s, &e.remove)) { script::error(world, format!("edits: {m}")); continue; }
            live::request(world, s);
        }
        match a.plan.until.as_ref().map(|x| script::eval(world, x)) {
            Some(Ok(true)) => { a.plan.frames = t; if !a.plan.screenshots.is_empty() { a.plan.screenshots.push(t); } }
            Some(Err(e)) => { script::error(world, format!("until: {e}")); a.plan.until = None; }
            _ => {}
        }
        // So desenha perto das fotos: o resto da simulacao nao precisa da placa de video.
        // Foto pedida pelo script (screenshot) tambem: desenha ate ela sair.
        // Uma camera que suaviza com os quadros anteriores (temporal.rs) precisa de mais quadros antes da foto.
        let photo = world.resource::<rig::Captures>().pending() || world.query::<&Screenshot>().iter(world).next().is_some();
        let few = temporal::warm_up(world, 4);
        let soon = t..=t + few;
        // `until` can end the run in any frame, and the last picture needs the frames before it: it draws them all. With no
        // list of pictures there is no last one, and the camera rests until a script takes a picture. That one waits for 2
        // frames (rig.rs): a camera that smooths over time needs more, so it does not rest.
        let last = a.plan.until.is_some() && (!a.plan.screenshots.is_empty() || few > 4);
        let draw = photo || a.plan.profile || last || a.plan.screenshots.iter().chain(&a.plan.inspect).chain(a.film.range(soon.clone())).any(|f| soon.contains(f));
        // A camera_view liga a propria camera so nos quadros em que redesenha.
        for mut c in world.query_filtered::<&mut Camera, Without<crate::view::ViewCam>>().iter_mut(world) { if c.is_active != draw { c.is_active = draw; } }
        if a.plan.inspect.contains(&t) || a.plan.closeups.iter().any(|c| c.frame == t) {
            let mut l = look::inspect(world);
            for c in a.plan.closeups.iter().filter(|c| c.frame == t) {
                let file = a.out.join(format!("frame_{t:05}.png")).to_string_lossy().to_string();
                a.close.push(match look::closeup_rect(&l, &c.id) {
                    Some(b) => json!({"frame": t, "id": c.id, "rect": b, "from": file}),
                    None => json!({"frame": t, "id": c.id, "error": format!("'{}' isn't on the screen in this frame", c.id)}),
                });
            }
            if a.plan.inspect.contains(&t) { l["frame"] = json!(t); a.looks.push(l); }
        }
        if a.film.contains(&t) {
            a.filmed += 1;
            let file = a.out.join("video").join(format!("{:05}.png", a.filmed));
            let img = world.resource::<OffscreenTarget>().image.clone();
            world.spawn(Screenshot::image(img)).observe(save_to_disk(file));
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
        // The plan is over: the game stays still while the last pictures are saved, even if a scene that opened
        // after the end let the time run again.
        world.resource_mut::<Time<Virtual>>().pause();
        let busy = world.query::<&Screenshot>().iter(world).count() > 0;
        a.drain += 1;
        let done = !busy && a.drain > 3;
        world.insert_resource(a);
        if done { finish(world); }
    }
}
/// A run waits here for the files that the game asks for while it plays: the model that a script changes, the pictures of an
/// object that is born. In the game of a player they come a few frames later, while it goes on. A run plays that second in some
/// milliseconds: they came hundreds of frames later, and in another one each time. A run at the speed of the clock
/// (`real_time`, a multiplayer room) goes on too.
fn arrived(world: &mut World, mut seen: Local<f64>) {
    let Some(a) = world.get_resource::<Auto>() else { return };
    if !running(world) || a.plan.real_time || world.contains_resource::<crate::sync::Room>() { return; }
    let limit = a.born + Duration::from_secs(a.plan.timeout() as u64);
    let mut more = world.resource::<crate::retarget::Shared>().reading();
    let start = Instant::now();
    loop {
        // How many files the game has asked for since it opened. A file can ask for others, and Bevy counts them before it ends.
        let _ = world.run_system_cached(bevy::asset::publish_asset_server_diagnostics);
        let asked = world.resource::<DiagnosticsStore>().get_measurement(&AssetServer::STARTED_LOAD_COUNT).map_or(0.0, |m| m.value);
        if !more && asked == *seen { break; }
        (*seen, more) = (asked, false);
        if !world.resource::<crate::ready::ProjectFiles>().settle(limit) { break; }
    }
    // This time is not of the frame.
    let waited = start.elapsed();
    let mut tm = world.resource_mut::<Timing>();
    tm.files += waited;
    if let Some(l) = &mut tm.last { *l += waited; }
}
fn running(w: &World) -> bool { matches!(*w.resource::<Flow>(), Flow::Running) }
fn r(v: f32) -> f64 { (v as f64 * 1000.0).round() / 1000.0 }

fn finish(world: &mut World) {
    if world.resource::<Auto>().drain == u32::MAX { return; }
    if let Some(mut h) = world.remove_resource::<Hook>() { (h.0)(world); }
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
    let anims: std::collections::BTreeMap<String, String> = world.query::<(&Obj, &anim::Anim)>().iter(world).filter(|(_, a)| !a.name.is_empty()).map(|(o, a)| (o.def.id.clone(), a.name.clone())).collect();
    let scene = world.resource::<Current>().name.clone();
    let mut a = world.remove_resource::<Auto>().unwrap();
    let audio = world.resource_mut::<sound::Sounds>().report();
    let missing: Vec<String> = a.shots.iter().filter(|s| !Path::new(s).is_file()).cloned().collect();
    let sim = a.ready.map(|t| t.elapsed().as_millis() as u64);
    let mut timing = world.resource::<Timing>().report(a.ready.map(|t| t.duration_since(a.born).as_millis() as u64));
    if let Some(s) = world.resource::<Timing>().series() { timing["per_second"] = s; }
    let files = world.resource::<Timing>().files.as_millis() as u64;
    if files > 0 { timing["files_ms"] = json!(files); }
    // Corpos que a fisica ainda calcula: quem parou tem de dormir.
    let (mut bodies, mut awake) = (0, 0);
    for (b, sleeping) in world.query::<(&RigidBody, Has<avian3d::prelude::Sleeping>)>().iter(world) { if b.is_dynamic() { bodies += 1; awake += !sleeping as u32; } }
    if bodies > 0 { timing["bodies_awake"] = json!(awake); }
    // Animacao de esqueleto por quadro: so quando a cena tem modelo animado.
    let players = world.query::<&AnimationPlayer>().iter(world).count();
    let tm = world.resource::<Timing>();
    if players > 0 && tm.skel_n > 0 { timing["skeleton_ms_avg"] = json!((tm.skel.as_secs_f64() * 1e5 / tm.skel_n as f64).round() / 100.0); timing["animated_models"] = json!(players); }
    // Camera de cinema: so aparece quando a cena usa.
    let cam = world.resource::<rig::Cost>();
    if let Some(p) = world.get_resource::<crate::perf::Perf>() {
        timing["fases"] = crate::perf::report(p);
        if let Some(w) = world.resource::<Timing>().worst_phases(p) { timing["fases_worst"] = w; }
    }
    if let Some(c) = world.get_resource::<crate::ik::Cost>() && c.frames > 0 { timing["ik_ms_avg"] = json!((c.total.as_secs_f64() * 1e5 / c.frames as f64).round() / 100.0); timing["ik_error_cm"] = json!((c.worst as f64 * 1000.0).round() / 10.0); }
    if let Some(c) = world.get_resource::<crate::springs::Cost>() && c.bones > 0 { timing["spring_bones"] = json!({"bones": (c.bones as f64 / c.frames as f64 * 10.0).round() / 10.0, "ms_avg": (c.total.as_secs_f64() * 1e6 / c.frames as f64).round() / 1000.0}); }
    if !tm.net.is_zero() && tm.steps > 0 { timing["net_ms_avg"] = json!((tm.net.as_secs_f64() * 1e5 / tm.steps as f64).round() / 100.0); }
    let net = world.get_resource::<crate::sync::Room>().map(|r| { let s = r.stats; json!({"me": r.me(), "rtt_ms": (s.rtt_ms * 10.0).round() / 10.0, "late_ms": r.lag().round(), "simulated_delay_ms": r.delay(), "lost": s.dropped, "sent": s.sent, "received": s.got, "states_in": s.states_in, "bytes_out": s.bytes_out, "bytes_in": s.bytes_in,
        "kb_per_s": ((s.bytes_in + s.bytes_out) as f64 / r.secs().max(0.001) / 10.24).round() / 100.0}) });
    if cam.frames > 0 { timing["camera_ms_avg"] = json!((cam.total.as_secs_f64() * 1000.0 / cam.frames as f64 * 1000.0).round() / 1000.0); }
    // Malhas que a camera principal desenha por quadro (peca 20).
    if let Some(d) = world.get_resource::<crate::cull::Drawn>().and_then(crate::cull::report) { timing["drawn"] = d; }
    if let Some(d) = crate::offscreen::report(world) { timing["offscreen"] = d; }
    if let Some(mut d) = world.get_resource::<crate::region::Streaming>().and_then(crate::region::report) { d["anim_models"] = json!(crate::anim::cached(world)); timing["regions"] = d; }
    let keys = crate::fx::keys(world);
    let view = world.resource::<crate::view::Cost>();
    if view.frames > 0 { timing["camera_view_ms_avg"] = json!((view.total.as_secs_f64() * 1000.0 / view.frames as f64 * 1000.0).round() / 1000.0); timing["camera_view_draws"] = json!(view.draws); }
    let no = std::mem::take(&mut *world.resource::<Refused>().0.lock().unwrap());
    let rep = script::with(world, |s| {
        for m in no { s.error(m); }
        for m in missing { s.errors.push(format!("capture wasn't saved: {m}")); }
        let vars: std::collections::BTreeMap<String, Value> = s.vars.iter().map(|(k, v)| (k.to_string(), rhai::serde::from_dynamic(v).unwrap_or(Value::Null))).collect();
        let ok = s.errors.is_empty() && a.tick >= a.plan.frames && checks.iter().all(|c| c["pass"] == true);
        json!({"ok": ok, "scene": scene, "frames": a.tick, "simulate_ms": sim, "errors": s.errors, "expect": checks, "vars": vars, "contacts": s.contacts,
            "sounds": s.sounds, "logs": s.logs, "screenshots": a.shots, "track": a.track, "inspect": a.looks, "closeups": a.close, "video_frames": a.filmed,
            "sound_log": s.sound_log.iter().map(|(t, p, v, l)| json!([r(*t), p, r(*v), l])).collect::<Vec<_>>(), "moved_or_created": objs, "destroyed": gone, "animations": anims, "timing": timing, "video_card": !a.blind})
    });
    let mut rep = rep;
    if let Some(n) = net { rep["net"] = n; }
    if let Some(x) = audio { rep["audio"] = x; }
    // Textos de tela com @chave e o que mostram no idioma do fim do run.
    if !keys.is_empty() { rep["keys"] = json!(keys); }
    // Animator (estado de cada camada) e blend shapes no fim: so quando a cena usa.
    if let Some(v) = crate::animator::report(world) { rep["animators"] = v; }
    if let Some(v) = crate::animator::shapes_report(world) { rep["blend_shapes"] = v; }
    { let c = world.resource::<crate::animator::Cost>(); if c.frames > 0 { rep["timing"]["animator_ms_avg"] = json!((c.total.as_secs_f64() * 1e5 / c.frames as f64).round() / 100.0); } }
    if a.plan.profile && let Some(p) = world.get_resource::<crate::profiler::Profiler>() {
        rep["profile"] = crate::profiler::summary(p);
        if let Err(e) = core::ops::write(&a.out.join("profile.json"), &serde_json::to_string(&crate::profiler::export(p)).unwrap()) { eprintln!("{e}"); }
    }
    let ok = rep["ok"] == true;
    if let Err(e) = core::ops::write(&a.out.join("report.json"), &serde_json::to_string_pretty(&rep).unwrap()) { eprintln!("{e}"); }
    a.drain = u32::MAX;
    world.insert_resource(a);
    world.write_message(if ok { AppExit::Success } else { AppExit::error() });
}
