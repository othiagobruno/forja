//! Smaller versions (mipmaps) of the textures of 3D objects.
//!
//! - **Why:** without mipmaps, each far pixel picks one random texel of the texture: asphalt, stone sidewalks and sand
//!   "rain" in black and white and shimmer (grainy image), and a car's normal map gives black dots on the paint. With
//!   them, far away the video card reads the right smaller version, already averaged.
//! - **Which images:** any image used by a 3D material (models' .glb/.gltf textures, the `texture` of shapes and
//!   materials, project shaders, cloth, decals); the terrain makes its own (terrain.rs). Not UI images, particles or
//!   `pixel_art` images. A shader texture used as a table (palette, ramp) is read with `tex_<name>_level(uv, 0.0)`,
//!   which always reads the first level: the full image, up to the size of the quality (below). An image in a file next to its model arrives on its own, often before the
//!   materials: `OfModels` knows its name from the start.
//! - **Cut images** (leaf, fence: `blend: "cutout"`, or MASK in a model): every smaller version keeps the same part solid, so a
//!   tree far away does not lose its leaves.
//! - **How:** made once when the image arrives (2 x 2 average in linear light, level by level; normal maps average the
//!   directions and renormalize), then go to the video card with the image; the copy in RAM is dropped as for any
//!   image (thrift.rs). The rule lives in `core::texture`: the phone build makes the same levels, and an image that
//!   already has them (KTX2 from that build) keeps its own.
//! - **Images of screens** (and of particles) stay with the full size only, as a PNG has it. The ones that `forja textures`
//!   compressed bring every level, for the script that shows one on a 3D object: the levels leave when the image arrives and
//!   nothing in 3D uses it (`only_full`). When something does later, the file is read again (`thrift::need`).
//! - **Angled filter (anisotropic):** 4x on medium, 8x on high, off on low: without it, mipmaps blur a floor seen
//!   almost from the side (the street ahead of the car). Read by the video card.
//! - **Cost:** about a third more video memory for these textures; the cores share the work when the images arrive, and
//!   nothing per frame on the CPU. Numbers in docs/EFFECTS.md ("Mipmaps on every 3D texture").
//! - **Size per quality** (Unity's "Texture Quality", Unreal's texture LOD bias for phones): on medium a texture keeps
//!   at most 2048 pixels on its biggest side, on low 1024, on high it stays as it came (`biggest`). The levels above that
//!   size are dropped when the image arrives, before it goes to the video card: a 4096 texture on medium takes a quarter
//!   of the memory and looks the same on a phone screen. Only 2D images with levels. On a card that takes compressed
//!   images only with whole blocks (card.rs), only down to a size that has them. A change of quality while playing counts
//!   for the images that arrive after it.
//! - `FORJA_X_SEM_MIPS=1` leaves the textures as before, `FORJA_X_SEM_ANISO=1` turns the angled filter off and
//!   `FORJA_X_FULL_TEXTURES=1` keeps every texture at its size, only to measure and photograph the difference;
//!   `FORJA_X_MIPS_TEMPO=1` writes the time spent on stderr.
use crate::{core::texture::{How, fill_levels, grow_levels, half, shrink}, thrift::{Pictures, share}, *};
use bevy::{
    asset::{AssetEventSystems, LoadContext},
    gltf::{GltfLoaderSettings, extensions::{ErasedGltfExtensionHandler, GltfExtensionHandler}, gltf},
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    render::{render_resource::{TextureDimension, TextureFormat}, renderer::RenderAdapterInfo},
};
use std::{collections::{HashMap, HashSet}, path::Path, sync::{Arc, Mutex, OnceLock}};

pub fn plugin(app: &mut App) {
    let files = OfModels::default();
    crate::model_files::listen(app, files.clone());
    app.insert_resource(files).add_systems(PostUpdate, made.after(AssetEventSystems));
}

/// Image files that models name (a .gltf with its images next to it, any model of the phone build), and what is special
/// about each one: a normal map, or a color that the model cuts. Filled when a model starts to load, before any of its
/// images does.
#[derive(Resource, Clone, Default)]
pub(crate) struct OfModels(Arc<Mutex<HashMap<String, Option<How>>>>);
impl GltfExtensionHandler for OfModels {
    fn dyn_clone(&self) -> Box<dyn ErasedGltfExtensionHandler> { Box::new(self.clone()) }
    fn on_root(&mut self, cx: &mut LoadContext<'_>, model: &gltf::Gltf, _: &GltfLoaderSettings) {
        let mut special = HashMap::new();
        for m in model.materials() {
            if let Some(t) = m.normal_texture() { special.insert(t.texture().source().index(), How::Normal); }
            if let (gltf::material::AlphaMode::Mask, Some(t)) = (m.alpha_mode(), m.pbr_metallic_roughness().base_color_texture()) {
                special.insert(t.texture().source().index(), How::cut(m.alpha_cutoff().unwrap_or(core::material::CUT)));
            }
        }
        let mut files = self.0.lock().unwrap();
        for i in model.images() {
            let gltf::image::Source::Uri { uri, .. } = i.source() else { continue };
            if uri.starts_with("data:") { continue; }
            let Ok(p) = cx.path().resolve_embed_str(&core::glb::percent_decode(uri)) else { continue };
            let how = files.entry(name(p.path())).or_default();
            *how = special.get(&i.index()).copied().or(*how);
        }
    }
}
fn name(p: &Path) -> String { p.to_string_lossy().replace('\\', "/") }

#[allow(clippy::too_many_arguments, clippy::type_complexity)] // Bevy system: each parameter is a resource
pub(crate) fn made(mut ev: MessageReader<AssetEvent<Image>>, mut all: ResMut<Assets<Image>>, mats: Res<Assets<StandardMaterial>>, server: Option<Res<AssetServer>>,
        needs: Res<crate::thrift::Needs>, files: Res<OfModels>, q: Option<Res<visual::QualityLevel>>, off: Local<OnceLock<(bool, bool, bool)>>,
        (asked, card, ground): (Option<Res<crate::card::WholeBlocks>>, Option<Res<RenderAdapterInfo>>, Option<Res<crate::terrain::Mips>>)) {
    if ev.is_empty() { return; }
    let Some(server) = server else { ev.clear(); return };
    let (no_mips, no_aniso, full) = *off.get_or_init(|| ["FORJA_X_SEM_MIPS", "FORJA_X_SEM_ANISO", "FORJA_X_FULL_TEXTURES"].map(|v| std::env::var_os(v).is_some()).into());
    if no_mips { ev.clear(); return; }
    let q = q.map_or(core::Quality::High, |q| q.0);
    let aniso = if no_aniso { 1 } else { anisotropy(q) };
    let cap = if full { None } else { biggest(q) };
    let whole = crate::card::whole_blocks(asked, card);
    let (mut smaller, mut saved) = (0, 0);
    let ids: HashSet<AssetId<Image>> = ev.read().filter_map(|e| match e { AssetEvent::Added { id } | AssetEvent::Modified { id } => Some(*id), _ => None }).collect();
    // Images that 3D materials use, the normal maps and the cut ones among them (only looked at when images arrive).
    let (mut used, mut colors, mut special) = (HashSet::new(), HashSet::new(), HashMap::new());
    for (_, m) in mats.iter() {
        used.extend(m.pictures().map(|h| h.id()));
        colors.extend([&m.base_color_texture, &m.emissive_texture].into_iter().flatten().map(|h| h.id()));
        if let Some(t) = &m.normal_map_texture { special.insert(t.id(), How::Normal); }
        if let (AlphaMode::Mask(cut), Some(t)) = (m.alpha_mode, &m.base_color_texture) && cut > 0.0 {
            special.entry(t.id()).and_modify(|h: &mut How| *h = h.and(How::cut(cut)).unwrap_or(*h)).or_insert(How::cut(cut));
        }
    }
    let files = files.0.lock().unwrap();
    let (start, mut n) = (std::time::Instant::now(), 0);
    let mut work = vec![];
    for id in ids {
        let Some(path) = server.get_path(id) else { continue };
        let file = name(path.path());
        let model = path.label().is_some() && (file.ends_with(".glb") || file.ends_with(".gltf"));
        let beside = files.get(&file).filter(|_| path.label().is_none());
        let asked = beside.is_some() || path.label().is_none() && needs.mips.contains(&file);
        if !(model || asked || used.contains(&id)) || (path.label().is_none() && needs.sharp.contains(&file)) {
            // A picture with levels is one that `forja textures` made. The terrain has its own list.
            let picture = path.label().is_none() && [".png", ".jpg", ".jpeg"].iter().any(|e| file.to_ascii_lowercase().ends_with(e));
            if picture && ground.as_ref().is_none_or(|g| !g.0.contains(&id)) && let Some(i) = all.get_mut_untracked(id) { only_full(i); }
            continue;
        }
        // Without an event: it still goes to the video card in this frame.
        let Some(i) = all.get_mut_untracked(id) else { continue };
        // 16 bits per color inside a model, or beside it for anything but color (a color beside it already came with 8).
        if model || beside.is_some() || used.contains(&id) { crate::image_bits::eight(i, colors.contains(&id)); }
        // A model that asks for hard pixels (nearest) stays as it is.
        if let ImageSampler::Descriptor(d) = &i.sampler && d.mag_filter == ImageFilterMode::Nearest { continue; }
        let cut = path.label().is_none() && needs.cut.contains(&file);
        let how = special.get(&id).copied().or(beside.copied().flatten()).or(cut.then(|| How::cut(core::material::CUT)));
        work.push((id, Pixels::take(i, how)));
    }
    drop(files);
    fill(work.iter_mut().filter_map(|w| w.1.as_mut()).collect());
    for (id, p) in work {
        let Some(i) = all.get_mut_untracked(id) else { continue };
        if let Some(p) = p { p.put(i); }
        let went = cap.map_or(0, |c| keep_up_to(i, c, whole));
        if went > 0 { (smaller, saved) = (smaller + 1, saved + went); }
        // Already with levels (KTX2 from the phone build): only the filter.
        if i.texture_descriptor.mip_level_count > 1 { i.sampler = smooth(&i.sampler, aniso); n += 1; }
    }
    if n > 0 {
        let ms = start.elapsed().as_secs_f64() * 1e3;
        let line = match (smaller, cap) {
            (0, _) | (_, None) => format!("mipmaps: {n} textures in {ms:.1} ms"),
            (k, Some(c)) => format!("mipmaps: {n} textures in {ms:.1} ms; {k} bigger than {c} start at a smaller level, {:.1} MB less on the video card (quality {q:?})",
                saved as f64 / (1 << 20) as f64),
        };
        bevy::log::info!("{line}");
        // FORJA_X_MIPS_TEMPO=1: the same line on stderr (forja run keeps it in .forja/run/log.txt), to measure loading.
        if std::env::var_os("FORJA_X_MIPS_TEMPO").is_some() { eprintln!("{line}"); }
    }
}

/// Of an image with levels, only the full size stays.
fn only_full(i: &mut Image) {
    let d = &mut i.texture_descriptor;
    if d.mip_level_count < 2 || d.dimension != TextureDimension::D2 || d.size.depth_or_array_layers != 1 { return; }
    let ((bw, bh), Some(block)) = (d.format.block_dimensions(), d.format.block_copy_size(None)) else { return };
    if let Some(data) = &mut i.data { data.truncate(d.size.width.div_ceil(bw) as usize * d.size.height.div_ceil(bh) as usize * block as usize); }
    d.mip_level_count = 1;
}

/// The biggest side a 3D texture keeps on the video card, per quality (`None`: as it came).
pub fn biggest(q: core::Quality) -> Option<u32> {
    match q { core::Quality::Low => Some(1024), core::Quality::Medium => Some(2048), core::Quality::High => None }
}

/// Drops the first levels of a texture with levels until its biggest side is at most `cap`: the next level becomes the
/// first. Only one 2D layer, with every level's bytes there. `whole`: a compressed one only gets to a size of whole blocks.
/// Returns how many bytes went (the video card saves the same).
pub fn keep_up_to(i: &mut Image, cap: u32, whole: bool) -> usize {
    let d = &i.texture_descriptor;
    let (mut w, mut h, levels, f) = (d.size.width, d.size.height, d.mip_level_count, d.format);
    if d.dimension != TextureDimension::D2 || d.size.depth_or_array_layers != 1 || levels < 2 || w.max(h) <= cap { return 0; }
    let ((bw, bh), Some(block)) = (f.block_dimensions(), f.block_copy_size(None)) else { return 0 };
    let bytes = |w: u32, h: u32| w.div_ceil(bw) as usize * h.div_ceil(bh) as usize * block as usize;
    let all: usize = (0..levels).map(|l| bytes((w >> l).max(1), (h >> l).max(1))).sum();
    let Some(data) = i.data.as_mut().filter(|d| d.len() == all) else { return 0 };
    let (mut skip, mut k) = (0, 0);
    while w.max(h) > cap && k + 1 < levels {
        let (nw, nh) = ((w >> 1).max(1), (h >> 1).max(1));
        if whole && !(nw.is_multiple_of(bw) && nh.is_multiple_of(bh)) { break; }
        skip += bytes(w, h);
        (w, h, k) = (nw, nh, k + 1);
    }
    if k == 0 { return 0; }
    data.drain(..skip);
    let d = &mut i.texture_descriptor;
    (d.size.width, d.size.height, d.mip_level_count) = (w, h, levels - k);
    skip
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

/// Pixels of an image (RGBA, 8 bits), out of it while the cores make the smaller versions.
struct Pixels { data: Vec<u8>, w: usize, h: usize, how: How }
impl Pixels {
    /// None when there is nothing to make: another format, levels already there, 1 pixel, or no pixels in RAM. `special`: a
    /// normal map or a cut image.
    fn take(i: &mut Image, special: Option<How>) -> Option<Self> {
        let how = match (i.texture_descriptor.format, special) {
            (TextureFormat::Rgba8UnormSrgb, how) => how.filter(|h| h.srgb()).unwrap_or(How::Color),
            (TextureFormat::Rgba8Unorm, how) => how.filter(|h| !h.srgb()).unwrap_or(How::Data),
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
}

/// Rows of the second level that each core takes at a time.
const BAND: usize = 64;

/// Pixels that are worth one more core: with less, the work ends before the new thread starts.
const WORTH: usize = 512 * 512;

/// Makes the smaller versions of all these images.
fn fill(all: Vec<&mut Pixels>) {
    let cores = (all.iter().map(|p| p.w * p.h).sum::<usize>() / WORTH).min(crate::thrift::cores());
    fill_on(cores, all);
}
/// The second level is 3/4 of the work, so it is cut in bands: one big image does not wait for a single core.
fn fill_on(cores: usize, mut all: Vec<&mut Pixels>) {
    for p in &mut all { grow_levels(&mut p.data, p.w, p.h); }
    share(cores, all.iter_mut().flat_map(|p| {
        let (w, h, how) = (p.w, p.h, p.how);
        let (full, small) = p.data.split_at_mut(w * h * 4);
        let full = &*full;
        small[..half(w) * half(h) * 4].chunks_mut(BAND * half(w) * 4).enumerate().map(move |(n, out)| move || shrink(full, (w, h), out, n * BAND, how))
    }));
    share(cores, all.iter_mut().map(|p| || fill_levels(&mut p.data, p.w, p.h, p.how, 1)));
}

/// 2 x 2 average in linear light, level by level, down to 1 pixel (RGBA 8 bits, sRGB or linear). Other formats and
/// images that already have levels stay as they are.
pub fn chain(i: &mut Image) { chain_with(i, None) }
fn chain_with(i: &mut Image, special: Option<How>) {
    let Some(mut p) = Pixels::take(i, special) else { return };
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

    /// Medium keeps at most 2048 on the biggest side, low 1024, high all: the levels above go, the rest is untouched.
    #[test]
    fn big_textures_start_at_a_smaller_level() {
        assert_eq!([core::Quality::Low, core::Quality::Medium, core::Quality::High].map(biggest), [Some(1024), Some(2048), None]);
        // 16 x 8 RGBA with its levels (16x8, 8x4, 4x2, 2x1, 1x1), kept up to 4: from 4x2 on.
        let mut i = img(16, 8, |x, y| [x as u8, y as u8, 7, 255], TextureFormat::Rgba8UnormSrgb);
        chain(&mut i);
        let old = i.data.clone().unwrap();
        assert_eq!(keep_up_to(&mut i, 4, true), (128 + 32) * 4, "16x8 and 8x4 went");
        let d = &i.texture_descriptor;
        assert_eq!((d.size.width, d.size.height, d.mip_level_count), (4, 2, 3));
        assert_eq!(i.data.as_deref().unwrap(), &old[(128 + 32) * 4..], "the same bytes of the levels kept");
        // Already small enough, or without levels: as it was.
        assert_eq!(keep_up_to(&mut i, 4, false), 0);
        let mut flat = img(16, 16, |_, _| [1; 4], TextureFormat::Rgba8UnormSrgb);
        assert_eq!(keep_up_to(&mut flat, 4, false), 0);
        // A compressed one (BC7, blocks of 4 x 4, 16 bytes). With a cap of 2, a card that asks for whole blocks gets 4 x 4, one
        // block: 2 x 2 would be part of a block.
        let lv = core::texture::mip_count(32, 32);
        let size: usize = (0..lv).map(|l| ((32u32 >> l).max(1).div_ceil(4) as usize).pow(2) * 16).sum();
        let mut c = Image::new(Extent3d { width: 32, height: 32, depth_or_array_layers: 1 }, TextureDimension::D2, (0..size).map(|b| b as u8).collect(),
            TextureFormat::Bc7RgbaUnormSrgb, RenderAssetUsages::all());
        c.texture_descriptor.mip_level_count = lv;
        let old = c.data.clone().unwrap();
        for (whole, side, went) in [(true, 4, 64 + 16 + 4), (false, 2, 64 + 16 + 4 + 1)] {
            let mut c = c.clone();
            assert_eq!(keep_up_to(&mut c, 2, whole), went * 16, "32, 16 and 8 went, and 4 on the other cards");
            let d = &c.texture_descriptor;
            assert_eq!((d.size.width, d.size.height, d.mip_level_count), (side, side, core::texture::mip_count(side, side)));
            assert_eq!(c.data.as_deref().unwrap(), &old[went * 16..]);
        }
        // Bytes missing (a level short): left alone.
        let mut short = img(8, 8, |_, _| [1; 4], TextureFormat::Rgba8UnormSrgb);
        chain(&mut short);
        short.data.as_mut().unwrap().pop();
        assert_eq!(keep_up_to(&mut short, 2, false), 0);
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
        chain_with(&mut n, Some(How::Normal));
        let p = &n.data.as_ref().unwrap()[16..20];
        let v = Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32) / 127.5 - 1.0;
        assert!((v.length() - 1.0).abs() < 0.02 && v.z > 0.98, "{v}");
    }

    /// A fence of thin bars (3 of 16 pixels) keeps 3/16 of it solid in every level; averaged only, it would vanish from the
    /// third level on. An image without holes does not change.
    #[test]
    fn a_cut_image_keeps_its_bars_far_away() {
        let fence = |x: u32, _: u32| if x % 16 < 3 { [200, 200, 200, 255] } else { [0, 0, 0, 0] };
        let solid = |i: &Image, cut: Option<How>| {
            let mut i = i.clone();
            chain_with(&mut i, cut);
            let (mut at, mut s, mut parts) = (0, 128, vec![]);
            while s >= 8 {
                let level = &i.data.as_ref().unwrap()[at..at + s * s * 4];
                parts.push(level.chunks(4).filter(|p| p[3] >= 128).count() as f32 / (s * s) as f32);
                (at, s) = (at + s * s * 4, s / 2);
            }
            parts
        };
        let i = img(128, 128, fence, TextureFormat::Rgba8UnormSrgb);
        assert!(solid(&i, None).last() == Some(&0.0), "the case this is for: {:?}", solid(&i, None));
        let kept = solid(&i, Some(How::cut(0.5)));
        assert!(kept.iter().all(|p| (p - 3.0 / 16.0).abs() < 0.07), "{kept:?}");
        let full = img(64, 64, |x, y| [x as u8, y as u8, 9, 255], TextureFormat::Rgba8UnormSrgb);
        let (mut a, mut b) = (full.clone(), full);
        chain_with(&mut a, Some(How::cut(0.5)));
        chain(&mut b);
        assert!(a.data == b.data);
    }

    /// Images in files next to their model arrive on their own. Here no material ever comes (the same as one that comes
    /// later): they get their levels anyway, the normal map is averaged as directions, and the cut one keeps its holes.
    #[test]
    fn images_next_to_a_model_do_not_wait_for_its_materials() {
        use bevy::{asset::AssetPlugin, gltf::GltfPlugin, image::{CompressedImageFormats, ImageLoader, ImagePlugin}};
        let dir = std::env::temp_dir().join(format!("forja-mips-beside-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("models")).unwrap();
        let tilt = |x: u32| if x.is_multiple_of(2) { [218, 128, 218, 255] } else { [37, 128, 218, 255] };
        img(4, 4, |x, _| tilt(x), TextureFormat::Rgba8UnormSrgb).try_into_dynamic().unwrap().save(dir.join("models/my bumps.png")).unwrap();
        img(4, 4, |_, _| [200, 100, 50, 255], TextureFormat::Rgba8UnormSrgb).try_into_dynamic().unwrap().save(dir.join("models/paint.png")).unwrap();
        // One column of the four is solid.
        img(4, 4, |x, _| [40, 160, 40, if x == 0 { 255 } else { 0 }], TextureFormat::Rgba8UnormSrgb).try_into_dynamic().unwrap().save(dir.join("models/leaf.png")).unwrap();
        std::fs::write(dir.join("models/lamp.gltf"), r#"{"asset": {"version": "2.0"}, "images": [{"uri": "paint.png"}, {"uri": "my%20bumps.png"}, {"uri": "leaf.png"}],
            "textures": [{"source": 0}, {"source": 1}, {"source": 2}], "materials": [{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}, "normalTexture": {"index": 1}},
                {"alphaMode": "MASK", "pbrMetallicRoughness": {"baseColorTexture": {"index": 2}}}]}"#).unwrap();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin { file_path: dir.to_string_lossy().into(), ..default() }, ImagePlugin::default(), GltfPlugin::default()))
            .register_asset_loader(ImageLoader::new(CompressedImageFormats::NONE)) // the render plugin does it in a game
            .init_asset::<StandardMaterial>().init_resource::<crate::thrift::Needs>().add_plugins(plugin);
        app.finish();
        app.cleanup();
        let model: Handle<bevy::gltf::Gltf> = app.world().resource::<AssetServer>().load("models/lamp.gltf");
        let found = |app: &App, f: &str| -> Option<(u32, Vec<u8>)> {
            let (server, all) = (app.world().resource::<AssetServer>(), app.world().resource::<Assets<Image>>());
            all.iter().find(|(id, _)| server.get_path(*id).is_some_and(|p| p.to_string() == f)).map(|(_, i)| (i.texture_descriptor.mip_level_count, i.data.clone().unwrap_or_default()))
        };
        for _ in 0..1000 {
            app.update();
            let s = app.world().resource::<AssetServer>().load_state(model.id());
            assert!(!s.is_failed(), "{s:?}");
            if ["paint", "my bumps", "leaf"].iter().all(|f| found(&app, &format!("models/{f}.png")).is_some()) { break; }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(found(&app, "models/paint.png").expect("loaded").0, 3);
        let (levels, data) = found(&app, "models/my bumps.png").expect("loaded");
        assert_eq!(levels, 3);
        // Two directions tilted to opposite sides: straight up (z = 255). As plain values it would stay at 218.
        assert!(data[64 + 2] > 250, "{:?}", &data[64..68]);
        let (_, data) = found(&app, "models/leaf.png").expect("loaded");
        assert_eq!(data[64..80].chunks(4).filter(|p| p[3] >= 128).count(), 1, "a quarter of the next level too: a plain average would leave half");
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
                    let how = Pixels::take(&mut i.clone(), normal.then_some(How::Normal)).unwrap().how;
                    while w > 1 || h > 1 {
                        let mut next = vec![0; half(w) * half(h) * 4];
                        for (y, row) in next.chunks_exact_mut(half(w) * 4).enumerate() { shrink(&from, (w, h), row, y, how); }
                        out.extend_from_slice(&next);
                        (from, w, h) = (next, half(w), half(h));
                    }
                    out
                }).collect();
                let mut px: Vec<Pixels> = all.iter_mut().map(|i| Pixels::take(i, normal.then_some(How::Normal)).unwrap()).collect();
                fill_on(4, px.iter_mut().collect());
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
