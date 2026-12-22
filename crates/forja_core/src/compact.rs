//! Geometry in a fraction of the bytes, and read back in a moment. The ready copies of the models (`forja textures` and the
//! builds) use it: the points and the triangles are most of the size of a game with many models.
//!
//! - **Whole numbers**: a place has 65,535 steps from one side of the mesh to the other (16 million when the mesh is big: the
//!   step never passes half a millimeter), the same ones that the video card uses (vertices.rs of the runtime). A direction
//!   is right to 0.06 degrees, a place in an image to 1/65,535 of what the mesh covers.
//! - **Points that are the same** become one, and the ones that no triangle uses leave.
//! - **Order**: triangles that touch come one after the other, and the points in the order in which the triangles use them.
//!   The video card works on each point once instead of two or three times, and what comes next is almost always close to
//!   what came before.
//! - **Points** (`write_column`): each number (the x, the u...) as the difference to the one before it. 8 of them at a time,
//!   with only the bits that the biggest one needs.
//! - **Triangles** (`write_triangles`): a triangle nearly always shares a side with one of the last 15, and its other corner
//!   is a new point or one of the last 14: one byte says both.
//!
//! What was cut or damaged gives `None`, never a wrong size or a stop.
use std::{collections::HashMap, ops::Range, sync::Arc};

/// Name of the compact geometry in a model file. On a primitive: `{"bufferView": 3}`, the bytes of `Geometry::write`. They
/// start with the two corners of its box, which are all the points that the primitive says it has: a program that does not
/// know the name shows nothing.
pub const EXTENSION: &str = "FORJA_compact";

/// A part of a mesh: what each point has (empty = the points do not have that), and the triangles.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Geometry {
    pub points: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// The last number is 1 or -1: the side.
    pub tangents: Vec<[f32; 4]>,
    pub uvs: [Vec<[f32; 2]>; 2],
    /// Red, green, blue and opacity, 0 to 1.
    pub colors: Vec<[f32; 4]>,
    pub joints: Vec<[u16; 4]>,
    pub weights: Vec<[f32; 4]>,
    pub triangles: Vec<u32>,
    /// Light versions (simplify.rs), lighter and lighter: the error, and triangles over the same points.
    pub light: Vec<(f32, Vec<u32>)>,
}

/// The biggest box, in meters, whose places fit in 2 bytes each: half a millimeter from one step to the next.
const NEAR: f32 = 32.0;
/// How many times UVs of 2 bytes may repeat the image: at most an eighth of a pixel off, in one of 2048.
const SPREAD: f32 = 8.0;
/// Steps of each number of a direction.
const TURN: u32 = 4094;

/// What a number stands for.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind { Point = 0, Normal = 1, Tangent = 2, Uv0 = 3, Uv1 = 4, Color = 5, Joint = 6, Weight = 7 }
impl Kind {
    const ALL: [Kind; 8] = [Kind::Point, Kind::Normal, Kind::Tangent, Kind::Uv0, Kind::Uv1, Kind::Color, Kind::Joint, Kind::Weight];
    /// The biggest whole number. The card has an even number of steps for a place, and the same ones here: what it shows is
    /// not rounded twice.
    fn most(self, bytes: usize) -> u32 { (u32::MAX >> (32 - 8 * bytes as u32)) - (self == Kind::Point) as u32 }
}
/// One kind of number of all the points: how many bytes each one has, the lowest and the highest of each number when they
/// are counted from there, and the numbers.
struct Set { kind: Kind, bytes: usize, ends: Vec<[f32; 2]>, columns: Vec<Vec<u32>> }
impl Set {
    /// Numbers counted from the lowest one: 2 bytes are enough when none of them is spread over more than `near`.
    fn spread<const N: usize>(kind: Kind, v: &[[f32; N]], near: f32) -> Option<Set> {
        let ends: [[f32; 2]; N] = std::array::from_fn(|k| v.iter().fold([f32::INFINITY, f32::NEG_INFINITY], |[a, b], x| [a.min(x[k]), b.max(x[k])]));
        if v.iter().flatten().any(|x| !x.is_finite()) || ends.iter().any(|[a, b]| !(b - a).is_finite()) { return None; }
        let bytes = if ends.iter().all(|[a, b]| b - a <= near) { 2 } else { 3 };
        let most = kind.most(bytes) as f64;
        let columns = (0..N).map(|k| {
            let [lo, size] = [ends[k][0] as f64, ends[k][1] as f64 - ends[k][0] as f64];
            v.iter().map(|x| if size > 0.0 { ((x[k] as f64 - lo) / size * most).round() as u32 } else { 0 }).collect()
        }).collect();
        Some(Set { kind, bytes, ends: ends.to_vec(), columns })
    }
    /// Numbers from 0 to 1.
    fn parts(kind: Kind, v: &[[f32; 4]], bytes: usize) -> Set {
        let most = kind.most(bytes) as f32;
        Set { kind, bytes, ends: vec![], columns: (0..4).map(|k| v.iter().map(|x| (x[k].clamp(0.0, 1.0) * most).round() as u32).collect()).collect() }
    }
    fn turns(kind: Kind, v: impl Iterator<Item = ([f32; 3], u32)>) -> Set {
        // The side of a tangent goes in the last bit of its first number.
        let (a, b) = v.map(|(n, side)| { let [a, b] = write_direction(n, TURN); (if kind == Kind::Tangent { a << 1 | side } else { a }, b) }).unzip();
        Set { kind, bytes: 2, ends: vec![], columns: vec![a, b] }
    }
}

impl Geometry {
    /// Everything that the points of `used` have, in whole numbers. `size`: how many times bigger than in the file the mesh
    /// is in the world.
    fn sets(&self, used: &[u32], size: f32) -> Option<Vec<Set>> {
        fn take<T: Copy>(v: &[T], used: &[u32]) -> Vec<T> { if v.is_empty() { vec![] } else { used.iter().map(|i| v[*i as usize]).collect() } }
        let mut all = vec![Set::spread(Kind::Point, &take(&self.points, used), NEAR / size.abs())?];
        if !self.normals.is_empty() { all.push(Set::turns(Kind::Normal, take(&self.normals, used).into_iter().map(|n| (n, 0)))); }
        if !self.tangents.is_empty() { all.push(Set::turns(Kind::Tangent, take(&self.tangents, used).into_iter().map(|[x, y, z, side]| ([x, y, z], (side < 0.0) as u32)))); }
        for (kind, uv) in [Kind::Uv0, Kind::Uv1].into_iter().zip(&self.uvs) { if !uv.is_empty() { all.push(Set::spread(kind, &take(uv, used), SPREAD)?); } }
        let (colors, joints, weights) = (take(&self.colors, used), take(&self.joints, used), take(&self.weights, used));
        if !colors.is_empty() {
            if !colors.iter().flatten().all(|c| (0.0..=1.0).contains(c)) { return None; }
            let short = colors.iter().flatten().all(|c| (c * 255.0 - (c * 255.0).round()).abs() < 1e-3);
            all.push(Set::parts(Kind::Color, &colors, if short { 1 } else { 2 }));
        }
        if !joints.is_empty() {
            let short = joints.iter().flatten().all(|j| *j < 256);
            all.push(Set { kind: Kind::Joint, bytes: if short { 1 } else { 2 }, ends: vec![], columns: (0..4).map(|k| joints.iter().map(|j| j[k] as u32).collect()).collect() });
        }
        if !weights.is_empty() {
            if !weights.iter().flatten().all(|w| w.is_finite()) { return None; }
            all.push(Set::parts(Kind::Weight, &weights, 2));
        }
        Some(all)
    }
    /// The bytes. `size`: how many times bigger than in the file the mesh is in the world. `still`: the triangles keep their
    /// order (glass, where the last one covers the others). None = it has something that this code does not write: no
    /// triangles, a number that is not finite, a color out of 0 to 1, a triangle of a point that does not exist.
    pub fn write(&self, size: f32, still: bool) -> Option<Vec<u8>> {
        let count = self.points.len();
        let right = [self.normals.len(), self.tangents.len(), self.uvs[0].len(), self.uvs[1].len(), self.colors.len(), self.joints.len(), self.weights.len()].into_iter().all(|l| l == 0 || l == count);
        let lists = || std::iter::once(&self.triangles).chain(self.light.iter().map(|l| &l.1));
        let fine = lists().all(|l| !l.is_empty() && l.len() % 3 == 0 && l.iter().all(|v| (*v as usize) < count)) && self.light.iter().all(|l| l.0.is_finite());
        if !right || !fine || u32::try_from(count).is_err() { return None; }
        // The points that some triangle uses: the others do not go, and do not stretch the box.
        let mut new = vec![u32::MAX; count];
        for v in lists().flatten() { new[*v as usize] = 0; }
        let mut used = vec![];
        for (i, n) in new.iter_mut().enumerate().filter(|(_, n)| **n == 0) { *n = used.len() as u32; used.push(i as u32); }
        let sets = self.sets(&used, size)?;
        let (same, first) = join(&sets, used.len());
        let mine = |l: &[u32]| -> Vec<u32> {
            let l: Vec<u32> = l.iter().map(|v| same[new[*v as usize] as usize]).collect();
            if still { l } else { order(&l, first.len()) }
        };
        let mut list = mine(&self.triangles);
        let used = renumber(&mut list, first.len());
        let mut place = vec![u32::MAX; first.len()];
        for (i, v) in used.iter().enumerate() { place[*v as usize] = i as u32; }
        let mut out = vec![];
        let number = |out: &mut Vec<u8>, n: usize| out.extend((n as u32).to_le_bytes());
        for end in 0..2 { out.extend(sets[0].ends.iter().flat_map(|e| e[end].to_le_bytes())); }
        number(&mut out, used.len());
        number(&mut out, list.len() / 3);
        out.extend([sets.len() as u8, u8::try_from(self.light.len()).ok()?]);
        for s in &sets {
            out.extend([s.kind as u8, s.bytes as u8]);
            if s.kind != Kind::Point { out.extend(s.ends.iter().flatten().flat_map(|x| x.to_le_bytes())); }
            for c in &s.columns { write_column(used.iter().map(|i| c[first[*i as usize] as usize]), s.bytes, &mut out); }
        }
        write_triangles(&list, &mut out);
        for (error, l) in &self.light {
            // A light version uses few of the points: they get numbers of their own, and a list says which ones they are.
            let mut l = mine(l);
            let points = renumber(&mut l, first.len()).into_iter().map(|v| place[v as usize]).collect::<Vec<_>>();
            if points.contains(&u32::MAX) { return None; }
            out.extend(error.to_le_bytes());
            number(&mut out, points.len());
            number(&mut out, l.len() / 3);
            write_column(points.into_iter(), 4, &mut out);
            write_triangles(&l, &mut out);
        }
        Some(out)
    }
    /// The two corners of the box of what `write` wrote.
    pub fn bounds(mut b: &[u8]) -> Option<[[f32; 3]; 2]> {
        let b = &mut b;
        Some([[float(b)?, float(b)?, float(b)?], [float(b)?, float(b)?, float(b)?]])
    }
    /// Reads what `write` wrote. Every triangle has three points that exist.
    pub fn read(b: &[u8]) -> Option<Self> { Self::parts(b).map(|o| o.0) }
    /// The same, and the points with the triangles alone, still packed, and where they are in these bytes.
    pub fn open(all: &[u8]) -> Option<(Self, Packed, Spot)> {
        let (g, spot) = Self::parts(all)?;
        let pieces = spot.pieces().map(|p| &all[p.start as usize..p.end as usize]).concat();
        Some((g, spot.packed(&pieces)?, spot))
    }
    fn parts(all: &[u8]) -> Option<(Self, Spot)> {
        let b = all;
        let [lo, hi] = Self::bounds(b)?;
        let b = &mut &b[24..];
        let (mut g, count, triangles) = (Self::default(), number(b)?, number(b)?);
        let mut spot = Spot { head: *all.first_chunk()?, pieces: [[0; 2]; 2] };
        let piece = |from: &[u8], b: &[u8]| [(all.len() - from.len()) as u32, (all.len() - b.len()) as u32];
        let [sets, light] = bytes(b)?;
        // Every 8 numbers have at least half a byte, and every triangle has one: a wrong count asks for no memory.
        if count == 0 || count > b.len().saturating_mul(16) || triangles > b.len() { return None; }
        for _ in 0..sets {
            let from = *b;
            let [kind, wide] = bytes(b)?;
            let (kind, wide) = (*Kind::ALL.get(kind as usize)?, (1..=4).contains(&wide).then_some(wide as usize)?);
            let most = kind.most(wide);
            match kind {
                Kind::Point => {
                    g.points = spread(b, wide, count, std::array::from_fn(|k| [lo[k], hi[k]]), most)?;
                    spot.pieces[0] = piece(from, b);
                }
                Kind::Uv0 | Kind::Uv1 => { let ends = [[float(b)?, float(b)?], [float(b)?, float(b)?]]; g.uvs[(kind == Kind::Uv1) as usize] = spread(b, wide, count, ends, most)?; }
                Kind::Normal => g.normals = columns::<2>(b, wide, count)?.into_iter().map(|p| read_direction(p, TURN)).collect(),
                Kind::Tangent => g.tangents = columns::<2>(b, wide, count)?.into_iter().map(|[x, y]| { let [a, b, c] = read_direction([x >> 1, y], TURN); [a, b, c, if x & 1 == 0 { 1.0 } else { -1.0 }] }).collect(),
                Kind::Color => g.colors = columns::<4>(b, wide, count)?.into_iter().map(|c| c.map(|c| c as f32 / most as f32)).collect(),
                Kind::Joint => g.joints = columns::<4>(b, wide, count)?.into_iter().map(|c| c.map(|c| c as u16)).collect(),
                Kind::Weight => g.weights = columns::<4>(b, wide, count)?.into_iter().map(|c| c.map(|c| c as f32 / most as f32)).collect(),
            }
        }
        let fine = |l: &[u32], count: usize| l.iter().all(|v| (*v as usize) < count);
        let from = *b;
        g.triangles = read_triangles(b, triangles).filter(|l| fine(l, count))?;
        spot.pieces[1] = piece(from, b);
        for _ in 0..light {
            let (error, used, triangles) = (float(b)?, number(b)?, number(b)?);
            if used > count { return None; }
            let mut points = vec![0; used];
            read_column(b, 4, used, |i, v| points[i] = v)?;
            let l = read_triangles(b, triangles).filter(|l| fine(l, used) && fine(&points, count))?;
            g.light.push((error, l.into_iter().map(|v| points[v as usize]).collect()));
        }
        (!g.points.is_empty()).then_some((g, spot))
    }
}
/// The points and the triangles of a mesh, as small as in the file, for what reads them once in a while (a collider, a mark on
/// the ground): open, they take four times as much.
#[derive(Clone, Debug, PartialEq)]
pub struct Packed(Arc<[u8]>);
impl Packed {
    pub fn open(&self) -> Option<(Vec<[f32; 3]>, Vec<u32>)> { Geometry::read(&self.0).map(|g| (g.points, g.triangles)) }
    /// How much memory it takes.
    pub fn bytes(&self) -> usize { self.0.len() }
}
/// Where the points and the triangles are in what `Geometry::write` wrote, to read them again from the file, and what says that it
/// is still the same mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// The first bytes: the two corners of the box, how many points and how many triangles.
    head: [u8; 32],
    /// The points and the triangles, from the first byte.
    pieces: [[u32; 2]; 2],
}
impl Spot {
    /// What to read, from the first byte that `Geometry::write` wrote.
    pub fn pieces(&self) -> [Range<u64>; 3] {
        let [points, triangles] = self.pieces.map(|[from, to]| from as u64..to as u64);
        [0..self.head.len() as u64, points, triangles]
    }
    /// `read`: those pieces, one after the other. None = there is another mesh there now.
    pub fn packed(&self, read: &[u8]) -> Option<Packed> { Some(Packed([&self.head[..], &[1, 0], read.strip_prefix(&self.head)?].concat().into())) }
    /// How many points it has.
    pub fn count(&self) -> usize { number(&mut &self.head[24..]).unwrap_or(0) }
    /// The two corners of its box.
    pub fn bounds(&self) -> Option<[[f32; 3]; 2]> { Geometry::bounds(&self.head) }
}
fn bytes<const N: usize>(b: &mut &[u8]) -> Option<[u8; N]> { let (now, rest) = b.split_first_chunk()?; *b = rest; Some(*now) }
fn number(b: &mut &[u8]) -> Option<usize> { bytes(b).map(|b| u32::from_le_bytes(b) as usize) }
fn float(b: &mut &[u8]) -> Option<f32> { bytes(b).map(f32::from_le_bytes).filter(|f| f.is_finite()) }
fn columns<const N: usize>(b: &mut &[u8], wide: usize, count: usize) -> Option<Vec<[u32; N]>> {
    let mut out = vec![[0; N]; count];
    (0..N).try_for_each(|k| read_column(b, wide, count, |i, v| out[i][k] = v))?;
    Some(out)
}
fn spread<const N: usize>(b: &mut &[u8], wide: usize, count: usize, ends: [[f32; 2]; N], most: u32) -> Option<Vec<[f32; N]>> {
    let mut out = vec![[0.0; N]; count];
    for (k, [lo, hi]) in ends.into_iter().enumerate() {
        let (lo, step) = (lo as f64, (hi as f64 - lo as f64) / most as f64);
        read_column(b, wide, count, |i, v| out[i][k] = (lo + v as f64 * step) as f32)?;
    }
    Some(out)
}
/// Points with all their numbers the same are one: the new number of each point, and the first old one of each new one.
fn join(sets: &[Set], count: usize) -> (Vec<u32>, Vec<u32>) {
    let columns: Vec<&Vec<u32>> = sets.iter().flat_map(|s| &s.columns).collect();
    let (mut known, mut first) = (HashMap::<u64, u32>::with_capacity(count), vec![]);
    let same = (0..count).map(|i| {
        let key = columns.iter().fold(0u64, |h, c| (h.rotate_left(5) ^ c[i] as u64).wrapping_mul(0x517c_c1b7_2722_0a95));
        let new = first.len() as u32;
        let was = *known.entry(key).or_insert(new);
        // Two different points may have the same key: the second one just stays apart.
        if was != new && columns.iter().all(|c| c[i] == c[first[was as usize] as usize]) { return was; }
        first.push(i as u32);
        new
    }).collect();
    (same, first)
}

/// Numbers in a group.
const GROUP: usize = 8;

/// Writes one number of each point. Each one has `bytes` bytes (1 to 4).
fn write_column(values: impl ExactSizeIterator<Item = u32>, bytes: usize, out: &mut Vec<u8>) {
    let (groups, shift) = (values.len().div_ceil(GROUP), 32 - 8 * bytes as u32);
    let heads = out.len();
    out.resize(heads + (groups * bytes).div_ceil(2), 0);
    let (mut last, mut values, mut head) = (0u32, values, 0);
    for _ in 0..groups {
        let mut step = [0u32; GROUP];
        for (s, v) in step.iter_mut().zip(&mut values) {
            // The difference goes around (65535 + 1 = 0), and the sign goes to the last bit.
            let d = ((v.wrapping_sub(last) << shift) as i32) >> shift;
            (*s, last) = ((d << 1 ^ d >> 31) as u32, v);
        }
        for b in 0..bytes {
            let part = step.map(|s| s >> (8 * b) & 255);
            let bits = 32 - part.iter().fold(0, |a, p| a | p).leading_zeros() as usize;
            out[heads + head / 2] |= (bits as u8) << (head % 2 * 4);
            head += 1;
            // 8 numbers of some bits each are that many bytes.
            out.extend_from_slice(&part.iter().rev().fold(0u64, |x, p| x << bits | *p as u64).to_le_bytes()[..bits]);
        }
    }
}
/// Reads what `write_column` wrote, and leaves `b` after it. `put` gets the number of each point.
fn read_column(b: &mut &[u8], bytes: usize, count: usize, mut put: impl FnMut(usize, u32)) -> Option<()> {
    let groups = count.div_ceil(GROUP);
    let (heads, mut data) = b.split_at_checked(groups.checked_mul(bytes)?.div_ceil(2))?;
    let (mut last, mut head, all) = (0u32, 0, u32::MAX >> (32 - 8 * bytes as u32));
    for g in 0..groups {
        let mut step = [0u32; GROUP];
        for b in 0..bytes {
            let bits = (heads[head / 2] >> (head % 2 * 4) & 15) as usize;
            head += 1;
            if bits == 0 { continue; }
            if bits > 8 { return None; }
            let (now, rest) = data.split_at_checked(bits)?;
            data = rest;
            let (one, place, mut x) = ((1u64 << bits) - 1, 8 * b as u32, [0; 8]);
            x[..bits].copy_from_slice(now);
            let x = u64::from_le_bytes(x);
            for (k, s) in step.iter_mut().enumerate() { *s |= ((x >> (k * bits) & one) as u32) << place; }
        }
        let from = g * GROUP;
        for (k, s) in step.iter().enumerate().take(count - from) {
            last = last.wrapping_add(s >> 1 ^ (s & 1).wrapping_neg()) & all;
            put(from + k, last);
        }
    }
    *b = data;
    Some(())
}

/// What the last triangles had. Both sides of the work go through it in the same way.
struct Recent { sides: [(u32, u32); 16], side: usize, points: [u32; 16], point: usize, new: u32, last: u32 }
impl Recent {
    fn new() -> Self { Recent { sides: [(u32::MAX, 0); 16], side: 0, points: [u32::MAX; 16], point: 0, new: 0, last: 0 } }
    fn side(&self, back: usize) -> (u32, u32) { self.sides[self.side.wrapping_sub(back + 1) % 16] }
    fn point(&self, back: usize) -> u32 { self.points[self.point.wrapping_sub(back + 1) % 16] }
    fn keep_side(&mut self, a: u32, b: u32) { self.sides[self.side % 16] = (a, b); self.side = self.side.wrapping_add(1); }
    fn keep_point(&mut self, v: u32) { self.points[self.point % 16] = v; self.point = self.point.wrapping_add(1); }
    /// How to say the point `v`: 0 = the next new one, 1 to 14 = one of the last, 15 = its number goes to `more`.
    fn say(&mut self, v: u32, more: &mut Vec<u8>) -> u8 {
        if v == self.new { self.new += 1; self.keep_point(v); return 0; }
        if let Some(i) = (0..14).find(|i| self.point(*i) == v) { return i as u8 + 1; }
        let d = v.wrapping_sub(self.last) as i32;
        let mut z = (d << 1 ^ d >> 31) as u32;
        while z > 127 { more.push(z as u8 | 128); z >>= 7; }
        more.push(z as u8);
        self.last = v;
        self.keep_point(v);
        15
    }
    fn hear(&mut self, said: u8, more: &mut &[u8]) -> Option<u32> {
        if said == 0 { let v = self.new; self.new = v.checked_add(1)?; self.keep_point(v); return Some(v); }
        if said < 15 { return Some(self.point(said as usize - 1)); }
        let (mut z, mut at) = (0u32, 0);
        loop {
            let (b, rest) = more.split_first()?;
            *more = rest;
            z |= ((*b & 127) as u32).checked_shl(at)?;
            at += 7;
            if *b < 128 { break; }
        }
        self.last = self.last.wrapping_add(z >> 1 ^ (z & 1).wrapping_neg());
        self.keep_point(self.last);
        Some(self.last)
    }
    /// The sides of a triangle, as the one on the other side sees them.
    fn keep(&mut self, [a, b, c]: [u32; 3], shared: bool) {
        if !shared { self.keep_side(b, a); }
        self.keep_side(c, b);
        self.keep_side(a, c);
    }
}
/// Writes a list of triangles. Each one may come back with another corner first: it is the same triangle.
fn write_triangles(list: &[u32], out: &mut Vec<u8>) {
    let (mut old, mut more, first) = (Recent::new(), vec![], out.len());
    out.reserve(list.len() / 3 + 8);
    for &t in list.as_chunks::<3>().0 {
        let turn = |r: usize| [t[r], t[(r + 1) % 3], t[(r + 2) % 3]];
        match (0..15).find_map(|i| (0..3).map(turn).find(|t| old.side(i) == (t[0], t[1])).map(|t| (i, t))) {
            Some((i, t)) => { let z = old.say(t[2], &mut more); out.push((i as u8) << 4 | z); old.keep(t, true); }
            None => {
                // The new point first, if there is one: the number that comes next is a point that was there.
                let t = (0..3).map(turn).find(|t| t[0] == old.new).unwrap_or(t);
                let (a, at) = (old.say(t[0], &mut more), more.len());
                let (b, c) = (old.say(t[1], &mut more), old.say(t[2], &mut more));
                out.push(15 << 4 | a);
                more.insert(at, b << 4 | c);
                old.keep(t, false);
            }
        }
    }
    debug_assert_eq!(out.len() - first, list.len() / 3);
    out.extend(more);
}
/// Reads `count` triangles, and leaves `b` after them.
fn read_triangles(b: &mut &[u8], count: usize) -> Option<Vec<u32>> {
    let (codes, mut more) = b.split_at_checked(count)?;
    let (mut old, mut out) = (Recent::new(), Vec::with_capacity(count * 3));
    for &code in codes {
        let t = if code < 15 << 4 {
            let (a, b) = old.side((code >> 4) as usize);
            let t = [a, b, old.hear(code & 15, &mut more)?];
            old.keep(t, true);
            t
        } else {
            let a = old.hear(code & 15, &mut more)?;
            let (bc, rest) = more.split_first()?;
            more = rest;
            let t = [a, old.hear(bc >> 4, &mut more)?, old.hear(bc & 15, &mut more)?];
            old.keep(t, false);
            t
        };
        out.extend_from_slice(&t);
    }
    *b = more;
    Some(out)
}

/// Puts the triangles in an order in which the next one nearly always touches the last ones ("Fast Triangle Reordering for
/// Vertex Locality", Sander, Nehab and Barczak, 2007).
fn order(list: &[u32], points: usize) -> Vec<u32> {
    const CACHE: usize = 16;
    let all = list.as_chunks::<3>().0;
    let mut live = vec![0u32; points];
    for v in list { live[*v as usize] += 1; }
    let mut from = Vec::with_capacity(points + 1);
    from.push(0usize);
    for l in &live { from.push(from[from.len() - 1] + *l as usize); }
    let (mut at, mut around) = (from.clone(), vec![0u32; list.len()]);
    for (i, t) in all.iter().enumerate() { for v in t { let a = &mut at[*v as usize]; around[*a] = i as u32; *a += 1; } }
    let (mut when, mut now, mut done, mut out) = (vec![0usize; points], CACHE + 1, vec![false; all.len()], Vec::with_capacity(list.len()));
    let (mut back, mut near, mut first) = (Vec::<u32>::new(), Vec::<u32>::new(), 0);
    let mut fan = (points > 0).then_some(0usize);
    while let Some(f) = fan {
        near.clear();
        for &i in &around[from[f]..from[f + 1]] {
            if std::mem::replace(&mut done[i as usize], true) { continue; }
            for &v in &all[i as usize] {
                out.push(v);
                back.push(v);
                near.push(v);
                let v = v as usize;
                live[v] -= 1;
                if now - when[v] > CACHE { when[v] = now; now += 1; }
            }
        }
        // The point around here that stays longest among the last ones, if all its triangles still fit.
        let score = |v: &u32| { let v = *v as usize; if now - when[v] + 2 * live[v] as usize <= CACHE { now - when[v] } else { 0 } };
        let best = near.iter().filter(|v| live[**v as usize] > 0).fold(None, |best: Option<(usize, u32)>, v| { let s = score(v); if best.is_none_or(|b| s > b.0) { Some((s, *v)) } else { best } });
        fan = best.map(|b| b.1 as usize);
        while fan.is_none() && let Some(v) = back.pop() { if live[v as usize] > 0 { fan = Some(v as usize); } }
        while fan.is_none() && first < points { if live[first] > 0 { fan = Some(first); } first += 1; }
    }
    out
}
/// Gives the points the order in which the triangles use them. The answer has the old number of each one; points that no
/// triangle uses are not there.
fn renumber(list: &mut [u32], points: usize) -> Vec<u32> {
    let (mut place, mut used) = (vec![u32::MAX; points], vec![]);
    for v in list {
        let p = &mut place[*v as usize];
        if *p == u32::MAX { *p = used.len() as u32; used.push(*v); }
        *v = *p;
    }
    used
}

/// A direction (length 1) as two numbers of 0 to `most`: the sphere opened over a square.
fn write_direction(n: [f32; 3], most: u32) -> [u32; 2] {
    let sum = n.iter().map(|x| x.abs()).sum::<f32>();
    if !(sum > 0.0 && sum.is_finite()) { return write_direction([0.0, 1.0, 0.0], most); }
    let (mut x, mut y) = (n[0] / sum, n[1] / sum);
    if n[2] < 0.0 { (x, y) = ((1.0 - y.abs()) * 1f32.copysign(x), (1.0 - x.abs()) * 1f32.copysign(y)); }
    // `most` is even: 0 has its own number, and a wall that goes straight up stays exactly so.
    let half = (most / 2) as f32;
    [x, y].map(|v| (v * half + half).round() as u32)
}
fn read_direction(p: [u32; 2], most: u32) -> [f32; 3] {
    let half = (most / 2) as f32;
    let [x, y] = p.map(|v| (v as f32 - half) / half);
    let z = 1.0 - x.abs() - y.abs();
    let (x, y) = if z < 0.0 { ((1.0 - y.abs()) * 1f32.copysign(x), (1.0 - x.abs()) * 1f32.copysign(y)) } else { (x, y) };
    let len = (x * x + y * y + z * z).sqrt();
    [x / len, y / len, z / len]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers that look random and are always the same.
    fn noise(seed: u32) -> impl FnMut() -> u32 { let mut x = seed as u64 + 1; move || { x = x.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f); (x >> 33) as u32 } }

    #[test]
    fn columns_come_back_the_same() {
        let mut r = noise(1);
        for bytes in 1..=4usize {
            let all = u32::MAX >> (32 - 8 * bytes as u32);
            for count in [0usize, 1, 2, 15, 16, 17, 31, 32, 33, 1000] {
                for kind in 0..4 {
                    let v: Vec<u32> = (0..count as u32).map(|i| match kind { 0 => r() & all, 1 => (i * 3) & all, 2 => (all / 2).wrapping_add(r() % 9) & all, _ => if i.is_multiple_of(2) { 0 } else { all } }).collect();
                    let mut b = vec![7];
                    write_column(v.iter().copied(), bytes, &mut b);
                    b.push(9);
                    let (mut at, mut back) = (&b[1..], vec![0; count]);
                    read_column(&mut at, bytes, count, |i, x| back[i] = x).unwrap();
                    assert!(at == [9] && back == v, "{bytes} bytes, {count} numbers, {kind}");
                }
            }
        }
        // Points that go on at the same pace cost almost nothing; noise costs what it has.
        let size = |v: Vec<u32>| { let mut b = vec![]; write_column(v.into_iter(), 2, &mut b); b.len() };
        assert!(size((0..1600).map(|i| i * 5).collect()) <= 1000);
        assert!(size((0..1600).map(|_| r() & 65535).collect()) <= 1600 * 2 + 200);
    }

    /// The triangles of a grid of n x n squares, in a bad order.
    fn grid(n: u32) -> Vec<u32> {
        let mut r = noise(n);
        let mut t: Vec<[u32; 3]> = (0..n * n).flat_map(|q| { let a = q / n * (n + 1) + q % n; [[a, a + n + 1, a + 1], [a + 1, a + n + 1, a + n + 2]] }).collect();
        for i in (1..t.len()).rev() { t.swap(i, r() as usize % (i + 1)); }
        t.into_iter().flatten().collect()
    }
    /// Each triangle starting at its smallest corner, all of them in order.
    fn set(list: &[u32]) -> Vec<[u32; 3]> {
        let mut v: Vec<[u32; 3]> = list.as_chunks::<3>().0.iter().map(|t| { let k = (0..3).min_by_key(|k| t[*k]).unwrap(); [t[k], t[(k + 1) % 3], t[(k + 2) % 3]] }).collect();
        v.sort();
        v
    }

    #[test]
    fn triangles_come_back_the_same() {
        let mut r = noise(5);
        let lists = [vec![], vec![0, 1, 2], vec![2, 1, 0], vec![5, 5, 5], grid(20), order(&grid(20), 441), (0..3000).map(|_| r() % 500).collect(), (0..300).map(|_| r()).collect(), vec![u32::MAX - 1, 0, u32::MAX - 2]];
        for (i, l) in lists.iter().enumerate() {
            let mut b = vec![];
            write_triangles(l, &mut b);
            b.push(9);
            let mut at = &b[..];
            let back = read_triangles(&mut at, l.len() / 3).unwrap();
            assert_eq!(at, [9], "{i}");
            assert_eq!(set(&back), set(l), "{i}");
        }
        // In a good order, about a byte for each triangle.
        let mut l = order(&grid(60), 61 * 61);
        renumber(&mut l, 61 * 61);
        let mut b = vec![];
        write_triangles(&l, &mut b);
        assert!(b.len() < 7200 * 14 / 10, "{} bytes", b.len());
    }

    /// How many times the card works on a point, for each triangle, if it remembers the last 16.
    fn work(l: &[u32]) -> f32 {
        let (mut last, mut n) = (std::collections::VecDeque::new(), 0);
        for v in l { if !last.contains(v) { n += 1; last.push_back(*v); if last.len() > 16 { last.pop_front(); } } }
        n as f32 * 3.0 / l.len() as f32
    }
    #[test]
    fn the_order_keeps_every_triangle_and_saves_work() {
        let l = grid(60);
        let mut o = order(&l, 61 * 61);
        assert_eq!(set(&o), set(&l));
        assert!(work(&l) > 2.5 && work(&o) < 0.8, "{} -> {}", work(&l), work(&o));
        let used = renumber(&mut o, 61 * 61);
        assert_eq!(used.len(), 61 * 61);
        assert_eq!(set(&o.iter().map(|v| used[*v as usize]).collect::<Vec<_>>()), set(&l));
        assert!(o.iter().scan(0, |top, v| { let ok = *v <= *top; *top = (*top).max(v + 1); Some(ok) }).all(|ok| ok), "new points come one after the other");
        // Points that nobody uses leave; a point of many triangles and pieces that do not touch are fine.
        let mut far = vec![7, 9, 8, 100, 101, 102, 7, 8, 100];
        let o = order(&far, 200);
        assert_eq!(set(&o), set(&far));
        assert_eq!(renumber(&mut far, 200), [7, 9, 8, 100, 101, 102]);
        assert!(order(&[], 0).is_empty() && order(&[], 5).is_empty());
    }

    #[test]
    fn damaged_data_gives_nothing() {
        let mut r = noise(9);
        let l = order(&grid(12), 169);
        let mut b = vec![];
        write_triangles(&l, &mut b);
        let cut = b.len();
        let values: Vec<u32> = (0..300).map(|_| r() & 65535).collect();
        write_column(values.into_iter(), 2, &mut b);
        for at in 0..cut { assert!(read_triangles(&mut &b[..at], l.len() / 3).is_none(), "cut at {at}"); }
        for at in cut..b.len() - 1 { assert!(read_column(&mut &b[cut..at], 2, 300, |_, _| {}).is_none(), "cut at {at}"); }
        assert!(read_triangles(&mut &b[..], usize::MAX).is_none() && read_column(&mut &b[..], 4, usize::MAX, |_, _| {}).is_none());
        // Any other byte: an answer or nothing, and it never stops the program.
        for _ in 0..20_000 {
            let mut w = b.clone();
            for _ in 0..1 + r() % 4 { let i = r() as usize % w.len(); w[i] = r() as u8; }
            let _ = read_triangles(&mut &w[..], l.len() / 3);
            let _ = read_column(&mut &w[cut..], 1 + r() as usize % 4, 300, |_, _| {});
        }
    }

    #[test]
    fn directions_stay_straight() {
        let angle = |a: [f32; 3], b: [f32; 3]| { let c = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]; (c.iter().map(|x| (x * x) as f64).sum::<f64>()).sqrt().asin().to_degrees() };
        for n in [[0.0, 1.0, 0.0], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]] { assert_eq!(read_direction(write_direction(n, 4094), 4094), n); }
        let (mut r, mut worst) = (noise(3), 0.0f64);
        for _ in 0..100_000 {
            let v = [0; 3].map(|_: i32| (r() % 20_001) as f32 / 10_000.0 - 1.0);
            let len = v.iter().map(|x| x * x).sum::<f32>().sqrt();
            if len < 0.01 { continue; }
            let n = v.map(|x| x / len);
            worst = worst.max(angle(n, read_direction(write_direction(n, 4094), 4094)));
        }
        assert!(worst < 0.06, "{worst} degrees");
        assert_eq!(read_direction(write_direction([0.0; 3], 4094), 4094), [0.0, 1.0, 0.0]);
    }

    /// A ball with everything that a point can have, in triangles that do not share their points.
    fn ball(n: u32, size: f32) -> Geometry {
        let corner = |i: u32, j: u32| {
            let (a, b) = (i as f32 / n as f32 * std::f32::consts::TAU, (j as f32 / n as f32 - 0.5) * std::f32::consts::PI);
            ([b.cos() * a.sin(), b.sin(), b.cos() * a.cos()], [i as f32 / n as f32 * 3.0, j as f32 / n as f32], [a.cos(), 0.0, -a.sin(), if i.is_multiple_of(2) { 1.0 } else { -1.0 }])
        };
        let mut g = Geometry::default();
        for q in 0..n * n {
            let (i, j) = (q % n, q / n);
            for (i, j) in [(i, j), (i + 1, j), (i, j + 1), (i + 1, j), (i + 1, j + 1), (i, j + 1)] {
                let (p, uv, t) = corner(i, j);
                g.triangles.push(g.points.len() as u32);
                g.points.push(p.map(|x| x * size));
                g.normals.push(p);
                g.tangents.push(t);
                g.uvs[0].push(uv);
                g.uvs[1].push([uv[1], uv[0] * 20.0]);
                g.colors.push([(i % 5) as f32 * 51.0 / 255.0, 0.2, 1.0, 1.0]);
                g.joints.push([(j % 7) as u16, 300, 0, 1]);
                g.weights.push([0.5, 0.25, 0.25, 0.0]);
            }
        }
        g
    }
    /// Each triangle of the list `a` of one mesh is once in the list `b` of the other: the same corners, turning to the same
    /// side, whichever comes first.
    fn same(g: &Geometry, a: &[u32], r: &Geometry, b: &[u32]) -> bool {
        let near = |v: u32, w: u32| g.points[v as usize].iter().zip(&r.points[w as usize]).all(|(x, y)| (x - y).abs() < 1e-3);
        let mut left: Vec<&[u32; 3]> = b.as_chunks::<3>().0.iter().collect();
        a.len() == b.len() && a.as_chunks::<3>().0.iter().all(|t| {
            let i = left.iter().position(|u| (0..3).any(|turn| (0..3).all(|c| near(t[c], u[(c + turn) % 3]))));
            i.map(|i| left.swap_remove(i)).is_some()
        })
    }

    #[test]
    fn a_mesh_comes_back_whole_and_small() {
        let mut g = ball(24, 5.0);
        g.light = vec![(0.01, g.triangles[..600].to_vec()), (0.1, g.triangles[300..330].to_vec())];
        let b = g.write(1.0, false).unwrap();
        let (r, alone, spot) = Geometry::open(&b).unwrap();
        assert_eq!((r.triangles.len(), r.light.len()), (g.triangles.len(), 2));
        // The points and the triangles alone are the same, in less than half of the memory of the open ones.
        assert_eq!((alone.open(), spot.count(), spot.bounds()), (Some((r.points.clone(), r.triangles.clone())), r.points.len(), Geometry::bounds(&b)));
        assert!(alone.bytes() * 2 < r.points.len() * 12 + r.triangles.len() * 2, "{} bytes", alone.bytes());
        // 3,456 points for 25 x 25 places. On the seam and the poles the image is another one, and the side of the tangent
        // changes from one column to the next.
        assert!(r.points.len() <= 25 * 25, "{} points", r.points.len());
        assert!(b.len() * 12 < g.points.len() * (12 + 12 + 16 + 16 + 16 + 8 + 16), "{} bytes", b.len());
        for (a, b) in std::iter::once((&g.triangles, &r.triangles)).chain(g.light.iter().zip(&r.light).map(|(a, b)| (&a.1, &b.1))) { assert!(same(&g, a, &r, b), "{} triangles", a.len() / 3); }
        assert_eq!([r.light[0].0, r.light[1].0], [0.01, 0.1]);
        // Each point that came back is next to one of the old ones, with all it had.
        for i in 0..r.points.len() {
            let near = |a: &[f32], b: &[f32], e: f32| a.iter().zip(b).all(|(a, b)| (a - b).abs() <= e);
            let ok = (0..g.points.len()).any(|k| near(&g.points[k], &r.points[i], 2e-4) && near(&g.normals[k], &r.normals[i], 7e-4) && near(&g.tangents[k], &r.tangents[i], 7e-4) && near(&g.uvs[0][k], &r.uvs[0][i], 3e-5)
                && near(&g.uvs[1][k], &r.uvs[1][i], 2e-6) && near(&g.colors[k], &r.colors[i], 1e-6) && g.joints[k] == r.joints[i] && near(&g.weights[k], &r.weights[i], 1e-5));
            assert!(ok, "point {i}");
        }
        // Written again, it is the same.
        assert_eq!(Geometry::read(&r.write(1.0, false).unwrap()).unwrap().points.len(), r.points.len());
    }

    #[test]
    fn a_big_mesh_keeps_its_places() {
        // A wall of 1 km: places of 3 bytes. A small one that a node makes big, too.
        for (size, scale) in [(500.0, 1.0), (0.5, 1000.0)] {
            let g = ball(12, size);
            let r = Geometry::read(&g.write(scale, false).unwrap()).unwrap();
            let worst = r.points.iter().map(|p| g.points.iter().map(|q| (0..3).map(|k| (p[k] - q[k]).abs()).fold(0.0, f32::max)).fold(f32::MAX, f32::min)).fold(0.0, f32::max);
            assert!(worst * scale < 1e-4, "{worst} m");
        }
        // Both ends of the box stay exact, also where everything is in the same place.
        let g = Geometry { points: vec![[-3.1, 0.7, 2.0], [4.9, 0.7, 2.5], [0.3, 0.7, 7.3]], triangles: vec![0, 1, 2], ..Geometry::default() };
        let r = Geometry::read(&g.write(1.0, false).unwrap()).unwrap();
        for k in 0..3 { for f in [f32::min, f32::max] { assert_eq!(r.points.iter().map(|p| p[k]).reduce(f), g.points.iter().map(|p| p[k]).reduce(f)); } }
        assert!(r.normals.is_empty() && r.uvs[0].is_empty() && r.joints.is_empty());
        // A point that no triangle uses does not go, and does not stretch the box.
        let mut far = g.clone();
        far.points.insert(1, [1e9; 3]);
        far.triangles = vec![0, 2, 3];
        let b = far.write(1.0, false).unwrap();
        assert_eq!((Geometry::read(&b).unwrap(), Geometry::bounds(&b).unwrap()), (r, [[-3.1, 0.7, 2.0], [4.9, 0.7, 7.3]]));
    }

    #[test]
    fn glass_keeps_the_order_of_its_triangles() {
        let g = ball(10, 1.0);
        let r = Geometry::read(&g.write(1.0, true).unwrap()).unwrap();
        for (i, (a, b)) in g.triangles.as_chunks::<3>().0.iter().zip(r.triangles.as_chunks::<3>().0).enumerate() { assert!(same(&g, a, &r, b), "triangle {i}"); }
    }

    #[test]
    fn what_it_cannot_write_stays_as_it_is() {
        let no = |why: &str, change: &dyn Fn(&mut Geometry)| { let mut g = ball(4, 1.0); change(&mut g); assert!(g.write(1.0, false).is_none(), "{why}"); };
        no("no points", &|g| *g = Geometry::default());
        no("no triangles", &|g| g.triangles.clear());
        no("a point that does not exist", &|g| g.triangles[5] = 9999);
        no("a triangle cut in the middle", &|g| { g.triangles.pop(); });
        no("fewer normals than points", &|g| { g.normals.pop(); });
        no("a place that is not a number", &|g| g.points[3][1] = f32::NAN);
        no("a UV without end", &|g| g.uvs[1][0][0] = f32::INFINITY);
        no("a color that shines", &|g| g.colors[0][0] = 3.0);
        no("a weight that is not a number", &|g| g.weights[0][0] = f32::NAN);
        no("a light version of a point that does not exist", &|g| g.light = vec![(0.1, vec![0, 1, 9999])]);
        no("an empty light version", &|g| g.light = vec![(0.1, vec![])]);
        // A light version with a point that the whole mesh does not draw.
        no("a light version of a point that left", &|g| { g.light = vec![(0.1, vec![0, 1, 2])]; g.triangles.drain(..3); g.points[0] = [9.0; 3]; });
    }

    #[test]
    fn a_damaged_mesh_gives_nothing() {
        let mut g = ball(8, 1.0);
        g.light = vec![(0.1, g.triangles[..60].to_vec())];
        let b = g.write(1.0, false).unwrap();
        for at in 0..b.len() { assert!(Geometry::read(&b[..at]).is_none(), "cut at {at}"); }
        // Any other byte: a mesh whose triangles have points, or nothing. It never stops the program, nor asks for a lot of memory.
        let mut r = noise(11);
        for _ in 0..30_000 {
            let mut w = b.clone();
            for _ in 0..1 + r() % 4 { let i = r() as usize % if r().is_multiple_of(2) { 40 } else { w.len() }; w[i] = r() as u8; }
            if let Some(g) = Geometry::read(&w) { assert!(g.triangles.iter().chain(g.light.iter().flat_map(|l| &l.1)).all(|v| (*v as usize) < g.points.len())); }
        }
        assert!(Geometry::read(&[255; 64]).is_none() && Geometry::read(&[]).is_none());
    }
}
