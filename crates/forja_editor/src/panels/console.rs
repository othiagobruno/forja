//! Painel de baixo (Brasa 2.0, UI_AUDITORIA item 6): Console, Problemas e Build em abas planas.
//! Cada linha: icone na cor do tipo, texto claro; so o icone carrega a cor, para o painel nao virar
//! arco-iris e o erro saltar aos olhos.
use crate::{doc::*, ds::{fonts::icons_family, textos::{build as tb, console as tx, problemas as tp}, tokens::{color as c, size, space, text}, widgets::{Tone, empty_state, icon_button, tab}}};
use bevy_egui::egui::{self, Align, Color32, FontId, Layout};
use egui_phosphor::regular as ph;

/// Cor de cada tipo de mensagem (icone e texto fora do console, como o erro da tela inicial).
pub fn tint(l: Level) -> Color32 { match l { Level::Info => c::TEXT_PRIMARY, Level::Ai => c::AI, Level::Ok => c::SUCCESS, Level::Warn => c::WARNING, Level::Error => c::DANGER } }
/// Icone e cor do icone de cada tipo.
fn mark(l: Level) -> (&'static str, Color32) {
    match l { Level::Info => (ph::INFO, c::ICON), Level::Ai => (ph::SPARKLE, c::AI), Level::Ok => (ph::CHECK_CIRCLE, c::SUCCESS), Level::Warn => (ph::WARNING, c::WARNING), Level::Error => (ph::X_CIRCLE, c::DANGER) }
}

/// Uma linha de 22 px: icone de 14 e o texto. `link` sublinha so com o mouse em cima.
fn line(ui: &mut egui::Ui, l: Level, msg: &str, link: bool) -> egui::Response {
    let (glyph, col) = mark(l);
    let w = ui.available_width();
    let (rect, r) = ui.allocate_exact_size(egui::vec2(w, 22.0), if link { egui::Sense::click() } else { egui::Sense::hover() });
    if !ui.is_rect_visible(rect) { return r; }
    let p = ui.painter_at(rect);
    if r.hovered() { p.rect_filled(rect, 0, c::BG_HOVER); }
    let y = rect.center().y;
    p.text(egui::pos2(rect.left() + space::S8 + 7.0, y), egui::Align2::CENTER_CENTER, glyph, FontId::new(size::ICON, icons_family()), col);
    let mut job = egui::text::LayoutJob::simple_singleline(msg.into(), FontId::proportional(text::BODY), c::TEXT_PRIMARY);
    job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width() - 40.0);
    if link && r.hovered() { job.sections[0].format.underline = egui::Stroke::new(1.0, c::TEXT_PRIMARY); }
    let g = ui.ctx().fonts_mut(|f| f.layout_job(job));
    p.galley(egui::pos2(rect.left() + space::S8 + 22.0, y - g.size().y / 2.0), g, c::TEXT_PRIMARY);
    if link { r.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("Abrir o script nesta linha") } else { r }
}

pub fn console(ui: &mut egui::Ui, ed: &mut Ed) {
    // Sem projeto aberto (tela inicial) o painel ainda aparece: lista vazia, sem pânico.
    let issues = ed.doc.as_ref().map(|d| d.issues.clone()).unwrap_or_default();
    let errors = issues.iter().filter(|i| i.level == "error").count();
    ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
    ui.horizontal(|ui| {
        ui.set_height(size::TAB_BAR);
        let (log, probs, build) = (!ed.problems && !ed.build.open, ed.problems && !ed.build.open, ed.build.open);
        if tab(ui, Some(ph::TERMINAL_WINDOW), tx::TITULO.get(), None, log).clicked() { ed.problems = false; ed.build.open = false; }
        if tab(ui, Some(ph::WARNING_CIRCLE), tp::TITULO.get(), Some((issues.len(), if errors > 0 { Tone::Danger } else { Tone::Warning })), probs).clicked() { ed.problems = true; ed.build.open = false; }
        if tab(ui, Some(ph::HAMMER), tb::TITULO.get(), None, build).clicked() { ed.build.open = true; }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| if log && !ed.log.is_empty() && ui.add(icon_button(ph::TRASH, tx::LIMPAR.get())).clicked() { ed.log.clear(); });
    });
    // Divisoria de 1 px entre as abas e o conteudo.
    let y = ui.cursor().top();
    ui.painter().hline(ui.max_rect().x_range(), y, egui::Stroke::new(1.0, c::BORDER_SUBTLE));
    ui.add_space(space::S4);
    if ed.build.open { ui.spacing_mut().item_spacing = egui::vec2(space::S8, space::S6); return super::build::show(ui, ed); }
    // Erro que cita um script vira link para a linha.
    let mut open: Option<(String, usize)> = None;
    egui::ScrollArea::vertical().auto_shrink([false, false]).stick_to_bottom(!ed.problems).show(ui, |ui| {
        if ed.problems {
            if issues.is_empty() { return empty_state(ui, ph::CHECK_CIRCLE, c::SUCCESS, tp::NENHUM.get(), tp::VAZIO_TEXTO.get()); }
            for i in issues {
                let t = format!("{}{}. Conserto: {}", if i.object.is_empty() { String::new() } else { format!("{}: ", i.object) }, i.message, i.fix);
                let link = super::code::error_link(&i.message);
                let r = line(ui, if i.level == "error" { Level::Error } else { Level::Warn }, &t, link.is_some() || !i.object.is_empty());
                if r.clicked() { if let Some(l) = link { open = Some(l); } else if !i.object.is_empty() { ed.selected = Some(i.object.clone()); } }
            }
        } else {
            if ed.log.is_empty() { return empty_state(ui, ph::TERMINAL_WINDOW, c::ICON, tx::VAZIO_TITULO.get(), tx::VAZIO_TEXTO.get()); }
            for (l, m) in &ed.log {
                let link = super::code::error_link(m);
                if line(ui, *l, m, link.is_some()).clicked() && let Some(k) = link { open = Some(k); }
            }
        }
    });
    if let Some((path, line)) = open { super::code::open_at(ed, &path, line); }
}

