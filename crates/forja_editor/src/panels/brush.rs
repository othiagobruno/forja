//! Pincel do mapa de blocos (`tilemap`) na aba Cena, com um mapa selecionado e o jogo parado
//! (desenho da Yasmin: docs/DESIGN_PHASE2.md, item 25).
//!
//! Painel "Blocos":
//! - as ferramentas Pintar (B), Apagar (D) e Preencher (G);
//! - a paleta com os blocos da imagem do mapa e a caixa "Bloqueia passagem" do bloco escolhido (escreve `solid_tiles`).
//!
//! Escolher um bloco ou uma ferramenta liga o pincel; Esc (ou W, E, R) desliga e o arrasto volta a girar a vista.
//!
//! Na cena, com o pincel ligado:
//! - o botao esquerdo pinta e o direito apaga, ligando as casas para o mouse rapido nao deixar buraco;
//! - ⌥ clique pega o bloco da cena (conta-gotas), e [ e ] trocam de bloco;
//! - uma pincelada e um passo de desfazer.
//!
//! LEVE: sem o mapa selecionado nada roda. A imagem dos blocos e lida uma vez quando o painel aparece e sai da
//! memoria quando ele some. As contas ficam fora do desenho, para os testes.
use crate::ds::{fonts, icons, texts::{pincel as tx, preencher}, tokens::{color as tk, radius, space, text as tt}, widgets::{Segmented, Variant, icon_button, kbd}};
use bevy::{math::{Affine3A, Vec3}, prelude::Ray3d};
use bevy_egui::egui::{self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, pos2, vec2};
use egui_phosphor::regular as ph;
use forja_core::{Tilemap, tiles};
use std::path::Path;

/// O que o botao esquerdo faz na cena com o mapa selecionado. Desligado: gira a vista, como sem pincel.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Ferramenta { #[default] Desligado, Pintar, Apagar, Preencher }
const FERRAMENTAS: [Ferramenta; 3] = [Ferramenta::Pintar, Ferramenta::Apagar, Ferramenta::Preencher];

/// Escolhas do pincel, guardadas na memoria do egui (somem com o objeto).
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Estado {
    /// Objeto dono do mapa
    pub id: String,
    pub ferramenta: Ferramenta,
    /// Bloco escolhido na paleta
    pub bloco: u32,
    /// Ultima casa da pincelada atual (a proxima liga com ela por uma linha)
    pub ultimo: Option<(i64, i64)>,
    pub pintando: bool,
}
fn eid() -> egui::Id { egui::Id::new("pincel-blocos") }
fn tid() -> egui::Id { egui::Id::new("pincel-blocos-imagem") }
/// Painel recolhido: vale para a sessao toda, nao so para um mapa.
fn rid() -> egui::Id { egui::Id::new("pincel-blocos-recolhido") }
pub fn estado(ctx: &egui::Context) -> Estado { ctx.data(|d| d.get_temp(eid())).unwrap_or_default() }
fn guardar(ctx: &egui::Context, e: Estado) { ctx.data_mut(|d| d.insert_temp(eid(), e)); }
fn do_mapa(ctx: &egui::Context, id: &str) -> Estado { let e = estado(ctx); if e.id == id { e } else { Estado { id: id.into(), ..Default::default() } } }

/// O pincel esta ligado no mapa `id`? Ligado, o arrasto pinta em vez de girar a vista.
pub fn ligado(ctx: &egui::Context, id: Option<&str>) -> bool { let e = estado(ctx); e.ferramenta != Ferramenta::Desligado && id == Some(e.id.as_str()) }
/// Liga o pincel no mapa `id` com o bloco dado (paleta e autoteste).
pub fn escolher(ctx: &egui::Context, id: &str, f: Ferramenta, bloco: u32) {
    let mut e = do_mapa(ctx, id);
    (e.ferramenta, e.bloco) = (f, bloco);
    guardar(ctx, e);
}
/// W, E ou R: a ferramenta da cena volta e o pincel desliga.
pub fn desligar(ctx: &egui::Context) { let mut e = estado(ctx); if e.ferramenta != Ferramenta::Desligado { e.ferramenta = Ferramenta::Desligado; guardar(ctx, e); } }
/// Mapa nao selecionado: esquece as escolhas e solta a imagem dos blocos.
pub fn soltar(ctx: &egui::Context) { ctx.data_mut(|d| { d.remove::<Estado>(eid()); d.remove::<Imagem>(tid()); }); }

/// O que a pessoa fez no mapa neste quadro. O texto novo do mapa ja vem pronto.
#[derive(Debug, PartialEq)]
pub enum Mudanca {
    /// Pintando ou apagando: o mapa esta assim agora (sem passo de desfazer ainda)
    Pintar(Vec<String>),
    /// Soltou o botao: fecha o passo de desfazer
    Soltou,
    /// Balde: um passo inteiro
    Preencher(Vec<String>),
    /// "Bloqueia passagem" mudou: o `solid_tiles` novo (um passo)
    Solidos(String),
}

/// Casa sob o raio, no plano do mapa (z = 0 no espaco do objeto): (coluna, linha), a linha 0 em cima.
/// Pode ser negativa (a esquerda ou acima do mapa).
pub fn celula(m: &Tilemap, to_world: Affine3A, ray: Ray3d) -> Option<(i64, i64)> {
    let inv = to_world.inverse();
    let (o, d) = (inv.transform_point3(ray.origin), inv.transform_vector3(*ray.direction));
    if d.z.abs() < 1e-6 { return None; }
    let k = -o.z / d.z;
    if k < 0.0 { return None; }
    let h = o + d * k;
    Some(m.cell(h.x, h.y))
}

/// Casas de `a` ate `b` em linha reta, sem buraco (mouse rapido entre dois quadros). Para em 4096 casas.
pub fn linha(a: (i64, i64), b: (i64, i64)) -> Vec<(i64, i64)> {
    let (dx, dy) = ((b.0 - a.0).abs(), -(b.1 - a.1).abs());
    let (sx, sy) = (if a.0 < b.0 { 1 } else { -1 }, if a.1 < b.1 { 1 } else { -1 });
    let (mut x, mut y, mut err) = (a.0, a.1, dx + dy);
    let mut out = vec![];
    loop {
        out.push((x, y));
        if (x, y) == b || out.len() >= 4096 { return out; }
        let e2 = 2 * err;
        if e2 >= dy { err += dy; x += sx; }
        if e2 <= dx { err += dx; y += sy; }
    }
}

/// Troca os blocos e devolve o texto novo do mapa, ou None se nada mudou. A esquerda ou acima do mapa nao
/// pinta; a direita e abaixo o mapa cresce.
pub fn pintar(m: &Tilemap, cells: &[(i64, i64)], t: Option<u32>) -> Option<Vec<String>> {
    let mut g = m.grid();
    let mut mudou = false;
    for &(x, y) in cells { if g.get(x, y) != t && g.set(x, y, t) { mudou = true; } }
    mudou.then(|| g.text())
}
/// Balde: troca a area ligada do mesmo bloco, dentro do tamanho atual. None se nada mudou.
pub fn preencher_area(m: &Tilemap, c: (i64, i64), t: Option<u32>) -> Option<Vec<String>> {
    let mut g = m.grid();
    if c.0 < 0 || c.1 < 0 || c.0 >= g.width() as i64 || c.1 >= g.height() as i64 || g.get(c.0, c.1) == t { return None; }
    g.fill(c.0, c.1, t);
    Some(g.text())
}
/// `solid_tiles` com o bloco marcado ou desmarcado, na ordem dos blocos. Sem `solid_tiles` todos bloqueiam: o
/// primeiro desmarcado faz o campo nascer com todas as letras menos a dele.
pub fn solidos(m: &Tilemap, bloco: u32, bloqueia: bool) -> String {
    (0..m.tiles()).filter(|&t| if t == bloco { bloqueia } else { m.solid(t) }).map(tiles::letter).collect()
}

/// Lado do bloco na paleta: os blocos de uma linha da imagem cabem nos 208 do painel, entre 20 e 40.
pub fn lado(colunas: u32) -> f32 { ((208.0 - space::S2 * (colunas.max(1) - 1) as f32) / colunas.max(1) as f32).floor().clamp(20.0, 40.0) }
/// Pedaco da imagem do bloco `b` (0 a 1).
fn uv(m: &Tilemap, b: u32) -> Rect {
    let (cols, rows) = (m.columns.max(1) as f32, m.rows.max(1) as f32);
    let (c, l) = ((b % m.columns.max(1)) as f32, (b / m.columns.max(1)) as f32);
    Rect::from_min_max(pos2(c / cols, l / rows), pos2((c + 1.0) / cols, (l + 1.0) / rows))
}

/// Desenha o contorno do mapa, a grade, a casa sob o mouse e a posicao (chip preso pelo canto de baixo a esquerda
/// em `canto`) e trata o mouse e os atalhos. Devolve se o pincel esta com o mouse (o clique nao escolhe outro objeto
/// e o arrasto nao gira a vista) e as mudancas.
#[allow(clippy::too_many_arguments)] // mesmo jeito da rede de caminhos: pintor, entrada, mapa e projecao
pub fn cena(p: &egui::Painter, ui: &egui::Ui, r: &egui::Response, root: &Path, id: &str, m: &Tilemap, to_world: Affine3A, show: &impl Fn(Vec3) -> Option<Pos2>, ray_at: &impl Fn(Pos2) -> Option<Ray3d>, mouse: Option<Pos2>, canto: Pos2) -> (bool, Vec<Mudanca>) {
    let ctx = ui.ctx().clone();
    let mut e = do_mapa(&ctx, id);
    let n = m.tiles().min(MAX_BLOCOS);
    let s = m.tile_size.max(1e-3);
    let ponto = |c: f32, l: f32| show(to_world.transform_point3(Vec3::new(c * s, -l * s, 0.0)));
    let quadra = |c0: f32, l0: f32, c1: f32, l1: f32| -> Option<[Pos2; 4]> { Some([ponto(c0, l0)?, ponto(c1, l0)?, ponto(c1, l1)?, ponto(c0, l1)?]) };
    let g = m.grid();
    let (w, h) = (g.width(), g.height());
    // Contorno do mapa, tracejado: o pincel pinta dentro dele e o mapa cresce para a direita e para baixo.
    let borda = if w > 0 && h > 0 { quadra(0.0, 0.0, w as f32, h as f32) } else { None };
    if let Some(q) = borda { p.extend(egui::Shape::dashed_line(&[q[0], q[1], q[2], q[3], q[0]], Stroke::new(1.0, tk::BORDER_STRONG.gamma_multiply(0.7)), 6.0, 4.0)); }
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("pincel-borda"), borda));
    // Atalhos, so sem campo de texto em foco (o painel esta na tela sempre que esta funcao roda).
    if !ctx.egui_wants_keyboard_input() {
        use egui::{Key, Modifiers as M};
        ui.ctx().input_mut(|i| {
            for (k, f) in [(Key::B, Ferramenta::Pintar), (Key::D, Ferramenta::Apagar), (Key::G, Ferramenta::Preencher)] { if i.consume_key(M::NONE, k) { e.ferramenta = f; } }
            if i.consume_key(M::NONE, Key::Escape) { e.ferramenta = Ferramenta::Desligado; }
            if n > 0 && i.consume_key(M::NONE, Key::OpenBracket) { e.bloco = (e.bloco + n - 1) % n; }
            if n > 0 && i.consume_key(M::NONE, Key::CloseBracket) { e.bloco = (e.bloco + 1) % n; }
        });
    }
    let mut out = vec![];
    if e.ferramenta == Ferramenta::Desligado {
        if e.pintando { out.push(Mudanca::Soltou); }
        (e.pintando, e.ultimo) = (false, None);
        guardar(&ctx, e);
        return (false, out);
    }
    // Grade dentro do contorno, so com o bloco grande o bastante na tela para ajudar.
    if let (Some(a), Some(b)) = (ponto(0.0, 0.0), ponto(1.0, 0.0)) && a.distance(b) >= 6.0 && w + h <= 1024 {
        let fio = Stroke::new(1.0, Color32::from_white_alpha(15));
        let clip = p.clip_rect();
        let risca = |x: Option<Pos2>, y: Option<Pos2>| if let (Some(x), Some(y)) = (x, y) && clip.intersects(Rect::from_two_pos(x, y)) { p.line_segment([x, y], fio); };
        for c in 1..w { risca(ponto(c as f32, 0.0), ponto(c as f32, h as f32)); }
        for l in 1..h { risca(ponto(0.0, l as f32), ponto(w as f32, l as f32)); }
    }
    let (esq, dir, alt) = ui.input(|i| (i.pointer.primary_down(), i.pointer.secondary_down(), i.modifiers.alt));
    let cell = mouse.and_then(ray_at).and_then(|ray| celula(m, to_world, ray));
    let dentro = cell.filter(|c| c.0 >= 0 && c.1 >= 0);
    let apaga = dir || e.ferramenta == Ferramenta::Apagar;
    if let Some((c, l)) = cell && let Some(q) = quadra(c as f32, l as f32, c as f32 + 1.0, l as f32 + 1.0) {
        if dentro.is_none() {
            p.add(egui::Shape::closed_line(q.to_vec(), Stroke::new(1.5, tk::TEXT_DISABLED)));
        } else if apaga {
            p.add(egui::Shape::convex_polygon(q.to_vec(), tk::DANGER.gamma_multiply(0.18), Stroke::new(1.5, tk::DANGER)));
        } else if e.ferramenta == Ferramenta::Preencher {
            p.add(egui::Shape::convex_polygon(q.to_vec(), tk::ACCENT_MUTED, Stroke::new(1.5, tk::ACCENT)));
        } else {
            // Pintar: o bloco escolhido a 60% na casa, para ver antes de pintar.
            if let Some(t) = imagem(&ctx, root, m) {
                let u = uv(m, e.bloco);
                let mut mesh = egui::Mesh::with_texture(t.id());
                let cor = Color32::WHITE.gamma_multiply(0.6);
                for (pos, uv) in q.into_iter().zip([u.left_top(), u.right_top(), u.right_bottom(), u.left_bottom()]) { mesh.vertices.push(egui::epaint::Vertex { pos, uv, color: cor }); }
                mesh.indices = vec![0, 1, 2, 0, 2, 3];
                p.add(egui::Shape::mesh(mesh));
            }
            p.add(egui::Shape::closed_line(q.to_vec(), Stroke::new(1.5, tk::ACCENT)));
        }
        if r.hovered() { ctx.set_cursor_icon(egui::CursorIcon::Crosshair); }
        // Posicao da casa, para quem usa tile_at no script.
        let t = preencher(tx::POSICAO, &[("c", &c), ("l", &l)]);
        let gl = p.layout_no_wrap(t, FontId::monospace(tt::CAPTION), tk::TEXT_SECONDARY);
        let caixa = Rect::from_min_size(canto - vec2(0.0, gl.size().y + space::S4 * 2.0), gl.size() + vec2(space::S8 * 2.0, space::S4 * 2.0));
        p.rect_filled(caixa, radius::SM, tk::BG_ELEVATED.gamma_multiply(0.9));
        p.galley(caixa.min + vec2(space::S8, space::S4), gl, tk::TEXT_SECONDARY);
    }
    let apertado = r.is_pointer_button_down_on() && (esq || dir);
    if alt {
        // ⌥ clique: conta-gotas, pega o bloco da casa e volta para Pintar.
        if r.clicked() && let Some(t) = dentro.and_then(|c| g.get(c.0, c.1)) { (e.bloco, e.ferramenta) = (t, Ferramenta::Pintar); }
    } else if e.ferramenta == Ferramenta::Preencher {
        let t = if dir { None } else { Some(e.bloco) };
        if (r.clicked() || r.secondary_clicked()) && let Some(c) = dentro && let Some(novo) = preencher_area(m, c, t) { out.push(Mudanca::Preencher(novo)); }
    } else if apertado {
        if let Some(c) = dentro && e.ultimo != Some(c) {
            let cells = e.ultimo.map_or_else(|| vec![c], |u| linha(u, c));
            e.ultimo = Some(c);
            if let Some(novo) = pintar(m, &cells, if apaga { None } else { Some(e.bloco) }) { out.push(Mudanca::Pintar(novo)); }
        }
        e.pintando = true;
    }
    if !apertado && e.pintando {
        (e.pintando, e.ultimo) = (false, None);
        out.push(Mudanca::Soltou);
    }
    guardar(&ctx, e);
    (true, out)
}

/// Imagem dos blocos na memoria: chave (caminho e nitidez) e textura (None quando o arquivo nao abre, para nao
/// tentar de novo a cada quadro).
#[derive(Clone)]
struct Imagem(String, Option<egui::TextureHandle>);

/// Lado maximo da imagem mostrada na paleta.
const MAX: u32 = 4096;
/// Teto de blocos na paleta.
const MAX_BLOCOS: u32 = 4096;
fn imagem(ctx: &egui::Context, root: &Path, m: &Tilemap) -> Option<egui::TextureHandle> {
    let chave = format!("{}|{}", m.image, m.pixel_art);
    if let Some(Imagem(k, t)) = ctx.data(|d| d.get_temp::<Imagem>(tid())) && k == chave { return t; }
    let t = (!m.image.is_empty()).then(|| image::ImageReader::open(root.join(&m.image)).ok()?.with_guessed_format().ok()?.decode().ok()).flatten().map(|img| {
        let img = if img.width().max(img.height()) > MAX { img.resize(MAX, MAX, image::imageops::FilterType::Triangle) } else { img };
        let rgba = img.to_rgba8();
        let filtro = if m.pixel_art { egui::TextureOptions::NEAREST } else { egui::TextureOptions::LINEAR };
        ctx.load_texture("pincel-blocos", egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw()), filtro)
    });
    ctx.data_mut(|d| d.insert_temp(tid(), Imagem(chave, t.clone())));
    t
}

/// Xadrez de 8 px atras do bloco, para o transparente aparecer.
fn xadrez(p: &egui::Painter, r: Rect) {
    p.rect_filled(r, 0, tk::BG_INPUT);
    let k = 8.0;
    let (nx, ny) = ((r.width() / k).ceil() as i32, (r.height() / k).ceil() as i32);
    for y in 0..ny { for x in 0..nx {
        if (x + y) % 2 == 1 { p.rect_filled(Rect::from_min_size(r.min + vec2(x as f32 * k, y as f32 * k), vec2(k, k)).intersect(r), 0, tk::BG_CONTROL); }
    } }
}
/// Um bloco da imagem desenhado em `r`.
fn bloco(p: &egui::Painter, r: Rect, t: &egui::TextureHandle, m: &Tilemap, b: u32) {
    xadrez(p, r);
    let mut mesh = egui::Mesh::with_texture(t.id());
    mesh.add_rect_with_uv(r, uv(m, b), Color32::WHITE);
    p.add(egui::Shape::mesh(mesh));
}

/// Largura do painel e o preenchimento dele.
const LARGURA: f32 = 232.0;
const DENTRO: f32 = 12.0;

/// Caixa de marcar do painel: 16 pt, ACCENT cheia com visto branco quando marcada, rotulo 12 TEXT_PRIMARY. A linha
/// inteira responde ao clique. Devolve o valor novo quando mudou.
fn marcar(ui: &mut egui::Ui, on: bool, rotulo: &str) -> Option<bool> {
    let g = ui.painter().layout_no_wrap(rotulo.into(), FontId::proportional(tt::SMALL), tk::TEXT_PRIMARY);
    let (r, resp) = ui.allocate_exact_size(vec2(16.0 + space::S8 + g.size().x, 16.0_f32.max(g.size().y)), Sense::click());
    let caixa = Rect::from_min_size(pos2(r.left(), r.center().y - 8.0), vec2(16.0, 16.0));
    let p = ui.painter();
    if on {
        p.rect_filled(caixa, 4, tk::ACCENT);
        let v = |x: f32, y: f32| caixa.min + vec2(x, y);
        p.line_segment([v(4.0, 8.5), v(7.0, 11.5)], Stroke::new(1.8, Color32::WHITE));
        p.line_segment([v(7.0, 11.5), v(12.0, 5.0)], Stroke::new(1.8, Color32::WHITE));
    } else {
        p.rect(caixa, 4, tk::BG_INPUT, Stroke::new(1.0, if resp.hovered() { tk::BORDER_STRONG } else { tk::BORDER_INPUT }), StrokeKind::Inside);
    }
    p.galley(pos2(caixa.right() + space::S8, r.center().y - g.size().y / 2.0), g, tk::TEXT_PRIMARY);
    resp.clicked().then_some(!on)
}

/// Painel "Blocos", preso pelo canto de cima a direita em `at`; `max_altura` e o espaco ate o pe da cena. Devolve a
/// mudanca do "Bloqueia passagem".
pub fn painel(ctx: &egui::Context, at: Pos2, max_altura: f32, root: &Path, id: &str, m: &Tilemap) -> Vec<Mudanca> {
    let mut e = do_mapa(ctx, id);
    let tex = imagem(ctx, root, m);
    let n = m.tiles().min(MAX_BLOCOS);
    if e.bloco >= n { e.bloco = 0; }
    let mut recolhido = ctx.data(|d| d.get_temp::<bool>(rid())).unwrap_or(false);
    let mut out = vec![];
    let on = e.ferramenta != Ferramenta::Desligado;
    egui::Area::new(egui::Id::new("pincel-painel")).pivot(Align2::RIGHT_TOP).fixed_pos(at).show(ctx, |ui| {
        egui::Frame::new().fill(tk::BG_ELEVATED).stroke(Stroke::new(1.0, if on { tk::ACCENT } else { tk::BORDER_DEFAULT })).corner_radius(radius::MD)
            .shadow(ui.visuals().popup_shadow).inner_margin(DENTRO).show(ui, |ui| {
            ui.set_width(LARGURA - 2.0 * DENTRO);
            // Cabecalho: icone, nome, "Esc" com o pincel ligado e o botao de recolher.
            ui.horizontal(|ui| {
                ui.label(icons::icon(ph::GRID_FOUR).size(14.0).color(tk::ICON));
                ui.label(egui::RichText::new(tx::TITULO.get()).font(fonts::semibold(tt::SMALL)).color(tk::TEXT_PRIMARY));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let seta = if recolhido { ph::CARET_LEFT } else { icons::CARET_DOWN };
                    if ui.add(icon_button(seta, tx::RECOLHER.get()).variant(Variant::Ghost)).clicked() { recolhido = !recolhido; }
                    if on { kbd(ui, "Esc"); }
                });
            });
            if recolhido { return; }
            let Some(t) = &tex else {
                ui.add_space(space::S4);
                ui.label(egui::RichText::new(tx::SEM_TILESET.get()).size(tt::SMALL).color(tk::TEXT_SECONDARY));
                return;
            };
            ui.add_space(space::S8);
            // Ferramentas (so icones, como W/E/R) e o bloco atual.
            ui.horizontal(|ui| {
                let opts = [(ph::PAINT_BRUSH, tx::PINTAR.get(), "B"), (ph::ERASER, tx::APAGAR.get(), "D"), (ph::PAINT_BUCKET, tx::PREENCHER.get(), "G")];
                let mut i = FERRAMENTAS.iter().position(|f| *f == e.ferramenta).unwrap_or(usize::MAX);
                ui.add(Segmented::new(&mut i, &opts).compact());
                if let Some(f) = FERRAMENTAS.get(i) { e.ferramenta = *f; }
                ui.add_space(space::S8);
                let (r, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                bloco(&ui.painter().with_clip_rect(r), r, t, m, e.bloco);
                ui.painter().rect_stroke(r, 4, Stroke::new(1.0, tk::BORDER_DEFAULT), StrokeKind::Outside);
                ui.label(egui::RichText::new(preencher(tx::BLOCO, &[("n", &e.bloco)])).size(tt::SMALL).color(tk::TEXT_SECONDARY));
            });
            ui.add_space(space::S8);
            // Paleta: a imagem cortada nos blocos, na mesma arrumacao. Ate 6 linhas; com a cena baixa, encolhe e rola
            // antes do resto do painel (o resto ocupa ~190 pt).
            let l = lado(m.columns);
            let alto = (l * 6.0 + space::S2 * 5.0).min((max_altura - 190.0).max(l));
            egui::ScrollArea::vertical().max_height(alto).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(space::S2, space::S2);
                // A mesma arrumacao da imagem quando cabe (ate 9 colunas); mais que isso, quebra a linha.
                let cols = m.columns.max(1);
                let cabe = cols as f32 * (l + space::S2) <= LARGURA - 2.0 * DENTRO + space::S2;
                let mut celula = |ui: &mut egui::Ui, b: u32| {
                    let (r, resp) = ui.allocate_exact_size(vec2(l, l), Sense::click());
                    if !ui.is_rect_visible(r) { return; }
                    bloco(ui.painter(), r, t, m, b);
                    let escolhido = b == e.bloco;
                    if escolhido { ui.painter().rect_stroke(r, 0, Stroke::new(2.0, tk::ACCENT), StrokeKind::Inside); }
                    else if resp.hovered() { ui.painter().rect_stroke(r, 0, Stroke::new(1.0, tk::BORDER_STRONG), StrokeKind::Inside); }
                    let letra = tiles::letter(b).to_string();
                    if resp.on_hover_text(preencher(tx::BLOCO_DICA, &[("n", &b), ("letra", &letra)])).clicked() {
                        e.bloco = b;
                        if matches!(e.ferramenta, Ferramenta::Desligado | Ferramenta::Apagar) { e.ferramenta = Ferramenta::Pintar; }
                    }
                };
                if cabe { for y in 0..n.div_ceil(cols) { ui.horizontal(|ui| for b in (y * cols..(y + 1) * cols).filter(|b| *b < n) { celula(ui, b); }); } }
                else { ui.horizontal_wrapped(|ui| for b in 0..n { celula(ui, b); }); }
            });
            ui.add_space(space::S8);
            if let Some(b) = marcar(ui, m.solid(e.bloco), tx::BLOQUEIA.get()) { out.push(Mudanca::Solidos(solidos(m, e.bloco, b))); }
            ui.add_space(space::S4);
            ui.label(egui::RichText::new(tx::DICA.get()).size(tt::SMALL).color(tk::TEXT_MUTED));
            // Linha propria, sem quebrar entre a tecla e o resto.
            ui.label(egui::RichText::new(tx::CONTA_GOTAS.get().replacen("⌥ ", "⌥\u{a0}", 1)).size(tt::SMALL).color(tk::TEXT_MUTED));
        });
    });
    ctx.data_mut(|d| d.insert_temp(rid(), recolhido));
    guardar(ctx, e);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::Dir3;
    use bevy_egui::egui::{Event, PointerButton, RawInput};

    fn mapa(linhas: &[&str]) -> Tilemap {
        serde_json::from_value(serde_json::json!({"image": "images/tilemap.png", "columns": 4, "rows": 2, "tile_size": 1.0, "map": linhas})).unwrap()
    }
    #[test]
    fn linha_nao_deixa_buraco() {
        assert_eq!(linha((0, 0), (3, 0)), vec![(0, 0), (1, 0), (2, 0), (3, 0)]);
        assert_eq!(linha((2, 2), (0, 0)), vec![(2, 2), (1, 1), (0, 0)]);
        let l = linha((0, 0), (7, 3));
        assert_eq!((l.first(), l.last(), l.len()), (Some(&(0, 0)), Some(&(7, 3)), 8));
        assert!(l.windows(2).all(|w| (w[0].0 - w[1].0).abs() <= 1 && (w[0].1 - w[1].1).abs() <= 1), "vizinhos: {l:?}");
        assert_eq!(linha((0, 0), (100_000, 0)).len(), 4096, "teto");
    }
    #[test]
    fn pintar_apagar_balde_e_bloqueio() {
        let m = mapa(&["....", "1111"]);
        assert_eq!(pintar(&m, &[(1, 0), (2, 0)], Some(3)), Some(vec![".33.".into(), "1111".into()]));
        assert_eq!(pintar(&m, &[(0, 0)], None), None, "apagar o vazio nao muda nada");
        assert_eq!(pintar(&m, &[(-1, 0)], Some(3)), None, "a esquerda do mapa nao pinta");
        assert_eq!(pintar(&m, &[(5, 2)], Some(2)), Some(vec!["......".into(), "1111..".into(), ".....2".into()]), "cresce para a direita e para baixo");
        assert_eq!(preencher_area(&m, (0, 1), Some(5)), Some(vec!["....".into(), "5555".into()]));
        assert_eq!(preencher_area(&m, (0, 0), Some(5)), Some(vec!["5555".into(), "1111".into()]));
        assert_eq!(preencher_area(&m, (9, 0), Some(5)), None, "balde fora do mapa nao cresce");
        // Sem solid_tiles todos bloqueiam: desmarcar o 2 deixa os outros 7.
        assert_eq!(solidos(&m, 2, false), "0134567");
        let mut m = m;
        m.solid_tiles = Some("13".into());
        assert_eq!((solidos(&m, 0, true), solidos(&m, 3, false)), ("013".into(), "1".into()));
        assert_eq!((lado(4), lado(1), lado(16)), (40.0, 40.0, 20.0));
        assert_eq!(lado(8), 24.0);
    }
    #[test]
    fn raio_acha_a_casa_no_plano_do_objeto() {
        let m = mapa(&["...."]);
        let at = Affine3A::from_translation(Vec3::new(-6.0, 3.0, 0.0));
        // Olhando de frente (eixo -Z): o ponto (-6 + 2,5; 3 - 0,5) e o meio da casa (2, 0).
        let r = Ray3d::new(Vec3::new(-3.5, 2.5, 10.0), Dir3::NEG_Z);
        assert_eq!(celula(&m, at, r), Some((2, 0)));
        assert_eq!(celula(&m, at, Ray3d::new(Vec3::new(-6.5, 3.5, 10.0), Dir3::NEG_Z)), Some((-1, -1)), "a esquerda e acima");
        assert_eq!(celula(&m, at, Ray3d::new(Vec3::new(0.0, 0.0, 10.0), Dir3::X)), None, "raio paralelo ao mapa");
        assert_eq!(celula(&m, at, Ray3d::new(Vec3::new(-3.5, 2.5, 10.0), Dir3::Z)), None, "mapa atras do raio");
    }

    /// Vista de frente: 1 m = 20 px, o canto de cima a esquerda do mapa em (100, 100).
    const S: f32 = 20.0;
    fn show(v: Vec3) -> Option<Pos2> { Some(pos2(100.0 + v.x * S, 100.0 - v.y * S)) }
    fn ray(m: Pos2) -> Option<Ray3d> { Some(Ray3d::new(Vec3::new((m.x - 100.0) / S, -(m.y - 100.0) / S, 50.0), Dir3::NEG_Z)) }
    fn centro(c: i64, l: i64) -> Pos2 { pos2(100.0 + (c as f32 + 0.5) * S, 100.0 + (l as f32 + 0.5) * S) }
    fn raiz() -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("forja-pincel-{}", std::process::id()));
        std::fs::create_dir_all(root.join("images")).unwrap();
        std::fs::write(root.join("images/tilemap.png"), include_bytes!("../../assets/2d/tilemap.png")).unwrap();
        root
    }

    /// Robo do egui: um quadro da cena com os eventos dados; devolve as mudancas.
    fn quadro(ctx: &egui::Context, m: &Tilemap, ev: Vec<Event>, alt: bool) -> (bool, Vec<Mudanca>) {
        let mut ev = ev;
        ev.insert(0, Event::ModifiersChanged(egui::Modifiers { alt, ..Default::default() }));
        let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 400.0))), events: ev, ..Default::default() };
        let mut out = (false, vec![]);
        ctx.run_ui(input, |ui| {
            let r = ui.allocate_rect(ui.max_rect(), Sense::click_and_drag());
            let mouse = ui.input(|i| i.pointer.interact_pos());
            out = cena(&ui.painter().clone(), ui, &r, Path::new("/nao/existe"), "mapa", m, Affine3A::IDENTITY, &show, &ray, mouse, pos2(12.0, 388.0));
        }).textures_delta.clear();
        out
    }
    fn mover(p: Pos2) -> Event { Event::PointerMoved(p) }
    fn botao(p: Pos2, b: PointerButton, down: bool) -> Event { Event::PointerButton { pos: p, button: b, pressed: down, modifiers: Default::default() } }
    fn tecla(k: egui::Key) -> Event { Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() } }

    #[test]
    fn robo_pinta_apaga_enche_e_pega_o_bloco() {
        let ctx = egui::Context::default();
        let mut m = mapa(&["........", "11111111"]);
        // Desligado: o mapa so ganha contorno, o mouse e da vista.
        assert_eq!(quadro(&ctx, &m, vec![mover(centro(1, 0))], false), (false, vec![]));
        escolher(&ctx, "mapa", Ferramenta::Pintar, 3);
        // Pincelada rapida de (1,0) a (5,0) em dois quadros: a linha entre eles tambem pinta.
        quadro(&ctx, &m, vec![mover(centro(1, 0))], false);
        let mut ultimo = None;
        for ev in [vec![botao(centro(1, 0), PointerButton::Primary, true)], vec![mover(centro(5, 0))]] {
            let (hot, ch) = quadro(&ctx, &m, ev, false);
            assert!(hot);
            for c in ch { if let Mudanca::Pintar(t) = c { ultimo = Some(t); } }
        }
        assert_eq!(ultimo, Some(vec![".33333..".to_string(), "11111111".to_string()]));
        m.map = ultimo.unwrap();
        let (_, ch) = quadro(&ctx, &m, vec![botao(centro(5, 0), PointerButton::Primary, false)], false);
        assert_eq!(ch, vec![Mudanca::Soltou], "soltar fecha o passo");
        // A esquerda do mapa nao pinta.
        quadro(&ctx, &m, vec![mover(pos2(90.0, 110.0))], false);
        let (_, ch) = quadro(&ctx, &m, vec![botao(pos2(90.0, 110.0), PointerButton::Primary, true)], false);
        assert!(ch.is_empty(), "{ch:?}");
        quadro(&ctx, &m, vec![botao(pos2(90.0, 110.0), PointerButton::Primary, false)], false);
        // Botao direito apaga, mesmo com Pintar.
        quadro(&ctx, &m, vec![mover(centro(2, 1))], false);
        let (_, ch) = quadro(&ctx, &m, vec![botao(centro(2, 1), PointerButton::Secondary, true)], false);
        assert_eq!(ch, vec![Mudanca::Pintar(vec![".33333..".into(), "11.11111".into()])]);
        quadro(&ctx, &m, vec![botao(centro(2, 1), PointerButton::Secondary, false)], false);
        // G e o balde; no vazio de cima.
        quadro(&ctx, &m, vec![tecla(egui::Key::G)], false);
        escolher(&ctx, "mapa", Ferramenta::Preencher, 2);
        let (_, ch) = quadro(&ctx, &m, vec![mover(centro(7, 0)), botao(centro(7, 0), PointerButton::Primary, true), botao(centro(7, 0), PointerButton::Primary, false)], false);
        assert_eq!(ch, vec![Mudanca::Preencher(vec![".3333322".into(), "11111111".into()])]);
        // ⌥ clique pega o bloco 3 da cena e volta para Pintar, sem pintar nada.
        let (_, ch) = quadro(&ctx, &m, vec![mover(centro(3, 0)), botao(centro(3, 0), PointerButton::Primary, true), botao(centro(3, 0), PointerButton::Primary, false)], true);
        assert!(ch.is_empty(), "{ch:?}");
        assert_eq!((estado(&ctx).bloco, estado(&ctx).ferramenta), (3, Ferramenta::Pintar));
        // ] passa para o proximo bloco, [ volta; D e Apagar; Esc desliga.
        quadro(&ctx, &m, vec![tecla(egui::Key::CloseBracket)], false);
        assert_eq!(estado(&ctx).bloco, 4);
        quadro(&ctx, &m, vec![tecla(egui::Key::OpenBracket), tecla(egui::Key::D)], false);
        assert_eq!((estado(&ctx).bloco, estado(&ctx).ferramenta), (3, Ferramenta::Apagar));
        quadro(&ctx, &m, vec![tecla(egui::Key::Escape)], false);
        assert!(!ligado(&ctx, Some("mapa")));
    }

    /// Paleta: clicar num bloco liga o pincel com ele; a caixa "Bloqueia passagem" escreve solid_tiles.
    #[test]
    fn robo_na_paleta() {
        let root = raiz();
        let m = mapa(&["...."]);
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let rodar = |ev: Vec<Event>| -> Vec<Mudanca> {
            let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 500.0))), events: ev, ..Default::default() };
            let mut out = vec![];
            ctx.run_ui(input, |ui| { out = painel(ui.ctx(), pos2(588.0, 12.0), 476.0, &root, "mapa", &m); }).textures_delta.clear();
            out
        };
        for _ in 0..3 { rodar(vec![]); }
        // Os blocos de 40 px comecam abaixo do cabecalho e das ferramentas: procura o bloco 5 pela posicao da area.
        let area = ctx.memory(|mm| mm.area_rect(egui::Id::new("pincel-painel"))).expect("painel na tela");
        let mut achou = None;
        for y in (area.top() as i32..area.bottom() as i32).step_by(4) {
            let p = pos2(area.left() + DENTRO + 40.0 + space::S2 + 20.0, y as f32);
            rodar(vec![mover(p)]);
            rodar(vec![botao(p, PointerButton::Primary, true), botao(p, PointerButton::Primary, false)]);
            // Descendo, o mouse passa antes pelas ferramentas (Preencher, na mesma coluna): o bloco e o que muda.
            if estado(&ctx).bloco != 0 { achou = Some((p, estado(&ctx).bloco)); break; }
        }
        let (p, b) = achou.expect("um clique na paleta escolhe o bloco");
        assert_eq!(b, 1, "segunda coluna, primeira linha");
        // Segunda linha, com o pincel desligado: o bloco 5, e o pincel liga em Pintar.
        escolher(&ctx, "mapa", Ferramenta::Desligado, 1);
        let q = p + vec2(0.0, 40.0 + space::S2);
        rodar(vec![mover(q)]);
        rodar(vec![botao(q, PointerButton::Primary, true), botao(q, PointerButton::Primary, false)]);
        assert_eq!((estado(&ctx).bloco, estado(&ctx).ferramenta), (5, Ferramenta::Pintar), "a paleta guarda a arrumacao da imagem (4 por linha)");
        let cx = ctx.memory(|mm| mm.area_rect(egui::Id::new("pincel-painel"))).unwrap();
        let mut sol = None;
        // q esta perto da borda de cima do bloco 5 (a busca acha o primeiro ponto que responde): desce um bloco inteiro.
        for y in ((q.y as i32 + 46)..cx.bottom() as i32).step_by(4) {
            let c = pos2(cx.left() + DENTRO + 8.0, y as f32);
            rodar(vec![mover(c)]);
            for m in rodar(vec![botao(c, PointerButton::Primary, true), botao(c, PointerButton::Primary, false)]) { if let Mudanca::Solidos(s) = m { sol = Some(s); } }
            if sol.is_some() { break; }
        }
        assert_eq!(sol.as_deref(), Some("0123467"), "desmarcar o 5 tira so a letra dele");
        let _ = std::fs::remove_dir_all(root);
    }

    /// Mapa grande (256 x 256 casas): um quadro do pincel pintando, com grade e contorno, fica abaixo de 3 ms em
    /// release. Sem o mapa selecionado, nada disso roda.
    #[test]
    fn mapa_grande_pinta_rapido() {
        let linhas: Vec<String> = (0..256).map(|y| (0..256).map(|x| if (x + y) % 3 == 0 { '1' } else { '.' }).collect()).collect();
        let mut m = mapa(&[]);
        m.map = linhas;
        let ctx = egui::Context::default();
        escolher(&ctx, "mapa", Ferramenta::Pintar, 2);
        quadro(&ctx, &m, vec![mover(centro(0, 0)), botao(centro(0, 0), PointerButton::Primary, true)], false);
        let t = std::time::Instant::now();
        for k in 1..=10 { quadro(&ctx, &m, vec![mover(centro(k, k))], false); }
        let ms = t.elapsed().as_secs_f64() * 100.0;
        eprintln!("pincel num mapa de 256 x 256: {ms:.2} ms por quadro ({})", if cfg!(debug_assertions) { "debug" } else { "release" });
        assert!(ms < if cfg!(debug_assertions) { 60.0 } else { 3.0 }, "{ms} ms");
    }

    /// Balde num mapa de 200 x 50 todo vazio (10 mil casas trocadas): < 100 ms (criterio F25).
    #[test]
    fn balde_num_mapa_de_200_por_50() {
        let mut m = mapa(&[]);
        m.map = vec![".".repeat(200); 50];
        let t = std::time::Instant::now();
        let novo = preencher_area(&m, (0, 0), Some(1)).unwrap();
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        eprintln!("balde em 200 x 50: {ms:.2} ms ({})", if cfg!(debug_assertions) { "debug" } else { "release" });
        assert!(novo.iter().all(|l| l == &"1".repeat(200)));
        assert!(ms < 100.0, "{ms} ms");
    }
    /// Memoria do desfazer depois de 100 pinceladas num mapa de 200 x 50: cada passo guarda o objeto do mapa de antes
    /// (o texto do mapa), nao a cena inteira.
    #[test]
    fn memoria_do_desfazer_em_100_pinceladas() {
        let mut s: forja_core::Scene = serde_json::from_value(serde_json::json!({"objects": [
            {"id": "mapa", "components": {"tilemap": {"image": "images/tilemap.png", "columns": 4, "rows": 2, "map": vec![".".repeat(200); 50]}}},
            {"id": "outro", "components": {"mesh": {"shape": "box"}}}]})).unwrap();
        let mut bytes = 0;
        for k in 0..100 {
            let antes = s.clone();
            let m = s.objects[0].components.tilemap.as_mut().unwrap();
            m.map = pintar(m, &linha((k, 10), (k, 20)), Some(2)).unwrap();
            if let Some(crate::delta::Delta::Parts { old, .. }) = crate::delta::Delta::new(&antes, &s) {
                assert_eq!(old.len(), 1, "so o mapa entra no passo");
                bytes += old.iter().map(|o| serde_json::to_vec(&o.1).unwrap().len()).sum::<usize>();
            }
        }
        eprintln!("desfazer de 100 pinceladas num mapa de 200 x 50: {} KB", bytes / 1024);
        assert!(bytes < 2 * 1024 * 1024, "{bytes} bytes");
    }

    /// Foto do painel e do pincel na cena (FORJA_FOTOS), com a imagem de blocos que o editor poe no projeto.
    #[test]
    fn foto_do_pincel() {
        let Some(dir) = crate::ds::photo::pasta() else { return };
        let root = raiz();
        let m = mapa(&["............", "........22..", "...33.......", "000000000000", "111111111111"]);
        let img = crate::ds::photo::foto(760.0, 420.0, 3, |ui| {
            crate::theme::apply(ui.ctx());
            escolher(ui.ctx(), "mapa", Ferramenta::Pintar, 3);
            let r = ui.allocate_rect(ui.max_rect(), Sense::click_and_drag());
            cena(&ui.painter().clone(), ui, &r, &root, "mapa", &m, Affine3A::IDENTITY, &show, &ray, Some(centro(6, 2)), pos2(12.0, 408.0));
            painel(ui.ctx(), pos2(748.0, 12.0), 396.0, &root, "mapa", &m);
        });
        crate::ds::photo::gravar(&img, &dir.join("cena-pincel-blocos.png"));
        let _ = std::fs::remove_dir_all(root);
    }
}
