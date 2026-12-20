//! Smaller versions (mipmaps) of the textures of 3D objects.
//!
//! - **Why:** without mipmaps, each far pixel picks one random texel of the texture: asphalt, stone sidewalks and sand
//!   "rain" in black and white and shimmer (grainy image), and a car's normal map gives black dots on the paint. With
//!   them, far away the video card reads the right smaller version, already averaged.
//! - **Which images:** any image used by a 3D material (models' .glb/.gltf textures, the `texture` of shapes and
//!   materials, project shaders, cloth, decals); the terrain makes its own (terrain.rs). Not UI images, particles or
//!   `pixel_art` images. A shader texture used as a table (palette, ramp) is read with `tex_<name>_level(uv, 0.0)`,
//!   which always reads the full image.
//! - **How:** made once when the image arrives (2 x 2 average in linear light, level by level; normal maps average the
//!   directions and renormalize), then go to the video card with the image; the copy in RAM is dropped as for any
//!   image (thrift.rs). Images that already have levels (KTX2 made by the phone build) keep theirs.
//! - **Angled filter (anisotropic):** 4x on medium, 8x on high, off on low: without it, mipmaps blur a floor seen
//!   almost from the side (the street ahead of the car). Read by the video card.
//! - **Cost:** about a third more video memory for these textures; the cores share the work when the images arrive, and
//!   nothing per frame on the CPU. Numbers in docs/EFFECTS.md ("Mipmaps on every 3D texture").
//! - `FORJA_X_SEM_MIPS=1` leaves the textures as before and `FORJA_X_SEM_ANISO=1` turns the angled filter off, only to
//!   measure and photograph the difference;
//!   `FORJA_X_MIPS_TEMPO=1` writes the time spent on stderr.
use crate::*;
use bevy::{
    asset::AssetEventSystems,
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    render::render_resource::TextureFormat,
    tasks::ComputeTaskPool,
};
use std::{collections::HashSet, sync::OnceLock};

pub fn plugin(app: &mut App) { app.add_systems(PostUpdate, made.after(AssetEventSystems)); }

#[allow(clippy::too_many_arguments)] // Bevy system: each parameter is a resource
fn made(mut ev: MessageReader<AssetEvent<Image>>, mut all: ResMut<Assets<Image>>, mats: Res<Assets<StandardMaterial>>, server: Option<Res<AssetServer>>,
        needs: Res<crate::thrift::Needs>, q: Option<Res<visual::QualityLevel>>, off: Local<OnceLock<(bool, bool)>>) {
    if ev.is_empty() { return; }
    let Some(server) = server else { ev.clear(); return };
    let (no_mips, no_aniso) = *off.get_or_init(|| (std::env::var_os("FORJA_X_SEM_MIPS").is_some(), std::env::var_os("FORJA_X_SEM_ANISO").is_some()));
    if no_mips { ev.clear(); return; }
    let aniso = if no_aniso { 1 } else { anisotropy(q.map_or(core::Quality::High, |q| q.0)) };
    let ids: HashSet<AssetId<Image>> = ev.read().filter_map(|e| match e { AssetEvent::Added { id } | AssetEvent::Modified { id } => Some(*id), _ => None }).collect();
    // Images that 3D materials use, and which of them are normal maps (only looked at when images arrive).
    let (mut used, mut normal) = (HashSet::new(), HashSet::new());
    for (_, m) in mats.iter() {
        for t in [&m.base_color_texture, &m.emissive_texture, &m.metallic_roughness_texture, &m.occlusion_texture].into_iter().flatten() { used.insert(t.id()); }
        if let Some(t) = &m.normal_map_texture { used.insert(t.id()); normal.insert(t.id()); }
    }
    let (start, mut n) = (std::time::Instant::now(), 0);
    let mut work = vec![];
    for id in ids {
        let Some(path) = server.get_path(id) else { continue };
        let file = path.path().to_string_lossy().replace('\\', "/");
        let model = path.label().is_some() && (file.ends_with(".glb") || file.ends_with(".gltf"));
        let asked = path.label().is_none() && needs.mips.contains(&file);
        if !(model || asked || used.contains(&id)) || (path.label().is_none() && needs.sharp.contains(&file)) { continue; }
        // Without an event: it still goes to the video card in this frame.
        let Some(i) = all.get_mut_untracked(id) else { continue };
        // A model that asks for hard pixels (nearest) stays as it is.
        if let ImageSampler::Descriptor(d) = &i.sampler && d.mag_filter == ImageFilterMode::Nearest { continue; }
        work.push((id, Pixels::take(i, normal.contains(&id))));
    }
    fill(work.iter_mut().filter_map(|w| w.1.as_mut()).collect());
    for (id, p) in work {
        let Some(i) = all.get_mut_untracked(id) else { continue };
        if let Some(p) = p { p.put(i); }
        // Already with levels (KTX2 from the phone build): only the filter.
        if i.texture_descriptor.mip_level_count > 1 { i.sampler = smooth(&i.sampler, aniso); n += 1; }
    }
    if n > 0 {
        let ms = start.elapsed().as_secs_f64() * 1e3;
        bevy::log::info!("mipmaps: {n} textures in {ms:.1} ms");
        // FORJA_X_MIPS_TEMPO=1: the same line on stderr (forja run keeps it in .forja/run/log.txt), to measure loading.
        if std::env::var_os("FORJA_X_MIPS_TEMPO").is_some() { eprintln!("mipmaps: {n} textures in {ms:.1} ms"); }
    }
}

/// Angled filter (anisotropic) per quality: off on low, 4x on medium, 8x on high. Keeps a floor seen almost from the
/// side sharp: with mipmaps alone it blurs along the view.
pub fn anisotropy(q: core::Quality) -> u16 {
    match q { core::Quality::Low => 1, core::Quality::Medium => 4, core::Quality::High => 8 }
}

/// The same way of reading (edges repeat or stretch), reading between levels too, with the angled filter.
fn smooth(s: &ImageSampler, aniso: u16) -> ImageSampler {
    let d = match s { ImageSampler::Descriptor(d) => d.clone(), ImageSampler::Default => ImageSamplerDescriptor::linear() };
    ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Linear, min_filter: ImageFilterMode::Linear, mipmap_filter: ImageFilterMode::Linear, anisotropy_clamp: aniso.max(1), ..d
    })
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

/// How 4 pixels turn into 1.
#[derive(Clone, Copy)]
enum How {
    /// sRGB color: average in linear light.
    Color,
    /// Linear values: plain average.
    Data,
    /// Normal map (linear RGB = direction): the 4 directions are averaged and made length 1 again, so a bumpy surface
    /// far away does not turn into short normals (dark dots in the shine).
    Normal,
}

/// Side of the next level.
fn half(v: usize) -> usize { (v / 2).max(1) }

/// Pixels of an image (RGBA, 8 bits), out of it while the cores make the smaller versions.
struct Pixels { data: Vec<u8>, w: usize, h: usize, how: How }
impl Pixels {
    /// None when there is nothing to make: another format, levels already there, 1 pixel, or no pixels in RAM.
    fn take(i: &mut Image, normal: bool) -> Option<Self> {
        let how = match i.texture_descriptor.format {
            TextureFormat::Rgba8UnormSrgb => How::Color,
            TextureFormat::Rgba8Unorm => if normal { How::Normal } else { How::Data },
            _ => return None,
        };
        let s = i.texture_descriptor.size;
        let (w, h) = (s.width as usize, s.height as usize);
        if i.texture_descriptor.mip_level_count > 1 || s.depth_or_array_layers > 1 || w.max(h) < 2 || i.data.as_ref()?.len() < w * h * 4 { return None; }
        Some(Self { data: i.data.take()?, w, h, how })
    }
    fn put(self, i: &mut Image) {
        i.texture_descriptor.mip_level_count = core::texture::mip_count(self.w as u32, self.h as u32);
        i.data = Some(self.data);
    }
    /// Room for every level, down to 1 pixel.
    fn grow(&mut self) {
        let (mut w, mut h, mut bytes) = (self.w, self.h, self.w * self.h * 4);
        self.data.truncate(bytes);
        while w > 1 || h > 1 { (w, h) = (half(w), half(h)); bytes += w * h * 4; }
        self.data.resize(bytes, 0);
    }
    /// The third level and the next ones, each from the one before.
    fn rest(&mut self) {
        let (mut at, mut w, mut h) = (self.w * self.h * 4, half(self.w), half(self.h));
        while w > 1 || h > 1 {
            let next = at + w * h * 4;
            let (from, to) = self.data.split_at_mut(next);
            shrink(&from[at..], (w, h), &mut to[..half(w) * half(h) * 4], 0, self.how);
            (at, w, h) = (next, half(w), half(h));
        }
    }
}

/// Rows of the second level that each core takes at a time.
const BAND: usize = 64;

/// Makes the smaller versions of all these images. The second level is 3/4 of the work, so it is cut in bands: one big
/// image does not wait for a single core.
fn fill(mut all: Vec<&mut Pixels>) {
    for p in &mut all { p.grow(); }
    share(all.iter_mut().flat_map(|p| {
        let (w, h, how) = (p.w, p.h, p.how);
        let (full, small) = p.data.split_at_mut(w * h * 4);
        let full = &*full;
        small[..half(w) * half(h) * 4].chunks_mut(BAND * half(w) * 4).enumerate().map(move |(n, out)| move || shrink(full, (w, h), out, n * BAND, how))
    }));
    share(all.iter_mut().map(|p| || p.rest()));
}

/// Runs everything on the engine's cores and waits. Without them (a test with no engine), one after the other.
fn share<'a>(work: impl Iterator<Item = impl FnOnce() + Send + 'a>) {
    match ComputeTaskPool::try_get() {
        Some(pool) => { pool.scope(|s| for f in work { s.spawn(async move { f() }); }); }
        None => for f in work { f(); },
    }
}

/// Each 2 x 2 block of `from` (a level of w x h) becomes 1 pixel of `out`, which holds rows of the next level from
/// `first` on. With an odd side the last column or row is left out, as video cards do.
fn shrink(from: &[u8], (w, h): (usize, usize), out: &mut [u8], first: usize, how: How) {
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
            How::Color => [light(0), light(1), light(2), plain(3)],
            How::Data => [plain(0), plain(1), plain(2), plain(3)],
            How::Normal => {
                let v = Vec3::from_array(std::array::from_fn(|c| four(c).map(f32::from).iter().sum::<f32>() / 127.5 - 4.0)).try_normalize().unwrap_or(Vec3::Z);
                let [x, y, z] = v.to_array().map(|v| ((v + 1.0) * 127.5).round().clamp(0.0, 255.0) as u8);
                [x, y, z, plain(3)]
            }
        };
    }
}

/// 2 x 2 average in linear light, level by level, down to 1 pixel (RGBA 8 bits, sRGB or linear). Other formats and
/// images that already have levels stay as they are.
pub fn chain(i: &mut Image) { chain_with(i, false) }
fn chain_with(i: &mut Image, normal: bool) {
    let Some(mut p) = Pixels::take(i, normal) else { return };
    fill(vec![&mut p]);
    p.put(i);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{asset::RenderAssetUsages, render::render_resource::{Extent3d, TextureDimension}};

    fn img(w: u32, h: u32, px: impl Fn(u32, u32) -> [u8; 4], f: TextureFormat) -> Image {
        let data: Vec<u8> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).flat_map(|(x, y)| px(x, y)).collect();
        Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, data, f, RenderAssetUsages::all())
    }

    /// A black and white checker becomes middle gray far away: in linear light (sRGB 188), not 128 (too dark).
    #[test]
    fn xadrez_vira_cinza_na_luz_certa() {
        let mut i = img(8, 4, |x, y| if (x + y) % 2 == 0 { [255; 4] } else { [0, 0, 0, 255] }, TextureFormat::Rgba8UnormSrgb);
        chain(&mut i);
        assert_eq!(i.texture_descriptor.mip_level_count, 4, "8x4, 4x2, 2x1, 1x1");
        let d = i.data.as_ref().unwrap();
        assert_eq!(d.len(), (32 + 8 + 2 + 1) * 4);
        assert_eq!(&d[32 * 4..32 * 4 + 4], &[188, 188, 188, 255]);
        // Linear data (normal maps) is a plain average.
        let mut n = img(2, 2, |x, _| if x == 0 { [255, 128, 0, 255] } else { [0, 128, 255, 255] }, TextureFormat::Rgba8Unorm);
        chain(&mut n);
        assert_eq!(&n.data.as_ref().unwrap()[16..20], &[128, 128, 128, 255]);
        // Odd sizes reach 1 x 1; images that already have levels or other formats stay.
        let mut o = img(5, 3, |_, _| [10; 4], TextureFormat::Rgba8UnormSrgb);
        chain(&mut o);
        assert_eq!(o.texture_descriptor.mip_level_count, 3, "5x3, 2x1, 1x1");
        let mut f = img(2, 2, |_, _| [0; 4], TextureFormat::Bgra8UnormSrgb);
        chain(&mut f);
        assert_eq!(f.texture_descriptor.mip_level_count, 1);
    }

    /// Repeat (texture_tile) is kept; filters become linear, between levels too, with the quality's angled filter.
    #[test]
    fn filtro_mantem_a_repeticao() {
        let r = ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: bevy::image::ImageAddressMode::Repeat, ..ImageSamplerDescriptor::nearest() });
        let ImageSampler::Descriptor(d) = smooth(&r, anisotropy(core::Quality::Medium)) else { panic!() };
        assert_eq!(d.address_mode_u, bevy::image::ImageAddressMode::Repeat);
        assert_eq!((d.min_filter, d.mipmap_filter, d.anisotropy_clamp), (ImageFilterMode::Linear, ImageFilterMode::Linear, 4));
        assert_eq!(anisotropy(core::Quality::Low), 1);
    }

    /// Two normals tilted to opposite sides average to straight up with length 1 (plain average: length 0.7, darker).
    #[test]
    fn normal_volta_a_ter_tamanho_1() {
        let tilt = |s: f32| { let k = std::f32::consts::FRAC_1_SQRT_2; let v = Vec3::new(s * k, 0.0, k); [((v.x + 1.0) * 127.5) as u8, 128, ((v.z + 1.0) * 127.5) as u8, 255] };
        let mut n = img(2, 2, |x, _| if x == 0 { tilt(1.0) } else { tilt(-1.0) }, TextureFormat::Rgba8Unorm);
        chain_with(&mut n, true);
        let p = &n.data.as_ref().unwrap()[16..20];
        let v = Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32) / 127.5 - 1.0;
        assert!((v.length() - 1.0).abs() < 0.02 && v.z > 0.98, "{v}");
    }

    /// The same levels whether one core makes them or several share bands and images: sizes that do not fill a band,
    /// odd sides, 1 pixel wide, 1 pixel tall.
    #[test]
    fn shared_work_gives_the_same_levels() {
        let sizes = [(300, 517), (1, 9), (9, 1), (64, 256), (2, 2)];
        for f in [TextureFormat::Rgba8UnormSrgb, TextureFormat::Rgba8Unorm] {
            for normal in [false, true] {
                let mut all: Vec<Image> = sizes.iter().map(|&(w, h)| img(w, h, |x, y| [(x * 7 + y) as u8, (y * 3) as u8, (x ^ y) as u8, (x + y) as u8], f)).collect();
                // One core, level by level, row by row.
                let alone: Vec<Vec<u8>> = all.iter().zip(sizes).map(|(i, (w, h))| {
                    let (mut out, mut from, mut w, mut h) = (i.data.clone().unwrap(), i.data.clone().unwrap(), w as usize, h as usize);
                    let how = Pixels::take(&mut i.clone(), normal).unwrap().how;
                    while w > 1 || h > 1 {
                        let mut next = vec![0; half(w) * half(h) * 4];
                        for (y, row) in next.chunks_exact_mut(half(w) * 4).enumerate() { shrink(&from, (w, h), row, y, how); }
                        out.extend_from_slice(&next);
                        (from, w, h) = (next, half(w), half(h));
                    }
                    out
                }).collect();
                ComputeTaskPool::get_or_init(|| bevy::tasks::TaskPoolBuilder::new().num_threads(3).build());
                let mut px: Vec<Pixels> = all.iter_mut().map(|i| Pixels::take(i, normal).unwrap()).collect();
                fill(px.iter_mut().collect());
                for ((p, i), want) in px.into_iter().zip(&mut all).zip(&alone) {
                    p.put(i);
                    let (w, h) = (i.width(), i.height());
                    assert!(i.data.as_ref() == Some(want), "{w}x{h} {f:?} normal {normal}");
                    assert_eq!(i.texture_descriptor.mip_level_count, 32 - w.max(h).leading_zeros(), "{w}x{h}");
                }
            }
        }
    }

    /// Time to make the levels of a 2048 x 2048 texture (release): `cargo test --release -p forja_runtime mips::tests::tempo -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn tempo() {
        let mut i = img(2048, 2048, |x, y| [(x * 7 % 256) as u8, (y * 3 % 256) as u8, ((x ^ y) % 256) as u8, 255], TextureFormat::Rgba8UnormSrgb);
        let t = std::time::Instant::now();
        chain(&mut i);
        println!("2048x2048 sRGB: {:.1} ms, {} levels", t.elapsed().as_secs_f64() * 1e3, i.texture_descriptor.mip_level_count);
    }
}
