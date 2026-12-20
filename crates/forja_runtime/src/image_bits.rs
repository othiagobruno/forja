//! Images with 16 bits per color: a PNG can have them.
//!
//! Video cards have no sRGB format of 16 bits, so Bevy hands over the numbers of the file as they are. What should be a color
//! came out too bright (a gray of 188 showed as 244), took twice the memory of the same image with 8 bits and had no smaller
//! versions for far away (mips.rs).
//!
//! - **Shown as a color:** it becomes an image of 8 bits while the file is read, as it already did in the app (`forja textures`).
//! - **Read as numbers:** it keeps its 16 bits. That is the relief and the mask of a terrain, and an image that project shaders
//!   only read as `texture linear`. When a shader also shows the same file as a color, 8 bits are right for both: `linear` takes
//!   the color back to the number of the file.
//! - **Inside a .glb:** the model brings its images by itself, so mips.rs changes them when they arrive, by what the material does
//!   with each one.
use crate::*;
use bevy::{asset::{AssetLoader, LoadContext, io::Reader}, image::{CompressedImageFormats, ImageLoader, ImageLoaderError, ImageLoaderSettings},
    reflect::TypePath, render::{RenderApp, render_resource::TextureFormat}};
use std::{collections::HashSet, sync::{Arc, Mutex}};

pub fn plugin(app: &mut App) {
    let read = ReadAs::default();
    app.insert_resource(read.clone());
    // Without the video card nobody looks at the pixels, and blind.rs does not even open them.
    if app.get_sub_app(RenderApp).is_some() { app.register_asset_loader(Pictures(ImageLoader::new(CompressedImageFormats::NONE), read)); }
}

/// What project shaders do with each image file. The threads that read the files look here.
#[derive(Resource, Clone, Default)]
pub(crate) struct ReadAs(Arc<Mutex<Uses>>);
#[derive(Default)]
struct Uses { numbers: HashSet<String>, colors: HashSet<String> }
impl ReadAs {
    /// A shader uses this file. Say it before the file is asked for.
    pub(crate) fn say(&self, path: &str, numbers: bool) {
        let mut u = self.0.lock().unwrap();
        let list = if numbers { &mut u.numbers } else { &mut u.colors };
        if !list.contains(path) { list.insert(path.into()); }
    }
    /// One shader reads numbers in it and another one shows it as a color.
    pub(crate) fn both(&self, path: &str) -> bool { let u = self.0.lock().unwrap(); u.numbers.contains(path) && u.colors.contains(path) }
    /// Its 16 bits stay.
    fn numbers(&self, path: &str) -> bool { let u = self.0.lock().unwrap(); u.numbers.contains(path) && !u.colors.contains(path) }
}

/// Takes the place of Bevy's own loader for PNG files: the last one registered is the one used. A file that `forja textures` made
/// names Bevy's in its `.meta`.
#[derive(TypePath)]
struct Pictures(ImageLoader, ReadAs);
impl AssetLoader for Pictures {
    type Asset = Image;
    type Settings = ImageLoaderSettings;
    type Error = ImageLoaderError;
    async fn load(&self, r: &mut dyn Reader, s: &ImageLoaderSettings, ctx: &mut LoadContext<'_>) -> Result<Image, ImageLoaderError> {
        let mut i = self.0.load(r, s, ctx).await?;
        if s.is_srgb && s.texture_format.is_none() && !self.1.numbers(&ctx.path().path().to_string_lossy().replace('\\', "/")) { eight(&mut i, true); }
        Ok(i)
    }
    fn extensions(&self) -> &[&str] { &["png"] }
}

/// An image with 16 bits per color becomes one of 8. Any other stays as it is.
pub(crate) fn eight(i: &mut Image, color: bool) {
    if i.texture_descriptor.format != TextureFormat::Rgba16Unorm { return; }
    let Some(data) = &mut i.data else { return };
    *data = data.as_chunks::<2>().0.iter().map(|p| ((u16::from_ne_bytes(*p) as u32 + 128) / 257) as u8).collect();
    i.texture_descriptor.format = if color { TextureFormat::Rgba8UnormSrgb } else { TextureFormat::Rgba8Unorm };
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{asset::{AssetPlugin, RenderAssetUsages}, render::render_resource::{Extent3d, TextureDimension}};

    #[test]
    fn eight_bits_are_the_nearest_ones() {
        let all = [0u16, 128, 129, 257, 32_767, 32_768, 65_406, 65_407, 65_535, 191 * 257, 300, 1];
        for (color, to) in [(true, TextureFormat::Rgba8UnormSrgb), (false, TextureFormat::Rgba8Unorm)] {
            let mut i = Image::new(Extent3d { width: 3, height: 1, depth_or_array_layers: 1 }, TextureDimension::D2, all.iter().flat_map(|v| v.to_ne_bytes()).collect(), TextureFormat::Rgba16Unorm, RenderAssetUsages::default());
            eight(&mut i, color);
            assert_eq!((i.texture_descriptor.format, i.data.as_deref()), (to, Some(&[0u8, 0, 1, 1, 127, 128, 254, 255, 255, 191, 1, 0][..])));
            // Again: it has 8 bits already.
            let before = i.data.clone();
            eight(&mut i, !color);
            assert_eq!((i.texture_descriptor.format, i.data), (to, before));
        }
    }

    /// The same file, read by each way of using it.
    #[test]
    fn only_numbers_keep_their_16_bits() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let load = |say: &[bool], color: bool, file: &'static str| {
            let read = ReadAs::default();
            for numbers in say { read.say(file, *numbers); }
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin { file_path: dir.to_string_lossy().into(), ..default() })).init_asset::<Image>()
                .register_asset_loader(Pictures(ImageLoader::new(CompressedImageFormats::NONE), read));
            let h: Handle<Image> = app.world().resource::<AssetServer>().load_builder().with_settings(move |s: &mut ImageLoaderSettings| s.is_srgb = color).load(file);
            for _ in 0..2000 {
                app.update();
                if let Some(i) = app.world().resource::<Assets<Image>>().get(&h) { return (i.texture_descriptor.format, i.data.as_ref().unwrap()[..4].to_vec()); }
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            panic!("{file} never came: {:?}", app.world().resource::<AssetServer>().load_state(&h));
        };
        let orange = (TextureFormat::Rgba8UnormSrgb, vec![191, 124, 71, 255]);
        assert_eq!(load(&[], true, "color_8_bits.png"), orange);
        assert_eq!(load(&[], true, "color_16_bits.png"), orange, "a color");
        assert_eq!(load(&[false], true, "color_16_bits.png"), orange, "a color in a shader");
        assert_eq!(load(&[true, false], true, "color_16_bits.png"), orange, "both in shaders");
        assert_eq!(load(&[true], true, "color_8_bits.png"), orange, "8 bits are always the same: the shader takes the color back");
        assert_eq!(load(&[true], true, "color_16_bits.png").0, TextureFormat::Rgba16Unorm, "numbers in a shader");
        assert_eq!(load(&[], false, "color_16_bits.png").0, TextureFormat::Rgba16Unorm, "asked for as numbers");
    }
}
