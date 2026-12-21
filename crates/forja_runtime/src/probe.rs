//! Reflection probe (U5, `reflection_probe`, core/probe.rs): metal and glass inside the box reflect the place.
//!
//! - **Where it comes from:** the calculated file `probes/<scene>/<id>.probe` (Calculate, in the editor, or a `forja run`
//!   with `FORJA_BAKE_PROBES=<project folder>`); without a file, one capture when the scene starts. The capture is 6 cameras (one per
//!   face) children of the box, so the cube matches the box even when it is not a cube (Bevy samples the cube in the
//!   box's own space). The photos come back to the CPU (`ReadbackOnce`), turn into one RGB9E5 cube (4 bytes per pixel),
//!   and Bevy filters it on the GPU (`GeneratedEnvironmentMapLight`) into the reflection's blur levels: one pass per
//!   capture (the extract of the render world says when it runs, `Filtered`), with the diffuse part of the filter replaced by
//!   `probe_filter.wesl` (it reads the cube's blurred levels: less noise and ~1.7 ms less of the video card per capture).
//! - **One face per frame** (Unity's "individual faces" time slicing): each face camera is on for one frame, draws once
//!   and is copied after that frame's drawing, so a capture spreads over 6 frames and draws the scene 6 times in all.
//! - **Blend:** Bevy's light probe: boxes with a soft edge (`blend`) mix with their neighbors; outside every box, the
//!   camera's sky cube (envmap.rs).
//! - **LEVE:** after the capture the cameras leave and the filter is turned off: nothing runs per frame. With
//!   `update_every` the cameras stay (off) and capture again N frames after the last capture ended. Quality: medium and
//!   high; on low, no probe (as before).
//! - **Phones without binding arrays** (Bevy turns off per-pixel probes there): the camera takes the cube of the box
//!   it is in, else the sky (`camera_fallback`).
use crate::*;
use bevy::{
    asset::{AssetLoader, LoadContext, RenderAssetUsages, io::Reader},
    camera::{ClearColorConfig, Exposure, Hdr, RenderTarget},
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    light::{EnvironmentMapLight, GeneratedEnvironmentMapLight, LightProbe},
    pbr::generate::GeneratorPipelines,
    render::{
        Extract, ExtractSchedule, RenderApp,
        render_asset::RenderAssets,
        render_resource::PipelineCache,
        texture::GpuImage,
        gpu_readback::{ReadbackComplete, ReadbackOnce},
        render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages, TextureViewDescriptor, TextureViewDimension},
    },
};
use forja_core::{Quality, probe as pr};
use std::time::Instant;

/// The probe of an object: the box (Bevy's light probe), the cube and the capture in progress.
#[derive(Component)]
pub struct Probe {
    def: pr::ReflectionProbe,
    pub region: Entity,
    cube: Option<Handle<Image>>,
    file: Option<Handle<Image>>,
    /// The 6 ready-made faces (`faces`) while they load.
    faces: Vec<Handle<Image>>,
    cams: Vec<(Entity, Handle<Image>)>,
    got: Vec<Option<Vec<u8>>>,
    step: Step,
    /// Frames since the last capture (update_every).
    since: u32,
    /// Write the file when this capture ends (Calculate).
    save: bool,
    started: Option<Instant>,
}
/// `Draw(i)`: this frame draws the next face from `i` on that has no photo yet. `Reading(n)`: every face has drawn,
/// `n` frames waiting for the last photos.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step { Loading, Faces, Wait(u16), Draw(u8), Reading(u8), Filter(u8), Idle }

/// Frames the filter may wait for Bevy's (its pipelines still compiling, ~4 s) before the probe takes it off: a device
/// without compute shaders never filters, and the box stays without a reflection.
const NO_FILTER: u8 = 240;
/// Boxes whose filter runs in the render frame being extracted now. The extract runs while the main world waits, so the
/// main world's next frame takes the filter off: one pass per capture (Bevy runs it in every frame while the component is
/// there), and none lost while a phone still compiles the filter in the background.
#[derive(Resource, Clone, Default)]
struct Filtered(std::sync::Arc<std::sync::Mutex<Vec<Entity>>>);

/// `Filtered`, in the extract of the render world: Bevy's own conditions for the filter to run in this render frame
/// (`extract_generated_environment_map_entities` finds the cube and both results on the video card; `downsampling_system`
/// and `filtering_system` find their pipelines ready). Pipelines change state only in the render step, after the filter.
fn filtered(q: Extract<Query<(Entity, &GeneratedEnvironmentMapLight, &EnvironmentMapLight)>>, images: Res<RenderAssets<GpuImage>>,
    pipes: Option<Res<GeneratorPipelines>>, cache: Res<PipelineCache>, out: Res<Filtered>) {
    let Some(p) = pipes else { return };
    if q.is_empty() || [p.downsample_first, p.downsample_second, p.copy, p.radiance, p.irradiance].iter().any(|id| cache.get_compute_pipeline(*id).is_none()) { return; }
    let mut o = out.0.lock().unwrap();
    for (e, g, l) in q.iter() {
        if o.len() < 64 && [&g.environment_map, &l.diffuse_map, &l.specular_map].into_iter().all(|h| images.get(h).is_some()) { o.push(e); }
    }
}

/// The box of a probe: whose object (and itself, to tell an old box from the current one).
#[derive(Component)]
struct Region(Entity, Entity);
/// Frames a capture at the start waits for the scene to finish loading (models, images, terrain).
pub const WAIT: u16 = 30;
/// A face camera: whose probe and which face.
#[derive(Component)]
struct Face(Entity, usize);
/// Frames `Reading` waits for a photo before it draws the missing faces again (a copy the GPU never sent back).
const LOST: u8 = 30;

/// Results for `forja run` and the editor: ms of CPU per capture (readback to cube) and how many captures.
#[derive(Resource, Default, Debug, Clone)]
pub struct Report { pub captures: u32, pub cpu_ms: f32, pub saved: Vec<String>, pub bytes: u64 }

pub fn plugin(app: &mut App) {
    app.add_plugins(FilterShader).init_resource::<Report>().init_asset_loader::<ProbeLoader>()
        .add_systems(PostUpdate, attach.before(TransformSystems::Propagate))
        // Before Bevy works out each camera (target, what it sees, sun cascades): a face turned on here draws this frame.
        .add_systems(PostUpdate, (step, camera_fallback).chain().after(TransformSystems::Propagate).before(bevy::camera::CameraUpdateSystems)
            .run_if(any_with_component::<Probe>))
        .add_systems(PostUpdate, show.before(bevy::camera::visibility::VisibilitySystems::CheckVisibility));
}

/// Bevy's GPU filter for the cube (`GeneratedEnvironmentMapLight`), with its diffuse part reading the blurred levels of
/// the cube (`probe_filter.wesl`): Bevy's own reads the sharp level at random, 1024 times per pixel, ~1.7 ms more of the
/// video card per capture here, and a noisier light. `FORJA_X_PROBE_FILTER=bevy` keeps Bevy's, only to measure the difference.
struct FilterShader;
/// Where Bevy keeps that shader (`embedded_asset!` in bevy_pbr light_probe/generate.rs).
const FILTER_PATH: &str = "bevy_pbr/light_probe/environment_filter.wesl";
impl Plugin for FilterShader {
    fn build(&self, app: &mut App) { app.init_resource::<Filtered>(); }
    /// After every plugin's `build`, so the render world is there if this game has one.
    fn finish(&self, app: &mut App) {
        let done = app.world().resource::<Filtered>().clone();
        if let Some(r) = app.get_sub_app_mut(RenderApp) { r.insert_resource(done).add_systems(ExtractSchedule, filtered); }
    }
    /// After every plugin's `finish`, where Bevy puts its shader, and before the first frame asks for it.
    fn cleanup(&self, app: &mut App) {
        if std::env::var("FORJA_X_PROBE_FILTER").is_ok_and(|v| v == "bevy") { return; }
        let Some(reg) = app.world().get_resource::<bevy::asset::io::embedded::EmbeddedAssetRegistry>() else { return };
        reg.insert_asset(concat!(env!("CARGO_MANIFEST_DIR"), "/src/probe_filter.wesl").into(), std::path::Path::new(FILTER_PATH), include_bytes!("probe_filter.wesl").as_slice());
    }
}

/// The box is seen only once its reflection exists (`EnvironmentMapLight`, Bevy makes it from the cube). Before that
/// (file loading, capture, filter) a visible box without a map is a light probe Bevy cannot place: on phones without
/// GPU clustering (Android emulator, older phones) it wrote "Couldn't find clustered object" once per cluster, every
/// frame, thousands of lines. Hidden, it stays out of the clusters until the map arrives.
fn show(mut q: Query<(&mut Visibility, Has<EnvironmentMapLight>), With<Region>>) {
    for (mut v, has) in &mut q {
        let want = if has { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want { *v = want; }
    }
}

#[derive(Default, TypePath)]
struct ProbeLoader;
impl AssetLoader for ProbeLoader {
    type Asset = Image;
    type Settings = ();
    type Error = std::io::Error;
    async fn load(&self, r: &mut dyn Reader, _: &(), _: &mut LoadContext<'_>) -> Result<Image, std::io::Error> {
        let mut b = vec![];
        r.read_to_end(&mut b).await?;
        let (side, data) = pr::decode(&b).map_err(std::io::Error::other)?;
        Ok(cube(side, data.to_vec()))
    }
    fn extensions(&self) -> &[&str] { &[pr::EXT] }
}

/// Cube image of the probe (RGB9E5), only on the GPU.
fn cube(side: u32, data: Vec<u8>) -> Image {
    let mut img = Image::new(Extent3d { width: side, height: side, depth_or_array_layers: 6 }, TextureDimension::D2, data,
        TextureFormat::Rgb9e5Ufloat, RenderAssetUsages::RENDER_WORLD);
    img.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
    img
}

/// A line in the Console and in the `forja run` report (logs).
fn say(world: &World, m: String) {
    bevy::log::info!("{m}");
    if let Some(sc) = world.get_resource::<script::Scripts>() { let mut s = sc.shared.lock().unwrap(); if s.logs.len() < 500 { s.logs.push(m); } }
}

fn on(world: &World) -> bool { crate::visual::device_quality(world) >= Quality::Medium && std::env::var_os("FORJA_X_SEM_PROBE").is_none() }

/// Turns the probe on in the objects that have the component (and swaps it when the component changes).
fn attach(world: &mut World, mut seen: Local<bool>) {
    let list: Vec<(Entity, Option<pr::ReflectionProbe>)> = if *seen {
        world.query_filtered::<(Entity, &Obj), Changed<Obj>>().iter(world).map(|(e, o)| (e, o.def.components.reflection_probe.clone())).collect()
    } else {
        *seen = true;
        world.query::<(Entity, &Obj)>().iter(world).map(|(e, o)| (e, o.def.components.reflection_probe.clone())).collect()
    };
    let on = on(world);
    for (e, def) in list {
        let def = def.filter(|_| on);
        if world.get::<Probe>(e).map(|p| &p.def) == def.as_ref() { continue; }
        remove(world, e);
        if let Some(d) = def { spawn(world, e, d); }
    }
    // Objects that left (scene change, removed) take their box along: it is not their child.
    let gone: Vec<Entity> = world.query::<(Entity, &Region)>().iter(world).filter(|(_, r)| world.get::<Probe>(r.0).is_none_or(|p| p.region != r.1)).map(|(e, _)| e).collect();
    for e in gone { world.despawn(e); }
}

pub fn remove(world: &mut World, e: Entity) {
    let Some(p) = world.entity_mut(e).take::<Probe>() else { return };
    if let Ok(r) = world.get_entity_mut(p.region) { r.despawn(); }
}

fn region_transform(world: &World, owner: Entity, def: &pr::ReflectionProbe) -> Transform {
    let g = world.get::<GlobalTransform>(owner).map(|g| g.compute_transform()).unwrap_or_default();
    Transform { translation: g.translation, rotation: g.rotation, scale: Vec3::from(def.size).max(Vec3::splat(0.1)) }
}

fn spawn(world: &mut World, owner: Entity, def: pr::ReflectionProbe) {
    let t = region_transform(world, owner, &def);
    let region = world.spawn((LightProbe { falloff: Vec3::splat(def.blend.clamp(0.0, 1.0)) }, t, Visibility::Hidden, Name::new("reflection_probe"))).id();
    world.entity_mut(region).insert(Region(owner, region));
    let id = world.get::<Obj>(owner).map(|o| o.def.id.clone()).unwrap_or_default();
    let scene = world.get_resource::<Current>().map(|c| c.name.clone()).unwrap_or_default();
    let path = pr::path(&scene, &id);
    let rebake = std::env::var_os("FORJA_BAKE_PROBES").is_some();
    // With a folder on disk (editor, forja run) only asks for the file if it exists; in the packaged game, asks and
    // captures if it fails.
    let exists = world.get_resource::<DiskRoot>().map(|r| r.0.join(&path).is_file());
    let file = (def.update_every == 0 && !rebake && exists != Some(false))
        .then(|| world.get_resource::<AssetServer>().map(|a| a.load::<Image>(path.clone()))).flatten();
    // Without a file: waits for the scene's models and images to arrive before the photos (WAIT frames).
    let wait = if world.contains_resource::<EditMode>() { 3 } else { WAIT };
    // Ready-made cube (faces): loads the 6 images and keeps their pixels on the CPU until the cube is built.
    if !def.faces.is_empty() && def.faces.len() != 6 { say(world, format!("probe {id}: faces needs 6 images (+X, -X, +Y, -Y, +Z, -Z), it has {}; capturing the place instead", def.faces.len())); }
    for f in &def.faces { ready::original(world, f); }
    let faces: Vec<Handle<Image>> = if def.faces.len() == 6 && let Some(a) = world.get_resource::<AssetServer>() {
        def.faces.iter().map(|f| a.load_builder().with_settings(|s: &mut bevy::image::ImageLoaderSettings| s.asset_usage = RenderAssetUsages::MAIN_WORLD).load(f.clone())).collect()
    } else { vec![] };
    let file = file.filter(|_| faces.is_empty());
    let step = if !faces.is_empty() { Step::Faces } else if file.is_some() { Step::Loading } else { Step::Wait(wait) };
    world.entity_mut(owner).insert(Probe { def, region, cube: None, file, faces, cams: vec![], got: vec![], step, since: 0, save: rebake && step != Step::Faces, started: None });
}

/// Where the calculated file goes: the editor's project folder, or the folder in `FORJA_BAKE_PROBES` (a `forja run`
/// with `FORJA_BAKE_PROBES=<project folder>` calculates every probe of the scene and saves them).
fn save_root(world: &World) -> Option<std::path::PathBuf> {
    world.get_resource::<DiskRoot>().map(|r| r.0.clone())
        .or_else(|| std::env::var_os("FORJA_BAKE_PROBES").map(std::path::PathBuf::from).filter(|p| p.is_dir()))
}

/// Calculate (editor button, MCP): captures again now and writes `probes/<scene>/<id>.probe`.
pub fn calculate(world: &mut World, owner: Entity) -> Result<(), String> {
    if save_root(world).is_none() { return Err("no project folder to save the probe in".into()); }
    if world.get::<Probe>(owner).is_some_and(|p| p.def.faces.len() == 6) { return Err("the probe uses ready-made faces: nothing to calculate".into()); }
    let Some(mut p) = world.get_mut::<Probe>(owner) else { return Err("the object has no reflection probe (or the quality is low)".into()) };
    p.save = true;
    if matches!(p.step, Step::Idle | Step::Loading | Step::Wait(_)) { start(world, owner); }
    Ok(())
}

/// Starts a capture: the 6 face cameras (created off the first time; `step` turns on one per frame from the next frame
/// on, when their place in the box is already worked out).
fn start(world: &mut World, owner: Entity) {
    let Some(p) = world.get::<Probe>(owner) else { return };
    let (side, region, have, layers) = (p.def.side(), p.region, !p.cams.is_empty(), p.def.render_layers.clone());
    // Same exposure, fog and atmosphere as the game camera: the reflection matches the scene.
    let main = world.query_filtered::<Entity, (crate::view::GameCam, With<Camera>)>().iter(world).next();
    let exposure = main.and_then(|m| world.get::<Exposure>(m).copied()).unwrap_or_default();
    if !have {
        let clear = world.get_resource::<ClearColor>().map(|c| c.0).unwrap_or(Color::BLACK);
        let mut cams = vec![];
        for (i, (f, up)) in pr::FACES.iter().enumerate() {
            let mut img = Image::new_target_texture(side, side, TextureFormat::Rgba16Float, None);
            img.texture_descriptor.usage |= TextureUsages::COPY_SRC;
            let img = world.resource_mut::<Assets<Image>>().add(img);
            let look = Transform::default().looking_to(Vec3::from(*f), Vec3::from(*up));
            let cam = world.spawn((Camera3d::default(), Camera { order: -30, is_active: false, clear_color: ClearColorConfig::Custom(clear), ..default() },
                RenderTarget::from(img.clone()), Projection::Perspective(PerspectiveProjection { fov: std::f32::consts::FRAC_PI_2, aspect_ratio: 1.0, near: 0.02, far: 1000.0, ..default() }),
                Hdr, Tonemapping::None, DebandDither::Disabled, Msaa::Off, exposure, look, crate::view::ViewCam, Face(owner, i), ChildOf(region), Name::new("probe_face"))).id();
            if let Some(m) = main {
                if let Some(f) = world.get::<bevy::pbr::DistanceFog>(m).cloned() { world.entity_mut(cam).insert(f); }
                if let Some(a) = world.get::<bevy::pbr::AtmosphereSettings>(m).cloned() { world.entity_mut(cam).insert(a); }
            }
            // Render layers the reflection draws (empty = all once some layer is in use).
            crate::render_layers::view(world, cam, &layers);
            world.entity_mut(cam).observe(got_face);
            cams.push((cam, img));
        }
        world.get_mut::<Probe>(owner).unwrap().cams = cams;
    }
    let mut p = world.get_mut::<Probe>(owner).unwrap();
    p.got = vec![None; 6];
    p.step = Step::Draw(0);
    p.started = Some(Instant::now());
}

fn got_face(ev: On<ReadbackComplete>, faces: Query<&Face>, mut probes: Query<&mut Probe>) {
    let Ok(f) = faces.get(ev.entity) else { return };
    let Ok(mut p) = probes.get_mut(f.0) else { return };
    if matches!(p.step, Step::Draw(_) | Step::Reading(_)) && p.got.get(f.1).is_some_and(Option::is_none) { p.got[f.1] = Some(ev.data.clone()); }
}

/// One face per frame: turns on the next face from `from` on that has no photo yet (and off the others) and asks for its
/// photo, which is copied after this frame's drawing. No face left: all off, wait for the photos.
fn draw_face(world: &mut World, e: Entity, from: u8) {
    let p = world.get::<Probe>(e).unwrap();
    let next = (from as usize..p.cams.len()).find(|k| p.got.get(*k).is_some_and(Option::is_none));
    let cams = p.cams.clone();
    for (k, (c, _)) in cams.iter().enumerate() {
        if let Some(mut cam) = world.get_mut::<Camera>(*c) && cam.is_active != (Some(k) == next) { cam.is_active = Some(k) == next; }
    }
    let step = match next {
        Some(k) => { world.entity_mut(cams[k].0).insert(ReadbackOnce::texture(cams[k].1.clone())); Step::Draw(k as u8 + 1) }
        None => Step::Reading(0),
    };
    world.get_mut::<Probe>(e).unwrap().step = step;
}

/// Moves each probe forward: draw, read back, build the cube, filter, rest.
fn step(world: &mut World) {
    let list: Vec<Entity> = world.query_filtered::<Entity, With<Probe>>().iter(world).collect();
    // The editor only draws when something asks: while a capture is going, ask (stopped, nothing runs).
    if list.iter().any(|e| world.get::<Probe>(*e).is_some_and(|p| !matches!(p.step, Step::Idle))) && world.contains_resource::<Messages<bevy::window::RequestRedraw>>() {
        world.write_message(bevy::window::RequestRedraw);
    }
    // The boxes Bevy's filter read since the last frame (render world).
    let ran: Vec<Entity> = world.get_resource::<Filtered>().map(|f| std::mem::take(&mut *f.0.lock().unwrap())).unwrap_or_default();
    for e in list {
        let Some(p) = world.get::<Probe>(e) else { continue };
        // Ready-made faces never capture again.
        let (st, every, since) = (p.step, if p.def.faces.len() == 6 { 0 } else { p.def.update_every }, p.since);
        // The box follows the object (a door that opens, a car's garage): only writes when it moved.
        let want = { let d = p.def.clone(); region_transform(world, e, &d) };
        let region = world.get::<Probe>(e).unwrap().region;
        if let Some(mut t) = world.get_mut::<Transform>(region) && *t != want { *t = want; }
        match st {
            Step::Loading => {
                let h = world.get::<Probe>(e).unwrap().file.clone().unwrap();
                match world.resource::<AssetServer>().load_state(&h) {
                    bevy::asset::LoadState::Loaded => { world.get_mut::<Probe>(e).unwrap().cube = Some(h); filter(world, e); }
                    bevy::asset::LoadState::Failed(_) => { let mut p = world.get_mut::<Probe>(e).unwrap(); p.file = None; p.step = Step::Wait(WAIT); }
                    _ => {}
                }
            }
            Step::Faces => faces(world, e),
            Step::Wait(0) => start(world, e),
            Step::Wait(n) => world.get_mut::<Probe>(e).unwrap().step = Step::Wait(n - 1),
            Step::Draw(i) => draw_face(world, e, i),
            Step::Reading(n) => {
                let ready = world.get::<Probe>(e).unwrap().got.iter().all(Option::is_some);
                // A photo that never came back (its image was not on the GPU yet): the missing faces draw again.
                let next = if ready { None } else if n >= LOST { Some(Step::Draw(0)) } else { Some(Step::Reading(n + 1)) };
                match next { None => built(world, e), Some(s) => world.get_mut::<Probe>(e).unwrap().step = s }
            }
            // Bevy's filter runs on this cube in the render frame extracted last (`filtered`), or never will: it leaves.
            Step::Filter(n) if ran.contains(&region) || n >= NO_FILTER => {
                world.entity_mut(region).remove::<GeneratedEnvironmentMapLight>();
                let mut p = world.get_mut::<Probe>(e).unwrap();
                p.step = Step::Idle;
                p.since = 0;
            }
            Step::Filter(n) => world.get_mut::<Probe>(e).unwrap().step = Step::Filter(n + 1),
            Step::Idle if every > 0 => {
                if since + 1 >= every { start(world, e); } else { world.get_mut::<Probe>(e).unwrap().since = since + 1; }
            }
            Step::Idle => {}
        }
    }
}

/// Ready-made faces: when the 6 images arrive, one RGB9E5 cube (same path as a capture: the faces are taken as photos
/// with the camera's exposure; `intensity` scales them). A missing or wrong image: says why and captures the place.
fn faces(world: &mut World, e: Entity) {
    let hs = world.get::<Probe>(e).unwrap().faces.clone();
    let id = world.get::<Obj>(e).map(|o| o.def.id.clone()).unwrap_or_default();
    let names = world.get::<Probe>(e).unwrap().def.faces.clone();
    let server = world.resource::<AssetServer>();
    let mut fail = None;
    for (h, n) in hs.iter().zip(&names) {
        match server.load_state(h) {
            bevy::asset::LoadState::Loaded => {}
            bevy::asset::LoadState::Failed(err) => { fail = Some(format!("{n} did not load: {err}")); break; }
            _ => return,
        }
    }
    let built = match fail {
        Some(f) => Err(f),
        None => { let imgs = world.resource::<Assets<Image>>(); cube_from(&hs.iter().zip(&names).map(|(h, n)| (imgs.get(h), n.as_str())).collect::<Vec<_>>()) }
    };
    world.get_mut::<Probe>(e).unwrap().faces.clear();
    match built {
        Ok((side, px)) => {
            let bytes: Vec<u8> = px.iter().flat_map(|p| p.to_le_bytes()).collect();
            let h = world.resource_mut::<Assets<Image>>().add(cube(side, bytes));
            world.get_mut::<Probe>(e).unwrap().cube = Some(h);
            say(world, format!("probe {id}: ready-made faces, {side} px ({:.1} MB on the GPU)", (side * side * 6 * 4) as f64 / 1_048_576.0));
            filter(world, e);
        }
        Err(m) => {
            world.get_mut::<Probe>(e).unwrap().step = Step::Wait(WAIT);
            say(world, format!("probe {id}: {m}; capturing the place instead"));
        }
    }
}

/// The 6 face images to RGB9E5 pixels, in the cube's order. Square, same side, a power of two from 16 to 1024.
fn cube_from(imgs: &[(Option<&Image>, &str)]) -> Result<(u32, Vec<u32>), String> {
    let mut side = 0;
    let mut px = vec![];
    for (img, name) in imgs {
        let Some(img) = img else { return Err(format!("{name} is not in memory")) };
        let (w, h) = (img.width(), img.height());
        if w != h || !w.is_power_of_two() || !(16..=1024).contains(&w) { return Err(format!("{name} is {w} x {h}; faces must be square, a power of two from 16 to 1024")); }
        if side != 0 && w != side { return Err(format!("{name} is {w} px and the first face {side} px; all faces need the same size")); }
        side = w;
        for y in 0..h {
            for x in 0..w {
                let c = img.get_color_at(x, y).map_err(|err| format!("{name}: {err}"))?.to_linear();
                px.push(pr::rgb9e5([c.red, c.green, c.blue]));
            }
        }
    }
    Ok((side, px))
}

/// The 6 photos arrived: cube in RGB9E5, file (Calculate) and filter.
fn built(world: &mut World, e: Entity) {
    let t0 = Instant::now();
    let (faces, side, every, save, cams) = {
        let mut p = world.get_mut::<Probe>(e).unwrap();
        let faces: Vec<Vec<u8>> = p.got.iter_mut().map(|f| f.take().unwrap()).collect();
        (faces, p.def.side(), p.def.update_every, p.save, p.cams.clone())
    };
    let mut px = Vec::with_capacity((side * side * 6) as usize);
    for f in &faces { pr::face_from_rgba16f(f, &mut px); }
    if px.len() != (side * side * 6) as usize {
        bevy::log::warn!("probe: photo with {} pixels, expected {}", px.len(), side * side * 6);
        world.get_mut::<Probe>(e).unwrap().step = Step::Idle;
        return;
    }
    let bytes: Vec<u8> = px.iter().flat_map(|p| p.to_le_bytes()).collect();
    // Cameras (already off: one face per frame): stay for the next capture (update_every) or leave (nothing left per frame).
    if every == 0 {
        for (c, img) in &cams { world.despawn(*c); world.resource_mut::<Assets<Image>>().remove(img); }
        world.get_mut::<Probe>(e).unwrap().cams.clear();
    }
    let old = world.get::<Probe>(e).unwrap().cube.clone();
    let h = match old {
        Some(h) if world.resource::<Assets<Image>>().get(&h).is_some_and(|i| i.texture_descriptor.size.width == side) => {
            if let Some(mut img) = world.resource_mut::<Assets<Image>>().get_mut(&h) { img.data = Some(bytes.clone()); }
            h
        }
        _ => world.resource_mut::<Assets<Image>>().add(cube(side, bytes.clone())),
    };
    if save { write(world, e, side, &px); }
    let ms = t0.elapsed().as_secs_f32() * 1000.0;
    let id = world.get::<Obj>(e).map(|o| o.def.id.clone()).unwrap_or_default();
    let first = world.resource::<Report>().captures == 0;
    if every > 0 && first {
        say(world, format!("probe {id}: captures again {every} frames after each capture; a capture draws one face per frame (6 frames, {side} px) and takes {ms:.1} ms of CPU to turn into the cube"));
    }
    {
        let mut r = world.resource_mut::<Report>();
        r.captures += 1;
        r.cpu_ms += ms;
    }
    let mut p = world.get_mut::<Probe>(e).unwrap();
    p.cube = Some(h);
    p.save = false;
    filter(world, e);
}

fn write(world: &mut World, e: Entity, side: u32, px: &[u32]) {
    let id = world.get::<Obj>(e).map(|o| o.def.id.clone()).unwrap_or_default();
    let scene = world.get_resource::<Current>().map(|c| c.name.clone()).unwrap_or_default();
    let Some(root) = save_root(world) else { return };
    let path = pr::path(&scene, &id);
    let bytes = pr::encode(side, px);
    let full = root.join(&path);
    let tmp = full.with_extension(format!("tmp{}", std::process::id()));
    let done = full.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(&tmp, &bytes)).and_then(|_| std::fs::rename(&tmp, &full));
    match done {
        Ok(()) => {
            say(world, format!("probe {id}: saved {path} ({:.1} MB)", bytes.len() as f64 / 1_048_576.0));
            let mut r = world.resource_mut::<Report>();
            r.saved.push(path);
            r.bytes += bytes.len() as u64;
        }
        Err(err) => bevy::log::error!("probe {id}: could not save {path}: {err}"),
    }
}

/// Bevy filters the cube into the reflection's levels (GPU, a few frames).
fn filter(world: &mut World, e: Entity) {
    let p = world.get::<Probe>(e).unwrap();
    let (region, h, k) = (p.region, p.cube.clone().unwrap(), p.def.intensity);
    let main = world.query_filtered::<Entity, (crate::view::GameCam, With<Camera>)>().iter(world).next();
    let exposure = main.and_then(|m| world.get::<Exposure>(m).copied()).unwrap_or_default();
    // The photo already has the camera's exposure; the shader multiplies it again: divide once here.
    world.entity_mut(region).insert(GeneratedEnvironmentMapLight { environment_map: h, intensity: k / exposure.exposure(), ..default() });
    world.get_mut::<Probe>(e).unwrap().step = Step::Filter(0);
}

/// Phones without binding arrays: Bevy draws only the camera's cube. The camera takes the cube of the box it is in.
fn camera_fallback(world: &mut World, mut was: Local<Option<Option<Entity>>>) {
    if arrays_usable(world) { return; }
    let Some(cam) = world.query_filtered::<(Entity, &GlobalTransform), (crate::view::GameCam, With<Camera>)>().iter(world).next().map(|(e, g)| (e, g.translation())) else { return };
    let inside = world.query::<(&Probe, )>().iter(world).filter_map(|(p,)| {
        let g = world.get::<GlobalTransform>(p.region)?;
        let local = g.affine().inverse().transform_point3(cam.1);
        (local.abs().max_element() <= 0.5).then_some(p.region)
    }).next();
    if *was == Some(inside) { return; }
    let env = inside.and_then(|r| world.get::<EnvironmentMapLight>(r).cloned());
    if inside.is_some() && env.is_none() { return; } // still filtering
    *was = Some(inside);
    match env {
        // Not the sky: the light grid of a baked scene leaves it alone (shader_fix.rs).
        Some(env) => { world.entity_mut(cam.0).insert(EnvironmentMapLight { affects_lightmapped_mesh_diffuse: false, ..env }); }
        None => { let q = crate::visual::device_quality(world); crate::envmap::camera(world, cam.0, q); }
    }
}

/// Same test as Bevy (light_probe::binding_arrays_are_usable): without it, per-pixel probes are off.
fn arrays_usable(world: &World) -> bool {
    use bevy::render::{renderer::RenderDevice, settings::WgpuFeatures};
    let Some(d) = world.get_resource::<RenderDevice>() else { return true };
    let need = 16 + 8;
    d.limits().max_binding_array_elements_per_shader_stage >= need && d.limits().max_binding_array_sampler_elements_per_shader_stage >= need
        && d.features().contains(WgpuFeatures::TEXTURE_BINDING_ARRAY | WgpuFeatures::SAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    /// The box follows the object and has the probe's size; on low there is no probe; without the component it leaves.
    #[test]
    fn caixa_no_lugar_e_sem_probe_na_baixa() {
        let mut w = World::new();
        w.insert_resource(crate::visual::QualityLevel(Quality::Medium));
        let def: core::GameObject = serde_json::from_value(serde_json::json!({"id": "sala", "components": {"reflection_probe": {"size": [8, 3, 6], "blend": 0.5}}})).unwrap();
        let e = w.spawn((Obj { def: def.clone().into() }, GlobalTransform::from_translation(Vec3::new(1.0, 2.0, 3.0)))).id();
        w.run_system_once(attach).unwrap();
        let region = w.get::<Probe>(e).expect("probe on medium").region;
        let t = w.get::<Transform>(region).unwrap();
        assert_eq!((t.translation, t.scale), (Vec3::new(1.0, 2.0, 3.0), Vec3::new(8.0, 3.0, 6.0)));
        assert_eq!(w.get::<LightProbe>(region).unwrap().falloff, Vec3::splat(0.5));
        assert!(matches!(w.get::<Probe>(e).unwrap().step, Step::Wait(WAIT)), "no file: waits for the scene, then captures");
        // Without its map the box is hidden (out of Bevy's clusters); with the map it shows.
        w.run_system_once(show).unwrap();
        assert_eq!(*w.get::<Visibility>(region).unwrap(), Visibility::Hidden, "no map yet: hidden");
        w.entity_mut(region).insert(EnvironmentMapLight::default());
        w.run_system_once(show).unwrap();
        assert_eq!(*w.get::<Visibility>(region).unwrap(), Visibility::Inherited, "map ready: seen");
        // Component removed: the probe and its box leave.
        let mut none = def.clone();
        none.components.reflection_probe = None;
        w.get_mut::<Obj>(e).unwrap().def = none.into();
        w.run_system_once(attach).unwrap();
        assert!(w.get::<Probe>(e).is_none() && w.get_entity(region).is_err());
        // Low: no probe at all.
        w.insert_resource(crate::visual::QualityLevel(Quality::Low));
        let e2 = w.spawn((Obj { def: def.into() }, GlobalTransform::default())).id();
        w.run_system_once(attach).unwrap();
        assert!(w.get::<Probe>(e2).is_none());
    }

    /// One face per frame: each face camera is on alone for one frame and asks its photo; a photo that never comes back
    /// makes only its face draw again; with the 6 photos the cube is built, the filter starts and the cameras stay off.
    #[test]
    fn filter_shader_takes_bevys_place() {
        use bevy::asset::io::embedded::EmbeddedAssetRegistry;
        // Bevy puts its shader in `finish` (EnvironmentMapGenerationPlugin); ours goes in `cleanup`, after every `finish`.
        struct Bevy;
        impl Plugin for Bevy {
            fn build(&self, _: &mut App) {}
            fn finish(&self, app: &mut App) {
                app.world().resource::<EmbeddedAssetRegistry>().insert_asset(Default::default(), std::path::Path::new(FILTER_PATH), b"bevy".as_slice());
            }
        }
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), FilterShader, Bevy));
        app.finish();
        app.cleanup();
        let got = app.world().resource::<EmbeddedAssetRegistry>().remove_asset(std::path::Path::new(FILTER_PATH)).expect("shader in the registry");
        assert_eq!(got.value(), include_bytes!("probe_filter.wesl"), "Forja's filter shader in Bevy's place");
    }

    #[test]
    fn filter_shader_is_from_this_bevy() {
        // probe_filter.wesl is bevy_pbr 0.20.1's environment_filter.wesl with one change: with another Bevy, copy its file
        // again and put the change marked "Forja" back in (the bindings must be the ones Bevy's Rust side makes).
        let lock = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock")).unwrap();
        assert!(lock.contains("name = \"bevy_pbr\"\nversion = \"0.20.1\""), "bevy_pbr is no longer 0.20.1: update src/probe_filter.wesl");
    }

    #[test]
    fn one_face_per_frame() {
        use bevy::render::gpu_readback::Readback;
        let mut w = World::new();
        w.insert_resource(crate::visual::QualityLevel(Quality::Medium));
        w.init_resource::<Report>();
        w.init_resource::<Assets<Image>>();
        w.init_resource::<Filtered>();
        let def: core::GameObject = serde_json::from_value(serde_json::json!({"id": "sala", "components": {"reflection_probe": {"size": [8, 3, 6], "resolution": 64, "update_every": 100}}})).unwrap();
        let e = w.spawn((Obj { def: def.into() }, GlobalTransform::default())).id();
        w.run_system_once(attach).unwrap();
        let cams: Vec<(Entity, Handle<Image>)> = (0..6).map(|i| (w.spawn((Camera { is_active: false, ..default() }, Face(e, i))).id(), Handle::default())).collect();
        for (c, _) in &cams { w.entity_mut(*c).observe(got_face); }
        { let mut p = w.get_mut::<Probe>(e).unwrap(); p.cams = cams.clone(); p.got = vec![None; 6]; p.step = Step::Draw(0); }
        let on = |w: &World| cams.iter().map(|(c, _)| w.get::<Camera>(*c).unwrap().is_active).collect::<Vec<bool>>();
        let photo = |w: &mut World, k: usize| w.trigger(ReadbackComplete { entity: cams[k].0, data: vec![0; 64 * 64 * 8] });
        for (i, (c, _)) in cams.iter().enumerate() {
            w.run_system_once(step).unwrap();
            assert_eq!(on(&w), (0..6).map(|k| k == i).collect::<Vec<bool>>(), "frame {i}: only face {i} on");
            assert!(w.get::<Readback>(*c).is_some(), "face {i} asks its photo");
            // As Bevy in the next frame (First): the request is gone. Face 3's photo never comes back.
            w.entity_mut(*c).remove::<(Readback, ReadbackOnce)>();
            if i != 3 { photo(&mut w, i); }
        }
        w.run_system_once(step).unwrap();
        assert_eq!((on(&w), w.get::<Probe>(e).unwrap().step), (vec![false; 6], Step::Reading(0)), "all drawn: off, waiting");
        for _ in 0..=LOST { w.run_system_once(step).unwrap(); }
        assert_eq!(w.get::<Probe>(e).unwrap().step, Step::Draw(0), "lost photo: draw again");
        w.run_system_once(step).unwrap();
        assert_eq!(on(&w), (0..6).map(|k| k == 3).collect::<Vec<bool>>(), "only the missing face draws again");
        assert_eq!(w.get::<Probe>(e).unwrap().step, Step::Draw(4));
        photo(&mut w, 3);
        photo(&mut w, 3); // A second copy of the same face changes nothing.
        w.run_system_once(step).unwrap();
        assert_eq!(w.get::<Probe>(e).unwrap().step, Step::Reading(0));
        w.run_system_once(step).unwrap();
        let p = w.get::<Probe>(e).unwrap();
        assert_eq!((p.step, p.cams.len(), p.cube.is_some()), (Step::Filter(0), 6, true), "cube built, cameras kept for update_every");
        assert_eq!(on(&w), vec![false; 6]);
        assert_eq!(w.resource::<Report>().captures, 1);
        // A photo that arrives after the capture (a late copy) is ignored.
        photo(&mut w, 0);
        assert!(w.get::<Probe>(e).unwrap().got.iter().all(Option::is_none));
        // Bevy's filter (render world) runs while the component is there: it stays until the extract says the filter runs
        // on this cube, then leaves at once (one pass per capture).
        let region = w.get::<Probe>(e).unwrap().region;
        for n in 1..4 {
            w.run_system_once(step).unwrap();
            assert_eq!(w.get::<Probe>(e).unwrap().step, Step::Filter(n));
            assert!(w.get::<GeneratedEnvironmentMapLight>(region).is_some(), "filter waits for the render world");
        }
        w.resource::<Filtered>().0.lock().unwrap().push(region);
        w.run_system_once(step).unwrap();
        assert_eq!(w.get::<Probe>(e).unwrap().step, Step::Idle, "filtered once: the filter leaves");
        assert!(w.get::<GeneratedEnvironmentMapLight>(region).is_none());
        assert!(w.resource::<Filtered>().0.lock().unwrap().is_empty());
    }

    /// Ready-made faces: 6 square images of the same size become the cube in their order; wrong sizes say why.
    #[test]
    fn faces_prontas_viram_o_cubo() {
        use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
        let face = |side: u32, c: [u8; 4]| Image::new_fill(Extent3d { width: side, height: side, depth_or_array_layers: 1 }, TextureDimension::D2, &c,
            TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::MAIN_WORLD);
        let colors = [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [255, 255, 255, 255], [0, 0, 0, 255], [255, 128, 0, 255]];
        let imgs: Vec<Image> = colors.iter().map(|c| face(16, *c)).collect();
        let list: Vec<(Option<&Image>, &str)> = imgs.iter().map(|i| (Some(i), "f.png")).collect();
        let (side, px) = cube_from(&list).unwrap();
        assert_eq!((side, px.len()), (16, 16 * 16 * 6));
        let at = |f: usize| pr::from_rgb9e5(px[f * 256 + 37]);
        assert!(at(0)[0] > 0.95 && at(0)[1] < 0.01, "+X red: {:?}", at(0));
        assert!(at(2)[2] > 0.95 && at(2)[0] < 0.01, "+Y blue");
        assert!((at(5)[1] - 0.2158).abs() < 0.01, "sRGB 128 -> linear 0.216: {:?}", at(5));
        let odd = face(32, [0; 4]);
        let mut bad = list.clone();
        bad[3] = (Some(&odd), "menor.png");
        assert!(cube_from(&bad).unwrap_err().contains("same size"));
        let rect = Image::new_fill(Extent3d { width: 16, height: 8, depth_or_array_layers: 1 }, TextureDimension::D2, &[0; 4], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::MAIN_WORLD);
        bad[3] = (Some(&rect), "torta.png");
        assert!(cube_from(&bad).unwrap_err().contains("square"));
    }
}
