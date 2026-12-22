//! Gerar o app de novo, rapido (pedido do usuario, 17/12). Uma marca em `.forja/android/` guarda o
//! que entrou no ultimo build: o forja.json e o que vira codigo nativo, o motor, cada arquivo do jogo
//! e o .so de cada arquitetura. No proximo pedido:
//! - nada mudou: devolve o APK (ou o AAB) que ja existe, sem cargo nem Gradle;
//! - so arquivos do jogo e/ou o motor mudaram (APK de teste): troca so esses arquivos dentro do APK
//!   (aapt), alinha (zipalign) e assina de novo com a chave de debug (apksigner). Sem Gradle;
//! - o resto (primeira vez, icone, permissao, versao, nome, modelo do Android, AAB): Gradle.
//!
//! Tudo pela data e tamanho dos arquivos (como o cargo), sem ler o conteudo: projeto grande nao paga.
//! A excecao sao os .rhai, lidos para saber se o jogo usa a rede (permissao INTERNET).
use forja_core::{Project, live::net::file_hash};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, process::Command};

/// (tamanho, data em ns)
type Meta = (u64, u64);
type Files = BTreeMap<String, Meta>;

#[derive(Serialize, Deserialize, Default, Debug, PartialEq)]
pub(crate) struct Stamp {
    /// forja.json, icone, tela de abertura, modelo do Android, native/android, chave, o proprio forja
    pub native: String,
    /// Codigo do motor (core, runtime, player)
    pub engine: String,
    /// "assets/scenes/main.scene.json" -> (tamanho, data)
    pub assets: Files,
    /// The same list as it went into the app (app/src/main/assets): some files go in another version (crate::textures),
    /// and one that changes can change another (a model and its .bin). The quick build replaces what differs here.
    pub packed: Files,
    /// "lib/arm64-v8a/libforja_player.so" -> (tamanho, data) do arquivo em jniLibs
    pub libs: Files,
    pub out: PathBuf,
}

pub(crate) fn stamp_file(root: &Path, release: bool) -> PathBuf { root.join(if release { ".forja/android/forja-aab.json" } else { ".forja/android/forja-apk.json" }) }
fn load(root: &Path, release: bool) -> Option<Stamp> { serde_json::from_slice(&fs::read(stamp_file(root, release)).ok()?).ok() }

fn meta(p: &Path) -> Option<Meta> {
    let m = fs::metadata(p).ok()?;
    let t = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some((m.len(), t.as_nanos() as u64))
}
/// Arquivos de `dir` (sem ocultos e sem `skip`), com o caminho relativo depois de `prefix`.
fn walk(dir: &Path, prefix: &str, skip: &[&str], out: &mut Files) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || skip.contains(&name.as_str()) { continue; }
        let p = e.path();
        let rel = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
        if p.is_dir() { walk(&p, &rel, skip, out) } else if let Some(m) = meta(&p) { out.insert(rel, m); }
    }
}
fn digest(parts: &[String], files: &Files) -> String {
    let mut s = parts.join("\n");
    for (k, (len, t)) in files { s += &format!("\n{k} {len} {t}"); }
    file_hash(s.as_bytes())
}

/// Os arquivos do jogo que vao para o app, como o `mobile::assets` copia.
pub(crate) fn assets(root: &Path) -> Files {
    let mut f = Files::new();
    let pick = crate::mobile::Pick::of(root);
    for d in pick.dirs(root) { walk_app(&root.join(&d), &d, &pick, &mut f); }
    f
}
/// Como `walk`, com o filtro do app (`mobile::Pick`): so o que o build copia.
fn walk_app(dir: &Path, rel: &str, pick: &crate::mobile::Pick, out: &mut Files) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let (p, r) = (e.path(), format!("{rel}/{}", e.file_name().to_string_lossy()));
        if !pick.keep(&r, p.is_dir()) { continue; }
        if p.is_dir() { walk_app(&p, &r, pick, out) } else if let Some(m) = meta(&p) { out.insert(format!("assets/{r}"), m); }
    }
}

/// Tudo o que, se mudar, pede o Gradle.
pub(crate) fn native(root: &Path, p: &Project, release: bool) -> String {
    let engine = crate::mobile::engine_dir();
    let mut files = Files::new();
    for t in ["templates/android", "templates/android-packs", "templates/android-services"] { walk(&engine.join(t), t, &[], &mut files); }
    walk(&root.join("native/android"), "native/android", &[], &mut files);
    let mut one = |k: &str, p: &Path| if let Some(m) = meta(p) { files.insert(k.into(), m); };
    one("icone", &p.icon.as_ref().map(|i| root.join(i)).unwrap_or_else(|| engine.join("assets/icon-mobile.png")));
    one("notices", &crate::mobile::notices());
    if let Some(img) = p.splash.as_ref().and_then(|s| s.image.as_ref()) { one("abertura", &root.join(img)); }
    if let Some(f) = crate::native::firebase(p) { one("firebase", &root.join(f)); }
    let json = fs::read_to_string(root.join("forja.json")).unwrap_or_default();
    let key = if release { crate::signing::fingerprint(&p.bundle_id) } else { String::new() };
    // O codigo do forja que gera manifesto, Gradle e recursos (e nao a data do executavel: recompilar o
    // forja por qualquer outro motivo nao pode pedir o Gradle de novo).
    // Script que passa a usar a rede pede INTERNET no manifesto: Gradle.
    let net = format!("uses={:?}", crate::mobile::script_uses(root));
    digest(&[json, format!("release={release}"), key, file_hash(GENERATOR.as_bytes()), net], &files)
}

/// Fonte do que vira o projeto Android, embutida no executavel.
const GENERATOR: &str = concat!(include_str!("native.rs"), include_str!("mobile.rs"), include_str!("textures.rs"), env!("CARGO_PKG_VERSION"));

/// Codigo do motor que vai no .so.
pub(crate) fn engine() -> String {
    let e = crate::mobile::engine_dir();
    let mut files = Files::new();
    for c in ["forja_core", "forja_runtime", "forja_player"] { walk(&e.join("crates").join(c), c, &["target", "tests", "benches", "examples"], &mut files); }
    files.retain(|k, _| !k.ends_with(".md"));
    for f in ["Cargo.lock", "Cargo.toml"] { if let Some(m) = meta(&e.join(f)) { files.insert(f.into(), m); } }
    digest(&[], &files)
}

/// The game files as they are in the Android project (`mobile::assets` just copied them).
pub(crate) fn packed(main: &Path) -> Files {
    let mut f = Files::new();
    walk(&main.join("assets"), "assets", &[], &mut f);
    f
}

/// Os .so que o cargo ndk deixou em jniLibs, com o caminho de dentro do APK.
pub(crate) fn libs(main: &Path) -> Files {
    let mut f = Files::new();
    walk(&main.join("jniLibs"), "lib", &[], &mut f);
    f
}

/// Grava a marca depois de um build que deu certo.
pub(crate) fn save(root: &Path, p: &Project, release: bool, main: &Path, out: &Path) {
    let s = Stamp { native: native(root, p, release), engine: engine(), assets: assets(root), packed: packed(main), libs: libs(main), out: out.into() };
    if let Ok(t) = serde_json::to_string(&s) { let _ = fs::write(stamp_file(root, release), t); }
}

/// Nada mudou desde o ultimo build: o arquivo de antes, sem cargo nem Gradle.
pub(crate) fn unchanged(root: &Path, p: &Project, release: bool) -> Option<PathBuf> {
    let s = load(root, release)?;
    (s.out.is_file() && s.native == native(root, p, release) && s.engine == engine() && s.assets == assets(root)).then_some(s.out)
}

/// O que o caminho rapido do APK pode fazer: so os arquivos do jogo e o motor mudaram.
pub(crate) struct Plan { pub stamp: Stamp, pub engine_changed: bool }
/// `Err` diz por que precisa do Gradle (vai para o registro do build).
pub(crate) fn plan(root: &Path, p: &Project) -> Result<Plan, String> {
    let s = load(root, false).ok_or("first build of this project")?;
    if !s.out.is_file() { return Err("the previous APK no longer exists".into()); }
    if s.native != native(root, p, false) { return Err("forja.json, the icon, the splash screen, the Android template or Forja itself changed".into()); }
    if build_tools().is_none() { return Err("no Android build-tools (aapt, zipalign, apksigner)".into()); }
    if debug_key().is_none() { return Err("no Android debug key".into()); }
    let engine_changed = s.engine != engine();
    Ok(Plan { stamp: s, engine_changed })
}

/// build-tools mais novo do SDK (aapt, zipalign, apksigner).
fn build_tools() -> Option<PathBuf> {
    let d = crate::mobile::android_sdk().join("build-tools");
    let mut v: Vec<PathBuf> = fs::read_dir(d).ok()?.flatten().map(|e| e.path()).filter(|p| p.join("apksigner").is_file() && p.join("aapt").is_file()).collect();
    v.sort_by_key(|p| p.file_name().unwrap_or_default().to_string_lossy().split('.').map(|n| n.parse::<u64>().unwrap_or(0)).collect::<Vec<_>>());
    v.pop()
}
/// A chave de debug que o Gradle usa (ANDROID_USER_HOME ou ~/.android).
fn debug_key() -> Option<PathBuf> {
    let base = std::env::var_os("ANDROID_USER_HOME").map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".android"));
    Some(base.join("debug.keystore")).filter(|p| p.is_file())
}

/// Troca dentro do APK so o que mudou, alinha e assina. `main` e o app/src/main do projeto Android
/// (os arquivos do jogo ja sincronizados em assets/ e os .so em jniLibs/). Devolve o que trocou.
pub(crate) fn patch(root: &Path, p: &Project, plan: &Plan, main: &Path) -> Result<Value, String> {
    let bt = build_tools().ok_or("Android build-tools not found. Run: forja doctor android")?;
    let now_libs = libs(main);
    let changed = |old: &Files, new: &Files| -> (Vec<String>, Vec<String>) {
        let put: Vec<String> = new.iter().filter(|(k, m)| old.get(*k) != Some(m)).map(|(k, _)| k.clone()).collect();
        let gone: Vec<String> = old.keys().filter(|k| !new.contains_key(*k)).cloned().collect();
        (put, gone)
    };
    let (put_a, gone_a) = changed(&plan.stamp.packed, &packed(main));
    let (put_l, gone_l) = changed(&plan.stamp.libs, &now_libs);
    let apk = plan.stamp.out.clone();
    let work = root.join(".forja/android/rapido");
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    // Os .so vao para lib/<abi>/ dentro do APK: uma pasta de trabalho com esse formato (link, sem copiar 80 MB).
    for k in &put_l {
        let src = main.join("jniLibs").join(k.trim_start_matches("lib/"));
        let dst = work.join(k);
        fs::create_dir_all(dst.parent().unwrap()).map_err(|e| e.to_string())?;
        if fs::hard_link(&src, &dst).is_err() { fs::copy(&src, &dst).map_err(|e| e.to_string())?; }
    }
    let tmp = work.join("app.apk");
    fs::copy(&apk, &tmp).map_err(|e| e.to_string())?;
    let run = |c: &mut Command, what: &str| -> Result<(), String> {
        let o = c.output().map_err(|e| format!("{what}: {e}"))?;
        if o.status.success() { Ok(()) } else { Err(format!("{what} failed: {}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))) }
    };
    let aapt = bt.join("aapt");
    let remove: Vec<&String> = put_a.iter().chain(&gone_a).chain(&put_l).chain(&gone_l).collect();
    for chunk in remove.chunks(200) {
        // "remove" de um caminho que nao esta no APK (arquivo novo) nao e erro: o aapt so avisa.
        let _ = Command::new(&aapt).arg("remove").arg(&tmp).args(chunk.iter().map(|s| s.as_str())).output();
    }
    for chunk in put_a.chunks(200) { run(Command::new(&aapt).arg("add").arg(&tmp).args(chunk).current_dir(main), "put the game files in the APK")?; }
    // .so sem compressao, como o Gradle faz (o Android le direto do APK). `-0 ""` = guardar sem
    // comprimir (o `-0 so` do aapt so vale no modo de empacotar, nao no `add`).
    for chunk in put_l.chunks(50) { run(Command::new(&aapt).args(["add", "-0", ""]).arg(&tmp).args(chunk).current_dir(&work), "put the engine in the APK")?; }
    let aligned = work.join("alinhado.apk");
    run(Command::new(bt.join("zipalign")).args(["-P", "16", "-f", "4"]).arg(&tmp).arg(&aligned), "align the APK")?;
    let key = debug_key().ok_or("debug key not found. Build the APK once with Gradle to create it")?;
    let signed = work.join("assinado.apk");
    // v2 + v3, como o Gradle no debug. Sem v4 (.idsig ao lado, 40 ms a mais): o adb instala sem ele.
    // Quase todo o tempo da etapa e o Java do apksigner subir e ler o APK (~0,45 s com 80 MB).
    let mut sign = Command::new(bt.join("apksigner"));
    sign.args(["sign", "--ks"]).arg(&key).args(["--ks-pass", "pass:android", "--key-pass", "pass:android", "--ks-key-alias", "androiddebugkey", "--v4-signing-enabled", "false", "--out"]).arg(&signed).arg(&aligned);
    if let Ok(j) = std::env::var("JAVA_HOME").or_else(|_| Ok::<_, ()>(crate::mobile::java_home().display().to_string())) { sign.env("JAVA_HOME", j); }
    run(&mut sign, "sign the APK")?;
    fs::rename(&signed, &apk).map_err(|e| e.to_string())?;
    let _ = fs::remove_dir_all(&work);
    save(root, p, false, main, &apk);
    Ok(json!({"assets": put_a.len() + gone_a.len(), "engine": !put_l.is_empty() || !gone_l.is_empty()}))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn auto_has_internet(d: &Path, p: &Project) -> bool { crate::mobile::auto_permissions(d, p.clone()).android.permissions.iter().any(|x| x == "INTERNET") }
    #[test]
    fn marca_muda_com_arquivo_do_jogo_e_nao_com_teste_do_motor() {
        let d = std::env::temp_dir().join(format!("forja-rapido-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        forja_core::ops::create_project(&d, "Rapido", "com.teste.rapido").unwrap();
        let p = forja_core::ops::load_project(&d).unwrap();
        let (a, n) = (assets(&d), native(&d, &p, false));
        assert!(a.contains_key("assets/scenes/main.scene.json"), "{a:?}");
        assert_eq!(n, native(&d, &p, false), "estavel");
        assert_ne!(n, native(&d, &p, true), "AAB e APK tem marcas separadas");
        fs::write(d.join("scripts/a.rhai"), "fn on_start() {}").unwrap();
        assert_ne!(a, assets(&d), "script novo muda os arquivos do jogo");
        assert_eq!(n, native(&d, &p, false), "e nao pede Gradle");
        fs::write(d.join("scripts/rede.rhai"), "fn on_start() { http_get(\"https://exemplo.com\"); }").unwrap();
        assert!(crate::mobile::script_uses(&d).net);
        assert_ne!(n, native(&d, &p, false), "script com rede pede INTERNET: Gradle");
        assert!(auto_has_internet(&d, &p));
        let n2 = native(&d, &p, false);
        fs::write(d.join("scripts/phone.rhai"), "fn on_start() { vibrate(\"forte\"); share(\"oi\", \"images/a.png\"); }").unwrap();
        let u = crate::mobile::script_uses(&d);
        assert!(u.vibrate && u.share && !u.gallery, "{u:?}");
        assert_ne!(n2, native(&d, &p, false), "vibrar e compartilhar mudam o manifesto: Gradle");
        assert!(crate::mobile::auto_permissions(&d, p.clone()).android.permissions.iter().any(|x| x == "VIBRATE"));
        let _ = fs::remove_dir_all(&d);
    }
}
