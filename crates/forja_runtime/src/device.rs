//! Sensores e saida nativa do aparelho (peca 16) e a ponte para os servicos do celular (peca 15): vibrar,
//! inclinacao, salvar imagem na galeria, compartilhar, abrir link, copiar texto e `native(nome, dados)`.
//!
//! No celular, o player instala a ponte (`install`; Android em forja_player/src/android.rs) e cada pedido vai ao
//! lado nativo numa linha de execucao de fundo; a resposta volta em `on_native(pedido, nome, resposta)` no proximo
//! passo, ou mais tarde por `answer` (um anuncio que fecha). No computador, no editor e no `forja run` a resposta e
//! simulada: cada chamada vira uma linha no Console e `bot_native(nome, resposta)` escolhe o que volta.
//!
//! LEVE: sem pedido, nada roda (a linha de fundo nasce no primeiro). O sensor de inclinacao so liga com um
//! componente `tilt` na cena; ler a inclinacao no quadro e ler tres atomicos, sem chamar o Java.

use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use bevy::platform::time::Instant;

/// Ponte do celular: (pedido, nome, dados em JSON) -> resposta em JSON, ou None quando a resposta vem depois
/// por `answer`. Pedido 0 = ninguem espera resposta (vibrar, ligar o sensor).
pub type Bridge = fn(i64, &str, &str) -> Option<String>;
static BRIDGE: OnceLock<Bridge> = OnceLock::new();
/// O player chama uma vez, antes do jogo comecar.
pub fn install(b: Bridge) { let _ = BRIDGE.set(b); }
fn bridge() -> Option<Bridge> { BRIDGE.get().copied() }

/// The game itself on a computer (`forja play` and an exported game): a link opens and a text is copied for real. In the
/// editor, in `forja run` and in the tests it stays off, so a script never opens the browser by surprise.
static REAL: AtomicBool = AtomicBool::new(false);
/// The player calls it once, before the game starts.
pub fn on_computer() { REAL.store(true, Ordering::Relaxed); }
/// What a computer does by itself, with no bridge (`computer`).
const BY_COMPUTER: [&str; 2] = ["open_url", "copy_text"];

/// Respostas que o lado nativo manda depois (pedido, JSON).
static LATE: Mutex<Vec<(i64, String)>> = Mutex::new(Vec::new());
pub fn answer(id: i64, json: &str) { LATE.lock().unwrap().push((id, json.into())); }

/// Gravidade nos eixos da tela (x direita, y cima, z para fora), em m/s2, escrita pelo sensor.
static RAW: [AtomicU32; 3] = [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)];
static HAS_RAW: AtomicBool = AtomicBool::new(false);
static TILT_ON: AtomicBool = AtomicBool::new(false);
/// O app esta coberto por outra tela (anuncio, compra, janela de compartilhar) ou em segundo plano: o som pausa.
static AWAY: AtomicBool = AtomicBool::new(false);
pub fn set_away(away: bool) { AWAY.store(away, Ordering::Relaxed); }
pub fn away() -> bool { AWAY.load(Ordering::Relaxed) }

/// Inclinacao para a frente (graus) de quando o sensor ligou: o ponto zero.
static NEUTRAL: Mutex<Option<f32>> = Mutex::new(None);
pub fn set_raw_tilt(v: [f32; 3]) {
    for (a, x) in RAW.iter().zip(v) { a.store(x.to_bits(), Ordering::Relaxed); }
    HAS_RAW.store(true, Ordering::Release);
}

/// Liga ou desliga o sensor de inclinacao (so muda algo quando o pedido muda).
pub fn want_tilt(on: bool) {
    if TILT_ON.swap(on, Ordering::Relaxed) == on { return; }
    *NEUTRAL.lock().unwrap() = None;
    HAS_RAW.store(false, Ordering::Release);
    if bridge().is_some() { sensor().send(Job { id: 0, epoch: 0, name: if on { "tilt_start" } else { "tilt_stop" }.into(), data: json!({}), wait: None, fake: None }).ok(); }
}

/// Asks the screen for this beat, in Hz (rhythm.rs). 0 = the one of the system.
pub(crate) fn screen_rate(hz: f32) {
    if bridge().is_some() { sensor().send(Job { id: 0, epoch: 0, name: "screen_rate".into(), data: json!({"hz": hz}), wait: None, fake: None }).ok(); }
}

/// Inclinacao pronta para o jogo, de -1 a 1 em x e y. Sem sensor (computador) = zero.
pub fn tilt(sensitivity: f32, dead_zone: f32) -> [f32; 2] {
    if !HAS_RAW.load(Ordering::Acquire) { return [0.0; 2]; }
    let g = [0, 1, 2].map(|i| f32::from_bits(RAW[i].load(Ordering::Relaxed)));
    let mut n = NEUTRAL.lock().unwrap();
    let pitch = pitch(g);
    let zero = *n.get_or_insert(pitch);
    shape(g, zero, sensitivity, dead_zone)
}
/// Graus que o topo do aparelho sobe, em volta do eixo x da tela.
fn pitch(g: [f32; 3]) -> f32 { g[1].atan2(g[2]).to_degrees() }
/// Gravidade -> inclinacao: 30 graus (com sensibilidade 1) vai ate o fim; zona morta em volta do zero.
pub fn shape(g: [f32; 3], zero_pitch: f32, sensitivity: f32, dead_zone: f32) -> [f32; 2] {
    let full = 30.0 / sensitivity.clamp(0.1, 10.0);
    let roll = (-g[0]).atan2((g[1] * g[1] + g[2] * g[2]).sqrt()).to_degrees();
    let mut fwd = zero_pitch - pitch(g);
    if fwd > 180.0 { fwd -= 360.0 } else if fwd < -180.0 { fwd += 360.0 }
    let (x, y) = (roll / full, fwd / full);
    let len = (x * x + y * y).sqrt();
    let dz = dead_zone.clamp(0.0, 0.9);
    if !len.is_finite() || len <= dz { return [0.0; 2]; }
    let k = ((len - dz) / (1.0 - dz)).min(1.0) / len;
    [x * k, y * k]
}

/// Teclado do celular (item 23): o lado nativo manda o texto inteiro do campo a cada letra e como fechou.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Typed { Typing, Done, Closed }
static TYPED: Mutex<Option<(String, Typed)>> = Mutex::new(None);
static HAS_TYPED: AtomicBool = AtomicBool::new(false);
/// Chamado pelo lado nativo: 0 = digitando, 1 = confirmou (Enter/Concluir), 2 = fechou o teclado (Voltar).
pub fn set_typed(text: &str, state: i32) {
    let st = match state { 1 => Typed::Done, 2 => Typed::Closed, _ => Typed::Typing };
    *TYPED.lock().unwrap() = Some((text.into(), st));
    HAS_TYPED.store(true, Ordering::Release);
}
/// O que o teclado do celular escreveu desde o ultimo quadro. Sem nada: so um atomico, sem trava.
pub fn take_typed() -> Option<(String, Typed)> {
    if !HAS_TYPED.swap(false, Ordering::Acquire) { return None; }
    TYPED.lock().unwrap().take()
}
/// Abre o teclado do celular para um campo (texto atual e o campo: maximo de letras, tipo, senha) ou fecha (None). No
/// computador nao faz nada: o teclado fisico ja escreve no campo.
pub fn keyboard(open: Option<(&str, &forja_core::TextField)>) {
    if bridge().is_none() { return; }
    let (name, data) = match open {
        Some((t, f)) => ("keyboard.show", json!({"text": t, "max": f.max_length, "number": f.keyboard == forja_core::Keyboard::Number, "password": f.password})),
        None => ("keyboard.hide", json!({})),
    };
    sensor().send(Job { id: 0, epoch: 0, name: name.into(), data, wait: None, fake: None }).ok();
}
/// Altura do teclado do celular aberto, em fracao da altura da tela (0 = fechado). O lado nativo avisa quando muda.
static KEYBOARD_H: AtomicU32 = AtomicU32::new(0);
pub fn set_keyboard_height(frac: f32) { KEYBOARD_H.store(frac.clamp(0.0, 0.9).to_bits(), Ordering::Relaxed); }
pub fn keyboard_height() -> f32 { f32::from_bits(KEYBOARD_H.load(Ordering::Relaxed)) }

/// Idioma do aparelho (item 27), como "pt-BR". O lado nativo avisa ao abrir e quando a pessoa troca o idioma
/// do celular com o jogo aberto; `language_gen` muda a cada troca.
static LANG: Mutex<Option<String>> = Mutex::new(None);
static LANG_GEN: AtomicU32 = AtomicU32::new(0);
pub fn set_language(tag: &str) {
    let tag = tag.trim().replace('_', "-");
    let mut l = LANG.lock().unwrap();
    if tag.is_empty() || l.as_deref() == Some(tag.as_str()) { return; }
    *l = Some(tag);
    LANG_GEN.fetch_add(1, Ordering::Release);
}
pub fn language_gen() -> u32 { LANG_GEN.load(Ordering::Acquire) }
/// Testes que trocam o idioma do aparelho (global do processo) rodam um de cada vez.
#[cfg(test)]
pub static LANG_TEST: Mutex<()> = Mutex::new(());
/// O idioma avisado pelo celular; senao o do sistema (Mac, Windows, Linux, iPhone); senao as variaveis LANG.
pub fn language() -> Option<String> {
    if let Some(l) = LANG.lock().unwrap().clone() { return Some(l); }
    if let Some(l) = sys_locale::get_locale().filter(|l| !l.is_empty() && l != "C" && l != "POSIX") { return Some(l.replace('_', "-")); }
    ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty() && v != "C" && v != "POSIX")
        .map(|v| v.split(['.', '@']).next().unwrap_or("").replace('_', "-"))
}

/// Forca da vibracao pelo nome: (forca de 0 a 1, milissegundos).
pub fn strength(name: &str) -> Option<(f32, u32)> {
    match name { "leve" | "light" => Some((0.35, 15)), "media" | "média" | "medium" => Some((0.65, 35)), "forte" | "strong" | "heavy" => Some((1.0, 70)), _ => None }
}

/// Uma resposta que chegou, para o script que pediu.
#[derive(Debug)]
pub struct Event { pub owner: String, pub id: i64, pub name: String, pub value: Value }

struct Job { id: i64, epoch: u64, name: String, data: Value, wait: Option<PathBuf>, fake: Option<Fake> }
/// O que o computador precisa para simular a resposta.
struct Fake { answer: Option<Value>, gallery: Option<PathBuf>, file: Option<PathBuf> }

/// Resposta pronta: epoca, pedido e o JSON. Epoca `KEEP` vale em qualquer cena.
type Done = (u64, i64, Value);
const KEEP: u64 = u64::MAX;
/// Linha de fundo de um jogo (cada Device tem a sua: dois jogos no mesmo processo de teste nao se misturam).
fn spawn_worker() -> (Sender<Job>, Receiver<Done>) {
    let (tx, rx) = channel::<Job>();
    let (dtx, drx) = channel();
    std::thread::Builder::new().name("forja-celular".into()).spawn(move || {
            for j in rx {
                // A foto de screenshot() so existe depois do proximo quadro.
                if let Some(f) = &j.wait { let t = Instant::now(); while !f.is_file() && t.elapsed() < Duration::from_secs(3) { std::thread::sleep(Duration::from_millis(16)); } }
                let v = match (&j.fake, bridge()) {
                    (Some(f), _) => Some(fake(&j.name, f)),
                    (None, Some(b)) => b(j.id, &j.name, &j.data.to_string()).map(|t| serde_json::from_str(&t).unwrap_or_else(|_| json!({"ok": false, "error": t}))),
                    (None, None) => Some(computer(&j.name, &j.data)),
                };
                // Sem ninguem esperando (vibrar, sensor), a falha vai para o Console: senao some calada.
                if j.id == 0 && let Some(v) = &v && v["ok"] == false { bevy::log::warn!("phone: {} failed: {}", j.name, v["error"]); }
                if j.id != 0 && let Some(v) = v { let _ = dtx.send((j.epoch, j.id, v)); }
            }
    }).expect("phone background thread");
    (tx, drx)
}
/// Linha de fundo do sensor (liga e desliga, sem resposta), uma por processo como o proprio sensor.
static SENSOR: OnceLock<Mutex<Sender<Job>>> = OnceLock::new();
fn sensor() -> Sender<Job> { SENSOR.get_or_init(|| Mutex::new(spawn_worker().0)).lock().unwrap().clone() }

/// Addresses that a game opens outside of it: web pages and e-mail. The rest (files, other apps' addresses) is refused, so a
/// text that came from the network opens nothing else.
pub fn check_url(url: &str) -> Result<(), String> {
    let known = ["https://", "http://", "mailto:"].iter().any(|s| url.len() > s.len() && url.get(..s.len()).is_some_and(|x| x.eq_ignore_ascii_case(s)));
    if known && url.len() <= 2048 && !url.chars().any(|c| c.is_whitespace() || c.is_control()) { return Ok(()); }
    let short: String = url.chars().take(80).collect();
    Err(format!("open_url: '{short}' can't be opened; use a full address with no spaces, like https://example.com/privacy or mailto:help@example.com"))
}
/// The system's own program that opens an address; None on phones and on the Web.
fn opener(url: &str) -> Option<Command> {
    let mut c = if cfg!(target_os = "macos") { Command::new("/usr/bin/open") }
        else if cfg!(target_os = "linux") { Command::new("xdg-open") }
        else if cfg!(windows) { let mut c = Command::new("rundll32"); c.arg("url.dll,FileProtocolHandler"); c }
        else { return None };
    c.arg(url);
    Some(c)
}
/// The system's own program that copies what comes in its input, and that input; None on phones and on the Web.
fn copier(text: &str) -> Option<(Command, Vec<u8>)> {
    if cfg!(target_os = "macos") {
        let mut c = Command::new("/usr/bin/pbcopy");
        // Opened from the Finder, a game has no language set, and pbcopy would break the accents.
        c.env("LC_CTYPE", "UTF-8").env_remove("LC_ALL");
        return Some((c, text.into()));
    }
    if cfg!(target_os = "linux") {
        if std::env::var_os("WAYLAND_DISPLAY").is_some() { return Some((Command::new("wl-copy"), text.into())); }
        let mut c = Command::new("xclip");
        c.args(["-selection", "clipboard"]);
        return Some((c, text.into()));
    }
    cfg!(windows).then(|| (Command::new("clip"), text.encode_utf16().flat_map(u16::to_le_bytes).collect()))
}
fn copy_with((mut c, bytes): (Command, Vec<u8>)) -> std::io::Result<bool> {
    let mut p = c.stdin(Stdio::piped()).spawn()?;
    if let Some(mut i) = p.stdin.take() { i.write_all(&bytes)?; }
    Ok(p.wait()?.success())
}
/// A service with no bridge, for real: the computer opens links and copies text; the rest doesn't exist here.
fn computer(name: &str, data: &Value) -> Value {
    let (done, why) = match name {
        "open_url" => (opener(data["url"].as_str().unwrap_or("")).map(|mut c| c.status().map(|s| s.success())), "no app on this device opens this address"),
        "copy_text" => (copier(data["text"].as_str().unwrap_or("")).map(copy_with), "this device didn't copy the text"),
        _ => (None, ""),
    };
    match done {
        Some(Ok(true)) => json!({"ok": true}),
        Some(_) => json!({"ok": false, "error": why}),
        None => json!({"ok": false, "error": "this device doesn't have this service yet"}),
    }
}

fn fake(name: &str, f: &Fake) -> Value {
    if let Some(a) = &f.answer { return a.clone(); }
    if let Some(file) = &f.file && !file.is_file() { return json!({"ok": false, "error": format!("image {} doesn't exist", file.display())}); }
    match name {
        "save_image" => {
            let (Some(file), Some(dir)) = (&f.file, &f.gallery) else { return json!({"ok": false, "error": "no folder for the simulated gallery"}) };
            let to = dir.join(file.file_name().unwrap_or_default());
            match std::fs::create_dir_all(dir).and_then(|_| std::fs::copy(file, &to)) {
                Ok(_) => json!({"ok": true, "path": to.to_string_lossy()}),
                Err(e) => json!({"ok": false, "error": e.to_string()}),
            }
        }
        "share" | "open_url" | "copy_text" | "open_settings" => json!({"ok": true}),
        _ => json!({"ok": false, "error": format!("the computer doesn\'t simulate '{name}'; in run, pick the answer with bot_native(\"{name}\", #{{ok: true}})")}),
    }
}

/// Estado do aparelho no jogo: pedidos esperando resposta e as respostas simuladas.
#[derive(Default)]
pub struct Device {
    next: i64,
    epoch: u64,
    pending: HashMap<i64, (String, String)>,
    /// Respostas escolhidas pelo bot (bot_native), por nome.
    pub answers: HashMap<String, Value>,
    /// Pasta do projeto (computador): imagens do projeto.
    pub root: Option<PathBuf>,
    /// Ate quando a ultima vibracao dura (segundos do jogo): vibrar a cada quadro nao enfileira pedidos.
    busy_until: f32,
    /// A linha de fundo deste jogo, criada no primeiro pedido.
    link: Option<(Sender<Job>, Receiver<Done>)>,
    /// Ultima troca de idioma do aparelho que este jogo ja viu.
    lang_seen: u32,
    /// Idioma escolhido por fora (plano do run, seletor do editor): trocar o idioma do aparelho nao muda o jogo.
    pub lang_pinned: bool,
}

/// Caminho de uma imagem: absoluto (de screenshot) ou do projeto, sem sair dele.
fn image_path(arquivo: &str) -> Result<(bool, String), String> {
    let p = Path::new(arquivo);
    if p.is_absolute() { return Ok((true, arquivo.into())); }
    if arquivo.is_empty() || p.components().any(|c| !matches!(c, Component::Normal(_))) { return Err(format!("invalid image path: '{arquivo}'; use what screenshot() returns or images/x.png")); }
    Ok((false, arquivo.replace('\\', "/")))
}

/// Celular de verdade: sem ponte instalada no computador.
fn on_phone() -> bool { cfg!(any(target_os = "android", target_os = "ios")) }

impl Device {
    fn send(&mut self, j: Job) -> Result<(), String> {
        self.link.get_or_insert_with(spawn_worker).0.send(j).map_err(|_| "the phone background thread stopped".to_string())
    }
    /// Vibra se a pessoa nao desligou. Devolve a linha do Console (computador) ou None.
    pub fn vibrate(&mut self, now: f32, force: f32, ms: u32) -> Option<String> {
        if now < self.busy_until { return None; }
        let ms = ms.clamp(5, 1000);
        self.busy_until = now + ms as f32 / 1000.0;
        if bridge().is_some() {
            self.send(Job { id: 0, epoch: 0, name: "vibrate".into(), data: json!({"ms": ms, "strength": force.clamp(0.0, 1.0)}), wait: None, fake: None }).ok();
            return None;
        }
        Some(format!("phone: vibrate {:.2} for {ms} ms", force.clamp(0.0, 1.0)))
    }

    /// Manda um pedido e devolve o numero dele, e a linha do Console quando e simulado. Dono vazio = pedido do
    /// proprio motor (compra, anuncio, login): a resposta sobrevive a troca de cena e quem a entrega e quem chamou.
    pub fn call(&mut self, owner: &str, name: &str, mut data: Value, image: Option<&str>, gallery: Option<PathBuf>) -> Result<(i64, Option<String>), String> {
        if name.is_empty() || name.len() > 64 { return Err("service name is empty or too long".into()); }
        self.next += 1;
        let id = self.next;
        let mut wait = None;
        let mut file = None;
        if let Some(a) = image {
            let (abs, path) = image_path(a)?;
            if abs { wait = Some(PathBuf::from(&path)); file = wait.clone(); } else { file = self.root.as_ref().map(|r| r.join(&path)); }
            data["path"] = json!(path);
            data["asset"] = json!(!abs);
            data["name"] = json!(Path::new(&path).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
        }
        let simulated = bridge().is_none() && !on_phone() && !(REAL.load(Ordering::Relaxed) && BY_COMPUTER.contains(&name));
        let fake = simulated.then(|| Fake { answer: self.answers.get(name).cloned(), gallery, file });
        let line = simulated.then(|| {
            let (path, text) = (data["path"].as_str().unwrap_or(""), data["text"].as_str().unwrap_or(""));
            match name {
                "save_image" => format!("phone: save to gallery {path}"),
                "share" => format!("phone: share \"{text}\" {path}").trim_end().to_string(),
                "open_url" => format!("phone: open link {}", data["url"].as_str().unwrap_or("")),
                "copy_text" => format!("phone: copy \"{text}\""),
                "open_settings" => "phone: open the settings of this game".into(),
                _ => format!("phone: native {name} {data}"),
            }
        });
        self.pending.insert(id, (owner.into(), name.into()));
        let epoch = if owner.is_empty() { KEEP } else { self.epoch };
        self.send(Job { id, epoch, name: name.into(), data, wait, fake })?;
        Ok((id, line))
    }

    /// Troca de cena: o que os scripts pediram antes e descartado; o que o motor pediu (dono vazio) continua.
    pub fn reset(&mut self) { self.epoch += 1; self.pending.retain(|_, (owner, _)| owner.is_empty()); }

    /// O idioma do aparelho mudou desde a ultima vez que este jogo olhou.
    pub fn language_moved(&mut self) -> bool { let g = language_gen(); std::mem::replace(&mut self.lang_seen, g) != g }

    /// Respostas que chegaram desde o ultimo passo.
    pub fn drain(&mut self) -> Vec<Event> {
        if self.pending.is_empty() { return vec![]; }
        let mut got: Vec<(i64, Value)> = vec![];
        if let Some((_, rx)) = &self.link { for (ep, id, v) in rx.try_iter() { if ep == self.epoch || ep == KEEP { got.push((id, v)); } } }
        for (id, t) in std::mem::take(&mut *LATE.lock().unwrap()) { got.push((id, serde_json::from_str(&t).unwrap_or_else(|_| json!({"ok": false, "error": t})))); }
        got.into_iter().filter_map(|(id, value)| { let (owner, name) = self.pending.remove(&id)?; Some(Event { owner, id, name, value }) }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const G: f32 = 9.81;
    fn deg(a: f32) -> f32 { a.to_radians() }

    #[test]
    fn tilt_shape() {
        // Em pe, parado no zero: nada.
        let up = [0.0, G, 0.0];
        assert_eq!(shape(up, pitch(up), 1.0, 0.08), [0.0, 0.0]);
        // Lado direito para baixo 30 graus: x vai ate o fim.
        let right = [-G * deg(30.0).sin(), G * deg(30.0).cos(), 0.0];
        let v = shape(right, pitch(up), 1.0, 0.0);
        assert!((v[0] - 1.0).abs() < 0.01 && v[1].abs() < 0.01, "{v:?}");
        // 15 graus com sensibilidade 2 tambem vai ate o fim; com 1, metade.
        let half = [-G * deg(15.0).sin(), G * deg(15.0).cos(), 0.0];
        assert!((shape(half, pitch(up), 2.0, 0.0)[0] - 1.0).abs() < 0.01);
        assert!((shape(half, pitch(up), 1.0, 0.0)[0] - 0.5).abs() < 0.01);
        // Segurando a 45 graus, o topo descendo mais 15 = frente (y positivo); a mao tremendo 1 grau = zero.
        let hold = [0.0, G * deg(45.0).sin(), G * deg(45.0).cos()];
        let fwd = [0.0, G * deg(30.0).sin(), G * deg(30.0).cos()];
        let y = shape(fwd, pitch(hold), 1.0, 0.0)[1];
        assert!((y - 0.5).abs() < 0.02, "{y}");
        let shake = [0.0, G * deg(44.0).sin(), G * deg(44.0).cos()];
        assert_eq!(shape(shake, pitch(hold), 1.0, 0.08), [0.0, 0.0]);
        // Nunca passa de 1.
        let flat = [-G, 0.0, 0.0];
        let v = shape(flat, pitch(up), 3.0, 0.1);
        assert!((v[0] * v[0] + v[1] * v[1]).sqrt() <= 1.0001);
    }

    /// LEVE: o que roda em todo quadro custa nanossegundos (inclinacao lida de atomicos; fila vazia sem trava).
    #[test]
    fn per_frame_cost() {
        set_raw_tilt([-2.0, 9.0, 3.0]);
        let mut d = Device::default();
        let n = 200_000;
        let t = Instant::now();
        let mut acc = 0.0;
        for _ in 0..n { acc += tilt(1.0, 0.08)[0]; }
        let tilt_ns = t.elapsed().as_nanos() as f64 / n as f64;
        let t = Instant::now();
        for _ in 0..n { assert!(d.drain().is_empty()); }
        let drain_ns = t.elapsed().as_nanos() as f64 / n as f64;
        // Teclado fechado e idioma parado: o que o quadro le sem nenhum campo aberto (itens 23 e 27).
        let t = Instant::now();
        let mut idle = 0usize;
        for _ in 0..n { idle += usize::from(keyboard_height() > 0.0) + usize::from(d.language_moved()); }
        let idle_ns = t.elapsed().as_nanos() as f64 / n as f64;
        eprintln!("custo por quadro: tilt {tilt_ns:.0} ns, fila vazia {drain_ns:.0} ns, teclado e idioma parados {idle_ns:.1} ns ({acc}, {idle})");
        assert!(tilt_ns < 2_000.0 && drain_ns < 500.0 && idle_ns < 100.0, "tilt {tilt_ns} ns, fila {drain_ns} ns, parado {idle_ns} ns");
    }

    /// Item 27: o idioma do celular manda; a troca com o jogo aberto aparece uma vez para cada jogo.
    #[test]
    fn device_language() {
        let _one = LANG_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let mut d = Device::default();
        d.language_moved();
        assert!(!d.language_moved());
        set_language("es_MX");
        assert_eq!(language().as_deref(), Some("es-MX"));
        assert!(d.language_moved());
        assert!(!d.language_moved());
        set_language("es-MX");
        assert!(!d.language_moved(), "mesmo idioma de novo nao e troca");
    }

    #[test]
    fn vibrate_names_and_flood() {
        assert_eq!(strength("forte"), Some((1.0, 70)));
        assert!(strength("muito").is_none());
        let mut d = Device::default();
        assert!(d.vibrate(0.0, 0.5, 40).unwrap().contains("40 ms"));
        // Pedir de novo enquanto ainda vibra nao enfileira outro.
        assert!(d.vibrate(0.02, 0.5, 40).is_none());
        assert!(d.vibrate(0.05, 0.5, 40).is_some());
    }

    #[test]
    fn only_web_and_mail_links_open() {
        for ok in ["https://example.com/privacy", "http://example.com", "HTTPS://example.com", "mailto:help@example.com?subject=Hi%20there"] { assert!(check_url(ok).is_ok(), "{ok}"); }
        for bad in ["", "https://", "example.com", "file:///etc/hosts", "javascript:alert(1)", "intent://x#Intent;end", "https://example.com/a b", "https://example.com/\n", "-a Calculator"] { assert!(check_url(bad).is_err(), "{bad}"); }
        assert!(check_url(&format!("https://example.com/{}", "a".repeat(3000))).unwrap_err().len() < 300);
        // On a computer the address goes as one single argument, never through a shell.
        let c = opener("https://example.com/?a=1&b=$(x)").unwrap();
        assert_eq!(c.get_args().last().unwrap(), "https://example.com/?a=1&b=$(x)");
        // A service that only phones have is an error, not a silent ok.
        assert_eq!(computer("save_image", &json!({}))["ok"], false);
    }

    /// Accents and emoji arrive whole, with the language of a game opened from the Finder (none). It uses the system's font
    /// board, so the person's own clipboard stays as it is.
    #[cfg(target_os = "macos")]
    #[test]
    fn copies_accents() {
        let text = "Código AÇÃO-123 🎮";
        let (mut c, bytes) = copier(text).unwrap();
        c.args(["-pboard", "font"]).env_remove("LANG");
        assert!(copy_with((c, bytes)).unwrap());
        let got = Command::new("/usr/bin/pbpaste").args(["-pboard", "font"]).env("LC_CTYPE", "UTF-8").env_remove("LC_ALL").output().unwrap();
        assert_eq!(String::from_utf8_lossy(&got.stdout), text);
    }

    #[test]
    fn simulated_answers() {
        let dir = std::env::temp_dir().join(format!("forja-device-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("images")).unwrap();
        std::fs::write(dir.join("images/foto.png"), b"png").unwrap();
        let mut d = Device { root: Some(dir.clone()), ..Default::default() };
        let gal = Some(dir.join("gallery"));
        let (a, line) = d.call("o", "save_image", json!({}), Some("images/foto.png"), gal.clone()).unwrap();
        assert!(line.unwrap().starts_with("phone: save to gallery images/foto.png"));
        let (b, _) = d.call("o", "share", json!({"text": "oi"}), None, None).unwrap();
        let (c, _) = d.call("o", "save_image", json!({}), Some("images/nao.png"), gal.clone()).unwrap();
        d.answers.insert("ad.show".into(), json!({"ok": true, "result": "rewarded"}));
        let (e, _) = d.call("o", "ad.show", json!({"type": "rewarded"}), None, None).unwrap();
        let (f, _) = d.call("o", "outro", json!({}), None, None).unwrap();
        assert!(d.call("o", "save_image", json!({}), Some("../fora.png"), None).is_err());
        let mut got = HashMap::new();
        let t = Instant::now();
        while got.len() < 5 && t.elapsed() < Duration::from_secs(5) { for ev in d.drain() { got.insert(ev.id, ev); } std::thread::sleep(Duration::from_millis(5)); }
        assert_eq!(got[&a].value["ok"], true);
        assert!(dir.join("gallery/foto.png").is_file());
        assert_eq!(got[&b].value["ok"], true);
        assert_eq!(got[&c].value["ok"], false);
        assert_eq!(got[&e].value["result"], "rewarded");
        assert_eq!(got[&e].name, "ad.show");
        assert_eq!(got[&f].value["ok"], false);
        // Troca de cena descarta o que o script pediu e guarda o que o motor pediu (dono vazio: uma compra).
        let (_, _) = d.call("o", "share", json!({}), None, None).unwrap();
        d.answers.insert("iap.buy".into(), json!({"ok": true, "result": "ok"}));
        let (buy, _) = d.call("", "iap.buy", json!({"id": "moedas"}), None, None).unwrap();
        d.reset();
        // Outro jogo no mesmo processo nao pega estas respostas.
        let mut other = Device::default();
        let _ = other.call("x", "share", json!({}), None, None).unwrap();
        std::thread::sleep(Duration::from_millis(80));
        let got = d.drain();
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!((got[0].id, got[0].owner.as_str(), got[0].value["result"].as_str()), (buy, "", Some("ok")));
        assert_eq!(other.drain().len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
