//! Forja: app de computador para criar e jogar, ao lado da IA.
//! Este arquivo so monta o app; a logica fica em `app.rs` e cada parte da tela em `panels/`.
mod app;
mod delta;
mod doc;
mod icon;
mod import;
mod preview;
mod ds;
mod panels;
mod repaint;
mod selftest;
mod theme;

use app::{ProjectReader, ui, work};
use bevy::{asset::{UnapprovedPathMode, io::{AssetSourceBuilder, AssetSourceId}}, camera::{CameraOutputMode, visibility::RenderLayers}, prelude::*, winit::WinitSettings};
use bevy_egui::{EguiGlobalSettings, EguiPlugin, EguiPrimaryContextPass, PrimaryEguiContext};
use doc::{Act, Ed};
use forja_runtime::{EditMode, ForjaPlugin, OffscreenTarget};
use panels::viewport;

fn main() {
    forja_runtime::thrift::lean();
    let mut ed = Ed::default();
    if let Some(p) = std::env::args().nth(1).filter(|a| !a.starts_with('-')) { ed.acts.push(Act::Open(p.into())); }
    let mut app = App::new();
    app.register_asset_source(AssetSourceId::Default, AssetSourceBuilder::new(|| Box::new(ProjectReader)))
        .add_plugins(DefaultPlugins.set(AssetPlugin { unapproved_path_mode: UnapprovedPathMode::Forbid, ..default() }).set(WindowPlugin {
            // macOS: barra de titulo transparente e conteudo por baixo dela; a toolbar faz o papel dela (BRASA_2 §2.1).
            primary_window: Some(Window { title: "Forja".into(), resolution: (1440, 900).into(), titlebar_transparent: true, fullsize_content_view: true, titlebar_show_title: false, ..default() }), ..default()
        })
        // Bug do Bevy 0.20.1: o TextInputPlugin grava `window.ime_enabled` em todo quadro, a janela
        // fica "alterada" e o editor parado redesenhava a 144 quadros/s (164% de CPU). O editor usa os
        // campos do egui, nao os do bevy_ui; sem o plugin, parado volta a 0 quadros/s.
        .disable::<bevy::ui_widgets::TextInputPlugin>())
        .add_plugins((EguiPlugin::default(), ForjaPlugin, repaint::plugin, icon::plugin, preview::plugin))
        .insert_resource(ClearColor(Color::srgb(0.07, 0.08, 0.1)))
        .insert_resource(WinitSettings::desktop_app())
        .insert_resource(EditMode)
        .insert_resource(OffscreenTarget { image: Handle::default(), scale: 1.0 })
        .insert_resource(ed)
        .init_resource::<viewport::View>()
        .add_systems(Startup, (setup, viewport::spawn_camera, app::wake_on_hub))
        .add_systems(Update, (work, app::redesenho_bevy))
        .add_systems(EguiPrimaryContextPass, (ui, panels::toolbar::drag_window).chain());
    if std::env::var_os("FORJA_EDITOR_TEST").is_some() { app.add_systems(Update, selftest::selftest.after(work)); }
    app.run();
}

fn setup(mut cmd: Commands, mut g: ResMut<EguiGlobalSettings>) {
    g.auto_create_primary_context = false;
    cmd.spawn((PrimaryEguiContext, Camera2d, RenderLayers::none(), Camera { order: 10, output_mode: CameraOutputMode::Write { blend_state: None, clear_color: ClearColorConfig::Default }, ..default() }));
}
