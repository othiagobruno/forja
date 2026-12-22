//! Images ready for the video card, shared by the engine and the phone build:
//! - the smaller versions of each image (mipmaps): the engine makes them when it loads a PNG or JPG, the build makes
//!   them before compressing. One rule for both, so a texture looks the same on the computer and on the phone;
//! - ASTC and BC7, the compressed formats that phones and computers read without unpacking. The blocks (made by astcenc
//!   and by bc7.rs) become a KTX2 file, which Bevy sends straight to the video card. In the app a texture stays at the path of the PNG (images/x.png) with an
//!   `images/x.png.meta` next to it that says "read this as KTX2": no script, scene or material changes. The images
//!   of a model become KTX2 files next to it, and models of the same folder share them. Made by `forja build`
//!   (forja_cli/src/textures.rs);
//! - the same blocks as the pixels of a PNG, for the images of screens (`sheet`): packed, they are smaller than the picture was.
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// How the pixels are packed. Every block takes 16 bytes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Packing {
    /// Phones: blocks of this width and height.
    Astc(u32, u32),
    /// Computers: blocks of 4 x 4 (bc7.rs).
    Bc7,
}
impl Packing {
    /// Width and height of a block.
    pub fn block(self) -> (u32, u32) { match self { Packing::Astc(w, h) => (w, h), Packing::Bc7 => (4, 4) } }
    /// VkFormat: in both tables of Vulkan, the pair plain/sRGB of each kind comes in a row (ASTC 4 x 4 = 157, BC7 = 145).
    fn vk_format(self, srgb: bool) -> Option<u32> {
        const SIZES: [(u32, u32); 14] = [(4, 4), (5, 4), (5, 5), (6, 5), (6, 6), (8, 5), (8, 6), (8, 8), (10, 5), (10, 6), (10, 8), (10, 10), (12, 10), (12, 12)];
        let first = match self { Packing::Astc(w, h) => 157 + 2 * SIZES.iter().position(|b| *b == (w, h))? as u32, Packing::Bc7 => 145 };
        Some(first + srgb as u32)
    }
    /// Number of this kind in the description of the data that goes inside a KTX2.
    fn color_model(self) -> u8 { match self { Packing::Astc(..) => 162, Packing::Bc7 => 134 } }
}

/// Sides of the ASTC blocks in use, the lightest first: 2, 3.6, 5.1 and 8 bits per pixel; RGBA without compression takes 32.
/// The image can have any size: past its right and bottom edges, the last blocks have pixels that nobody reads.
pub const BLOCKS: [u32; 4] = [8, 6, 5, 4];

/// How 4 pixels of one level turn into 1 pixel of the next.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum How {
    /// sRGB color: average in linear light.
    Color,
    /// sRGB color with holes (leaf, fence; `blend: "cutout"`): the same average, and every level keeps the same part solid as
    /// the full size. The number is the lowest alpha that is solid.
    Cut(u8),
    /// Linear values: plain average.
    Data,
    /// Normal map (linear RGB = direction): the 4 directions are averaged and made length 1 again, so a bumpy surface
    /// far away does not turn into short normals (dark dots in the shine).
    Normal,
    /// sRGB color of a screen: people look at it from the front, still and at its full size, so it may lose less than the color
    /// of a 3D object.
    Screen,
}
impl How {
    /// A color with holes where the alpha is below `cut`, 0 to 1 (0 = no holes).
    pub fn cut(cut: f32) -> Self { if cut > 0.0 { Self::Cut((cut * 255.0).ceil().clamp(1.0, 255.0) as u8) } else { Self::Color } }
    /// A color: the video card brings it to linear light when it reads it.
    pub fn srgb(self) -> bool { matches!(self, Self::Color | Self::Cut(_) | Self::Screen) }
    /// One image for two uses. A color that something else cuts is a cut image. None = they ask for different things.
    pub fn and(self, other: Self) -> Option<Self> {
        match (self, other) {
            (Self::Color, c @ Self::Cut(_)) | (c @ Self::Cut(_), Self::Color) => Some(c),
            (Self::Cut(a), Self::Cut(b)) => Some(Self::Cut(a.min(b))),
            (a, b) => (a == b).then_some(a),
        }
    }
}

/// Side of the next level.
pub fn half(v: usize) -> usize { (v / 2).max(1) }

/// Size of every level, from the full one down to 1 x 1.
pub fn level_sizes(w: usize, h: usize) -> impl Iterator<Item = (usize, usize)> {
    std::iter::successors(Some((w, h)), |&(w, h)| (w > 1 || h > 1).then(|| (half(w), half(h))))
}

/// `data` has the pixels of the full size (RGBA, 8 bits) and gets room for every level.
pub fn grow_levels(data: &mut Vec<u8>, w: usize, h: usize) {
    data.truncate(w * h * 4);
    data.resize(level_sizes(w, h).map(|(w, h)| w * h * 4).sum(), 0);
}

/// Makes every level after `ready` (0 = only the full size is there), each from the one before.
pub fn fill_levels(data: &mut [u8], w: usize, h: usize, how: How, ready: usize) {
    let mut at = 0;
    for (n, (w, h)) in level_sizes(w, h).enumerate() {
        let next = at + w * h * 4;
        if n >= ready && (w > 1 || h > 1) {
            let (from, to) = data.split_at_mut(next);
            shrink(&from[at..], (w, h), &mut to[..half(w) * half(h) * 4], 0, how);
        }
        at = next;
    }
    if let How::Cut(alpha) = how { keep_holes(data, w, h, alpha); }
}

/// The part of a cut image that is solid (alpha from `cut` up) stays the same in every level. Nothing to do without holes, or
/// with nothing but holes.
fn keep_holes(data: &mut [u8], w: usize, h: usize, cut: u8) {
    let (full, mut rest) = data.split_at_mut(w * h * 4);
    let solid = full.as_chunks::<4>().0.iter().filter(|p| p[3] >= cut).count();
    if solid == 0 || solid == w * h { return; }
    let part = solid as f32 / (w * h) as f32;
    for (w, h) in level_sizes(w, h).skip(1) {
        let (level, next) = rest.split_at_mut(w * h * 4);
        keep_solid(level, w, part, cut);
        rest = next;
    }
}
/// A leaf averaged with the hole beside it goes below the cut, so far away a tree would lose its leaves: the alpha of the whole
/// level is multiplied until `part` of it passes the cut again. Where the pattern is so small that the level is flat (a fence
/// far away), it would pass whole or not at all: only some of the equal pixels pass then, evenly spread. `w` = pixels in a row.
fn keep_solid(level: &mut [u8], w: usize, part: f32, cut: u8) {
    let px = level.as_chunks_mut::<4>().0;
    let want = ((px.len() as f32 * part).round() as usize).max(1);
    let mut count = [0usize; 256];
    for p in px.iter() { count[p[3] as usize] += 1; }
    // The alpha that this many pixels reach becomes the cut.
    let mut seen = 0;
    let at = (1..256).rev().find(|a| { seen += count[*a]; seen >= want }).unwrap_or(1);
    let k = cut as f32 / at as f32;
    let mut same: Vec<usize> = if seen * 2 > want * 3 { (0..px.len()).filter(|i| px[*i][3] as usize == at).collect() } else { vec![] };
    for p in px.iter_mut() { p[3] = (p[3] as f32 * k).round().min(255.0) as u8; }
    if same.is_empty() { return; }
    let stay = want - (seen - count[at]);
    same.select_nth_unstable_by_key(stay, |i| turn(i % w, i / w));
    for (n, i) in same.into_iter().enumerate() { px[i][3] = if n < stay { 255 } else { 0 }; }
}
/// The order in which equal pixels become solid: an 8 by 8 pattern (Bayer) in which any number of them is evenly spread. Between
/// two squares of the pattern, any order.
fn turn(x: usize, y: usize) -> u64 {
    let rank = (0..3).fold(0, |v, k| v << 2 | ((x ^ y) >> k & 1) << 1 | (y >> k & 1)) as u64;
    let square = (x as u64 / 8).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (y as u64 / 8).wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
    rank << 58 | (square ^ square >> 29).wrapping_mul(0x94d0_49bb_1331_11eb) >> 6
}

/// Each 2 x 2 block of `from` (a level of w x h) becomes 1 pixel of `out`, which holds rows of the next level from
/// `first` on. With an odd side the last column or row is left out, as video cards do.
pub fn shrink(from: &[u8], (w, h): (usize, usize), out: &mut [u8], first: usize, how: How) {
    for (y, row) in out.chunks_exact_mut(half(w) * 4).enumerate() {
        let y = (first + y) * 2;
        let (a, b) = (&from[y * w * 4..][..w * 4], &from[(y + 1).min(h - 1) * w * 4..][..w * 4]);
        // 1 pixel wide: the column counts twice.
        if w == 1 { line(&[a, a].concat(), &[b, b].concat(), row, how); } else { line(a, b, row, how); }
    }
}
fn line(a: &[u8], b: &[u8], out: &mut [u8], how: How) {
    let (lin, back) = tables();
    for ((a, b), o) in a.as_chunks::<8>().0.iter().zip(b.as_chunks::<8>().0).zip(out.as_chunks_mut::<4>().0) {
        let four = |c: usize| [a[c], a[c + 4], b[c], b[c + 4]];
        let plain = |c: usize| ((four(c).map(u32::from).iter().sum::<u32>() + 2) / 4) as u8;
        let light = |c: usize| back[((four(c).map(|v| lin[v as usize] as u32).iter().sum::<u32>() + 2) / 4) as usize];
        *o = match how {
            How::Color | How::Cut(_) | How::Screen => [light(0), light(1), light(2), plain(3)],
            How::Data => [plain(0), plain(1), plain(2), plain(3)],
            How::Normal => {
                let v: [f32; 3] = std::array::from_fn(|c| four(c).map(f32::from).iter().sum::<f32>() / 127.5 - 4.0);
                let k = 1.0 / (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                let v = if k.is_finite() { v.map(|v| v * k) } else { [0.0, 0.0, 1.0] };
                let [x, y, z] = v.map(|v| ((v + 1.0) * 127.5).round().clamp(0.0, 255.0) as u8);
                [x, y, z, plain(3)]
            }
        };
    }
}

/// sRGB byte -> linear light in 65536 steps, and back.
fn tables() -> &'static ([u16; 256], Box<[u8]>) {
    static T: OnceLock<([u16; 256], Box<[u8]>)> = OnceLock::new();
    T.get_or_init(|| {
        let lin = std::array::from_fn(|v| {
            let c = v as f32 / 255.0;
            ((if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }) * 65535.0).round() as u16
        });
        let back = (0..65536).map(|v| {
            let x = v as f32 / 65535.0;
            let c = if x <= 0.0031308 { x * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 };
            (c * 255.0).round().clamp(0.0, 255.0) as u8
        }).collect();
        (lin, back)
    })
}

/// `.meta` do Bevy ao lado da textura: o leitor de imagem le o arquivo como KTX2 (o nome continua .png).
/// O formato e o do `AssetMeta` do Bevy 0.20; o teste do forja_runtime confere que o Bevy aceita.
pub fn meta(srgb: bool) -> String {
    format!(r#"(
    meta_format_version: "1.0",
    asset: Load(
        loader: "bevy_image::image_loader::ImageLoader",
        settings: (
            format: Format(Ktx2),
            texture_format: None,
            is_srgb: {srgb},
            sampler: Default,
            asset_usage: ("MAIN_WORLD | RENDER_WORLD"),
        ),
    ),
)
"#)
}

/// Le o cabecalho do .astc do astcenc: (bloco, largura, altura) e os blocos.
/// Bloco, largura, altura e os blocos de um .astc.
pub type Astc<'a> = ((u32, u32), u32, u32, &'a [u8]);
pub fn parse_astc(b: &[u8]) -> Result<Astc<'_>, String> {
    if b.len() < 16 || b[0..4] != [0x13, 0xAB, 0xA1, 0x5C] { return Err("invalid .astc file".into()); }
    let n3 = |i: usize| b[i] as u32 | (b[i + 1] as u32) << 8 | (b[i + 2] as u32) << 16;
    let (bw, bh, bd) = (b[4] as u32, b[5] as u32, b[6] as u32);
    let (w, h, d) = (n3(7), n3(10), n3(13));
    if bd != 1 || d != 1 { return Err("3D textures are not supported".into()); }
    let need = w.div_ceil(bw) as usize * h.div_ceil(bh) as usize * 16;
    let data = &b[16..];
    if data.len() != need { return Err(format!("the .astc file is cut short: {} bytes, expected {need}", data.len())); }
    Ok(((bw, bh), w, h, data))
}

/// KTX2 com um nivel, sem supercompressao, a partir do .astc do astcenc.
pub fn ktx2_from_astc(astc: &[u8], srgb: bool) -> Result<Vec<u8>, String> { ktx2_from_levels(&[astc], srgb) }

/// KTX2 with every level, from the .astc files of astcenc: `levels[0]` is the full size, each next one half the side.
pub fn ktx2_from_levels(levels: &[&[u8]], srgb: bool) -> Result<Vec<u8>, String> {
    let parsed: Vec<Astc> = levels.iter().map(|l| parse_astc(l)).collect::<Result<_, _>>()?;
    let Some(&(block, w, h, _)) = parsed.first() else { return Err("no ASTC level".into()) };
    for (i, (b, lw, lh, _)) in parsed.iter().enumerate() {
        if *b != block || *lw != (w >> i).max(1) || *lh != (h >> i).max(1) { return Err(format!("mip level {i} is {lw}x{lh}, expected {}x{}", (w >> i).max(1), (h >> i).max(1))); }
    }
    ktx2(Packing::Astc(block.0, block.1), (w, h), &parsed.iter().map(|p| p.3).collect::<Vec<_>>(), srgb)
}

/// KTX2 without extra packing, from the blocks of each level (the full size first, minimum side 1). In the file the data
/// goes from the smallest level to the biggest, at multiples of 16 bytes, as the KTX2 rules ask.
pub fn ktx2(packing: Packing, (w, h): (u32, u32), levels: &[&[u8]], srgb: bool) -> Result<Vec<u8>, String> {
    let block = packing.block();
    for (i, l) in levels.iter().enumerate() {
        let need = (w >> i).max(1).div_ceil(block.0) as usize * (h >> i).max(1).div_ceil(block.1) as usize * 16;
        if l.len() != need { return Err(format!("mip level {i} has {} bytes, expected {need}", l.len())); }
    }
    let n = levels.len() as u32;
    let vk = packing.vk_format(srgb).ok_or_else(|| format!("ASTC block {}x{} does not exist", block.0, block.1))?;
    let mut o: Vec<u8> = vec![0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A];
    let u32le = |o: &mut Vec<u8>, v: u32| o.extend_from_slice(&v.to_le_bytes());
    let u64le = |o: &mut Vec<u8>, v: u64| o.extend_from_slice(&v.to_le_bytes());
    // vkFormat, typeSize, largura, altura, profundidade, camadas, faces, niveis, supercompressao
    for v in [vk, 1, w, h, 0, 0, 1, n, 0] { u32le(&mut o, v); }
    // Descritor (DFD) basico: 4 bytes de tamanho total + um bloco de 24 + 16 (uma amostra), depois do
    // indice dos niveis (24 bytes cada).
    let dfd_at: u32 = 80 + 24 * n;
    const DFD_LEN: u32 = 4 + 24 + 16;
    for v in [dfd_at, DFD_LEN, 0, 0] { u32le(&mut o, v); }
    u64le(&mut o, 0);
    u64le(&mut o, 0);
    // Onde cada nivel comeca: o menor primeiro no arquivo.
    let mut at = (dfd_at + DFD_LEN).div_ceil(16) as u64 * 16;
    let mut offsets = vec![0u64; levels.len()];
    for i in (0..levels.len()).rev() { offsets[i] = at; at = (at + levels[i].len() as u64).div_ceil(16) * 16; }
    // Nivel i: onde comeca, tamanho, tamanho sem supercompressao.
    for (i, l) in levels.iter().enumerate() { for v in [offsets[i], l.len() as u64, l.len() as u64] { u64le(&mut o, v); } }
    u32le(&mut o, DFD_LEN);
    u32le(&mut o, 0); // vendorId 0, descriptorType 0
    u32le(&mut o, 2 | (40 << 16)); // versao 2, tamanho do bloco 40
    // modelo de cor (162 = ASTC, 134 = BC7), primarias BT.709, transferencia sRGB (2) ou linear (1), sem flags
    o.extend_from_slice(&[packing.color_model(), 1, if srgb { 2 } else { 1 }, 0]);
    o.extend_from_slice(&[(block.0 - 1) as u8, (block.1 - 1) as u8, 0, 0]);
    o.extend_from_slice(&[16, 0, 0, 0, 0, 0, 0, 0]); // bytes por plano
    // Amostra: bits 0..127, canal 0, posicao 0, de 0 a 0xFFFFFFFF.
    u32le(&mut o, 127 << 16);
    u32le(&mut o, 0);
    u32le(&mut o, 0);
    u32le(&mut o, u32::MAX);
    for i in (0..levels.len()).rev() { o.resize(offsets[i] as usize, 0); o.extend_from_slice(levels[i]); }
    Ok(o)
}

/// First bytes of a PNG that has blocks in the place of its pixels.
const SHEET: [u8; 10] = *b"forja/tex1";
/// Pixels in each row of that PNG.
pub const SHEET_ROW: usize = 4096;

/// The blocks of an image (every level, the full size first) as the pixels of a PNG (RGBA, rows of `SHEET_ROW`): 4 pixels are 1
/// block, and the first block says what the others are.
///
/// Most images of screens are flat or empty: their PNG is small, and a KTX2 of the same picture up to 10 times bigger. A PNG packs
/// the blocks too, and the app stays the same size or smaller. The file is still a PNG at the path of the original, so it needs
/// no `.meta`; `open_sheet` finds the blocks in what comes out of it.
pub fn sheet(packing: Packing, (w, h): (u32, u32), blocks: &[u8]) -> Vec<u8> {
    let side = match packing { Packing::Bc7 => 0, Packing::Astc(side, _) => side as u8 };
    let mut o = Vec::with_capacity((16 + blocks.len()).next_multiple_of(SHEET_ROW * 4));
    o.extend_from_slice(&SHEET);
    o.extend_from_slice(&[side, 0]);
    for v in [w, h] { o.extend_from_slice(&(v as u16).to_le_bytes()); }
    o.extend_from_slice(blocks);
    o.resize(o.len().next_multiple_of(SHEET_ROW * 4), 0);
    o
}
/// The pixels of a PNG that `sheet` made become only its blocks. Says how they are packed and the size of the image; it has every
/// level. Any other picture stays as it is.
pub fn open_sheet(pixels: &mut Vec<u8>) -> Option<(Packing, (u32, u32))> {
    let head: [u8; 16] = *pixels.first_chunk()?;
    if !head.starts_with(&SHEET) { return None; }
    let packing = match head[10] { 0 => Packing::Bc7, side if BLOCKS.contains(&(side as u32)) => Packing::Astc(side as u32, side as u32), _ => return None };
    let [w, h] = [12, 14].map(|i| u16::from_le_bytes([head[i], head[i + 1]]) as usize);
    let side = packing.block().0 as usize;
    let len: usize = level_sizes(w, h).map(|(w, h)| w.div_ceil(side) * h.div_ceil(side) * 16).sum();
    if w * h == 0 || pixels.len() < 16 + len { return None; }
    pixels.truncate(16 + len);
    pixels.drain(..16);
    Some((packing, (w as u32, h as u32)))
}

/// Quantos niveis de mipmap tem uma textura w x h (ate 1 x 1).
pub fn mip_count(w: u32, h: u32) -> u32 { 32 - w.max(h).max(1).leading_zeros() }

/// Bytes on the video card with every level: (RGBA without compression, packed in blocks of this side).
pub fn gpu_bytes(w: u32, h: u32, block: u32) -> (u64, u64) {
    (0..mip_count(w, h)).map(|i| ((w >> i).max(1), (h >> i).max(1)))
        .fold((0, 0), |a, (w, h)| (a.0 + w as u64 * h as u64 * 4, a.1 + w.div_ceil(block) as u64 * h.div_ceil(block) as u64 * 16))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// .astc de 13 x 7 pixels em 6x6: 3 x 2 blocos.
    pub fn sample() -> Vec<u8> {
        let mut b = vec![0x13, 0xAB, 0xA1, 0x5C, 6, 6, 1, 13, 0, 0, 7, 0, 0, 1, 0, 0];
        b.extend(std::iter::repeat_n(0xFC, 6 * 16));
        b
    }
    #[test]
    fn astc_vira_ktx2() {
        let k = ktx2_from_astc(&sample(), true).unwrap();
        assert_eq!(&k[0..12], &[0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A]);
        assert_eq!(u32::from_le_bytes(k[12..16].try_into().unwrap()), 166, "ASTC_6x6_SRGB_BLOCK");
        assert_eq!(k.len() % 16, 0);
        assert_eq!(k.len(), 160 + 96);
        assert_eq!(Packing::Astc(4, 4).vk_format(false), Some(157));
        assert_eq!(Packing::Astc(12, 12).vk_format(true), Some(184));
        assert_eq!((Packing::Astc(7, 7).vk_format(true), Packing::Bc7.vk_format(false), Packing::Bc7.vk_format(true)), (None, Some(145), Some(146)));
        assert!(ktx2_from_astc(&sample()[..40], true).is_err(), "cortado");
    }
    /// The blocks come back from the pixels of a PNG as they went, and no picture is taken for one of these.
    #[test]
    fn blocks_as_the_pixels_of_a_png() {
        for (packing, w, h) in [(Packing::Bc7, 300, 7), (Packing::Astc(8, 8), 1, 1), (Packing::Astc(5, 5), 8192, 13), (Packing::Astc(4, 4), 256, 256)] {
            let side = packing.block().0;
            let blocks: Vec<u8> = (0..(0..mip_count(w, h)).map(|i| (w >> i).max(1).div_ceil(side) * (h >> i).max(1).div_ceil(side) * 16).sum::<u32>()).map(|i| (i % 251) as u8).collect();
            let mut px = sheet(packing, (w, h), &blocks);
            assert_eq!(px.len() % (SHEET_ROW * 4), 0);
            let whole = px.clone();
            assert_eq!((open_sheet(&mut px), px == blocks), (Some((packing, (w, h))), true), "{packing:?} {w} x {h}");
            // Cut short, with a block that no card reads, or a picture: as it was.
            for mut other in [whole[..16 + blocks.len() - 1].to_vec(), { let mut o = whole.clone(); o[10] = 7; o }, vec![255; 64], vec![1; 8]] {
                let was = other.clone();
                assert_eq!((open_sheet(&mut other), other == was), (None, true));
            }
        }
    }
    /// .astc de w x h em blocos 4x4, cheio com `fill`.
    fn astc4(w: u32, h: u32, fill: u8) -> Vec<u8> {
        let mut b = vec![0x13, 0xAB, 0xA1, 0x5C, 4, 4, 1, w as u8, 0, 0, h as u8, 0, 0, 1, 0, 0];
        b.extend(std::iter::repeat_n(fill, (w.div_ceil(4) * h.div_ceil(4) * 16) as usize));
        b
    }
    /// Cadeia de mipmaps no KTX2: niveis no cabecalho, indice do maior para o menor, dados do menor para o maior.
    #[test]
    fn ktx2_with_mip_chain() {
        let lv: Vec<Vec<u8>> = [(16, 8), (8, 4), (4, 2), (2, 1), (1, 1)].iter().enumerate().map(|(i, &(w, h))| astc4(w, h, i as u8 + 1)).collect();
        let refs: Vec<&[u8]> = lv.iter().map(Vec::as_slice).collect();
        let k = ktx2_from_levels(&refs, true).unwrap();
        let u32at = |i: usize| u32::from_le_bytes(k[i..i + 4].try_into().unwrap());
        let u64at = |i: usize| u64::from_le_bytes(k[i..i + 8].try_into().unwrap());
        assert_eq!((u32at(12), u32at(20), u32at(24), u32at(40)), (157 + 1, 16, 8, 5), "ASTC 4x4 sRGB, 16 x 8, 5 niveis");
        let levels: Vec<(u64, u64)> = (0..5).map(|i| (u64at(80 + 24 * i), u64at(88 + 24 * i))).collect();
        assert_eq!(levels.iter().map(|l| l.1).collect::<Vec<_>>(), [128, 32, 16, 16, 16]);
        assert!(levels.windows(2).all(|w| w[0].0 > w[1].0) && levels.iter().all(|l| l.0 % 16 == 0), "{levels:?}");
        for (i, (at, len)) in levels.iter().enumerate() { assert!(k[*at as usize..(*at + *len) as usize].iter().all(|b| *b == i as u8 + 1), "nivel {i}"); }
        assert_eq!(k.len() as u64, levels[0].0 + 128);
        assert!(ktx2_from_levels(&[&lv[0], &lv[2]], true).unwrap_err().contains("expected 8x4"));
        assert_eq!((mip_count(1024, 512), mip_count(1, 1), mip_count(13, 7)), (11, 1, 4));
        assert_eq!((gpu_bytes(4, 4, 4), gpu_bytes(16, 8, 8)), ((64 + 16 + 4, 48), ((128 + 32 + 8 + 2 + 1) * 4, (2 + 1 + 1 + 1 + 1) * 16)));
        assert!(ktx2(Packing::Astc(8, 8), (16, 8), &[&[0; 32], &[0; 32]], true).unwrap_err().contains("level 1 has 32 bytes, expected 16"));
        assert_eq!(u32::from_le_bytes(ktx2(Packing::Astc(8, 8), (8, 8), &[&[0; 16]], false).unwrap()[12..16].try_into().unwrap()), 171, "ASTC_8x8_UNORM_BLOCK");
    }
}
