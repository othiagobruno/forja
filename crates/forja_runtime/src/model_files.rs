//! What the engine does with a model while Bevy loads it.
//!
//! - **Compact geometry:** `forja textures` and the builds write the points and the triangles of each mesh in about a quarter
//!   of their size (forja_core::compact). Here they open, and Bevy goes on as if it had read them from a common file.
//! - **Sizes and light versions:** how big the nodes of the file make each mesh in the world (vertices.rs needs it), and the
//!   shorter lists of triangles for far away (auto_lod.rs), which come in the same block.
//! - **What stays in memory:** the points and the triangles alone, as small as in the file. When nobody reads them for a while,
//!   only their place in the file stays (`Points`, thrift.rs), and `again` reads them from there.
//! - **Images in files of their own:** a .gltf with its images next to it, and every model that was written again.
//!
//! Bevy loads all the textures of a model, and the model is ready when all of them are. But only its materials keep an
//! image alive: one that no material uses was dropped while it was still loading, and the model waited for it forever, with
//! the game stopped before the first frame. Here the images of a model stay until the model is ready, and then the ones
//! that nobody uses leave the memory.
//!
//! For the same reason a model that started to load arrives, also when the object that asked for it is gone (`scene`), or shows
//! another one by then (`ready`).
use crate::{core::compact::{EXTENSION, Geometry, Packed, Spot}, *};
use bevy::{asset::{AssetLoadError, AssetPath, LoadContext, LoadState, RenderAssetUsages, io::SeekableReader}, gltf::{GltfAssetLabel, GltfLoaderSettings, extensions::{ErasedGltfExtensionHandler, GltfExtensionHandler, GltfExtensionHandlers}, gltf},
    mesh::{Indices, MeshVertexAttribute, PrimitiveTopology, VertexAttributeValues}, platform::{collections::HashMap as BevyMap, time::Instant}, render::RenderApp, tasks::{ConditionalSendFuture, futures_lite::{AsyncReadExt, AsyncSeekExt}},
    world_serialization::{WorldAsset, WorldInstance, WorldInstanceReady, WorldInstanceSpawner}};
use std::{collections::HashMap, io::SeekFrom, sync::{Arc, Mutex}};

pub fn plugin(app: &mut App) {
    // Without a video card nobody sees the light versions.
    let held = Held { light: app.get_sub_app(RenderApp).is_some(), ..Held::default() };
    listen(app, held.clone());
    app.insert_resource(held).init_resource::<Coming>().add_systems(Last, release).add_observer(ready);
}

/// The model that an object shows is in the scene with all its parts: the first time, after a change of model or of its file.
#[derive(EntityEvent)]
pub(crate) struct ModelReady { pub(crate) entity: Entity }

/// A model arrived. An object may show another one by then: Bevy takes a model that is in the scene away, but not one that was
/// still being read, and the object kept both. The late one goes away here, before anybody sees it.
fn ready(ev: On<WorldInstanceReady>, shown: Query<&WorldInstance>, mut cmd: Commands) {
    let (entity, late) = (ev.entity, ev.instance_id);
    if shown.get(entity).is_ok_and(|s| **s != late) {
        cmd.queue(move |w: &mut World| w.resource_scope(|w, mut all: Mut<WorldInstanceSpawner>| all.despawn_instance_sync(w, &late)));
    } else { cmd.trigger(ModelReady { entity }); }
}

/// The scenes of models that are still loading. To load a part of a file, Bevy marks the whole file as on its way. When the last
/// one who wanted the part leaves, it stops, and the mark stays: who waits for the file waits forever. A game that changed scenes
/// while the models of its scripts were coming never opened a scene with one of them. Here they stay until they arrive.
#[derive(Resource, Default)]
struct Coming(Vec<Handle<WorldAsset>>);

/// The scene of a model, for an object to show.
pub(crate) fn scene(world: &mut World, path: &str) -> Handle<WorldAsset> {
    let server = world.resource::<AssetServer>().clone();
    let h = server.load(GltfAssetLabel::Scene(0).from_asset(path.to_string()));
    if !settled(&server, h.id()) {
        let mut c = world.get_resource_or_init::<Coming>();
        if !c.0.contains(&h) { c.0.push(h.clone()); }
    }
    h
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
    /// Where Bevy wants the meshes of that model.
    usage: RenderAssetUsages,
    /// There is a video card: somebody sees the light versions.
    light: bool,
}
#[derive(Default)]
struct Loading {
    images: Vec<Handle<Image>>,
    /// How much the nodes enlarge each mesh.
    sizes: Vec<f32>,
    /// By mesh and part of the mesh.
    parts: HashMap<(usize, usize), Part>,
}
/// What comes in the block of a compact mesh, besides the mesh.
#[derive(Default)]
struct Part { light: Vec<auto_lod::List>, points: Option<Points> }
/// The points and the triangles of a compact mesh.
pub(crate) struct Points {
    pub(crate) spot: Spot,
    /// Where to read them again. None = nowhere: they stay in memory.
    pub(crate) place: Option<Place>,
    /// As small as in the file. None = only the file has them.
    pub(crate) here: Option<Packed>,
    /// When somebody read them for the last time.
    pub(crate) used: Instant,
}
/// The file with the block of a compact mesh, and the first byte of it.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Place {
    pub(crate) file: AssetPath<'static>,
    at: u64,
    /// The file is a .glb: `at` counts from its data, which comes after the description.
    glb: bool,
}
impl Place {
    fn of(cx: &LoadContext<'_>, view: &gltf::buffer::View) -> Option<Self> {
        let (file, glb) = match view.buffer().source() {
            gltf::buffer::Source::Bin => (cx.path().clone_owned(), true),
            // Inside the text of the file, or with a name that has to be decoded: the points stay in memory.
            gltf::buffer::Source::Uri(u) if u.starts_with("data:") || u.contains('%') => return None,
            gltf::buffer::Source::Uri(u) => (cx.path().resolve_embed_str(u).ok()?, false),
        };
        Some(Place { file, at: view.offset() as u64, glb })
    }
}
/// Reads the points of some meshes of one file again. None = the file is not there any more, or it changed.
pub(crate) async fn again(server: &AssetServer, file: &AssetPath<'_>, list: impl Iterator<Item = (Place, Spot)>) -> Vec<Option<Packed>> {
    async fn piece(f: &mut dyn SeekableReader, from: u64, size: usize, to: &mut Vec<u8>) -> Option<()> {
        f.seek(SeekFrom::Start(from)).await.ok()?;
        let old = to.len();
        to.resize(old + size, 0);
        f.read_exact(&mut to[old..]).await.ok()
    }
    let Ok(source) = server.get_source(file.source()) else { return list.map(|_| None).collect() };
    let mut open = source.reader().read(file.path()).await.ok();
    let mut f = open.as_mut().and_then(|f| f.seekable().ok());
    // A .glb: 12 bytes, the size of the description, 4 bytes, the description, and 8 bytes before the data.
    let mut data = None;
    if let Some(f) = f.as_mut() {
        let mut b = vec![];
        if piece(*f, 12, 4, &mut b).await.is_some() { data = b.first_chunk().map(|b| 28 + u32::from_le_bytes(*b) as u64); }
    }
    let mut all = vec![];
    for (place, spot) in list {
        let mut b = vec![];
        let mut fine = f.is_some() && !(place.glb && data.is_none());
        let start = place.at + if place.glb { data.unwrap_or(0) } else { 0 };
        for p in spot.pieces() { if fine && let Some(f) = f.as_mut() { fine = piece(*f, start + p.start, (p.end - p.start) as usize, &mut b).await.is_some(); } }
        all.push(if fine { spot.packed(&b) } else { None });
    }
    all
}
/// What thrift.rs asks about a mesh that just arrived.
pub(crate) struct About {
    /// How many times bigger it is in the world than in the file.
    pub(crate) size: f32,
    pub(crate) light: Vec<auto_lod::List>,
    /// Its points and triangles, if the model is compact.
    pub(crate) points: Option<Points>,
}
impl Default for About { fn default() -> Self { About { size: 1.0, light: vec![], points: None } } }
impl GltfExtensionHandler for Held {
    fn dyn_clone(&self) -> Box<dyn ErasedGltfExtensionHandler> { Box::new(self.clone()) }
    fn on_root(&mut self, cx: &mut LoadContext<'_>, file: &gltf::Gltf, settings: &GltfLoaderSettings) {
        self.all.lock().unwrap().insert(cx.path().clone(), Loading { sizes: sizes(file), ..default() });
        (self.model, self.usage) = (Some(cx.path().clone()), settings.load_meshes);
    }
    fn on_texture(&mut self, _: &gltf::Texture, image: Handle<Image>) {
        if let Some(m) = &self.model { self.all.lock().unwrap().entry(m.clone()).or_default().images.push(image); }
    }
    fn on_gltf_primitive(&mut self, cx: &mut LoadContext<'_>, file: &gltf::Gltf, mesh: &gltf::Mesh, part: &gltf::Primitive, data: &[Vec<u8>], _: &BevyMap<Box<str>, MeshVertexAttribute>,
        bones: bool, _: bool, out: &mut Option<Mesh>) -> impl ConditionalSendFuture<Output = ()> {
        if let Some(v) = part.extension_value(EXTENSION) {
            let view = v["bufferView"].as_u64().and_then(|i| file.views().nth(i as usize));
            match view.as_ref().and_then(|v| Geometry::open(data.get(v.buffer().index())?.get(v.offset()..v.offset() + v.length())?)) {
                Some((mut g, packed, spot)) => {
                    // Without normals Bevy gives each triangle points of its own, and the lists no longer match.
                    let light = if self.light && !g.normals.is_empty() { std::mem::take(&mut g.light) } else { Vec::new() };
                    let points = Points { spot, place: view.and_then(|v| Place::of(cx, &v)), here: Some(packed), used: Instant::now() };
                    if let Some(m) = &self.model { self.all.lock().unwrap().entry(m.clone()).or_default().parts.insert((mesh.index(), part.index()), Part { light, points: Some(points) }); }
                    *out = Some(open(g, self.usage, bones));
                }
                None => {
                    error!("{}: a mesh of the ready copy of this model is damaged and does not show. Delete the .forja/textures folder of the project and run `forja textures` again", cx.path());
                    // A triangle without area in its place: the rest of the model is there.
                    let nothing = Geometry { points: vec![[0.0; 3]; 3], normals: vec![[0.0, 1.0, 0.0]; 3], uvs: [vec![[0.0; 2]; 3], vec![]], triangles: vec![0, 1, 2], ..Geometry::default() };
                    *out = Some(open(nothing, self.usage, bones));
                }
            }
        }
        async {}
    }
    /// The small world with the nodes of the scene stays in memory as long as the model: only with what its nodes use.
    fn on_scene_completed(&mut self, _: &mut LoadContext<'_>, _: &gltf::Scene, _: Entity, nodes: &mut World) { nodes.compact(); }
}
/// The mesh that a common file would give. `bones`: a node with a skeleton shows it.
fn open(g: Geometry, usage: RenderAssetUsages, bones: bool) -> Mesh {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, usage);
    let short = g.points.len() <= u16::MAX as usize;
    m.insert_indices(if short { Indices::U16(g.triangles.iter().map(|v| *v as u16).collect()) } else { Indices::U32(g.triangles) });
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, g.points);
    if !g.normals.is_empty() { m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, g.normals); }
    if !g.tangents.is_empty() { m.insert_attribute(Mesh::ATTRIBUTE_TANGENT, g.tangents); }
    for (a, uv) in [Mesh::ATTRIBUTE_UV_0, Mesh::ATTRIBUTE_UV_1].into_iter().zip(g.uvs) { if !uv.is_empty() { m.insert_attribute(a, uv); } }
    if !g.colors.is_empty() { m.insert_attribute(Mesh::ATTRIBUTE_COLOR, g.colors); }
    if bones && !g.joints.is_empty() { m.insert_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, VertexAttributeValues::Uint16x4(g.joints)); }
    if bones && !g.weights.is_empty() { m.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, g.weights); }
    m
}
impl Held {
    /// About a mesh that just arrived. Its parts go only once.
    pub(crate) fn mesh(&self, path: &AssetPath<'_>) -> About {
        let mut all = self.all.lock().unwrap();
        let Some((l, (mesh, part))) = all.get_mut(&path.without_label().into_owned()).zip(path.label().and_then(numbers)) else { return About::default() };
        let Part { light, points } = l.parts.remove(&(mesh, part)).unwrap_or_default();
        About { size: l.sizes.get(mesh).copied().filter(|s| *s > 0.0).unwrap_or(1.0), light, points }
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
fn release(held: Res<Held>, mut coming: ResMut<Coming>, server: Res<AssetServer>, sc: Option<Res<script::Scripts>>) {
    if !coming.0.is_empty() {
        coming.0.retain(|h| {
            if !settled(&server, h.id()) { return true; }
            // The file came with no scene inside. Bevy says only that this part is missing, and the mark stays here too: read
            // once more, the file as a whole arrives.
            if let LoadState::Failed(e) = server.load_state(h.id()) && let AssetLoadError::MissingLabel { base_path, .. } = &*e {
                server.reload(base_path.clone());
                if let Some(sc) = &sc { sc.shared.lock().unwrap().error(format!("model '{base_path}' has no scene inside, so it doesn't show: export it again with its objects in a scene")); }
            }
            false
        });
    }
    let mut all = held.all.lock().unwrap();
    if all.is_empty() { return; }
    all.retain(|model, _| server.get_path_id(model).is_some_and(|id| !settled(&server, id)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{asset::{AssetPlugin, RenderAssetUsages, io::{AssetReader, AssetReaderError, AssetSourceBuilder, AssetSourceId, PathStream, Reader, file::FileAssetReader}},
        gltf::{Gltf, GltfPlugin}, image::{CompressedImageFormats, ImageLoader, ImagePlugin}, mesh::MeshPlugin, render::render_resource::{Extent3d, TextureDimension, TextureFormat}, tasks::futures_lite::future::yield_now,
        world_serialization::WorldSerializationPlugin};
    use std::{path::Path, sync::atomic::{AtomicBool, Ordering}, time::Duration};

    /// A disk where the images and the data of the models only come when `open` says so.
    struct Slow { disk: FileAssetReader, open: Arc<AtomicBool> }
    impl AssetReader for Slow {
        async fn read<'a>(&'a self, p: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
            while p.extension().is_some_and(|e| e == "png" || e == "bin") && !self.open.load(Ordering::Relaxed) { yield_now().await; }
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
        let part = Part { light: vec![(0.5, vec![0, 1, 2])], points: None };
        held.all.lock().unwrap().insert("models/a.glb".into(), Loading { sizes: v, parts: [((1, 3), part)].into_iter().collect(), ..default() });
        let a = held.mesh(&AssetPath::parse("models/a.glb#Mesh1/Primitive3"));
        assert_eq!((a.size, a.light), (50.0, vec![(0.5, vec![0, 1, 2])]));
        let of = |p: &str| { let a = held.mesh(&AssetPath::parse(p)); assert!(a.light.is_empty(), "{p}: they go only once"); a.size };
        assert_eq!((of("models/a.glb#Mesh1/Primitive3"), of("models/a.glb#Mesh2/Primitive0"), of("models/a.glb#Mesh9/Primitive0"), of("models/b.glb#Mesh1/Primitive0"), of("models/a.glb")), (50.0, 1.0, 1.0, 1.0, 1.0));
        // A node inside itself.
        let file = gltf::Gltf::from_slice_without_validation(br#"{"asset": {"version": "2.0"}, "scenes": [{"nodes": [0]}], "nodes": [{"children": [0]}]}"#).unwrap();
        assert!(sizes(&file).is_empty());
    }

    /// A compact model gives Bevy the mesh that a common one gives, with its light versions; a damaged one gives none.
    #[test]
    fn a_compact_model_loads_like_a_common_one() {
        let dir = std::env::temp_dir().join(format!("forja-compact-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let points: Vec<[f32; 3]> = (0..9).map(|i| [(i % 3) as f32, 0.0, (i / 3) as f32]).collect();
        let g = Geometry {
            normals: vec![[0.0, 1.0, 0.0]; 9], uvs: [points.iter().map(|p| [p[0] / 2.0, p[2] / 2.0]).collect(), vec![]], joints: vec![[0, 0, 0, 0]; 9], weights: vec![[1.0, 0.0, 0.0, 0.0]; 9],
            triangles: [0, 1, 3, 4].iter().flat_map(|q| [*q, q + 3, q + 1, q + 1, q + 3, q + 4]).collect(), light: vec![(0.25, vec![0, 6, 2, 2, 6, 8])], points, ..default()
        };
        let save = |name: &str, change: &dyn Fn(&mut Vec<u8>)| {
            let mut b = g.write(1.0, false).unwrap();
            let [lo, hi] = Geometry::bounds(&b).unwrap();
            change(&mut b);
            let doc = serde_json::json!({"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0}], "extensionsUsed": [EXTENSION], "buffers": [{"uri": format!("{name}.bin"), "byteLength": b.len()}],
                "bufferViews": [{"buffer": 0, "byteLength": b.len()}], "accessors": [{"bufferView": 0, "componentType": 5126, "count": 2, "type": "VEC3", "min": lo, "max": hi}],
                "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "extensions": {EXTENSION: {"bufferView": 0}}}]}]});
            std::fs::write(dir.join(format!("{name}.gltf")), doc.to_string()).unwrap();
            std::fs::write(dir.join(format!("{name}.bin")), b).unwrap();
        };
        save("floor", &|_| {});
        save("cut", &|b| b.truncate(b.len() / 2));
        let root = dir.clone();
        let mut app = App::new();
        app.register_asset_source(AssetSourceId::Default, AssetSourceBuilder::new(move || Box::new(FileAssetReader::new(&root))))
            .add_plugins((MinimalPlugins, AssetPlugin::default(), ImagePlugin::default(), WorldSerializationPlugin, MeshPlugin, GltfPlugin::default()))
            .register_asset_loader(ImageLoader::new(CompressedImageFormats::NONE));
        // Without the plugin, which gives back what it holds as soon as the model is ready.
        let held = Held { light: true, ..Held::default() };
        listen(&mut app, held.clone());
        app.finish();
        app.cleanup();
        let mut load = |name: &str| {
            let h: Handle<Mesh> = app.world().resource::<AssetServer>().load(format!("{name}.gltf#Mesh0/Primitive0"));
            assert!((0..2000).any(|_| { app.update(); std::thread::sleep(Duration::from_millis(1)); app.world().resource::<Assets<Mesh>>().get(&h).is_some() }), "{name} loads");
            (app.world().resource::<Assets<Mesh>>().get(&h).unwrap().clone(), held.mesh(&AssetPath::parse(&format!("{name}.gltf#Mesh0/Primitive0"))))
        };
        let (m, About { light, points: kept, .. }) = load("floor");
        assert_eq!((m.count_vertices(), m.indices().unwrap().len(), m.asset_usage), (9, 24, RenderAssetUsages::default()));
        assert!(matches!(m.indices(), Some(Indices::U16(_))) && !m.contains_attribute(Mesh::ATTRIBUTE_JOINT_INDEX), "no node with a skeleton shows it");
        let (Some(VertexAttributeValues::Float32x3(p)), Some(VertexAttributeValues::Float32x2(uv))) = (m.attribute(Mesh::ATTRIBUTE_POSITION), m.attribute(Mesh::ATTRIBUTE_UV_0)) else { panic!("{m:?}") };
        for (p, uv) in p.iter().zip(uv) { assert!((p[0] / 2.0 - uv[0]).abs() < 1e-4 && (p[2] / 2.0 - uv[1]).abs() < 1e-4 && p[1] == 0.0, "{p:?} {uv:?}"); }
        let list = m.indices().unwrap().iter().collect::<Vec<_>>();
        let up = list.as_chunks::<3>().0.iter().all(|t| { let [a, b, c] = t.map(|v| Vec3::from(p[v])); (b - a).cross(c - a).y > 0.0 });
        assert!(up && light.len() == 1 && light[0].0 == 0.25 && light[0].1.len() == 6, "{light:?}");
        assert_eq!(kept.unwrap().here.unwrap().open(), Some((p.clone(), list.iter().map(|i| *i as u32).collect())), "what stays in memory is the same");
        let (m, About { light, points: none, .. }) = load("cut");
        assert!(matches!(m.attribute(Mesh::ATTRIBUTE_POSITION), Some(VertexAttributeValues::Float32x3(p)) if *p == [[0.0; 3]; 3]) && light.is_empty() && none.is_none(), "nothing shows, and the game goes on");
        // The small world of its nodes: every kind of entity in it has one, and the node shows the mesh.
        let scene: Handle<WorldAsset> = app.world().resource::<AssetServer>().load("floor.gltf#Scene0");
        assert!((0..2000).any(|_| { app.update(); std::thread::sleep(Duration::from_millis(1)); app.world().resource::<Assets<WorldAsset>>().get(&scene).is_some() }), "the nodes load");
        let nodes = &app.world().resource::<Assets<WorldAsset>>().get(&scene).unwrap().world;
        assert!(nodes.archetypes().iter().skip(1).all(|a| !a.is_empty()) && nodes.storages().tables.iter().skip(1).all(|t| t.entity_count() as usize == t.entity_capacity()));
        assert_eq!(nodes.try_query::<&Mesh3d>().map(|mut q| q.iter(nodes).count()), Some(1));
        let _ = std::fs::remove_dir_all(&dir);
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

    /// The model of an object changes again while the one before is still being read. Bevy only takes away a model that is already
    /// in the scene: the one before arrived later, and the object showed both.
    #[test]
    fn a_model_that_arrives_late_does_not_stay_with_the_one_that_took_its_place() {
        let dir = std::env::temp_dir().join(format!("forja-late-model-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["old", "new"] {
            let mut doc = serde_json::json!({"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"name": name}]});
            if name == "old" { doc["buffers"] = serde_json::json!([{"uri": "old.bin", "byteLength": 4}]); }
            std::fs::write(dir.join(format!("{name}.gltf")), doc.to_string()).unwrap();
        }
        std::fs::write(dir.join("old.bin"), [0; 4]).unwrap();
        let open = Arc::new(AtomicBool::new(false));
        let (root, gate) = (dir.clone(), open.clone());
        let mut app = App::new();
        app.register_asset_source(AssetSourceId::Default, AssetSourceBuilder::new(move || Box::new(Slow { disk: FileAssetReader::new(&root), open: gate.clone() })))
            .add_plugins((MinimalPlugins, AssetPlugin::default(), ImagePlugin::default(), WorldSerializationPlugin, MeshPlugin, GltfPlugin::default()))
            .register_asset_loader(ImageLoader::new(CompressedImageFormats::NONE))
            .add_plugins(plugin);
        app.finish();
        app.cleanup();
        let heard = Arc::new(Mutex::new(0));
        let count = heard.clone();
        app.add_observer(move |_: On<ModelReady>| *count.lock().unwrap() += 1);
        let e = app.world_mut().spawn((Transform::default(), Visibility::default())).id();
        let show = |app: &mut App, name: &str| spawn::model(app.world_mut(), e, &core::Model { path: format!("{name}.gltf"), ..default() });
        let shown = |app: &mut App| {
            let mut v: Vec<String> = app.world_mut().query::<&Name>().iter(app.world()).map(|n| n.to_string()).filter(|n| n == "old" || n == "new").collect();
            v.sort();
            v
        };
        let wait = |app: &mut App, done: &dyn Fn(&mut App) -> bool| (0..2000).any(|_| { app.update(); std::thread::sleep(Duration::from_millis(1)); done(app) });
        show(&mut app, "old");
        for _ in 0..5 { app.update(); }
        let old: Handle<WorldAsset> = app.world().resource::<AssetServer>().load("old.gltf#Scene0");
        assert!(shown(&mut app).is_empty(), "the old model is still being read");
        show(&mut app, "new");
        assert!(wait(&mut app, &|app| shown(app) == ["new"]), "the new model is in the scene");
        open.store(true, Ordering::Relaxed);
        assert!(wait(&mut app, &|app| app.world().resource::<Assets<WorldAsset>>().contains(&old)), "the old model was read");
        for _ in 0..5 { app.update(); }
        assert_eq!(shown(&mut app), ["new"], "only the last one that was asked for");
        assert_eq!(*heard.lock().unwrap(), 1, "nobody hears about the one that does not stay");
        // Back to the first: it is ready, and takes the place of the other at once.
        show(&mut app, "old");
        for _ in 0..3 { app.update(); }
        assert_eq!((shown(&mut app), *heard.lock().unwrap()), (vec!["old".to_string()], 2));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
