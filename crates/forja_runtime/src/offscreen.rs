//! Characters nobody sees stop posing their bones (like Unity's Animator "cull update transforms"), and characters
//! seen small pose them less often (like Unreal's "update rate optimization").
//!
//! - **Why:** each animated character writes the Transform of every bone every frame (25 to 60), and each written
//!   bone is propagated again, checked for visibility and sent to the video card as skin. A city with 50 people
//!   walking spends this on all of them, also on the ones behind the camera.
//! - **How:** before the animation step, each animation player looks at the meshes of its model: if none was seen
//!   last frame by a camera or a shadow (Bevy's `ViewVisibility`), its bones leave the animation (the `AnimatedBy`
//!   link is kept aside). The clip time keeps running, so when the model comes back into view it wakes up at the
//!   right point of the walk, one frame later (the frame it enters still shows the pose it had when it left).
//! - **Small on screen:** a model under 15% of the height of the view poses its bones every 1/30 s, under 7.5% every
//!   1/20 s and under 4% every 1/15 s, each one on its own frames so the work spreads out. On the frames between,
//!   its bones point to no player (the `AnimatedBy` link is changed in place, nothing moves in memory), so Bevy skips
//!   them and nothing after it has new work for them. The clock, the states, the transitions and the events keep
//!   running every frame: only the pose waits. Not for models with ik, a ragdoll, spring bones or root motion (they
//!   read the pose every frame).
//! - **When not:** no active camera (the headless `run` draws only near its photos), the editor, players without a
//!   skinned mesh (a door or a platform: what they move may be seen through something else) and `FORJA_X_ANIM_ALL=1`
//!   (A/B measure; `FORJA_X_ANIM_RATE=0` keeps the cut of the unseen and poses the small ones every frame).
use crate::*;
use bevy::{animation::AnimatedBy, app::AnimationSystems, camera::primitives::Aabb, math::Vec3A};

type Map<K, V> = bevy::platform::collections::HashMap<K, V>;

/// Bones kept out of the animation while the model is not seen.
#[derive(Component)]
struct Dozing(Vec<Entity>);

/// A model seen small: its bones, the seconds until its next pose and whether its bones point away now.
#[derive(Component)]
struct Sparse { bones: Vec<Entity>, wait: f32, away: bool }

/// Skinned meshes of each player, found once and refreshed every second (a model may change under the player), and the
/// seconds between the poses of each one (0 = every frame), worked out again every 8 frames.
#[derive(Resource, Default)]
pub struct Seen { meshes: Map<Entity, Vec<Entity>>, every: Map<Entity, f32>, age: u32, frames: u32, asleep: u64, most: usize, players: usize,
    skipped: u64, skipped_most: usize, rate: bool }

pub fn plugin(app: &mut App) {
    if std::env::var_os("FORJA_X_ANIM_ALL").is_some() { return; }
    let rate = std::env::var("FORJA_X_ANIM_RATE").ok().is_none_or(|v| v != "0");
    app.insert_resource(Seen { rate, ..default() }).add_systems(PostUpdate, doze.before(AnimationSystems));
}

fn doze(world: &mut World) {
    if world.query_filtered::<(), With<AnimationPlayer>>().iter(world).next().is_none() { return; }
    let edit = world.contains_resource::<EditMode>();
    let any_cam = !edit && world.query::<&Camera>().iter(world).any(|c| c.is_active);
    let mut seen = std::mem::take(&mut *world.resource_mut::<Seen>());
    seen.age += 1;
    if seen.age >= 60 || seen.meshes.is_empty() {
        // The bones of a model may change (set_model): the small ones come back first and are found again.
        let small: Vec<Entity> = world.query_filtered::<Entity, With<Sparse>>().iter(world).collect();
        for p in small { calm(world, p); }
        seen.age = 0;
        seen.meshes = skins(world);
        seen.every.clear();
    }
    let players: Vec<(Entity, bool, bool)> = world.query_filtered::<(Entity, Has<Dozing>, Has<Sparse>), With<AnimationPlayer>>().iter(world).collect();
    let players_n = players.len();
    let lenses = if any_cam && seen.rate { lenses(world) } else { vec![] };
    let dt = world.resource::<Time>().delta_secs();
    let (mut sleep, mut wake, mut back, mut thin) = (vec![], vec![], vec![], vec![]);
    let mut asleep = 0;
    for (p, dozing, sparse) in players {
        let meshes = seen.meshes.get(&p).map_or(&[][..], Vec::as_slice);
        // Without a camera, every model moves (nothing decides what is seen).
        let visible = !any_cam || meshes.is_empty() || meshes.iter().any(|m| world.get::<ViewVisibility>(*m).is_none_or(|v| v.get()));
        if visible && dozing { wake.push(p); } else if !visible && !dozing { sleep.push(p); }
        asleep += usize::from(!visible);
        // Seen small: fewer poses. The size changes slowly, so each model is measured every 8 frames, on its own frame.
        let every = if visible && !lenses.is_empty() {
            let due = (seen.age as u64 + p.to_bits()).is_multiple_of(8);
            let known = if due { None } else { seen.every.get(&p).copied() };
            known.unwrap_or_else(|| { let e = if free(world, p) { every(size(world, meshes, &lenses), sparse) } else { 0.0 }; seen.every.insert(p, e); e })
        } else { 0.0 };
        if every > 0.0 { thin.push((p, every, sparse)); } else if sparse { back.push(p); }
    }
    // Frames without a camera (the `run` between photos) would only dilute the average.
    if any_cam { seen.frames += 1; seen.asleep += asleep as u64; seen.most = seen.most.max(asleep); }
    seen.players = seen.players.max(players_n);
    for p in back { calm(world, p); }
    for p in wake {
        let Some(Dozing(bones)) = world.entity_mut(p).take::<Dozing>() else { continue };
        for b in bones { if let Ok(mut e) = world.get_entity_mut(b) && !e.contains::<AnimatedBy>() { e.insert(AnimatedBy(p)); } }
    }
    if !sleep.is_empty() {
        let mut bones: Map<Entity, Vec<Entity>> = sleep.iter().map(|p| (*p, vec![])).collect();
        for (b, by) in world.query::<(Entity, &AnimatedBy)>().iter(world) { if let Some(v) = bones.get_mut(&by.0) { v.push(b); } }
        for (p, list) in bones {
            for b in &list { world.entity_mut(*b).remove::<AnimatedBy>(); }
            world.entity_mut(p).insert(Dozing(list));
        }
    }
    // Models that just got small: their bones, from the links. Each one starts at its own part of the wait.
    if thin.iter().any(|t| !t.2) {
        let mut bones: Map<Entity, Vec<Entity>> = thin.iter().filter(|t| !t.2).map(|t| (t.0, vec![])).collect();
        for (b, by) in world.query::<(Entity, &AnimatedBy)>().iter(world) { if let Some(v) = bones.get_mut(&by.0) { v.push(b); } }
        for &(p, every, _) in thin.iter().filter(|t| !t.2) {
            let list = bones.remove(&p).unwrap_or_default();
            world.entity_mut(p).insert(Sparse { bones: list, wait: every * ((p.to_bits() % 8) as f32 + 0.5) / 8.0, away: false });
        }
    }
    let mut skipped = 0;
    for (p, every, _) in thin {
        let Some(mut s) = world.get_mut::<Sparse>(p) else { continue };
        s.wait -= dt;
        let pose = s.wait <= 0.0;
        if pose { s.wait = (s.wait + every).max(0.0); }
        skipped += usize::from(!pose);
        if pose != s.away { continue; }
        // The bones point back to the player on the frame it poses, and to no player on the frames between.
        s.away = !pose;
        let (to, bones) = (if pose { p } else { Entity::PLACEHOLDER }, std::mem::take(&mut s.bones));
        for b in &bones { if let Some(mut a) = world.get_mut::<AnimatedBy>(*b) { a.0 = to; } }
        if let Some(mut s) = world.get_mut::<Sparse>(p) { s.bones = bones; }
    }
    if any_cam { seen.skipped += skipped as u64; seen.skipped_most = seen.skipped_most.max(skipped); }
    *world.resource_mut::<Seen>() = seen;
}

/// A small model poses every frame again: its bones point back to its player.
fn calm(world: &mut World, p: Entity) {
    let Some(s) = world.entity_mut(p).take::<Sparse>() else { return };
    if s.away { for b in s.bones { if let Some(mut a) = world.get_mut::<AnimatedBy>(b) { a.0 = p; } } }
}

/// May the model of the player pose less often? Not with ik, a ragdoll, spring bones or root motion: they read the
/// pose of the bones every frame.
fn free(world: &World, p: Entity) -> bool {
    let mut e = p;
    loop {
        if world.get::<Obj>(e).is_some() {
            return !(world.get::<crate::ik::Ik>(e).is_some() || world.get::<crate::ragdoll::Ragdoll>(e).is_some() || world.get::<crate::springs::Springs>(e).is_some()
                || crate::animator::moves_by_hips(world, e));
        }
        match world.get::<ChildOf>(e) { Some(c) => e = c.parent(), None => return false }
    }
}

/// Each active camera: where it is, the tangent of half its vertical angle (perspective, else 0) and half the height
/// it sees (orthographic, else 0).
fn lenses(world: &mut World) -> Vec<(Vec3, f32, f32)> {
    world.query::<(&Camera, &GlobalTransform, &Projection)>().iter(world).filter(|(c, ..)| c.is_active).map(|(_, g, p)| match p {
        Projection::Perspective(p) => (g.translation(), (p.fov * 0.5).tan(), 0.0),
        Projection::Orthographic(o) => (g.translation(), 0.0, o.area.height() * 0.5),
        _ => (g.translation(), 0.0, 0.0),
    }).collect()
}

/// The biggest part of the height of a view that the model takes, from each camera: a ball around the box of all its
/// meshes together. A mesh without a box counts as big.
fn size(world: &World, meshes: &[Entity], lenses: &[(Vec3, f32, f32)]) -> f32 {
    if meshes.is_empty() { return f32::MAX; }
    let (mut lo, mut hi) = (Vec3A::MAX, Vec3A::MIN);
    for m in meshes {
        let (Some(b), Some(g)) = (world.get::<Aabb>(*m), world.get::<GlobalTransform>(*m)) else { return f32::MAX };
        let a = g.affine();
        let (c, h) = (a.transform_point3a(b.center), b.half_extents);
        let e = a.matrix3.x_axis.abs() * h.x + a.matrix3.y_axis.abs() * h.y + a.matrix3.z_axis.abs() * h.z;
        (lo, hi) = (lo.min(c - e), hi.max(c + e));
    }
    let (c, r) = (Vec3::from((lo + hi) * 0.5), (hi - lo).length() * 0.5);
    lenses.iter().map(|(eye, tan, half)| if *tan > 0.0 { r / ((c - *eye).length() * tan).max(1e-4) } else if *half > 0.0 { r / half } else { f32::MAX })
        .fold(0.0, f32::max)
}

/// Seconds between poses for a model that takes `f` of the height of the view (0 = every frame). A model that is
/// already small has to grow past 17% to pose every frame again, so one at the edge does not switch every frame.
fn every(f: f32, small: bool) -> f32 {
    let f = if small && f < 0.17 { f.min(0.149) } else { f };
    if f >= 0.15 { 0.0 } else if f >= 0.075 { 1.0 / 30.0 } else if f >= 0.04 { 1.0 / 20.0 } else { 1.0 / 15.0 }
}

/// Skinned meshes of each player: the player that moves the mesh's first joint (bones of dozing players included).
fn skins(world: &mut World) -> bevy::platform::collections::HashMap<Entity, Vec<Entity>> {
    let mut by: bevy::platform::collections::HashMap<Entity, Entity> = world.query::<(Entity, &AnimatedBy)>().iter(world).map(|(b, a)| (b, a.0)).collect();
    for (p, d) in world.query::<(Entity, &Dozing)>().iter(world) { for b in &d.0 { by.insert(*b, p); } }
    let mut out: bevy::platform::collections::HashMap<Entity, Vec<Entity>> = Default::default();
    for (m, s) in world.query::<(Entity, &bevy::mesh::skinning::SkinnedMesh)>().iter(world) {
        if let Some(p) = s.joints.iter().find_map(|j| by.get(j)) { out.entry(*p).or_default().push(m); }
    }
    out
}

/// `timing.offscreen` in the `run` report: animated models (most at once), how many were not posed per frame with a
/// camera because nobody saw them, and how many waited for their next pose because they were small, on average and at most.
pub fn report(world: &World) -> Option<serde_json::Value> {
    let s = world.get_resource::<Seen>().filter(|s| s.frames > 0)?;
    let avg = |n: u64| (n as f64 / s.frames as f64 * 10.0).round() / 10.0;
    Some(serde_json::json!({"models": s.players, "asleep_avg": avg(s.asleep), "asleep_max": s.most, "skipped_avg": avg(s.skipped), "skipped_max": s.skipped_most}))
}
