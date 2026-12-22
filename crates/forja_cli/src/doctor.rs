//! Diagnostico do ambiente: o que falta no computador para gerar cada app, e como resolver.
//! So le: nao instala nada e nao liga servicos (adb, emulador).
use crate::mobile::{self, Target};
use serde_json::{Value, json};
use std::{path::Path, process::Command};

const ANDROID: &str = "android";
const IOS: &str = "ios_simulator";
const IOS_STORE: &str = "ios_release";
const MAC: &str = "mac";
const WINDOWS: &str = "windows";
const LINUX: &str = "linux";
const WEB: &str = "web";

struct Check {
    id: &'static str,
    label: &'static str,
    target: &'static str,
    /// Sem isto o build falha. Os opcionais so ajudam a testar.
    required: bool,
    ok: bool,
    detail: String,
    fix: String,
}

fn name(t: Target) -> &'static str {
    match t { Target::Android | Target::AndroidRelease => ANDROID, Target::IosSimulator => IOS, Target::IosRelease => IOS_STORE, Target::Mac => MAC, Target::Windows => WINDOWS, Target::Linux => LINUX, Target::Web => WEB }
}

/// Roda uma ferramenta na pasta da engine (vale o rust-toolchain.toml dela) sem deixar o rustup instalar nada.
fn run(cmd: &str, args: &[&str]) -> Result<String, String> {
    let path = std::env::var("PATH").unwrap_or_default();
    let cargo = Path::new(&std::env::var_os("HOME").unwrap_or_default()).join(".cargo/bin");
    let o = Command::new(cmd).args(args).current_dir(mobile::engine_dir())
        .env("PATH", format!("{}:{path}", cargo.display())).env("RUSTUP_AUTO_INSTALL", "0")
        .output().map_err(|e| format!("{cmd}: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    let line = text.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("").to_string();
    if o.status.success() { Ok(line) } else { Err(if line.is_empty() { format!("{cmd} failed") } else { line }) }
}

/// Versao principal do Java a partir de `java -version`: "25.0.4" da 25, "1.8.0_x" da 8.
pub fn java_major(s: &str) -> Option<u32> {
    let v = s.split('"').nth(1)?;
    let mut n = v.split(['.', '_', '-', '+']).map(|p| p.parse::<u32>().ok());
    match n.next()?? { 1 => n.next()?, m => Some(m) }
}

/// compileSdk do template Android, para conferir se a plataforma esta instalada.
pub fn compile_sdk(gradle: &str) -> Option<u32> {
    gradle.lines().find_map(|l| l.trim().strip_prefix("compileSdk")?.trim().trim_start_matches('=').trim().parse().ok())
}

fn rust_target(t: &str) -> Check {
    let (ok, detail) = match run("rustc", &["--print", "target-libdir", "--target", t]) {
        Ok(dir) if Path::new(&dir).is_dir() => (true, format!("{t} installed")),
        Ok(_) => (false, format!("{t} not installed")),
        Err(e) => (false, e),
    };
    let (id, target) = match t {
        _ if t.contains("android") => ("rust_android", ANDROID),
        _ if t.contains("windows") => ("rust_windows", WINDOWS),
        _ if t.contains("linux") => ("rust_linux", LINUX),
        _ if t.starts_with("wasm32") => ("rust_web", WEB),
        _ if t.ends_with("apple-darwin") => ("rust_mac_other", MAC),
        "aarch64-apple-ios" => ("rust_ios", IOS_STORE),
        _ => ("rust_ios_sim", IOS),
    };
    Check { id, label: "Rust target", target, required: true, ok, detail, fix: format!("In the engine folder: rustup target add {t}") }
}
fn tool(id: &'static str, label: &'static str, target: &'static str, required: bool, r: Result<String, String>, fix: String) -> Check {
    Check { id, label, target, required, ok: r.is_ok(), detail: r.unwrap_or_else(|e| e), fix }
}

/// Mac: so o que vem no proprio Mac. O alvo do outro processador e opcional (app universal, tambem para Intel).
fn mac() -> Vec<Check> {
    if !cfg!(target_os = "macos") {
        return vec![Check { id: "macos", label: "macOS", target: MAC, required: true, ok: false, detail: "the Mac app can only be built on a Mac".into(), fix: "Use a Mac".into() }];
    }
    let cs = Path::new("/usr/bin/codesign").is_file();
    let mut other = rust_target(crate::desktop::MAC_OTHER);
    other.required = false;
    other.label = "Rust target for the other Mac processor (optional: one app for Apple Silicon and Intel)";
    vec![Check { id: "codesign", label: "codesign", target: MAC, required: true, ok: cs, detail: if cs { "/usr/bin/codesign".into() } else { "not found".into() },
        fix: "Install the Xcode Command Line Tools: xcode-select --install".into() }, other]
}
/// Windows e Linux de outro sistema: alvo do Rust, cargo-zigbuild e zig (o linker). Linux tambem pede o pkg-config e
/// as bibliotecas do som (libasound) do Debian numa pasta (desktop::linux_sysroot).
fn desktop(t: Target) -> Vec<Check> {
    let g = name(t);
    let mut v = vec![rust_target(crate::desktop::rust_target(t))];
    if crate::desktop::use_mingw(t) {
        v.push(tool("mingw", "mingw-w64 (linker)", g, true, run(crate::desktop::MINGW, &["--version"]), "brew install mingw-w64".into()));
        v.push(tool("zig", "zig (optional: icon in the .exe)", g, false, run("zig", &["version"]), "brew install zig".into()));
    } else if crate::desktop::cross(t) {
        v.push(tool("cargo_zigbuild", "cargo-zigbuild", g, true, run("cargo", &["zigbuild", "--version"]), "cargo install cargo-zigbuild".into()));
        v.push(tool("zig", "zig (linker)", g, true, run("zig", &["version"]), "brew install zig".into()));
    }
    if t == Target::Linux {
        v.push(tool("pkg_config", "pkg-config", g, true, run("pkg-config", &["--version"]), "brew install pkgconf (on Linux: sudo apt install pkg-config)".into()));
        if crate::desktop::cross(t) {
            let s = crate::desktop::linux_sysroot();
            let pc = s.join("usr/lib/x86_64-linux-gnu/pkgconfig/alsa.pc");
            v.push(Check { id: "linux_sysroot", label: "Linux sound library (libasound2-dev)", target: g, required: true, ok: pc.is_file(),
                detail: if pc.is_file() { s.display().to_string() } else { format!("{} not found", pc.display()) },
                fix: format!("Unpack the Debian packages libasound2-dev and libasound2 (amd64) into {} (docs/BUILD_PIPELINE.md, section 13)", s.display()) });
        } else {
            v.push(tool("alsa_dev", "Sound library (libasound2-dev)", g, true, run("pkg-config", &["--modversion", "alsa"]), "sudo apt install libasound2-dev".into()));
        }
    }
    v
}
/// Web: alvo wasm32, a ferramenta wasm-bindgen na mesma versao do Cargo.lock e, opcional, o wasm-opt.
fn web() -> Vec<Check> {
    let want = crate::desktop::wasm_bindgen_version().unwrap_or_default();
    let have = run("wasm-bindgen", &["--version"]);
    let ok = have.as_ref().is_ok_and(|l| l.split_whitespace().nth(1) == Some(want.as_str()));
    vec![rust_target(crate::desktop::rust_target(Target::Web)),
        Check { id: "wasm_bindgen", label: "wasm-bindgen", target: WEB, required: true, ok,
            detail: match have { Ok(l) if ok => l, Ok(l) => format!("{l}; the engine needs {want}"), Err(e) => e },
            fix: format!("cargo install wasm-bindgen-cli --version {want}") },
        tool("wasm_opt", "wasm-opt (optional: smaller download)", WEB, false, run("wasm-opt", &["--version"]), "brew install binaryen".into())]
}

fn android() -> Vec<Check> {
    let sdk = mobile::android_sdk();
    let mut v = vec![rust_target("aarch64-linux-android")];
    let r = run("cargo", &["ndk", "--version"]);
    v.push(Check { id: "cargo_ndk", label: "cargo-ndk", target: ANDROID, required: true, ok: r.is_ok(), detail: r.unwrap_or_else(|e| e),
        fix: "cargo install cargo-ndk".into() });
    let has_sdk = sdk.join("platforms").is_dir() || sdk.join("platform-tools").is_dir();
    v.push(Check { id: "android_sdk", label: "Android SDK", target: ANDROID, required: true, ok: has_sdk,
        detail: if has_sdk { sdk.display().to_string() } else { format!("nothing in {}", sdk.display()) },
        fix: "Install Android Studio and the Android SDK from the SDK Manager, or set ANDROID_HOME".into() });
    let gradle = std::fs::read_to_string(mobile::engine_dir().join("templates/android/app/build.gradle")).unwrap_or_default();
    if let Some(n) = compile_sdk(&gradle) {
        let ok = sdk.join(format!("platforms/android-{n}")).is_dir();
        v.push(Check { id: "android_platform", label: "Android platform", target: ANDROID, required: false, ok,
            detail: format!("android-{n} {}", if ok { "installed" } else { "not installed; Gradle tries to download it on its own" }),
            fix: format!("Android Studio > SDK Manager > SDK Platforms > Android API {n}") });
    }
    let ndk = mobile::android_ndk(&sdk);
    v.push(Check { id: "android_ndk", label: "Android NDK", target: ANDROID, required: true, ok: ndk.is_some(),
        detail: ndk.map(|p| p.display().to_string()).unwrap_or_else(|| "no NDK found".into()),
        fix: "Android Studio > SDK Manager > SDK Tools > NDK (Side by side)".into() });
    let java = mobile::java_home().join("bin/java");
    let (ok, detail) = match run(&java.to_string_lossy(), &["-version"]) {
        Ok(l) => match java_major(&l) { Some(m) if m >= 17 => (true, l), Some(m) => (false, format!("Java {m}; needs 17 or newer")), None => (false, l) },
        Err(_) => (false, format!("Java not found in {}", java.display())),
    };
    v.push(Check { id: "java", label: "Java (JDK 17+)", target: ANDROID, required: true, ok, detail,
        fix: "Install Android Studio (it comes with Java) or set JAVA_HOME to a JDK 17+".into() });
    let adb = sdk.join("platform-tools/adb");
    v.push(Check { id: "adb", label: "adb (install on a device)", target: ANDROID, required: false, ok: adb.is_file(), detail: adb.display().to_string(),
        fix: "Android Studio > SDK Manager > SDK Tools > Android SDK Platform-Tools".into() });
    let avds = run(&sdk.join("emulator/emulator").to_string_lossy(), &["-list-avds"]);
    let n = avds.as_ref().map(|l| !l.is_empty()).unwrap_or(false);
    v.push(Check { id: "android_emulator", label: "Android emulator", target: ANDROID, required: false, ok: n,
        detail: avds.ok().filter(|l| !l.is_empty()).map(|l| format!("virtual device: {l}")).unwrap_or_else(|| "no virtual device".into()),
        fix: "Android Studio > Device Manager > create a virtual device".into() });
    v
}

/// Swift 6.3, of the package with the phone services (templates/ios/Package.swift), came in this Xcode.
const XCODE: (u32, u32) = (26, 4);
/// "Xcode 26.4.1" is (26, 4).
pub fn xcode_version(s: &str) -> Option<(u32, u32)> {
    let mut n = s.trim().strip_prefix("Xcode ")?.split_whitespace().next()?.split('.').map(|x| x.parse().ok());
    Some((n.next()??, n.next().flatten().unwrap_or(0)))
}
fn xcode(target: &'static str) -> Check {
    let x = run("xcode-select", &["-p"]);
    let app = x.as_ref().is_ok_and(|p| p.contains(".app/"));
    let version = run("xcodebuild", &["-version"]).ok().filter(|_| app);
    let old = version.as_deref().and_then(xcode_version).filter(|v| *v < XCODE);
    Check { id: "xcode", label: "Xcode", target, required: true, ok: app && old.is_none(),
        detail: match (x, old) {
            (Ok(_), Some((a, b))) => format!("Xcode {a}.{b}; needs {}.{} or newer", XCODE.0, XCODE.1),
            (Ok(p), None) if app => version.map_or(p.clone(), |v| format!("{v} ({p})")),
            (Ok(p), None) => format!("only the Command Line Tools ({p})"),
            (Err(e), _) => e,
        },
        fix: "Install Xcode from the App Store and run: sudo xcode-select -s /Applications/Xcode.app".into() }
}
fn ios() -> Vec<Check> {
    if !cfg!(target_os = "macos") {
        return vec![Check { id: "macos", label: "macOS", target: IOS, required: true, ok: false, detail: "the iOS app can only be built on a Mac".into(), fix: "Use a Mac with Xcode".into() }];
    }
    let mut v = vec![xcode(IOS)];
    let s = run("xcrun", &["--sdk", "iphonesimulator", "--show-sdk-version"]);
    v.push(Check { id: "ios_sim_sdk", label: "iOS simulator SDK", target: IOS, required: true, ok: s.is_ok(),
        detail: s.map(|n| format!("iOS {n}")).unwrap_or_else(|e| e), fix: "Open Xcode > Settings > Components and install the iOS platform".into() });
    v.push(rust_target("aarch64-apple-ios-sim"));
    let booted = Command::new("xcrun").args(["simctl", "list", "devices", "booted"]).output()
        .map(|o| String::from_utf8_lossy(&o.stdout).matches("(Booted)").count()).unwrap_or(0);
    v.push(Check { id: "ios_simulator", label: "Simulator open", target: IOS, required: false, ok: booted > 0,
        detail: format!("{booted} simulator(s) running"), fix: "Open the Simulator app (Xcode > Open Developer Tool > Simulator)".into() });
    v
}

/// .ipa da App Store: Xcode (actool e codesign), o SDK do iPhone e o alvo do Rust do aparelho. O certificado e o
/// perfil vem da loja (crate::store::signing) e o build confere antes de compilar.
fn ios_store() -> Vec<Check> {
    if !cfg!(target_os = "macos") {
        return vec![Check { id: "macos", label: "macOS", target: IOS_STORE, required: true, ok: false, detail: "the iOS app can only be built on a Mac".into(), fix: "Use a Mac with Xcode".into() }];
    }
    let s = run("xcrun", &["--sdk", "iphoneos", "--show-sdk-version"]);
    vec![
        xcode(IOS_STORE),
        Check { id: "ios_sdk", label: "iOS SDK", target: IOS_STORE, required: true, ok: s.is_ok(),
            detail: s.map(|n| format!("iOS {n}")).unwrap_or_else(|e| e), fix: "Open Xcode > Settings > Components and install the iOS platform".into() },
        rust_target("aarch64-apple-ios"),
    ]
}

/// Lista de checagem. Com um alvo, so os itens dele; `ok` diz se esse alvo ja pode ser gerado. Sem alvo: Android,
/// iPhone e Mac (os do painel Build). Windows, Linux e Web so quando pedidos.
pub fn report(only: Option<Target>) -> Value {
    let groups: Vec<&str> = match only { Some(t) => vec![name(t)], None => vec![ANDROID, IOS, MAC] };
    let want = |t: &str| groups.contains(&t);
    let mut all = Vec::new();
    if want(ANDROID) { all.extend(android()); }
    if want(IOS) { all.extend(ios()); }
    if want(IOS_STORE) { all.extend(ios_store()); }
    if want(MAC) { all.extend(mac()); }
    if let Some(t) = only.filter(|t| matches!(t, Target::Windows | Target::Linux)) { all.extend(desktop(t)); }
    if want(WEB) { all.extend(web()); }
    let rust = run("cargo", &["--version"]);
    all.insert(0, Check { id: "rust", label: "Rust (cargo)", target: "all", required: true, ok: rust.is_ok(), detail: rust.unwrap_or_else(|e| e),
        fix: "Install Rust (https://rustup.rs) and, in the engine folder, run: rustup show".into() });
    let ready = |t: &str| all.iter().filter(|c| c.required && (c.target == t || c.target == "all")).all(|c| c.ok);
    let mut targets = serde_json::Map::new();
    for t in groups { targets.insert(t.into(), ready(t).into()); }
    let missing: Vec<Value> = all.iter().filter(|c| c.required && !c.ok).map(|c| json!({"id": c.id, "label": c.label, "detail": c.detail, "fix": c.fix})).collect();
    let checks: Vec<Value> = all.iter().map(|c| json!({"id": c.id, "label": c.label, "target": c.target, "required": c.required, "ok": c.ok, "detail": c.detail, "fix": c.fix})).collect();
    json!({"ok": targets.values().all(|v| v == true), "ready": targets, "missing": missing, "checks": checks})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_versions() {
        assert_eq!(java_major(r#"openjdk version "25.0.4" 2026-07-21"#), Some(25));
        assert_eq!(java_major(r#"openjdk version "17" 2021-09-14"#), Some(17));
        assert_eq!(java_major(r#"java version "1.8.0_402""#), Some(8));
        assert_eq!(java_major("sem versao"), None);
    }

    #[test]
    fn xcode_versions() {
        assert_eq!((xcode_version("Xcode 27.3"), xcode_version("Xcode 26.4.1"), xcode_version("Xcode 26")), (Some((27, 3)), Some((26, 4)), Some((26, 0))));
        assert_eq!(xcode_version("xcode-select: error: tool 'xcodebuild' requires Xcode"), None);
        assert!((26, 3) < XCODE && (26, 10) > XCODE);
    }

    #[test]
    fn compile_sdk_from_template() {
        assert_eq!(compile_sdk("android {\n    namespace 'x'\n    compileSdk 36\n}"), Some(36));
        assert_eq!(compile_sdk("compileSdk = 35"), Some(35));
        assert_eq!(compile_sdk("minSdk 26"), None);
        let t = std::fs::read_to_string(mobile::engine_dir().join("templates/android/app/build.gradle")).unwrap();
        assert!(compile_sdk(&t).is_some(), "o template precisa declarar compileSdk");
    }
}
