//! HTTPS para as lojas: ureq com rustls e o ring (os mesmos do forja_runtime). Status de erro nao vira erro: quem
//! chama le o corpo e explica. Nada daqui escreve em log.
use serde_json::Value;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

pub(crate) fn agent() -> &'static ureq::Agent {
    static A: OnceLock<ureq::Agent> = OnceLock::new();
    A.get_or_init(|| {
        // ring, como no forja_runtime (net.rs): o aws-lc pede cmake. Fica sem as trocas pos-quanticas.
        #[allow(deprecated)]
        let p = Arc::new(rustls::crypto::ring::default_provider());
        let tls = ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::Rustls).unversioned_rustls_crypto_provider(p).build();
        ureq::Agent::config_builder().tls_config(tls).timeout_global(Some(Duration::from_secs(60))).http_status_as_error(false)
            .user_agent("forja").build().new_agent()
    })
}

/// Status e corpo em JSON (vazio vira Null). Erro de rede vira texto simples, sem o pedido.
pub(crate) fn read(r: Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> Result<(u16, Value), String> {
    let mut r = r.map_err(|e| format!("could not reach the store: {e}"))?;
    let status = r.status().as_u16();
    let text = r.body_mut().with_config().limit(16 << 20).read_to_string().unwrap_or_default();
    Ok((status, if text.trim().is_empty() { Value::Null } else { serde_json::from_str(&text).unwrap_or(Value::String(text)) }))
}
