//! Light versions of the meshes of a model, written in its ready copy (textures.rs): far away the game draws fewer
//! triangles, and nobody can tell. forja_core::simplify makes them, and the game picks one for each object in each frame
//! (auto_lod.rs of the runtime).
//!
//! - **Which meshes:** the ones with `LEAST` triangles or more, with normals and without blend shapes. All the materials of
//!   a mesh go together, so no gap opens between them.
//! - **What is written:** only lists of triangles, over the same points. Points, images, bones and the rest of the model
//!   stay as they are, and a program that does not know the lists (`simplify::EXTENSION`) shows the model as always.
//! - **Repeated triangles:** many models have the same triangle two or three times in the same place. All of them are drawn
//!   and only the last one shows: the others leave the list. Not in glass, where each layer counts, nor in meshes with
//!   bones, which can take them apart. Where the image cuts holes (leaves), only with the same piece of image.
use crate::textures::{list, views};
use forja_core::simplify::{self, EXTENSION, Part};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// A mesh with fewer triangles than this costs almost nothing, and each version of it is one more thing to draw.
const LEAST: u64 = 1000;
/// Goes up when the lists change, here or in forja_core::simplify: the ready models are written again.
pub const RULE: u32 = 1;

/// The light versions of a part of a mesh: the error of each one, and its list.
struct Light { mesh: usize, part: usize, versions: Vec<(f32, usize)> }
/// The new lists of triangles of a model.
#[derive(Default)]
pub struct Lists {
    /// Each list, and whether its numbers need 4 bytes instead of 2.
    all: Vec<(Vec<u32>, bool)>,
    /// Accessors that get another list.
    whole: BTreeMap<usize, usize>,
    light: Vec<Light>,
    /// Pieces of data (bufferViews) that nobody reads any more.
    pub gone: BTreeSet<usize>,
}

/// The meshes that get light versions, and their parts. Only looks at the index of the model.
fn meshes(j: &Value) -> impl Iterator<Item = (usize, Vec<usize>)> {
    list(j, "meshes").iter().enumerate().filter_map(move |(m, mesh)| {
        let all: Vec<(usize, &Value)> = list(mesh, "primitives").iter().enumerate().filter(|(_, p)| p["mode"].as_u64().unwrap_or(4) == 4).collect();
        let fine = |p: &Value| p["attributes"]["NORMAL"].is_u64() && p["targets"].is_null() && p["extensions"]["KHR_draco_mesh_compression"].is_null();
        let count = |p: &Value| Some(j["accessors"].get(p["indices"].as_u64()? as usize)?["count"].as_u64()? / 3);
        let total = all.iter().map(|(_, p)| count(p).filter(|_| fine(p))).sum::<Option<u64>>()?;
        (total >= LEAST).then(|| (m, all.into_iter().map(|(i, _)| i).collect()))
    })
}
/// Some mesh of this model gets light versions.
pub fn worth(j: &Value) -> bool { meshes(j).next().is_some() }

/// A part of a mesh, as the file has it.
struct Shape { points: Vec<[f32; 3]>, normals: Vec<[f32; 3]>, uvs: Vec<[f32; 2]>, colors: Vec<[f32; 4]>, triangles: Vec<u32>, see_through: bool, holes: bool, list: usize, shorter: bool }
impl Shape {
    fn part(&self) -> Part<'_> { Part { points: &self.points, normals: &self.normals, uvs: &self.uvs, colors: &self.colors, triangles: &self.triangles, see_through: self.see_through, holes: self.holes } }
    fn wide(&self) -> bool { self.points.len() > u16::MAX as usize }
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
    /// Places, directions, UVs or colors: whole numbers of 8 or 16 bits too, when they stand for 0 to 1 (or -1 to 1).
    fn floats<const N: usize>(&self, a: usize) -> Option<Vec<[f32; N]>> {
        let x = self.j["accessors"].get(a)?;
        if x["type"].as_str()? != ["SCALAR", "VEC2", "VEC3", "VEC4"][N - 1] { return None; }
        let (kind, whole) = (x["componentType"].as_u64()?, x["normalized"] == true);
        let read: (usize, fn(&[u8]) -> f32) = match kind {
            5126 => (4, |b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])),
            5121 if whole => (1, |b| b[0] as f32 / 255.0),
            5123 if whole => (2, |b| u16::from_le_bytes([b[0], b[1]]) as f32 / 65535.0),
            5120 if whole => (1, |b| (b[0] as i8 as f32 / 127.0).max(-1.0)),
            5122 if whole => (2, |b| (i16::from_le_bytes([b[0], b[1]]) as f32 / 32767.0).max(-1.0)),
            _ => return None,
        };
        Some(self.rows(a, read.0 * N)?.map(|r| std::array::from_fn(|k| read.1(&r[k * read.0..]))).collect())
    }
    /// A list of triangles, and whether its numbers have 4 bytes.
    fn numbers(&self, a: usize) -> Option<(Vec<u32>, bool)> {
        Some(match self.j["accessors"].get(a)?["componentType"].as_u64()? {
            5121 => (self.rows(a, 1)?.map(|b| b[0] as u32).collect(), false),
            5123 => (self.rows(a, 2)?.map(|b| u16::from_le_bytes([b[0], b[1]]) as u32).collect(), false),
            5125 => (self.rows(a, 4)?.map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect(), true),
            _ => return None,
        })
    }
    fn shape(&self, p: &Value) -> Option<Shape> {
        let a = |k: &str| p["attributes"][k].as_u64().map(|i| i as usize);
        let material = p["material"].as_u64().and_then(|i| self.j["materials"].get(i as usize)).unwrap_or(&Value::Null);
        // The UVs that the color of the material uses.
        let set = material["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"].as_u64().unwrap_or(0);
        let points = self.floats::<3>(a("POSITION")?)?;
        let uvs = match a(&format!("TEXCOORD_{set}")) { Some(a) => self.floats::<2>(a)?, None => vec![] };
        let colors = match a("COLOR_0") { Some(a) => self.floats::<4>(a).or_else(|| Some(self.floats::<3>(a)?.into_iter().map(|[r, g, b]| [r, g, b, 1.0]).collect()))?, None => vec![] };
        let (bones, list) = (a("JOINTS_0").is_some(), p["indices"].as_u64()? as usize);
        // What is behind may show: glass, or a hole in the image.
        let (glass, holes) = (material["alphaMode"] == "BLEND", material["alphaMode"] == "MASK");
        let (mut triangles, long) = self.numbers(list)?;
        if triangles.len() % 3 != 0 || triangles.iter().any(|v| *v as usize >= points.len()) { return None; }
        let before = triangles.len();
        if !glass && !bones && !(holes && !colors.is_empty()) { triangles = once(&triangles, &points, if holes { &uvs } else { &[] }); }
        let shorter = triangles.len() < before || long && points.len() <= u16::MAX as usize;
        (!triangles.is_empty()).then_some(Shape { normals: self.floats::<3>(a("NORMAL")?)?, points, uvs, colors, triangles, see_through: glass || holes, holes, list, shorter })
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

impl Lists {
    /// Makes the lists of a model. A mesh that cannot be read gets none: it stays as it is.
    pub fn of<'a>(j: &'a Value, bytes: &'a dyn Fn(usize) -> Option<&'a [u8]>) -> Self {
        let (mut out, read) = (Self::default(), Reader { j, bytes });
        let lists: Vec<u64> = list(j, "meshes").iter().flat_map(|m| list(m, "primitives")).filter_map(|p| p["indices"].as_u64()).collect();
        for (m, parts) in meshes(j) {
            let Some(shapes) = parts.iter().map(|p| read.shape(&j["meshes"][m]["primitives"][*p])).collect::<Option<Vec<_>>>() else { continue };
            let versions = simplify::versions(&shapes.iter().map(Shape::part).collect::<Vec<_>>());
            for (i, (p, s)) in parts.iter().zip(&shapes).enumerate() {
                // The list of the whole mesh stays when another mesh reads it too.
                if s.shorter && lists.iter().filter(|l| **l == s.list as u64).count() == 1 { let l = out.add(s.triangles.clone(), s.wide()); out.whole.insert(s.list, l); }
                let (mut light, mut last) = (vec![], &s.triangles);
                for v in &versions {
                    let l = &v.parts[i];
                    if l == last { continue; }
                    last = l;
                    // This part left the mesh: one triangle without area, because a list cannot be empty.
                    light.push((v.error, out.add(if l.is_empty() { vec![s.triangles[0]; 3] } else { l.clone() }, s.wide())));
                }
                if !light.is_empty() { out.light.push(Light { mesh: m, part: *p, versions: light }); }
            }
        }
        // The pieces of data where only the old lists were.
        let mut readers: BTreeMap<usize, usize> = BTreeMap::new();
        views(j, &mut |v| *readers.entry(v).or_default() += 1);
        let old = |a: &usize| j["accessors"][*a]["bufferView"].as_u64().map(|v| v as usize);
        for v in out.whole.keys().filter_map(old) { if let Some(n) = readers.get_mut(&v) { *n -= 1; } }
        out.gone = out.whole.keys().filter_map(old).filter(|v| readers.get(v) == Some(&0)).collect();
        out
    }
    fn add(&mut self, l: Vec<u32>, wide: bool) -> usize { self.all.push((l, wide)); self.all.len() - 1 }
    /// Some mesh has light versions. Without them the model stays as it is.
    pub fn any(&self) -> bool { !self.light.is_empty() }
    /// The lists go to the end of a block of data of the model, and into its index.
    pub fn write(self, j: &mut Value, buffer: usize, block: &mut Vec<u8>) {
        if self.all.is_empty() { return; }
        let add = |j: &mut Value, k: &str, v: Value| -> usize {
            if !j[k].is_array() { j[k] = json!([]); }
            let all = j[k].as_array_mut().expect("it is a list");
            all.push(v);
            all.len() - 1
        };
        let mut lists: Vec<Value> = vec![];
        for (l, wide) in self.all {
            block.resize(block.len().next_multiple_of(4), 0);
            let from = block.len();
            if wide { block.extend(l.iter().flat_map(|v| v.to_le_bytes())); } else { block.extend(l.iter().flat_map(|v| (*v as u16).to_le_bytes())); }
            // 34963 = a list of triangles.
            let view = add(j, "bufferViews", json!({"buffer": buffer, "byteOffset": from, "byteLength": block.len() - from, "target": 34963}));
            lists.push(json!({"bufferView": view, "componentType": if wide { 5125 } else { 5123 }, "count": l.len(), "type": "SCALAR"}));
        }
        block.resize(block.len().next_multiple_of(4), 0);
        for (a, l) in self.whole { j["accessors"][a] = lists[l].clone(); }
        for Light { mesh, part, versions } in self.light {
            let versions: Vec<Value> = versions.into_iter().map(|(e, l)| { let a = add(j, "accessors", lists[l].clone()); json!({"error": e, "indices": a}) }).collect();
            j["meshes"][mesh]["primitives"][part]["extensions"][EXTENSION] = json!({"versions": versions});
        }
        if !list(j, "extensionsUsed").iter().any(|x| x == EXTENSION) { add(j, "extensionsUsed", EXTENSION.into()); }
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
        let (read, p) = (Reader { j, bytes }, &j["meshes"][0]["primitives"][0]);
        let points = j["accessors"][p["attributes"]["POSITION"].as_u64().unwrap() as usize]["count"].as_u64().unwrap() as u32;
        let versions = list(&p["extensions"][EXTENSION], "versions");
        assert!(versions.windows(2).all(|v| v[0]["error"].as_f64() <= v[1]["error"].as_f64()), "{versions:?}");
        std::iter::once(&p["indices"]).chain(versions.iter().map(|v| &v["indices"])).map(|a| {
            let l = read.numbers(a.as_u64().unwrap() as usize).unwrap().0;
            assert!(l.iter().all(|v| *v < points) && l.len() % 3 == 0);
            l.len() / 3
        }).collect()
    }
    /// The lists of a model with its data in one block, written there.
    fn lighter(j: &Value, bin: &[u8]) -> Option<(Value, Vec<u8>, BTreeSet<usize>)> {
        let l = Lists::of(j, &|i| { let v = &j["bufferViews"][i]; bin.get(v["byteOffset"].as_u64()? as usize..)?.get(..v["byteLength"].as_u64()? as usize) });
        if !l.any() { return None; }
        let (mut j, mut bin, gone) = (j.clone(), bin.to_vec(), l.gone.clone());
        l.write(&mut j, 0, &mut bin);
        Some((j, bin, gone))
    }
    fn count(j: &Value, bin: &[u8]) -> Vec<usize> {
        triangles(j, &|i| { let v = &j["bufferViews"][i]; bin.get(v["byteOffset"].as_u64()? as usize..)?.get(..v["byteLength"].as_u64()? as usize) })
    }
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
    fn a_heavy_mesh_gets_lighter_versions() {
        let (j, bin) = hill(32);
        assert!(worth(&j));
        let (new, block, gone) = lighter(&j, &bin).expect("2048 triangles");
        let n = count(&new, &block);
        assert!(n[0] == 2048 && n.len() >= 3 && n.windows(2).all(|w| w[1] * 10 <= w[0] * 7), "{n:?}");
        assert!(block.starts_with(&bin) && new["extensionsUsed"] == json!([EXTENSION]));
        // 1089 points: numbers of 16 bits are enough, and the old list is of no use.
        assert_eq!((&new["accessors"][3]["componentType"], gone), (&json!(5123), BTreeSet::from([3])));
        // Another mesh reads the same list: it stays for both.
        let mut two = j.clone();
        two["meshes"].as_array_mut().unwrap().push(j["meshes"][0].clone());
        let (new, _, gone) = lighter(&two, &bin).unwrap();
        assert!(gone.is_empty() && new["accessors"][3] == j["accessors"][3]);
        let (mut small, bin) = hill(16);
        assert!(!worth(&small) && lighter(&small, &bin).is_none(), "512 triangles");
        // Two materials of one mesh count together.
        let part = small["meshes"][0]["primitives"][0].clone();
        small["meshes"][0]["primitives"] = json!([part, part]);
        assert!(worth(&small));
    }
    /// The same triangle in the same place is drawn once, unless what is behind it may show.
    #[test]
    fn repeated_triangles_leave() {
        let whole = |(j, bin): (Value, Vec<u8>)| { let (j, bin, _) = lighter(&j, &bin).unwrap(); count(&j, &bin)[0] };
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
        let no = |why: &str, change: &dyn Fn(&mut Value)| { let (mut j, bin) = hill(32); change(&mut j); assert!(lighter(&j, &bin).is_none(), "{why}"); };
        no("no normals", &|j| { j["meshes"][0]["primitives"][0]["attributes"].as_object_mut().unwrap().shift_remove("NORMAL"); });
        no("blend shapes", &|j| j["meshes"][0]["primitives"][0]["targets"] = json!([{"POSITION": 0}]));
        no("lines", &|j| j["meshes"][0]["primitives"][0]["mode"] = 1.into());
        no("packed", &|j| j["meshes"][0]["primitives"][0]["extensions"] = json!({"KHR_draco_mesh_compression": {"bufferView": 0}}));
        no("a place in whole numbers", &|j| j["accessors"][0]["componentType"] = 5122.into());
        no("only some places", &|j| j["accessors"][0]["sparse"] = json!({"count": 1}));
        no("out of the data", &|j| j["accessors"][1]["byteOffset"] = 12.into());
        no("a triangle of a point that does not exist", &|j| for i in 0..3 { j["accessors"][i]["count"] = 1000.into(); });
        no("a list that does not exist", &|j| j["meshes"][0]["primitives"][0]["indices"] = 99.into());
        no("no data", &|j| { j["accessors"][0].as_object_mut().unwrap().shift_remove("bufferView"); });
    }
}
