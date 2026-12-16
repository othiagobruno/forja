//! Forja: app de computador para criar e jogar, ao lado da IA.
mod doc;
mod inspector;
mod theme;
mod view;

use bevy::{asset::{UnapprovedPathMode, io::{AssetReader, AssetReaderError, AssetSourceBuilder, AssetSourceId, PathStream, Reader, VecReader}}, camera::{CameraOutputMode, visibility::RenderLayers}, prelude::*, winit::WinitSettings};
use bevy_egui::{EguiContext, EguiGlobalSettings, EguiPlugin, EguiPrimaryContextPass, PrimaryEguiContext, egui::{self, Align, Color32, Layout, RichText}};
use doc::*;
use forja_core::{GameObject, ops};
use forja_runtime::{DiskRoot, EditMode, Flow, ForjaPlugin, OffscreenTarget, script};
use serde_json::{Value, json};
use std::{path::{Path, PathBuf}, sync::RwLock};
use theme::*;

/// Pasta do projeto aberto. Os arquivos do jogo sao lidos daqui, e ela pode mudar com o app aberto.
static ROOT: RwLock<Option<PathBuf>> = RwLock::new(None);
struct ProjectReader;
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

fn main() {
    let mut ed = Ed::default();
    if let Some(p) = std::env::args().nth(1).filter(|a| !a.starts_with('-')) { ed.acts.push(Act::Open(p.into())); }
    let mut app = App::new();
    app.register_asset_source(AssetSourceId::Default, AssetSourceBuilder::new(|| Box::new(ProjectReader)))
        .add_plugins(DefaultPlugins.set(AssetPlugin { unapproved_path_mode: UnapprovedPathMode::Forbid, ..default() }).set(WindowPlugin {
            primary_window: Some(Window { title: "Forja".into(), resolution: (1440, 900).into(), ..default() }), ..default()
        }))
        .add_plugins((EguiPlugin::default(), ForjaPlugin))
        .insert_resource(ClearColor(Color::srgb(0.07, 0.08, 0.1)))
        .insert_resource(WinitSettings::desktop_app())
        .insert_resource(EditMode)
        .insert_resource(OffscreenTarget { image: Handle::default(), scale: 1.0 })
        .insert_resource(ed)
        .init_resource::<view::View>()
        .add_systems(Startup, (setup, view::spawn_camera))
        .add_systems(Update, work)
        .add_systems(EguiPrimaryContextPass, ui);
    if std::env::var_os("FORJA_EDITOR_TEST").is_some() { app.add_systems(Update, selftest); }
    app.run();
}

fn setup(mut cmd: Commands, mut g: ResMut<EguiGlobalSettings>) {
    g.auto_create_primary_context = false;
    cmd.spawn((PrimaryEguiContext, Camera2d, RenderLayers::none(), Camera { order: 10, output_mode: CameraOutputMode::Write { blend_state: None, clear_color: ClearColorConfig::Default }, ..default() }));
}

/// Executa o que a interface pediu e acompanha o disco, o jogo e os trabalhos em segundo plano.
fn work(world: &mut World) {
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
                    stop(world, &mut ed);
                    *ROOT.write().unwrap() = Some(d.root.clone());
                    world.insert_resource(DiskRoot(d.root.clone()));
                    ed.remember(&d.root.clone());
                    ed.say(Level::Info, format!("Projeto aberto: {}", d.project.name));
                    ed.doc = Some(d);
                    ed.selected = None;
                    ed.code = None;
                    view::orientation(&mut ed);
                    show = true;
                }
                Err(e) => ed.say(Level::Error, e),
            },
            Act::Scene(n) => {
                ed.commit(true);
                let root = ed.doc.as_ref().map(|d| d.root.clone()).unwrap_or_default();
                match Doc::open(&root, Some(&n)) { Ok(d) => { stop(world, &mut ed); ed.doc = Some(d); ed.selected = None; show = true; } Err(e) => ed.say(Level::Error, e) }
            }
            Act::Show => show = true,
            Act::Play => {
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
            Act::Stop => { stop(world, &mut ed); show = true; }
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
fn plain(s: &str) -> String {
    let m = |c: char| match c { 'á' | 'à' | 'ã' | 'â' => 'a', 'é' | 'ê' => 'e', 'í' => 'i', 'ó' | 'ô' | 'õ' => 'o', 'ú' | 'ü' => 'u', 'ç' => 'c', c => c };
    let t: String = s.to_lowercase().chars().map(m).filter(|c| c.is_ascii_alphanumeric()).collect();
    t.trim_start_matches(|c: char| c.is_ascii_digit()).into()
}
fn pick(ed: &Ed, new: bool) {
    let tx = ed.tx.lock().unwrap().clone();
    let d = rfd::AsyncFileDialog::new().set_title(if new { "Onde salvar o jogo" } else { "Abrir projeto Forja" }).pick_folder();
    bevy::tasks::IoTaskPool::get().spawn(async move { if let Some(f) = d.await { let _ = tx.send(if new { Back::NewAt(f.path().into()) } else { Back::Folder(f.path().into()) }); } }).detach();
}
fn cli() -> PathBuf { std::env::current_exe().map(|p| p.with_file_name("forja")).unwrap_or_else(|_| "forja".into()) }
fn build(ed: &mut Ed, target: &'static str, name: &str) {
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

fn ui(mut ctx: Single<&mut EguiContext, With<PrimaryEguiContext>>, mut ed: ResMut<Ed>, mut st: view::Stage, mut ready: Local<bool>) {
    let ctx = ctx.get_mut().clone();
    if !*ready { theme::apply(&ctx); *ready = true; }
    // Mesmo parado, acorda para ver o que a IA gravou.
    ctx.request_repaint_after(std::time::Duration::from_millis(300));
    let mut root = egui::Ui::new(ctx.clone(), "raiz".into(), egui::UiBuilder::new().layer_id(egui::LayerId::background()).max_rect(ctx.viewport_rect()));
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
        match ed.tab { Tab::Scene => view::scene(ui, ed, &mut st), Tab::Game => view::game(ui, ed, &mut st), Tab::Code => code(ui, ed) }
    });
    if ed.show_ai { ai_window(&ctx, ed); }
}

fn keys(ctx: &egui::Context, ed: &mut Ed) {
    use egui::{Key, Modifiers};
    let hit = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_key(m, k));
    if hit(Modifiers::COMMAND, Key::P) { ed.acts.push(if ed.mode == Mode::Edit { Act::Play } else { Act::Stop }); }
    if hit(Modifiers::COMMAND, Key::S) { if ed.tab == Tab::Code { save_code(ed); } else { ed.commit(true); } }
    if ed.mode != Mode::Edit || ctx.egui_wants_keyboard_input() || ed.tab == Tab::Code { return; }
    if hit(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z) { ed.step(false); }
    if hit(Modifiers::COMMAND, Key::Z) { ed.step(true); }
    if hit(Modifiers::COMMAND, Key::D) { duplicate(ed); }
    if hit(Modifiers::NONE, Key::Delete) || hit(Modifiers::NONE, Key::Backspace) { delete(ed); }
    for (k, t) in [(Key::W, Tool::Move), (Key::E, Tool::Rotate), (Key::R, Tool::Scale)] { if hit(Modifiers::NONE, k) { ed.tool = t; } }
}

fn welcome(ui: &mut egui::Ui, ed: &mut Ed) {
    egui::CentralPanel::default().frame(egui::Frame::new().fill(BG)).show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() * 0.16).max(20.0));
            ui.label(RichText::new("Forja").size(44.0).strong().color(ACCENT));
            ui.label(RichText::new("Crie jogos de celular junto com a sua IA").size(15.0).color(DIM));
            ui.add_space(28.0);
            egui::Frame::new().fill(PANEL).corner_radius(14).inner_margin(22).show(ui, |ui| {
                ui.set_width(420.0);
                ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                    ui.label(RichText::new("Novo jogo").strong());
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut ed.new_name).desired_width(270.0).margin(egui::Margin::symmetric(8, 6)));
                        if ui.add_enabled(!plain(&ed.new_name).is_empty(), egui::Button::new(RichText::new("Criar…").strong().color(Color32::BLACK)).fill(ACCENT)).clicked() { pick(ed, true); }
                    });
                    ui.add_space(12.0);
                    if ui.button("Abrir um projeto…").clicked() { pick(ed, false); }
                    if !ed.recent.is_empty() {
                        ui.add_space(14.0);
                        ui.label(RichText::new("Recentes").strong());
                        for p in ed.recent.clone() {
                            let n = ops::load_project(&p).map(|x| x.name).unwrap_or_default();
                            if ui.add(egui::Button::new(n).frame(false)).on_hover_text(p.display().to_string()).clicked() { ed.acts.push(Act::Open(p)); }
                        }
                    }
                });
            });
            for (l, m) in ed.log.iter().rev().filter(|l| l.0 == Level::Error).take(1) { ui.add_space(12.0); ui.label(RichText::new(m).color(tint(*l))); }
        });
    });
}

fn toolbar(ui: &mut egui::Ui, ed: &mut Ed) {
    let d = ed.doc.as_ref().unwrap();
    let (name, scene, scenes) = (d.project.name.clone(), d.name.clone(), d.scenes.clone());
    let full = ui.max_rect();
    ui.horizontal_centered(|ui| {
        ui.menu_button(RichText::new(format!("{name}")).strong(), |ui| {
            if ui.button("Abrir outro projeto…").clicked() { pick(ed, false); }
            if ui.button("Tela inicial").clicked() { ed.commit(true); ed.acts.push(Act::Stop); ed.doc = None; }
        });
        if ed.doc.is_none() { return; }
        egui::ComboBox::from_id_salt("cena").selected_text(format!("Cena: {scene}")).show_ui(ui, |ui| {
            for s in scenes { if ui.selectable_label(s == scene, &s).clicked() && s != scene { ed.acts.push(Act::Scene(s)); } }
        });
        let (u, r) = ed.can();
        let edit = ed.mode == Mode::Edit;
        if ui.add_enabled(u && edit, egui::Button::new("⮪")).on_hover_text("Desfazer (⌘Z). Também desfaz o que a IA mudou").clicked() { ed.step(true); }
        if ui.add_enabled(r && edit, egui::Button::new("⮫")).on_hover_text("Refazer (⇧⌘Z)").clicked() { ed.step(false); }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button(RichText::new("✨ Conectar IA").color(ACCENT)).clicked() { ed.show_ai = !ed.show_ai; }
            let busy = ed.busy.clone();
            ui.add_enabled_ui(busy.is_none(), |ui| ui.menu_button("Gerar app", |ui| {
                if ui.button("Android (APK)").clicked() { build(ed, "android", "APK de Android"); }
                if ui.button("iOS (simulador)").clicked() { build(ed, "ios_simulator", "app de iOS"); }
            }));
            if let Some(b) = busy { ui.spinner(); ui.label(RichText::new(b).color(DIM)); }
        });
    });
    if ed.doc.is_none() { return; }
    // Jogar fica no meio da janela, sempre no mesmo lugar.
    let c = egui::Rect::from_center_size(full.center(), egui::vec2(190.0, 32.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(c).layout(Layout::left_to_right(Align::Center)), |ui| {
        if ed.mode == Mode::Edit {
            ui.add_space(45.0);
            if ui.add(egui::Button::new(RichText::new("▶  Jogar").strong().color(Color32::BLACK)).fill(GREEN).min_size(egui::vec2(100.0, 30.0))).on_hover_text("⌘P").clicked() { ed.acts.push(Act::Play); }
        } else {
            if ui.add(egui::Button::new(if ed.mode == Mode::Paused { "▶ Continuar" } else { "⏸ Pausar" }).min_size(egui::vec2(90.0, 30.0))).clicked() { ed.acts.push(Act::Pause); }
            if ui.add(egui::Button::new(RichText::new("■  Parar").strong().color(Color32::WHITE)).fill(Color32::from_rgb(190, 60, 60)).min_size(egui::vec2(90.0, 30.0))).on_hover_text("⌘P").clicked() { ed.acts.push(Act::Stop); }
        }
    });
}

fn tabs(ui: &mut egui::Ui, ed: &mut Ed) {
    for (t, n) in [(Tab::Scene, "Cena"), (Tab::Game, "Jogo")] { if ui.selectable_label(ed.tab == t, n).clicked() { ed.tab = t; } }
    if let Some(c) = &ed.code { let n = format!("{}{}", c.path.rsplit('/').next().unwrap(), if c.text != c.saved { " •" } else { "" }); if ui.selectable_label(ed.tab == Tab::Code, n).clicked() { ed.tab = Tab::Code; } }
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| match ed.tab {
        Tab::Scene => for (t, n, k) in [(Tool::Scale, "Escala", "R"), (Tool::Rotate, "Girar", "E"), (Tool::Move, "Mover", "W")] { if ui.selectable_label(ed.tool == t, n).on_hover_text(k).clicked() { ed.tool = t; } },
        Tab::Game => {
            egui::ComboBox::from_id_salt("aparelho").selected_text(view::DEVICES[ed.device].0).show_ui(ui, |ui| for (i, d) in view::DEVICES.iter().enumerate() { ui.selectable_value(&mut ed.device, i, d.0); });
            if ui.button("⟲").on_hover_text("Girar a tela").clicked() { ed.landscape = !ed.landscape; }
        }
        Tab::Code => if ui.button("Salvar").on_hover_text("⌘S").clicked() { save_code(ed); },
    });
}

/// Modelos prontos do menu Adicionar.
fn presets() -> Vec<(&'static str, &'static str, Value)> {
    let solid = |s: &str, c: &str| json!({"mesh": {"shape": s, "color": c}, "collider": {}, "rigidbody": {"kind": "static"}});
    vec![
        ("Caixa", "box", solid("box", "#c9ced8")), ("Esfera", "sphere", solid("sphere", "#c9ced8")), ("Cápsula", "capsule", json!({"mesh": {"shape": "capsule", "size": [0.8, 1.6, 0.8], "color": "#ff7a3d"}, "collider": {}, "rigidbody": {"kind": "dynamic", "lock_rotation": true}})),
        ("Cilindro", "cylinder", solid("cylinder", "#c9ced8")), ("Chão", "ground", json!({"mesh": {"shape": "box", "size": [10, 1, 10], "color": "#7cc96b"}, "collider": {}, "rigidbody": {"kind": "static"}})),
        ("-", "", json!({})), ("Sol", "sun", json!({"light": {"kind": "directional", "intensity": 8000, "shadows": true}})), ("Lâmpada", "lamp", json!({"light": inspector::initial("light")})), ("Câmera", "camera", json!({"camera": {}})), ("Partículas", "particles", json!({"particles": {"rate": 20}})),
        ("-", "", json!({})), ("Texto", "text", json!({"text": inspector::initial("text")})), ("Botão", "button", json!({"button": inspector::initial("button")})), ("Joystick", "joystick", json!({"joystick": inspector::initial("joystick")})), ("Barra", "bar", json!({"bar": inspector::initial("bar")})),
        ("-", "", json!({})), ("Vazio", "object", json!({})),
    ]
}
fn add(ed: &mut Ed, base: &str, comps: Value, at: Vec3) {
    let Some(d) = &ed.doc else { return };
    let id = d.free_id(base);
    let mut v = json!({"id": id, "components": comps});
    let r = |x: f32| (x * 10.0).round() / 10.0;
    if base == "sun" { v["rotation"] = json!([-50, 35, 0]); v["position"] = json!([0, 6, 0]); } else { v["position"] = json!([r(at.x), r(at.y.max(0.0)) + 0.5, r(at.z)]); }
    let o: GameObject = serde_json::from_value(v).expect("modelo pronto valido");
    ed.edit(|s| s.objects.push(o));
    ed.selected = Some(id);
}
fn family(ed: &Ed, id: &str) -> Vec<String> {
    let mut v = vec![id.to_string()];
    let objs = &ed.doc.as_ref().unwrap().scene.objects;
    let mut i = 0;
    while i < v.len() { let p = v[i].clone(); v.extend(objs.iter().filter(|o| o.parent.as_ref() == Some(&p)).map(|o| o.id.clone())); i += 1; }
    v
}
fn delete(ed: &mut Ed) { if let Some(id) = ed.selected.take() { let f = family(ed, &id); ed.edit(|s| s.objects.retain(|o| !f.contains(&o.id))); ed.commit(true); } }
fn duplicate(ed: &mut Ed) {
    let Some(id) = ed.selected.clone() else { return };
    let fam = family(ed, &id);
    let mut names = std::collections::HashMap::new();
    let mut first = None;
    for f in fam {
        let d = ed.doc.as_ref().unwrap();
        let Some(mut o) = d.scene.objects.iter().find(|o| o.id == f).cloned() else { continue };
        let n = d.free_id(&format!("{}_2", o.id));
        names.insert(o.id.clone(), n.clone());
        if first.is_none() { o.position[0] += 1.0; first = Some(n.clone()); }
        o.parent = o.parent.map(|p| names.get(&p).cloned().unwrap_or(p));
        o.id = n;
        ed.edit(|s| s.objects.push(o));
    }
    ed.commit(true);
    ed.selected = first;
}

fn tree(ui: &mut egui::Ui, ed: &mut Ed) {
    ui.add_space(6.0);
    let edit = ed.mode == Mode::Edit;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Objetos").strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.add_enabled_ui(edit, |ui| ui.menu_button("+ Adicionar", |ui| {
            for (n, id, c) in presets() { if n == "-" { ui.separator(); } else if ui.button(n).clicked() { add(ed, id, c, Vec3::ZERO); } }
        })));
    });
    ui.add(egui::TextEdit::singleline(&mut ed.search).hint_text("Buscar").desired_width(f32::INFINITY));
    let d = ed.doc.as_ref().unwrap();
    let objs = &d.scene.objects;
    let q = ed.search.to_lowercase();
    let mut rows: Vec<(usize, usize)> = vec![];
    if q.is_empty() {
        fn walk(objs: &[GameObject], p: Option<&str>, deep: usize, out: &mut Vec<(usize, usize)>) {
            if deep > 32 { return; }
            for (i, o) in objs.iter().enumerate() { if o.parent.as_deref() == p { out.push((i, deep)); walk(objs, Some(&o.id), deep + 1, out); } }
        }
        walk(objs, None, 0, &mut rows);
    } else { rows = objs.iter().enumerate().filter(|(_, o)| o.id.to_lowercase().contains(&q)).map(|(i, _)| (i, 0)).collect(); }
    let files: Vec<String> = d.files.iter().filter(|f| f.ends_with(".rhai")).cloned().collect();
    let (mut pick_id, mut act) = (None, None);
    let h = ui.available_height();
    egui::ScrollArea::vertical().id_salt("objetos").max_height(h - 40.0 - 28.0 * files.len().min(6) as f32).auto_shrink([false, true]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        for (i, deep) in rows {
            let o = &objs[i];
            let sel = ed.selected.as_ref() == Some(&o.id);
            let (rect, r) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 23.0), egui::Sense::click());
            let p = ui.painter_at(rect);
            let fill = if sel { ui.visuals().selection.bg_fill } else if r.hovered() { CARD } else { Color32::TRANSPARENT };
            p.rect_filled(rect, 5, fill);
            if let Some(t) = d.flash.get(&o.id) { p.rect_filled(rect, 5, BLUE.gamma_multiply(0.4 * (1.0 - t.elapsed().as_secs_f32() / 2.5).max(0.0))); }
            let x = rect.left() + 10.0 + deep as f32 * 14.0;
            p.circle_filled(egui::pos2(x, rect.center().y), 3.5, inspector::dot(&o.components));
            p.text(egui::pos2(x + 11.0, rect.center().y), egui::Align2::LEFT_CENTER, &o.id, egui::FontId::proportional(13.0), if o.active { TEXT } else { DIM });
            if !o.active { p.text(rect.right_center() - egui::vec2(8.0, 0.0), egui::Align2::RIGHT_CENTER, "molde", egui::FontId::proportional(10.5), DIM); }
            if r.clicked() || r.secondary_clicked() { pick_id = Some(o.id.clone()); }
            r.context_menu(|ui| {
                if ui.add_enabled(edit, egui::Button::new("Duplicar   ⌘D")).clicked() { act = Some(0); }
                if ui.add_enabled(edit, egui::Button::new("Excluir   ⌫")).clicked() { act = Some(1); }
            });
        }
    });
    ui.separator();
    ui.label(RichText::new("Scripts").strong());
    let mut open = None;
    egui::ScrollArea::vertical().id_salt("scripts").auto_shrink([false, true]).show(ui, |ui| for f in files { if ui.add(egui::Button::new(f.trim_start_matches("scripts/")).frame(false)).clicked() { open = Some(f); } });
    if let Some(i) = pick_id { let molde = |e: &Ed| e.object().is_some_and(|o| !o.active); let was = molde(ed); ed.selected = Some(i); if was || molde(ed) { ed.acts.push(Act::Show); } }
    match act { Some(0) => duplicate(ed), Some(1) => delete(ed), _ => {} }
    if let Some(f) = open { open_code(ed, &f); }
}

fn open_code(ed: &mut Ed, f: &str) {
    if let Some(c) = &ed.code && c.path != f && c.text != c.saved { save_code(ed); }
    let root = ed.doc.as_ref().unwrap().root.clone();
    if ed.code.as_ref().is_none_or(|c| c.path != f) {
        match std::fs::read_to_string(root.join(f)) { Ok(t) => ed.code = Some(Code { path: f.into(), saved: t.clone(), error: forja_core::validate::syntax_error(&t), text: t }), Err(e) => { ed.say(Level::Error, e.to_string()); return } }
    }
    ed.tab = Tab::Code;
}
fn save_code(ed: &mut Ed) {
    let (Some(c), Some(d)) = (&mut ed.code, &ed.doc) else { return };
    match ops::inside(&d.root, &c.path).and_then(|p| ops::write(&p, &c.text)) { Ok(()) => c.saved = c.text.clone(), Err(e) => ed.say(Level::Error, e) }
}
fn code(ui: &mut egui::Ui, ed: &mut Ed) {
    let Some(c) = &mut ed.code else { ed.tab = Tab::Scene; return };
    if let Some(e) = &c.error { egui::Frame::new().fill(Color32::from_rgb(70, 30, 32)).inner_margin(8).show(ui, |ui| { ui.set_width(ui.available_width()); ui.label(RichText::new(e).color(Color32::from_rgb(255, 190, 190))); }); }
    egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
        ui.horizontal_top(|ui| {
            ui.add_space(8.0);
            let n: String = (1..=c.text.lines().count().max(1)).map(|i| format!("{i:>3}\n")).collect();
            ui.add(egui::Label::new(RichText::new(n).monospace().color(Color32::from_rgb(84, 92, 106))).selectable(false));
            let r = ui.add(egui::TextEdit::multiline(&mut c.text).code_editor().frame(egui::Frame::NONE).desired_width(f32::INFINITY).desired_rows(30));
            if r.changed() { c.error = forja_core::validate::syntax_error(&c.text); }
        });
    });
}

fn inspect(ui: &mut egui::Ui, ed: &mut Ed) {
    ui.add_space(6.0);
    let edit = ed.mode == Mode::Edit;
    if !edit { ui.label(RichText::new("Pare o jogo para editar").color(YELLOW)); }
    let d = ed.doc.as_ref().unwrap();
    let Some(o) = ed.object().cloned() else {
        ui.label(RichText::new("Cena").size(16.0).strong());
        ui.label(RichText::new("Selecione um objeto para ver os detalhes dele.").color(DIM));
        ui.add_space(6.0);
        let mut v = json!(d.scene.settings);
        let mut ch = false;
        ui.add_enabled_ui(edit, |ui| ch = inspector::settings(ui, v.as_object_mut().unwrap()));
        if ch { match serde_json::from_value(v) { Ok(s) => ed.edit(|x| x.settings = s), Err(e) => ed.say(Level::Error, e.to_string()) } }
        return;
    };
    let (files, ids): (Vec<String>, Vec<String>) = (d.files.clone(), d.scene.objects.iter().map(|o| o.id.clone()).collect());
    let mut v = json!(o);
    let (mut ch, mut rename) = (false, None);
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| ui.add_enabled_ui(edit, |ui| {
        ui.horizontal(|ui| {
            let k = egui::Id::new(("nome", &o.id));
            let mut t: String = ui.data(|d| d.get_temp(k)).unwrap_or_else(|| o.id.clone());
            let r = ui.add(egui::TextEdit::singleline(&mut t).font(egui::FontId::proportional(15.0)).desired_width(ui.available_width() - 90.0));
            if r.lost_focus() && t != o.id { rename = Some(t.trim().to_string()); ui.data_mut(|d| d.remove::<String>(k)); } else { ui.data_mut(|d| d.insert_temp(k, t)); }
            let mut m = !o.active;
            if ui.checkbox(&mut m, "Molde").on_hover_text("Não aparece no jogo; scripts criam cópias com create(\"nome\", x, y, z)").changed() { v["active"] = json!(!m); ch = true; }
        });
        ui.add_space(4.0);
        for (k, n, s, def) in [("position", "Posição", 0.05, [0.0; 3]), ("rotation", "Rotação", 1.0, [0.0; 3]), ("scale", "Escala", 0.02, [1.0; 3])] {
            ui.horizontal(|ui| {
                inspector::name(ui, n, 62.0);
                let mut x = v.get(k).cloned().unwrap_or(json!(def));
                if inspector::vector(ui, &mut x, s) { v[k] = x; ch = true; }
            });
        }
        ui.horizontal(|ui| {
            inspector::name(ui, "Etiquetas", 62.0);
            let k = egui::Id::new(("tags", &o.id));
            let mut t: String = ui.data(|d| d.get_temp(k)).unwrap_or_else(|| o.tags.join(", "));
            let r = ui.add(egui::TextEdit::singleline(&mut t).hint_text("coin, enemy").desired_width(f32::INFINITY));
            if r.changed() { v["tags"] = json!(t.split(',').map(str::trim).filter(|s| !s.is_empty()).collect::<Vec<_>>()); ch = true; }
            if r.has_focus() { ui.data_mut(|d| d.insert_temp(k, t)); } else { ui.data_mut(|d| d.remove::<String>(k)); }
        });
        ui.add_space(6.0);
        let comps = v["components"].as_object_mut().unwrap();
        ch |= inspector::components(ui, comps, &inspector::Files { files: &files, ids: &ids });
        ui.add_space(4.0);
        ui.menu_button("+ Componente", |ui| for c in inspector::all() {
            if !comps.contains_key(&c) && ui.button(inspector::title(&c)).clicked() { comps.insert(c.clone(), inspector::initial(&c)); ch = true; }
        });
    }));
    if ch {
        match serde_json::from_value::<GameObject>(v) { Ok(n) => ed.edit(|s| if let Some(x) = s.objects.iter_mut().find(|x| x.id == o.id) { *x = n; }), Err(e) => ed.say(Level::Error, e.to_string()) }
    }
    if let Some(n) = rename {
        if n.is_empty() || ids.contains(&n) { ed.say(Level::Error, format!("O nome '{n}' já existe ou está vazio")); } else {
            ed.edit(|s| for x in &mut s.objects {
                if x.id == o.id { x.id = n.clone(); }
                if x.parent.as_ref() == Some(&o.id) { x.parent = Some(n.clone()); }
                if let Some(c) = &mut x.components.camera && c.follow.as_ref() == Some(&o.id) { c.follow = Some(n.clone()); }
            });
            ed.say(Level::Warn, format!("'{}' agora é '{n}'. Scripts que usam o nome antigo precisam mudar também", o.id));
            ed.selected = Some(n);
        }
    }
}

fn tint(l: Level) -> Color32 { match l { Level::Info => TEXT, Level::Ai => BLUE, Level::Ok => GREEN, Level::Warn => YELLOW, Level::Error => RED } }
fn console(ui: &mut egui::Ui, ed: &mut Ed) {
    let issues = ed.doc.as_ref().unwrap().issues.clone();
    ui.horizontal(|ui| {
        if ui.selectable_label(!ed.problems, "Atividade").clicked() { ed.problems = false; }
        let n = issues.len();
        if ui.selectable_label(ed.problems, RichText::new(format!("Problemas ({n})")).color(if issues.iter().any(|i| i.level == "error") { RED } else if n > 0 { YELLOW } else { TEXT })).clicked() { ed.problems = true; }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| if !ed.problems && ui.small_button("Limpar").clicked() { ed.log.clear(); });
    });
    egui::ScrollArea::vertical().auto_shrink([false, false]).stick_to_bottom(!ed.problems).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        if ed.problems {
            if issues.is_empty() { ui.label(RichText::new("Nenhum problema nesta cena").color(GREEN)); }
            for i in issues {
                let t = format!("{}{}. Conserto: {}", if i.object.is_empty() { String::new() } else { format!("{}: ", i.object) }, i.message, i.fix);
                if ui.add(egui::Label::new(RichText::new(t).color(if i.level == "error" { RED } else { YELLOW })).sense(egui::Sense::click())).clicked() && !i.object.is_empty() { ed.selected = Some(i.object.clone()); }
            }
        } else { for (l, m) in &ed.log { ui.label(RichText::new(m).color(tint(*l))); } }
    });
}

fn ai_window(ctx: &egui::Context, ed: &mut Ed) {
    let root = ed.doc.as_ref().unwrap().root.clone();
    let mut open = true;
    egui::Window::new("Conectar IA").open(&mut open).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
        ui.set_width(520.0);
        ui.label("Cole um destes no terminal. Depois peça o que quiser: o que a IA mudar aparece aqui na hora, e ⌘Z desfaz.");
        let q = |p: &Path| format!("'{}'", p.display().to_string().replace('\'', "'\\''"));
        let cmd = format!("{} -p {} mcp", q(&cli()), q(&root));
        for (n, c) in [("Claude Code", format!("claude mcp add forja -- {cmd}")), ("Codex", format!("codex mcp add forja -- {cmd}"))] {
            ui.add_space(8.0);
            ui.horizontal(|ui| { ui.label(RichText::new(n).strong()); if ui.small_button("Copiar").clicked() { ui.ctx().copy_text(c.clone()); } });
            egui::Frame::new().fill(BG).corner_radius(6).inner_margin(8).show(ui, |ui| { ui.set_width(ui.available_width()); ui.add(egui::Label::new(RichText::new(&c).monospace().small()).wrap()); });
        }
    });
    if !open { ed.show_ai = false; }
}

/// Roteiro de teste do proprio app, com fotos da janela: FORJA_EDITOR_TEST=pasta.
fn selftest(mut cmd: Commands, mut n: Local<u32>, time: Res<Time<Real>>, mut ed: ResMut<Ed>, mut exit: MessageWriter<AppExit>, mut inp: MessageWriter<bevy::input::touch::TouchInput>) {
    use bevy::render::view::screenshot::{Screenshot, save_to_disk};
    let dir = PathBuf::from(std::env::var_os("FORJA_EDITOR_TEST").unwrap());
    let t = time.elapsed_secs();
    let mut shot = |n: &str| { cmd.spawn(Screenshot::primary_window()).observe(save_to_disk(dir.join(n))); };
    let steps = [3.0, 4.0, 4.5, 5.5, 6.0, 6.8, 7.6, 8.4, 9.4, 11.4, 12.5, 14.0, 15.0];
    if *n as usize >= steps.len() || t < steps[*n as usize] { return; }
    let root = ed.doc.as_ref().unwrap().root.clone();
    let x = |e: &Ed| e.object().map(|o| o.position[0]);
    let on_disk = || ops::load_scene(&root, "main").unwrap();
    match *n {
        0 => { ed.selected = Some("player".into()); ed.tab = Tab::Scene; }
        1 => shot("1-cena.png"),
        2 => ed.edit(|s| s.objects.iter_mut().find(|o| o.id == "player").unwrap().position[0] = 3.0),
        3 => { assert_eq!(on_disk().objects.iter().find(|o| o.id == "player").unwrap().position[0], 3.0, "a edicao nao foi gravada"); ed.step(true); assert_eq!(x(&ed), Some(0.0), "desfazer falhou"); ed.step(false); assert_eq!(x(&ed), Some(3.0), "refazer falhou"); ed.step(true); }
        4 => { duplicate(&mut ed); let f = family(&ed, "player_2"); assert_eq!(f.len(), 4, "filhos nao foram copiados: {f:?}"); delete(&mut ed); assert!(!on_disk().objects.iter().any(|o| o.id.ends_with("_2_2") || o.id == "player_2")); }
        5 => { let o = std::process::Command::new(cli()).arg("-p").arg(&root).args(["edit", r##"{"scene":"main","upsert":[{"id":"torre","position":[3,1.5,2],"components":{"mesh":{"shape":"cylinder","size":[1.5,3,1.5],"color":"#8a6cff"},"collider":{}}}]}"##]).output().unwrap(); assert!(o.status.success()); }
        6 => { assert!(ed.doc.as_ref().unwrap().scene.objects.iter().any(|o| o.id == "torre"), "a mudanca da IA nao chegou"); shot("2-ia.png"); }
        7 => { println!("LOG {:?}", ed.log.iter().map(|l| &l.1).collect::<Vec<_>>()); ed.step(true); assert!(!on_disk().objects.iter().any(|o| o.id == "torre"), "desfazer a IA falhou"); ed.acts.push(Act::Play); }
        8 => { inp.write(bevy::input::touch::TouchInput { phase: bevy::input::touch::TouchPhase::Started, position: Vec2::new(87.0, 700.0), window: Entity::PLACEHOLDER, force: None, id: 9 }); }
        9 => shot("3-jogando.png"),
        10 => ed.acts.push(Act::Stop),
        11 => { assert!(ed.mode == Mode::Edit && !ed.log.iter().any(|l| l.0 == Level::Error), "{:?}", ed.log.iter().map(|l| &l.1).collect::<Vec<_>>()); ed.tab = Tab::Scene; ed.show_ai = true; ed.selected = None; shot("4-fim.png"); }
        _ => { println!("TESTE OK"); exit.write(AppExit::Success); }
    }
    *n += 1;
}
