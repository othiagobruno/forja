//! App que executa um projeto Forja. No celular, o projeto vai dentro do app.
use bevy::{prelude::*, window::{AppLifecycle, ScreenEdge, WindowMode}, winit::{UpdateMode, WinitSettings}};
use bevy::platform::time::Instant;
use std::time::Duration;
use forja_runtime::{ForjaPlugin, frame_rate::MaxFps, rhythm::Rhythm};

#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "android")]
mod android;
#[cfg(any(target_os = "android", target_os = "ios"))]
mod packs;
#[cfg(feature = "dev")]
pub mod dev;

pub fn app(project: Option<String>) -> App {
    let mobile = cfg!(any(target_os = "ios", target_os = "android"));
    #[cfg(target_os = "ios")]
    let phone = ios::start();
    let mut assets = AssetPlugin::default();
    // Jogo exportado (app do Mac, pasta do Windows ou do Linux): roda sem projeto ao lado, como no celular. Na Web
    // quem segura os quadros e o navegador (e o sleep travaria a pagina).
    let exported = project.is_none() && !mobile && !cfg!(target_arch = "wasm32");
    let shipped = project.is_none() && !cfg!(feature = "dev");
    let project = project.or_else(bundled);
    #[cfg(not(target_arch = "wasm32"))]
    let root = project.as_ref().map(|p| forja_runtime::SoundRoot(bevy::asset::io::file::FileAssetReader::get_base_path().join(p)));
    let (title, landscape, id) = desktop_window(project.as_deref());
    if exported && let Some(dir) = save_dir(&id) && std::env::var_os("FORJA_SAVE_DIR").is_none() {
        // SAFETY: antes do App::new, quando o programa ainda nao abriu nenhuma outra thread.
        unsafe { std::env::set_var("FORJA_SAVE_DIR", dir) };
    }
    // `forja play`: the files of the project, in the version of `forja textures` when there is one.
    let from_project = (!mobile && !exported && !cfg!(target_arch = "wasm32")).then(|| project.clone()).flatten();
    if let Some(p) = project { assets.file_path = p; }
    #[cfg(all(feature = "dev", any(target_os = "android", target_os = "ios")))]
    trace_panics();
    let mut app = App::new();
    // Jogo publicado (celular, Web e jogo exportado, sem o modo de teste): um erro de comando nao fecha o jogo.
    // `forja run`, o APK de teste e os testes continuam fechando, para o erro aparecer.
    if shipped {
        app.set_error_handler(keep_playing);
        // Nor does something that the graphics card refused.
        forja_runtime::card_errors::keep_playing(&mut app);
    }
    if let Some(p) = from_project {
        let files = forja_runtime::ready::ProjectFiles::default();
        files.open(p.as_ref());
        files.look();
        forja_runtime::ready::register(&mut app, &files);
    }
    // Modo de teste: baixa o projeto do editor antes de abrir e le os arquivos dessa copia.
    #[cfg(feature = "dev")]
    let dev = dev::start();
    #[cfg(feature = "dev")]
    if let Some(s) = &dev { dev::register_source(&mut app, s); }
    // Phone: the files of a downloaded pack (fast_follow, on_demand) come from its folder; the others, from the app.
    // In Test mode it is the editor's copy that is read (dev.rs), with everything together.
    #[cfg(feature = "dev")]
    let own = dev.is_none();
    #[cfg(not(feature = "dev"))]
    let own = true;
    #[cfg(target_os = "android")]
    if own { packs::register_source(&mut app, || bevy::asset::io::android::AndroidAssetReader); }
    #[cfg(target_os = "ios")]
    if own { packs::register_source(&mut app, || bevy::asset::io::file::FileAssetReader::new("assets")); }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let _ = own;
    #[cfg(feature = "dev")]
    let log = bevy::log::LogPlugin { custom_layer: dev::log_layer, ..forja_runtime::thrift::log() };
    #[cfg(not(feature = "dev"))]
    let log = forja_runtime::thrift::log();
    app.add_plugins(DefaultPlugins.set(assets).set(log).set(forja_runtime::thrift::graphics()).set(forja_runtime::thrift::threads()).set(WindowPlugin {
        primary_window: Some(Window {
            title,
            resolution: if landscape { (844, 390).into() } else { (390, 844).into() },
            resizable: !mobile,
            mode: if mobile { WindowMode::BorderlessFullscreen(MonitorSelection::Primary) } else { WindowMode::Windowed },
            prefers_home_indicator_hidden: true,
            prefers_status_bar_hidden: true,
            preferred_screen_edges_deferring_system_gestures: ScreenEdge::Bottom,
            // Web: desenha no <canvas id="forja"> da pagina (native::web_index) e ocupa a janela toda.
            canvas: cfg!(target_arch = "wasm32").then(|| "#forja".into()),
            fit_canvas_to_parent: cfg!(target_arch = "wasm32"),
            ..default()
        }),
        ..default()
    })).insert_resource(winit(mobile)).add_plugins(ForjaPlugin).add_systems(Update, pause_audio);
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(r) = root { app.insert_resource(r); }
    // Celular e jogo exportado: no maximo 60 quadros/s, mesmo em tela de 120 Hz (bateria e calor; docs/LIGHTWEIGHT.md).
    // Mac de 120 Hz, test_scenes/vehicle exportado: de ~150% para ~55% de CPU.
    // The game can ask for another limit (set_max_fps), here and in `forja play`, which has none of its own.
    // On Android the pictures also stay on the screen for the same time, one after the other (forja_runtime rhythm.rs), and the clock
    // of the game is even (steady.rs). After a hitch the phone plays at most 6 steps in a frame: 15 of them would be another hitch.
    app.insert_resource(Rhythm::new(cfg!(target_os = "android"), (mobile || exported).then_some(60))).insert_resource(Started(Instant::now()));
    app.add_plugins(forja_runtime::steady::plugin).add_systems(Last, cap_fps);
    if mobile { app.world_mut().resource_mut::<Time<Virtual>>().set_max_delta(Duration::from_millis(100)); }
    // Nada se mexendo (menu parado): espera o proximo toque, tecla ou evento da janela em vez de desenhar sem parar
    // (forja_runtime idle.rs). No celular fica para quando houver prova no aparelho. FORJA_IDLE=0 desliga, para medir.
    if !mobile { app.world_mut().resource_mut::<forja_runtime::idle::Idle>().enabled = std::env::var("FORJA_IDLE").map_or(true, |v| v != "0"); }
    #[cfg(target_os = "ios")]
    {
        ios::register();
        app.add_plugins(ios::plugin);
        // Only now there is a log to write to.
        if let Err(e) = phone { warn!("phone: {e}"); }
    }
    #[cfg(target_os = "android")]
    forja_runtime::device::install(android::call);
    if !mobile { forja_runtime::device::on_computer(); }
    #[cfg(feature = "dev")]
    if let Some(s) = dev { dev::plugin(&mut app, s); }
    app
}
/// Jogo publicado: o erro que um comando ou sistema devolve (o mais comum: comando para um objeto que ja saiu da cena)
/// vira uma linha de aviso no log e o jogo segue. Um panico de verdade continua fechando o jogo.
fn keep_playing(mut e: bevy::ecs::error::BevyError, ctx: bevy::ecs::error::ErrorContext) {
    use bevy::ecs::error::{Severity, match_severity, warn};
    if let Some(p) = e.take_payload() { std::panic::resume_unwind(p); }
    if matches!(e.severity(), Severity::Panic) { warn(e, ctx) } else { match_severity(e, ctx) }
}
/// APK e app de teste: a queda vai para o log do aparelho (logcat no Android) com o rastro, para quem testa ver onde
/// foi. Sem isso o Android joga a mensagem fora e a tela so fica parada.
#[cfg(all(feature = "dev", any(target_os = "android", target_os = "ios")))]
fn trace_panics() {
    // SAFETY: antes do App::new, quando o programa ainda nao abriu nenhuma outra thread.
    unsafe { std::env::set_var("RUST_BACKTRACE", "1") };
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current().name().unwrap_or("?").to_string();
        bevy::log::error!("PANIC in thread '{thread}': {info}\n{}", std::backtrace::Backtrace::force_capture());
        before(info);
    }));
}
/// Jogo exportado para computador (forja_cli/src/desktop.rs): no app do Mac os arquivos do jogo ficam em
/// Contents/Resources/assets. No Windows e no Linux ficam em assets/ ao lado do programa, o padrao do Bevy.
fn bundled() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let exe = std::env::current_exe().ok()?;
        let macos = exe.parent()?;
        if macos.ends_with("Contents/MacOS") && macos.join("../Resources/assets/forja.json").is_file() { return Some("../Resources/assets".into()); }
    }
    None
}
/// Nome do jogo na janela, se ela fica deitada e o id do jogo, lidos do forja.json antes de abrir (no computador).
/// No celular e na Web o sistema ou a pagina decidem: fica "Forja" em pe.
fn desktop_window(project: Option<&str>) -> (String, bool, String) {
    #[cfg(not(any(target_os = "ios", target_os = "android", target_arch = "wasm32")))]
    {
        let base = bevy::asset::io::file::FileAssetReader::get_base_path().join(project.unwrap_or("assets"));
        if let Ok(v) = std::fs::read_to_string(base.join("forja.json")).map(|s| serde_json::from_str::<serde_json::Value>(&s).unwrap_or_default()) {
            let name = v["name"].as_str().map(str::trim).filter(|n| !n.is_empty()).unwrap_or("Forja");
            return (name.into(), v["orientation"] == "landscape", v["bundle_id"].as_str().unwrap_or("").into());
        }
    }
    let _ = project;
    ("Forja".into(), false, String::new())
}
/// Onde o jogo exportado guarda o progresso: na pasta do usuario, nunca dentro do app (no Mac isso quebraria a
/// assinatura, e em /Applications nem sempre da para gravar). Mac: ~/Library/Application Support/<id>;
/// Windows: %APPDATA%\<id>; Linux: $XDG_DATA_HOME/<id> ou ~/.local/share/<id>.
fn save_dir(id: &str) -> Option<std::path::PathBuf> {
    let id: String = id.chars().filter(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | '_')).collect();
    if id.is_empty() { return None; }
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(std::path::PathBuf::from);
    let base = if cfg!(target_os = "macos") { var("HOME")?.join("Library/Application Support") }
        else if cfg!(windows) { var("APPDATA")? }
        else { var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local/share")))? };
    Some(base.join(id))
}
/// Desktop: o padrao de jogo do Bevy. Celular: sem foco (outra tela por cima, app em segundo
/// plano), acorda so 1 vez por segundo em vez de desenhar sem parar.
fn winit(mobile: bool) -> WinitSettings {
    if !mobile { return WinitSettings::game(); }
    WinitSettings { focused_mode: UpdateMode::Continuous, unfocused_mode: UpdateMode::reactive_low_power(Duration::from_secs(1)) }
}

/// When this frame started.
#[derive(Resource)]
struct Started(Instant);
/// Holds the frame until the time of the next one (Rhythm::wait): on a 60 Hz screen the screen itself holds the rest (vsync).
fn cap_fps(mut p: ResMut<Started>, mut r: ResMut<Rhythm>, asked: Res<MaxFps>) {
    let wait = r.wait(*asked, p.0);
    if !wait.is_zero() { std::thread::sleep(wait); }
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
fn main() { android::watched(|| { app(None).run(); }); }

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    /// Jogo publicado: comando para um objeto que ja saiu vira aviso; o jogo segue e o comando seguinte vale.
    /// Panico de verdade continua panico.
    #[test]
    fn shipped_game_keeps_playing_after_a_command_on_a_gone_object() {
        #[derive(Component)]
        struct Mark;
        let mut app = App::new();
        app.set_error_handler(super::keep_playing).add_plugins(MinimalPlugins);
        let gone = app.world_mut().spawn_empty().id();
        let kept = app.world_mut().spawn_empty().id();
        app.add_systems(Update, move |mut c: Commands, mut n: Local<u32>| {
            *n += 1;
            if *n == 1 { c.entity(gone).despawn(); c.entity(gone).insert(Mark); c.entity(kept).insert(Mark); }
        });
        app.update();
        app.update();
        assert!(app.world().get::<Mark>(kept).is_some());
        assert!(!app.world().entities().contains(gone));
        let mut boom = App::new();
        boom.set_error_handler(super::keep_playing).add_plugins(MinimalPlugins).add_systems(Update, || panic!("real panic"));
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| boom.update()));
        assert!(r.is_err(), "a real panic must still stop the game");
    }

    /// The game's own limit wins over the program's, and without any the frames are free.
    #[test]
    fn the_limit_the_game_asked_for() {
        use forja_runtime::frame_rate::MaxFps;
        let frames = |own: Option<u32>, asked: Option<u32>| {
            let mut app = App::new();
            app.insert_resource(super::Rhythm::new(false, own)).insert_resource(super::Started(super::Instant::now())).insert_resource(MaxFps(asked)).add_systems(Last, super::cap_fps);
            let t = super::Instant::now();
            for _ in 0..10 { app.update(); }
            t.elapsed().as_millis()
        };
        assert!(frames(Some(60), Some(30)) >= 300, "30 per second: 10 frames take at least 0.3 s");
        assert!(frames(Some(60), None) >= 150);
        assert!(frames(None, Some(100)) >= 90, "forja play has no limit of its own, and follows the game's");
    }

    #[test]
    fn exported_game_saves_in_the_user_folder() {
        assert_eq!(super::save_dir(""), None);
        let d = super::save_dir("com.studio/../game").unwrap();
        assert!(d.ends_with("com.studio..game"), "{}", d.display());
        #[cfg(target_os = "macos")]
        assert!(d.to_string_lossy().contains("/Library/Application Support/"), "{}", d.display());
    }
}
