//! Reflection probe (U5, `reflection_probe`, core/probe.rs): metal and glass inside the box reflect the place.
//!
//! - **Where it comes from:** the calculated file `probes/<scene>/<id>.probe` (Calculate, in the editor, or a `forja run`
//!   with `FORJA_BAKE_PROBES=<project folder>`); without a file, one capture when the scene starts. The capture is 6 cameras (one per
//!   face) children of the box, so the cube matches the box even when it is not a cube (Bevy samples the cube in the
//!   box's own space). The photos come back to the CPU (`ReadbackOnce`), turn into one RGB9E5 cube (4 bytes per pixel),
//!   and Bevy filters it on the GPU (`GeneratedEnvironmentMapLight`) into the reflection's blur levels.
//! - **Blend:** Bevy's light probe: boxes with a soft edge (`blend`) mix with their neighbors; outside every box, the
//!   camera's sky cube (envmap.rs).
//! - **LEVE:** after the capture the cameras leave and the filter is turned off: nothing runs per frame. With
//!   `update_every` the cameras stay (off) and turn on for one capture every N frames. Quality: medium and high; on low,
//!   no probe (as before).
//! - **Phones without binding arrays** (Bevy turns off per-pixel probes there): the camera takes the cube of the box
//!   it is in, else the sky (`camera_fallback`).
use crate::*;
use bevy::{
    asset::{AssetLoader, LoadContext, RenderAssetUsages, io::Reader},
    camera::{ClearColorConfig, Exposure, Hdr, RenderTarget},
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    light::{EnvironmentMapLight, GeneratedEnvironmentMapLight, LightProbe},
    render::{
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
    cams: Vec<(Entity, Handle<Image>)>,
    got: Vec<Option<Vec<u8>>>,
    step: Step,
    /// Frames since the last capture (update_every).
    since: u32,
    /// Write the file when this capture ends (Calculate).
    save: bool,
    started: Option<Instant>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step { Loading, Wait(u16), Draw(u8), Reading, Filter(u8), Idle }

/// The box of a probe: whose object (and itself, to tell an old box from the current one).
#[derive(Component)]
struct Region(Entity, Entity);
/// Frames a capture at the start waits for the scene to finish loading (models, images, terrain).
pub const WAIT: u16 = 30;
/// A face camera: whose probe and which face.
#[derive(Component)]
struct Face(Entity, usize);

/// Results for `forja run` and the editor: ms of CPU per capture (readback to cube) and how many captures.
#[derive(Resource, Default, Debug, Clone)]
pub struct Report { pub captures: u32, pub cpu_ms: f32, pub saved: Vec<String>, pub bytes: u64 }

pub fn plugin(app: &mut App) {
    app.init_resource::<Report>().init_asset_loader::<ProbeLoader>()
        .add_systems(PostUpdate, attach.before(TransformSystems::Propagate))
        .add_systems(PostUpdate, (step, camera_fallback).chain().after(TransformSystems::Propagate).run_if(any_with_component::<Probe>));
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
    let region = world.spawn((LightProbe { falloff: Vec3::splat(def.blend.clamp(0.0, 1.0)) }, t, Name::new("reflection_probe"))).id();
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
    let step = if file.is_some() { Step::Loading } else { Step::Wait(wait) };
    world.entity_mut(owner).insert(Probe { def, region, cube: None, file, cams: vec![], got: vec![], step, since: 0, save: rebake, started: None });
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
    let Some(mut p) = world.get_mut::<Probe>(owner) else { return Err("the object has no reflection probe (or the quality is low)".into()) };
    p.save = true;
    if matches!(p.step, Step::Idle | Step::Loading | Step::Wait(_)) { start(world, owner); }
    Ok(())
}

/// Turns on the 6 face cameras (creates them the first time).
fn start(world: &mut World, owner: Entity) {
    let Some(p) = world.get::<Probe>(owner) else { return };
    let (side, region, have) = (p.def.side(), p.region, !p.cams.is_empty());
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
            let cam = world.spawn((Camera3d::default(), Camera { order: -30, clear_color: ClearColorConfig::Custom(clear), ..default() },
                RenderTarget::from(img.clone()), Projection::Perspective(PerspectiveProjection { fov: std::f32::consts::FRAC_PI_2, aspect_ratio: 1.0, near: 0.02, far: 1000.0, ..default() }),
                Hdr, Tonemapping::None, DebandDither::Disabled, Msaa::Off, exposure, look, crate::view::ViewCam, Face(owner, i), ChildOf(region), Name::new("probe_face"))).id();
            if let Some(m) = main {
                if let Some(f) = world.get::<bevy::pbr::DistanceFog>(m).cloned() { world.entity_mut(cam).insert(f); }
                if let Some(a) = world.get::<bevy::pbr::AtmosphereSettings>(m).cloned() { world.entity_mut(cam).insert(a); }
            }
            world.entity_mut(cam).observe(got_face);
            cams.push((cam, img));
        }
        world.get_mut::<Probe>(owner).unwrap().cams = cams;
    }
    let cams: Vec<Entity> = world.get::<Probe>(owner).unwrap().cams.iter().map(|c| c.0).collect();
    for c in cams { if let Some(mut cam) = world.get_mut::<Camera>(c) { cam.is_active = true; } }
    let mut p = world.get_mut::<Probe>(owner).unwrap();
    p.got = vec![None; 6];
    p.step = Step::Draw(0);
    p.started = Some(Instant::now());
}

fn got_face(ev: On<ReadbackComplete>, faces: Query<&Face>, mut probes: Query<&mut Probe>) {
    let Ok(f) = faces.get(ev.entity) else { return };
    let Ok(mut p) = probes.get_mut(f.0) else { return };
    if p.step == Step::Reading && f.1 < p.got.len() { p.got[f.1] = Some(ev.data.clone()); }
}

/// Moves each probe forward: draw, read back, build the cube, filter, rest.
fn step(world: &mut World) {
    let list: Vec<Entity> = world.query_filtered::<Entity, With<Probe>>().iter(world).collect();
    // The editor only draws when something asks: while a capture is going, ask (stopped, nothing runs).
    if list.iter().any(|e| world.get::<Probe>(*e).is_some_and(|p| !matches!(p.step, Step::Idle))) && world.contains_resource::<Messages<bevy::window::RequestRedraw>>() {
        world.write_message(bevy::window::RequestRedraw);
    }
    for e in list {
        let Some(p) = world.get::<Probe>(e) else { continue };
        let (st, every, since) = (p.step, p.def.update_every, p.since);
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
            Step::Wait(0) => start(world, e),
            Step::Wait(n) => world.get_mut::<Probe>(e).unwrap().step = Step::Wait(n - 1),
            // The cameras drew one frame: ask for the photos (they still draw this frame, the copy comes after).
            Step::Draw(n) if n >= 1 => {
                let cams = world.get::<Probe>(e).unwrap().cams.clone();
                for (c, img) in cams { world.entity_mut(c).insert(ReadbackOnce::texture(img)); }
                world.get_mut::<Probe>(e).unwrap().step = Step::Reading;
            }
            Step::Draw(n) => world.get_mut::<Probe>(e).unwrap().step = Step::Draw(n + 1),
            Step::Reading => {
                let ready = world.get::<Probe>(e).unwrap().got.iter().all(Option::is_some);
                if ready { built(world, e); }
            }
            // Two frames are enough for Bevy's filter (it runs while the component is there); then it leaves.
            Step::Filter(n) if n >= 2 => {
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
    if px.len() != (side * side * 6) as usize { bevy::log::warn!("probe: photo with {} pixels, expected {}", px.len(), side * side * 6); return; }
    let bytes: Vec<u8> = px.iter().flat_map(|p| p.to_le_bytes()).collect();
    // Cameras: stay off for the next capture (update_every) or leave (nothing left per frame).
    if every > 0 { for (c, _) in &cams { if let Some(mut cam) = world.get_mut::<Camera>(*c) { cam.is_active = false; } } }
    else {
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
        say(world, format!("probe {id}: captures every {every} frames; each capture draws the scene 6 times ({side} px) and takes {ms:.1} ms of CPU to turn into the cube"));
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
        Some(env) => { world.entity_mut(cam.0).insert(env); }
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
        let e = w.spawn((Obj { def: def.clone() }, GlobalTransform::from_translation(Vec3::new(1.0, 2.0, 3.0)))).id();
        w.run_system_once(attach).unwrap();
        let region = w.get::<Probe>(e).expect("probe on medium").region;
        let t = w.get::<Transform>(region).unwrap();
        assert_eq!((t.translation, t.scale), (Vec3::new(1.0, 2.0, 3.0), Vec3::new(8.0, 3.0, 6.0)));
        assert_eq!(w.get::<LightProbe>(region).unwrap().falloff, Vec3::splat(0.5));
        assert!(matches!(w.get::<Probe>(e).unwrap().step, Step::Wait(WAIT)), "no file: waits for the scene, then captures");
        // Component removed: the probe and its box leave.
        let mut none = def.clone();
        none.components.reflection_probe = None;
        w.get_mut::<Obj>(e).unwrap().def = none;
        w.run_system_once(attach).unwrap();
        assert!(w.get::<Probe>(e).is_none() && w.get_entity(region).is_err());
        // Low: no probe at all.
        w.insert_resource(crate::visual::QualityLevel(Quality::Low));
        let e2 = w.spawn((Obj { def }, GlobalTransform::default())).id();
        w.run_system_once(attach).unwrap();
        assert!(w.get::<Probe>(e2).is_none());
    }
}
