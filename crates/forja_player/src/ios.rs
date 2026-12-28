//! iPhone: o ciclo de vida por cenas do UIKit, obrigatorio a partir do SDK do iOS 27, e a ponte para os servicos do celular.
//! O winit 0.30 ainda cria a janela solta; aqui ela e presa a cena do sistema.
use bevy::{ecs::system::NonSendMarker, prelude::*, window::RawHandleWrapper, winit::{UpdateMode, WinitSettings}};
use forja_runtime::device;
use objc2::{MainThreadMarker, class, msg_send, rc::Retained, runtime::{AnyObject, AnyProtocol, ClassBuilder}};
use raw_window_handle::RawWindowHandle;
use std::{ffi::{CStr, CString, c_char, c_int, c_void}, sync::OnceLock, time::Duration};

/// Cria a classe citada no Info.plist antes de o UIKit subir.
pub fn register() {
    let Some(mut c) = ClassBuilder::new(c"ForjaSceneDelegate", class!(UIResponder)) else { return };
    match AnyProtocol::get(c"UIWindowSceneDelegate").or_else(|| AnyProtocol::get(c"UISceneDelegate")) {
        Some(p) => { c.add_protocol(p); }
        None => error!("UISceneDelegate protocol not found"),
    }
    c.register();
}

pub fn plugin(app: &mut App) { app.add_systems(First, attach).add_systems(Last, rest); }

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

/// While another screen covers the game (an ad, the privacy message), 4 frames per second are enough. UIKit draws that screen in this
/// same thread, and at full speed the game would only take time from it.
fn rest(mut winit: ResMut<WinitSettings>, mut was: Local<bool>) {
    let away = device::away();
    if away == *was { return; }
    *was = away;
    winit.focused_mode = if away { UpdateMode::reactive_low_power(Duration::from_millis(250)) } else { UpdateMode::Continuous };
}

// The bridge (forja_runtime::device). The Swift side (templates/ios) is a framework inside the app, made for each game with only the
// services it turned on. This program is the same for every game and opens the framework when it starts.

unsafe extern "C" {
    fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
}
const RTLD_NOW: c_int = 2;

/// `forja_start` of ForjaNative.swift: the way back for the answer of a request, the text of the keyboard, its height, the tilt, the game
/// covered or not, a line in the Console, and how an extra file pack is.
type Start = unsafe extern "C" fn(extern "C" fn(i64, *const c_char), extern "C" fn(*const c_char, i32), extern "C" fn(f32), extern "C" fn(f32, f32, f32), extern "C" fn(bool), extern "C" fn(*const c_char),
    extern "C" fn(*const c_char, *const c_char, i64, i64, *const c_char, *const c_char));
/// `forja_call`: number of the request, its name and its data in JSON. It takes requests from any thread and copies the texts.
type Call = unsafe extern "C" fn(i64, *const c_char, *const c_char);
static CALL: OnceLock<Call> = OnceLock::new();

/// Opens the Swift side and gives the bridge to the game. It goes before everything else in the main thread: Firebase and the
/// notifications wait there for the app to open.
pub fn start() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let file = exe.with_file_name("Frameworks").join("ForjaNative.framework/ForjaNative");
    let path = CString::new(file.to_string_lossy().as_ref()).map_err(|e| e.to_string())?;
    // SAFETY: the types are the ones of templates/ios/Sources/ForjaNative/ForjaNative.swift, and the framework is never closed.
    unsafe {
        let library = dlopen(path.as_ptr(), RTLD_NOW);
        if library.is_null() { return Err(format!("this app has no phone services (vibration, sharing, ads...). Build it again with forja build. {}", text(dlerror()))); }
        let (start, call) = (dlsym(library, c"forja_start".as_ptr()), dlsym(library, c"forja_call".as_ptr()));
        if start.is_null() || call.is_null() { return Err("the phone services of this app are of another version of Forja. Build it again with forja build".into()); }
        let _ = CALL.set(std::mem::transmute::<*mut c_void, Call>(call));
        std::mem::transmute::<*mut c_void, Start>(start)(answer, typed, keyboard, tilt, away, warning, pack);
    }
    device::install(self::call);
    Ok(())
}

/// A request of the game. The answer always comes later, by `answer`.
fn call(id: i64, name: &str, json: &str) -> Option<String> {
    let (Some(f), Ok(n), Ok(j)) = (CALL.get(), CString::new(name), CString::new(json)) else {
        return Some(serde_json::json!({"ok": false, "error": format!("'{name}' is not the name of a service")}).to_string());
    };
    // SAFETY: both texts live until the call ends.
    unsafe { f(id, n.as_ptr(), j.as_ptr()) };
    None
}

/// A C text that only lives during the call.
fn text(p: *const c_char) -> String {
    // SAFETY: it comes from `withCString` of Swift or from `dlerror`: whole and ended with zero.
    if p.is_null() { String::new() } else { unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned() }
}
extern "C" fn answer(id: i64, json: *const c_char) { device::answer(id, &text(json)); }
extern "C" fn typed(whole: *const c_char, how: i32) { device::set_typed(&text(whole), how); }
extern "C" fn keyboard(part: f32) { device::set_keyboard_height(part); }
extern "C" fn tilt(x: f32, y: f32, z: f32) { device::set_raw_tilt([x, y, z]); }
extern "C" fn away(covered: bool) { device::set_away(covered); }
extern "C" fn pack(name: *const c_char, state: *const c_char, done: i64, total: i64, path: *const c_char, error: *const c_char) {
    forja_runtime::packs::report(&text(name), &text(state), done.max(0) as u64, total.max(0) as u64, &text(path), &text(error));
}
extern "C" fn warning(line: *const c_char) { warn!("phone: {}", text(line)); }
