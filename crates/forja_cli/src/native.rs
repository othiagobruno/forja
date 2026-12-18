//! Transforma os ajustes nativos do `forja.json` (forja_core::native) nos arquivos do app: manifesto,
//! recursos e Gradle do Android, Info.plist e nomes por idioma do iPhone. Funcoes puras sobre texto,
//! com testes que conferem o que sai, sem compilar o app.
use forja_core::{Orientation, Project, native::{USAGE, Device}};
use serde_json::Value;
use std::{fs, path::Path};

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

/// AndroidManifest.xml completo.
/// `share`: FileProvider para share() com imagem; `alarm`: receptor das notificacoes locais (notify).
pub fn android_manifest(p: &Project, has_icons: bool, share: bool, alarm: bool) -> String {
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
    for (k, v) in &a.meta_data { out += &format!("        <meta-data android:name=\"{}\" android:value=\"{}\" />\n", attr(k), attr(v)); }
    let orient = match p.orientation { Orientation::Portrait => "portrait", Orientation::Landscape => "sensorLandscape" };
    out += &format!("        <activity android:name=\"com.forja.player.MainActivity\" android:exported=\"true\" android:screenOrientation=\"{orient}\"\n            android:configChanges=\"layoutDirection|locale|orientation|keyboardHidden|screenSize|smallestScreenSize|density|keyboard|navigation|screenLayout|uiMode\">\n            <meta-data android:name=\"android.app.lib_name\" android:value=\"forja_player\" />\n            <intent-filter>\n                <action android:name=\"android.intent.action.MAIN\" />\n                <category android:name=\"android.intent.category.LAUNCHER\" />\n            </intent-filter>\n");
    for l in &a.deep_links {
        let verify = if l.auto_verify { " android:autoVerify=\"true\"" } else { "" };
        let mut data = format!("android:scheme=\"{}\"", attr(&l.scheme));
        if let Some(h) = &l.host { data += &format!(" android:host=\"{}\"", attr(h)); }
        if let Some(pp) = &l.path_prefix { data += &format!(" android:pathPrefix=\"{}\"", attr(pp)); }
        out += &format!("            <intent-filter{verify}>\n                <action android:name=\"android.intent.action.VIEW\" />\n                <category android:name=\"android.intent.category.DEFAULT\" />\n                <category android:name=\"android.intent.category.BROWSABLE\" />\n                <data {data} />\n            </intent-filter>\n");
    }
    out += "        </activity>\n";
    if share {
        out += "        <provider android:name=\"androidx.core.content.FileProvider\" android:authorities=\"${applicationId}.forja.files\"\n            android:exported=\"false\" android:grantUriPermissions=\"true\">\n            <meta-data android:name=\"android.support.FILE_PROVIDER_PATHS\" android:resource=\"@xml/forja_files\" />\n        </provider>\n";
    }
    if alarm { out += "        <receiver android:name=\"com.forja.player.ForjaAlarm\" android:exported=\"false\" />\n"; }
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
pub fn android_gradle(template: &str, p: &Project, code: u32) -> String {
    let a = &p.android;
    let abis = a.abis.iter().map(|x| format!("'{}'", x.android())).collect::<Vec<_>>().join(", ");
    let mut deps = a.dependencies.iter().map(|d| format!("    implementation '{d}'\n")).collect::<String>();
    // Pacotes que chegam depois da instalacao: a biblioteca da Play que pede e acha eles. So neste jogo gerado,
    // nunca na engine (excecao de SDKs das plataformas, LICENSE-EXCEPTION; docs/BUILD_PIPELINE.md §7.6).
    if later_packs(p) { deps += &format!("    implementation '{}'\n", forja_core::native::PLAY_ASSET_LIB); }
    template.replace("__ID__", &p.bundle_id).replace("__VERSION_CODE__", &code.to_string()).replace("__VERSION__", &p.version)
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
/// `platform` e iPhoneSimulator ou iPhoneOS; `splash_image` e o nome do PNG solto no app.
pub fn ios_plist(p: &Project, code: u32, icons: &str, platform: &str, splash_image: Option<&str>) -> String {
    let i = &p.ios;
    let name = attr(&p.name);
    let o = match p.orientation { Orientation::Portrait => "<string>UIInterfaceOrientationPortrait</string>", Orientation::Landscape => "<string>UIInterfaceOrientationLandscapeLeft</string><string>UIInterfaceOrientationLandscapeRight</string>" };
    let family: String = i.devices.iter().map(|d| match d { Device::Iphone => "<integer>1</integer>", Device::Ipad => "<integer>2</integer>" }).collect();
    let launch = match splash_image { Some(n) => format!("<dict><key>UIImageName</key><string>{}</string><key>UIImageRespectsSafeAreaInsets</key><true/></dict>", attr(n)), None => "<dict/>".into() };
    let mut extra = String::new();
    for (k, v) in &i.usage { if let Some((_, key)) = USAGE.iter().find(|(u, _)| u == k) { extra += &format!("<key>{key}</key><string>{}</string>\n", attr(v)); } }
    if !i.url_schemes.is_empty() {
        let s: String = i.url_schemes.iter().map(|x| format!("<string>{}</string>", attr(x))).collect();
        extra += &format!("<key>CFBundleURLTypes</key><array><dict><key>CFBundleURLName</key><string>{}</string><key>CFBundleURLSchemes</key><array>{s}</array></dict></array>\n", attr(&p.bundle_id));
    }
    if !i.background_modes.is_empty() { extra += &format!("<key>UIBackgroundModes</key><array>{}</array>\n", i.background_modes.iter().map(|m| format!("<string>{}</string>", attr(m))).collect::<String>()); }
    if !p.names.is_empty() {
        let mut langs: Vec<&str> = std::iter::once(p.main_language.as_str()).chain(p.names.keys().map(String::as_str)).collect();
        langs.dedup();
        extra += &format!("<key>CFBundleLocalizations</key><array>{}</array>\n", langs.iter().map(|l| format!("<string>{l}</string>")).collect::<String>());
    }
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

/// Nome do app por idioma no iPhone: <idioma>.lproj/InfoPlist.strings.
pub fn ios_localized(app: &Path, p: &Project) -> Result<(), String> {
    for e in fs::read_dir(app).map_err(|e| e.to_string())?.flatten() {
        if e.file_name().to_string_lossy().ends_with(".lproj") { let _ = fs::remove_dir_all(e.path()); }
    }
    for (lang, n) in &p.names {
        let d = app.join(format!("{lang}.lproj"));
        fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        let q = n.replace('\\', "\\\\").replace('"', "\\\"");
        fs::write(d.join("InfoPlist.strings"), format!("\"CFBundleDisplayName\" = \"{q}\";\n\"CFBundleName\" = \"{q}\";\n")).map_err(|e| e.to_string())?;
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
        assert!(!android_gradle(t, &p, 1).contains("assetPacks"), "sem pacote, nada");
        p.android.asset_packs = vec![AssetPack { name: "cenario_2".into(), folders: vec!["models/cidade".into()], mode: PackMode::InstallTime },
            AssetPack { name: "musicas".into(), folders: vec!["sounds/musicas".into()], mode: PackMode::InstallTime }];
        assert!(android_gradle(t, &p, 1).contains("    assetPacks = [\":cenario_2\", \":musicas\"]\n"));
        let m = asset_pack_gradle(&p.android.asset_packs[0]);
        assert!(m.contains("id 'com.android.asset-pack'") && m.contains("packName = \"cenario_2\"") && m.contains("Type = \"install-time\"") && !m.contains("__"), "{m}");
        assert!(!android_gradle(t, &p, 1).contains("asset-delivery"), "so pacotes de instalacao: sem a biblioteca da Play");
        p.android.asset_packs[1].mode = PackMode::OnDemand;
        let g = android_gradle(t, &p, 1);
        assert_eq!(g.matches("implementation 'com.google.android.play:asset-delivery:2.3.0'").count(), 1, "{g}");
        assert!(asset_pack_gradle(&p.android.asset_packs[1]).contains("Type = \"on-demand\""));
    }
    #[test]
    fn manifesto_com_tudo_e_escapado() {
        let m = android_manifest(&jogo(), true, false, false);
        assert_eq!(m.matches("android.permission.VIBRATE").count(), 1, "permissao repetida sai uma vez");
        for x in ["com.google.android.gms.permission.AD_ID", "android.hardware.camera\" android:required=\"false\"", "ca-app-pub-3940256099942544~3347511713",
            "android:autoVerify=\"true\"", "android:host=\"meujogo.com\" android:pathPrefix=\"/convite\"", "@style/Theme.Forja", "android:allowBackup=\"false\"", "@mipmap/ic_launcher"] {
            assert!(m.contains(x), "faltou {x}\n{m}");
        }
        assert_eq!(m.matches("<intent-filter").count(), 2);
        xml_ok(&m);
        xml_ok(&android_manifest(&serde_json::from_value(json!({"name": "J", "bundle_id": "com.a.b", "start_scene": "main"})).unwrap(), false, false, false));
        let mut p = jogo();
        p.android.permissions.push("WRITE_EXTERNAL_STORAGE".into());
        let m = android_manifest(&p, true, true, true);
        xml_ok(&m);
        assert!(m.contains("WRITE_EXTERNAL_STORAGE\" android:maxSdkVersion=\"28\""), "{m}");
        assert!(m.contains("androidx.core.content.FileProvider") && m.contains("@xml/forja_files"), "{m}");
        assert!(m.contains("com.forja.player.ForjaAlarm"), "{m}");
    }

    #[test]
    fn gradle_e_recursos() {
        let p = jogo();
        let t = "minSdk __MIN_SDK__\ntargetSdk __TARGET_SDK__\nversionCode __VERSION_CODE__\nabiFilters __ABIS__\ndependencies {\n    implementation libs.x\n    __DEPENDENCIES__\n}\n";
        let g = android_gradle(t, &p, 1_002_003);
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

    #[test]
    fn info_plist_com_extras() {
        let p = jogo();
        let s = ios_plist(&p, 1_002_003, "", "iPhoneSimulator", Some("forja_splash.png"));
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
