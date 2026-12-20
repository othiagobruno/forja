//! Painel da esquerda: arvore de objetos da cena, menu Adicionar e lista de scripts.
use super::inspector;
use crate::{doc::*, ds::{fields::section, fonts::icons_family, texts, tokens::{color, radius, size, text}}, theme::*};
use bevy::prelude::{EulerRot, GlobalTransform, Quat, Transform};
use bevy_egui::egui::{self, Align, Color32, FontId, Key, Layout, Modifiers, RichText, text::LayoutJob};
use egui_phosphor::regular as ph;
use forja_core::{Components, GameObject, Scene, ops, rename};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

/// O que a arvore lembra entre um quadro e outro.
#[derive(Default)]
pub struct Tree {
    /// Nome em edicao na linha: objeto, texto e se o campo ja recebeu o cursor
    editing: Option<(String, String, bool)>,
    renamed: Option<Renamed>,
    /// Grupos fechados
    pub(crate) closed: HashSet<String>,
    /// Rola a lista ate o objeto selecionado
    reveal: bool,
    /// O ultimo clique foi aqui, entao setas e F com Command sao da arvore
    focus: bool,
}
impl Tree { pub fn focused(&self) -> bool { self.focus } pub fn reveal(&mut self) { self.reveal = true; } }
/// Quem ainda cita o nome antigo depois de renomear.
struct Renamed { old: String, new: String, scripts: Vec<String>, params: Vec<String>, scenes: Vec<String> }

/// Onde soltar o objeto arrastado.
#[derive(Clone, PartialEq, Debug)]
pub enum Drop { Before(String), After(String), Inside(String), Root }

/// Modelos prontos do menu Adicionar.
fn presets() -> Vec<(&'static str, &'static str, Value)> {
    let solid = |s: &str, c: &str| json!({"mesh": {"shape": s, "color": c}, "collider": {}, "rigidbody": {"kind": "static"}});
    vec![
        ("Caixa", "box", solid("box", "#c9ced8")), ("Esfera", "sphere", solid("sphere", "#c9ced8")), ("Cápsula", "capsule", json!({"mesh": {"shape": "capsule", "size": [0.8, 1.6, 0.8], "color": "#ff7a3d"}, "collider": {}, "rigidbody": {"kind": "dynamic", "lock_rotation": true}})),
        ("Cilindro", "cylinder", solid("cylinder", "#c9ced8")), ("Chão", "ground", json!({"mesh": {"shape": "box", "size": [10, 1, 10], "color": "#7cc96b"}, "collider": {}, "rigidbody": {"kind": "static"}})),
        (texts::add::MODELO_TEXTO.get(), "model", json!({"model": {"path": ""}, "collider": {}, "rigidbody": {"kind": "static"}})),
        ("-", "", json!({})), ("Sol", "sun", json!({"light": {"kind": "directional", "intensity": 8000, "shadows": true}})), ("Lâmpada", "lamp", json!({"light": inspector::initial("light")})), ("Câmera", "camera", json!({"camera": {}})), ("Partículas", "particles", json!({"particles": {"rate": 20}})),
        ("-", "", json!({})), ("Texto", "text", json!({"text": inspector::initial("text")})), ("Botão", "button", json!({"button": inspector::initial("button")})), ("Joystick", "joystick", json!({"joystick": inspector::initial("joystick")})), ("Barra", "bar", json!({"bar": inspector::initial("bar")})),
        ("-", "", json!({})), (texts::add::SPRITE_ANIMADO.get(), "sprite2d", json!({"sprite": {"image": "images/character.png", "columns": 4, "rows": 2, "pixel_art": true, "animations": [{"name": "andar", "from": 0, "to": 3}, {"name": "pular", "from": 4, "to": 7}]},
            "collider": {"shape": "capsule", "size": [0.5, 0.9, 0.5], "friction": 0.0}, "rigidbody": {"kind": "dynamic", "lock_2d": true, "lock_rotation": true}})),
        (texts::add::TERRENO.get(), "terrain", json!({"terrain": {"heightmap": HEIGHTMAP, "size": [100, 12, 100], "layers": (["grass", "stone", "snow", "sand"].map(|n| json!({"texture": format!("{}/{n}.png", forja_core::material_lib::TEXTURES)})))}})),
        (texts::add::MAPA_BLOCOS.get(), "tilemap", json!({"tilemap": {"image": "images/tilemap.png", "columns": 4, "rows": 2, "solid_tiles": "0123", "map": ["............", "........22..", "...33.......", "000000000000", "111111111111"]}})),
        ("-", "", json!({})), ("Vazio", "object", json!({})),
    ]
}
/// Lista de modelos prontos dentro de um menu. Devolve o escolhido.
fn choose(ui: &mut egui::Ui) -> Option<(&'static str, Value)> {
    let mut r = None;
    for (n, id, c) in presets() { if n == "-" { ui.separator(); } else if ui.button(n).clicked() { r = Some((id, c)); } }
    r
}
/// A ready object of the Add menu, by its id (selftest.rs).
pub fn add_preset(ed: &mut Ed, id: &str) { if let Some((_, base, c)) = presets().into_iter().find(|p| p.1 == id) { add(ed, base, c, None); } }
/// Relevo do terreno pronto (imagem do Codex, 16 bits, assets/terrain/ORIGIN.md).
const HEIGHTMAP: &str = "images/terrain/heightmap.png";
/// Poe no projeto um arquivo que acompanha um modelo pronto. Reaproveita o que ja existe: o nome novo ou, em
/// projeto antigo, o nome em portugues de antes de 18/12/2026 (uma checagem a mais, so quando o novo nao existe;
/// o campo passa a apontar para ele). Senao grava o novo.
fn put_starter(root: &std::path::Path, slot: Option<&mut Value>, new: &str, old: &str, bytes: &[u8]) {
    let Some(slot) = slot.filter(|s| **s == json!(new)) else { return };
    if root.join(new).exists() { return; }
    if old != new && root.join(old).is_file() { *slot = json!(old); return; }
    let to = root.join(new);
    if let Some(d) = to.parent() && std::fs::create_dir_all(d).is_ok() { let _ = std::fs::write(to, bytes); }
}
/// Imagens que acompanham os modelos 2D e o terreno. So entram no projeto se ainda nao houver uma igual.
fn starter(root: &std::path::Path, comps: &mut Value) {
    use forja_core::material_lib::{OLD_TEXTURES, TEXTURES, library_texture};
    if let Some(t) = comps.get_mut("terrain") {
        put_starter(root, t.get_mut("heightmap"), HEIGHTMAP, "images/terreno/relevo.png", include_bytes!("../../assets/terrain/heightmap.png"));
        // As texturas sao as da biblioteca de materiais, no mesmo lugar em que um material as copiaria.
        for l in t.get_mut("layers").and_then(Value::as_array_mut).into_iter().flatten() {
            let Some(name) = l["texture"].as_str().and_then(|p| p.strip_prefix(&format!("{TEXTURES}/"))).and_then(|n| n.strip_suffix(".png")).map(String::from) else { continue };
            let Some(b) = library_texture(&name) else { continue };
            put_starter(root, l.get_mut("texture"), &format!("{TEXTURES}/{name}.png"), &format!("{OLD_TEXTURES}/{name}.png"), b);
        }
    }
    let art: [(&str, &str, &str, &[u8]); 2] = [
        ("tilemap", "images/tilemap.png", "images/blocos.png", include_bytes!("../../assets/2d/tilemap.png")),
        ("sprite", "images/character.png", "images/boneco.png", include_bytes!("../../assets/2d/character.png")),
    ];
    for (c, new, old, b) in art {
        if let Some(x) = comps.get_mut(c) { put_starter(root, x.get_mut("image"), new, old, b); }
    }
}
fn add(ed: &mut Ed, base: &str, mut comps: Value, parent: Option<String>) {
    let Some(d) = &ed.doc else { return };
    // Model to shape: its text and its .glb are born with the object (panels/sculpt.rs).
    if base == "model" {
        match super::sculpt::create(&d.root, base) { Ok(glb) => comps["model"]["path"] = json!(glb), Err(e) => { ed.say(Level::Error, e); return } }
        if let Some(d) = &mut ed.doc { d.adopt(); }
    }
    let Some(d) = &ed.doc else { return };
    starter(&d.root, &mut comps);
    let id = d.free_id(base);
    let mut v = json!({"id": id, "components": comps});
    if base == "sun" { v["rotation"] = json!([-50, 35, 0]); v["position"] = json!([0, 6, 0]); } else if base == "tilemap" { v["position"] = json!([-6, 3, 0]); } else if base == "terrain" { v["position"] = json!([0, -1, 0]); } else if parent.is_none() && base != "model" { v["position"] = json!([0, 0.5, 0]); }
    if let Some(p) = parent { ed.tree.closed.remove(&p); v["parent"] = json!(p); }
    let o: GameObject = serde_json::from_value(v).expect("modelo pronto valido");
    ed.edit(|s| s.objects.push(o));
    ed.commit(true);
    ed.selected = Some(id);
    ed.tree.reveal = true;
    warn_nested(ed);
}
/// O objeto e todos os que estao dentro dele, em qualquer nivel.
pub fn family(ed: &Ed, id: &str) -> Vec<String> {
    let mut v = vec![id.to_string()];
    let objs = &ed.doc.as_ref().unwrap().scene.objects;
    let mut i = 0;
    while i < v.len() { let p = v[i].clone(); v.extend(objs.iter().filter(|o| o.parent.as_ref() == Some(&p)).map(|o| o.id.clone())); i += 1; }
    v
}
pub fn delete(ed: &mut Ed) {
    if read_only(ed) { return; }
    if let Some(id) = ed.selected.take() { let f = family(ed, &id); ed.edit(|s| s.objects.retain(|o| !f.contains(&o.id))); ed.commit(true); }
}
/// Objeto criado pelo jogo nao esta na cena: avisa em vez de fingir que mudou.
fn read_only(ed: &mut Ed) -> bool { let b = ed.born().is_some(); if b { ed.say(Level::Info, texts::ao_vivo::CRIADO_AVISO); } b }
pub fn duplicate(ed: &mut Ed) {
    if read_only(ed) { return; }
    let Some(id) = ed.selected.clone() else { return };
    let fam = family(ed, &id);
    let mut names = std::collections::HashMap::new();
    let mut first = None;
    for f in fam {
        let d = ed.doc.as_ref().unwrap();
        let Some(mut o) = d.scene.objects.iter().find(|o| o.id == f).cloned() else { continue };
        let n = d.free_id(&format!("{}_2", o.id));
        names.insert(o.id.clone(), n.clone());
        if first.is_none() { o.position[0] += 1.0; first = Some(n.clone()); }
        o.parent = o.parent.map(|p| names.get(&p).cloned().unwrap_or(p));
        o.id = n;
        ed.edit(|s| s.objects.push(o));
    }
    // A copia usa as proprias rodas e os proprios filhos, nao os do original.
    ed.edit(|s| for o in s.objects.iter_mut().filter(|o| names.values().any(|n| *n == o.id)) { rename::refs(o, &mut |r| if let Some(n) = names.get(r) { *r = n.clone(); }); });
    ed.commit(true);
    ed.selected = first;
    ed.tree.reveal = true;
}

/// Posicao do objeto no mundo, somando todos os pais.
fn world(s: &Scene, id: &str) -> GlobalTransform {
    let (mut g, mut cur, mut left) = (GlobalTransform::IDENTITY, Some(id), s.objects.len());
    while let Some(o) = cur.and_then(|c| s.objects.iter().find(|o| o.id == c)) {
        let [x, y, z] = o.rotation.map(f32::to_radians);
        g = Transform { translation: o.position.into(), rotation: Quat::from_euler(EulerRot::YXZ, y, x, z), scale: o.scale.into() } * g;
        if left == 0 { break; }
        left -= 1;
        cur = o.parent.as_deref();
    }
    g
}
/// Muda o lugar na arvore sem o objeto sair do lugar na cena. Devolve false quando nao pode.
pub fn place(s: &mut Scene, id: &str, to: &Drop) -> bool {
    let find = |s: &Scene, id: &str| s.objects.iter().position(|o| o.id == id);
    let parent = match to {
        Drop::Root => None,
        Drop::Inside(t) => Some(t.clone()),
        Drop::Before(t) | Drop::After(t) => { if t == id { return false; } match find(s, t) { Some(i) => s.objects[i].parent.clone(), None => return false } }
    };
    // Nao pode entrar nele mesmo nem em quem esta dentro dele.
    let (mut up, mut left) = (parent.as_deref(), s.objects.len());
    while let Some(p) = up {
        if p == id || left == 0 { return false; }
        left -= 1;
        match s.objects.iter().find(|o| o.id == p) { Some(o) => up = o.parent.as_deref(), None => return false }
    }
    let Some(i) = find(s, id) else { return false };
    if s.objects[i].parent != parent {
        let base = parent.as_deref().map(|p| world(s, p)).unwrap_or_default();
        let t = world(s, id).reparented_to(&base);
        let o = &mut s.objects[i];
        if t.is_finite() {
            let r = |v: f32, k: f32| (v * k).round() / k + 0.0;
            let (y, x, z) = t.rotation.to_euler(EulerRot::YXZ);
            o.position = t.translation.to_array().map(|v| r(v, 1e4));
            o.rotation = [x, y, z].map(|a| r(a.to_degrees(), 100.0));
            o.scale = t.scale.to_array().map(|v| r(v, 1e4));
        }
        o.parent = parent;
    }
    let o = s.objects.remove(i);
    let at = match to { Drop::Before(t) => find(s, t).unwrap(), Drop::After(t) => find(s, t).unwrap() + 1, _ => s.objects.len() };
    s.objects.insert(at, o);
    true
}
fn warn_nested(ed: &mut Ed) {
    let Some(id) = &ed.selected else { return };
    let bad = ed.doc.as_ref().is_some_and(|d| d.issues.iter().any(|i| i.code == "nested_body" && &i.object == id));
    if bad { ed.say(Level::Warn, format!("\"{id}\" cai e colide, mas está dentro de outro objeto. Tire-o do grupo na Hierarquia.")); }
}

/// Renomeia o objeto e procura quem ainda usa o nome antigo.
pub fn rename_object(ed: &mut Ed, old: &str, new: &str) -> Result<(), String> {
    let new = new.trim();
    if new == old { return Ok(()); }
    let Some(d) = &ed.doc else { return Ok(()) };
    let mut next = d.scene.clone();
    rename::object(&mut next, old, new)?;
    let scripts: Vec<String> = d.files.iter().filter(|f| f.ends_with(".rhai") && std::fs::read_to_string(d.root.join(f)).is_ok_and(|t| !rename::uses(&t, old).is_empty())).cloned().collect();
    let params: Vec<String> = next.objects.iter_mut().filter_map(|o| (rename::params(o, old, None) > 0).then(|| o.id.clone())).collect();
    let scenes = if scripts.is_empty() { vec![] } else { d.scenes.iter().filter(|s| **s != d.name && ops::load_scene(&d.root, s).is_ok_and(|s| s.objects.iter().any(|o| o.id == old))).cloned().collect() };
    ed.commit(true);
    ed.edit(|s| *s = next);
    ed.commit(true);
    if ed.selected.as_deref() == Some(old) { ed.selected = Some(new.into()); }
    if ed.tree.closed.remove(old) { ed.tree.closed.insert(new.into()); }
    ed.tree.reveal = true;
    let mut m = format!("\"{old}\" agora se chama \"{new}\".");
    if !scripts.is_empty() { m += &format!(" Usado em: {}.", scripts.join(", ")); }
    ed.say(if scripts.is_empty() { Level::Info } else { Level::Warn }, m);
    ed.tree.renamed = (!scripts.is_empty() || !params.is_empty()).then(|| Renamed { old: old.into(), new: new.into(), scripts, params, scenes });
    Ok(())
}
/// Troca o nome antigo nos scripts e parametros encontrados, num passo so de desfazer.
pub fn update_scripts(ed: &mut Ed) {
    let (Some(r), Some(d)) = (ed.tree.renamed.take(), &ed.doc) else { return };
    let files: Vec<Edit> = r.scripts.iter().filter_map(|p| { let now = std::fs::read_to_string(d.root.join(p)).ok()?; Some(Edit { path: p.clone(), text: rename::replace(&now, &r.old, &r.new), now }) }).collect();
    let n = ed.edit_files(files, |s| for o in &mut s.objects { rename::params(o, &r.old, Some(&r.new)); });
    if n == r.scripts.len() { ed.say(Level::Ok, format!("\"{}\" trocado por \"{}\" em {}.", r.old, r.new, [r.scripts, r.params].concat().join(", "))); }
}

fn icon(c: &Components) -> &'static str {
    let names = c.names();
    inspector::glyph(["camera", "light", "vehicle", "text", "button", "joystick", "bar", "particles", "tilemap", "sprite", "mesh", "model", "script", "audio"].into_iter().find(|k| names.iter().any(|n| n == k)).unwrap_or(""))
}

/// Uma linha visivel: indice do objeto, nivel e, quando tem filhos, se esta aberto.
type Row = (usize, usize, Option<bool>);
fn rows(objs: &[&GameObject], closed: &HashSet<String>, search: &str) -> Vec<Row> {
    if !search.is_empty() { return objs.iter().enumerate().filter(|(_, o)| found(&o.id, search).is_some()).map(|(i, _)| (i, 0, None)).collect(); }
    struct Walk<'a> { objs: &'a [&'a GameObject], kids: HashMap<Option<&'a str>, Vec<usize>>, closed: &'a HashSet<String>, seen: Vec<bool>, out: Vec<Row> }
    impl Walk<'_> {
        fn go(&mut self, i: usize, deep: usize, show: bool) {
            if std::mem::replace(&mut self.seen[i], true) { return; }
            let id = self.objs[i].id.as_str();
            let (sub, open) = (self.kids.remove(&Some(id)), !self.closed.contains(id));
            if show { self.out.push((i, deep, sub.as_ref().map(|_| open))); }
            for k in sub.into_iter().flatten() { self.go(k, deep + 1, show && open); }
        }
    }
    let ids: HashSet<&str> = objs.iter().map(|o| o.id.as_str()).collect();
    let mut w = Walk { objs, kids: HashMap::new(), closed, seen: vec![false; objs.len()], out: vec![] };
    // Quem aponta para um pai que nao existe aparece na raiz, para dar para consertar.
    for (i, o) in objs.iter().enumerate() { w.kids.entry(o.parent.as_deref().filter(|p| ids.contains(p))).or_default().push(i); }
    for i in w.kids.remove(&None).unwrap_or_default() { w.go(i, 0, true); }
    // Objetos presos num circulo de pais tambem precisam aparecer.
    for i in 0..objs.len() { w.go(i, 0, true); }
    w.out
}
/// Trecho do nome que bate com a busca, sem diferenciar maiusculas.
fn found(name: &str, q: &str) -> Option<std::ops::Range<usize>> {
    let q: Vec<char> = q.to_lowercase().chars().collect();
    let c: Vec<(usize, char)> = name.char_indices().collect();
    (0..c.len()).find(|&i| q.iter().enumerate().all(|(k, x)| c.get(i + k).is_some_and(|y| y.1.to_lowercase().eq(std::iter::once(*x)))))
        .map(|i| c[i].0..c.get(i + q.len()).map_or(name.len(), |x| x.0))
}

enum Do { Rename(String), Duplicate, Delete, Template(bool), NewTemplate(String), Unlink(String), OpenMold(String), PlaceMold(String, Option<String>), Copy(String), Inside(String, &'static str, Value), Move(String, Drop), Toggle(String), Keep, Restart(String) }

/// Teclas da arvore: F2 ou Enter renomeia, setas andam, Command+F busca.
fn keys(ui: &egui::Ui, ed: &mut Ed, rows: &[Row], find: egui::Id) {
    if ed.tab == Tab::Code || ui.ctx().egui_wants_keyboard_input() { return; }
    let hit = |m: Modifiers, k: Key| ui.input_mut(|i| i.consume_key(m, k));
    if ed.tree.focus && hit(Modifiers::COMMAND, Key::F) { ui.memory_mut(|m| m.request_focus(find)); return; }
    // Parte de copia de molde: o nome vem do molde (o inspetor explica).
    let part = ed.selected.as_ref().is_some_and(|id| ed.doc.as_ref().is_some_and(|d| super::prefab::is_part(&d.scene, id)));
    if let Some(id) = ed.selected.clone() && ed.born().is_none() && !part && (hit(Modifiers::NONE, Key::F2) || ed.tree.focus && hit(Modifiers::NONE, Key::Enter)) {
        ed.tree.editing = Some((id.clone(), id, false));
        ed.tree.reveal = true;
        return;
    }
    if !ed.tree.focus || rows.is_empty() { return; }
    let objs = seen(ed);
    let at = ed.selected.as_ref().and_then(|s| rows.iter().position(|r| &objs[r.0].id == s));
    let next = if hit(Modifiers::NONE, Key::ArrowDown) { Some(at.map_or(0, |i| (i + 1).min(rows.len() - 1))) } else if hit(Modifiers::NONE, Key::ArrowUp) { Some(at.map_or(0, |i| i.saturating_sub(1))) } else { None };
    if let Some(n) = next { let id = objs[rows[n].0].id.clone(); select(ed, Some(id)); ed.tree.reveal = true; return; }
    if let Some((i, _, Some(open))) = at.map(|i| rows[i]) {
        let id = objs[i].id.clone();
        if open && hit(Modifiers::NONE, Key::ArrowLeft) { ed.tree.closed.insert(id); } else if !open && hit(Modifiers::NONE, Key::ArrowRight) { ed.tree.closed.remove(&id); }
    }
}
/// Um molde so aparece na cena enquanto esta selecionado, entao a cena e remontada.
fn select(ed: &mut Ed, id: Option<String>) {
    let molde = |e: &Ed| e.object().is_some_and(|o| !o.active);
    let was = molde(ed);
    ed.selected = id;
    if ed.mode == Mode::Edit && (was || molde(ed)) { ed.acts.push(Act::Show); }
}

/// O que a lista mostra. Com o jogo rodando entram os objetos que ele criou e saem os que destruiu.
fn seen(ed: &Ed) -> Vec<&GameObject> { ed.doc.iter().flat_map(|d| &d.scene.objects).filter(|o| !ed.live.gone.contains(&o.id)).chain(&ed.live.born).collect() }

pub fn tree(ui: &mut egui::Ui, ed: &mut Ed) {
    if ed.doc.is_none() { return; }
    let area = ui.max_rect();
    if ui.input(|i| i.pointer.any_pressed()) { ed.tree.focus = ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| area.contains(p)); }
    let (mut new, mut mold) = (None, None);
    ui.horizontal(|ui| {
        ui.set_height(size::PANEL_HEADER);
        section(ui, if ed.doc.as_ref().is_some_and(|d| d.mold().is_some()) { texts::hier::SECAO_MOLDE.get() } else { texts::hier::SECAO_OBJETOS.get() });
        if let Some(d) = &ed.doc { ui.label(RichText::new(d.scene.objects.len().to_string()).size(text::CAPTION).color(color::TEXT_DISABLED)); }
        let root = ed.doc.as_ref().map(|d| d.root.clone()).unwrap_or_default();
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| { inspector::quiet(ui); ui.menu_button(RichText::new(ph::PLUS).family(icons_family()).size(size::ICON + 1.0).color(color::ICON), |ui| {
            new = choose(ui);
            ui.separator();
            mold = super::prefab::pick_menu(ui, &root);
        }).response.on_hover_text(texts::hier::ADD_DICA) });
    });
    if let Some((id, c)) = new { add(ed, id, c, None); }
    if let Some(n) = mold { super::prefab::place(ed, &n, [0.0; 3], None); }

    let mut act = None;
    let find = ui.id().with("buscar");
    let dragging = egui::DragAndDrop::payload::<String>(ui.ctx());
    // Mesma altura nos dois casos: se a lista andasse ao comecar o arraste, o objeto cairia na linha errada.
    let field = egui::vec2(ui.available_width(), size::CONTROL_MD);
    if let Some(id) = &dragging {
        // Durante o arraste a busca vira o lugar de soltar na raiz.
        let (rect, r) = ui.allocate_exact_size(field, egui::Sense::hover());
        let on = r.contains_pointer();
        ui.painter().rect(rect, 6, if on { color::ACCENT.gamma_multiply(0.35) } else { color::BG_INPUT }, egui::Stroke::new(1.0, if on { color::ACCENT } else { color::BORDER_DEFAULT }), egui::StrokeKind::Inside);
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "Solte aqui para tirar do grupo", FontId::proportional(text::SMALL), color::TEXT_SECONDARY);
        if r.dnd_release_payload::<String>().is_some() { act = Some(Do::Move(id.to_string(), Drop::Root)); }
    } else {
        let r = crate::ds::fields::search(ui, &mut ed.search, texts::hier::BUSCAR.get(), find);
        if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Escape)) { ed.search.clear(); ed.tree.reveal = true; }
    }

    let q = ed.search.trim().to_string();
    if ed.tree.reveal && q.is_empty() && let (Some(id), Some(d)) = (&ed.selected, &ed.doc) {
        // Abre os grupos que escondem o objeto selecionado.
        let (mut up, mut left) = (Some(id.as_str()), d.scene.objects.len());
        while let Some(o) = up.and_then(|p| d.scene.objects.iter().find(|o| o.id == p)) && left > 0 { left -= 1; up = o.parent.as_deref(); if let Some(p) = up { ed.tree.closed.remove(p); } }
    }
    let list = rows(&seen(ed), &ed.tree.closed, &q);
    keys(ui, ed, &list, find);
    let mut pick = None;
    let mut name_error = None;
    let mut editing = ed.tree.editing.take();
    let reveal = std::mem::take(&mut ed.tree.reveal);
    let d = ed.doc.as_ref().unwrap();
    let objs = seen(ed);
    // Copias de moldes (U1): sem nenhuma na cena, nada a procurar.
    let molds = super::prefab::any(&d.scene);
    let card = if ed.tree.renamed.is_some() { 150.0 } else { 0.0 };
    // A lista usa a altura toda: os scripts ficam so em Arquivos (UI_AUDIT item 4, ok da Lara).
    ui.add_space(4.0);
    let h = (ui.available_height() - card).max(80.0);
    if list.is_empty() && !q.is_empty() { ui.add_space(8.0); ui.label(RichText::new(texts::preencher(texts::hier::SEM_RESULTADO, &[("busca", &q)])).size(text::SMALL).color(color::TEXT_MUTED)); }
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical().id_salt("objetos").max_height(h).auto_shrink([false, true]).show_rows(ui, size::ROW, list.len(), |ui, range| {
            let top = ui.max_rect().top();
            if reveal && let Some(n) = ed.selected.as_ref().and_then(|s| list.iter().position(|r| &objs[r.0].id == s)) {
                let y = top + (n as f32 - range.start as f32) * size::ROW;
                ui.scroll_to_rect(egui::Rect::from_min_size(egui::pos2(ui.min_rect().left(), y), egui::vec2(1.0, size::ROW)), None);
            }
            if dragging.is_some() && let Some(p) = ui.input(|i| i.pointer.hover_pos()) {
                // Perto da borda a lista rola sozinha.
                let c = ui.clip_rect();
                if c.x_range().contains(p.x) { if p.y < c.top() + 20.0 { ui.scroll_with_delta(egui::vec2(0.0, 8.0)); } else if p.y > c.bottom() - 20.0 { ui.scroll_with_delta(egui::vec2(0.0, -8.0)); } }
                ui.ctx().request_repaint();
            }
            for &(i, deep, sub) in &list[range] {
                let o = objs[i];
                let born = i >= objs.len() - ed.live.born.len();
                let edit = !born;
                let sel = ed.selected.as_ref() == Some(&o.id);
                let (_, rect) = ui.allocate_space(egui::vec2(ui.available_width(), size::ROW));
                let r = ui.interact(rect, ui.id().with(("linha", &o.id)), if edit { egui::Sense::click_and_drag() } else { egui::Sense::click() });
                let p = ui.painter_at(rect);
                // Linha "flutuante": fundo arredondado com 1 px de folga; guias finas mostram quem esta dentro de quem.
                let fill = if sel { color::BG_SELECTED } else if r.hovered() { color::BG_HOVER } else { Color32::TRANSPARENT };
                p.rect_filled(rect.shrink2(egui::vec2(0.0, 1.0)), radius::SM, fill);
                for k in 0..deep { let gx = rect.left() + 4.0 + k as f32 * 14.0 + 7.0; p.vline(gx, rect.y_range(), egui::Stroke::new(1.0, if sel { color::ON_SELECTED.gamma_multiply(0.35) } else { color::BORDER_SUBTLE })); }
                if let Some(t) = d.flash.get(&o.id) { p.rect_filled(rect, 5, color::AI.gamma_multiply(0.4 * (1.0 - t.elapsed().as_secs_f32() / 2.5).max(0.0))); }
                let x = rect.left() + 4.0 + deep as f32 * 14.0;
                let y = rect.center().y;
                if let Some(open) = sub {
                    let a = egui::Rect::from_min_size(egui::pos2(x, rect.top()), egui::vec2(14.0, size::ROW));
                    let b = ui.interact(a, ui.id().with(("abrir", &o.id)), egui::Sense::click());
                    p.text(a.center(), egui::Align2::CENTER_CENTER, if open { ph::CARET_DOWN } else { ph::CARET_RIGHT }, FontId::new(10.0, icons_family()), if b.hovered() || sel { color::ON_SELECTED } else { color::TEXT_MUTED });
                    if b.clicked() { act = Some(Do::Toggle(o.id.clone())); }
                }
                use super::prefab::Mark;
                let pm = if molds && !born { super::prefab::mark(d, o) } else { Mark::None };
                // Copia: o icone do molde em ACCENT_TEXT; arquivo sumido: corrente quebrada em WARNING (§1.4).
                let (glyph, ink) = match pm {
                    Mark::Copy => (ph::CUBE, color::ACCENT_TEXT),
                    Mark::Broken => (ph::LINK_BREAK, color::WARNING),
                    _ => (icon(&o.components), if o.active { color::ICON } else { color::TEXT_DISABLED }),
                };
                p.text(egui::pos2(x + 22.0, y), egui::Align2::CENTER_CENTER, glyph, FontId::new(size::ICON, icons_family()), if sel { color::ON_SELECTED } else { ink });
                let at = egui::pos2(x + 33.0, y);
                if let Some((id, t, started)) = &mut editing && *id == o.id {
                    let field = egui::Rect::from_min_max(egui::pos2(at.x - 4.0, rect.top() + 1.0), rect.right_bottom() - egui::vec2(2.0, 1.0));
                    let bad = (t.trim() != id).then(|| rename::check_name(t.trim()).err().or_else(|| objs.iter().any(|o| o.id == t.trim()).then(|| format!("Já existe um objeto chamado \"{}\". Escolha outro nome.", t.trim())))).flatten();
                    let e = ui.put(field, egui::TextEdit::singleline(t).text_color(if bad.is_some() { RED } else { TEXT }).margin(egui::Margin::symmetric(4, 2)));
                    if !*started { e.request_focus(); *started = true; }
                    if let Some(b) = &bad { e.show_tooltip_text(b); }
                    if e.lost_focus() {
                        if ui.input(|i| i.key_pressed(Key::Escape)) { act = Some(Do::Rename(id.clone())); }
                        else if let Some(b) = bad { if ui.input(|i| i.key_pressed(Key::Enter)) { e.request_focus(); } else { name_error = Some(b); act = Some(Do::Rename(id.clone())); } }
                        else { act = Some(Do::Rename(t.trim().to_string())); }
                    }
                    continue;
                }
                let base = if sel { color::ON_SELECTED } else if o.active { TEXT } else { color::TEXT_MUTED };
                let mut job = LayoutJob::default();
                let font = |c| egui::TextFormat { italics: born, ..egui::TextFormat::simple(FontId::proportional(text::BODY), c) };
                let mark = if born { texts::ao_vivo::CRIADO_PELO_JOGO.get() } else if o.active { "" } else { "molde" };
                // Parte de copia ("bau/tampa"): a arvore ja mostra o pai, entao aparece so "tampa". O id continua inteiro.
                let shown = if molds && !born && o.id.contains('/') { o.id.rsplit('/').next().unwrap_or(&o.id) } else { o.id.as_str() };
                let f = found(shown, &q).filter(|_| !q.is_empty()).unwrap_or(0..0);
                for (t, c) in [(&shown[..f.start], base), (&shown[f.clone()], if sel { color::ON_SELECTED } else { color::ACCENT_TEXT }), (&shown[f.end..], base)] { if !t.is_empty() { job.append(t, 0.0, font(c)); } }
                let tag = if born { 100.0 } else if o.active { 0.0 } else { 46.0 };
                job.wrap = egui::text::TextWrapping::truncate_at_width((rect.right() - at.x - 6.0 - tag).max(20.0));
                let g = ui.ctx().fonts_mut(|f| f.layout_job(job));
                let gw = g.size().x;
                p.galley(egui::pos2(at.x, y - g.size().y / 2.0), g, base);
                if pm == Mark::Added { p.text(egui::pos2(at.x + gw + 6.0, y), egui::Align2::LEFT_CENTER, ph::PLUS, FontId::new(10.0, icons_family()), if sel { color::ON_SELECTED } else { color::ACCENT_TEXT }); }
                let r = match pm { Mark::Added => r.on_hover_text(texts::hier::SO_NESTA_COPIA), Mark::Broken => r.on_hover_text(texts::hier::MOLDE_SUMIU), _ => r };
                // Copia com o mouse em cima: seta "Abrir molde" no fim da linha (§1.4).
                if pm == Mark::Copy && dragging.is_none() && r.hovered() && let Some(n) = &o.prefab {
                    let a = egui::Rect::from_center_size(egui::pos2(rect.right() - 12.0, y), egui::vec2(20.0, size::ROW - 4.0));
                    let b = ui.interact(a, ui.id().with(("abrir-molde", &o.id)), egui::Sense::click()).on_hover_text(texts::hier::MENU_ABRIR_MOLDE);
                    if b.hovered() { p.rect_filled(a, radius::SM, if sel { color::ON_SELECTED.gamma_multiply(0.2) } else { color::BG_HOVER }); }
                    p.text(a.center(), egui::Align2::CENTER_CENTER, ph::CARET_RIGHT, FontId::new(size::ICON, icons_family()), if sel { color::ON_SELECTED } else { color::ICON });
                    if b.clicked() { act = Some(Do::OpenMold(n.clone())); }
                }
                // Arquivo de molde arrastado de Arquivos: solto na linha, a copia nasce dentro dela.
                // (So com um molde no arrasto: soltar tira o que estiver sendo arrastado, de qualquer tipo.)
                let mold_drag = egui::DragAndDrop::has_payload_of_type::<super::prefab::MoldDrag>(ui.ctx());
                if edit && mold_drag && r.dnd_hover_payload::<super::prefab::MoldDrag>().is_some() { p.rect_stroke(rect, 5, egui::Stroke::new(2.0, color::ACCENT), egui::StrokeKind::Inside); }
                if edit && mold_drag && let Some(m) = r.dnd_release_payload::<super::prefab::MoldDrag>() { act = Some(Do::PlaceMold(m.0.clone(), Some(o.id.clone()))); }
                if !mark.is_empty() { p.text(rect.right_center() - egui::vec2(8.0, 0.0), egui::Align2::RIGHT_CENTER, mark, FontId::proportional(text::CAPTION), if sel { color::ON_SELECTED.gamma_multiply(0.8) } else { color::TEXT_MUTED }); }

                if r.clicked() || r.secondary_clicked() { pick = Some(o.id.clone()); }
                let part = molds && !born && super::prefab::is_part(&d.scene, &o.id);
                if r.double_clicked() && edit && !part { editing = Some((o.id.clone(), o.id.clone(), false)); }
                if q.is_empty() && edit { r.dnd_set_drag_payload(o.id.clone()); }
                if edit && let Some(from) = &dragging && **from != o.id && let Some(m) = ui.input(|i| i.pointer.hover_pos()) && r.contains_pointer() {
                    let k = (m.y - rect.top()) / rect.height();
                    let to = if k < 0.25 { Drop::Before(o.id.clone()) } else if k > 0.75 { Drop::After(o.id.clone()) } else { Drop::Inside(o.id.clone()) };
                    let line = egui::Stroke::new(2.0, color::ACCENT);
                    match &to {
                        Drop::Before(_) => { p.hline(x..=rect.right(), rect.top() + 1.0, line); }
                        Drop::After(_) => { p.hline(x..=rect.right(), rect.bottom() - 1.0, line); }
                        _ => { p.rect_stroke(rect, 5, line, egui::StrokeKind::Inside); }
                    }
                    if r.dnd_release_payload::<String>().is_some() { act = Some(Do::Move(from.to_string(), to)); }
                }
                r.context_menu(|ui| {
                    ui.set_min_width(190.0);
                    let item = |ui: &mut egui::Ui, t: &str, k: &str| ui.add_enabled(edit, egui::Button::new(t).shortcut_text(k)).clicked();
                    if ui.add_enabled(edit && !part, egui::Button::new("Renomear").shortcut_text("F2")).clicked() { editing = Some((o.id.clone(), o.id.clone(), false)); }
                    if item(ui, "Duplicar", "⌘D") { act = Some(Do::Duplicate); }
                    ui.add_enabled_ui(edit, |ui| ui.menu_button("Adicionar dentro", |ui| if let Some((b, c)) = choose(ui) { act = Some(Do::Inside(o.id.clone(), b, c)); }));
                    // Molde em arquivo (U1): objeto comum vira copia; a raiz de uma copia pode se desligar.
                    if let Some(n) = &o.prefab {
                        if item(ui, texts::hier::MENU_ABRIR_MOLDE.get(), "") { act = Some(Do::OpenMold(n.clone())); }
                        if item(ui, texts::hier::MENU_DESLIGAR_MOLDE.get(), "") { act = Some(Do::Unlink(o.id.clone())); }
                    }
                    else if forja_core::prefab::instance_of(&d.scene, &o.id).is_none() && o.active && item(ui, texts::hier::MENU_CRIAR_MOLDE.get(), "") { act = Some(Do::NewTemplate(o.id.clone())); }
                    if item(ui, if o.active { "Transformar em molde" } else { "Usar como objeto normal" }, "") { act = Some(Do::Template(!o.active)); }
                    if born { if ui.button(texts::ao_vivo::VER_MOLDE).clicked() { pick = o.id.split('#').next().map(Into::into); } }
                    else if ed.mode != Mode::Edit {
                        ui.separator();
                        if ui.button(texts::ao_vivo::GUARDAR_ESTADO).clicked() { act = Some(Do::Keep); }
                        if ui.button(texts::ao_vivo::REINICIAR_OBJETO).clicked() { act = Some(Do::Restart(o.id.clone())); }
                        ui.separator();
                    }
                    if ui.button("Copiar nome").clicked() { act = Some(Do::Copy(o.id.clone())); }
                    ui.separator();
                    if item(ui, "Excluir", "⌫") { act = Some(Do::Delete); }
                });
            }
        });
    });
    // Molde solto fora das linhas: copia na raiz.
    if act.is_none() && egui::DragAndDrop::has_payload_of_type::<super::prefab::MoldDrag>(ui.ctx()) && let Some(m) = ui.interact(area, ui.id().with("soltar-molde"), egui::Sense::hover()).dnd_release_payload::<super::prefab::MoldDrag>() { act = Some(Do::PlaceMold(m.0.clone(), None)); }
    if let Some(id) = &dragging { egui::Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), ui.id().with("arrastando"), egui::PopupAnchor::Pointer).gap(12.0).show(|ui| ui.label(id.as_str())); }
    ed.tree.editing = editing;
    renamed_card(ui, ed);
    if pick.is_some() { select(ed, pick); }
    if let Some(e) = name_error { ed.say(Level::Error, e); }
    match act {
        Some(Do::Rename(n)) => if let Some((id, ..)) = ed.tree.editing.take() && let Err(e) = rename_object(ed, &id, &n) { ed.say(Level::Error, e); },
        Some(Do::Duplicate) => duplicate(ed),
        Some(Do::Delete) => delete(ed),
        Some(Do::Template(on)) => if let Some(id) = ed.selected.clone() { ed.edit(|s| if let Some(o) = s.objects.iter_mut().find(|o| o.id == id) { o.active = on; }); ed.commit(true); },
        Some(Do::Restart(id)) => ed.acts.push(Act::Restart(id)),
        Some(Do::NewTemplate(id)) => super::prefab::create(ed, &id),
        Some(Do::Unlink(id)) => super::prefab::unlink(ed, &id),
        Some(Do::OpenMold(n)) => ed.open_mold(&n),
        Some(Do::PlaceMold(n, parent)) => super::prefab::place(ed, &n, [0.0; 3], parent),
        Some(Do::Keep) => if let Some((id, [p, r, s])) = ed.live.pose.clone() {
            ed.edit(|x| if let Some(o) = x.objects.iter_mut().find(|o| o.id == id) { (o.position, o.rotation, o.scale) = (p, r, s); });
            ed.commit(true);
            ed.say(Level::Ok, format!("\"{id}\" vai começar onde está agora."));
        },
        Some(Do::Copy(n)) => ui.ctx().copy_text(n),
        Some(Do::Inside(p, b, c)) => add(ed, b, c, Some(p)),
        Some(Do::Toggle(n)) => if !ed.tree.closed.remove(&n) { ed.tree.closed.insert(n); },
        Some(Do::Move(id, to)) => {
            let mut s = ed.doc.as_ref().unwrap().scene.clone();
            if place(&mut s, &id, &to) {
                ed.commit(true);
                ed.edit(|x| *x = s);
                ed.commit(true);
                select(ed, Some(id));
                ed.tree.reveal = true;
                warn_nested(ed);
            }
        }
        None => {}
    }
}

/// Depois de renomear: quem ainda usa o nome antigo e o botao que conserta.
fn renamed_card(ui: &mut egui::Ui, ed: &mut Ed) {
    let Some(r) = &ed.tree.renamed else { return };
    let has = |id: &str| ed.doc.as_ref().is_some_and(|d| d.scene.objects.iter().any(|o| o.id == id));
    // Se a pessoa desfez o nome, o aviso perde o sentido.
    if has(&r.old) || !has(&r.new) { ed.tree.renamed = None; return; }
    let (mut go, mut close) = (false, false);
    egui::Frame::new().fill(CARD).stroke(egui::Stroke::new(1.0, color::WARNING)).corner_radius(8).inner_margin(8).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let mut who = r.scripts.clone();
        if !r.params.is_empty() { who.push(format!("parâmetros de {}", r.params.join(", "))); }
        ui.label(format!("\"{}\" agora se chama \"{}\".", r.old, r.new));
        ui.label(RichText::new(format!("O nome antigo ainda é usado em: {}.", who.join(", "))).small().color(DIM));
        if !r.scenes.is_empty() { ui.label(RichText::new(format!("Atenção: também há um \"{}\" na cena {}. Se ela usa estes scripts, renomeie lá também.", r.old, r.scenes.join(", "))).small().color(YELLOW)); }
        ui.horizontal(|ui| {
            go = ui.button("Atualizar nos scripts").clicked();
            close = ui.button("Agora não").clicked();
        });
    });
    if go { update_scripts(ed); } else if close { ed.tree.renamed = None; }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Vale para o menu e para o atalho: a lista rola ate a copia.
    #[test]
    fn duplicate_is_revealed() {
        let root = std::env::temp_dir().join(format!("forja-copia-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Copia", "com.teste.copia").unwrap();
        let mut ed = Ed { doc: Some(Doc::open(&root, None).unwrap()), selected: Some("ground".into()), ..Default::default() };
        duplicate(&mut ed);
        assert!(ed.tree.reveal && ed.selected.as_deref() == Some("ground_2"));
    }

    fn scene(v: Value) -> Scene {
        let mut s = Scene { settings: Default::default(), objects: vec![] };
        ops::upsert(&mut s, v.as_array().unwrap()).unwrap();
        s
    }
    fn order(s: &Scene) -> Vec<&str> { s.objects.iter().map(|o| o.id.as_str()).collect() }

    #[test]
    fn moving_keeps_the_place_in_the_world() {
        let mut s = scene(json!([{"id": "a", "position": [1, 2, 3], "rotation": [10, 90, 0], "scale": [2, 2, 2]}, {"id": "b", "parent": "a", "position": [1, 0, 0], "rotation": [0, 20, 5]}, {"id": "c", "position": [5, 0, 0]}]));
        let before = world(&s, "b");
        for to in [Drop::Root, Drop::Inside("c".into()), Drop::Before("a".into()), Drop::Inside("a".into())] {
            assert!(place(&mut s, "b", &to), "{to:?}");
            let now = world(&s, "b");
            assert!(before.translation().distance(now.translation()) < 1e-3 && before.rotation().angle_between(now.rotation()) < 2e-3 && before.scale().distance(now.scale()) < 1e-3, "{to:?}");
        }
        assert_eq!(s.objects.iter().find(|o| o.id == "b").unwrap().parent.as_deref(), Some("a"));
    }
    #[test]
    fn order_and_impossible_moves() {
        let mut s = scene(json!([{"id": "a"}, {"id": "b"}, {"id": "c"}, {"id": "d", "parent": "a"}]));
        assert!(place(&mut s, "c", &Drop::Before("a".into())));
        assert_eq!(order(&s), ["c", "a", "b", "d"]);
        assert!(place(&mut s, "c", &Drop::After("b".into())));
        assert_eq!(order(&s), ["a", "b", "c", "d"]);
        for to in [Drop::Inside("a".into()), Drop::Inside("d".into()), Drop::Before("d".into()), Drop::After("a".into()), Drop::Inside("nada".into())] { assert!(!place(&mut s, "a", &to), "{to:?}"); }
    }
    #[test]
    fn rows_show_every_object() {
        let s = scene(json!([{"id": "a"}, {"id": "b", "parent": "a"}, {"id": "orfao", "parent": "nada"}, {"id": "x", "parent": "y"}, {"id": "y", "parent": "x"}]));
        let ids = |c: &[&str], q: &str| rows(&s.objects.iter().collect::<Vec<_>>(), &c.iter().map(|s| s.to_string()).collect(), q).into_iter().map(|(i, d, _)| (s.objects[i].id.as_str(), d)).collect::<Vec<_>>();
        assert_eq!(ids(&[], ""), [("a", 0), ("b", 1), ("orfao", 0), ("x", 0), ("y", 1)]);
        assert_eq!(ids(&["a"], ""), [("a", 0), ("orfao", 0), ("x", 0), ("y", 1)]);
        assert_eq!(ids(&[], "ORF"), [("orfao", 0)]);
        assert_eq!(found("Ação do Pé", "PÉ"), Some(10..13));
    }
    #[test]
    fn rename_updates_scripts_and_undo_brings_back() {
        let root = std::env::temp_dir().join(format!("forja-hier-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "T", "com.teste.t").unwrap();
        let mut s = ops::load_scene(&root, "main").unwrap();
        ops::upsert(&mut s, &[json!({"id": "coin", "tags": ["coin"], "components": {"script": {"path": "scripts/a.rhai", "params": {"alvo": "coin"}}}})]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        let old = "fn on_start() { if has_tag(this.id, \"coin\") { create(\"coin\", 0, 0, 0); } }";
        ops::write(&root.join("scripts/a.rhai"), old).unwrap();
        let disk = || std::fs::read_to_string(root.join("scripts/a.rhai")).unwrap();
        let mut ed = Ed { recent: vec![], ..Default::default() };
        ed.doc = Some(Doc::open(&root, None).unwrap());
        ed.selected = Some("coin".into());
        assert!(rename_object(&mut ed, "coin", "camera").is_err() && rename_object(&mut ed, "coin", " ").is_err());
        rename_object(&mut ed, "coin", "moeda").unwrap();
        assert_eq!((ed.selected.as_deref(), disk().as_str()), (Some("moeda"), old), "os scripts so mudam quando a pessoa pede");
        update_scripts(&mut ed);
        let new = old.replace("create(\"coin\"", "create(\"moeda\"");
        assert_eq!(disk(), new);
        assert_eq!(ed.object().unwrap().components.script.as_ref().unwrap().params["alvo"], "moeda");
        ed.step(true);
        assert_eq!(disk(), old);
        assert_eq!(ed.object().unwrap().components.script.as_ref().unwrap().params["alvo"], "coin");
        ed.step(false);
        assert_eq!(disk(), new);
        // Alguem mexeu no script depois: desfazer nao apaga esse trabalho.
        ops::write(&root.join("scripts/a.rhai"), "// novo").unwrap();
        ed.step(true);
        assert_eq!(disk(), "// novo");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Mouse e teclado de mentira sobre a arvore de verdade, sem abrir janela.
    struct Robot { ctx: egui::Context, ed: Ed, t: f64, seen: Vec<egui::Shape> }
    impl Robot {
        fn frame(&mut self, events: Vec<egui::Event>) {
            self.t += 0.05;
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(240.0, 600.0))), time: Some(self.t), events, ..Default::default() };
            let ed = &mut self.ed;
            let mut out = self.ctx.run_ui(input, |ui| tree(ui, ed));
            out.textures_delta.clear();
            self.seen = out.shapes.into_iter().map(|s| s.shape).collect();
        }
        /// Clica no texto desenhado na tela, onde quer que o tema o ponha. Ele precisa estar inteiro dentro da janela.
        fn click_text(&mut self, text: &str) {
            fn find(s: &egui::Shape, text: &str) -> Option<egui::Rect> {
                match s {
                    egui::Shape::Text(t) if t.galley.text() == text => Some(t.visual_bounding_rect()),
                    egui::Shape::Vec(v) => v.iter().find_map(|s| find(s, text)),
                    _ => None,
                }
            }
            self.frame(vec![]);
            let r = self.seen.iter().find_map(|s| find(s, text)).unwrap_or_else(|| panic!("'{text}' nao apareceu"));
            assert!(r.min.y >= 0.0 && r.max.y <= 600.0, "'{text}' ficou fora da janela: {r:?}");
            let pos = r.center();
            for pressed in [None, Some(true), Some(false)] {
                let mut e = vec![egui::Event::PointerMoved(pos)];
                if let Some(pressed) = pressed { e.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE }); }
                self.frame(e);
            }
        }
        fn mouse(&mut self, y: f32, down: Option<bool>) {
            let pos = egui::pos2(90.0, y);
            let mut e = vec![egui::Event::PointerMoved(pos)];
            if let Some(pressed) = down { e.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE }); }
            self.frame(e);
        }
        fn click(&mut self, y: f32) { self.mouse(y, None); self.mouse(y, Some(true)); self.mouse(y, Some(false)); }
        fn key(&mut self, key: Key) { self.frame(vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]); self.frame(vec![]); }
        /// Altura da linha do objeto, achada clicando de cima para baixo.
        fn row(&mut self, id: &str) -> f32 {
            for y in (40..400).step_by(6) { self.t += 1.0; self.ed.selected = None; self.click(y as f32); if self.ed.selected.as_deref() == Some(id) { return y as f32 + 10.0; } }
            panic!("a linha de {id} nao apareceu");
        }
        fn parent(&self, id: &str) -> Option<String> { self.ed.doc.as_ref().unwrap().scene.objects.iter().find(|o| o.id == id).unwrap().parent.clone() }
        fn drag(&mut self, from: f32, to: f32) { self.t += 1.0; self.mouse(from, None); self.mouse(from, Some(true)); for k in 1..=6 { self.mouse(from + (to - from) * k as f32 / 6.0, None); } self.mouse(to, None); self.mouse(to, Some(false)); self.mouse(to, None); }
    }
    #[test]
    fn mouse_and_keyboard_on_the_real_panel() {
        let root = std::env::temp_dir().join(format!("forja-robo-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "T", "com.teste.t").unwrap();
        let mut ed = Ed { recent: vec![], ..Default::default() };
        ed.doc = Some(Doc::open(&root, None).unwrap());
        let mut r = Robot { ctx: crate::ds::photo::contexto(), ed, t: 0.0, seen: vec![] };
        r.frame(vec![]);
        // Um clique so seleciona: nada fica sendo arrastado.
        let y = r.row("sun");
        r.click(y);
        assert!(r.ed.selected.as_deref() == Some("sun") && !egui::DragAndDrop::has_any_payload(&r.ctx));
        // Arrasta o sol para dentro do chao e de volta para a raiz.
        let (sun, ground) = (r.row("sun"), r.row("ground"));
        r.drag(sun, ground);
        assert_eq!(r.parent("sun").as_deref(), Some("ground"));
        let (sun, top) = (r.row("sun"), r.row("camera") - 30.0);
        r.drag(sun, top);
        assert_eq!(r.parent("sun"), None);
        assert_eq!(ops::load_scene(&root, "main").unwrap().objects.last().unwrap().id, "sun", "o disco acompanha");
        // F2, texto novo, Enter.
        let y = r.row("ground");
        r.t += 1.0;
        r.click(y);
        r.key(Key::F2);
        r.frame(vec![egui::Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND }]);
        r.frame(vec![egui::Event::Text("chao".into())]);
        r.key(Key::Enter);
        assert_eq!(r.ed.selected.as_deref(), Some("chao"));
        // Nome repetido nao passa; Esc cancela.
        r.key(Key::Enter);
        r.frame(vec![egui::Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND }]);
        r.frame(vec![egui::Event::Text("camera".into())]);
        r.key(Key::Enter);
        assert!(r.ed.tree.editing.is_some() && r.ed.selected.as_deref() == Some("chao"));
        r.key(Key::Escape);
        assert!(r.ed.tree.editing.is_none());
        assert_eq!(r.ed.doc.as_ref().unwrap().scene.objects.iter().filter(|o| o.id == "camera").count(), 1);
        // O aviso aparece dentro do painel e o botao troca o nome no script.
        let script = root.join("scripts/a.rhai");
        ops::write(&script, "fn on_start() { emit(\"chao\", 1); }").unwrap();
        r.ed.doc = Some(Doc::open(&root, None).unwrap());
        rename_object(&mut r.ed, "chao", "piso").unwrap();
        r.frame(vec![]);
        r.t += 1.0;
        r.click_text("Atualizar nos scripts");
        assert_eq!(std::fs::read_to_string(&script).unwrap(), "fn on_start() { emit(\"piso\", 1); }");
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod starter_tests {
    use super::*;

    /// Novo projeto recebe os nomes em ingles; projeto de antes de 18/12/2026 reaproveita o arquivo com o nome antigo.
    #[test]
    fn modelos_prontos_reaproveitam_o_nome_antigo() {
        let dir = std::env::temp_dir().join(format!("forja-starter-{}", std::process::id()));
        let (novo, velho) = (dir.join("novo"), dir.join("velho"));
        let _ = std::fs::remove_dir_all(&dir);
        for d in [&novo, &velho] { std::fs::create_dir_all(d.join("images")).unwrap(); }
        std::fs::write(velho.join("images/blocos.png"), b"antigo").unwrap();
        let comps = |id: &str| presets().into_iter().find(|(_, i, _)| *i == id).unwrap().2;
        let mut a = comps("tilemap");
        starter(&novo, &mut a);
        assert_eq!(a["tilemap"]["image"], "images/tilemap.png");
        assert!(novo.join("images/tilemap.png").is_file());
        let mut b = comps("tilemap");
        starter(&velho, &mut b);
        assert_eq!(b["tilemap"]["image"], "images/blocos.png", "usa o arquivo que o projeto ja tem");
        assert!(!velho.join("images/tilemap.png").exists(), "nao copia de novo");
        let mut c = comps("sprite2d");
        starter(&velho, &mut c);
        assert_eq!(c["sprite"]["image"], "images/character.png");
        assert!(velho.join("images/character.png").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
