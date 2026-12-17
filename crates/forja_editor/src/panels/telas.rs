//! Montar a tela arrastando na aba Jogo (docs/PECAS_GENERICAS.md item 2; RECURSOS_JOGO.md §2 e T2).
//! Item de tela e qualquer componente do objeto com `anchor` e `offset` (e `size` opcional: [largura, altura]
//! ou um numero so), entao texto, botao, joystick, barra, camera_view e os itens novos entram sem lista de nomes.
//! Clicar escolhe; arrastar grava `offset`; puxar o canto muda `size`. Perto de um lado ou do centro o item
//! gruda, com linha guia, e o `anchor` muda sozinho para o lado em que ele esta (fica certo em qualquer
//! aparelho). Um passo de desfazer por arrasto. Item dentro de um painel ou imagem conta a partir da area
//! interna do pai. As contas ficam separadas do desenho para os testes; parado, nada roda (LEVE).
use crate::ds::{textos, tokens::{color as tk, text as tt}};
use bevy_egui::egui::{self, Align2, FontId, Pos2, Rect, Stroke, StrokeKind};
use forja_core::{Anchor, GameObject, UI_SHORT_SIDE, safe_insets};
use serde_json::{Value, json};

/// Margem dos lados do texto, em pontos: a mesma do runtime (SIDE em forja_runtime/src/fx.rs).
const TEXTO_LADO: f32 = 16.0;
/// Distancia, em pixels do editor, em que o item gruda num lado ou no centro.
const IMA: f32 = 8.0;
/// Menor tamanho ao puxar o canto, em pontos.
const MENOR: f32 = 8.0;
/// Lado da alca do canto, em pixels do editor.
const ALCA: f32 = 10.0;
/// Componentes que guardam outros itens dentro deles (combinado com o runtime).
const CAIXAS: [&str; 2] = ["panel", "image"];

/// Aparelho na aba Jogo: canto de cima da tela no editor, pixels do editor por pixel do aparelho e tamanho
/// da tela do aparelho (pixels do aparelho, 393 x 852 num iPhone em pe).
#[derive(Clone, Copy, Debug)]
pub struct Tela { pub min: Pos2, pub k: f32, pub size: [f32; 2], pub aparelho: &'static str }
impl Tela {
    /// Pixels do aparelho por ponto de projeto (390 no lado menor).
    pub fn kui(&self) -> f32 { self.size[0].min(self.size[1]) / UI_SHORT_SIDE }
    /// Retangulo [x, y, largura, altura] do aparelho em pixels do editor.
    pub fn rect(&self, r: [f32; 4]) -> Rect { Rect::from_min_size(self.min + egui::vec2(r[0], r[1]) * self.k, egui::vec2(r[2], r[3]) * self.k) }
    /// Area segura do aparelho (sem entalhe e barra de gestos), em pixels do editor.
    pub fn segura(&self) -> Rect {
        let [t, r, b, l] = safe_insets(self.size);
        Rect::from_min_max(self.min + egui::vec2(l, t) * self.k, self.min + egui::vec2(self.size[0] - r, self.size[1] - b) * self.k)
    }
    /// A caixa sai da area segura (meio pixel de folga, por arredondamento)?
    pub fn fora(&self, b: Rect) -> bool { !self.segura().expand(0.5).contains_rect(b) }
    fn inteira(&self) -> Caixa { Caixa { rect: [0.0, 0.0, self.size[0], self.size[1]], margem: safe_insets(self.size) } }
}

/// Onde o item se posiciona: a tela (com a area segura) ou a parte de dentro de um painel.
/// `margem` = [cima, direita, baixo, esquerda], pixels do aparelho.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caixa { pub rect: [f32; 4], pub margem: [f32; 4] }
impl Caixa {
    /// Comeco e espaco livre no eixo (0 = x). Texto ganha a margem lateral dele.
    fn faixa(&self, eixo: usize, texto: bool, kui: f32) -> (f32, f32) {
        let (a, b) = if eixo == 0 { (self.margem[3], self.margem[1]) } else { (self.margem[0], self.margem[2]) };
        let lado = if texto && eixo == 0 { TEXTO_LADO * kui } else { 0.0 };
        (self.rect[eixo] + a + lado, self.rect[2 + eixo] - a - b - 2.0 * lado)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tam { Par([f32; 2]), Um(f32) }
impl Tam { fn par(self) -> [f32; 2] { match self { Tam::Par(s) => s, Tam::Um(s) => [s, s] } } }

/// Um componente de tela do objeto.
#[derive(Clone, Debug, PartialEq)]
pub struct Peca {
    /// Nome do componente na cena (text, button, panel...)
    pub chave: String,
    pub anchor: Anchor,
    pub offset: [f32; 2],
    /// Sem tamanho = texto (mede o que o motor desenhou)
    pub size: Option<Tam>,
    /// Onde ele se posiciona
    pub caixa: Caixa,
    /// [x, y, largura, altura] em pixels do aparelho
    pub rect: [f32; 4],
}

/// Posicao no eixo para uma fracao (0, meio, 1), deslocamento em pontos e largura em pixels do aparelho.
fn posicao(c: &Caixa, eixo: usize, texto: bool, kui: f32, f: f32, off: f32, w: f32) -> f32 {
    let (ini, livre) = c.faixa(eixo, texto, kui);
    ini + f * (livre - w) + off * kui
}
/// Mesma conta do `forja_core::ui_rect`, dentro de qualquer caixa.
pub fn colocar(c: &Caixa, anchor: Anchor, offset: [f32; 2], size: [f32; 2], kui: f32) -> [f32; 4] {
    let f = anchor.fraction();
    let (w, h) = (size[0] * kui, size[1] * kui);
    [posicao(c, 0, false, kui, f[0], offset[0], w), posicao(c, 1, false, kui, f[1], offset[1], h), w, h]
}

fn ancora(f: [f32; 2]) -> Anchor {
    use Anchor::*;
    let i = |v: f32| if v < 0.25 { 0 } else if v < 0.75 { 1 } else { 2 };
    [[TopLeft, Top, TopRight], [Left, Center, Right], [BottomLeft, Bottom, BottomRight]][i(f[1])][i(f[0])]
}
/// Nome do canto para a pessoa ("Cima, direita").
pub fn nome_do_canto(a: Anchor) -> &'static str {
    use textos::opcao as o;
    match a {
        Anchor::TopLeft => o::TOP_LEFT.get(), Anchor::Top => o::TOP.get(), Anchor::TopRight => o::TOP_RIGHT.get(),
        Anchor::Left => o::LEFT.get(), Anchor::Center => o::CENTER.get(), Anchor::Right => o::RIGHT.get(),
        Anchor::BottomLeft => o::BOTTOM_LEFT.get(), Anchor::Bottom => o::BOTTOM.get(), Anchor::BottomRight => o::BOTTOM_RIGHT.get(),
    }
}

fn comps(o: &GameObject) -> serde_json::Map<String, Value> {
    match serde_json::to_value(&o.components) { Ok(Value::Object(m)) => m, _ => Default::default() }
}
fn num(v: &Value) -> Option<f32> { v.as_f64().map(|x| x as f32) }
/// Espaco interno do painel, em pontos: um numero ou [cima, direita, baixo, esquerda].
fn recuo(c: &serde_json::Map<String, Value>) -> [f32; 4] {
    match c.get("padding") {
        Some(Value::Array(a)) if a.len() == 4 => [0, 1, 2, 3].map(|i| a[i].as_f64().unwrap_or(0.0) as f32),
        Some(v) => [num(v).unwrap_or(0.0); 4],
        None => [0.0; 4],
    }
}

/// Itens de tela do objeto. `pai` acha os outros objetos da cena (para itens dentro de um painel); `texto`
/// e a caixa do texto desenhado pelo motor (pixels do aparelho), quando houver.
pub fn pecas(o: &GameObject, tela: &Tela, pai: &dyn Fn(&str) -> Option<GameObject>, texto: Option<[f32; 4]>) -> Vec<Peca> {
    let kui = tela.kui();
    let caixa = dentro(o, tela, pai, 0);
    let mut out = vec![];
    for (chave, v) in comps(o) {
        let Some(c) = v.as_object() else { continue };
        let (Some(a), Some(off)) = (c.get("anchor"), c.get("offset")) else { continue };
        let (Ok(anchor), Ok(offset)) = (serde_json::from_value::<Anchor>(a.clone()), serde_json::from_value::<[f32; 2]>(off.clone())) else { continue };
        // Numero em `size` de quem tem `text` e o tamanho da letra: a caixa vem do que o motor desenhou.
        let size = match c.get("size") {
            Some(s @ Value::Array(_)) => serde_json::from_value::<[f32; 2]>(s.clone()).ok().map(Tam::Par),
            Some(s) if !c.contains_key("text") => num(s).map(Tam::Um),
            _ => None,
        };
        let rect = match size { Some(t) => colocar(&caixa, anchor, offset, t.par(), kui), None => match texto { Some(r) => r, None => continue } };
        out.push(Peca { chave, anchor, offset, size, caixa, rect });
    }
    // O que tem tamanho manda no arrasto (o texto de um botao vai junto).
    out.sort_by_key(|p| p.size.is_none());
    out
}

/// Caixa em que o objeto se posiciona: a tela, ou a area interna do pai se ele for um painel ou imagem.
fn dentro(o: &GameObject, tela: &Tela, pai: &dyn Fn(&str) -> Option<GameObject>, fundo: u8) -> Caixa {
    let Some(p) = o.parent.as_deref().and_then(pai) else { return tela.inteira() };
    if fundo > 16 { return tela.inteira(); }
    let kui = tela.kui();
    let m = comps(&p);
    let Some(c) = CAIXAS.iter().find_map(|k| m.get(*k)?.as_object()) else { return tela.inteira() };
    let (Some(a), Some(off), Some(s)) = (c.get("anchor"), c.get("offset"), c.get("size")) else { return tela.inteira() };
    let (Ok(a), Ok(off), Ok(s)) = (serde_json::from_value::<Anchor>(a.clone()), serde_json::from_value::<[f32; 2]>(off.clone()), serde_json::from_value::<[f32; 2]>(s.clone())) else { return tela.inteira() };
    let fora = dentro(&p, tela, pai, fundo + 1);
    Caixa { rect: colocar(&fora, a, off, s, kui), margem: recuo(c).map(|v| v * kui) }
}

/// Grava anchor, offset e size das pecas no objeto (o resto dos componentes fica igual).
pub fn aplicar(o: &mut GameObject, pecas: &[Peca]) {
    let mut m = comps(o);
    for p in pecas {
        let Some(Value::Object(c)) = m.get_mut(&p.chave) else { continue };
        c.insert("anchor".into(), serde_json::to_value(p.anchor).unwrap_or_default());
        c.insert("offset".into(), json!(p.offset));
        match p.size { Some(Tam::Par(s)) => { c.insert("size".into(), json!(s)); } Some(Tam::Um(s)) => { c.insert("size".into(), json!(s)); } None => {} }
    }
    if let Ok(c) = serde_json::from_value(Value::Object(m)) { o.components = c; }
}

/// Arrasto de `d` pixels do aparelho. A primeira peca manda: gruda num lado ou no centro quando chega a `IMA`
/// pixels do editor, e o anchor de todas vira o do lado em que ela esta. Devolve as pecas e as linhas guia
/// (x de uma linha em pe, y de uma deitada), em pixels do aparelho.
pub fn mover(p0: &[Peca], d: [f32; 2], tela: &Tela) -> (Vec<Peca>, [Option<f32>; 2]) {
    let Some(m) = p0.first() else { return (vec![], [None; 2]) };
    let kui = tela.kui();
    let texto = m.size.is_none();
    let (mut f, mut delta, mut guia) = ([0.0f32; 2], [0.0f32; 2], [None; 2]);
    for e in 0..2 {
        let w = m.rect[2 + e];
        let pos = m.rect[e] + d[e];
        let (fr, alvo) = [0.0, 0.5, 1.0].map(|fr| (fr, posicao(&m.caixa, e, texto, kui, fr, 0.0, w))).into_iter()
            .min_by(|a, b| (a.1 - pos).abs().total_cmp(&(b.1 - pos).abs())).unwrap();
        if (alvo - pos).abs() * tela.k < IMA {
            (f[e], delta[e], guia[e]) = (fr, alvo - m.rect[e], Some(alvo + fr * w));
        } else {
            let (ini, livre) = m.caixa.faixa(e, texto, kui);
            let c = (pos + w / 2.0 - ini) / livre.max(1.0);
            (f[e], delta[e]) = (if c < 1.0 / 3.0 { 0.0 } else if c < 2.0 / 3.0 { 0.5 } else { 1.0 }, d[e]);
        }
    }
    let anchor = ancora(f);
    let out = p0.iter().map(|p| {
        let mut p = p.clone();
        p.anchor = anchor;
        for e in 0..2 {
            let t = p.size.is_none();
            let w = p.rect[2 + e];
            let zero = posicao(&p.caixa, e, t, kui, f[e], 0.0, w);
            let off = ((p.rect[e] + delta[e] - zero) / kui).round() + 0.0;
            p.offset[e] = off;
            p.rect[e] = zero + off * kui;
        }
        p
    }).collect();
    (out, guia)
}

/// Puxar o canto de baixo a direita `d` pixels do aparelho: muda o tamanho e deixa o canto de cima parado.
pub fn crescer(p0: &[Peca], d: [f32; 2], tela: &Tela) -> Vec<Peca> {
    let kui = tela.kui();
    p0.iter().map(|p| {
        let mut p = p.clone();
        let Some(t) = p.size else { return p };
        let antes = t.par();
        let novo = match t {
            Tam::Par(s) => Tam::Par([0, 1].map(|e| (s[e] + d[e] / kui).round().max(MENOR))),
            Tam::Um(s) => Tam::Um((s + d[0].max(d[1]) / kui).round().max(MENOR)),
        };
        let f = p.anchor.fraction();
        for e in 0..2 { p.offset[e] += f[e] * (novo.par()[e] - antes[e]); }
        p.size = Some(novo);
        p.rect = colocar(&p.caixa, p.anchor, p.offset, novo.par(), kui);
        p
    }).collect()
}

/// O que a pessoa fez nas telas neste quadro.
#[derive(Debug, PartialEq)]
pub enum Mudanca {
    /// Escolheu um item (ou clicou fora: nenhum)
    Escolher(Option<String>),
    /// Arrastando: o objeto fica com estas pecas (sem passo de desfazer ainda)
    Mexer(String, Vec<Peca>),
    /// Soltou: fecha o passo de desfazer
    Soltou,
}

#[derive(Clone, Debug)]
struct Arrasto { id: String, canto: bool, de: Vec<Peca>, agora: Vec<Peca>, guia: [Option<f32>; 2] }
#[derive(Clone, Default, Debug)]
struct Estado { drag: Option<Arrasto> }
fn eid() -> egui::Id { egui::Id::new("montar-tela") }
/// Esta arrastando um item de tela? (a aba Jogo nao passa o mouse para o jogo)
pub fn arrastando(ctx: &egui::Context) -> bool { ctx.data(|d| d.get_temp::<Estado>(eid())).is_some_and(|e| e.drag.is_some()) }

fn uniao(t: &Tela, ps: &[Peca]) -> Option<Rect> { ps.iter().map(|p| t.rect(p.rect)).reduce(|a, b| a.union(b)) }
fn tem_canto(ps: &[Peca]) -> bool { ps.iter().any(|p| p.size.is_some()) }
/// Caixa do item no editor; o que esta sendo arrastado usa a posicao nova (o motor desenha um quadro depois).
fn caixa(t: &Tela, d: &Option<Arrasto>, id: &str, ps: &[Peca]) -> Option<Rect> {
    match d { Some(d) if d.id == id => uniao(t, &d.agora), _ => uniao(t, ps) }
}
fn alca(r: Rect) -> Rect { Rect::from_center_size(r.max, egui::vec2(ALCA, ALCA)) }

fn etiqueta(p: &egui::Painter, at: Pos2, a: Align2, t: &str, cor: egui::Color32) {
    let g = p.layout_no_wrap(t.into(), FontId::proportional(tt::CAPTION), tk::TEXT_PRIMARY);
    let r = a.anchor_size(at, g.size()).expand2(egui::vec2(6.0, 2.0));
    p.rect_filled(r, 6.0, cor);
    p.galley(r.min + egui::vec2(6.0, 2.0), g, tk::TEXT_PRIMARY);
}

/// Desenha as caixas dos itens e trata o mouse. `itens` = (id do objeto, pecas), na ordem em que aparecem
/// (o ultimo fica por cima). `r` e a resposta da tela do aparelho.
pub fn montar(ui: &egui::Ui, r: &egui::Response, tela: &Tela, itens: &[(String, Vec<Peca>)], sel: Option<&str>) -> Vec<Mudanca> {
    let ctx = ui.ctx().clone();
    let mut e: Estado = ctx.data(|d| d.get_temp(eid())).unwrap_or_default();
    let mut out = vec![];
    let p = ui.painter().with_clip_rect(r.rect.expand(ALCA));
    let mouse = ui.input(|i| i.pointer.interact_pos());
    let escolhido = sel.and_then(|s| itens.iter().find(|x| x.0 == s));
    let em_cima = |d: &Option<Arrasto>, m: Pos2| itens.iter().rev().find(|(id, ps)| caixa(tela, d, id, ps).is_some_and(|b| b.expand(2.0).contains(m))).map(|x| x.0.clone());
    let na_alca = |d: &Option<Arrasto>, m: Pos2| escolhido.is_some_and(|(id, ps)| tem_canto(ps) && caixa(tela, d, id, ps).is_some_and(|b| alca(b).expand(3.0).contains(m)));

    // Comeca a arrastar: no canto do escolhido muda o tamanho; num item, move (e escolhe).
    if r.drag_started_by(egui::PointerButton::Primary) && let Some(o) = ui.input(|i| i.pointer.press_origin()) {
        if na_alca(&e.drag, o) && let Some((id, ps)) = escolhido {
            e.drag = Some(Arrasto { id: id.clone(), canto: true, de: ps.clone(), agora: ps.clone(), guia: [None; 2] });
        } else if let Some(id) = em_cima(&e.drag, o) && let Some((_, ps)) = itens.iter().find(|x| x.0 == id) {
            if sel != Some(id.as_str()) { out.push(Mudanca::Escolher(Some(id.clone()))); }
            e.drag = Some(Arrasto { id, canto: false, de: ps.clone(), agora: ps.clone(), guia: [None; 2] });
        }
    }
    if let Some(a) = e.drag.as_mut() && r.dragged() && let (Some(m), Some(o)) = (mouse, ui.input(|i| i.pointer.press_origin())) {
        let d = [(m.x - o.x) / tela.k, (m.y - o.y) / tela.k];
        let (agora, guia) = if a.canto { (crescer(&a.de, d, tela), [None; 2]) } else { mover(&a.de, d, tela) };
        a.guia = guia;
        // So muda a cena quando o numero muda (offset e size andam de 1 em 1 ponto).
        if agora != a.agora { a.agora = agora; out.push(Mudanca::Mexer(a.id.clone(), a.agora.clone())); }
    }
    if e.drag.is_some() && !r.dragged() { e.drag = None; out.push(Mudanca::Soltou); }
    if r.clicked() && let Some(m) = mouse {
        let id = em_cima(&e.drag, m);
        if id.as_deref() != sel && (id.is_some() || sel.is_some_and(|s| itens.iter().any(|x| x.0 == s))) { out.push(Mudanca::Escolher(id)); }
    }

    // Desenho: contorno fino no item sob o mouse, contorno forte e alca no escolhido.
    let sel_agora = out.iter().rev().find_map(|m| if let Mudanca::Escolher(s) = m { Some(s.clone()) } else { None }).unwrap_or(sel.map(String::from));
    let quente = if e.drag.is_none() { mouse.filter(|m| r.rect.contains(*m)).and_then(|m| em_cima(&e.drag, m)) } else { None };
    desenhar(&p, r.rect, tela, itens, sel_agora.as_deref(), quente.as_deref(), &e.drag);
    // Dica, uma vez, com o mouse no item escolhido.
    if e.drag.is_none() && quente.is_some() && quente == sel_agora {
        etiqueta(&p, r.rect.center_bottom() - egui::vec2(0.0, 12.0), Align2::CENTER_BOTTOM, textos::jogo::MONTAR_DICA.get(), tk::BG_ELEVATED.gamma_multiply(0.92));
    }
    // Cursor: mao no item, seta dupla na alca.
    if let Some(m) = mouse.filter(|m| r.rect.expand(ALCA).contains(*m)) {
        if e.drag.as_ref().is_some_and(|a| a.canto) || (e.drag.is_none() && na_alca(&e.drag, m)) { ctx.set_cursor_icon(egui::CursorIcon::ResizeNwSe); }
        else if e.drag.is_some() { ctx.set_cursor_icon(egui::CursorIcon::Grabbing); }
        else if quente.is_some() { ctx.set_cursor_icon(egui::CursorIcon::Grab); }
    }
    ctx.data_mut(|d| { d.insert_temp(eid(), e); d.insert_temp(egui::Id::new("montar-tela-caixas"), (r.rect, itens.iter().filter_map(|(id, ps)| Some((id.clone(), uniao(tela, ps)?))).collect::<Vec<_>>())); });
    out
}
/// Tela do aparelho e caixa de cada item no ultimo quadro desenhado (o autoteste do editor usa para achar onde clicar).
pub fn caixas(ctx: &egui::Context) -> Option<(Rect, Vec<(String, Rect)>)> { ctx.data(|d| d.get_temp(egui::Id::new("montar-tela-caixas"))) }

/// Contorno fino no item sob o mouse, contorno forte, nome e alca no escolhido; no arrasto, linhas guia e o
/// canto em que o item vai ficar. `t` e a tela do aparelho no editor.
fn desenhar(p: &egui::Painter, t: Rect, tela: &Tela, itens: &[(String, Vec<Peca>)], sel: Option<&str>, quente: Option<&str>, drag: &Option<Arrasto>) {
    for (id, ps) in itens {
        let Some(b) = caixa(tela, drag, id, ps) else { continue };
        if sel == Some(id.as_str()) {
            p.rect_stroke(b, 2.0, Stroke::new(1.5, tk::ACCENT_TEXT), StrokeKind::Outside);
            if tem_canto(ps) { p.rect_filled(alca(b), 2.0, tk::ACCENT_TEXT); }
            etiqueta(p, b.left_top() - egui::vec2(0.0, 4.0), Align2::LEFT_BOTTOM, id, tk::ACCENT.gamma_multiply(0.9));
        } else if quente == Some(id.as_str()) {
            p.rect_stroke(b, 2.0, Stroke::new(1.0, tk::ACCENT_TEXT.gamma_multiply(0.7)), StrokeKind::Outside);
        }
    }
    // Fora da area segura do aparelho: contorno tracejado de aviso; com o mouse em cima, diz de qual aparelho.
    for (id, ps) in itens {
        let Some(b) = caixa(tela, drag, id, ps) else { continue };
        if !tela.fora(b) { continue; }
        let b = b.expand(3.0);
        p.extend(egui::Shape::dashed_line(&[b.left_top(), b.right_top(), b.right_bottom(), b.left_bottom(), b.left_top()], Stroke::new(1.5, tk::WARNING), 5.0, 3.0));
        if quente == Some(id.as_str()) || drag.as_ref().is_some_and(|a| &a.id == id) {
            let txt = textos::preencher(textos::jogo::MONTAR_FORA_AREA, &[("aparelho", &tela.aparelho)]);
            etiqueta(p, b.center_top() - egui::vec2(0.0, 4.0), Align2::CENTER_BOTTOM, &txt, tk::WARNING.gamma_multiply(0.85));
        }
    }
    if let Some(a) = drag {
        let linha = Stroke::new(1.0, tk::WARNING);
        if let Some(x) = a.guia[0] { let x = tela.min.x + x * tela.k; p.line_segment([egui::pos2(x, t.top()), egui::pos2(x, t.bottom())], linha); }
        if let Some(y) = a.guia[1] { let y = tela.min.y + y * tela.k; p.line_segment([egui::pos2(t.left(), y), egui::pos2(t.right(), y)], linha); }
        if !a.canto && let (Some(b), Some(pc)) = (uniao(tela, &a.agora), a.agora.first()) {
            let txt = textos::jogo::MONTAR_ENCAIXE.get().replace("{canto}", nome_do_canto(pc.anchor));
            etiqueta(p, b.center_bottom() + egui::vec2(0.0, 6.0), Align2::CENTER_TOP, &txt, tk::BG_ELEVATED.gamma_multiply(0.92));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_egui::egui::{Event, PointerButton, RawInput, pos2, vec2};
    use forja_core::ui_rect;

    fn obj(j: Value) -> GameObject { serde_json::from_value(j).unwrap() }
    fn sem_pai(_: &str) -> Option<GameObject> { None }
    /// iPhone em pe, 1 pixel do editor por pixel do aparelho, tela comecando em (0, 0).
    fn iphone() -> Tela { Tela { min: Pos2::ZERO, k: 1.0, size: [393.0, 852.0], aparelho: "iPhone" } }
    fn botao(anchor: &str, off: [f32; 2], size: [f32; 2]) -> GameObject {
        obj(json!({"id": "b", "components": {"button": {"action": "pular", "label": "Pular", "anchor": anchor, "offset": off, "size": size}}}))
    }
    fn perto(a: f32, b: f32, tol: f32) -> bool { (a - b).abs() <= tol }

    #[test]
    fn fora_da_area_segura_ganha_aviso() {
        let t = iphone();
        let s = t.segura();
        assert!(s.top() > 0.0 && s.bottom() < 852.0, "iPhone tem entalhe e barra de gestos: {s:?}");
        assert!(!t.fora(s.shrink(1.0)) && !t.fora(s));
        assert!(t.fora(Rect::from_min_size(Pos2::ZERO, vec2(50.0, 30.0))), "no entalhe");
        assert!(t.fora(Rect::from_min_max(pos2(10.0, 800.0), pos2(80.0, 851.0))), "na barra de gestos");
    }
    #[test]
    fn colocar_e_a_mesma_conta_do_motor() {
        // Em pe, deitado (com entalhe) e tablet: a caixa da tela inteira bate com forja_core::ui_rect.
        for size in [[393.0, 852.0], [852.0, 393.0], [820.0, 1180.0]] {
            let t = Tela { min: Pos2::ZERO, k: 1.0, size, aparelho: "iPhone" };
            for a in ["top_left", "top", "top_right", "left", "center", "right", "bottom_left", "bottom", "bottom_right"] {
                let an: Anchor = serde_json::from_value(json!(a)).unwrap();
                let r = colocar(&t.inteira(), an, [12.0, -7.0], [88.0, 40.0], t.kui());
                let m = ui_rect(an, [12.0, -7.0], [88.0, 40.0], size);
                assert!((0..4).all(|i| perto(r[i], m[i], 1e-3)), "{a} {size:?}: {r:?} != {m:?}");
            }
        }
    }

    #[test]
    fn le_e_grava_so_o_que_e_de_tela() {
        let mut o = obj(json!({"id": "b", "position": [1, 2, 3], "components": {
            "button": {"action": "pular", "anchor": "bottom_right", "offset": [10, 20], "size": [88, 88], "color": "#ff0000"},
            "joystick": {"action": "andar", "anchor": "bottom_left", "offset": [0, 0], "size": 130}}}));
        let t = iphone();
        let ps = pecas(&o, &t, &sem_pai, None);
        assert_eq!(ps.iter().map(|p| p.chave.as_str()).collect::<Vec<_>>(), vec!["button", "joystick"]);
        assert_eq!(ps[1].size, Some(Tam::Um(130.0)), "joystick tem um tamanho so");
        let mut novo = ps.clone();
        novo[0].offset = [3.0, 4.0];
        novo[0].anchor = Anchor::Center;
        novo[1].size = Some(Tam::Um(150.0));
        aplicar(&mut o, &novo);
        let c = serde_json::to_value(&o.components).unwrap();
        assert_eq!(c["button"]["offset"], json!([3.0, 4.0]));
        assert_eq!(c["button"]["anchor"], json!("center"));
        assert_eq!(c["button"]["color"], json!("#ff0000"), "o resto do botao fica igual");
        assert_eq!(c["joystick"]["size"], json!(150.0));
        assert_eq!(o.position, [1.0, 2.0, 3.0]);
        // Texto sem caixa medida ainda (o motor nao desenhou): fica de fora.
        let tx = obj(json!({"id": "t", "components": {"text": {"text": "Oi"}}}));
        assert!(pecas(&tx, &t, &sem_pai, None).is_empty());
        assert_eq!(pecas(&tx, &t, &sem_pai, Some([16.0, 0.0, 30.0, 24.0])).len(), 1);
    }

    #[test]
    fn arrastar_gruda_no_canto_e_troca_o_anchor() {
        let t = iphone();
        let ps = pecas(&botao("top_left", [20.0, 20.0], [88.0, 88.0]), &t, &sem_pai, None);
        let r0 = ps[0].rect;
        // Leva para perto do canto de baixo a direita (a 5 px), dentro da area segura: gruda, anchor bottom_right,
        // offset 0, duas guias.
        let z = ui_rect(Anchor::BottomRight, [0.0, 0.0], [88.0, 88.0], t.size);
        let (m, g) = mover(&ps, [z[0] - 5.0 - r0[0], z[1] - 3.0 - r0[1]], &t);
        assert_eq!(m[0].anchor, Anchor::BottomRight);
        assert_eq!(m[0].offset, [0.0, 0.0]);
        assert_eq!(g, [Some(z[0] + z[2]), Some(z[1] + z[3])], "linhas guia na borda direita e na de baixo da area segura");
        // Longe de tudo, no terco do meio em cima: anchor top, e o botao fica onde o mouse deixou.
        let d = [120.0, 60.0];
        let (m, g) = mover(&ps, d, &t);
        assert_eq!((m[0].anchor, g), (Anchor::Top, [None, None]));
        let k = t.kui();
        assert!(perto(m[0].rect[0], r0[0] + d[0], k) && perto(m[0].rect[1], r0[1] + d[1], k), "{:?} vs {r0:?}", m[0].rect);
        let r = ui_rect(m[0].anchor, m[0].offset, [88.0, 88.0], t.size);
        assert!(perto(r[0], m[0].rect[0], 1e-3) && perto(r[1], m[0].rect[1], 1e-3), "o motor desenha onde o editor mostra");
        // Centro da tela: gruda no meio nos dois eixos.
        let z = ui_rect(Anchor::Center, [0.0, 0.0], [88.0, 88.0], t.size);
        let (m, g) = mover(&ps, [z[0] + 3.0 - r0[0], z[1] - 2.0 - r0[1]], &t);
        assert_eq!((m[0].anchor, m[0].offset), (Anchor::Center, [0.0, 0.0]));
        assert_eq!(g, [Some(z[0] + z[2] / 2.0), Some(z[1] + z[3] / 2.0)]);
    }

    #[test]
    fn texto_gruda_com_a_margem_dele() {
        let t = iphone();
        let tx = obj(json!({"id": "t", "components": {"text": {"text": "Pontos", "anchor": "top_left", "offset": [0, 0]}}}));
        let lado = TEXTO_LADO * t.kui();
        let topo = safe_insets(t.size)[0];
        let ps = pecas(&tx, &t, &sem_pai, Some([lado, topo, 60.0, 24.0]));
        assert_eq!(ps[0].size, None, "size do texto e a letra, nao a caixa");
        // Arrasta para a direita ate encostar na margem: anchor top_right, offset 0.
        let d = 393.0 - lado - 60.0 - lado - 4.0;
        let (m, _) = mover(&ps, [d, 2.0], &t);
        assert_eq!((m[0].anchor, m[0].offset), (Anchor::TopRight, [0.0, 0.0]));
    }

    #[test]
    fn puxar_o_canto_deixa_o_canto_de_cima_parado() {
        let t = iphone();
        for a in ["top_left", "center", "bottom_right"] {
            let ps = pecas(&botao(a, [10.0, 10.0], [88.0, 40.0]), &t, &sem_pai, None);
            let m = crescer(&ps, [30.0, 20.0], &t);
            let k = t.kui();
            assert_eq!(m[0].size, Some(Tam::Par([(88.0 + 30.0 / k).round(), (40.0 + 20.0 / k).round()])), "{a}");
            assert!(perto(m[0].rect[0], ps[0].rect[0], 0.6 * k) && perto(m[0].rect[1], ps[0].rect[1], 0.6 * k), "{a}: {:?} vs {:?}", m[0].rect, ps[0].rect);
            let menor = crescer(&ps, [-500.0, -500.0], &t);
            assert_eq!(menor[0].size, Some(Tam::Par([MENOR, MENOR])), "nunca some");
        }
    }

    #[test]
    fn dentro_de_uma_caixa_conta_da_area_interna() {
        // Painel em (100, 200) de 200 x 100 com 10 de recuo: o item no canto de baixo a direita encosta no recuo.
        let k = iphone().kui();
        let c = Caixa { rect: [100.0, 200.0, 200.0, 100.0], margem: [10.0 * k; 4] };
        let r = colocar(&c, Anchor::BottomRight, [0.0, 0.0], [20.0, 20.0], k);
        assert!(perto(r[0] + r[2], 300.0 - 10.0 * k, 1e-3) && perto(r[1] + r[3], 300.0 - 10.0 * k, 1e-3), "{r:?}");
    }

    /// Robo do egui: um quadro com a tela do aparelho em (50, 20), metade do tamanho.
    const TELA: Tela = Tela { min: Pos2 { x: 50.0, y: 20.0 }, k: 0.5, size: [393.0, 852.0], aparelho: "iPhone" };
    fn quadro(ctx: &egui::Context, itens: &[(String, Vec<Peca>)], sel: Option<&str>, ev: Vec<Event>) -> Vec<Mudanca> {
        let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 480.0))), events: ev, ..Default::default() };
        let mut out = vec![];
        ctx.run_ui(input, |ui| {
            let r = ui.allocate_rect(TELA.rect([0.0, 0.0, 393.0, 852.0]), egui::Sense::click_and_drag());
            out = montar(ui, &r, &TELA, itens, sel);
        }).textures_delta.clear();
        out
    }
    fn mov(p: Pos2) -> Event { Event::PointerMoved(p) }
    fn bt(p: Pos2, down: bool) -> Event { Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: down, modifiers: Default::default() } }
    fn itens(objs: &[GameObject]) -> Vec<(String, Vec<Peca>)> { objs.iter().map(|o| (o.id.clone(), pecas(o, &TELA, &sem_pai, None))).collect() }

    #[test]
    fn robo_escolhe_arrasta_e_muda_o_tamanho() {
        let ctx = egui::Context::default();
        let mut b = botao("top_left", [20.0, 20.0], [88.0, 88.0]);
        let it = itens(std::slice::from_ref(&b));
        let centro = TELA.rect(it[0].1[0].rect).center();
        // Clique no botao: escolhe.
        quadro(&ctx, &it, None, vec![mov(centro)]);
        assert_eq!(quadro(&ctx, &it, None, vec![bt(centro, true), bt(centro, false)]), vec![Mudanca::Escolher(Some("b".into()))]);
        // Clique fora: nenhum.
        let fora = pos2(250.0, 300.0);
        assert_eq!(quadro(&ctx, &it, Some("b"), vec![mov(fora), bt(fora, true), bt(fora, false)]), vec![Mudanca::Escolher(None)]);
        // Arrasta 60 px do editor para a direita (120 do aparelho): mexe varias vezes e solta uma vez so.
        quadro(&ctx, &it, Some("b"), vec![mov(centro), bt(centro, true)]);
        let mut ultimo = None;
        for x in [10.0, 30.0, 60.0] {
            for m in quadro(&ctx, &it, Some("b"), vec![mov(centro + vec2(x, 0.0))]) { if let Mudanca::Mexer(id, ps) = m { ultimo = Some((id, ps)); } }
        }
        assert!(arrastando(&ctx));
        let (id, ps) = ultimo.expect("arrastar mexe no item");
        assert_eq!((id.as_str(), ps[0].anchor), ("b", Anchor::Top), "foi para o terco do meio");
        let solta = quadro(&ctx, &it, Some("b"), vec![bt(centro + vec2(60.0, 0.0), false)]);
        assert_eq!(solta, vec![Mudanca::Soltou], "um passo de desfazer por arrasto");
        aplicar(&mut b, &ps);
        // Puxa o canto de baixo a direita 20 px do editor: +40 pontos de aparelho / kui no tamanho.
        let it = itens(std::slice::from_ref(&b));
        let canto = TELA.rect(it[0].1[0].rect).max;
        quadro(&ctx, &it, Some("b"), vec![mov(canto), bt(canto, true)]);
        let mut tam = None;
        for d in [5.0, 20.0] {
            for m in quadro(&ctx, &it, Some("b"), vec![mov(canto + vec2(d, d))]) { if let Mudanca::Mexer(_, ps) = m { tam = ps[0].size; } }
        }
        quadro(&ctx, &it, Some("b"), vec![bt(canto + vec2(20.0, 20.0), false)]);
        let k = TELA.kui();
        assert_eq!(tam, Some(Tam::Par([(88.0 + 40.0 / k).round(); 2])));
    }

    /// 200 itens na tela: um quadro do editor fica abaixo de 2 ms em release (so quando redesenha; parado, nada roda).
    #[test]
    fn muitos_itens_desenham_rapido() {
        let objs: Vec<GameObject> = (0..200).map(|i| obj(json!({"id": format!("b{i}"), "components": {"button": {"action": "a", "offset": [(i % 10) as f32 * 36.0, (i / 10) as f32 * 40.0], "size": [30, 30]}}}))).collect();
        let it = itens(&objs);
        let ctx = egui::Context::default();
        quadro(&ctx, &it, Some("b5"), vec![]);
        let t = std::time::Instant::now();
        for i in 0..20 { quadro(&ctx, &it, Some("b5"), vec![mov(pos2(60.0 + i as f32, 30.0))]); }
        let ms = t.elapsed().as_secs_f64() * 50.0;
        eprintln!("200 itens de tela: {ms:.3} ms por quadro ({})", if cfg!(debug_assertions) { "debug" } else { "release" });
        assert!(ms < if cfg!(debug_assertions) { 20.0 } else { 2.0 }, "{ms} ms");
    }

    /// Foto (FORJA_FOTOS): aparelho com placar, barra, joystick e botao; o botao escolhido sendo arrastado
    /// para o canto, com a linha guia e o canto em que vai ficar.
    #[test]
    fn foto_montar_tela() {
        let Some(dir) = crate::ds::foto::pasta() else { return };
        let t = Tela { min: pos2(40.0, 20.0), k: 0.55, size: [393.0, 852.0], aparelho: "iPhone" };
        let objs = [
            obj(json!({"id": "placar", "components": {"bar": {"anchor": "top", "offset": [0, 12], "size": [180, 16]}}})),
            obj(json!({"id": "joystick", "components": {"joystick": {"action": "andar", "anchor": "bottom_left", "offset": [24, -24]}}})),
            obj(json!({"id": "pular", "components": {"button": {"action": "pular", "label": "Pular", "anchor": "center", "offset": [60, 140], "size": [88, 88]}}})),
        ];
        let it: Vec<_> = objs.iter().map(|o| (o.id.clone(), pecas(o, &t, &sem_pai, None))).collect();
        let img = crate::ds::foto::foto(300.0, 510.0, 3, |ui| {
            let tela = t.rect([0.0, 0.0, 393.0, 852.0]);
            let p = ui.painter().clone();
            p.rect_filled(tela.expand(6.0), 18.0, tk::BG_ELEVATED);
            p.rect_filled(tela, 14.0, egui::Color32::from_rgb(58, 92, 70));
            // Desenho simples no lugar do jogo, so para a foto: as caixas dos itens.
            for (_, ps) in &it { for pc in ps { p.rect_filled(t.rect(pc.rect), 8.0, egui::Color32::from_black_alpha(90)); } }
            // Arrastando o botao para perto do canto de baixo a direita: gruda na borda direita (linha guia).
            let z = ui_rect(Anchor::BottomRight, [0.0, 0.0], [88.0, 88.0], t.size);
            let r0 = it[2].1[0].rect;
            let (agora, guia) = mover(&it[2].1, [z[0] - 4.0 - r0[0], z[1] - 60.0 - r0[1]], &t);
            desenhar(&p, tela, &t, &it, Some("pular"), None, &Some(Arrasto { id: "pular".into(), canto: false, de: it[2].1.clone(), agora, guia }));
        });
        crate::ds::foto::gravar(&img, &dir.join("jogo-montar-tela.png"));
    }
}
