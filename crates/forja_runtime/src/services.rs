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
//! login.token traz `provider` e os tokens (`id_token`, `server_auth_code`, `identity_token`, `authorization_code`, `nonce`),
//! no topo ou dentro de `player`; eles vao so no mapa do on_login e nunca ficam no player(). A de iap.buy traz
//! `receipt`, e a de iap.restore traz `receipts` (lista, cada um com `product`): on_receipt(id, recibo) chega logo
//! antes do on_purchase "ok" ou "restored". finish_purchase(id, recibo) manda iap.finish; sem o recibo, vai o mais antigo desse produto.
//! A game with no on_receipt has no server to ask: the engine finishes the purchase by itself after on_purchase.
//! The store is told only when the progress with the product is on the disk: in the other order, a full disk or a crash would take away
//! what the player paid for.
//!
//! A purchase can also arrive with nobody waiting (paid later, or the game closed in the middle): iap.watch is one
//! request that stays open on the phone, and what it brings becomes the same on_receipt and on_purchase "ok". It opens with the
//! game, whatever the scripts of the scene hear: a permanent product or a subscription counts right away (owns), and the events wait,
//! with the progress (WAITING_KEY) when the store won't send them again.
//!
//! LEVE: nada roda sem pedido. Config remota, lista de produtos e compras feitas sao pedidas so no primeiro uso.
use forja_core::services::{ProductKind, Services};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

pub const AD_TYPES: [&str; 3] = ["banner", "interstitial", "rewarded"];
pub const AD_RESULTS: [&str; 3] = ["rewarded", "closed", "failed"];
/// "pending": the store waits for the payment (cash, a parent's approval); the "ok" comes later, by itself.
pub const PURCHASE_RESULTS: [&str; 4] = ["ok", "cancelled", "failed", "pending"];
/// Where a banner goes: the names of the anchors of the interface.
pub const AD_PLACES: [&str; 6] = ["top", "top_left", "top_right", "bottom", "bottom_left", "bottom_right"];
pub const AUDIENCES: [&str; 3] = ["adult", "teen", "child"];
/// The product that takes away the banner and the interstitial. The rewarded ads stay: the player asks for them.
pub const NO_ADS: &str = "no_ads";
/// Seconds until what the phone couldn't bring (an ad, the prices) is asked for again.
const AGAIN: f64 = 30.0;
pub const PROVIDERS: [&str; 3] = ["google", "play_games", "apple"];
/// Tokens do login: so no evento on_login, nunca no player() nem no que fica gravado.
pub const TOKENS: [&str; 5] = ["id_token", "server_auth_code", "identity_token", "authorization_code", "nonce"];
/// Chave do progresso gravado com as compras permanentes e assinaturas ja feitas.
pub const OWNED_KEY: &str = "@compras";
/// Key of the progress with the events of the purchases that the engine finished and no script heard yet.
pub const WAITING_KEY: &str = "@compras_espera";

/// O que um pedido em andamento espera.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask { Silent, Consent, Privacy, AdLoad(String), Ad(String), Buy(String), Watch, Restore, Owned, Products, Remote, Login(String), Logout, Push, Allow }

/// An ad of one kind: on its way, ready, or it didn't come (asked for again from this time on).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Slot { Loading, Ready, Failed(f64) }

/// Evento para os scripts: nome e argumentos (JSON; null = ()).
#[derive(Debug, PartialEq)]
pub struct Out { pub event: &'static str, pub args: Vec<Value> }
impl Out {
    /// A product for the player: paid now, or given back.
    pub fn paid(&self) -> bool { self.event == "on_purchase" && (self.args[1] == "ok" || self.args[1] == "restored") }
    /// As it goes in the progress (WAITING_KEY), and back.
    pub fn kept(&self) -> Value { json!([self.event, self.args]) }
    pub fn back(v: &Value) -> Vec<Out> {
        let one = |x: &Value| Some(Out { event: ["on_receipt", "on_purchase"].into_iter().find(|e| x[0] == *e)?, args: x[1].as_array().filter(|a| a.len() == 2)?.clone() });
        v.as_array().into_iter().flatten().filter_map(one).collect()
    }
}
/// Two receipts of the same payment.
pub fn same(a: &Value, b: &Value) -> bool { ["token", "transaction_id"].iter().any(|k| a[*k].is_string() && a[*k] == b[*k]) }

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
    ads: BTreeMap<String, Slot>,
    /// Seconds since the app opened, from who calls. It also moves with the game paused.
    pub now: f64,
    /// The banner is on the screen, as far as the scripts know.
    pub banner: bool,
    /// Who is playing, from set_audience ("" = the game didn't say).
    pub audience: String,
    /// The player has the right to change the privacy choice: the game shows a button for it.
    pub privacy: bool,
    /// Events for the next step.
    pub outs: Vec<Out>,
    /// Paid purchases that no script of this scene hears: they wait for one that does.
    pub unheard: Vec<Out>,
    /// Purchases that the game gave (iap.finish): they go to the store after the progress is on the disk.
    pub closing: Vec<Value>,
    /// Some script has on_push, on_receipt (the game's own server checks the purchases).
    pub pushed: bool,
    pub server: bool,
    /// Errors of the phone already in the Console.
    pub told: BTreeSet<String>,
    remote: BTreeMap<String, Value>,
    pub overrides: BTreeMap<String, Value>,
    products: Option<Vec<Value>>,
    player: Option<Value>,
    /// Pedidos feitos uma vez por jogo, e a partir de quando cada um pode ser refeito (infinito = nunca).
    asked: BTreeMap<&'static str, f64>,
    /// Receipts that wait for finish_purchase, by product, the oldest first (only in memory).
    receipts: HashMap<String, VecDeque<Value>>,
    /// Permanent products and subscriptions paid a moment ago. The list of the store only has them after they are finished there: until
    /// it does, a list without them doesn't take them away.
    fresh: BTreeSet<String>,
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
        if let Some(v) = self.overrides.get(key) { return v.clone(); }
        let ours = self.config.remote_defaults.get(key);
        let like = if default.is_null() { ours.unwrap_or(&default) } else { &default };
        self.remote.get(key).and_then(|v| typed(v, like)).or_else(|| ours.cloned()).unwrap_or(default)
    }
    /// Nobody asked for this in this game yet, or the last answer was an error a while ago.
    pub fn first(&mut self, what: &'static str) -> bool {
        if self.asked.get(what).is_some_and(|at| self.now < *at) { return false; }
        self.asked.insert(what, f64::INFINITY);
        true
    }
    /// Asks again from the start. False = nobody had asked for it.
    pub fn forget(&mut self, what: &str) -> bool { self.asked.remove(what).is_some() }
    /// When to try again after this error. An app made without the library never gets what it brings.
    fn again(&self, v: &Value) -> f64 { if v["error"].as_str().is_some_and(|e| e.starts_with("sem_sdk")) { f64::INFINITY } else { self.now + AGAIN } }
    pub fn ad_ready(&self, t: &str) -> bool { self.ads.get(t) == Some(&Slot::Ready) }
    /// Nobody asked for this ad yet, or it didn't come and it is time to try again.
    pub fn needs_load(&self, t: &str) -> bool { match self.ads.get(t) { None => true, Some(Slot::Failed(at)) => self.now >= *at, _ => false } }
    pub fn loading(&mut self, t: &str) { self.ads.insert(t.into(), Slot::Loading); }
    /// Another age, or another privacy choice. The ads that were ready leave, and this gives their kinds, to ask again. One that
    /// didn't come doesn't need to wait any more.
    pub fn drop_ads(&mut self) -> Vec<String> {
        self.ads.retain(|_, s| !matches!(s, Slot::Failed(at) if at.is_finite()));
        let v: Vec<String> = self.ads.iter().filter(|(_, s)| **s == Slot::Ready).map(|(t, _)| t.clone()).collect();
        for t in &v { self.loading(t); }
        v
    }
    pub fn player(&self) -> Option<&Value> { self.player.as_ref() }
    /// Com quem o jogador entrou ("google", "play_games" ou "apple").
    pub fn provider(&self) -> Option<String> { self.player.as_ref()?.get("provider")?.as_str().map(String::from) }
    /// This receipt of the product or, without one, the oldest that waits (finish_purchase). It leaves the memory.
    pub fn take_receipt(&mut self, id: &str, which: Option<&Value>) -> Option<Value> {
        let all = self.receipts.get_mut(id)?;
        match which { Some(w) => all.iter().position(|x| same(x, w)).and_then(|i| all.remove(i)), None => all.pop_front() }
    }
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
            "iap.watch" => json!({"ok": true, "purchases": []}),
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
                    "apple" => { a["identity_token"] = json!(format!("test.apple.{id}")); a["authorization_code"] = json!(format!("test.apple.code.{id}")); a["nonce"] = json!(format!("test.apple.nonce.{id}")); }
                    "play_games" => a["server_auth_code"] = json!(format!("test.play_games.{id}")),
                    _ => a["id_token"] = json!(format!("test.google.{id}")),
                }
                a["test"] = json!(true);
            }
            _ => {}
        }
        a
    }
    pub fn test_receipt(&mut self, id: &str) -> Value {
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
        // Two purchases of the same product can come together. One that comes again (the game didn't finish it) is still the same.
        let all = self.receipts.entry(id.to_string()).or_default();
        match all.iter_mut().find(|x| same(x, &v)) { Some(x) => *x = v.clone(), None => all.push_back(v.clone()) }
        outs.push(Out { event: "on_receipt", args: vec![json!(id), v] });
    }

    /// Resposta que chegou para um pedido de servico.
    pub fn handle(&mut self, ask: Ask, v: &Value, owned_now: &[String]) -> Reply {
        let ok = v["ok"] == true;
        let mut r = Reply::default();
        let ev = |event: &'static str, args: Vec<Value>| Out { event, args };
        match ask {
            Ask::Silent => {}
            Ask::Consent => self.privacy = v["privacy_options"] == true,
            Ask::Privacy => if ok {
                self.privacy = v["privacy_options"] == true;
                for t in self.drop_ads() { r.then.push(("ad.load", json!({"type": t}), Ask::AdLoad(t))); }
            },
            Ask::AdLoad(t) => { self.ads.insert(t, if ok { Slot::Ready } else { Slot::Failed(self.again(v)) }); }
            Ask::Ad(t) => {
                let res = v["result"].as_str().filter(|x| AD_RESULTS.contains(x)).unwrap_or(if ok { "closed" } else { "failed" });
                // O anuncio mostrado foi gasto: o proximo ja comeca a carregar.
                if t != "banner" { self.loading(&t); r.then.push(("ad.load", json!({"type": t}), Ask::AdLoad(t.clone()))); }
                if t != "banner" || res == "failed" { r.outs.push(ev("on_ad", vec![json!(t), json!(res)])); }
            }
            Ask::Buy(id) => {
                let res = v["result"].as_str().filter(|x| PURCHASE_RESULTS.contains(x)).unwrap_or(if ok { "ok" } else { "failed" });
                if res == "ok" { self.bought(&id, &v["receipt"], owned_now, &mut r); } else { r.outs.push(ev("on_purchase", vec![json!(id), json!(res)])); }
            }
            Ask::Watch => if ok {
                for x in v["purchases"].as_array().into_iter().flatten() { if let Some(id) = x["id"].as_str() { self.bought(id, &x["receipt"], owned_now, &mut r); } }
                r.then.push(("iap.watch", json!({}), Ask::Watch));
            },
            Ask::Restore | Ask::Owned => {
                if ok && let Some(list) = v["owned"].as_array() {
                    let mut o: Vec<String> = list.iter().filter_map(|x| x.as_str().map(String::from)).collect();
                    if ask == Ask::Restore {
                        let receipts = v["receipts"].as_array().cloned().unwrap_or_default();
                        for id in &o {
                            if let Some(x) = receipts.iter().find(|x| x["product"] == json!(id)) { self.receipt(id, x, &mut r.outs); }
                            r.outs.push(ev("on_purchase", vec![json!(id), json!("restored")]));
                        }
                        r.outs.push(ev("on_restore", vec![json!(o)]));
                    }
                    self.fresh.retain(|id| !o.contains(id));
                    // Paid now and not in the store's list yet, or not in a list that isn't complete: the player still has it.
                    let still: Vec<String> = owned_now.iter().filter(|id| self.fresh.contains(*id) || v["partial"] == true && !o.contains(id)).cloned().collect();
                    o.extend(still);
                    if o != owned_now { r.owned = Some(o); }
                } else if ask == Ask::Restore {
                    r.outs.push(ev("on_purchase", vec![json!(""), json!("failed")]));
                    r.outs.push(ev("on_restore", vec![Value::Null]));
                } else { self.asked.insert("owned", self.again(v)); }
            }
            Ask::Products if !ok => { self.asked.insert("products", self.again(v)); }
            Ask::Remote if !ok => { self.asked.insert("remote", self.again(v)); }
            Ask::Products => if let Some(list) = v["products"].as_array() {
                self.products = Some(list.iter().filter(|p| p["id"].is_string()).map(|p| json!({"id": p["id"], "title": p.get("title").cloned().unwrap_or_else(|| p["id"].clone()), "price": p.get("price").cloned().unwrap_or(json!(""))})).collect());
            },
            Ask::Remote => if let Some(m) = v["values"].as_object() { self.remote.extend(m.iter().map(|(k, x)| (k.clone(), x.clone()))); },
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
        // The banner leaves as soon as the player has the product that takes the ads away.
        if self.banner && r.owned.as_ref().is_some_and(|o| o.iter().any(|x| x == NO_ADS)) {
            self.banner = false;
            r.then.push(("ad.hide", json!({"type": "banner"}), Ask::Silent));
        }
        r
    }
    /// A product that was paid: what is kept, its receipt and the event.
    fn bought(&mut self, id: &str, receipt: &Value, owned_now: &[String], r: &mut Reply) {
        if self.kind(id).is_some_and(|k| k != ProductKind::Consumable) {
            let o = r.owned.get_or_insert_with(|| owned_now.to_vec());
            if !o.iter().any(|x| x == id) { o.push(id.into()); }
            self.fresh.insert(id.into());
        }
        self.receipt(id, receipt, &mut r.outs);
        // Google can sell several units in one payment (a choice of each product in the Play Console): one "ok" for each. A game with a
        // server reads `quantity` in the receipt.
        let many = if self.server || self.kind(id) != Some(ProductKind::Consumable) { 1 } else { receipt["quantity"].as_u64().unwrap_or(1).clamp(1, 99) };
        for _ in 0..many { r.outs.push(Out { event: "on_purchase", args: vec![json!(id), json!("ok")] }); }
    }
}

/// Remote Config only knows text: the value gets the type of the default. None = the text doesn't fit it.
fn typed(v: &Value, like: &Value) -> Option<Value> {
    let Some(t) = v.as_str().map(str::trim) else { return Some(v.clone()) };
    match like {
        Value::Bool(_) => match t.to_lowercase().as_str() { "true" | "1" | "yes" | "y" | "on" | "t" => Some(json!(true)), "false" | "0" | "no" | "n" | "off" | "f" | "" => Some(json!(false)), _ => None },
        Value::Number(n) => match t.parse::<i64>() { Ok(i) if !n.is_f64() => Some(json!(i)), _ => t.parse::<f64>().ok().filter(|x| x.is_finite()).map(|x| json!(x)) },
        Value::Array(_) => serde_json::from_str(t).ok().filter(Value::is_array),
        Value::Object(_) => serde_json::from_str(t).ok().filter(Value::is_object),
        _ => Some(v.clone()),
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

    /// What was just paid isn't in the store's list yet: the list doesn't take it away. From the moment it is there, the list decides.
    #[test]
    fn a_product_paid_now_stays_until_the_store_knows_it() {
        let mut s = state();
        let have = |r: Reply, now: &[String]| r.owned.unwrap_or_else(|| now.to_vec());
        let o = have(s.handle(Ask::Watch, &json!({"ok": true, "purchases": [{"id": "sem_anuncios", "receipt": {"token": "t1"}}]}), &[]), &[]);
        assert_eq!(o, ["sem_anuncios"]);
        let o = have(s.handle(Ask::Owned, &json!({"ok": true, "owned": []}), &o), &o);
        assert_eq!(o, ["sem_anuncios"], "paid, and the game didn't finish it yet");
        let o = have(s.handle(Ask::Owned, &json!({"ok": true, "owned": ["sem_anuncios"]}), &o), &o);
        assert_eq!(o, ["sem_anuncios"]);
        assert!(have(s.handle(Ask::Owned, &json!({"ok": true, "owned": []}), &o), &o).is_empty(), "the money went back");
        assert_eq!(have(s.handle(Ask::Owned, &json!({"ok": true, "owned": ["moedas"], "partial": true}), &["sem_anuncios".into()]), &[]), ["moedas", "sem_anuncios"], "a list that isn't complete");
        // An answer that is an error says nothing about what the player has.
        assert!(s.handle(Ask::Owned, &json!({"ok": false, "error": "no_internet: x"}), &["sem_anuncios".into()]).owned.is_none());
    }

    /// Each purchase of the same product has its own receipt, finished in the order they came; one that comes again isn't another one.
    #[test]
    fn two_purchases_of_the_same_product() {
        let mut s = state();
        let two = json!({"ok": true, "purchases": [{"id": "moedas", "receipt": {"token": "t1"}}, {"id": "moedas", "receipt": {"token": "t2"}}]});
        assert_eq!(s.handle(Ask::Watch, &two, &[]).outs.iter().filter(|o| o.event == "on_purchase").count(), 2);
        s.handle(Ask::Buy("moedas".into()), &json!({"ok": true, "result": "ok", "receipt": {"token": "t2", "order_id": "o2"}}), &[]);
        let next = |s: &mut State| s.take_receipt("moedas", None);
        assert_eq!(next(&mut s).unwrap()["token"], "t1");
        assert_eq!(next(&mut s).unwrap()["order_id"], "o2");
        assert!(next(&mut s).is_none() && s.take_receipt("sem_anuncios", None).is_none());
        // The server approved the second one: that is the one that leaves, and one that isn't there takes nothing.
        s.handle(Ask::Watch, &two, &[]);
        assert_eq!(s.take_receipt("moedas", Some(&json!({"token": "t2", "product": "moedas"}))).unwrap()["token"], "t2");
        assert!(s.take_receipt("moedas", Some(&json!({"token": "t3"}))).is_none());
        assert_eq!(next(&mut s).unwrap()["token"], "t1");
    }

    /// Several units in one payment: one "ok" for each. A game with a server gets one, and reads the number in the receipt.
    #[test]
    fn several_units_in_one_payment() {
        let mut s = state();
        let three = |id: &str| json!({"ok": true, "purchases": [{"id": id, "receipt": {"token": "t1", "quantity": 3}}]});
        let given = |s: &mut State, id: &str| s.handle(Ask::Watch, &three(id), &[]).outs.iter().filter(|o| o.event == "on_purchase").count();
        assert_eq!((given(&mut s, "moedas"), given(&mut s, "sem_anuncios")), (3, 1));
        s.server = true;
        assert_eq!(given(&mut s, "moedas"), 1);
    }

    /// The events that wait for a script go in the progress and come back the same; what isn't one of them is left out.
    #[test]
    fn waiting_events_in_the_progress() {
        let mut s = state();
        let outs = s.handle(Ask::Watch, &json!({"ok": true, "purchases": [{"id": "sem_anuncios", "receipt": {"token": "t1"}}]}), &[]).outs;
        assert_eq!(Out::back(&Value::from(outs.iter().map(Out::kept).collect::<Vec<_>>())), outs);
        assert!(Out::back(&json!([["on_ad", ["rewarded", "closed"]], ["on_purchase", ["x"]], 3, null])).is_empty() && Out::back(&Value::Null).is_empty());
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
        assert_eq!((r.outs.len(), r.owned), (2, Some(vec!["sem_anuncios".into()])));
        assert_eq!(r.outs[1], Out { event: "on_restore", args: vec![json!(["sem_anuncios"])] });
        assert_eq!(s.handle(Ask::Restore, &json!({"ok": false, "error": "no_internet: x"}), &[]).outs[1], Out { event: "on_restore", args: vec![Value::Null] });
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
        let r = s.handle(Ask::Login("apple".into()), &json!({"ok": true, "provider": "apple", "identity_token": "jwt", "authorization_code": "code", "nonce": "once",
            "player": {"id": "p1", "name": "Ana"}}), &[]);
        let ev = &r.outs[0].args[0];
        assert_eq!((ev["provider"].as_str(), ev["identity_token"].as_str(), ev["authorization_code"].as_str(), ev["nonce"].as_str()), (Some("apple"), Some("jwt"), Some("code"), Some("once")));
        assert_eq!(s.player(), Some(&json!({"id": "p1", "name": "Ana", "provider": "apple"})), "player() keeps no token");
        // Tokens inside player (another native layout) and no provider in the answer: the one asked for.
        s.handle(Ask::Login("google".into()), &json!({"ok": true, "player": {"id": "p2", "name": "Bia", "id_token": "g"}}), &[]);
        assert_eq!(s.player(), Some(&json!({"id": "p2", "name": "Bia", "provider": "google"})));
        let receipt = json!({"store": "google", "product": "moedas", "token": "t1", "order_id": "GPA.1", "package": "com.x"});
        let r = s.handle(Ask::Buy("moedas".into()), &json!({"ok": true, "result": "ok", "receipt": receipt.clone()}), &[]);
        assert_eq!(r.outs.iter().map(|o| o.event).collect::<Vec<_>>(), ["on_receipt", "on_purchase"]);
        assert_eq!(r.outs[0].args, vec![json!("moedas"), receipt.clone()]);
        assert_eq!(s.take_receipt("moedas", None).unwrap()["token"], "t1");
        assert!(s.take_receipt("moedas", None).is_none());
        // Cancelled: no receipt. Old native app without receipt: only on_purchase, as before.
        assert_eq!(s.handle(Ask::Buy("moedas".into()), &json!({"ok": false, "result": "cancelled", "receipt": receipt}), &[]).outs.len(), 1);
        assert_eq!(s.handle(Ask::Buy("moedas".into()), &json!({"ok": true, "result": "ok"}), &[]).outs.len(), 1);
        let r = s.handle(Ask::Restore, &json!({"ok": true, "owned": ["sem_anuncios"], "receipts": [{"store": "apple", "product": "sem_anuncios", "signed_transaction": "jws"}]}), &[]);
        assert_eq!(r.outs.iter().map(|o| (o.event, o.args[0].clone())).collect::<Vec<_>>(), [("on_receipt", json!("sem_anuncios")), ("on_purchase", json!("sem_anuncios")), ("on_restore", json!(["sem_anuncios"]))]);
        // Test mode: fake values with test: true, also over a bot answer.
        let a = s.test_values("iap.buy", &json!({"id": "moedas"}), json!({"ok": true, "result": "ok"}), &[]);
        assert_eq!(a["receipt"], json!({"store": "test", "product": "moedas", "token": "test-purchase-1", "signed_transaction": "test.jws.1", "test": true}));
        assert!(s.test_values("iap.buy", &json!({"id": "moedas"}), json!({"ok": false, "result": "cancelled"}), &[]).get("receipt").is_none());
        let a = s.test_values("login.start", &json!({"provider": "google"}), s.simulated("login.start", &json!({}), &[]), &[]);
        assert_eq!((a["id_token"].as_str(), a["test"].as_bool()), (Some("test.google.teste"), Some(true)));
        let a = s.test_values("iap.restore", &json!({}), json!({"ok": true, "owned": ["sem_anuncios"]}), &[]);
        assert_eq!(a["receipts"][0]["token"], "test-purchase-2");
    }

    /// An ad that didn't come is asked for again after a while; in an app without ads, never. Another age or another privacy choice
    /// asks for the ready ones again.
    #[test]
    fn an_ad_that_fails_is_asked_for_again() {
        let mut s = state();
        let load = || Ask::AdLoad("rewarded".into());
        assert!(s.needs_load("rewarded"));
        s.loading("rewarded");
        assert!(!s.needs_load("rewarded") && !s.ad_ready("rewarded"));
        s.now = 10.0;
        s.handle(load(), &json!({"ok": false, "error": "no_consent: x"}), &[]);
        assert!(!s.needs_load("rewarded") && !s.ad_ready("rewarded"));
        s.now = 10.0 + AGAIN;
        assert!(s.needs_load("rewarded"));
        // The same for the prices, the purchases already made and Remote Config.
        for (what, ask) in [("products", Ask::Products), ("owned", Ask::Owned), ("remote", Ask::Remote)] {
            assert!(s.first(what) && !s.first(what), "{what}");
            s.handle(ask.clone(), &json!({"ok": false, "error": "no_internet: x"}), &[]);
            assert!(!s.first(what), "{what}");
            s.now += AGAIN;
            assert!(s.first(what), "{what}");
            s.handle(ask, &json!({"ok": true, "owned": []}), &[]);
            s.now += AGAIN;
            assert!(!s.first(what) && s.forget(what) && !s.forget(what), "{what}");
        }
        s.handle(load(), &json!({"ok": false, "error": "sem_sdk: x"}), &[]);
        s.now = 1e9;
        assert!(!s.needs_load("rewarded"));
        s.handle(load(), &json!({"ok": true}), &[]);
        s.loading("interstitial");
        let r = s.handle(Ask::Privacy, &json!({"ok": true, "privacy_options": true}), &[]);
        assert_eq!(r.then, [("ad.load", json!({"type": "rewarded"}), load())], "only what was ready");
        assert!(s.privacy && !s.ad_ready("rewarded") && s.drop_ads().is_empty());
        // The one that failed before the new choice doesn't wait.
        s.handle(load(), &json!({"ok": false, "error": "no_consent: x"}), &[]);
        assert!(!s.needs_load("rewarded") && s.drop_ads().is_empty() && s.needs_load("rewarded"));
        s.handle(Ask::Consent, &json!({"ok": true, "privacy_options": false}), &[]);
        assert!(!s.privacy);
    }

    /// Paid later, or the game closed in the middle: the same events as a purchase just made, and the phone keeps watching.
    #[test]
    fn a_purchase_that_nobody_waits_for() {
        let mut s = state();
        s.config.store.products.push(Product { id: NO_ADS.into(), kind: ProductKind::Permanent });
        assert_eq!(s.handle(Ask::Buy("moedas".into()), &json!({"ok": true, "result": "pending"}), &[]).outs, [Out { event: "on_purchase", args: vec![json!("moedas"), json!("pending")] }]);
        s.banner = true;
        let r = s.handle(Ask::Watch, &json!({"ok": true, "purchases": [{"id": "moedas", "receipt": {"token": "t1"}}, {"id": NO_ADS, "receipt": {"token": "t2"}}]}), &["outro".into()]);
        assert_eq!(r.outs.iter().map(|o| (o.event, o.args[0].as_str().unwrap())).collect::<Vec<_>>(), [("on_receipt", "moedas"), ("on_purchase", "moedas"), ("on_receipt", NO_ADS), ("on_purchase", NO_ADS)]);
        assert_eq!(r.owned, Some(vec!["outro".into(), NO_ADS.into()]));
        assert_eq!(r.then.iter().map(|t| t.0).collect::<Vec<_>>(), ["iap.watch", "ad.hide"], "it watches again, and no_ads takes the banner away");
        assert!(!s.banner && s.take_receipt("moedas", None).is_some());
        assert!(s.handle(Ask::Watch, &json!({"ok": false, "error": "sem_sdk: x"}), &[]).then.is_empty(), "without a store, nothing to watch");
    }

    /// The server sends text; the game gets the type of its default, and the default when the text doesn't fit.
    #[test]
    fn remote_values_get_the_type_of_the_default() {
        let mut s = state();
        s.handle(Ask::Remote, &json!({"ok": true, "values": {"vidas": "5", "chuva": "true", "forca": "2", "taxa": "0.5", "texto": "12", "ruim": "abc", "lista": "[1, 2]", "mapa": "{\"a\": 1}"}}), &[]);
        for (k, d, want) in [("vidas", json!(1), json!(5)), ("chuva", json!(false), json!(true)), ("forca", json!(1.0), json!(2.0)), ("taxa", json!(1), json!(0.5)), ("texto", json!("x"), json!("12")),
            ("ruim", json!(7), json!(7)), ("ruim", json!(true), json!(true)), ("lista", json!([]), json!([1, 2])), ("mapa", json!({}), json!({"a": 1})), ("lista", json!({}), json!({})),
            // With no type in the script, the one of forja.json; with none anywhere, the text.
            ("vidas", Value::Null, json!(5)), ("texto", Value::Null, json!("12"))] {
            assert_eq!(s.remote(k, d.clone()), want, "{k} {d}");
        }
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
