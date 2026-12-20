//! Modelo 3D intermediario (o que todos os formatos viram) e o gravador de .glb (glTF 2.0 binario).
use serde_json::{Value, json};

/// Um objeto da hierarquia: posicao, giro (quaternion x, y, z, w) e escala em relacao ao pai.
#[derive(Clone, Debug)]
pub struct Node { pub name: String, pub parent: Option<usize>, pub t: [f32; 3], pub r: [f32; 4], pub s: [f32; 3], pub mesh: Option<usize>, pub skin: Option<usize> }
impl Node {
    pub fn new(name: &str, parent: Option<usize>) -> Self { Node { name: name.into(), parent, t: [0.0; 3], r: [0.0, 0.0, 0.0, 1.0], s: [1.0; 3], mesh: None, skin: None } }
}
/// Pedaco de malha com um material.
#[derive(Clone, Debug, Default)]
pub struct Prim {
    pub pos: Vec<[f32; 3]>,
    pub nrm: Vec<[f32; 3]>,
    pub uv: Vec<[f32; 2]>,
    pub joints: Vec<[u16; 4]>,
    pub weights: Vec<[f32; 4]>,
    pub idx: Vec<u32>,
    pub mat: Option<usize>,
}
#[derive(Clone, Debug, Default)]
pub struct Mesh { pub name: String, pub prims: Vec<Prim> }
#[derive(Clone, Debug)]
pub struct Material { pub name: String, pub color: [f32; 4], pub metallic: f32, pub roughness: f32, pub texture: Option<usize>, pub double_sided: bool }
/// Imagem embutida no .glb (PNG ou JPEG).
#[derive(Clone, Debug)]
pub struct Image { pub bytes: Vec<u8>, pub mime: &'static str }
/// Esqueleto: os ossos (nos) e a matriz que leva a malha da pose de bind para o espaco de cada osso (coluna a coluna).
#[derive(Clone, Debug)]
pub struct Skin { pub joints: Vec<usize>, pub ibm: Vec<[f32; 16]>, pub root: Option<usize> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Path { T, R, S }
#[derive(Clone, Debug)]
pub struct Channel { pub node: usize, pub path: Path, pub times: Vec<f32>, pub values: Vec<f32> }
#[derive(Clone, Debug)]
pub struct Clip { pub name: String, pub channels: Vec<Channel> }
impl Clip {
    pub fn secs(&self) -> f32 { self.channels.iter().filter_map(|c| c.times.last().copied()).fold(0.0, f32::max) }
}

#[derive(Clone, Debug, Default)]
pub struct Model { pub nodes: Vec<Node>, pub meshes: Vec<Mesh>, pub materials: Vec<Material>, pub images: Vec<Image>, pub skins: Vec<Skin>, pub clips: Vec<Clip> }

impl Model {
    /// Transforma tudo por um fator de escala uniforme (posicoes, ossos, animacoes de posicao).
    pub fn scale(&mut self, k: f32) {
        if (k - 1.0).abs() < 1e-9 { return; }
        for n in &mut self.nodes { for v in &mut n.t { *v *= k; } }
        for m in &mut self.meshes { for p in &mut m.prims { for v in &mut p.pos { for c in v.iter_mut() { *c *= k; } } } }
        for s in &mut self.skins { for m in &mut s.ibm { for c in &mut m[12..15] { *c *= k; } } }
        for c in &mut self.clips { for ch in &mut c.channels { if ch.path == Path::T { for v in &mut ch.values { *v *= k; } } } }
    }
    /// Meia volta em Y: quem olhava para +Z (Mixamo, padrao glTF) passa a olhar para -Z, a frente do Forja.
    /// Gira os nos de cima e as animacoes deles (o deslocamento da raiz gira junto).
    pub fn turn_around(&mut self) {
        let turn = |v: &mut [f32]| { v[0] = -v[0]; v[2] = -v[2]; };
        // (0, 1, 0, 0) * q
        let spin = |q: &mut [f32]| { let [x, y, z, w] = [q[0], q[1], q[2], q[3]]; (q[0], q[1], q[2], q[3]) = (z, w, -x, -y); };
        let roots: Vec<usize> = self.nodes.iter().enumerate().filter(|(_, n)| n.parent.is_none()).map(|(i, _)| i).collect();
        for &i in &roots { let n = &mut self.nodes[i]; turn(&mut n.t); spin(&mut n.r); }
        for c in &mut self.clips {
            for ch in c.channels.iter_mut().filter(|ch| roots.contains(&ch.node)) {
                match ch.path { Path::T => ch.values.as_chunks_mut::<3>().0.iter_mut().for_each(|v| turn(v)), Path::R => ch.values.as_chunks_mut::<4>().0.iter_mut().for_each(|q| spin(q)), Path::S => {} }
            }
        }
    }
    /// Caixa em volta das malhas na pose inicial, em metros: largura, altura e profundidade.
    /// Malha com esqueleto e medida como aparece no jogo, com os ossos aplicados: a geometria crua pode
    /// estar em outro lugar (o sapato do Mixamo fica guardado acima da cabeca e o osso o leva ao pe).
    pub fn size(&self) -> [f32; 3] {
        let world = self.world();
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for (i, n) in self.nodes.iter().enumerate() {
            let Some(m) = n.mesh else { continue };
            let bones: Vec<[f32; 16]> = n.skin.map(|s| { let s = &self.skins[s]; s.joints.iter().zip(&s.ibm).map(|(j, ibm)| mul(&world[*j], ibm)).collect() }).unwrap_or_default();
            for p in &self.meshes[m].prims {
                let skinned = !bones.is_empty() && p.joints.len() == p.pos.len();
                for (k, v) in p.pos.iter().enumerate() {
                    let w = if skinned {
                        let mut acc = [0.0; 3];
                        for (j, wt) in p.joints[k].iter().zip(p.weights[k]) {
                            let Some(b) = bones.get(*j as usize) else { continue };
                            let q = apply(b, *v);
                            for c in 0..3 { acc[c] += q[c] * wt; }
                        }
                        acc
                    } else { apply(&world[i], *v) };
                    for c in 0..3 { lo[c] = lo[c].min(w[c]); hi[c] = hi[c].max(w[c]); }
                }
            }
        }
        if lo[0] > hi[0] { return [0.0; 3]; }
        std::array::from_fn(|k| hi[k] - lo[k])
    }
    /// Matriz de cada no no mundo.
    pub fn world(&self) -> Vec<[f32; 16]> {
        let mut out: Vec<[f32; 16]> = Vec::with_capacity(self.nodes.len());
        for n in &self.nodes {
            let local = compose(n.t, n.r, n.s);
            // Os pais sempre vem antes dos filhos.
            out.push(match n.parent { Some(p) => mul(&out[p], &local), None => local });
        }
        out
    }
}

pub fn ident() -> [f32; 16] { let mut m = [0.0; 16]; m[0] = 1.0; m[5] = 1.0; m[10] = 1.0; m[15] = 1.0; m }
/// Matriz (coluna a coluna) de posicao, giro e escala.
pub fn compose(t: [f32; 3], q: [f32; 4], s: [f32; 3]) -> [f32; 16] {
    let [x, y, z, w] = q;
    let (xx, yy, zz, xy, xz, yz, wx, wy, wz) = (x * x, y * y, z * z, x * y, x * z, y * z, w * x, w * y, w * z);
    [
        (1.0 - 2.0 * (yy + zz)) * s[0], 2.0 * (xy + wz) * s[0], 2.0 * (xz - wy) * s[0], 0.0,
        2.0 * (xy - wz) * s[1], (1.0 - 2.0 * (xx + zz)) * s[1], 2.0 * (yz + wx) * s[1], 0.0,
        2.0 * (xz + wy) * s[2], 2.0 * (yz - wx) * s[2], (1.0 - 2.0 * (xx + yy)) * s[2], 0.0,
        t[0], t[1], t[2], 1.0,
    ]
}
pub fn mul(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    std::array::from_fn(|i| { let (c, r) = (i / 4, i % 4); (0..4).map(|k| a[k * 4 + r] * b[c * 4 + k]).sum() })
}
pub fn apply(m: &[f32; 16], v: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|r| m[r] * v[0] + m[4 + r] * v[1] + m[8 + r] * v[2] + m[12 + r])
}

/// Bytes do .glb.
pub fn write(m: &Model) -> Vec<u8> { write_with(m, |_| {}) }
/// Like [`write`], with a last change to the index (extras).
pub fn write_with(m: &Model, change: impl FnOnce(&mut Value)) -> Vec<u8> {
    let mut w = Writer::default();
    let mut json = w.build(m);
    change(&mut json);
    let mut js = serde_json::to_vec(&json).expect("json valido");
    while !js.len().is_multiple_of(4) { js.push(b' '); }
    while !w.bin.len().is_multiple_of(4) { w.bin.push(0); }
    let total = 12 + 8 + js.len() + if w.bin.is_empty() { 0 } else { 8 + w.bin.len() };
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&(js.len() as u32).to_le_bytes());
    out.extend_from_slice(b"JSON");
    out.extend_from_slice(&js);
    if !w.bin.is_empty() {
        out.extend_from_slice(&(w.bin.len() as u32).to_le_bytes());
        out.extend_from_slice(b"BIN\0");
        out.extend_from_slice(&w.bin);
    }
    out
}

#[derive(Default)]
struct Writer { bin: Vec<u8>, views: Vec<Value>, accessors: Vec<Value> }
const FLOAT: u32 = 5126;
const USHORT: u32 = 5123;
const UINT: u32 = 5125;
const ARRAY: u32 = 34962;
const ELEMENTS: u32 = 34963;

impl Writer {
    fn view(&mut self, bytes: &[u8], target: Option<u32>) -> usize {
        while !self.bin.len().is_multiple_of(4) { self.bin.push(0); }
        let mut v = json!({"buffer": 0, "byteOffset": self.bin.len(), "byteLength": bytes.len()});
        if let Some(t) = target { v["target"] = t.into(); }
        self.bin.extend_from_slice(bytes);
        self.views.push(v);
        self.views.len() - 1
    }
    fn floats<const N: usize>(&mut self, data: &[[f32; N]], kind: &str, target: Option<u32>, bounds: bool) -> usize {
        let bytes: Vec<u8> = data.iter().flatten().flat_map(|f| f.to_le_bytes()).collect();
        let view = self.view(&bytes, target);
        let mut a = json!({"bufferView": view, "componentType": FLOAT, "count": data.len(), "type": kind});
        if bounds && !data.is_empty() {
            let lo: Vec<f32> = (0..N).map(|k| data.iter().map(|v| v[k]).fold(f32::MAX, f32::min)).collect();
            let hi: Vec<f32> = (0..N).map(|k| data.iter().map(|v| v[k]).fold(f32::MIN, f32::max)).collect();
            (a["min"], a["max"]) = (json!(lo), json!(hi));
        }
        self.accessors.push(a);
        self.accessors.len() - 1
    }
    fn build(&mut self, m: &Model) -> Value {
        let mut meshes = vec![];
        for mesh in &m.meshes {
            let mut prims = vec![];
            for p in &mesh.prims {
                if p.idx.is_empty() { continue; }
                let mut attrs = serde_json::Map::new();
                attrs.insert("POSITION".into(), self.floats(&p.pos, "VEC3", Some(ARRAY), true).into());
                if p.nrm.len() == p.pos.len() { attrs.insert("NORMAL".into(), self.floats(&p.nrm, "VEC3", Some(ARRAY), false).into()); }
                if p.uv.len() == p.pos.len() { attrs.insert("TEXCOORD_0".into(), self.floats(&p.uv, "VEC2", Some(ARRAY), false).into()); }
                if p.joints.len() == p.pos.len() && p.weights.len() == p.pos.len() {
                    let bytes: Vec<u8> = p.joints.iter().flatten().flat_map(|j| j.to_le_bytes()).collect();
                    let view = self.view(&bytes, Some(ARRAY));
                    self.accessors.push(json!({"bufferView": view, "componentType": USHORT, "count": p.joints.len(), "type": "VEC4"}));
                    attrs.insert("JOINTS_0".into(), (self.accessors.len() - 1).into());
                    attrs.insert("WEIGHTS_0".into(), self.floats(&p.weights, "VEC4", Some(ARRAY), false).into());
                }
                let bytes: Vec<u8> = p.idx.iter().flat_map(|i| i.to_le_bytes()).collect();
                let view = self.view(&bytes, Some(ELEMENTS));
                self.accessors.push(json!({"bufferView": view, "componentType": UINT, "count": p.idx.len(), "type": "SCALAR"}));
                let mut prim = json!({"attributes": attrs, "indices": self.accessors.len() - 1, "mode": 4});
                if let Some(mat) = p.mat { prim["material"] = mat.into(); }
                prims.push(prim);
            }
            meshes.push(json!({"name": mesh.name, "primitives": prims}));
        }
        let nodes: Vec<Value> = m.nodes.iter().enumerate().map(|(i, n)| {
            let mut v = json!({"name": n.name});
            if n.t != [0.0; 3] { v["translation"] = json!(n.t); }
            if n.r != [0.0, 0.0, 0.0, 1.0] { v["rotation"] = json!(n.r); }
            if n.s != [1.0; 3] { v["scale"] = json!(n.s); }
            if let Some(x) = n.mesh { v["mesh"] = x.into(); }
            if let Some(x) = n.skin { v["skin"] = x.into(); }
            let kids: Vec<usize> = m.nodes.iter().enumerate().filter(|(_, c)| c.parent == Some(i)).map(|(k, _)| k).collect();
            if !kids.is_empty() { v["children"] = json!(kids); }
            v
        }).collect();
        let roots: Vec<usize> = m.nodes.iter().enumerate().filter(|(_, n)| n.parent.is_none()).map(|(i, _)| i).collect();
        let skins: Vec<Value> = m.skins.iter().map(|s| {
            let ibm = self.floats(&s.ibm, "MAT4", None, false);
            let mut v = json!({"joints": s.joints, "inverseBindMatrices": ibm});
            if let Some(r) = s.root { v["skeleton"] = r.into(); }
            v
        }).collect();
        let mut anims = vec![];
        for c in &m.clips {
            let (mut samplers, mut channels) = (vec![], vec![]);
            for ch in &c.channels {
                if ch.times.is_empty() { continue; }
                let times: Vec<[f32; 1]> = ch.times.iter().map(|t| [*t]).collect();
                let input = self.floats(&times, "SCALAR", None, true);
                let (n, kind, path) = match ch.path { Path::T => (3, "VEC3", "translation"), Path::R => (4, "VEC4", "rotation"), Path::S => (3, "VEC3", "scale") };
                let output = if n == 3 {
                    let v: Vec<[f32; 3]> = ch.values.as_chunks::<3>().0.to_vec();
                    self.floats(&v, kind, None, false)
                } else {
                    let v: Vec<[f32; 4]> = ch.values.as_chunks::<4>().0.to_vec();
                    self.floats(&v, kind, None, false)
                };
                samplers.push(json!({"input": input, "output": output, "interpolation": "LINEAR"}));
                channels.push(json!({"sampler": samplers.len() - 1, "target": {"node": ch.node, "path": path}}));
            }
            if !channels.is_empty() { anims.push(json!({"name": c.name, "samplers": samplers, "channels": channels})); }
        }
        let mut images = vec![];
        for im in &m.images {
            let view = self.view(&im.bytes, None);
            images.push(json!({"bufferView": view, "mimeType": im.mime}));
        }
        let materials: Vec<Value> = m.materials.iter().map(|x| {
            let mut pbr = json!({"baseColorFactor": x.color, "metallicFactor": x.metallic, "roughnessFactor": x.roughness});
            if let Some(t) = x.texture { pbr["baseColorTexture"] = json!({"index": t}); }
            let mut v = json!({"name": x.name, "pbrMetallicRoughness": pbr});
            if x.color[3] < 1.0 { v["alphaMode"] = "BLEND".into(); }
            if x.double_sided { v["doubleSided"] = true.into(); }
            v
        }).collect();
        let mut root = json!({
            "asset": {"version": "2.0", "generator": "Forja (forja_import)"},
            "scene": 0, "scenes": [{"nodes": roots}], "nodes": nodes,
        });
        let mut put = |k: &str, v: Vec<Value>| if !v.is_empty() { root[k] = Value::Array(v); };
        put("meshes", meshes);
        put("skins", skins);
        put("animations", anims);
        put("materials", materials);
        if !images.is_empty() {
            put("samplers", vec![json!({"magFilter": 9729, "minFilter": 9987, "wrapS": 10497, "wrapT": 10497})]);
            put("textures", (0..images.len()).map(|i| json!({"sampler": 0, "source": i})).collect());
            put("images", images);
        }
        put("accessors", std::mem::take(&mut self.accessors));
        put("bufferViews", std::mem::take(&mut self.views));
        if !self.bin.is_empty() { root["buffers"] = json!([{"byteLength": self.bin.len().next_multiple_of(4)}]); }
        root
    }
}

/// PNG ou JPEG pelo comeco do arquivo.
pub fn mime(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) { Some("image/png") } else if bytes.starts_with(&[0xff, 0xd8]) { Some("image/jpeg") } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tri() -> Model {
        let mut m = Model::default();
        m.meshes.push(Mesh { name: "t".into(), prims: vec![Prim { pos: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 2.0, 0.0]], nrm: vec![[0.0, 0.0, 1.0]; 3], idx: vec![0, 1, 2], ..Default::default() }] });
        let mut n = Node::new("tri", None);
        n.mesh = Some(0);
        n.t = [5.0, 0.0, 0.0];
        m.nodes.push(n);
        m.clips.push(Clip { name: "sobe".into(), channels: vec![Channel { node: 0, path: Path::T, times: vec![0.0, 1.5], values: vec![5.0, 0.0, 0.0, 5.0, 3.0, 0.0] }] });
        m
    }
    #[test]
    fn glb_has_header_chunks_and_index() {
        let b = write(&tri());
        assert_eq!(&b[..4], b"glTF");
        assert_eq!(u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize, b.len());
        let jl = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
        assert_eq!(&b[16..20], b"JSON");
        assert!(jl.is_multiple_of(4));
        let j: Value = serde_json::from_slice(&b[20..20 + jl]).unwrap();
        assert_eq!(j["animations"][0]["name"], "sobe");
        assert_eq!(j["accessors"][0]["max"], json!([1.0, 2.0, 0.0]));
        assert_eq!(&b[24 + jl..28 + jl], b"BIN\0");
        assert_eq!(j["buffers"][0]["byteLength"].as_u64().unwrap() as usize, b.len() - 28 - jl);
    }
    #[test]
    fn skinned_size_uses_the_bones() {
        // Triangulo guardado em y = 10, mas o osso (em y = 0) tem bind em y = 10: no jogo ele fica no chao.
        let mut m = tri();
        m.clips.clear();
        m.nodes[0].t = [0.0; 3];
        for v in &mut m.meshes[0].prims[0].pos { v[1] += 10.0; }
        let p = &mut m.meshes[0].prims[0];
        (p.joints, p.weights) = (vec![[0, 0, 0, 0]; 3], vec![[1.0, 0.0, 0.0, 0.0]; 3]);
        m.nodes.push(Node::new("osso", None));
        m.skins.push(Skin { joints: vec![1], ibm: vec![compose([0.0, -10.0, 0.0], [0.0, 0.0, 0.0, 1.0], [1.0; 3])], root: None });
        m.nodes[0].skin = Some(0);
        assert_eq!(m.size(), [1.0, 2.0, 0.0]);
        m.nodes[1].t = [0.0, 0.0, 0.0];
        let p = &m.meshes[0].prims[0].pos;
        assert!(p.iter().all(|v| v[1] >= 10.0), "a geometria crua continua longe; so a medida usa os ossos");
    }
    #[test]
    fn size_scale_and_matrices() {
        let mut m = tri();
        assert_eq!(m.size(), [1.0, 2.0, 0.0]);
        m.scale(0.01);
        assert!((m.size()[1] - 0.02).abs() < 1e-6 && (m.nodes[0].t[0] - 0.05).abs() < 1e-6 && (m.clips[0].channels[0].values[4] - 0.03).abs() < 1e-6);
        let mut t = tri();
        t.nodes[0].r = [0.0, 0.0, 0.0, 1.0];
        t.turn_around();
        let p = apply(&t.world()[0], [1.0, 0.0, 0.0]);
        assert!((p[0] + 6.0).abs() < 1e-5 && p[2].abs() < 1e-5, "meia volta: {p:?}");
        assert_eq!(t.clips[0].channels[0].values[..3], [-5.0, 0.0, -0.0]);
        let q = [0.0, (0.5f32).sqrt(), 0.0, (0.5f32).sqrt()]; // 90 graus em Y
        let p = apply(&compose([1.0, 0.0, 0.0], q, [2.0; 3]), [1.0, 0.0, 0.0]);
        assert!((p[0] - 1.0).abs() < 1e-5 && (p[2] + 2.0).abs() < 1e-5, "{p:?}");
        assert_eq!(mul(&ident(), &compose([1.0, 2.0, 3.0], [0.0, 0.0, 0.0, 1.0], [1.0; 3]))[12..15], [1.0, 2.0, 3.0]);
        assert_eq!(mime(&[0x89, b'P', b'N', b'G', 1]), Some("image/png"));
        assert_eq!(mime(b"GIF8"), None);
    }
}
