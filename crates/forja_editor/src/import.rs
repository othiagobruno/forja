//! Trazer arquivos arrastando para a janela do editor (pedido do usuario, importacao 3D). O que o jogo le
//! direto (.glb, .gltf, .png, .jpg, .ogg, .wav, .rhai) e copiado para a pasta certa; modelo solto em
//! cima da cena ja vira objeto. FBX, OBJ, STL e os do Blender viram .glb pela importacao do Heitor
//! (forja_core), ligada aqui quando estiver pronta. A copia roda numa thread, com progresso.
use crate::{doc::*, ds::{textos::{importar as t, preencher}, tokens::{color as c, radius, space, text}}};
use bevy_egui::egui;
use std::{path::{Path, PathBuf}, sync::{Mutex, mpsc}};

/// Pasta de cada tipo que o jogo le direto.
fn folder(ext: &str) -> Option<&'static str> {
    match ext { "glb" | "gltf" => Some("models"), "png" | "jpg" | "jpeg" => Some("images"), "ogg" | "wav" => Some("sounds"), "rhai" => Some("scripts"), _ => None }
}
/// Formatos que viram .glb na importacao (forja_core, Heitor).
const CONVERT: [&str; 7] = ["fbx", "obj", "stl", "blend", "dae", "3ds", "ply"];

/// Copia em andamento: quantos ja foram, de quantos, e se os modelos vao para a cena.
#[derive(Default)]
pub struct Importing { rx: Option<Mutex<mpsc::Receiver<Result<String, String>>>>, done: Vec<String>, total: usize, scene: bool }

/// Chamado a cada quadro pelo app: mostra o aviso enquanto a pessoa arrasta, comeca a copia ao soltar e
/// acompanha o progresso. `scene` e a area central (a cena), para saber onde o arquivo caiu.
pub fn drops(ctx: &egui::Context, ed: &mut Ed, scene: Option<egui::Rect>) {
    poll(ctx, ed);
    let (hover, dropped, at) = ctx.input(|i| (!i.raw.hovered_files.is_empty(), i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect::<Vec<_>>(), i.pointer.hover_pos()));
    if hover { overlay(ctx, t::SOLTE); }
    if dropped.is_empty() || ed.doc.is_none() { return; }
    let on_scene = ed.tab == Tab::Scene && scene.zip(at).is_some_and(|(r, p)| r.contains(p));
    start(ed, dropped, on_scene);
}

fn ext_of(p: &Path) -> String { p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default() }
fn file_name(p: &Path) -> String { p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default() }

fn start(ed: &mut Ed, files: Vec<PathBuf>, on_scene: bool) {
    let Some(root) = ed.doc.as_ref().map(|d| d.root.clone()) else { return };
    let mut copy = vec![];
    for p in files {
        let (ext, name) = (ext_of(&p), file_name(&p));
        match folder(&ext) {
            Some(dir) => copy.push((p, dir)),
            None if CONVERT.contains(&ext.as_str()) => ed.say(Level::Warn, preencher(t::EM_BREVE, &[("arquivo", &name), ("ext", &ext)])),
            None => ed.say(Level::Warn, preencher(t::NAO_SUPORTADO, &[("arquivo", &name), ("ext", &ext)])),
        }
    }
    if copy.is_empty() { return; }
    let (tx, rx) = mpsc::channel();
    ed.import = Importing { rx: Some(rx.into()), done: vec![], total: copy.len(), scene: on_scene };
    std::thread::Builder::new().name("forja-importar".into()).spawn(move || {
        for (src, dir) in copy {
            let r = bring(&root, &src, dir).map_err(|e| preencher(t::ERRO, &[("arquivo", &file_name(&src)), ("erro", &e)]));
            if tx.send(r).is_err() { return; }
            if let Some(w) = WAKE.get() { w(); }
        }
    }).ok();
}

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
    let Some(rx) = &ed.import.rx else { return };
    let got: Vec<_> = rx.lock().map(|r| r.try_iter().collect()).unwrap_or_default();
    let mut errs = vec![];
    for r in got { match r { Ok(rel) => ed.import.done.push(rel), Err(e) => { ed.import.total -= 1; errs.push(e); } } }
    for e in errs { ed.say(Level::Error, e); }
    if ed.import.done.len() < ed.import.total {
        progress(ctx, ed.import.done.len() + 1, ed.import.total);
        // So enquanto copia; parado, nada pede quadro (LEVE).
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
        return;
    }
    let Importing { done, scene, .. } = std::mem::take(&mut ed.import);
    finish(ed, done, scene);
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
fn progress(ctx: &egui::Context, n: usize, total: usize) {
    let r = ctx.content_rect();
    let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("importando")));
    let g = p.layout_no_wrap(preencher(t::TRAZENDO, &[("n", &n), ("total", &total)]), egui::FontId::proportional(text::SMALL), c::TEXT_PRIMARY);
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
}
