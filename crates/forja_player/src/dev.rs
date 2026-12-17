//! Modo de desenvolvimento do celular ("Ver no celular", docs/TEMPO_REAL.md): o player conecta no
//! editor aberto e aplica ao vivo o que muda na cena e nos scripts.
//! So entra com a feature "dev" (APK de teste e simulador); o AAB da loja nao tem esse codigo.
//!
//! Endereco do editor:
//! - Android: sempre 127.0.0.1:47800 no aparelho; o `forja device` faz `adb reverse` dessa porta
//!   para a porta do editor no computador.
//! - Simulador de iPhone (e desktop): variavel FORJA_DEV="127.0.0.1:N" (o simctl repassa
//!   SIMCTL_CHILD_FORJA_DEV para o app).
use bevy::prelude::*;
use forja_core::live::{Change, Hub, Patch, net::Client};
use std::{sync::{Arc, Mutex, mpsc::Receiver}, time::{Duration, Instant}};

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

pub fn plugin(app: &mut App) {
    let Some(addr) = addr() else { return };
    let rx = Hub::global().subscribe(SCENES);
    let _ = std::thread::Builder::new().name("forja-dev".into()).spawn(move || link(&addr));
    app.insert_resource(LiveScenes(Mutex::new(rx))).add_systems(Update, live_scenes);
}

/// Liga e religa ao editor e repassa cada patch para o hub do proprio app. Os scripts o runtime
/// ja aplica pelo hub (script quente); a cena fica com [`live_scenes`].
fn link(addr: &str) {
    let mut said = false;
    // Sem editor, tenta de novo com cada vez mais calma (1 s ate 5 s): o app de teste aberto sozinho
    // nao fica gastando bateria.
    let mut wait = 1;
    loop {
        match Client::connect_addr(addr, NAME) {
            Ok(mut c) => {
                info!("[celular] conectado ao editor em {addr}");
                said = false;
                wait = 1;
                relay(&mut c);
                warn!("[celular] conexao com o editor caiu; tentando de novo");
            }
            Err(e) if !said => { info!("[celular] editor ainda nao respondeu em {addr} ({e}); tentando a cada segundo"); said = true; }
            Err(_) => {}
        }
        std::thread::sleep(Duration::from_secs(wait));
        wait = (wait + 1).min(5);
    }
}

/// Repassa ate a conexao cair. O `recv` devolve `None` tanto quando o tempo acaba quanto quando a
/// conexao fecha; fechada, ele volta na hora, entao um `None` rapido seguido quer dizer "caiu".
fn relay(c: &mut Client) {
    const WAIT: Duration = Duration::from_millis(500);
    let mut quick = 0;
    loop {
        let t = Instant::now();
        match c.recv(WAIT) {
            Some(p) => { quick = 0; forward(p); }
            None if t.elapsed() < WAIT / 4 => { quick += 1; if quick >= 3 { return; } }
            None => quick = 0,
        }
    }
}

fn forward(p: Patch) {
    if let Change::Asset { path } = &p.change {
        // O arquivo esta no computador; o app so tem a copia do build. Fica para a proxima versao.
        warn!("[celular] {path} mudou no computador; gere o app de novo para ver essa troca");
        return;
    }
    Hub::global().publish(&p.by, p.change);
}

#[derive(Resource)]
struct LiveScenes(Mutex<Receiver<Arc<Patch>>>);

/// Patch da cena em jogo: aplica sobre a cena atual so o que mudou (forja_runtime::live).
/// Patch de outra cena fica para quando ela abrir (o app leva a versao do build).
fn live_scenes(world: &mut World) {
    let got: Vec<Arc<Patch>> = world.resource::<LiveScenes>().0.lock().unwrap().try_iter().collect();
    for p in got {
        let Change::Scene { scene, .. } = &p.change else { continue };
        let cur = world.resource::<forja_runtime::Current>();
        if *scene != cur.name { continue; }
        let Some(mut s) = forja_runtime::live::latest(world) else { continue };
        match p.change.apply(&mut s) {
            Ok(()) => match forja_runtime::live::request(world, s) {
                Some(a) => info!("[celular] cena {scene}: {a:?}"),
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
}
