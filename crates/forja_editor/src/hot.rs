//! `make dev-hot` (feature `hotpatch`, so no dev): o `dx serve --hot-patch` do Dioxus troca o codigo do
//! editor com a janela aberta. O patch chega numa thread; o editor parado dorme ate o proximo input, entao
//! sem este arquivo a troca so apareceria no proximo movimento do mouse. Aqui: acordar a janela quando o
//! patch chega e dizer no terminal quanto tempo levou do ultimo arquivo salvo ate o quadro com o codigo
//! novo. Sem a feature este arquivo nem compila (o player, o release e o APK nunca levam o hot patch).
use bevy::{prelude::*, winit::{EventLoopProxyWrapper, WinitUserEvent}};
use std::{path::Path, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, time::{SystemTime, UNIX_EPOCH}};

static PATCHED: AtomicBool = AtomicBool::new(false);

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, wake_on_patch).add_systems(Last, report);
}

/// Roda depois do handler do Bevy (registrado no build do plugin), entao a tabela nova ja vale.
fn wake_on_patch(proxy: Res<EventLoopProxyWrapper>) {
    let proxy = Mutex::new((**proxy).clone());
    subsecond::register_handler(Arc::new(move || {
        PATCHED.store(true, Ordering::Release);
        if let Ok(p) = proxy.lock() { let _ = p.send_event(WinitUserEvent::WakeUp); }
    }));
}

/// No quadro acordado pelo patch a interface ja roda o codigo novo; o tempo vai para o terminal do dev-hot.
fn report(mut n: Local<u32>) {
    if !PATCHED.swap(false, Ordering::AcqRel) { return; }
    *n += 1;
    let now = SystemTime::now();
    let at = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let since = newest(&root.join("crates")).and_then(|t| now.duration_since(t).ok());
    match since {
        Some(d) => println!("[forja dev-hot] patch {} na tela em {} ms depois do ultimo .rs salvo (t={at})", *n, d.as_millis()),
        None => println!("[forja dev-hot] patch {} na tela (t={at})", *n),
    }
}

/// O `.rs` salvo por ultimo em crates/ (alguns milissegundos; so roda quando chega um patch).
fn newest(dir: &Path) -> Option<SystemTime> {
    let mut best = None;
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        let t = if p.is_dir() { newest(&p) } else if p.extension().is_some_and(|x| x == "rs") { e.metadata().ok().and_then(|m| m.modified().ok()) } else { None };
        if t > best { best = t; }
    }
    best
}
