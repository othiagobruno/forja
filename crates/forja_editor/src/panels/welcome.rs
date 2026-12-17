//! Tela inicial (Brasa 2.0, UX_FLUXOS §2, UI_AUDITORIA item 1). O editor sempre abre aqui.
//! Marca no topo, tres cartoes de acao (Novo jogo, Abrir projeto, Conectar IA) e os recentes em lista:
//! nome, pasta encurtada e quando foi aberto. "Novo jogo" pede o nome num dialogo pequeno.
//! Tudo parado: nada anima nem pede redesenho (docs/LEVE.md).
use super::console::tint;
use crate::{app::{pick, plain}, doc::*, ds::{fields::{TextField, section}, fonts::{icons_family, semibold}, textos::{app as marca, comum, inicio as tx, plural, preencher, tempo}, tokens::{color as c, radius, size, space, text}, widgets::{Button, Variant, kbd}}};
use bevy_egui::egui::{self, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Vec2};
use egui_phosphor::regular as ph;
use forja_core::ops;

/// Pasta com a casa do usuario trocada por "~" e o meio cortado quando e comprida: `~/…/projects/ilha`.
fn short_path(p: &std::path::Path) -> String {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    let s = match home.as_deref().and_then(|h| p.strip_prefix(h).ok()) {
        Some(rest) => format!("~/{}", rest.display()),
        None => p.display().to_string(),
    };
    let parts: Vec<&str> = s.split('/').collect();
    if s.chars().count() <= 44 || parts.len() <= 4 { s } else { format!("{}/…/{}", parts[0], parts[parts.len() - 2..].join("/")) }
}

/// "há 2 horas", "ontem", "há 5 dias".
fn ago(secs: u64) -> String {
    let (m, h, d) = (secs / 60, secs / 3600, secs / 86_400);
    let n = |um, varios, n: u64| preencher(plural(n as usize, um, varios), &[("n", &n)]);
    if m < 1 { tempo::AGORA.into() } else if h < 1 { n(tempo::MINUTOS_UM, tempo::MINUTOS_VARIOS, m) } else if d < 1 { n(tempo::HORAS_UM, tempo::HORAS_VARIOS, h) } else if d == 1 { tempo::ONTEM.into() } else { n(tempo::DIAS_VARIOS, tempo::DIAS_VARIOS, d) }
}

/// Icone do Forja (a bigorna do Dock) em 160 px, decodificado uma vez so.
fn logo(ctx: &egui::Context) -> egui::TextureHandle {
    let id = egui::Id::new("forja_logo");
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) { return t; }
    let img = image::load_from_memory_with_format(crate::icon::ICON, image::ImageFormat::Png).map(|i| i.thumbnail(160, 160).to_rgba8()).ok();
    let color = img.map_or_else(|| egui::ColorImage::filled([1, 1], Color32::TRANSPARENT), |i| egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i.as_raw()));
    let t = ctx.load_texture("forja_logo", color, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}

/// Luz suave atras da marca, so em cinza: o azul fica para as acoes.
fn glow(p: &egui::Painter, center: egui::Pos2, r: f32) {
    let mut m = egui::Mesh::default();
    let mid = c::BG_ELEVATED.gamma_multiply(0.9);
    m.colored_vertex(center, mid);
    let n = 64u32;
    for i in 0..=n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        m.colored_vertex(center + Vec2::new(a.cos() * r * 1.6, a.sin() * r), Color32::TRANSPARENT);
        if i > 0 { m.add_triangle(0, i, i + 1); }
    }
    p.add(m);
}

/// Cartao de acao: icone num quadrado, titulo e uma linha. `lead` = acao principal (icone no azul).
fn card(ui: &mut egui::Ui, w: f32, glyph: &str, ink: Color32, back: Color32, title: &str, line: &str, keys: Option<&str>) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(Vec2::new(w, 124.0), Sense::click());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, title));
    let p = ui.painter().clone();
    let hot = r.hovered() || r.has_focus();
    p.rect(rect, CornerRadius::same(radius::LG), if hot { c::BG_PANEL.blend(c::BG_HOVER) } else { c::BG_PANEL }, Stroke::new(1.0, if r.has_focus() { c::FOCUS_RING } else if hot { c::BORDER_INPUT } else { c::BORDER_SUBTLE }), StrokeKind::Inside);
    let pad = space::S16;
    let ic = Rect::from_min_size(rect.min + Vec2::splat(pad), Vec2::splat(32.0));
    p.rect_filled(ic, CornerRadius::same(radius::MD), back);
    p.text(ic.center(), Align2::CENTER_CENTER, glyph, FontId::new(18.0, icons_family()), ink);
    if let Some(k) = keys { let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(egui::pos2(rect.right() - pad - 40.0, rect.top() + pad + 6.0), egui::pos2(rect.right() - pad, rect.top() + pad + 26.0))).layout(egui::Layout::right_to_left(egui::Align::Min))); kbd(&mut child, k); }
    p.text(egui::pos2(rect.left() + pad, ic.bottom() + space::S12), Align2::LEFT_TOP, title, semibold(text::TITLE), c::TEXT_PRIMARY);
    let g = ui.painter().layout(line.into(), FontId::proportional(text::SMALL), c::TEXT_MUTED, w - pad * 2.0);
    p.galley(egui::pos2(rect.left() + pad, ic.bottom() + space::S12 + 22.0), g, c::TEXT_MUTED);
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Linha de um projeto recente: inicial do nome, nome, pasta e quando abriu; × tira da lista.
fn recent(ui: &mut egui::Ui, w: f32, name: &str, path: &std::path::Path, when: Option<String>, last: bool) -> (egui::Response, bool) {
    let (rect, r) = ui.allocate_exact_size(Vec2::new(w, 56.0), Sense::click());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let x_rect = Rect::from_center_size(egui::pos2(rect.right() - space::S16 - 10.0, rect.center().y), Vec2::splat(24.0));
    let x = ui.interact(x_rect, r.id.with("tirar"), Sense::click()).on_hover_text(tx::RECENTE_REMOVER);
    let hot = r.hovered() || x.hovered() || r.has_focus();
    let p = ui.painter();
    if hot { p.rect_filled(rect.shrink(2.0), CornerRadius::same(radius::MD), c::BG_HOVER); }
    if r.has_focus() { p.rect_stroke(rect.shrink(2.0), CornerRadius::same(radius::MD), Stroke::new(size::FOCUS_WIDTH, c::FOCUS_RING), StrokeKind::Inside); }
    if !last { p.hline(rect.x_range().shrink(space::S16), rect.bottom(), Stroke::new(1.0, c::BORDER_SUBTLE)); }
    let av = Rect::from_center_size(egui::pos2(rect.left() + space::S16 + 18.0, rect.center().y), Vec2::splat(36.0));
    p.rect_filled(av, CornerRadius::same(radius::MD), c::BG_CONTROL);
    let initial: String = name.chars().next().map(|ch| ch.to_uppercase().collect()).unwrap_or_default();
    p.text(av.center(), Align2::CENTER_CENTER, initial, semibold(text::TITLE), c::TEXT_SECONDARY);
    let tx0 = av.right() + space::S12;
    p.text(egui::pos2(tx0, rect.center().y - 1.0), Align2::LEFT_BOTTOM, name, semibold(text::BODY), c::TEXT_PRIMARY);
    p.text(egui::pos2(tx0, rect.center().y + 2.0), Align2::LEFT_TOP, short_path(&path.canonicalize().unwrap_or_else(|_| path.into())), FontId::proportional(text::SMALL), c::TEXT_MUTED);
    if hot {
        p.text(x_rect.center(), Align2::CENTER_CENTER, ph::X, FontId::new(12.0, icons_family()), if x.hovered() { c::TEXT_PRIMARY } else { c::TEXT_MUTED });
        if x.hovered() { p.rect_filled(x_rect, CornerRadius::same(radius::XS), c::BG_ACTIVE); }
    }
    if let Some(wh) = when { p.text(egui::pos2(x_rect.left() - space::S12, rect.center().y), Align2::RIGHT_CENTER, wh, FontId::proportional(text::SMALL), c::TEXT_MUTED); }
    let r = r.on_hover_text(path.display().to_string()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let gone = x.clicked();
    (r, gone)
}

const ASK: &str = "forja_novo_jogo";

pub fn welcome(ui: &mut egui::Ui, ed: &mut Ed) {
    let ctx = ui.ctx().clone();
    let asking = ctx.data(|d| d.get_temp::<bool>(egui::Id::new(ASK))).unwrap_or(false);
    let set_ask = |on: bool| ctx.data_mut(|d| d.insert_temp(egui::Id::new(ASK), on));
    if !asking {
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::N)) { set_ask(true); }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::O)) { pick(ed, false); }
    }
    egui::CentralPanel::default().frame(egui::Frame::new().fill(c::BG_APP)).show(ui, |ui| {
        let full = ui.max_rect();
        let col = (full.width() - space::S32 * 2.0).clamp(320.0, 760.0);
        let gap = space::S12;
        let card_w = (col - gap * 2.0) / 3.0;
        let recents: Vec<_> = ed.recent.iter().take(8).cloned().collect();
        let list_h = if recents.is_empty() { 88.0 } else { recents.len() as f32 * 56.0 + 8.0 };
        let total = 96.0 + 40.0 + 28.0 + 32.0 + 124.0 + 40.0 + 24.0 + list_h;
        let top = ((full.height() - total) * 0.42).max(space::S32);
        let x0 = full.center().x - col / 2.0;
        let mut y = full.top() + top;
        let p = ui.painter().clone();
        // Marca
        let logo_c = egui::pos2(full.center().x, y + 48.0);
        glow(&p, logo_c, 260.0);
        egui::Image::new((logo(&ctx).id(), Vec2::splat(96.0))).paint_at(ui, Rect::from_center_size(logo_c, Vec2::splat(96.0)));
        y += 96.0 + space::S12;
        p.text(egui::pos2(full.center().x, y), Align2::CENTER_TOP, marca::NOME, semibold(30.0), c::TEXT_PRIMARY);
        y += 40.0;
        p.text(egui::pos2(full.center().x, y), Align2::CENTER_TOP, marca::SLOGAN, FontId::proportional(text::TITLE), c::TEXT_SECONDARY);
        y += 28.0 + space::S32;
        // Cartoes
        let mut row = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(egui::pos2(x0, y), Vec2::new(col, 124.0))).layout(egui::Layout::left_to_right(egui::Align::Min)));
        row.spacing_mut().item_spacing.x = gap;
        if card(&mut row, card_w, ph::PLUS, c::ON_ACCENT, c::ACCENT, tx::CARTAO_NOVO_TITULO, tx::CARTAO_NOVO_TEXTO, Some("⌘N")).clicked() { set_ask(true); }
        if card(&mut row, card_w, ph::FOLDER_OPEN, c::TEXT_PRIMARY, c::BG_CONTROL, tx::CARTAO_ABRIR_TITULO, tx::CARTAO_ABRIR_TEXTO, Some("⌘O")).clicked() { pick(ed, false); }
        if card(&mut row, card_w, ph::SPARKLE, c::AI, c::BG_PANEL.lerp_to_gamma(c::AI, 0.18), tx::CARTAO_IA_TITULO, tx::CARTAO_IA_TEXTO, None).clicked() {
            // A conexao da IA e por projeto: abre o ultimo com o painel da IA; sem nenhum, comeca um novo.
            ed.show_ai = true;
            match recents.first() { Some(p) => ed.acts.push(Act::Open(p.clone())), None => { set_ask(true); } }
        }
        y += 124.0;
        // Erro do ultimo pedido (pasta sem projeto, falha ao criar)
        if let Some((l, m)) = ed.log.iter().rev().find(|l| l.0 == Level::Error) {
            p.text(egui::pos2(x0, y + space::S12), Align2::LEFT_TOP, format!("{}  {m}", ph::WARNING_CIRCLE), FontId::proportional(text::SMALL), tint(*l));
        }
        y += 40.0;
        // Recentes
        let mut head = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(egui::pos2(x0 + 2.0, y), Vec2::new(col, 20.0))));
        section(&mut head, tx::RECENTES);
        y += 24.0;
        let box_r = Rect::from_min_size(egui::pos2(x0, y), Vec2::new(col, list_h));
        p.rect(box_r, CornerRadius::same(radius::LG), c::BG_SIDEBAR, Stroke::new(1.0, c::BORDER_SUBTLE), StrokeKind::Inside);
        let mut list = ui.new_child(egui::UiBuilder::new().max_rect(box_r.shrink2(Vec2::new(0.0, 4.0))).layout(egui::Layout::top_down(egui::Align::Min)));
        list.spacing_mut().item_spacing.y = 0.0;
        if recents.is_empty() {
            list.add_space(space::S20);
            list.vertical_centered(|ui| {
                ui.label(RichText::new(tx::VAZIO_TITULO).font(semibold(text::BODY)).color(c::TEXT_PRIMARY));
                ui.label(RichText::new(tx::VAZIO_TEXTO).size(text::SMALL).color(c::TEXT_MUTED));
            });
        }
        let times = opened_at();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let n = recents.len();
        for (i, path) in recents.into_iter().enumerate() {
            let name = ops::load_project(&path).map(|x| x.name).unwrap_or_default();
            let when = times.get(&path).map(|t| ago(now.saturating_sub(*t)));
            let (r, gone) = recent(&mut list, col, &name, &path, when, i + 1 == n);
            if gone { ed.forget(&path); } else if r.clicked() { ed.acts.push(Act::Open(path)); }
        }
    });
    if asking { new_game(&ctx, ed); }
}

/// Dialogo "Novo jogo": nome, previa da pasta e do pacote, Cancelar e Criar jogo…
fn new_game(ctx: &egui::Context, ed: &mut Ed) {
    let frame = egui::Frame::new().fill(c::BG_ELEVATED).corner_radius(radius::LG).inner_margin(space::S20).stroke(Stroke::new(1.0, c::BORDER_DEFAULT));
    let m = egui::Modal::new(egui::Id::new("forja_novo_jogo_dialogo")).frame(frame).backdrop_color(Color32::from_black_alpha(140)).show(ctx, |ui| {
        ui.set_width(400.0);
        ui.spacing_mut().item_spacing.y = space::S8;
        ui.label(RichText::new(tx::NOVO_TITULO).font(semibold(text::TITLE)).color(c::TEXT_PRIMARY));
        ui.add_space(space::S4);
        let r = ui.add(TextField::new(&mut ed.new_name).hint(tx::NOVO_NOME_PLACEHOLDER));
        if ui.memory(|mm| mm.focused().is_none()) { r.request_focus(); }
        let slug = plain(&ed.new_name);
        let ok = !slug.is_empty();
        let (msg, col) = if ok { (preencher(tx::NOVO_PREVIA, &[("pasta", &slug), ("id", &format!("com.estudio.{slug}"))]), c::TEXT_MUTED) } else { (tx::NOVO_NOME_INVALIDO.to_string(), c::WARNING) };
        ui.label(RichText::new(msg).size(text::SMALL).color(col));
        ui.add_space(space::S8);
        let mut go = ok && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let mut close = false;
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            go |= ui.add(Button::primary(tx::CRIAR).enabled(ok)).clicked();
            close |= ui.add(Button::new(comum::CANCELAR).variant(Variant::Ghost)).clicked();
        });
        (go, close)
    });
    let (go, close) = m.inner;
    if go { pick(ed, true); }
    if go || close || m.should_close() { ctx.data_mut(|d| d.insert_temp(egui::Id::new(ASK), false)); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tempo_e_pasta() {
        assert_eq!(ago(10), "agora há pouco");
        assert_eq!(ago(60), "há 1 minuto");
        assert_eq!(ago(7_200), "há 2 horas");
        assert_eq!(ago(90_000), "ontem");
        assert_eq!(ago(5 * 86_400), "há 5 dias");
        let home = std::env::var("HOME").unwrap();
        assert_eq!(short_path(std::path::Path::new(&format!("{home}/Jogos/carro"))), "~/Jogos/carro");
        assert_eq!(short_path(std::path::Path::new(&format!("{home}/Desktop/projetos/forja/crates/forja_editor/projects/ilha"))), "~/…/projects/ilha");
    }
}
