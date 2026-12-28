//! Ajustes nativos do app no `forja.json` (docs/BUILD_PIPELINE.md §7): tela de abertura, nome por
//! idioma e os blocos `android` e `ios`. Tudo validado aqui; a CLI (forja_cli/src/native.rs) transforma
//! em manifesto, Gradle e Info.plist. O que estes campos nao cobrem vai na pasta `native/` do projeto.
use crate::project::{Issue, png_size};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, path::Path};

/// Splash screen: shows between tapping the icon and the first frame of the game.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Splash {
    /// Background color, #rrggbb
    pub color: String,
    /// Logo in the center: a PNG inside the project (ideally 512x512, with transparency). Without it, the icon is used
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

/// Android processor architecture. Each extra one makes the app bigger and the build slower.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Abi {
    /// Phones from 2017 on (default)
    Arm64V8a,
    /// Old 32-bit phones
    ArmeabiV7a,
    /// Emulators on Intel/AMD PCs and Chromebooks
    X86_64,
}
impl Abi {
    /// Nome no Android (abiFilters) e alvo do Rust.
    pub fn android(self) -> &'static str { match self { Abi::Arm64V8a => "arm64-v8a", Abi::ArmeabiV7a => "armeabi-v7a", Abi::X86_64 => "x86_64" } }
    pub fn rust_target(self) -> &'static str { match self { Abi::Arm64V8a => "aarch64-linux-android", Abi::ArmeabiV7a => "armv7-linux-androideabi", Abi::X86_64 => "x86_64-linux-android" } }
}

/// Declared hardware feature (`uses-feature`). `required: false` lets the app install on devices without it.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Feature {
    /// Like android.hardware.camera or android.hardware.touchscreen.multitouch
    pub name: String,
    #[serde(default)]
    pub required: bool,
}

/// Link that opens the game (https://mygame.com/invite or mygame://shop).
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DeepLink {
    /// https, http or your own lowercase scheme, like mygame
    pub scheme: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Start of the path, like /invite
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path_prefix: Option<String>,
    /// https only: Android checks the domain (App Links). The site needs assetlinks.json
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub auto_verify: bool,
}

fn sdk_min() -> u32 { 26 }
fn sdk_target() -> u32 { 36 }
fn arm64() -> Vec<Abi> { vec![Abi::Arm64V8a] }
fn yes() -> bool { true }
fn is_true(b: &bool) -> bool { *b }

/// The `android` block of forja.json.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Android {
    /// Oldest Android supported (API level). 26 = Android 8. Forja minimum: 26
    #[serde(default = "sdk_min")]
    pub min_sdk: u32,
    /// Target API level; Google Play asks for a recent one. From 34 to 36
    #[serde(default = "sdk_target")]
    pub target_sdk: u32,
    #[serde(default = "arm64")]
    pub abis: Vec<Abi>,
    /// Permissions: short name (VIBRATE, CAMERA, POST_NOTIFICATIONS) or full name (com.google.android.gms.permission.AD_ID)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permissions: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub features: Vec<Feature>,
    /// `meta-data` inside `application` (SDK keys, like com.google.android.gms.ads.APPLICATION_ID)
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub meta_data: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deep_links: Vec<DeepLink>,
    /// Gradle libraries, like com.google.android.play:review:2.0.2
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dependencies: Vec<String>,
    /// The screen stays on while the game is open
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub keep_screen_on: bool,
    /// Automatic backup of the game data to the player's Google Drive
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub allow_backup: bool,
    /// Asks Android for more memory (large games)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub large_heap: bool,
    /// Extra file packs in the Google Play AAB (Play asset packs): game folders that leave the base app, to
    /// go past the base app size limit. In the test APK and on the computer everything stays together
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asset_packs: Vec<AssetPack>,
    /// The textures of 3D objects go into the app compressed (ASTC), with 4 to 16 times less video memory. false = as they are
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

/// One extra file pack (Play asset pack).
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AssetPack {
    /// Pack name, in lowercase: level_2. Scripts ask for it with pack_state(name)
    pub name: String,
    /// Game folders that go in the pack, like models/city or sounds/music
    pub folders: Vec<String>,
    #[serde(default)]
    pub mode: PackMode,
}
/// When Google Play delivers the pack.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PackMode {
    /// With the app, at install time (the game waits for nothing)
    #[default]
    InstallTime,
    /// Right after install, on its own (the game can open before it arrives)
    FastFollow,
    /// Only when the game asks for it (pack_load)
    OnDemand,
}
impl PackMode { pub fn gradle(self) -> &'static str { match self { PackMode::InstallTime => "install-time", PackMode::FastFollow => "fast-follow", PackMode::OnDemand => "on-demand" } } }

/// Limites da Play para o download comprimido, da pagina oficial "Google Play maximum size limits"
/// (https://support.google.com/googleplay/android-developer/answer/9859372, lida em 17/12/2026).
pub const PLAY_BASE: u64 = 500 << 20;
/// Cada pacote, qualquer entrega.
pub const PLAY_PACK: u64 = 1536 << 20;
/// App base mais os pacotes de instalacao.
pub const PLAY_INSTALL_TOTAL: u64 = 4 << 30;
/// Pacotes fast_follow e on_demand somados.
pub const PLAY_LATER_TOTAL: u64 = 30 << 30;
/// Pacotes num AAB.
pub const PLAY_PACKS: usize = 100;
/// Biblioteca do Google que pede e acha os pacotes fast_follow e on_demand no aparelho. So entra no build.gradle
/// gerado do jogo que tem um desses pacotes; a licenca do que vai no jogo permite (LICENSING.md).
pub const PLAY_ASSET_LIB: &str = "com.google.android.play:asset-delivery:2.3.0";

/// Bytes dos arquivos de uma pasta (e de dentro dela).
pub fn folder_bytes(dir: &Path) -> u64 {
    let Ok(rd) = std::fs::read_dir(dir) else { return 0 };
    rd.flatten().map(|e| match e.file_type() {
        Ok(t) if t.is_dir() => folder_bytes(&e.path()),
        Ok(t) if t.is_file() => e.metadata().map_or(0, |m| m.len()),
        _ => 0,
    }).sum()
}
fn mb(b: u64) -> String { if b >= 1 << 30 { format!("{:.2} GB", b as f64 / (1u64 << 30) as f64) } else { format!("{} MB", b.div_ceil(1 << 20)) } }

/// Avisos dos pacotes extras que nao impedem o build: tamanho acima dos limites da Play (conta os arquivos como
/// estao; o download comprimido costuma ser um pouco menor). Sem pacote: nada (nem le pastas).
pub fn pack_warnings(root: &Path, packs: &[AssetPack]) -> Vec<String> {
    let mut v = Vec::new();
    if packs.is_empty() { return v; }
    let (mut install, mut later) = (0u64, 0u64);
    let mut in_packs: Vec<String> = vec![];
    for p in packs {
        let b: u64 = p.folders.iter().map(|f| folder_bytes(&root.join(f.trim_end_matches('/')))).sum();
        in_packs.extend(p.folders.iter().map(|f| f.trim_end_matches('/').to_string()));
        if b > PLAY_PACK { v.push(format!("pack '{}' has {}; Google Play accepts up to {} per pack. Split its folders into two packs", p.name, mb(b), mb(PLAY_PACK))); }
        if p.mode == PackMode::InstallTime { install += b } else { later += b }
    }
    // App base: as pastas do jogo que nao foram para pacote.
    let base: u64 = crate::files::GAME_DIRS.iter().map(|d| {
        let all = folder_bytes(&root.join(d));
        all - in_packs.iter().filter(|f| f.split('/').next() == Some(*d)).map(|f| folder_bytes(&root.join(f))).sum::<u64>().min(all)
    }).sum();
    if base > PLAY_BASE { v.push(format!("the base app has {}; Google Play accepts up to {}. Move more folders into packs", mb(base), mb(PLAY_BASE))); }
    if base + install > PLAY_INSTALL_TOTAL { v.push(format!("the base app and install-time packs add up to {}; Google Play accepts up to {}. Switch some packs to fast_follow or on_demand", mb(base + install), mb(PLAY_INSTALL_TOTAL))); }
    if later > PLAY_LATER_TOTAL { v.push(format!("fast_follow and on_demand packs add up to {}; Google Play accepts up to {}. Remove folders from the packs", mb(later), mb(PLAY_LATER_TOTAL))); }
    v
}

/// Problemas dos pacotes extras: nome, pastas que existem e nao se repetem.
pub fn check_packs(root: &Path, packs: &[AssetPack]) -> Vec<Issue> {
    let mut v = Vec::new();
    if packs.len() > PLAY_PACKS { v.push(issue("android", format!("{} extra packs; Google Play accepts up to {PLAY_PACKS}", packs.len()), "Merge folders into fewer packs")); }
    let mut names = std::collections::BTreeSet::new();
    let mut seen: Vec<String> = vec![];
    for p in packs {
        let ok = p.name.len() <= 50 && p.name.chars().next().is_some_and(|c| c.is_ascii_lowercase()) && p.name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if !ok || ["app", "base"].contains(&p.name.as_str()) { v.push(issue("android", format!("pack '{}' has an invalid name", p.name), "Use lowercase letters, digits and _, starting with a letter, like level_2 (not app or base)")); }
        if !names.insert(p.name.clone()) { v.push(issue("android", format!("pack '{}' is repeated", p.name), "Give each pack a different name")); }
        if p.folders.is_empty() { v.push(issue("android", format!("pack '{}' has no folders", p.name), "List the game folders that go in it, like models/city")); }
        for f in &p.folders {
            let f = f.trim_end_matches('/');
            let top = f.split('/').next().unwrap_or("");
            if crate::ops::inside(root, f).is_err() || !crate::files::GAME_DIRS.contains(&top) || ["scenes", "scripts"].contains(&top) {
                v.push(issue("android", format!("pack '{}': folder '{f}' cannot go in a pack", p.name), "Use a game file folder, like models/city, images/level2 or sounds/music (scenes and scripts stay in the base app)"));
                continue;
            }
            if !root.join(f).is_dir() { v.push(issue("android", format!("pack '{}': folder '{f}' does not exist", p.name), "Create the folder or remove it from the list")); }
            if seen.iter().any(|s| s == f || f.starts_with(&format!("{s}/")) || s.starts_with(&format!("{f}/"))) { v.push(issue("android", format!("folder '{f}' is in two packs"), "Put each folder in only one pack")); }
            seen.push(f.to_string());
        }
    }
    v
}

/// Apple devices the game runs on.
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
    /// Oldest iOS supported, like 15.0. Forja minimum: 15.0
    #[serde(default = "ios_min")]
    pub min_ios: String,
    #[serde(default = "both")]
    pub devices: Vec<Device>,
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub status_bar_hidden: bool,
    /// Reason for each permission, shown by the iPhone: camera, microphone, photos, photos_add, location,
    /// tracking, contacts, bluetooth, motion, face_id, calendars, speech
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub usage: BTreeMap<String, String>,
    /// Schemes that open the game, like mygame (mygame://...)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub url_schemes: Vec<String>,
    /// audio, fetch, remote-notification, processing or location
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub background_modes: Vec<String>,
    /// The game only uses the system encryption (HTTPS). true skips the export question in the App Store
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub encryption_exempt: bool,
    /// Other Info.plist keys (the ones Forja sets are not allowed)
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub info_plist: BTreeMap<String, Value>,
    /// The textures of 3D objects go into the app compressed (ASTC), with 4 to 16 times less video memory. false = as they are
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub compress_textures: bool,
    /// Address (https) where the fast_follow and on_demand packs of android.asset_packs are for the iPhone, like
    /// https://files.mygame.com/packs. They leave the app, and each build puts them in .forja/ios/packs for you to upload there.
    /// Without it, they all go inside the iPhone app
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub packs_url: Option<String>,
}
impl Default for Ios {
    fn default() -> Self {
        Ios { min_ios: ios_min(), devices: both(), status_bar_hidden: true, usage: BTreeMap::new(), url_schemes: vec![], background_modes: vec![],
            encryption_exempt: true, info_plist: BTreeMap::new(), compress_textures: true, packs_url: None }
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
        None => Some(format!("'{rel}' not found inside the project")),
        Some(b) if png_size(&b).is_none() => Some(format!("'{rel}' is not a PNG")),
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
        if !hex(&s.color) { v.push(issue("splash", format!("invalid color '{}'", s.color), "Use #rrggbb, like #101113")); }
        if let Some(m) = s.image.as_deref().and_then(|img| png_in_project(root, img)) { v.push(issue("splash", format!("splash image: {m}"), "Put a PNG in the images folder and use its path, like images/logo.png")); }
    }
    for (lang, n) in names {
        if !crate::lang::code_ok(lang) { v.push(issue("names", format!("invalid language '{lang}'"), "Use the language code, like en, es or pt-BR")); }
        if n.trim().is_empty() || n.chars().count() > 50 { v.push(issue("names", format!("name in '{lang}' is empty or longer than 50 characters"), "Use a short name; Google Play accepts up to 30 characters in the title")); }
    }
    // Android
    v.extend(check_packs(root, &a.asset_packs));
    if !(26..=a.target_sdk).contains(&a.min_sdk) { v.push(issue("android", format!("min_sdk {} is outside 26 to {}", a.min_sdk, a.target_sdk), "Use 26 (Android 8) or higher, up to target_sdk")); }
    if !(34..=36).contains(&a.target_sdk) { v.push(issue("android", format!("target_sdk {} is outside 34 to 36", a.target_sdk), "Use 36: Google Play asks for a recent API level")); }
    if a.abis.is_empty() { v.push(issue("android", "no architecture in abis", "Use at least arm64_v8a")); }
    let mut abis = a.abis.clone();
    abis.sort();
    abis.dedup();
    if abis.len() != a.abis.len() { v.push(issue("android", "repeated architecture in abis", "List each one only once")); }
    for p in &a.permissions { if !dotted(p) { v.push(issue("android", format!("invalid permission '{p}'"), "Use the short name, like VIBRATE, or the full one, like com.google.android.gms.permission.AD_ID")); } }
    for f in &a.features { if !dotted(&f.name) { v.push(issue("android", format!("invalid feature '{}'", f.name), "Use the Android name, like android.hardware.camera")); } }
    for k in a.meta_data.keys() { if !dotted(k) { v.push(issue("android", format!("invalid meta_data '{k}'"), "Use letters, digits, _ and dots, like com.google.android.gms.ads.APPLICATION_ID")); } }
    for l in &a.deep_links {
        if !scheme_ok(&l.scheme) { v.push(issue("android", format!("deep link with invalid scheme '{}'", l.scheme), "Use https or your own lowercase scheme, like mygame")); }
        if l.auto_verify && (l.scheme != "https" || l.host.is_none()) { v.push(issue("android", "auto_verify only works for https with a host", "Use scheme https and a host, like mygame.com")); }
        if l.host.as_deref().is_some_and(|h| h.is_empty() || h.contains(['/', ' ', '"', '<', '>'])) { v.push(issue("android", "invalid deep link host", "Use only the domain, like mygame.com")); }
        if l.path_prefix.as_deref().is_some_and(|p| !p.starts_with('/') || p.contains(['"', '<', '>', ' '])) { v.push(issue("android", "path_prefix must start with /", "Like /invite")); }
    }
    for d in &a.dependencies {
        let parts: Vec<&str> = d.split(':').collect();
        let ok = parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || "._-+".contains(c)));
        if !ok { v.push(issue("android", format!("invalid library '{d}'"), "Use group:name:version, like com.google.android.play:review:2.0.2")); }
    }
    // iOS
    match ios_version(&i.min_ios) {
        Some(ver) if ver >= (15, 0) && ver.0 <= 30 => {}
        _ => v.push(issue("ios", format!("invalid min_ios '{}'", i.min_ios), "Use 15.0 or higher, like 16.0")),
    }
    if i.devices.is_empty() { v.push(issue("ios", "no device in devices", "Use iphone, ipad or both")); }
    for (k, t) in &i.usage {
        if !USAGE.iter().any(|(u, _)| u == k) { v.push(issue("ios", format!("unknown permission '{k}' in usage"), format!("Use one of these: {}", USAGE.map(|u| u.0).join(", ")))); }
        if t.trim().len() < 10 { v.push(issue("ios", format!("reason for '{k}' is too short"), "Tell the player why the game needs this; Apple rejects vague reasons")); }
    }
    if let Some(u) = &i.packs_url {
        let host = u.strip_prefix("https://").and_then(|x| x.split('/').next()).unwrap_or("");
        if !host.contains('.') || u.contains(|c: char| c.is_whitespace() || "?#\"<>\\".contains(c)) { v.push(issue("ios", format!("invalid packs_url '{u}'"), "Use the https address of the folder with the packs, like https://files.mygame.com/packs")); }
        if !a.asset_packs.iter().any(|k| k.mode != PackMode::InstallTime) { v.push(issue("ios", "packs_url without a pack to download", "Give a pack of android.asset_packs the mode on_demand or fast_follow, or remove packs_url")); }
    }
    for s in &i.url_schemes { if !scheme_ok(s) { v.push(issue("ios", format!("invalid scheme '{s}'"), "Use lowercase letters, digits, +, . or -, like mygame")); } }
    for m in &i.background_modes { if !BACKGROUND.contains(&m.as_str()) { v.push(issue("ios", format!("unknown background mode '{m}'"), format!("Use: {}", BACKGROUND.join(", ")))); } }
    for (k, x) in &i.info_plist {
        let managed = USAGE.iter().any(|(_, n)| n == k) || k == "ITSAppUsesNonExemptEncryption" || k == "UIStatusBarHidden";
        if IOS_RESERVED.contains(&k.as_str()) || managed { v.push(issue("ios", format!("info_plist cannot change '{k}'"), "This key comes from another forja.json field (name, version, icon, usage, url_schemes...)")); }
        if !k.chars().all(|c| c.is_ascii_alphanumeric() || "_-.~".contains(c)) || k.is_empty() { v.push(issue("ios", format!("invalid key '{k}' in info_plist"), "Use the Info.plist key name, like GADApplicationIdentifier")); }
        if has_null(x) { v.push(issue("ios", format!("'{k}' is null"), "Info.plist has no null; remove the field or use text, a number, true/false, a list or an object")); }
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
        assert!(Ios::default().compress_textures && serde_json::from_str::<Ios>("{}").unwrap().compress_textures);
        assert!(!serde_json::from_str::<Ios>(r#"{"compress_textures": false}"#).unwrap().compress_textures);
        let mut i = Ios { min_ios: "12.0".into(), ..Ios::default() };
        i.usage.insert("camera".into(), "curto".into());
        i.usage.insert("telepatia".into(), "um motivo bem explicado".into());
        i.info_plist.insert("CFBundleIdentifier".into(), Value::String("x".into()));
        i.background_modes.push("sempre".into());
        let s = Splash { color: "vermelho".into(), image: Some("../fora.png".into()) };
        let e = check(&d, Some(&s), &BTreeMap::from([("xx-!".into(), "".into())]), &a, &i);
        for m in ["min_sdk 21", "no architecture", "'bad perm'", "'so-um-nome'", "auto_verify", "path_prefix", "min_ios", "too short", "'telepatia'", "'CFBundleIdentifier'", "'sempre'", "color 'vermelho'", "splash image", "language 'xx-!'"] {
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
    fn iphone_pack_address_is_checked() {
        let d = std::env::temp_dir();
        let found = |url: &str, mode| {
            let a = Android { asset_packs: vec![AssetPack { name: "level2".into(), folders: vec![], mode }], ..Android::default() };
            let e = check(&d, None, &BTreeMap::new(), &a, &Ios { packs_url: Some(url.into()), ..Ios::default() });
            e.iter().filter(|x| x.message.contains("packs_url")).count()
        };
        for good in ["https://files.mygame.com", "https://files.mygame.com/packs/"] { assert_eq!(found(good, PackMode::OnDemand), 0, "{good}"); }
        for bad in ["http://files.mygame.com", "files.mygame.com", "https://", "https://files.mygame.com/a b", "https://files.mygame.com/?x=1"] { assert_eq!(found(bad, PackMode::OnDemand), 1, "{bad}"); }
        assert_eq!(found("https://files.mygame.com", PackMode::InstallTime), 1, "nothing to download");
    }
    #[test]
    fn pacotes_conferidos() {
        let d = std::env::temp_dir().join(format!("forja-pacotes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("models/cidade")).unwrap();
        std::fs::create_dir_all(d.join("sounds/musicas")).unwrap();
        let pk = |n: &str, f: &[&str], del: PackMode| AssetPack { name: n.into(), folders: f.iter().map(|s| s.to_string()).collect(), mode: del };
        assert!(check_packs(&d, &[pk("cidade", &["models/cidade"], PackMode::InstallTime), pk("musica_1", &["sounds/musicas/"], PackMode::InstallTime)]).is_empty());
        let bad = check_packs(&d, &[pk("Cidade", &["models/cidade"], PackMode::InstallTime), pk("b", &["models/cidade", "scripts", "models/nada", "../fora"], PackMode::OnDemand), pk("base", &[], PackMode::InstallTime)]);
        let all: Vec<&str> = bad.iter().map(|i| i.message.as_str()).collect();
        for want in ["'Cidade' has an invalid name", "two packs", "'scripts' cannot", "'models/nada' does not exist", "'../fora' cannot", "'base' has an invalid name", "'base' has no folders"] {
            assert!(all.iter().any(|m| m.contains(want)), "faltou {want}: {all:?}");
        }
        assert!(!all.iter().any(|m| m.contains("on-demand")), "as 3 entregas valem: {all:?}");
        // Avisos: sem pacote nada; pacote on_demand cita a biblioteca; pacote grande demais diz quanto passou.
        assert!(pack_warnings(&d, &[]).is_empty());
        std::fs::write(d.join("models/cidade/a.bin"), vec![0u8; 3 << 20]).unwrap();
        assert!(pack_warnings(&d, &[pk("cidade", &["models/cidade"], PackMode::OnDemand)]).is_empty(), "biblioteca da Play aprovada: sem aviso");
        assert!(pack_warnings(&d, &[pk("cidade", &["models/cidade"], PackMode::InstallTime)]).is_empty());
        assert_eq!(folder_bytes(&d.join("models")), 3 << 20);
        assert_eq!(mb(PLAY_PACK + 1), "1.50 GB");
        let _ = std::fs::remove_dir_all(&d);
    }
}
