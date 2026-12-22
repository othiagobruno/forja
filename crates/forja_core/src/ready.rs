//! Project files in a version ready for the video card of this computer, made by `forja textures`: compressed images, and
//! compact models, with lighter versions of themselves and without the images that became files of their own. They live in
//! a folder of the project that nobody edits, and `ready.json` there says which file takes the place of which.
//!
//! A ready file is only used while the original is the one it was made from (same size and date). After a change, the
//! original goes in, until the next `forja textures`.
use crate::BuildSettings;
use serde::{Deserialize, Serialize};
use std::{collections::{BTreeMap, HashMap}, path::Path, time::UNIX_EPOCH};

/// Where the ready files are, from the project folder: with BC7, which the video cards of computers read.
pub const FOLDER: &str = ".forja/textures/pc";
/// The ones with ASTC: for phones, and for this computer when it is a Mac with Apple's chip (`APPLE`).
pub const ASTC: &str = ".forja/textures";
/// A Mac with Apple's chip reads the textures of phones, which take about half the memory of BC7.
pub const APPLE: bool = cfg!(all(target_os = "macos", target_arch = "aarch64"));
/// The list itself, in that folder.
pub const LIST: &str = "ready.json";
const VERSION: u32 = 1;

/// Size and date of a file: the same = it did not change.
pub fn stamp(p: &Path) -> Option<String> {
    let m = std::fs::metadata(p).ok()?;
    Some(format!("{}:{}", m.len(), m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos()))
}
/// Name in the app of an image taken out of a model: the same file for every model of the folder that has the image. `way`
/// says how the texture is read (4 letters).
pub fn image_name(key: &str, way: &str) -> String { format!("{key}-{way}.ktx2") }

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
pub struct Ready {
    version: u32,
    /// What the project asked for when these were made (`build` in forja.json).
    #[serde(default = "yes")]
    compress_textures: bool,
    #[serde(default)]
    compress_models: bool,
    #[serde(default)]
    auto_lod: bool,
    /// Files that only work together (models that share their data): all of them from here, or none.
    pub groups: Vec<Vec<File>>,
    /// Images taken out of models, by key, and the first model that has each one.
    pub images: BTreeMap<String, String>,
    /// Folder of the files, and of this list: `FOLDER` or `ASTC`.
    #[serde(skip)]
    pub folder: &'static str,
    /// Group of each file.
    #[serde(skip)]
    place: HashMap<String, usize>,
}
/// A file of the project, its `stamp` and the name of the one that takes its place.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct File { pub path: String, pub stamp: String, pub ready: String }

fn yes() -> bool { true }

impl Ready {
    pub fn new(groups: Vec<Vec<File>>, images: BTreeMap<String, String>, build: &BuildSettings) -> Self {
        Self { version: VERSION, compress_textures: build.compress_textures, compress_models: build.compress_models, auto_lod: build.auto_lod, groups, images, folder: FOLDER, place: HashMap::new() }
    }
    /// The project still asks for what these files have. A list without compact models is still good: they only load a
    /// little slower and draw more triangles, until the next `forja textures`.
    pub fn suits(&self, build: &BuildSettings) -> bool { self.compress_textures == build.compress_textures && self.compress_models <= build.compress_models && self.auto_lod <= build.auto_lod }
    /// The list of a project for this computer. `None` = nothing ready. A Mac with Apple's chip can have two: the last one made.
    pub fn open(root: &Path) -> Option<Self> {
        let made = |folder: &&str| std::fs::metadata(root.join(folder).join(LIST)).and_then(|m| m.modified()).ok();
        let folder = if APPLE { [FOLDER, ASTC].into_iter().max_by_key(made)? } else { FOLDER };
        let mut r: Self = serde_json::from_slice(&std::fs::read(root.join(folder).join(LIST)).ok()?).ok()?;
        if r.version != VERSION { return None; }
        r.folder = folder;
        r.place = r.groups.iter().enumerate().flat_map(|(n, g)| g.iter().map(move |f| (f.path.clone(), n))).collect();
        Some(r)
    }
    pub fn save(&self, root: &Path) -> Result<(), String> {
        crate::ops::write(&root.join(self.folder).join(LIST), &serde_json::to_string(self).map_err(|e| e.to_string())?)
    }
    /// Name of the ready file for `path` (from the project folder, with /), when there is one and it is up to date.
    pub fn find(&self, root: &Path, path: &str) -> Option<String> {
        if let Some(k) = self.key(path) { return Some(format!("{k}.ktx2")); }
        let group = &self.groups[*self.place.get(path)?];
        group.iter().all(|f| stamp(&root.join(&f.path)).is_some_and(|s| s == f.stamp)).then(|| group.iter().find(|f| f.path == path).map(|f| f.ready.clone()))?
    }
    /// The model an image came from. The image has no name of its own in the project.
    pub fn model_of(&self, path: &str) -> Option<&str> { self.images.get(self.key(path)?).map(String::as_str) }
    /// Key of an image taken out of a model, by its name next to it (`image_name`).
    fn key<'a>(&self, path: &'a str) -> Option<&'a str> {
        let name = path.rsplit('/').next()?.strip_suffix(".ktx2")?;
        name.rsplit_once('-').map(|(k, _)| k).filter(|k| self.images.contains_key(*k))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Mac with Apple's chip has two places for the list, and the last one made is the one that counts. Any other computer
    /// does not read the textures of phones.
    #[test]
    fn the_last_list_that_this_computer_reads() {
        let d = std::env::temp_dir().join(format!("forja-ready-two-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join(FOLDER)).unwrap();
        let mut n = 0;
        let mut save = |folder| {
            let mut r = Ready::new(vec![], BTreeMap::new(), &BuildSettings::default());
            r.folder = folder;
            r.save(&d).unwrap();
            n += 1;
            std::fs::File::options().write(true).open(d.join(folder).join(LIST)).unwrap().set_modified(UNIX_EPOCH + std::time::Duration::from_secs(n)).unwrap();
        };
        save(ASTC);
        assert_eq!(Ready::open(&d).map(|r| r.folder), APPLE.then_some(ASTC));
        save(FOLDER);
        assert_eq!(Ready::open(&d).map(|r| r.folder), Some(FOLDER));
        save(ASTC);
        assert_eq!(Ready::open(&d).map(|r| r.folder), Some(if APPLE { ASTC } else { FOLDER }));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A ready file is used while the original is the same, and files that go together go together.
    #[test]
    fn the_ready_file_is_used_until_the_original_changes() {
        let d = std::env::temp_dir().join(format!("forja-ready-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("models")).unwrap();
        assert!(Ready::open(&d).is_none(), "nothing ready");
        for f in ["models/a.gltf", "models/b.gltf", "models/both.bin", "wall.png"] { std::fs::write(d.join(f), f).unwrap(); }
        let of = |p: &str| File { path: p.into(), stamp: stamp(&d.join(p)).unwrap(), ready: format!("ready of {p}") };
        Ready::new(vec![vec![of("models/a.gltf"), of("models/b.gltf"), of("models/both.bin")], vec![of("wall.png")]], [("12ab-c".to_string(), "models/a.gltf".to_string())].into(), &BuildSettings::default()).save(&d).unwrap();
        let r = Ready::open(&d).unwrap();
        for f in ["models/a.gltf", "models/both.bin", "wall.png"] { assert_eq!(r.find(&d, f), Some(format!("ready of {f}"))); }
        assert_eq!(r.find(&d, "other.png"), None);
        // An image of the models, next to them in any folder.
        assert_eq!((r.find(&d, "models/far/12ab-c-llcc.ktx2").as_deref(), r.model_of("models/12ab-c-____.ktx2")), (Some("12ab-c.ktx2"), Some("models/a.gltf")));
        assert_eq!((r.find(&d, "models/mine-llcc.ktx2"), r.find(&d, "models/12ab-c.ktx2"), r.model_of("wall.png")), (None, None, None));
        // One model changed: the other one, which shares its data, goes back to the original too.
        std::fs::write(d.join("models/b.gltf"), "changed").unwrap();
        assert_eq!((r.find(&d, "models/a.gltf"), r.find(&d, "models/both.bin")), (None, None));
        assert!(r.find(&d, "wall.png").is_some());
        std::fs::remove_file(d.join("wall.png")).unwrap();
        assert_eq!(r.find(&d, "wall.png"), None);
        // The project changes its mind.
        let want = |compress_textures, auto_lod| BuildSettings { compress_textures, auto_lod, ..BuildSettings::default() };
        assert_eq!([want(true, true), want(false, true), want(true, false), want(false, false)].map(|b| r.suits(&b)), [true, false, false, false]);
        assert!(!r.suits(&BuildSettings { compress_models: false, ..BuildSettings::default() }));
        let old: Ready = serde_json::from_str(r#"{"version": 1, "groups": [], "images": {}}"#).unwrap();
        assert_eq!([want(true, true), want(false, true), want(true, false)].map(|b| old.suits(&b)), [true, false, true], "from before the compact models");
        // A list of another version of the tool says nothing.
        std::fs::write(d.join(FOLDER).join(LIST), r#"{"version": 99, "groups": [], "images": {}}"#).unwrap();
        assert!(Ready::open(&d).is_none());
        let _ = std::fs::remove_dir_all(&d);
    }
}
