//! Modo de teste do celular ("Ver no celular", docs/TEMPO_REAL.md e UX_FLUXOS §16): o player
//! conecta no editor aberto, baixa o projeto (so o que mudou desde a ultima vez) para uma pasta do
//! app e roda dali. Depois, cena, script, imagem, modelo, som e textos mudam ao vivo, sem gerar o
//! app de novo; as mensagens do jogo voltam para o Console do editor.
//! So entra com a feature "dev" (APK de teste e simulador); o AAB da loja nao tem esse codigo.
//!
//! Endereco do editor:
//! - Android: sempre 127.0.0.1:47800 no aparelho; o `forja device` faz `adb reverse` dessa porta
//!   para a porta do editor no computador.
//! - Simulador de iPhone (e desktop): variavel FORJA_DEV="127.0.0.1:N" (o simctl repassa
//!   SIMCTL_CHILD_FORJA_DEV para o app).
use bevy::{asset::io::{AssetSourceBuilder, AssetSourceId, file::FileAssetReader}, log::{BoxedLayer, tracing, tracing_subscriber}, prelude::*};
use forja_core::{live::{Change, Hub, Patch, net::{Client, file_hash, unb64}}, ops};
use serde_json::{Map, Value, json};
use std::{path::{Path, PathBuf}, sync::{Arc, Mutex, OnceLock, mpsc::{Receiver, Sender, channel}}, time::{Duration, Instant}};

/// Nome do celular no hub do editor.
pub const NAME: &str = "celular";
/// Porta fixa do lado do aparelho Android (`adb reverse tcp:47800 tcp:<porta do editor>`).
pub const ANDROID_PORT: u16 = 47800;
/// Quem assina o hub local para as mudancas de cena.
const SCENES: &str = "celular-cena";

/// Endereco do editor, ou `None` se este app nao foi aberto para desenvolvimento.
pub fn addr() -> Option<String> {
    if let Ok(a) = std::env::var("FORJA_DEV") && !a.is_empty() { return Some(a); }
    cfg!(target_os = "android").then(|| format!("127.0.0.1:{ANDROID_PORT}"))
}

/// Pasta do app com a copia do projeto que veio do editor.
fn project_dir() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("FORJA_DEV_DIR") { return Some(d.into()); }
    #[cfg(target_os = "android")]
    { bevy::android::ANDROID_APP.get()?.internal_data_path().map(|p| p.join("projeto")) }
    #[cfg(not(target_os = "android"))]
    { Some(std::env::temp_dir().join("forja-dev-projeto")) }
}

/// Nome do aparelho para a barra de status do editor.
fn device() -> String {
    #[cfg(target_os = "android")]
    {
        let prop = |k: &str| std::process::Command::new("getprop").arg(k).output().ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|s| !s.is_empty());
        let model = prop("ro.product.model").unwrap_or_else(|| "Android".into());
        if prop("ro.kernel.qemu").as_deref() == Some("1") || prop("ro.boot.qemu").as_deref() == Some("1") { return format!("Emulador Android ({model})"); }
        format!("Android ({model})")
    }
    #[cfg(target_os = "ios")]
    { "Simulador de iPhone".into() }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    { "Computador".into() }
}

/// O que o modo de teste preparou antes de o jogo abrir.
/// `said`: o que aconteceu na conexao; vai para o registro quando o LogPlugin ja existe (em `plugin`).
pub struct Start { dir: PathBuf, addr: String, client: Option<Client>, said: String }

/// Antes de montar o app: conecta, baixa o projeto e diz de onde ler. `None` quando este app nao
/// foi aberto para teste ou nao ha projeto nenhum (sem editor e sem copia de antes): o jogo do build.
pub fn start() -> Option<Start> {
    let addr = addr()?;
    let dir = project_dir()?;
    let _ = std::fs::create_dir_all(&dir);
    // O CLI liga o tunel do adb antes de abrir o app; ainda assim, alguns segundos de folga.
    let t = Instant::now();
    let (client, said) = loop {
        match connect(&addr, &dir) {
            Ok((c, n, bytes)) => break (Some(c), format!("[celular] projeto baixado do editor: {n} arquivos, {} KB em {} ms", bytes / 1024, t.elapsed().as_millis())),
            Err(e) if t.elapsed() > Duration::from_secs(6) => break (None, format!("[celular] editor nao respondeu em {addr} ({e}); abrindo a ultima copia do projeto")),
            Err(_) => std::thread::sleep(Duration::from_millis(300)),
        }
    };
    dir.join("forja.json").is_file().then_some(Start { dir, addr, client, said })
}

/// Conecta pedindo os arquivos e grava a sincronia na pasta. Devolve o cliente, quantos arquivos
/// vieram e o tamanho.
fn connect(addr: &str, dir: &Path) -> std::io::Result<(Client, usize, usize)> {
    let mut have = Map::new();
    for rel in forja_core::live::net::project_files(dir) {
        if let Ok(b) = std::fs::read(dir.join(&rel)) { have.insert(rel, Value::String(file_hash(&b))); }
    }
    let mut c = Client::connect_with(addr, json!({"hello": NAME, "device": device(), "files": true, "sync": have}))?;
    let t = Instant::now();
    while c.synced().is_none() && t.elapsed() < Duration::from_secs(60) {
        if let Some(p) = c.recv(Duration::from_millis(500)) { write_local(dir, &p.change); }
    }
    let v = c.synced().cloned().ok_or_else(|| std::io::Error::other("o editor nao terminou de mandar o projeto"))?;
    Ok((c, v["synced"].as_u64().unwrap_or(0) as usize, v["bytes"].as_u64().unwrap_or(0) as usize))
}

/// Leitura dos arquivos do jogo pela copia do projeto, no lugar dos arquivos do app. Chamar antes do
/// AssetPlugin (antes dos DefaultPlugins).
pub fn register_source(app: &mut App, s: &Start) {
    let dir = s.dir.clone();
    app.register_asset_source(AssetSourceId::Default, AssetSourceBuilder::new(move || Box::new(FileAssetReader::new(dir.clone()))));
}

/// Mantem a copia do projeto em dia (para trocar de cena e reiniciar com o que mudou).
fn write_local(dir: &Path, c: &Change) {
    let path = |rel: &str| -> Option<PathBuf> { (!rel.split(['/', '\\']).any(|p| p == "..") && !Path::new(rel).is_absolute()).then(|| dir.join(rel)) };
    let write = |rel: &str, b: &[u8]| if let Some(f) = path(rel) { if let Some(p) = f.parent() { let _ = std::fs::create_dir_all(p); } let _ = std::fs::write(f, b); };
    match c {
        Change::File { path: rel, data } => if let Some(b) = unb64(data) { write(rel, &b) },
        Change::Script { path: rel, source } => write(rel, source.as_bytes()),
        Change::Removed { path: rel } => if let Some(f) = path(rel) { let _ = std::fs::remove_file(f); },
        Change::Scene { scene, .. } => if let Ok(mut s) = ops::load_scene(dir, scene) && c.apply(&mut s).is_ok() { let _ = ops::save_scene(dir, scene, &s); },
        Change::Project { patch } => {
            let f = dir.join("forja.json");
            if let Ok(mut v) = std::fs::read(&f).map_err(|_| ()).and_then(|b| serde_json::from_slice::<Value>(&b).map_err(|_| ())) {
                ops::merge(&mut v, patch);
                let _ = std::fs::write(f, serde_json::to_string_pretty(&v).unwrap_or_default());
            }
        }
        _ => {}
    }
}

/// O que a thread da conexao pede ao jogo.
enum Event {
    /// Arquivo trocado na copia: o AssetServer le de novo (imagem, modelo, som, script).
    Reload(String),
    /// Reconectou e baixou `n` arquivos: reabre a cena atual com eles.
    Resynced(usize),
}
#[derive(Resource)]
struct Events(Mutex<Receiver<Event>>);
#[derive(Resource)]
struct LiveScenes(Mutex<Receiver<Arc<Patch>>>);

pub fn plugin(app: &mut App, s: Start) {
    info!("{}", s.said);
    app.insert_resource(forja_runtime::SoundRoot(s.dir.clone()));
    let scenes = Hub::global().subscribe(SCENES);
    let (tx, rx) = channel();
    let logs = logs();
    let _ = std::thread::Builder::new().name("forja-dev".into()).spawn(move || link(s, tx, logs));
    app.insert_resource(LiveScenes(Mutex::new(scenes))).insert_resource(Events(Mutex::new(rx))).init_resource::<Reloading>().add_systems(Update, (live_scenes, events, images_ready));
}

/// Mensagens do jogo que vao para o Console do editor: avisos, erros e o que o script escreve.
type LogTx = Sender<(String, String)>;
static LOGS: OnceLock<Mutex<Option<LogTx>>> = OnceLock::new();
fn logs() -> Receiver<(String, String)> {
    let (tx, rx) = channel();
    *LOGS.get_or_init(|| Mutex::new(None)).lock().unwrap() = Some(tx);
    rx
}
/// Camada do registro do Bevy (LogPlugin::custom_layer).
pub fn log_layer(_: &mut App) -> Option<BoxedLayer> { Some(Box::new(ToEditor)) }
struct ToEditor;
impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for ToEditor {
    fn on_event(&self, e: &tracing::Event<'_>, _: tracing_subscriber::layer::Context<'_, S>) {
        let level = *e.metadata().level();
        let mut text = String::new();
        struct Msg<'a>(&'a mut String);
        impl tracing::field::Visit for Msg<'_> {
            fn record_debug(&mut self, f: &tracing::field::Field, v: &dyn std::fmt::Debug) { if f.name() == "message" { *self.0 = format!("{v:?}"); } }
            fn record_str(&mut self, f: &tracing::field::Field, v: &str) { if f.name() == "message" { *self.0 = v.to_string(); } }
        }
        e.record(&mut Msg(&mut text));
        // O proprio modo de teste nao volta para o editor (evita eco), e o resto do Bevy so com aviso ou erro.
        let script = text.starts_with("[script]");
        if text.starts_with("[celular]") || !(script || level <= tracing::Level::WARN) { return; }
        let lv = if level == tracing::Level::ERROR { "error" } else if level == tracing::Level::WARN { "warn" } else { "info" };
        if let Some(tx) = LOGS.get().and_then(|m| m.lock().ok()?.clone()) { let _ = tx.send((lv.into(), text)); }
    }
}

/// Liga e religa ao editor. A cada volta, baixa o que mudou e pede para reabrir a cena.
fn link(s: Start, tx: Sender<Event>, logs: Receiver<(String, String)>) {
    let mut client = s.client;
    let mut said = false;
    // Sem editor, tenta de novo com cada vez mais calma (1 s ate 5 s): o app de teste aberto sozinho
    // nao fica gastando bateria.
    let mut wait = 1;
    loop {
        if client.is_none() {
            match connect(&s.addr, &s.dir) {
                Ok((c, n, _)) => { info!("[celular] reconectado ao editor ({n} arquivos novos)"); let _ = tx.send(Event::Resynced(n)); client = Some(c); }
                Err(e) if !said => { info!("[celular] editor nao respondeu em {} ({e}); tentando de novo", s.addr); said = true; }
                Err(_) => {}
            }
        }
        if let Some(mut c) = client.take() {
            said = false;
            wait = 1;
            relay(&mut c, &s.dir, &tx, &logs);
            warn!("[celular] conexao com o editor caiu; tentando de novo");
        }
        std::thread::sleep(Duration::from_secs(wait));
        wait = (wait + 1).min(5);
    }
}

/// Repassa ate a conexao cair: patches do editor para o jogo, mensagens do jogo para o editor e
/// um ping por segundo (latencia na barra de status). O `recv` devolve `None` tanto quando o tempo
/// acaba quanto quando a conexao fecha; fechada, ele volta na hora, entao `None` rapido = caiu.
fn relay(c: &mut Client, dir: &Path, tx: &Sender<Event>, logs: &Receiver<(String, String)>) {
    const WAIT: Duration = Duration::from_millis(100);
    let mut quick = 0;
    let mut last_ping = Instant::now() - Duration::from_secs(5);
    loop {
        if last_ping.elapsed() >= Duration::from_secs(1) {
            if c.ping().is_err() { return; }
            last_ping = Instant::now();
        }
        for (level, text) in logs.try_iter() { if c.send(Change::Log { level, text }).is_err() { return; } }
        let t = Instant::now();
        match c.recv(WAIT) {
            Some(p) => { quick = 0; forward(p, dir, tx); }
            None if t.elapsed() < WAIT / 4 => { quick += 1; if quick >= 3 { return; } }
            None => quick = 0,
        }
    }
}

fn forward(p: Patch, dir: &Path, tx: &Sender<Event>) {
    write_local(dir, &p.change);
    match p.change {
        // Arquivo novo ou trocado ja esta na copia: o jogo le de novo. O runtime tambem recebe o
        // aviso (textos dos idiomas).
        Change::File { path, .. } => {
            let _ = tx.send(Event::Reload(path.clone()));
            Hub::global().publish(&p.by, Change::Asset { path });
        }
        Change::Script { ref path, .. } => {
            let _ = tx.send(Event::Reload(path.clone()));
            Hub::global().publish(&p.by, p.change);
        }
        Change::Peer { .. } | Change::Log { .. } => {}
        change => { Hub::global().publish(&p.by, change); }
    }
}

fn events(world: &mut World) {
    let got: Vec<Event> = world.resource::<Events>().0.lock().unwrap().try_iter().collect();
    for e in got {
        match e {
            Event::Reload(path) if !path.ends_with(".scene.json") && path != "forja.json" => {
                world.resource_mut::<Reloading>().0.insert(path.clone(), Instant::now());
                world.resource::<AssetServer>().reload(path);
            }
            Event::Resynced(n) if n > 0 => {
                let name = world.resource::<forja_runtime::Current>().name.clone();
                if !name.is_empty() { info!("[celular] reabrindo a cena {name} com o que mudou"); forja_runtime::open_scene(world, &name); }
            }
            _ => {}
        }
    }
}

/// Arquivos pedidos de novo ao AssetServer, para medir quando a imagem nova aparece.
#[derive(Resource, Default)]
struct Reloading(std::collections::HashMap<String, Instant>);
fn images_ready(mut ev: MessageReader<AssetEvent<Image>>, server: Res<AssetServer>, mut r: ResMut<Reloading>) {
    for e in ev.read() {
        if let AssetEvent::Modified { id } = e && let Some(p) = server.get_path(*id) {
            let path = p.path().to_string_lossy().replace('\\', "/");
            if let Some(t) = r.0.remove(&path) { info!("[celular] imagem {path} trocada em {} ms", t.elapsed().as_millis()); }
        }
    }
}

/// Patch da cena em jogo: aplica sobre a cena atual so o que mudou (forja_runtime::live).
/// Patch de outra cena ja foi gravado na copia e vale quando ela abrir.
fn live_scenes(world: &mut World) {
    let got: Vec<Arc<Patch>> = world.resource::<LiveScenes>().0.lock().unwrap().try_iter().collect();
    for p in got {
        let Change::Scene { scene, .. } = &p.change else { continue };
        let cur = world.resource::<forja_runtime::Current>();
        if *scene != cur.name { continue; }
        let Some(mut s) = forja_runtime::live::latest(world) else { continue };
        let lag = forja_core::history::now_ms().saturating_sub(p.at);
        match p.change.apply(&mut s) {
            Ok(()) => match forja_runtime::live::request(world, s) {
                Some(a) => info!("[celular] cena {scene} em {lag} ms: {a:?}"),
                None => info!("[celular] cena {scene}: esperando arquivos novos"),
            },
            Err(e) => forja_runtime::script::error(world, format!("Mudanca da cena {scene} nao aplicada no celular: {e}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn endereco_vem_da_variavel() {
        // Sem variavel, no desktop nao ha modo de desenvolvimento.
        unsafe { std::env::remove_var("FORJA_DEV") };
        assert_eq!(addr(), None);
        unsafe { std::env::set_var("FORJA_DEV", "127.0.0.1:5000") };
        assert_eq!(addr().as_deref(), Some("127.0.0.1:5000"));
        unsafe { std::env::remove_var("FORJA_DEV") };
    }

    /// Sem janela: o editor (hub com servidor) manda o projeto; o celular grava a copia, recebe
    /// imagem trocada com conteudo e mudanca de cena gravada no disco da copia.
    #[test]
    fn copia_do_projeto_fica_em_dia() {
        let base = std::env::temp_dir().join(format!("forja-dev-{}", std::process::id()));
        let (ed, cel) = (base.join("editor"), base.join("celular"));
        let _ = std::fs::remove_dir_all(&base);
        ops::create_project(&ed, "Teste", "com.teste.dev").unwrap();
        std::fs::create_dir_all(ed.join("images")).unwrap();
        std::fs::write(ed.join("images/a.png"), b"png-1").unwrap();
        let hub: &'static Hub = Box::leak(Box::default());
        let srv = forja_core::live::net::serve(&ed, hub).unwrap();
        let addr = format!("127.0.0.1:{}", srv.port());
        std::fs::create_dir_all(&cel).unwrap();
        let (mut c, n, _) = connect(&addr, &cel).unwrap();
        assert!(n >= 3 && cel.join("forja.json").is_file() && cel.join("scenes/main.scene.json").is_file());
        assert_eq!(std::fs::read(cel.join("images/a.png")).unwrap(), b"png-1");
        // Segunda vez: nada mudou, nada vem.
        let (_c2, n2, _) = connect(&addr, &cel).unwrap();
        assert_eq!(n2, 0);
        // Imagem trocada e objeto novo na cena chegam e ficam na copia.
        std::fs::write(ed.join("images/a.png"), b"png-2").unwrap();
        hub.publish("disco", Change::Asset { path: "images/a.png".into() });
        hub.publish("editor", Change::Scene { scene: "main".into(), upsert: vec![json!({"id": "moeda", "position": [1.0, 2.0, 3.0]})], remove: vec![], settings: None, order: None, place: Default::default() });
        let (tx, _rx) = channel();
        let t = Instant::now();
        while t.elapsed() < Duration::from_secs(2) {
            if let Some(p) = c.recv(Duration::from_millis(100)) { write_local(&cel, &p.change); let _ = tx.send(Event::Resynced(0)); }
            if std::fs::read(cel.join("images/a.png")).unwrap() == b"png-2" && ops::load_scene(&cel, "main").unwrap().objects.iter().any(|o| o.id == "moeda") { break; }
        }
        assert_eq!(std::fs::read(cel.join("images/a.png")).unwrap(), b"png-2");
        assert!(ops::load_scene(&cel, "main").unwrap().objects.iter().any(|o| o.id == "moeda"));
        drop(srv);
        let _ = std::fs::remove_dir_all(&base);
    }
}
