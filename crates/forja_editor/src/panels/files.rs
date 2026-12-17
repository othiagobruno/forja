//! Navegador de arquivos: arvore do projeto, abrir, criar script e cena, renomear, lixeira com
//! desfazer e "Mostrar no Finder". As operacoes ficam em `forja_core::files`.
use super::{code::open_code, hierarchy::tree};
use crate::{doc::*, ds::{icons::icon, tokens::{color, space}}};
use bevy_egui::egui::{self, RichText};
use egui_phosphor::regular as ph;
use forja_core::files::{self, Node};
use std::time::{Duration, Instant};

/// Estado do navegador que nao precisa ficar no documento.
#[derive(Clone, Default)]
struct View {
    files: bool,
    /// Pedindo nome: (pasta, texto). Pasta "scripts" = novo script, "scenes" = nova cena.
    new: Option<(&'static str, String)>,
    /// Renomeando: (caminho, texto)
    rename: Option<(String, String)>,
    /// Ultimo arquivo mandado para a lixeira, para o "Desfazer"
    trashed: Option<(String, String, Instant)>,
    /// Pede o foco do campo de nome uma vez so. Pedir em todo quadro apaga o `lost_focus`
    /// (o egui calcula na hora), e ai Enter, Esc e clique fora nao fazem nada.
    focus: bool,
}

/// Painel da esquerda: Hierarquia ou Arquivos. Provisorio ate a activity bar do F1.
pub fn left(ui: &mut egui::Ui, ed: &mut Ed) {
    let id = egui::Id::new("forja_files");
    let mut v: View = ui.ctx().data(|d| d.get_temp(id)).unwrap_or_default();
    ui.horizontal(|ui| {
        if ui.selectable_label(!v.files, (icon(ph::TREE_STRUCTURE), "Hierarquia")).clicked() { v.files = false; }
        if ui.selectable_label(v.files, (icon(ph::FOLDER), "Arquivos")).clicked() { v.files = true; }
    });
    ui.separator();
    if v.files { panel(ui, ed, &mut v); } else { tree(ui, ed); }
    ui.ctx().data_mut(|d| d.insert_temp(id, v));
}

fn panel(ui: &mut egui::Ui, ed: &mut Ed, v: &mut View) {
    let Some(root) = ed.doc.as_ref().map(|d| d.root.clone()) else { return };
    // Linhas que quebram em vez de alargar o painel (largura fixa ao trocar de aba ou apagar).
    ui.horizontal_wrapped(|ui| {
        if ui.button((icon(ph::FILE_PLUS), "Novo script…")).clicked() { v.new = Some(("scripts", String::new())); v.rename = None; v.focus = true; }
        if ui.button((icon(ph::FILE_PLUS), "Nova cena…")).clicked() { v.new = Some(("scenes", String::new())); v.rename = None; v.focus = true; }
    });
    if let Some((dir, name)) = &mut v.new {
        let mut done = None;
        ui.horizontal(|ui| {
            let r = ui.add(egui::TextEdit::singleline(name).hint_text(if *dir == "scripts" { "Nome do script" } else { "Nome da cena" }).desired_width((ui.available_width() - 100.0).max(80.0))); // sobra para Criar e X sem alargar o painel
            if std::mem::take(&mut v.focus) { r.request_focus(); }
            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { done = Some(true); }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) { done = Some(false); }
            if ui.add_enabled(!name.trim().is_empty(), egui::Button::new("Criar")).clicked() { done = Some(true); }
            if ui.button(icon(ph::X)).on_hover_text("Cancelar (Esc)").clicked() { done = Some(false); }
        });
        match done {
            Some(true) if name.trim().is_empty() => {}
            Some(true) => {
                let r = if *dir == "scripts" { files::new_script(&root, name).inspect(|p| open_code(ed, p)) } else { files::new_scene(&root, name).inspect(|n| ed.acts.push(Act::Scene(n.clone()))) };
                match r { Ok(p) => { ed.say(Level::Info, format!("{p} criado")); v.new = None; } Err(e) => ed.say(Level::Error, e) }
            }
            Some(false) => v.new = None,
            None => {}
        }
    }
    if let Some((rel, t, at)) = v.trashed.clone() {
        if at.elapsed() > Duration::from_secs(10) { v.trashed = None; } else {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("{} movido para a lixeira", rel.rsplit('/').next().unwrap_or(&rel))).color(color::TEXT_SECONDARY));
                if ui.button("Desfazer").clicked() {
                    match files::restore(&root, &t) { Ok(p) => ed.say(Level::Info, format!("{p} voltou")), Err(e) => ed.say(Level::Error, e) }
                    v.trashed = None;
                }
            });
            ui.ctx().request_repaint_after(Duration::from_secs(1));
        }
    }
    ui.add_space(space::S4);
    let nodes = files::tree(&root);
    if nodes.iter().all(|n| n.children.is_empty()) {
        ui.label(RichText::new("Nenhum arquivo ainda. Crie um script ou peça para a IA.").color(color::TEXT_SECONDARY));
    }
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| for n in &nodes { node(ui, ed, v, &root, n); });
}

fn node(ui: &mut egui::Ui, ed: &mut Ed, v: &mut View, root: &std::path::Path, n: &Node) {
    if n.dir {
        egui::CollapsingHeader::new(n.name.as_str()).id_salt(&n.path).default_open(n.path == "scripts" || n.path == "scenes")
            .show(ui, |ui| for c in &n.children { node(ui, ed, v, root, c); });
        return;
    }
    if let Some((p, name)) = &mut v.rename && *p == n.path {
        let r = ui.add(egui::TextEdit::singleline(name).desired_width(f32::INFINITY)).on_hover_text("Enter confirma, Esc cancela");
        if std::mem::take(&mut v.focus) { r.request_focus(); }
        // Enter confirma; Esc ou clique fora cancela.
        if r.lost_focus() {
            if ui.input(|i| i.key_pressed(egui::Key::Enter)) && name.trim() != n.name {
                match files::rename(root, &n.path, name) {
                    Ok(r) => {
                        for c in ed.code.iter_mut().filter(|c| c.path == n.path) { c.path = r.path.clone(); }
                        let mut m = format!("Agora se chama {}", r.path);
                        if !r.scripts.is_empty() { m += &format!(". Ainda citam o nome antigo: {}", r.scripts.join(", ")); }
                        ed.say(if r.scripts.is_empty() { Level::Info } else { Level::Warn }, m);
                    }
                    Err(e) => ed.say(Level::Error, e),
                }
            }
            v.rename = None;
        }
        return;
    }
    let glyph = if n.name.ends_with(".rhai") { ph::FILE_CODE } else if n.name.ends_with(".scene.json") { ph::CUBE } else if n.path.starts_with("sounds/") { ph::SPEAKER_HIGH } else if n.path.starts_with("images/") { ph::IMAGE } else { ph::FILE };
    let r = ui.selectable_label(ed.code.get(ed.code_at).is_some_and(|c| c.path == n.path) && ed.tab == Tab::Code, (icon(glyph), n.name.as_str()));
    if r.double_clicked() || r.clicked() { open(ed, n); }
    r.context_menu(|ui| {
        if ui.button("Abrir").clicked() { open(ed, n); ui.close(); }
        if ui.button("Renomear").clicked() { v.rename = Some((n.path.clone(), n.name.clone())); v.new = None; v.focus = true; ui.close(); }
        if ui.button("Mostrar no Finder").clicked() { let _ = std::process::Command::new("open").arg("-R").arg(root.join(&n.path)).spawn(); ui.close(); }
        if ui.button("Mover para a lixeira").clicked() {
            // O que esta na tela vai junto: salva antes de mover.
            super::code::save_all(ed);
            match files::trash(root, &n.path) {
                Ok(t) => { ed.code.retain(|c| c.path != n.path); ed.code_at = ed.code_at.min(ed.code.len().saturating_sub(1)); v.trashed = Some((n.path.clone(), t, Instant::now())); }
                Err(e) => ed.say(Level::Error, e),
            }
            ui.close();
        }
    });
}

fn open(ed: &mut Ed, n: &Node) {
    if n.name.ends_with(".rhai") { open_code(ed, &n.path); }
    else if let Some(s) = n.path.strip_prefix("scenes/").and_then(|s| s.strip_suffix(".scene.json")) { ed.acts.push(Act::Scene(s.into())); ed.tab = Tab::Scene; }
}
