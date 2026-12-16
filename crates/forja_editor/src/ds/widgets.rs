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
pub struct Button<'a> { text: &'a str, icon: Option<&'a str>, shortcut: Option<&'a str>, variant: Variant, size: Size, enabled: bool, error: bool, forced: Option<State>, square: bool }
impl<'a> Button<'a> {
    pub fn new(text: &'a str) -> Self { Self { text, icon: None, shortcut: None, variant: Variant::Secondary, size: Size::Md, enabled: true, error: false, forced: None, square: false } }
    pub fn primary(text: &'a str) -> Self { Self::new(text).variant(Variant::Primary) }
    pub fn variant(mut self, v: Variant) -> Self { self.variant = v; self }
    pub fn size(mut self, s: Size) -> Self { self.size = s; self }
    pub fn icon(mut self, glyph: &'a str) -> Self { self.icon = Some(glyph); self }
    /// Atalho mostrado a direita, em cinza: "⌘P".
    pub fn shortcut(mut self, k: &'a str) -> Self { self.shortcut = Some(k); self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
    pub fn error(mut self, on: bool) -> Self { self.error = on; self }
    pub fn force(mut self, s: State) -> Self { self.forced = Some(s); self }

    fn colors(&self, s: State) -> (Color32, Color32, Stroke) {
        let line = |col| Stroke::new(1.0, col);
        if s == State::Disabled {
            let fill = if matches!(self.variant, Variant::Primary | Variant::Danger) { c::BG_ACTIVE } else { Color32::TRANSPARENT };
            let edge = if self.variant == Variant::Secondary { line(c::BORDER_SUBTLE) } else { Stroke::NONE };
            return (fill, c::TEXT_DISABLED, edge);
        }
        let hot = matches!(s, State::Hover | State::Active);
        // Pressionado escurece a cor cheia; mouse em cima clareia.
        let solid = |base: Color32, light: Color32| match s { State::Hover => light, State::Active => base.lerp_to_gamma(Color32::BLACK, 0.18), _ => base };
        let (fill, ink, mut edge) = match self.variant {
            Variant::Primary => (solid(c::ACCENT, c::ACCENT_HOVER), c::ON_ACCENT, Stroke::NONE),
            Variant::Danger => (solid(c::DANGER, c::DANGER.blend(c::BG_ACTIVE)), c::ON_STATE, Stroke::NONE),
            Variant::Secondary => (match s { State::Hover => c::BG_ELEVATED.blend(c::BG_HOVER), State::Active => c::BG_ELEVATED.blend(c::BG_ACTIVE), _ => c::BG_ELEVATED }, c::TEXT_PRIMARY, line(if hot { c::BORDER_STRONG } else { c::BORDER_INPUT })),
            Variant::Ghost => (match s { State::Hover => c::BG_HOVER, State::Active => c::BG_ACTIVE, _ => Color32::TRANSPARENT }, c::TEXT_PRIMARY, Stroke::NONE),
        };
        if s == State::Error { edge = line(c::DANGER); }
        (fill, ink, edge)
    }
}
/// Botao so com icone, quadrado. Diga o que ele faz no texto: vira a dica e o nome para leitores de tela.
pub fn icon_button<'a>(glyph: &'a str, what: &'a str) -> Button<'a> { Button { square: true, ..Button::new(what).icon(glyph).variant(Variant::Ghost) } }

impl Widget for Button<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let (h, pad, fs) = (self.size.height(), self.size.pad(), self.size.font());
        let icon = self.icon.map(|g| ui.painter().layout_no_wrap(g.into(), FontId::new(size::ICON, icons_family()), Color32::WHITE));
        let label = (!self.square && !self.text.is_empty()).then(|| ui.painter().layout_no_wrap(self.text.into(), FontId::proportional(fs), Color32::WHITE));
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
            for (g, col) in [(icon, ink), (label, ink), (keys, if self.variant == Variant::Primary && st != State::Disabled { ink.gamma_multiply(0.7) } else { c::TEXT_MUTED })] {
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
pub struct Segmented<'a> { selected: &'a mut usize, options: &'a [(&'a str, &'a str, &'a str)], forced: Option<State> }
impl<'a> Segmented<'a> {
    pub fn new(selected: &'a mut usize, options: &'a [(&'a str, &'a str, &'a str)]) -> Self { Self { selected, options, forced: None } }
    pub fn force(mut self, s: State) -> Self { self.forced = Some(s); self }
}
impl Widget for Segmented<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        // Opcoes de 24 px com 2 px de margem: o grupo fica com a altura padrao de 28.
        let outer = egui::Frame::new().fill(c::BG_INPUT).stroke(Stroke::new(1.0, c::BORDER_DEFAULT)).corner_radius(radius::SM).inner_margin(space::S2);
        outer.show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = space::S2;
            ui.horizontal(|ui| {
                let mut all: Option<Response> = None;
                for (i, (glyph, name, keys)) in self.options.iter().enumerate() {
                    let on = *self.selected == i;
                    let mut b = Button::new(name).icon(glyph).shortcut(keys).variant(Variant::Ghost).size(Size::Sm);
                    // O estado forcado vale para a opcao escolhida; desativado vale para todas.
                    if let Some(s) = self.forced.filter(|s| on || *s == State::Disabled) { b = b.force(s); }
                    // O fundo da opcao escolhida vai por baixo do botao, que so e medido depois.
                    let under = ui.painter().add(egui::Shape::Noop);
                    let r = ui.add(b);
                    if on { ui.painter().set(under, egui::Shape::rect_filled(r.rect, radius::SM - 2, c::ACCENT_MUTED)); }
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
        match self { Tone::Neutral => c::TEXT_SECONDARY, Tone::Accent => c::ACCENT, Tone::Success => c::SUCCESS, Tone::Warning => c::WARNING, Tone::Danger => c::DANGER, Tone::Info => c::INFO, Tone::Ai => c::AI }
    }
    /// Fundo: a propria cor a 16%, sobre o painel.
    fn fill(self) -> Color32 { if self == Tone::Neutral { c::BG_ACTIVE } else { c::BG_PANEL.lerp_to_gamma(self.ink(), 0.16) } }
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
    pill(ui, keys, FontId::monospace(text::CAPTION), (c::TEXT_SECONDARY, c::BG_INPUT), Stroke::new(1.0, c::BORDER_DEFAULT), radius::XS, Vec2::new(space::S4, space::S2))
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
