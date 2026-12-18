//! Capturas e video de previa das lojas feitos jogando (peca S4): le `store/capture.json`, roda o jogo com o plano do
//! bot em cada aparelho e idioma (o mesmo `forja run`, no tamanho do aparelho, sem celular nem simulador) e grava em
//! `store/screenshots/<loja>/<aparelho>/<idioma>/01.png`. Com `frame`, a foto do jogo vai menor sobre um fundo, com a
//! legenda do catalogo de idiomas desenhada com a fonte do proprio motor. O video de previa da App Store sai do mesmo
//! jogo e e recodificado no formato que a Apple aceita (H.264 High 4.0, 30 quadros, AAC estereo).
use crate::api::{self, Res};
use ab_glyph::{Font, FontRef, PxScale, ScaleFont, VariableFont};
use forja_core::{capture::{self, Device, StoreCapture}, lang::Langs, ops, Orientation, Video, VideoQuality};
use image::{Rgb, RgbImage, imageops::FilterType};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Fonte do texto de tela do motor (licenca OFL ao lado do arquivo).
const FONT: &[u8] = include_bytes!("../../forja_runtime/assets/Nunito.ttf");

/// O que gerar nesta chamada: aparelhos, idiomas e se faz o video. Vazio = o que o plano pede.
#[derive(Default)]
pub struct Only { pub devices: Vec<String>, pub languages: Vec<String>, pub preview: bool, pub screenshots: bool }

pub fn load(root: &Path) -> Result<StoreCapture, String> {
    let f = root.join(capture::FILE);
    let t = std::fs::read_to_string(&f).map_err(|_| format!("{} is missing: create it with the screenshot frames and the bot plan (guide('store_capture'))", capture::FILE))?;
    serde_json::from_str(&t).map_err(|e| format!("{}: {e}", capture::FILE))
}

/// Gera as capturas e o video de previa. Devolve cada arquivo com loja, aparelho, idioma e tamanho.
pub fn run(root: &Path, only: Only) -> Res {
    let t0 = std::time::Instant::now();
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let cap = load(&root)?;
    let bad = cap.problems();
    if !bad.is_empty() { return Ok(json!({"ok": false, "stage": "store/capture.json", "problems": bad})); }
    let project = ops::load_project(&root)?;
    let langs = Langs::load(&root, &project.main_language);
    let mut languages: Vec<String> = if cap.languages.is_empty() { langs.codes().into_iter().map(String::from).collect() } else { cap.languages.clone() };
    if languages.is_empty() { languages.push(project.main_language.clone()); }
    if !only.languages.is_empty() { languages.retain(|l| only.languages.contains(l)); }
    let mut devices = cap.device_list();
    if !only.devices.is_empty() { devices.retain(|d| only.devices.iter().any(|x| x == d.id)); }
    let o = project.orientation;
    let (mut files, mut warnings) = (vec![], vec![]);
    if only.screenshots {
        for d in &devices {
            for l in &languages { shots(&root, &cap, d, o, l, &langs, &mut files, &mut warnings)?; }
        }
        if let Some(f) = cap.feature_graphic && (only.devices.is_empty() || only.devices.iter().any(|x| x == "feature_graphic")) {
            for l in &languages { feature(&root, &cap, f, l, game_lang(&langs, l), &mut files, &mut warnings)?; }
        }
    }
    let mut previews = vec![];
    if only.preview && let Some(p) = &cap.preview {
        for (name, size) in capture::PREVIEW_SIZES.iter().filter(|(n, _)| p.devices.iter().any(|d| d == n)) {
            if !only.devices.is_empty() && !only.devices.iter().any(|x| x == name) { continue; }
            for l in &languages { previews.push(preview(&root, &cap, name, capture::turn(*size, o), l, game_lang(&langs, l), &mut warnings)?); }
        }
    }
    let missing: Vec<&str> = capture::DEVICES.iter().filter(|d| d.required && (d.id != "ipad_13" || cap.ipad) && !devices.iter().any(|x| x.id == d.id)).map(|d| d.id).collect();
    let bytes: u64 = files.iter().chain(&previews).filter_map(|f| f["file"].as_str()).filter_map(|f| std::fs::metadata(root.join(f)).ok()).map(|m| m.len()).sum();
    Ok(json!({"ok": warnings.is_empty(), "files": files, "previews": previews, "warnings": warnings, "languages": languages,
        "seconds": (t0.elapsed().as_secs_f64() * 10.0).round() / 10.0, "bytes": bytes,
        "required_not_made": missing, "orientation": if o == Orientation::Landscape { "landscape" } else { "portrait" }}))
}

/// Uma rodada do jogo num aparelho e idioma: as fotos pedidas, com ou sem moldura.
#[allow(clippy::too_many_arguments)]
fn shots(root: &Path, cap: &StoreCapture, d: &Device, o: Orientation, lang: &str, langs: &Langs, files: &mut Vec<Value>, warnings: &mut Vec<String>) -> Result<(), String> {
    let size = d.size_for(o);
    let mut plan = cap.plan.clone();
    let game = game_lang(langs, lang);
    (plan.screen, plan.language, plan.video) = (size, Some(game.clone()), None);
    let mut frames: Vec<u32> = cap.shots.iter().map(|s| s.frame).collect();
    frames.sort_unstable();
    frames.dedup();
    plan.screenshots = frames;
    let rep = played(root, plan, &format!("{} {lang}", d.id), warnings)?;
    // Google Play aceita ate 8 por tipo de aparelho; a Apple, ate 10.
    let max = if d.store == "google" { 8 } else { 10 };
    let dir = root.join(capture::SHOTS_DIR).join(d.store).join(d.id).join(lang);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    for (i, s) in cap.shots.iter().take(max).enumerate() {
        let Some(src) = photo(&rep, s.frame) else { warnings.push(format!("{} {lang}: no picture at frame {}", d.id, s.frame)); continue };
        let pic = image::open(&src).map_err(|e| e.to_string())?.to_rgb8();
        let img = match &cap.frame {
            Some(fr) => framed(&pic, fr, &s.caption.as_deref().map(|c| caption(langs, &game, c)).unwrap_or_default()),
            None => pic,
        };
        let out = dir.join(format!("{:02}.png", i + 1));
        img.save(&out).map_err(|e| e.to_string())?;
        files.push(json!({"file": rel(root, &out), "store": d.store, "device": d.id, "language": lang, "size": [img.width(), img.height()], "frame": s.frame}));
    }
    Ok(())
}

/// Imagem de destaque do Google Play: o jogo deitado, desenhado com o dobro e reduzido para 1024 x 500.
fn feature(root: &Path, cap: &StoreCapture, frame: u32, lang: &str, game: String, files: &mut Vec<Value>, warnings: &mut Vec<String>) -> Result<(), String> {
    let [w, h] = capture::FEATURE_GRAPHIC;
    let mut plan = cap.plan.clone();
    (plan.screen, plan.language, plan.video, plan.screenshots) = ([w * 2, h * 2], Some(game), None, vec![frame]);
    let rep = played(root, plan, &format!("feature_graphic {lang}"), warnings)?;
    let Some(src) = photo(&rep, frame) else { warnings.push(format!("feature_graphic {lang}: no picture at frame {frame}")); return Ok(()) };
    let img = image::imageops::resize(&image::open(&src).map_err(|e| e.to_string())?.to_rgb8(), w, h, FilterType::Lanczos3);
    let out = root.join(capture::SHOTS_DIR).join("google/feature_graphic").join(format!("{lang}.png"));
    if let Some(p) = out.parent() { std::fs::create_dir_all(p).map_err(|e| e.to_string())?; }
    img.save(&out).map_err(|e| e.to_string())?;
    files.push(json!({"file": rel(root, &out), "store": "google", "device": "feature_graphic", "language": lang, "size": [w, h], "frame": frame}));
    Ok(())
}

/// Video de previa da App Store: filmado do jogo e recodificado como a Apple pede.
#[allow(clippy::too_many_arguments)]
fn preview(root: &Path, cap: &StoreCapture, name: &str, size: [u32; 2], lang: &str, game: String, warnings: &mut Vec<String>) -> Result<Value, String> {
    let p = cap.preview.clone().unwrap_or_default();
    let mut plan = cap.plan.clone();
    let tmp = format!("store-preview-{name}-{}", lang.replace(|c: char| !c.is_alphanumeric(), "_"));
    (plan.screen, plan.language, plan.screenshots) = (size, Some(game), vec![]);
    plan.video = Some(Video { from: p.from, to: None, fps: 30, seconds: Some(p.seconds), format: None, quality: VideoQuality::High, name: Some(tmp) });
    let rep = played(root, plan, &format!("preview {name} {lang}"), warnings)?;
    let v = &rep["video"];
    let Some(src) = v["file"].as_str().map(PathBuf::from) else { return Err(format!("preview {name} {lang}: {}", v["error"].as_str().unwrap_or("no video"))) };
    let out = root.join(capture::PREVIEW_DIR).join("apple").join(name).join(format!("{lang}.mp4"));
    if let Some(d) = out.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    let sound = v["sounds"].as_u64().unwrap_or(0) > 0;
    apple_encode(&src, &out, p.seconds, sound)?;
    for f in [src.clone(), src.with_extension("png")] { let _ = std::fs::remove_file(f); }
    let bytes = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
    if bytes > 500 * 1024 * 1024 { warnings.push(format!("preview {name} {lang}: {bytes} bytes, above the 500 MB the App Store takes")); }
    Ok(json!({"file": rel(root, &out), "device": name, "language": lang, "size": size, "seconds": p.seconds, "fps": 30, "bytes": bytes, "game_sound": sound}))
}

/// H.264 High ate o nivel 4.0, 30 quadros, 11 Mbps constantes (a Apple pede 10 a 12), AAC 256 kbps estereo 48 kHz (sem som no jogo, faixa muda: a
/// Apple pede o audio estereo com todas as faixas ligadas).
fn apple_encode(src: &Path, out: &Path, seconds: f32, sound: bool) -> Result<(), String> {
    let ff = ["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg", "/usr/bin/ffmpeg"].into_iter().find(|p| Path::new(p).is_file()).unwrap_or("ffmpeg");
    let mut cmd = Command::new(ff);
    cmd.args(["-hide_banner", "-loglevel", "error", "-y", "-i"]).arg(src);
    if sound { cmd.args(["-map", "0:v", "-map", "0:a"]); } else { cmd.args(["-f", "lavfi", "-i", "anullsrc=r=48000:cl=stereo", "-map", "0:v", "-map", "1:a"]); }
    let st = cmd.args(["-c:v", "libx264", "-profile:v", "high", "-level:v", "4.0", "-pix_fmt", "yuv420p", "-r", "30", "-b:v", "11M", "-minrate", "11M", "-maxrate", "11M", "-bufsize", "22M", "-x264-params", "nal-hrd=cbr",
        "-c:a", "aac", "-b:a", "256k", "-ar", "48000", "-ac", "2", "-t", &format!("{seconds:.3}"), "-movflags", "+faststart"]).arg(out)
        .stdin(std::process::Stdio::null()).output();
    match st {
        Ok(o) if o.status.success() => Ok(()),
        Ok(o) => Err(format!("ffmpeg failed: {}", String::from_utf8_lossy(&o.stderr).trim())),
        Err(_) => Err("ffmpeg not found; install it with `brew install ffmpeg`".into()),
    }
}

/// Roda o jogo; erros do jogo viram aviso (a foto ainda sai), plano invalido vira erro.
fn played(root: &Path, plan: forja_core::RunPlan, what: &str, warnings: &mut Vec<String>) -> Res {
    let rep = api::run(root, plan)?;
    if rep["stage"] == "validate" { return Err(format!("{what}: the scene has errors: {}", rep["issues"])); }
    for e in rep["errors"].as_array().into_iter().flatten().take(3) { warnings.push(format!("{what}: {}", e.as_str().map_or_else(|| e.to_string(), String::from))); }
    Ok(rep)
}

/// Foto do quadro pedido, pelo nome que o run da (frame_00090.png).
fn photo(rep: &Value, frame: u32) -> Option<PathBuf> {
    let want = format!("frame_{frame:05}.png");
    rep["screenshots"].as_array()?.iter().filter_map(Value::as_str).find(|p| p.ends_with(&want)).map(PathBuf::from)
}

fn rel(root: &Path, p: &Path) -> String { p.strip_prefix(root).unwrap_or(p).to_string_lossy().into() }

/// Idioma do jogo para o codigo da loja (pt-BR): o mesmo, ou so as duas letras (pt), ou o base; "all" joga no base.
fn game_lang(langs: &Langs, store: &str) -> String {
    if store == capture::ALL_LANGUAGES { return langs.main.clone(); }
    langs.pick(store)
}

/// Legenda: chave do catalogo de idiomas, traduzida; texto que nao e chave fica como esta.
fn caption(langs: &Langs, lang: &str, c: &str) -> String {
    if langs.tables.values().any(|t| t.contains_key(c)) { langs.text(lang, c, &serde_json::Map::new()) } else { c.to_string() }
}

fn color(c: &str) -> Rgb<u8> {
    let v = forja_core::parse_color(c).unwrap_or([0.0, 0.0, 0.0, 1.0]);
    // parse_color devolve sRGB de 0 a 1.
    Rgb([0, 1, 2].map(|i| (v[i].clamp(0.0, 1.0) * 255.0).round() as u8))
}

/// Moldura: fundo, a foto do jogo menor (mesma proporcao) e a legenda na faixa de cima ou de baixo.
/// Sem legenda nao ha moldura: o jogo ocupa a tela inteira (uma faixa vazia parece erro).
pub fn framed(game: &RgbImage, fr: &capture::Frame, text: &str) -> RgbImage {
    if text.trim().is_empty() { return game.clone(); }
    let (w, h) = (game.width(), game.height());
    let mut out = RgbImage::from_pixel(w, h, color(&fr.background));
    let band = (h as f32 * fr.band) as u32;
    let m = (w as f32 * fr.margin) as u32;
    let k = ((w - 2 * m) as f32 / w as f32).min((h - band - 2 * m) as f32 / h as f32);
    let (gw, gh) = (((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1));
    let small = image::imageops::resize(game, gw, gh, FilterType::Lanczos3);
    let gx = (w - gw) / 2;
    let (gy, ty) = match fr.position { capture::CaptionPosition::Top => (band + m, 0), capture::CaptionPosition::Bottom => (m, h - band) };
    image::imageops::replace(&mut out, &small, gx as i64, gy as i64);
    write(&mut out, text, color(&fr.text_color), (m.max(w / 20), ty, w - 2 * m.max(w / 20), band));
    out
}

/// Texto centrado na caixa (x, y, largura, altura), em ate 3 linhas, do maior tamanho que couber.
fn write(img: &mut RgbImage, text: &str, c: Rgb<u8>, (x, y, bw, bh): (u32, u32, u32, u32)) {
    let Ok(mut font) = FontRef::try_from_slice(FONT) else { return };
    // Mesmo peso do texto de tela do motor (fx::font, 800).
    font.set_variation(b"wght", 800.0);
    let mut px = bh as f32 * 0.34;
    let lines = loop {
        let f = font.as_scaled(PxScale::from(px));
        let lines = wrap(&f, text, bw as f32);
        let tall = lines.len() as f32 * f.height() * 1.1;
        if (lines.len() <= 3 && tall <= bh as f32 * 0.84 && lines.iter().all(|l| width(&f, l) <= bw as f32)) || px < 8.0 { break lines; }
        px *= 0.92;
    };
    let f = font.as_scaled(PxScale::from(px));
    let step = f.height() * 1.1;
    let mut base = y as f32 + (bh as f32 - step * lines.len() as f32) / 2.0 + f.ascent();
    for l in &lines {
        let mut pen = x as f32 + (bw as f32 - width(&f, l)) / 2.0;
        let mut last = None;
        for ch in l.chars() {
            let id = f.glyph_id(ch);
            if let Some(p) = last { pen += f.kern(p, id); }
            let g = id.with_scale_and_position(PxScale::from(px), ab_glyph::point(pen, base));
            if let Some(o) = font.outline_glyph(g) {
                let b = o.px_bounds();
                o.draw(|gx, gy, a| {
                    let (px_, py_) = (b.min.x as i64 + gx as i64, b.min.y as i64 + gy as i64);
                    if px_ < 0 || py_ < 0 || px_ >= img.width() as i64 || py_ >= img.height() as i64 { return; }
                    let d = img.get_pixel_mut(px_ as u32, py_ as u32);
                    for i in 0..3 { d.0[i] = (d.0[i] as f32 * (1.0 - a) + c.0[i] as f32 * a).round() as u8; }
                });
            }
            pen += f.h_advance(id);
            last = Some(id);
        }
        base += step;
    }
}

fn width<F: ScaleFont<FR>, FR: Font>(f: &F, s: &str) -> f32 {
    let (mut w, mut last) = (0.0, None);
    for ch in s.chars() { let id = f.glyph_id(ch); if let Some(p) = last { w += f.kern(p, id); } w += f.h_advance(id); last = Some(id); }
    w
}

/// Quebra por palavras para caber na largura.
fn wrap<F: ScaleFont<FR>, FR: Font>(f: &F, text: &str, max: f32) -> Vec<String> {
    let mut lines: Vec<String> = vec![];
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(l) if width(f, &format!("{l} {word}")) <= max => { l.push(' '); l.push_str(word); }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A moldura guarda o tamanho do aparelho, poe o jogo menor no meio e escreve a legenda na faixa de cima.
    #[test]
    fn frame_keeps_the_size_and_draws_the_caption() {
        let game = RgbImage::from_pixel(1080, 1920, Rgb([200, 40, 40]));
        let fr = capture::Frame::default();
        let img = framed(&game, &fr, "Corra, pule e colete moedas em cada fase");
        assert_eq!((img.width(), img.height()), (1080, 1920));
        // Faixa de cima: fundo com texto branco no meio; o jogo vermelho abaixo dela; canto de baixo, fundo.
        let band = (1920.0 * fr.band) as u32;
        let white = (0..1080).flat_map(|x| (0..band).map(move |y| (x, y))).filter(|(x, y)| img.get_pixel(*x, *y).0[1] > 200).count();
        assert!(white > 2000, "texto desenhado: {white}");
        assert_eq!(img.get_pixel(540, band + 400).0, [200, 40, 40]);
        assert_eq!(img.get_pixel(2, 1917).0, color(&fr.background).0);
        // Sem texto, sem moldura: o jogo inteiro, sem faixa vazia.
        assert_eq!(framed(&game, &fr, " "), game);
    }

    #[test]
    fn captions_translate_keys_and_keep_plain_text() {
        let langs = Langs::from_files("pt", [("pt".to_string(), r#"{"loja.1": "Corra!"}"#.to_string()), ("en".to_string(), r#"{"loja.1": "Run!"}"#.to_string())]);
        assert_eq!(caption(&langs, "en", "loja.1"), "Run!");
        assert_eq!(caption(&langs, "pt", "Texto solto"), "Texto solto");
        // Codigos da loja: o inteiro, depois as duas letras; "all" joga no idioma base.
        assert_eq!((game_lang(&langs, "en-US"), game_lang(&langs, "pt-BR"), game_lang(&langs, "all"), game_lang(&langs, "ja")), ("en".into(), "pt".into(), "pt".into(), "pt".into()));
    }
}
