//! The engine ready on CI (scripts/prebuilt.sh, `forja prebuilt` and `forja build`): a release packs the engine, and a game's
//! pipeline takes it from there without Rust, or stops at the start. The repository, the script, the download and `forja` are
//! real. GitHub is a small server here, and `cargo` only leaves the files that Cargo would.
#![cfg(all(target_os = "macos", target_arch = "aarch64"))]
use std::{collections::HashMap, fs, io::{BufRead, BufReader, Write}, net::TcpListener, os::unix::fs::PermissionsExt, path::{Path, PathBuf}, process::Command, sync::{Arc, Mutex}};

/// Cargo of the computer that makes the release. It writes down each call.
const CARGO: &str = r#"#!/bin/sh
echo "$IPHONEOS_DEPLOYMENT_TARGET $*" >> "$HOME/calls"
case "$*" in
ndk*) o="$CARGO_TARGET_DIR/aarch64-linux-android/release"; f=libforja_player.so; d=libforja_player.d ;;
*aarch64-apple-ios*) o="$CARGO_TARGET_DIR/aarch64-apple-ios/release"; f=forja_player; d=forja_player.d ;;
*) exit 1 ;;
esac
mkdir -p "$o"; echo "player $f" > "$o/$f"; echo "$o/$f: $PWD/crates/forja_core/src/lib.rs" > "$o/$d"
"#;
/// On the CI machine: whoever calls the compiler is caught.
const NO: &str = "#!/bin/sh\necho \"$0 $*\" >> \"$HOME/compiled\"\nexit 1\n";

type Files = Arc<Mutex<HashMap<String, Vec<u8>>>>;
/// GitHub: the files of the release, for anyone.
fn github(files: Files) -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}", l.local_addr().unwrap());
    std::thread::spawn(move || for s in l.incoming() {
        let mut s = s.unwrap();
        let mut head = String::new();
        let mut r = BufReader::new(s.try_clone().unwrap());
        while r.read_line(&mut head).unwrap_or(0) > 2 {}
        let path = head.split_whitespace().nth(1).unwrap_or("").to_string();
        let path = path.split("/releases/download/").nth(1).unwrap_or("").to_string();
        let body = files.lock().unwrap().get(&path).cloned();
        let (code, body) = body.map(|b| ("200 OK", b)).unwrap_or(("404 Not Found", vec![]));
        let _ = s.write_all(format!("HTTP/1.1 {code}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).as_bytes()).and_then(|_| s.write_all(&body));
    });
    at
}

struct Test { dir: PathBuf, github: String }
impl Test {
    fn home(&self, name: &str, tools: &[(&str, &str)]) -> PathBuf {
        let home = self.dir.join(name);
        fs::create_dir_all(home.join(".cargo/bin")).unwrap();
        for (tool, text) in tools {
            let f = home.join(".cargo/bin").join(tool);
            fs::write(&f, text).unwrap();
            fs::set_permissions(&f, fs::Permissions::from_mode(0o755)).unwrap();
        }
        home
    }
    /// Runs it: if it worked, and everything it said.
    fn run(&self, home: &Path, at: &Path, more: &[(&str, &str)], cmd: &str, args: &[&str]) -> (bool, String) {
        let mut c = Command::new(cmd);
        c.args(args).current_dir(at).env("HOME", home).env("PATH", format!("{}:/usr/bin:/bin:/usr/sbin:/sbin", home.join(".cargo/bin").display()))
            .env("ANDROID_NDK_HOME", &self.dir).env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_CONFIG_NOSYSTEM", "1").env("CM_ENV", home.join("env"))
            .env("FORJA_GITHUB", &self.github)
            .env("GIT_AUTHOR_NAME", "t").env("GIT_AUTHOR_EMAIL", "t@t").env("GIT_COMMITTER_NAME", "t").env("GIT_COMMITTER_EMAIL", "t@t");
        for v in ["CARGO_TARGET_DIR", "CARGO_HOME", "FORJA_HOME", "FORJA_PREBUILT", "FORJA_PLAYERS", "FORJA", "GITHUB_ENV", "IPHONEOS_DEPLOYMENT_TARGET"] { c.env_remove(v); }
        c.envs(more.iter().copied());
        let o = c.output().unwrap();
        (o.status.success(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
    }
    fn must(&self, home: &Path, at: &Path, more: &[(&str, &str)], cmd: &str, args: &[&str]) -> String {
        let (ok, said) = self.run(home, at, more, cmd, args);
        assert!(ok, "{cmd} {args:?}\n{said}");
        said
    }
}

#[test]
fn a_pipeline_takes_the_engine_from_the_release_or_stops() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
    let files = Files::default();
    let t = Test { dir: std::env::temp_dir().join(format!("forja-prebuilt-ci-{}", std::process::id())), github: github(files.clone()) };
    let _ = fs::remove_dir_all(&t.dir);

    // The engine, with one file of each kind, and the release v1.2.3 of it.
    let mac = t.home("mac", &[("cargo", CARGO)]);
    let src = mac.join("forja");
    for f in ["crates/forja_core/src/lib.rs", "crates/forja_runtime/src/lib.rs", "crates/forja_player/src/lib.rs", "third_party/README.md", "templates/a", "assets/a", "Cargo.toml", "Cargo.lock"] {
        fs::create_dir_all(src.join(f).parent().unwrap()).unwrap();
        fs::write(src.join(f), "1").unwrap();
    }
    fs::write(src.join(".gitignore"), "target/\ndist/\n").unwrap();
    fs::create_dir_all(src.join("scripts")).unwrap();
    fs::copy(repo.join("scripts/prebuilt.sh"), src.join("scripts/prebuilt.sh")).unwrap();
    fs::write(src.join("scripts/queue.sh"), "exec \"$@\"\n").unwrap();
    let origin = format!("file://{}", t.dir.join("origin.git").display());
    let git = |args: &[&str]| t.must(&mac, &src, &[], "git", args);
    t.must(&mac, &t.dir, &[], "git", &["init", "-q", "--bare", "-b", "main", "origin.git"]);
    git(&["init", "-q", "-b", "main"]);
    git(&["remote", "add", "origin", &origin]);
    let commit = || { git(&["add", "-A"]); git(&["commit", "-q", "-m", "x"]); git(&["push", "-q", "origin", "main"]); };
    commit();
    git(&["tag", "v1.2.3"]);
    git(&["push", "-q", "origin", "v1.2.3"]);
    t.must(&mac, &src, &[("FORJA", env!("CARGO_BIN_EXE_forja"))], "sh", &["scripts/prebuilt.sh", "pack", "1.2.3"]);
    let pack = "Forja-1.2.3-ready-macos-arm64.tar.gz";
    let (tar, sum) = (fs::read(src.join("dist").join(pack)).unwrap(), fs::read(src.join("dist").join(format!("{pack}.sha256"))).unwrap());
    // The release workflow compiles each player on a machine of its own, with the same commands, and packs the same thing.
    let calls = || fs::read_to_string(mac.join("calls")).unwrap();
    let cards = || ["aarch64-linux-android", "aarch64-apple-ios"].map(|p| t.must(&mac, &src, &[], "tar", &["-xzOf", &format!("dist/{pack}"), &format!("./{p}/prebuilt.json")]));
    let (called, made) = (calls(), cards());
    assert!(called.lines().count() == 2 && called.contains("15.0 rustc "), "{called}");
    fs::remove_file(mac.join("calls")).unwrap();
    for p in ["android_release", "ios_release"] { t.must(&mac, &src, &[], "sh", &["scripts/prebuilt.sh", "player", p]); }
    assert_eq!(calls(), called, "`player` compiles with the commands of `forja build`");
    fs::remove_dir_all(src.join("target")).unwrap();
    let players = src.join("dist/players");
    t.must(&mac, &src, &[("FORJA", env!("CARGO_BIN_EXE_forja")), ("FORJA_PLAYERS", players.to_str().unwrap())], "sh", &["scripts/prebuilt.sh", "pack", "1.2.3"]);
    assert_eq!((calls(), cards()), (called, made), "the players are ready: nothing compiles again");
    let release = |tar: &[u8], ready: bool| {
        let mut f = files.lock().unwrap();
        f.clear();
        if ready { f.insert(format!("v1.2.3/{pack}"), tar.to_vec()); f.insert(format!("v1.2.3/{pack}.sha256"), sum.clone()); }
    };
    release(&tar, true);

    // A new CI machine: no compiler, and the engine cloned at the tag, with the last commit only.
    let ci = t.home("ci", &[("cargo", NO), ("rustc", NO), ("rustup", NO), ("cargo-ndk", NO)]);
    let game = t.dir.join("game");
    t.must(&ci, &t.dir, &[], "cp", &["-R", repo.join("test_scenes/basic").to_str().unwrap(), "game"]);
    let _ = fs::remove_dir_all(game.join(".forja"));
    let clone = |at: &str| {
        let to = ci.join("forja");
        let _ = fs::remove_dir_all(&to);
        t.must(&ci, &t.dir, &[], "git", &["clone", "-q", "--depth", "1", "--branch", at, &origin, to.to_str().unwrap()]);
        to
    };
    let engine = clone("v1.2.3");
    let args = ["scripts/prebuilt.sh", "ci", game.to_str().unwrap(), "android_release", "ios_release"];
    let said = t.must(&ci, &engine, &[], "sh", &args);
    assert!(said.contains("nothing to compile"), "{said}");
    let env = fs::read_to_string(ci.join("env")).unwrap();
    let ready = ci.join(".forja/ready");
    for v in [format!("FORJA={}", ready.join("forja").display()), format!("FORJA_PREBUILT={}", ready.display()), "FORJA_HOME=/".into()] { assert!(env.contains(&v), "{env}"); }

    // Each thing that is wrong stops the pipeline with its reason.
    let stops = |engine: &Path, more: &[(&str, &str)], why: &str| {
        let (ok, said) = t.run(&ci, engine, more, "sh", &args);
        assert!(!ok && said.contains(why), "{why}\n{said}");
    };
    release(&tar[..tar.len() / 2], true);
    stops(&engine, &[], "does not match its SHA-256");
    release(&tar, false);
    stops(&engine, &[], "does not have the engine ready");
    release(&tar, true);
    let json = fs::read_to_string(game.join("forja.json")).unwrap();
    fs::write(game.join("forja.json"), json.replacen('{', r#"{"android": {"abis": ["armeabi_v7a"]},"#, 1)).unwrap();
    let (ok, said) = t.run(&ci, &engine, &[], "sh", &args);
    assert!(!ok && said.contains("android.abis"), "{said}");
    fs::write(game.join("forja.json"), &json).unwrap();
    fs::write(src.join("crates/forja_core/src/lib.rs"), "2").unwrap();
    commit();
    stops(&clone("main"), &[], "is not the one of a release");

    // `forja build` itself: with another engine in the folder, or none, it stops before the build and does not compile.
    let (other, home) = (ci.join("forja"), ready.display().to_string());
    for (folder, why) in [(home.as_str(), "another version of the engine"), ("/nowhere", "there is none in")] {
        let (ok, said) = t.run(&ci, &game, &[("FORJA_HOME", other.to_str().unwrap()), ("FORJA_PREBUILT", folder), ("FORJA_AAB_SEM_CHAVE", "1")],
            ready.join("forja").to_str().unwrap(), &["-p", ".", "build", "android_release"]);
        assert!(!ok && said.contains("ready_engine") && said.contains(why), "{said}");
    }
    let compiled = fs::read_to_string(ci.join("compiled")).unwrap_or_default();
    assert!(!compiled.contains(" build ") && !compiled.contains("/cargo-ndk"), "{compiled}");
    let _ = fs::remove_dir_all(&t.dir);
}
