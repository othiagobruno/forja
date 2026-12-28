//! Profiler data (U3): time per part of each frame, memory and drawing, with a short history and spikes.
//!
//! Off by default and free when off: every collecting system has a `run_if(on)` and the script loop asks one
//! `Option` per frame. Whoever shows the data turns it on (the editor's Performance tab while the game plays,
//! `forja run` with `"profile": true`).
//!
//! Parts of a frame (ms):
//! - scripts: the whole script step (the same number `forja run` and bench give), split per file and per function
//!   with the number of calls (what's left is the engine's own work around the calls: what scripts see, commands);
//! - physics: Avian's step (from `PhysicsSystems::First` to `Last`), summed over the fixed steps of the frame;
//! - drawing: the render thread (extract commands up to cleanup). It runs next to the game thread, so the parts
//!   can add up to more than the frame;
//! - screens: Bevy UI (from `UiSystems::Prepare` to `PostLayout`);
//! - sound: the engine's sound systems;
//! - animation: Bevy's `AnimationSystems`;
//! - other: frame time minus the game thread parts and drawing, never below zero.
//!
//! The timed spans are marks between system sets: systems of other parts that run in parallel inside a span are
//! counted in it. Memory is sampled twice per second; drawing (draw calls, triangles, objects, lights with
//! shadow) once per frame, from the render phases (draw calls) and from the lists of what is drawn.
use bevy::{
    app::{AnimationSystems, MainScheduleOrder}, asset::UntypedAssetId, ecs::schedule::ScheduleLabel, prelude::*,
    render::{Render, RenderApp, RenderSystems, mesh::{RenderMesh, RenderMeshBufferInfo}, render_asset::RenderAssets,
        render_phase::{BinnedPhaseItem, SortedPhaseItem, ViewBinnedRenderPhases, ViewSortedRenderPhases}},
    ui::UiSystems,
};
use avian3d::prelude::PhysicsSystems;
use serde_json::{Value, json};
use bevy::platform::time::Instant;
use std::{collections::{HashMap, HashSet, VecDeque}, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering::Relaxed}}};

/// Frames kept in the history (10 s at 60 fps).
pub const FRAMES: usize = 600;
/// Memory samples kept (10 s, two per second).
pub const SAMPLES: usize = 20;
/// Part names, in the order of `Frame::parts`.
pub const PARTS: [&str; 7] = ["scripts", "physics", "drawing", "screens", "sound", "animation", "other"];

/// Limits for a mid-range phone; above them the panel shows a tip. Generic numbers from the Unity and Apple
/// mobile guides: about 100 to 200 draw calls and 100 to 300 thousand triangles per frame, one shadow light.
pub const PHONE: Limits = Limits { draw_calls: 150, triangles: 200_000, objects: 1_000, shadow_lights: 1, memory_mb: 500.0 };

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits { pub draw_calls: u32, pub triangles: u64, pub objects: u32, pub shadow_lights: u32, pub memory_mb: f32 }

/// One script function in one frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Call { pub file: Arc<str>, pub function: Arc<str>, pub ms: f32, pub calls: u32 }

/// Drawing numbers of one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drawing { pub draw_calls: u32, pub triangles: u64, pub objects: u32, pub shadow_lights: u32 }

#[derive(Clone, Debug, Default)]
pub struct Frame {
    /// Frame number since the game started.
    pub n: u64,
    pub ms: f32,
    /// ms per part, in the order of `PARTS`.
    pub parts: [f32; 7],
    /// Fixed physics steps in this frame.
    pub steps: u32,
    pub scripts: Vec<Call>,
    pub drawing: Drawing,
    /// Above the goal (`Profiler::goal_ms`).
    pub spike: bool,
}

/// Memory in MB. Total is what the system counts for the game (the footprint on Apple, resident memory elsewhere);
/// the others are the engine's own count of what each kind of file uses.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Memory { pub at: u64, pub total: f32, pub images: f32,
    /// Of `images`, what still has a copy in the common memory (RAM) besides the video card.
    pub images_ram: f32, pub models: f32, pub sounds: f32, pub scripts: f32, pub other: f32,
    /// Live objects of the scene, and all entities.
    pub objects: u32, pub entities: u32,
    /// The 10 biggest images and models: path and MB.
    pub biggest: Vec<(String, f32)> }

#[derive(Resource)]
pub struct Profiler {
    /// Collecting. Turned on and off by whoever shows the data.
    pub on: bool,
    /// A frame above this is a spike (16.6 ms = 60 fps).
    pub goal_ms: f32,
    frames: VecDeque<Frame>,
    memory: VecDeque<Memory>,
    n: u64,
    open: Option<Instant>,
    physics: (Option<Instant>, f32, u32),
    /// Screens, sound, animation and the whole script step (calls plus what the engine does around them).
    spans: [(Option<Instant>, f32); 4],
    scripts: Arc<Mutex<Clock>>,
    render: Arc<Mutex<RenderSide>>,
    /// `on` for the render world, which can't read this resource.
    render_on: Arc<AtomicBool>,
    sampled: Option<Instant>,
    /// Memory every this many frames instead of twice per second (the `run`: same frames, same samples, any machine).
    pub sample_every: Option<u64>,
    drawing: Drawing,
    triangles: HashMap<AssetId<Mesh>, u64>,
}

impl Default for Profiler {
    fn default() -> Self {
        Self { on: false, goal_ms: 1000.0 / 60.0, frames: VecDeque::with_capacity(FRAMES), memory: VecDeque::with_capacity(SAMPLES), n: 0, open: None,
            physics: (None, 0.0, 0), spans: [(None, 0.0); 4], scripts: default(), render: default(), render_on: default(), sampled: None, sample_every: None, drawing: default(), triangles: default() }
    }
}

/// Script time of the frame being built. Keys are file and function.
#[derive(Default)]
pub struct Clock(HashMap<(Arc<str>, Arc<str>), (f32, u32)>);
impl Clock {
    pub fn add(&mut self, file: &str, function: &str, ms: f32) {
        if let Some(v) = self.0.iter_mut().find(|(k, _)| &*k.0 == file && &*k.1 == function).map(|(_, v)| v) { v.0 += ms; v.1 += 1; return; }
        self.0.insert((file.into(), function.into()), (ms, 1));
    }
}

#[derive(Default)]
struct RenderSide {
    start: Option<Instant>, ms: f32, draw_calls: u32,
    /// Meshes whose data only lives on the video card (terrain, copies): the game asks, and the render side answers, one
    /// frame later, how many triangles each one has.
    asked: HashSet<AssetId<Mesh>>, answers: Vec<(AssetId<Mesh>, u64)>,
}

impl Profiler {
    /// Frames of the history, oldest first.
    pub fn frames(&self) -> impl DoubleEndedIterator<Item = &Frame> + ExactSizeIterator { self.frames.iter() }
    /// Memory samples, oldest first.
    pub fn memory(&self) -> impl DoubleEndedIterator<Item = &Memory> + ExactSizeIterator { self.memory.iter() }
    /// Clears the history (the panel's Clear, or a new play).
    pub fn clear(&mut self) { self.frames.clear(); self.memory.clear(); self.n = 0; self.open = None; self.sampled = None; }
    /// Previous and next spike from frame `n` (the panel's [ and ]).
    pub fn spike_before(&self, n: u64) -> Option<u64> { self.frames.iter().rev().find(|f| f.spike && f.n < n).map(|f| f.n) }
    pub fn spike_after(&self, n: u64) -> Option<u64> { self.frames.iter().find(|f| f.spike && f.n > n).map(|f| f.n) }
    /// The script clock while collecting (the script loop times each call into it).
    pub fn clock(&self) -> Option<Arc<Mutex<Clock>>> { self.on.then(|| self.scripts.clone()) }
}

/// Script clock, when the profiler is on. One lookup per frame for the script loop.
pub fn clock(world: &World) -> Option<Arc<Mutex<Clock>>> { world.get_resource::<Profiler>().and_then(Profiler::clock) }

fn on(p: Option<Res<Profiler>>) -> bool { p.is_some_and(|p| p.on) }

#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct Open;

pub fn plugin(app: &mut App) {
    app.init_resource::<Profiler>();
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_before(First, Open);
    app.add_systems(Open, close.run_if(on))
        .add_systems(FixedPostUpdate, (
            (|mut p: ResMut<Profiler>| p.physics.0 = Some(Instant::now())).before(PhysicsSystems::First).run_if(on),
            (|mut p: ResMut<Profiler>| if let Some(t) = p.physics.0.take() { p.physics.1 += ms(t); p.physics.2 += 1; }).after(PhysicsSystems::Last).run_if(on),
        ))
        .add_systems(PostUpdate, (
            // Screens only count with a screen in the scene: without one, the span only caught other systems running
            // in parallel (0.3 ms in a scene with no screen), and that time is the engine's ("other").
            start(0).before(UiSystems::Prepare).run_if(any_with_component::<Node>), stop(0).after(UiSystems::PostLayout),
            start(2).before(AnimationSystems), stop(2).after(AnimationSystems),
            (drawing, memory).run_if(on),
        ))
        .add_systems(Last, (start(1).before(crate::sound::tend), stop(1).after(crate::sound::tend)))
        .add_systems(FixedUpdate, (start(3).before(crate::script::run), stop(3).after(crate::script::run)));
    let side = { let p = app.world().resource::<Profiler>(); Side(p.render_on.clone(), p.render.clone()) };
    if let Some(r) = app.get_sub_app_mut(RenderApp) {
        r.insert_resource(side);
        r.add_systems(Render, (
            (|s: Res<Side>| s.1.lock().unwrap().start = Some(Instant::now())).in_set(RenderSystems::ExtractCommands),
            draw_calls.after(RenderSystems::Prepare).before(RenderSystems::Render),
            (|s: Res<Side>| { let mut s = s.1.lock().unwrap(); if let Some(t) = s.start.take() { s.ms = ms(t); } }).in_set(RenderSystems::PostCleanup),
        ).run_if(|s: Res<Side>| s.0.load(Relaxed)));
    }
    app.add_systems(Open, (|p: Res<Profiler>| p.render_on.store(p.on, Relaxed)).run_if(resource_changed::<Profiler>));
}

#[derive(Resource)]
struct Side(Arc<AtomicBool>, Arc<Mutex<RenderSide>>);

fn start(k: usize) -> impl IntoScheduleConfigs<ScheduleSystem, ()> {
    (move |mut p: ResMut<Profiler>| p.spans[k].0 = Some(Instant::now())).run_if(on)
}
fn stop(k: usize) -> impl IntoScheduleConfigs<ScheduleSystem, ()> {
    (move |mut p: ResMut<Profiler>| if let Some(t) = p.spans[k].0.take() { p.spans[k].1 += ms(t); }).run_if(on)
}
use bevy::ecs::system::ScheduleSystem;

fn ms(t: Instant) -> f32 { t.elapsed().as_secs_f32() * 1000.0 }

/// Closes the frame that just ended and opens the next one.
fn close(mut p: ResMut<Profiler>) {
    let now = Instant::now();
    let Some(open) = p.open.replace(now) else { p.drop_partial(); return };
    let total = (now - open).as_secs_f32() * 1000.0;
    let mut scripts: Vec<Call> = std::mem::take(&mut p.scripts.lock().unwrap().0).into_iter()
        .map(|((file, function), (ms, calls))| Call { file, function, ms, calls }).collect();
    scripts.sort_by(|a, b| b.ms.total_cmp(&a.ms));
    let (render, draw_calls) = { let r = p.render.lock().unwrap(); (r.ms, r.draw_calls) };
    // The script part is the whole script step (what `run` and bench call scripts); the files split the calls.
    let s: f32 = p.spans[3].1.max(scripts.iter().map(|c| c.ms).sum());
    let (physics, steps) = (p.physics.1, p.physics.2);
    let [ui, sound, anim] = [p.spans[0].1, p.spans[1].1, p.spans[2].1];
    let other = (total - s - physics - ui - sound - anim - render).max(0.0);
    p.n += 1;
    let drawing = Drawing { draw_calls, ..p.drawing };
    let frame = Frame { n: p.n, ms: total, parts: [s, physics, render, ui, sound, anim, other], steps, scripts, drawing, spike: total > p.goal_ms };
    if p.frames.len() == FRAMES { p.frames.pop_front(); }
    p.frames.push_back(frame);
    p.drop_partial();
}

impl Profiler {
    /// Starts the next frame from zero (also when collecting starts in the middle of a frame).
    fn drop_partial(&mut self) {
        self.physics = (None, 0.0, 0);
        self.spans.fill((None, 0.0));
        self.scripts.lock().unwrap().0.clear();
    }
}

/// Draw calls of the last render frame, counted from the render phases of every view (cameras and shadow
/// lights). Each bin of the same mesh is one draw (instances of a mesh go together), each unbatched item one draw.
fn draw_calls(world: &World) {
    use bevy::core_pipeline::core_3d::{AlphaMask3d, Opaque3d, Transparent3d};
    use bevy::pbr::Shadow;
    let mut n = 0usize;
    n += binned::<Opaque3d>(world) + binned::<AlphaMask3d>(world) + binned::<Shadow>(world);
    n += sorted::<Transparent3d>(world) + sorted::<bevy::core_pipeline::core_2d::Transparent2d>(world) + sorted::<bevy::ui_render::TransparentUi>(world);
    let Some(side) = world.get_resource::<Side>() else { return };
    let mut s = side.1.lock().unwrap();
    s.draw_calls = n as u32;
    let asked = std::mem::take(&mut s.asked);
    if let Some(all) = world.get_resource::<RenderAssets<RenderMesh>>() { s.answers.extend(asked.into_iter().filter_map(|id| Some((id, on_card(all.get(id)?))))); }
}

/// Triangles of a mesh on the video card.
fn on_card(m: &RenderMesh) -> u64 {
    if m.primitive_topology() != bevy::mesh::PrimitiveTopology::TriangleList { return 0; }
    match m.buffer_info { RenderMeshBufferInfo::Indexed { count, .. } => count as u64 / 3, RenderMeshBufferInfo::NonIndexed => m.vertex_count as u64 / 3 }
}

fn binned<P: BinnedPhaseItem>(world: &World) -> usize {
    world.get_resource::<ViewBinnedRenderPhases<P>>().map_or(0, |v| v.0.values().map(|p| {
        // Ordered by the card (draws.rs), a whole list is one call, however many meshes it draws. Ordered by the processor, each
        // group of equal objects is one.
        p.multidrawable_meshes.len() + p.batchable_meshes.len()
            + p.unbatchable_meshes.values().map(|u| u.entities.len()).sum::<usize>() + p.non_mesh_items.values().map(|u| u.entities.len()).sum::<usize>()
    }).sum())
}

fn sorted<P: SortedPhaseItem>(world: &World) -> usize {
    world.get_resource::<ViewSortedRenderPhases<P>>().map_or(0, |v| v.0.values().map(|p| draws(p.items.values().map(|i| i.batch_range().len()))).sum())
}

/// Draws of a sorted list, read as the card gets it: an item draws itself and the ones that follow it in its group (`groups` has the
/// size of each item's group, 0 = goes in the group of another or draws nothing).
fn draws(groups: impl Iterator<Item = usize>) -> usize {
    let (mut n, mut inside) = (0, 0);
    for g in groups {
        if inside > 0 { inside -= 1; } else if g > 0 { n += 1; inside = g - 1; }
    }
    n
}

/// What this frame draws: objects, triangles and lights that cast shadows.
#[allow(clippy::type_complexity)]
fn drawing(mut p: ResMut<Profiler>, meshes: Res<Assets<Mesh>>, mut ev: MessageReader<AssetEvent<Mesh>>, slim: Option<Res<crate::thrift::Slim>>, (lists, shown): (crate::cull::Lists, Query<&Mesh3d>),
    lights: Query<(Option<&PointLight>, Option<&SpotLight>, Option<&DirectionalLight>, &ViewVisibility), Or<(With<PointLight>, With<SpotLight>, With<DirectionalLight>)>>) {
    let mut d = Drawing::default();
    let answers = std::mem::take(&mut p.render.lock().unwrap().answers);
    p.triangles.extend(answers);
    let mut ask = HashSet::new();
    // A mesh that changed is counted again; until the answer comes, the number it had stays.
    for e in ev.read() { match e {
        AssetEvent::Modified { id } if p.triangles.contains_key(id) => { ask.insert(*id); }
        AssetEvent::Removed { id } => { p.triangles.remove(id); }
        _ => {}
    } }
    for m in lists.meshes().iter().filter_map(|e| shown.get(*e).ok()) {
        d.objects += 1;
        let id = m.id();
        let t = match p.triangles.get(&id) { Some(t) => *t, None => {
            // The triangles of a model are on the video card: `slim` remembers how many. Of the other meshes there, the card says.
            let Some(t) = slim.as_ref().and_then(|s| s.triangles(id)).or_else(|| meshes.get(id).and_then(triangles)) else { ask.insert(id); continue };
            p.triangles.insert(id, t);
            t
        } };
        d.triangles += t;
    }
    if !ask.is_empty() { p.render.lock().unwrap().asked.extend(ask); }
    for (pl, sl, dl, v) in &lights {
        let shadows = pl.is_some_and(|l| l.shadow_maps_enabled) || sl.is_some_and(|l| l.shadow_maps_enabled) || dl.is_some_and(|l| l.shadow_maps_enabled);
        if shadows && (dl.is_some() || v.get()) { d.shadow_lights += 1; }
    }
    p.drawing = d;
}

/// Triangles of a mesh. None = its data is no longer in common memory (the render side knows, `on_card`).
pub(crate) fn triangles(m: &Mesh) -> Option<u64> {
    if m.primitive_topology() != bevy::mesh::PrimitiveTopology::TriangleList { return Some(0); }
    match m.try_indices_option() {
        Ok(Some(i)) => Some(i.len() as u64 / 3),
        Ok(None) => m.try_attributes().ok().and_then(|mut a| a.next()).map(|(_, d)| d.len() as u64 / 3),
        Err(_) => None,
    }
}

/// Twice per second: memory of the process and of each kind of file.
fn memory(world: &mut World) {
    let now = Instant::now();
    let p = world.resource::<Profiler>();
    let due = match p.sample_every { Some(k) => p.n.is_multiple_of(k.max(1)), None => p.sampled.is_none_or(|t| (now - t).as_secs_f32() >= 0.5) };
    if !due { return; }
    world.resource_mut::<Profiler>().sampled = Some(now);
    const MB: f32 = 1024.0 * 1024.0;
    let server = world.resource::<AssetServer>().clone();
    let mut files: Vec<(UntypedAssetId, f32)> = vec![];
    let images: f32 = world.resource::<Assets<Image>>().iter().map(|(id, i)| { let b = image_bytes(i) as f32 / MB; files.push((id.untyped(), b)); b }).sum();
    let images_ram: f32 = world.resource::<Assets<Image>>().iter().filter_map(|(_, i)| i.data.as_ref()).map(|d| d.len() as f32).sum::<f32>() / MB;
    // On the video card, plus the points and triangles of a model that stay in common memory.
    let slim = world.get_resource::<crate::thrift::Slim>();
    let models: f32 = world.resource::<Assets<Mesh>>().iter().map(|(id, m)| { let b = (mesh_bytes(m) + slim.map_or(0, |s| s.bytes(id))) as f32 / MB; files.push((id.untyped(), b)); b }).sum();
    let mut by_path: HashMap<String, f32> = HashMap::new();
    let sounds: f32 = world.get_resource::<crate::sound::Sounds>().map_or(0.0, |s| s.kept().map(|(p, b)| { let b = b as f32 / MB; *by_path.entry(p.into()).or_default() += b; b }).sum());
    // Script text: the code the engine keeps compiled is about this size.
    let scripts: f32 = world.resource::<Assets<crate::ScriptAsset>>().iter().map(|(_, s)| s.0.len() as f32).sum::<f32>() / MB;
    // Files with a path, biggest first; meshes of one model share the model's path.
    // An image that `forja textures` took out of a model counts for the model.
    let ready = world.get_resource::<crate::ready::ProjectFiles>();
    for (id, b) in files {
        let Some(p) = server.get_path(id).map(|p| p.path().to_string_lossy().into_owned()) else { continue };
        *by_path.entry(ready.and_then(|r| r.model_of(&p)).unwrap_or(p)).or_default() += b;
    }
    let mut biggest: Vec<(String, f32)> = by_path.into_iter().collect();
    biggest.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    biggest.truncate(10);
    let total = process_bytes().map_or(images + models + sounds + scripts, |b| b as f32 / MB);
    let objects = world.query::<&crate::Obj>().iter(world).count() as u32;
    let entities = world.entities().count_spawned();
    let mut p = world.resource_mut::<Profiler>();
    let at = p.n;
    if p.memory.len() == SAMPLES { p.memory.pop_front(); }
    p.memory.push_back(Memory { at, total, images, images_ram, models, sounds, scripts, other: (total - images - models - sounds - scripts).max(0.0), objects, entities, biggest });
}

/// Bytes of an image: its data, or (only on the video card) what its size and format take, with mip levels.
pub fn image_bytes(i: &Image) -> u64 {
    if let Some(d) = &i.data { return d.len() as u64; }
    let s = i.texture_descriptor.size;
    let block = i.texture_descriptor.format.block_copy_size(None).unwrap_or(4) as u64;
    let (bw, bh) = i.texture_descriptor.format.block_dimensions();
    let mut total = 0;
    for level in 0..i.texture_descriptor.mip_level_count.max(1) {
        let (w, h) = ((s.width >> level).max(1), (s.height >> level).max(1));
        total += w.div_ceil(bw) as u64 * h.div_ceil(bh) as u64 * block * s.depth_or_array_layers as u64;
    }
    total
}

/// Bytes of a mesh still on the CPU side: vertices and indices. A mesh that only lives on the video card counts 0.
pub fn mesh_bytes(m: &Mesh) -> u64 {
    let v: u64 = m.try_attributes().map_or(0, |a| a.map(|(_, d)| d.get_bytes().len() as u64).sum());
    let i = match m.try_indices_option() { Ok(Some(bevy::mesh::Indices::U16(x))) => x.len() as u64 * 2, Ok(Some(bevy::mesh::Indices::U32(x))) => x.len() as u64 * 4, _ => 0 };
    v + i
}

/// What the system counts for this process: the footprint on Apple (the number Xcode shows), resident memory on
/// Linux and Android. None elsewhere.
pub fn process_bytes() -> Option<u64> {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        // task_vm_info up to phys_footprint (mach/task_info.h, pack 4).
        #[repr(C, packed(4))]
        #[derive(Default)]
        struct Info { virtual_size: u64, region_count: i32, page_size: i32, resident: u64, resident_peak: u64, device: u64, device_peak: u64, internal: u64, internal_peak: u64,
            external: u64, external_peak: u64, reusable: u64, reusable_peak: u64, pv_pmap: u64, pv_resident: u64, pv_virtual: u64, compressed: u64, compressed_peak: u64,
            compressed_lifetime: u64, phys_footprint: u64 }
        unsafe extern "C" {
            static mach_task_self_: u32;
            fn task_info(task: u32, flavor: i32, info: *mut i32, count: *mut u32) -> i32;
        }
        let mut info = Info::default();
        let mut count = (std::mem::size_of::<Info>() / 4) as u32;
        // TASK_VM_INFO = 22. SAFETY: `info` is a buffer of `count` 32-bit words; the kernel writes at most that.
        let r = unsafe { task_info(mach_task_self_, 22, (&raw mut info).cast(), &mut count) };
        (r == 0).then_some(info.phys_footprint)
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        let s = std::fs::read_to_string("/proc/self/statm").ok()?;
        Some(s.split_whitespace().nth(1)?.parse::<u64>().ok()? * 4096)
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "linux", target_os = "android")))]
    { None }
}

/// Two decimals; `+ 0.0` turns -0.0 (the sum of nothing) into 0.0, so the panel never shows "-0,0 MB".
fn r2(v: f32) -> f64 { (v as f64 * 100.0).round() / 100.0 + 0.0 }

/// Short summary for the AI (MCP) and the `run` report: average per part, the 5 most expensive script functions and
/// files, the spikes, memory and drawing against the phone limits.
pub fn summary(p: &Profiler) -> Value {
    let n = p.frames.len().max(1) as f32;
    let avg = |k: usize| p.frames.iter().map(|f| f.parts[k]).sum::<f32>() / n;
    let mut parts: Vec<(&str, f32)> = PARTS.iter().enumerate().map(|(k, name)| (*name, avg(k))).collect();
    parts.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut files: HashMap<&str, (f32, u32)> = HashMap::new();
    let mut funcs: HashMap<(&str, &str), (f32, u32)> = HashMap::new();
    for f in &p.frames { for c in &f.scripts {
        let e = files.entry(&c.file).or_default(); e.0 += c.ms; e.1 += c.calls;
        let e = funcs.entry((&c.file, &c.function)).or_default(); e.0 += c.ms; e.1 += c.calls;
    } }
    let mut files: Vec<_> = files.into_iter().collect();
    files.sort_by(|a, b| b.1.0.total_cmp(&a.1.0).then_with(|| a.0.cmp(b.0)));
    let mut funcs: Vec<_> = funcs.into_iter().collect();
    funcs.sort_by(|a, b| b.1.0.total_cmp(&a.1.0).then_with(|| a.0.cmp(&b.0)));
    let spikes: Vec<Value> = p.frames.iter().filter(|f| f.spike).map(|f| {
        let k = (0..7).max_by(|a, b| f.parts[*a].total_cmp(&f.parts[*b])).unwrap_or(6);
        json!({"frame": f.n, "ms": r2(f.ms), "biggest": PARTS[k], "biggest_ms": r2(f.parts[k])})
    }).collect();
    let d = p.frames.back().map(|f| f.drawing).unwrap_or_default();
    let mem = p.memory.back();
    let mut tips = vec![];
    if d.draw_calls > PHONE.draw_calls { tips.push("draw_calls"); }
    if d.triangles > PHONE.triangles { tips.push("triangles"); }
    if d.objects > PHONE.objects { tips.push("objects"); }
    if d.shadow_lights > PHONE.shadow_lights { tips.push("shadow_lights"); }
    if mem.is_some_and(|m| m.total > PHONE.memory_mb) { tips.push("memory"); }
    let frame_avg = p.frames.iter().map(|f| f.ms).sum::<f32>() / n;
    json!({
        "frames": p.frames.len(), "frame_ms": r2(frame_avg), "goal_ms": r2(p.goal_ms),
        "parts": parts.iter().map(|(k, v)| json!({"part": k, "ms": r2(*v)})).collect::<Vec<_>>(),
        "script_files": files.iter().take(5).map(|(f, (ms, c))| json!({"file": f, "ms": r2(ms / n), "calls": c})).collect::<Vec<_>>(),
        "script_functions": funcs.iter().take(5).map(|((f, g), (ms, c))| json!({"file": f, "function": g, "ms": r2(ms / n), "calls": c})).collect::<Vec<_>>(),
        "spikes": spikes.len(), "spike_frames": spikes.into_iter().rev().take(10).collect::<Vec<_>>(),
        "drawing": {"draw_calls": d.draw_calls, "triangles": d.triangles, "objects": d.objects, "shadow_lights": d.shadow_lights},
        "memory": mem.map(memory_json),
        "over_phone_limits": tips,
    })
}

fn memory_json(m: &Memory) -> Value {
    json!({"total_mb": r2(m.total), "images_mb": r2(m.images), "images_ram_mb": r2(m.images_ram), "models_mb": r2(m.models), "sounds_mb": r2(m.sounds), "scripts_mb": r2(m.scripts), "other_mb": r2(m.other),
        "objects": m.objects, "entities": m.entities, "biggest": m.biggest.iter().map(|(p, b)| json!({"file": p, "mb": r2(*b)})).collect::<Vec<_>>()})
}

/// Everything collected, for a file the panel opens (`forja run` with `"profile": true` saves it as profile.json).
pub fn export(p: &Profiler) -> Value {
    json!({
        "version": 1, "parts": PARTS, "goal_ms": r2(p.goal_ms),
        "limits": {"draw_calls": PHONE.draw_calls, "triangles": PHONE.triangles, "objects": PHONE.objects, "shadow_lights": PHONE.shadow_lights, "memory_mb": PHONE.memory_mb},
        "frames": p.frames.iter().map(|f| json!({
            "n": f.n, "ms": r2(f.ms), "parts": f.parts.iter().map(|v| r2(*v)).collect::<Vec<_>>(), "steps": f.steps, "spike": f.spike,
            "scripts": f.scripts.iter().map(|c| json!({"file": &*c.file, "function": &*c.function, "ms": r2(c.ms), "calls": c.calls})).collect::<Vec<_>>(),
            "drawing": {"draw_calls": f.drawing.draw_calls, "triangles": f.drawing.triangles, "objects": f.drawing.objects, "shadow_lights": f.drawing.shadow_lights},
        })).collect::<Vec<_>>(),
        "memory": p.memory.iter().map(|m| { let mut v = memory_json(m); v["frame"] = json!(m.at); v }).collect::<Vec<_>>(),
        "summary": summary(p),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Items that the card gets together count as one draw; what draws nothing does not count.
    #[test]
    fn a_group_is_one_draw() {
        assert_eq!(draws([1, 1, 1].into_iter()), 3);
        assert_eq!(draws([3, 0, 0, 1, 2, 0].into_iter()), 3);
        assert_eq!(draws([0, 2, 1, 0, 1].into_iter()), 2);
    }

    #[test]
    fn clock_adds_calls_of_the_same_function() {
        let mut c = Clock::default();
        c.add("scripts/a.rhai", "on_update", 1.0);
        c.add("scripts/a.rhai", "on_update", 0.5);
        c.add("scripts/b.rhai", "on_update", 2.0);
        assert_eq!(c.0[&(Arc::from("scripts/a.rhai"), Arc::from("on_update"))], (1.5, 2));
        assert_eq!(c.0.len(), 2);
    }

    #[test]
    fn image_on_the_card_counts_its_mips() {
        let mut i = Image::default();
        i.texture_descriptor.size = bevy::render::render_resource::Extent3d { width: 256, height: 256, depth_or_array_layers: 1 };
        i.texture_descriptor.format = bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb;
        i.texture_descriptor.mip_level_count = 9;
        i.data = None;
        // 256² * 4 bytes * (1 + 1/4 + 1/16 ...) ≈ 4/3.
        assert_eq!(image_bytes(&i), (0..9).map(|l| ((256u64 >> l).max(1)).pow(2) * 4).sum::<u64>());
    }

    #[test]
    fn the_process_has_memory() {
        if cfg!(any(target_os = "macos", target_os = "linux")) { assert!(process_bytes().is_some_and(|b| b > 1_000_000)); }
    }
}
