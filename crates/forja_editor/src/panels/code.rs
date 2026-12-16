//! Aba de codigo: abre, edita e salva os scripts .rhai do projeto.
use crate::doc::*;
use bevy_egui::egui::{self, Color32, RichText};
use forja_core::ops;

pub fn open_code(ed: &mut Ed, f: &str) {
    if let Some(c) = &ed.code && c.path != f && c.text != c.saved { save_code(ed); }
    let root = ed.doc.as_ref().unwrap().root.clone();
    if ed.code.as_ref().is_none_or(|c| c.path != f) {
        match std::fs::read_to_string(root.join(f)) { Ok(t) => ed.code = Some(Code { path: f.into(), saved: t.clone(), error: forja_core::validate::syntax_error(&t), text: t }), Err(e) => { ed.say(Level::Error, e.to_string()); return } }
    }
    ed.tab = Tab::Code;
}
pub fn save_code(ed: &mut Ed) {
    let (Some(c), Some(d)) = (&mut ed.code, &ed.doc) else { return };
    match ops::inside(&d.root, &c.path).and_then(|p| ops::write(&p, &c.text)) { Ok(()) => c.saved = c.text.clone(), Err(e) => ed.say(Level::Error, e) }
}
pub fn code(ui: &mut egui::Ui, ed: &mut Ed) {
    let Some(c) = &mut ed.code else { ed.tab = Tab::Scene; return };
    if let Some(e) = &c.error { egui::Frame::new().fill(Color32::from_rgb(70, 30, 32)).inner_margin(8).show(ui, |ui| { ui.set_width(ui.available_width()); ui.label(RichText::new(e).color(Color32::from_rgb(255, 190, 190))); }); }
    egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
        ui.horizontal_top(|ui| {
            ui.add_space(8.0);
            let n: String = (1..=c.text.lines().count().max(1)).map(|i| format!("{i:>3}\n")).collect();
            ui.add(egui::Label::new(RichText::new(n).monospace().color(Color32::from_rgb(84, 92, 106))).selectable(false));
            let r = ui.add(egui::TextEdit::multiline(&mut c.text).code_editor().frame(egui::Frame::NONE).desired_width(f32::INFINITY).desired_rows(30));
            if r.changed() { c.error = forja_core::validate::syntax_error(&c.text); }
        });
    });
}
