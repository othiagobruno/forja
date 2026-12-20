//! Light versions of the models, made by the engine: far away an object is drawn with fewer triangles, and nobody can tell.
//!
//! `forja textures` and the builds write them in the ready copy of each model (forja_core::simplify does the work): for
//! each mesh, shorter lists of triangles and how far each one is from the original. Here each list becomes a mesh of its
//! own when the model arrives (thrift.rs), with only the points that it uses. Every frame, each object shows the lightest
//! one whose error is under a pixel at its distance (a little more on the lower qualities). When a shader of the project moves
//! the points (wind, waves), only from where that movement is under a pixel too.
//!
//! Colliders, decals and baked light go on with the whole mesh. The `lod` component, where a person gives the versions by
//! hand, is another thing (lod.rs), and both work together.
use crate::{render_scale::RenderScale, thrift::Slim, visual::QualityLevel, wgsl::Reach, *};
use bevy::{asset::RenderAssetUsages, camera::{primitives::Aabb, visibility::VisibilitySystems}, gltf::gltf, pbr::Lightmap,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues, mark_3d_meshes_as_changed_if_their_assets_changed, skinning::SkinnedMesh}, transform::TransformSystems};
use serde_json::Value;

/// A light version, as the file of the model has it: its error, in the units of the mesh, and its triangles.
pub(crate) type List = (f32, Vec<u32>);
/// To go to a lighter version there must be some room, or it would come and go at the same place.
const ROOM: f32 = 1.15;

/// How many pixels the error of a version may have.
fn pixels(q: core::Quality) -> f32 { match q { core::Quality::High => 1.0, core::Quality::Medium => 1.5, core::Quality::Low => 2.5 } }

/// The light versions of every mesh that has them, by the whole mesh.
#[derive(Resource, Default)]
pub(crate) struct AutoLods(HashMap<AssetId<Mesh>, Lighter>);
struct Lighter {
    /// Lighter and lighter: the error, and the mesh.
    list: Vec<(f32, Handle<Mesh>)>,
    /// Middle of the whole mesh, and half the diagonal of its box.
    center: Vec3, half: f32,
}
/// On an object whose mesh has light versions: the whole mesh, which version it shows (0 = the whole one), and that mesh.
#[derive(Component)]
pub(crate) struct Lods { whole: Handle<Mesh>, now: usize, shown: AssetId<Mesh> }
impl Lods { fn new(m: &Mesh3d) -> Self { Lods { whole: m.0.clone(), now: 0, shown: m.id() } } }
/// An object that always shows the whole mesh: something lies exactly on its surface (a decal), or is made out of it.
#[derive(Component, Default)]
pub struct Exact;

/// The whole mesh of an object, whatever it shows now.
pub(crate) fn whole<'a>(shown: &'a Mesh3d, lods: Option<&'a Lods>) -> &'a Handle<Mesh> { lods.map_or(&shown.0, |l| &l.whole) }

pub fn plugin(app: &mut App) {
    // Before the systems of Bevy that look for changed meshes: the new one goes to the video card in this same frame.
    app.init_resource::<AutoLods>().add_systems(PostUpdate, (attach, choose).chain().after(TransformSystems::Propagate).before(VisibilitySystems::CalculateBounds)
        .before(mark_3d_meshes_as_changed_if_their_assets_changed).run_if(|l: Res<AutoLods>| l.is_changed() || !l.0.is_empty()));
}

/// The lists of a primitive, as they are in the file. Anything out of place = none: the object shows the whole mesh.
pub(crate) fn lists(file: &gltf::Document, p: &gltf::Primitive, data: &[Vec<u8>]) -> Vec<List> {
    // Without normals Bevy gives each triangle points of its own, and the lists no longer match. Blend shapes are read whole.
    if p.get(&gltf::Semantic::Normals).is_none() || p.morph_targets().next().is_some() { return vec![]; }
    let Some(v) = p.extension_value(core::simplify::EXTENSION) else { return vec![] };
    let read = |v: &Value| -> Option<List> {
        let a = file.accessors().nth(v["indices"].as_u64()? as usize)?;
        let view = a.view()?;
        let wide = match a.data_type() { gltf::accessor::DataType::U32 => 4, gltf::accessor::DataType::U16 => 2, _ => return None };
        let from = view.offset() + a.offset();
        let b = data.get(view.buffer().index())?.get(from..from + a.count() * wide)?;
        let list: Vec<u32> = if wide == 4 { b.as_chunks::<4>().0.iter().map(|x| u32::from_le_bytes(*x)).collect() } else { b.as_chunks::<2>().0.iter().map(|x| u16::from_le_bytes(*x) as u32).collect() };
        Some((v["error"].as_f64()? as f32, list)).filter(|x| x.0.is_finite() && x.1.len() % 3 == 0)
    };
    v["versions"].as_array().and_then(|l| l.iter().map(read).collect()).unwrap_or_default()
}

impl AutoLods {
    /// A whole mesh arrived, and its light versions are already in `Assets`.
    pub(crate) fn arrive(&mut self, id: AssetId<Mesh>, points: &Mesh, list: Vec<(f32, Handle<Mesh>)>) {
        let Some(VertexAttributeValues::Float32x3(p)) = points.attribute(Mesh::ATTRIBUTE_POSITION) else { return };
        let (lo, hi) = p.iter().map(|p| Vec3::from(*p)).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
        let half = (hi - lo).length() * 0.5;
        if half.is_finite() && half > 0.0 { self.0.insert(id, Lighter { list, center: (lo + hi) * 0.5, half }); }
    }
    pub(crate) fn leave(&mut self, id: AssetId<Mesh>) { self.0.remove(&id); }
    pub(crate) fn has(&self, id: AssetId<Mesh>) -> bool { self.0.contains_key(&id) }
}
/// The light versions of a mesh, each with only the points that it uses. A point keeps everything it has.
pub(crate) fn parts(whole: &Mesh, lists: &[List]) -> Option<Vec<(f32, Mesh)>> {
    if whole.primitive_topology() != PrimitiveTopology::TriangleList || whole.morph_targets().is_some() { return None; }
    lists.iter().map(|(e, l)| Some((*e, part(whole, l)?))).collect()
}
fn part(m: &Mesh, triangles: &[u32]) -> Option<Mesh> {
    let (mut place, mut used) = (vec![u32::MAX; m.count_vertices()], vec![]);
    let list = triangles.iter().map(|&v| {
        let p = place.get_mut(v as usize)?;
        if *p == u32::MAX { *p = used.len() as u32; used.push(v as usize); }
        Some(*p)
    }).collect::<Option<Vec<u32>>>().filter(|l| !l.is_empty())?;
    let mut out = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    for (a, v) in m.try_attributes().ok()? { out.insert_attribute(*a, pick(v, &used)?); }
    out.insert_indices(Indices::U32(list));
    out.set_skinned_mesh_bounds(m.skinned_mesh_bounds().cloned());
    Some(out)
}
fn pick(v: &VertexAttributeValues, used: &[usize]) -> Option<VertexAttributeValues> {
    use VertexAttributeValues::*;
    macro_rules! each { ($($k:ident)*) => { match v { $($k(x) => $k(used.iter().map(|i| x[*i]).collect()),)* _ => return None } } }
    Some(each!(Float32 Float32x2 Float32x3 Float32x4 Uint32 Uint32x2 Uint32x3 Uint32x4 Sint32 Sint32x2 Sint32x3 Sint32x4
        Uint16x2 Uint16x4 Sint16x2 Sint16x4 Unorm16x2 Unorm16x4 Snorm16x2 Snorm16x4 Uint8x2 Uint8x4 Sint8x2 Sint8x4 Unorm8x2 Unorm8x4 Snorm8x2 Snorm8x4))
}

/// New objects, and the ones whose mesh someone changed.
#[allow(clippy::type_complexity)] // a system of Bevy
fn attach(mut cmd: Commands, lods: Res<AutoLods>, changed: Query<(Entity, &Mesh3d, Option<&Lods>), Changed<Mesh3d>>, all: Query<(Entity, &Mesh3d), Without<Lods>>) {
    for (e, m, l) in &changed {
        // The change of `choose` itself.
        if l.is_some_and(|l| l.shown == m.id()) { continue; }
        if lods.0.contains_key(&m.id()) { cmd.entity(e).insert(Lods::new(m)); } else if l.is_some() { cmd.entity(e).remove::<Lods>(); }
    }
    // Objects that were already there when the lists arrived.
    if lods.is_changed() { for (e, m) in &all { if lods.0.contains_key(&m.id()) { cmd.entity(e).insert(Lods::new(m)); } } }
}

/// What a camera sees: the size of a pixel next to it, and how much it grows with each meter (times what the quality lets).
struct Eye { at: Vec3, near: f32, grow: f32 }
impl Eye {
    /// The biggest error, in meters, that nobody sees in an object at this distance.
    fn hides(&self, center: Vec3, radius: f32) -> f32 { self.near + self.grow * (center.distance(self.at) - radius).max(0.0) }
}
#[allow(clippy::type_complexity)] // a system of Bevy
fn choose(lods: Res<AutoLods>, slim: Res<Slim>, quality: Option<Res<QualityLevel>>, cams: Query<(&Camera, &GlobalTransform, &Projection, Option<&RenderScale>), With<Camera3d>>,
    mut objects: Query<(&mut Mesh3d, &mut Lods, &GlobalTransform, Option<&Aabb>, Has<SkinnedMesh>, (Has<Exact>, Has<Lightmap>, Option<&Reach>))>) {
    let fine = pixels(quality.map_or(core::Quality::High, |q| q.0));
    let eyes: Vec<Eye> = cams.iter().filter(|c| c.0.is_active).filter_map(|(c, at, p, scale)| {
        let tall = c.physical_viewport_size()?.y as f32 * scale.map_or(1.0, |s| s.0);
        // Any kind of lens: what the picture divides the height by, next to the camera and for each meter away from it.
        let (m, half) = (p.get_clip_from_view(), tall * 0.5);
        let v = Eye { at: at.translation(), near: m.w_axis.w / (m.y_axis.y * half) * fine, grow: -m.z_axis.w / (m.y_axis.y * half) * fine };
        (v.near.is_finite() && v.grow.is_finite()).then_some(v)
    }).collect();
    if eyes.is_empty() { return; }
    for (mut mesh, mut l, at, aabb, bones, (exact, baked, moves)) in &mut objects {
        let Some(v) = lods.0.get(&l.whole.id()) else {
            // The model was read again and has no light versions now.
            if l.shown != l.whole.id() { mesh.0 = l.whole.clone(); (l.now, l.shown) = (0, l.whole.id()); }
            continue;
        };
        let a = at.affine();
        let (center, radius, scale) = match aabb {
            // The bones may also enlarge a mesh: its size in the world, against the one in the file, says how much.
            Some(b) if bones => { let r = b.half_extents.length() * longest(&a); (Vec3::from(b.center), r, r / v.half) }
            _ => { let s = longest(&a); (v.center, v.half * s, s) }
        };
        let hidden = eyes.iter().map(|e| e.hides(a.transform_point3(center), radius)).fold(f32::INFINITY, f32::min);
        // A lighter version moves in another way than the whole one: both have to be too small to see.
        let sway = moves.map_or(0.0, |r| r.meters);
        let upto = |room: f32| v.list.iter().rposition(|x| (x.0 * scale + sway) * room <= hidden).map_or(0, |i| i + 1);
        let mut want = if exact || baked { 0 } else { upto(1.0) };
        if want > l.now { want = upto(ROOM).max(l.now); }
        // After the model was read again, the version it shows may not be one of these.
        let next = if want == 0 { &l.whole } else { &v.list[want - 1].1 }.clone();
        // Still on its way to the video card: nothing would show.
        if next.id() == l.shown || want > 0 && slim.on_its_way(next.id()) { continue; }
        (l.now, l.shown) = (want, next.id());
        mesh.0 = next;
    }
}
/// How many times an object is bigger than its mesh, in the direction that grows most.
fn longest(a: &bevy::math::Affine3A) -> f32 { let m = &a.matrix3; m.x_axis.length_squared().max(m.y_axis.length_squared()).max(m.z_axis.length_squared()).sqrt() }

#[cfg(test)]
mod tests {
    use super::*;

    /// A grid of n x n squares, 1 meter each way.
    fn grid(n: u32) -> Mesh {
        let at = |i: u32| [(i % (n + 1)) as f32 / n as f32, 0.0, (i / (n + 1)) as f32 / n as f32];
        let p: Vec<[f32; 3]> = (0..(n + 1) * (n + 1)).map(at).collect();
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; p.len()])
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, p.iter().map(|p| [p[0], p[2]]).collect::<Vec<_>>()).with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, Uint16x4(vec![[1, 2, 3, 4]; p.len()]))
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p).with_inserted_indices(Indices::U32((0..n * n).flat_map(|q| { let a = q / n * (n + 1) + q % n; [a, a + n + 1, a + 1, a + 1, a + n + 1, a + n + 2] }).collect()))
    }
    use VertexAttributeValues::Uint16x4;

    #[test]
    fn a_light_version_has_only_its_points_with_all_they_had() {
        let whole = grid(4);
        let light = parts(&whole, &[(0.5, vec![0, 20, 4, 4, 20, 24])]).unwrap().pop().unwrap().1;
        assert_eq!(light.count_vertices(), 4);
        assert_eq!(light.indices().unwrap().iter().collect::<Vec<_>>(), [0, 1, 2, 2, 1, 3]);
        assert_eq!(light.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap(), [[0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0]]);
        assert_eq!(light.attributes().count(), whole.attributes().count());
        for odd in [vec![0, 1, 99], vec![]] { assert!(parts(&whole, &[(0.1, vec![0, 20, 4]), (0.5, odd)]).is_none(), "a point that is not there, or no triangle: no versions at all"); }
    }

    fn world() -> (App, AssetId<Mesh>, Entity, Entity) {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>().init_resource::<AutoLods>().init_resource::<Slim>().add_systems(Update, (attach, choose).chain());
        let h = app.world_mut().resource_mut::<Assets<Mesh>>().add(grid(4));
        let (w, id) = (app.world_mut(), h.id());
        let light = parts(&grid(4), &[(0.01, vec![0, 20, 4, 4, 20, 24]), (0.1, vec![0, 20, 4])]).unwrap();
        let light = light.into_iter().map(|(e, m)| (e, w.resource_mut::<Assets<Mesh>>().add(m))).collect();
        w.resource_mut::<AutoLods>().arrive(id, &grid(4), light);
        let mut camera = Camera::default();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo { physical_size: UVec2::new(1000, 1000), scale_factor: 1.0 });
        let c = w.spawn((Camera3d::default(), camera, Projection::Perspective(PerspectiveProjection { fov: std::f32::consts::FRAC_PI_2, ..default() }), GlobalTransform::IDENTITY)).id();
        let e = w.spawn((Mesh3d(h), GlobalTransform::IDENTITY)).id();
        (app, id, c, e)
    }

    #[test]
    fn the_version_follows_the_distance_to_the_camera() {
        let (mut app, id, c, e) = world();
        // 1000 pixels tall and 90 degrees: a pixel has 2 mm per meter of distance. The errors are 1 and 10 cm: from 5 and
        // 50 meters on, from the side of the object that is closer.
        let mut at = |d: f32, size: f32| {
            app.world_mut().entity_mut(e).insert(GlobalTransform::from(Transform::from_xyz(0.0, 0.0, -d).with_scale(Vec3::splat(size))));
            app.update();
            let w = app.world();
            let (m, l) = (w.get::<Mesh3d>(e).unwrap(), w.get::<Lods>(e).unwrap());
            assert_eq!(whole(m, Some(l)).id(), id);
            assert_eq!(l.now == 0, m.id() == id);
            l.now
        };
        assert_eq!([at(1.0, 1.0), at(6.3, 1.0), at(9.0, 1.0), at(6.3, 1.0), at(4.0, 1.0)], [0, 0, 1, 1, 0], "goes with room, and comes back without it");
        assert_eq!([at(40.0, 1.0), at(80.0, 1.0), at(80.0, 10.0), at(900.0, 10.0)], [1, 2, 1, 2], "a bigger object has a bigger error");
        // On the lower qualities, sooner.
        app.world_mut().insert_resource(QualityLevel(core::Quality::Low));
        app.world_mut().entity_mut(e).insert(GlobalTransform::from_xyz(0.0, 0.0, -30.0));
        app.update();
        assert_eq!(app.world().get::<Lods>(e).unwrap().now, 2);
        // The nearest camera rules; one that is off does not count.
        let mut near = Camera::default();
        near.computed.target_info = Some(bevy::camera::RenderTargetInfo { physical_size: UVec2::new(1000, 1000), scale_factor: 1.0 });
        let n = app.world_mut().spawn((Camera3d::default(), near, Projection::default(), GlobalTransform::from_xyz(0.0, 0.0, -29.0))).id();
        app.update();
        assert_eq!(app.world().get::<Lods>(e).unwrap().now, 0);
        app.world_mut().get_mut::<Camera>(n).unwrap().is_active = false;
        app.update();
        assert_eq!(app.world().get::<Lods>(e).unwrap().now, 2);
        // A decal on it: always whole.
        app.world_mut().entity_mut(e).insert(Exact);
        app.update();
        assert_eq!(app.world().get::<Lods>(e).unwrap().now, 0);
        app.world_mut().entity_mut(e).remove::<Exact>();
        app.update();
        assert_eq!(app.world().get::<Lods>(e).unwrap().now, 2);
        // Wind that moves its points 10 cm: as far as 10 cm and the error of the version still show, it is whole.
        app.world_mut().insert_resource(QualityLevel(core::Quality::High));
        app.world_mut().entity_mut(e).insert(Reach { meters: 0.1, of: None });
        let mut sway = |d: f32| { app.world_mut().entity_mut(e).insert(GlobalTransform::from_xyz(0.0, 0.0, -d)); app.update(); app.world().get::<Lods>(e).unwrap().now };
        assert_eq!([sway(45.0), sway(70.0), sway(130.0), sway(40.0)], [0, 1, 2, 0]);
        app.world_mut().entity_mut(e).remove::<Reach>().insert(GlobalTransform::from_xyz(0.0, 0.0, -130.0));
        app.update();
        // Without any camera, it stays as it is.
        app.world_mut().get_mut::<Camera>(c).unwrap().is_active = false;
        app.update();
        assert_eq!(app.world().get::<Lods>(e).unwrap().now, 2);
    }

    #[test]
    fn a_mesh_that_changes_takes_its_versions_with_it() {
        let (mut app, id, _, e) = world();
        app.world_mut().entity_mut(e).insert(GlobalTransform::from_xyz(0.0, 0.0, -200.0));
        app.update();
        assert_eq!(app.world().get::<Lods>(e).unwrap().now, 2);
        // The file was read again, without versions.
        app.world_mut().resource_mut::<AutoLods>().leave(id);
        app.update();
        assert_eq!(app.world().get::<Mesh3d>(e).unwrap().id(), id);
        // And again, with other versions: the old one that it showed is not there any more.
        let mut turn = |error: f32| {
            let w = app.world_mut();
            let light = parts(&grid(4), &[(error, vec![0, 20, 4])]).unwrap().into_iter().map(|(e, m)| (e, w.resource_mut::<Assets<Mesh>>().add(m))).collect::<Vec<_>>();
            let new = light[0].1.id();
            w.resource_mut::<AutoLods>().arrive(id, &grid(4), light);
            app.update();
            (app.world().get::<Mesh3d>(e).unwrap().id(), new)
        };
        for error in [0.1, 0.2] { let (shown, new) = turn(error); assert_eq!(shown, new); }
        // Someone gives the object another mesh.
        let other = app.world_mut().resource_mut::<Assets<Mesh>>().add(grid(1));
        app.world_mut().get_mut::<Mesh3d>(e).unwrap().0 = other.clone();
        app.update();
        assert!(app.world().get::<Lods>(e).is_none() && app.world().get::<Mesh3d>(e).unwrap().id() == other.id());
    }
}
