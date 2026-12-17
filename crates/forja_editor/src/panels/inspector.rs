//! Inspetor gerado a partir do esquema dos componentes: um campo novo na engine aparece aqui sozinho.
use super::hierarchy::rename_object;
use crate::{doc::*, ds::{fonts, icons::{self, icon}, tokens::{color, text}}};
use bevy_egui::egui::{self, Color32, RichText, Ui};
use forja_core::GameObject;
use serde_json::{Map, Value, json};
use egui_phosphor::regular as ph;
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::to_value(schemars::schema_for!(forja_core::Components)).unwrap());

pub fn title(c: &str) -> &str {
    match c {
        "mesh" => "Forma 3D", "model" => "Modelo 3D", "sprite" => "Imagem 2D", "light" => "Luz", "camera" => "Câmera", "rigidbody" => "Corpo físico",
        "collider" => "Colisão", "script" => "Script", "audio" => "Som", "particles" => "Partículas", "trail" => "Rastro", "text" => "Texto na tela", "button" => "Botão na tela",
        "joystick" => "Joystick", "bar" => "Barra", "vehicle" => "Carro", "joint" => "Junta", _ => c,
    }
}
/// `anchor` e um canto da tela nos componentes de interface e um ponto do objeto na junta.
fn named<'a>(f: &'a str, kind: &str) -> &'a str { if f == "anchor" && kind == "array" { "Ponto de encaixe" } else { label(f) } }
fn label(f: &str) -> &str {
    match f {
        "shape" => "Forma", "size" => "Tamanho", "color" => "Cor", "metallic" => "Metálico", "roughness" => "Aspereza", "emissive" => "Brilho próprio", "texture" => "Textura",
        "path" => "Arquivo", "animation" => "Animação", "image" => "Imagem", "width" => "Largura", "height" => "Altura", "kind" => "Tipo", "intensity" => "Intensidade",
        "range" => "Alcance", "angle" => "Abertura", "shadows" => "Sombras", "fov" => "Campo de visão", "orthographic" => "Visão 2D (altura)", "follow" => "Seguir", "follow_speed" => "Rapidez ao seguir",
        "mass" => "Massa", "gravity_scale" => "Gravidade", "linear_damping" => "Freio ao andar", "angular_damping" => "Freio ao girar", "lock_rotation" => "Não girar", "lock_2d" => "Só em 2D",
        "sensor" => "Só detectar", "fit" => "Seguir o modelo", "friction" => "Atrito", "bounce" => "Quique", "params" => "Parâmetros", "volume" => "Volume", "looped" => "Repetir", "rate" => "Partículas por segundo",
        "lifetime" => "Duração", "width_end" => "Largura final", "flat" => "Deitado no chão", "on" => "Começa ligado", "speed" => "Velocidade", "spread" => "Abertura", "direction" => "Direção", "gravity" => "Gravidade", "size_end" => "Tamanho final",
        "text" => "Texto", "anchor" => "Canto da tela", "offset" => "Deslocamento", "action" => "Nome da ação", "label" => "Texto do botão", "key" => "Tecla no computador", "value" => "Valor",
        "sky_color" => "Cor do céu", "ambient_color" => "Cor da luz ambiente", "ambient_brightness" => "Força da luz ambiente", "wheels" => "Rodas", "wheel_radius" => "Raio da roda", "engine_force" => "Força do motor", "brake_force" => "Força do freio", "max_speed" => "Velocidade máxima", "max_steer" => "Ângulo do volante",
        "grip" => "Aderência", "suspension_travel" => "Curso da suspensão", "suspension_hz" => "Dureza da suspensão", "suspension_damping" => "Amortecimento", "object" => "Objeto da roda", "to" => "Preso em", "to_anchor" => "Encaixe no outro objeto", "axis" => "Eixo", "min" => "Limite mínimo", "max" => "Limite máximo", "length" => "Comprimento",
        "motor_speed" => "Velocidade do motor", "motor_force" => "Força do motor", "spring_hz" => "Dureza da mola", "spring_damping" => "Amortecimento", "break_force" => "Força para quebrar", "collide" => "Batem entre si", "steer" => "Vira com o volante", "drive" => "Recebe o motor", "fog_end" => "Névoa até", "bloom" => "Brilho extra (bloom)", _ => f,
    }
}
fn option(o: &str) -> &str {
    match o {
        "box" => "Caixa", "sphere" => "Esfera", "capsule" => "Cápsula", "cylinder" => "Cilindro", "cone" => "Cone", "plane" => "Plano", "torus" => "Anel",
        "hull" => "Contorno simples", "exact" => "Cada detalhe", "fixed" => "Colado", "hinge" => "Dobradiça", "slider" => "Trilho", "rope" => "Corda", "spring" => "Mola", "directional" => "Sol", "point" => "Lâmpada", "spot" => "Holofote", "dynamic" => "Cai e colide", "static" => "Parado", "kinematic" => "Movido por script",
        "top_left" => "Cima, esquerda", "top" => "Cima", "top_right" => "Cima, direita", "left" => "Esquerda", "center" => "Centro", "right" => "Direita",
        "bottom_left" => "Baixo, esquerda", "bottom" => "Baixo", "bottom_right" => "Baixo, direita", _ => o,
    }
}
pub fn glyph(c: &str) -> &'static str {
    match c {
        "mesh" | "model" => ph::CUBE, "sprite" => ph::IMAGE, "light" => ph::LIGHTBULB, "camera" => ph::VIDEO_CAMERA, "rigidbody" => ph::ARROW_FAT_DOWN, "collider" => ph::SELECTION,
        "vehicle" => ph::CAR, "joint" => ph::LINK, "script" => ph::CODE, "audio" => ph::SPEAKER_HIGH, "particles" => ph::SPARKLE, "trail" => ph::PATH, "text" => ph::TEXT_T, "button" | "joystick" => ph::GAME_CONTROLLER, "bar" => ph::APP_WINDOW,
        _ => ph::CIRCLE_DASHED,
    }
}
/// Valores iniciais de um componente novo, so com o que e obrigatorio.
pub fn initial(c: &str) -> Value {
    match c {
        "mesh" => json!({"shape": "box"}), "model" => json!({"path": ""}), "sprite" => json!({"image": ""}), "light" => json!({"kind": "point", "intensity": 100000}),
        "rigidbody" => json!({"kind": "dynamic"}), "script" => json!({"path": ""}), "audio" => json!({"path": ""}), "text" => json!({"text": "Texto", "anchor": "center"}),
        "button" => json!({"action": "jump", "label": "Pular", "anchor": "bottom_right", "offset": [-24, -26]}),
        "joystick" => json!({"action": "move", "anchor": "bottom_left", "offset": [22, -18]}),
        "bar" => json!({"anchor": "top_left", "offset": [16, 16]}), "vehicle" => json!({"wheels": []}), "joint" => json!({"kind": "hinge"}), _ => json!({}),
    }
}
pub fn all() -> Vec<String> { SCHEMA["properties"].as_object().unwrap().keys().cloned().collect() }

/// Nome do campo, alinhado a esquerda numa coluna de largura fixa.
pub fn name(ui: &mut Ui, t: &str, w: f32) -> egui::Response {
    ui.allocate_ui_with_layout(egui::vec2(w, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_width(w);
        ui.add(egui::Label::new(RichText::new(t).color(color::TEXT_SECONDARY)).truncate())
    }).inner
}

/// O que os seletores oferecem: arquivos do projeto, objetos da cena e filhos do objeto atual.
pub struct Files<'a> { pub files: &'a [String], pub ids: &'a [String], pub kids: &'a [String] }
/// Componente guardado por Copiar valores.
#[derive(Clone)]
struct Clip { name: String, value: Value }
fn clip() -> egui::Id { egui::Id::new("componente-copiado") }
fn card(name: &str) -> egui::Id { egui::Id::new(("cartao", name)) }
/// Volta ao padrao, mas mantem o que e obrigatorio: arquivo, forma, tipo, rodas.
fn restored(name: &str, v: &Value) -> Value {
    let (s, _) = resolve(&SCHEMA, &SCHEMA["properties"][name]);
    let mut n = Map::new();
    for k in s["required"].as_array().into_iter().flatten().filter_map(Value::as_str) { if let Some(x) = v.get(k) { n.insert(k.into(), x.clone()); } }
    Value::Object(n)
}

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
        egui::Frame::new().fill(color::BG_ELEVATED).corner_radius(8).inner_margin(egui::Margin::symmetric(10, 8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let head = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), card(name), true);
            head.show_header(ui, |ui| {
                ui.label(icon(glyph(name)).color(color::TEXT_SECONDARY));
                ui.label(RichText::new(title(name)).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.menu_button(icon(ph::DOTS_THREE), |ui| {
                    if ui.button("Restaurar padrão").clicked() { *v = restored(name, v); changed = true; }
                    if ui.button("Copiar valores").clicked() { ui.data_mut(|d| d.insert_temp(clip(), Clip { name: name.clone(), value: v.clone() })); }
                    let c = ui.data(|d| d.get_temp::<Clip>(clip())).filter(|c| c.name == *name);
                    if ui.add_enabled(c.is_some(), egui::Button::new("Colar valores")).clicked() && let Some(c) = c { *v = c.value; changed = true; }
                    ui.separator();
                    if ui.button("Remover componente").clicked() { gone = Some(name.clone()); }
                }));
            }).body_unindented(|ui| { changed |= fields(ui, &SCHEMA, s, v.as_object_mut().unwrap(), name, f); });
        });
        ui.add_space(2.0);
    }
    if let Some(n) = gone { comps.shift_remove(&n); changed = true; }
    changed
}
/// Botao Adicionar componente, com busca. Devolve o nome do escolhido e, se for colar, os valores.
fn add_component(ui: &mut Ui, comps: &Map<String, Value>) -> Option<(String, Option<Value>)> {
    use egui::containers::menu::{MenuButton, MenuConfig};
    let mut pick = None;
    let id = egui::Id::new("buscar-componente");
    MenuButton::new((icon(ph::PLUS), "Adicionar componente")).config(MenuConfig::new().close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)).ui(ui, |ui| {
        ui.set_min_width(210.0);
        let mut q: String = ui.data(|d| d.get_temp(id)).unwrap_or_default();
        let r = ui.add(egui::TextEdit::singleline(&mut q).hint_text("Buscar componente").desired_width(f32::INFINITY));
        if !r.has_focus() && q.is_empty() { r.request_focus(); }
        let want = crate::app::plain(&q);
        let fits: Vec<String> = all().into_iter().filter(|c| !comps.contains_key(c) && (want.is_empty() || crate::app::plain(title(c)).contains(&want) || c.contains(&want))).collect();
        if let Some(c) = ui.data(|d| d.get_temp::<Clip>(clip())) && !comps.contains_key(&c.name) && q.is_empty() && ui.button(format!("Colar {}", title(&c.name))).clicked() { pick = Some((c.name, Some(c.value))); }
        for c in &fits { if ui.button((icon(glyph(c)), title(c))).clicked() { pick = Some((c.clone(), None)); } }
        if pick.is_none() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && let [c, ..] = &fits[..] && !q.is_empty() { pick = Some((c.clone(), None)); }
        if pick.is_some() { q.clear(); ui.close(); }
        ui.data_mut(|d| d.insert_temp(id, q));
    });
    pick
}
/// Poe o componente novo com valores uteis. Um carro ja nasce com corpo, colisao e as rodas que encontrar.
fn put(comps: &mut Map<String, Value>, name: &str, value: Option<Value>, kids: &[&GameObject]) {
    let mut v = value.unwrap_or_else(|| initial(name));
    if name == "vehicle" {
        if v["wheels"].as_array().is_some_and(Vec::is_empty) {
            // A frente do carro e -Z: as rodas da frente viram e as de tras puxam.
            v["wheels"] = kids.iter().filter(|o| o.components.mesh.as_ref().is_some_and(|m| m.shape == forja_core::Shape::Cylinder) && o.components.collider.is_none())
                .map(|o| json!({"object": o.id, "steer": o.position[2] < 0.0, "drive": o.position[2] >= 0.0})).collect();
        }
        comps.entry("rigidbody").or_insert(json!({"kind": "dynamic", "mass": 1000}));
        comps.entry("collider").or_insert(json!({}));
    }
    comps.insert(name.into(), v);
}
/// Lista de itens com campos proprios, como as rodas do carro.
fn list(ui: &mut Ui, root: &Value, item: &Value, v: &mut Map<String, Value>, name: &str, f: &Files) -> bool {
    let mut a = v.get(name).and_then(Value::as_array).cloned().unwrap_or_default();
    let (mut ch, mut gone) = (false, None);
    ui.label(RichText::new(format!("{} ({})", label(name), a.len())).size(text::SMALL).color(color::TEXT_SECONDARY));
    for (i, x) in a.iter_mut().enumerate() {
        ui.push_id((name, i), |ui| egui::Frame::new().fill(color::BG_PANEL).corner_radius(6).inner_margin(6).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{}", i + 1)).color(color::TEXT_MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| if ui.small_button(icon(icons::CLOSE)).on_hover_text("Remover da lista").clicked() { gone = Some(i); });
            });
            if let Some(m) = x.as_object_mut() { ch |= fields(ui, root, item, m, name, f); }
        }));
    }
    if let Some(i) = gone { a.remove(i); ch = true; }
    if ui.button((icon(ph::PLUS), "Adicionar")).clicked() {
        let free = f.kids.iter().find(|k| !a.iter().any(|x| x["object"] == json!(k))).cloned().unwrap_or_default();
        a.push(json!({"object": free}));
        ch = true;
    }
    if ch { v.insert(name.into(), Value::Array(a)); }
    ch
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
        if kind(s) == "array" && let (item, _) = resolve(root, &s["items"]) && kind(item) == "object" {
            changed |= list(ui, root, item, v, name, f);
            continue;
        }
        ui.horizontal(|ui| {
            let r = self::name(ui, named(name, kind(s)), if kind(s) == "array" { 92.0 } else { (ui.available_width() * 0.52).clamp(112.0, 158.0) });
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
        ui.label(RichText::new(["X", "Y", "Z"][i.min(2)]).small().color([color::DANGER, color::SUCCESS, color::INFO][i.min(2)]));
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
            let objects = matches!(name, "follow" | "object" | "to");
            let list: Vec<&String> = if objects { if name == "object" { f.kids } else { f.ids }.iter().collect() } else { f.files.iter().filter(|p| exts.iter().any(|e| p.ends_with(&format!(".{e}")))).collect() };
            if objects || !exts.is_empty() {
                let mut ch = false;
                let cur = x.as_str().unwrap_or("").to_string();
                let shown = if cur.is_empty() { "Escolher…".to_string() } else { cur.rsplit('/').next().unwrap_or("").to_string() };
                egui::ComboBox::from_id_salt((owner, name)).width(w).selected_text(shown).show_ui(ui, |ui| {
                    if list.is_empty() { ui.label(RichText::new(if name == "object" { "Coloque as rodas dentro do carro na Hierarquia" } else if objects { "Nenhum objeto" } else { "Nenhum arquivo deste tipo no projeto" }).color(color::TEXT_MUTED)); }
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
    // Enquanto o texto nao e uma cor valida, ele fica so no campo e a cena continua como estava.
    let id = ui.next_auto_id().with("texto-da-cor");
    let mut t: String = ui.data(|d| d.get_temp(id)).filter(|_| !ch).unwrap_or_else(|| x.as_str().unwrap_or("").to_string());
    let bad = forja_core::parse_color(&t).is_none();
    let mut e = ui.add(egui::TextEdit::singleline(&mut t).font(egui::TextStyle::Monospace).text_color(if bad { color::DANGER } else { color::TEXT_PRIMARY }).desired_width(w - 56.0));
    if bad { e = e.on_hover_text("Use uma cor no formato #rrggbb."); }
    if e.changed() && forja_core::parse_color(&t).is_some() { *x = json!(t); ch = true; }
    if e.has_focus() { ui.data_mut(|d| d.insert_temp(id, t)); } else { ui.data_mut(|d| d.remove::<String>(id)); }
    ch
}
/// Parametros livres do script. Numero, texto e verdadeiro/falso; listas so pela IA ou pelo arquivo.
fn name_mono(ui: &mut Ui, k: &str) { name(ui, k, 100.0); }
fn params(ui: &mut Ui, v: &mut Map<String, Value>, name: &str) -> bool {
    let mut ch = false;
    let mut m = v.get(name).and_then(Value::as_object).cloned().unwrap_or_default();
    if !m.is_empty() { ui.label(RichText::new(label(name)).small().color(color::TEXT_SECONDARY)); }
    let mut gone = None;
    for (k, x) in m.iter_mut() {
        ui.horizontal(|ui| {
            name_mono(ui, k);
            match x {
                Value::Number(_) => ch |= number(ui, x, 0.05, false, 90.0),
                Value::Bool(b) => ch |= ui.checkbox(b, "").changed(),
                Value::String(s) => ch |= ui.add(egui::TextEdit::singleline(s).desired_width(110.0)).changed(),
                o => { ui.label(RichText::new(o.to_string()).small().color(color::TEXT_SECONDARY)).on_hover_text("Listas só podem ser editadas pela IA ou no arquivo."); }
            }
            if ui.small_button(icon(icons::CLOSE)).on_hover_text("Remover parâmetro").clicked() { gone = Some(k.clone()); }
        });
    }
    if let Some(k) = gone { m.shift_remove(&k); ch = true; }
    let id = ui.id().with("novo-parametro");
    ui.horizontal(|ui| {
        let mut t: String = ui.data(|d| d.get_temp(id)).unwrap_or_default();
        ui.add(egui::TextEdit::singleline(&mut t).hint_text("Nome do parâmetro").desired_width(120.0));
        let ok = !t.is_empty() && !m.contains_key(&t) && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        ui.add_enabled_ui(ok, |ui| ui.menu_button(icon(ph::PLUS), |ui| for (n, x) in [("Adicionar número", json!(1.0)), ("Adicionar texto", json!("")), ("Adicionar sim/não", json!(true))] {
            if ui.button(n).clicked() { m.insert(std::mem::take(&mut t), x); ch = true; }
        }));
        ui.data_mut(|d| d.insert_temp(id, t));
    });
    if ch { v.insert(name.into(), Value::Object(m)); }
    ch
}

static SETTINGS: LazyLock<Value> = LazyLock::new(|| serde_json::to_value(schemars::schema_for!(forja_core::SceneSettings)).unwrap());
pub fn settings(ui: &mut Ui, v: &mut Map<String, Value>) -> bool { fields(ui, &SETTINGS, &SETTINGS, v, "settings", &Files { files: &[], ids: &[], kids: &[] }) }

pub fn dot(c: &forja_core::Components) -> Color32 {
    if c.camera.is_some() { color::INFO } else if c.light.is_some() { color::WARNING } else if c.text.is_some() || c.button.is_some() || c.joystick.is_some() || c.bar.is_some() { color::AI }
    else if c.script.is_some() { color::ACCENT } else if c.mesh.is_some() || c.model.is_some() || c.sprite.is_some() { color::SUCCESS } else { color::TEXT_SECONDARY }
}

/// Painel da direita: detalhes do objeto selecionado, ou da cena quando nada esta selecionado.
pub fn inspect(ui: &mut egui::Ui, ed: &mut Ed) {
    ui.add_space(6.0);
    let edit = ed.mode == Mode::Edit;
    if !edit { ui.label(RichText::new("Pare o jogo para editar").color(color::WARNING)); }
    let d = ed.doc.as_ref().unwrap();
    let Some(o) = ed.object().cloned() else {
        ui.label(RichText::new("Cena").font(fonts::semibold(text::TITLE)));
        ui.label(RichText::new("Selecione um objeto para ver os detalhes dele.").color(color::TEXT_SECONDARY));
        ui.add_space(6.0);
        let mut v = json!(d.scene.settings);
        let mut ch = false;
        ui.add_enabled_ui(edit, |ui| ch = settings(ui, v.as_object_mut().unwrap()));
        if ch { match serde_json::from_value(v) { Ok(s) => ed.edit(|x| x.settings = s), Err(e) => ed.say(Level::Error, e.to_string()) } }
        return;
    };
    let (files, ids): (Vec<String>, Vec<String>) = (d.files.clone(), d.scene.objects.iter().map(|o| o.id.clone()).collect());
    let children: Vec<&GameObject> = d.scene.objects.iter().filter(|c| c.parent.as_ref() == Some(&o.id)).collect();
    let kids: Vec<String> = children.iter().map(|c| c.id.clone()).collect();
    let mut v = json!(o);
    let (mut ch, mut rename) = (false, None);
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| ui.add_enabled_ui(edit, |ui| {
        ui.horizontal(|ui| {
            let k = egui::Id::new(("nome", &o.id));
            let mut t: String = ui.data(|d| d.get_temp(k)).unwrap_or_else(|| o.id.clone());
            let r = ui.add(egui::TextEdit::singleline(&mut t).font(egui::FontId::proportional(15.0)).desired_width(ui.available_width() - 90.0));
            if r.lost_focus() && t != o.id { rename = Some(t.trim().to_string()); ui.data_mut(|d| d.remove::<String>(k)); } else { ui.data_mut(|d| d.insert_temp(k, t)); }
            let mut m = !o.active;
            if ui.checkbox(&mut m, "Molde").on_hover_text(format!("Não aparece no jogo. Scripts criam cópias com create(\"{}\", x, y, z).", o.id)).changed() { v["active"] = json!(!m); ch = true; }
        });
        ui.add_space(4.0);
        for (k, n, s, def) in [("position", "Posição", 0.05, [0.0; 3]), ("rotation", "Rotação", 1.0, [0.0; 3]), ("scale", "Escala", 0.02, [1.0; 3])] {
            ui.horizontal(|ui| {
                name(ui, n, 62.0);
                let mut x = v.get(k).cloned().unwrap_or(json!(def));
                if vector(ui, &mut x, s) {
                    if k == "scale" { for n in x.as_array_mut().into_iter().flatten() { *n = json!(n.as_f64().unwrap_or(1.0).max(0.001)); } }
                    v[k] = x;
                    ch = true;
                }
            });
        }
        ui.horizontal(|ui| {
            name(ui, "Etiquetas", 62.0);
            let k = egui::Id::new(("tags", &o.id));
            let mut t: String = ui.data(|d| d.get_temp(k)).unwrap_or_else(|| o.tags.join(", "));
            let r = ui.add(egui::TextEdit::singleline(&mut t).hint_text("moeda, inimigo").desired_width(f32::INFINITY)).on_hover_text("Separe por vírgula. Os scripts acham grupos com find_tag.");
            if r.changed() { v["tags"] = json!(t.split(',').map(str::trim).filter(|s| !s.is_empty()).collect::<Vec<_>>()); ch = true; }
            if r.has_focus() { ui.data_mut(|d| d.insert_temp(k, t)); } else { ui.data_mut(|d| d.remove::<String>(k)); }
        });
        ui.add_space(6.0);
        let comps = v["components"].as_object_mut().unwrap();
        ch |= components(ui, comps, &Files { files: &files, ids: &ids, kids: &kids });
        ui.add_space(4.0);
        if let Some((c, value)) = add_component(ui, comps) {
            let mut st = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), card(&c), true);
            st.set_open(true);
            st.store(ui.ctx());
            put(comps, &c, value, &children);
            ch = true;
        }
    }));
    if ch {
        match serde_json::from_value::<GameObject>(v) { Ok(n) => ed.edit(|s| if let Some(x) = s.objects.iter_mut().find(|x| x.id == o.id) { *x = n; }), Err(e) => ed.say(Level::Error, e.to_string()) }
    }
    if let Some(n) = rename && let Err(e) = rename_object(ed, &o.id, &n) { ed.say(Level::Error, e); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use forja_core::{Components, Scene, ops};

    #[test]
    fn new_and_restored_components_are_valid() {
        for c in all() {
            assert_ne!(title(&c), c, "falta o nome em portugues de {c}");
            let v = initial(&c);
            for x in [v.clone(), restored(&c, &v)] { serde_json::from_value::<Components>(json!({ &c: x })).unwrap_or_else(|e| panic!("{c}: {e}")); }
        }
        assert_eq!(restored("mesh", &json!({"shape": "sphere", "color": "#ff0000", "metallic": 1.0})), json!({"shape": "sphere"}));
    }
    #[test]
    fn every_field_has_a_name() {
        fn check(root: &Value, s: &Value) {
            for (k, p) in s["properties"].as_object().into_iter().flatten() {
                assert!(label(k) != k, "falta o nome em portugues do campo {k}");
                let (r, _) = resolve(root, p);
                if kind(r) == "array" { let (i, _) = resolve(root, &r["items"]); if kind(i) == "object" { check(root, i); } }
            }
        }
        for c in all() { check(&SCHEMA, resolve(&SCHEMA, &SCHEMA["properties"][&c]).0); }
    }
    #[test]
    fn joint_anchor_is_not_a_screen_corner() {
        let of = |c: &str| { let (s, _) = resolve(&SCHEMA, resolve(&SCHEMA, &SCHEMA["properties"][c]).0["properties"].get("anchor").unwrap()); named("anchor", kind(s)) };
        assert_eq!((of("joint"), of("text")), ("Ponto de encaixe", "Canto da tela"));
    }
    #[test]
    fn car_finds_its_wheels() {
        let mut s = Scene { settings: Default::default(), objects: vec![] };
        let wheel = |id: &str, z: f32| json!({"id": id, "parent": "car", "position": [0, 0, z], "components": {"mesh": {"shape": "cylinder"}}});
        ops::upsert(&mut s, &[json!({"id": "car"}), wheel("f", -1.0), wheel("t", 1.0), json!({"id": "luz", "parent": "car"})]).unwrap();
        let kids: Vec<&GameObject> = s.objects[1..].iter().collect();
        let mut c = Map::new();
        c.insert("mesh".into(), json!({"shape": "box"}));
        put(&mut c, "vehicle", None, &kids);
        assert_eq!(c["vehicle"]["wheels"], json!([{"object": "f", "steer": true, "drive": false}, {"object": "t", "steer": false, "drive": true}]));
        s.objects[0].components = serde_json::from_value(Value::Object(c)).unwrap();
        let bad: Vec<_> = forja_core::validate::validate(std::path::Path::new("/"), &s).into_iter().filter(|i| i.object == "car").collect();
        assert!(bad.is_empty(), "{bad:?}");
    }
    /// Desenha o inspetor com todos os componentes, com o mouse passando e clicando, sem abrir janela.
    #[test]
    fn looking_changes_nothing() {
        let root = std::env::temp_dir().join(format!("forja-insp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "T", "com.teste.t").unwrap();
        let mut s = ops::load_scene(&root, "main").unwrap();
        let mut comps: Map<String, Value> = all().into_iter().map(|c| { let v = initial(&c); (c, v) }).collect();
        comps["vehicle"] = json!({"wheels": [{"object": "roda", "drive": true}]});
        comps["script"] = json!({"path": "scripts/a.rhai", "params": {"n": 1, "t": "a", "b": true, "l": [1]}});
        ops::upsert(&mut s, &[json!({"id": "tudo", "components": comps}), json!({"id": "roda", "parent": "tudo"})]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        let mut ed = Ed { recent: vec![], ..Default::default() };
        ed.doc = Some(Doc::open(&root, None).unwrap());
        ed.selected = Some("tudo".into());
        let ctx = egui::Context::default();
        let before = json!(ed.doc.as_ref().unwrap().scene);
        for n in 0..60 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 4000.0))), time: Some(n as f64 * 0.1), events: vec![egui::Event::PointerMoved(egui::pos2(40.0, n as f32 * 60.0))], ..Default::default() };
            ctx.run_ui(input, |ui| inspect(ui, &mut ed)).textures_delta.clear();
        }
        assert_eq!(json!(ed.doc.as_ref().unwrap().scene), before);
        assert!(!ed.log.iter().any(|l| l.0 == Level::Error));
        let _ = std::fs::remove_dir_all(&root);
    }
}
