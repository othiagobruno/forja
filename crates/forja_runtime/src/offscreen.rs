//! Characters nobody sees stop posing their bones (like Unity's Animator "cull update transforms").
//!
//! - **Why:** each animated character writes the Transform of every bone every frame (25 to 60), and each written
//!   bone is propagated again, checked for visibility and sent to the video card as skin. A city with 50 people
//!   walking spends this on all of them, also on the ones behind the camera.
//! - **How:** before the animation step, each animation player looks at the meshes of its model: if none was seen
//!   last frame by a camera or a shadow (Bevy's `ViewVisibility`), its bones leave the animation (the `AnimatedBy`
//!   link is kept aside). The clip time keeps running, so when the model comes back into view it wakes up at the
//!   right point of the walk, one frame later (the frame it enters still shows the pose it had when it left).
//! - **When not:** no active camera (the headless `run` draws only near its photos), the editor, players without a
//!   skinned mesh (a door or a platform: what they move may be seen through something else) and `FORJA_X_ANIM_ALL=1`
//!   (A/B measure).
use crate::*;
use bevy::{animation::AnimatedBy, app::AnimationSystems};

/// Bones kept out of the animation while the model is not seen.
#[derive(Component)]
struct Dozing(Vec<Entity>);

/// Skinned meshes of each player, found once and refreshed every second (a model may change under the player).
#[derive(Resource, Default)]
pub struct Seen { meshes: bevy::platform::collections::HashMap<Entity, Vec<Entity>>, age: u32, frames: u32, asleep: u64, most: usize, players: usize }

pub fn plugin(app: &mut App) {
    if std::env::var_os("FORJA_X_ANIM_ALL").is_some() { return; }
    app.init_resource::<Seen>().add_systems(PostUpdate, doze.before(AnimationSystems));
}

fn doze(world: &mut World) {
    let edit = world.contains_resource::<EditMode>();
    let any_cam = !edit && world.query::<&Camera>().iter(world).any(|c| c.is_active);
    let players: Vec<(Entity, bool)> = world.query_filtered::<(Entity, Has<Dozing>), With<AnimationPlayer>>().iter(world).collect();
    if players.is_empty() { return; }
    let players_n = players.len();
    let mut seen = std::mem::take(&mut *world.resource_mut::<Seen>());
    seen.age += 1;
    if seen.age >= 60 { seen.age = 0; seen.meshes.clear(); }
    let mut sleep = vec![];
    let mut wake = vec![];
    let mut asleep = 0;
    if seen.meshes.is_empty() { seen.meshes = skins(world); }
    for (p, dozing) in players {
        let meshes = seen.meshes.get(&p).map_or(&[][..], Vec::as_slice);
        // Without a camera, every model moves (nothing decides what is seen).
        let visible = !any_cam || meshes.is_empty() || meshes.iter().any(|m| world.get::<ViewVisibility>(*m).is_none_or(|v| v.get()));
        if visible && dozing { wake.push(p); } else if !visible && !dozing { sleep.push(p); }
        asleep += usize::from(!visible);
    }
    // Frames without a camera (the `run` between photos) would only dilute the average.
    if any_cam { seen.frames += 1; seen.asleep += asleep as u64; seen.most = seen.most.max(asleep); }
    seen.players = seen.players.max(players_n);
    *world.resource_mut::<Seen>() = seen;
    for p in wake {
        let Some(Dozing(bones)) = world.entity_mut(p).take::<Dozing>() else { continue };
        for b in bones { if let Ok(mut e) = world.get_entity_mut(b) && !e.contains::<AnimatedBy>() { e.insert(AnimatedBy(p)); } }
    }
    if sleep.is_empty() { return; }
    let mut bones: bevy::platform::collections::HashMap<Entity, Vec<Entity>> = sleep.iter().map(|p| (*p, vec![])).collect();
    for (b, by) in world.query::<(Entity, &AnimatedBy)>().iter(world) { if let Some(v) = bones.get_mut(&by.0) { v.push(b); } }
    for (p, list) in bones {
        for b in &list { world.entity_mut(*b).remove::<AnimatedBy>(); }
        world.entity_mut(p).insert(Dozing(list));
    }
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

/// `timing.offscreen` in the `run` report: animated models (most at once), and how many were not posed per frame
/// with a camera, on average and at most.
pub fn report(world: &World) -> Option<serde_json::Value> {
    let s = world.get_resource::<Seen>().filter(|s| s.frames > 0)?;
    Some(serde_json::json!({"models": s.players, "asleep_avg": (s.asleep as f64 / s.frames as f64 * 10.0).round() / 10.0, "asleep_max": s.most}))
}
