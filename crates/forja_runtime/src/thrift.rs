//! Economia de memoria: cada imagem fica so na placa de video, e o que saiu da cena sai da memoria.
use crate::{core::compact::Spot, model_files::{Points, again}, *};
use bevy::{asset::{AssetEventSystems, RenderAssetUsages}, core_pipeline::{Core2d, Core3d}, ecs::schedule::{InternedScheduleLabel, ScheduleLabel, SharingExecutor, SingleThreadedExecutor}, image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor}, light::{DirectionalLightShadowMap, PointLightShadowMap}, log::LogPlugin,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues}, platform::time::Instant, render::{Extract, ExtractSchedule, Render, RenderApp, RenderPlugin, RenderSystems, mesh::RenderMesh, render_asset::{AssetExtractionSystems, ExtractedAssets},
    render_resource::{PipelineCache, TextureUsages}, renderer::RenderGraph, settings::{InstanceFlags, MemoryHints, WgpuSettings}}};
use std::{collections::HashSet, sync::Arc, time::Duration};

/// Graphics device of every Forja app: game, `forja run` and editor. On Android, Windows and Linux the program reserves
/// the video memory in blocks, one at least for each kind of memory. Bevy asks for 128 to 256 MB each time (64 to 128 MB
/// of what the processor also sees), so a small game kept about 192 MB reserved and almost empty. Here the blocks have 8
/// to 64 MB (4 to 32 MB): nothing changes per frame, and a big game only asks for a few more of them while it loads. On
/// the Mac and the iPhone the system reserves what each image needs, with or without this.
pub fn graphics() -> RenderPlugin { RenderPlugin { render_creation: settings().into(), ..default() } }
/// What `graphics` asks of the card.
pub(crate) fn settings() -> WgpuSettings {
    let mut s = WgpuSettings { memory_hints: MemoryHints::MemoryUsage, ..default() };
    // Most objects are drawn with numbers that the video card wrote itself (how many, from where). Before each of these
    // draws, wgpu makes the card read the numbers again and copy them to another buffer, in case they are wrong. Only
    // Bevy writes them, and only DirectX 12 needs the copy to draw. Bevy means to take this out of a finished game, but
    // it only does when DirectX 12 is not in the list of what could be used, and by default it is, also on the Mac.
    if !cfg!(windows) { s.instance_flags.remove(InstanceFlags::VALIDATION_INDIRECT_CALL); }
    s
}

/// The log of every Forja app that people open: game and editor. `image_bits.rs` reads the PNG files in the place of Bevy's own
/// loader, on purpose, and Bevy would warn about the two of them each time the app opens.
pub fn log() -> LogPlugin { LogPlugin { filter: format!("{}bevy_asset::server::loaders=error,", bevy::log::DEFAULT_FILTER), ..default() } }

/// Threads that run the systems of the game, besides the game's own and the one that draws.
const WORKERS: usize = 2;
/// Threads of every Forja app: game, `forja run` and editor. A frame is hundreds of very small systems, and waking up one more
/// thread for each of them costs more than its help: with every core of a computer a frame took longer and spent almost twice
/// the processor (docs/BENCH.md, "Threads of the game"). The threads that read files and prepare shaders are others: they stay
/// as Bevy splits them, and only work while something loads. `FORJA_THREADS=n` limits all of them together (scripts/queue.sh
/// sets it, so that tests leave cores free), and `FORJA_X_WORKERS=n` changes this number, only to measure.
pub fn threads() -> TaskPoolPlugin {
    let mut o = asked("FORJA_THREADS").map_or_else(default, TaskPoolOptions::with_num_threads);
    o.compute.max_threads = asked("FORJA_X_WORKERS").unwrap_or(WORKERS);
    TaskPoolPlugin { task_pool_options: o }
}
fn asked(name: &str) -> Option<usize> { std::env::var(name).ok().and_then(|v| v.parse().ok()).filter(|n| *n > 0) }
/// Cores that help while something loads (mips.rs, vertices.rs): all of them, or `FORJA_THREADS`.
pub(crate) fn cores() -> usize { asked("FORJA_THREADS").unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get())) }
/// Runs everything on so many cores, this one among them, and waits. The threads start and end here: those of the game are
/// few (`threads`), and this is the one moment when all the cores help.
pub(crate) fn share(cores: usize, work: impl Iterator<Item = impl FnOnce()> + Send) {
    let work = std::sync::Mutex::new(work);
    let turn = || loop {
        let next = work.lock().unwrap().next(); // the others wait only for this line
        match next { Some(f) => f(), None => break }
    };
    std::thread::scope(|s| {
        for _ in 1..cores { s.spawn(turn); }
        turn();
    });
}

/// The groups of systems of a frame, in their order.
fn groups() -> [InternedScheduleLabel; 11] {
    [First.intern(), PreUpdate.intern(), FixedFirst.intern(), FixedPreUpdate.intern(), FixedUpdate.intern(), FixedPostUpdate.intern(), FixedLast.intern(),
        SceneSwitch.intern(), Update.intern(), PostUpdate.intern(), Last.intern()]
}
/// The systems of the game run one after the other, in the thread of the game. Most of them take less than handing one to another
/// thread and hearing back, so in order a frame is as short or shorter, and spends less of the processor (docs/BENCH.md, "Threads
/// of the game"). What is big still shares itself out: physics and visibility cut their own lists between the threads of
/// `threads`. The drawing has its own groups (`drawing`) and its own thread.
/// `FORJA_X_PARALLEL=1` goes back to several threads, only to measure.
pub(crate) fn in_order(app: &mut App) {
    if std::env::var_os("FORJA_X_PARALLEL").is_some() { return; }
    for g in groups() { app.edit_schedule(g, |s| { s.set_executor(SingleThreadedExecutor::new()); }); }
    if let Some(r) = app.get_sub_app_mut(RenderApp) { drawing(r); }
}
/// The systems that draw: about 300 small ones, and a few that take long (the list of what to draw, the orders for the card).
/// Nothing in the game sees their order, so a long one may go to another thread while this one goes on with the small ones.
fn drawing(render: &mut SubApp) {
    for g in [ExtractSchedule.intern(), Render.intern(), RenderGraph.intern(), Core3d.intern(), Core2d.intern()] {
        // On the web there is no other thread to call.
        render.edit_schedule(g, |s| { if cfg!(target_arch = "wasm32") { s.set_executor(SingleThreadedExecutor::new()); } else { s.set_executor(SharingExecutor::new()); } });
    }
    // What is taken from the game is applied later, in the thread that draws (`apply_extract_commands`), and not while the game waits.
    render.edit_schedule(ExtractSchedule, |s| { s.set_apply_final_deferred(false); });
}

/// What an image needs besides the plain way of reading it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Need {
    /// `pixel_art`: hard pixels.
    Sharp,
    /// `texture_tile` and shader images: repeats instead of stretching the border.
    Repeat,
    /// Texture of a 3D object: smaller versions for far away (mips.rs).
    Mips,
    /// `blend: "cutout"`: the smaller versions keep as many holes as the image (mips.rs).
    Cut,
}
/// Image files that need each thing.
#[derive(Resource, Default)]
pub(crate) struct Needs { pub(crate) sharp: HashSet<String>, repeat: HashSet<String>, pub(crate) mips: HashSet<String>, pub(crate) cut: HashSet<String> }
/// O jogo roda sem placa de video (testes): os pontos das imagens nao servem para nada.
#[derive(Resource)]
pub(crate) struct Blind(pub(crate) bool);
pub(crate) fn blind(world: &World) -> bool { world.get_resource::<Blind>().is_some_and(|b| b.0) }

/// Sombra do sol no jogo.
const SHADOW: usize = 2048;
/// Editor parado: pesa 24 MB a menos e ninguem ve a diferenca.
const EDIT_SHADOW: usize = 1024;
/// Lamp (cube) shadow, per face, on every quality (Rodrigo, 18/12: lightness first; 512 is enough edge for a phone).
/// FORJA_X_LAMP_1024=1 goes back to 1024 on high, only to measure the difference.
const LAMP_SHADOW: usize = 512;
/// A Bevy reserva a textura de sombra mesmo sem nenhuma luz com sombra; assim ela custa quase nada.
const NONE: usize = 16;

pub fn plugin(app: &mut App) {
    let blind = app.get_sub_app(RenderApp).is_none();
    if blind { crate::blind::plugin(app); }
    if let Some(r) = app.get_sub_app_mut(RenderApp) {
        r.insert_resource(vertices::buffers()).add_systems(ExtractSchedule, boxes.after(AssetExtractionSystems)).add_systems(Render, (shader_code, spare_rows).in_set(RenderSystems::Cleanup));
    }
    app.init_resource::<Needs>().init_resource::<Slim>().init_resource::<auto_lod::AutoLods>().init_resource::<hidden::Walls>().insert_resource(Blind(blind))
        .insert_resource(DirectionalLightShadowMap { size: NONE }).insert_resource(PointLightShadowMap { size: NONE })
        .add_systems(First, slim_down.run_if(|s: Res<Slim>| !s.leaving.is_empty()))
        .add_systems(PostUpdate, ((change(crate::card::open).run_if(crate::card::whole_blocks).before(crate::mips::made), change(crate::card::half).run_if(crate::card::half_floats).after(crate::mips::made), images.after(crate::mips::made), changed::<StandardMaterial>, models).after(AssetEventSystems), shadows))
        .add_systems(Last, (cascades, spare_rows, close.run_if(|s: Res<Slim>| !s.open.is_empty()), leave));
}

/// The code of a shader, read and checked, is what the version of the video card is made from. A version that is ready does
/// not need it: only a new one made from the same code does. So all of it stays while a scene asks for versions, and when
/// none was asked for a while only the last ones used do. A big open map had 56 MB of it.
#[derive(Default)]
struct ShaderCode { seen: (usize, usize), since: Option<Instant> }
impl ShaderCode {
    const QUIET: Duration = Duration::from_secs(5);

    /// `now`: how many versions exist, and how many are not ready (some may wait forever for a file that is missing).
    /// Answers true once, when none of that changed for a while.
    fn rests(&mut self, now: (usize, usize), at: Instant) -> bool {
        if now != self.seen { (self.seen, self.since) = (now, Some(at)); }
        self.since.take_if(|t| at - *t >= Self::QUIET).is_some()
    }
}
fn shader_code(all: Res<PipelineCache>, mut code: Local<ShaderCode>) {
    let now = (all.pipelines().count(), all.waiting_pipelines().count());
    if !code.rests(now, Instant::now()) { return; }
    // Thousands of small pieces of memory: another thread gives them back, and no frame waits for it.
    let old = bevy::shader::old_modules(8);
    bevy::tasks::AsyncComputeTaskPool::get().spawn(async move { drop(old) }).detach();
}

/// Bevy keeps the entities in tables, one per kind, and each component that an entity gets moves it to another table. The ones
/// on the way stay, with room for four rows, and a big scene leaves thousands of them. In each frame a few give back the
/// memory of the rows that they do not have (third_party/bevy_ecs): no frame waits, and all of them are done in seconds.
fn spare_rows(world: &mut World, mut at: Local<usize>) { world.trim_tables(&mut at, 16); }

/// Cameras e sois com sombra, para `cascades`.
type Suns = (Query<'static, 'static, (Entity, &'static Camera)>, Query<'static, 'static, (&'static DirectionalLight, &'static bevy::light::Cascades)>);

/// Toda camera ligada tem as cascatas de sombra de cada sol antes de desenhar.
///
/// A Bevy calcula as cascatas no PostUpdate, so para as cameras ja ligadas, e o desenho le `cascades[camera]` com
/// unwrap (bevy_pbr light.rs). Camera ligada ou criada depois disso no mesmo quadro (as 6 da sonda de reflexo, o
/// `forja run` que so desenha perto das fotos, o jogo voltando do segundo plano numa troca de cena) fechava o jogo.
/// Aqui, no fim do quadro, quem ficou sem cascatas ganha o calculo de novo. Parado, e uma busca num mapa por camera.
pub fn cascades(world: &mut World, mut state: Local<Option<bevy::ecs::system::SystemState<Suns>>>) {
    let st = state.get_or_insert_with(|| bevy::ecs::system::SystemState::new(world));
    let Ok((cams, suns)) = st.get(world) else { return };
    let missing = suns.iter().filter(|(l, _)| l.shadow_maps_enabled)
        .any(|(_, c)| cams.iter().any(|(e, cam)| cam.is_active && !c.cascades.contains_key(&e)));
    if !missing { return; }
    // Na ordem da Bevy: cascatas, os recortes delas e o que cada recorte ve (sem isso a sombra sai vazia).
    let _ = world.run_system_cached(bevy::light::cascade::build_directional_light_cascades);
    let _ = world.run_system_cached(bevy::light::update_directional_light_frusta);
    let _ = world.run_system_cached(bevy::light::check_dir_light_mesh_visibility);
}

/// Says how the image is read. The same file stays one image in memory. If it is already on the video card without
/// something in `all`, it loads again: once, however many things are new.
pub fn need(world: &mut World, path: &str, all: &[Need]) {
    let Some(mut s) = world.get_resource_mut::<Needs>() else { return };
    let mut new = false;
    for n in all {
        let set = match n { Need::Sharp => &mut s.sharp, Need::Repeat => &mut s.repeat, Need::Mips => &mut s.mips, Need::Cut => &mut s.cut };
        new |= !set.contains(path) && set.insert(path.into());
    }
    let Some(server) = world.get_resource::<AssetServer>().filter(|_| new) else { return };
    if server.get_handle::<Image>(path.to_string()).is_some_and(|h| server.is_loaded(h.id())) { server.reload(path.to_string()); }
}

/// What the images of an object need, as the scene says. Whoever loads files before the objects exist tells `need`
/// first: found out only when the object appeared, the image was already on the video card and the file was read and
/// decoded again, up to 3 times.
pub fn needs(c: &core::Components) -> Vec<(String, &'static [Need])> {
    use Need::*;
    let mut v: Vec<(String, &'static [Need])> = vec![];
    let flat = |sharp: bool| -> &'static [Need] { if sharp { &[Sharp, Mips] } else { &[Mips] } };
    if let Some(s) = &c.sprite { v.push((s.image.clone(), flat(s.pixel_art))); }
    if let Some(m) = &c.tilemap { v.push((m.image.clone(), flat(m.pixel_art))); }
    if let Some(m) = &c.mesh {
        let own = c.materials.as_ref().and_then(|x| x.for_part(&["*"]));
        let (shown, repeats) = (spawn::image(m, own.as_ref()), spawn::tile(m, own.as_ref()) > 0.0);
        for t in [m.texture.as_ref(), shown.filter(|t| m.texture.as_ref() != Some(t))].into_iter().flatten() {
            v.push((t.clone(), if repeats && shown == Some(t) { &[Repeat, Mips] } else { &[Mips] }));
        }
    }
    let cutout = |b: &Option<core::material::Blend>| *b == Some(core::material::Blend::Cutout);
    for m in c.materials.iter().flat_map(|m| m.0.values()).filter(|m| cutout(&m.blend)) {
        let of = m.texture.as_ref().filter(|t| !t.is_empty()).or(c.mesh.as_ref().and_then(|m| m.texture.as_ref()));
        v.extend(of.map(|t| (t.clone(), &[Mips, Cut] as &'static [Need])));
    }
    // The same file may also be a shader's image.
    if let Some(s) = &c.shader {
        let image = |p: &&str| [".png", ".jpg", ".jpeg"].iter().any(|x| p.to_lowercase().ends_with(x));
        let all: &'static [Need] = if cutout(&s.blend) { &[Repeat, Mips, Cut] } else { &[Repeat, Mips] };
        v.extend(s.params.values().filter_map(|p| p.as_str()).filter(image).map(|p| (p.to_string(), all)));
    }
    v
}

/// The images of a material, in every slot.
pub(crate) trait Pictures: Asset {
    fn pictures(&self) -> impl Iterator<Item = &Handle<Image>>;
}
impl Pictures for StandardMaterial {
    fn pictures(&self) -> impl Iterator<Item = &Handle<Image>> {
        [&self.base_color_texture, &self.emissive_texture, &self.metallic_roughness_texture, &self.normal_map_texture, &self.occlusion_texture, &self.depth_map].into_iter().flatten()
    }
}
/// On the video card a material keeps the texture it had until something touches it. When an image file changes, this
/// touches the materials that use it.
pub(crate) fn changed<M: Pictures>(mut ev: MessageReader<AssetEvent<Image>>, mut mats: ResMut<Assets<M>>, server: Option<Res<AssetServer>>) {
    let Some(server) = server else { return };
    let new: HashSet<AssetId<Image>> = ev.read().filter_map(|e| match e { AssetEvent::Modified { id } if server.get_path(*id).is_some() => Some(*id), _ => None }).collect();
    if new.is_empty() { return; }
    let users: Vec<_> = mats.iter().filter(|(_, m)| m.pictures().any(|h| new.contains(&h.id()))).map(|(id, _)| id).collect();
    for m in users { if let Some(m) = mats.get_mut(m) { m.into_inner(); } }
}

/// On a card that does not take some kind of image, each one that is going to it changes first (card.rs).
fn change(to: fn(&mut Image)) -> impl FnMut(MessageReader<AssetEvent<Image>>, ResMut<Assets<Image>>) {
    move |mut ev, mut all| for e in ev.read() {
        let (AssetEvent::Added { id } | AssetEvent::Modified { id }) = *e else { continue };
        // Without an event: it still goes to the card in this frame.
        if let Some(i) = all.get_mut_untracked(id) && i.asset_usage.contains(RenderAssetUsages::RENDER_WORLD) { to(i); }
    }
}

/// Imagem de arquivo: depois de enviada para a placa de video, a copia na memoria comum e descartada.
fn images(mut ev: MessageReader<AssetEvent<Image>>, mut all: ResMut<Assets<Image>>, server: Option<Res<AssetServer>>, needs: Res<Needs>, blind: Res<Blind>) {
    let Some(server) = server else { return };
    for e in ev.read() {
        let (AssetEvent::Added { id } | AssetEvent::Modified { id }) = *e else { continue };
        let Some(path) = server.get_path(id) else { continue };
        // Sem evento de mudanca: o envio para a placa acontece ainda neste quadro.
        let Some(i) = all.get_mut_untracked(id) else { continue };
        // Lida so pelo processador (relevo do terreno): fica como esta.
        if !i.asset_usage.contains(RenderAssetUsages::RENDER_WORLD) { continue; }
        let file = path.path().to_string_lossy().replace('\\', "/");
        if path.label().is_none() && needs.sharp.contains(&file) { i.sampler = ImageSampler::nearest(); }
        if path.label().is_none() && needs.repeat.contains(&file) { i.sampler = repeat(&i.sampler); }
        // When the file changes, Bevy writes over the texture that is on the card, but only its first level: far away the old
        // picture stayed. Without this use it makes a new texture, with every level.
        let d = &mut i.texture_descriptor;
        if d.mip_level_count > 1 || d.format.is_compressed() { d.usage.remove(TextureUsages::COPY_DST); }
        if blind.0 { i.data = None; } else { i.asset_usage = RenderAssetUsages::RENDER_WORLD; }
    }
}

/// Meshes of models. The video card needs all of a mesh. Common memory keeps only what the engine reads again: the points
/// and the triangles (colliders, decals, the editor's mouse), the size with the bones moving and the names of the blend
/// shapes. Normals, UVs, tangents and bone weights are 2 thirds of a model, or more. The points and triangles of a compact
/// model stay packed, as they came in the file: a quarter of the memory again. After a few seconds without anybody reading them,
/// only the file has them, and `bring` reads them from there.
#[derive(Resource, Default)]
pub(crate) struct Slim {
    /// On their way to the video card, and what takes the place of each one.
    leaving: Vec<(AssetId<Mesh>, Mesh)>,
    whole: HashMap<AssetId<Mesh>, Whole>,
    /// Packed ones that somebody reads again and again (a decal that follows an object), and when it was the last time.
    open: HashMap<AssetId<Mesh>, (Arc<Surface>, Instant)>,
    /// Models that new meshes are made out of: up to how many points their meshes stay whole, and since when (`keep_whole`).
    kept: HashMap<String, (usize, Instant)>,
    /// This program is the editor: its mouse reads the points of everything that shows.
    editor: bool,
}
/// What a mesh had when it was whole, and its points and triangles if its model is compact.
struct Whole { bytes: u64, triangles: u64, uv1: bool, points: Option<Points> }
impl Whole {
    fn of(m: &Mesh, points: Option<Points>) -> Self { Whole { bytes: profiler::mesh_bytes(m), triangles: profiler::triangles(m).unwrap_or(0), uv1: m.try_contains_attribute(Mesh::ATTRIBUTE_UV_1).unwrap_or(false), points } }
}
impl Slim {
    fn points(&self, id: AssetId<Mesh>) -> Option<&Points> { self.whole.get(&id)?.points.as_ref() }
    fn points_mut(&mut self, id: AssetId<Mesh>) -> Option<&mut Points> { self.whole.get_mut(&id)?.points.as_mut() }
    /// How many points a mesh has, wherever they are. 0 = only the video card has them.
    fn count(&self, id: AssetId<Mesh>, all: &Assets<Mesh>) -> usize { self.points(id).map_or_else(|| all.get(id).map_or(0, points_of), |p| p.spot.count()) }
    fn forget(&mut self, id: AssetId<Mesh>) { self.whole.remove(&id); self.open.remove(&id); }
    /// Triangles on the video card of a mesh that is slim in common memory.
    pub(crate) fn triangles(&self, id: AssetId<Mesh>) -> Option<u64> { self.whole.get(&id).map(|w| w.triangles) }
    /// It did not arrive at the video card yet.
    pub(crate) fn on_its_way(&self, id: AssetId<Mesh>) -> bool { self.leaving.iter().any(|l| l.0 == id) }
    /// Bytes of a mesh that is slim in common memory: on the video card, and packed here.
    pub(crate) fn bytes(&self, id: AssetId<Mesh>) -> u64 { self.whole.get(&id).map_or(0, |w| w.bytes + w.points.as_ref().and_then(|p| p.here.as_ref()).map_or(0, |p| p.bytes() as u64)) }
    /// Only the points and the triangles of this mesh are in common memory.
    pub(crate) fn has(&self, id: AssetId<Mesh>) -> bool { self.whole.contains_key(&id) }
    /// A model with a second UV (baked light).
    pub(crate) fn uv1(&self, id: AssetId<Mesh>, all: &Assets<Mesh>) -> bool {
        self.whole.get(&id).map_or_else(|| all.get(id).is_some_and(|m| m.try_contains_attribute(Mesh::ATTRIBUTE_UV_1).unwrap_or(false)), |w| w.uv1)
    }
}
/// The light baker reads the normals and the second UV: with this resource every mesh stays whole.
#[derive(Resource)]
pub struct WholeMeshes;

/// New meshes are made out of this model (the copies of `scatter`): its meshes with up to this many points stay whole. The ones
/// that are slim already come again from the file, so whoever loads files before the objects exist says it first.
pub(crate) fn keep_whole(world: &mut World, model: &str, points: usize) {
    if world.get_resource::<Blind>().is_some_and(|b| b.0) { return; }
    let Some(mut s) = world.get_resource_mut::<Slim>().filter(|s| s.kept.get(model).is_none_or(|k| k.0 < points)) else { return };
    s.kept.insert(model.into(), (points, Instant::now()));
    let (Some(s), Some(server), Some(all)) = (world.get_resource::<Slim>(), world.get_resource::<AssetServer>(), world.get_resource::<Assets<Mesh>>()) else { return };
    let here = |id: &AssetId<Mesh>| file_of(server, *id).as_deref() == Some(model) && s.count(*id, all) <= points;
    if s.whole.keys().any(here) { server.reload(model.to_string()); }
}
/// Is this slim mesh on its way back, whole? A file that does not come in 10 seconds is given up.
pub(crate) fn coming_whole(world: &World, id: AssetId<Mesh>) -> bool {
    let Some(s) = world.get_resource::<Slim>().filter(|s| s.has(id)) else { return false };
    let Some(model) = world.get_resource::<AssetServer>().and_then(|x| file_of(x, id)) else { return false };
    // A mesh with more points than that stays slim: nothing to wait for.
    let n = count(world, id);
    s.kept.get(&model).is_some_and(|k| n <= k.0 && k.1.elapsed().as_secs() < 10)
}
/// How many points a mesh has. 0 = they are no longer in common memory.
fn points_of(m: &Mesh) -> usize { m.try_attribute(Mesh::ATTRIBUTE_POSITION).map_or(0, VertexAttributeValues::len) }
pub(crate) fn count(world: &World, id: AssetId<Mesh>) -> usize {
    let Some(all) = world.get_resource::<Assets<Mesh>>() else { return 0 };
    world.get_resource::<Slim>().map_or_else(|| all.get(id).map_or(0, points_of), |s| s.count(id, all))
}

/// The points of a mesh, and three numbers for each triangle: what a collider or a decal is made out of.
pub(crate) struct Surface { pub(crate) points: Vec<[f32; 3]>, pub(crate) triangles: Vec<u32> }
impl Surface {
    fn of(m: &Mesh) -> Option<Self> {
        let Ok(VertexAttributeValues::Float32x3(p)) = m.try_attribute(Mesh::ATTRIBUTE_POSITION) else { return None };
        let list = match m.try_indices_option().ok()? { Some(i) => i.iter().map(|i| i as u32).collect(), None => (0..p.len() as u32).collect() };
        Some(Surface { points: p.clone(), triangles: if m.primitive_topology() == PrimitiveTopology::TriangleList { list } else { vec![] } })
    }
}
/// Who is about to read the points of these meshes says it here: the ones that only the file has come back to memory.
pub(crate) fn bring(world: &mut World, list: &[AssetId<Mesh>]) {
    let (Some(server), Some(mut s)) = (world.get_resource::<AssetServer>().cloned(), world.get_resource_mut::<Slim>()) else { return };
    let mut files: HashMap<_, Vec<_>> = HashMap::new();
    for id in list {
        let Some(p) = s.points_mut(*id) else { continue };
        p.used = Instant::now();
        if let (None, Some(place)) = (&p.here, &p.place) { files.entry(place.file.clone()).or_default().push((*id, place.clone(), p.spot)); }
    }
    for (file, mut list) in files {
        // The files inside the app of an Android are read whole: then all of the model comes.
        if cfg!(target_os = "android") {
            let of = |w: &Whole| { let p = w.points.as_ref().filter(|p| p.here.is_none())?; Some((p.place.clone().filter(|p| p.file == file)?, p.spot)) };
            list = s.whole.iter().filter_map(|(id, w)| of(w).map(|(place, spot)| (*id, place, spot))).collect();
        }
        list.sort_unstable_by_key(|l| l.0);
        list.dedup_by_key(|l| l.0);
        let new = bevy::tasks::block_on(again(&server, &file, list.iter().map(|(_, place, spot)| (place.clone(), *spot))));
        for ((id, ..), new) in list.into_iter().zip(new) { if let Some(p) = s.points_mut(id) { (p.here, p.used) = (new, Instant::now()); } }
    }
}
/// The points and the triangles of a mesh, after `bring`. None = only the video card has them.
pub(crate) fn surface(world: &World, id: AssetId<Mesh>) -> Option<Surface> {
    match world.get_resource::<Slim>().and_then(|s| s.points(id)) {
        Some(p) => p.here.as_ref()?.open().map(|(points, triangles)| Surface { points, triangles }),
        None => Surface::of(world.get_resource::<Assets<Mesh>>()?.get(id)?),
    }
}
/// The same, for who may ask again in the next frame: a packed one stays open until nobody asks for a while.
pub(crate) fn surface_again(world: &mut World, id: AssetId<Mesh>) -> Option<Arc<Surface>> {
    let now = Instant::now();
    if let Some(mut s) = world.get_resource_mut::<Slim>() && let Some(o) = s.open.get_mut(&id) { o.1 = now; return Some(o.0.clone()); }
    bring(world, &[id]);
    let new = Arc::new(surface(world, id)?);
    if let Some(mut s) = world.get_resource_mut::<Slim>() && s.points(id).is_some() { s.open.insert(id, (new.clone(), now)); }
    Some(new)
}
/// How long the points of a model stay in memory after somebody read them.
const REST: Duration = Duration::from_secs(5);
fn close(mut s: ResMut<Slim>) { s.open.retain(|_, o| o.1.elapsed() < REST); }
/// Another thread looks at the files: for each mesh, if its file still has the same points.
type Look = bevy::tasks::Task<Vec<(AssetId<Mesh>, Spot, bool)>>;
/// The points that nobody read for a while leave the memory, when their file still has the same ones: another thread reads them
/// there first. The files of a browser come through the network: there they stay.
fn leave(mut s: ResMut<Slim>, server: Option<Res<AssetServer>>, mut look: Local<Option<Look>>, mut last: Local<Option<Instant>>) {
    if let Some(t) = look.as_mut() {
        let Some(list) = bevy::tasks::block_on(bevy::tasks::futures_lite::future::poll_once(t)) else { return };
        *look = None;
        for (id, spot, same) in list {
            // Another mesh came with this name, or somebody read this one in the meantime.
            let Some(p) = s.points_mut(id).filter(|p| p.spot == spot && p.used.elapsed() >= REST) else { continue };
            if same { p.here = None; } else { p.place = None; }
        }
    }
    let Some(server) = server.filter(|_| !cfg!(target_arch = "wasm32") && last.is_none_or(|l| l.elapsed() >= Duration::from_secs(1))) else { return };
    *last = Some(Instant::now());
    let mut files: HashMap<_, Vec<_>> = HashMap::new();
    for (id, p) in s.whole.iter().filter_map(|(id, w)| Some((id, w.points.as_ref().filter(|p| p.used.elapsed() >= REST)?))) {
        if let (Some(place), Some(here)) = (&p.place, &p.here) { files.entry(place.file.clone()).or_default().push((*id, place.clone(), p.spot, here.clone())); }
    }
    if files.is_empty() { return; }
    let server = server.clone();
    *look = Some(bevy::tasks::IoTaskPool::get().spawn(async move {
        let mut all = vec![];
        for (file, list) in files {
            let read = again(&server, &file, list.iter().map(|l| (l.1.clone(), l.2))).await;
            all.extend(list.into_iter().zip(read).map(|((id, _, spot, here), read)| (id, spot, read.is_some_and(|r| r == here))));
        }
        all
    }));
}
fn file_of(server: &AssetServer, id: AssetId<Mesh>) -> Option<String> { Some(name_of(&server.get_path(id)?)) }
fn name_of(p: &bevy::asset::AssetPath<'_>) -> String { p.path().to_string_lossy().replace('\\', "/") }

/// A mesh that arrived: itself, what stays of it, what its file says about it, its light versions (the error, the mesh, what
/// stays of it), and what it hides others with.
struct New { id: AssetId<Mesh>, mesh: Mesh, slim: Mesh, about: model_files::About, light: Vec<(f32, Mesh, Mesh)>, wall: Option<hidden::Wall> }
impl New {
    /// Everything that the video card gets, in the bytes it needs.
    fn ready(&mut self, editor: bool) {
        // The light versions first: they come out of the points as the file has them.
        let light = auto_lod::parts(&self.mesh, &std::mem::take(&mut self.about.light)).unwrap_or_default();
        self.light = light.into_iter().filter_map(|(error, mut m)| {
            // Outside the editor nobody reads their points again, only their size.
            let s = if editor { points(&m)? } else { size_only(&m) };
            vertices::shrink(&mut m, self.about.size);
            Some((error, m, s))
        }).collect();
        self.wall = hidden::Wall::of(&self.mesh);
        vertices::shrink(&mut self.mesh, self.about.size);
    }
}
/// A mesh from a file arrived: in this same frame it goes to the video card, without leaving a copy behind.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // a system of Bevy
pub(crate) fn models(mut ev: MessageReader<AssetEvent<Mesh>>, mut all: ResMut<Assets<Mesh>>, mut slim: ResMut<Slim>, mut lods: ResMut<auto_lod::AutoLods>, server: Option<Res<AssetServer>>, held: Option<Res<model_files::Held>>,
    (edit, whole, blind, mut walls): (Option<Res<EditMode>>, Option<Res<WholeMeshes>>, Res<Blind>, ResMut<hidden::Walls>)) {
    if edit.is_some() && !slim.editor { slim.editor = true; }
    let Some(server) = server.filter(|_| whole.is_none()) else { ev.clear(); return };
    let mut new = vec![];
    for e in ev.read() {
        let id = match e {
            AssetEvent::Added { id } | AssetEvent::Modified { id } => *id,
            AssetEvent::Removed { id } => { slim.forget(*id); if lods.has(*id) { lods.leave(*id); } continue }
            _ => continue,
        };
        // Meshes made by the engine (shapes, terrain, cloth) say by themselves where they live.
        let Some(path) = server.get_path(id) else { continue };
        // Nothing changed for the game: no event.
        let Some(m) = all.bypass_change_detection().get_mut_untracked(id).filter(|m| m.asset_usage == RenderAssetUsages::default()) else { continue };
        // New meshes are made out of this one: it stays as the file has it.
        if slim.kept.get(&name_of(&path)).is_some_and(|k| points_of(m) <= k.0) { slim.forget(id); slim.leaving.retain(|l| l.0 != id); walls.leave(id); if lods.has(id) { lods.leave(id); } continue; }
        let mut about = held.as_ref().map(|h| h.mesh(&path)).unwrap_or_default();
        // The mouse of the editor goes through the points of everything on the screen: there they stay open.
        if slim.editor { about.points = None; }
        let Some(s) = (if about.points.is_some() { Some(size_only(m)) } else { points(m) }) else { continue };
        let empty = Mesh::new(m.primitive_topology(), RenderAssetUsages::RENDER_WORLD);
        new.push(New { id, mesh: std::mem::replace(m, empty), slim: s, about, light: vec![], wall: None });
    }
    // The points of `slim` stay as the file has them. Without a video card nobody sees the rest.
    let editor = slim.editor;
    if !blind.0 { vertices::each(&mut new, |n| n.mesh.count_vertices(), |n| n.ready(editor)); }
    for New { id, mesh: mut m, slim: mut s, about, light, wall } in new {
        slim.open.remove(&id);
        walls.arrive(id, wall);
        // Read again: the versions that came before are not of this mesh.
        if lods.has(id) { lods.leave(id); }
        if !light.is_empty() {
            let list = light.into_iter().map(|(error, mut m, mut s)| {
                let was = Whole::of(&m, None);
                (m.asset_usage, s.final_aabb) = (RenderAssetUsages::RENDER_WORLD, m.final_aabb);
                let h = all.add(m);
                slim.whole.insert(h.id(), was);
                slim.leaving.push((h.id(), s));
                (error, h)
            }).collect();
            if let Some((lo, hi)) = corners(&s, about.points.as_ref()) { lods.arrive(id, lo, hi, list); }
        }
        slim.whole.insert(id, Whole::of(&m, about.points));
        s.final_aabb = m.final_aabb;
        slim.leaving.retain(|l| l.0 != id);
        if blind.0 { let _ = m.take_gpu_data(); trade(&mut m, &mut s); } else { m.asset_usage = RenderAssetUsages::RENDER_WORLD; slim.leaving.push((id, s)); }
        if let Some(place) = all.bypass_change_detection().get_mut_untracked(id) { *place = m; }
    }
}
/// The two corners of the box of a mesh.
fn corners(slim: &Mesh, points: Option<&Points>) -> Option<(Vec3, Vec3)> {
    if let Some([lo, hi]) = points.and_then(|p| p.spot.bounds()) { return Some((lo.into(), hi.into())); }
    let Ok(VertexAttributeValues::Float32x3(p)) = slim.try_attribute(Mesh::ATTRIBUTE_POSITION) else { return None };
    Some(p.iter().map(|p| Vec3::from(*p)).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p))))
}
/// What stays of a mesh whose points nobody reads here: its size, which it gets on the way out.
fn size_only(m: &Mesh) -> Mesh {
    let mut s = Mesh::new(m.primitive_topology(), RenderAssetUsages::MAIN_WORLD);
    s.set_skinned_mesh_bounds(m.skinned_mesh_bounds().cloned());
    s
}
/// What stays in common memory, with the exact size.
fn points(m: &Mesh) -> Option<Mesh> {
    let Ok(VertexAttributeValues::Float32x3(p)) = m.try_attribute(Mesh::ATTRIBUTE_POSITION) else { return None };
    let mut s = Mesh::new(m.primitive_topology(), RenderAssetUsages::MAIN_WORLD).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p.clone());
    match m.try_indices_option().ok()? {
        Some(Indices::U32(i)) if p.len() <= 1 << 16 => s.insert_indices(Indices::U16(i.iter().map(|i| *i as u16).collect())),
        Some(i) => s.insert_indices(i.clone()),
        None => {}
    }
    if let Ok(Some(names)) = m.try_morph_target_names() { s.set_morph_target_names(names.to_vec()); }
    s.set_skinned_mesh_bounds(m.skinned_mesh_bounds().cloned());
    Some(s)
}
/// The slim mesh takes the place of the one whose data left. The size of the model was measured on the way out.
fn trade(m: &mut Mesh, s: &mut Mesh) { s.final_aabb = m.final_aabb.or(s.final_aabb); std::mem::swap(m, s); }
/// Short points are counted from the box of the mesh. Bevy measures that box again on the way to the video card, and it
/// cannot read short points: without the box every model would have the size of a dice. The slim mesh still knows it.
fn boxes(mut new: ResMut<ExtractedAssets<RenderMesh>>, slim: Extract<Res<Slim>>) { give_boxes(&mut new.extracted, &slim.leaving); }
fn give_boxes(new: &mut [(AssetId<Mesh>, Mesh)], leaving: &[(AssetId<Mesh>, Mesh)]) {
    if new.iter().all(|(_, m)| m.final_aabb.is_some()) { return; }
    let known: HashMap<_, _> = leaving.iter().map(|(id, s)| (*id, s.final_aabb)).collect();
    for (id, m) in new { if m.final_aabb.is_none() { m.final_aabb = known.get(&*id).copied().flatten(); } }
}
/// The video card took the meshes at the end of the last frame.
fn slim_down(mut all: ResMut<Assets<Mesh>>, mut slim: ResMut<Slim>) {
    let all = all.bypass_change_detection();
    slim.leaving.retain_mut(|(id, s)| match all.get_mut_untracked(*id) {
        Some(m) if m.try_attributes().is_err() => { trade(m, s); false }
        Some(_) => true,
        None => false,
    });
}

/// O mesmo jeito de ler (nitido ou suave), repetindo nas duas direcoes.
fn repeat(s: &ImageSampler) -> ImageSampler {
    let d = match s { ImageSampler::Descriptor(d) => d.clone(), ImageSampler::Default => ImageSamplerDescriptor::linear() };
    ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::Repeat, ..d })
}

/// So reserva as texturas de sombra quando a cena tem uma luz que usa. Unico lugar que muda esses tamanhos.
/// Qualidade (visual.rs): na baixa e na media o sol usa 1024; lampada 512 na media e na alta (na baixa ela nem tem sombra).
fn shadows(edit: Option<Res<EditMode>>, q: Option<Res<visual::QualityLevel>>, sun: Query<&DirectionalLight>, lamp: Query<&PointLight>, spot: Query<&SpotLight>, mut big: ResMut<DirectionalLightShadowMap>, mut cube: ResMut<PointLightShadowMap>) {
    let high = q.is_none_or(|q| q.0 == core::Quality::High);
    // Holofotes dividem a textura do sol.
    let want = if sun.iter().any(|l| l.shadow_maps_enabled) || spot.iter().any(|l| l.shadow_maps_enabled) { if edit.is_some() || !high { EDIT_SHADOW } else { SHADOW } } else { NONE };
    if big.size != want { big.size = want; }
    let want = if lamp.iter().any(|l| l.shadow_maps_enabled) { if high && std::env::var_os("FORJA_X_LAMP_1024").is_some() { 1024 } else { LAMP_SHADOW } } else { NONE };
    if cube.size != want { cube.size = want; }
}

/// No Mac, o sistema segura a memoria ja liberada "por garantia": com imagens grandes, mais de 100 MB parados.
/// Esta opcao devolve na hora, mas so vale se existir antes de o programa comecar; por isso ele se reabre uma vez.
/// Chamar na primeira linha do main.
pub fn lean() {
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::process::CommandExt;
        const KEY: &str = "MallocSpaceEfficient";
        if std::env::var_os(KEY).is_some() { return; }
        let Ok(exe) = std::env::current_exe() else { return };
        // So volta daqui se nao conseguir reabrir; nesse caso o programa segue como estava.
        let _ = std::process::Command::new(exe).args(std::env::args_os().skip(1)).env(KEY, "1").exec();
    }
}

/// So o guardado para reaproveitar ainda segura este item.
pub fn idle<T: Asset>(h: &Handle<T>) -> bool { matches!(h, Handle::Strong(a) if std::sync::Arc::strong_count(a) == 1) }

/// Arquivos que uma cena usa: modelos e imagens.
pub fn files<'a>(objects: impl IntoIterator<Item = &'a core::GameObject>) -> (HashSet<&'a str>, HashSet<&'a str>) {
    let (mut models, mut images) = (HashSet::new(), HashSet::new());
    for c in objects.into_iter().map(|o| &o.components) {
        models.extend(c.model.as_ref().map(|m| m.path.as_str()));
        images.extend([c.sprite.as_ref().map(|x| &x.image), c.tilemap.as_ref().map(|x| &x.image), c.mesh.as_ref().and_then(|x| x.texture.as_ref())].into_iter().flatten().map(String::as_str));
    }
    (models, images)
}

/// Depois de montar uma cena: solta o que so a anterior usava.
pub fn sweep(world: &mut World) {
    world.resource_mut::<spawn::Cache>().sweep();
    world.resource_scope(|world, mut cur: Mut<Current>| {
        let cur = &mut *cur;
        let Some(s) = &cur.scene else { return };
        let (models, images) = files(&s.objects);
        // Scripts e shaders do projeto ficam: moldes criados depois e o arquivo salvo de novo leem daqui.
        cur.files.retain(|(p, _)| p.ends_with(".rhai") || p.ends_with(".wgsl") || models.contains(p.as_str()) || images.contains(p.as_str()));
        anim::keep(world, &models);
        hull::keep(world, &models);
        if let Some(mut s) = world.get_resource_mut::<Needs>() { s.sharp.retain(|p| images.contains(p.as_str())); }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The code of the shaders leaves 5 s after the last version that a scene asked for, once.
    #[test]
    fn shader_code_leaves_when_the_scene_is_ready() {
        let (mut code, start) = (ShaderCode::default(), Instant::now());
        let mut at = |s: f32, now| code.rests(now, start + Duration::from_secs_f32(s));
        assert!(!at(0.0, (0, 0)) && !at(30.0, (0, 0)), "nothing was asked yet");
        assert!(!at(31.0, (40, 40)) && !at(34.0, (40, 10)) && !at(38.5, (40, 10)));
        assert!(at(39.0, (40, 10)), "the last change was 5 s ago");
        assert!(!at(40.0, (40, 10)) && !at(90.0, (40, 10)), "only once");
        assert!(!at(91.0, (70, 30)) && !at(92.0, (70, 10)) && !at(96.5, (70, 10)), "another scene");
        assert!(at(97.0, (70, 10)));
    }

    /// What stays of a model in common memory: points and triangles, without the rest, and the size it had.
    #[test]
    fn a_slim_mesh_keeps_points_triangles_and_size() {
        let mut m: Mesh = Sphere::new(2.0).mesh().uv(16, 8);
        let Some(Indices::U32(ix)) = m.indices().cloned() else { panic!("the shapes of Bevy use 32 bits") };
        m.set_morph_target_names(vec!["smile".into()]);
        let before = profiler::mesh_bytes(&m);
        let mut s = points(&m).unwrap();
        let _ = m.take_gpu_data();
        trade(&mut m, &mut s);
        assert!(m.try_contains_attribute(Mesh::ATTRIBUTE_POSITION).unwrap() && !m.try_contains_attribute(Mesh::ATTRIBUTE_NORMAL).unwrap() && !m.try_contains_attribute(Mesh::ATTRIBUTE_UV_0).unwrap());
        let Some(Indices::U16(short)) = m.indices() else { panic!("few points: 16 bits") };
        assert!(short.iter().map(|i| *i as u32).eq(ix));
        assert_eq!(m.morph_target_names(), Some(&["smile".to_string()][..]));
        assert!(m.final_aabb.is_some_and(|b| (b.max.x - 2.0).abs() < 1e-4 && (b.min.y + 2.0).abs() < 1e-4));
        assert!(profiler::mesh_bytes(&m) * 2 < before, "{} of {before}", profiler::mesh_bytes(&m));
    }

    /// What colliders and decals read: packed or not, it is the same, and a packed one stays open while it is in use.
    #[test]
    fn a_packed_surface_opens_once() {
        let ball: Mesh = Sphere::new(2.0).mesh().uv(16, 8);
        let there = Surface::of(&ball).unwrap();
        let block = core::compact::Geometry { points: there.points.clone(), triangles: there.triangles.clone(), ..default() }.write(1.0, true).unwrap();
        let (g, packed, spot) = core::compact::Geometry::open(&block).unwrap();
        let mut w = World::new();
        w.init_resource::<Slim>();
        let mut all = Assets::<Mesh>::default();
        let (here, far, line) = (all.add(ball.clone()).id(), all.add(size_only(&ball)).id(), all.add(Mesh::new(PrimitiveTopology::LineList, RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[1.0f32; 3]; 4])).id());
        w.insert_resource(all);
        w.resource_mut::<Slim>().whole.insert(far, Whole::of(&ball, Some(Points { spot, place: None, here: Some(packed), used: Instant::now() })));
        let s = surface(&w, far).unwrap();
        assert!(s.points == g.points && s.triangles == g.triangles && s.triangles.len() == there.triangles.len(), "{} points", s.points.len());
        assert_eq!((count(&w, far), count(&w, here)), (g.points.len(), there.points.len()));
        let (a, b) = (surface_again(&mut w, far).unwrap(), surface_again(&mut w, far).unwrap());
        assert!(Arc::ptr_eq(&a, &b) && a.points == g.points, "it does not open again for each frame");
        assert!(surface_again(&mut w, here).unwrap().triangles == there.triangles && w.resource::<Slim>().open.len() == 1, "a shape of the engine is open already");
        assert!(surface(&w, line).is_some_and(|s| s.points.len() == 4 && s.triangles.is_empty()), "lines have no triangles");
        // In use it stays, and a while later it closes.
        let _ = w.run_system_cached(close);
        assert_eq!(w.resource::<Slim>().open.len(), 1);
        w.resource_mut::<Slim>().open.get_mut(&far).unwrap().1 = Instant::now() - Duration::from_secs(6);
        let _ = w.run_system_cached(close);
        assert!(w.resource::<Slim>().open.is_empty() && surface(&w, far).is_some());
        // The file changed on disk: the old points are not there any more.
        let _ = surface_again(&mut w, far);
        w.resource_mut::<Slim>().forget(far);
        assert!(surface(&w, far).is_none() && w.resource::<Slim>().open.is_empty());
    }

    /// The points of a model leave the memory when nobody reads them, and come back from the file: the one next to a .gltf, or the
    /// data inside a .glb. When the file is not the same any more, they stay.
    #[test]
    fn points_rest_in_their_file() {
        use bevy::{asset::AssetPlugin, gltf::GltfPlugin, image::{CompressedImageFormats, ImageLoader, ImagePlugin}, mesh::MeshPlugin, world_serialization::WorldSerializationPlugin};
        let dir = std::env::temp_dir().join(format!("forja-points-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let block = |size: f32| {
            let s = Surface::of(&Sphere::new(size).mesh().uv(16, 8)).unwrap();
            core::compact::Geometry { normals: s.points.iter().map(|p| Vec3::from(*p).normalize().to_array()).collect(), points: s.points, triangles: s.triangles, ..default() }.write(1.0, true).unwrap()
        };
        // Something else comes before the block, as in a real file.
        let data = |size: f32| [&[7u8; 12][..], &block(size)].concat();
        let doc = |uri: &str, d: &[u8]| {
            let mut buffer = serde_json::json!({"byteLength": d.len()});
            if !uri.is_empty() { buffer["uri"] = uri.into(); }
            let [lo, hi] = core::compact::Geometry::bounds(&d[12..]).unwrap();
            serde_json::json!({"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0}], "extensionsUsed": [core::compact::EXTENSION], "buffers": [buffer],
                "bufferViews": [{"buffer": 0, "byteOffset": 12, "byteLength": d.len() - 12}], "accessors": [{"bufferView": 0, "componentType": 5126, "count": 2, "type": "VEC3", "min": lo, "max": hi}],
                "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "extensions": {core::compact::EXTENSION: {"bufferView": 0}}}]}]}).to_string()
        };
        let glb = |size: f32| {
            let mut d = data(size);
            let mut text = doc("", &d).into_bytes();
            text.resize(text.len().next_multiple_of(4), b' ');
            d.resize(d.len().next_multiple_of(4), 0);
            let n = |n: usize| (n as u32).to_le_bytes();
            [&b"glTF"[..], &n(2), &n(28 + text.len() + d.len()), &n(text.len()), b"JSON", &text, &n(d.len()), b"BIN\0", &d].concat()
        };
        std::fs::write(dir.join("a.gltf"), doc("a.bin", &data(2.0))).unwrap();
        std::fs::write(dir.join("a.bin"), data(2.0)).unwrap();
        for f in ["b.glb", "c.glb"] { std::fs::write(dir.join(f), glb(3.0)).unwrap(); }
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin { file_path: dir.to_string_lossy().into(), ..default() }, ImagePlugin::default(), WorldSerializationPlugin, MeshPlugin, GltfPlugin::default()))
            .register_asset_loader(ImageLoader::new(CompressedImageFormats::NONE)).add_plugins(model_files::plugin)
            .init_resource::<Slim>().init_resource::<auto_lod::AutoLods>().init_resource::<hidden::Walls>().insert_resource(Blind(true)).add_systems(PostUpdate, models.after(AssetEventSystems)).add_systems(Last, leave);
        app.finish();
        app.cleanup();
        let all: Vec<Handle<Mesh>> = ["a.gltf", "b.glb", "c.glb"].iter().map(|f| app.world().resource::<AssetServer>().load(format!("{f}#Mesh0/Primitive0"))).collect();
        let here = |app: &App| all.iter().map(|h| app.world().resource::<Slim>().points(h.id()).map(|p| (p.here.is_some(), p.place.is_some()))).collect::<Vec<_>>();
        let until = |app: &mut App, want: [(bool, bool); 3]| {
            for _ in 0..5000 { app.update(); if here(app) == want.map(Some) { return; } std::thread::sleep(Duration::from_millis(1)); }
            panic!("{:?}", here(app));
        };
        until(&mut app, [(true, true); 3]);
        let before: Vec<_> = all.iter().map(|h| (count(app.world(), h.id()), surface(app.world(), h.id()).unwrap())).collect();
        assert!(before.iter().all(|(n, s)| s.points.len() == *n && s.triangles.len() > 500));
        // Just read: they stay. A while later they leave, but not the ones of a file that has another mesh now.
        std::fs::write(dir.join("c.glb"), glb(4.0)).unwrap();
        for _ in 0..3 { app.update(); }
        assert_eq!(here(&app), [Some((true, true)); 3]);
        let old = |app: &mut App| for h in &all { app.world_mut().resource_mut::<Slim>().points_mut(h.id()).unwrap().used = Instant::now() - REST; };
        old(&mut app);
        until(&mut app, [(false, true), (false, true), (true, false)]);
        for (h, (n, _)) in all.iter().zip(&before) { assert_eq!(count(app.world(), h.id()), *n); }
        assert!(surface(app.world(), all[0].id()).is_none() && surface(app.world(), all[2].id()).is_some());
        // Somebody reads them again.
        bring(app.world_mut(), &all.iter().map(|h| h.id()).collect::<Vec<_>>());
        assert_eq!(here(&app), [Some((true, true)), Some((true, true)), Some((true, false))]);
        for (h, (_, was)) in all.iter().zip(&before) { let s = surface(app.world(), h.id()).unwrap(); assert!(s.points == was.points && s.triangles == was.triangles); }
        // The file is gone when somebody asks: no points, and the game goes on.
        old(&mut app);
        until(&mut app, [(false, true), (false, true), (true, false)]);
        std::fs::remove_file(dir.join("b.glb")).unwrap();
        assert!(surface_again(app.world_mut(), all[1].id()).is_none() && surface_again(app.world_mut(), all[0].id()).is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A model from its file to the video card, and what stays behind.
    #[test]
    fn a_model_leaves_with_short_vertices_and_keeps_its_size() {
        use bevy::asset::{AssetLoader, AssetPlugin, LoadContext, io::Reader};
        #[derive(Default, TypePath)]
        struct Balls;
        impl AssetLoader for Balls {
            type Asset = Mesh;
            type Settings = ();
            type Error = std::io::Error;
            async fn load(&self, _: &mut dyn Reader, _: &(), _: &mut LoadContext<'_>) -> Result<Mesh, Self::Error> { Ok(Sphere::new(2.0).mesh().uv(32, 18)) }
            fn extensions(&self) -> &[&str] { &["ball"] }
        }
        let dir = std::env::temp_dir().join(format!("forja-short-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.ball"), "").unwrap();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin { file_path: dir.to_string_lossy().into(), ..default() })).init_asset::<Mesh>().init_asset_loader::<Balls>()
            .init_resource::<Slim>().init_resource::<auto_lod::AutoLods>().init_resource::<hidden::Walls>().insert_resource(Blind(false)).add_systems(First, slim_down).add_systems(PostUpdate, models.after(AssetEventSystems));
        let h: Handle<Mesh> = app.world().resource::<AssetServer>().load("a.ball");
        let id = h.id();
        let kind = |app: &App| app.world().resource::<Assets<Mesh>>().get(id).map(|m| m.asset_usage);
        for _ in 0..2000 { app.update(); if kind(&app) == Some(RenderAssetUsages::RENDER_WORLD) { break; } std::thread::sleep(std::time::Duration::from_millis(2)); }
        assert_eq!(kind(&app), Some(RenderAssetUsages::RENDER_WORLD), "it never left");
        // What Bevy does next, in the same frame.
        let left = app.world_mut().resource_mut::<Assets<Mesh>>().get_mut_untracked(id).unwrap().take_gpu_data().unwrap();
        let mut new = vec![(id, left)];
        give_boxes(&mut new, &app.world().resource::<Slim>().leaving);
        let (_, left) = &new[0];
        assert!(matches!(left.attribute(Mesh::ATTRIBUTE_POSITION), Some(VertexAttributeValues::Snorm16x4(_))));
        let right = |m: &Mesh| m.final_aabb.is_some_and(|b| (b.max.y - 2.0).abs() < 1e-4 && (b.min.y + 2.0).abs() < 1e-4);
        assert!(right(left), "a model without its box has the size of a dice: {:?}", left.final_aabb);
        app.update();
        let m = app.world().resource::<Assets<Mesh>>().get(id).unwrap();
        assert!(matches!(m.try_attribute(Mesh::ATTRIBUTE_POSITION), Ok(VertexAttributeValues::Float32x3(_))) && right(m), "the points of the file stay for colliders and for the editor");
        let whole = Sphere::new(2.0).mesh().uv(32, 18);
        let (points, corners) = (whole.count_vertices() as u64, whole.indices().unwrap().len() as u64);
        assert_eq!(profiler::mesh_bytes(&whole), points * 32 + corners * 4);
        assert_eq!(app.world().resource::<Slim>().bytes(id), points * 16 + corners * 2, "half of everything");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn video_memory_is_reserved_in_small_blocks() {
        let bevy::render::settings::RenderCreation::Automatic(s) = graphics().render_creation else { panic!("the settings are gone") };
        assert!(matches!(s.memory_hints, MemoryHints::MemoryUsage));
        // Every app of the engine starts its graphics here.
        let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        for f in ["forja_player/src/lib.rs", "forja_editor/src/main.rs", "forja_runtime/src/auto.rs"] {
            let t = std::fs::read_to_string(here.join(f)).unwrap();
            // `forja run` takes what is inside of it, to play as on a simpler card.
            assert!(t.contains("DefaultPlugins") && ["thrift::graphics()", "thrift::settings()"].iter().any(|g| t.contains(g)), "{f} starts Bevy without thrift::graphics()");
        }
    }

    /// What people open does not warn about a loader that takes the place of Bevy's.
    #[test]
    fn the_apps_have_the_same_log() {
        assert!(log().filter.split(',').all(|f| f.is_empty() || f.split('=').count() == 2), "{}", log().filter);
        let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        for f in ["forja_player/src/lib.rs", "forja_editor/src/main.rs"] {
            assert!(std::fs::read_to_string(here.join(f)).unwrap().contains("thrift::log()"), "{f} starts Bevy without thrift::log()");
        }
    }

    /// More threads make each frame longer and spend more of the battery, so no app of the engine takes every core.
    #[test]
    fn the_systems_run_on_few_threads() {
        assert!(std::env::var_os("FORJA_X_WORKERS").is_some() || threads().task_pool_options.compute.max_threads == WORKERS);
        let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        for f in ["forja_player/src/lib.rs", "forja_editor/src/main.rs", "forja_runtime/src/auto.rs"] {
            assert!(std::fs::read_to_string(here.join(f)).unwrap().contains("thrift::threads()"), "{f} starts Bevy without thrift::threads()");
        }
    }

    /// Whatever goes into a group of the frame runs in the thread of the game.
    #[test]
    fn the_systems_run_in_order() {
        #[derive(Resource, Default)]
        struct Seen(std::sync::Mutex<HashSet<std::thread::ThreadId>>);
        fn here(s: Res<Seen>) {
            std::thread::sleep(Duration::from_millis(1));
            s.0.lock().unwrap().insert(std::thread::current().id());
        }
        assert!(include_str!("lib.rs").contains("thrift::in_order(app);"));
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).init_resource::<Seen>();
        in_order(&mut app);
        for g in groups() {
            app.add_systems(g, (here, here, here, here));
            app.world_mut().run_schedule(g);
            let seen = std::mem::take(&mut *app.world().resource::<Seen>().0.lock().unwrap());
            assert!(seen.iter().eq([&std::thread::current().id()]) || std::env::var_os("FORJA_X_PARALLEL").is_some(), "{g:?} ran in {} threads", seen.len());
        }
    }

    /// The groups that draw keep what Bevy set on them: what is taken from the game is applied by who draws, and not at the end of
    /// the taking, while the game waits.
    #[test]
    fn what_is_taken_from_the_game_is_applied_later() {
        #[derive(Resource)]
        struct Taken;
        let mut render = SubApp::new();
        let mut take = Schedule::new(ExtractSchedule);
        take.set_apply_final_deferred(false);
        render.add_schedule(take).add_systems(ExtractSchedule, |mut c: Commands| c.insert_resource(Taken));
        drawing(&mut render);
        let world = render.world_mut();
        world.run_schedule(ExtractSchedule);
        assert!(!world.contains_resource::<Taken>());
        world.schedule_scope(ExtractSchedule, |w, s| s.apply_deferred(w));
        assert!(world.contains_resource::<Taken>());
    }

    #[test]
    fn the_video_card_does_not_check_its_own_numbers() {
        let bevy::render::settings::RenderCreation::Automatic(s) = graphics().render_creation else { panic!("the settings are gone") };
        assert_eq!(s.instance_flags.contains(InstanceFlags::VALIDATION_INDIRECT_CALL), cfg!(windows), "only DirectX 12 needs it");
    }

    /// An image that changes on disk shows in any slot of a material (here the bumps), and the others are left alone.
    #[test]
    fn a_changed_image_touches_the_materials_that_use_it() {
        use bevy::{asset::AssetPlugin, image::{CompressedImageFormats, ImageLoader, ImagePlugin}, render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
        let dir = std::env::temp_dir().join(format!("forja-changed-image-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let save = |f: &str, c: u8| Image::new(Extent3d { width: 2, height: 2, depth_or_array_layers: 1 }, TextureDimension::D2, vec![c; 16], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::all())
            .try_into_dynamic().unwrap().save(dir.join(f)).unwrap();
        save("bumps.png", 10);
        save("paint.png", 20);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin { file_path: dir.to_string_lossy().into(), ..default() }, ImagePlugin::default()))
            .register_asset_loader(ImageLoader::new(CompressedImageFormats::NONE)) // the render plugin does it in a game
            .init_asset::<StandardMaterial>().add_systems(PostUpdate, changed::<StandardMaterial>.after(AssetEventSystems));
        app.finish();
        app.cleanup();
        let server = app.world().resource::<AssetServer>().clone();
        let (bumps, paint): (Handle<Image>, Handle<Image>) = (server.load("bumps.png"), server.load("paint.png"));
        let mut mats = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
        let rough = mats.add(StandardMaterial { normal_map_texture: Some(bumps.clone()), ..default() });
        let plain = mats.add(StandardMaterial { base_color_texture: Some(paint.clone()), ..default() });
        let value = |app: &App, h: &Handle<Image>| app.world().resource::<Assets<Image>>().get(h).and_then(|i| i.data.as_ref()?.first().copied());
        let run = |app: &mut App, done: &dyn Fn(&App) -> bool| {
            for _ in 0..2000 { app.update(); if done(app) { return; } std::thread::sleep(std::time::Duration::from_millis(2)); }
            panic!("it never came");
        };
        run(&mut app, &|a| value(a, &bumps) == Some(10) && value(a, &paint) == Some(20));
        app.update();
        let mut seen = app.world().resource::<Messages<AssetEvent<StandardMaterial>>>().get_cursor_current();
        save("bumps.png", 30);
        server.reload("bumps.png");
        run(&mut app, &|a| value(a, &bumps) == Some(30));
        app.update();
        let touched: Vec<_> = seen.read(app.world().resource::<Messages<AssetEvent<StandardMaterial>>>()).filter_map(|e| match e { AssetEvent::Modified { id } => Some(*id), _ => None }).collect();
        assert_eq!(touched, [rough.id()], "and not {:?}", plain.id());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn varredura_solta_so_o_que_ninguem_usa() {
        let mut w = World::new();
        w.init_resource::<spawn::Cache>();
        w.init_resource::<Assets<Mesh>>();
        w.init_resource::<Assets<StandardMaterial>>();
        let used = spawn::mesh(&mut w, core::Shape::Box, [1.0; 3], 1, 0.0);
        let lost = spawn::mesh(&mut w, core::Shape::Sphere, [1.0; 3], 1, 0.0).id();
        w.resource_mut::<spawn::Cache>().sweep();
        assert_eq!(spawn::mesh(&mut w, core::Shape::Box, [1.0; 3], 1, 0.0), used, "quem esta em uso continua dividido");
        assert_ne!(spawn::mesh(&mut w, core::Shape::Sphere, [1.0; 3], 1, 0.0).id(), lost, "a esfera sem dono saiu");
    }
}
