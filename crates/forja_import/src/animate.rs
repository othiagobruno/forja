//! Animations written as data: which part moves, how and when. Becomes a .glb with animations only, the kind
//! `model.animations_from` already plays, so the game pays nothing new for it.
//!
//! Every value is in the character's own axes (right +X, up +Y, forward -Z), never in the axes of a bone: each program
//! builds bones its own way, and nobody can guess them. The same text works on a T pose, an A pose, Mixamo or Blender.
use crate::gltf::{Channel, Clip, Model, Node, Path as To};
use forja_core::{curve::Curve, glb::bone_key};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

type V = [f32; 3];
type Q = [f32; 4];
/// Samples per second written to the file.
const RATE: f32 = 30.0;
/// Where the written text lives inside the .glb: `animations[0].extras`.
pub const EXTRAS: &str = "forja_animation";

/// What a track changes.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Field {
    /// Degrees [x, y, z] from the rest pose, around the character's axes, carried along by the parent part.
    /// +x raises what points forward and swings a hanging leg or arm forward; +y turns left; +z tilts to the left
    Turn,
    /// Direction [x, y, z] the part points to, seen from the character (carried by the pelvis only). The best way to
    /// pose arms: [0, -1, 0] hangs down on any model, with arms out (T) or half down (A). A turn on the same part adds to it
    Point,
    /// Meters [x, y, z] (or leg lengths, see unit) away from the rest position. For the pelvis and for moving pieces
    Move,
    /// Size [x, y, z] or one number; 1 = original
    Scale,
    /// Puts a foot or hand somewhere, and the two bones above it bend to get there (knee, elbow).
    /// Foot: [x, y, z] from where it stands in the rest pose, so [0, 0, 0] is planted on the ground. Hand: from its shoulder
    Reach,
}
impl Field {
    fn name(self) -> &'static str { match self { Field::Turn => "turn", Field::Point => "point", Field::Move => "move", Field::Scale => "scale", Field::Reach => "reach" } }
    /// The same movement on the other side of the body.
    fn mirrored(self, v: V) -> V {
        match self { Field::Turn => [v[0], -v[1], -v[2]], Field::Scale => v, _ => [-v[0], v[1], v[2]] }
    }
}

/// [x, y, z], or one number for the same size on the three axes.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq)]
#[serde(untagged)]
pub enum Amount { One(f32), Three(V) }
impl Amount { pub fn v(self) -> V { match self { Amount::One(n) => [n; 3], Amount::Three(v) => v } } }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Key {
    /// Seconds from the start
    pub time: f32,
    pub value: Amount,
    /// How it reaches this key from the previous one. Without it, the movement flows through the keys without stopping.
    /// Use linear for a foot that stays on the ground while the body passes over it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub curve: Option<Curve>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Track {
    /// Body part (pelvis, spine, chest, neck, head, shoulder_left, upper_arm_left, forearm_left, hand_left, thigh_left,
    /// shin_left, foot_left, toes_left and the same with _right) or the exact name of a bone or piece of the model.
    /// On an object without a model: the id of a child, or "" for the object itself
    pub part: String,
    pub field: Field,
    pub keys: Vec<Key>,
    /// Also plays on the same part of the other side, mirrored, this fraction of the animation later: 0.5 = the other
    /// leg of a walk, 0 = both sides together
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mirror: Option<f32>,
    /// reach only: the side the knee or elbow goes to. Without it, knees go forward and elbows back
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bend: Option<V>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    /// Meters
    #[default]
    Meters,
    /// 1 = the leg of this model, from hip to ankle: the same walk fits a child and a giant
    Leg,
}

/// One animation.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Animation {
    pub seconds: f32,
    /// The end joins the start (walk, idle). false = plays once and stops (jump, hit)
    #[serde(rename = "loop", default)]
    pub looped: bool,
    /// What 1 means in move and reach
    #[serde(default)]
    pub unit: Unit,
    pub tracks: Vec<Track>,
}

macro_rules! lib { ($($n:literal),* $(,)?) => { &[$(($n, include_str!(concat!("../../forja_core/library/animations/", $n, ".animation.json")))),*] } }
/// Ready-made animations: data, for any model with two legs.
pub const LIBRARY: &[(&str, &str)] = lib!["idle", "jump", "run", "walk", "wave"];
pub fn library(name: &str) -> Option<Animation> {
    LIBRARY.iter().find(|l| l.0 == name).map(|l| serde_json::from_str(l.1).unwrap_or_else(|e| panic!("library animation {name}: {e}")))
}

impl Animation {
    /// Same movement in another length.
    pub fn stretch(&mut self, seconds: f32) {
        let k = seconds / self.seconds;
        for x in self.tracks.iter_mut().flat_map(|t| &mut t.keys) { x.time *= k; }
        self.seconds = seconds;
    }
    /// Changes what 1 means in move and reach.
    pub fn scale_distances(&mut self, k: f32) {
        for x in self.tracks.iter_mut().filter(|t| matches!(t.field, Field::Move | Field::Reach)).flat_map(|t| &mut t.keys) { x.value = Amount::Three(by(x.value.v(), k)); }
    }
    /// What is wrong, in simple words.
    pub fn problems(&self) -> Vec<String> {
        let mut out = vec![];
        if !(0.05..=60.0).contains(&self.seconds) { out.push(format!("seconds is {}; use 0.05 to 60", self.seconds)); }
        if self.tracks.is_empty() { out.push("there are no tracks; add at least one part that moves".into()); }
        for (i, t) in self.tracks.iter().enumerate() {
            let at = format!("track {i} ({} {})", if t.part.is_empty() { "the object" } else { &t.part }, t.field.name());
            if t.keys.is_empty() { out.push(format!("{at}: has no keys; add at least one")); }
            for (j, k) in t.keys.iter().enumerate() {
                if !k.time.is_finite() || k.time < 0.0 || k.time > self.seconds + 1e-3 { out.push(format!("{at}: time {} is outside the animation; use 0 to {}", k.time, self.seconds)); }
                if j > 0 && k.time <= t.keys[j - 1].time { out.push(format!("{at}: keys must be in time order, without repeating ({} comes after {})", k.time, t.keys[j - 1].time)); }
                if k.value.v().iter().any(|v| !v.is_finite()) { out.push(format!("{at}: the value at {} s is not a number", k.time)); }
                if matches!(k.value, Amount::One(_)) && t.field != Field::Scale { out.push(format!("{at}: the value at {} s must be [x, y, z]", k.time)); }
                if t.field == Field::Point && len(k.value.v()) < 1e-3 { out.push(format!("{at}: the direction at {} s is zero; use something like [0, -1, 0]", k.time)); }
                if t.field == Field::Scale && k.value.v().iter().any(|v| *v <= 0.0) { out.push(format!("{at}: the size at {} s must be above 0", k.time)); }
            }
            if t.mirror.is_some_and(|m| !(0.0..1.0).contains(&m)) { out.push(format!("{at}: mirror must be from 0 to less than 1")); }
            if t.mirror.is_some_and(|m| m > 0.0) && !self.looped { out.push(format!("{at}: mirror with a delay only works with \"loop\": true; use 0 or write the other side")); }
            if t.bend.is_some() && t.field != Field::Reach { out.push(format!("{at}: bend only goes with reach")); }
        }
        out
    }
    /// Keys with the loop closed: without a key at the end, the first one comes back there.
    pub fn closed(&self, t: &Track) -> Vec<Key> {
        let mut k = t.keys.clone();
        if !self.looped || k.len() < 2 { return k; }
        if k[0].time > 1e-4 {
            // Starts in the middle: the value at 0 comes from the wrapped stretch, from the last key to the first.
            let (a, b) = (k.last().unwrap(), &k[0]);
            let span = self.seconds - a.time + b.time;
            let v = mix(a.value.v(), b.value.v(), b.curve.unwrap_or(Curve::Linear).at(if span > 1e-6 { (self.seconds - a.time) / span } else { 1.0 }));
            k.insert(0, Key { time: 0.0, value: Amount::Three(v), curve: None });
        }
        if k.last().unwrap().time < self.seconds - 1e-4 { k.push(Key { time: self.seconds, value: k[0].value, curve: k[0].curve }); }
        k
    }
}

// ---- math (no library: this crate only runs on the computer) ----
fn add(a: V, b: V) -> V { std::array::from_fn(|i| a[i] + b[i]) }
fn sub(a: V, b: V) -> V { std::array::from_fn(|i| a[i] - b[i]) }
fn mulv(a: V, b: V) -> V { std::array::from_fn(|i| a[i] * b[i]) }
fn by(a: V, k: f32) -> V { a.map(|x| x * k) }
fn dot(a: V, b: V) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn len(a: V) -> f32 { dot(a, a).sqrt() }
fn unit(a: V) -> Option<V> { let l = len(a); (l > 1e-6).then(|| by(a, 1.0 / l)) }
fn mix(a: V, b: V, k: f32) -> V { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k) }
const I: Q = [0.0, 0.0, 0.0, 1.0];
fn norm(q: Q) -> Q { let l = q.iter().map(|x| x * x).sum::<f32>().sqrt(); if l > 1e-9 { q.map(|x| x / l) } else { I } }
fn inv(q: Q) -> Q { [-q[0], -q[1], -q[2], q[3]] }
fn qm(a: Q, b: Q) -> Q {
    let ([ax, ay, az, aw], [bx, by, bz, bw]) = (a, b);
    norm([aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz])
}
fn rot(q: Q, v: V) -> V {
    let u = [q[0], q[1], q[2]];
    let t = by(cross(u, v), 2.0);
    add(add(v, by(t, q[3])), cross(u, t))
}
fn axis(a: V, rad: f32) -> Q { let (s, c) = (rad / 2.0).sin_cos(); [a[0] * s, a[1] * s, a[2] * s, c] }
/// Degrees, in the same order as the rotation of a scene object (Y, then X, then Z).
fn euler(d: V) -> Q { let [x, y, z] = d.map(f32::to_radians); qm(qm(axis([0.0, 1.0, 0.0], y), axis([1.0, 0.0, 0.0], x)), axis([0.0, 0.0, 1.0], z)) }
/// Shortest turn from one direction to the other.
fn arc(a: V, b: V) -> Q {
    let (Some(a), Some(b)) = (unit(a), unit(b)) else { return I };
    let d = dot(a, b);
    if d < -0.99999 {
        // Opposite: any axis across works.
        let side = unit(cross(a, [1.0, 0.0, 0.0])).or_else(|| unit(cross(a, [0.0, 1.0, 0.0]))).unwrap_or([0.0, 0.0, 1.0]);
        return axis(side, std::f32::consts::PI);
    }
    let c = cross(a, b);
    norm([c[0], c[1], c[2], 1.0 + d])
}

#[derive(Clone, Copy, Debug)]
struct Trs { t: V, r: Q, s: V }
impl Trs { fn then(self, c: Trs) -> Trs { Trs { t: add(self.t, rot(self.r, mulv(self.s, c.t))), r: qm(self.r, c.r), s: mulv(self.s, c.s) } } }

/// Position, turn and size from a node matrix (column by column).
fn split(m: &[f32]) -> Trs {
    let col = |c: usize| [m[c * 4], m[c * 4 + 1], m[c * 4 + 2]];
    let (a, b, c) = (col(0), col(1), col(2));
    let flip = if dot(cross(a, b), c) < 0.0 { -1.0 } else { 1.0 };
    let s = [len(a) * flip, len(b), len(c)].map(|x| if x.abs() < 1e-9 { 1e-9 } else { x });
    let (x, y, z) = (by(a, 1.0 / s[0]), by(b, 1.0 / s[1]), by(c, 1.0 / s[2]));
    let tr = x[0] + y[1] + z[2];
    let q = if tr > 0.0 { let k = (tr + 1.0).sqrt() * 2.0; [(y[2] - z[1]) / k, (z[0] - x[2]) / k, (x[1] - y[0]) / k, k / 4.0] }
        else if x[0] > y[1] && x[0] > z[2] { let k = (1.0 + x[0] - y[1] - z[2]).sqrt() * 2.0; [k / 4.0, (y[0] + x[1]) / k, (z[0] + x[2]) / k, (y[2] - z[1]) / k] }
        else if y[1] > z[2] { let k = (1.0 + y[1] - x[0] - z[2]).sqrt() * 2.0; [(y[0] + x[1]) / k, k / 4.0, (z[1] + y[2]) / k, (z[0] - x[2]) / k] }
        else { let k = (1.0 + z[2] - x[0] - y[1]).sqrt() * 2.0; [(z[0] + x[2]) / k, (z[1] + y[2]) / k, k / 4.0, (x[1] - y[0]) / k] };
    Trs { t: [m[12], m[13], m[14]], r: norm(q), s }
}

// ---- the model ----
struct Bone { name: String, parent: Option<usize>, rest: Trs, world: Trs, joint: bool }
/// Bones or pieces of a model, in the rest pose, parents before children.
pub struct Rig {
    bones: Vec<Bone>,
    /// Body part -> bone
    roles: BTreeMap<String, usize>,
    skinned: bool,
    /// From the character's axes to the axes of the file (a model that faces +Z is turned around)
    facing: Q,
    /// Hip to ankle, in meters
    pub leg: Option<f32>,
    pub low: V,
    pub high: V,
}

/// Body parts of the middle and the names programs give them, best first.
const MIDDLE: [(&str, &[&str]); 5] = [
    ("pelvis", &["hips", "pelvis", "hip"]), ("spine", &["spine", "spine01", "spine1", "torso", "abdomen"]),
    ("chest", &["upperchest", "spine2", "chest", "spine03", "spine02", "spine1"]), ("neck", &["neck", "neck01", "neck1"]), ("head", &["head"]),
];
const SIDES: [(&str, &[&str]); 8] = [
    ("shoulder", &["shoulder", "clavicle", "collar"]), ("upper_arm", &["upperarm", "arm"]), ("forearm", &["forearm", "lowerarm", "elbow"]), ("hand", &["hand", "wrist"]),
    ("thigh", &["upleg", "upperleg", "thigh"]), ("shin", &["lowerleg", "calf", "shin", "leg", "knee"]), ("foot", &["foot", "ankle"]), ("toes", &["toebase", "toes", "toe", "ball"]),
];
/// The same part on the other side: changes left and right in the name, whatever way it is written.
fn other_side(name: &str) -> Option<String> {
    for (a, b) in [("left", "right"), ("Left", "Right"), ("LEFT", "RIGHT")] {
        if name.contains(a) { return Some(name.replacen(a, b, 1)); }
        if name.contains(b) { return Some(name.replacen(b, a, 1)); }
    }
    for s in ['.', '_', '-', ' '] {
        for (a, b) in [("L", "R"), ("l", "r"), ("R", "L"), ("r", "l")] {
            if let Some(n) = name.strip_suffix(&format!("{s}{a}")) { return Some(format!("{n}{s}{b}")); }
            if let Some(n) = name.strip_prefix(&format!("{a}{s}")) { return Some(format!("{b}{s}{n}")); }
            if name.contains(&format!("{s}{a}{s}")) { return Some(name.replacen(&format!("{s}{a}{s}"), &format!("{s}{b}{s}"), 1)); }
        }
    }
    None
}

impl Rig {
    /// Reads the index of a .glb or .gltf (`glb_index`).
    pub fn new(j: &Value) -> Result<Rig, String> {
        let raw = j["nodes"].as_array().filter(|n| !n.is_empty()).ok_or("the model has no pieces")?;
        let nums = |v: &Value, d: &[f32]| -> Vec<f32> { v.as_array().filter(|a| a.len() == d.len()).map_or_else(|| d.to_vec(), |a| a.iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect()) };
        let mut up = vec![None; raw.len()];
        for (i, n) in raw.iter().enumerate() { for k in n["children"].as_array().into_iter().flatten().filter_map(Value::as_u64) { if let Some(c) = up.get_mut(k as usize) { *c = Some(i); } } }
        let joints: std::collections::HashSet<usize> = j["skins"].as_array().into_iter().flatten().flat_map(|s| s["joints"].as_array().into_iter().flatten()).filter_map(|x| x.as_u64().map(|x| x as usize)).collect();
        // Parents first.
        let mut order: Vec<usize> = (0..raw.len()).filter(|i| up[*i].is_none()).collect();
        let mut at = 0;
        while at < order.len() { let p = order[at]; order.extend((0..raw.len()).filter(|i| up[*i] == Some(p))); at += 1; }
        let place: BTreeMap<usize, usize> = order.iter().enumerate().map(|(new, old)| (*old, new)).collect();
        let mut bones: Vec<Bone> = vec![];
        let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
        let mut grow = |p: V| for c in 0..3 { low[c] = low[c].min(p[c]); high[c] = high[c].max(p[c]); };
        for &i in &order {
            let n = &raw[i];
            let rest = match n["matrix"].as_array() {
                Some(m) if m.len() == 16 => split(&nums(&n["matrix"], &[0.0; 16])),
                _ => {
                    let (t, r, s) = (nums(&n["translation"], &[0.0; 3]), nums(&n["rotation"], &I), nums(&n["scale"], &[1.0; 3]));
                    Trs { t: [t[0], t[1], t[2]], r: norm([r[0], r[1], r[2], r[3]]), s: [s[0], s[1], s[2]] }
                }
            };
            let parent = up[i].map(|p| place[&p]);
            let world = parent.map_or(rest, |p| bones[p].world.then(rest));
            if joints.contains(&i) { grow(world.t); }
            if n["skin"].is_null() && let Some(m) = n["mesh"].as_u64() {
                for p in j["meshes"][m as usize]["primitives"].as_array().into_iter().flatten() {
                    let a = &j["accessors"][p["attributes"]["POSITION"].as_u64().unwrap_or(u64::MAX) as usize];
                    let (lo, hi) = (nums(&a["min"], &[0.0; 3]), nums(&a["max"], &[0.0; 3]));
                    for c in 0..8 { grow(world.then(Trs { t: std::array::from_fn(|k| if c >> k & 1 == 0 { lo[k] } else { hi[k] }), r: I, s: [1.0; 3] }).t); }
                }
            }
            bones.push(Bone { name: n["name"].as_str().map_or_else(|| format!("GltfNode{i}"), Into::into), parent, rest, world, joint: joints.contains(&i) });
        }
        if low[0] > high[0] { (low, high) = ([-0.5, 0.0, -0.5], [0.5, 1.0, 0.5]); }
        let skinned = !joints.is_empty();
        // Bones stop at the ankle; the sole is on the ground, at 0.
        if skinned && low[1] > 0.0 && low[1] < 0.15 * high[1] { low[1] = 0.0; }
        let mut rig = Rig { bones, roles: BTreeMap::new(), skinned, facing: I, leg: None, low, high };
        rig.find_roles();
        if let (Some(&l), Some(&r)) = (rig.roles.get("thigh_left").or(rig.roles.get("upper_arm_left")), rig.roles.get("thigh_right").or(rig.roles.get("upper_arm_right"))) {
            let side = sub(rig.bones[r].world.t, rig.bones[l].world.t);
            // Quarter turns only: a pose a little twisted is not another facing.
            let quarter = (-side[2]).atan2(side[0]) / std::f32::consts::FRAC_PI_2;
            rig.facing = axis([0.0, 1.0, 0.0], quarter.round() * std::f32::consts::FRAC_PI_2);
        }
        rig.leg = rig.roles.get("foot_left").or(rig.roles.get("foot_right")).and_then(|f| rig.chain(*f)).map(|(a, b, c)| {
            let p = |i: usize| rig.bones[i].world.t;
            len(sub(p(b), p(a))) + len(sub(p(c), p(b)))
        }).filter(|l| *l > 1e-4);
        Ok(rig)
    }
    fn usable(&self, i: usize) -> bool { !self.skinned || self.bones[i].joint }
    fn find_roles(&mut self) {
        let short = |n: &str| { let k = bone_key(n); ["bip001", "bip01", "bip", "jbipc", "jbip", "def"].iter().find_map(|p| k.strip_prefix(p).filter(|r| r.len() > 2).map(String::from)).unwrap_or(k) };
        let keys: Vec<(String, usize)> = (0..self.bones.len()).filter(|i| self.usable(*i)).map(|i| (short(&self.bones[i].name), i)).collect();
        let find = |k: &str| keys.iter().find(|x| x.0 == k).map(|x| x.1);
        for (role, names) in MIDDLE { if let Some(i) = names.iter().find_map(|n| find(n)) { self.roles.insert(role.into(), i); } }
        // With a single spine bone, it is the spine; the chest is not the same bone again.
        if self.roles.get("chest") == self.roles.get("spine") { self.roles.remove("chest"); }
        for (side, letter) in [("left", "l"), ("right", "r")] {
            for (role, names) in SIDES {
                let hit = names.iter().find_map(|n| [format!("{side}{n}"), format!("{n}{side}"), format!("{n}{letter}"), format!("{letter}{n}")].iter().find_map(|k| find(k)));
                if let Some(i) = hit { self.roles.insert(format!("{role}_{side}"), i); }
            }
            // A leg in one piece ("leg-left") is the thigh.
            if !self.roles.contains_key(&format!("thigh_{side}")) && let Some(i) = self.roles.remove(&format!("shin_{side}")) { self.roles.insert(format!("thigh_{side}"), i); }
        }
    }
    /// Bone or piece by body part, exact name or the name without the program's prefix.
    pub fn find(&self, part: &str) -> Option<usize> {
        self.roles.get(part).copied().or_else(|| (0..self.bones.len()).find(|i| self.usable(*i) && self.bones[*i].name == part))
            .or_else(|| { let k = bone_key(part); (0..self.bones.len()).find(|i| !k.is_empty() && self.usable(*i) && bone_key(&self.bones[*i].name) == k) })
    }
    fn under(&self, mut i: usize, top: usize) -> bool { while let Some(p) = self.bones[i].parent { if p == top { return true; } i = p; } false }
    /// The two bones that bend to bring `tip` somewhere: (hip, knee, foot) or (shoulder, elbow, hand).
    fn chain(&self, tip: usize) -> Option<(usize, usize, usize)> {
        let role = self.role(tip).unwrap_or("");
        let named = |n: &str| self.roles.get(n).copied();
        let (a, b) = match role.split_once('_') {
            Some(("foot", s)) => (named(&format!("thigh_{s}")), named(&format!("shin_{s}"))),
            Some(("hand", s)) => (named(&format!("upper_arm_{s}")), named(&format!("forearm_{s}"))),
            _ => (None, None),
        };
        let b = b.filter(|b| self.under(tip, *b)).or(self.bones[tip].parent)?;
        let a = a.filter(|a| self.under(b, *a)).or(self.bones[b].parent)?;
        (self.usable(a) && self.usable(b)).then_some((a, b, tip))
    }
    fn role(&self, i: usize) -> Option<&str> { self.roles.iter().find(|r| *r.1 == i).map(|r| r.0.as_str()) }
    /// The same part on the other side of the body.
    pub fn other(&self, part: &str) -> Option<usize> { let n = other_side(part)?; self.find(&n) }
    /// The character looks to +Z: in the game it would walk backwards.
    pub fn backwards(&self) -> bool { rot(self.facing, [0.0, 0.0, -1.0])[2] > 0.5 }
    pub fn skinned(&self) -> bool { self.skinned }

    /// What the model has, for whoever writes the animation. Positions in the character's axes, in meters.
    pub fn describe(&self) -> Value {
        // f64: 1.3 instead of 1.2999999523. Adding 0 turns -0 into 0.
        let cut = |x: f32, k: f64| (x as f64 * k).round() / k + 0.0;
        let r = |v: V| v.map(|x| cut(x, 1000.0));
        let seen = |v: V| r(rot(inv(self.facing), v));
        let names = |i: usize| self.role(i).map_or_else(|| self.bones[i].name.clone(), String::from);
        // Fingers and tips are many and rarely animated: only their names.
        let shown: Vec<usize> = (0..self.bones.len()).filter(|i| self.usable(*i)).collect();
        let many = shown.len() > 40 && !self.roles.is_empty();
        let parts: Vec<Value> = shown.iter().filter(|i| !many || self.role(**i).is_some()).map(|&i| {
            let b = &self.bones[i];
            let mut v = json!({"part": names(i), "at": seen(b.world.t)});
            if self.role(i).is_some() { v["bone"] = json!(b.name); }
            if let Some(p) = b.parent.filter(|p| self.usable(*p)) { v["parent"] = json!(names(p)); }
            if let Some(d) = self.direction(i).and_then(unit) { v["points"] = json!(rot(inv(self.facing), d).map(|x| cut(x, 100.0))); }
            v
        }).collect();
        let mut out = json!({"skeleton": self.skinned, "size": r(sub(self.high, self.low)), "parts": parts});
        if many { out["other_bones"] = json!(shown.iter().filter(|i| self.role(**i).is_none()).map(|i| &self.bones[*i].name).collect::<Vec<_>>()); }
        if let Some(l) = self.leg { out["leg"] = json!(cut(l, 1000.0)); }
        if self.backwards() { out["warning"] = json!("the character looks to +Z, and forward is -Z: it would walk backwards. Import it again with turn_around true, or turn the object 180 degrees"); }
        if !self.skinned && self.bones.len() < 3 { out["warning"] = json!("the model is a single piece, without bones: it can move, turn and change size as a whole, but not bend. For a character that walks, bring a version with a skeleton (Mixamo adds one for free; see guide('mixamo'))"); }
        out
    }
    /// Where a bone points in the rest pose: to the next bone.
    fn direction(&self, i: usize) -> Option<V> {
        let next = self.role(i).and_then(|r| {
            let (n, s) = r.rsplit_once('_').filter(|x| x.1 == "left" || x.1 == "right").unwrap_or((r, ""));
            let to = match n { "pelvis" => "spine", "spine" => "chest", "chest" => "neck", "neck" => "head", "shoulder" => "upper_arm", "upper_arm" => "forearm", "forearm" => "hand", "thigh" => "shin", "shin" => "foot", "foot" => "toes", _ => return None };
            self.roles.get(&if s.is_empty() { to.to_string() } else { format!("{to}_{s}") }).copied().filter(|k| self.under(*k, i))
        });
        let next = next.or_else(|| (0..self.bones.len()).filter(|k| self.bones[*k].parent == Some(i)).max_by(|a, b| len(self.bones[*a].rest.t).total_cmp(&len(self.bones[*b].rest.t))));
        next.map(|n| sub(self.bones[n].world.t, self.bones[i].world.t)).filter(|d| len(*d) > 1e-5)
    }
    fn names(&self) -> String {
        let mut v: Vec<String> = self.roles.keys().cloned().collect();
        if v.len() < 4 { v = (0..self.bones.len()).filter(|i| self.usable(*i)).map(|i| self.bones[i].name.clone()).take(40).collect(); }
        v.join(", ")
    }
}

// ---- from text to poses ----
/// Values of a track over time: the keys, and the slope at each one for the flowing stretches.
struct Line { keys: Vec<(f32, V, Option<Curve>)>, slope: Vec<V> }
impl Line {
    fn new(keys: Vec<Key>, looped: bool, change: impl Fn(V) -> V) -> Line {
        let keys: Vec<(f32, V, Option<Curve>)> = keys.into_iter().map(|k| (k.time, change(k.value.v()), k.curve)).collect();
        let n = keys.len();
        let d = |i: usize| -> V { by(sub(keys[i + 1].1, keys[i].1), 1.0 / (keys[i + 1].0 - keys[i].0).max(1e-5)) };
        // Slopes that never go past a key: a planted foot does not sink into the ground between two keys.
        let soft = |a: V, b: V| -> V { std::array::from_fn(|c| if a[c] * b[c] <= 0.0 { 0.0 } else { 2.0 * a[c] * b[c] / (a[c] + b[c]) }) };
        let joined = looped && n > 2 && len(sub(keys[0].1, keys[n - 1].1)) < 1e-4;
        let slope = (0..n).map(|i| if n < 2 { [0.0; 3] } else if i > 0 && i < n - 1 { soft(d(i - 1), d(i)) } else if joined { soft(d(n - 2), d(0)) } else { [0.0; 3] }).collect();
        Line { keys, slope }
    }
    fn at(&self, t: f32) -> V {
        let k = &self.keys;
        let i = k.partition_point(|x| x.0 <= t);
        if i == 0 { return k[0].1; }
        if i == k.len() { return k[i - 1].1; }
        let (a, b) = (&k[i - 1], &k[i]);
        let h = b.0 - a.0;
        let u = (t - a.0) / h;
        if let Some(c) = b.2 { return mix(a.1, b.1, c.at(u)); }
        let (u2, u3) = (u * u, u * u * u);
        std::array::from_fn(|c| (2.0 * u3 - 3.0 * u2 + 1.0) * a.1[c] + (u3 - 2.0 * u2 + u) * h * self.slope[i - 1][c] + (3.0 * u2 - 2.0 * u3) * b.1[c] + (u3 - u2) * h * self.slope[i][c])
    }
}
struct Moving { bone: usize, field: Field, line: Line, late: f32, bend: Option<V> }

/// What came out, for whoever wrote it to judge.
#[derive(Serialize, Debug, Default)]
pub struct Report {
    pub seconds: f64,
    /// Parts that move
    pub moves: Vec<String>,
    /// Parts of a library animation this model does not have
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub skipped: Vec<String>,
    /// Meters per second the planted feet travel: move the object at this speed and they do not slide
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ground_speed: Option<f64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

struct Job<'a> { rig: &'a Rig, anim: &'a Animation, list: Vec<Moving>, k: f32 }
impl Job<'_> {
    fn get(&self, bone: usize, f: Field, t: f32) -> Option<V> { self.list.iter().find(|m| m.bone == bone && m.field == f).map(|m| self.value(m, t)) }
    fn value(&self, m: &Moving, t: f32) -> V {
        let s = self.anim.seconds;
        m.line.at(if m.late > 0.0 { (t - m.late * s).rem_euclid(s) } else { t })
    }
    /// Pose of every bone at `t`, in the file's axes: in the world and relative to the parent. `far` gets the feet and
    /// hands that asked for more than the limb has.
    fn pose(&self, t: f32, far: &mut Vec<(usize, f32)>) -> (Vec<Trs>, Vec<Trs>) {
        let first = self.forward(t, &BTreeMap::new());
        let mut fixed: BTreeMap<usize, Q> = BTreeMap::new();
        let body = self.body(&first.0);
        for m in self.list.iter().filter(|m| m.field == Field::Reach) {
            let Some((a, b, c)) = self.rig.chain(m.bone) else { continue };
            let f = self.rig.facing;
            let rest = |i: usize| self.rig.bones[i].world;
            let offset = by(rot(f, self.value(m, t)), self.k);
            let hand = self.rig.role(c).is_some_and(|r| r.starts_with("hand"));
            let from = first.0[a].t;
            let goal = if hand { add(from, rot(body, offset)) } else { add(rest(c).t, offset) };
            let (ab, bc) = (sub(rest(b).t, rest(a).t), sub(rest(c).t, rest(b).t));
            let (la, lb) = (len(ab), len(bc));
            let want = len(sub(goal, from));
            let dir = unit(sub(goal, from)).unwrap_or([0.0, -1.0, 0.0]);
            if want > (la + lb) * 1.005 { far.push((c, want / (la + lb))); }
            let d = want.clamp((la - lb).abs() + 1e-4, (la + lb) * 0.9995);
            let aim = rot(body, rot(f, m.bend.unwrap_or(if hand { [0.0, -0.3, 1.0] } else { [0.0, 0.0, -1.0] })));
            let side = unit(sub(aim, by(dir, dot(aim, dir)))).or_else(|| unit(cross(dir, rot(f, [1.0, 0.0, 0.0])))).unwrap_or([0.0, 0.0, -1.0]);
            let cos = ((la * la + d * d - lb * lb) / (2.0 * la * d)).clamp(-1.0, 1.0);
            let knee = add(by(dir, la * cos), by(side, la * (1.0 - cos * cos).sqrt()));
            // How much each bone turns from the rest pose.
            let ta = qm(arc(rot(body, ab), knee), body);
            let tb = qm(arc(rot(ta, bc), sub(by(dir, d), knee)), ta);
            fixed.insert(a, qm(ta, rest(a).r));
            fixed.insert(b, qm(tb, rest(b).r));
            // The sole stays flat on the ground; the hand follows the forearm.
            if !hand {
                let turn = self.get(c, Field::Turn, t).map_or(I, euler);
                fixed.insert(c, qm(qm(qm(f, turn), inv(f)), rest(c).r));
            }
        }
        if fixed.is_empty() { first } else { self.forward(t, &fixed) }
    }
    /// How much the pelvis (or the piece on top) turned: limbs are described from the body.
    fn body(&self, world: &[Trs]) -> Q { self.rig.roles.get("pelvis").map_or(I, |p| qm(world[*p].r, inv(self.rig.bones[*p].world.r))) }
    fn forward(&self, t: f32, fixed: &BTreeMap<usize, Q>) -> (Vec<Trs>, Vec<Trs>) {
        let f = self.rig.facing;
        let n = self.rig.bones.len();
        let (mut world, mut local): (Vec<Trs>, Vec<Trs>) = (Vec::with_capacity(n), Vec::with_capacity(n));
        let top = self.rig.roles.get("pelvis").copied();
        for (i, b) in self.rig.bones.iter().enumerate() {
            let (up, up_rest, size) = b.parent.map_or((Trs { t: [0.0; 3], r: I, s: [1.0; 3] }, I, [1.0; 3]), |p| (world[p], self.rig.bones[p].world.r, self.rig.bones[p].world.s));
            let carried = qm(up.r, inv(up_rest));
            let turn = self.get(i, Field::Turn, t).map_or(I, |v| qm(qm(f, euler(v)), inv(f)));
            let r = match (fixed.get(&i), self.get(i, Field::Point, t).zip(self.rig.direction(i))) {
                (Some(q), _) => *q,
                (None, Some((to, from))) => {
                    let body = top.filter(|p| *p < i).map_or(I, |p| qm(world[p].r, inv(self.rig.bones[p].world.r)));
                    qm(qm(qm(body, turn), arc(from, rot(f, to))), b.world.r)
                }
                _ => qm(qm(carried, turn), b.world.r),
            };
            let mut l = Trs { t: b.rest.t, r: qm(inv(up.r), r), s: b.rest.s };
            if let Some(v) = self.get(i, Field::Move, t) {
                // Files in centimeters: a meter here is a meter in the game. A parent that grows carries the piece along.
                let off = rot(inv(up_rest), by(rot(f, v), self.k));
                l.t = std::array::from_fn(|c| l.t[c] + off[c] / if size[c].abs() > 1e-9 { size[c] } else { 1.0 });
            }
            if let Some(v) = self.get(i, Field::Scale, t) { l.s = mulv(l.s, v); }
            world.push(up.then(l));
            local.push(l);
        }
        (world, local)
    }
}

/// Bakes the animation on this model and returns the bytes of a .glb with the bones and the animation only.
/// `lenient`: tracks (by index) whose part the model may not have, as in a library animation.
pub fn bake(rig: &Rig, name: &str, a: &Animation, lenient: &dyn Fn(usize) -> bool) -> Result<(Vec<u8>, Report), String> {
    let bad = a.problems();
    if !bad.is_empty() { return Err(bad.join("; ")); }
    let distances = a.tracks.iter().any(|t| matches!(t.field, Field::Move | Field::Reach));
    let k = match a.unit {
        Unit::Meters => 1.0,
        Unit::Leg if !distances => 1.0,
        Unit::Leg => rig.leg.ok_or_else(|| format!("the model has no legs to measure (thigh, shin and foot), so this animation does not fit it. Use \"unit\": \"meters\" and the parts it has: {}", rig.names()))?,
    };
    let mut rep = Report { seconds: (a.seconds as f64 * 1000.0).round() / 1000.0, ..Default::default() };
    let mut list: Vec<Moving> = vec![];
    for (i, t) in a.tracks.iter().enumerate() {
        let Some(bone) = rig.find(&t.part) else {
            if lenient(i) { rep.skipped.push(t.part.clone()); continue; }
            return Err(format!("the model has no part '{}'. Use: {}", t.part, rig.names()));
        };
        if t.field == Field::Reach && rig.chain(bone).is_none() { return Err(format!("'{}' cannot reach: it needs two bones above it (thigh and shin, or upper arm and forearm). Use turn", t.part)); }
        if t.field == Field::Point && rig.direction(bone).is_none() { return Err(format!("'{}' has no bone after it, so it points nowhere. Use turn", t.part)); }
        let keys = a.closed(t);
        if a.looped && len(sub(keys[0].value.v(), keys[keys.len() - 1].value.v())) > 1e-3 && !(t.field == Field::Turn && full_turns(&keys)) {
            rep.warnings.push(format!("{} {}: the last key is not the same as the first, so the loop jumps; remove the last key to close it", t.part, t.field.name()));
        }
        list.push(Moving { bone, field: t.field, line: Line::new(keys.clone(), a.looped, |v| v), late: 0.0, bend: t.bend });
        if let Some(m) = t.mirror {
            let other = rig.other(&t.part).or_else(|| rig.role(bone).and_then(|r| rig.other(r)));
            let Some(other) = other else {
                if lenient(i) { rep.skipped.push(format!("{} (other side)", t.part)); continue; }
                return Err(format!("mirror: '{}' has no pair on the other side", t.part));
            };
            list.push(Moving { bone: other, field: t.field, line: Line::new(keys, a.looped, |v| t.field.mirrored(v)), late: m, bend: t.bend.map(|b| [-b[0], b[1], b[2]]) });
        }
    }
    if list.is_empty() { return Err(format!("no part of this animation exists in the model. Use: {}", rig.names())); }
    for (i, m) in list.iter().enumerate() {
        let label = || rig.role(m.bone).map_or_else(|| rig.bones[m.bone].name.clone(), String::from);
        if list[..i].iter().any(|o| o.bone == m.bone && o.field == m.field) { return Err(format!("{} {} is written twice (a mirror counts as the other side); keep one track", label(), m.field.name())); }
        if m.field == Field::Reach && let Some((a, b, _)) = rig.chain(m.bone) && let Some(o) = list.iter().find(|o| (o.bone == a || o.bone == b) && matches!(o.field, Field::Turn | Field::Point)) {
            return Err(format!("reach on {} already decides {}; remove its {} track", label(), rig.role(o.bone).unwrap_or(&rig.bones[o.bone].name), o.field.name()));
        }
        if !rep.moves.contains(&label()) { rep.moves.push(label()); }
    }
    // The game matches bones by the short name: two with the same one cannot be told apart.
    for m in &list {
        let key = bone_key(&rig.bones[m.bone].name);
        if (0..m.bone).any(|i| rig.usable(i) && bone_key(&rig.bones[i].name) == key) { rep.warnings.push(format!("two parts of the model are called '{}'; rename one in the 3D program", rig.bones[m.bone].name)); }
    }

    let job = Job { rig, anim: a, list, k };
    let count = (a.seconds * RATE).ceil().max(1.0) as usize;
    let times: Vec<f32> = (0..=count).map(|i| a.seconds * i as f32 / count as f32).collect();
    let mut far = vec![];
    let frames: Vec<(Vec<Trs>, Vec<Trs>)> = times.iter().map(|t| job.pose(*t, &mut far)).collect();
    if let Some((c, w)) = far.iter().copied().max_by(|x, y| x.1.total_cmp(&y.1)) {
        rep.warnings.push(format!("{} asks for {}% of the limb's length and stays short; bring it closer or lower the pelvis", rig.role(c).unwrap_or(&rig.bones[c].name), (w * 100.0).round()));
    }
    judge(&job, &times, &frames, &mut rep);

    // A skeleton gets every bone: changing from another animation, none stays in the old pose. Pieces, only what moves.
    let moved = |i: usize, f: fn(&Trs) -> &[f32]| frames.iter().any(|x| f(&x.1[i]).iter().zip(f(&rig.bones[i].rest)).any(|(p, q)| (p - q).abs() > 1e-5));
    let pelvis = rig.roles.get("pelvis").copied();
    let mut clip = Clip { name: name.into(), channels: vec![] };
    for i in (0..rig.bones.len()).filter(|i| rig.usable(*i)) {
        let mut put = |to: To, size: usize, pick: &dyn Fn(&Trs) -> Vec<f32>| {
            let mut v: Vec<Vec<f32>> = frames.iter().map(|x| pick(&x.1[i])).collect();
            // The same turn has two signs: keep neighbours on the same side.
            if size == 4 { for n in 1..v.len() { if v[n].iter().zip(&v[n - 1]).map(|(p, q)| p * q).sum::<f32>() < 0.0 { v[n].iter_mut().for_each(|x| *x = -*x); } } }
            let still = v.iter().all(|x| x.iter().zip(&v[0]).all(|(p, q)| (p - q).abs() < 1e-5));
            if still { v.truncate(1); }
            clip.channels.push(Channel { node: i, path: to, times: if still { vec![0.0] } else { times.clone() }, values: v.concat() });
        };
        if moved(i, |x| &x.r) || rig.skinned { put(To::R, 4, &|x| x.r.to_vec()); }
        if moved(i, |x| &x.t) || (rig.skinned && pelvis == Some(i)) { put(To::T, 3, &|x| x.t.to_vec()); }
        if moved(i, |x| &x.s) { put(To::S, 3, &|x| x.s.to_vec()); }
    }
    // A still pose also lasts: without a second key the file would have length zero.
    if clip.secs() < a.seconds && let Some(c) = clip.channels.first_mut() { c.values = c.values.repeat(2); c.times = vec![0.0, a.seconds]; }
    let nodes = rig.bones.iter().map(|b| Node { name: b.name.clone(), parent: b.parent, t: b.rest.t, r: b.rest.r, s: b.rest.s, mesh: None, skin: None }).collect();
    let m = Model { nodes, clips: vec![clip], ..Default::default() };
    let text = serde_json::to_value(a).map_err(|e| e.to_string())?;
    Ok((crate::gltf::write_with(&m, |j| j["animations"][0]["extras"] = json!({ EXTRAS: text })), rep))
}
/// Ends a whole number of turns away: the loop is closed even with another number.
fn full_turns(k: &[Key]) -> bool { sub(k[k.len() - 1].value.v(), k[0].value.v()).iter().all(|d| ((d / 360.0).round() * 360.0 - d).abs() < 0.1) }

/// Feet through the ground, feet that slide, and the speed that fits the steps.
fn judge(job: &Job, times: &[f32], frames: &[(Vec<Trs>, Vec<Trs>)], rep: &mut Report) {
    let Some(leg) = job.rig.leg else { return };
    let back = rot(job.rig.facing, [0.0, 0.0, 1.0]);
    let mut speeds = vec![];
    for side in ["foot_left", "foot_right"] {
        let Some(&f) = job.rig.roles.get(side) else { continue };
        let ground = job.rig.bones[f].world.t[1];
        let low = frames.iter().map(|x| x.0[f].t[1] - ground).fold(f32::MAX, f32::min);
        if low < -0.03 * leg { rep.warnings.push(format!("{side} goes {:.0} cm into the ground; with the pelvis moving down, keep the feet planted with reach [0, 0, 0]", -low * 100.0)); }
        for (x, t) in frames.windows(2).zip(times.windows(2)) {
            let (p, q) = (x[0].0[f].t, x[1].0[f].t);
            if (p[1] - ground).max(q[1] - ground) < 0.025 * leg { speeds.push(dot(sub(q, p), back) / (t[1] - t[0])); }
        }
    }
    if !job.anim.looped || speeds.len() < 3 { return; }
    speeds.sort_by(f32::total_cmp);
    let mid = speeds[speeds.len() / 2];
    if mid < 0.1 * leg { return; }
    rep.ground_speed = Some((mid as f64 * 100.0).round() / 100.0);
    let off = speeds.iter().filter(|s| (**s - mid).abs() > 0.3 * mid).count();
    if off * 3 > speeds.len() { rep.warnings.push("the planted feet change speed, so they will slide; use curve linear on the keys where the foot is on the ground".into()); }
}

/// The text an animation file was written from. None = it came from a 3D program.
pub fn source(index: &Value) -> Option<(String, Animation)> {
    let a = index["animations"].as_array()?.iter().find(|a| a["extras"][EXTRAS].is_object())?;
    Some((a["name"].as_str().unwrap_or("").into(), serde_json::from_value(a["extras"][EXTRAS].clone()).ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Person 1.6 m tall. `t`: arms out to the sides. `tilt`: every bone with its own axes, as 3D programs do.
    /// `back`: looks to +Z.
    fn person(t: bool, tilt: bool, back: bool) -> Rig {
        let side = if back { -1.0 } else { 1.0 };
        let mut b: Vec<(String, Option<usize>, V)> = vec![("Hips".into(), None, [0.0, 0.9, 0.0]), ("Spine".into(), Some(0), [0.0, 1.1, 0.0]), ("Chest".into(), Some(1), [0.0, 1.25, 0.0]), ("Head".into(), Some(2), [0.0, 1.5, 0.0])];
        for (n, x) in [("Left", -side), ("Right", side)] {
            let i = b.len();
            b.push((format!("mixamorig:{n}UpLeg"), Some(0), [0.1 * x, 0.88, 0.0]));
            b.push((format!("mixamorig:{n}Leg"), Some(i), [0.1 * x, 0.48, 0.0]));
            b.push((format!("mixamorig:{n}Foot"), Some(i + 1), [0.1 * x, 0.08, 0.0]));
            let hand: [V; 3] = if t { [[0.2, 1.35, 0.0], [0.45, 1.35, 0.0], [0.7, 1.35, 0.0]] } else { [[0.2, 1.35, 0.0], [0.3, 1.1, 0.0], [0.4, 0.85, 0.0]] };
            for (k, (p, h)) in ["Arm", "ForeArm", "Hand"].iter().zip(hand).enumerate() { b.push((format!("mixamorig:{n}{p}"), Some(if k == 0 { 2 } else { i + 2 + k }), [h[0] * x, h[1], h[2]])); }
        }
        let turn = |i: usize| if tilt { euler([i as f32 * 37.0, i as f32 * 61.0, i as f32 * 23.0]) } else { I };
        let nodes: Vec<Value> = b.iter().enumerate().map(|(i, (n, p, at))| {
            let (pt, pr) = p.map_or(([0.0; 3], I), |p| (b[p].2, turn(p)));
            let kids: Vec<usize> = b.iter().enumerate().filter(|(_, c)| c.1 == Some(i)).map(|(k, _)| k).collect();
            let mut v = json!({"name": n, "translation": rot(inv(pr), sub(*at, pt)), "rotation": qm(inv(pr), turn(i))});
            if !kids.is_empty() { v["children"] = json!(kids); }
            v
        }).collect();
        Rig::new(&json!({"nodes": nodes, "skins": [{"joints": (0..b.len()).collect::<Vec<_>>()}]})).unwrap()
    }
    fn anim(v: Value) -> Animation { serde_json::from_value(v).unwrap() }
    /// World position of a part, in the character's axes.
    fn at(rig: &Rig, a: &Animation, part: &str, t: f32) -> V {
        let mut list = vec![];
        for x in &a.tracks {
            list.push(Moving { bone: rig.find(&x.part).unwrap(), field: x.field, line: Line::new(a.closed(x), a.looped, |v| v), late: 0.0, bend: x.bend });
            if let Some(m) = x.mirror { list.push(Moving { bone: rig.other(&x.part).unwrap(), field: x.field, line: Line::new(a.closed(x), a.looped, |v| x.field.mirrored(v)), late: m, bend: None }); }
        }
        let job = Job { rig, anim: a, list, k: if a.unit == Unit::Leg { rig.leg.unwrap() } else { 1.0 } };
        rot(inv(rig.facing), job.pose(t, &mut vec![]).0[rig.find(part).unwrap()].t)
    }
    fn close(a: V, b: V, e: f32) -> bool { len(sub(a, b)) < e }

    #[test]
    fn same_text_gives_the_same_pose_on_any_skeleton() {
        let a = anim(json!({"seconds": 1, "tracks": [
            {"part": "upper_arm_left", "field": "point", "keys": [{"time": 0, "value": [0, -1, 0]}], "mirror": 0},
            {"part": "forearm_left", "field": "point", "keys": [{"time": 0, "value": [0, 0, -1]}]},
            {"part": "thigh_left", "field": "turn", "keys": [{"time": 0, "value": [90, 0, 0]}]}]}));
        for (t, tilt, back) in [(true, false, false), (true, true, false), (false, true, false), (false, true, true), (true, false, true)] {
            let r = person(t, tilt, back);
            assert_eq!(r.backwards(), back);
            assert!((r.leg.unwrap() - 0.8).abs() < 1e-4);
            let (elbow, hand) = (at(&r, &a, "forearm_left", 0.0), at(&r, &a, "hand_left", 0.0));
            assert!(elbow[1] < 1.11 && (elbow[0] + 0.2).abs() < 1e-3, "{t} {tilt} {back}: the elbow hangs under the shoulder: {elbow:?}");
            assert!(hand[2] < -0.24 && (hand[1] - elbow[1]).abs() < 1e-3, "the hand goes forward: {hand:?}");
            let foot = at(&r, &a, "foot_left", 0.0);
            assert!(close(foot, [-0.1, 0.88, -0.8], 1e-3), "{t} {tilt} {back}: the leg swings forward: {foot:?}");
            let other = at(&r, &a, "forearm_right", 0.0);
            assert!((other[0] - 0.2).abs() < 1e-3 && other[1] < 1.11, "mirror: {other:?}");
        }
    }

    #[test]
    fn feet_stay_planted_while_the_pelvis_goes_down() {
        let a = anim(json!({"seconds": 1, "tracks": [
            {"part": "pelvis", "field": "move", "keys": [{"time": 0, "value": [0, 0, 0]}, {"time": 1, "value": [0.05, -0.3, 0]}]},
            {"part": "foot_left", "field": "reach", "keys": [{"time": 0, "value": [0, 0, 0]}], "mirror": 0}]}));
        for back in [false, true] {
            let r = person(false, true, back);
            for t in [0.0, 0.4, 1.0] {
                assert!(close(at(&r, &a, "foot_left", t), [-0.1, 0.08, 0.0], 2e-3), "{t}: {:?}", at(&r, &a, "foot_left", t));
                assert!(close(at(&r, &a, "foot_right", t), [0.1, 0.08, 0.0], 2e-3));
            }
            assert!(at(&r, &a, "shin_left", 1.0)[2] < -0.1, "the knee goes forward");
        }
    }

    #[test]
    fn library_fits_and_walk_tells_its_speed() {
        for (name, _) in LIBRARY {
            let a = library(name).unwrap();
            for (t, tilt, back) in [(true, true, false), (false, false, true)] {
                let r = person(t, tilt, back);
                let (glb, rep) = bake(&r, name, &a, &|_| true).unwrap_or_else(|e| panic!("{name}: {e}"));
                assert!(rep.warnings.is_empty(), "{name}: {:?}", rep.warnings);
                assert!(glb.len() < 60_000, "{name}: {} bytes", glb.len());
                match *name {
                    "walk" => assert!((0.6..1.6).contains(&rep.ground_speed.unwrap()), "{rep:?}"),
                    "run" => assert!((1.6..4.0).contains(&rep.ground_speed.unwrap()), "{rep:?}"),
                    _ => assert!(rep.ground_speed.is_none(), "{name} {rep:?}"),
                }
            }
        }
    }

    #[test]
    fn loop_closes_and_the_text_comes_back() {
        let a = library("walk").unwrap();
        let r = person(true, true, false);
        for p in ["foot_left", "foot_right", "hand_left", "head"] { assert!(close(at(&r, &a, p, 0.0), at(&r, &a, p, a.seconds), 2e-3), "{p}"); }
        // Half a cycle later the other leg is in the same place.
        let (l, o) = (at(&r, &a, "foot_left", 0.2), at(&r, &a, "foot_right", 0.2 + a.seconds / 2.0));
        assert!(close([-l[0], l[1], l[2]], o, 2e-3), "{l:?} {o:?}");
        let (glb, _) = bake(&r, "stroll", &a, &|_| false).unwrap_or_else(|e| panic!("{e}"));
        let n = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let j: Value = serde_json::from_slice(&glb[20..20 + n]).unwrap();
        let (name, back) = source(&j).unwrap();
        assert_eq!((name.as_str(), back), ("stroll", a));
    }

    #[test]
    fn pieces_without_a_skeleton_move_turn_and_grow() {
        let r = Rig::new(&json!({"nodes": [{"name": "Box", "children": [1, 2]}, {"name": "Lid", "translation": [0, 1, 0]}, {"name": "Drawer.L"}]})).unwrap();
        let a = anim(json!({"seconds": 2, "loop": true, "tracks": [
            {"part": "Lid", "field": "turn", "keys": [{"time": 0, "value": [0, 0, 0]}, {"time": 2, "value": [0, 360, 0], "curve": "linear"}]},
            {"part": "Drawer.L", "field": "move", "keys": [{"time": 0, "value": [0, 0, 0]}, {"time": 1, "value": [0, 0, 0.4]}]},
            {"part": "Box", "field": "scale", "keys": [{"time": 0, "value": 1}, {"time": 1, "value": 1.2}]}]}));
        let (glb, rep) = bake(&r, "open", &a, &|_| false).unwrap();
        assert!(rep.warnings.is_empty(), "a whole turn closes the loop: {:?}", rep.warnings);
        assert_eq!(rep.moves, ["Lid", "Drawer.L", "Box"]);
        assert!(close(at(&r, &a, "Drawer.L", 1.0), [0.0, 0.0, 0.48], 1e-4), "carried by the bigger box");
        assert!(glb.starts_with(b"glTF"));
    }

    #[test]
    fn mistakes_say_how_to_fix() {
        let r = person(true, false, false);
        let fails = |v: Value| bake(&r, "x", &anim(v), &|_| false).err().unwrap_or_else(|| panic!("should fail"));
        let k = json!([{"time": 0, "value": [0, 0, 0]}]);
        assert!(fails(json!({"seconds": 1, "tracks": [{"part": "tail", "field": "turn", "keys": k}]})).contains("no part 'tail'. Use: chest"));
        assert!(fails(json!({"seconds": 1, "tracks": [{"part": "head", "field": "turn", "keys": [{"time": 2, "value": [0, 0, 0]}]}]})).contains("outside the animation"));
        assert!(fails(json!({"seconds": 1, "tracks": [{"part": "foot_left", "field": "reach", "keys": k}, {"part": "shin_left", "field": "turn", "keys": k}]})).contains("already decides shin_left"));
        assert!(fails(json!({"seconds": 1, "tracks": [{"part": "thigh_left", "field": "turn", "keys": k, "mirror": 0}, {"part": "thigh_right", "field": "turn", "keys": k}]})).contains("written twice"));
        let far = anim(json!({"seconds": 1, "tracks": [{"part": "foot_left", "field": "reach", "keys": [{"time": 0, "value": [0, 0, -0.9]}]}]}));
        assert!(bake(&r, "x", &far, &|_| false).unwrap().1.warnings[0].contains("stays short"));
    }

    #[test]
    fn other_programs_names() {
        assert_eq!(other_side("upper_arm.L").as_deref(), Some("upper_arm.R"));
        assert_eq!(other_side("thigh_r").as_deref(), Some("thigh_l"));
        assert_eq!(other_side("Bip01 L Thigh").as_deref(), Some("Bip01 R Thigh"));
        assert_eq!(other_side("head"), None);
        let names = ["pelvis", "spine_01", "spine_02", "spine_03", "head", "thigh_l", "calf_l", "foot_l", "thigh_r", "calf_r", "foot_r", "upperarm_l", "lowerarm_l", "hand_l"];
        let r = Rig::new(&json!({"nodes": names.iter().map(|n| json!({"name": n})).collect::<Vec<_>>()})).unwrap();
        for (role, bone) in [("chest", "spine_03"), ("shin_left", "calf_l"), ("upper_arm_left", "upperarm_l"), ("forearm_left", "lowerarm_l"), ("foot_right", "foot_r")] { assert_eq!(r.bones[r.roles[role]].name, bone, "{role}"); }
    }
}
