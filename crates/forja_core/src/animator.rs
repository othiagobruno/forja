//! Animator: maquina de estados das animacoes de um modelo (estados, parametros, transicoes, blend trees,
//! camadas com mascara de ossos e eventos). A conta fica aqui, sem motor grafico, como a timeline: o jogo toca,
//! o editor mostra e a validacao confere com o mesmo codigo. O runtime so troca pesos e tempos dos clipes.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// State machine for the model's animations: each state plays an animation or a blend tree, parameters set by
/// scripts choose the transitions, and extra layers play over part of the body (bone mask). Needs model. In
/// scripts: set_param, set_trigger, state and set_layer_weight; play_animation(id, state) jumps to a state
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Animator {
    /// Project file with the parameters and layers (animators/<name>.animator.json), shared by every object that
    /// uses it. Without it, the parameters and layers below
    #[serde(skip_serializing_if = "Option::is_none")]
    pub controller: Option<String>,
    /// Values read by the transitions and blend trees. Scripts change them with set_param and set_trigger
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<Parameter>,
    /// The first layer moves the whole body; each next one plays over the ones before, on the bones of its mask
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<Layer>,
    /// Root motion: the hips walking forward in the animation move the object instead (the body stays over it). For
    /// animations made to move, like Mixamo without "In Place"
    #[serde(skip_serializing_if = "is_false")]
    pub root_motion: bool,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Parameter {
    pub name: String,
    #[serde(default, skip_serializing_if = "is_number")]
    pub kind: ParamKind,
    /// Value at the start: a number, or true/false for bool
    #[serde(default, skip_serializing_if = "ParamValue::is_zero")]
    pub value: ParamValue,
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ParamKind {
    /// Any number, like speed or direction
    #[default]
    Number,
    /// Whole number, like a weapon kind (set_param rounds it)
    Int,
    /// true or false, like grounded
    Bool,
    /// Turns on with set_trigger and turns off by itself when a transition uses it, like jump
    Trigger,
}
fn is_number(k: &ParamKind) -> bool { *k == ParamKind::Number }
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq)]
#[serde(untagged)]
pub enum ParamValue { Bool(bool), Number(f32) }
impl Default for ParamValue { fn default() -> Self { ParamValue::Number(0.0) } }
impl ParamValue {
    pub fn get(self) -> f32 { match self { ParamValue::Bool(b) => b as u8 as f32, ParamValue::Number(n) => n } }
    fn is_zero(&self) -> bool { self.get() == 0.0 }
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    pub name: String,
    /// From 0 to 1: how much this layer covers the ones before it (the first layer is always whole). In scripts:
    /// set_layer_weight
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub weight: f32,
    /// Bones this layer moves, each with everything under it ("Spine" = torso, arms and head). Empty = whole body
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mask: Vec<String>,
    /// true = its animations add their movement to the layers below (breathing, a nod, leaning, a hit), counted from
    /// the first frame of each one; false = they cover the layers below by the weight. Not on the first layer
    #[serde(default, skip_serializing_if = "is_false")]
    pub additive: bool,
    /// State at the start. Empty = the first one
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,
    pub states: Vec<State>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transitions: Vec<Transition>,
}

/// One box of the graph. With neither clip nor blend it plays nothing: on an upper layer, the body below shows.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct State {
    pub name: String,
    /// Animation it plays, by name (as in play_animation)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip: Option<String>,
    /// Several animations mixed by parameters: idle, walk and run by speed (1D), or by direction (2D)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blend: Option<BlendTree>,
    /// 1 = normal, 2 = twice as fast
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub speed: f32,
    /// Number parameter that multiplies the speed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed_param: Option<String>,
    /// Repeats. false = stops on the last pose and the script gets on_animation_end(state)
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub looped: bool,
    /// Script calls at moments of the animation (on the strongest one of a blend tree): the object's script
    /// function with that name, or on_animation_event(name) when there is none
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<AnimEvent>,
    /// Place of the box in the editor's graph window
    #[serde(default, skip_serializing_if = "is_origin")]
    pub position: [f32; 2],
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BlendTree {
    /// Number parameter on the first axis (speed, or sideways)
    pub x: String,
    /// Number parameter on the forward axis: 2D (direction). Empty = 1D
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<String>,
    /// The animations and where each one plays alone. All of them keep the same step: walk and run put the feet
    /// down together
    pub clips: Vec<BlendClip>,
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BlendClip {
    pub clip: String,
    /// Value of x where this animation plays alone
    #[serde(default)]
    pub x: f32,
    /// Value of y where this animation plays alone (2D only)
    #[serde(default, skip_serializing_if = "is_zero")]
    pub y: f32,
    /// 1 = normal, 2 = twice as fast (only this animation)
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub speed: f32,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    /// State it leaves. "*" = any state
    pub from: String,
    pub to: String,
    /// All must hold. None = leaves as soon as it can (with exit_time: at that point)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conditions: Vec<Condition>,
    /// Seconds of blending between the two
    #[serde(default = "fade", skip_serializing_if = "is_fade")]
    pub fade: f32,
    /// Waits for this point of the animation before leaving: 0 to 1, 1 = its end
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_time: Option<f32>,
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub param: String,
    /// "if" (bool true or trigger on, the default), "not", ">", "<", "==" or "!="
    #[serde(default, skip_serializing_if = "is_if")]
    pub op: Op,
    /// Number compared with >, <, == and !=
    #[serde(default, skip_serializing_if = "is_zero")]
    pub value: f32,
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Op {
    #[default]
    #[serde(rename = "if")]
    If,
    #[serde(rename = "not")]
    Not,
    #[serde(rename = ">")]
    Greater,
    #[serde(rename = "<")]
    Less,
    #[serde(rename = "==")]
    Equal,
    #[serde(rename = "!=")]
    NotEqual,
}
fn is_if(o: &Op) -> bool { *o == Op::If }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AnimEvent {
    /// Seconds from the start of the animation
    pub time: f32,
    /// Script function called (like footstep), or what on_animation_event(name) gets
    pub name: String,
}

/// Fim do nome do arquivo de animator do projeto.
pub const EXT: &str = ".animator.json";

fn one() -> f32 { 1.0 }
fn yes() -> bool { true }
fn is_one(v: &f32) -> bool { *v == 1.0 }
fn is_true(v: &bool) -> bool { *v }
fn is_false(v: &bool) -> bool { !*v }
fn is_zero(v: &f32) -> bool { *v == 0.0 }
fn is_origin(v: &[f32; 2]) -> bool { *v == [0.0; 2] }
fn fade() -> f32 { 0.2 }
fn is_fade(v: &f32) -> bool { *v == fade() }

impl State {
    /// Animacoes que o estado toca, na ordem dos pesos de `Run::motions`.
    pub fn clips(&self) -> Vec<&str> {
        match (&self.clip, &self.blend) {
            (_, Some(b)) => b.clips.iter().map(|c| c.clip.as_str()).collect(),
            (Some(c), None) => vec![c.as_str()],
            (None, None) => vec![],
        }
    }
}
impl Animator {
    /// O animator que vale: o do arquivo (`controller`, lido por `read`) com o root_motion do componente, ou este.
    pub fn resolve(&self, read: impl FnOnce(&str) -> Option<String>) -> Result<Animator, String> {
        let Some(path) = &self.controller else { return Ok(self.clone()) };
        if !path.ends_with(EXT) { return Err(format!("controller '{path}' must end in {EXT}")); }
        if !self.layers.is_empty() || !self.parameters.is_empty() { return Err(format!("use controller '{path}' or layers and parameters here, not both")); }
        let text = read(path).ok_or_else(|| format!("the controller file '{path}' does not exist"))?;
        let mut a: Animator = serde_json::from_str(&text).map_err(|e| format!("{path}:{}:{}: {e}", e.line(), e.column()))?;
        if a.controller.is_some() { return Err(format!("{path}: a controller file cannot point to another controller")); }
        a.root_motion |= self.root_motion;
        Ok(a)
    }
    /// Todos os nomes de animacao usados, sem repetir.
    pub fn clip_names(&self) -> Vec<&str> {
        let mut v: Vec<&str> = vec![];
        for c in self.layers.iter().flat_map(|l| l.states.iter().flat_map(|s| s.clips())) { if !v.contains(&c) { v.push(c); } }
        v
    }
    fn param(&self, name: &str) -> Option<usize> { self.parameters.iter().position(|p| p.name == name) }
    fn names_of(&self, kind: Option<ParamKind>) -> String {
        let v: Vec<&str> = self.parameters.iter().filter(|p| kind.is_none_or(|k| p.kind == k)).map(|p| p.name.as_str()).collect();
        if v.is_empty() { "add it to animator.parameters".into() } else { format!("use: {}", v.join(", ")) }
    }

    /// Problemas em palavras simples, para a validacao da cena (os nomes de animacao e de osso dependem do
    /// arquivo e ficam com o validate).
    pub fn problems(&self) -> Vec<String> {
        let mut out = vec![];
        let mut seen: Vec<&str> = vec![];
        for p in &self.parameters {
            if p.name.trim().is_empty() { out.push("a parameter has no name".into()); }
            if seen.contains(&p.name.as_str()) { out.push(format!("the parameter '{}' appears twice", p.name)); }
            seen.push(&p.name);
            if matches!(p.kind, ParamKind::Number | ParamKind::Int) && matches!(p.value, ParamValue::Bool(_)) { out.push(format!("the parameter '{}' is a number; use kind \"bool\" or a number value", p.name)); }
        }
        if self.layers.is_empty() { out.push("the animator has no layers; add one with its states".into()); }
        if self.layers.len() > 63 { out.push("the animator has more than 63 layers".into()); }
        if let Some(l) = self.layers.first() && !l.mask.is_empty() { out.push(format!("layer '{}': the first layer moves the whole body; remove its mask", l.name)); }
        if let Some(l) = self.layers.first() && l.additive { out.push(format!("layer '{}': the first layer cannot be additive, there is nothing below it; put the additive one above", l.name)); }
        let number = |p: &str, what: &str, out: &mut Vec<String>| match self.param(p) {
            None => out.push(format!("{what}: the parameter '{p}' does not exist; {}", self.names_of(Some(ParamKind::Number)))),
            Some(i) if !matches!(self.parameters[i].kind, ParamKind::Number | ParamKind::Int) => out.push(format!("{what}: the parameter '{p}' must be a number")),
            _ => {}
        };
        for l in &self.layers {
            let ln = &l.name;
            if l.states.is_empty() { out.push(format!("layer '{ln}' has no states")); }
            if !(0.0..=1.0).contains(&l.weight) { out.push(format!("layer '{ln}': weight {} is outside 0 to 1", l.weight)); }
            let mut names: Vec<&str> = vec![];
            for s in &l.states {
                let at = format!("layer '{ln}', state '{}'", s.name);
                if s.name.trim().is_empty() { out.push(format!("layer '{ln}': a state has no name")); }
                if names.contains(&s.name.as_str()) { out.push(format!("layer '{ln}': the state '{}' appears twice", s.name)); }
                names.push(&s.name);
                if s.clip.is_some() && s.blend.is_some() { out.push(format!("{at}: use clip or blend, not both")); }
                if !s.speed.is_finite() { out.push(format!("{at}: speed is not a number")); }
                if let Some(p) = &s.speed_param { number(p, &format!("{at}, speed_param"), &mut out); }
                if let Some(b) = &s.blend {
                    number(&b.x, &format!("{at}, blend.x"), &mut out);
                    if let Some(y) = &b.y { number(y, &format!("{at}, blend.y"), &mut out); }
                    if b.clips.is_empty() { out.push(format!("{at}: the blend tree has no clips")); }
                    for (i, c) in b.clips.iter().enumerate() {
                        if b.clips[..i].iter().any(|o| o.x == c.x && o.y == c.y) { out.push(format!("{at}: two clips at the same point ({}, {})", c.x, c.y)); }
                        if !(c.speed.is_finite() && c.speed > 0.0) { out.push(format!("{at}: the speed of '{}' must be greater than 0", c.clip)); }
                    }
                }
                for e in &s.events {
                    if !e.time.is_finite() || e.time < 0.0 { out.push(format!("{at}: event '{}' at {} is not valid; use seconds from 0", e.name, e.time)); }
                    if e.name.trim().is_empty() { out.push(format!("{at}: an event has no name")); }
                }
            }
            if let Some(s) = &l.start && !names.contains(&s.as_str()) { out.push(format!("layer '{ln}': the start state '{s}' does not exist; use: {}", names.join(", "))); }
            for t in &l.transitions {
                let at = format!("layer '{ln}', transition {} -> {}", t.from, t.to);
                if t.from != "*" && !names.contains(&t.from.as_str()) { out.push(format!("{at}: the state '{}' does not exist; use \"*\" or: {}", t.from, names.join(", "))); }
                if !names.contains(&t.to.as_str()) { out.push(format!("{at}: the state '{}' does not exist; use: {}", t.to, names.join(", "))); }
                if !t.fade.is_finite() || t.fade < 0.0 { out.push(format!("{at}: fade {} is not valid; use seconds, 0 or more", t.fade)); }
                if let Some(e) = t.exit_time && !(e.is_finite() && e >= 0.0) { out.push(format!("{at}: exit_time {e} is not valid; use 0 to 1")); }
                if t.from == "*" && t.conditions.is_empty() { out.push(format!("{at}: a transition from any state needs a condition, or it would restart all the time")); }
                for c in &t.conditions {
                    match self.param(&c.param) {
                        None => out.push(format!("{at}: the parameter '{}' does not exist; {}", c.param, self.names_of(None))),
                        Some(i) => {
                            let k = self.parameters[i].kind;
                            let cmp = matches!(c.op, Op::Greater | Op::Less | Op::Equal | Op::NotEqual);
                            if matches!(k, ParamKind::Number | ParamKind::Int) && !cmp { out.push(format!("{at}: '{}' is a number; compare it with >, <, == or !=", c.param)); }
                            if k == ParamKind::Trigger && c.op != Op::If { out.push(format!("{at}: '{}' is a trigger; leave op out", c.param)); }
                            if k == ParamKind::Bool && cmp { out.push(format!("{at}: '{}' is true or false; use op \"if\" or \"not\"", c.param)); }
                        }
                    }
                }
            }
        }
        out
    }
}

// ---------------------------------------------------------------- tocando

/// What the animator does while playing. Saved nowhere: starts again with the scene.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub params: Vec<f32>,
    pub layers: Vec<LayerRun>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct LayerRun {
    pub weight: f32,
    /// Estados com peso; o ultimo e o atual, os outros estao saindo na mistura
    pub playing: Vec<Playing>,
    fade: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Playing {
    pub state: usize,
    pub weight: f32,
    /// Voltas do estado: 0,5 = metade da animacao, 2 = duas voltas inteiras
    pub time: f32,
    /// Acabou de entrar: um evento no segundo 0 ainda toca
    fresh: bool,
}
/// O que um passo produziu, para o script.
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    /// on_animation_event(name)
    Event(String),
    /// Estado sem repeticao chegou ao fim: on_animation_end(state)
    Ended(String),
    /// Uma transicao levou a camada a este estado: on_state_enter(state)
    Entered(String),
}
/// Peso e segundo de uma animacao de um estado, para o runtime: camada, estado, posicao em `State::clips`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose { pub layer: usize, pub state: usize, pub clip: usize, pub weight: f32, pub seconds: f32 }

/// Peso de uma camada de cima contra tudo o que esta embaixo dela (o runtime mistura em cadeia: embaixo vale 1).
pub fn over(f: f32) -> f32 { let f = f.clamp(0.0, 0.9999); f / (1.0 - f) }

impl Run {
    pub fn new(def: &Animator) -> Self {
        let layers = def.layers.iter().map(|l| {
            let s = l.start.as_ref().and_then(|n| l.states.iter().position(|s| &s.name == n)).unwrap_or(0);
            let playing = if l.states.is_empty() { vec![] } else { vec![Playing { state: s, weight: 1.0, time: 0.0, fresh: true }] };
            LayerRun { weight: l.weight, playing, fade: 0.0 }
        }).collect();
        Self { params: def.parameters.iter().map(|p| p.value.get()).collect(), layers }
    }
    /// Estado atual da camada.
    pub fn state<'a>(&self, def: &'a Animator, layer: usize) -> Option<&'a str> {
        let p = self.layers.get(layer)?.playing.last()?;
        Some(def.layers[layer].states[p.state].name.as_str())
    }
    pub fn set_param(&mut self, def: &Animator, name: &str, v: f32) -> Result<(), String> {
        let i = def.param(name).ok_or_else(|| format!("the parameter '{name}' does not exist; {}", def.names_of(None)))?;
        self.params[i] = match def.parameters[i].kind { ParamKind::Number => v, ParamKind::Int => v.round(), _ => (v != 0.0) as u8 as f32 };
        Ok(())
    }
    pub fn trigger(&mut self, def: &Animator, name: &str) -> Result<(), String> {
        let i = def.param(name).ok_or_else(|| format!("the trigger '{name}' does not exist; {}", def.names_of(Some(ParamKind::Trigger))))?;
        if def.parameters[i].kind != ParamKind::Trigger { return Err(format!("'{name}' is not a trigger; use set_param")); }
        self.params[i] = 1.0;
        Ok(())
    }
    /// Camada pelo nome ou pelo numero (0 = a primeira).
    pub fn layer(def: &Animator, name: &str) -> Result<usize, String> {
        def.layers.iter().position(|l| l.name == name).or_else(|| name.parse().ok().filter(|i| *i < def.layers.len()))
            .ok_or_else(|| format!("the layer '{name}' does not exist; use: {}", def.layers.iter().map(|l| l.name.as_str()).collect::<Vec<_>>().join(", ")))
    }
    pub fn set_layer_weight(&mut self, layer: usize, w: f32) { if let Some(l) = self.layers.get_mut(layer) { l.weight = w.clamp(0.0, 1.0); } }
    /// Vai para o estado agora, com mistura (play_animation num objeto com animator).
    pub fn play(&mut self, def: &Animator, layer: usize, name: &str, fade: f32) -> Result<(), String> {
        let l = &def.layers[layer];
        let s = l.states.iter().position(|s| s.name == name)
            .ok_or_else(|| format!("the state '{name}' does not exist in layer '{}'; use: {}", l.name, l.states.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(", ")))?;
        self.enter(layer, s, fade);
        Ok(())
    }
    fn enter(&mut self, layer: usize, state: usize, fade: f32) {
        let l = &mut self.layers[layer];
        l.playing.retain(|p| p.state != state);
        let fade = if fade.is_finite() { fade.max(0.0) } else { 0.0 };
        if fade == 0.0 { l.playing.clear(); }
        // Muitas trocas seguidas: as mais antigas saem de vez.
        if l.playing.len() >= 4 { l.playing.remove(0); }
        l.playing.push(Playing { state, weight: if fade == 0.0 { 1.0 } else { 0.0 }, time: 0.0, fresh: true });
        l.fade = fade;
    }

    /// Pesos das animacoes do estado (somam 1), pela posicao dos parametros na blend tree.
    pub fn motions(&self, def: &Animator, s: &State) -> Vec<f32> {
        let Some(b) = &s.blend else { return if s.clip.is_some() { vec![1.0] } else { vec![] } };
        let get = |p: &str| def.param(p).map_or(0.0, |i| self.params[i]);
        let x = get(&b.x);
        match &b.y {
            None => weights_1d(&b.clips.iter().map(|c| c.x).collect::<Vec<_>>(), x),
            Some(y) => weights_2d(&b.clips.iter().map(|c| [c.x, c.y]).collect::<Vec<_>>(), [x, get(y)]),
        }
    }
    /// Segundos de uma volta do estado: a media das animacoes pelo peso, para os pes andarem juntos.
    fn length(&self, def: &Animator, s: &State, len: &impl Fn(&str) -> f32) -> f32 {
        let d: f32 = s.clips().iter().enumerate().zip(self.motions(def, s)).map(|((i, c), w)| len(c) / clip_speed(s, i) * w).sum();
        if d > 1e-4 { d } else { 1.0 }
    }

    /// Anda `dt` segundos: tempo dos estados, eventos, fim, transicoes e mistura. `len` da os segundos de cada
    /// animacao pelo nome.
    pub fn step(&mut self, def: &Animator, dt: f32, len: impl Fn(&str) -> f32, out: &mut Vec<Out>) {
        for li in 0..self.layers.len().min(def.layers.len()) {
            let ld = &def.layers[li];
            let n = self.layers[li].playing.len();
            if n == 0 { continue; }
            let mut moved = (0.0, 0.0);
            for k in 0..n {
                let p = &self.layers[li].playing[k];
                let s = &ld.states[p.state];
                let speed = s.speed * s.speed_param.as_ref().and_then(|q| def.param(q)).map_or(1.0, |i| self.params[i]);
                let d = self.length(def, s, &len);
                let before = p.time;
                let mut after = before + dt * speed / d;
                if !s.looped { after = after.clamp(0.0, 1.0); }
                if k == n - 1 {
                    moved = (before, after);
                    let fresh = p.fresh;
                    self.events(def, s, before, after, fresh, &len, out);
                    if !s.looped && before < 1.0 && after >= 1.0 { out.push(Out::Ended(s.name.clone())); }
                }
                let p = &mut self.layers[li].playing[k];
                (p.time, p.fresh) = (after, false);
            }
            // Transicoes do estado atual: as de qualquer estado primeiro, depois as dele, na ordem da lista.
            let cur = self.layers[li].playing[n - 1].state;
            let looped = ld.states[cur].looped;
            let name = ld.states[cur].name.as_str();
            let any = ld.transitions.iter().filter(|t| t.from == "*" && t.to != name);
            let mine = ld.transitions.iter().filter(|t| t.from == name);
            let go = any.chain(mine).find(|t| {
                let at = match t.exit_time { None => true, Some(e) => if looped { (moved.0 - e).floor() < (moved.1 - e).floor() } else { moved.1 >= e } };
                at && t.conditions.iter().all(|c| self.holds(def, c))
            });
            if let Some(t) = go {
                for c in &t.conditions { if let Some(i) = def.param(&c.param) && def.parameters[i].kind == ParamKind::Trigger { self.params[i] = 0.0; } }
                if let Some(to) = ld.states.iter().position(|s| s.name == t.to) { self.enter(li, to, t.fade); out.push(Out::Entered(t.to.clone())); }
            }
            // Mistura: o atual sobe ate 1 em `fade` segundos e os que saem dividem o resto.
            let l = &mut self.layers[li];
            let last = l.playing.len() - 1;
            let w = if l.fade > 0.0 { (l.playing[last].weight + dt / l.fade).min(1.0) } else { 1.0 };
            l.playing[last].weight = w;
            let others: f32 = l.playing[..last].iter().map(|p| p.weight).sum();
            for p in &mut l.playing[..last] { p.weight = if others > 0.0 { p.weight * (1.0 - w) / others } else { 0.0 }; }
            let mut i = 0;
            l.playing.retain(|p| { i += 1; i == last + 1 || p.weight > 1e-3 });
        }
    }
    fn holds(&self, def: &Animator, c: &Condition) -> bool {
        let Some(i) = def.param(&c.param) else { return false };
        let v = self.params[i];
        match c.op { Op::If => v != 0.0, Op::Not => v == 0.0, Op::Greater => v > c.value, Op::Less => v < c.value, Op::Equal => v == c.value, Op::NotEqual => v != c.value }
    }
    /// Eventos do estado atual que passaram entre `before` e `after` (em voltas), contados em segundos da
    /// animacao mais forte (estado sem animacao: em segundos de 1 s por volta).
    #[allow(clippy::too_many_arguments)]
    fn events(&self, def: &Animator, s: &State, before: f32, after: f32, fresh: bool, len: &impl Fn(&str) -> f32, out: &mut Vec<Out>) {
        if s.events.is_empty() { return; }
        let clips = s.clips();
        let w = self.motions(def, s);
        let l = (0..clips.len()).max_by(|a, b| w[*a].total_cmp(&w[*b])).map_or(1.0, |top| len(clips[top]));
        let at = |t: f32| if s.looped { t.fract() * l } else { t.min(1.0) * l };
        let (a, b) = (at(before), at(after));
        let wrapped = s.looped && after.floor() > before.floor();
        for e in &s.events {
            let t = e.time.min(l);
            let hit = if wrapped { t > a || t <= b } else if fresh { a <= t && t <= b } else { a < t && t <= b };
            if hit { out.push(Out::Event(e.name.clone())); }
        }
    }

    /// Peso final e segundo de cada animacao que toca agora. Camadas de cima ja vem com o peso contra as de
    /// baixo (`over`); um estado vazio nao toca nada e deixa ver o que esta embaixo. An additive layer adds its
    /// movement by its own weight: nothing below is covered.
    pub fn pose(&self, def: &Animator, len: impl Fn(&str) -> f32, mut f: impl FnMut(Pose)) {
        for (li, (ld, lr)) in def.layers.iter().zip(&self.layers).enumerate() {
            let full: f32 = lr.playing.iter().filter(|p| !ld.states[p.state].clips().is_empty()).map(|p| p.weight).sum();
            if full <= 0.0 { continue; }
            let scale = if li == 0 { 1.0 } else if ld.additive { lr.weight } else { over(lr.weight * full.min(1.0)) / full };
            for p in &lr.playing {
                let s = &ld.states[p.state];
                for (ci, (c, w)) in s.clips().into_iter().zip(self.motions(def, s)).enumerate() {
                    // Todas na mesma fase; a velocidade de cada uma so muda quanto dura a volta (`length`).
                    let l = len(c);
                    let seconds = if s.looped { p.time.fract() * l } else { p.time.min(1.0) * l };
                    f(Pose { layer: li, state: p.state, clip: ci, weight: scale * p.weight * w, seconds });
                }
            }
        }
    }
}

fn clip_speed(s: &State, i: usize) -> f32 { s.blend.as_ref().and_then(|b| b.clips.get(i)).map_or(1.0, |c| c.speed.max(1e-3)) }

/// 1D: cada animacao pesa 1 no seu ponto e cai em linha reta ate os vizinhos; fora das pontas, a da ponta.
pub fn weights_1d(at: &[f32], x: f32) -> Vec<f32> {
    let mut w = vec![0.0; at.len()];
    if at.is_empty() { return w; }
    let mut order: Vec<usize> = (0..at.len()).collect();
    order.sort_by(|a, b| at[*a].total_cmp(&at[*b]));
    let (lo, hi) = (order[0], order[order.len() - 1]);
    if x <= at[lo] { w[lo] = 1.0; return w; }
    if x >= at[hi] { w[hi] = 1.0; return w; }
    for p in order.windows(2) {
        let (a, b) = (p[0], p[1]);
        if x >= at[a] && x <= at[b] {
            let span = at[b] - at[a];
            let k = if span > 0.0 { (x - at[a]) / span } else { 0.0 };
            (w[a], w[b]) = (1.0 - k, k);
            break;
        }
    }
    w
}
/// 2D livre (gradient band): cada animacao perde peso conforme o ponto anda na direcao de outra. Serve para
/// qualquer arranjo: parado no meio, andar nas quatro direcoes, correr num circulo maior.
pub fn weights_2d(at: &[[f32; 2]], p: [f32; 2]) -> Vec<f32> {
    let n = at.len();
    let mut w = vec![0.0; n];
    if n == 1 { w[0] = 1.0; }
    if n <= 1 { return w; }
    for i in 0..n {
        let mut h = f32::MAX;
        for j in 0..n {
            if i == j { continue; }
            let ij = [at[j][0] - at[i][0], at[j][1] - at[i][1]];
            let ip = [p[0] - at[i][0], p[1] - at[i][1]];
            let d = ij[0] * ij[0] + ij[1] * ij[1];
            if d <= 0.0 { continue; }
            h = h.min(1.0 - (ip[0] * ij[0] + ip[1] * ij[1]) / d);
        }
        w[i] = if h == f32::MAX { 0.0 } else { h.max(0.0) };
    }
    let sum: f32 = w.iter().sum();
    if sum > 0.0 { w.iter_mut().for_each(|x| *x /= sum); } else {
        // Longe de tudo: a mais perto.
        let d = |i: usize| (at[i][0] - p[0]).powi(2) + (at[i][1] - p[1]).powi(2);
        let k = (0..n).min_by(|a, b| d(*a).total_cmp(&d(*b))).unwrap();
        w[k] = 1.0;
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn def(v: serde_json::Value) -> Animator { serde_json::from_value(v).unwrap() }
    fn len(c: &str) -> f32 { match c { "idle" => 2.0, "walk" => 1.0, "run" => 0.5, "jump" => 0.8, _ => 1.0 } }
    fn moving() -> Animator {
        def(json!({
            "parameters": [{"name": "speed"}, {"name": "grounded", "kind": "bool", "value": true}, {"name": "jump", "kind": "trigger"}],
            "layers": [{"name": "base", "states": [
                {"name": "move", "blend": {"x": "speed", "clips": [{"clip": "idle", "x": 0}, {"clip": "walk", "x": 1.5}, {"clip": "run", "x": 4}]},
                 "events": [{"time": 0.25, "name": "step"}]},
                {"name": "jump", "clip": "jump", "looped": false, "events": [{"time": 0, "name": "takeoff"}]},
                {"name": "fall", "clip": "idle"}],
              "transitions": [
                {"from": "*", "to": "jump", "conditions": [{"param": "jump"}], "fade": 0.1},
                {"from": "jump", "to": "move", "exit_time": 1.0, "conditions": [{"param": "grounded"}]},
                {"from": "move", "to": "fall", "conditions": [{"param": "grounded", "op": "not"}], "fade": 0}]}]
        }))
    }
    fn steps(r: &mut Run, d: &Animator, n: usize, dt: f32) -> Vec<Out> { let mut o = vec![]; for _ in 0..n { r.step(d, dt, len, &mut o); } o }

    #[test]
    fn reads_small_and_finds_no_problem() {
        let d = moving();
        assert!(d.problems().is_empty(), "{:?}", d.problems());
        let v = serde_json::to_value(&d).unwrap();
        assert_eq!(v["parameters"][0], json!({"name": "speed"}), "padroes nao vao para o arquivo");
        assert_eq!(v["parameters"][1], json!({"name": "grounded", "kind": "bool", "value": true}));
        assert_eq!(v["layers"][0]["transitions"][0]["conditions"][0], json!({"param": "jump"}));
        assert_eq!(serde_json::from_value::<Animator>(v).unwrap(), d);
        assert_eq!(d.clip_names(), ["idle", "walk", "run", "jump"]);
    }
    #[test]
    fn blend_1d_mixes_neighbours_and_keeps_the_step() {
        let d = moving();
        let mut r = Run::new(&d);
        assert_eq!(r.motions(&d, &d.layers[0].states[0]), [1.0, 0.0, 0.0]);
        r.set_param(&d, "speed", 0.75).unwrap();
        assert_eq!(r.motions(&d, &d.layers[0].states[0]), [0.5, 0.5, 0.0]);
        r.set_param(&d, "speed", 9.0).unwrap();
        assert_eq!(r.motions(&d, &d.layers[0].states[0]), [0.0, 0.0, 1.0]);
        // Entre andar (1 s) e correr (0,5 s) a volta dura a media pelo peso; as duas ficam na mesma fase.
        r.set_param(&d, "speed", 2.75).unwrap();
        steps(&mut r, &d, 2, 0.25);
        let mut got = vec![];
        r.pose(&d, len, |p| got.push(p));
        let walk = got.iter().find(|p| p.clip == 1).unwrap();
        let run = got.iter().find(|p| p.clip == 2).unwrap();
        assert!((walk.weight - 0.5).abs() < 1e-5 && (run.weight - 0.5).abs() < 1e-5);
        assert!((walk.seconds / 1.0 - run.seconds / 0.5).abs() < 1e-4, "fases diferentes: {walk:?} {run:?}");
        assert!((walk.seconds - 2.0 / 3.0).abs() < 1e-4, "0,5 s numa volta de 0,75 s: {walk:?}");
    }
    #[test]
    fn blend_2d_puts_each_clip_alone_on_its_point() {
        let pts = [[0.0, 0.0], [0.0, 1.0], [0.0, -1.0], [-1.0, 0.0], [1.0, 0.0]];
        for (i, p) in pts.iter().enumerate() {
            let w = weights_2d(&pts, *p);
            assert!((w[i] - 1.0).abs() < 1e-5, "ponto {i}: {w:?}");
        }
        let w = weights_2d(&pts, [0.5, 0.5]);
        assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-5);
        assert!(w[1] > 0.2 && w[4] > 0.2 && w[2] == 0.0 && w[3] == 0.0, "frente e direita: {w:?}");
        let far = weights_2d(&pts, [0.0, 9.0]);
        assert!((far[1] - 1.0).abs() < 1e-5, "{far:?}");
    }
    #[test]
    fn trigger_goes_from_any_state_blends_and_turns_off() {
        let d = moving();
        let mut r = Run::new(&d);
        r.trigger(&d, "jump").unwrap();
        let o = steps(&mut r, &d, 1, 1.0 / 60.0);
        assert_eq!(r.state(&d, 0), Some("jump"));
        assert_eq!(r.params[2], 0.0, "o gatilho desliga ao ser usado");
        assert_eq!(o, [Out::Entered("jump".into())]);
        // Mistura de 0,1 s: no meio, os dois pesam.
        let mut all = steps(&mut r, &d, 3, 1.0 / 60.0);
        let ws: Vec<f32> = r.layers[0].playing.iter().map(|p| p.weight).collect();
        assert_eq!(ws.len(), 2);
        assert!((ws.iter().sum::<f32>() - 1.0).abs() < 1e-4 && ws[1] > 0.3 && ws[1] < 0.8, "{ws:?}");
        // O pulo toca uma vez (0,8 s), avisa o fim e volta para move porque esta no chao.
        all.extend(steps(&mut r, &d, 60, 1.0 / 60.0));
        assert!(all.contains(&Out::Ended("jump".into())), "{all:?}");
        assert_eq!(r.state(&d, 0), Some("move"));
        assert_eq!(all.iter().filter(|x| **x == Out::Event("takeoff".into())).count(), 1, "evento no segundo 0 toca ao entrar: {all:?}");
    }
    #[test]
    fn conditions_and_exit_time_wait() {
        let d = moving();
        let mut r = Run::new(&d);
        r.set_param(&d, "grounded", 0.0).unwrap();
        steps(&mut r, &d, 1, 0.01);
        assert_eq!(r.state(&d, 0), Some("fall"));
        assert_eq!(r.layers[0].playing.len(), 1, "fade 0 corta na hora");
        assert!(r.set_param(&d, "voar", 1.0).unwrap_err().contains("speed, grounded, jump"));
        assert!(r.trigger(&d, "speed").unwrap_err().contains("not a trigger"));
        // exit_time numa volta: so sai quando passa do ponto.
        let e = def(json!({"layers": [{"name": "b", "states": [{"name": "a", "clip": "walk"}, {"name": "b", "clip": "idle"}],
            "transitions": [{"from": "a", "to": "b", "exit_time": 0.5, "fade": 0}]}]}));
        let mut r = Run::new(&e);
        steps(&mut r, &e, 4, 0.1);
        assert_eq!(r.state(&e, 0), Some("a"));
        steps(&mut r, &e, 2, 0.1);
        assert_eq!(r.state(&e, 0), Some("b"));
    }
    #[test]
    fn events_fire_once_per_loop_on_the_strongest_clip() {
        let d = moving();
        let mut r = Run::new(&d);
        r.set_param(&d, "speed", 1.5).unwrap();
        let o = steps(&mut r, &d, 300, 1.0 / 60.0);
        let n = o.iter().filter(|x| **x == Out::Event("step".into())).count();
        assert_eq!(n, 5, "5 s de andar com volta de 1 s: {o:?}");
        // Correndo (volta de 0,5 s) o mesmo evento conta em segundos da corrida: 0,25 s de cada volta.
        r.set_param(&d, "speed", 4.0).unwrap();
        let o = steps(&mut r, &d, 60, 1.0 / 60.0);
        assert_eq!(o.iter().filter(|x| **x == Out::Event("step".into())).count(), 2, "{o:?}");
    }
    #[test]
    fn int_rounds_and_clip_speed_shortens_its_loop() {
        let d = def(json!({"parameters": [{"name": "kind", "kind": "int"}, {"name": "x"}], "layers": [{"name": "b", "states": [
            {"name": "m", "blend": {"x": "x", "clips": [{"clip": "walk", "x": 0}, {"clip": "run2", "x": 1, "speed": 2}]}}]}]}));
        assert!(d.problems().is_empty(), "{:?}", d.problems());
        let mut r = Run::new(&d);
        r.set_param(&d, "kind", 2.6).unwrap();
        assert_eq!(r.params[0], 3.0);
        // run2 dura 1 s mas toca em dobro: sozinha, a volta do estado leva 0,5 s, e 0,2 s andam 0,4 s dela.
        r.set_param(&d, "x", 1.0).unwrap();
        steps(&mut r, &d, 1, 0.2);
        let mut got = vec![];
        r.pose(&d, len, |p| got.push(p));
        assert!((got[1].seconds - 0.4).abs() < 1e-4, "{got:?}");
    }
    #[test]
    fn upper_layer_covers_by_weight_and_empty_state_shows_below() {
        let d = def(json!({"parameters": [{"name": "wave", "kind": "bool"}], "layers": [
            {"name": "base", "states": [{"name": "idle", "clip": "idle"}]},
            {"name": "arms", "mask": ["Spine"], "states": [{"name": "none"}, {"name": "wave", "clip": "wave"}],
             "transitions": [{"from": "none", "to": "wave", "conditions": [{"param": "wave"}], "fade": 0.5}]}]}));
        assert!(d.problems().is_empty(), "{:?}", d.problems());
        let mut r = Run::new(&d);
        let weights = |r: &Run| { let mut v = vec![]; r.pose(&d, len, |p| v.push((p.layer, p.weight))); v };
        assert_eq!(weights(&r), [(0, 1.0)], "estado vazio: so a base");
        r.set_param(&d, "wave", 1.0).unwrap();
        steps(&mut r, &d, 1, 0.25);
        // Na metade da mistura a camada cobre metade: peso 1 contra 1 da base.
        let w = weights(&r);
        assert!((w[1].1 - 1.0).abs() < 1e-3, "{w:?}");
        steps(&mut r, &d, 2, 0.25);
        assert!(weights(&r)[1].1 > 1000.0, "inteira cobre tudo");
        r.set_layer_weight(1, 0.25);
        let w = weights(&r)[1].1;
        assert!((w / (1.0 + w) - 0.25).abs() < 1e-4, "{w}");
        assert_eq!(Run::layer(&d, "arms"), Ok(1));
        assert!(Run::layer(&d, "legs").unwrap_err().contains("base, arms"));
    }
    #[test]
    fn an_additive_layer_adds_by_its_own_weight() {
        let d = def(json!({"parameters": [{"name": "nod", "kind": "bool"}], "layers": [
            {"name": "base", "states": [{"name": "walk", "clip": "walk"}]},
            {"name": "head", "mask": ["Neck"], "additive": true, "states": [{"name": "none"}, {"name": "nod", "clip": "nod"}],
             "transitions": [{"from": "none", "to": "nod", "conditions": [{"param": "nod"}], "fade": 0.5}]}]}));
        assert!(d.problems().is_empty(), "{:?}", d.problems());
        assert_eq!(serde_json::to_value(&d).unwrap()["layers"][1]["additive"], true);
        assert!(serde_json::to_value(&d).unwrap()["layers"][0].get("additive").is_none(), "false does not go to the file");
        let mut r = Run::new(&d);
        let weights = |r: &Run| { let mut v = vec![]; r.pose(&d, len, |p| v.push((p.layer, p.weight))); v };
        r.set_param(&d, "nod", 1.0).unwrap();
        steps(&mut r, &d, 1, 0.25);
        // Half way through the fade, half of the movement; the base stays whole.
        assert_eq!(weights(&r), [(0, 1.0), (1, 0.5)]);
        steps(&mut r, &d, 2, 0.25);
        assert_eq!(weights(&r), [(0, 1.0), (1, 1.0)]);
        r.set_layer_weight(1, 0.25);
        assert_eq!(weights(&r), [(0, 1.0), (1, 0.25)]);
        let first = def(json!({"layers": [{"name": "base", "additive": true, "states": [{"name": "a", "clip": "walk"}]}]}));
        assert!(first.problems().iter().any(|p| p.contains("first layer cannot be additive")), "{:?}", first.problems());
    }
    #[test]
    fn controller_file_is_shared_and_keeps_root_motion() {
        let file = json!({"parameters": [{"name": "speed"}], "layers": [{"name": "base", "states": [{"name": "idle", "clip": "idle"}]}]}).to_string();
        let c = def(json!({"controller": "animators/hero.animator.json", "root_motion": true}));
        let a = c.resolve(|p| (p == "animators/hero.animator.json").then(|| file.clone())).unwrap();
        assert!(a.root_motion && a.layers.len() == 1 && a.controller.is_none());
        assert!(c.resolve(|_| None).unwrap_err().contains("does not exist"));
        assert!(c.resolve(|_| Some("{\"layers\": [}".into())).unwrap_err().starts_with("animators/hero.animator.json:1:"));
        assert!(def(json!({"controller": "a.json"})).resolve(|_| None).unwrap_err().contains("must end in .animator.json"));
        assert!(def(json!({"controller": "a.animator.json", "layers": [{"name": "b", "states": []}]})).resolve(|_| None).unwrap_err().contains("not both"));
        assert_eq!(Animator::default().resolve(|_| None).unwrap(), Animator::default());
    }
    #[test]
    fn problems_name_what_to_fix() {
        let d = def(json!({"parameters": [{"name": "speed"}, {"name": "go", "kind": "trigger"}], "layers": [{"name": "base", "mask": ["Hips"], "start": "nada",
            "states": [{"name": "a", "clip": "walk", "blend": {"x": "speed", "clips": []}}, {"name": "a", "speed_param": "go"}],
            "transitions": [{"from": "*", "to": "b"}, {"from": "a", "to": "a", "conditions": [{"param": "speed"}, {"param": "go", "op": ">"}, {"param": "x"}]}]}]}));
        let p = d.problems().join(" | ");
        for want in ["remove its mask", "start state 'nada'", "clip or blend, not both", "no clips", "appears twice", "speed_param: the parameter 'go' must be a number",
            "state 'b' does not exist", "needs a condition", "compare it with >", "is a trigger; leave op out", "the parameter 'x' does not exist"] {
            assert!(p.contains(want), "falta '{want}' em: {p}");
        }
        assert!(Animator::default().problems()[0].contains("no layers"));
    }
}
