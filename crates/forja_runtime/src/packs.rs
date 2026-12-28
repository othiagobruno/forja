//! Pacotes extras de arquivos pelo script (peca 22): `pack_load`, `pack_unload`, `pack_state` e `on_pack`.
//!
//! No celular, o lado nativo (Android: pacotes de recursos da Play; iPhone: o endereco `ios.packs_url`) recebe "pack.fetch"
//! e "pack.remove" pela ponte do device.rs e conta o andamento por `report`: estado, bytes e a pasta onde os arquivos
//! ficaram. O leitor de arquivos do player pergunta a `find` onde mora um arquivo de pacote baixado. No computador, no
//! editor e no `forja run` os arquivos ja estao no projeto: a descida e simulada, pronta no proximo passo, ou em tantos
//! segundos com `bot_pack`.
//!
//! Estados: "checking" (o aparelho ainda nao contou), "not_installed", "pending", "downloading",
//! "waiting_wifi" (pacote grande sem Wi-Fi: o aparelho pergunta a pessoa), "ready" e "failed".
//! `on_pack(nome, estado)` chega em todos os scripts quando um pedido termina: "ready" ou "failed".
//!
//! LEVE: sem pacote a caminho e sem aviso do aparelho, o passo le um atomico e volta.

use crate::core::native::{AssetPack, PackMode};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, RwLock};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum St { Checking, NotInstalled, Pending, Downloading, WaitingWifi, Ready, Failed }
impl St {
    pub fn name(self) -> &'static str {
        match self {
            St::Checking => "checking", St::NotInstalled => "not_installed", St::Pending => "pending", St::Downloading => "downloading",
            St::WaitingWifi => "waiting_wifi", St::Ready => "ready", St::Failed => "failed",
        }
    }
    pub fn parse(s: &str) -> Option<St> {
        [St::Checking, St::NotInstalled, St::Pending, St::Downloading, St::WaitingWifi, St::Ready, St::Failed].into_iter().find(|x| x.name() == s)
    }
    fn going(self) -> bool { matches!(self, St::Pending | St::Downloading | St::WaitingWifi) }
}

/// Aviso do lado nativo, guardado ate o proximo passo do jogo.
struct Report { name: String, st: Option<St>, done: u64, total: u64, path: String, error: String }
static REPORTS: Mutex<Vec<Report>> = Mutex::new(Vec::new());
static HAS_REPORT: AtomicBool = AtomicBool::new(false);

/// O lado nativo conta o andamento de um pacote (qualquer linha de execucao): estado (nomes acima), bytes
/// baixados e total, a pasta onde os arquivos ficaram (vazia se ainda nao estao) e o erro (vazio se nao houve).
pub fn report(name: &str, state: &str, done: u64, total: u64, path: &str, error: &str) {
    REPORTS.lock().unwrap().push(Report { name: name.into(), st: St::parse(state), done, total, path: path.into(), error: error.into() });
    HAS_REPORT.store(true, Ordering::Release);
}

/// Pastas do jogo que estao num pacote baixado fora do app: (pasta, onde ela mora no aparelho).
static PLACES: RwLock<Vec<(String, PathBuf)>> = RwLock::new(Vec::new());
static HAS_PLACES: AtomicBool = AtomicBool::new(false);
/// Onde mora um arquivo do jogo (models/cidade/casa.glb) que veio num pacote baixado; None = no app, como sempre.
pub fn find(file: &str) -> Option<PathBuf> {
    if !HAS_PLACES.load(Ordering::Acquire) { return None; }
    let places = PLACES.read().unwrap();
    places.iter().find(|(f, _)| file.strip_prefix(f.as_str()).is_some_and(|r| r.starts_with('/'))).map(|(_, base)| base.join(file))
}
fn place(folders: &[String], base: Option<&Path>) {
    let mut p = PLACES.write().unwrap();
    p.retain(|(f, _)| !folders.contains(f));
    if let Some(b) = base { p.extend(folders.iter().map(|f| (f.clone(), b.to_path_buf()))); }
    HAS_PLACES.store(!p.is_empty(), Ordering::Release);
}

/// Error of a failed download with no reason from the device. Pack errors are `code: sentence`; scripts compare by the code.
pub const DOWNLOAD_FAILED: &str = "download_failed: The device could not download the pack.";

/// Estado de um pacote como o script ve.
#[derive(Clone, Debug, PartialEq)]
pub struct Info { pub state: St, pub progress: f64, pub bytes: u64, pub total: u64, pub error: String }

/// Descida simulada (computador): falta tanto tempo, de quanto, e se termina com erro.
#[derive(Clone)]
struct Sim { left: f64, secs: f64, fail: Option<String>, told: u8 }

struct Pack { name: String, mode: PackMode, folders: Vec<String>, st: St, done: u64, total: u64, error: String, sim: Option<Sim> }

/// O que o script precisa fazer depois de pack_load ou pack_unload.
#[derive(Debug, PartialEq)]
pub enum Todo {
    /// Nada (ja pronto e avisado, ou ja a caminho).
    Nothing,
    /// Pedir ao aparelho (celular): "pack.fetch" ou "pack.remove".
    Native(&'static str),
    /// Linha do Console (computador).
    Line(String),
}

#[derive(Default)]
pub struct Packs {
    list: Vec<Pack>,
    /// Celular: quem baixa e o aparelho. Senao, tudo ja esta no projeto e a descida e simulada.
    phone: bool,
    /// Como o bot quer a proxima descida de cada pacote: segundos e erro.
    plans: HashMap<String, (f64, Option<String>)>,
    /// Pedidos ao aparelho esperando resposta: numero -> pacote.
    pub asks: HashMap<i64, String>,
    /// Pedidos que terminaram desde o ultimo passo: (pacote, "ready" ou "failed").
    ended: Vec<(String, St)>,
    /// Linhas do Console da descida simulada (textos console.pacote_* do catalogo).
    pub lines: Vec<String>,
}

impl Packs {
    /// Pacotes do forja.json. Ao recarregar o projeto, quem continua com o mesmo nome e entrega guarda o estado.
    /// Devolve os pacotes que o aparelho precisa contar ("pack.states"): no celular, os que estao em "checking".
    pub fn set(&mut self, packs: &[AssetPack]) -> Vec<String> { self.set_on(packs, cfg!(any(target_os = "android", target_os = "ios"))) }
    fn set_on(&mut self, packs: &[AssetPack], phone: bool) -> Vec<String> {
        self.phone = phone;
        let old = std::mem::take(&mut self.list);
        self.list = packs.iter().map(|p| {
            let folders = p.folders.iter().map(|f| f.trim_end_matches('/').to_string()).collect();
            if let Some(o) = old.iter().find(|o| o.name == p.name && o.mode == p.mode) {
                return Pack { name: o.name.clone(), mode: o.mode, folders, st: o.st, done: o.done, total: o.total, error: o.error.clone(), sim: o.sim.clone() };
            }
            // Instalacao chega com o app. No celular o resto espera o aparelho contar; no computador o fast_follow
            // ja chegou e o on_demand espera o pack_load, como num aparelho recem-instalado.
            let st = match (p.mode, self.phone) { (PackMode::InstallTime, _) => St::Ready, (_, true) => St::Checking, (PackMode::FastFollow, false) => St::Ready, (PackMode::OnDemand, false) => St::NotInstalled };
            Pack { name: p.name.clone(), mode: p.mode, folders, st, done: 0, total: 0, error: String::new(), sim: None }
        }).collect();
        self.list.iter().filter(|p| p.st == St::Checking).map(|p| p.name.clone()).collect()
    }

    fn get(&mut self, name: &str) -> Result<&mut Pack, String> {
        if !self.list.iter().any(|p| p.name == name) {
            let all: Vec<&str> = self.list.iter().map(|p| p.name.as_str()).collect();
            return Err(format!("pack '{name}' is not in android.asset_packs in forja.json; it has: {}. Use one of these names or add the pack there", if all.is_empty() { "none".into() } else { all.join(", ") }));
        }
        Ok(self.list.iter_mut().find(|p| p.name == name).unwrap())
    }

    pub fn info(&mut self, name: &str) -> Result<Info, String> {
        let p = self.get(name)?;
        let progress = match p.st {
            St::Ready => 1.0,
            _ if p.total > 0 => (p.done as f64 / p.total as f64).clamp(0.0, 1.0),
            _ => p.sim.as_ref().map_or(0.0, |s| if s.secs > 0.0 { 1.0 - s.left / s.secs } else { 0.0 }),
        };
        Ok(Info { state: p.st, progress, bytes: if p.st == St::Ready { p.total.max(p.done) } else { p.done }, total: p.total, error: p.error.clone() })
    }

    /// Pede o pacote. Ja pronto: on_pack(nome, "ready") no proximo passo, para o script seguir sempre pelo evento.
    /// `root` (computador) e a pasta do projeto, para a descida simulada ter o tamanho de verdade.
    pub fn load(&mut self, name: &str, root: Option<&Path>) -> Result<Todo, String> {
        let phone = self.phone;
        let plan = self.plans.remove(name);
        let p = self.get(name)?;
        if p.st == St::Ready { let n = p.name.clone(); self.ended.push((n, St::Ready)); return Ok(Todo::Nothing); }
        if p.st.going() { return Ok(Todo::Nothing); }
        p.st = St::Pending;
        p.error.clear();
        p.done = 0;
        if phone { return Ok(Todo::Native("pack.fetch")); }
        p.total = root.map_or(0, |r| p.folders.iter().map(|f| size(&r.join(f))).sum());
        let (secs, fail) = plan.unwrap_or((0.0, None));
        p.sim = Some(Sim { left: secs, secs, fail, told: 0 });
        Ok(Todo::Line(format!("Pack {}: downloading 0% ({}, simulated in {secs} s)", p.name, mb(p.total))))
    }

    /// Pastas do pacote (vazio para nome que nao existe).
    pub fn folders(&self, name: &str) -> Vec<String> { self.list.iter().find(|p| p.name == name).map(|p| p.folders.clone()).unwrap_or_default() }

    /// Solta o pacote: os arquivos saem do aparelho (e a descida para, se estava a caminho). O de instalacao fica.
    pub fn unload(&mut self, name: &str) -> Result<Todo, String> {
        let phone = self.phone;
        let p = self.get(name)?;
        if p.mode == PackMode::InstallTime {
            return Err(format!("pack '{name}' is install_time: it stays on the device with the app. To unload it, use mode on_demand or fast_follow"));
        }
        if p.st == St::NotInstalled { return Ok(Todo::Nothing); }
        p.st = St::NotInstalled;
        (p.done, p.total, p.sim) = (0, 0, None);
        p.error.clear();
        place(&p.folders, None);
        Ok(if phone { Todo::Native("pack.remove") } else { Todo::Line(format!("Pack {} released from memory", p.name)) })
    }

    /// Bot: a proxima descida do pacote leva tantos segundos e, com erro, termina em "failed".
    pub fn bot(&mut self, name: &str, secs: f64, fail: Option<String>) -> Result<(), String> {
        self.get(name)?;
        if !(0.0..=600.0).contains(&secs) { return Err("bot_pack: segundos de 0 a 600".into()); }
        self.plans.insert(name.into(), (secs, fail));
        Ok(())
    }

    /// Resposta do aparelho a um pedido: so a falha muda algo (o andamento chega por `report`).
    pub fn answer(&mut self, id: i64, v: &serde_json::Value) -> Option<()> {
        let name = self.asks.remove(&id)?;
        if v["ok"] != false { return Some(()); }
        // "pack.states" (nome vazio) recusado: os pacotes ficam em "checking" e o pack_load pede de novo.
        if name.is_empty() { bevy::log::warn!("phone: the device did not report the packs: {}", v["error"]); return Some(()); }
        let p = self.list.iter_mut().find(|p| p.name == name)?;
        if !p.st.going() { return Some(()); }
        p.st = St::Failed;
        p.error = v["error"].as_str().unwrap_or(DOWNLOAD_FAILED).into();
        self.ended.push((name, St::Failed));
        Some(())
    }

    /// Um passo do jogo (`secs` de relogio, andando mesmo com o jogo em pausa): avisos do aparelho e descidas
    /// simuladas. Devolve os pedidos que terminaram, para on_pack.
    pub fn step(&mut self, secs: f64) -> Vec<(String, St)> {
        if HAS_REPORT.load(Ordering::Acquire) && HAS_REPORT.swap(false, Ordering::AcqRel) { for r in std::mem::take(&mut *REPORTS.lock().unwrap()) { self.apply(r); } }
        for p in self.list.iter_mut() {
            let Some(s) = &mut p.sim else { continue };
            s.left -= secs;
            if s.left > 1e-9 {
                p.st = St::Downloading;
                let k = 1.0 - s.left / s.secs;
                p.done = (p.total as f64 * k) as u64;
                // Uma linha a cada quarto, para o Console nao encher.
                let q = (k * 4.0) as u8;
                if q > s.told { s.told = q; self.lines.push(format!("Pack {}: downloading {}%", p.name, q as u32 * 25)); }
                continue;
            }
            let fail = p.sim.take().and_then(|s| s.fail);
            p.st = if fail.is_some() { St::Failed } else { St::Ready };
            p.done = if fail.is_some() { p.done } else { p.total };
            self.lines.push(match &fail { Some(e) => format!("Pack {} didn't arrive: {e}", p.name), None => format!("Pack {} ready", p.name) });
            p.error = fail.unwrap_or_default();
            self.ended.push((p.name.clone(), p.st));
        }
        std::mem::take(&mut self.ended)
    }

    fn apply(&mut self, r: Report) {
        let Some(p) = self.list.iter_mut().find(|p| p.name == r.name) else {
            bevy::log::warn!("phone: report for a pack that is not in forja.json: {}", r.name);
            return;
        };
        let Some(st) = r.st else { bevy::log::warn!("phone: pack {}: unknown state", r.name); return };
        let was = p.st;
        (p.st, p.done, p.total) = (st, r.done, r.total.max(r.done));
        p.error = r.error;
        if st == St::Failed && p.error.is_empty() { p.error = DOWNLOAD_FAILED.into(); }
        if st == St::Ready { place(&p.folders, (!r.path.is_empty()).then(|| Path::new(&r.path))); }
        if matches!(st, St::NotInstalled | St::Failed) { place(&p.folders, None); }
        // So avisa o fim de um pedido (pack_load); o estado inicial contado pelo aparelho nao vira evento.
        if was.going() && matches!(st, St::Ready | St::Failed) { self.ended.push((p.name.clone(), st)); }
    }
}

/// Bytes de uma pasta, com as de dentro.
fn size(p: &Path) -> u64 {
    let Ok(rd) = std::fs::read_dir(p) else { return 0 };
    rd.flatten().map(|e| match e.file_type() { Ok(t) if t.is_dir() => size(&e.path()), Ok(_) => e.metadata().map_or(0, |m| m.len()), Err(_) => 0 }).sum()
}
fn mb(b: u64) -> String { format!("{:.1} MB", b as f64 / 1_048_576.0) }

/// O arquivo (models/cidade/casa.glb) mora numa destas pastas de pacote.
pub fn inside(path: &str, folders: &[String]) -> bool {
    folders.iter().any(|f| path.strip_prefix(f.as_str()).is_some_and(|r| r.starts_with('/')))
}

/// Depois de soltar um pacote: o que veio dele e ninguem usa sai da memoria. A cena para de segurar os arquivos do
/// pacote, os caches de material, som, animacao e colisao esquecem os dele (a mesma regra da peca 20: os caches
/// seguem os objetos vivos). Objeto ainda na cena segura o seu arquivo ate sair.
pub fn forget(world: &mut bevy::prelude::World, folders: &[String]) {
    if folders.is_empty() { return; }
    world.resource_mut::<crate::Current>().files.retain(|(p, _)| !inside(p, folders));
    crate::spawn::forget_files(world, |p| inside(p, folders));
    if let Some(mut s) = world.get_resource_mut::<crate::sound::Sounds>() { s.forget(|p| inside(p, folders)); }
    crate::region::release(world);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn list() -> Vec<AssetPack> {
        let pk = |n: &str, f: &str, mode| AssetPack { name: n.into(), folders: vec![f.into()], mode };
        vec![pk("base_extra", "models/a", PackMode::InstallTime), pk("seguinte", "models/b", PackMode::FastFollow), pk("fase2", "images/fase2/", PackMode::OnDemand)]
    }
    fn packs() -> Packs {
        let mut p = Packs::default();
        assert!(p.set_on(&list(), false).is_empty(), "no computador ninguem precisa contar");
        p
    }
    fn st(p: &mut Packs, n: &str) -> St { p.info(n).unwrap().state }
    /// Os avisos do aparelho sao do processo: um teste por vez, para um nao pegar o aviso do outro.
    static ONE: Mutex<()> = Mutex::new(());
    fn one() -> std::sync::MutexGuard<'static, ()> { ONE.lock().unwrap_or_else(|e| e.into_inner()) }

    #[test]
    fn computer_simulates_and_bot_chooses_time_and_failure() {
        let _one = one();
        let mut p = packs();
        assert_eq!((st(&mut p, "base_extra"), st(&mut p, "seguinte"), st(&mut p, "fase2")), (St::Ready, St::Ready, St::NotInstalled));
        assert!(p.info("nada").unwrap_err().contains("it has: base_extra, seguinte, fase2"));
        // Sem bot: pronto no proximo passo, com um so evento.
        assert!(matches!(p.load("fase2", None).unwrap(), Todo::Line(_)));
        assert_eq!(p.load("fase2", None).unwrap(), Todo::Nothing);
        assert_eq!(st(&mut p, "fase2"), St::Pending);
        assert_eq!(p.step(1.0 / 60.0), vec![("fase2".to_string(), St::Ready)]);
        assert!(p.step(1.0 / 60.0).is_empty());
        // Ja pronto: o evento chega de novo, para o script seguir sempre pelo on_pack.
        assert_eq!(p.load("fase2", None).unwrap(), Todo::Nothing);
        assert_eq!(p.step(0.0), vec![("fase2".to_string(), St::Ready)]);
        // Soltar e baixar de novo em 2 s: progresso sobe e o evento chega no fim.
        assert!(matches!(p.unload("fase2").unwrap(), Todo::Line(_)));
        assert_eq!(st(&mut p, "fase2"), St::NotInstalled);
        p.bot("fase2", 2.0, None).unwrap();
        p.load("fase2", None).unwrap();
        for _ in 0..60 { assert!(p.step(1.0 / 60.0).is_empty()); }
        let i = p.info("fase2").unwrap();
        assert_eq!(i.state, St::Downloading);
        assert!((i.progress - 0.5).abs() < 0.02, "{i:?}");
        let mut ended = vec![];
        for _ in 0..61 { ended.extend(p.step(1.0 / 60.0)); }
        assert_eq!(ended, vec![("fase2".to_string(), St::Ready)]);
        // Falha escolhida pelo bot.
        p.unload("fase2").unwrap();
        p.bot("fase2", 0.5, Some("sem internet".into())).unwrap();
        p.load("fase2", None).unwrap();
        let mut ended = vec![];
        for _ in 0..31 { ended.extend(p.step(1.0 / 60.0)); }
        assert_eq!(ended, vec![("fase2".to_string(), St::Failed)]);
        assert_eq!(p.info("fase2").unwrap().error, "sem internet");
        // O de instalacao nao sai; soltar no meio da descida para sem evento.
        assert!(p.unload("base_extra").unwrap_err().contains("install_time"));
        p.bot("fase2", 1.0, None).unwrap();
        p.load("fase2", None).unwrap();
        p.step(0.1);
        p.unload("fase2").unwrap();
        for _ in 0..120 { assert!(p.step(1.0 / 60.0).is_empty()); }
        assert!(p.bot("fase2", -1.0, None).is_err());
    }

    /// LEVE: o passo de todo quadro, sem pacote a caminho, e find sem pacote baixado custam nanossegundos.
    #[test]
    fn idle_step_costs_nanoseconds() {
        let _one = one();
        let mut p = packs();
        let n = 200_000;
        let t = std::time::Instant::now();
        for _ in 0..n { std::hint::black_box(p.step(1.0 / 60.0)); }
        let step = t.elapsed().as_nanos() as f64 / n as f64;
        let t = std::time::Instant::now();
        for _ in 0..n { std::hint::black_box(find(std::hint::black_box("models/casa.glb"))); }
        let look = t.elapsed().as_nanos() as f64 / n as f64;
        println!("packs: passo parado {step:.1} ns, find sem pacote {look:.1} ns");
        assert!(step < 2_000.0 && look < 2_000.0, "{step} {look}");
    }

    #[test]
    fn phone_follows_the_device_reports() {
        let _one = one();
        let mut p = Packs::default();
        // So os que nao sao de instalacao vao para o aparelho contar ("pack.states").
        assert_eq!(p.set_on(&list(), true), vec!["seguinte".to_string(), "fase2".to_string()]);
        assert_eq!((st(&mut p, "base_extra"), st(&mut p, "fase2")), (St::Ready, St::Checking));
        p.asks.insert(6, String::new());
        assert_eq!(p.answer(6, &serde_json::json!({"ok": false, "error": "sem biblioteca"})), Some(()));
        assert_eq!(st(&mut p, "fase2"), St::Checking);
        // Recarregar o forja.json com o estado ja contado nao pergunta de novo por ele.
        report("seguinte", "ready", 10, 10, "", "");
        assert!(p.step(0.0).is_empty());
        assert_eq!(p.set_on(&list(), true), vec!["fase2".to_string()]);
        // O aparelho conta o estado inicial: nao e fim de pedido, sem evento.
        report("fase2", "not_installed", 0, 0, "", "");
        assert!(p.step(0.0).is_empty());
        assert_eq!(st(&mut p, "fase2"), St::NotInstalled);
        assert_eq!(p.load("fase2", None).unwrap(), Todo::Native("pack.fetch"));
        p.asks.insert(7, "fase2".into());
        report("fase2", "downloading", 300, 1200, "", "");
        assert!(p.step(0.0).is_empty());
        let i = p.info("fase2").unwrap();
        assert_eq!((i.state, i.bytes, i.total), (St::Downloading, 300, 1200));
        assert!((i.progress - 0.25).abs() < 1e-9);
        assert_eq!(find("images/fase2/a.png"), None);
        // Pronto: a pasta do pacote passa a morar onde o aparelho disse.
        report("fase2", "ready", 1200, 1200, "/dados/fase2/assets", "");
        assert_eq!(p.step(0.0), vec![("fase2".to_string(), St::Ready)]);
        assert_eq!(find("images/fase2/a.png"), Some(PathBuf::from("/dados/fase2/assets/images/fase2/a.png")));
        assert_eq!(find("images/fase20/a.png"), None);
        assert_eq!(p.answer(7, &serde_json::json!({"ok": true})), Some(()));
        // Soltar pede ao aparelho e a pasta volta a ser do app.
        assert_eq!(p.unload("fase2").unwrap(), Todo::Native("pack.remove"));
        assert_eq!(find("images/fase2/a.png"), None);
        // O aparelho recusa o pedido: falha com o motivo dele.
        p.load("fase2", None).unwrap();
        p.asks.insert(8, "fase2".into());
        p.answer(8, &serde_json::json!({"ok": false, "error": "este aparelho ainda nao tem este servico"}));
        assert_eq!(p.step(0.0), vec![("fase2".to_string(), St::Failed)]);
        assert_eq!(p.info("fase2").unwrap().error, "este aparelho ainda nao tem este servico");
        // Aviso de pacote estranho ou estado estranho e ignorado.
        report("outro", "ready", 0, 0, "", "");
        report("fase2", "voando", 0, 0, "", "");
        assert!(p.step(0.0).is_empty());
        assert_eq!(st(&mut p, "fase2"), St::Failed);
    }
}
