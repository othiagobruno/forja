//! Servidor HTTP falso para os testes das lojas: cada pedido vai para uma funcao (metodo, caminho com a busca,
//! cabecalhos em minusculas, corpo) que devolve status e corpo JSON. So escuta em 127.0.0.1 e para com o teste.
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::Arc;

pub(crate) struct Req { pub method: String, pub path: String, pub headers: HashMap<String, String>, pub body: Vec<u8> }
impl Req {
    pub fn json(&self) -> serde_json::Value { serde_json::from_slice(&self.body).unwrap_or_default() }
    pub fn bearer(&self) -> Option<&str> { self.headers.get("authorization").and_then(|a| a.strip_prefix("Bearer ")) }
}

/// Sobe o servidor e devolve o endereco (http://127.0.0.1:porta).
pub(crate) fn serve(handler: impl Fn(&Req) -> (u16, String) + Send + Sync + 'static) -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let h = Arc::new(handler);
    std::thread::spawn(move || for s in l.incoming().flatten() {
        let h = h.clone();
        std::thread::spawn(move || {
            let mut r = BufReader::new(match s.try_clone() { Ok(c) => c, Err(_) => return });
            let mut first = String::new();
            if r.read_line(&mut first).unwrap_or(0) == 0 { return; }
            let mut it = first.split_whitespace();
            let (method, path) = (it.next().unwrap_or("").to_string(), it.next().unwrap_or("").to_string());
            let mut headers = HashMap::new();
            loop {
                let mut line = String::new();
                if r.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" { break; }
                if let Some((k, v)) = line.split_once(':') { headers.insert(k.trim().to_lowercase(), v.trim().to_string()); }
            }
            let mut body = Vec::new();
            if let Some(n) = headers.get("content-length").and_then(|v| v.parse::<usize>().ok()) {
                body.resize(n, 0);
                let _ = r.read_exact(&mut body);
            } else if headers.get("transfer-encoding").is_some_and(|v| v.contains("chunked")) {
                loop {
                    let mut size = String::new();
                    if r.read_line(&mut size).unwrap_or(0) == 0 { break; }
                    let n = usize::from_str_radix(size.trim(), 16).unwrap_or(0);
                    let mut chunk = vec![0; n + 2];
                    if r.read_exact(&mut chunk).is_err() || n == 0 { break; }
                    body.extend_from_slice(&chunk[..n]);
                }
            }
            let (code, out) = h(&Req { method, path, headers, body });
            let mut s = s;
            let _ = write!(s, "HTTP/1.1 {code} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{out}", out.len());
        });
    });
    format!("http://127.0.0.1:{port}")
}
