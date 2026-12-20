//! What is completely behind something solid is not drawn (`settings.occlusion`).
//!
//! On every frame the processor draws the walls that cover most of the screen in a small picture that has only depths, and asks
//! it for the box of each object that the camera would draw. An object that is completely behind leaves the list of that
//! camera in this same frame, before the video card hears of it. Nothing is prepared before, nothing comes a frame late, and it
//! works on every video card, on phones and in the browser.
//!
//! - `Wall`: the biggest triangles of a mesh, in groups of neighbors. The mesh of a model gives them when it arrives
//!   (thrift.rs), a shape of the engine the first time that a camera sees it.
//! - `Picture`: the small picture. A box is asked with a margin of half a point to each side and 1% nearer, and what touches the
//!   camera always shows. It moves by a part of a point from frame to frame, so that a gap between two walls never gets lost.
//! - `look`: chooses the groups that cover most of the screen, which do the hiding (`BUDGET`). A part of the list is looked at on
//!   each frame to find better ones. Where nothing hides anything it sleeps most of the time.
//! - `Question`: the walls and the boxes of a camera. Another thread draws the picture and answers while the game goes on. The
//!   thread that draws the frame takes what is hidden out of the list of the camera before it prepares anything (`leave_out`):
//!   the game never waits for the answer.
//!
//! Only solid things hide: nothing with holes or see-through, with bones, moved by its shader, or mixing with another version of
//! itself. The shadows have their own lists (a hidden object goes on casting its shadow), and for the rest of the game the
//! object is still in view: animations and scripts do not stop.
use crate::{auto_lod::Lods, wgsl::{ProjectMaterial, Reach}, *};
use bevy::{camera::{primitives::Aabb, visibility::{DynamicSkinnedMeshBounds, NoFrustumCulling, VisibilityRange, VisibilitySystems, VisibleEntities}}, ecs::entity::EntityHashMap, math::{Affine3A, Vec3A},
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues, morph::MeshMorphWeights, skinning::SkinnedMesh}, tasks::ComputeTaskPool,
    render::{ExtractSchedule, MainWorld, Render, RenderApp, RenderSystems, render_resource::Face, sync_world::MainEntity, view::{RenderExtractedVisibleEntities, collect_visible_cpu_culled_entities}}};
use std::{any::TypeId, ops::Range, sync::{Arc, Condvar, Mutex}};

/// Triangles in a group.
const GROUP: usize = 32;
/// A wall is made of the biggest triangles of the mesh, until they have this much of its surface, and of no more than these.
const SHARE: f64 = 0.9;
const MOST: usize = 512;
/// Triangles that go in the small picture on each frame.
const BUDGET: usize = 2048;
/// An object leaves when it was behind something for more than this many frames in a row, and comes back at once.
const WAIT: u8 = 4;
/// Where the small picture is on each of those frames, in points. What shows only through a gap between two walls, thinner than
/// a point, is seen from one of these places, and stays.
const PLACES: [[f32; 2]; WAIT as usize] = [[-0.375, -0.375], [0.125, -0.125], [-0.125, 0.375], [0.375, 0.125]];
/// A camera that draws fewer objects than this goes without it: there is little to win.
const LEAST: usize = 48;
/// A camera looks for what hides best in one of these parts of its list on each frame.
const TURNS: usize = 8;
/// Where less than this part of the list is hidden after a while (`LOOK`, in frames), it sleeps for `SLEEP` frames and then
/// looks again.
const WORTH: f32 = 0.04;
const LOOK: u32 = 32;
const SLEEP: u32 = 120;

/// How many points the small picture has, whatever the shape of the screen.
const POINTS: f32 = 36_864.0;
/// Side of a tile, in points.
const TILE: usize = 8;
/// What is behind has to be this much farther than what hides it.
const FARTHER: f32 = 1.01;
/// The edge of what hides may be this far from where it really is, in points of the small picture.
const EDGE: f32 = 0.5;

/// On a camera that leaves out what is hidden.
#[derive(Component)]
pub(crate) struct Hides;
/// What the settings of the scene say about it.
pub(crate) fn camera(w: &mut EntityWorldMut, on: bool) { if on { w.insert(Hides); } else { w.remove::<Hides>(); } }

/// `FORJA_X_HIDDEN`, only to measure and to compare photos.
#[derive(Resource, Clone, Copy, PartialEq, Default)]
pub(crate) enum Way {
    #[default]
    Game,
    /// `0`: everything is there and nothing is left out, so that the game plays the same.
    Off,
    /// `now`: nothing waits for other frames and nothing sleeps. Each frame stands by itself.
    Now,
}

pub fn plugin(app: &mut App) {
    let way = match std::env::var("FORJA_X_HIDDEN").as_deref() { Ok("0") => Way::Off, Ok("now") => Way::Now, _ => Way::Game };
    app.init_resource::<Walls>().init_resource::<Cut>().insert_resource(way)
        .add_systems(PostUpdate, (changed, look.run_if(not(resource_exists::<EditMode>))).chain().after(VisibilitySystems::CheckVisibility).after(thrift::models)
            .before(cull::count).run_if(|b: Res<thrift::Blind>| !b.0));
    if let Some(r) = app.get_sub_app_mut(RenderApp) {
        r.init_resource::<Answers>().add_systems(ExtractSchedule, hand_over)
            .add_systems(Render, leave_out.in_set(RenderSystems::PrepareAssets).before(collect_visible_cpu_culled_entities));
    }
}

/// What hides, by the whole mesh. None = nothing of it hides.
#[derive(Resource, Default)]
pub(crate) struct Walls(HashMap<AssetId<Mesh>, Option<Arc<Wall>>>);
impl Walls {
    pub(crate) fn arrive(&mut self, id: AssetId<Mesh>, wall: Option<Wall>) { self.0.insert(id, wall.map(Arc::new)); }
    pub(crate) fn leave(&mut self, id: AssetId<Mesh>) { self.0.remove(&id); }
}
/// A mesh that someone changes while the game runs (cloth, a script) is not a wall. The ones from files have their own way.
fn changed(mut ev: MessageReader<AssetEvent<Mesh>>, mut walls: ResMut<Walls>, slim: Res<thrift::Slim>) {
    for e in ev.read() { match e {
        AssetEvent::Modified { id } if !slim.has(*id) => walls.arrive(*id, None),
        AssetEvent::Removed { id } => walls.leave(*id),
        _ => {}
    } }
}

/// The biggest triangles of a mesh.
#[derive(Debug, PartialEq)]
pub(crate) struct Wall { groups: Vec<Group>, points: Vec<[i16; 3]>, triangles: Vec<[u8; 3]>, center: Vec3A, half: Vec3A,
    /// How much surface the group that has the most shows to one side.
    most: f32 }
/// Triangles next to each other.
#[derive(Debug, PartialEq)]
struct Group {
    /// The box that its points are counted from.
    center: Vec3A, half: Vec3A,
    /// How much surface it shows to who is on the side of x, of y and of z, and on the other side of each.
    shows: [Vec3A; 2],
    points: Range<u16>, triangles: Range<u16>,
}

impl Wall {
    /// None = only small pieces, or not a plain list of triangles.
    pub(crate) fn of(m: &Mesh) -> Option<Self> {
        let has = |a| m.try_contains_attribute(a).unwrap_or(true);
        if m.primitive_topology() != PrimitiveTopology::TriangleList || has(Mesh::ATTRIBUTE_JOINT_INDEX) || has(scatter::PLACE) || m.try_has_morph_targets().unwrap_or(true) { return None; }
        let Ok(VertexAttributeValues::Float32x3(points)) = m.try_attribute(Mesh::ATTRIBUTE_POSITION) else { return None };
        match m.try_indices_option().ok()? {
            Some(Indices::U16(i)) => Self::build(points, i.as_chunks::<3>().0.iter().map(|t| t.map(u32::from))),
            Some(Indices::U32(i)) => Self::build(points, i.as_chunks::<3>().0.iter().copied()),
            None => Self::build(points, (0..points.len() as u32 / 3).map(|i| [i * 3, i * 3 + 1, i * 3 + 2])),
        }
    }
    fn build(points: &[[f32; 3]], triangles: impl Iterator<Item = [u32; 3]> + Clone) -> Option<Self> {
        let corners = |t: [u32; 3]| Some([Vec3A::from(*points.get(t[0] as usize)?), Vec3A::from(*points.get(t[1] as usize)?), Vec3A::from(*points.get(t[2] as usize)?)]);
        let normal = |[a, b, c]: [Vec3A; 3]| (b - a).cross(c - a) * 0.5;
        // How much surface the triangles of each size have: from the biggest down, until it is enough.
        let mut sizes = vec![(0.0f64, 0usize); 512];
        let size = |n: Vec3A| (n.length_squared().to_bits() >> 22) as usize;
        for t in triangles.clone() { let n = normal(corners(t)?); if n.is_finite() { let s = &mut sizes[size(n)]; *s = (s.0 + n.length() as f64, s.1 + 1); } }
        let all: f64 = sizes.iter().map(|s| s.0).sum();
        let (mut surface, mut count, mut least) = (0.0, 0, usize::MAX);
        for (k, s) in sizes.iter().enumerate().skip(1).rev().filter(|(_, s)| s.1 > 0) {
            if surface >= all * SHARE || count + s.1 > MOST { break; }
            (surface, count, least) = (surface + s.0, count + s.1, k);
        }
        // Too many pieces of the same size: what fits would be full of holes.
        if surface < all * 0.2 { return None; }
        let big = triangles.filter_map(corners).filter(|t| { let n = normal(*t); n.is_finite() && size(n) >= least });
        let (lo, hi) = big.clone().flatten().fold((Vec3A::MAX, Vec3A::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
        // Neighbors in space are neighbors in the list (Morton's order).
        let to = 1023.0 / (hi - lo).max_element().max(1e-9);
        let mut list: Vec<(u32, [Vec3A; 3])> = big.map(|t| { let c = ((t[0] + t[1] + t[2]) / 3.0 - lo) * to; (apart(c.x as u32) | apart(c.y as u32) << 1 | apart(c.z as u32) << 2, t) }).collect();
        list.sort_by_key(|t| t.0);
        let mut w = Wall { groups: vec![], points: vec![], triangles: vec![], center: (lo + hi) * 0.5, half: (hi - lo) * 0.5, most: 0.0 };
        for part in list.chunks(GROUP) {
            let (lo, hi) = part.iter().flat_map(|t| t.1).fold((Vec3A::MAX, Vec3A::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
            let (center, half) = ((lo + hi) * 0.5, ((hi - lo) * 0.5).max(Vec3A::splat(1e-6)));
            let (first, from) = (w.points.len(), w.triangles.len());
            let mut shows = [Vec3A::ZERO; 2];
            for (_, t) in part {
                let n = normal(*t);
                shows = [shows[0] + n.max(Vec3A::ZERO), shows[1] + (-n).max(Vec3A::ZERO)];
                let t = t.map(|p| {
                    let p = ((p - center) / half * 32767.0).round().to_array().map(|v| v as i16);
                    w.points[first..].iter().position(|q| *q == p).unwrap_or_else(|| { w.points.push(p); w.points.len() - 1 - first }) as u8
                });
                w.triangles.push(t);
            }
            w.most = w.most.max(shows[0].max(shows[1]).max_element());
            w.groups.push(Group { center, half, shows, points: first as u16..w.points.len() as u16, triangles: from as u16..w.triangles.len() as u16 });
        }
        w.points.shrink_to_fit();
        w.triangles.shrink_to_fit();
        w.groups.shrink_to_fit();
        (!w.groups.is_empty()).then_some(w)
    }
    /// The points and the triangles of a group, and the way from the box that they are counted from to the mesh.
    fn part(&self, g: &Group) -> (Affine3A, &[[i16; 3]], &[[u8; 3]]) {
        let all = |r: &Range<u16>| usize::from(r.start)..usize::from(r.end);
        (Affine3A::from_scale_rotation_translation(Vec3::from(g.half) / 32767.0, Quat::IDENTITY, g.center.into()), &self.points[all(&g.points)], &self.triangles[all(&g.triangles)])
    }
}
/// The bits of a number up to 1023, with two free places after each one.
fn apart(v: u32) -> u32 {
    let v = v.min(1023);
    let v = (v | v << 16) & 0x0300_00ff;
    let v = (v | v << 8) & 0x0300_f00f;
    let v = (v | v << 4) & 0x030c_30c3;
    (v | v << 2) & 0x0924_9249
}

/// A small picture of how near the solid things are, drawn by the processor. Each point keeps the depth of the nearest one the
/// way the graphics card counts it: bigger is nearer, and 0 is as far as it goes.
#[derive(Default)]
struct Picture {
    wide: usize, tall: usize, near: Vec<f32>,
    /// The farthest point of each tile: a tile that hides, hides everywhere.
    tiles: Vec<f32>,
    /// The points of the group being drawn: where they are on the picture, and before the division.
    flat: Vec<Vec3A>, clip: Vec<Vec4>,
}
impl Picture {
    /// Nothing drawn yet. `aspect`: how much wider than tall the screen is.
    fn start(&mut self, aspect: f32) {
        let wide = (POINTS * aspect.clamp(0.1, 10.0)).sqrt();
        let round = |v: f32| ((v / TILE as f32).round() as usize).max(1) * TILE;
        (self.wide, self.tall) = (round(wide), round(POINTS / wide));
        self.near.clear();
        self.near.resize(self.wide * self.tall, 0.0);
    }

    /// Puts the whole picture this far to the side and up, in points.
    fn moved(&self, [x, y]: [f32; 2]) -> Mat4 { Mat4::from_translation(Vec3::new(x * 2.0 / self.wide as f32, y * 2.0 / self.tall as f32, 0.0)) }

    /// Draws a group. `clip`: from the box of its points to what the camera sees. `both`: it is seen from behind too.
    fn draw(&mut self, clip: &Mat4, points: &[[i16; 3]], triangles: &[[u8; 3]], both: bool) {
        let half = Vec3A::new(self.wide as f32 * 0.5, self.tall as f32 * -0.5, 1.0);
        let middle = Vec3A::new(half.x, -half.y, 0.0);
        let (mut flat, mut seen) = (std::mem::take(&mut self.flat), std::mem::take(&mut self.clip));
        flat.clear();
        seen.clear();
        // In front of the camera's near side, where the division makes sense.
        let mut all = true;
        for p in points {
            let p = clip.x_axis * p[0] as f32 + clip.y_axis * p[1] as f32 + clip.z_axis * p[2] as f32 + clip.w_axis;
            all &= p.z < p.w;
            seen.push(p);
            flat.push(Vec3A::from_vec4(p / p.w) * half + middle);
        }
        for t in triangles {
            let t = t.map(usize::from);
            if all || t.iter().all(|i| seen[*i].z < seen[*i].w) { self.triangle(t.map(|i| flat[i]), both); continue; }
            // Cut by the near side: what is left has three or four corners.
            let mut left = [Vec3A::ZERO; 4];
            let mut n = 0;
            for k in 0..3 {
                let (a, b) = (seen[t[k]], seen[t[(k + 1) % 3]]);
                let (da, db) = (a.w - a.z, b.w - b.z);
                let mut add = |p: Vec4| { left[n] = Vec3A::from_vec4(p / p.w) * half + middle; n += 1; };
                if da > 0.0 { add(a); }
                if (da > 0.0) != (db > 0.0) { add(a + (b - a) * (da / (da - db))); }
            }
            if n >= 3 { self.triangle([left[0], left[1], left[2]], both); }
            if n == 4 { self.triangle([left[0], left[2], left[3]], both); }
        }
        (self.flat, self.clip) = (flat, seen);
    }

    /// One triangle: x to the right and y down, in points of the picture, and z = how near.
    fn triangle(&mut self, [a, b, c]: [Vec3A; 3], both: bool) {
        let (ab, ac) = (b - a, c - a);
        let area = ab.x * ac.y - ab.y * ac.x;
        // Seen from the front the corners go around to the left; here y goes down, so that is a negative area.
        if !(area < 0.0 || both && area > 0.0) || !area.is_finite() { return; }
        let (lo, hi) = (a.min(b).min(c), a.max(b).max(c));
        let (top, bottom) = ((lo.y - 0.5).ceil().max(0.0), (hi.y - 0.5).floor().min(self.tall as f32 - 1.0));
        let (left, right) = ((lo.x - 0.5).ceil().max(0.0), (hi.x - 0.5).floor().min(self.wide as f32 - 1.0));
        if top > bottom || left > right { return; }
        let one = 1.0 / area;
        let (dx, dy) = ((ab.z * ac.y - ac.z * ab.y) * one, (ac.z * ab.x - ab.z * ac.x) * one);
        // The sides that the inside is to the right of, and the ones that it is to the left of: where each one starts, and how much
        // it goes to the side in a line. No more than two of each: the ones that are missing stay out of the way. The same side of
        // the neighbor triangle gives exactly the same numbers, so no point is lost between the two.
        let (mut lefts, mut rights) = ([(f32::MIN, 0.0); 2], [(f32::MAX, 0.0); 2]);
        let (mut l, mut r) = (0, 0);
        for (p, q) in [(a, b), (b, c), (c, a)] {
            let (u, v) = if (p.y, p.x) <= (q.y, q.x) { (p, q) } else { (q, p) };
            let slope = (v.x - u.x) / (v.y - u.y);
            if !slope.is_finite() { continue; }
            let side = (u.x - u.y * slope, slope);
            if (q.y > p.y) == (area < 0.0) { lefts[l] = side; l += 1; } else { rights[r] = side; r += 1; }
        }
        // Most lines have fewer points than a tile. All the lines of a narrow triangle go through the same tiles, and the points
        // outside it keep what they had: no choice depends on the line, for the processor would guess it wrong.
        let (first, last) = (left as usize / TILE, right as usize / TILE);
        let wide = last - first > 2;
        let lines = self.near[top as usize * self.wide..(bottom as usize + 1) * self.wide].chunks_exact_mut(self.wide);
        for (y, line) in lines.enumerate() {
            let at = top + y as f32 + 0.5;
            let x = |s: (f32, f32)| s.0 + at * s.1 - 0.5;
            let l = (x(lefts[0]).max(x(lefts[1])) - 0.001).max(left);
            let r = (x(rights[0]).min(x(rights[1])) + 0.001).min(right);
            let z = a.z + dy * (at - a.y);
            let (first, last) = if !wide { (first, last) } else if l > r { continue } else { (l as usize / TILE, r as usize / TILE) };
            let mut x = first as f32 * TILE as f32 + Vec4::new(0.0, 1.0, 2.0, 3.0);
            for tile in &mut line.as_chunks_mut::<TILE>().0[first..=last] {
                for four in tile.as_chunks_mut::<4>().0 {
                    let old = Vec4::from_array(*four);
                    *four = Vec4::select(x.cmpge(Vec4::splat(l)) & x.cmple(Vec4::splat(r)), old.max(z + (x + (0.5 - a.x)) * dx), old).to_array();
                    x += 4.0;
                }
            }
        }
    }

    /// Everything is drawn: from here on it answers.
    fn finish(&mut self) {
        self.tiles.clear();
        for lines in self.near.chunks_exact(self.wide * TILE) {
            for x in 0..self.wide / TILE {
                let mut far = Vec4::MAX;
                for line in lines.chunks_exact(self.wide) {
                    let t = &line[x * TILE..x * TILE + TILE];
                    far = far.min(Vec4::from_slice(t)).min(Vec4::from_slice(&t[4..]));
                }
                self.tiles.push(far.min_element());
            }
        }
    }

    /// Is this box completely behind what was drawn? `clip`: from its own space to what the camera sees.
    fn hides(&self, clip: &Mat4, center: Vec3A, half: Vec3A) -> bool {
        let c = clip.x_axis * center.x + clip.y_axis * center.y + clip.z_axis * center.z + clip.w_axis;
        let (x, y, z) = (clip.x_axis * half.x, clip.y_axis * half.y, clip.z_axis * half.z);
        let (mut lo, mut hi) = (Vec4::MAX, Vec4::MIN);
        for a in [c - x, c + x] {
            for b in [a - y, a + y] {
                for p in [b - z, b + z] {
                    // It touches the camera.
                    if p.z >= p.w { return false; }
                    let q = p / p.w;
                    (lo, hi) = (lo.min(q), hi.max(q));
                }
            }
        }
        let near = hi.z * FARTHER + 1e-7;
        // The points around the box: the ones outside it too, as far as an edge may be wrong.
        let (w, h) = (self.wide as f32, self.tall as f32);
        let from = Vec2::new((lo.x * 0.5 + 0.5) * w, (0.5 - hi.y * 0.5) * h) - 0.5 - EDGE;
        let to = Vec2::new((hi.x * 0.5 + 0.5) * w, (0.5 - lo.y * 0.5) * h) - 0.5 + EDGE;
        if !(to.x >= 0.0 && to.y >= 0.0 && from.x <= w - 1.0 && from.y <= h - 1.0) { return false; }
        let (x0, x1) = (from.x.floor().max(0.0) as usize, (to.x.ceil() as usize).min(self.wide - 1));
        let (y0, y1) = (from.y.floor().max(0.0) as usize, (to.y.ceil() as usize).min(self.tall - 1));
        for ty in y0 / TILE..=y1 / TILE {
            for tx in x0 / TILE..=x1 / TILE {
                if self.tiles[ty * (self.wide / TILE) + tx] > near { continue; }
                // Some point of the tile does not hide it: only the ones around the box count.
                let (l, r) = (x0.max(tx * TILE), x1.min(tx * TILE + TILE - 1));
                for y in y0.max(ty * TILE)..=y1.min(ty * TILE + TILE - 1) {
                    if self.near[y * self.wide + l..=y * self.wide + r].iter().any(|d| *d <= near) { return false; }
                }
            }
        }
        true
    }
}

/// What an object needs to hide others: where it is, its mesh, its material and the distances where it shows.
type Solid = (&'static GlobalTransform, &'static Mesh3d, Option<&'static Lods>, Option<&'static MeshMaterial3d<StandardMaterial>>, Option<&'static MeshMaterial3d<ProjectMaterial>>, Option<&'static VisibilityRange>);
/// Nothing that changes its shape on the video card.
type Stiff = (Without<SkinnedMesh>, Without<Reach>);
/// What an object needs to be asked about: where it is and its box. The box of a mesh with bones has to follow them.
type Boxed = (&'static GlobalTransform, &'static Aabb, Has<MeshMorphWeights>);
type Followed = (Without<NoFrustumCulling>, Or<(Without<SkinnedMesh>, With<DynamicSkinnedMeshBounds>)>);
type Looks<'w> = (Option<Res<'w, Assets<StandardMaterial>>>, Option<Res<'w, Assets<ProjectMaterial>>>);

/// What a camera knows from the frames before.
#[derive(Default)]
struct Seen {
    /// The objects that did the hiding.
    walls: Vec<Entity>,
    awake: u32, sleep: u32, place: usize,
    /// The part of the list that leaves, over the last frames.
    part: f32,
    /// The smallest group that had a place in the picture. 0 = there was room for more.
    last: f32,
    /// What left its list on the last frame that was answered, in order.
    left: Vec<Entity>,
}
/// An object that may hide others, as this camera sees it.
struct Candidate { entity: Entity, mesh: AssetId<Mesh>, clip: Mat4, both: bool }
/// How a camera sees the world. `flat`: without perspective.
struct Eye { at: Vec3A, back: Vec3A, flat: bool, clip: Mat4 }

/// An object that would be drawn: the way from its box to the world, and the box.
struct Asked { entity: Entity, at: Affine3A, center: Vec3A, half: Vec3A }
/// What a camera asks on a frame: which of these boxes are behind these walls? It has nothing of the world in it, so another
/// thread answers while the game goes on.
#[derive(Default)]
struct Question {
    pic: Picture,
    /// What hides: the way from the mesh to what the camera sees, if it is seen from both sides, and a group of the mesh.
    groups: Vec<(Mat4, bool, Arc<Wall>, u16)>,
    /// After the answer, only the ones that are behind something.
    boxes: Vec<Asked>,
    /// What the thread that draws took out of the list, in order.
    left: Vec<Entity>,
    clip: Mat4, aspect: f32,
    /// How many pictures have to agree, and where the first one is.
    pictures: usize, place: usize,
}
impl Question {
    fn answer(&mut self) {
        for k in 0..self.pictures {
            self.pic.start(self.aspect);
            let clip = self.pic.moved(PLACES[(self.place + k) % PLACES.len()]);
            for (at, both, wall, group) in &self.groups {
                let (unpack, points, triangles) = wall.part(&wall.groups[usize::from(*group)]);
                self.pic.draw(&(clip * *at * unpack), points, triangles, *both);
            }
            self.pic.finish();
            let (clip, pic) = (clip * self.clip, &self.pic);
            self.boxes.retain(|b| pic.hides(&(clip * b.at), b.center, b.half));
        }
    }
}
/// A question on its way. Who comes first answers it: a thread of the pool, or the one of the game when it needs the answer and
/// nobody took the question yet (they are busy, or there is no other thread, as in the browser).
#[derive(Default)]
struct Job { question: Mutex<Option<Question>>,
    /// If it ended, and what came out. Nothing = it went wrong.
    answer: Mutex<(bool, Option<Question>)>, done: Condvar }
impl Job {
    fn ask(q: Question) -> Arc<Self> {
        let job = Arc::new(Job { question: Mutex::new(Some(q)), ..default() });
        if cfg!(not(target_arch = "wasm32")) && let Some(pool) = ComputeTaskPool::try_get() {
            let job = job.clone();
            pool.spawn(async move { job.work() }).detach();
        }
        job
    }
    fn work(&self) {
        let Some(mut q) = self.question.lock().unwrap().take() else { return };
        /// Says that it ended, whatever happens, so that nobody waits forever.
        struct End<'a>(&'a Job, Option<Question>);
        impl Drop for End<'_> {
            fn drop(&mut self) { *self.0.answer.lock().unwrap() = (true, self.1.take()); self.0.done.notify_one(); }
        }
        let mut end = End(self, None);
        q.answer();
        end.1 = Some(q);
    }
    fn wait(&self) -> Option<Question> {
        self.work();
        let mut a = self.answer.lock().unwrap();
        while !a.0 { a = self.done.wait(a).unwrap(); }
        a.1.take()
    }
}

/// The question of a camera, on its way to the thread that draws. `counts`: its answer says what the main camera drew, for the report.
struct Asks { camera: Entity, job: Arc<Job>, counts: bool }

/// What each camera knows, and the questions of this frame.
#[derive(Resource, Default)]
pub(crate) struct Cut {
    seen: EntityHashMap<Seen>, asked: Vec<Asks>,
    /// Kept from frame to frame only to not ask for memory again.
    free: Vec<Question>, all: Vec<Candidate>, picks: Vec<(f32, u16, u16)>,
}
impl Cut {
    /// Did this camera ask on this frame? Then what it draws is counted with the answer, on the next frame.
    pub(crate) fn counts(&mut self, camera: Entity) -> bool { self.asked.iter_mut().find(|a| a.camera == camera).map(|a| a.counts = true).is_some() }
    /// What a camera left out on the last frame that was answered, in order.
    pub(crate) fn left(&self, camera: Entity) -> &[Entity] { self.seen.get(&camera).map_or(&[], |s| &s.left) }
}

type Cameras<'w, 's, List> = Query<'w, 's, (Entity, &'static Camera, &'static GlobalTransform, List), (With<Camera3d>, With<Hides>)>;

/// Chooses what hides and puts the question of each camera.
#[allow(clippy::too_many_arguments)] // a system of Bevy
fn look(mut cut: ResMut<Cut>, way: Res<Way>, mut walls: ResMut<Walls>, meshes: Res<Assets<Mesh>>, looks: Looks, cams: Cameras<&'static VisibleEntities>, solid: Query<Solid, Stiff>,
    boxes: Query<Boxed, Followed>) {
    let Cut { seen, asked, free, all, picks } = &mut *cut;
    asked.clear();
    if *way == Way::Off { return; }
    let now = *way == Way::Now;
    seen.retain(|e, _| cams.get(*e).is_ok_and(|c| c.1.is_active));
    for (camera, cam, at, list) in &cams {
        if !cam.is_active { continue; }
        let Some(list) = list.entities.get(&TypeId::of::<Mesh3d>()).filter(|l| l.len() >= LEAST) else { seen.remove(&camera); continue };
        let s = seen.entry(camera).or_default();
        if s.sleep > 0 { s.sleep -= 1; continue; }
        let (lens, at) = (cam.clip_from_view(), at.affine());
        let eye = Eye { at: at.translation, back: at.matrix3.z_axis, flat: lens.w_axis.w == 1.0, clip: lens * at.inverse() };

        // What hides: the objects that did it on the last frame and are still in view, and the ones whose turn it is.
        let turns = if s.awake == 0 || now { 1 } else { TURNS };
        let turn = s.awake as usize % turns;
        s.walls.retain(|e| list.binary_search(e).is_ok());
        s.walls.extend_from_slice(&list[list.len() * turn / turns..list.len() * (turn + 1) / turns]);
        s.walls.sort_unstable();
        s.walls.dedup();
        all.clear();
        picks.clear();
        for entity in s.walls.drain(..) {
            let Ok((at, mesh, lods, plain, shaded, range)) = solid.get(entity) else { continue };
            let Some(both) = sides(plain, shaded, &looks) else { continue };
            let at = at.affine();
            // In a mirror the front of a triangle is its back.
            if at.matrix3.determinant() <= 0.0 || range.is_some_and(|r| mixes(r, eye.at.distance(at.translation))) { continue; }
            let mesh = auto_lod::whole(mesh, lods).id();
            if !walls.0.contains_key(&mesh) { let Some(m) = meshes.get(mesh) else { continue }; walls.arrive(mesh, Wall::of(m)); }
            let Some(Some(wall)) = walls.0.get(&mesh) else { continue };
            let c = Candidate { entity, mesh, clip: eye.clip * at, both };
            score(wall, &c, &at, all.len() as u16, &eye, s.last, picks);
            all.push(c);
        }
        let room = BUDGET / GROUP;
        let full = picks.len() >= room;
        if picks.len() > room { picks.select_nth_unstable_by(room, |a, b| b.0.total_cmp(&a.0)); picks.truncate(room); }
        s.last = if full { picks.iter().fold(f32::MAX, |m, p| m.min(p.0)) } else { 0.0 };
        s.walls.extend(picks.iter().map(|p| all[usize::from(p.1)].entity));

        // What may be behind it.
        let mut q = free.pop().unwrap_or_default();
        (q.clip, q.aspect, q.place, q.pictures) = (eye.clip, lens.y_axis.y / lens.x_axis.x, s.place, if now { usize::from(WAIT) + 1 } else { 1 });
        (s.place, s.awake) = ((s.place + q.pictures) % PLACES.len(), s.awake + 1);
        q.groups.clear();
        q.groups.extend(picks.iter().filter_map(|&(_, i, g)| { let c = &all[usize::from(i)]; Some((c.clip, c.both, walls.0.get(&c.mesh)?.clone()?, g)) }));
        q.boxes.clear();
        if !q.groups.is_empty() {
            q.boxes.extend(list.iter().filter_map(|e| boxes.get(*e).ok().map(|(at, b, morphs)| {
                // The box of a mesh does not know how far its shapes (a smile, a fist) take it.
                Asked { entity: *e, at: at.affine(), center: b.center, half: if morphs { b.half_extents * 1.5 } else { b.half_extents } }
            })));
        }
        asked.push(Asks { camera, job: Job::ask(q), counts: false });
    }
}

/// In the world of the thread that draws: the questions of this frame, for how many frames in a row each object of a camera has been
/// behind something, and the answers that go back to the game.
#[derive(Resource, Default)]
struct Answers { asked: Vec<Asks>, behind: EntityHashMap<Vec<(Entity, u8)>>, before: Vec<(Entity, u8)>,
    /// The camera, if its answer counts, how many objects it had, and the answer.
    done: Vec<(Entity, bool, usize, Question)> }

/// Between two frames, while the game waits: the answers of the last frame go to the game, and the questions of this one to the
/// thread that draws.
fn hand_over(mut main: ResMut<MainWorld>, mut answers: ResMut<Answers>) {
    let way = main.get_resource::<Way>().copied().unwrap_or_default();
    main.try_resource_scope(|w, mut cut: Mut<Cut>| if let Some(mut drawn) = w.get_resource_mut::<cull::Drawn>() { trade(&mut cut, &mut drawn, way, &mut answers); });
}
/// What came back goes to what each camera knows and to the count of the report. A camera that went to sleep or away gives its
/// memory back.
fn trade(cut: &mut Cut, drawn: &mut cull::Drawn, way: Way, answers: &mut Answers) {
    for (camera, counts, of, mut q) in answers.done.drain(..) {
        let gone = q.left.len();
        if counts { drawn.camera(of - gone, gone); }
        let Some(s) = cut.seen.get_mut(&camera).filter(|s| s.sleep == 0) else { continue };
        s.part += (gone as f32 / of.max(1) as f32 - s.part) / 16.0;
        std::mem::swap(&mut s.left, &mut q.left);
        if s.awake > LOOK && s.part < WORTH && way == Way::Game { *s = Seen { sleep: SLEEP, ..default() }; continue; }
        cut.free.push(q);
    }
    answers.asked.clear();
    std::mem::swap(&mut answers.asked, &mut cut.asked);
    let Answers { asked, behind, .. } = answers;
    behind.retain(|camera, _| asked.iter().any(|a| a.camera == *camera));
}

/// In the thread that draws, before it prepares the frame: what is behind something leaves the list of the camera.
fn leave_out(mut answers: ResMut<Answers>, mut views: Query<(&MainEntity, &mut RenderExtractedVisibleEntities)>) {
    let Answers { asked, behind, before, done } = &mut *answers;
    for a in asked.drain(..) {
        let Some(mut q) = a.job.wait() else { continue };
        // For how many frames in a row it was there.
        let now = behind.entry(a.camera).or_default();
        std::mem::swap(now, before);
        now.clear();
        let mut was = before.iter().peekable();
        for b in &q.boxes {
            while was.next_if(|o| o.0 < b.entity).is_some() {}
            now.push((b.entity, was.next_if(|o| o.0 == b.entity).map_or(0, |o| o.1).saturating_add(q.pictures as u8)));
        }
        q.left.clear();
        let Some((_, mut view)) = views.iter_mut().find(|v| v.0.id() == a.camera) else { continue };
        let Some(list) = view.classes.get_mut(&TypeId::of::<Mesh3d>()) else { continue };
        let of = list.entities.len();
        let mut gone = now.iter().filter(|b| b.1 > WAIT).map(|b| b.0).peekable();
        list.entities.retain(|(_, e)| {
            let e = e.id();
            while gone.next_if(|b| *b < e).is_some() {}
            if gone.next_if(|b| *b == e).is_none() { return true; }
            q.left.push(e);
            false
        });
        done.push((a.camera, a.counts, of, q));
    }
}

/// Does this material hide what is behind it? None = no: it lets something through. true = from both sides.
fn sides(plain: Option<&MeshMaterial3d<StandardMaterial>>, shaded: Option<&MeshMaterial3d<ProjectMaterial>>, looks: &Looks) -> Option<bool> {
    let Some(m) = plain else { return looks.1.as_ref()?.get(&shaded?.0)?.solid() };
    let m = looks.0.as_ref()?.get(&m.0)?;
    let solid = match m.alpha_mode { AlphaMode::Opaque => true, AlphaMode::Mask(cut) => cut <= 0.0, _ => false };
    if !solid || m.specular_transmission > 0.0 { return None; }
    match m.cull_mode { None => Some(true), Some(Face::Back) => Some(false), Some(Face::Front) => None }
}
/// At this distance it is mixing with another version of itself, or with nothing: it has holes.
fn mixes(r: &VisibilityRange, far: f32) -> bool { r.use_aabb || far < r.start_margin.end || far > r.end_margin.start }

/// How much of the screen each group covers, more or less. The ground counts less, for there is little under it, and so does what
/// is far away, for there is little behind it. `least`: much less than this had no place on the last frame.
fn score(wall: &Wall, c: &Candidate, at: &Affine3A, index: u16, eye: &Eye, least: f32, out: &mut Vec<(f32, u16, u16)>) {
    let rows = c.clip.transpose();
    let [x, y, w] = [rows.x_axis, rows.y_axis, rows.w_axis];
    // From the surface in the file to the one in the world.
    let bigger = at.matrix3.determinant().abs().powf(2.0 / 3.0);
    // `near`: 1 = as if all of it were at its nearest point.
    let covers = |surface: f32, center: Vec3A, half: Vec3A, near: f32| {
        let (ahead, deep) = (Vec3A::from_vec4(w).dot(center) + w.w, Vec3A::from_vec4(w).abs().dot(half));
        let far = if eye.flat { 1.0 } else { (ahead - deep * near).max(deep * 0.5).max(0.01) };
        surface * bigger / (far * far * (1.0 + far * 0.02))
    };
    if covers(wall.most * 3.0, wall.center, wall.half, 1.0) < least * 0.5 { return; }
    let sides = [w + x, w - x, w + y, w - y].map(|s| (Vec3A::from_vec4(s), Vec3A::from_vec4(s).abs(), s.w));
    // The camera and the sky, as the object sees them.
    let back = at.inverse();
    let (from, up) = (if eye.flat { back.transform_vector3a(eye.back) } else { back.transform_point3a(eye.at) }, back.transform_vector3a(Vec3A::Y).normalize_or_zero());
    let ground = Vec3A::ONE - up.abs() * 0.7;
    for (k, g) in wall.groups.iter().enumerate() {
        if sides.iter().any(|(s, size, w)| s.dot(g.center) + w + size.dot(g.half) <= 0.0) { continue; }
        let to = (if eye.flat { from } else { from - g.center }).normalize_or_zero() * ground;
        let (a, b) = (to.max(Vec3A::ZERO), (-to).max(Vec3A::ZERO));
        let mut surface = g.shows[0].dot(a) + g.shows[1].dot(b);
        if c.both { surface += g.shows[0].dot(b) + g.shows[1].dot(a); }
        let v = covers(surface, g.center, g.half, 0.0);
        if v > least * 0.5 { out.push((v, index, k as u16)); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{asset::RenderAssetUsages, camera::CameraProjection, render::view::RenderExtractedVisibleEntitiesClass};

    fn lens(fov: f32, aspect_ratio: f32) -> Mat4 { PerspectiveProjection { fov, aspect_ratio, near: 0.1, ..default() }.get_clip_from_view() }

    struct Rng(u64);
    impl Rng {
        fn of(&mut self, a: f32, b: f32) -> f32 {
            self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
            a + (b - a) * (self.0 >> 40) as f32 / (1u64 << 24) as f32
        }
        fn vec(&mut self, a: Vec3, b: Vec3) -> Vec3 { Vec3::new(self.of(a.x, b.x), self.of(a.y, b.y), self.of(a.z, b.z)) }
    }
    fn draw(pic: &mut Picture, clip: Mat4, w: &Wall, both: bool) {
        for g in &w.groups { let (unpack, points, triangles) = w.part(g); pic.draw(&(clip * unpack), points, triangles, both); }
    }
    fn at(x: f32, y: f32, z: f32) -> Mat4 { Mat4::from_translation(Vec3::new(x, y, z)) }

    /// Streets with houses and many small boxes, from many places and with many lenses: what is hidden cannot be seen from the
    /// camera, not even a corner of it, and most of what cannot be seen is hidden.
    #[test]
    fn what_is_hidden_is_behind_something() {
        let house = Wall::of(&Cuboid::from_length(1.0).into()).unwrap();
        let (mut hidden, mut covered) = (0, 0);
        for seed in 1..=12u64 {
            let mut r = Rng(0x9E37_79B9_7F4A_7C15u64.wrapping_mul(seed));
            let place = |size: Vec3, turn: Quat, at: Vec3| Affine3A::from_scale_rotation_translation(size, turn, at);
            let houses: Vec<Affine3A> = (0..36).map(|i| {
                let size = r.vec(Vec3::new(8.0, 5.0, 8.0), Vec3::new(17.0, 30.0, 17.0));
                place(size, Quat::from_rotation_y(r.of(-0.2, 0.2)), Vec3::new((i % 6) as f32 * 20.0 - 50.0, size.y * 0.5, (i / 6) as f32 * 20.0 - 50.0))
            }).collect();
            let boxes: Vec<Affine3A> = (0..300).map(|_| {
                let turn = Quat::from_euler(EulerRot::XYZ, r.of(0.0, 6.0), r.of(0.0, 6.0), 0.0);
                place(r.vec(Vec3::splat(0.2), Vec3::splat(2.5)), turn, r.vec(Vec3::new(-60.0, 0.0, -60.0), Vec3::new(60.0, 3.0, 60.0)))
            }).collect();
            let lens = match seed % 3 { 0 => lens(1.4, 0.56), 1 => lens(0.7, 1.78), _ => lens(1.0, 1.78) };
            let eye = Vec3::new(r.of(-2.0, 2.0).round() * 20.0 + r.of(-1.0, 1.0), r.of(1.0, 4.0), r.of(-50.0, 50.0));
            let clip = lens * Affine3A::from_rotation_translation(Quat::from_euler(EulerRot::YXZ, r.of(0.0, 6.0), r.of(-0.3, 0.1), 0.0), eye).inverse();
            let mut pic = Picture::default();
            let mut behind = vec![true; boxes.len()];
            for p in PLACES {
                pic.start(lens.y_axis.y / lens.x_axis.x);
                let clip = pic.moved(p) * clip;
                for h in &houses { draw(&mut pic, clip * *h, &house, false); }
                pic.finish();
                for (b, on) in boxes.iter().zip(&mut behind) { *on &= pic.hides(&(clip * *b), Vec3A::ZERO, Vec3A::splat(0.5)); }
            }
            // A straight line from the camera to the point: does it go into a house before it gets there?
            let blocked = |to: Vec3| houses.iter().any(|h| {
                let h = h.inverse();
                let (a, way) = (h.transform_point3(eye), h.transform_vector3(to - eye));
                let (one, two) = ((-0.5 - a) / way, (0.5 - a) / way);
                let (into, out) = (one.min(two).max_element(), one.max(two).min_element());
                into > 0.0 && into <= out && into < 0.9999
            });
            for (b, behind) in boxes.iter().zip(&behind) {
                let mut points: Vec<Vec3> = (0..8).map(|i| Vec3::new((i & 1) as f32, (i >> 1 & 1) as f32, (i >> 2) as f32) - 0.5).collect();
                points.extend((0..40).map(|i| { let mut p = r.vec(Vec3::splat(-0.5), Vec3::splat(0.5)); p[i % 3] = if i % 2 == 0 { 0.5 } else { -0.5 }; p }));
                let all = points.iter().all(|p| blocked(b.transform_point3(*p)));
                assert!(all || !behind, "seed {seed}: a box that can be seen from the camera was hidden");
                // Only of what is in front of the camera something can be said.
                let c = clip * Vec4::from((Vec3::from(b.translation), 1.0));
                if all && c.w > 1.0 && c.x.abs() < c.w && c.y.abs() < c.w { covered += 1; hidden += *behind as u32; }
            }
        }
        eprintln!("{hidden} of {covered} hidden");
        assert!(covered > 200 && hidden * 2 > covered, "{hidden} of {covered}");
    }

    #[test]
    fn the_small_picture_at_its_limits() {
        let wall = Wall::of(&Plane3d::new(Vec3::Z, Vec2::new(4.0, 3.0)).into()).unwrap();
        let lens = lens(1.0, 1.5);
        let picture = |walls: &[Mat4], w: &Wall, both: bool| {
            let mut pic = Picture::default();
            pic.start(1.5);
            for at in walls { draw(&mut pic, lens * *at, w, both); }
            pic.finish();
            pic
        };
        // Is a box of 2 meters hidden there?
        let hides = |pic: &Picture, at: Mat4| pic.hides(&(lens * at), Vec3A::ZERO, Vec3A::ONE);
        let pic = picture(&[at(0.0, 0.0, -10.0)], &wall, false);
        assert!(hides(&pic, at(0.0, 0.0, -20.0)), "behind the wall");
        assert!(!hides(&pic, at(0.0, 0.0, -5.0)), "in front of it");
        assert!(!hides(&pic, at(0.0, 0.0, -10.0)), "through it");
        assert!(!hides(&pic, at(8.0, 0.0, -20.0)), "half of it shows at the side");
        assert!(!hides(&pic, at(0.0, 0.0, 20.0)), "behind the camera: not its business");
        assert!(!hides(&picture(&[], &wall, false), at(0.0, 0.0, -20.0)), "nothing in front");
        // Two walls with a gap of 2 meters, and without it: there the line where they touch lets nothing through.
        let two = |x: f32| picture(&[at(-x, 0.0, -10.0), at(x, 0.0, -10.0)], &wall, false);
        assert_eq!([5.0, 4.0].map(|x| hides(&two(x), at(0.0, 0.0, -20.0))), [false, true]);
        // Seen from behind it is not there, unless its material shows both sides.
        let back = Wall::of(&Plane3d::new(Vec3::NEG_Z, Vec2::new(4.0, 3.0)).into()).unwrap();
        assert_eq!([false, true].map(|both| hides(&picture(&[at(0.0, 0.0, -10.0)], &back, both), at(0.0, 0.0, -20.0))), [false, true]);
        // A floor that goes from behind the camera to far away: what is under it is hidden, and what stands on it is not.
        let floor = Wall::of(&Plane3d::new(Vec3::Y, Vec2::splat(100.0)).into()).unwrap();
        let pic = picture(&[at(0.0, -2.0, 0.0)], &floor, false);
        assert_eq!([-4.0, -0.9, 1.0].map(|y| hides(&pic, at(0.0, y, -20.0))), [true, false, false]);
    }

    #[test]
    fn a_wall_has_the_biggest_triangles_of_the_mesh() {
        let w = Wall::of(&Cuboid::new(10.0, 3.0, 0.2).into()).unwrap();
        assert_eq!((w.groups.len(), w.triangles.len(), w.points.len()), (1, 4, 8), "front and back, and not the thin sides");
        assert!(w.half.abs_diff_eq(Vec3A::new(5.0, 1.5, 0.1), 1e-4) && w.center.abs_diff_eq(Vec3A::ZERO, 1e-4));
        let [front, back] = w.groups[0].shows;
        assert!((front.z - 30.0).abs() < 0.01 && (back.z - 30.0).abs() < 0.01 && front.x + front.y + back.x + back.y < 0.01);
        // The points come back where they were.
        for p in &w.points { let p = Vec3A::new(p[0] as f32, p[1] as f32, p[2] as f32) / 32767.0 * w.groups[0].half + w.groups[0].center; assert!(p.abs().abs_diff_eq(Vec3A::new(5.0, 1.5, 0.1), 1e-3), "{p}"); }
        // Big ones first, and never more than `MOST`; a surface made only of small pieces is not a wall.
        let grid = |n: u32, big: bool| {
            let at = |i: u32| [(i % (n + 1)) as f32 / n as f32, (i / (n + 1)) as f32 / n as f32, 0.0];
            let mut p: Vec<[f32; 3]> = (0..(n + 1) * (n + 1)).map(at).collect();
            let mut i: Vec<u32> = (0..n * n).flat_map(|q| { let a = q / n * (n + 1) + q % n; [a, a + 1, a + n + 1, a + 1, a + n + 2, a + n + 1] }).collect();
            if big { let k = p.len() as u32; p.extend([[0.0, 0.0, 1.0], [9.0, 0.0, 1.0], [0.0, 9.0, 1.0]]); i.extend([k, k + 1, k + 2]); }
            Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p).with_inserted_indices(Indices::U32(i))
        };
        let some = Wall::of(&grid(12, false)).unwrap();
        assert_eq!(some.triangles.len(), 288);
        assert!(some.groups.len() == 9 && some.groups.iter().all(|g| g.triangles.len() == GROUP && g.points.len() < 48), "neighbors are together and share their points");
        assert!(Wall::of(&grid(60, false)).is_none());
        assert_eq!(Wall::of(&grid(60, true)).unwrap().triangles.len(), 1);
        // With bones, as a line, or with a triangle that points nowhere.
        let bones = grid(2, false).with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, VertexAttributeValues::Uint16x4(vec![[0; 4]; 9]));
        let line = Mesh::new(PrimitiveTopology::LineList, RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 2]);
        let odd = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 3]).with_inserted_indices(Indices::U32(vec![0, 1, 9]));
        assert!([bones, line, odd].iter().all(|m| Wall::of(m).is_none()));
    }

    /// A camera, a big wall in front of it, 60 boxes behind the wall and 4 at its side. No box is behind another one.
    fn scene() -> (App, Entity, Entity) {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>().init_resource::<Assets<StandardMaterial>>().init_resource::<Walls>().init_resource::<cull::Drawn>().init_resource::<Cut>().init_resource::<Way>()
            .init_resource::<Answers>();
        // The game, what goes from it to the thread that draws between two frames, and that thread, all in the same world.
        app.add_systems(Update, ((|mut cams: Query<&mut VisibleEntities>, all: Query<Entity, With<Mesh3d>>| for mut v in &mut cams {
            let mut all: Vec<Entity> = all.iter().collect();
            all.sort_unstable();
            v.entities.insert(TypeId::of::<Mesh3d>(), all);
        }), look, cull::count, |mut cut: ResMut<Cut>, mut drawn: ResMut<cull::Drawn>, way: Res<Way>, mut answers: ResMut<Answers>| trade(&mut cut, &mut drawn, *way, &mut answers),
        |mut cams: Query<(&VisibleEntities, &mut RenderExtractedVisibleEntities)>| for (v, mut out) in &mut cams {
            let list = v.entities.get(&TypeId::of::<Mesh3d>()).into_iter().flatten().map(|e| (*e, MainEntity::from(*e))).collect();
            out.classes.insert(TypeId::of::<Mesh3d>(), RenderExtractedVisibleEntitiesClass { entities: list });
        }, leave_out).chain());
        let w = app.world_mut();
        let mut camera = Camera::default();
        camera.computed.clip_from_view = lens(1.0, 1.5);
        let eye = w.spawn((Camera3d::default(), camera, Hides, GlobalTransform::IDENTITY, RenderExtractedVisibleEntities::default())).id();
        w.entity_mut(eye).insert(MainEntity::from(eye));
        let small = w.resource_mut::<Assets<Mesh>>().add(Cuboid::from_length(1.0));
        let big = w.resource_mut::<Assets<Mesh>>().add(Cuboid::new(8.0, 6.0, 0.5));
        let mat = w.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial::default());
        for i in 0..64 {
            let at = if i < 60 { Vec3::new((i % 10) as f32 * 1.4 - 6.3, (i / 10) as f32 * 1.6 - 4.0, -20.0) } else { Vec3::new(i as f32 * 3.0 - 120.0, 0.0, -100.0) };
            w.spawn((Mesh3d(small.clone()), MeshMaterial3d(mat.clone()), Aabb::from_min_max(Vec3::splat(-0.5), Vec3::splat(0.5)), GlobalTransform::from_translation(at)));
        }
        let mat = w.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial::default());
        let wall = w.spawn((Mesh3d(big), MeshMaterial3d(mat), Aabb::from_min_max(Vec3::new(-4.0, -3.0, -0.25), Vec3::new(4.0, 3.0, 0.25)), GlobalTransform::from_xyz(0.0, 0.0, -10.0))).id();
        (app, eye, wall)
    }
    /// How many objects the camera draws after `n` more frames.
    fn after(app: &mut App, eye: Entity, n: usize) -> usize {
        for _ in 0..n { app.update(); }
        let list = &app.world().get::<RenderExtractedVisibleEntities>(eye).unwrap().classes[&TypeId::of::<Mesh3d>()].entities;
        assert!(list.is_sorted_by_key(|e| e.1), "the video card needs the list in order");
        let all = app.world().get::<VisibleEntities>(eye).unwrap().entities[&TypeId::of::<Mesh3d>()].len();
        assert!(all == 65 || all == 64, "the game sees every object: {all}");
        list.len()
    }

    #[test]
    fn a_camera_leaves_out_what_is_behind_a_wall() {
        let (mut app, eye, wall) = scene();
        assert_eq!([after(&mut app, eye, WAIT as usize), after(&mut app, eye, 1), after(&mut app, eye, 100)], [65, 5, 5], "after some frames in a row, and it stays so");
        let look = app.world().get::<MeshMaterial3d<StandardMaterial>>(wall).unwrap().0.clone();
        let change = |app: &mut App, f: &dyn Fn(&mut StandardMaterial)| {
            let mut m = StandardMaterial::default();
            f(&mut m);
            *app.world_mut().resource_mut::<Assets<StandardMaterial>>().get_mut(&look).unwrap() = m;
        };
        // Something shows through it now: in the same frame, they are back.
        let through: [&dyn Fn(&mut StandardMaterial); 4] = [&|m| m.alpha_mode = AlphaMode::Blend, &|m| m.alpha_mode = AlphaMode::Mask(0.5), &|m| m.specular_transmission = 0.5, &|m| m.cull_mode = Some(Face::Front)];
        for f in through {
            change(&mut app, f);
            assert_eq!(after(&mut app, eye, 1), 65);
            change(&mut app, &|_| {});
            assert_eq!(after(&mut app, eye, TURNS + WAIT as usize + 1), 5);
        }
        // Its shader moves its points, or it gives its place to a lighter version little by little: it has holes.
        app.world_mut().entity_mut(wall).insert(Reach { meters: 1.0, of: None });
        assert_eq!(after(&mut app, eye, 20), 65);
        app.world_mut().entity_mut(wall).remove::<Reach>().insert(VisibilityRange { start_margin: 0.0..0.0, end_margin: 9.0..12.0, use_aabb: false });
        assert_eq!(after(&mut app, eye, 20), 65);
        app.world_mut().entity_mut(wall).insert(VisibilityRange { start_margin: 8.0..9.0, end_margin: 11.0..12.0, use_aabb: false });
        assert_eq!(after(&mut app, eye, SLEEP as usize + 20), 5, "also after a while without anything to hide, when it sleeps");
        // It moves away, and it is gone.
        app.world_mut().entity_mut(wall).insert(GlobalTransform::from_xyz(0.0, 30.0, -10.0));
        assert_eq!(after(&mut app, eye, 1), 65);
        app.world_mut().entity_mut(wall).insert(GlobalTransform::from_xyz(0.0, 0.0, -10.0));
        assert_eq!(after(&mut app, eye, 20), 5);
        app.world_mut().entity_mut(wall).despawn();
        assert_eq!(after(&mut app, eye, 1), 64);
    }

    /// The report counts what the main camera drew and what it left out, also with the answer coming a frame later.
    #[test]
    fn the_report_counts_what_was_left_out() {
        let (mut app, eye, _) = scene();
        after(&mut app, eye, 40);
        let r = cull::report(app.world().resource::<cull::Drawn>()).unwrap();
        let n = |k: &str| r[k].as_f64().unwrap();
        assert!((n("camera") + n("hidden") - 65.0).abs() < 1e-3 && n("hidden") > 50.0 && n("camera_min") == 5.0 && n("camera_max") == 65.0, "{r}");
    }

    #[test]
    fn where_nothing_hides_anything_it_sleeps_and_wakes_up() {
        let (mut app, eye, wall) = scene();
        app.world_mut().entity_mut(wall).insert(GlobalTransform::from_xyz(0.0, 30.0, -10.0));
        assert_eq!(after(&mut app, eye, LOOK as usize + 3), 65);
        app.world_mut().entity_mut(wall).insert(GlobalTransform::from_xyz(0.0, 0.0, -10.0));
        assert_eq!(after(&mut app, eye, 20), 65, "asleep");
        assert_eq!(after(&mut app, eye, SLEEP as usize), 5);
        // Every frame by itself, as the photos ask.
        app.insert_resource(Way::Now);
        app.world_mut().entity_mut(wall).insert(GlobalTransform::from_xyz(0.0, 30.0, -10.0));
        assert_eq!(after(&mut app, eye, 1), 65);
        app.world_mut().entity_mut(wall).insert(GlobalTransform::from_xyz(0.0, 0.0, -10.0));
        assert_eq!(after(&mut app, eye, 1), 5);
        // Turned off to measure, and a camera that does not ask for it.
        app.insert_resource(Way::Off);
        assert_eq!(after(&mut app, eye, 1), 65);
        app.insert_resource(Way::Now);
        app.world_mut().entity_mut(eye).remove::<Hides>();
        assert_eq!(after(&mut app, eye, 1), 65);
    }
}
