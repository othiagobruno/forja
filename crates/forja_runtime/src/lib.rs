//! Motor da Forja: carrega um projeto, monta a cena e executa fisica, scripts, entrada e interface.
mod anim;
pub mod layers;
pub mod animator;
pub mod device;
pub mod services;
pub mod packs;
pub mod auto;
/// Silencio do jogo so no editor (botao de alto-falante da barra). OwnedBy liga cada no de tela ao objeto
/// dele: o editor mede as caixas para montar a tela arrastando.
pub use fx::OwnedBy;
pub use sound::{Mute, SoundRoot};
mod fx;
mod hull;
pub mod ik;
pub mod springs;
mod bone_attachment;
mod input;
mod joint;
pub mod look;
pub mod live;
pub mod nav;
pub mod avoid;
mod app_prefs;
pub mod net;
pub mod sync;
pub mod data;
pub mod particles;
pub mod perf;
pub mod profiler;
pub mod idle;
mod contacts;
pub mod cloth;
pub mod ragdoll;
mod ray;
pub mod retarget;
pub mod rig;
pub mod lens_shift;
mod see_through;
pub mod view;
pub mod script;
mod screen;
mod still;
pub mod cull;
mod hidden;
pub mod region;
mod spawn;
mod def;
pub mod sound;
mod missing_image;
mod model_files;
mod vertices;
pub mod auto_exposure;
pub mod contact_shadows;
pub mod shapes;
pub mod auto_lod;
pub mod modules;
pub mod style;
pub mod thrift;
mod blind;
mod image_bits;
mod tilemap;
pub mod terrain;
mod lod;
pub mod card;
pub mod hardware;
pub mod card_errors;
pub mod draws;
mod lamp_grid;
pub mod shader_fix;
mod offscreen;
mod letters;
pub mod lightmap;
#[cfg(feature = "bake")]
pub mod bake;
#[cfg(feature = "bake")]
mod bake_grid;
mod trail;
mod tween;
mod timeline;
mod fade;
pub mod compiling;
mod opening;
mod envmap;
pub mod probe;
pub mod fog;
pub mod light_shafts;
pub mod render_scale;
pub mod auto_scale;
pub mod frame_rate;
pub mod glide;
pub mod steady;
pub mod rhythm;
mod first_look;
pub mod ambient_occlusion;
pub mod one_pass;
mod motion;
pub mod motion_blur;
pub mod temporal;
pub mod decal;
pub mod ready;
mod scatter;
pub mod render_layers;
pub mod mips;
mod material;
mod wgsl;
mod vehicle;
mod driver;
mod life;
mod paths;
mod pool;
mod parts;
pub mod visual;
pub mod ui_batch;
pub mod ui_blend;

use avian3d::prelude::*;
use bevy::{asset::{AssetLoader, LoadContext, UntypedHandle, io::Reader}, prelude::*};
use forja_core as core;
pub use def::Def;
use std::collections::HashMap;

/// Tamanho da tela em pixels logicos.
#[derive(Resource, Default, Clone, Copy)]
pub struct Screen(pub Vec2);
/// Imagem onde a camera desenha quando o jogo nao ocupa a janela (testes e editor).
#[derive(Resource, Clone)]
pub struct OffscreenTarget { pub image: Handle<Image>, pub scale: f32 }
/// Le projeto, cenas e scripts direto desta pasta, sem cache. O editor usa para ver mudancas na hora.
#[derive(Resource, Clone)]
pub struct DiskRoot(pub std::path::PathBuf);
/// Cena montada e parada: sem fisica, scripts nem som.
#[derive(Resource)]
pub struct EditMode;
/// Presente quando o jogo roda sem placa de som nem arquivo de progresso (testes).
#[derive(Resource)]
pub struct Sandbox;
/// Cena pedida por fora; sem isto vale a inicial do projeto.
#[derive(Resource, Default)]
pub struct SceneOverride(pub Option<String>);

#[derive(Asset, TypePath)]
pub struct ProjectAsset(pub core::Project);
#[derive(Asset, TypePath)]
pub struct SceneAsset(pub std::sync::Arc<core::Scene>);
#[derive(Asset, TypePath)]
pub struct ScriptAsset(pub String);

macro_rules! loader {
    ($l:ident, $a:ident, $ext:literal, $parse:expr) => {
        #[derive(Default, TypePath)]
        struct $l;
        impl AssetLoader for $l {
            type Asset = $a;
            type Settings = ();
            type Error = std::io::Error;
            async fn load(&self, r: &mut dyn Reader, _: &(), _: &mut LoadContext<'_>) -> Result<$a, std::io::Error> {
                let mut b = vec![];
                r.read_to_end(&mut b).await?;
                let f: fn(&[u8]) -> Result<$a, String> = $parse;
                f(&b).map_err(std::io::Error::other)
            }
            fn extensions(&self) -> &[&str] { &[$ext] }
        }
    };
}
loader!(ProjectLoader, ProjectAsset, "json", |b| serde_json::from_slice(b).map(ProjectAsset).map_err(|e| e.to_string()));
/// Scene from the game files (phone). Prefab instances are expanded with the prefab files read first; a scene
/// without prefabs is read as before.
#[derive(Default, TypePath)]
struct SceneLoader;
impl AssetLoader for SceneLoader {
    type Asset = SceneAsset;
    type Settings = ();
    type Error = std::io::Error;
    async fn load(&self, r: &mut dyn Reader, _: &(), ctx: &mut LoadContext<'_>) -> Result<SceneAsset, std::io::Error> {
        let mut b = vec![];
        r.read_to_end(&mut b).await?;
        let text = std::str::from_utf8(&b).map_err(std::io::Error::other)?;
        if !text.contains("\"prefab\"") { return serde_json::from_str(text).map(|s: core::Scene| SceneAsset(s.into())).map_err(std::io::Error::other); }
        let v: serde_json::Value = serde_json::from_str(text).map_err(std::io::Error::other)?;
        let mut files: HashMap<String, serde_json::Value> = HashMap::new();
        let mut todo = core::prefab::names(&v);
        while let Some(n) = todo.pop() {
            if files.contains_key(&n) { continue; }
            let Ok(b) = ctx.read_asset_bytes(format!("{}/{n}{}", core::prefab::DIR, core::prefab::EXT)).await else { continue };
            let Ok(pv) = serde_json::from_slice::<serde_json::Value>(&b) else { continue };
            todo.extend(core::prefab::names(&pv));
            files.insert(n, pv);
        }
        let mut p = core::prefab::Prefabs::from_fn(|n| files.get(n).cloned().ok_or_else(|| format!("prefab '{n}' not found")));
        core::prefab::expand(v, &mut p).map(|s| SceneAsset(s.into())).map_err(std::io::Error::other)
    }
    fn extensions(&self) -> &[&str] { &["scene.json"] }
}
loader!(ScriptLoader, ScriptAsset, "rhai", |b| String::from_utf8(b.to_vec()).map(ScriptAsset).map_err(|e| e.to_string()));
/// Efeito de particulas do projeto (particles/<nome>.particles.json).
#[derive(Asset, TypePath)]
pub struct PresetAsset(pub core::ParticlePreset);
loader!(PresetLoader, PresetAsset, "particles.json", |b| std::str::from_utf8(b).map_err(|e| e.to_string()).and_then(core::ParticlePreset::parse).map(PresetAsset));

#[derive(Resource, Default)]
pub enum Flow {
    #[default]
    Boot,
    Project(Handle<ProjectAsset>),
    /// Efeitos de particulas do projeto (pasta particles/), lidos antes da cena: ela usa os nomes deles
    Presets(String, Handle<bevy::asset::LoadedFolder>),
    Scene(String, Handle<SceneAsset>),
    /// `moves`: animations that a model takes from another file (the model, the file), still being adapted to its bones.
    Files { scene: Handle<SceneAsset>, files: Vec<(String, UntypedHandle)>, moves: Vec<(String, String)> },
    /// Quadros de aquecimento com o tempo parado, para texturas e shaders chegarem a placa de video
    Warmup(u32),
    Running,
    Failed,
}
pub fn running(f: Res<Flow>) -> bool { matches!(*f, Flow::Running) }

/// Objeto da cena em execucao. `def` e lido como um GameObject (def.rs).
#[derive(Component, Clone)]
#[component(on_remove = script::gone)]
pub struct Obj { pub def: Def }
#[derive(Resource, Default)]
pub struct Index(pub HashMap<String, Entity, bevy::platform::hash::FixedHasher>);
/// Cena atual: serve de fonte dos moldes usados por spawn().
#[derive(Resource, Default)]
pub struct Current { pub name: String, pub scene: Option<std::sync::Arc<core::Scene>>, files: Vec<(String, UntypedHandle)> }

/// Passo so da troca de cena (o `flow`), entre o passo fixo e o Update. Aqui nenhum sistema tem comando na fila: o
/// fim de cada passo do Bevy aplica os comandos de todos. No Update, um sistema que rodou antes do `flow` no mesmo
/// quadro deixava o comando para depois e ele caia num objeto que a troca ja tinha apagado ("Entity despawned": a
/// ordem dos sistemas muda com os nucleos, por isso so o celular caia, e em 3 de 5 aberturas).
#[derive(bevy::ecs::schedule::ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct SceneSwitch;

pub struct ForjaPlugin;
impl Plugin for ForjaPlugin {
    fn build(&self, app: &mut App) {
        perf::switches(app);
        thrift::in_order(app);
        app.world_mut().resource_mut::<bevy::app::MainScheduleOrder>().insert_before(Update, SceneSwitch);
        wgsl::plugin(app);
        app.add_plugins(PhysicsPlugins::default().with_collision_hooks::<script::Quiet>())
            .init_asset::<ProjectAsset>().init_asset::<SceneAsset>().init_asset::<ScriptAsset>().init_asset::<PresetAsset>().init_asset_loader::<PresetLoader>()
            .init_asset_loader::<ProjectLoader>().init_asset_loader::<SceneLoader>().init_asset_loader::<ScriptLoader>()
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .init_resource::<Flow>().init_resource::<Index>().init_resource::<Current>()
            .init_resource::<Screen>().init_resource::<SceneOverride>()
            .init_resource::<spawn::Cache>()
            .init_schedule(SceneSwitch)
            .add_systems(Startup, |mut t: ResMut<Time<Virtual>>| t.pause())
            .add_systems(First, (wait_while_away.before(bevy::time::TimeSystems), clear_messages_while_paused.before(bevy::ecs::message::MessageUpdateSystems)))
            .add_systems(PreUpdate, screen_size)
            .add_systems(SceneSwitch, (flow, (|w: &mut World| { live::land(w); }).run_if(resource_exists::<live::Waiting>)).chain())
            .add_plugins((script::plugin, input::plugin, (fx::plugin, screen::plugin, still::plugin, letters::plugin, cull::plugin, region::plugin, lightmap::plugin), (vehicle::plugin, driver::plugin, life::plugin, parts::plugin, paths::plugin, pool::plugin), joint::plugin, ray::plugin, hull::plugin, tween::plugin, timeline::plugin, trail::plugin, (anim::plugin, ik::plugin, springs::plugin, bone_attachment::plugin), thrift::plugin, (nav::plugin, sync::plugin), (rig::plugin, view::plugin), visual::plugin))
            .add_plugins((particles::plugin, material::plugin, sound::plugin, terrain::plugin, lod::plugin, shader_fix::plugin, style::plugin, probe::plugin, fog::plugin, render_scale::plugin, decal::plugin, render_layers::plugin, mips::plugin, offscreen::plugin, (ambient_occlusion::plugin, one_pass::plugin)))
            .add_plugins((draws::plugin, scatter::plugin, (auto_scale::plugin, frame_rate::plugin, glide::plugin, rhythm::plugin), profiler::plugin, idle::plugin, contacts::plugin, cloth::plugin, ragdoll::plugin, missing_image::plugin, model_files::plugin, auto_lod::plugin, (ui_blend::plugin, ui_batch::plugin), (lamp_grid::plugin, hidden::plugin, first_look::plugin, compiling::Compiling), image_bits::plugin, (motion::plugin, motion_blur::plugin, temporal::plugin, auto_exposure::plugin, light_shafts::plugin)));
    }
}

/// O Bevy so limpa as mensagens depois de um passo do FixedMain. Com o tempo do jogo pausado (editor
/// parado, jogo pausado, anuncio na frente) o FixedMain nao roda e nenhuma mensagem sai da fila: um
/// `RequestRedraw` antigo fica la, o winit o le de novo a cada quadro e a janela redesenha sem parar
/// (164% de CPU com o editor parado), alem de a fila crescer para sempre. Pausado, limpa todo quadro.
fn clear_messages_while_paused(time: Res<Time<Virtual>>, mut reg: ResMut<bevy::ecs::message::MessageRegistry>) {
    use bevy::ecs::message::ShouldUpdateMessages;
    if time.is_paused() && reg.should_update == ShouldUpdateMessages::Waiting { reg.should_update = ShouldUpdateMessages::Ready; }
}

/// Another screen covers the game on the phone (an ad, a purchase, a window of the system): time and physics wait together with
/// the sound (sound.rs) and go on from the same point.
fn wait_while_away(mut time: ResMut<Time<Virtual>>, flow: Res<Flow>, mut held: Local<bool>) {
    wait(&mut time, matches!(*flow, Flow::Running), device::away(), &mut held);
}
/// It only takes back the pause that it made: a scene that is still loading has its own, and ends it by itself.
fn wait(time: &mut ResMut<Time<Virtual>>, running: bool, away: bool, held: &mut bool) {
    if away { if running && !time.is_paused() { time.pause(); *held = true; } }
    else if std::mem::take(held) && running { time.unpause(); }
}

/// Troca a cena em execucao. Tambem serve para recarregar a atual.
pub fn open_scene(world: &mut World, name: &str) {
    world.resource_mut::<Time<Virtual>>().pause();
    spawn::clear(world);
    script::restart(world);
    // Cada partida comeca com os volumes salvos; o silencio do editor (sound::Mute) continua.
    sound::restart(world);
    let server = world.resource::<AssetServer>().clone();
    let f = open(world, &server, name.into());
    *world.resource_mut::<Flow>() = f;
}
/// Remonta a cena parada a partir de uma descricao que ainda esta na memoria do editor.
pub fn show_scene(world: &mut World, scene: core::Scene) {
    // Ja esta na tela e parada: troca so o que mudou. Remontar milhares de objetos a cada numero trava o editor.
    // Com regioes, trocar de cena ou ligar e desligar as regioes remonta tudo (region::reshape).
    if world.contains_resource::<EditMode>() && world.get_resource::<live::Still>().is_some_and(|s| s.0) && !region::reshape(world, &scene) {
        live::change(world, scene, true);
    } else {
        spawn::clear(world);
        spawn::scene(world, scene);
        world.insert_resource(live::Still(true));
    }
    thrift::sweep(world);
}

fn screen_size(mut s: ResMut<Screen>, w: Query<&Window>, off: Option<Res<OffscreenTarget>>) {
    if off.is_some() { return; }
    // So quando muda: quem depende do tamanho (layout das telas) fica parado com a tela parada.
    if let Ok(w) = w.single() && s.0 != Vec2::new(w.width(), w.height()) { s.0 = Vec2::new(w.width(), w.height()); }
}

/// Done waiting for a file: loaded with everything it needs, or it failed, or a file it needs failed (a texture next to
/// a model that is not there). Waiting only for "loaded with everything" hung the game at frame 0 in the last case.
pub(crate) fn settled(server: &AssetServer, id: impl Into<bevy::asset::UntypedAssetId> + Copy) -> bool {
    server.load_state(id).is_failed() || server.is_loaded_with_dependencies(id) || server.recursive_dependency_load_state(id).is_failed()
}
/// The files of a list that are still on the way.
fn unsettled<'a>(server: &'a AssetServer, files: &'a [(String, UntypedHandle)]) -> impl Iterator<Item = &'a str> { files.iter().filter(|(_, f)| !settled(server, f.id())).map(|(p, _)| p.as_str()) }
/// The files that the scene is waiting for to start. Empty when it is not waiting.
pub(crate) fn waiting(world: &World) -> Vec<String> {
    let (Some(Flow::Files { files, moves, .. }), Some(server)) = (world.get_resource::<Flow>(), world.get_resource::<AssetServer>()) else { return vec![] };
    unsettled(server, files).map(Into::into).chain(moves.iter().map(|(_, from)| from.clone())).collect()
}
/// The error of a file that did not load, or that loaded without a file it needs (with paths from the project folder).
/// None = it loaded whole.
pub(crate) fn load_error(world: &World, path: &str, id: impl Into<bevy::asset::UntypedAssetId> + Copy) -> Option<String> {
    let server = world.resource::<AssetServer>();
    if server.load_state(id).is_failed() { return Some(format!("file '{path}' didn't load")); }
    let bevy::asset::RecursiveDependencyLoadState::Failed(e) = server.recursive_dependency_load_state(id) else { return None };
    let mut e = e.to_string();
    // The project folder: the editor's DiskRoot, or the one `forja run` plays from.
    let root = world.get_resource::<DiskRoot>().map(|r| r.0.clone()).or_else(|| world.get_resource::<sound::SoundRoot>().map(|r| r.0.clone()));
    if let Some(r) = root { e = e.replace(&format!("{}/", r.display()), ""); }
    Some(format!("file '{path}' opened without a file it needs ({e}); it shows without it"))
}

fn flow(world: &mut World) {
    let server = world.resource::<AssetServer>().clone();
    let state = std::mem::take(&mut *world.resource_mut::<Flow>());
    let failed = |h: UntypedHandle| server.load_state(h.id()).is_failed().then(|| format!("{:?}", server.load_state(h.id())));
    let next = match state {
        // No editor quem abre a cena e o proprio editor.
        Flow::Boot if world.contains_resource::<EditMode>() => Flow::Boot,
        Flow::Boot => { opening::read(world); Flow::Project(server.load("forja.json")) }
        Flow::Project(h) => {
            if let Some(e) = failed(h.clone().untyped()) { script::error(world, format!("forja.json: {e}")); Flow::Failed }
            else if let Some(p) = world.resource::<Assets<ProjectAsset>>().get(&h) {
                let start = p.0.start_scene.clone();
                let services = p.0.services.clone();
                let packs = p.0.android.asset_packs.clone();
                let main_lang = p.0.main_language.clone();
                let blend = p.0.ui_blend;
                let name = world.resource_mut::<SceneOverride>().0.take().unwrap_or(start);
                // Servicos do celular (anuncios, loja, config remota) do forja.json.
                script::with(world, |s| { s.svc.config = services; script::set_packs(s, &packs); });
                ui_blend::set(world, blend);
                // Efeitos do projeto antes da cena. Do disco (editor) na hora; do pacote, a pasta inteira.
                if let Some(root) = world.get_resource::<DiskRoot>().cloned() {
                    let (ok, bad) = core::particles::read_presets(&root.0.join("particles"));
                    for e in bad { script::error(world, e); }
                    core::particles::set_presets(ok);
                    open(world, &server, name)
                } else {
                    // Dados do jogo (data/*.json) do pacote: poucos arquivos pequenos, lidos uma vez.
                    script::set_data(world, data::from_assets(&server));
                    // Idiomas (languages/*.json, ou idiomas/*.json num projeto antigo) do pacote; o atual sai do idioma do aparelho (device.rs).
                    let mut files = data::json_files(&server, core::lang::DIR);
                    if files.is_empty() { files = data::json_files(&server, core::lang::OLD_DIR); }
                    let files = files.into_iter().filter_map(|(n, t)| Some((n.strip_suffix(".json")?.to_string(), t)));
                    script::set_langs(world, core::lang::Langs::from_files(&main_lang, files), None);
                    // Sem a pasta, nada a ler: pedir a pasta mesmo assim so gera erro no log (celular).
                    if folder_exists(&server, "particles") { Flow::Presets(name, server.load_folder("particles")) }
                    else { core::particles::set_presets(vec![]); open(world, &server, name) }
                }
            } else { Flow::Project(h) }
        }
        Flow::Presets(name, h) => {
            let state = server.load_state(h.id());
            if !state.is_loaded() && !state.is_failed() && !server.is_loaded_with_dependencies(h.id()) { Flow::Presets(name, h) } else {
                // Sem pasta particles/, nenhum efeito do projeto: valem os da biblioteca.
                let files = world.resource::<Assets<bevy::asset::LoadedFolder>>().get(&h).map(|f| f.handles.clone()).unwrap_or_default();
                let list: Vec<(String, core::ParticlePreset)> = files.iter().filter_map(|u| {
                    let path = u.path()?.path().file_name()?.to_string_lossy().to_string();
                    let stem = path.strip_suffix(&format!(".{}", core::particles::EXT))?.to_string();
                    Some((stem, world.resource::<Assets<PresetAsset>>().get(u.id().typed::<PresetAsset>())?.0.clone()))
                }).collect();
                core::particles::set_presets(list);
                open(world, &server, name)
            }
        }
        Flow::Scene(name, h) => {
            if let Some(e) = failed(h.clone().untyped()) { script::error(world, format!("scene '{name}': {e}")); Flow::Failed }
            else if let Some(s) = world.resource::<Assets<SceneAsset>>().get(&h) {
                let mut files = vec![];
                for o in &s.0.objects {
                    let c = &o.components;
                    if let Some(x) = &c.script && !world.contains_resource::<DiskRoot>() { files.push((x.path.clone(), server.load::<ScriptAsset>(x.path.clone()).untyped())); }
                    if let Some(x) = &c.shader && !world.contains_resource::<DiskRoot>() { files.push((x.path.clone(), server.load::<wgsl::WgslText>(x.path.clone()).untyped())); }
                }
                // Com regioes, so os arquivos de quem nasce agora; cada regiao pede os dela quando entra.
                let first = if world.contains_resource::<region::Everything>() { s.0.objects.iter().collect() } else { region::first(&s.0) };
                let moves = retarget::pairs(first.iter().copied());
                let (models, images) = thrift::files(first);
                files.extend(models.into_iter().map(|p| (p.to_string(), server.load::<bevy::gltf::Gltf>(p.to_string()).untyped())));
                files.extend(images.into_iter().map(|p| (p.to_string(), server.load::<Image>(p.to_string()).untyped())));
                // Luz assada (peca 30): no pacote, o mapa vem junto com os arquivos; do disco, e lido na hora.
                // Projeto antigo: `luz/<cena>/mapa.lightmap.json`, procurado so quando a pasta nova nao existe.
                if !world.contains_resource::<DiskRoot>() {
                    let lm = if folder_exists(&server, &format!("{}/{name}", core::lightmap::DIR)) { Some(core::lightmap::map_path(&name)) }
                        else if folder_exists(&server, &format!("{}/{name}", core::lightmap::OLD_DIR)) { Some(core::lightmap::old_map_path(&name)) } else { None };
                    if let Some(lm) = lm { files.push((lm.clone(), server.load::<lightmap::MapAsset>(lm).untyped())); }
                } else if let Some(g) = lightmap::grid_file(&world.resource::<DiskRoot>().0, &name) { files.push((g.clone(), server.load::<Image>(g).untyped())); }
                let grounds: Vec<core::Terrain> = s.0.objects.iter().filter_map(|o| o.components.terrain.clone()).collect();
                // Before the images arrive: each file is read once, already the right way.
                let needs: Vec<_> = s.0.objects.iter().flat_map(|o| thrift::needs(&o.components)).collect();
                let spread: Vec<core::Components> = s.0.objects.iter().filter(|o| o.components.scatter.is_some()).map(|o| o.components.clone()).collect();
                for (p, n) in needs { thrift::need(world, &p, n); }
                files.extend(terrain::preload(world, &grounds));
                files.extend(scatter::preload(world, &spread));
                world.resource_mut::<Current>().name = name;
                Flow::Files { scene: h, files, moves }
            } else { Flow::Scene(name, h) }
        }
        Flow::Files { scene, files, mut moves } => {
            retarget::wait_for(world, &mut moves);
            let name = world.resource::<Current>().name.clone();
            if !moves.is_empty() || unsettled(&server, &files).next().is_some() || lightmap::prepare(world, &name, &files) { Flow::Files { scene, files, moves } } else {
                for (p, f) in &files {
                    if let Some(e) = load_error(world, p, f.id()) { script::error(world, e); }
                }
                // The objects point into this same scene. It must stay in the list of files: a game that opens the scene again in
                // the next frame gets this file back from Bevy, without reading it, and would wait forever for one that left.
                let def = world.resource::<Assets<SceneAsset>>().get(&scene).expect("the scene was read").0.clone();
                // Com regioes, os modelos e texturas das regioes ficam com os objetos vivos e saem com eles.
                let regional: std::collections::HashSet<String> = {
                    let (a, b) = (thrift::files(region::first(&def)), thrift::files(region::held(&def)));
                    a.0.iter().chain(&a.1).filter(|p| !b.0.contains(*p) && !b.1.contains(*p)).map(|p| p.to_string()).collect()
                };
                // Segura os arquivos na memoria: os moldes podem precisar deles mais tarde.
                world.resource_mut::<Current>().files = files;
                spawn::scene(world, def);
                world.resource_mut::<Current>().files.retain(|(p, _)| !regional.contains(p));
                thrift::sweep(world);
                compiling::start(world);
                Flow::Warmup(5)
            }
        }
        // Also until the shaders that the scene's first frame uses are made (compiling.rs).
        Flow::Warmup(n) if !compiling::done(world, n) => Flow::Warmup(n.saturating_sub(1)),
        Flow::Warmup(_) => { if !world.contains_resource::<EditMode>() { world.resource_mut::<Time<Virtual>>().unpause(); } Flow::Running }
        Flow::Running => match script::take_scene_request(world) {
            Some(name) => { world.resource_mut::<Time<Virtual>>().pause(); spawn::clear(world); open(world, &server, name) }
            None => Flow::Running,
        },
        Flow::Failed => Flow::Failed,
    };
    if !matches!(next, Flow::Warmup(_)) { compiling::finish(world); }
    opening::step(world, &next);
    *world.resource_mut::<Flow>() = next;
}
/// A pasta existe entre os arquivos do jogo (pasta do projeto ou pacote do celular)?
fn folder_exists(server: &AssetServer, path: &str) -> bool {
    let Ok(src) = server.get_source(bevy::asset::io::AssetSourceId::Default) else { return false };
    bevy::tasks::block_on(src.reader().read_directory(std::path::Path::new(path))).is_ok()
}
fn open(world: &mut World, server: &AssetServer, name: String) -> Flow {
    let Some(root) = world.get_resource::<DiskRoot>().cloned() else {
        let h = server.load(format!("scenes/{name}.scene.json"));
        return Flow::Scene(name, h);
    };
    match core::ops::load_scene(&root.0, &name) {
        Ok(s) => { let h = world.resource_mut::<Assets<SceneAsset>>().add(SceneAsset(s.into())); Flow::Scene(name, h) }
        Err(e) => { script::error(world, e); Flow::Failed }
    }
}

#[cfg(test)]
mod tests {
    use bevy::{prelude::*, window::RequestRedraw};

    fn app(fix: bool) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_message::<RequestRedraw>();
        if fix { app.add_systems(First, super::clear_messages_while_paused.before(bevy::ecs::message::MessageUpdateSystems)); }
        app.update();
        app.world_mut().resource_mut::<Time<Virtual>>().pause();
        app.world_mut().write_message(RequestRedraw);
        for _ in 0..4 { app.update(); }
        app
    }

    /// An ad on top of the game: the clock stops with it and comes back after it, also when the scene ends to load under the ad. A pause
    /// of somebody else stays as it is.
    #[test]
    fn the_clock_waits_while_an_ad_covers_the_game() {
        use bevy::ecs::system::RunSystemOnce;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        /// One frame for each (scene running, game covered): is the clock stopped after it?
        fn frames<const N: usize>(app: &mut App, held: &mut bool, v: [(bool, bool); N]) -> [bool; N] {
            v.map(|(running, away)| {
                let mut h = *held;
                *held = app.world_mut().run_system_once(move |mut t: ResMut<Time<Virtual>>| { super::wait(&mut t, running, away, &mut h); h }).unwrap();
                app.world().resource::<Time<Virtual>>().is_paused()
            })
        }
        let mut held = false;
        assert_eq!(frames(&mut app, &mut held, [(true, false), (true, true), (true, true), (true, false)]), [false, true, true, false]);
        // The game was already paused.
        app.world_mut().resource_mut::<Time<Virtual>>().pause();
        assert_eq!(frames(&mut app, &mut held, [(true, true), (true, false)]), [true, true]);
        // The scene ended to load under the ad and let its clock go: it waits for the ad too.
        app.world_mut().resource_mut::<Time<Virtual>>().unpause();
        assert_eq!(frames(&mut app, &mut held, [(false, true), (true, true), (true, false)]), [false, true, false]);
        // Another scene started to load under the ad: the end of the ad doesn't let its clock go.
        assert_eq!(frames(&mut app, &mut held, [(true, true), (false, true), (false, false)]), [true, true, true]);
    }

    /// Projeto sem a pasta particles/: o jogo nem pede a pasta (pedir dava erro no log do celular).
    #[test]
    fn pasta_que_nao_existe_nao_e_pedida() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/sound");
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin { file_path: root.to_string_lossy().into(), ..default() }));
        let server = app.world().resource::<AssetServer>().clone();
        assert!(!super::folder_exists(&server, "particles"));
        assert!(super::folder_exists(&server, "scenes"));
    }

    /// Phone path (no project folder): the scene loader expands prefab instances, nested ones too, and create reads
    /// the prefab file from the game files.
    #[test]
    fn phone_reads_prefabs_from_the_game_files() {
        use bevy::ecs::system::RunSystemOnce;
        let root = std::env::temp_dir().join(format!("forja-prefab-phone-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let w = |p: &str, v: serde_json::Value| forja_core::ops::write(&root.join(p), &v.to_string()).unwrap();
        w("prefabs/wheel.prefab.json", serde_json::json!({"objects": [{"id": "wheel"}, {"id": "rim", "parent": "wheel"}]}));
        w("prefabs/cart.prefab.json", serde_json::json!({"objects": [{"id": "cart"}, {"id": "front", "parent": "cart", "prefab": "wheel"}]}));
        w("scenes/main.scene.json", serde_json::json!({"objects": [{"id": "c1", "prefab": "cart", "overrides": {"front/rim": {"position": [0, 1, 0]}}}]}));
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin { file_path: root.to_string_lossy().into(), ..default() }))
            .init_asset::<super::SceneAsset>().init_asset_loader::<super::SceneLoader>();
        let h: Handle<super::SceneAsset> = app.world().resource::<AssetServer>().load("scenes/main.scene.json");
        let mut ids = vec![];
        for _ in 0..500 {
            app.update();
            if let Some(s) = app.world().resource::<Assets<super::SceneAsset>>().get(&h) { ids = s.0.objects.iter().map(|o| (o.id.clone(), o.position[1])).collect(); break; }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let read = app.world_mut().run_system_once(|f: crate::script::PrefabFiles| f.reader()).unwrap();
        let (wheel, nothing) = (read("wheel"), read("nothing"));
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(ids, [("c1".into(), 0.0), ("c1/front".into(), 0.0), ("c1/front/rim".into(), 1.0)]);
        assert!(String::from_utf8(wheel.unwrap()).unwrap().contains("rim"));
        assert!(nothing.unwrap_err().contains("not found"));
    }

    /// Editor parado: o pedido de redesenho antigo precisa sair da fila, senao a janela nunca dorme.
    #[test]
    fn com_o_tempo_pausado_as_mensagens_saem_da_fila() {
        assert!(!app(false).world().resource::<Messages<RequestRedraw>>().is_empty(), "sem a correcao o Bevy guarda a mensagem para sempre");
        assert!(app(true).world().resource::<Messages<RequestRedraw>>().is_empty());
    }
}
