//! Ajustes nativos do app no `forja.json` (docs/PIPELINE_BUILD.md §7): tela de abertura, nome por
//! idioma e os blocos `android` e `ios`. Tudo validado aqui; a CLI (forja_cli/src/native.rs) transforma
//! em manifesto, Gradle e Info.plist. O que estes campos nao cobrem vai na pasta `native/` do projeto.
use crate::project::{Issue, png_size};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, path::Path};

/// Tela de abertura: aparece entre tocar no icone e o primeiro quadro do jogo.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Splash {
    /// Cor de fundo, #rrggbb
    pub color: String,
    /// Logo no centro: PNG dentro do projeto (ideal 512x512, com transparencia). Sem isto, usa o icone
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

/// Arquitetura de processador do Android. Cada uma a mais aumenta o app e o tempo de build.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Abi {
    /// Celulares de 2017 para ca (padrao)
    Arm64V8a,
    /// Celulares antigos de 32 bits
    ArmeabiV7a,
    /// Emuladores em PC Intel/AMD e Chromebooks
    X86_64,
}
impl Abi {
    /// Nome no Android (abiFilters) e alvo do Rust.
    pub fn android(self) -> &'static str { match self { Abi::Arm64V8a => "arm64-v8a", Abi::ArmeabiV7a => "armeabi-v7a", Abi::X86_64 => "x86_64" } }
    pub fn rust_target(self) -> &'static str { match self { Abi::Arm64V8a => "aarch64-linux-android", Abi::ArmeabiV7a => "armv7-linux-androideabi", Abi::X86_64 => "x86_64-linux-android" } }
}

/// Recurso de hardware declarado (`uses-feature`). `required: false` deixa instalar em aparelho sem ele.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Feature {
    /// Como android.hardware.camera ou android.hardware.touchscreen.multitouch
    pub name: String,
    #[serde(default)]
    pub required: bool,
}

/// Link que abre o jogo (https://meujogo.com/convite ou meujogo://loja).
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DeepLink {
    /// https, http ou um esquema proprio em minusculas, como meujogo
    pub scheme: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Comeco do caminho, como /convite
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path_prefix: Option<String>,
    /// So https: o Android confere o dominio (App Links). O site precisa do assetlinks.json
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub auto_verify: bool,
}

fn sdk_min() -> u32 { 26 }
fn sdk_target() -> u32 { 36 }
fn arm64() -> Vec<Abi> { vec![Abi::Arm64V8a] }
fn yes() -> bool { true }
fn is_true(b: &bool) -> bool { *b }

/// Bloco `android` do forja.json.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Android {
    /// Android mais antigo aceito (API). 26 = Android 8. Minimo do Forja: 26
    #[serde(default = "sdk_min")]
    pub min_sdk: u32,
    /// API alvo; a Play pede uma recente. De 34 a 36
    #[serde(default = "sdk_target")]
    pub target_sdk: u32,
    #[serde(default = "arm64")]
    pub abis: Vec<Abi>,
    /// Permissoes: nome curto (VIBRATE, CAMERA, POST_NOTIFICATIONS) ou completo (com.google.android.gms.permission.AD_ID)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permissions: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub features: Vec<Feature>,
    /// `meta-data` dentro de `application` (chaves de SDKs, como com.google.android.gms.ads.APPLICATION_ID)
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub meta_data: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deep_links: Vec<DeepLink>,
    /// Bibliotecas do Gradle, como com.google.android.play:review:2.0.2
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dependencies: Vec<String>,
    /// Tela nao apaga enquanto o jogo esta aberto
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub keep_screen_on: bool,
    /// Backup automatico dos dados do jogo no Google Drive da pessoa
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub allow_backup: bool,
    /// Pede mais memoria ao Android (jogos grandes)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub large_heap: bool,
    /// Pacotes extras de arquivos no AAB da Play (Play Asset Delivery): pastas do jogo que saem do app base, para
    /// passar do limite de 200 MB do app base. No APK de teste e no computador tudo continua junto
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asset_packs: Vec<AssetPack>,
    /// Texturas dos materiais comprimidas em ASTC no build (cerca de 9 vezes menos memoria de video). false = PNG como esta
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub compress_textures: bool,
}
impl Default for Android {
    fn default() -> Self {
        Android { min_sdk: 26, target_sdk: 36, abis: arm64(), permissions: vec![], features: vec![], meta_data: BTreeMap::new(), deep_links: vec![],
            dependencies: vec![], keep_screen_on: true, allow_backup: false, large_heap: false, asset_packs: vec![], compress_textures: true }
    }
}
impl Android { pub fn is_default(&self) -> bool { *self == Android::default() } }

/// Um pacote extra de arquivos (Play Asset Delivery).
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AssetPack {
    /// Nome do pacote, em minusculas: cenario_2. O script pergunta por ele em pack_state(nome)
    pub name: String,
    /// Pastas do jogo que vao no pacote, como models/cidade ou sounds/musicas
    pub folders: Vec<String>,
    #[serde(default)]
    pub delivery: Delivery,
}
/// Quando a Play entrega o pacote.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Delivery {
    /// Junto com o app, na instalacao (ate 1 GB por pacote; o jogo nao espera nada)
    #[default]
    InstallTime,
    /// Logo depois da instalacao, sozinho (o jogo pode abrir antes)
    FastFollow,
    /// So quando o jogo pedir (load_pack)
    OnDemand,
}
impl Delivery { pub fn gradle(self) -> &'static str { match self { Delivery::InstallTime => "install-time", Delivery::FastFollow => "fast-follow", Delivery::OnDemand => "on-demand" } } }

/// Problemas dos pacotes extras: nome, pastas que existem e nao se repetem.
pub fn check_packs(root: &Path, packs: &[AssetPack]) -> Vec<Issue> {
    let mut v = Vec::new();
    let mut names = std::collections::BTreeSet::new();
    let mut seen: Vec<String> = vec![];
    for p in packs {
        let ok = p.name.len() <= 50 && p.name.chars().next().is_some_and(|c| c.is_ascii_lowercase()) && p.name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if !ok || ["app", "base"].contains(&p.name.as_str()) { v.push(issue("android", format!("pacote '{}' com nome invalido", p.name), "Use letras minusculas, numeros e _, comecando por letra, como cenario_2 (nao app nem base)")); }
        if !names.insert(p.name.clone()) { v.push(issue("android", format!("pacote '{}' repetido", p.name), "De um nome diferente a cada pacote")); }
        if p.delivery != Delivery::InstallTime {
            v.push(issue("android", format!("pacote '{}': entrega {} ainda nao existe no Forja", p.name, p.delivery.gradle()), "Use install_time: o pacote vai junto na instalacao e o jogo ja o encontra pronto"));
        }
        if p.folders.is_empty() { v.push(issue("android", format!("pacote '{}' sem pastas", p.name), "Liste as pastas do jogo que vao nele, como models/cidade")); }
        for f in &p.folders {
            let f = f.trim_end_matches('/');
            let top = f.split('/').next().unwrap_or("");
            if crate::ops::inside(root, f).is_err() || !crate::files::GAME_DIRS.contains(&top) || ["scenes", "scripts"].contains(&top) {
                v.push(issue("android", format!("pacote '{}': pasta '{f}' nao pode ir num pacote", p.name), "Use uma pasta de arquivos do jogo, como models/cidade, images/fase2 ou sounds/musicas (cenas e scripts ficam no app base)"));
                continue;
            }
            if !root.join(f).is_dir() { v.push(issue("android", format!("pacote '{}': a pasta '{f}' nao existe", p.name), "Crie a pasta ou tire ela da lista")); }
            if seen.iter().any(|s| s == f || f.starts_with(&format!("{s}/")) || s.starts_with(&format!("{f}/"))) { v.push(issue("android", format!("pasta '{f}' em dois pacotes"), "Cada pasta vai num pacote so")); }
            seen.push(f.to_string());
        }
    }
    v
}

/// Aparelhos Apple onde o jogo roda.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Device { Iphone, Ipad }

/// Motivos que o iPhone mostra ao pedir permissao (chave -> NS...UsageDescription).
pub const USAGE: [(&str, &str); 12] = [
    ("camera", "NSCameraUsageDescription"), ("microphone", "NSMicrophoneUsageDescription"), ("photos", "NSPhotoLibraryUsageDescription"),
    ("photos_add", "NSPhotoLibraryAddUsageDescription"), ("location", "NSLocationWhenInUseUsageDescription"), ("tracking", "NSUserTrackingUsageDescription"),
    ("contacts", "NSContactsUsageDescription"), ("bluetooth", "NSBluetoothAlwaysUsageDescription"), ("motion", "NSMotionUsageDescription"),
    ("face_id", "NSFaceIDUsageDescription"), ("calendars", "NSCalendarsUsageDescription"), ("speech", "NSSpeechRecognitionUsageDescription"),
];
/// Modos em segundo plano aceitos (UIBackgroundModes).
pub const BACKGROUND: [&str; 5] = ["audio", "fetch", "remote-notification", "processing", "location"];
/// Chaves do Info.plist que o Forja controla: `info_plist` nao pode trocar.
pub const IOS_RESERVED: [&str; 16] = ["CFBundleExecutable", "CFBundleIdentifier", "CFBundleName", "CFBundleDisplayName", "CFBundlePackageType",
    "CFBundleShortVersionString", "CFBundleVersion", "CFBundleIcons", "CFBundleIcons~ipad", "CFBundleSupportedPlatforms", "MinimumOSVersion",
    "UIDeviceFamily", "UIApplicationSceneManifest", "UISupportedInterfaceOrientations", "CFBundleURLTypes", "UIBackgroundModes"];

fn ios_min() -> String { "15.0".into() }
fn both() -> Vec<Device> { vec![Device::Iphone, Device::Ipad] }

/// Bloco `ios` do forja.json.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ios {
    /// iOS mais antigo aceito, como 15.0. Minimo do Forja: 15.0
    #[serde(default = "ios_min")]
    pub min_ios: String,
    #[serde(default = "both")]
    pub devices: Vec<Device>,
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub status_bar_hidden: bool,
    /// Motivo de cada permissao, mostrado pelo iPhone: camera, microphone, photos, photos_add, location,
    /// tracking, contacts, bluetooth, motion, face_id, calendars, speech
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub usage: BTreeMap<String, String>,
    /// Esquemas que abrem o jogo, como meujogo (meujogo://...)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub url_schemes: Vec<String>,
    /// audio, fetch, remote-notification, processing ou location
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub background_modes: Vec<String>,
    /// O jogo usa so a criptografia do sistema (HTTPS). true evita a pergunta de exportacao na App Store
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub encryption_exempt: bool,
    /// Outras chaves do Info.plist (as do Forja ficam de fora)
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub info_plist: BTreeMap<String, Value>,
}
impl Default for Ios {
    fn default() -> Self {
        Ios { min_ios: ios_min(), devices: both(), status_bar_hidden: true, usage: BTreeMap::new(), url_schemes: vec![], background_modes: vec![],
            encryption_exempt: true, info_plist: BTreeMap::new() }
    }
}
impl Ios { pub fn is_default(&self) -> bool { *self == Ios::default() } }

fn issue(field: &'static str, message: impl Into<String>, fix: impl Into<String>) -> Issue { Issue { field, message: message.into(), fix: fix.into() } }
fn hex(c: &str) -> bool { c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|c| c.is_ascii_hexdigit()) }
/// Nome Java/Android com pontos: com.google.android.gms.ads.APPLICATION_ID
fn dotted(s: &str) -> bool { !s.is_empty() && s.len() <= 200 && s.split('.').all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')) }
fn scheme_ok(s: &str) -> bool { s.starts_with(|c: char| c.is_ascii_lowercase()) && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "+.-".contains(c)) }
/// Arquivo PNG dentro do projeto; devolve o problema.
pub fn png_in_project(root: &Path, rel: &str) -> Option<String> {
    let inside = !Path::new(rel).is_absolute() && !rel.split(['/', '\\']).any(|s| s == "..");
    match std::fs::read(root.join(rel)).ok().filter(|_| inside) {
        None => Some(format!("'{rel}' nao encontrado dentro do projeto")),
        Some(b) if png_size(&b).is_none() => Some(format!("'{rel}' nao e um PNG")),
        _ => None,
    }
}
/// Versao "X.Y" do iOS.
pub fn ios_version(v: &str) -> Option<(u32, u32)> {
    let mut it = v.split('.');
    let major = it.next()?.parse().ok()?;
    let minor = it.next().map(|m| m.parse().ok()).unwrap_or(Some(0))?;
    it.next().is_none().then_some((major, minor))
}

/// Confere tela de abertura, nomes por idioma e os blocos android e ios.
pub fn check(root: &Path, splash: Option<&Splash>, names: &BTreeMap<String, String>, a: &Android, i: &Ios) -> Vec<Issue> {
    let mut v = Vec::new();
    if let Some(s) = splash {
        if !hex(&s.color) { v.push(issue("splash", format!("cor '{}' invalida", s.color), "Use #rrggbb, como #101113")); }
        if let Some(m) = s.image.as_deref().and_then(|img| png_in_project(root, img)) { v.push(issue("splash", format!("imagem da abertura: {m}"), "Coloque um PNG na pasta images e use o caminho dele, como images/logo.png")); }
    }
    for (lang, n) in names {
        if !crate::lang::code_ok(lang) { v.push(issue("names", format!("idioma '{lang}' invalido"), "Use o codigo do idioma, como en, es ou pt-BR")); }
        if n.trim().is_empty() || n.chars().count() > 50 { v.push(issue("names", format!("nome em '{lang}' vazio ou com mais de 50 letras"), "Use um nome curto; a Play aceita ate 30 letras no titulo")); }
    }
    // Android
    v.extend(check_packs(root, &a.asset_packs));
    if !(26..=a.target_sdk).contains(&a.min_sdk) { v.push(issue("android", format!("min_sdk {} fora de 26 a {}", a.min_sdk, a.target_sdk), "Use 26 (Android 8) ou mais, ate o target_sdk")); }
    if !(34..=36).contains(&a.target_sdk) { v.push(issue("android", format!("target_sdk {} fora de 34 a 36", a.target_sdk), "Use 36: a Play pede uma API recente")); }
    if a.abis.is_empty() { v.push(issue("android", "nenhuma arquitetura em abis", "Use pelo menos arm64_v8a")); }
    let mut abis = a.abis.clone();
    abis.sort();
    abis.dedup();
    if abis.len() != a.abis.len() { v.push(issue("android", "arquitetura repetida em abis", "Liste cada uma uma vez so")); }
    for p in &a.permissions { if !dotted(p) { v.push(issue("android", format!("permissao '{p}' invalida"), "Use o nome curto, como VIBRATE, ou o completo, como com.google.android.gms.permission.AD_ID")); } }
    for f in &a.features { if !dotted(&f.name) { v.push(issue("android", format!("recurso '{}' invalido", f.name), "Use o nome do Android, como android.hardware.camera")); } }
    for k in a.meta_data.keys() { if !dotted(k) { v.push(issue("android", format!("meta_data '{k}' invalido"), "Use letras, numeros, _ e pontos, como com.google.android.gms.ads.APPLICATION_ID")); } }
    for l in &a.deep_links {
        if !scheme_ok(&l.scheme) { v.push(issue("android", format!("deep link com esquema '{}' invalido", l.scheme), "Use https ou um esquema proprio em minusculas, como meujogo")); }
        if l.auto_verify && (l.scheme != "https" || l.host.is_none()) { v.push(issue("android", "auto_verify so vale para https com host", "Use scheme https e host, como meujogo.com")); }
        if l.host.as_deref().is_some_and(|h| h.is_empty() || h.contains(['/', ' ', '"', '<', '>'])) { v.push(issue("android", "host do deep link invalido", "Use so o dominio, como meujogo.com")); }
        if l.path_prefix.as_deref().is_some_and(|p| !p.starts_with('/') || p.contains(['"', '<', '>', ' '])) { v.push(issue("android", "path_prefix precisa comecar com /", "Como /convite")); }
    }
    for d in &a.dependencies {
        let parts: Vec<&str> = d.split(':').collect();
        let ok = parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || "._-+".contains(c)));
        if !ok { v.push(issue("android", format!("biblioteca '{d}' invalida"), "Use grupo:nome:versao, como com.google.android.play:review:2.0.2")); }
    }
    // iOS
    match ios_version(&i.min_ios) {
        Some(ver) if ver >= (15, 0) && ver.0 <= 30 => {}
        _ => v.push(issue("ios", format!("min_ios '{}' invalido", i.min_ios), "Use 15.0 ou mais, como 16.0")),
    }
    if i.devices.is_empty() { v.push(issue("ios", "nenhum aparelho em devices", "Use iphone, ipad ou os dois")); }
    for (k, t) in &i.usage {
        if !USAGE.iter().any(|(u, _)| u == k) { v.push(issue("ios", format!("permissao '{k}' desconhecida em usage"), format!("Use uma destas: {}", USAGE.map(|u| u.0).join(", ")))); }
        if t.trim().len() < 10 { v.push(issue("ios", format!("motivo de '{k}' curto demais"), "Explique para a pessoa por que o jogo precisa disso; a Apple recusa motivo vago")); }
    }
    for s in &i.url_schemes { if !scheme_ok(s) { v.push(issue("ios", format!("esquema '{s}' invalido"), "Use letras minusculas, numeros, +, . ou -, como meujogo")); } }
    for m in &i.background_modes { if !BACKGROUND.contains(&m.as_str()) { v.push(issue("ios", format!("modo em segundo plano '{m}' desconhecido"), format!("Use: {}", BACKGROUND.join(", ")))); } }
    for (k, x) in &i.info_plist {
        let managed = USAGE.iter().any(|(_, n)| n == k) || k == "ITSAppUsesNonExemptEncryption" || k == "UIStatusBarHidden";
        if IOS_RESERVED.contains(&k.as_str()) || managed { v.push(issue("ios", format!("info_plist nao pode trocar '{k}'"), "Essa chave sai de outro campo do forja.json (nome, versao, icone, usage, url_schemes...)")); }
        if !k.chars().all(|c| c.is_ascii_alphanumeric() || "_-.~".contains(c)) || k.is_empty() { v.push(issue("ios", format!("chave '{k}' invalida em info_plist"), "Use o nome da chave do Info.plist, como GADApplicationIdentifier")); }
        if has_null(x) { v.push(issue("ios", format!("'{k}' tem null"), "O Info.plist nao tem null; tire o campo ou use texto, numero, true/false, lista ou objeto")); }
    }
    v
}
fn has_null(v: &Value) -> bool {
    match v { Value::Null => true, Value::Array(a) => a.iter().any(has_null), Value::Object(o) => o.values().any(has_null), _ => false }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn padrao_passa_e_erros_tem_conserto() {
        let d = std::env::temp_dir();
        assert!(check(&d, None, &BTreeMap::new(), &Android::default(), &Ios::default()).is_empty());
        let a = Android { min_sdk: 21, abis: vec![], permissions: vec!["CAMERA".into(), "bad perm".into()], dependencies: vec!["so-um-nome".into()],
            deep_links: vec![DeepLink { scheme: "http".into(), host: None, path_prefix: Some("sem-barra".into()), auto_verify: true }], ..Android::default() };
        let mut i = Ios { min_ios: "12.0".into(), ..Ios::default() };
        i.usage.insert("camera".into(), "curto".into());
        i.usage.insert("telepatia".into(), "um motivo bem explicado".into());
        i.info_plist.insert("CFBundleIdentifier".into(), Value::String("x".into()));
        i.background_modes.push("sempre".into());
        let s = Splash { color: "vermelho".into(), image: Some("../fora.png".into()) };
        let e = check(&d, Some(&s), &BTreeMap::from([("xx-!".into(), "".into())]), &a, &i);
        for m in ["min_sdk 21", "nenhuma arquitetura", "'bad perm'", "'so-um-nome'", "auto_verify", "path_prefix", "min_ios", "curto demais", "'telepatia'", "'CFBundleIdentifier'", "'sempre'", "cor 'vermelho'", "imagem da abertura", "idioma 'xx-!'"] {
            assert!(e.iter().any(|x| x.message.contains(m)), "faltou: {m}\n{e:#?}");
        }
        assert!(e.iter().all(|x| !x.fix.is_empty()));
    }
    #[test]
    fn padrao_nao_aparece_no_forja_json() {
        assert_eq!(serde_json::to_value(Android::default()).unwrap(), serde_json::json!({"min_sdk": 26, "target_sdk": 36, "abis": ["arm64_v8a"]}));
        assert_eq!(serde_json::to_value(Ios::default()).unwrap(), serde_json::json!({"min_ios": "15.0", "devices": ["iphone", "ipad"]}));
        assert_eq!(ios_version("16"), Some((16, 0)));
        assert_eq!(ios_version("16.4"), Some((16, 4)));
        assert_eq!(ios_version("16.4.1"), None);
    }
}

#[cfg(test)]
mod pack_tests {
    use super::*;
    #[test]
    fn pacotes_conferidos() {
        let d = std::env::temp_dir().join(format!("forja-pacotes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("models/cidade")).unwrap();
        std::fs::create_dir_all(d.join("sounds/musicas")).unwrap();
        let pk = |n: &str, f: &[&str], del: Delivery| AssetPack { name: n.into(), folders: f.iter().map(|s| s.to_string()).collect(), delivery: del };
        assert!(check_packs(&d, &[pk("cidade", &["models/cidade"], Delivery::InstallTime), pk("musica_1", &["sounds/musicas/"], Delivery::InstallTime)]).is_empty());
        let bad = check_packs(&d, &[pk("Cidade", &["models/cidade"], Delivery::InstallTime), pk("b", &["models/cidade", "scripts", "models/nada", "../fora"], Delivery::OnDemand), pk("base", &[], Delivery::InstallTime)]);
        let all: Vec<&str> = bad.iter().map(|i| i.message.as_str()).collect();
        for want in ["'Cidade' com nome invalido", "dois pacotes", "'scripts' nao pode", "'models/nada' nao existe", "'../fora' nao pode", "on-demand ainda nao", "'base' com nome invalido", "'base' sem pastas"] {
            assert!(all.iter().any(|m| m.contains(want)), "faltou {want}: {all:?}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
