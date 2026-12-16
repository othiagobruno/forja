//! Monta o app de iOS (simulador) e o APK de Android, com o projeto dentro.
use forja_core::{Orientation, Project, ops};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{fs, path::{Path, PathBuf}, process::Command};

#[derive(Deserialize, JsonSchema, Clone, Copy, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
#[value(rename_all = "snake_case")]
pub enum Target { IosSimulator, Android }

fn engine() -> PathBuf {
    std::env::var_os("FORJA_HOME").map(PathBuf::from).unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap().into())
}
/// Pasta de build do cargo: respeita CARGO_TARGET_DIR (target compartilhado do time).
fn target_dir() -> PathBuf { std::env::var_os("CARGO_TARGET_DIR").map(PathBuf::from).unwrap_or_else(|| engine().join("target")) }
fn home(p: &str) -> PathBuf { PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(p) }
fn exec(c: &mut Command, what: &str) -> Result<(), String> {
    let path = std::env::var("PATH").unwrap_or_default();
    let o = c.env("PATH", format!("{}:{path}", home(".cargo/bin").display())).output().map_err(|e| format!("{what}: {e}"))?;
    if o.status.success() { return Ok(()); }
    let t = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    let l: Vec<&str> = t.lines().collect();
    Err(format!("{what} falhou:\n{}", l[l.len().saturating_sub(40)..].join("\n")))
}
fn copy(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|e| e.to_string())?;
    for e in fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))?.flatten() {
        let n = e.file_name();
        if n.to_string_lossy().starts_with('.') { continue; }
        if e.path().is_dir() { copy(&e.path(), &to.join(n))?; } else { fs::copy(e.path(), to.join(n)).map_err(|e| e.to_string())?; }
    }
    Ok(())
}
/// So o que o jogo usa vai para o app: nada de pasta de build nem arquivos ocultos.
fn assets(root: &Path, to: &Path) -> Result<(), String> {
    let _ = fs::remove_dir_all(to);
    for d in ["scenes", "scripts", "models", "images", "sounds"] { if root.join(d).is_dir() { copy(&root.join(d), &to.join(d))?; } }
    fs::copy(root.join("forja.json"), to.join("forja.json")).map(|_| ()).map_err(|e| e.to_string())
}
fn xml(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "\\'") }

pub fn build(root: &Path, t: Target) -> Result<Value, String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let c = crate::api::check(&root)?;
    if c["ok"] != true { return Ok(json!({"ok": false, "stage": "validate", "issues": c["scenes"]})); }
    let p = ops::load_project(&root)?;
    // Falta de ferramenta vira lista com o conserto, e nao um erro do cargo ou do Gradle no meio do build.
    let env = crate::doctor::report(Some(t));
    if env["ok"] != true { return Ok(json!({"ok": false, "stage": "environment", "issues": env["missing"]})); }
    match t { Target::IosSimulator => ios(&root, &p), Target::Android => android(&root, &p) }
}

fn ios(root: &Path, p: &Project) -> Result<Value, String> {
    const T: &str = "aarch64-apple-ios-sim";
    exec(Command::new("cargo").args(["build", "--release", "--target", T, "-p", "forja_player", "--bin", "forja_player"]).current_dir(engine()), "compilar para iOS")?;
    let app = root.join(".forja/ios/Game.app");
    let _ = fs::remove_dir_all(&app);
    fs::create_dir_all(&app).map_err(|e| e.to_string())?;
    fs::copy(target_dir().join(T).join("release/forja_player"), app.join("Game")).map_err(|e| e.to_string())?;
    assets(root, &app.join("assets"))?;
    let o = match p.orientation { Orientation::Portrait => "<string>UIInterfaceOrientationPortrait</string>", Orientation::Landscape => "<string>UIInterfaceOrientationLandscapeLeft</string><string>UIInterfaceOrientationLandscapeRight</string>" };
    let name = xml(&p.name).replace("\\'", "'");
    fs::write(app.join("Info.plist"), format!(r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>Game</string>
<key>CFBundleIdentifier</key><string>{id}</string>
<key>CFBundleName</key><string>{name}</string>
<key>CFBundleDisplayName</key><string>{name}</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>{v}</string>
<key>CFBundleVersion</key><string>1</string>
<key>LSRequiresIPhoneOS</key><true/>
<key>MinimumOSVersion</key><string>15.0</string>
<key>CFBundleSupportedPlatforms</key><array><string>iPhoneSimulator</string></array>
<key>UIDeviceFamily</key><array><integer>1</integer><integer>2</integer></array>
<key>UILaunchScreen</key><dict/>
<key>UIApplicationSceneManifest</key><dict><key>UIApplicationSupportsMultipleScenes</key><false/>
<key>UISceneConfigurations</key><dict><key>UIWindowSceneSessionRoleApplication</key><array><dict>
<key>UISceneConfigurationName</key><string>Default</string><key>UISceneDelegateClassName</key><string>ForjaSceneDelegate</string>
</dict></array></dict></dict>
<key>UIRequiresFullScreen</key><true/>
<key>UIStatusBarHidden</key><true/>
<key>CADisableMinimumFrameDurationOnPhone</key><true/>
<key>UISupportedInterfaceOrientations</key><array>{o}</array>
</dict></plist>
"#, id = p.bundle_id, v = p.version)).map_err(|e| e.to_string())?;
    exec(Command::new("codesign").args(["--force", "--sign", "-"]).arg(&app), "assinar para o simulador")?;
    Ok(json!({"ok": true, "app": app, "bundle_id": p.bundle_id, "bytes": size(&app),
        "next": format!("xcrun simctl install booted '{}' && xcrun simctl launch booted {}", app.display(), p.bundle_id)}))
}

fn android(root: &Path, p: &Project) -> Result<Value, String> {
    let sdk = android_sdk();
    let ndk = android_ndk(&sdk).ok_or("NDK do Android nao encontrado. Rode: forja doctor android")?;
    let java = java_home();
    let g = root.join(".forja/android");
    let _ = fs::remove_dir_all(g.join("app/src"));
    copy(&engine().join("templates/android"), &g)?;
    let main = g.join("app/src/main");
    for f in [g.join("app/build.gradle"), main.join("AndroidManifest.xml"), main.join("res/values/strings.xml")] {
        let s = fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?;
        let s = s.replace("__ID__", &p.bundle_id).replace("__VERSION__", &p.version).replace("__NAME__", &xml(&p.name))
            .replace("__ORIENTATION__", match p.orientation { Orientation::Portrait => "portrait", Orientation::Landscape => "sensorLandscape" });
        fs::write(&f, s).map_err(|e| e.to_string())?;
    }
    assets(root, &main.join("assets"))?;
    exec(Command::new("cargo").args(["ndk", "-t", "arm64-v8a", "-P", "26", "-o"]).arg(main.join("jniLibs"))
        .args(["build", "--release", "-p", "forja_player", "--lib"]).env("ANDROID_NDK_HOME", &ndk).env("ANDROID_HOME", &sdk).current_dir(engine()), "compilar para Android")?;
    exec(Command::new("sh").arg("gradlew").args(["--no-daemon", "-q", "assembleDebug"]).env("JAVA_HOME", java).env("ANDROID_HOME", &sdk).current_dir(&g), "montar o APK")?;
    let apk = g.join("app/build/outputs/apk/debug/app-debug.apk");
    if !apk.is_file() { return Err("o Gradle terminou sem gerar o APK".into()); }
    Ok(json!({"ok": true, "apk": apk, "bundle_id": p.bundle_id, "bytes": size(&apk),
        "next": format!("adb install -r '{}' && adb shell monkey -p {} 1", apk.display(), p.bundle_id)}))
}
fn size(p: &Path) -> u64 {
    if p.is_file() { return p.metadata().map(|m| m.len()).unwrap_or(0); }
    fs::read_dir(p).into_iter().flatten().flatten().map(|e| size(&e.path())).sum()
}

// Onde ficam as ferramentas. O build e o diagnostico (doctor.rs) usam as mesmas regras.
pub(crate) fn engine_dir() -> PathBuf { engine() }
pub(crate) fn android_sdk() -> PathBuf {
    ["ANDROID_HOME", "ANDROID_SDK_ROOT"].iter().find_map(std::env::var_os).map(PathBuf::from).unwrap_or_else(|| home("Library/Android/sdk"))
}
pub(crate) fn java_home() -> PathBuf {
    std::env::var_os("JAVA_HOME").map(PathBuf::from).unwrap_or_else(|| "/Applications/Android Studio.app/Contents/jbr/Contents/Home".into())
}
/// ANDROID_NDK_HOME, ou o NDK mais novo do SDK.
pub(crate) fn android_ndk(sdk: &Path) -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("ANDROID_NDK_HOME").map(PathBuf::from).filter(|p| p.is_dir()) { return Some(p); }
    newest(fs::read_dir(sdk.join("ndk")).ok()?.flatten().map(|e| e.path()).filter(|p| p.is_dir()))
}
/// Compara versoes numero a numero: 28.2 vem depois de 9.0 (em ordem de texto, seria o contrario).
fn newest(dirs: impl Iterator<Item = PathBuf>) -> Option<PathBuf> {
    let key = |p: &PathBuf| p.file_name().unwrap_or_default().to_string_lossy().split('.').map(|n| n.parse::<u64>().unwrap_or(0)).collect::<Vec<_>>();
    dirs.max_by_key(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_ndk_by_version() {
        let dirs = ["9.0.1", "28.2.13676358", "27.0.12077973"].map(PathBuf::from);
        assert_eq!(newest(dirs.into_iter()), Some(PathBuf::from("28.2.13676358")));
        assert_eq!(newest(std::iter::empty()), None);
    }
}
