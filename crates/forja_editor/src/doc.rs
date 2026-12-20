//! O documento aberto: cena, selecao, desfazer e sincronia com o disco (onde a IA tambem escreve).
use bevy::prelude::*;
use crate::delta::Delta;
use forja_core::{GameObject, Project, Scene, live, ops, validate::{Issue, validate}};
use std::{collections::HashMap, path::{Path, PathBuf}, time::{Instant, SystemTime}};

#[derive(Clone, Copy, PartialEq)]
pub enum Mode { Edit, Play, Paused }
#[derive(Clone, Copy, PartialEq)]
pub enum Tab { Scene, Game, Code, Image }
#[derive(Clone, Copy, PartialEq)]
pub enum Tool { Move, Rotate, Scale }
#[derive(Clone, Copy, PartialEq)]
pub enum Level { Info, Ai, Ok, Warn, Error }
/// Pedido que precisa do mundo inteiro do motor.
/// `Nudge` poe um numero da transformacao direto no objeto vivo: (objeto, campo, eixo, valor).
/// `Probe` calcula o reflexo do lugar do objeto (botao Calcular do inspetor).
pub enum Act { Open(PathBuf), Scene(String), Show, Play, Pause, Stop, Files(Vec<String>), Nudge(String, &'static str, usize, f32), Restart(String), Probe(String) }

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

/// Um passo de desfazer: como voltar a cena (so o que mudou) e, quando for o caso, os scripts que mudaram junto.
struct Step { delta: Option<Delta>, files: Vec<Edit> }
/// Texto novo de um arquivo. So e gravado se o disco ainda tiver `now`, para nao apagar trabalho de ninguem.
pub struct Edit { pub path: String, pub text: String, pub now: String }

/// Resultado da conferencia em segundo plano: problemas da cena e dos dados do jogo.
type Checked = (Vec<Issue>, Vec<forja_core::data::Issue>);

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
    /// Problemas dos dados do jogo (`data/*.json`), com arquivo e linha
    pub data_issues: Vec<forja_core::data::Issue>,
    /// Validacao rodando em segundo plano (numa cena de 10 mil objetos leva ~40 ms) e se precisa de outra depois.
    checking: Option<std::sync::Mutex<std::sync::mpsc::Receiver<Checked>>>,
    check_again: bool,
    stamps: HashMap<String, SystemTime>,
    polled: Instant,
    /// Objetos que a IA acabou de mexer, para piscarem na tela
    pub flash: HashMap<String, Instant>,
    /// Tempo real: watcher, servidor local e assinatura do hub. Liga no primeiro poll() (so o app
    /// chama), para os testes que abrem o projeto de teste nao abrirem porta nem vigiarem a pasta.
    live: Option<Live>,
    /// Modo molde (U1, DESIGN_UNITY_PARITY §1.6): moldes abertos, de fora para dentro. A tela mostra o ultimo;
    /// cada um guarda o que havia antes dele (a cena ou o molde de fora) com o desfazer daquele nivel.
    molds: Vec<(String, Outer)>,
}
/// O nivel que ficou esperando enquanto um molde esta aberto.
struct Outer { scene: Scene, disk: String, undo: Vec<Step>, redo: Vec<Step>, selected: Option<String> }

/// Acorda o editor parado quando um trabalho em segundo plano termina. O app liga em `wake_on_hub`.
pub static WAKE: std::sync::OnceLock<Box<dyn Fn() + Send + Sync>> = std::sync::OnceLock::new();
/// Acorda o editor parado (por exemplo, quando a janela de escolher pasta devolve a resposta).
pub fn wake() { if let Some(w) = WAKE.get() { w(); } }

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
    /// Imagens abertas em abas (panels/image_view.rs) e a ativa
    pub images: Vec<String>,
    pub image_at: usize,
    pub log: Vec<(Level, String)>,
    pub acts: Vec<Act>,
    pub search: String,
    pub tree: crate::panels::hierarchy::Tree,
    /// Painel Build: alvo, build em andamento, log e checagem do ambiente
    pub build: crate::panels::build::Builds,
    /// Dialogo Configuracoes do projeto
    pub project: crate::panels::project::Form,
    pub new_name: String,
    /// Id do pacote escolhido na tela inicial; None = sai do nome (com.estudio.<nome>).
    pub new_bundle: Option<String>,
    pub recent: Vec<PathBuf>,
    pub show_ai: bool,
    /// Botao Previa dos efeitos na aba Cena (comeca desligado, LEVE) e se algum efeito esta simulando agora.
    pub preview: bool,
    /// Arquivos soltos na janela sendo trazidos para o projeto (import.rs).
    pub import: crate::import::Importing,
    pub previewing: bool,
    /// Previa so do objeto selecionado (chave no inspetor das particulas; comeca desligada).
    pub preview_one: bool,
    /// Som do jogo desligado no editor (alto-falante ao lado do Jogar; fica em ~/.forja/prefs.json).
    pub muted: bool,
    /// Jogando: o mouse arrasta os itens de tela em vez de tocar no jogo (botao Montar tela da aba Jogo)
    pub montar: bool,
    /// Seletor de idioma da aba Jogo
    pub idiomas: Idiomas,
    /// Luz calculada em andamento (botao das configuracoes da cena)
    pub assar: Option<crate::panels::light::Assando>,
    /// Model made from text being shaped in the Scene tab (panels/sculpt.rs)
    pub sculpt: crate::panels::sculpt::Sculpt,
    /// Texturas prontas para a placa de video, feitas em segundo plano
    pub textures: crate::textures::Textures,
    pub problems: bool,
    pub seen: (usize, usize),
    pub tx: std::sync::Mutex<std::sync::mpsc::Sender<Back>>,
    pub rx: std::sync::Mutex<std::sync::mpsc::Receiver<Back>>,
}
/// Idiomas do jogo como o motor ve, e o escolhido no seletor da aba Jogo. So vale no editor: nao muda o projeto nem
/// a escolha gravada do jogador.
#[derive(Default, Clone, Debug)]
pub struct Idiomas {
    /// Sobe a cada troca no motor (copia de `lang_gen`): so entao a lista e o atual sao copiados de novo
    pub geracao: u64,
    /// Idioma em uso no motor
    pub atual: String,
    pub todos: Vec<String>,
    /// None: "Do aparelho" (o do Mac ou o que o jogador gravou)
    pub escolhido: Option<String>,
    /// O motor esta num idioma forcado pelo seletor (voltar para "Do aparelho" desfaz)
    pub forcado: bool,
}
/// Resposta de um trabalho em segundo plano.
pub enum Back { Folder(PathBuf), NewAt(PathBuf) }

fn recent_file() -> PathBuf { PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".forja/recent.json") }
/// Quando cada projeto recente foi aberto (segundos desde 1970), para o "há 2 horas" da tela inicial.
fn opened_file() -> PathBuf { recent_file().with_file_name("recent-times.json") }
pub fn opened_at() -> std::collections::BTreeMap<PathBuf, u64> { std::fs::read(opened_file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }

impl Default for Ed {
    fn default() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        let recent: Vec<PathBuf> = std::fs::read(recent_file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Self { sculpt: default(), doc: None, selected: None, mode: Mode::Edit, live: default(), tab: Tab::Scene, tool: Tool::Move, device: 0, landscape: false, code: vec![], code_at: 0, images: vec![], image_at: 0, log: vec![], acts: vec![], search: String::new(), tree: default(), build: default(), project: default(),
            new_name: "Meu Jogo".into(), new_bundle: None, recent: unique(recent.into_iter().filter(|p| p.join("forja.json").is_file())), show_ai: false, preview: false, previewing: false, preview_one: false, muted: false, montar: false, idiomas: Idiomas { geracao: u64::MAX, ..default() }, assar: None, textures: default(), import: default(), problems: false, seen: (0, 0), tx: tx.into(), rx: rx.into() }
    }
}
/// Recentes sem repetir o mesmo projeto aberto por caminhos diferentes.
fn unique(list: impl Iterator<Item = PathBuf>) -> Vec<PathBuf> {
    let mut seen = vec![];
    list.filter(|p| { let k = p.canonicalize().unwrap_or_else(|_| p.clone()); let new = !seen.contains(&k); seen.push(k); new }).collect()
}
impl Ed {
    /// Id do pacote do jogo novo: o que a pessoa digitou ou com.estudio.<nome sem acento>.
    pub fn new_bundle_id(&self) -> String {
        self.new_bundle.clone().unwrap_or_else(|| { let s = crate::app::plain(&self.new_name); format!("com.estudio.{}", if s.is_empty() { "jogo" } else { &s }) })
    }
    pub fn say(&mut self, l: Level, m: impl Into<String>) {
        // Engine errors come in English; the catalog (`cli.*`) gives the editor's language.
        let m = m.into();
        let m = if matches!(l, Level::Error | Level::Warn) { crate::engine::cli(&m).into_owned() } else { m };
        self.log.push((l, m));
        if self.log.len() > 500 { self.log.remove(0); }
    }
    pub fn remember(&mut self, p: &Path) {
        // Mesmo projeto por caminhos diferentes ("x/../jogo") vira uma linha so na tela inicial.
        let p = p.canonicalize().unwrap_or_else(|_| p.into());
        self.recent.retain(|x| x.canonicalize().unwrap_or_else(|_| x.clone()) != p);
        self.recent.insert(0, p.clone());
        self.recent.truncate(8);
        let _ = ops::write(&recent_file(), &serde_json::to_string(&self.recent).unwrap());
        let mut t = opened_at();
        t.retain(|k, _| self.recent.contains(k));
        t.insert(p, std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()));
        let _ = ops::write(&opened_file(), &serde_json::to_string(&t).unwrap());
    }
    /// Tira um projeto da lista de recentes (a pasta continua no disco).
    pub fn forget(&mut self, p: &Path) {
        self.recent.retain(|x| x != p);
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
    /// Passos que o desfazer tem agora (autoteste).
    pub fn steps(&self) -> usize { self.doc.as_ref().map_or(0, |d| d.undo.len()) }
    /// Arrasto parado no meio: o passo de desfazer continua aberto ate a pessoa soltar.
    pub fn hold(&mut self) { if let Some(d) = &mut self.doc && let Some(b) = &mut d.base { b.1 = Instant::now(); } }
    pub fn edit_quiet(&mut self, f: impl FnOnce(&mut Scene)) { let n = self.acts.len(); self.edit(f); self.acts.truncate(n); }
    pub fn commit(&mut self, force: bool) {
        let Some(d) = &mut self.doc else { return };
        if !force && d.base.as_ref().is_none_or(|b| b.1.elapsed().as_millis() < 350) { return; }
        if d.base.is_none() { return; }
        let mut notes = vec![];
        let show = d.absorb(&mut notes);
        let (old, _) = d.base.take().unwrap();
        // Arrastar e voltar ao mesmo lugar nao vira um passo vazio de desfazer.
        if let Some(delta) = Delta::new(&old, &d.scene) {
            d.push(Some(delta), vec![]);
            if let Err(e) = d.save() { notes.push((Level::Error, e)); }
        }
        for (l, m) in notes { self.say(l, m); }
        if show { self.acts.push(Act::Show); }
    }
    /// Traz agora o que a IA gravou e o poll() ainda nao viu. Salvar sem isto apagaria o trabalho dela.
    pub fn catch_up(&mut self) -> bool {
        let Some(d) = &mut self.doc else { return false };
        let mut notes = vec![];
        let show = d.absorb(&mut notes);
        for (l, m) in notes { self.say(l, m); }
        if show { self.acts.push(Act::Show); }
        show
    }
    pub fn step(&mut self, back: bool) {
        crate::panels::sculpt::flush(self);
        self.commit(true);
        // A pessoa pediu para desfazer algo que ja via, nao a mudanca que chegou agora.
        if self.catch_up() { self.say(Level::Info, "A cena acabou de mudar por fora. Desfaça de novo se quiser voltar essa mudança."); return; }
        let Some(d) = &mut self.doc else { return };
        let (from, to) = if back { (&mut d.undo, &mut d.redo) } else { (&mut d.redo, &mut d.undo) };
        let Some(s) = from.pop() else { return };
        let at = to.len();
        let name = s.delta.as_ref().and_then(|x| x.renamed(&d.scene));
        // O registro acompanha a cena: sem isto ele continuaria mostrando so o nome que foi desfeito.
        let what = match (&name, &s.delta) {
            (Some((old, new)), _) => format!("\"{old}\" {} \"{new}\"", if back { "voltou a se chamar" } else { "agora se chama" }),
            (None, None) if s.files.iter().all(|f| f.path.ends_with(".sculta")) => "o modelo".into(),
            (None, None) => "scripts".into(),
            (None, Some(x)) => x.diff(&d.scene).text(if back { "voltou" } else { "criou" }),
        };
        let delta = s.delta.map(|x| x.apply(&mut d.scene));
        to.push(Step { delta, files: vec![] });
        // Arquivos antes da cena: a cena no disco guarda as copias de moldes comparadas com o arquivo do molde,
        // entao o molde precisa ja estar como volta (desfazer "Aplicar no molde").
        let files = self.write_files(s.files);
        let d = self.doc.as_mut().unwrap();
        let r = d.save();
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
        let delta = Delta::new(&old, &d.scene);
        d.push(delta, back);
        if let Err(e) = d.save() { self.say(Level::Error, e); }
        self.acts.push(Act::Show);
        n
    }
    /// Abre o molde para editar (§1.6): a aba Cena mostra so ele e cada mudanca grava o arquivo. Jogando, para antes.
    pub fn open_mold(&mut self, name: &str) {
        if self.doc.is_none() { return; }
        if self.mode != Mode::Edit { self.acts.push(Act::Stop); }
        self.commit(true);
        self.catch_up();
        let sel = self.selected.take();
        let d = self.doc.as_mut().unwrap();
        match d.enter_mold(name, sel.clone()) {
            Ok(()) => { self.tab = Tab::Scene; self.acts.push(Act::Show); }
            Err(e) => { self.selected = sel; self.say(Level::Error, crate::engine::cli(&e).into_owned()); }
        }
    }
    /// Volta da edicao do molde (um nivel, ou todos com `all`): a selecao de antes volta junto.
    pub fn close_mold(&mut self, all: bool) {
        self.commit(true);
        loop {
            let Some(d) = &mut self.doc else { return };
            let Some(sel) = d.leave_mold() else { break };
            self.selected = sel;
            if !all { break; }
        }
        if self.object().is_none() { self.selected = None; }
        self.acts.push(Act::Show);
    }
    /// Mudanca que o forja_core faz gravando arquivos de molde (criar, aplicar): a cena e os arquivos viram um passo so
    /// de desfazer. `f` recebe a pasta do projeto e uma copia da cena; num erro, nada muda na tela.
    pub fn edit_prefabs(&mut self, f: impl FnOnce(&Path, &mut Scene) -> Result<Vec<PathBuf>, String>) -> Result<Vec<PathBuf>, String> {
        if self.doc.is_none() { return Ok(vec![]); }
        self.commit(true);
        self.catch_up();
        let d = self.doc.as_mut().unwrap();
        let dir = d.root.join(forja_core::prefab::DIR);
        let before: HashMap<PathBuf, String> = std::fs::read_dir(&dir).into_iter().flatten().flatten().filter_map(|e| Some((e.path(), std::fs::read_to_string(e.path()).ok()?))).collect();
        let mut s = d.scene.clone();
        let written = f(&d.root, &mut s)?;
        let mut back = vec![];
        for p in &written {
            let rel = p.strip_prefix(&d.root).unwrap_or(p).to_string_lossy().into_owned();
            let now = std::fs::read_to_string(p).unwrap_or_default();
            if let Ok(t) = std::fs::metadata(p).and_then(|m| m.modified()) { d.stamps.insert(rel.clone(), t); }
            back.push(Edit { path: rel, text: before.get(p).cloned().unwrap_or_default(), now });
        }
        d.files = list_files(&d.root);
        let delta = Delta::new(&d.scene, &s);
        d.scene = s;
        d.push(delta, back);
        if let Err(e) = d.save() { self.say(Level::Error, e); }
        self.acts.push(Act::Show);
        Ok(written)
    }
    /// Builds a model made from text and puts its `.glb` on the screen (scene and running game). The text is not saved
    /// here: a drag shows the model before the person lets go (panels/sculpt.rs).
    pub fn show_sculpt(&mut self, path: &str, text: &str) -> Result<(), String> {
        let built = self.sculpt.build(text)?;
        let Some(d) = &mut self.doc else { return Ok(()) };
        let (glb, changed) = forja_import::sculpt::write_glb(&d.root, path, &built)?;
        // Without this the next poll() would say that the AI changed the file. A file nobody saw yet is loaded too.
        let now = std::fs::metadata(d.root.join(&glb)).and_then(|m| m.modified()).ok();
        let seen = now.is_some() && now.and_then(|t| d.stamps.insert(glb.clone(), t)) == now;
        if changed || !seen { self.acts.push(Act::Files(vec![glb])); }
        Ok(())
    }
    /// Grava os textos e devolve como voltar atras. Pula, com aviso, o arquivo que mudou nesse meio tempo.
    fn write_files(&mut self, files: Vec<Edit>) -> Vec<Edit> {
        let (mut back, mut models) = (vec![], vec![]);
        for e in files {
            let Some(d) = &mut self.doc else { break };
            let path = d.root.join(&e.path);
            let typing = self.code.iter().any(|c| c.path == e.path && c.text != c.saved);
            // Texto vazio num molde = o arquivo nao existia antes (desfazer "Criar molde"): apaga.
            let gone = e.text.is_empty() && e.path.ends_with(forja_core::prefab::EXT);
            let err = if typing || std::fs::read_to_string(&path).ok().as_ref() != Some(&e.now) { Some(format!("{} tem mudanças mais novas e ficou como estava.", e.path)) }
                else if gone { std::fs::remove_file(&path).err().map(|x| x.to_string()) } else { ops::write(&path, &e.text).err() };
            if let Some(m) = err { self.say(Level::Warn, m); continue; }
            // Sem isto o proximo poll() diria que a IA mudou o arquivo.
            match std::fs::metadata(&path).and_then(|m| m.modified()) { Ok(t) => { d.stamps.insert(e.path.clone(), t); } Err(_) => { d.stamps.remove(&e.path); } }
            d.recheck();
            for c in self.code.iter_mut().filter(|c| c.path == e.path) { c.text = e.text.clone(); c.saved = e.text.clone(); c.error = None; }
            if e.path.ends_with(".sculta") { models.push((e.path.clone(), e.text.clone())); }
            back.push(Edit { path: e.path, text: e.now, now: e.text });
        }
        // The .glb always follows the text, also when the person undoes.
        for (p, t) in models { if let Err(e) = self.show_sculpt(&p, &t) { self.say(Level::Error, format!("{p}: {e}")); } }
        back
    }
    pub fn can(&self) -> (bool, bool) { self.doc.as_ref().map(|d| (!d.undo.is_empty() || d.base.is_some(), !d.redo.is_empty())).unwrap_or_default() }

    /// Confere o disco quando o hub avisa que algo mudou (IA pelo MCP, outro programa, celular).
    /// Sem aviso, confere a cada 2 s por garantia; sem watcher, a cada 1/3 s como antes.
    pub fn poll(&mut self) {
        let Some(d) = &mut self.doc else { return };
        let mut notes = vec![];
        d.checked();
        let l = d.live.get_or_insert_with(|| Live::start(&d.root, &mut notes));
        let mut news = 0;
        // Mensagens do jogo no celular (modo de teste) vao para o Console marcadas [phone] (o mesmo nome do app de teste no hub).
        for p in l.rx.lock().unwrap().try_iter() {
            news += 1;
            if let live::Change::Asset { path } = &p.change && crate::textures::matters(path) { self.textures.soon(5); }
            if let live::Change::Log { level, text } = &p.change {
                let lv = match level.as_str() { "error" => Level::Error, "warn" => Level::Warn, _ => Level::Info };
                notes.push((lv, format!("[phone] {text}")));
            }
        }
        let every = if l.watching { 2000 } else { 330 };
        if news == 0 && notes.is_empty() && d.polled.elapsed().as_millis() < every { return; }
        d.polled = Instant::now();
        d.flash.retain(|_, t| t.elapsed().as_secs_f32() < 2.5);
        let (mut reload, mut check, mut molds, mut models) = (vec![], false, false, vec![]);
        d.scenes = ops::list_scenes(&d.root);
        d.files = list_files(&d.root);
        for f in d.files.clone() {
            let Ok(t) = std::fs::metadata(d.root.join(&f)).and_then(|m| m.modified()) else { continue };
            let known = d.stamps.insert(f.clone(), t);
            if known != Some(t) && f.ends_with(".sculta") { models.push(f.clone()); }
            match known {
                Some(old) if old != t => { check |= f.ends_with(".rhai") || f.ends_with(".wgsl") || f.starts_with(forja_core::data::DIR); molds |= f.starts_with(forja_core::prefab::DIR); reload.push(f.clone()); if !from_text(&d.files, &f) { notes.push((Level::Ai, format!("{f} mudou"))); } }
                None => { check = true; if !from_text(&d.files, &f) { notes.push((Level::Ai, format!("{f} foi criado"))); } }
                _ => {}
            }
        }
        if check { d.recheck(); }
        let mut show = d.base.is_none() && d.absorb(&mut notes);
        // Um molde mudou por fora (IA, outro editor): as copias da cena seguem o arquivo. Sem edicao em andamento a
        // tela e o disco sao a mesma cena, entao basta ler de novo.
        if molds && d.base.is_none() && d.molds.is_empty() && let Ok(s) = ops::parse_scene(&d.root, &d.disk) && s != d.scene { d.scene = s; d.recheck(); show = true; }
        // Script aberto que mudou no disco: recarrega se nao ha mudanca local; se ha, pergunta (codigo.conflito).
        for c in self.code.iter_mut().filter(|c| reload.contains(&c.path)) {
            let Ok(t) = std::fs::read_to_string(d.root.join(&c.path)) else { continue };
            if t == c.saved { continue; }
            if c.text == c.saved {
                notes.push((Level::Info, format!("A IA mudou {}", c.path)));
                c.error = crate::panels::code::text_error(&c.path, &t);
                c.text = t.clone();
                c.saved = t;
            } else { c.conflict = Some(t); }
        }
        for (l, m) in notes { self.say(l, m); }
        if !reload.is_empty() { self.acts.push(Act::Files(reload)); }
        // Text of a model written by the AI or by another program: the model follows it.
        for f in models {
            let Some(text) = self.doc.as_ref().and_then(|d| std::fs::read_to_string(d.root.join(&f)).ok()) else { continue };
            if let Err(e) = self.show_sculpt(&f, &text) { self.say(Level::Error, format!("{f}: {e}")); }
        }
        if show { if self.object().is_none() && self.born().is_none() { self.selected = None; } self.acts.push(Act::Show); }
    }
}
/// A model that a text of the project builds: the Console only speaks of the text.
fn from_text(files: &[String], f: &str) -> bool { f.strip_suffix(".glb").is_some_and(|s| files.iter().any(|x| x.strip_suffix(".sculta") == Some(s))) }
fn list_files(root: &Path) -> Vec<String> {
    fn walk(root: &Path, d: &Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let p = e.path();
            if e.file_name().to_string_lossy().starts_with('.') || p.extension().is_some_and(|x| x.to_string_lossy().starts_with("tmp")) { continue; }
            if p.is_dir() { walk(root, &p, out); } else if let Ok(r) = p.strip_prefix(root) { out.push(r.to_string_lossy().into()); }
        }
    }
    let mut v = vec![];
    for d in ["scripts", "models", "images", "sounds", forja_core::data::DIR, forja_core::prefab::DIR] { walk(root, &root.join(d), &mut v); }
    v.sort();
    v
}
/// A cena como ela fica no disco: as copias de moldes guardam so a raiz e o que mudou (forja_core).
fn text_of(root: &Path, s: &Scene) -> Result<String, String> { ops::scene_text(root, s) }
impl Doc {
    /// Le a cena do disco se alguem de fora mudou. Com uma edicao em andamento, junta as duas e a de fora vira
    /// um passo de desfazer anterior. Devolve se a tela precisa remontar.
    fn absorb(&mut self, notes: &mut Vec<(Level, String)>) -> bool {
        // Com um molde aberto a tela e o molde: a cena do disco e conferida ao voltar.
        if !self.molds.is_empty() { return false; }
        let Ok(text) = std::fs::read_to_string(ops::scene_path(&self.root, &self.name).unwrap()) else { return false };
        if text == self.disk { return false; }
        // Sem ler a cena, o texto continua "nao visto": o save() se recusa a gravar por cima dele.
        let s = match ops::parse_scene(&self.root, &text) {
            Ok(s) => s,
            Err(e) => { notes.push((Level::Error, format!("A cena no disco tem um erro e nao foi carregada: {e}{}", if e.to_string().contains("unknown field") { ". O editor pode estar mais velho que a cena: feche e abra de novo." } else { "" }))); return false; }
        };
        self.disk = text.clone();
        let before = self.base.as_ref().map_or(&self.scene, |b| &b.0);
        // So o texto mudou (espacos, ordem das chaves): nada para mostrar nem desfazer.
        let Some(delta) = Delta::new(before, &s) else { return false };
        let diff = delta.forward(&s);
        for i in diff.add.iter().chain(&diff.change) { self.flash.insert(i.clone(), Instant::now()); }
        notes.push((Level::Ai, format!("Cena alterada por fora: {}", diff.text("criou"))));
        match self.base.as_ref().map(|b| forja_core::merge::try_scenes(&b.0, &self.scene, &s)) {
            Some(Some(m)) => { self.scene = m; if let Some(b) = &mut self.base { b.0 = s; } }
            // As duas mudancas nao cabem juntas: fica a do disco, e a da pessoa vai para uma copia (nada se perde).
            Some(None) => {
                match self.keep_copy() { Ok(p) => notes.push((Level::Warn, format!("A cena mudou por fora enquanto você editava, e as duas mudanças não cabem juntas. Fiquei com a do disco; a sua está em {p}."))), Err(e) => notes.push((Level::Error, e)) }
                self.scene = s.clone();
                if let Some(b) = &mut self.base { b.0 = s; }
            }
            None => self.scene = s,
        }
        self.push(Some(delta), vec![]);
        self.recheck();
        true
    }
    fn push(&mut self, delta: Option<Delta>, files: Vec<Edit>) {
        if delta.is_none() && files.is_empty() { return; }
        self.undo.push(Step { delta, files });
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
        let mut d = Doc { issues: vec![], data_issues: vec![], checking: None, check_again: false, scenes: ops::list_scenes(&root), files, project, name, scene, disk, undo: vec![], redo: vec![], base: None, stamps, polled: Instant::now(), flash: default(), live: None, molds: vec![], root };
        d.recheck();
        Ok(d)
    }
    /// Valida a cena em segundo plano; o resultado chega em `checked()`. Pedido no meio de outra roda logo depois.
    fn recheck(&mut self) {
        if self.checking.is_some() { self.check_again = true; return; }
        let (tx, rx) = std::sync::mpsc::channel();
        let (root, scene) = (self.root.clone(), self.scene.clone());
        let spawned = std::thread::Builder::new().name("forja-validar".into()).spawn(move || {
            // Os dados do jogo vao junto: com 80 itens a conferencia leva menos de 10 ms.
            if tx.send((validate(&root, &scene), forja_core::data::check(&root))).is_ok() && let Some(w) = WAKE.get() { w(); }
        });
        match spawned { Ok(_) => self.checking = Some(rx.into()), Err(_) => (self.issues, self.data_issues) = (validate(&self.root, &self.scene), forja_core::data::check(&self.root)) }
    }
    /// Pega o resultado da validacao, se ja chegou.
    pub(crate) fn checked(&mut self) {
        let Some(rx) = &self.checking else { return };
        let got = rx.lock().map(|r| r.try_recv());
        match got.unwrap_or(Err(std::sync::mpsc::TryRecvError::Disconnected)) {
            Ok((v, dados)) => (self.issues, self.data_issues) = (v, dados),
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {}
        }
        self.checking = None;
        if std::mem::take(&mut self.check_again) { self.recheck(); }
    }
    fn save(&mut self) -> Result<(), String> {
        // Modo molde: cada mudanca grava o arquivo do molde (as copias da cena seguem ao voltar).
        if let Some((name, _)) = self.molds.last() {
            let f = forja_core::prefab::save(&self.root, name, &self.scene.objects, &mut [])?;
            let rel = f.strip_prefix(&self.root).unwrap_or(&f).to_string_lossy().into_owned();
            if let Ok(t) = std::fs::metadata(&f).and_then(|m| m.modified()) { self.stamps.insert(rel, t); }
            self.recheck();
            return Ok(());
        }
        // Guarda o que gravou, sem reler: uma mudanca da IA logo depois continua visivel para o absorb().
        let text = text_of(&self.root, &self.scene)?;
        let path = ops::scene_path(&self.root, &self.name)?;
        // O disco mudou e o editor nao conseguiu ler nem juntar (cena com erro ou de um editor mais novo):
        // nao grava por cima. A versao da tela vai para uma copia.
        if std::fs::read_to_string(&path).is_ok_and(|now| now != self.disk) {
            let p = self.keep_copy()?;
            return Err(format!("A cena \"{}\" mudou no disco e o editor não conseguiu juntar com a sua mudança. Não gravei por cima; a sua versão está em {p}.", self.name));
        }
        ops::write(&path, &text)?;
        self.disk = text;
        self.recheck();
        Ok(())
    }
    /// Molde aberto na tela agora (o de dentro, num aninhado), e todos de fora para dentro.
    pub fn mold(&self) -> Option<&str> { self.molds.last().map(|m| m.0.as_str()) }
    pub fn mold_path(&self) -> Vec<&str> { self.molds.iter().map(|m| m.0.as_str()).collect() }
    /// Abre o molde na tela. Quem chama ja gravou a mudanca em andamento.
    fn enter_mold(&mut self, name: &str, selected: Option<String>) -> Result<(), String> {
        let s = forja_core::prefab::open(&self.root, name)?;
        let outer = Outer { scene: std::mem::replace(&mut self.scene, s), disk: self.disk.clone(), undo: std::mem::take(&mut self.undo), redo: std::mem::take(&mut self.redo), selected };
        self.molds.push((name.to_string(), outer));
        self.recheck();
        Ok(())
    }
    /// Volta um nivel. O nivel de fora e lido de novo: as copias dele seguem o molde que acabou de mudar.
    fn leave_mold(&mut self) -> Option<Option<String>> {
        let (_, o) = self.molds.pop()?;
        (self.disk, self.undo, self.redo) = (o.disk, o.undo, o.redo);
        let fresh = match self.molds.last() { Some((n, _)) => forja_core::prefab::open(&self.root, n), None => ops::parse_scene(&self.root, &self.disk) };
        self.scene = fresh.unwrap_or(o.scene);
        self.recheck();
        Some(o.selected)
    }
    /// Copia da cena da tela, para nao perder a mudanca da pessoa num conflito com o disco.
    fn keep_copy(&self) -> Result<String, String> {
        let p = self.root.join(".forja/conflitos").join(format!("{}.editor.scene.json", self.name));
        // Sem conseguir compactar (molde quebrado), a copia vai expandida: o importante e nao perder nada.
        let text = text_of(&self.root, &self.scene).unwrap_or_else(|_| serde_json::to_string_pretty(&self.scene).unwrap_or_default() + "\n");
        ops::write(&p, &text)?;
        Ok(p.strip_prefix(&self.root).unwrap_or(&p).display().to_string())
    }
    /// Files this editor just wrote: known from now on, so poll() does not announce them as made by someone else.
    pub fn adopt(&mut self) {
        self.files = list_files(&self.root);
        for f in self.files.clone() { if !self.stamps.contains_key(&f) && let Ok(t) = std::fs::metadata(self.root.join(&f)).and_then(|m| m.modified()) { self.stamps.insert(f, t); } }
    }
    /// Quando o vigia de arquivos viu o arquivo mudar pela ultima vez (sem ir ao disco).
    pub fn stamp(&self, f: &str) -> Option<std::time::SystemTime> { self.stamps.get(f).copied() }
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

    /// Projetos grandes (docs/LIGHTWEIGHT.md): custo das acoes do editor numa cena de 10 mil objetos.
    /// `cargo test --release -p forja_editor grande -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn grande() {
        let root = std::env::temp_dir().join(format!("forja-doc-grande-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        forja_core::bench::write_project(&root, forja_core::bench::Stress { objects: 10_000, bodies: 600, scripts: 300 }).unwrap();
        let ms = |t: Instant| t.elapsed().as_secs_f64() * 1000.0;
        let t = Instant::now();
        let mut ed = Ed { doc: Some(Doc::open(&root, None).unwrap()), ..Default::default() };
        eprintln!("grande: abrir {:.1} ms", ms(t));
        let drag = |ed: &mut Ed, x: f32| ed.edit(|s| s.objects.iter_mut().find(|o| o.id == "prop_5000").unwrap().position[0] = x);
        let t = Instant::now();
        drag(&mut ed, 1.0);
        let first = ms(t);
        let t = Instant::now();
        for i in 0..10 { drag(&mut ed, i as f32); }
        eprintln!("grande: arrastar, 1o quadro {first:.1} ms, depois {:.2} ms/quadro", ms(t) / 10.0);
        let t = Instant::now();
        ed.commit(true);
        eprintln!("grande: soltar (passo + gravar) {:.1} ms", ms(t));
        let t = Instant::now();
        ed.step(true);
        eprintln!("grande: desfazer {:.1} ms", ms(t));
        let t = Instant::now();
        ed.step(false);
        eprintln!("grande: refazer {:.1} ms", ms(t));
        let rss = || std::process::Command::new("ps").args(["-o", "rss=", "-p", &std::process::id().to_string()]).output().ok()
            .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<f64>().ok()).unwrap_or(0.0) / 1024.0;
        let m = rss();
        for _ in 0..50 { drag(&mut ed, 2.0); ed.commit(true); drag(&mut ed, 3.0); ed.commit(true); }
        eprintln!("grande: memoria de 100 passos de desfazer {:.0} MB", rss() - m);
        let d = ed.doc.as_mut().unwrap();
        let t = Instant::now();
        let _ = validate(&d.root, &d.scene);
        eprintln!("grande:   validate {:.1} ms", ms(t));
        let t = Instant::now();
        let txt = text_of(&d.root, &d.scene).unwrap();
        eprintln!("grande:   texto da cena {:.1} ms ({:.1} MB)", ms(t), txt.len() as f64 / 1e6);
        let t = Instant::now();
        let c = d.scene.clone();
        eprintln!("grande:   copia da cena {:.1} ms", ms(t));
        let t = Instant::now();
        let _ = Delta::new(&c, &d.scene);
        eprintln!("grande:   Delta::new {:.1} ms", ms(t));
        d.live = Some(Live { rx: std::sync::mpsc::channel().1.into(), watching: true, _watch: None, _net: None });
        d.polled = Instant::now() - std::time::Duration::from_secs(5);
        let t = Instant::now();
        ed.poll();
        eprintln!("grande: conferida do disco sem mudanca {:.1} ms", ms(t));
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
    /// Jogar (commit forcado) sem edicao propria pendente: a cena mudada no disco fica, nada volta a versao velha.
    #[test]
    fn play_keeps_newer_disk_scene() {
        let mut ed = open("jogar-disco");
        ai(&ed, serde_json::json!({"id": "camera", "components": {"camera": {"fov": 60.0, "follow_speed": 5.0}}}));
        ed.commit(true);
        ed.catch_up();
        let cam = |s: &Scene| s.objects.iter().find(|o| o.id == "camera").and_then(|o| o.components.camera.as_ref()).map(|c| (c.fov, c.follow_speed));
        assert_eq!(cam(&disk(&ed)), Some((60.0, 5.0)));
        assert_eq!(cam(&ed.doc.as_ref().unwrap().scene), Some((60.0, 5.0)), "o Jogar usa a cena nova");
    }
    /// A cena no disco veio de um editor mais novo (campo que este nao conhece) e a pessoa tinha uma mudanca:
    /// Jogar nao grava a versao velha por cima, e a mudanca da pessoa vai para uma copia.
    #[test]
    fn play_never_overwrites_a_scene_it_cannot_read() {
        let mut ed = open("jogar-novo");
        drag(&mut ed, 3.0);
        let path = ed.doc.as_ref().unwrap().root.join("scenes/main.scene.json");
        let newer = std::fs::read_to_string(&path).unwrap().replacen("\"follow_speed\"", "\"campo_novo\": 1, \"follow_speed\"", 1);
        let newer = if newer.contains("campo_novo") { newer } else { newer.replacen("\"objects\": [", "\"objects\": [{\"id\": \"x\", \"campo_novo\": 1},", 1) };
        std::fs::write(&path, &newer).unwrap();
        ed.commit(true);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), newer, "o disco ficou como a IA deixou");
        let copy = ed.doc.as_ref().unwrap().root.join(".forja/conflitos/main.editor.scene.json");
        let mine: Scene = serde_json::from_str(&std::fs::read_to_string(copy).unwrap()).unwrap();
        assert_eq!(mine.objects.iter().find(|o| o.id == "ground").unwrap().position[0], 3.0, "a mudanca da pessoa nao se perdeu");
        assert!(ed.log.iter().any(|(l, m)| *l == Level::Error && m.contains("Não gravei por cima")));
    }
    /// Edicao dos dois lados no mesmo objeto (a pessoa mexeu na camera, a IA tambem): as duas ficam.
    #[test]
    fn play_keeps_both_sides_on_the_same_object() {
        let mut ed = open("jogar-dois");
        ai(&ed, serde_json::json!({"id": "camera", "components": {"camera": {"fov": 90.0}}}));
        ed.poll();
        ed.edit(|s| s.objects.iter_mut().find(|o| o.id == "camera").unwrap().position[1] = 7.0);
        ai(&ed, serde_json::json!({"id": "camera", "components": {"camera": {"fov": 60.0, "follow_speed": 5.0}}}));
        ed.commit(true);
        let s = disk(&ed);
        let c = s.objects.iter().find(|o| o.id == "camera").unwrap();
        assert_eq!(c.position[1], 7.0, "a edicao da pessoa ficou");
        assert_eq!(c.components.camera.as_ref().map(|c| (c.fov, c.follow_speed)), Some((60.0, 5.0)), "a da IA tambem");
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
