//! Terreno de uma imagem de relevo e versoes leves de modelos. Aqui fica so a conta, sem a Bevy: o jogo,
//! o editor e os testes usam a mesma.
use crate::{Components, V3};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Mais pontos de lado que isto nao melhoram nada no celular e so pesam: a imagem e reduzida.
pub const MAX_SIDE: usize = 1025;
/// Texturas misturadas no mesmo terreno.
pub const MAX_LAYERS: usize = 4;

/// Terrain made from a height image. The object sits at the center, at the height of the lowest point; the image is
/// seen from above, with its top facing forward (-Z). Already has collision, no collider needed.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Terrain {
    /// Grayscale image seen from above: light = high, dark = low. A 16-bit PNG comes out without steps
    pub heightmap: String,
    /// Width (X), maximum height (Y) and depth (Z), in meters
    #[serde(default = "size")]
    pub size: V3,
    /// Ground textures, from 1 to 4. Without a splatmap, the 1st goes on flat ground, the 2nd on slopes, the 3rd up high and the 4th down low
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<GroundLayer>,
    /// Image the size of the terrain that says where each texture goes: red = 1st, green = 2nd, blue = 3rd, black = 4th.
    /// Colors in between blend. Without it, the blend comes from the relief
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub splatmap: Option<String>,
    /// Meters per texture repeat
    #[serde(default = "scale")]
    pub texture_scale: f32,
    /// Meters from the camera until the relief starts getting simpler; each next step is at double. 0 = always full detail
    #[serde(default = "lod")]
    pub lod_distance: f32,
    #[serde(default = "friction")]
    pub friction: f32,
}
fn size() -> V3 { [100.0, 10.0, 100.0] }
fn scale() -> f32 { 4.0 }
fn lod() -> f32 { 60.0 }
fn friction() -> f32 { 0.8 }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GroundLayer {
    /// Image that repeats seamlessly (grass, dirt, stone)
    pub texture: String,
    /// Tints the texture: white = as the image
    #[serde(default = "crate::white")]
    pub color: String,
}

/// Lighter versions of the object's 3D model. Each one shows from its distance from the camera, and the swap
/// is smooth (both blend for a moment). The last one can have no model: from there on the object disappears.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Lod {
    pub levels: Vec<LodLevel>,
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LodLevel {
    /// Lighter .glb file. Empty = nothing: the object disappears from this distance on
    #[serde(default)]
    pub model: String,
    /// Meters from the camera from which this version shows
    pub distance: f32,
}
impl Lod {
    /// Faixas de distancia de cada versao, comecando pelo modelo principal: (de, ate). A troca dura 10% da distancia.
    pub fn ranges(&self) -> Vec<(f32, f32)> {
        let mut d: Vec<f32> = self.levels.iter().map(|l| l.distance.max(0.0)).collect();
        d.sort_by(f32::total_cmp);
        let mut out = vec![];
        let mut from = 0.0;
        for x in d { out.push((from, x)); from = x; }
        out.push((from, f32::INFINITY));
        out
    }
    /// Versoes em ordem de distancia.
    pub fn sorted(&self) -> Vec<&LodLevel> {
        let mut v: Vec<&LodLevel> = self.levels.iter().collect();
        v.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        v
    }
}

/// Arquivos que o terreno e as versoes leves usam.
pub fn files(c: &Components) -> impl Iterator<Item = &String> {
    let t = c.terrain.iter().flat_map(|t| std::iter::once(&t.heightmap).filter(|h| !h.is_empty()).chain(t.splatmap.iter()).chain(t.layers.iter().map(|l| &l.texture)));
    t.chain(c.lod.iter().flat_map(|l| l.levels.iter().map(|v| &v.model).filter(|m| !m.is_empty())))
}
/// O mesmo, para trocar ao renomear.
pub fn paths(c: &mut Components, f: &mut impl FnMut(&mut String)) {
    if let Some(t) = &mut c.terrain {
        f(&mut t.heightmap);
        if let Some(s) = &mut t.splatmap { f(s); }
        t.layers.iter_mut().for_each(|l| f(&mut l.texture));
    }
    if let Some(l) = &mut c.lod { l.levels.iter_mut().filter(|v| !v.model.is_empty()).for_each(|v| f(&mut v.model)); }
}

/// Alturas de 0 a 1 numa grade, a partir da imagem. `nx` pontos na largura (X), `nz` na profundidade (Z);
/// o ponto (0, 0) e o canto de cima, a esquerda, da imagem (-X, -Z).
#[derive(Clone, Debug, PartialEq)]
pub struct Relief { pub nx: usize, pub nz: usize, pub data: Vec<f32> }
impl Relief {
    /// `px(x, y)` da o tom do pixel de 0 a 1. Imagem maior que MAX_SIDE e reduzida pela media; `smooth` tira os
    /// degraus de uma imagem de 8 bits (256 tons viram escada num morro alto).
    pub fn new(w: usize, h: usize, px: impl Fn(usize, usize) -> f32, smooth: bool) -> Self {
        let (w, h) = (w.max(2), h.max(2));
        let (nx, nz) = (w.min(MAX_SIDE), h.min(MAX_SIDE));
        let mut data = Vec::with_capacity(nx * nz);
        for z in 0..nz {
            for x in 0..nx {
                // Media dos pixels que caem neste ponto (sem reduzir, e o proprio pixel).
                let (x0, x1) = (x * w / nx, ((x + 1) * w / nx).max(x * w / nx + 1).min(w));
                let (z0, z1) = (z * h / nz, ((z + 1) * h / nz).max(z * h / nz + 1).min(h));
                let mut s = 0.0;
                for j in z0..z1 { for i in x0..x1 { s += px(i, j); } }
                data.push((s / ((x1 - x0) * (z1 - z0)) as f32).clamp(0.0, 1.0));
            }
        }
        let mut r = Self { nx, nz, data };
        if smooth { r.blur(); r.blur(); }
        r
    }
    /// Media 3 x 3: some com os degraus de 1/255 sem mudar a forma dos morros.
    fn blur(&mut self) {
        let old = self.data.clone();
        for z in 0..self.nz {
            for x in 0..self.nx {
                let (mut s, mut n) = (0.0, 0.0);
                for dz in -1i32..=1 { for dx in -1i32..=1 {
                    let (i, j) = (x as i32 + dx, z as i32 + dz);
                    if i < 0 || j < 0 || i >= self.nx as i32 || j >= self.nz as i32 { continue; }
                    s += old[j as usize * self.nx + i as usize]; n += 1.0;
                } }
                self.data[z * self.nx + x] = s / n;
            }
        }
    }
    pub fn get(&self, x: usize, z: usize) -> f32 { self.data[z.min(self.nz - 1) * self.nx + x.min(self.nx - 1)] }
    /// Altura de 0 a 1 num ponto de 0 a 1 do terreno (u = largura, v = profundidade), entre os quatro vizinhos.
    pub fn at(&self, u: f32, v: f32) -> f32 {
        let (fx, fz) = (u.clamp(0.0, 1.0) * (self.nx - 1) as f32, v.clamp(0.0, 1.0) * (self.nz - 1) as f32);
        let (x, z) = (fx.floor() as usize, fz.floor() as usize);
        let (a, b) = (fx - x as f32, fz - z as f32);
        let top = self.get(x, z) * (1.0 - a) + self.get(x + 1, z) * a;
        let bottom = self.get(x, z + 1) * (1.0 - a) + self.get(x + 1, z + 1) * a;
        top * (1.0 - b) + bottom * b
    }
    /// Distancia entre pontos vizinhos, em metros (X, Z).
    pub fn step(&self, size: V3) -> (f32, f32) { (size[0] / (self.nx - 1) as f32, size[2] / (self.nz - 1) as f32) }
    /// Normal do chao no ponto da grade, ja em metros.
    pub fn normal(&self, x: usize, z: usize, size: V3) -> [f32; 3] {
        let (sx, sz) = self.step(size);
        let (l, r) = (self.get(x.saturating_sub(1), z), self.get(x + 1, z));
        let (u, d) = (self.get(x, z.saturating_sub(1)), self.get(x, z + 1));
        let (wx, wz) = ((x.min(self.nx - 2) + 1 - x.saturating_sub(1)) as f32, (z.min(self.nz - 2) + 1 - z.saturating_sub(1)) as f32);
        let n = [-(r - l) * size[1] / (wx * sx), 1.0, -(d - u) * size[1] / (wz * sz)];
        let k = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        [n[0] / k, n[1] / k, n[2] / k]
    }
    /// Mistura feita pelo relevo, no formato da Pintura (vermelho, verde, azul; preto = 4a): a 1a no plano, a 2a nas
    /// encostas, a 3a no alto e a 4a no baixo. So entram as `n` texturas que existem.
    pub fn auto_splat(&self, n: usize, size: V3) -> Vec<[u8; 4]> {
        let ramp = |a: f32, b: f32, x: f32| ((x - a) / (b - a)).clamp(0.0, 1.0);
        let (lo, hi) = self.data.iter().fold((f32::MAX, f32::MIN), |(a, b), &h| (a.min(h), b.max(h)));
        let span = (hi - lo).max(1e-4);
        let mut out = Vec::with_capacity(self.nx * self.nz);
        for z in 0..self.nz {
            for x in 0..self.nx {
                let up = self.normal(x, z, size)[1];
                let h = (self.get(x, z) - lo) / span;
                // Cada camada tira o seu pedaco do que sobrou: encosta antes, depois o alto e o baixo.
                let slope = if n >= 2 { ramp(0.9, 0.78, up) } else { 0.0 };
                let high = if n >= 3 { ramp(0.62, 0.78, h) * (1.0 - slope) } else { 0.0 };
                let low = if n >= 4 { ramp(0.14, 0.06, h) * (1.0 - slope) * (1.0 - high) } else { 0.0 };
                let flat = (1.0 - slope - high - low).max(0.0);
                let b = |v: f32| (v * 255.0).round() as u8;
                out.push([b(flat), b(slope), b(high), 255]);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relevo_reduz_e_le_entre_os_pontos() {
        // Rampa da esquerda (0) para a direita (1), com mais pixels que o teto.
        let w = MAX_SIDE * 2;
        let r = Relief::new(w, 3, |x, _| x as f32 / (w - 1) as f32, false);
        assert_eq!((r.nx, r.nz), (MAX_SIDE, 3));
        assert!(r.at(0.0, 0.5) < 0.01 && r.at(1.0, 0.5) > 0.99);
        assert!((r.at(0.5, 0.5) - 0.5).abs() < 0.01);
        let n = r.normal(MAX_SIDE / 2, 1, [100.0, 10.0, 100.0]);
        assert!(n[0] < -0.09 && n[0] > -0.11 && n[2].abs() < 1e-4, "sobe para +X: a normal aponta para -X ({n:?})");
    }

    #[test]
    fn oito_bits_sem_degraus() {
        // Rampa em 4 tons: com a media, o meio do degrau fica entre os dois.
        let r = Relief::new(8, 8, |x, _| (x / 2) as f32 / 3.0, true);
        let row: Vec<f32> = (0..8).map(|x| r.get(x, 4)).collect();
        assert!(row.windows(2).all(|w| w[1] >= w[0]) && row[2] > 0.0 && row[1] > 0.0, "{row:?}");
    }

    #[test]
    fn mistura_do_relevo_poe_encosta_e_alto() {
        // Plano baixo a esquerda, parede no meio, plano alto a direita.
        let r = Relief::new(30, 3, |x, _| if x < 14 { 0.0 } else if x > 16 { 1.0 } else { (x - 14) as f32 / 2.0 }, false);
        let s = r.auto_splat(4, [30.0, 20.0, 3.0]);
        let at = |x: usize| s[r.nx + x];
        assert_eq!(at(3)[0..3], [0, 0, 0], "baixo: 4a textura (preto)");
        assert!(at(15)[1] > 200, "parede: 2a (verde) {:?}", at(15));
        assert_eq!(at(27)[0..3], [0, 0, 255], "alto: 3a (azul)");
        let two = r.auto_splat(2, [30.0, 20.0, 3.0]);
        assert_eq!(two[r.nx + 3][0..3], [255, 0, 0], "so com 2 texturas, o baixo fica com a 1a");
    }

    #[test]
    fn versoes_leves_em_faixas() {
        let l: Lod = serde_json::from_value(serde_json::json!({"levels": [{"model": "", "distance": 200}, {"model": "b.glb", "distance": 40}]})).unwrap();
        assert_eq!(l.ranges(), vec![(0.0, 40.0), (40.0, 200.0), (200.0, f32::INFINITY)]);
        assert_eq!(l.sorted()[0].model, "b.glb");
    }
}
