//! Tela inicial (Brasa 2.0, UX_FLUXOS §2). O editor sempre abre aqui (pedido do usuario).
//! Marca com luz azul e bancada pontilhada, tres cartoes de acao (Novo jogo, Abrir projeto, Conectar IA),
//! recentes com o icone de cada jogo, e o dialogo "Novo jogo" com nome e id do pacote.
//! Tudo parado: nada anima nem pede redesenho (docs/LEVE.md).
use super::console::tint;
use crate::{app::{pick, plain}, doc::*, ds::{fields::{TextField, section}, fonts::{icons_family, semibold}, paint, textos::{app as marca, comum, erro, inicio as tx, plural, preencher, proj, tempo}, tokens::{color as c, radius, size, space, text}, widgets::{Button, Variant, kbd}}};
use bevy_egui::egui::{self, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Vec2, pos2, vec2};
use egui_phosphor::regular as ph;
use forja_core::ops;
use std::path::{Path, PathBuf};

/// Cor a partir de #rrggbb (so para os degrades desta tela).
const fn hx(v: u32) -> Color32 { Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8) }

/// Pasta com a casa do usuario trocada por "~" e o meio cortado quando e comprida: `~/…/projects/ilha`.
fn short_path(p: &Path) -> String {
    let home = std::env::var_os("HOME").map(PathBuf::from);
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

/// PNG decodificado uma vez e guardado como textura pequena (icone do Forja e dos jogos).
fn texture(ctx: &egui::Context, key: &str, bytes: impl FnOnce() -> Option<Vec<u8>>, px: u32) -> Option<egui::TextureHandle> {
    let id = egui::Id::new(("forja_inicio_img", key));
    if let Some(t) = ctx.data(|d| d.get_temp::<Option<egui::TextureHandle>>(id)) { return t; }
    let t = bytes().and_then(|b| image::load_from_memory_with_format(&b, image::ImageFormat::Png).ok()).map(|i| {
        let i = i.thumbnail(px, px).to_rgba8();
        ctx.load_texture(key, egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i.as_raw()), egui::TextureOptions::LINEAR)
    });
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}

/// Cor do quadradinho de cada jogo sem icone: sempre a mesma para o mesmo nome, em tons sóbrios.
fn hue(name: &str) -> (Color32, Color32) {
    const P: [(u32, u32); 6] = [(0x3B6FE0, 0x2449A8), (0x7C5CE0, 0x4E35A8), (0x2E9E8A, 0x1D6B5E), (0xD9773A, 0x9C4F20), (0xC2457A, 0x86294F), (0x4F8A3C, 0x335E26)];
    let k = name.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) as usize % P.len();
    (hx(P[k].0), hx(P[k].1))
}

/// Cartao de acao: icone num azulejo com degrade, titulo, uma linha e o atalho.
#[allow(clippy::too_many_arguments)]
fn card(ui: &mut egui::Ui, w: f32, h: f32, glyph: &str, ink: Color32, tile: (Color32, Color32), title: &str, line: &str, keys: Option<&str>, lead: bool) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, title));
    let p = ui.painter().clone();
    let hot = r.hovered() || r.has_focus();
    paint::shadow(&p, rect, radius::LG, if hot { 10 } else { 6 }, if hot { 28 } else { 18 }, if hot { 110 } else { 70 });
    paint::gradient(&p, rect, radius::LG as f32, if hot { hx(0x23252B) } else { hx(0x1D1F24) }, hx(0x17181C));
    let edge = if r.has_focus() { c::FOCUS_RING } else if hot && lead { c::ACCENT } else if hot { c::BORDER_INPUT } else { c::BORDER_SUBTLE };
    p.rect_stroke(rect, CornerRadius::same(radius::LG), Stroke::new(1.0, edge), StrokeKind::Inside);
    // Brilho fino no topo, como vidro.
    p.hline(rect.x_range().shrink(radius::LG as f32), rect.top() + 1.0, Stroke::new(1.0, Color32::from_white_alpha(10)));
    let pad = 18.0;
    let ic = Rect::from_min_size(rect.min + Vec2::splat(pad), Vec2::splat(40.0));
    paint::shadow(&p, ic, radius::MD, 3, 10, 90);
    paint::gradient(&p, ic, radius::MD as f32, tile.0, tile.1);
    p.hline(ic.x_range().shrink(6.0), ic.top() + 1.0, Stroke::new(1.0, Color32::from_white_alpha(40)));
    p.text(ic.center(), Align2::CENTER_CENTER, glyph, FontId::new(20.0, icons_family()), ink);
    if let Some(k) = keys {
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(rect.right() - pad - 60.0, rect.top() + pad + 10.0), pos2(rect.right() - pad, rect.top() + pad + 30.0))).layout(egui::Layout::right_to_left(egui::Align::Min)));
        kbd(&mut child, k);
    }
    let ty = ic.bottom() + 14.0;
    p.text(pos2(rect.left() + pad, ty), Align2::LEFT_TOP, title, semibold(text::TITLE), c::TEXT_PRIMARY);
    let g = p.layout(line.into(), FontId::proportional(text::SMALL + 0.5), c::TEXT_MUTED, w - pad * 2.0 - 20.0);
    p.galley(pos2(rect.left() + pad, ty + 24.0), g, c::TEXT_MUTED);
    p.text(pos2(rect.right() - pad, rect.bottom() - pad), Align2::RIGHT_BOTTOM, ph::ARROW_RIGHT, FontId::new(14.0, icons_family()), if hot { if lead { c::ACCENT_TEXT } else { c::TEXT_PRIMARY } } else { c::TEXT_DISABLED });
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Linha de um projeto recente: icone do jogo (ou inicial colorida), nome, pasta e quando abriu.
fn recent(ui: &mut egui::Ui, w: f32, name: &str, path: &Path, icon: Option<egui::TextureHandle>, when: Option<String>, last: bool) -> (egui::Response, bool) {
    let (rect, r) = ui.allocate_exact_size(vec2(w, 60.0), Sense::click());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let x_rect = Rect::from_center_size(pos2(rect.right() - 26.0, rect.center().y), Vec2::splat(26.0));
    let x = ui.interact(x_rect, r.id.with("tirar"), Sense::click()).on_hover_text(tx::RECENTE_REMOVER);
    let hot = r.hovered() || x.hovered() || r.has_focus();
    let p = ui.painter().clone();
    let inner = rect.shrink2(vec2(6.0, 3.0));
    if hot { p.rect_filled(inner, CornerRadius::same(radius::MD), c::BG_HOVER); }
    if r.has_focus() { p.rect_stroke(inner, CornerRadius::same(radius::MD), Stroke::new(size::FOCUS_WIDTH, c::FOCUS_RING), StrokeKind::Inside); }
    if !last && !hot { p.hline(egui::Rangef::new(rect.left() + 72.0, rect.right() - 18.0), rect.bottom(), Stroke::new(1.0, c::BORDER_SUBTLE)); }
    let av = Rect::from_center_size(pos2(rect.left() + 18.0 + 20.0, rect.center().y), Vec2::splat(40.0));
    match icon {
        Some(t) => { paint::shadow(&p, av, radius::MD, 2, 8, 90); egui::Image::new((t.id(), av.size())).corner_radius(radius::MD).paint_at(ui, av); }
        None => {
            let (a, b) = hue(name);
            paint::gradient(&p, av, radius::MD as f32, a, b);
            p.hline(av.x_range().shrink(6.0), av.top() + 1.0, Stroke::new(1.0, Color32::from_white_alpha(45)));
            let initial: String = name.chars().next().map(|ch| ch.to_uppercase().collect()).unwrap_or_default();
            p.text(av.center(), Align2::CENTER_CENTER, initial, semibold(17.0), Color32::WHITE);
        }
    }
    let tx0 = av.right() + 14.0;
    p.text(pos2(tx0, rect.center().y - 1.0), Align2::LEFT_BOTTOM, name, semibold(text::BODY + 1.0), c::TEXT_PRIMARY);
    p.text(pos2(tx0, rect.center().y + 3.0), Align2::LEFT_TOP, short_path(&path.canonicalize().unwrap_or_else(|_| path.into())), FontId::proportional(text::SMALL), c::TEXT_MUTED);
    let right = if hot { x_rect.left() - 6.0 } else { rect.right() - 20.0 };
    if hot {
        if x.hovered() { p.rect_filled(x_rect, CornerRadius::same(radius::SM), c::BG_ACTIVE); }
        p.text(x_rect.center(), Align2::CENTER_CENTER, ph::X, FontId::new(13.0, icons_family()), if x.hovered() { c::TEXT_PRIMARY } else { c::TEXT_MUTED });
    }
    if let Some(wh) = when { p.text(pos2(right, rect.center().y), Align2::RIGHT_CENTER, wh, FontId::proportional(text::SMALL), c::TEXT_MUTED); }
    let r = r.on_hover_text(path.display().to_string()).on_hover_cursor(egui::CursorIcon::PointingHand);
    (r, x.clicked())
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
        let p = ui.painter().clone();
        // Medidas: tudo cabe em 1024x640 sem rolar; em telas altas, respira mais.
        let tall = full.height() >= 820.0;
        let (logo_s, card_h, gap) = if tall { (120.0, 148.0, 16.0) } else { (84.0, 132.0, 12.0) };
        let col = (full.width() - 64.0).clamp(320.0, 820.0);
        let card_w = (col - gap * 2.0) / 3.0;
        let recents: Vec<PathBuf> = ed.recent.iter().take(8).cloned().collect();
        let row_h = 60.0;
        let head = logo_s + 18.0 + 52.0 + 30.0 + if tall { 44.0 } else { 28.0 };
        let fixed = head + card_h + 44.0 + 26.0 + 48.0;
        let max_list = (full.height() - fixed - 48.0).max(row_h * 2.0 + 12.0);
        let list_h = if recents.is_empty() { 96.0 } else { (recents.len() as f32 * row_h + 12.0).min(max_list) };
        let total = fixed + list_h;
        let mut y = full.top() + ((full.height() - total) * 0.45).max(28.0);
        let x0 = full.center().x - col / 2.0;
        let logo_c = pos2(full.center().x, y + logo_s / 2.0);

        // Fundo: bancada pontilhada e luz azul atras da bigorna.
        paint::dots(&p, full, 22.0, Color32::from_white_alpha(22), logo_c, 520.0);
        paint::glow(&p, logo_c + vec2(0.0, 10.0), vec2(560.0, 300.0), c::ACCENT.gamma_multiply(0.20));
        paint::glow(&p, logo_c, vec2(150.0, 120.0), c::ACCENT.gamma_multiply(0.22));
        if let Some(t) = texture(&ctx, "forja", || Some(crate::icon::ICON.to_vec()), 256) {
            egui::Image::new((t.id(), Vec2::splat(logo_s))).paint_at(ui, Rect::from_center_size(logo_c, Vec2::splat(logo_s)));
        }
        y += logo_s + 18.0;
        let mut title = egui::text::LayoutJob::default();
        title.append(marca::NOME, 0.0, egui::TextFormat { font_id: semibold(44.0), color: c::TEXT_PRIMARY, extra_letter_spacing: -0.8, ..Default::default() });
        let g = p.layout_job(title);
        p.galley(pos2(full.center().x - g.size().x / 2.0, y), g, c::TEXT_PRIMARY);
        y += 52.0;
        p.text(pos2(full.center().x, y), Align2::CENTER_TOP, marca::SLOGAN, FontId::proportional(16.0), c::TEXT_SECONDARY);
        y += 30.0 + if tall { 44.0 } else { 28.0 };

        // Cartoes
        let mut row = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(x0, y), vec2(col, card_h))).layout(egui::Layout::left_to_right(egui::Align::Min)));
        row.spacing_mut().item_spacing.x = gap;
        if card(&mut row, card_w, card_h, ph::PLUS, Color32::WHITE, (hx(0x4A86F5), c::ACCENT), tx::CARTAO_NOVO_TITULO, tx::CARTAO_NOVO_TEXTO, Some("⌘N"), true).clicked() { set_ask(true); }
        if card(&mut row, card_w, card_h, ph::FOLDER_OPEN, c::TEXT_PRIMARY, (hx(0x3A3C44), hx(0x2A2B31)), tx::CARTAO_ABRIR_TITULO, tx::CARTAO_ABRIR_TEXTO, Some("⌘O"), false).clicked() { pick(ed, false); }
        if card(&mut row, card_w, card_h, ph::SPARKLE, Color32::WHITE, (hx(0x9B7BF7), hx(0x6A4DD1)), tx::CARTAO_IA_TITULO, tx::CARTAO_IA_TEXTO, None, false).clicked() {
            // A conexao da IA e por projeto: abre o ultimo com o painel da IA; sem nenhum, comeca um novo.
            ed.show_ai = true;
            match recents.first() { Some(p) => ed.acts.push(Act::Open(p.clone())), None => { set_ask(true); } }
        }
        y += card_h;
        // Erro do ultimo pedido (pasta sem projeto, falha ao criar)
        if let Some((l, m)) = ed.log.iter().rev().find(|l| l.0 == Level::Error) {
            p.text(pos2(x0 + 2.0, y + 14.0), Align2::LEFT_TOP, format!("{}  {m}", ph::WARNING_CIRCLE), FontId::proportional(text::SMALL), tint(*l));
        }
        y += 44.0;

        // Recentes
        let mut head_ui = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(x0 + 4.0, y), vec2(col, 20.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
        section(&mut head_ui, tx::RECENTES);
        y += 26.0;
        let box_r = Rect::from_min_size(pos2(x0, y), vec2(col, list_h));
        paint::shadow(&p, box_r, radius::LG, 6, 24, 60);
        paint::gradient(&p, box_r, radius::LG as f32, hx(0x1A1B20), hx(0x16171A));
        p.rect_stroke(box_r, CornerRadius::same(radius::LG), Stroke::new(1.0, c::BORDER_SUBTLE), StrokeKind::Inside);
        let mut list = ui.new_child(egui::UiBuilder::new().max_rect(box_r.shrink2(vec2(0.0, 6.0))).layout(egui::Layout::top_down(egui::Align::Min)));
        list.spacing_mut().item_spacing.y = 0.0;
        if recents.is_empty() {
            list.add_space(22.0);
            list.vertical_centered(|ui| {
                ui.label(RichText::new(tx::VAZIO_TITULO).font(semibold(text::BODY + 1.0)).color(c::TEXT_PRIMARY));
                ui.label(RichText::new(tx::VAZIO_TEXTO).size(text::SMALL).color(c::TEXT_MUTED));
            });
        } else {
            let times = opened_at();
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            let n = recents.len();
            let (mut gone, mut open) = (None, None);
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(&mut list, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (i, path) in recents.iter().enumerate() {
                    let project = ops::load_project(path).ok();
                    let name = project.as_ref().map(|x| x.name.clone()).unwrap_or_default();
                    let icon = project.as_ref().and_then(|x| x.icon.clone()).and_then(|f| texture(&ctx, &path.join(&f).display().to_string(), || std::fs::read(path.join(&f)).ok(), 96));
                    let canon = path.canonicalize().unwrap_or_else(|_| path.clone());
                    let when = times.get(&canon).or_else(|| times.get(path)).map(|t| ago(now.saturating_sub(*t)));
                    let w = ui.available_width();
                    let (r, x) = recent(ui, w, &name, path, icon, when, i + 1 == n);
                    if x { gone = Some(path.clone()); } else if r.clicked() { open = Some(path.clone()); }
                }
            });
            if let Some(g) = gone { ed.forget(&g); }
            if let Some(o) = open { ed.acts.push(Act::Open(o)); }
        }
        y += list_h + 22.0;

        // Rodape: atalhos
        let mut fu = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_center_size(pos2(full.center().x, y + 10.0), vec2(col, 22.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
        fu.add_space(col / 2.0 - 120.0);
        fu.spacing_mut().item_spacing.x = 6.0;
        for (i, (k, t)) in [("⌘N", tx::CARTAO_NOVO_TITULO), ("⌘O", tx::CARTAO_ABRIR_TITULO)].iter().enumerate() {
            if i > 0 { fu.add_space(8.0); fu.label(RichText::new("·").color(c::TEXT_DISABLED)); fu.add_space(8.0); }
            kbd(&mut fu, k);
            fu.label(RichText::new(*t).size(text::SMALL).color(c::TEXT_MUTED));
        }
    });
    if asking { new_game(&ctx, ed); }
}

/// Dialogo "Novo jogo": nome e id do pacote (ja certinho para as lojas), Cancelar e Criar jogo…
fn new_game(ctx: &egui::Context, ed: &mut Ed) {
    let frame = egui::Frame::new().fill(c::BG_ELEVATED).corner_radius(radius::LG).inner_margin(24).stroke(Stroke::new(1.0, c::BORDER_DEFAULT)).shadow(egui::Shadow { offset: [0, 24], blur: 64, spread: 0, color: Color32::from_black_alpha(150) });
    let m = egui::Modal::new(egui::Id::new("forja_novo_jogo_dialogo")).frame(frame).backdrop_color(Color32::from_black_alpha(160)).show(ctx, |ui| {
        ui.set_width(440.0);
        ui.spacing_mut().item_spacing.y = space::S6;
        // Cabecalho com o azulejo do cartao
        ui.horizontal(|ui| {
            let (ic, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
            paint::gradient(ui.painter(), ic, radius::MD as f32, hx(0x4A86F5), c::ACCENT);
            ui.painter().text(ic.center(), Align2::CENTER_CENTER, ph::PLUS, FontId::new(20.0, icons_family()), Color32::WHITE);
            ui.add_space(space::S8);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new(tx::NOVO_TITULO).font(semibold(17.0)).color(c::TEXT_PRIMARY));
                ui.label(RichText::new(tx::CARTAO_NOVO_TEXTO).size(text::SMALL).color(c::TEXT_MUTED));
            });
        });
        ui.add_space(space::S16);
        let label = |ui: &mut egui::Ui, t: &str| ui.label(RichText::new(t).size(text::SMALL).color(c::TEXT_SECONDARY));
        label(ui, proj::NOME);
        let r = ui.add(TextField::new(&mut ed.new_name).hint(tx::NOVO_NOME_PLACEHOLDER));
        if ui.memory(|mm| mm.focused().is_none()) { r.request_focus(); }
        let named = !plain(&ed.new_name).is_empty();
        if !named { ui.label(RichText::new(tx::NOVO_NOME_INVALIDO).size(text::SMALL).color(c::WARNING)); }
        ui.add_space(space::S8);
        label(ui, proj::ID_PACOTE);
        // O id acompanha o nome ate a pessoa mexer nele; so letras minusculas, numeros e pontos.
        let mut id = ed.new_bundle_id();
        if ui.add(TextField::new(&mut id).hint("com.estudio.jogo")).changed() {
            let clean: String = id.to_lowercase().chars().filter(|ch| !ch.is_whitespace()).collect();
            ed.new_bundle = (!clean.is_empty()).then_some(clean);
        }
        let bad = forja_core::project::bundle_id_problem(&ed.new_bundle_id()).is_some();
        ui.label(RichText::new(if bad { erro::ID_PACOTE_INVALIDO } else { proj::ID_PACOTE_DICA }).size(text::SMALL).color(if bad { c::DANGER } else { c::TEXT_MUTED }));
        ui.add_space(space::S16);
        let ok = named && !bad;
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
        assert_eq!(short_path(Path::new(&format!("{home}/Jogos/carro"))), "~/Jogos/carro");
        assert_eq!(short_path(Path::new(&format!("{home}/Desktop/projetos/forja/crates/forja_editor/projects/ilha"))), "~/…/projects/ilha");
    }
    #[test]
    fn pacote_acompanha_o_nome_ate_mexer() {
        let mut ed = Ed { recent: vec![], new_name: "Ilha das Moedas".into(), ..Default::default() };
        assert_eq!(ed.new_bundle_id(), "com.estudio.ilhadasmoedas");
        ed.new_bundle = Some("com.bruno.ilha".into());
        ed.new_name = "Outro".into();
        assert_eq!(ed.new_bundle_id(), "com.bruno.ilha");
        assert!(forja_core::project::bundle_id_problem(&ed.new_bundle_id()).is_none());
    }
}
