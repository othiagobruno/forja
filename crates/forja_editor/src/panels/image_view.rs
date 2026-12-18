//! Aba Imagem: duas vezes numa .png ou .jpg do painel Arquivos abre a imagem no centro, como os scripts
//! (MATERIALS.md parte B). Fundo xadrez onde e transparente, zoom pela roda ou pinca (pixels nitidos acima
//! de 100%, os sprites sao pixel art), Ajustar e 100%, grade dos quadros da folha de sprite e "Abrir no app
//! padrao". LEVE: le o arquivo e cria a textura so ao abrir a aba, rele quando o vigia de arquivos ve
//! mudanca e solta a textura ao fechar; nada pede quadro sem entrada da pessoa.
use crate::{doc::*, ds::{texts::{imagem as tx, preencher}, tokens::{color, space, text}, widgets::{Button, Size, Variant, editor_tab, icon_button}}};
use bevy_egui::egui::{self, Color32, Rect, Sense, Stroke, Vec2, pos2};
use egui_phosphor::regular as ph;
use std::time::SystemTime;

/// Lado maximo da textura mostrada: maior que isso e reduzido so para ver.
const MAX: u32 = 4096;

/// Estado de uma aba de imagem, na memoria do egui (sai ao fechar a aba).
#[derive(Clone, Default)]
struct Vista {
    tex: Option<egui::TextureHandle>,
    /// Tamanho de verdade do arquivo, em pixels
    size: [u32; 2],
    bytes: u64,
    alpha: bool,
    reduced: bool,
    stamp: Option<SystemTime>,
    err: Option<String>,
    /// None = ajustada a area; Some(x) = x pixels de tela por pixel da imagem
    zoom: Option<f32>,
    pan: Vec2,
    grid: bool,
}

fn vid(path: &str) -> egui::Id { egui::Id::new(("aba-imagem", path)) }
fn vista(ctx: &egui::Context, path: &str) -> Vista { ctx.data(|d| d.get_temp(vid(path))).unwrap_or_default() }
fn guardar(ctx: &egui::Context, path: &str, v: Vista) { ctx.data_mut(|d| d.insert_temp(vid(path), v)); }

/// E imagem que a aba abre?
pub fn is_image(path: &str) -> bool { let p = path.to_ascii_lowercase(); p.ends_with(".png") || p.ends_with(".jpg") || p.ends_with(".jpeg") }

/// Abre a imagem numa aba (ou so foca, se ja esta aberta).
pub fn open(ed: &mut Ed, path: &str) {
    crate::panels::code::save_code(ed);
    match ed.images.iter().position(|p| p == path) {
        Some(i) => ed.image_at = i,
        None => { ed.images.push(path.into()); ed.image_at = ed.images.len() - 1; }
    }
    ed.tab = Tab::Image;
}

/// Fecha a aba e solta a textura.
pub fn close(ctx: &egui::Context, ed: &mut Ed, i: usize) {
    if i >= ed.images.len() { return; }
    let p = ed.images.remove(i);
    ctx.data_mut(|d| d.remove::<Vista>(vid(&p)));
    if ed.image_at > i || ed.image_at >= ed.images.len() { ed.image_at = ed.image_at.saturating_sub(1); }
    if ed.images.is_empty() && ed.tab == Tab::Image { ed.tab = Tab::Scene; }
}

/// Abas das imagens abertas, depois das dos scripts. Botao do meio fecha.
pub fn tab_strip(ui: &mut egui::Ui, ed: &mut Ed) {
    let (mut shut, mut pick) = (None, None);
    for (i, p) in ed.images.iter().enumerate() {
        let name = p.rsplit('/').next().unwrap_or(p);
        let (r, x) = ui.push_id(("aba_imagem", i), |ui| editor_tab(ui, Some(ph::IMAGE), name, p, ed.tab == Tab::Image && i == ed.image_at, false, true)).inner;
        if x || r.middle_clicked() { shut = Some(i); } else if r.clicked() { pick = Some(i); }
    }
    if let Some(i) = pick { crate::panels::code::save_code(ed); ed.image_at = i; ed.tab = Tab::Image; }
    if let Some(i) = shut { close(&ui.ctx().clone(), ed, i); }
}

/// Quadros da folha de sprite que usa esta imagem (Imagem 2D ou mapa de blocos da cena): colunas e linhas.
fn frames(ed: &Ed, path: &str) -> Option<(u32, u32)> {
    let d = ed.doc.as_ref()?;
    d.scene.objects.iter().find_map(|o| {
        let c = &o.components;
        c.sprite.as_ref().filter(|s| s.image == path && s.columns * s.rows > 1).map(|s| (s.columns, s.rows))
            .or_else(|| c.tilemap.as_ref().filter(|t| t.image == path).map(|t| (t.columns.max(1), t.rows.max(1))))
    })
}

/// Ferramentas da aba, a direita da fileira (layout da direita para a esquerda).
pub fn tools(ui: &mut egui::Ui, ed: &mut Ed) {
    let Some(path) = ed.images.get(ed.image_at).cloned() else { return };
    let mut v = vista(ui.ctx(), &path);
    if ui.add(icon_button(ph::ARROW_SQUARE_OUT, tx::ABRIR_APP.get())).clicked() && let Some(d) = &ed.doc { open_outside(&d.root.join(&path)); }
    if let Some((c, r)) = frames(ed, &path) {
        let (fw, fh) = (v.size[0] / c.max(1), v.size[1] / r.max(1));
        let tip = format!("{} · {}", tx::GRADE, preencher(tx::GRADE_DICA, &[("largura", &fw), ("altura", &fh)]));
        if ui.add(icon_button(ph::GRID_FOUR, &tip).selected(v.grid)).clicked() { v.grid = !v.grid; }
    }
    if ui.add(Button::new("100%").variant(Variant::Ghost).size(Size::Sm).selected(v.zoom == Some(1.0))).on_hover_text(tx::TAMANHO_REAL_DICA).clicked() { v.zoom = Some(1.0); v.pan = Vec2::ZERO; }
    if ui.add(Button::new(tx::AJUSTAR.get()).variant(Variant::Ghost).size(Size::Sm).selected(v.zoom.is_none())).on_hover_text(tx::AJUSTAR_DICA).clicked() { v.zoom = None; v.pan = Vec2::ZERO; }
    guardar(ui.ctx(), &path, v);
}

/// Abre o arquivo no app padrao do sistema (Pre-visualizacao no Mac).
fn open_outside(p: &std::path::Path) {
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(p).spawn();
    #[cfg(target_os = "windows")]
    let r = std::process::Command::new("cmd").args(["/C", "start", ""]).arg(p).spawn();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let r = std::process::Command::new("xdg-open").arg(p).spawn();
    let _ = r;
}

/// Le o arquivo e cria a textura (ate MAX de lado), com nitidez ao ampliar.
fn load(ctx: &egui::Context, root: &std::path::Path, path: &str, v: &mut Vista) {
    let full = root.join(path);
    v.bytes = std::fs::metadata(&full).map_or(0, |m| m.len());
    match image::ImageReader::open(&full).and_then(|r| r.with_guessed_format()).map_err(|e| e.to_string()).and_then(|r| r.decode().map_err(|e| e.to_string())) {
        Ok(img) => {
            v.size = [img.width(), img.height()];
            let show = if img.width().max(img.height()) > MAX { img.resize(MAX, MAX, image::imageops::FilterType::Triangle) } else { img };
            v.reduced = show.width() != v.size[0];
            let rgba = show.to_rgba8();
            v.alpha = rgba.pixels().any(|p| p.0[3] < 255);
            let opts = egui::TextureOptions { magnification: egui::TextureFilter::Nearest, minification: egui::TextureFilter::Linear, ..egui::TextureOptions::LINEAR };
            v.tex = Some(ctx.load_texture(format!("imagem-{path}"), egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw()), opts));
            v.err = None;
        }
        Err(e) => { v.tex = None; v.err = Some(preencher(tx::ERRO, &[("arquivo", &path), ("erro", &e)])); }
    }
}

/// Lado do bloco de xadrez, em pontos de tela (casas de 8 pt).
const XADREZ: f32 = 256.0;
/// Bloco de xadrez (casas de 8 pt), criado uma vez e desenhado lado a lado so na parte visivel.
fn checker(ctx: &egui::Context) -> egui::TextureHandle {
    let id = egui::Id::new("aba-imagem-xadrez");
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) { return t; }
    let (a, b) = (Color32::from_gray(0x2a), Color32::from_gray(0x36));
    let n = (XADREZ / 8.0) as usize;
    let img = egui::ColorImage::new([n, n], (0..n * n).map(|i| if (i % n + i / n).is_multiple_of(2) { a } else { b }).collect());
    let t = ctx.load_texture("aba-imagem-xadrez", img, egui::TextureOptions::NEAREST);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}
fn paint_checker(ctx: &egui::Context, p: &egui::Painter, rect: Rect) {
    let vis = rect.intersect(p.clip_rect());
    if !vis.is_positive() { return; }
    let t = checker(ctx);
    let (x0, y0) = (((vis.left() - rect.left()) / XADREZ).floor(), ((vis.top() - rect.top()) / XADREZ).floor());
    let mut y = y0;
    while rect.top() + y * XADREZ < vis.bottom() {
        let mut x = x0;
        while rect.left() + x * XADREZ < vis.right() {
            let tile = Rect::from_min_size(rect.min + Vec2::new(x, y) * XADREZ, Vec2::splat(XADREZ));
            let i = tile.intersect(vis);
            let uv = Rect::from_min_max(((i.min - tile.min) / XADREZ).to_pos2(), ((i.max - tile.min) / XADREZ).to_pos2());
            p.image(t.id(), i, uv, Color32::WHITE);
            x += 1.0;
        }
        y += 1.0;
    }
}

/// Tamanho do arquivo como as pessoas leem: 340 KB, 1,2 MB.
fn kb(b: u64) -> String {
    if b < 1024 * 1024 { format!("{} KB", b.div_ceil(1024)) } else { format!("{:.1} MB", b as f64 / (1024.0 * 1024.0)).replace('.', ",") }
}

/// A aba aberta: imagem, zoom e a linha de informacao embaixo.
pub fn image(ui: &mut egui::Ui, ed: &mut Ed) {
    let ctx = ui.ctx().clone();
    if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::W)) { return close(&ctx, ed, ed.image_at); }
    let (Some(path), Some(d)) = (ed.images.get(ed.image_at).cloned(), ed.doc.as_ref()) else { ed.tab = Tab::Scene; return };
    let mut v = vista(&ctx, &path);
    // Le ao abrir e de novo quando o vigia de arquivos (poll) viu o arquivo mudar.
    let stamp = d.stamp(&path);
    if (v.tex.is_none() && v.err.is_none()) || stamp != v.stamp { v.stamp = stamp; load(&ctx, &d.root, &path, &mut v); }
    let full = ui.available_rect_before_wrap();
    let info_h = 26.0;
    let area = Rect::from_min_max(full.min, pos2(full.max.x, full.max.y - info_h));
    ui.painter().rect_filled(full, 0, color::BG_APP);
    let r = ui.allocate_rect(area, Sense::click_and_drag());
    if let Some(e) = &v.err {
        ui.painter().text(area.center(), egui::Align2::CENTER_CENTER, e, egui::FontId::proportional(text::BODY), color::TEXT_SECONDARY);
        return guardar(&ctx, &path, v);
    }
    let Some(tex) = v.tex.clone() else { return };
    let (w, h) = (v.size[0] as f32, v.size[1] as f32);
    let pad = space::S24;
    let fit = ((area.width() - 2.0 * pad) / w).min((area.height() - 2.0 * pad) / h).max(0.01);
    let mut scale = v.zoom.unwrap_or(fit);
    // Zoom pela roda ou pinca, em volta do ponteiro; arrastar move.
    if r.hovered() {
        let (pinch, scroll) = ui.input(|i| (i.zoom_delta(), i.smooth_scroll_delta.y));
        let factor = pinch * (scroll / 300.0).exp();
        if (factor - 1.0).abs() > 1e-4 {
            let new = (scale * factor).clamp(0.02, 64.0);
            let f = new / scale;
            if let Some(p) = r.hover_pos() { let c = p - area.center(); v.pan = c - (c - v.pan) * f; }
            scale = new;
            v.zoom = Some(scale);
        }
    }
    if r.dragged() { v.pan += r.drag_delta(); if v.zoom.is_none() { v.zoom = Some(scale); } }
    if r.double_clicked() { v.zoom = None; v.pan = Vec2::ZERO; scale = fit; }
    if v.zoom.is_none() { v.pan = Vec2::ZERO; }
    let rect = Rect::from_center_size(area.center() + v.pan, Vec2::new(w, h) * scale);
    let p = ui.painter_at(area);
    // Casas de 8 pt, qualquer que seja o zoom.
    if v.alpha { paint_checker(&ctx, &p, rect); }
    p.image(tex.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    p.rect_stroke(rect, 0, Stroke::new(1.0, color::BORDER_SUBTLE), egui::StrokeKind::Outside);
    if v.grid && let Some((c, rows)) = frames(ed, &path) {
        let s = Stroke::new(1.0, color::ACCENT.gamma_multiply(0.8));
        for i in 1..c { let x = rect.left() + rect.width() * i as f32 / c as f32; p.line_segment([pos2(x, rect.top()), pos2(x, rect.bottom())], s); }
        for j in 1..rows { let y = rect.top() + rect.height() * j as f32 / rows as f32; p.line_segment([pos2(rect.left(), y), pos2(rect.right(), y)], s); }
    }
    // Linha de informacao: tamanho, peso do arquivo, transparencia e o zoom atual.
    let alfa = if v.alpha { tx::COM_TRANSPARENCIA.get() } else { tx::SEM_TRANSPARENCIA.get() };
    let mut info = preencher(tx::INFO, &[("largura", &v.size[0]), ("altura", &v.size[1]), ("tamanho", &kb(v.bytes)), ("alfa", &alfa)]);
    if v.reduced { info = format!("{info} · {}", preencher(tx::REDUZIDA, &[("lado", &MAX)])); }
    info = format!("{info} · {:.0}%", scale * 100.0);
    let line = Rect::from_min_max(pos2(full.min.x, area.max.y), full.max);
    ui.painter().text(pos2(line.min.x + space::S12, line.center().y), egui::Align2::LEFT_CENTER, info, egui::FontId::proportional(text::SMALL), color::TEXT_MUTED);
    guardar(&ctx, &path, v);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn so_png_e_jpg() {
        assert!(is_image("images/character.png") && is_image("images/foto.JPG") && is_image("a/b.jpeg"));
        assert!(!is_image("scripts/a.rhai") && !is_image("models/carro.glb"));
    }
    #[test]
    fn peso_do_arquivo() {
        assert_eq!(kb(340 * 1024), "340 KB");
        assert_eq!(kb(1_258_291), "1,2 MB");
    }
    /// Abre, mostra (com xadrez e grade) e fecha soltando a textura; foto em FORJA_FOTOS.
    #[test]
    fn abre_mostra_e_fecha() {
        let root = std::env::temp_dir().join(format!("forja-imagem-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        forja_core::ops::create_project(&root, "Img", "com.teste.img").unwrap();
        std::fs::write(root.join("images/character.png"), include_bytes!("../../assets/2d/character.png")).unwrap();
        let mut s = forja_core::ops::load_scene(&root, "main").unwrap();
        forja_core::ops::upsert(&mut s, &[serde_json::json!({"id": "heroi", "components": {"sprite": {"image": "images/character.png", "columns": 4, "rows": 2}}})]).unwrap();
        forja_core::ops::save_scene(&root, "main", &s).unwrap();
        let mut ed = Ed { doc: Some(Doc::open(&root, None).unwrap()), ..Default::default() };
        open(&mut ed, "images/character.png");
        open(&mut ed, "images/character.png");
        assert!(ed.images.len() == 1 && ed.tab == Tab::Image, "abrir de novo so foca");
        assert_eq!(frames(&ed, "images/character.png"), Some((4, 2)));
        let ctx = crate::ds::photo::contexto();
        let mut v = vista(&ctx, "images/character.png");
        v.grid = true;
        guardar(&ctx, "images/character.png", v);
        let img = crate::ds::photo::foto(900.0, 600.0, 4, |ui| { ui.ctx().data_mut(|d| d.insert_temp(vid("images/character.png"), Vista { grid: true, ..Default::default() })); image(ui, &mut ed) });
        if let Some(dir) = crate::ds::photo::pasta() { crate::ds::photo::gravar(&img, &dir.join("aba-imagem.png")); }
        ctx.run_ui(Default::default(), |ui| image(ui, &mut ed)).textures_delta.clear();
        let v = vista(&ctx, "images/character.png");
        assert_eq!(v.size, [128, 64].map(|x: u32| x), "tamanho de verdade lido do arquivo");
        assert!(v.alpha && v.tex.is_some());
        close(&ctx, &mut ed, 0);
        assert!(ed.images.is_empty() && ed.tab == Tab::Scene);
        assert!(ctx.data(|d| d.get_temp::<Vista>(vid("images/character.png"))).is_none(), "fechar solta a textura");
        let _ = std::fs::remove_dir_all(&root);
    }
}
