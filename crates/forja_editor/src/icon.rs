//! Icone da bigorna no editor, tambem rodando direto (`make dev`, target/debug/forja_editor), fora do
//! dist/Forja.app. No Mac vai para o Dock e o Cmd+Tab; nos outros sistemas, para a janela.
//! E so do editor: o player e os jogos continuam com o icone do projeto (forja.json icon).
use bevy::{ecs::system::NonSendMarker, prelude::*};

pub const ICON: &[u8] = include_bytes!("../../../assets/icon.png");

pub fn plugin(app: &mut App) { app.add_systems(Update, put); }

/// Roda na thread principal (NonSendMarker) ate a janela existir; depois nao faz mais nada.
fn put(_main: NonSendMarker, mut done: Local<bool>) {
    if *done { return; }
    #[cfg(target_os = "macos")]
    dock();
    // No Mac o winit ignora o icone da janela (vale o do Dock): nem decodifica o PNG.
    *done = cfg!(target_os = "macos") || window();
}

/// Icone da janela pelo winit, nos outros sistemas. Falso enquanto a janela ainda nao existe.
fn window() -> bool {
    if bevy::winit::WINIT_WINDOWS.with_borrow(|ww| ww.windows.is_empty()) { return false; }
    let Some(icon) = small().and_then(|(rgba, w, h)| winit::window::Icon::from_rgba(rgba, w, h).ok()) else { return true };
    bevy::winit::WINIT_WINDOWS.with_borrow(|ww| for w in ww.windows.values() { w.set_window_icon(Some(icon.clone())); });
    true
}

/// O PNG reduzido para 256 px: o sistema nao usa mais que isso na janela e gasta 16x menos memoria.
fn small() -> Option<(Vec<u8>, u32, u32)> {
    let img = image::load_from_memory_with_format(ICON, image::ImageFormat::Png).ok()?;
    let img = img.resize(256, 256, image::imageops::FilterType::Triangle).to_rgba8();
    let (w, h) = img.dimensions();
    Some((img.into_raw(), w, h))
}

#[cfg(target_os = "macos")]
fn dock() {
    use objc2::AnyThread;
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::NSData;
    let Some(mtm) = objc2::MainThreadMarker::new() else { return };
    let data = NSData::with_bytes(ICON);
    let Some(img) = NSImage::initWithData(NSImage::alloc(), &data) else { return };
    // SAFETY: thread principal (mtm) e uma imagem valida.
    unsafe { NSApplication::sharedApplication(mtm).setApplicationIconImage(Some(&img)) };
}

#[cfg(test)]
mod tests {
    #[test]
    fn icone_embutido_e_a_bigorna_quadrada() {
        let (rgba, w, h) = super::small().expect("assets/icon.png precisa ser um PNG valido");
        assert_eq!((w, h, rgba.len()), (256, 256, 256 * 256 * 4));
    }
}
