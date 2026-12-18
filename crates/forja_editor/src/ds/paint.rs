//! Pinceis do Brasa para telas de destaque (tela inicial, dialogos): degrade, luz suave, pontilhado e
//! sombra. Tudo desenho parado, feito so quando a tela redesenha (sem animacao, docs/LIGHTWEIGHT.md).
use bevy_egui::egui::{Color32, Mesh, Painter, Pos2, Rect, Shadow, Vec2, epaint::CornerRadius, pos2, vec2};

/// Contorno de um retangulo arredondado como poligono (para pintar degrade dentro).
fn rounded(rect: Rect, r: f32) -> Vec<Pos2> {
    let r = r.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let mut pts = vec![];
    let steps = 6;
    for (c, a0) in [(pos2(rect.right() - r, rect.top() + r), -90.0f32), (pos2(rect.right() - r, rect.bottom() - r), 0.0), (pos2(rect.left() + r, rect.bottom() - r), 90.0), (pos2(rect.left() + r, rect.top() + r), 180.0)] {
        for i in 0..=steps {
            let a = (a0 + 90.0 * i as f32 / steps as f32).to_radians();
            pts.push(c + vec2(a.cos(), a.sin()) * r);
        }
    }
    pts
}

/// Retangulo arredondado com degrade vertical (de `top` para `bottom`).
pub fn gradient(p: &Painter, rect: Rect, r: f32, top: Color32, bottom: Color32) {
    let mut m = Mesh::default();
    let at = |y: f32| top.lerp_to_gamma(bottom, ((y - rect.top()) / rect.height().max(1.0)).clamp(0.0, 1.0));
    m.colored_vertex(rect.center(), at(rect.center().y));
    let pts = rounded(rect, r);
    for q in &pts { m.colored_vertex(*q, at(q.y)); }
    let n = pts.len() as u32;
    for i in 0..n { m.add_triangle(0, 1 + i, 1 + (i + 1) % n); }
    p.add(m);
}

/// Luz suave em elipse: `inner` no centro, sumindo ate a borda.
pub fn glow(p: &Painter, center: Pos2, radius: Vec2, inner: Color32) {
    let mut m = Mesh::default();
    let rings = [(0.0, 1.0), (0.35, 0.55), (0.65, 0.22), (1.0, 0.0)];
    let seg = 72u32;
    m.colored_vertex(center, inner);
    for (k, &(t, a)) in rings.iter().enumerate().skip(1) {
        for i in 0..seg {
            let ang = i as f32 / seg as f32 * std::f32::consts::TAU;
            m.colored_vertex(center + vec2(ang.cos() * radius.x * t, ang.sin() * radius.y * t), inner.gamma_multiply(a));
        }
        let base = 1 + (k as u32 - 1) * seg;
        for i in 0..seg {
            let (a0, a1) = (base + i, base + (i + 1) % seg);
            if k == 1 { m.add_triangle(0, a0, a1); } else { let (b0, b1) = (a0 - seg, a1 - seg); m.add_triangle(b0, a0, a1); m.add_triangle(b0, a1, b1); }
        }
    }
    p.add(m);
}

/// Pontilhado discreto que some longe de `center` (fundo de "bancada").
pub fn dots(p: &Painter, rect: Rect, step: f32, color: Color32, center: Pos2, fade: f32) {
    let mut y = rect.top() + step / 2.0;
    while y < rect.bottom() {
        let mut x = rect.left() + step / 2.0;
        while x < rect.right() {
            let d = ((x - center.x).powi(2) + ((y - center.y) * 1.4).powi(2)).sqrt() / fade;
            if d < 1.0 { p.circle_filled(pos2(x, y), 0.9, color.gamma_multiply((1.0 - d).powi(2))); }
            x += step;
        }
        y += step;
    }
}

/// Sombra macia embaixo de um cartao.
pub fn shadow(p: &Painter, rect: Rect, r: u8, y: i8, blur: u8, alpha: u8) {
    p.add(Shadow { offset: [0, y], blur, spread: 0, color: Color32::from_black_alpha(alpha) }.as_shape(rect, CornerRadius::same(r)));
}
