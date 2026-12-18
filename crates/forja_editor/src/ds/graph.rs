//! Canvas de grafo (DESIGN_UNITY_PARITY.md §0): fundo com grade de pontos, arrastar e zoom, moldura de no, pino,
//! fio e caixa de selecao. Generico: nao sabe o que os nos fazem (shader graph, Animator). Quem usa guarda a
//! [`View`] entre os quadros e desenha os nos dentro de [`canvas`], em coordenadas do grafo.
//!
//! LEVE: nada aqui pede quadro novo; o canvas parado so redesenha com mouse, teclado ou arquivo.
use super::{fonts, icons::icon, tokens::{color as c, radius, size, space, text}};
use bevy_egui::egui::{self, emath::{GuiRounding, TSTransform}, pos2, vec2, Color32, CornerRadius, Id, PointerButton, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder, Vec2};

/// Zoom permitido: 25% a 200%.
pub const ZOOM: std::ops::RangeInclusive<f32> = 0.25..=2.0;
/// Abaixo deste zoom o no mostra so o titulo e a grade some.
pub const COMPACT: f32 = 0.5;
/// Grade e encaixe: a cada 24 de grade, nos encaixam de 8 em 8.
pub const GRID: f32 = 24.0;
pub const SNAP: f32 = 8.0;
pub const HEADER: f32 = 26.0;
pub const ROW: f32 = 22.0;
pub const PIN: f32 = 10.0;

/// Onde o grafo esta na tela: grafo -> tela (escala e deslocamento). Guardar entre quadros.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View { pub to_screen: TSTransform, pub ready: bool }
impl Default for View { fn default() -> View { View { to_screen: TSTransform::IDENTITY, ready: false } } }
impl View {
    pub fn zoom(&self) -> f32 { self.to_screen.scaling }
    /// Enquadra `content` (coordenadas do grafo) na area `screen`, com margem, sem passar de 100%.
    pub fn frame(&mut self, screen: Rect, content: Rect) {
        if !content.is_finite() || screen.width() < 1.0 { return; }
        let m = content.expand(space::S32);
        let z = (screen.width() / m.width()).min(screen.height() / m.height()).clamp(*ZOOM.start(), 1.0);
        self.to_screen = TSTransform::from_translation(screen.center().to_vec2() - m.center().to_vec2() * z) * TSTransform::from_scaling(z);
        self.ready = true;
    }
    /// Volta a 100% em volta do ponto `around` (tela).
    pub fn reset_zoom(&mut self, around: Pos2) { self.zoom_by(1.0 / self.zoom(), around); }
    fn zoom_by(&mut self, k: f32, around: Pos2) {
        let k = k.clamp(ZOOM.start() / self.zoom(), ZOOM.end() / self.zoom());
        let p = self.to_screen.inverse() * around;
        self.to_screen = self.to_screen * TSTransform::from_translation(p.to_vec2()) * TSTransform::from_scaling(k) * TSTransform::from_translation(-p.to_vec2());
    }
}

/// O que o canvas viu neste quadro.
pub struct Canvas {
    /// Area na tela.
    pub rect: Rect,
    /// Fundo: clique solta a selecao, clique direito abre o menu.
    pub background: Response,
    /// Mouse em coordenadas do grafo (se esta em cima do canvas).
    pub pointer: Option<Pos2>,
    /// Caixa de selecao sendo puxada, e a caixa solta neste quadro (coordenadas do grafo).
    pub selecting: Option<Rect>,
    pub selected_box: Option<Rect>,
    /// Shift segurado (selecao soma).
    pub add: bool,
    pub zoom: f32,
    to_screen: TSTransform,
}
impl Canvas {
    pub fn compact(&self) -> bool { self.zoom < COMPACT }
    /// Ponto do grafo na tela.
    pub fn screen(&self, p: Pos2) -> Pos2 { self.to_screen * p }
    /// Ponto da tela no grafo.
    pub fn graph(&self, p: Pos2) -> Pos2 { self.to_screen.inverse() * p }
}

/// Encaixa na grade de 8 (com ⌘ segurado o no anda livre).
pub fn snap(p: Pos2, free: bool) -> Pos2 { if free { p } else { pos2((p.x / SNAP).round() * SNAP, (p.y / SNAP).round() * SNAP) } }

/// Canvas: fundo e grade, arrastar (dois dedos, botao do meio ou Espaco + arrastar), zoom (pinça ou ⌘ + rolar, em
/// volta do mouse), caixa de selecao no fundo, e o chip de zoom no canto (clique volta a 100%). `body` desenha
/// em coordenadas do grafo.
pub fn canvas<R>(ui: &mut Ui, id: Id, view: &mut View, body: impl FnOnce(&mut Ui, &Canvas) -> R) -> (Canvas, R) {
    let (rect, _) = ui.allocate_exact_size(ui.available_size_before_wrap(), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0, c::BG_APP);
    if !view.ready { view.to_screen = TSTransform::from_translation(rect.center().to_vec2()); view.ready = true; }

    let layer = egui::LayerId::new(ui.layer_id().order, id.with("camada"));
    ui.ctx().set_sublayer(ui.layer_id(), layer);
    let mut inner = ui.new_child(UiBuilder::new().layer_id(layer).max_rect(Rect::from_min_size(Pos2::ZERO, Vec2::splat(1.0e6))).sense(Sense::click_and_drag()));
    let mut background = inner.response();

    // Arrastar e zoom (com o transform do quadro anterior: o fundo e a interacao dele sao de antes).
    let space_down = ui.input(|i| i.key_down(egui::Key::Space)) && !ui.ctx().egui_wants_keyboard_input();
    let hovered = ui.rect_contains_pointer(rect);
    let pan_drag = background.dragged_by(PointerButton::Middle) || (space_down && background.dragged_by(PointerButton::Primary));
    if pan_drag {
        view.to_screen.translation += background.drag_delta() * view.zoom();
        background.mark_changed();
    }
    if hovered {
        let (zoom, scroll, at) = ui.input(|i| (i.zoom_delta(), i.smooth_scroll_delta(), i.pointer.latest_pos()));
        if zoom != 1.0 && let Some(at) = at { view.zoom_by(zoom, at); }
        if scroll != Vec2::ZERO { view.to_screen.translation += scroll; }
    }
    let to_screen = view.to_screen;
    let zoom = view.zoom();

    // Grade de pontos, 1 px branco 6% a cada 24 (some abaixo de 50%).
    if zoom >= COMPACT {
        let step = GRID * zoom;
        let o = to_screen * Pos2::ZERO;
        let dot = Color32::from_white_alpha(15);
        let x0 = rect.left() + (o.x - rect.left()).rem_euclid(step);
        let y0 = rect.top() + (o.y - rect.top()).rem_euclid(step);
        let mut y = y0;
        while y < rect.bottom() {
            let mut x = x0;
            while x < rect.right() { painter.rect_filled(Rect::from_center_size(pos2(x, y), Vec2::splat(1.0)), 0, dot); x += step; }
            y += step;
        }
    }

    inner.set_clip_rect(to_screen.inverse() * rect);
    ui.ctx().set_transform_layer(layer, to_screen);
    let pointer = ui.input(|i| i.pointer.latest_pos()).filter(|p| rect.contains(*p)).map(|p| to_screen.inverse() * p);
    // Caixa de selecao: arrastar o fundo com o botao principal, sem Espaco.
    let box_id = id.with("caixa");
    let mut selecting = None;
    let mut selected_box = None;
    if background.drag_started_by(PointerButton::Primary) && !space_down && let Some(p) = background.interact_pointer_pos() { ui.data_mut(|d| d.insert_temp(box_id, p)); }
    if let Some(start) = ui.data(|d| d.get_temp::<Pos2>(box_id)) {
        let now = background.interact_pointer_pos().or(pointer).unwrap_or(start);
        let r = Rect::from_two_pos(start, now);
        if background.drag_stopped() || !ui.input(|i| i.pointer.primary_down()) {
            ui.data_mut(|d| d.remove::<Pos2>(box_id));
            selected_box = Some(r);
        } else { selecting = Some(r); }
    }
    let cv = Canvas { rect, background, pointer, selecting, selected_box, add: ui.input(|i| i.modifiers.shift), zoom, to_screen };
    let out = body(&mut inner, &cv);
    if let Some(r) = cv.selecting {
        inner.painter().rect(r, 0, c::ACCENT.gamma_multiply(0.1), Stroke::new(1.0 / zoom, c::ACCENT), StrokeKind::Inside);
    }
    inner.expand_to_include_rect((to_screen.inverse() * rect).round_ui());

    // Chip de zoom: canto de baixo a direita, clique volta a 100%.
    let label = format!("{}%", (zoom * 100.0).round());
    let galley = ui.painter().layout_no_wrap(label, egui::FontId::monospace(text::CAPTION), c::TEXT_SECONDARY);
    let chip = Rect::from_min_size(rect.right_bottom() - galley.size() - vec2(space::S12 + space::S8, space::S12 + space::S4), galley.size() + vec2(space::S8 * 2.0, space::S4 * 2.0));
    let r = ui.interact(chip, id.with("zoom"), Sense::click());
    painter.rect_filled(chip, radius::XS, c::BG_ELEVATED.gamma_multiply(0.9));
    painter.galley(chip.min + vec2(space::S8, space::S4), galley, c::TEXT_SECONDARY);
    if r.clicked() { view.reset_zoom(rect.center()); }
    (cv, out)
}

/// Como o no aparece.
#[derive(Clone, Copy)]
pub struct NodeLook<'a> {
    pub title: &'a str,
    pub icon: &'a str,
    pub width: f32,
    pub selected: bool,
    pub focused: bool,
    /// Mensagem de erro: borda vermelha e chip embaixo.
    pub error: Option<&'a str>,
    /// Nao muda o resultado: 55% de opacidade.
    pub dim: bool,
}

/// Lado de um pino.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side { In, Out }

/// Como o pino aparece.
#[derive(Clone, Copy, Debug)]
pub struct PinLook {
    pub color: Color32,
    /// Quadrado (textura) em vez de circulo.
    pub square: bool,
    /// Com fio: cheio; sem fio: anel.
    pub wired: bool,
    /// Enquanto um fio e puxado: `Some(true)` aceita (cresce com anel de foco), `Some(false)` nao (30%).
    pub accepts: Option<bool>,
}

/// Um pino desenhado: centro na tela do grafo e a resposta (arrastar puxa fio).
pub struct Pin { pub center: Pos2, pub response: Response }

/// Corpo do no: linhas de pinos.
pub struct Body<'u> { pub ui: &'u mut Ui, left: f32, right: f32, header_mid: f32, compact: bool, id: Id, pub pins: Vec<Pin> }
impl Body<'_> {
    pub fn compact(&self) -> bool { self.compact }
    /// Linha com pino: entrada (pino a esquerda, rotulo e `extra` depois) ou saida (rotulo a direita).
    /// No modo compacto a linha nao aparece; o pino fica no meio do titulo.
    pub fn pin(&mut self, side: Side, key: &str, label: &str, look: PinLook, extra: impl FnOnce(&mut Ui)) -> &Pin {
        let x = if side == Side::In { self.left } else { self.right };
        let y = if self.compact { self.header_mid } else {
            let (row, _) = self.ui.allocate_exact_size(vec2(self.ui.available_width(), ROW), Sense::hover());
            let font = egui::FontId::proportional(text::SMALL);
            let mut child = self.ui.new_child(UiBuilder::new().max_rect(row.shrink2(vec2(space::S12, 1.0))).layout(if side == Side::In { egui::Layout::left_to_right(egui::Align::Center) } else { egui::Layout::right_to_left(egui::Align::Center) }));
            child.spacing_mut().item_spacing.x = space::S6;
            child.label(egui::RichText::new(label).font(font).color(c::TEXT_SECONDARY));
            if side == Side::In { extra(&mut child); }
            row.center().y
        };
        let center = pos2(x, y);
        let r = self.ui.interact(Rect::from_center_size(center, Vec2::splat(PIN + 6.0)), self.id.with((key, side == Side::In)), Sense::click_and_drag());
        draw_pin(self.ui, center, look, r.hovered());
        self.pins.push(Pin { center, response: r });
        self.pins.last().unwrap()
    }
}

fn draw_pin(ui: &Ui, center: Pos2, look: PinLook, hover: bool) {
    let p = ui.painter();
    let grow = look.accepts == Some(true);
    let col = if look.accepts == Some(false) { look.color.gamma_multiply(0.3) } else { look.color };
    let d = if grow { PIN + 2.0 } else { PIN };
    let r = Rect::from_center_size(center, Vec2::splat(d));
    let fill = if look.wired { col } else { c::BG_ELEVATED };
    let line = Stroke::new(1.5, col);
    if look.square { p.rect(r, 2, fill, line, StrokeKind::Inside); } else { p.circle(center, d / 2.0, fill, line); }
    if grow || hover {
        let ring = if grow { c::FOCUS_RING } else { c::TEXT_PRIMARY };
        let rr = r.expand(2.0 + 1.0);
        if look.square { p.rect_stroke(rr, 4, Stroke::new(2.0, ring), StrokeKind::Middle); } else { p.circle_stroke(center, rr.width() / 2.0, Stroke::new(2.0, ring)); }
    }
}

/// O que o no devolveu.
pub struct NodeOut<R> {
    pub rect: Rect,
    /// Titulo: arrastar move o no, clique seleciona.
    pub header: Response,
    pub inner: R,
}

/// Um no em `pos` (canto de cima, coordenadas do grafo). `body` poe as linhas de pinos e campos.
pub fn node<R>(ui: &mut Ui, cv: &Canvas, id: Id, pos: Pos2, look: NodeLook, body: impl FnOnce(&mut Body) -> R) -> NodeOut<R> {
    let compact = cv.compact();
    let bg = ui.painter().add(Shape::Noop);
    let max = Rect::from_min_size(pos, vec2(look.width, 4000.0));
    let mut child = ui.new_child(UiBuilder::new().id_salt(id).max_rect(max).layout(egui::Layout::top_down(egui::Align::Min)));
    if look.dim { child.multiply_opacity(0.55); }
    child.spacing_mut().item_spacing = Vec2::ZERO;
    // Titulo: icone 12 + nome 12 semibold, uma linha com "…".
    let (head, _) = child.allocate_exact_size(vec2(look.width, HEADER), Sense::hover());
    let header = ui.interact(head, id.with("titulo"), Sense::click_and_drag());
    {
        let mut h = child.new_child(UiBuilder::new().max_rect(head.shrink2(vec2(space::S8, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
        h.spacing_mut().item_spacing.x = space::S6;
        h.label(icon(look.icon).size(12.0).color(c::ICON));
        h.add(egui::Label::new(egui::RichText::new(look.title).font(fonts::semibold(text::SMALL)).color(c::TEXT_PRIMARY)).truncate());
    }
    let mut b = Body { ui: &mut child, left: pos.x, right: pos.x + look.width, header_mid: head.center().y, compact, id, pins: vec![] };
    if !compact { b.ui.add_space(space::S4); }
    let inner = body(&mut b);
    if !compact { b.ui.add_space(space::S4); }
    let rect = Rect::from_min_max(pos, pos2(pos.x + look.width, child.min_rect().bottom().max(head.bottom())));
    // Fundo: titulo BG_CONTROL, corpo BG_ELEVATED, borda pelo estado.
    let p = child.painter();
    let r8 = CornerRadius::same(radius::MD);
    let mut shapes = vec![
        Shape::rect_filled(rect, r8, c::BG_ELEVATED),
        Shape::rect_filled(head, CornerRadius { nw: radius::MD, ne: radius::MD, sw: 0, se: 0 }, c::BG_CONTROL),
    ];
    let hover = header.hovered() || ui.rect_contains_pointer(rect) && !compact && cv.selecting.is_none();
    let border = if look.error.is_some() { Stroke::new(1.5, c::DANGER) } else if look.selected { Stroke::new(2.0, c::ACCENT) } else if hover { Stroke::new(1.0, c::BORDER_STRONG) } else { Stroke::new(1.0, c::BORDER_DEFAULT) };
    shapes.push(Shape::rect_stroke(rect, r8, border, StrokeKind::Inside));
    if look.focused { shapes.push(Shape::rect_stroke(rect.expand(size::FOCUS_GAP + 1.0), CornerRadius::same(radius::MD + 3), Stroke::new(size::FOCUS_WIDTH, c::FOCUS_RING), StrokeKind::Middle)); }
    let opacity = if look.dim { 0.55 } else { 1.0 };
    let shapes: Vec<Shape> = shapes.into_iter().map(|mut s| { if opacity < 1.0 { fade(&mut s, opacity); } s }).collect();
    p.set(bg, Shape::Vec(shapes));
    // Chip de erro embaixo do no: uma linha, texto inteiro na dica.
    if let Some(e) = look.error && !compact {
        let font = egui::FontId::proportional(text::CAPTION);
        let max_w = look.width.max(200.0);
        let first = e.lines().next().unwrap_or(e);
        let g = ui.painter().layout(first.to_string(), font, c::TEXT_PRIMARY, max_w - space::S12);
        let chip = Rect::from_min_size(pos2(rect.left(), rect.bottom() + space::S6), vec2(g.size().x.min(max_w - space::S12) + space::S12, g.size().y.min(32.0) + space::S6));
        ui.painter().rect_filled(chip, radius::XS, c::DANGER.gamma_multiply(0.18));
        ui.painter().with_clip_rect(chip).galley(chip.min + vec2(space::S6, space::S4 - 1.0), g, c::TEXT_PRIMARY);
        ui.interact(chip, id.with("erro"), Sense::hover()).on_hover_text(e);
    }
    NodeOut { rect, header, inner }
}

fn fade(s: &mut Shape, k: f32) {
    match s {
        Shape::Rect(r) => { r.fill = r.fill.gamma_multiply(k); r.stroke.color = r.stroke.color.gamma_multiply(k); }
        Shape::Vec(v) => for x in v { fade(x, k) },
        _ => {}
    }
}

/// Fio de `a` (saida) ate `b` (entrada): curva de 2 px com alcas horizontais de max(40, metade da distancia).
pub fn wire(a: Pos2, b: Pos2, color: Color32, width: f32) -> Shape {
    let h = ((b.x - a.x).abs() * 0.5).max(40.0);
    Shape::CubicBezier(egui::epaint::CubicBezierShape::from_points_stroke([a, a + vec2(h, 0.0), b - vec2(h, 0.0), b], false, Color32::TRANSPARENT, Stroke::new(width, color)))
}

/// Lugar reservado embaixo dos nos para os fios: chame antes dos nos e preencha depois com [`set_wires`].
pub fn wires_slot(ui: &Ui) -> egui::layers::ShapeIdx { ui.painter().add(Shape::Noop) }
pub fn set_wires(ui: &Ui, slot: egui::layers::ShapeIdx, wires: Vec<Shape>) { ui.painter().set(slot, Shape::Vec(wires)); }

/// Pilula de dica (grafo vazio): 24 abaixo dos nos, ou 32 acima da base do canvas se nao couber; nunca em cima de
/// um no (`nodes` em coordenadas do grafo). Fica no grafo: com zoom, cresce junto.
pub fn hint(ui: &Ui, cv: &Canvas, t: &str, nodes: &[Rect]) {
    let g = ui.painter().layout_no_wrap(t.to_string(), egui::FontId::proportional(text::SMALL), c::TEXT_SECONDARY);
    let size = g.size() + vec2(space::S16 * 2.0, space::S8 * 2.0);
    let x = cv.graph(cv.rect.center()).x;
    let below = nodes.iter().map(|r| r.bottom()).fold(f32::NEG_INFINITY, f32::max);
    let floor = cv.graph(pos2(cv.rect.center().x, cv.rect.bottom() - space::S32)).y - size.y / 2.0;
    let y = if below.is_finite() { (below + space::S24 + size.y / 2.0).min(floor) } else { cv.graph(cv.rect.center()).y };
    let r = Rect::from_center_size(pos2(x, y), size);
    if nodes.iter().any(|n| n.intersects(r)) { return; }
    ui.painter().rect_filled(r, CornerRadius::same(radius::FULL), c::BG_ELEVATED.gamma_multiply(0.9));
    ui.painter().galley(r.center() - g.size() / 2.0, g, c::TEXT_SECONDARY);
}

/// Caixa de marcar legivel sobre o fundo do no: 14, fundo `BG_INPUT` e borda `BORDER_STRONG`; marcada, `ACCENT` com
/// o check branco; foco `FOCUS_RING`; desligada a 40%.
pub fn checkbox(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let font = egui::FontId::proportional(text::SMALL);
    let g = ui.painter().layout_no_wrap(label.to_string(), font, c::TEXT_SECONDARY);
    let (rect, mut r) = ui.allocate_exact_size(vec2(14.0 + space::S8 + g.size().x, ROW.max(g.size().y)), Sense::click());
    if r.clicked() && ui.is_enabled() { *on = !*on; r.mark_changed(); }
    let k = if ui.is_enabled() { 1.0 } else { 0.4 };
    let b = Rect::from_center_size(pos2(rect.left() + 7.0, rect.center().y), Vec2::splat(14.0));
    let p = ui.painter();
    if *on {
        p.rect_filled(b, radius::XS, c::ACCENT.gamma_multiply(k));
        let pts = [pos2(b.left() + 3.0, b.center().y), pos2(b.left() + 6.0, b.bottom() - 4.0), pos2(b.right() - 3.0, b.top() + 4.0)];
        p.line(pts.to_vec(), Stroke::new(1.6, c::ON_ACCENT.gamma_multiply(k)));
    } else {
        p.rect(b, radius::XS, c::BG_INPUT.gamma_multiply(k), Stroke::new(1.0, (if r.hovered() { c::TEXT_PRIMARY } else { c::BORDER_STRONG }).gamma_multiply(k)), StrokeKind::Inside);
    }
    if r.has_focus() { p.rect_stroke(b.expand(size::FOCUS_GAP + 1.0), radius::XS + 3, Stroke::new(size::FOCUS_WIDTH, c::FOCUS_RING), StrokeKind::Middle); }
    p.galley(pos2(b.right() + space::S8, rect.center().y - g.size().y / 2.0), g, c::TEXT_SECONDARY.gamma_multiply(k));
    r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *on, label));
    r
}

/// Exemplo para a galeria (`--galeria`): nos normal, escolhido, com erro e sem uso, pinos de cada tipo e um fio.
pub fn demo(ui: &mut Ui) {
    use super::tokens::color::port;
    use egui_phosphor::regular as ph;
    let id = Id::new("galeria-grafo");
    let mut view = ui.data(|d| d.get_temp::<View>(id)).unwrap_or_default();
    ui.allocate_ui(vec2(760.0, 260.0), |ui| {
        ui.set_min_size(vec2(760.0, 260.0));
        let _ = canvas(ui, id, &mut view, |ui, cv| {
            let slot = wires_slot(ui);
            let pin = |color, square, wired| PinLook { color, square, wired, accepts: None };
            let look = |title, icon, selected, error, dim| NodeLook { title, icon, width: 168.0, selected, focused: false, error, dim };
            let a = node(ui, cv, id.with(1), pos2(-340.0, -90.0), look("Normal", ph::SIGN_IN, false, None, false), |b| b.pin(Side::Out, "o", "valor", pin(port::NUMBER, false, true), |_| {}).center);
            let b = node(ui, cv, id.with(2), pos2(-100.0, -110.0), look("Escolhido", ph::MATH_OPERATIONS, true, None, false), |b| {
                let i = b.pin(Side::In, "a", "a", pin(port::NUMBER, false, true), |_| {}).center;
                b.pin(Side::In, "b", "vetor 2", pin(port::VEC2, false, false), |_| {});
                b.pin(Side::In, "c", "vetor 3", pin(port::VEC3, false, false), |_| {});
                b.pin(Side::In, "t", "textura", pin(port::TEXTURE, true, false), |_| {});
                b.pin(Side::Out, "o", "cor", pin(port::COLOR, false, false), |_| {});
                i
            });
            node(ui, cv, id.with(3), pos2(140.0, -110.0), look("Com erro", ph::WAVES, false, Some("Mensagem de erro em uma linha"), false), |b| { b.pin(Side::In, "a", "a", pin(port::NUMBER, false, false), |_| {}); });
            node(ui, cv, id.with(4), pos2(140.0, 20.0), look("Sem uso", ph::HASH, false, None, true), |b| { b.pin(Side::Out, "o", "valor", pin(port::NUMBER, false, false), |_| {}); });
            set_wires(ui, slot, vec![wire(a.inner, b.inner, port::NUMBER, 2.0)]);
        });
    });
    ui.data_mut(|d| d.insert_temp(id, view));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enquadrar_cabe_e_nao_passa_de_100() {
        let mut v = View::default();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 400.0));
        v.frame(screen, Rect::from_min_size(pos2(1000.0, 1000.0), vec2(100.0, 50.0)));
        assert_eq!(v.zoom(), 1.0, "pouco conteudo: fica em 100%");
        assert!((v.to_screen * pos2(1050.0, 1025.0)).distance(screen.center()) < 0.01, "centralizado");
        v.frame(screen, Rect::from_min_size(pos2(0.0, 0.0), vec2(4000.0, 300.0)));
        assert!(v.zoom() < 0.25 + 1e-6, "muito largo: no minimo 25%");
        v.reset_zoom(screen.center());
        assert_eq!(v.zoom(), 1.0);
        assert_eq!(snap(pos2(13.0, -5.0), false), pos2(16.0, -8.0));
        assert_eq!(snap(pos2(13.0, -5.0), true), pos2(13.0, -5.0));
    }
}
