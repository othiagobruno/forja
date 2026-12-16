use bevy_egui::egui::{self, Color32, CornerRadius, Stroke};
use std::sync::Arc;

pub const ACCENT: Color32 = Color32::from_rgb(255, 122, 61);
pub const GREEN: Color32 = Color32::from_rgb(74, 201, 126);
pub const RED: Color32 = Color32::from_rgb(240, 92, 92);
pub const YELLOW: Color32 = Color32::from_rgb(240, 190, 80);
pub const BLUE: Color32 = Color32::from_rgb(96, 160, 255);
pub const BG: Color32 = Color32::from_rgb(19, 21, 26);
pub const PANEL: Color32 = Color32::from_rgb(27, 30, 37);
pub const CARD: Color32 = Color32::from_rgb(36, 40, 49);
pub const LINE: Color32 = Color32::from_rgb(48, 53, 64);
pub const TEXT: Color32 = Color32::from_rgb(222, 226, 233);
pub const DIM: Color32 = Color32::from_rgb(138, 146, 160);

pub fn apply(ctx: &egui::Context) {
    // A fonte do sistema deixa o app com cara de app de Mac. Sem ela, fica a do egui.
    if let Ok(b) = std::fs::read("/System/Library/Fonts/SFNS.ttf") {
        let mut f = egui::FontDefinitions::default();
        f.font_data.insert("sf".into(), Arc::new(egui::FontData::from_owned(b)));
        f.families.get_mut(&egui::FontFamily::Proportional).unwrap().insert(0, "sf".into());
        ctx.set_fonts(f);
    }
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.spacing.interact_size.y = 24.0;
        for (k, v) in [(egui::TextStyle::Body, 13.0), (egui::TextStyle::Button, 13.0), (egui::TextStyle::Small, 11.0), (egui::TextStyle::Heading, 17.0)] {
            s.text_styles.insert(k, egui::FontId::proportional(v));
        }
        s.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::monospace(12.5));
        let v = &mut s.visuals;
        v.panel_fill = PANEL;
        v.window_fill = CARD;
        v.extreme_bg_color = BG;
        v.faint_bg_color = CARD;
        v.override_text_color = Some(TEXT);
        v.weak_text_color = Some(DIM);
        v.selection.bg_fill = Color32::from_rgb(110, 58, 34);
        v.selection.stroke = Stroke::new(1.0, ACCENT);
        v.hyperlink_color = BLUE;
        v.window_stroke = Stroke::new(1.0, LINE);
        let r = CornerRadius::same(6);
        for (w, fill) in [(&mut v.widgets.inactive, Color32::from_rgb(45, 50, 61)), (&mut v.widgets.hovered, Color32::from_rgb(58, 64, 78)), (&mut v.widgets.active, Color32::from_rgb(72, 79, 96)), (&mut v.widgets.open, Color32::from_rgb(52, 58, 70))] {
            w.bg_fill = fill;
            w.weak_bg_fill = fill;
            w.bg_stroke = Stroke::new(1.0, LINE);
            w.corner_radius = r;
        }
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    });
}
