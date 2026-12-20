//! Navegador de arquivos: arvore do projeto, abrir, criar script e cena, renomear, lixeira com
//! desfazer e "Mostrar no Finder". As operacoes ficam em `forja_core::files`.
use super::{code::open_code, hierarchy::tree};
use crate::{doc::*, ds::{fields::{TextField, section}, fonts::icons_family, texts::{arquivos as tx, atividade, codigo, comum, hier}, tokens::{color, radius, size, space, text}, widgets::{Button, Size, Variant, activity_item, icon_button}}};
use bevy_egui::egui::{self, FontId, RichText};
use egui_phosphor::regular as ph;
use forja_core::files::{self, Node};
use std::time::{Duration, Instant};

/// Estado do navegador que nao precisa ficar no documento.
#[derive(Clone, Default)]
struct View {
    files: bool,
    /// Pedindo nome: (pasta, texto). Pasta "scripts" = novo script, "scenes" = nova cena.
    new: Option<(&'static str, String)>,
    /// Renomeando: (caminho, texto)
    rename: Option<(String, String)>,
    /// Ultimo arquivo mandado para a lixeira, para o "Desfazer"
    trashed: Option<(String, String, Instant)>,
    /// Pede o foco do campo de nome uma vez so. Pedir em todo quadro apaga o `lost_focus`
    /// (o egui calcula na hora), e ai Enter, Esc e clique fora nao fazem nada.
    focus: bool,
    /// Pastas que a pessoa abriu ou fechou (o padrao e scripts e cenas abertas).
    toggled: std::collections::BTreeSet<String>,
    /// Lateral recolhida (clique no icone ativo da barra de atividades).
    hidden: bool,
}

fn view_id() -> egui::Id { egui::Id::new("forja_files") }
fn view(ctx: &egui::Context) -> View { ctx.data(|d| d.get_temp(view_id())).unwrap_or_default() }

/// So para as fotos: mostra Arquivos (ou Objetos) na lateral.
#[cfg(test)]
pub fn set_files(ctx: &egui::Context, on: bool) { let mut v = view(ctx); v.files = on; ctx.data_mut(|d| d.insert_temp(view_id(), v)); }

/// A lateral (Objetos ou Arquivos) esta aberta? Recolhe ao clicar no icone ativo da barra de atividades.
pub fn left_open(ctx: &egui::Context) -> bool { !view(ctx).hidden }

/// Barra de atividades (EDITOR_THEME §2.5): coluna de icones na borda esquerda da janela. Clicar troca a
/// lateral; clicar no icone ativo recolhe ou abre a lateral, dando mais espaco para a cena.
pub fn activity(ui: &mut egui::Ui, _ed: &mut Ed) {
    let mut v = view(ui.ctx());
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.add_space(space::S4);
    for (files, glyph, tip) in [(false, ph::TREE_STRUCTURE, hier::TITULO.get()), (true, ph::FOLDER_SIMPLE, atividade::ARQUIVOS.get())] {
        let on = v.files == files && !v.hidden;
        let r = activity_item(ui, glyph, tip, on, 0);
        if r.clicked() { if v.files == files { v.hidden = !v.hidden; } else { v.files = files; v.hidden = false; } }
        // Arrastando um objeto (para virar molde) ou um molde (para virar copia): passar pelo icone abre o painel dele.
        let carrying = egui::DragAndDrop::has_payload_of_type::<String>(ui.ctx()) || egui::DragAndDrop::has_payload_of_type::<super::prefab::MoldDrag>(ui.ctx());
        if carrying && r.contains_pointer() && !on { v.files = files; v.hidden = false; }
    }
    ui.ctx().data_mut(|d| d.insert_temp(view_id(), v));
}

/// Lateral da esquerda: Objetos (hierarquia) ou Arquivos, escolhidos na barra de atividades.
pub fn left(ui: &mut egui::Ui, ed: &mut Ed) {
    let mut v = view(ui.ctx());
    if v.files { panel(ui, ed, &mut v); } else { tree(ui, ed); }
    ui.ctx().data_mut(|d| d.insert_temp(view_id(), v));
}

fn panel(ui: &mut egui::Ui, ed: &mut Ed, v: &mut View) {
    let Some(root) = ed.doc.as_ref().map(|d| d.root.clone()) else { return };
    // Cabecalho do painel (Brasa 2.0): titulo de secao e as acoes em icone a direita.
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), size::PANEL_HEADER), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        section(ui, tx::TITULO.get());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(icon_button(ph::FILM_SLATE, tx::NOVA_CENA.get())).clicked() { v.new = Some(("scenes", String::new())); v.rename = None; v.focus = true; }
            if ui.add(icon_button(ph::FILE_PLUS, tx::NOVO_SCRIPT.get())).clicked() { v.new = Some(("scripts", String::new())); v.rename = None; v.focus = true; }
        });
    });
    if let Some((dir, name)) = &mut v.new {
        let mut done = None;
        ui.horizontal(|ui| {
            // Sobra para Criar e X sem alargar o painel.
            let hint = if *dir == "scripts" { codigo::NOVO_SCRIPT_TITULO.get() } else { "Nome da cena" };
            let r = ui.add(TextField::new(name).hint(hint).width((ui.available_width() - 96.0).max(80.0)));
            if std::mem::take(&mut v.focus) { r.request_focus(); }
            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { done = Some(true); }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) { done = Some(false); }
            if ui.add(Button::primary("Criar").size(Size::Sm).enabled(!name.trim().is_empty())).clicked() { done = Some(true); }
            if ui.add(icon_button(ph::X, "Cancelar (Esc)")).clicked() { done = Some(false); }
        });
        match done {
            Some(true) if name.trim().is_empty() => {}
            Some(true) => {
                let r = if *dir == "scripts" { files::new_script(&root, name).inspect(|p| open_code(ed, p)) } else { files::new_scene(&root, name).inspect(|n| ed.acts.push(Act::Scene(n.clone()))) };
                match r { Ok(p) => { ed.say(Level::Info, format!("{p} criado")); v.new = None; } Err(e) => ed.say(Level::Error, e) }
            }
            Some(false) => v.new = None,
            None => {}
        }
    }
    if let Some((rel, t, at)) = v.trashed.clone() {
        if at.elapsed() > Duration::from_secs(10) { v.trashed = None; } else {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(tx::EXCLUIDO.replace("{arquivo}", rel.rsplit('/').next().unwrap_or(&rel))).size(text::SMALL).color(color::TEXT_SECONDARY));
                if ui.add(Button::new(comum::DESFAZER.get()).variant(Variant::Ghost).size(Size::Sm)).clicked() {
                    match files::restore(&root, &t) { Ok(p) => ed.say(Level::Info, format!("{p} voltou")), Err(e) => ed.say(Level::Error, e) }
                    v.trashed = None;
                }
            });
            ui.ctx().request_repaint_after(Duration::from_secs(1));
        }
    }
    // Objeto arrastado da Hierarquia: o painel inteiro e o lugar de soltar, e vira molde em prefabs/ (§1.2).
    if let Some(id) = egui::DragAndDrop::payload::<String>(ui.ctx()) {
        let area = ui.available_rect_before_wrap();
        let r = ui.interact(area, ui.id().with("soltar-objeto"), egui::Sense::hover());
        let on = r.contains_pointer();
        ui.painter().rect(area.shrink(2.0), radius::SM, if on { color::BG_HOVER } else { egui::Color32::TRANSPARENT }, egui::Stroke::new(1.0, if on { color::ACCENT } else { color::BORDER_DEFAULT }), egui::StrokeKind::Inside);
        // O aviso ganha a linha dele no topo, para a lista nao passar por cima.
        ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), size::ROW + space::S4), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.add_space(space::S8);
            ui.label(RichText::new(ph::CUBE).family(icons_family()).size(size::ICON).color(color::ACCENT_TEXT));
            ui.add(egui::Label::new(RichText::new(crate::ds::texts::preencher(crate::ds::texts::molde::SOLTE_PARA_CRIAR, &[("nome", &id.as_str())])).size(text::SMALL).color(if on { color::TEXT_PRIMARY } else { color::TEXT_SECONDARY })).truncate());
        });
        if r.dnd_release_payload::<String>().is_some() { super::prefab::create(ed, &id); }
        ui.ctx().request_repaint();
    }
    let mut nodes = files::tree(&root);
    // Moldes (U1): a pasta prefabs/ entra na lista quando existe (a lista fixa do core ainda nao a tem).
    let molds = forja_core::prefab::list(&root);
    if !molds.is_empty() && !nodes.iter().any(|n| n.path == forja_core::prefab::DIR) {
        let dir = forja_core::prefab::DIR;
        let children = molds.iter().map(|m| { let name = format!("{m}{}", forja_core::prefab::EXT); Node { path: format!("{dir}/{name}"), name, dir: false, children: vec![] } }).collect();
        nodes.push(Node { path: dir.into(), name: dir.into(), dir: true, children });
    }
    if nodes.iter().all(|n| n.children.is_empty()) {
        ui.label(RichText::new(tx::VAZIO).color(color::TEXT_SECONDARY));
    }
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for n in &nodes { node(ui, ed, v, &root, n, 0); }
    });
}

/// Pastas abertas: scripts e cenas comecam abertas; `toggled` guarda o que a pessoa trocou.
fn is_open(v: &View, path: &str) -> bool { (path == "scripts" || path == "scenes") != v.toggled.contains(path) }

/// Uma linha da arvore (Brasa 2.0): 24 px, icone neutro de 14 px; selecionada com fundo do acento e
/// barra de 2 px a esquerda. Devolve a resposta da linha.
fn row(ui: &mut egui::Ui, id: &str, depth: usize, caret: Option<bool>, glyph: &str, name: &str, selected: bool) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(egui::vec2(ui.available_width(), size::ROW), egui::Sense::click());
    let r = r.on_hover_text(id);
    if !ui.is_rect_visible(rect) { return r; }
    let p = ui.painter_at(rect);
    // Linha "flutuante": fundo arredondado com 1 px de folga em cima e embaixo.
    let pill = rect.shrink2(egui::vec2(0.0, 1.0));
    if selected { p.rect_filled(pill, radius::SM, color::BG_SELECTED); } else if r.hovered() { p.rect_filled(pill, radius::SM, color::BG_HOVER); }
    for k in 0..depth { let gx = rect.left() + space::S8 + k as f32 * 14.0 + 5.0; p.vline(gx, rect.y_range(), egui::Stroke::new(1.0, if selected { color::ACCENT.gamma_multiply(0.6) } else { color::BORDER_SUBTLE })); }
    let x = rect.left() + space::S8 + depth as f32 * 14.0;
    let y = rect.center().y;
    let ink = if selected { color::ON_SELECTED } else { color::TEXT_SECONDARY };
    if let Some(open) = caret {
        p.text(egui::pos2(x + 5.0, y), egui::Align2::CENTER_CENTER, if open { ph::CARET_DOWN } else { ph::CARET_RIGHT }, FontId::new(10.0, icons_family()), if selected { color::ON_SELECTED } else { color::TEXT_MUTED });
    }
    // Molde: o icone do molde em ACCENT_TEXT, como as copias na Hierarquia (§1.7).
    let tint = if name.ends_with(forja_core::prefab::EXT) { color::ACCENT_TEXT } else { color::ICON };
    p.text(egui::pos2(x + 20.0, y), egui::Align2::CENTER_CENTER, glyph, FontId::new(size::ICON, icons_family()), if selected { color::ON_SELECTED } else { tint });
    let mut job = egui::text::LayoutJob::simple_singleline(name.into(), FontId::proportional(text::BODY), ink);
    job.wrap = egui::text::TextWrapping::truncate_at_width((rect.right() - x - 34.0).max(20.0));
    let g = ui.ctx().fonts_mut(|f| f.layout_job(job));
    p.galley(egui::pos2(x + 31.0, y - g.size().y / 2.0), g, ink);
    r
}

fn node(ui: &mut egui::Ui, ed: &mut Ed, v: &mut View, root: &std::path::Path, n: &Node, depth: usize) {
    if n.dir {
        let open = is_open(v, &n.path);
        let r = row(ui, &n.path, depth, Some(open), if open { ph::FOLDER_OPEN } else { ph::FOLDER }, &n.name, false);
        if r.clicked() && !v.toggled.remove(&n.path) { v.toggled.insert(n.path.clone()); }
        if open { for c in &n.children { node(ui, ed, v, root, c, depth + 1); } }
        return;
    }
    if let Some((p, name)) = &mut v.rename && *p == n.path {
        let r = ui.add(TextField::new(name)).on_hover_text("Enter confirma, Esc cancela");
        if std::mem::take(&mut v.focus) { r.request_focus(); }
        // Enter confirma; Esc ou clique fora cancela.
        if r.lost_focus() {
            if ui.input(|i| i.key_pressed(egui::Key::Enter)) && name.trim() != n.name {
                match files::rename(root, &n.path, name) {
                    Ok(r) => {
                        for c in ed.code.iter_mut().filter(|c| c.path == n.path) { c.path = r.path.clone(); }
                        let mut m = format!("Agora se chama {}", r.path);
                        if !r.scripts.is_empty() { m += &format!(". Ainda citam o nome antigo: {}", r.scripts.join(", ")); }
                        ed.say(if r.scripts.is_empty() { Level::Info } else { Level::Warn }, m);
                    }
                    Err(e) => ed.say(Level::Error, e),
                }
            }
            v.rename = None;
        }
        return;
    }
    let glyph = if n.name.ends_with(".rhai") || n.name.ends_with(".sculta") { ph::FILE_CODE } else if n.name.ends_with(".shadergraph.json") { ph::GRAPH } else if n.name.ends_with(".scene.json") { ph::FILM_SLATE } else if n.name.ends_with(forja_core::prefab::EXT) { ph::CUBE } else if n.path.starts_with("sounds/") { ph::SPEAKER_HIGH } else if n.path.starts_with("images/") { ph::IMAGE } else if n.path.starts_with("models/") { ph::CUBE } else { ph::FILE };
    let scene = n.path.strip_prefix("scenes/").and_then(|s| s.strip_suffix(".scene.json"));
    let selected = match ed.tab {
        Tab::Code => ed.code.get(ed.code_at).is_some_and(|c| c.path == n.path),
        Tab::Image => ed.images.get(ed.image_at).is_some_and(|p| *p == n.path),
        _ => scene.is_some() && ed.doc.as_ref().map(|d| d.name.as_str()) == scene,
    };
    let r = row(ui, &n.path, depth, None, glyph, &n.name, selected);
    if r.clicked() { open(ui.ctx(), ed, n); }
    // Molde: arrasta para a Cena ou para a Hierarquia e vira copia (§1.3).
    if let Some(m) = n.path.strip_prefix("prefabs/").and_then(|p| p.strip_suffix(forja_core::prefab::EXT)) {
        let d = r.interact(egui::Sense::click_and_drag());
        d.dnd_set_drag_payload(super::prefab::MoldDrag(m.to_string()));
        if d.dragged() { egui::Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), ui.id().with("arrastando-molde"), egui::PopupAnchor::Pointer).gap(12.0).show(|ui| ui.label(format!("{} {m}", ph::CUBE))); }
    }
    r.context_menu(|ui| {
        if ui.button("Abrir").clicked() { open(ui.ctx(), ed, n); ui.close(); }
        if ui.button(comum::RENOMEAR).clicked() { v.rename = Some((n.path.clone(), n.name.clone())); v.new = None; v.focus = true; ui.close(); }
        if ui.button(tx::MOSTRAR_FINDER).clicked() { let _ = std::process::Command::new("open").arg("-R").arg(root.join(&n.path)).spawn(); ui.close(); }
        if ui.button(tx::EXCLUIR).clicked() {
            // O que esta na tela vai junto: salva antes de mover.
            super::code::save_all(ed);
            match files::trash(root, &n.path) {
                Ok(t) => { ed.code.retain(|c| c.path != n.path); ed.code_at = ed.code_at.min(ed.code.len().saturating_sub(1)); v.trashed = Some((n.path.clone(), t, Instant::now())); }
                Err(e) => ed.say(Level::Error, e),
            }
            ui.close();
        }
    });
}

fn open(ctx: &egui::Context, ed: &mut Ed, n: &Node) {
    // Grafo de shader (U6): abre na aba Shader do painel de baixo.
    if n.name.ends_with(&format!(".{}", forja_core::shader_graph::EXT)) {
        let root = ed.doc.as_ref().map(|d| d.root.clone()).unwrap_or_default();
        if let Err(e) = super::shader_graph::open(ctx, &root, &n.path) { ed.say(Level::Error, crate::ds::texts::grafo::NAO_ABRIU.get().replace("{arquivo}", &n.path).replace("{erro}", &e)); }
        return;
    }
    // Molde (U1): abre o modo molde na aba Cena.
    if let Some(m) = n.path.strip_prefix("prefabs/").and_then(|p| p.strip_suffix(forja_core::prefab::EXT)) { ed.open_mold(m); return; }
        // Scripts e dados do jogo (data/*.json) abrem na aba de codigo.
    if n.name.ends_with(".rhai") || n.name.ends_with(".sculta") || (n.path.starts_with("data/") && n.name.ends_with(".json")) { open_code(ed, &n.path); }
    else if super::image_view::is_image(&n.path) { super::image_view::open(ed, &n.path); }
    else if let Some(s) = n.path.strip_prefix("scenes/").and_then(|s| s.strip_suffix(".scene.json")) { ed.acts.push(Act::Scene(s.into())); ed.tab = Tab::Scene; }
}

#[cfg(test)]
mod tests {
    use super::*;
    use forja_core::{history, ops};

    /// `FORJA_FOTOS=pasta cargo test -p forja_editor fotos_codigo` grava Arquivos, Codigo e IA no estilo 2.0.
    #[test]
    fn fotos_codigo_ia_arquivos() {
        use crate::ds::photo::{foto, gravar, pasta};
        let Some(dir) = pasta() else { return };
        let root = std::env::temp_dir().join(format!("forja-fotos-caio-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Meu Jogo", "com.teste.fotos").unwrap();
        files::new_script(&root, "player").unwrap();
        files::new_script(&root, "moeda").unwrap();
        std::fs::write(root.join("images/ceu.png"), b"png").unwrap();
        let s = ops::load_scene(&root, "main").unwrap();
        let mut s2 = s.clone();
        ops::upsert(&mut s2, &[serde_json::json!({"id": "moeda"})]).unwrap();
        history::record(&root, "mcp", None, history::scene_change("main", Some(s), &s2, &["moeda".into()], &[], &[]).unwrap()).unwrap();
        history::record(&root, "mcp", None, history::script_change("scripts/moeda.rhai", None, "fn on_start() {}\n").unwrap()).unwrap();
        history::touch_mcp(&root, "scene_edit");
        let mut ed = Ed { doc: Some(Doc::open(&root, None).unwrap()), ..Default::default() };
        super::super::code::open_code(&mut ed, "scripts/moeda.rhai");
        super::super::code::open_code(&mut ed, "scripts/player.rhai");
        ed.code[1].text.push_str("\nfn on_tap() {\n    set_postion(\"player\", 0.0, 2.0);\n}\n");
        ed.code[1].error = forja_core::validate::syntax_error(&ed.code[1].text);
        ed.tab = Tab::Code;
        gravar(&foto(280.0, 360.0, 4, |ui| { egui::Frame::new().fill(color::BG_SIDEBAR).inner_margin(space::S8).show(ui, |ui| panel(ui, &mut ed, &mut View::default())); }), &dir.join("caio-arquivos.png"));
        gravar(&foto(720.0, 360.0, 4, |ui| {
            ui.horizontal(|ui| super::super::code::tab_strip(ui, &mut ed));
            super::super::code::code(ui, &mut ed);
        }), &dir.join("caio-codigo.png"));
        gravar(&foto(380.0, 520.0, 4, |ui| { egui::Frame::new().fill(color::BG_SIDEBAR).inner_margin(space::S12).show(ui, |ui| super::super::ai::panel(ui, &mut ed)); }), &dir.join("caio-ia.png"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
