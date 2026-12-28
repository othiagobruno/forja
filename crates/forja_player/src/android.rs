//! Ponte Rust <-> Java no Android (forja_runtime::device). Ida: `call` chama `MainActivity.forjaCall`, que passa
//! para `ForjaNative.call` (templates/android). Volta: o Java chama `ForjaNative.onTilt` (sensor) e
//! `ForjaNative.onResult` (resposta que demora), `onText` (teclado) e `onLanguage` (idioma do aparelho), exportadas
//! aqui pelo nome que a JNI procura.
//!
//! `call` roda so na linha de fundo do celular (device.rs), nunca no quadro do jogo.
use jni::{JNIEnv, JavaVM, objects::{JClass, JObject, JString, JValue}, sys::{jfloat, jlong}};

/// Pedido ao Java; None = a resposta vem depois por onResult.
pub fn call(id: i64, name: &str, json: &str) -> Option<String> {
    let err = |e: String| Some(serde_json::json!({"ok": false, "error": e}).to_string());
    let Some(app) = bevy::android::ANDROID_APP.get() else { return err("The app has not finished opening yet. Try again in a moment".into()) };
    // SAFETY: o ponteiro da JavaVM vem do proprio Android e vale enquanto o app vive.
    let vm = match unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) } { Ok(v) => v, Err(e) => return err(e.to_string()) };
    let mut env = match vm.attach_current_thread_permanently() { Ok(e) => e, Err(e) => return err(e.to_string()) };
    // Cada pedido num quadro de referencias locais: a linha de fundo vive o jogo todo e nao pode acumular.
    let r: Result<Option<String>, jni::errors::Error> = env.with_local_frame(8, |env| {
        // SAFETY: referencia global da Activity, guardada pelo android-activity; nao e apagada aqui.
        let act = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
        let (n, j) = (env.new_string(name)?, env.new_string(json)?);
        let out = env.call_method(&act, "forjaCall", "(JLjava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[JValue::Long(id), (&n).into(), (&j).into()])?.l()?;
        if out.is_null() { return Ok(None); }
        let s: String = env.get_string(&JString::from(out))?.into();
        Ok(Some(s))
    });
    match r {
        Ok(v) => v,
        Err(e) => {
            // Excecao do Java vira resposta de erro, sem derrubar o jogo.
            if env.exception_check().unwrap_or(false) { let _ = env.exception_describe(); let _ = env.exception_clear(); }
            err(format!("{name}: {e}"))
        }
    }
}

/// Runs the game, and a failure of the engine (a Rust panic) becomes a crash that Android knows about. By itself, android-activity
/// only closes the screen: the game disappeared without a word, and neither Google Play nor Crashlytics had anything to show.
/// The reason goes to both: in the abort message, and in the log of Crashlytics (when the game has it).
pub fn watched(game: impl FnOnce()) {
    use std::sync::Mutex;
    /// The panics so far, the first ones: when the thread that draws falls, the one of the game falls after it with an empty reason.
    static WHY: Mutex<Vec<String>> = Mutex::new(vec![]);
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Ok(mut w) = WHY.lock() && w.len() < 4 { w.push(format!("{}: {info}", std::thread::current().name().unwrap_or("game"))); }
        before(info);
    }));
    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(game)).is_ok() { return; }
    let why = WHY.lock().map(|w| w.join("\n")).unwrap_or_default();
    call(0, "crash.log", &serde_json::json!({"text": format!("engine panic: {why}")}).to_string());
    // Crashlytics writes the line in a thread of its own.
    std::thread::sleep(std::time::Duration::from_millis(500));
    unsafe extern "C" { fn android_set_abort_message(msg: *const std::ffi::c_char); }
    if let Ok(m) = std::ffi::CString::new(why.replace('\0', " ")) {
        // SAFETY: a function of Android's libc since API 21, that copies the text.
        unsafe { android_set_abort_message(m.as_ptr()) };
    }
    std::process::abort();
}

/// Gravidade nos eixos da tela, a cada leitura do sensor (so com um componente tilt na cena).
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_forja_player_ForjaNative_onTilt(_env: JNIEnv, _c: JClass, x: jfloat, y: jfloat, z: jfloat) {
    forja_runtime::device::set_raw_tilt([x, y, z]);
}

/// Outra tela cobriu o jogo (true) ou ele voltou (false): o som pausa enquanto isso.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_forja_player_ForjaNative_onAway(_env: JNIEnv, _c: JClass, away: jni::sys::jboolean) {
    forja_runtime::device::set_away(away != 0);
}

/// The beats of the screen ("60.0,90.0") and the one of now, in Hz: when the game opens and each time the screen changes.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_forja_player_ForjaNative_onScreen(mut env: JNIEnv, _c: JClass, rates: JString, now: jfloat) {
    let all: Vec<f32> = env.get_string(&rates).map(String::from).unwrap_or_default().split(',').filter_map(|r| r.parse().ok()).collect();
    forja_runtime::rhythm::set_screen(&all, now);
}

/// Resposta de um pedido que demorou (janela do sistema que fecha depois, anuncio, compra).
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_forja_player_ForjaNative_onResult(mut env: JNIEnv, _c: JClass, id: jlong, json: JString) {
    if let Ok(s) = env.get_string(&json) { forja_runtime::device::answer(id, &String::from(s)); }
}

/// Teclado do aparelho: texto inteiro do campo aberto; 0 digitando, 1 confirmou, 2 fechou (Voltar).
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_forja_player_ForjaNative_onText(mut env: JNIEnv, _c: JClass, text: JString, how: jni::sys::jint) {
    if let Ok(s) = env.get_string(&text) { forja_runtime::device::set_typed(&String::from(s), how); }
}

/// Idioma do aparelho ("pt-BR"), ao abrir e quando a pessoa troca nas configuracoes.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_forja_player_ForjaNative_onLanguage(mut env: JNIEnv, _c: JClass, tag: JString) {
    if let Ok(s) = env.get_string(&tag) { forja_runtime::device::set_language(&String::from(s)); }
}

/// Altura do teclado aberto (fracao da tela): a tela do jogo sobe se ele cobrir o campo.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_forja_player_ForjaNative_onKeyboard(_env: JNIEnv, _c: JClass, frac: jfloat) {
    forja_runtime::device::set_keyboard_height(frac);
}

/// Andamento de um pacote extra (fast_follow, on_demand) contado pelo ForjaPacks.java.
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_forja_player_ForjaNative_onPack(mut env: JNIEnv, _c: JClass, name: JString, state: JString, done: jlong, total: jlong, path: JString, error: JString) {
    let mut s = |j: &JString| env.get_string(j).map(String::from).unwrap_or_default();
    let (n, st, p, e) = (s(&name), s(&state), s(&path), s(&error));
    forja_runtime::packs::report(&n, &st, done.max(0) as u64, total.max(0) as u64, &p, &e);
}

/// Arquivos do jogo no celular: o de um pacote baixado (fast_follow, on_demand) mora fora do APK, na pasta que a
/// Play escolheu (forja_runtime::packs::find); o resto vem do APK como sempre. Sem pacote baixado, um atomico a mais.
pub struct PackReader(bevy::asset::io::android::AndroidAssetReader);
pub fn register_source(app: &mut bevy::prelude::App) {
    use bevy::asset::{AssetApp, io::{AssetSourceBuilder, AssetSourceId}};
    app.register_asset_source(AssetSourceId::Default, AssetSourceBuilder::new(|| Box::new(PackReader(bevy::asset::io::android::AndroidAssetReader))));
}
/// Bytes do arquivo se ele for de um pacote baixado.
fn from_pack(path: &std::path::Path) -> Option<Result<Vec<u8>, bevy::asset::io::AssetReaderError>> {
    use bevy::asset::io::AssetReaderError;
    let file = forja_runtime::packs::find(&path.to_str()?.replace('\\', "/"))?;
    Some(std::fs::read(&file).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { AssetReaderError::NotFound(path.to_path_buf()) } else { AssetReaderError::Io(e.into()) }))
}
fn meta_of(path: &std::path::Path) -> std::path::PathBuf { let mut m = path.as_os_str().to_owned(); m.push(".meta"); m.into() }
impl bevy::asset::io::AssetReader for PackReader {
    async fn read<'a>(&'a self, path: &'a std::path::Path) -> Result<Box<dyn bevy::asset::io::Reader + 'a>, bevy::asset::io::AssetReaderError> {
        if let Some(b) = from_pack(path) { return Ok(Box::new(bevy::asset::io::VecReader::new(b?))); }
        Ok(Box::new(self.0.read(path).await?))
    }
    async fn read_meta<'a>(&'a self, path: &'a std::path::Path) -> Result<Box<dyn bevy::asset::io::Reader + 'a>, bevy::asset::io::AssetReaderError> {
        if let Some(b) = from_pack(&meta_of(path)) { return Ok(Box::new(bevy::asset::io::VecReader::new(b?))); }
        Ok(Box::new(self.0.read_meta(path).await?))
    }
    async fn read_directory<'a>(&'a self, path: &'a std::path::Path) -> Result<Box<bevy::asset::io::PathStream>, bevy::asset::io::AssetReaderError> {
        self.0.read_directory(path).await
    }
    async fn is_directory<'a>(&'a self, path: &'a std::path::Path) -> Result<bool, bevy::asset::io::AssetReaderError> {
        self.0.is_directory(path).await
    }
}
