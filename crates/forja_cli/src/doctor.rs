//! Diagnostico do ambiente: o que falta no computador para gerar cada app, e como resolver.
//! So le: nao instala nada e nao liga servicos (adb, emulador).
use crate::mobile::{self, Target};
use serde_json::{Value, json};
use std::{path::Path, process::Command};

const ANDROID: &str = "android";
const IOS: &str = "ios_simulator";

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

fn name(t: Target) -> &'static str { match t { Target::Android | Target::AndroidRelease => ANDROID, Target::IosSimulator => IOS } }

/// Roda uma ferramenta na pasta da engine (vale o rust-toolchain.toml dela) sem deixar o rustup instalar nada.
fn run(cmd: &str, args: &[&str]) -> Result<String, String> {
    let path = std::env::var("PATH").unwrap_or_default();
    let cargo = Path::new(&std::env::var_os("HOME").unwrap_or_default()).join(".cargo/bin");
    let o = Command::new(cmd).args(args).current_dir(mobile::engine_dir())
        .env("PATH", format!("{}:{path}", cargo.display())).env("RUSTUP_AUTO_INSTALL", "0")
        .output().map_err(|e| format!("{cmd}: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    let line = text.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("").to_string();
    if o.status.success() { Ok(line) } else { Err(if line.is_empty() { format!("{cmd} falhou") } else { line }) }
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
        Ok(dir) if Path::new(&dir).is_dir() => (true, format!("{t} instalado")),
        Ok(_) => (false, format!("{t} nao instalado")),
        Err(e) => (false, e),
    };
    let target = if t.contains("android") { ANDROID } else { IOS };
    Check { id: if target == ANDROID { "rust_android" } else { "rust_ios_sim" }, label: "Alvo do Rust", target, required: true, ok, detail,
        fix: format!("Na pasta da engine: rustup target add {t}") }
}

fn android() -> Vec<Check> {
    let sdk = mobile::android_sdk();
    let mut v = vec![rust_target("aarch64-linux-android")];
    let r = run("cargo", &["ndk", "--version"]);
    v.push(Check { id: "cargo_ndk", label: "cargo-ndk", target: ANDROID, required: true, ok: r.is_ok(), detail: r.unwrap_or_else(|e| e),
        fix: "cargo install cargo-ndk".into() });
    let has_sdk = sdk.join("platforms").is_dir() || sdk.join("platform-tools").is_dir();
    v.push(Check { id: "android_sdk", label: "Android SDK", target: ANDROID, required: true, ok: has_sdk,
        detail: if has_sdk { sdk.display().to_string() } else { format!("nada em {}", sdk.display()) },
        fix: "Instale o Android Studio e o Android SDK pelo SDK Manager, ou defina ANDROID_HOME".into() });
    let gradle = std::fs::read_to_string(mobile::engine_dir().join("templates/android/app/build.gradle")).unwrap_or_default();
    if let Some(n) = compile_sdk(&gradle) {
        let ok = sdk.join(format!("platforms/android-{n}")).is_dir();
        v.push(Check { id: "android_platform", label: "Plataforma Android", target: ANDROID, required: false, ok,
            detail: format!("android-{n} {}", if ok { "instalada" } else { "nao instalada; o Gradle tenta baixar sozinho" }),
            fix: format!("Android Studio > SDK Manager > SDK Platforms > Android API {n}") });
    }
    let ndk = mobile::android_ndk(&sdk);
    v.push(Check { id: "android_ndk", label: "Android NDK", target: ANDROID, required: true, ok: ndk.is_some(),
        detail: ndk.map(|p| p.display().to_string()).unwrap_or_else(|| "nenhum NDK encontrado".into()),
        fix: "Android Studio > SDK Manager > SDK Tools > NDK (Side by side)".into() });
    let java = mobile::java_home().join("bin/java");
    let (ok, detail) = match run(&java.to_string_lossy(), &["-version"]) {
        Ok(l) => match java_major(&l) { Some(m) if m >= 17 => (true, l), Some(m) => (false, format!("Java {m}; precisa do 17 ou mais novo")), None => (false, l) },
        Err(_) => (false, format!("Java nao encontrado em {}", java.display())),
    };
    v.push(Check { id: "java", label: "Java (JDK 17+)", target: ANDROID, required: true, ok, detail,
        fix: "Instale o Android Studio (ja traz o Java) ou defina JAVA_HOME com um JDK 17+".into() });
    let adb = sdk.join("platform-tools/adb");
    v.push(Check { id: "adb", label: "adb (instalar no aparelho)", target: ANDROID, required: false, ok: adb.is_file(), detail: adb.display().to_string(),
        fix: "Android Studio > SDK Manager > SDK Tools > Android SDK Platform-Tools".into() });
    let avds = run(&sdk.join("emulator/emulator").to_string_lossy(), &["-list-avds"]);
    let n = avds.as_ref().map(|l| !l.is_empty()).unwrap_or(false);
    v.push(Check { id: "android_emulator", label: "Emulador Android", target: ANDROID, required: false, ok: n,
        detail: avds.ok().filter(|l| !l.is_empty()).map(|l| format!("aparelho virtual: {l}")).unwrap_or_else(|| "nenhum aparelho virtual".into()),
        fix: "Android Studio > Device Manager > criar um aparelho virtual".into() });
    v
}

fn ios() -> Vec<Check> {
    if !cfg!(target_os = "macos") {
        return vec![Check { id: "macos", label: "macOS", target: IOS, required: true, ok: false, detail: "o app de iOS so pode ser gerado num Mac".into(), fix: "Use um Mac com Xcode".into() }];
    }
    let mut v = Vec::new();
    let x = run("xcode-select", &["-p"]);
    let ok = x.as_ref().is_ok_and(|p| p.contains(".app/"));
    v.push(Check { id: "xcode", label: "Xcode", target: IOS, required: true, ok,
        detail: match x { Ok(p) if ok => p, Ok(p) => format!("so as Command Line Tools ({p})"), Err(e) => e },
        fix: "Instale o Xcode pela App Store e rode: sudo xcode-select -s /Applications/Xcode.app".into() });
    let s = run("xcrun", &["--sdk", "iphonesimulator", "--show-sdk-version"]);
    v.push(Check { id: "ios_sim_sdk", label: "SDK do simulador iOS", target: IOS, required: true, ok: s.is_ok(),
        detail: s.map(|n| format!("iOS {n}")).unwrap_or_else(|e| e), fix: "Abra o Xcode > Settings > Components e instale a plataforma iOS".into() });
    v.push(rust_target("aarch64-apple-ios-sim"));
    let booted = Command::new("xcrun").args(["simctl", "list", "devices", "booted"]).output()
        .map(|o| String::from_utf8_lossy(&o.stdout).matches("(Booted)").count()).unwrap_or(0);
    v.push(Check { id: "ios_simulator", label: "Simulador aberto", target: IOS, required: false, ok: booted > 0,
        detail: format!("{booted} simulador(es) ligado(s)"), fix: "Abra o app Simulator (Xcode > Open Developer Tool > Simulator)".into() });
    v
}

/// Lista de checagem. Com um alvo, so os itens dele; `ok` diz se esse alvo ja pode ser gerado.
pub fn report(only: Option<Target>) -> Value {
    let want = |t: &str| only.is_none_or(|o| name(o) == t);
    let mut all = Vec::new();
    if want(ANDROID) { all.extend(android()); }
    if want(IOS) { all.extend(ios()); }
    let rust = run("cargo", &["--version"]);
    all.insert(0, Check { id: "rust", label: "Rust (cargo)", target: "all", required: true, ok: rust.is_ok(), detail: rust.unwrap_or_else(|e| e),
        fix: "Instale o Rust (https://rustup.rs) e, na pasta da engine, rode: rustup show".into() });
    let ready = |t: &str| all.iter().filter(|c| c.required && (c.target == t || c.target == "all")).all(|c| c.ok);
    let mut targets = serde_json::Map::new();
    for t in [ANDROID, IOS].into_iter().filter(|t| want(t)) { targets.insert(t.into(), ready(t).into()); }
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
    fn compile_sdk_from_template() {
        assert_eq!(compile_sdk("android {\n    namespace 'x'\n    compileSdk 36\n}"), Some(36));
        assert_eq!(compile_sdk("compileSdk = 35"), Some(35));
        assert_eq!(compile_sdk("minSdk 26"), None);
        let t = std::fs::read_to_string(mobile::engine_dir().join("templates/android/app/build.gradle")).unwrap();
        assert!(compile_sdk(&t).is_some(), "o template precisa declarar compileSdk");
    }
}
