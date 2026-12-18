//! S4 store screenshots made by playing, end to end: `forja capture` on a copy of `test_scenes/store_media`, with a
//! shorter bot plan (2 shots, 2 languages, one Apple and one Play size, the feature graphic, no preview video).
//! Checks the sizes the stores ask for, no alpha, that each language is played and that only `store/captures/` (and the
//! preview folder) get files: the final store images in `store/screenshots/` are made by the user's AI, never by capture.
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().map(Result::unwrap) {
        let (s, d) = (e.path(), to.join(e.file_name()));
        if e.file_type().unwrap().is_dir() { copy(&s, &d) } else { std::fs::copy(&s, &d).unwrap(); }
    }
}

fn files(root: &Path, dir: &Path, out: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).unwrap().map(Result::unwrap) {
        let p = e.path();
        if p.is_dir() { files(root, &p, out) } else { out.push(p.strip_prefix(root).unwrap().to_string_lossy().into_owned()); }
    }
}

#[test]
fn capture_makes_raw_store_sizes_with_no_alpha_per_language() {
    // `forja capture` runs the game with forja_player, next to the forja binary. scripts/check.sh builds it first;
    // a bare `cargo test` may not have it, so say so and skip instead of failing.
    let player = Path::new(env!("CARGO_BIN_EXE_forja")).with_file_name(format!("forja_player{}", std::env::consts::EXE_SUFFIX));
    if std::env::var_os("FORJA_PLAYER").is_none() && !player.is_file() {
        eprintln!("skipped: {} is missing. Run: cargo build -p forja_player (scripts/check.sh does it)", player.display());
        return;
    }
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/store_media");
    let dir: PathBuf = std::env::temp_dir().join(format!("forja-prova-capture-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    copy(&src, &dir);
    for d in ["store/captures", "store/screenshots", "store/preview", ".forja"] { let _ = std::fs::remove_dir_all(dir.join(d)); }
    // An image the AI already made: capturing again must not touch it.
    let mine = dir.join("store/screenshots/google/phone/pt-BR/01.png");
    std::fs::create_dir_all(mine.parent().unwrap()).unwrap();
    image::RgbImage::from_pixel(1080, 1920, image::Rgb([1, 2, 3])).save(&mine).unwrap();
    let mine_bytes = std::fs::read(&mine).unwrap();
    let mut before = vec![];
    files(&dir, &dir, &mut before);
    // Shorter plan: the bot plays 300 frames, 2 shots.
    let cf = dir.join("store/capture.json");
    let mut cap: Value = serde_json::from_str(&std::fs::read_to_string(&cf).unwrap()).unwrap();
    cap["plan"]["frames"] = 300.into();
    cap["shots"] = serde_json::json!([{"frame": 90}, {"frame": 240}]);
    cap["feature_graphic"] = 200.into();
    std::fs::write(&cf, serde_json::to_string_pretty(&cap).unwrap()).unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_forja")).arg("-p").arg(&dir)
        .args(["capture", "--devices", "iphone_6_3,phone,feature_graphic", "--languages", "pt-BR,en-US", "--no-preview"])
        .output().unwrap();
    let r: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|_| panic!("{}\n{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)));
    assert_eq!(r["ok"], true, "{r:#}");

    let want = [("apple/iphone_6_3", (1206, 2622)), ("google/phone", (1080, 1920))];
    let mut made = 0;
    for f in r["files"].as_array().unwrap() {
        let path = dir.join(f["file"].as_str().unwrap());
        let img = image::open(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
        assert!(!img.color().has_alpha(), "{path:?} has alpha");
        let size = (img.width(), img.height());
        assert_eq!(serde_json::json!([size.0, size.1]), f["size"], "{path:?}");
        let file = f["file"].as_str().unwrap();
        if file.contains("feature_graphic") { assert_eq!(size, (1024, 500), "{file}"); }
        else { assert_eq!(Some(size), want.iter().find(|(k, _)| file.contains(k)).map(|w| w.1), "{file}"); }
        made += 1;
    }
    // 2 shots x 2 languages x 2 sizes, plus the feature graphic in each language.
    assert_eq!(made, 2 * 2 * 2 + 2, "{r:#}");

    // Raw screens, made in each language: the in-game title (languages/<code>.json) differs between pt-BR and en-US,
    // and there is no frame (no flat background band on top).
    let top = |lang: &str| {
        let i = image::open(dir.join(format!("store/captures/google/phone/{lang}/01.png"))).unwrap().to_rgb8();
        image::imageops::crop_imm(&i, 0, 0, i.width(), i.height() / 6).to_image()
    };
    let (pt, en) = (top("pt-BR"), top("en-US"));
    assert_ne!(pt.as_raw(), en.as_raw(), "the game did not play in each language");
    for img in [&pt, &en] { assert!(img.pixels().any(|p| p != img.get_pixel(0, 0)), "a flat band on top: capture should draw no frame"); }
    assert_eq!(std::fs::read(&mine).unwrap(), mine_bytes, "capture changed an image of store/screenshots/");
    assert!(r["files"].as_array().unwrap().iter().all(|f| f["file"].as_str().unwrap().starts_with("store/captures/")), "{r:#}");

    // Only store/ (and the .forja cache) get new files.
    let mut after = vec![];
    files(&dir, &dir, &mut after);
    let stray: Vec<&String> = after.iter().filter(|f| !before.contains(f) && !f.starts_with("store/") && !f.starts_with(".forja/") && f.as_str() != "store/capture.json").collect();
    assert!(stray.is_empty(), "files outside store/: {stray:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
