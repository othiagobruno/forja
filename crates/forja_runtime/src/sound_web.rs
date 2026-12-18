//! Som na Web (U10): o navegador nao tem disco. Os sons do jogo (lista em assets/_sounds.json, que o
//! `forja build web` escreve) sao baixados uma vez, no comeco, pelo fetch do navegador e ficam na memoria. O resto
//! do som (decodificar, misturar, canais) e o mesmo de fora da Web. Som tocado antes de chegar avisa no Console.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

fn all() -> &'static Mutex<HashMap<String, Arc<[u8]>>> {
    static M: OnceLock<Mutex<HashMap<String, Arc<[u8]>>>> = OnceLock::new();
    M.get_or_init(Default::default)
}

/// O arquivo do som, se ja chegou.
pub(super) fn get(path: &str) -> Option<Arc<[u8]>> { all().lock().ok()?.get(path).cloned() }

/// Baixa a lista e cada som, um depois do outro, sem segurar o quadro.
pub(super) fn preload() {
    wasm_bindgen_futures::spawn_local(async {
        let Some(list) = bytes("assets/_sounds.json").await.and_then(|b| serde_json::from_slice::<Vec<String>>(&b).ok()) else { return };
        for p in list {
            if let Some(b) = bytes(&format!("assets/{p}")).await && let Ok(mut m) = all().lock() { m.insert(p, b.into()); }
        }
    });
}

async fn bytes(url: &str) -> Option<Vec<u8>> {
    let win = web_sys::window()?;
    let res: web_sys::Response = JsFuture::from(win.fetch_with_str(url)).await.ok()?.dyn_into().ok()?;
    if !res.ok() { return None; }
    let buf = JsFuture::from(res.array_buffer().ok()?).await.ok()?;
    Some(js_sys::Uint8Array::new(&buf).to_vec())
}
