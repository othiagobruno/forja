//! Light versions of a mesh: fewer triangles over the same points, for when the object is far from the camera.
//!
//! Two neighbors become one, again and again, the pair that changes least first. How much a pair changes is the distance to
//! the planes that met there (quadrics, Garland and Heckbert 1997), how far the image slides on the surface and how much
//! the light and the color change, all in the units of the mesh. Points never move and no new one is made, so a version is only a
//! shorter list of triangles: colors, bones and everything else of a point stay right.
//!
//! The error of a version is measured at the end, on every point that left, with how much of the surface each one had: who
//! draws it knows from which distance nobody can tell. A fence that lost bars or a tree that lost leaves is thinner from any
//! distance, even when each bar is far less than a pixel: how much of the picture the version covers also counts (`Views`).
use std::collections::{BinaryHeap, HashMap};

/// Name of the light versions in a model file. On a primitive: `{"versions": [{"error": 0.01, "indices": 57}]}`, lighter and
/// lighter. `indices` is an accessor with triangles over the points of that primitive, and `error` is in the units of the
/// mesh (`Version::error`). Who does not know the name shows the whole mesh.
pub const EXTENSION: &str = "FORJA_auto_lod";

/// The triangles of one material. The parts of a mesh are made lighter together, so no gap opens between them.
pub struct Part<'a> {
    pub points: &'a [[f32; 3]],
    /// Empty = none.
    pub normals: &'a [[f32; 3]],
    /// Empty = none.
    pub uvs: &'a [[f32; 2]],
    /// Empty = none. Red, green, blue and opacity, 0 to 1.
    pub colors: &'a [[f32; 4]],
    pub triangles: &'a [u32],
    /// Each layer shows through the next one (glass): a triangle that repeats another changes the picture, and stays.
    pub see_through: bool,
    /// The image cuts holes in it (leaves, fences).
    pub holes: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Version {
    /// How far it is from the original, in the units of the mesh: with this much in a pixel, or less, nobody can tell.
    pub error: f32,
    /// The triangles of each part, over the same points.
    pub parts: Vec<Vec<u32>>,
}

/// Each version has at most this much of the triangles of the one before.
const STEP: f32 = 0.35;
/// Nobody notices fewer triangles than this: the draw itself costs more.
const FEW: usize = 64;
/// A version that is this far from the original, in halves of its size, is of no use at any distance.
const FAR: f32 = 0.5;
/// Open borders, and the seams of the image, hold their place this many times more than the surface.
const HOLD: f64 = 4.0;
/// How much more the image counts than the shape when a pair is chosen: people see a torn image first.
const SLIDE: f64 = 8.0;
/// Part of the surface that may be further from the original than the error says: a screw, the inside of a crack.
const SHARE: f64 = 0.01;
/// How much less of the picture a version may cover before people see it: fewer bars in a fence, fewer leaves in a tree.
const THIN: f64 = 0.12;

type V = [f64; 3];
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: V, b: V) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn mul(a: V, k: f64) -> V { [a[0] * k, a[1] * k, a[2] * k] }
fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn len(a: V) -> f64 { dot(a, a).sqrt() }

/// Sum of squared distances to many planes, or to many straight changes of a value.
#[derive(Clone, Copy, Default)]
struct Quadric { a: [f64; 6], b: V, c: f64 }
impl Quadric {
    /// w * (g . x + d)^2
    fn plane(g: V, d: f64, w: f64) -> Self {
        Quadric { a: [g[0] * g[0] * w, g[1] * g[1] * w, g[2] * g[2] * w, g[0] * g[1] * w, g[0] * g[2] * w, g[1] * g[2] * w], b: mul(g, d * w), c: d * d * w }
    }
    fn add(&mut self, o: &Self) {
        for k in 0..6 { self.a[k] += o.a[k]; }
        for k in 0..3 { self.b[k] += o.b[k]; }
        self.c += o.c;
    }
    fn at(&self, x: V) -> f64 {
        let a = &self.a;
        a[0] * x[0] * x[0] + a[1] * x[1] * x[1] + a[2] * x[2] * x[2] + 2.0 * (a[3] * x[0] * x[1] + a[4] * x[0] * x[2] + a[5] * x[1] * x[2] + dot(self.b, x)) + self.c
    }
}
/// How `N` values of a vertex (the normal, the place in the image, the color) change along the surface around it.
#[derive(Clone, Copy)]
struct Change<const N: usize> { q: Quadric, g: [[f64; 4]; N], w: f64 }
impl<const N: usize> Default for Change<N> { fn default() -> Self { Change { q: Quadric::default(), g: [[0.0; 4]; N], w: 0.0 } } }
impl<const N: usize> Change<N> {
    fn add(&mut self, o: &Self) {
        self.q.add(&o.q); self.w += o.w;
        for (a, b) in self.g.iter_mut().zip(&o.g) { for (x, y) in a.iter_mut().zip(b) { *x += y; } }
    }
    /// Mean squared difference between `s` and what the surface had at `x`.
    fn at(&self, x: V, s: &[f64; N]) -> f64 {
        if self.w <= 0.0 { return 0.0; }
        let mut e = self.q.at(x);
        for (g, s) in self.g.iter().zip(s) { e += s * s * self.w - 2.0 * s * (g[0] * x[0] + g[1] * x[1] + g[2] * x[2] + g[3]); }
        (e / self.w).max(0.0)
    }
}

struct Work {
    /// Places, without repeats, in a box of half size 1.
    place: Vec<V>,
    /// Of each vertex (all the parts, one after the other): its place, part, normal and place in the image.
    at: Vec<u32>, part: Vec<u16>, normal: Vec<V>, uv: Vec<[f64; 2]>,
    triangles: Vec<[u32; 3]>,
    /// Sum of the planes of each place, and their area.
    planes: Vec<Quadric>, area: Vec<f64>,
    /// Of each vertex: normals, image, and how many meters a unit of the image has (squared).
    light: Vec<Change<3>>, image: Vec<Change<2>>, unit: Vec<f64>,
    /// The color of each vertex and how it changes. Empty = no part has colors.
    tint: Vec<[f64; 4]>, paint: Vec<Change<4>>,
    /// Of each part.
    see_through: Vec<bool>, holes: Vec<bool>,
    /// Where each place went, for the measure at the end.
    went: Vec<u32>,
}
/// Lists of things by place, one after the other.
struct Lists { from: Vec<u32>, items: Vec<u32> }
impl Lists {
    fn new(n: usize, pairs: impl Iterator<Item = (u32, u32)> + Clone) -> Self {
        let mut from = vec![0u32; n + 1];
        for (k, _) in pairs.clone() { from[k as usize + 1] += 1; }
        for k in 0..n { from[k + 1] += from[k]; }
        let (mut next, mut items) = (from.clone(), vec![0; from[n] as usize]);
        for (k, x) in pairs { items[next[k as usize] as usize] = x; next[k as usize] += 1; }
        Lists { from, items }
    }
    fn of(&self, k: u32) -> &[u32] { &self.items[self.from[k as usize] as usize..self.from[k as usize + 1] as usize] }
}

impl Work {
    /// None = nothing to do: no triangles, or numbers that are not numbers.
    fn new(parts: &[Part]) -> Option<(Self, f64)> {
        let all = || parts.iter().flat_map(|p| p.points);
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for p in all() { for k in 0..3 { if !p[k].is_finite() { return None; } lo[k] = lo[k].min(p[k] as f64); hi[k] = hi[k].max(p[k] as f64); } }
        let half = (0..3).map(|k| (hi[k] - lo[k]) / 2.0).fold(0.0, f64::max);
        if half.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) { return None; }
        let center: V = std::array::from_fn(|k| (hi[k] + lo[k]) / 2.0);
        let (mut known, mut place, mut at) = (HashMap::new(), vec![], vec![]);
        for p in all() {
            // -0 and 0 are the same place.
            let key = p.map(|x| (x + 0.0).to_bits());
            at.push(*known.entry(key).or_insert_with(|| { place.push(std::array::from_fn(|k| (p[k] as f64 - center[k]) / half)); place.len() as u32 - 1 }));
        }
        let (mut part, mut normal, mut uv, mut tint, mut triangles) = (vec![], vec![], vec![], vec![], vec![]);
        let colors = parts.iter().any(|p| !p.colors.is_empty());
        for (i, p) in parts.iter().enumerate() {
            let first = part.len() as u32;
            part.resize(part.len() + p.points.len(), i as u16);
            normal.extend((0..p.points.len()).map(|v| p.normals.get(v).map_or([0.0; 3], |n| n.map(|x| if x.is_finite() { x as f64 } else { 0.0 }))));
            uv.extend((0..p.points.len()).map(|v| p.uvs.get(v).map_or([0.0; 2], |n| n.map(|x| if x.is_finite() { x as f64 } else { 0.0 }))));
            if colors { tint.extend((0..p.points.len()).map(|v| p.colors.get(v).map_or([1.0; 4], |n| n.map(|x| if x.is_finite() { x as f64 } else { 0.0 })))); }
            for t in p.triangles.as_chunks::<3>().0 {
                if t.iter().any(|v| *v as usize >= p.points.len()) { return None; }
                triangles.push(t.map(|v| v + first));
            }
        }
        let n = place.len();
        let mut w = Work { went: (0..n as u32).collect(), planes: vec![Quadric::default(); n], area: vec![0.0; n], light: vec![Change::default(); at.len()], image: vec![Change::default(); at.len()],
            unit: vec![0.0; at.len()], paint: vec![Change::default(); tint.len()], see_through: parts.iter().map(|p| p.see_through).collect(), holes: parts.iter().map(|p| p.holes).collect(), place, at, part, normal, uv, tint, triangles };
        w.clean();
        if w.triangles.is_empty() { return None; }
        w.measure_planes();
        Some((w, half))
    }
    fn corners(&self, t: [u32; 3]) -> [V; 3] { t.map(|v| self.place[self.at[v as usize] as usize]) }
    /// Leaves out triangles without area and the ones that repeat another (same places, same side, same part: a layer of
    /// another material over them is not a repetition).
    fn clean(&mut self) {
        let (at, part, see_through) = (&self.at, &self.part, &self.see_through);
        let mut seen = std::collections::HashSet::with_capacity(self.triangles.len());
        self.triangles.retain(|t| {
            let p = t.map(|v| at[v as usize]);
            if p[0] == p[1] || p[1] == p[2] || p[0] == p[2] { return false; }
            let k = if p[0] < p[1] && p[0] < p[2] { p } else if p[1] < p[2] { [p[1], p[2], p[0]] } else { [p[2], p[0], p[1]] };
            let part = part[t[0] as usize];
            see_through[part as usize] || seen.insert((part, k))
        });
    }
    /// The two ends of each side of each triangle, by place, smaller first.
    fn sides(&self) -> Vec<(u32, u32, u32)> {
        let mut v: Vec<(u32, u32, u32)> = self.triangles.iter().enumerate().flat_map(|(i, t)| {
            let p = t.map(|v| self.at[v as usize]);
            [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])].map(|(a, b)| (a.min(b), a.max(b), i as u32))
        }).collect();
        v.sort_unstable();
        v
    }
    fn measure_planes(&mut self) {
        let mut flat = vec![];
        for t in self.triangles.clone() {
            let [a, b, c] = self.corners(t);
            let (ab, ac) = (sub(b, a), sub(c, a));
            let n = cross(ab, ac);
            let twice = len(n);
            if twice <= 1e-300 { flat.push([0.0; 3]); continue; }
            let (n, w) = (mul(n, 1.0 / twice), twice / 2.0);
            flat.push(n);
            let q = Quadric::plane(n, -dot(n, a), w);
            for v in t { let p = self.at[v as usize] as usize; self.planes[p].add(&q); self.area[p] += w; }
            // Straight change of a value over the triangle: g . x + d.
            let (gb, gc) = (mul(cross(ac, n), 1.0 / twice), mul(cross(n, ab), 1.0 / twice));
            let change = |s: [f64; 3]| { let g = add(mul(gb, s[1] - s[0]), mul(gc, s[2] - s[0])); (g, s[0] - dot(g, a)) };
            let (mut light, mut image) = (Change::<3> { w, ..Default::default() }, Change::<2> { w, ..Default::default() });
            let value = |c: &mut Quadric, g: &mut [f64; 4], (d, e): (V, f64)| { c.add(&Quadric::plane(d, e, w)); *g = [d[0] * w, d[1] * w, d[2] * w, e * w]; };
            for k in 0..3 { value(&mut light.q, &mut light.g[k], change(t.map(|v| self.normal[v as usize][k]))); }
            let mut steep = 0.0;
            for k in 0..2 { let g = change(t.map(|v| self.uv[v as usize][k])); steep += dot(g.0, g.0); value(&mut image.q, &mut image.g[k], g); }
            if !self.tint.is_empty() {
                let mut paint = Change::<4> { w, ..Default::default() };
                for k in 0..4 { value(&mut paint.q, &mut paint.g[k], change(t.map(|v| self.tint[v as usize][k]))); }
                for v in t { self.paint[v as usize].add(&paint); }
            }
            for v in t {
                let v = v as usize;
                self.light[v].add(&light); self.image[v].add(&image);
                // The smallest image per meter counts: it is where a difference shows most.
                let unit = if steep > 1e-12 { 2.0 / steep } else { f64::INFINITY };
                self.unit[v] = self.unit[v].max(unit);
            }
        }
        // Borders, seams of the image or of the color, and folds of two sides back to back have no plane that holds them
        // sideways: they get one.
        let sides = self.sides();
        for run in sides.chunk_by(|x, y| (x.0, x.1) == (y.0, y.1)) {
            let held = run.len() > 1 && run.iter().any(|x| dot(flat[x.2 as usize], flat[run[0].2 as usize]) > -0.9 && x.2 != run[0].2);
            let looks = |x: &(u32, u32, u32)| {
                let t = self.triangles[x.2 as usize];
                [x.0, x.1].map(|p| t.iter().find(|v| self.at[**v as usize] == p).map(|v| (self.uv[*v as usize], self.tint.get(*v as usize))))
            };
            if held && run.iter().all(|x| looks(x) == looks(&run[0])) { continue; }
            let (a, b) = (self.place[run[0].0 as usize], self.place[run[0].1 as usize]);
            let along = sub(b, a);
            let m = cross(flat[run[0].2 as usize], along);
            let l = len(m);
            if l <= 1e-300 { continue; }
            let m = mul(m, 1.0 / l);
            let q = Quadric::plane(m, -dot(m, a), dot(along, along) * HOLD);
            self.planes[run[0].0 as usize].add(&q); self.planes[run[0].1 as usize].add(&q);
        }
    }

    /// The vertex at place `q` that continues vertex `v` best, and how much changes (squared). None = its material is not there.
    fn follow(&self, v: u32, q: u32, vertices: &Lists, length: f64) -> Option<(u32, f64)> {
        let x = self.place[q as usize];
        let v = v as usize;
        let (light, image) = (&self.light[v], &self.image[v]);
        // The part of the surface that changes with this vertex: a wide one shows more than a narrow one.
        let reach = light.w.max(length);
        let cost = |w: &u32| {
            let turn = light.at(x, &self.normal[*w as usize]).min(1.0) * reach;
            let slide = image.at(x, &self.uv[*w as usize]);
            let fade = self.paint.get(v).map_or(0.0, |p| p.at(x, &self.tint[*w as usize]).min(1.0) * reach * SLIDE);
            turn + fade + if slide > 1e-12 { (slide * self.unit[v]).min(reach) * SLIDE } else { 0.0 }
        };
        vertices.of(q).iter().filter(|w| self.part[**w as usize] == self.part[v]).map(|w| (*w, cost(w))).min_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// How much changes when place `p` goes to `q` (squared). None = it cannot.
    fn cost(&self, p: u32, q: u32, used: &Lists, vertices: &Lists) -> Option<f64> {
        let (x, w) = (self.place[q as usize], self.area[p as usize].max(1e-300));
        let d = sub(x, self.place[p as usize]);
        let length = dot(d, d);
        let mut e = (self.planes[p as usize].at(x) / w).max(0.0);
        for &v in used.of(p) { e += self.follow(v, q, vertices, length)?.1 * (self.light[v as usize].w / w).min(1.0); }
        Some(e)
    }
    /// Some triangle would turn around or become a needle.
    fn flips(&self, p: u32, q: u32, around: &Lists, now: &[u32]) -> bool {
        let (from, to) = (self.place[p as usize], self.place[q as usize]);
        around.of(p).iter().any(|&t| {
            let c = self.triangles[t as usize].map(|v| now[self.at[v as usize] as usize]);
            let k = c.iter().position(|x| *x == p).unwrap_or(0);
            let (b, c) = (c[(k + 1) % 3], c[(k + 2) % 3]);
            if b == q || c == q || b == c { return false; }
            let (b, c) = (self.place[b as usize], self.place[c as usize]);
            let side = sub(c, b);
            let (n, m) = (cross(side, sub(from, b)), cross(side, sub(to, b)));
            dot(n, m) <= 0.25 * len(n) * len(m)
        })
    }
    /// Joins pairs until there are at most `goal` triangles. false = nothing else can go.
    fn pass(&mut self, goal: usize, most: f64) -> bool {
        let n = self.place.len();
        let around = Lists::new(n, self.triangles.iter().enumerate().flat_map(|(i, t)| t.map(|v| (self.at[v as usize], i as u32))));
        let mut vs: Vec<u32> = self.triangles.iter().flatten().copied().collect();
        vs.sort_unstable(); vs.dedup();
        let used = Lists::new(n, vs.iter().map(|v| (self.at[*v as usize], *v)));
        let mut pairs: Vec<(u32, u32)> = self.sides().iter().map(|s| (s.0, s.1)).collect();
        pairs.dedup();
        let mut all: Vec<(f64, u32, u32)> = pairs.into_iter().filter_map(|(a, b)| {
            let (x, y) = (self.cost(a, b, &used, &used), self.cost(b, a, &used, &used));
            match (x, y) { (Some(x), Some(y)) if y < x => Some((y, b, a)), (Some(x), _) => Some((x, a, b)), (None, Some(y)) => Some((y, b, a)), _ => None }
        }).collect();
        all.sort_unstable_by(|x, y| x.0.total_cmp(&y.0).then((x.1, x.2).cmp(&(y.1, y.2))));
        // A pair that is much worse than the ones needed waits: after this pass there may be better ones.
        let need = (self.triangles.len().saturating_sub(goal) / 2).max(1);
        let limit = all.get(need.min(all.len().saturating_sub(1))).map_or(0.0, |x| x.0 * 2.25).min(most);
        let (mut now, mut held) = ((0..n as u32).collect::<Vec<_>>(), vec![false; n]);
        let mut to: HashMap<u32, u32> = HashMap::new();
        let mut left = self.triangles.len();
        for (e, p, q) in all {
            if left <= goal || e > limit { break; }
            if held[p as usize] || now[p as usize] != p || now[q as usize] != q || self.flips(p, q, &around, &now) { continue; }
            let d = sub(self.place[q as usize], self.place[p as usize]);
            for &v in used.of(p) {
                let Some((w, _)) = self.follow(v, q, &used, dot(d, d)) else { continue };
                to.insert(v, w);
                let (l, i, u) = (self.light[v as usize], self.image[v as usize], self.unit[v as usize]);
                self.light[w as usize].add(&l); self.image[w as usize].add(&i);
                if let Some(p) = self.paint.get(v as usize).copied() { self.paint[w as usize].add(&p); }
                self.unit[w as usize] = self.unit[w as usize].max(u);
            }
            let (pl, ar) = (self.planes[p as usize], self.area[p as usize]);
            self.planes[q as usize].add(&pl); self.area[q as usize] += ar;
            left -= around.of(p).iter().filter(|&&t| { let c = self.triangles[t as usize].map(|v| now[self.at[v as usize] as usize]); c.contains(&q) && c[0] != c[1] && c[1] != c[2] && c[0] != c[2] }).count();
            now[p as usize] = q; held[q as usize] = true;
        }
        if to.is_empty() { return false; }
        for w in self.went.iter_mut() { *w = now[*w as usize]; }
        for t in self.triangles.iter_mut() { for v in t { if let Some(w) = to.get(v) { *v = *w; } } }
        self.clean();
        true
    }

    /// How far what is left is from what was there. `all` = every vertex that the original used, and its part of the surface.
    ///
    /// The worst point alone says nothing: a bolt that is gone would hold a whole house. With this error in a pixel, the
    /// surface that is further away than it fills one pixel, or `SHARE` of the object.
    fn error(&self, all: &[(u32, f64)]) -> f64 {
        let around = Lists::new(self.place.len(), self.triangles.iter().enumerate().flat_map(|(i, t)| t.map(|v| (self.at[v as usize], i as u32))));
        // A quick look at every vertex, and then a good one at the worst only. These numbers are never negative: their bits have
        // the same order.
        let mut far: BinaryHeap<(u64, bool, u32)> = all.iter().enumerate().filter_map(|(i, v)| Some((self.away(v.0 as usize, &around, false)?.to_bits(), false, i as u32))).collect();
        let some = all.iter().map(|x| x.1).sum::<f64>() * SHARE;
        let mut off = 0.0;
        while let Some((e, sure, i)) = far.pop() {
            let (v, w) = all[i as usize];
            if !sure { far.extend(self.away(v as usize, &around, true).map(|e| (e.to_bits(), true, i))); continue; }
            let e = f64::from_bits(e);
            off += w;
            if off > e.max(some) { return e.sqrt(); }
        }
        0.0
    }
    /// From a vertex of the original to the surface that took its place: distance, light and image together (squared).
    /// `walk` = follows the surface from there while it gets nearer. None = it is still there.
    fn away(&self, v: usize, around: &Lists, walk: bool) -> Option<f64> {
        let (p, r) = (self.at[v], self.went[self.at[v] as usize]);
        if p == r { return None; }
        let x = self.place[p as usize];
        let d = sub(x, self.place[r as usize]);
        let length = dot(d, d);
        let try_one = |i: u32| {
            let t = self.triangles[i as usize];
            if self.part[t[0] as usize] != self.part[v] { return f64::INFINITY; }
            let c = self.corners(t);
            let k = nearest(x, c);
            let d = sub(x, add(add(mul(c[0], k[0]), mul(c[1], k[1])), mul(c[2], k[2])));
            let mix = |f: &dyn Fn(usize) -> f64| t.iter().zip(k).map(|(v, k)| f(*v as usize) * k).sum::<f64>();
            let turn: f64 = (0..3).map(|i| (mix(&|v| self.normal[v][i]) - self.normal[v][i]).powi(2)).sum();
            let slide: f64 = (0..2).map(|i| (mix(&|v| self.uv[v][i]) - self.uv[v][i]).powi(2)).sum();
            let slide = if slide > 1e-12 { (slide * self.unit[v]).min(length) } else { 0.0 };
            let fade: f64 = self.tint.get(v).map_or(0.0, |c| (0..4).map(|i| (mix(&|v| self.tint[v][i]) - c[i]).powi(2)).sum());
            dot(d, d) + turn.min(1.0) * length + slide + fade.min(1.0) * length
        };
        // The piece of surface that looks most like what was there. None left = the whole piece is gone.
        let better = |best: &mut (f64, u32), place: u32| for &i in around.of(place) { let e = try_one(i); if e < best.0 { *best = (e, i); } };
        let mut best = (f64::INFINITY, u32::MAX);
        better(&mut best, r);
        while walk && best.1 != u32::MAX {
            let before = best;
            for v in self.triangles[before.1 as usize] { better(&mut best, self.at[v as usize]); }
            if best.1 == before.1 { break; }
        }
        Some(best.0.min(length))
    }
}
/// Small pictures of a mesh from a few sides, in black and white: how much of each one its triangles cover.
struct Views { sides: Vec<Side>, all: [f64; 2], size: f64 }
/// One side: where each place is in the picture, in dots.
type Side = Vec<[f32; 2]>;
impl Views {
    /// Dots on each side of a picture.
    const DOTS: usize = 512;
    /// From where: around, and how much from above (radians). Nobody sees a fence from its end, or a roof from below, all the
    /// time. From the opposite side a picture covers the same.
    const FROM: [(f64, f64); 4] = [(0.2, 0.1), (1.3, 0.35), (2.35, 0.2), (0.75, 0.95)];
    fn new(w: &Work) -> Self {
        let mut size = 0.0;
        let sides = Self::FROM.map(|(a, b)| {
            let (x, y) = ([a.cos(), 0.0, -a.sin()], [-a.sin() * b.sin(), b.cos(), -a.cos() * b.sin()]);
            let flat = |p: V| [dot(x, p), dot(y, p)];
            let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
            for p in w.triangles.iter().flat_map(|t| w.corners(*t)).map(flat) { for k in 0..2 { lo[k] = lo[k].min(p[k]); hi[k] = hi[k].max(p[k]); } }
            let (wide, tall) = ((hi[0] - lo[0]).max(1e-9), (hi[1] - lo[1]).max(1e-9));
            size += 2.0 * wide * tall / (wide + tall) / Self::FROM.len() as f64;
            let dots = (Self::DOTS as f64 - 2.0) / wide.max(tall);
            w.place.iter().map(|p| { let p = flat(*p); [0, 1].map(|k| ((p[k] - lo[k]) * dots + 1.0) as f32) }).collect()
        }).into();
        let mut v = Views { sides, all: [0.0; 2], size };
        v.all = v.covered(w);
        v
    }
    /// Dots that the triangles cover, in all the pictures: as they are, and with a hole in every other square of the image of the
    /// parts that the image cuts. Through the holes of the leaves in front the ones behind show, and there are fewer of them.
    fn covered(&self, w: &Work) -> [f64; 2] {
        let words = Self::DOTS / 64;
        let mut seen = [0.0; 2];
        for side in &self.sides {
            let (mut whole, mut cut) = (vec![0u64; Self::DOTS * words], vec![0u64; if w.holes.contains(&true) { Self::DOTS * words } else { 0 }]);
            for t in &w.triangles {
                let c = t.map(|v| side[w.at[v as usize] as usize]);
                let holes = w.holes[w.part[t[0] as usize] as usize];
                // Which part of the image is at a dot: it changes evenly over the triangle.
                let twice = (c[1][0] - c[0][0]) * (c[2][1] - c[0][1]) - (c[2][0] - c[0][0]) * (c[1][1] - c[0][1]);
                if twice == 0.0 { continue; }
                let uv = t.map(|v| w.uv[v as usize].map(|x| x as f32));
                let image = |x: f32, y: f32| {
                    let k = ((x - c[0][0]) * (c[2][1] - c[0][1]) - (c[2][0] - c[0][0]) * (y - c[0][1])) / twice;
                    let l = ((c[1][0] - c[0][0]) * (y - c[0][1]) - (x - c[0][0]) * (c[1][1] - c[0][1])) / twice;
                    (0..2).map(|i| ((uv[0][i] + (uv[1][i] - uv[0][i]) * k + (uv[2][i] - uv[0][i]) * l) * 8.0).floor() as i64).sum::<i64>() & 1 == 0
                };
                let (top, low) = (c[0][1].min(c[1][1]).min(c[2][1]), c[0][1].max(c[1][1]).max(c[2][1]));
                // A dot is covered when its middle is.
                for y in (top - 0.5).ceil().max(0.0) as usize..((low - 0.5).ceil().max(0.0) as usize).min(Self::DOTS) {
                    let m = y as f32 + 0.5;
                    let (mut from, mut to) = (f32::MAX, f32::MIN);
                    for (a, b) in [(c[0], c[1]), (c[1], c[2]), (c[2], c[0])] {
                        if (a[1] <= m) != (b[1] <= m) { let x = a[0] + (b[0] - a[0]) * (m - a[1]) / (b[1] - a[1]); from = from.min(x); to = to.max(x); }
                    }
                    let (a, b) = ((from - 0.5).ceil().max(0.0) as usize, ((to - 0.5).ceil().max(0.0) as usize).min(Self::DOTS));
                    if a >= b { continue; }
                    let row = y * words;
                    for k in a / 64..=(b - 1) / 64 {
                        let (l, h) = (a.max(k * 64) - k * 64, b.min(k * 64 + 64) - k * 64);
                        let bits = (u64::MAX >> (64 - (h - l))) << l;
                        whole[row + k] |= bits;
                        if holes { for i in l..h { if cut[row + k] >> i & 1 == 0 && image((k * 64 + i) as f32 + 0.5, m) { cut[row + k] |= 1 << i; } } } else if !cut.is_empty() { cut[row + k] |= bits; }
                    }
                }
            }
            for (s, p) in seen.iter_mut().zip([whole, cut]) { *s += p.iter().map(|x| x.count_ones() as f64).sum::<f64>(); }
        }
        seen
    }
    /// The error of a version that covers less than the original: from how far the whole object is so small that nobody sees
    /// that it is thinner.
    fn thinner(&self, w: &Work) -> f64 {
        let less = self.covered(w).iter().zip(self.all).map(|(now, all)| if all > 0.0 { 1.0 - now / all } else { 0.0 }).fold(0.0, f64::max);
        (less - THIN).max(0.0) * self.size
    }
}
/// The point of a triangle that is nearest to `x`, as how much of each corner it has (Ericson, Real-Time Collision
/// Detection, 5.1.5).
fn nearest(x: V, [a, b, c]: [V; 3]) -> [f64; 3] {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(x, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 { return [1.0, 0.0, 0.0]; }
    let bp = sub(x, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 { return [0.0, 1.0, 0.0]; }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 { let v = d1 / (d1 - d3); return [1.0 - v, v, 0.0]; }
    let cp = sub(x, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 { return [0.0, 0.0, 1.0]; }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 { let w = d2 / (d2 - d6); return [1.0 - w, 0.0, w]; }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 { let w = (d4 - d3) / ((d4 - d3) + (d5 - d6)); return [0.0, 1.0 - w, w]; }
    let d = 1.0 / (va + vb + vc);
    [va * d, vb * d, vc * d]
}

/// How many triangles the next version may have.
fn goal(now: usize) -> usize { (now as f32 * STEP) as usize }
/// Lighter and lighter versions of a mesh, each with its error. Empty = it is light already, or it cannot get lighter.
pub fn versions(parts: &[Part]) -> Vec<Version> {
    let Some((mut w, half)) = Work::new(parts) else { return vec![] };
    let mut first = vec![0u32];
    for p in parts { first.push(first[first.len() - 1] + p.points.len() as u32); }
    let mut share = vec![0.0; w.at.len()];
    for t in &w.triangles { let [a, b, c] = w.corners(*t); for v in t { share[*v as usize] += len(cross(sub(b, a), sub(c, a))) / 6.0; } }
    let all: Vec<(u32, f64)> = share.into_iter().enumerate().filter(|x| x.1 > 0.0).map(|(v, w)| (v as u32, w)).collect();
    if goal(w.triangles.len()) < FEW { return vec![]; }
    let views = Views::new(&w);
    let mut out: Vec<Version> = vec![];
    let mut before = w.triangles.len();
    let most = (FAR * FAR) as f64;
    loop {
        let goal = goal(before);
        if goal < FEW { break; }
        while w.triangles.len() > goal && w.pass(goal, most) {}
        let n = w.triangles.len();
        // Not worth a list of its own.
        if n == 0 || n as f32 > before as f32 * 0.7 { break; }
        let error = w.error(&all).max(views.thinner(&w));
        if error > FAR as f64 { break; }
        let mut v = Version { error: (error * half) as f32, parts: vec![vec![]; parts.len()] };
        for t in &w.triangles { let p = w.part[t[0] as usize] as usize; v.parts[p].extend(t.map(|x| x - first[p])); }
        // The next one is never better than the one before. As good as it, and lighter: the one before would never show.
        if let Some(l) = out.last() { v.error = v.error.max(l.error); }
        out.pop_if(|l| v.error <= l.error * 1.05);
        out.push(v);
        before = n;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Shape { points: Vec<[f32; 3]>, normals: Vec<[f32; 3]>, uvs: Vec<[f32; 2]>, colors: Vec<[f32; 4]>, triangles: Vec<u32> }
    impl Shape { fn part(&self) -> Part<'_> { Part { points: &self.points, normals: &self.normals, uvs: &self.uvs, colors: &self.colors, triangles: &self.triangles, see_through: false, holes: false } } }
    /// `n` x `n` squares, each point where `at` says (0 to 1 in both directions).
    fn grid(n: u32, at: impl Fn(f32, f32) -> ([f32; 3], [f32; 3])) -> Shape {
        let mut s = Shape { points: vec![], normals: vec![], uvs: vec![], colors: vec![], triangles: vec![] };
        for j in 0..=n { for i in 0..=n {
            let (u, v) = (i as f32 / n as f32, j as f32 / n as f32);
            let (p, m) = at(u, v);
            s.points.push(p); s.normals.push(m); s.uvs.push([u, v]);
            if i < n && j < n { let a = j * (n + 1) + i; s.triangles.extend([a, a + n + 1, a + 1, a + 1, a + n + 1, a + n + 2]); }
        } }
        s
    }
    fn ball(n: u32) -> Shape {
        grid(n, |u, v| {
            let (a, b) = (u * std::f32::consts::TAU, v * std::f32::consts::PI);
            // The two sides of the seam are the same place.
            let a = if u == 1.0 { 0.0 } else { a };
            let p = [a.cos() * b.sin(), if v == 1.0 { -1.0 } else { b.cos() }, a.sin() * if v == 1.0 { 0.0 } else { b.sin() }];
            (p, p)
        })
    }
    fn places(s: &Shape, t: &[u32]) -> std::collections::HashSet<[u32; 3]> { t.iter().map(|v| s.points[*v as usize].map(|x| (x + 0.0).to_bits())).collect() }

    #[test]
    fn a_flat_floor_needs_few_triangles() {
        let s = grid(32, |u, v| ([u * 10.0, 0.0, v * 10.0], [0.0, 1.0, 0.0]));
        let v = versions(&[s.part()]);
        let last = v.last().expect("a floor of 2048 triangles gets lighter");
        assert!(last.parts[0].len() / 3 <= 100 && last.error < 0.01, "{} triangles, error {}", last.parts[0].len() / 3, last.error);
        // The corners stay: the floor has the same size.
        let left = places(&s, &last.parts[0]);
        for c in [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0, 0.0, 10.0], [10.0, 0.0, 10.0f32]] { assert!(left.contains(&c.map(f32::to_bits)), "the corner {c:?} left"); }
    }
    #[test]
    fn each_version_is_lighter_and_says_how_far_it_is() {
        let s = ball(64);
        let v = versions(&[s.part()]);
        assert!(v.len() >= 3, "{} versions of a ball of 8192 triangles", v.len());
        let (mut before, mut error) = (s.triangles.len(), 0.0);
        for v in &v {
            let t = &v.parts[0];
            assert!(t.len() as f32 <= before as f32 * 0.7 && v.error >= error, "{} of {before}, error {} after {error}", t.len(), v.error);
            // How far the middle of a triangle is inside of the ball.
            let mut deep: Vec<f32> = t.as_chunks::<3>().0.iter().map(|t| { let c: [f32; 3] = std::array::from_fn(|k| t.iter().map(|v| s.points[*v as usize][k]).sum::<f32>() / 3.0); 1.0 - c.iter().map(|x| x * x).sum::<f32>().sqrt() }).collect();
            deep.sort_unstable_by(f32::total_cmp);
            let typical = deep[deep.len() / 2];
            assert!(typical <= v.error * 1.5, "{} triangles: {typical} inside of the ball, and the error says {}", t.len() / 3, v.error);
            (before, error) = (t.len(), v.error);
        }
        assert!(v[0].error < 0.1, "the first version is {} away from a ball of radius 1", v[0].error);
        assert_eq!(v, versions(&[s.part()]), "the same mesh gives the same versions");
    }
    /// Many pieces in one mesh.
    fn many(n: usize, piece: impl Fn(usize) -> Shape) -> Shape {
        let mut all = Shape { points: vec![], normals: vec![], uvs: vec![], colors: vec![], triangles: vec![] };
        for i in 0..n {
            let (s, first) = (piece(i), all.points.len() as u32);
            all.points.extend(s.points); all.normals.extend(s.normals); all.uvs.extend(s.uvs);
            all.triangles.extend(s.triangles.iter().map(|v| v + first));
        }
        all
    }
    /// A fence without some of its bars is thinner from any distance, even when each bar is far less than a pixel: that
    /// version only shows when the whole fence is a few pixels.
    #[test]
    fn a_fence_keeps_its_bars() {
        // 60 round bars of 2 cm, 1.5 m tall, 10 cm one from the other.
        let fence = many(60, |i| grid(8, |u, v| {
            let a = if u == 1.0 { 0.0 } else { u * std::f32::consts::TAU };
            ([i as f32 * 0.1 + a.cos() * 0.01, v * 1.5, a.sin() * 0.01], [a.cos(), 0.0, a.sin()])
        }));
        let v = versions(&[fence.part()]);
        let bars = |t: &[u32]| t.iter().map(|v| fence.points[*v as usize][0]).map(|x| (x * 10.0).round() as i32).collect::<std::collections::HashSet<_>>().len();
        assert!(v[0].error < 0.02 && bars(&v[0].parts[0]) == 60, "fewer triangles in each bar cost nothing: {} bars, error {}", bars(&v[0].parts[0]), v[0].error);
        for v in &v { assert!(bars(&v.parts[0]) >= 50 || v.error > 0.2, "{} bars, error {}", bars(&v.parts[0]), v.error); }
        assert!(v.windows(2).all(|w| w[1].error > w[0].error * 1.05), "a version as good as a lighter one would never show");
    }
    /// The same for the leaves of a tree. When the image cuts them there are fewer layers than it seems.
    #[test]
    fn a_tree_keeps_its_leaves() {
        // Square leaves of 20 cm in a ball of 4 m, each one turned its way.
        let part = |i: usize, k: f32| (i as f32 * k).fract();
        let tree = |n| many(n, |i| {
            let (a, y, r) = (i as f32 * 2.399_963, part(i, 0.754_877) * 2.0 - 1.0, 2.0 * part(i, 0.569_84).cbrt());
            let (c, b, d) = ((1.0 - y * y).sqrt() * r, part(i, 0.618_034) * std::f32::consts::TAU, part(i, 0.324_718) * 2.0);
            let (up, out) = ([0.0, d.cos(), d.sin()], [b.cos(), -b.sin() * d.sin(), b.sin() * d.cos()]);
            grid(1, |u, v| (std::array::from_fn(|k| [a.cos() * c, y * r, a.sin() * c][k] + (out[k] * (u - 0.5) + up[k] * (v - 0.5)) * 0.2), [0.0, 1.0, 0.0]))
        });
        let first = |n: usize, holes: bool| versions(&[Part { see_through: holes, holes, ..tree(n).part() }]).first().map(|v| v.error);
        assert_eq!((first(900, false), first(900, true)), (None, None), "few leaves: without two thirds of them it is another tree");
        let (solid, cut) = (first(4000, false).expect("many layers of leaves"), first(4000, true).expect("the same"));
        assert!(cut > 0.5 && cut > solid * 1.5, "a third of the leaves: error {solid}, and {cut} with holes in them");
    }
    #[test]
    fn two_materials_stay_together() {
        let (a, b) = (grid(24, |u, v| ([u, (u * 6.0).sin() * 0.1, v], [0.0, 1.0, 0.0])), grid(24, |u, v| ([u + 1.0, ((u + 1.0) * 6.0).sin() * 0.1, v], [0.0, 1.0, 0.0])));
        let v = versions(&[a.part(), b.part()]);
        assert!(!v.is_empty());
        for v in &v {
            let side = |s: &Shape, t: &[u32]| { let mut p: Vec<u32> = places(s, t).into_iter().filter(|p| f32::from_bits(p[0]) == 1.0).map(|p| p[2]).collect(); p.sort_unstable(); p };
            let (x, y) = (side(&a, &v.parts[0]), side(&b, &v.parts[1]));
            assert!(x.len() >= 2 && x == y, "where the two materials meet, one has {} points and the other {}", x.len(), y.len());
        }
    }
    /// A floor with a red and a blue half, painted only with the colors of its points.
    #[test]
    fn colors_hold_their_place() {
        let mut s = grid(32, |u, v| ([u * 10.0, 0.0, v * 10.0], [0.0, 1.0, 0.0]));
        let paint = |p: &[f32; 3]| if p[0] < 4.0 { [1.0, 0.0, 0.0, 1.0] } else { [0.0, 0.0, 1.0, 1.0] };
        s.colors = s.points.iter().map(paint).collect();
        let v = versions(&[s.part()]);
        assert!(!v.is_empty());
        for v in &v {
            // Between the two last red points and the first blue ones the color changes, and nowhere else.
            let wrong: f32 = v.parts[0].as_chunks::<3>().0.iter().map(|t| {
                let (p, c) = (t.map(|v| s.points[v as usize]), t.map(|v| s.colors[v as usize]));
                let (x, red) = (p.iter().map(|p| p[0]).sum::<f32>() / 3.0, c.iter().map(|c| c[0]).sum::<f32>() / 3.0);
                let area = ((p[1][0] - p[0][0]) * (p[2][2] - p[0][2]) - (p[1][2] - p[0][2]) * (p[2][0] - p[0][0])).abs() / 2.0;
                if (x - 4.0).abs() > 0.5 + v.error { (red - if x < 4.0 { 1.0 } else { 0.0 }).abs() * area } else { 0.0 }
            }).sum();
            assert!(wrong < 1.0, "{} triangles, error {}: {wrong} square meters of 100 changed color", v.parts[0].len() / 3, v.error);
        }
        // The same floor in one color gets lighter than that.
        s.colors = vec![[0.5, 0.5, 0.5, 1.0]; s.points.len()];
        let plain = versions(&[s.part()]);
        assert!(plain.last().unwrap().error < 0.01, "{}", plain.last().unwrap().error);
    }
    /// A sticker made of the same triangles as the wall behind it, and a glass of two equal layers.
    #[test]
    fn a_layer_over_another_stays() {
        let s = grid(32, |u, v| ([u, (u * 6.0).sin() * 0.1, v], [0.0, 1.0, 0.0]));
        let v = versions(&[s.part(), s.part()]);
        assert!(!v.is_empty() && v.iter().all(|v| v.parts[0].len() == v.parts[1].len() && !v.parts[0].is_empty()), "the sticker has the triangles of the wall");
        let mut twice = grid(32, |u, v| ([u, (u * 6.0).sin() * 0.1, v], [0.0, 1.0, 0.0]));
        twice.triangles.extend(s.triangles.clone());
        let count = |v: Vec<Version>| v[0].parts[0].len() / 3;
        let (wall, glass) = (count(versions(&[twice.part()])), count(versions(&[Part { see_through: true, ..twice.part() }])));
        assert!(wall <= 2048 * 35 / 100 && glass > wall && glass <= 4096 * 35 / 100, "{wall} and {glass} triangles");
        let v = versions(&[Part { see_through: true, ..twice.part() }]);
        let mut all: Vec<[u32; 3]> = v[0].parts[0].as_chunks::<3>().0.iter().map(|t| { let k = (0..3).min_by_key(|k| t[*k]).unwrap(); [t[k], t[(k + 1) % 3], t[(k + 2) % 3]] }).collect();
        all.sort_unstable();
        assert!(all.chunk_by(|a, b| a == b).all(|c| c.len() == 2), "both layers of the glass are the same");
    }
    #[test]
    fn odd_meshes_have_no_versions() {
        let one = Shape { points: vec![[0.0; 3]; 3], normals: vec![], uvs: vec![], colors: vec![], triangles: vec![0, 1, 2] };
        assert!(versions(&[one.part()]).is_empty(), "no size");
        assert!(versions(&[]).is_empty(), "no parts");
        let mut s = grid(32, |u, v| ([u, 0.0, v], [0.0, 1.0, 0.0]));
        s.points[5][1] = f32::NAN;
        assert!(versions(&[s.part()]).is_empty(), "a point that is not a number");
        let mut s = grid(32, |u, v| ([u, 0.0, v], [0.0, 1.0, 0.0]));
        s.triangles[7] = 9999;
        assert!(versions(&[s.part()]).is_empty(), "a triangle of a point that does not exist");
        // Without normals and image, and with repeated triangles.
        let mut s = ball(32);
        s.normals.clear(); s.uvs.clear();
        let twice = s.triangles.clone(); s.triangles.extend(twice);
        let v = versions(&[s.part()]);
        assert!(v.len() >= 2 && v[0].parts[0].len() / 3 <= 2048 * 35 / 100, "{:?}", v.iter().map(|v| v.parts[0].len() / 3).collect::<Vec<_>>());
    }
}
