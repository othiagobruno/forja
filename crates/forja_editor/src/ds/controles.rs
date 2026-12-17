//! Controles de valor do Brasa 2.0 para os inspetores (UI_AUDITORIA §3): numero com vírgula e unidade,
//! barra deslizante, lista de escolha e cor. Todos preenchidos, sem contorno; contorno sutil com o mouse
//! em cima e azul da marca no foco. Nada anima e nada pede redesenho: o editor parado fica parado (LEVE).
//!
//! Uso no inspetor (`changed()` so quando o valor muda; `drag_stopped()` fecha o passo de desfazer):
//! ```ignore
//! let r = Slider::new(&mut v, 0.0..=1.0).show(ui);
//! let r = NumberField::new(&mut segundos).unit("s").range(0.0..=60.0).show(ui);
//! let r = Select::new(egui::Id::new(("luz", "forma")), &mut forma, &[("box", "Caixa"), ("sphere", "Esfera")]).show(ui);
//! let r = ColorField::new(&mut hex).show(ui);
//! ```
use super::{fonts::icons_family, tokens::{color as c, radius, size, space, text}, widgets::State};
use bevy_egui::egui::{self, Color32, CornerRadius, FontId, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, Widget, WidgetInfo};
use std::ops::RangeInclusive;

/// Numero no jeito brasileiro: casas fixas e vírgula ("1,50", "-0,35"). Sem "-0,00".
pub fn num(v: f64, decimals: usize) -> String {
    let s = format!("{:.*}", decimals, v);
    let s = if s.trim_start_matches('-').chars().all(|c| c == '0' || c == '.') { s.trim_start_matches('-').to_string() } else { s };
    s.replace('.', ",")
}
/// Le o que a pessoa digitou: aceita vírgula ou ponto, espaços e a unidade no fim ("1,5 s").
pub fn parse_num(s: &str) -> Option<f64> {
    let t: String = s.trim().trim_end_matches(|c: char| c.is_alphabetic() || c == '%' || c == '°' || c.is_whitespace()).replace(',', ".");
    t.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Fundo e contorno de um campo preenchido em cada estado.
fn field_look(st: State) -> (Color32, Stroke) {
    match st {
        State::Hover => (c::BG_INPUT.blend(c::BG_HOVER), Stroke::new(1.0, c::BORDER_INPUT)),
        State::Focus | State::Active => (c::BG_INPUT, Stroke::new(1.0, c::FOCUS_RING)),
        State::Error => (c::BG_INPUT, Stroke::new(1.0, c::DANGER)),
        State::Disabled => (c::BG_INPUT.gamma_multiply(0.6), Stroke::NONE),
        State::Normal => (c::BG_INPUT, Stroke::NONE),
    }
}
fn state(r: &Response, enabled: bool, forced: Option<State>) -> State {
    forced.unwrap_or(if !enabled { State::Disabled } else if r.has_focus() || r.dragged() { State::Focus } else if r.hovered() { State::Hover } else { State::Normal })
}
/// Tira o fundo e o contorno do egui de dentro do campo: quem pinta e o `ds`.
fn bare(ui: &mut Ui) {
    let w = &mut ui.visuals_mut().widgets;
    for s in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] { (s.weak_bg_fill, s.bg_fill, s.bg_stroke) = (Color32::TRANSPARENT, Color32::TRANSPARENT, Stroke::NONE); }
}

/// Campo de numero: arrastar muda, clicar digita. Mono, vírgula, casas fixas e unidade em cinza no fim.
/// `prefix` poe uma letra colorida no comeco (X, Y, Z dos vetores).
pub struct NumberField<'a> {
    value: &'a mut f64, range: Option<RangeInclusive<f64>>, speed: f64, decimals: usize, unit: Option<&'a str>,
    prefix: Option<(&'a str, Color32)>, width: Option<f32>, forced: Option<State>,
}
impl<'a> NumberField<'a> {
    pub fn new(value: &'a mut f64) -> Self { Self { value, range: None, speed: 0.05, decimals: 2, unit: None, prefix: None, width: None, forced: None } }
    pub fn range(mut self, r: RangeInclusive<f64>) -> Self { self.range = Some(r); self }
    /// Quanto o valor anda por pixel arrastado.
    pub fn speed(mut self, s: f64) -> Self { self.speed = s; self }
    /// Casas depois da vírgula (0 para inteiro).
    pub fn decimals(mut self, n: usize) -> Self { self.decimals = n; self }
    /// Unidade mostrada em cinza dentro do campo: "s", "%", "°", "m".
    pub fn unit(mut self, u: &'a str) -> Self { self.unit = Some(u); self }
    pub fn prefix(mut self, letter: &'a str, tint: Color32) -> Self { self.prefix = Some((letter, tint)); self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn force(mut self, s: State) -> Self { self.forced = Some(s); self }
    pub fn show(self, ui: &mut Ui) -> Response { ui.add(self) }
}
impl Widget for NumberField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let w = self.width.unwrap_or_else(|| ui.available_width());
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, size::CONTROL_SM), Sense::hover());
        let under = ui.painter().add(egui::Shape::Noop);
        let enabled = ui.is_enabled() && self.forced != Some(State::Disabled);
        let left = if self.prefix.is_some() { 16.0 } else { space::S8 };
        let unit_w = self.unit.map_or(0.0, |u| ui.painter().layout_no_wrap(u.into(), FontId::proportional(text::CAPTION), c::TEXT_MUTED).size().x + space::S4);
        let inner = Rect::from_min_max(rect.min + Vec2::new(left, 0.0), rect.max - Vec2::new(space::S6 + unit_w, 0.0));
        let decimals = self.decimals;
        let mut d = egui::DragValue::new(self.value).speed(self.speed)
            .custom_formatter(move |v, _| num(v, decimals)).custom_parser(parse_num);
        if let Some(r) = self.range.clone() { d = d.range(r); }
        // Filho sem ocupar espaco no pai: o espaco do campo ja foi reservado acima.
        let mut child = ui.new_child(egui::UiBuilder::new().id_salt("numero").max_rect(inner).layout(egui::Layout::right_to_left(egui::Align::Center)));
        bare(&mut child);
        child.spacing_mut().button_padding.x = 0.0;
        child.style_mut().override_font_id = Some(FontId::monospace(text::MONO));
        let r = child.add_enabled(enabled, d);
        let st = state(&r, enabled, self.forced);
        let (fill, edge) = field_look(st);
        ui.painter().set(under, egui::epaint::RectShape::new(rect, CornerRadius::same(radius::SM), fill, edge, StrokeKind::Inside));
        let p = ui.painter();
        if let Some((l, tint)) = self.prefix { p.text(egui::pos2(rect.left() + 9.0, rect.center().y), egui::Align2::CENTER_CENTER, l, FontId::proportional(text::CAPTION), if enabled { tint } else { c::TEXT_DISABLED }); }
        if let Some(u) = self.unit { p.text(egui::pos2(rect.right() - space::S6, rect.center().y), egui::Align2::RIGHT_CENTER, u, FontId::proportional(text::CAPTION), c::TEXT_MUTED); }
        r
    }
}

/// Barra deslizante para faixas (0 a 1, 0 a 100%): trilho com a parte cheia no azul da marca e o
/// numero editavel a direita. Setas do teclado andam um passo com a barra em foco.
pub struct Slider<'a> { value: &'a mut f64, range: RangeInclusive<f64>, step: Option<f64>, decimals: usize, unit: Option<&'a str>, forced: Option<State> }
impl<'a> Slider<'a> {
    pub fn new(value: &'a mut f64, range: RangeInclusive<f64>) -> Self { Self { value, range, step: None, decimals: 2, unit: None, forced: None } }
    /// Arredonda para multiplos do passo (e o passo das setas). Sem ele, as setas andam 1% da faixa.
    pub fn step(mut self, s: f64) -> Self { self.step = Some(s); self }
    pub fn decimals(mut self, n: usize) -> Self { self.decimals = n; self }
    pub fn unit(mut self, u: &'a str) -> Self { self.unit = Some(u); self }
    pub fn force(mut self, s: State) -> Self { self.forced = Some(s); self }
    pub fn show(self, ui: &mut Ui) -> Response { ui.add(self) }
}
impl Widget for Slider<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let (lo, hi) = (*self.range.start(), *self.range.end());
        let span = (hi - lo).max(f64::EPSILON);
        let snap = |v: f64| { let v = self.step.map_or(v, |s| lo + ((v - lo) / s).round() * s); v.clamp(lo, hi) };
        let enabled = ui.is_enabled() && self.forced != Some(State::Disabled);
        let num_w = 64.0;
        // Larguras exatas: barra + espaco + numero = largura disponivel. Passar disso faz o painel
        // redimensionavel crescer um pouco a cada quadro ate tomar a tela.
        let gap = ui.spacing().item_spacing.x;
        let w = ui.available_width();
        let (rect, mut r) = ui.allocate_exact_size(Vec2::new((w - num_w - gap).max(40.0), size::CONTROL_SM), if enabled { Sense::click_and_drag() } else { Sense::hover() });
        let track = Rect::from_center_size(rect.center(), Vec2::new(rect.width() - 12.0, 4.0));
        let before = *self.value;
        if enabled && (r.dragged() || r.clicked()) && let Some(p) = r.interact_pointer_pos() {
            *self.value = snap(lo + ((p.x - track.left()) / track.width()).clamp(0.0, 1.0) as f64 * span);
        }
        if enabled && r.has_focus() {
            let k = self.step.unwrap_or(span / 100.0);
            let (l, rt) = ui.input(|i| (i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::ArrowDown), i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::ArrowUp)));
            if l { *self.value = snap(*self.value - k); }
            if rt { *self.value = snap(*self.value + k); }
        }
        if *self.value != before { r.mark_changed(); }
        let v = *self.value;
        r.widget_info(|| WidgetInfo::slider(enabled, v, ""));
        let st = self.forced.unwrap_or(if !enabled { State::Disabled } else if r.dragged() { State::Active } else if r.has_focus() { State::Focus } else if r.hovered() { State::Hover } else { State::Normal });
        if ui.is_rect_visible(rect) {
            let t = ((v - lo) / span).clamp(0.0, 1.0) as f32;
            let x = egui::lerp(track.left()..=track.right(), t);
            let p = ui.painter();
            let (fill, knob) = if st == State::Disabled { (c::TEXT_DISABLED, c::TEXT_DISABLED) } else { (if st == State::Hover || st == State::Active { c::ACCENT_HOVER } else { c::ACCENT }, c::ON_ACCENT) };
            p.rect_filled(track, CornerRadius::same(radius::FULL), c::BG_CONTROL);
            p.rect_filled(Rect::from_min_max(track.min, egui::pos2(x, track.max.y)), CornerRadius::same(radius::FULL), fill);
            p.circle(egui::pos2(x, rect.center().y), if st == State::Active { 7.0 } else { 6.0 }, knob, Stroke::new(2.0, fill));
            if st == State::Focus { p.rect_stroke(rect.shrink2(Vec2::new(0.0, 2.0)), CornerRadius::same(radius::SM), Stroke::new(size::FOCUS_WIDTH, c::FOCUS_RING), StrokeKind::Outside); }
        }
        let mut n = NumberField::new(self.value).range(lo..=hi).speed(span / 200.0).decimals(self.decimals).width(num_w);
        if let Some(u) = self.unit { n = n.unit(u); }
        if let Some(s) = self.forced.filter(|s| *s == State::Disabled) { n = n.force(s); }
        let rn = ui.add(n);
        r | rn
    }
}

/// Lista de escolha: campo preenchido com o nome escolhido e a seta; abre as opcoes embaixo.
/// `options`: (valor salvo, nome mostrado). `glyphs` poe um icone parado antes de cada nome (curvas).
pub struct Select<'a> { id: egui::Id, value: &'a mut String, options: &'a [(&'a str, &'a str)], glyphs: Option<&'a [&'a str]>, width: Option<f32> }
impl<'a> Select<'a> {
    /// `id`: nome unico da lista na tela (por exemplo, componente + campo).
    pub fn new(id: impl Into<egui::Id>, value: &'a mut String, options: &'a [(&'a str, &'a str)]) -> Self { Self { id: id.into(), value, options, glyphs: None, width: None } }
    pub fn glyphs(mut self, g: &'a [&'a str]) -> Self { self.glyphs = Some(g); self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn show(self, ui: &mut Ui) -> Response { ui.add(self) }
}
fn caret(ui: &Ui, rect: Rect, _: &egui::style::WidgetVisuals, open: bool) {
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, if open { egui_phosphor::regular::CARET_UP } else { egui_phosphor::regular::CARET_DOWN }, FontId::new(10.0, icons_family()), c::TEXT_MUTED);
}
impl Widget for Select<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let w = self.width.unwrap_or_else(|| ui.available_width());
        let shown = self.options.iter().position(|(v, _)| *v == self.value.as_str());
        let label = shown.map_or(self.value.as_str(), |i| self.options[i].1).to_string();
        let mark = |i: Option<usize>| i.and_then(|i| self.glyphs.and_then(|g| g.get(i)));
        let mut changed = false;
        let mut r = ui.scope(|ui| {
            let v = &mut ui.visuals_mut().widgets;
            for (s, fill) in [(&mut v.inactive, c::BG_INPUT), (&mut v.hovered, c::BG_INPUT.blend(c::BG_HOVER)), (&mut v.active, c::BG_INPUT), (&mut v.open, c::BG_INPUT)] { (s.weak_bg_fill, s.bg_fill) = (fill, fill); }
            v.open.bg_stroke = Stroke::new(1.0, c::FOCUS_RING);
            ui.spacing_mut().interact_size.y = size::CONTROL_SM;
            let text = match mark(shown) { Some(g) => format!("{g}  {label}"), None => label.clone() };
            egui::ComboBox::from_id_salt(self.id)/* largura de fora, ja com a seta */ .width(w).icon(caret).selected_text(text).show_ui(ui, |ui| {
                for (i, (v, name)) in self.options.iter().enumerate() {
                    let item = match mark(Some(i)) { Some(g) => format!("{g}  {name}"), None => name.to_string() };
                    if ui.selectable_label(self.value.as_str() == *v, item).clicked() && self.value.as_str() != *v { *self.value = v.to_string(); changed = true; }
                }
            }).response
        }).inner;
        if changed { r.mark_changed(); }
        r
    }
}

/// Cor: amostra (clique abre o seletor) e o codigo #rrggbb em mono, editavel. Texto que nao e cor fica
/// em vermelho e so vale quando ficar certo.
pub struct ColorField<'a> { hex: &'a mut String }
impl<'a> ColorField<'a> {
    pub fn new(hex: &'a mut String) -> Self { Self { hex } }
    pub fn show(self, ui: &mut Ui) -> Response { ui.add(self) }
}
impl Widget for ColorField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let w = ui.available_width();
        let parsed = forja_core::parse_color(self.hex).unwrap_or([1.0, 0.0, 1.0, 1.0]);
        let mut b = parsed.map(|v| (v * 255.0).round() as u8);
        let mut changed = false;
        let mut r = ui.scope(|ui| {
            ui.spacing_mut().interact_size = Vec2::new(36.0, size::CONTROL_SM);
            let w = &mut ui.visuals_mut().widgets;
            for s in [&mut w.inactive, &mut w.hovered, &mut w.active] { s.bg_stroke = Stroke::new(1.0, c::BORDER_SUBTLE); s.corner_radius = CornerRadius::same(radius::SM); }
            ui.color_edit_button_srgba_unmultiplied(&mut b)
        }).inner;
        if r.changed() {
            *self.hex = if b[3] == 255 { format!("#{:02x}{:02x}{:02x}", b[0], b[1], b[2]) } else { format!("#{:02x}{:02x}{:02x}{:02x}", b[0], b[1], b[2], b[3]) };
            changed = true;
        }
        // Enquanto o texto nao e uma cor valida, ele fica so no campo.
        let id = r.id.with("codigo");
        let mut t: String = ui.data(|d| d.get_temp(id)).filter(|_| !changed).unwrap_or_else(|| self.hex.clone());
        let bad = forja_core::parse_color(&t).is_none();
        // Amostra + espaco + codigo = largura disponivel, nem um pixel a mais (senao o painel cresce).
        let rest = (w - 36.0 - ui.spacing().item_spacing.x).max(60.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(rest, size::CONTROL_SM), Sense::hover());
        let under = ui.painter().add(egui::Shape::Noop);
        let e = ui.put(rect.shrink2(Vec2::new(space::S8, 0.0)), egui::TextEdit::singleline(&mut t).frame(egui::Frame::NONE).font(FontId::monospace(text::MONO)).text_color(if bad { c::DANGER } else { c::TEXT_PRIMARY }).vertical_align(egui::Align::Center));
        let st = if bad { State::Error } else { state(&e, ui.is_enabled(), None) };
        let (fill, edge) = field_look(st);
        ui.painter().set(under, egui::epaint::RectShape::new(rect, CornerRadius::same(radius::SM), fill, edge, StrokeKind::Inside));
        let e = if bad { e.on_hover_text("Use uma cor no formato #rrggbb.") } else { e };
        if e.changed() && !bad { *self.hex = t.clone(); changed = true; }
        if e.has_focus() { ui.data_mut(|d| d.insert_temp(id, t)); } else { ui.data_mut(|d| d.remove::<String>(id)); }
        r = r | e;
        if changed { r.mark_changed(); }
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numero_com_virgula() {
        assert_eq!(num(1.5, 2), "1,50");
        assert_eq!(num(-0.001, 2), "0,00", "sem menos zero");
        assert_eq!(num(-0.35, 2), "-0,35");
        assert_eq!(num(16.666, 1), "16,7");
        assert_eq!(num(3.0, 0), "3");
    }
    #[test]
    fn le_virgula_ponto_e_unidade() {
        assert_eq!(parse_num("1,5"), Some(1.5));
        assert_eq!(parse_num(" 1.5 s"), Some(1.5));
        assert_eq!(parse_num("-0,35"), Some(-0.35));
        assert_eq!(parse_num("80%"), Some(80.0));
        assert_eq!(parse_num("90°"), Some(90.0));
        assert_eq!(parse_num("abc"), None);
        assert_eq!(parse_num(""), None);
    }
    /// Num painel lateral redimensionavel, os campos nao podem passar da largura: se passam 1 px, o
    /// painel cresce 1 px por quadro e toma a tela (bug do inspetor, 17/12).
    #[test]
    fn painel_nao_cresce_sozinho() {
        let ctx = super::super::foto::contexto();
        let (mut a, mut b, mut s, mut h) = (0.4, 1.5, "box".to_string(), "#ff7a3d".to_string());
        let mut widths = vec![];
        for n in 0..40 {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1200.0, 600.0))), time: Some(n as f64 * 0.1), ..Default::default() };
            ctx.run_ui(input, |ui| {
                let r = egui::Panel::right("teste-largura").resizable(true).default_size(300.0).show(ui, |ui| {
                    Slider::new(&mut a, 0.0..=1.0).show(ui);
                    NumberField::new(&mut b).unit("s").show(ui);
                    ui.horizontal(|ui| { NumberField::new(&mut b).prefix("X", c::AXIS[0]).width(80.0).show(ui); });
                    Select::new(egui::Id::new("s"), &mut s, &[("box", "Caixa")]).show(ui);
                    ui.horizontal(|ui| ColorField::new(&mut h).show(ui));
                });
                widths.push(r.response.rect.width());
            }).textures_delta.clear();
        }
        assert!((widths[39] - widths[3]).abs() < 0.5, "o painel cresceu sozinho: {} -> {}", widths[3], widths[39]);
    }
    /// Arrastar e digitar mudam o valor; olhar nao muda (o inspetor so grava no desfazer o que mudou).
    #[test]
    fn olhar_nao_muda_o_valor() {
        let ctx = super::super::foto::contexto();
        let (mut a, mut b, mut s, mut h) = (0.4, 1.5, "box".to_string(), "#ff7a3d".to_string());
        for n in 0..20 {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(300.0, 200.0))), time: Some(n as f64 * 0.1), events: vec![egui::Event::PointerMoved(egui::pos2(10.0 + n as f32 * 14.0, 40.0))], ..Default::default() };
            ctx.run_ui(input, |ui| {
                assert!(!Slider::new(&mut a, 0.0..=1.0).show(ui).changed());
                assert!(!NumberField::new(&mut b).unit("s").show(ui).changed());
                assert!(!Select::new(egui::Id::new("s"), &mut s, &[("box", "Caixa"), ("sphere", "Esfera")]).show(ui).changed());
                assert!(!ColorField::new(&mut h).show(ui).changed());
            }).textures_delta.clear();
        }
        assert_eq!((a, b, s.as_str(), h.as_str()), (0.4, 1.5, "box", "#ff7a3d"));
    }
}
