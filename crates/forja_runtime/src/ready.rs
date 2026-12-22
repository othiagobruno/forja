//! The files of a project, as the games on this computer read them: the version ready for the video card (`forja textures`,
//! forja_core::ready) while it is up to date, else the file itself. An exported game carries one version of each file and
//! does not come through here.
use crate::{core::{ready::{APPLE, ASTC, Ready}, texture}, *};
use bevy::{asset::io::{AssetReader, AssetReaderError, AssetSourceBuilder, AssetSourceId, PathStream, Reader, ReaderNotSeekableError, STACK_FUTURE_SIZE, SeekableReader, StackFuture, VecReader},
    image::{CompressedImageFormatSupport, CompressedImageFormats}, tasks::{IoTaskPool, futures_lite::{AsyncRead, AsyncSeek, stream}}};
use std::{collections::HashSet, fs::File, io::{Read, Seek, SeekFrom}, path::{Path, PathBuf}, pin::Pin,
    sync::{Arc, Condvar, Mutex, PoisonError, RwLock}, task::{Context, Poll}};
use bevy::platform::time::Instant;

/// The open project. Every copy of this sees the same one.
#[derive(Resource, Clone, Default)]
pub struct ProjectFiles(Arc<RwLock<Open>>, Arc<Busy>);
/// How many files are being read now.
#[derive(Default)]
struct Busy { files: Mutex<usize>, none: Condvar }
#[derive(Default)]
struct Open {
    root: Option<PathBuf>,
    ready: Option<Ready>,
    /// Files that always go in as they are (`original`).
    originals: HashSet<String>,
    /// The compressed formats that the video card reads. `None` = not known yet.
    card: Option<CompressedImageFormats>,
}
impl Open {
    /// The video card reads the textures of this list.
    fn reads(&self, list: &Ready) -> bool { self.card.is_none_or(|c| c.contains(if list.folder == ASTC { CompressedImageFormats::ASTC_LDR } else { CompressedImageFormats::BC })) }
}
impl ProjectFiles {
    /// From now on the files are the ones of this project, as they are. A path that is not absolute starts where it does
    /// for Bevy's own reader.
    pub fn open(&self, root: &Path) {
        #[cfg(not(target_arch = "wasm32"))]
        let root = &bevy::asset::io::file::FileAssetReader::get_base_path().join(root);
        let mut o = self.0.write().unwrap();
        (o.root, o.ready, o.originals) = (Some(root.into()), None, default());
    }
    /// Reads the list of ready files: after `open`, and again when `forja textures` ends. Says which files have a new ready
    /// version. They are only used while `build` in forja.json still asks for what they have, as in the app.
    /// FORJA_READY_TEXTURES=0 turns them off.
    pub fn look(&self) -> Vec<String> {
        let root = self.0.read().unwrap().root.clone();
        let list = root.filter(|_| self.on()).and_then(|r| { let build = core::ops::load_project(&r).ok()?.build; Ready::open(&r).filter(|l| l.suits(&build)) });
        let mut o = self.0.write().unwrap();
        let list = list.filter(|l| o.reads(l));
        let old: HashSet<(String, String)> = std::mem::take(&mut o.ready).into_iter().flat_map(|r| r.groups).flatten().map(|f| (f.path, f.ready)).collect();
        let new = list.iter().flat_map(|r| &r.groups).flatten().filter(|f| !old.contains(&(f.path.clone(), f.ready.clone()))).map(|f| f.path.clone()).collect();
        o.ready = list;
        new
    }
    /// This computer uses the ready files.
    pub fn on(&self) -> bool {
        let some = if APPLE { CompressedImageFormats::BC | CompressedImageFormats::ASTC_LDR } else { CompressedImageFormats::BC };
        self.0.read().unwrap().card.is_none_or(|c| c.intersects(some)) && std::env::var("FORJA_READY_TEXTURES").map_or(true, |v| v != "0")
    }
    /// The model an image came from, when `forja textures` took it out of there: it has no name of its own in the project.
    pub fn model_of(&self, path: &str) -> Option<String> { self.0.read().unwrap().ready.as_ref()?.model_of(path).map(Into::into) }
    /// The ready file that goes in the place of `path`.
    fn ready(&self, path: &Path) -> Option<PathBuf> {
        let o = self.0.read().unwrap();
        let (root, list, path) = (o.root.as_ref()?, o.ready.as_ref()?, path.to_str()?.replace('\\', "/"));
        if o.originals.contains(&path) { return None; }
        Some(root.join(list.folder).join(list.find(root, &path)?)).filter(|f| f.is_file())
    }
    /// Waits until everything that was asked for before has been read. False: `limit` came first.
    pub fn settle(&self, limit: Instant) -> bool {
        let time = || limit.saturating_duration_since(Instant::now());
        // One at a time: two of them would divide the threads, and each would wait for the ones that the other has.
        static TURN: Mutex<()> = Mutex::new(());
        let turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        // The threads that read take what was asked for in order. When all of them are here at the same time, every file of
        // before has begun: it ended, or it is still open (a model stops in the middle, for its pictures).
        let pool = IoTaskPool::get();
        let coming = Arc::new((Mutex::new(pool.thread_num()), Condvar::new()));
        for _ in 0..pool.thread_num() {
            let coming = coming.clone();
            pool.spawn(async move {
                let mut n = coming.0.lock().unwrap();
                *n = n.saturating_sub(1);
                if *n == 0 { coming.1.notify_all(); }
                drop(coming.1.wait_while(n, |n| *n > 0));
            }).detach();
        }
        let (mut n, late) = coming.1.wait_timeout_while(coming.0.lock().unwrap(), time(), |n| *n > 0).unwrap();
        // The ones that came do not wait for one that did not.
        *n = 0;
        coming.1.notify_all();
        drop((n, turn));
        let (files, _) = self.1.none.wait_timeout_while(self.1.files.lock().unwrap(), time(), |n| *n > 0).unwrap();
        !late.timed_out() && *files == 0
    }
    /// Where a file or folder of the project is.
    fn place(&self, path: &Path) -> Option<PathBuf> { Some(self.0.read().unwrap().root.as_ref()?.join(path)) }
}
/// From now on this file goes in as it is: the processor reads its pixels (the relief of a terrain, the sides of a
/// reflection). `forja textures` leaves it alone too, but the list can be older than this use.
pub fn original(world: &World, path: &str) {
    if let Some(f) = world.get_resource::<ProjectFiles>() { f.0.write().unwrap().originals.insert(path.replace('\\', "/")); }
}
impl AssetReader for ProjectFiles {
    async fn read<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        let file = self.ready(path).or_else(|| self.place(path)).filter(|f| f.is_file());
        file.map(|path| Disk { path, file: None, _reading: Reading::new(&self.1) }).ok_or_else(|| AssetReaderError::NotFound(path.into()))
    }
    /// Only a ready image has one: it says that the file with the name of a .png is a KTX2. One that is still a PNG (the images of
    /// screens) needs none. A `.meta` in the project is of another program.
    async fn read_meta<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        let image = path.extension().is_some_and(|e| ["png", "jpg", "jpeg"].iter().any(|x| e.eq_ignore_ascii_case(x)));
        if image && self.ready(path).is_some_and(|f| f.extension().is_some_and(|e| e == "ktx2")) { Ok(VecReader::new(texture::meta(true).into_bytes())) } else { Err(AssetReaderError::NotFound(path.into())) }
    }
    /// As Bevy's own reader: the names from the project folder, without hidden files and `.meta`.
    async fn read_directory<'a>(&'a self, path: &'a Path) -> Result<Box<PathStream>, AssetReaderError> {
        let all = self.place(path).and_then(|d| std::fs::read_dir(d).ok()).ok_or_else(|| AssetReaderError::NotFound(path.into()))?;
        let names = all.flatten().map(|e| e.file_name()).filter(|n| { let n = n.to_string_lossy(); !n.starts_with('.') && !n.ends_with(".meta") });
        Ok(Box::new(stream::iter(names.map(|n| path.join(n)).collect::<Vec<_>>())))
    }
    async fn is_directory<'a>(&'a self, path: &'a Path) -> Result<bool, AssetReaderError> { Ok(self.place(path).is_some_and(|p| p.is_dir())) }
}

/// The app reads the project through `files`. Before the `AssetPlugin`.
pub fn register(app: &mut App, files: &ProjectFiles) {
    let f = files.clone();
    app.insert_resource(files.clone()).add_systems(PreStartup, card)
        .register_asset_source(AssetSourceId::Default, AssetSourceBuilder::new(move || Box::new(f.clone())));
}
/// A video card that does not read the format of the ready files (or no video card) gets every file as it is. Runs before the
/// first image is asked for.
fn card(files: Res<ProjectFiles>, formats: Option<Res<CompressedImageFormatSupport>>) {
    let mut o = files.0.write().unwrap();
    o.card = Some(formats.map_or(CompressedImageFormats::NONE, |f| f.0));
    if o.ready.as_ref().is_some_and(|l| !o.reads(l)) { o.ready = None; }
}

/// A file that opens when somebody reads it and closes at its end: hundreds of loads wait at the same time, and the system
/// lets a program keep few files open (256 on a Mac). Nothing of it stays in memory besides what the loader keeps.
struct Disk { path: PathBuf, file: Option<File>, _reading: Reading }
/// Counts one file for `settle`. Bevy keeps it until the game has what came out of the file.
struct Reading(Arc<Busy>);
impl Reading {
    fn new(all: &Arc<Busy>) -> Self {
        *all.files.lock().unwrap() += 1;
        Self(all.clone())
    }
}
impl Drop for Reading {
    fn drop(&mut self) {
        let mut n = self.0.files.lock().unwrap_or_else(PoisonError::into_inner);
        *n -= 1;
        if *n == 0 { self.0.none.notify_all(); }
    }
}
impl Disk {
    fn file(&mut self) -> std::io::Result<&mut File> {
        Ok(match &mut self.file { Some(f) => f, none => none.insert(File::open(&self.path)?) })
    }
}
impl AsyncRead for Disk {
    fn poll_read(self: Pin<&mut Self>, _: &mut Context<'_>, buf: &mut [u8]) -> Poll<std::io::Result<usize>> { Poll::Ready(self.get_mut().file().and_then(|f| f.read(buf))) }
}
impl AsyncSeek for Disk {
    fn poll_seek(self: Pin<&mut Self>, _: &mut Context<'_>, to: SeekFrom) -> Poll<std::io::Result<u64>> { Poll::Ready(self.get_mut().file().and_then(|f| f.seek(to))) }
}
impl Reader for Disk {
    fn read_to_end<'a>(&'a mut self, buf: &'a mut Vec<u8>) -> StackFuture<'a, std::io::Result<usize>, STACK_FUTURE_SIZE> {
        StackFuture::from(async move { self.file()?; self.file.take().map_or(Ok(0), |mut f| f.read_to_end(buf)) })
    }
    fn seekable(&mut self) -> Result<&mut dyn SeekableReader, ReaderNotSeekableError> { Ok(self) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{bc7, ready::{FOLDER, File as Made, image_name, stamp}, texture::{Packing, ktx2}};
    use bevy::{asset::{AssetPlugin, RenderAssetUsages}, image::ImageLoader, render::render_resource::{AstcBlock, AstcChannel, Extent3d, TextureDimension, TextureFormat}, tasks::{block_on, futures_lite::StreamExt}};

    /// A project with an image and its ready version, and a model whose image became a file.
    fn project(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("forja-ready-files-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        core::ops::create_project(&d, "Ready", "com.test.ready").unwrap();
        for f in ["models", FOLDER] { std::fs::create_dir_all(d.join(f)).unwrap(); }
        let red = Image::new_fill(Extent3d { width: 8, height: 8, depth_or_array_layers: 1 }, TextureDimension::D2, &[200, 40, 10, 255], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::all());
        red.try_into_dynamic().unwrap().save(d.join("wall.png")).unwrap();
        std::fs::write(d.join("wall.png.meta"), "fileFormatVersion: 2").unwrap();
        std::fs::write(d.join("models/lamp.glb"), "the model with its image").unwrap();
        ready(&d, FOLDER, Packing::Bc7, &bc7::encode(&[[200, 40, 10, 255]; 16]));
        d
    }
    /// What `forja textures` leaves, with this block in every place: 8 x 8 and its smaller versions.
    fn ready(d: &Path, folder: &'static str, packing: Packing, block: &[u8]) {
        let levels: Vec<Vec<u8>> = [8u32, 4, 2, 1].iter().map(|s| block.repeat(s.div_ceil(packing.block().0).pow(2) as usize)).collect();
        let k = ktx2(packing, (8, 8), &levels.iter().map(Vec::as_slice).collect::<Vec<_>>(), true).unwrap();
        for f in ["wall.ktx2", "12ab-c.ktx2"] { std::fs::write(d.join(folder).join(f), &k).unwrap(); }
        std::fs::write(d.join(folder).join("lamp.glb"), "the model").unwrap();
        let of = |p: &str, r: &str| vec![Made { path: p.into(), stamp: stamp(&d.join(p)).unwrap(), ready: r.into() }];
        let mut list = Ready::new(vec![of("wall.png", "wall.ktx2"), of("models/lamp.glb", "lamp.glb")], [("12ab-c".to_string(), "models/lamp.glb".to_string())].into(), &core::ops::load_project(d).unwrap().build);
        list.folder = folder;
        list.save(d).unwrap();
    }
    fn text(f: &ProjectFiles, p: &str) -> Option<Vec<u8>> {
        block_on(async { let mut b = vec![]; AssetReader::read(f, Path::new(p)).await.ok()?.read_to_end(&mut b).await.ok()?; Some(b) })
    }
    fn meta(f: &ProjectFiles, p: &str) -> bool { block_on(AssetReader::read_meta(f, Path::new(p))).is_ok() }

    #[test]
    fn the_ready_version_goes_in_until_the_file_changes() {
        let d = project("reader");
        let f = ProjectFiles::default();
        assert!(text(&f, "wall.png").is_none(), "no project open");
        f.open(&d);
        assert_eq!(text(&f, "models/lamp.glb").unwrap(), b"the model with its image", "the list was not read yet");
        assert_eq!(f.look(), ["wall.png", "models/lamp.glb"], "what is ready now");
        assert!(f.look().is_empty(), "nothing new since then");
        assert_eq!(text(&f, "models/lamp.glb").unwrap(), b"the model");
        let beside = format!("models/{}", image_name("12ab-c", "llrr"));
        assert!(text(&f, &beside).unwrap().starts_with(&[0xAB, b'K', b'T', b'X']) && text(&f, "wall.png").unwrap().starts_with(&[0xAB, b'K', b'T', b'X']));
        assert_eq!((meta(&f, "wall.png"), meta(&f, &beside), meta(&f, "models/lamp.glb")), (true, false, false));
        assert_eq!((f.model_of(&beside).as_deref(), f.model_of("wall.png")), (Some("models/lamp.glb"), None));
        assert!(text(&f, "models/none.glb").is_none() && text(&f, "models").is_none());
        // The folders are the ones of the project: styles and particles are listed through here.
        let list = |p: &str| block_on(async { let mut v: Vec<PathBuf> = AssetReader::read_directory(&f, Path::new(p)).await.ok()?.collect().await; v.sort(); Some(v) });
        assert_eq!((list("models").unwrap(), list("none")), (vec![PathBuf::from("models/lamp.glb")], None));
        assert!(!list("").unwrap().iter().any(|p| p.starts_with(".forja") || p == Path::new("wall.png.meta")));
        assert!(block_on(AssetReader::is_directory(&f, Path::new("models"))).unwrap() && !block_on(AssetReader::is_directory(&f, Path::new("wall.png"))).unwrap());
        // A terrain takes the wall for its relief: it needs the numbers.
        let mut world = World::new();
        original(&world, "wall.png");
        world.insert_resource(f.clone());
        original(&world, "models\\lamp.glb");
        assert_eq!(text(&f, "models/lamp.glb").unwrap(), b"the model with its image");
        f.open(&d);
        f.look();
        // The person paints the wall again: the original goes in, and the `.meta` of another program never does.
        std::fs::write(d.join("wall.png"), "another picture").unwrap();
        assert_eq!((text(&f, "wall.png").unwrap(), meta(&f, "wall.png")), (b"another picture".to_vec(), false));
        // Turned off in the project, as in the app.
        std::fs::write(d.join("forja.json"), std::fs::read_to_string(d.join("forja.json")).unwrap().replacen('{', r#"{"build": {"compress_textures": false},"#, 1)).unwrap();
        f.look();
        assert_eq!(text(&f, "models/lamp.glb").unwrap(), b"the model with its image");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The same load gives the compressed image, with every level, or the original when the video card cannot read it.
    #[test]
    fn the_image_arrives_in_the_format_of_the_video_card() {
        let d = project("image");
        let (bc, astc, png) = (CompressedImageFormats::BC, CompressedImageFormats::ASTC_LDR, (TextureFormat::Rgba8UnormSrgb, 1));
        let light = (TextureFormat::Astc { block: AstcBlock::B8x8, channel: AstcChannel::UnormSrgb }, 4);
        let mut cases = vec![(bc, (TextureFormat::Bc7RgbaUnormSrgb, 4)), (bc | astc, (TextureFormat::Bc7RgbaUnormSrgb, 4)), (CompressedImageFormats::NONE, png)];
        // On a Mac with Apple's chip, the last list has the textures of phones. A block of a single color says it in 8 bytes.
        if APPLE { cases.extend([(bc | astc, light), (bc, png)]); }
        for (n, (card, (format, levels))) in cases.into_iter().enumerate() {
            if n == 3 { ready(&d, ASTC, Packing::Astc(8, 8), &[0xFC, 0xFD, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 200, 200, 40, 40, 10, 10, 255, 255]); }
            let files = ProjectFiles::default();
            files.open(&d);
            files.look();
            let mut app = App::new();
            register(&mut app, &files);
            app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Image>().insert_resource(CompressedImageFormatSupport(card)).register_asset_loader(ImageLoader::new(card));
            app.finish();
            app.cleanup();
            app.update();
            let h: Handle<Image> = app.world().resource::<AssetServer>().load("wall.png");
            for _ in 0..1000 {
                app.update();
                let s = app.world().resource::<AssetServer>().load_state(h.id());
                assert!(!s.is_failed(), "{s:?}");
                if s.is_loaded() { break; }
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            let i = app.world().resource::<Assets<Image>>().get(&h).expect("the image arrives");
            assert_eq!((i.texture_descriptor.format, i.texture_descriptor.mip_level_count, i.size()), (format, levels, UVec2::splat(8)));
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
