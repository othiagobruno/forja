//! Configuracoes do projeto: dialogo aberto pelo menu do nome do projeto, na barra de cima.
//! Nome, id do pacote, versao, orientacao, cena inicial e icone, conferidos por `forja_core::project`
//! enquanto a pessoa digita; nada e gravado com problema.
use crate::{doc::*, ds::{fonts::semibold, icons, textos::{comum, opcao, proj as tx, toast}, tokens::{color as c, space, text}, widgets::{Button, Segmented}}};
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

    let (mut open, mut save) = (true, false);
    egui::Window::new(tx::TITULO).open(&mut open).collapsible(false).resizable(false).default_width(440.0)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.spacing_mut().item_spacing.y = space::S4;
            let issues = f.issues.clone();
            let problem = |ui: &mut egui::Ui, field: &str| for i in issues.iter().filter(|i| i.field == field) {
                ui.label(RichText::new(&i.message).size(text::SMALL).color(c::DANGER));
                ui.label(RichText::new(&i.fix).size(text::SMALL).color(c::TEXT_MUTED));
            };
            let title = |ui: &mut egui::Ui, t: &str| { ui.add_space(space::S6); ui.label(RichText::new(t).font(semibold(text::SMALL)).color(c::TEXT_SECONDARY)); };
            let input = |ui: &mut egui::Ui, v: &mut String, hint: &str| { ui.add(egui::TextEdit::singleline(v).hint_text(hint).desired_width(f32::INFINITY)); };

            title(ui, tx::NOME);
            input(ui, &mut draft.name, "");
            problem(ui, "name");
            title(ui, tx::ID_PACOTE);
            input(ui, &mut draft.bundle_id, "com.estudio.jogo");
            ui.label(RichText::new(tx::ID_PACOTE_DICA).size(text::SMALL).color(c::TEXT_MUTED));
            problem(ui, "bundle_id");
            title(ui, tx::VERSAO);
            input(ui, &mut draft.version, "1.0.0");
            problem(ui, "version");

            title(ui, tx::ORIENTACAO);
            let opts = [(icons::DEVICE_MOBILE, opcao::PORTRAIT, ""), (icons::ROTATE_SCREEN, opcao::LANDSCAPE, "")];
            let mut o = usize::from(draft.orientation == Orientation::Landscape);
            ui.add(Segmented::new(&mut o, &opts));
            draft.orientation = if o == 1 { Orientation::Landscape } else { Orientation::Portrait };

            title(ui, tx::CENA_INICIAL);
            egui::ComboBox::from_id_salt("proj-cena").selected_text(draft.start_scene.as_str()).width(ui.available_width()).show_ui(ui, |ui| {
                for s in &scenes { ui.selectable_value(&mut draft.start_scene, s.clone(), s); }
            });
            problem(ui, "start_scene");

            title(ui, tx::ICONE);
            ui.horizontal(|ui| {
                ui.label(RichText::new(draft.icon.as_deref().unwrap_or("—")).size(text::SMALL).color(c::TEXT_PRIMARY));
                if ui.add(Button::new(comum::ESCOLHER).icon(icons::IMAGE)).clicked() && f.pick.is_none() {
                    let (tx, rx) = channel();
                    let d = rfd::AsyncFileDialog::new().set_title(tx::ICONE).add_filter("PNG", &["png"]).set_directory(&root).pick_file();
                    bevy::tasks::IoTaskPool::get().spawn(async move { if let Some(h) = d.await { let _ = tx.send(h.path().to_path_buf()); } }).detach();
                    f.pick = Some(rx.into());
                }
                if draft.icon.is_some() && ui.add(Button::new(comum::EXCLUIR).icon(icons::CLOSE)).clicked() { draft.icon = None; }
            });
            problem(ui, "icon");
            if let Some(e) = &f.error { ui.label(RichText::new(e).size(text::SMALL).color(c::DANGER)); }

            ui.add_space(space::S12);
            ui.horizontal(|ui| {
                let changed = serde_json::to_value(&*draft).ok() != serde_json::to_value(&saved).ok();
                if ui.add(Button::primary(comum::SALVAR).enabled(changed && f.issues.is_empty())).clicked() { save = true; }
                if ui.add(Button::new(comum::CANCELAR)).clicked() { f.open = false; }
            });
        });
    if !open { f.open = false; }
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
        let p = Project { name: "J".into(), bundle_id: "com.a.b".into(), version: "1.0".into(), start_scene: "main".into(), orientation: Orientation::Portrait, icon: None, main_language: "pt".into(), splash: None, names: Default::default(), android: Default::default(), ios: Default::default() };
        assert_eq!(patch(&p)["icon"], Value::Null);
    }
}
