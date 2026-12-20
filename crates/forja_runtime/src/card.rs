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
//! - **Few images in each shader** (16, in a browser and in old phones without Vulkan). The terrain needs 17 on high, so the best
//!   quality there is medium (`limit`).
//!
//! To see a game like that on a computer: `"card": "phone"` in the plan of a run (the first 3), or `"browser"` (all of them, the
//! least that a browser promises). Tests: tests/simple_card.rs.
use crate::{core::{Quality, SimpleCard}, *};
use bevy::render::{render_resource::{TextureFormat, TextureUsages}, renderer::{RenderAdapter, RenderDevice}, settings::{WgpuFeatures, WgpuSettings, WgpuSettingsPriority}};

/// Images in one shader of the high quality: the terrain has 17, and the physical sky is one more.
const HIGH: u32 = 20;

/// The card of this computer answers like a simple one.
pub(crate) fn simple(s: &mut WgpuSettings, card: SimpleCard) {
    s.disabled_features = Some(WgpuFeatures::TEXTURE_BINDING_ARRAY | WgpuFeatures::FLOAT32_FILTERABLE | WgpuFeatures::TEXTURE_FORMAT_16BIT_NORM);
    if card == SimpleCard::Browser { s.priority = WgpuSettingsPriority::WebGPU; }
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

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{asset::RenderAssetUsages, render::render_resource::{Extent3d, TextureDimension}};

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
}
