//! Ciclo de vida por cenas do UIKit, obrigatorio a partir do SDK do iOS 27.
//! O winit 0.30 ainda cria a janela solta; aqui ela e presa a cena do sistema.
use bevy::{ecs::system::NonSendMarker, prelude::*, window::RawHandleWrapper};
use objc2::{MainThreadMarker, class, msg_send, rc::Retained, runtime::{AnyObject, AnyProtocol, ClassBuilder}};
use raw_window_handle::RawWindowHandle;

/// Cria a classe citada no Info.plist antes de o UIKit subir.
pub fn register() {
    let Some(mut c) = ClassBuilder::new(c"ForjaSceneDelegate", class!(UIResponder)) else { return };
    match AnyProtocol::get(c"UIWindowSceneDelegate").or_else(|| AnyProtocol::get(c"UISceneDelegate")) {
        Some(p) => { c.add_protocol(p); }
        None => error!("protocolo UISceneDelegate nao encontrado"),
    }
    c.register();
}

pub fn plugin(app: &mut App) { app.add_systems(First, attach); }

fn attach(_main: NonSendMarker, windows: Query<&RawHandleWrapper>, mut done: Local<bool>) {
    if *done || MainThreadMarker::new().is_none() { return; }
    let Ok(h) = windows.single() else { return };
    let RawWindowHandle::UiKit(h) = h.get_window_handle() else { return };
    // SAFETY: estamos na thread principal, e a view pertence a janela viva do winit.
    unsafe {
        let view = h.ui_view.as_ptr() as *mut AnyObject;
        let window: Option<Retained<AnyObject>> = msg_send![view, window];
        let app: Retained<AnyObject> = msg_send![class!(UIApplication), sharedApplication];
        let scenes: Retained<AnyObject> = msg_send![&*app, connectedScenes];
        let scene: Option<Retained<AnyObject>> = msg_send![&*scenes, anyObject];
        if let (Some(w), Some(s)) = (window, scene) {
            let _: () = msg_send![&*w, setWindowScene: &*s];
            let _: () = msg_send![&*w, makeKeyAndVisible];
            *done = true;
        }
    }
}
