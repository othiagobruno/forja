//! O app aberto: le os arquivos do projeto, executa o que a interface pede e monta os paineis na janela.
use crate::{doc::*, panels::{ai::ai_window, code::{code, save_all, save_code}, console::console, hierarchy::{delete, duplicate, tree}, inspector::inspect, toolbar::{tabs, toolbar}, viewport, welcome::welcome}, theme::{self, *}};
use bevy::{asset::io::{AssetReader, AssetReaderError, PathStream, Reader, VecReader}, prelude::*, winit::WinitSettings};
use bevy_egui::{EguiContext, PrimaryEguiContext, egui};
use forja_core::ops;
use forja_runtime::{DiskRoot, EditMode, Flow, script};
use serde_json::Value;
use std::{path::{Path, PathBuf}, sync::RwLock};

/// Pasta do projeto aberto. Os arquivos do jogo sao lidos daqui, e ela pode mudar com o app aberto.
static ROOT: RwLock<Option<PathBuf>> = RwLock::new(None);
pub struct ProjectReader;
impl ProjectReader {
    fn file(p: &Path) -> Result<VecReader, AssetReaderError> {
        let Some(r) = ROOT.read().unwrap().clone() else { return Err(AssetReaderError::NotFound(p.into())) };
        match std::fs::read(r.join(p)) {
            Ok(b) => Ok(VecReader::new(b)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(AssetReaderError::NotFound(p.into())),
            Err(e) => Err(e.into()),
        }
    }
}
impl AssetReader for ProjectReader {
    async fn read<'a>(&'a self, p: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> { Self::file(p) }
    async fn read_meta<'a>(&'a self, p: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> { Err::<VecReader, _>(AssetReaderError::NotFound(p.into())) }
    async fn read_directory<'a>(&'a self, p: &'a Path) -> Result<Box<PathStream>, AssetReaderError> { Err(AssetReaderError::NotFound(p.into())) }
    async fn is_directory<'a>(&'a self, _: &'a Path) -> Result<bool, AssetReaderError> { Ok(false) }
}

/// Executa o que a interface pediu e acompanha o disco, o jogo e os trabalhos em segundo plano.
pub fn work(world: &mut World) {
    let mut ed = world.remove_resource::<Ed>().unwrap();
    let backs: Vec<Back> = ed.rx.lock().unwrap().try_iter().collect();
    for b in backs {
        match b {
            Back::Folder(p) => ed.acts.push(Act::Open(p)),
            Back::NewAt(p) => {
                let slug: String = plain(&ed.new_name);
                let dir = p.join(if slug.is_empty() { "jogo" } else { &slug });
                match ops::create_project(&dir, ed.new_name.trim(), &format!("com.estudio.{}", if slug.is_empty() { "jogo" } else { &slug })) { Ok(()) => ed.acts.push(Act::Open(dir)), Err(e) => ed.say(Level::Error, e) }
            }
            Back::Built(r) => { ed.busy = None; match r { Ok(m) => ed.say(Level::Ok, m), Err(e) => ed.say(Level::Error, e) } }
        }
    }
    ed.commit(false);
    ed.poll();
    let mut show = false;
    for a in std::mem::take(&mut ed.acts) {
        match a {
            Act::Open(p) => match Doc::open(&p, None) {
                Ok(d) => {
                    // Salva os scripts do projeto antigo antes de trocar a raiz.
                    save_all(&mut ed);
                    stop(world, &mut ed);
                    *ROOT.write().unwrap() = Some(d.root.clone());
                    world.insert_resource(DiskRoot(d.root.clone()));
                    ed.remember(&d.root.clone());
                    ed.say(Level::Info, format!("Projeto aberto: {}", d.project.name));
                    ed.doc = Some(d);
                    ed.selected = None;
                    ed.code.clear();
                    viewport::orientation(&mut ed);
                    show = true;
                }
                Err(e) => ed.say(Level::Error, e),
            },
            Act::Scene(n) => {
                save_all(&mut ed);
                ed.commit(true);
                let root = ed.doc.as_ref().map(|d| d.root.clone()).unwrap_or_default();
                match Doc::open(&root, Some(&n)) { Ok(d) => { stop(world, &mut ed); ed.doc = Some(d); ed.selected = None; show = true; } Err(e) => ed.say(Level::Error, e) }
            }
            Act::Show => show = true,
            Act::Play => {
                // Joga a versao que esta na tela: scripts abertos sao salvos antes.
                save_all(&mut ed);
                ed.commit(true);
                let Some(d) = &ed.doc else { continue };
                let bad = d.issues.iter().filter(|i| i.level == "error").count();
                if bad > 0 { ed.problems = true; ed.say(Level::Error, format!("Corrija {bad} problema(s) antes de jogar")); continue; }
                let name = d.name.clone();
                world.remove_resource::<EditMode>();
                script::load_saves(world);
                forja_runtime::open_scene(world, &name);
                ed.mode = Mode::Play;
                ed.tab = Tab::Game;
                ed.seen = (0, 0);
            }
            Act::Pause => {
                let mut t = world.resource_mut::<Time<Virtual>>();
                if ed.mode == Mode::Play { t.pause(); ed.mode = Mode::Paused; } else if ed.mode == Mode::Paused { t.unpause(); ed.mode = Mode::Play; }
            }
            Act::Stop => { save_all(&mut ed); stop(world, &mut ed); show = true; }
            Act::Files(f) => { let s = world.resource::<AssetServer>().clone(); for p in f.iter().filter(|p| !p.ends_with(".rhai")) { s.reload(p.clone()); } }
        }
    }
    if show && ed.mode == Mode::Edit && let Some(d) = &ed.doc {
        let mut s = d.scene.clone();
        // Um molde so aparece na cena enquanto esta selecionado.
        if let Some(id) = &ed.selected && let Some(o) = s.objects.iter_mut().find(|o| &o.id == id) { o.active = true; }
        forja_runtime::show_scene(world, s);
    }
    if ed.mode != Mode::Edit {
        let (logs, errs) = script::with(world, |s| (s.logs.clone(), s.errors.clone()));
        if logs.len() < ed.seen.0 || errs.len() < ed.seen.1 { ed.seen = (0, 0); }
        for l in &logs[ed.seen.0..] { ed.say(Level::Info, l.clone()); }
        for e in &errs[ed.seen.1..] { ed.say(Level::Error, e.clone()); }
        ed.seen = (logs.len(), errs.len());
    }
    // Parado, o app quase nao gasta bateria; jogando, roda na velocidade da tela.
    let want = if ed.mode == Mode::Play { WinitSettings::game() } else { WinitSettings::desktop_app() };
    world.insert_resource(want);
    world.insert_resource(ed);
}
fn stop(world: &mut World, ed: &mut Ed) {
    if ed.mode == Mode::Edit { return; }
    ed.mode = Mode::Edit;
    ed.tab = Tab::Scene;
    world.insert_resource(EditMode);
    world.resource_mut::<Time<Virtual>>().pause();
    *world.resource_mut::<Flow>() = Flow::Boot;
}
/// Nome de pasta e de pacote: so letras sem acento e numeros.
pub fn plain(s: &str) -> String {
    let m = |c: char| match c { 'á' | 'à' | 'ã' | 'â' => 'a', 'é' | 'ê' => 'e', 'í' => 'i', 'ó' | 'ô' | 'õ' => 'o', 'ú' | 'ü' => 'u', 'ç' => 'c', c => c };
    let t: String = s.to_lowercase().chars().map(m).filter(|c| c.is_ascii_alphanumeric()).collect();
    t.trim_start_matches(|c: char| c.is_ascii_digit()).into()
}
pub fn pick(ed: &Ed, new: bool) {
    let tx = ed.tx.lock().unwrap().clone();
    let d = rfd::AsyncFileDialog::new().set_title(if new { "Onde salvar o jogo" } else { "Abrir projeto Forja" }).pick_folder();
    bevy::tasks::IoTaskPool::get().spawn(async move { if let Some(f) = d.await { let _ = tx.send(if new { Back::NewAt(f.path().into()) } else { Back::Folder(f.path().into()) }); } }).detach();
}
pub fn cli() -> PathBuf { std::env::current_exe().map(|p| p.with_file_name("forja")).unwrap_or_else(|_| "forja".into()) }
pub fn build(ed: &mut Ed, target: &'static str, name: &str) {
    let Some(root) = ed.doc.as_ref().map(|d| d.root.clone()) else { return };
    ed.commit(true);
    ed.busy = Some(format!("Gerando {name}…"));
    ed.say(Level::Info, format!("Gerando {name}. A primeira vez leva alguns minutos."));
    let tx = ed.tx.lock().unwrap().clone();
    let name = name.to_string();
    std::thread::spawn(move || {
        let r = std::process::Command::new(cli()).arg("-p").arg(&root).args(["build", target]).output().map_err(|e| e.to_string()).and_then(|o| {
            let v: Value = serde_json::from_slice(&o.stdout).map_err(|_| String::from_utf8_lossy(&o.stderr).to_string())?;
            if v["ok"] == true { Ok(format!("{name} pronto: {}", v["apk"].as_str().or(v["app"].as_str()).unwrap_or(""))) } else { Err(v["error"].as_str().map(String::from).unwrap_or_else(|| v.to_string())) }
        });
        let _ = tx.send(Back::Built(r));
    });
}

/// Monta a janela: barra de cima, console, arvore, inspetor e a area central.
pub fn ui(mut ctx: Single<&mut EguiContext, With<PrimaryEguiContext>>, mut ed: ResMut<Ed>, mut st: viewport::Stage, mut ready: Local<bool>, mut gallery: Local<Option<bool>>) {
    let ctx = ctx.get_mut().clone();
    // As fontes novas so valem a partir do quadro seguinte; ate la os icones usam a fonte padrao.
    if !*ready { theme::apply(&ctx); *ready = true; } else { crate::ds::fonts::loaded(); }
    // Mesmo parado, acorda para ver o que a IA gravou.
    ctx.request_repaint_after(std::time::Duration::from_millis(300));
    let mut root = egui::Ui::new(ctx.clone(), "raiz".into(), egui::UiBuilder::new().layer_id(egui::LayerId::background()).max_rect(ctx.viewport_rect()));
    if *gallery.get_or_insert_with(crate::ds::gallery::wanted) { return crate::ds::gallery::show(&mut root); }
    let ed = &mut *ed;
    if ed.doc.is_none() { return welcome(&mut root, ed); }
    keys(&ctx, ed);
    egui::Panel::top("barra").exact_size(48.0).show(&mut root, |ui| toolbar(ui, ed));
    egui::Panel::bottom("console").resizable(true).default_size(140.0).show(&mut root, |ui| console(ui, ed));
    egui::Panel::left("arvore").resizable(true).default_size(230.0).show(&mut root, |ui| tree(ui, ed));
    egui::Panel::right("inspetor").resizable(true).default_size(300.0).show(&mut root, |ui| inspect(ui, ed));
    egui::CentralPanel::default().frame(egui::Frame::new().fill(BG)).show(&mut root, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::symmetric(8, 5)).show(ui, |ui| ui.horizontal(|ui| tabs(ui, ed)));
        match ed.tab { Tab::Scene => viewport::scene(ui, ed, &mut st), Tab::Game => viewport::game(ui, ed, &mut st), Tab::Code => code(ui, ed) }
    });
    if ed.show_ai { ai_window(&ctx, ed); }
}

/// Tira da fila a primeira tecla `k` com exatamente os modificadores `m`. O egui aceita Shift e Option
/// a mais; aqui nao, para ⌘⇧P (pausar) nao virar ⌘P (jogar) nem ⌘W virar a ferramenta W.
fn take_exact(events: &mut Vec<egui::Event>, m: egui::Modifiers, k: egui::Key) -> bool {
    let at = events.iter().position(|e| matches!(e, egui::Event::Key { key, modifiers, pressed: true, .. } if *key == k && modifiers.matches_exact(m)));
    at.map(|i| events.remove(i)).is_some()
}

fn keys(ctx: &egui::Context, ed: &mut Ed) {
    use egui::{Key, Modifiers};
    let hit = |m: Modifiers, k: Key| ctx.input_mut(|i| take_exact(&mut i.events, m, k));
    if hit(Modifiers::COMMAND | Modifiers::SHIFT, Key::P) && ed.mode != Mode::Edit { ed.acts.push(Act::Pause); }
    if hit(Modifiers::COMMAND, Key::P) { ed.acts.push(if ed.mode == Mode::Edit { Act::Play } else { Act::Stop }); }
    if hit(Modifiers::COMMAND, Key::S) { if ed.tab == Tab::Code { save_code(ed); } else { ed.commit(true); } }
    if ed.mode != Mode::Edit || ctx.egui_wants_keyboard_input() || ed.tab == Tab::Code { return; }
    if hit(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z) { ed.step(false); }
    if hit(Modifiers::COMMAND, Key::Z) { ed.step(true); }
    if hit(Modifiers::COMMAND, Key::D) { duplicate(ed); }
    if hit(Modifiers::NONE, Key::Delete) || hit(Modifiers::NONE, Key::Backspace) { delete(ed); }
    for (k, t) in [(Key::W, Tool::Move), (Key::E, Tool::Rotate), (Key::R, Tool::Scale)] { if hit(Modifiers::NONE, k) { ed.tool = t; } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Key, Modifiers};
    fn press(k: Key, m: Modifiers) -> Event { Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: m } }
    #[test]
    fn atalho_exige_os_modificadores_exatos() {
        let cmd_shift = Modifiers::COMMAND | Modifiers::SHIFT;
        let mut ev = vec![press(Key::P, cmd_shift)];
        assert!(!take_exact(&mut ev, Modifiers::COMMAND, Key::P), "⌘⇧P nao pode virar ⌘P");
        assert!(take_exact(&mut ev, cmd_shift, Key::P));
        assert!(ev.is_empty(), "a tecla usada sai da fila");
        let mut ev = vec![press(Key::W, Modifiers::COMMAND)];
        assert!(!take_exact(&mut ev, Modifiers::NONE, Key::W), "⌘W nao troca de ferramenta");
    }
}
