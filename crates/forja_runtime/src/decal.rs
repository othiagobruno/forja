//! Decals (U5, `decal` component and `add_decal` in scripts): an image projected onto what is under it.
//!
//! - **How:** when a decal appears, the triangles of the meshes inside its box (and of the terrain relief, rebuilt from
//!   its heights because the terrain has no triangles on the CPU) are cut to the box once, on the CPU, and become a small mesh with the image's coordinates.
//!   All decals of the same image go into one mesh: 100 decals = one draw, lit like the floor (normals of the surface),
//!   with fog. Nothing runs per frame, except while a decal fades out.
//! - **Meshes only on the GPU:** a mesh whose data already went to the video card (terrain pieces, tile maps, anything
//!   made with `RenderAssetUsages::RENDER_WORLD`) is never read: Bevy panics on that. Those receivers are skipped,
//!   and the terrain is followed through its heights instead. No CPU copy of the meshes is kept for decals.
//! - **Scripts:** `add_decal` makes decals at a point (tire marks, footprints, stains) up to a maximum per image; past
//!   it, the oldest one fades out (core::decal::FADE_SECS).
//! - **Limits:** the decal does not follow a receiver that moves later, and skinned models do not receive.
//! - Every quality: it is a mesh like any other (on phones the cost is the triangles of the decals only).
//! - **Without the video card** (tests, `forja run` with no pictures) nobody sees a decal: it is the 2 triangles of its box
//!   and nothing is cut. The list, the limits, the fading and the count of what is drawn stay the same.
use crate::*;
use std::collections::HashSet;
use bevy::{asset::RenderAssetUsages, camera::primitives::Aabb, math::Affine3A, light::{NotShadowCaster, NotShadowReceiver}, mesh::{Indices, PrimitiveTopology, VertexAttributeValues, skinning::SkinnedMesh}};

/// One decal: where it is, its image, color and the cut geometry (triangles, in the world).
struct One { image: String, owner: Option<Entity>, color: [f32; 4], geo: Geo, fade: Option<f32>, scripted: bool, age: u64, place: (Vec3, Quat, Vec3) }
#[derive(Default, Clone)]
pub struct Geo { pub pos: Vec<[f32; 3]>, pub nor: Vec<[f32; 3]>, pub uv: Vec<[f32; 2]>, pub edge: Vec<f32> }

/// The mesh that draws all decals of an image.
#[derive(Component)]
pub struct Batch;

#[derive(Resource, Default)]
pub struct Decals { list: Vec<One>, batches: HashMap<String, (Entity, Handle<Mesh>)>, dirty: HashSet<String>, count: u64 }
impl Decals {
    pub fn len(&self) -> usize { self.list.len() }
    pub fn is_empty(&self) -> bool { self.list.is_empty() }
    pub fn triangles(&self) -> usize { self.list.iter().map(|d| d.geo.pos.len() / 3).sum() }
}

/// A decal asked for by a script (or a test).
pub struct Request { pub image: String, pub at: Vec3, pub rotation: Quat, pub size: Vec3, pub color: [f32; 4], pub max: u32 }

pub fn plugin(app: &mut App) {
    app.init_resource::<Decals>()
        .add_systems(PostUpdate, (attach, late, fade, rebuild).chain().after(TransformSystems::Propagate).after(bevy::camera::visibility::VisibilitySystems::CalculateBounds));
}

fn rgba(c: &str, opacity: f32) -> [f32; 4] { let l = spawn::color(c).to_linear(); [l.red, l.green, l.blue, l.alpha * opacity.clamp(0.0, 1.0)] }

/// Decals of the `decal` component: made when the object appears or the component changes.
fn attach(world: &mut World, mut seen: Local<bool>) {
    let list: Vec<(Entity, Option<core::decal::Decal>)> = if *seen {
        world.query_filtered::<(Entity, &Obj), Changed<Obj>>().iter(world).map(|(e, o)| (e, o.def.components.decal.clone())).collect()
    } else {
        *seen = true;
        world.query::<(Entity, &Obj)>().iter(world).map(|(e, o)| (e, o.def.components.decal.clone())).collect()
    };
    // Objects that left take their decal along.
    gone_owners(world);
    for (e, def) in list {
        let old: Vec<String> = { let mut d = world.resource_mut::<Decals>(); let o = d.list.iter().filter(|x| x.owner == Some(e)).map(|x| x.image.clone()).collect(); d.list.retain(|x| x.owner != Some(e)); o };
        world.resource_mut::<Decals>().dirty.extend(old);
        let Some(def) = def.filter(|d| !d.image.is_empty()) else { continue };
        let Some(g) = world.get::<GlobalTransform>(e).map(|g| g.compute_transform()) else { continue };
        let geo = project(world, g.translation, g.rotation, Vec3::from(def.size) * g.scale.abs(), Some(e));
        let mut d = world.resource_mut::<Decals>();
        d.count += 1;
        let age = d.count;
        d.dirty.insert(def.image.clone());
        d.list.push(One { image: def.image, owner: Some(e), color: rgba(&def.color, def.opacity), geo, fade: None, scripted: false, age, place: (g.translation, g.rotation, Vec3::from(def.size) * g.scale.abs()) });
    }
}
/// Receivers that arrive after the decal (a model that finished loading, the terrain relief, an object made by a script):
/// the decals whose box touches them are cut again. Only looks while there are decals.
fn late(world: &mut World, mut ground_count: Local<usize>) {
    if world.resource::<Decals>().is_empty() || crate::thrift::blind(world) { return; }
    let grounds = world.get_resource::<script::Scripts>().map_or(0, |s| s.shared.lock().unwrap().grounds.len());
    let all = grounds != *ground_count;
    *ground_count = grounds;
    let boxes: Vec<(Vec3, Vec3)> = world.query_filtered::<(&GlobalTransform, &Aabb), (Added<Mesh3d>, Without<Batch>, Without<NotShadowReceiver>)>().iter(world)
        .map(|(g, b)| world_box(g.affine(), Vec3::from(b.center), Vec3::from(b.half_extents))).collect();
    if !all && boxes.is_empty() { return; }
    let redo: Vec<usize> = world.resource::<Decals>().list.iter().enumerate().filter(|(_, x)| {
        let (lo, hi) = world_box(Affine3A::from_scale_rotation_translation(x.place.2 * 0.5, x.place.1, x.place.0), Vec3::ZERO, Vec3::ONE);
        all || boxes.iter().any(|(a, b)| a.cmple(hi).all() && b.cmpge(lo).all())
    }).map(|(i, _)| i).collect();
    for i in redo {
        let (at, rot, size, owner) = { let x = &world.resource::<Decals>().list[i]; (x.place.0, x.place.1, x.place.2, x.owner) };
        let geo = project(world, at, rot, size, owner);
        let mut d = world.resource_mut::<Decals>();
        let img = d.list[i].image.clone();
        d.list[i].geo = geo;
        d.dirty.insert(img);
    }
}
/// World box (min, max) of a local box (center, half size) under a transform.
fn world_box(a: Affine3A, center: Vec3, half: Vec3) -> (Vec3, Vec3) {
    (0..8).map(|i| a.transform_point3(center + half * Vec3::new(if i & 1 == 0 { -1.0 } else { 1.0 }, if i & 2 == 0 { -1.0 } else { 1.0 }, if i & 4 == 0 { -1.0 } else { 1.0 })))
        .fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)))
}

/// Removes decals whose object left (scene change, removed); true if any.
fn gone_owners(world: &mut World) -> bool {
    let gone: Vec<usize> = { let d = world.resource::<Decals>(); d.list.iter().enumerate().filter(|(_, x)| x.owner.is_some_and(|o| world.get_entity(o).is_err())).map(|(i, _)| i).collect() };
    if gone.is_empty() { return false; }
    let mut d = world.resource_mut::<Decals>();
    for i in gone.into_iter().rev() { let x = d.list.remove(i); d.dirty.insert(x.image); }
    true
}

/// `add_decal` from a script: a decal at a point, projected down. Past `max` of the same image, the oldest fades out.
pub fn add(world: &mut World, r: Request) {
    let geo = project(world, r.at, r.rotation, r.size, None);
    let mut d = world.resource_mut::<Decals>();
    let live: Vec<usize> = d.list.iter().enumerate().filter(|(_, x)| x.scripted && x.image == r.image && x.fade.is_none()).map(|(i, _)| i).collect();
    let extra = (live.len() + 1).saturating_sub(r.max.max(1) as usize);
    // The list is in creation order: the first ones are the oldest.
    for i in live.into_iter().take(extra) { d.list[i].fade = Some(core::decal::FADE_SECS); }
    d.count += 1;
    let age = d.count;
    d.dirty.insert(r.image.clone());
    d.list.push(One { image: r.image, owner: None, color: r.color, geo, fade: None, scripted: true, age, place: (r.at, r.rotation, r.size) });
}

/// Removes every decal made by scripts (scene restart).
pub fn clear_scripted(world: &mut World) {
    let mut d = world.resource_mut::<Decals>();
    let imgs: Vec<String> = d.list.iter().filter(|x| x.scripted).map(|x| x.image.clone()).collect();
    d.list.retain(|x| !x.scripted);
    d.dirty.extend(imgs);
}

fn fade(mut d: ResMut<Decals>, time: Res<Time<Virtual>>) {
    if d.list.iter().all(|x| x.fade.is_none()) { return; }
    let dt = time.delta_secs();
    let mut dirty = vec![];
    for x in d.list.iter_mut().filter(|x| x.fade.is_some()) {
        let left = x.fade.unwrap() - dt;
        x.fade = Some(left);
        dirty.push(x.image.clone());
    }
    d.list.retain(|x| x.fade.is_none_or(|f| f > 0.0));
    d.dirty.extend(dirty);
}

/// Rebuilds the mesh of each image that changed (one mesh per image).
fn rebuild(world: &mut World) {
    if world.resource::<Decals>().dirty.is_empty() { return; }
    let dirty: Vec<String> = world.resource_mut::<Decals>().dirty.drain().collect();
    for img in dirty {
        let mesh = {
            let d = world.resource::<Decals>();
            let mut list: Vec<&One> = d.list.iter().filter(|x| x.image == img).collect();
            list.sort_by_key(|x| x.age);
            (!list.is_empty()).then(|| build(&list))
        };
        let had = world.resource::<Decals>().batches.get(&img).cloned();
        match (mesh, had) {
            (None, Some((e, _))) => { if let Ok(x) = world.get_entity_mut(e) { x.despawn(); } world.resource_mut::<Decals>().batches.remove(&img); }
            (None, None) => {}
            (Some(m), Some((_, h))) => { let _ = world.resource_mut::<Assets<Mesh>>().insert(h.id(), m); }
            (Some(m), None) => {
                crate::thrift::need(world, &img, &[crate::thrift::Need::Mips]);
                let Some(server) = world.get_resource::<AssetServer>() else { continue };
                let tex: Handle<Image> = server.load(img.clone());
                let h = world.resource_mut::<Assets<Mesh>>().add(m);
                let mat = world.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial {
                    base_color_texture: Some(tex), alpha_mode: AlphaMode::Blend, perceptual_roughness: 0.9, depth_bias: 8.0, ..default()
                });
                let e = world.spawn((Mesh3d(h.clone()), MeshMaterial3d(mat), Transform::default(), Visibility::default(), Batch, NotShadowCaster, NotShadowReceiver, Name::new("decals"))).id();
                world.resource_mut::<Decals>().batches.insert(img, (e, h));
            }
        }
    }
}

fn build(list: &[&One]) -> Mesh {
    let (mut p, mut n, mut uv, mut c) = (vec![], vec![], vec![], vec![]);
    for x in list {
        let k = x.fade.map_or(1.0, |f| (f / core::decal::FADE_SECS).clamp(0.0, 1.0));
        p.extend_from_slice(&x.geo.pos);
        n.extend_from_slice(&x.geo.nor);
        uv.extend_from_slice(&x.geo.uv);
        c.extend(x.geo.edge.iter().map(|e| [x.color[0], x.color[1], x.color[2], x.color[3] * k * e]));
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, c)
}

/// Cuts what is inside the box (center, rotation, full size) and returns the decal's triangles in the world.
pub fn project(world: &mut World, at: Vec3, rot: Quat, size: Vec3, skip: Option<Entity>) -> Geo {
    let half = (size * 0.5).max(Vec3::splat(0.01));
    if crate::thrift::blind(world) { return flat(at, rot, half); }
    let to_local = Affine3A::from_scale_rotation_translation(half, rot, at).inverse();
    let up = rot * Vec3::Y;
    let corners = |a: Affine3A| (0..8).map(move |i| a.transform_point3(Vec3::new(if i & 1 == 0 { -1.0 } else { 1.0 }, if i & 2 == 0 { -1.0 } else { 1.0 }, if i & 4 == 0 { -1.0 } else { 1.0 })));
    let box_world = corners(Affine3A::from_scale_rotation_translation(half, rot, at)).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
    let mut geo = Geo::default();
    // Meshes with their data on the CPU (shapes and models; the terrain pieces have none: see below).
    // Terrain pieces are left out even before they reach the GPU: their heights below give the same surface (cut twice,
    // the decal was drawn twice on the first frames). So are models with a skeleton: their triangles here are the ones of the
    // pose the file was saved in, not of the one on the screen.
    let found: Vec<(Entity, Handle<Mesh>, Affine3A)> = world.query_filtered::<(Entity, &Mesh3d, &GlobalTransform, Option<&Aabb>, Option<&crate::auto_lod::Lods>), (Without<Batch>, Without<NotShadowReceiver>, Without<crate::terrain::Made>, Without<SkinnedMesh>)>().iter(world)
        .filter(|(e, ..)| Some(*e) != skip)
        .filter(|(_, _, g, aabb, _)| aabb.is_none_or(|b| {
            let a = g.affine();
            let (lo, hi) = corners(Affine3A::from_scale_rotation_translation(Vec3::from(b.half_extents), Quat::IDENTITY, Vec3::from(b.center)))
                .map(|p| a.transform_point3(p)).fold((Vec3::MAX, Vec3::MIN), |(x, y), p| (x.min(p), y.max(p)));
            lo.cmple(box_world.1).all() && hi.cmpge(box_world.0).all()
        }))
        .map(|(e, m, g, _, l)| (e, crate::auto_lod::whole(m, l).clone(), g.affine())).collect();
    let meshes = world.resource::<Assets<Mesh>>();
    let mut under = vec![];
    for (e, h, a) in found {
        let before = geo.pos.len();
        let Some(m) = meshes.get(&h) else { continue };
        if m.primitive_topology() != PrimitiveTopology::TriangleList { continue; }
        // Data already on the GPU only (RENDER_WORLD): nothing to read here, and `attribute` would panic.
        let Ok(Some(VertexAttributeValues::Float32x3(pos))) = m.try_attribute_option(Mesh::ATTRIBUTE_POSITION) else { continue };
        let Ok(indices) = m.try_indices_option() else { continue };
        let w: Vec<Vec3> = pos.iter().map(|p| a.transform_point3(Vec3::from(*p))).collect();
        let tri = |i: usize, j: usize, k: usize, geo: &mut Geo| cut([w[i], w[j], w[k]], &to_local, up, half, rot, geo);
        match indices {
            Some(Indices::U32(ix)) => for t in ix.as_chunks::<3>().0 { tri(t[0] as usize, t[1] as usize, t[2] as usize, &mut geo) },
            Some(Indices::U16(ix)) => for t in ix.as_chunks::<3>().0 { tri(t[0] as usize, t[1] as usize, t[2] as usize, &mut geo) },
            None => for t in (0..w.len() / 3).map(|i| [i * 3, i * 3 + 1, i * 3 + 2]) { tri(t[0], t[1], t[2], &mut geo) },
        }
        if geo.pos.len() > before { under.push(e); }
    }
    // The mark lies 3 mm above these triangles: a light version of the object would cover pieces of it.
    for e in under { if let Ok(mut e) = world.get_entity_mut(e) { e.insert(crate::auto_lod::Exact); } }
    terrain(world, &to_local, up, half, rot, at, &mut geo);
    geo
}

/// The decal of a run without the video card: the middle of the box, 2 triangles.
fn flat(at: Vec3, rot: Quat, half: Vec3) -> Geo {
    let mut geo = Geo::default();
    for (x, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, 1.0), (1.0, -1.0)] {
        geo.pos.push((at + rot * (half * Vec3::new(x, 0.0, z))).to_array());
        geo.nor.push((rot * Vec3::Y).to_array());
        geo.uv.push([x * 0.5 + 0.5, z * 0.5 + 0.5]);
        geo.edge.push(1.0);
    }
    geo
}

/// Terrain: its pieces live only on the GPU, so the decal is cut from the relief itself: the same grid triangles the
/// full piece draws (same diagonal), so the mark lies on the drawn ground instead of under it in places (a 12 x 12
/// grid of heights over the box cut through the terrain's own triangles and left holes in the mark). Huge boxes skip
/// grid points so they cut at most MAX_CELLS cells. The lighter far versions of a piece are coarser: far away a mark may
/// still sink a little.
fn terrain(world: &World, to_local: &Affine3A, up: Vec3, half: Vec3, rot: Quat, at: Vec3, geo: &mut Geo) {
    let Some(sc) = world.get_resource::<script::Scripts>() else { return };
    let grounds: Vec<(String, std::sync::Arc<crate::terrain::Surface>)> = sc.shared.lock().unwrap().grounds.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    let ix = world.resource::<Index>();
    let decal = Affine3A::from_scale_rotation_translation(half, rot, at);
    for (id, s) in grounds {
        let Some(g) = ix.0.get(&id).and_then(|e| world.get::<GlobalTransform>(*e)) else { continue };
        let (a, inv) = (g.affine(), g.affine().inverse());
        for t in relief_triangles(&s.relief, s.size, inv * decal) { cut(t.map(|p| a.transform_point3(p)), to_local, up, half, rot, geo); }
    }
}

/// At most this many grid cells per decal on a terrain, 2048 triangles (a 3 x 9 m tire mark on a 1.5 m grid is about
/// 3 x 7 cells; the old fixed grid was always 288 triangles). Bigger boxes skip grid points (coarser, may sink a little).
const MAX_CELLS: usize = 1024;

/// Grid triangles of the relief (terrain space) under the footprint of a box [-1, 1]^3 placed by `bx` (terrain space).
fn relief_triangles(r: &forja_core::terrain::Relief, size: core::V3, bx: Affine3A) -> Vec<[Vec3; 3]> {
    let (lo, hi) = world_box(bx, Vec3::ZERO, Vec3::ONE);
    let (sx, sz) = r.step(size);
    let cell = |v: f32, half: f32, step: f32, n: usize| ((v + half) / step).clamp(0.0, (n - 1) as f32);
    let (x0, x1) = (cell(lo.x, size[0] * 0.5, sx, r.nx).floor() as usize, cell(hi.x, size[0] * 0.5, sx, r.nx).ceil() as usize);
    let (z0, z1) = (cell(lo.z, size[2] * 0.5, sz, r.nz).floor() as usize, cell(hi.z, size[2] * 0.5, sz, r.nz).ceil() as usize);
    if x1 <= x0 || z1 <= z0 { return vec![]; }
    let k = (((x1 - x0) * (z1 - z0)) as f32 / MAX_CELLS as f32).sqrt().ceil().max(1.0) as usize;
    let p = |x: usize, z: usize| Vec3::new(x as f32 * sx - size[0] * 0.5, r.get(x, z) * size[1], z as f32 * sz - size[2] * 0.5);
    let ticks = |a: usize, b: usize| { let mut v: Vec<usize> = (a..b).step_by(k).collect(); v.push(b); v };
    let (xs, zs) = (ticks(x0, x1), ticks(z0, z1));
    let mut out = Vec::with_capacity((xs.len() - 1) * (zs.len() - 1) * 2);
    for w in zs.windows(2) { for v in xs.windows(2) {
        // Same split as the drawn piece (terrain.rs `piece`): a c b and b c e.
        let (pa, pb, pc, pe) = (p(v[0], w[0]), p(v[1], w[0]), p(v[0], w[1]), p(v[1], w[1]));
        out.push([pa, pc, pb]);
        out.push([pb, pc, pe]);
    } }
    out
}

/// One triangle (world) cut to the box [-1, 1]^3 of the decal; only faces turned towards the decal's up receive.
fn cut(t: [Vec3; 3], to_local: &Affine3A, up: Vec3, _half: Vec3, _rot: Quat, geo: &mut Geo) {
    let n = (t[1] - t[0]).cross(t[2] - t[0]);
    let len = n.length();
    if len < 1e-9 { return; }
    let n = n / len;
    // Both windings: the side that faces the decal's up.
    let n = if n.dot(up) < 0.0 { -n } else { n };
    if n.dot(up) < 0.25 { return; }
    let l: Vec<Vec3> = t.iter().map(|p| to_local.transform_point3(*p)).collect();
    for axis in 0..3 { for s in [-1.0f32, 1.0] { if l.iter().all(|p| p[axis] * s > 1.0) { return; } } }
    let poly = clip(l);
    if poly.len() < 3 { return; }
    let from_local = to_local.inverse();
    let lift = n * 0.003;
    for k in 1..poly.len() - 1 {
        for p in [poly[0], poly[k], poly[k + 1]] {
            geo.pos.push((from_local.transform_point3(p) + lift).to_array());
            geo.nor.push(n.to_array());
            geo.uv.push([p.x * 0.5 + 0.5, p.z * 0.5 + 0.5]);
            // Fades near the top and bottom of the box: no hard cut on a slope.
            geo.edge.push(1.0 - ((p.y.abs() - 0.7) / 0.3).clamp(0.0, 1.0));
        }
    }
}

/// Sutherland-Hodgman against the 6 faces of the box [-1, 1]^3.
pub fn clip(mut poly: Vec<Vec3>) -> Vec<Vec3> {
    for axis in 0..3 {
        for s in [-1.0f32, 1.0] {
            if poly.is_empty() { return poly; }
            let inside = |p: &Vec3| p[axis] * s <= 1.0;
            let mut out = Vec::with_capacity(poly.len() + 2);
            for i in 0..poly.len() {
                let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                let (ia, ib) = (inside(&a), inside(&b));
                if ia { out.push(a); }
                if ia != ib {
                    let t = (s - a[axis]) / (b[axis] - a[axis]);
                    out.push(a + (b - a) * t);
                }
            }
            poly = out;
        }
    }
    poly
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corta_no_cubo() {
        // A big triangle over the box becomes the square of the box (4 corners).
        let p = clip(vec![Vec3::new(-5.0, 0.0, -5.0), Vec3::new(5.0, 0.0, -5.0), Vec3::new(0.0, 0.0, 10.0)]);
        assert!(p.len() >= 4, "{p:?}");
        assert!(p.iter().all(|v| v.abs().max_element() <= 1.0 + 1e-5));
        assert!(clip(vec![Vec3::new(2.0, 0.0, 0.0), Vec3::new(3.0, 0.0, 0.0), Vec3::new(2.0, 0.0, 1.0)]).is_empty(), "outside");
    }

    /// A floor plane under a 2 x 1 x 2 decal: the decal covers 2 x 2 m, faces up, uv from 0 to 1, slightly above the floor.
    #[test]
    fn chao_recebe_e_parede_nao() {
        let mut w = World::new();
        w.init_resource::<Assets<Mesh>>();
        let floor = w.resource_mut::<Assets<Mesh>>().add(Plane3d::default().mesh().size(10.0, 10.0).build());
        w.spawn((Mesh3d(floor), GlobalTransform::default()));
        let wall = w.resource_mut::<Assets<Mesh>>().add(Cuboid::new(0.2, 3.0, 3.0).mesh().build());
        w.spawn((Mesh3d(wall), GlobalTransform::from_translation(Vec3::new(3.0, 1.0, 0.0))));
        let g = project(&mut w, Vec3::ZERO, Quat::IDENTITY, Vec3::new(2.0, 1.0, 2.0), None);
        assert!(!g.pos.is_empty());
        let (lo, hi) = g.pos.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(Vec3::from(*p)), b.max(Vec3::from(*p))));
        assert!((lo.x + 1.0).abs() < 1e-4 && (hi.x - 1.0).abs() < 1e-4 && (hi.z - 1.0).abs() < 1e-4, "{lo} {hi}");
        assert!(lo.y > 0.0 && hi.y < 0.01, "a hair above the floor: {lo} {hi}");
        assert!(g.nor.iter().all(|n| n[1] > 0.99));
        assert!(g.uv.iter().all(|u| (0.0..=1.0).contains(&u[0]) && (0.0..=1.0).contains(&u[1])));
        // The wall at x = 3 is out of the box; one inside the box but standing up does not receive (faces sideways)...
        let g2 = project(&mut w, Vec3::new(3.0, 1.0, 0.0), Quat::IDENTITY, Vec3::new(1.0, 1.0, 1.0), None);
        assert!(g2.nor.iter().all(|n| n[1] > 0.99), "only the wall's top, which faces up");
    }

    /// Somebody stands on the stain: the floor receives it, the person does not.
    #[test]
    fn a_model_with_a_skeleton_does_not_receive() {
        let mut w = World::new();
        w.init_resource::<Assets<Mesh>>();
        let floor = w.resource_mut::<Assets<Mesh>>().add(Plane3d::default().mesh().size(10.0, 10.0).build());
        w.spawn((Mesh3d(floor), GlobalTransform::default()));
        let on_floor = project(&mut w, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(2.0), None);
        let person = w.resource_mut::<Assets<Mesh>>().add(Cuboid::new(0.5, 1.0, 0.5).mesh().build());
        let e = w.spawn((Mesh3d(person), GlobalTransform::default())).id();
        assert!(project(&mut w, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(2.0), None).pos.len() > on_floor.pos.len(), "a crate receives on its top");
        w.entity_mut(e).insert(SkinnedMesh::default());
        assert_eq!(project(&mut w, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(2.0), None).pos, on_floor.pos);
    }

    /// A mesh that already went to the GPU (as the game does after the first draw) is skipped, not read: before, this
    /// panicked in bevy_mesh "Mesh has been extracted to RenderWorld". A terrain piece is never cut as triangles.
    #[test]
    fn malha_so_na_placa_nao_derruba() {
        let mut w = World::new();
        w.init_resource::<Assets<Mesh>>();
        w.init_resource::<Decals>();
        let mut gone = Plane3d::default().mesh().size(10.0, 10.0).build();
        gone.asset_usage = RenderAssetUsages::RENDER_WORLD;
        let _sent = gone.take_gpu_data().expect("first extraction");
        assert!(gone.try_attribute_option(Mesh::ATTRIBUTE_POSITION).is_err(), "the mesh has no CPU data now");
        let h = w.resource_mut::<Assets<Mesh>>().add(gone);
        w.spawn((Mesh3d(h), GlobalTransform::default()));
        let piece = w.resource_mut::<Assets<Mesh>>().add(Plane3d::default().mesh().size(10.0, 10.0).build());
        w.spawn((Mesh3d(piece), GlobalTransform::default(), crate::terrain::Made));
        add(&mut w, Request { image: "textures/x.png".into(), at: Vec3::ZERO, rotation: Quat::IDENTITY, size: Vec3::ONE, color: [1.0; 4], max: 3 });
        assert_eq!(w.resource::<Decals>().triangles(), 0, "nothing to cut, and no panic");
        // A mesh still on the CPU next to them keeps receiving.
        let floor = w.resource_mut::<Assets<Mesh>>().add(Plane3d::default().mesh().size(10.0, 10.0).build());
        w.spawn((Mesh3d(floor), GlobalTransform::default()));
        add(&mut w, Request { image: "textures/x.png".into(), at: Vec3::ZERO, rotation: Quat::IDENTITY, size: Vec3::ONE, color: [1.0; 4], max: 3 });
        assert!(w.resource::<Decals>().triangles() >= 2);
    }

    /// The terrain decal uses the relief's own grid triangles: every vertex of the mark lies on the drawn surface
    /// (bilinear heights between grid points sank under the drawn triangles and left holes in tire marks).
    #[test]
    fn terreno_usa_os_triangulos_do_relevo() {
        // A 65 x 65 bumpy relief over 64 x 64 m (1 m per cell), 10 m high.
        let r = forja_core::terrain::Relief::new(65, 65, |x, z| ((x as f32 * 0.7).sin() * (z as f32 * 0.5).cos()) * 0.5 + 0.5, false);
        let size = [64.0, 10.0, 64.0];
        let bx = Affine3A::from_scale_rotation_translation(Vec3::new(1.5, 20.0, 4.0), Quat::from_rotation_y(0.3), Vec3::new(3.2, 5.0, -7.7));
        let tris = relief_triangles(&r, size, bx);
        assert!(!tris.is_empty() && tris.len() < 200, "{}", tris.len());
        // Every corner is a grid point: x, z whole meters from the corner, y the height of that point.
        for p in tris.iter().flatten() {
            let (i, j) = (p.x + 32.0, p.z + 32.0);
            assert!((i - i.round()).abs() < 1e-4 && (j - j.round()).abs() < 1e-4, "{p}");
            assert!((p.y - r.get(i.round() as usize, j.round() as usize) * 10.0).abs() < 1e-4);
        }
        // A box bigger than the terrain: the whole grid once, every other point (64 x 64 cells > MAX_CELLS).
        let huge = relief_triangles(&r, size, Affine3A::from_scale(Vec3::splat(1000.0)));
        assert_eq!(huge.len(), 32 * 32 * 2);
        let big = forja_core::terrain::Relief::new(1025, 1025, |_, _| 0.0, false);
        assert!(relief_triangles(&big, [1024.0, 1.0, 1024.0], Affine3A::from_scale(Vec3::splat(1000.0))).len() <= MAX_CELLS * 2);
    }

    /// Without the video card: 2 triangles the size of the box, whatever is under it, and nothing is cut again.
    #[test]
    fn without_the_video_card_nothing_is_cut() {
        let mut w = World::new();
        w.init_resource::<Assets<Mesh>>();
        w.init_resource::<Decals>();
        w.insert_resource(crate::thrift::Blind(true));
        let floor = w.resource_mut::<Assets<Mesh>>().add(Plane3d::default().mesh().size(10.0, 10.0).subdivisions(20).build());
        w.spawn((Mesh3d(floor), GlobalTransform::default()));
        add(&mut w, Request { image: "textures/x.png".into(), at: Vec3::new(1.0, 0.5, 0.0), rotation: Quat::IDENTITY, size: Vec3::new(2.0, 1.0, 4.0), color: [1.0; 4], max: 3 });
        let d = w.resource::<Decals>();
        assert_eq!((d.len(), d.triangles()), (1, 2));
        let g = &d.list[0].geo;
        let (lo, hi) = g.pos.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(Vec3::from(*p)), b.max(Vec3::from(*p))));
        assert_eq!((lo, hi), (Vec3::new(0.0, 0.5, -2.0), Vec3::new(2.0, 0.5, 2.0)));
        assert!((g.nor.len(), g.uv.len(), g.edge.len()) == (6, 6, 6) && g.nor.iter().all(|n| n[1] == 1.0));
        // Same winding as the floor: the side that faces up.
        let v: Vec<Vec3> = g.pos.iter().map(|p| Vec3::from(*p)).collect();
        assert!((v[1] - v[0]).cross(v[2] - v[0]).y > 0.0 && (v[4] - v[3]).cross(v[5] - v[3]).y > 0.0);
    }

    #[test]
    fn script_passa_do_maximo_e_o_mais_velho_some() {
        let mut w = World::new();
        w.init_resource::<Assets<Mesh>>();
        w.init_resource::<Decals>();
        let floor = w.resource_mut::<Assets<Mesh>>().add(Plane3d::default().mesh().size(10.0, 10.0).build());
        w.spawn((Mesh3d(floor), GlobalTransform::default()));
        for i in 0..4 {
            add(&mut w, Request { image: "textures/x.png".into(), at: Vec3::new(i as f32, 0.0, 0.0), rotation: Quat::IDENTITY, size: Vec3::ONE, color: [1.0; 4], max: 3 });
        }
        let d = w.resource::<Decals>();
        assert_eq!(d.len(), 4);
        let fading: Vec<bool> = d.list.iter().map(|x| x.fade.is_some()).collect();
        assert_eq!(fading, [true, false, false, false], "the first one fades out");
        assert!(d.triangles() >= 8, "at least 2 triangles each: {}", d.triangles());
    }
}
