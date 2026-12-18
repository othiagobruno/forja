//! S4 store screenshots made by playing, end to end: `forja capture` on a copy of `test_scenes/store_media`, with a
//! shorter bot plan (2 shots, 2 languages, one Apple and one Play size, the feature graphic, no preview video).
//! Checks the sizes the stores ask for, no alpha, the caption in each language and that only `store/` gets files.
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
fn capture_makes_store_sizes_with_no_alpha_and_a_caption_per_language() {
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
    for d in ["store/screenshots", "store/preview", ".forja"] { let _ = std::fs::remove_dir_all(dir.join(d)); }
    let mut before = vec![];
    files(&dir, &dir, &mut before);
    // Shorter plan: the bot plays 300 frames; shot 1 has a caption, shot 2 has none.
    let cf = dir.join("store/capture.json");
    let mut cap: Value = serde_json::from_str(&std::fs::read_to_string(&cf).unwrap()).unwrap();
    cap["plan"]["frames"] = 300.into();
    cap["shots"] = serde_json::json!([{"frame": 90, "caption": "loja.correr"}, {"frame": 240}]);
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

    // The caption comes from the language catalog: the top band differs between pt-BR and en-US on shot 1,
    // and shot 2 (no caption) has no frame: the game fills the screen, with no empty band.
    let band = |lang: &str, n: &str| {
        let i = image::open(dir.join(format!("store/screenshots/google/phone/{lang}/{n}.png"))).unwrap().to_rgb8();
        let h = i.height() / 6;
        image::imageops::crop_imm(&i, 0, 0, i.width(), h).to_image().into_raw()
    };
    assert_ne!(band("pt-BR", "01"), band("en-US", "01"), "the caption did not change with the language");
    let bg = { let c = cap["frame"]["background"].as_str().unwrap_or("#101418").trim_start_matches('#').to_owned();
        [0, 2, 4].map(|i| u8::from_str_radix(&c[i..i + 2], 16).unwrap()) };
    for lang in ["pt-BR", "en-US"] {
        let i = image::open(dir.join(format!("store/screenshots/google/phone/{lang}/02.png"))).unwrap().to_rgb8();
        for (x, y) in [(2, 2), (i.width() / 2, 2), (2, i.height() - 3)] {
            assert_ne!(i.get_pixel(x, y).0, bg, "{lang} 02 at {x},{y}: a shot with no caption should have no frame");
        }
    }

    // Only store/ (and the .forja cache) get new files.
    let mut after = vec![];
    files(&dir, &dir, &mut after);
    let stray: Vec<&String> = after.iter().filter(|f| !before.contains(f) && !f.starts_with("store/") && !f.starts_with(".forja/") && f.as_str() != "store/capture.json").collect();
    assert!(stray.is_empty(), "files outside store/: {stray:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
