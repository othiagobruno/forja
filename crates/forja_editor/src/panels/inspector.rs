//! Inspetor gerado a partir do esquema dos componentes: um campo novo na engine aparece aqui sozinho.
use super::hierarchy::rename_object;
use crate::{doc::*, ds::{controls::{ColorField, NumberField, Picker, Select, Slider}, fields::{Switch, section}, icons::{self, icon}, fonts::icons_family, tokens::{color, size, space, text}, widgets::icon_button}};
use bevy_egui::egui::{self, Color32, RichText, Ui};
use forja_core::GameObject;
use serde_json::{Map, Value, json};
use egui_phosphor::regular as ph;
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(crate::engine::schema::<forja_core::Components>);

pub fn title(c: &str) -> &str {
    match c {
        "mesh" => "Forma 3D", "model" => "Modelo 3D", "sprite" => "Imagem 2D", "light" => "Luz", "camera" => "Câmera", "rigidbody" => "Corpo físico",
        "collider" => "Colisão", "script" => "Script", "audio" => "Som", "particles" => "Partículas", "trail" => "Rastro", "text" => "Texto na tela", "button" => "Botão na tela",
        "joystick" => "Joystick", "bar" => "Barra", "vehicle" => "Carro", "joint" => "Junta", _ => NAMES.get(format!("comp.{c}").as_str()).map_or(c, |t| t.get()),
    }
}
/// Nomes de campos e opcoes vem do catalogo (docs/TEXTS.md): `campo.<nome>` e `opcao.<valor>`.
static NAMES: LazyLock<std::collections::HashMap<&str, crate::ds::texts::Txt>> = LazyLock::new(|| crate::ds::texts::TODOS.iter().copied().collect());
pub(crate) fn label(f: &str) -> &str { NAMES.get(format!("campo.{f}").as_str()).map_or(f, |t| t.get()) }
fn option(o: &str) -> &str { NAMES.get(format!("opcao.{o}").as_str()).map_or(o, |t| t.get()) }
/// Dentro do animator (o componente e as listas dele: dono `animator` ou `animator.<lista>`).
fn anim(owner: &str) -> bool { owner == "animator" || owner.starts_with("animator.") }
/// No animator, campos e opcoes com sentido proprio (`campo.animator.layers` sao Camadas, nao Texturas)
/// vem antes dos gerais.
fn anim_label<'a>(f: &'a str, kind: &str) -> &'a str { NAMES.get(format!("campo.animator.{f}").as_str()).map_or_else(|| named(f, kind), |t| t.get()) }
fn anim_option(o: &str) -> &str { NAMES.get(format!("opcao.animator.{o}").as_str()).map_or_else(|| option(o), |t| t.get()) }
/// Dono dos campos de um item de lista: no animator leva o prefixo, para "layers", "to" e "from" nao
/// cairem no sentido do terreno, da junta ou da animacao.
fn child_owner(owner: &str, list: &str) -> String { if anim(owner) { format!("animator.{list}") } else if owner == "spring_bones" { format!("{owner}.{list}") } else { list.to_string() } }
/// `anchor` e um canto da tela nos componentes de interface e um ponto do objeto na junta.
fn named<'a>(f: &'a str, kind: &str) -> &'a str { if f == "anchor" && kind == "array" { label("anchor_junta") } else { label(f) } }
pub fn glyph(c: &str) -> &'static str {
    match c {
        "mesh" | "model" => ph::CUBE, "ik" => ph::HAND_GRABBING, "spring_bones" => ph::WAVE_SINE, "bone_attachment" => ph::PUSH_PIN, "reverb_zone" => ph::SPEAKER_SIMPLE_HIGH, "sprite" => ph::IMAGE, "tilemap" => ph::GRID_FOUR, "terrain" => ph::MOUNTAINS, "lod" => ph::STACK_SIMPLE, "scatter" => ph::PLANT, "nav_agent" => ph::PERSON_SIMPLE_RUN, "net_sync" => ph::USERS_THREE, "nav_obstacle" => ph::TRAFFIC_CONE, "light" => ph::LIGHTBULB, "camera" | "virtual_camera" => ph::VIDEO_CAMERA, "camera_rig" => ph::FILM_SLATE, "animator" => ph::FLOW_ARROW, "decal" => ph::STAMP, "reflection_probe" => ph::SPHERE, "rigidbody" => ph::ARROW_FAT_DOWN, "collider" => ph::SELECTION,
        "vehicle" => ph::CAR, "joint" => ph::LINK, "script" => ph::CODE, "audio" => ph::SPEAKER_HIGH, "particles" => ph::SPARKLE, "shader" => ph::PAINT_BRUSH, "trail" => ph::PATH, "text" => ph::TEXT_T, "button" | "joystick" => ph::GAME_CONTROLLER, "bar" => ph::APP_WINDOW,
        _ => ph::CIRCLE_DASHED,
    }
}
/// Valores iniciais de um componente novo, so com o que e obrigatorio.
pub fn initial(c: &str) -> Value {
    match c {
        "mesh" => json!({"shape": "box"}), "model" => json!({"path": ""}), "sprite" => json!({"image": ""}), "tilemap" => json!({"image": "", "map": ["0"]}), "terrain" => json!({"heightmap": ""}), "lod" => json!({"levels": []}), "light" => json!({"kind": "point", "intensity": 100000}),
        "rigidbody" => json!({"kind": "dynamic"}), "script" => json!({"path": ""}), "audio" => json!({"path": ""}), "text" => json!({"text": "Texto", "anchor": "center"}),
        "button" => json!({"action": "jump", "label": "Pular", "anchor": "bottom_right", "offset": [-24, -26]}),
        "joystick" => json!({"action": "move", "anchor": "bottom_left", "offset": [22, -18]}),
        "bar" => json!({"anchor": "top_left", "offset": [16, 16]}), "vehicle" => json!({"wheels": []}), "joint" => json!({"kind": "hinge"}), "particles" => json!({"preset": "fire"}), "shader" => json!({"path": ""}), "model_part" => json!({"of": "", "part": ""}),
        // Itens de tela novos nascem no meio da tela, onde se ve e se arrasta na aba Jogo.
        "image" => json!({"path": "", "anchor": "center"}), "panel" => json!({"anchor": "center"}), "list" => json!({"item": "", "anchor": "center"}),
        "text_field" => json!({"anchor": "center"}), "tabs" => json!({"labels": ["1", "2"], "anchor": "top"}),
        // Vazio, a validacao reclama que falta camada: nasce com uma camada e um estado parado.
        "decal" => json!({"image": ""}),
        "animator" => json!({"layers": [{"name": "base", "states": [{"name": "idle"}]}]}), _ => json!({}),
    }
}
pub fn all() -> Vec<String> { SCHEMA["properties"].as_object().unwrap().keys().cloned().collect() }

/// Nome do campo numa coluna de largura fixa, para todos os valores comecarem no mesmo lugar.
pub fn name(ui: &mut Ui, t: &str) -> egui::Response {
    ui.allocate_ui_with_layout(egui::vec2(size::LABEL_W, size::CONTROL_SM), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_width(size::LABEL_W);
        ui.add(egui::Label::new(RichText::new(t).size(text::SMALL).color(color::TEXT_SECONDARY)).truncate())
    }).inner
}
/// Botao de menu sem fundo, que so aparece com o mouse em cima.
pub fn quiet(ui: &mut Ui) {
    let w = &mut ui.visuals_mut().widgets;
    w.inactive.weak_bg_fill = Color32::TRANSPARENT;
    for s in [&mut w.hovered, &mut w.active, &mut w.open] { (s.weak_bg_fill, s.bg_stroke) = (color::BG_HOVER, egui::Stroke::NONE); }
}
/// Rotulo de campo mudado numa copia de molde: TEXT_PRIMARY e mais forte (§1.5).
fn name_strong(ui: &mut Ui, t: &str) -> egui::Response {
    ui.allocate_ui_with_layout(egui::vec2(size::LABEL_W, size::CONTROL_SM), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_width(size::LABEL_W);
        ui.add(egui::Label::new(RichText::new(t).font(crate::ds::fonts::semibold(text::SMALL)).color(color::TEXT_PRIMARY)).truncate().sense(egui::Sense::click()))
    }).inner
}
/// Copia de molde do objeto que o inspetor mostra neste quadro (None fora de copia).
fn copy_id() -> egui::Id { egui::Id::new("molde-atual") }
fn copy_info(ui: &Ui) -> Option<std::sync::Arc<super::prefab::Info>> { ui.ctx().data(|d| d.get_temp(copy_id())) }
/// Campo de componente de uma copia: se mudou, rotulo forte, barra, dica "era" e menu de aplicar e reverter.
fn label_of(ui: &mut Ui, t: &str, owner: &str, name: &str) -> egui::Response {
    let top = SCHEMA["properties"].get(owner).is_some();
    if top && let Some(i) = copy_info(ui) && !i.added(owner) {
        let ptr = format!("/components/{owner}/{name}");
        if i.is_changed(&ptr) { let r = name_strong(ui, t); super::prefab::field(ui, &r, &i, &ptr); return r; }
    }
    self::name(ui, t)
}
/// Uma linha do inspetor: rotulo a esquerda, valor ocupando o resto.
fn row<T>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> T) -> T {
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), size::FIELD_ROW), egui::Layout::left_to_right(egui::Align::Center), |ui| { ui.set_min_height(size::FIELD_ROW); add(ui) }).inner
}
/// Campo de texto de uma linha, da altura dos outros controles.
fn line(t: &mut String, w: f32) -> egui::TextEdit<'_> { egui::TextEdit::singleline(t).desired_width(w).margin(egui::Margin::symmetric(space::S6 as i8, 4)) }
/// Secao plana que abre e fecha, com uma linha em cima. `menu` desenha o botao da direita.
fn folding(ui: &mut Ui, key: &str, glyph: &str, title: &str, menu: impl FnOnce(&mut Ui)) {
    let mut st = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), card(key), true);
    let (rect, r) = ui.allocate_exact_size(egui::vec2(ui.available_width(), size::PANEL_HEADER), egui::Sense::click());
    r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::CollapsingHeader, true, st.is_open(), title));
    if r.clicked() { st.toggle(ui); }
    let p = ui.painter();
    p.hline(ui.clip_rect().x_range(), rect.top(), egui::Stroke::new(1.0, color::BORDER_SUBTLE));
    let ink = if r.hovered() || r.has_focus() { color::TEXT_PRIMARY } else { color::ICON };
    let y = rect.center().y;
    p.text(egui::pos2(rect.left() + 5.0, y), egui::Align2::CENTER_CENTER, if st.is_open() { ph::CARET_DOWN } else { ph::CARET_RIGHT }, egui::FontId::new(10.0, icons_family()), ink);
    p.text(egui::pos2(rect.left() + 22.0, y), egui::Align2::CENTER_CENTER, glyph, egui::FontId::new(size::ICON, icons_family()), color::ICON);
    let side = |l: f32, layout| egui::UiBuilder::new().max_rect(egui::Rect::from_min_max(egui::pos2(rect.left() + l, rect.top()), rect.max)).layout(layout);
    section(&mut ui.new_child(side(34.0, egui::Layout::left_to_right(egui::Align::Center))), title);
    menu(&mut ui.new_child(side(34.0, egui::Layout::right_to_left(egui::Align::Center))));
    st.store(ui.ctx());
}
/// O conteudo da secao aberta por `folding` com a mesma chave.
fn unfold(ui: &mut Ui, key: &str, body: impl FnOnce(&mut Ui)) {
    let mut st = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), card(key), true);
    st.show_body_unindented(ui, |ui| { ui.spacing_mut().item_spacing.y = 0.0; body(ui); ui.add_space(space::S8); });
}

/// O que os seletores oferecem: arquivos do projeto, objetos da cena e filhos do objeto atual.
/// O que os campos de escolha oferecem. Emprestado da cena: montar os nomes a cada quadro pesa num projeto grande.
/// `scene` e `id`: cena aberta e objeto do inspetor (o botao Calcular do reflexo grava `probes/<cena>/<id>.probe`).
pub struct Files<'a> { pub files: &'a [String], pub objects: &'a [GameObject], pub kids: &'a [String], pub root: &'a std::path::Path, pub scene: &'a str, pub id: &'a str }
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
        let mut ask = None;
        let only_here = copy_info(ui).is_some_and(|i| i.added(name));
        folding(ui, name, glyph(name), title(name), |ui| {
            quiet(ui);
            ui.menu_button(icon(ph::DOTS_THREE).color(color::ICON), |ui| {
                if ui.button("Restaurar padrão").clicked() { ask = Some(restored(name, v)); }
                if ui.button("Copiar valores").clicked() { ui.data_mut(|d| d.insert_temp(clip(), Clip { name: name.clone(), value: v.clone() })); }
                let c = ui.data(|d| d.get_temp::<Clip>(clip())).filter(|c| c.name == *name);
                if ui.add_enabled(c.is_some(), egui::Button::new("Colar valores")).clicked() && let Some(c) = c { ask = Some(c.value); }
                ui.separator();
                if ui.button("Remover componente").clicked() { gone = Some(name.clone()); }
            });
            if only_here { super::prefab::only_here_chip(ui); }
        });
        if let Some(x) = ask { *v = x; changed = true; }
        unfold(ui, name, |ui| {
            hint(ui, name, v);
            changed |= match name.as_str() { "particles" => particles(ui, s, v, f), "mesh" => mesh(ui, s, v, f), "visual" => visual(ui, s, v, f), "shader" => shader(ui, s, v, f), "reflection_probe" => probe(ui, s, v, f), _ => fields(ui, &SCHEMA, s, v.as_object_mut().unwrap(), name, f) };
        });
    }
    if let Some(n) = gone { comps.shift_remove(&n); changed = true; }
    changed
}
/// Chave da previa so do objeto selecionado, na memoria do egui (o app copia para `Ed::preview_one`).
pub const PREVIEW_ONE: &str = "forja_previa_objeto";

/// Campos das particulas a vista (UI_AUDIT §3, ate 6); o resto fica em Avancado.
const PARTICLES_SHOWN: [&str; 6] = ["preset", "rate", "burst", "color", "color_end", "size"];

/// Descricoes dos campos do objeto (as mesmas do forja_core, chave das dicas em portugues).
const OBJ_CAST_SHADOWS: &str = "false = casts no shadow (glowing strip, sign, halo), on its mesh and model parts. It still receives shadows";
const OBJ_RENDER_LAYER: &str = "Render layer, from 0 to 31 (0 = the normal one). A camera or reflection probe with render_layers only draws the objects of those layers: one object only in the reflection, another only in the camera";
fn probe_click() -> egui::Id { egui::Id::new("reflexo-calcular") }
/// Reflexo do lugar: os campos e, embaixo, Calcular (o app chama `forja_runtime::probe::calculate`) com o
/// tamanho do arquivo ja calculado. O tamanho e conferido no disco no maximo uma vez por segundo.
fn probe(ui: &mut Ui, s: &Value, v: &mut Value, f: &Files) -> bool {
    use crate::ds::texts::{preencher, probe as tx};
    let ch = fields(ui, &SCHEMA, s, v.as_object_mut().unwrap(), "reflection_probe", f);
    // Cubo pronto (6 faces): nada para calcular.
    if v.get("faces").and_then(Value::as_array).is_some_and(|a| a.len() == 6) {
        ui.label(RichText::new(tx::FACES_PRONTAS.get()).size(text::SMALL).color(color::TEXT_MUTED));
        return ch;
    }
    let rel = forja_core::probe::path(f.scene, f.id);
    let key = egui::Id::new(("reflexo-arquivo", rel.as_str()));
    let now = ui.input(|i| i.time);
    let size = match ui.ctx().data(|d| d.get_temp::<(f64, Option<u64>)>(key)) {
        Some((t, n)) if now - t < 1.0 => n,
        _ => { let n = std::fs::metadata(f.root.join(&rel)).ok().map(|m| m.len()); ui.ctx().data_mut(|d| d.insert_temp(key, (now, n))); n }
    };
    row(ui, |ui| {
        name(ui, "");
        if ui.add(egui::Button::new((icon(ph::CAMERA), tx::CALCULAR.get()))).on_hover_text(preencher(tx::CALCULAR_DICA, &[("caminho", &rel)])).clicked() {
            ui.ctx().data_mut(|d| { d.insert_temp(probe_click(), true); d.remove_temp::<(f64, Option<u64>)>(key); });
        }
    });
    let note = match size { Some(b) => preencher(tx::CALCULADO, &[("mb", &format!("{:.1}", b as f64 / 1_000_000.0).replace('.', if crate::ds::texts::idioma() == 0 { "," } else { "." }))]), None => tx::NAO_CALCULADO.to_string() };
    ui.label(RichText::new(note).size(text::SMALL).color(color::TEXT_MUTED));
    ch
}
/// Particulas: o estilo vem primeiro e ja e o efeito inteiro. Campo fora do arquivo mostra o valor do
/// estilo, nao o padrao do esquema; mudar um campo grava so o que difere do estilo, e trocar o estilo
/// troca o componente inteiro por `{"preset": X}` (um passo so de desfazer).
fn particles(ui: &mut Ui, s: &Value, v: &mut Value, f: &Files) -> bool {
    use forja_core::Particles;
    let Ok(p) = serde_json::from_value::<Particles>(v.clone()) else { return fields(ui, &SCHEMA, s, v.as_object_mut().unwrap(), "particles", f) };
    let Ok(Value::Object(mut all)) = Particles::serialize(&p, serde_json::value::Serializer) else { return false };
    let before = all.get("preset").cloned();
    // Previa so deste emissor (comeca desligada; o app passa para o Ed e o preview.rs liga o Preview).
    let id = egui::Id::new(PREVIEW_ONE);
    let mut on = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    row(ui, |ui| {
        name(ui, crate::ds::texts::insp::PREVIA_OBJETO.get()).on_hover_text(crate::ds::texts::insp::PREVIA_OBJETO_DICA);
        if ui.add(Switch::new(&mut on, crate::ds::texts::insp::PREVIA_OBJETO.get())).on_hover_text(crate::ds::texts::insp::PREVIA_OBJETO_DICA).changed() { ui.data_mut(|d| d.insert_temp(id, on)); }
    });
    // Estilo: galeria com um quadradinho de cada (no lugar da lista); clicar troca o efeito inteiro.
    let cur = all.get("preset").and_then(|x| x.as_str()).map(String::from);
    let mut ch = false;
    if let Some(k) = super::effects::inspector(ui, cur.as_deref(), f.root, |ui| { name(ui, label("preset")).on_hover_text(crate::ds::texts::insp::ESTILO_DICA); }) {
        // Da biblioteca: o efeito vira arquivo do projeto (particles/), que cada jogo edita na sua copia.
        let err_id = egui::Id::new("particulas-erro");
        match if f.root.as_os_str().is_empty() { Ok(false) } else { install_particles(f.root, &k) } {
            Ok(copied) => {
                ui.ctx().data_mut(|d| d.remove::<String>(err_id)); all.insert("preset".into(), json!(k)); ch = true;
                if copied { ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(NOTICE), crate::ds::texts::particulas::COPIADO.get().replace("{nome}", &k))); }
            }
            Err(e) => { ui.ctx().data_mut(|d| d.insert_temp(err_id, e)); }
        }
    }
    // Efeito do projeto: a imagem propria da galeria (campo thumbnail do arquivo do efeito).
    if let Some(k) = cur.as_deref().filter(|k| !f.root.as_os_str().is_empty() && forja_core::particles::project_names().iter().any(|n| n == k)) {
        let mut img = forja_core::particles::preset(k).and_then(|x| x.thumbnail.clone()).unwrap_or_default();
        let list = || -> Vec<String> { f.files.iter().filter(|p| ["png", "jpg", "jpeg"].iter().any(|e| p.rsplit_once('.').is_some_and(|(_, x)| x.eq_ignore_ascii_case(e)))).cloned().collect() };
        let changed = row(ui, |ui| {
            name(ui, crate::ds::texts::insp::MINIATURA.get());
            Picker::new(egui::Id::new(("particulas-miniatura", k)), &mut img, list).placeholder(crate::ds::texts::comum::ESCOLHER.get()).none(crate::ds::texts::insp::SHADER_IMAGEM_NENHUMA.get())
                .empty(crate::ds::texts::insp::NENHUM_ARQUIVO.get()).file(true).show(ui).changed()
        });
        if changed && let Err(e) = super::effects::set_thumbnail(f.root, k, &img) { ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("particulas-erro"), e)); }
    }
    if let Some(e) = ui.ctx().data(|d| d.get_temp::<String>(egui::Id::new("particulas-erro"))) { ui.label(RichText::new(e).size(text::SMALL).color(color::DANGER)); }
    ch |= fields_where(ui, &SCHEMA, s, &mut all, "particles", f, &|k| k != "preset" && PARTICLES_SHOWN.contains(&k));
    egui::CollapsingHeader::new(RichText::new(crate::ds::texts::insp::AVANCADO).size(text::SMALL).color(color::TEXT_SECONDARY)).id_salt("particulas-avancado").show(ui, |ui| {
        ch |= fields_where(ui, &SCHEMA, s, &mut all, "particles", f, &|k| !PARTICLES_SHOWN.contains(&k));
    });
    if !ch { return false; }
    match particles_saved(before, all) { Some(n) => { *v = n; true } None => false }
}
/// Recado de um quadro para o app mostrar no Console (o inspetor nao tem o `Ed`).
pub const NOTICE: &str = "forja_aviso_inspetor";
/// Garante que o efeito `name` esta no projeto: copia o arquivo da biblioteca para particles/ so se ainda nao
/// existir e passa a valer na hora (add_preset). Efeito que ja e do projeto nao muda. Devolve se copiou.
fn install_particles(root: &std::path::Path, name: &str) -> Result<bool, String> {
    use forja_core::particles as p;
    if p::project_names().iter().any(|n| n == name) { return Ok(false); }
    let Some(text) = p::library_file(name) else { return Ok(false) };
    let file = root.join("particles").join(format!("{name}.{}", p::EXT));
    let copied = !file.exists();
    if copied { forja_core::ops::write(&file, text)?; }
    let preset = p::ParticlePreset::parse(&std::fs::read_to_string(&file).map_err(|e| e.to_string())?)?;
    p::add_preset(name, preset);
    Ok(copied)
}
/// Lado do quadradinho das galerias (particulas, materiais).
const TILE: f32 = 56.0;
/// Um quadradinho de galeria: a miniatura (ou circulos de cor, de fora para dentro), borda azul se escolhido e o
/// nome embaixo numa linha so, cortado com "…" (o nome inteiro fica na dica).
fn gallery_tile(ui: &mut Ui, title: &str, thumb: Option<egui::TextureHandle>, rings: &[(Option<Color32>, f32)], on: bool) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(egui::vec2(TILE, TILE + 14.0), egui::Sense::click());
    let tile = egui::Rect::from_min_size(rect.min, egui::vec2(TILE, TILE));
    ui.painter().rect_filled(tile, 6.0, Color32::from_rgb(0x12, 0x13, 0x16));
    if let Some(t) = &thumb { egui::Image::new(t).corner_radius(6.0).paint_at(ui, tile); }
    let pa = ui.painter();
    if thumb.is_none() { for (c, k) in rings { if let Some(c) = c { pa.circle_filled(tile.center(), TILE * k, *c); } } }
    let stroke = if on { egui::Stroke::new(2.0, color::ACCENT) } else if r.hovered() { egui::Stroke::new(1.0, color::BORDER_DEFAULT) } else { egui::Stroke::new(1.0, color::BORDER_SUBTLE) };
    pa.rect_stroke(tile, 6.0, stroke, egui::StrokeKind::Inside);
    let fg = if on { color::TEXT_PRIMARY } else { color::TEXT_SECONDARY };
    let mut job = egui::text::LayoutJob::simple_singleline(title.into(), egui::FontId::proportional(10.0), fg);
    job.wrap = egui::text::TextWrapping { max_width: TILE, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    let g = ui.fonts_mut(|fo| fo.layout_job(job));
    pa.galley(egui::pos2(tile.center().x - g.size().x / 2.0, tile.bottom() + 1.0), g, fg);
    r.on_hover_text(title)
}

/// Miniaturas da biblioteca de materiais (dados do editor, assets/materials/ORIGIN.md).
macro_rules! mat_thumbs { ($($n:literal),* $(,)?) => { [$(($n, include_bytes!(concat!("../../assets/materials/thumbnails/", $n, ".png")) as &[u8])),*] } }
const MAT_THUMBS: [(&str, &[u8]); 21] = mat_thumbs!("gold", "silver", "iron", "copper", "chrome", "plastic", "rubber", "glass", "glow",
    "grass", "dirt", "sand", "stone", "snow", "wood", "planks", "brick", "concrete", "asphalt", "tiles", "lava");

/// Campos do mesh que um material preenche; "Nenhum" tira todos (voltam ao padrao) e a etiqueta.
const MAT_FIELDS: [&str; 6] = ["material", "texture", "texture_tile", "metallic", "roughness", "emissive"];

/// Forma 3D: galeria "Material" acima dos campos (MATERIALS.md C4). Escolher copia o preset e a textura para o
/// projeto so se faltarem (material_lib::install) e junta os valores no mesh num passo so de desfazer.
fn mesh(ui: &mut Ui, s: &Value, v: &mut Value, f: &Files) -> bool {
    let Some(m) = v.as_object_mut() else { return false };
    let mut ch = false;
    let err_id = egui::Id::new("material-erro");
    if !f.root.as_os_str().is_empty() && let Some(pick) = material_gallery(ui, m, f.root) {
        match apply_material(f.root, m, &pick) {
            Ok(()) => { ui.ctx().data_mut(|d| d.remove::<String>(err_id)); ch = true; }
            Err(e) => { ui.ctx().data_mut(|d| d.insert_temp(err_id, e)); }
        }
    }
    if let Some(e) = ui.ctx().data(|d| d.get_temp::<String>(err_id)) { ui.label(RichText::new(e).size(text::SMALL).color(color::DANGER)); }
    ch |= fields_where(ui, &SCHEMA, s, m, "mesh", f, &|k| k != "material");
    ch
}

/// Shader do projeto: arquivo, exemplos e os parametros que o arquivo declara (linhas `// @param`), cada um no
/// jeito do tipo (com faixa vira barra, cor vira cor, vetor vira X Y Z). So grava o que difere do padrao do arquivo.
fn shader(ui: &mut Ui, s: &Value, v: &mut Value, f: &Files) -> bool {
    use crate::ds::texts::insp;
    use forja_core::shader as sh;
    let Some(m) = v.as_object_mut() else { return false };
    let mut ch = fields_where(ui, &SCHEMA, s, m, "shader", f, &|k| k == "path");
    let err_id = egui::Id::new("shader-exemplo-erro");
    if !f.root.as_os_str().is_empty() {
        let mut pick = None;
        row(ui, |ui| {
            name(ui, "");
            ui.menu_button(insp::SHADER_EXEMPLOS.get(), |ui| for (n, t) in sh::LIBRARY {
                if ui.button(*n).on_hover_text(sh::about(t)).clicked() { pick = Some(*n); ui.close(); }
            }).response.on_hover_text(insp::SHADER_EXEMPLOS_DICA.get());
            // Shader de blocos (U6): cria o grafo e o .wgsl, usa neste objeto e abre a aba Shader.
            let mut example = None;
            ui.menu_button(crate::ds::texts::grafo::NOVO.get(), |ui| for (id, label) in super::shader_graph::examples() {
                if ui.button(label).clicked() { example = Some(id); ui.close(); }
            }).response.on_hover_text(crate::ds::texts::grafo::NOVO_DICA.get());
            if let Some(x) = example {
                match super::shader_graph::create_from(f.root, x) {
                    Ok((g, w)) => { m.insert("path".into(), json!(w)); m.shift_remove("params"); let _ = super::shader_graph::open(ui.ctx(), f.root, &g); ch = true; }
                    Err(e) => { ui.ctx().data_mut(|d| d.insert_temp(err_id, e)); }
                }
            }
        });
        // O .wgsl e feito por um grafo: "Editar grafo" abre a aba Shader.
        let cur = m.get("path").and_then(Value::as_str).unwrap_or("");
        let graph = cur.strip_suffix(".wgsl").map(|b| format!("{b}.{}", forja_core::shader_graph::EXT));
        if let Some(g) = graph.filter(|g| f.files.iter().any(|x| x == g)) {
            row(ui, |ui| {
                name(ui, "");
                if ui.add(crate::ds::widgets::Button::new(crate::ds::texts::grafo::EDITAR.get()).icon(egui_phosphor::regular::GRAPH).variant(crate::ds::widgets::Variant::Ghost).size(crate::ds::widgets::Size::Sm)).clicked()
                    && let Err(e) = super::shader_graph::open(ui.ctx(), f.root, &g) { ui.ctx().data_mut(|d| d.insert_temp(err_id, e)); }
            });
        }
        if let Some(n) = pick {
            match sh::install(f.root, n) {
                Ok(p) => { m.insert("path".into(), json!(p)); m.shift_remove("params"); ui.ctx().data_mut(|d| d.remove::<String>(err_id)); ch = true; }
                Err(e) => { ui.ctx().data_mut(|d| d.insert_temp(err_id, e)); }
            }
        }
    }
    if let Some(e) = ui.ctx().data(|d| d.get_temp::<String>(err_id)) { ui.label(RichText::new(e).size(text::SMALL).color(color::DANGER)); }
    let path = m.get("path").and_then(Value::as_str).unwrap_or("").to_string();
    if path.is_empty() || f.root.as_os_str().is_empty() { return ch; }
    let h = match shader_header(ui.ctx(), f.root, &path) {
        Ok(h) => h,
        Err(e) => { ui.label(RichText::new(e).size(text::SMALL).color(color::DANGER)); return ch; }
    };
    if h.params.is_empty() { ui.label(RichText::new(insp::SHADER_SEM_PARAMETROS.get()).size(text::SMALL).color(color::TEXT_MUTED)); return ch; }
    let mut params = m.get("params").and_then(Value::as_object).cloned().unwrap_or_default();
    let mut moved = false;
    for p in &h.params {
        let mut x = params.get(&p.name).cloned().unwrap_or_else(|| p.default.clone());
        let c = row(ui, |ui| {
            name(ui, &p.name).on_hover_text(if p.help.is_empty() { p.name.as_str() } else { p.help.as_str() });
            let w = ui.available_width();
            ui.push_id(&p.name, |ui| match (p.kind, p.min, p.max) {
                (sh::Kind::Float, Some(a), Some(b)) => {
                    let mut n = (x.as_f64().unwrap_or(0.0) * 1e4).round() / 1e4;
                    let c = Slider::new(&mut n, a as f64..=b as f64).step(((b - a) as f64 / 100.0).max(0.0001)).decimals(if b - a > 20.0 { 0 } else { 2 }).show(ui).changed();
                    if c { x = json!(n); }
                    c
                }
                (sh::Kind::Float, _, _) => number(ui, &mut x, 0.02, false, w, None),
                (sh::Kind::Color, _, _) => color(ui, &mut x),
                (sh::Kind::Texture, _, _) => {
                    // Vazio = branca (o "white" do arquivo).
                    let mut cur = x.as_str().filter(|s| *s != "white").unwrap_or("").to_string();
                    let list = || -> Vec<String> { f.files.iter().filter(|p| ["png", "jpg", "jpeg"].iter().any(|e| p.rsplit_once('.').is_some_and(|(_, x)| x == *e))).cloned().collect() };
                    let c = Picker::new(egui::Id::new(("shader-textura", &p.name)), &mut cur, list).placeholder(insp::SHADER_IMAGEM_NENHUMA.get()).empty(insp::NENHUM_ARQUIVO.get())
                        .no_match(insp::SEM_RESULTADO.get()).hint(insp::BUSCAR_ARQUIVO.get()).file(true).width(w).show(ui).changed();
                    if c { x = json!(if cur.is_empty() { "white".to_string() } else { cur }); }
                    c
                }
                _ => vector(ui, &mut x, 0.05),
            }).inner
        });
        if c {
            if x == p.default { params.shift_remove(&p.name); } else { params.insert(p.name.clone(), x); }
            moved = true;
        }
    }
    if moved { if params.is_empty() { m.shift_remove("params"); } else { m.insert("params".into(), Value::Object(params)); } }
    ch | moved
}
/// Cabecalho do .wgsl, lido de novo so quando o arquivo muda (o inspetor redesenha a cada arrasto).
fn shader_header(ctx: &egui::Context, root: &std::path::Path, path: &str) -> Result<forja_core::shader::Header, String> {
    type Cache = (std::path::PathBuf, Option<std::time::SystemTime>, Result<forja_core::shader::Header, String>);
    let full = root.join(path);
    let t = std::fs::metadata(&full).and_then(|m| m.modified()).ok();
    let id = egui::Id::new(("shader-cabecalho", path));
    if let Some((r, tt, h)) = ctx.data(|d| d.get_temp::<Cache>(id)) && r == full && tt == t { return h; }
    let h = std::fs::read_to_string(&full).map_err(|_| format!("arquivo '{path}' nao existe"))
        .and_then(|src| forja_core::shader::check(&src).map_err(|e| e.show(path)));
    ctx.data_mut(|d| d.insert_temp::<Cache>(id, (full, t, h.clone())));
    h
}

/// Aplica o material `pick` no mesh `m` ("" = Nenhum): copia preset e textura para o projeto so se faltarem e
/// junta os valores (null apaga). Quem chama grava a mudanca como um passo de desfazer.
fn apply_material(root: &std::path::Path, m: &mut Map<String, Value>, pick: &str) -> Result<(), String> {
    use forja_core::material_lib as lib;
    if pick.is_empty() { for k in MAT_FIELDS { m.shift_remove(k); } return Ok(()); }
    let (_, p) = lib::install(root, pick, &|n| lib::library_texture(n).map(<[u8]>::to_vec))?;
    for (k, x) in lib::mesh_patch(pick, &p.material).as_object().into_iter().flatten() { if x.is_null() { m.shift_remove(k); } else { m.insert(k.clone(), x.clone()); } }
    Ok(())
}

type MatList = std::sync::Arc<Vec<forja_core::material_lib::Entry>>;
/// Os materiais que da para escolher (projeto primeiro, depois a biblioteca). Guardados por 1 s: a lista le a
/// pasta materials/ do projeto, e o inspetor redesenha a cada arrasto.
fn materials(ctx: &egui::Context, root: &std::path::Path) -> MatList {
    type Cache = (std::path::PathBuf, std::time::Instant, MatList);
    let id = egui::Id::new("materiais-lista");
    if let Some((r, t, l)) = ctx.data(|d| d.get_temp::<Cache>(id)) && r == root && t.elapsed().as_secs_f32() < 1.0 { return l; }
    let l = std::sync::Arc::new(forja_core::material_lib::list(root));
    ctx.data_mut(|d| d.insert_temp::<Cache>(id, (root.to_path_buf(), std::time::Instant::now(), l.clone())));
    l
}

/// Galeria "Material": "Nenhum" e cada material. Devolve o escolhido ("" = Nenhum).
fn material_gallery(ui: &mut Ui, m: &Map<String, Value>, root: &std::path::Path) -> Option<String> {
    use crate::ds::texts::insp;
    let list = materials(ui.ctx(), root);
    let cur = m.get("material").and_then(Value::as_str);
    let lang = if crate::ds::texts::idioma() == 1 { "en" } else { "pt" };
    // "Personalizado": tem etiqueta, mas alguem mexeu nos campos depois.
    let custom = cur.and_then(|c| list.iter().find(|e| e.name == c)).is_some_and(|e| {
        serde_json::from_value::<forja_core::Mesh>(Value::Object(m.clone())).is_ok_and(|mesh| !forja_core::material_lib::mesh_matches(&mesh, &e.material))
    });
    ui.horizontal(|ui| {
        name(ui, insp::MATERIAL.get()).on_hover_text(insp::MATERIAL_DICA);
        if custom { ui.label(RichText::new(insp::MATERIAL_PERSONALIZADO).size(text::SMALL).color(color::ACCENT)); }
    });
    ui.add_space(space::S4);
    let cols = ((ui.available_width() + space::S4) / (TILE + space::S4)).floor().max(1.0) as usize;
    let rgb = |c: &str| forja_core::parse_color(c).map(|[r, g, b, _]| Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8));
    let mut pick = None;
    egui::Grid::new("galeria-materiais").spacing([space::S4, space::S4]).show(ui, |ui| {
        if gallery_tile(ui, insp::MATERIAL_NENHUM.get(), None, &[(Some(color::BORDER_DEFAULT), 0.12)], cur.is_none()).clicked() && cur.is_some() { pick = Some(String::new()); }
        if cols == 1 { ui.end_row(); }
        for (i, e) in list.iter().enumerate() {
            let title = e.names.get(lang).or_else(|| e.names.get("pt")).cloned().unwrap_or_else(|| e.name.clone());
            let thumb = MAT_THUMBS.iter().find(|(n, _)| *n == e.name).and_then(|(n, b)| crate::ds::thumbnails::pegar(ui.ctx(), "materiais", n, b, 112));
            let swatch = [(e.material.color.as_deref().and_then(rgb), 0.36)];
            let on = cur == Some(e.name.as_str());
            if gallery_tile(ui, &title, thumb, &swatch, on).clicked() && !on { pick = Some(e.name.clone()); }
            if (i + 2) % cols == 0 { ui.end_row(); }
        }
    });
    ui.add_space(space::S8);
    pick
}

/// O que vai para a cena depois de mexer nos valores `all` (todos, ja com o estilo aplicado).
fn particles_saved(before: Option<Value>, all: Map<String, Value>) -> Option<Value> {
    let now = all.get("preset").cloned();
    if now != before && let Some(x) = now.filter(|x| x.is_string()) { return Some(json!({ "preset": x })); }
    forja_core::Particles::deserialize(Value::Object(all)).ok().and_then(|n| serde_json::to_value(&n).ok())
}

/// Opcoes de uma lista do esquema (enum), na ordem do esquema.
fn choices(s: &Value, field: &str) -> Vec<String> {
    let (x, _) = resolve(&SCHEMA, &s["properties"][field]);
    x["enum"].as_array().cloned().or_else(|| x["oneOf"].as_array().map(|o| o.iter().map(|c| c["const"].clone()).collect()))
        .into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect()
}

/// Fields of the camera's visual that are not part of a style: picking a style keeps them.
const NOT_STYLE: [&str; 12] = ["quality", "antialias", "sharpen", "render_scale", "render_scale_min", "ambient_occlusion", "ambient_occlusion_radius", "contact_shadows", "motion_blur",
    "auto_exposure", "auto_exposure_limit", "auto_exposure_seconds"];

/// Campo numerico do visual: nome, valor no Look, faixa e se e barra deslizante.
type Knob = (&'static str, fn(&forja_core::visual::Look) -> f32, f64, f64, bool);

/// Visual da camera: o estilo primeiro; os campos mostram o valor final (estilo mais o que mudou).
/// Mudar um campo grava so ele, e ele some do arquivo quando volta ao valor do estilo. Com algo mudado,
/// o estilo aparece como "Do meu jeito"; escolher um estilo volta tudo para ele (um passo de desfazer).
fn visual(ui: &mut Ui, s: &Value, v: &mut Value, f: &Files) -> bool {
    use forja_core::Visual;
    let Ok(cur) = serde_json::from_value::<Visual>(v.clone()) else { return fields(ui, &SCHEMA, s, v.as_object_mut().unwrap(), "visual", f) };
    let Some(m) = v.as_object_mut() else { return false };
    let mut ch = false;
    // Estilo.
    let presets = choices(s, "preset");
    let custom = cur.customized();
    let mut opts: Vec<(&str, &str)> = presets.iter().map(|p| (p.as_str(), option(p))).collect();
    if custom { opts.insert(0, ("", crate::ds::texts::insp::ESTILO_MUDADO.get())); }
    let mut pick = if custom { String::new() } else { serde_json::to_value(cur.preset).ok().and_then(|x| x.as_str().map(String::from)).unwrap_or_default() };
    let picked = row(ui, |ui| {
        name(ui, label("preset")).on_hover_text(crate::ds::texts::insp::ESTILO_DICA);
        Select::new(egui::Id::new(("visual", "preset")), &mut pick, &opts).show(ui).changed()
    });
    if picked && !pick.is_empty() {
        m.retain(|k, _| NOT_STYLE.contains(&k.as_str()));
        m.insert("preset".into(), json!(pick));
        return true;
    }
    // Valores: (campo, valor final, valor do estilo, faixa, barra deslizante).
    let (l, b) = (cur.look(), cur.preset.look());
    let nums: [Knob; 10] = [
        ("exposure", |l| l.exposure, -8.0, 8.0, false), ("saturation", |l| l.saturation, 0.0, 3.0, true), ("contrast", |l| l.contrast, 0.0, 3.0, true),
        ("temperature", |l| l.temperature, -1.0, 1.0, true), ("bloom_intensity", |l| l.bloom_intensity, 0.0, 1.0, true),
        ("bloom_threshold", |l| l.bloom_threshold, 0.0, 1.0, true), ("vignette", |l| l.vignette, 0.0, 1.0, true),
        ("chromatic_aberration", |l| l.chromatic_aberration, 0.0, 1.0, true), ("depth_of_field", |l| l.depth_of_field, 0.0, 1.0, true),
        ("focus_distance", |l| l.focus_distance, 0.1, 10_000.0, false),
    ];
    let num = |ui: &mut Ui, m: &mut Map<String, Value>, (k, get, lo, hi, slide): Knob| -> bool {
        let mut x = (get(&l) as f64 * 1e4).round() / 1e4;
        let r = row(ui, |ui| {
            name(ui, label(k));
            if slide { Slider::new(&mut x, lo..=hi).step(0.05).show(ui) } else { NumberField::new(&mut x).range(lo..=hi).decimals(1).unit(if k == "focus_distance" { "m" } else { "" }).show(ui) }
        });
        if r.changed() {
            if (x - get(&b) as f64).abs() < 1e-4 { m.shift_remove(k); } else { m.insert(k.into(), json!(x)); }
        }
        r.changed()
    };
    for n in &nums[..5] { ch |= num(ui, m, *n); }
    egui::CollapsingHeader::new(RichText::new(crate::ds::texts::insp::AVANCADO).size(text::SMALL).color(color::TEXT_SECONDARY)).id_salt("visual-avancado").show(ui, |ui| {
        let tones = choices(s, "tonemapping");
        let named: Vec<(&str, &str)> = tones.iter().map(|t| (t.as_str(), option(t))).collect();
        let mut t = serde_json::to_value(l.tonemapping).ok().and_then(|x| x.as_str().map(String::from)).unwrap_or_default();
        let base = serde_json::to_value(b.tonemapping).ok().and_then(|x| x.as_str().map(String::from)).unwrap_or_default();
        if row(ui, |ui| { name(ui, label("tonemapping")); Select::new(egui::Id::new(("visual", "tonemapping")), &mut t, &named).show(ui).changed() }) {
            if t == base { m.shift_remove("tonemapping"); } else { m.insert("tonemapping".into(), json!(t)); }
            ch = true;
        }
        for n in &nums[5..] { ch |= num(ui, m, *n); }
        ch |= fields_where(ui, &SCHEMA, s, m, "visual", f, &|k| NOT_STYLE.contains(&k));
    });
    ch
}

/// Dica no topo do componente que precisa de uma. Sol: arrastar na cena muda de onde vem a luz,
/// a nao ser que a Hora do dia esteja ligada.
fn hint(ui: &mut Ui, name: &str, v: &Value) {
    if name != "light" || v["kind"] != "directional" { return; }
    let t = if v["time_of_day"].is_number() { crate::ds::texts::insp::DICA_SOL_HORA } else { crate::ds::texts::insp::DICA_SOL };
    ui.add(egui::Label::new(RichText::new(t).size(text::CAPTION).color(color::TEXT_SECONDARY)).wrap());
    ui.add_space(space::S4);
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
/// Nome de cada item de uma lista ("Roda 1"): `item.<lista>` no catalogo, `item.animator.<lista>` dentro do animator.
fn item_name(owner: &str, list: &str) -> &'static str {
    let k = if anim(owner) { format!("item.animator.{list}") } else { format!("item.{list}") };
    NAMES.get(k.as_str()).or_else(|| NAMES.get("item.item")).map_or("Item", |t| t.get())
}
/// Item novo de uma lista do animator, ja valido (nome livre numerado, sem o "object" das rodas).
fn anim_item(list: &str, n: usize) -> Value {
    match list {
        "parameters" => json!({"name": format!("param_{n}")}), "layers" => json!({"name": format!("layer_{n}"), "states": [{"name": "idle"}]}),
        "states" => json!({"name": format!("state_{n}")}), "transitions" => json!({"from": "*", "to": ""}), "conditions" => json!({"param": ""}),
        "clips" => json!({"clip": ""}), "events" => json!({"time": 0.0, "name": format!("event_{n}")}), _ => json!({}),
    }
}
/// Lista de itens com campos proprios, como as rodas do carro.
#[allow(clippy::too_many_arguments)]
fn list(ui: &mut Ui, root: &Value, item: &Value, v: &mut Map<String, Value>, name: &str, owner: &str, t: &str, f: &Files) -> bool {
    let inner = child_owner(owner, name);
    let mut a = v.get(name).and_then(Value::as_array).cloned().unwrap_or_default();
    let (mut ch, mut gone) = (false, None);
    row(ui, |ui| ui.label(RichText::new(format!("{t} ({})", a.len())).size(text::SMALL).color(color::TEXT_SECONDARY)));
    for (i, x) in a.iter_mut().enumerate() {
        ui.push_id((name, i), |ui| egui::Frame::new().inner_margin(egui::Margin { left: space::S12 as i8, ..Default::default() }).show(ui, |ui| {
            row(ui, |ui| {
                ui.label(RichText::new(format!("{} {}", item_name(owner, name), i + 1)).size(text::SMALL).color(color::TEXT_MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| if ui.add(icon_button(icons::CLOSE, "Remover da lista")).clicked() { gone = Some(i); });
            });
            if let Some(m) = x.as_object_mut() { ch |= fields(ui, root, item, m, &inner, f); }
        }));
    }
    if let Some(i) = gone { a.remove(i); ch = true; }
    if ui.button((icon(ph::PLUS), "Adicionar")).clicked() {
        let free = f.kids.iter().find(|k| !a.iter().any(|x| x["object"] == json!(k))).cloned().unwrap_or_default();
        a.push(match name { _ if anim(owner) => anim_item(name, a.len() + 1), _ if owner == "spring_bones" => json!({"bone": ""}), "animations" => json!({"name": format!("animacao_{}", a.len() + 1), "from": 0, "to": 0}), "chains" => json!({"bone": "RightHand"}), "layers" => json!({"texture": ""}),
            // Cada versao nova comeca ao dobro da anterior.
            "levels" => json!({"model": "", "distance": a.last().and_then(|l| l["distance"].as_f64()).map_or(30.0, |d| d * 2.0)}), _ => json!({"object": free}) });
        ch = true;
    }
    if ch { v.insert(name.into(), Value::Array(a)); }
    ch
}

pub fn fields(ui: &mut Ui, root: &Value, schema: &Value, v: &mut Map<String, Value>, owner: &str, f: &Files) -> bool { fields_where(ui, root, schema, v, owner, f, &|_| true) }
/// Como `fields`, so com os campos que `keep` aceita (os que ficam a vista ou os do Avancado).
#[allow(clippy::too_many_arguments)]
fn fields_where(ui: &mut Ui, root: &Value, schema: &Value, v: &mut Map<String, Value>, owner: &str, f: &Files, keep: &dyn Fn(&str) -> bool) -> bool {
    let mut changed = false;
    for (name, prop) in schema["properties"].as_object().into_iter().flatten().filter(|(n, _)| keep(n)) {
        let (s, optional) = resolve(root, prop);
        let help = prop["description"].as_str().unwrap_or("");
        let default = prop["default"].clone();
        // Lugar da caixa na janela do grafo: so a janela mexe nele.
        if owner == "animator.states" && name == "position" { continue; }
        // Objeto com campos proprios (o blend tree do estado): os campos dele, um nivel para dentro.
        if kind(s) == "object" && s["properties"].is_object() {
            changed |= group(ui, root, s, v, name, owner, optional, f);
            continue;
        }
        if kind(s) == "object" {
            // Mapa so de textos (conjuntos de animacao): nada de numero nem sim/nao.
            let texts = (s["additionalProperties"]["type"] == "string").then(|| if name == "animation_sets" { &["glb", "gltf"][..] } else { &[][..] });
            changed |= params(ui, v, name, texts, f);
            continue;
        }
        if kind(s) == "array" && let (item, _) = resolve(root, &s["items"]) && kind(item) == "object" {
            let t = if anim(owner) { anim_label(name, "array") } else { label(name) };
            changed |= list(ui, root, item, v, name, owner, t, f);
            continue;
        }
        if kind(s) == "array" && let (item, _) = resolve(root, &s["items"]) && kind(item) == "string" {
            changed |= strings(ui, v, name, f);
            continue;
        }
        if name == "render_layers" { changed |= layer_list(ui, v, owner, help); continue; }
        row(ui, |ui| {
            // Mesmo campo, sentido diferente: "collide" da junta (batem entre si) e da camera (nao atravessa).
            let t = match (owner, name.as_str()) { ("animations", "to") => label("to_frame"), ("camera_rig" | "virtual_camera", "collide") => label("collide_camera"), ("virtual_camera", "blend") => label("blend_camera"), ("spring_bones.chains", "bone") => label("first_bone"), ("spring_bones.colliders" | "bone_attachment", "bone") => label("on_bone"), ("audio", "near") => label("near_som"), ("audio", "far") => label("far_som"), ("audio", "fade_in") => label("fade_in_som"), ("reverb_zone", "fade") => label("fade_zone"), ("reverb_zone", "room") => label("room_eco"), ("reverb_zone", "damping") => label("damping_eco"), ("reverb_zone", "level") => label("level_eco"), ("panel", "clip") => label("clip_panel"), (o, _) if anim(o) => anim_label(name, kind(s)), _ => named(name, kind(s)) };
            // O nome inteiro vai na dica: ele pode estar cortado na coluna.
            label_of(ui, t, owner, name).on_hover_text(if help.is_empty() { t.to_string() } else { format!("{t}\n{}", crate::engine::dica(help)) });
            let on = v.get(name).is_some_and(|x| !x.is_null());
            if name == "map" { map_size(ui, v); return; }
            if name == "animation" { changed |= clips(ui, v, owner, f); return; }
            if name == "style" { changed |= style_pick(ui, v, owner, f); return; }
            if name == "animation_set" { changed |= active_set(ui, v); return; }
            // Texto opcional (alvo, acao, id): sem chave; vazio e "sem valor" e sai do arquivo. Gravar "" quebrava
            // a validacao (missing_target) e o jogo nem rodava.
            let text_opt = optional && kind(s) == "string" && s["enum"].is_null() && s["oneOf"].is_null() && !(name.ends_with("color") || name.starts_with("color_"));
            if optional && !text_opt {
                let mut b = on;
                if ui.add(Switch::new(&mut b, t)).changed() {
                    changed = true;
                    // Deslocamento de lente liga parado (0, 0); o padrao de vetor (1, 1) jogaria a imagem para fora.
                    if b { v.insert(name.clone(), if name == "lens_shift" { json!([0.0, 0.0]) } else { blank(s) }); } else { v.shift_remove(name); }
                }
                if !b { return; }
            }
            let mut x = v.get(name).filter(|x| !x.is_null()).cloned().unwrap_or(default);
            if field(ui, s, &mut x, name, owner, help, f) {
                if text_opt && x.as_str().is_some_and(|t| t.trim().is_empty()) { v.shift_remove(name); } else { v.insert(name.clone(), x); }
                changed = true;
            }
        });
    }
    if changed { drop_empty_text(root, schema, v); }
    changed
}
/// Camadas vistas (camera e reflexo do lugar): numeros de 0 a 31 separados por virgula; vazio = todas.
fn layer_list(ui: &mut Ui, v: &mut Map<String, Value>, owner: &str, help: &str) -> bool {
    row(ui, |ui| {
        let t = label("render_layers");
        name(ui, t).on_hover_text(format!("{t}\n{}", crate::engine::dica(help)));
        let k = egui::Id::new(("camadas-vistas", owner));
        let cur: Vec<u64> = v.get("render_layers").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_u64).collect()).unwrap_or_default();
        let mut txt: String = ui.data(|d| d.get_temp(k)).unwrap_or_else(|| cur.iter().map(u64::to_string).collect::<Vec<_>>().join(", "));
        let w = ui.available_width();
        let r = ui.add(line(&mut txt, w).hint_text("0, 2"));
        let mut ch = false;
        if r.changed() {
            let mut list: Vec<u64> = txt.split(',').filter_map(|x| x.trim().parse::<u64>().ok()).filter(|n| *n <= 31).collect();
            list.dedup();
            if list != cur { if list.is_empty() { v.shift_remove("render_layers"); } else { v.insert("render_layers".into(), json!(list)); } ch = true; }
        }
        if r.has_focus() { ui.data_mut(|d| d.insert_temp(k, txt)); } else { ui.data_mut(|d| d.remove::<String>(k)); }
        ch
    })
}
/// Campo opcional de texto vazio ("") sai do componente: no JSON, vazio e "sem valor" (None). Vale para os
/// alvos (follow, look_at, focus, look_action...); o validate recusa "" (missing_target).
fn drop_empty_text(root: &Value, schema: &Value, v: &mut Map<String, Value>) {
    for (name, prop) in schema["properties"].as_object().into_iter().flatten() {
        let (s, optional) = resolve(root, prop);
        if optional && kind(s) == "string" && v.get(name).and_then(Value::as_str).is_some_and(|t| t.trim().is_empty()) { v.shift_remove(name); }
    }
}
/// O mapa de blocos se pinta na cena; aqui aparece so o tamanho.
fn map_size(ui: &mut Ui, v: &Map<String, Value>) {
    let rows: Vec<&str> = v.get("map").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
    let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
    ui.label(RichText::new(format!("{w} × {} blocos", rows.len())).size(text::SMALL).color(color::TEXT_MUTED));
}
/// Texto do catalogo pela chave inteira, com o texto de reserva enquanto a chave nao existe.
fn txt<'a>(key: &str, pt: &'a str, en: &'a str) -> &'a str { NAMES.get(key).map_or(if crate::ds::texts::idioma() == 1 { en } else { pt }, |t| t.get()) }
/// Estilo de um item de tela (docs/SCREEN_KIT.md): os do projeto (styles/) primeiro, depois os da biblioteca, com o
/// nome na tela do proprio arquivo. Escolher um da biblioteca copia o arquivo (e a imagem e os temas que ele usa)
/// para styles/ do projeto, so o que falta; a copia do projeto nunca e trocada.
fn style_pick(ui: &mut Ui, v: &mut Map<String, Value>, owner: &str, f: &Files) -> bool {
    use forja_core::style;
    let lang = if crate::ds::texts::idioma() == 1 { "en" } else { "pt" };
    let (book, _) = style::Book::load(f.root);
    let fits = |s: &style::Style| s.for_items.is_empty() || s.for_items.iter().any(|x| x == owner);
    let mine = |k: &str| book.own.contains(k);
    let lib_tag = txt("estilo.da_biblioteca", "Da biblioteca", "From library");
    let mut keys: Vec<(String, String)> = vec![("".into(), txt("estilo.nenhum", "Sem estilo", "No style").into())];
    for own in [true, false] {
        for (k, st) in book.styles.iter().filter(|(k, st)| mine(k) == own && fits(st)) {
            let t = st.title(k, lang);
            keys.push((k.clone(), if own { t } else { format!("{t} · {lib_tag}") }));
        }
    }
    let mut pick = v.get("style").and_then(Value::as_str).unwrap_or("").to_string();
    // Estilo escrito a mao que nao esta na lista (outro item, nome errado): aparece como esta.
    if !pick.is_empty() && !keys.iter().any(|(k, _)| *k == pick) { keys.push((pick.clone(), pick.clone())); }
    let names: Vec<(&str, &str)> = keys.iter().map(|(k, t)| (k.as_str(), t.as_str())).collect();
    let err_id = egui::Id::new(("estilo-aviso", owner));
    if !Select::new(egui::Id::new((owner, "style")), &mut pick, &names).show(ui).changed() {
        if let Some(e) = ui.ctx().data(|d| d.get_temp::<String>(err_id)) { ui.label(RichText::new(e).size(text::SMALL).color(color::TEXT_MUTED)); }
        return false;
    }
    if pick.is_empty() { v.shift_remove("style"); return true; }
    if !f.root.as_os_str().is_empty() && !mine(&pick) {
        match style::install(f.root, &pick) {
            Ok(r) if !r.created.is_empty() => { ui.ctx().data_mut(|d| d.insert_temp(err_id, crate::ds::texts::preencher(txt("estilo.copiado", "{nome} copiado para styles/", "{nome} copied to styles/"), &[("nome", &r.name)]))); }
            Ok(_) => ui.ctx().data_mut(|d| d.remove::<String>(err_id)),
            Err(e) => { ui.ctx().data_mut(|d| d.insert_temp(err_id, e)); return false; }
        }
    }
    v.insert("style".into(), json!(pick));
    true
}
/// Escolha da animacao pelo nome: do arquivo do modelo, ou da lista do sprite.
fn clips(ui: &mut Ui, v: &mut Map<String, Value>, owner: &str, f: &Files) -> bool {
    let all: Vec<String> = match owner {
        "model" => {
            // Do modelo, de animations_from e dos conjuntos, sem repetir.
            let files = v["path"].as_str().into_iter().chain(v.get("animations_from").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str))
                .chain(v.get("animation_sets").and_then(Value::as_object).into_iter().flat_map(|m| m.values()).filter_map(Value::as_str));
            let mut all: Vec<String> = vec![];
            for p in files { for n in clip_names(&f.root.join(p)) { if !all.contains(&n) { all.push(n); } } }
            all
        }
        _ => v.get("animations").and_then(Value::as_array).into_iter().flatten().filter_map(|a| Some(a["name"].as_str()?.to_string())).collect(),
    };
    let none = label("sem_animacao");
    // Cenas antigas guardam o numero: mostra o nome dele.
    let cur = v.get("animation").and_then(|x| x.as_str().map(Into::into).or_else(|| x.as_u64().map(|n| n.to_string()))).map(|c: String| if all.contains(&c) { c } else { c.parse().ok().and_then(|n: usize| all.get(n).cloned()).unwrap_or(c) });
    let names: Vec<(&str, &str)> = std::iter::once(("", none)).chain(all.iter().map(|a| (a.as_str(), a.as_str()))).collect();
    let mut pick = cur.unwrap_or_default();
    let ch = Select::new(egui::Id::new((owner, "animation")), &mut pick, &names).show(ui).changed();
    if ch { if pick.is_empty() { v.shift_remove("animation"); } else { v.insert("animation".into(), json!(pick)); } }
    ch
}
/// Conjunto de animacao ativo: um dos nomes de animation_sets, ou nenhum.
fn active_set(ui: &mut Ui, v: &mut Map<String, Value>) -> bool {
    let all: Vec<String> = v.get("animation_sets").and_then(Value::as_object).map(|m| m.keys().cloned().collect()).unwrap_or_default();
    let names: Vec<(&str, &str)> = std::iter::once(("", option("sem_conjunto"))).chain(all.iter().map(|a| (a.as_str(), a.as_str()))).collect();
    let mut pick = v.get("animation_set").and_then(Value::as_str).unwrap_or("").to_string();
    let ch = Select::new(egui::Id::new("animation_set"), &mut pick, &names).show(ui).changed();
    if ch { if pick.is_empty() { v.shift_remove("animation_set"); } else { v.insert("animation_set".into(), json!(pick)); } }
    ch
}
/// Lista de textos: arquivos (animations_from), moldes (templates) ou texto livre.
fn strings(ui: &mut Ui, v: &mut Map<String, Value>, name: &str, f: &Files) -> bool {
    use crate::ds::texts::{comum, hier, insp};
    let mut a: Vec<String> = v.get(name).and_then(Value::as_array).into_iter().flatten().filter_map(|x| x.as_str().map(Into::into)).collect();
    let (mut ch, mut gone) = (false, None);
    row(ui, |ui| ui.label(RichText::new(format!("{} ({})", label(name), a.len())).size(text::SMALL).color(color::TEXT_SECONDARY)));
    let exts: &[&str] = if name == "animations_from" { &["glb", "gltf"] } else { &[] };
    let objects = name == "templates";
    for (i, x) in a.iter_mut().enumerate() {
        ui.push_id((name, i), |ui| row(ui, |ui| {
            let w = (ui.available_width() - size::CONTROL_MD - space::S8).max(50.0);
            if objects || !exts.is_empty() {
                let list = || -> Vec<String> {
                    if objects { f.objects.iter().map(|o| o.id.clone()).collect() } else { f.files.iter().filter(|p| exts.iter().any(|e| p.rsplit_once('.').is_some_and(|(_, x)| x == *e))).cloned().collect() }
                };
                ch |= Picker::new(egui::Id::new((name, i)), x, list).placeholder(comum::ESCOLHER.get()).empty(if objects { insp::NENHUM_OBJETO.get() } else { insp::NENHUM_ARQUIVO.get() })
                    .no_match(insp::SEM_RESULTADO.get()).hint(if objects { hier::BUSCAR.get() } else { insp::BUSCAR_ARQUIVO.get() }).file(!objects).width(w).show(ui).changed();
            } else {
                ch |= ui.add(line(x, w)).changed();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| if ui.add(icon_button(icons::CLOSE, "Remover da lista")).clicked() { gone = Some(i); });
        }));
    }
    if let Some(i) = gone { a.remove(i); ch = true; }
    if ui.button((icon(ph::PLUS), "Adicionar")).clicked() { a.push(String::new()); ch = true; }
    if ch { if a.is_empty() { v.shift_remove(name); } else { v.insert(name.into(), json!(a)); } }
    ch
}
/// Le os nomes uma vez por versao do arquivo: o inspetor passa aqui a cada quadro.
fn clip_names(p: &std::path::Path) -> Vec<String> {
    type Seen = std::collections::HashMap<std::path::PathBuf, (Option<std::time::SystemTime>, Vec<String>)>;
    static SEEN: LazyLock<std::sync::Mutex<Seen>> = LazyLock::new(Default::default);
    let when = std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let mut s = SEEN.lock().unwrap();
    let e = s.entry(p.into()).or_default();
    if when.is_none() || e.0 != when { *e = (when, forja_core::glb::animations(p).unwrap_or_default()); }
    e.1.clone()
}
/// Objeto com campos proprios dentro de um componente (o blend tree de um estado do animator). Opcional:
/// uma chave liga e desliga; ligado, nasce com os campos obrigatorios vazios e mostra os campos um nivel para dentro.
#[allow(clippy::too_many_arguments)]
fn group(ui: &mut Ui, root: &Value, s: &Value, v: &mut Map<String, Value>, name: &str, owner: &str, optional: bool, f: &Files) -> bool {
    let t = if anim(owner) { anim_label(name, "object") } else { label(name) };
    let mut ch = false;
    let mut on = v.get(name).is_some_and(Value::is_object);
    row(ui, |ui| {
        self::name(ui, t);
        if optional && ui.add(Switch::new(&mut on, t)).changed() {
            ch = true;
            if on {
                let req: Map<String, Value> = s["required"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|k| {
                    let (p, _) = resolve(root, &s["properties"][k]);
                    (k.to_string(), match kind(p) { "array" => json!([]), "object" => json!({}), _ => blank(p) })
                }).collect();
                v.insert(name.into(), Value::Object(req));
            } else { v.shift_remove(name); }
        }
    });
    if let Some(m) = v.get_mut(name).and_then(Value::as_object_mut) {
        let inner = child_owner(owner, name);
        egui::Frame::new().inner_margin(egui::Margin { left: space::S12 as i8, ..Default::default() }).show(ui, |ui| ch |= fields(ui, root, s, m, &inner, f));
    }
    ch
}
fn blank(s: &Value) -> Value {
    match kind(s) { "number" => json!(10.0), "integer" => json!(0), "boolean" => json!(true), "array" => json!(vec![1.0; s["minItems"].as_u64().unwrap_or(3) as usize]),
        _ => s["enum"][0].as_str().map(|e| json!(e)).unwrap_or(json!("")) }
}

/// Numero no jeito do Brasa (virgula, unidade em cinza). Casas conforme o tamanho: 100000 lux sem
/// casas, 0,35 com duas.
fn number(ui: &mut Ui, x: &mut Value, speed: f64, int: bool, w: f32, unit: Option<&str>) -> bool {
    let mut n = x.as_f64().unwrap_or(0.0);
    // O esquema guarda f32; sem arredondar apareceria 0.30000001.
    n = (n * 1e4).round() / 1e4;
    let decimals = if int || n.abs() >= 100.0 { 0 } else if n.abs() >= 10.0 { 1 } else { 2 };
    let mut d = NumberField::new(&mut n).speed(speed).decimals(decimals).width(w);
    if int { d = d.range(0.0..=f64::MAX); }
    if let Some(u) = unit { d = d.unit(u); }
    let ch = d.show(ui).changed();
    if ch { *x = if int { json!(n.max(0.0) as u64) } else { json!(n) }; }
    ch
}
/// Unidade e faixa a partir da descricao do campo no esquema ("Segundos ate...", "em graus",
/// "0 = parada, 1 = apaga"). Assim um campo novo na engine ja chega com a unidade certa.
fn measure(name: &str, help: &str) -> (Option<&'static str>, bool) {
    let h = help.to_lowercase();
    // Portuguese and English: the descriptions moved to English on 2026-12-18 (`unidades_do_esquema` checks both).
    let has = |a: &[&str]| a.iter().any(|w| h.contains(w));
    // Metros como palavra: "parameters" nao e medida (animator).
    // "per meter" e densidade (neblina), nao distancia.
    let meters = !has(&["per meter", "por metro"]) && h.split(|c: char| !c.is_alphanumeric()).any(|w| matches!(w, "metro" | "metros" | "meter" | "meters"));
    // "second axis" e o segundo eixo do blend tree, nao segundos.
    let seconds = has(&["segundo", "second"]) && !has(&["por segundo", "per second", "second axis", "segundo eixo"]);
    let unit = if has(&["metros por segundo", "meters per second"]) { Some("m/s") }
        else if seconds { Some("s") }
        else if has(&["graus", "degree"]) { Some("°") } else if meters { Some("m") } else { None };
    let unit_range = (has(&["0 a 1", "0 to 1"]) || (h.contains("0 =") && h.contains("1 ="))) && !h.contains("2 =") && !h.contains("10 =");
    (unit, unit.is_none() && (unit_range || matches!(name, "metallic" | "roughness" | "volume")))
}
/// X, Y e Z em campos iguais, com a letra dentro, na cor do eixo.
pub fn vector(ui: &mut Ui, x: &mut Value, speed: f64) -> bool {
    let Some(a) = x.as_array_mut() else { return false };
    let n = a.len().max(1) as f32;
    let w = ((ui.available_width() - (n - 1.0) * space::S4) / n).clamp(40.0, 96.0);
    ui.spacing_mut().item_spacing.x = space::S4;
    let mut ch = false;
    for (i, v) in a.iter_mut().enumerate() {
        let mut k = (v.as_f64().unwrap_or(0.0) * 1e4).round() / 1e4;
        let decimals = if k.abs() >= 100.0 { 1 } else { 2 };
        ui.push_id(i, |ui| if NumberField::new(&mut k).speed(speed).decimals(decimals).width(w).prefix(["X", "Y", "Z"][i.min(2)], color::AXIS[i.min(2)]).show(ui).changed() { *v = json!(k); ch = true; });
    }
    ch
}

#[allow(clippy::too_many_arguments)]
fn field(ui: &mut Ui, s: &Value, x: &mut Value, name: &str, owner: &str, help: &str, f: &Files) -> bool {
    let w = ui.available_width();
    if let Some(opts) = s["enum"].as_array().cloned().or_else(|| s["oneOf"].as_array().map(|o| o.iter().map(|c| c["const"].clone()).collect())) {
        // "point" e Lampada na luz e Ponto na forma das particulas.
        let named: Vec<(&str, &str)> = opts.iter().filter_map(Value::as_str).map(|o| (o, if owner == "particles" && o == "point" { option("point_forma") } else if anim(owner) { anim_option(o) } else { option(o) })).collect();
        let mut cur = x.as_str().unwrap_or("").to_string();
        let ch = Select::new(egui::Id::new((owner, name)), &mut cur, &named).width(w).show(ui).changed();
        if ch { *x = json!(cur); }
        return ch;
    }
    match kind(s) {
        "boolean" => { let mut b = x.as_bool().unwrap_or(false); let ch = ui.add(Switch::new(&mut b, label(name))).changed(); *x = json!(b); ch }
        "number" => {
            let (unit, unit_range) = measure(name, help);
            if unit_range {
                let mut n = (x.as_f64().unwrap_or(0.0) * 1e4).round() / 1e4;
                let ch = Slider::new(&mut n, 0.0..=1.0).step(0.05).show(ui).changed();
                if ch { *x = json!(n); }
                return ch;
            }
            let big = x.as_f64().unwrap_or(0.0).abs();
            number(ui, x, if big > 1000.0 { big * 0.01 } else if big > 20.0 { 0.5 } else { 0.02 }, false, w, unit)
        }
        "integer" => number(ui, x, 0.1, true, w, None),
        "array" => vector(ui, x, if name == "offset" || (name == "size" && owner == "button" || owner == "bar") { 1.0 } else { 0.05 }),
        // color, sky_color, fog_color e tambem color_mid e color_end das particulas.
        _ if name.ends_with("color") || name.starts_with("color_") => color(ui, x),
        _ => {
            let exts: &[&str] = match (owner, name) {
                ("script", "path") => &["rhai"], ("shader", "path") => &["wgsl"], ("model", "path") => &["glb", "gltf"], ("audio", "path") => &["ogg", "wav"], (_, "image" | "texture") | ("terrain", "heightmap" | "splatmap") | ("scatter", "mask_image") => &["png", "jpg", "jpeg"], ("levels", "model") => &["glb", "gltf"], _ => &[],
            };
            // No animator, "to" e "from" sao estados, nao objetos da cena.
            let objects = !anim(owner) && matches!(name, "follow" | "object" | "to" | "of" | "look_at" | "focus" | "target");
            if objects || !exts.is_empty() {
                use crate::ds::texts::{comum, hier, insp};
                let mut cur = x.as_str().unwrap_or("").to_string();
                // So roda com a lista aberta.
                let list = || -> Vec<String> {
                    if name == "object" { f.kids.to_vec() }
                    else if objects { f.objects.iter().map(|o| o.id.clone()).collect() }
                    else { f.files.iter().filter(|p| exts.iter().any(|e| p.rsplit_once('.').is_some_and(|(_, x)| x == *e))).cloned().collect() }
                };
                let empty = if name == "object" { insp::RODAS_DICA.get() } else if objects { insp::NENHUM_OBJETO.get() } else { insp::NENHUM_ARQUIVO.get() };
                let ch = Picker::new(egui::Id::new((owner, name)), &mut cur, list).placeholder(comum::ESCOLHER.get()).empty(empty).no_match(insp::SEM_RESULTADO.get())
                    .hint(if objects { hier::BUSCAR.get() } else { insp::BUSCAR_ARQUIVO.get() }).file(!objects).width(w).show(ui).changed();
                if ch { *x = json!(cur); }
                return ch;
            }
            let mut t = x.as_str().unwrap_or("").to_string();
            let ch = ui.add(line(&mut t, w)).changed();
            if ch { *x = json!(t); }
            ch
        }
    }
}
fn color(ui: &mut Ui, x: &mut Value) -> bool {
    let mut hex = x.as_str().unwrap_or("").to_string();
    let ch = ColorField::new(&mut hex).show(ui).changed();
    if ch { *x = json!(hex); }
    ch
}
/// Parametros livres do script. Numero, texto e verdadeiro/falso; listas so pela IA ou pelo arquivo.
/// `texts`: so textos (Some), escolhidos entre os arquivos com estas extensoes quando a lista nao e vazia.
fn params(ui: &mut Ui, v: &mut Map<String, Value>, name: &str, texts: Option<&[&str]>, f: &Files) -> bool {
    let mut ch = false;
    let mut m = v.get(name).and_then(Value::as_object).cloned().unwrap_or_default();
    if !m.is_empty() { row(ui, |ui| ui.label(RichText::new(label(name)).size(text::SMALL).color(color::TEXT_MUTED))); }
    let mut gone = None;
    for (k, x) in m.iter_mut() {
        row(ui, |ui| {
            self::name(ui, k).on_hover_text(k.as_str());
            let w = (ui.available_width() - size::CONTROL_MD - space::S8).max(50.0);
            match x {
                Value::Number(_) => ch |= number(ui, x, 0.05, false, w, None),
                Value::Bool(b) => ch |= ui.add(Switch::new(b, k)).changed(),
                Value::String(s) if texts.is_some_and(|e| !e.is_empty()) => {
                    use crate::ds::texts::{comum, insp};
                    let exts = texts.unwrap_or_default();
                    let list = || -> Vec<String> { f.files.iter().filter(|p| exts.iter().any(|e| p.rsplit_once('.').is_some_and(|(_, x)| x == *e))).cloned().collect() };
                    ch |= Picker::new(egui::Id::new((name, k.as_str())), s, list).placeholder(comum::ESCOLHER.get()).empty(insp::NENHUM_ARQUIVO.get()).no_match(insp::SEM_RESULTADO.get())
                        .hint(insp::BUSCAR_ARQUIVO.get()).file(true).width(w).show(ui).changed();
                }
                Value::String(s) => ch |= ui.add(line(s, w)).changed(),
                o => { ui.label(RichText::new(o.to_string()).small().color(color::TEXT_SECONDARY)).on_hover_text("Listas só podem ser editadas pela IA ou no arquivo."); }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| if ui.add(icon_button(icons::CLOSE, "Remover parâmetro")).clicked() { gone = Some(k.clone()); });
        });
    }
    if let Some(k) = gone { m.shift_remove(&k); ch = true; }
    let id = ui.id().with("novo-parametro");
    row(ui, |ui| {
        let mut t: String = ui.data(|d| d.get_temp(id)).unwrap_or_default();
        let w = ui.available_width() - size::CONTROL_MD - space::S12;
        ui.add(line(&mut t, w).hint_text("Novo parâmetro"));
        let ok = !t.is_empty() && !m.contains_key(&t) && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        let kinds = if texts.is_some() { vec![("Adicionar", json!(""))] } else { vec![("Adicionar número", json!(1.0)), ("Adicionar texto", json!("")), ("Adicionar sim/não", json!(true))] };
        ui.add_enabled_ui(ok, |ui| ui.menu_button(icon(ph::PLUS), |ui| for (n, x) in &kinds {
            if ui.button(*n).clicked() { m.insert(std::mem::take(&mut t), x.clone()); ch = true; }
        }));
        ui.data_mut(|d| d.insert_temp(id, t));
    });
    if ch { v.insert(name.into(), Value::Object(m)); }
    ch
}

static SETTINGS: LazyLock<Value> = LazyLock::new(crate::engine::schema::<forja_core::SceneSettings>);
pub fn settings(ui: &mut Ui, v: &mut Map<String, Value>) -> bool { fields(ui, &SETTINGS, &SETTINGS, v, "settings", &Files { files: &[], objects: &[], kids: &[], root: std::path::Path::new(""), scene: "", id: "" }) }

pub fn dot(c: &forja_core::Components) -> Color32 {
    if c.camera.is_some() { color::INFO } else if c.light.is_some() { color::WARNING } else if c.text.is_some() || c.button.is_some() || c.joystick.is_some() || c.bar.is_some() { color::AI }
    else if c.script.is_some() { color::ACCENT } else if c.mesh.is_some() || c.model.is_some() || c.sprite.is_some() || c.tilemap.is_some() { color::SUCCESS } else { color::TEXT_SECONDARY }
}

/// Painel da direita: detalhes do objeto selecionado, ou da cena quando nada esta selecionado.
pub fn inspect(ui: &mut egui::Ui, ed: &mut Ed) {
    if ed.doc.is_none() { return; }
    ui.add_space(space::S6);
    ui.style_mut().drag_value_text_style = egui::TextStyle::Monospace;
    let note = |ui: &mut Ui, t: &str| { ui.label(RichText::new(t).size(text::SMALL).color(color::WARNING)); ui.add_space(space::S8); };
    if ed.live.elsewhere { note(ui, crate::ds::texts::ao_vivo::OUTRA_CENA.get()); }
    let born = ed.born().is_some();
    if born {
        note(ui, crate::ds::texts::ao_vivo::CRIADO_AVISO.get());
        if ui.button(crate::ds::texts::ao_vivo::VER_MOLDE).clicked() { ed.selected = ed.selected.take().and_then(|s| s.split('#').next().map(Into::into)); return; }
    }
    let d = ed.doc.as_ref().unwrap();
    let Some(o) = ed.object().or(ed.born()).cloned() else {
        row(ui, |ui| section(ui, "Cena"));
        ui.label(RichText::new("Selecione um objeto para ver os detalhes dele.").size(text::SMALL).color(color::TEXT_MUTED));
        ui.add_space(space::S8);
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut v = json!(d.scene.settings);
        let mut ch = false;
        ch |= settings(ui, v.as_object_mut().unwrap());
        if ch { match serde_json::from_value(v) { Ok(s) => ed.edit(|x| x.settings = s), Err(e) => ed.say(Level::Error, e.to_string()) } }
        super::light::painel(ui, ed, forja_runtime::bake::headless);
        return;
    };
    let root = d.root.clone();
    let children: Vec<&GameObject> = d.scene.objects.iter().filter(|c| c.parent.as_ref() == Some(&o.id)).collect();
    let kids: Vec<String> = children.iter().map(|c| c.id.clone()).collect();
    let mut v = json!(o);
    let pose = ed.live.pose.as_ref().filter(|p| p.0 == o.id).map(|p| p.1);
    let mut nudges = vec![];
    let (mut ch, mut rename) = (false, None);
    // Copia de molde (U1): barra, campos mudados e pedidos de aplicar ou reverter. So recalcula quando algo muda.
    let copy = if born { None } else { super::prefab::info(ui.ctx(), d, &o).map(std::sync::Arc::new) };
    ui.ctx().data_mut(|m| if let Some(i) = &copy { m.insert_temp(copy_id(), i.clone()); } else { m.remove::<std::sync::Arc<super::prefab::Info>>(copy_id()); });
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| ui.add_enabled_ui(!born, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        // Parte de copia de molde: mostra so o nome dela, sem editar; o nome vem do molde (Caio, 18/12).
        let part = copy.as_ref().is_some_and(|i| i.root != o.id) && super::prefab::is_part(&d.scene, &o.id);
        if part { row(ui, |ui| {
            let w = ui.available_width();
            let mut t = o.id.rsplit('/').next().unwrap_or(&o.id).to_string();
            let root = copy.as_ref().map_or("", |i| i.root.as_str());
            ui.add_enabled(false, line(&mut t, w).font(egui::FontId::proportional(text::BODY))).on_disabled_hover_text(crate::ds::texts::preencher(crate::ds::texts::molde::NOME_DO_MOLDE, &[("copia", &root)]));
        }); } else { row(ui, |ui| {
            let k = egui::Id::new(("nome", &o.id));
            let mut t: String = ui.data(|d| d.get_temp(k)).unwrap_or_else(|| o.id.clone());
            let w = ui.available_width();
            let r = ui.add(line(&mut t, w).font(egui::FontId::proportional(text::BODY)));
            if r.lost_focus() && t != o.id { rename = Some(t.trim().to_string()); ui.data_mut(|d| d.remove::<String>(k)); } else { ui.data_mut(|d| d.insert_temp(k, t)); }
        }); }
        row(ui, |ui| {
            name(ui, "Etiquetas");
            let k = egui::Id::new(("tags", &o.id));
            let mut t: String = ui.data(|d| d.get_temp(k)).unwrap_or_else(|| o.tags.join(", "));
            let w = ui.available_width();
            let r = ui.add(line(&mut t, w).hint_text("moeda, inimigo")).on_hover_text("Separe por vírgula. Os scripts acham grupos com find_tag.");
            if r.changed() { v["tags"] = json!(t.split(',').map(str::trim).filter(|s| !s.is_empty()).collect::<Vec<_>>()); ch = true; }
            if r.has_focus() { ui.data_mut(|d| d.insert_temp(k, t)); } else { ui.data_mut(|d| d.remove::<String>(k)); }
        });
        // O molde escondido antigo (objeto inativo) nao vale dentro de uma copia de molde em arquivo.
        if copy.is_none() { row(ui, |ui| {
            let tip = format!("Não aparece no jogo. Scripts criam cópias com create(\"{}\", x, y, z).", o.id);
            name(ui, "Molde").on_hover_text(&tip);
            let mut m = !o.active;
            if ui.add(Switch::new(&mut m, "Molde")).on_hover_text(tip).changed() { v["active"] = json!(!m); ch = true; }
        }); }
        // Sombra e camada de render do objeto (port de outra engine): valem para a malha e as partes do modelo.
        row(ui, |ui| {
            let t = label("cast_shadows");
            let tip = crate::engine::dica(OBJ_CAST_SHADOWS);
            name(ui, t).on_hover_text(tip);
            let mut b = o.cast_shadows;
            if ui.add(Switch::new(&mut b, t)).on_hover_text(tip).changed() { if b { v.as_object_mut().unwrap().shift_remove("cast_shadows"); } else { v["cast_shadows"] = json!(false); } ch = true; }
        });
        row(ui, |ui| {
            let t = label("render_layer");
            let tip = crate::engine::dica(OBJ_RENDER_LAYER);
            name(ui, t).on_hover_text(tip);
            let mut x = json!(o.render_layer);
            let w = ui.available_width();
            if number(ui, &mut x, 0.1, true, w, None) {
                let n = x.as_f64().unwrap_or(0.0).round().clamp(0.0, 31.0) as u64;
                if n == 0 { v.as_object_mut().unwrap().shift_remove("render_layer"); } else { v["render_layer"] = json!(n); }
                ch = true;
            }
        });
        ui.add_space(space::S8);
        if let Some(i) = &copy { super::prefab::bar(ui, i); }
        folding(ui, "transform", ph::ARROWS_OUT_CARDINAL, "Transformação", |_| {});
        unfold(ui, "transform", |ui| for (at, (k, n, s, def)) in [("position", "Posição", 0.05, [0.0; 3]), ("rotation", "Rotação", 1.0, [0.0; 3]), ("scale", "Escala", 0.02, [1.0; 3])].into_iter().enumerate() {
            row(ui, |ui| {
                let ptr = format!("/{k}");
                let tip = match &copy { Some(i) if i.is_changed(&ptr) => { let r = name_strong(ui, n); super::prefab::field(ui, &r, i, &ptr); r } _ => name(ui, n) };
                let saved = v.get(k).cloned().unwrap_or(json!(def));
                // Jogando, aparece o valor vivo. So o eixo mexido vai para a cena; os outros continuam com o jogo.
                let now = pose.map_or(saved.clone(), |p| json!(p[at].map(|n| (n as f64 * 1e4).round() / 1e4)));
                if pose.is_some() { tip.on_hover_text(crate::ds::texts::ao_vivo::VALOR_VIVO_DICA); }
                let mut x = now.clone();
                if vector(ui, &mut x, s) {
                    if k == "scale" { for n in x.as_array_mut().into_iter().flatten() { *n = json!(n.as_f64().unwrap_or(1.0).max(0.001)); } }
                    if pose.is_some() {
                        let mut keep = saved;
                        for i in 0..3 { if x[i] != now[i] { nudges.push(Act::Nudge(o.id.clone(), k, i, x[i].as_f64().unwrap_or(0.0) as f32)); } else { x[i] = keep[i].take(); } }
                    }
                    v[k] = x;
                    ch = true;
                }
            });
        });
        let comps = v["components"].as_object_mut().unwrap();
        ch |= components(ui, comps, &Files { files: &d.files, objects: &d.scene.objects, kids: &kids, root: &root, scene: &d.name, id: &o.id });
        if ui.ctx().data_mut(|m| m.remove_temp::<bool>(probe_click())).is_some() { nudges.push(Act::Probe(o.id.clone())); }
        if let Some(i) = &copy { super::prefab::removed(ui, i, comps); }
        ui.painter().hline(ui.clip_rect().x_range(), ui.cursor().top(), egui::Stroke::new(1.0, color::BORDER_SUBTLE));
        ui.add_space(space::S12);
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
    ed.acts.extend(nudges);
    if let Some(n) = rename && let Err(e) = rename_object(ed, &o.id, &n) { ed.say(Level::Error, e); }
    if let Some(i) = &copy && let Some(a) = super::prefab::take_ask(ui.ctx()) { super::prefab::run(ed, &o.id, a, i); }
}

#[cfg(test)]
mod particles_library {
    use super::*;
    /// Escolher da biblioteca copia o arquivo para particles/ do projeto uma vez so e nao apaga a copia editada.
    #[test]
    fn escolher_copia_para_o_projeto() {
        let _g = super::super::effects::tests::PROJETO.lock().unwrap_or_else(|e| e.into_inner());
        let root = std::env::temp_dir().join(format!("forja-part-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        forja_core::ops::create_project(&root, "Meu Jogo", "com.teste.part").unwrap();
        let file = root.join("particles/sparkle.particles.json");
        assert!(!file.exists(), "projeto novo sem efeito nao ganha arquivo");
        install_particles(&root, "sparkle").unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), forja_core::particles::library_file("sparkle").unwrap());
        assert!(forja_core::particles::project_names().contains(&"sparkle".to_string()), "vale na hora");
        std::fs::write(&file, std::fs::read_to_string(&file).unwrap().replacen("\"layers\"", "\"aliases\": [\"meu\"], \"layers\"", 1)).ok();
        let edited = std::fs::read_to_string(&file).unwrap();
        install_particles(&root, "sparkle").unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), edited, "a copia do projeto nao e trocada");
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod materials_gallery {
    use super::*;
    fn project(tag: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("forja-mat-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        forja_core::ops::create_project(&root, "Mat", "com.teste.mat").unwrap();
        root
    }
    /// Aplicar copia o preset e a textura so uma vez e preenche o mesh; Nenhum tira tudo; voltar ao JSON antigo
    /// (o desfazer guarda o mesh inteiro) da exatamente os valores de antes.
    #[test]
    fn aplicar_e_tirar() {
        let root = project("aplicar");
        assert!(!root.join("materials").exists(), "projeto novo sem material nao ganha arquivo");
        let before = json!({"shape": "box", "color": "#c9ced8"});
        let mut m = before.as_object().unwrap().clone();
        apply_material(&root, &mut m, "grass").unwrap();
        assert_eq!(m["material"], json!("grass"));
        assert!(root.join("materials/grass.material.json").exists());
        let tex = m["texture"].as_str().unwrap().to_string();
        assert!(root.join(&tex).exists(), "textura copiada para o projeto: {tex}");
        let mesh: forja_core::Mesh = serde_json::from_value(Value::Object(m.clone())).unwrap();
        let (_, p) = forja_core::material_lib::find(&root, "grass").unwrap();
        assert!(forja_core::material_lib::mesh_matches(&mesh, &p.material), "acabou de aplicar: nao e Personalizado");
        apply_material(&root, &mut m, "gold").unwrap();
        assert_eq!(m["material"], json!("gold"));
        assert!(m.get("texture").is_none(), "ouro nao tem textura: a da grama saiu");
        apply_material(&root, &mut m, "").unwrap();
        assert!(MAT_FIELDS.iter().all(|k| !m.contains_key(*k)));
        assert_eq!(m["shape"], json!("box"));
        assert!(apply_material(&root, &mut m, "ourro").unwrap_err().contains("gold"), "nome errado sugere o parecido");
        let _ = std::fs::remove_dir_all(&root);
    }
    /// Foto do inspetor da Forma 3D com a galeria (FORJA_FOTOS).
    #[test]
    fn fotos_da_galeria_de_materiais() {
        let Some(dir) = crate::ds::photo::pasta() else { return };
        let root = project("foto");
        let mut m = json!({"shape": "sphere"}).as_object().unwrap().clone();
        apply_material(&root, &mut m, "gold").unwrap();
        m.insert("roughness".into(), json!(0.9));
        let mut v = Value::Object(m);
        let schema = resolve(&SCHEMA, &SCHEMA["properties"]["mesh"]).0.clone();
        let img = crate::ds::photo::foto(320.0, 900.0, 6, |ui| { mesh(ui, &schema, &mut v, &Files { files: &[], objects: &[], kids: &[], root: &root, scene: "", id: "" }); });
        crate::ds::photo::gravar(&img, &dir.join("inspetor-material.png"));
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod empty_targets {
    use super::*;
    /// Alvo vazio no inspetor sai do JSON (None), em vez de gravar "" e quebrar a validacao.
    #[test]
    fn empty_target_leaves_the_json() {
        let s = &SCHEMA["properties"]["camera_rig"];
        let (s, _) = resolve(&SCHEMA, s);
        let mut v = json!({"follow": "carro", "look_at": "", "look_action": " ", "focus": ""}).as_object().unwrap().clone();
        drop_empty_text(&SCHEMA, s, &mut v);
        assert_eq!(Value::Object(v), json!({"follow": "carro"}));
        let (cam, _) = resolve(&SCHEMA, &SCHEMA["properties"]["camera"]);
        let mut c = json!({"follow": "", "fov": 70.0}).as_object().unwrap().clone();
        drop_empty_text(&SCHEMA, cam, &mut c);
        assert_eq!(Value::Object(c), json!({"fov": 70.0}));
    }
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
    /// Particulas com estilo: a tela mostra os valores do estilo, mudar um campo grava so ele, e trocar
    /// o estilo troca o efeito inteiro.
    #[test]
    fn particulas_gravam_so_o_que_difere_do_estilo() {
        let all = |v: Value| { let p: forja_core::Particles = serde_json::from_value(v).unwrap(); match forja_core::Particles::serialize(&p, serde_json::value::Serializer) { Ok(Value::Object(m)) => m, _ => panic!() } };
        let fire = all(json!({"preset": "fire"}));
        assert_eq!(fire["rate"], json!(forja_core::particles::preset("fire").unwrap().layers[0].rate), "campo fora do arquivo mostra o do estilo");
        let mut m = fire.clone();
        m.insert("size".into(), json!(0.5));
        assert_eq!(particles_saved(Some(json!("fire")), m), Some(json!({"preset": "fire", "size": 0.5})));
        let mut m = all(json!({"preset": "fire", "size": 0.5}));
        m.insert("preset".into(), json!("rain"));
        assert_eq!(particles_saved(Some(json!("fire")), m), Some(json!({"preset": "rain"})), "aplicar estilo troca tudo");
    }
    /// Fotos sem janela dos inspetores de efeito (UI_AUDIT §3): estilo primeiro, Avancado aberto.
    /// `FORJA_FOTOS=pasta cargo test -p forja_editor fotos_dos_efeitos`
    #[test]
    fn fotos_dos_efeitos() {
        let Some(dir) = crate::ds::photo::pasta() else { return };
        let f = Files { files: &[], objects: &[], kids: &[], root: std::path::Path::new(""), scene: "", id: "" };
        for (nome, v) in [("visual", json!({"visual": {"preset": "por_do_sol", "saturation": 1.4}})), ("particulas", json!({"particles": {"preset": "fire", "size": 0.5}}))] {
            let mut comps = v.as_object().unwrap().clone();
            let img = crate::ds::photo::foto(320.0, 640.0, 6, |ui| {
                for id in ["visual-avancado", "particulas-avancado"] { egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), ui.make_persistent_id(id), true).store(ui.ctx()); }
                components(ui, &mut comps, &f);
            });
            crate::ds::photo::gravar(&img, &dir.join(format!("inspetor-{nome}.png")));
        }
    }
    /// Unit of every field in the schema, taken while the descriptions were still in Portuguese (2026-12-18): the
    /// move to English cannot drop an "s", "m" or "°". A field that gains or changes a unit on purpose: run with
    /// FORJA_UNIDADES=1 to rewrite `schema_units.txt` and review the diff.
    #[test]
    fn unidades_do_esquema() {
        let mut got = vec![];
        for (nome, s) in [("components", &*SCHEMA), ("settings", &*SETTINGS)] {
            let defs = s["$defs"].as_object().into_iter().flatten().map(|(k, v)| (k.as_str(), v));
            for (def, d) in defs.chain([(nome, s)]) {
                for (name, p) in d["properties"].as_object().into_iter().flatten() {
                    let Some(h) = p["description"].as_str() else { continue };
                    let (u, r) = measure(name, h);
                    if u.is_some() || r { got.push(format!("{def}.{name} {}", u.unwrap_or("0-1"))); }
                }
            }
        }
        got.sort();
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/src/panels/schema_units.txt");
        if std::env::var_os("FORJA_UNIDADES").is_some() { std::fs::write(file, got.join("\n") + "\n").unwrap(); }
        let want: Vec<&str> = include_str!("schema_units.txt").lines().collect();
        assert!(got.len() > 30, "{got:?}");
        assert_eq!(got, want, "a unidade de algum campo mudou: confira a descricao no forja_core");
    }
    #[test]
    fn unidade_e_faixa_vem_da_descricao() {
        // A descricao de verdade, do esquema: se alguem mudar o texto no core, o teste avisa.
        let of = |name: &str| {
            let help = SCHEMA["properties"].as_object().unwrap().values().find_map(|p| resolve(&SCHEMA, p).0["properties"][name]["description"].as_str()).unwrap_or("");
            measure(name, help)
        };
        assert_eq!(of("flicker_amount"), (None, true), "0 = parada, 1 = apaga: barra");
        assert_eq!(of("bounce"), (None, true));
        assert_eq!(of("smooth"), (Some("s"), false), "segundos: numero com s, mesmo com 0 = e 1 =");
        assert_eq!(of("max_slope"), (Some("°"), false));
        assert_eq!(of("speed"), (Some("m/s"), false));
        assert_eq!(of("intensity"), (None, false), "lux e lumens: numero livre");
    }
    #[test]
    fn every_field_has_a_name() {
        // Junta todos os que faltam, para o catalogo (Lara) receber a lista inteira de uma vez.
        fn check(root: &Value, s: &Value, out: &mut std::collections::BTreeSet<String>) {
            for (k, p) in s["properties"].as_object().into_iter().flatten() {
                if label(k) == k { out.insert(k.clone()); }
                let (r, _) = resolve(root, p);
                if kind(r) == "array" { let (i, _) = resolve(root, &r["items"]); if kind(i) == "object" { check(root, i, out); } }
            }
        }
        let mut missing = std::collections::BTreeSet::new();
        for c in all() { check(&SCHEMA, resolve(&SCHEMA, &SCHEMA["properties"][&c]).0, &mut missing); }
        assert!(missing.is_empty(), "falta o nome em portugues dos campos (campo.<nome> no TEXTS.md): {missing:?}");
    }
    #[test]
    fn joint_anchor_is_not_a_screen_corner() {
        let of = |c: &str| { let (s, _) = resolve(&SCHEMA, resolve(&SCHEMA, &SCHEMA["properties"][c]).0["properties"].get("anchor").unwrap()); named("anchor", kind(s)) };
        assert_eq!((of("joint"), of("text")), ("Ponto preso", "Canto da tela"));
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
        let ctx = crate::ds::photo::contexto();
        let before = json!(ed.doc.as_ref().unwrap().scene);
        for n in 0..60 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 4000.0))), time: Some(n as f64 * 0.1), events: vec![egui::Event::PointerMoved(egui::pos2(40.0, n as f32 * 60.0))], ..Default::default() };
            ctx.run_ui(input, |ui| inspect(ui, &mut ed)).textures_delta.clear();
        }
        assert_eq!(json!(ed.doc.as_ref().unwrap().scene), before);
        assert!(!ed.log.iter().any(|l| l.0 == Level::Error));
        let _ = std::fs::remove_dir_all(&root);
    }
    /// Shader do projeto: os parametros do arquivo aparecem (com o padrao do arquivo), olhar nao muda a cena,
    /// e o exemplo copiado vira arquivo do projeto. Foto com FORJA_FOTOS=pasta.
    #[test]
    fn shader_mostra_os_parametros_do_arquivo() {
        use forja_core::shader as sh;
        let root = std::env::temp_dir().join(format!("forja-insp-shader-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "T", "com.teste.shader").unwrap();
        assert_eq!(sh::install(&root, "water").unwrap(), "shaders/water.wgsl");
        assert!(sh::install(&root, "nao_existe").is_err());
        let mut s = ops::load_scene(&root, "main").unwrap();
        ops::upsert(&mut s, &[json!({"id": "lago", "components": {"mesh": {"shape": "plane"}, "shader": {"path": "shaders/water.wgsl", "params": {"ripples": 10}}}})]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        let mut ed = Ed { recent: vec![], ..Default::default() };
        ed.doc = Some(Doc::open(&root, None).unwrap());
        ed.selected = Some("lago".into());
        let ctx = crate::ds::photo::contexto();
        let before = json!(ed.doc.as_ref().unwrap().scene);
        for n in 0..30 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 2000.0))), time: Some(n as f64 * 0.1), events: vec![egui::Event::PointerMoved(egui::pos2(40.0, n as f32 * 60.0))], ..Default::default() };
            ctx.run_ui(input, |ui| inspect(ui, &mut ed)).textures_delta.clear();
        }
        assert_eq!(json!(ed.doc.as_ref().unwrap().scene), before);
        let h = shader_header(&ctx, &root, "shaders/water.wgsl").unwrap();
        assert_eq!(h.params.len(), 8);
        // Fase 2, item 28: parametro de imagem vira escolha de arquivo; olhar tambem nao muda a cena.
        assert_eq!(sh::install(&root, "textured").unwrap(), "shaders/textured.wgsl");
        ed.doc.as_mut().unwrap().scene.objects.iter_mut().find(|o| o.id == "lago").unwrap().components.shader = Some(sh::CustomShader { path: "shaders/textured.wgsl".into(), ..Default::default() });
        let before = json!(ed.doc.as_ref().unwrap().scene);
        for n in 30..40 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 2000.0))), time: Some(n as f64 * 0.1), ..Default::default() };
            ctx.run_ui(input, |ui| inspect(ui, &mut ed)).textures_delta.clear();
        }
        assert_eq!(json!(ed.doc.as_ref().unwrap().scene), before);
        assert_eq!(shader_header(&ctx, &root, "shaders/textured.wgsl").unwrap().slot("image"), Some((sh::Kind::Texture, 0)));
        if let Some(dir) = crate::ds::photo::pasta() {
            use crate::ds::photo::{foto, gravar};
            gravar(&foto(300.0, 1500.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| inspect(ui, &mut ed)); }), &dir.join("inspetor-shader.png"));
        }
        let _ = std::fs::remove_dir_all(&root);
    }
    /// U2: dentro do animator, "layers", "to" e "from" tem nome proprio, e os itens das listas tambem.
    #[test]
    fn animator_tem_nomes_proprios() {
        crate::ds::texts::trocar_idioma(0);
        assert_eq!((anim_label("layers", "array"), label("layers")), ("Camadas", "Texturas"));
        assert_eq!((anim_label("to", "string"), anim_label("speed", "number")), ("Para", label("speed")));
        assert_eq!((item_name("animator", "layers"), item_name("terrain", "layers"), item_name("vehicle", "wheels"), item_name("x", "nada")), ("Camada", "Textura", "Roda", "Item"));
        assert_eq!((child_owner("animator", "layers"), child_owner("animator.layers", "states"), child_owner("terrain", "layers")), ("animator.layers".into(), "animator.states".into(), "layers".to_string()));
        assert!(serde_json::from_value::<forja_core::Components>(json!({"animator": initial("animator")})).is_ok());
        for l in ["parameters", "layers", "states", "transitions", "conditions", "clips", "events"] {
            let v = anim_item(l, 1);
            assert!(v.as_object().is_some_and(|m| !m.contains_key("object")), "{l}: {v}");
        }
    }

    /// Para conferir o visual: FORJA_FOTOS=pasta cargo test -p forja_editor fotos
    #[test]
    fn fotos_do_inspetor_e_da_hierarquia() {
        use crate::ds::photo::{foto, gravar, pasta};
        let Some(dir) = pasta() else { return };
        let basico = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/basic");
        let mut ed = Ed { recent: vec![], doc: Some(Doc::open(&basico, None).unwrap()), ..Default::default() };
        for id in ["player", "camera", "raft"] {
            ed.selected = Some(id.into());
            gravar(&foto(300.0, 860.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| inspect(ui, &mut ed)); }), &dir.join(format!("inspetor-{id}.png")));
        }
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../forja_runtime/tests/data");
        let tmp = std::env::temp_dir().join(format!("forja-fotos-{}", std::process::id()));
        ops::create_project(&tmp, "Fotos", "com.teste.fotos").unwrap();
        for (f, d, to) in [("robot.glb", "models", "robo.glb"), ("character.png", "images", "character.png")] { std::fs::create_dir_all(tmp.join(d)).unwrap(); std::fs::copy(data.join(f), tmp.join(d).join(to)).unwrap(); }
        let mut s = ops::load_scene(&tmp, "main").unwrap();
        ops::upsert(&mut s, &[json!({"id": "robo", "components": {"model": {"path": "models/robo.glb", "animation": "andar"}}}),
            json!({"id": "boneco", "components": {"sprite": {"image": "images/character.png", "columns": 4, "rows": 2, "pixel_art": true, "animations": [{"name": "andar", "from": 0, "to": 3}]}}}),
            // U2: camadas, estado com blend tree e transicao (De/Para sao estados, nao objetos).
            json!({"id": "animado", "components": {"model": {"path": "models/robo.glb"}, "animator": {"parameters": [{"name": "speed"}, {"name": "jump", "kind": "trigger"}],
                "layers": [{"name": "base", "start": "move", "states": [{"name": "move", "position": [120, 80], "blend": {"x": "speed", "clips": [{"clip": "idle", "x": 0}, {"clip": "walk", "x": 1.5}]}}, {"name": "jump", "clip": "jump", "looped": false}],
                "transitions": [{"from": "*", "to": "jump", "conditions": [{"param": "jump"}], "fade": 0.1}]}]}}}),
            json!({"id": "reflexo", "components": {"reflection_probe": {"size": [8, 4, 8]}}})]).unwrap();
        // Reflexo ja calculado: o cartao mostra o tamanho do arquivo.
        std::fs::create_dir_all(tmp.join("probes/main")).unwrap();
        std::fs::write(tmp.join(forja_core::probe::path("main", "reflexo")), vec![0u8; 786_444]).unwrap();
        ops::save_scene(&tmp, "main", &s).unwrap();
        let mut other = Ed { recent: vec![], doc: Some(Doc::open(&tmp, None).unwrap()), ..Default::default() };
        for id in ["robo", "boneco", "animado", "reflexo"] {
            other.selected = Some(id.into());
            gravar(&foto(300.0, if id == "animado" { 1500.0 } else { 700.0 }, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| inspect(ui, &mut other)); }), &dir.join(format!("inspetor-{id}.png")));
        }
        let _ = std::fs::remove_dir_all(&tmp);
        ed.mode = Mode::Play;
        ed.live.born = vec![serde_json::from_value(json!({"id": "coin#3", "components": {"mesh": {"shape": "cylinder"}}})).unwrap()];
        ed.selected = Some("coin#3".into());
        gravar(&foto(300.0, 500.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| inspect(ui, &mut ed)); }), &dir.join("jogando-criado.png"));
        gravar(&foto(240.0, 860.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| super::super::hierarchy::tree(ui, &mut ed)); }), &dir.join("jogando-lista.png"));
        (ed.mode, ed.live, ed.selected) = (Mode::Edit, Default::default(), Some("raft".into()));
        gravar(&foto(240.0, 860.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| crate::panels::hierarchy::tree(ui, &mut ed)); }), &dir.join("hierarquia.png"));
        ed.selected = None;
        gravar(&foto(300.0, 400.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| inspect(ui, &mut ed)); }), &dir.join("inspetor-cena.png"));
    }
}
