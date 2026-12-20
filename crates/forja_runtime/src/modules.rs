//! `import "scripts/audio" as audio;` in a script: the module is found among the game files, like any other file
//! (the project folder in the editor; the game files in `forja run` and in the app, packs included), never from
//! the folder the process runs in. Paths follow `core::validate::module_paths`, the same list validate uses.
//! Each module is compiled once and kept until a script changes (hot reload).
use bevy::prelude::*;
use forja_core as core;
use rhai::{Engine, EvalAltResult, Module, ModuleResolver, Position, Scope, Shared};
use std::{collections::HashMap, path::PathBuf, sync::{Arc, RwLock, atomic::{AtomicU64, Ordering}}};

type SharedModule = Shared<Module>;

/// Reads a game file by its project path. None = not there.
pub type Read = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

#[derive(Default)]
struct Inner { read: Option<Read>, from: Option<From>, cache: HashMap<String, SharedModule> }
/// Where the reader reads from, to set it again only when that changes.
#[derive(Clone, PartialEq)]
enum From { Disk(PathBuf), Game }

/// The engine's module resolver. Clones share the same reader and cache.
#[derive(Clone)]
pub struct Resolver(Arc<RwLock<Inner>>, Arc<AtomicU64>);

impl Default for Resolver { fn default() -> Self { Self(Default::default(), Arc::new(AtomicU64::new(another()))) } }
/// A number that nobody has.
fn another() -> u64 { static LAST: AtomicU64 = AtomicU64::new(0); LAST.fetch_add(1, Ordering::Relaxed) + 1 }

impl Resolver {
    /// Sets where modules are read from (tests use their own reader).
    pub fn set_reader(&self, read: Read) { self.0.write().unwrap().read = Some(read); self.forget(); }
    /// A script changed: modules are compiled again at their next import.
    pub fn forget(&self) {
        self.0.write().unwrap().cache.clear();
        // After that: who sees the new number does not find the old modules.
        self.1.store(another(), Ordering::Release);
    }
    fn set_from(&self, from: From, read: Read) {
        if self.0.read().unwrap().from.as_ref() == Some(&from) { return; }
        self.0.write().unwrap().from = Some(from);
        self.set_reader(read);
    }
}

impl ModuleResolver for Resolver {
    fn resolve(&self, engine: &Engine, source: Option<&str>, path: &str, pos: Position) -> Result<SharedModule, Box<EvalAltResult>> {
        let paths = core::validate::module_paths(source.unwrap_or(""), path);
        let (read, hit) = {
            let i = self.0.read().unwrap();
            (i.read.clone(), paths.iter().find_map(|p| i.cache.get(p).cloned()))
        };
        if let Some(m) = hit { return Ok(m); }
        // Rhai rewrites ErrorModuleNotFound to the bare path; this one keeps where the game looked.
        let not_found = || Box::new(EvalAltResult::ErrorInModule(path.into(), Box::new(EvalAltResult::ErrorRuntime(format!("not among the game files (looked for {})", paths.join(", ")).into(), pos)), pos));
        let Some(read) = read else { return Err(not_found()) };
        let Some((key, text)) = paths.iter().find_map(|p| read(p).map(|t| (p.clone(), t))) else { return Err(not_found()) };
        // The lock is not held here: the module can import other modules.
        let mut ast = engine.compile(text).map_err(|e| Box::new(EvalAltResult::ErrorInModule(key.clone(), e.into(), pos)))?;
        ast.set_source(key.clone());
        let m: SharedModule = Module::eval_ast_as_new(Scope::new(), &ast, engine).map_err(|e| Box::new(EvalAltResult::ErrorInModule(key.clone(), e, pos)))?.into();
        self.0.write().unwrap().cache.insert(key, m.clone());
        Ok(m)
    }
    /// The scripts keep their modules from one call to the next until this changes.
    fn version(&self) -> Option<u64> { Some(self.1.load(Ordering::Acquire)) }
}

/// The reader follows the game: the project folder (editor) or the game files (forja run, phone, packs).
/// Only does something on the first frame and when the project folder changes.
pub(crate) fn follow(disk: Option<Res<crate::DiskRoot>>, server: Option<Res<AssetServer>>, scripts: Option<Res<crate::script::Scripts>>, mut done: Local<bool>) {
    if *done && !disk.as_ref().is_some_and(|d| d.is_changed()) { return; }
    let Some(scripts) = scripts else { return };
    *done = true;
    let r = scripts.modules();
    if let Some(d) = disk {
        let root = d.0.clone();
        let from = From::Disk(root.clone());
        r.set_from(from, Arc::new(move |p| std::fs::read_to_string(core::ops::inside(&root, p).ok()?).ok()));
    } else if let Some(server) = server {
        let server = server.clone();
        r.set_from(From::Game, Arc::new(move |p| {
            if p.starts_with('/') || p.split('/').any(|x| x == "..") { return None; }
            let src = server.get_source(bevy::asset::io::AssetSourceId::Default).ok()?;
            bevy::tasks::block_on(async {
                let mut r = src.reader().read(std::path::Path::new(p)).await.ok()?;
                let mut b = vec![];
                bevy::asset::AsyncReadExt::read_to_end(&mut r, &mut b).await.ok()?;
                String::from_utf8(b).ok()
            })
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[test]
    fn modules_come_from_the_reader_with_a_cache_and_reload() {
        let files: Arc<Mutex<HashMap<String, String>>> = Arc::new(Mutex::new(HashMap::from([
            ("scripts/audio.rhai".to_string(), "import \"mix\" as mix;\nfn start(x) { mix::twice(x) + 1 }".to_string()),
            // Next to the module that imports it (scripts/), not in the project folder.
            ("scripts/mix.rhai".to_string(), "fn twice(x) { x * 2 }".to_string()),
        ])));
        let reads = Arc::new(Mutex::new(0));
        let r = Resolver::default();
        let (f, n) = (files.clone(), reads.clone());
        r.set_reader(Arc::new(move |p| { *n.lock().unwrap() += 1; f.lock().unwrap().get(p).cloned() }));
        let mut e = Engine::new();
        e.set_module_resolver(r.clone());
        let mut ast = e.compile("import \"scripts/audio\" as audio;\nfn play() { audio::start(3) }").unwrap();
        ast.set_source("scripts/player.rhai");
        let go = |e: &Engine| e.call_fn::<i64>(&mut Scope::new(), &ast, "play", ()).unwrap();
        assert_eq!(go(&e), 7);
        let first = *reads.lock().unwrap();
        assert_eq!(go(&e), 7);
        assert_eq!(*reads.lock().unwrap(), first, "the second call uses the cache");
        // Hot reload: the file changes and a script reload forgets the cache.
        files.lock().unwrap().insert("scripts/mix.rhai".into(), "fn twice(x) { x * 10 }".into());
        r.forget();
        assert_eq!(go(&e), 31);
        // A module that is not there says where it looked.
        let bad = e.compile("import \"nope\" as n; fn play() { n::x() }").unwrap();
        let err = e.call_fn::<()>(&mut Scope::new(), &bad, "play", ()).unwrap_err().to_string();
        assert!(err.contains("nope.rhai"), "{err}");
    }

    /// A script that is called in each frame keeps its modules and constants, until a script changes.
    #[test]
    fn a_script_keeps_its_modules_until_one_changes() {
        let files: Arc<Mutex<HashMap<&str, &str>>> = Arc::new(Mutex::new(HashMap::from([
            ("scripts/mix.rhai", "const BY = 2; fn twice(x) { x * global::BY }"),
            ("scripts/audio.rhai", "import \"mix\" as mix; fn start(x) { mix::twice(x) + 1 }"),
        ])));
        let r = Resolver::default();
        let f = files.clone();
        r.set_reader(Arc::new(move |p| f.lock().unwrap().get(p).map(|t| t.to_string())));
        let mut e = Engine::new();
        e.set_module_resolver(r.clone());
        let mut ast = e.compile("import \"scripts/audio\" as audio; const LIST = [1, 2]; const MORE = LIST + [3];\n\
            fn play(n) { let l = global::MORE; l.push(n); global::LIST.len() * 1000 + l.len() * 100 + audio::start(n) }").unwrap();
        ast.set_source("scripts/player.rhai");
        let mut caches = rhai::Caches::default();
        let mut play = |n: i64| e.call_fn_with_caches::<i64>(rhai::CallFnOptions::new(), &mut caches, &mut Scope::new(), &ast, "play", (n,)).map_err(|x| x.to_string());
        for n in 0..5 { assert_eq!(play(n), Ok(2401 + n * 2), "the constant list stays as it was"); }
        // The module of the module changes
        files.lock().unwrap().insert("scripts/mix.rhai", "const BY = 10; fn twice(x) { x * global::BY }");
        assert_eq!(play(3), Ok(2407), "a file is only read again after a script changed");
        r.forget();
        for n in 0..5 { assert_eq!(play(n), Ok(2401 + n * 10)); }
        // One that is gone says it in each call, and comes back
        let old = files.lock().unwrap().remove("scripts/audio.rhai").unwrap();
        r.forget();
        for _ in 0..3 { let x = play(1).unwrap_err(); assert!(x.contains("scripts/audio.rhai"), "{x}"); }
        files.lock().unwrap().insert("scripts/audio.rhai", old);
        for n in 0..3 { assert_eq!(play(n), Ok(2401 + n * 10)); }
        assert_ne!(Resolver::default().version(), Resolver::default().version(), "two resolvers never have the same number");
    }

    /// A script and a module with a function of the same name and parameters each run their own.
    /// Rhai 1.27.0 shared the caller's function cache with the call into the module, so the second
    /// look-up of `lerp` answered with whichever one was looked up before: the script ran the module's
    /// (and failed on its clamp01) or the module ran the script's, silently. Fixed by the patch in
    /// third_party/rhai (Rhai commit 325bce42).
    #[test]
    fn same_function_name_in_script_and_module_stays_apart() {
        let r = Resolver::default();
        r.set_reader(Arc::new(|p| (p == "scripts/lib/audio.rhai").then(|| {
            "fn clamp01(t) { if t < 0 { 0 } else if t > 10 { 10 } else { t } }\n\
             fn lerp(a, b, t) { a + (b - a) * clamp01(t) / 10 }\n\
             fn engine(t) { lerp(0, 100, t) }".to_string()
        })));
        let mut e = Engine::new();
        e.set_module_resolver(r);
        let mut ast = e.compile("import \"scripts/lib/audio\" as audio;\n\
            fn lerp(a, b, t) { a + (b - a) * t / 10 }\n\
            fn module_first() { audio::engine(20) + audio::engine(20) + lerp(0, 100, 20) }\n\
            fn script_first() { lerp(0, 100, 20) + lerp(0, 100, 20) + audio::engine(20) }").unwrap();
        ast.set_source("scripts/car.rhai");
        // Like the runtime: each call runs the imports again (eval_ast), many frames in a row.
        let call = |f: &str| e.call_fn_with_options::<i64>(rhai::CallFnOptions::new().eval_ast(true), &mut Scope::new(), &ast, f, ()).map_err(|x| x.to_string());
        for _ in 0..50 {
            assert_eq!(call("module_first"), Ok(100 + 100 + 200), "the script's lerp runs the script's body");
            assert_eq!(call("script_first"), Ok(200 + 200 + 100), "the module's lerp runs the module's body");
        }
    }
}
