//! "Ver no celular" (docs/TEMPO_REAL.md): gera o app de teste, instala no emulador Android ou no
//! simulador de iPhone, liga o app ao editor aberto e abre o jogo. Dai em diante, o que muda no
//! editor (ou pela IA, ou no disco) chega ao celular ao vivo, sem gerar de novo.
//! Aparelho de verdade fica para depois (decisao do usuario): aqui so emulador e simulador.
use crate::mobile::{self, Target};
use forja_core::live::{Hub, net};
use serde_json::{Value, json};
use std::{fs, io::Write, net::{Ipv4Addr, SocketAddr, TcpStream}, path::{Path, PathBuf}, process::{Command, Stdio}, time::{Duration, Instant}};

/// Porta do editor aberto no projeto, se ele responde.
pub fn editor_port(root: &Path) -> Option<u16> {
    let v: Value = serde_json::from_str(&fs::read_to_string(root.join(net::FILE)).ok()?).ok()?;
    let port = u16::try_from(v["port"].as_u64()?).ok()?;
    TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, port)), Duration::from_millis(300)).ok()?;
    Some(port)
}

/// Eventos no mesmo formato do `forja build --stream`, e tudo tambem no .forja/build.log.
struct Out<'a> { on: &'a mut dyn FnMut(Value), log: Option<fs::File> }
impl Out<'_> {
    fn stage(&mut self, stage: &str, label: &str, progress: f64) {
        self.write(&format!("== {label}"));
        (self.on)(json!({"event": "stage", "stage": stage, "label": label, "progress": progress}));
    }
    fn line(&mut self, stage: &str, line: &str) {
        self.write(line);
        (self.on)(json!({"event": "log", "stage": stage, "line": line}));
    }
    fn write(&mut self, l: &str) { if let Some(f) = &mut self.log { let _ = writeln!(f, "{l}"); } }
    /// Roda um comando curto; a saida vai para o registro. Erro vira texto com o fim da saida.
    fn run(&mut self, stage: &str, what: &str, c: &mut Command) -> Result<String, String> {
        let o = c.stdin(Stdio::null()).output().map_err(|e| format!("{what}: nao deu para rodar ({e})"))?;
        let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        for l in text.lines().filter(|l| !l.trim().is_empty()) { self.line(stage, l); }
        if o.status.success() { Ok(text) } else { Err(format!("{what} falhou: {}", text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim())) }
    }
}

/// Gera, instala e abre. Resultado: {"ok", "device", "port", ...} ou {"ok": false, "stage", "error"|"issues"}.
pub fn run_with(root: &Path, t: Target, on: &mut dyn FnMut(Value)) -> Result<Value, String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    if t == Target::AndroidRelease {
        return Ok(json!({"ok": false, "stage": "validate", "error": "O pacote da loja nao abre no modo de desenvolvimento. Use o alvo android."}));
    }
    // Sem editor aberto o app abriria, mas nao receberia nada: avisa antes de gastar o build.
    let Some(port) = editor_port(&root) else {
        return Ok(json!({"ok": false, "stage": "live", "error": "Abra o projeto no editor (ou rode `forja live`) para o celular receber as mudancas ao vivo."}));
    };
    let v = mobile::build_with(&root, t, on)?;
    if v["ok"] != true { return Ok(v); }
    let log = fs::OpenOptions::new().append(true).open(root.join(".forja/build.log")).ok();
    let mut o = Out { on, log };
    let p = forja_core::ops::load_project(&root)?;
    let r = match t {
        Target::Android => android(&mut o, v["apk"].as_str().unwrap_or(""), &p.bundle_id, port),
        _ => ios(&mut o, v["app"].as_str().unwrap_or(""), &p.bundle_id, port),
    };
    match r {
        Ok(device) => {
            let warning = (t == Target::IosSimulator).then(show_simulator).flatten();
            if let Some(w) = warning { o.line("install", &format!("aviso: {w}")); }
            o.stage("done", "Abrindo o jogo no celular", 1.0);
            Ok(json!({"ok": true, "device": device, "port": port, "bundle_id": p.bundle_id, "log": root.join(".forja/build.log"),
                "next": "Mude algo no editor: a cena e os scripts mudam no celular na hora.", "warning": warning}))
        }
        Err(e) => { o.line("install", &e); Ok(json!({"ok": false, "stage": "install", "error": e, "log": root.join(".forja/build.log")})) }
    }
}

fn adb() -> PathBuf { mobile::android_sdk().join("platform-tools/adb") }

/// Aparelhos Android ligados ao adb, com o emulador primeiro.
fn android_devices() -> Vec<String> {
    let Ok(o) = Command::new(adb()).arg("devices").output() else { return vec![] };
    let mut d: Vec<String> = String::from_utf8_lossy(&o.stdout).lines().skip(1)
        .filter_map(|l| l.split_once('\t')).filter(|(_, s)| s.trim() == "device").map(|(id, _)| id.to_string()).collect();
    d.sort_by_key(|id| !id.starts_with("emulator-"));
    d
}

fn android(o: &mut Out, apk: &str, id: &str, port: u16) -> Result<String, String> {
    o.stage("install", "Procurando o emulador Android", 0.97);
    let serial = match android_devices().into_iter().next() {
        Some(s) => s,
        None => start_emulator(o)?,
    };
    o.stage("install", "Instalando no emulador", 0.98);
    let a = |args: &[&str]| { let mut c = Command::new(adb()); c.arg("-s").arg(&serial).args(args); c };
    o.run("install", "instalar o app", &mut a(&["install", "-r", apk]))?;
    // O app procura o editor em 127.0.0.1:47800 do aparelho; o adb leva essa porta ate o editor.
    o.run("install", "ligar o app ao editor", &mut a(&["reverse", &format!("tcp:{}", crate::device::ANDROID_PORT), &format!("tcp:{port}")]))?;
    let _ = o.run("install", "fechar a versao anterior", &mut a(&["shell", "am", "force-stop", id]));
    o.run("install", "abrir o jogo", &mut a(&["shell", "monkey", "-p", id, "-c", "android.intent.category.LAUNCHER", "1"]))?;
    Ok(serial)
}

/// Mesma porta do forja_player::dev (o player nao e dependencia da CLI).
pub const ANDROID_PORT: u16 = 47800;

/// Liga o primeiro emulador criado no Android Studio e espera ele terminar de iniciar.
fn start_emulator(o: &mut Out) -> Result<String, String> {
    let emu = mobile::android_sdk().join("emulator/emulator");
    let list = Command::new(&emu).arg("-list-avds").output().map_err(|_| "Nenhum emulador Android ligado e o emulador do SDK nao foi encontrado. Rode: forja doctor android".to_string())?;
    let avd = String::from_utf8_lossy(&list.stdout).lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with("INFO")).map(String::from)
        .ok_or("Nenhum emulador criado. No Android Studio: Device Manager > Create Virtual Device.")?;
    o.stage("install", &format!("Ligando o emulador {avd} (pode levar um minuto)"), 0.97);
    Command::new(&emu).args(["-avd", &avd]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| format!("ligar o emulador: {e}"))?;
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(240) {
        std::thread::sleep(Duration::from_secs(2));
        if let Some(s) = android_devices().into_iter().find(|s| s.starts_with("emulator-")) {
            let boot = Command::new(adb()).args(["-s", &s, "shell", "getprop", "sys.boot_completed"]).output();
            if boot.is_ok_and(|b| String::from_utf8_lossy(&b.stdout).trim() == "1") { return Ok(s); }
        }
    }
    Err(format!("O emulador {avd} nao terminou de iniciar em 4 minutos."))
}

/// Simulador ligado, ou liga o iPhone mais novo disponivel. Devolve (udid, nome).
fn simulator(o: &mut Out) -> Result<(String, String), String> {
    let list = |what: &str| -> Vec<(String, String, String)> {
        let Ok(out) = Command::new("xcrun").args(["simctl", "list", "devices", what, "-j"]).output() else { return vec![] };
        let v: Value = serde_json::from_slice(&out.stdout).unwrap_or_default();
        let mut d = vec![];
        for (runtime, devs) in v["devices"].as_object().into_iter().flatten() {
            if !runtime.contains("iOS") { continue; }
            for x in devs.as_array().into_iter().flatten() {
                d.push((runtime.clone(), x["udid"].as_str().unwrap_or("").to_string(), x["name"].as_str().unwrap_or("").to_string()));
            }
        }
        d
    };
    if let Some((_, udid, name)) = list("booted").into_iter().next() { return Ok((udid, name)); }
    let mut all: Vec<_> = list("available").into_iter().filter(|(_, _, n)| n.starts_with("iPhone")).collect();
    all.sort_by_key(|d| version(&d.0));
    let (_, udid, name) = all.pop().ok_or("Nenhum simulador de iPhone instalado. No Xcode: Settings > Components.")?;
    o.stage("install", &format!("Ligando o simulador {name}"), 0.97);
    o.run("install", "ligar o simulador", Command::new("xcrun").args(["simctl", "boot", &udid]))?;
    Ok((udid, name))
}
/// "com.apple.CoreSimulator.SimRuntime.iOS-26-2" -> [26, 2]
fn version(runtime: &str) -> Vec<u32> { runtime.rsplit("iOS-").next().unwrap_or("").split('-').filter_map(|n| n.parse().ok()).collect() }

fn ios(o: &mut Out, app: &str, id: &str, port: u16) -> Result<String, String> {
    o.stage("install", "Procurando o simulador de iPhone", 0.97);
    let (udid, name) = simulator(o)?;
    o.stage("install", "Instalando no simulador", 0.98);
    o.run("install", "instalar o app", Command::new("xcrun").args(["simctl", "install", &udid, app]))?;
    // O simulador usa a rede do Mac: o app fala direto com a porta do editor.
    o.run("install", "abrir o jogo", Command::new("xcrun").args(["simctl", "launch", "--terminate-running-process", &udid, id])
        .env("SIMCTL_CHILD_FORJA_DEV", format!("127.0.0.1:{port}")))?;
    Ok(name)
}

/// Aviso quando o app Simulator nao esta instalado: o jogo roda no simulador, mas sem janela.
pub const SEM_SIMULATOR: &str = "Para ver o iPhone na tela, instale o Simulator no Xcode (Settings > Components). O jogo ja esta rodando no simulador, sem janela.";

/// Mostra a janela do simulador. Sem o app Simulator (o Xcode 27 nao traz junto), devolve o aviso
/// em vez de travar: o resto do "Ver no celular" segue igual.
fn show_simulator() -> Option<&'static str> {
    let ok = Command::new("open").args(["-b", "com.apple.iphonesimulator"]).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success());
    (!ok).then_some(SEM_SIMULATOR)
}

/// `forja live`: abre o tempo real sem o editor (para testar o celular, ou com a IA mexendo nos
/// arquivos). Grava a porta no .forja/live.json, repassa o que muda no disco e fica ate Ctrl-C.
pub fn live(root: &Path) -> Result<Value, String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    if let Some(port) = editor_port(&root) { return Ok(json!({"ok": false, "error": format!("Ja tem um editor (ou forja live) aberto neste projeto, na porta {port}.")})); }
    let srv = net::serve(&root, Hub::global())?;
    let _watch = forja_core::watch::start(&root, Hub::global())?;
    println!("{}", json!({"ok": true, "port": srv.port(), "next": "Deixe aberto. Em outra janela: forja device android (ou ios_simulator)."}));
    let _ = std::io::stdout().flush();
    loop { std::thread::sleep(Duration::from_secs(3600)); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versao_do_simulador() {
        assert_eq!(version("com.apple.CoreSimulator.SimRuntime.iOS-26-2"), vec![26, 2]);
        assert!(version("com.apple.CoreSimulator.SimRuntime.iOS-27-0") > version("com.apple.CoreSimulator.SimRuntime.iOS-26-2"));
    }
    #[test]
    fn sem_editor_aberto_nao_gera_nada() {
        let d = std::env::temp_dir().join(format!("forja-device-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        forja_core::ops::create_project(&d, "Teste", "com.teste.jogo").unwrap();
        let v = run_with(&d, Target::Android, &mut |_| {}).unwrap();
        assert_eq!(v["stage"], "live");
        let _ = fs::remove_dir_all(&d);
    }
}
