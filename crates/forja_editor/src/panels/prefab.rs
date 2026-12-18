//! Moldes (U1, DESIGN_UNITY_PARITY §1): a copia marcada na arvore, a barra do molde e os campos mudados no inspetor,
//! criar, aplicar, reverter e desligar. Arquivos e contas sao do `forja_core::prefab`; aqui fica so a tela.
use crate::{doc::*, ds::{fonts::icons_family, texts::{self, molde as tx, plural, preencher}, tokens::{color, radius, size, space, text}, widgets::{Button, Size, Variant}}};
use bevy_egui::egui::{self, RichText, Ui};
use egui_phosphor::regular as ph;
use forja_core::{GameObject, Scene, prefab};
use serde_json::Value;

/// Como a linha da arvore marca o objeto.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mark { None, Copy, Broken, Added }

fn rel(name: &str) -> String { format!("{}/{name}{}", prefab::DIR, prefab::EXT) }
/// O arquivo do molde existe. Usa a lista de arquivos do documento (ordenada, atualizada no poll): nada de disco por quadro.
pub fn file_exists(d: &Doc, name: &str) -> bool { d.files.binary_search(&rel(name)).is_ok() }

/// A cena tem alguma copia de molde. Sem nenhuma, a arvore nem procura marcas.
pub fn any(s: &Scene) -> bool { s.objects.iter().any(|o| o.prefab.is_some()) }

/// Marca da linha: raiz de copia (ou com o arquivo sumido) e objeto que so existe nesta copia.
pub fn mark(d: &Doc, o: &GameObject) -> Mark {
    if let Some(n) = &o.prefab { return if file_exists(d, n) { Mark::Copy } else { Mark::Broken }; }
    if prefab::instance_of(&d.scene, &o.id).is_none() && inside_copy(&d.scene, o) { Mark::Added } else { Mark::None }
}
/// Algum pai do objeto e parte de uma copia.
fn inside_copy(s: &Scene, o: &GameObject) -> bool {
    let mut up = o.parent.as_deref();
    for _ in 0..64 {
        let Some(p) = up else { return false };
        if prefab::instance_of(s, p).is_some() { return true; }
        up = s.objects.iter().find(|x| x.id == p).and_then(|x| x.parent.as_deref());
    }
    false
}

/// Parte de uma copia (nao a raiz): o nome vem do molde e nao se renomeia (forja_core recusa).
pub fn is_part(s: &Scene, id: &str) -> bool { id.contains('/') && prefab::instance_of(s, id).is_some_and(|(_, p)| !p.is_empty()) }

/// Nome livre para o molde de um objeto: o nome dele (so letras, numeros, _ e -) e, se ja existe, `_2`, `_3`...
pub fn free_name(root: &std::path::Path, id: &str) -> String {
    let base: String = id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect();
    let base = if base.trim_matches('_').is_empty() { "template".to_string() } else { base };
    let taken = prefab::list(root);
    (1..).map(|n| if n == 1 { base.clone() } else { format!("{base}_{n}") }).find(|n| !taken.contains(n)).unwrap()
}

/// "Criar molde": grava o arquivo e o objeto vira copia, num passo so de desfazer.
pub fn create(ed: &mut Ed, id: &str) {
    let Some(root) = ed.doc.as_ref().map(|d| d.root.clone()) else { return };
    let name = free_name(&root, id);
    match ed.edit_prefabs(|r, s| prefab::create(r, s, id, &name).map(|p| vec![p])) {
        Ok(_) => ed.say(Level::Ok, preencher(tx::CRIADO, &[("nome", &name)])),
        Err(e) => ed.say(Level::Error, crate::engine::cli(&e).into_owned()),
    }
}
/// Arquivo de molde sendo arrastado do painel Arquivos (nome do molde). Solto na Cena ou na Hierarquia vira copia.
#[derive(Clone, Debug, PartialEq)]
pub struct MoldDrag(pub String);

/// Poe uma copia do molde na cena (§1.3): nome do molde + numero se ja existe, no lugar e dentro de quem pedir.
pub fn place(ed: &mut Ed, name: &str, at: forja_core::V3, parent: Option<String>) {
    let Some(d) = &ed.doc else { return };
    let (root, id) = (d.root.clone(), d.free_id(name));
    let mut err = None;
    ed.edit(|s| if let Err(e) = prefab::instantiate(&root, s, name, &id, at, parent.as_deref()) { err = Some(e); });
    ed.commit(true);
    match err { Some(e) => ed.say(Level::Error, crate::engine::cli(&e).into_owned()), None => { ed.selected = Some(id); ed.tree.reveal(); } }
}
/// Itens "Copia de um molde…" do menu +: um por molde do projeto. Devolve o escolhido.
pub fn pick_menu(ui: &mut Ui, root: &std::path::Path) -> Option<String> {
    let mut out = None;
    ui.menu_button(tx::COPIA_DE_MOLDE.get(), |ui| {
        let list = prefab::list(root);
        if list.is_empty() { ui.label(RichText::new(tx::NENHUM_MOLDE.get()).size(text::SMALL).color(color::TEXT_MUTED)); }
        for n in list { if ui.button(format!("{} {n}", ph::CUBE)).clicked() { out = Some(n); } }
    });
    out
}

/// "Desligar do molde": a raiz deixa de ser copia; as partes ficam como objetos normais.
pub fn unlink(ed: &mut Ed, id: &str) {
    ed.edit(|s| if let Some(o) = s.objects.iter_mut().find(|o| o.id == id) { o.prefab = None; o.overrides.clear(); });
    ed.commit(true);
}
/// Aplicar no molde (um campo ou tudo, `field` None). `inner`: aplicar num molde de dentro (copia aninhada).
pub fn apply(ed: &mut Ed, id: &str, field: Option<&str>, inner: Option<&str>) {
    let r = ed.edit_prefabs(|root, s| match inner { Some(p) => prefab::apply_in(root, s, id, field, p), None => prefab::apply(root, s, id, field) });
    match r {
        Ok(files) => if let Some(n) = files.first().and_then(|p| p.file_name()).and_then(|f| f.to_str()).and_then(|f| f.strip_suffix(prefab::EXT)) { ed.say(Level::Ok, preencher(tx::APLICADO, &[("nome", &n)])) },
        Err(e) => ed.say(Level::Error, crate::engine::cli(&e).into_owned()),
    }
}
/// Volta ao valor do molde (um campo ou tudo). So a cena muda: o desfazer comum serve.
pub fn revert(ed: &mut Ed, id: &str, field: Option<&str>) {
    let Some(root) = ed.doc.as_ref().map(|d| d.root.clone()) else { return };
    let mut err = None;
    ed.edit(|s| if let Err(e) = prefab::revert(&root, s, id, field) { err = Some(e); });
    ed.commit(true);
    if let Some(e) = err { ed.say(Level::Error, crate::engine::cli(&e).into_owned()); }
}

/// O que o inspetor precisa saber de um objeto que esta dentro de uma copia.
#[derive(Clone, Default)]
pub struct Info {
    /// Raiz da copia e nome do molde mais de fora
    pub root: String,
    pub name: String,
    /// Campos diferentes do molde (JSON pointer). Vazio para objeto que so existe na copia.
    pub changed: Vec<String>,
    /// O objeto como o molde diz (para "era 1,0")
    pub source: Option<Value>,
    /// Moldes de fora para dentro: (raiz da copia, molde)
    pub chain: Vec<(String, String)>,
    pub broken: bool,
    pub error: Option<String>,
}
impl Info {
    /// O campo (ou algo dentro dele) mudou nesta copia.
    pub fn is_changed(&self, ptr: &str) -> bool { self.changed.iter().any(|c| c == ptr || c.starts_with(&format!("{ptr}/")) || ptr.starts_with(&format!("{c}/"))) }
    /// Componente que so esta copia tem (o molde nao tem): o selo no cabecalho basta, sem marcar campo a campo.
    pub fn added(&self, comp: &str) -> bool { !self.broken && self.source.as_ref().is_some_and(|s| s["components"].get(comp).is_none()) }
    /// Valor no molde, em texto curto, para as dicas.
    pub fn was(&self, ptr: &str) -> String {
        match self.source.as_ref().and_then(|s| s.pointer(ptr)) {
            Some(Value::String(s)) => format!("\"{s}\""),
            Some(Value::Number(n)) => n.as_f64().map_or(n.to_string(), |f| format!("{}", (f * 1e4).round() / 1e4)).replace('.', if texts::idioma() == 0 { "," } else { "." }),
            Some(v) => { let t = v.to_string(); if t.chars().count() > 40 { format!("{}…", t.chars().take(40).collect::<String>()) } else { t } }
            None => "—".into(),
        }
    }
}

/// Info do objeto, guardada entre quadros: so recalcula quando o objeto ou o arquivo do molde muda.
/// Fora de copia devolve None sem ler nada.
pub fn info(ctx: &egui::Context, d: &Doc, o: &GameObject) -> Option<Info> {
    // Parte de copia tem "/" no id; raiz tem `prefab`. Qualquer outro objeto sai aqui, sem custo (LEVE).
    if o.prefab.is_none() && !o.id.contains('/') { return None; }
    let chain = prefab::chain(&d.scene, &o.id);
    let (root, name) = chain.first().cloned()?;
    let json = serde_json::to_string(o).unwrap_or_default();
    let stamps: Vec<_> = chain.iter().map(|(_, n)| d.stamp(&rel(n))).collect();
    let key = egui::Id::new(("molde-info", &o.id, json, format!("{stamps:?}")));
    if let Some(i) = ctx.data(|m| m.get_temp::<Info>(key)) { return Some(i); }
    let broken = !file_exists(d, &name);
    let mut p = prefab::Prefabs::new(&d.root);
    let (changed, error) = if broken { (vec![], None) } else { match prefab::overrides(&d.scene, &o.id, &mut p) { Ok(c) => (c, None), Err(e) => (vec![], Some(e)) } };
    let source = if broken { None } else { prefab::source(&d.scene, &o.id, &mut p).ok().and_then(|s| serde_json::to_value(s).ok()) };
    let i = Info { root, name, changed, source, chain, broken, error };
    ctx.data_mut(|m| m.insert_temp(key, i.clone()));
    Some(i)
}

/// Pedido feito na tela do inspetor, resolvido depois de desenhar (precisa do Ed inteiro).
#[derive(Clone, Debug, PartialEq)]
pub enum Ask { Apply(Option<String>, Option<String>), Revert(Option<String>), Unlink, Reveal, Open }
fn ask_id() -> egui::Id { egui::Id::new("molde-pedido") }
pub fn ask(ctx: &egui::Context, a: Ask) { ctx.data_mut(|m| m.insert_temp(ask_id(), Some(a))); }
pub fn take_ask(ctx: &egui::Context) -> Option<Ask> { ctx.data_mut(|m| m.remove_temp::<Option<Ask>>(ask_id())).flatten() }
/// Faz o pedido no objeto `id`.
pub fn run(ed: &mut Ed, id: &str, a: Ask, i: &Info) {
    match a {
        Ask::Apply(f, inner) => apply(ed, id, f.as_deref(), inner.as_deref()),
        Ask::Revert(f) => revert(ed, id, f.as_deref()),
        Ask::Unlink => unlink(ed, &i.root),
        Ask::Reveal => ed.say(Level::Info, rel(&i.name)),
        Ask::Open => ed.open_mold(&i.name),
    }
}

/// Modo molde na aba Cena (§1.6): linha ACCENT de 2 px no topo e a barra "Editando o molde X" com Voltar e Esc.
/// Desenha so com um molde aberto.
pub fn mode_bar(ui: &mut Ui, ed: &mut Ed) {
    let Some(name) = ed.doc.as_ref().and_then(|d| d.mold()).map(String::from) else { return };
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 0.0, color::BG_PANEL);
    p.rect_filled(egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), 2.0)), 0.0, color::ACCENT);
    p.hline(rect.x_range(), rect.bottom() - 0.5, egui::Stroke::new(1.0, color::BORDER_SUBTLE));
    let mut back = false;
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect.shrink2(egui::vec2(space::S8, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
        ui.spacing_mut().item_spacing.x = space::S6;
        ui.label(RichText::new(ph::CUBE).family(icons_family()).size(size::ICON).color(color::ACCENT_TEXT));
        let mut job = egui::text::LayoutJob::default();
        let fmt = |f: egui::FontId, c| egui::TextFormat::simple(f, c);
        let t = preencher(tx::EDITANDO, &[("nome", &name)]);
        job.append(&t, 0.0, fmt(crate::ds::fonts::semibold(text::BODY), color::TEXT_PRIMARY));
        job.append(&format!(" {}", tx::EDITANDO_DICA.get()), 0.0, fmt(egui::FontId::proportional(text::SMALL), color::TEXT_MUTED));
        job.wrap = egui::text::TextWrapping::truncate_at_width((ui.available_width() - 200.0).max(60.0));
        ui.label(job);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            crate::ds::widgets::kbd(ui, "Esc");
            back |= ui.add(Button::new(tx::VOLTAR.get()).icon(ph::ARROW_U_UP_LEFT).variant(Variant::Ghost).size(Size::Sm)).clicked();
        });
    });
    // Esc volta, se nenhum campo de texto estiver com o cursor.
    back |= ui.memory(|m| m.focused().is_none()) && ui.input(|i| i.key_pressed(egui::Key::Escape));
    if back { ed.close_mold(false); }
}

/// Barra do molde no topo do inspetor (§1.5): nome do molde, mudancas, Reverter tudo e Aplicar no molde.
pub fn bar(ui: &mut Ui, i: &Info) {
    egui::Frame::new().fill(color::BG_PANEL).corner_radius(radius::SM).inner_margin(space::S8).show(ui, |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(space::S6, space::S4);
        ui.horizontal(|ui| {
            let (glyph, ink) = if i.broken { (ph::LINK_BREAK, color::WARNING) } else { (ph::CUBE, color::ACCENT_TEXT) };
            ui.label(RichText::new(glyph).family(icons_family()).size(size::ICON).color(ink));
            if i.broken { ui.add(egui::Label::new(RichText::new(preencher(tx::SUMIU_BARRA, &[("nome", &i.name)])).size(text::SMALL).color(color::TEXT_SECONDARY)).wrap()); return; }
            ui.label(RichText::new(tx::TITULO.get()).size(text::SMALL).color(color::TEXT_SECONDARY));
            ui.label(RichText::new(&i.name).size(text::BODY).color(color::TEXT_PRIMARY));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                crate::panels::inspector::quiet(ui);
                ui.menu_button(RichText::new(ph::DOTS_THREE).family(icons_family()).color(color::ICON), |ui| {
                    if ui.button(tx::MOSTRAR_ARQUIVO.get()).clicked() { ask(ui.ctx(), Ask::Reveal); }
                    if ui.button(tx::DESLIGAR.get()).clicked() { ask(ui.ctx(), Ask::Unlink); }
                    if ui.add_enabled(!i.changed.is_empty(), egui::Button::new(tx::REVERTER_TUDO.get())).clicked() { ask(ui.ctx(), Ask::Revert(None)); }
                });
                if ui.add(Button::new(tx::ABRIR.get()).variant(Variant::Ghost).size(Size::Sm)).clicked() { ask(ui.ctx(), Ask::Open); }
            });
        });
        // Arquivo sumido: Desligar numa linha propria, a direita (o texto quebra e nao empurra o botao para fora).
        if i.broken {
            ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), size::CONTROL_SM), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(Button::new(tx::DESLIGAR.get()).variant(Variant::Ghost).size(Size::Sm)).clicked() { ask(ui.ctx(), Ask::Unlink); }
            });
            return;
        }
        if let Some(e) = &i.error { ui.add(egui::Label::new(RichText::new(crate::engine::cli(e)).size(text::SMALL).color(color::WARNING)).wrap()); }
        if i.changed.is_empty() { return; }
        // Inspetor estreito: a contagem numa linha e os botoes na de baixo, a direita (nada se sobrepoe).
        let n = i.changed.len();
        ui.add(egui::Label::new(RichText::new(preencher(plural(n, tx::MUDANCAS_UM, tx::MUDANCAS_VARIOS), &[("n", &n)])).size(text::SMALL).color(color::TEXT_SECONDARY)).truncate());
        ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), size::CONTROL_SM), egui::Layout::right_to_left(egui::Align::Center), |ui| {
            apply_button(ui, i, None);
            if ui.add(Button::new(tx::REVERTER_TUDO.get()).variant(Variant::Ghost).size(Size::Sm)).clicked() { ask(ui.ctx(), Ask::Revert(None)); }
        });
    });
    ui.add_space(space::S8);
}
/// "Aplicar no molde"; numa copia aninhada vira um menu com cada molde, de dentro para fora (§1.5).
fn apply_button(ui: &mut Ui, i: &Info, field: Option<&str>) {
    if i.chain.len() < 2 {
        if ui.add(Button::new(tx::APLICAR.get()).size(Size::Sm)).clicked() { ask(ui.ctx(), Ask::Apply(field.map(Into::into), None)); }
        return;
    }
    ui.menu_button(tx::APLICAR.get(), |ui| for (k, (_, n)) in i.chain.iter().enumerate().rev() {
        if ui.button(preencher(tx::APLICAR_EM, &[("nome", n)])).clicked() { ask(ui.ctx(), Ask::Apply(field.map(Into::into), (k > 0).then(|| n.clone()))); }
    });
}

/// Marca do campo mudado (§1.5): barra ACCENT de 2 px na esquerda da linha, dica "era" e o menu de clique direito.
pub fn field(ui: &Ui, label: &egui::Response, i: &Info, ptr: &str) {
    // A barra vai de cima a baixo da linha do inspetor (FIELD_ROW), nao so da altura do texto.
    let y = label.rect.center().y;
    let bar = egui::Rect::from_center_size(egui::pos2(ui.max_rect().left() - space::S4 + 1.0, y), egui::vec2(2.0, size::FIELD_ROW));
    ui.ctx().layer_painter(ui.layer_id()).rect_filled(bar, 0.0, color::ACCENT);
    let was = i.was(ptr);
    let label = label.clone().on_hover_text(preencher(tx::CAMPO_DIFERENTE, &[("valor", &was)]));
    label.context_menu(|ui| {
        apply_button(ui, i, Some(ptr));
        if ui.button(preencher(tx::REVERTER_CAMPO, &[("valor", &was)])).clicked() { ask(ui.ctx(), Ask::Revert(Some(ptr.into()))); }
    });
}

/// Selo "so nesta copia" no cabecalho do componente (§1.5): discreto, texto 11 em ACCENT_TEXT sobre BG_CONTROL.
pub fn only_here_chip(ui: &mut Ui) {
    // Desenhado na mao: num cabecalho alto, um Frame cresceria na altura toda.
    let g = ui.painter().layout_no_wrap(tx::SO_NESTA_COPIA.get().into(), egui::FontId::proportional(11.0), color::ACCENT_TEXT);
    let (rect, _) = ui.allocate_exact_size(g.size() + egui::vec2(2.0 * space::S6, 2.0 * space::S2), egui::Sense::hover());
    ui.painter().rect_filled(rect, radius::XS, color::BG_CONTROL);
    ui.painter().galley(rect.center() - g.size() / 2.0, g, color::ACCENT_TEXT);
}
/// Componentes que o molde tem e esta copia tirou: uma linha com Reverter para cada (§1.5).
pub fn removed(ui: &mut Ui, i: &Info, comps: &serde_json::Map<String, Value>) {
    let Some(src) = i.source.as_ref().and_then(|s| s["components"].as_object()) else { return };
    for c in src.keys().filter(|c| !comps.contains_key(*c)) {
        ui.horizontal(|ui| {
            ui.set_min_height(size::FIELD_ROW);
            ui.label(RichText::new(ph::MINUS_CIRCLE).family(icons_family()).size(size::ICON).color(color::ICON));
            ui.label(RichText::new(preencher(tx::COMPONENTE_TIRADO, &[("componente", &crate::panels::inspector::title(c))])).size(text::SMALL).color(color::TEXT_MUTED));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(Button::new(tx::REVERTER.get()).variant(Variant::Ghost).size(Size::Sm)).clicked() { ask(ui.ctx(), Ask::Revert(Some(format!("/components/{c}")))); }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use forja_core::ops;
    use serde_json::json;

    fn project() -> (std::path::PathBuf, Ed) {
        let tmp = std::env::temp_dir().join(format!("forja-molde-{}-{}", std::process::id(), rand_tag()));
        ops::create_project(&tmp, "Moldes", "com.teste.moldes").unwrap();
        let mut s = ops::load_scene(&tmp, "main").unwrap();
        ops::upsert(&mut s, &[json!({"id": "bau", "position": [2, 0, 0], "components": {"mesh": {"shape": "box"}}}), json!({"id": "tampa", "parent": "bau", "components": {"mesh": {"shape": "box", "color": "#ff0000"}}})]).unwrap();
        ops::save_scene(&tmp, "main", &s).unwrap();
        let ed = Ed { recent: vec![], doc: Some(Doc::open(&tmp, None).unwrap()), ..Default::default() };
        (tmp, ed)
    }
    fn ctx_files() -> egui::Context { egui::Context::default() }
    fn rand_tag() -> u128 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() }
    fn obj<'a>(ed: &'a Ed, id: &str) -> &'a GameObject { ed.doc.as_ref().unwrap().scene.objects.iter().find(|o| o.id == id).unwrap() }

    /// Criar, mudar, aplicar, reverter e desfazer: a cena no disco guarda so a raiz da copia, e o desfazer
    /// de "Criar molde" apaga o arquivo.
    #[test]
    fn criar_aplicar_reverter_e_desfazer() {
        let (tmp, mut ed) = project();
        assert_eq!(free_name(&tmp, "bau"), "bau");
        create(&mut ed, "bau");
        let file = tmp.join("prefabs/bau.prefab.json");
        assert!(file.is_file(), "{:?}", ed.log.iter().map(|l| &l.1).collect::<Vec<_>>());
        assert_eq!(obj(&ed, "bau").prefab.as_deref(), Some("bau"));
        assert!(ed.doc.as_ref().unwrap().scene.objects.iter().any(|o| o.id == "bau/tampa"));
        let disk = std::fs::read_to_string(tmp.join("scenes/main.scene.json")).unwrap();
        assert!(!disk.contains("bau/tampa"), "no disco so a raiz: {disk}");
        assert_eq!(free_name(&tmp, "bau"), "bau_2");
        let d = ed.doc.as_ref().unwrap();
        assert_eq!(mark(d, obj(&ed, "bau")), Mark::Copy);
        assert_eq!(mark(d, obj(&ed, "bau/tampa")), Mark::None);

        // Mudou a cor da tampa: aparece como mudanca, com o valor do molde na dica.
        ed.edit(|s| s.objects.iter_mut().find(|o| o.id == "bau/tampa").unwrap().components.mesh.as_mut().unwrap().color = "#00ff00".into());
        ed.commit(true);
        assert!(is_part(&ed.doc.as_ref().unwrap().scene, "bau/tampa") && !is_part(&ed.doc.as_ref().unwrap().scene, "bau"));
        let ctx = egui::Context::default();
        let i = info(&ctx, ed.doc.as_ref().unwrap(), obj(&ed, "bau/tampa")).unwrap();
        assert_eq!((i.root.as_str(), i.name.as_str()), ("bau", "bau"));
        assert_eq!(i.changed, ["/components/mesh/color"]);
        assert!(i.is_changed("/components/mesh/color") && i.is_changed("/components/mesh") && !i.is_changed("/position"));
        assert_eq!(i.was("/components/mesh/color"), "\"#ff0000\"");
        assert!(!i.added("mesh") && i.added("audio"));
        // A posicao da raiz e da copia: nao conta.
        assert!(info(&ctx, ed.doc.as_ref().unwrap(), obj(&ed, "bau")).unwrap().changed.is_empty());

        apply(&mut ed, "bau/tampa", Some("/components/mesh/color"), None);
        assert!(std::fs::read_to_string(&file).unwrap().contains("#00ff00"), "{:?}", ed.log.iter().map(|l| &l.1).collect::<Vec<_>>());
        let i = info(&ctx, ed.doc.as_ref().unwrap(), obj(&ed, "bau/tampa")).unwrap();
        assert!(i.changed.is_empty(), "{:?}", i.changed);

        // Desfazer o aplicar volta o arquivo.
        ed.step(true);
        assert!(std::fs::read_to_string(&file).unwrap().contains("#ff0000"));
        revert(&mut ed, "bau/tampa", None);
        assert_eq!(obj(&ed, "bau/tampa").components.mesh.as_ref().unwrap().color, "#ff0000");

        // Objeto posto dentro da copia ganha o "+".
        ed.edit(|s| s.objects.push(serde_json::from_value(json!({"id": "brilho", "parent": "bau/tampa"})).unwrap()));
        ed.commit(true);
        assert_eq!(mark(ed.doc.as_ref().unwrap(), obj(&ed, "brilho")), Mark::Added);

        // Desfazer tudo ate antes do molde: o arquivo some e o bau volta a ser objeto normal.
        for _ in 0..4 { ed.step(true); }
        assert!(!file.exists(), "{:?}", ed.log.iter().map(|l| &l.1).collect::<Vec<_>>());
        assert!(obj(&ed, "bau").prefab.is_none());
        assert!(ed.doc.as_ref().unwrap().scene.objects.iter().any(|o| o.id == "tampa"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// FORJA_FOTOS=pasta: arvore com copia, parte, objeto so da copia e molde sumido; inspetor da parte mudada.
    #[test]
    fn fotos_dos_moldes() {
        use crate::ds::photo::{foto, gravar, pasta};
        let Some(dir) = pasta() else { return };
        let (tmp, mut ed) = project();
        create(&mut ed, "bau");
        ed.edit(|s| {
            s.objects.iter_mut().find(|o| o.id == "bau/tampa").unwrap().components.mesh.as_mut().unwrap().color = "#00ff00".into();
            s.objects.iter_mut().find(|o| o.id == "bau/tampa").unwrap().components.audio = Some(serde_json::from_value(json!({"path": "sounds/abrir.ogg"})).unwrap());
            s.objects.push(serde_json::from_value(json!({"id": "brilho", "parent": "bau/tampa", "components": {"light": {"kind": "point", "intensity": 100000}}})).unwrap());
            s.objects.push(serde_json::from_value(json!({"id": "barril", "prefab": "barril", "components": {"mesh": {"shape": "cylinder"}}})).unwrap());
        });
        ed.commit(true);
        ed.selected = Some("bau/tampa".into());
        let tree = |ed: &mut Ed| foto(260.0, 300.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| crate::panels::hierarchy::tree(ui, ed)); });
        // Duas passadas: a primeira monta a lista, a segunda desenha com tudo medido.
        let _ = tree(&mut ed);
        gravar(&tree(&mut ed), &dir.join("molde-hierarquia.png"));
        let insp = |ed: &mut Ed| foto(300.0, 1700.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| crate::panels::inspector::inspect(ui, ed)); });
        let _ = insp(&mut ed);
        gravar(&insp(&mut ed), &dir.join("molde-inspetor.png"));
        // Arquivo sumido: a barra com Desligar.
        ed.selected = Some("barril".into());
        let small = |ed: &mut Ed| foto(300.0, 420.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| crate::panels::inspector::inspect(ui, ed)); });
        let _ = small(&mut ed);
        gravar(&small(&mut ed), &dir.join("molde-inspetor-sumiu.png"));
        // Componente tirado nesta copia: a linha com Reverter no fim.
        ed.edit(|s| s.objects.iter_mut().find(|o| o.id == "bau/tampa").unwrap().components.mesh = None);
        ed.commit(true);
        ed.selected = Some("bau/tampa".into());
        let _ = small(&mut ed);
        gravar(&foto(300.0, 900.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| crate::panels::inspector::inspect(ui, &mut ed)); }), &dir.join("molde-inspetor-tirado.png"));
        // Seta "Abrir molde" com o mouse na linha da copia (bau e a 4a linha: y ~ 8 + 32 + 4 + 40 + 4 + 3*28 + 14).
        {
            use crate::ds::photo::foto_mouse;
            ed.selected = None;
            let at = Some(egui::pos2(120.0, 8.0 + size::PANEL_HEADER + size::CONTROL_MD + 4.0 + 3.0 * size::ROW + size::ROW / 2.0));
            let _ = foto_mouse(260.0, 300.0, 4, at, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| crate::panels::hierarchy::tree(ui, &mut ed)); });
            gravar(&foto_mouse(260.0, 300.0, 4, at, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| crate::panels::hierarchy::tree(ui, &mut ed)); }), &dir.join("molde-seta-abrir.png"));
            // Arquivos com um objeto da Hierarquia sendo arrastado por cima: o painel e o lugar de soltar.
            crate::panels::files::set_files(&ctx_files(), true);
            let shot = foto_mouse(260.0, 300.0, 4, Some(egui::pos2(130.0, 150.0)), |ui| {
                crate::panels::files::set_files(ui.ctx(), true);
                egui::DragAndDrop::set_payload(ui.ctx(), "bau".to_string());
                egui::Frame::new().inner_margin(8).show(ui, |ui| crate::panels::files::left(ui, &mut ed));
            });
            gravar(&shot, &dir.join("molde-soltar-em-arquivos.png"));
        }
        // Modo molde: a barra da aba Cena e a arvore so com o molde.
        ed.open_mold("bau");
        gravar(&foto(760.0, 40.0, 4, |ui| mode_bar(ui, &mut ed)), &dir.join("molde-modo-barra.png"));
        let _ = tree(&mut ed);
        gravar(&tree(&mut ed), &dir.join("molde-modo-hierarquia.png"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// Modo molde: abre so o molde, cada mudanca grava o arquivo, o desfazer e do nivel, e ao voltar a copia
    /// da cena segue o molde e a selecao volta.
    #[test]
    fn editar_o_molde() {
        let (tmp, mut ed) = project();
        create(&mut ed, "bau");
        ed.selected = Some("bau".into());
        let steps = ed.steps();
        ed.open_mold("bau");
        let d = ed.doc.as_ref().unwrap();
        assert_eq!(d.mold(), Some("bau"));
        assert_eq!(d.scene.objects.iter().map(|o| o.id.as_str()).collect::<Vec<_>>(), ["bau", "tampa"], "so o molde, com os ids dele");
        assert!(ed.selected.is_none() && ed.steps() == 0);
        ed.edit(|s| s.objects[1].components.mesh.as_mut().unwrap().color = "#0000ff".into());
        ed.commit(true);
        let file = std::fs::read_to_string(tmp.join("prefabs/bau.prefab.json")).unwrap();
        assert!(file.contains("#0000ff"), "{file}");
        let scene = std::fs::read_to_string(tmp.join("scenes/main.scene.json")).unwrap();
        assert!(!scene.contains("#0000ff"), "a cena nao muda");
        ed.close_mold(false);
        let d = ed.doc.as_ref().unwrap();
        assert!(d.mold().is_none());
        assert_eq!(obj(&ed, "bau/tampa").components.mesh.as_ref().unwrap().color, "#0000ff", "a copia segue o molde");
        assert_eq!((ed.selected.as_deref(), ed.steps()), (Some("bau"), steps));
        // Copia nova pelo menu ou arrastando o arquivo: bau_2, no lugar pedido, selecionada.
        place(&mut ed, "bau", [3.0, 0.0, 1.0], None);
        assert_eq!(ed.selected.as_deref(), Some("bau_2"));
        assert_eq!((obj(&ed, "bau_2").prefab.as_deref(), obj(&ed, "bau_2").position), (Some("bau"), [3.0, 0.0, 1.0]));
        assert!(ed.doc.as_ref().unwrap().scene.objects.iter().any(|o| o.id == "bau_2/tampa"));
        ed.step(true);
        assert!(!ed.doc.as_ref().unwrap().scene.objects.iter().any(|o| o.id.starts_with("bau_2")));
        // Molde que nao existe: avisa e fica na cena, com a selecao.
        ed.selected = Some("bau".into());
        ed.open_mold("nada");
        assert!(ed.doc.as_ref().unwrap().mold().is_none() && ed.selected.as_deref() == Some("bau"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// Arquivo do molde apagado por fora: a copia continua, marcada como quebrada.
    #[test]
    fn molde_sumido() {
        let (tmp, mut ed) = project();
        create(&mut ed, "bau");
        std::fs::remove_file(tmp.join("prefabs/bau.prefab.json")).unwrap();
        let d = ed.doc.as_mut().unwrap();
        d.files.retain(|f| !f.starts_with("prefabs/"));
        assert_eq!(mark(d, d.scene.objects.iter().find(|o| o.id == "bau").unwrap()), Mark::Broken);
        let i = info(&egui::Context::default(), ed.doc.as_ref().unwrap(), obj(&ed, "bau")).unwrap();
        assert!(i.broken && i.changed.is_empty());
        unlink(&mut ed, "bau");
        assert!(obj(&ed, "bau").prefab.is_none());
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
