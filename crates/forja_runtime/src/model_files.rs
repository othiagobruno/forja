//! Models with images in files of their own: a .gltf with its images next to it, and every model that `forja textures` or
//! the phone build wrote again.
//!
//! Bevy loads all the textures of a model, and the model is ready when all of them are. But only its materials keep an
//! image alive: one that no material uses was dropped while it was still loading, and the model waited for it forever, with
//! the game stopped before the first frame. Here the images of a model stay until the model is ready, and then the ones
//! that nobody uses leave the memory.
use crate::*;
use bevy::{asset::{AssetPath, LoadContext}, gltf::{GltfLoaderSettings, extensions::{ErasedGltfExtensionHandler, GltfExtensionHandler, GltfExtensionHandlers}, gltf}};
use std::{collections::HashMap, sync::{Arc, Mutex}};

pub fn plugin(app: &mut App) {
    let held = Held::default();
    listen(app, held.clone());
    app.insert_resource(held).add_systems(PostUpdate, release);
}

/// `h` sees every model that loads from now on.
pub(crate) fn listen(app: &mut App, h: impl ErasedGltfExtensionHandler) {
    let Some(all) = app.world().get_resource::<GltfExtensionHandlers>() else { return };
    // The browser has one thread: nothing can wait for a lock there, and at this point nobody holds it.
    #[cfg(not(target_arch = "wasm32"))]
    all.0.write_blocking().push(Box::new(h));
    #[cfg(target_arch = "wasm32")]
    bevy::tasks::block_on(async { all.0.write().await.push(Box::new(h)) });
}

/// The images of each model that is loading.
#[derive(Resource, Clone, Default)]
struct Held {
    all: Arc<Mutex<HashMap<AssetPath<'static>, Vec<Handle<Image>>>>>,
    /// The model that this copy follows: each load has its own copy.
    model: Option<AssetPath<'static>>,
}
impl GltfExtensionHandler for Held {
    fn dyn_clone(&self) -> Box<dyn ErasedGltfExtensionHandler> { Box::new(self.clone()) }
    fn on_root(&mut self, cx: &mut LoadContext<'_>, _: &gltf::Gltf, _: &GltfLoaderSettings) { self.model = Some(cx.path().clone()); }
    fn on_texture(&mut self, _: &gltf::Texture, image: Handle<Image>) {
        if let Some(m) = &self.model { self.all.lock().unwrap().entry(m.clone()).or_default().push(image); }
    }
}
fn release(held: Res<Held>, server: Res<AssetServer>) {
    let mut all = held.all.lock().unwrap();
    if all.is_empty() { return; }
    all.retain(|model, _| server.get_path_id(model).is_some_and(|id| !settled(&server, id)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{asset::{AssetPlugin, RenderAssetUsages, io::{AssetReader, AssetReaderError, AssetSourceBuilder, AssetSourceId, PathStream, Reader, file::FileAssetReader}},
        gltf::{Gltf, GltfPlugin}, image::{CompressedImageFormats, ImageLoader, ImagePlugin}, render::render_resource::{Extent3d, TextureDimension, TextureFormat}, tasks::futures_lite::future::yield_now};
    use std::{path::Path, sync::atomic::{AtomicBool, Ordering}, time::Duration};

    /// A disk where the images only come when `open` says so.
    struct Slow { disk: FileAssetReader, open: Arc<AtomicBool> }
    impl AssetReader for Slow {
        async fn read<'a>(&'a self, p: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
            while p.extension().is_some_and(|e| e == "png") && !self.open.load(Ordering::Relaxed) { yield_now().await; }
            self.disk.read(p).await
        }
        async fn read_meta<'a>(&'a self, p: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> { self.disk.read_meta(p).await }
        async fn read_directory<'a>(&'a self, p: &'a Path) -> Result<Box<PathStream>, AssetReaderError> { self.disk.read_directory(p).await }
        async fn is_directory<'a>(&'a self, p: &'a Path) -> Result<bool, AssetReaderError> { self.disk.is_directory(p).await }
    }

    /// A model whose second texture is of no material, with images that arrive after the model was read.
    #[test]
    fn a_model_does_not_wait_forever_for_an_image_that_nobody_uses() {
        let dir = std::env::temp_dir().join(format!("forja-model-files-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let red = Image::new_fill(Extent3d { width: 4, height: 4, depth_or_array_layers: 1 }, TextureDimension::D2, &[200, 40, 10, 255], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::all());
        for f in ["paint.png", "spare.png"] { red.clone().try_into_dynamic().unwrap().save(dir.join(f)).unwrap(); }
        std::fs::write(dir.join("lamp.gltf"), r#"{"asset": {"version": "2.0"}, "images": [{"uri": "paint.png"}, {"uri": "spare.png"}],
            "textures": [{"source": 0}, {"source": 1}], "materials": [{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}}]}"#).unwrap();
        let open = Arc::new(AtomicBool::new(false));
        let (root, gate) = (dir.clone(), open.clone());
        let mut app = App::new();
        app.register_asset_source(AssetSourceId::Default, AssetSourceBuilder::new(move || Box::new(Slow { disk: FileAssetReader::new(&root), open: gate.clone() })))
            .add_plugins((MinimalPlugins, AssetPlugin::default(), ImagePlugin::default(), GltfPlugin::default()))
            .register_asset_loader(ImageLoader::new(CompressedImageFormats::NONE)) // the render plugin does it in a game
            .add_plugins(plugin);
        app.finish();
        app.cleanup();
        let model: Handle<Gltf> = app.world().resource::<AssetServer>().load("lamp.gltf");
        let until = |app: &mut App, done: &dyn Fn(&AssetServer) -> bool| (0..2000).any(|_| {
            app.update();
            std::thread::sleep(Duration::from_millis(1));
            done(app.world().resource::<AssetServer>())
        });
        assert!(until(&mut app, &|s| s.load_state(&model).is_loaded()), "the model itself was read");
        for _ in 0..5 { app.update(); }
        assert!(!settled(app.world().resource::<AssetServer>(), &model), "its images are on the way");
        open.store(true, Ordering::Relaxed);
        assert!(until(&mut app, &|s| settled(s, &model)), "the model is ready");
        assert!(app.world().resource::<AssetServer>().is_loaded_with_dependencies(&model));
        // Nothing is held any more: only the image of the material stays.
        for _ in 0..5 { app.update(); }
        assert!(app.world().resource::<Held>().all.lock().unwrap().is_empty());
        let server = app.world().resource::<AssetServer>();
        assert_eq!((server.get_path_id("paint.png").is_some(), server.get_path_id("spare.png").is_some()), (true, false));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
