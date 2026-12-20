//! Ready textures (forja_core::ready) with nobody asking: `forja textures` runs 3 s after a project opens and 5 s after an
//! image or a model changes, and the open scene takes the result.
//!
//! LEVE: a process of its own, with low priority and 2 cores, that ends in an instant when nothing changed. It never
//! starts while the game plays or an app is being built, and an idle editor stays asleep.
use crate::{app::cli, doc::{Act, Ed, Level, Mode, wake}, ds::texts::{preencher, texturas as tx}, engine};
use forja_runtime::ready::ProjectFiles;
use serde_json::{Value, json};
use std::{path::{Path, PathBuf}, process::{Command, Stdio}, sync::{Mutex, mpsc::{Receiver, channel}}, time::{Duration, Instant}};

#[derive(Default)]
pub struct Textures {
    /// When to look at the project again
    due: Option<Instant>,
    /// When the thread that only waits wakes the editor
    nap: Option<Instant>,
    run: Option<(PathBuf, Mutex<Receiver<Value>>)>,
    /// Files with a new ready version, to load again as soon as the game is not playing
    fresh: Vec<String>,
}
impl Textures {
    /// Again in `s` seconds. Asked for before that, the time starts over.
    pub fn soon(&mut self, s: u64) { self.due = Some(Instant::now() + Duration::from_secs(s)); }
    /// Nothing to do, in course or on its way to the scene.
    pub fn idle(&self) -> bool { self.due.is_none() && self.run.is_none() && self.fresh.is_empty() }
}

/// A change in this file can ask for a new ready texture.
pub fn matters(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, e)| ["png", "jpg", "jpeg", "glb", "gltf", "bin", "wgsl", "json"].iter().any(|x| e.eq_ignore_ascii_case(x)))
}

/// Called in every frame. The frame after the last one is a thread that sleeps until `due`.
pub fn poll(ed: &mut Ed, files: &ProjectFiles) {
    let end = ed.textures.run.as_ref().and_then(|(root, rx)| Some((root.clone(), rx.lock().unwrap().try_recv().ok()?)));
    if let Some((root, v)) = end {
        ed.textures.run = None;
        if ed.doc.as_ref().is_some_and(|d| d.root == root) { done(ed, files, &v); }
    }
    if ed.mode != Mode::Edit { return; }
    let t = &mut ed.textures;
    if !t.fresh.is_empty() { ed.acts.push(Act::Files(std::mem::take(&mut t.fresh))); }
    let Some(due) = t.due else { return };
    let now = Instant::now();
    if due > now {
        if t.nap.is_none_or(|n| n <= now) {
            t.nap = Some(due);
            std::thread::spawn(move || { std::thread::sleep(due.saturating_duration_since(Instant::now())); wake(); });
        }
        return;
    }
    if t.run.is_some() || ed.build.run.is_some() { return; }
    t.due = None;
    let Some(d) = ed.doc.as_ref().filter(|d| d.project.build.ready() && files.on()) else { return };
    t.run = Some((d.root.clone(), start(&d.root).into()));
}

fn done(ed: &mut Ed, files: &ProjectFiles, v: &Value) {
    if v["ok"] != true { ed.say(Level::Warn, preencher(tx::FALHOU, &[("erro", &engine::cli(v["error"].as_str().unwrap_or_default()))])); return; }
    ed.textures.fresh = files.look();
    for w in v["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str) { ed.say(Level::Warn, engine::cli(w)); }
    if v["encoded"].as_u64().unwrap_or(0) == 0 { return; }
    let mb = |k: &str| (v[k].as_u64().unwrap_or(0) / 1_048_576).to_string();
    ed.say(Level::Info, preencher(tx::PRONTAS, &[("n", &v["textures"]), ("antes", &mb("gpu_bytes_before")), ("depois", &mb("gpu_bytes_after"))]));
}

fn start(root: &Path) -> Receiver<Value> {
    let (tx, rx) = channel();
    let mut c = if cfg!(unix) { let mut c = Command::new("nice"); c.args(["-n", "10"]).arg(cli()); c } else { Command::new(cli()) };
    c.arg("-p").arg(root).arg("textures").env("CARGO_BUILD_JOBS", "2").stdin(Stdio::null());
    std::thread::spawn(move || { let _ = tx.send(answer(c.output())); wake(); });
    rx
}
/// The CLI answers with one line of JSON; without it, what it said as an error.
fn answer(o: std::io::Result<std::process::Output>) -> Value {
    let o = match o { Ok(o) => o, Err(e) => return json!({"ok": false, "error": e.to_string()}) };
    let line = String::from_utf8_lossy(&o.stdout).lines().next_back().and_then(|l| serde_json::from_str(l).ok());
    line.unwrap_or_else(|| json!({"ok": false, "error": String::from_utf8_lossy(&o.stderr).trim()}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use forja_core::{ops, ready::{FOLDER, File, Ready, stamp}};

    fn project(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("forja-editor-textures-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        ops::create_project(&d, "Textures", "com.test.textures").unwrap();
        std::fs::create_dir_all(d.join(FOLDER)).unwrap();
        std::fs::write(d.join("wall.png"), "the wall").unwrap();
        d.canonicalize().unwrap()
    }
    fn open(d: &Path) -> (Ed, ProjectFiles) {
        let (mut ed, files) = (Ed { recent: vec![], ..Ed::default() }, ProjectFiles::default());
        ed.doc = Some(crate::doc::Doc::open(d, None).unwrap());
        files.open(d);
        files.look();
        (ed, files)
    }
    /// The end of the CLI's work, as it arrives from the thread.
    fn arrives(ed: &mut Ed, root: &Path, v: Value) {
        let (tx, rx) = channel();
        tx.send(v).unwrap();
        ed.textures.run = Some((root.into(), rx.into()));
    }

    /// What became ready is loaded again in the open scene, and only there: never in the middle of a game, and never from
    /// another project.
    #[test]
    fn what_became_ready_enters_the_scene_that_is_open() {
        crate::ds::texts::trocar_idioma(1);
        let d = project("enter");
        let (mut ed, files) = open(&d);
        let ready = || Ready::new(vec![vec![File { path: "wall.png".into(), stamp: stamp(&d.join("wall.png")).unwrap(), ready: "wall.ktx2".into() }]], Default::default(), &ops::load_project(&d).unwrap().build).save(&d).unwrap();
        ready();
        let v = json!({"ok": true, "textures": 3, "encoded": 2, "gpu_bytes_before": 40 << 20, "gpu_bytes_after": 10 << 20, "warnings": ["models/a.glb: image 0 can't be read"]});
        arrives(&mut ed, Path::new("/another/project"), v.clone());
        poll(&mut ed, &files);
        assert!(ed.acts.is_empty() && ed.log.is_empty() && ed.textures.run.is_none(), "another project's");
        ed.mode = Mode::Play;
        arrives(&mut ed, &d, v);
        poll(&mut ed, &files);
        assert!(ed.acts.is_empty(), "the game is playing");
        assert!(ed.log[0].1.contains("image 0") && ed.log[1].1.contains("3 images, from 40 MB to 10 MB"), "{:?}", ed.log.iter().map(|l| &l.1).collect::<Vec<_>>());
        ed.mode = Mode::Edit;
        poll(&mut ed, &files);
        assert!(matches!(&ed.acts[..], [Act::Files(f)] if *f == ["wall.png"]));
        // Nothing was compressed and nothing changed: not a word.
        (ed.acts, ed.log) = (vec![], vec![]);
        arrives(&mut ed, &d, json!({"ok": true, "textures": 3, "encoded": 0, "warnings": []}));
        poll(&mut ed, &files);
        assert!(ed.acts.is_empty() && ed.log.is_empty());
        arrives(&mut ed, &d, json!({"ok": false, "error": "the disk is full"}));
        poll(&mut ed, &files);
        assert!(matches!(&ed.log[..], [(Level::Warn, m)] if m.contains("the disk is full")));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// It waits for the last change, for the game to stop and for the build to end, and does nothing in a project that
    /// turned the ready textures off.
    #[test]
    fn it_only_starts_when_the_editor_is_quiet() {
        let d = project("quiet");
        let (mut ed, files) = open(&d);
        poll(&mut ed, &files);
        assert!(ed.textures.run.is_none() && ed.textures.nap.is_none(), "nobody asked");
        ed.textures.soon(60);
        poll(&mut ed, &files);
        let nap = ed.textures.nap.expect("a thread wakes the editor");
        ed.textures.soon(90);
        poll(&mut ed, &files);
        assert_eq!(ed.textures.nap, Some(nap), "one thread is enough: when it wakes, another one waits for the rest");
        assert!(ed.textures.run.is_none());
        ed.textures.due = Some(Instant::now());
        ed.mode = Mode::Play;
        poll(&mut ed, &files);
        assert!(ed.textures.run.is_none() && ed.textures.due.is_some(), "after the game");
        ed.mode = Mode::Edit;
        let build = &mut ed.doc.as_mut().unwrap().project.build;
        (build.compress_textures, build.compress_models) = (false, false);
        poll(&mut ed, &files);
        assert!(ed.textures.run.is_none() && ed.textures.due.is_none(), "turned off");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_answer_is_the_last_line() {
        let run = |c: &str| answer(Command::new("sh").args(["-c", c]).output());
        assert_eq!(run(r#"echo noise; echo '{"ok": true, "encoded": 4}'; echo progress >&2"#)["encoded"], 4);
        assert_eq!(run("echo 'could not read wall.png' >&2; exit 1"), json!({"ok": false, "error": "could not read wall.png"}));
        assert_eq!(answer(Command::new("/no/such/program").output())["ok"], false);
        assert!(matters("textures/Wall.PNG") && matters("materials/a.material.json") && !matters("sounds/a.ogg") && !matters("README"));
    }
}
