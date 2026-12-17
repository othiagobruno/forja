//! Servicos do celular no script (peca 15, docs/SERVICOS_MOBILE.md §4): anuncios, compras, analytics, travamentos,
//! config remota, login, notificacoes, consentimento e avaliacao, por cima da ponte `native` do device.rs.
//!
//! Cada funcao manda um pedido com nome fixo (ad.show, iap.buy...) que o lado nativo atende. A resposta nao vai
//! para on_native: vira on_ad, on_purchase, on_login ou on_push em todos os scripts que tem o evento, e atualiza o
//! que o script le na hora (owns, products, remote, player, ad_ready). No computador, no editor e no `run` a
//! resposta e o modo teste (anuncio entrega o premio, loja aprova, jogador de teste); bot_ad, bot_purchase,
//! remote_set e bot_native escolhem outra.
//!
//! LEVE: nada roda sem pedido. Config remota, lista de produtos e compras feitas sao pedidas so no primeiro uso.
use forja_core::services::{ProductKind, Services};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub const AD_TYPES: [&str; 3] = ["banner", "interstitial", "rewarded"];
pub const AD_RESULTS: [&str; 3] = ["rewarded", "closed", "failed"];
pub const PURCHASE_RESULTS: [&str; 3] = ["ok", "cancelled", "failed"];
pub const PROVIDERS: [&str; 2] = ["google", "apple"];
/// Chave do progresso gravado com as compras permanentes e assinaturas ja feitas.
pub const OWNED_KEY: &str = "@compras";

/// O que um pedido em andamento espera.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask { Silent, AdLoad(String), Ad(String), Buy(String), Restore, Owned, Products, Remote, Login, Logout, Push }

/// Evento para os scripts: nome e argumentos (JSON; null = ()).
#[derive(Debug, PartialEq)]
pub struct Out { pub event: &'static str, pub args: Vec<Value> }

/// O que a resposta muda: eventos, compras gravadas e pedidos seguintes.
#[derive(Default, Debug)]
pub struct Reply {
    pub outs: Vec<Out>,
    /// Compras permanentes e assinaturas: Some = a lista nova inteira.
    pub owned: Option<Vec<String>>,
    pub then: Vec<(&'static str, Value, Ask)>,
}

#[derive(Default)]
pub struct State {
    /// Bloco `services` do forja.json.
    pub config: Services,
    pub pending: HashMap<i64, Ask>,
    ready: HashMap<String, bool>,
    remote: BTreeMap<String, Value>,
    pub overrides: BTreeMap<String, Value>,
    products: Option<Vec<Value>>,
    player: Option<Value>,
    /// Pedidos feitos uma vez por jogo.
    pub asked: BTreeSet<&'static str>,
    /// Quantos scripts havia na ultima procura por on_push.
    pub scanned: usize,
}

/// Nome de evento do Analytics: letras minusculas, numeros e _, comecando com letra, ate 40.
pub fn event_name_ok(n: &str) -> bool {
    !n.is_empty() && n.len() <= 40 && n.starts_with(|c: char| c.is_ascii_lowercase()) && n.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}
pub fn check_one(what: &str, v: &str, ok: &[&str]) -> Result<(), String> {
    if ok.contains(&v) { Ok(()) } else { Err(format!("{what} '{v}' não existe; use {}", ok.iter().map(|x| format!("\"{x}\"")).collect::<Vec<_>>().join(", "))) }
}

impl State {
    /// Troca de cena: o device descarta o que estava esperando; o que dependia disso pode ser pedido de novo.
    pub fn reset(&mut self) {
        for a in std::mem::take(&mut self.pending).into_values() {
            match a {
                Ask::AdLoad(t) => { self.ready.remove(&t); }
                Ask::Products => { self.asked.remove("products"); }
                Ask::Remote => { self.asked.remove("remote"); }
                Ask::Owned => { self.asked.remove("owned"); }
                _ => {}
            }
        }
    }
    pub fn kind(&self, id: &str) -> Option<ProductKind> { self.config.store.products.iter().find(|p| p.id == id).map(|p| p.kind) }
    pub fn product_ids(&self) -> Vec<String> { self.config.store.products.iter().map(|p| p.id.clone()).collect() }

    /// Valor da config remota: o do bot, o que chegou do servidor, o padrao do forja.json ou o do script.
    pub fn remote(&self, key: &str, default: Value) -> Value {
        self.overrides.get(key).or_else(|| self.remote.get(key)).or_else(|| self.config.remote_defaults.get(key)).cloned().unwrap_or(default)
    }
    pub fn ad_ready(&self, t: &str) -> bool { self.ready.get(t).copied().unwrap_or(false) }
    /// Anuncio desse tipo precisa ser carregado (ninguem pediu ainda).
    pub fn needs_load(&self, t: &str) -> bool { !self.ready.contains_key(t) }
    pub fn loading(&mut self, t: &str) { self.ready.insert(t.into(), false); }
    pub fn player(&self) -> Option<&Value> { self.player.as_ref() }
    /// Produtos: os da loja quando chegaram; antes, os do forja.json com o preco vazio.
    pub fn products(&self) -> Vec<Value> {
        self.products.clone().unwrap_or_else(|| self.config.store.products.iter().map(|p| json!({"id": p.id, "title": p.id, "price": ""})).collect())
    }

    /// Resposta do modo teste (computador, editor e run).
    pub fn simulated(&self, name: &str, data: &Value, owned: &[String]) -> Value {
        match name {
            "ad.show" => json!({"ok": true, "result": if data["type"] == "rewarded" { "rewarded" } else { "closed" }}),
            "iap.products" => json!({"ok": true, "products": self.config.store.products.iter().map(|p| json!({"id": p.id, "title": p.id, "price": "(teste)"})).collect::<Vec<_>>()}),
            "iap.buy" => json!({"ok": true, "result": "ok"}),
            "iap.restore" | "iap.owned" => json!({"ok": true, "owned": owned}),
            "remote.fetch" => json!({"ok": true, "values": {}}),
            "login.start" => json!({"ok": true, "player": {"id": "teste", "name": "Jogador de teste"}}),
            "push.ask" => json!({"ok": true, "granted": true}),
            "push.opened" => json!({"ok": true, "data": null}),
            _ => json!({"ok": true}),
        }
    }

    /// Resposta que chegou para um pedido de servico.
    pub fn handle(&mut self, ask: Ask, v: &Value, owned_now: &[String]) -> Reply {
        let ok = v["ok"] == true;
        let mut r = Reply::default();
        let ev = |event: &'static str, args: Vec<Value>| Out { event, args };
        match ask {
            Ask::Silent => {}
            Ask::AdLoad(t) => { self.ready.insert(t, ok); }
            Ask::Ad(t) => {
                let res = v["result"].as_str().filter(|x| AD_RESULTS.contains(x)).unwrap_or(if ok { "closed" } else { "failed" });
                // O anuncio mostrado foi gasto: o proximo ja comeca a carregar.
                if t != "banner" { self.ready.insert(t.clone(), false); r.then.push(("ad.load", json!({"type": t}), Ask::AdLoad(t.clone()))); }
                if t != "banner" || res == "failed" { r.outs.push(ev("on_ad", vec![json!(t), json!(res)])); }
            }
            Ask::Buy(id) => {
                let res = v["result"].as_str().filter(|x| PURCHASE_RESULTS.contains(x)).unwrap_or(if ok { "ok" } else { "failed" });
                if res == "ok" && self.kind(&id).is_some_and(|k| k != ProductKind::Consumable) && !owned_now.contains(&id) {
                    let mut o = owned_now.to_vec();
                    o.push(id.clone());
                    r.owned = Some(o);
                }
                r.outs.push(ev("on_purchase", vec![json!(id), json!(res)]));
            }
            Ask::Restore | Ask::Owned => {
                if ok && let Some(list) = v["owned"].as_array() {
                    let o: Vec<String> = list.iter().filter_map(|x| x.as_str().map(String::from)).collect();
                    if ask == Ask::Restore { for id in &o { r.outs.push(ev("on_purchase", vec![json!(id), json!("restored")])); } }
                    if o != owned_now { r.owned = Some(o); }
                } else if ask == Ask::Restore {
                    r.outs.push(ev("on_purchase", vec![json!(""), json!("failed")]));
                }
            }
            Ask::Products => if ok && let Some(list) = v["products"].as_array() {
                self.products = Some(list.iter().filter(|p| p["id"].is_string()).map(|p| json!({"id": p["id"], "title": p.get("title").cloned().unwrap_or_else(|| p["id"].clone()), "price": p.get("price").cloned().unwrap_or(json!(""))})).collect());
            },
            Ask::Remote => if ok && let Some(m) = v["values"].as_object() { self.remote.extend(m.iter().map(|(k, x)| (k.clone(), x.clone()))); },
            Ask::Login => {
                self.player = v["player"].as_object().filter(|_| ok).map(|p| Value::Object(p.clone()));
                r.outs.push(ev("on_login", vec![self.player.clone().unwrap_or(Value::Null)]));
            }
            Ask::Logout => { self.player = None; r.outs.push(ev("on_login", vec![Value::Null])); }
            Ask::Push => if ok && !v["data"].is_null() { r.outs.push(ev("on_push", vec![v["data"].clone()])); },
        }
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use forja_core::services::Product;

    fn state() -> State {
        let mut s = State::default();
        s.config.store.products = vec![Product { id: "moedas".into(), kind: ProductKind::Consumable }, Product { id: "sem_anuncios".into(), kind: ProductKind::Permanent }];
        s.config.remote_defaults.insert("vidas".into(), json!(3));
        s
    }

    #[test]
    fn ads_purchases_and_login() {
        let mut s = state();
        let r = s.handle(Ask::Ad("rewarded".into()), &json!({"ok": true, "result": "rewarded"}), &[]);
        assert_eq!(r.outs, vec![Out { event: "on_ad", args: vec![json!("rewarded"), json!("rewarded")] }]);
        assert_eq!(r.then[0].0, "ad.load");
        assert!(!s.ad_ready("rewarded"));
        s.handle(Ask::AdLoad("rewarded".into()), &json!({"ok": true}), &[]);
        assert!(s.ad_ready("rewarded"));
        // Consumivel nao fica; permanente fica gravado.
        assert!(s.handle(Ask::Buy("moedas".into()), &json!({"ok": true, "result": "ok"}), &[]).owned.is_none());
        assert_eq!(s.handle(Ask::Buy("sem_anuncios".into()), &json!({"ok": true, "result": "ok"}), &[]).owned, Some(vec!["sem_anuncios".into()]));
        assert_eq!(s.handle(Ask::Buy("sem_anuncios".into()), &json!({"ok": false, "result": "cancelled"}), &[]).outs[0].args[1], json!("cancelled"));
        let r = s.handle(Ask::Restore, &json!({"ok": true, "owned": ["sem_anuncios"]}), &[]);
        assert_eq!((r.outs.len(), r.owned), (1, Some(vec!["sem_anuncios".into()])));
        s.handle(Ask::Login, &json!({"ok": true, "player": {"id": "p1", "name": "Ana"}}), &[]);
        assert_eq!(s.player().unwrap()["name"], "Ana");
        assert_eq!(s.handle(Ask::Logout, &json!({"ok": true}), &[]).outs[0].args, vec![Value::Null]);
        assert!(s.player().is_none());
        assert_eq!(s.handle(Ask::Push, &json!({"ok": true, "data": {"tela": "loja"}}), &[]).outs[0].event, "on_push");
        assert!(s.handle(Ask::Push, &json!({"ok": true, "data": null}), &[]).outs.is_empty());
    }

    #[test]
    fn remote_and_products_order() {
        let mut s = state();
        assert_eq!(s.remote("vidas", json!(1)), json!(3));
        assert_eq!(s.remote("outra", json!(1)), json!(1));
        s.handle(Ask::Remote, &json!({"ok": true, "values": {"vidas": 5}}), &[]);
        assert_eq!(s.remote("vidas", json!(1)), json!(5));
        s.overrides.insert("vidas".into(), json!(9));
        assert_eq!(s.remote("vidas", json!(1)), json!(9));
        assert_eq!(s.products()[1]["price"], "");
        s.handle(Ask::Products, &json!({"ok": true, "products": [{"id": "moedas", "title": "100 moedas", "price": "R$ 4,90"}]}), &[]);
        assert_eq!(s.products()[0]["price"], "R$ 4,90");
        assert!(event_name_ok("fase_concluida") && !event_name_ok("Fase") && !event_name_ok(&"a".repeat(41)));
    }
}
