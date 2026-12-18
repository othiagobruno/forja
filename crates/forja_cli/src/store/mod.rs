//! Publicacao nas lojas pelo MCP e pelo CLI (pedido do usuario, 18/12; docs/ROADMAP.md "Store publishing").
//! S1, credenciais: `cred`. S2 (Google Play) e S3 (App Store Connect) vem nas proximas partes.
//!
//! Regras que nao mudam:
//! - o segredo fica no Keychain ou em ~/.forja/credentials com modo 600, nunca em argumento, resultado, log, Console,
//!   forja.json ou repositorio; o MCP so recebe o nome da credencial;
//! - nada chega a loja sem a aprovacao do usuario para aquela acao.
pub mod cred;
pub(crate) mod http;
pub mod jwt;
