//! Dialogo (modal) e formulario do Brasa 2.0: um jeito so de pedir dados a pessoa.
//! ```text
//! ┌──────────────────────────────────────────┐
//! │ [ic]  Titulo                           × │  cabecalho
//! │       linha de apoio                     │
//! ├──────────────────────────────────────────┤
//! │ Rotulo                                   │  corpo: rotulo em cima do campo,
//! │ [ campo                                ] │  ajuda ou erro embaixo, 16 px entre campos
//! │ ajuda                                    │
//! ├──────────────────────────────────────────┤
//! │                     Cancelar  [ Salvar ] │  rodape: fundo do painel, acao principal a direita
//! └──────────────────────────────────────────┘
//! ```
//! Esc, o × e o clique fora fecham. Parado, nada se mexe (LEVE).
use super::{fonts::{icons_family, semibold}, icons, paint, textos::comum, tokens::{color as c, radius, shadow, space, text}, widgets::{Size, icon_button}};
use bevy_egui::egui::{self, Align, Align2, Color32, CornerRadius, FontId, Layout, Margin, Rect, RichText, Sense, Stroke, Ui, Vec2};

/// Margem lateral do dialogo; o rodape usa para chegar ate as bordas.
const PAD: f32 = space::S20;

/// Cor do azulejo do icone do cabecalho.
#[derive(Clone, Copy, PartialEq)]
pub enum Mood { Accent, Danger }

pub struct Dialog<'a> { id: egui::Id, title: &'a str, glyph: Option<&'a str>, lead: Option<&'a str>, width: f32, mood: Mood }
pub struct Shown<R> { pub inner: R, pub close: bool }

impl<'a> Dialog<'a> {
    pub fn new(id: impl Into<egui::Id>, title: &'a str) -> Self { Self { id: id.into(), title, glyph: None, lead: None, width: 440.0, mood: Mood::Accent } }
    /// Icone no azulejo do cabecalho.
    pub fn glyph(mut self, g: &'a str) -> Self { self.glyph = Some(g); self }
    /// Linha de apoio embaixo do titulo.
    pub fn lead(mut self, t: &'a str) -> Self { self.lead = Some(t); self }
    pub fn width(mut self, w: f32) -> Self { self.width = w; self }
    /// Para confirmar algo que apaga ou desfaz: azulejo vermelho.
    pub fn danger(mut self) -> Self { self.mood = Mood::Danger; self }

    /// Desenha o dialogo. O corpo termina com `footer` para os botoes.
    pub fn show<R>(self, ctx: &egui::Context, body: impl FnOnce(&mut Ui) -> R) -> Shown<R> {
        let (y, blur, a) = shadow::DIALOG;
        let frame = egui::Frame::new().fill(c::BG_ELEVATED).corner_radius(radius::LG).stroke(Stroke::new(1.0, c::BORDER_DEFAULT))
            .shadow(egui::Shadow { offset: [0, y], blur, spread: 0, color: Color32::from_black_alpha((a * 255 / 100) as u8) });
        let mut x = false;
        let m = egui::Modal::new(self.id).frame(frame).backdrop_color(Color32::from_black_alpha(150)).show(ctx, |ui| {
            ui.set_width(self.width);
            ui.spacing_mut().item_spacing.y = 0.0;
            egui::Frame::new().inner_margin(Margin { left: PAD as i8, right: space::S12 as i8, top: space::S16 as i8, bottom: space::S16 as i8 }).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = space::S12;
                    if let Some(g) = self.glyph {
                        let (tile, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                        let (top, bottom) = match self.mood { Mood::Accent => (Color32::from_rgb(0x4A, 0x86, 0xF5), c::ACCENT), Mood::Danger => (Color32::from_rgb(0xF0, 0x60, 0x5A), c::DANGER) };
                        paint::gradient(ui.painter(), tile, radius::MD as f32, top, bottom);
                        ui.painter().text(tile.center(), Align2::CENTER_CENTER, g, FontId::new(17.0, icons_family()), Color32::WHITE);
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = space::S2;
                        if self.lead.is_none() { ui.add_space(space::S8); }
                        ui.label(RichText::new(self.title).font(semibold(15.0)).color(c::TEXT_PRIMARY));
                        if let Some(l) = self.lead { ui.add(egui::Label::new(RichText::new(l).size(text::SMALL).color(c::TEXT_MUTED)).truncate()); }
                    });
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| { x = ui.add(icon_button(icons::CLOSE, comum::FECHAR.get()).size(Size::Sm)).clicked(); });
                });
            });
            hairline(ui);
            egui::Frame::new().inner_margin(Margin { left: PAD as i8, right: PAD as i8, top: space::S20 as i8, bottom: 0 }).show(ui, body).inner
        });
        let close = x || m.should_close();
        Shown { inner: m.inner, close }
    }
}

/// Linha fina de lado a lado.
fn hairline(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(r.x_range(), r.center().y, Stroke::new(1.0, c::BORDER_SUBTLE));
}

/// Rodape do dialogo, ate as bordas, com os botoes alinhados a direita. Adicione primeiro a acao
/// principal (fica na ponta direita) e depois Cancelar.
pub fn footer<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.add_space(space::S4);
    let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 56.0), Sense::hover());
    let full = Rect::from_min_max(egui::pos2(row.left() - PAD, row.top()), egui::pos2(row.right() + PAD, row.bottom()));
    let r = radius::LG - 1;
    ui.painter().rect_filled(full, CornerRadius { nw: 0, ne: 0, sw: r, se: r }, c::BG_PANEL);
    ui.painter().hline(full.x_range(), full.top(), Stroke::new(1.0, c::BORDER_SUBTLE));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(row).layout(Layout::right_to_left(Align::Center)));
    child.spacing_mut().item_spacing.x = space::S8;
    add(&mut child)
}

/// O que aparece embaixo do campo.
#[derive(Clone, Copy)]
pub enum Note<'a> { None, Help(&'a str), Error(&'a str) }
impl<'a> Note<'a> {
    /// Erro quando houver; senao a ajuda.
    pub fn pick(error: Option<&'a str>, help: Option<&'a str>) -> Self {
        match (error, help) { (Some(e), _) => Note::Error(e), (None, Some(h)) => Note::Help(h), _ => Note::None }
    }
}

/// Campo do formulario: rotulo em cima, o controle, ajuda ou erro embaixo e 16 px ate o proximo.
pub fn field<R>(ui: &mut Ui, label: &str, note: Note, body: impl FnOnce(&mut Ui) -> R) -> R {
    ui.label(RichText::new(label).size(text::SMALL).color(c::TEXT_SECONDARY));
    ui.add_space(space::S6);
    let r = body(ui);
    match note {
        Note::None => {}
        Note::Help(t) => { ui.add_space(space::S6); ui.add(egui::Label::new(RichText::new(t).size(text::SMALL).color(c::TEXT_MUTED)).wrap()); }
        Note::Error(t) => {
            ui.add_space(space::S6);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = space::S4;
                ui.label(RichText::new(icons::WARNING_CIRCLE).font(FontId::new(12.0, icons_family())).color(c::DANGER));
                ui.label(RichText::new(t).size(text::SMALL).color(c::DANGER));
            });
        }
    }
    ui.add_space(space::S16);
    r
}

/// Dois campos lado a lado; `left` e a fracao da largura do primeiro (0,5 = metade).
pub fn pair(ui: &mut Ui, left: f32, a: impl FnOnce(&mut Ui), b: impl FnOnce(&mut Ui)) {
    let gap = space::S12;
    let w = ui.available_width() - gap;
    let (wa, wb) = ((w * left).floor(), w - (w * left).floor());
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.allocate_ui_with_layout(Vec2::new(wa, 0.0), Layout::top_down(Align::Min), |ui| { ui.set_width(wa); ui.spacing_mut().item_spacing.y = 0.0; a(ui) });
        ui.add_space(gap);
        ui.allocate_ui_with_layout(Vec2::new(wb, 0.0), Layout::top_down(Align::Min), |ui| { ui.set_width(wb); ui.spacing_mut().item_spacing.y = 0.0; b(ui) });
    });
}

/// Linha com titulo e ajuda a esquerda e a chave liga/desliga a direita. Devolve se mudou.
pub fn switch_row(ui: &mut Ui, title: &str, help: Option<&str>, on: &mut bool) -> bool {
    let mut changed = false;
    ui.horizontal_top(|ui| {
        let w = ui.available_width() - 28.0 - space::S16;
        ui.allocate_ui_with_layout(Vec2::new(w, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(w);
            ui.spacing_mut().item_spacing.y = space::S2;
            ui.label(RichText::new(title).color(c::TEXT_PRIMARY));
            if let Some(h) = help { ui.add(egui::Label::new(RichText::new(h).size(text::SMALL).color(c::TEXT_MUTED)).wrap()); }
        });
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| { ui.add_space(0.0); changed = ui.add(super::fields::Switch::new(on, title)).changed(); });
    });
    ui.add_space(space::S16);
    changed
}

/// Titulo da pagina de um dialogo com navegacao (Configuracoes): 15 px e a linha de apoio.
pub fn page_title(ui: &mut Ui, title: &str, lead: Option<&str>) {
    ui.label(RichText::new(title).font(semibold(15.0)).color(c::TEXT_PRIMARY));
    if let Some(l) = lead { ui.add_space(space::S4); ui.add(egui::Label::new(RichText::new(l).size(text::SMALL).color(c::TEXT_MUTED)).wrap()); }
    ui.add_space(space::S20);
}

/// Subtitulo dentro da pagina (grupo de campos), com uma linha fina em cima.
pub fn group(ui: &mut Ui, title: &str) {
    ui.add_space(space::S4);
    hairline(ui);
    ui.add_space(space::S16);
    super::fields::section(ui, title);
    ui.add_space(space::S12);
}
