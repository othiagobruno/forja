//! Capturas e video de previa das lojas feitos jogando (peca S4): le `store/capture.json`, roda o jogo com o plano do
//! bot em cada aparelho e idioma (o mesmo `forja run`, no tamanho do aparelho, sem celular nem simulador) e grava em
//! `store/captures/<loja>/<aparelho>/<idioma>/01.png`: a tela do jogo como ela e, no tamanho exato da loja. A imagem
//! final de cada loja (fundo, legenda, arte) quem monta e a IA de quem faz o jogo, em `store/screenshots/`; o motor
//! nao desenha moldura nem texto. O video de previa da App Store sai do mesmo jogo e e recodificado no formato que a
//! Apple aceita (H.264 High 4.0, 30 quadros, AAC estereo).
use crate::api::{self, Res};
use forja_core::{capture::{self, Device, StoreCapture}, lang::Langs, ops, Orientation, Video, VideoQuality};
use image::imageops::FilterType;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;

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
        "required_not_made": missing, "orientation": if o == Orientation::Landscape { "landscape" } else { "portrait" },
        "next": format!("These are the raw game screens at each store size. Make the final store images yourself (background, caption, art) at the same size, PNG or JPEG with no alpha, and save them in {}/<apple|google>/<device>/<language|all>/01.png...: that folder is what the store tool uploads (copy a raw screen there to send it as it is). Capturing again only rewrites {}. Rules for each final image (game in use, captions that describe, no price or call to action, no other game or brand, project art only): docs/STORE_RULES.md §2 \"Raw prints and the final store images\" (guide('store')).", capture::SCREENSHOTS_DIR, capture::CAPTURES_DIR)}))
}

/// Uma rodada do jogo num aparelho e idioma: as fotos pedidas, a tela do jogo como ela e.
#[allow(clippy::too_many_arguments)]
fn shots(root: &Path, cap: &StoreCapture, d: &Device, o: Orientation, lang: &str, langs: &Langs, files: &mut Vec<Value>, warnings: &mut Vec<String>) -> Result<(), String> {
    let size = d.size_for(o);
    let mut plan = cap.plan.clone();
    let game = game_lang(langs, lang);
    (plan.screen, plan.language, plan.video) = (size, Some(game), None);
    let mut frames: Vec<u32> = cap.shots.iter().map(|s| s.frame).collect();
    frames.sort_unstable();
    frames.dedup();
    plan.screenshots = frames;
    let rep = played(root, plan, &format!("{} {lang}", d.id), warnings)?;
    // Google Play aceita ate 8 por tipo de aparelho; a Apple, ate 10.
    let max = if d.store == "google" { 8 } else { 10 };
    let dir = root.join(capture::CAPTURES_DIR).join(d.store).join(d.id).join(lang);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    for (i, s) in cap.shots.iter().take(max).enumerate() {
        let Some(src) = photo(&rep, s.frame) else { warnings.push(format!("{} {lang}: no picture at frame {}", d.id, s.frame)); continue };
        // RGB sem alpha: as lojas recusam PNG com transparencia.
        let img = image::open(&src).map_err(|e| e.to_string())?.to_rgb8();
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
    let out = root.join(capture::CAPTURES_DIR).join("google/feature_graphic").join(format!("{lang}.png"));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_language_codes_pick_the_game_language() {
        let langs = Langs::from_files("pt", [("pt".to_string(), r#"{"a": "Corra!"}"#.to_string()), ("en".to_string(), r#"{"a": "Run!"}"#.to_string())]);
        // Codigos da loja: o inteiro, depois as duas letras; "all" joga no idioma base.
        assert_eq!((game_lang(&langs, "en-US"), game_lang(&langs, "pt-BR"), game_lang(&langs, "all"), game_lang(&langs, "ja")), ("en".into(), "pt".into(), "pt".into(), "pt".into()));
    }
}
