//! Servicos do celular no `forja.json` (`services`): Firebase (Analytics, Crashlytics, Remote Config,
//! mensagens), AdMob, compras no app, login e notificacoes. Formato de docs/MOBILE_SERVICES.md §5.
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
    /// Remote Config default values (number, text or yes/no), used until Firebase answers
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
    /// google-services.json from the Firebase console, inside the project (such as config/google-services.json)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub android: Option<String>,
    /// GoogleService-Info.plist, inside the project (such as config/GoogleService-Info.plist)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ios: Option<String>,
    #[serde(skip_serializing_if = "no")]
    pub analytics: bool,
    #[serde(skip_serializing_if = "no")]
    pub crashlytics: bool,
    #[serde(skip_serializing_if = "no")]
    pub remote_config: bool,
    /// Notifications through Firebase Cloud Messaging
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
    /// AdMob app id for Android: ca-app-pub-0000000000000000~0000000000
    #[serde(skip_serializing_if = "Option::is_none")]
    pub android_app_id: Option<String>,
    /// AdMob app id for iPhone
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ios_app_id: Option<String>,
    #[serde(skip_serializing_if = "Units::is_default")]
    pub units: Units,
}
impl AdMob {
    pub fn is_default(&self) -> bool { *self == Self::default() }
    /// The game has ads on this phone. On the computer (Test mode), on any of the two.
    pub fn here(&self) -> bool {
        let set = |x: &Option<String>| x.as_deref().is_some_and(|x| !x.trim().is_empty());
        (!cfg!(target_os = "ios") && set(&self.android_app_id)) || (!cfg!(target_os = "android") && set(&self.ios_app_id))
    }
}

/// Ad units: ca-app-pub-0000000000000000/0000000000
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
    /// Products for sale, with the same id registered on Google Play and the App Store
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub products: Vec<Product>,
}
impl Store { pub fn is_default(&self) -> bool { *self == Self::default() } }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Product {
    /// Product id in the stores, such as coins_100 or no_ads
    pub id: String,
    pub kind: ProductKind,
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ProductKind {
    /// Used up and bought again (coins, lives)
    Consumable,
    /// Bought once and kept (no ads, extra level)
    Permanent,
    /// Paid per period and valid while active (monthly pass). In scripts, owns(id) says if it is active
    Subscription,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Login {
    /// Google "Web" Client ID (ends in .apps.googleusercontent.com)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub google_web_client_id: Option<String>,
    /// Google Client ID for iOS
    #[serde(skip_serializing_if = "Option::is_none")]
    pub google_ios_client_id: Option<String>,
    /// Sign in with Apple (required on iPhone when there is Google sign-in)
    #[serde(skip_serializing_if = "no")]
    pub apple: bool,
}
impl Login { pub fn is_default(&self) -> bool { *self == Self::default() } }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Push {
    /// Notifications scheduled by the game itself (full lives reminder)
    #[serde(skip_serializing_if = "no")]
    pub local: bool,
    /// Notifications sent by the server (Firebase Cloud Messaging)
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
    if !inside { v.push(issue(field, format!("'{p}' is outside the project"), "Copy the file to the project's config folder and choose it again")); return }
    if !root.join(p).is_file() { v.push(issue(field, format!("the file '{p}' doesn't exist"), format!("Download {want} from the Firebase console and put it in config/"))); return }
    if !p.ends_with(want) { v.push(issue(field, format!("'{p}' is not {want}"), format!("Use the {want} the Firebase console downloads for this app"))); }
}

/// Confere o bloco `services`. Campos no formato services.admob.android_app_id.
pub fn check(root: &Path, s: &Services) -> Vec<Issue> {
    let mut v = vec![];
    let f = &s.firebase;
    config_file(root, "services.firebase.android", &f.android, "google-services.json", &mut v);
    config_file(root, "services.firebase.ios", &f.ios, "GoogleService-Info.plist", &mut v);
    let has = |o: &Option<String>| o.as_deref().is_some_and(|x| !x.trim().is_empty());
    if f.on() && !has(&f.android) && !has(&f.ios) {
        v.push(issue("services.firebase", "Firebase is on, but the config file is missing", "Download google-services.json (Android) or GoogleService-Info.plist (iPhone) from the Firebase console and put it in config/"));
    }
    for (k, x) in &s.remote_defaults {
        if k.trim().is_empty() { v.push(issue("services.remote_defaults", "a Remote Config value has no name", "Give each value a name, such as lives_max")); }
        else if !(x.is_number() || x.is_string() || x.is_boolean()) { v.push(issue("services.remote_defaults", format!("'{k}' must be a number, text or yes/no"), "Change it to a number (5), a text (\"blue\") or true/false")); }
    }

    let a = &s.admob;
    let app = |field: &'static str, id: &Option<String>, v: &mut Vec<Issue>| {
        if let Some(x) = id.as_deref().filter(|x| !x.trim().is_empty()) && !admob_id(x, '~') {
            v.push(issue(field, format!("'{x}' is not an AdMob app id"), "Copy the app id from AdMob, in the format ca-app-pub-0000000000000000~0000000000 (with ~)"));
        }
    };
    app("services.admob.android_app_id", &a.android_app_id, &mut v);
    app("services.admob.ios_app_id", &a.ios_app_id, &mut v);
    let units = [("services.admob.units.banner", &a.units.banner), ("services.admob.units.interstitial", &a.units.interstitial), ("services.admob.units.rewarded", &a.units.rewarded)];
    for (field, u) in units {
        for (x, app_id, os) in [(&u.android, &a.android_app_id, "Android"), (&u.ios, &a.ios_app_id, "iPhone")] {
            let Some(x) = x.as_deref().filter(|x| !x.trim().is_empty()) else { continue };
            if !admob_id(x, '/') { v.push(issue(field, format!("'{x}' is not an AdMob ad unit id"), "Copy the ad unit id from AdMob, in the format ca-app-pub-0000000000000000/0000000000 (with /)")); }
            else if !has(app_id) { v.push(issue(field, format!("there is an ad unit for {os}, but the AdMob app id for {os} is missing"), format!("Fill in the app id ({}) under AdMob", if os == "Android" { "android_app_id" } else { "ios_app_id" }))); }
        }
    }

    let mut seen = BTreeSet::new();
    for p in &s.store.products {
        let id = p.id.trim();
        if id.is_empty() { v.push(issue("services.store.products", "a product has no id", "Give each product the same id registered in the stores, such as coins_100")); continue; }
        if !seen.insert(id.to_string()) { v.push(issue("services.store.products", format!("the product '{id}' appears twice"), "Each product appears only once; delete the repeated one")); }
        let ok = id.len() <= 100 && id.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit()) && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.');
        if !ok { v.push(issue("services.store.products", format!("product id '{id}' is not valid"), "Use lowercase letters, numbers, _ and dots, starting with a letter or number (Google Play only accepts this)")); }
    }

    let l = &s.login;
    if let Some(x) = l.google_web_client_id.as_deref().filter(|x| !x.trim().is_empty()) && !x.trim().ends_with(".apps.googleusercontent.com") {
        v.push(issue("services.login.google_web_client_id", format!("'{x}' doesn't look like a Google Client ID"), "Copy the Web type Client ID from Google Cloud; it ends in .apps.googleusercontent.com"));
    }
    if (has(&l.google_web_client_id) || has(&l.google_ios_client_id)) && !l.apple {
        v.push(issue("services.login.apple", "there is Google sign-in, but not Apple sign-in", "Turn on Sign in with Apple: the App Store rejects iPhone apps with Google sign-in without it"));
    }
    if s.push.remote && !f.messaging {
        v.push(issue("services.push.remote", "server notifications need Firebase Cloud Messaging", "Turn on messaging in Firebase"));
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
