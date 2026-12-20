//! Assador da luz (peca 30, feature "bake": so o editor liga; o jogo no celular so le). Le as malhas dos objetos
//! `static` ja carregados, lanca raios contra elas na CPU (luz direta com sombra das luzes `baked`, ceu e um rebote)
//! e grava `lightmaps/<cena>/<regiao>.lightmap` (RGB9E5) e `lightmaps/<cena>/map.lightmap.json`. Um arquivo por regiao da peca 20:
//! a regiao que sai solta a luz dela. Deterministico: cada ponto tem a sua semente, a ordem das linhas nao muda nada.
//! Roda num pool proprio de 4 nucleos, com cancelamento.
use crate::*;
use parry3d::{math::Vector as PV, query::{Ray, RayCast}, shape::TriMesh};
use std::{collections::BTreeMap, path::Path, sync::{Arc, Mutex, atomic::{AtomicBool, AtomicU64, Ordering}}};

/// Malha de um objeto fixo em coordenadas do mundo, com o segundo UV.
pub struct Part { pub id: String, pub cell: Option<region::Cell>, pub pos: Vec<Vec3>, pub nor: Vec<Vec3>, pub uv: Vec<[f32; 2]>, pub idx: Vec<[u32; 3]>, pub albedo: Vec3 }
/// Luz assada: cor ja multiplicada pela forca (lux no sol; candela nas lampadas).
#[derive(Clone)]
pub struct Lamp { pub kind: core::LightKind, pub color: Vec3, pub pos: Vec3, pub dir: Vec3, pub range: f32, pub cos_out: f32, pub cos_in: f32 }
/// Tudo o que o assado precisa, tirado do mundo; o calculo roda fora dele.
pub struct Input { pub scene: String, pub hash: String, pub settings: core::lightmap::Settings, pub parts: Vec<Part>, pub lamps: Vec<Lamp>, pub sky: Dome, pub skipped: BTreeMap<String, String> }
/// Sky for the rays that hit nothing: the ambient light, equal in every direction, plus the sky's light (`sky_light`).
pub struct Dome { pub flat: Vec3, pub light: crate::envmap::SkyLight }

/// Resultado do assado, para o editor e o relatorio.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Report { pub objects: usize, pub skipped: BTreeMap<String, String>, pub files: Vec<String>, pub bytes: u64, pub density: f32, pub texels: u64, pub ms: u64 }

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
    let albedo = |e: Entity| world.get::<MeshMaterial3d<StandardMaterial>>(e).and_then(|m| mats.get(&m.0)).map_or(Vec3::splat(0.8), |m| lin(m.base_color));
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
        let mut part = Part { id: o.id.clone(), cell, pos: vec![], nor: vec![], uv: vec![], idx: vec![], albedo: albedo(e) };
        if let Some(def) = &o.components.mesh {
            if let Some(why) = lightmap::shape_skip(def.shape) { skipped.insert(o.id, why.into()); continue; }
            let Some(mesh) = world.get::<Mesh3d>(e).and_then(|m| meshes.get(&m.0)) else { skipped.insert(o.id, "mesh didn't load".into()); continue };
            let Some(uv) = lightmap::uv1(def.shape, mesh) else { skipped.insert(o.id, "mesh has no UV".into()); continue };
            add(&mut part, e, mesh, uv);
        } else if o.components.model.is_some() {
            for &k in kids.get(&e).into_iter().flatten() {
                let Some(mesh) = world.get::<Mesh3d>(k).and_then(|m| meshes.get(&m.0)) else { continue };
                let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) = mesh.attribute(bevy::prelude::Mesh::ATTRIBUTE_UV_1) else { continue };
                if part.idx.is_empty() { part.albedo = albedo(k); }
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
struct Page { cell: String, w: u32, h: u32 }
const PAD: u32 = 2;
const MAX_SIDE: u32 = 2048;

fn area(p: &Part) -> f32 { p.idx.iter().map(|t| (p.pos[t[1] as usize] - p.pos[t[0] as usize]).cross(p.pos[t[2] as usize] - p.pos[t[0] as usize]).length() * 0.5).sum() }

/// Lado de cada objeto pela area dele, e prateleiras num arquivo por regiao (ate 2048 de lado; passou, outro arquivo).
fn layout(parts: &[Part], density: f32) -> (Vec<Page>, Vec<Slot>) {
    let mut by_cell: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, p) in parts.iter().enumerate() { by_cell.entry(p.cell.map_or("all".into(), |(x, z)| format!("r{x}_{z}"))).or_default().push(i); }
    let (mut pages, mut slots) = (vec![], vec![]);
    for (cell, mut ids) in by_cell {
        let side = |i: usize| ((area(&parts[i]).sqrt() * density).ceil() as u32).clamp(8, 1024);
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

/// Ponto da superficie que cai num texel.
#[derive(Clone, Copy)]
struct Sample { page: u32, texel: u32, pos: Vec3, nor: Vec3 }

fn raster(parts: &[Part], slots: &[Slot], pages: &[Page]) -> Vec<Sample> {
    let mut out: BTreeMap<(u32, u32), Sample> = BTreeMap::new();
    for s in slots {
        let p = &parts[s.part];
        let w = pages[s.page].w;
        for t in &p.idx {
            let [a, b, c] = t.map(|i| Vec2::new(s.x as f32 + p.uv[i as usize][0] * s.w as f32, s.y as f32 + p.uv[i as usize][1] * s.h as f32));
            let d = (b - a).perp_dot(c - a);
            if d.abs() < 1e-9 { continue; }
            let (lo, hi) = (a.min(b).min(c), a.max(b).max(c));
            for ty in (lo.y.floor() as i64).max(s.y as i64)..=(hi.y.ceil() as i64).min((s.y + s.h) as i64 - 1) {
                for tx in (lo.x.floor() as i64).max(s.x as i64)..=(hi.x.ceil() as i64).min((s.x + s.w) as i64 - 1) {
                    let q = Vec2::new(tx as f32 + 0.5, ty as f32 + 0.5);
                    let (w1, w2) = ((q - a).perp_dot(c - a) / d, (b - a).perp_dot(q - a) / d);
                    let w0 = 1.0 - w1 - w2;
                    const E: f32 = -0.02;
                    if w0 < E || w1 < E || w2 < E { continue; }
                    let [i0, i1, i2] = t.map(|i| i as usize);
                    let pos = p.pos[i0] * w0 + p.pos[i1] * w1 + p.pos[i2] * w2;
                    let nor = (p.nor[i0] * w0 + p.nor[i1] * w1 + p.nor[i2] * w2).normalize_or_zero();
                    let texel = ty as u32 * w + tx as u32;
                    out.insert((s.page as u32, texel), Sample { page: s.page as u32, texel, pos, nor });
                }
            }
        }
    }
    out.into_values().collect()
}

/// Cena para os raios: todas as malhas fixas juntas, com a cor de cada triangulo.
struct World3 { mesh: Option<TriMesh>, albedo: Vec<Vec3>, normal: Vec<Vec3> }
impl World3 {
    fn new(parts: &[Part]) -> Self {
        let (mut v, mut ix, mut albedo, mut normal) = (vec![], vec![], vec![], vec![]);
        for p in parts {
            let base = v.len() as u32;
            v.extend(p.pos.iter().map(|q| PV::new(q.x, q.y, q.z)));
            for t in &p.idx {
                ix.push([base + t[0], base + t[1], base + t[2]]);
                albedo.push(p.albedo);
                let [a, b, c] = t.map(|i| p.pos[i as usize]);
                normal.push((b - a).cross(c - a).normalize_or_zero());
            }
        }
        Self { mesh: TriMesh::new(v, ix).ok(), albedo, normal }
    }
    fn hit(&self, o: Vec3, d: Vec3, max: f32) -> Option<(f32, usize)> {
        let ray = Ray::new(PV::new(o.x, o.y, o.z), PV::new(d.x, d.y, d.z));
        let h = self.mesh.as_ref()?.cast_local_ray_and_get_normal(&ray, max, false)?;
        // `subshape` is the triangle. `feature` only says which side of it was hit: 0 the front, 1 the back.
        Some((h.time_of_impact, h.subshape as usize))
    }
    fn blocked(&self, o: Vec3, d: Vec3, max: f32) -> bool {
        let ray = Ray::new(PV::new(o.x, o.y, o.z), PV::new(d.x, d.y, d.z));
        self.mesh.as_ref().is_some_and(|m| m.intersects_local_ray(&ray, max))
    }
}

/// Luz direta que chega num ponto, ja dividida por pi (a mesma conta do Bevy para a parte difusa).
fn direct(w: &World3, lamps: &[Lamp], p: Vec3, n: Vec3) -> Vec3 {
    let o = p + n * 0.02;
    let mut sum = Vec3::ZERO;
    for l in lamps {
        let (to, dist, k) = match l.kind {
            core::LightKind::Directional => (-l.dir, 1e5, 1.0),
            _ => {
                let d = l.pos - p;
                let dist = d.length().max(1e-3);
                let to = d / dist;
                let win = (1.0 - (dist / l.range.max(1e-3)).powi(4)).clamp(0.0, 1.0).powi(2);
                let cone = if l.kind == core::LightKind::Spot { ((-to).dot(l.dir) - l.cos_out) / (l.cos_in - l.cos_out).max(1e-4) } else { 1.0 };
                (to, dist, win * cone.clamp(0.0, 1.0) / (dist * dist))
            }
        };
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

/// Luz de um ponto: direta (media de 4 pontos dentro do texel, para a borda da sombra nao virar escada) e o
/// indireto (ceu e rebote, com ruido) separados: o indireto ainda passa por um borrao.
fn shade(w: &World3, inp: &Input, s: &Sample, samples: u32, texel: f32) -> (Vec3, Vec3) {
    let mut r = rng(((s.page as u64) << 32) ^ s.texel as u64 ^ 0x5EED);
    let n = s.nor;
    let t = if n.x.abs() > 0.9 { Vec3::Y } else { Vec3::X }.cross(n).normalize();
    let b = n.cross(t);
    let mut d = Vec3::ZERO;
    for (i, j) in [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)] { d += direct(w, &inp.lamps, s.pos + (t * i + b * j) * texel, n); }
    let d = d / 4.0;
    let o = s.pos + n * 0.02;
    let mut ind = Vec3::ZERO;
    for _ in 0..samples {
        // Direcao com mais peso perto da normal (cosseno): a media ja e a luz que chega dividida por pi.
        let (u1, u2) = (r(), r());
        let (rad, phi) = (u1.sqrt(), std::f32::consts::TAU * u2);
        let dir = t * (rad * phi.cos()) + b * (rad * phi.sin()) + n * (1.0 - u1).max(0.0).sqrt();
        match w.hit(o, dir, 1e4) {
            None => ind += inp.sky.flat + inp.sky.light.toward(dir.y),
            Some((toi, f)) => {
                let mut fnor = w.normal[f];
                if fnor.dot(dir) > 0.0 { fnor = -fnor; }
                let q = o + dir * toi;
                ind += w.albedo[f] * (direct(w, &inp.lamps, q, fnor) + (inp.sky.flat + inp.sky.light.at(fnor.y)) * 0.5);
            }
        }
    }
    (d, ind / samples.max(1) as f32)
}

/// Borrao 3 x 3 so entre texels cobertos do mesmo arquivo (tira o granulado do ceu e do rebote).
fn smooth(v: &mut [Option<Vec3>], w: u32, h: u32) {
    let prev = v.to_vec();
    for y in 0..h as i64 { for x in 0..w as i64 {
        let i = (y * w as i64 + x) as usize;
        if prev[i].is_none() { continue; }
        let (mut sum, mut k) = (Vec3::ZERO, 0.0);
        for dy in -1..=1 { for dx in -1..=1 {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 { continue; }
            if let Some(c) = prev[(ny * w as i64 + nx) as usize] { sum += c; k += 1.0; }
        } }
        v[i] = Some(sum / k);
    } }
}

/// Assa e grava. `progress` vai de 0 a 1000; `cancel` para no meio sem gravar nada.
pub fn bake(inp: Input, root: &Path, cancel: &AtomicBool, progress: &AtomicU64) -> Result<Report, String> {
    let start = bevy::platform::time::Instant::now();
    let pool = rayon::ThreadPoolBuilder::new().num_threads(4).build().map_err(|e| e.to_string())?;
    // Densidade baixa sozinha ate caber no teto de memoria do projeto.
    let mut density = inp.settings.density.max(0.05);
    let limit = inp.settings.max_mb as u64 * 1024 * 1024;
    let (pages, slots) = loop {
        let (pages, slots) = layout(&inp.parts, density);
        let bytes: u64 = pages.iter().map(|p| p.w as u64 * p.h as u64 * 4).sum();
        if bytes <= limit || density < 0.1 { break (pages, slots); }
        density *= (limit as f32 / bytes as f32).sqrt() * 0.95;
    };
    let samples = raster(&inp.parts, &slots, &pages);
    let w3 = World3::new(&inp.parts);
    let done = AtomicU64::new(0);
    let total = samples.len().max(1) as u64;
    use rayon::prelude::*;
    let texel = 1.0 / density;
    let lit: Vec<(Vec3, Vec3)> = pool.install(|| samples.par_iter().map(|s| {
        if cancel.load(Ordering::Relaxed) { return (Vec3::ZERO, Vec3::ZERO); }
        let c = shade(&w3, &inp, s, inp.settings.samples, texel);
        let n = done.fetch_add(1, Ordering::Relaxed) + 1;
        if n.is_multiple_of(256) { progress.store(n * 1000 / total, Ordering::Relaxed); }
        c
    }).collect());
    if cancel.load(Ordering::Relaxed) { return Err("assado cancelado".into()); }
    // Imagens: texels cobertos e uma borda de 2 em volta (o filtro da placa le os vizinhos).
    let mut img: Vec<Vec<Option<Vec3>>> = pages.iter().map(|p| vec![None; (p.w * p.h) as usize]).collect();
    let mut ind = img.clone();
    for (s, (_, i)) in samples.iter().zip(&lit) { ind[s.page as usize][s.texel as usize] = Some(*i); }
    for (pi, p) in pages.iter().enumerate() { for _ in 0..2 { smooth(&mut ind[pi], p.w, p.h); } }
    for (s, (d, _)) in samples.iter().zip(&lit) { img[s.page as usize][s.texel as usize] = Some(*d + ind[s.page as usize][s.texel as usize].unwrap_or_default()); }
    for (pi, p) in pages.iter().enumerate() {
        for _ in 0..2 {
            let prev = img[pi].clone();
            for y in 0..p.h as i64 { for x in 0..p.w as i64 {
                let i = (y * p.w as i64 + x) as usize;
                if prev[i].is_some() { continue; }
                let (mut sum, mut k) = (Vec3::ZERO, 0.0);
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= p.w as i64 || ny >= p.h as i64 { continue; }
                    if let Some(c) = prev[(ny * p.w as i64 + nx) as usize] { sum += c; k += 1.0; }
                }
                if k > 0.0 { img[pi][i] = Some(sum / k); }
            } }
        }
    }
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
    let mut map = core::lightmap::Map { hash: inp.hash.clone(), skipped: inp.skipped.clone(), bytes, ..Default::default() };
    for s in &slots {
        let p = &pages[s.page];
        let (w, h) = (p.w as f32, p.h as f32);
        map.objects.insert(inp.parts[s.part].id.clone(), core::lightmap::Entry { file: names[s.page].clone(), rect: [s.x as f32 / w, s.y as f32 / h, (s.x + s.w) as f32 / w, (s.y + s.h) as f32 / h] });
    }
    let root_map = root.join(core::lightmap::map_path(&inp.scene));
    core::ops::write(&root_map, &(serde_json::to_string_pretty(&map).unwrap() + "\n")).map_err(|e| e.to_string())?;
    progress.store(1000, Ordering::Relaxed);
    Ok(Report { objects: slots.len(), skipped: inp.skipped, files: names, bytes, density, texels: total, ms: start.elapsed().as_millis() as u64 })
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
