//! Inspetor gerado a partir do esquema dos componentes: um campo novo na engine aparece aqui sozinho.
use crate::{doc::*, ds::{fonts, icons::{self, icon}, tokens::text}, theme::*};
use bevy_egui::egui::{self, Color32, RichText, Ui};
use forja_core::GameObject;
use serde_json::{Map, Value, json};
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::to_value(schemars::schema_for!(forja_core::Components)).unwrap());

pub fn title(c: &str) -> &str {
    match c {
        "mesh" => "Forma 3D", "model" => "Modelo 3D", "sprite" => "Imagem 2D", "light" => "Luz", "camera" => "Câmera", "rigidbody" => "Corpo físico",
        "collider" => "Colisor", "script" => "Script", "audio" => "Som", "particles" => "Partículas", "text" => "Texto na tela", "button" => "Botão de toque",
        "joystick" => "Joystick", "bar" => "Barra", _ => c,
    }
}
fn label(f: &str) -> &str {
    match f {
        "shape" => "Forma", "size" => "Tamanho", "color" => "Cor", "metallic" => "Metálico", "roughness" => "Aspereza", "emissive" => "Brilho próprio", "texture" => "Textura",
        "path" => "Arquivo", "animation" => "Animação", "image" => "Imagem", "width" => "Largura", "height" => "Altura", "kind" => "Tipo", "intensity" => "Intensidade",
        "range" => "Alcance", "angle" => "Abertura", "shadows" => "Sombras", "fov" => "Campo de visão", "orthographic" => "Altura 2D", "follow" => "Seguir", "follow_speed" => "Rapidez",
        "mass" => "Massa", "gravity_scale" => "Gravidade", "linear_damping" => "Freio linear", "angular_damping" => "Freio de giro", "lock_rotation" => "Travar giro", "lock_2d" => "Travar em 2D",
        "sensor" => "Só detectar", "friction" => "Atrito", "bounce" => "Quique", "params" => "Parâmetros", "volume" => "Volume", "looped" => "Repetir", "rate" => "Por segundo",
        "lifetime" => "Duração", "speed" => "Velocidade", "spread" => "Abertura", "direction" => "Direção", "gravity" => "Gravidade", "size_end" => "Tamanho final",
        "text" => "Texto", "anchor" => "Posição", "offset" => "Deslocamento", "action" => "Ação", "label" => "Rótulo", "key" => "Tecla", "value" => "Valor",
        "sky_color" => "Céu", "ambient_color" => "Luz ambiente", "ambient_brightness" => "Força ambiente", "fog_end" => "Névoa até", "bloom" => "Brilho (bloom)", _ => f,
    }
}
fn option(o: &str) -> &str {
    match o {
        "box" => "Caixa", "sphere" => "Esfera", "capsule" => "Cápsula", "cylinder" => "Cilindro", "cone" => "Cone", "plane" => "Plano", "torus" => "Anel",
        "directional" => "Sol", "point" => "Lâmpada", "spot" => "Holofote", "dynamic" => "Dinâmico", "static" => "Parado", "kinematic" => "Guiado por script",
        "top_left" => "Cima esq.", "top" => "Cima", "top_right" => "Cima dir.", "left" => "Esquerda", "center" => "Centro", "right" => "Direita",
        "bottom_left" => "Baixo esq.", "bottom" => "Baixo", "bottom_right" => "Baixo dir.", _ => o,
    }
}
/// Valores iniciais de um componente novo, so com o que e obrigatorio.
pub fn initial(c: &str) -> Value {
    match c {
        "mesh" => json!({"shape": "box"}), "model" => json!({"path": ""}), "sprite" => json!({"image": ""}), "light" => json!({"kind": "point", "intensity": 100000}),
        "rigidbody" => json!({"kind": "dynamic"}), "script" => json!({"path": ""}), "audio" => json!({"path": ""}), "text" => json!({"text": "Texto", "anchor": "center"}),
        "button" => json!({"action": "jump", "label": "Pular", "anchor": "bottom_right", "offset": [-24, -26]}),
        "joystick" => json!({"action": "move", "anchor": "bottom_left", "offset": [22, -18]}),
        "bar" => json!({"anchor": "top_left", "offset": [16, 16]}), _ => json!({}),
    }
}
pub fn all() -> Vec<String> { SCHEMA["properties"].as_object().unwrap().keys().cloned().collect() }

/// Nome do campo, alinhado a esquerda numa coluna de largura fixa.
pub fn name(ui: &mut Ui, t: &str, w: f32) -> egui::Response {
    ui.allocate_ui_with_layout(egui::vec2(w, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_width(w);
        ui.add(egui::Label::new(RichText::new(t).color(DIM)).truncate())
    }).inner
}

pub struct Files<'a> { pub files: &'a [String], pub ids: &'a [String] }

/// Segue $ref e anyOf. Devolve o esquema real e se o campo aceita vazio.
fn resolve<'a>(root: &'a Value, s: &'a Value) -> (&'a Value, bool) {
    if let Some(r) = s["$ref"].as_str() { return (&root["$defs"][r.rsplit('/').next().unwrap()], false); }
    if let Some(a) = s["anyOf"].as_array() { return (resolve(root, a.iter().find(|x| x["type"] != "null").unwrap_or(s)).0, true); }
    (s, s["type"].as_array().is_some_and(|t| t.iter().any(|x| x == "null")))
}
fn kind(s: &Value) -> &str { s["type"].as_str().or_else(|| s["type"].as_array().and_then(|a| a.iter().filter_map(Value::as_str).find(|x| *x != "null"))).unwrap_or("") }

/// Mostra todos os componentes do objeto. Devolve true quando algo mudou.
pub fn components(ui: &mut Ui, comps: &mut Map<String, Value>, f: &Files) -> bool {
    let mut changed = false;
    let mut gone = None;
    for (name, v) in comps.iter_mut() {
        let (s, _) = resolve(&SCHEMA, &SCHEMA["properties"][name]);
        egui::Frame::new().fill(CARD).corner_radius(8).inner_margin(egui::Margin::symmetric(10, 8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let head = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), ui.id().with(("comp", name)), true);
            head.show_header(ui, |ui| {
                ui.label(RichText::new(title(name)).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(icon(icons::CLOSE)).on_hover_text("Remover componente").clicked() { gone = Some(name.clone()); }
                });
            }).body_unindented(|ui| { changed |= fields(ui, &SCHEMA, s, v.as_object_mut().unwrap(), name, f); });
        });
        ui.add_space(2.0);
    }
    if let Some(n) = gone { comps.shift_remove(&n); changed = true; }
    changed
}

pub fn fields(ui: &mut Ui, root: &Value, schema: &Value, v: &mut Map<String, Value>, owner: &str, f: &Files) -> bool {
    let mut changed = false;
    for (name, prop) in schema["properties"].as_object().into_iter().flatten() {
        let (s, optional) = resolve(root, prop);
        let help = prop["description"].as_str().unwrap_or("");
        let default = prop["default"].clone();
        if kind(s) == "object" {
            changed |= params(ui, v, name);
            continue;
        }
        ui.horizontal(|ui| {
            let r = self::name(ui, label(name), 100.0);
            if !help.is_empty() { r.on_hover_text(help); }
            let on = v.get(name).is_some_and(|x| !x.is_null());
            if optional {
                let mut b = on;
                if ui.checkbox(&mut b, "").changed() {
                    changed = true;
                    if b { v.insert(name.clone(), blank(s)); } else { v.shift_remove(name); }
                }
                if !b { return; }
            }
            let mut x = v.get(name).filter(|x| !x.is_null()).cloned().unwrap_or(default);
            if field(ui, s, &mut x, name, owner, f) { v.insert(name.clone(), x); changed = true; }
        });
    }
    changed
}
fn blank(s: &Value) -> Value {
    match kind(s) { "number" => json!(10.0), "integer" => json!(0), "boolean" => json!(true), "array" => json!(vec![1.0; s["minItems"].as_u64().unwrap_or(3) as usize]),
        _ => s["enum"][0].as_str().map(|e| json!(e)).unwrap_or(json!("")) }
}

fn number(ui: &mut Ui, x: &mut Value, speed: f64, int: bool, w: f32) -> bool {
    let mut n = x.as_f64().unwrap_or(0.0);
    // O esquema guarda f32; sem arredondar apareceria 0.30000001.
    n = (n * 1e4).round() / 1e4;
    let d = egui::DragValue::new(&mut n).speed(speed).max_decimals(if int { 0 } else { 3 });
    let ch = ui.add_sized([w, 22.0], d).changed();
    if ch { *x = if int { json!(n.max(0.0) as u64) } else { json!(n) }; }
    ch
}
pub fn vector(ui: &mut Ui, x: &mut Value, speed: f64) -> bool {
    let Some(a) = x.as_array_mut() else { return false };
    let n = a.len().max(1) as f32;
    let w = ((ui.available_width() - 14.0 - (n - 1.0) * 14.0) / n).clamp(34.0, 90.0);
    ui.spacing_mut().item_spacing.x = 3.0;
    let mut ch = false;
    for (i, v) in a.iter_mut().enumerate() {
        ui.label(RichText::new(["X", "Y", "Z"][i.min(2)]).small().color([RED, GREEN, BLUE][i.min(2)]));
        ch |= number(ui, v, speed, false, w);
    }
    ch
}

fn field(ui: &mut Ui, s: &Value, x: &mut Value, name: &str, owner: &str, f: &Files) -> bool {
    let w = ui.available_width() - 4.0;
    if let Some(opts) = s["enum"].as_array().cloned().or_else(|| s["oneOf"].as_array().map(|o| o.iter().map(|c| c["const"].clone()).collect())) {
        let mut ch = false;
        egui::ComboBox::from_id_salt((owner, name)).width(w).selected_text(option(x.as_str().unwrap_or(""))).show_ui(ui, |ui| {
            for o in opts.iter().filter_map(Value::as_str) { ch |= ui.selectable_label(x.as_str() == Some(o), option(o)).clicked().then(|| *x = json!(o)).is_some(); }
        });
        return ch;
    }
    match kind(s) {
        "boolean" => { let mut b = x.as_bool().unwrap_or(false); let ch = ui.checkbox(&mut b, "").changed(); *x = json!(b); ch }
        "number" => {
            let big = x.as_f64().unwrap_or(0.0).abs();
            number(ui, x, if big > 1000.0 { big * 0.01 } else if big > 20.0 { 0.5 } else { 0.02 }, false, w.min(120.0))
        }
        "integer" => number(ui, x, 0.1, true, w.min(120.0)),
        "array" => vector(ui, x, if name == "offset" || (name == "size" && owner == "button" || owner == "bar") { 1.0 } else { 0.05 }),
        _ if name.ends_with("color") => color(ui, x, w),
        _ => {
            let exts: &[&str] = match (owner, name) {
                ("script", "path") => &["rhai"], ("model", "path") => &["glb", "gltf"], ("audio", "path") => &["ogg", "wav"], (_, "image" | "texture") => &["png", "jpg", "jpeg"], _ => &[],
            };
            let list: Vec<&String> = if name == "follow" { f.ids.iter().collect() } else { f.files.iter().filter(|p| exts.iter().any(|e| p.ends_with(&format!(".{e}")))).collect() };
            if name == "follow" || !exts.is_empty() {
                let mut ch = false;
                let cur = x.as_str().unwrap_or("").to_string();
                let shown = if cur.is_empty() { "Escolher…".to_string() } else { cur.rsplit('/').next().unwrap_or("").to_string() };
                egui::ComboBox::from_id_salt((owner, name)).width(w).selected_text(shown).show_ui(ui, |ui| {
                    if list.is_empty() { ui.label(RichText::new("Nenhum arquivo deste tipo no projeto").color(DIM)); }
                    for p in list { if ui.selectable_label(*p == cur, p).clicked() { *x = json!(p); ch = true; } }
                });
                return ch;
            }
            let mut t = x.as_str().unwrap_or("").to_string();
            let ch = ui.add(egui::TextEdit::singleline(&mut t).desired_width(w - 8.0)).changed();
            if ch { *x = json!(t); }
            ch
        }
    }
}
fn color(ui: &mut Ui, x: &mut Value, w: f32) -> bool {
    let c = forja_core::parse_color(x.as_str().unwrap_or("")).unwrap_or([1.0, 0.0, 1.0, 1.0]);
    let mut b = c.map(|v| (v * 255.0).round() as u8);
    let mut ch = ui.color_edit_button_srgba_unmultiplied(&mut b).changed();
    if ch { *x = json!(if b[3] == 255 { format!("#{:02x}{:02x}{:02x}", b[0], b[1], b[2]) } else { format!("#{:02x}{:02x}{:02x}{:02x}", b[0], b[1], b[2], b[3]) }); }
    let mut t = x.as_str().unwrap_or("").to_string();
    let bad = forja_core::parse_color(&t).is_none();
    if ui.add(egui::TextEdit::singleline(&mut t).font(egui::TextStyle::Monospace).text_color(if bad { RED } else { TEXT }).desired_width(w - 56.0)).changed() { *x = json!(t); ch = true; }
    ch
}
/// Parametros livres do script. Numero, texto e verdadeiro/falso; listas so pela IA ou pelo arquivo.
fn name_mono(ui: &mut Ui, k: &str) { name(ui, k, 100.0); }
fn params(ui: &mut Ui, v: &mut Map<String, Value>, name: &str) -> bool {
    let mut ch = false;
    let mut m = v.get(name).and_then(Value::as_object).cloned().unwrap_or_default();
    if !m.is_empty() { ui.label(RichText::new(label(name)).small().color(DIM)); }
    let mut gone = None;
    for (k, x) in m.iter_mut() {
        ui.horizontal(|ui| {
            name_mono(ui, k);
            match x {
                Value::Number(_) => ch |= number(ui, x, 0.05, false, 90.0),
                Value::Bool(b) => ch |= ui.checkbox(b, "").changed(),
                Value::String(s) => ch |= ui.add(egui::TextEdit::singleline(s).desired_width(110.0)).changed(),
                o => { ui.label(RichText::new(o.to_string()).small().color(DIM)); }
            }
            if ui.small_button(icon(icons::CLOSE)).clicked() { gone = Some(k.clone()); }
        });
    }
    if let Some(k) = gone { m.shift_remove(&k); ch = true; }
    let id = ui.id().with("novo-parametro");
    ui.horizontal(|ui| {
        let mut t: String = ui.data(|d| d.get_temp(id)).unwrap_or_default();
        ui.add(egui::TextEdit::singleline(&mut t).hint_text("novo parâmetro").desired_width(110.0));
        let ok = !t.is_empty() && !m.contains_key(&t) && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if ui.add_enabled(ok, egui::Button::new("+ número")).clicked() { m.insert(std::mem::take(&mut t), json!(1.0)); ch = true; }
        ui.data_mut(|d| d.insert_temp(id, t));
    });
    if ch { v.insert(name.into(), Value::Object(m)); }
    ch
}

static SETTINGS: LazyLock<Value> = LazyLock::new(|| serde_json::to_value(schemars::schema_for!(forja_core::SceneSettings)).unwrap());
pub fn settings(ui: &mut Ui, v: &mut Map<String, Value>) -> bool { fields(ui, &SETTINGS, &SETTINGS, v, "settings", &Files { files: &[], ids: &[] }) }

pub fn dot(c: &forja_core::Components) -> Color32 {
    if c.camera.is_some() { BLUE } else if c.light.is_some() { YELLOW } else if c.text.is_some() || c.button.is_some() || c.joystick.is_some() || c.bar.is_some() { Color32::from_rgb(190, 130, 255) }
    else if c.script.is_some() { ACCENT } else if c.mesh.is_some() || c.model.is_some() || c.sprite.is_some() { GREEN } else { DIM }
}

/// Painel da direita: detalhes do objeto selecionado, ou da cena quando nada esta selecionado.
pub fn inspect(ui: &mut egui::Ui, ed: &mut Ed) {
    ui.add_space(6.0);
    let edit = ed.mode == Mode::Edit;
    if !edit { ui.label(RichText::new("Pare o jogo para editar").color(YELLOW)); }
    let d = ed.doc.as_ref().unwrap();
    let Some(o) = ed.object().cloned() else {
        ui.label(RichText::new("Cena").font(fonts::semibold(text::TITLE)));
        ui.label(RichText::new("Selecione um objeto para ver os detalhes dele.").color(DIM));
        ui.add_space(6.0);
        let mut v = json!(d.scene.settings);
        let mut ch = false;
        ui.add_enabled_ui(edit, |ui| ch = settings(ui, v.as_object_mut().unwrap()));
        if ch { match serde_json::from_value(v) { Ok(s) => ed.edit(|x| x.settings = s), Err(e) => ed.say(Level::Error, e.to_string()) } }
        return;
    };
    let (files, ids): (Vec<String>, Vec<String>) = (d.files.clone(), d.scene.objects.iter().map(|o| o.id.clone()).collect());
    let mut v = json!(o);
    let (mut ch, mut rename) = (false, None);
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| ui.add_enabled_ui(edit, |ui| {
        ui.horizontal(|ui| {
            let k = egui::Id::new(("nome", &o.id));
            let mut t: String = ui.data(|d| d.get_temp(k)).unwrap_or_else(|| o.id.clone());
            let r = ui.add(egui::TextEdit::singleline(&mut t).font(egui::FontId::proportional(15.0)).desired_width(ui.available_width() - 90.0));
            if r.lost_focus() && t != o.id { rename = Some(t.trim().to_string()); ui.data_mut(|d| d.remove::<String>(k)); } else { ui.data_mut(|d| d.insert_temp(k, t)); }
            let mut m = !o.active;
            if ui.checkbox(&mut m, "Molde").on_hover_text("Não aparece no jogo; scripts criam cópias com create(\"nome\", x, y, z)").changed() { v["active"] = json!(!m); ch = true; }
        });
        ui.add_space(4.0);
        for (k, n, s, def) in [("position", "Posição", 0.05, [0.0; 3]), ("rotation", "Rotação", 1.0, [0.0; 3]), ("scale", "Escala", 0.02, [1.0; 3])] {
            ui.horizontal(|ui| {
                name(ui, n, 62.0);
                let mut x = v.get(k).cloned().unwrap_or(json!(def));
                if vector(ui, &mut x, s) { v[k] = x; ch = true; }
            });
        }
        ui.horizontal(|ui| {
            name(ui, "Etiquetas", 62.0);
            let k = egui::Id::new(("tags", &o.id));
            let mut t: String = ui.data(|d| d.get_temp(k)).unwrap_or_else(|| o.tags.join(", "));
            let r = ui.add(egui::TextEdit::singleline(&mut t).hint_text("coin, enemy").desired_width(f32::INFINITY));
            if r.changed() { v["tags"] = json!(t.split(',').map(str::trim).filter(|s| !s.is_empty()).collect::<Vec<_>>()); ch = true; }
            if r.has_focus() { ui.data_mut(|d| d.insert_temp(k, t)); } else { ui.data_mut(|d| d.remove::<String>(k)); }
        });
        ui.add_space(6.0);
        let comps = v["components"].as_object_mut().unwrap();
        ch |= components(ui, comps, &Files { files: &files, ids: &ids });
        ui.add_space(4.0);
        ui.menu_button("+ Componente", |ui| for c in all() {
            if !comps.contains_key(&c) && ui.button(title(&c)).clicked() { comps.insert(c.clone(), initial(&c)); ch = true; }
        });
    }));
    if ch {
        match serde_json::from_value::<GameObject>(v) { Ok(n) => ed.edit(|s| if let Some(x) = s.objects.iter_mut().find(|x| x.id == o.id) { *x = n; }), Err(e) => ed.say(Level::Error, e.to_string()) }
    }
    if let Some(n) = rename {
        if n.is_empty() || ids.contains(&n) { ed.say(Level::Error, format!("O nome '{n}' já existe ou está vazio")); } else {
            ed.edit(|s| for x in &mut s.objects {
                if x.id == o.id { x.id = n.clone(); }
                if x.parent.as_ref() == Some(&o.id) { x.parent = Some(n.clone()); }
                if let Some(c) = &mut x.components.camera && c.follow.as_ref() == Some(&o.id) { c.follow = Some(n.clone()); }
            });
            ed.say(Level::Warn, format!("'{}' agora é '{n}'. Scripts que usam o nome antigo precisam mudar também", o.id));
            ed.selected = Some(n);
        }
    }
}
