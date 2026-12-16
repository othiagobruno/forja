//! Icones do editor: um conjunto so (Phosphor, licenca MIT). Nada de emoji ou simbolo solto.
//! Use `icon(icons::PLAY)`; num botao com texto, junte os dois: `Button::new((icon(icons::PLAY), "Jogar"))`.
use super::fonts::icons_family;
use bevy_egui::egui::RichText;
pub use egui_phosphor::regular::{ARROW_U_UP_LEFT as UNDO, ARROW_U_UP_RIGHT as REDO, DEVICE_ROTATE as ROTATE_SCREEN, PAUSE, PLAY, SPARKLE as AI, STOP, X as CLOSE};

/// Icone pronto para por num rotulo ou botao, sempre na fonte dos icones.
pub fn icon(glyph: &str) -> RichText { RichText::new(glyph).family(icons_family()) }
