//! Barra de cima (projeto, cena, desfazer, jogar, gerar app) e a fileira de abas da area central.
use super::{code::save_code, viewport};
use super::build;
use crate::{app::pick, doc::*, ds::icons::{self, icon}, theme::*};
use bevy_egui::egui::{self, Align, Color32, Layout, RichText};

pub fn toolbar(ui: &mut egui::Ui, ed: &mut Ed) {
    let d = ed.doc.as_ref().unwrap();
    let (name, scene, scenes) = (d.project.name.clone(), d.name.clone(), d.scenes.clone());
    let full = ui.max_rect();
    ui.horizontal_centered(|ui| {
        ui.menu_button(RichText::new(name.as_str()).strong(), |ui| {
            if ui.button(crate::ds::textos::proj::TITULO).clicked() { super::project::open(ed); }
            if ui.button("Abrir outro projeto…").clicked() { pick(ed, false); }
            if ui.button("Tela inicial").clicked() { ed.commit(true); ed.acts.push(Act::Stop); ed.doc = None; }
        });
        if ed.doc.is_none() { return; }
        egui::ComboBox::from_id_salt("cena").selected_text(format!("Cena: {scene}")).show_ui(ui, |ui| {
            for s in scenes { if ui.selectable_label(s == scene, &s).clicked() && s != scene { ed.acts.push(Act::Scene(s)); } }
        });
        let (u, r) = ed.can();
        let edit = ed.mode == Mode::Edit;
        if ui.add_enabled(u && edit, egui::Button::new(icon(icons::UNDO))).on_hover_text("Desfazer (⌘Z). Também desfaz o que a IA mudou").clicked() { ed.step(true); }
        if ui.add_enabled(r && edit, egui::Button::new(icon(icons::REDO))).on_hover_text("Refazer (⇧⌘Z)").clicked() { ed.step(false); }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button((icon(icons::AI).color(ACCENT), RichText::new("Conectar IA").color(ACCENT))).clicked() { ed.show_ai = !ed.show_ai; }
            let busy = build::status(ed);
            ui.add_enabled_ui(busy.is_none(), |ui| ui.menu_button("Gerar app", |ui| {
                for (i, (_, name)) in build::TARGETS.iter().enumerate() { if ui.button(*name).clicked() { build::start(ed, i); } }
            }));
            if let Some((label, p)) = busy {
                ui.spinner();
                if ui.add(egui::Label::new(RichText::new(format!("{label} {:.0}%", p * 100.0)).color(DIM)).sense(egui::Sense::click())).on_hover_text("Ver no painel Build").clicked() { ed.build.open = true; }
            }
        });
    });
    if ed.doc.is_none() { return; }
    // Jogar fica no meio da janela, sempre no mesmo lugar.
    let c = egui::Rect::from_center_size(full.center(), egui::vec2(190.0, 32.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(c).layout(Layout::left_to_right(Align::Center)), |ui| {
        if ed.mode == Mode::Edit {
            ui.add_space(45.0);
            if ui.add(egui::Button::new((icon(icons::PLAY).color(Color32::BLACK), RichText::new("Jogar").strong().color(Color32::BLACK))).fill(GREEN).min_size(egui::vec2(100.0, 30.0))).on_hover_text("⌘P").clicked() { ed.acts.push(Act::Play); }
        } else {
            if ui.add(egui::Button::new(if ed.mode == Mode::Paused { (icon(icons::PLAY), "Continuar") } else { (icon(icons::PAUSE), "Pausar") }).min_size(egui::vec2(90.0, 30.0))).clicked() { ed.acts.push(Act::Pause); }
            if ui.add(egui::Button::new((icon(icons::STOP).color(Color32::WHITE), RichText::new("Parar").strong().color(Color32::WHITE))).fill(Color32::from_rgb(190, 60, 60)).min_size(egui::vec2(90.0, 30.0))).on_hover_text("⌘P").clicked() { ed.acts.push(Act::Stop); }
        }
    });
}

pub fn tabs(ui: &mut egui::Ui, ed: &mut Ed) {
    for (t, n) in [(Tab::Scene, "Cena"), (Tab::Game, "Jogo")] { if ui.selectable_label(ed.tab == t, n).clicked() { ed.tab = t; } }
    super::code::tab_strip(ui, ed);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| match ed.tab {
        Tab::Scene => for (t, n, k) in [(Tool::Scale, "Escala", "R"), (Tool::Rotate, "Girar", "E"), (Tool::Move, "Mover", "W")] { if ui.selectable_label(ed.tool == t, n).on_hover_text(k).clicked() { ed.tool = t; } },
        Tab::Game => {
            egui::ComboBox::from_id_salt("aparelho").selected_text(viewport::DEVICES[ed.device].0).show_ui(ui, |ui| for (i, d) in viewport::DEVICES.iter().enumerate() { ui.selectable_value(&mut ed.device, i, d.0); });
            if ui.button(icon(icons::ROTATE_SCREEN)).on_hover_text("Girar a tela").clicked() { ed.landscape = !ed.landscape; }
        }
        Tab::Code => if ui.button("Salvar").on_hover_text("⌘S").clicked() { save_code(ed); },
    });
}
