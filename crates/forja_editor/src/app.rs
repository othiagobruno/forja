//! O app aberto: le os arquivos do projeto, executa o que a interface pede e monta os paineis na janela.
use crate::{doc::*, panels::{ai::ai_window, code::{code, save_all, save_code}, console::console, hierarchy::{delete, duplicate}, inspector::inspect, toolbar::{tabs, toolbar}, viewport, welcome::welcome}, theme::{self, *}};
use bevy::{asset::io::{AssetReader, AssetReaderError, PathStream, Reader, VecReader}, prelude::*, winit::WinitSettings};
use bevy_egui::{EguiContext, PrimaryEguiContext, egui};
use forja_core::ops;
use forja_runtime::{Current, DiskRoot, EditMode, Flow, Index, Obj, live, script};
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
    crate::session::mark("bevy");
    let mut ed = world.remove_resource::<Ed>().unwrap();
    let backs: Vec<Back> = ed.rx.lock().unwrap().try_iter().collect();
    for b in backs {
        match b {
            Back::Folder(p) => ed.acts.push(Act::Open(p)),
            Back::NewAt(p) => {
                let slug: String = plain(&ed.new_name);
                let dir = p.join(if slug.is_empty() { "jogo" } else { &slug });
                match ops::create_project(&dir, ed.new_name.trim(), &ed.new_bundle_id()) { Ok(()) => ed.acts.push(Act::Open(dir)), Err(e) => ed.say(Level::Error, e) }
            }
        }
    }
    crate::panels::build::poll(&mut ed);
    crate::panels::light::poll(&mut ed);
    ed.commit(false);
    ed.poll();
    let mut show = false;
    let opening = !ed.acts.is_empty();
    for a in std::mem::take(&mut ed.acts) {
        match a {
            Act::Open(p) => match Doc::open(&p, None) {
                Ok(d) => {
                    // Salva os scripts do projeto antigo antes de trocar a raiz.
                    save_all(&mut ed);
                    stop(world, &mut ed);
                    *ROOT.write().unwrap() = Some(d.root.clone());
                    world.insert_resource(DiskRoot(d.root.clone()));
                    // Idiomas do projeto ja parado: o seletor da aba Jogo e os textos @chave da previa usam.
                    script::set_langs(world, forja_core::lang::Langs::load(&d.root, &d.project.main_language), None);
                    ed.idiomas.escolhido = None;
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
                // Joga a versao que esta na tela: scripts abertos sao salvos antes. Editando um molde, volta para a
                // cena e joga, num clique so (§1.6).
                save_all(&mut ed);
                if ed.doc.as_ref().is_some_and(|d| d.mold().is_some()) { ed.close_mold(true); }
                ed.commit(true);
                // Joga a cena do disco se ela mudou por fora e o poll() ainda nao trouxe.
                ed.catch_up();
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
            Act::Nudge(id, field, i, v) => if ed.mode != Mode::Edit { nudge(world, &id, field, i, v); },
            Act::Restart(id) => if ed.mode != Mode::Edit && !ed.live.elsewhere && let Some(d) = &ed.doc {
                // Tira o objeto com tudo que esta dentro e poe de volta: os scripts deles comecam de novo.
                let family = crate::panels::hierarchy::family(&ed, &id);
                let mut s = d.scene.clone();
                s.objects.retain(|o| !family.contains(&o.id));
                live::apply(world, s);
                show = true;
            },
            Act::Probe(id) => match world.resource::<Index>().0.get(&id).copied() {
                Some(e) => if let Err(err) = forja_runtime::probe::calculate(world, e) { ed.say(Level::Error, format!("{id}: {}", crate::engine::cli(&err))); },
                None => ed.say(Level::Error, format!("{id}: {}", crate::engine::cli("the object has no reflection probe (or the quality is low)"))),
            },
            Act::Files(f) => { let s = world.resource::<AssetServer>().clone(); for p in f.iter().filter(|p| !p.ends_with(".rhai")) { s.reload(p.clone()); } }
        }
    }
    if opening { crate::session::mark("projeto"); }
    if show && ed.mode == Mode::Edit && let Some(d) = &ed.doc {
        let mut s = d.scene.clone();
        // Um molde so aparece na cena enquanto esta selecionado.
        if let Some(id) = &ed.selected && let Some(o) = s.objects.iter_mut().find(|o| &o.id == id) { o.active = true; }
        forja_runtime::show_scene(world, s);
        if opening { crate::session::mark("cena"); }
    }
    if show && ed.mode != Mode::Edit { show_live(world, &mut ed); }
    if ed.mode != Mode::Edit { look(world, &mut ed); }
    if ed.mode != Mode::Edit {
        let (logs, errs) = script::with(world, |s| (s.logs.clone(), s.errors.clone()));
        if logs.len() < ed.seen.0 || errs.len() < ed.seen.1 { ed.seen = (0, 0); }
        for l in &logs[ed.seen.0..] { ed.say(Level::Info, l.clone()); }
        for e in &errs[ed.seen.1..] { ed.say(Level::Error, e.clone()); }
        ed.seen = (logs.len(), errs.len());
    }
    idioma(world, &mut ed);
    // Parado, o app quase nao gasta bateria; jogando, roda na velocidade da tela.
    // So grava quando muda: regravar todo quadro marca o recurso como alterado sem motivo.
    let mut want = if ed.mode == Mode::Play { WinitSettings::game() } else { WinitSettings::desktop_app() };
    // Diagnostico de bateria: FORJA_DIAG_MODO=dev,user,win ignora esse tipo de evento (mouse do
    // sistema, acordar de fora, eventos de janela) para achar quem mantem o editor redesenhando.
    if let Ok(k) = std::env::var("FORJA_DIAG_MODO") {
        for m in [&mut want.focused_mode, &mut want.unfocused_mode] {
            if let bevy::winit::UpdateMode::Reactive { react_to_device_events, react_to_user_events, react_to_window_events, .. } = m {
                *react_to_device_events &= !k.contains("dev");
                *react_to_user_events &= !k.contains("user");
                *react_to_window_events &= !k.contains("win");
            }
        }
    }
    if world.get_resource::<WinitSettings>().is_none_or(|w| w.focused_mode != want.focused_mode || w.unfocused_mode != want.unfocused_mode) { world.insert_resource(want); }
    // Alto-falante da barra: so mexe no motor quando muda.
    if world.get_resource::<forja_runtime::Mute>().map(|m| m.0) != Some(ed.muted) { world.insert_resource(forja_runtime::Mute(ed.muted)); }
    world.insert_resource(ed);
}
/// Idioma da aba Jogo: copia do motor os idiomas so quando ele troca (a geracao sobe) e mantem o motor no idioma
/// do seletor, parado e jogando (o Jogar rele os idiomas e volta ao do aparelho). "Do aparelho" volta ao que o motor
/// escolheria sozinho. Parado, e um numero comparado por quadro.
pub fn idioma(world: &World, ed: &mut Ed) {
    let i = &mut ed.idiomas;
    if script::with(world, |s| s.lang_gen) != i.geracao {
        (i.geracao, i.atual, i.todos) = script::with(world, |s| (s.lang_gen, s.lang.clone(), s.langs.codes().into_iter().map(String::from).collect()));
    }
    match &i.escolhido {
        Some(c) if *c != i.atual && i.todos.contains(c) => if script::set_language(world, c).is_ok() { i.forcado = true; },
        None if i.forcado => { i.forcado = false; script::follow_device(world); }
        _ => {}
    }
}
fn stop(world: &mut World, ed: &mut Ed) {
    if ed.mode == Mode::Edit { return; }
    ed.mode = Mode::Edit;
    ed.montar = false;
    if ed.born().is_some() { ed.selected = None; }
    ed.live = Default::default();
    ed.tab = Tab::Scene;
    world.insert_resource(EditMode);
    world.resource_mut::<Time<Virtual>>().pause();
    *world.resource_mut::<Flow>() = Flow::Boot;
}
/// Leva a cena editada para o jogo rodando, sem reiniciar nada.
fn show_live(world: &mut World, ed: &mut Ed) {
    let Some(d) = &ed.doc else { return };
    match world.resource::<Flow>() {
        Flow::Running | Flow::Warmup(_) => {}
        Flow::Failed => return,
        // O jogo ainda esta abrindo: tenta de novo no proximo quadro.
        _ => { ed.acts.push(Act::Show); return; }
    }
    if world.resource::<Current>().name != d.name { return; }
    live::request(world, d.scene.clone());
    let seen = recent_dir().join("viu-editar-jogando");
    if !seen.exists() && ops::write(&seen, "").is_ok() { ed.say(Level::Info, crate::ds::texts::ao_vivo::PRIMEIRA_VEZ); }
}
fn recent_dir() -> PathBuf { PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".forja") }
/// Um numero digitado no inspetor vai direto para o objeto vivo, mesmo que a cena ja tivesse esse valor.
fn nudge(world: &mut World, id: &str, field: &str, i: usize, v: f32) {
    let Some(mut t) = world.resource::<Index>().0.get(id).copied().and_then(|e| world.get_mut::<Transform>(e)) else { return };
    match field {
        "position" => t.translation[i] = v,
        "scale" => t.scale[i] = v,
        _ => { let mut r = live::degrees(t.rotation); r[i] = v; t.rotation = live::rotation(r.into()); }
    }
}
/// Le do jogo o que os paineis mostram: o objeto selecionado a cada quadro, e quem nasceu ou sumiu 10 vezes por segundo.
fn look(world: &mut World, ed: &mut Ed) {
    let Some(d) = &ed.doc else { return };
    if !matches!(world.resource::<Flow>(), Flow::Running) { return; }
    ed.live.elsewhere = world.resource::<Current>().name != d.name;
    if ed.live.elsewhere { (ed.live.pose, ed.live.born, ed.live.gone) = Default::default(); return; }
    let ix = &world.resource::<Index>().0;
    if ed.live.looked.is_none_or(|t| t.elapsed().as_millis() > 100) {
        ed.live.looked = Some(std::time::Instant::now());
        let mut new: Vec<(&String, &Entity)> = ix.iter().filter(|(id, _)| id.contains('#')).collect();
        new.sort();
        if new.len() != ed.live.born.len() || new.iter().zip(&ed.live.born).any(|(a, b)| *a.0 != b.id) {
            ed.live.born = new.into_iter().filter_map(|(_, e)| world.get::<Obj>(*e)).map(|o| o.def.clone()).collect();
        }
        ed.live.gone = live::live_objects(&d.scene).iter().map(|o| o.id.clone()).filter(|id| !ix.contains_key(id)).collect();
        // O jogo destruiu o selecionado: a selecao sobe para o grupo dele, ou sai.
        while let Some(id) = ed.selected.clone() && (ed.live.gone.contains(&id) || id.contains('#') && !ix.contains_key(&id)) {
            ed.selected = d.scene.objects.iter().find(|o| o.id == id).and_then(|o| o.parent.clone());
        }
    }
    let r = |v: Vec3, k: f32| (v * k).round() / k + Vec3::ZERO;
    ed.live.pose = ed.selected.as_ref().and_then(|id| { let t = world.get::<Transform>(*ix.get(id)?)?; Some((id.clone(), [r(t.translation, 1e3).into(), r(live::degrees(t.rotation), 10.0).into(), r(t.scale, 1e3).into()])) });
}
/// Nome de pasta e de pacote: so letras sem acento e numeros.
pub fn plain(s: &str) -> String {
    let m = |c: char| match c { 'á' | 'à' | 'ã' | 'â' => 'a', 'é' | 'ê' => 'e', 'í' => 'i', 'ó' | 'ô' | 'õ' => 'o', 'ú' | 'ü' => 'u', 'ç' => 'c', c => c };
    let t: String = s.to_lowercase().chars().map(m).filter(|c| c.is_ascii_alphanumeric()).collect();
    t.trim_start_matches(|c: char| c.is_ascii_digit()).into()
}
pub fn pick(ed: &Ed, new: bool) {
    let tx = ed.tx.lock().unwrap().clone();
    on_main(move || {
        let d = rfd::AsyncFileDialog::new().set_title(if new { "Onde salvar o jogo" } else { "Abrir projeto Forja" }).pick_folder();
        bevy::tasks::IoTaskPool::get().spawn(async move {
            if let Some(f) = d.await { let _ = tx.send(if new { Back::NewAt(f.path().into()) } else { Back::Folder(f.path().into()) }); }
            crate::doc::wake();
        }).detach();
    });
}

/// Trabalho que so pode rodar na thread principal (janelas do macOS, como escolher pasta ou arquivo).
/// O rfd chamado de um sistema comum, que roda em outra thread, pede a thread principal e espera; a
/// principal esta esperando o mesmo quadro terminar, e o editor trava ao clicar em "Abrir projeto".
static MAIN_JOBS: std::sync::Mutex<Vec<Box<dyn FnOnce() + Send>>> = std::sync::Mutex::new(Vec::new());
pub fn on_main(job: impl FnOnce() + Send + 'static) {
    MAIN_JOBS.lock().unwrap().push(Box::new(job));
    crate::doc::wake();
}
/// Roda na thread principal (NonSendMarker) e executa o que foi pedido em `on_main`.
pub fn main_jobs(_main: bevy::ecs::system::NonSendMarker) {
    let jobs: Vec<_> = std::mem::take(&mut *MAIN_JOBS.lock().unwrap());
    for j in jobs { j(); }
}
pub fn cli() -> PathBuf { std::env::current_exe().map(|p| p.with_file_name("forja")).unwrap_or_else(|_| "forja".into()) }

/// Diagnostico de bateria: `FORJA_REDESENHO=1` imprime, a cada segundo, quantos quadros a interface
/// desenhou e o motivo que o egui deu para o ultimo redesenho. Parado, sem mouse, deve dar 0.
fn redesenho(ctx: &egui::Context) {
    use std::sync::Mutex;
    static S: Mutex<Option<(std::time::Instant, u32)>> = Mutex::new(None);
    let mut g = S.lock().unwrap_or_else(|e| e.into_inner());
    let (t, n) = g.get_or_insert((std::time::Instant::now(), 0));
    *n += 1;
    if t.elapsed().as_secs_f32() >= 1.0 {
        eprintln!("redesenho: {n} quadros/s; motivo: {:?}; atlas de letras {:?}", ctx.repaint_causes(), ctx.fonts(|f| f.font_image_size()));
        *g = Some((std::time::Instant::now(), 0));
    }
}

/// Parte do Bevy do diagnostico `FORJA_REDESENHO`: quem pede quadro novo (RequestRedraw, eventos de
/// janela) e o modo de atualizacao em vigor.
#[allow(clippy::type_complexity)] // diagnostico
pub fn redesenho_bevy(mut rr: MessageReader<bevy::window::RequestRedraw>, mut we: MessageReader<bevy::window::WindowEvent>, cfg: Res<WinitSettings>, win: Query<Ref<Window>, With<bevy::window::PrimaryWindow>>, mut acc: Local<(Option<std::time::Instant>, u32, u32, u32, Vec<String>, u32, u32)>) {
    if std::env::var_os("FORJA_REDESENHO").is_none() { return; }
    let t = *acc.0.get_or_insert_with(std::time::Instant::now);
    acc.1 += 1;
    acc.2 += rr.read().count() as u32;
    if let Ok(w) = win.single() {
        acc.5 += w.is_changed() as u32;
        acc.6 += w.focused as u32;
    }
    for e in we.read() { acc.3 += 1; let k = format!("{e:?}").split('(').next().unwrap_or("").to_string(); if !acc.4.contains(&k) { acc.4.push(k); } }
    if t.elapsed().as_secs_f32() >= 1.0 {
        eprintln!("bevy: {} updates/s, {} RequestRedraw, {} eventos de janela {:?}, janela alterada {}x, em foco {}x, modo {:?}", acc.1, acc.2, acc.3, acc.4, acc.5, acc.6, cfg.unfocused_mode);
        *acc = (Some(std::time::Instant::now()), 0, 0, 0, vec![], 0, 0);
    }
}

/// Acorda o editor parado quando o hub avisa de uma mudanca (IA pelo MCP, arquivo salvo por fora,
/// celular). Sem isto o editor so veria a mudanca no proximo movimento do mouse.
pub fn wake_on_hub(proxy: Res<bevy::winit::EventLoopProxyWrapper>) {
    let proxy = (**proxy).clone();
    let p = std::sync::Mutex::new(proxy.clone());
    let _ = crate::doc::WAKE.set(Box::new(move || { if let Ok(p) = p.lock() { let _ = p.send_event(bevy::winit::WinitUserEvent::WakeUp); } }));
    let rx = forja_core::live::Hub::global().subscribe("editor-acordar");
    std::thread::Builder::new().name("forja-acordar".into()).spawn(move || {
        let diag = std::env::var_os("FORJA_REDESENHO").is_some();
        for p in rx {
            if diag { eprintln!("hub acordou o editor: {}", p.to_line().chars().take(160).collect::<String>()); }
            if proxy.send_event(bevy::winit::WinitUserEvent::WakeUp).is_err() { break; }
        }
    }).ok();
}

/// Monta a janela: barra de cima, console, arvore, inspetor e a area central.
pub fn ui(mut ctx: Single<&mut EguiContext, With<PrimaryEguiContext>>, mut ed: ResMut<Ed>, mut st: viewport::Stage, mut ready: Local<bool>, mut gallery: Local<Option<bool>>) {
    let ctx = ctx.get_mut().clone();
    crate::session::mark("ui");
    // As fontes novas so valem a partir do quadro seguinte; ate la os icones usam a fonte padrao.
    if !*ready { theme::apply(&ctx); *ready = true; } else { crate::ds::fonts::loaded(); }
    // Nada de request_repaint_after aqui: o bevy_egui trata qualquer espera como "agora" e o editor
    // redesenhava sem parar (164% de CPU parado). Quem acorda o editor parado e o hub (wake_on_hub).
    // Enquanto algo que a IA mudou pisca na tela, segue redesenhando ate o brilho apagar.
    if ed.doc.as_ref().is_some_and(|d| d.flash.values().any(|t| t.elapsed().as_secs_f32() < 2.5)) { ctx.request_repaint(); }
    // Previa dos efeitos ligada e com algo simulando: ~60 quadros por segundo (o despertador do repaint.rs).
    if ed.previewing { ctx.request_repaint_after(std::time::Duration::from_millis(16)); }
    if std::env::var_os("FORJA_REDESENHO").is_some() { redesenho(&ctx); }
    let mut root = egui::Ui::new(ctx.clone(), "raiz".into(), egui::UiBuilder::new().layer_id(egui::LayerId::background()).max_rect(ctx.viewport_rect()));
    if *gallery.get_or_insert_with(crate::ds::gallery::wanted) { return crate::ds::gallery::show(&mut root); }
    let ed = &mut *ed;
    // Preferencias (⌘,): tambem na tela inicial.
    crate::panels::prefs::frame(&ctx);
    if ed.doc.is_none() { return welcome(&mut root, ed); }
    keys(&ctx, ed);
    let bar = |line: bool| egui::Frame::new().fill(crate::ds::tokens::color::BG_SIDEBAR).inner_margin(egui::Margin::symmetric(8, 0))
        .stroke(if line { egui::Stroke::new(1.0, crate::ds::tokens::color::BORDER_SUBTLE) } else { egui::Stroke::NONE });
    egui::Panel::top("barra").exact_size(crate::ds::tokens::size::TOOLBAR).frame(bar(false)).show(&mut root, |ui| toolbar(ui, ed));
    // "Tela inicial" fecha o projeto no meio do quadro: o resto dos paineis so volta no proximo.
    if ed.doc.is_none() { ctx.request_repaint(); return; }
    egui::Panel::bottom("status").exact_size(crate::ds::tokens::size::STATUS_BAR).frame(bar(false)).show(&mut root, |ui| crate::panels::status::bar(ui, ed));
    // Tamanho inicial dos paineis: o da sessao do modo dev (session.rs) ou o padrao.
    let start = crate::session::PANELS.get().copied().unwrap_or([240.0, 300.0, 140.0]);
    let mut sizes = [0.0f32; 3];
    sizes[2] = egui::Panel::bottom("console").resizable(true).default_size(start[2]).show(&mut root, |ui| console(ui, ed)).response.rect.height();
    // Barra de atividades (icones Objetos e Arquivos) colada na borda; a lateral recolhe pelo icone ativo.
    egui::Panel::left("atividade").exact_size(crate::ds::tokens::size::ACTIVITY_BAR).resizable(false).frame(egui::Frame::new().fill(crate::ds::tokens::color::BG_SIDEBAR)).show(&mut root, |ui| {
        crate::panels::files::activity(ui, ed);
        // Engrenagem das Preferencias no pe da barra, como no VS Code.
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
            ui.add_space(crate::ds::tokens::space::S4);
            if crate::ds::widgets::activity_item(ui, crate::ds::icons::GEAR, &crate::panels::prefs::tip(), false, 0).clicked() { crate::panels::prefs::open(ui.ctx()); }
        });
    });
    if crate::panels::files::left_open(&ctx) { sizes[0] = egui::Panel::left("arvore").resizable(true).default_size(start[0]).show(&mut root, |ui| crate::panels::files::left(ui, ed)).response.rect.width(); }
    sizes[1] = egui::Panel::right("inspetor").resizable(true).default_size(start[1]).show(&mut root, |ui| inspect(ui, ed)).response.rect.width();
    if let Ok(mut s) = crate::session::SIZES.lock() { if sizes[0] == 0.0 { sizes[0] = s[0]; } *s = sizes; }
    // Area da cena, para saber se um arquivo arrastado caiu nela (import.rs).
    let central = root.available_rect_before_wrap();
    ed.preview_one = ctx.data(|d| d.get_temp::<bool>(egui::Id::new(crate::panels::inspector::PREVIEW_ONE))).unwrap_or(false);
    if let Some(m) = ctx.data_mut(|d| { let m = d.get_temp::<String>(egui::Id::new(crate::panels::inspector::NOTICE)); d.remove::<String>(egui::Id::new(crate::panels::inspector::NOTICE)); m }) { ed.say(Level::Ok, m); }
    egui::CentralPanel::default().frame(egui::Frame::new().fill(BG)).show(&mut root, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::Frame::new().fill(PANEL).show(ui, |ui| ui.horizontal(|ui| tabs(ui, ed)));
        match ed.tab { Tab::Scene => { crate::panels::prefab::mode_bar(ui, ed); viewport::scene(ui, ed, &mut st) } Tab::Game => viewport::game(ui, ed, &mut st), Tab::Code => code(ui, ed), Tab::Image => crate::panels::image_view::image(ui, ed) }
    });
    if ed.show_ai { ai_window(&ctx, ed); }
    crate::panels::project::show(&ctx, ed);
    crate::import::drops(&ctx, ed, Some(central));
    // Galerias que nao apareceram neste quadro soltam as miniaturas.
    crate::ds::thumbnails::fim_do_quadro(&ctx);
    // Modo dev: quanto tempo do processo aberto ate o editor pronto com a sessao, uma vez.
    static TOLD: std::sync::Once = std::sync::Once::new();
    if crate::session::READY.get().is_some() { TOLD.call_once(|| crate::session::told(crate::session::START.get().map_or(0.0, |t| t.elapsed().as_secs_f64() * 1000.0))); }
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
    if ctx.egui_wants_keyboard_input() || ed.tab == Tab::Code { return; }
    // Mouse em cima do grafo de shader: ⌘Z, ⌫, ⌘D e as letras sao dele.
    if crate::panels::shader_graph::wants_keys(ctx) { return; }
    if hit(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z) { ed.step(false); }
    if hit(Modifiers::COMMAND, Key::Z) { ed.step(true); }
    if hit(Modifiers::COMMAND, Key::D) { duplicate(ed); }
    // ⌘⇧M: montar tela jogando (as letras sozinhas sao do jogo).
    if hit(Modifiers::COMMAND | Modifiers::SHIFT, Key::M) && ed.mode == Mode::Play { ed.montar = !ed.montar; ed.tab = Tab::Game; }
    // Com o jogo rodando as letras sao dele, e apagar so vale com a lista de objetos em foco.
    if ed.mode != Mode::Edit && !ed.tree.focused() { return; }
    // Com um ponto da rede de caminhos escolhido, Delete apaga o ponto (na aba Cena), nao o objeto.
    if crate::panels::paths::tem_ponto(ctx, ed.selected.as_deref()) { return; }
    if hit(Modifiers::NONE, Key::Delete) || hit(Modifiers::NONE, Key::Backspace) { delete(ed); }
    if ed.mode != Mode::Edit { return; }
    // W, E e R tambem desligam o pincel do mapa de blocos.
    for (k, t) in [(Key::W, Tool::Move), (Key::E, Tool::Rotate), (Key::R, Tool::Scale)] { if hit(Modifiers::NONE, k) { ed.tool = t; crate::panels::brush::desligar(ctx); } }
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
