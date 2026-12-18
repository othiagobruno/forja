//! Icones do editor: um conjunto so (Phosphor, licenca MIT). Nada de emoji ou simbolo solto.
//! Use `icon(icons::PLAY)`; num botao com texto, junte os dois: `Button::new((icon(icons::PLAY), "Jogar"))`.
use super::fonts::icons_family;
use bevy_egui::egui::RichText;
pub use egui_phosphor::regular::{ANDROID_LOGO, CARET_DOWN, EXPORT, APPLE_LOGO, ARROW_CLOCKWISE, ARROWS_CLOCKWISE as ROTATE, ARROWS_OUT as SCALE, ARROWS_OUT_CARDINAL as MOVE, ARROW_U_UP_LEFT as UNDO, ARROW_U_UP_RIGHT as REDO, CHECK_CIRCLE, COPY, CUBE, DEVICE_MOBILE, GAME_CONTROLLER as GAME, GLOBE, LINUX_LOGO, WINDOWS_LOGO, DEVICE_ROTATE as ROTATE_SCREEN, FILE_TEXT, FOLDER_OPEN, GEAR_SIX as GEAR, HAMMER, IMAGE, LAYOUT as MONTAR, PAUSE, PLAY, SPARKLE as AI, STOP, WARNING_CIRCLE, X as CLOSE, X_CIRCLE};

/// Icone pronto para por num rotulo ou botao, sempre na fonte dos icones.
pub fn icon(glyph: &str) -> RichText { RichText::new(glyph).family(icons_family()) }
