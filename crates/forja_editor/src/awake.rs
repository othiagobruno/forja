//! Com o jogo rodando (ou na suite bench), pede ao macOS para nao suspender o editor (App Nap). Com a
//! janela coberta, o macOS segurava o app: entrar no Jogar chegou a levar 56 s. Parado, o pedido sai e o
//! editor volta a poder dormir (frente LEVE).
use crate::doc::{Ed, Mode};
use bevy::{ecs::system::NonSendMarker, prelude::*};

pub fn plugin(app: &mut App) {
    let bench = std::env::var("FORJA_EDITOR_SUITE").is_ok_and(|s| s.split(',').any(|x| x.trim() == "bench"));
    app.add_systems(Last, move |ed: Option<Res<Ed>>, _main: NonSendMarker| {
        let playing = ed.is_some_and(|e| e.mode != Mode::Edit);
        hold(bench || playing);
    });
}

#[cfg(target_os = "macos")]
fn hold(want: bool) {
    use objc2::{rc::Retained, runtime::{NSObjectProtocol, ProtocolObject}};
    use objc2_foundation::{NSActivityOptions, NSProcessInfo, NSString};
    use std::cell::RefCell;
    thread_local! { static ACTIVITY: RefCell<Option<Retained<ProtocolObject<dyn NSObjectProtocol>>>> = const { RefCell::new(None) }; }
    ACTIVITY.with_borrow_mut(|a| match (want, a.is_some()) {
        (true, false) => {
            // Sem impedir o descanso do sistema: so pede que o editor nao seja atrasado nem suspenso.
            let opts = NSActivityOptions::UserInitiatedAllowingIdleSystemSleep | NSActivityOptions::LatencyCritical;
            *a = Some(NSProcessInfo::processInfo().beginActivityWithOptions_reason(opts, &NSString::from_str("Forja: jogo rodando"))); eprintln!("AWAKE-TEMP inicio");
        }
        (false, true) => if let Some(t) = a.take() { unsafe { NSProcessInfo::processInfo().endActivity(&t) } },
        _ => {}
    });
}

#[cfg(not(target_os = "macos"))]
fn hold(_: bool) {}
