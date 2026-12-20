//! Aba de codigo: abre, edita e salva os scripts .rhai, com realce, erro na linha, buscar e substituir
//! (⌘F, ⌥⌘F), ir para a linha (⌘G) e autocompletar das funcoes da Forja (`script_api`).
use crate::{doc::*, ds::{fields::{TextField, mono}, texts::codigo as tx, tokens::{color, color::syntax, radius, space}, widgets::{Button, Size, Variant, editor_tab, icon_button}}};
use bevy_egui::egui::{self, Color32, Key, Modifiers, RichText, Stroke, TextFormat, text::{CCursor, CCursorRange, LayoutJob}};
use egui_phosphor::regular as ph;
use forja_core::{ops, rhai_lex::{self, Kind}, script_api};
use std::ops::Range;

/// Abre o script numa aba (ou so foca, se ja esta aberto). Salva a aba que sai, se mudou.
pub fn open_code(ed: &mut Ed, f: &str) {
    if let Some(i) = ed.code.iter().position(|c| c.path == f) {
        if i != ed.code_at { save_code(ed); }
        ed.code_at = i;
    } else {
        let root = ed.doc.as_ref().unwrap().root.clone();
        match std::fs::read_to_string(root.join(f)) {
            Ok(t) => {
                save_code(ed);
                ed.code.push(Code { path: f.into(), saved: t.clone(), error: text_error(f, &t), text: t, conflict: None, goto: None });
                ed.code_at = ed.code.len() - 1;
            }
            Err(e) => { ed.say(Level::Error, e.to_string()); return }
        }
    }
    ed.tab = Tab::Code;
}
/// Abre o script com o cursor na linha (a partir de 1). Para links de erro no Console e em Problemas.
/// Erro do texto aberto: script pelo Rhai, `.json` pelo leitor de JSON (com a linha), o resto sem conferencia.
pub fn text_error(path: &str, text: &str) -> Option<String> {
    if path.ends_with(".json") { return serde_json::from_str::<serde_json::Value>(text).err().map(|e| format!("JSON com erro: {e} (line {}, position {})", e.line(), e.column())); }
    if path.ends_with(".sculta") { return forja_import::sculpt::build(text).err(); }
    path.ends_with(".rhai").then(|| forja_core::validate::syntax_error(text)).flatten()
}
pub fn open_at(ed: &mut Ed, f: &str, line: usize) {
    open_code(ed, f);
    if let Some(c) = ed.code.iter_mut().find(|c| c.path == f) { c.goto = Some(line); }
}

/// Arquivo e linha citados numa mensagem de erro de script, como
/// "scripts/player.rhai (player) em on_update: ... (line 5, position 3)" ou "scripts/a.rhai:5:3: ...".
pub fn error_link(msg: &str) -> Option<(String, usize)> {
    let start = msg.find("scripts/")?;
    let path: String = msg[start..].chars().take_while(|c| !matches!(c, ' ' | ':' | '(' | ',')).collect();
    if !path.ends_with(".rhai") { return None; }
    let rest = &msg[start + path.len()..];
    let line = rest.strip_prefix(':').and_then(|r| r.split(':').next()).and_then(|n| n.parse().ok())
        .or_else(|| parse_error(msg).0).unwrap_or(1);
    Some((path, line))
}

/// Salva a aba ativa.
pub fn save_code(ed: &mut Ed) { save_tab(ed, ed.code_at); }
fn save_tab(ed: &mut Ed, i: usize) {
    let (Some(c), Some(d)) = (ed.code.get_mut(i), &ed.doc) else { return };
    if c.text == c.saved { return; }
    match ops::inside(&d.root, &c.path).and_then(|p| ops::write(&p, &c.text)) { Ok(()) => {
        c.saved = c.text.clone();
        c.conflict = None;
        // A model made from text: its .glb is what the game sees. The error, if any, is already under the text.
        if c.path.ends_with(".sculta") { let (p, t) = (c.path.clone(), c.text.clone()); let _ = ed.show_sculpt(&p, &t); return; }
        // Tempo real: o jogo rodando troca o script na hora, mantendo o estado.
        forja_core::live::Hub::global().publish("editor", forja_core::live::Change::Script { path: c.path.clone(), source: c.text.clone() });
    } Err(e) => ed.say(Level::Error, e) }
}
/// Salva todos os scripts abertos com mudanca. Chamado antes de jogar, trocar de projeto ou de cena.
pub fn save_all(ed: &mut Ed) { for i in 0..ed.code.len() { save_tab(ed, i); } }
/// Fecha uma aba, salvando antes (nunca perde trabalho).
pub fn close_code(ed: &mut Ed, i: usize) {
    if i >= ed.code.len() { return; }
    save_tab(ed, i);
    if ed.code[i].text != ed.code[i].saved { return; }
    // Fechar salva; se o script tem erro, avisa para ninguem achar que esta tudo certo.
    if let Some(e) = ed.code[i].error.clone() {
        let (line, _, m) = parse_error(&e);
        let at = line.map(|l| format!(" na linha {l}")).unwrap_or_default();
        ed.say(Level::Warn, format!("{} salvo com erro{at}: {m}", ed.code[i].path));
    }
    ed.code.remove(i);
    if ed.code_at > i || ed.code_at >= ed.code.len() { ed.code_at = ed.code_at.saturating_sub(1); }
    if ed.code.is_empty() && ed.tab == Tab::Code { ed.tab = Tab::Scene; }
}

/// O que a faixa de abas mostra de cada script. A casca (ds::Tabs no F1) desenha a partir disto.
pub struct TabInfo { pub name: String, pub path: String, pub dirty: bool, pub active: bool }
pub fn tab_infos(ed: &Ed) -> Vec<TabInfo> {
    ed.code.iter().enumerate().map(|(i, c)| TabInfo {
        name: c.path.rsplit('/').next().unwrap_or(&c.path).to_string(), path: c.path.clone(), dirty: c.text != c.saved, active: ed.tab == Tab::Code && i == ed.code_at,
    }).collect()
}
/// Abas dos scripts abertos: a mesma aba do ds que Cena e Jogo usam (`ds::widgets::editor_tab`).
/// O × aparece com o mouse em cima; sem mouse, o ponto marca "nao salvo". Botao do meio fecha.
pub fn tab_strip(ui: &mut egui::Ui, ed: &mut Ed) {
    let (mut close, mut pick) = (None, None);
    ui.spacing_mut().item_spacing.x = 0.0;
    for (i, t) in tab_infos(ed).into_iter().enumerate() {
        let (r, x) = ui.push_id(("aba_script", i), |ui| editor_tab(ui, Some(ph::FILE_CODE), &t.name, &t.path, t.active, t.dirty, true)).inner;
        if x || r.middle_clicked() { close = Some(i); } else if r.clicked() { pick = Some(i); }
    }
    if let Some(i) = pick { if i != ed.code_at { save_code(ed); } ed.code_at = i; ed.tab = Tab::Code; }
    if let Some(i) = close { close_code(ed, i); }
}

/// Estado da tela de codigo que nao precisa ficar no documento.
#[derive(Clone, Default)]
struct View {
    find: Option<String>,
    replace: Option<String>,
    /// Qual resultado da busca esta em destaque
    hit: usize,
    goto: Option<String>,
    focus_bar: bool,
    scroll: bool,
    /// Autocompletar aberto: trecho digitado (em caracteres) e opcoes
    ac: Option<(Range<usize>, Vec<&'static str>, usize)>,
    /// Pedido de mover o cursor (em caracteres) no proximo quadro
    cursor: Option<Range<usize>>,
}

pub fn code(ui: &mut egui::Ui, ed: &mut Ed) {
    // ⌘W fecha a aba; ⌃Tab passa para a proxima.
    let (close, next) = ui.input_mut(|i| (i.consume_key(Modifiers::COMMAND, Key::W), i.consume_key(Modifiers::CTRL, Key::Tab)));
    if close { close_code(ed, ed.code_at); }
    if next && !ed.code.is_empty() { save_code(ed); ed.code_at = (ed.code_at + 1) % ed.code.len(); }
    if ed.code_at >= ed.code.len() { ed.code_at = ed.code.len().saturating_sub(1); }
    let Some(c) = ed.code.get_mut(ed.code_at) else { ed.tab = Tab::Scene; return };
    let goto_line = c.goto.take();
    // A IA gravou este script enquanto havia mudanca local (codigo.conflito).
    if let Some(theirs) = c.conflict.clone() {
        egui::Frame::new().fill(color::AI.gamma_multiply(0.16)).inner_margin(space::S8).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(tx::CONFLITO).color(color::TEXT_PRIMARY));
                if ui.add(Button::new(tx::CONFLITO_USAR_IA.get()).size(Size::Sm)).clicked() { c.error = text_error(&c.path, &theirs); c.text = theirs.clone(); c.saved = theirs.clone(); c.conflict = None; }
                if ui.add(Button::new(tx::CONFLITO_MANTER.get()).variant(Variant::Ghost).size(Size::Sm)).clicked() { c.saved = theirs.clone(); c.conflict = None; }
            });
        });
    }
    // Arquivo feito pelo grafo de shader (U6): mudanca a mao se perde na proxima vez; "Abrir grafo".
    if let Some(g) = forja_core::shader_graph::source_graph(&c.saved).map(str::to_string) {
        let mut open = false;
        egui::Frame::new().fill(color::WARNING.gamma_multiply(0.14)).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(crate::ds::icons::icon(ph::WARNING).color(color::WARNING));
                let name = g.rsplit('/').next().unwrap_or(&g).trim_end_matches(&format!(".{}", forja_core::shader_graph::EXT)).to_string();
                ui.label(RichText::new(crate::ds::texts::grafo::ARQUIVO_GERADO.get().replace("{nome}", &name)).color(color::TEXT_PRIMARY));
                if ui.add(Button::new(crate::ds::texts::grafo::ABRIR_GRAFO.get()).icon(ph::GRAPH).variant(Variant::Ghost).size(Size::Sm)).clicked() { open = true; }
            });
        });
        if open && let Some(d) = &ed.doc { let root = d.root.clone(); let _ = super::shader_graph::open(ui.ctx(), &root, &g); }
    }
    let Some(c) = ed.code.get_mut(ed.code_at) else { return };
    let edit_id = egui::Id::new("forja_code").with(&c.path);
    let view_id = edit_id.with("view");
    let mut v: View = ui.ctx().data(|d| d.get_temp(view_id)).unwrap_or_default();

    // Atalhos: os com ⌥ primeiro, porque o egui aceita ⌥⌘F como ⌘F.
    ui.input_mut(|i| {
        if i.consume_key(Modifiers::COMMAND | Modifiers::ALT, Key::F) { v.find.get_or_insert_default(); v.replace.get_or_insert_default(); v.focus_bar = true; }
        else if i.consume_key(Modifiers::COMMAND, Key::F) { v.find.get_or_insert_default(); v.focus_bar = true; }
        if i.consume_key(Modifiers::COMMAND, Key::G) { v.goto = Some(String::new()); v.focus_bar = true; }
        if let Some((range, items, pick)) = &mut v.ac {
            if i.consume_key(Modifiers::NONE, Key::ArrowDown) { *pick = (*pick + 1) % items.len(); }
            if i.consume_key(Modifiers::NONE, Key::ArrowUp) { *pick = (*pick + items.len() - 1) % items.len(); }
            if i.consume_key(Modifiers::NONE, Key::Escape) { v.ac = None; }
            else if i.consume_key(Modifiers::NONE, Key::Enter) || i.consume_key(Modifiers::NONE, Key::Tab) {
                let (a, b) = (byte(&c.text, range.start), byte(&c.text, range.end));
                let name = items[*pick];
                c.text.replace_range(a..b, &format!("{name}("));
                let at = range.start + name.chars().count() + 1;
                v.cursor = Some(at..at);
                v.ac = None;
            }
        }
    });

    // Faixa de erro de sintaxe (codigo.erro_linha).
    let err = c.error.as_deref().map(parse_error);
    if let Some((l, col, m)) = &err {
        egui::Frame::new().fill(color::DANGER.gamma_multiply(0.18)).inner_margin(space::S8).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let at = match (l, col) { (Some(l), Some(c)) => format!("Linha {l}, coluna {c}: "), (Some(l), None) => format!("Linha {l}: "), _ => String::new() };
            ui.label(RichText::new(format!("{at}{m}")).color(color::TEXT_PRIMARY));
        });
    }
    let warnings = rhai_lex::check(&c.text);

    let hits = v.find.as_deref().map(|n| find_all(&c.text, n)).unwrap_or_default();
    if v.hit >= hits.len() { v.hit = 0; }
    find_bar(ui, &mut v, &mut c.text, &hits);
    let goto = goto_bar(ui, &mut v, &c.text).or(goto_line.map(|l| line_start(&c.text, l)));
    if let Some(at) = goto { v.cursor = Some(at..at); }

    let marks = Marks { error_line: err.as_ref().and_then(|e| e.0), warn_lines: warnings.iter().map(|w| w.1).collect(), hits: hits.clone(), hit: v.hit };
    let mut layouter = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, _wrap: f32| ui.ctx().fonts_mut(|f| f.layout_job(highlight(buf.as_str(), &marks)));

    if let Some(r) = v.cursor.take() && let Some(mut st) = egui::text_edit::TextEditState::load(ui.ctx(), edit_id) {
        st.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(r.start), CCursor::new(r.end))));
        st.store(ui.ctx(), edit_id);
        ui.ctx().memory_mut(|m| m.request_focus(edit_id));
        v.scroll = true;
    }

    let mut caret = None;
    egui::ScrollArea::both().auto_shrink([false, false]).id_salt(edit_id.with("scroll")).show(ui, |ui| {
        ui.horizontal_top(|ui| {
            ui.add_space(space::S8);
            let n: String = (1..=c.text.lines().count().max(1)).map(|i| format!("{i:>3}\n")).collect();
            ui.add(egui::Label::new(RichText::new(n).font(mono()).color(color::TEXT_DISABLED)).selectable(false));
            let out = egui::TextEdit::multiline(&mut c.text).id(edit_id).code_editor().frame(egui::Frame::NONE)
                .desired_width(f32::INFINITY).desired_rows(30).layouter(&mut layouter).show(ui);
            if out.response.response.changed() { c.error = text_error(&c.path, &c.text); }
            // Destaque da busca ou linha pedida: rola ate la.
            let target = if v.scroll { out.cursor_range.map(|r| r.primary) } else { None }.or_else(|| hits.get(v.hit).filter(|_| v.scroll).map(|h| CCursor::new(c.text[..h.start].chars().count())));
            if let Some(t) = target { ui.scroll_to_rect(out.galley.pos_from_cursor(t).translate(out.galley_pos.to_vec2()).expand(40.0), None); v.scroll = false; }
            if out.response.response.has_focus() && let Some(r) = out.cursor_range && r.primary == r.secondary {
                let at = r.primary.index.0;
                caret = Some(at);
                let changed = out.response.response.changed();
                v.ac = if changed || v.ac.is_some() { complete(&c.text, at).map(|(range, items)| {
                    let pick = v.ac.as_ref().filter(|o| o.1 == items).map_or(0, |o| o.2);
                    (range, items, pick)
                }) } else { None };
                if let Some((_, items, pick)) = &v.ac {
                    let pos = out.galley.pos_from_cursor(r.primary).translate(out.galley_pos.to_vec2()).left_bottom();
                    popup(ui, pos, items, *pick);
                }
            } else if !out.response.response.has_focus() { v.ac = None; }
        });
    });

    // Rodape: dica da funcao em que o cursor esta, ou o primeiro aviso.
    let hint = caret.and_then(|at| call_at(&c.text, byte(&c.text, at))).and_then(|(name, args)| script_api::find(&name, args).or_else(|| script_api::FUNCS.iter().find(|f| f.name == name)));
    if let Some(f) = hint {
        let ret = if f.returns.is_empty() { String::new() } else { format!(" → {}", f.returns) };
        ui.label(RichText::new(format!("{}{ret} · {}", f.signature(), f.doc)).font(mono()).color(color::TEXT_SECONDARY));
    } else if let Some((_, l, col, m)) = warnings.first() {
        ui.label(RichText::new(format!("Linha {l}, coluna {col}: {m}")).color(color::WARNING));
    }
    ui.ctx().data_mut(|d| d.insert_temp(view_id, v));
}


fn find_bar(ui: &mut egui::Ui, v: &mut View, src: &mut String, hits: &[Range<usize>]) {
    let Some(mut needle) = v.find.take() else { return };
    let mut close = false;
    let mut replace_now: Option<bool> = None;
    ui.horizontal(|ui| {
        let r = ui.add(TextField::new(&mut needle).hint(tx::BUSCAR.get()).width(220.0));
        if std::mem::take(&mut v.focus_bar) { r.request_focus(); }
        if r.changed() { v.hit = 0; v.scroll = true; }
        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let shift = ui.input(|i| i.modifiers.shift);
        let n = hits.len();
        let (i, total) = if n == 0 { (0, 0) } else { (v.hit + 1, n) };
        ui.label(RichText::new(tx::RESULTADOS.replace("{i}", &i.to_string()).replace("{n}", &total.to_string())).font(mono()).color(color::TEXT_SECONDARY));
        let step = |v: &mut View, d: isize| if n > 0 { v.hit = (v.hit as isize + d).rem_euclid(n as isize) as usize; v.scroll = true; };
        if ui.add(icon_button(ph::ARROW_UP, "Anterior (⇧Enter)")).clicked() || (enter && shift) { step(v, -1); }
        if ui.add(icon_button(ph::ARROW_DOWN, "Próximo (Enter)")).clicked() || (enter && !shift) { step(v, 1); }
        if enter { r.request_focus(); }
        if let Some(rep) = &mut v.replace {
            ui.add(TextField::new(rep).hint(tx::SUBSTITUIR.get()).width(180.0));
            if ui.add(Button::new(tx::SUBSTITUIR.get()).size(Size::Sm)).clicked() { replace_now = Some(false); }
            if ui.add(Button::new(tx::SUBSTITUIR_TUDO.get()).size(Size::Sm)).clicked() { replace_now = Some(true); }
        }
        if ui.add(icon_button(ph::X, "Fechar (Esc)")).clicked() || ((r.has_focus() || r.lost_focus()) && ui.input(|i| i.key_pressed(Key::Escape))) { close = true; }
    });
    if let (Some(all), Some(rep)) = (replace_now, v.replace.clone()) && !hits.is_empty() {
        let list: Vec<Range<usize>> = if all { hits.to_vec() } else { vec![hits[v.hit].clone()] };
        for h in list.into_iter().rev() { src.replace_range(h, &rep); }
    }
    if close { v.replace = None; } else { v.find = Some(needle); }
    ui.separator();
}

/// Barra "Ir para a linha". Devolve o caractere de inicio da linha escolhida.
fn goto_bar(ui: &mut egui::Ui, v: &mut View, src: &str) -> Option<usize> {
    let line = v.goto.as_mut()?;
    let mut at = None;
    let mut close = false;
    ui.horizontal(|ui| {
        let r = ui.add(TextField::new(line).hint(tx::IR_PARA_LINHA.get()).width(140.0));
        if std::mem::take(&mut v.focus_bar) { r.request_focus(); }
        if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            if let Ok(n) = line.trim().parse::<usize>() { at = Some(line_start(src, n)); }
            // O codigo ganha o foco neste mesmo quadro: sem consumir, o Enter vira linha nova la.
            ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
            close = true;
        }
        if ui.input(|i| i.key_pressed(Key::Escape)) { close = true; }
    });
    if close { v.goto = None; }
    at
}

fn popup(ui: &egui::Ui, pos: egui::Pos2, items: &[&'static str], pick: usize) {
    egui::Area::new(egui::Id::new("forja_code_ac")).order(egui::Order::Tooltip).fixed_pos(pos).show(ui.ctx(), |ui| {
        egui::Frame::popup(ui.style()).fill(color::BG_ELEVATED).corner_radius(radius::SM).show(ui, |ui| {
            for (i, name) in items.iter().enumerate() {
                let f = script_api::FUNCS.iter().find(|f| f.name == *name);
                let row = RichText::new(f.map_or(name.to_string(), |f| f.signature())).font(mono()).color(if i == pick { color::ON_SELECTED } else { syntax::FUNCTION });
                ui.horizontal(|ui| {
                    let bg = if i == pick { color::BG_SELECTED } else { Color32::TRANSPARENT };
                    egui::Frame::new().fill(bg).corner_radius(radius::XS).inner_margin(space::S4).show(ui, |ui| {
                        ui.label(row);
                        if i == pick && let Some(f) = f { ui.label(RichText::new(f.doc).color(color::ON_SELECTED.gamma_multiply(0.85))); }
                    });
                });
            }
        });
    });
}

/// O que pintar alem das cores das palavras.
struct Marks { error_line: Option<usize>, warn_lines: Vec<usize>, hits: Vec<Range<usize>>, hit: usize }

fn token_color(k: Kind) -> (Color32, bool) {
    match k {
        Kind::Keyword => (syntax::KEYWORD, false),
        Kind::Func | Kind::Api => (syntax::FUNCTION, false),
        Kind::Str => (syntax::STRING, false),
        Kind::Num => (syntax::NUMBER, false),
        Kind::Comment => (syntax::COMMENT, true),
        Kind::Const => (syntax::CONSTANT, false),
        Kind::Op => (syntax::OPERATOR, false),
        Kind::Ident | Kind::Punct | Kind::Space => (color::TEXT_PRIMARY, false),
    }
}

/// Texto colorido para o TextEdit. Cortes em: tokens, linhas com problema e resultados da busca.
fn highlight(src: &str, m: &Marks) -> LayoutJob {
    let mut job = LayoutJob { wrap: egui::text::TextWrapping::no_max_width(), ..Default::default() };
    let line_of = |b: usize| src[..b].matches('\n').count() + 1;
    let mut cuts: Vec<usize> = vec![0, src.len()];
    for t in rhai_lex::tokens(src) { cuts.push(t.range.start); }
    for h in &m.hits { cuts.push(h.start); cuts.push(h.end); }
    cuts.extend(src.match_indices('\n').map(|(i, _)| i + 1));
    cuts.sort_unstable();
    cuts.dedup();
    let toks = rhai_lex::tokens(src);
    let mut k = 0;
    for w in cuts.windows(2) {
        let (a, b) = (w[0], w[1]);
        if a >= b { continue; }
        while k + 1 < toks.len() && toks[k].range.end <= a { k += 1; }
        let (fg, italics) = toks.get(k).map_or((color::TEXT_PRIMARY, false), |t| token_color(t.kind));
        let line = line_of(a);
        let underline = if m.error_line == Some(line) { Stroke::new(1.5, color::DANGER) } else if m.warn_lines.contains(&line) { Stroke::new(1.0, color::WARNING) } else { Stroke::NONE };
        let background = match m.hits.iter().position(|h| h.start <= a && b <= h.end) {
            Some(i) if i == m.hit => color::ACCENT.gamma_multiply(0.45),
            Some(_) => color::ACCENT_MUTED,
            None => Color32::TRANSPARENT,
        };
        let piece = &src[a..b];
        let underline = if piece.trim().is_empty() { Stroke::NONE } else { underline };
        job.append(piece, 0.0, TextFormat { font_id: mono(), color: fg, italics, underline, background, ..Default::default() });
    }
    job
}

/// Linha, coluna e mensagem de um erro do Rhai como "Unexpected '}' (line 3, position 1)".
fn parse_error(e: &str) -> (Option<usize>, Option<usize>, String) {
    let Some(i) = e.rfind(" (line ") else { return (None, None, e.to_string()) };
    let tail = &e[i + 7..];
    let line = tail.split(|c: char| !c.is_ascii_digit()).next().and_then(|s| s.parse().ok());
    let col = tail.split("position ").nth(1).and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next()).and_then(|s| s.parse().ok());
    (line, col, e[..i].to_string())
}

/// Trechos (em bytes) que batem com a busca, sem diferenciar maiusculas.
fn find_all(src: &str, needle: &str) -> Vec<Range<usize>> {
    if needle.is_empty() { return vec![]; }
    let (hay, n) = (src.to_lowercase(), needle.to_lowercase());
    // to_lowercase pode mudar o tamanho de letras fora do ASCII; nesse caso busca exata.
    if hay.len() != src.len() || n.len() != needle.len() { return src.match_indices(needle).map(|(i, s)| i..i + s.len()).collect(); }
    hay.match_indices(&n).map(|(i, s)| i..i + s.len()).collect()
}

fn byte(src: &str, chars: usize) -> usize { src.char_indices().nth(chars).map_or(src.len(), |(i, _)| i) }

/// Caractere onde comeca a linha n (a partir de 1).
fn line_start(src: &str, n: usize) -> usize {
    if n <= 1 { return 0; }
    src.match_indices('\n').nth(n - 2).map_or(src.chars().count(), |(i, _)| src[..=i].chars().count())
}

/// Sugestoes para o nome que esta sendo digitado antes do cursor (em caracteres).
fn complete(src: &str, at: usize) -> Option<(Range<usize>, Vec<&'static str>)> {
    let b = byte(src, at);
    let start = src[..b].rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).map_or(0, |i| i + 1);
    let word = &src[start..b];
    if word.len() < 2 || word.starts_with(|c: char| c.is_ascii_digit()) || src[..start].ends_with('.') { return None; }
    if src[b..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_') { return None; }
    let after_fn = src[..start].trim_end().ends_with("fn");
    let pool: Vec<&'static str> = if after_fn { script_api::CALLBACKS.iter().map(|f| f.name).collect() } else { script_api::names() };
    let mut items: Vec<&'static str> = pool.iter().copied().filter(|n| n.starts_with(word) && *n != word).collect();
    items.extend(pool.iter().copied().filter(|n| !n.starts_with(word) && n.contains(word)));
    items.truncate(8);
    if items.is_empty() { return None; }
    let s = src[..start].chars().count();
    Some((s..s + word.chars().count(), items))
}

/// Funcao cujos parenteses envolvem o cursor (em bytes), e quantos argumentos ja tem.
fn call_at(src: &str, at: usize) -> Option<(String, usize)> {
    let before = &src[..at];
    let (mut depth, mut commas) = (0i32, 0);
    for (i, c) in before.char_indices().rev() {
        match c {
            ')' | ']' | '}' => depth += 1,
            '[' | '{' => depth -= 1,
            '(' if depth == 0 => {
                let name: String = before[..i].trim_end().chars().rev().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect::<Vec<_>>().into_iter().rev().collect();
                return (!name.is_empty()).then_some((name, commas + 1));
            }
            '(' => depth -= 1,
            ',' if depth == 0 => commas += 1,
            '\n' if depth == 0 && commas == 0 => return None,
            _ => {}
        }
        if depth < 0 { return None; }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_rhai_errors() {
        assert_eq!(parse_error("Unexpected '}' (line 3, position 1)"), (Some(3), Some(1), "Unexpected '}'".into()));
        assert_eq!(parse_error("algo"), (None, None, "algo".into()));
    }
    #[test]
    fn finds_ignoring_case() {
        assert_eq!(find_all("Coin coin COIN", "coin").len(), 3);
        assert!(find_all("abc", "").is_empty());
        assert_eq!(find_all("é coin", "coin").first(), Some(&(3..7)));
    }
    #[test]
    fn lines_and_chars() {
        let s = "ab\ncé\nx";
        assert_eq!(line_start(s, 1), 0);
        assert_eq!(line_start(s, 2), 3);
        assert_eq!(line_start(s, 3), 6);
        assert_eq!(line_start(s, 99), 7);
        assert_eq!(byte(s, 5), 6);
    }
    #[test]
    fn completes_api_names() {
        let s = "fn on_update(dt) {\n  set_po";
        let (r, items) = complete(s, s.chars().count()).unwrap();
        assert_eq!(&s[r.clone()], "set_po");
        assert_eq!(items[0], "set_position");
        assert!(complete("x.pos", 5).is_none(), "metodo nao sugere");
        assert!(complete("a", 1).is_none(), "uma letra nao sugere");
        let s = "fn on_";
        assert!(complete(s, 6).unwrap().1.contains(&"on_update"));
    }
    #[test]
    fn knows_the_call_around_the_cursor() {
        let s = "set_position(this.id, p.x, ";
        assert_eq!(call_at(s, s.len()), Some(("set_position".into(), 3)));
        assert_eq!(call_at("log(position(id).x", 18), Some(("log".into(), 1)));
        assert_eq!(call_at("let a = 1;", 10), None);
    }
    #[test]
    fn links_errors_to_lines() {
        assert_eq!(error_link("scripts/player.rhai (player) em on_update: Function not found: foo (line 5, position 3)"), Some(("scripts/player.rhai".into(), 5)));
        assert_eq!(error_link("scripts/a.rhai:7:3: funcao 'x' nao existe"), Some(("scripts/a.rhai".into(), 7)));
        assert_eq!(error_link("a cena nao tem camera"), None);
    }
    #[test]
    fn highlight_keeps_text() {
        let src = "fn on_start() { log(\"oi\"); } // fim\nlet x = 1;";
        let m = Marks { error_line: Some(2), warn_lines: vec![], hits: find_all(src, "log"), hit: 0 };
        let job = highlight(src, &m);
        assert_eq!(job.text, src);
        assert!(job.sections.iter().any(|s| s.format.italics), "comentario em italico");
        assert!(job.sections.iter().any(|s| s.format.underline != Stroke::NONE), "linha com erro sublinhada");
    }
}
