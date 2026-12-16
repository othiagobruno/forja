//! Painel de baixo: atividade do editor, da IA e do jogo, e a lista de problemas da cena.
use crate::{doc::*, theme::*};
use bevy_egui::egui::{self, Align, Color32, Layout, RichText};

pub fn tint(l: Level) -> Color32 { match l { Level::Info => TEXT, Level::Ai => BLUE, Level::Ok => GREEN, Level::Warn => YELLOW, Level::Error => RED } }
pub fn console(ui: &mut egui::Ui, ed: &mut Ed) {
    let issues = ed.doc.as_ref().unwrap().issues.clone();
    ui.horizontal(|ui| {
        if ui.selectable_label(!ed.problems && !ed.build.open, "Atividade").clicked() { ed.problems = false; ed.build.open = false; }
        let n = issues.len();
        if ui.selectable_label(ed.problems && !ed.build.open, RichText::new(format!("Problemas ({n})")).color(if issues.iter().any(|i| i.level == "error") { RED } else if n > 0 { YELLOW } else { TEXT })).clicked() { ed.problems = true; ed.build.open = false; }
        if ui.selectable_label(ed.build.open, crate::ds::textos::build::TITULO).clicked() { ed.build.open = true; }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| if !ed.problems && !ed.build.open && ui.small_button("Limpar").clicked() { ed.log.clear(); });
    });
    if ed.build.open { return super::build::show(ui, ed); }
    egui::ScrollArea::vertical().auto_shrink([false, false]).stick_to_bottom(!ed.problems).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        if ed.problems {
            if issues.is_empty() { ui.label(RichText::new("Nenhum problema nesta cena").color(GREEN)); }
            for i in issues {
                let t = format!("{}{}. Conserto: {}", if i.object.is_empty() { String::new() } else { format!("{}: ", i.object) }, i.message, i.fix);
                if ui.add(egui::Label::new(RichText::new(t).color(if i.level == "error" { RED } else { YELLOW })).sense(egui::Sense::click())).clicked() && !i.object.is_empty() { ed.selected = Some(i.object.clone()); }
            }
        } else { for (l, m) in &ed.log { ui.label(RichText::new(m).color(tint(*l))); } }
    });
}
