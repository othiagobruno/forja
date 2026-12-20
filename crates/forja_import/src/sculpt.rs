//! Models written as text (`models/<name>.sculta`) and built into the `.glb` the game reads.
//!
//! The text is the only source: the AI writes it, the editor panel changes its numbers and the mouse adds lines to
//! it. Only the tools use this module (Sculta is GPL-3.0-or-later); the game receives just the finished `.glb`.
use sculta_core::{EdgeSelector, FaceSelector, PolyMesh, Scene, instancing::{GlbSceneOptions, SceneExportNode, Trs}, math::Vec3};
use sculta_lang::{Dialect, eval_script};
use serde::Serialize;
use std::{ops::Range, path::Path};

/// Short reference of the language, for the guide.
pub fn language() -> String {
    let more = ["deform", "curves", "uv", "remesh", "scene"].into_iter().filter_map(|t| sculta_lang::spec_topic(t).ok()).collect::<Vec<_>>().join("\n\n");
    format!("{}\n\n{more}", sculta_lang::SPEC_PIPE)
}

/// Extension of the text of a model.
pub const EXT: &str = "sculta";
/// Largest text accepted, in bytes.
const MAX_TEXT: usize = 256 << 10;

/// The `.glb` a model text builds: same folder, same name. None when the path is not a model text.
pub fn glb_path(path: &str) -> Option<String> { Some(format!("{}.glb", path.strip_suffix(".sculta")?)) }
/// The text a `.glb` would come from (it may not exist).
pub fn source_path(glb: &str) -> Option<String> { Some(format!("{}.{EXT}", glb.strip_suffix(".glb")?)) }

/// A number of the model that a person can change: a line `width = 1.2  # @param 0.5..3 step 0.1 Width of the box`.
/// Without `@param` the number is listed too, with a range taken from its value.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Param {
    pub name: String,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<f64>,
    /// Text after the range, to show to the person
    #[serde(skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// Where the number is in the text
    #[serde(skip)]
    at: Range<usize>,
}

fn is_name(s: &str) -> bool { s.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') }

/// The numbers of the model, in the order of the text. A name set twice is left out: changing one line would not be
/// enough to know the result.
pub fn params(src: &str) -> Vec<Param> {
    let mut out: Vec<Param> = vec![];
    let mut twice = vec![];
    let mut start = 0;
    for line in src.split_inclusive('\n') {
        let here = start;
        start += line.len();
        let (code, note) = line.split_once('#').unwrap_or((line, ""));
        let Some((name, value)) = code.split_once('=') else { continue };
        let (name, number) = (name.trim(), value.trim());
        if !is_name(name) || name.starts_with('_') { continue; }
        if out.iter().any(|p| p.name == name) { twice.push(name.to_string()); continue; }
        let Some(v) = number.parse::<f64>().ok().filter(|v| v.is_finite()) else { continue };
        let at = here + code.find('=').unwrap_or(0) + 1 + (value.len() - value.trim_start().len());
        let (mut min, mut max) = if v > 0.0 { (0.0, v * 2.0) } else if v < 0.0 { (v * 2.0, 0.0) } else { (-1.0, 1.0) };
        let (mut step, mut label) = (None, String::new());
        if let Some(rest) = note.trim().strip_prefix("@param") {
            let mut words = rest.split_whitespace().peekable();
            if let Some((a, b)) = words.peek().and_then(|w| w.split_once("..")) && let (Ok(a), Ok(b)) = (a.parse::<f64>(), b.parse::<f64>()) && a.is_finite() && b.is_finite() && a < b {
                (min, max) = (a, b);
                words.next();
            }
            if words.peek() == Some(&"step") {
                words.next();
                step = words.next().and_then(|w| w.parse::<f64>().ok()).filter(|s| s.is_finite() && *s > 0.0);
            }
            label = words.collect::<Vec<_>>().join(" ");
        }
        out.push(Param { name: name.into(), value: v, min, max, step, label, at: at..at + number.len() });
    }
    out.retain(|p| !twice.contains(&p.name));
    out
}

/// A number as short text, with at most 4 decimals.
fn short(v: f64) -> String {
    let s = format!("{v:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-0" { "0".into() } else { s.into() }
}

/// Changes one number of the text and keeps everything else as it was.
pub fn set_param(src: &str, name: &str, value: f64) -> Result<String, String> {
    if !value.is_finite() { return Err(format!("'{name}': the value must be a number")); }
    let all = params(src);
    let p = all.iter().find(|p| p.name == name).ok_or_else(|| {
        let names: Vec<&str> = all.iter().map(|p| p.name.as_str()).collect();
        format!("the model has no number '{name}'. It has: {}", if names.is_empty() { "none (write one as: width = 1.2  # @param 0.5..3)".into() } else { names.join(", ") })
    })?;
    if value < p.min || value > p.max { return Err(format!("'{name}' goes from {} to {}; {} is out of it. Change the range in the text (# @param) if you need more", short(p.min), short(p.max), short(value))); }
    Ok(format!("{}{}{}", &src[..p.at.start], short(value), &src[p.at.end..]))
}

/// One part of a finished model.
#[derive(Clone, Debug, Serialize)]
pub struct Part {
    pub name: String,
    pub triangles: usize,
    /// Width, height and depth in meters, as the game sees them (Y up)
    pub size: [f32; 3],
    /// In how many places it stands. More than one: made with inst(), and the file calls them `<name>_0`, `<name>_1`...
    #[serde(skip_serializing_if = "alone")]
    pub copies: usize,
}
fn alone(copies: &usize) -> bool { *copies == 1 }

/// A finished model: the file for the game and what the mouse needs to find faces.
pub struct Built { pub glb: Vec<u8>, pub parts: Vec<Part>, pub warnings: Vec<String>, scene: Scene }

/// Builds the text. It never reads other files: `load(...)` is refused.
pub fn build(src: &str) -> Result<Built, String> {
    if src.len() > MAX_TEXT { return Err(format!("the model text is larger than {} KB", MAX_TEXT >> 10)); }
    if src.trim().is_empty() { return Err("the model text is empty; start with: body = box(1, 1, 1)".into()); }
    // A bug in the modeler must not close the editor.
    std::panic::catch_unwind(|| run(src)).unwrap_or_else(|_| Err("the modeler failed on this text; undo the last change or write that step another way".into()))
}

fn run(src: &str) -> Result<Built, String> {
    let mut scene = Scene::new();
    scene.allow_fs_import = false;
    // A hole in the surface or a broken edge is an error here, not a strange shadow in the game.
    scene.strict_manifold = true;
    let seen = eval_script(&mut scene, Dialect::Pipe, src)?;
    // Helpers another part already used (the cylinder of a hole) would go into the file too.
    let used: Vec<String> = scene.consumed_helper_names().into_iter().map(String::from).collect();
    for n in used { scene.remove_part(&n).map_err(|e| e.to_string())?; }
    let k = scene.unit.meters_per_unit();
    let part = |name: String, m: &PolyMesh, [x, y, z]: P| {
        let b = m.aabb();
        let triangles = m.faces.iter().map(|f| f.verts.len().saturating_sub(2)).sum();
        Part { name, triangles, size: [(b.max.x - b.min.x) * x, (b.max.z - b.min.z) * z, (b.max.y - b.min.y) * y].map(|v| (v * k) as f32), copies: 1 }
    };
    let mut parts: Vec<Part> = exported(&scene).into_iter().map(|(name, m)| part(name, m, [1.0; 3])).collect();
    let mut last: Option<&PolyMesh> = None;
    for c in copies(&scene) {
        let mesh: &PolyMesh = c.mesh;
        // The same inst(): one mesh in one more place.
        if last.is_some_and(|m| std::ptr::eq(m, mesh)) && let Some(p) = parts.last_mut() {
            if p.copies == 1 { p.name.truncate(p.name.len() - "_0".len()); }
            p.copies += 1;
        } else {
            parts.push(part(c.name.to_string(), mesh, c.trs.scale));
            last = Some(mesh);
        }
    }
    if parts.is_empty() { return Err("the text makes no part; give one a name, like: body = box(1, 1, 1)".into()); }
    // Sculta can draw parts of the same shape (a box and a longer box) with one mesh, and keep the size of each one in
    // its node. Here every part has its own mesh: a new size only replaces a mesh, which the open game shows at once,
    // and the parts do not share a name, so painting one does not paint the other. Copies made with inst() still share.
    let glb = scene.export_scene_glb_bytes_with_options(GlbSceneOptions { deduplicate: false, ..Default::default() }).map_err(|e| e.to_string())?;
    Ok(Built { glb, parts, warnings: seen.warnings, scene })
}

/// The parts that go into the `.glb`.
fn exported(scene: &Scene) -> Vec<(String, &PolyMesh)> {
    scene.part_names().into_iter().filter_map(|n| { let m = scene.get_part(&n).ok()?; Some((n, &**m)) }).collect()
}
/// What inst() placed: each one is a mesh and where it stands. They come after the parts.
fn copies(scene: &Scene) -> impl Iterator<Item = SceneExportNode<'_>> { scene.placed_nodes().skip(scene.part_names().len()) }

/// A flat face of the model. Positions are in the space of the model (meters, Y up).
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub part: String,
    /// How the text names it. None when no name picks this face alone (one side of a cylinder, a face among others)
    pub selector: Option<String>,
    pub center: [f32; 3],
    pub normal: [f32; 3],
    /// The polygons that make the face, and its borders (the largest first, then the holes), to draw it
    pub polygons: Vec<Vec<[f32; 3]>>,
    pub borders: Vec<Vec<[f32; 3]>>,
    /// The only edge to round (`Built::edge`). None: every edge around the face
    pub edge: Option<Edge>,
    /// Meters in one unit of the text
    unit: f64,
    /// Its polygons in the mesh, in order, and where the ray met it
    flat: Vec<usize>,
    hit: P,
    /// Middle, direction and borders of the face in the space of the text: the largest border first, then the holes
    at: P,
    out: P,
    loops: Vec<Vec<P>>,
}

/// Where a flat face meets its neighbor.
#[derive(Clone, Debug, PartialEq)]
pub struct Edge {
    /// How the text names it
    pub selector: String,
    /// Its lines, to draw it
    pub lines: Vec<[[f32; 3]; 2]>,
}

type P = [f64; 3];
/// Sculta is Z up and the game is Y up.
fn to_game(v: P) -> [f32; 3] { [v[0] as f32, v[2] as f32, -v[1] as f32] }
fn from_game(v: [f32; 3]) -> P { [v[0] as f64, -v[2] as f64, v[1] as f64] }
fn dot(a: P, b: P) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn cross(a: P, b: P) -> P { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }

/// Was this .glb built by this module? Models that came from elsewhere are never replaced.
pub fn made_here(glb: &Path) -> bool {
    use std::io::Read;
    let Ok(mut f) = std::fs::File::open(glb) else { return false };
    let mut head = [0u8; 20];
    if f.read_exact(&mut head).is_err() || &head[..4] != b"glTF" { return false; }
    let len = u32::from_le_bytes([head[12], head[13], head[14], head[15]]) as u64;
    let mut json = vec![];
    if f.take(len).read_to_end(&mut json).is_err() { return false; }
    serde_json::from_slice::<serde_json::Value>(&json).is_ok_and(|j| j["asset"]["generator"].as_str().is_some_and(|g| g.starts_with("sculta")))
}

/// Saves the .glb next to the text `rel` (a path in the project). Returns its path and whether the file changed.
pub fn write_glb(root: &Path, rel: &str, built: &Built) -> Result<(String, bool), String> {
    let glb = glb_path(rel).ok_or_else(|| format!("'{rel}': the text of a model ends in .{EXT}"))?;
    let dst = root.join(&glb);
    if dst.exists() {
        if !made_here(&dst) { return Err(format!("{glb} already exists and was not made from text; use another name")); }
        if std::fs::read(&dst).is_ok_and(|b| b == built.glb) { return Ok((glb, false)); }
    }
    if let Some(d) = dst.parent() { std::fs::create_dir_all(d).map_err(|e| format!("could not create {}: {e}", d.display()))?; }
    // Whole file or nothing: the open game never reads half a model.
    let tmp = dst.with_extension(format!("tmpglb{}", std::process::id()));
    std::fs::write(&tmp, &built.glb).and_then(|_| std::fs::rename(&tmp, &dst)).map_err(|e| format!("could not save {glb}: {e}"))?;
    Ok((glb, true))
}

impl Built {
    /// PNG of the model from four sides, drawn without a video card.
    pub fn preview(&self, size: usize) -> Result<Vec<u8>, String> { self.scene.render_preview_scene_bytes(size).map_err(|e| e.to_string()) }

    /// Pieces that the game draws, counting every copy, and their triangles.
    pub fn weight(&self) -> (usize, usize) { self.parts.iter().fold((0, 0), |(p, t), x| (p + x.copies, t + x.copies * x.triangles)) }

    /// A ray in the space of the text, with a direction of size 1. The text may use another unit (units("cm")); the
    /// game is always in meters.
    fn ray(&self, from: [f32; 3], dir: [f32; 3]) -> Option<(P, P)> {
        let (k, d) = (self.scene.unit.meters_per_unit(), from_game(dir));
        let l = dot(d, d).sqrt();
        (l >= 1e-12).then(|| (from_game(from).map(|v| v / k), d.map(|v| v / l)))
    }
    /// How far is the first copy made with inst() that the ray meets.
    fn copy_at(&self, o: P, d: P) -> Option<f64> {
        copies(&self.scene).filter_map(|c| { let (o, d) = inward(&c.trs, o, d); meet(c.mesh, o, d).map(|x| x.0) }).min_by(f64::total_cmp)
    }
    /// Is a copy made with inst() the first thing that the ray meets? Only the text changes it.
    pub fn on_copy(&self, from: [f32; 3], dir: [f32; 3]) -> bool {
        let Some((o, d)) = self.ray(from, dir) else { return false };
        self.copy_at(o, d).is_some_and(|c| exported(&self.scene).iter().all(|(_, m)| meet(m, o, d).is_none_or(|x| c < x.0)))
    }

    /// The face a ray from outside meets first. `dir` does not need to have size 1. None: no face, or a copy made with
    /// inst() in front of it, which has no shape of its own to change.
    pub fn pick(&self, from: [f32; 3], dir: [f32; 3]) -> Option<Face> {
        let k = self.scene.unit.meters_per_unit();
        let (o, d) = self.ray(from, dir)?;
        let mut best: Option<(f64, String, &PolyMesh, usize)> = None;
        for (name, m) in exported(&self.scene) {
            if let Some((t, i)) = meet(m, o, d) && best.as_ref().is_none_or(|b| t < b.0) { best = Some((t, name, m, i)); }
        }
        let (t, part, m, first) = best?;
        // A copy in the very place of the original does not hide it.
        if self.copy_at(o, d).is_some_and(|c| c < t - 1e-6) { return None; }
        let flat = region(m, first);
        let polygons = flat.iter().map(|&i| (0..m.faces[i].verts.len()).map(|j| to_game(corner(m, i, j).map(|v| v * k))).collect()).collect();
        let area: f64 = flat.iter().map(|&i| m.face_area(i)).sum();
        let mut c = [0.0; 3];
        for &i in &flat { let (w, f) = (m.face_area(i) / area.max(1e-12), m.face_centroid(i)); c = [c[0] + f.x * w, c[1] + f.y * w, c[2] + f.z * w]; }
        let n = normal_of(m, first);
        let loops = borders(m, &flat, n);
        let borders = loops.iter().map(|l| l.iter().map(|p| to_game(p.map(|v| v * k))).collect()).collect();
        Some(Face { part, selector: selector(m, &flat), center: to_game(c.map(|v| v * k)), normal: to_game(n), polygons, borders, edge: None, unit: k, flat, hit: [0, 1, 2].map(|i| o[i] + d[i] * t), at: c, out: n, loops })
    }

    /// The edge of the face closest to where the ray met it, when the text can name that edge alone.
    pub fn edge(&self, face: &Face) -> Option<Edge> {
        let mine = face.selector.as_ref()?;
        let m: &PolyMesh = self.scene.get_part(&face.part).ok()?;
        let near = m.build_adjacency();
        let sides = face.flat.iter().flat_map(|&i| { let v = &m.faces[i].verts; (0..v.len()).map(move |k| (v[k].min(v[(k + 1) % v.len()]), v[k].max(v[(k + 1) % v.len()]))) });
        // Every border of the face, with the polygon on the other side.
        let all: Vec<((usize, usize), usize)> = sides.filter_map(|s| near.edge_faces.get(&s)?.iter().find(|j| face.flat.binary_search(j).is_err()).map(|j| (s, *j))).collect();
        let at = |v: usize| { let v = m.verts[v]; [v.x, v.y, v.z] };
        let far = |s: (usize, usize)| {
            let (d, w) = (sub(at(s.1), at(s.0)), sub(face.hit, at(s.0)));
            let t = (dot(w, d) / dot(d, d).max(1e-18)).clamp(0.0, 1.0);
            let q = sub(w, d.map(|c| c * t));
            dot(q, q)
        };
        let next = region(m, all.iter().min_by(|a, b| far(a.0).total_cmp(&far(b.0)))?.1);
        let name = format!("between:{mine},{}", selector(m, &next)?);
        let mut edge: Vec<(usize, usize)> = all.iter().filter(|x| next.binary_search(&x.1).is_ok()).map(|x| x.0).collect();
        edge.sort_unstable();
        if EdgeSelector::parse_simple(&name).ok()?.select(m) != edge { return None; }
        let k = self.scene.unit.meters_per_unit();
        Some(Edge { selector: name, lines: edge.iter().map(|e| [e.0, e.1].map(|v| to_game(at(v).map(|c| c * k)))).collect() })
    }
}

/// The face of the mesh that a ray from outside meets first, and how far, in sizes of `d`.
fn meet(m: &PolyMesh, o: P, d: P) -> Option<(f64, usize)> {
    let b = m.aabb();
    let near = 1e-4 * (b.max.x - b.min.x).max(b.max.y - b.min.y).max(b.max.z - b.min.z);
    let mut best: Option<(f64, usize)> = None;
    for i in 0..m.faces.len() {
        let n = normal_of(m, i);
        let facing = dot(n, d);
        if facing > -1e-6 { continue; }
        let t = dot(sub(corner(m, i, 0), o), n) / facing;
        if t < 0.0 || best.is_some_and(|b| t >= b.0) { continue; }
        if inside(m, i, [o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t], n, near) { best = Some((t, i)); }
    }
    best
}
/// The ray as the mesh of a copy sees it: the place, the turn and the size of the copy undone. Distances along it stay the same.
fn inward(copy: &Trs, o: P, d: P) -> (P, P) {
    let at = |x: f64, y: f64, z: f64| { let p = copy.apply_point(Vec3::new(x, y, z)); [p.x, p.y, p.z] };
    let zero = at(0.0, 0.0, 0.0);
    let axes = [at(1.0, 0.0, 0.0), at(0.0, 1.0, 0.0), at(0.0, 0.0, 1.0)].map(|a| sub(a, zero));
    let undo = |v: P| axes.map(|a| dot(a, v) / dot(a, a));
    (undo(sub(o, zero)), undo(d))
}
fn corner(m: &PolyMesh, face: usize, k: usize) -> P { let v = m.verts[m.faces[face].verts[k]]; [v.x, v.y, v.z] }
fn normal_of(m: &PolyMesh, face: usize) -> P { let n = m.face_normal(face); [n.x, n.y, n.z] }

/// Is the point inside the polygon? Crossing count on the plane of the face, so hollow corners work too.
fn inside(m: &PolyMesh, face: usize, p: P, n: P, near: f64) -> bool {
    let axis = if n[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let u = cross(n, axis);
    let l = dot(u, u).sqrt().max(1e-12);
    let u = u.map(|c| c / l);
    let v = cross(n, u);
    let flat = |a: P| (dot(sub(a, p), u), dot(sub(a, p), v));
    let count = m.faces[face].verts.len();
    let mut odd = false;
    for k in 0..count {
        let (a, b) = (flat(corner(m, face, k)), flat(corner(m, face, (k + 1) % count)));
        // On the border counts as inside.
        let (d, len) = ((b.0 - a.0, b.1 - a.1), ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).max(1e-18));
        let t = (-(a.0 * d.0 + a.1 * d.1) / len).clamp(0.0, 1.0);
        if (a.0 + d.0 * t).hypot(a.1 + d.1 * t) < near * 0.1 { return true; }
        if (a.1 > 0.0) != (b.1 > 0.0) && a.0 + (0.0 - a.1) / (b.1 - a.1) * (b.0 - a.0) > 0.0 { odd = !odd; }
    }
    odd
}

/// Every polygon that makes the same flat face: same plane and connected by edges.
fn region(m: &PolyMesh, hit: usize) -> Vec<usize> {
    let (n, at) = (normal_of(m, hit), corner(m, hit, 0));
    let same = |i: usize| dot(normal_of(m, i), n) > 0.9999 && dot(sub(corner(m, i, 0), at), n).abs() < 1e-4;
    let near = m.build_adjacency();
    let (mut out, mut next) = (vec![hit], vec![hit]);
    while let Some(i) = next.pop() {
        let v = &m.faces[i].verts;
        for k in 0..v.len() {
            let (a, b) = (v[k], v[(k + 1) % v.len()]);
            for &j in near.edge_faces.get(&(a.min(b), a.max(b))).into_iter().flatten() { if !out.contains(&j) && same(j) { out.push(j); next.push(j); } }
        }
    }
    out.sort_unstable();
    out
}

/// Closed borders of a flat face: the largest first, then its holes.
fn borders(m: &PolyMesh, flat: &[usize], n: P) -> Vec<Vec<P>> {
    let mut edges: Vec<(usize, usize)> = flat.iter().flat_map(|&i| { let v = &m.faces[i].verts; (0..v.len()).map(move |k| (v[k], v[(k + 1) % v.len()])) }).collect();
    let all: std::collections::HashSet<(usize, usize)> = edges.iter().copied().collect();
    edges.retain(|(a, b)| !all.contains(&(*b, *a)));
    let mut loops = vec![];
    while let Some((first, mut at)) = edges.pop() {
        let mut ring = vec![first];
        while at != first {
            ring.push(at);
            let Some(i) = edges.iter().position(|e| e.0 == at) else { break };
            at = edges.swap_remove(i).1;
        }
        loops.push(ring.into_iter().map(|v| { let v = m.verts[v]; [v.x, v.y, v.z] }).collect::<Vec<P>>());
    }
    let area = |r: &Vec<P>| { let s = (0..r.len()).fold([0.0; 3], |s, i| { let c = cross(sub(r[i], r[0]), sub(r[(i + 1) % r.len()], r[0])); [s[0] + c[0], s[1] + c[1], s[2] + c[2]] }); dot(s, n).abs() };
    loops.sort_by(|a, b| area(b).total_cmp(&area(a)));
    loops
}

/// The shortest name that picks this face and nothing else.
fn selector(m: &PolyMesh, flat: &[usize]) -> Option<String> {
    let mut names: Vec<String> = ["top", "bottom", "front", "back", "left", "right", "max_z", "min_z", "max_x", "min_x", "max_y", "min_y"].map(String::from).into();
    // Every polygon of the face on one side of a value.
    for (axis, get) in [("x", 0), ("y", 1), ("z", 2)] {
        let of = |i: usize| { let c = m.face_centroid(i); [c.x, c.y, c.z][get] };
        let (low, high) = flat.iter().fold((f64::MAX, f64::MIN), |(a, b), &i| (a.min(of(i)), b.max(of(i))));
        let (below, above) = (0..m.faces.len()).filter(|i| !flat.contains(i)).map(of).fold((f64::MIN, f64::MAX), |(a, b), v| (if v < low { a.max(v) } else { a }, if v > high { b.min(v) } else { b }));
        if below > f64::MIN { names.push(format!("{axis}>{}", short((below + low) / 2.0))); }
        if above < f64::MAX { names.push(format!("{axis}<{}", short((above + high) / 2.0))); }
    }
    names.into_iter().find(|n| FaceSelector::parse_simple(n).is_ok_and(|s| { let mut got = s.select(m); got.sort_unstable(); got == flat }))
}

/// What the mouse does to a face. Sizes in meters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pull {
    /// Pulls the face out (or pushes it in, below zero)
    Extrude(f64),
    /// Makes a smaller face inside it
    Inset(f64),
    /// Rounds the edges around it, or only `Face::edge`
    Bevel(f64),
}

/// Adds to the end of the text the line that does it. A new pull on the same face changes the last line instead of
/// piling up another one.
pub fn pull(src: &str, face: &Face, what: Pull) -> Result<String, String> {
    let head = format!("{0} = {0} | ", face.part);
    let body = src.trim_end();
    let name = || face.selector.as_ref().ok_or_else(|| "this face can be pulled, but not changed this way: no name in the text picks it alone".to_string());
    let op = match what {
        Pull::Extrude(d) if d.abs() < 1e-4 => return Ok(src.into()),
        Pull::Inset(w) | Pull::Bevel(w) if w < 1e-4 => return Ok(src.into()),
        Pull::Extrude(d) => match &face.selector {
            Some(s) => {
                let d = d / face.unit;
                let (rest, last) = body.rsplit_once('\n').map_or(("", body), |(r, l)| (&body[..r.len() + 1], l));
                let start = format!("{head}extrude(\"{s}\", ");
                let before = last.strip_prefix(&start).and_then(|r| r.strip_suffix(')')).and_then(|n| n.trim().parse::<f64>().ok());
                // Only in the same direction: out and then in is not the same shape as the sum.
                if let Some(b) = before && b.signum() == d.signum() { return Ok(format!("{rest}{start}{})\n", short(b + d))); }
                format!("extrude(\"{s}\", {})", short(d))
            }
            None => solid(face, d / face.unit)?,
        },
        Pull::Inset(w) => format!("inset(\"{}\", {})", name()?, short(w / face.unit)),
        Pull::Bevel(w) => {
            let edges = match &face.edge { Some(e) => e.selector.clone(), None => format!("on:{}", name()?) };
            format!("bevel(\"{edges}\", {}, segs=2)", short(w / face.unit))
        }
    };
    Ok(format!("{body}\n{head}{op}\n"))
}

/// A face without a name is pulled by adding (or cutting) a solid with its outline.
fn solid(face: &Face, d: f64) -> Result<String, String> {
    if face.loops.first().is_none_or(|l| l.len() < 3) { return Err("the outline of this face could not be read; change it in the text".into()); }
    // Six decimals: the sides of the solid meet the sides of the part.
    let n = |v: f64| { let s = format!("{v:.6}"); let s = s.trim_end_matches('0').trim_end_matches('.').to_string(); if s == "-0" { "0".into() } else { s } };
    // rot(0, ry, rz) takes Z to the direction of the face; u and v are where X and Y go.
    let (ry, rz) = (face.out[2].clamp(-1.0, 1.0).acos(), if face.out[0].hypot(face.out[1]) < 1e-9 { 0.0 } else { face.out[1].atan2(face.out[0]) });
    let (u, v) = ([rz.cos() * ry.cos(), rz.sin() * ry.cos(), -ry.sin()], [-rz.sin(), rz.cos(), 0.0]);
    let ring = |l: &Vec<P>| format!("[{}]", l.iter().map(|p| { let q = sub(*p, face.at); format!("({}, {})", n(dot(q, u)), n(dot(q, v))) }).collect::<Vec<_>>().join(", "));
    let holes = if face.loops.len() > 1 { format!(", holes=[{}]", face.loops[1..].iter().map(ring).collect::<Vec<_>>().join(", ")) } else { String::new() };
    // It starts a little inside the part (or outside it, to cut), so the two always cross.
    let e = (d.abs() * 0.01).clamp(1e-4, 1e-3);
    let (op, low, high) = if d > 0.0 { ("add", -e, d) } else { ("cut", d, e) };
    Ok(format!("{op}(extrude2d({}, {}, {}{holes}) | rot(0, {}, {}) | move({}, {}, {}))", ring(&face.loops[0]), n(low), n(high), n(ry.to_degrees()), n(rz.to_degrees()), n(face.at[0]), n(face.at[1]), n(face.at[2])))
}

/// The text of a new model: a box with its measures ready to change.
pub const STARTER: &str = "# Measures: each line with @param is a slider in the editor
width = 1  # @param 0.1..5 step 0.05 Width
depth = 1  # @param 0.1..5 step 0.05 Depth
height = 1  # @param 0.1..5 step 0.05 Height

body = box(width, depth, height, z0=0) | mat(\"base\", color=(0.72, 0.74, 0.78), roughness=0.7)
";

#[cfg(test)]
mod tests {
    use super::*;

    const BOX: &str = "width = 2  # @param 0.5..3 step 0.1 Width of the box\nheight = 1\nbody = box(width, 1, height)\n";

    fn size(src: &str) -> [f32; 3] { build(src).unwrap_or_else(|e| panic!("{e}\n{src}")).parts[0].size }
    fn close(a: [f32; 3], b: [f32; 3]) { assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-3), "{a:?} != {b:?}"); }

    #[test]
    fn numbers_of_the_text() {
        let p = params(BOX);
        assert_eq!(p.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["width", "height"]);
        assert_eq!((p[0].value, p[0].min, p[0].max, p[0].step, p[0].label.as_str()), (2.0, 0.5, 3.0, Some(0.1), "Width of the box"));
        assert_eq!((p[1].min, p[1].max), (0.0, 2.0), "without @param the range comes from the value");
        assert!(params("a = 1\na = 2\n").is_empty(), "a name set twice is left out");
    }

    #[test]
    fn changing_a_number_keeps_the_rest() {
        let t = set_param(BOX, "width", 1.25).unwrap();
        assert_eq!(t, BOX.replace("width = 2 ", "width = 1.25 "));
        close(size(&t), [1.25, 1.0, 1.0]);
        assert!(set_param(BOX, "width", 9.0).unwrap_err().contains("0.5 to 3"));
        assert!(set_param(BOX, "depth", 1.0).unwrap_err().contains("width, height"));
    }

    #[test]
    fn builds_a_glb_with_the_game_axes() {
        let b = build("body = box(1, 2, 3) | mat(\"wood\", color=(0.5, 0.3, 0.1))\n").unwrap();
        assert!(b.glb.starts_with(b"glTF"));
        close(b.parts[0].size, [1.0, 3.0, 2.0]);
        assert_eq!(b.parts[0].triangles, 12);
    }

    /// For each node with a mesh: its name, the name of the mesh and whether the size of the part is in the node.
    fn nodes(b: &Built) -> Vec<(String, String, bool)> {
        let len = u32::from_le_bytes(b.glb[12..16].try_into().unwrap()) as usize;
        let j: serde_json::Value = serde_json::from_slice(&b.glb[20..20 + len]).unwrap();
        let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_string();
        j["nodes"].as_array().unwrap().iter().filter_map(|n| Some((text(&n["name"]), text(&j["meshes"][n["mesh"].as_u64()? as usize]["name"]), !n["scale"].is_null()))).collect()
    }

    #[test]
    fn parts_of_the_same_shape_keep_their_own_mesh() {
        let b = build("post = box(1, 1, 4, z0=0)\nhat = box(0.5, 0.5, 0.5, z0=9)\n").unwrap();
        assert_eq!(nodes(&b), [("hat".into(), "hat".into(), false), ("post".into(), "post".into(), false)]);
    }

    const FENCE: &str = "rail = box(3, 0.05, 0.1, z0=0.9)\n_bar = box(0.1, 0.1, 1, z0=0)\nbars = inst(_bar, at=[(-1, -0.5, 0), (0, -0.5, 0), (1, -0.5, 0)], rot=(0, 0, 45), scale=[(1, 1, 2)])\n";

    /// inst() puts one mesh in many places: the answer counts them and the file shares the mesh.
    #[test]
    fn copies_are_counted_and_share_the_mesh() {
        let b = build(FENCE).unwrap();
        assert_eq!(b.parts.iter().map(|p| (p.name.as_str(), p.copies, p.triangles)).collect::<Vec<_>>(), [("rail", 1, 12), ("bar", 3, 12)]);
        close(b.parts[1].size, [0.1, 2.0, 0.1]);
        assert_eq!(b.weight(), (4, 48));
        assert!(serde_json::to_string(&b.parts).unwrap().matches("copies").count() == 1, "only said when there is more than one");
        let all = nodes(&b);
        assert_eq!(all.iter().map(|n| n.0.as_str()).collect::<Vec<_>>(), ["rail", "bar_0", "bar_1", "bar_2"]);
        assert!(all[1].1 != "rail" && all[1..].iter().all(|n| n.1 == all[1].1), "{all:?}");
        // Only copies: it is a model too. One place only: the name stays whole.
        let one = build("_bar = box(1, 1, 1)\nbar_0 = inst(_bar, at=(0, 0, 0), name=\"post_0\")\n").unwrap();
        assert_eq!((one.parts[0].name.as_str(), one.parts[0].copies), ("post_0", 1));
    }

    /// The bars stand in front of the rail (-Y in the text, +Z in the game) and are two meters tall.
    #[test]
    fn a_copy_hides_the_face_behind_it() {
        let b = build(FENCE).unwrap();
        let look = |x: f32, y: f32| ([x, y, 9.0], [0.0, 0.0, -1.0]);
        let (p, d) = look(0.5, 0.95);
        assert!(b.pick(p, d).is_some_and(|f| f.part == "rail") && !b.on_copy(p, d), "between two bars");
        // Turned by 45 degrees, half of a bar is 0.07 wide instead of 0.05.
        for (x, y) in [(0.01, 0.95), (1.06, 0.95), (-0.99, 1.9)] { let (p, d) = look(x, y); assert!(b.pick(p, d).is_none() && b.on_copy(p, d), "{x} {y}"); }
        let (p, d) = look(0.0, 2.1);
        assert!(b.pick(p, d).is_none() && !b.on_copy(p, d), "above everything");
        let (p, d) = ([0.0, 0.95, -9.0], [0.0, 0.0, 1.0]);
        assert!(b.pick(p, d).is_some_and(|f| f.part == "rail") && !b.on_copy(p, d), "from behind the rail is in front");
        let same = build("bar = box(1, 1, 1)\nbars = inst(bar, at=[(0, 0, 0), (3, 0, 0)], name=\"more\")\n").unwrap();
        assert!(same.pick([0.0, 9.0, 0.0], [0.0, -1.0, 0.0]).is_some_and(|f| f.part == "bar"), "the copy in the same place");
    }

    #[test]
    fn never_replaces_a_model_from_elsewhere() {
        let root = std::env::temp_dir().join(format!("forja-sculpt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let b = build(BOX).unwrap();
        assert_eq!(write_glb(&root, "models/a.sculta", &b).unwrap(), ("models/a.glb".to_string(), true));
        assert_eq!(write_glb(&root, "models/a.sculta", &b).unwrap(), ("models/a.glb".to_string(), false), "the same model is not written again");
        assert!(made_here(&root.join("models/a.glb")));
        std::fs::write(root.join("models/b.glb"), b"glTF from another program").unwrap();
        assert!(write_glb(&root, "models/b.sculta", &b).unwrap_err().contains("another name"));
        assert!(b.preview(128).unwrap().starts_with(b"\x89PNG"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn helpers_stay_out_and_bases_stay_in() {
        let names = |s: &str| build(s).unwrap_or_else(|e| panic!("{e}")).parts.into_iter().map(|p| p.name).collect::<Vec<_>>();
        assert_eq!(names("hole = cyl(0.2, 3)\nbody = box(1, 1, 1) | cut(hole)\n"), ["body"]);
        assert_eq!(names("body = box(1, 1, 1)\nlid = box(1, 1, 0.1) | on(body)\n"), ["body", "lid"]);
        assert_eq!(names("body = box(1, 1, 1)\nbody = body | extrude(top, 0.2)\n"), ["body"]);
    }

    #[test]
    fn other_units_become_meters() {
        let b = build("units(\"cm\")\nbody = box(100, 100, 100)\n").unwrap();
        close(b.parts[0].size, [1.0; 3]);
        let f = b.pick([0.0, 5.0, 0.0], [0.0, -1.0, 0.0]).unwrap();
        close(f.center, [0.0, 0.5, 0.0]);
        close(size(&pull("units(\"cm\")\nbody = box(100, 100, 100)\n", &f, Pull::Extrude(0.5)).unwrap()), [1.0, 1.5, 1.0]);
    }

    #[test]
    fn errors_do_not_break() {
        assert!(build("").is_err());
        assert!(build("body = box(1, 1\n").is_err());
        assert!(build("body = load(\"/etc/hosts\")\n").is_err(), "a model never reads other files");
    }

    /// The face seen from outside, looking against `n`, through the point `at`.
    fn face(src: &str, at: [f32; 3], n: [f32; 3]) -> Face {
        build(src).unwrap_or_else(|e| panic!("{e}\n{src}")).pick([at[0] + n[0] * 9.0, at[1] + n[1] * 9.0, at[2] + n[2] * 9.0], n.map(|v| -v)).unwrap_or_else(|| panic!("no face at {at:?}"))
    }
    const UP: [f32; 3] = [0.0, 1.0, 0.0];
    const SIDES: [([f32; 3], [f32; 3]); 6] = [([1.0, 0.0, 0.0], [2.5, 1.0, 1.0]), ([-1.0, 0.0, 0.0], [2.5, 1.0, 1.0]), ([0.0, 1.0, 0.0], [2.0, 1.5, 1.0]),
        ([0.0, -1.0, 0.0], [2.0, 1.5, 1.0]), ([0.0, 0.0, 1.0], [2.0, 1.0, 1.5]), ([0.0, 0.0, -1.0], [2.0, 1.0, 1.5])];

    #[test]
    fn every_side_of_a_box_can_be_pulled() {
        for (n, grown) in SIDES {
            let at = [n[0] * 1.0, n[1] * 0.5, n[2] * 0.5];
            let f = face(BOX, at, n);
            assert_eq!(f.part, "body");
            close(f.center, at);
            close(f.normal, n);
            assert!(f.selector.is_some(), "{n:?}");
            close(size(&pull(BOX, &f, Pull::Extrude(0.5)).unwrap()), grown);
        }
        assert!(build(BOX).unwrap().pick([5.0, 5.0, 5.0], UP).is_none());
    }

    /// The way that needs no name gives the same shape.
    #[test]
    fn a_face_without_a_name_can_be_pulled_too() {
        for (n, grown) in SIDES {
            let mut f = face(BOX, [n[0] * 1.0, n[1] * 0.5, n[2] * 0.5], n);
            f.selector = None;
            close(size(&pull(BOX, &f, Pull::Extrude(0.5)).unwrap()), grown);
            let cut = pull(BOX, &f, Pull::Extrude(-0.2)).unwrap();
            let s = size(&cut);
            assert!(s.iter().zip(grown).all(|(a, b)| *a <= b) && cut.contains("cut("), "{s:?}\n{cut}");
            assert!(pull(BOX, &f, Pull::Inset(0.1)).is_err());
        }
        // One side of a cylinder, and a slope: no word of the language picks them alone.
        let cyl = "body = cyl(1, 2, segs=8)\n";
        let a = std::f32::consts::FRAC_PI_8;
        let f = face(cyl, [0.0; 3], [a.cos(), 0.0, a.sin()]);
        let t = pull(cyl, &f, Pull::Extrude(0.5)).unwrap();
        assert!(size(&t)[0] > 2.2, "{t}");
    }

    #[test]
    fn a_face_with_a_hole_keeps_the_hole() {
        let src = "body = box(2, 2, 1) | cut(cyl(0.4, 3, segs=12))\n";
        let mut f = face(src, [0.8, 0.5, 0.8], UP);
        assert_eq!(f.loops.len(), 2, "{:?}", f.loops);
        f.selector = None;
        let t = pull(src, &f, Pull::Extrude(0.5)).unwrap();
        close(size(&t), [2.0, 1.5, 2.0]);
        assert!(build(&t).unwrap().pick([0.0, 9.0, 0.0], [0.0, -1.0, 0.0]).is_none(), "the hole still goes through\n{t}");
    }

    #[test]
    fn pulling_again_changes_the_same_line() {
        let once = pull(BOX, &face(BOX, [0.0, 0.5, 0.0], UP), Pull::Extrude(0.5)).unwrap();
        let twice = pull(&once, &face(&once, [0.0, 1.0, 0.0], UP), Pull::Extrude(0.25)).unwrap();
        assert_eq!(once.lines().count(), twice.lines().count(), "{twice}");
        close(size(&twice), [2.0, 1.75, 1.0]);
        assert_eq!(pull(BOX, &face(BOX, [0.0, 0.5, 0.0], UP), Pull::Extrude(0.0)).unwrap(), BOX, "nothing pulled, nothing written");
    }

    #[test]
    fn inner_border_and_round_edges() {
        for what in [Pull::Inset(0.1), Pull::Bevel(0.1)] {
            let t = pull(BOX, &face(BOX, [0.0, 0.5, 0.0], UP), what).unwrap();
            assert!(build(&t).unwrap_or_else(|e| panic!("{e}\n{t}")).parts[0].triangles > 12, "{t}");
        }
    }

    /// Close to each side of the top: only that edge gets round, the opposite one stays sharp.
    #[test]
    fn one_edge_alone() {
        let b = build(BOX).unwrap();
        for (at, name) in [([0.0, 0.45], "front"), ([0.0, -0.45], "back"), ([0.9, 0.0], "right"), ([-0.9, 0.0], "left")] {
            let mut f = b.pick([at[0], 9.0, at[1]], [0.0, -1.0, 0.0]).unwrap();
            f.edge = b.edge(&f);
            let e = f.edge.as_ref().unwrap_or_else(|| panic!("no edge at the {name}"));
            assert!(e.selector == format!("between:top,{name}") && e.lines.len() == 1 && e.lines[0].iter().all(|p| p[1] == 0.5), "{e:?}");
            let t = pull(BOX, &f, Pull::Bevel(0.1)).unwrap();
            close(size(&t), [2.0, 1.0, 1.0]);
            let up = |x: f32, z: f32| build(&t).unwrap_or_else(|e| panic!("{e}\n{t}")).pick([x, 9.0, z], [0.0, -1.0, 0.0]).unwrap().normal[1];
            // 2 cm from the edge the rounded side is no longer flat; on the other side it still is.
            let (x, z) = (at[0].signum() * 0.98 * at[0].abs().ceil(), at[1].signum() * 0.48 * at[1].abs().ceil());
            assert!(up(x, z) < 0.99 && up(-x, -z) > 0.999, "{name}: {} {}\n{t}", up(x, z), up(-x, -z));
        }
        // The wall of a hole is many faces: no word names one of them, so there is no edge to offer.
        let hole = build("body = box(2, 2, 1) | cut(cyl(0.4, 3, segs=12))\n").unwrap();
        assert_eq!(hole.edge(&hole.pick([0.45, 9.0, 0.0], [0.0, -1.0, 0.0]).unwrap()), None);
    }

    #[test]
    fn a_new_model_starts_with_measures() {
        close(size(STARTER), [1.0; 3]);
        assert_eq!(params(STARTER).len(), 3);
    }
}
