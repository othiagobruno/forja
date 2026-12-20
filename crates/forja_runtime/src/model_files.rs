//! Models with images in files of their own: a .gltf with its images next to it, and every model that `forja textures` or
//! the phone build wrote again.
//!
//! Bevy loads all the textures of a model, and the model is ready when all of them are. But only its materials keep an
//! image alive: one that no material uses was dropped while it was still loading, and the model waited for it forever, with
//! the game stopped before the first frame. Here the images of a model stay until the model is ready, and then the ones
//! that nobody uses leave the memory.
//!
//! It also measures the meshes as the nodes of the file put them in the world (vertices.rs needs the real size), and reads
//! the light versions that the file has for each one (auto_lod.rs).
use crate::*;
use bevy::{asset::{AssetPath, LoadContext}, gltf::{GltfLoaderSettings, extensions::{ErasedGltfExtensionHandler, GltfExtensionHandler, GltfExtensionHandlers}, gltf}, mesh::MeshVertexAttribute,
    platform::collections::HashMap as BevyMap, render::RenderApp, tasks::ConditionalSendFuture};
use std::{collections::HashMap, sync::{Arc, Mutex}};

pub fn plugin(app: &mut App) {
    // Without a video card nobody sees the light versions.
    let held = Held { light: app.get_sub_app(RenderApp).is_some(), ..Held::default() };
    listen(app, held.clone());
    app.insert_resource(held).add_systems(Last, release);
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

/// What stays of each model while it is loading.
#[derive(Resource, Clone, Default)]
pub(crate) struct Held {
    all: Arc<Mutex<HashMap<AssetPath<'static>, Loading>>>,
    /// The model that this copy follows: each load has its own copy.
    model: Option<AssetPath<'static>>,
    /// There is a video card: somebody sees the light versions.
    light: bool,
}
#[derive(Default)]
struct Loading {
    images: Vec<Handle<Image>>,
    /// How much the nodes enlarge each mesh.
    sizes: Vec<f32>,
    /// Light versions, by mesh and part of the mesh.
    light: HashMap<(usize, usize), Vec<auto_lod::List>>,
}
impl GltfExtensionHandler for Held {
    fn dyn_clone(&self) -> Box<dyn ErasedGltfExtensionHandler> { Box::new(self.clone()) }
    fn on_root(&mut self, cx: &mut LoadContext<'_>, file: &gltf::Gltf, _: &GltfLoaderSettings) {
        self.all.lock().unwrap().insert(cx.path().clone(), Loading { sizes: sizes(file), ..default() });
        self.model = Some(cx.path().clone());
    }
    fn on_texture(&mut self, _: &gltf::Texture, image: Handle<Image>) {
        if let Some(m) = &self.model { self.all.lock().unwrap().entry(m.clone()).or_default().images.push(image); }
    }
    fn on_gltf_primitive(&mut self, _: &mut LoadContext<'_>, file: &gltf::Gltf, mesh: &gltf::Mesh, part: &gltf::Primitive, data: &[Vec<u8>], _: &BevyMap<Box<str>, MeshVertexAttribute>,
        _: bool, _: bool, _: &mut Option<Mesh>) -> impl ConditionalSendFuture<Output = ()> {
        let v = if self.light { auto_lod::lists(file, part, data) } else { vec![] };
        if let Some(m) = self.model.as_ref().filter(|_| !v.is_empty()) { self.all.lock().unwrap().entry(m.clone()).or_default().light.insert((mesh.index(), part.index()), v); }
        async {}
    }
}
impl Held {
    /// About a mesh that just arrived: how many times bigger it is in the world than in the file, and its light versions.
    pub(crate) fn mesh(&self, path: &AssetPath<'_>) -> (f32, Vec<auto_lod::List>) {
        let mut all = self.all.lock().unwrap();
        let Some((l, (mesh, part))) = all.get_mut(&path.without_label().into_owned()).zip(path.label().and_then(numbers)) else { return (1.0, vec![]) };
        (l.sizes.get(mesh).copied().filter(|s| *s > 0.0).unwrap_or(1.0), l.light.remove(&(mesh, part)).unwrap_or_default())
    }
}
/// The mesh and the part that Bevy calls "Mesh3/Primitive1".
fn numbers(label: &str) -> Option<(usize, usize)> {
    let (mesh, part) = label.strip_prefix("Mesh")?.split_once("/Primitive")?;
    Some((mesh.parse().ok()?, part.parse().ok()?))
}
/// The biggest scale of each mesh, with all the nodes above it. 0 = no node shows it, or only with bones.
fn sizes(file: &gltf::Document) -> Vec<f32> {
    let mut v = vec![0.0f32; file.meshes().len()];
    let mut todo: Vec<(gltf::Node, Mat4)> = file.scenes().flat_map(|s| s.nodes()).map(|n| (n, Mat4::IDENTITY)).collect();
    // A broken file may have a node inside itself: Bevy refuses it later, here it only must not turn forever.
    for _ in 0..file.nodes().len() * file.scenes().len() {
        let Some((n, above)) = todo.pop() else { break };
        let here = above * Mat4::from_cols_array_2d(&n.transform().matrix());
        if let Some(m) = n.mesh() && n.skin().is_none() { v[m.index()] = [here.x_axis, here.y_axis, here.z_axis].iter().map(|a| a.length()).fold(v[m.index()], f32::max); }
        todo.extend(n.children().map(|c| (c, here)));
    }
    v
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

    #[test]
    fn a_mesh_has_the_size_that_its_nodes_give() {
        let file = gltf::Gltf::from_slice_without_validation(br#"{"asset": {"version": "2.0"}, "scenes": [{"nodes": [0, 3, 5]}], "meshes": [{"primitives": []}, {"primitives": []}, {"primitives": []}, {"primitives": []}],
            "nodes": [{"scale": [0.01, 0.01, 0.01], "children": [1, 2]}, {"mesh": 0}, {"mesh": 0, "scale": [1, 4, 2], "rotation": [0, 0.7071068, 0, 0.7071068]}, {"mesh": 1, "translation": [900, 0, 0]}, {"mesh": 2}, {"mesh": 1, "matrix": [50,0,0,0, 0,50,0,0, 0,0,50,0, 0,0,0,1]}]}"#).unwrap();
        let v = sizes(&file);
        assert!(v.iter().zip([0.04, 50.0, 0.0, 0.0]).all(|(a, b)| (a - b).abs() < 1e-5) && v.len() == 4, "{v:?}");
        let held = Held::default();
        held.all.lock().unwrap().insert("models/a.glb".into(), Loading { sizes: v, light: [((1, 3), vec![(0.5, vec![0, 1, 2])])].into_iter().collect(), ..default() });
        assert_eq!(held.mesh(&AssetPath::parse("models/a.glb#Mesh1/Primitive3")), (50.0, vec![(0.5, vec![0, 1, 2])]));
        let of = |p: &str| { let (size, light) = held.mesh(&AssetPath::parse(p)); assert!(light.is_empty(), "{p}: they go only once"); size };
        assert_eq!((of("models/a.glb#Mesh1/Primitive3"), of("models/a.glb#Mesh2/Primitive0"), of("models/a.glb#Mesh9/Primitive0"), of("models/b.glb#Mesh1/Primitive0"), of("models/a.glb")), (50.0, 1.0, 1.0, 1.0, 1.0));
        // A node inside itself.
        let file = gltf::Gltf::from_slice_without_validation(br#"{"asset": {"version": "2.0"}, "scenes": [{"nodes": [0]}], "nodes": [{"children": [0]}]}"#).unwrap();
        assert!(sizes(&file).is_empty());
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
