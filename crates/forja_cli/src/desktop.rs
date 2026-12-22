//! Jogo para computador e Web (U10): app do Mac (.app), pasta do Windows (.exe) e do Linux, e a pagina Web
//! (WebAssembly). O Mac sai pronto neste Mac, so com o que ja vem nele (cargo, codesign, lipo, ditto).
//! Windows, Linux e Web esperam as ferramentas que o usuario aprovar (docs/BUILD_PIPELINE.md §13): ate la o
//! `forja doctor` diz o que falta e o build para antes de compilar, sem instalar nada.
use crate::{mobile::{self, Feed, Target, code, crates, engine, exec, size, target_dir}, textures::Card};
use forja_core::Project;
use image::{ImageFormat, RgbaImage, imageops::FilterType};
use serde_json::{Value, json};
use std::{fs, path::{Path, PathBuf}, process::Command};

/// Alvo do Rust de cada plataforma. Mac: o processador deste computador (Apple Silicon ou Intel).
pub(crate) fn rust_target(t: Target) -> &'static str {
    match t {
        Target::Windows => "x86_64-pc-windows-gnu",
        Target::Linux => "x86_64-unknown-linux-gnu",
        Target::Web => "wasm32-unknown-unknown",
        _ => MAC_HERE,
    }
}
const MAC_HERE: &str = if cfg!(target_arch = "aarch64") { "aarch64-apple-darwin" } else { "x86_64-apple-darwin" };
/// O outro processador do Mac. Com o alvo instalado, o app sai universal (Apple Silicon e Intel) pelo lipo.
pub(crate) const MAC_OTHER: &str = if cfg!(target_arch = "aarch64") { "x86_64-apple-darwin" } else { "aarch64-apple-darwin" };

/// Windows e Linux a partir de outro sistema: cargo-zigbuild, com o zig no lugar do linker.
pub(crate) fn cross(t: Target) -> bool {
    match t { Target::Windows => !cfg!(windows), Target::Linux => !cfg!(target_os = "linux"), _ => false }
}
/// Linker do Windows da alternativa (brew install mingw-w64), usado quando nao ha cargo-zigbuild.
pub(crate) const MINGW: &str = "x86_64-w64-mingw32-gcc";
pub(crate) fn has(cmd: &str, arg: &str) -> bool { Command::new(cmd).arg(arg).env("PATH", path()).output().is_ok_and(|o| o.status.success()) }
/// Windows de outro sistema com o mingw-w64 e sem o cargo-zigbuild: cargo build com o linker do mingw.
pub(crate) fn use_mingw(t: Target) -> bool { t == Target::Windows && cross(t) && !has("cargo-zigbuild", "--version") && has(MINGW, "--version") }
/// Bibliotecas do Linux para compilar fora dele (o som pede a libasound): pasta com os arquivos dos pacotes
/// de desenvolvimento do Debian, fora do projeto e sem instalar nada no sistema. FORJA_LINUX_SYSROOT troca o lugar.
pub(crate) fn linux_sysroot() -> PathBuf {
    std::env::var_os("FORJA_LINUX_SYSROOT").map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".forja/sysroot/linux-x86_64"))
}
/// Versao do wasm-bindgen do Cargo.lock: a ferramenta wasm-bindgen precisa ser exatamente a mesma.
pub(crate) fn wasm_bindgen_version() -> Option<String> {
    let lock = fs::read_to_string(engine().join("Cargo.lock")).ok()?;
    let at = lock.find("name = \"wasm-bindgen\"\nversion = \"")? + "name = \"wasm-bindgen\"\nversion = \"".len();
    Some(lock[at..].split('"').next()?.to_string())
}
/// Alvo do Rust instalado (sem deixar o rustup instalar sozinho).
pub(crate) fn installed(triple: &str) -> bool {
    Command::new("rustc").args(["--print", "target-libdir", "--target", triple]).current_dir(engine()).env("RUSTUP_AUTO_INSTALL", "0")
        .env("PATH", path()).output().ok().filter(|o| o.status.success())
        .is_some_and(|o| Path::new(String::from_utf8_lossy(&o.stdout).trim()).is_dir())
}
fn path() -> String { format!("{}:{}", PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".cargo/bin").display(), std::env::var("PATH").unwrap_or_default()) }

/// Nome de arquivo a partir do nome do jogo: sem barras, dois pontos e controles, sem ponto no comeco. Vazio vira Game.
pub(crate) fn file_name(name: &str) -> String {
    let s: String = name.chars().filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') && !c.is_control()).collect();
    let s = s.trim().trim_start_matches('.').trim().to_string();
    if s.is_empty() { "Game".into() } else { s }
}
/// Nome do programa no Linux: minusculas e hifens ("Meu Jogo!" vira meu-jogo).
pub(crate) fn slug(name: &str) -> String {
    let s: String = name.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
    let s = s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    if s.is_empty() { "game".into() } else { s }
}

pub(crate) fn build(root: &Path, p: &Project, t: Target, f: &mut Feed) -> Result<Value, String> {
    match t {
        Target::Mac => mac(root, p, f),
        Target::Web => web(root, p, f),
        _ => folder(root, p, t, f),
    }
}

/// Compila o jogador (sem o modo de teste) e devolve o executavel. Mac neste processador: sem --target, em
/// target/desktop.
fn compile(t: Target, triple: &str, f: &mut Feed, span: (f64, f64), icon: Option<&Path>) -> Result<PathBuf, String> {
    let here = t == Target::Mac && triple == MAC_HERE;
    let mut c = Command::new("cargo");
    // Recurso do .exe (windows_icon): o build.rs do forja_player liga no programa.
    if let Some(i) = icon { c.env("FORJA_WINDOWS_ICON", i); }
    let mingw = use_mingw(t);
    // Perfil desktop do Cargo.toml: menor (LTO fat, opt-level "s", panic abort) com o mesmo custo por quadro.
    c.arg(if cross(t) && !mingw { "zigbuild" } else { "build" }).args(["--profile", "desktop", "-p", "forja_player", "--bin", "forja_player"]).current_dir(engine()).env("CARGO_TARGET_DIR", target_dir());
    // Controle de videogame so no computador (na Web fica de fora).
    if t != Target::Web { c.args(["--features", "gamepad"]); }
    if mingw { c.env("CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER", MINGW); }
    if !here { c.args(["--target", triple]); }
    if t == Target::Linux && cross(t) {
        let s = linux_sysroot();
        let lib = s.join("usr/lib/x86_64-linux-gnu");
        c.env("PKG_CONFIG_ALLOW_CROSS", "1").env("PKG_CONFIG_SYSROOT_DIR", &s)
            .env("PKG_CONFIG_LIBDIR", format!("{}:{}", lib.join("pkgconfig").display(), s.join("usr/share/pkgconfig").display()))
            .env("CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS", format!("-L native={}", lib.display()));
    }
    let what = match t { Target::Windows => "compile for Windows", Target::Linux => "compile for Linux", Target::Web => "compile for the Web", _ => "compile for Mac" };
    exec(&mut c, what, f, span, "Compiling ", crates())?;
    let dir = if here { target_dir().join("desktop") } else { target_dir().join(triple).join("desktop") };
    let bin = dir.join(match t { Target::Windows => "forja_player.exe", Target::Web => "forja_player.wasm", _ => "forja_player" });
    if bin.is_file() { Ok(bin) } else { Err(format!("the compiler finished without making {}", bin.display())) }
}

/// Apaga em `dir` o que nao e `keep` (sobra de quando o jogo tinha outro nome).
fn clean_except(dir: &Path, keep: &[&str]) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        if keep.iter().any(|k| e.file_name() == *k) { continue; }
        let _ = if e.path().is_dir() { fs::remove_dir_all(e.path()) } else { fs::remove_file(e.path()) };
    }
}
/// `card`: computers get the textures ready for their video card (build.compress_textures) and compact models
/// (build.compress_models, build.auto_lod). A browser can be on a phone, and everything is downloaded: there they stay as they are.
fn game_files(root: &Path, p: &Project, card: Option<Card>, to: &Path, f: &mut Feed) -> Result<(), String> {
    let swap = match card { Some(c) => mobile::textures_if(root, c, p, p.build.compress_textures, f)?, None => Default::default() };
    let a = mobile::assets(root, to, &swap)?;
    f.line(&format!("game files: {} copied, {} unchanged, {} deleted", a.copied, a.kept, a.removed));
    f.line(&mobile::folders_line(to));
    Ok(())
}
/// Icone do projeto, ou o da Forja (assets/icon.png, ja no formato dos apps de computador).
fn icon_source(root: &Path, p: &Project) -> PathBuf { p.icon.as_ref().map(|i| root.join(i)).unwrap_or_else(|| engine().join("assets/icon.png")) }
/// Ja gerado de um icone (e de um forja.json) que nao mudou depois.
fn fresh(out: &Path, src: &Path, root: &Path) -> bool {
    let at = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
    matches!((at(out), at(src), at(&root.join("forja.json"))), (Some(o), Some(s), Some(j)) if o >= s && o >= j)
}
fn open_png(src: &Path) -> Result<image::DynamicImage, String> {
    image::ImageReader::open(src).map_err(|e| e.to_string())?.with_guessed_format().map_err(|e| e.to_string())?.decode().map_err(|e| e.to_string())
}

fn mac(root: &Path, p: &Project, f: &mut Feed) -> Result<Value, String> {
    if !cfg!(target_os = "macos") { return Err("the Mac app can only be built on a Mac".into()); }
    f.stage("compile", "Compiling the game for Mac (the first time takes a few minutes)", 0.10);
    let both = installed(MAC_OTHER);
    let mut bins = vec![compile(Target::Mac, MAC_HERE, f, (0.10, if both { 0.48 } else { 0.85 }), None)?];
    if both { bins.push(compile(Target::Mac, MAC_OTHER, f, (0.48, 0.85), None)?); }
    f.stage("package", "Packaging the Mac app with the game files", 0.85);
    let name = file_name(&p.name);
    let dir = root.join(".forja/mac");
    let bundle = format!("{name}.app");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    clean_except(&dir, &[&bundle]);
    let app = dir.join(&bundle);
    let (macos, res) = (app.join("Contents/MacOS"), app.join("Contents/Resources"));
    fs::create_dir_all(&macos).map_err(|e| e.to_string())?;
    fs::create_dir_all(&res).map_err(|e| e.to_string())?;
    clean_except(&macos, &[&name]);
    let exe = macos.join(&name);
    if bins.len() == 2 {
        let _ = fs::remove_file(&exe);
        exec(Command::new("lipo").arg("-create").arg("-output").arg(&exe).args(&bins), "join Apple Silicon and Intel", f, (0.86, 0.87), "", 1)?;
    } else {
        fs::copy(&bins[0], &exe).map_err(|e| format!("{}: {e}", bins[0].display()))?;
    }
    // Only for Apple's chips, the app can have the textures of phones. An Intel Mac reads BC7.
    game_files(root, p, Some(if both { Card::Computer } else { Card::here() }), &res.join("assets"), f)?;
    let icns = res.join("AppIcon.icns");
    let src = icon_source(root, p);
    let icon = fresh(&icns, &src, root) || match open_png(&src).map(mac_tile).and_then(|i| icns_file(&i)).and_then(|b| fs::write(&icns, b).map_err(|e| e.to_string())) {
        Ok(()) => true,
        Err(e) => { f.line(&format!("warning: could not make the Mac icon from {} ({e}); the app keeps the default icon", src.display())); let _ = fs::remove_file(&icns); false }
    };
    fs::write(app.join("Contents/Info.plist"), crate::native::mac_plist(p, code(p), &name, icon)).map_err(|e| e.to_string())?;
    crate::native::ios_localized(&res, p, &Default::default())?;
    // Assinatura "-" (so deste Mac): o Apple Silicon nao abre programa sem nenhuma. Nao usa certificado nem conta.
    f.stage("sign", "Signing for this Mac (no certificate)", 0.95);
    exec(Command::new("codesign").args(["--force", "--sign", "-"]).arg(&app), "sign the Mac app", f, (0.95, 0.99), "", 1)?;
    let archs: Vec<&str> = if both { vec!["arm64", "x86_64"] } else { vec![if MAC_HERE.starts_with("aarch64") { "arm64" } else { "x86_64" }] };
    Ok(json!({"ok": true, "app": app, "bundle_id": p.bundle_id, "bytes": size(&app), "archs": archs,
        "next": format!("open '{}'. It is signed only for this Mac: to give it to other people it needs a Developer ID signature and Apple notarization, which need an Apple account. Forja does not do that.", app.display())}))
}

/// Windows e Linux: pasta com o programa, os arquivos do jogo em assets/ ao lado (o jogador procura ali) e um
/// arquivo compactado para enviar. No Linux tambem o icone e o atalho .desktop.
fn folder(root: &Path, p: &Project, t: Target, f: &mut Feed) -> Result<Value, String> {
    let win = t == Target::Windows;
    let (os, label) = if win { ("windows", "Windows") } else { ("linux", "Linux") };
    f.stage("compile", &format!("Compiling the game for {label} (the first time takes a few minutes)"), 0.10);
    let icon = if win { windows_icon(root, p, f) } else { None };
    let bin = compile(t, rust_target(t), f, (0.10, 0.85), icon.as_deref())?;
    f.stage("package", &format!("Packaging the {label} game with the game files"), 0.85);
    let name = if win { file_name(&p.name) } else { slug(&p.name) };
    let base = root.join(".forja").join(os);
    let archive_name = if win { format!("{name}-windows.zip") } else { format!("{name}-linux.tar.gz") };
    fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    clean_except(&base, &[&name, &archive_name]);
    let dir = base.join(&name);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let exe_name = if win { format!("{name}.exe") } else { name.clone() };
    let mut keep = vec![exe_name.clone(), "assets".into()];
    let exe = dir.join(&exe_name);
    fs::copy(&bin, &exe).map_err(|e| format!("{}: {e}", bin.display()))?;
    game_files(root, p, Some(Card::Computer), &dir.join("assets"), f)?;
    if !win {
        let png = dir.join(format!("{name}.png"));
        let src = icon_source(root, p);
        let icon = fresh(&png, &src, root) || mobile::resize_png(&src, 256, &png).is_ok();
        fs::write(dir.join(format!("{name}.desktop")), crate::native::linux_desktop(p, &name, icon)).map_err(|e| e.to_string())?;
        keep.extend([format!("{name}.png"), format!("{name}.desktop")]);
    }
    clean_except(&dir, &keep.iter().map(String::as_str).collect::<Vec<_>>());
    let archive = base.join(&archive_name);
    let _ = fs::remove_file(&archive);
    let mut c = if !win { let mut c = Command::new("tar"); c.arg("-czf").arg(&archive).arg("-C").arg(&base).arg(&name); c }
        else if cfg!(target_os = "macos") { let mut c = Command::new("ditto"); c.args(["-c", "-k", "--keepParent"]).arg(&dir).arg(&archive); c }
        else if cfg!(windows) { let mut c = Command::new("tar"); c.arg("-a").arg("-cf").arg(&archive).arg("-C").arg(&base).arg(&name); c }
        else { let mut c = Command::new("zip"); c.arg("-qr").arg(&archive).arg(&name).current_dir(&base); c };
    exec(&mut c, "compress the game folder", f, (0.95, 0.99), "", 1)?;
    Ok(json!({"ok": true, "folder": dir, "exe": exe, "archive": archive, "bytes": size(&archive),
        "next": if win { "Send the .zip: on Windows, unzip it and open the .exe. Windows may warn that the program is not signed (More info > Run anyway)." }
            else { "Send the .tar.gz: on Linux, unpack it and open the program in the folder." }}))
}

/// Web: game.js e game_bg.wasm do wasm-bindgen, a pagina e os arquivos do jogo em assets/ (o navegador busca
/// cada um pelo endereco). O wasm-opt, se existir, deixa o download menor; sem ele, segue sem otimizar.
fn web(root: &Path, p: &Project, f: &mut Feed) -> Result<Value, String> {
    f.stage("compile", "Compiling the game for the Web (the first time takes a few minutes)", 0.10);
    let wasm = compile(Target::Web, rust_target(Target::Web), f, (0.10, 0.75), None)?;
    f.stage("package", "Packaging the web page with the game files", 0.75);
    let dir = root.join(".forja/web");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    clean_except(&dir, &["assets"]);
    exec(Command::new("wasm-bindgen").args(["--target", "web", "--no-typescript", "--out-name", "game", "--out-dir"]).arg(&dir).arg(&wasm).env("PATH", path()),
        "prepare the WebAssembly", f, (0.75, 0.85), "", 1)?;
    let bg = dir.join("game_bg.wasm");
    let before = size(&bg);
    let opt = Command::new("wasm-opt").args(["-Oz", "--all-features", "-o"]).arg(&bg).arg(&bg).env("PATH", path()).output();
    match opt {
        Ok(o) if o.status.success() => f.line(&format!("wasm-opt: {:.1} MB to {:.1} MB", before as f64 / 1048576.0, size(&bg) as f64 / 1048576.0)),
        Ok(_) => f.line("warning: wasm-opt failed; the page keeps the bigger file"),
        Err(_) => f.line("wasm-opt not found: the page works, only with a bigger download"),
    }
    game_files(root, p, None, &dir.join("assets"), f)?;
    // O navegador nao lista pastas: o runtime baixa os sons desta lista no comeco (forja_runtime/src/sound_web.rs).
    let sounds = sound_list(&dir.join("assets"));
    fs::write(dir.join("assets/_sounds.json"), serde_json::to_string(&sounds).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let src = icon_source(root, p);
    let icon = mobile::resize_png(&src, 192, &dir.join("icon.png")).is_ok();
    fs::write(dir.join("index.html"), crate::native::web_index(p, icon)).map_err(|e| e.to_string())?;
    Ok(json!({"ok": true, "folder": dir, "bytes": size(&dir),
        "next": format!("Put the folder on any web server. To try it here: python3 -m http.server 8000 -d '{}' and open http://localhost:8000 (opening index.html straight from the disk does not work).", dir.display())}))
}

/// Sons do jogo (.ogg, .oga, .wav) com o caminho dentro de assets/, em ordem.
pub(crate) fn sound_list(assets: &Path) -> Vec<String> {
    fn walk(d: &Path, base: &Path, out: &mut Vec<String>) {
        for e in fs::read_dir(d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() { walk(&p, base, out); continue; }
            let ext = p.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
            if matches!(ext.as_str(), "ogg" | "oga" | "wav") && let Ok(r) = p.strip_prefix(base) {
                out.push(r.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"));
            }
        }
    }
    let mut v = vec![];
    walk(assets, assets, &mut v);
    v.sort();
    v
}

/// Icone, nome e versao do .exe: icon.ico feito em Rust e o recurso compilado pelo `zig rc` num objeto COFF, que
/// serve para o zig e para o mingw (sem crate nova). So refaz o que mudou: o .exe so e ligado de novo quando o
/// icone ou o forja.json mudam. Sem o zig, o .exe sai com o icone padrao do Windows.
fn windows_icon(root: &Path, p: &Project, f: &mut Feed) -> Option<PathBuf> {
    let dir = root.join(".forja/windows-icon");
    let r = (|| -> Result<PathBuf, String> {
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let (ico, rc, out) = (dir.join("icon.ico"), dir.join("game.rc"), dir.join("game.o"));
        let src = icon_source(root, p);
        if !fresh(&ico, &src, root) { fs::write(&ico, ico_file(&open_png(&src)?.to_rgba8())?).map_err(|e| e.to_string())?; }
        let text = crate::native::windows_rc(p);
        if fs::read_to_string(&rc).ok().as_deref() != Some(text.as_str()) { fs::write(&rc, text).map_err(|e| e.to_string())?; }
        let at = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
        if matches!((at(&out), at(&rc), at(&ico)), (Some(o), Some(r), Some(i)) if o >= r && o >= i) { return Ok(out); }
        let o = Command::new("zig").args(["rc", "/:output-format", "coff", "/:target", "x86_64", "/fo"]).arg(&out).arg(&rc)
            .current_dir(&dir).env("PATH", path()).output().map_err(|e| format!("zig: {e}"))?;
        if !o.status.success() { let _ = fs::remove_file(&out); return Err(String::from_utf8_lossy(&o.stderr).trim().to_string()); }
        Ok(out)
    })();
    r.map_err(|e| f.line(&format!("warning: could not put the icon in the .exe ({e}); it keeps the default Windows icon"))).ok()
}

/// Arquivo .ico com as imagens em PNG (o Windows Vista+ le PNG em todos os tamanhos).
pub(crate) fn ico_file(img: &RgbaImage) -> Result<Vec<u8>, String> {
    const SIZES: [u32; 6] = [16, 24, 32, 48, 64, 256];
    let mut pngs = Vec::new();
    for px in SIZES {
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(image::imageops::resize(img, px, px, FilterType::Lanczos3))
            .write_to(&mut std::io::Cursor::new(&mut png), ImageFormat::Png).map_err(|e| e.to_string())?;
        pngs.push((px, png));
    }
    let mut out = vec![0, 0, 1, 0];
    out.extend_from_slice(&(SIZES.len() as u16).to_le_bytes());
    let mut at = 6 + 16 * SIZES.len() as u32;
    for (px, png) in &pngs {
        // 256 vira 0 no cabecalho (so cabe um byte).
        let b = (*px % 256) as u8;
        out.extend_from_slice(&[b, b, 0, 0, 1, 0, 32, 0]);
        out.extend_from_slice(&(png.len() as u32).to_le_bytes());
        out.extend_from_slice(&at.to_le_bytes());
        at += png.len() as u32;
    }
    for (_, png) in pngs { out.extend_from_slice(&png); }
    Ok(out)
}

/// Icone quadrado e cheio (o do celular) ganha a forma dos apps do Mac: 824 de 1024 pontos, cantos arredondados e
/// margem transparente. Icone que ja tem canto transparente (como o assets/icon.png da Forja) so muda de tamanho.
pub(crate) fn mac_tile(img: image::DynamicImage) -> RgbaImage {
    const N: u32 = 1024;
    const S: u32 = 824;
    const R: f32 = 185.0;
    let src = img.to_rgba8();
    if src.get_pixel(0, 0)[3] < 255 { return image::imageops::resize(&src, N, N, FilterType::Lanczos3); }
    let inner = image::imageops::resize(&src, S, S, FilterType::Lanczos3);
    let mut out = RgbaImage::new(N, N);
    let (h, off) = (S as f32 / 2.0, (N - S) / 2);
    for (x, y, px) in inner.enumerate_pixels() {
        // Distancia ate a borda do retangulo arredondado; meio ponto de rampa para a borda nao serrilhar.
        let (dx, dy) = ((x as f32 + 0.5 - h).abs() - (h - R), (y as f32 + 0.5 - h).abs() - (h - R));
        let d = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() + dx.max(dy).min(0.0) - R;
        let mut q = *px;
        q[3] = (q[3] as f32 * (0.5 - d).clamp(0.0, 1.0)).round() as u8;
        out.put_pixel(x + off, y + off, q);
    }
    out
}

/// Arquivo .icns com as imagens em PNG, de 16 a 1024 pontos (o macOS 10.7+ le PNG em todos esses tipos). Feito
/// em Rust, sem o iconutil: sai igual em qualquer computador.
pub(crate) fn icns_file(img: &RgbaImage) -> Result<Vec<u8>, String> {
    const TYPES: [(&[u8; 4], u32); 11] = [(b"icp4", 16), (b"icp5", 32), (b"icp6", 64), (b"ic07", 128), (b"ic08", 256), (b"ic09", 512),
        (b"ic10", 1024), (b"ic11", 32), (b"ic12", 64), (b"ic13", 256), (b"ic14", 512)];
    let mut body = Vec::new();
    for (kind, px) in TYPES {
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(image::imageops::resize(img, px, px, FilterType::Lanczos3))
            .write_to(&mut std::io::Cursor::new(&mut png), ImageFormat::Png).map_err(|e| e.to_string())?;
        body.extend_from_slice(kind);
        body.extend_from_slice(&(png.len() as u32 + 8).to_be_bytes());
        body.extend_from_slice(&png);
    }
    let mut out = b"icns".to_vec();
    out.extend_from_slice(&(body.len() as u32 + 8).to_be_bytes());
    out.extend_from_slice(&body);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_for_files() {
        assert_eq!(file_name("My Game: Part 2/3"), "My Game Part 23");
        assert_eq!(file_name("  ..hidden "), "hidden");
        assert_eq!(file_name("///"), "Game");
        assert_eq!(slug("Meu Jogo! Ação"), "meu-jogo-ação");
        assert_eq!(slug("--"), "game");
    }

    #[test]
    fn icns_has_every_size_as_png() {
        let tile = mac_tile(image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(64, 64, image::Rgb([200, 40, 40]))));
        assert_eq!((tile.width(), tile.height()), (1024, 1024));
        assert_eq!(tile.get_pixel(0, 0)[3], 0, "margem transparente");
        assert_eq!(tile.get_pixel(512, 512)[3], 255, "meio cheio");
        assert!(tile.get_pixel(100 + 4, 100 + 4)[3] < 40, "canto arredondado");
        let b = icns_file(&tile).unwrap();
        assert_eq!(&b[..4], b"icns");
        assert_eq!(u32::from_be_bytes(b[4..8].try_into().unwrap()) as usize, b.len());
        let (mut at, mut kinds) = (8, vec![]);
        while at < b.len() {
            let len = u32::from_be_bytes(b[at + 4..at + 8].try_into().unwrap()) as usize;
            assert_eq!(&b[at + 8..at + 12], b"\x89PNG");
            kinds.push(String::from_utf8_lossy(&b[at..at + 4]).to_string());
            at += len;
        }
        assert_eq!(at, b.len());
        assert_eq!(kinds, ["icp4", "icp5", "icp6", "ic07", "ic08", "ic09", "ic10", "ic11", "ic12", "ic13", "ic14"]);
        // Icone ja com canto transparente: fica como esta.
        let mut shaped = RgbaImage::from_pixel(32, 32, image::Rgba([1, 2, 3, 255]));
        shaped.put_pixel(0, 0, image::Rgba([0, 0, 0, 0]));
        assert_eq!(mac_tile(image::DynamicImage::ImageRgba8(shaped)).get_pixel(512, 512)[3], 255);
    }

    /// O .ico e o recurso do .exe; com o zig instalado, o `zig rc` compila o recurso num objeto COFF.
    #[test]
    fn windows_icon_resource() {
        let ico = ico_file(&RgbaImage::from_pixel(64, 64, image::Rgba([10, 20, 30, 255]))).unwrap();
        assert_eq!(&ico[..6], &[0, 0, 1, 0, 6, 0]);
        assert_eq!(ico[6 + 16 * 5], 0, "256 vira 0 no cabecalho");
        let first = u32::from_le_bytes(ico[18..22].try_into().unwrap()) as usize;
        assert_eq!(&ico[first..first + 4], b"\x89PNG");
        let d = std::env::temp_dir().join(format!("forja-winicon-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("icon.ico"), &ico).unwrap();
        let p: Project = serde_json::from_value(json!({"name": "My \"Game\"", "bundle_id": "com.test.game", "version": "1.2.3", "start_scene": "main"})).unwrap();
        let rc = crate::native::windows_rc(&p);
        assert!(rc.contains("FILEVERSION 1,2,3,0") && rc.contains("\"My \"\"Game\"\"\""), "{rc}");
        fs::write(d.join("game.rc"), rc).unwrap();
        let o = Command::new("zig").args(["rc", "/:output-format", "coff", "/:target", "x86_64", "/fo", "game.o", "game.rc"]).current_dir(&d).env("PATH", path()).output();
        match o {
            Ok(o) if o.status.success() => assert_eq!(&fs::read(d.join("game.o")).unwrap()[..2], &[0x64, 0x86], "objeto COFF x86_64"),
            Ok(o) => panic!("zig rc: {}", String::from_utf8_lossy(&o.stderr)),
            Err(_) => eprintln!("sem zig: so o .ico e o .rc foram conferidos"),
        }
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn web_sound_list() {
        let d = std::env::temp_dir().join(format!("forja-sounds-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("sounds/music")).unwrap();
        for f in ["sounds/hit.WAV", "sounds/music/theme.ogg", "sounds/readme.txt", "forja.json"] { fs::write(d.join(f), "x").unwrap(); }
        assert_eq!(sound_list(&d), ["sounds/hit.WAV", "sounds/music/theme.ogg"]);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn wasm_bindgen_matches_the_lock() {
        let v = wasm_bindgen_version().expect("wasm-bindgen no Cargo.lock");
        assert!(v.starts_with("0.2."), "{v}");
    }

    /// Desktop sem ferramenta: o build para no ambiente com a lista do conserto, sem compilar.
    #[test]
    fn missing_tools_stop_before_compiling() {
        for t in [Target::Windows, Target::Linux, Target::Web] {
            let r = crate::doctor::report(Some(t));
            if r["ok"] == true { continue; }
            let m = r["missing"].as_array().unwrap();
            assert!(!m.is_empty() && m.iter().all(|i| i["fix"].as_str().is_some_and(|f| !f.is_empty())), "{t:?}: {r}");
        }
    }
}
