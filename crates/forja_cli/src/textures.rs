//! Textures and models ready for the video card, in the app (item 17). A PNG or JPG takes 4 bytes per pixel on the video
//! card; here it becomes a format that the card reads without unpacking: less memory, faster loading and less heat. The
//! models become compact and get lighter versions of themselves, for far away (geometry.rs).
//! - **Phones:** ASTC (1 byte, or 0.64, 0.45 or 0.25 where nobody can tell). The official astcenc does the work
//!   (scripts/tools/astcenc.sh downloads a fixed version, with checksum, to tools/astcenc/).
//! - **Mac, Windows and Linux:** BC7 (1 byte), made by forja_core::bc7. A Mac with Apple's chip reads the files of phones:
//!   it uses those when astcenc is already on the computer, in the games played from the project and in an app that is only for
//!   these Macs (`Card::here`).
//!
//! - **Which images:** every one that goes to the app. For 3D: the `texture` of materials and shapes (scenes, prefabs,
//!   materials/), the images of project shaders (values in the scene and defaults of the .wgsl) and the ones of the models (.glb
//!   and .gltf). All the others are for screens, particles and sprites, and screens.rs says which of them stay as they are.
//! - **Which block:** ASTC has several. The biggest one, so the lightest, whose result passes a strict check against the
//!   original: 8 x 8, 6 x 6 or 5 x 5. Else 4 x 4 (and BC7), else the image stays as it is (`Seen::fine`). The check looks at
//!   the whole image and at its worst pieces: a small logo on a plain texture counts. Most images fail with the lightest
//!   blocks, so 1 block in 8 of a big image says first if the whole work is worth it (`Tool::likely`).
//! - **Screens:** people look at these from the front and at their full size, so the check is stricter. Their blocks go inside a
//!   PNG (texture::sheet), which packs them: most of a screen image is flat or empty, and a KTX2 would make the app bigger. The
//!   engine opens it by what is inside (image_bits.rs), so the place of a JPG gets a PNG too.
//! - **Every level:** each image goes with its smaller versions (mipmaps), made by the same rule the engine uses for PNG
//!   and JPG (forja_core::texture), because the engine makes none for compressed textures. A cut image (leaf, fence:
//!   `blend: "cutout"`, MASK in a model) keeps its holes in all of them.
//! - **In the app:** a loose image stays at the path of the PNG, with a `.meta` next to it when it is a KTX2. An image that lives inside a
//!   model becomes a file of its own in the folder of the model, named after its content: models that repeat an image
//!   load it once, and the download has it once. The models stay at their paths, so scenes, materials and scripts do not
//!   change. Sharing stops at the folder because an extra pack (Play Asset Delivery) takes whole folders.
//!
//! The result stays in .forja/textures/ (phones, and Macs with Apple's chip) and .forja/textures/pc/ (other computers), and is
//! only made again when a file changes. The one of this computer also serves the games played from the project
//! (`forja textures`, forja_core::ready): the editor, `forja play` and `forja run` read it in the place of the originals.
use crate::geometry::{self, Compact, Placed};
use forja_core::{BuildSettings, bc7, glb::percent_decode, live::net::file_hash, material::CUT, ops, ready::{self, Ready, image_name, stamp}, shader, texture::{self, How, Packing}};
use image::{ExtendedColorType, ImageEncoder, codecs::png::{CompressionType, FilterType, PngEncoder}};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::{BTreeMap, BTreeSet, HashMap}, fs, io::{Cursor, Read}, ops::Range, path::{Component, Path, PathBuf}, process::Command, sync::{Arc, Condvar, Mutex, Weak, mpsc}, time::{Instant, SystemTime, UNIX_EPOCH}};

/// Whose video card reads the textures.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Card {
    Phone,
    Computer,
    /// A Mac with Apple's chip, with the files of phones
    Apple,
}
impl Card {
    /// The one of this computer. Nothing is downloaded for it: without astcenc, a Mac with Apple's chip gets BC7 too.
    pub fn here() -> Self { if ready::APPLE && Tool::exe(false).is_ok() { Card::Apple } else { Card::Computer } }
    /// Folder of the ready files, from the project folder.
    fn folder(self) -> &'static str { if self == Card::Computer { ready::FOLDER } else { ready::ASTC } }
    fn format(self) -> &'static str { if self == Card::Computer { "BC7" } else { "ASTC" } }
    /// Sides of the blocks to try, the lightest first.
    fn blocks(self) -> &'static [u32] { if self == Card::Computer { &[4] } else { &texture::BLOCKS } }
}

/// What goes into the app in the place of the project's files (`mobile::sync_with`).
#[derive(Default, Debug)]
pub struct Swap {
    /// Project file -> the file that goes in its place. Empty = it stays out (a folder that goes in an extra pack).
    pub files: HashMap<PathBuf, PathBuf>,
    /// Files that only the app has, the images taken out of models: project folder -> name -> ready file.
    pub extra: HashMap<PathBuf, BTreeMap<String, PathBuf>>,
    /// Nobody else changes the ready files while this exists (`alone`): they are still to be copied.
    pub lock: Option<Arc<fs::File>>,
}

/// Goes up when the way of compressing changes: what is in .forja/textures/ is made again.
const RULE: u32 = 8;
/// Goes up when `Entry` has something new of a model: the models are read again, and the images stay ready.
const SCAN: u32 = 1;
/// Images up to 64 x 64 stay: they save a few KB, and small tables of values do not survive the loss.
const SMALL: usize = 4096;
/// Pixels of each run of astcenc: many images at once, because opening the program costs as much as a small image.
const BATCH: usize = 8 << 20;
/// Biggest width of the picture that carries the blocks of a batch.
const SHEET: usize = 4096;
/// An image with at least this many blocks is tried first with a few of them.
const MANY: usize = 2048;

/// What the build did and how much the video card saves.
#[derive(Default, Debug)]
pub struct Report {
    /// Format of the textures (ASTC, BC7)
    pub format: &'static str,
    /// Compressed images in the app
    pub textures: usize,
    /// Models with at least one compressed image
    pub models: usize,
    /// Images compressed in this build (the others were ready)
    pub encoded: usize,
    /// Images that stay as they are
    pub skipped: usize,
    /// Images that no material uses: they leave the models
    pub unused: usize,
    /// Models with compact geometry, and how many of them have lighter versions of themselves (geometry.rs)
    pub compact: usize,
    pub light: usize,
    /// Bytes on the video card with everything loaded. Before, each model has its own copy of its images.
    pub gpu_before: u64,
    pub gpu_after: u64,
    /// Bytes of these files in the project and in the app
    pub file_before: u64,
    pub file_after: u64,
    pub ms: u128,
    /// Files that could not be read: they go to the app as they are
    pub warnings: Vec<String>,
}
impl Report {
    pub fn line(&self) -> String {
        let mb = |b: u64| b as f64 / 1_048_576.0;
        let models = if self.models > 0 { format!(", {} models", self.models) } else { String::new() };
        let skip = if self.skipped > 0 { format!("; {} stay as they are (64 x 64 or smaller, hard pixels, or the loss would show)", self.skipped) } else { String::new() };
        let out = if self.unused > 0 { format!("; {} that no material uses left out", self.unused) } else { String::new() };
        let files = format!("files {:.1} MB -> {:.1} MB, {} ms", mb(self.file_before), mb(self.file_after), self.ms);
        let light = if self.light > 0 { format!(" ({} with lighter versions for far away)", self.light) } else { String::new() };
        let compact = format!("{} compact model{}{light}", self.compact, if self.compact == 1 { "" } else { "s" });
        if self.textures == 0 && self.compact > 0 { return format!("{compact}, {files}"); }
        let compact = if self.compact > 0 { format!("; {compact}") } else { light };
        format!("{} textures: {} ({} compressed now){models}, video memory {:.1} MB -> {:.1} MB, {files}{compact}{skip}{out}",
            self.format, self.textures, self.encoded, mb(self.gpu_before), mb(self.gpu_after))
    }
    pub fn json(&self) -> Value {
        json!({"format": self.format, "textures": self.textures, "models": self.models, "encoded": self.encoded, "skipped": self.skipped, "unused": self.unused, "compact_models": self.compact, "light_models": self.light, "gpu_bytes_before": self.gpu_before, "gpu_bytes_after": self.gpu_after,
            "file_bytes_before": self.file_before, "file_bytes_after": self.file_after, "ms": self.ms})
    }
}

/// Bits of each color of a PNG: its 25th byte.
fn bits(root: &Path, rel: &str) -> Option<u8> {
    let mut b = [0; 25];
    fs::File::open(ops::inside(root, rel).ok()?).ok()?.read_exact(&mut b).ok()?;
    b.starts_with(b"\x89PNG\r\n\x1a\n").then_some(b[24])
}
/// A PNG or JPG, by its name.
pub(crate) fn is_image(s: &str) -> bool { let s = s.to_ascii_lowercase(); [".png", ".jpg", ".jpeg"].iter().any(|e| s.ends_with(e)) }
fn is_model(s: &str) -> bool { let s = s.to_ascii_lowercase(); [".glb", ".gltf"].iter().any(|e| s.ends_with(e)) }

/// Loose images that 3D objects use: every `texture` in scenes, prefabs and materials, and the images of the project
/// shaders (the value in the scene or, without one, the default of the .wgsl). They are cut images when the object, the
/// material file or the .wgsl asks for holes (`blend: "cutout"`). And the images that stay as they are, even when something
/// else uses the same file: the relief and the mask of a terrain, the mask of a scatter, the 6 sides of a reflection, and a PNG
/// with 16 bits per color that a shader reads as `texture linear`. They are numbers, or the processor reads them.
pub fn referenced(root: &Path) -> (BTreeMap<String, How>, BTreeSet<String>) {
    #[derive(Default)]
    struct Found { out: BTreeMap<String, How>, numbers: BTreeSet<String>, shaders: HashMap<String, Option<shader::Header>> }
    fn add(s: &str, how: How, to: &mut BTreeMap<String, How>) {
        if is_image(s) { to.entry(s.replace('\\', "/")).and_modify(|h| *h = h.and(how).unwrap_or(*h)).or_insert(how); }
    }
    fn number(s: &str, to: &mut BTreeSet<String>) { if is_image(s) { to.insert(s.replace('\\', "/")); } }
    fn cuts(v: &Value) -> bool {
        match v { Value::Object(m) => m.get("blend").is_some_and(|b| b == "cutout") || m.values().any(cuts), Value::Array(a) => a.iter().any(cuts), _ => false }
    }
    fn how(cut: bool) -> How { if cut { How::cut(CUT) } else { How::Color } }
    fn visit(root: &Path, v: &Value, cut: bool, f: &mut Found) {
        match v {
            Value::Object(m) => {
                let text = |k: &str| m.get(k).and_then(Value::as_str);
                if let Some(s) = text("texture") { add(s, how(cut), &mut f.out); }
                for s in ["heightmap", "splatmap", "mask_image"].into_iter().filter_map(text) { number(s, &mut f.numbers); }
                for s in m.get("faces").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) { number(s, &mut f.numbers); }
                if let Some(path) = text("path").filter(|p| p.ends_with(".wgsl")) {
                    let h = f.shaders.entry(path.into()).or_insert_with(|| shader::header(&fs::read_to_string(ops::inside(root, path).ok()?).ok()?).ok());
                    let params = m.get("params").and_then(Value::as_object).cloned().unwrap_or_default();
                    let cut = cut || h.as_ref().is_some_and(|h| h.cutout);
                    for (p, s) in h.iter().flat_map(|h| h.textures().zip(shader::textures(h, &params).unwrap_or_default())) {
                        let Some(s) = s else { continue };
                        if p.linear && bits(root, &s) == Some(16) { number(&s, &mut f.numbers) } else { add(&s, how(cut), &mut f.out) }
                    }
                }
                for (k, x) in m { visit(root, x, cut || k == "components" && cuts(x), f); }
            }
            Value::Array(a) => for x in a { visit(root, x, cut, f) },
            _ => {}
        }
    }
    fn walk(root: &Path, d: &Path, material: bool, f: &mut Found) {
        let Ok(rd) = fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() { walk(root, &p, material, f); continue; }
            if p.extension().is_some_and(|x| x == "json") && let Ok(t) = fs::read_to_string(&p) && let Ok(v) = serde_json::from_str::<Value>(&t) { visit(root, &v, material && cuts(&v), f); }
        }
    }
    let mut f = Found::default();
    for d in ["scenes", "prefabs", "materials"] { walk(root, &root.join(d), d == "materials", &mut f); }
    f.out.retain(|s, _| !f.numbers.contains(s));
    (f.out, f.numbers)
}

/// Every file that goes to the app (`mobile::Pick`): a script can ask for a model or an image that no scene names.
fn app_files(root: &Path) -> BTreeSet<String> {
    fn walk(d: &Path, rel: &str, pick: &crate::mobile::Pick, out: &mut BTreeSet<String>) {
        let Ok(rd) = fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let (p, r) = (e.path(), format!("{rel}/{}", e.file_name().to_string_lossy()));
            if !pick.keep(&r, p.is_dir()) { continue; }
            if p.is_dir() { walk(&p, &r, pick, out) } else { out.insert(r); }
        }
    }
    let (pick, mut out) = (crate::mobile::Pick::of(root), BTreeSet::new());
    for d in pick.dirs(root) { walk(&root.join(&d), &d, &pick, &mut out); }
    out
}

/// What is known about the project, kept in .forja/textures/index.json.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Index {
    rule: u32,
    scan: u32,
    /// Models and loose images, by path.
    files: BTreeMap<String, Entry>,
    /// Images already tried, by key (`key`).
    images: BTreeMap<String, Made>,
    /// Models already written, by the first one of the group (`groups`).
    models: BTreeMap<String, Written>,
}
/// A group of models that was written: what they were made from, and how many are compact and have lighter versions.
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
struct Written { from: String, compact: usize, light: usize }
/// What a file of the project has for this code.
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
struct Entry {
    /// Size and date of the file and of its data files: the same = it is not read again.
    stamp: String,
    /// Data files of a model (.bin), from the project folder.
    data: Vec<String>,
    /// Images to compress.
    uses: Vec<Use>,
    /// Images of a model in files of their own, and what they are for (none = leave it alone): compressed like any loose
    /// image.
    loose: Vec<(String, Option<How>)>,
    /// Images that cannot be compressed.
    kept: usize,
    /// Images that no material uses: they leave the model (`lean`).
    unused: Vec<usize>,
    /// A model that this code does not rewrite: packed geometry, data as text, images named by an extension, or a file
    /// that is missing.
    fixed: bool,
    /// A model with a mesh that can be compact.
    meshes: bool,
}
/// An image of a model: its number there (0 in a loose image), its key, and each way of reading it that the model asks
/// for (`reading`): two ways are two files, because the engine keeps one per file.
#[derive(Serialize, Deserialize, Clone, Debug)]
struct Use { image: usize, key: String, ways: Vec<String> }
/// An image that was tried. `side` is the side of the block, 0 when it stays as it is.
#[derive(Serialize, Deserialize, Clone, Copy, Default, Debug)]
struct Made { side: u32, w: u32, h: u32 }

/// What an image is for, in the name of its ready file: a letter, and then the lowest solid alpha of a cut image.
fn mark(how: How) -> String { match how { How::Color => "c".into(), How::Cut(alpha) => format!("h{alpha:02x}"), How::Data => "d".into(), How::Normal => "n".into(), How::Screen => "p".into() } }
/// Name of an image in the folder of ready files: its content and what it is for, because the same picture as a color
/// and as plain values is compressed in two ways.
fn key(b: &[u8], how: How) -> String { format!("{}{}", file_hash(b), mark(how)) }
/// The ready file of an image. For a screen it is a PNG with the blocks inside (texture::sheet).
fn ready_file(key: &str) -> String { format!("{key}.{}", if key.ends_with('p') { "png" } else { "ktx2" }) }
/// How a texture of a model is read, in 4 letters: near, far, and what happens past the left/right and the top/bottom
/// edges. `_` = the model does not say.
fn reading(j: &Value, texture: &Value) -> String {
    let s = texture["sampler"].as_u64().map_or(&Value::Null, |i| &j["samplers"][i as usize]);
    ["magFilter", "minFilter", "wrapS", "wrapT"].iter().map(|k| match s[k].as_u64() {
        Some(9728) => 'n', Some(9729) => 'l', Some(v @ 9984..=9987) => (b'0' + (v - 9984) as u8) as char,
        Some(10497) => 'r', Some(33071) => 'c', Some(33648) => 'm', _ => '_',
    }).collect()
}

/// One image on its way: the file (PNG or JPG), then the pixels of every level (RGBA), then the ready file.
struct Pic { key: String, from: String, how: How, w: usize, h: usize, file: Vec<u8>, data: Vec<u8>, ready: Option<(usize, Vec<u8>)>, error: Option<String> }
impl Pic {
    /// The file becomes pixels, with every level.
    /// No pixels after this: the image stays as it is.
    fn decode(&mut self) {
        match image::load_from_memory(&std::mem::take(&mut self.file)) {
            Ok(img) => {
                let deep = img.color().bytes_per_pixel() / img.color().channel_count() > 1;
                self.data = img.into_rgba8().into_raw();
                // Heights or a mask, that only a script or a data file names: the processor reads the numbers of the file.
                if self.how == How::Screen && (deep || self.data.as_chunks::<4>().0.iter().all(|p| p[0] == p[1] && p[1] == p[2] && p[3] == 255)) { self.data = vec![]; return; }
                texture::grow_levels(&mut self.data, self.w, self.h);
                texture::fill_levels(&mut self.data, self.w, self.h, self.how, 0);
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }
    /// The blocks of this image: the full size first, row by row. `f` gets the pixels of each level, its size and the
    /// corner of the block. With `few`, 1 block in 8, spread over the image.
    fn blocks(&self, side: usize, few: bool, mut f: impl FnMut(&[u8], (usize, usize), (usize, usize))) {
        let (mut at, mut n) = (0, 0u32);
        for (w, h) in texture::level_sizes(self.w, self.h) {
            let level = &self.data[at..at + w * h * 4];
            for y in (0..h).step_by(side) { for x in (0..w).step_by(side) {
                if !few || n.wrapping_mul(0x9E37_79B1) >> 29 == 0 { f(level, (w, h), (x, y)); }
                n += 1;
            } }
            at += w * h * 4;
        }
    }
    /// The check looks at the level of this size: the only one that a screen shows is the full one.
    fn seen(&self, size: (usize, usize)) -> bool { self.how != How::Screen || size == (self.w, self.h) }
    fn count(&self, side: usize) -> usize { texture::level_sizes(self.w, self.h).map(|(w, h)| w.div_ceil(side) * h.div_ceil(side)).sum() }
    /// BC7, when it passes the check.
    fn bc7(&mut self) -> Result<(), String> {
        let (mut out, mut s) = (Vec::with_capacity(self.count(4) * 16), Seen::default());
        self.blocks(4, false, |level, (w, h), (x0, y0)| {
            // Past the edge of a small level, the last pixel repeats.
            let px: bc7::Pixels = std::array::from_fn(|i| { let at = ((y0 + i / 4).min(h - 1) * w + (x0 + i % 4).min(w - 1)) * 4; [level[at], level[at + 1], level[at + 2], level[at + 3]] });
            let b = bc7::encode(&px);
            let back = bc7::decode(&b).unwrap_or_default();
            if self.seen((w, h)) { s.block(4, self.how, (0..16).filter(|i| y0 + i / 4 < h && x0 + i % 4 < w).map(|i| (px[i], back[i]))); }
            out.extend_from_slice(&b);
        });
        if s.fine(4, self.how) { self.done(Packing::Bc7, &out)?; }
        self.data = vec![];
        Ok(())
    }
    /// The blocks of every level become the file.
    fn done(&mut self, packing: Packing, blocks: &[u8]) -> Result<(), String> {
        let (side, mut at, size) = (packing.block().0 as usize, 0, (self.w as u32, self.h as u32));
        let levels: Vec<&[u8]> = texture::level_sizes(self.w, self.h).map(|(w, h)| { let b = &blocks[at..at + w.div_ceil(side) * h.div_ceil(side) * 16]; at += b.len(); b }).collect();
        let file = if self.how == How::Screen {
            let (px, mut png) = (texture::sheet(packing, size, &blocks[..at]), vec![]);
            let rows = px.len() / (texture::SHEET_ROW * 4);
            // Without filters: they are made for neighbors that look alike, and here they are pieces of blocks.
            PngEncoder::new_with_quality(&mut png, CompressionType::Default, FilterType::NoFilter)
                .write_image(&px, texture::SHEET_ROW as u32, rows as u32, ExtendedColorType::Rgba8).map_err(|e| e.to_string())?;
            png
        } else { texture::ktx2(packing, size, &levels, self.how.srgb())? };
        self.ready = Some((side, file));
        self.data = vec![];
        Ok(())
    }
}

/// How far the compressed image is from the original: the loss of color (what is transparent does not count) and of
/// transparency, on the whole and in the worst blocks. In an image of a screen, the color of a transparent pixel counts for a
/// quarter when something shows in the same block: drawn at another size, the edge mixes the two.
#[derive(Default)]
struct Seen { color: f64, weight: f64, alpha: f64, pixels: f64, pieces: Vec<f32> }
impl Seen {
    /// One block: each pixel as it was and as it is now.
    fn block(&mut self, side: usize, how: How, pixels: impl Iterator<Item = ([u8; 4], [u8; 4])> + Clone) {
        let (mut color, mut alpha) = (0f32, 0f32);
        let least = if how == How::Screen { pixels.clone().map(|p| p.0[3]).max().unwrap_or(0) as f32 / 1020.0 } else { 0.0 };
        for (was, is) in pixels {
            let e = |c: usize| { let d = was[c] as f32 - is[c] as f32; d * d };
            let a = (was[3] as f32 / 255.0).max(least);
            color += a * (e(0) + e(1) + e(2)) / 3.0;
            alpha += e(3);
            self.weight += a as f64;
            self.pixels += 1.0;
        }
        self.color += color as f64;
        self.alpha += alpha as f64;
        self.pieces.push(color.max(alpha) / (side * side) as f32);
    }
    /// Loss in decibels, from the average of the squared error: 40 is already hard to see, higher is better.
    fn db(e: f64) -> f64 { if e <= 0.0 { 99.0 } else { 10.0 * (255.0 * 255.0 / e).log10() } }
    /// The limits come from 205 images of a real game (docs/BUILD_PIPELINE.md), looking at their worst pieces 4 times
    /// bigger. A light block must look the same: 40 dB, and at most 1% of pieces below 28 dB (a logo on a plain texture).
    /// A normal map has all its values close together, so the same number means more loss: 45 dB. With 4 x 4, pictures
    /// stay at 38 dB or more; what falls below 36 is a table of values, not a picture.
    ///
    /// A screen shows its images from the front, still and at their full size (1,953 images of the same game): 46 dB and 1% below
    /// 32 with a light block, 38 dB and 5% below 30 with 4 x 4. After that, a thin line gets dots around it. Only the pieces
    /// with something in them count: in a big flat panel, all there is to see is its corners.
    fn fine(&self, side: usize, how: How) -> bool { self.passes(side, how, false) }
    /// `few`: from some of the blocks, so the check is not so strict.
    fn passes(&self, side: usize, how: How, few: bool) -> bool {
        let screen = how == How::Screen;
        let (whole, piece, rough) = match (how, side) { (How::Screen, 4) => (38.0, 30.0, 5), (How::Screen, _) => (46.0, 32.0, 1), (_, 4) => (36.0, 0.0, 0), (How::Normal, _) => (45.0, 28.0, 1), _ => (40.0, 28.0, 1) };
        let (less, rough, spare) = if few { (1.5, rough + 2, if screen { 3 } else { 0 }) } else { (0.0, rough, 0) };
        let all = less + Self::db(self.color / self.weight.max(1.0)).min(Self::db(self.alpha / self.pixels.max(1.0)));
        let below = |db: f64| self.pieces.iter().filter(|e| Self::db(**e as f64) < db).count();
        // A flat piece comes back equal, or one step away: 48 dB.
        let count = if screen { below(48.0) } else { self.pieces.len() };
        all >= whole && (piece == 0.0 || below(piece) * 100 <= count * rough + spare * 100)
    }
}

struct Tool { exe: PathBuf, tmp: PathBuf, cores: String }
impl Tool {
    /// Where astcenc is; `download` gets it the first time (scripts/tools/astcenc.sh: fixed version, SHA-256 checked).
    fn exe(download: bool) -> Result<PathBuf, String> {
        let engine = crate::mobile::engine_dir();
        let mut c = Command::new("sh");
        c.arg(engine.join("scripts/tools/astcenc.sh")).current_dir(&engine).env("FORJA_TOOLS", crate::mobile::tools_dir());
        if !download { c.env("FORJA_NO_DOWNLOAD", "1"); }
        let o = c.output().map_err(|e| format!("astcenc: {e}"))?;
        if !o.status.success() { return Err(format!("astcenc: {}", String::from_utf8_lossy(&o.stderr).trim())); }
        let exe = PathBuf::from(String::from_utf8_lossy(&o.stdout).trim());
        if !exe.is_file() { return Err(format!("astcenc: program not found in {}", exe.display())); }
        Ok(exe)
    }
    fn find(tmp: &Path) -> Result<Self, String> { Ok(Self { exe: Self::exe(true)?, tmp: tmp.into(), cores: cores().to_string() }) }
    fn run(&self, args: &[&str]) -> Result<(), String> {
        let o = Command::new(&self.exe).args(args).args(["-silent"]).output().map_err(|e| format!("astcenc: {e}"))?;
        if o.status.success() { Ok(()) } else { Err(format!("astcenc: {}{}", String::from_utf8_lossy(&o.stdout).trim(), String::from_utf8_lossy(&o.stderr).trim())) }
    }

    /// Compresses these images in blocks of `side` and keeps the ones that pass the check.
    fn compress(&self, pics: &mut [&mut Pic], side: usize) -> Result<(), String> {
        let (blocks, seen) = self.try_out(pics, side, false)?;
        let mut first = 0;
        for (p, s) in pics.iter_mut().zip(seen) {
            if s.fine(side, p.how) { p.done(Packing::Astc(side as u32, side as u32), &blocks[first * 16..])?; }
            first += p.count(side);
        }
        Ok(())
    }
    /// Which of these images may pass in blocks of `side`, from a few of their blocks. What it leaves out is far from passing.
    fn likely(&self, pics: &[&mut Pic], side: usize) -> Result<Vec<bool>, String> {
        Ok(self.try_out(pics, side, true)?.1.iter().zip(pics).map(|(s, p)| s.passes(side, p.how, true)).collect())
    }
    /// The blocks of these images, all of them or a `few` of each, compressed in one run, and how the ones of each image look.
    ///
    /// A block does not depend on the ones around it. So every level of every image is cut in blocks, they go one after
    /// the other in one big picture, and the answer comes back in the same order.
    fn try_out(&self, pics: &[&mut Pic], side: usize, few: bool) -> Result<(Vec<u8>, Vec<Seen>), String> {
        let mut total = 0usize;
        for p in pics { p.blocks(side, few, |_, _, _| total += 1); }
        if total == 0 { return Ok((vec![], vec![])); }
        let (across, srgb) = (SHEET / side, pics[0].how.srgb());
        let (w, h) = (across * side, total.div_ceil(across) * side);
        let name = |ext: &str| self.tmp.join(format!("tmp-{}.{ext}", std::process::id())).display().to_string();
        let (tga, astc, dds) = (name("tga"), name("astc"), name("dds"));
        // .tga without packing, 32 bits (blue, green, red, alpha), top row first.
        let mut sheet = vec![0u8; 18 + w * h * 4];
        sheet[..18].copy_from_slice(&[0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, w as u8, (w >> 8) as u8, h as u8, (h >> 8) as u8, 32, 0x28]);
        let corner = |n: usize| ((n % across) * side, (n / across) * side);
        let mut n = 0;
        for p in pics {
            p.blocks(side, few, |level, (lw, lh), (x0, y0)| {
                let (sx, sy) = corner(n);
                n += 1;
                for y in 0..side {
                    let (from, to) = ((y0 + y).min(lh - 1) * lw, 18 + ((sy + y) * w + sx) * 4);
                    for x in 0..side {
                        let (i, o) = ((from + (x0 + x).min(lw - 1)) * 4, to + x * 4);
                        sheet[o..o + 4].copy_from_slice(&[level[i + 2], level[i + 1], level[i], level[i + 3]]);
                    }
                }
            });
        }
        fs::write(&tga, sheet).map_err(|e| format!("{tga}: {e}"))?;
        let (pack, open) = if srgb { ("-cs", "-ds") } else { ("-cl", "-dl") };
        let made = self.run(&[pack, &tga, &astc, &format!("{side}x{side}"), "-medium", "-j", &self.cores]).and_then(|()| self.run(&[open, &astc, &dds]));
        let files = made.and_then(|()| Ok((fs::read(&astc).map_err(|e| e.to_string())?, fs::read(&dds).map_err(|e| e.to_string())?)));
        for f in [&tga, &astc, &dds] { let _ = fs::remove_file(f); }
        let (astc, dds) = files?;
        let blocks = texture::parse_astc(&astc)?.3;
        // .dds: 128 bytes of header, then 1 to 4 bytes per pixel, as few as the picture needs: gray, gray and alpha,
        // color, color and alpha.
        let (seen, ch) = (dds.get(128..).unwrap_or_default(), dds.len().saturating_sub(128) / (w * h));
        if !(1..=4).contains(&ch) || seen.len() != w * h * ch { return Err(format!("astcenc: unexpected answer of {} bytes for {w} x {h}", dds.len())); }
        let got = |i: usize| { let p = &seen[i * ch..]; match ch { 1 => [p[0], p[0], p[0], 255], 2 => [p[0], p[0], p[0], p[1]], 3 => [p[0], p[1], p[2], 255], _ => [p[0], p[1], p[2], p[3]] } };
        let (mut n, mut all) = (0, vec![]);
        for p in pics {
            let mut s = Seen::default();
            p.blocks(side, few, |level, (lw, lh), (x0, y0)| {
                let (sx, sy) = corner(n);
                n += 1;
                if !p.seen((lw, lh)) { return; }
                s.block(side, p.how, (0..side * side).map(|i| (i % side, i / side)).filter(|(x, y)| x0 + x < lw && y0 + y < lh).map(|(x, y)| {
                    let i = ((y0 + y) * lw + x0 + x) * 4;
                    ([level[i], level[i + 1], level[i + 2], level[i + 3]], got((sy + y) * w + sx + x))
                }));
            });
            all.push(s);
        }
        Ok((blocks.to_vec(), all))
    }
}

/// Cores for this work. Inside the build queue (AGENTS.md) the same number as cargo; on its own, 4. In a game's pipeline (the
/// engine comes ready, crate::prebuilt) the machine is only for this build: all of them.
fn cores() -> usize {
    let all = || if crate::prebuilt::on() { std::thread::available_parallelism().map_or(4, |n| n.get()) } else { 4 };
    std::env::var("CARGO_BUILD_JOBS").ok().and_then(|v| v.parse().ok()).unwrap_or_else(all)
}

/// Models in work at the same time. One that becomes lighter takes up to 20 times the size of its files in memory, so the ones
/// in work have up to this many bytes of files together. A bigger one works alone.
const TOGETHER: u64 = 24 << 20;
#[derive(Default)]
struct Room { taken: Mutex<u64>, free: Condvar }
struct Place<'a>(&'a Room, u64);
impl Room {
    fn enter(&self, size: u64) -> Place<'_> {
        let taken = self.taken.lock().unwrap_or_else(|e| e.into_inner());
        let mut taken = self.free.wait_while(taken, |t| *t > 0 && *t + size > TOGETHER).unwrap_or_else(|e| e.into_inner());
        *taken += size;
        Place(self, size)
    }
}
impl Drop for Place<'_> {
    fn drop(&mut self) {
        *self.0.taken.lock().unwrap_or_else(|e| e.into_inner()) -= self.1;
        self.0.free.notify_all();
    }
}

/// Takes images, compresses them many at a time and knows the ones that are ready.
struct Press<'a> {
    card: Card,
    cache: &'a Path,
    /// The project wants its images as they are: what is ready stays in the folder, and nothing new is made.
    off: bool,
    tool: Option<Tool>,
    ready: BTreeMap<String, Made>,
    wait: Vec<Pic>,
    pixels: usize,
    encoded: usize,
    warnings: Vec<String>,
}
impl<'a> Press<'a> {
    fn new(card: Card, cache: &'a Path, mut ready: BTreeMap<String, Made>) -> Self {
        ready.retain(|k, m| m.side == 0 || cache.join(ready_file(k)).is_file());
        Self { card, cache, off: false, tool: None, ready, wait: vec![], pixels: 0, encoded: 0, warnings: vec![] }
    }
    fn file(&self, key: &str) -> PathBuf { self.cache.join(ready_file(key)) }
    /// Side of the block of an image that goes compressed.
    fn made(&self, key: &str) -> Option<Made> { self.ready.get(key).copied().filter(|m| m.side > 0 && !self.off) }
    fn leave(&mut self, key: String, from: &str, why: Option<String>) {
        if let Some(why) = why { self.warnings.push(format!("{from}: the image could not be read ({why}); it goes to the app as it is. Save it again as PNG or JPG")); }
        self.ready.insert(key, Made::default());
    }
    /// Asks for an image of the file `from`. One that is too small, or bigger than video cards read, stays as it is.
    fn add(&mut self, from: &str, key: &str, how: How, b: &[u8]) -> Result<(), String> {
        if self.off || self.ready.contains_key(key) || self.wait.iter().any(|p| p.key == key) { return Ok(()); }
        let size = image::ImageReader::new(Cursor::new(b)).with_guessed_format().map_err(|e| e.to_string()).and_then(|r| r.into_dimensions().map_err(|e| e.to_string()));
        let (w, h) = match size { Ok(s) => s, Err(why) => { self.leave(key.into(), from, Some(why)); return Ok(()); } };
        if (w as usize * h as usize) <= SMALL || w.max(h) > 8192 { self.leave(key.into(), from, None); return Ok(()); }
        let (w, h) = (w as usize, h as usize);
        self.wait.push(Pic { key: key.into(), from: from.into(), how, w, h, file: b.to_vec(), data: vec![], ready: None, error: None });
        self.pixels += w * h;
        if self.pixels >= BATCH { self.flush()?; }
        Ok(())
    }
    /// Compresses what is waiting.
    fn flush(&mut self) -> Result<(), String> {
        let mut all = std::mem::take(&mut self.wait);
        self.pixels = 0;
        if all.is_empty() { return Ok(()); }
        let (next, computer) = (Mutex::new(all.iter_mut()), self.card == Card::Computer);
        std::thread::scope(|s| for _ in 0..cores() { s.spawn(|| loop {
            let p = next.lock().unwrap().next();
            let Some(p) = p else { break };
            p.decode();
            if computer && !p.data.is_empty() && let Err(e) = p.bc7() { p.error = Some(e); }
        }); });
        for side in if computer { &[][..] } else { self.card.blocks() }.iter().map(|b| *b as usize) { for srgb in [true, false] {
            let mut pics: Vec<&mut Pic> = all.iter_mut()
                .filter(|p| !p.data.is_empty() && p.how.srgb() == srgb).collect();
            if pics.is_empty() { continue; }
            let t = match &self.tool { Some(t) => t, None => self.tool.insert(Tool::find(self.cache)?) };
            if side > 4 {
                let (big, small): (Vec<_>, Vec<_>) = pics.into_iter().partition(|p| p.count(side) >= MANY);
                let go = t.likely(&big, side)?;
                pics = small.into_iter().chain(big.into_iter().zip(go).filter(|(_, go)| *go).map(|(p, _)| p)).collect();
            }
            if !pics.is_empty() { t.compress(&mut pics, side)?; }
        } }
        for p in all {
            let Some((side, k)) = p.ready else { self.leave(p.key, &p.from, p.error); continue };
            put(&self.file(&p.key), &k)?;
            self.ready.insert(p.key, Made { side: side as u32, w: p.w as u32, h: p.h as u32 });
            self.encoded += 1;
        }
        // A build stopped half way goes on from here the next time.
        save(self.cache, &Index { rule: RULE, images: self.ready.clone(), ..Index::default() })
    }
}
fn save(cache: &Path, i: &Index) -> Result<(), String> { put(&cache.join("index.json"), serde_json::to_string(i).unwrap_or_default().as_bytes()) }
/// Writes a ready file aside and then gives it its name: a game that is open never reads half of one.
fn put(to: &Path, b: &[u8]) -> Result<(), String> {
    let tmp = to.with_extension(format!("tmp{}", std::process::id()));
    fs::write(&tmp, b).and_then(|()| fs::rename(&tmp, to)).map_err(|e| format!("could not save {}: {e}", to.display()))
}
/// One program at a time in this folder, until it drops the file: the editor prepares the textures in the background, and
/// a build can start in the middle. `wait` is called when another one is there. The same program never waits for itself.
fn alone(cache: &Path, wait: &mut dyn FnMut()) -> Option<Arc<fs::File>> {
    static HELD: Mutex<BTreeMap<PathBuf, Weak<fs::File>>> = Mutex::new(BTreeMap::new());
    let mut held = HELD.lock().unwrap();
    if let Some(f) = held.get(cache).and_then(Weak::upgrade) { return Some(f); }
    let f = Arc::new(fs::File::create(cache.join("lock")).ok()?);
    if let Err(fs::TryLockError::WouldBlock) = f.try_lock() { wait(); f.lock().ok()?; }
    held.insert(cache.into(), Arc::downgrade(&f));
    Some(f)
}

/// The index of a .glb and the data block that comes after it.
fn chunks(b: &[u8]) -> Option<(Value, &[u8])> {
    if b.get(..4)? != b"glTF" { return None; }
    let (mut at, mut json, mut bin) = (12, None, &b[..0]);
    while let Some(h) = b.get(at..at + 8) {
        let len = u32::from_le_bytes(h[..4].try_into().ok()?) as usize;
        let data = b.get(at + 8..at + 8 + len)?;
        match &h[4..] { b"JSON" => json = serde_json::from_slice(data).ok(), b"BIN\0" => bin = data, _ => {} }
        at += 8 + len;
    }
    Some((json?, bin))
}
/// A .glb with this index and this data block (its size is a multiple of 4; empty = none).
fn glb(j: &Value, data: &[u8]) -> Vec<u8> {
    let mut text = j.to_string().into_bytes();
    text.resize(text.len().next_multiple_of(4), b' ');
    let tail = if data.is_empty() { 0 } else { 8 + data.len() };
    let mut b = b"glTF".to_vec();
    for v in [2, 20 + text.len() + tail, text.len()] { b.extend_from_slice(&(v as u32).to_le_bytes()); }
    b.extend_from_slice(b"JSON");
    b.extend_from_slice(&text);
    if tail > 0 { b.extend_from_slice(&(data.len() as u32).to_le_bytes()); b.extend_from_slice(b"BIN\0"); b.extend_from_slice(data); }
    b
}
pub(crate) fn list<'a>(j: &'a Value, k: &str) -> &'a [Value] { j[k].as_array().map_or(&[], Vec::as_slice) }
/// A file next to a model, as the model writes it ("../shared/body.bin"), from the project folder. None = outside it.
fn beside(model: &str, uri: &str) -> Option<String> {
    let uri = percent_decode(uri);
    let mut parts: Vec<&str> = model.split('/').collect();
    parts.pop();
    for c in Path::new(&uri).components() {
        match c { Component::Normal(n) => parts.push(n.to_str()?), Component::ParentDir => { parts.pop()?; } Component::CurDir => {} _ => return None }
    }
    Some(parts.join("/"))
}

/// What the materials read from each image of a model, as Bevy loads it: color (sRGB, with holes when the material is
/// MASK), plain values or a normal map. None = leave it alone: two uses that ask for different things, a material
/// extension, or hard pixels.
fn uses(j: &Value) -> Vec<Option<How>> {
    let list = |k: &str| j[k].as_array().map_or(&[][..], Vec::as_slice);
    let mut asked: Vec<Vec<Option<How>>> = vec![vec![]; list("textures").len()];
    let mut ask = |t: &Value, how: Option<How>| if let Some(v) = t["index"].as_u64().and_then(|i| asked.get_mut(i as usize)) { v.push(how); };
    for m in list("materials") {
        let pbr = &m["pbrMetallicRoughness"];
        let color = if m["alphaMode"] == "MASK" { How::cut(m["alphaCutoff"].as_f64().map_or(CUT, |c| c as f32)) } else { How::Color };
        for (t, how) in [(&pbr["baseColorTexture"], color), (&m["emissiveTexture"], How::Color), (&pbr["metallicRoughnessTexture"], How::Data),
            (&m["occlusionTexture"], How::Data), (&m["normalTexture"], How::Normal)] { ask(t, Some(how)); }
        named(&mut m["extensions"].clone(), &mut |t| ask(t, None));
    }
    let mut out: Vec<Vec<Option<How>>> = vec![vec![]; list("images").len()];
    for (t, asked) in list("textures").iter().zip(asked) {
        let Some(v) = t["source"].as_u64().and_then(|i| out.get_mut(i as usize)) else { continue };
        // 9728 = NEAREST: the model asks for hard pixels.
        let hard = t["sampler"].as_u64().is_some_and(|s| j["samplers"][s as usize]["magFilter"] == 9728);
        // A texture that no material uses is loaded as color.
        if hard { v.push(None); } else if asked.is_empty() { v.push(Some(How::Color)); } else { v.extend(asked); }
    }
    out.into_iter().map(|v| v.into_iter().reduce(|a, b| a?.and(b?)).flatten()).collect()
}

/// The textures that the materials name, in extensions too: every `{"index": 3}` whose name ends in "Texture".
fn named(v: &mut Value, f: &mut dyn FnMut(&mut Value)) {
    match v {
        Value::Object(m) => for (k, x) in m.iter_mut() { if k.ends_with("Texture") { f(x); } named(x, f); },
        Value::Array(a) => for x in a { named(x, f); },
        _ => {}
    }
}
/// The index of a model without the textures that no material uses, and the images that only they had. The engine loads
/// every texture of a model: these would take memory for nothing.
fn lean(j: &Value) -> (Value, BTreeSet<usize>) {
    let (mut j, all) = (j.clone(), list(j, "textures").to_vec());
    let at = |t: &Value| t["index"].as_u64().map(|i| i as usize);
    let mut number: Vec<Option<usize>> = vec![None; all.len()];
    if let Some(m) = j.get_mut("materials") { named(m, &mut |t| if let Some(n) = at(t).and_then(|i| number.get_mut(i)) { *n = Some(0); }); }
    let mut stay = vec![];
    for (t, n) in all.iter().zip(&mut number) { if n.is_some() { *n = Some(stay.len()); stay.push(t.clone()); } }
    if stay.len() == all.len() { return (j, BTreeSet::new()); }
    if let Some(m) = j.get_mut("materials") { named(m, &mut |t| if let Some(n) = at(t).and_then(|i| number.get(i).copied().flatten()) { t["index"] = n.into(); }); }
    let images = |l: &[Value]| -> BTreeSet<usize> { l.iter().filter_map(|t| Some(t["source"].as_u64()? as usize)).collect() };
    let gone = &images(&all) - &images(&stay);
    if !stay.is_empty() { j["textures"] = stay.into(); } else if let Some(o) = j.as_object_mut() { o.shift_remove("textures"); }
    (j, gone)
}

/// The bytes of every data block, by name: the path of a .bin, or the path of the .glb that has it inside.
type Blocks = BTreeMap<String, Vec<u8>>;
/// A model: its index, the index without what nobody uses and the images that leave with it (`lean`), and the names of its
/// data blocks (None = written as text in the index, or without bytes).
struct Model { json: Value, lean: Value, unused: BTreeSet<usize>, blocks: Vec<Option<String>> }
impl Model {
    /// Reads a model, and into `data` its blocks that are not there yet. None = a file this code cannot open.
    fn read(root: &Path, rel: &str, data: &mut Blocks) -> Option<Self> {
        let b = fs::read(root.join(rel)).ok()?;
        let json = match chunks(&b) { Some((j, inside)) => { data.insert(rel.into(), inside.into()); j } None => serde_json::from_slice(&b).ok()? };
        let mut blocks = vec![];
        for (i, b) in list(&json, "buffers").iter().enumerate() {
            let name = match b["uri"].as_str() {
                // Inside the file: only the first one of a .glb.
                None => Some(rel.to_string()).filter(|r| i == 0 && data.contains_key(r)),
                Some(u) if u.starts_with("data:") => None,
                Some(u) => Some(beside(rel, u)?),
            };
            if let Some(n) = &name && !data.contains_key(n) { data.insert(n.clone(), fs::read(root.join(n)).ok()?); }
            blocks.push(name);
        }
        let (lean, unused) = lean(&json);
        Some(Self { json, lean, unused, blocks })
    }
    /// The block where a piece of data is, and its place there.
    fn view(&self, i: usize) -> Option<(&str, Range<usize>)> {
        let v = self.json["bufferViews"].get(i)?;
        let at = v["byteOffset"].as_u64().unwrap_or(0) as usize;
        Some((self.blocks.get(v["buffer"].as_u64()? as usize)?.as_deref()?, at..at + v["byteLength"].as_u64()? as usize))
    }
    /// Finds the images of a model and asks for them.
    fn scan(root: &Path, rel: &str, press: &mut Press) -> Result<Entry, String> {
        let (mut e, mut data) = (Entry::default(), Blocks::new());
        let Some(m) = Self::read(root, rel, &mut data) else { e.fixed = true; return Ok(e) };
        e.data = data.keys().filter(|k| *k != rel).cloned().collect();
        let bytes = |i: usize| { let (block, r) = m.view(i)?; data[block].get(r) };
        e.fixed = list(&m.json, "bufferViews").iter().enumerate().any(|(i, v)| !v["extensions"].is_null() || bytes(i).is_none())
            || list(&m.json, "textures").iter().any(|t| !t["extensions"].is_null());
        e.meshes = !e.fixed && geometry::worth(&m.json);
        let images = list(&m.json, "images");
        // An image in a file of its own does not make the code write the model again: every texture of it is still read.
        let (as_it_is, how) = (uses(&m.json), uses(&m.lean));
        for (i, img) in images.iter().enumerate() {
            if let Some(p) = img["uri"].as_str().filter(|u| !u.starts_with("data:")).and_then(|u| beside(rel, u)) {
                if is_image(&p) { e.loose.push((p, as_it_is[i])); } else { e.kept += 1; }
                continue;
            }
            let alone = images.iter().chain(list(&m.json, "accessors")).filter(|x| x["bufferView"] == img["bufferView"]).count() == 1;
            let view = img["bufferView"].as_u64().filter(|_| alone && !e.fixed);
            if m.unused.contains(&i) && view.is_some() { e.unused.push(i); continue; }
            let Some(how) = how[i] else { e.kept += 1; continue };
            let plain = matches!(img["mimeType"].as_str(), Some("image/png" | "image/jpeg"));
            let Some(b) = view.filter(|_| plain).and_then(|v| bytes(v as usize)) else { e.kept += 1; continue };
            let ways: BTreeSet<String> = list(&m.lean, "textures").iter().filter(|t| t["source"].as_u64() == Some(i as u64)).map(|t| reading(&m.lean, t)).collect();
            let key = key(b, how);
            press.add(rel, &key, how, b)?;
            e.uses.push(Use { image: i, key, ways: ways.into_iter().collect() });
        }
        Ok(e)
    }
}

/// Models that read the same data file go together: the file is written once for all of them.
fn groups(files: &BTreeMap<String, Entry>) -> Vec<Vec<&str>> {
    let mut out: Vec<(BTreeSet<&str>, Vec<&str>)> = vec![];
    let mut alone = vec![];
    for (rel, e) in files.iter().filter(|(r, _)| is_model(r)) {
        if e.data.is_empty() { alone.push(vec![rel.as_str()]); continue; }
        let (mut data, mut models) = (e.data.iter().map(String::as_str).collect::<BTreeSet<_>>(), vec![rel.as_str()]);
        out.retain_mut(|g| { let apart = g.0.is_disjoint(&data); if !apart { data.append(&mut g.0); models.append(&mut g.1); } apart });
        models.sort();
        out.push((data, models));
    }
    alone.extend(out.into_iter().map(|g| g.1));
    alone
}

/// Where the bytes that stay in a block went: (first byte before, end before, first byte now), in order.
type Moved = Vec<(usize, usize, usize)>;
/// Joins the pieces of a block that stay, without the space the images left.
fn pack(block: &[u8], mut stay: Vec<Range<usize>>) -> (Moved, Vec<u8>) {
    stay.sort_by_key(|r| (r.start, r.end));
    let mut runs: Vec<Range<usize>> = vec![];
    for r in stay { match runs.last_mut() { Some(l) if r.start <= l.end => l.end = l.end.max(r.end), _ => runs.push(r) } }
    let (mut moved, mut out) = (vec![], Vec::with_capacity(runs.iter().map(|r| r.len() + 3).sum()));
    for r in runs {
        // The same place inside 4 bytes as before: numbers stay where the rules of the format want them.
        while out.len() % 4 != r.start % 4 { out.push(0); }
        moved.push((r.start, r.end, out.len()));
        out.extend_from_slice(&block[r]);
    }
    // A block cannot be empty.
    out.resize(out.len().max(1).next_multiple_of(4), 0);
    (moved, out)
}

/// Writes a group of models again, with `taken` (the images that became files, and the ones that nobody uses) and what
/// nothing in the file uses out of their data. `meshes`: None = as they are, else compact, and with lighter versions when true. Gives every model and every data
/// file, by path, and how many models are compact and have lighter versions.
fn rewrite(root: &Path, group: &[&str], taken: &dyn Fn(&str) -> Vec<(usize, String)>, meshes: Option<bool>) -> Result<(Blocks, usize, usize), String> {
    let mut data = Blocks::new();
    let mut models = vec![];
    for rel in group { models.push((*rel, Model::read(root, rel, &mut data).ok_or_else(|| format!("could not read the model {rel} and its data files"))?, taken(rel))); }
    // The meshes that the models share are made once. This lives until the end: their places in the files go by it.
    let mut made = geometry::Made::default();
    let mut compact: Vec<Option<Compact>> = models.iter().map(|(_, m, _)| {
        let bytes = |i: usize| { let (b, r) = m.view(i)?; data[b].get(r) };
        // It goes to the end of a block that has a name: without one there is nowhere to write.
        meshes.filter(|_| m.blocks.iter().any(Option::is_some)).and_then(|light| Compact::of(&m.lean, &bytes, light, &mut made))
    }).collect();
    let mut stay: BTreeMap<&str, Vec<Range<usize>>> = BTreeMap::new();
    // The pieces of data that leave each model: its images, the geometry that becomes compact, and what nothing in the file
    // uses (some programs leave the old triangles there when they cut a model in pieces).
    let gone: Vec<BTreeSet<usize>> = models.iter().zip(&compact).map(|((_, m, taken), c)| {
        let mut here = BTreeSet::new();
        used(&m.json, &mut here);
        let images = taken.iter().filter_map(|t| m.json["images"][t.0]["bufferView"].as_u64()).map(|v| v as usize);
        (0..list(&m.json, "bufferViews").len()).filter(|i| !here.contains(i)).chain(images).chain(c.iter().flat_map(|c| &c.gone).copied()).collect()
    }).collect();
    for ((_, m, _), gone) in models.iter().zip(&gone) {
        for b in m.blocks.iter().flatten() { stay.entry(b).or_default(); }
        for i in (0..list(&m.json, "bufferViews").len()).filter(|i| !gone.contains(i)) { if let Some((b, r)) = m.view(i) { stay.entry(b).or_default().push(r); } }
    }
    let mut packed: BTreeMap<String, (Moved, Vec<u8>)> = stay.into_iter().map(|(b, r)| (b.to_string(), pack(&data[b], r))).collect();
    let mut placed: BTreeMap<String, Placed> = BTreeMap::new();
    let (mut ready, many, light) = (vec![], compact.iter().flatten().count(), compact.iter().flatten().filter(|c| c.light).count());
    for (((_, m, taken), gone), compact) in models.iter().zip(&gone).zip(&mut compact) {
        let mut j = compact.as_mut().map_or_else(|| m.lean.clone(), |c| std::mem::take(&mut c.json));
        // Pieces of data: the ones that leave go away, the others move.
        let (mut views, mut number) = (vec![], vec![None; list(&m.json, "bufferViews").len()]);
        for (i, v) in list(&m.json, "bufferViews").iter().enumerate().filter(|(i, _)| !gone.contains(i)) {
            let mut v = v.clone();
            if let Some((b, r)) = m.view(i) {
                let run = packed[b].0.iter().rev().find(|x| x.0 <= r.start).ok_or("a piece of data is out of place")?;
                v["byteOffset"] = (run.2 + r.start - run.0).into();
            }
            number[i] = Some(views.len());
            views.push(v);
        }
        j["bufferViews"] = views.into();
        // Images: one entry per file, and each texture points to the file with its way of reading.
        let (mut images, mut place) = (vec![], vec![None; list(&m.json, "images").len()]);
        for (i, img) in list(&m.json, "images").iter().enumerate() { if !taken.iter().any(|t| t.0 == i) { place[i] = Some(images.len()); images.push(img.clone()); } }
        for t in 0..list(&m.lean, "textures").len() {
            let Some(i) = m.lean["textures"][t]["source"].as_u64().map(|i| i as usize) else { continue };
            j["textures"][t]["source"] = match (taken.iter().find(|x| x.0 == i), place.get(i).copied().flatten()) {
                (Some((_, key)), _) => {
                    let img = json!({"uri": image_name(key, &reading(&m.lean, &m.lean["textures"][t]))});
                    images.iter().position(|x| *x == img).unwrap_or_else(|| { images.push(img); images.len() - 1 })
                }
                (None, Some(p)) => p,
                (None, None) => continue,
            }.into();
        }
        j["images"] = images.into();
        renumber(&mut j, &number);
        if let Some(c) = compact.take() {
            // The geometry stays in the file where it was: models that share it go on sharing.
            let there = |n: &str| c.gone.iter().filter_map(|v| m.view(*v)).filter(|(b, _)| *b == n).map(|(_, r)| r.len()).sum::<usize>();
            let home = m.blocks.iter().enumerate().filter_map(|(i, n)| Some((there(n.as_ref()?), std::cmp::Reverse(i), n.as_ref()?))).max();
            if let Some((_, i, n)) = home && let Some(p) = packed.get_mut(n) { c.write(&mut j, i.0, &mut p.1, placed.entry(n.clone()).or_default()); }
        }
        for k in ["bufferViews", "accessors", "images"] { if list(&j, k).is_empty() && let Some(o) = j.as_object_mut() { o.shift_remove(k); } }
        ready.push(j);
    }
    // Now that nothing else goes into the blocks, their sizes.
    let mut out = Blocks::new();
    for ((rel, m, _), mut j) in models.iter().zip(ready) {
        for (b, name) in m.blocks.iter().enumerate() { if let Some(n) = name { j["buffers"][b]["byteLength"] = packed[n].1.len().into(); } }
        let b = if rel.to_ascii_lowercase().ends_with(".gltf") { j.to_string().into_bytes() } else { glb(&j, packed.get(*rel).map_or(&[], |p| &p.1)) };
        out.insert(rel.to_string(), b);
    }
    for (name, (_, b)) in packed { if !group.contains(&name.as_str()) { out.insert(name, b); } }
    Ok((out, many, light))
}
/// Every `bufferView` that the index of a model names, wherever it is, as many times as it is named. Not in `extras`.
pub(crate) fn views(v: &Value, f: &mut dyn FnMut(usize)) {
    match v {
        Value::Object(m) => for (k, x) in m.iter().filter(|(k, _)| *k != "extras") { match x.as_u64().filter(|_| k == "bufferView") { Some(i) => f(i as usize), None => views(x, f) } },
        Value::Array(a) => for x in a { views(x, f); },
        _ => {}
    }
}
/// Every `bufferView` of a model's index, wherever it is (extensions too), gets its new number. What people wrote in
/// `extras` stays.
fn renumber(v: &mut Value, number: &[Option<usize>]) {
    match v {
        Value::Object(m) => for (k, x) in m.iter_mut() {
            if k == "extras" { continue; }
            match x.as_u64().filter(|_| k == "bufferView").and_then(|i| number.get(i as usize).copied().flatten()) { Some(n) => *x = n.into(), None => renumber(x, number) }
        },
        Value::Array(a) => for x in a { renumber(x, number); },
        _ => {}
    }
}

/// The pieces of data that something in the index of a model uses.
fn used(v: &Value, out: &mut BTreeSet<usize>) {
    match v {
        Value::Object(m) => for (k, x) in m { if k == "bufferView" && let Some(i) = x.as_u64() { out.insert(i as usize); } else { used(x, out); } },
        Value::Array(a) => for x in a { used(x, out); },
        _ => {}
    }
}

/// What `prepare` says while it works, as lines for people: the first time in a big game takes a while.
pub fn progress(mut line: impl FnMut(&str)) -> impl FnMut(usize, usize) {
    let mut last = Instant::now();
    move |k, n| {
        if n == 0 { line("waiting: another forja is preparing the textures and models of this project"); }
        else if last.elapsed().as_secs() >= 5 { last = Instant::now(); line(&format!("preparing textures and models: {k} of {n}")); }
    }
}

/// Makes (or reuses) what the project asks for in `want`, compressed images and compact models, and says
/// what goes into the app. `on` gets how many files were done and how many there are, only when there is something to do;
/// 0 of 0 = waiting for another `forja` that does the same work.
///
/// A file that changes while this runs goes in as it is, and the next time reads it again.
pub fn prepare(root: &Path, card: Card, want: &BuildSettings, on: &mut dyn FnMut(usize, usize)) -> Result<(Swap, Report), String> {
    let t0 = Instant::now();
    let (mut r, mut swap) = (Report { format: card.format(), ..Report::default() }, Swap::default());
    let ((scene, stay), all, cache) = (referenced(root), app_files(root), root.join(card.folder()));
    if scene.is_empty() && !all.iter().any(|f| is_model(f) || is_image(f)) && !cache.is_dir() { return Ok((swap, r)); }
    fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
    swap.lock = alone(&cache, &mut || on(0, 0));
    let nanos = || SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let began = nanos();
    let mut old: Index = fs::read(cache.join("index.json")).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default();
    if old.rule != RULE { old = Index::default(); }
    if old.scan != SCAN { old.files.retain(|f, _| !is_model(f)); }
    let mut press = Press::new(card, &cache, std::mem::take(&mut old.images));
    press.off = !want.compress_textures;
    let mut files: BTreeMap<String, Entry> = BTreeMap::new();

    // Size and date of a file and of its data files together. Empty = one of them changed after this began.
    let now = |rel: &str, data: &[String]| -> String {
        let all: Vec<String> = std::iter::once(rel).chain(data.iter().map(String::as_str)).map(|f| stamp(&root.join(f)).unwrap_or_default()).collect();
        let (from, to) = (began, nanos());
        if all.iter().filter_map(|s| s.rsplit(':').next()?.parse::<u128>().ok()).any(|t| (from..=to).contains(&t)) { String::new() } else { all.join("+") }
    };
    let same = |e: &Entry, now: &str, press: &Press| !now.is_empty() && e.stamp == now && (press.off || e.uses.iter().all(|u| press.ready.contains_key(&u.key)));
    // The models that changed since the last time.
    let mut todo = vec![];
    for rel in all.iter().filter(|f| is_model(f)).cloned() { match old.files.remove(&rel) { Some(e) if same(&e, &now(&rel, &e.data), &press) => { files.insert(rel, e); } _ => todo.push(rel) } }
    let (mut read, mut total) = (0, todo.len());
    for rel in todo {
        on(read, total);
        read += 1;
        let mut e = Model::scan(root, &rel, &mut press)?;
        e.stamp = now(&rel, &e.data);
        files.insert(rel, e);
    }

    // Loose images. Scenes and shaders show them as color; a model says what its own are for. Asked for in two ways, the
    // image stays as it is.
    let mut loose: BTreeMap<String, Option<How>> = scene.into_iter().map(|(s, how)| (s, Some(how))).collect();
    for (p, how) in files.values().flat_map(|e| &e.loose) { loose.entry(p.clone()).and_modify(|h| *h = h.and_then(|h| h.and((*how)?))).or_insert(*how); }
    for (p, how) in &mut loose { if stay.contains(p) { *how = None; } }
    // And the ones that are not for 3D.
    for p in crate::screens::images(root, &all, |f| loose.contains_key(f) || stay.contains(f)) { loose.insert(p, Some(How::Screen)); }
    // Images as they are: what was ready waits in the folder for the day the project wants it again.
    if press.off { loose.clear(); files.extend(std::mem::take(&mut old.files).into_iter().filter(|(f, _)| !is_model(f))); }
    let mut todo = vec![];
    for (rel, how) in loose {
        let Some(src) = ops::inside(root, &rel).ok().filter(|p| p.is_file()) else { continue };
        let Some(how) = how else { r.skipped += 1; continue };
        let mut stamp = now(&rel, &[]);
        if !stamp.is_empty() { stamp.push_str(&mark(how)); }
        match old.files.remove(&rel) { Some(e) if same(&e, &stamp, &press) => { files.insert(rel, e); } _ => todo.push((rel, src, how, stamp)) }
    }
    total += todo.len();
    for (rel, src, how, stamp) in todo {
        on(read, total);
        read += 1;
        let b = fs::read(&src).map_err(|e| format!("could not read {rel}: {e}"))?;
        let key = key(&b, how);
        press.add(&rel, &key, how, &b)?;
        files.insert(rel, Entry { stamp, uses: vec![Use { image: 0, key, ways: vec![] }], ..Entry::default() });
    }
    press.flush()?;

    // Models are written again, without the compressed images, compact and with lighter versions.
    let ready = |rel: &str| cache.join(format!("{}.{}", file_hash(rel.as_bytes()), rel.rsplit('.').next().unwrap_or_default()));
    let len = |p: &Path| fs::metadata(p).map_or(0, |m| m.len());
    let taken = |rel: &str| -> Vec<(usize, String)> {
        let e = &files[rel];
        if press.off { return vec![]; }
        e.uses.iter().filter(|u| press.made(&u.key).is_some()).map(|u| (u.image, u.key.clone())).chain(e.unused.iter().map(|i| (*i, String::new()))).collect()
    };
    // Nobody is changing these files now, and nobody did since they were read.
    let quiet = |group: &[&str]| group.iter().all(|m| !files[*m].stamp.is_empty() && now(m, &files[*m].data) == files[*m].stamp);
    struct Job<'a> { group: Vec<&'a str>, all: Vec<&'a str>, from: String, images: bool, meshes: Option<bool> }
    let (mut jobs, mut written, mut todo) = (vec![], BTreeMap::new(), vec![]);
    for group in groups(&files) {
        if !press.off { r.skipped += group.iter().map(|m| files[*m].kept).sum::<usize>(); }
        let images = group.iter().any(|m| !taken(m).is_empty());
        let meshes = (want.compress_models && group.iter().any(|m| files[*m].meshes)).then_some(want.auto_lod);
        if group.iter().any(|m| files[*m].fixed) || !images && meshes.is_none() || !quiet(&group) { if !press.off { r.skipped += group.iter().map(|m| files[*m].uses.len()).sum::<usize>(); } continue; }
        let mut from = group.iter().map(|m| format!("{m} {} {:?}", files[*m].stamp, taken(m))).collect::<Vec<_>>().join("\n");
        if let Some(light) = meshes { from += &format!("\nmeshes {} {light}", geometry::RULE); }
        let data: BTreeSet<&str> = group.iter().flat_map(|m| &files[*m].data).map(String::as_str).collect();
        let job = Job { all: group.iter().copied().chain(data).collect(), group, from: file_hash(from.as_bytes()), images, meshes };
        // Written before. With the images as they are, and no mesh that could be compact, there was nothing to write.
        match old.models.remove(job.group[0]) {
            Some(w) if w.from == job.from && (!images && w.compact == 0 || job.all.iter().all(|f| ready(f).is_file())) => { written.insert(job.group[0].to_string(), w); }
            _ => todo.push(jobs.len()),
        }
        jobs.push(job);
    }
    // One model does not wait for another: each core takes the next one, and writes it.
    total += todo.len();
    let (next, (tx, rx), mut changed, room) = (Mutex::new(todo.into_iter()), mpsc::channel(), BTreeSet::new(), Room::default());
    std::thread::scope(|s| -> Result<(), String> {
        for _ in 0..cores() {
            let (tx, next, jobs, taken, quiet, ready, room) = (tx.clone(), &next, &jobs, &taken, &quiet, &ready, &room);
            s.spawn(move || loop {
                let n = next.lock().unwrap().next();
                let Some(n) = n else { break };
                let job: &Job = &jobs[n];
                let _place = room.enter(job.all.iter().map(|f| len(&root.join(f))).sum());
                let write = || -> Result<Option<Written>, String> {
                    let (new, compact, light) = rewrite(root, &job.group, taken, job.meshes)?;
                    if !quiet(&job.group) { return Ok(None); }
                    // Same content, same date: the quick build replaces in the APK only what changed (crate::quick).
                    if job.images || compact > 0 { for (rel, b) in new { let to = ready(&rel); if fs::read(&to).ok().as_ref() != Some(&b) { put(&to, &b)?; } } }
                    Ok(Some(Written { from: job.from.clone(), compact, light }))
                };
                if tx.send((n, write())).is_err() { break; }
            });
        }
        drop(tx);
        for (n, made) in rx {
            on(read, total);
            read += 1;
            match made? { Some(made) => { written.insert(jobs[n].group[0].to_string(), made); } None => { changed.insert(n); } }
        }
        Ok(())
    })?;

    let mut list = Ready::default();
    let name = |p: &Path| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    for (n, Job { group, all, images, .. }) in jobs.into_iter().enumerate() {
        if changed.contains(&n) { if !press.off { r.skipped += group.iter().map(|m| files[*m].uses.len()).sum::<usize>(); } continue; }
        let made = &written[group[0]];
        (r.compact, r.light) = (r.compact + made.compact, r.light + made.light);
        // Nothing of it changed: it goes as it is.
        if !images && made.compact == 0 { if !press.off { r.skipped += group.iter().map(|m| files[*m].uses.len()).sum::<usize>(); } continue; }
        let dates: BTreeMap<&str, &str> = group.iter().flat_map(|m| std::iter::once(*m).chain(files[*m].data.iter().map(String::as_str)).zip(files[*m].stamp.split('+'))).collect();
        list.groups.push(all.iter().map(|f| ready::File { path: f.to_string(), stamp: dates[f].into(), ready: name(&ready(f)) }).collect());
        for f in all {
            r.file_before += len(&root.join(f));
            r.file_after += len(&ready(f));
            swap.files.insert(root.join(f), ready(f));
        }
        for m in group.into_iter().filter(|_| !press.off) {
            let folder = swap.extra.entry(root.join(m).parent().unwrap_or(root).into()).or_default();
            r.models += files[m].uses.iter().any(|u| press.made(&u.key).is_some()) as usize;
            r.unused += files[m].unused.len();
            for u in &files[m].uses {
                let Some(made) = press.made(&u.key) else { r.skipped += 1; continue };
                list.images.entry(u.key.clone()).or_insert_with(|| m.to_string());
                let (before, after) = texture::gpu_bytes(made.w, made.h, made.side);
                for way in &u.ways {
                    r.gpu_before += before;
                    let file = press.file(&u.key);
                    let size = len(&file);
                    if folder.insert(image_name(&u.key, way), file).is_none() { (r.textures, r.gpu_after, r.file_after) = (r.textures + 1, r.gpu_after + after, r.file_after + size); }
                }
            }
        }
    }
    // Loose images: the KTX2 takes the place of the PNG.
    for (rel, e) in files.iter().filter(|(rel, _)| !is_model(rel) && !press.off) {
        let Some((key, made)) = e.uses.first().and_then(|u| Some((&u.key, press.made(&u.key)?))) else { r.skipped += 1; continue };
        let ((mut before, mut after), src, out) = (texture::gpu_bytes(made.w, made.h, made.side), root.join(rel), press.file(key));
        // Without the mark at the end, what the image is for.
        let date = e.stamp.split(char::is_alphabetic).next().unwrap_or_default();
        // A screen has only the full size on the video card.
        if e.stamp.ends_with('p') { (before, after) = (made.w as u64 * made.h as u64 * 4, made.w.div_ceil(made.side) as u64 * made.h.div_ceil(made.side) as u64 * 16); }
        if date.is_empty() || now(rel, &[]) != date { r.skipped += 1; continue; }
        list.groups.push(vec![ready::File { path: rel.clone(), stamp: date.into(), ready: name(&out) }]);
        (r.textures, r.gpu_before, r.gpu_after) = (r.textures + 1, r.gpu_before + before, r.gpu_after + after);
        (r.file_before, r.file_after) = (r.file_before + len(&src), r.file_after + len(&out));
        swap.files.insert(src, out);
    }

    // What nothing uses any more goes away.
    let keys: BTreeSet<&str> = files.values().flat_map(|e| &e.uses).map(|u| u.key.as_str()).collect();
    let mut images = std::mem::take(&mut press.ready);
    images.retain(|k, _| keys.contains(k.as_str()));
    let used: BTreeSet<PathBuf> = images.iter().filter(|(_, m)| m.side > 0).map(|(k, _)| press.file(k)).chain(swap.files.values().cloned()).chain(["index.json", "lock", ready::LIST].map(|f| cache.join(f))).collect();
    for f in fs::read_dir(&cache).into_iter().flatten().flatten().map(|f| f.path()) { if f.is_file() && !used.contains(&f) { let _ = fs::remove_file(f); } }
    (r.encoded, r.warnings) = (press.encoded, press.warnings);
    save(&cache, &Index { rule: RULE, scan: SCAN, files, images, models: written })?;
    // A build for a phone leaves the list of this computer as it was: its files are the same ones.
    if card != Card::Phone {
        let mut list = Ready::new(list.groups, list.images, want);
        list.folder = card.folder();
        list.save(root)?;
    }
    r.ms = t0.elapsed().as_millis();
    Ok((swap, r))
}

/// The project gets the files as they are in the app. To measure on the computer (`FORJA_TEXTURAS=astc` or `=bc7` with
/// `forja bench midia`, on its own test project); the app build never changes the project.
pub fn in_place(root: &Path, card: Card) -> Result<Report, String> {
    let (swap, r) = prepare(root, card, &BuildSettings::default(), &mut |_, _| {})?;
    let new = swap.extra.iter().flat_map(|(d, names)| names.iter().map(move |(n, c)| (d.join(n), c)));
    for (to, c) in swap.files.iter().map(|(a, b)| (a.clone(), b)).chain(new) {
        fs::copy(c, &to).map_err(|e| format!("{}: {e}", to.display()))?;
        if !is_image(&to.to_string_lossy()) || c.extension().is_none_or(|e| e != "ktx2") { continue; }
        let mut m = to.into_os_string();
        m.push(".meta");
        fs::write(PathBuf::from(m), texture::meta(true)).map_err(|e| e.to_string())?;
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only the images: the meshes of the models stay as they are.
    fn prepare(root: &Path, card: Card, on: &mut dyn FnMut(usize, usize)) -> Result<(Swap, Report), String> {
        super::prepare(root, card, &BuildSettings { compress_models: false, ..BuildSettings::default() }, on)
    }
    fn project(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("forja-textures-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        ops::create_project(&d, "Textures", "com.test.textures").unwrap();
        fs::create_dir_all(d.join("textures")).unwrap();
        fs::create_dir_all(d.join("models")).unwrap();
        d
    }
    fn objects(d: &Path, list: &[Value]) {
        let mut s = ops::load_scene(d, "main").unwrap();
        ops::upsert(&mut s, list).unwrap();
        ops::save_scene(d, "main", &s).unwrap();
    }
    /// The tests below compress for real. They only run when astcenc is already in the engine's folder (a test downloads
    /// nothing); without it they say so and stop.
    fn no_tool() -> bool {
        let engine = crate::mobile::engine_dir();
        let none = !engine.join("tools/astcenc").is_dir();
        if none { eprintln!("skipped: no astcenc in {}/tools (scripts/tools/astcenc.sh)", engine.display()); }
        none
    }
    fn png(w: u32, h: u32, px: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
        let mut o = std::io::Cursor::new(vec![]);
        image::RgbaImage::from_fn(w, h, |x, y| image::Rgba(px(x, y))).write_to(&mut o, image::ImageFormat::Png).unwrap();
        o.into_inner()
    }
    /// Soft color: any block keeps it.
    fn soft(x: u32, y: u32) -> [u8; 4] { [x as u8 / 2, y as u8 / 2, 90, 255] }
    /// Numbers with no pattern (the same ones every time): no block keeps them.
    fn noise(x: u32, y: u32) -> [u8; 4] {
        let v = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263)).wrapping_mul(1_274_126_177);
        let v = (v ^ (v >> 13)).wrapping_mul(1_103_515_245);
        [(v >> 24) as u8, (v >> 16) as u8, (v >> 8) as u8, 255]
    }
    /// A model of one triangle with these images: its index and its data. The images go between the two pieces of
    /// geometry: both have to land in the right place afterwards.
    fn triangle(images: &[Vec<u8>], materials: Value, textures: Value) -> (Value, Vec<u8>) {
        let pos: Vec<u8> = [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0].iter().flat_map(|v| v.to_le_bytes()).collect();
        let idx: Vec<u8> = [0u16, 1, 2].iter().flat_map(|v| v.to_le_bytes()).collect();
        let (mut bin, mut views) = (vec![], vec![]);
        for d in [&pos].into_iter().chain(images).chain([&idx]) {
            bin.resize(bin.len().next_multiple_of(4), 0u8);
            views.push(json!({"buffer": 0, "byteOffset": bin.len(), "byteLength": d.len()}));
            bin.extend_from_slice(d);
        }
        bin.resize(bin.len().next_multiple_of(4), 0);
        (json!({"asset": {"version": "2.0"}, "buffers": [{"byteLength": bin.len()}], "bufferViews": views,
            "accessors": [{"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3", "min": [0, 0, 0], "max": [1, 1, 0]},
                {"bufferView": images.len() + 1, "componentType": 5123, "count": 3, "type": "SCALAR"}],
            "images": images.iter().enumerate().map(|(i, _)| json!({"bufferView": i + 1, "mimeType": "image/png"})).collect::<Vec<_>>(),
            "samplers": [{"magFilter": 9729, "wrapS": 33071}, {"magFilter": 9728}], "textures": textures, "materials": materials,
            "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "indices": 1, "material": 0}]}], "nodes": [{"mesh": 0}], "scenes": [{"nodes": [0]}], "scene": 0}), bin)
    }
    /// The same index, with its first block in a file.
    fn in_file(j: &Value, uri: &str) -> Value { let mut j = j.clone(); j["buffers"][0]["uri"] = uri.into(); j }
    /// What the game reads of a model: the bytes of each accessor and of each image that is still inside.
    fn pieces(root: &Path, rel: &str) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
        let mut data = Blocks::new();
        let m = Model::read(root, rel, &mut data).unwrap_or_else(|| panic!("{rel} opens"));
        let get = |v: &Value| { let (b, r) = m.view(v["bufferView"].as_u64().unwrap() as usize).unwrap(); data[b][r].to_vec() };
        (list(&m.json, "accessors").iter().map(get).collect(), list(&m.json, "images").iter().filter(|i| !i["bufferView"].is_null()).map(get).collect())
    }
    fn names(d: &Path) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into()).collect();
        v.sort();
        v
    }
    fn vk(k: &[u8]) -> u32 { u32::from_le_bytes(k[12..16].try_into().unwrap()) }

    #[test]
    fn big_models_take_turns() {
        use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
        let (room, now) = (Room::default(), AtomicU64::new(0));
        std::thread::scope(|s| for mb in [20, 3, 100, 20, 1, 8, 30, 2, 24] {
            let (room, now) = (&room, &now);
            s.spawn(move || {
                let _place = room.enter(mb << 20);
                let sum = now.fetch_add(mb, SeqCst) + mb;
                assert!(sum == mb || sum << 20 <= TOGETHER, "{sum} MB at the same time");
                std::thread::sleep(std::time::Duration::from_millis(3));
                now.fetch_sub(mb, SeqCst);
            });
        });
        assert_eq!(*room.taken.lock().unwrap(), 0);
    }

    #[test]
    fn finds_textures_of_shapes_materials_prefabs_and_shaders() {
        let d = project("find");
        for f in ["materials", "prefabs", "shaders"] { fs::create_dir_all(d.join(f)).unwrap(); }
        fs::write(d.join("shaders/water.wgsl"), "// @param waves texture = textures/waves.png\n// @param foam texture = white\n// @param ramp texture linear = textures/ramp.png\n// @param ground texture linear = white\nfn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(1.0); }\n").unwrap();
        // With 16 bits per color: numbers for one parameter and a color for the other.
        fs::write(d.join("shaders/hill.wgsl"), "// @param height texture linear = textures/height.png\n// @param paint texture = textures/paint.png\nfn surface(s: Surface, p: Params) -> vec4<f32> { return tex_paint(s.uv) * tex_height(s.uv); }\n").unwrap();
        for f in ["height", "paint"] { image::ImageBuffer::<image::Luma<u16>, Vec<u16>>::new(4, 4).save(d.join(format!("textures/{f}.png"))).unwrap(); }
        objects(&d, &[json!({"id": "crate", "components": {"mesh": {"shape": "box", "texture": "images/wood.png"}}}),
            json!({"id": "hill", "components": {"mesh": {"shape": "plane"}, "shader": {"path": "shaders/hill.wgsl"}}}),
            json!({"id": "character", "components": {"sprite": {"image": "images/character.png"}}}),
            json!({"id": "lake", "components": {"mesh": {"shape": "plane"}, "shader": {"path": "shaders/water.wgsl", "params": {"foam": "textures/foam.jpg", "ground": "textures/relief.png"}}}}),
            json!({"id": "land", "components": {"terrain": {"heightmap": "textures/relief.png", "splatmap": "textures/mask.png", "layers": [{"texture": "textures/grass.png"}]}}}),
            json!({"id": "grass", "components": {"mesh": {"shape": "plane", "texture": "textures/grass.png"}, "scatter": {"mask_image": "textures/where.png"}}}),
            json!({"id": "window", "components": {"mesh": {"shape": "box", "texture": "images/side.png"}}}),
            json!({"id": "shine", "components": {"reflection_probe": {"faces": vec!["images/side.png"; 6]}}})]);
        fs::write(d.join("materials/stone.material.json"), r##"{"color": "#ffffff", "texture": "images/stone.jpg"}"##).unwrap();
        fs::write(d.join("prefabs/barrel.prefab.json"), r#"{"objects": [{"id": "barrel", "components": {"mesh": {"shape": "cylinder", "texture": "images/rust.png"}}}]}"#).unwrap();
        let (all, stay) = referenced(&d);
        assert!(stay.iter().eq(["images/side.png", "textures/height.png", "textures/mask.png", "textures/relief.png", "textures/where.png"]), "{stay:?}");
        assert!(all.values().all(|h| *h == How::Color));
        assert_eq!(all.into_keys().collect::<Vec<_>>(), ["images/rust.png", "images/stone.jpg", "images/wood.png", "textures/foam.jpg", "textures/grass.png", "textures/paint.png", "textures/ramp.png", "textures/waves.png"]);
        let _ = fs::remove_dir_all(&d);
    }

    /// `blend: "cutout"` reaches the images of its object, of its material file and of its .wgsl, and no other. In the app,
    /// the smaller versions keep the same part solid: averaged only, these thin bars would vanish.
    #[test]
    fn a_cut_image_keeps_its_holes_in_every_level() {
        let d = project("cut");
        for f in ["materials", "shaders"] { fs::create_dir_all(d.join(f)).unwrap(); }
        fs::write(d.join("textures/fence.png"), png(128, 128, |x, _| [200, 200, 200, if x % 16 < 3 { 255 } else { 0 }])).unwrap();
        fs::write(d.join("shaders/leaf.wgsl"), "// @cutout\n// @param image texture = white\nfn surface(s: Surface, p: Params) -> vec4<f32> { return tex_image(s.uv); }\n").unwrap();
        fs::write(d.join("materials/grate.material.json"), r#"{"texture": "textures/grate.png", "blend": "cutout"}"#).unwrap();
        fs::write(d.join("materials/stone.material.json"), r#"{"texture": "textures/stone.png"}"#).unwrap();
        objects(&d, &[json!({"id": "crate", "components": {"mesh": {"shape": "box", "texture": "textures/wood.png"}}}),
            json!({"id": "fence", "components": {"mesh": {"shape": "plane", "texture": "textures/fence.png"}, "materials": {"0": {"blend": "cutout"}}}}),
            json!({"id": "leaf", "components": {"mesh": {"shape": "plane"}, "shader": {"path": "shaders/leaf.wgsl", "params": {"image": "textures/leaf.png"}}}})]);
        let all = referenced(&d).0;
        assert_eq!(all.iter().filter(|(_, h)| **h == How::Cut(128)).map(|(f, _)| f.as_str()).collect::<Vec<_>>(), ["textures/fence.png", "textures/grate.png", "textures/leaf.png"]);
        assert_eq!(all.len(), 5, "{all:?}");
        let (swap, _) = prepare(&d, Card::Computer, &mut |_, _| {}).unwrap();
        let k = fs::read(&swap.files[&d.join("textures/fence.png")]).unwrap();
        let place = |i: usize| u64::from_le_bytes(k[i..i + 8].try_into().unwrap()) as usize;
        for n in 1..=4 {
            let (at, len) = (place(80 + 24 * n), place(88 + 24 * n));
            let alpha: Vec<u8> = k[at..at + len].as_chunks::<16>().0.iter().flat_map(|b| bc7::decode(b).unwrap()).map(|p| p[3]).collect();
            let solid = alpha.iter().filter(|a| **a >= 128).count() as f32 / alpha.len() as f32;
            assert!((solid - 3.0 / 16.0).abs() < 0.07, "level {n}: {solid}");
        }
        let _ = fs::remove_dir_all(&d);
    }

    /// Color, values and normal maps are averaged and compressed in different ways; an image with two uses, with hard
    /// pixels or read by a material extension stays as it is. A color that some material cuts is a cut image.
    #[test]
    fn each_image_of_a_model_has_one_use() {
        let tex = |i: usize| json!({"index": i});
        let j = json!({"images": [{}, {}, {}, {}, {}, {}, {}, {}], "samplers": [{"magFilter": 9729}, {"magFilter": 9728}],
            "textures": [{"source": 0, "sampler": 0}, {"source": 1}, {"source": 2}, {"source": 3, "sampler": 1}, {"source": 4}, {"source": 5}, {"source": 6}, {"source": 7}],
            "materials": [
                {"pbrMetallicRoughness": {"baseColorTexture": tex(0), "metallicRoughnessTexture": tex(1)}, "occlusionTexture": tex(1), "normalTexture": tex(2)},
                {"pbrMetallicRoughness": {"baseColorTexture": tex(3)}, "emissiveTexture": tex(0), "normalTexture": tex(4)},
                {"pbrMetallicRoughness": {"baseColorTexture": tex(4)}, "extensions": {"KHR_materials_clearcoat": {"clearcoatTexture": tex(5)}}},
                {"pbrMetallicRoughness": {"baseColorTexture": tex(7)}},
                {"alphaMode": "MASK", "pbrMetallicRoughness": {"baseColorTexture": tex(7)}},
                {"alphaMode": "MASK", "alphaCutoff": 0.25, "pbrMetallicRoughness": {"baseColorTexture": tex(7)}}]});
        assert_eq!(uses(&j), [Some(How::Color), Some(How::Data), Some(How::Normal), None, None, None, Some(How::Color), Some(How::Cut(64))]);
    }

    /// The project's files become KTX2 with every level, and the second build reuses them.
    #[test]
    fn build_writes_ktx2_with_every_mip_level() {
        if no_tool() { return; }
        let d = project("mips");
        fs::write(d.join("textures/a.png"), png(256, 128, soft)).unwrap();
        image::RgbImage::from_fn(128, 128, |x, _| image::Rgb([if x / 8 % 2 == 0 { 0 } else { 255 }, 40, 40])).save(d.join("textures/b.jpg")).unwrap();
        // No block divides these sides: the last ones go past the edges.
        fs::write(d.join("textures/odd.png"), png(131, 127, soft)).unwrap();
        // Stay as they are: small, and one that the loss would spoil.
        fs::write(d.join("textures/small.png"), png(64, 64, soft)).unwrap();
        fs::write(d.join("textures/noise.png"), png(128, 128, noise)).unwrap();
        let list: Vec<Value> = ["a.png", "b.jpg", "small.png", "odd.png", "noise.png"].iter().map(|f| json!({"id": f.split('.').next(), "components": {"mesh": {"shape": "box", "texture": format!("textures/{f}")}}})).collect();
        objects(&d, &list);
        let (swap, r) = prepare(&d, Card::Phone, &mut |_, _| {}).unwrap();
        assert_eq!((swap.files.len(), r.textures, r.encoded, r.skipped), (3, 3, 3, 2), "{r:?}");
        for (src, want) in [("textures/a.png", [256, 128, 9]), ("textures/b.jpg", [128, 128, 8]), ("textures/odd.png", [131, 127, 8])] {
            let k = fs::read(&swap.files[&d.join(src)]).unwrap();
            assert_eq!([20, 24, 40].map(|i| u32::from_le_bytes(k[i..i + 4].try_into().unwrap())), want, "{src}: size and mip levels in the KTX2");
        }
        assert_eq!(vk(&fs::read(&swap.files[&d.join("textures/a.png")]).unwrap()), 172, "a soft image takes the light block: ASTC_8x8_SRGB_BLOCK");
        assert_eq!(prepare(&d, Card::Phone, &mut |_, _| {}).unwrap().1.encoded, 0, "second build reuses");
        // An image that leaves the project leaves the folder of ready files too.
        fs::remove_file(d.join("textures/b.jpg")).unwrap();
        prepare(&d, Card::Phone, &mut |_, _| {}).unwrap();
        assert_eq!(fs::read_dir(d.join(".forja/textures")).unwrap().count(), 4, "a.png, odd.png, the index and the lock");
        let _ = fs::remove_dir_all(&d);
    }

    /// Images of screens, also the ones that nothing names: a PNG with the blocks inside, for a JPG too, and no `.meta` that says
    /// it is something else.
    #[test]
    fn images_of_screens_become_a_png_of_blocks() {
        let d = project("screens");
        fs::create_dir_all(d.join("images")).unwrap();
        let round = |x: u32, y: u32| { let far = (x as f32 - 100.0).hypot(y as f32 - 60.0); let [r, g, b, _] = soft(x, y); [r, g, b, ((58.0 - far) * 128.0).clamp(0.0, 255.0) as u8] };
        fs::write(d.join("images/button.png"), png(201, 120, round)).unwrap();
        image::RgbImage::from_fn(256, 100, |x, y| { let [r, g, b, _] = soft(x, y); image::Rgb([r, g, b]) }).save(d.join("images/photo.jpg")).unwrap();
        fs::write(d.join("textures/wall.png"), png(128, 128, soft)).unwrap();
        // These stay as they are: small, with a loss that would show, and what can be heights that only a script names.
        fs::write(d.join("images/small.png"), png(64, 64, soft)).unwrap();
        fs::write(d.join("images/noise.png"), png(128, 128, noise)).unwrap();
        fs::write(d.join("images/hills.png"), png(128, 128, |x, y| { let v = (x + y) as u8 / 2; [v, v, v, 255] })).unwrap();
        image::ImageBuffer::from_fn(128, 128, |x, y| image::Rgb([x as u16 * 256, y as u16 * 256, 0])).save(d.join("images/deep.png")).unwrap();
        objects(&d, &[json!({"id": "wall", "components": {"mesh": {"shape": "box", "texture": "textures/wall.png"}}})]);
        let was = |f: &str| image::open(d.join(f)).unwrap().into_rgba8();
        let before = [was("images/button.png"), was("images/photo.jpg")];
        let (swap, r) = prepare(&d, Card::Computer, &mut |_, _| {}).unwrap();
        assert_eq!(swap.files.keys().map(|f| f.strip_prefix(&d).unwrap().to_str().unwrap()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>(), ["images/button.png", "images/photo.jpg", "textures/wall.png"]);
        assert_eq!((r.textures, r.skipped), (3, 4), "{r:?}");
        assert_eq!(prepare(&d, Card::Computer, &mut |_, _| {}).unwrap().1.encoded, 0, "the next build has them ready");

        in_place(&d, Card::Computer).unwrap();
        assert_eq!(names(&d.join("images")).iter().filter(|n| n.ends_with(".meta")).count(), 0);
        assert!(d.join("textures/wall.png.meta").is_file(), "the wall is a KTX2");
        for (f, was) in ["images/button.png", "images/photo.jpg"].into_iter().zip(before) {
            let mut px = image::load_from_memory_with_format(&fs::read(d.join(f)).unwrap(), image::ImageFormat::Png).unwrap().into_rgba8().into_raw();
            assert_eq!(texture::open_sheet(&mut px), Some((Packing::Bc7, was.dimensions())), "{f}");
            let (w, h) = (was.width() as usize, was.height() as usize);
            let mut s = Seen::default();
            for (n, b) in px.as_chunks::<16>().0.iter().take(w.div_ceil(4) * h.div_ceil(4)).enumerate() {
                let (back, x, y) = (bc7::decode(b).unwrap(), n % w.div_ceil(4) * 4, n / w.div_ceil(4) * 4);
                s.block(4, How::Screen, (0..16).filter(|i| x + i % 4 < w && y + i / 4 < h).map(|i| (was.get_pixel((x + i % 4) as u32, (y + i / 4) as u32).0, back[i])));
            }
            assert!(s.fine(4, How::Screen), "{f}");
        }
        let _ = fs::remove_dir_all(&d);
    }

    /// In a big flat panel, all there is to see is its corners: a few bad pieces there ask for a better block. In a busy picture
    /// nobody finds them.
    #[test]
    fn the_corners_of_a_flat_panel_count() {
        let seen = |flat: usize, busy: usize, bad: usize| {
            let error = |db: f32| 255.0 * 255.0 / 10f32.powf(db / 10.0);
            Seen { weight: 1.0, pixels: 1.0, pieces: [vec![0.0; flat], vec![error(40.0); busy], vec![error(29.0); bad]].concat(), ..Seen::default() }
        };
        for side in [4, 6, 8] {
            assert!(seen(0, 2000, 10).fine(side, How::Screen), "{side}");
            assert!(!seen(2000, 100, 10).fine(side, How::Screen), "{side}");
        }
    }

    /// The more there is in a picture, the smaller its blocks. All of them look the same as the original. On a screen, where people
    /// see it from the front, the same picture never gets a bigger block than on a 3D object.
    #[test]
    fn a_phone_gets_the_lightest_blocks_that_keep_each_picture() {
        if no_tool() { return; }
        let d = project("blocks");
        fs::create_dir_all(d.join("images")).unwrap();
        let grain = [0, 8, 12, 13, 14, 15, 16, 20, 28, 40];
        for g in grain {
            let px = |x: u32, y: u32| { let (a, b) = (soft(x, y), noise(x, y)); std::array::from_fn(|c| if c == 3 { 255 } else { (a[c] as i32 + (b[c] as i32 - 128) * g / 256).clamp(0, 255) as u8 }) };
            fs::write(d.join(format!("textures/{g}.png")), png(120, 120, px)).unwrap();
            fs::copy(d.join(format!("textures/{g}.png")), d.join(format!("images/{g}.png"))).unwrap();
        }
        objects(&d, &grain.map(|g| json!({"id": format!("g{g}"), "components": {"mesh": {"shape": "box", "texture": format!("textures/{g}.png")}}})));
        let (swap, _) = prepare(&d, Card::Phone, &mut |_, _| {}).unwrap();
        let sides = grain.map(|g| swap.files.get(&d.join(format!("textures/{g}.png"))).map_or(0, |f| match vk(&fs::read(f).unwrap()) { 172 => 8, 166 => 6, 162 => 5, 158 => 4, v => v }));
        assert!(sides.windows(2).all(|w| w[0] >= w[1]) && [8, 6, 5, 4].iter().all(|s| sides.contains(s)), "{sides:?}");
        let screens = grain.map(|g| swap.files.get(&d.join(format!("images/{g}.png"))).map_or(0, |f| texture::open_sheet(&mut image::open(f).unwrap().into_rgba8().into_raw()).unwrap().0.block().0));
        assert!(screens.iter().zip(sides).all(|(a, b)| *a <= b) && [8, 4, 0].iter().all(|s| screens.contains(s)), "{screens:?} {sides:?}");
        let _ = fs::remove_dir_all(&d);
    }

    /// A few blocks of a big image say what the whole image says: what passes is never left out, and what is far from
    /// passing does not get the whole work.
    #[test]
    fn a_few_blocks_tell_which_images_are_worth_the_work() {
        if no_tool() { return; }
        let d = project("few");
        let t = Tool::find(&d).unwrap();
        let grain = [0, 12, 16, 40, 64];
        let mut pics = grain.map(|g| {
            let file = png(512, 512, |x, y| { let (a, b) = (soft(x, y), noise(x, y)); std::array::from_fn(|c| if c == 3 { 255 } else { (a[c] as i32 + (b[c] as i32 - 128) * g / 256).clamp(0, 255) as u8 }) });
            let mut p = Pic { key: g.to_string(), from: String::new(), how: How::Color, w: 512, h: 512, file, data: vec![], ready: None, error: None };
            p.decode();
            p
        });
        let pics: Vec<&mut Pic> = pics.iter_mut().collect();
        for side in [8, 6, 5] {
            assert!(pics[0].count(side) >= MANY);
            let whole: Vec<bool> = t.try_out(&pics, side, false).unwrap().1.iter().map(|s| s.fine(side, How::Color)).collect();
            let likely = t.likely(&pics, side).unwrap();
            assert!(whole.iter().zip(&likely).all(|(w, l)| *l || !w), "{side}: {whole:?} {likely:?}");
            assert_eq!((likely[0], likely[3], likely[4]), (true, false, false), "{side}: {likely:?}");
        }
        let _ = fs::remove_dir_all(&d);
    }

    /// Images leave models that share a data file (a .glb, a .gltf, and a .glb with a block of its own): the geometry
    /// stays byte for byte, the file is written once, and each texture points to its image with its way of reading.
    #[test]
    fn images_leave_models_that_share_their_data() {
        let d = project("rewrite");
        fs::create_dir_all(d.join("models/far")).unwrap();
        let images = [vec![1u8; 101], vec![2; 50], vec![3; 7]];
        let textures = json!([{"source": 0, "sampler": 0}, {"source": 1}, {"source": 2, "sampler": 1}, {"source": 0}]);
        let mut materials = json!([{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}, "metallicRoughnessTexture": {"index": 2}}, "normalTexture": {"index": 1}, "emissiveTexture": {"index": 3}}]);
        materials[0]["extras"] = json!({"bufferView": 2});
        let (j, bin) = triangle(&images, materials, textures);
        fs::write(d.join("models/my lamp.bin"), &bin).unwrap();
        fs::write(d.join("models/a.gltf"), in_file(&j, "my%20lamp.bin").to_string()).unwrap();
        // The same data from another folder, and its own block with one more image.
        let mut far = in_file(&j, "x");
        far["buffers"] = json!([{"byteLength": 8}, {"byteLength": bin.len(), "uri": "../my%20lamp.bin"}]);
        for v in far["bufferViews"].as_array_mut().unwrap() { v["buffer"] = 1.into(); }
        far["bufferViews"].as_array_mut().unwrap().push(json!({"buffer": 0, "byteLength": 5}));
        far["images"].as_array_mut().unwrap().push(json!({"bufferView": 5, "mimeType": "image/png"}));
        fs::write(d.join("models/far/b.glb"), glb(&far, &[9, 9, 9, 9, 9, 0, 0, 0])).unwrap();
        let group = ["models/a.gltf", "models/far/b.glb"];
        let before: Vec<_> = group.iter().map(|m| pieces(&d, m)).collect();
        // Image 0 becomes a file in both; image 1 only in the first one, so its bytes stay for the other.
        let out = rewrite(&d, &group, &|m| if m == group[0] { vec![(0, "paint".into()), (1, "bumps".into())] } else { vec![(0, "paint".into())] }, None).unwrap().0;
        assert_eq!(out.keys().collect::<Vec<_>>(), ["models/a.gltf", "models/far/b.glb", "models/my lamp.bin"]);
        assert!(out["models/my lamp.bin"].len() <= bin.len() - 100, "the bytes of image 0 left");
        for (f, b) in &out { fs::write(d.join(f), b).unwrap(); }
        for (m, (geometry, inside)) in group.iter().zip(&before) {
            let now = pieces(&d, m);
            assert!(now.0 == *geometry, "{m}: the geometry did not change");
            assert!(now.1 == inside[if *m == group[0] { 2 } else { 1 }..], "{m}: the images that stay did not change");
        }
        let j: Value = serde_json::from_slice(&out["models/a.gltf"]).unwrap();
        assert_eq!(j["images"], json!([{"bufferView": 1, "mimeType": "image/png"}, {"uri": "paint-l_c_.ktx2"}, {"uri": "bumps-____.ktx2"}, {"uri": "paint-____.ktx2"}]));
        assert_eq!(j["textures"].as_array().unwrap().iter().map(|t| t["source"].as_u64().unwrap()).collect::<Vec<_>>(), [1, 2, 0, 3]);
        assert_eq!(j["materials"][0]["extras"]["bufferView"], 2, "what people wrote in extras stays");
        assert_eq!(j["buffers"][0]["byteLength"], out["models/my lamp.bin"].len());
        let b = &out["models/far/b.glb"];
        assert_eq!(u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize, b.len(), "total size in the header");
        let _ = fs::remove_dir_all(&d);
    }

    /// A texture that no material uses leaves with its image: the engine would load it for nothing. What stays keeps its
    /// way of reading, and an image that is also in an unused texture counts only for its real use.
    #[test]
    fn what_no_material_uses_leaves_the_model() {
        let d = project("unused");
        let images = [png(128, 128, |x, _| [x as u8, 9, 9, 255]), png(128, 128, soft), png(128, 64, |x, _| [100 + x as u8 / 4, 128, 250, 255])];
        // Texture 0 and its image are of nobody; texture 3 reads the normal map as a color, for nobody.
        let textures = json!([{"source": 0}, {"source": 1, "sampler": 0}, {"source": 2}, {"source": 2, "sampler": 1}]);
        let (j, bin) = triangle(&images, json!([{"normalTexture": {"index": 2}, "pbrMetallicRoughness": {"baseColorTexture": {"index": 1}}}]), textures);
        fs::write(d.join("models/lamp.glb"), glb(&j, &bin)).unwrap();
        let (j, bin) = triangle(&images[..1], json!([{"name": "plain"}]), json!([{"source": 0}]));
        fs::write(d.join("models/plain.glb"), glb(&j, &bin)).unwrap();
        let (swap, r) = prepare(&d, Card::Computer, &mut |_, _| {}).unwrap();
        assert_eq!((r.models, r.textures, r.skipped, r.unused), (1, 2, 0, 2), "{r:?}");
        assert!(r.line().ends_with("; 2 that no material uses left out"), "{}", r.line());
        let (color, normal) = (image_name(&key(&images[1], How::Color), "l_c_"), image_name(&key(&images[2], How::Normal), "____"));
        let mut want = [color.clone(), normal.clone()];
        want.sort();
        assert!(swap.extra[&d.join("models")].keys().eq(&want), "{:?}", swap.extra);
        let ready = |f: &str| chunks(&fs::read(&swap.files[&d.join("models").join(f)]).unwrap()).map(|(j, b)| (j, b.len())).unwrap();
        let (j, len) = ready("lamp.glb");
        assert_eq!(j["images"], json!([{"uri": color}, {"uri": normal}]));
        assert_eq!(j["textures"], json!([{"source": 0, "sampler": 0}, {"source": 1}]));
        assert_eq!((&j["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["index"], &j["materials"][0]["normalTexture"]["index"]), (&json!(0), &json!(1)));
        assert!(len < 64, "only the triangle: {len} bytes");
        let (j, len) = ready("plain.glb");
        assert!(j.get("images").is_none() && j.get("textures").is_none() && len < 64, "{j}");
        assert_eq!(pieces(&d, "models/plain.glb").0.len(), 2, "the project's own file did not change");
        let _ = fs::remove_dir_all(&d);
    }

    /// Models this code does not understand, and every model that shares data with them, stay as they are.
    #[test]
    fn models_it_cannot_rewrite_stay_as_they_are() {
        let d = project("fixed");
        let (j, bin) = triangle(&[png(8, 8, soft)], json!([{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}}]), json!([{"source": 0}]));
        fs::write(d.join("models/shared.bin"), &bin).unwrap();
        let put = |f: &str, change: &dyn Fn(&mut Value)| { let mut j = in_file(&j, "shared.bin"); change(&mut j); fs::write(d.join("models").join(f), j.to_string()).unwrap(); };
        put("good.gltf", &|_| {});
        put("packed.gltf", &|j| j["bufferViews"][0]["extensions"] = json!({"EXT_meshopt_compression": {"buffer": 0}}));
        put("by_extension.gltf", &|j| j["textures"][0]["extensions"] = json!({"KHR_texture_basisu": {"source": 0}}));
        put("as_text.gltf", &|j| j["buffers"][0]["uri"] = "data:application/octet-stream;base64,AAAA".into());
        put("no_data.gltf", &|j| j["buffers"][0]["uri"] = "gone.bin".into());
        put("outside.gltf", &|j| j["buffers"][0]["uri"] = "../../../outside.bin".into());
        put("without_bytes.gltf", &|j| { j["buffers"][0].as_object_mut().unwrap().shift_remove("uri"); });
        fs::write(d.join("models/broken.glb"), b"not a model").unwrap();
        let cache = d.join(".forja/textures");
        fs::create_dir_all(&cache).unwrap();
        let mut press = Press::new(Card::Phone, &cache, BTreeMap::new());
        let files: BTreeMap<String, Entry> = app_files(&d).into_iter().filter(|f| is_model(f)).map(|m| { let e = Model::scan(&d, &m, &mut press).unwrap(); (m, e) }).collect();
        let fixed: Vec<&str> = files.iter().filter(|(_, e)| e.fixed).map(|(m, _)| &m[7..]).collect();
        assert_eq!(fixed, ["as_text.gltf", "broken.glb", "by_extension.gltf", "no_data.gltf", "outside.gltf", "packed.gltf", "without_bytes.gltf"]);
        assert!(groups(&files).contains(&vec!["models/by_extension.gltf", "models/good.gltf", "models/packed.gltf"]), "{:?}", groups(&files));
        let (swap, r) = prepare(&d, Card::Phone, &mut |_, _| {}).unwrap();
        assert!(swap.files.is_empty() && swap.extra.is_empty() && r.warnings.is_empty(), "{r:?}");
        let _ = fs::remove_dir_all(&d);
    }

    /// The images of models: color as sRGB, normal map as plain values, one file for the models of a folder that repeat
    /// them, and what has hard pixels as it was. The app gets them next to the models, and nothing else changes place.
    #[test]
    fn the_app_gets_the_ready_models_and_their_images() {
        if no_tool() { return; }
        let d = project("app");
        let images = [png(256, 256, soft), png(128, 128, |x, _| [100 + x as u8 / 4, 128, 250, 255]), png(128, 128, soft)];
        let textures = json!([{"source": 0, "sampler": 0}, {"source": 1}, {"source": 2, "sampler": 1}]);
        let materials = json!([{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}, "normalTexture": {"index": 1}}, {"pbrMetallicRoughness": {"baseColorTexture": {"index": 2}}}]);
        let (j, bin) = triangle(&images, materials, textures);
        fs::write(d.join("models/lamp.glb"), glb(&j, &bin)).unwrap();
        fs::write(d.join("models/lamp2.gltf"), in_file(&j, "lamp2.bin").to_string()).unwrap();
        fs::write(d.join("models/lamp2.bin"), &bin).unwrap();
        let app = d.join(".forja/android/app/src/main/assets");
        let put = || { let (swap, r) = prepare(&d, Card::Phone, &mut |_, _| {}).unwrap(); (crate::mobile::assets(&d, &app, &swap).unwrap(), r) };
        let (_, r) = put();
        assert_eq!((r.models, r.textures, r.encoded, r.skipped), (2, 2, 2, 2), "{r:?}");
        assert!(r.gpu_after * 16 < r.gpu_before && r.warnings.is_empty(), "two copies in RGBA, one in blocks: {r:?}");
        let (color, normal) = (image_name(&key(&images[0], How::Color), "l_c_"), image_name(&key(&images[1], How::Normal), "____"));
        let mut want = vec![color.clone(), normal.clone(), "lamp.glb".into(), "lamp2.bin".into(), "lamp2.gltf".into()];
        want.sort();
        assert_eq!(names(&app.join("models")), want);
        let kind = |f: &str| vk(&fs::read(app.join("models").join(f)).unwrap());
        assert_eq!((kind(&color), kind(&normal) % 2), (172, 1), "color: ASTC_8x8_SRGB_BLOCK, directions: plain values");
        for m in ["models/lamp.glb", "models/lamp2.gltf"] {
            let (geometry, inside) = pieces(&app, m);
            assert!(geometry == pieces(&d, m).0 && inside == images[2..], "{m}");
        }
        let (n, r) = put();
        assert_eq!((n.copied, r.encoded), (0, 0), "nothing changed, nothing copied");
        // Only the data of one model changed: the quick build sends that model.
        let before = crate::quick::packed(app.parent().unwrap());
        let mut moved = bin.clone();
        moved[0] = 7;
        fs::write(d.join("models/lamp2.bin"), &moved).unwrap();
        assert_eq!(put().1.encoded, 0, "its images are the same");
        let after = crate::quick::packed(app.parent().unwrap());
        let changed: Vec<&String> = after.iter().filter(|(k, v)| before.get(*k) != Some(v)).map(|(k, _)| k).collect();
        assert_eq!(changed, ["assets/models/lamp2.bin"]);
        // A model that leaves takes its images with it when nobody else has them.
        for f in ["lamp.glb", "lamp2.gltf", "lamp2.bin"] { fs::remove_file(d.join("models").join(f)).unwrap(); }
        put();
        assert!(!app.join("models").join(&color).exists());
        assert_eq!(names(&d.join(".forja/textures")), ["index.json", "lock"]);
        let _ = fs::remove_dir_all(&d);
    }

    /// The game for a computer: BC7, made here, with no tool to download. The phone's files stay in their own folder.
    #[test]
    fn a_computer_gets_bc7() {
        let d = project("computer");
        let images = [png(256, 128, soft), png(132, 68, |x, _| [100 + x as u8 / 4, 128, 250, 255])];
        let (j, bin) = triangle(&images, json!([{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}, "normalTexture": {"index": 1}}]), json!([{"source": 0}, {"source": 1}]));
        fs::write(d.join("models/lamp.glb"), glb(&j, &bin)).unwrap();
        // Cut-out leaves: the transparency is all or nothing, and nobody sees the difference of 1 in 255.
        fs::write(d.join("textures/leaf.png"), png(128, 128, |x, y| [40, 90 + y as u8 / 4, 30, if (x / 5 + y / 7) % 2 == 0 { 0 } else { 255 }])).unwrap();
        fs::write(d.join("textures/noise.png"), png(128, 128, noise)).unwrap();
        objects(&d, &["leaf", "noise"].map(|f| json!({"id": f, "components": {"mesh": {"shape": "box", "texture": format!("textures/{f}.png")}}})));
        let phone = d.join(".forja/textures/phone.ktx2");
        fs::create_dir_all(d.join(".forja/textures")).unwrap();
        fs::write(&phone, b"of the phone").unwrap();
        let app = d.join("build/pc/assets");
        let put = || { let (swap, r) = prepare(&d, Card::Computer, &mut |_, _| {}).unwrap(); (crate::mobile::assets(&d, &app, &swap).unwrap(), swap, r) };
        let (_, swap, r) = put();
        assert_eq!((r.format, r.models, r.textures, r.encoded, r.skipped), ("BC7", 1, 3, 3, 1), "{r:?}");
        assert!(r.gpu_after * 39 / 10 < r.gpu_before && r.warnings.is_empty(), "a quarter of the memory: {r:?}");
        let (color, normal) = (image_name(&key(&images[0], How::Color), "____"), image_name(&key(&images[1], How::Normal), "____"));
        let of = |f: &str| { let k = fs::read(app.join("models").join(f)).unwrap(); (vk(&k), u32::from_le_bytes(k[40..44].try_into().unwrap())) };
        assert_eq!((of(&color), of(&normal)), ((146, 9), (145, 8)), "BC7_SRGB_BLOCK and BC7_UNORM_BLOCK, with every level");
        let leaf = fs::read(&swap.files[&d.join("textures/leaf.png")]).unwrap();
        let full = &leaf[leaf.len() - 32 * 32 * 16..];
        let see = |x: usize, y: usize| bc7::decode(full[(y / 4 * 32 + x / 4) * 16..][..16].try_into().unwrap()).unwrap()[y % 4 * 4 + x % 4];
        for (x, y) in (0..128).flat_map(|y| (0..128).map(move |x| (x, y))) { assert!(see(x, y)[3].abs_diff(if (x / 5 + y / 7) % 2 == 0 { 0 } else { 255 }) <= 1, "{x} {y}: {}", see(x, y)[3]); }
        assert_eq!(put().2.encoded, 0, "second build reuses");
        assert!(phone.is_file() && d.join(".forja/textures/pc/index.json").is_file());
        let _ = fs::remove_dir_all(&d);
    }

    /// A Mac with Apple's chip reads the textures of phones: whoever makes them first, the other one finds them ready.
    #[test]
    fn a_mac_with_apples_chip_uses_the_textures_of_phones() {
        if no_tool() || !ready::APPLE { return; }
        let d = project("apple");
        fs::write(d.join("textures/wall.png"), png(128, 128, soft)).unwrap();
        objects(&d, &[json!({"id": "wall", "components": {"mesh": {"shape": "box", "texture": "textures/wall.png"}}})]);
        let made = |card| { let r = prepare(&d, card, &mut |_, _| {}).unwrap().1; (r.format, r.textures, r.encoded) };
        let list = || Ready::open(&d).map(|l| (l.folder, vk(&fs::read(d.join(l.folder).join(l.find(&d, "textures/wall.png").unwrap())).unwrap())));
        assert_eq!((made(Card::Phone), list()), (("ASTC", 1, 1), None), "only the app of the phone was asked for");
        assert_eq!(Card::here(), Card::Apple);
        assert_eq!((made(Card::here()), list()), (("ASTC", 1, 0), Some((ready::ASTC, 172))), "nothing to compress, and ASTC_8x8_SRGB_BLOCK");
        assert_eq!((made(Card::Phone), list()), (("ASTC", 1, 0), Some((ready::ASTC, 172))), "the next app does not take the list away");
        assert_eq!((made(Card::Computer), list()), (("BC7", 1, 1), Some((ready::FOLDER, 146))), "the last one made");
        assert_eq!((made(Card::here()), list()), (("ASTC", 1, 0), Some((ready::ASTC, 172))));
        let _ = fs::remove_dir_all(&d);
    }

    /// The games played from the project find the same files through the list: models that share their data go together,
    /// an image of a model by its content, and what the processor reads stays out.
    #[test]
    fn the_list_says_which_files_are_ready() {
        let d = project("list");
        let image = png(128, 128, soft);
        let (j, bin) = triangle(std::slice::from_ref(&image), json!([{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}}]), json!([{"source": 0, "sampler": 0}]));
        fs::write(d.join("models/both.bin"), &bin).unwrap();
        for m in ["a.gltf", "b.gltf"] { fs::write(d.join("models").join(m), in_file(&j, "both.bin").to_string()).unwrap(); }
        fs::write(d.join("models/plain.glb"), glb(&triangle(&[], json!([]), json!([])).0, &bin)).unwrap();
        for f in ["wall.png", "side.png"] { fs::write(d.join("textures").join(f), png(128, 64, soft)).unwrap(); }
        objects(&d, &[json!({"id": "wall", "components": {"mesh": {"shape": "box", "texture": "textures/wall.png"}}}), json!({"id": "window", "components": {"mesh": {"shape": "box", "texture": "textures/side.png"}}}),
            json!({"id": "shine", "components": {"reflection_probe": {"faces": vec!["textures/side.png"; 6]}}})]);
        let key = key(&image, How::Color);
        let file = |f: &str| Ready::open(&d).unwrap().find(&d, f).map(|n| fs::read(d.join(ready::FOLDER).join(n)).unwrap());
        let (swap, r) = prepare(&d, Card::Computer, &mut |_, _| {}).unwrap();
        assert_eq!((r.textures, r.models, r.skipped), (2, 2, 0), "{r:?}");
        for f in ["models/a.gltf", "models/b.gltf", "models/both.bin", "textures/wall.png"] { assert!(file(f) == fs::read(&swap.files[&d.join(f)]).ok() && file(f).is_some(), "{f}"); }
        assert!(file("models/plain.glb").is_none() && file("textures/side.png").is_none());
        let img = image_name(&key, "l_c_");
        assert_eq!(vk(&file(&format!("models/{img}")).unwrap()), 146);
        assert!(String::from_utf8(file("models/a.gltf").unwrap()).unwrap().contains(&img));
        assert_eq!(Ready::open(&d).unwrap().model_of(&format!("models/{img}")), Some("models/a.gltf"));
        // Somebody saves files while this runs: they go in as they are, and the next time they are ready again.
        let mut other = j.clone();
        other["materials"][0]["name"] = "blue".into();
        fs::write(d.join("models/a.gltf"), in_file(&other, "both.bin").to_string()).unwrap();
        let (swap, r) = prepare(&d, Card::Computer, &mut |k, _| if k == 0 {
            fs::write(d.join("models/b.gltf"), in_file(&other, "both.bin").to_string()).unwrap();
            fs::write(d.join("textures/wall.png"), png(64, 128, soft)).unwrap();
        }).unwrap();
        assert!(swap.files.is_empty() && swap.extra.is_empty() && r.skipped == 3, "{r:?}");
        for f in ["models/a.gltf", "models/b.gltf", "models/both.bin", "textures/wall.png"] { assert!(file(f).is_none(), "{f}"); }
        let (_, r) = prepare(&d, Card::Computer, &mut |_, _| {}).unwrap();
        assert_eq!((r.textures, r.models), (2, 2), "{r:?}");
        assert!(String::from_utf8(file("models/b.gltf").unwrap()).unwrap().contains("blue"));
        // Nothing to compress any more: the list says so.
        for f in ["models/a.gltf", "models/b.gltf", "models/both.bin", "models/plain.glb", "textures/wall.png"] { fs::remove_file(d.join(f)).unwrap(); }
        prepare(&d, Card::Computer, &mut |_, _| {}).unwrap();
        assert!(Ready::open(&d).is_some_and(|r| r.groups.is_empty() && r.images.is_empty()));
        assert_eq!(names(&d.join(ready::FOLDER)), ["index.json", "lock", "ready.json"]);
        let _ = fs::remove_dir_all(&d);
    }

    /// Models become compact, and the ones with many triangles get lighter versions: next to the images that leave, in a data
    /// file that two models share, and without touching the images when the project wants them as they are.
    #[test]
    fn models_become_compact_and_get_lighter_versions() {
        let d = project("compact");
        let (hill, data) = crate::geometry::tests::hill(32);
        // An image after the geometry, and old triangles that nothing uses any more.
        let (mut j, mut bin, paint) = (hill.clone(), data.clone(), png(128, 128, soft));
        for piece in [&paint, &vec![7; 6000]] {
            j["bufferViews"].as_array_mut().unwrap().push(json!({"buffer": 0, "byteOffset": bin.len(), "byteLength": piece.len()}));
            bin.extend_from_slice(piece);
            bin.resize(bin.len().next_multiple_of(4), 0);
        }
        j["buffers"][0]["byteLength"] = bin.len().into();
        j["images"] = json!([{"bufferView": 4, "mimeType": "image/png"}]);
        j["textures"] = json!([{"source": 0}]);
        j["materials"][0]["pbrMetallicRoughness"] = json!({"baseColorTexture": {"index": 0}});
        fs::write(d.join("models/hill.glb"), glb(&j, &bin)).unwrap();
        fs::write(d.join("models/both.bin"), &data).unwrap();
        for m in ["a.gltf", "b.gltf"] { fs::write(d.join("models").join(m), in_file(&hill, "both.bin").to_string()).unwrap(); }
        fs::write(d.join("models/one.glb"), { let (j, b) = triangle(&[], json!([]), json!([])); glb(&j, &b) }).unwrap();
        let of = |compress_textures, compress_models, auto_lod| BuildSettings { compress_textures, compress_models, auto_lod, ..BuildSettings::default() };
        let app = d.join("build/pc/assets");
        let put = |want: &BuildSettings, on: &mut dyn FnMut(usize, usize)| { let (swap, r) = super::prepare(&d, Card::Computer, want, on).unwrap(); crate::mobile::assets(&d, &app, &swap).unwrap(); r };
        // Triangles of the whole mesh and of each version, as the game reads them.
        let triangles = |m: &str| -> Vec<usize> {
            let mut data = Blocks::new();
            let m = Model::read(&app, m, &mut data).unwrap();
            for b in m.blocks.iter().enumerate() { assert_eq!(m.json["buffers"][b.0]["byteLength"], data[b.1.as_ref().unwrap()].len()); }
            crate::geometry::tests::triangles(&m.json, &|i| { let (b, r) = m.view(i)?; data[b].get(r) })
        };
        let r = put(&of(true, true, true), &mut |_, _| {});
        assert_eq!((r.compact, r.light, r.models, r.textures, r.skipped), (4, 3, 1, 1, 0), "{r:?}");
        assert!(r.line().contains("; 4 compact models (3 with lighter versions for far away)"), "{}", r.line());
        let light = triangles("models/hill.glb");
        assert!(light.len() >= 3 && light[0] == 2048 && light.windows(2).all(|w| w[1] * 10 <= w[0] * 7), "{light:?}");
        for m in ["models/hill.glb", "models/a.gltf", "models/b.gltf"] {
            assert_eq!(triangles(m), light, "{m}");
        }
        assert!(fs::metadata(app.join("models/both.bin")).unwrap().len() < data.len() as u64, "two models, and their lighter versions, in less than one took");
        assert!(pieces(&app, "models/hill.glb").1.is_empty(), "the image is a file of its own");
        assert_eq!(triangles("models/one.glb"), [1]);
        let r = put(&of(true, true, true), &mut |_, _| panic!("there is nothing to do"));
        assert_eq!((r.compact, r.light), (4, 3));
        // Compact, every object with all its triangles.
        let r = put(&of(true, true, false), &mut |_, _| {});
        assert_eq!((r.compact, r.light, triangles("models/hill.glb")), (4, 0, vec![2048]), "{r:?}");
        // Only the images.
        let r = put(&of(true, false, true), &mut |_, _| {});
        assert_eq!((r.compact, r.light, r.models), (0, 0, 1), "{r:?}");
        assert!(["models/hill.glb", "models/a.gltf"].iter().all(|m| triangles(m) == [2048]) && fs::read(app.join("models/both.bin")).unwrap() == data);
        assert!(pieces(&app, "models/hill.glb").0[..3] == pieces(&d, "models/hill.glb").0[..3], "places, normals and UVs are the same");
        assert!(chunks(&fs::read(app.join("models/hill.glb")).unwrap()).unwrap().1.len() < data.len() + 16, "the image and the old triangles are not there");
        // Only the geometry: the image goes back into the model, and what was ready waits.
        let r = put(&of(false, true, true), &mut |_, _| {});
        assert_eq!((r.compact, r.light, r.models, r.textures, r.skipped), (4, 3, 0, 0, 0), "{r:?}");
        assert!(r.line().starts_with("4 compact models (3 with lighter versions for far away), files "), "{}", r.line());
        assert_eq!((triangles("models/hill.glb"), pieces(&app, "models/hill.glb").1), (light, vec![paint]));
        let r = put(&of(true, true, true), &mut |_, _| {});
        assert_eq!((r.light, r.textures, r.encoded), (3, 1, 0), "{r:?}");
        let _ = fs::remove_dir_all(&d);
    }

    /// Another `forja` waits while the files are still to be copied; this one does not wait for itself.
    #[test]
    fn one_program_at_a_time_prepares_the_textures() {
        let d = project("lock");
        fs::write(d.join("textures/wall.png"), png(128, 64, soft)).unwrap();
        objects(&d, &[json!({"id": "wall", "components": {"mesh": {"shape": "box", "texture": "textures/wall.png"}}})]);
        let run = || prepare(&d, Card::Computer, &mut |_, n| assert!(n > 0, "nobody else is here")).unwrap().0;
        let (first, second) = (run(), run());
        let other = fs::File::create(d.join(ready::FOLDER).join("lock")).unwrap();
        drop(first);
        assert!(matches!(other.try_lock(), Err(fs::TryLockError::WouldBlock)));
        drop(second);
        // A program that another test opens at this moment has a copy of every open file for an instant, this one too.
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while let Err(e) = other.try_lock() {
            assert!(std::time::Instant::now() < end, "free again: {e}");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let _ = fs::remove_dir_all(&d);
    }

    /// An image in a file next to its model is compressed for what the model reads from it, at its own path. When a scene
    /// reads the same file in another way, it stays as it is.
    #[test]
    fn a_loose_image_of_a_model_goes_by_what_the_model_reads() {
        if no_tool() { return; }
        let d = project("loose");
        for f in ["paint.png", "my bumps.png"] { fs::write(d.join("models").join(f), png(128, 128, |x, _| [100 + x as u8 / 4, 128, 250, 255])).unwrap(); }
        let j = json!({"asset": {"version": "2.0"}, "images": [{"uri": "paint.png"}, {"uri": "my%20bumps.png"}], "textures": [{"source": 0}, {"source": 1}],
            "materials": [{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}, "normalTexture": {"index": 1}}]});
        fs::write(d.join("models/lamp.gltf"), j.to_string()).unwrap();
        let (swap, r) = prepare(&d, Card::Phone, &mut |_, _| {}).unwrap();
        assert_eq!((swap.files.len(), r.textures, r.models), (2, 2, 0), "the model stays, its images change: {r:?}");
        let kind = |f: &str| vk(&fs::read(&swap.files[&d.join("models").join(f)]).unwrap()) % 2;
        assert_eq!((kind("paint.png"), kind("my bumps.png")), (0, 1));
        objects(&d, &[json!({"id": "sign", "components": {"mesh": {"shape": "box", "texture": "models/my bumps.png"}}}), json!({"id": "wall", "components": {"mesh": {"shape": "box", "texture": "models/paint.png"}}}),
            json!({"id": "pixels", "components": {"mesh": {"shape": "box", "texture": "models/hard.png"}}})]);
        // The scene reads it as color, a model with hard pixels.
        fs::write(d.join("models/hard.png"), png(128, 128, soft)).unwrap();
        fs::write(d.join("models/retro.gltf"), json!({"asset": {"version": "2.0"}, "images": [{"uri": "hard.png"}], "samplers": [{"magFilter": 9728}], "textures": [{"source": 0, "sampler": 0}]}).to_string()).unwrap();
        let (swap, r) = prepare(&d, Card::Phone, &mut |_, _| {}).unwrap();
        assert_eq!((swap.files.len(), r.skipped), (1, 2), "{r:?}");
        assert!(swap.files.contains_key(&d.join("models/paint.png")));
        let _ = fs::remove_dir_all(&d);
    }

    /// Measures a real project: FORJA_PACK=<a copy of it> scripts/queue.sh cargo test -p forja_cli a_real_project -- --ignored --nocapture
    /// Writes the files of the app as they are, for a phone and for a computer into <copy>/.forja/measure/.
    #[test]
    #[ignore = "needs FORJA_PACK=<copy of a project>"]
    fn a_real_project() {
        let d = PathBuf::from(std::env::var_os("FORJA_PACK").expect("FORJA_PACK=<copy of a project>"));
        let app = d.join(".forja/measure");
        for (name, card) in [("as it is", None), ("phone", Some(Card::Phone)), ("computer", Some(Card::Computer))] {
            let want = ops::load_project(&d).unwrap().build;
            let swap = card.map(|c| { let (s, r) = super::prepare(&d, c, &want, &mut |k, n| eprintln!("{k} of {n}")).unwrap(); println!("{}\n{:?}", r.line(), r.warnings); s }).unwrap_or_default();
            crate::mobile::assets(&d, &app.join(name), &swap).unwrap();
            println!("{name}: {}", crate::mobile::folders_line(&app.join(name)));
        }
    }
}
