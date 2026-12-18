//! Campos e estrutura do Brasa 2.0 (docs/EDITOR_THEME.md §2.3 e §2.5): cabecalho de secao, campo de
//! texto preenchido, chave liga/desliga e o grupo Jogar/Pausar/Parar.
use super::{fonts::{icons_family, semibold}, icons, tokens::{color as c, radius, size, space, text}, widgets::State};
use bevy_egui::egui::{self, text::LayoutJob, Color32, CornerRadius, FontId, Rect, Response, Sense, Stroke, StrokeKind, TextFormat, Ui, Vec2, Widget, WidgetInfo, WidgetType};

/// Fonte dos numeros (posicao, cor hex, %): mono, com algarismos de mesma largura.
pub fn mono() -> FontId { FontId::monospace(text::MONO) }

/// Cabecalho de secao: 11 px, SemiBold, CAIXA ALTA, letras afastadas, `text.muted`.
pub fn section(ui: &mut Ui, title: &str) -> Response {
    let mut job = LayoutJob::default();
    let fmt = TextFormat { font_id: semibold(text::CAPTION), color: c::TEXT_MUTED, extra_letter_spacing: text::SECTION_TRACKING, ..Default::default() };
    job.append(&title.to_uppercase(), 0.0, fmt);
    ui.add(egui::Label::new(job).selectable(false))
}

/// Campo de texto de uma linha, preenchido e sem contorno; contorno sutil com o mouse em cima e
/// acento no foco.
pub struct TextField<'a> { text: &'a mut String, hint: &'a str, width: Option<f32>, forced: Option<State>, error: bool, password: bool }
impl<'a> TextField<'a> {
    pub fn new(text: &'a mut String) -> Self { Self { text, hint: "", width: None, forced: None, error: false, password: false } }
    /// Contorno vermelho fora do foco (o erro aparece embaixo, com `dialogo::field`).
    pub fn error(mut self, on: bool) -> Self { self.error = on; self }
    /// Esconde o que e digitado (senhas).
    pub fn password(mut self, on: bool) -> Self { self.password = on; self }
    pub fn hint(mut self, h: &'a str) -> Self { self.hint = h; self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn force(mut self, s: State) -> Self { self.forced = Some(s); self }
}
impl Widget for TextField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let w = self.width.unwrap_or_else(|| ui.available_width());
        // O fundo vai por baixo do texto, que so e medido depois.
        let under = ui.painter().add(egui::Shape::Noop);
        let enabled = ui.is_enabled() && self.forced != Some(State::Disabled);
        let edit = egui::TextEdit::singleline(self.text).hint_text(self.hint).password(self.password)
            // A largura pedida ja conta o respiro da moldura: o campo fica com `w` de ponta a ponta.
            .desired_width(w)
            // Com moldura propria o egui ignora `margin`: o respiro vai na moldura.
            .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(space::S8 as i8, ((size::CONTROL_MD - text::BODY - 4.0) / 2.0) as i8)));
        let r = ui.add_enabled(enabled, edit);
        let st = self.forced.unwrap_or(if !enabled { State::Disabled } else if r.has_focus() { State::Focus } else if self.error { State::Error } else if r.hovered() { State::Hover } else { State::Normal });
        let (fill, edge) = match st {
            State::Hover => (c::BG_INPUT.blend(c::BG_HOVER), Stroke::new(1.0, c::BORDER_INPUT)),
            State::Focus | State::Active => (c::BG_INPUT, Stroke::new(1.0, c::FOCUS_RING)),
            State::Error => (c::BG_INPUT, Stroke::new(1.0, c::DANGER)),
            State::Disabled => (c::BG_INPUT.gamma_multiply(0.6), Stroke::NONE),
            State::Normal => (c::BG_INPUT, Stroke::NONE),
        };
        ui.painter().set(under, egui::epaint::RectShape::new(r.rect, CornerRadius::same(radius::SM), fill, edge, StrokeKind::Inside));
        r
    }
}

/// Chave liga/desliga, no lugar das caixas de selecao do inspetor.
pub struct Switch<'a> { on: &'a mut bool, what: &'a str, forced: Option<State> }
impl<'a> Switch<'a> {
    /// `what` diz o que a chave liga: vira o nome para leitores de tela.
    pub fn new(on: &'a mut bool, what: &'a str) -> Self { Self { on, what, forced: None } }
    pub fn force(mut self, s: State) -> Self { self.forced = Some(s); self }
}
impl Widget for Switch<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let enabled = ui.is_enabled() && self.forced != Some(State::Disabled);
        let (rect, mut r) = ui.allocate_exact_size(Vec2::new(28.0, 16.0), if enabled { Sense::click() } else { Sense::hover() });
        if r.clicked() { *self.on = !*self.on; r.mark_changed(); }
        let on = *self.on;
        r.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, enabled, on, self.what));
        let st = self.forced.unwrap_or(if !enabled { State::Disabled } else if r.has_focus() { State::Focus } else if r.hovered() { State::Hover } else { State::Normal });
        let t = ui.ctx().animate_bool_responsive(r.id, on);
        let track = match (on, st) {
            (_, State::Disabled) => c::BG_INPUT.gamma_multiply(0.6),
            (true, State::Hover) => c::ACCENT_HOVER,
            (true, _) => c::ACCENT,
            (false, State::Hover) => c::BG_INPUT.blend(c::BG_ACTIVE),
            (false, _) => c::BORDER_INPUT,
        };
        let knob = if st == State::Disabled { c::TEXT_DISABLED } else if on { c::ON_ACCENT } else { c::TEXT_SECONDARY };
        let p = ui.painter();
        p.rect_filled(rect, CornerRadius::same(radius::FULL), track);
        let x = egui::lerp((rect.left() + 8.0)..=(rect.right() - 8.0), t);
        p.circle_filled(egui::pos2(x, rect.center().y), 5.0, knob);
        if st == State::Focus { p.rect_stroke(rect.expand(3.0), CornerRadius::same(radius::FULL), Stroke::new(size::FOCUS_WIDTH, c::FOCUS_RING), StrokeKind::Middle); }
        if st == State::Error { p.rect_stroke(rect, CornerRadius::same(radius::FULL), Stroke::new(1.0, c::DANGER), StrokeKind::Inside); }
        r
    }
}

/// O que o grupo Jogar/Pausar/Parar pediu.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Transport { Play, Pause, Stop }

/// Grupo Jogar/Pausar/Parar no centro da toolbar: 3 icones num bloco unico, sem texto, com dica e
/// atalho. Jogando, o Jogar fica verde e o Parar ativo; parado, Pausar e Parar ficam apagados.
/// `tips`: dica de cada botao, ja com o atalho ("Jogar (⌘P)").
pub fn transport(ui: &mut Ui, playing: bool, paused: bool, tips: [&str; 3]) -> Option<Transport> {
    let mut hit = None;
    egui::Frame::new().fill(c::BG_INPUT).corner_radius(radius::SM).inner_margin(space::S2).show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = space::S2;
        ui.horizontal(|ui| {
            for (glyph, what, act, i) in [(icons::PLAY, "Jogar", Transport::Play, 0), (icons::PAUSE, "Pausar", Transport::Pause, 1), (icons::STOP, "Parar", Transport::Stop, 2)] {
                let enabled = act == Transport::Play || playing;
                let lit = match act { Transport::Play => playing && !paused, Transport::Pause => paused, Transport::Stop => false };
                let h = size::CONTROL_MD - space::S2 * 2.0;
                let (rect, r) = ui.allocate_exact_size(Vec2::new(h + space::S4, h), if enabled { Sense::click() } else { Sense::hover() });
                let r = r.on_hover_text(tips[i]);
                r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, what));
                let (fill, ink) = if lit && act == Transport::Play { (c::SUCCESS, c::ON_STATE) } else if lit { (c::BG_ACTIVE, c::TEXT_PRIMARY) } else if !enabled { (Color32::TRANSPARENT, c::TEXT_DISABLED) } else if r.hovered() { (c::BG_HOVER, c::TEXT_PRIMARY) } else { (Color32::TRANSPARENT, if playing && act == Transport::Stop { c::TEXT_PRIMARY } else { c::ICON }) };
                ui.painter().rect_filled(rect, CornerRadius::same(radius::SM - 2), fill);
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, glyph, FontId::new(size::ICON, icons_family()), ink);
                if r.clicked() { hit = Some(act); }
            }
        });
    });
    hit
}

/// Busca de painel: lupa a esquerda, campo preenchido e × para limpar quando tem texto.
/// `id` fixo deixa o painel pedir o foco (⌘F). Devolve a resposta do campo de texto.
pub fn search(ui: &mut Ui, text_: &mut String, hint: &str, id: egui::Id) -> Response {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, size::CONTROL_MD), Sense::hover());
    let under = ui.painter().add(egui::Shape::Noop);
    let clear = Rect::from_center_size(egui::pos2(rect.right() - 14.0, rect.center().y), Vec2::splat(20.0));
    let inner = Rect::from_min_max(rect.min + Vec2::new(28.0, 0.0), rect.max - Vec2::new(if text_.is_empty() { space::S8 } else { 28.0 }, 0.0));
    let r = ui.put(inner, egui::TextEdit::singleline(text_).id(id).hint_text(hint).frame(egui::Frame::NONE).vertical_align(egui::Align::Center));
    let st = if r.has_focus() { State::Focus } else if r.hovered() { State::Hover } else { State::Normal };
    let (fill, edge) = match st { State::Focus => (c::BG_INPUT, Stroke::new(1.0, c::FOCUS_RING)), State::Hover => (c::BG_INPUT.blend(c::BG_HOVER), Stroke::new(1.0, c::BORDER_INPUT)), _ => (c::BG_INPUT, Stroke::NONE) };
    ui.painter().set(under, egui::epaint::RectShape::new(rect, CornerRadius::same(radius::SM), fill, edge, StrokeKind::Inside));
    ui.painter().text(egui::pos2(rect.left() + 15.0, rect.center().y), egui::Align2::CENTER_CENTER, egui_phosphor::regular::MAGNIFYING_GLASS, FontId::new(size::ICON, icons_family()), if st == State::Focus { c::TEXT_SECONDARY } else { c::ICON });
    if !text_.is_empty() {
        let x = ui.interact(clear, id.with("limpar"), Sense::click());
        if x.hovered() { ui.painter().rect_filled(clear, CornerRadius::same(radius::XS), c::BG_ACTIVE); }
        ui.painter().text(clear.center(), egui::Align2::CENTER_CENTER, egui_phosphor::regular::X, FontId::new(11.0, icons_family()), if x.hovered() { c::TEXT_PRIMARY } else { c::TEXT_MUTED });
        if x.clicked() { text_.clear(); ui.memory_mut(|m| m.request_focus(id)); }
    }
    r
}
