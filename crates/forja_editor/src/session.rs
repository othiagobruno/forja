//! Sessao do modo dev (FORJA_DEV_RESTORE=1, ligado pelo `make dev`): o editor reabre exatamente onde
//! estava a cada recompilacao. Projeto, cena, selecao, grupos fechados, camera da aba Cena, ferramenta,
//! aba (Cena, Jogo ou script), scripts abertos, paineis, aba de baixo e janela. Grava em
//! ~/.forja/dev-session.json a cada mudanca, com uma espera curta (o dev.sh fecha o editor com kill).
//! Sem a variavel, nada muda: o app abre na tela inicial e nao grava nada.
use crate::{doc::*, panels::viewport::View};
use bevy::{prelude::*, window::{PrimaryWindow, WindowPosition}};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::{Mutex, OnceLock}, time::{Duration, Instant}};

/// Quando o processo comecou, para medir "processo aberto -> editor pronto".
pub static START: OnceLock<Instant> = OnceLock::new();
/// Largura da arvore, do inspetor e altura do console neste quadro (app.rs grava, a sessao le).
pub static SIZES: Mutex<[f32; 3]> = Mutex::new([0.0; 3]);

#[derive(Serialize, Deserialize, Clone, Default, PartialEq, Debug)]
#[serde(default)]
pub struct Session {
    pub root: PathBuf,
    pub scene: String,
    pub selected: Option<String>,
    pub closed: Vec<String>,
    /// yaw, pitch, distancia e ponto de foco (x, y, z) da camera da aba Cena
    pub camera: [f32; 6],
    /// "move", "rotate" ou "scale"
    pub tool: String,
    /// "scene", "game" ou "code"
    pub tab: String,
    pub code: Vec<String>,
    pub code_at: usize,
    /// Arvore, inspetor e console, em pontos
    pub panels: [f32; 3],
    pub problems: bool,
    pub build: bool,
    /// x, y, largura e altura da janela (pontos logicos; x e y dizem o monitor)
    pub window: Option<[i32; 4]>,
}

pub fn on() -> bool { std::env::var_os("FORJA_DEV_RESTORE").is_some() }
/// FORJA_DEV_SESSION troca o arquivo da sessao (por exemplo, para dois editores abertos ao mesmo tempo).
fn file() -> PathBuf {
    std::env::var_os("FORJA_DEV_SESSION").map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".forja/dev-session.json"))
}
fn read() -> Option<Session> { serde_json::from_slice(&std::fs::read(file()).ok()?).ok() }

/// Sessao a aplicar depois que o projeto abrir (primeiro Update, antes do primeiro desenho).
#[derive(Resource)]
pub struct Pending(Session);
/// Paineis da sessao, para o app usar como tamanho inicial.
pub static PANELS: OnceLock<[f32; 3]> = OnceLock::new();

/// No main, antes do App: abre o projeto e a cena no mesmo quadro (sem piscar a tela inicial) e poe a
/// janela no lugar e tamanho de antes. Devolve o que aplicar quando o projeto estiver aberto.
pub fn boot(ed: &mut Ed, win: &mut Window) -> Option<Pending> {
    START.get_or_init(Instant::now);
    if !on() { return None; }
    let s = read().filter(|s| s.root.join("forja.json").is_file())?;
    // `make dev projeto`: so restaura se for o mesmo projeto da sessao; outro projeto abre do zero.
    let same = |p: &PathBuf| p.canonicalize().ok() == s.root.canonicalize().ok();
    match ed.acts.as_slice() { [] => {}, [Act::Open(p)] if same(p) => ed.acts.clear(), _ => return None }
    ed.acts.push(Act::Open(s.root.clone()));
    if !s.scene.is_empty() { ed.acts.push(Act::Scene(s.scene.clone())); }
    if let Some([x, y, w, h]) = s.window {
        win.position = WindowPosition::At(IVec2::new(x, y));
        win.resolution.set(w.max(640) as f32, h.max(400) as f32);
    }
    if s.panels.iter().all(|p| *p > 0.0) { let _ = PANELS.set(s.panels); }
    Some(Pending(s))
}

pub fn plugin(app: &mut App) {
    if on() { app.add_systems(Update, (apply, save).chain().after(crate::app::work)); }
}

/// Primeiro quadro com o projeto aberto: selecao, grupos, camera, ferramenta, aba e scripts.
fn apply(mut cmd: Commands, pending: Option<Res<Pending>>, mut ed: ResMut<Ed>, mut view: ResMut<View>) {
    let Some(p) = pending else { return };
    let s = &p.0;
    cmd.remove_resource::<Pending>();
    let Some(d) = ed.doc.as_ref() else { return };
    if d.root != s.root.canonicalize().unwrap_or(s.root.clone()) { return; }
    ed.selected = s.selected.clone().filter(|id| d.scene.objects.iter().any(|o| &o.id == id));
    ed.tree.closed = s.closed.iter().cloned().collect();
    let [yaw, pitch, dist, x, y, z] = s.camera;
    if dist > 0.0 { (view.yaw, view.pitch, view.dist, view.target) = (yaw, pitch, dist, Vec3::new(x, y, z)); }
    ed.tool = match s.tool.as_str() { "rotate" => Tool::Rotate, "scale" => Tool::Scale, _ => Tool::Move };
    for c in &s.code { if d_has(&ed, c) { crate::panels::code::open_code(&mut ed, c); } }
    if !ed.code.is_empty() { ed.code_at = s.code_at.min(ed.code.len() - 1); }
    // Jogando volta editando, mas com a aba Jogo a mostra.
    ed.tab = match s.tab.as_str() { "game" => Tab::Game, "code" if !ed.code.is_empty() => Tab::Code, _ => Tab::Scene };
    (ed.problems, ed.build.open) = (s.problems, s.build);
    mark("sessao");
    READY.get_or_init(|| START.get().map_or(0.0, |t| t.elapsed().as_secs_f64() * 1000.0));
}
fn d_has(ed: &Ed, f: &str) -> bool { ed.doc.as_ref().is_some_and(|d| d.root.join(f).is_file()) }

/// Marcas de tempo desde o comeco do processo, uma vez cada (para achar o que pesa na abertura).
static MARKS: Mutex<Vec<(&'static str, f64)>> = Mutex::new(Vec::new());
pub fn mark(name: &'static str) {
    if !on() { return; }
    let Ok(mut m) = MARKS.lock() else { return };
    if m.iter().any(|(n, _)| *n == name) { return; }
    m.push((name, START.get().map_or(0.0, |t| t.elapsed().as_secs_f64() * 1000.0)));
}

/// "processo aberto -> editor pronto com a sessao", em ms. O app escreve no terminal no primeiro desenho.
pub static READY: OnceLock<f64> = OnceLock::new();
/// Primeiro desenho com a sessao: mostra no terminal do `make dev` e guarda em ~/.forja/dev-tempos.log
/// (uma linha por reabertura), para medir sem olhar o terminal.
pub fn told(ms: f64) {
    let fases: String = MARKS.lock().map(|m| m.iter().map(|(n, t)| format!(" {n}={t:.0}")).collect()).unwrap_or_default();
    eprintln!("[forja dev] sessao restaurada: processo aberto -> editor pronto em {ms:.0} ms ({}).", fases.trim());
    use std::io::Write;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(file().with_file_name("dev-tempos.log")) { let _ = writeln!(f, "{stamp} {ms:.0} ms{fases}"); }
}

/// O que esta na tela agora, como sessao.
fn now(ed: &Ed, view: &View, win: Option<&Window>) -> Option<Session> {
    let d = ed.doc.as_ref()?;
    let mut closed: Vec<String> = ed.tree.closed.iter().cloned().collect();
    closed.sort();
    let round = |v: f32| (v * 1000.0).round() / 1000.0;
    Some(Session {
        root: d.root.clone(), scene: d.name.clone(), selected: ed.selected.clone(), closed,
        camera: [view.yaw, view.pitch, view.dist, view.target.x, view.target.y, view.target.z].map(round),
        tool: match ed.tool { Tool::Move => "move", Tool::Rotate => "rotate", Tool::Scale => "scale" }.into(),
        tab: match ed.tab { Tab::Scene => "scene", Tab::Game => "game", Tab::Code => "code", Tab::Image => "scene" }.into(),
        code: ed.code.iter().map(|c| c.path.clone()).collect(), code_at: ed.code_at,
        panels: SIZES.lock().map(|s| s.map(f32::round)).unwrap_or_default(), problems: ed.problems, build: ed.build.open,
        window: win.and_then(|w| match w.position { WindowPosition::At(p) => Some([p.x, p.y, w.resolution.width() as i32, w.resolution.height() as i32]), _ => None }),
    })
}

/// Grava quando muda, no maximo a cada 300 ms. Mudou e ainda nao deu o tempo: um despertador acorda o
/// editor parado para gravar (o dev.sh fecha com kill, sem aviso).
fn save(ed: Res<Ed>, view: Res<View>, win: Option<Single<&Window, With<PrimaryWindow>>>, mut last: Local<Option<Session>>, mut since: Local<Option<Instant>>) {
    let Some(s) = now(&ed, &view, win.as_deref().copied()) else { return };
    if last.as_ref() == Some(&s) { *since = None; return; }
    let t = *since.get_or_insert_with(|| {
        std::thread::spawn(|| { std::thread::sleep(Duration::from_millis(320)); if let Some(w) = WAKE.get() { w(); } });
        Instant::now()
    });
    if t.elapsed() < Duration::from_millis(300) { return; }
    if let Ok(j) = serde_json::to_string_pretty(&s) { let _ = forja_core::ops::write(&file(), &j); }
    *last = Some(s);
    *since = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sessao_vai_e_volta_do_arquivo() {
        let s = Session { root: "/tmp/jogo".into(), scene: "fase2".into(), selected: Some("player".into()), closed: vec!["casa".into()],
            camera: [0.6, 0.5, 22.0, 1.0, 0.0, -3.0], tool: "rotate".into(), tab: "code".into(), code: vec!["scripts/player.rhai".into()],
            code_at: 0, panels: [240.0, 300.0, 140.0], problems: true, build: false, window: Some([10, 40, 1440, 900]) };
        let back: Session = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back, s);
        let old: Session = serde_json::from_str(r#"{"root": "/tmp/jogo"}"#).unwrap();
        assert_eq!((old.scene.as_str(), old.window), ("", None), "arquivo antigo ou parcial ainda abre");
    }
}
