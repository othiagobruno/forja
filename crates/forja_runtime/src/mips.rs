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
//! - **Cost:** about a third more video memory for these textures, under 1 ms per texture when it loads (CPU), nothing
//!   per frame on the CPU. Numbers in docs/EFFECTS.md ("Mipmaps on every 3D texture").
//! - `FORJA_X_SEM_MIPS=1` leaves the textures as before and `FORJA_X_SEM_ANISO=1` turns the angled filter off, only to
//!   measure and photograph the difference;
//!   `FORJA_X_MIPS_TEMPO=1` writes the time spent on stderr.
use crate::*;
use bevy::{
    asset::AssetEventSystems,
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    render::render_resource::TextureFormat,
};
use std::{collections::HashSet, sync::OnceLock};

/// Image files used as textures of 3D objects (see the module doc).
#[derive(Resource, Default)]
pub struct Wanted(HashSet<String>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Wanted>().add_systems(PostUpdate, made.after(AssetEventSystems));
}

/// The file is a texture of a 3D object: gets mipmaps when it arrives. Already loaded without them: loads again.
pub fn want(world: &mut World, path: &str) {
    let Some(mut w) = world.get_resource_mut::<Wanted>() else { return };
    if !w.0.insert(path.into()) { return; }
    let Some(server) = world.get_resource::<AssetServer>() else { return };
    if server.get_handle::<Image>(path.to_string()).is_some_and(|h| server.is_loaded(h.id())) { server.reload(path.to_string()); }
}

#[allow(clippy::too_many_arguments)] // Bevy system: each parameter is a resource
fn made(mut ev: MessageReader<AssetEvent<Image>>, mut all: ResMut<Assets<Image>>, mats: Res<Assets<StandardMaterial>>, server: Option<Res<AssetServer>>,
        wanted: Res<Wanted>, sharp: Res<crate::thrift::Sharp>, q: Option<Res<visual::QualityLevel>>, off: Local<OnceLock<(bool, bool)>>) {
    if ev.is_empty() { return; }
    let Some(server) = server else { ev.clear(); return };
    let (no_mips, no_aniso) = *off.get_or_init(|| (std::env::var_os("FORJA_X_SEM_MIPS").is_some(), std::env::var_os("FORJA_X_SEM_ANISO").is_some()));
    if no_mips { ev.clear(); return; }
    let aniso = if no_aniso { 1 } else { anisotropy(q.map_or(core::Quality::High, |q| q.0)) };
    let ids: Vec<AssetId<Image>> = ev.read().filter_map(|e| match e { AssetEvent::Added { id } | AssetEvent::Modified { id } => Some(*id), _ => None }).collect();
    // Images that 3D materials use, and which of them are normal maps (only looked at when images arrive).
    let (mut used, mut normal) = (HashSet::new(), HashSet::new());
    for (_, m) in mats.iter() {
        for t in [&m.base_color_texture, &m.emissive_texture, &m.metallic_roughness_texture, &m.occlusion_texture].into_iter().flatten() { used.insert(t.id()); }
        if let Some(t) = &m.normal_map_texture { used.insert(t.id()); normal.insert(t.id()); }
    }
    let (start, mut n) = (std::time::Instant::now(), 0);
    for id in ids {
        let Some(path) = server.get_path(id) else { continue };
        let file = path.path().to_string_lossy().replace('\\', "/");
        let model = path.label().is_some() && (file.ends_with(".glb") || file.ends_with(".gltf"));
        let asked = path.label().is_none() && wanted.0.contains(&file);
        if !(model || asked || used.contains(&id)) || (path.label().is_none() && sharp.0.contains(&file)) { continue; }
        // Without an event: it still goes to the video card in this frame.
        let Some(i) = all.get_mut_untracked(id) else { continue };
        // A model that asks for hard pixels (nearest) stays as it is.
        if let ImageSampler::Descriptor(d) = &i.sampler && d.mag_filter == ImageFilterMode::Nearest { continue; }
        // Already with levels (KTX2 from the phone build): only the filter.
        chain_with(i, normal.contains(&id));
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

/// sRGB byte -> linear light, and linear light (in 65536 steps) -> sRGB byte.
fn tables() -> &'static (Vec<f32>, Vec<u8>) {
    static T: OnceLock<(Vec<f32>, Vec<u8>)> = OnceLock::new();
    T.get_or_init(|| {
        let lin = (0..256).map(|v| { let c = v as f32 / 255.0; if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }).collect();
        let back = (0..65536).map(|v| {
            let x = v as f32 / 65535.0;
            let c = if x <= 0.0031308 { x * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 };
            (c * 255.0).round().clamp(0.0, 255.0) as u8
        }).collect();
        (lin, back)
    })
}

/// 2 x 2 average in linear light, level by level, down to 1 pixel (RGBA 8 bits, sRGB or linear). Other formats and
/// images that already have levels stay as they are.
pub fn chain(i: &mut Image) { chain_with(i, false) }

/// `normal`: a normal map (linear RGB = direction): the 4 directions are averaged and made length 1 again, so a bumpy
/// surface far away does not turn into short normals (dark dots in the shine).
pub fn chain_with(i: &mut Image, normal: bool) {
    let srgb = match i.texture_descriptor.format { TextureFormat::Rgba8UnormSrgb => true, TextureFormat::Rgba8Unorm => false, _ => return };
    if i.texture_descriptor.mip_level_count > 1 || i.texture_descriptor.size.depth_or_array_layers > 1 { return; }
    let Some(data) = i.data.as_mut() else { return };
    let (mut w, mut h) = (i.texture_descriptor.size.width as usize, i.texture_descriptor.size.height as usize);
    if data.len() < w * h * 4 { return; }
    let (lin, back) = tables();
    let mut start = 0;
    let mut count = 1;
    data.reserve(w * h * 4 / 3 + 4);
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut next = vec![0u8; nw * nh * 4];
        {
            let level = &data[start..start + w * h * 4];
            for y in 0..nh {
                let (y0, y1) = ((2 * y).min(h - 1), (2 * y + 1).min(h - 1));
                for x in 0..nw {
                    let (x0, x1) = ((2 * x).min(w - 1), (2 * x + 1).min(w - 1));
                    let at = [(y0 * w + x0) * 4, (y0 * w + x1) * 4, (y1 * w + x0) * 4, (y1 * w + x1) * 4];
                    let o = (y * nw + x) * 4;
                    if normal && !srgb {
                        let v = at.iter().fold(Vec3::ZERO, |a, &k| a + Vec3::new(level[k] as f32, level[k + 1] as f32, level[k + 2] as f32) / 127.5 - 1.0);
                        let v = v.try_normalize().unwrap_or(Vec3::Z);
                        for c in 0..3 { next[o + c] = ((v[c] + 1.0) * 127.5).round().clamp(0.0, 255.0) as u8; }
                    } else { for c in 0..3 {
                        if srgb {
                            let s: f32 = at.iter().map(|&k| lin[level[k + c] as usize]).sum();
                            next[o + c] = back[(s * 0.25 * 65535.0 + 0.5) as usize];
                        } else {
                            next[o + c] = ((at.iter().map(|&k| level[k + c] as u32).sum::<u32>() + 2) / 4) as u8;
                        }
                    } }
                    next[o + 3] = ((at.iter().map(|&k| level[k + 3] as u32).sum::<u32>() + 2) / 4) as u8;
                }
            }
        }
        start = data.len();
        data.extend_from_slice(&next);
        (w, h) = (nw, nh);
        count += 1;
    }
    i.texture_descriptor.mip_level_count = count;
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
