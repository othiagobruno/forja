//! Spring bones (component `spring_bones`): hair, tail, ears, antenna, strap. The animation poses the bone that holds a
//! chain; the bones of the chain lag behind, swing and come back to the pose. Runs after the animation, the ik and the
//! ragdoll, and before the turns go down the tree.
//!
//! - **Each bone is a rod** held by its head, where the bone above it ends. What has weight is its other end: gravity and the air push
//!   it, a spring at its head turns it back to the pose, and it keeps its length. So a chain bends and never stretches. A bone that
//!   holds several others ends in the middle of them.
//! - **The bones pull each other both ways**, as in a real chain: a bone that turns also turns back the one that holds it. (When each one
//!   only follows the one above, every bone adds to the swing of the last, and the tip of a long chain shakes without end.)
//! - **All of them are solved at once**, from the tips to the body and back, at the end of the step and not at its start: it never blows
//!   up, however firm the chain is. `stiffness` gives the swings per second of the whole chain, and `damping` how fast it stops, with
//!   any number of bones and in any pose. A frame is split in steps of up to 1/120 s, and what holds the chain goes from its last place
//!   to the new one along them, so it looks the same at 30, 60 or 144 frames per second.
//! - The pose without the sway is kept for the bones that no animation writes, so the sway never adds up.
//! - A chain that starts inside another one takes over from its first bone on (the loose tip of a firm tail).
//! - **Cost:** nothing when nobody sees the model; at rest, only the reading of its bones.
use crate::{cloth::Round, *};
use bevy::{camera::{primitives::Aabb, visibility::ViewVisibility}, ecs::system::SystemParam, math::{Mat3A, Vec3A}, mesh::skinning::SkinnedMesh, transform::TransformSystems};
use std::{collections::HashSet, f32::consts::TAU};

/// Longest step, in seconds.
const STEP: f32 = 1.0 / 120.0;
/// Steps in one frame, at most: a game that stalls does not pay for the time it lost.
const MOST: f32 = 8.0;
/// Swings per second of the firmest chain.
const FIRM: f32 = 12.0;
/// Push of the air on a chain with `wind` 1, in m/s² for each (m/s)².
const AIR: f32 = 0.8;
/// The least friction between the bones, as `damping`: without any, a limp chain curls up in waves that never end.
const RUB: f32 = 0.02;
/// Weight of a bone against a turn around itself, as a share of the one against a turn of its end.
const TWIST: f32 = 0.3;
/// A bone turned around itself goes back to the pose at least this fast, per second: a limp strap sways and does not stay twisted.
const UNTWIST: f32 = 10.0;
/// Fastest turn, in rad/s, that a chain feels from what holds it. What goes over it takes the whole chain along.
const CALM: f32 = 30.0;

#[derive(Component)]
pub struct Springs {
    chains: Vec<Chain>,
    colliders: Vec<Shape>,
    /// What draws the model. When nobody sees it, the chains wait.
    meshes: Vec<Entity>,
    /// Frames until the bones are looked for again: the model may still be loading.
    wait: u32,
    bound: bool,
}
struct Shape { def: core::physics::SpringCollider, bones: Option<(Entity, Option<Entity>)> }

struct Chain {
    def: core::physics::SpringChain,
    key: String,
    /// Bones of the chain, the one above always before the ones below.
    links: Vec<Link>,
    /// Where what holds the chain was in the last frame. None = the chain starts from the pose.
    held: Option<Transform>,
    /// How far it went in the last frame, in meters, and its speed. None = it was not seen moving yet.
    went: f32,
    flow: Option<Vec3>,
    /// Speed that the whole chain was given in this frame to go along: the air does not see it.
    given: Vec3,
    /// Length of a bone, in the middle of all of them, and from the first one to the farthest tip.
    size: f32,
    long: f32,
    /// Slowest swing of these bones with springs of size 1: tells how firm the springs must be for the swing that is asked.
    slow: f32,
    /// Nothing moves: the count waits until something does.
    rest: bool,
    pull: Vec3,
}

#[derive(Clone)]
struct Link {
    bone: Entity,
    /// Place in the chain of the bone above it.
    up: Option<usize>,
    /// Ends of this bone that are not bones of the chain, added up, and how many ends it has in all.
    fixed: Vec3,
    ends: f32,
    /// Pose that the animation gave in this frame.
    pose: Transform,
    /// Turn with the sway: what the bone gets.
    turn: Quat,
    /// Size of the bone in the world, and from its head to its end and from the head of the bone above to its own (in the space of each).
    scale: Vec3,
    rod: Vec3,
    off: Vec3,
    /// From where the bone above ends to its head: only where a chain splits.
    gap: Vec3,
    len: f32,
    /// Its turn in the world and the speed of it, both ends of the rod, and the speed of the end.
    world: Quat,
    spin: Vec3,
    head: Vec3,
    at: Vec3,
    speed: Vec3,
}

/// Change asked by a script (`set_spring`): only the fields with a value change.
#[derive(Default)]
pub struct Change { pub stiffness: Option<f32>, pub damping: Option<f32>, pub gravity: Option<f32>, pub wind: Option<f32>, pub max_angle: Option<f32>, pub push: Option<Vec3> }

/// Time spent and bones counted, for the report of `run`.
#[derive(Resource, Default)]
pub struct Cost { pub total: std::time::Duration, pub frames: u32, pub bones: u64 }

pub fn plugin(app: &mut App) {
    app.init_resource::<Cost>().add_systems(PostUpdate, sway.after(bevy::app::AnimationSystems).after(crate::ik::solve).after(crate::ragdoll::pose)
        .before(TransformSystems::Propagate).run_if(any_with_component::<Springs>).run_if(not(resource_exists::<EditMode>)));
}

/// Puts the chains on an object. A chain that was already there keeps swinging, with the new values.
pub fn attach(world: &mut World, e: Entity, def: &core::physics::SpringBones) {
    let mut old = world.entity_mut(e).take::<Springs>().map(|s| s.chains).unwrap_or_default();
    let chains = def.chains.iter().map(|d| {
        let key = core::glb::bone_key(&d.bone);
        let was = old.iter().position(|c| c.key == key).map(|i| old.swap_remove(i));
        Chain { def: d.clone(), rest: false, ..was.unwrap_or_else(|| Chain { def: d.clone(), key, links: vec![], held: None, went: 0.0, flow: None, given: Vec3::ZERO, size: 0.1, long: 0.1, slow: 1.0, rest: false, pull: Vec3::ZERO }) }
    }).collect();
    let colliders = def.colliders.iter().map(|d| Shape { def: d.clone(), bones: None }).collect();
    for c in old { c.leave(world); }
    world.entity_mut(e).insert(Springs { chains, colliders, meshes: vec![], wait: 0, bound: false });
}

/// Takes the chains off: the bones go back to the pose.
pub fn detach(world: &mut World, e: Entity) {
    let Some(s) = world.entity_mut(e).take::<Springs>() else { return };
    for c in s.chains { c.leave(world); }
}

/// Script: changes the chain of this first bone, or all of them with "*".
pub fn change(world: &mut World, e: Entity, bone: &str, c: &Change) -> Result<(), String> {
    let Some(mut s) = world.get_mut::<Springs>(e) else { return Err("the object has no spring_bones component".into()) };
    let key = core::glb::bone_key(bone);
    let mut any = false;
    for k in s.chains.iter_mut().filter(|k| bone == "*" || k.key == key) {
        any = true;
        k.rest = false;
        let d = &mut k.def;
        for (to, v) in [(&mut d.stiffness, c.stiffness), (&mut d.damping, c.damping), (&mut d.gravity, c.gravity), (&mut d.wind, c.wind), (&mut d.max_angle, c.max_angle)] {
            if let Some(v) = v { *to = v; }
        }
        if let Some(p) = c.push { for l in &mut k.links { l.speed += p; } }
    }
    if any { return Ok(()); }
    let names: Vec<&str> = s.chains.iter().map(|k| k.def.bone.as_str()).collect();
    Err(format!("spring_bones has no chain that starts at \"{bone}\". Use: {}, or \"*\" for all.", names.join(", ")))
}

/// What pushes the chains in this frame.
#[derive(Clone, Copy, Default)]
struct Air { gravity: Vec3, wind: Vec3, time: f32 }

/// Numbers of a step, the same for all the bones of a chain.
struct Rate { h: f32, back: f32, firm: f32, drag: f32, cos: f32, sin: f32 }
impl Rate {
    /// `fall`: gravity on the chain, for each meter of it.
    fn new(d: &core::physics::SpringChain, slow: f32, fall: f32, h: f32) -> Self {
        let stiff = TAU * FIRM * d.stiffness.clamp(0.0, 1.0).powi(2);
        // What brings it back is the springs and, when it hangs, its weight: the damping follows the two.
        let hang = 1.45 * fall;
        let swing = (stiff * stiff + hang).sqrt() + 1e-6;
        // The step takes away some of the swing by itself: the friction does the rest.
        let damp = (d.damping.clamp(0.0, 1.0) - swing * h * 0.5).max(0.0) * 2.0;
        let spring = stiff * stiff / slow;
        let rub = (spring * damp / swing).max(2.0 * RUB * (1.0 - slow).max(0.0) * swing.max(TAU) / slow).max(1e-6);
        let (sin, cos) = d.max_angle.clamp(0.0, 180.0).to_radians().sin_cos();
        Rate { h, back: spring / (spring * h + rub), firm: (spring * h + rub) * h, drag: damp * hang / swing, cos, sin }
    }
}

/// What a bone needs while a step is solved. Lengths are in bones (`Chain::size`), so that the numbers are near 1.
#[derive(Clone, Copy)]
pub(crate) struct Work {
    turn: Quat,
    rod: Vec3A,
    gap: Vec3A,
    /// What it and the bones below it ask for: their weight against a speed of its end (`a`), against its turn (`c`) and between the two
    /// (`b`), and what pushes both.
    a: Mat3A,
    b: Mat3A,
    c: Mat3A,
    push: Vec3A,
    twist: Vec3A,
    /// Turn that the spring asks for in this step, seen from the bone above.
    ask: Vec3A,
    /// The answer: its turn when its head stands still, and how it changes with the bone above.
    own: Vec3A,
    soft: Mat3A,
    pull: Mat3A,
    speed: Vec3A,
    spin: Vec3A,
}
/// Nothing asked yet. (The `default` of a matrix is the identity.)
const FREE: Work = Work {
    turn: Quat::IDENTITY, rod: Vec3A::ZERO, gap: Vec3A::ZERO, a: Mat3A::ZERO, b: Mat3A::ZERO, c: Mat3A::ZERO, push: Vec3A::ZERO, twist: Vec3A::ZERO,
    ask: Vec3A::ZERO, own: Vec3A::ZERO, soft: Mat3A::ZERO, pull: Mat3A::ZERO, speed: Vec3A::ZERO, spin: Vec3A::ZERO,
};

/// Solves one step: the speeds and turns of all the bones that agree with their weight, the springs and the rods. `weight`: of the end of
/// each bone for its length. `firm`: the springs and their friction.
fn solve(links: &[Link], all: &mut [Work], size: f32, weight: f32, firm: f32, go: Vec3A, turn: Vec3A) {
    // From the tips to the body: each bone adds what it and all the ones below it ask for to the bone that holds it.
    for i in (0..all.len()).rev() {
        let (above, rest) = all.split_at_mut(i);
        let (l, w) = (&links[i], &mut rest[0]);
        let mass = l.len / size;
        let firm = firm / mass;
        let rod = w.rod;
        w.a += Mat3A::from_diagonal(Vec3::splat(mass * weight));
        w.pull = w.b + arm(w.a, rod);
        let side = lift(rod, w.b);
        let dir = rod / mass;
        // A turn around itself: the bone keeps some of the one that it had.
        let own = TWIST * mass * mass * mass * weight;
        let held = w.c + lift(rod, w.pull) + side.transpose() + Mat3A::from_cols(dir * (own * dir.x), dir * (own * dir.y), dir * (own * dir.z));
        w.soft = (held + Mat3A::from_diagonal(Vec3::splat(firm))).inverse();
        w.own = w.soft * (w.twist + rod.cross(w.push) + w.ask * firm + dir * (own * dir.dot(Vec3A::from(l.spin))));
        let Some(u) = l.up else { continue };
        let up = &mut above[u];
        let follow = w.pull * w.soft;
        let a = w.a - follow * w.pull.transpose();
        let (mut b, mut c) = (follow * firm, (held * w.soft) * firm);
        let push = w.push - w.pull * w.own;
        let mut twist = (w.own - w.ask) * firm;
        if w.gap != Vec3A::ZERO {
            let far = arm(a, w.gap);
            c += lift(w.gap, far + b) + lift(w.gap, b).transpose();
            b += far;
            twist += w.gap.cross(push);
        }
        up.a += a;
        up.b += b;
        up.c += c;
        up.push += push;
        up.twist += twist;
    }
    // And back, with the turns.
    for i in 0..all.len() {
        let (l, mut w) = (&links[i], all[i]);
        let (mut head, above) = l.up.map_or((go, turn), |u| (all[u].speed, all[u].spin));
        if w.gap != Vec3A::ZERO { head += above.cross(w.gap); }
        w.spin = w.own + w.soft * (above * (firm * size / l.len) - w.pull.transpose() * head);
        w.speed = head + w.spin.cross(w.rod);
        (all[i].spin, all[i].speed) = (w.spin, w.speed);
    }
}
/// `m` of the speed that a turn gives to a point at `l`, as a matrix of the turn.
fn arm(m: Mat3A, l: Vec3A) -> Mat3A { Mat3A::from_cols(m.z_axis * l.y - m.y_axis * l.z, m.x_axis * l.z - m.z_axis * l.x, m.y_axis * l.x - m.x_axis * l.y) }
/// Turn that each column, a push at `l`, gives.
fn lift(l: Vec3A, m: Mat3A) -> Mat3A { Mat3A::from_cols(l.cross(m.x_axis), l.cross(m.y_axis), l.cross(m.z_axis)) }

/// `q` after a small turn.
fn turned(q: Quat, by: Vec3) -> Quat {
    let a = by.length_squared();
    let (sin, cos) = if a < 0.01 { (0.5 - a / 48.0, 1.0 - a / 8.0) } else { let a = a.sqrt(); ((a * 0.5).sin() / a, (a * 0.5).cos()) };
    (Quat::from_xyzw(by.x * sin, by.y * sin, by.z * sin, cos) * q).normalize()
}
/// From `a` to `b`, as a turn around an axis. Exact for the small ones.
fn between(a: Quat, b: Quat) -> Vec3 { let q = b * a.inverse(); q.xyz() * if q.w < 0.0 { -2.0 } else { 2.0 } }

/// A jolt is not wind: of the speeds with and without what the whole chain was given, the slower one.
fn slower(a: Vec3, b: Vec3) -> Vec3 { if a.length_squared() < b.length_squared() { a } else { b } }

/// Push of the air, in m/s²: gusts that travel through the scene, and a flutter to the sides.
fn blow(air: &Air, speed: Vec3, at: Vec3, light: f32, h: f32) -> Vec3 {
    let flow = (air.wind - speed).clamp_length_max(100.0);
    let fast = flow.length();
    if fast < 0.05 { return Vec3::ZERO; }
    let place = at.dot(Vec3::new(0.9, 0.4, 0.7));
    let gust = 1.0 + 0.35 * (air.time * 2.1 - place).sin() + 0.2 * (air.time * 5.3 - place * 2.3).sin();
    let side = flow.cross(Vec3::Y).normalize_or_zero() * (fast * 0.35 * (air.time * 7.7 - place * 3.1).sin());
    // A very light chain takes the speed of the air, never more than that.
    (flow * gust + side) * (AIR * light * fast).min(0.5 / h)
}

/// Nearest point to `p` in the middle line of a ball or a capsule.
fn middle(o: &Round, p: Vec3) -> Vec3 {
    let line = o.b - o.a;
    let t = if line.length_squared() < 1e-10 { 0.0 } else { ((p - o.a).dot(line) / line.length_squared()).clamp(0.0, 1.0) };
    o.a + line * t
}

impl Link {
    fn new(bone: Entity, up: Option<usize>, pose: Transform) -> Self {
        Link {
            bone, up, fixed: Vec3::ZERO, ends: 0.0, pose, turn: pose.rotation, scale: Vec3::ONE, rod: Vec3::Y, off: Vec3::ZERO, gap: Vec3::ZERO, len: 1.0,
            world: Quat::IDENTITY, spin: Vec3::ZERO, head: Vec3::ZERO, at: Vec3::ZERO, speed: Vec3::ZERO,
        }
    }
}

impl Chain {
    fn leave(self, world: &mut World) {
        for l in self.links { if let Some(mut t) = world.get_mut::<Transform>(l.bone) && t.rotation == l.turn { t.rotation = l.pose.rotation; } }
    }

    /// Where each bone starts and ends, from the poses of this frame. `scale`: of what holds the chain.
    fn shape(&mut self, scale: Vec3) {
        for l in &mut self.links { l.rod = l.fixed; }
        for i in 1..self.links.len() { if let Some(u) = self.links[i].up { let t = self.links[i].pose.translation; self.links[u].rod += t; } }
        let mut sum = 0.0;
        for i in 0..self.links.len() {
            let above = self.links[i].up.map_or(scale, |u| self.links[u].scale);
            let l = &mut self.links[i];
            (l.off, l.scale) = (above * l.pose.translation, above * l.pose.scale);
            l.rod = l.scale * (l.rod / l.ends.max(1.0));
            l.len = l.rod.length();
            sum += l.len;
        }
        self.size = (sum / self.links.len().max(1) as f32).max(1e-4);
        self.long = 0.0;
        for i in 0..self.links.len() {
            // Two bones in the same place: the first one still needs a length.
            let l = &mut self.links[i];
            if l.len < self.size * 0.05 { (l.rod, l.len) = (l.rod.normalize_or(Vec3::Y) * (self.size * 0.05), self.size * 0.05); }
            let l = &self.links[i];
            let gap = l.up.map_or(Vec3::ZERO, |u| l.off - self.links[u].rod);
            self.links[i].gap = if gap.length_squared() < (self.size * 1e-3).powi(2) { Vec3::ZERO } else { gap };
            let (mut far, mut up) = (0.0, Some(i));
            while let Some(u) = up { far += self.links[u].len; up = self.links[u].up; }
            self.long = self.long.max(far);
        }
    }

    /// Both ends of every bone, for the turns that they have.
    fn place(&mut self, hold: &Transform) {
        for i in 0..self.links.len() {
            let l = &self.links[i];
            let head = l.up.map_or_else(|| hold.translation + hold.rotation * l.off, |u| self.links[u].head + self.links[u].world * l.off);
            let l = &mut self.links[i];
            (l.head, l.at) = (head, head + l.world * l.rod);
        }
    }

    /// Puts every bone in its pose, at rest.
    fn settle(&mut self, hold: &Transform, all: &mut Vec<Work>) {
        for i in 0..self.links.len() {
            let above = self.links[i].up.map_or(hold.rotation, |u| self.links[u].world);
            let l = &mut self.links[i];
            (l.world, l.speed, l.spin) = ((above * l.pose.rotation).normalize(), Vec3::ZERO, Vec3::ZERO);
        }
        self.place(hold);
        self.flow = None;
        // Which push do the springs answer with its own shape? A guess becomes it in a few rounds: the slowest swing wins.
        let side = Vec3A::new(0.3, 0.8, 0.52).normalize();
        let (root, size) = (self.links.first().map_or(Vec3::ZERO, |l| l.head), self.size);
        let mut shape: Vec<Vec3A> = self.links.iter().map(|l| side * (l.at.distance_squared(root) / (size * size) + 0.1)).collect();
        for _ in 0..5 {
            all.clear();
            all.extend(self.links.iter().zip(&shape).map(|(l, s)| Work { rod: (l.world * l.rod / size).into(), push: *s * (l.len / size), ..FREE }));
            for i in 0..all.len() { if let Some(u) = self.links[i].up { all[i].gap = (self.links[u].world * self.links[i].gap / size).into(); } }
            solve(&self.links, all, size, 0.0, 1.0, Vec3A::ZERO, Vec3A::ZERO);
            let sum = |f: &dyn Fn(usize) -> f32| (0..all.len()).map(|i| f(i) * self.links[i].len).sum::<f32>();
            self.slow = (sum(&|i| all[i].speed.dot(shape[i])) / sum(&|i| all[i].speed.length_squared()).max(1e-20)).max(1e-9);
            let top = all.iter().map(|w| w.speed.length_squared()).fold(1e-20, f32::max).sqrt();
            for (s, w) in shape.iter_mut().zip(all.iter()) { *s = w.speed / top; }
        }
    }

    /// What holds the chain went from `from` to `now` in `time`: the speed of its turn. A turn or a change of speed that is too much for a
    /// frame (a character that turns around at once, a game that stalled) takes the whole chain along, and only the rest is felt.
    fn carry(&mut self, from: &mut Transform, now: &Transform, time: f32) -> Vec3 {
        let way = now.rotation * from.rotation.inverse();
        let mut turn = if way.w < 0.0 { -way } else { way }.to_scaled_axis();
        let (angle, top) = (turn.length(), CALM * time);
        if angle > top {
            let along = Quat::from_scaled_axis(turn * (1.0 - top / angle));
            from.rotation = along * from.rotation;
            for l in &mut self.links { (l.world, l.speed, l.spin) = (along * l.world, along * l.speed, along * l.spin); }
            self.flow = self.flow.map(|f| along * f);
            self.place(from);
            turn *= top / angle;
        }
        let off = self.links.first().map_or(Vec3::ZERO, |l| l.off);
        let flow = (now.translation + now.rotation * off - from.translation - from.rotation * off) / time;
        let jolt = flow - self.flow.unwrap_or_default();
        // Seen for the first time, it may be in the middle of a run: the chain was moving with it.
        let more = if self.flow.is_none() { 1.0 } else { 1.0 - (CALM * self.long / jolt.length().max(1e-6)).min(1.0) };
        self.given = jolt * more;
        if more > 0.0 { for l in &mut self.links { l.speed += self.given; } }
        self.flow = Some(flow);
        turn / time
    }

    /// One step, with what holds the chain at `hold`, where it came with the speed `go` and the turn `turn`. Returns whether nothing moved.
    fn step(&mut self, hold: &Transform, (go, turn): (Vec3, Vec3), k: &Rate, air: &Air, around: &[Round], all: &mut Vec<Work>) -> bool {
        let (h, size) = (k.h, self.size);
        let fall = air.gravity * self.def.gravity + go * k.drag;
        // Where each bone would be at the end of the step if it went on as it is, and what the springs say of it there.
        all.clear();
        for l in &self.links {
            let now = turned(l.world, l.spin * h);
            let (above, spin, gap) = match l.up { None => (hold.rotation, turn, Vec3::ZERO), Some(u) => (all[u].turn, self.links[u].spin, if l.gap == Vec3::ZERO { Vec3::ZERO } else { all[u].turn * l.gap }) };
            let off = between(above * l.pose.rotation, now) - (l.spin - spin) * h;
            let mut push = fall;
            if self.def.wind != 0.0 { push += blow(air, slower(l.speed, l.speed - self.given), l.at, self.def.wind, h); }
            let (mass, rod) = (l.len / size, now * l.rod / size);
            let dir = rod / mass;
            let ask = off * -k.back - dir * (off.dot(dir) * (UNTWIST - k.back).max(0.0));
            all.push(Work { turn: now, rod: rod.into(), gap: (gap / size).into(), push: ((l.speed + push * h) * (mass / size)).into(), ask: ask.into(), ..FREE });
        }
        solve(&self.links, all, size, 1.0 + h * k.drag, k.firm, (go / size).into(), turn.into());
        let mut still = true;
        for i in 0..self.links.len() {
            let l = &self.links[i];
            let (head, above) = l.up.map_or_else(|| (hold.translation + hold.rotation * l.off, hold.rotation), |u| { let p = &self.links[u]; (p.head + p.world * l.off, p.world) });
            let (from, spin) = (l.world, Vec3::from(all[i].spin));
            let mut now = turned(from, spin * h);
            let mut dir = now * l.rod / l.len;
            let free = dir;
            if k.cos > -0.9999 {
                let aim = above * (l.pose.rotation * l.rod) / l.len;
                let cos = dir.dot(aim);
                if cos < k.cos { dir = aim * k.cos + (dir - aim * cos).try_normalize().unwrap_or_else(|| aim.any_orthonormal_vector()) * k.sin; }
            }
            for o in around {
                let (at, r) = (head + dir * l.len, o.r + self.def.radius);
                let from = middle(o, at);
                let gap = at - from;
                if gap.length_squared() >= r * r { continue; }
                dir = (from + gap.try_normalize().unwrap_or(dir) * r - head).try_normalize().unwrap_or(dir);
            }
            let hit = dir != free;
            if hit { now = (Quat::from_rotation_arc(free, dir.normalize()) * now).normalize(); }
            let l = &mut self.links[i];
            let (at, was) = (head + dir * l.len, l.speed);
            // The speed is the way that it really went: what a limit or a part of the body stopped is gone.
            l.speed = (at - l.at) / h;
            (l.world, l.head, l.at, l.spin) = (now, head, at, if hit { between(from, now) / h } else { spin });
            still &= l.speed.length_squared() < 1e-6 && (l.speed - was).length_squared() < 1e-8;
        }
        still
    }

    /// One frame: what holds the chain is now at `now`. `posed`: the pose of some bone changed.
    fn advance(&mut self, now: Transform, dt: f32, air: &Air, around: &[Round], posed: bool, all: &mut Vec<Work>) {
        let went = self.held.map_or(0.0, |h| h.translation.distance(now.translation));
        // Taken to another place at once: it does not swing from there to here.
        let fresh = self.held.is_none() || crate::motion::jumped(went, self.went);
        let mut from = self.held.filter(|_| !fresh).unwrap_or(now);
        let calm = from == now && !posed && !fresh && self.pull == air.gravity;
        if self.rest && calm && (self.def.wind == 0.0 || air.wind.length_squared() < 0.0025) { return; }
        (self.held, self.went, self.pull, self.rest) = (Some(now), went, air.gravity, false);
        if posed || fresh || from.scale != now.scale { self.shape(now.scale); }
        if fresh { self.settle(&now, all); }
        if dt <= 0.0 {
            self.place(&now);
        } else {
            // A frame of 1/60 s is two steps, not three because of a rounding.
            let n = (dt / STEP - 0.01).ceil().clamp(1.0, MOST);
            let h = (dt / n).min(STEP * 1.02);
            let k = Rate::new(&self.def, self.slow, self.def.gravity.abs() * air.gravity.length() / self.long, h);
            let turn = self.carry(&mut from, &now, h * n);
            let off = self.links.first().map_or(Vec3::ZERO, |l| l.off);
            let (mut moved, mut last): (Vec<Round>, Vec3) = (vec![], from.translation + from.rotation * off);
            for i in 1..=n as u32 {
                let t = i as f32 / n;
                let hold = if i == n as u32 { now } else { Transform { translation: from.translation.lerp(now.translation, t), rotation: from.rotation.slerp(now.rotation, t), scale: now.scale } };
                // The parts of the body come along with what holds the chain.
                if !around.is_empty() {
                    let (back, turn) = (now.translation, hold.rotation * now.rotation.inverse());
                    let carry = |p: Vec3| hold.translation + turn * (p - back);
                    moved.clear();
                    moved.extend(around.iter().map(|o| Round { a: carry(o.a), b: carry(o.b), r: o.r }));
                }
                let head = hold.translation + hold.rotation * off;
                self.rest = self.step(&hold, ((head - last) / h, turn), &k, air, &moved, all) && calm;
                last = head;
            }
        }
        for i in 0..self.links.len() {
            let above = self.links[i].up.map_or(now.rotation, |u| self.links[u].world);
            self.links[i].turn = (above.inverse() * self.links[i].world).normalize();
        }
    }
}

/// What the search for the bones of a model reads.
#[derive(SystemParam)]
pub(crate) struct Model<'w, 's> {
    kids: Query<'w, 's, &'static Children>,
    up: Query<'w, 's, &'static ChildOf>,
    names: Query<'w, 's, &'static Name>,
    objects: Query<'w, 's, (), With<Obj>>,
    meshes: Query<'w, 's, (Option<&'static SkinnedMesh>, Option<&'static Aabb>), With<Mesh3d>>,
}

impl Model<'_, '_> {
    /// Finds the bones of the chains and of the colliders. False = the model is not here yet.
    fn bind(&self, e: Entity, s: &mut Springs, tf: &Query<&mut Transform>) -> bool {
        let mut todo: Vec<(Entity, u32)> = self.kids.get(e).map(|k| k.iter().map(|k| (k, 1)).collect()).unwrap_or_default();
        let mut named: HashMap<String, (Entity, u32)> = default();
        let mut joints: HashSet<Entity> = default();
        s.meshes.clear();
        while let Some((k, deep)) = todo.pop() {
            if self.objects.contains(k) { continue; }
            if let Ok((skin, _)) = self.meshes.get(k) {
                s.meshes.push(k);
                if let Some(skin) = skin { joints.extend(skin.joints.iter().copied()); }
            } else if let Ok(n) = self.names.get(k) {
                named.entry(core::glb::bone_key(n.as_str())).or_insert((k, deep));
            }
            if let Ok(c) = self.kids.get(k) { todo.extend(c.iter().map(|c| (c, deep + 1))); }
        }
        if s.meshes.is_empty() { return false; }
        // The chains nearest to the body first: one that starts inside another is held by it.
        s.chains.sort_by_key(|c| named.get(&c.key).map_or(u32::MAX, |b| b.1));
        let firsts: HashSet<Entity> = s.chains.iter().filter_map(|c| named.get(&c.key)).map(|b| b.0).collect();
        for c in s.chains.iter_mut() {
            if c.links.first().is_some_and(|l| named.get(&c.key).is_some_and(|b| b.0 == l.bone)) { continue; }
            c.links.clear();
            c.held = None;
            if let Some((first, _)) = named.get(&c.key) { self.follow(*first, None, c, &firsts, &joints, tf); }
        }
        for x in &mut s.colliders {
            let find = |n: &str| named.get(&core::glb::bone_key(n)).map(|b| b.0);
            x.bones = find(&x.def.bone).map(|a| (a, x.def.to_bone.as_deref().and_then(find)));
        }
        true
    }

    /// Adds a bone and all the ones below it.
    fn follow(&self, bone: Entity, up: Option<usize>, c: &mut Chain, firsts: &HashSet<Entity>, joints: &HashSet<Entity>, tf: &Query<&mut Transform>) {
        let Ok(pose) = tf.get(bone) else { return };
        let me = c.links.len();
        c.links.push(Link::new(bone, up, *pose));
        let mut shape: Option<Vec3> = None;
        for k in self.kids.get(bone).into_iter().flat_map(|k| k.iter()) {
            if self.objects.contains(k) { continue; }
            if let Ok((skin, size)) = self.meshes.get(k) {
                if skin.is_none() && let Some(b) = size { shape.get_or_insert(tip(b)); }
                continue;
            }
            let Ok(t) = tf.get(k) else { continue };
            // The mark that some programs leave at the end of the last bone: it says where that bone ends, and moves nothing.
            let mark = !joints.contains(&k) && self.kids.get(k).map_or(0, |k| k.len()) == 0;
            c.links[me].ends += 1.0;
            if mark || firsts.contains(&k) { c.links[me].fixed += t.translation; } else { self.follow(k, Some(me), c, firsts, joints, tf); }
        }
        if c.links[me].ends > 0.0 { return; }
        // The last bone ends where its piece does; without one, it is as long as the bone above and points the same way.
        let t = c.links[me].pose;
        let long = if up.is_some() { t.translation.length() } else { let s = ik::world_of(bone, tf, &self.up).scale.max_element().max(1e-6); (t.translation.length() * s).clamp(0.05, 0.2) / s };
        c.links[me].fixed = shape.unwrap_or_else(|| t.rotation.inverse() * t.translation.normalize_or(Vec3::Y) * long);
        c.links[me].ends = 1.0;
    }
}

/// End of a piece farther from where it turns, along its longest side.
fn tip(b: &Aabb) -> Vec3 {
    let (c, half) = (Vec3::from(b.center), Vec3::from(b.half_extents));
    let side = half.max_position();
    let mut end = c;
    end[side] += half[side] * if c[side] < 0.0 { -1.0 } else { 1.0 };
    end
}

#[allow(clippy::too_many_arguments)] // a system of Bevy
pub(crate) fn sway(mut q: Query<(Entity, &mut Springs)>, mut tf: Query<&mut Transform>, model: Model, cams: Query<&Camera>, seen: Query<&ViewVisibility>, time: Res<Time<Virtual>>,
    gravity: Option<Res<avian3d::prelude::Gravity>>, wind: Option<Res<crate::particles::Wind>>, mut cost: ResMut<Cost>, mut around: Local<Vec<Round>>, mut work: Local<Vec<Work>>) {
    let start = bevy::platform::time::Instant::now();
    let camera = cams.iter().any(|c| c.is_active);
    let air = Air { gravity: gravity.map_or(Vec3::NEG_Y * 9.81, |g| g.0), wind: wind.map_or(Vec3::ZERO, |w| w.0), time: time.elapsed_secs_wrapped() };
    for (e, mut s) in &mut q {
        let s = &mut *s;
        if !s.bound {
            if s.wait > 0 { s.wait -= 1; continue; }
            s.bound = model.bind(e, s, &tf);
            if !s.bound { s.wait = 5; continue; }
        }
        // Without a camera (`run` between photos) nothing says what is seen: everything moves.
        if camera && !s.meshes.iter().any(|m| seen.get(*m).is_ok_and(|v| v.get())) {
            if s.meshes.iter().any(|m| !seen.contains(*m)) { s.bound = false; }
            for c in &mut s.chains { c.held = None; }
            continue;
        }
        around.clear();
        if !s.colliders.is_empty() {
            let size = ik::world_of(e, &tf, &model.up).scale.abs().max_element();
            for x in &s.colliders {
                let Some((a, b)) = x.bones else { continue };
                let place = |b: Entity, off: Vec3| { let w = ik::world_of(b, &tf, &model.up); w.translation + w.rotation * (off * size) };
                let a = place(a, x.def.offset.into());
                around.push(Round { a, b: b.map_or(a, |b| place(b, Vec3::ZERO)), r: x.def.radius * size });
            }
        }
        let mut held: Option<(Entity, Transform)> = None;
        for c in &mut s.chains {
            // The pose of this frame: what the animation wrote, or the one kept from before when nobody wrote.
            let mut changed = false;
            for l in &mut c.links {
                let Ok(t) = tf.get(l.bone) else { s.bound = false; break };
                let pose = if t.rotation == l.turn { Transform { rotation: l.pose.rotation, ..*t } } else { *t };
                changed |= pose != l.pose;
                l.pose = pose;
            }
            let Some(up) = c.links.first().and_then(|l| model.up.get(l.bone).ok()).map(|p| p.parent()) else { continue };
            // Several chains of one head: what holds them is counted once. Not when a chain holds it.
            let now = match held { Some((h, t)) if h == up => t, _ => ik::world_of(up, &tf, &model.up) };
            held = Some((up, now));
            c.advance(now, time.delta_secs(), &air, &around, changed, &mut work);
            cost.bones += c.links.len() as u64;
            for l in &c.links { if let Ok(mut t) = tf.get_mut(l.bone) && t.rotation != l.turn { t.rotation = l.turn; } }
        }
        if !s.bound { for c in &mut s.chains { c.links.clear(); } s.wait = 0; }
    }
    cost.total += start.elapsed();
    cost.frames += 1;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::physics::SpringChain;

    const DOWN: Air = Air { gravity: Vec3::new(0.0, -9.81, 0.0), wind: Vec3::ZERO, time: 0.0 };

    /// A straight chain of `n` bones of 0.1 m that points to +X, held at the origin.
    fn chain(def: SpringChain, n: usize) -> Chain {
        let mut links: Vec<Link> = (0..n).map(|i| Link::new(Entity::PLACEHOLDER, i.checked_sub(1), Transform::from_xyz(if i == 0 { 0.0 } else { 0.1 }, 0.0, 0.0))).collect();
        for l in &mut links { l.ends = 1.0; }
        links[n - 1].fixed = Vec3::X * 0.1;
        Chain { def, key: String::new(), links, held: None, went: 0.0, flow: None, given: Vec3::ZERO, size: 0.1, long: 0.1, slow: 1.0, rest: false, pull: Vec3::ZERO }
    }
    /// The same chain, with each bone turned this much from the one above.
    fn bent(def: SpringChain, n: usize, by: Quat) -> Chain {
        let mut c = chain(def, n);
        for l in &mut c.links[1..] { l.pose.rotation = by; }
        c
    }
    fn frame(c: &mut Chain, at: Transform, dt: f32, air: &Air, around: &[Round], posed: bool) { c.advance(at, dt, air, around, posed, &mut vec![]); }
    fn end(c: &Chain) -> Vec3 { c.links.last().unwrap().at }
    fn hold(x: f32) -> Transform { Transform::from_xyz(x, 0.0, 0.0) }
    /// Angle between two turns, right for the tiny ones too (`angle_between` rounds them to 0.04 degrees).
    fn apart(a: Quat, b: Quat) -> f32 { (a * b.inverse()).xyz().length().min(1.0).asin() * 2.0 }
    fn run(c: &mut Chain, secs: f32, fps: f32, air: &Air, mut at: impl FnMut(f32) -> Transform) {
        for i in 1..=(secs * fps).round() as u32 { frame(c, at(i as f32 / fps), 1.0 / fps, &Air { time: i as f32 / fps, ..*air }, &[], false); }
    }

    #[test]
    fn at_rest_it_is_the_pose() {
        let mut c = chain(SpringChain::new("a"), 5);
        run(&mut c, 2.0, 60.0, &DOWN, |_| hold(0.0));
        assert!(end(&c).distance(Vec3::X * 0.5) < 1e-5, "{}", end(&c));
        assert!(c.links.iter().all(|l| apart(l.turn, Quat::IDENTITY) < 1e-4));
        assert!(c.rest, "the count stops");
    }

    #[test]
    fn it_lags_behind_and_comes_back() {
        let mut c = chain(SpringChain::new("a"), 4);
        run(&mut c, 0.5, 60.0, &DOWN, |_| hold(0.0));
        // Goes 1 m to the side (across the chain) in 0.2 s and stops.
        let go = |t: f32| Transform::from_xyz(0.0, 0.0, (t / 0.2).min(1.0));
        run(&mut c, 0.1, 60.0, &DOWN, go);
        assert!(end(&c).z < 0.5 - 0.05, "the tip stays behind: {}", end(&c));
        let mut past = 0.0f32;
        for i in 1..=180 { frame(&mut c, hold(0.0).with_translation(Vec3::Z * (0.5 + i as f32 / 12.0).min(1.0)), 1.0 / 60.0, &DOWN, &[], false); past = past.max(end(&c).z - 1.0); }
        assert!(past > 0.02, "it swings past: {past}");
        assert!(end(&c).distance(Vec3::new(0.4, 0.0, 1.0)) < 1e-3, "and comes back to the pose: {}", end(&c));
    }

    #[test]
    fn a_rope_hangs() {
        let mut c = chain(SpringChain { stiffness: 0.0, gravity: 1.0, max_angle: 180.0, ..SpringChain::new("a") }, 5);
        run(&mut c, 12.0, 60.0, &DOWN, |_| hold(0.0));
        assert!(end(&c).distance(Vec3::NEG_Y * 0.5) < 0.01, "{}", end(&c));
    }

    #[test]
    fn it_never_stretches() {
        let mut c = chain(SpringChain { stiffness: 0.2, damping: 0.1, gravity: 0.5, wind: 1.0, max_angle: 180.0, ..SpringChain::new("a") }, 6);
        for i in 0..1200u32 {
            let t = i as f32 / 60.0;
            let at = Transform::from_xyz((t * 7.0).sin() * 0.6, (t * 11.0).cos() * 0.4, t * 3.0).with_rotation(Quat::from_euler(EulerRot::YXZ, (t * 5.0).sin() * 2.0, (t * 9.0).cos(), t));
            frame(&mut c, at, 1.0 / 60.0, &Air { wind: Vec3::new(9.0, 0.0, -4.0), time: t, ..DOWN }, &[], false);
            for l in &c.links {
                assert!((l.head.distance(l.at) - 0.1).abs() < 1e-4, "{i}: {}", l.head.distance(l.at));
                assert!(l.at.is_finite() && l.speed.length() < 40.0, "{i}: {}", l.speed);
            }
            for p in c.links.windows(2) { assert!(p[0].at.distance(p[1].head) < 1e-4, "{i}: the bones stay together"); }
        }
    }

    /// The same movement at 30, 60 and 144 frames per second ends in the same place.
    #[test]
    fn the_frame_rate_does_not_change_it() {
        // Starts slowly: the first frame of each one is not at the same time.
        let go = |t: f32| {
            let e = (t * 2.0).min(1.0);
            let e = e * e * (3.0 - 2.0 * e) * 0.5;
            Transform::from_xyz(0.0, (t * 4.0).sin() * 0.2 * e, (t * 6.0).sin() * 0.3 * e).with_rotation(Quat::from_rotation_y((t * 3.0).sin() * e))
        };
        let mut swing = 0.0f32;
        for def in [SpringChain::new("a"), SpringChain { stiffness: 0.35, damping: 0.4, gravity: 0.5, ..SpringChain::new("a") }, SpringChain { stiffness: 0.8, damping: 0.1, ..SpringChain::new("a") }] {
            let ends: Vec<Vec<Vec3>> = [30.0, 60.0, 144.0].iter().map(|fps| {
                let mut c = chain(def.clone(), 4);
                run(&mut c, 0.25, *fps, &DOWN, |_| go(0.0));
                (0..8).map(|k| { run(&mut c, 0.5, *fps, &DOWN, |t| go(k as f32 * 0.5 + t)); end(&c) }).collect()
            }).collect();
            for k in 0..8 {
                swing = swing.max(ends[1][k].distance(go(k as f32 * 0.5 + 0.5).transform_point(Vec3::X * 0.4)));
                for other in [&ends[0], &ends[2]] { assert!(ends[1][k].distance(other[k]) < 0.025, "{def:?} at {k}: {} and {}", ends[1][k], other[k]); }
            }
        }
        assert!(swing > 0.1, "the chains did move: {swing}");
    }

    /// Without damping a pendulum goes on for a long time, and never swings higher than where it started.
    #[test]
    fn a_pendulum_keeps_swinging() {
        let mut c = chain(SpringChain { stiffness: 0.0, damping: 0.0, gravity: 1.0, max_angle: 180.0, ..SpringChain::new("a") }, 1);
        c.links[0].fixed = Vec3::new(0.5, -0.5, 0.0);
        let mut high = |secs: f32| { let mut top = -1.0f32; for _ in 0..(secs * 60.0) as u32 { frame(&mut c, hold(0.0), 1.0 / 60.0, &DOWN, &[], false); top = top.max(end(&c).y); } top };
        let (first, later) = (high(3.0), high(7.0));
        let last = high(3.0);
        assert!((-0.505..-0.495).contains(&first) && later <= first && last > -0.66, "{first}, {later} and {last}");
    }

    /// `stiffness` is the swing of the whole chain and `damping` how fast it stops, with any number of bones and in any pose.
    #[test]
    fn the_whole_chain_swings_as_asked() {
        let def = SpringChain { stiffness: 0.5, damping: 0.1, max_angle: 180.0, ..SpringChain::new("a") };
        let turn = Quat::from_rotation_z(1.0);
        for (name, mut c) in [("1", chain(def.clone(), 1)), ("3", chain(def.clone(), 3)), ("6", chain(def.clone(), 6)), ("12", chain(def.clone(), 12)), ("6 bent", bent(def.clone(), 6, turn))] {
            frame(&mut c, hold(0.0), 1.0 / 60.0, &DOWN, &[], false);
            let n = c.links.len();
            for (i, l) in c.links.iter_mut().enumerate() { l.speed = Vec3::Z * 0.2 * ((i + 1) as f32 / n as f32).powi(2); }
            let way: Vec<f32> = (0..360).map(|_| { frame(&mut c, hold(0.0), 1.0 / 120.0, &DOWN, &[], false); end(&c).z }).collect();
            let cross: Vec<f32> = (1..way.len()).filter(|&i| way[i - 1] * way[i] < 0.0).map(|i| i as f32 - way[i] / (way[i] - way[i - 1])).collect();
            let hertz = (cross.len() - 1) as f32 * 60.0 / (cross[cross.len() - 1] - cross[0]);
            let tops: Vec<f32> = cross.windows(2).map(|c| way[c[0] as usize..=c[1] as usize].iter().fold(0.0f32, |a, b| a.max(b.abs()))).collect();
            let fade = (tops[1] / tops[5]).ln() / 4.0;
            let damping = fade / (std::f32::consts::PI.powi(2) + fade * fade).sqrt();
            assert!((2.8..3.1).contains(&hertz) && (0.08..0.13).contains(&damping), "{name} bones: {hertz} swings per second, damping {damping}");
        }
    }

    /// Runs, jumps and turns around: the tip of a long chain sways and does not shake.
    #[test]
    fn a_long_chain_does_not_shake() {
        for n in [3, 6, 12] {
            let mut c = chain(SpringChain::new("a"), n);
            let mut fast: Vec<f32> = (0..600).map(|i| { frame(&mut c, person(i as f32 / 60.0), 1.0 / 60.0, &DOWN, &[], false); c.links[n - 1].spin.length() }).collect();
            fast.sort_by(f32::total_cmp);
            assert!(fast[300] < 8.0 && fast[599] < 40.0, "{n} bones: {} rad/s, {} at most", fast[300], fast[599]);
        }
    }
    /// Someone who runs up and down, with steps, jumps and turns around.
    fn person(t: f32) -> Transform {
        let (turns, f) = ((t / 2.0).floor(), ((t % 2.0) / 0.3).min(1.0));
        let jump = (t % 5.0 - 3.5).max(0.0);
        let at = Vec3::new(5.0 * (2.0 - (t % 4.0 - 2.0).abs()), 1.5 + 0.05 * (t * 19.0).sin() + (4.0 * jump - 4.9 * jump * jump).max(0.0), 0.03 * (t * 9.5).sin());
        Transform::from_translation(at).with_rotation(Quat::from_euler(EulerRot::YXZ, std::f32::consts::PI * (turns + f * f * (3.0 - 2.0 * f)), 0.1 * (t * 19.0).sin(), 0.05 * (t * 9.5).sin()))
    }

    /// Chains of every kind, moved in every way: none of them comes apart, goes past its limits or spins out of control.
    #[test]
    fn any_chain_stays_in_one_piece() {
        let mut seed = 9u32;
        let mut dice = |n: u32| { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; seed % n };
        for round in 0..300 {
            let mut pick = |v: &[f32]| v[dice(v.len() as u32) as usize];
            let (n, long, fork) = (pick(&[1.0, 2.0, 3.0, 5.0, 8.0, 12.0]) as usize, pick(&[0.15, 0.4, 0.8]), pick(&[0.0, 0.0, 1.0]) > 0.0);
            let def = SpringChain {
                stiffness: pick(&[0.0, 0.2, 0.4, 0.5, 0.7, 1.0]), damping: pick(&[0.0, 0.02, 0.1, 0.3, 0.6, 1.0]), gravity: pick(&[0.0, 0.3, 1.0, -0.2]), wind: pick(&[0.0, 0.0, 1.0]),
                max_angle: pick(&[180.0, 180.0, 70.0, 30.0, 10.0]), radius: 0.01, ..SpringChain::new("a")
            };
            let mut links: Vec<Link> = vec![];
            for i in 0..n {
                let up = if fork && i > 0 { Some(pick(&[0.0, 0.3, 0.6, 1.0]) * (i - 1) as f32).map(|u| u as usize) } else { i.checked_sub(1) };
                let at = Vec3::new(if i == 0 { 0.0 } else { long / n as f32 * pick(&[0.3, 1.0, 1.0, 2.0]) }, 0.0, if fork { pick(&[-0.02, 0.0, 0.02]) } else { 0.0 });
                let mut l = Link::new(Entity::PLACEHOLDER, up, Transform::from_translation(at).with_rotation(Quat::from_euler(EulerRot::YXZ, pick(&[0.0, 0.7, -1.0]), pick(&[0.0, 0.5]), pick(&[0.0, 0.0, 0.9]))));
                if let Some(u) = up { links[u].ends += 1.0; }
                l.ends = 0.0;
                links.push(l);
            }
            for l in &mut links { if l.ends == 0.0 { (l.fixed, l.ends) = (Vec3::X * (long / n as f32), 1.0); } }
            let mut c = Chain { links, ..chain(def.clone(), 1) };
            let (way, fps) = (pick(&[0.0, 1.0, 2.0]) as u32, pick(&[30.0, 60.0, 144.0]));
            let around: Vec<Round> = if pick(&[0.0, 1.0]) > 0.0 { vec![Round { a: Vec3::new(0.0, -0.1, 0.0), b: Vec3::new(0.0, -0.1, 0.2), r: 0.12 }] } else { vec![] };
            let (mut fast, mut jerk) = (vec![], Transform::IDENTITY);
            for i in 0..(4.0 * fps) as u32 {
                let t = i as f32 / fps;
                let at = match way {
                    0 => person(t),
                    1 => Transform::from_xyz((t * 7.0).sin() * 0.6, (t * 11.0).cos() * 0.4, t * 3.0).with_rotation(Quat::from_euler(EulerRot::YXZ, (t * 5.0).sin() * 2.0, (t * 9.0).cos(), t)),
                    _ => { if i % 10 == 0 { let mut r = || pick(&[-1.0, -0.5, 0.0, 0.5, 1.0]); jerk = Transform::from_xyz(r() * 0.4, r() * 0.4, r() * 0.4).with_rotation(Quat::from_euler(EulerRot::YXZ, r() * 3.0, r(), r())); } jerk }
                };
                let body: Vec<Round> = around.iter().map(|o| Round { a: at.transform_point(o.a), b: at.transform_point(o.b), r: o.r }).collect();
                c.advance(at, 1.0 / fps, &Air { wind: Vec3::new(6.0, 0.0, 2.0), time: t, ..DOWN }, &body, false, &mut vec![]);
                for l in &c.links {
                    assert!(l.at.is_finite() && (l.head.distance(l.at) - l.len).abs() < 1e-3 * long, "chain {round} at {i}: {} and {}", l.head.distance(l.at), l.len);
                    if def.max_angle < 180.0 && around.is_empty() {
                        let (a, b) = (l.turn * l.rod / l.len, l.pose.rotation * l.rod / l.len);
                        assert!(a.angle_between(b).to_degrees() < def.max_angle + 0.2, "chain {round} at {i}: {} of {}", a.angle_between(b).to_degrees(), def.max_angle);
                    }
                }
                fast.push(c.links.iter().map(|l| l.spin.length()).fold(0.0, f32::max));
            }
            fast.sort_by(f32::total_cmp);
            assert!(fast[fast.len() / 2] < 70.0 && fast[fast.len() - 1] < 300.0, "chain {round}, {n} bones, {def:?}, way {way}: {} rad/s, {} at most", fast[fast.len() / 2], fast[fast.len() - 1]);
        }
    }

    #[test]
    fn it_goes_around_a_ball() {
        let mut c = chain(SpringChain { stiffness: 0.0, damping: 0.6, gravity: 1.0, radius: 0.02, max_angle: 180.0, ..SpringChain::new("a") }, 6);
        let ball = Round { a: Vec3::new(0.05, -0.25, 0.0), b: Vec3::new(0.05, -0.25, 0.3), r: 0.15 };
        for _ in 0..600 { frame(&mut c, hold(0.0), 1.0 / 60.0, &DOWN, &[ball], false); }
        for l in &c.links { assert!(l.at.distance(middle(&ball, l.at)) > 0.17 - 0.002, "{}", l.at); }
        assert!(c.links.iter().any(|l| l.at.distance(middle(&ball, l.at)) < 0.18), "it leans on the ball");
        // The ball leaves: it falls from where it is, without the speed of all the time it was held.
        frame(&mut c, hold(0.0), 1.0 / 60.0, &DOWN, &[], false);
        assert!(c.links.iter().all(|l| l.speed.length() < 1.5), "{:?}", c.links.iter().map(|l| l.speed.length()).collect::<Vec<_>>());
    }

    #[test]
    fn it_stays_inside_the_angle() {
        let mut c = chain(SpringChain { stiffness: 0.1, damping: 0.0, gravity: 2.0, max_angle: 20.0, ..SpringChain::new("a") }, 4);
        for i in 0..600u32 {
            let t = i as f32 / 60.0;
            frame(&mut c, Transform::from_xyz(0.0, (t * 12.0).sin() * 0.5, 0.0), 1.0 / 60.0, &DOWN, &[], false);
            for l in &c.links { let a = apart(l.turn, Quat::IDENTITY).to_degrees(); assert!(a < 20.1, "{i}: {a}"); }
        }
    }

    #[test]
    fn taken_far_away_it_does_not_swing() {
        let mut c = chain(SpringChain::new("a"), 4);
        run(&mut c, 0.5, 60.0, &DOWN, |_| hold(0.0));
        frame(&mut c, hold(300.0), 1.0 / 60.0, &DOWN, &[], false);
        assert!(end(&c).distance(Vec3::X * 300.4) < 1e-3);
        // Something that flies at 300 m/s is not taken from place to place: it sways.
        run(&mut c, 1.0, 60.0, &DOWN, |t| Transform::from_xyz(300.0, (t * 12.0).sin() * 0.1, 300.0 * t));
        assert!(c.links.iter().any(|l| apart(l.turn, Quat::IDENTITY) > 0.1));
    }

    #[test]
    fn the_wind_pushes_it_and_a_paused_game_stops_it() {
        let mut c = chain(SpringChain { stiffness: 0.4, wind: 1.0, ..SpringChain::new("a") }, 4);
        run(&mut c, 2.0, 60.0, &Air { wind: Vec3::Z * 6.0, ..DOWN }, |_| hold(0.0));
        assert!(end(&c).z > 0.1, "{}", end(&c));
        let (at, turns) = (end(&c), c.links.iter().map(|l| l.turn).collect::<Vec<_>>());
        for _ in 0..30 { frame(&mut c, hold(0.0), 0.0, &Air { wind: Vec3::Z * 6.0, ..DOWN }, &[], true); }
        assert_eq!(end(&c), at);
        for (l, t) in c.links.iter().zip(turns) { assert!(apart(l.turn, t) < 1e-3); }
    }

    /// A bone that holds two others ends in the middle of them, and both follow it.
    #[test]
    fn a_fork_sways_as_one() {
        let mut c = chain(SpringChain { stiffness: 0.3, ..SpringChain::new("a") }, 1);
        c.links[0].fixed = Vec3::ZERO;
        c.links[0].ends = 2.0;
        for z in [-0.05, 0.05] { let mut l = Link::new(Entity::PLACEHOLDER, Some(0), Transform::from_xyz(0.1, 0.0, z)); (l.fixed, l.ends) = (Vec3::X * 0.1, 1.0); c.links.push(l); }
        run(&mut c, 0.3, 60.0, &DOWN, |t| Transform::from_xyz(0.0, 4.0 * t * t, 0.0));
        assert!(c.links[0].rod.distance(Vec3::X * 0.1) < 1e-6);
        for k in [1, 2] { assert!((c.links[k].head.distance(c.links[0].head) - Vec3::new(0.1, 0.0, 0.05).length()).abs() < 1e-4); }
        assert!((c.links[1].head.y - c.links[2].head.y).abs() < 1e-4 && c.links[1].head.y < c.links[0].head.y - 0.001);
    }

    /// A model with a tail of 4 bones (the last one only marks the end), as it comes from a file.
    fn model(app: &mut App) -> (Entity, Vec<Entity>) {
        let w = app.world_mut();
        let e = w.spawn((Name::new("object"), Transform::default())).id();
        let body = w.spawn((Name::new("Body"), Transform::from_xyz(0.0, 1.0, 0.0), ChildOf(e))).id();
        w.spawn((Name::new("skin"), Mesh3d::default(), Transform::default(), ChildOf(body)));
        let mut tail = vec![];
        for i in 0..4 { let up = tail.last().copied().unwrap_or(body); tail.push(w.spawn((Name::new(format!("mixamorig:Tail{i}")), Transform::from_xyz(0.2, 0.0, 0.0), ChildOf(up))).id()); }
        (e, tail)
    }
    fn app() -> App {
        let mut app = App::new();
        app.init_resource::<Time<Virtual>>().init_resource::<Cost>().add_systems(Update, sway.run_if(any_with_component::<Springs>));
        app
    }
    fn frames(app: &mut App, n: u32, mut each: impl FnMut(&mut World, u32)) {
        for i in 0..n { app.world_mut().resource_mut::<Time<Virtual>>().advance_by(std::time::Duration::from_micros(16_667)); each(app.world_mut(), i); app.update(); }
    }
    fn turns(w: &World, tail: &[Entity]) -> Vec<f32> { tail.iter().map(|b| apart(w.get::<Transform>(*b).unwrap().rotation, Quat::IDENTITY)).collect() }

    #[test]
    fn it_finds_the_bones_and_never_adds_up() {
        let mut app = app();
        let (e, tail) = model(&mut app);
        let def = core::physics::SpringBones { chains: vec![SpringChain { gravity: 0.4, ..SpringChain::new("Tail0") }], ..default() };
        attach(app.world_mut(), e, &def);
        frames(&mut app, 120, |w, i| w.get_mut::<Transform>(e).unwrap().translation.z = (i as f32 * 0.2).sin() * 0.3);
        let s = app.world().get::<Springs>(e).unwrap();
        assert_eq!(s.chains[0].links.iter().map(|l| l.bone).collect::<Vec<_>>(), tail[..3], "the mark at the end is not a bone");
        assert!(turns(app.world(), &tail)[0] > 0.02);
        // Nobody writes these bones: the pose is kept, and the weight bends them the same 10 s later.
        frames(&mut app, 600, |_, _| {});
        let first = turns(app.world(), &tail);
        frames(&mut app, 600, |_, _| {});
        for (a, b) in first.iter().zip(turns(app.world(), &tail)) { assert!((a - b).abs() < 1e-3 && *a < 1.0, "{a} and {b}"); }
        assert!(app.world().get::<Springs>(e).unwrap().chains[0].rest);
        // Without the component the model is as it came.
        detach(app.world_mut(), e);
        assert!(turns(app.world(), &tail).iter().all(|t| *t < 1e-3));
    }

    /// An animation that writes the bones every frame is where the sway starts from; new values do not stop the swing.
    #[test]
    fn the_animation_gives_the_pose_and_new_values_go_in_place() {
        let mut app = app();
        let (e, tail) = model(&mut app);
        let def = |stiffness| core::physics::SpringBones { chains: vec![SpringChain { stiffness, ..SpringChain::new("Tail0") }], ..default() };
        attach(app.world_mut(), e, &def(0.5));
        let pose = Quat::from_rotation_z(0.5);
        let bone = tail[1];
        frames(&mut app, 200, |w, _| w.get_mut::<Transform>(bone).unwrap().rotation = pose);
        assert!(apart(app.world().get::<Transform>(bone).unwrap().rotation, pose) < 1e-3);
        frames(&mut app, 4, |w, i| { w.get_mut::<Transform>(bone).unwrap().rotation = pose; w.get_mut::<Transform>(e).unwrap().translation.y = i as f32 * 0.1; });
        let speed = |w: &World| w.get::<Springs>(e).unwrap().chains[0].links[2].speed;
        let was = speed(app.world());
        assert!(was.length() > 0.5, "{was}");
        attach(app.world_mut(), e, &def(0.2));
        assert_eq!(speed(app.world()), was);
        change(app.world_mut(), e, "*", &Change { stiffness: Some(0.9), push: Some(Vec3::X), ..default() }).unwrap();
        assert_eq!((speed(app.world()), app.world().get::<Springs>(e).unwrap().chains[0].def.stiffness), (was + Vec3::X, 0.9));
        assert!(change(app.world_mut(), e, "Nose", &Change::default()).unwrap_err().contains("Use: Tail0"));
    }

    /// A chain that starts inside another takes over from there, and a part of the body keeps the chain away.
    #[test]
    fn a_chain_inside_another_and_a_part_of_the_body() {
        let mut app = app();
        let (e, tail) = model(&mut app);
        let def = core::physics::SpringBones {
            chains: vec![SpringChain { stiffness: 0.1, ..SpringChain::new("Tail2") }, SpringChain { gravity: 1.0, stiffness: 0.0, damping: 0.8, max_angle: 180.0, radius: 0.02, ..SpringChain::new("Tail0") }],
            colliders: vec![core::physics::SpringCollider { bone: "Body".into(), to_bone: None, radius: 0.3, offset: [0.0, -0.2, 0.0] }],
        };
        attach(app.world_mut(), e, &def);
        frames(&mut app, 600, |_, _| {});
        let s = app.world().get::<Springs>(e).unwrap();
        assert_eq!(s.chains.iter().map(|c| c.links.iter().map(|l| l.bone).collect::<Vec<_>>()).collect::<Vec<_>>(), [tail[..2].to_vec(), tail[2..3].to_vec()]);
        let ball = Vec3::new(0.0, 0.8, 0.0);
        for l in &s.chains[0].links { assert!(l.at.distance(ball) > 0.32 - 0.005, "{}", l.at); assert!(l.at.y < 0.95, "it fell: {}", l.at); }
        assert!(s.chains[1].links[0].head.distance(s.chains[0].links[1].at) < 1e-3, "the tip hangs from the first chain");
    }

    /// Cost of 20 chains of 5 bones that move, per frame of 1/60 s:
    /// `cargo test -p forja_runtime --lib springs::tests::cost -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn cost() {
        let mut all: Vec<Chain> = (0..20).map(|_| chain(SpringChain { wind: 0.5, gravity: 0.2, radius: 0.01, ..SpringChain::new("a") }, 5)).collect();
        let (ball, mut work) = (Round { a: Vec3::ZERO, b: Vec3::ZERO, r: 0.09 }, vec![]);
        let t = std::time::Instant::now();
        for i in 0..6000u32 {
            let at = Transform::from_xyz((i as f32 * 0.1).sin() * 0.2, 0.0, 0.0);
            for c in &mut all { c.advance(at, 1.0 / 60.0, &DOWN, &[ball, ball], true, &mut work); }
        }
        println!("20 chains of 5 bones: {:.2} us per frame", t.elapsed().as_secs_f64() * 1e6 / 6000.0);
    }
}
