//! Configuracoes do projeto: dialogo aberto pelo menu do nome do projeto, na barra de cima.
//! Nome, id do pacote, versao, orientacao, cena inicial e icone, conferidos por `forja_core::project`
//! enquanto a pessoa digita; nada e gravado com problema.
use crate::{doc::*, ds::{controles::Select, dialogo::{Dialog, Note, field, footer, pair}, fields::{TextField, mono}, fonts::icons_family, icons, textos::{comum, opcao, proj as tx, toast}, tokens::{color as c, radius, size, space, text}, widgets::{Button, Segmented, Size, Variant}}};
use bevy_egui::egui::{self, RichText};
use forja_core::{Orientation, Project, project::{self, Issue}};
use serde_json::{Map, Value};
use std::{path::{Path, PathBuf}, sync::{Mutex, mpsc::{Receiver, channel}}};

/// Estado do dialogo: rascunho do forja.json e os problemas dele.
#[derive(Default)]
pub struct Form {
    pub open: bool,
    draft: Option<Project>,
    issues: Vec<Issue>,
    /// Rascunho da ultima conferencia, para so conferir de novo quando algo muda
    checked: String,
    pick: Option<Mutex<Receiver<PathBuf>>>,
    error: Option<String>,
}

/// Abre o dialogo com a configuracao atual do projeto.
pub fn open(ed: &mut Ed) {
    if let Some(d) = &ed.doc { ed.project = Form { open: true, draft: Some(d.project.clone()), ..Default::default() }; }
}

/// O icone escolhido fica dentro do projeto: se veio de fora, e copiado para images/.
fn inside(root: &Path, file: &Path) -> Result<String, String> {
    if let Ok(rel) = file.strip_prefix(root) { return Ok(rel.to_string_lossy().replace('\\', "/")); }
    let name = file.file_name().ok_or("arquivo sem nome")?.to_string_lossy().to_string();
    std::fs::create_dir_all(root.join("images")).map_err(|e| e.to_string())?;
    std::fs::copy(file, root.join("images").join(&name)).map_err(|e| e.to_string())?;
    Ok(format!("images/{name}"))
}

/// Campos que mudaram, no formato do `project::update`; `icon: null` tira o icone.
fn patch(draft: &Project) -> Map<String, Value> {
    let mut m = serde_json::to_value(draft).ok().and_then(|v| v.as_object().cloned()).unwrap_or_default();
    if draft.icon.is_none() { m.insert("icon".into(), Value::Null); }
    m
}

pub fn show(ctx: &egui::Context, ed: &mut Ed) {
    if !ed.project.open { return; }
    let Some((root, scenes, saved)) = ed.doc.as_ref().map(|d| (d.root.clone(), d.scenes.clone(), d.project.clone())) else { ed.project.open = false; return };
    let f = &mut ed.project;
    let Some(draft) = &mut f.draft else { f.open = false; return };
    // Icone escolhido no seletor de arquivos.
    let picked = f.pick.as_ref().and_then(|rx| rx.lock().unwrap().try_recv().ok());
    if let Some(file) = picked {
        f.pick = None;
        match inside(&root, &file) { Ok(rel) => draft.icon = Some(rel), Err(e) => f.error = Some(e) }
    }
    let key = serde_json::to_string(&*draft).unwrap_or_default();
    if key != f.checked { f.issues = project::check(&root, draft); f.checked = key; }

    let mut save = false;
    let lead = super::welcome::short_path(&root);
    let changed = serde_json::to_value(&*draft).ok() != serde_json::to_value(&saved).ok();
    let shown = Dialog::new("forja_config_projeto", tx::TITULO).glyph(icons::GEAR).lead(&lead).width(480.0).show(ctx, |ui| {
        let issues = f.issues.clone();
        // Problema do campo (o que esta errado e como resolver), conferido por forja_core::project.
        let problem = |field: &str| issues.iter().find(|i| i.field == field).map(|i| format!("{} {}", i.message, i.fix));
        let mut pick = false;

        let icon_problem = problem("icon").or(f.error.clone());
        field(ui, tx::ICONE, Note::pick(icon_problem.as_deref(), None), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = space::S12;
                let (tile, r) = ui.allocate_exact_size(egui::vec2(64.0, 64.0), egui::Sense::click());
                let tex = draft.icon.as_ref().and_then(|i| super::welcome::texture(ui.ctx(), &root.join(i).display().to_string(), || std::fs::read(root.join(i)).ok(), 128));
                match tex {
                    Some(t) => { egui::Image::from_texture(&t).corner_radius(radius::MD).paint_at(ui, tile); }
                    None => {
                        ui.painter().rect(tile, radius::MD, c::BG_INPUT, egui::Stroke::new(1.0, if r.hovered() { c::BORDER_INPUT } else { c::BORDER_SUBTLE }), egui::StrokeKind::Inside);
                        ui.painter().text(tile.center(), egui::Align2::CENTER_CENTER, icons::IMAGE, egui::FontId::new(22.0, icons_family()), c::TEXT_MUTED);
                    }
                }
                if r.hovered() { ui.painter().rect_stroke(tile, radius::MD, egui::Stroke::new(1.0, c::FOCUS_RING), egui::StrokeKind::Inside); }
                pick |= r.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(comum::ESCOLHER).clicked();
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = space::S6;
                    ui.add_space(space::S6);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = space::S6;
                        pick |= ui.add(Button::new(comum::ESCOLHER).icon(icons::IMAGE).size(Size::Sm)).clicked();
                        if draft.icon.is_some() && ui.add(Button::new(comum::EXCLUIR).variant(Variant::Ghost).size(Size::Sm)).clicked() { draft.icon = None; }
                    });
                    match &draft.icon {
                        Some(i) => { ui.add(egui::Label::new(RichText::new(i).font(mono()).color(c::TEXT_MUTED)).truncate()); }
                        None => { ui.add(egui::Label::new(RichText::new(tx::ICONE_DICA).size(text::SMALL).color(c::TEXT_MUTED)).wrap()); }
                    }
                });
            });
        });
        if pick && f.pick.is_none() {
            let (tx, rx) = channel();
            let d = rfd::AsyncFileDialog::new().set_title(tx::ICONE).add_filter("PNG", &["png"]).set_directory(&root).pick_file();
            bevy::tasks::IoTaskPool::get().spawn(async move { if let Some(h) = d.await { let _ = tx.send(h.path().to_path_buf()); } }).detach();
            f.pick = Some(rx.into());
        }

        let p = problem("name");
        field(ui, tx::NOME, Note::pick(p.as_deref(), None), |ui| ui.add(TextField::new(&mut draft.name).error(p.is_some())));
        let (pb, pv) = (problem("bundle_id"), problem("version"));
        pair(ui, 0.66,
            |ui| { field(ui, tx::ID_PACOTE, Note::pick(pb.as_deref(), Some(tx::ID_PACOTE_DICA)), |ui| ui.add(TextField::new(&mut draft.bundle_id).hint("com.estudio.jogo").error(pb.is_some()))); },
            |ui| { field(ui, tx::VERSAO, Note::pick(pv.as_deref(), None), |ui| ui.add(TextField::new(&mut draft.version).hint("1.0.0").error(pv.is_some()))); });
        let ps = problem("start_scene");
        pair(ui, 0.5,
            |ui| {
                field(ui, tx::ORIENTACAO, Note::None, |ui| {
                    let opts = [(icons::DEVICE_MOBILE, opcao::PORTRAIT, ""), (icons::ROTATE_SCREEN, opcao::LANDSCAPE, "")];
                    let mut o = usize::from(draft.orientation == Orientation::Landscape);
                    ui.add(Segmented::new(&mut o, &opts));
                    draft.orientation = if o == 1 { Orientation::Landscape } else { Orientation::Portrait };
                });
            },
            |ui| {
                field(ui, tx::CENA_INICIAL, Note::pick(ps.as_deref(), None), |ui| {
                    let opts: Vec<(&str, &str)> = scenes.iter().map(|s| (s.as_str(), s.as_str())).collect();
                    Select::new("proj-cena", &mut draft.start_scene, &opts).height(size::CONTROL_MD).show(ui);
                });
            });

        footer(ui, |ui| {
            save |= ui.add(Button::primary(comum::SALVAR).enabled(changed && f.issues.is_empty())).clicked();
            if ui.add(Button::new(comum::CANCELAR).variant(Variant::Ghost)).clicked() { f.open = false; }
        });
    });
    if shown.close { f.open = false; }
    if save && let Some(draft) = f.draft.clone() {
        match project::update(&root, &patch(&draft)) {
            Ok(p) => {
                if let Some(d) = &mut ed.doc { d.project = p; }
                ed.project.open = false;
                super::viewport::orientation(ed);
                ed.say(Level::Ok, format!("{} · {}", tx::TITULO, toast::SALVO));
            }
            Err(issues) => ed.project.issues = issues,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn icone_de_fora_e_copiado_para_images() {
        let root = std::env::temp_dir().join(format!("forja-proj-ui-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("images")).unwrap();
        std::fs::write(root.join("images/a.png"), b"x").unwrap();
        assert_eq!(inside(&root, &root.join("images/a.png")).unwrap(), "images/a.png");
        let fora = std::env::temp_dir().join(format!("forja-icone-{}.png", std::process::id()));
        std::fs::write(&fora, b"y").unwrap();
        let rel = inside(&root, &fora).unwrap();
        assert!(rel.starts_with("images/forja-icone-") && root.join(&rel).is_file());
        let _ = (std::fs::remove_dir_all(&root), std::fs::remove_file(&fora));
    }
    #[test]
    fn sem_icone_manda_null_para_tirar() {
        let p = Project { name: "J".into(), bundle_id: "com.a.b".into(), version: "1.0".into(), start_scene: "main".into(), orientation: Orientation::Portrait, icon: None, main_language: "pt".into(), splash: None, names: Default::default(), android: Default::default(), ios: Default::default(), services: Default::default() };
        assert_eq!(patch(&p)["icon"], Value::Null);
    }
}
