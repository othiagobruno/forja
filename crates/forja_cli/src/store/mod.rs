//! Publicacao nas lojas pelo MCP e pelo CLI (pedido do usuario, 18/12; docs/ROADMAP.md "Store publishing").
//! S1, credenciais: `cred`. S2, Google Play: `play`. S3, App Store Connect: `apple`.
//!
//! Regras que nao mudam:
//! - o segredo fica no Keychain ou em ~/.forja/credentials com modo 600, nunca em argumento, resultado, log, Console,
//!   forja.json ou repositorio; o MCP so recebe o nome da credencial;
//! - nada chega a loja sem a aprovacao do usuario para aquela acao.
pub mod apple;
pub mod backend;
pub mod cred;
#[cfg(test)]
pub(crate) mod fake;
pub(crate) mod http;
pub mod jwt;
pub mod play;
pub mod signing;
