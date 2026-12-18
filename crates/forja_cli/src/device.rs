//! "Ver no celular" = modo de teste (docs/REAL_TIME.md, UX_FLOWS §16).
//! Android: um app de teste do motor, igual para todos os jogos ("Forja Teste"), gerado so quando o
//! motor muda e instalado so quando o emulador ainda nao tem essa versao. Ao abrir, ele baixa o
//! projeto do editor pela porta do tempo real; dai em diante cena, script, imagem, modelo e som
//! mudam ao vivo, sem gerar nem instalar de novo.
//! Simulador de iPhone: ainda gera o app do jogo com a feature dev (fase 2).
//! Aparelho de verdade fica para depois (decisao do usuario): aqui so emulador e simulador.
use crate::mobile::{self, Target};
use forja_core::{Orientation, live::{Hub, net}};
use serde_json::{Value, json};
use std::{fs, io::Write, net::{Ipv4Addr, SocketAddr, TcpStream}, os::unix::process::CommandExt, path::{Path, PathBuf}, process::{Command, Stdio}, time::{Duration, Instant}};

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
        let o = c.stdin(Stdio::null()).output().map_err(|e| format!("{what}: could not run ({e})"))?;
        let text = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        for l in text.lines().filter(|l| !l.trim().is_empty()) { self.line(stage, l); }
        if o.status.success() { Ok(text) } else { Err(format!("{what} failed: {}", text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim())) }
    }
}

/// O que o botao pediu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// "Ver no celular": liga, instala se precisar, conecta e mostra o jogo.
    Open,
    /// "Reiniciar jogo": volta ao comeco da cena, sem instalar nada.
    Restart,
    /// "Parar": desliga do editor; `close` fecha tambem o emulador.
    Stop { close: bool },
}

/// Abre, reinicia ou para. Resultado: {"ok", "device", "port", ...} ou {"ok": false, "stage", "error"|"issues"}.
pub fn act(root: &Path, t: Target, a: Action, on: &mut dyn FnMut(Value)) -> Result<Value, String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    if matches!(t, Target::AndroidRelease | Target::IosRelease) {
        return Ok(json!({"ok": false, "stage": "validate", "error": "The store package does not open in Test mode. Use the android target."}));
    }
    if t.desktop() {
        return Ok(json!({"ok": false, "stage": "validate", "error": "Test mode is for phones: use the android target. To try the game on this computer, use Play in the editor or `forja play`."}));
    }
    if t == Target::Android && a != Action::Open { return android_control(&root, a); }
    // Sem editor aberto o app abriria, mas nao receberia nada: avisa antes de gastar o build.
    let Some(port) = editor_port(&root) else {
        return Ok(json!({"ok": false, "stage": "live", "error": "Open the project in the editor (or run `forja live`) so the phone gets your changes live."}));
    };
    if t == Target::Android { return android_open(&root, port, on); }
    let v = mobile::build_with(&root, t, on)?;
    if v["ok"] != true { return Ok(v); }
    let log = fs::OpenOptions::new().append(true).open(root.join(".forja/build.log")).ok();
    let mut o = Out { on, log };
    let p = forja_core::ops::load_project(&root)?;
    match ios(&mut o, v["app"].as_str().unwrap_or(""), &p.bundle_id, port) {
        Ok(device) => {
            let warning = show_simulator();
            if let Some(w) = warning { o.line("install", &format!("warning: {w}")); }
            o.stage("done", "Opening the game on the phone", 1.0);
            Ok(json!({"ok": true, "device": device, "port": port, "bundle_id": p.bundle_id, "log": root.join(".forja/build.log"),
                "next": "Change something in the editor: the scene and scripts update on the phone right away.", "warning": warning}))
        }
        Err(e) => { o.line("install", &e); Ok(json!({"ok": false, "stage": "install", "error": e, "log": root.join(".forja/build.log")})) }
    }
}

/// Pasta do app de teste (fora do projeto do jogo e fora do repositorio).
fn dev_home() -> PathBuf {
    std::env::var_os("FORJA_DEV_PLAYER_DIR").map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".forja/devplayer"))
}
/// Retrato e paisagem sao apps separados (a orientacao fica no AndroidManifest).
fn dev_bundle(o: Orientation) -> &'static str { match o { Orientation::Portrait => "com.forja.player.dev", Orientation::Landscape => "com.forja.player.dev.paisagem" } }
fn dev_abi() -> &'static str { if cfg!(target_arch = "x86_64") { "x86_64" } else { "arm64_v8a" } }

/// Impressao digital do motor: muda quando muda o codigo que vai dentro do app de teste.
pub fn engine_fingerprint(engine: &Path, o: Orientation) -> String {
    let mut files = vec![];
    fn walk(d: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name();
            // Testes, exemplos e textos nao entram no app: mudar um deles nao pede app de teste novo.
            if name.to_string_lossy().starts_with('.') || ["target", "tests", "benches", "examples"].iter().any(|n| name == *n) || p.extension().is_some_and(|x| x == "md") { continue; }
            if p.is_dir() { walk(&p, out) } else { out.push(p) }
        }
    }
    for d in ["crates/forja_core", "crates/forja_runtime", "crates/forja_player", "templates/android"] { walk(&engine.join(d), &mut files); }
    for f in ["Cargo.toml", "Cargo.lock", "crates/forja_cli/src/native.rs", "crates/forja_cli/src/mobile.rs"] { files.push(engine.join(f)); }
    files.sort();
    let mut all = format!("{:?}|{}|{RECURSOS}|", o, dev_abi()).into_bytes();
    for f in files {
        all.extend(f.strip_prefix(engine).unwrap_or(&f).to_string_lossy().as_bytes());
        all.extend(fs::read(&f).unwrap_or_default());
    }
    net::file_hash(&all)
}

/// O app de teste serve a qualquer jogo: este script (nunca chamado) faz o build por todas as permissoes e partes
/// do manifesto que os scripts podem pedir (mobile::script_uses): rede, vibrar, galeria, compartilhar e notificacoes.
const RECURSOS: &str = "// Gerado pelo Forja: o app de teste leva tudo o que um jogo pode pedir do celular.\nfn recursos() { http_get(\"\"); vibrate(\"leve\"); save_image(\"\"); share(\"\"); }\nfn on_push(dados) { }\n";

/// O APK de teste para a orientacao do jogo: o que ja existe, ou gera de novo se o motor mudou.
/// Devolve (apk, impressao digital, gerou agora).
fn dev_apk(o: &mut Out, orientation: Orientation) -> Result<(PathBuf, String, bool), String> {
    let dir = dev_home().join(match orientation { Orientation::Portrait => "retrato", Orientation::Landscape => "paisagem" });
    let fp = engine_fingerprint(&mobile::engine_dir(), orientation);
    let stamp = dir.join(".forja/devplayer.fp");
    // Marca: impressao digital na 1a linha, caminho do APK na 2a.
    if let Ok(m) = fs::read_to_string(&stamp) && let Some((f, a)) = m.split_once('\n') && f == fp && Path::new(a.trim()).is_file() {
        return Ok((PathBuf::from(a.trim()), fp, false));
    }
    if !dir.join("forja.json").is_file() {
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        forja_core::ops::create_project(&dir, "Forja Teste", dev_bundle(orientation))?;
    }
    // Arquitetura do emulador deste Mac so: gera mais rapido e o app fica menor.
    let f = dir.join("forja.json");
    let mut v: Value = serde_json::from_str(&fs::read_to_string(&f).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    forja_core::ops::merge(&mut v, &json!({"orientation": orientation, "android": {"abis": [dev_abi()]}}));
    forja_core::ops::write(&f, &serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?)?;
    forja_core::ops::write(&dir.join("scripts/recursos.rhai"), RECURSOS)?;
    o.stage("build", "Preparing the test app (only the first time or when the engine changes)", 0.1);
    // O build do app de teste ocupa 10% a 80% da barra do "Ver no celular" (o resto e emulador e instalacao).
    let mut fwd = |mut e: Value| {
        if e["stage"] == "done" { return; }
        if let Some(p) = e["progress"].as_f64() { e["progress"] = json!(0.1 + p * 0.7); }
        (o.on)(e)
    };
    let r = mobile::build_with(&dir, Target::Android, &mut fwd)?;
    if r["ok"] != true { return Err(r["error"].as_str().map(String::from).unwrap_or_else(|| format!("the test app was not built: {r}"))); }
    let a = r["apk"].as_str().map(PathBuf::from).filter(|p| p.is_file()).ok_or("the build finished without an APK. Open the build log to see why")?;
    let _ = fs::write(&stamp, format!("{fp}\n{}", a.display()));
    Ok((a, fp, true))
}
/// Clique em "Ver no celular" no Android.
fn android_open(root: &Path, port: u16, on: &mut dyn FnMut(Value)) -> Result<Value, String> {
    let t0 = Instant::now();
    let _ = fs::create_dir_all(root.join(".forja"));
    let log = fs::OpenOptions::new().create(true).append(true).open(root.join(".forja/build.log")).ok();
    let mut o = Out { on, log };
    let p = forja_core::ops::load_project(root)?;
    let fail = |o: &mut Out, stage: &str, e: String| { o.line(stage, &e); Ok(json!({"ok": false, "stage": stage, "error": e, "log": root.join(".forja/build.log")})) };
    // O emulador liga enquanto o app de teste e gerado (quando precisa gerar).
    o.stage("install", "Looking for the Android emulator", 0.02);
    let mut booting = None;
    let serial = match android_devices().into_iter().next() {
        Some(s) => Some(s),
        None => match launch_emulator(&mut o) { Ok(avd) => { booting = Some(avd); None } Err(e) => return fail(&mut o, "install", e) },
    };
    let (apk, fp, built) = match dev_apk(&mut o, p.orientation) { Ok(x) => x, Err(e) => return fail(&mut o, "build", e) };
    let serial = match serial {
        Some(s) => s,
        None => match wait_emulator(&mut o, booting.as_deref().unwrap_or("")) { Ok(s) => s, Err(e) => return fail(&mut o, "install", e) },
    };
    let id = dev_bundle(p.orientation);
    let a = |args: &[&str]| { let mut c = Command::new(adb()); c.arg("-s").arg(&serial).args(args); c };
    let marks = dev_home().join("instalado.json");
    let mut installed: Value = fs::read_to_string(&marks).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_else(|| json!({}));
    let key = format!("{serial}/{id}");
    let has = a(&["shell", "pm", "path", id]).output().is_ok_and(|x| x.status.success() && !x.stdout.is_empty());
    let install = !has || installed[&key] != fp.as_str();
    if install {
        o.stage("install", "Installing the test app on the emulator", 0.9);
        if let Err(e) = o.run("install", "install the test app", &mut a(&["install", "-r", &apk.to_string_lossy()])) { return fail(&mut o, "install", e); }
        installed[&key] = json!(fp);
        let _ = fs::write(&marks, installed.to_string());
    }
    // O app procura o editor em 127.0.0.1:47800 do aparelho; o adb leva essa porta ate o editor.
    o.stage("connect", "Connecting the app to the editor", 0.95);
    if let Err(e) = o.run("connect", "connect the app to the editor", &mut a(&["reverse", &format!("tcp:{ANDROID_PORT}"), &format!("tcp:{port}")])) { return fail(&mut o, "connect", e); }
    // App novo: fecha o antigo. Mesmo app ja aberto: so traz para a frente (o jogo continua).
    if install { let _ = a(&["shell", "am", "force-stop", id]).output(); }
    if let Err(e) = o.run("connect", "open the game", &mut a(&["shell", "monkey", "-p", id, "-c", "android.intent.category.LAUNCHER", "1"])) { return fail(&mut o, "connect", e); }
    o.stage("done", "Opening the game on the emulator", 1.0);
    Ok(json!({"ok": true, "device": serial, "port": port, "bundle_id": id, "built": built, "installed": install,
        "ms": t0.elapsed().as_millis() as u64, "log": root.join(".forja/build.log"),
        "next": "Change something in the editor: scenes, scripts, images and sounds reach the emulator right away."}))
}

/// "Reiniciar jogo" e "Parar" no Android.
fn android_control(root: &Path, a: Action) -> Result<Value, String> {
    let p = forja_core::ops::load_project(root)?;
    let id = dev_bundle(p.orientation);
    let Some(serial) = android_devices().into_iter().next() else { return Ok(json!({"ok": true, "running": false})) };
    let c = |args: &[&str]| Command::new(adb()).arg("-s").arg(&serial).args(args).stdin(Stdio::null()).output();
    let _ = c(&["shell", "am", "force-stop", id]);
    match a {
        Action::Restart => {
            if let Some(port) = editor_port(root) { let _ = c(&["reverse", &format!("tcp:{ANDROID_PORT}"), &format!("tcp:{port}")]); }
            let o = c(&["shell", "monkey", "-p", id, "-c", "android.intent.category.LAUNCHER", "1"]).map_err(|e| e.to_string())?;
            if !o.status.success() { return Ok(json!({"ok": false, "error": "The test app is not installed. Click See on phone."})); }
            Ok(json!({"ok": true, "device": serial, "restarted": true}))
        }
        Action::Stop { close } => {
            let _ = c(&["reverse", "--remove", &format!("tcp:{ANDROID_PORT}")]);
            if close && serial.starts_with("emulator-") { let _ = c(&["emu", "kill"]); }
            Ok(json!({"ok": true, "device": serial, "stopped": true, "emulator_closed": close && serial.starts_with("emulator-")}))
        }
        Action::Open => unreachable!(),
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

/// Mesma porta do forja_player::dev (o player nao e dependencia da CLI).
pub const ANDROID_PORT: u16 = 47800;

/// Liga o primeiro emulador criado no Android Studio, solto do editor (fica aberto ate o "Parar").
fn launch_emulator(o: &mut Out) -> Result<String, String> {
    let emu = mobile::android_sdk().join("emulator/emulator");
    let list = Command::new(&emu).arg("-list-avds").output().map_err(|_| "No Android emulator is running and the SDK emulator was not found. Run: forja doctor android".to_string())?;
    let avd = String::from_utf8_lossy(&list.stdout).lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with("INFO")).map(String::from)
        .ok_or("No emulator has been created. In Android Studio: Device Manager > Create Virtual Device.")?;
    o.stage("install", &format!("Starting the {avd} emulator (it can take a minute)"), 0.05);
    Command::new(&emu).args(["-avd", &avd, "-no-boot-anim"]).process_group(0)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| format!("start the emulator: {e}"))?;
    Ok(avd)
}
/// Espera o emulador terminar de iniciar.
fn wait_emulator(o: &mut Out, avd: &str) -> Result<String, String> {
    o.stage("install", &format!("Waiting for the {avd} emulator to finish starting"), 0.85);
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(240) {
        if let Some(s) = android_devices().into_iter().find(|s| s.starts_with("emulator-")) {
            let boot = Command::new(adb()).args(["-s", &s, "shell", "getprop", "sys.boot_completed"]).output();
            if boot.is_ok_and(|b| String::from_utf8_lossy(&b.stdout).trim() == "1") { return Ok(s); }
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    Err(format!("The {avd} emulator did not finish starting in 4 minutes. Close it and click See on phone again."))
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
    let (_, udid, name) = all.pop().ok_or("No iPhone simulator is installed. In Xcode: Settings > Components.")?;
    o.stage("install", &format!("Starting the {name} simulator"), 0.97);
    o.run("install", "start the simulator", Command::new("xcrun").args(["simctl", "boot", &udid]))?;
    Ok((udid, name))
}
/// "com.apple.CoreSimulator.SimRuntime.iOS-26-2" -> [26, 2]
fn version(runtime: &str) -> Vec<u32> { runtime.rsplit("iOS-").next().unwrap_or("").split('-').filter_map(|n| n.parse().ok()).collect() }

fn ios(o: &mut Out, app: &str, id: &str, port: u16) -> Result<String, String> {
    o.stage("install", "Looking for the iPhone simulator", 0.97);
    let (udid, name) = simulator(o)?;
    o.stage("install", "Installing on the simulator", 0.98);
    o.run("install", "install the app", Command::new("xcrun").args(["simctl", "install", &udid, app]))?;
    // O simulador usa a rede do Mac: o app fala direto com a porta do editor.
    o.run("install", "open the game", Command::new("xcrun").args(["simctl", "launch", "--terminate-running-process", &udid, id])
        .env("SIMCTL_CHILD_FORJA_DEV", format!("127.0.0.1:{port}")))?;
    Ok(name)
}

/// Aviso quando o app Simulator nao esta instalado: o jogo roda no simulador, mas sem janela.
pub const SEM_SIMULATOR: &str = "To see the iPhone on screen, install Simulator in Xcode (Settings > Components). The game is already running on the simulator, without a window.";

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
    if let Some(port) = editor_port(&root) { return Ok(json!({"ok": false, "error": format!("An editor (or forja live) is already open for this project, on port {port}. Close it or use that one.")})); }
    // Sem editor, as mensagens do jogo no celular saem aqui, uma linha JSON cada.
    let rx = Hub::global().subscribe("forja-live");
    let srv = net::serve(&root, Hub::global())?;
    let _watch = forja_core::watch::start(&root, Hub::global())?;
    println!("{}", json!({"ok": true, "port": srv.port(), "next": "Leave this open. In another window: forja device android (or ios_simulator)."}));
    let _ = std::io::stdout().flush();
    for p in rx {
        if let forja_core::live::Change::Log { level, text } = &p.change {
            println!("{}", json!({"event": "log", "from": p.by, "level": level, "line": format!("[phone] {text}")}));
            let _ = std::io::stdout().flush();
        }
    }
    Ok(json!({"ok": true}))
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
        let v = act(&d, Target::Android, Action::Open, &mut |_| {}).unwrap();
        assert_eq!(v["stage"], "live");
        let _ = fs::remove_dir_all(&d);
    }
    #[test]
    fn impressao_do_motor_muda_com_a_orientacao_e_e_estavel() {
        let e = mobile::engine_dir();
        let a = engine_fingerprint(&e, Orientation::Portrait);
        assert_eq!(a, engine_fingerprint(&e, Orientation::Portrait));
        assert_ne!(a, engine_fingerprint(&e, Orientation::Landscape));
    }
}
