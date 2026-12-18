//! App que executa um projeto Forja. No celular, o projeto vai dentro do app.
use bevy::{prelude::*, window::{AppLifecycle, ScreenEdge, WindowMode}, winit::{UpdateMode, WinitSettings}};
use std::time::{Duration, Instant};
use forja_runtime::ForjaPlugin;

#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "android")]
mod android;
#[cfg(feature = "dev")]
pub mod dev;

pub fn app(project: Option<String>) -> App {
    let mobile = cfg!(any(target_os = "ios", target_os = "android"));
    let mut assets = AssetPlugin::default();
    let root = project.as_ref().map(|p| forja_runtime::SoundRoot(bevy::asset::io::file::FileAssetReader::get_base_path().join(p)));
    if let Some(p) = project { assets.file_path = p; }
    let mut app = App::new();
    // Modo de teste: baixa o projeto do editor antes de abrir e le os arquivos dessa copia.
    #[cfg(feature = "dev")]
    let dev = dev::start();
    #[cfg(feature = "dev")]
    if let Some(s) = &dev { dev::register_source(&mut app, s); }
    // Android: arquivos de pacote baixado (fast_follow, on_demand) vem da pasta da Play; o resto, do APK.
    // No Modo de teste quem le e a copia do editor (dev.rs), com tudo junto.
    #[cfg(all(target_os = "android", feature = "dev"))]
    if dev.is_none() { android::register_source(&mut app); }
    #[cfg(all(target_os = "android", not(feature = "dev")))]
    android::register_source(&mut app);
    #[cfg(feature = "dev")]
    let log = bevy::log::LogPlugin { custom_layer: dev::log_layer, ..default() };
    #[cfg(not(feature = "dev"))]
    let log = bevy::log::LogPlugin::default();
    app.add_plugins(DefaultPlugins.set(assets).set(log).set(WindowPlugin {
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
    })).insert_resource(winit(mobile)).add_plugins(ForjaPlugin).add_systems(Update, pause_audio);
    if let Some(r) = root { app.insert_resource(r); }
    // Celular: no maximo 60 quadros/s, mesmo em tela de 120 Hz (bateria e calor; docs/LIGHTWEIGHT.md).
    if mobile { app.insert_resource(Pace(Instant::now())).add_systems(Last, cap_fps); }
    #[cfg(target_os = "ios")]
    { ios::register(); app.add_plugins(ios::plugin); }
    #[cfg(target_os = "android")]
    forja_runtime::device::install(android::call);
    #[cfg(feature = "dev")]
    if let Some(s) = dev { dev::plugin(&mut app, s); }
    app
}
/// Desktop: o padrao de jogo do Bevy. Celular: sem foco (outra tela por cima, app em segundo
/// plano), acorda so 1 vez por segundo em vez de desenhar sem parar.
fn winit(mobile: bool) -> WinitSettings {
    if !mobile { return WinitSettings::game(); }
    WinitSettings { focused_mode: UpdateMode::Continuous, unfocused_mode: UpdateMode::reactive_low_power(Duration::from_secs(1)) }
}

/// Inicio do quadro anterior, para o teto de quadros por segundo.
#[derive(Resource)]
struct Pace(Instant);
/// Um pouco abaixo de 1/60 s: em tela de 60 Hz quem segura e a propria tela (vsync); em 120 Hz a
/// espera faz pular um quadro sim, outro nao, e o jogo fica em 60.
const FRAME: Duration = Duration::from_micros(15_500);
fn cap_fps(mut p: ResMut<Pace>) {
    let e = p.0.elapsed();
    if e < FRAME { std::thread::sleep(FRAME - e); }
    p.0 = Instant::now();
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
