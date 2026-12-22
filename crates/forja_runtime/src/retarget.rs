//! Animacao de um modelo usada em outro (retarget): os clipes de um .glb so com animacoes (Mixamo "Without Skin")
//! tocam no esqueleto de outro modelo, casando os ossos pelo nome. Cada par (modelo, arquivo de animacoes) e
//! adaptado uma vez, numa tarefa em segundo plano, e dividido por todos os objetos: 40 pedestres com o mesmo
//! arquivo custam o mesmo que um.
//!
//! O que muda de um esqueleto para o outro:
//! - giro: cada osso gira no mundo, a partir da pose de descanso dele, o mesmo que o par gira no arquivo (vale
//!   com eixos de osso montados de outro jeito e com outra pose inicial);
//! - quadril: o deslocamento e multiplicado pela razao entre as alturas do quadril (gente baixa da passos curtos
//!   e nao flutua);
//! - deslocamento dos outros ossos e escala ficam os do modelo: corpo com outra proporcao nao deforma. Except in
//!   animations written by Forja's `animation` tool (extras `forja_animation`): there a piece only moves or grows when
//!   someone asked (a drawer, a lid), so the change from the rest pose goes along.
//!
//! Memory: the bones of a clip share one list of times, a turn takes 6 bytes instead of 16 and equal lists are kept once
//! (`Once`). 32 people with the same skeleton and the same file of 26 clips took 100 MB; see docs/LIGHTWEIGHT.md.
use crate::*;
use bevy::{
    animation::{animated_field, animation_curves::AnimatableCurve, AnimatedBy, AnimationTargetId, VariableCurve},
    asset::io::AssetSourceId,
    curve::{ConstantCurve, Interval},
    tasks::{futures_lite::future, IoTaskPool, Task},
};
use serde_json::Value;
use std::{convert::identity, hash::{DefaultHasher, Hash, Hasher}, sync::{Arc, Mutex}};

pub use crate::core::glb::bone_key;

/// Indice (JSON) e dados (BIN) de um .glb. `.gltf` com o .bin ao lado nao e lido aqui.
pub struct Glb { pub json: Value, pub bin: Vec<u8> }
pub fn parse(b: &[u8]) -> Result<Glb, String> { split(b).map(|(json, bin)| Glb { json, bin: bin.to_vec() }) }
/// The index and the data, without copying the data: a skeleton only needs the index.
fn split(b: &[u8]) -> Result<(Value, &[u8]), String> {
    if b.first() == Some(&b'{') { return serde_json::from_slice(b).map(|json| (json, &b[..0])).map_err(|e| e.to_string()); }
    if b.len() < 20 || &b[..4] != b"glTF" { return Err("not a .glb file".into()); }
    let u = |i: usize| b.get(i..i + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()) as usize);
    let (mut at, mut json, mut bin) = (12, None, &b[..0]);
    while let (Some(len), Some(kind)) = (u(at), u(at + 4)) {
        let Some(data) = b.get(at + 8..at + 8 + len) else { return Err(".glb file is cut short".into()) };
        match kind {
            0x4E4F_534A => json = Some(serde_json::from_slice(data).map_err(|e| e.to_string())?),
            0x004E_4942 => bin = data,
            _ => {}
        }
        at += 8 + len;
    }
    Ok((json.ok_or("the .glb has no index")?, bin))
}

/// Esqueleto lido do indice: nome, pai, pose de descanso e o caminho de nomes que o Bevy usa como alvo.
pub struct Skel { pub nodes: Vec<Bone>, keys: HashMap<String, usize>, hips: Option<usize> }
pub struct Bone { pub name: String, pub parent: Option<usize>, pub rest: Transform, pub path: Vec<Name> }
impl Skel {
    pub fn new(j: &Value) -> Self {
        let raw = j["nodes"].as_array().cloned().unwrap_or_default();
        let f = |v: &Value, d: &[f32]| -> Vec<f32> { v.as_array().map_or_else(|| d.to_vec(), |a| a.iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect()) };
        let mut nodes: Vec<Bone> = raw.iter().enumerate().map(|(i, n)| {
            let t = f(&n["translation"], &[0.0; 3]);
            let r = f(&n["rotation"], &[0.0, 0.0, 0.0, 1.0]);
            let s = f(&n["scale"], &[1.0; 3]);
            let rest = match n["matrix"].as_array() {
                Some(_) => Transform::from_matrix(Mat4::from_cols_slice(&f(&n["matrix"], &[0.0; 16]))),
                None => Transform { translation: Vec3::from_slice(&t), rotation: Quat::from_slice(&r).normalize(), scale: Vec3::from_slice(&s) },
            };
            Bone { name: n["name"].as_str().map_or_else(|| format!("GltfNode{i}"), Into::into), parent: None, rest, path: vec![] }
        }).collect();
        for (i, n) in raw.iter().enumerate() {
            for k in n["children"].as_array().into_iter().flatten().filter_map(|k| k.as_u64()) { if let Some(c) = nodes.get_mut(k as usize) { c.parent = Some(i); } }
        }
        // Caminho a partir das raizes de cada cena, igual ao carregador do Bevy.
        let mut roots: Vec<usize> = j["scenes"].as_array().into_iter().flatten().flat_map(|s| s["nodes"].as_array().cloned().unwrap_or_default()).filter_map(|x| x.as_u64().map(|x| x as usize)).collect();
        if roots.is_empty() { roots = (0..nodes.len()).filter(|i| nodes[*i].parent.is_none()).collect(); }
        let mut todo: Vec<(usize, Vec<Name>)> = roots.into_iter().map(|r| (r, vec![])).collect();
        let mut seen = vec![false; nodes.len()];
        while let Some((i, mut path)) = todo.pop() {
            if i >= nodes.len() || std::mem::replace(&mut seen[i], true) { continue; }
            path.push(Name::new(nodes[i].name.clone()));
            for k in raw[i]["children"].as_array().into_iter().flatten().filter_map(|k| k.as_u64()) { todo.push((k as usize, path.clone())); }
            nodes[i].path = path;
        }
        // Com esqueleto (skin), so os ossos contam: uma malha chamada "Hips" nao pode roubar o nome.
        let joints: Vec<usize> = j["skins"].as_array().into_iter().flatten().flat_map(|s| s["joints"].as_array().cloned().unwrap_or_default()).filter_map(|x| x.as_u64().map(|x| x as usize)).collect();
        let mut keys = HashMap::default();
        let pick: Vec<usize> = if joints.is_empty() { (0..nodes.len()).collect() } else { joints };
        for i in pick { if i < nodes.len() { keys.entry(bone_key(&nodes[i].name)).or_insert(i); } }
        let hips = keys.get("hips").copied();
        Skel { nodes, keys, hips }
    }
    pub fn global(&self, mut i: usize) -> Transform {
        let mut t = self.nodes[i].rest;
        while let Some(p) = self.nodes[i].parent { t = self.nodes[p].rest.mul_transform(t); i = p; }
        t
    }
    pub fn id(&self, i: usize) -> AnimationTargetId { AnimationTargetId::from_names(self.nodes[i].path.iter()) }
}

/// Numeros de um accessor, ja como f32 (aceita inteiros normalizados, que o glTF permite no giro).
fn floats(g: &Glb, a: usize) -> Result<(Vec<f32>, usize), String> {
    let acc = &g.json["accessors"][a];
    let n = acc["count"].as_u64().ok_or("accessor without count")? as usize;
    let comps = match acc["type"].as_str() { Some("SCALAR") => 1, Some("VEC2") => 2, Some("VEC3") => 3, Some("VEC4") => 4, t => return Err(format!("accessor {t:?} not supported")) };
    let ct = acc["componentType"].as_u64().unwrap_or(5126);
    let size = match ct { 5120 | 5121 => 1, 5122 | 5123 => 2, 5126 => 4, _ => return Err(format!("type {ct} not supported")) };
    let view = &g.json["bufferViews"][acc["bufferView"].as_u64().ok_or("accessor without data (sparse is not supported)")? as usize];
    if view["buffer"].as_u64().unwrap_or(0) != 0 { return Err("only the first buffer of the .glb is read".into()); }
    let start = view["byteOffset"].as_u64().unwrap_or(0) as usize + acc["byteOffset"].as_u64().unwrap_or(0) as usize;
    let stride = view["byteStride"].as_u64().map_or(comps * size, |s| s as usize);
    let mut out = Vec::with_capacity(n * comps);
    for e in 0..n {
        for c in 0..comps {
            let at = start + e * stride + c * size;
            let b = g.bin.get(at..at + size).ok_or("animation data outside the file")?;
            out.push(match ct {
                5126 => f32::from_le_bytes(b.try_into().unwrap()),
                5120 => (b[0] as i8 as f32 / 127.0).max(-1.0),
                5121 => b[0] as f32 / 255.0,
                5122 => (i16::from_le_bytes(b.try_into().unwrap()) as f32 / 32767.0).max(-1.0),
                _ => u16::from_le_bytes(b.try_into().unwrap()) as f32 / 65535.0,
            });
        }
    }
    Ok((out, comps))
}

/// Equal lists of keys are kept once, whatever the model: adapted to the same skeleton, the same file gives the same
/// turns. Several pairs are adapted at the same time, in the background.
#[derive(Default)]
pub struct Once { times: Pool<f32>, turns: Pool<[u16; 3]>, moves: Pool<Vec3> }
struct Pool<T>(Mutex<HashMap<u64, Vec<Arc<[T]>>>>);
impl<T> Default for Pool<T> { fn default() -> Self { Self(Mutex::default()) } }
impl<T: Bits> Pool<T> {
    fn one(&self, v: Vec<T>) -> Arc<[T]> {
        let mut h = DefaultHasher::new();
        for x in &v { x.bits().hash(&mut h); }
        let mut all = self.0.lock().unwrap();
        let same = all.entry(h.finish()).or_default();
        if let Some(a) = same.iter().find(|a| a.len() == v.len() && a.iter().zip(&v).all(|(a, b)| a.bits() == b.bits())) { return a.clone(); }
        let a: Arc<[T]> = v.into();
        same.push(a.clone());
        a
    }
    /// Lets go of what no clip uses anymore.
    fn sweep(&self) { self.0.lock().unwrap().retain(|_, l| { l.retain(|a| Arc::strong_count(a) > 1); !l.is_empty() }); }
}
impl Once { fn sweep(&self) { self.times.sweep(); self.turns.sweep(); self.moves.sweep(); } }
/// What tells two keys apart.
trait Bits: Copy { fn bits(&self) -> [u32; 3]; }
impl Bits for f32 { fn bits(&self) -> [u32; 3] { [self.to_bits(), 0, 0] } }
impl Bits for [u16; 3] { fn bits(&self) -> [u32; 3] { self.map(u32::from) } }
impl Bits for Vec3 { fn bits(&self) -> [u32; 3] { self.to_array().map(f32::to_bits) } }

/// A turn in 6 bytes: the biggest of its 4 numbers stays out (the other 3 give it back) and each of the others takes 15
/// bits. The error is below 0.01 degree.
const STEPS: f32 = 16383.0;
fn pack(q: Quat) -> [u16; 3] {
    let q = q.to_array();
    let big = (0..4).max_by(|a, b| q[*a].abs().total_cmp(&q[*b].abs())).unwrap_or(3);
    let side = if q[big] < 0.0 { -std::f32::consts::SQRT_2 } else { std::f32::consts::SQRT_2 };
    let mut rest = (0..4).filter(|i| *i != big).map(|i| ((q[i] * side * STEPS).round() + STEPS).clamp(0.0, 2.0 * STEPS) as u16);
    let mut k = [0; 3].map(|_: u16| rest.next().unwrap_or(0));
    k[0] |= ((big as u16) & 1) << 15;
    k[1] |= ((big as u16) >> 1) << 15;
    k
}
fn open(k: [u16; 3]) -> Quat {
    let big = ((k[0] >> 15) | ((k[1] >> 15) << 1)) as usize;
    let v = k.map(|x| ((x & 0x7FFF) as f32 - STEPS) / (STEPS * std::f32::consts::SQRT_2));
    let mut q = [(1.0 - v.iter().map(|x| x * x).sum::<f32>()).max(0.0).sqrt(); 4];
    for (n, i) in (0..4).filter(|i| *i != big).enumerate() { q[i] = v[n]; }
    Quat::from_array(q)
}

/// Keys of one bone: the turns, and the places (or sizes) of the few bones that also move.
#[derive(Clone, Debug, Reflect)]
#[reflect(opaque)]
struct Turns { times: Arc<[f32]>, keys: Arc<[[u16; 3]]>, step: bool }
#[derive(Clone, Debug, Reflect)]
#[reflect(opaque)]
struct Moves { times: Arc<[f32]>, keys: Arc<[Vec3]>, step: bool }
impl Curve<Quat> for Turns {
    fn domain(&self) -> Interval { span(&self.times) }
    fn sample_unchecked(&self, t: f32) -> Quat {
        let (a, b, k) = between(&self.times, self.step, t);
        if a == b { open(self.keys[a]) } else { open(self.keys[a]).slerp(open(self.keys[b]), k) }
    }
}
impl Curve<Vec3> for Moves {
    fn domain(&self) -> Interval { span(&self.times) }
    fn sample_unchecked(&self, t: f32) -> Vec3 {
        let (a, b, k) = between(&self.times, self.step, t);
        if a == b { self.keys[a] } else { self.keys[a].lerp(self.keys[b], k) }
    }
}
fn span(times: &[f32]) -> Interval { Interval::new(times[0], times[times.len() - 1]).unwrap_or(Interval::EVERYWHERE) }
/// The keys around the time `t` and how far it is from the first to the second.
fn between(times: &[f32], step: bool, t: f32) -> (usize, usize, f32) {
    let i = times.partition_point(|x| *x <= t);
    if i == 0 { return (0, 0, 0.0); }
    if step || i == times.len() { return (i - 1, i - 1, 0.0); }
    (i - 1, i, (t - times[i - 1]) / (times[i] - times[i - 1]))
}
/// Times in order, without repeats or broken numbers.
fn tidy<T>(times: Vec<f32>, vals: Vec<T>) -> (Vec<f32>, Vec<T>) {
    if times.iter().all(|t| t.is_finite()) && times.windows(2).all(|w| w[0] < w[1]) { return (times, vals); }
    let mut all: Vec<(f32, T)> = times.into_iter().zip(vals).filter(|(t, _)| t.is_finite()).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all.dedup_by(|a, b| a.0 == b.0);
    all.into_iter().unzip()
}
/// Bevy's curve of one bone. A single key is the same value forever; a bone that stays still keeps 2 keys.
macro_rules! curve {
    ($prop:expr, $kind:ident, $pool:ident, $once:expr, $times:expr, $keys:expr, $step:expr, $value:expr) => {{
        let (prop, once, times, keys): (_, &Once, &Arc<[f32]>, Vec<_>) = ($prop, $once, $times, $keys);
        match keys.len() {
            0 => None,
            1 => Some(VariableCurve::new(AnimatableCurve::new(prop, ConstantCurve::new(Interval::EVERYWHERE, $value(keys[0]))))),
            n => {
                let still = keys.iter().all(|k| *k == keys[0]);
                let (times, keys) = if still { (once.times.one(vec![times[0], times[n - 1]]), vec![keys[0]; 2]) } else { (times.clone(), keys) };
                Some(VariableCurve::new(AnimatableCurve::new(prop, $kind { times, keys: once.$pool.one(keys), step: $step })))
            }
        }
    }};
}

/// Chaves de um canal de giro do arquivo.
struct Keys<T> { times: Vec<f32>, vals: Vec<T>, step: bool }
impl Keys<Quat> {
    fn at(&self, t: f32) -> Quat {
        let i = self.times.partition_point(|x| *x <= t);
        if i == 0 { return self.vals[0]; }
        if i >= self.times.len() || self.step { return self.vals[i - 1]; }
        let (a, b) = (self.times[i - 1], self.times[i]);
        self.vals[i - 1].slerp(self.vals[i], if b > a { (t - a) / (b - a) } else { 0.0 })
    }
}

/// Resultado da adaptacao: clipes pelo nome e quantos ossos do arquivo acharam par no modelo.
pub struct Adapted { pub clips: Vec<(String, AnimationClip)>, pub matched: usize, pub bones: usize }

/// Adapta todas as animacoes de `src` ao esqueleto `dst`.
pub fn adapt(src: &Glb, dst: &Skel) -> Result<Adapted, String> { adapt_once(src, dst, &Once::default()) }
/// The same, sharing with the other pairs the lists of keys that are equal.
pub fn adapt_once(src: &Glb, dst: &Skel, once: &Once) -> Result<Adapted, String> {
    let s = Skel::new(&src.json);
    let anims = src.json["animations"].as_array().cloned().unwrap_or_default();
    if anims.is_empty() { return Err("the file has no animations".into()); }
    // Par de cada osso do arquivo no modelo.
    let pair: Vec<Option<usize>> = s.nodes.iter().map(|n| dst.keys.get(&bone_key(&n.name)).copied()).collect();
    let animated: std::collections::BTreeSet<usize> = anims.iter().flat_map(|a| a["channels"].as_array().cloned().unwrap_or_default()).filter_map(|c| c["target"]["node"].as_u64().map(|n| n as usize)).collect();
    let bones = animated.len();
    let matched = animated.iter().filter(|n| pair.get(**n).copied().flatten().is_some()).count();
    if matched == 0 { return Err("no bone of the file exists in the model (different skeletons)".into()); }
    // Altura do quadril: o deslocamento dele cresce ou encolhe com o corpo.
    let k = match (s.hips, dst.hips) {
        (Some(a), Some(b)) => {
            let (ha, hb) = (s.global(a).translation.y, dst.global(b).translation.y);
            // Se os pais tem escalas diferentes (arquivo em cm sob um no com 0,01), compensa.
            let pa = s.nodes[a].parent.map_or(1.0, |p| s.global(p).scale.y);
            let pb = dst.nodes[b].parent.map_or(1.0, |p| dst.global(p).scale.y);
            if ha.abs() > 1e-4 && hb.abs() > 1e-4 && pb.abs() > 1e-6 { (hb / ha) * (pa / pb) } else { 1.0 }
        }
        _ => 1.0,
    };
    // Giro de descanso no mundo de cada no, e a ordem de pais antes dos filhos.
    let rest_world = |k: &Skel| -> Vec<Quat> { (0..k.nodes.len()).map(|i| k.global(i).rotation.normalize()).collect() };
    let (rs, rd) = (rest_world(&s), rest_world(dst));
    let order = |k: &Skel| -> Vec<usize> {
        let depth = |mut i: usize| { let mut d = 0; while let Some(p) = k.nodes[i].parent { i = p; d += 1; if d > k.nodes.len() { break; } } d };
        let mut o: Vec<usize> = (0..k.nodes.len()).collect();
        o.sort_by_key(|i| depth(*i));
        o
    };
    let (os, od) = (order(&s), order(dst));
    // Osso do modelo -> osso do arquivo.
    let mut back: Vec<Option<usize>> = vec![None; dst.nodes.len()];
    for (n, d) in pair.iter().enumerate() { if let Some(d) = d && back[*d].is_none() { back[*d] = Some(n); } }
    let mut clips = vec![];
    for (ai, a) in anims.iter().enumerate() {
        let mut clip = AnimationClip::default();
        let samplers = a["samplers"].as_array().cloned().unwrap_or_default();
        let mut rot: HashMap<usize, Keys<Quat>> = HashMap::default();
        for ch in a["channels"].as_array().into_iter().flatten() {
            let Some(n) = ch["target"]["node"].as_u64().map(|n| n as usize) else { continue };
            let path = ch["target"]["path"].as_str().unwrap_or("");
            let hips = s.hips == Some(n);
            let written = a["extras"]["forja_animation"].is_object() && !hips && matches!(path, "translation" | "scale");
            if path != "rotation" && !(path == "translation" && hips) && !written { continue; }
            let sm = &samplers[ch["sampler"].as_u64().unwrap_or(0) as usize];
            let (times, _) = floats(src, sm["input"].as_u64().ok_or("sampler without times")? as usize)?;
            let (vals, comps) = floats(src, sm["output"].as_u64().ok_or("sampler without values")? as usize)?;
            if times.is_empty() { continue; }
            let interp = sm["interpolation"].as_str().unwrap_or("LINEAR");
            // Cubica: guarda so o valor do meio de cada trio (tangentes fora) e segue como linear.
            let vals: Vec<f32> = if interp == "CUBICSPLINE" { vals.chunks(comps * 3).flat_map(|c| c[comps..comps * 2].to_vec()).collect() } else { vals };
            let step = interp == "STEP";
            if path == "rotation" {
                let q: Vec<Quat> = vals.as_chunks::<4>().0.iter().map(|q| Quat::from_slice(q).normalize()).collect();
                if q.len() == times.len() { rot.insert(n, Keys { times, vals: q, step }); }
            } else if written {
                let Some(d) = pair.get(n).copied().flatten() else { continue };
                let (from, to) = (s.nodes[n].rest, dst.nodes[d].rest);
                let list = vals.as_chunks::<3>().0.iter().map(|v| Vec3::from_slice(v));
                let grow = path == "scale";
                let v: Vec<Vec3> = if grow { list.map(|v| to.scale * v / from.scale).collect() } else {
                    let turn = dst.nodes[d].parent.map_or(Quat::IDENTITY, |p| rd[p]).inverse() * s.nodes[n].parent.map_or(Quat::IDENTITY, |p| rs[p]);
                    list.map(|v| to.translation + turn * (v - from.translation)).collect()
                };
                if v.len() != times.len() { continue; }
                let (times, v) = tidy(times, v);
                let times = once.times.one(times);
                let c = if grow { curve!(animated_field!(Transform::scale), Moves, moves, once, &times, v, step, identity) }
                    else { curve!(animated_field!(Transform::translation), Moves, moves, once, &times, v, step, identity) };
                if let Some(c) = c { clip.add_variable_curve_to_target(dst.id(d), c); }
            } else if let Some(d) = pair.get(n).copied().flatten() {
                // Quadril: a posicao no mundo do arquivo, na escala do corpo, levada para o pai do modelo.
                let ps = s.nodes[n].parent.map_or(Quat::IDENTITY, |p| rs[p]);
                let pd = dst.nodes[d].parent.map_or(Quat::IDENTITY, |p| rd[p]);
                let v: Vec<Vec3> = vals.as_chunks::<3>().0.iter().map(|v| pd.inverse() * (ps * Vec3::from_slice(v)) * k).collect();
                if v.len() != times.len() { continue; }
                let (times, v) = tidy(times, v);
                let times = once.times.one(times);
                if let Some(c) = curve!(animated_field!(Transform::translation), Moves, moves, once, &times, v, step, identity) { clip.add_variable_curve_to_target(dst.id(d), c); }
            }
        }
        if !rot.is_empty() {
            // Giro pelo mundo: cada osso do modelo gira, a partir da pose de descanso dele, o mesmo que o par gira
            // no arquivo. Vale mesmo quando os eixos dos ossos foram montados de outro jeito (Mixamo, Blender).
            let mut times: Vec<f32> = rot.values().flat_map(|k| k.times.iter().copied()).filter(|t| t.is_finite()).collect();
            times.sort_by(f32::total_cmp);
            times.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
            let step = rot.values().all(|k| k.step);
            // Osso do arquivo que se mexe (ele ou alguem acima dele).
            let moves: Vec<bool> = { let mut m = vec![false; s.nodes.len()]; for &i in &os { m[i] = rot.contains_key(&i) || s.nodes[i].parent.is_some_and(|p| m[p]); } m };
            let out: Vec<usize> = (0..dst.nodes.len()).filter(|d| back[*d].is_some_and(|n| moves[n])).collect();
            let mut vals: Vec<Vec<[u16; 3]>> = vec![Vec::with_capacity(times.len()); out.len()];
            let (mut gs, mut gd) = (vec![Quat::IDENTITY; s.nodes.len()], vec![Quat::IDENTITY; dst.nodes.len()]);
            for &t in &times {
                for &i in &os {
                    let local = rot.get(&i).map_or(s.nodes[i].rest.rotation, |k| k.at(t));
                    gs[i] = s.nodes[i].parent.map_or(local, |p| gs[p] * local);
                }
                for &d in &od {
                    let up = dst.nodes[d].parent.map_or(Quat::IDENTITY, |p| gd[p]);
                    gd[d] = match back[d] { Some(n) if moves[n] => gs[n] * rs[n].inverse() * rd[d], _ => up * dst.nodes[d].rest.rotation };
                }
                for (j, &d) in out.iter().enumerate() {
                    let up = dst.nodes[d].parent.map_or(Quat::IDENTITY, |p| gd[p]);
                    vals[j].push(pack((up.inverse() * gd[d]).normalize()));
                }
            }
            let times = once.times.one(times);
            for (d, q) in out.into_iter().zip(vals) {
                if let Some(c) = curve!(animated_field!(Transform::rotation), Turns, turns, once, &times, q, step, open) { clip.add_variable_curve_to_target(dst.id(d), c); }
            }
        }
        clips.push((a["name"].as_str().map_or_else(|| ai.to_string(), Into::into), clip));
    }
    Ok(Adapted { clips, matched, bones })
}

/// Pares ja adaptados, divididos por todos os objetos. A chave e (modelo, arquivo de animacoes).
#[derive(Resource, Default)]
pub struct Shared { jobs: HashMap<(String, String), Job>, once: Arc<Once> }
enum Job {
    Reading(Task<Result<Adapted, String>>),
    Ready { clips: Vec<(String, Handle<AnimationClip>)>, stamp: Option<std::time::SystemTime> },
    Failed(String),
}
/// Estado de um par, para quem monta o grafo.
pub enum State<'a> { Wait, Ready(&'a [(String, Handle<AnimationClip>)]), Failed(&'a str) }

async fn read(server: &AssetServer, p: &str) -> Result<Vec<u8>, String> {
    let src = server.get_source(AssetSourceId::Default).map_err(|e| e.to_string())?;
    let mut r = src.reader().read(std::path::Path::new(p)).await.map_err(|e| format!("{p}: {e}"))?;
    let mut b = vec![];
    r.read_to_end(&mut b).await.map_err(|e| format!("{p}: {e}"))?;
    Ok(b)
}

/// The models of these objects that take animations from other files: the model and the file, once each.
pub(crate) fn pairs<'a>(objects: impl IntoIterator<Item = &'a core::GameObject>) -> Vec<(String, String)> {
    let all: std::collections::BTreeSet<_> = objects.into_iter().filter_map(|o| o.components.model.as_ref()).flat_map(|m| m.animation_files().map(|f| (m.path.clone(), f.clone()))).collect();
    all.into_iter().collect()
}
/// Starts to adapt these animations, all at the same time, and keeps the pairs that are not ready yet. The scene opens after the
/// last one: before, a character stood still in its first frames, until its animations came.
pub(crate) fn wait_for(world: &mut World, pairs: &mut Vec<(String, String)>) {
    if pairs.is_empty() { return; }
    let (server, root) = (world.resource::<AssetServer>().clone(), world.get_resource::<DiskRoot>().map(|r| r.0.clone()));
    world.resource_scope(|world, mut shared: Mut<Shared>| {
        let mut clips = world.resource_mut::<Assets<AnimationClip>>();
        pairs.retain(|(model, from)| matches!(shared.get(&server, &mut clips, root.as_deref(), model, from), State::Wait));
    });
}

impl Shared {
    /// Pede o par e diz se ja da para usar. A primeira chamada comeca a leitura em segundo plano.
    pub fn get(&mut self, server: &AssetServer, clips: &mut Assets<AnimationClip>, root: Option<&std::path::Path>, model: &str, from: &str) -> State<'_> {
        let key = (model.to_string(), from.to_string());
        let job = self.jobs.entry(key).or_insert_with(|| {
            let (server, model, from, once) = (server.clone(), model.to_string(), from.to_string(), self.once.clone());
            Job::Reading(IoTaskPool::get().spawn(async move {
                let dst = Skel::new(&split(&read(&server, &model).await?)?.0);
                let src = parse(&read(&server, &from).await?)?;
                adapt_once(&src, &dst, &once).map_err(|e| format!("{from}: {e}"))
            }))
        });
        if let Job::Reading(t) = job && let Some(r) = future::block_on(future::poll_once(t)) {
            self.once.sweep();
            *job = match r {
                Ok(a) => {
                    if a.matched * 2 < a.bones { warn!("{from}: only {} of {} bones exist in {model}", a.matched, a.bones); }
                    Job::Ready { clips: a.clips.into_iter().map(|(n, c)| (n, clips.add(c))).collect(), stamp: stamp(root, from) }
                }
                Err(e) => Job::Failed(e),
            };
        }
        match job { Job::Reading(_) => State::Wait, Job::Ready { clips, .. } => State::Ready(clips), Job::Failed(e) => State::Failed(e) }
    }
    /// The file of some pair is still being read.
    pub fn reading(&self) -> bool { self.jobs.values().any(|j| matches!(j, Job::Reading(_))) }
    /// Solta os pares de modelos que a cena nao usa.
    pub fn keep(&mut self, models: &std::collections::HashSet<&str>) { self.jobs.retain(|(m, _), _| models.contains(m.as_str())); self.once.sweep(); }
    /// Arquivos de animacao que mudaram no disco (editor): o par e refeito. Devolve os modelos afetados.
    pub fn stale(&mut self, root: &std::path::Path) -> Vec<String> {
        let old: Vec<(String, String)> = self.jobs.iter().filter(|((_, f), j)| matches!(j, Job::Ready { stamp, .. } if *stamp != stamp_of(root, f))).map(|(k, _)| k.clone()).collect();
        for k in &old { self.jobs.remove(k); }
        old.into_iter().map(|(m, _)| m).collect()
    }
}
fn stamp_of(root: &std::path::Path, f: &str) -> Option<std::time::SystemTime> { std::fs::metadata(root.join(f)).and_then(|m| m.modified()).ok() }
fn stamp(root: Option<&std::path::Path>, f: &str) -> Option<std::time::SystemTime> { root.and_then(|r| stamp_of(r, f)) }

/// Modelo sem animacao propria nao ganha tocador do Bevy: os ossos nao tem alvo. Aqui eles ganham, pelo mesmo
/// caminho de nomes que o carregador usaria, e o tocador fica na cena do arquivo (filho do objeto). None = a
/// cena do modelo ainda nao apareceu.
pub fn bind(world: &mut World, obj: Entity) -> Option<Entity> {
    let kids: Vec<Entity> = world.get::<Children>(obj)?.iter().filter(|k| !world.entity(*k).contains::<Obj>()).collect();
    let player = *kids.first()?;
    let mut found = vec![];
    // O filho do objeto e a cena do arquivo ("Scene0"); o caminho comeca nos nos de cima do glTF, abaixo dela.
    let mut todo: Vec<(Entity, Vec<Name>)> = kids.iter().flat_map(|k| world.get::<Children>(*k).into_iter().flatten().map(|c| (*c, vec![]))).collect();
    while let Some((e, mut path)) = todo.pop() {
        let r = world.entity(e);
        if r.contains::<Obj>() { continue; }
        if let Some(n) = r.get::<Name>() { path.push(n.clone()); found.push((e, AnimationTargetId::from_names(path.iter()))); }
        todo.extend(r.get::<Children>().into_iter().flatten().map(|k| (*k, path.clone())));
    }
    if found.is_empty() { return None; }
    for (e, id) in found { world.entity_mut(e).insert((id, AnimatedBy(player))); }
    world.entity_mut(player).insert(AnimationPlayer::default());
    Some(player)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nomes_de_osso_iguais_entre_programas() {
        for n in ["mixamorig:LeftArm", "mixamorig1:LeftArm", "mixamorig_LeftArm", "Armature|LeftArm", "Left_Arm", "leftarm"] { assert_eq!(bone_key(n), "leftarm", "{n}"); }
        assert_eq!(bone_key("mixamorig:Hips"), "hips");
    }

    /// Glb minimo: raiz > quadril > braco, com uma animacao de giro no braco e deslocamento no quadril.
    fn glb(hip_y: f32, arm_rest: Quat, prefix: &str) -> Vec<u8> {
        let mut bin: Vec<u8> = vec![];
        let mut push = |v: &[f32]| { let at = bin.len(); for x in v { bin.extend(x.to_le_bytes()); } (at, v.len() * 4) };
        let t = push(&[0.0, 1.0]);
        let q = Quat::from_rotation_z(0.5);
        let r = push(&[0.0, 0.0, 0.0, 1.0, q.x, q.y, q.z, q.w]);
        let h = push(&[0.0, hip_y, 0.0, 0.0, hip_y * 0.5, 1.0]);
        let views: Vec<Value> = [t, r, h].iter().map(|(o, l)| serde_json::json!({"buffer": 0, "byteOffset": o, "byteLength": l})).collect();
        let json = serde_json::json!({
            "asset": {"version": "2.0"}, "scenes": [{"nodes": [0]}],
            "nodes": [{"name": "Armature", "children": [1]}, {"name": format!("{prefix}Hips"), "translation": [0, hip_y, 0], "children": [2]},
                      {"name": format!("{prefix}LeftArm"), "rotation": [arm_rest.x, arm_rest.y, arm_rest.z, arm_rest.w]}],
            "buffers": [{"byteLength": bin.len()}], "bufferViews": views,
            "accessors": [{"bufferView": 0, "componentType": 5126, "count": 2, "type": "SCALAR"}, {"bufferView": 1, "componentType": 5126, "count": 2, "type": "VEC4"}, {"bufferView": 2, "componentType": 5126, "count": 2, "type": "VEC3"}],
            "animations": [{"name": "acenar", "samplers": [{"input": 0, "output": 1}, {"input": 0, "output": 2}],
                            "channels": [{"sampler": 0, "target": {"node": 2, "path": "rotation"}}, {"sampler": 1, "target": {"node": 1, "path": "translation"}}]}],
        });
        let mut j = serde_json::to_vec(&json).unwrap();
        while !j.len().is_multiple_of(4) { j.push(b' '); }
        let mut out = b"glTF".to_vec();
        out.extend(2u32.to_le_bytes());
        out.extend(((12 + 8 + j.len() + 8 + bin.len()) as u32).to_le_bytes());
        out.extend((j.len() as u32).to_le_bytes()); out.extend(0x4E4F_534Au32.to_le_bytes()); out.extend(j);
        out.extend((bin.len() as u32).to_le_bytes()); out.extend(0x004E_4942u32.to_le_bytes()); out.extend(bin);
        out
    }

    #[test]
    fn clipe_de_um_esqueleto_toca_no_outro() {
        // Arquivo de animacao com quadril a 1 m; modelo mais baixo (0,8 m), outro prefixo e o braco com outra pose.
        let src = parse(&glb(1.0, Quat::IDENTITY, "mixamorig:")).unwrap();
        let rest = Quat::from_rotation_x(0.3);
        let dst = Skel::new(&parse(&glb(0.8, rest, "mixamorig1:")).unwrap().json);
        let a = adapt(&src, &dst).unwrap();
        assert_eq!((a.matched, a.bones), (2, 2));
        let (name, clip) = &a.clips[0];
        assert_eq!(name, "acenar");
        assert_eq!(clip.duration(), 1.0);
        // Os alvos sao os caminhos de nomes do modelo, nao os do arquivo.
        let arm = AnimationTargetId::from_names([Name::new("Armature"), Name::new("mixamorig1:Hips"), Name::new("mixamorig1:LeftArm")].iter());
        let hips = AnimationTargetId::from_names([Name::new("Armature"), Name::new("mixamorig1:Hips")].iter());
        assert_eq!(clip.curves_for_target(arm).map(Vec::len), Some(1));
        assert_eq!(clip.curves_for_target(hips).map(Vec::len), Some(1));
        assert_eq!(clip.curves().len(), 2);
    }

    /// A turn kept in 6 bytes comes back the same for the eye, and no turn at all comes back exact.
    #[test]
    fn a_turn_in_6_bytes_is_the_same_turn() {
        let mut worst = 0.0f32;
        for i in 0..4000 {
            let f = |k: i32| ((i * k) % 997) as f32 / 498.5 - 1.0;
            let q = Quat::from_xyzw(f(17), f(263), f(431), f(719));
            if q.length() < 0.1 { continue; }
            let q = q.normalize();
            // Small angles: `angle_between` loses precision near zero.
            let off = (open(pack(q)) * q.inverse()).xyz().length() * 2.0;
            worst = worst.max(off.to_degrees());
        }
        assert!(worst < 0.01, "{worst}");
        for q in [Quat::IDENTITY, Quat::from_xyzw(0.0, 1.0, 0.0, 0.0), -Quat::IDENTITY] { assert_eq!(open(pack(q)).to_array().map(f32::abs), q.to_array().map(f32::abs)); }
    }

    #[test]
    fn keys_play_as_before() {
        let times: Arc<[f32]> = vec![0.5, 1.0, 2.0].into();
        let turns = [0.0f32, 1.0, 1.5].map(Quat::from_rotation_y);
        let t = Turns { times: times.clone(), keys: turns.iter().map(|q| pack(*q)).collect(), step: false };
        let near = |t: f32, a: f32, c: &Turns| { let q = c.sample_clamped(t); assert!((q * Quat::from_rotation_y(a).inverse()).xyz().length() < 2e-4, "{t}: {q}"); };
        for (at, angle) in [(0.0, 0.0), (0.5, 0.0), (0.75, 0.5), (1.0, 1.0), (1.5, 1.25), (2.0, 1.5), (9.0, 1.5)] { near(at, angle, &t); }
        let jump = Turns { step: true, ..t.clone() };
        for (at, angle) in [(0.0, 0.0), (0.99, 0.0), (1.0, 1.0), (1.99, 1.0), (2.0, 1.5)] { near(at, angle, &jump); }
        assert_eq!((t.domain().start(), t.domain().end()), (0.5, 2.0));
        let m = Moves { times, keys: vec![Vec3::ZERO, Vec3::X, Vec3::new(1.0, 4.0, 0.0)].into(), step: false };
        assert_eq!([0.0, 0.75, 1.25, 5.0].map(|t| m.sample_clamped(t)), [Vec3::ZERO, Vec3::X * 0.5, Vec3::new(1.0, 1.0, 0.0), Vec3::new(1.0, 4.0, 0.0)]);
        // Times out of order, twice or broken: as Bevy does.
        assert_eq!(tidy(vec![1.0, f32::NAN, 0.0, 1.0], vec!["b", "x", "a", "c"]), (vec![0.0, 1.0], vec!["a", "b"]));
    }

    /// Two people of different heights with the same skeleton: the turns and the times are in memory once, each one has
    /// its own steps, and all of it leaves with them.
    #[test]
    fn people_with_the_same_skeleton_share_the_keys() {
        let src = parse(&glb(1.0, Quat::IDENTITY, "")).unwrap();
        let once = Once::default();
        let count = || (once.times.0.lock().unwrap().len(), once.turns.0.lock().unwrap().len(), once.moves.0.lock().unwrap().len());
        let body = |h: f32, rest: Quat| adapt_once(&src, &Skel::new(&parse(&glb(h, rest, "")).unwrap().json), &once).unwrap();
        let (a, b) = (body(0.8, Quat::IDENTITY), body(1.7, Quat::IDENTITY));
        assert_eq!(count(), (1, 1, 2));
        let other = body(1.7, Quat::from_rotation_x(0.3));
        assert_eq!(count(), (1, 2, 2), "another skeleton has its own turns");
        drop((a, other));
        once.sweep();
        assert_eq!(count(), (1, 1, 1));
        drop(b);
        once.sweep();
        assert_eq!(count(), (0, 0, 0));
    }

    #[test]
    fn a_piece_only_slides_when_the_animation_was_written_here() {
        let mut src = parse(&glb(1.0, Quat::IDENTITY, "")).unwrap();
        // Arm: the turn and also a slide. From a 3D program only the turn counts.
        let slide = serde_json::json!({"sampler": 1, "target": {"node": 2, "path": "translation"}});
        src.json["animations"][0]["channels"].as_array_mut().unwrap().push(slide);
        let dst = Skel::new(&parse(&glb(0.8, Quat::from_rotation_x(0.3), "")).unwrap().json);
        let arm = AnimationTargetId::from_names([Name::new("Armature"), Name::new("Hips"), Name::new("LeftArm")].iter());
        let curves = |g: &Glb| adapt(g, &dst).unwrap().clips[0].1.curves_for_target(arm).map(Vec::len);
        assert_eq!(curves(&src), Some(1));
        src.json["animations"][0]["extras"] = serde_json::json!({"forja_animation": {}});
        assert_eq!(curves(&src), Some(2));
    }

    #[test]
    fn esqueleto_sem_nada_em_comum_avisa() {
        let src = parse(&glb(1.0, Quat::IDENTITY, "")).unwrap();
        let mut j = parse(&glb(1.0, Quat::IDENTITY, "")).unwrap().json;
        j["nodes"][1]["name"] = "Pelvis".into();
        j["nodes"][2]["name"] = "Wing".into();
        assert!(adapt(&src, &Skel::new(&j)).err().unwrap().contains("different skeletons"));
    }
}
