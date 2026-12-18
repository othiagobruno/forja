//! Trazer arquivos arrastando para a janela do editor (pedido do usuario, importacao 3D). O que o jogo le
//! direto (.glb, .gltf, .png, .jpg, .ogg, .wav, .rhai) e copiado para a pasta certa; modelo solto em
//! cima da cena ja vira objeto. FBX, OBJ, STL e os do Blender viram .glb em models/ pela importacao do
//! Heitor (forja_import); varios FBX de um personagem do Mixamo perguntam se viram animacoes dele. Tudo
//! roda numa thread, com progresso.
use crate::{doc::*, ds::{texts::{importar as t, preencher}, tokens::{color as c, radius, space, text}}};
use bevy_egui::egui;
use forja_import::{Group, Kind};
use std::{path::{Path, PathBuf}, sync::{Mutex, mpsc}};

/// Pasta de cada tipo que o jogo le direto.
fn folder(ext: &str) -> Option<&'static str> {
    match ext { "glb" | "gltf" => Some("models"), "png" | "jpg" | "jpeg" => Some("images"), "ogg" | "wav" => Some("sounds"), "rhai" => Some("scripts"), _ => None }
}
/// Um trabalho da fila: copiar para uma pasta, ou converter para .glb (juntando animacoes ou nao).
#[derive(Clone)]
enum Job { Copy(PathBuf, &'static str), Convert(Vec<PathBuf>, bool) }
/// Recado da thread de importacao para a tela.
enum Msg { Done(Result<String, String>), Step(String), Warn(String), Group(Option<Group>) }

/// Importacao em andamento: fila, quantos ja foram, se os modelos vao para a cena, o passo de agora e,
/// enquanto espera a resposta, o personagem do Mixamo achado.
#[derive(Default)]
pub struct Importing { rx: Option<Mutex<mpsc::Receiver<Msg>>>, done: Vec<String>, total: usize, scene: bool, step: Option<String>, queue: Vec<Job>, ask: Option<Group>, waiting: bool }

/// Chamado a cada quadro pelo app: mostra o aviso enquanto a pessoa arrasta, comeca a copia ao soltar e
/// acompanha o progresso. `scene` e a area central (a cena), para saber onde o arquivo caiu.
pub fn drops(ctx: &egui::Context, ed: &mut Ed, scene: Option<egui::Rect>) {
    poll(ctx, ed);
    let (hover, dropped, at) = ctx.input(|i| (!i.raw.hovered_files.is_empty(), i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect::<Vec<_>>(), i.pointer.hover_pos()));
    if hover { overlay(ctx, t::SOLTE.get()); }
    if dropped.is_empty() || ed.doc.is_none() { return; }
    let on_scene = ed.tab == Tab::Scene && scene.zip(at).is_some_and(|(r, p)| r.contains(p));
    start(ed, dropped, on_scene);
}

fn ext_of(p: &Path) -> String { p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default() }
fn file_name(p: &Path) -> String { p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default() }

fn start(ed: &mut Ed, files: Vec<PathBuf>, on_scene: bool) {
    if ed.import.rx.is_some() || ed.import.ask.is_some() { return; }
    let (mut copy, mut convert) = (vec![], vec![]);
    for p in files {
        let (ext, name) = (ext_of(&p), file_name(&p));
        match (folder(&ext), forja_import::kind(&p)) {
            (Some(dir), _) => copy.push(Job::Copy(p, dir)),
            (None, Some(k)) if k != Kind::Gltf => convert.push(p),
            _ => ed.say(Level::Warn, preencher(t::NAO_SUPORTADO, &[("arquivo", &name), ("ext", &ext)])),
        }
    }
    let fbx = convert.len() >= 2 && convert.iter().all(|p| forja_import::kind(p) == Some(Kind::Fbx));
    // Varios FBX: confere na thread se e um personagem do Mixamo (abre cada arquivo, ~10 ms cada).
    let queue: Vec<Job> = copy.into_iter().chain(convert.iter().map(|p| Job::Convert(vec![p.clone()], false))).collect();
    if queue.is_empty() { return; }
    ed.import = Importing { scene: on_scene, queue, ..default() };
    if fbx {
        let (tx, rx) = mpsc::channel();
        ed.import.rx = Some(rx.into());
        ed.import.waiting = true;
        std::thread::Builder::new().name("forja-mixamo".into()).spawn(move || {
            let _ = tx.send(Msg::Group(forja_import::mixamo_group(&convert)));
            if let Some(w) = WAKE.get() { w(); }
        }).ok();
    } else { run(ed); }
}

/// Roda a fila numa thread: copia ou converte um por vez, avisando cada passo.
fn run(ed: &mut Ed) {
    let Some(root) = ed.doc.as_ref().map(|d| d.root.clone()) else { return };
    let jobs = std::mem::take(&mut ed.import.queue);
    let (tx, rx) = mpsc::channel();
    (ed.import.rx, ed.import.total, ed.import.waiting) = (Some(rx.into()), jobs.len(), false);
    std::thread::Builder::new().name("forja-importar".into()).spawn(move || {
        let wake = || if let Some(w) = WAKE.get() { w(); };
        for job in jobs {
            let r = match &job {
                Job::Copy(src, dir) => bring(&root, src, dir).map_err(|e| (file_name(src), e)),
                Job::Convert(files, merge) => convert(&root, files, *merge, &|m| { let _ = tx.send(m); wake(); }).map_err(|e| (file_name(&files[0]), e)),
            };
            if let Ok(rel) = &r { forja_core::live::Hub::global().publish("editor", forja_core::live::Change::Asset { path: rel.clone() }); }
            if tx.send(Msg::Done(r.map_err(|(f, e)| preencher(t::ERRO, &[("arquivo", &f), ("erro", &e)])))).is_err() { return; }
            wake();
        }
    }).ok();
}

/// Converte para models/<nome>.glb (sem apagar outro de mesmo nome). Juntando, o nome e o do personagem e
/// cada animacao fica com o nome do arquivo dela.
fn convert(root: &Path, files: &[PathBuf], merge: bool, say: &dyn Fn(Msg)) -> Result<String, String> {
    let stem = files[0].file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    std::fs::create_dir_all(root.join("models")).map_err(|e| e.to_string())?;
    let rel = std::iter::once(format!("models/{stem}.glb")).chain((2..).map(|n| format!("models/{stem}_{n}.glb"))).find(|r| !root.join(r).exists()).unwrap();
    let name = file_name(&files[0]);
    let opt = forja_import::Options { merge_animations: merge, ..Default::default() };
    let rep = forja_import::to_glb_with(files, &root.join(&rel), &opt, &|_, _| say(Msg::Step(preencher(t::CONVERTENDO, &[("arquivo", &name)]))))?;
    for w in rep.warnings { say(Msg::Warn(format!("{name}: {w}"))); }
    Ok(rel)
}

fn default<T: Default>() -> T { T::default() }

/// Copia `src` para `pasta/nome` do projeto, sem apagar o que ja existe (nome_2, nome_3...). Devolve o
/// caminho relativo.
fn bring(root: &Path, src: &Path, dir: &str) -> Result<String, String> {
    let (stem, ext) = (src.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(), ext_of(src));
    std::fs::create_dir_all(root.join(dir)).map_err(|e| e.to_string())?;
    let rel = std::iter::once(format!("{dir}/{stem}.{ext}")).chain((2..).map(|n| format!("{dir}/{stem}_{n}.{ext}"))).find(|r| !root.join(r).exists()).unwrap();
    std::fs::copy(src, root.join(&rel)).map_err(|e| e.to_string())?;
    Ok(rel)
}

fn poll(ctx: &egui::Context, ed: &mut Ed) {
    if ed.import.ask.is_some() { ask(ctx, ed); return; }
    let Some(rx) = &ed.import.rx else { return };
    let got: Vec<_> = rx.lock().map(|r| r.try_iter().collect()).unwrap_or_default();
    for m in got {
        match m {
            Msg::Done(Ok(rel)) => { ed.import.done.push(rel); ed.import.step = None; }
            Msg::Done(Err(e)) => { ed.import.total = ed.import.total.saturating_sub(1); ed.say(Level::Error, e); }
            Msg::Step(s) => ed.import.step = Some(s),
            Msg::Warn(w) => ed.say(Level::Warn, w),
            Msg::Group(g) => { ed.import.rx = None; match g { Some(g) => ed.import.ask = Some(g), None => run(ed) } return; }
        }
    }
    if ed.import.waiting { ctx.request_repaint_after(std::time::Duration::from_millis(100)); return; }
    if ed.import.done.len() < ed.import.total {
        match ed.import.step.clone() { Some(s) => pill(ctx, &s), None => progress(ctx, ed.import.done.len() + 1, ed.import.total) }
        // So enquanto copia; parado, nada pede quadro (LEVE).
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
        return;
    }
    let Importing { done, scene, .. } = std::mem::take(&mut ed.import);
    finish(ed, done, scene);
}

/// "Juntar como animacoes deste personagem?" para varios FBX do Mixamo.
fn ask(ctx: &egui::Context, ed: &mut Ed) {
    let Some(g) = ed.import.ask.clone() else { return };
    let stem = |p: &PathBuf| p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let names: Vec<String> = g.clips.iter().map(stem).collect();
    let mut pick = None;
    let dica = preencher(t::JUNTAR_DICA, &[("personagem", &stem(&g.skin)), ("n", &names.len()), ("nomes", &names.join(", "))]);
    let shown = crate::ds::dialog::Dialog::new(egui::Id::new("juntar-mixamo"), t::JUNTAR.get()).glyph(egui_phosphor::regular::PERSON_SIMPLE_RUN).show(ctx, |ui| {
        ui.add(egui::Label::new(egui::RichText::new(&dica).color(c::TEXT_SECONDARY)).wrap());
        ui.add_space(space::S16);
        crate::ds::dialog::footer(ui, |ui| {
            if ui.add(crate::ds::widgets::Button::primary(t::JUNTAR_SIM.get())).clicked() { pick = Some(true); }
            if ui.add(crate::ds::widgets::Button::new(t::JUNTAR_NAO.get())).clicked() { pick = Some(false); }
        });
    });
    // Fechar sem escolher (Esc, fora) traz separados: nada se perde.
    if shown.close && pick.is_none() { pick = Some(false); }
    let Some(merge) = pick else { return };
    ed.import.ask = None;
    if merge {
        let mine: Vec<&PathBuf> = std::iter::once(&g.skin).chain(&g.clips).collect();
        ed.import.queue.retain(|j| !matches!(j, Job::Convert(f, _) if f.len() == 1 && mine.contains(&&f[0])));
        ed.import.queue.push(Job::Convert(std::iter::once(g.skin.clone()).chain(g.clips.iter().cloned()).collect(), true));
    }
    run(ed);
}

fn finish(ed: &mut Ed, done: Vec<String>, scene: bool) {
    if done.is_empty() { return; }
    let models: Vec<&String> = done.iter().filter(|r| r.starts_with("models/")).collect();
    if scene && !models.is_empty() {
        let objs: Vec<forja_core::GameObject> = models.iter().filter_map(|rel| {
            let stem = Path::new(rel.as_str()).file_stem()?.to_string_lossy().into_owned();
            let id = ed.doc.as_ref()?.free_id(&stem);
            serde_json::from_value(serde_json::json!({"id": id, "components": {"model": {"path": rel}}})).ok()
        }).collect();
        let last = objs.last().map(|o| o.id.clone());
        let names: Vec<String> = objs.iter().map(|o| o.id.clone()).collect();
        ed.edit_files(vec![], |s| s.objects.extend(objs));
        ed.selected = last;
        for n in names { ed.say(Level::Ok, preencher(t::NA_CENA, &[("arquivo", &n)])); }
    }
    match &done[..] {
        [one] => { let (dir, name) = one.split_once('/').unwrap_or(("", one)); ed.say(Level::Ok, preencher(t::PRONTO, &[("arquivo", &name), ("pasta", &dir)])); }
        many => ed.say(Level::Ok, preencher(t::PRONTO_VARIOS, &[("n", &many.len())])),
    }
    ed.acts.push(Act::Files(done));
}

/// Aviso por cima da janela enquanto a pessoa arrasta arquivos sobre ela.
fn overlay(ctx: &egui::Context, msg: &str) {
    let r = ctx.content_rect();
    let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("soltar-arquivos")));
    p.rect_filled(r, 0, c::BG_APP.gamma_multiply(0.75));
    p.rect_stroke(r.shrink(space::S12), radius::LG, egui::Stroke::new(2.0, c::ACCENT), egui::StrokeKind::Inside);
    p.text(r.center(), egui::Align2::CENTER_CENTER, msg, egui::FontId::proportional(text::TITLE), c::TEXT_PRIMARY);
}

/// "Trazendo 2 de 5…" embaixo, no meio da janela.
fn progress(ctx: &egui::Context, n: usize, total: usize) { pill(ctx, &preencher(t::TRAZENDO, &[("n", &n), ("total", &total)])); }
fn pill(ctx: &egui::Context, msg: &str) {
    let r = ctx.content_rect();
    let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("importando")));
    let g = p.layout_no_wrap(msg.to_string(), egui::FontId::proportional(text::SMALL), c::TEXT_PRIMARY);
    let at = egui::pos2(r.center().x, r.bottom() - 64.0);
    let bg = egui::Rect::from_center_size(at, g.size() + egui::vec2(space::S12 * 2.0, space::S8 * 2.0));
    p.rect_filled(bg, radius::FULL, c::BG_ELEVATED);
    p.galley(bg.center() - g.size() / 2.0, g, c::TEXT_PRIMARY);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soltar_copia_para_a_pasta_certa_sem_apagar() {
        let dir = std::env::temp_dir().join(format!("forja-importar-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("Heroi.glb");
        std::fs::write(&src, b"glTF").unwrap();
        let root = dir.join("jogo");
        assert_eq!(bring(&root, &src, folder("glb").unwrap()).unwrap(), "models/Heroi.glb");
        assert_eq!(bring(&root, &src, "models").unwrap(), "models/Heroi_2.glb", "o primeiro continua la");
        assert_eq!((folder("PNG".to_lowercase().as_str()), folder("fbx")), (Some("images"), None));
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// Foto sem janela da pergunta do Mixamo. `FORJA_FOTOS=pasta cargo test -p forja_editor foto_juntar`
    #[test]
    fn foto_juntar_mixamo() {
        let Some(dir) = crate::ds::photo::pasta() else { return };
        let mut ed = Ed::default();
        ed.import.ask = Some(Group { skin: "Heroi.fbx".into(), clips: ["correr.fbx", "pular.fbx", "parado.fbx", "dancar.fbx"].map(PathBuf::from).to_vec() });
        let img = crate::ds::photo::foto(720.0, 420.0, 6, |ui| ask(&ui.ctx().clone(), &mut ed));
        crate::ds::photo::gravar(&img, &dir.join("importar-juntar.png"));
    }
    /// OBJ solto vira models/<nome>.glb pelo forja_import, sem apagar outro de mesmo nome.
    #[test]
    fn obj_vira_glb_em_models() {
        let dir = std::env::temp_dir().join(format!("forja-importar-obj-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("caixa.obj");
        std::fs::write(&src, "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n").unwrap();
        let root = dir.join("jogo");
        let rel = convert(&root, std::slice::from_ref(&src), false, &|_| {}).unwrap();
        assert_eq!(rel, "models/caixa.glb");
        assert!(std::fs::read(root.join(&rel)).unwrap().starts_with(b"glTF"), "e um .glb de verdade");
        assert_eq!(convert(&root, &[src], false, &|_| {}).unwrap(), "models/caixa_2.glb");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
