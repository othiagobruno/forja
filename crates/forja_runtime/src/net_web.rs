//! Rede dos scripts na Web (U10): o fetch e o WebSocket do proprio navegador, no lugar do ureq e do tungstenite
//! (o navegador nao tem `std::net`). O contrato e o mesmo de fora da Web (net.rs): mesmos numeros de pedido e de
//! conexao, mesmos eventos, status 0 quando nao chegou ao servidor, reconexao sozinha e envio de bytes.
//!
//! Tudo roda na unica linha de execucao da pagina. As respostas do navegador so entram na fila do `Net`; quem
//! entrega ao script e o `drain`, no passo do jogo, nunca o retorno do JS.
//! LEVE: sem pedido e sem conexao, nada roda. So existe relogio do navegador enquanto um pedido espera resposta
//! (tempo esgotado) ou enquanto uma conexao caida espera para tentar de novo.
//!
//! Na Web o navegador decide o que fora dela o Forja decide: o servidor precisa liberar o site do jogo (CORS), e
//! o nome do programa (user agent) e o do navegador.
use super::{BACKOFF, Data, Event, MAX_BODY, QUEUE, TIMEOUT, why};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{BinaryType, CloseEvent, MessageEvent, WebSocket};

/// Na Web a conexao mora em `SOCKS` (o WebSocket do navegador nao pode ir para o recurso do Bevy).
pub(super) type Link = ();

/// Texto de um erro do JS.
fn text(e: &JsValue) -> String {
    e.dyn_ref::<js_sys::Error>().map(|x| String::from(x.message())).or_else(|| e.as_string()).unwrap_or_else(|| "network error".into())
}

#[allow(clippy::too_many_arguments)] // o mesmo jeito do net.rs (native)
pub(super) fn spawn_http(tx: Sender<Event>, epoch: u64, owner: String, id: i64, url: String, body: Option<(String, &'static str)>,
    headers: Vec<(String, String)>, busy: Arc<AtomicUsize>) -> Result<(), String> {
    wasm_bindgen_futures::spawn_local(async move {
        let (status, body) = match fetch(&url, body, &headers).await { Ok(r) => r, Err(e) => (0, e) };
        busy.fetch_sub(1, Ordering::Relaxed);
        let _ = tx.send(Event::Http { epoch, owner, id, status, body });
    });
    Ok(())
}

async fn fetch(url: &str, body: Option<(String, &'static str)>, headers: &[(String, String)]) -> Result<(i64, String), String> {
    let win = web_sys::window().ok_or("couldn't talk to the server: no browser window")?;
    let fail = |e: JsValue| why(&text(&e));
    let init = web_sys::RequestInit::new();
    let h = web_sys::Headers::new().map_err(fail)?;
    for (k, v) in headers { h.set(k, v).map_err(fail)?; }
    match &body {
        Some((b, kind)) => { init.set_method("POST"); h.set("content-type", kind).map_err(fail)?; init.set_body(&JsValue::from_str(b)); }
        None => init.set_method("GET"),
    }
    init.set_headers(&h);
    // Tempo esgotado: 15 s, como fora da Web. O relogio so existe enquanto o pedido espera.
    let abort = web_sys::AbortController::new().ok();
    if let Some(a) = &abort { init.set_signal(Some(&a.signal())); }
    let timer = abort.clone().and_then(|a| {
        let cb = Closure::once_into_js(move || a.abort());
        win.set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), TIMEOUT.as_millis() as i32).ok()
    });
    let out = async {
        let req = web_sys::Request::new_with_str_and_init(url, &init).map_err(fail)?;
        let res: web_sys::Response = JsFuture::from(win.fetch_with_request(&req)).await
            .map_err(|e| if abort.as_ref().is_some_and(|a| a.signal().aborted()) { why("timed out") } else { fail(e) })?
            .dyn_into().map_err(fail)?;
        let status = res.status() as i64;
        let body = JsFuture::from(res.text().map_err(fail)?).await.map_err(fail)?.as_string().unwrap_or_default();
        if body.len() as u64 > MAX_BODY { return Err(why("size limit")); }
        Ok((status, body))
    }.await;
    if let Some(t) = timer { win.clear_timeout_with_handle(t); }
    out
}

/// Uma conexao: o WebSocket da vez, o que espera para sair e as funcoes que o navegador chama.
struct Sock {
    url: String,
    ws: Option<WebSocket>,
    queue: VecDeque<Data>,
    tries: usize,
    /// Relogio da proxima tentativa (so com a conexao caida).
    timer: Option<i32>,
    emit: Rc<dyn Fn(&'static str, Data)>,
    /// Ficam vivas enquanto o WebSocket da vez existir; trocam a cada tentativa.
    handlers: Vec<Closure<dyn FnMut(JsValue)>>,
}
thread_local! {
    static SOCKS: RefCell<HashMap<i64, Rc<RefCell<Sock>>>> = RefCell::new(HashMap::new());
}

pub(super) fn open_ws(tx: Sender<Event>, epoch: u64, owner: String, id: i64, url: String) -> Result<Link, String> {
    let emit: Rc<dyn Fn(&'static str, Data)> = Rc::new(move |kind, data| { let _ = tx.send(Event::Ws { epoch, owner: owner.clone(), id, kind, data }); });
    let s = Rc::new(RefCell::new(Sock { url, ws: None, queue: VecDeque::new(), tries: 0, timer: None, emit, handlers: vec![] }));
    SOCKS.with(|m| m.borrow_mut().insert(id, s.clone()));
    connect(&s);
    Ok(())
}

fn connect(s: &Rc<RefCell<Sock>>) {
    let url = s.borrow().url.clone();
    let ws = match WebSocket::new(&url) { Ok(w) => w, Err(e) => return lost(s, why(&text(&e))) };
    ws.set_binary_type(BinaryType::Arraybuffer);
    let w = Rc::downgrade(s);
    let on_open = Closure::<dyn FnMut(JsValue)>::new({ let w = w.clone(); move |_| if let Some(s) = w.upgrade() { opened(&s) } });
    let on_message = Closure::<dyn FnMut(JsValue)>::new({ let w = w.clone(); move |e: JsValue| if let Some(s) = w.upgrade() && let Ok(m) = e.dyn_into::<MessageEvent>() {
        let d = m.data();
        let data = if let Some(t) = d.as_string() { Data::Text(t) } else { Data::Bytes(js_sys::Uint8Array::new(&d).to_vec()) };
        let emit = s.borrow().emit.clone();
        emit("message", data);
    } });
    // O navegador manda "error" e depois "close": so o "close" conta, como uma queda.
    let on_close = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| if let Some(s) = w.upgrade() {
        let why = e.dyn_into::<CloseEvent>().ok().filter(|c| !c.reason().is_empty()).map_or("the server closed the connection".into(), |c| format!("the server closed the connection: {}", c.reason()));
        lost(&s, why);
    });
    ws.set_onopen(Some(on_open.as_ref().unchecked_ref()));
    ws.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
    ws.set_onclose(Some(on_close.as_ref().unchecked_ref()));
    let mut b = s.borrow_mut();
    b.ws = Some(ws);
    b.handlers = vec![on_open, on_message, on_close];
}

fn opened(s: &Rc<RefCell<Sock>>) {
    let emit = { let mut b = s.borrow_mut(); b.tries = 0; b.emit.clone() };
    emit("open", Data::None);
    let (ws, queue) = { let mut b = s.borrow_mut(); (b.ws.clone(), std::mem::take(&mut b.queue)) };
    if let Some(ws) = ws { for d in queue { put(&ws, &d); } }
}

/// Caiu (ou nem abriu): avisa "error" e tenta de novo depois de 1, 2, 4... 30 s, guardando o que o script mandar.
fn lost(s: &Rc<RefCell<Sock>>, why: String) {
    let (emit, wait) = {
        let mut b = s.borrow_mut();
        // As funcoes antigas ficam ate a proxima tentativa: esta roda dentro de uma delas (o "close").
        if let Some(ws) = b.ws.take() { ws.set_onopen(None); ws.set_onmessage(None); ws.set_onclose(None); }
        let wait = BACKOFF[b.tries.min(BACKOFF.len() - 1)];
        b.tries += 1;
        (b.emit.clone(), wait)
    };
    emit("error", Data::Text(why));
    let w = Rc::downgrade(s);
    let cb = Closure::once_into_js(move || if let Some(s) = w.upgrade() { s.borrow_mut().timer = None; connect(&s); });
    s.borrow_mut().timer = web_sys::window().and_then(|win| win.set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), (wait * 1000) as i32).ok());
}

fn put(ws: &WebSocket, d: &Data) -> bool {
    match d {
        Data::Text(t) => ws.send_with_str(t).is_ok(),
        Data::Bytes(b) => ws.send_with_u8_array(b).is_ok(),
        Data::None => true,
    }
}

pub(super) fn send(id: i64, _: &Link, data: Data) -> Result<(), String> {
    let s = SOCKS.with(|m| m.borrow().get(&id).cloned()).ok_or_else(|| format!("connection {id} is already closed"))?;
    let ws = s.borrow().ws.clone().filter(|w| w.ready_state() == WebSocket::OPEN);
    if let Some(ws) = ws && put(&ws, &data) { return Ok(()); }
    let mut b = s.borrow_mut();
    if b.queue.len() >= QUEUE { b.queue.pop_front(); }
    b.queue.push_back(data);
    Ok(())
}

pub(super) fn close(id: i64, _: &Link) {
    let Some(s) = SOCKS.with(|m| m.borrow_mut().remove(&id)) else { return };
    let emit = {
        let mut b = s.borrow_mut();
        if let (Some(t), Some(win)) = (b.timer.take(), web_sys::window()) { win.clear_timeout_with_handle(t); }
        if let Some(ws) = b.ws.take() { ws.set_onopen(None); ws.set_onmessage(None); ws.set_onclose(None); let _ = ws.close(); }
        b.handlers.clear();
        b.emit.clone()
    };
    emit("closed", Data::None);
}
