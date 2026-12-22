//! Linha do tempo simples: marcas (keyframes) por campo, salvas na cena. A conta fica aqui, sem motor
//! grafico: o jogo toca, o editor mostra a previa e a validacao conferem com o mesmo codigo.
use crate::{V3, curve::Curve, parse_color};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What an animation changes on the object. Used by `tween` and by the timeline.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Field {
    /// Position in meters [x, y, z]
    Position,
    /// Rotation in degrees [x, y, z]. On the timeline it can turn more than once (360, 720)
    Rotation,
    /// Size [x, y, z]; 1 = original
    Scale,
    /// "#rrggbb" color of the mesh, sprite, light, text or screen item
    Color,
    /// Light strength: lux for the sun, lumens for point and spot
    Intensity,
    /// Transparency: 1 = solid, 0 = invisible
    Alpha,
}
/// Tipo do valor de cada campo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Vector, Color, Number }
impl Field {
    pub const ALL: [Field; 6] = [Field::Position, Field::Rotation, Field::Scale, Field::Color, Field::Intensity, Field::Alpha];
    pub fn name(self) -> &'static str {
        match self { Field::Position => "position", Field::Rotation => "rotation", Field::Scale => "scale", Field::Color => "color", Field::Intensity => "intensity", Field::Alpha => "alpha" }
    }
    pub fn parse(s: &str) -> Option<Field> { Self::ALL.into_iter().find(|f| f.name() == s) }
    pub fn names() -> String { Self::ALL.map(Field::name).join(", ") }
    pub fn kind(self) -> Kind {
        match self { Field::Position | Field::Rotation | Field::Scale => Kind::Vector, Field::Color => Kind::Color, Field::Intensity | Field::Alpha => Kind::Number }
    }
}

/// Animation made of keyframes, played on the object itself. In scripts: play_timeline(id) and stop(id);
/// at the end (without loop), the object's script gets on_timeline_end().
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Timeline {
    /// Starts on its own when the scene opens. false = waits for play_timeline(id)
    pub autoplay: bool,
    /// Goes back to the start when it reaches the end
    pub looped: bool,
    /// One track per field that changes
    pub tracks: Vec<TimelineTrack>,
    /// Animations of the model or sprite that start at given moments ("at 1.2 s play jump")
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub clips: Vec<ClipMark>,
    /// Virtual cameras the game camera goes to at given moments ("at 3 s go to the side camera")
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cameras: Vec<CameraMark>,
    /// Blend shapes of the model (morph targets of the .glb, like smile or blink), with keys from 0 to 1
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub shapes: Vec<ShapeTrack>,
}
impl Default for Timeline { fn default() -> Self { Self { autoplay: true, looped: false, tracks: vec![], clips: vec![], cameras: vec![], shapes: vec![] } } }

/// Keys of one blend shape of the model, by its name in the .glb.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ShapeTrack {
    pub name: String,
    /// value from 0 to 1
    #[serde(default)]
    pub keys: Vec<Keyframe>,
}
impl ShapeTrack {
    /// Peso em `t` segundos, com as mesmas curvas das outras trilhas.
    pub fn sample(&self, t: f32) -> Option<f32> {
        match sample_keys(&self.keys, Field::Alpha, t)? { Sample::Number(n) => Some(n), _ => None }
    }
}

/// Key that hands the game camera to a virtual camera, ahead of the priorities.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CameraMark {
    /// Seconds from the start
    pub time: f32,
    /// id of the object with virtual_camera. "" = back to the priorities
    pub camera: String,
    /// Seconds of the smooth change. Without this, the blend of the virtual camera
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blend: Option<f32>,
}

/// Key that plays an animation of the object's model or sprite, by name.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ClipMark {
    /// Seconds from the start
    pub time: f32,
    /// Animation name, as in play_animation
    pub animation: String,
    /// Plays once and stops on the last pose. false = repeats until the next key
    #[serde(default, skip_serializing_if = "is_false")]
    pub once: bool,
    /// Seconds of blending with the previous pose (model only)
    #[serde(default = "clip_fade", skip_serializing_if = "is_clip_fade")]
    pub fade: f32,
}
fn is_false(b: &bool) -> bool { !*b }
fn clip_fade() -> f32 { 0.2 }
fn is_clip_fade(f: &f32) -> bool { *f == clip_fade() }

/// A field's keys, in time order.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TimelineTrack {
    pub field: Field,
    #[serde(default)]
    pub keys: Vec<Keyframe>,
}
/// Field value at a moment.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Keyframe {
    /// Seconds from the start
    pub time: f32,
    /// [x, y, z] for position, rotation and scale; "#rrggbb" for color; a number for intensity and alpha
    pub value: KeyValue,
    /// How it reaches this key from the previous one
    #[serde(default, skip_serializing_if = "is_smooth")]
    pub curve: Curve,
}
fn is_smooth(c: &Curve) -> bool { *c == Curve::Smooth }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum KeyValue { Number(f32), Vector(V3), Color(String) }

/// Value computed at a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sample { Number(f32), Vector(V3), Color([f32; 4]) }

impl KeyValue {
    /// O valor no tipo do campo; None se nao combina (numero numa posicao, cor invalida...).
    pub fn sample(&self, f: Field) -> Option<Sample> {
        Some(match (f.kind(), self) {
            (Kind::Number, KeyValue::Number(n)) => Sample::Number(*n),
            (Kind::Vector, KeyValue::Vector(v)) => Sample::Vector(*v),
            // Um numero so num tamanho vale para os tres eixos.
            (Kind::Vector, KeyValue::Number(n)) if f == Field::Scale => Sample::Vector([*n; 3]),
            (Kind::Color, KeyValue::Color(c)) => Sample::Color(parse_color(c)?),
            _ => return None,
        })
    }
}
impl Sample {
    pub fn mix(self, b: Sample, k: f32) -> Sample {
        use crate::curve::{mix, mix_n};
        match (self, b) {
            (Sample::Number(a), Sample::Number(b)) => Sample::Number(mix(a, b, k)),
            (Sample::Vector(a), Sample::Vector(b)) => Sample::Vector(mix_n(a, b, k)),
            (Sample::Color(a), Sample::Color(b)) => Sample::Color(mix_n(a, b, k)),
            _ => if k < 0.5 { self } else { b },
        }
    }
}

impl TimelineTrack {
    /// Valor em `t` segundos. Antes da primeira marca vale a primeira; depois da ultima, a ultima.
    pub fn sample(&self, t: f32) -> Option<Sample> { sample_keys(&self.keys, self.field, t) }
}
fn sample_keys(keys: &[Keyframe], field: Field, t: f32) -> Option<Sample> {
    let first = keys.first()?;
    if t <= first.time || keys.len() == 1 { return first.value.sample(field); }
    // Primeira marca depois de t; marcas fora de ordem ficam como se estivessem na posicao delas.
    let i = keys.iter().position(|k| k.time > t).unwrap_or(keys.len());
    if i == keys.len() { return keys[i - 1].value.sample(field); }
    let (a, b) = (&keys[i - 1], &keys[i]);
    let span = b.time - a.time;
    let k = if span <= 0.0 { 1.0 } else { b.curve.at((t - a.time) / span) };
    Some(a.value.sample(field)?.mix(b.value.sample(field)?, k))
}
impl Timeline {
    /// Segundos ate a ultima marca.
    pub fn length(&self) -> f32 {
        let keys = self.tracks.iter().filter_map(|t| t.keys.iter().map(|k| k.time).reduce(f32::max));
        let shapes = self.shapes.iter().filter_map(|t| t.keys.iter().map(|k| k.time).reduce(f32::max));
        keys.chain(shapes).chain(self.clips.iter().map(|c| c.time)).chain(self.cameras.iter().map(|c| c.time)).fold(0.0, f32::max)
    }
    /// Todos os campos em `t` segundos (o loop fica com quem chama).
    pub fn sample(&self, t: f32) -> impl Iterator<Item = (Field, Sample)> + '_ {
        self.tracks.iter().filter_map(move |tr| Some((tr.field, tr.sample(t)?)))
    }
    /// Problemas em palavras simples, para a validacao da cena.
    pub fn problems(&self) -> Vec<String> {
        let mut out = vec![];
        let mut seen = vec![];
        for tr in &self.tracks {
            let f = tr.field.name();
            if seen.contains(&tr.field) { out.push(format!("the '{f}' track appears twice; merge the keys into one track")); }
            seen.push(tr.field);
            if tr.keys.is_empty() { out.push(format!("the '{f}' track has no keys; add at least one")); }
            for (i, k) in tr.keys.iter().enumerate() {
                if !k.time.is_finite() || k.time < 0.0 { out.push(format!("'{f}': time {} is not valid; use seconds from 0", k.time)); }
                if i > 0 && k.time < tr.keys[i - 1].time { out.push(format!("'{f}': keys must be in time order ({} comes after {})", k.time, tr.keys[i - 1].time)); }
                if k.value.sample(tr.field).is_none() {
                    let want = match tr.field.kind() { Kind::Vector => "[x, y, z]", Kind::Color => "\"#rrggbb\"", Kind::Number => "a number" };
                    out.push(format!("'{f}' at {} s: value {} doesn't fit; use {want}", k.time, serde_json::to_string(&k.value).unwrap_or_default()));
                }
            }
        }
        let mut names: Vec<&str> = vec![];
        for tr in &self.shapes {
            let n = tr.name.as_str();
            if n.trim().is_empty() { out.push("a shapes track has no name; use the blend shape name in the .glb".into()); }
            if names.contains(&n) { out.push(format!("the blend shape '{n}' appears twice in shapes; merge the keys into one track")); }
            names.push(n);
            if tr.keys.is_empty() { out.push(format!("the blend shape '{n}' has no keys; add at least one")); }
            for (i, k) in tr.keys.iter().enumerate() {
                if !k.time.is_finite() || k.time < 0.0 { out.push(format!("blend shape '{n}': time {} is not valid; use seconds from 0", k.time)); }
                if i > 0 && k.time < tr.keys[i - 1].time { out.push(format!("blend shape '{n}': keys must be in time order")); }
                if !matches!(k.value, KeyValue::Number(_)) { out.push(format!("blend shape '{n}' at {} s: use a number from 0 to 1", k.time)); }
            }
        }
        for c in &self.clips {
            if !c.time.is_finite() || c.time < 0.0 { out.push(format!("clips: time {} is not valid; use seconds from 0", c.time)); }
            if c.animation.trim().is_empty() { out.push(format!("clips at {} s: the animation name is missing", c.time)); }
            if !c.fade.is_finite() || c.fade < 0.0 { out.push(format!("clips at {} s: fade {} is not valid; use seconds, 0 or more", c.time, c.fade)); }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn tl(v: serde_json::Value) -> Timeline { serde_json::from_value(v).unwrap() }

    #[test]
    fn samples_between_keys_with_the_curve_of_the_next_key() {
        let t = tl(json!({"tracks": [
            {"field": "position", "keys": [{"time": 0, "value": [0, 10, 0]}, {"time": 2, "value": [4, 0, 0], "curve": "linear"}]},
            {"field": "alpha", "keys": [{"time": 1, "value": 0}, {"time": 3, "value": 1}]},
            {"field": "color", "keys": [{"time": 0, "value": "#000000"}, {"time": 1, "value": "#ffffff", "curve": "linear"}]},
            {"field": "scale", "keys": [{"time": 0, "value": 1}]},
        ]}));
        assert_eq!(t.length(), 3.0);
        assert!(t.autoplay && !t.looped);
        let at = |s: f32| t.sample(s).collect::<Vec<_>>();
        assert_eq!(at(1.0)[0], (Field::Position, Sample::Vector([2.0, 5.0, 0.0])));
        // Antes da primeira marca vale a primeira; depois da ultima, a ultima; smooth no meio = 0,5.
        assert_eq!(at(0.0)[1].1, Sample::Number(0.0));
        assert_eq!(at(2.0)[1].1, Sample::Number(0.5));
        assert_eq!(at(9.0)[1].1, Sample::Number(1.0));
        assert_eq!(at(0.5)[2].1, Sample::Color([0.5, 0.5, 0.5, 1.0]));
        assert_eq!(at(0.5)[3].1, Sample::Vector([1.0; 3]));
    }
    #[test]
    fn clips_count_in_the_length_and_save_small() {
        let t = tl(json!({"tracks": [{"field": "alpha", "keys": [{"time": 0, "value": 1}, {"time": 1, "value": 0}]}],
            "clips": [{"time": 1.2, "animation": "pular", "once": true}, {"time": 2, "animation": "andar"}]}));
        assert_eq!(t.length(), 2.0);
        assert_eq!(t.clips[1], ClipMark { time: 2.0, animation: "andar".into(), once: false, fade: 0.2 });
        let v = serde_json::to_value(&t).unwrap();
        assert_eq!(v["clips"][1], json!({"time": 2.0, "animation": "andar"}), "once e fade padrao nao vao para o arquivo");
        assert!(serde_json::to_value(Timeline::default()).unwrap().get("clips").is_none(), "sem marcas, nada no arquivo");
        let bad = tl(json!({"clips": [{"time": -1, "animation": " "}]}));
        let p = bad.problems().join(" | ");
        assert!(p.contains("time -1 is not valid") && p.contains("name is missing"), "{p}");
    }
    #[test]
    fn blend_shape_tracks_sample_and_check() {
        let t = tl(json!({"shapes": [{"name": "smile", "keys": [{"time": 0, "value": 0}, {"time": 2, "value": 1, "curve": "linear"}]}]}));
        assert_eq!(t.length(), 2.0);
        assert_eq!(t.shapes[0].sample(0.5), Some(0.25));
        assert!(t.problems().is_empty());
        assert!(serde_json::to_value(Timeline::default()).unwrap().get("shapes").is_none());
        let bad = tl(json!({"shapes": [{"name": "a", "keys": [{"time": 0, "value": [1, 2, 3]}]}, {"name": "a"}]}));
        let p = bad.problems().join(" | ");
        assert!(p.contains("use a number") && p.contains("appears twice") && p.contains("no keys"), "{p}");
    }
    #[test]
    fn rotation_goes_past_one_turn() {
        let t = tl(json!({"tracks": [{"field": "rotation", "keys": [{"time": 0, "value": [0, 0, 0]}, {"time": 1, "value": [0, 720, 0], "curve": "linear"}]}]}));
        assert_eq!(t.sample(0.75).next().unwrap().1, Sample::Vector([0.0, 540.0, 0.0]));
    }
    #[test]
    fn saves_small_and_reads_back() {
        let t = tl(json!({"looped": true, "tracks": [{"field": "intensity", "keys": [{"time": 0, "value": 100}, {"time": 1.5, "value": 900, "curve": "bounce"}]}]}));
        let v = serde_json::to_value(&t).unwrap();
        assert_eq!(v["tracks"][0]["keys"][0], json!({"time": 0.0, "value": 100.0}), "curva padrao nao vai para o arquivo");
        assert_eq!(v["tracks"][0]["keys"][1]["curve"], "bounce");
        assert_eq!(serde_json::from_value::<Timeline>(v).unwrap(), t);
        assert!(serde_json::from_value::<Timeline>(json!({"tracks": [{"field": "brilho", "keys": []}]})).is_err());
    }
    #[test]
    fn explains_problems() {
        let t = tl(json!({"tracks": [
            {"field": "position", "keys": [{"time": 2, "value": 5}, {"time": 1, "value": [0, 0, 0]}]},
            {"field": "color", "keys": [{"time": 0, "value": "azul"}]},
            {"field": "color", "keys": []},
        ]}));
        let p = t.problems().join(" | ");
        for want in ["value 5.0 doesn't fit; use [x, y, z]", "in time order", "\"azul\" doesn't fit", "appears twice", "has no keys"] { assert!(p.contains(want), "{want}: {p}"); }
        assert!(Timeline::default().problems().is_empty());
    }
    #[test]
    fn field_names() {
        for f in Field::ALL { assert_eq!(Field::parse(f.name()), Some(f)); assert_eq!(serde_json::to_value(f).unwrap(), json!(f.name())); }
        assert_eq!(Field::names(), "position, rotation, scale, color, intensity, alpha");
    }
}
