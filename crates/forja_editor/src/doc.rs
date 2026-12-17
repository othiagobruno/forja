//! O documento aberto: cena, selecao, desfazer e sincronia com o disco (onde a IA tambem escreve).
use bevy::prelude::*;
use forja_core::{GameObject, Project, Scene, live, ops, validate::{Issue, validate}};
use std::{collections::HashMap, path::{Path, PathBuf}, time::{Instant, SystemTime}};

#[derive(Clone, Copy, PartialEq)]
pub enum Mode { Edit, Play, Paused }
#[derive(Clone, Copy, PartialEq)]
pub enum Tab { Scene, Game, Code }
#[derive(Clone, Copy, PartialEq)]
pub enum Tool { Move, Rotate, Scale }
#[derive(Clone, Copy, PartialEq)]
pub enum Level { Info, Ai, Ok, Warn, Error }
/// Pedido que precisa do mundo inteiro do motor.
/// `Nudge` poe um numero da transformacao direto no objeto vivo: (objeto, campo, eixo, valor).
pub enum Act { Open(PathBuf), Scene(String), Show, Play, Pause, Stop, Files(Vec<String>), Nudge(String, &'static str, usize, f32), Restart(String) }

/// O que o jogo rodando mostra agora. Vazio quando parado.
#[derive(Default)]
pub struct Playing {
    /// Posicao, giro em graus e escala do objeto selecionado neste quadro
    pub pose: Option<(String, [[f32; 3]; 3])>,
    /// Criados pelo jogo: somem ao parar e nao vao para a cena
    pub born: Vec<GameObject>,
    /// Estao na cena, mas o jogo ja destruiu
    pub gone: std::collections::HashSet<String>,
    /// O jogo foi para outra cena: o que muda aqui so vale na proxima vez
    pub elsewhere: bool,
    pub looked: Option<Instant>,
}

/// Um script aberto numa aba. `conflict` guarda a versao que a IA gravou enquanto havia mudanca local.
/// `goto` pede para a aba levar o cursor a esta linha (a partir de 1) no proximo quadro.
pub struct Code { pub path: String, pub text: String, pub saved: String, pub error: Option<String>, pub conflict: Option<String>, pub goto: Option<usize> }

/// Um passo de desfazer: a cena de antes e, quando for o caso, os scripts que mudaram junto.
struct Step { scene: Scene, files: Vec<Edit> }
/// Texto novo de um arquivo. So e gravado se o disco ainda tiver `now`, para nao apagar trabalho de ninguem.
pub struct Edit { pub path: String, pub text: String, pub now: String }

pub struct Doc {
    pub root: PathBuf,
    pub project: Project,
    pub scenes: Vec<String>,
    pub files: Vec<String>,
    pub name: String,
    pub scene: Scene,
    disk: String,
    undo: Vec<Step>,
    redo: Vec<Step>,
    /// Cena antes da mudanca em andamento; arrastar um valor vira um passo so de desfazer
    base: Option<(Scene, Instant)>,
    pub issues: Vec<Issue>,
    stamps: HashMap<String, SystemTime>,
    polled: Instant,
    /// Objetos que a IA acabou de mexer, para piscarem na tela
    pub flash: HashMap<String, Instant>,
    /// Tempo real: watcher, servidor local e assinatura do hub. Liga no primeiro poll() (so o app
    /// chama), para os testes que abrem a Ilha nao abrirem porta nem vigiarem a pasta.
    live: Option<Live>,
}

/// O que mantem o tempo real de pe enquanto o documento esta aberto. Ao fechar, tudo cai junto.
struct Live {
    rx: std::sync::Mutex<std::sync::mpsc::Receiver<std::sync::Arc<live::Patch>>>,
    watching: bool,
    _watch: Option<std::sync::Mutex<forja_core::watch::Watch>>,
    _net: Option<live::net::Server>,
}
impl Live {
    fn start(root: &Path, notes: &mut Vec<(Level, String)>) -> Live {
        let hub = live::Hub::global();
        // Assina antes de ligar o watcher, para nao perder nada do comeco.
        let rx = hub.subscribe("editor").into();
        let w = forja_core::watch::start(root, hub).map_err(|e| notes.push((Level::Warn, format!("Tempo real: sem vigiar a pasta ({e}); a tela confere o disco a cada 1/3 s."))));
        let n = live::net::serve(root, hub).map_err(|e| notes.push((Level::Warn, e)));
        Live { rx, watching: w.is_ok(), _watch: w.ok().map(Into::into), _net: n.ok() }
    }
}

#[derive(Resource)]
pub struct Ed {
    pub doc: Option<Doc>,
    pub selected: Option<String>,
    pub mode: Mode,
    pub live: Playing,
    pub tab: Tab,
    pub tool: Tool,
    pub device: usize,
    pub landscape: bool,
    /// Scripts abertos, um por aba; `code_at` e a aba ativa.
    pub code: Vec<Code>,
    pub code_at: usize,
    pub log: Vec<(Level, String)>,
    pub acts: Vec<Act>,
    pub search: String,
    pub tree: crate::panels::hierarchy::Tree,
    /// Painel Build: alvo, build em andamento, log e checagem do ambiente
    pub build: crate::panels::build::Builds,
    /// Dialogo Configuracoes do projeto
    pub project: crate::panels::project::Form,
    pub new_name: String,
    pub recent: Vec<PathBuf>,
    pub show_ai: bool,
    pub problems: bool,
    pub seen: (usize, usize),
    pub tx: std::sync::Mutex<std::sync::mpsc::Sender<Back>>,
    pub rx: std::sync::Mutex<std::sync::mpsc::Receiver<Back>>,
}
/// Resposta de um trabalho em segundo plano.
pub enum Back { Folder(PathBuf), NewAt(PathBuf) }

fn recent_file() -> PathBuf { PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".forja/recent.json") }

impl Default for Ed {
    fn default() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        let recent: Vec<PathBuf> = std::fs::read(recent_file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Self { doc: None, selected: None, mode: Mode::Edit, live: default(), tab: Tab::Scene, tool: Tool::Move, device: 0, landscape: false, code: vec![], code_at: 0, log: vec![], acts: vec![], search: String::new(), tree: default(), build: default(), project: default(),
            new_name: "Meu Jogo".into(), recent: recent.into_iter().filter(|p| p.join("forja.json").is_file()).collect(), show_ai: false, problems: false, seen: (0, 0), tx: tx.into(), rx: rx.into() }
    }
}
impl Ed {
    pub fn say(&mut self, l: Level, m: impl Into<String>) { self.log.push((l, m.into())); if self.log.len() > 500 { self.log.remove(0); } }
    pub fn remember(&mut self, p: &Path) {
        self.recent.retain(|x| x != p);
        self.recent.insert(0, p.into());
        self.recent.truncate(8);
        let _ = ops::write(&recent_file(), &serde_json::to_string(&self.recent).unwrap());
    }
    pub fn object(&self) -> Option<&GameObject> { let s = self.selected.as_ref()?; self.doc.as_ref()?.scene.objects.iter().find(|o| &o.id == s) }
    /// O objeto selecionado foi criado pelo jogo: da para ver, nao para editar.
    pub fn born(&self) -> Option<&GameObject> { let s = self.selected.as_ref()?; self.live.born.iter().find(|o| &o.id == s) }
    /// Mudanca feita pela pessoa: aparece ja, tambem no jogo rodando, e e gravada quando ela solta.
    pub fn edit(&mut self, f: impl FnOnce(&mut Scene)) {
        let Some(d) = &mut self.doc else { return };
        match &mut d.base { Some(b) => b.1 = Instant::now(), None => d.base = Some((d.scene.clone(), Instant::now())) }
        f(&mut d.scene);
        self.acts.push(Act::Show);
    }
    /// Como edit, mas sem remontar a cena: quem chama ja mexeu no motor.
    pub fn edit_quiet(&mut self, f: impl FnOnce(&mut Scene)) { let n = self.acts.len(); self.edit(f); self.acts.truncate(n); }
    pub fn commit(&mut self, force: bool) {
        let Some(d) = &mut self.doc else { return };
        if !force && d.base.as_ref().is_none_or(|b| b.1.elapsed().as_millis() < 350) { return; }
        if d.base.is_none() { return; }
        let mut notes = vec![];
        let show = d.absorb(&mut notes);
        let (old, _) = d.base.take().unwrap();
        // Arrastar e voltar ao mesmo lugar nao vira um passo vazio de desfazer.
        if text_of(&old) != text_of(&d.scene) {
            d.push(old, vec![]);
            if let Err(e) = d.save() { notes.push((Level::Error, e)); }
        }
        for (l, m) in notes { self.say(l, m); }
        if show { self.acts.push(Act::Show); }
    }
    /// Traz agora o que a IA gravou e o poll() ainda nao viu. Salvar sem isto apagaria o trabalho dela.
    fn catch_up(&mut self) -> bool {
        let Some(d) = &mut self.doc else { return false };
        let mut notes = vec![];
        let show = d.absorb(&mut notes);
        for (l, m) in notes { self.say(l, m); }
        if show { self.acts.push(Act::Show); }
        show
    }
    pub fn step(&mut self, back: bool) {
        self.commit(true);
        // A pessoa pediu para desfazer algo que ja via, nao a mudanca que chegou agora.
        if self.catch_up() { self.say(Level::Info, "A cena acabou de mudar por fora. Desfaça de novo se quiser voltar essa mudança."); return; }
        let Some(d) = &mut self.doc else { return };
        let (from, to) = if back { (&mut d.undo, &mut d.redo) } else { (&mut d.redo, &mut d.undo) };
        let Some(s) = from.pop() else { return };
        let at = to.len();
        let diff = Diff::new(&d.scene, &s.scene);
        let name = diff.renamed(&d.scene, &s.scene);
        // O registro acompanha a cena: sem isto ele continuaria mostrando so o nome que foi desfeito.
        let what = match &name {
            Some((old, new)) => format!("\"{old}\" {} \"{new}\"", if back { "voltou a se chamar" } else { "agora se chama" }),
            None if text_of(&d.scene) == text_of(&s.scene) => "scripts".into(),
            None => diff.text(if back { "voltou" } else { "criou" }),
        };
        to.push(Step { scene: std::mem::replace(&mut d.scene, s.scene), files: vec![] });
        let r = d.save();
        let files = self.write_files(s.files);
        let d = self.doc.as_mut().unwrap();
        if back { d.redo[at].files = files } else { d.undo[at].files = files }
        if let Some((old, new)) = name && self.selected.as_ref() == Some(&old) { self.selected = Some(new); }
        if self.object().is_none() && self.born().is_none() { self.selected = None; }
        self.say(Level::Info, format!("{}: {what}.", if back { "Desfeito" } else { "Refeito" }));
        if let Err(e) = r { self.say(Level::Error, e); }
        self.acts.push(Act::Show);
    }
    /// Muda a cena e scripts juntos, num passo so de desfazer. Devolve quantos scripts mudaram.
    pub fn edit_files(&mut self, files: Vec<Edit>, f: impl FnOnce(&mut Scene)) -> usize {
        if self.doc.is_none() { return 0; }
        self.commit(true);
        self.catch_up();
        let back = self.write_files(files);
        let (n, d) = (back.len(), self.doc.as_mut().unwrap());
        let old = d.scene.clone();
        f(&mut d.scene);
        d.push(old, back);
        if let Err(e) = d.save() { self.say(Level::Error, e); }
        self.acts.push(Act::Show);
        n
    }
    /// Grava os textos e devolve como voltar atras. Pula, com aviso, o arquivo que mudou nesse meio tempo.
    fn write_files(&mut self, files: Vec<Edit>) -> Vec<Edit> {
        let mut back = vec![];
        for e in files {
            let Some(d) = &mut self.doc else { break };
            let path = d.root.join(&e.path);
            let typing = self.code.iter().any(|c| c.path == e.path && c.text != c.saved);
            let err = if typing || std::fs::read_to_string(&path).ok().as_ref() != Some(&e.now) { Some(format!("{} tem mudanças mais novas e ficou como estava.", e.path)) } else { ops::write(&path, &e.text).err() };
            if let Some(m) = err { self.say(Level::Warn, m); continue; }
            // Sem isto o proximo poll() diria que a IA mudou o arquivo.
            if let Ok(t) = std::fs::metadata(&path).and_then(|m| m.modified()) { d.stamps.insert(e.path.clone(), t); }
            d.issues = validate(&d.root, &d.scene);
            for c in self.code.iter_mut().filter(|c| c.path == e.path) { c.text = e.text.clone(); c.saved = e.text.clone(); c.error = None; }
            back.push(Edit { path: e.path, text: e.now, now: e.text });
        }
        back
    }
    pub fn can(&self) -> (bool, bool) { self.doc.as_ref().map(|d| (!d.undo.is_empty() || d.base.is_some(), !d.redo.is_empty())).unwrap_or_default() }

    /// Confere o disco quando o hub avisa que algo mudou (IA pelo MCP, outro programa, celular).
    /// Sem aviso, confere a cada 2 s por garantia; sem watcher, a cada 1/3 s como antes.
    pub fn poll(&mut self) {
        let Some(d) = &mut self.doc else { return };
        let mut notes = vec![];
        let l = d.live.get_or_insert_with(|| Live::start(&d.root, &mut notes));
        let news = l.rx.lock().unwrap().try_iter().count();
        let every = if l.watching { 2000 } else { 330 };
        if news == 0 && notes.is_empty() && d.polled.elapsed().as_millis() < every { return; }
        d.polled = Instant::now();
        d.flash.retain(|_, t| t.elapsed().as_secs_f32() < 2.5);
        let mut reload = vec![];
        d.scenes = ops::list_scenes(&d.root);
        d.files = list_files(&d.root);
        for f in d.files.clone() {
            let Ok(t) = std::fs::metadata(d.root.join(&f)).and_then(|m| m.modified()) else { continue };
            match d.stamps.insert(f.clone(), t) {
                Some(old) if old != t => { if f.ends_with(".rhai") { d.issues = validate(&d.root, &d.scene); } reload.push(f.clone()); notes.push((Level::Ai, format!("{f} mudou"))); }
                None => { d.issues = validate(&d.root, &d.scene); notes.push((Level::Ai, format!("{f} foi criado"))); }
                _ => {}
            }
        }
        let show = d.base.is_none() && d.absorb(&mut notes);
        // Script aberto que mudou no disco: recarrega se nao ha mudanca local; se ha, pergunta (codigo.conflito).
        for c in self.code.iter_mut().filter(|c| reload.contains(&c.path)) {
            let Ok(t) = std::fs::read_to_string(d.root.join(&c.path)) else { continue };
            if t == c.saved { continue; }
            if c.text == c.saved {
                notes.push((Level::Info, format!("A IA mudou {}", c.path)));
                c.error = forja_core::validate::syntax_error(&t);
                c.text = t.clone();
                c.saved = t;
            } else { c.conflict = Some(t); }
        }
        for (l, m) in notes { self.say(l, m); }
        if !reload.is_empty() { self.acts.push(Act::Files(reload)); }
        if show { if self.object().is_none() && self.born().is_none() { self.selected = None; } self.acts.push(Act::Show); }
    }
}
fn list_files(root: &Path) -> Vec<String> {
    fn walk(root: &Path, d: &Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let p = e.path();
            if e.file_name().to_string_lossy().starts_with('.') || p.extension().is_some_and(|x| x.to_string_lossy().starts_with("tmp")) { continue; }
            if p.is_dir() { walk(root, &p, out); } else if let Ok(r) = p.strip_prefix(root) { out.push(r.to_string_lossy().into()); }
        }
    }
    let mut v = vec![];
    for d in ["scripts", "models", "images", "sounds"] { walk(root, &root.join(d), &mut v); }
    v.sort();
    v
}
/// O que muda de uma cena para outra, por id.
struct Diff { add: Vec<String>, change: Vec<String>, remove: Vec<String> }
impl Diff {
    fn new(a: &Scene, b: &Scene) -> Self {
        let key = |o: &GameObject| serde_json::to_string(o).unwrap();
        let old: HashMap<&str, String> = a.objects.iter().map(|o| (o.id.as_str(), key(o))).collect();
        let mut d = Diff { add: vec![], change: vec![], remove: vec![] };
        for o in &b.objects { match old.get(o.id.as_str()) { None => d.add.push(o.id.clone()), Some(k) if *k != key(o) => d.change.push(o.id.clone()), _ => {} } }
        let new: std::collections::HashSet<&str> = b.objects.iter().map(|o| o.id.as_str()).collect();
        d.remove = a.objects.iter().filter(|o| !new.contains(o.id.as_str())).map(|o| o.id.clone()).collect();
        d
    }
    fn text(&self, create: &str) -> String {
        let names = |v: &[String]| if v.len() > 4 { format!("{} e mais {}", v[..4].join(", "), v.len() - 4) } else { v.join(", ") };
        let p: Vec<String> = [(create, &self.add), ("mudou", &self.change), ("removeu", &self.remove)].into_iter().filter(|(_, v)| !v.is_empty()).map(|(w, v)| format!("{w} {}", names(v))).collect();
        if p.is_empty() { "configurações".into() } else { p.join("; ") }
    }
    /// Nome antigo e novo, quando a unica troca de objetos foi um renomear: mesmo lugar na lista e mesmo conteudo.
    fn renamed(&self, a: &Scene, b: &Scene) -> Option<(String, String)> {
        let ([old], [new]) = (&self.remove[..], &self.add[..]) else { return None };
        let at = a.objects.iter().position(|o| &o.id == old)?;
        let (x, y) = (&a.objects[at], b.objects.get(at)?);
        (&y.id == new && serde_json::to_string(&x.components).ok() == serde_json::to_string(&y.components).ok() && x.position == y.position).then(|| (old.clone(), new.clone()))
    }
}
/// A cena como ela fica no disco.
fn text_of(s: &Scene) -> String { serde_json::to_string_pretty(s).unwrap() + "\n" }
impl Doc {
    /// Le a cena do disco se alguem de fora mudou. Com uma edicao em andamento, junta as duas e a de fora vira
    /// um passo de desfazer anterior. Devolve se a tela precisa remontar.
    fn absorb(&mut self, notes: &mut Vec<(Level, String)>) -> bool {
        let Ok(text) = std::fs::read_to_string(ops::scene_path(&self.root, &self.name).unwrap()) else { return false };
        if text == self.disk { return false; }
        self.disk = text.clone();
        let s = match serde_json::from_str::<Scene>(&text) {
            Ok(s) => s,
            Err(e) => { notes.push((Level::Error, format!("A cena no disco tem um erro e nao foi carregada: {e}"))); return false; }
        };
        let before = self.base.as_ref().map_or(&self.scene, |b| &b.0).clone();
        let diff = Diff::new(&before, &s);
        for i in diff.add.iter().chain(&diff.change) { self.flash.insert(i.clone(), Instant::now()); }
        notes.push((Level::Ai, format!("Cena alterada por fora: {}", diff.text("criou"))));
        match &mut self.base {
            Some(b) => { self.scene = forja_core::merge::scenes(&before, &self.scene, &s); b.0 = s; }
            None => self.scene = s,
        }
        self.push(before, vec![]);
        self.issues = validate(&self.root, &self.scene);
        true
    }
    fn push(&mut self, scene: Scene, files: Vec<Edit>) {
        self.undo.push(Step { scene, files });
        if self.undo.len() > 200 { self.undo.remove(0); }
        self.redo.clear();
    }
    pub fn open(root: &Path, scene: Option<&str>) -> Result<Doc, String> {
        let root = root.canonicalize().map_err(|e| format!("{}: {e}", root.display()))?;
        let project = ops::load_project(&root)?;
        let name = scene.unwrap_or(&project.start_scene).to_string();
        let scene = ops::load_scene(&root, &name)?;
        let disk = std::fs::read_to_string(ops::scene_path(&root, &name)?).map_err(|e| e.to_string())?;
        let files = list_files(&root);
        let stamps = files.iter().filter_map(|f| Some((f.clone(), std::fs::metadata(root.join(f)).ok()?.modified().ok()?))).collect();
        Ok(Doc { issues: validate(&root, &scene), scenes: ops::list_scenes(&root), files, project, name, scene, disk, undo: vec![], redo: vec![], base: None, stamps, polled: Instant::now(), flash: default(), live: None, root })
    }
    fn save(&mut self) -> Result<(), String> {
        // Guarda o que gravou, sem reler: uma mudanca da IA logo depois continua visivel para o absorb().
        let text = text_of(&self.scene);
        ops::write(&ops::scene_path(&self.root, &self.name)?, &text)?;
        self.disk = text;
        self.issues = validate(&self.root, &self.scene);
        Ok(())
    }
    pub fn free_id(&self, base: &str) -> String {
        let base = base.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_');
        let has = |s: &str| self.scene.objects.iter().any(|o| o.id == s);
        if !has(base) { return base.into(); }
        (2..).map(|n| format!("{base}_{n}")).find(|s| !has(s)).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(name: &str) -> Ed {
        let root = std::env::temp_dir().join(format!("forja-doc-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Doc", "com.teste.doc").unwrap();
        Ed { doc: Some(Doc::open(&root, None).unwrap()), ..Default::default() }
    }
    fn disk(ed: &Ed) -> Scene { ops::load_scene(&ed.doc.as_ref().unwrap().root, "main").unwrap() }
    /// A IA grava direto no disco.
    fn ai(ed: &Ed, v: serde_json::Value) {
        let mut s = disk(ed);
        ops::upsert(&mut s, &[v]).unwrap();
        ops::save_scene(&ed.doc.as_ref().unwrap().root, "main", &s).unwrap();
    }
    fn drag(ed: &mut Ed, x: f32) { ed.edit(|s| s.objects.iter_mut().find(|o| o.id == "ground").unwrap().position[0] = x); }
    /// (x do chao, existe a torre), conferindo que a tela e o disco dizem o mesmo.
    fn see(ed: &Ed) -> (f32, bool) {
        let of = |s: &Scene| (s.objects.iter().find(|o| o.id == "ground").unwrap().position[0], s.objects.iter().any(|o| o.id == "torre"));
        assert_eq!(of(&ed.doc.as_ref().unwrap().scene), of(&disk(ed)), "tela e disco diferentes");
        of(&disk(ed))
    }

    /// Tempo real: a mudanca da IA aparece na tela pelo hub, bem antes da conferida de 2 s.
    #[test]
    fn ai_change_shows_up_through_the_hub() {
        let mut ed = open("live");
        ed.poll();
        let root = ed.doc.as_ref().unwrap().root.clone();
        assert!(root.join(live::net::FILE).exists(), "servidor local aberto");
        std::thread::sleep(std::time::Duration::from_millis(150)); // o watcher comeca a ouvir
        ed.poll();
        let t = Instant::now();
        ai(&ed, serde_json::json!({"id": "torre"}));
        while !ed.doc.as_ref().unwrap().scene.objects.iter().any(|o| o.id == "torre") && t.elapsed().as_millis() < 1500 {
            std::thread::sleep(std::time::Duration::from_millis(5));
            ed.poll();
        }
        eprintln!("disco -> tela do editor: {:?}", t.elapsed());
        assert!(t.elapsed().as_millis() < 500, "demorou {:?}", t.elapsed());
        assert!(ed.doc.as_ref().unwrap().flash.contains_key("torre"));
        ed.doc = None;
        assert!(!root.join(live::net::FILE).exists(), "fechar o projeto fecha o servidor");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn edit_without_change_is_not_a_step() {
        let mut ed = open("vazio");
        drag(&mut ed, 3.0);
        ed.commit(true);
        ed.edit(|_| {});
        ed.step(true);
        assert_eq!(see(&ed).0, 0.0, "o desfazer pegou um passo vazio");
    }
    /// Com o jogo rodando da para editar e desfazer; o que ele criou so se ve, e o que destruiu some da lista.
    #[test]
    fn edit_while_playing() {
        let mut ed = open("jogando");
        ed.mode = Mode::Play;
        drag(&mut ed, 3.0);
        ed.commit(true);
        assert_eq!(see(&ed).0, 3.0);
        assert!(ed.acts.iter().any(|a| matches!(a, Act::Show)), "o jogo precisa receber a mudanca");
        ed.step(true);
        assert_eq!(see(&ed).0, 0.0);
        ed.live.born = vec![serde_json::from_value(serde_json::json!({"id": "moeda#1"})).unwrap()];
        ed.selected = Some("moeda#1".into());
        let n = disk(&ed).objects.len();
        crate::panels::hierarchy::delete(&mut ed);
        crate::panels::hierarchy::duplicate(&mut ed);
        assert_eq!((disk(&ed).objects.len(), ed.selected.as_deref()), (n, Some("moeda#1")));
    }
    #[test]
    fn log_follows_undo_and_redo() {
        let mut ed = open("registro");
        ed.selected = Some("ground".into());
        crate::panels::hierarchy::rename_object(&mut ed, "ground", "piso").unwrap();
        let last = |ed: &Ed| ed.log.last().unwrap().1.clone();
        ed.step(true);
        assert_eq!((last(&ed), ed.selected.as_deref()), ("Desfeito: \"piso\" voltou a se chamar \"ground\".".into(), Some("ground")));
        ed.step(false);
        assert_eq!((last(&ed), ed.selected.as_deref()), ("Refeito: \"ground\" agora se chama \"piso\".".into(), Some("piso")));
        ed.edit(|s| s.objects.retain(|o| o.id != "piso"));
        ed.commit(true);
        ed.step(true);
        assert_eq!(last(&ed), "Desfeito: voltou piso.");
    }
    #[test]
    fn ai_change_during_a_drag_survives() {
        let mut ed = open("junto");
        drag(&mut ed, 3.0);
        ai(&ed, serde_json::json!({"id": "torre"}));
        ed.commit(true);
        assert_eq!(see(&ed), (3.0, true));
        ed.step(true);
        assert_eq!(see(&ed), (0.0, true), "primeiro volta a minha");
        ed.step(true);
        assert_eq!(see(&ed), (0.0, false), "depois a da IA");
        ed.step(false);
        ed.step(false);
        assert_eq!(see(&ed), (3.0, true));
    }
    #[test]
    fn undo_does_not_erase_unseen_ai_change() {
        let mut ed = open("desfazer");
        drag(&mut ed, 3.0);
        ed.commit(true);
        ai(&ed, serde_json::json!({"id": "torre"}));
        ed.step(true);
        assert!(ed.doc.as_ref().unwrap().scene.objects.iter().any(|o| o.id == "torre"));
        assert_eq!(see(&ed), (3.0, true));
        ed.step(true);
        assert_eq!(see(&ed), (3.0, false));
        ed.step(true);
        assert_eq!(see(&ed), (0.0, false));
    }
}
