//! Servicos do celular no `forja.json` (`services`): Firebase (Analytics, Crashlytics, Remote Config,
//! mensagens), AdMob, compras no app, login e notificacoes. Formato de docs/SERVICOS_MOBILE.md §5.
//! Aqui so o formato e a conferencia; quem liga cada servico no app e o build (Etapa 0 do Mateus).
use crate::project::Issue;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::{BTreeMap, BTreeSet}, path::Path};

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Services {
    #[serde(skip_serializing_if = "Firebase::is_default")]
    pub firebase: Firebase,
    /// Valores padrao do Remote Config (numero, texto ou sim/nao), usados ate o Firebase responder
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub remote_defaults: BTreeMap<String, Value>,
    #[serde(skip_serializing_if = "AdMob::is_default")]
    pub admob: AdMob,
    #[serde(skip_serializing_if = "Store::is_default")]
    pub store: Store,
    #[serde(skip_serializing_if = "Login::is_default")]
    pub login: Login,
    #[serde(skip_serializing_if = "Push::is_default")]
    pub push: Push,
}
impl Services { pub fn is_default(&self) -> bool { *self == Self::default() } }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Firebase {
    /// google-services.json do console do Firebase, dentro do projeto (como config/google-services.json)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub android: Option<String>,
    /// GoogleService-Info.plist, dentro do projeto (como config/GoogleService-Info.plist)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ios: Option<String>,
    #[serde(skip_serializing_if = "no")]
    pub analytics: bool,
    #[serde(skip_serializing_if = "no")]
    pub crashlytics: bool,
    #[serde(skip_serializing_if = "no")]
    pub remote_config: bool,
    /// Notificacoes pelo Firebase Cloud Messaging
    #[serde(skip_serializing_if = "no")]
    pub messaging: bool,
}
impl Firebase {
    pub fn is_default(&self) -> bool { *self == Self::default() }
    /// Algum servico do Firebase ligado.
    pub fn on(&self) -> bool { self.analytics || self.crashlytics || self.remote_config || self.messaging }
}
fn no(b: &bool) -> bool { !b }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct AdMob {
    /// Id do app no AdMob para Android: ca-app-pub-0000000000000000~0000000000
    #[serde(skip_serializing_if = "Option::is_none")]
    pub android_app_id: Option<String>,
    /// Id do app no AdMob para iPhone
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ios_app_id: Option<String>,
    #[serde(skip_serializing_if = "Units::is_default")]
    pub units: Units,
}
impl AdMob { pub fn is_default(&self) -> bool { *self == Self::default() } }

/// Blocos de anuncio: ca-app-pub-0000000000000000/0000000000
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Units {
    #[serde(skip_serializing_if = "Unit::is_default")]
    pub banner: Unit,
    #[serde(skip_serializing_if = "Unit::is_default")]
    pub interstitial: Unit,
    #[serde(skip_serializing_if = "Unit::is_default")]
    pub rewarded: Unit,
}
impl Units { pub fn is_default(&self) -> bool { *self == Self::default() } }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Unit {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub android: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ios: Option<String>,
}
impl Unit { pub fn is_default(&self) -> bool { *self == Self::default() } }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Store {
    /// Produtos a venda, com o mesmo id cadastrado na Google Play e na App Store
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub products: Vec<Product>,
}
impl Store { pub fn is_default(&self) -> bool { *self == Self::default() } }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Product {
    /// Id do produto nas lojas, como coins_100 ou no_ads
    pub id: String,
    pub kind: ProductKind,
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ProductKind {
    /// Gasta e compra de novo (moedas, vidas)
    Consumable,
    /// Compra uma vez e fica (sem anuncios, fase extra)
    Permanent,
    /// Paga por periodo e vale enquanto estiver ativa (passe do mes). No script, owns(id) diz se esta ativa
    Subscription,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Login {
    /// Client ID "Web" do Google (termina em .apps.googleusercontent.com)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub google_web_client_id: Option<String>,
    /// Client ID do Google para iOS
    #[serde(skip_serializing_if = "Option::is_none")]
    pub google_ios_client_id: Option<String>,
    /// Entrar com a Apple (obrigatorio no iPhone quando ha login com o Google)
    #[serde(skip_serializing_if = "no")]
    pub apple: bool,
}
impl Login { pub fn is_default(&self) -> bool { *self == Self::default() } }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Push {
    /// Notificacoes marcadas pelo proprio jogo (lembrete de vidas cheias)
    #[serde(skip_serializing_if = "no")]
    pub local: bool,
    /// Notificacoes enviadas pelo servidor (Firebase Cloud Messaging)
    #[serde(skip_serializing_if = "no")]
    pub remote: bool,
}
impl Push { pub fn is_default(&self) -> bool { *self == Self::default() } }

fn issue(field: &'static str, message: impl Into<String>, fix: impl Into<String>) -> Issue { Issue { field, message: message.into(), fix: fix.into() } }

/// `ca-app-pub-` + 16 numeros + `sep` + 10 numeros (o AdMob as vezes usa menos numeros: aceita de 1 a 20).
fn admob_id(s: &str, sep: char) -> bool {
    let Some(rest) = s.trim().strip_prefix("ca-app-pub-") else { return false };
    let Some((a, b)) = rest.split_once(sep) else { return false };
    let num = |x: &str| (1..=20).contains(&x.len()) && x.chars().all(|c| c.is_ascii_digit());
    num(a) && num(b)
}

/// Arquivo de configuracao dentro do projeto, com o nome que o console do Firebase da.
fn config_file(root: &Path, field: &'static str, path: &Option<String>, want: &str, v: &mut Vec<Issue>) {
    let Some(p) = path.as_deref().map(str::trim).filter(|p| !p.is_empty()) else { return };
    let inside = !Path::new(p).is_absolute() && !p.split(['/', '\\']).any(|s| s == "..");
    if !inside { v.push(issue(field, format!("'{p}' fica fora do projeto"), "Copie o arquivo para a pasta config do projeto e escolha ele de novo")); return }
    if !root.join(p).is_file() { v.push(issue(field, format!("o arquivo '{p}' nao existe"), format!("Baixe o {want} no console do Firebase e coloque em config/"))); return }
    if !p.ends_with(want) { v.push(issue(field, format!("'{p}' nao e o {want}"), format!("Use o {want} que o console do Firebase baixa para este app"))); }
}

/// Confere o bloco `services`. Campos no formato services.admob.android_app_id.
pub fn check(root: &Path, s: &Services) -> Vec<Issue> {
    let mut v = vec![];
    let f = &s.firebase;
    config_file(root, "services.firebase.android", &f.android, "google-services.json", &mut v);
    config_file(root, "services.firebase.ios", &f.ios, "GoogleService-Info.plist", &mut v);
    let has = |o: &Option<String>| o.as_deref().is_some_and(|x| !x.trim().is_empty());
    if f.on() && !has(&f.android) && !has(&f.ios) {
        v.push(issue("services.firebase", "o Firebase esta ligado, mas falta o arquivo de configuracao", "Baixe o google-services.json (Android) ou o GoogleService-Info.plist (iPhone) no console do Firebase e coloque em config/"));
    }
    for (k, x) in &s.remote_defaults {
        if k.trim().is_empty() { v.push(issue("services.remote_defaults", "um valor do Remote Config esta sem nome", "De um nome a cada valor, como lives_max")); }
        else if !(x.is_number() || x.is_string() || x.is_boolean()) { v.push(issue("services.remote_defaults", format!("'{k}' precisa ser numero, texto ou sim/nao"), "Troque por um numero (5), um texto (\"azul\") ou true/false")); }
    }

    let a = &s.admob;
    let app = |field: &'static str, id: &Option<String>, v: &mut Vec<Issue>| {
        if let Some(x) = id.as_deref().filter(|x| !x.trim().is_empty()) && !admob_id(x, '~') {
            v.push(issue(field, format!("'{x}' nao e um id de app do AdMob"), "Copie do AdMob o id do app, no formato ca-app-pub-0000000000000000~0000000000 (com ~)"));
        }
    };
    app("services.admob.android_app_id", &a.android_app_id, &mut v);
    app("services.admob.ios_app_id", &a.ios_app_id, &mut v);
    let units = [("services.admob.units.banner", &a.units.banner), ("services.admob.units.interstitial", &a.units.interstitial), ("services.admob.units.rewarded", &a.units.rewarded)];
    for (field, u) in units {
        for (x, app_id, os) in [(&u.android, &a.android_app_id, "Android"), (&u.ios, &a.ios_app_id, "iPhone")] {
            let Some(x) = x.as_deref().filter(|x| !x.trim().is_empty()) else { continue };
            if !admob_id(x, '/') { v.push(issue(field, format!("'{x}' nao e um id de bloco de anuncio do AdMob"), "Copie do AdMob o id do bloco, no formato ca-app-pub-0000000000000000/0000000000 (com /)")); }
            else if !has(app_id) { v.push(issue(field, format!("ha bloco de anuncio para {os}, mas falta o id do app do AdMob para {os}"), format!("Preencha o id do app ({}) em AdMob", if os == "Android" { "android_app_id" } else { "ios_app_id" }))); }
        }
    }

    let mut seen = BTreeSet::new();
    for p in &s.store.products {
        let id = p.id.trim();
        if id.is_empty() { v.push(issue("services.store.products", "ha um produto sem id", "De a cada produto o mesmo id cadastrado nas lojas, como coins_100")); continue; }
        if !seen.insert(id.to_string()) { v.push(issue("services.store.products", format!("o produto '{id}' aparece duas vezes"), "Cada produto aparece uma vez so; apague o repetido")); }
        let ok = id.len() <= 100 && id.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit()) && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.');
        if !ok { v.push(issue("services.store.products", format!("id de produto '{id}' invalido"), "Use letras minusculas, numeros, _ e ponto, comecando com letra ou numero (a Google Play so aceita assim)")); }
    }

    let l = &s.login;
    if let Some(x) = l.google_web_client_id.as_deref().filter(|x| !x.trim().is_empty()) && !x.trim().ends_with(".apps.googleusercontent.com") {
        v.push(issue("services.login.google_web_client_id", format!("'{x}' nao parece um Client ID do Google"), "Copie o Client ID do tipo Web no Google Cloud; ele termina em .apps.googleusercontent.com"));
    }
    if (has(&l.google_web_client_id) || has(&l.google_ios_client_id)) && !l.apple {
        v.push(issue("services.login.apple", "ha login com o Google, mas nao com a Apple", "Ligue Entrar com a Apple: a App Store recusa app de iPhone com login do Google sem ele"));
    }
    if s.push.remote && !f.messaging {
        v.push(issue("services.push.remote", "notificacoes do servidor precisam do Firebase Cloud Messaging", "Ligue as mensagens (messaging) no Firebase"));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn parse(v: Value) -> Services { serde_json::from_value(v).unwrap() }
    fn fields(root: &Path, v: Value) -> Vec<&'static str> { check(root, &parse(v)).into_iter().map(|i| i.field).collect() }

    #[test]
    fn example_of_the_doc_reads_and_writes_the_same() {
        let doc = json!({
            "firebase": {"android": "config/google-services.json", "ios": "config/GoogleService-Info.plist", "analytics": true, "crashlytics": true, "messaging": true},
            "remote_defaults": {"ad_every_levels": 3, "lives_max": 5},
            "admob": {"android_app_id": "ca-app-pub-3940256099942544~3347511713", "ios_app_id": "ca-app-pub-3940256099942544~1458002511",
                "units": {"banner": {"android": "ca-app-pub-3940256099942544/6300978111", "ios": "ca-app-pub-3940256099942544/2934735716"},
                    "interstitial": {"android": "ca-app-pub-3940256099942544/1033173712"}, "rewarded": {"ios": "ca-app-pub-3940256099942544/1712485313"}}},
            "store": {"products": [{"id": "coins_100", "kind": "consumable"}, {"id": "no_ads", "kind": "permanent"}]},
            "login": {"google_web_client_id": "123-abc.apps.googleusercontent.com", "google_ios_client_id": "123-ios", "apple": true},
            "push": {"local": true, "remote": true}
        });
        let s = parse(doc.clone());
        assert_eq!(serde_json::to_value(&s).unwrap(), doc);
        assert!(Services::default().is_default() && serde_json::to_value(Services::default()).unwrap() == json!({}));
        assert!(serde_json::from_value::<Services>(json!({"admob": {"app": "x"}})).is_err(), "campo errado e recusado");
        let root = std::env::temp_dir().join(format!("forja-servicos-{}", std::process::id()));
        std::fs::create_dir_all(root.join("config")).unwrap();
        for f in ["google-services.json", "GoogleService-Info.plist"] { std::fs::write(root.join("config").join(f), "{}").unwrap(); }
        assert_eq!(check(&root, &s), vec![], "o exemplo do doc esta certo");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn problems_point_to_the_field() {
        let root = std::env::temp_dir().join(format!("forja-servicos-erros-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        assert_eq!(fields(&root, json!({"firebase": {"analytics": true}})), ["services.firebase"]);
        assert_eq!(fields(&root, json!({"firebase": {"android": "config/google-services.json", "analytics": true}})), ["services.firebase.android"]);
        assert_eq!(fields(&root, json!({"firebase": {"ios": "../fora.plist"}})), ["services.firebase.ios"]);
        assert_eq!(fields(&root, json!({"admob": {"android_app_id": "ca-app-pub-123/456"}})), ["services.admob.android_app_id"], "app usa ~");
        assert_eq!(fields(&root, json!({"admob": {"units": {"banner": {"ios": "ca-app-pub-1/2"}}}})), ["services.admob.units.banner"], "bloco sem o id do app");
        assert_eq!(fields(&root, json!({"admob": {"ios_app_id": "ca-app-pub-1~2", "units": {"rewarded": {"ios": "ca-app-pub-1~2"}}}})), ["services.admob.units.rewarded"], "bloco usa /");
        assert_eq!(fields(&root, json!({"store": {"products": [{"id": "", "kind": "consumable"}, {"id": "a", "kind": "permanent"}, {"id": "a", "kind": "consumable"}, {"id": "Moedas!", "kind": "consumable"}]}})),
            ["services.store.products"; 3]);
        assert_eq!(fields(&root, json!({"login": {"google_web_client_id": "abc"}})), ["services.login.google_web_client_id", "services.login.apple"]);
        assert_eq!(fields(&root, json!({"push": {"remote": true}})), ["services.push.remote"]);
        assert_eq!(fields(&root, json!({"remote_defaults": {"x": [1]}, "firebase": {"remote_config": true, "android": "config/google-services.json"}})), ["services.firebase.android", "services.remote_defaults"]);
        let _ = std::fs::remove_dir_all(&root);
    }
}
