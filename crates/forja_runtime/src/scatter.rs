//! Copies of an object spread over an area (component `scatter`): grass, stones, trees, debris. `core::scatter` says where each
//! one goes; here they come down on the ground and become something cheap to draw:
//!
//! - **Small shape** (up to `SMALL` points): the copies of each piece of the area become one mesh. 5000 tufts of grass are some
//!   tens of draws, not 5000 objects.
//! - **Big shape** (a tree): each copy is an object of its own with the same mesh and material, which the graphics card draws in
//!   one go.
//! - **Far away there are fewer**: the copies are in groups, and each group ends at its own distance (`fade`). Only the pieces that
//!   are ending mix with what is behind them; the near ones draw like any solid object.
//!
//! The object itself is not drawn: its meshes (`Source`) are only the model. The copies follow its material, its shader and its
//! shadow without being made again; another mesh, another place in the editor or another ground makes them again.
//! A scene without `scatter` runs nothing of this.
use crate::{core::scatter as sc, render_layers as layers, terrain::Made, wgsl::ProjectMaterial, *};
use bevy::{
    asset::RenderAssetUsages,
    camera::{primitives::{Aabb, MeshAabb}, visibility::{NoAutoAabb, VisibilityRange, VisibilitySystems}},
    light::NotShadowCaster,
    math::{Affine3A, Mat3A, Vec3A},
    mesh::{AttributeQuantization, Indices, MeshAttributeCompressionFlags as Packed, MeshCompressionArgs, MeshVertexAttribute, PrimitiveTopology, VertexAttributeValues as Values, VertexFormat},
    platform::time::Instant,
    world_serialization::WorldInstanceReady,
};
use std::collections::{BTreeMap, HashSet};

/// Up to this many points, the copies of a piece become one mesh. Above it, repeating the points costs more memory than one
/// object for each copy.
const SMALL: usize = 256;
/// With `vary_color`, a big shape has this many versions of its mesh, each one with a color, and the first is the mesh itself.
const TINTS: usize = 4;
/// The last stretch of each group's distance, where it fades out: this part of the whole `distance`.
const FADE: f32 = 0.1;
/// Points on the screen at once from which the Console warns: a phone does not draw this in time.
const HEAVY: f32 = 500_000.0;

/// The object's `scatter` and what came out of it.
#[derive(Component)]
pub struct Field {
    def: sc::Scatter,
    mask: Option<Handle<Image>>,
    /// The copies have to be made (again), but not before `next` (seconds since the program opened).
    dirty: bool,
    next: f64,
    /// Where the object was when they were made.
    at: Affine3A,
    /// The ground under them: what it looked like, the last time something still moved in the scene, and when to look again.
    ground: u64,
    version: u32,
    look: f64,
    /// Wait between two changes of the ground while the game runs: each one doubles it.
    pause: f64,
    /// How long the last time took, in seconds.
    took: f64,
    /// The meshes they came from, and whether the shader of each one moves the points.
    from: Vec<(Entity, AssetId<Mesh>, bool)>,
    /// Where they are now, and the ones of before until the new ones are on the graphics card.
    now: Option<Entity>,
    old: Option<Entity>,
}
/// Holds the copies of an object. Who walks over the meshes of an object stops here.
#[derive(Component)]
pub(crate) struct Copies;
/// A mesh of the object `.0` that is only the model of the copies.
#[derive(Component)]
struct Source(Entity);
/// A piece or a copy that looks like this mesh of the object.
#[derive(Component)]
struct Like(Entity);
/// Where a piece starts to fade and where it ends, in meters from the camera, and whether every camera is before that.
#[derive(Component)]
struct End { start: f32, end: f32, near: bool }

/// In a mesh of many copies whose shader moves the points: where the copy is in the piece and its size, and its turn.
pub(crate) const PLACE: MeshVertexAttribute = MeshVertexAttribute::new("Forja_Place", 0x466f_726a_0001, VertexFormat::Float32x4);
pub(crate) const TURN: MeshVertexAttribute = MeshVertexAttribute::new("Forja_Turn", 0x466f_726a_0002, VertexFormat::Snorm16x4);

pub fn plugin(app: &mut App) {
    app.add_observer(|ev: On<WorldInstanceReady>, mut q: Query<&mut Field>| { if let Ok(mut f) = q.get_mut(ev.entity) { f.dirty = true; } })
        .add_systems(PostUpdate, (painted, tend, fade).chain().run_if(any_with_component::<Field>)
            .after(TransformSystems::Propagate).after(nav::notice).before(VisibilitySystems::VisibilityPropagate).before(VisibilitySystems::CalculateBounds));
}

/// The masks of the scene and the models of the copies, asked for before it is put together.
pub fn preload(world: &mut World, all: &[core::Components]) -> Vec<(String, UntypedHandle)> {
    for c in all { keep(world, c); }
    let masks: Vec<String> = all.iter().flat_map(|c| sc::files(c).cloned()).collect();
    let server = world.resource::<AssetServer>();
    masks.into_iter().filter(|m| !m.is_empty()).map(|m| { let h = crate::terrain::cpu(server, &m).untyped(); (m, h) }).collect()
}

/// The copies of a small mesh, and the versions of a big one, are new meshes, made out of the whole one. A model only keeps its
/// points in common memory.
fn keep(world: &mut World, c: &core::Components) {
    if let (Some(s), Some(m)) = (&c.scatter, &c.model) { crate::thrift::keep_whole(world, &m.path, if s.vary_color.is_some() { usize::MAX } else { SMALL }); }
}

pub fn attach(world: &mut World, e: Entity, s: &sc::Scatter) {
    if let Some(c) = world.get::<Obj>(e).map(|o| o.def.components.clone()) { keep(world, &c); }
    let mask = s.mask_image.as_ref().filter(|m| !m.is_empty()).and_then(|m| Some(crate::terrain::cpu(world.get_resource::<AssetServer>()?, m)));
    if let Some(mut f) = world.get_mut::<Field>(e) {
        (f.def, f.mask, f.dirty, f.next) = (s.clone(), mask, true, 0.0);
        return;
    }
    world.entity_mut(e).insert(Field {
        def: s.clone(), mask, dirty: true, next: 0.0, at: Affine3A::IDENTITY, ground: 0, version: 0, look: 0.0, pause: 0.5, took: 0.0, from: vec![], now: None, old: None,
    });
}
/// Takes the copies away; the object shows again.
pub fn detach(world: &mut World, e: Entity) {
    let Some(f) = world.entity_mut(e).take::<Field>() else { return };
    for k in [f.now, f.old].into_iter().flatten() { drop_copies(world, k); }
    for (x, ..) in f.from { if let Ok(mut w) = world.get_entity_mut(x) { w.remove::<(Source, VisibilityRange, crate::auto_lod::Exact)>(); } }
}
fn drop_copies(world: &mut World, holder: Entity) { if let Ok(w) = world.get_entity_mut(holder) { w.despawn(); } }

/// The meshes of the object and of its model. Not the ones of other objects of the scene, nor what the engine made.
fn sources(world: &World, e: Entity) -> Vec<Entity> {
    let (mut out, mut todo) = (vec![], vec![e]);
    while let Some(x) = todo.pop() {
        if world.get::<Mesh3d>(x).is_some() { out.push(x); }
        todo.extend(world.get::<Children>(x).into_iter().flatten().filter(|k| world.get::<Obj>(**k).is_none() && world.get::<Made>(**k).is_none()));
    }
    out.sort();
    out
}
fn mesh_of(world: &World, x: Entity) -> Option<(Entity, AssetId<Mesh>, bool)> { Some((x, whole(world, x)?.id(), crate::wgsl::moves(world, x))) }
/// The mesh of an object, not the light version that it may show from far away (auto_lod.rs).
fn whole(world: &World, x: Entity) -> Option<&Handle<Mesh>> { world.get::<Mesh3d>(x).map(|m| crate::auto_lod::whole(m, world.get(x))) }

/// The image of the mask was saved again: the copies follow it.
fn painted(mut ev: MessageReader<AssetEvent<Image>>, mut all: Query<&mut Field>) {
    let new: Vec<AssetId<Image>> = ev.read().filter_map(|e| if let AssetEvent::Modified { id } = e { Some(*id) } else { None }).collect();
    if new.is_empty() { return; }
    for mut f in &mut all { if f.mask.as_ref().is_some_and(|m| new.contains(&m.id())) { (f.dirty, f.next) = (true, 0.0); } }
}

/// Keeps the copies of each object up to date. Most of the time there is nothing to do.
fn tend(world: &mut World) {
    let time = world.get_resource::<Time<Real>>().map_or(0.0, |t| t.elapsed_secs_f64());
    let edit = world.contains_resource::<EditMode>();
    // Nothing is on the screen yet, and the colliders of the models are still arriving: no wait, so that the copies are already
    // in their final place when the scene shows.
    let opening = !edit && world.get_resource::<Flow>().is_some_and(|f| !matches!(f, Flow::Running));
    let version = world.get_resource::<nav::Ground>().map_or(0, |g| g.version());
    // Another material or another mesh on the model of the copies.
    type Look = Or<(Changed<Mesh3d>, Changed<MeshMaterial3d<StandardMaterial>>, Changed<MeshMaterial3d<ProjectMaterial>>)>;
    let changed: Vec<(Entity, Entity)> = world.query_filtered::<(Entity, &Source), Look>().iter(world).map(|(x, s)| (x, s.0)).collect();
    for (x, owner) in changed {
        let now = mesh_of(world, x);
        let Some(mut f) = world.get_mut::<Field>(owner) else { continue };
        if f.from.iter().any(|s| Some(*s) == now) { dress_all(world, x); } else { (f.dirty, f.next) = (true, 0.0); }
    }
    let mut waiting = false;
    for e in world.query_filtered::<Entity, With<Field>>().iter(world).collect::<Vec<_>>() {
        let at = world.get::<GlobalTransform>(e).map_or(Affine3A::IDENTITY, |g| g.affine());
        let Some(mut f) = world.get_mut::<Field>(e) else { continue };
        let old = f.old.take();
        // In the editor the copies go to the new place when the object stops; on the way they go along with it.
        if edit && f.now.is_some() && !f.at.abs_diff_eq(at, 1e-4) { (f.dirty, f.at, f.next) = (true, at, time + (f.took * 4.0).max(0.15)); }
        let look = f.def.on_ground && f.now.is_some() && !f.dirty && f.version != version && (opening || time >= f.look);
        if let Some(old) = old { drop_copies(world, old); }
        if look {
            let mark = mark(world, e, at, edit);
            let mut f = world.get_mut::<Field>(e).unwrap();
            (f.version, f.look) = (version, time + 0.5);
            if mark != f.ground {
                f.dirty = true;
                f.next = if opening { 0.0 } else { time + if edit { (f.took * 4.0).max(0.15) } else { f.pause } };
                if !opening { f.pause = (f.pause * 2.0).min(30.0); }
            }
        }
        let Some((dirty, next, on_ground)) = world.get::<Field>(e).map(|f| (f.dirty, f.next, f.def.on_ground)) else { continue };
        if !dirty { continue; }
        if time < next { waiting = true; continue; }
        if !ready(world, e) { continue; }
        let start = Instant::now();
        let mark = if on_ground { mark(world, e, at, edit) } else { 0 };
        make(world, e);
        let mut f = world.get_mut::<Field>(e).unwrap();
        (f.dirty, f.at, f.ground, f.version, f.look, f.took) = (false, at, mark, version, time + 0.5, start.elapsed().as_secs_f64());
    }
    // The editor only draws when something asks for it.
    if waiting && world.contains_resource::<Messages<bevy::window::RequestRedraw>>() { world.write_message(bevy::window::RequestRedraw); }
}

/// Did everything the copies are made of arrive: the model, its shader, the mask and the ground?
fn ready(world: &mut World, e: Entity) -> bool {
    let Some((on_ground, mask)) = world.get::<Field>(e).map(|f| (f.def.on_ground, f.mask.clone())) else { return false };
    if on_ground && crate::terrain::waiting(world) { return false; }
    if let Some(h) = &mask && let Some(server) = world.get_resource::<AssetServer>() && !crate::settled(server, h.id()) { return false; }
    let s = sources(world, e);
    !s.is_empty() && s.iter().all(|x| crate::wgsl::dressed(world, e, *x) && !whole(world, *x).is_some_and(|m| crate::thrift::coming_whole(world, m.id())))
}

/// The box the area takes in the world, with how far up and down the ground can be.
fn area(def: &sc::Scatter, at: Affine3A) -> (Vec3, Vec3) {
    let (_, turn, place) = at.to_scale_rotation_translation();
    let flat = level(turn);
    let half = (flat * Vec3::X * def.area[0] / 2.0).abs() + (flat * Vec3::Z * def.area[1] / 2.0).abs() + Vec3::Y * def.reach.max(0.0);
    (place - half, place + half)
}
/// Only the part of a turn that keeps things level (around Y).
fn level(q: Quat) -> Quat { if q.y * q.y + q.w * q.w < 1e-8 { Quat::IDENTITY } else { Quat::from_xyzw(0.0, q.y, 0.0, q.w).normalize() } }

/// The object of the scene a body belongs to has this tag?
fn tagged(world: &World, x: Entity, tag: &str) -> bool {
    std::iter::successors(Some(x), |x| world.get::<ChildOf>(*x).map(|c| c.parent())).find_map(|x| world.get::<Obj>(x)).is_some_and(|o| o.def.tags.iter().any(|t| t == tag))
}
/// What the ground under the area looks like. The game only looks at what holds the copies: things that come and go on top of
/// it do not make them again.
fn mark(world: &World, e: Entity, at: Affine3A, edit: bool) -> u64 {
    let (Some(g), Some(f)) = (world.get_resource::<nav::Ground>(), world.get::<Field>(e)) else { return 0 };
    let (min, max) = area(&f.def, at);
    let tag = f.def.ground_tag.as_deref().map(|t| move |x: Entity| tagged(world, x, t));
    g.mark(min, max, tag.as_ref().map(|f| f as &dyn Fn(Entity) -> bool), e, edit)
}

/// One mesh of the object, as the copies use it.
struct Part { from: Entity, mesh: Handle<Mesh>, /** From the mesh to the object, before its size. */ to: Affine3A, moves: bool }
/// Where a copy is, from the object's place and turn, and how much of `vary_color` it takes (0 to 1).
#[derive(Clone, Copy)]
struct Spot { at: Vec3, turn: Quat, size: f32, tint: f32 }

fn make(world: &mut World, e: Entity) {
    let Some(f) = world.get::<Field>(e) else { return };
    let (def, mask, before, sources_before) = (f.def.clone(), f.mask.clone(), f.now, f.from.clone());
    let name = world.get::<Obj>(e).map(|o| o.def.id.clone()).unwrap_or_default();
    let object = world.get::<GlobalTransform>(e).map_or(Affine3A::IDENTITY, |g| g.affine());
    let (size, turn, place) = object.to_scale_rotation_translation();
    let rigid = Affine3A::from_rotation_translation(turn, place);
    let mask = mask.and_then(|h| {
        let r = world.get_resource::<Assets<Image>>().and_then(|a| a.get(&h)).and_then(|i| crate::terrain::relief(i, false));
        if r.is_none() { crate::wgsl::say(world, format!("'{name}': the mask image '{}' of scatter didn't load or has a format that can't be read; the copies cover the whole area", def.mask_image.as_deref().unwrap_or_default())); }
        r
    });
    let shown = size.abs().min_element() > 1e-5;
    let found = sources(world, e);
    // Bones and blend shapes are worked out object by object, and the copies are not objects.
    let bends = |x: Entity| world.get::<bevy::mesh::skinning::SkinnedMesh>(x).is_some() || world.get::<bevy::mesh::morph::MeshMorphWeights>(x).is_some();
    let parts: Vec<Part> = found.iter().filter(|x| shown && !bends(**x)).filter_map(|x| {
        let (_, _, moves) = mesh_of(world, *x)?;
        let to = if *x == e { Affine3A::IDENTITY } else { object.inverse() * world.get::<GlobalTransform>(*x)?.affine() };
        Some(Part { from: *x, mesh: whole(world, *x)?.clone(), to, moves })
    }).collect();
    if shown && parts.len() < found.len() { crate::wgsl::say(world, format!("'{name}': scatter can't copy the parts of a model that have bones or blend shapes. Use a model without them")); }

    // A shape of the engine has its place in the middle, and rests on its base; a model rests on its own place.
    let shape = world.get::<Obj>(e).is_some_and(|o| o.def.components.model.is_none());
    let lift = if shape && def.on_ground { -lowest(world, &parts, turn, size) } else { 0.0 };
    let cells = put(world, e, &def, (turn, place), lift, mask.as_ref());

    // Without a graphics card (a run with no pictures) only the messages matter.
    let blind = world.get_resource::<crate::thrift::Blind>().is_some_and(|b| b.0);
    let holder = world.spawn((Made, Copies, Name::new("copies"), Transform::from_scale(if shown { size.recip() } else { Vec3::ONE }), GlobalTransform::from(rigid), Visibility::Inherited, ChildOf(e))).id();
    let ends = def.ends();
    // What multiplies the color of the copy that takes all of it.
    let vary = def.vary_color.as_deref().and_then(core::parse_color).map(|c| Color::srgb(c[0], c[1], c[2]).to_linear().to_vec3());
    let mut points = 0;
    for p in &parts {
        let mut new: Vec<Entity> = vec![];
        // Only its points are here (the file did not come again): each copy is an object, drawn with the mesh of the graphics card.
        let slim = world.get_resource::<crate::thrift::Slim>().is_some_and(|s| s.has(p.mesh.id()));
        let Some((body, count, bounds)) = world.resource::<Assets<Mesh>>().get(&p.mesh).map(|m| {
            let n = crate::thrift::count(world, p.mesh.id());
            (if n <= SMALL && !slim { Body::of(m) } else { None }, n, m.get_aabb())
        }) else { continue };
        points += count * cells.values().map(Vec::len).sum::<usize>();
        if blind { continue; }
        let versions = if body.is_none() { versions(world, &p.mesh, vary.filter(|_| !slim)) } else { vec![] };
        for (&(cell, group), list) in &cells {
            // A piece is measured from one point, so all its parts end together.
            let center = middle(&cells, cell);
            let end = if def.distance > 0.0 { Some((ends[group] - def.distance * FADE, ends[group])) } else { None };
            let mut draw = |world: &mut World, mesh: Handle<Mesh>, at: Transform, bounds: Option<Aabb>| {
                let mut w = world.spawn((Made, Like(p.from), Mesh3d(mesh), at, GlobalTransform::from(rigid * at.compute_affine()), Visibility::Inherited, ChildOf(holder)));
                if let Some(b) = bounds { w.insert((b, NoAutoAabb)); }
                if let Some((start, end)) = end { w.insert((End { start, end, near: false }, fading(start, end))); }
                new.push(w.id());
            };
            if let Some(b) = &body {
                let (mesh, bounds) = b.many(list, center, size, p.to, p.moves, vary);
                let h = world.resource_mut::<Assets<Mesh>>().add(mesh);
                draw(world, h, Transform::from_translation(center), Some(bounds));
            } else {
                for s in list {
                    let m = Affine3A::from_scale_rotation_translation(size * s.size, s.turn, s.at) * p.to;
                    let (scale, rotation, translation) = m.to_scale_rotation_translation();
                    draw(world, versions[(s.tint * versions.len() as f32) as usize].clone(), Transform { translation, rotation, scale }, bounds);
                }
            }
        }
        dress(world, p.from, &new);
    }
    // No shadow, or another render layer, on the object: the copies too.
    if world.get::<layers::Look>(e).is_some() { layers::refresh(world, e); }
    let points = points as f32 * seen(&def);
    if points > HEAVY {
        crate::wgsl::say(world, format!("'{name}': scatter puts about {:.1} million points on the screen at once, too much for a phone. Use fewer copies, a smaller distance or a simpler model", points / 1e6));
    }
    // A range that no camera is in: the model of the copies leaves the drawing and the shadow, whatever its visibility.
    let from: Vec<_> = found.iter().filter_map(|x| mesh_of(world, *x)).collect();
    for (x, ..) in sources_before.iter().filter(|s| !found.contains(&s.0)) { if let Ok(mut w) = world.get_entity_mut(*x) { w.remove::<(Source, VisibilityRange, crate::auto_lod::Exact)>(); } }
    for x in found { world.entity_mut(x).insert((Source(e), crate::auto_lod::Exact, VisibilityRange { start_margin: 0.0..0.0, end_margin: 0.0..0.0, use_aabb: false })); }
    let mut f = world.get_mut::<Field>(e).unwrap();
    (f.from, f.old, f.now) = (from, before, Some(holder));
}

/// How much of the copies can be on the screen at once. A camera inside a big area sees about a quarter of what is around it, up
/// to where each group ends; a small area, or copies that never end, can all be in front of it.
fn seen(def: &sc::Scatter) -> f32 {
    if def.distance <= 0.0 { return 1.0; }
    let around = def.ends().iter().map(|d| d * d).sum::<f32>() / sc::GROUPS as f32 * std::f32::consts::PI;
    (around / 4.0 / (def.area[0] * def.area[1]).max(0.01)).min(1.0)
}

type Cells = BTreeMap<((u32, u32), usize), Vec<Spot>>;
/// Every copy on the ground, by piece of the area and by group.
fn put(world: &World, e: Entity, def: &sc::Scatter, (turn, place): (Quat, Vec3), lift: f32, mask: Option<&core::terrain::Relief>) -> Cells {
    let (flat, side, back) = (level(turn), def.piece(), turn.inverse());
    let mut pieces: BTreeMap<(u32, u32), Vec<sc::Spot>> = BTreeMap::new();
    for s in def.spots(|u, v| mask.map_or(1.0, |m| m.at(u, v))) {
        pieces.entry((((s.x + def.area[0] / 2.0) / side) as u32, ((s.z + def.area[1] / 2.0) / side) as u32)).or_default().push(s);
    }
    let tag = def.ground_tag.as_deref().map(|t| move |x: Entity| tagged(world, x, t));
    let mut out = Cells::new();
    for (cell, list) in pieces {
        let at: Vec<Vec3> = list.iter().map(|s| place + flat * Vec3::new(s.x, 0.0, s.z)).collect();
        // The ground of this piece only: each copy looks at few things.
        let (min, max) = at.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(a, b), p| (a.min(*p), b.max(*p)));
        let up = Vec3::Y * def.reach.max(0.01);
        let ground = if def.on_ground { world.get_resource::<nav::Ground>().map(|g| g.area(min - up, max + up, tag.as_ref().map(|f| f as &dyn Fn(Entity) -> bool), e)) } else { None };
        for (s, p) in list.into_iter().zip(at) {
            let (p, faces) = if def.on_ground {
                let Some((y, n)) = ground.as_ref().and_then(|g| g.at(p + up, up.y * 2.0)) else { continue };
                if !sc::holds(n.into(), def.max_slope) { continue; }
                (Vec3::new(p.x, y, p.z), n)
            } else { (p, Vec3::Y) };
            let stands = if def.follow_slope { Quat::from_rotation_arc(Vec3::Y, faces.normalize_or(Vec3::Y)) } else { Quat::IDENTITY };
            let leans = Quat::from_axis_angle(Vec3::new(s.lean_to.cos(), 0.0, s.lean_to.sin()), s.lean);
            // It leans around its foot, which stays in its place on the ground.
            let p = p + stands * (leans * Vec3::Y * (lift * s.size) - Vec3::Y * def.sink);
            out.entry((cell, s.group)).or_default().push(Spot { at: back * (p - place), turn: back * stands * leans * Quat::from_rotation_y(s.turn) * turn, size: s.size, tint: s.tint });
        }
    }
    out
}
/// The middle of a piece, the same for all its groups.
fn middle(cells: &Cells, cell: (u32, u32)) -> Vec3 {
    let (sum, n) = cells.range((cell, 0)..=(cell, sc::GROUPS)).flat_map(|(_, l)| l).fold((Vec3::ZERO, 0.0), |(s, n), c| (s + c.at, n + 1.0));
    sum / f32::max(n, 1.0)
}
/// How far below the object's place its lowest point is, in meters (negative), as it is turned.
fn lowest(world: &World, parts: &[Part], turn: Quat, size: Vec3) -> f32 {
    let Some(meshes) = world.get_resource::<Assets<Mesh>>() else { return 0.0 };
    let low = parts.iter().filter_map(|p| {
        let Ok(Values::Float32x3(v)) = meshes.get(&p.mesh)?.try_attribute(Mesh::ATTRIBUTE_POSITION) else { return None };
        let m = Affine3A::from_scale_rotation_translation(size, turn, Vec3::ZERO) * p.to;
        v.iter().map(|v| m.transform_point3(Vec3::from(*v)).y).min_by(f32::total_cmp)
    }).min_by(f32::total_cmp);
    low.unwrap_or(0.0)
}

/// The colors of the points, with no more than 1 in each channel. None = a format that the engine does not read.
fn colors(v: &Values) -> Option<Vec<Vec4>> {
    Some(match v {
        Values::Float32x4(v) => v.iter().map(|c| Vec4::from(*c)).collect(),
        Values::Unorm8x4(v) => v.iter().map(|c| Vec4::from(c.map(|x| x as f32 / 255.0))).collect(),
        Values::Unorm16x4(v) => v.iter().map(|c| Vec4::from(c.map(|x| x as f32 / 65535.0))).collect(),
        _ => return None,
    })
}
/// These colors times `vary`, as much of it as `tint` says.
fn dyed(own: &[Vec4], vary: Vec3, tint: f32) -> impl Iterator<Item = [f32; 4]> {
    let by = Vec3::ONE.lerp(vary, tint).extend(1.0);
    own.iter().map(move |c| (*c * by).to_array())
}
/// The versions of a big mesh for `vary_color`: the points of each one are in memory, so they are few. Only the mesh itself without
/// `vary`.
fn versions(world: &mut World, mesh: &Handle<Mesh>, vary: Option<Vec3>) -> Vec<Handle<Mesh>> {
    let mut out = vec![mesh.clone()];
    let Some(vary) = vary else { return out };
    let mut all = world.resource_mut::<Assets<Mesh>>();
    let Some((m, own)) = all.get(mesh).and_then(|m| {
        let own = match m.try_attribute_option(Mesh::ATTRIBUTE_COLOR).ok()? { Some(v) => colors(v)?, None => vec![Vec4::ONE; m.try_attribute(Mesh::ATTRIBUTE_POSITION).ok()?.len()] };
        Some((m.clone(), own))
    }) else { return out };
    for k in 1..TINTS {
        let mut m = m.clone();
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, dyed(&own, vary, k as f32 / (TINTS - 1) as f32).collect::<Vec<_>>());
        let _ = m.quantize_colors(AttributeQuantization::Unorm8);
        // Only the graphics card needs it.
        m.asset_usage = RenderAssetUsages::RENDER_WORLD;
        out.push(all.add(m));
    }
    out
}

/// The numbers of a small mesh, to repeat for each copy.
struct Body { points: Vec<Vec3>, normals: Option<Vec<Vec3>>, tangents: Option<Vec<Vec4>>, rest: Vec<(MeshVertexAttribute, Values)>, triangles: Vec<[u32; 3]> }
impl Body {
    /// None = not made of triangles, already packed, or its points are no longer in memory.
    fn of(m: &Mesh) -> Option<Body> {
        if m.primitive_topology() != PrimitiveTopology::TriangleList { return None; }
        let mut b = Body { points: vec![], normals: None, tangents: None, rest: vec![], triangles: vec![] };
        for (a, v) in m.try_attributes().ok()? {
            match v {
                Values::Float32x3(v) if a.id == Mesh::ATTRIBUTE_POSITION.id => b.points = v.iter().map(|v| Vec3::from(*v)).collect(),
                Values::Float32x3(v) if a.id == Mesh::ATTRIBUTE_NORMAL.id => b.normals = Some(v.iter().map(|v| Vec3::from(*v)).collect()),
                Values::Float32x4(v) if a.id == Mesh::ATTRIBUTE_TANGENT.id => b.tangents = Some(v.iter().map(|v| Vec4::from(*v)).collect()),
                Values::Float32x2(_) if a.id == Mesh::ATTRIBUTE_UV_0.id || a.id == Mesh::ATTRIBUTE_UV_1.id => b.rest.push((*a, v.clone())),
                _ if a.id == Mesh::ATTRIBUTE_COLOR.id => { repeat(v, 1)?; b.rest.push((*a, v.clone())); }
                _ if [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL, Mesh::ATTRIBUTE_TANGENT, Mesh::ATTRIBUTE_UV_0, Mesh::ATTRIBUTE_UV_1].iter().any(|x| x.id == a.id) => return None,
                _ => {}
            }
        }
        if b.points.is_empty() { return None; }
        let i: Vec<u32> = match m.try_indices_option().ok()? { Some(i) => i.iter().map(|i| i as u32).collect(), None => (0..b.points.len() as u32).collect() };
        b.triangles = i.as_chunks::<3>().0.to_vec();
        Some(b)
    }

    /// One mesh with a copy at each place, around `center`, and the box it takes. With `moves`, the points stay in the space of
    /// the object and each one knows its copy: the shader puts it in place, so that each copy moves on its own. With `vary`, each
    /// copy has a color, which multiplies the one of the material.
    fn many(&self, list: &[Spot], center: Vec3, size: Vec3, to: Affine3A, moves: bool, vary: Option<Vec3>) -> (Mesh, Aabb) {
        let n = self.points.len();
        let mut points: Vec<[f32; 3]> = Vec::with_capacity(n * list.len());
        let mut normals: Vec<[f32; 3]> = Vec::with_capacity(if self.normals.is_some() { n * list.len() } else { 0 });
        let mut tangents: Vec<[f32; 4]> = Vec::with_capacity(if self.tangents.is_some() { n * list.len() } else { 0 });
        let mut index: Vec<u32> = Vec::with_capacity(self.triangles.len() * 3 * list.len());
        let (mut places, mut turns): (Vec<[f32; 4]>, Vec<[i16; 4]>) = (vec![], vec![]);
        let (mut min, mut max) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        // The same size on the three axes goes with the copy, and the shader sees the points of the object as they are.
        let even = (size - size.x).abs().max_element() < 1e-4 * size.x.abs() && size.x > 0.0;
        let own = if moves && !even { Affine3A::from_scale(size) * to } else { to };
        for (k, s) in list.iter().enumerate() {
            let at = s.at - center;
            let world = Affine3A::from_scale_rotation_translation(size * s.size, s.turn, at) * to;
            let put = if moves { own } else { world };
            for p in &self.points {
                let q = world.transform_point3(*p);
                (min, max) = (min.min(q), max.max(q));
                points.push(if moves { own.transform_point3(*p) } else { q }.to_array());
            }
            let faces = cofactor(put.matrix3);
            if let Some(v) = &self.normals { normals.extend(v.iter().map(|n| (faces * *n).normalize_or_zero().to_array())); }
            let mirrored = put.matrix3.determinant() < 0.0;
            if let Some(v) = &self.tangents { tangents.extend(v.iter().map(|t| Vec3::from(put.matrix3 * Vec3A::from(t.truncate())).normalize_or_zero().extend(if mirrored { -t.w } else { t.w }).to_array())); }
            let first = (k * n) as u32;
            index.extend(self.triangles.iter().flat_map(|&[a, b, c]| if mirrored { [a, c, b] } else { [a, b, c] }).map(|i| first + i));
            if moves {
                places.extend(std::iter::repeat_n(at.extend(s.size * if even { size.x } else { 1.0 }).to_array(), n));
                turns.extend(std::iter::repeat_n(s.turn.to_array().map(|v| (v.clamp(-1.0, 1.0) * 32767.0).round() as i16), n));
            }
        }
        let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points).with_inserted_indices(Indices::U32(index));
        if self.normals.is_some() { m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals); }
        if self.tangents.is_some() { m.insert_attribute(Mesh::ATTRIBUTE_TANGENT, tangents); }
        for (a, v) in &self.rest { if let Some(v) = repeat(v, list.len()) { m.insert_attribute(*a, v); } }
        let own = match self.rest.iter().find(|(a, _)| a.id == Mesh::ATTRIBUTE_COLOR.id) { Some((_, v)) => colors(v), None => Some(vec![Vec4::ONE; n]) };
        if let (Some(c), Some(own)) = (vary, own) { m.insert_attribute(Mesh::ATTRIBUTE_COLOR, list.iter().flat_map(|s| dyed(&own, c, s.tint)).collect::<Vec<_>>()); }
        // Packed, a point takes 20 bytes instead of 32. What cannot be packed stays as it is. The positions go whole: Bevy 0.20
        // forgets the box that unpacks them when a mesh goes only to the graphics card (`Mesh::take_gpu_data`), and it would
        // draw all the points in one place.
        let mut pack = MeshCompressionArgs::regular();
        pack.compress_attributes.remove(Packed::COMPRESS_POSITION);
        let _ = m.compress_mesh(&pack);
        if moves {
            m.insert_attribute(PLACE, Values::Float32x4(places));
            // To some millimeters. It is the place of the whole copy, so no point leaves the others.
            let _ = m.quantize_float32_attribute(PLACE, AttributeQuantization::Float16);
            m.insert_attribute(TURN, Values::Snorm16x4(turns));
        }
        (m, Aabb::from_min_max(min, max))
    }
}
/// Turns and stretches a normal as the surface turns and stretches.
fn cofactor(m: Mat3A) -> Mat3A { Mat3A::from_cols(m.y_axis.cross(m.z_axis), m.z_axis.cross(m.x_axis), m.x_axis.cross(m.y_axis)) * m.determinant().signum() }
/// The same values `n` times. None = a format that the engine does not repeat.
fn repeat(v: &Values, n: usize) -> Option<Values> {
    Some(match v {
        Values::Float32x2(v) => Values::Float32x2(v.repeat(n)),
        Values::Float32x3(v) => Values::Float32x3(v.repeat(n)),
        Values::Float32x4(v) => Values::Float32x4(v.repeat(n)),
        Values::Unorm8x4(v) => Values::Unorm8x4(v.repeat(n)),
        Values::Unorm16x4(v) => Values::Unorm16x4(v.repeat(n)),
        _ => return None,
    })
}

fn dress_all(world: &mut World, from: Entity) {
    let all: Vec<Entity> = world.query::<(Entity, &Like)>().iter(world).filter(|(_, l)| l.0 == from).map(|(e, _)| e).collect();
    dress(world, from, &all);
}
/// The copies get the material, the shader and the shadow of the mesh they look like.
fn dress(world: &mut World, from: Entity, to: &[Entity]) {
    let plain = world.get::<MeshMaterial3d<StandardMaterial>>(from).cloned();
    let file = world.get::<MeshMaterial3d<ProjectMaterial>>(from).cloned();
    // The object's own `cast_shadows` goes on by itself (render_layers.rs).
    let no_shadow = world.get::<NotShadowCaster>(from).is_some() && !world.get::<layers::NoCast>(from).is_some_and(|n| n.0);
    // On high quality there is a pass only for the depth, and only a material that can have holes fades there.
    if let Some(m) = &plain && crate::visual::device_quality(world) == core::Quality::High { crate::lod::mixes(world, &m.0); }
    for &x in to {
        crate::wgsl::same_reach(world, from, x);
        let mut w = world.entity_mut(x);
        match &plain { Some(m) => { w.insert(m.clone()); } None => { w.remove::<MeshMaterial3d<StandardMaterial>>(); } }
        match &file { Some(m) => { w.insert(m.clone()); } None => { w.remove::<MeshMaterial3d<ProjectMaterial>>(); } }
        if no_shadow { w.insert(NotShadowCaster); } else if !w.contains::<layers::NoCast>() { w.remove::<NotShadowCaster>(); }
    }
}

/// Fades from `start` to `end`, in meters from the camera.
fn fading(start: f32, end: f32) -> VisibilityRange { VisibilityRange { start_margin: 0.0..0.0, end_margin: start..end, use_aabb: false } }

type Ends<'a> = (&'a GlobalTransform, &'a mut End, &'a mut VisibilityRange, Option<&'a mut MeshMaterial3d<StandardMaterial>>, Option<&'a mut MeshMaterial3d<ProjectMaterial>>);
/// Mixing with the distance throws pixels away, and a phone then draws what is hidden behind them too. Only the pieces that are
/// ending pay for it: the others are as solid as any object.
fn fade(cams: Query<(&Camera, &GlobalTransform), With<Camera3d>>, mut all: Query<Ends>, quality: Option<Res<crate::visual::QualityLevel>>, mut mats: Option<ResMut<Assets<StandardMaterial>>>) {
    let eyes: Vec<Vec3> = cams.iter().filter(|c| c.0.is_active).map(|c| c.1.translation()).collect();
    // Quality changed to high while the game runs: the depth pass needs the materials that mix.
    if let (Some(q), Some(mats)) = (quality, &mut mats) && q.is_changed() && q.0 == core::Quality::High {
        let used: HashSet<AssetId<StandardMaterial>> = all.iter().filter_map(|x| x.3.map(|m| m.0.id())).collect();
        for id in used { crate::lod::mix(mats, id); }
    }
    if eyes.is_empty() { return; }
    for (at, mut e, mut range, plain, file) in &mut all {
        // First drawn fading: the shader that fades is ready before the first piece needs it.
        if e.is_added() { continue; }
        let p = at.translation();
        let far = eyes.iter().map(|c| c.distance_squared(p)).fold(0.0, f32::max);
        // Half a meter between going and coming back, so a still camera does not switch all the time.
        let limit = e.start - if e.near { 0.0 } else { 0.5 };
        let near = limit > 0.0 && far < limit * limit;
        if near == e.near { continue; }
        *range = if near { fading(e.end, e.end) } else { fading(e.start, e.end) };
        e.near = near;
        // Bevy only picks the shader again when the material changes.
        if let Some(mut m) = plain { m.set_changed(); }
        if let Some(mut m) = file { m.set_changed(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tuft() -> Body { Body::of(&Plane3d::default().mesh().size(1.0, 2.0).build()).unwrap() }

    /// Each copy of the merged mesh is where its place says, with the size and the turn, and the box holds all of them.
    #[test]
    fn many_copies_in_one_mesh() {
        let b = tuft();
        let list = [Spot { at: Vec3::new(4.0, 0.0, 0.0), turn: Quat::IDENTITY, size: 1.0, tint: 0.0 }, Spot { at: Vec3::new(-4.0, 1.0, 0.0), turn: Quat::from_rotation_y(std::f32::consts::FRAC_PI_2), size: 2.0, tint: 1.0 }];
        let (m, bounds) = b.many(&list, Vec3::ZERO, Vec3::ONE, Affine3A::IDENTITY, false, None);
        assert_eq!(m.count_vertices(), 8);
        // 1 x 2 m at 4 m, and 2 x 4 m turned (4 x 2) at -4 m.
        assert!(Vec3::from(bounds.min()).abs_diff_eq(Vec3::new(-6.0, 0.0, -1.0), 1e-4) && Vec3::from(bounds.max()).abs_diff_eq(Vec3::new(4.5, 1.0, 1.0), 1e-4), "{bounds:?}");
        assert!(matches!(m.indices(), Some(Indices::U16(i)) if i.len() == 12));
        assert!(m.attribute(PLACE).is_none() && m.attribute(Mesh::ATTRIBUTE_COLOR).is_none());
        // With a color to vary to: the first copy keeps its own, and the second takes all of it.
        let (m, _) = b.many(&list, Vec3::ZERO, Vec3::ONE, Affine3A::IDENTITY, false, Some(Vec3::new(1.0, 0.5, 0.0)));
        let Some(Values::Unorm8x4(c)) = m.attribute(Mesh::ATTRIBUTE_COLOR) else { panic!("no color") };
        assert_eq!((c.len(), c[0], c[7]), (8, [255; 4], [255, 128, 0, 255]));
    }

    /// A big shape is not repeated: it has some versions, from its own color to the whole of `vary_color`.
    #[test]
    fn a_big_shape_has_versions() {
        let mut w = World::new();
        w.init_resource::<Assets<Mesh>>();
        let painted = Cuboid::from_length(1.0).mesh().build().with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.5, 1.0, 1.0, 1.0]; 24]);
        let h = w.resource_mut::<Assets<Mesh>>().add(painted);
        assert_eq!(versions(&mut w, &h, None), std::slice::from_ref(&h));
        let all = versions(&mut w, &h, Some(Vec3::new(1.0, 0.0, 1.0)));
        assert!(all.len() == TINTS && all[0] == h);
        let first = |h: &Handle<Mesh>| { let Some(Values::Unorm8x4(c)) = w.resource::<Assets<Mesh>>().get(h).unwrap().attribute(Mesh::ATTRIBUTE_COLOR) else { panic!("no color") }; c[0] };
        assert_eq!((first(&all[1]), first(&all[3])), ([128, 170, 255, 255], [128, 0, 255, 255]));
    }

    /// With a shader that moves the points, they stay as in the object and each one carries its copy; the box is the same.
    #[test]
    fn copies_that_move_know_their_place() {
        let b = tuft();
        let list = [Spot { at: Vec3::new(3.0, 1.0, 2.0), turn: Quat::from_rotation_y(1.0), size: 0.5, tint: 0.0 }];
        let center = Vec3::new(1.0, 1.0, 1.0);
        let (still, a) = b.many(&list, center, Vec3::splat(2.0), Affine3A::IDENTITY, false, None);
        let (moves, c) = b.many(&list, center, Vec3::splat(2.0), Affine3A::IDENTITY, true, None);
        assert_eq!((a.center, a.half_extents), (c.center, c.half_extents));
        let Some(Values::Float16x4(p)) = moves.attribute(PLACE) else { panic!("no place") };
        let p: Vec<[f32; 4]> = p.iter().map(|p| p.map(|v| v.to_f32())).collect();
        assert_eq!(p[0], [2.0, 0.0, 1.0, 1.0], "half of an object of size 2");
        let Some(Values::Snorm16x4(q)) = moves.attribute(TURN) else { panic!("no turn") };
        // What the shader does with them puts every point where the other mesh has it.
        let q = Quat::from_array(q[0].map(|v| v as f32 / 32767.0)).normalize();
        let at = |m: &Mesh, i: usize| { let Some(Values::Float32x3(v)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!("no points") }; Vec3::from(v[i]) };
        for (i, p) in p.iter().enumerate().take(4) {
            let (want, got) = (at(&still, i), Vec3::new(p[0], p[1], p[2]) + q * (at(&moves, i) * p[3]));
            assert!(want.abs_diff_eq(got, 1e-3), "point {i}: {want} and {got}");
        }
    }

    /// What unpacks the mesh goes with it to the graphics card. Without the box, all the points are drawn in one place and the
    /// copies disappear, with no error anywhere.
    #[test]
    fn the_card_gets_what_unpacks_them() {
        for moves in [false, true] {
            let one = [Spot { at: Vec3::X, turn: Quat::IDENTITY, size: 1.0, tint: 0.0 }];
            let sent = tuft().many(&one, Vec3::ZERO, Vec3::ONE, Affine3A::IDENTITY, moves, None).0.take_gpu_data().unwrap();
            assert!(sent.final_aabb.is_some() && sent.final_uv_ranges[0].is_some());
            assert!(matches!(sent.attribute(Mesh::ATTRIBUTE_NORMAL), Some(Values::Snorm16x2(_))), "packed");
        }
    }

    /// A model with a mirrored part keeps its faces outwards.
    #[test]
    fn a_mirrored_part_faces_the_same_side() {
        let b = tuft();
        let one = [Spot { at: Vec3::ZERO, turn: Quat::IDENTITY, size: 1.0, tint: 0.0 }];
        let mirror = Affine3A::from_scale(Vec3::new(-1.0, 1.0, 1.0));
        let face = |m: &Mesh| { let Some(Indices::U16(i)) = m.indices() else { panic!() }; [i[0], i[1], i[2]] };
        let (a, _) = b.many(&one, Vec3::ZERO, Vec3::ONE, Affine3A::IDENTITY, false, None);
        let (c, _) = b.many(&one, Vec3::ZERO, Vec3::ONE, mirror, false, None);
        let ([a0, a1, a2], [c0, c1, c2]) = (face(&a), face(&c));
        assert_eq!((a0, a1, a2), (c0, c2, c1), "the triangle goes round the other way");
        assert!((cofactor(mirror.matrix3) * Vec3::Y).abs_diff_eq(Vec3::Y, 1e-5), "up stays up");
    }

    /// In the editor the copies go along with the object, and when it stops they come down on the ground of the new place. The old
    /// ones stay until the new ones are there.
    #[test]
    fn moved_in_the_editor_they_find_the_ground_again() {
        let mut w = World::new();
        w.insert_resource(EditMode);
        w.init_resource::<nav::Ground>();
        w.init_resource::<Time<Real>>();
        w.init_resource::<Assets<Mesh>>();
        let mesh = w.resource_mut::<Assets<Mesh>>().add(Cuboid::from_length(0.5));
        // The ground is at 0 and, from X 5 on, at 2.
        for (x, y) in [(-5.0, 0.0), (15.0, 2.0)] { w.spawn((Collider::cuboid(20.0, 1.0, 20.0), RigidBody::Static, GlobalTransform::from_xyz(x, y - 0.5, 0.0))); }
        let e = w.spawn((Mesh3d(mesh), GlobalTransform::IDENTITY)).id();
        attach(&mut w, e, &sc::Scatter { count: 20, area: [4.0, 4.0], tilt: 0.0, distance: 0.0, ..Default::default() });
        let steps = [w.register_system(nav::notice), w.register_system(tend)];
        // How many sets of copies there are, and the height of the newest.
        let pass = |w: &mut World, seconds: f32| {
            w.resource_mut::<Time<Real>>().advance_by(std::time::Duration::from_secs_f32(seconds));
            for s in steps { w.run_system(s).unwrap(); }
            let now = w.get::<Field>(e).unwrap().now;
            let y = w.query_filtered::<(&GlobalTransform, &ChildOf), With<Like>>().iter(w).filter(|(_, c)| Some(c.parent()) == now).map(|(t, _)| t.translation().y).next().unwrap();
            (w.query_filtered::<(), With<Copies>>().iter(w).count(), y)
        };
        let (sets, y) = pass(&mut w, 0.0);
        assert!(sets == 1 && y.abs() < 1e-3, "{sets} sets at {y}");
        w.entity_mut(e).insert(GlobalTransform::from_xyz(10.0, 0.0, 0.0));
        let (sets, y) = pass(&mut w, 0.01);
        assert!(sets == 1 && y.abs() < 1e-3, "still moving: {sets} sets at {y}");
        let (sets, y) = pass(&mut w, 1.0);
        assert!(sets == 2 && (y - 2.0).abs() < 1e-3, "{sets} sets at {y}");
        assert_eq!(pass(&mut w, 0.01).0, 1, "the old ones left");
        // Another ground below it, and then the component goes away: the object is back, with nothing left behind.
        w.spawn((Collider::cuboid(20.0, 1.0, 20.0), RigidBody::Static, GlobalTransform::from_xyz(15.0, 2.5, 0.0)));
        pass(&mut w, 1.0);
        let (_, y) = pass(&mut w, 1.0);
        assert!((y - 3.0).abs() < 1e-3, "{y}");
        assert!(w.get::<VisibilityRange>(e).is_some());
        detach(&mut w, e);
        assert!(w.query_filtered::<(), Or<(With<Copies>, With<Like>)>>().iter(&w).next().is_none() && w.get::<VisibilityRange>(e).is_none());
    }

    /// What the warning for phones counts: everything in a small area, a quarter of the circle around the camera in a big one.
    #[test]
    fn a_camera_does_not_see_them_all() {
        let s = |side: f32, distance: f32| seen(&sc::Scatter { area: [side, side], distance, ..Default::default() });
        assert!(s(10.0, 60.0) == 1.0 && s(500.0, 0.0) == 1.0);
        // The groups end at 40, 60, 80 and 100 m: on average, the copies of a circle of 73.5 m.
        assert!((s(500.0, 100.0) - 0.017).abs() < 0.001, "{}", s(500.0, 100.0));
    }

    #[test]
    fn only_the_level_part_of_a_turn() {
        let q = Quat::from_rotation_y(0.7) * Quat::from_rotation_x(0.4);
        assert!(level(q).abs_diff_eq(Quat::from_rotation_y(0.7), 1e-4) && level(Quat::from_rotation_x(std::f32::consts::PI)) == Quat::IDENTITY);
        let (min, max) = area(&sc::Scatter { area: [10.0, 4.0], reach: 3.0, ..Default::default() }, Affine3A::from_rotation_translation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2), Vec3::new(1.0, 5.0, 0.0)));
        assert!(min.abs_diff_eq(Vec3::new(-1.0, 2.0, -5.0), 1e-4) && max.abs_diff_eq(Vec3::new(3.0, 8.0, 5.0), 1e-4), "{min} {max}");
    }
}
