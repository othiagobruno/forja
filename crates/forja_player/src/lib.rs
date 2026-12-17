//! App que executa um projeto Forja. No celular, o projeto vai dentro do app.
use bevy::{prelude::*, window::{AppLifecycle, ScreenEdge, WindowMode}, winit::WinitSettings};
use forja_runtime::ForjaPlugin;

#[cfg(target_os = "ios")]
mod ios;
#[cfg(feature = "dev")]
pub mod dev;

pub fn app(project: Option<String>) -> App {
    let mobile = cfg!(any(target_os = "ios", target_os = "android"));
    let mut assets = AssetPlugin::default();
    if let Some(p) = project { assets.file_path = p; }
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(assets).set(WindowPlugin {
        primary_window: Some(Window {
            title: "Forja".into(),
            resolution: (390, 844).into(),
            resizable: !mobile,
            mode: if mobile { WindowMode::BorderlessFullscreen(MonitorSelection::Primary) } else { WindowMode::Windowed },
            prefers_home_indicator_hidden: true,
            prefers_status_bar_hidden: true,
            preferred_screen_edges_deferring_system_gestures: ScreenEdge::Bottom,
            ..default()
        }),
        ..default()
    })).insert_resource(WinitSettings::game()).add_plugins(ForjaPlugin).add_systems(Update, pause_audio);
    #[cfg(target_os = "ios")]
    { ios::register(); app.add_plugins(ios::plugin); }
    #[cfg(feature = "dev")]
    app.add_plugins(dev::plugin);
    app
}
/// No Android o som continua com o app minimizado se ninguem pausar.
fn pause_audio(mut life: MessageReader<AppLifecycle>, sinks: Query<&AudioSink>) {
    for l in life.read() {
        match l { AppLifecycle::Suspended => sinks.iter().for_each(|s| s.pause()), AppLifecycle::Running => sinks.iter().for_each(|s| s.play()), _ => {} }
    }
}

#[cfg(target_os = "android")]
#[bevy_main]
fn main() { app(None).run(); }
