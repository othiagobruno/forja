//! A simple graphics card, as many phones have: what it cannot do, and what the game does instead. It never closes the game, and
//! nothing leaves the picture in silence.
//!
//! - **No lists of textures** (binding arrays). Bevy has other shaders there: one reflection for the whole picture, the one of the
//!   place where the camera is (probe.rs, `camera_fallback`), and its own way of drawing what has baked light, which did not
//!   compile (shader_fix.rs).
//! - **No smoothing of images with 32 bits per color.** Bevy reads the air of the physical sky from them, so `sky: "atmosphere"`
//!   is the gradient, as on medium (`air`).
//! - **No images with 16 bits per color**, such as a height map that a shader reads: they go to the card as half floats
//!   (`half`), with the same size and at most 1 part in 2048 away from the file.
//! - **Compressed images only with whole blocks**: DirectX 12 refuses one whose sides are not multiples of 4. It goes to the card
//!   open (`open`), with 4 times the memory and the same picture. The other systems take any size.
//! - **Few images in each shader** (16, in a browser and in old phones without Vulkan). The terrain needs 17 on high, so the best
//!   quality there is medium (`limit`).
//! - **No small programs that prepare the objects** (`by_processor`). Bevy does not trust the drivers of most Android phones with
//!   them (Adreno up to 730, Mali with a driver older than 48, anything without Vulkan), so there the processor writes the place
//!   and the material of every object.
//!
//! To see a game like that on a computer: `"card": "phone"` in the plan of a run (the first 3), `"old_phone"` (the first 3 and the
//! last one), or `"browser"` (all but the last one, the least that a browser promises). Tests: tests/simple_card.rs.
use crate::{core::{Quality, SimpleCard, bc7, texture::level_sizes}, *};
use bevy::render::{RenderApp, render_resource::{TextureDimension, TextureFormat, TextureUsages}, renderer::{RenderAdapter, RenderAdapterInfo, RenderDevice}, settings::{Backends, WgpuFeatures, WgpuSettings, WgpuSettingsPriority}};

/// Images in one shader of the high quality: the terrain has 17, and the physical sky is one more.
const HIGH: u32 = 20;

/// The card of this computer answers like a simple one.
pub(crate) fn simple(s: &mut WgpuSettings, card: SimpleCard) {
    s.disabled_features = Some(WgpuFeatures::TEXTURE_BINDING_ARRAY | WgpuFeatures::FLOAT32_FILTERABLE | WgpuFeatures::TEXTURE_FORMAT_16BIT_NORM);
    if card == SimpleCard::Browser { s.priority = WgpuSettingsPriority::WebGPU; }
}

/// The objects are prepared by the processor, as on most Android phones. Has to come after `DefaultPlugins` and before the app starts.
pub(crate) fn by_processor(app: &mut App) {
    if let Some(r) = app.get_sub_app_mut(RenderApp) { r.insert_resource(crate::draws::ByProcessor); }
}

fn has(world: &World, f: WgpuFeatures) -> bool { world.get_resource::<RenderDevice>().is_none_or(|d| d.features().contains(f)) }

/// The best quality that this card draws.
pub(crate) fn best(world: &World) -> Quality {
    match world.get_resource::<RenderDevice>() { Some(d) if d.limits().max_sampled_textures_per_shader_stage < HIGH => Quality::Medium, _ => Quality::High }
}

/// When the game starts, before there is a camera: a quality that the card does not draw becomes the best one that it does.
pub(crate) fn limit(world: &mut World) {
    let (asked, best) = (visual::device_quality(world), best(world));
    if asked <= best { return; }
    bevy::log::warn!("this graphics card takes few images in each shader, so the quality is {best:?} instead of {asked:?}");
    world.insert_resource(visual::QualityLevel(best));
}

/// This card draws the physical sky. The last two are what makes Bevy leave the sky out, black.
pub(crate) fn air(world: &World) -> bool {
    let (Some(a), Some(d)) = (world.get_resource::<RenderAdapter>(), world.get_resource::<RenderDevice>()) else { return true };
    has(world, WgpuFeatures::FLOAT32_FILTERABLE) && d.limits().max_storage_textures_per_shader_stage > 0
        && a.get_texture_format_features(TextureFormat::Rgba16Float).allowed_usages.contains(TextureUsages::STORAGE_BINDING)
}

/// Run condition: images with 16 bits per color have to change on their way to the card.
pub(crate) fn half_floats(d: Option<Res<RenderDevice>>) -> bool { d.is_some_and(|d| !d.features().contains(WgpuFeatures::TEXTURE_FORMAT_16BIT_NORM)) }

/// An image with 16 bits per color becomes one of half floats. Any other stays as it is.
pub(crate) fn half(i: &mut Image) {
    let to = match i.texture_descriptor.format {
        TextureFormat::R16Unorm => TextureFormat::R16Float,
        TextureFormat::Rg16Unorm => TextureFormat::Rg16Float,
        TextureFormat::Rgba16Unorm => TextureFormat::Rgba16Float,
        _ => return,
    };
    let Some(data) = &mut i.data else { return };
    for p in data.as_chunks_mut::<2>().0 { *p = core::probe::unit_to_f16(u16::from_ne_bytes(*p) as f32 / 65535.0).to_ne_bytes(); }
    i.texture_descriptor.format = to;
}

/// Makes any card answer that it takes only whole blocks, to try what the game does there. `FORJA_X_WHOLE_BLOCKS=1` does the same.
#[derive(Resource)]
pub struct WholeBlocks;
/// Run condition: this card takes a compressed image only when whole blocks fill it.
pub(crate) fn whole_blocks(asked: Option<Res<WholeBlocks>>, card: Option<Res<RenderAdapterInfo>>) -> bool {
    static TRY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    asked.is_some() || card.is_some_and(|c| Backends::from(c.backend) == Backends::DX12) || *TRY.get_or_init(|| std::env::var_os("FORJA_X_WHOLE_BLOCKS").is_some())
}

/// A BC7 image that whole blocks do not fill becomes one without compression, with all of its levels. Any other stays as it is.
pub(crate) fn open(i: &mut Image) {
    let d = &i.texture_descriptor;
    let to = match d.format { TextureFormat::Bc7RgbaUnorm => TextureFormat::Rgba8Unorm, TextureFormat::Bc7RgbaUnormSrgb => TextureFormat::Rgba8UnormSrgb, _ => return };
    let (w, h) = (d.size.width as usize, d.size.height as usize);
    if w.is_multiple_of(4) && h.is_multiple_of(4) || d.dimension != TextureDimension::D2 || d.size.depth_or_array_layers != 1 { return; }
    let levels: Vec<_> = level_sizes(w, h).take(d.mip_level_count as usize).collect();
    let packed = |(w, h): (usize, usize)| w.div_ceil(4) * h.div_ceil(4) * 16;
    let Some(from) = i.data.take_if(|b| b.len() == levels.iter().copied().map(packed).sum::<usize>()) else { return };
    let mut data = vec![0; levels.iter().map(|(w, h)| w * h * 4).sum()];
    let (mut blocks, mut pixels, mut rows) = (&from[..], &mut data[..], vec![]);
    for size in levels {
        let (level, next) = pixels.split_at_mut(size.0 * size.1 * 4);
        let (b, after) = blocks.split_at(packed(size));
        rows.extend(b.chunks(size.0.div_ceil(4) * 16).zip(level.chunks_mut(size.0 * 16)).map(|(b, out)| move || bc7::open_row(b, size.0, out)));
        (blocks, pixels) = (after, next);
    }
    thrift::share(thrift::cores(), rows.into_iter());
    (i.data, i.texture_descriptor.format) = (Some(data), to);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{asset::RenderAssetUsages, render::render_resource::Extent3d};

    #[test]
    fn an_image_of_16_bits_keeps_its_values_as_half_floats() {
        let all = [0u16, 1, 2, 5, 400, 20_000, 32_768, 65_534, 65_535, 12_345, 777, 3];
        for (from, to, n) in [(TextureFormat::R16Unorm, TextureFormat::R16Float, 1), (TextureFormat::Rg16Unorm, TextureFormat::Rg16Float, 2), (TextureFormat::Rgba16Unorm, TextureFormat::Rgba16Float, 4)] {
            let mut i = Image::new(Extent3d { width: 12 / n, height: 1, depth_or_array_layers: 1 }, TextureDimension::D2, all.iter().flat_map(|v| v.to_ne_bytes()).collect(), from, RenderAssetUsages::default());
            half(&mut i);
            assert_eq!(i.texture_descriptor.format, to);
            for (v, p) in all.iter().zip(i.data.as_ref().unwrap().as_chunks::<2>().0) {
                let (want, got) = (*v as f32 / 65535.0, core::probe::f16_to_f32(u16::from_ne_bytes(*p)));
                assert!((want - got).abs() <= want / 2000.0 + 1e-7, "{v}: {want} became {got}");
            }
        }
        // Colors with 8 bits are not touched.
        let mut i = Image::new(Extent3d { width: 1, height: 1, depth_or_array_layers: 1 }, TextureDimension::D2, vec![9, 8, 7, 6], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default());
        half(&mut i);
        assert_eq!((i.texture_descriptor.format, i.data.as_deref()), (TextureFormat::Rgba8UnormSrgb, Some(&[9u8, 8, 7, 6][..])));
    }
    /// 7 x 5 pixels take 2 x 2 blocks, and the smaller levels (3 x 2, 1 x 1) one each. They come back in their places.
    #[test]
    fn a_bc7_image_that_blocks_do_not_fill_is_opened() {
        let px = |level: usize, x: usize, y: usize| [(x / 4 * 90 + 20) as u8, (y / 4 * 80 + 10) as u8, (level * 70) as u8, 255];
        let sizes: Vec<_> = level_sizes(7, 5).collect();
        let blocks: Vec<u8> = sizes.iter().enumerate().flat_map(|(l, &(w, h))| (0..h).step_by(4).flat_map(move |y| (0..w).step_by(4).map(move |x| (x, y))).flat_map(move |(x, y)| bc7::encode(&[px(l, x, y); 16]))).collect();
        let image = |w: u32, h: u32, levels: u32, data: Vec<u8>| {
            let mut i = Image::new_uninit(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, TextureFormat::Bc7RgbaUnormSrgb, RenderAssetUsages::default());
            (i.texture_descriptor.mip_level_count, i.data) = (levels, Some(data));
            i
        };
        let mut i = image(7, 5, 3, blocks.clone());
        open(&mut i);
        let want: Vec<u8> = sizes.iter().enumerate().flat_map(|(l, &(w, h))| (0..h).flat_map(move |y| (0..w).flat_map(move |x| px(l, x, y)))).collect();
        assert_eq!((i.texture_descriptor.format, i.texture_descriptor.mip_level_count, i.data), (TextureFormat::Rgba8UnormSrgb, 3, Some(want)));
        // Whole blocks, or bytes missing: as it came.
        for (w, h, levels, data) in [(8, 4, 1, blocks[..32].to_vec()), (7, 5, 3, blocks[..64].to_vec())] {
            let mut i = image(w, h, levels, data.clone());
            open(&mut i);
            assert_eq!((i.texture_descriptor.format, i.data), (TextureFormat::Bc7RgbaUnormSrgb, Some(data)), "{w} x {h}");
        }
    }
}
