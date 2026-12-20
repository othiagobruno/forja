//! Aba Shader do painel de baixo (U6, docs/DESIGN_UNITY_PARITY.md §3): o grafo de um shader do projeto, com blocos
//! ligados. Os dados e o WGSL sao do `forja_core::shader_graph`; aqui so o desenho e a edicao, no canvas generico
//! `ds::graph`. A previa e o proprio objeto na Cena: cada mudanca que termina (soltar o mouse, Enter, sair do campo)
//! salva o grafo e o `.wgsl` ao lado, e o observador de arquivos troca o shader na hora.
//!
//! LEVE: aba fechada nao guarda nada (o estado sai da memoria). Aberta e parada, nao pede quadro; tipos dos pinos e
//! nos que nao chegam na saida so sao recalculados quando o grafo muda.
use crate::{doc::*, ds::{controls::{NumberField, Picker, Select}, fields::TextField, fonts, graph::{self, Body, Canvas, NodeLook, PinLook, Side, View}, icons::icon, texts::grafo as tg, tokens::{color as c, color::port, radius, size, space, text}, widgets::{icon_button, tab, Button, Segmented, Size, Variant}}};
use bevy_egui::egui::{self, pos2, vec2, Color32, Id, Key, Modifiers, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};
use egui_phosphor::regular as ph;
use forja_core::shader_graph::{self as sg, Def, Graph, Group, Link, PinTy, Ty};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const KEY: &str = "forja-grafo-shader";

/// Fio sendo puxado: de um pino (saida ou entrada) ate o mouse.
#[derive(Clone)]
struct Wire { node: u32, pin: &'static str, out: bool, ty: Ty }

/// Menu "Adicionar bloco": onde abriu (grafo e tela), o fio que o abriu e a busca.
struct AddMenu { at: Pos2, screen: Pos2, from: Option<Wire>, query: String, cursor: usize }

/// Estado da aba aberta. Sai da memoria quando a aba fecha.
pub struct State {
    /// Grafo no projeto (`shaders/x.shadergraph.json`).
    pub path: String,
    root: PathBuf,
    graph: Graph,
    saved: Graph,
    view: View,
    framed: bool,
    selected: BTreeSet<u32>,
    undo: Vec<Graph>,
    redo: Vec<Graph>,
    status: Result<(), sg::Error>,
    types: HashMap<(u32, &'static str), Ty>,
    reach: HashSet<u32>,
    rects: HashMap<u32, Rect>,
    wire: Option<Wire>,
    add: Option<AddMenu>,
    left: usize,
    search: String,
    dirty: bool,
    /// Quando salvar: 250 ms depois que a mudanca terminou.
    due: Option<f64>,
    moved: bool,
    /// Altura do painel antes de expandir.
    expanded: Option<f32>,
    tip: Option<(String, Pos2, f64)>,
    pub active: bool,
    hovered: bool,
    space_used: bool,
    images: Vec<String>,
}
type Shared = Arc<Mutex<State>>;

fn shared(ctx: &egui::Context) -> Option<Shared> { ctx.data(|d| d.get_temp::<Shared>(Id::new(KEY))) }

/// Imagens do projeto, para o parametro textura (lidas ao abrir a aba).
fn images(root: &Path) -> Vec<String> {
    let mut out = vec![];
    fn walk(root: &Path, dir: &Path, out: &mut Vec<String>, depth: usize) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || matches!(name.as_str(), "build" | "target" | "node_modules") { continue; }
            if p.is_dir() { if depth < 4 { walk(root, &p, out, depth + 1); } continue; }
            if matches!(p.extension().and_then(|x| x.to_str()), Some("png" | "jpg" | "jpeg")) && let Ok(r) = p.strip_prefix(root) { out.push(r.to_string_lossy().replace('\\', "/")); }
        }
    }
    walk(root, root, &mut out, 0);
    out.sort();
    out
}

impl State {
    fn new(root: &Path, path: &str, graph: Graph) -> State {
        let mut s = State {
            path: path.into(), root: root.into(), saved: graph.clone(), graph, view: View::default(), framed: false, selected: BTreeSet::new(),
            undo: vec![], redo: vec![], status: Ok(()), types: HashMap::new(), reach: HashSet::new(), rects: HashMap::new(), wire: None, add: None,
            left: 1, search: String::new(), dirty: false, due: None, moved: false, expanded: None, tip: None, active: true, hovered: false, space_used: false, images: images(root),
        };
        s.recompute();
        s
    }
    /// Tipos dos pinos, nos que chegam na saida e o erro: so quando o grafo muda.
    fn recompute(&mut self) {
        self.types = sg::pin_types(&self.graph);
        let mut reach = HashSet::new();
        let mut todo: Vec<u32> = self.graph.nodes.iter().filter(|n| n.kind == "output").map(|n| n.id).collect();
        while let Some(id) = todo.pop() {
            if !reach.insert(id) { continue; }
            todo.extend(self.graph.links.iter().filter(|l| l.to == id).map(|l| l.from));
        }
        self.reach = reach;
        self.status = sg::build(&self.graph, &self.path).map(|_| ());
    }
    /// A mudanca terminou: um passo de desfazer, salva o grafo e o .wgsl.
    fn commit(&mut self) {
        self.dirty = false;
        if self.graph == self.saved { return; }
        self.undo.push(self.saved.clone());
        if self.undo.len() > 100 { self.undo.remove(0); }
        self.redo.clear();
        self.write();
    }
    fn write(&mut self) {
        self.status = sg::save(&self.root, &self.path, &self.graph).map(|_| ());
        if let Err(e) = &self.status && e.code == "file" { return; }
        self.saved = self.graph.clone();
        let st = std::mem::replace(&mut self.status, Ok(()));
        self.recompute();
        if st.is_err() && self.status.is_ok() { self.status = st; }
    }
    fn step(&mut self, back: bool) {
        let (from, to) = if back { (&mut self.undo, &mut self.redo) } else { (&mut self.redo, &mut self.undo) };
        let Some(g) = from.pop() else { return };
        to.push(std::mem::replace(&mut self.graph, g));
        self.selected.retain(|id| self.graph.nodes.iter().any(|n| n.id == *id));
        self.write();
    }
    fn changed(&mut self) { self.dirty = true; self.recompute(); }
}

/// Abre o grafo na aba Shader (troca o arquivo se outro estava aberto).
pub fn open(ctx: &egui::Context, root: &Path, path: &str) -> Result<(), String> {
    if let Some(s) = shared(ctx) && let Ok(mut s) = s.lock() && s.path == path { s.active = true; return Ok(()); }
    let file = forja_core::ops::inside(root, path)?;
    let text = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
    let g = sg::parse(&text)?;
    if let Some(old) = shared(ctx) && let Ok(mut o) = old.lock() && o.dirty { o.commit(); }
    ctx.data_mut(|d| d.insert_temp(Id::new(KEY), Arc::new(Mutex::new(State::new(root, path, g)))));
    grow(ctx);
    Ok(())
}

/// Exemplos do menu "Novo grafo": (id, nome na tela). O primeiro e o vazio.
pub fn examples() -> Vec<(&'static str, &'static str)> {
    vec![("", tg::NOVO_VAZIO.get()), ("water_foam", tg::EXEMPLO_WATER_FOAM.get()), ("dissolve", tg::EXEMPLO_DISSOLVE.get()), ("edge_light", tg::EXEMPLO_EDGE_LIGHT.get()), ("scrolling_image", tg::EXEMPLO_SCROLLING_IMAGE.get()),
        ("flag", tg::EXEMPLO_FLAG.get())]
}
/// Grafo novo: vazio (`""`) ou um exemplo copiado para `shaders/`. Devolve o grafo e o `.wgsl`.
pub fn create_from(root: &Path, example: &str) -> Result<(String, String), String> {
    if example.is_empty() { create(root) } else { sg::install(root, example) }
}
/// Cria `shaders/graph.shadergraph.json` (ou graph_2...) com o grafo inicial e o `.wgsl`; devolve os dois caminhos.
pub fn create(root: &Path) -> Result<(String, String), String> {
    let name = (1..).map(|i| if i == 1 { "graph".to_string() } else { format!("graph_{i}") })
        .find(|n| !root.join(format!("shaders/{n}.{}", sg::EXT)).exists() && !root.join(format!("shaders/{n}.wgsl")).exists()).unwrap();
    let path = format!("shaders/{name}.{}", sg::EXT);
    let wgsl = sg::save(root, &path, &sg::starter()).map_err(|e| e.to_string())?;
    Ok((path, wgsl))
}

/// Fecha a aba: o que mudou e salvo, e o estado sai da memoria.
pub fn close(ctx: &egui::Context) {
    if let Some(s) = shared(ctx) && let Ok(mut s) = s.lock() {
        if s.dirty { s.commit(); }
        if let Some(h) = s.expanded.take() { set_height(ctx, h); }
    }
    ctx.data_mut(|d| d.remove::<Shared>(Id::new(KEY)));
}

/// Mouse em cima do canvas da aba ativa: as teclas (⌘Z, ⌫, F...) sao do grafo, nao da cena.
pub fn wants_keys(ctx: &egui::Context) -> bool { shared(ctx).is_some_and(|s| s.lock().is_ok_and(|s| s.active && s.hovered)) }

/// A aba esta na frente do painel de baixo.
pub fn active(ctx: &egui::Context) -> bool { shared(ctx).is_some_and(|s| s.lock().is_ok_and(|s| s.active)) }
/// Console, Problemas ou Build foram clicados: a aba fica, mas sai da frente.
pub fn hide(ctx: &egui::Context) { if let Some(s) = shared(ctx) && let Ok(mut s) = s.lock() { s.active = false; } }

/// Altura do painel de baixo (o painel do egui guarda o tamanho pelo id "console").
fn panel_height(ctx: &egui::Context) -> Option<f32> { egui::containers::panel::PanelState::load(ctx, Id::new("console")).map(|p| p.size().y) }
fn set_height(ctx: &egui::Context, h: f32) {
    let w = ctx.content_rect().width();
    ctx.data_mut(|d| d.insert_persisted(Id::new("console"), egui::containers::panel::PanelState { outer_rect: Rect::from_min_size(Pos2::ZERO, vec2(w, h)) }));
}
/// Abriu com o painel baixo (menos de 280): cresce para 45% da altura do centro.
fn grow(ctx: &egui::Context) {
    let center = ctx.content_rect().height() - size::TOOLBAR - size::STATUS_BAR;
    if panel_height(ctx).is_none_or(|h| h < 280.0) { set_height(ctx, (center * 0.45).max(280.0)); }
}
fn toggle_expand(ctx: &egui::Context, s: &mut State) {
    if let Some(h) = s.expanded.take() { set_height(ctx, h); return; }
    s.expanded = Some(panel_height(ctx).unwrap_or(280.0));
    set_height(ctx, ctx.content_rect().height() - size::TOOLBAR - size::STATUS_BAR - space::S32);
}

/// Aba no painel de baixo: "Shader · nome" com o ×. Devolve se esta ativa.
pub fn tab_button(ui: &mut Ui) -> bool {
    let Some(sh) = shared(ui.ctx()) else { return false };
    let (name, active) = { let s = sh.lock().unwrap(); (s.path.rsplit('/').next().unwrap_or("").trim_end_matches(&format!(".{}", sg::EXT)).to_string(), s.active) };
    if tab(ui, Some(ph::GRAPH), &tg::ABA.get().replace("{nome}", &name), None, active).clicked() { sh.lock().unwrap().active = true; }
    if ui.add(icon_button(ph::X, tg::FECHAR.get()).size(Size::Sm)).clicked() { close(ui.ctx()); return false; }
    active && shared(ui.ctx()).is_some()
}

/// Erro do grafo no idioma do editor: o texto do catalogo (`grafo.erro.<codigo>`) com os valores.
pub fn error_text(e: &sg::Error) -> String {
    let t = match e.code {
        "bad_name" => tg::ERRO_BAD_NAME, "bad_color" => tg::ERRO_BAD_COLOR, "image_spaces" => tg::ERRO_IMAGE_SPACES, "repeated_id" => tg::ERRO_REPEATED_ID,
        "unknown_kind" => tg::ERRO_UNKNOWN_KIND, "no_output" => tg::ERRO_NO_OUTPUT, "two_outputs" => tg::ERRO_TWO_OUTPUTS, "missing_block" => tg::ERRO_MISSING_BLOCK,
        "no_output_pin" => tg::ERRO_NO_OUTPUT_PIN, "no_input_pin" => tg::ERRO_NO_INPUT_PIN, "texture_only" => tg::ERRO_TEXTURE_ONLY, "two_wires" => tg::ERRO_TWO_WIRES,
        "repeated_name" => tg::ERRO_REPEATED_NAME, "too_many_params" => tg::ERRO_TOO_MANY_PARAMS, "too_many_textures" => tg::ERRO_TOO_MANY_TEXTURES, "loop" => tg::ERRO_LOOP,
        "no_value" => tg::ERRO_NO_VALUE, "only_pixel" => tg::ERRO_ONLY_PIXEL, "only_point" => tg::ERRO_ONLY_POINT, "compile" => tg::ERRO_COMPILE, "file" => tg::ERRO_FILE,
        _ => return e.message.clone(),
    };
    e.args.iter().fold(t.get().to_string(), |acc, (k, v)| acc.replace(&format!("{{{k}}}"), v))
}

fn ty_color(t: Ty) -> Color32 { match t { Ty::Float => port::NUMBER, Ty::Vec2 => port::VEC2, Ty::Vec3 => port::VEC3, Ty::Vec4 => port::COLOR, Ty::Texture => port::TEXTURE } }
fn ty_name(t: Ty) -> &'static str { match t { Ty::Float => tg::TIPO_NUMERO.get(), Ty::Vec2 => tg::TIPO_VEC2.get(), Ty::Vec3 => tg::TIPO_VEC3.get(), Ty::Vec4 => tg::TIPO_COR.get(), Ty::Texture => tg::TIPO_TEXTURA.get() } }

fn group_icon(g: Group) -> &'static str {
    match g { Group::Input => ph::SIGN_IN, Group::Parameter => ph::SLIDERS_HORIZONTAL, Group::Constant => ph::HASH, Group::Math => ph::MATH_OPERATIONS, Group::Noise => ph::WAVES, Group::Surface => ph::CUBE_FOCUS, Group::Uv => ph::SQUARES_FOUR, Group::Output => ph::SIGN_OUT }
}
fn group_name(g: Group) -> &'static str {
    match g { Group::Input => tg::GRUPO_INPUT.get(), Group::Parameter => tg::GRUPO_PARAMETER.get(), Group::Constant => tg::GRUPO_CONSTANT.get(), Group::Math => tg::GRUPO_MATH.get(), Group::Noise => tg::GRUPO_NOISE.get(), Group::Surface => tg::GRUPO_SURFACE.get(), Group::Uv => tg::GRUPO_UV.get(), Group::Output => tg::GRUPO_OUTPUT.get() }
}

/// Nome do bloco no idioma do editor.
pub fn kind_txt(id: &str) -> crate::ds::texts::Txt {
    match id {
        "uv" => tg::BLOCO_UV, "position" => tg::BLOCO_POSITION, "normal" => tg::BLOCO_NORMAL, "view" => tg::BLOCO_VIEW, "camera" => tg::BLOCO_CAMERA,
        "time" => tg::BLOCO_TIME, "screen" => tg::BLOCO_SCREEN, "sun" => tg::BLOCO_SUN, "ambient" => tg::BLOCO_AMBIENT, "vertex_color" => tg::BLOCO_VERTEX_COLOR,
        "local" => tg::BLOCO_LOCAL, "origin" => tg::BLOCO_ORIGIN, "wind" => tg::BLOCO_WIND,
        "param_float" => tg::BLOCO_PARAM_FLOAT, "param_color" => tg::BLOCO_PARAM_COLOR, "param_vec2" => tg::BLOCO_PARAM_VEC2, "param_vec3" => tg::BLOCO_PARAM_VEC3,
        "param_vec4" => tg::BLOCO_PARAM_VEC4, "texture" => tg::BLOCO_TEXTURE, "float" => tg::BLOCO_FLOAT, "vec2" => tg::BLOCO_VEC2, "vec3" => tg::BLOCO_VEC3,
        "color" => tg::BLOCO_COLOR, "add" => tg::BLOCO_ADD, "subtract" => tg::BLOCO_SUBTRACT, "multiply" => tg::BLOCO_MULTIPLY, "divide" => tg::BLOCO_DIVIDE,
        "power" => tg::BLOCO_POWER, "min" => tg::BLOCO_MIN, "max" => tg::BLOCO_MAX, "mix" => tg::BLOCO_MIX, "clamp" => tg::BLOCO_CLAMP,
        "saturate" => tg::BLOCO_SATURATE, "one_minus" => tg::BLOCO_ONE_MINUS, "negate" => tg::BLOCO_NEGATE, "abs" => tg::BLOCO_ABS, "fract" => tg::BLOCO_FRACT,
        "floor" => tg::BLOCO_FLOOR, "sqrt" => tg::BLOCO_SQRT, "sin" => tg::BLOCO_SIN, "cos" => tg::BLOCO_COS, "smoothstep" => tg::BLOCO_SMOOTHSTEP,
        "step" => tg::BLOCO_STEP, "remap" => tg::BLOCO_REMAP, "dot" => tg::BLOCO_DOT, "length" => tg::BLOCO_LENGTH, "distance" => tg::BLOCO_DISTANCE,
        "normalize" => tg::BLOCO_NORMALIZE, "split" => tg::BLOCO_SPLIT, "combine" => tg::BLOCO_COMBINE, "noise" => tg::BLOCO_NOISE, "random" => tg::BLOCO_RANDOM,
        "sample_texture" => tg::BLOCO_SAMPLE_TEXTURE, "fresnel" => tg::BLOCO_FRESNEL, "tiling_offset" => tg::BLOCO_TILING_OFFSET, "panner" => tg::BLOCO_PANNER,
        "rotate_uv" => tg::BLOCO_ROTATE_UV, "output" => tg::BLOCO_OUTPUT, _ => crate::ds::texts::Txt(["?", "?"]),
    }
}
pub fn kind_name(id: &str) -> &'static str { kind_txt(id).get() }
/// Palavras extras que a busca acha.
fn extra_words(id: &str) -> &'static str {
    match id { "mix" => "lerp blend", "saturate" => "saturate", "one_minus" => "invert inverter", "panner" => "pan scroll", "sample_texture" => "sample image imagem", "fresnel" => "rim borda edge", "noise" => "perlin", "random" => "hash", "multiply" => "mul vezes", "tiling_offset" => "tile uv", _ => "" }
}
fn pin_label(kind: &str, name: &str) -> &'static str {
    if kind == "output" {
        return match name { "base" => tg::SAIDA_BASE.get(), "emission" => tg::SAIDA_EMISSION.get(), "metal" => tg::SAIDA_METAL.get(), "smooth" => tg::SAIDA_SMOOTH.get(), "alpha" => tg::SAIDA_ALPHA.get(), "normal" => tg::SAIDA_NORMAL.get(), sg::MOVE => tg::SAIDA_DISPLACE.get(), _ => "?" };
    }
    match name {
        "seconds" => tg::PINO_SECONDS.get(), "direction" => tg::PINO_DIRECTION.get(), "color" => tg::PINO_COLOR.get(), "texture" => tg::PINO_TEXTURE.get(), "scale" => tg::PINO_SCALE.get(),
        "power" => tg::PINO_POWER.get(), "tiling" => tg::PINO_TILING.get(), "offset" => tg::PINO_OFFSET.get(), "speed" => tg::PINO_SPEED.get(), "center" => tg::PINO_CENTER.get(),
        "degrees" => tg::PINO_DEGREES.get(), "edge" => tg::PINO_EDGE.get(), "lo" => tg::PINO_LO.get(), "hi" => tg::PINO_HI.get(), "in_min" => tg::PINO_IN_MIN.get(),
        "in_max" => tg::PINO_IN_MAX.get(), "out_min" => tg::PINO_OUT_MIN.get(), "out_max" => tg::PINO_OUT_MAX.get(), "out" => tg::PINO_OUT.get(), "normal" => tg::PINO_NORMAL.get(),
        "a" => "a", "b" => "b", "t" => "t", "x" => "x", "y" => "y", "z" => "z", "w" => "w", "uv" => "uv", "in" => "in", "rgb" => "rgb", "rgba" => "rgba", "r" => "r", "g" => "g",
        "xy" => "xy", "xyz" => "xyz", "xyzw" => "xyzw", _ => "?",
    }
}

fn fold(s: &str) -> String {
    s.to_lowercase().chars().map(|ch| match ch { 'á' | 'à' | 'â' | 'ã' => 'a', 'é' | 'ê' => 'e', 'í' => 'i', 'ó' | 'ô' | 'õ' => 'o', 'ú' => 'u', 'ç' => 'c', x => x }).collect()
}
/// O bloco aparece na busca? Nome nos dois idiomas, id e palavras extras.
fn matches(id: &str, q: &str) -> bool {
    let q = fold(q.trim());
    if q.is_empty() { return true; }
    let t = kind_txt(id);
    [t.0[0], t.0[1], id, extra_words(id)].iter().any(|s| fold(s).contains(&q))
}

fn width(g: Group) -> f32 { match g { Group::Output => 208.0, Group::Parameter => 176.0, Group::Input | Group::Constant => 140.0, _ => 168.0 } }

/// Tipo de um pino de entrada para o fio (`Dyn` aceita numero e vetores).
fn input_accepts(i: &sg::In, from: Ty) -> bool { match i.ty { PinTy::Fixed(t) => from.fits(t), PinTy::Dyn => from != Ty::Texture } }

/// Painel inteiro da aba: coluna da esquerda e, a direita, barra e canvas.
pub fn show(ui: &mut Ui, ed: &mut Ed) {
    let Some(sh) = shared(ui.ctx()) else { return };
    let mut s = sh.lock().unwrap();
    let s = &mut *s;
    let full = ui.available_rect_before_wrap();
    let left = Rect::from_min_size(full.min, vec2(220.0_f32.min(full.width() * 0.4), full.height()));
    let right = Rect::from_min_max(pos2(left.right(), full.top()), full.max);
    ui.painter().rect_filled(left, 0, c::BG_SIDEBAR);
    ui.painter().vline(left.right(), full.y_range(), Stroke::new(1.0, c::BORDER_SUBTLE));
    let mut lu = ui.new_child(egui::UiBuilder::new().max_rect(left.shrink2(vec2(space::S8, space::S6))).layout(egui::Layout::top_down(egui::Align::Min)));
    sidebar(&mut lu, s);
    let mut ru = ui.new_child(egui::UiBuilder::new().max_rect(right).layout(egui::Layout::top_down(egui::Align::Min)));
    ru.spacing_mut().item_spacing = Vec2::ZERO;
    toolbar(&mut ru, s, ed);
    board(&mut ru, s);
    ui.allocate_rect(full, Sense::hover());
    // A mudanca terminou (soltou o mouse, nenhum campo sendo digitado): salva 250 ms depois, nunca a cada quadro
    // de um arrasto. Ate la a tela pede quadros (o bevy_egui nao sabe esperar), so nesse quarto de segundo.
    let busy = ui.input(|i| i.pointer.any_down()) || ui.ctx().egui_wants_keyboard_input();
    let now = ui.input(|i| i.time);
    if !s.dirty || busy { s.due = None; }
    else {
        let due = *s.due.get_or_insert(now + 0.25);
        if now >= due { s.due = None; s.commit(); } else { ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(due - now)); }
    }
}

fn sidebar(ui: &mut Ui, s: &mut State) {
    ui.spacing_mut().item_spacing = vec2(space::S4, space::S6);
    ui.add(Segmented::new(&mut s.left, &[(ph::SLIDERS_HORIZONTAL, tg::PARAMETROS.get(), ""), (ph::SQUARES_FOUR, tg::BLOCOS.get(), "")]));
    if s.left == 1 {
        ui.add(TextField::new(&mut s.search).hint(tg::BUSCAR.get()).width(ui.available_width()));
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut any = false;
            for g in sg::GROUPS.iter().filter(|g| **g != Group::Output && **g != Group::Parameter) {
                let ks: Vec<&sg::Kind> = sg::KINDS.iter().filter(|k| k.group == *g && matches(k.id, &s.search)).collect();
                if ks.is_empty() { continue; }
                any = true;
                ui.add_space(space::S8);
                ui.label(RichText::new(group_name(*g).to_uppercase()).size(text::CAPTION).color(c::TEXT_MUTED));
                ui.add_space(space::S2);
                for k in ks {
                    let r = ui.dnd_drag_source(Id::new(("grafo-bloco", k.id)), k.id.to_string(), |ui| row(ui, group_icon(k.group), kind_name(k.id), None)).response;
                    if r.double_clicked() { add_at_center(s, k.id); }
                }
            }
            if !any { ui.add_space(space::S8); ui.label(RichText::new(tg::NADA_ENCONTRADO.get()).size(text::SMALL).color(c::TEXT_MUTED)); }
        });
    } else {
        // Parametros do grafo: viram campos no Inspetor do objeto.
        let params: Vec<(u32, String, String)> = s.graph.nodes.iter().filter(|n| sg::kind(&n.kind).is_some_and(|k| k.is_param())).map(|n| (n.id, n.kind.clone(), n.values.get("name").and_then(Value::as_str).unwrap_or("").to_string())).collect();
        ui.horizontal(|ui| {
            ui.label(RichText::new(tg::PARAMETROS.get().to_uppercase()).size(text::CAPTION).color(c::TEXT_MUTED));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.menu_button(icon(ph::PLUS).color(c::ICON), |ui| {
                    for k in ["param_float", "param_color", "param_vec2", "param_vec3", "texture"] {
                        if ui.button(kind_name(k)).clicked() { add_at_center(s, k); ui.close(); }
                    }
                }).response.on_hover_text(tg::ADICIONAR_PARAMETRO.get());
            });
        });
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if params.is_empty() { ui.label(RichText::new(tg::SEM_PARAMETROS.get()).size(text::SMALL).color(c::TEXT_MUTED)); }
            for (id, kind, name) in params {
                let ty = sg::kind(&kind).and_then(|k| k.outputs.first()).map(|o| match o.ty { PinTy::Fixed(t) => t, PinTy::Dyn => Ty::Float }).unwrap_or(Ty::Float);
                let r = ui.dnd_drag_source(Id::new(("grafo-param", id)), format!("#{id}"), |ui| row(ui, "", &name, Some(ty))).response;
                if r.clicked() { s.selected = BTreeSet::from([id]); if let Some(rc) = s.rects.get(&id).copied() { s.view = frame_on(s, rc); } }
            }
        });
    }
}

/// Enquadra so a caixa `r` (usa a area do canvas do quadro anterior).
fn frame_on(s: &State, r: Rect) -> View { let mut v = s.view; if let Some(area) = s.rects.get(&u32::MAX) { v.frame(*area, r); } v }

/// Linha 26 da coluna: icone (ou pino do tipo) e nome.
fn row(ui: &mut Ui, glyph: &str, name: &str, pin: Option<Ty>) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click_and_drag());
    if r.hovered() { ui.painter().rect_filled(rect, radius::XS, c::BG_HOVER); }
    let x = rect.left() + space::S8;
    match pin {
        Some(t) => if t == Ty::Texture { ui.painter().rect(Rect::from_center_size(pos2(x + 5.0, rect.center().y), Vec2::splat(10.0)), 2, ty_color(t), Stroke::NONE, egui::StrokeKind::Inside); } else { ui.painter().circle_filled(pos2(x + 5.0, rect.center().y), 5.0, ty_color(t)); },
        None => { ui.painter().text(pos2(x + 7.0, rect.center().y), egui::Align2::CENTER_CENTER, glyph, egui::FontId::new(size::ICON, fonts::icons_family()), c::ICON); }
    }
    ui.painter().text(pos2(x + 22.0, rect.center().y), egui::Align2::LEFT_CENTER, name, egui::FontId::proportional(text::BODY), c::TEXT_PRIMARY);
    r
}

fn add_at_center(s: &mut State, kind: &str) {
    let at = s.rects.get(&u32::MAX).map(|r| s.view.to_screen.inverse() * r.center()).unwrap_or(Pos2::ZERO);
    add_node(s, kind, at, None);
}

/// Bloco novo em `at`; com um fio puxado, liga no primeiro pino que aceita.
fn add_node(s: &mut State, kind: &str, at: Pos2, from: Option<Wire>) {
    let n = sg::new_node(&s.graph, kind, graph::snap(at, false).into());
    let id = n.id;
    s.graph.nodes.push(n);
    if let (Some(w), Some(k)) = (from, sg::kind(kind)) {
        let link = if w.out {
            k.inputs.iter().find(|i| input_accepts(i, w.ty)).map(|i| Link { from: w.node, output: w.pin.into(), to: id, input: i.name.into() })
        } else {
            let want = s.graph.nodes.iter().find(|n| n.id == w.node).and_then(|n| sg::kind(&n.kind)).and_then(|k| k.input(w.pin)).copied();
            k.outputs.iter().find(|o| want.is_some_and(|i| input_accepts(&i, match o.ty { PinTy::Fixed(t) => t, PinTy::Dyn => Ty::Float }))).map(|o| Link { from: id, output: o.name.into(), to: w.node, input: w.pin.into() })
        };
        if let Some(l) = link { let _ = sg::connect(&mut s.graph, l); }
    }
    s.selected = BTreeSet::from([id]);
    s.changed();
}

fn toolbar(ui: &mut Ui, s: &mut State, ed: &mut Ed) {
    let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), size::PANEL_HEADER), Sense::hover());
    ui.painter().rect_filled(bar, 0, c::BG_PANEL);
    ui.painter().hline(bar.x_range(), bar.bottom(), Stroke::new(1.0, c::BORDER_SUBTLE));
    let mut b = ui.new_child(egui::UiBuilder::new().max_rect(bar.shrink2(vec2(space::S8, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
    b.spacing_mut().item_spacing.x = space::S8;
    b.label(RichText::new(s.path.rsplit('/').next().unwrap_or("")).size(text::SMALL).color(c::TEXT_SECONDARY));
    b.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let exp = s.expanded.is_some();
        if ui.add(icon_button(if exp { ph::ARROWS_IN } else { ph::ARROWS_OUT }, if exp { tg::RECOLHER.get() } else { tg::EXPANDIR.get() }).size(Size::Sm)).clicked() { toggle_expand(ui.ctx(), s); }
        if ui.add(icon_button(ph::FRAME_CORNERS, tg::ENQUADRAR.get()).size(Size::Sm)).clicked() { frame_all(s); }
        if ui.add(Button::new(tg::VER_CODIGO.get()).icon(ph::FILE_CODE).variant(Variant::Ghost).size(Size::Sm)).clicked() { s.commit(); super::code::open_code(ed, &sg::wgsl_path(&s.path)); }
        match &s.status {
            Ok(()) => { ui.label(RichText::new(tg::PRONTO.get()).size(text::SMALL).color(c::TEXT_SECONDARY)); ui.label(icon(ph::CHECK_CIRCLE).size(size::ICON).color(c::SUCCESS)); }
            Err(e) => {
                let full = error_text(e);
                let first: String = full.lines().next().unwrap_or("").chars().take(80).collect();
                let r = ui.add(egui::Label::new(RichText::new(first).size(text::SMALL).color(c::TEXT_PRIMARY)).truncate().sense(Sense::click())).on_hover_text(&full);
                ui.label(icon(ph::X_CIRCLE).size(size::ICON).color(c::DANGER));
                if r.clicked() { if let Some(n) = e.node { s.selected = BTreeSet::from([n]); if let Some(rc) = s.rects.get(&n).copied() { s.view = frame_on(s, rc); } } else { ui.ctx().copy_text(full.clone()); ed.say(Level::Ok, crate::ds::texts::toast::COPIADO.get()); } }
            }
        }
    });
}

fn frame_all(s: &mut State) { frame(s, false) }
/// Enquadra a selecao (ou tudo sem selecao); `everything` ignora a selecao (ao abrir).
fn frame(s: &mut State, everything: bool) {
    let ids: Vec<u32> = if s.selected.is_empty() || everything { s.graph.nodes.iter().map(|n| n.id).collect() } else { s.selected.iter().copied().collect() };
    let r = ids.iter().filter_map(|id| s.rects.get(id)).fold(Rect::NOTHING, |a, b| a.union(*b));
    if r.is_positive() { s.view = frame_on(s, r); }
}

/// Valores numericos guardados num campo (numero ou lista).
fn nums(v: Option<&Value>) -> Option<Vec<f64>> {
    match v? { Value::Number(n) => Some(vec![n.as_f64()?]), Value::Array(a) => a.iter().map(Value::as_f64).collect(), _ => None }
}

/// Campos de numeros (1 a 4) para um valor; devolve se mudou.
fn num_fields(ui: &mut Ui, v: &mut Value, n: usize, w: f32) -> bool {
    let mut xs = nums(Some(v)).unwrap_or_default();
    if xs.len() == 1 && n > 1 { xs = vec![xs[0]; n]; }
    xs.resize(n, 0.0);
    let mut ch = false;
    for x in xs.iter_mut() { ch |= ui.add(NumberField::new(x).width(w).decimals(2).speed(0.01)).changed(); }
    if ch { *v = if n == 1 { Value::from(xs[0]) } else { Value::from(xs) }; }
    ch
}
/// Amostra de cor 20 × 14 que abre o seletor.
fn swatch(ui: &mut Ui, hex: &mut String) -> bool {
    let p = forja_core::parse_color(hex).unwrap_or([1.0, 1.0, 1.0, 1.0]);
    let mut b = [p[0], p[1], p[2]].map(|v| (v * 255.0).round() as u8);
    let r = ui.scope(|ui| { ui.spacing_mut().interact_size = vec2(20.0, 14.0); ui.color_edit_button_srgb(&mut b) }).inner;
    if r.changed() { *hex = format!("#{:02x}{:02x}{:02x}", b[0], b[1], b[2]); true } else { false }
}

fn board(ui: &mut Ui, s: &mut State) {
    let id = Id::new("grafo-shader-canvas");
    let ctx = ui.ctx().clone();
    // Primeira vez: enquadra tudo depois de saber o tamanho dos nos.
    let mut view = s.view;
    let (cv, pin_hit) = graph::canvas(ui, id, &mut view, |ui, cv| nodes(ui, cv, s));
    s.view = view;
    s.rects.insert(u32::MAX, cv.rect);
    s.hovered = cv.background.contains_pointer() || ui.rect_contains_pointer(cv.rect);
    if !s.framed && s.rects.len() > 1 { s.framed = true; frame(s, true); ctx.request_repaint(); }

    // Bloco arrastado da coluna da esquerda e solto no canvas.
    if let Some(p) = cv.background.dnd_release_payload::<String>() && let Some(at) = cv.pointer {
        if let Some(pid) = p.strip_prefix('#').and_then(|x| x.parse::<u32>().ok()) {
            if let Some(n) = s.graph.nodes.iter_mut().find(|n| n.id == pid) { n.pos = graph::snap(at, false).into(); s.changed(); }
        } else { add_node(s, &p, at, None); }
    }
    // Fio solto: num pino que aceita liga; no fundo abre o menu filtrado.
    if let Some(w) = s.wire.clone() && !ui.input(|i| i.pointer.any_down()) {
        s.wire = None;
        match pin_hit {
            Some((node, pin, is_out)) if is_out != w.out && node != w.node => {
                let (from, to) = if w.out { ((w.node, w.pin), (node, pin)) } else { ((node, pin), (w.node, w.pin)) };
                let out_ty = s.types.get(&(from.0, from.1)).copied().unwrap_or(Ty::Float);
                let inp = s.graph.nodes.iter().find(|n| n.id == to.0).and_then(|n| sg::kind(&n.kind)).and_then(|k| k.input(to.1)).copied();
                match inp {
                    Some(i) if input_accepts(&i, out_ty) => {
                        match sg::connect(&mut s.graph, Link { from: from.0, output: from.1.into(), to: to.0, input: to.1.into() }) {
                            Ok(()) => s.changed(),
                            Err(e) => s.tip = Some((error_text(&e), ui.input(|i| i.pointer.latest_pos()).unwrap_or_default(), ui.input(|i| i.time))),
                        }
                    }
                    Some(i) => {
                        let want = match i.ty { PinTy::Fixed(t) => t, PinTy::Dyn => Ty::Float };
                        let m = tg::TIPO_NAO_ENCAIXA.get().replace("{de}", ty_name(out_ty)).replace("{para}", ty_name(want));
                        s.tip = Some((m, ui.input(|i| i.pointer.latest_pos()).unwrap_or_default(), ui.input(|i| i.time)));
                    }
                    None => {}
                }
            }
            Some(_) => {}
            None => if let Some(at) = cv.pointer && !s.rects.iter().any(|(id, r)| *id != u32::MAX && r.contains(at)) {
                s.add = Some(AddMenu { at, screen: cv.screen(at), from: Some(w), query: String::new(), cursor: 0 });
            },
        }
    }
    // Fundo: clique solta a selecao, clique direito abre o menu; caixa seleciona.
    if cv.background.clicked() { s.selected.clear(); s.add = None; }
    if cv.background.secondary_clicked() && let Some(at) = cv.pointer { s.add = Some(AddMenu { at, screen: cv.screen(at), from: None, query: String::new(), cursor: 0 }); }
    if let Some(b) = cv.selected_box {
        if !cv.add { s.selected.clear(); }
        s.selected.extend(s.rects.iter().filter(|(id, r)| **id != u32::MAX && r.intersects(b)).map(|(id, _)| *id));
    }
    if s.moved && !ui.input(|i| i.pointer.any_down()) {
        s.moved = false;
        let free = ui.input(|i| i.modifiers.command);
        for n in s.graph.nodes.iter_mut().filter(|n| s.selected.contains(&n.id)) { n.pos = graph::snap(n.pos.into(), free).into(); }
        s.dirty = true;
    }
    keys(ui, s, &cv);
    add_menu(&ctx, s);
    // Dica curta no mouse (tipo que nao encaixa, laco), por 2 s.
    if let Some((t, at, since)) = s.tip.clone() {
        let now = ui.input(|i| i.time);
        if now - since < 2.0 {
            egui::Area::new(id.with("dica")).order(egui::Order::Tooltip).fixed_pos(at + vec2(12.0, 12.0)).show(&ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| ui.label(RichText::new(t).size(text::SMALL)));
            });
        } else { s.tip = None; }
    }
}

/// Desenha os nos e os fios. Devolve o pino embaixo do mouse (para soltar um fio).
fn nodes(ui: &mut Ui, cv: &Canvas, s: &mut State) -> Option<(u32, &'static str, bool)> {
    let slot = graph::wires_slot(ui);
    let mut pins: HashMap<(u32, &'static str, bool), Pos2> = HashMap::new();
    let mut pin_hit = None;
    let wired_in: HashSet<(u32, &str)> = s.graph.links.iter().map(|l| (l.to, l.input.as_str())).collect();
    let wired_out: HashSet<(u32, &str)> = s.graph.links.iter().map(|l| (l.from, l.output.as_str())).collect();
    let error = s.status.as_ref().err().cloned();
    let wire = s.wire.clone();
    let mut start_wire: Option<Wire> = None;
    let mut pick_up: Option<Link> = None;
    let mut select: Option<(u32, bool)> = None;
    let mut drag: Option<(u32, Vec2)> = None;
    let mut changed = false;
    let ids: Vec<u32> = s.graph.nodes.iter().map(|n| n.id).collect();
    let (mut unlit, mut blend, mut cut, mut two, mut noshadow) = (s.graph.unlit, s.graph.blend, s.graph.cutout, s.graph.double_sided, s.graph.no_shadow);
    // Ate onde um ponto vai: so aparece no grafo que move os pontos.
    let mut far = sg::moves(&s.graph).then_some(s.graph.reach as f64);
    for nid in ids {
        let Some(ni) = s.graph.nodes.iter().position(|n| n.id == nid) else { continue };
        let Some(k) = sg::kind(&s.graph.nodes[ni].kind) else { continue };
        let is_out = k.group == Group::Output;
        let err = error.as_ref().filter(|e| e.node == Some(nid)).map(error_text);
        let look = NodeLook {
            title: kind_name(k.id), icon: group_icon(k.group), width: width(k.group), selected: s.selected.contains(&nid), focused: false,
            error: err.as_deref(), dim: !is_out && !s.reach.contains(&nid),
        };
        let pos: Pos2 = s.graph.nodes[ni].pos.into();
        let types = &s.types;
        let node = &mut s.graph.nodes[ni];
        let out = graph::node(ui, cv, Id::new(("grafo-no", nid)), pos, look, |b: &mut Body| {
            let mut ch = false;
            // Ajustes dos parametros e constantes, antes dos pinos.
            if !b.compact() { ch |= settings(b.ui, node, &s.images); }
            for i in k.inputs {
                let wired = wired_in.contains(&(nid, i.name));
                let ty = match i.ty { PinTy::Fixed(t) => t, PinTy::Dyn => types.get(&(nid, k.outputs.first().map_or("", |o| o.name))).copied().unwrap_or(Ty::Float) };
                let accepts = wire.as_ref().filter(|w| w.out).map(|w| w.node != nid && input_accepts(i, w.ty));
                let disabled = is_out && i.name == "alpha" && !blend && !cut;
                let look = PinLook { color: ty_color(ty), square: ty == Ty::Texture, wired, accepts };
                let label = pin_label(k.id, i.name);
                let p = b.pin(Side::In, i.name, label, look, |ui| {
                    if wired || matches!(i.def, Def::Uv | Def::Normal | Def::Texture | Def::Still) { return; }
                    let r = ui.add_enabled_ui(!disabled, |ui| {
                        // So grava no arquivo o que a pessoa mudou.
                        let mut v = node.values.get(i.name).cloned().unwrap_or_else(|| match i.def { Def::Num(x) => Value::from(x as f64), Def::Vec2(a, b) => Value::from(vec![a as f64, b as f64]), Def::Color(h) => Value::from(h), _ => Value::Null });
                        let edited = match (i.def, &mut v) {
                            (Def::Color(_), Value::String(h)) => swatch(ui, h),
                            (Def::Vec2(..), v) => num_fields(ui, v, 2, 40.0),
                            (_, v) => { let n = nums(Some(v)).map_or(1, |x| x.len()); num_fields(ui, v, n, if n == 1 { 56.0 } else { 40.0 }) }
                        };
                        if edited { node.values.insert(i.name.to_string(), v); ch = true; }
                    }).response;
                    let _ = r.on_disabled_hover_text(tg::LIGUE_TRANSPARENTE.get());
                });
                let p = (p.center, p.response.clone());
                pins.insert((nid, i.name, false), p.0);
                if p.1.contains_pointer() { pin_hit = Some((nid, i.name, false)); }
                if p.1.hovered() && wire.is_none() { let _ = p.1.clone().on_hover_text(ty_name(ty)); }
                if p.1.drag_started() {
                    if wired { pick_up = Some(Link { from: 0, output: String::new(), to: nid, input: i.name.into() }); }
                    else { start_wire = Some(Wire { node: nid, pin: i.name, out: false, ty }); }
                }
            }
            for o in k.outputs {
                let ty = types.get(&(nid, o.name)).copied().unwrap_or(match o.ty { PinTy::Fixed(t) => t, PinTy::Dyn => Ty::Float });
                let accepts = wire.as_ref().filter(|w| !w.out).map(|w| w.node != nid && w.ty != Ty::Texture && ty.fits(w.ty) || (w.ty == Ty::Texture && ty == Ty::Texture));
                let look = PinLook { color: ty_color(ty), square: ty == Ty::Texture, wired: wired_out.contains(&(nid, o.name)), accepts };
                let p = b.pin(Side::Out, o.name, pin_label(k.id, o.name), look, |_| {});
                let p = (p.center, p.response.clone());
                pins.insert((nid, o.name, true), p.0);
                if p.1.contains_pointer() { pin_hit = Some((nid, o.name, true)); }
                if p.1.hovered() && wire.is_none() { let _ = p.1.clone().on_hover_text(ty_name(ty)); }
                if p.1.drag_started() { start_wire = Some(Wire { node: nid, pin: o.name, out: true, ty }); }
            }
            if is_out && !b.compact() {
                b.ui.add_space(space::S4);
                let r = b.ui.available_rect_before_wrap();
                b.ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0, c::BORDER_SUBTLE));
                b.ui.add_space(space::S4);
                for (v, t) in [(&mut unlit, tg::OPCAO_UNLIT.get()), (&mut blend, tg::OPCAO_BLEND.get()), (&mut cut, tg::OPCAO_CUTOUT.get()), (&mut two, tg::OPCAO_DOUBLE_SIDED.get()), (&mut noshadow, tg::OPCAO_NO_SHADOW.get())] {
                    b.ui.horizontal(|ui| { ui.add_space(space::S12); ch |= graph::checkbox(ui, v, t).changed(); });
                }
                if let Some(m) = &mut far {
                    setting_row(b.ui, tg::OPCAO_REACH.get(), |ui| {
                        let r = ui.add(NumberField::new(m).range(0.0..=1000.0).width(64.0).decimals(1).speed(0.1).unit("m"));
                        ch |= r.changed();
                        r.on_hover_text(tg::OPCAO_REACH_DICA.get());
                    });
                }
            }
            ch
        });
        changed |= out.inner;
        s.rects.insert(nid, out.rect);
        if out.header.clicked() { select = Some((nid, cv.add)); }
        if out.header.drag_started() && !s.selected.contains(&nid) { select = Some((nid, cv.add)); }
        if out.header.dragged() { drag = Some((nid, out.header.drag_delta())); }
    }
    if (unlit, blend, cut, two, noshadow) != (s.graph.unlit, s.graph.blend, s.graph.cutout, s.graph.double_sided, s.graph.no_shadow) {
        (s.graph.unlit, s.graph.blend, s.graph.cutout, s.graph.double_sided, s.graph.no_shadow) = (unlit, blend, cut, two, noshadow);
        changed = true;
    }
    if let Some(m) = far && m as f32 != s.graph.reach { s.graph.reach = m as f32; changed = true; }
    // Fios por baixo dos nos, na cor da saida.
    let mut shapes = vec![];
    for l in &s.graph.links {
        let (Some(a), Some(b)) = (pins.get(&(l.from, sg::kind(s.graph.nodes.iter().find(|n| n.id == l.from).map_or("", |n| n.kind.as_str())).and_then(|k| k.output(&l.output)).map_or("", |o| o.name), true)), pins.get(&(l.to, sg::kind(s.graph.nodes.iter().find(|n| n.id == l.to).map_or("", |n| n.kind.as_str())).and_then(|k| k.input(&l.input)).map_or("", |i| i.name), false))) else { continue };
        let ty = s.types.get(&(l.from, sg::kind(s.graph.nodes.iter().find(|n| n.id == l.from).map_or("", |n| n.kind.as_str())).and_then(|k| k.output(&l.output)).map_or("", |o| o.name))).copied().unwrap_or(Ty::Float);
        shapes.push(graph::wire(*a, *b, ty_color(ty), 2.0));
    }
    if let (Some(w), Some(p)) = (&s.wire, cv.pointer) && let Some(a) = pins.get(&(w.node, w.pin, w.out)) {
        shapes.push(if w.out { graph::wire(*a, p, ty_color(w.ty), 2.0) } else { graph::wire(p, *a, ty_color(w.ty), 2.0) });
    }
    graph::set_wires(ui, slot, shapes);
    if s.graph.nodes.len() == 1 { graph::hint(ui, cv, tg::VAZIO.get(), &s.rects.iter().filter(|(id, _)| **id != u32::MAX).map(|(_, r)| *r).collect::<Vec<_>>()); }

    // Depois de desenhar: aplica o que o mouse fez.
    if let Some(l) = pick_up && let Some(i) = s.graph.links.iter().position(|x| x.to == l.to && x.input == l.input) {
        let old = s.graph.links.remove(i);
        let ty = s.types.get(&(old.from, sg::kind(s.graph.nodes.iter().find(|n| n.id == old.from).map_or("", |n| n.kind.as_str())).and_then(|k| k.output(&old.output)).map_or("", |o| o.name))).copied().unwrap_or(Ty::Float);
        let pin = sg::kind(s.graph.nodes.iter().find(|n| n.id == old.from).map_or("", |n| n.kind.as_str())).and_then(|k| k.output(&old.output)).map_or("", |o| o.name);
        s.wire = Some(Wire { node: old.from, pin, out: true, ty });
        changed = true;
    }
    if let Some(w) = start_wire { s.wire = Some(w); }
    if let Some((id, add)) = select {
        if add { if !s.selected.remove(&id) { s.selected.insert(id); } } else { s.selected = BTreeSet::from([id]); }
    }
    if let Some((id, d)) = drag {
        if !s.selected.contains(&id) { s.selected = BTreeSet::from([id]); }
        for n in s.graph.nodes.iter_mut().filter(|n| s.selected.contains(&n.id)) { n.pos[0] += d.x; n.pos[1] += d.y; }
        s.moved = true;
    }
    if changed { s.changed(); }
    pin_hit
}

/// Linha de ajuste dentro do no: rotulo curto e o campo.
fn setting_row(ui: &mut Ui, label: &str, body: impl FnOnce(&mut Ui)) {
    let w = ui.available_width();
    ui.allocate_ui_with_layout(vec2(w, graph::ROW), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.add_space(space::S12);
        ui.spacing_mut().item_spacing.x = space::S6;
        ui.label(RichText::new(label).size(text::SMALL).color(c::TEXT_SECONDARY));
        body(ui);
    });
}

/// Ajustes de parametro (nome, padrao, faixa, leitura da textura) e valor das constantes.
fn settings(ui: &mut Ui, n: &mut sg::Node, images: &[String]) -> bool {
    let mut ch = false;
    let k = sg::kind(&n.kind).unwrap();
    if k.is_param() {
        let mut name = n.values.get("name").and_then(Value::as_str).unwrap_or("").to_string();
        setting_row(ui, tg::NOME.get(), |ui| { if ui.add(TextField::new(&mut name).width(ui.available_width() - space::S12)).changed() { ch = true; } });
        if ch { n.values.insert("name".into(), Value::from(name.trim().replace(' ', "_"))); }
        let mut dv = n.values.get("default").cloned().unwrap_or(Value::Null);
        let before = dv.clone();
        let d = &mut dv;
        match n.kind.as_str() {
            "param_float" => setting_row(ui, tg::PADRAO.get(), |ui| ch |= num_fields(ui, d, 1, 56.0)),
            "param_color" => setting_row(ui, tg::PADRAO.get(), |ui| { let mut h = d.as_str().unwrap_or("#ffffff").to_string(); if swatch(ui, &mut h) { *d = Value::from(h); ch = true; } }),
            "param_vec2" => setting_row(ui, "", |ui| ch |= num_fields(ui, d, 2, 36.0)),
            "param_vec3" => setting_row(ui, "", |ui| ch |= num_fields(ui, d, 3, 36.0)),
            "param_vec4" => setting_row(ui, "", |ui| ch |= num_fields(ui, d, 4, 28.0)),
            "texture" => {
                let mut p = d.as_str().filter(|x| *x != "white").unwrap_or("").to_string();
                setting_row(ui, "", |ui| {
                    let list = images.to_vec();
                    if Picker::new(Id::new(("grafo-textura", n.id)), &mut p, move || list).file(true).placeholder(tg::TIPO_TEXTURA.get()).width(ui.available_width() - space::S12).show(ui).changed() { ch = true; }
                });
                if ch { *d = Value::from(if p.is_empty() { "white".to_string() } else { p }); }
                let mut read = if n.values.get("linear").and_then(Value::as_bool).unwrap_or(false) { "data".to_string() } else { "color".to_string() };
                setting_row(ui, tg::TEXTURA_LEITURA.get(), |ui| {
                    let r = Select::new(Id::new(("grafo-leitura", n.id)), &mut read, &[("color", tg::TEXTURA_COR.get()), ("data", tg::TEXTURA_DADO.get())]).width(ui.available_width() - space::S12).show(ui);
                    if r.changed() { ch = true; }
                    r.on_hover_text(tg::TEXTURA_DADO_DICA.get());
                });
                if read == "data" { n.values.insert("linear".into(), true.into()); } else { n.values.remove("linear"); }
            }
            _ => {}
        }
        if dv != before { n.values.insert("default".into(), dv); }
        if n.kind == "param_float" {
            setting_row(ui, tg::MINIMO.get(), |ui| {
                let mut lo = n.values.get("min").cloned().unwrap_or(Value::from(0.0));
                let mut hi = n.values.get("max").cloned().unwrap_or(Value::from(1.0));
                let a = num_fields(ui, &mut lo, 1, 40.0);
                ui.label(RichText::new(tg::MAXIMO.get()).size(text::SMALL).color(c::TEXT_SECONDARY));
                let b = num_fields(ui, &mut hi, 1, 40.0);
                if a || b { n.values.insert("min".into(), lo); n.values.insert("max".into(), hi); ch = true; }
            });
        }
    } else if k.group == Group::Constant {
        let mut vv = n.values.get("value").cloned().unwrap_or(Value::Null);
        let v = &mut vv;
        match n.kind.as_str() {
            "float" => setting_row(ui, "", |ui| ch |= num_fields(ui, v, 1, 56.0)),
            "vec2" => setting_row(ui, "", |ui| ch |= num_fields(ui, v, 2, 40.0)),
            "vec3" => setting_row(ui, "", |ui| ch |= num_fields(ui, v, 3, 36.0)),
            "color" => setting_row(ui, "", |ui| { let mut h = v.as_str().unwrap_or("#ffffff").to_string(); if swatch(ui, &mut h) { *v = Value::from(h); ch = true; } }),
            _ => {}
        }
        if ch { n.values.insert("value".into(), vv); }
    }
    ch
}

/// Teclas com o mouse em cima do canvas e nenhum campo em foco.
fn keys(ui: &Ui, s: &mut State, cv: &Canvas) {
    let ctx = ui.ctx();
    if !s.hovered && s.add.is_none() { return; }
    if ctx.egui_wants_keyboard_input() { return; }
    let take = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_key(m, k));
    if take(Modifiers::SHIFT, Key::Space) { toggle_expand(ctx, s); return; }
    if take(Modifiers::NONE, Key::Escape) { if s.add.take().is_none() && s.expanded.is_some() { toggle_expand(ctx, s); } return; }
    if s.add.is_some() { return; }
    // Espaco solto sem arrastar abre o menu; Espaco + arrastar so move a vista.
    if ui.input(|i| i.key_down(Key::Space)) && ui.input(|i| i.pointer.any_down()) { s.space_used = true; }
    if ui.input(|i| i.key_released(Key::Space)) {
        if !std::mem::take(&mut s.space_used) && let Some(at) = cv.pointer { s.add = Some(AddMenu { at, screen: cv.screen(at), from: None, query: String::new(), cursor: 0 }); }
        return;
    }
    if take(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z) { s.step(false); return; }
    if take(Modifiers::COMMAND, Key::Z) { s.step(true); return; }
    if take(Modifiers::COMMAND, Key::A) { s.selected = s.graph.nodes.iter().map(|n| n.id).collect(); }
    if take(Modifiers::NONE, Key::F) { frame_all(s); }
    if take(Modifiers::NONE, Key::Backspace) || take(Modifiers::NONE, Key::Delete) {
        let ids: Vec<u32> = s.selected.iter().copied().collect();
        if ids.iter().any(|id| s.graph.nodes.iter().any(|n| n.id == *id && n.kind == "output")) { s.tip = Some((tg::UMA_SAIDA.get().into(), ui.input(|i| i.pointer.latest_pos()).unwrap_or_default(), ui.input(|i| i.time))); }
        sg::remove(&mut s.graph, &ids);
        s.selected.retain(|id| s.graph.nodes.iter().any(|n| n.id == *id));
        s.changed();
    }
    let dup = take(Modifiers::COMMAND, Key::D);
    if take(Modifiers::COMMAND, Key::C) || dup { copy(ctx, s); }
    if take(Modifiers::COMMAND, Key::V) || dup { paste(ctx, s, if dup { Some(vec2(24.0, 24.0)) } else { None }, cv.pointer); }
    for (k, d) in [(Key::ArrowLeft, vec2(-8.0, 0.0)), (Key::ArrowRight, vec2(8.0, 0.0)), (Key::ArrowUp, vec2(0.0, -8.0)), (Key::ArrowDown, vec2(0.0, 8.0))] {
        if !s.selected.is_empty() && take(Modifiers::NONE, k) { for n in s.graph.nodes.iter_mut().filter(|n| s.selected.contains(&n.id)) { n.pos[0] += d.x; n.pos[1] += d.y; } s.dirty = true; }
    }
}

/// Copia os nos escolhidos (menos a saida) e os fios entre eles. Vale entre arquivos (fica na memoria do editor).
fn copy(ctx: &egui::Context, s: &State) {
    let nodes: Vec<sg::Node> = s.graph.nodes.iter().filter(|n| s.selected.contains(&n.id) && n.kind != "output").cloned().collect();
    let links: Vec<Link> = s.graph.links.iter().filter(|l| nodes.iter().any(|n| n.id == l.from) && nodes.iter().any(|n| n.id == l.to)).cloned().collect();
    if nodes.is_empty() { return; }
    ctx.data_mut(|d| d.insert_temp(Id::new("grafo-copia"), Arc::new((nodes, links))));
}
fn paste(ctx: &egui::Context, s: &mut State, shift: Option<Vec2>, at: Option<Pos2>) {
    let Some(clip) = ctx.data(|d| d.get_temp::<Arc<(Vec<sg::Node>, Vec<Link>)>>(Id::new("grafo-copia"))) else { return };
    let (nodes, links) = &*clip;
    let min = nodes.iter().fold(Pos2::new(f32::MAX, f32::MAX), |a, n| a.min(n.pos.into()));
    let off = shift.unwrap_or_else(|| at.map_or(vec2(24.0, 24.0), |p| p - min));
    let mut map = HashMap::new();
    let first = sg::next_id(&s.graph);
    s.selected.clear();
    for (next, n) in (first..).zip(nodes.iter()) {
        let mut m = n.clone();
        m.id = next;
        map.insert(n.id, next);
        m.pos = graph::snap(Pos2::from(n.pos) + off, false).into();
        if let Some(name) = m.values.get("name").and_then(Value::as_str) { let free = sg::free_name(&s.graph, name); m.values.insert("name".into(), free.into()); }
        s.selected.insert(m.id);
        s.graph.nodes.push(m);
    }
    for l in links { s.graph.links.push(Link { from: map[&l.from], output: l.output.clone(), to: map[&l.to], input: l.input.clone() }); }
    s.changed();
}

/// Menu "Adicionar bloco" no mouse: busca com foco, grupos, setas, Enter e Esc. Com um fio, so os blocos que encaixam.
fn add_menu(ctx: &egui::Context, s: &mut State) {
    let Some(m) = s.add.as_mut() else { return };
    let from = m.from.clone();
    let fits = |k: &sg::Kind| match &from {
        None => k.group != Group::Output,
        Some(w) if w.out => k.group != Group::Output && k.inputs.iter().any(|i| input_accepts(i, w.ty)),
        Some(_) => k.group != Group::Output && !k.outputs.is_empty(),
    };
    let list: Vec<&sg::Kind> = sg::GROUPS.iter().flat_map(|g| sg::KINDS.iter().filter(move |k| k.group == *g)).filter(|k| fits(k) && matches(k.id, &m.query)).collect();
    m.cursor = m.cursor.min(list.len().saturating_sub(1));
    let mut chosen = None;
    let mut close = false;
    if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown)) { m.cursor = (m.cursor + 1).min(list.len().saturating_sub(1)); }
    if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp)) { m.cursor = m.cursor.saturating_sub(1); }
    if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) { chosen = list.get(m.cursor).map(|k| k.id); }
    if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) { close = true; }
    let area = egui::Area::new(Id::new("grafo-adicionar")).order(egui::Order::Foreground).fixed_pos(m.screen).constrain(true).show(ctx, |ui| {
        egui::Frame::new().fill(c::BG_ELEVATED).corner_radius(radius::MD).stroke(Stroke::new(1.0, c::BORDER_DEFAULT)).shadow(ui.style().visuals.popup_shadow).inner_margin(space::S8).show(ui, |ui| {
            ui.set_width(320.0);
            let r = ui.add(TextField::new(&mut m.query).hint(tg::ADICIONAR.get()).width(304.0));
            if !r.has_focus() && !r.lost_focus() { r.request_focus(); }
            if r.changed() { m.cursor = 0; }
            ui.add_space(space::S4);
            egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let mut last = None;
                if list.is_empty() { ui.label(RichText::new(tg::NADA_ENCONTRADO.get()).size(text::SMALL).color(c::TEXT_MUTED)); }
                for (i, k) in list.iter().enumerate() {
                    if last != Some(k.group) { last = Some(k.group); ui.add_space(space::S4); ui.label(RichText::new(group_name(k.group).to_uppercase()).size(text::CAPTION).color(c::TEXT_MUTED)); }
                    let r = row(ui, group_icon(k.group), kind_name(k.id), None);
                    if i == m.cursor { ui.painter().rect_filled(r.rect, radius::XS, c::BG_ACTIVE); r.scroll_to_me(None); }
                    let hint = hint_types(k);
                    ui.painter().text(r.rect.right_center() - vec2(space::S8, 0.0), egui::Align2::RIGHT_CENTER, hint, egui::FontId::proportional(text::CAPTION), c::TEXT_MUTED);
                    if r.clicked() { chosen = Some(k.id); }
                }
            });
        });
    });
    if area.response.clicked_elsewhere() && chosen.is_none() { close = true; }
    if let Some(k) = chosen {
        let (at, from) = (m.at, m.from.clone());
        s.add = None;
        add_node(s, k, at, from);
    } else if close { s.add = None; }
}

/// "numero → numero" ao lado do nome no menu.
fn hint_types(k: &sg::Kind) -> String {
    let t = |p: PinTy| match p { PinTy::Fixed(t) => ty_name(t), PinTy::Dyn => "·" };
    let i = k.inputs.first().map(|i| t(i.ty)).unwrap_or("");
    let o = k.outputs.first().map(|o| t(o.ty)).unwrap_or("");
    if i.is_empty() { o.to_lowercase() } else { format!("{} → {}", i.to_lowercase(), o.to_lowercase()) }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Projeto de teste com os exemplos em `shaders/`.
    fn projeto(nome: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("forja-grafo-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        for (n, _) in sg::LIBRARY { sg::install(&root, n).unwrap(); }
        root
    }

    #[test]
    fn todo_bloco_tem_nome_nos_dois_idiomas() {
        for k in sg::KINDS {
            assert_ne!(kind_name(k.id), "?", "{}", k.id);
            for i in k.inputs { assert_ne!(pin_label(k.id, i.name), "?", "{}.{}", k.id, i.name); }
            for o in k.outputs { assert_ne!(pin_label(k.id, o.name), "?", "{}.{}", k.id, o.name); }
        }
        assert!(matches("mix", "lerp") && matches("mix", "MISTUR") && matches("mix", "Mix"));
        assert!(!matches("mix", "ruido"));
        assert!(matches("noise", "ruído"));
        // Erro no idioma da tela, com o valor no lugar.
        let mut g = sg::starter();
        g.nodes[1].values.insert("name".into(), "9x".into());
        let e = sg::validate(&g).and_then(|_| sg::generate(&g, "g").map(|_| ())).unwrap_err();
        assert_eq!(error_text(&e), "O nome de parâmetro '9x' não vale: use letras, números e _");
        crate::ds::texts::trocar_idioma(1);
        assert!(error_text(&e).starts_with("Parameter name '9x' is not valid"));
        crate::ds::texts::trocar_idioma(0);
        for code in ["bad_name", "bad_color", "image_spaces", "repeated_id", "unknown_kind", "no_output", "two_outputs", "missing_block", "no_output_pin", "no_input_pin", "texture_only", "two_wires", "repeated_name", "too_many_params", "too_many_textures", "loop", "no_value", "only_pixel", "only_point", "compile", "file"] {
            let e = sg::Error { node: None, code, args: vec![], message: "english".into() };
            assert_ne!(error_text(&e), "english", "{code} sem texto no catalogo");
        }
    }

    /// LEVE: aberta e parada nao pede quadro; uma mudanca so salva 250 ms depois de terminar (um passo de desfazer);
    /// fechar tira o estado da memoria.
    #[test]
    fn aba_parada_nao_pede_quadro_e_salva_depois_de_250_ms() {
        let root = projeto("parada");
        let ctx = crate::ds::photo::contexto();
        let relogio = std::cell::Cell::new(0.0);
        let input = |dt: f64| { relogio.set(relogio.get() + dt); egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 480.0))), time: Some(relogio.get()), ..Default::default() } };
        let mut ed = Ed::default();
        let t = std::time::Instant::now();
        open(&ctx, &root, "shaders/water_foam.shadergraph.json").unwrap();
        let mut esperas = vec![];
        for _ in 0..6 {
            let mut out = ctx.run_ui(input(1.0), |ui| show(ui, &mut ed));
            out.textures_delta.clear();
            esperas.push(out.viewport_output.get(&egui::ViewportId::ROOT).map(|v| v.repaint_delay));
        }
        let ms = t.elapsed().as_secs_f64() * 1000.0 / 6.0;
        eprintln!("grafo water_foam (33 blocos): {ms:.1} ms por quadro (debug), pedido de quadro parado: {:?}", esperas.last());
        assert_eq!(*esperas.last().unwrap(), Some(std::time::Duration::MAX), "aberta e parada nao pede quadro");
        let wgsl = root.join("shaders/water_foam.wgsl");
        let antes = std::fs::read_to_string(&wgsl).unwrap();
        // Uma mudanca (como a de um campo que perdeu o foco): ainda nao salva; 250 ms depois, salva uma vez.
        {
            let sh = shared(&ctx).unwrap();
            let mut s = sh.lock().unwrap();
            s.graph.nodes.iter_mut().find(|n| n.id == 2).unwrap().values.insert("default".into(), "#102030".into());
            s.changed();
        }
        let mut out = ctx.run_ui(input(0.05), |ui| show(ui, &mut ed));
        out.textures_delta.clear();
        assert_eq!(std::fs::read_to_string(&wgsl).unwrap(), antes, "logo depois da mudanca, nada gravado");
        assert!(out.viewport_output[&egui::ViewportId::ROOT].repaint_delay <= std::time::Duration::from_millis(250), "pede o quadro da hora de salvar");
        ctx.run_ui(input(0.3), |ui| show(ui, &mut ed)).textures_delta.clear();
        assert!(std::fs::read_to_string(&wgsl).unwrap().contains("// @param deep color = #102030"), "salvou depois de 250 ms");
        { let sh = shared(&ctx).unwrap(); let mut s = sh.lock().unwrap(); assert_eq!(s.undo.len(), 1); s.step(true); }
        assert!(std::fs::read_to_string(&wgsl).unwrap().contains("// @param deep color = #0b3a5c"), "desfazer volta o arquivo");
        close(&ctx);
        assert!(shared(&ctx).is_none(), "fechada nao guarda nada");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Fotos sem janela para a revisao da Yasmin (FORJA_FOTOS=pasta): grafo com muitos blocos, erro e bloco solto,
    /// fio sendo puxado (pinos que aceitam), grafo vazio e o menu "Adicionar bloco".
    #[test]
    fn fotos_do_grafo() {
        let Some(dir) = crate::ds::photo::pasta() else { return };
        let root = projeto("fotos");
        let cena = |nome: &str, arquivo: &str, prep: &dyn Fn(&mut State)| {
            let first = std::cell::Cell::new(true);
            let mut ed = Ed::default();
            let img = crate::ds::photo::foto(1280.0, 520.0, 6, |ui| {
                if first.replace(false) { open(ui.ctx(), &root, arquivo).unwrap(); }
                // O fio puxado precisa voltar a cada quadro: sem botao apertado, o painel o solta.
                if let Some(sh) = shared(ui.ctx()) && let Ok(mut s) = sh.lock() && s.framed && (!s.space_used || nome == "fio") { prep(&mut s); s.space_used = true; }
                show(ui, &mut ed);
            });
            crate::ds::photo::gravar(&img, &dir.join(format!("grafo-{nome}.png")));
        };
        for (lang, tag) in [(0, "pt"), (1, "en")] {
            crate::ds::texts::trocar_idioma(lang);
            cena(&format!("agua-{tag}"), "shaders/water_foam.shadergraph.json", &|_| {});
            cena(&format!("dissolver-{tag}"), "shaders/dissolve.shadergraph.json", &|_| {});
            cena(&format!("bandeira-{tag}"), "shaders/flag.shadergraph.json", &|_| {});
        }
        crate::ds::texts::trocar_idioma(0);
        // Erro no nome de um parametro e um bloco solto (55%).
        cena("erro-e-solto", "shaders/edge_light.shadergraph.json", &|s| {
            s.graph.nodes.iter_mut().find(|n| n.id == 4).unwrap().values.insert("name".into(), "9x".into());
            let n = sg::new_node(&s.graph, "sin", [400.0, 260.0]);
            s.graph.nodes.push(n);
            s.selected = BTreeSet::from([8]);
            s.recompute();
            // Enquadra de novo (F) com o bloco novo dentro.
            s.framed = false;
        });
        // Fio puxado de uma saida de cor: os pinos que aceitam crescem, os outros caem para 30%.
        cena("fio", "shaders/edge_light.shadergraph.json", &|s| { s.wire = Some(Wire { node: 3, pin: "rgb", out: true, ty: Ty::Vec3 }); });
        // Grafo vazio (so a saida) e o menu de adicionar aberto.
        std::fs::write(root.join("shaders/vazio.shadergraph.json"), sg::to_text(&Graph { nodes: vec![sg::Node { id: 1, kind: "output".into(), pos: [0.0, 0.0], values: Default::default() }], ..Graph::default() })).unwrap();
        cena("vazio", "shaders/vazio.shadergraph.json", &|_| {});
        cena("adicionar", "shaders/vazio.shadergraph.json", &|s| { s.add = Some(AddMenu { at: pos2(-300.0, -80.0), screen: pos2(380.0, 90.0), from: None, query: String::new(), cursor: 2 }); });
        let _ = std::fs::remove_dir_all(&root);
    }
}
