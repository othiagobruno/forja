//! File packs of the iPhone app that arrive after the install (docs/BUILD_PIPELINE.md "Extra packs"). Apple has no asset packs like the
//! ones of Play for every iPhone, so the app downloads them from an address of the game (`ios.packs_url`).
//!
//! Each fast_follow or on_demand pack leaves the app and becomes one file in `.forja/ios/packs`, for the person to put at that address.
//! ForjaPacks.json, in the app, has the name and the SHA-256 of each one, and templates/ios-services/ForjaPacks.swift only opens what
//! matches. The name has a piece of the hash: a pack that changed has another name, and the app that players still have keeps finding its own.
use crate::{mobile::{Feed, exec, size, sync_with}, textures::Swap};
use forja_core::{Project, native::{AssetPack, PackMode}};
use serde_json::{Value, json};
use std::{fs, path::{Path, PathBuf}, process::Command};

/// In the simulator the packs go inside the app, unless this says where they are: `FORJA_PACKS_URL=http://localhost:8000`.
pub const TRY: &str = "FORJA_PACKS_URL";
const INDEX: &str = "ForjaPacks.json";

/// The packs that this app downloads. None without `ios.packs_url`: everything goes inside.
fn later(p: &Project) -> Vec<&AssetPack> {
    if !crate::native::set(&p.ios.packs_url) { return vec![]; }
    p.android.asset_packs.iter().filter(|k| k.mode != PackMode::InstallTime).collect()
}
pub fn on(p: &Project) -> bool { !later(p).is_empty() }
/// The project as the simulator plays it.
pub fn in_simulator(p: &Project) -> Project {
    let mut p = p.clone();
    p.ios.packs_url = std::env::var(TRY).ok();
    p
}

/// Makes the files, takes their folders out of the app (an empty path in `swap`) and gives back the list that goes in it.
pub fn make(root: &Path, p: &Project, swap: &mut Swap, f: &mut Feed) -> Result<Option<Value>, String> {
    let (stage, out) = (root.join(".forja/ios-packs"), root.join(".forja/ios/packs"));
    let _ = fs::remove_dir_all(&out);
    let packs = later(p);
    if packs.is_empty() { let _ = fs::remove_dir_all(&stage); return Ok(None); }
    fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let (mut list, mut total) = (serde_json::Map::new(), 0);
    for k in &packs {
        let from = stage.join(&k.name);
        // Built again from zero: a folder that left the pack doesn't stay there.
        let _ = fs::remove_dir_all(&from);
        for d in k.folders.iter().map(|d| d.trim_end_matches('/')) { sync_with(&root.join(d), &from.join(d), true, swap)?; }
        let made = out.join(format!("{}.aar", k.name));
        // Without owners, dates and notes of this computer: the same files make the same pack, and nobody downloads it again.
        exec(Command::new("aa").args(["archive", "-a", "lzma", "-exclude-field", "uid,gid,mod,flg,mtm,btm,ctm,xat,acl", "-d"]).arg(&from).arg("-o").arg(&made), "make the file of a pack", f, (0.88, 0.88), "", 1)?;
        let hash = crate::store::play::sha256(&made)?;
        let name = format!("{}-{}.aar", k.name, &hash[..16]);
        fs::rename(&made, out.join(&name)).map_err(|e| format!("{name}: {e}"))?;
        let bytes = size(&out.join(&name));
        total += bytes;
        f.line(&format!("pack '{}': {:.1} MB to download, {:.1} MB on the phone", k.name, mb(bytes), mb(size(&from))));
        list.insert(k.name.clone(), json!({"file": name, "sha256": hash, "bytes": bytes, "follow": k.mode == PackMode::FastFollow}));
    }
    let _ = fs::remove_dir_all(&stage);
    for d in packs.iter().flat_map(|k| &k.folders) { swap.files.insert(root.join(d.trim_end_matches('/')), PathBuf::new()); }
    f.line(&format!("packs outside the app: {}, {:.1} MB in total, in {}", packs.len(), mb(total), out.display()));
    Ok(Some(json!({"url": p.ios.packs_url.as_deref().unwrap_or("").trim().trim_end_matches('/'), "packs": list})))
}
/// Puts the list in the app. What an earlier build left there leaves.
pub fn place(list: Option<&Value>, app: &Path) -> Result<(), String> {
    let to = app.join(INDEX);
    let _ = fs::remove_file(&to);
    let Some(list) = list else { return Ok(()) };
    fs::write(&to, list.to_string()).map_err(|e| format!("{}: {e}", to.display()))
}
/// What the build answers about them.
pub fn result(root: &Path, list: &Value) -> Value {
    let all = list["packs"].as_object();
    json!({"folder": root.join(".forja/ios/packs"), "files": all.map_or(0, |m| m.len()), "bytes": all.map_or(0, |m| m.values().filter_map(|x| x["bytes"].as_u64()).sum::<u64>()), "url": list["url"],
        "next": "Put the files of this folder at this address before the app goes to TestFlight or the App Store, and leave there the ones of the versions that players still have."})
}
fn mb(b: u64) -> f64 { b as f64 / 1_048_576.0 }

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    #[test]
    fn packs_leave_the_app_and_the_same_files_make_the_same_pack() {
        let root = std::env::temp_dir().join(format!("forja-iphone-packs-{}", std::process::id()));
        for (file, text) in [("models/a/a.glb", "one"), ("models/b/b.glb", "two"), ("models/c/c.glb", "three")] {
            fs::create_dir_all(root.join(file).parent().unwrap()).unwrap();
            fs::write(root.join(file), text).unwrap();
        }
        let mut p: Project = serde_json::from_value(json!({"name": "Game", "bundle_id": "com.studio.game", "start_scene": "main", "ios": {"packs_url": "https://files.studio.com/packs/"},
            "android": {"asset_packs": [{"name": "a", "folders": ["models/a"]}, {"name": "b", "folders": ["models/b/"], "mode": "on_demand"}, {"name": "c", "folders": ["models/c"], "mode": "fast_follow"}]}})).unwrap();
        let mut none = |_: Value| {};
        let mut f = Feed::new(&mut none);
        let mut swap = Swap::default();
        let one = make(&root, &p, &mut swap, &mut f).unwrap().unwrap();
        // The one that comes with the install stays in the app; the others leave it.
        assert_eq!(one["packs"].as_object().unwrap().keys().collect::<Vec<_>>(), ["b", "c"]);
        assert_eq!((&one["url"], &one["packs"]["b"]["follow"], &one["packs"]["c"]["follow"]), (&json!("https://files.studio.com/packs"), &json!(false), &json!(true)));
        assert!(swap.files.contains_key(&root.join("models/b")) && swap.files.contains_key(&root.join("models/c")) && !swap.files.contains_key(&root.join("models/a")));
        let file = root.join(".forja/ios/packs").join(one["packs"]["b"]["file"].as_str().unwrap());
        let to = root.join("open");
        fs::create_dir_all(&to).unwrap();
        assert!(Command::new("aa").args(["extract", "-i"]).arg(&file).arg("-d").arg(&to).status().unwrap().success());
        assert_eq!(fs::read_to_string(to.join("models/b/b.glb")).unwrap(), "two");
        // Saved again with another date: the same pack. Another content: another name.
        fs::write(root.join("models/b/b.glb"), "two").unwrap();
        fs::File::options().write(true).open(root.join("models/b/b.glb")).unwrap().set_modified(std::time::UNIX_EPOCH).unwrap();
        assert_eq!(make(&root, &p, &mut Swap::default(), &mut f).unwrap().unwrap(), one);
        fs::write(root.join("models/b/b.glb"), "new").unwrap();
        let two = make(&root, &p, &mut Swap::default(), &mut f).unwrap().unwrap();
        assert!(two["packs"]["b"]["file"] != one["packs"]["b"]["file"] && two["packs"]["c"] == one["packs"]["c"]);
        // Without an address, everything goes inside the app.
        p.ios.packs_url = None;
        assert!(!on(&p) && make(&root, &p, &mut Swap::default(), &mut f).unwrap().is_none() && !root.join(".forja/ios/packs").exists());
        fs::remove_dir_all(&root).unwrap();
    }
}
