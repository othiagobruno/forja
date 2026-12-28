//! The engine ready, from a Forja release (docs/BUILD_PIPELINE.md, section 9.1). The player inside a phone app does not
//! depend on the game, so each release brings it compiled. With FORJA_PREBUILT=<folder>, `forja build` puts that player in the
//! app and **never compiles**: when one is missing or does not match, the build stops at the start and says why.
//! Without FORJA_PREBUILT nothing here runs: whoever works on Forja compiles it from the source, as always.
//!
//! `<folder>/<rust target>/` has the player and `prebuilt.json`, which says what it goes with: the program `forja`, the
//! source of the engine (the templates come from there) and the iPhone SDK. `forja prebuilt --make` writes it (scripts/prebuilt.sh).
use crate::mobile::{self, Feed, Target};
use forja_core::{Project, native::Abi, ops};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{fs, io::Read, path::{Path, PathBuf}, process::Command};

/// The player inside an Android app.
pub(crate) const ANDROID_LIB: &str = "libforja_player.so";
const IPHONE_BIN: &str = "forja_player";
const CARD: &str = "prebuilt.json";
const FIX: &str = "Use a Forja release that has the engine ready: write its version in FORJA_REF and run scripts/prebuilt.sh ci again (docs/BUILD_PIPELINE.md, section 9.1)";
/// The engine: what the player is compiled from ([`Shelf::keep`] checks it against the list the compiler writes) and what
/// the build of an app reads.
const FOLDERS: [&str; 6] = ["crates/forja_core", "crates/forja_runtime", "crates/forja_player", "third_party", "templates", "assets"];
const FILES: [&str; 4] = ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo/config.toml"];
/// Never compiled into the player.
const NOT_COMPILED: [&str; 4] = ["target", "tests", "benches", "examples"];

/// A player of a store app. A release brings one for each phone system, made for the oldest system that Forja accepts, so it
/// serves every game.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Player { Android, Iphone }
impl Player {
    fn target(self) -> &'static str { match self { Player::Android => Abi::Arm64V8a.rust_target(), Player::Iphone => "aarch64-apple-ios" } }
    fn file(self) -> &'static str { match self { Player::Android => ANDROID_LIB, Player::Iphone => IPHONE_BIN } }
    fn label(self) -> &'static str { match self { Player::Android => "Ready engine for Android (arm64)", Player::Iphone => "Ready engine for iPhone" } }
    /// The oldest system the player opens on, of the options of a new game.
    fn oldest(self, p: &Project) -> String { match self { Player::Android => p.android.min_sdk.to_string(), Player::Iphone => p.ios.min_ios.clone() } }
    fn of(t: Target) -> Option<Player> { match t { Target::AndroidRelease => Some(Player::Android), Target::IosRelease => Some(Player::Iphone), _ => None } }
}

#[derive(Serialize, Deserialize)]
struct Card {
    file: String,
    sha256: String,
    /// SHA-256 of the program `forja` that goes with it.
    program: String,
    /// SHA-256 of the source of the engine ([`source`]).
    engine: String,
    /// Android API or iOS version.
    oldest_system: String,
    /// Only iPhone: the App Store compares it with the one of the Info.plist, which comes from the Xcode of the build.
    sdk: String,
    /// What compiled it, only to read in the log.
    made_with: String,
}

/// The folder of FORJA_PREBUILT, and the engine and the program that this build uses.
pub(crate) struct Shelf { folder: PathBuf, engine: PathBuf, program: PathBuf, sdk: String }
impl Shelf {
    pub(crate) fn from_env() -> Option<Shelf> {
        let folder = std::env::var_os("FORJA_PREBUILT").filter(|f| !f.is_empty())?;
        let sdk = |what: &str| out(Command::new("xcrun").args(["--sdk", "iphoneos", what])).unwrap_or_default();
        Some(Shelf { folder: folder.into(), engine: mobile::engine_dir(), program: std::env::current_exe().unwrap_or_default(),
            sdk: format!("{} ({})", sdk("--show-sdk-version"), sdk("--show-sdk-build-version")) })
    }

    /// The ready file, checked. `Err` = why it cannot be used.
    fn find(&self, player: Player, p: &Project) -> Result<(PathBuf, Card), String> {
        let dir = self.folder.join(player.target());
        let text = fs::read(dir.join(CARD)).map_err(|_| format!("there is none in {}", dir.display()))?;
        let card: Card = serde_json::from_slice(&text).map_err(|e| format!("{}: {e}", dir.join(CARD).display()))?;
        if card.program != sha256(&self.program)? { return Err("it is from another version of the program forja".into()); }
        if card.engine != source(&self.engine)? { return Err(format!("it is from another version of the engine than the one in {}", self.engine.display())); }
        if player == Player::Iphone && card.sdk != self.sdk { return Err(format!("it was made with the iPhone SDK {}, and the Xcode of this computer has {}. The App Store wants the same one", card.sdk, self.sdk)); }
        if version(&player.oldest(p)) < version(&card.oldest_system) { return Err(format!("it opens from version {} of the system, and the game asks for {}", card.oldest_system, player.oldest(p))); }
        let file = dir.join(player.file());
        if card.file != player.file() || sha256(&file)? != card.sha256 { return Err("the file changed after it was made (a download cut in half?)".into()); }
        Ok((file, card))
    }

    /// Keeps a player that was just compiled. `listed`: the files the compiler says it read (Cargo's .d file). One that is
    /// not part of [`source`] could change without anyone noticing, so then it stops.
    fn keep(&self, player: Player, oldest: &str, made: &Path, listed: &Path) -> Result<(), String> {
        let known = sources(&self.engine)?;
        let engine = self.engine.canonicalize().map_err(|e| e.to_string())?;
        let used = listed_files(&fs::read_to_string(listed).map_err(|e| format!("{}: {e}", listed.display()))?);
        if used.is_empty() { return Err(format!("{} lists no source", listed.display())); }
        for f in used {
            let f = f.canonicalize().map_err(|e| format!("{}: {e}", f.display()))?;
            let rel = f.strip_prefix(&engine).map(|r| r.to_string_lossy().to_string()).unwrap_or_else(|_| f.display().to_string());
            if known.binary_search(&rel).is_err() { return Err(format!("the player also uses {rel}. Add its folder to the list in crates/forja_cli/src/prebuilt.rs")); }
        }
        let dir = self.folder.join(player.target());
        let file = dir.join(player.file());
        if file != made { fs::create_dir_all(&dir).and_then(|_| fs::copy(made, &file)).map_err(|e| format!("{}: {e}", file.display()))?; }
        let card = Card { file: player.file().into(), sha256: sha256(&file)?, program: sha256(&self.program)?, engine: source(&self.engine)?, oldest_system: oldest.into(),
            sdk: if player == Player::Iphone { self.sdk.clone() } else { String::new() }, made_with: made_with(&self.engine, player) };
        fs::write(dir.join(CARD), serde_json::to_string_pretty(&card).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
    }

    /// What stops the build of this app with the engine ready. Empty = nothing.
    fn problems(&self, t: Target, p: &Project) -> Vec<Value> {
        let issue = |label: &str, detail: String, fix: &str| json!({"id": "ready_engine", "label": label, "detail": detail, "fix": fix});
        let Some(player) = Player::of(t) else {
            return vec![issue("Ready engine", "a release has the engine ready only for the store apps, and with FORJA_PREBUILT Forja never compiles it".into(), "Use android_release or ios_release, or take FORJA_PREBUILT away to compile the engine from the source")];
        };
        let other: Vec<&str> = p.android.abis.iter().filter(|a| **a != Abi::Arm64V8a).map(|a| a.android()).collect();
        if player == Player::Android && !other.is_empty() {
            return vec![issue(player.label(), format!("the game asks for {}, and a release has only arm64-v8a", other.join(", ")), "In forja.json, leave only arm64_v8a in android.abis")];
        }
        self.find(player, p).err().map(|e| issue(player.label(), e, FIX)).into_iter().collect()
    }
}

/// With FORJA_PREBUILT: what stops this build. Without it: nothing.
pub(crate) fn problems(t: Target, p: &Project) -> Vec<Value> { Shelf::from_env().map(|s| s.problems(t, p)).unwrap_or_default() }
/// The engine comes ready: nothing on this computer compiles it.
pub(crate) fn on() -> bool { std::env::var_os("FORJA_PREBUILT").is_some_and(|f| !f.is_empty()) }
/// What the build panel says in the compile step.
pub(crate) fn label(compiling: &'static str) -> &'static str { if on() { "Putting the ready engine in the app" } else { compiling } }

/// Puts the ready player at `to`.
pub(crate) fn place(player: Player, p: &Project, to: &Path, f: &mut Feed) -> Result<(), String> { place_from(&Shelf::from_env().ok_or("FORJA_PREBUILT is not set")?, player, p, to, f) }
fn place_from(shelf: &Shelf, player: Player, p: &Project, to: &Path, f: &mut Feed) -> Result<(), String> {
    let (file, card) = shelf.find(player, p).map_err(|e| format!("{}: {e}. {FIX}", player.label()))?;
    if let Some(d) = to.parent() { fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    fs::copy(&file, to).map_err(|e| format!("{}: {e}", file.display()))?;
    #[cfg(unix)]
    fs::set_permissions(to, std::os::unix::fs::PermissionsExt::from_mode(0o755)).map_err(|e| e.to_string())?;
    f.line(&format!("engine ready, not compiled: {} ({})", player.target(), card.made_with));
    Ok(())
}

/// What `forja doctor` misses, without the tools that only compile the engine when it comes ready.
pub(crate) fn still_missing(missing: &Value, ready: bool) -> Vec<Value> {
    let only_compiles = |c: &Value| matches!(c["id"].as_str(), Some("rust" | "rust_android" | "rust_ios" | "cargo_ndk" | "android_ndk"));
    missing.as_array().into_iter().flatten().filter(|c| !(ready && only_compiles(c))).cloned().collect()
}

/// `forja prebuilt`: checks the ready engine for the app of this project. With `make`, compiles it into the folder instead,
/// with the options of a new game (only for a Forja release). `players`: other machines already compiled them, and each one is
/// in `<folder>/<rust target>/release`, as `scripts/prebuilt.sh player` leaves it.
pub fn command(root: &Path, targets: &[Target], make: bool, players: Option<&Path>) -> Result<Value, String> {
    let shelf = Shelf::from_env().ok_or("FORJA_PREBUILT is not set. Set it to the folder of the ready engine")?;
    let new: Project = serde_json::from_value(json!({"name": "Game", "bundle_id": "com.studio.game", "start_scene": "main"})).map_err(|e| e.to_string())?;
    if make {
        for t in targets {
            let player = Player::of(*t).ok_or_else(|| format!("{t:?} does not come ready in a release. Use android_release or ios_release"))?;
            if let Some(d) = players {
                let made = d.join(player.target()).join("release").join(player.file());
                shelf.keep(player, &player.oldest(&new), &made, &made.with_extension("d"))?;
                continue;
            }
            let to = shelf.folder.join(player.target()).join(player.file());
            let mut log = |v: Value| if let Some(l) = v["line"].as_str() { eprintln!("{l}") };
            let mut f = Feed::new(&mut log);
            let listed = match player {
                Player::Android => mobile::compile_android(Abi::Arm64V8a, new.android.min_sdk, false, &to, &mut f, (0.0, 1.0))?,
                Player::Iphone => mobile::compile_iphone(&new.ios.min_ios, &to, &mut f)?,
            };
            shelf.keep(player, &player.oldest(&new), &to, &listed)?;
        }
    }
    let p = if make { new } else { ops::load_project(root)? };
    let issues: Vec<Value> = targets.iter().flat_map(|t| shelf.problems(*t, &p)).collect();
    Ok(json!({"ok": issues.is_empty(), "folder": shelf.folder, "issues": issues}))
}

/// "26.0" and "26" are the same.
fn version(v: &str) -> Vec<u32> {
    let mut n: Vec<u32> = v.split('.').map(|x| x.trim().parse().unwrap_or(0)).collect();
    while n.last() == Some(&0) { n.pop(); }
    n
}
/// The SHA-256 of the engine: the name and the content of each file.
fn source(engine: &Path) -> Result<String, String> {
    let mut c = ring::digest::Context::new(&ring::digest::SHA256);
    for f in sources(engine)? {
        let b = fs::read(engine.join(&f)).map_err(|e| format!("{f}: {e}"))?;
        c.update(format!("{f}\0{}\0", b.len()).as_bytes());
        c.update(&b);
    }
    Ok(hex(c.finish()))
}
/// The files of the engine, in order, with `/`.
fn sources(engine: &Path) -> Result<Vec<String>, String> {
    fn walk(dir: &Path, rel: &str, out: &mut Vec<String>) -> Result<(), String> {
        for e in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let e = e.map_err(|e| e.to_string())?;
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') { continue; }
            let (p, r) = (e.path(), format!("{rel}/{name}"));
            if !p.is_dir() { out.push(r) } else if !NOT_COMPILED.contains(&name.as_str()) || rel.ends_with("/src") || rel.contains("/src/") { walk(&p, &r, out)?; }
        }
        Ok(())
    }
    let mut v: Vec<String> = FILES.iter().filter(|f| engine.join(f).is_file()).map(|f| f.to_string()).collect();
    for d in FOLDERS { walk(&engine.join(d), d, &mut v)?; }
    v.sort();
    Ok(v)
}
/// The sources in a Cargo .d file: `made: a b c`, with `\ ` for a space inside a name.
fn listed_files(text: &str) -> Vec<PathBuf> {
    text.lines().filter_map(|l| l.split_once(": ")).flat_map(|(_, all)| {
        all.replace("\\ ", "\0").split_whitespace().map(|f| PathBuf::from(f.replace('\0', " "))).collect::<Vec<_>>()
    }).collect()
}
fn out(c: &mut Command) -> Option<String> { c.output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|s| !s.is_empty()) }
fn made_with(engine: &Path, player: Player) -> String {
    let mut v = vec![];
    if let Some(c) = out(Command::new("git").args(["rev-parse", "--short", "HEAD"]).current_dir(engine)) { v.push(format!("commit {c}")); }
    if let Some(r) = out(Command::new("rustc").arg("--version").current_dir(engine)) { v.push(r); }
    if player == Player::Android && let Some(n) = mobile::android_ndk(&mobile::android_sdk()) { v.push(format!("NDK {}", n.file_name().unwrap_or_default().to_string_lossy())); }
    v.join(", ")
}
fn hex(d: ring::digest::Digest) -> String { d.as_ref().iter().map(|b| format!("{b:02x}")).collect() }
fn sha256(p: &Path) -> Result<String, String> {
    let mut f = fs::File::open(p).map_err(|e| format!("{}: {e}", p.display()))?;
    let (mut c, mut b) = (ring::digest::Context::new(&ring::digest::SHA256), vec![0u8; 1 << 20]);
    loop {
        match f.read(&mut b).map_err(|e| format!("{}: {e}", p.display()))? { 0 => return Ok(hex(c.finish())), n => c.update(&b[..n]) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small engine with one file of each kind, a program, and the folder with both players that go with them.
    fn release(test: &str) -> Shelf {
        let d = std::env::temp_dir().join(format!("forja-prebuilt-test-{}-{test}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let e = d.join("my engine");
        for f in ["crates/forja_core/src/lib.rs", "crates/forja_core/tests/t.rs", "crates/forja_runtime/src/lib.rs", "crates/forja_player/src/lib.rs", "crates/forja_cli/src/main.rs",
            "third_party/bevy_ecs/src/lib.rs", "templates/android/build.gradle", "assets/icon.png", "docs/a.md", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo/config.toml"] {
            fs::create_dir_all(e.join(f).parent().unwrap()).unwrap();
            fs::write(e.join(f), f).unwrap();
        }
        fs::write(d.join("forja"), "program").unwrap();
        fs::write(d.join("made"), "player").unwrap();
        let s = Shelf { folder: d.join("ready"), engine: e, program: d.join("forja"), sdk: "26.5 (23F70)".into() };
        for (p, oldest) in [(Player::Android, "26"), (Player::Iphone, "15.0")] { s.keep(p, oldest, &d.join("made"), &list(&s, &["crates/forja_core/src/lib.rs", "third_party/bevy_ecs/src/../src/lib.rs"])).unwrap(); }
        s
    }
    /// The .d file of Cargo, with these sources.
    fn list(s: &Shelf, read: &[&str]) -> PathBuf {
        let d = s.engine.parent().unwrap().join("player.d");
        let read: Vec<String> = read.iter().map(|f| s.engine.join(f).display().to_string().replace(' ', "\\ ")).collect();
        fs::write(&d, format!("/out/player: {}\n", read.join(" "))).unwrap();
        d
    }
    fn end(s: &Shelf) { let _ = fs::remove_dir_all(s.engine.parent().unwrap()); }
    fn game(more: Value) -> Project {
        let mut v = json!({"name": "T", "bundle_id": "com.t.t", "start_scene": "main"});
        v.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        serde_json::from_value(v).unwrap()
    }
    /// What stops the build, or "" when nothing does.
    fn stops(s: &Shelf, t: Target, p: &Project) -> String { s.problems(t, p).iter().map(|i| format!("{}: {}\n{}", i["label"].as_str().unwrap(), i["detail"].as_str().unwrap(), i["fix"].as_str().unwrap())).collect() }

    #[test]
    fn the_release_serves_every_game_and_goes_into_the_app() {
        let s = release("serves");
        for more in [json!({}), json!({"android": {"min_sdk": 30}, "ios": {"min_ios": "17.0"}})] {
            for t in [Target::AndroidRelease, Target::IosRelease] { assert_eq!(stops(&s, t, &game(more.clone())), ""); }
        }
        let (mut log, to) = (String::new(), s.engine.parent().unwrap().join("app/lib/player"));
        let mut on = |v: Value| if let Some(l) = v["line"].as_str() { log += l; };
        place_from(&s, Player::Android, &game(json!({})), &to, &mut Feed::new(&mut on)).unwrap();
        assert!(fs::read_to_string(&to).unwrap() == "player" && log.contains("engine ready, not compiled: aarch64-linux-android"), "{log}");
        // What is not in the app does not matter.
        for f in ["docs/a.md", "crates/forja_core/tests/t.rs"] { fs::write(s.engine.join(f), "changed").unwrap(); }
        assert_eq!(stops(&s, Target::AndroidRelease, &game(json!({}))), "");
        end(&s);
    }

    #[test]
    fn missing_or_of_another_version_stops() {
        let s = release("stops");
        let (g, t) = (game(json!({})), Target::AndroidRelease);
        for f in ["crates/forja_core/src/lib.rs", "crates/forja_runtime/src/lib.rs", "crates/forja_player/src/lib.rs", "third_party/bevy_ecs/src/lib.rs", "templates/android/build.gradle", "Cargo.lock"] {
            let before = fs::read(s.engine.join(f)).unwrap();
            fs::write(s.engine.join(f), "changed").unwrap();
            assert!(stops(&s, t, &g).contains("another version of the engine"), "{f}");
            fs::write(s.engine.join(f), before).unwrap();
        }
        fs::write(&s.program, "another").unwrap();
        assert!(stops(&s, t, &g).contains("another version of the program forja"));
        fs::write(&s.program, "program").unwrap();
        assert_eq!(stops(&s, t, &g), "", "all as it was");
        // Another Xcode only matters for the iPhone.
        let other = Shelf { folder: s.folder.clone(), engine: s.engine.clone(), program: s.program.clone(), sdk: "27.3 (24C60)".into() };
        let m = stops(&other, Target::IosRelease, &g);
        assert!(m.contains("26.5 (23F70)") && m.contains("27.3 (24C60)") && stops(&other, t, &g).is_empty(), "{m}");
        fs::write(s.folder.join("aarch64-linux-android").join(ANDROID_LIB), "play").unwrap();
        assert!(stops(&s, t, &g).contains("changed after it was made"));
        fs::remove_dir_all(s.folder.join("aarch64-linux-android")).unwrap();
        let m = stops(&s, t, &g);
        assert!(m.contains("Ready engine for Android (arm64): there is none in") && m.contains("FORJA_REF"), "{m}");
        assert!(place_from(&s, Player::Android, &g, &s.folder.join("x"), &mut Feed::new(&mut |_| {})).is_err());
        end(&s);
    }

    #[test]
    fn what_a_release_does_not_have_stops() {
        let s = release("other");
        let m = stops(&s, Target::AndroidRelease, &game(json!({"android": {"abis": ["arm64_v8a", "x86_64"]}})));
        assert!(m.contains("x86_64") && m.contains("android.abis"), "{m}");
        for t in [Target::Android, Target::IosSimulator, Target::Mac, Target::Web] { assert!(stops(&s, t, &game(json!({}))).contains("only for the store apps"), "{t:?}"); }
        end(&s);
    }

    #[test]
    fn a_source_out_of_the_list_is_not_kept() {
        let s = release("list");
        let made = s.engine.parent().unwrap().join("made");
        let e = s.keep(Player::Android, "26", &made, &list(&s, &["crates/forja_core/src/lib.rs", "docs/a.md"])).unwrap_err();
        assert!(e.contains("docs/a.md"), "{e}");
        end(&s);
    }

    #[test]
    fn a_ready_engine_needs_no_compiler_but_still_the_rest() {
        let missing = json!([{"id": "rust"}, {"id": "cargo_ndk"}, {"id": "android_ndk"}, {"id": "java"}]);
        assert_eq!(still_missing(&missing, true), [json!({"id": "java"})]);
        assert_eq!(still_missing(&missing, false).len(), 4);
    }

    #[test]
    fn versions() {
        assert!(version("26") == version("26.0") && version("15.0") < version("15.1") && version("9") < version("15.0"));
    }

    /// The real engine: the list finds the files that every player has.
    #[test]
    fn the_real_engine_has_its_sources() {
        let v = sources(&mobile::engine_dir()).unwrap();
        for f in ["Cargo.lock", "crates/forja_player/build.rs", "crates/forja_runtime/assets/Nunito.ttf", "third_party/rhai/src/lib.rs", "templates/android/app/build.gradle"] { assert!(v.binary_search(&f.to_string()).is_ok(), "{f}"); }
        assert!(!v.iter().any(|f| f.starts_with("crates/forja_runtime/tests/") || f.starts_with("crates/forja_cli/")));
    }
}
