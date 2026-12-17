//! Desenha um painel do egui num PNG, sem janela nem placa de video. So para testes:
//! `FORJA_FOTOS=pasta cargo test -p forja_editor fotos` grava as imagens para conferir o visual.
use super::fonts;
use bevy_egui::egui::{self, Color32, ColorImage, TextureId, epaint::Primitive};
use std::collections::HashMap;

/// Pasta pedida em FORJA_FOTOS; sem ela nada e gravado.
pub fn pasta() -> Option<std::path::PathBuf> { std::env::var_os("FORJA_FOTOS").map(Into::into) }

/// Contexto com as fontes do editor prontas, para os testes que desenham um painel.
pub fn contexto() -> egui::Context {
    let ctx = egui::Context::default();
    ctx.set_fonts(fonts::definitions());
    ctx.run_ui(Default::default(), |_| {}).textures_delta.clear();
    ctx
}

/// Roda `quadros` quadros do painel e devolve a imagem do ultimo, com 2 pixels por ponto.
pub fn foto(w: f32, h: f32, quadros: usize, mut draw: impl FnMut(&mut egui::Ui)) -> ColorImage {
    const PPP: f32 = 2.0;
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let mut tex: HashMap<TextureId, ColorImage> = HashMap::new();
    let mut last = vec![];
    for n in 0..quadros.max(2) {
        // As familias de fonte novas so valem a partir do segundo quadro.
        let mut input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h))), time: Some(n as f64 * 0.1), ..Default::default() };
        input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(PPP);
        let mut out = ctx.run_ui(input, |ui| if n > 0 {
            fonts::loaded();
            ui.painter().rect_filled(ui.max_rect(), 0, super::tokens::color::BG_SIDEBAR);
            draw(ui);
        });
        for (id, list) in out.textures_delta.set.drain() {
            for d in list {
                let egui::ImageData::Color(new) = &d.image;
                match d.pos {
                    None => { tex.insert(id, new.as_ref().clone()); }
                    Some([x, y]) => if let Some(t) = tex.get_mut(&id) {
                        for (j, l) in new.pixels.chunks(new.size[0]).enumerate() { let at = (y + j) * t.size[0] + x; t.pixels[at..at + l.len()].copy_from_slice(l); }
                    },
                }
            }
        }
        out.textures_delta.clear();
        last = out.shapes;
    }
    let (pw, ph) = ((w * PPP) as usize, (h * PPP) as usize);
    let mut img = ColorImage::filled([pw, ph], Color32::BLACK);
    for c in ctx.tessellate(last, PPP) {
        let Primitive::Mesh(m) = &c.primitive else { continue };
        let Some(t) = tex.get(&m.texture_id) else { continue };
        let clip = c.clip_rect * PPP;
        for f in m.indices.as_chunks::<3>().0 {
            let v = f.map(|i| &m.vertices[i as usize]);
            let p = v.map(|v| v.pos * PPP);
            let side = |a: egui::Pos2, b: egui::Pos2, q: egui::Pos2| (b.x - a.x) * (q.y - a.y) - (b.y - a.y) * (q.x - a.x);
            let area = side(p[0], p[1], p[2]);
            if area == 0.0 { continue; }
            let b = egui::Rect::from_points(&p).intersect(clip);
            for y in b.top().max(0.0) as usize..(b.bottom().ceil().max(0.0) as usize).min(ph) {
                for x in b.left().max(0.0) as usize..(b.right().ceil().max(0.0) as usize).min(pw) {
                    let q = egui::pos2(x as f32 + 0.5, y as f32 + 0.5);
                    if !clip.contains(q) { continue; }
                    let k = [side(p[1], p[2], q) / area, side(p[2], p[0], q) / area, side(p[0], p[1], q) / area];
                    if k.iter().any(|k| *k < 0.0) { continue; }
                    let uv = k.iter().zip(v).fold(egui::Vec2::ZERO, |s, (k, v)| s + v.uv.to_vec2() * *k);
                    let at = |u: f32, n: usize| ((u * n as f32) as usize).min(n - 1);
                    let texel = t.pixels[at(uv.y, t.size[1]) * t.size[0] + at(uv.x, t.size[0])];
                    let ink: [f32; 4] = std::array::from_fn(|i| k.iter().zip(v).map(|(k, v)| k * v.color[i] as f32).sum::<f32>() * texel[i] as f32 / 255.0);
                    let under = img.pixels[y * pw + x];
                    let mix = |i: usize| (ink[i] + under[i] as f32 * (1.0 - ink[3] / 255.0)).round().clamp(0.0, 255.0) as u8;
                    img.pixels[y * pw + x] = Color32::from_rgb(mix(0), mix(1), mix(2));
                }
            }
        }
    }
    img
}
pub fn gravar(img: &ColorImage, path: &std::path::Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let data: Vec<u8> = img.pixels.iter().flat_map(|p| p.to_array()).collect();
    image::save_buffer(path, &data, img.size[0] as u32, img.size[1] as u32, image::ColorType::Rgba8).unwrap();
}
