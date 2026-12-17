//! Tela inicial: criar um jogo novo ou abrir um projeto.
use super::console::tint;
use crate::{app::{pick, plain}, doc::*, ds::tokens::text, theme::*};
use bevy_egui::egui::{self, Align, Layout, RichText};
use forja_core::ops;

/// Pasta com a casa do usuario trocada por "~", como no Finder.
fn short_path(p: &std::path::Path) -> String {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    match home.as_deref().and_then(|h| p.strip_prefix(h).ok()) {
        Some(rest) => format!("~/{}", rest.display()),
        None => p.display().to_string(),
    }
}

pub fn welcome(ui: &mut egui::Ui, ed: &mut Ed) {
    egui::CentralPanel::default().frame(egui::Frame::new().fill(BG)).show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() * 0.16).max(20.0));
            ui.label(RichText::new("Forja").size(44.0).strong().color(ACCENT));
            ui.label(RichText::new("Crie jogos de celular junto com a sua IA").size(15.0).color(DIM));
            ui.add_space(28.0);
            egui::Frame::new().fill(PANEL).corner_radius(14).inner_margin(22).show(ui, |ui| {
                ui.set_width(420.0);
                ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                    ui.label(RichText::new("Novo jogo").strong());
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut ed.new_name).desired_width(270.0).margin(egui::Margin::symmetric(8, 6)));
                        if ui.add_enabled(!plain(&ed.new_name).is_empty(), egui::Button::new(RichText::new("Criar…").strong().color(crate::ds::tokens::color::ON_ACCENT)).fill(ACCENT)).clicked() { pick(ed, true); }
                    });
                    ui.add_space(12.0);
                    if ui.button("Abrir um projeto…").clicked() { pick(ed, false); }
                    if !ed.recent.is_empty() {
                        ui.add_space(14.0);
                        ui.label(RichText::new("Recentes").strong());
                        for p in ed.recent.clone() {
                            let n = ops::load_project(&p).map(|x| x.name).unwrap_or_default();
                            // Nome e, embaixo, a pasta: duas copias do mesmo jogo ficam distinguiveis.
                            let mut job = egui::text::LayoutJob::default();
                            job.append(&format!("{n}\n"), 0.0, egui::TextFormat { font_id: egui::FontId::proportional(text::BODY), color: TEXT, ..Default::default() });
                            job.append(&short_path(&p), 0.0, egui::TextFormat { font_id: egui::FontId::proportional(text::SMALL), color: DIM, ..Default::default() });
                            if ui.add(egui::Button::new(job).frame(false)).on_hover_text(p.display().to_string()).clicked() { ed.acts.push(Act::Open(p)); }
                        }
                    }
                });
            });
            for (l, m) in ed.log.iter().rev().filter(|l| l.0 == Level::Error).take(1) { ui.add_space(12.0); ui.label(RichText::new(m).color(tint(*l))); }
        });
    });
}
