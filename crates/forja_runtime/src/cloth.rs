//! Cloth (U7): a sheet of points (flag, cape, curtain) that falls, swings in the wind and wraps around spheres and
//! capsules of the character. Position-based (Verlet): each step moves the points, then pulls each link back to its
//! length a few times. The fixed points follow the object every frame, so a cape on a character's back goes with it.
//!
//! Light: 400 points (20 × 20) are about 1 600 links and cost well under half a millisecond. Runs on the game clock
//! (paused game = still cloth) and draws itself (its own mesh, both sides).
use crate::*;
use bevy::{asset::RenderAssetUsages, mesh::{Indices, PrimitiveTopology}};

/// Steps per second: two per 60 Hz frame keep a 20 × 20 cloth from stretching.
const HZ: f32 = 120.0;
/// Times each link is pulled back per step.
const PASSES: usize = 4;
/// Distance kept from what the cloth touches, meters.
const SKIN: f32 = 0.02;

#[derive(Component)]
pub struct Sheet {
    pub def: core::physics::Cloth,
    /// Wind the script set (replaces the scene's).
    pub wind: Vec3,
    /// Fixed points held. Off = the whole cloth falls free.
    pub held: bool,
    w: usize,
    h: usize,
    /// Position now and one step ago, in the world.
    pos: Vec<Vec3>,
    prev: Vec<Vec3>,
    /// Where each point sits on the object (fixed points follow it).
    rest: Vec<Vec3>,
    links: Vec<(u32, u32, f32)>,
    mesh: Handle<Mesh>,
    clock: f32,
    debt: f32,
    started: bool,
}

/// The drawn sheet (child of the object).
#[derive(Component)]
pub struct Drawn;

pub fn plugin(app: &mut App) {
    app.add_systems(PostUpdate, step.after(bevy::transform::TransformSystems::Propagate).before(bevy::camera::visibility::VisibilitySystems::CheckVisibility));
}

/// Puts the cloth on an object (scene load or live change).
pub fn attach(world: &mut World, e: Entity, def: &core::physics::Cloth) {
    detach(world, e);
    let mut sheet = Sheet::new(def);
    sheet.mesh = world.resource_mut::<Assets<Mesh>>().add(grid(&sheet.rest, sheet.w, sheet.h));
    if let Some(t) = &def.texture { crate::thrift::need(world, t, &[crate::thrift::Need::Mips]); }
    let texture = def.texture.as_ref().map(|t| world.resource::<AssetServer>().load(t.clone()));
    let mat = world.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial {
        base_color: spawn::color(&def.color), base_color_texture: texture, double_sided: true, cull_mode: None, perceptual_roughness: 0.9, ..default()
    });
    world.spawn((Drawn, Name::new("cloth"), Mesh3d(sheet.mesh.clone()), MeshMaterial3d(mat), Transform::default(), Visibility::Inherited, ChildOf(e)));
    world.entity_mut(e).insert(sheet);
}

impl Sheet {
    pub fn new(def: &core::physics::Cloth) -> Self {
        let (w, h) = def.grid();
        let (dx, dy) = (def.size[0].max(0.01) / (w - 1) as f32, def.size[1].max(0.01) / (h - 1) as f32);
        let rest: Vec<Vec3> = (0..h).flat_map(|r| (0..w).map(move |c| Vec3::new(c as f32 * dx - def.size[0] * 0.5, -(r as f32) * dy, 0.0))).collect();
        let at = |c: usize, r: usize| (r * w + c) as u32;
        let mut links = vec![];
        for r in 0..h {
            for c in 0..w {
                // Sides, diagonals (shear) and two apart (bending).
                for (dc, dr) in [(1, 0), (0, 1), (1, 1), (2, 0), (0, 2)] {
                    if c + dc < w && r + dr < h { links.push((at(c, r), at(c + dc, r + dr), 0.0)); }
                }
                if c >= 1 && r + 1 < h { links.push((at(c, r), at(c - 1, r + 1), 0.0)); }
            }
        }
        for l in &mut links { l.2 = rest[l.0 as usize].distance(rest[l.1 as usize]); }
        let n = rest.len();
        Sheet { def: def.clone(), wind: Vec3::from(def.wind), held: true, w, h, pos: vec![Vec3::ZERO; n], prev: vec![Vec3::ZERO; n], rest, links, mesh: Handle::default(), clock: 0.0, debt: 0.0, started: false }
    }
}

pub fn detach(world: &mut World, e: Entity) {
    let old: Vec<Entity> = world.get::<Children>(e).map(|c| c.iter().filter(|k| world.get::<Drawn>(*k).is_some()).collect()).unwrap_or_default();
    for k in old { world.entity_mut(k).despawn(); }
    if let Ok(mut w) = world.get_entity_mut(e) { w.remove::<Sheet>(); }
}

/// Script: wind on this cloth, m/s in the world.
pub fn set_wind(world: &mut World, id: &str, v: Vec3) { if let Some(mut s) = sheet(world, id) { s.wind = v; } }
/// Script: holds or lets go the fixed points.
pub fn pin(world: &mut World, id: &str, on: bool) { if let Some(mut s) = sheet(world, id) { s.held = on; } }
fn sheet<'w>(world: &'w mut World, id: &str) -> Option<Mut<'w, Sheet>> {
    let e = world.resource::<Index>().0.get(id).copied()?;
    world.get_mut::<Sheet>(e)
}

fn grid(rest: &[Vec3], w: usize, h: usize) -> Mesh {
    let uv: Vec<[f32; 2]> = (0..h).flat_map(|r| (0..w).map(move |c| [c as f32 / (w - 1) as f32, r as f32 / (h - 1) as f32])).collect();
    let mut ix = Vec::with_capacity((w - 1) * (h - 1) * 6);
    for r in 0..h - 1 { for c in 0..w - 1 {
        let a = (r * w + c) as u32;
        ix.extend([a, a + w as u32, a + 1, a + 1, a + w as u32, a + w as u32 + 1]);
    } }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, rest.iter().map(|p| p.to_array()).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; rest.len()])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_indices(Indices::U32(ix))
}

/// Something the cloth goes around: sphere (a == b) or capsule, in the world.
#[derive(Clone, Copy, Debug)]
pub struct Round { pub a: Vec3, pub b: Vec3, pub r: f32 }

fn rounds(world_colliders: &Query<(&avian3d::prelude::Collider, &GlobalTransform)>, ix: &Index, ids: &[String]) -> Vec<Round> {
    ids.iter().filter_map(|id| {
        let (c, g) = world_colliders.get(*ix.0.get(id)?).ok()?;
        let s = c.shape_scaled();
        let (scale, rot, at) = g.to_scale_rotation_translation();
        if let Some(b) = s.as_ball() { return Some(Round { a: at, b: at, r: b.radius * scale.max_element() }); }
        let cap = s.as_capsule()?;
        let (a, b) = (cap.segment.a, cap.segment.b);
        Some(Round { a: at + rot * a, b: at + rot * b, r: cap.radius })
    }).collect()
}

/// Pushes a point out of a sphere or capsule.
pub fn push_out(p: Vec3, o: &Round) -> Vec3 {
    let ab = o.b - o.a;
    let t = if ab.length_squared() < 1e-8 { 0.0 } else { ((p - o.a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) };
    let c = o.a + ab * t;
    let d = p - c;
    let r = o.r + SKIN;
    if d.length_squared() >= r * r { return p; }
    c + d.try_normalize().unwrap_or(Vec3::Y) * r
}

impl Sheet {
    fn pinned(&self, i: usize) -> bool { self.held && self.def.pinned(i % self.w, i / self.w) }

    /// One step of `dt` seconds. `place` turns a rest point into the world (the object's transform).
    pub fn tick(&mut self, dt: f32, place: impl Fn(Vec3) -> Vec3, wind: Vec3, rounds: &[Round]) {
        let n = self.pos.len();
        if !self.started {
            // A few millimeters out of the plane: a perfectly flat sheet could only stretch to hang, never fold.
            for i in 0..n { self.pos[i] = place(self.rest[i] + Vec3::Z * (((i * 7919) % 13) as f32 / 13.0 - 0.5) * 0.004); }
            self.prev.clone_from(&self.pos);
            self.started = true;
        }
        let m = (self.def.mass / n as f32).max(1e-4);
        // Wind on each triangle, along its normal, by its area: a cloth facing the wind takes it all, edge-on nothing.
        let mut force = vec![Vec3::new(0.0, -9.81 * m, 0.0); n];
        if wind != Vec3::ZERO {
            let (w, h) = (self.w, self.h);
            for r in 0..h - 1 { for c in 0..w - 1 {
                let a = r * w + c;
                for t in [[a, a + w, a + 1], [a + 1, a + w, a + w + 1]] {
                    let (p0, p1, p2) = (self.pos[t[0]], self.pos[t[1]], self.pos[t[2]]);
                    let cross = (p1 - p0).cross(p2 - p0);
                    let area = cross.length() * 0.5;
                    let Some(nrm) = cross.try_normalize() else { continue };
                    let vel = ((p0 - self.prev[t[0]]) + (p1 - self.prev[t[1]]) + (p2 - self.prev[t[2]])) / (3.0 * dt);
                    let rel = wind - vel;
                    let along = rel.dot(nrm);
                    // Pressure on the face, plus a little drag along it: wind running along a hanging flag still
                    // pulls it out straight.
                    let side = rel - nrm * along;
                    let f = (nrm * (0.6 * area * along * along.abs()) + side * (0.12 * area * side.length())) / 3.0;
                    for k in t { force[k] += f; }
                }
            } }
        }
        let damp = 0.995;
        for i in 0..n {
            if self.pinned(i) { let to = place(self.rest[i]); self.prev[i] = to; self.pos[i] = to; continue; }
            let v = (self.pos[i] - self.prev[i]) * damp;
            self.prev[i] = self.pos[i];
            self.pos[i] += v + force[i] / m * dt * dt;
        }
        let k = self.def.stiffness.clamp(0.05, 1.0);
        for _ in 0..PASSES {
            for &(a, b, len) in &self.links {
                let (a, b) = (a as usize, b as usize);
                let (fa, fb) = (self.pinned(a), self.pinned(b));
                if fa && fb { continue; }
                let d = self.pos[b] - self.pos[a];
                let l = d.length();
                if l < 1e-6 { continue; }
                let fix = d * ((l - len) / l * k);
                match (fa, fb) {
                    (true, _) => self.pos[b] -= fix,
                    (_, true) => self.pos[a] += fix,
                    _ => { self.pos[a] += fix * 0.5; self.pos[b] -= fix * 0.5; }
                }
            }
            for o in rounds { for (i, p) in self.pos.iter_mut().enumerate() { if !(self.held && self.def.pinned(i % self.w, i / self.w)) { *p = push_out(*p, o); } } }
        }
    }

    /// Points in the world, row by row from the top.
    pub fn points(&self) -> &[Vec3] { &self.pos }
}

fn step(mut q: Query<(&mut Sheet, &GlobalTransform, &Children)>, drawn: Query<(), With<Drawn>>, colliders: Query<(&avian3d::prelude::Collider, &GlobalTransform)>,
    ix: Res<Index>, time: Res<Time<Virtual>>, mut meshes: ResMut<Assets<Mesh>>) {
    let dt = time.delta_secs();
    if dt <= 0.0 { return; }
    for (mut s, g, kids) in &mut q {
        if !kids.iter().any(|k| drawn.contains(k)) { continue; }
        let around = rounds(&colliders, &ix, &s.def.colliders);
        let affine = g.affine();
        s.debt = (s.debt + dt).min(4.0 / HZ);
        while s.debt >= 1.0 / HZ {
            s.debt -= 1.0 / HZ;
            s.clock += 1.0 / HZ;
            let t = s.clock;
            let gust = 1.0 + s.def.gust.clamp(0.0, 1.0) * (0.6 * (t * 1.3).sin() + 0.4 * (t * 3.1 + 1.7).sin());
            let wind = s.wind * gust;
            s.tick(1.0 / HZ, |p| affine.transform_point3(p), wind, &around);
        }
        // The mesh is drawn in the object's space.
        let back = affine.inverse();
        let local: Vec<Vec3> = s.pos.iter().map(|p| back.transform_point3(*p)).collect();
        let (w, h) = (s.w, s.h);
        let mut normals = vec![Vec3::ZERO; local.len()];
        for r in 0..h - 1 { for c in 0..w - 1 {
            let a = r * w + c;
            for t in [[a, a + w, a + 1], [a + 1, a + w, a + w + 1]] {
                let n = (local[t[1]] - local[t[0]]).cross(local[t[2]] - local[t[0]]);
                for k in t { normals[k] += n; }
            }
        } }
        if let Some(mut m) = meshes.get_mut(&s.mesh) {
            m.insert_attribute(Mesh::ATTRIBUTE_POSITION, local.iter().map(|p| p.to_array()).collect::<Vec<_>>());
            m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals.iter().map(|n| n.try_normalize().unwrap_or(Vec3::Z).to_array()).collect::<Vec<_>>());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(def: core::physics::Cloth) -> Sheet { Sheet::new(&def) }

    #[test]
    fn curtain_hangs_without_stretching() {
        let mut s = sheet(core::physics::Cloth { size: [1.0, 1.0], points: [12, 12], ..default() });
        for _ in 0..240 { s.tick(1.0 / HZ, |p| p, Vec3::ZERO, &[]); }
        let bottom = s.points()[11 * 12 + 6];
        assert!(bottom.y < -0.9 && bottom.y > -1.12, "{bottom}");
        assert!(s.points()[..12].iter().all(|p| p.y.abs() < 1e-5), "the top row stays on the object");
    }

    #[test]
    fn flag_flies_in_the_wind() {
        let def = core::physics::Cloth { size: [1.5, 1.0], points: [16, 10], pin: core::physics::ClothPin::Left, ..default() };
        let (mut calm, mut windy) = (sheet(def.clone()), sheet(def));
        for _ in 0..480 { calm.tick(1.0 / HZ, |p| p, Vec3::ZERO, &[]); windy.tick(1.0 / HZ, |p| p, Vec3::new(8.0, 0.0, 0.0), &[]); }
        // Top corner of the free edge: hangs down by the pole without wind, flies out straight with it.
        let (c, w) = (calm.points()[15], windy.points()[15]);
        assert!(c.y < -0.6 && c.x < 0.0, "without wind it hangs: {c}");
        assert!(w.y > -0.3 && w.x > 0.6, "with wind it flies: {w}");
    }

    #[test]
    fn cape_goes_around_a_sphere() {
        let ball = Round { a: Vec3::new(0.0, -0.6, 0.0), b: Vec3::new(0.0, -0.6, 0.0), r: 0.3 };
        let mut s = sheet(core::physics::Cloth { size: [0.8, 1.2], points: [10, 14], ..default() });
        for _ in 0..240 { s.tick(1.0 / HZ, |p| p, Vec3::ZERO, &[ball]); }
        assert!(s.points().iter().all(|p| p.distance(ball.a) >= ball.r), "no point inside the sphere");
    }

    /// Cost of a 20 × 20 cape with two spheres, per 60 Hz frame (2 steps). LEVE goal: < 0.5 ms.
    /// `cargo test -p forja_runtime --lib cloth::tests::cost -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn cost() {
        let balls = [Round { a: Vec3::new(0.0, -0.4, -0.2), b: Vec3::new(0.0, -0.9, -0.2), r: 0.2 }, Round { a: Vec3::new(0.0, -0.3, -0.1), b: Vec3::new(0.0, -0.3, -0.1), r: 0.15 }];
        let mut s = sheet(core::physics::Cloth { size: [0.8, 1.0], points: [20, 20], ..default() });
        for _ in 0..120 { s.tick(1.0 / HZ, |p| p, Vec3::new(0.0, 0.0, -3.0), &balls); }
        let t = std::time::Instant::now();
        for _ in 0..1200 { s.tick(1.0 / HZ, |p| p, Vec3::new(0.0, 0.0, -3.0), &balls); }
        println!("cloth 20x20: {:.3} ms per frame", t.elapsed().as_secs_f64() * 1000.0 / 600.0);
    }

    #[test]
    fn capsule_pushes_points_out() {
        let o = Round { a: Vec3::ZERO, b: Vec3::Y, r: 0.5 };
        let p = push_out(Vec3::new(0.1, 0.5, 0.0), &o);
        assert!((p.distance(Vec3::new(0.0, 0.5, 0.0)) - (0.5 + SKIN)).abs() < 1e-4, "{p}");
        assert_eq!(push_out(Vec3::new(2.0, 0.5, 0.0), &o), Vec3::new(2.0, 0.5, 0.0));
    }
}
