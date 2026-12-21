//! Light baker (piece 30, feature "bake": only the editor turns it on; the game on the phone only reads). It reads the meshes of the
//! `static` objects already loaded, casts rays at them on the CPU (direct light with the shadow of the `baked` lights, the sky, and the
//! light that bounces as many times as `lightmap.bounces` says) and writes `lightmaps/<scene>/<region>.lightmap` (RGB9E5) and
//! `lightmaps/<scene>/map.lightmap.json`. One file per region of piece 20: a region that goes away takes its light with it.
//! Deterministic: each point has its own seed, and the order of the lines changes nothing. Runs in a pool of its own with 4 cores,
//! and can be canceled.
use crate::*;
use parry3d::{math::Vector as PV, query::{Ray, RayCast}, shape::TriMesh};
use std::{collections::BTreeMap, path::Path, sync::{Arc, Mutex, atomic::{AtomicBool, AtomicU64, Ordering}}};

/// Malha de um objeto fixo em coordenadas do mundo, com o segundo UV. `thin`: the material draws both sides. `boxed`: the 6 faces of
/// a box, that get their second UV when the size of its square is known (until then, `uv` is the one of each face).
pub struct Part { pub id: String, pub cell: Option<region::Cell>, pub pos: Vec<Vec3>, pub nor: Vec<Vec3>, pub uv: Vec<[f32; 2]>, pub idx: Vec<[u32; 3]>, pub albedo: Vec3, pub thin: bool, pub boxed: bool }
/// Luz assada: cor ja multiplicada pela forca (lux no sol; candela nas lampadas).
#[derive(Clone)]
pub struct Lamp { pub kind: core::LightKind, pub color: Vec3, pub pos: Vec3, pub dir: Vec3, pub range: f32, pub cos_out: f32, pub cos_in: f32 }
impl Lamp {
    /// From a place: the way to the lamp, how far it is and the part of its light that gets there when nothing is in front.
    pub fn reach(&self, p: Vec3) -> (Vec3, f32, f32) {
        if self.kind == core::LightKind::Directional { return (-self.dir, 1e5, 1.0); }
        let d = self.pos - p;
        let dist = d.length().max(1e-3);
        let to = d / dist;
        let win = (1.0 - (dist / self.range.max(1e-3)).powi(4)).clamp(0.0, 1.0).powi(2);
        let cone = if self.kind == core::LightKind::Spot { ((-to).dot(self.dir) - self.cos_out) / (self.cos_in - self.cos_out).max(1e-4) } else { 1.0 };
        (to, dist, win * cone.clamp(0.0, 1.0) / (dist * dist))
    }
}
/// Tudo o que o assado precisa, tirado do mundo; o calculo roda fora dele.
pub struct Input { pub scene: String, pub hash: String, pub settings: core::lightmap::Settings, pub parts: Vec<Part>, pub lamps: Vec<Lamp>, pub sky: Dome, pub skipped: BTreeMap<String, String> }
/// Sky for the rays that hit nothing: the ambient light, equal in every direction, plus the sky's light (`sky_light`).
pub struct Dome { pub flat: Vec3, pub light: crate::envmap::SkyLight }

/// Resultado do assado, para o editor e o relatorio.
/// `grid`: the light grid, for what moves. `no_grid`: why it is missing, when the project wants it.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Report {
    pub objects: usize, pub skipped: BTreeMap<String, String>, pub files: Vec<String>, pub bytes: u64, pub density: f32, pub texels: u64, pub ms: u64,
    pub grid: Option<core::lightmap::Grid>, #[serde(skip_serializing_if = "Option::is_none")] pub no_grid: Option<String>,
}

fn lin(c: Color) -> Vec3 { let l = c.to_linear(); Vec3::new(l.red, l.green, l.blue) }

/// Le do mundo as malhas dos objetos `static` e as luzes `baked` da cena atual.
pub fn collect(world: &mut World, root: &Path) -> Result<Input, String> {
    let cur = world.resource::<Current>();
    let (name, scene) = (cur.name.clone(), cur.scene.clone().ok_or("no scene is loaded")?);
    let settings = core::ops::load_project(root).map(|p| p.lightmap).unwrap_or_default();
    if !core::lightmap::wanted(&scene) { return Err("the scene has nothing to bake: mark objects as static and a light as baked".into()); }
    let cells = region::cells(&scene);
    let mut skipped = BTreeMap::new();
    let mut parts = vec![];
    let mut objs = world.query::<(Entity, &Obj)>();
    let list: Vec<(Entity, core::GameObject)> = objs.iter(world).filter(|(_, o)| o.def.fixed).map(|(e, o)| (e, (*o.def).clone())).collect();
    let mut kids: HashMap<Entity, Vec<Entity>> = HashMap::new();
    {
        let mut ch = world.query::<&Children>();
        for (e, o) in &list { if o.components.model.is_some() { kids.insert(*e, ch.query(world).iter_descendants(*e).collect()); } }
    }
    let meshes = world.resource::<Assets<bevy::prelude::Mesh>>();
    let mats = world.resource::<Assets<StandardMaterial>>();
    // Color, and if the material draws both sides.
    let paint = |e: Entity| world.get::<MeshMaterial3d<StandardMaterial>>(e).and_then(|m| mats.get(&m.0)).map_or((Vec3::splat(0.8), false), |m| (lin(m.base_color), m.double_sided || m.cull_mode.is_none()));
    let add = |part: &mut Part, e: Entity, mesh: &bevy::prelude::Mesh, uv: Vec<[f32; 2]>| {
        let Some(g) = world.get::<GlobalTransform>(e) else { return };
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) = mesh.attribute(bevy::prelude::Mesh::ATTRIBUTE_POSITION) else { return };
        let n: Vec<[f32; 3]> = match mesh.attribute(bevy::prelude::Mesh::ATTRIBUTE_NORMAL) { Some(bevy::mesh::VertexAttributeValues::Float32x3(n)) => n.clone(), _ => vec![[0.0, 1.0, 0.0]; p.len()] };
        let base = part.pos.len() as u32;
        let m = g.affine();
        let nm = g.affine().matrix3.inverse().transpose();
        part.pos.extend(p.iter().map(|v| m.transform_point3(Vec3::from(*v))));
        part.nor.extend(n.iter().map(|v| Vec3::from(nm * bevy::math::Vec3A::from(Vec3::from(*v))).normalize_or_zero()));
        part.uv.extend(uv);
        let idx: Vec<u32> = match mesh.indices() { Some(i) => i.iter().map(|i| i as u32).collect(), None => (0..p.len() as u32).collect() };
        part.idx.extend(idx.as_chunks::<3>().0.iter().map(|t| [base + t[0], base + t[1], base + t[2]]));
    };
    for (e, o) in list {
        let cell = cells.get(&o.id).cloned().flatten();
        if o.components.scatter.is_some() { skipped.insert(o.id, "copies spread by scatter keep real-time light".into()); continue; }
        let (albedo, thin) = paint(e);
        let mut part = Part { id: o.id.clone(), cell, pos: vec![], nor: vec![], uv: vec![], idx: vec![], albedo, thin, boxed: false };
        if let Some(def) = &o.components.mesh {
            if let Some(why) = lightmap::shape_skip(def.shape) { skipped.insert(o.id, why.into()); continue; }
            let Some(mesh) = world.get::<Mesh3d>(e).and_then(|m| meshes.get(&m.0)) else { skipped.insert(o.id, "mesh didn't load".into()); continue };
            part.boxed = def.shape == core::Shape::Box;
            let uv = if part.boxed { Some(lightmap::corners()) } else { lightmap::uv1(def.shape, mesh, None) };
            let Some(uv) = uv else { skipped.insert(o.id, "mesh has no UV".into()); continue };
            add(&mut part, e, mesh, uv);
        } else if o.components.model.is_some() {
            for &k in kids.get(&e).into_iter().flatten() {
                let Some(mesh) = world.get::<Mesh3d>(k).and_then(|m| meshes.get(&m.0)) else { continue };
                let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) = mesh.attribute(bevy::prelude::Mesh::ATTRIBUTE_UV_1) else { continue };
                if part.idx.is_empty() { (part.albedo, part.thin) = paint(k); }
                add(&mut part, k, mesh, uv.clone());
            }
            if part.idx.is_empty() { skipped.insert(o.id, "model has no second UV (TEXCOORD_1): it keeps real-time light".into()); continue; }
        } else { skipped.insert(o.id, "only a shape or a model gets baked light".into()); continue; }
        parts.push(part);
    }
    let mut lamps = vec![];
    let mut q = world.query::<(&Obj, &GlobalTransform, Option<&DirectionalLight>, Option<&PointLight>, Option<&SpotLight>)>();
    for (o, g, d, p, s) in q.iter(world) {
        if !o.def.components.light.as_ref().is_some_and(|l| l.baked) { continue; }
        let (pos, dir) = (g.translation(), g.forward().as_vec3());
        if let Some(d) = d { lamps.push(Lamp { kind: core::LightKind::Directional, color: lin(d.color) * d.illuminance, pos, dir, range: 0.0, cos_out: 0.0, cos_in: 0.0 }); }
        if let Some(p) = p { lamps.push(Lamp { kind: core::LightKind::Point, color: lin(p.color) * p.intensity / (4.0 * std::f32::consts::PI), pos, dir, range: p.range, cos_out: -1.0, cos_in: -1.0 }); }
        if let Some(s) = s { lamps.push(Lamp { kind: core::LightKind::Spot, color: lin(s.color) * s.intensity / (4.0 * std::f32::consts::PI), pos, dir, range: s.range, cos_out: s.outer_angle.cos(), cos_in: s.inner_angle.cos() }); }
    }
    let a = world.resource::<GlobalAmbientLight>();
    let sky = Dome { flat: lin(a.color) * a.brightness, light: world.get_resource().copied().unwrap_or_default() };
    parts.sort_by(|a, b| a.id.cmp(&b.id));
    lamps.sort_by(|a, b| a.pos.to_array().partial_cmp(&b.pos.to_array()).unwrap_or(std::cmp::Ordering::Equal));
    Ok(Input { hash: core::lightmap::hash(&scene, &settings), scene: name, settings, parts, lamps, sky, skipped })
}

/// Um retangulo no arquivo da regiao: onde o objeto foi parar.
struct Slot { part: usize, page: usize, x: u32, y: u32, w: u32, h: u32 }
impl Slot {
    /// Where a second UV of the object falls, in points of the image.
    fn point(&self, uv: [f32; 2]) -> Vec2 { Vec2::new(self.x as f32 + uv[0] * self.w as f32, self.y as f32 + uv[1] * self.h as f32) }
}
pub(crate) struct Page { cell: String, w: u32, h: u32 }
const PAD: u32 = 2;
const MAX_SIDE: u32 = 2048;

fn area(p: &Part) -> f32 { p.idx.iter().map(|t| (p.pos[t[1] as usize] - p.pos[t[0] as usize]).cross(p.pos[t[2] as usize] - p.pos[t[0] as usize]).length() * 0.5).sum() }

/// Lado de cada objeto pela area dele, e prateleiras num arquivo por regiao (ate 2048 de lado; passou, outro arquivo).
fn layout(parts: &[Part], density: f32) -> (Vec<Page>, Vec<Slot>) {
    let mut by_cell: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, p) in parts.iter().enumerate() { by_cell.entry(p.cell.map_or("all".into(), |(x, z)| format!("r{x}_{z}"))).or_default().push(i); }
    let (mut pages, mut slots) = (vec![], vec![]);
    for (cell, mut ids) in by_cell {
        let side = |i: usize| {
            let n = (area(&parts[i]).sqrt() * density).ceil() as u32;
            // The 3 x 2 faces of a box get whole points.
            if parts[i].boxed { n.clamp(1, 1020).next_multiple_of(6) } else { n.clamp(8, 1024) }
        };
        ids.sort_by(|a, b| side(*b).cmp(&side(*a)).then(parts[*a].id.cmp(&parts[*b].id)));
        let total: u64 = ids.iter().map(|i| ((side(*i) + PAD) as u64).pow(2)).sum();
        let w = ((total as f64 * 1.15).sqrt().ceil() as u32).max(side(ids[0]) + PAD).next_power_of_two().clamp(16, MAX_SIDE);
        let (mut x, mut y, mut row) = (0u32, 0u32, 0u32);
        let mut page = pages.len();
        pages.push(Page { cell: cell.clone(), w, h: 0 });
        for i in ids {
            let s = side(i);
            if x + s + PAD > w { x = 0; y += row; row = 0; }
            if y + s + PAD > MAX_SIDE { pages[page].h = y.next_power_of_two(); page = pages.len(); pages.push(Page { cell: cell.clone(), w, h: 0 }); x = 0; y = 0; row = 0; }
            slots.push(Slot { part: i, page, x: x + PAD / 2, y: y + PAD / 2, w: s, h: s });
            x += s + PAD;
            row = row.max(s + PAD);
        }
        pages[page].h = (y + row).next_power_of_two().max(4);
    }
    (pages, slots)
}

/// Ponto da superficie que cai num texel. `step`: the farthest, in meters, that its neighbors on the same surface can be.
#[derive(Clone, Copy)]
struct Sample { page: u32, texel: u32, pos: Vec3, nor: Vec3, step: f32 }

/// `texel`: meters between two points, as the project asks for.
fn raster(parts: &[Part], slots: &[Slot], pages: &[Page], texel: f32) -> Vec<Sample> {
    let mut out: BTreeMap<(u32, u32), Sample> = BTreeMap::new();
    for s in slots {
        let p = &parts[s.part];
        let w = pages[s.page].w;
        for t in &p.idx {
            let [a, b, c] = t.map(|i| s.point(p.uv[i as usize]));
            let d = (b - a).perp_dot(c - a);
            if d.abs() < 1e-9 { continue; }
            let (ab, ac) = (p.pos[t[1] as usize] - p.pos[t[0] as usize], p.pos[t[2] as usize] - p.pos[t[0] as usize]);
            // What a place moves in the scene from one point of the image to the next, along X and along Y.
            let step = Vec2::new((ab * (c - a).y - ac * (b - a).y).length(), (ac * (b - a).x - ab * (c - a).x).length()) / d.abs();
            let (lo, hi) = (a.min(b).min(c), a.max(b).max(c));
            // The edge of a face of a box touches the floor or the next wall: its light is the one of a bit further in.
            let inner = if p.boxed { (Vec2::splat(texel * 0.3) / step.max(Vec2::splat(1e-6))).min((hi - lo) * 0.25) } else { Vec2::ZERO };
            for ty in (lo.y.floor() as i64).max(s.y as i64)..=(hi.y.ceil() as i64).min((s.y + s.h) as i64 - 1) {
                for tx in (lo.x.floor() as i64).max(s.x as i64)..=(hi.x.ceil() as i64).min((s.x + s.w) as i64 - 1) {
                    let q = Vec2::new(tx as f32 + 0.5, ty as f32 + 0.5);
                    let (w1, w2) = ((q - a).perp_dot(c - a) / d, (b - a).perp_dot(q - a) / d);
                    let w0 = 1.0 - w1 - w2;
                    const E: f32 = -0.02;
                    if w0 < E || w1 < E || w2 < E { continue; }
                    let q = if p.boxed { q.clamp(lo + inner, hi - inner) } else { q };
                    let (w1, w2) = ((q - a).perp_dot(c - a) / d, (b - a).perp_dot(q - a) / d);
                    let w0 = 1.0 - w1 - w2;
                    let [i0, i1, i2] = t.map(|i| i as usize);
                    let pos = p.pos[i0] * w0 + p.pos[i1] * w1 + p.pos[i2] * w2;
                    let nor = (p.nor[i0] * w0 + p.nor[i1] * w1 + p.nor[i2] * w2).normalize_or_zero();
                    let texel = ty as u32 * w + tx as u32;
                    out.insert((s.page as u32, texel), Sample { page: s.page as u32, texel, pos, nor, step: step.element_sum() });
                }
            }
        }
    }
    out.into_values().collect()
}

/// Cena para os raios: todas as malhas fixas juntas, com a cor de cada triangulo.
pub(crate) struct World3 { mesh: Option<TriMesh>, pub albedo: Vec<Vec3>, pub normal: Vec<Vec3>, pub thin: Vec<bool> }
impl World3 {
    pub fn new(parts: &[Part]) -> Self {
        let (mut v, mut ix, mut albedo, mut normal, mut thin) = (vec![], vec![], vec![], vec![], vec![]);
        for p in parts {
            let base = v.len() as u32;
            v.extend(p.pos.iter().map(|q| PV::new(q.x, q.y, q.z)));
            for t in &p.idx {
                ix.push([base + t[0], base + t[1], base + t[2]]);
                albedo.push(p.albedo);
                thin.push(p.thin);
                let [a, b, c] = t.map(|i| p.pos[i as usize]);
                let n = (b - a).cross(c - a).normalize_or_zero();
                // A mirrored object has its triangles the other way around; its normals still point out.
                normal.push(if t.iter().map(|i| p.nor[*i as usize].dot(n)).sum::<f32>() < 0.0 { -n } else { n });
            }
        }
        Self { mesh: TriMesh::new(v, ix).ok(), albedo, normal, thin }
    }
    pub fn hit(&self, o: Vec3, d: Vec3, max: f32) -> Option<(f32, usize)> {
        let ray = Ray::new(PV::new(o.x, o.y, o.z), PV::new(d.x, d.y, d.z));
        let h = self.mesh.as_ref()?.cast_local_ray_and_get_normal(&ray, max, false)?;
        // `subshape` is the triangle. `feature` only says which side of it was hit: 0 the front, 1 the back.
        Some((h.time_of_impact, h.subshape as usize))
    }
    pub fn blocked(&self, o: Vec3, d: Vec3, max: f32) -> bool {
        let ray = Ray::new(PV::new(o.x, o.y, o.z), PV::new(d.x, d.y, d.z));
        self.mesh.as_ref().is_some_and(|m| m.intersects_local_ray(&ray, max))
    }
}

/// The finished images, for the rays of the grid: the light of a place of a triangle is the one that is seen there.
pub(crate) struct Shown<'a> { corners: Vec<(usize, [Vec2; 3])>, pages: &'a [Page], images: &'a [Vec<Option<Vec3>>] }
impl<'a> Shown<'a> {
    fn new(parts: &[Part], slots: &[Slot], pages: &'a [Page], images: &'a [Vec<Option<Vec3>>]) -> Self {
        // In the order of the triangles of `World3`.
        let mut slots: Vec<&Slot> = slots.iter().collect();
        slots.sort_by_key(|s| s.part);
        let corners = slots.into_iter().flat_map(|s| { let p = &parts[s.part]; p.idx.iter().map(move |t| (s.page, t.map(|i| s.point(p.uv[i as usize])))) }).collect();
        Self { corners, pages, images }
    }
    pub fn light(&self, w: &World3, f: usize, at: Vec3) -> Option<Vec3> {
        let (page, [a, b, c]) = self.corners.get(f)?;
        let t = w.mesh.as_ref()?.triangle(f as u32);
        let [ta, tb, tc] = [t.a, t.b, t.c].map(|v| Vec3::new(v.x, v.y, v.z));
        let (ab, ac, to) = (tb - ta, tc - ta, at - ta);
        let n = ab.cross(ac);
        let k = n.length_squared();
        if k <= 0.0 { return None; }
        let q = *a + (*b - *a) * (to.cross(ac).dot(n) / k) + (*c - *a) * (ab.cross(to).dot(n) / k);
        *self.images[*page].get((q.y.max(0.0) as u32 * self.pages[*page].w + q.x.max(0.0) as u32) as usize)?
    }
}

/// Luz direta que chega num ponto, ja dividida por pi (a mesma conta do Bevy para a parte difusa).
pub(crate) fn direct(w: &World3, lamps: &[Lamp], p: Vec3, n: Vec3) -> Vec3 {
    let o = p + n * 0.02;
    let mut sum = Vec3::ZERO;
    for l in lamps {
        let (to, dist, k) = l.reach(p);
        let c = n.dot(to);
        if c <= 0.0 || k <= 0.0 || w.blocked(o, to, dist - 0.03) { continue; }
        sum += l.color * (k * c);
    }
    sum / std::f32::consts::PI
}

/// Semente propria de cada ponto: o resultado nao depende de quem calculou nem em que ordem.
fn rng(seed: u64) -> impl FnMut() -> f32 {
    let mut s = seed.wrapping_mul(0x9E3779B97F4A7C15) | 1;
    move || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s >> 40) as f32 / (1u64 << 24) as f32 }
}

/// The two ways along a surface, around its normal.
fn sides(n: Vec3) -> (Vec3, Vec3) {
    let t = if n.x.abs() > 0.9 { Vec3::Y } else { Vec3::X }.cross(n).normalize();
    (t, n.cross(t))
}
/// A way out of a point, with more weight near the normal (cosine): the mean of what comes from these ways is already the light that
/// gets there divided by pi.
fn cosine(r: &mut impl FnMut() -> f32, n: Vec3, (t, b): (Vec3, Vec3)) -> Vec3 {
    let (u1, u2) = (r(), r());
    let (rad, phi) = (u1.sqrt(), std::f32::consts::TAU * u2);
    t * (rad * phi.cos()) + b * (rad * phi.sin()) + n * (1.0 - u1).max(0.0).sqrt()
}

/// Light of a point: the direct one (mean of 4 places inside the texel, so the edge of a shadow is not a staircase) and the indirect
/// one, with grain, that still goes through a blur: the sky seen from there and the direct light of what the rays hit. The back of
/// a surface drawn on one side sends nothing back.
fn shade(w: &World3, inp: &Input, s: &Sample, samples: u32, texel: f32) -> (Vec3, Vec3) {
    let mut r = rng(((s.page as u64) << 32) ^ s.texel as u64 ^ 0x5EED);
    let n = s.nor;
    let (t, b) = sides(n);
    let mut d = Vec3::ZERO;
    for (i, j) in [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)] { d += direct(w, &inp.lamps, s.pos + (t * i + b * j) * texel, n); }
    let d = d / 4.0;
    let o = s.pos + n * 0.02;
    let mut ind = Vec3::ZERO;
    for _ in 0..samples {
        let dir = cosine(&mut r, n, (t, b));
        match w.hit(o, dir, 1e4) {
            None => ind += inp.sky.flat + inp.sky.light.toward(dir.y),
            Some((toi, f)) => {
                let mut fnor = w.normal[f];
                if fnor.dot(dir) > 0.0 {
                    if !w.thin[f] { continue; }
                    fnor = -fnor;
                }
                ind += w.albedo[f] * direct(w, &inp.lamps, o + dir * toi, fnor);
            }
        }
    }
    (d, ind / samples.max(1) as f32)
}

/// One more bounce at a point: what the rays hit sends back the light that got there in the bounce before (`last`, read from its
/// images). Bounce `k` has its own seed.
fn bounce(w: &World3, last: &Shown, s: &Sample, rays: u32, k: u32) -> Vec3 {
    let mut r = rng((((s.page as u64) << 32) ^ s.texel as u64 ^ 0xB0B0) ^ ((k as u64) << 56));
    let n = s.nor;
    let sides = sides(n);
    let o = s.pos + n * 0.02;
    let mut sum = Vec3::ZERO;
    for _ in 0..rays {
        let dir = cosine(&mut r, n, sides);
        // The images have the light of the front of each triangle.
        if let Some((toi, f)) = w.hit(o, dir, 1e4) && w.normal[f].dot(dir) < 0.0 {
            sum += w.albedo[f] * last.light(w, f, o + dir * toi).unwrap_or_default();
        }
    }
    sum / rays.max(1) as f32
}

/// 3 x 3 blur (it takes the grain out of the sky and of the bounce), only between points that are neighbors in the scene too: next to
/// the inside of a wall, the image may have its outside. `who`: the sample of each point.
fn smooth(v: &mut [Option<Vec3>], who: &[u32], samples: &[Sample], w: u32, h: u32) {
    let prev = v.to_vec();
    for y in 0..h as i64 { for x in 0..w as i64 {
        let i = (y * w as i64 + x) as usize;
        let Some(here) = samples.get(who[i] as usize) else { continue };
        let (mut sum, mut k) = (Vec3::ZERO, 0.0);
        for dy in -1..=1 { for dx in -1..=1 {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 { continue; }
            let j = (ny * w as i64 + nx) as usize;
            let (Some(c), Some(s)) = (prev[j], samples.get(who[j] as usize)) else { continue };
            if s.nor.dot(here.nor) > 0.5 && s.pos.distance(here.pos) <= here.step * 1.1 { sum += c; k += 1.0; }
        } }
        if k > 0.0 { v[i] = Some(sum / k); }
    } }
}

/// The light of each sample in images (one for each page), smoothed `times` times. `who`: the sample of each point.
fn images(samples: &[Sample], light: impl Iterator<Item = Vec3>, pages: &[Page], who: &[Vec<u32>], times: usize) -> Vec<Vec<Option<Vec3>>> {
    let mut img: Vec<Vec<Option<Vec3>>> = pages.iter().map(|p| vec![None; (p.w * p.h) as usize]).collect();
    for (s, c) in samples.iter().zip(light) { img[s.page as usize][s.texel as usize] = Some(c); }
    for (pi, p) in pages.iter().enumerate() { for _ in 0..times { smooth(&mut img[pi], &who[pi], samples, p.w, p.h); } }
    img
}

/// Two rings of points around the ones that have light take the mean of their neighbors: the graphics card mixes each place with
/// the points around it, and a ray that hits the edge of a triangle may read one of them.
fn border(img: &mut [Option<Vec3>], w: u32, h: u32) {
    for _ in 0..2 {
        let prev = img.to_vec();
        for y in 0..h as i64 { for x in 0..w as i64 {
            let i = (y * w as i64 + x) as usize;
            if prev[i].is_some() { continue; }
            let (mut sum, mut k) = (Vec3::ZERO, 0.0);
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 { continue; }
                if let Some(c) = prev[(ny * w as i64 + nx) as usize] { sum += c; k += 1.0; }
            }
            if k > 0.0 { img[i] = Some(sum / k); }
        } }
    }
}

/// Assa e grava. `progress` vai de 0 a 1000; `cancel` para no meio sem gravar nada.
pub fn bake(mut inp: Input, root: &Path, cancel: &AtomicBool, progress: &AtomicU64) -> Result<Report, String> {
    let start = bevy::platform::time::Instant::now();
    let pool = rayon::ThreadPoolBuilder::new().num_threads(4).build().map_err(|e| e.to_string())?;
    // Densidade baixa sozinha ate caber no teto de memoria do projeto.
    let mut density = inp.settings.density.max(0.05);
    let (mut grid, no_grid) = match (inp.settings.grid > 0.0).then(|| bake_grid::plan(&inp.parts, &inp.settings)).transpose() { Ok(g) => (g, None), Err(why) => (None, Some(why)) };
    let limit = inp.settings.max_mb as u64 * 1024 * 1024 - grid.as_ref().map_or(0, |g| g.bytes());
    let (pages, slots) = loop {
        let (pages, slots) = layout(&inp.parts, density);
        let bytes: u64 = pages.iter().map(|p| p.w as u64 * p.h as u64 * 4).sum();
        if bytes <= limit || density < 0.1 { break (pages, slots); }
        density *= (limit as f32 / bytes as f32).sqrt() * 0.95;
    };
    for s in &slots { let p = &mut inp.parts[s.part]; if p.boxed { p.uv = lightmap::frames(&p.uv, Some(s.w)); } }
    let texel = 1.0 / density;
    let samples = raster(&inp.parts, &slots, &pages, texel);
    let w3 = World3::new(&inp.parts);
    let total = samples.len().max(1) as u64;
    // A point of the grid casts as many rays as a few texels, and counts as them.
    let each = bake_grid::rays(&inp.settings) as u64 / inp.settings.samples.max(1) as u64;
    // The first bounce comes with the direct light. Each other one is a pass of its own, with a quarter of the rays and no lamps:
    // the light that bounced more is soft, and the blur takes the rest of its grain.
    let bounces = inp.settings.bounces.clamp(1, 16);
    let rays = (inp.settings.samples / 4).max(8);
    let work = total * bounces as u64 + grid.as_ref().map_or(0, |g| g.points.iter().map(|n| *n as u64).product::<u64>() * each);
    let done = AtomicU64::new(0);
    let tick = |n: u64| {
        let to = done.fetch_add(n, Ordering::Relaxed) + n;
        if to / 256 != (to - n) / 256 { progress.store(to * 1000 / work, Ordering::Relaxed); }
    };
    use rayon::prelude::*;
    let lit: Vec<(Vec3, Vec3)> = pool.install(|| samples.par_iter().map(|s| {
        if cancel.load(Ordering::Relaxed) { return (Vec3::ZERO, Vec3::ZERO); }
        let c = shade(&w3, &inp, s, inp.settings.samples, texel);
        tick(1);
        c
    }).collect());
    if cancel.load(Ordering::Relaxed) { return Err("assado cancelado".into()); }
    // Images: the points that have a sample. The border of 2 around them is filled at the end (the card reads the neighbors).
    let mut who: Vec<Vec<u32>> = pages.iter().map(|p| vec![u32::MAX; (p.w * p.h) as usize]).collect();
    for (n, s) in samples.iter().enumerate() { who[s.page as usize][s.texel as usize] = n as u32; }
    let mut last = images(&samples, lit.iter().map(|(_, i)| *i), &pages, &who, 2);
    let mut img = last.clone();
    for (s, (d, _)) in samples.iter().zip(&lit) { if let Some(c) = &mut img[s.page as usize][s.texel as usize] { *c += *d; } }
    for k in 1..bounces {
        for (pi, p) in pages.iter().enumerate() { border(&mut last[pi], p.w, p.h); }
        let more: Vec<Vec3> = {
            let shown = Shown::new(&inp.parts, &slots, &pages, &last);
            pool.install(|| samples.par_iter().map(|s| {
                if cancel.load(Ordering::Relaxed) { return Vec3::ZERO; }
                let c = bounce(&w3, &shown, s, rays, k);
                tick(1);
                c
            }).collect())
        };
        if cancel.load(Ordering::Relaxed) { return Err("assado cancelado".into()); }
        // The light that bounced more changes slowly from one point to the next: twice the blur takes the grain of its few rays.
        last = images(&samples, more.into_iter(), &pages, &who, 4);
        for (all, new) in img.iter_mut().zip(&last) { for (a, n) in all.iter_mut().zip(new) { if let (Some(a), Some(n)) = (a, n) { *a += *n; } } }
    }
    drop(last);
    for (pi, p) in pages.iter().enumerate() { border(&mut img[pi], p.w, p.h); }
    let shown = Shown::new(&inp.parts, &slots, &pages, &img);
    let points = grid.as_ref().map(|g| pool.install(|| bake_grid::points(&w3, Some(&shown), &inp, g, cancel, |n| tick(n * each))));
    if cancel.load(Ordering::Relaxed) { return Err("assado cancelado".into()); }
    let dir = root.join(core::lightmap::DIR).join(&inp.scene);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    // So os arquivos do assador saem: o resto da pasta fica.
    for e in std::fs::read_dir(&dir).map_err(|e| e.to_string())?.flatten() {
        if e.path().extension().is_some_and(|x| x == core::lightmap::EXT) { let _ = std::fs::remove_file(e.path()); }
    }
    // A luz da cena com os nomes de antes (luz/<cena>/) sai: o jogo le a nova, e o pacote nao leva as duas.
    let old = root.join(core::lightmap::OLD_DIR).join(&inp.scene);
    if let Ok(rd) = std::fs::read_dir(&old) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == core::lightmap::OLD_EXT) || p.file_name().is_some_and(|n| n == core::lightmap::OLD_MAP) { let _ = std::fs::remove_file(p); }
        }
        let _ = std::fs::remove_dir(&old);
        let _ = std::fs::remove_dir(root.join(core::lightmap::OLD_DIR));
    }
    let mut names = vec![];
    let mut seen: BTreeMap<String, u32> = BTreeMap::new();
    let mut bytes = 0;
    for (pi, p) in pages.iter().enumerate() {
        let n = seen.entry(p.cell.clone()).or_default();
        let name = if *n == 0 { format!("{}.{}", p.cell, core::lightmap::EXT) } else { format!("{}_{n}.{}", p.cell, core::lightmap::EXT) };
        *n += 1;
        let texels: Vec<[f32; 3]> = img[pi].iter().map(|c| c.unwrap_or(Vec3::ZERO).to_array()).collect();
        let data = lightmap::encode(p.w, p.h, &texels);
        bytes += data.len() as u64;
        std::fs::write(dir.join(&name), &data).map_err(|e| e.to_string())?;
        names.push(name);
    }
    if let (Some(g), Some(points)) = (&mut grid, points) {
        let data = lightmap::encode_grid(g.image(), &bake_grid::image(g, &points));
        bytes += data.len() as u64;
        std::fs::write(dir.join(&g.file), &data).map_err(|e| e.to_string())?;
    }
    let mut map = core::lightmap::Map { hash: inp.hash.clone(), skipped: inp.skipped.clone(), bytes, grid: grid.clone(), ..Default::default() };
    for s in &slots {
        let p = &pages[s.page];
        let (w, h) = (p.w as f32, p.h as f32);
        map.objects.insert(inp.parts[s.part].id.clone(), core::lightmap::Entry {
            file: names[s.page].clone(), rect: [s.x as f32 / w, s.y as f32 / h, (s.x + s.w) as f32 / w, (s.y + s.h) as f32 / h], side: inp.parts[s.part].boxed.then_some(s.w),
        });
    }
    let root_map = root.join(core::lightmap::map_path(&inp.scene));
    core::ops::write(&root_map, &(serde_json::to_string_pretty(&map).unwrap() + "\n")).map_err(|e| e.to_string())?;
    progress.store(1000, Ordering::Relaxed);
    Ok(Report { objects: slots.len(), skipped: inp.skipped, files: names, bytes, density, texels: total, ms: start.elapsed().as_millis() as u64, grid, no_grid })
}

/// Assado sem janela (teste e editor por processo separado): abre a cena inteira, sem regioes, le as malhas e assa.
pub fn headless(root: &Path, scene: &str, cancel: &AtomicBool, progress: &AtomicU64) -> Result<Report, String> {
    let got: Arc<Mutex<Option<Result<Input, String>>>> = Default::default();
    let (g, r) = (got.clone(), root.to_path_buf());
    let plan: core::RunPlan = serde_json::from_value(serde_json::json!({"scene": scene, "frames": 10})).map_err(|e| e.to_string())?;
    static RUNS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let out = std::env::temp_dir().join(format!("forja-assar-{}-{}-{scene}", std::process::id(), RUNS.fetch_add(1, Ordering::SeqCst)));
    auto::run_with(root, plan, &out, move |app| {
        app.insert_resource(region::Everything);
        app.insert_resource(thrift::WholeMeshes);
        app.insert_resource(auto::Hook(Box::new(move |w| { *g.lock().unwrap() = Some(collect(w, &r)); })));
    });
    let _ = std::fs::remove_dir_all(&out);
    let inp = got.lock().unwrap().take().ok_or("the scene didn't open (see the errors with forja run)")??;
    bake(inp, root, cancel, progress)
}
