//! A game that plays without the video card (`forja run` with no pictures, tests): nobody looks at the pixels, so the
//! picture files are not opened. Only their size is read, and the pictures inside a model become 1 pixel. Models are read
//! a few at a time.
//!
//! Before, a scene with 75 vehicles took 2.1 GB for a moment, now 0.2 GB: all the files were together in memory, and their
//! pictures were opened in full and thrown away in the same frame (docs/BENCH.md, "Agents' builds and tests"). A picture file
//! that is cut short or of another kind is still opened, so it gives its error.
use crate::{core::texture::SHEET_ROW, *};
use bevy::{asset::{AssetLoader, LoadContext, RenderAssetUsages, io::{Reader, VecReader}}, gltf::{GltfError, GltfLoader, GltfLoaderSettings, extensions::GltfExtensionHandlers},
    image::{CompressedImageFormats, ImageLoader, ImageLoaderError, ImageLoaderSettings}, mesh::MeshCompressionArgs, reflect::TypePath,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat}, tasks::IoTaskPool};
use serde_json::{Value, json};
use std::{future::poll_fn, sync::Mutex, task::{Poll, Waker}};

/// Takes the place of Bevy's own loaders of pictures and models: the last one registered is the one used.
pub fn plugin(app: &mut App) {
    let none = CompressedImageFormats::NONE;
    let extensions = app.world().get_resource::<GltfExtensionHandlers>().map(|e| e.0.clone()).unwrap_or_default();
    app.register_asset_loader(Pictures(ImageLoader::new(none))).register_asset_loader(Models(GltfLoader {
        supported_compressed_formats: none, custom_vertex_attributes: default(), default_sampler: default(), default_convert_coordinates: default(),
        extensions, default_skinned_mesh_bounds_policy: default(), default_mesh_compression: MeshCompressionArgs::none(),
    }, default()));
}

#[derive(TypePath)]
struct Pictures(ImageLoader);
impl AssetLoader for Pictures {
    type Asset = Image;
    type Settings = ImageLoaderSettings;
    type Error = ImageLoaderError;
    async fn load(&self, r: &mut dyn Reader, s: &ImageLoaderSettings, ctx: &mut LoadContext<'_>) -> Result<Image, ImageLoaderError> {
        let mut b = vec![];
        r.read_to_end(&mut b).await?;
        // Read by the game itself (relief of a terrain, faces of a probe) or cut in layers: the pixels count.
        let only_drawn = s.asset_usage.contains(RenderAssetUsages::RENDER_WORLD) && s.array_layout.is_none() && s.expand_grayscale;
        let ext = ctx.path().path().extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default();
        match size(&b, &ext) {
            Some((width, height)) if only_drawn => {
                let format = s.texture_format.unwrap_or(if s.is_srgb { TextureFormat::Rgba8UnormSrgb } else { TextureFormat::Rgba8Unorm });
                let mut i = Image::new_uninit(Extent3d { width, height, depth_or_array_layers: 1 }, TextureDimension::D2, format, s.asset_usage);
                i.sampler = s.sampler.clone();
                Ok(i)
            }
            _ => {
                let mut i = crate::image_bits::open(&self.0, &mut VecReader::new(b), s, ctx).await?;
                // The blocks for a card that is not there.
                if i.is_compressed() { i.data = None; }
                Ok(i)
            }
        }
    }
    fn extensions(&self) -> &[&str] { &["png", "jpg", "jpeg"] }
}

#[derive(TypePath)]
struct Models(GltfLoader, Line);
impl AssetLoader for Models {
    type Asset = Gltf;
    type Settings = GltfLoaderSettings;
    type Error = GltfError;
    async fn load(&self, r: &mut dyn Reader, s: &GltfLoaderSettings, ctx: &mut LoadContext<'_>) -> Result<Gltf, GltfError> {
        // One for each thread: the file is read by the thread itself (ready.rs).
        let _place = self.1.enter(IoTaskPool::get().thread_num()).await;
        let mut b = vec![];
        r.read_to_end(&mut b).await?;
        blank(&mut b);
        GltfLoader::load_gltf(&self.0, &b, ctx, s).await
    }
    fn extensions(&self) -> &[&str] { &["glb"] }
}

/// How many are being read, and who waits for a place. Bevy starts all the models of a scene together, and while one waits
/// for its pictures the same thread starts another one inside it.
#[derive(Default)]
struct Line(Mutex<(usize, Vec<Waker>)>);
impl Line {
    async fn enter(&self, room: usize) -> Place<'_> {
        poll_fn(|cx| {
            let mut l = self.0.lock().unwrap();
            if l.0 < room {
                l.0 += 1;
                return Poll::Ready(Place(self));
            }
            l.1.push(cx.waker().clone());
            Poll::Pending
        }).await
    }
}
/// Given back when the model is ready, when it fails and when the game gives up on it.
struct Place<'a>(&'a Line);
impl Drop for Place<'_> {
    fn drop(&mut self) {
        let mut l = self.0.0.lock().unwrap();
        l.0 -= 1;
        let waiting = std::mem::take(&mut l.1);
        drop(l);
        // All of them look again: one that gave up does not keep the place from the others.
        waiting.into_iter().for_each(Waker::wake);
    }
}

/// Width and height of a whole PNG or JPEG with 8 bits per color. None: not that, or cut short, and the decoder says what is
/// wrong with it. Or as wide as the files of `forja textures`: the size of the picture is inside.
fn size(b: &[u8], ext: &str) -> Option<(u32, u32)> {
    let num = |at: usize, n: usize| Some(b.get(at..at + n)?.iter().fold(0, |a, v| a << 8 | *v as u32));
    let (w, h) = match ext {
        "png" if b.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR") && b.ends_with(b"IEND\xaeB`\x82") && num(24, 1)? <= 8 && num(16, 4)? != SHEET_ROW as u32 => (num(16, 4)?, num(20, 4)?),
        "jpg" | "jpeg" if b.starts_with(b"\xff\xd8") && b.ends_with(b"\xff\xd9") => {
            let mut at = 2;
            loop {
                match num(at, 2)? {
                    // The part with the size: 8 bits per color, gray or 3 colors.
                    0xffc0..=0xffc2 if num(at + 4, 1)? == 8 && matches!(num(at + 9, 1)?, 1 | 3) => break (num(at + 7, 2)?, num(at + 5, 2)?),
                    0xffc4 | 0xffdb | 0xffdd | 0xffe0..=0xffef | 0xfffe => at += 2 + num(at + 2, 2)? as usize,
                    _ => return None,
                }
            }
        }
        _ => return None,
    };
    (w > 0 && h > 0).then_some((w, h))
}

/// A PNG with 1 white pixel.
const DOT: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR42mP4//8/AAX+Av4zEpUUAAAAAElFTkSuQmCC";

/// The pictures that come with a .glb, inside it or in the .bin next to it, become `DOT` in its text part. None: there are
/// none, or it is not a whole .glb, and it stays as it came.
fn blank(b: &mut Vec<u8>) -> Option<()> {
    // 12 bytes of header, with the length of the file at the end. Then the text, after its length and its kind.
    let len = u32::from_le_bytes(b.get(12..16)?.try_into().ok()?) as usize;
    if !b.starts_with(b"glTF") || b.get(16..20)? != b"JSON" { return None; }
    let mut doc: Value = serde_json::from_slice(b.get(20..20 + len)?).ok()?;
    for p in doc.get_mut("images")?.as_array_mut()? { if p.get("bufferView").is_some() { *p = json!({ "uri": DOT }); } }
    let mut text = doc.to_string();
    while !text.len().is_multiple_of(4) { text.push(' '); }
    b[12..16].copy_from_slice(&(text.len() as u32).to_le_bytes());
    b.splice(20..20 + len, text.into_bytes());
    let all = b.len() as u32;
    b[8..12].copy_from_slice(&all.to_le_bytes());
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::image::{ImageSampler, ImageType};

    fn open(b: &[u8], kind: ImageType) -> Image { Image::from_buffer(b, kind, CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::all()).unwrap() }
    fn data(f: &str) -> Vec<u8> { std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(f)).unwrap() }

    #[test]
    fn the_size_is_the_one_the_decoder_gives() {
        for f in ["tilemap.png", "character.png", "character.jpg"] {
            let (b, ext) = (data(f), &f[f.len() - 3..]);
            let i = open(&b, ImageType::Extension(ext));
            assert_eq!(size(&b, ext), Some((i.width(), i.height())), "{f}");
            assert_eq!(i.texture_descriptor.format, TextureFormat::Rgba8UnormSrgb, "{f}");
            // Cut short, with the wrong name or empty: the decoder gives the error.
            for (b, ext) in [(&b[..b.len() - 20], ext), (&b[..20], ext), (&b[..0], ext), (&b[..], if ext == "png" { "jpg" } else { "png" })] { assert_eq!(size(b, ext), None, "{f}"); }
        }
    }

    /// The parts of a .glb, as the format says: text and data.
    fn parts(b: &[u8]) -> (Value, &[u8]) {
        let num = |at: usize| u32::from_le_bytes(b[at..at + 4].try_into().unwrap()) as usize;
        assert_eq!((&b[..4], num(8), num(12) % 4, &b[16..20]), (&b"glTF"[..], b.len(), 0, &b"JSON"[..]));
        (serde_json::from_slice(&b[20..20 + num(12)]).unwrap(), &b[20 + num(12)..])
    }

    #[test]
    fn the_pictures_of_a_model_become_1_pixel_and_the_rest_stays() {
        let glb = |buffer: Value, images: Value, data: &[u8]| {
            let mut t = json!({"asset": {"version": "2.0"}, "nodes": [{"name": "images", "translation": [0.1, 1e-7, -3.4028235e38]}], "images": images, "buffers": [buffer]}).to_string();
            while !t.len().is_multiple_of(4) { t.push(' '); }
            [b"glTF", &2u32.to_le_bytes()[..], &((20 + t.len() + data.len()) as u32).to_le_bytes(), &(t.len() as u32).to_le_bytes(), b"JSON", t.as_bytes(), data].concat()
        };
        let inside = || json!([{"bufferView": 1, "mimeType": "image/png"}, {"name": "a", "bufferView": 2, "mimeType": "image/webp"}, {"uri": "a.png"}]);
        // With the data in the same file, and in a .bin next to it.
        for (buffer, data) in [(json!({"byteLength": 4}), &b"\x04\0\0\0BIN\0abcd"[..]), (json!({"uri": "a.bin", "byteLength": 4}), &[][..])] {
            let (was, mut b) = (glb(buffer.clone(), inside(), data), glb(buffer, inside(), data));
            assert!(blank(&mut b).is_some());
            let ((mut a, data), (z, left)) = (parts(&was), parts(&b));
            a["images"] = json!([{"uri": DOT}, {"uri": DOT}, {"uri": "a.png"}]);
            assert_eq!((a, data), (z, left));
        }
        // No pictures, or not a whole model: nothing changes, and nothing breaks.
        let whole = glb(json!({"byteLength": 4}), inside(), &[]);
        for was in [0, 3, 14, 30, 200].map(|n| whole[..n].to_vec()).into_iter().chain([glb(json!({}), Value::Null, &[]), data("character.png")]) {
            let mut b = was.clone();
            assert!(blank(&mut b).is_none() && b == was);
        }
    }

    #[test]
    fn the_pixel_is_a_picture_that_opens() {
        let letters = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let b: Vec<u8> = DOT.split_once(',').unwrap().1.as_bytes().chunks(4)
            .flat_map(|c| c.iter().fold(0u32, |n, c| n << 6 | letters.iter().position(|l| l == c).unwrap() as u32).to_be_bytes().into_iter().skip(1)).collect();
        assert_eq!(open(&b, ImageType::MimeType("image/png")).size(), UVec2::ONE);
    }

    #[test]
    fn only_some_models_are_read_at_the_same_time() {
        use bevy::tasks::{block_on, futures::now_or_never};
        let line = Line::default();
        let (a, b) = (block_on(line.enter(2)), block_on(line.enter(2)));
        assert!(now_or_never(line.enter(2)).is_none(), "no place left");
        // The one that gave up above does not keep the place.
        drop(a);
        let c = now_or_never(line.enter(2)).expect("a place is free again");
        drop((b, c));
        assert_eq!(line.0.lock().unwrap().0, 0);
        // One that waits goes on by itself when the place is free.
        let first = block_on(line.enter(1));
        std::thread::scope(|s| {
            let other = s.spawn(|| drop(block_on(line.enter(1))));
            while line.0.lock().unwrap().1.is_empty() { std::thread::yield_now(); }
            drop(first);
            other.join().unwrap();
        });
    }
}
