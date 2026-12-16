//! Janela "Conectar IA": comandos para ligar o Claude Code ou o Codex a este projeto.
use crate::{app::cli, doc::*, theme::*};
use bevy_egui::egui::{self, RichText};
use std::path::Path;

pub fn ai_window(ctx: &egui::Context, ed: &mut Ed) {
    let root = ed.doc.as_ref().unwrap().root.clone();
    let mut open = true;
    egui::Window::new("Conectar IA").open(&mut open).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
        ui.set_width(520.0);
        ui.label("Cole um destes no terminal. Depois peça o que quiser: o que a IA mudar aparece aqui na hora, e ⌘Z desfaz.");
        let q = |p: &Path| format!("'{}'", p.display().to_string().replace('\'', "'\\''"));
        let cmd = format!("{} -p {} mcp", q(&cli()), q(&root));
        for (n, c) in [("Claude Code", format!("claude mcp add forja -- {cmd}")), ("Codex", format!("codex mcp add forja -- {cmd}"))] {
            ui.add_space(8.0);
            ui.horizontal(|ui| { ui.label(RichText::new(n).strong()); if ui.small_button("Copiar").clicked() { ui.ctx().copy_text(c.clone()); } });
            egui::Frame::new().fill(BG).corner_radius(6).inner_margin(8).show(ui, |ui| { ui.set_width(ui.available_width()); ui.add(egui::Label::new(RichText::new(&c).monospace().small()).wrap()); });
        }
    });
    if !open { ed.show_ai = false; }
}
