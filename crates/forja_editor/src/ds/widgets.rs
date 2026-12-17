//! Componentes de acao e de feedback do Brasa (DESIGN_SYSTEM.md §3): Button, IconButton, Segmented,
//! Kbd, Badge e Chip. Todos desenhados a mao a partir dos tokens, com os seis estados obrigatorios.
//! `force` fixa um estado sem depender do mouse, para a galeria e as fotos de teste.
use super::{fonts::icons_family, tokens::{color as c, radius, size, space, text}};
use bevy_egui::egui::{self, Color32, CornerRadius, FontId, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, Widget, WidgetInfo, WidgetType};

/// Estado visual de um controle.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State { Normal, Hover, Active, Focus, Disabled, Error }
impl State {
    pub const ALL: [State; 6] = [State::Normal, State::Hover, State::Active, State::Focus, State::Disabled, State::Error];
    pub fn label(self) -> &'static str {
        match self { State::Normal => "Normal", State::Hover => "Mouse em cima", State::Active => "Pressionado", State::Focus => "Foco", State::Disabled => "Desativado", State::Error => "Erro" }
    }
    /// Estado de verdade de um controle, ou o forcado.
    fn of(r: &Response, enabled: bool, error: bool, forced: Option<State>) -> State {
        if let Some(s) = forced { return s; }
        if !enabled { State::Disabled } else if r.is_pointer_button_down_on() { State::Active } else if r.has_focus() { State::Focus } else if error { State::Error } else if r.hovered() { State::Hover } else { State::Normal }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Variant { Primary, Secondary, Ghost, Danger }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Size { Sm, Md, Lg }
impl Size {
    fn height(self) -> f32 { match self { Size::Sm => size::CONTROL_SM, Size::Md => size::CONTROL_MD, Size::Lg => size::CONTROL_LG } }
    fn pad(self) -> f32 { match self { Size::Sm => space::S8, Size::Md => space::S12, Size::Lg => space::S16 } }
    fn font(self) -> f32 { if self == Size::Sm { text::SMALL } else { text::BODY } }
}

/// Contorno de foco por teclado: 2 px de acento, afastado 2 px do controle.
fn focus_ring(ui: &Ui, rect: Rect, r: u8) {
    let gap = size::FOCUS_GAP + size::FOCUS_WIDTH / 2.0;
    ui.painter().rect_stroke(rect.expand(gap), CornerRadius::same(r + gap as u8), Stroke::new(size::FOCUS_WIDTH, c::FOCUS_RING), StrokeKind::Middle);
}

/// Botao com texto, icone e atalho opcionais.
pub struct Button<'a> { text: &'a str, icon: Option<&'a str>, shortcut: Option<&'a str>, variant: Variant, size: Size, enabled: bool, error: bool, forced: Option<State>, square: bool, selected: bool }
impl<'a> Button<'a> {
    pub fn new(text: &'a str) -> Self { Self { text, icon: None, shortcut: None, variant: Variant::Secondary, size: Size::Md, enabled: true, error: false, forced: None, square: false, selected: false } }
    pub fn primary(text: &'a str) -> Self { Self::new(text).variant(Variant::Primary) }
    pub fn variant(mut self, v: Variant) -> Self { self.variant = v; self }
    pub fn size(mut self, s: Size) -> Self { self.size = s; self }
    pub fn icon(mut self, glyph: &'a str) -> Self { self.icon = Some(glyph); self }
    /// Atalho mostrado a direita, em cinza: "⌘P".
    pub fn shortcut(mut self, k: &'a str) -> Self { self.shortcut = Some(k); self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
    pub fn error(mut self, on: bool) -> Self { self.error = on; self }
    pub fn force(mut self, s: State) -> Self { self.forced = Some(s); self }
    /// Opcao escolhida de um grupo: fundo azul da marca (pintado por quem agrupa) e texto branco.
    pub fn selected(mut self, on: bool) -> Self { self.selected = on; self }

    fn colors(&self, s: State) -> (Color32, Color32, Stroke) {
        let line = |col| Stroke::new(1.0, col);
        if s == State::Disabled {
            let fill = if matches!(self.variant, Variant::Primary | Variant::Danger) { c::BG_ACTIVE } else { Color32::TRANSPARENT };
            let fill = if self.variant == Variant::Secondary { c::BG_CONTROL.gamma_multiply(0.5) } else { fill };
            return (fill, c::TEXT_DISABLED, Stroke::NONE);
        }
        // Pressionado escurece a cor cheia; mouse em cima clareia.
        let solid = |base: Color32, light: Color32| match s { State::Hover => light, State::Active => base.lerp_to_gamma(Color32::BLACK, 0.18), _ => base };
        let (fill, ink, mut edge) = match self.variant {
            Variant::Primary => (solid(c::ACCENT, c::ACCENT_HOVER), c::ON_ACCENT, Stroke::NONE),
            Variant::Danger => (solid(c::DANGER, c::DANGER.blend(c::BG_ACTIVE)), c::ON_STATE, Stroke::NONE),
            // Brasa 2.0: nenhuma variante com contorno; o secundario e preenchido.
            Variant::Secondary => (match s { State::Hover => c::BG_CONTROL_HOVER, State::Active => c::BG_CONTROL.blend(c::BG_ACTIVE), _ => c::BG_CONTROL }, c::TEXT_PRIMARY, Stroke::NONE),
            Variant::Ghost => (match s { State::Hover => c::BG_HOVER, State::Active => c::BG_ACTIVE, _ => Color32::TRANSPARENT }, c::TEXT_PRIMARY, Stroke::NONE),
        };
        if s == State::Error { edge = line(c::DANGER); }
        if self.selected { return (Color32::TRANSPARENT, c::ON_SELECTED, edge); }
        (fill, ink, edge)
    }
}
/// Botao so com icone, quadrado. Diga o que ele faz no texto: vira a dica e o nome para leitores de tela.
pub fn icon_button<'a>(glyph: &'a str, what: &'a str) -> Button<'a> { Button { square: true, ..Button::new(what).icon(glyph).variant(Variant::Ghost) } }

impl Widget for Button<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let (h, pad, fs) = (self.size.height(), self.size.pad(), self.size.font());
        let icon = self.icon.map(|g| ui.painter().layout_no_wrap(g.into(), FontId::new(size::ICON, icons_family()), Color32::WHITE));
        // Acao principal e perigosa em semibold: e o botao que o olho acha primeiro.
        let weight = if matches!(self.variant, Variant::Primary | Variant::Danger) { super::fonts::semibold(fs) } else { FontId::proportional(fs) };
        let label = (!self.square && !self.text.is_empty()).then(|| ui.painter().layout_no_wrap(self.text.into(), weight, Color32::WHITE));
        let keys = self.shortcut.filter(|_| !self.square).map(|k| ui.painter().layout_no_wrap(k.into(), FontId::proportional(text::CAPTION), Color32::WHITE));
        let parts: Vec<f32> = [&icon, &label, &keys].iter().filter_map(|g| g.as_ref().map(|g| g.size().x)).collect();
        let inner = parts.iter().sum::<f32>() + space::S6 * parts.len().saturating_sub(1) as f32;
        let w = if self.square { h } else { inner + pad * 2.0 };
        let (rect, mut r) = ui.allocate_exact_size(Vec2::new(w, h), if self.enabled { Sense::click() } else { Sense::hover() });
        if self.square { r = r.on_hover_text(self.text); }
        let st = State::of(&r, self.enabled, self.error, self.forced);
        r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, self.enabled, self.text));
        if ui.is_rect_visible(rect) {
            let (fill, ink, edge) = self.colors(st);
            let cr = CornerRadius::same(radius::SM);
            ui.painter().rect(rect, cr, fill, edge, StrokeKind::Inside);
            let mut x = if self.square { rect.center().x - inner / 2.0 } else { rect.left() + pad };
            let light = (self.variant == Variant::Primary || self.selected) && st != State::Disabled;
            for (g, col) in [(icon, ink), (label, ink), (keys, if light { ink.gamma_multiply(0.7) } else { c::TEXT_MUTED })] {
                let Some(g) = g else { continue };
                let gw = g.size().x;
                ui.painter().galley_with_override_text_color(egui::pos2(x, rect.center().y - g.size().y / 2.0), g, col);
                x += gw + space::S6;
            }
            if st == State::Focus { focus_ring(ui, rect, radius::SM); }
        }
        r
    }
}

/// Grupo de opcoes em que so uma vale, como as ferramentas mover/girar/escala.
/// Cada opcao: (icone, nome, atalho). Devolve a resposta da opcao clicada, se houver.
pub struct Segmented<'a> { selected: &'a mut usize, options: &'a [(&'a str, &'a str, &'a str)], forced: Option<State>, compact: bool }
impl<'a> Segmented<'a> {
    pub fn new(selected: &'a mut usize, options: &'a [(&'a str, &'a str, &'a str)]) -> Self { Self { selected, options, forced: None, compact: false } }
    /// So icones (nome e atalho viram a dica), para barras apertadas como a das abas.
    pub fn compact(mut self) -> Self { self.compact = true; self }
    pub fn force(mut self, s: State) -> Self { self.forced = Some(s); self }
}
impl Widget for Segmented<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        // Opcoes de 24 px com 2 px de margem: o grupo fica com a altura padrao de 28.
        let outer = egui::Frame::new().fill(c::BG_INPUT).corner_radius(radius::SM).inner_margin(space::S2);
        outer.show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = space::S2;
            ui.horizontal(|ui| {
                let mut all: Option<Response> = None;
                for (i, (glyph, name, keys)) in self.options.iter().enumerate() {
                    let on = *self.selected == i;
                    let tip = if keys.is_empty() { name.to_string() } else { format!("{name} ({keys})") };
                    let mut b = if self.compact { Button { square: true, ..Button::new(&tip).icon(glyph) } } else { Button::new(name).icon(glyph).shortcut(keys) }.variant(Variant::Ghost).size(Size::Sm).selected(on && self.forced != Some(State::Disabled));
                    // O estado forcado vale para a opcao escolhida; desativado vale para todas.
                    if let Some(s) = self.forced.filter(|s| on || *s == State::Disabled) { b = b.force(s); }
                    // O fundo da opcao escolhida vai por baixo do botao, que so e medido depois.
                    let under = ui.painter().add(egui::Shape::Noop);
                    let r = ui.add(b);
                    if on { ui.painter().set(under, egui::Shape::rect_filled(r.rect, radius::SM - 2, if self.forced == Some(State::Disabled) { c::BG_ACTIVE } else { c::BG_SELECTED })); }
                    if r.clicked() { *self.selected = i; }
                    all = Some(match all { Some(a) => a | r, None => r });
                }
                all.unwrap_or_else(|| ui.label(""))
            }).inner
        }).inner
    }
}

/// Cor de um selo ou etiqueta.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tone { Neutral, Accent, Success, Warning, Danger, Info, Ai }
impl Tone {
    pub const ALL: [Tone; 7] = [Tone::Neutral, Tone::Accent, Tone::Success, Tone::Warning, Tone::Danger, Tone::Info, Tone::Ai];
    fn ink(self) -> Color32 {
        match self { Tone::Neutral => c::TEXT_SECONDARY, Tone::Accent => c::ON_ACCENT, Tone::Success => c::SUCCESS, Tone::Warning => c::WARNING, Tone::Danger => c::DANGER, Tone::Info => c::INFO, Tone::Ai => c::AI }
    }
    /// Fundo: a propria cor a 16%, sobre o painel. O acento e cheio, no azul da marca.
    fn fill(self) -> Color32 { match self { Tone::Neutral => c::BG_ACTIVE, Tone::Accent => c::ACCENT, t => c::BG_PANEL.lerp_to_gamma(t.ink(), 0.16) } }
}

/// Texto dentro de uma caixa arredondada. `colors` e (texto, fundo).
fn pill(ui: &mut Ui, t: &str, font: FontId, (ink, fill): (Color32, Color32), edge: Stroke, r: u8, pad: Vec2) -> Response {
    let g = ui.painter().layout_no_wrap(t.into(), font, ink);
    let (rect, resp) = ui.allocate_exact_size(g.size() + pad * 2.0, Sense::hover());
    ui.painter().rect(rect, CornerRadius::same(r), fill, edge, StrokeKind::Inside);
    ui.painter().galley(rect.min + pad, g, ink);
    resp
}
/// Tecla de atalho desenhada como tecla: "⌘K".
pub fn kbd(ui: &mut Ui, keys: &str) -> Response {
    pill(ui, keys, FontId::monospace(text::CAPTION), (c::TEXT_SECONDARY, c::BG_INPUT), Stroke::NONE, radius::XS, Vec2::new(space::S4, space::S2))
}
/// Contagem pequena, como os problemas da cena.
pub fn badge(ui: &mut Ui, n: usize, tone: Tone) -> Response {
    let t = if n > 99 { "99+".to_string() } else { n.to_string() };
    pill(ui, &t, FontId::proportional(text::CAPTION), (tone.ink(), tone.fill()), Stroke::NONE, radius::FULL, Vec2::new(space::S6, space::S2 / 2.0))
}
/// Etiqueta curta, como "molde" ou uma tag do objeto.
pub fn chip(ui: &mut Ui, t: &str, tone: Tone) -> Response {
    pill(ui, t, FontId::proportional(text::CAPTION), (tone.ink(), tone.fill()), Stroke::NONE, radius::XS, Vec2::new(space::S6, space::S2))
}

/// Aba plana de painel (Console, Problemas, Build): 32 px, texto `text.secondary`; a ativa fica com
/// texto claro e linha de 2 px do azul da marca embaixo. `count` vira um selo ao lado do nome.
pub fn tab(ui: &mut Ui, glyph: Option<&str>, name: &str, count: Option<(usize, Tone)>, active: bool) -> Response {
    let ink = if active { c::TEXT_PRIMARY } else { c::TEXT_SECONDARY };
    let icon = glyph.map(|g| ui.painter().layout_no_wrap(g.into(), FontId::new(size::ICON, icons_family()), ink));
    let label = ui.painter().layout_no_wrap(name.into(), FontId::proportional(text::BODY), ink);
    let num = count.filter(|(n, _)| *n > 0).map(|(n, t)| (ui.painter().layout_no_wrap(if n > 99 { "99+".into() } else { n.to_string() }, FontId::proportional(text::CAPTION), t.ink()), t));
    let badge_w = num.as_ref().map_or(0.0, |(g, _)| g.size().x + space::S6 * 2.0 + space::S6);
    let icon_w = icon.as_ref().map_or(0.0, |g| g.size().x + space::S6);
    let (rect, r) = ui.allocate_exact_size(Vec2::new(space::S12 * 2.0 + icon_w + label.size().x + badge_w, size::TAB_BAR), Sense::click());
    r.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, active, name));
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let ink = if r.hovered() && !active { c::TEXT_PRIMARY } else { ink };
        let mut x = rect.left() + space::S12;
        let y = rect.center().y;
        if let Some(g) = icon { let w = g.size().x; p.galley_with_override_text_color(egui::pos2(x, y - g.size().y / 2.0), g, ink); x += w + space::S6; }
        let w = label.size().x;
        p.galley_with_override_text_color(egui::pos2(x, y - label.size().y / 2.0), label, ink);
        x += w + space::S6;
        if let Some((g, t)) = num {
            let b = Rect::from_min_size(egui::pos2(x, y - 8.0), Vec2::new(g.size().x + space::S6 * 2.0, 16.0));
            p.rect_filled(b, CornerRadius::same(radius::FULL), t.fill());
            p.galley(egui::pos2(b.left() + space::S6, y - g.size().y / 2.0), g, t.ink());
        }
        if active { p.rect_filled(Rect::from_min_max(egui::pos2(rect.left() + space::S8, rect.bottom() - size::INDICATOR), egui::pos2(rect.right() - space::S8, rect.bottom())), CornerRadius::same(1), c::ACCENT); }
        if r.has_focus() { focus_ring(ui, rect.shrink(space::S4), radius::XS); }
    }
    r
}

/// Painel sem nada para mostrar: icone grande e apagado, titulo e uma linha do que fazer.
pub fn empty_state(ui: &mut Ui, glyph: &str, tint: Color32, title: &str, text_: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(space::S16);
        ui.label(egui::RichText::new(glyph).family(icons_family()).size(24.0).color(tint));
        ui.add_space(space::S4);
        ui.label(egui::RichText::new(title).font(super::fonts::semibold(text::BODY)).color(c::TEXT_PRIMARY));
        ui.label(egui::RichText::new(text_).size(text::SMALL).color(c::TEXT_MUTED));
    });
}

/// Bloco de um painel com cabecalho (icone, titulo em secao e, a direita, estado ou acoes) e corpo.
/// Separa partes que fazem coisas diferentes no mesmo painel, como "Gerar app" e "Modo de teste".
/// `lead` pinta a borda no azul da marca (a parte ativa, por exemplo o modo de teste ligado).
pub fn card<R>(ui: &mut Ui, glyph: &str, title: &str, lead: bool, trailing: impl FnOnce(&mut Ui), body: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new().fill(c::BG_PANEL).stroke(Stroke::new(1.0, if lead { c::ACCENT } else { c::BORDER_SUBTLE })).corner_radius(radius::MD).inner_margin(space::S12).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.set_height(size::CONTROL_MD);
            ui.label(egui::RichText::new(glyph).family(icons_family()).size(size::ICON + 2.0).color(if lead { c::ACCENT_TEXT } else { c::ICON }));
            super::fields::section(ui, title);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), trailing);
        });
        ui.add_space(space::S8);
        // Dentro de ui.columns o egui justifica o texto (letras espacadas): o corpo volta ao normal.
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), body).inner
    }).inner
}

/// Estado com bolinha colorida: "Conectado · 42 ms", "Reconectando…", "Parado".
pub fn status_dot(ui: &mut Ui, t: &str, tone: Tone) -> Response {
    let g = ui.painter().layout_no_wrap(t.into(), FontId::proportional(text::SMALL), tone.ink());
    let pad = Vec2::new(space::S8, space::S2 + 1.0);
    let (rect, r) = ui.allocate_exact_size(Vec2::new(g.size().x + 14.0 + pad.x * 2.0, g.size().y + pad.y * 2.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(radius::FULL), tone.fill());
    p.circle_filled(egui::pos2(rect.left() + pad.x + 3.5, rect.center().y), 3.5, tone.ink());
    p.galley(egui::pos2(rect.left() + pad.x + 14.0, rect.center().y - g.size().y / 2.0), g, tone.ink());
    r
}

/// Item da barra de atividades (coluna de icones a esquerda): 44 x 40, icone de 18; o ativo fica claro
/// com a barra de 2 px do azul da marca na borda esquerda. `tip` vira a dica e o nome para leitores de tela.
pub fn activity_item(ui: &mut Ui, glyph: &str, tip: &str, active: bool, badge_n: usize) -> Response {
    let (rect, r) = ui.allocate_exact_size(Vec2::new(size::ACTIVITY_BAR, 40.0), Sense::click());
    r.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, active, tip));
    let r = r.on_hover_text(tip);
    let p = ui.painter();
    let tile = Rect::from_center_size(rect.center(), Vec2::splat(32.0));
    if r.hovered() && !active { p.rect_filled(tile, CornerRadius::same(radius::SM), c::BG_HOVER); }
    if active {
        p.rect_filled(tile, CornerRadius::same(radius::SM), c::BG_ACTIVE);
        p.rect_filled(Rect::from_min_size(egui::pos2(rect.left(), tile.top() + 4.0), Vec2::new(size::INDICATOR, tile.height() - 8.0)), CornerRadius::same(1), c::ACCENT);
    }
    p.text(rect.center(), egui::Align2::CENTER_CENTER, glyph, FontId::new(size::ICON_BAR, icons_family()), if active || r.hovered() { c::TEXT_PRIMARY } else { c::ICON });
    if badge_n > 0 {
        let t = if badge_n > 99 { "99+".to_string() } else { badge_n.to_string() };
        let g = p.layout_no_wrap(t, FontId::proportional(10.0), c::ON_ACCENT);
        let b = Rect::from_min_size(egui::pos2(tile.right() - 10.0, tile.top() - 2.0), Vec2::new(g.size().x + 8.0, 14.0));
        p.rect_filled(b, CornerRadius::same(radius::FULL), c::ACCENT);
        p.galley(egui::pos2(b.left() + 4.0, b.center().y - g.size().y / 2.0), g, c::ON_ACCENT);
    }
    if r.has_focus() { focus_ring(ui, tile, radius::SM); }
    r
}

/// Aba do editor (Cena, Jogo e cada script): plana, 32 px, icone de 14, texto `text.secondary`; a ativa
/// tem o fundo do centro, texto claro e linha de 2 px do azul da marca no topo. Com `closable`, o ×
/// aparece com o mouse em cima; sem mouse, o ponto marca "nao salvo". Devolve (aba, clicou no ×).
pub fn editor_tab(ui: &mut Ui, glyph: Option<&str>, name: &str, tip: &str, active: bool, dirty: bool, closable: bool) -> (Response, bool) {
    let ink = if active { c::TEXT_PRIMARY } else { c::TEXT_SECONDARY };
    let g = ui.painter().layout_no_wrap(name.into(), FontId::proportional(text::BODY), ink);
    let icon_w = if glyph.is_some() { size::ICON + space::S6 } else { 0.0 };
    // Fechavel: texto, 4 px, o × de 16 e 8 px ate a borda; sem ×, 12 px dos dois lados.
    let right = if closable { space::S4 + 16.0 + space::S8 } else { space::S12 };
    let (rect, r) = ui.allocate_exact_size(Vec2::new(space::S12 + icon_w + g.size().x + right, size::TAB_BAR), Sense::click());
    r.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, active, name));
    let r = if tip.is_empty() { r } else { r.on_hover_text(tip) };
    let x_rect = Rect::from_center_size(egui::pos2(rect.right() - space::S8 - 8.0, rect.center().y), Vec2::splat(16.0));
    let x = closable.then(|| ui.interact(x_rect, r.id.with("fechar"), Sense::click()).on_hover_text(format!("{} (⌘W)", super::textos::cmd::FECHAR_ABA)));
    let hover = r.hovered() || x.as_ref().is_some_and(|x| x.hovered());
    let p = ui.painter();
    p.rect_filled(rect, 0, if active { c::BG_APP } else if hover { c::BG_HOVER } else { Color32::TRANSPARENT });
    if active { p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(rect.width(), size::INDICATOR)), 0, c::ACCENT); }
    let ink = if hover { c::TEXT_PRIMARY } else { ink };
    let mut tx = rect.left() + space::S12;
    if let Some(gl) = glyph {
        p.text(egui::pos2(tx + size::ICON / 2.0, rect.center().y), egui::Align2::CENTER_CENTER, gl, FontId::new(size::ICON, icons_family()), if active { c::ACCENT_TEXT } else { c::ICON });
        tx += icon_w;
    }
    p.galley_with_override_text_color(egui::pos2(tx, rect.center().y - g.size().y / 2.0), g, ink);
    let mut closed = false;
    if let Some(x) = x {
        if hover {
            if x.hovered() { p.rect_filled(x_rect, CornerRadius::same(radius::XS), c::BG_ACTIVE); }
            p.text(x_rect.center(), egui::Align2::CENTER_CENTER, egui_phosphor::regular::X, FontId::new(11.0, icons_family()), ink);
        } else if dirty {
            p.circle_filled(x_rect.center(), 3.5, c::TEXT_SECONDARY);
        }
        closed = x.clicked();
    }
    p.vline(rect.right() - 0.5, rect.y_range(), Stroke::new(1.0, c::BORDER_SUBTLE));
    if r.has_focus() { focus_ring(ui, rect.shrink(3.0), radius::XS); }
    (r, closed)
}
