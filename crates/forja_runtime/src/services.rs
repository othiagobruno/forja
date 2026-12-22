//! Servicos do celular no script (peca 15, docs/MOBILE_SERVICES.md §4): anuncios, compras, analytics, travamentos,
//! config remota, login, notificacoes, consentimento e avaliacao, por cima da ponte `native` do device.rs.
//!
//! Cada funcao manda um pedido com nome fixo (ad.show, iap.buy...) que o lado nativo atende. A resposta nao vai
//! para on_native: vira on_ad, on_purchase, on_login ou on_push em todos os scripts que tem o evento, e atualiza o
//! que o script le na hora (owns, products, remote, player, ad_ready). No computador, no editor e no `run` a
//! resposta e o modo teste (anuncio entrega o premio, loja aprova, jogador de teste); bot_ad, bot_purchase,
//! remote_set e bot_native escolhem outra.
//!
//! Os pedidos nao tem dono: sobrevivem a troca de cena (uma compra feita antes de load_scene chega depois).
//!
//! Tokens e recibos (para o servidor do jogo conferir, docs/MOBILE_SERVICES.md §4.1): a resposta de login.start e
//! login.token traz `provider` e os tokens (`id_token`, `server_auth_code`, `identity_token`, `authorization_code`),
//! no topo ou dentro de `player`; eles vao so no mapa do on_login e nunca ficam no player(). A de iap.buy traz
//! `receipt`, e a de iap.restore traz `receipts` (lista, cada um com `product`): on_receipt(id, recibo) chega logo
//! antes do on_purchase "ok" ou "restored". finish_purchase(id) manda iap.finish com o ultimo recibo desse produto.
//!
//! LEVE: nada roda sem pedido. Config remota, lista de produtos e compras feitas sao pedidas so no primeiro uso.
use forja_core::services::{ProductKind, Services};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub const AD_TYPES: [&str; 3] = ["banner", "interstitial", "rewarded"];
pub const AD_RESULTS: [&str; 3] = ["rewarded", "closed", "failed"];
pub const PURCHASE_RESULTS: [&str; 3] = ["ok", "cancelled", "failed"];
pub const PROVIDERS: [&str; 3] = ["google", "play_games", "apple"];
/// Tokens do login: so no evento on_login, nunca no player() nem no que fica gravado.
pub const TOKENS: [&str; 4] = ["id_token", "server_auth_code", "identity_token", "authorization_code"];
/// Chave do progresso gravado com as compras permanentes e assinaturas ja feitas.
pub const OWNED_KEY: &str = "@compras";

/// O que um pedido em andamento espera.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask { Silent, AdLoad(String), Ad(String), Buy(String), Restore, Owned, Products, Remote, Login(String), Logout, Push, Allow }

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
    /// Ultimo recibo de cada produto, para finish_purchase (so na memoria).
    receipts: HashMap<String, Value>,
    /// Numero das compras de teste (test-purchase-<n>).
    test_n: u32,
}

/// Nome de evento do Analytics: letras minusculas, numeros e _, comecando com letra, ate 40.
pub fn event_name_ok(n: &str) -> bool {
    !n.is_empty() && n.len() <= 40 && n.starts_with(|c: char| c.is_ascii_lowercase()) && n.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}
pub fn check_one(what: &str, v: &str, ok: &[&str]) -> Result<(), String> {
    if ok.contains(&v) { Ok(()) } else { Err(format!("{what} '{v}' doesn't exist; use {}", ok.iter().map(|x| format!("\"{x}\"")).collect::<Vec<_>>().join(", "))) }
}

impl State {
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
    /// Com quem o jogador entrou ("google", "play_games" ou "apple").
    pub fn provider(&self) -> Option<String> { self.player.as_ref()?.get("provider")?.as_str().map(String::from) }
    /// Ultimo recibo do produto (finish_purchase), que sai da memoria.
    pub fn take_receipt(&mut self, id: &str) -> Option<Value> { self.receipts.remove(id) }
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
            "login.token" => match &self.player { Some(p) => json!({"ok": true, "player": p}), None => json!({"ok": false}) },
            "push.ask" => json!({"ok": true, "granted": true}),
            "push.opened" => json!({"ok": true, "data": null}),
            _ => json!({"ok": true}),
        }
    }

    /// Modo teste (computador e run): o que a loja e o login de verdade mandariam para o servidor do jogo, com
    /// valores falsos e `test: true`, tambem quando a resposta veio do bot (bot_purchase, bot_native).
    pub fn test_values(&mut self, name: &str, data: &Value, mut a: Value, owned: &[String]) -> Value {
        let ok = a["ok"] == true;
        match name {
            "iap.buy" if a.get("receipt").is_none() && a["result"].as_str().map_or(ok, |r| r == "ok") => {
                let id = data["id"].as_str().unwrap_or("").to_string();
                a["receipt"] = self.test_receipt(&id);
            }
            "iap.restore" if ok && a.get("receipts").is_none() => {
                let ids: Vec<String> = a["owned"].as_array().map(|l| l.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_else(|| owned.to_vec());
                a["receipts"] = Value::Array(ids.iter().map(|id| self.test_receipt(id)).collect());
            }
            "login.start" | "login.token" if ok && a["player"].is_object() && !TOKENS.iter().any(|k| a.get(*k).is_some() || a["player"].get(*k).is_some()) => {
                let provider = data["provider"].as_str().map(String::from).or_else(|| self.provider()).unwrap_or_else(|| "google".into());
                let id = a["player"]["id"].as_str().unwrap_or("teste").to_string();
                a["provider"] = json!(provider);
                match provider.as_str() {
                    "apple" => { a["identity_token"] = json!(format!("test.apple.{id}")); a["authorization_code"] = json!(format!("test.apple.code.{id}")); }
                    "play_games" => a["server_auth_code"] = json!(format!("test.play_games.{id}")),
                    _ => a["id_token"] = json!(format!("test.google.{id}")),
                }
                a["test"] = json!(true);
            }
            _ => {}
        }
        a
    }
    fn test_receipt(&mut self, id: &str) -> Value {
        self.test_n += 1;
        let n = self.test_n;
        json!({"store": "test", "product": id, "token": format!("test-purchase-{n}"), "signed_transaction": format!("test.jws.{n}"), "test": true})
    }
    /// Recibo que chegou: fica para finish_purchase e vira on_receipt(id, recibo).
    fn receipt(&mut self, id: &str, r: &Value, outs: &mut Vec<Out>) {
        let Some(m) = r.as_object() else { return };
        let mut m = m.clone();
        m.entry("product").or_insert_with(|| json!(id));
        let v = Value::Object(m);
        self.receipts.insert(id.to_string(), v.clone());
        outs.push(Out { event: "on_receipt", args: vec![json!(id), v] });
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
                if res == "ok" { self.receipt(&id, &v["receipt"], &mut r.outs); }
                r.outs.push(ev("on_purchase", vec![json!(id), json!(res)]));
            }
            Ask::Restore | Ask::Owned => {
                if ok && let Some(list) = v["owned"].as_array() {
                    let o: Vec<String> = list.iter().filter_map(|x| x.as_str().map(String::from)).collect();
                    if ask == Ask::Restore {
                        let receipts = v["receipts"].as_array().cloned().unwrap_or_default();
                        for id in &o {
                            if let Some(x) = receipts.iter().find(|x| x["product"] == json!(id)) { self.receipt(id, x, &mut r.outs); }
                            r.outs.push(ev("on_purchase", vec![json!(id), json!("restored")]));
                        }
                    }
                    if o != owned_now { r.owned = Some(o); }
                } else if ask == Ask::Restore {
                    r.outs.push(ev("on_purchase", vec![json!(""), json!("failed")]));
                }
            }
            Ask::Products => if ok && let Some(list) = v["products"].as_array() {
                self.products = Some(list.iter().filter(|p| p["id"].is_string()).map(|p| json!({"id": p["id"], "title": p.get("title").cloned().unwrap_or_else(|| p["id"].clone()), "price": p.get("price").cloned().unwrap_or(json!(""))})).collect());
            },
            Ask::Remote => if ok && let Some(m) = v["values"].as_object() { self.remote.extend(m.iter().map(|(k, x)| (k.clone(), x.clone()))); },
            Ask::Login(asked) => {
                // The event gets the provider and the tokens; player() keeps the player without the tokens.
                let event = v["player"].as_object().filter(|_| ok).map(|p| {
                    let mut m = p.clone();
                    for k in TOKENS.iter().copied().chain(["provider", "test"]) { if let Some(x) = v.get(k) { m.insert(k.into(), x.clone()); } }
                    if !m.contains_key("provider") && !asked.is_empty() { m.insert("provider".into(), json!(asked)); }
                    m
                });
                self.player = event.as_ref().map(|m| { let mut p = m.clone(); for k in TOKENS { p.remove(k); } p.remove("test"); Value::Object(p) });
                r.outs.push(ev("on_login", vec![event.map(Value::Object).unwrap_or(Value::Null)]));
            }
            Ask::Logout => { self.player = None; r.outs.push(ev("on_login", vec![Value::Null])); }
            // With no service or no answer the game can't count on it either: false.
            Ask::Allow => r.outs.push(ev("on_push_permission", vec![json!(ok && v["granted"] == true)])),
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
        s.handle(Ask::Login("google".into()), &json!({"ok": true, "player": {"id": "p1", "name": "Ana"}}), &[]);
        assert_eq!(s.player().unwrap()["name"], "Ana");
        assert_eq!(s.handle(Ask::Logout, &json!({"ok": true}), &[]).outs[0].args, vec![Value::Null]);
        assert!(s.player().is_none());
        assert_eq!(s.handle(Ask::Push, &json!({"ok": true, "data": {"tela": "loja"}}), &[]).outs[0].event, "on_push");
        assert!(s.handle(Ask::Push, &json!({"ok": true, "data": null}), &[]).outs.is_empty());
        for (v, yes) in [(json!({"ok": true, "granted": true}), true), (json!({"ok": true, "granted": false}), false), (json!({"ok": false, "error": "x"}), false)] {
            let o = &s.handle(Ask::Allow, &v, &[]).outs[0];
            assert!(o.event == "on_push_permission" && o.args == vec![json!(yes)], "{v}");
        }
    }

    /// Tokens so no evento; recibo antes do on_purchase "ok" e "restored", guardado para finish_purchase.
    #[test]
    fn login_tokens_and_purchase_receipts() {
        let mut s = state();
        let r = s.handle(Ask::Login("apple".into()), &json!({"ok": true, "provider": "apple", "identity_token": "jwt", "authorization_code": "code",
            "player": {"id": "p1", "name": "Ana"}}), &[]);
        let ev = &r.outs[0].args[0];
        assert_eq!((ev["provider"].as_str(), ev["identity_token"].as_str(), ev["authorization_code"].as_str()), (Some("apple"), Some("jwt"), Some("code")));
        assert_eq!(s.player(), Some(&json!({"id": "p1", "name": "Ana", "provider": "apple"})), "player() keeps no token");
        // Tokens inside player (another native layout) and no provider in the answer: the one asked for.
        s.handle(Ask::Login("google".into()), &json!({"ok": true, "player": {"id": "p2", "name": "Bia", "id_token": "g"}}), &[]);
        assert_eq!(s.player(), Some(&json!({"id": "p2", "name": "Bia", "provider": "google"})));
        let receipt = json!({"store": "google", "product": "moedas", "token": "t1", "order_id": "GPA.1", "package": "com.x"});
        let r = s.handle(Ask::Buy("moedas".into()), &json!({"ok": true, "result": "ok", "receipt": receipt.clone()}), &[]);
        assert_eq!(r.outs.iter().map(|o| o.event).collect::<Vec<_>>(), ["on_receipt", "on_purchase"]);
        assert_eq!(r.outs[0].args, vec![json!("moedas"), receipt.clone()]);
        assert_eq!(s.take_receipt("moedas").unwrap()["token"], "t1");
        assert!(s.take_receipt("moedas").is_none());
        // Cancelled: no receipt. Old native app without receipt: only on_purchase, as before.
        assert_eq!(s.handle(Ask::Buy("moedas".into()), &json!({"ok": false, "result": "cancelled", "receipt": receipt}), &[]).outs.len(), 1);
        assert_eq!(s.handle(Ask::Buy("moedas".into()), &json!({"ok": true, "result": "ok"}), &[]).outs.len(), 1);
        let r = s.handle(Ask::Restore, &json!({"ok": true, "owned": ["sem_anuncios"], "receipts": [{"store": "apple", "product": "sem_anuncios", "signed_transaction": "jws"}]}), &[]);
        assert_eq!(r.outs.iter().map(|o| (o.event, o.args[0].clone())).collect::<Vec<_>>(), [("on_receipt", json!("sem_anuncios")), ("on_purchase", json!("sem_anuncios"))]);
        // Test mode: fake values with test: true, also over a bot answer.
        let a = s.test_values("iap.buy", &json!({"id": "moedas"}), json!({"ok": true, "result": "ok"}), &[]);
        assert_eq!(a["receipt"], json!({"store": "test", "product": "moedas", "token": "test-purchase-1", "signed_transaction": "test.jws.1", "test": true}));
        assert!(s.test_values("iap.buy", &json!({"id": "moedas"}), json!({"ok": false, "result": "cancelled"}), &[]).get("receipt").is_none());
        let a = s.test_values("login.start", &json!({"provider": "google"}), s.simulated("login.start", &json!({}), &[]), &[]);
        assert_eq!((a["id_token"].as_str(), a["test"].as_bool()), (Some("test.google.teste"), Some(true)));
        let a = s.test_values("iap.restore", &json!({}), json!({"ok": true, "owned": ["sem_anuncios"]}), &[]);
        assert_eq!(a["receipts"][0]["token"], "test-purchase-2");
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
