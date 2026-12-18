//! Galeria dos efeitos de particulas (F26, desenho da Yasmin em docs/DESIGN_PHASE2.md, secao 26): a grade no
//! inspetor, com os grupos "Do projeto" e "Biblioteca" em ate 2 linhas cada, e a janela "Ver todos", com busca e as
//! categorias do arquivo do efeito. Nome, descricao, grupo e imagem vem do arquivo do efeito (`.particles.json`).
//! LEVE: nada anima; a miniatura so e lida quando o cartao aparece na tela e sai da memoria quando a galeria some
//! (`ds::miniaturas`); o cursor da busca nao pisca, para a janela aberta e parada nao pedir quadro.
use crate::ds::{fields::{search, section}, fonts::{icons_family, semibold}, miniaturas, textos::{idioma, particulas as tx}, tokens::{color as c, radius, space, text},
    widgets::{Button, Size, Variant, empty_state}};
use bevy_egui::egui::{self, Color32, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};
use egui_phosphor::regular as ph;
use forja_core::particles as p;
use std::path::Path;

/// Miniaturas da biblioteca (224 px, fundo #121316), geradas pelo Codex (assets/particulas/ORIGEM.md).
/// Embutidas: a galeria nao le o disco para elas.
macro_rules! thumbs { ($($n:literal),* $(,)?) => { [$(($n, include_bytes!(concat!("../../assets/particulas/", $n, ".png")) as &[u8])),*] } }
const THUMBS: [(&str, &[u8]); 22] = thumbs!("contact_sparks", "dust", "explosion", "fire", "fireflies", "flame_jet", "flash", "ground_glow", "heal", "impact",
    "leaves", "lightning", "low_smoke", "magic", "mist", "rain", "smoke", "smoke_jet", "snow", "sparkle", "sparks", "water");

/// Quadradinho do inspetor e cartao da janela.
const TILE: f32 = 56.0;
const CARD: f32 = 112.0;
const COLS: usize = 5;
const OPEN: &str = "particulas-janela";
const QUERY: &str = "particulas-busca";
const CURSOR: &str = "particulas-cursor";
const HEIGHT: &str = "particulas-altura";
/// A busca ainda nao recebeu o foco da abertura (o primeiro quadro do Modal so mede o tamanho).
const FOCUS: &str = "particulas-foco";

/// Um efeito na galeria.
#[derive(Clone, Debug, PartialEq)]
pub struct Item { pub key: String, pub title: String, pub about: String, pub category: Option<String>, pub own: bool, thumb: Option<String> }

fn lang() -> &'static str { ["pt", "en"][idioma().min(1)] }

/// Efeitos do projeto (particles/) e os da biblioteca que o projeto ainda nao tem, cada lista em ordem de nome
/// na tela. `query` filtra pelo nome, apelido e descricao.
pub fn items(query: &str) -> (Vec<Item>, Vec<Item>) {
    let own = p::project_names();
    let make = |k: &str, own: bool| p::preset(k).filter(|x| x.matches(k, query)).map(|x| Item {
        key: k.to_string(), title: x.title(k, lang()), about: x.about(lang()), category: x.category.clone(), own, thumb: x.thumbnail.clone(),
    });
    let sort = |mut v: Vec<Item>| { v.sort_by_key(|i| order(&i.title)); v };
    let a = sort(own.iter().filter_map(|k| make(k, true)).collect());
    let b = sort(p::library_names().into_iter().filter(|k| !own.iter().any(|o| o == k)).filter_map(|k| make(k, false)).collect());
    (a, b)
}

/// Chave de ordem: sem maiuscula e sem acento ("Água" fica no comeco).
fn order(s: &str) -> String {
    s.to_lowercase().chars().map(|ch| match ch { 'á' | 'à' | 'â' | 'ã' => 'a', 'é' | 'ê' => 'e', 'í' => 'i', 'ó' | 'ô' | 'õ' => 'o', 'ú' => 'u', 'ç' => 'c', x => x }).collect()
}

/// Imagem do efeito: a propria do projeto (`thumbnail`), senao a da biblioteca com o mesmo nome.
/// `side` em pontos: guarda o dobro em pixels (tela retina), nao a imagem inteira.
fn thumb(ui: &Ui, it: &Item, root: &Path, side: f32) -> Option<egui::TextureHandle> {
    let px = (side * 2.0) as u32;
    if let Some(t) = &it.thumb && !root.as_os_str().is_empty() && let Some(h) = miniaturas::pegar_arquivo(ui.ctx(), "particulas", &root.join(t), px) { return Some(h); }
    THUMBS.iter().find(|(n, _)| *n == it.key).and_then(|(n, b)| miniaturas::pegar(ui.ctx(), "particulas", n, b, px))
}

/// Fundo, imagem (ou o icone neutro quando o efeito nao tem imagem) e borda de um quadrado.
fn picture(ui: &Ui, rect: Rect, rad: f32, img: Option<egui::TextureHandle>, edge: Stroke) {
    let pa = ui.painter();
    pa.rect_filled(rect, rad, Color32::from_rgb(0x12, 0x13, 0x16));
    match img {
        Some(t) => { egui::Image::new(&t).corner_radius(rad).paint_at(ui, rect); }
        None => { pa.text(rect.center(), egui::Align2::CENTER_CENTER, ph::SPARKLE, FontId::new(rect.width() * 0.36, icons_family()), c::TEXT_DISABLED); }
    }
    if edge.width > 0.0 { ui.painter().rect_stroke(rect, rad, edge, StrokeKind::Inside); }
}

/// Texto numa linha so; se nao cabe, corta e termina em "…" sem espaco antes.
fn one_line(ui: &Ui, s: &str, font: FontId, color: Color32, width: f32) -> std::sync::Arc<egui::Galley> {
    let lay = |t: String| ui.fonts_mut(|f| f.layout_no_wrap(t, font.clone(), color));
    let g = lay(s.to_string());
    if g.size().x <= width { return g; }
    let mut cut: Vec<char> = s.chars().collect();
    loop {
        cut.pop();
        let head: String = cut.iter().collect::<String>().trim_end().to_string();
        let g = lay(format!("{head}…"));
        if g.size().x <= width || head.is_empty() { return g; }
    }
}

/// Quadradinho de 56 do inspetor: imagem, borda azul se em uso e o nome embaixo.
fn tile(ui: &mut Ui, it: &Item, on: bool, root: &Path) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(egui::vec2(TILE, TILE + 14.0), Sense::click());
    if !ui.is_rect_visible(rect) { return r; }
    let pic = Rect::from_min_size(rect.min, Vec2::splat(TILE));
    let edge = if on { Stroke::new(2.0, c::ACCENT) } else if r.hovered() { Stroke::new(1.0, c::BORDER_DEFAULT) } else { Stroke::new(1.0, c::BORDER_SUBTLE) };
    picture(ui, pic, 6.0, thumb(ui, it, root, TILE), edge);
    let fg = if on { c::TEXT_PRIMARY } else { c::TEXT_SECONDARY };
    let g = one_line(ui, &it.title, FontId::proportional(10.0), fg, TILE);
    ui.painter().galley(egui::pos2(pic.center().x - g.size().x / 2.0, pic.bottom() + 1.0), g, fg);
    let tip = if it.about.is_empty() { it.title.clone() } else { format!("{}\n{}", it.title, it.about) };
    r.on_hover_text(if it.own { tip } else { format!("{tip}\n\n{}", tx::DA_BIBLIOTECA_DICA.get()) })
}

/// O quadradinho "+N" no lugar do ultimo: abre a janela.
fn more(ui: &mut Ui, n: usize, total: usize) -> bool {
    let (rect, r) = ui.allocate_exact_size(egui::vec2(TILE, TILE + 14.0), Sense::click());
    let pic = Rect::from_min_size(rect.min, Vec2::splat(TILE));
    ui.painter().rect_filled(pic, 6.0, if r.hovered() { c::BG_CONTROL_HOVER } else { c::BG_CONTROL });
    ui.painter().text(pic.center(), egui::Align2::CENTER_CENTER, format!("+{n}"), semibold(13.0), c::TEXT_SECONDARY);
    r.on_hover_text(tx::MAIS_DICA.get().replace("{n}", &total.to_string())).clicked()
}

/// Ate `max` lugares do grupo: o efeito em uso entra no primeiro lugar se ficaria de fora; passou do limite, o
/// ultimo lugar vira "+N". Devolve os itens que aparecem e o N.
pub fn fit<'a>(list: &'a [Item], cur: Option<&str>, max: usize) -> (Vec<&'a Item>, usize) {
    if list.len() <= max { return (list.iter().collect(), 0); }
    let keep = max.saturating_sub(1);
    let mut v: Vec<&Item> = list.iter().take(keep).collect();
    if let Some(i) = list.iter().position(|i| Some(i.key.as_str()) == cur) && i >= keep && keep > 0 { v.pop(); v.insert(0, &list[i]); }
    let rest = list.len() - v.len();
    (v, rest)
}

/// Galeria do inspetor. `label` desenha o rotulo "Estilo" a esquerda. Devolve o efeito escolhido (aqui ou na janela).
pub fn inspector(ui: &mut Ui, cur: Option<&str>, root: &Path, label: impl FnOnce(&mut Ui)) -> Option<String> {
    let open = egui::Id::new(OPEN);
    let cur = canonical(cur);
    let cur = cur.as_deref();
    ui.horizontal(|ui| {
        label(ui);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(Button::new(tx::VER_TODOS.get()).icon(ph::SQUARES_FOUR).variant(Variant::Ghost).size(Size::Sm)).clicked() { show(ui.ctx()); }
        });
    });
    let (own, lib) = items("");
    let total = own.len() + lib.len();
    let cols = ((ui.available_width() + space::S4) / (TILE + space::S4)).floor().max(1.0) as usize;
    let mut pick = None;
    for (title, list) in [(tx::DO_PROJETO.get(), &own), (tx::BIBLIOTECA.get(), &lib)] {
        if list.is_empty() { continue; }
        ui.add_space(space::S8);
        section(ui, title);
        ui.add_space(space::S4);
        let (shown, rest) = fit(list, cur, cols * 2);
        egui::Grid::new(("galeria-particulas", title)).spacing([space::S4, space::S4]).show(ui, |ui| {
            for (i, it) in shown.iter().enumerate() {
                let on = cur == Some(it.key.as_str());
                if tile(ui, it, on, root).clicked() && !on { pick = Some(it.key.clone()); }
                if (i + 1) % cols == 0 { ui.end_row(); }
            }
            if rest > 0 && more(ui, rest, total) { show(ui.ctx()); }
        });
    }
    ui.add_space(space::S8);
    if ui.ctx().data(|d| d.get_temp::<bool>(open)).unwrap_or(false) && let Some(k) = window(ui.ctx(), cur, root) { pick = Some(k); }
    pick
}

/// Troca a imagem propria de um efeito do projeto (`thumbnail` em particles/<nome>.particles.json); vazio tira.
/// So mexe nesse campo do arquivo e o efeito passa a valer na hora.
pub fn set_thumbnail(root: &Path, name: &str, image: &str) -> Result<(), String> {
    let file = root.join("particles").join(format!("{name}.{}", p::EXT));
    let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let Some(o) = v.as_object_mut() else { return Err(format!("particles/{name}: nao e um objeto")) };
    if image.is_empty() { o.remove("thumbnail"); } else { o.insert("thumbnail".into(), image.into()); }
    let text = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())? + "\n";
    let preset = p::ParticlePreset::parse(&text)?;
    forja_core::ops::write(&file, &text)?;
    p::add_preset(name, preset);
    Ok(())
}

/// Nome de verdade do efeito em uso (a cena pode guardar um apelido ou outra grafia: "Fumaça", "tire_smoke").
fn canonical(cur: Option<&str>) -> Option<String> { cur.map(|c| p::find(c).map_or_else(|| c.to_string(), |x| x.0)) }

/// Abre a janela com a busca limpa e o foco nela. A altura e fixada na abertura (a busca nao pula).
pub fn show(ctx: &egui::Context) {
    ctx.data_mut(|d| { d.insert_temp(egui::Id::new(OPEN), true); d.insert_temp(egui::Id::new(QUERY), String::new()); d.remove::<usize>(egui::Id::new(CURSOR)); d.remove::<f32>(egui::Id::new(HEIGHT)); d.insert_temp(egui::Id::new(FOCUS), true); });
}
fn close(ctx: &egui::Context) { ctx.data_mut(|d| d.insert_temp(egui::Id::new(OPEN), false)); }

/// Nome na tela de uma categoria do arquivo do efeito.
fn category(k: &str) -> &'static str {
    match k { "fire_smoke" => tx::CAT_FIRE_SMOKE.get(), "sparks_impact" => tx::CAT_SPARKS_IMPACT.get(), "weather" => tx::CAT_WEATHER.get(), "magic_glow" => tx::CAT_MAGIC_GLOW.get(),
        "ground_light" => tx::CAT_GROUND_LIGHT.get(), _ => tx::CAT_OUTROS.get() }
}

/// Secoes da janela: "Do projeto", as categorias da biblioteca na ordem do desenho e "Outros".
pub fn sections(query: &str) -> Vec<(&'static str, Vec<Item>)> {
    let (own, lib) = items(query);
    let mut out = vec![(tx::DO_PROJETO.get(), own)];
    for k in p::CATEGORIES { out.push((category(k), lib.iter().filter(|i| i.category.as_deref() == Some(k)).cloned().collect())); }
    out.push((tx::CAT_OUTROS.get(), lib.into_iter().filter(|i| !i.category.as_deref().is_some_and(|k| p::CATEGORIES.contains(&k))).collect()));
    out.retain(|(_, v)| !v.is_empty());
    out
}

/// Janela "Efeitos de particulas". Clicar (ou Enter) aplica e fecha; Esc, × e clique fora fecham.
fn window(ctx: &egui::Context, cur: Option<&str>, root: &Path) -> Option<String> {
    let qid = egui::Id::new(QUERY);
    let cid = egui::Id::new(CURSOR);
    let mut q: String = ctx.data(|d| d.get_temp(qid)).unwrap_or_default();
    let mut at: Option<usize> = ctx.data(|d| d.get_temp(cid));
    let mut pick = None;
    let cur = canonical(cur);
    let cur = cur.as_deref();
    let hid = egui::Id::new(HEIGHT);
    let now = (ctx.content_rect().height() * 0.8).min(600.0);
    let height = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(hid, || now));
    let shown = crate::ds::dialogo::Dialog::new("janela-particulas", tx::JANELA_TITULO.get()).glyph(ph::SPARKLE).lead(tx::JANELA_APOIO.get()).width(680.0).show(ctx, |ui| {
        // Sem cursor piscando: a janela aberta e parada nao pede quadro (LEVE). Barra de rolagem so ao rolar ou com o mouse.
        ui.visuals_mut().text_cursor.blink = false;
        ui.spacing_mut().scroll = egui::style::ScrollStyle { dormant_background_opacity: 0.0, dormant_handle_opacity: 0.0, ..egui::style::ScrollStyle::floating() };
        let field = search(ui, &mut q, tx::BUSCAR.get(), qid);
        if field.changed() { at = None; }
        let fid = egui::Id::new(FOCUS);
        if ui.data(|d| d.get_temp::<bool>(fid)).unwrap_or(false) {
            if field.has_focus() { ui.data_mut(|d| d.remove::<bool>(fid)); } else { field.request_focus(); }
        }
        let groups = sections(&q);
        let flat: Vec<&Item> = groups.iter().flat_map(|(_, v)| v.iter()).collect();
        // Teclado: setas andam entre os cartoes (na busca, so a de baixo, que sai dela), Enter aplica, ⌘F volta.
        let typing = field.has_focus();
        let (l, r, u, dn, enter, find) = ui.input_mut(|i| (
            !typing && i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft), !typing && i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight),
            !typing && i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp), i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
            i.consume_key(egui::Modifiers::NONE, egui::Key::Enter) || (typing && i.key_pressed(egui::Key::Enter)), i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)));
        let moved = l || r || u || dn;
        if !flat.is_empty() && moved {
            if typing { ui.memory_mut(|m| m.surrender_focus(qid)); }
            let n = flat.len() as isize;
            let i = at.map_or(-1, |a| a as isize);
            let step = if l { -1 } else if r { 1 } else if u { -(COLS as isize) } else { COLS as isize };
            at = Some(if i < 0 { 0 } else { (i + step).clamp(0, n - 1) } as usize);
        }
        if find { ui.memory_mut(|m| m.request_focus(qid)); }
        if enter && let Some(it) = at.and_then(|a| flat.get(a)).or(if typing { flat.first() } else { None }) { pick = Some(it.key.clone()); }
        ui.add_space(space::S8);
        // Corpo de altura fixa (titulo ~74, busca 28 + 8, folga de baixo 20): resultado e vazio ficam no topo.
        let body = (height - 150.0).max(160.0);
        egui::ScrollArea::vertical().max_height(body).min_scrolled_height(body).auto_shrink([false, false]).show(ui, |ui| {
            if flat.is_empty() {
                empty_state(ui, ph::MAGNIFYING_GLASS, c::TEXT_MUTED, &tx::NENHUM.get().replace("{busca}", q.trim()), "");
                ui.vertical_centered(|ui| if ui.add(Button::new(tx::LIMPAR_BUSCA.get()).variant(Variant::Ghost).size(Size::Sm)).clicked() { q.clear(); ui.memory_mut(|m| m.request_focus(qid)); });
                ui.add_space(space::S16);
                return;
            }
            let mut n = 0;
            for (title, list) in &groups {
                ui.add_space(space::S12);
                ui.horizontal(|ui| { section(ui, title); ui.label(RichText::new(list.len().to_string()).size(text::CAPTION).color(c::TEXT_DISABLED)); });
                ui.add_space(space::S8);
                egui::Grid::new(("janela-particulas-grade", *title)).spacing([space::S12, space::S16]).show(ui, |ui| {
                    for (i, it) in list.iter().enumerate() {
                        let on = cur == Some(it.key.as_str());
                        let r = card(ui, it, on, at == Some(n), root);
                        if moved && at == Some(n) { r.scroll_to_me(None); }
                        if r.clicked() { pick = Some(it.key.clone()); }
                        n += 1;
                        if (i + 1) % COLS == 0 { ui.end_row(); }
                    }
                });
            }
            ui.add_space(space::S20);
        });
        ui.add_space(space::S20);
    });
    ctx.data_mut(|d| { d.insert_temp(qid, q); match at { Some(a) => { d.insert_temp(cid, a); } None => { d.remove::<usize>(cid); } } });
    if shown.close || pick.is_some() { close(ctx); }
    pick
}

/// Cartao de 112 da janela: imagem, nome, uma linha de descricao (inteira na dica) e o check do efeito em uso.
fn card(ui: &mut Ui, it: &Item, on: bool, focus: bool, root: &Path) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(egui::vec2(CARD, CARD + 6.0 + 18.0 + 2.0 + 16.0), Sense::click());
    if !ui.is_rect_visible(rect) { return r; }
    let pic = Rect::from_min_size(rect.min, Vec2::splat(CARD));
    let edge = if on { Stroke::new(2.0, c::ACCENT) } else if focus { Stroke::new(2.0, c::FOCUS_RING) } else if r.hovered() { Stroke::new(1.0, c::BORDER_STRONG) } else { Stroke::NONE };
    picture(ui, pic, radius::LG as f32, thumb(ui, it, root, CARD), edge);
    if on {
        let ctr = egui::pos2(pic.right() - 12.0, pic.top() + 12.0);
        ui.painter().circle_filled(ctr, 9.0, c::BG_ELEVATED);
        ui.painter().text(ctr, egui::Align2::CENTER_CENTER, ph::CHECK_CIRCLE, FontId::new(14.0, icons_family()), c::ACCENT);
    }
    let name = one_line(ui, &it.title, semibold(13.0), c::TEXT_PRIMARY, CARD);
    let y = pic.bottom() + 6.0;
    let h = name.size().y;
    ui.painter().galley(egui::pos2(pic.left(), y), name, c::TEXT_PRIMARY);
    let about = one_line(ui, &it.about, FontId::proportional(12.0), c::TEXT_MUTED, CARD);
    ui.painter().galley(egui::pos2(pic.left(), y + h + 2.0), about, c::TEXT_MUTED);
    let tip = if it.about.is_empty() { it.title.clone() } else { format!("{}\n{}", it.title, it.about) };
    r.on_hover_text(if it.own { tip } else { format!("{tip}\n\n{}", tx::DA_BIBLIOTECA_DICA.get()) })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    /// Cada efeito da biblioteca tem a imagem do Codex embutida, e a imagem tem 224 px.
    #[test]
    fn toda_a_biblioteca_tem_miniatura() {
        for n in p::library_names() {
            let (_, png) = THUMBS.iter().find(|(k, _)| *k == n).unwrap_or_else(|| panic!("{n} sem miniatura em assets/particulas"));
            let i = image::load_from_memory(png).unwrap();
            assert_eq!((i.width(), i.height()), (224, 224), "{n}");
        }
        assert_eq!(THUMBS.len(), p::library_names().len(), "miniatura sobrando");
    }
    fn it(k: &str) -> Item { Item { key: k.into(), title: k.into(), about: String::new(), category: None, own: false, thumb: None } }
    /// Ate o limite tudo aparece; passou, o ultimo lugar vira "+N" e o efeito em uso vai para o comeco.
    #[test]
    fn duas_linhas_e_o_mais() {
        let v: Vec<Item> = (0..12).map(|i| it(&format!("e{i:02}"))).collect();
        let (s, n) = fit(&v[..8], None, 8);
        assert_eq!((s.len(), n), (8, 0));
        let (s, n) = fit(&v, None, 8);
        assert_eq!((s.len(), n), (7, 5), "7 + o quadradinho +5");
        let (s, _) = fit(&v, Some("e10"), 8);
        assert_eq!(s[0].key, "e10", "o que esta em uso aparece");
        assert_eq!(s.len(), 7);
        let (s, _) = fit(&v, Some("e03"), 8);
        assert_eq!(s[3].key, "e03", "ja visivel: fica no lugar");
    }
    /// Os testes que trocam os efeitos do projeto (lista global) nao rodam juntos.
    pub static PROJETO: std::sync::Mutex<()> = std::sync::Mutex::new(());
    /// Secoes da janela: a biblioteca inteira nas 5 categorias, sem "Outros"; a busca filtra.
    #[test]
    fn secoes_e_busca() {
        let _g = PROJETO.lock().unwrap_or_else(|e| e.into_inner());
        p::set_presets(vec![]);
        let s = sections("");
        assert_eq!(s.len(), 5, "{:?}", s.iter().map(|x| x.0).collect::<Vec<_>>());
        assert_eq!(s.iter().map(|x| x.1.len()).sum::<usize>(), p::library_names().len());
        let s = sections("raio");
        assert_eq!(s.iter().flat_map(|x| x.1.iter().map(|i| i.key.as_str())).collect::<Vec<_>>(), ["lightning"]);
        assert!(sections("nada disso").is_empty());
        // Efeito do projeto com nome proprio e sem grupo: fica em "Do projeto"; a copia de um da biblioteca sai dela.
        let mine = p::ParticlePreset::parse(r#"{"names": {"pt": "Meu fogo"}, "layers": [{}]}"#).unwrap();
        p::set_presets(vec![("meu_fogo".into(), mine), ("smoke".into(), (*p::preset("smoke").unwrap()).clone())]);
        let (own, lib) = items("");
        assert_eq!(own.iter().map(|i| i.title.as_str()).collect::<Vec<_>>(), ["Fumaça", "Meu fogo"]);
        assert!(!lib.iter().any(|i| i.key == "smoke"));
        assert_eq!(sections("")[0].1.len(), 2);
        p::set_presets(vec![]);
    }
    /// LEVE (criterio F26): com 30 efeitos a janela abre em menos de 200 ms, so le as miniaturas que aparecem e,
    /// aberta e parada (busca com foco), nao pede quadro nenhum.
    #[test]
    fn janela_parada_nao_pede_quadro_e_abre_rapido() {
        let _g = PROJETO.lock().unwrap_or_else(|e| e.into_inner());
        let extra = (0..8).map(|i| (format!("meu_{i}"), p::ParticlePreset::parse(r#"{"layers": [{}]}"#).unwrap()));
        p::set_presets(extra.collect::<Vec<_>>());
        assert_eq!(items("").0.len() + items("").1.len(), 30);
        let ctx = crate::ds::foto::contexto();
        // O relogio anda 1 s por quadro, como o editor acordando de vez em quando: animacao que nao acaba aparece.
        let relogio = std::cell::Cell::new(0.0);
        let input = || { relogio.set(relogio.get() + 1.0); egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0))), time: Some(relogio.get()), ..Default::default() } };
        show(&ctx);
        // Abrir = os quadros ate a janela aparecer com as imagens (o primeiro do Modal so mede o tamanho).
        let t = std::time::Instant::now();
        let mut esperas = vec![];
        let mut lidas = 0;
        let mut ms = 0.0;
        for n in 0..8 {
            let mut out = ctx.run_ui(input(), |ui| { window(ui.ctx(), Some("fire"), Path::new("")); miniaturas::fim_do_quadro(ui.ctx()); });
            out.textures_delta.clear();
            esperas.push(out.viewport_output.get(&egui::ViewportId::ROOT).map(|v| v.repaint_delay));
            if n == 1 { ms = t.elapsed().as_secs_f64() * 1000.0; lidas = miniaturas::carregadas(&ctx, "particulas"); }
        }
        let espera = *esperas.last().unwrap();
        let mb = miniaturas::bytes(&ctx, "particulas") as f64 / 1048576.0;
        eprintln!("janela com 30 efeitos: primeiro quadro {ms:.1} ms, {lidas} miniaturas lidas ({mb:.2} MB na placa), pedido de quadro parado: {espera:?}");
        assert!(ms < 200.0, "abriu em {ms:.0} ms");
        assert!(lidas > 0 && lidas < 22, "so as que aparecem: {lidas}");
        assert!(ctx.data(|d| d.get_temp::<bool>(egui::Id::new(OPEN))).unwrap_or(false), "continua aberta");
        assert_eq!(espera, Some(std::time::Duration::MAX), "aberta e parada nao pede quadro");
        // Fechou: no quadro seguinte as miniaturas saem da memoria.
        close(&ctx);
        ctx.run_ui(input(), |ui| miniaturas::fim_do_quadro(ui.ctx())).textures_delta.clear();
        assert_eq!(miniaturas::carregadas(&ctx, "particulas"), 0);
        // Inspetor (300 pt de largura, 2 linhas por grupo): miniaturas de 112 px, menos de 2 MB (docs/MATERIALS.md).
        for _ in 0..3 {
            ctx.run_ui(input(), |ui| { egui::Frame::new().show(ui, |ui| { ui.set_max_width(300.0); inspector(ui, Some("fire"), Path::new(""), |_| {}); }); miniaturas::fim_do_quadro(ui.ctx()); }).textures_delta.clear();
        }
        let (n, mb) = (miniaturas::carregadas(&ctx, "particulas"), miniaturas::bytes(&ctx, "particulas") as f64 / 1048576.0);
        eprintln!("inspetor com 30 efeitos: {n} miniaturas, {mb:.2} MB na placa");
        assert!(mb < 2.0, "inspetor: {mb:.2} MB");
        p::set_presets(vec![]);
    }
    /// Miniatura propria: grava so o campo no arquivo do projeto, vale na hora e vazio tira.
    #[test]
    fn miniatura_propria_no_arquivo() {
        let _g = PROJETO.lock().unwrap_or_else(|e| e.into_inner());
        let root = std::env::temp_dir().join(format!("forja-miniatura-efeito-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("particles")).unwrap();
        let file = root.join("particles/meu.particles.json");
        std::fs::write(&file, r#"{"names": {"pt": "Meu"}, "layers": [{"rate": 3.0}]}"#).unwrap();
        set_thumbnail(&root, "meu", "images/meu.png").unwrap();
        assert_eq!(p::preset("meu").unwrap().thumbnail.as_deref(), Some("images/meu.png"), "vale na hora");
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!((v["thumbnail"].as_str(), v["layers"][0]["rate"].as_f64(), v["names"]["pt"].as_str()), (Some("images/meu.png"), Some(3.0), Some("Meu")));
        set_thumbnail(&root, "meu", "").unwrap();
        assert!(!std::fs::read_to_string(&file).unwrap().contains("thumbnail"));
        p::set_presets(vec![]);
        let _ = std::fs::remove_dir_all(&root);
    }
    /// Fotos sem janela (pedido da Yasmin e criterio F26): inspetor com 2 do projeto e a biblioteca cortada em "+N";
    /// janela com busca vazia, com "fog" e sem resultado; em portugues e em ingles.
    /// `FORJA_FOTOS=pasta cargo test -p forja_editor fotos_da_galeria_de_particulas`
    #[test]
    fn fotos_da_galeria_de_particulas() {
        let Some(dir) = crate::ds::foto::pasta() else { return };
        let _g = PROJETO.lock().unwrap_or_else(|e| e.into_inner());
        let mine = p::ParticlePreset::parse(r#"{"names": {"pt": "Meu fogo", "en": "My fire"}, "description": {"pt": "Chama alta e azulada", "en": "Tall bluish flame"}, "layers": [{}]}"#).unwrap();
        p::set_presets(vec![("meu_fogo".into(), mine), ("smoke".into(), (*p::preset("smoke").unwrap()).clone())]);
        let root = Path::new("");
        for (lang, tag) in [(0, "pt"), (1, "en")] {
            crate::ds::textos::trocar_idioma(lang);
            let img = crate::ds::foto::foto(300.0, 360.0, 4, |ui| {
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(OPEN), false));
                egui::Frame::new().inner_margin(12).show(ui, |ui| { inspector(ui, Some("Fumaça"), root, |ui| { super::super::inspector::name(ui, super::super::inspector::label("preset")); }); });
            });
            crate::ds::foto::gravar(&img, &dir.join(format!("particulas-inspetor-{tag}.png")));
            for (q, nome) in [("", "vazia"), ("fog", "fog"), ("nada disso", "sem")] {
                let first = std::cell::Cell::new(true);
                let img = crate::ds::foto::foto(900.0, 760.0, 5, |ui| {
                    // Como o editor: "Ver todos" abre (foco na busca) e a pessoa digita.
                    if first.replace(false) { show(ui.ctx()); ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(QUERY), q.to_string())); }
                    window(ui.ctx(), Some("Fumaça"), root);
                });
                crate::ds::foto::gravar(&img, &dir.join(format!("particulas-janela-{nome}-{tag}.png")));
            }
        }
        crate::ds::textos::trocar_idioma(0);
        p::set_presets(vec![]);
    }
}
