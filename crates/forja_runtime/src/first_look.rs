//! The version of a shader that a kind of object needs is made when the object is born, not when a camera first sees it.
//!
//! Bevy makes that version (a pipeline) the first time a camera draws the kind. On a large map most kinds are behind the camera or
//! some blocks away when the scene opens, so they were made in the middle of the game: on a phone the object showed up late, and
//! where the frame waits for it (Mac, web) the game stopped for a moment. Here the engine asks for the version of every object that is
//! born, seen or not, for the picture and for the shadows: while the scene warms up (compiling.rs waits for it), or when a region
//! arrives, still far away.
//!
//! - Nothing is drawn for it. A map with 18,000 parts and 4,500 pairs of mesh and material has about 50 kinds: a list this short
//!   stays, and is asked for again only when the way the camera draws changes.
//! - Only for the main camera (order 0). Another one gets its versions when it sees each kind, as before.
//! - Not in the editor's scene, which opens faster without what is not on the screen.
use crate::{wgsl::ProjectMaterial, *};
use bevy::{asset::UntypedAssetId, camera::visibility::VisibilityRange, core_pipeline::core_3d::Opaque3d, light::NotShadowCaster,
    material::{MaterialProperties, key::{ErasedMaterialKey, ErasedMaterialPipelineKey, ErasedMeshPipelineKey}, AlphaMode},
    mesh::MeshVertexBufferLayoutRef, pbr::*, platform::collections::HashSet,
    render::{Extract, ExtractSchedule, Render, RenderApp, RenderSystems, camera::ExtractedCamera, erased_render_asset::ErasedRenderAssets, mesh::RenderMesh, render_asset::RenderAssets,
        render_phase::ViewBinnedRenderPhases, view::ExtractedView}};
use std::{any::TypeId, sync::Arc};

/// Frames that an object waits for its mesh and its material on the video card, before it is left for when a camera sees it.
const LONGEST: u16 = 600;

/// A mesh with a material, and what else of the object changes the version: baked light (and its fine reading), the soft change of
/// versions by distance, and no shadow.
type Pair = (AssetId<Mesh>, UntypedAssetId, [bool; 4]);
/// `mesh`: what the mesh and its baked light ask for, without what the material does (the shadows leave that out).
struct Kind { mesh: MeshPipelineKey, fine: bool, soft: bool, shade: bool, of: TypeId, points: MeshVertexBufferLayoutRef, look: Arc<MaterialProperties> }

/// What tells one kind from another: the mesh, the material, and the three of `Pair` that count.
type Known = (u64, u64, [bool; 3], TypeId, MeshVertexBufferLayoutRef, ErasedMaterialKey, std::mem::Discriminant<AlphaMode>);

#[derive(Resource, Default)]
struct Kinds {
    pairs: HashSet<Pair>, wait: Vec<(Pair, u16)>,
    known: HashSet<Known>, all: Vec<Kind>,
    /// How the main camera and its shadows draw, and how many of the kinds were already asked for.
    ways: Vec<(MeshPipelineKey, bool, usize)>,
}

pub fn plugin(app: &mut App) {
    // To measure: `FORJA_X_FIRST_LOOK=0`.
    if std::env::var("FORJA_X_FIRST_LOOK").is_ok_and(|v| v == "0") { return; }
    let Some(r) = app.get_sub_app_mut(RenderApp) else { return };
    r.init_resource::<Kinds>().add_systems(ExtractSchedule, born)
        // The ones that are in the picture were asked for before (Specialize), so they come first.
        .add_systems(Render, ask.in_set(RenderSystems::PhaseSort));
}

type Thing = (&'static Mesh3d, AnyOf<(&'static MeshMaterial3d<StandardMaterial>, &'static MeshMaterial3d<ProjectMaterial>)>, Option<&'static Lightmap>, Option<&'static VisibilityRange>, Has<NotShadowCaster>);
/// The objects that are new or changed in this frame: Bevy already makes this list, so nothing looks at every object again.
type New<'w, 's, M> = Extract<'w, 's, Option<Res<'static, EntitiesNeedingSpecialization<M>>>>;

fn born(mut kinds: ResMut<Kinds>, plain: New<StandardMaterial>, own: New<ProjectMaterial>, things: Extract<Query<Thing>>, edit: Extract<Option<Res<EditMode>>>) {
    if edit.is_some() { return; }
    let new = plain.iter().flat_map(|l| &l.changed).chain(own.iter().flat_map(|l| &l.changed));
    for (mesh, material, baked, range, no_shade) in new.filter_map(|e| things.get(*e).ok()) {
        let material = match material { (Some(m), _) => m.id().untyped(), (_, Some(m)) => m.id().untyped(), _ => continue };
        let pair = (mesh.id(), material, [baked.is_some(), baked.is_some_and(|l| l.bicubic_sampling), range.is_some_and(|r| !r.is_abrupt()), !no_shade]);
        if kinds.pairs.insert(pair) { kinds.wait.push((pair, 0)); }
    }
}

type Views = QueryState<(&'static ExtractedView, &'static ExtractedCamera)>;
/// How the main camera draws now, and how each kind of shadow does (true).
fn ways(world: &World, views: &mut Views) -> Vec<(MeshPipelineKey, bool)> {
    let mut all = vec![];
    let views: Vec<_> = views.iter(world).filter(|(_, c)| c.order == 0).map(|(v, _)| v.retained_view_entity).collect();
    let (Some(keys), Some(phases)) = (world.get_resource::<ViewKeyCache>(), world.get_resource::<ViewBinnedRenderPhases<Opaque3d>>()) else { return all };
    for k in views.iter().filter(|v| phases.contains_key(*v)).filter_map(|v| keys.get(v)) { if !all.contains(&(*k, false)) { all.push((*k, false)); } }
    if all.is_empty() { return all; }
    for k in world.get_resource::<LightKeyCache>().into_iter().flat_map(|l| l.values()) { if !all.contains(&(*k, true)) { all.push((*k, true)); } }
    all
}

fn ask(world: &mut World, views: &mut Views) {
    let mut kinds = std::mem::take(&mut *world.resource_mut::<Kinds>());
    if !kinds.wait.is_empty() { sort(world, &mut kinds); }
    if !kinds.all.is_empty() {
        let was = std::mem::take(&mut kinds.ways);
        for (way, shade) in ways(world, views) {
            // A way that is here for the first time waits a frame: a change of quality passes by one that lasts a single frame.
            let from = was.iter().find(|w| (w.0, w.1) == (way, shade)).map(|w| w.2);
            if let Some(from) = from { for k in &kinds.all[from..] { make(world, k, way, shade); } }
            kinds.ways.push((way, shade, if from.is_some() { kinds.all.len() } else { 0 }));
        }
    }
    *world.resource_mut::<Kinds>() = kinds;
}

/// The pairs whose mesh and material are on the video card become kinds.
fn sort(world: &World, kinds: &mut Kinds) {
    let (Some(meshes), Some(looks)) = (world.get_resource::<RenderAssets<RenderMesh>>(), world.get_resource::<ErasedRenderAssets<PreparedMaterial>>()) else { return };
    let Kinds { pairs, wait, known, all, .. } = kinds;
    wait.retain_mut(|((mesh, look, [baked, fine, soft, shade]), frames)| {
        let (Some(m), Some(l)) = (meshes.get(*mesh), looks.get(*look)) else { *frames += 1; return *frames < LONGEST };
        let l = &l.properties;
        let mut bits = MeshPipelineKey::from_bits_retain(m.key_bits.bits());
        if *baked { bits |= MeshPipelineKey::LIGHTMAPPED; }
        let shade = *shade && l.shadows_enabled;
        let see = std::mem::discriminant(&l.alpha_mode);
        if known.insert((bits.bits(), l.mesh_pipeline_key_bits.downcast::<MeshPipelineKey>().bits(), [*fine, *soft, shade], look.type_id(), m.layout.clone(), l.material_key.clone(), see)) {
            all.push(Kind { mesh: bits, fine: *fine, soft: *soft, shade, of: look.type_id(), points: m.layout.clone(), look: l.clone() });
        }
        false
    });
    // Only the ones that wait are remembered: a game that makes meshes all the time does not fill the memory.
    if wait.is_empty() { *pairs = default(); *wait = vec![]; }
}

/// The same key that Bevy makes for an object that a camera sees (`specialize_material_meshes`) or that casts a shadow (`specialize_shadows`).
fn make(world: &mut World, k: &Kind, way: MeshPipelineKey, shade: bool) {
    let l = &k.look;
    let mut key = way | k.mesh;
    let made = if shade {
        let Some(f) = l.prepass_specialize.filter(|_| k.shade) else { return };
        if matches!(l.alpha_mode, AlphaMode::Mask(_) | AlphaMode::Blend | AlphaMode::Premultiplied | AlphaMode::Add | AlphaMode::AlphaToCoverage) { key |= MeshPipelineKey::MAY_DISCARD; }
        if l.get_shader(PrepassVertexShader).is_some() || l.get_shader(PrepassFragmentShader).is_some() { key |= MeshPipelineKey::PREPASS_READS_MATERIAL; }
        f(world, &full(k, key), &k.points, l)
    } else {
        let Some(f) = l.base_specialize else { return };
        key |= l.mesh_pipeline_key_bits.downcast::<MeshPipelineKey>() | alpha_mode_pipeline_key(l.alpha_mode, &Msaa::from_samples(way.msaa_samples()));
        if k.fine { key |= MeshPipelineKey::LIGHTMAP_BICUBIC_SAMPLING; }
        if k.soft { key |= MeshPipelineKey::VISIBILITY_RANGE_DITHER; }
        f(world, full(k, key), &k.points, l)
    };
    // Bevy says the same error when a camera sees the object.
    if let Err(e) = made { debug!("{e}"); }
}
fn full(k: &Kind, key: MeshPipelineKey) -> ErasedMaterialPipelineKey {
    ErasedMaterialPipelineKey { type_id: k.of, mesh_key: ErasedMeshPipelineKey::new(key), material_key: k.look.material_key.clone() }
}
