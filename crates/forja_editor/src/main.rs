//! Forja: app de computador para criar e jogar, ao lado da IA.
//! Este arquivo so monta o app; a logica fica em `app.rs` e cada parte da tela em `panels/`.
mod app;
mod awake;
mod delta;
mod doc;
mod icon;
mod import;
mod engine;
mod preview;
mod reload;
mod ds;
mod panels;
mod repaint;
mod selftest;
mod session;
mod textures;
mod theme;

use app::{ui, work};
use bevy::{asset::UnapprovedPathMode, camera::{CameraOutputMode, visibility::RenderLayers}, prelude::*, winit::WinitSettings};
use bevy_egui::{EguiGlobalSettings, EguiPlugin, EguiPrimaryContextPass, PrimaryEguiContext};
use doc::{Act, Ed};
use forja_runtime::{EditMode, ForjaPlugin, OffscreenTarget};
use panels::viewport;

fn main() {
    session::START.get_or_init(std::time::Instant::now);
    forja_runtime::thrift::lean();
    // Idioma da interface escolhido nas Preferencias (~/.forja/prefs.json).
    panels::prefs::load();
    let mut ed = Ed { muted: panels::prefs::muted(), ..Ed::default() };
    if let Some(p) = std::env::args().nth(1).filter(|a| !a.starts_with('-')) { ed.acts.push(Act::Open(p.into())); }
    // Suite bench do selftest: sem teto da tela (vsync) e com o medidor por fase (perf).
    let bench = std::env::var("FORJA_EDITOR_SUITE").is_ok_and(|s| s.split(',').any(|x| matches!(x.trim(), "bench" | "jogar")));
    // macOS: barra de titulo transparente e conteudo por baixo dela; a toolbar faz o papel dela (EDITOR_THEME §2.1).
    let mut win = Window { title: "Forja".into(), resolution: (1440, 900).into(), titlebar_transparent: true, fullsize_content_view: true, titlebar_show_title: false, present_mode: if bench { bevy::window::PresentMode::AutoNoVsync } else { default() }, ..default() };
    // Modo dev (FORJA_DEV_RESTORE): reabre o projeto, a cena e a janela de antes (session.rs).
    let restore = session::boot(&mut ed, &mut win);
    let mut app = App::new();
    // Os arquivos do projeto aberto, que muda com o app aberto (Act::Open).
    forja_runtime::ready::register(&mut app, &Default::default());
    app.add_plugins(DefaultPlugins.set(AssetPlugin { unapproved_path_mode: UnapprovedPathMode::Forbid, ..default() }).set(forja_runtime::thrift::log()).set(forja_runtime::thrift::graphics()).set(forja_runtime::thrift::threads()).set(WindowPlugin {
            primary_window: Some(win), ..default()
        })
        // Bug do Bevy 0.20.1: o TextInputPlugin grava `window.ime_enabled` em todo quadro, a janela
        // fica "alterada" e o editor parado redesenhava a 144 quadros/s (164% de CPU). O editor usa os
        // campos do egui, nao os do bevy_ui; sem o plugin, parado volta a 0 quadros/s.
        .disable::<bevy::ui_widgets::TextInputPlugin>())
        .add_plugins((EguiPlugin::default(), ForjaPlugin, repaint::plugin, reload::plugin, icon::plugin, preview::plugin, session::plugin, awake::plugin))
        .insert_resource(ClearColor(Color::srgb(0.07, 0.08, 0.1)))
        .insert_resource(WinitSettings::desktop_app())
        .insert_resource(EditMode)
        // Jogo rodando no editor em qualidade media (docs/EFFECTS.md, custo medido); FORJA_QUALITY=high pede a alta.
        .insert_resource(forja_runtime::visual::QualityLevel::editor())
        .insert_resource(OffscreenTarget { image: Handle::default(), scale: 1.0 })
        .insert_resource(ed)
        .init_resource::<viewport::View>()
        .add_systems(Startup, (setup, viewport::spawn_camera, app::wake_on_hub))
        .add_systems(Update, (work, app::redesenho_bevy, app::main_jobs))
        .add_systems(EguiPrimaryContextPass, (forja_runtime::perf::ui_start, ui, panels::toolbar::drag_window, forja_runtime::perf::ui_end).chain());
    if let Some(r) = restore { app.insert_resource(r); }
    if bench { forja_runtime::perf::plugin(&mut app, std::env::var_os("FORJA_PERF_GPU").is_some()); }
    if std::env::var_os("FORJA_EDITOR_TEST").is_some() { app.add_systems(Update, selftest::selftest.after(work)); }
    app.run();
}

fn setup(mut cmd: Commands, mut g: ResMut<EguiGlobalSettings>) {
    g.auto_create_primary_context = false;
    cmd.spawn((PrimaryEguiContext, Camera2d, RenderLayers::none(), Camera { order: 10, output_mode: CameraOutputMode::Write { blend_state: None, clear_color: ClearColorConfig::Default }, ..default() }));
}
