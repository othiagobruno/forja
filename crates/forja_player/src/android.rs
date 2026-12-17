//! Ponte Rust <-> Java no Android (forja_runtime::device). Ida: `call` chama `MainActivity.forjaCall`, que passa
//! para `ForjaNative.call` (templates/android). Volta: o Java chama `ForjaNative.onTilt` (sensor) e
//! `ForjaNative.onResult` (resposta que demora), exportadas aqui pelo nome que a JNI procura.
//!
//! `call` roda so na linha de fundo do celular (device.rs), nunca no quadro do jogo.
use jni::{JNIEnv, JavaVM, objects::{JClass, JObject, JString, JValue}, sys::{jfloat, jlong}};

/// Pedido ao Java; None = a resposta vem depois por onResult.
pub fn call(id: i64, name: &str, json: &str) -> Option<String> {
    let err = |e: String| Some(serde_json::json!({"ok": false, "error": e}).to_string());
    let Some(app) = bevy::android::ANDROID_APP.get() else { return err("o app ainda nao abriu".into()) };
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

/// Resposta de um pedido que demorou (janela do sistema que fecha depois, anuncio, compra).
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_forja_player_ForjaNative_onResult(mut env: JNIEnv, _c: JClass, id: jlong, json: JString) {
    if let Ok(s) = env.get_string(&json) { forja_runtime::device::answer(id, &String::from(s)); }
}
