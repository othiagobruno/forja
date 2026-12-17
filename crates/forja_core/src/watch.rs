//! Watcher de arquivos: o que muda no disco (IA pelo MCP, outro editor, Finder) vira patch no hub.
//! Substitui a leitura do disco 3x/s. So no desktop (feature "watch").
//!
//! Para nao mandar a mesma mudanca duas vezes, o watcher guarda a ultima versao de cada cena e
//! script e aplica nela os patches que outros publicam no hub. Quando o editor salva uma cena que ja
//! publicou, o disco chega igual ao que o watcher tem e nada sai.
use crate::{live::{Change, Hub, diff}, ops, Scene};
use notify::{RecursiveMode, Watcher};
use serde_json::Value;
use std::{collections::{BTreeSet, HashMap}, path::{Path, PathBuf}, sync::{Arc, Mutex, mpsc}, time::{Duration, Instant}};

/// Espera o disco ficar quieto por este tempo antes de ler (um salvar gera varios eventos).
pub const DEBOUNCE: Duration = Duration::from_millis(30);
/// Nome do autor dos patches que vem do disco.
pub const BY: &str = "disco";

/// Enquanto existir, o watcher roda. Ao cair, a thread termina sozinha.
pub struct Watch { _w: notify::RecommendedWatcher }

/// Comeca a vigiar `root` e publicar em `hub`.
pub fn start(root: &Path, hub: &'static Hub) -> Result<Watch, String> {
    let root = root.canonicalize().map_err(|e| format!("{}: {e}", root.display()))?;
    let (tx, rx) = mpsc::channel();
    let mut w = notify::recommended_watcher(tx).map_err(|e| e.to_string())?;
    w.watch(&root, RecursiveMode::Recursive).map_err(|e| e.to_string())?;
    let st = Arc::new(Mutex::new(State::load(&root)));
    let from_hub = hub.subscribe(BY);
    // O que os outros publicam entra no estado na hora, numa thread que dorme ate chegar algo:
    // a fila nao cresce enquanto ninguem salva nada. Com o watcher parado (Weak sem dono), sai no
    // proximo patch e o hub esquece a assinatura.
    let s2 = Arc::downgrade(&st);
    std::thread::Builder::new().name("forja-watch-hub".into()).spawn(move || {
        for p in from_hub { let Some(s) = s2.upgrade() else { break }; s.lock().unwrap_or_else(|e| e.into_inner()).seen(&p.change); }
    }).map_err(|e| e.to_string())?;
    std::thread::Builder::new().name("forja-watch".into()).spawn(move || {
        while let Ok(first) = rx.recv() {
            let mut paths = BTreeSet::new();
            let mut add = |e: notify::Result<notify::Event>| if let Ok(e) = e { paths.extend(e.paths) };
            add(first);
            let t0 = Instant::now();
            // Junta a rajada, mas nunca segura mais que 3x o debounce.
            while let Ok(e) = rx.recv_timeout(DEBOUNCE) { add(e); if t0.elapsed() > DEBOUNCE * 3 { break; } }
            let mut st = st.lock().unwrap_or_else(|e| e.into_inner());
            let out: Vec<Change> = paths.into_iter().filter_map(|p| st.changed(&p)).collect();
            drop(st);
            for c in out { hub.publish(BY, c); }
        }
    }).map_err(|e| e.to_string())?;
    Ok(Watch { _w: w })
}

struct State { root: PathBuf, alt: Option<PathBuf>, scenes: HashMap<String, Scene>, scripts: HashMap<String, String>, project: Value }

impl State {
    fn load(root: &Path) -> State {
        let scenes = ops::list_scenes(root).into_iter().filter_map(|n| Some((n.clone(), ops::load_scene(root, &n).ok()?))).collect();
        let mut scripts = HashMap::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() { if rel(root, None, &p).is_some_and(|r| !ignored(&r)) { stack.push(p); } }
                else if let Some(r) = rel(root, None, &p).filter(|r| r.ends_with(".rhai")) && let Ok(s) = std::fs::read_to_string(&p) { scripts.insert(r, s); }
            }
        }
        // No macOS o evento pode vir com /private na frente de /tmp e /var.
        let alt = root.strip_prefix("/private").ok().map(|p| Path::new("/").join(p));
        State { root: root.into(), alt, scenes, scripts, project: read_json(&root.join("forja.json")) }
    }

    /// Patch que outro publicou: atualiza a copia para nao repetir quando o disco chegar.
    fn seen(&mut self, c: &Change) {
        match c {
            Change::Scene { scene, .. } => { let s = self.scenes.entry(scene.clone()).or_insert_with(|| Scene { settings: Default::default(), objects: vec![] }); let _ = c.apply(s); }
            Change::Script { path, source } => { self.scripts.insert(path.clone(), source.clone()); }
            Change::Project { patch } => ops::merge(&mut self.project, patch),
            Change::Removed { path } => { self.scripts.remove(path); if let Some(n) = scene_name(path) { self.scenes.remove(n); } }
            Change::Asset { .. } | Change::File { .. } | Change::Peer { .. } | Change::Log { .. } => {}
        }
    }

    /// O que mudou neste caminho, comparado com a ultima versao conhecida.
    fn changed(&mut self, p: &Path) -> Option<Change> {
        let r = rel(&self.root, self.alt.as_deref(), p)?;
        if ignored(&r) { return None; }
        let full = self.root.join(&r);
        if !full.exists() {
            let known = self.scripts.remove(&r).is_some() | scene_name(&r).is_some_and(|n| self.scenes.remove(n).is_some());
            return (known || !r.ends_with(".json")).then_some(Change::Removed { path: r });
        }
        if full.is_dir() { return None; }
        if r == "forja.json" {
            let now = read_json(&full);
            if now.is_null() { return None; }
            let d = diff(&self.project, &now)?;
            self.project = now;
            return Some(Change::Project { patch: d });
        }
        if let Some(n) = scene_name(&r) {
            let now = ops::load_scene(&self.root, n).ok()?; // pela metade ou invalida: espera o proximo salvar
            let empty = Scene { settings: Default::default(), objects: vec![] };
            let c = Change::scene_diff(n, self.scenes.get(n).unwrap_or(&empty), &now);
            self.scenes.insert(n.into(), now);
            return c;
        }
        if r.ends_with(".rhai") {
            let now = std::fs::read_to_string(&full).ok()?;
            if self.scripts.get(&r) == Some(&now) { return None; }
            self.scripts.insert(r.clone(), now.clone());
            return Some(Change::Script { path: r, source: now });
        }
        Some(Change::Asset { path: r })
    }
}

fn rel(root: &Path, alt: Option<&Path>, p: &Path) -> Option<String> {
    let r = p.strip_prefix(root).or_else(|e| alt.map_or(Err(e), |a| p.strip_prefix(a))).ok()?;
    let s = r.to_str()?.replace('\\', "/");
    (!s.is_empty()).then_some(s)
}

/// Pastas e arquivos que nao sao do jogo: historico, builds, temporarios do `ops::write`, ocultos.
fn ignored(r: &str) -> bool {
    r.split('/').any(|c| c.starts_with('.') || c == "target" || c == "build")
        || r.rsplit('/').next().and_then(|n| n.rsplit_once('.')).is_some_and(|(_, ext)| ext.starts_with("tmp"))
}

fn scene_name(r: &str) -> Option<&str> { r.strip_prefix("scenes/")?.strip_suffix(".scene.json").filter(|n| !n.contains('/')) }
fn read_json(p: &Path) -> Value { std::fs::read_to_string(p).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::Patch;
    use serde_json::json;
    use std::sync::Arc;

    fn project() -> PathBuf {
        let d = std::env::temp_dir().join(format!("forja-watch-{}-{}", std::process::id(), crate::history::now_ms()));
        ops::create_project(&d, "Teste", "com.teste.watch").unwrap();
        d
    }
    /// Espera ate `ms` por um patch que passe no filtro.
    fn wait(rx: &mpsc::Receiver<Arc<Patch>>, ms: u64, f: impl Fn(&Patch) -> bool) -> Option<(Arc<Patch>, Duration)> {
        let t = Instant::now();
        while t.elapsed() < Duration::from_millis(ms) {
            if let Ok(p) = rx.recv_timeout(Duration::from_millis(10)) && f(&p) { return Some((p, t.elapsed())); }
        }
        None
    }

    #[test]
    fn ignores_what_is_not_the_game() {
        for r in [".forja/history.jsonl", "scenes/main.scene.tmp123", "target/x", "scripts/.a.rhai.swp"] { assert!(ignored(r), "{r}"); }
        for r in ["scenes/main.scene.json", "scripts/a.rhai", "images/a.png", "forja.json"] { assert!(!ignored(r), "{r}"); }
    }

    #[test]
    fn disk_changes_become_patches_fast() {
        let d = project();
        let hub: &'static Hub = Box::leak(Box::default());
        let rx = hub.subscribe("teste");
        let _w = start(&d, hub).unwrap();
        std::thread::sleep(Duration::from_millis(150)); // o FSEvents comeca a ouvir

        // Cena: so o objeto mudado, como Merge Patch.
        let start_scene = ops::load_project(&d).unwrap().start_scene;
        let mut s = ops::load_scene(&d, &start_scene).unwrap();
        s.objects[0].position = [9.0, 9.0, 9.0];
        let id = s.objects[0].id.clone();
        ops::save_scene(&d, &start_scene, &s).unwrap();
        let (p, took) = wait(&rx, 2000, |p| matches!(p.change, Change::Scene { .. })).expect("cena nao chegou");
        let Change::Scene { upsert, .. } = &p.change else { unreachable!() };
        assert_eq!(upsert, &vec![json!({"position": [9.0, 9.0, 9.0], "id": id})]);
        assert_eq!(p.by, BY);
        eprintln!("cena no disco -> hub: {took:?}");
        assert!(took < Duration::from_millis(500), "{took:?}");

        // Script novo, e depois apagado.
        ops::write(&d.join("scripts/novo.rhai"), "fn on_start() {}\n").unwrap();
        assert!(wait(&rx, 2000, |p| p.change == Change::Script { path: "scripts/novo.rhai".into(), source: "fn on_start() {}\n".into() }).is_some());
        std::fs::remove_file(d.join("scripts/novo.rhai")).unwrap();
        assert!(wait(&rx, 2000, |p| p.change == Change::Removed { path: "scripts/novo.rhai".into() }).is_some());

        // Imagem.
        std::fs::write(d.join("images/a.png"), b"png").unwrap();
        assert!(wait(&rx, 2000, |p| p.change == Change::Asset { path: "images/a.png".into() }).is_some());

        // O que outro ja publicou nao volta como eco do disco.
        let mut s2 = s.clone();
        s2.objects[0].position = [1.0, 2.0, 3.0];
        hub.publish("editor", Change::scene_diff(&start_scene, &s, &s2).unwrap());
        std::thread::sleep(Duration::from_millis(20));
        ops::save_scene(&d, &start_scene, &s2).unwrap();
        let echo = wait(&rx, 400, |p| p.by == BY && matches!(p.change, Change::Scene { .. }));
        assert!(echo.is_none(), "eco: {echo:?}");
        let _ = std::fs::remove_dir_all(&d);
    }
}
