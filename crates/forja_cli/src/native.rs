//! Transforma os ajustes nativos do `forja.json` (forja_core::native) nos arquivos do app: manifesto,
//! recursos e Gradle do Android, Info.plist e nomes por idioma do iPhone. Funcoes puras sobre texto,
//! com testes que conferem o que sai, sem compilar o app.
use crate::mobile::Uses;
use forja_core::{Orientation, Project, lang::{Langs, Table}, native::{USAGE, Device}};
use serde_json::Value;
use std::{collections::BTreeMap, fs, path::Path};

/// Texto dentro de atributo ou elemento XML.
pub fn attr(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }
/// Texto de um <string> do Android: alem do XML, aspas e apostrofo precisam de barra.
pub fn android_string(s: &str) -> String { attr(s).replace('\'', "\\'").replace("&quot;", "\\\"") }

/// Nome completo da permissao: VIBRATE vira android.permission.VIBRATE.
pub fn permission(p: &str) -> String { if p.contains('.') { p.to_string() } else { format!("android.permission.{p}") } }

/// Pasta de recursos do Android para um idioma: en -> values-en, pt-BR -> values-pt-rBR, zh-Hant -> values-b+zh+Hant.
pub fn android_values_dir(lang: &str) -> String {
    let parts: Vec<&str> = lang.split('-').collect();
    match parts.as_slice() {
        [l] => format!("values-{l}"),
        [l, r] if r.len() == 2 => format!("values-{l}-r{}", r.to_uppercase()),
        _ => format!("values-b+{}", parts.join("+")),
    }
}

/// A phone service with a library of its own (docs/MOBILE_SERVICES.md): its Java side (templates/android-services) and what
/// Gradle brings, written as in build.gradle. Both only go into the Android project of a game that uses the service, never
/// into the engine (LICENSING.md "Platform SDKs"). Without them, ForjaNative.java answers "sem_sdk".
pub struct Part { pub name: &'static str, pub java: &'static str, libs: &'static [&'static str], on: fn(&Project, &Uses) -> bool }
/// One version for all of Firebase.
const FIREBASE: &str = "platform('com.google.firebase:firebase-bom:35.3.0')";
pub const PARTS: [Part; 7] = [
    Part { name: "ads", java: "ForjaAds", libs: &["'com.google.android.libraries.ads.mobile.sdk:ads-mobile-sdk:1.7.0'", "'com.google.android.ump:user-messaging-platform:4.0.0'"], on: |p, _| set(&p.services.admob.android_app_id) },
    Part { name: "purchases", java: "ForjaStore", libs: &["'com.android.billingclient:billing:9.2.1'"], on: |p, _| !p.services.store.products.is_empty() },
    Part { name: "Google sign-in", java: "ForjaLogin", libs: &["'androidx.credentials:credentials:1.6.0'", "'androidx.credentials:credentials-play-services-auth:1.6.0'", "'com.google.android.libraries.identity.googleid:googleid:1.2.1'"], on: |p, _| set(&p.services.login.google_web_client_id) },
    Part { name: "Analytics", java: "ForjaAnalytics", libs: &[FIREBASE, "'com.google.firebase:firebase-analytics'"], on: |p, _| firebase(p).is_some() && p.services.firebase.analytics },
    Part { name: "Crashlytics", java: "ForjaCrash", libs: &[FIREBASE, "'com.google.firebase:firebase-crashlytics-ndk'"], on: |p, _| firebase(p).is_some() && p.services.firebase.crashlytics },
    Part { name: "Remote Config", java: "ForjaRemote", libs: &[FIREBASE, "'com.google.firebase:firebase-config'"], on: |p, _| firebase(p).is_some() && p.services.firebase.remote_config },
    Part { name: "rating window", java: "ForjaReview", libs: &["'com.google.android.play:review:2.0.2'"], on: |_, u| u.review },
];
impl Part { pub fn on(&self, p: &Project, u: &Uses) -> bool { (self.on)(p, u) } }
pub fn set(id: &Option<String>) -> bool { id.as_deref().is_some_and(|x| !x.trim().is_empty()) }
/// The google-services.json of the project, when one of the Firebase services that need it is on.
pub fn firebase(p: &Project) -> Option<&str> {
    let f = &p.services.firebase;
    f.android.as_deref().map(str::trim).filter(|x| !x.is_empty() && (f.analytics || f.crashlytics || f.remote_config))
}
/// The apps that a google-services.json is for. Gradle stops when the game is not one of them.
pub fn firebase_apps(text: &str) -> Vec<String> {
    let v: Value = serde_json::from_str(text).unwrap_or_default();
    v["client"].as_array().into_iter().flatten().filter_map(|c| c["client_info"]["android_client_info"]["package_name"].as_str().map(String::from)).collect()
}
/// `plugins` of the root build.gradle (with the version) and of the app one: Firebase reads google-services.json with them, and
/// Crashlytics marks each build.
pub fn android_plugins(template: &str, p: &Project, root: bool) -> String {
    let mut out = String::new();
    for (on, id, version) in [(firebase(p).is_some(), "com.google.gms.google-services", "4.6.0"), (firebase(p).is_some() && p.services.firebase.crashlytics, "com.google.firebase.crashlytics", "3.0.8")] {
        if on { out += &if root { format!("    id '{id}' version '{version}' apply false\n") } else { format!("    id '{id}'\n") }; }
    }
    template.replace("    __PLUGINS__\n", &out)
}
/// What the services write in the manifest. A value of the same name in the project (`android.meta_data`) wins.
fn service_meta(p: &Project, u: &Uses) -> Vec<(&'static str, String)> {
    let mut v = vec![];
    if let Some(id) = p.services.admob.android_app_id.as_ref().filter(|x| !x.trim().is_empty()) { v.push(("com.google.android.gms.ads.APPLICATION_ID", id.trim().to_string())); }
    // A game that says who is playing: Analytics only starts after that (ForjaAnalytics.start).
    if u.audience && firebase(p).is_some() && p.services.firebase.analytics { v.push(("firebase_analytics_collection_enabled", "false".into())); }
    v.retain(|(k, _)| !p.android.meta_data.contains_key(*k));
    v
}

/// AndroidManifest.xml completo.
/// `uses.share`: FileProvider para share() com imagem; `uses.notify`: receptor das notificacoes locais (notify).
pub fn android_manifest(p: &Project, has_icons: bool, uses: &Uses) -> String {
    let a = &p.android;
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!-- Made by Forja from forja.json. Changes here are lost on the next build: use forja.json or the native/android folder. -->\n<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\">\n    <uses-feature android:glEsVersion=\"0x00030000\" android:required=\"true\" />\n");
    for f in &a.features { out += &format!("    <uses-feature android:name=\"{}\" android:required=\"{}\" />\n", attr(&f.name), f.required); }
    let mut perms: Vec<String> = a.permissions.iter().map(|x| permission(x)).collect();
    perms.sort();
    perms.dedup();
    for x in &perms {
        // Gravar arquivos so serve ate o Android 9: do 10 em diante a galeria nao pede permissao.
        let max = if x == "android.permission.WRITE_EXTERNAL_STORAGE" { " android:maxSdkVersion=\"28\"" } else { "" };
        out += &format!("    <uses-permission android:name=\"{}\"{max} />\n", attr(x));
    }
    let icon = if has_icons { "@mipmap/ic_launcher" } else { "@android:drawable/sym_def_app_icon" };
    out += &format!("    <application android:label=\"@string/app_name\" android:icon=\"{icon}\" android:hasCode=\"true\" android:appCategory=\"game\"\n        android:theme=\"@style/Theme.Forja\" android:allowBackup=\"{}\" android:largeHeap=\"{}\">\n", a.allow_backup, a.large_heap);
    for (k, v) in a.meta_data.iter().map(|(k, v)| (k.as_str(), v.clone())).chain(service_meta(p, uses)) { out += &format!("        <meta-data android:name=\"{}\" android:value=\"{}\" />\n", attr(k), attr(&v)); }
    let orient = match p.orientation { Orientation::Portrait => "portrait", Orientation::Landscape => "sensorLandscape" };
    // configChanges has them all: a screen that Android makes again closes the game (MainActivity.onDestroy).
    // singleTask: the engine starts once in each process, so a second screen of the game (some launchers and stores open one when the
    // game is already open) stayed black. Now the one that is open comes back.
    out += &format!("        <activity android:name=\"com.forja.player.MainActivity\" android:exported=\"true\" android:screenOrientation=\"{orient}\" android:launchMode=\"singleTask\"\n            android:configChanges=\"layoutDirection|locale|orientation|keyboardHidden|screenSize|smallestScreenSize|density|keyboard|navigation|screenLayout|uiMode|mcc|mnc|touchscreen|colorMode|grammaticalGender|fontScale|fontWeightAdjustment|assetsPaths\">\n            <meta-data android:name=\"android.app.lib_name\" android:value=\"forja_player\" />\n            <intent-filter>\n                <action android:name=\"android.intent.action.MAIN\" />\n                <category android:name=\"android.intent.category.LAUNCHER\" />\n            </intent-filter>\n");
    for l in &a.deep_links {
        let verify = if l.auto_verify { " android:autoVerify=\"true\"" } else { "" };
        let mut data = format!("android:scheme=\"{}\"", attr(&l.scheme));
        if let Some(h) = &l.host { data += &format!(" android:host=\"{}\"", attr(h)); }
        if let Some(pp) = &l.path_prefix { data += &format!(" android:pathPrefix=\"{}\"", attr(pp)); }
        out += &format!("            <intent-filter{verify}>\n                <action android:name=\"android.intent.action.VIEW\" />\n                <category android:name=\"android.intent.category.DEFAULT\" />\n                <category android:name=\"android.intent.category.BROWSABLE\" />\n                <data {data} />\n            </intent-filter>\n");
    }
    out += "        </activity>\n";
    if uses.share {
        out += "        <provider android:name=\"androidx.core.content.FileProvider\" android:authorities=\"${applicationId}.forja.files\"\n            android:exported=\"false\" android:grantUriPermissions=\"true\">\n            <meta-data android:name=\"android.support.FILE_PROVIDER_PATHS\" android:resource=\"@xml/forja_files\" />\n        </provider>\n";
    }
    if uses.notify { out += "        <receiver android:name=\"com.forja.player.ForjaAlarm\" android:exported=\"false\" />\n"; }
    out += "    </application>\n</manifest>\n";
    out
}

/// `assetPacks` do app/build.gradle: os modulos dos pacotes extras (gerados por `asset_pack_gradle`).
fn asset_packs(packs: &[forja_core::native::AssetPack]) -> String {
    if packs.is_empty() { return String::new(); }
    format!("    assetPacks = [{}]\n", packs.iter().map(|p| format!("\":{}\"", p.name)).collect::<Vec<_>>().join(", "))
}
/// build.gradle do modulo de um pacote extra (templates/asset-pack.gradle, com os nomes da Play).
pub fn asset_pack_gradle(p: &forja_core::native::AssetPack) -> String {
    include_str!("../../../templates/asset-pack.gradle").replace("__PACK__", &p.name).replace("__MODE__", p.mode.gradle())
}

/// O jogo tem pacote fast_follow ou on_demand (precisa da biblioteca da Play e do ForjaPacks.java).
pub fn later_packs(p: &Project) -> bool { p.android.asset_packs.iter().any(|k| k.mode != forja_core::native::PackMode::InstallTime) }

/// Troca as marcas do app/build.gradle do modelo: versoes do Android, arquiteturas e bibliotecas.
pub fn android_gradle(template: &str, p: &Project, code: u32, uses: &Uses) -> String {
    let a = &p.android;
    let abis = a.abis.iter().map(|x| format!("'{}'", x.android())).collect::<Vec<_>>().join(", ");
    let mut deps = a.dependencies.iter().map(|d| format!("    implementation '{d}'\n")).collect::<String>();
    // Pacotes que chegam depois da instalacao: a biblioteca da Play que pede e acha eles. So neste jogo gerado,
    // nunca na engine (LICENSING.md; docs/BUILD_PIPELINE.md §7.6).
    if later_packs(p) { deps += &format!("    implementation '{}'\n", forja_core::native::PLAY_ASSET_LIB); }
    // The libraries of the services. One that the project asks for by itself (group:name) keeps the project's version.
    let mine: Vec<String> = a.dependencies.iter().map(|d| format!("{}:", d.splitn(3, ':').take(2).collect::<Vec<_>>().join(":"))).collect();
    for lib in PARTS.iter().filter(|x| x.on(p, uses)).flat_map(|x| x.libs) {
        let line = format!("    implementation {lib}\n");
        if !deps.contains(&line) && !mine.iter().any(|m| lib.contains(&format!("'{m}"))) { deps += &line; }
    }
    android_plugins(template, p, false).replace("__ID__", &p.bundle_id).replace("__VERSION_CODE__", &code.to_string()).replace("__VERSION__", &p.version)
        .replace("__MIN_SDK__", &a.min_sdk.to_string()).replace("__TARGET_SDK__", &a.target_sdk.to_string())
        .replace("__ABIS__", &abis).replace("    __DEPENDENCIES__\n", &deps)
        .replace("    __ASSET_PACKS__\n", &asset_packs(&a.asset_packs))
}

/// Recursos gerados: nome (e por idioma), tela acesa, tema e tela de abertura.
pub fn android_resources(root: &Path, p: &Project, res: &Path, has_icons: bool) -> Result<(), String> {
    let w = |rel: &str, s: String| -> Result<(), String> {
        let f = res.join(rel);
        fs::create_dir_all(f.parent().unwrap()).map_err(|e| e.to_string())?;
        fs::write(&f, s).map_err(|e| format!("{}: {e}", f.display()))
    };
    let strings = |n: &str| format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources><string name=\"app_name\">{}</string></resources>\n", android_string(n));
    w("values/strings.xml", strings(&p.name))?;
    // Idiomas que sairam do forja.json somem do app.
    for e in fs::read_dir(res).map_err(|e| e.to_string())?.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if n.starts_with("values-") && e.path().join("strings.xml").is_file() && !p.names.keys().any(|l| android_values_dir(l) == n) { let _ = fs::remove_file(e.path().join("strings.xml")); }
    }
    for (lang, n) in &p.names { w(&format!("{}/strings.xml", android_values_dir(lang)), strings(n))?; }
    w("values/bools.xml", format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources><bool name=\"forja_keep_screen_on\">{}</bool></resources>\n", p.android.keep_screen_on))?;
    // Tema: sem tela de abertura, o mesmo de antes; com ela, a cor e o logo no fundo da janela (todo
    // Android) e a tela de abertura do sistema (Android 12+).
    let logo_png = res.join("drawable-nodpi/forja_splash_logo.png");
    let _ = fs::remove_file(&logo_png);
    let _ = fs::remove_file(res.join("values-v31/themes.xml"));
    let Some(s) = &p.splash else {
        return w("values/themes.xml", "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources><style name=\"Theme.Forja\" parent=\"Theme.AppCompat.NoActionBar\" /></resources>\n".into());
    };
    let logo = match &s.image {
        Some(img) => { fs::create_dir_all(logo_png.parent().unwrap()).map_err(|e| e.to_string())?; fs::copy(root.join(img), &logo_png).map_err(|e| e.to_string())?; "@drawable/forja_splash_logo" }
        None if has_icons => "@mipmap/ic_launcher",
        None => "@android:drawable/sym_def_app_icon",
    };
    w("values/colors.xml", format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources><color name=\"forja_splash\">{}</color></resources>\n", s.color))?;
    w("drawable/forja_splash.xml", format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<layer-list xmlns:android=\"http://schemas.android.com/apk/res/android\">\n    <item android:drawable=\"@color/forja_splash\" />\n    <item><bitmap android:gravity=\"center\" android:src=\"{logo}\" /></item>\n</layer-list>\n"))?;
    let style = |extra: &str| format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources>\n    <style name=\"Theme.Forja\" parent=\"Theme.AppCompat.NoActionBar\">\n        <item name=\"android:windowBackground\">@drawable/forja_splash</item>\n{extra}    </style>\n</resources>\n");
    w("values/themes.xml", style(""))?;
    w("values-v31/themes.xml", style(&format!("        <item name=\"android:windowSplashScreenBackground\">@color/forja_splash</item>\n        <item name=\"android:windowSplashScreenAnimatedIcon\">{logo}</item>\n")))
}

/// Valor JSON em XML de plist.
pub fn plist_value(v: &Value) -> String {
    match v {
        Value::Bool(b) => if *b { "<true/>".into() } else { "<false/>".into() },
        Value::Number(n) if n.is_i64() || n.is_u64() => format!("<integer>{n}</integer>"),
        Value::Number(n) => format!("<real>{n}</real>"),
        Value::String(s) => format!("<string>{}</string>", attr(s)),
        Value::Array(a) => format!("<array>{}</array>", a.iter().map(plist_value).collect::<String>()),
        Value::Object(o) => format!("<dict>{}</dict>", o.iter().map(|(k, v)| format!("<key>{}</key>{}", attr(k), plist_value(v))).collect::<String>()),
        Value::Null => String::new(),
    }
}

/// Info.plist do app de iPhone. `icons` e o trecho CFBundleIcons (vazio sem icones);
/// `platform` e iPhoneSimulator ou iPhoneOS; `splash_image` e o nome do PNG solto no app; `uses` diz quais servicos entram (crate::iphone).
pub fn ios_plist(p: &Project, code: u32, icons: &str, platform: &str, splash_image: Option<&str>, uses: &Uses) -> String {
    let i = &p.ios;
    let name = attr(&p.name);
    let o = match p.orientation { Orientation::Portrait => "<string>UIInterfaceOrientationPortrait</string>", Orientation::Landscape => "<string>UIInterfaceOrientationLandscapeLeft</string><string>UIInterfaceOrientationLandscapeRight</string>" };
    let family: String = i.devices.iter().map(|d| match d { Device::Iphone => "<integer>1</integer>", Device::Ipad => "<integer>2</integer>" }).collect();
    let launch = match splash_image { Some(n) => format!("<dict><key>UIImageName</key><string>{}</string><key>UIImageRespectsSafeAreaInsets</key><true/></dict>", attr(n)), None => "<dict/>".into() };
    let mut extra = String::new();
    for (k, v) in &i.usage { if let Some((_, key)) = USAGE.iter().find(|(u, _)| u == k) { extra += &format!("<key>{key}</key><string>{}</string>\n", attr(v)); } }
    let schemes: Vec<String> = i.url_schemes.iter().cloned().chain(crate::iphone::url_scheme(p)).collect();
    if !schemes.is_empty() {
        let s: String = schemes.iter().map(|x| format!("<string>{}</string>", attr(x))).collect();
        extra += &format!("<key>CFBundleURLTypes</key><array><dict><key>CFBundleURLName</key><string>{}</string><key>CFBundleURLSchemes</key><array>{s}</array></dict></array>\n", attr(&p.bundle_id));
    }
    if !i.background_modes.is_empty() { extra += &format!("<key>UIBackgroundModes</key><array>{}</array>\n", i.background_modes.iter().map(|m| format!("<string>{}</string>", attr(m))).collect::<String>()); }
    if !p.names.is_empty() {
        let mut langs: Vec<&str> = std::iter::once(p.main_language.as_str()).chain(p.names.keys().map(String::as_str)).collect();
        langs.dedup();
        extra += &format!("<key>CFBundleLocalizations</key><array>{}</array>\n", langs.iter().map(|l| format!("<string>{l}</string>")).collect::<String>());
    }
    for (k, v) in crate::iphone::plist(p, uses) { extra += &format!("<key>{k}</key>{}\n", plist_value(&v)); }
    for (k, v) in &i.info_plist { extra += &format!("<key>{}</key>{}\n", attr(k), plist_value(v)); }
    format!(r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>Game</string>
<key>CFBundleIdentifier</key><string>{id}</string>
<key>CFBundleName</key><string>{name}</string>
<key>CFBundleDisplayName</key><string>{name}</string>
<key>CFBundleDevelopmentRegion</key><string>{lang}</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>{v}</string>
<key>CFBundleVersion</key><string>{code}</string>
{icons}
<key>LSRequiresIPhoneOS</key><true/>
<key>MinimumOSVersion</key><string>{min}</string>
<key>CFBundleSupportedPlatforms</key><array><string>{platform}</string></array>
<key>UIDeviceFamily</key><array>{family}</array>
<key>UILaunchScreen</key>{launch}
<key>UIApplicationSceneManifest</key><dict><key>UIApplicationSupportsMultipleScenes</key><false/>
<key>UISceneConfigurations</key><dict><key>UIWindowSceneSessionRoleApplication</key><array><dict>
<key>UISceneConfigurationName</key><string>Default</string><key>UISceneDelegateClassName</key><string>ForjaSceneDelegate</string>
</dict></array></dict></dict>
<key>UIRequiresFullScreen</key><true/>
<key>UIStatusBarHidden</key>{bar}
<key>ITSAppUsesNonExemptEncryption</key>{enc}
<key>CADisableMinimumFrameDurationOnPhone</key><true/>
<key>UISupportedInterfaceOrientations</key><array>{o}</array>
{extra}</dict></plist>
"#, id = attr(&p.bundle_id), v = attr(&p.version), min = attr(&i.min_ios), lang = attr(&p.main_language),
        bar = if i.status_bar_hidden { "<true/>" } else { "<false/>" }, enc = if i.encryption_exempt { "<false/>" } else { "<true/>" })
}

/// Info.plist do app do Mac (crate::desktop). `exe` e o nome do executavel em Contents/MacOS; `icon` diz se
/// Contents/Resources/AppIcon.icns existe. Nomes por idioma: os mesmos InfoPlist.strings do iPhone.
pub fn mac_plist(p: &Project, code: u32, exe: &str, icon: bool) -> String {
    let name = attr(&p.name);
    let mut extra = String::new();
    if icon { extra += "<key>CFBundleIconFile</key><string>AppIcon</string>\n"; }
    if !p.names.is_empty() {
        let mut langs: Vec<&str> = std::iter::once(p.main_language.as_str()).chain(p.names.keys().map(String::as_str)).collect();
        langs.dedup();
        extra += &format!("<key>CFBundleLocalizations</key><array>{}</array>\n", langs.iter().map(|l| format!("<string>{}</string>", attr(l))).collect::<String>());
    }
    format!(r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>{exe}</string>
<key>CFBundleIdentifier</key><string>{id}</string>
<key>CFBundleName</key><string>{name}</string>
<key>CFBundleDisplayName</key><string>{name}</string>
<key>CFBundleDevelopmentRegion</key><string>{lang}</string>
<key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>{v}</string>
<key>CFBundleVersion</key><string>{code}</string>
<key>LSMinimumSystemVersion</key><string>11.0</string>
<key>LSApplicationCategoryType</key><string>public.app-category.games</string>
<key>NSHighResolutionCapable</key><true/>
<key>NSSupportsAutomaticGraphicsSwitching</key><true/>
{extra}</dict></plist>
"#, exe = attr(exe), id = attr(&p.bundle_id), v = attr(&p.version), lang = attr(&p.main_language))
}

/// Pagina do jogo na Web (crate::desktop): a tela ocupa a janela toda e o jogo carrega o game.js do wasm-bindgen.
/// O winit avisa que assumiu o laco de eventos com uma excecao de proposito: essa nao e erro.
pub fn web_index(p: &Project, icon: bool) -> String {
    let link = if icon { "<link rel=\"icon\" href=\"icon.png\">\n" } else { "" };
    format!(r#"<!doctype html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, user-scalable=no">
<title>{name}</title>
{link}<style>html, body {{ margin: 0; height: 100%; background: #000; overflow: hidden; }} canvas#forja {{ width: 100%; height: 100%; display: block; outline: none; touch-action: none; }}</style>
</head>
<body>
<canvas id="forja"></canvas>
<script type="module">
import init from "./game.js";
init().catch((e) => {{ if (!String(e && e.message).startsWith("Using exceptions for control flow")) throw e; }});
</script>
</body>
</html>
"#, lang = attr(&p.main_language), name = attr(&p.name))
}

/// Recurso do .exe do Windows (crate::desktop::windows_icon): o icone e o nome e a versao que aparecem em
/// Propriedades > Detalhes. Aspas viram aspas duplas, como o formato .rc pede.
pub fn windows_rc(p: &Project) -> String {
    let q = |s: &str| s.replace('"', "\"\"").replace(['\n', '\r'], " ");
    let mut n = p.version.split('.').map(|x| x.parse::<u16>().unwrap_or(0)).chain(std::iter::repeat(0));
    let (a, b, c) = (n.next().unwrap_or(0), n.next().unwrap_or(0), n.next().unwrap_or(0));
    format!(r#"1 ICON "icon.ico"
1 VERSIONINFO
FILEVERSION {a},{b},{c},0
PRODUCTVERSION {a},{b},{c},0
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "FileDescription", "{name}"
      VALUE "ProductName", "{name}"
      VALUE "InternalName", "{name}"
      VALUE "FileVersion", "{v}"
      VALUE "ProductVersion", "{v}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#, name = q(&p.name), v = q(&p.version))
}

/// Atalho do jogo no Linux (<nome>.desktop): abre o programa da mesma pasta.
pub fn linux_desktop(p: &Project, exe: &str, icon: bool) -> String {
    let one = |s: &str| s.replace(['\n', '\r'], " ");
    let mut s = format!("[Desktop Entry]\nType=Application\nName={}\nExec=./{}\nCategories=Game;\nTerminal=false\n", one(&p.name), one(exe));
    if icon { s += &format!("Icon=./{}.png\n", one(exe)); }
    for (lang, n) in &p.names { s += &format!("Name[{}]={}\n", one(lang), one(n)); }
    s
}

/// What the phone shows outside the game, in its own language: <language>.lproj/InfoPlist.strings. The name of the app comes from `names`, and
/// the reasons of the permissions (`ios.usage`) from the texts of the game, when languages/<language>.json has that sentence as a key.
pub fn ios_localized(app: &Path, p: &Project, texts: &Langs) -> Result<(), String> {
    for e in fs::read_dir(app).map_err(|e| e.to_string())?.flatten() {
        if e.file_name().to_string_lossy().ends_with(".lproj") { let _ = fs::remove_dir_all(e.path()); }
    }
    let line = |k: &str, v: &str| format!("\"{k}\" = \"{}\";\n", v.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n"));
    let reasons = |t: &Table| p.ios.usage.iter().filter_map(|(k, v)| Some(line(USAGE.iter().find(|(u, _)| u == k)?.1, t.get(v)?))).collect::<String>();
    let short = |l: &str| l.split(['-', '_']).next().unwrap_or("").to_lowercase();
    let mut langs: BTreeMap<&str, String> = p.names.iter().map(|(l, n)| {
        let t = texts.tables.get(&l.to_lowercase()).or_else(|| texts.tables.get(&short(l)));
        (l.as_str(), [line("CFBundleDisplayName", n), line("CFBundleName", n), t.map(reasons).unwrap_or_default()].concat())
    }).collect();
    // A language of the game where the app has no name of its own.
    for (l, t) in &texts.tables {
        let r = reasons(t);
        if !r.is_empty() && !langs.keys().any(|x| short(x) == short(l)) { langs.insert(l, r); }
    }
    for (lang, text) in langs {
        let d = app.join(format!("{lang}.lproj"));
        fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        fs::write(d.join("InfoPlist.strings"), text).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use forja_core::native::{Abi, DeepLink, Feature, Splash};
    use serde_json::json;

    /// xmllint confere a sintaxe do XML quando existe (macOS e a maioria dos Linux).
    fn xml_ok(text: &str) {
        let f = std::env::temp_dir().join(format!("forja-xml-{}-{}.xml", std::process::id(), text.len()));
        fs::write(&f, text).unwrap();
        if let Ok(o) = std::process::Command::new("xmllint").arg("--noout").arg(&f).output() { assert!(o.status.success(), "{}\n{text}", String::from_utf8_lossy(&o.stderr)); }
        let _ = fs::remove_file(f);
    }

    fn jogo() -> Project {
        let mut p: Project = serde_json::from_value(json!({"name": "Meu \"Jogo\" & Cia", "bundle_id": "com.estudio.meujogo", "version": "1.2.3", "start_scene": "main"})).unwrap();
        p.android.permissions = vec!["VIBRATE".into(), "com.google.android.gms.permission.AD_ID".into(), "VIBRATE".into()];
        p.android.features.push(Feature { name: "android.hardware.camera".into(), required: false });
        p.android.meta_data.insert("com.google.android.gms.ads.APPLICATION_ID".into(), "ca-app-pub-3940256099942544~3347511713".into());
        p.android.deep_links.push(DeepLink { scheme: "https".into(), host: Some("meujogo.com".into()), path_prefix: Some("/convite".into()), auto_verify: true });
        p.android.abis = vec![Abi::Arm64V8a, Abi::X86_64];
        p.android.dependencies.push("com.google.android.play:review:2.0.2".into());
        p.android.min_sdk = 28;
        p.names.insert("en".into(), "My Game".into());
        p.names.insert("pt-BR".into(), "Meu Jogo".into());
        p.ios.usage.insert("camera".into(), "Para tirar foto do seu personagem".into());
        p.ios.url_schemes.push("meujogo".into());
        p.ios.info_plist.insert("GADApplicationIdentifier".into(), json!("ca-app-pub-3940256099942544~1458002511"));
        p.ios.info_plist.insert("SKAdNetworkItems".into(), json!([{"SKAdNetworkIdentifier": "cstr6suwn9.skadnetwork"}]));
        p
    }

    #[test]
    fn pacotes_extras_no_gradle() {
        use forja_core::native::{AssetPack, PackMode};
        let mut p = jogo();
        let t = "android {\n    __ASSET_PACKS__\n    compileOptions {}\n}\n    __DEPENDENCIES__\n";
        assert!(!android_gradle(t, &p, 1, &Uses::default()).contains("assetPacks"), "sem pacote, nada");
        p.android.asset_packs = vec![AssetPack { name: "cenario_2".into(), folders: vec!["models/cidade".into()], mode: PackMode::InstallTime },
            AssetPack { name: "musicas".into(), folders: vec!["sounds/musicas".into()], mode: PackMode::InstallTime }];
        assert!(android_gradle(t, &p, 1, &Uses::default()).contains("    assetPacks = [\":cenario_2\", \":musicas\"]\n"));
        let m = asset_pack_gradle(&p.android.asset_packs[0]);
        assert!(m.contains("id 'com.android.asset-pack'") && m.contains("packName = \"cenario_2\"") && m.contains("Type = \"install-time\"") && !m.contains("__"), "{m}");
        assert!(!android_gradle(t, &p, 1, &Uses::default()).contains("asset-delivery"), "so pacotes de instalacao: sem a biblioteca da Play");
        p.android.asset_packs[1].mode = PackMode::OnDemand;
        let g = android_gradle(t, &p, 1, &Uses::default());
        assert_eq!(g.matches("implementation 'com.google.android.play:asset-delivery:2.3.0'").count(), 1, "{g}");
        assert!(asset_pack_gradle(&p.android.asset_packs[1]).contains("Type = \"on-demand\""));
    }
    #[test]
    fn manifesto_com_tudo_e_escapado() {
        let m = android_manifest(&jogo(), true, &Uses::default());
        assert_eq!(m.matches("android.permission.VIBRATE").count(), 1, "permissao repetida sai uma vez");
        for x in ["com.google.android.gms.permission.AD_ID", "android.hardware.camera\" android:required=\"false\"", "ca-app-pub-3940256099942544~3347511713",
            "android:autoVerify=\"true\"", "android:host=\"meujogo.com\" android:pathPrefix=\"/convite\"", "@style/Theme.Forja", "android:allowBackup=\"false\"", "@mipmap/ic_launcher", "android:launchMode=\"singleTask\""] {
            assert!(m.contains(x), "faltou {x}\n{m}");
        }
        assert_eq!(m.matches("<intent-filter").count(), 2);
        xml_ok(&m);
        xml_ok(&android_manifest(&serde_json::from_value(json!({"name": "J", "bundle_id": "com.a.b", "start_scene": "main"})).unwrap(), false, &Uses::default()));
        let mut p = jogo();
        p.android.permissions.push("WRITE_EXTERNAL_STORAGE".into());
        let m = android_manifest(&p, true, &Uses { share: true, notify: true, ..Default::default() });
        xml_ok(&m);
        assert!(m.contains("WRITE_EXTERNAL_STORAGE\" android:maxSdkVersion=\"28\""), "{m}");
        assert!(m.contains("androidx.core.content.FileProvider") && m.contains("@xml/forja_files"), "{m}");
        assert!(m.contains("com.forja.player.ForjaAlarm"), "{m}");
    }

    /// Each service brings its own library, and a game without services gets nothing at all.
    #[test]
    fn services_bring_only_their_libraries() {
        let read = |f: &str| fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates/android").join(f)).unwrap();
        let (app, root) = (read("app/build.gradle"), read("build.gradle"));
        let game = |services: Value| -> Project { serde_json::from_value(json!({"name": "J", "bundle_id": "com.a.b", "start_scene": "main", "services": services})).unwrap() };
        let on = |p: &Project, u: &Uses| -> Vec<&'static str> { PARTS.iter().filter(|x| x.on(p, u)).map(|x| x.java).collect() };
        let none = Uses::default();
        let p = game(json!({}));
        let g = android_gradle(&app, &p, 1, &none);
        assert!(on(&p, &none).is_empty() && g.matches("implementation").count() == 2 && !g.contains("__") && !android_plugins(&root, &p, true).contains("firebase"), "{g}");
        assert!(!android_manifest(&p, true, &none).contains("com.google"));
        assert!(g.contains("plugins {\n    alias(libs.plugins.android.application)\n}"), "{g}");

        let ads = game(json!({"admob": {"android_app_id": " ca-app-pub-1~2 "}}));
        assert_eq!(on(&ads, &none), ["ForjaAds"]);
        assert!(android_manifest(&ads, true, &none).contains("\"com.google.android.gms.ads.APPLICATION_ID\" android:value=\"ca-app-pub-1~2\""));
        assert!(android_gradle(&app, &ads, 1, &none).contains("ads-mobile-sdk:") && on(&game(json!({"admob": {"ios_app_id": "ca-app-pub-1~2"}})), &none).is_empty(), "only the iPhone has ads");
        assert_eq!(on(&game(json!({"store": {"products": [{"id": "a", "kind": "consumable"}]}})), &none), ["ForjaStore"]);
        assert_eq!(on(&game(json!({"login": {"google_web_client_id": "1.apps.googleusercontent.com", "apple": true}})), &none), ["ForjaLogin"]);
        assert_eq!(on(&p, &Uses { review: true, ..none }), ["ForjaReview"]);

        // Firebase: each service apart, one version for all, the two Gradle plugins, and nothing without the file of Android.
        let fire = |f: Value| game(json!({"firebase": f}));
        assert!(on(&fire(json!({"ios": "config/GoogleService-Info.plist", "analytics": true})), &none).is_empty());
        let one = fire(json!({"android": "config/google-services.json", "analytics": true}));
        assert_eq!(on(&one, &none), ["ForjaAnalytics"]);
        assert!(!android_plugins(&root, &one, true).contains("crashlytics"));
        let all = fire(json!({"android": "config/google-services.json", "analytics": true, "crashlytics": true, "remote_config": true}));
        let g = android_gradle(&app, &all, 1, &none);
        assert_eq!(on(&all, &none), ["ForjaAnalytics", "ForjaCrash", "ForjaRemote"]);
        assert!(g.matches("firebase-bom").count() == 1 && g.contains("    id 'com.google.gms.google-services'\n    id 'com.google.firebase.crashlytics'\n}"), "{g}");
        assert!(android_plugins(&root, &all, true).contains("id 'com.google.firebase.crashlytics' version '") && android_plugins(&root, &all, true).matches("apply false").count() == 3);
        assert_eq!(firebase_apps(r#"{"client": [{"client_info": {"android_client_info": {"package_name": "com.a.b"}}}, {}]}"#), ["com.a.b"]);
        assert!(firebase_apps("no").is_empty());

        // A game that says who is playing: Analytics waits for it.
        let m = android_manifest(&all, true, &Uses { audience: true, ..none });
        // Bigger or bolder letters in the settings of the phone don't make the screen again.
        assert!(m.contains("|fontScale|fontWeightAdjustment|"));
        assert!(m.contains("firebase_analytics_collection_enabled\" android:value=\"false\"") && !android_manifest(&all, true, &none).contains("collection_enabled"));
        xml_ok(&m);
        // What the project writes by hand wins, and nothing appears twice.
        let mut p = jogo();
        p.services = serde_json::from_value(json!({"admob": {"android_app_id": "ca-app-pub-9~9"}})).unwrap();
        assert_eq!(android_manifest(&p, true, &none).matches("gms.ads.APPLICATION_ID").count(), 1);
        assert_eq!(android_gradle(&app, &p, 1, &Uses { review: true, ..none }).matches("play:review").count(), 1);
        for x in &PARTS { assert!(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../templates/android-services/{}.java", x.java)).is_file(), "{}", x.java); }
    }

    #[test]
    fn gradle_e_recursos() {
        let p = jogo();
        let t = "minSdk __MIN_SDK__\ntargetSdk __TARGET_SDK__\nversionCode __VERSION_CODE__\nabiFilters __ABIS__\ndependencies {\n    implementation libs.x\n    __DEPENDENCIES__\n}\n";
        let g = android_gradle(t, &p, 1_002_003, &Uses::default());
        assert!(g.contains("minSdk 28\n") && g.contains("targetSdk 36\n") && g.contains("versionCode 1002003"));
        assert!(g.contains("abiFilters 'arm64-v8a', 'x86_64'"));
        assert!(g.contains("    implementation 'com.google.android.play:review:2.0.2'\n}") && !g.contains("__"));
        assert_eq!(android_values_dir("en"), "values-en");
        assert_eq!(android_values_dir("pt-BR"), "values-pt-rBR");
        assert_eq!(android_values_dir("zh-Hant"), "values-b+zh+Hant");
        assert_eq!(android_string("Pedro's \"Jogo\" & <Cia>"), "Pedro\\'s \\\"Jogo\\\" &amp; &lt;Cia&gt;");

        let d = std::env::temp_dir().join(format!("forja-native-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let res = d.join("res");
        android_resources(&d, &p, &res, true).unwrap();
        assert!(fs::read_to_string(res.join("values-en/strings.xml")).unwrap().contains("My Game"));
        assert!(fs::read_to_string(res.join("values-pt-rBR/strings.xml")).unwrap().contains("Meu Jogo"));
        assert!(fs::read_to_string(res.join("values/bools.xml")).unwrap().contains(">true<"));
        assert!(!res.join("values-v31/themes.xml").exists(), "sem splash, sem tela do sistema");
        // Com tela de abertura e sem um idioma: o tema muda e o idioma tirado some.
        let mut q = p.clone();
        q.splash = Some(Splash { color: "#101113".into(), image: None });
        q.names.remove("en");
        android_resources(&d, &q, &res, true).unwrap();
        assert!(!res.join("values-en/strings.xml").exists());
        let v31 = fs::read_to_string(res.join("values-v31/themes.xml")).unwrap();
        assert!(v31.contains("windowSplashScreenBackground") && v31.contains("@mipmap/ic_launcher"));
        assert!(fs::read_to_string(res.join("drawable/forja_splash.xml")).unwrap().contains("@color/forja_splash"));
        assert!(fs::read_to_string(res.join("values/colors.xml")).unwrap().contains("#101113"));
        for f in ["values/strings.xml", "values-pt-rBR/strings.xml", "values/bools.xml", "values/themes.xml", "values-v31/themes.xml", "values/colors.xml", "drawable/forja_splash.xml"] {
            xml_ok(&fs::read_to_string(res.join(f)).unwrap());
        }
        let _ = fs::remove_dir_all(&d);
    }

    /// The name and the reasons of the permissions in the language of the phone. A sentence with no translation stays as it is in Info.plist.
    #[test]
    fn iphone_texts_in_each_language() {
        let mut p = jogo();
        p.ios.usage.insert("tracking".into(), "Para anúncios que combinam com você".into());
        let d = std::env::temp_dir().join(format!("forja-lproj-{}", std::process::id()));
        fs::create_dir_all(d.join("fr.lproj")).unwrap();
        let file = |l: &str, k: &str, v: &str| (l.to_string(), json!({k: v}).to_string());
        let texts = Langs::from_files("pt", [file("en", "Para anúncios que combinam com você", "For \"better\" ads"), file("es", "Para anúncios que combinam com você", "Para anuncios mejores"),
            file("pt", "Para tirar foto do seu personagem", "Foto do personagem"), file("it", "outra frase", "altra frase")]);
        ios_localized(&d, &p, &texts).unwrap();
        let read = |l: &str| fs::read_to_string(d.join(format!("{l}.lproj/InfoPlist.strings"))).unwrap_or_default();
        assert_eq!(read("en"), "\"CFBundleDisplayName\" = \"My Game\";\n\"CFBundleName\" = \"My Game\";\n\"NSUserTrackingUsageDescription\" = \"For \\\"better\\\" ads\";\n");
        assert_eq!(read("es"), "\"NSUserTrackingUsageDescription\" = \"Para anuncios mejores\";\n", "a language with no name of its own");
        assert!(read("pt-BR").contains("\"NSCameraUsageDescription\" = \"Foto do personagem\";"), "pt-BR reads languages/pt.json");
        for l in ["pt", "it", "fr"] { assert!(!d.join(format!("{l}.lproj")).exists(), "{l}"); }
        for l in ["en", "es", "pt-BR"] {
            if let Ok(o) = std::process::Command::new("plutil").arg("-lint").arg(d.join(format!("{l}.lproj/InfoPlist.strings"))).output() { assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stdout)); }
        }
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn info_plist_com_extras() {
        let p = jogo();
        let s = ios_plist(&p, 1_002_003, "", "iPhoneSimulator", Some("forja_splash.png"), &Uses::default());
        for x in ["<string>Meu &quot;Jogo&quot; &amp; Cia</string>", "NSCameraUsageDescription", "<key>CFBundleURLSchemes</key><array><string>meujogo</string></array>",
            "<key>GADApplicationIdentifier</key><string>ca-app-pub-3940256099942544~1458002511</string>",
            "<key>SKAdNetworkItems</key><array><dict><key>SKAdNetworkIdentifier</key><string>cstr6suwn9.skadnetwork</string></dict></array>",
            "<key>ITSAppUsesNonExemptEncryption</key><false/>", "<key>MinimumOSVersion</key><string>15.0</string>",
            "<integer>1</integer><integer>2</integer>", "<key>UIImageName</key><string>forja_splash.png</string>",
            "<key>CFBundleLocalizations</key><array><string>pt</string><string>en</string><string>pt-BR</string></array>"] {
            assert!(s.contains(x), "faltou {x}\n{s}");
        }
        // plutil confere a sintaxe do plist quando existe (macOS).
        let f = std::env::temp_dir().join(format!("forja-native-{}.plist", std::process::id()));
        fs::write(&f, &s).unwrap();
        if let Ok(o) = std::process::Command::new("plutil").arg("-lint").arg(&f).output() { assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stdout)); }
        let _ = fs::remove_file(f);
    }

    #[test]
    fn mac_web_linux_files() {
        let p = jogo();
        let s = mac_plist(&p, 1_002_003, "Meu \"Jogo\" & Cia", true);
        for x in ["<key>CFBundleExecutable</key><string>Meu &quot;Jogo&quot; &amp; Cia</string>", "<key>CFBundleVersion</key><string>1002003</string>",
            "<key>CFBundleIconFile</key><string>AppIcon</string>", "<key>LSMinimumSystemVersion</key><string>11.0</string>",
            "<key>CFBundleLocalizations</key><array><string>pt</string><string>en</string><string>pt-BR</string></array>"] {
            assert!(s.contains(x), "faltou {x}\n{s}");
        }
        assert!(!s.contains("UIDeviceFamily") && !mac_plist(&p, 1, "x", false).contains("CFBundleIconFile"));
        let f = std::env::temp_dir().join(format!("forja-mac-{}.plist", std::process::id()));
        fs::write(&f, &s).unwrap();
        if let Ok(o) = std::process::Command::new("plutil").arg("-lint").arg(&f).output() { assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stdout)); }
        let _ = fs::remove_file(f);
        let h = web_index(&p, true);
        assert!(h.contains("<title>Meu &quot;Jogo&quot; &amp; Cia</title>") && h.contains("<canvas id=\"forja\">") && h.contains("import init from \"./game.js\"") && h.contains("icon.png"));
        let d = linux_desktop(&p, "meu-jogo", true);
        assert!(d.starts_with("[Desktop Entry]\n") && d.contains("Exec=./meu-jogo\n") && d.contains("Icon=./meu-jogo.png\n") && d.contains("Name[en]="), "{d}");
    }
}
