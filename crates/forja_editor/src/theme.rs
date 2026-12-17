//! Aparencia do editor a partir do design system Brasa (`ds`).
use crate::ds::{fonts, tokens::{color as c, radius, shadow, size, space, text}};
use bevy_egui::egui::{self, Color32, CornerRadius, Shadow, Stroke};

// Nomes antigos das cores, ja com os valores do Brasa. Somem no F1, quando os paineis usarem `ds` direto.
pub const ACCENT: Color32 = c::ACCENT;
pub const GREEN: Color32 = c::SUCCESS;
pub const RED: Color32 = c::DANGER;
pub const YELLOW: Color32 = c::WARNING;
pub const BLUE: Color32 = c::INFO;
pub const BG: Color32 = c::BG_APP;
pub const PANEL: Color32 = c::BG_PANEL;
pub const CARD: Color32 = c::BG_ELEVATED;
pub const TEXT: Color32 = c::TEXT_PRIMARY;
pub const DIM: Color32 = c::TEXT_SECONDARY;

fn drop_shadow((y, blur, pct): (i8, u8, u16)) -> Shadow {
    Shadow { offset: [0, y], blur, spread: 0, color: Color32::from_black_alpha((pct * 255 / 100) as u8) }
}

pub fn apply(ctx: &egui::Context) {
    ctx.set_fonts(fonts::definitions());
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(space::S8, space::S6);
        s.spacing.button_padding = egui::vec2(space::S8, space::S4);
        s.spacing.interact_size.y = size::CONTROL_SM;
        // Barra de rolagem fina e sempre visivel: quem tem mais linhas do que cabe precisa saber.
        s.spacing.scroll = egui::style::ScrollStyle::thin();
        for (k, v) in [(egui::TextStyle::Body, text::BODY), (egui::TextStyle::Button, text::BODY), (egui::TextStyle::Small, text::SMALL)] {
            s.text_styles.insert(k, egui::FontId::proportional(v));
        }
        // Nome fixo da familia: o estilo e gravado agora, mas so e usado depois que as fontes carregam.
        s.text_styles.insert(egui::TextStyle::Heading, egui::FontId::new(text::TITLE, egui::FontFamily::Name(fonts::SEMIBOLD.into())));
        s.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::monospace(text::MONO));
        let v = &mut s.visuals;
        // Laterais e rodape em bg.sidebar; o centro (cena, codigo) pinta bg.app por conta propria.
        v.panel_fill = c::BG_SIDEBAR;
        v.window_fill = c::BG_ELEVATED;
        v.extreme_bg_color = c::BG_INPUT;
        v.faint_bg_color = c::BG_SIDEBAR;
        v.code_bg_color = c::BG_INPUT;
        v.override_text_color = Some(c::TEXT_PRIMARY);
        v.weak_text_color = Some(c::TEXT_MUTED);
        v.warn_fg_color = c::WARNING;
        v.error_fg_color = c::DANGER;
        v.hyperlink_color = c::INFO;
        // Item escolhido (pilulas do egui, texto marcado): azul da marca cheio com texto branco.
        // O egui usa a mesma linha no contorno do campo em foco; os campos do `ds` pintam o foco no azul.
        v.selection.bg_fill = c::BG_SELECTED;
        v.selection.stroke = Stroke::new(1.0, c::ON_SELECTED);
        v.window_stroke = Stroke::new(1.0, c::BORDER_SUBTLE);
        v.window_corner_radius = CornerRadius::same(radius::LG);
        v.menu_corner_radius = CornerRadius::same(radius::MD);
        v.window_shadow = drop_shadow(shadow::DIALOG);
        v.popup_shadow = drop_shadow(shadow::POPOVER);
        // Brasa 2.0: campos e botoes preenchidos, sem contorno. Contorno sutil so com o mouse em cima;
        // no foco o egui usa `selection.stroke` (destaque).
        let r = CornerRadius::same(radius::SM);
        // `bg_fill` pinta campos, chaves e barras; `weak_bg_fill` pinta botoes, que ficam um degrau mais
        // claros que o campo para parecerem clicaveis.
        for (w, fill, button, line) in [
            (&mut v.widgets.inactive, c::BG_INPUT, c::BG_CONTROL, Stroke::NONE),
            (&mut v.widgets.hovered, c::BG_INPUT.blend(c::BG_HOVER), c::BG_CONTROL_HOVER, Stroke::new(1.0, c::BORDER_INPUT)),
            (&mut v.widgets.active, c::BG_INPUT.blend(c::BG_ACTIVE), c::BG_CONTROL.blend(c::BG_ACTIVE), Stroke::new(1.0, c::BORDER_INPUT)),
            (&mut v.widgets.open, c::BG_INPUT.blend(c::BG_HOVER), c::BG_CONTROL_HOVER, Stroke::NONE),
        ] {
            w.bg_fill = fill;
            w.weak_bg_fill = button;
            w.bg_stroke = line;
            w.corner_radius = r;
        }
        // Icones e textos de controle neutros; o hover so clareia.
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, c::TEXT_PRIMARY);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, c::TEXT_PRIMARY);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, c::BORDER_SUBTLE);
        v.widgets.noninteractive.corner_radius = r;
    });
}
