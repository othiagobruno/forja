//! The geometry of a model in its ready copy (textures.rs): compact, and with light versions for when it is far away.
//!
//! - **Compact** (forja_core::compact): each part of a mesh becomes one block of bytes with its points and its triangles, in
//!   about a quarter of the size. The game opens it while the model loads (model_files.rs of the runtime).
//! - **Light versions** (forja_core::simplify): the meshes with `LEAST` triangles or more get shorter lists of triangles
//!   over the same points. Far away the game draws one of them, and nobody can tell (auto_lod.rs of the runtime). All the
//!   materials of a mesh go together, so no gap opens between them.
//! - **Repeated triangles:** many models have the same triangle two or three times in the same place. All of them are drawn
//!   and only the last one shows: the others leave the list. Not in glass, where each layer counts, nor in meshes with
//!   bones, which can take them apart. Where the image cuts holes (leaves), only with the same piece of image.
//!
//! What stays as it is: blend shapes, lines, what another program already packed, and what Bevy would not read either.
use crate::textures::{list, views};
use forja_core::{compact::{EXTENSION, Geometry}, simplify::{self, Part}};
use serde_json::{Value, json};
use std::{collections::{BTreeSet, HashMap, HashSet}, fmt::Write, rc::Rc};

/// A mesh with fewer triangles than this costs almost nothing, and each version of it is one more thing to draw.
const LEAST: usize = 1000;
/// Goes up when the blocks change, here or in forja_core (compact, simplify): the ready models are written again.
pub const RULE: u32 = 1;
/// Extensions that say nothing about the numbers of the geometry. With any other, the model stays as it is.
const KNOWN: [&str; 5] = ["KHR_materials_", "KHR_texture_", "KHR_lights_", "EXT_texture_", "KHR_mesh_quantization"];

/// The geometry of a model, ready to be written.
pub struct Compact {
    /// The index of the model without what went into the blocks.
    pub json: Value,
    /// Pieces of data (bufferViews) that nobody reads any more.
    pub gone: BTreeSet<usize>,
    /// Some mesh has light versions.
    pub light: bool,
    /// Mesh, part of the mesh, and its block.
    parts: Vec<(usize, usize, Rc<[u8]>)>,
}
/// The block of each part of a mesh, and whether it has light versions. None = the part stays as it is.
type Blocks = Vec<Option<(Rc<[u8]>, bool)>>;
/// What the models of a group already made. The ones that share a data file have many meshes that are the same: each is made
/// once, and goes into the file once.
#[derive(Default)]
pub struct Made(HashMap<String, Blocks>);
/// Where the blocks of a `Made` already are in a file.
pub type Placed = HashMap<*const u8, usize>;

/// This code can do something with a part of a mesh. Only looks at the index of the model.
fn fine(p: &Value) -> bool { p["mode"].as_u64().unwrap_or(4) == 4 && p["targets"].is_null() && p["extensions"]["KHR_draco_mesh_compression"].is_null() }
/// Some mesh of this model can be compact.
pub fn worth(j: &Value) -> bool {
    list(j, "extensionsUsed").iter().all(|e| e.as_str().is_some_and(|e| KNOWN.iter().any(|k| e.starts_with(k))))
        && list(j, "meshes").iter().flat_map(|m| list(m, "primitives")).any(fine)
}

/// A part of a mesh, as the file has it. `set`: the UVs that the color of the material uses.
struct Shape { g: Geometry, set: usize, glass: bool, holes: bool }
impl Shape {
    fn part(&self) -> Part<'_> {
        Part { points: &self.g.points, normals: &self.g.normals, uvs: self.g.uvs.get(self.set).map_or(&[], Vec::as_slice), colors: &self.g.colors, triangles: &self.g.triangles, see_through: self.glass || self.holes, holes: self.holes }
    }
}

/// Reads the numbers of a model. `bytes` gives a piece of its data (bufferView).
struct Reader<'a> { j: &'a Value, bytes: &'a dyn Fn(usize) -> Option<&'a [u8]> }
impl<'a> Reader<'a> {
    /// The bytes of each element of an accessor. None = in a way that this code does not read, or out of the data.
    fn rows(&self, a: usize, size: usize) -> Option<impl Iterator<Item = &'a [u8]>> {
        let a = self.j["accessors"].get(a).filter(|a| a["sparse"].is_null())?;
        let view = a["bufferView"].as_u64()? as usize;
        let (from, count, b) = (a["byteOffset"].as_u64().unwrap_or(0) as usize, a["count"].as_u64()? as usize, (self.bytes)(view)?);
        let step = self.j["bufferViews"][view]["byteStride"].as_u64().map_or(size, |s| s as usize);
        let end = from.checked_add(count.checked_sub(1)?.checked_mul(step)?)?.checked_add(size)?;
        (step >= size && end <= b.len()).then(|| (0..count).map(move |i| &b[from + i * step..][..size]))
    }
    /// What an accessor has: the kind of number, and whether it stands for 0 to 1.
    fn kind(&self, a: usize, shape: &str) -> Option<(u64, bool)> {
        let a = self.j["accessors"].get(a).filter(|a| a["type"] == shape)?;
        Some((a["componentType"].as_u64()?, a["normalized"] == true))
    }
    /// `N` numbers of each point. UVs, colors and weights may also be whole numbers of 8 or 16 bits, which stand for 0 to 1.
    fn floats<const N: usize>(&self, a: usize, whole: bool) -> Option<Vec<[f32; N]>> {
        let read: (usize, fn(&[u8]) -> f32) = match self.kind(a, ["SCALAR", "VEC2", "VEC3", "VEC4"][N - 1])? {
            (5126, _) => (4, |b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])),
            (5121, true) if whole => (1, |b| b[0] as f32 / 255.0),
            (5123, true) if whole => (2, |b| u16::from_le_bytes([b[0], b[1]]) as f32 / 65535.0),
            _ => return None,
        };
        Some(self.rows(a, read.0 * N)?.map(|r| std::array::from_fn(|k| read.1(&r[k * read.0..]))).collect())
    }
    fn triangles(&self, a: usize) -> Option<Vec<u32>> {
        Some(match self.kind(a, "SCALAR")?.0 {
            5121 => self.rows(a, 1)?.map(|b| b[0] as u32).collect(),
            5123 => self.rows(a, 2)?.map(|b| u16::from_le_bytes([b[0], b[1]]) as u32).collect(),
            5125 => self.rows(a, 4)?.map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect(),
            _ => return None,
        })
    }
    fn bones(&self, a: usize) -> Option<Vec<[u16; 4]>> {
        Some(match self.kind(a, "VEC4")? {
            (5121, false) => self.rows(a, 4)?.map(|b| std::array::from_fn(|k| b[k] as u16)).collect(),
            (5123, false) => self.rows(a, 8)?.map(|b| std::array::from_fn(|k| u16::from_le_bytes([b[2 * k], b[2 * k + 1]]))).collect(),
            _ => return None,
        })
    }
    /// What is behind may show: glass, or a hole in the image. And the UVs that its image uses.
    fn material(&self, p: &Value) -> (bool, bool, usize) {
        let m = p["material"].as_u64().and_then(|i| self.j["materials"].get(i as usize)).unwrap_or(&Value::Null);
        (m["alphaMode"] == "BLEND", m["alphaMode"] == "MASK", m["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"].as_u64().unwrap_or(0) as usize)
    }
    /// What tells a mesh from any other: where its numbers are, how they are read, and what else `make` looks at.
    fn mark(&self, parts: &[Value], size: f32) -> String {
        let mut s = size.to_string();
        for p in parts {
            let _ = write!(s, "|{} {} {:?}", p["mode"], fine(p), self.material(p));
            for (k, a) in p["attributes"].as_object().into_iter().flatten().map(|(k, a)| (k.as_str(), a)).chain([("", &p["indices"])]) {
                let a = a.as_u64().and_then(|a| self.j["accessors"].get(a as usize)).unwrap_or(&Value::Null);
                let view = a["bufferView"].as_u64().map_or(usize::MAX, |v| v as usize);
                let place = (self.bytes)(view).map(|b| (b.as_ptr(), b.len()));
                let _ = write!(s, " {k} {place:?} {}", self.j["bufferViews"][view]["byteStride"]);
                for k in ["byteOffset", "count", "componentType", "type", "normalized", "sparse"] { let _ = write!(s, " {}", a[k]); }
            }
        }
        s
    }
    /// The blocks of a mesh, with light versions when `light`.
    fn make(&self, parts: &[Value], size: f32, light: bool) -> Blocks {
        let mut shapes: Vec<Option<Shape>> = parts.iter().map(|p| self.shape(p)).collect();
        // A part that stays as it is keeps the others whole too: far away a gap would open between them.
        if light && parts.iter().zip(&shapes).all(|(p, s)| s.is_some() || p["mode"].as_u64().unwrap_or(4) != 4) { lighter(&mut shapes.iter_mut().flatten().collect::<Vec<_>>()); }
        shapes.into_iter().map(|s| { let s = s?; Some((s.g.write(size, s.glass)?.into(), !s.g.light.is_empty())) }).collect()
    }
    fn shape(&self, p: &Value) -> Option<Shape> {
        if !fine(p) { return None; }
        let a = |k: &str| p["attributes"][k].as_u64().map(|i| i as usize);
        let (glass, holes, set) = self.material(p);
        let uvs = |k: &str| match a(k) { Some(a) => self.floats::<2>(a, true), None => Some(vec![]) };
        let mut g = Geometry {
            points: self.floats(a("POSITION")?, false)?,
            normals: match a("NORMAL") { Some(a) => self.floats(a, false)?, None => vec![] },
            tangents: match a("TANGENT") { Some(a) => self.floats(a, false)?, None => vec![] },
            uvs: [uvs("TEXCOORD_0")?, uvs("TEXCOORD_1")?],
            colors: match a("COLOR_0") { Some(a) => self.floats::<4>(a, true).or_else(|| Some(self.floats::<3>(a, true)?.into_iter().map(|[r, g, b]| [r, g, b, 1.0]).collect()))?, None => vec![] },
            joints: match a("JOINTS_0") { Some(a) => self.bones(a)?, None => vec![] },
            weights: match a("WEIGHTS_0") { Some(a) => self.floats(a, true)?, None => vec![] },
            ..Geometry::default()
        };
        g.triangles = match p["indices"].as_u64() { Some(a) => self.triangles(a as usize)?, None => (0..g.points.len() as u32).collect() };
        if !g.triangles.len().is_multiple_of(3) || g.triangles.iter().any(|v| *v as usize >= g.points.len()) { return None; }
        if !glass && g.joints.is_empty() && !(holes && !g.colors.is_empty()) {
            let image = g.uvs.get(set).filter(|_| holes).map_or(&[][..], Vec::as_slice);
            g.triangles = once(&g.triangles, &g.points, image);
        }
        (!g.triangles.is_empty()).then_some(Shape { g, set, glass, holes })
    }
}
/// The triangles without the ones that have no area and the ones that another covers: same places and same side (and same
/// piece of the image, when there are `uvs`), drawn later. The last one is what people see.
fn once(all: &[u32], points: &[[f32; 3]], uvs: &[[f32; 2]]) -> Vec<u32> {
    let mut seen = HashSet::with_capacity(all.len() / 3);
    let mut stay: Vec<&[u32; 3]> = all.as_chunks::<3>().0.iter().rev().filter(|t| {
        // -0 and 0 are the same place.
        let p = t.map(|v| points[v as usize].map(|x| (x + 0.0).to_bits()));
        if p[0] == p[1] || p[1] == p[2] || p[0] == p[2] { return false; }
        let image = t.map(|v| uvs.get(v as usize).map_or([0; 2], |u| u.map(f32::to_bits)));
        let k = (0..3).min_by_key(|k| p[*k]).unwrap_or(0);
        seen.insert([k, (k + 1) % 3, (k + 2) % 3].map(|k| (p[k], image[k])))
    }).collect();
    stay.reverse();
    stay.into_iter().flatten().copied().collect()
}

/// The light versions of a mesh, in each of its parts.
fn lighter(all: &mut [&mut Shape]) {
    if all.iter().map(|s| s.g.triangles.len() / 3).sum::<usize>() < LEAST || all.iter().any(|s| s.g.normals.is_empty()) { return; }
    let versions = simplify::versions(&all.iter().map(|s| s.part()).collect::<Vec<_>>());
    for (i, s) in all.iter_mut().enumerate() {
        for v in &versions {
            // A part that left the mesh: one triangle without area, because a list cannot be empty.
            let l = if v.parts[i].is_empty() { vec![s.g.triangles[0]; 3] } else { v.parts[i].clone() };
            if *s.g.light.last().map_or(&s.g.triangles, |x| &x.1) != l { s.g.light.push((v.error, l)); }
        }
    }
}
/// How much the nodes enlarge each mesh, at most. 1 = no node shows it, or only with bones.
fn sizes(j: &Value) -> Vec<f32> {
    let (nodes, mut out) = (list(j, "nodes"), vec![0.0f32; list(j, "meshes").len()]);
    let numbers = |v: &Value| v.as_array().map(|v| v.iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect::<Vec<_>>());
    let below: BTreeSet<u64> = nodes.iter().flat_map(|n| list(n, "children")).filter_map(Value::as_u64).collect();
    let mut todo: Vec<(u64, f32)> = (0..nodes.len() as u64).filter(|n| !below.contains(n)).map(|n| (n, 1.0)).collect();
    // A broken file may have a node inside itself: here it only must not turn forever.
    for _ in 0..nodes.len() {
        let Some((n, above)) = todo.pop() else { break };
        let Some(n) = nodes.get(n as usize) else { continue };
        let own = match (numbers(&n["matrix"]).filter(|m| m.len() == 16), numbers(&n["scale"])) {
            (Some(m), _) => (0..3).map(|c| m[c * 4..][..3].iter().map(|x| x * x).sum::<f32>().sqrt()).fold(0.0, f32::max),
            (_, Some(s)) => s.iter().fold(0.0, |a: f32, x| a.max(x.abs())),
            _ => 1.0,
        };
        if let Some(m) = n["mesh"].as_u64().and_then(|m| out.get_mut(m as usize)).filter(|_| n["skin"].is_null()) { *m = m.max(above * own); }
        todo.extend(list(n, "children").iter().filter_map(Value::as_u64).map(|c| (c, above * own)));
    }
    out.into_iter().map(|s| if s > 0.0 { s } else { 1.0 }).collect()
}
/// Every accessor that the index of a model names, in the places where the format has them.
fn accessors(j: &mut Value, f: &mut dyn FnMut(&mut Value)) {
    fn each<'a>(v: &'a mut Value, k: &str) -> impl Iterator<Item = &'a mut Value> { v.get_mut(k).and_then(Value::as_array_mut).into_iter().flatten() }
    fn inside(v: &mut Value) -> impl Iterator<Item = &mut Value> { v.as_object_mut().into_iter().flat_map(|o| o.values_mut()) }
    for p in each(j, "meshes").flat_map(|m| each(m, "primitives")) {
        if let Some(a) = p.get_mut("attributes") { inside(a).for_each(&mut *f); }
        if let Some(a) = p.get_mut("indices") { f(a); }
        for t in each(p, "targets") { inside(t).for_each(&mut *f); }
    }
    for s in each(j, "animations").flat_map(|a| each(a, "samplers")) { for k in ["input", "output"] { if let Some(a) = s.get_mut(k) { f(a); } } }
    for s in each(j, "skins") { if let Some(a) = s.get_mut("inverseBindMatrices") { f(a); } }
}

impl Compact {
    /// Makes the blocks of a model, with light versions when `light` (the same for all the models of a `Made`). None = it stays
    /// as it is.
    pub fn of<'a>(j: &'a Value, bytes: &'a dyn Fn(usize) -> Option<&'a [u8]>, light: bool, made: &mut Made) -> Option<Self> {
        if !worth(j) { return None; }
        let (read, sizes) = (Reader { j, bytes }, sizes(j));
        let mut out = Self { json: j.clone(), gone: BTreeSet::new(), light: false, parts: vec![] };
        for (m, mesh) in list(j, "meshes").iter().enumerate() {
            let all = list(mesh, "primitives");
            let blocks = made.0.entry(read.mark(all, sizes[m])).or_insert_with(|| read.make(all, sizes[m], light));
            for (p, b) in blocks.iter().enumerate() {
                let Some((b, light)) = b else { continue };
                out.light |= light;
                out.parts.push((m, p, b.clone()));
                let p = &mut out.json["meshes"][m]["primitives"][p];
                p["attributes"] = json!({});
                if let Some(p) = p.as_object_mut() { p.shift_remove("indices"); }
            }
        }
        if out.parts.is_empty() { return None; }
        // The numbers that nobody names any more leave the index, and then the pieces of data that only they read.
        let mut named = BTreeSet::new();
        accessors(&mut out.json, &mut |a| named.extend(a.as_u64()));
        let (mut stay, mut place) = (vec![], vec![None; list(j, "accessors").len()]);
        for (i, a) in list(j, "accessors").iter().enumerate().filter(|(i, _)| named.contains(&(*i as u64))) { place[i] = Some(stay.len()); stay.push(a.clone()); }
        out.json["accessors"] = stay.into();
        accessors(&mut out.json, &mut |a| if let Some(n) = a.as_u64().and_then(|i| place.get(i as usize).copied().flatten()) { *a = n.into(); });
        let read = |j: &Value| { let mut all = BTreeSet::new(); views(j, &mut |v| { all.insert(v); }); all };
        out.gone = &read(j) - &read(&out.json);
        Some(out)
    }
    /// The blocks go to the end of a block of data of the model, and into its index. The ones that another model of the group
    /// put there are not written again.
    pub fn write(self, j: &mut Value, buffer: usize, data: &mut Vec<u8>, placed: &mut Placed) {
        fn add(j: &mut Value, k: &str, v: Value) -> usize {
            if !j[k].is_array() { j[k] = json!([]); }
            let all = j[k].as_array_mut().expect("it is a list");
            all.push(v);
            all.len() - 1
        }
        for (m, p, b) in self.parts {
            let from = *placed.entry(b.as_ptr()).or_insert_with(|| {
                data.resize(data.len().next_multiple_of(4), 0);
                data.extend_from_slice(&b);
                data.len() - b.len()
            });
            let [lo, hi] = Geometry::bounds(&b).expect("it was written now");
            let view = add(j, "bufferViews", json!({"buffer": buffer, "byteOffset": from, "byteLength": b.len()}));
            // Who loads the model asks for the box of each part. It is also what the block starts with: two points.
            let points = add(j, "accessors", json!({"bufferView": view, "componentType": 5126, "count": 2, "type": "VEC3", "min": lo, "max": hi}));
            let p = &mut j["meshes"][m]["primitives"][p];
            p["attributes"]["POSITION"] = points.into();
            p["extensions"][EXTENSION] = json!({"bufferView": view});
        }
        data.resize(data.len().next_multiple_of(4), 0);
        add(j, "extensionsUsed", EXTENSION.into());
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A model with a hill of `n` x `n` squares, 10 m wide: places and normals, UVs as whole numbers of 16 bits, and the
    /// triangles in numbers of 32 bits.
    pub(crate) fn hill(n: u32) -> (Value, Vec<u8>) {
        let (mut places, mut normals, mut uvs, mut list) = (vec![], vec![], vec![], vec![]);
        for z in 0..=n { for x in 0..=n {
            let (u, v) = (x as f32 / n as f32, z as f32 / n as f32);
            let (a, b) = (u * 6.0, v * 5.0);
            places.extend([u * 10.0, a.sin() * b.cos(), v * 10.0]);
            let up = [-0.6 * a.cos() * b.cos(), 1.0, 0.5 * a.sin() * b.sin()];
            let len = up.iter().map(|x| x * x).sum::<f32>().sqrt();
            normals.extend(up.map(|x| x / len));
            uvs.extend([u, v].map(|x| (x * 65535.0).round() as u16));
            if x < n && z < n { let i = z * (n + 1) + x; list.extend([i, i + n + 1, i + 1, i + 1, i + n + 1, i + n + 2]); }
        } }
        let points = places.len() / 3;
        let f = |v: &[f32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
        let (mut bin, mut views, mut accessors) = (vec![], vec![], vec![]);
        for (bytes, kind, count, shape) in [(f(&places), 5126, points, "VEC3"), (f(&normals), 5126, points, "VEC3"), (uvs.iter().flat_map(|x| x.to_le_bytes()).collect(), 5123, points, "VEC2"),
            (list.iter().flat_map(|x| x.to_le_bytes()).collect(), 5125, list.len(), "SCALAR")] {
            accessors.push(json!({"bufferView": views.len(), "componentType": kind, "count": count, "type": shape}));
            views.push(json!({"buffer": 0, "byteOffset": bin.len(), "byteLength": bytes.len()}));
            bin.extend_from_slice(&bytes);
        }
        accessors[0]["min"] = json!([0, -1, 0]);
        accessors[0]["max"] = json!([10, 1, 10]);
        accessors[2]["normalized"] = true.into();
        (json!({"asset": {"version": "2.0"}, "buffers": [{"byteLength": bin.len()}], "bufferViews": views, "accessors": accessors, "materials": [{"name": "grass"}],
            "meshes": [{"primitives": [{"attributes": {"POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2}, "indices": 3, "material": 0}]}], "nodes": [{"mesh": 0}], "scenes": [{"nodes": [0]}], "scene": 0}), bin)
    }
    /// How many triangles the first part of the first mesh has, and each of its versions. Every number has to be a point.
    pub(crate) fn triangles<'a>(j: &'a Value, bytes: &'a dyn Fn(usize) -> Option<&'a [u8]>) -> Vec<usize> {
        let p = &j["meshes"][0]["primitives"][0];
        if let Some(g) = open(p, bytes) { return std::iter::once(&g.triangles).chain(g.light.iter().map(|l| &l.1)).map(|l| l.len() / 3).collect(); }
        let (read, points) = (Reader { j, bytes }, j["accessors"][p["attributes"]["POSITION"].as_u64().unwrap() as usize]["count"].as_u64().unwrap() as u32);
        let l = read.triangles(p["indices"].as_u64().unwrap() as usize).unwrap();
        assert!(l.iter().all(|v| *v < points) && l.len().is_multiple_of(3));
        vec![l.len() / 3]
    }
    /// The block of a part of a mesh.
    fn open<'a>(p: &Value, bytes: &'a dyn Fn(usize) -> Option<&'a [u8]>) -> Option<Geometry> {
        let b = bytes(p["extensions"][EXTENSION]["bufferView"].as_u64()? as usize).expect("the data of the block");
        Some(Geometry::read(b).expect("a whole block"))
    }
    /// A piece of data of a model that has all of it in one block.
    fn piece<'a>(j: &Value, bin: &'a [u8], i: usize) -> Option<&'a [u8]> { let v = &j["bufferViews"][i]; bin.get(v["byteOffset"].as_u64()? as usize..)?.get(..v["byteLength"].as_u64()? as usize) }
    /// The model with its blocks, which go after all it had, and the pieces of data that nobody reads any more.
    fn compact(j: &Value, bin: &[u8], light: bool) -> Option<(Value, Vec<u8>, BTreeSet<usize>)> {
        let mut c = Compact::of(j, &|i| piece(j, bin, i), light, &mut Made::default())?;
        let (mut j, mut bin, gone) = (std::mem::take(&mut c.json), bin.to_vec(), c.gone.clone());
        assert_eq!(c.light, light && c.parts.iter().any(|p| !Geometry::read(&p.2).unwrap().light.is_empty()));
        c.write(&mut j, 0, &mut bin, &mut Placed::new());
        Some((j, bin, gone))
    }
    fn count(j: &Value, bin: &[u8]) -> Vec<usize> { triangles(j, &|i| piece(j, bin, i)) }
    /// The hill with its triangles twice: the first time with the points of `other`.
    fn twice(change: impl Fn(&mut Value, &mut Vec<u8>)) -> (Value, Vec<u8>) {
        let (mut j, mut bin) = hill(32);
        let (from, size) = (j["bufferViews"][3]["byteOffset"].as_u64().unwrap() as usize, j["bufferViews"][3]["byteLength"].as_u64().unwrap() as usize);
        let again = bin[from..from + size].to_vec();
        bin.extend(again);
        j["bufferViews"][3]["byteLength"] = (size * 2).into();
        j["accessors"][3]["count"] = (size / 2).into();
        change(&mut j, &mut bin);
        (j, bin)
    }

    #[test]
    fn a_mesh_becomes_one_block_with_lighter_versions() {
        let (j, bin) = hill(32);
        assert!(worth(&j));
        let (new, all, gone) = compact(&j, &bin, true).expect("2048 triangles");
        let n = count(&new, &all);
        assert!(n[0] == 2048 && n.len() >= 3 && n.windows(2).all(|w| w[1] * 10 <= w[0] * 7), "{n:?}");
        assert_eq!((&new["extensionsUsed"], gone.len(), list(&new, "accessors").len()), (&json!([EXTENSION]), 4, 1), "only the box is left");
        // The whole hill and its versions in less than half of what it alone took.
        assert!((all.len() - bin.len()) * 2 < bin.len(), "{} of {} bytes", all.len() - bin.len(), bin.len());
        let p = &new["meshes"][0]["primitives"][0];
        assert_eq!((p["indices"].is_null(), &p["attributes"], &p["material"]), (true, &json!({"POSITION": 0}), &json!(0)));
        // The same hill: each triangle, with the light and the image of its corners.
        let (g, was) = (open(p, &|i| piece(&new, &all, i)).unwrap(), Reader { j: &j, bytes: &|i| piece(&j, &bin, i) }.shape(&j["meshes"][0]["primitives"][0]).unwrap().g);
        assert_eq!(g.points.len(), was.points.len());
        let corners = |g: &Geometry| -> Vec<Vec<[i32; 4]>> {
            let mut v: Vec<_> = g.triangles.as_chunks::<3>().0.iter().map(|t| {
                let c = t.map(|v| { let (p, n) = (g.points[v as usize], g.normals[v as usize]); let [a, b] = g.uvs[0][v as usize].map(|x| (x * 1000.0).round() as i32); [a, b, (p[1] * 500.0).round() as i32, (n[1] * 100.0).round() as i32] });
                let k = (0..3).min_by_key(|k| c[*k]).unwrap();
                vec![c[k], c[(k + 1) % 3], c[(k + 2) % 3]]
            }).collect();
            v.sort();
            v
        };
        let far = corners(&g).iter().zip(&corners(&was)).flat_map(|(a, b)| a.iter().flatten().zip(b.iter().flatten())).map(|(a, b)| (a - b).abs()).max();
        assert!(far <= Some(1), "{far:?}");
        let [lo, hi] = [f32::min, f32::max].map(|f: fn(f32, f32) -> f32| [0, 1, 2].map(|k| was.points.iter().map(|p| p[k]).reduce(f).unwrap()));
        assert_eq!((&new["accessors"][0]["min"], &new["accessors"][0]["max"]), (&json!(lo), &json!(hi)));
        // Without the lighter versions, and a mesh that does not need them.
        assert_eq!(count_of(compact(&j, &bin, false)), [2048]);
        let (mut small, bin) = hill(16);
        assert_eq!(count_of(compact(&small, &bin, true)), [512]);
        // Two materials of one mesh count together.
        let part = small["meshes"][0]["primitives"][0].clone();
        small["meshes"][0]["primitives"] = json!([part, part]);
        assert!(count_of(compact(&small, &bin, true)).len() > 1);
    }
    fn count_of(m: Option<(Value, Vec<u8>, BTreeSet<usize>)>) -> Vec<usize> { let (j, bin, _) = m.unwrap(); count(&j, &bin) }
    /// Two models with the same data: what is the same is made once, and is in the file once.
    #[test]
    fn models_that_share_a_mesh_share_its_block() {
        let (one, bin) = hill(32);
        let (mut made, mut placed, mut all) = (Made::default(), Placed::new(), vec![]);
        let mut add = |j: &Value| {
            let mut c = Compact::of(j, &|i| piece(j, &bin, i), true, &mut made).unwrap();
            let (mut new, before) = (std::mem::take(&mut c.json), all.len());
            new["bufferViews"] = json!([]);
            c.write(&mut new, 0, &mut all, &mut placed);
            (open(&new["meshes"][0]["primitives"][0], &|i| piece(&new, &all, i)).unwrap(), new, all.len() - before)
        };
        let (a, first, size) = add(&one);
        assert!(size > 0 && !a.light.is_empty());
        // Another name and another color, and nothing else.
        let mut other = one.clone();
        (other["meshes"][0]["name"], other["materials"][0]["pbrMetallicRoughness"]) = ("other".into(), json!({"baseColorFactor": [1, 0, 0, 1]}));
        let (b, second, size) = add(&other);
        assert_eq!((size, &first["bufferViews"][0]["byteOffset"]), (0, &second["bufferViews"][0]["byteOffset"]), "it is there already");
        assert_eq!((a.triangles, a.light), (b.triangles, b.light));
        // Glass, another size in the world, or fewer triangles of the same data: not the same mesh.
        let changes: [&dyn Fn(&mut Value); 3] = [&|j| j["materials"][0]["alphaMode"] = "BLEND".into(), &|j| j["nodes"] = json!([{"mesh": 0, "scale": [9, 9, 9]}]), &|j| j["accessors"][3]["count"] = 3072.into()];
        for change in changes { let mut j = one.clone(); change(&mut j); assert!(add(&j).2 > 0); }
    }
    /// The same triangle in the same place is drawn once, unless what is behind it may show.
    #[test]
    fn repeated_triangles_leave() {
        let whole = |(j, bin): (Value, Vec<u8>)| count_of(compact(&j, &bin, false))[0];
        assert_eq!(whole(twice(|_, _| {})), 2048);
        assert_eq!(whole(twice(|j, _| j["materials"][0]["alphaMode"] = "BLEND".into())), 4096, "glass");
        assert_eq!(whole(twice(|j, _| j["materials"][0]["alphaMode"] = "MASK".into())), 2048, "leaves with the same image");
        // The second time, with other points in the same places.
        let other = |uv: u8| twice(move |j, bin| {
            let points = 33 * 33;
            let view = |j: &Value, i: usize| { let v = &j["bufferViews"][i]; (v["byteOffset"].as_u64().unwrap() as usize, v["byteLength"].as_u64().unwrap() as usize) };
            let mut new = vec![];
            for i in 0..3 {
                let (from, size) = view(j, i);
                let mut b = bin[from..from + size].to_vec();
                b.extend(bin[from..from + size].iter().map(|x| if i == 2 { x ^ uv } else { *x }));
                (j["bufferViews"][i]["byteOffset"], j["bufferViews"][i]["byteLength"]) = (new.len().into(), b.len().into());
                j["accessors"][i]["count"] = (points * 2).into();
                new.extend(b);
            }
            let (from, size) = view(j, 3);
            j["bufferViews"][3]["byteOffset"] = new.len().into();
            let l: Vec<u32> = bin[from..from + size].as_chunks::<4>().0.iter().map(|b| u32::from_le_bytes(*b)).collect();
            new.extend(l.iter().enumerate().flat_map(|(i, v)| (if i * 2 < l.len() { *v } else { v + points as u32 }).to_le_bytes()));
            *bin = new;
        });
        assert_eq!(whole(other(0)), 2048, "the last one is what people see");
        let mask = |uv| { let (mut j, bin) = other(uv); j["materials"][0]["alphaMode"] = "MASK".into(); whole((j, bin)) };
        assert_eq!((mask(0), mask(1)), (2048, 4096), "another piece of the image has its holes in other places");
    }
    #[test]
    fn what_it_cannot_read_stays_as_it_is() {
        let no = |why: &str, change: &dyn Fn(&mut Value)| { let (mut j, bin) = hill(32); change(&mut j); assert!(compact(&j, &bin, true).is_none(), "{why}"); };
        no("blend shapes", &|j| j["meshes"][0]["primitives"][0]["targets"] = json!([{"POSITION": 0}]));
        no("lines", &|j| j["meshes"][0]["primitives"][0]["mode"] = 1.into());
        no("packed", &|j| j["meshes"][0]["primitives"][0]["extensions"] = json!({"KHR_draco_mesh_compression": {"bufferView": 0}}));
        no("a place in whole numbers", &|j| j["accessors"][0]["componentType"] = 5122.into());
        no("only some places", &|j| j["accessors"][0]["sparse"] = json!({"count": 1}));
        no("out of the data", &|j| j["accessors"][1]["byteOffset"] = 12.into());
        no("a triangle of a point that does not exist", &|j| for i in 0..3 { j["accessors"][i]["count"] = 1000.into(); });
        no("a list that does not exist", &|j| j["meshes"][0]["primitives"][0]["indices"] = 99.into());
        no("no data", &|j| { j["accessors"][0].as_object_mut().unwrap().shift_remove("bufferView"); });
        no("an extension that may name numbers of its own", &|j| j["extensionsUsed"] = json!(["KHR_materials_unlit", "EXT_mesh_gpu_instancing"]));
        // Without normals the engine gives each triangle points of its own: compact, with no lighter versions.
        let (mut j, bin) = hill(32);
        j["meshes"][0]["primitives"][0]["attributes"].as_object_mut().unwrap().shift_remove("NORMAL");
        assert_eq!(count_of(compact(&j, &bin, true)), [2048]);
    }
    /// The rest of the model still finds its numbers: a part with blend shapes, the animations and the bones.
    #[test]
    fn what_stays_keeps_its_numbers() {
        let (mut j, mut bin) = hill(32);
        for k in 0..3u8 {
            let from = bin.len();
            bin.extend([k + 1; 64]);
            let view = j["bufferViews"].as_array().unwrap().len();
            j["bufferViews"].as_array_mut().unwrap().push(json!({"buffer": 0, "byteOffset": from, "byteLength": 64}));
            j["accessors"].as_array_mut().unwrap().push(json!({"name": format!("stays{k}"), "bufferView": view, "componentType": 5126, "count": 4, "type": "VEC4"}));
        }
        let part = j["meshes"][0]["primitives"][0].clone();
        j["meshes"][0]["primitives"] = json!([part, part]);
        j["meshes"][0]["primitives"][1]["targets"] = json!([{"POSITION": 0}]);
        j["skins"] = json!([{"joints": [0], "inverseBindMatrices": 4}]);
        j["animations"] = json!([{"samplers": [{"input": 5, "output": 6}], "channels": []}]);
        let (new, all, gone) = compact(&j, &bin, true).unwrap();
        assert!(gone.is_empty(), "the second part reads them all: {gone:?}");
        assert_eq!((count(&new, &all), &new["meshes"][0]["primitives"][1]), (vec![2048], &j["meshes"][0]["primitives"][1]), "and the first one has no lighter versions");
        // Without that part, only the three of the skin and the animation stay.
        j["meshes"][0]["primitives"].as_array_mut().unwrap().pop();
        let (new, _, gone) = compact(&j, &bin, true).unwrap();
        assert_eq!(gone, BTreeSet::from([0, 1, 2, 3]));
        let name = |a: &Value| new["accessors"][a.as_u64().unwrap() as usize]["name"].as_str().unwrap().to_string();
        let s = &new["animations"][0]["samplers"][0];
        assert_eq!([name(&new["skins"][0]["inverseBindMatrices"]), name(&s["input"]), name(&s["output"])], ["stays0", "stays1", "stays2"]);
        assert_eq!(new["meshes"][0]["primitives"][0]["attributes"]["POSITION"], 3);
    }
    #[test]
    fn a_mesh_is_as_big_as_its_nodes_make_it() {
        let j = json!({"meshes": [{}, {}, {}, {}], "nodes": [{"scale": [0.01, 0.01, 0.01], "children": [1, 2]}, {"mesh": 0}, {"mesh": 0, "scale": [1, -4, 2]}, {"mesh": 1, "translation": [900, 0, 0]}, {"mesh": 2, "skin": 0, "scale": [9, 9, 9]},
            {"mesh": 1, "matrix": [50,0,0,0, 0,3,0,0, 0,0,0,0, 0,0,0,1]}]});
        let v = sizes(&j);
        assert!(v.iter().zip([0.04, 50.0, 1.0, 1.0]).all(|(a, b)| (a - b).abs() < 1e-5) && v.len() == 4, "{v:?}");
        // A node inside itself, and one that does not exist.
        assert_eq!(sizes(&json!({"meshes": [{}], "nodes": [{"children": [1, 7]}, {"mesh": 0, "children": [1]}]})), [1.0]);
    }
}
