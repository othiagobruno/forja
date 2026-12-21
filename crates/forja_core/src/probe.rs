//! Reflection probe (U5, docs/EFFECTS.md): a box in the scene whose metal and glass reflect the place itself, not
//! only the sky. The runtime captures a cube (6 photos) from the object's position; **Calculate** saves it to
//! `probes/<scene>/<id>.probe`, and the game loads the file instead of capturing (nothing to draw at the start). Without
//! a file, the game captures once when the scene starts, one face per frame. `update_every` captures again while playing.
//!
//! The file: `FPRB`, version (u32 = 1), side in pixels (u32), then the 6 faces (+X, -X, +Y, -Y, +Z, -Z in the cube's
//! own space, the order of the GPU), each side x side pixels, row 0 on top, as RGB9E5 (u32, little-endian): HDR color in
//! 4 bytes per pixel. 128 px = 384 KB.
use crate::V3;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Folder of the calculated probes in the project.
pub const DIR: &str = "probes";
/// File ending.
pub const EXT: &str = "probe";
const MAGIC: &[u8; 4] = b"FPRB";
const VERSION: u32 = 1;
/// Allowed sides of the captured cube (pixels).
pub const SIDES: [u32; 3] = [64, 128, 256];

/// Component: reflection probe. Metal and glass inside the box reflect this place; outside every box, the sky.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ReflectionProbe {
    /// Box size in meters (width, height, depth), centered on the object and turned with it. Objects inside reflect
    /// what the object sees from its position
    #[serde(default = "size")]
    pub size: V3,
    /// Pixels per side of the captured cube: 64, 128 or 256. Memory on the GPU: 64 = 0.2 MB, 128 = 0.8 MB, 256 = 3 MB
    #[serde(default = "side")]
    pub resolution: u32,
    /// Brightness of the reflection: 1 = as captured
    #[serde(default = "crate::one")]
    pub intensity: f32,
    /// Soft edge, from 0 to 1: the part of the box near the edge where this reflection blends with the neighbor box (or the sky)
    #[serde(default = "edge")]
    pub blend: f32,
    /// Captures again while playing, N frames after the last capture ended (things that move show up in the reflection).
    /// 0 = never: uses the calculated file, or captures once at the start. A capture draws one face per frame, in 6 frames
    #[serde(default, skip_serializing_if = "is_zero_u")]
    pub update_every: u32,
    /// Render layers this reflection draws (the objects' render_layer, 0 to 31). Empty = all
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub render_layers: Vec<u8>,
    /// Ready-made cube instead of the capture: 6 project images, in the order +X, -X, +Y, -Y, +Z, -Z (a cube exported
    /// from Unity keeps its order and orientation). Square, all the same size. Empty = captures the place
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub faces: Vec<String>,
}
fn size() -> V3 { [10.0, 4.0, 10.0] }
fn side() -> u32 { 128 }
fn edge() -> f32 { 0.25 }
fn is_zero_u(v: &u32) -> bool { *v == 0 }
impl Default for ReflectionProbe {
    fn default() -> Self { Self { size: size(), resolution: side(), intensity: 1.0, blend: edge(), update_every: 0, render_layers: vec![], faces: vec![] } }
}
impl ReflectionProbe {
    /// The side actually used: the nearest allowed one.
    pub fn side(&self) -> u32 { *SIDES.iter().min_by_key(|s| s.abs_diff(self.resolution)).unwrap() }
}

/// Path of a calculated probe in the project (with `/`, also inside the packaged game).
pub fn path(scene: &str, id: &str) -> String { format!("{DIR}/{scene}/{id}.{EXT}") }

/// Bytes of the file from the 6 faces already in RGB9E5.
pub fn encode(side: u32, faces: &[u32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + faces.len() * 4);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&side.to_le_bytes());
    for p in faces { out.extend_from_slice(&p.to_le_bytes()); }
    out
}

/// Side and the 6 faces' bytes (RGB9E5, ready for the GPU) of a file.
pub fn decode(bytes: &[u8]) -> Result<(u32, &[u8]), String> {
    if bytes.len() < 12 || &bytes[..4] != MAGIC { return Err("not a probe file".into()); }
    let v = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    if v != VERSION { return Err(format!("probe file version {v}; calculate it again")); }
    let side = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    let need = 12 + (side as usize).pow(2) * 6 * 4;
    if !SIDES.contains(&side) || bytes.len() != need { return Err(format!("probe file with the wrong size ({} bytes for side {side}); calculate it again", bytes.len())); }
    Ok((side, &bytes[12..]))
}

/// A number from 0 to 1 as a half float (f16 bits), the nearest one.
pub fn unit_to_f16(v: f32) -> u16 {
    const NORMAL: f32 = 1.0 / 16384.0;
    if v < NORMAL { return (v * 16_777_216.0).round() as u16; }
    (((v.to_bits() + 0x1000) >> 13) - ((127 - 15) << 10)) as u16
}

/// Half float (f16 bits) to f32.
pub fn f16_to_f32(h: u16) -> f32 {
    let (s, e, m) = ((h >> 15) as u32, ((h >> 10) & 0x1f) as u32, (h & 0x3ff) as u32);
    let bits = match (e, m) {
        (0, 0) => s << 31,
        (0, _) => { // subnormal
            let mut e = 127 - 15 + 1;
            let mut m = m;
            while m & 0x400 == 0 { m <<= 1; e -= 1; }
            (s << 31) | (e << 23) | ((m & 0x3ff) << 13)
        }
        (0x1f, _) => (s << 31) | (0xff << 23) | (m << 13),
        _ => (s << 31) | ((e + 127 - 15) << 23) | (m << 13),
    };
    f32::from_bits(bits)
}

/// Linear color to RGB9E5 (shared 5-bit exponent, 9 bits per channel), as the GPU reads `Rgb9e5Ufloat`.
pub fn rgb9e5(c: [f32; 3]) -> u32 {
    const MAX: f32 = 65408.0; // (2^9 - 1) / 2^9 * 2^(31 - 15)
    let [r, g, b] = c.map(|v| if v.is_nan() { 0.0 } else { v.clamp(0.0, MAX) });
    let m = r.max(g).max(b);
    if m <= 0.0 { return 0; }
    let mut e = (m.log2().floor() as i32).max(-16) + 1 + 15;
    let mut scale = 2f32.powi(e - 15 - 9);
    if (m / scale + 0.5).floor() as u32 == 512 { e += 1; scale *= 2.0; }
    let q = |v: f32| ((v / scale + 0.5).floor() as u32).min(511);
    (e.clamp(0, 31) as u32) << 27 | q(b) << 18 | q(g) << 9 | q(r)
}

/// RGB9E5 back to linear color (tests and checks).
pub fn from_rgb9e5(p: u32) -> [f32; 3] {
    let scale = 2f32.powi((p >> 27) as i32 - 15 - 9);
    [(p & 511) as f32 * scale, ((p >> 9) & 511) as f32 * scale, ((p >> 18) & 511) as f32 * scale]
}

/// One face read back from the GPU (`Rgba16Float`, side x side, rows without padding) to RGB9E5.
pub fn face_from_rgba16f(bytes: &[u8], out: &mut Vec<u32>) {
    for px in bytes.as_chunks::<8>().0 {
        let c = |i: usize| f16_to_f32(u16::from_le_bytes([px[i], px[i + 1]]));
        out.push(rgb9e5([c(0), c(2), c(4)]));
    }
}

/// Where the camera of each face looks and its up, in the world (+X, -X, +Y, -Y, then the cube's +Z = world -Z
/// and the cube's -Z = world +Z: Bevy reads the cube with z flipped). With these, the photo of each face lands on
/// the face without mirroring.
pub const FACES: [(V3, V3); 6] = [
    ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), ([-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]), ([0.0, -1.0, 0.0], [0.0, 0.0, -1.0]),
    ([0.0, 0.0, -1.0], [0.0, 1.0, 0.0]), ([0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cor_ida_e_volta() {
        for c in [[0.0, 0.0, 0.0], [1.0, 0.5, 0.25], [12.0, 0.01, 3.0], [0.001, 0.002, 0.0005], [800.0, 400.0, 10.0]] {
            let back = from_rgb9e5(rgb9e5(c));
            let m = c[0].max(c[1]).max(c[2]);
            for i in 0..3 { assert!((back[i] - c[i]).abs() <= m / 256.0 + 1e-6, "{c:?} -> {back:?}"); }
        }
        assert_eq!(from_rgb9e5(rgb9e5([f32::NAN, -1.0, 0.0])), [0.0; 3]);
    }

    #[test]
    fn meio_float() {
        for v in [0.0f32, 1.0, -2.5, 0.000061035156, 65504.0, 0.33325195] {
            let h = half_bits(v);
            assert!((f16_to_f32(h) - v).abs() <= v.abs() / 1000.0, "{v} -> {}", f16_to_f32(h));
        }
        assert!(f16_to_f32(0x0001) > 0.0 && f16_to_f32(0x0001) < 1e-7, "subnormal");
        for k in 0..=65535u32 {
            let v = k as f32 / 65535.0;
            assert!((f16_to_f32(unit_to_f16(v)) - v).abs() <= v / 2000.0 + 1e-7, "{v} -> {}", f16_to_f32(unit_to_f16(v)));
        }
        assert_eq!((unit_to_f16(0.0), unit_to_f16(0.5), unit_to_f16(1.0)), (0, 0x3800, 0x3c00));
    }
    /// f32 to f16 bits for normal numbers (test only).
    fn half_bits(v: f32) -> u16 {
        if v == 0.0 { return 0; }
        let b = v.to_bits();
        let s = ((b >> 16) & 0x8000) as u16;
        let e = ((b >> 23) & 0xff) as i32 - 127 + 15;
        let m = ((b >> 13) & 0x3ff) as u16;
        s | ((e as u16) << 10) | m
    }

    #[test]
    fn arquivo_ida_e_volta_e_erros() {
        let faces: Vec<u32> = (0..64 * 64 * 6).map(|i| i as u32).collect();
        let bytes = encode(64, &faces);
        assert_eq!(bytes.len(), 12 + 64 * 64 * 6 * 4);
        let (side, data) = decode(&bytes).unwrap();
        assert_eq!((side, data.len()), (64, 64 * 64 * 6 * 4));
        assert_eq!(u32::from_le_bytes(data[4..8].try_into().unwrap()), 1);
        assert!(decode(&bytes[..100]).unwrap_err().contains("wrong size"));
        assert!(decode(b"nada").is_err());
        assert_eq!(path("main", "sala"), "probes/main/sala.probe");
        assert_eq!(ReflectionProbe { resolution: 100, ..Default::default() }.side(), 128);
        assert_eq!(ReflectionProbe { resolution: 1000, ..Default::default() }.side(), 256);
    }

    /// Each face camera: right = forward x up has to be the direction where the cube's u grows (no mirror).
    #[test]
    fn faces_sem_espelho() {
        let cross = |a: V3, b: V3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        // u grows along: +X face -> cube -Z (world +Z), -X -> world -Z, +Y/-Y/+Z(cube) -> +X, -Z(cube) -> -X.
        let want = [[0.0, 0.0, 1.0], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]];
        for (i, (f, up)) in FACES.iter().enumerate() { assert_eq!(cross(*f, *up), want[i], "face {i}"); }
    }
}
