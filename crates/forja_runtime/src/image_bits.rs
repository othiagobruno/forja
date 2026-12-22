//! What a PNG can have besides a picture with 8 bits per color: 16 bits, or the blocks for the video card.
//!
//! **The blocks** (core::texture::sheet) are how `forja textures` leaves the images of screens: the video card gets them as they are
//! (`blocks`), with a quarter of the memory of the picture or less.
//!
//! **16 bits per color.**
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
use crate::{core::texture::{Packing, mip_count, open_sheet}, *};
use bevy::{asset::{AssetLoader, LoadContext, io::Reader}, image::{CompressedImageFormatSupport, CompressedImageFormats, ImageFormatSetting, ImageLoader, ImageLoaderError, ImageLoaderSettings},
    reflect::TypePath, render::{RenderApp, render_resource::{AstcBlock, AstcChannel, TextureFormat}}};
use std::{collections::HashSet, sync::{Arc, Mutex, OnceLock}};

pub fn plugin(app: &mut App) {
    let read = ReadAs::default();
    app.insert_resource(read.clone());
    // Without the video card nobody looks at the pixels, and blind.rs does not even open them.
    if app.get_sub_app(RenderApp).is_none() { return; }
    let card = Card::default();
    app.register_asset_loader(Pictures(ImageLoader::new(CompressedImageFormats::NONE), read, card.clone()))
        .add_systems(PreStartup, move |formats: Option<Res<CompressedImageFormatSupport>>| { let _ = card.set(formats.map_or(CompressedImageFormats::NONE, |f| f.0)); });
}
/// The compressed formats that the video card reads, known before the first image is asked for.
type Card = Arc<OnceLock<CompressedImageFormats>>;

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

/// Takes the place of Bevy's own loader for PNG and JPG files: the last one registered is the one used. A KTX2 that
/// `forja textures` made names Bevy's in its `.meta`.
#[derive(TypePath)]
struct Pictures(ImageLoader, ReadAs, Card);
impl AssetLoader for Pictures {
    type Asset = Image;
    type Settings = ImageLoaderSettings;
    type Error = ImageLoaderError;
    async fn load(&self, r: &mut dyn Reader, s: &ImageLoaderSettings, ctx: &mut LoadContext<'_>) -> Result<Image, ImageLoaderError> {
        let mut i = open(&self.0, r, s, ctx).await?;
        let format = i.texture_descriptor.format;
        if i.is_compressed() && self.2.get().is_some_and(|c| !c.supports(format)) {
            return Err(std::io::Error::other(format!("this video card does not read {format:?}, the format that the image has in this app")).into());
        }
        if s.is_srgb && s.texture_format.is_none() && !self.1.numbers(&ctx.path().path().to_string_lossy().replace('\\', "/")) { eight(&mut i, true); }
        Ok(i)
    }
    fn extensions(&self) -> &[&str] { &["png", "jpg", "jpeg"] }
}

/// Reads a picture, or what `forja textures` left in its place: a PNG, also with the name of a JPG.
pub(crate) async fn open(all: &ImageLoader, r: &mut dyn Reader, s: &ImageLoaderSettings, ctx: &mut LoadContext<'_>) -> Result<Image, ImageLoaderError> {
    let png = ctx.path().path().extension().is_some_and(|e| e == "png");
    let guess = (!png && matches!(s.format, ImageFormatSetting::FromExtension)).then(|| ImageLoaderSettings { format: ImageFormatSetting::Guess, ..s.clone() });
    let mut i = all.load(r, guess.as_ref().unwrap_or(s), ctx).await?;
    blocks(&mut i);
    Ok(i)
}
/// The pixels of an image that `forja textures` made for a screen are the blocks of the real one, with every level. False: it is
/// a picture, and stays as it is.
fn blocks(i: &mut Image) -> bool {
    let srgb = match i.texture_descriptor.format { TextureFormat::Rgba8UnormSrgb => true, TextureFormat::Rgba8Unorm => false, _ => return false };
    let Some((packing, (width, height))) = i.data.as_mut().and_then(open_sheet) else { return false };
    let d = &mut i.texture_descriptor;
    d.format = match packing {
        Packing::Bc7 if srgb => TextureFormat::Bc7RgbaUnormSrgb,
        Packing::Bc7 => TextureFormat::Bc7RgbaUnorm,
        Packing::Astc(side, _) => TextureFormat::Astc {
            block: match side { 8 => AstcBlock::B8x8, 6 => AstcBlock::B6x6, 5 => AstcBlock::B5x5, _ => AstcBlock::B4x4 },
            channel: if srgb { AstcChannel::UnormSrgb } else { AstcChannel::Unorm },
        },
    };
    (d.size.width, d.size.height, d.mip_level_count) = (width, height, mip_count(width, height));
    true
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

    /// What `forja textures` leaves in the place of a PNG and of a JPG. The card gets the blocks as they are, in the colors that
    /// were asked for. A screen keeps only the full size; what 3D asks for, and the ground, every level.
    #[test]
    fn blocks_inside_a_png_go_to_the_card_as_they_are() {
        use crate::core::texture::{SHEET_ROW, sheet};
        let dir = std::env::temp_dir().join(format!("forja-sheets-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let data = |f: &str| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(f);
        // 10 x 6 pixels in blocks of 4 x 4, level by level: 3 x 2, 2 x 1, 1 and 1.
        let all: Vec<u8> = (0..160).collect();
        for (f, packing) in [("hud.png", Packing::Astc(4, 4)), ("wall.png", Packing::Bc7), ("ground.png", Packing::Bc7)] {
            let px = sheet(packing, (10, 6), &all);
            let size = Extent3d { width: SHEET_ROW as u32, height: (px.len() / SHEET_ROW / 4) as u32, depth_or_array_layers: 1 };
            Image::new(size, TextureDimension::D2, px, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::all()).try_into_dynamic().unwrap().save(dir.join(f)).unwrap();
        }
        std::fs::copy(dir.join("hud.png"), dir.join("photo.jpg")).unwrap();
        std::fs::copy(data("character.jpg"), dir.join("real.jpg")).unwrap();
        let astc = |channel| TextureFormat::Astc { block: AstcBlock::B4x4, channel };
        for card in [true, false] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin { file_path: dir.to_string_lossy().into(), ..default() }, bevy::image::ImagePlugin::default()))
                .init_asset::<StandardMaterial>().init_resource::<crate::thrift::Needs>().init_resource::<crate::terrain::Mips>().add_plugins(crate::mips::plugin);
            let reads = |formats: CompressedImageFormats| Pictures(ImageLoader::new(CompressedImageFormats::NONE), default(), Card::new(formats.into()));
            if card { app.register_asset_loader(reads(CompressedImageFormats::ASTC_LDR | CompressedImageFormats::BC)); } else { app.add_plugins(crate::blind::plugin); }
            app.finish();
            app.cleanup();
            let server = app.world().resource::<AssetServer>().clone();
            let plain: Handle<Image> = server.load_builder().with_settings(|s: &mut ImageLoaderSettings| s.is_srgb = false).load("photo.jpg");
            let [hud, wall, ground, real] = ["hud.png", "wall.png", "ground.png", "real.jpg"].map(|f| server.load::<Image>(f));
            app.world_mut().resource_mut::<crate::thrift::Needs>().mips.insert("wall.png".into());
            app.world_mut().resource_mut::<crate::terrain::Mips>().0.insert(ground.id());
            let every = [&hud, &plain, &wall, &ground, &real];
            for _ in 0..2000 {
                app.update();
                if every.iter().all(|h| app.world().resource::<Assets<Image>>().contains(*h)) { break; }
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            let got = every.map(|h| {
                let i = app.world().resource::<Assets<Image>>().get(h).unwrap_or_else(|| panic!("never came: {:?}", server.load_state(h)));
                (i.texture_descriptor.format, i.size().to_array(), i.texture_descriptor.mip_level_count, i.data.clone())
            });
            // Without a card, only the size counts.
            let want = |format, n| (format, [10, 6], n, card.then(|| all[..if n == 1 { 96 } else { 160 }].to_vec()));
            assert_eq!(got[0], want(astc(AstcChannel::UnormSrgb), 1), "a screen");
            assert_eq!(got[1], want(astc(AstcChannel::Unorm), 1), "with the name of a JPG, and the plain numbers");
            assert_eq!(got[2], want(TextureFormat::Bc7RgbaUnormSrgb, 4), "3D asks for its levels");
            assert_eq!(got[3], want(TextureFormat::Bc7RgbaUnormSrgb, 4), "the ground");
            assert_eq!((got[4].0, got[4].2), (TextureFormat::Rgba8UnormSrgb, 1), "a real JPG");
            assert_ne!(got[4].1, [10, 6]);
            // Later a script puts the image of a screen on a 3D object: the file is read again, for the levels.
            crate::thrift::need(app.world_mut(), "hud.png", &[crate::thrift::Need::Mips]);
            let levels = |app: &App| app.world().resource::<Assets<Image>>().get(&hud).map(|i| i.texture_descriptor.mip_level_count);
            for _ in 0..2000 { app.update(); if levels(&app) == Some(4) { break; } std::thread::sleep(std::time::Duration::from_millis(2)); }
            assert_eq!(levels(&app), Some(4));
            // The app of another kind of device: a message, and not a format that the card refuses.
            if card {
                app.register_asset_loader(reads(CompressedImageFormats::BC));
                std::fs::copy(dir.join("hud.png"), dir.join("other.png")).unwrap();
                let other: Handle<Image> = server.load("other.png");
                for _ in 0..2000 { app.update(); if !server.load_state(&other).is_loading() { break; } std::thread::sleep(std::time::Duration::from_millis(2)); }
                let bevy::asset::LoadState::Failed(e) = server.load_state(&other) else { panic!("it opened") };
                assert!(format!("{e}").contains("does not read Astc"), "{e}");
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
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
                .register_asset_loader(Pictures(ImageLoader::new(CompressedImageFormats::NONE), read, default()));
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
