//! Painel de baixo (Brasa 2.0, UI_AUDIT item 6): Console, Problemas e Build em abas planas.
//! Cada linha: icone na cor do tipo, texto claro; so o icone carrega a cor, para o painel nao virar
//! arco-iris e o erro saltar aos olhos.
use crate::{doc::*, ds::{fonts::icons_family, texts::{build as tb, console as tx, problemas as tp}, tokens::{color as c, size, space, text}, widgets::{Tone, empty_state, icon_button, tab}}};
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

/// "data/itens.json, linha 12: mensagem. Conserto: ..." (sem conserto, so a mensagem).
pub fn data_line(i: &forja_core::data::Issue) -> String {
    let fix = if i.fix.is_empty() { String::new() } else { format!(" {} {}", tp::CONSERTO.get(), crate::engine::cli(&i.fix)) };
    format!("{}: {}.{fix}", tp::ARQUIVO_LINHA.get().replace("{arquivo}", &i.file).replace("{linha}", &i.line.to_string()), crate::engine::cli(&i.message).trim_end_matches('.'))
}

pub fn console(ui: &mut egui::Ui, ed: &mut Ed) {
    // Sem projeto aberto (tela inicial) o painel ainda aparece: lista vazia, sem pânico.
    let issues = ed.doc.as_ref().map(|d| d.issues.clone()).unwrap_or_default();
    let dados = ed.doc.as_ref().map(|d| d.data_issues.clone()).unwrap_or_default();
    let errors = issues.iter().filter(|i| i.level == "error").count() + dados.iter().filter(|i| i.level == "error").count();
    ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
    ui.horizontal(|ui| {
        ui.set_height(size::TAB_BAR);
        // Aba Shader (grafo aberto) na frente: as outras ficam apagadas ate um clique nelas.
        let g = super::shader_graph::active(ui.ctx());
        let (log, probs, build) = (!g && !ed.problems && !ed.build.open, !g && ed.problems && !ed.build.open, !g && ed.build.open);
        if tab(ui, Some(ph::TERMINAL_WINDOW), tx::TITULO.get(), None, log).clicked() { ed.problems = false; ed.build.open = false; super::shader_graph::hide(ui.ctx()); }
        if tab(ui, Some(ph::WARNING_CIRCLE), tp::TITULO.get(), Some((issues.len() + dados.len(), if errors > 0 { Tone::Danger } else { Tone::Warning })), probs).clicked() { ed.problems = true; ed.build.open = false; super::shader_graph::hide(ui.ctx()); }
        if tab(ui, Some(ph::HAMMER), tb::TITULO.get(), None, build).clicked() { ed.build.open = true; super::shader_graph::hide(ui.ctx()); }
        super::shader_graph::tab_button(ui);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| if log && !ed.log.is_empty() && ui.add(icon_button(ph::TRASH, tx::LIMPAR.get())).clicked() { ed.log.clear(); });
    });
    // Divisoria de 1 px entre as abas e o conteudo.
    let y = ui.cursor().top();
    ui.painter().hline(ui.max_rect().x_range(), y, egui::Stroke::new(1.0, c::BORDER_SUBTLE));
    if super::shader_graph::active(ui.ctx()) { return super::shader_graph::show(ui, ed); }
    ui.add_space(space::S4);
    if ed.build.open { ui.spacing_mut().item_spacing = egui::vec2(space::S8, space::S6); return super::build::show(ui, ed); }
    // Erro que cita um script vira link para a linha.
    let mut open: Option<(String, usize)> = None;
    egui::ScrollArea::vertical().auto_shrink([false, false]).stick_to_bottom(!ed.problems).show(ui, |ui| {
        if ed.problems {
            if issues.is_empty() && dados.is_empty() { return empty_state(ui, ph::CHECK_CIRCLE, c::SUCCESS, tp::NENHUM.get(), tp::VAZIO_TEXTO.get()); }
            for i in issues {
                // The engine speaks English; the line uses the catalog by `code`, and the engine sentence goes in the tip.
                let (m, fix) = crate::engine::problema(&i);
                let t = format!("{}. {} {}", m.trim_end_matches('.'), tp::CONSERTO.get(), fix);
                let link = super::code::error_link(&i.message);
                let r = line(ui, if i.level == "error" { Level::Error } else { Level::Warn }, &t, link.is_some() || !i.object.is_empty());
                let r = if t.contains(&i.message) { r } else { r.on_hover_text(format!("{}\n{}", i.message, i.fix)) };
                if r.clicked() { if let Some(l) = link { open = Some(l); } else if !i.object.is_empty() { ed.selected = Some(i.object.clone()); } }
            }
            // Dados do jogo (data/*.json): arquivo e linha; o clique abre o arquivo nessa linha.
            for i in dados {
                let t = data_line(&i);
                if line(ui, if i.level == "error" { Level::Error } else { Level::Warn }, &t, true).on_hover_text(tp::ABRIR_DADOS.get()).clicked() { open = Some((i.file.clone(), i.line.max(1))); }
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


#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::Doc;
    use bevy_egui::egui::{Event, PointerButton, RawInput, Rect, pos2, vec2};

    fn copiar(de: &std::path::Path, para: &std::path::Path) {
        std::fs::create_dir_all(para).unwrap();
        for e in std::fs::read_dir(de).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() { copiar(&p, &para.join(e.file_name())); } else { std::fs::copy(&p, para.join(e.file_name())).unwrap(); }
        }
    }

    /// Prova do Caio (test_scenes/data): um "grupo" trocado por um id que nao existe aparece em Problemas com o
    /// arquivo e a linha, e o clique abre data/items.json nessa linha.
    #[test]
    fn erro_nos_dados_aparece_com_arquivo_e_linha() {
        let root = std::env::temp_dir().join(format!("forja-dados-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        copiar(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/data"), &root);
        let itens = root.join("data/items.json");
        let t = std::fs::read_to_string(&itens).unwrap().replacen("\"grupo\": \"medio\"", "\"grupo\": \"medoi\"", 1);
        std::fs::write(&itens, t).unwrap();
        let mut ed = Ed { recent: vec![], doc: Some(Doc::open(&root, None).unwrap()), ..Default::default() };
        for _ in 0..300 {
            ed.doc.as_mut().unwrap().checked();
            if !ed.doc.as_ref().unwrap().data_issues.is_empty() { break; }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let d = ed.doc.as_ref().unwrap();
        assert!(d.issues.iter().all(|i| i.level != "error"), "a cena de teste esta certa: {:?}", d.issues);
        let i = d.data_issues.iter().find(|i| i.message.contains("medoi")).unwrap_or_else(|| panic!("o erro nao apareceu: {:?}", d.data_issues));
        assert_eq!((i.file.as_str(), i.line), ("data/items.json", 3));
        let texto = data_line(i);
        assert!(texto.starts_with("data/items.json, linha 3: "), "{texto}");
        // Robo do egui: aba Problemas, clique na linha do erro dos dados.
        ed.problems = true;
        let antes = d.issues.len();
        // Com as fontes do editor: outro teste (fotos) pode ja ter ligado a familia de icones.
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let quadro = |ed: &mut Ed, ev: Vec<Event>| {
            let input = RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(900.0, 300.0))), events: ev, ..Default::default() };
            ctx.run_ui(input, |ui| console(ui, ed)).textures_delta.clear();
        };
        quadro(&mut ed, vec![]);
        quadro(&mut ed, vec![]);
        let y = size::TAB_BAR + 1.0 + space::S4 + 22.0 * antes as f32 + 11.0;
        let p = pos2(200.0, y);
        quadro(&mut ed, vec![Event::PointerMoved(p)]);
        quadro(&mut ed, vec![Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: true, modifiers: Default::default() }, Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: false, modifiers: Default::default() }]);
        let c = ed.code.iter().find(|c| c.path == "data/items.json").expect("o clique abre o arquivo");
        assert_eq!(c.goto, Some(3));
        assert!(c.error.is_none(), "JSON certo nao mostra erro de script: {:?}", c.error);
        // Foto (FORJA_FOTOS): a aba Problemas com o erro dos dados.
        if let Some(dir) = crate::ds::photo::pasta() {
            let img = crate::ds::photo::foto(900.0, 160.0, 3, |ui| console(ui, &mut ed));
            crate::ds::photo::gravar(&img, &dir.join("problemas-dados.png"));
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn json_e_conferido_como_json() {
        assert!(super::super::code::text_error("data/a.json", "[1, 2]").is_none());
        let e = super::super::code::text_error("data/a.json", "[1,\n 2,,]").unwrap();
        assert!(e.contains("line 2"), "{e}");
        assert!(super::super::code::text_error("images/a.txt", "qualquer coisa {").is_none());
        assert!(super::super::code::text_error("scripts/a.rhai", "fn x( {").is_some());
    }
}
