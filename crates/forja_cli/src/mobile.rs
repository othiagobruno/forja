//! Monta o app de iOS (simulador) e o APK de Android, com o projeto dentro. Computador e Web: crate::desktop.
use crate::textures::Card;
use forja_core::{BuildSettings, Project, ops, project};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::VecDeque, fs, io::{BufRead, BufReader, Write}, path::{Path, PathBuf}, process::{Command, Stdio}, sync::mpsc, thread};

#[derive(Deserialize, JsonSchema, Clone, Copy, PartialEq, Eq, Debug, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
#[value(rename_all = "snake_case")]
pub enum Target {
    IosSimulator,
    /// Signed .ipa for the App Store, with the distribution certificate and profile from `forja store plan apple`
    IosRelease,
    /// Test APK (debug key)
    Android,
    /// AAB for Google Play, signed with the upload key saved by `forja signing`
    AndroidRelease,
    /// Mac app (.app) with the game inside, signed only for this Mac
    Mac,
    /// Windows game: folder with the .exe and the game files, plus a .zip
    Windows,
    /// Linux game: folder with the program and the game files, plus a .tar.gz
    Linux,
    /// Web page with the game (WebAssembly), to put on any web server
    Web,
}
impl Target {
    /// Computador ou Web (crate::desktop): sem modo de teste, sem loja.
    pub fn desktop(self) -> bool { matches!(self, Target::Mac | Target::Windows | Target::Linux | Target::Web) }
}

/// Engine source the game builds compile: FORJA_HOME, else the copy inside Forja.app (Contents/Resources/engine,
/// so the installed app does not depend on the folder it was compiled in), else the source tree of this binary.
pub(crate) fn engine() -> PathBuf {
    if let Some(h) = std::env::var_os("FORJA_HOME") { return h.into(); }
    bundled().unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap().into())
}
/// The engine source shipped in the app bundle, next to this binary (Contents/MacOS/forja -> Contents/Resources/engine).
fn bundled() -> Option<PathBuf> { bundled_from(&std::env::current_exe().ok()?.canonicalize().ok()?) }
fn bundled_from(exe: &Path) -> Option<PathBuf> {
    let d = exe.parent()?.parent()?.join("Resources/engine");
    d.join("Cargo.toml").is_file().then_some(d)
}
/// Pasta de build do cargo: respeita CARGO_TARGET_DIR (target compartilhado do time). With the engine inside the
/// app (read-only and signed), builds go to ~/Library/Caches/Forja/target instead.
pub(crate) fn target_dir() -> PathBuf {
    if let Some(t) = std::env::var_os("CARGO_TARGET_DIR") { return t.into(); }
    if std::env::var_os("FORJA_HOME").is_none() && bundled().is_some() { return home("Library/Caches/Forja/target"); }
    engine().join("target")
}
/// Where downloaded build tools (astcenc) are kept: the engine's tools/, or the user's cache with the app's engine.
pub(crate) fn tools_dir() -> PathBuf {
    if std::env::var_os("FORJA_HOME").is_none() && bundled().is_some() { return home("Library/Caches/Forja/tools"); }
    engine().join("tools")
}
/// A cargo command run in the engine folder, writing to [`target_dir`].
fn in_engine(c: &mut Command) -> &mut Command { c.current_dir(engine()).env("CARGO_TARGET_DIR", target_dir()) }
fn home(p: &str) -> PathBuf { PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(p) }

/// Build ao vivo: etapa, progresso de 0 a 1 e cada linha do log, para o painel Build e `forja build --stream`.
/// Tudo tambem vai para .forja/build.log do projeto.
pub(crate) struct Feed<'a> { on: &'a mut dyn FnMut(Value), log: Option<fs::File>, stage: &'static str, last: f64, marks: Vec<(&'static str, std::time::Instant)> }
impl<'a> Feed<'a> {
    /// Without a log file: for work outside a project.
    pub(crate) fn new(on: &'a mut dyn FnMut(Value)) -> Feed<'a> { Feed { on, log: None, stage: "compile", last: 0.0, marks: vec![] } }
    pub(crate) fn stage(&mut self, stage: &'static str, label: &str, progress: f64) {
        self.stage = stage;
        self.last = progress;
        self.marks.push((stage, std::time::Instant::now()));
        self.write(&format!("== {label}"));
        (self.on)(json!({"event": "stage", "stage": stage, "label": label, "progress": progress}));
    }
    pub(crate) fn line(&mut self, line: &str) {
        self.write(line);
        (self.on)(json!({"event": "log", "stage": self.stage, "line": line}));
    }
    fn progress(&mut self, p: f64) {
        if p - self.last < 0.01 { return; }
        self.last = p;
        (self.on)(json!({"event": "progress", "stage": self.stage, "progress": p}));
    }
    fn write(&mut self, line: &str) { if let Some(f) = &mut self.log { let _ = writeln!(f, "{line}"); } }
    /// Quanto cada etapa levou, em ms (a mesma etapa repetida soma), e o total.
    fn times(&self) -> Value {
        let mut m = serde_json::Map::new();
        let end = std::time::Instant::now();
        for (i, (st, t)) in self.marks.iter().enumerate() {
            let next = self.marks.get(i + 1).map_or(end, |x| x.1);
            let ms = next.duration_since(*t).as_millis() as u64;
            let e = m.entry(st.to_string()).or_insert(json!(0));
            *e = json!(e.as_u64().unwrap_or(0) + ms);
        }
        if let Some(first) = self.marks.first() { m.insert("total".into(), json!(end.duration_since(first.1).as_millis() as u64)); }
        Value::Object(m)
    }
}

/// Roda uma ferramenta passando cada linha adiante. O progresso anda de `span.0` a `span.1`
/// contando as linhas que comecam com `step` ate `expected` (estimativa; para perto do fim).
pub(crate) fn exec(c: &mut Command, what: &str, f: &mut Feed, span: (f64, f64), step: &str, expected: usize) -> Result<(), String> {
    let path = std::env::var("PATH").unwrap_or_default();
    let mut child = c.env("PATH", format!("{}:{path}", home(".cargo/bin").display())).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().map_err(|e| format!("{what}: {e}"))?;
    let (tx, rx) = mpsc::channel::<String>();
    let pipes: [Box<dyn std::io::Read + Send>; 2] = [Box::new(child.stdout.take().unwrap()), Box::new(child.stderr.take().unwrap())];
    let readers: Vec<_> = pipes.into_iter().map(|p| { let tx = tx.clone(); thread::spawn(move || for l in BufReader::new(p).lines().map_while(Result::ok) { let _ = tx.send(l); }) }).collect();
    drop(tx);
    let (mut tail, mut done) = (VecDeque::new(), 0usize);
    for l in rx {
        if l.trim_start().starts_with(step) { done += 1; f.progress(span.0 + (span.1 - span.0) * (done as f64 / expected.max(1) as f64).min(0.95)); }
        f.line(&l);
        tail.push_back(l);
        if tail.len() > 40 { tail.pop_front(); }
    }
    readers.into_iter().for_each(|r| { let _ = r.join(); });
    let st = child.wait().map_err(|e| format!("{what}: {e}"))?;
    if st.success() { return Ok(()); }
    Err(format!("{what} failed:\n{}", Vec::from(tail).join("\n")))
}
/// Pacotes do Cargo.lock: teto para o progresso da compilacao.
pub(crate) fn crates() -> usize { fs::read_to_string(engine().join("Cargo.lock")).map(|s| s.matches("[[package]]").count()).unwrap_or(500) }
fn copy(from: &Path, to: &Path) -> Result<(), String> { sync(from, to, false).map(|_| ()) }

/// Quanto o [`sync`] fez: arquivos copiados, mantidos (iguais) e apagados.
#[derive(Default, Debug, PartialEq)]
pub(crate) struct Synced { pub copied: usize, pub kept: usize, pub removed: usize }

/// Copia `from` para `to` so com o que mudou (tamanho ou data diferentes); a copia leva a data do
/// original, entao o proximo build reconhece o arquivo igual sem ler o conteudo. Com `prune`, apaga
/// em `to` o que nao existe mais em `from`. Projeto grande: o 2o build nao copia de novo o jogo todo.
pub(crate) fn sync(from: &Path, to: &Path, prune: bool) -> Result<Synced, String> { sync_with(from, to, prune, &Default::default()) }
/// Like `sync`, but with what crate::textures made: each file in `swap.files` goes in its ready version (a KTX2 at the path of a
/// PNG takes Bevy's `.meta` with it), and each folder gets its `swap.extra`.
pub(crate) fn sync_with(from: &Path, to: &Path, prune: bool, swap: &crate::textures::Swap) -> Result<Synced, String> {
    let mut n = Synced::default();
    sync_in(from, to, prune, swap, &mut n, None)?;
    Ok(n)
}
/// `pick`: o filtro do app e o caminho de `from` no projeto (arquivo que o app nao leva nao e copiado e o `prune` tira).
fn sync_in(from: &Path, to: &Path, prune: bool, swap: &crate::textures::Swap, n: &mut Synced, pick: Option<(&Pick, &str)>) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    let mut seen = std::collections::HashSet::new();
    for e in fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))?.flatten() {
        let name = e.file_name();
        if name.to_string_lossy().starts_with('.') { continue; }
        let (src, dst) = (e.path(), to.join(&name));
        // Caminho vazio na troca = fica de fora (pasta de um pacote extra): nao copia e o `prune` tira o que sobrou.
        if swap.files.get(&src).is_some_and(|c| c.as_os_str().is_empty()) { continue; }
        let Ok(meta) = fs::metadata(&src) else { continue };
        let rel = pick.map(|(_, r)| format!("{r}/{}", name.to_string_lossy()));
        if let (Some((p, _)), Some(r)) = (pick, &rel) && !p.keep(r, meta.is_dir()) { continue; }
        seen.insert(name.clone());
        if meta.is_dir() {
            if dst.is_file() { let _ = fs::remove_file(&dst); }
            sync_in(&src, &dst, prune, swap, n, pick.zip(rel.as_deref()).map(|((p, _), r)| (p, r)))?;
            continue;
        }
        // The ready file goes in the place of the original, with its own date: made again = copied again, even when the
        // original did not change (a model whose .bin did). An image also takes the .meta that says "read as KTX2".
        let (from_file, meta) = match swap.files.get(&src) {
            Some(c) => {
                if crate::textures::is_image(&name.to_string_lossy()) && c.extension().is_some_and(|e| e == "ktx2") {
                    let mut m = name.clone();
                    m.push(".meta");
                    let meta_file = to.join(&m);
                    seen.insert(m);
                    let want = forja_core::texture::meta(true);
                    if fs::read_to_string(&meta_file).ok().as_deref() != Some(want.as_str()) { fs::write(&meta_file, want).map_err(|e| e.to_string())?; }
                }
                (c.clone(), fs::metadata(c).map_err(|e| format!("{}: {e}", c.display()))?)
            }
            None => (src.clone(), meta),
        };
        copy_new(&from_file, &meta, &dst, n)?;
    }
    for (name, c) in swap.extra.get(from).into_iter().flatten() {
        seen.insert(name.into());
        copy_new(c, &fs::metadata(c).map_err(|e| format!("{}: {e}", c.display()))?, &to.join(name), n)?;
    }
    if prune {
        for e in fs::read_dir(to).map_err(|e| e.to_string())?.flatten() {
            if seen.contains(&e.file_name()) { continue; }
            let p = e.path();
            let gone = if p.is_dir() { fs::remove_dir_all(&p) } else { fs::remove_file(&p) };
            if gone.is_ok() { n.removed += 1; }
        }
    }
    Ok(())
}
/// Copies a file when the copy there has another size or date, and gives the copy the date of the file.
fn copy_new(from: &Path, meta: &fs::Metadata, to: &Path, n: &mut Synced) -> Result<(), String> {
    let same = to.symlink_metadata().ok().is_some_and(|d| d.is_file() && d.len() == meta.len() && d.modified().ok() == meta.modified().ok());
    if same { n.kept += 1; return Ok(()); }
    if to.is_dir() { let _ = fs::remove_dir_all(to); }
    fs::copy(from, to).map_err(|e| format!("{}: {e}", from.display()))?;
    if let Ok(t) = meta.modified() && let Ok(f) = fs::File::options().write(true).open(to) { let _ = f.set_modified(t); }
    n.copied += 1;
    Ok(())
}
/// Pastas do projeto que nunca vao para o app, alem das ocultas (.forja, .git): saidas de build e as do Forja que o
/// jogo nao le (pagina da loja; codigo nativo, que entra pelo Gradle).
const NOT_GAME: [&str; 6] = ["target", "dist", "build", "node_modules", forja_core::store::DIR, "native"];
/// Arquivos de origem que o jogo nao le: desenho, pintura de textura e modelagem. E os `.meta` que outro motor deixou ao
/// lado das imagens: o Bevy leria como dele, e a imagem nao abriria no app.
const SOURCE_FILES: [&str; 24] = ["meta", "psd", "psb", "kra", "xcf", "ai", "sketch", "fig", "aseprite", "ase", "spp", "sbs", "sbsar",
    "blend", "blend1", "max", "ma", "mb", "fbx", "ztl", "zpr", "c4d", "3ds", "sculta"];

/// O que vai para o app (celular e computador), como no Unity: toda pasta do projeto, menos as ocultas, as de
/// NOT_GAME e o `build.exclude` do forja.json, e nenhum arquivo de origem. Scripts pedem caminhos em texto
/// (`set_image("textures/...")`) que o build nao enxerga: por isso vai a pasta inteira, e nao so o que as cenas citam.
pub(crate) struct Pick { build: forja_core::BuildSettings }
impl Pick {
    pub(crate) fn of(root: &Path) -> Pick { Pick { build: ops::load_project(root).map(|p| p.build).unwrap_or_default() } }
    /// As pastas de primeiro nivel que o app leva, em ordem.
    pub(crate) fn dirs(&self, root: &Path) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(root).into_iter().flatten().flatten().filter(|e| e.path().is_dir())
            .map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| self.keep(n, true)).collect();
        v.sort();
        v
    }
    /// O arquivo ou pasta (caminho no projeto, com /) vai para o app.
    pub(crate) fn keep(&self, rel: &str, dir: bool) -> bool {
        let name = rel.rsplit('/').next().unwrap_or(rel);
        if name.starts_with('.') || (!rel.contains('/') && dir && NOT_GAME.contains(&name)) { return false; }
        if !dir && name.rsplit_once('.').is_some_and(|(_, x)| SOURCE_FILES.iter().any(|s| s.eq_ignore_ascii_case(x))) { return false; }
        !self.build.excludes(rel)
    }
}

/// Notices of the libraries inside every game (LICENSING.md), made by scripts/notices.py. Goes to the app's assets/.
pub(crate) const NOTICES: &str = "THIRD_PARTY_NOTICES.txt";
pub(crate) fn notices() -> PathBuf { engine().join("assets").join(NOTICES) }

/// Sincroniza em vez de apagar e copiar tudo: no projeto grande, so o que mudou e copiado.
pub(crate) fn assets(root: &Path, to: &Path, swap: &crate::textures::Swap) -> Result<Synced, String> {
    let pick = Pick::of(root);
    let dirs = pick.dirs(root);
    fs::create_dir_all(to).map_err(|e| e.to_string())?;
    // O que nao e mais pasta do app (pasta apagada no projeto ou tirada pelo build.exclude) sai do app.
    for e in fs::read_dir(to).map_err(|e| e.to_string())?.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if n != "forja.json" && n != NOTICES && !(e.path().is_dir() && dirs.contains(&n)) {
            let _ = if e.path().is_dir() { fs::remove_dir_all(e.path()) } else { fs::remove_file(e.path()) };
        }
    }
    let mut total = Synced::default();
    for d in &dirs { sync_in(&root.join(d), &to.join(d), true, swap, &mut total, Some((&pick, d)))?; }
    // Same content, same file and date: the quick build replaces in the APK only what changed (crate::quick).
    let put = |from: &Path, name: &str| { let (b, to) = (fs::read(from)?, to.join(name)); if fs::read(&to).is_ok_and(|x| x == b) { Ok(()) } else { fs::write(to, b) } };
    put(&root.join("forja.json"), "forja.json").map_err(|e| e.to_string())?;
    let from = notices();
    put(&from, NOTICES).map_err(|e| format!("The license notices that go inside the game were not copied from {} ({e}). Install Forja again, or run python3 scripts/notices.py in its source folder.", from.display()))?;
    Ok(total)
}

/// Quanto cada pasta do app soma, da maior para a menor, para o log do build: ninguem leva lixo sem perceber.
pub(crate) fn folders_line(app_assets: &Path) -> String {
    let mut v: Vec<(String, u64)> = fs::read_dir(app_assets).into_iter().flatten().flatten().filter(|e| e.path().is_dir())
        .map(|e| (e.file_name().to_string_lossy().to_string(), size(&e.path()))).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let parts: Vec<String> = v.iter().map(|(n, b)| format!("{n} {:.1} MB", *b as f64 / 1_048_576.0)).collect();
    format!("folders in the app: {}", parts.join(", "))
}

/// Pacotes extras do AAB (android.asset_packs): um modulo do Gradle por pacote, com as pastas dele em
/// <pacote>/src/main/assets, e as mesmas pastas fora do app base (marcadas em `swap` com caminho vazio).
fn asset_packs(root: &Path, p: &Project, g: &Path, swap: &mut crate::textures::Swap, f: &mut Feed) -> Result<(), String> {
    let packs = &p.android.asset_packs;
    let mut total = 0u64;
    let mut settings = fs::read_to_string(g.join("settings.gradle")).map_err(|e| e.to_string())?;
    for pk in packs {
        let m = g.join(&pk.name);
        fs::create_dir_all(&m).map_err(|e| e.to_string())?;
        fs::write(m.join("build.gradle"), crate::native::asset_pack_gradle(pk)).map_err(|e| e.to_string())?;
        let mut n = Synced::default();
        for d in &pk.folders {
            let d = d.trim_end_matches('/');
            let s = sync_with(&root.join(d), &m.join("src/main/assets").join(d), true, swap)?;
            (n.copied, n.kept) = (n.copied + s.copied, n.kept + s.kept);
        }
        settings += &format!("include ':{}'\n", pk.name);
        let b = forja_core::native::folder_bytes(&m.join("src/main/assets"));
        total += b;
        f.line(&format!("extra pack '{}' ({}): {:.1} MB, {} files copied, {} unchanged", pk.name, pk.mode.gradle(), b as f64 / 1048576.0, n.copied, n.kept));
    }
    if !packs.is_empty() { f.line(&format!("Extra packs: {}, {:.1} MB in total", packs.len(), total as f64 / 1048576.0)); }
    for w in forja_core::native::pack_warnings(root, packs) { f.line(&format!("warning: {w}")); }
    for pk in packs { for d in &pk.folders { swap.files.insert(root.join(d.trim_end_matches('/')), PathBuf::new()); } }
    fs::write(g.join("settings.gradle"), settings).map_err(|e| e.to_string())
}

/// Textures in ASTC (crate::textures), unless forja.json turns it off (android.compress_textures), and compact models
/// (build.compress_models, build.auto_lod).
fn textures(root: &Path, p: &Project, f: &mut Feed) -> Result<crate::textures::Swap, String> { textures_if(root, Card::Phone, p, p.android.compress_textures, f) }
/// The same for the iPhone (ios.compress_textures): the video card of every iPhone (Apple A8 or newer) reads ASTC. And for
/// computers (build.compress_textures), in the format of `card`.
pub(crate) fn textures_if(root: &Path, card: Card, p: &Project, compress_textures: bool, f: &mut Feed) -> Result<crate::textures::Swap, String> {
    let want = BuildSettings { compress_textures, ..p.build.clone() };
    if !want.ready() { return Ok(Default::default()); }
    let (swap, r) = crate::textures::prepare(root, card, &want, &mut crate::textures::progress(|l| f.line(l)))?;
    for w in &r.warnings { f.line(&format!("warning: {w}")); }
    if r.textures + r.light > 0 { f.line(&r.line()); }
    Ok(swap)
}

pub fn build(root: &Path, t: Target) -> Result<Value, String> { build_with(root, t, &mut |_| {}) }

/// Como `build`, mas avisa cada etapa, o progresso e as linhas do log por `on` enquanto compila.
/// O resultado sempre traz `log` (arquivo com o log inteiro) e, se falhar, `stage` e `error`.
pub fn build_with(root: &Path, t: Target, on: &mut dyn FnMut(Value)) -> Result<Value, String> {
    let started = std::time::Instant::now();
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let log = root.join(".forja/build.log");
    let _ = fs::create_dir_all(root.join(".forja"));
    let mut f = Feed { on, log: fs::File::create(&log).ok(), stage: "validate", last: 0.0, marks: vec![] };
    f.stage("validate", "Checking scenes and scripts", 0.0);
    let release = t == Target::AndroidRelease;
    // Nada mudou desde o ultimo build (projeto, motor, icone, forja.json, chave): o mesmo arquivo, na hora.
    if matches!(t, Target::Android | Target::AndroidRelease) && !crate::prebuilt::on() && let Ok(p) = ops::load_project(&root).map(|p| auto_permissions(&root, p)) && let Some(out) = crate::quick::unchanged(&root, &p, release) {
        f.line("nothing changed since the last build: same file, no new compile or packaging");
        f.stage("done", "Done", 1.0);
        let mut v = android_result(&p, &out, release);
        v["unchanged"] = json!(true);
        v["log"] = json!(log);
        v["ms"] = f.times();
        return Ok(v);
    }
    let c = crate::api::check(&root)?;
    if c["ok"] != true { return Ok(json!({"ok": false, "stage": "validate", "issues": c["scenes"], "log": log})); }
    let p = ops::load_project(&root)?;
    let pi = project::check(&root, &p);
    let p = auto_permissions(&root, p);
    if !pi.is_empty() { return Ok(json!({"ok": false, "stage": "validate", "issues": pi, "log": log})); }
    // So arquivos do jogo e/ou o motor mudaram: troca so isso dentro do APK, sem Gradle.
    if t == Target::Android {
        match crate::quick::plan(&root, &p) {
            Ok(plan) => match quick_apk(&root, &p, &plan, &mut f) {
                Ok(mut v) => { f.stage("done", "Done", 1.0); v["log"] = json!(log); v["ms"] = f.times(); return Ok(v); }
                Err(e) => f.line(&format!("fast path did not work ({e}); building with Gradle")),
            },
            Err(why) => f.line(&format!("building with Gradle: {why}")),
        }
    }
    // Falta de ferramenta vira lista com o conserto, e nao um erro do cargo ou do Gradle no meio do build.
    f.stage("environment", "Checking the tools on this computer", 0.05);
    // With the engine ready (crate::prebuilt), it has to match this app, and what only compiles it is not asked for.
    let mut missing = crate::prebuilt::problems(t, &p);
    missing.extend(crate::prebuilt::still_missing(&crate::doctor::report(Some(t))["missing"], crate::prebuilt::on()));
    if !missing.is_empty() { return Ok(json!({"ok": false, "stage": "environment", "issues": missing, "log": log})); }
    let r = match t {
        Target::IosSimulator => ios(&root, &p, &mut f),
        Target::IosRelease => ios_store(&root, &p, &mut f),
        Target::Android => android(&root, &p, &mut f, false),
        Target::AndroidRelease => android(&root, &p, &mut f, true),
        Target::Mac | Target::Windows | Target::Linux | Target::Web => crate::desktop::build(&root, &p, t, &mut f),
    };
    match r {
        Ok(mut v) => {
            // Tempo e tamanho de cada build ficam no log (U10: comparar os alvos).
            if v["ok"] == true { f.line(&format!("built in {:.1} s, {:.1} MB", started.elapsed().as_secs_f64(), v["bytes"].as_f64().unwrap_or(0.0) / 1048576.0)); f.stage("done", "Done", 1.0); }
            v["log"] = json!(log); v["ms"] = f.times(); Ok(v)
        }
        Err(e) => { f.line(&e); Ok(json!({"ok": false, "stage": f.stage, "error": e, "log": log})) }
    }
}

fn ios(root: &Path, p: &Project, f: &mut Feed) -> Result<Value, String> {
    const T: &str = "aarch64-apple-ios-sim";
    let uses = script_uses(root);
    let p = &crate::iphone_packs::in_simulator(p);
    if let Some(problem) = crate::iphone::problem(root, p)? { return Ok(json!({"ok": false, "stage": "environment", "issues": [problem]})); }
    let phone = crate::iphone::build(root, p, &uses, true, f, (0.08, 0.20))?;
    f.stage("compile", "Compiling the game for iOS (the first time takes a few minutes)", 0.20);
    // O simulador e so para teste: leva o modo de desenvolvimento ("Ver no celular").
    exec(in_engine(Command::new("cargo").args(["build", "--release", "--target", T, "-p", "forja_player", "--bin", "forja_player", "--features", "dev"])),
        "compile for iOS", f, (0.20, 0.85), "Compiling ", crates())?;
    f.stage("package", "Packaging the app with the game files", 0.85);
    // Sem apagar o app inteiro: os arquivos do jogo so sao copiados se mudaram (projeto grande).
    let app = root.join(".forja/ios/Game.app");
    fs::create_dir_all(&app).map_err(|e| e.to_string())?;
    fs::copy(target_dir().join(T).join("release/forja_player"), app.join("Game")).map_err(|e| e.to_string())?;
    let mut swap = textures_if(root, Card::Phone, p, p.ios.compress_textures, f)?;
    let packs = crate::iphone_packs::make(root, p, &mut swap, f)?;
    let a = assets(root, &app.join("assets"), &swap)?;
    crate::iphone_packs::place(packs.as_ref(), &app)?;
    f.line(&folders_line(&app.join("assets")));
    f.line(&format!("game files: {} copied, {} unchanged, {} deleted", a.copied, a.kept, a.removed));
    // Icones soltos + CFBundleIconFiles: o simulador aceita sem catalogo de assets (actool).
    let icons = [("AppIcon60x60@2x.png", 120), ("AppIcon60x60@3x.png", 180), ("AppIcon76x76@2x~ipad.png", 152)]
        .iter().all(|(n, s)| icon(root, p, *s, &app.join(n), f));
    let icons = if icons { "<key>CFBundleIcons</key><dict><key>CFBundlePrimaryIcon</key><dict><key>CFBundleIconFiles</key><array><string>AppIcon60x60</string></array></dict></dict>\n<key>CFBundleIcons~ipad</key><dict><key>CFBundlePrimaryIcon</key><dict><key>CFBundleIconFiles</key><array><string>AppIcon60x60</string><string>AppIcon76x76</string></array></dict></dict>" } else { "" };
    // Tela de abertura: o logo vai solto no app (UILaunchScreen > UIImageName). A cor de fundo pede o
    // catalogo de assets do projeto Xcode (fase 2).
    let splash = p.splash.as_ref().and_then(|s| s.image.as_ref());
    if let Some(img) = splash { fs::copy(root.join(img), app.join("forja_splash.png")).map_err(|e| e.to_string())?; } else { let _ = fs::remove_file(app.join("forja_splash.png")); }
    fs::write(app.join("Info.plist"), crate::native::ios_plist(p, code(p), icons, "iPhoneSimulator", splash.map(|_| "forja_splash.png"), &uses)).map_err(|e| e.to_string())?;
    crate::native::ios_localized(&app, p, &forja_core::lang::Langs::load(root, &p.main_language))?;
    crate::iphone::place(&phone, root, p, &app)?;
    f.stage("sign", "Signing for the simulator", 0.95);
    // What is inside comes first: the signature of the app covers it.
    exec(Command::new("codesign").args(["--force", "--sign", "-"]).arg(app.join("Frameworks/ForjaNative.framework")).arg(&app), "sign for the simulator", f, (0.95, 0.99), "", 1)?;
    let mut v = json!({"ok": true, "app": app, "bundle_id": p.bundle_id, "bytes": size(&app),
        "next": format!("xcrun simctl install booted '{}' && xcrun simctl launch booted {}", app.display(), p.bundle_id)});
    if let Some(l) = &packs { v["packs"] = crate::iphone_packs::result(root, l); }
    Ok(v)
}

/// .ipa da App Store (S3): o jogo compilado para o aparelho, sem o modo de desenvolvimento, icone no catalogo de
/// assets (actool, com o de 1024 sem transparencia), o perfil App Store dentro e assinado com o certificado de
/// distribuicao (crate::store::signing). Fica em .forja/ios/Game.ipa, onde o `forja store plan apple` procura.
/// Nao instala em aparelho nem envia: o envio e a acao build:upload_ipa do plano, com a aprovacao da pessoa.
fn ios_store(root: &Path, p: &Project, f: &mut Feed) -> Result<Value, String> {
    // Assinatura conferida antes de compilar: sem certificado ou perfil, minutos de build iam para o lixo.
    let st = forja_core::store::load(root);
    let signer = match crate::store::signing::ready(&crate::store::cred::Vault::from_env(), &st.settings.credential.apple, &p.bundle_id) {
        Ok(s) => s,
        Err(issues) => return Ok(json!({"ok": false, "stage": "environment", "issues": issues})),
    };
    let uses = script_uses(root);
    if let Some(problem) = crate::iphone::problem(root, p)? { return Ok(json!({"ok": false, "stage": "environment", "issues": [problem]})); }
    if p.services.login.apple && !signer.allows(crate::iphone::APPLE_SIGN_IN) { return Ok(json!({"ok": false, "stage": "environment", "issues": [crate::iphone::no_apple_sign_in(p)]})); }
    let phone = crate::iphone::build(root, p, &uses, false, f, (0.08, 0.20))?;
    f.stage("compile", crate::prebuilt::label("Compiling the game for iPhone (the first time takes a few minutes)"), 0.20);
    let stage = root.join(".forja/ios-store");
    let app = stage.join("Payload/Game.app");
    fs::create_dir_all(&app).map_err(|e| e.to_string())?;
    let game = app.join("Game");
    if crate::prebuilt::on() { crate::prebuilt::place(crate::prebuilt::Player::Iphone, p, &game, f)?; } else { compile_iphone(&p.ios.min_ios, &game, f)?; }
    f.stage("package", "Packaging the app with the game files", 0.80);
    let names = crate::iphone::names(&phone, root, p, &game, f)?;
    exec(Command::new("strip").arg(&game), "take the names of the functions out of the app", f, (0.82, 0.83), "", 1)?;
    let mut swap = textures_if(root, Card::Phone, p, p.ios.compress_textures, f)?;
    let packs = crate::iphone_packs::make(root, p, &mut swap, f)?;
    let a = assets(root, &app.join("assets"), &swap)?;
    crate::iphone_packs::place(packs.as_ref(), &app)?;
    f.line(&folders_line(&app.join("assets")));
    f.line(&format!("game files: {} copied, {} unchanged, {} deleted", a.copied, a.kept, a.removed));
    let icons = app_icon(root, p, &stage, &app, f)?;
    let splash = p.splash.as_ref().and_then(|s| s.image.as_ref());
    if let Some(img) = splash { fs::copy(root.join(img), app.join("forja_splash.png")).map_err(|e| e.to_string())?; } else { let _ = fs::remove_file(app.join("forja_splash.png")); }
    let plist = crate::native::ios_plist(p, code(p), &icons, "iPhoneOS", splash.map(|_| "forja_splash.png"), &uses);
    let at = plist.rfind("</dict></plist>").ok_or("Info.plist without an end")?;
    fs::write(app.join("Info.plist"), format!("{}{}{}", &plist[..at], toolchain_keys(), &plist[at..])).map_err(|e| e.to_string())?;
    crate::native::ios_localized(&app, p, &forja_core::lang::Langs::load(root, &p.main_language))?;
    crate::iphone::place(&phone, root, p, &app)?;
    f.stage("sign", "Signing with your App Store certificate", 0.92);
    signer.sign(&app, &p.bundle_id)?;
    f.line("signature checked (codesign --verify --strict)");
    // O .ipa e o Payload em zip. Apaga o anterior: o zip acrescentaria por cima.
    let ipa = root.join(".forja/ios/Game.ipa");
    fs::create_dir_all(ipa.parent().unwrap_or(root)).map_err(|e| e.to_string())?;
    let _ = fs::remove_file(&ipa);
    exec(Command::new("zip").args(["-qry", "-X"]).arg(&ipa).arg("Payload").current_dir(&stage), "make the .ipa", f, (0.96, 0.99), "", 1)?;
    let mut v = json!({"ok": true, "ipa": ipa, "bundle_id": p.bundle_id, "version": p.version, "build": code(p).to_string(), "bytes": size(&ipa), "app_bytes": size(&app),
        "next": "Run forja store plan apple: it lists build:upload_ipa, which sends this file only after you approve it. Forja does not publish on its own."});
    if let Some(n) = names { v["crash_names"] = n; }
    if let Some(l) = &packs { v["packs"] = crate::iphone_packs::result(root, l); }
    Ok(v)
}

/// Compiles the player of the App Store app into `to`, with the names of its functions: only the crash reports use them
/// (iphone::names), and `ios_store` takes them out of the app. Gives back the list of sources that Cargo wrote.
pub(crate) fn compile_iphone(min_ios: &str, to: &Path, f: &mut Feed) -> Result<PathBuf, String> {
    const T: &str = "aarch64-apple-ios";
    // O binario leva o mesmo iOS minimo do Info.plist (senao o rustc usa o 10.0).
    exec(in_engine(Command::new("cargo").args(["rustc", "--profile", profile(false), "--target", T, "-p", "forja_player", "--bin", "forja_player", "--", "-C", "strip=none"]).env("IPHONEOS_DEPLOYMENT_TARGET", min_ios)),
        "compile for iPhone", f, (0.20, 0.80), "Compiling ", crates())?;
    let out = target_dir().join(T).join(profile(false));
    if let Some(d) = to.parent() { fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    fs::copy(out.join("forja_player"), to).map_err(|e| e.to_string())?;
    Ok(out.join("forja_player.d"))
}

/// Icone do app no catalogo de assets (a App Store exige): um PNG de 1024 sem canal de transparencia, compilado pelo
/// actool. Devolve as chaves de icone que o actool pede para o Info.plist.
fn app_icon(root: &Path, p: &Project, stage: &Path, app: &Path, f: &mut Feed) -> Result<String, String> {
    let set = stage.join("icon/Assets.xcassets/AppIcon.appiconset");
    fs::create_dir_all(&set).map_err(|e| e.to_string())?;
    let big = stage.join("icon/icon-1024.png");
    if !icon(root, p, 1024, &big, f) { return Err("could not make the 1024 px app icon, which the App Store needs".into()); }
    let img = image::open(&big).map_err(|e| e.to_string())?;
    img.to_rgb8().save_with_format(set.join("icon-1024.png"), image::ImageFormat::Png).map_err(|e| e.to_string())?;
    fs::write(set.parent().unwrap_or(&set).join("Contents.json"), r#"{"info":{"author":"forja","version":1}}"#).map_err(|e| e.to_string())?;
    fs::write(set.join("Contents.json"), r#"{"images":[{"filename":"icon-1024.png","idiom":"universal","platform":"ios","size":"1024x1024"}],"info":{"author":"forja","version":1}}"#).map_err(|e| e.to_string())?;
    let partial = stage.join("icon/partial.plist");
    let mut c = Command::new("xcrun");
    c.arg("actool").arg(set.parent().unwrap_or(&set)).arg("--compile").arg(app).args(["--platform", "iphoneos", "--minimum-deployment-target", &p.ios.min_ios, "--app-icon", "AppIcon", "--output-format", "human-readable-text"])
        .arg("--output-partial-info-plist").arg(&partial);
    for d in &p.ios.devices { c.args(["--target-device", match d { forja_core::native::Device::Iphone => "iphone", forja_core::native::Device::Ipad => "ipad" }]); }
    exec(&mut c, "compile the app icon (actool)", f, (0.88, 0.90), "", 1)?;
    let t = fs::read_to_string(&partial).map_err(|e| format!("actool: {e}"))?;
    let (Some(a), Some(b)) = (t.find("<dict>"), t.rfind("</dict>")) else { return Err("actool did not say which icon keys to use".into()) };
    Ok(t[a + 6..b].trim().to_string())
}

/// Chaves que a Apple confere no envio: SDK, Xcode e Mac do build, e o processador de 64 bits.
fn toolchain_keys() -> String {
    let out = |c: &mut Command| c.output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    let sdk = out(Command::new("xcrun").args(["--sdk", "iphoneos", "--show-sdk-version"]));
    let sdk_build = out(Command::new("xcrun").args(["--sdk", "iphoneos", "--show-sdk-build-version"]));
    let x = out(Command::new("xcodebuild").arg("-version"));
    let mut l = x.lines();
    // "Xcode 16.2" vira "1620"; "Build version 16C5032a" vira "16C5032a".
    let n: Vec<u32> = l.next().unwrap_or("").trim_start_matches("Xcode ").split('.').map(|v| v.parse().unwrap_or(0)).collect();
    let xcode = format!("{}{}{}", n.first().copied().unwrap_or(0), n.get(1).copied().unwrap_or(0), n.get(2).copied().unwrap_or(0));
    let xcode = format!("{xcode:0<4}");
    let xbuild = l.next().unwrap_or("").trim_start_matches("Build version ").to_string();
    let mac = out(Command::new("sw_vers").arg("-buildVersion"));
    format!("<key>DTPlatformName</key><string>iphoneos</string>\n<key>DTPlatformVersion</key><string>{sdk}</string>\n<key>DTSDKName</key><string>iphoneos{sdk}</string>\n\
<key>DTSDKBuild</key><string>{sdk_build}</string>\n<key>DTPlatformBuild</key><string>{sdk_build}</string>\n<key>DTXcode</key><string>{xcode}</string>\n\
<key>DTXcodeBuild</key><string>{xbuild}</string>\n<key>DTCompiler</key><string>com.apple.compilers.llvm.clang.1_0</string>\n\
<key>BuildMachineOSBuild</key><string>{mac}</string>\n<key>UIRequiredDeviceCapabilities</key><array><string>arm64</string></array>\n")
}

fn android(root: &Path, p: &Project, f: &mut Feed, release: bool) -> Result<Value, String> {
    // A chave de envio e conferida antes de compilar: sem ela, o AAB nao serve para a Play.
    // FORJA_AAB_SEM_CHAVE=1: AAB sem assinatura, so para prova local (bundletool validate e --local-testing, com a
    // chave de debug do proprio bundletool). Nunca usa nem pede a chave de envio do dono; a Play recusa esse AAB.
    let unsigned = release && std::env::var_os("FORJA_AAB_SEM_CHAVE").is_some_and(|v| v == "1");
    let key = if release && !unsigned {
        match crate::signing::android(&p.bundle_id) { Ok(k) => Some(k), Err(issues) => return Ok(json!({"ok": false, "stage": "environment", "issues": issues})) }
    } else { None };
    f.stage("package", "Preparing the Android project with the game files", 0.08);
    let sdk = android_sdk();
    let java = java_home();
    let g = root.join(".forja/android");
    // O modelo do Android e copiado por cima (arquivos pequenos). Os arquivos do jogo, em
    // app/src/main/assets, ficam de um build para o outro e so o que mudou e copiado.
    copy(&engine().join("templates/android"), &g)?;
    let main = g.join("app/src/main");
    let icons = [("mdpi", 48), ("hdpi", 72), ("xhdpi", 96), ("xxhdpi", 144), ("xxxhdpi", 192)]
        .iter().all(|(d, s)| icon(root, p, *s, &main.join(format!("res/mipmap-{d}/ic_launcher.png")), f));
    // Manifesto, Gradle e recursos saem do forja.json (versoes, arquiteturas, permissoes, links,
    // bibliotecas, nomes por idioma, tela de abertura): crates/forja_cli/src/native.rs.
    let read = |f: &Path| fs::read_to_string(f).map_err(|e| format!("{}: {e}", f.display()));
    let (gradle_file, gradle_root) = (g.join("app/build.gradle"), g.join("build.gradle"));
    let uses = script_uses(root);
    // Pacotes extras so existem no AAB: no APK de teste (assembleDebug) os arquivos ficam no app.
    let mut pg = p.clone();
    if !release { pg.android.asset_packs.clear(); }
    fs::write(&gradle_file, crate::native::android_gradle(&read(&gradle_file)?, &pg, code(p), &uses)).map_err(|e| e.to_string())?;
    fs::write(&gradle_root, crate::native::android_plugins(&read(&gradle_root)?, p, true)).map_err(|e| e.to_string())?;
    if let Some(problem) = services(root, p, &uses, &g, f)? { return Ok(json!({"ok": false, "stage": "environment", "issues": [problem]})); }
    // Pacotes que chegam depois: o lado Java da biblioteca da Play so entra junto com ela.
    let packs_java = main.join("java/com/forja/player/ForjaPacks.java");
    if crate::native::later_packs(&pg) { fs::copy(engine().join("templates/android-packs/ForjaPacks.java"), &packs_java).map_err(|e| format!("ForjaPacks.java: {e}"))?; } else { let _ = fs::remove_file(&packs_java); }
    fs::write(main.join("AndroidManifest.xml"), crate::native::android_manifest(p, icons, &uses)).map_err(|e| e.to_string())?;
    // share() com imagem: o FileProvider do manifesto entrega a copia do cache a outro app.
    let paths = main.join("res/xml/forja_files.xml");
    if uses.share {
        fs::create_dir_all(paths.parent().unwrap()).map_err(|e| e.to_string())?;
        fs::write(&paths, "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<paths>\n    <cache-path name=\"share\" path=\"forja_share/\" />\n</paths>\n").map_err(|e| e.to_string())?;
    } else { let _ = fs::remove_file(&paths); }
    crate::native::android_resources(root, p, &main.join("res"), icons)?;
    // Saida de emergencia: native/android do projeto vai por cima do que o Forja gerou.
    if root.join("native/android").is_dir() {
        let n = sync(&root.join("native/android"), &g, false)?;
        f.line(&format!("native/android: {} files placed over what Forja generated", n.copied + n.kept));
    }
    let mut swap = textures(root, p, f)?;
    if release { asset_packs(root, p, &g, &mut swap, f)?; }
    let a = assets(root, &main.join("assets"), &swap)?;
    f.line(&folders_line(&main.join("assets")));
    f.line(&format!("game files: {} copied, {} unchanged, {} deleted", a.copied, a.kept, a.removed));
    // O APK de teste leva o modo de desenvolvimento ("Ver no celular"), que precisa de rede local.
    // O AAB da loja nao leva nenhum dos dois.
    if !release {
        let dbg = main.parent().unwrap_or(&main).join("debug");
        fs::create_dir_all(&dbg).map_err(|e| e.to_string())?;
        fs::write(dbg.join("AndroidManifest.xml"), DEBUG_MANIFEST).map_err(|e| e.to_string())?;
    }
    // Cada arquitetura pede o alvo do Rust instalado; falta vira problema com o conserto, antes de compilar.
    let installed = Command::new("rustup").args(["target", "list", "--installed"]).current_dir(engine()).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    let missing: Vec<Value> = p.android.abis.iter().filter(|a| !installed.lines().any(|l| l.trim() == a.rust_target()))
        .map(|a| json!({"id": "rust_target", "label": format!("Rust target for {}", a.android()), "detail": "not installed", "fix": format!("rustup target add {}", a.rust_target())})).collect();
    if !missing.is_empty() && !installed.is_empty() && !crate::prebuilt::on() { return Ok(json!({"ok": false, "stage": "environment", "issues": missing})); }
    cargo_ndk(p, &main, release, f)?;
    // O Gradle reaproveita o APK anterior e deixa buracos no arquivo (165 MB no disco com 88 MB de
    // conteudo). Apagando antes, o tamanho mostrado e o real.
    let _ = fs::remove_dir_all(g.join("app/build/outputs/apk"));
    let mut gradle = Command::new("sh");
    // Daemon quente (fecha sozinho depois de 10 min parado: gradle.properties) e cache de configuracao.
    gradle.arg("gradlew").args(["--console=plain", if release { "bundleRelease" } else { "assembleDebug" }])
        .env("JAVA_HOME", java).env("ANDROID_HOME", &sdk).current_dir(&g);
    // Caminho e senhas da chave so pelo ambiente do Gradle: nao vao para arquivo nem para a linha de comando.
    if let Some(k) = &key {
        gradle.env("FORJA_KEYSTORE", &k.keystore).env("FORJA_KEY_ALIAS", &k.alias).env("FORJA_STORE_PASSWORD", &k.store_password).env("FORJA_KEY_PASSWORD", &k.key_password);
    }
    f.stage("gradle", if unsigned { "Building an unsigned AAB, for local testing only (Gradle)" } else if release { "Building the signed AAB for Google Play (Gradle)" } else { "Building the APK (Gradle)" }, 0.80);
    exec(&mut gradle, if release { "build the AAB" } else { "build the APK" }, f, (0.80, 0.98), "> Task ", 40)?;
    if release {
        let aab = g.join("app/build/outputs/bundle/release/app-release.aab");
        if !aab.is_file() { return Err("Gradle finished without making the AAB. Open the build log to see why".into()); }
        crate::quick::save(root, p, true, &main, &aab);
        let mut v = android_result(p, &aab, true);
        if unsigned { v["unsigned"] = json!(true); v["next"] = json!("Unsigned AAB: only for local testing with bundletool. Google Play does not accept it."); }
        return Ok(v);
    }
    let apk = g.join("app/build/outputs/apk/debug/app-debug.apk");
    if !apk.is_file() { return Err("Gradle finished without making the APK. Open the build log to see why".into()); }
    crate::quick::save(root, p, false, &main, &apk);
    Ok(android_result(p, &apk, false))
}

/// The Java side of the phone services that this game uses (crate::native::PARTS) and its Firebase file. The ones it doesn't
/// use leave the project. `Some` = something the person has to fix before the build.
fn services(root: &Path, p: &Project, uses: &Uses, g: &Path, f: &mut Feed) -> Result<Option<Value>, String> {
    let java = g.join("app/src/main/java/com/forja/player");
    let mut names = vec![];
    for part in &crate::native::PARTS {
        let file = format!("{}.java", part.java);
        if part.on(p, uses) {
            fs::copy(engine().join("templates/android-services").join(&file), java.join(&file)).map_err(|e| format!("{file}: {e}"))?;
            names.push(part.name);
        } else { let _ = fs::remove_file(java.join(&file)); }
    }
    if !names.is_empty() { f.line(&format!("phone services in the app: {}", names.join(", "))); }
    if p.services.firebase.messaging || p.services.push.remote { f.line("warning: notifications sent by a server (Firebase Cloud Messaging) don't work yet; the ones the game schedules with notify() do"); }
    let to = g.join("app/google-services.json");
    let Some(from) = crate::native::firebase(p) else { let _ = fs::remove_file(&to); return Ok(None) };
    let text = fs::read_to_string(root.join(from)).map_err(|e| format!("{from}: {e}"))?;
    let apps = crate::native::firebase_apps(&text);
    if !apps.contains(&p.bundle_id) {
        return Ok(Some(json!({"id": "firebase_file", "label": "Firebase file", "detail": if apps.is_empty() { format!("{from} has no Android app") } else { format!("{from} is for {}, not for {}", apps.join(", "), p.bundle_id) },
            "fix": format!("In the Firebase console, add an Android app with the package name {}, download google-services.json and put it in {from}", p.bundle_id)})));
    }
    fs::write(&to, text).map_err(|e| format!("{}: {e}", to.display()))?;
    Ok(None)
}

/// Resultado do APK ou do AAB. Permissoes e arquiteturas: a Play pergunta o motivo de cada permissao sensivel.
fn android_result(p: &Project, out: &Path, release: bool) -> Value {
    if release {
        return json!({"ok": true, "aab": out, "bundle_id": p.bundle_id, "version_code": code(p), "bytes": size(out), "permissions": permissions(p), "abis": abis(p),
            "next": "Upload the .aab in the Play Console (internal testing). Forja does not publish on its own."});
    }
    json!({"ok": true, "apk": out, "bundle_id": p.bundle_id, "bytes": size(out), "permissions": permissions(p), "abis": abis(p),
        "next": format!("adb install -r '{}' && adb shell monkey -p {} 1", out.display(), p.bundle_id)})
}

/// O motor de cada arquitetura em jniLibs: o pronto da release (crate::prebuilt) ou compilado do codigo (incremental: so o que mudou).
fn cargo_ndk(p: &Project, main: &Path, release: bool, f: &mut Feed) -> Result<(), String> {
    f.stage("compile", crate::prebuilt::label("Compiling the game for Android (the first time takes a few minutes)"), 0.10);
    let part = 0.70 / p.android.abis.len().max(1) as f64;
    for (i, a) in p.android.abis.iter().enumerate() {
        let lib = main.join("jniLibs").join(a.android()).join(crate::prebuilt::ANDROID_LIB);
        let from = 0.10 + part * i as f64;
        if crate::prebuilt::on() { crate::prebuilt::place(crate::prebuilt::Player::Android, p, &lib, f)?; } else { compile_android(*a, p.android.min_sdk, !release, &lib, f, (from, from + part))?; }
    }
    Ok(())
}
/// The Cargo profile of a player: the test app compiles faster (`release`), and the one of the stores is smaller (`phone`).
fn profile(dev: bool) -> &'static str { if dev { "release" } else { "phone" } }
/// Compiles the player of one Android processor into `to`. Gives back the list of sources that Cargo wrote.
pub(crate) fn compile_android(abi: forja_core::native::Abi, min_sdk: u32, dev: bool, to: &Path, f: &mut Feed, span: (f64, f64)) -> Result<PathBuf, String> {
    let sdk = android_sdk();
    let ndk = android_ndk(&sdk).ok_or("Android NDK not found. Run: forja doctor android")?;
    exec(Command::new("cargo").args(["ndk", "-t", abi.android(), "-P", &min_sdk.to_string(), "build", "--profile", profile(dev), "-p", "forja_player", "--lib"]).args(if dev { &["--features", "dev"][..] } else { &[][..] })
        .env("ANDROID_NDK_HOME", &ndk).env("ANDROID_HOME", &sdk).current_dir(engine()).env("CARGO_TARGET_DIR", target_dir()),
        "compile for Android", f, span, "Compiling ", crates())?;
    let out = target_dir().join(abi.rust_target()).join(profile(dev));
    let made = out.join(crate::prebuilt::ANDROID_LIB);
    // With its date: the quick build replaces in the APK only what changed.
    if let Some(d) = to.parent() { fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    copy_new(&made, &fs::metadata(&made).map_err(|e| format!("{}: {e}", made.display()))?, to, &mut Synced::default())?;
    Ok(out.join("libforja_player.d"))
}

/// APK de teste sem Gradle: arquivos do jogo sincronizados, motor recompilado so se mudou, e so o que
/// mudou trocado dentro do APK (crate::quick).
fn quick_apk(root: &Path, p: &Project, plan: &crate::quick::Plan, f: &mut Feed) -> Result<Value, String> {
    let main = root.join(".forja/android/app/src/main");
    f.stage("package", "Updating the game files", 0.08);
    let swap = textures(root, p, f)?;
    let a = assets(root, &main.join("assets"), &swap)?;
    f.line(&folders_line(&main.join("assets")));
    f.line(&format!("game files: {} copied, {} unchanged, {} deleted", a.copied, a.kept, a.removed));
    if plan.engine_changed { cargo_ndk(p, &main, false, f)?; }
    f.stage("sign", "Replacing what changed inside the APK and signing", 0.90);
    let d = crate::quick::patch(root, p, plan, &main)?;
    f.line(&format!("no Gradle: {} game files replaced{}", d["assets"], if d["engine"] == true { " and the engine" } else { "" }));
    let mut v = android_result(p, &plan.stamp.out, false);
    v["quick"] = d;
    Ok(v)
}
/// Scripts que usam a rede (`http_get`, `http_post`, `http_put`, `http_patch`, `http_delete`, `ws_connect`): sem a permissao INTERNET, o app
/// de verdade falha calado. Busca simples no texto dos .rhai (um comentario com o nome tambem conta,
/// o que so acrescenta uma permissao inofensiva).
/// O que os scripts pedem do aparelho: decide permissoes e partes do manifesto, sem a pessoa configurar nada.
#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Uses { pub net: bool, pub vibrate: bool, pub gallery: bool, pub share: bool, pub notify: bool, pub review: bool, pub audience: bool }
pub(crate) fn script_uses(root: &Path) -> Uses {
    fn scan(d: &Path, u: &mut Uses) {
        let Ok(rd) = fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() { scan(&p, u); continue; }
            if !p.extension().is_some_and(|x| x == "rhai") { continue; }
            let Ok(t) = fs::read_to_string(&p) else { continue };
            u.net |= ["http_get", "http_post", "http_put", "http_patch", "http_delete", "ws_connect"].iter().any(|n| t.contains(n));
            u.vibrate |= t.contains("vibrate(");
            u.gallery |= t.contains("save_image(");
            u.share |= t.contains("share(");
            u.notify |= ["notify(", "ask_push(", "on_push("].iter().any(|n| t.contains(n));
            u.review |= t.contains("ask_review(");
            u.audience |= t.contains("set_audience(");
        }
    }
    let mut u = Uses::default();
    scan(&root.join("scripts"), &mut u);
    u
}
/// Permissoes que o Forja poe sozinho, alem das do forja.json: INTERNET para a rede, VIBRATE para vibrar e
/// gravar na galeria (so no Android 8 e 9; o manifesto limita ao 9).
pub(crate) fn auto_permissions(root: &Path, mut p: Project) -> Project {
    let u = script_uses(root);
    for (on, name) in [(u.net, "INTERNET"), (u.vibrate, "VIBRATE"), (u.gallery, "WRITE_EXTERNAL_STORAGE"), (u.notify, "POST_NOTIFICATIONS")] {
        let full = crate::native::permission(name);
        if on && !p.android.permissions.iter().any(|x| crate::native::permission(x) == full) { p.android.permissions.push(name.into()); }
    }
    p
}
fn permissions(p: &Project) -> Vec<String> { let mut v: Vec<String> = p.android.permissions.iter().map(|x| crate::native::permission(x)).collect(); v.sort(); v.dedup(); v }
fn abis(p: &Project) -> Vec<&'static str> { p.android.abis.iter().map(|a| a.android()).collect() }
/// So no APK de teste: o modo de desenvolvimento conversa com o editor por 127.0.0.1 (adb reverse).
const DEBUG_MANIFEST: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <uses-permission android:name="android.permission.INTERNET" />
</manifest>
"#;
/// Numero de build (versionCode / CFBundleVersion) a partir da versao: 1.2.3 vira 1002003.
pub(crate) fn code(p: &Project) -> u32 { project::version_code(&p.version).unwrap_or(1) }
/// Icone do jogo (ou a bigorna da Forja, se o projeto nao tiver) no tamanho pedido. Feito em Rust
/// (crate image, filtro Lanczos3), sem o sips do macOS: o mesmo build roda no Linux do CI.
/// O padrao e o assets/icon-mobile.png: quadrado cheio e opaco, como o iPhone e o Android pedem
/// (o assets/icon.png do app de desktop tem cantos transparentes). Gerado por scripts/icon-mobile.swift.
/// Se nao der, o app sai com o icone padrao do sistema e o log avisa.
fn icon(root: &Path, p: &Project, px: u32, out: &Path, f: &mut Feed) -> bool {
    let src = p.icon.as_ref().map(|i| root.join(i)).unwrap_or_else(|| engine().join("assets/icon-mobile.png"));
    let _ = fs::create_dir_all(out.parent().unwrap_or(root));
    // Ja gerado de um icone que nao mudou depois: nao redimensiona de novo. O forja.json entra na
    // conta porque trocar de icone (outro arquivo, talvez mais antigo) muda o forja.json.
    let at = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
    if let (Some(o), Some(s), Some(j)) = (at(out), at(&src), at(&root.join("forja.json"))) && o >= s && o >= j { return true; }
    match resize_png(&src, px, out) {
        Ok(()) => true,
        Err(e) => { f.line(&format!("warning: could not make the {px}x{px} icon from {} ({e}); the app keeps the default icon", src.display())); false }
    }
}
/// PNG quadrado em `px` x `px`. Mantem o tipo de cor do original: icone sem transparencia continua
/// sem canal alfa (a App Store recusa alfa).
pub(crate) fn resize_png(src: &Path, px: u32, out: &Path) -> Result<(), String> {
    let img = image::ImageReader::open(src).map_err(|e| e.to_string())?.with_guessed_format().map_err(|e| e.to_string())?.decode().map_err(|e| e.to_string())?;
    img.resize_exact(px, px, image::imageops::FilterType::Lanczos3).save_with_format(out, image::ImageFormat::Png).map_err(|e| e.to_string())
}
pub(crate) fn size(p: &Path) -> u64 {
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
    /// The installed Forja.app finds the engine source it carries (Contents/Resources/engine), not the folder it was
    /// compiled in (0.2.0 built in a clean copy that was deleted afterwards: every build failed with os error 2).
    #[test]
    fn installed_app_uses_the_engine_it_carries() {
        let app = std::env::temp_dir().join(format!("forja-mobile-{}-app/Forja.app/Contents", std::process::id()));
        let _ = fs::remove_dir_all(&app);
        fs::create_dir_all(app.join("MacOS")).unwrap();
        let exe = app.join("MacOS/forja");
        assert_eq!(super::bundled_from(&exe), None, "no engine in the app: the source tree is used");
        fs::create_dir_all(app.join("Resources/engine")).unwrap();
        fs::write(app.join("Resources/engine/Cargo.toml"), "[workspace]").unwrap();
        assert_eq!(super::bundled_from(&exe), Some(app.join("Resources/engine")));
        let _ = fs::remove_dir_all(app.parent().unwrap().parent().unwrap());
    }
    /// O app leva toda pasta do projeto (as proprias tambem, como textures/ e fonts/), menos as ocultas, as de build, a
    /// da loja, os arquivos de origem e o build.exclude; a textura comprimida vale em qualquer pasta.
    #[test]
    fn app_takes_project_folders_but_not_excluded_ones() {
        let root = std::env::temp_dir().join(format!("forja-mobile-{}-pastas", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let files = ["shaders/agua.wgsl", "probes/main/sala.probe", "textures/cidade/rua.png", "textures/cidade/rua.psd", "fonts/titulo.ttf",
            "docs/notas.md", "art/raw/x.png", "art/ok.png", "store/screenshots/a.png", "target/lixo", "build/lixo", ".git/HEAD", "scripts/.tmp", "scripts/a.rhai", "scripts/b.bak"];
        for f in files { fs::create_dir_all(root.join(f).parent().unwrap()).unwrap(); fs::write(root.join(f), "x").unwrap(); }
        fs::write(root.join("forja.json"), r#"{"name": "T", "bundle_id": "com.t.t", "start_scene": "main", "build": {"exclude": ["docs", "art/raw", "*.bak"]}}"#).unwrap();
        let to = root.join(".forja/app");
        let ready = root.join("ready.ktx2");
        fs::write(&ready, "ktx").unwrap();
        let swap = crate::textures::Swap { files: [(root.join("textures/cidade/rua.png"), ready)].into(), ..Default::default() };
        super::assets(&root, &to, &swap).unwrap();
        let has = |f: &str| to.join(f).exists();
        for f in ["shaders/agua.wgsl", "probes/main/sala.probe", "textures/cidade/rua.png", "textures/cidade/rua.png.meta", "fonts/titulo.ttf", "art/ok.png", "scripts/a.rhai", "forja.json", super::NOTICES] { assert!(has(f), "{f} should be in the app"); }
        for f in ["textures/cidade/rua.psd", "docs", "art/raw", "store", "target", "build", ".git", "scripts/.tmp", "scripts/b.bak"] { assert!(!has(f), "{f} should stay out"); }
        assert_eq!(fs::read_to_string(to.join("textures/cidade/rua.png")).unwrap(), "ktx", "ASTC in any folder");
        let line = super::folders_line(&to);
        assert!(line.starts_with("folders in the app: ") && line.contains("textures 0.0 MB") && line.contains("fonts 0.0 MB") && !line.contains("docs"), "{line}");
        // Tirar mais uma pasta depois: o proximo build apaga do app; e o build rapido ve o mesmo conjunto.
        fs::write(root.join("forja.json"), r#"{"name": "T", "bundle_id": "com.t.t", "start_scene": "main", "build": {"exclude": ["docs", "art", "*.bak", "fonts"]}}"#).unwrap();
        super::assets(&root, &to, &swap).unwrap();
        assert!(!has("fonts") && !has("art") && has("textures/cidade/rua.png"));
        let quick: Vec<String> = crate::quick::assets(&root).into_keys().collect();
        assert!(quick.contains(&"assets/textures/cidade/rua.png".to_string()) && !quick.iter().any(|k| k.contains("fonts/") || k.ends_with(".psd") || k.contains("store/")), "{quick:?}");
        let _ = fs::remove_dir_all(&root);
    }

    use std::time::Instant;
    fn tmp(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("forja-sync-{}-{n}", std::process::id())); let _ = fs::remove_dir_all(&d); d }

    /// Mesmo resultado do sips (que o Forja usava antes): `cargo test -p forja_cli icone_igual_ao_sips -- --nocapture`.
    #[test]
    fn icone_igual_ao_sips() {
        let src = engine().join("assets/icon-mobile.png");
        let d = tmp("icone");
        fs::create_dir_all(&d).unwrap();
        for px in [192u32, 120] {
            let ours = d.join(format!("rust-{px}.png"));
            resize_png(&src, px, &ours).unwrap();
            let a = image::open(&ours).unwrap();
            assert_eq!((a.width(), a.height(), a.color().has_alpha()), (px, px, false), "quadrado e sem alfa, como o original");
            let theirs = d.join(format!("sips-{px}.png"));
            let n = px.to_string();
            let sips = Command::new("sips").args(["-s", "format", "png", "-z", &n, &n]).arg(&src).arg("--out").arg(&theirs).output();
            if !sips.is_ok_and(|o| o.status.success()) { eprintln!("sem sips (nao e macOS): so o tamanho foi conferido"); continue; }
            let (a, b) = (a.to_rgb8(), image::open(&theirs).unwrap().to_rgb8());
            let diffs: Vec<f64> = a.as_raw().iter().zip(b.as_raw()).map(|(x, y)| (*x as f64 - *y as f64).abs()).collect();
            let mean = diffs.iter().sum::<f64>() / diffs.len() as f64;
            let max = diffs.iter().cloned().fold(0.0, f64::max);
            let mse = diffs.iter().map(|d| d * d).sum::<f64>() / diffs.len() as f64;
            let psnr = 10.0 * (255.0f64 * 255.0 / mse.max(1e-9)).log10();
            eprintln!("{px}px: diferenca media {mean:.2}/255, maxima {max}/255, PSNR {psnr:.1} dB");
            assert!(mean < 2.0 && psnr > 35.0, "icone {px}px diferente demais do sips");
        }
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn sync_copia_so_o_que_mudou_e_apaga_o_que_saiu() {
        let (a, b) = (tmp("a"), tmp("b"));
        fs::create_dir_all(a.join("sub")).unwrap();
        fs::write(a.join("x.txt"), "um").unwrap();
        fs::write(a.join("sub/y.txt"), "dois").unwrap();
        fs::write(a.join(".oculto"), "nao vai").unwrap();
        assert_eq!(sync(&a, &b, true).unwrap(), Synced { copied: 2, kept: 0, removed: 0 });
        assert!(!b.join(".oculto").exists());
        // Nada mudou: nada e copiado.
        assert_eq!(sync(&a, &b, true).unwrap(), Synced { copied: 0, kept: 2, removed: 0 });
        // Muda um, apaga outro.
        std::thread::sleep(std::time::Duration::from_millis(20));
        fs::write(a.join("x.txt"), "um mudado").unwrap();
        fs::remove_file(a.join("sub/y.txt")).unwrap();
        assert_eq!(sync(&a, &b, true).unwrap(), Synced { copied: 1, kept: 0, removed: 1 });
        assert_eq!(fs::read_to_string(b.join("x.txt")).unwrap(), "um mudado");
        assert!(!b.join("sub/y.txt").exists());
        let _ = (fs::remove_dir_all(&a), fs::remove_dir_all(&b));
    }

    /// Projeto grande (60 cenas de ~200 KB, 200 scripts, 2000 imagens de 20 KB): o 2o build so
    /// confere as datas. `cargo test -p forja_cli sync_projeto_grande -- --nocapture` mostra os tempos.
    #[test]
    fn sync_troca_textura_pela_comprimida_com_meta() {
        let root = std::env::temp_dir().join(format!("forja-swap-{}", std::process::id()));
        let out = root.join("out");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("images")).unwrap();
        fs::write(root.join("images/a.png"), vec![1u8; 4000]).unwrap();
        fs::write(root.join("images/b.png"), vec![2u8; 100]).unwrap();
        fs::write(root.join("ready.ktx2"), vec![3u8; 500]).unwrap();
        // An image of a screen: its ready file is still a PNG.
        fs::write(root.join("images/c.jpg"), vec![4u8; 90]).unwrap();
        fs::write(root.join("ready.png"), vec![5u8; 80]).unwrap();
        let swap = crate::textures::Swap { files: [(root.join("images/a.png"), root.join("ready.ktx2")), (root.join("images/c.jpg"), root.join("ready.png"))].into(), extra: [(root.join("images"), [("only-in-the-app.ktx2".to_string(), root.join("ready.ktx2"))].into())].into(), lock: None };
        let n = sync_with(&root.join("images"), &out, true, &swap).unwrap();
        assert_eq!(n.copied, 4);
        assert_eq!((fs::read(out.join("c.jpg")).unwrap(), out.join("c.jpg.meta").exists()), (vec![5u8; 80], false));
        assert_eq!(fs::read(out.join("only-in-the-app.ktx2")).unwrap(), vec![3u8; 500], "an image taken out of a model");
        assert_eq!(fs::read(out.join("a.png")).unwrap(), vec![3u8; 500], "a comprimida no lugar do PNG");
        assert!(fs::read_to_string(out.join("a.png.meta")).unwrap().contains("Ktx2"));
        assert!(!out.join("b.png.meta").exists());
        // De novo: nada copia e o .meta nao e apagado como sobra.
        assert_eq!(sync_with(&root.join("images"), &out, true, &swap).unwrap(), Synced { copied: 0, kept: 4, removed: 0 });
        assert!(out.join("a.png.meta").is_file());
        // Sem a troca (compressao desligada), o PNG volta e o .meta sai.
        sync(&root.join("images"), &out, true).unwrap();
        assert_eq!(fs::read(out.join("a.png")).unwrap().len(), 4000);
        assert!(!out.join("a.png.meta").exists() && !out.join("only-in-the-app.ktx2").exists());
        let _ = fs::remove_dir_all(&root);
    }
    #[test]
    fn sync_projeto_grande() {
        let (root, out) = (tmp("grande"), tmp("grande-app"));
        for d in ["scenes", "scripts", "images"] { fs::create_dir_all(root.join(d)).unwrap(); }
        fs::write(root.join("forja.json"), "{}").unwrap();
        let cena = "x".repeat(200_000);
        let img = vec![7u8; 20_000];
        for i in 0..60 { fs::write(root.join(format!("scenes/c{i}.scene.json")), &cena).unwrap(); }
        for i in 0..200 { fs::write(root.join(format!("scripts/s{i}.rhai")), "fn on_update(dt) {}").unwrap(); }
        for i in 0..2000 { fs::write(root.join(format!("images/i{i}.png")), &img).unwrap(); }
        let t = Instant::now();
        let first = assets(&root, &out, &Default::default()).unwrap();
        let t1 = t.elapsed();
        let t = Instant::now();
        let second = assets(&root, &out, &Default::default()).unwrap();
        let t2 = t.elapsed();
        eprintln!("1o build: {first:?} em {t1:?}; 2o build: {second:?} em {t2:?}");
        assert_eq!(first.copied, 2260);
        assert_eq!(second, Synced { copied: 0, kept: 2260, removed: 0 });
        let _ = (fs::remove_dir_all(&root), fs::remove_dir_all(&out));
    }

    use super::*;

    #[test]
    fn newest_ndk_by_version() {
        let dirs = ["9.0.1", "28.2.13676358", "27.0.12077973"].map(PathBuf::from);
        assert_eq!(newest(dirs.into_iter()), Some(PathBuf::from("28.2.13676358")));
        assert_eq!(newest(std::iter::empty()), None);
    }

    /// With crash reports, the names of the engine and of the phone services stay next to the app, with the command that sends them.
    /// Without, there is nothing to send, and the ones of an earlier version leave.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_names_for_the_crash_reports_are_of_this_build() {
        let d = std::env::temp_dir().join(format!("forja-names-{}", std::process::id()));
        let zip = d.join(".forja/ios/Game.dSYMs.zip");
        for x in ["made/ForjaNative.framework.dSYM/Contents", ".forja/ios"] { fs::create_dir_all(d.join(x)).unwrap(); }
        for x in ["made/ForjaNative.framework.dSYM/Contents/Info.plist", ".forja/ios/Game.dSYMs.zip"] { fs::write(d.join(x), "x").unwrap(); }
        fs::copy("/usr/bin/true", d.join("Game")).unwrap();
        let mut p: Project = serde_json::from_value(json!({"name": "T", "bundle_id": "com.t.t", "start_scene": "main",
            "services": {"firebase": {"ios": "config/GoogleService-Info.plist", "crashlytics": true}}})).unwrap();
        let mut on = |_: Value| {};
        let mut f = Feed { on: &mut on, log: None, stage: "package", last: 0.0, marks: vec![] };
        let v = crate::iphone::names(&d.join("made"), &d, &p, &d.join("Game"), &mut f).unwrap().unwrap();
        let list = Command::new("unzip").arg("-l").arg(&zip).output().unwrap().stdout;
        let list = String::from_utf8_lossy(&list);
        for x in ["Game.dSYM/Contents/Resources/DWARF/Game", "ForjaNative.framework.dSYM/Contents/Info.plist"] { assert!(list.contains(x), "{x}\n{list}"); }
        let send = v["send"].as_str().unwrap();
        for x in ["made/upload-symbols' -gsp '", "config/GoogleService-Info.plist' -p ios '", "Game.dSYMs.zip'"] { assert!(send.contains(x), "{send}"); }
        p.services.firebase.crashlytics = false;
        assert_eq!(crate::iphone::names(&d.join("made"), &d, &p, &d.join("Game"), &mut f), Ok(None));
        assert!(!zip.exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn exec_streams_lines_progress_and_tail() {
        let mut ev = Vec::new();
        let mut on = |v: Value| ev.push(v);
        let mut f = Feed { on: &mut on, log: None, stage: "compile", last: 0.0, marks: vec![] };
        let ok = exec(Command::new("sh").args(["-c", "echo '   Compiling a'; echo '   Compiling b'"]), "t", &mut f, (0.0, 1.0), "Compiling ", 4);
        assert!(ok.is_ok());
        let err = exec(Command::new("sh").args(["-c", "echo fim >&2; exit 3"]), "build", &mut f, (0.0, 1.0), "x", 1).unwrap_err();
        assert!(err.starts_with("build failed") && err.contains("fim"), "{err}");
        let lines: Vec<_> = ev.iter().filter(|e| e["event"] == "log").map(|e| e["line"].as_str().unwrap().trim().to_string()).collect();
        assert_eq!(lines, ["Compiling a", "Compiling b", "fim"]);
        let prog: Vec<f64> = ev.iter().filter(|e| e["event"] == "progress").map(|e| e["progress"].as_f64().unwrap()).collect();
        assert_eq!(prog, [0.25, 0.5]);
    }
}
