//! Ragdoll (U7): a character's skeleton becomes bodies and joints when the script turns it on, falls with the pose
//! and speed it had, and gets up with a blend back to the animation.
//!
//! Parts (found by bone name, `core::glb::bone_key`, so "mixamorig:LeftArm" and "LeftArm" are the same): pelvis,
//! chest, head, upper arms, forearms, thighs and shins. Each is a capsule from its bone to the next one, joined to
//! its parent part by a ball joint with a person's limits (times `looseness`). Bones in between (neck, shoulders,
//! extra spine bones) keep their animated pose.
//!
//! Costs nothing until it's on, except a position per part per frame to know the speed at the switch. While on,
//! each part is one Avian body: 10 ragdolls are 110 bodies.
use crate::*;
use avian3d::prelude::*;

/// Part: name, bone names, names of the bone where it ends, parent part, swing and twist limits (degrees).
struct Def { name: &'static str, bones: &'static [&'static str], ends: &'static [&'static str], parent: Option<usize>, swing: f32, twist: f32 }
const DEFS: [Def; 11] = [
    Def { name: "pelvis", bones: &["hips", "pelvis"], ends: &["spine", "spine1", "spine01"], parent: None, swing: 0.0, twist: 0.0 },
    Def { name: "chest", bones: &["spine2", "chest", "upperchest", "spine1", "spine"], ends: &["neck", "head"], parent: Some(0), swing: 30.0, twist: 30.0 },
    Def { name: "head", bones: &["head"], ends: &["headtopend", "headend", "headtop"], parent: Some(1), swing: 45.0, twist: 60.0 },
    Def { name: "upper_arm_left", bones: &["leftarm", "leftupperarm", "upperarml"], ends: &["leftforearm", "leftlowerarm", "lowerarml"], parent: Some(1), swing: 85.0, twist: 60.0 },
    Def { name: "forearm_left", bones: &["leftforearm", "leftlowerarm", "lowerarml"], ends: &["lefthand", "handl"], parent: Some(3), swing: 75.0, twist: 20.0 },
    Def { name: "upper_arm_right", bones: &["rightarm", "rightupperarm", "upperarmr"], ends: &["rightforearm", "rightlowerarm", "lowerarmr"], parent: Some(1), swing: 85.0, twist: 60.0 },
    Def { name: "forearm_right", bones: &["rightforearm", "rightlowerarm", "lowerarmr"], ends: &["righthand", "handr"], parent: Some(5), swing: 75.0, twist: 20.0 },
    Def { name: "thigh_left", bones: &["leftupleg", "leftupperleg", "leftthigh", "thighl"], ends: &["leftleg", "leftlowerleg", "leftcalf", "calfl"], parent: Some(0), swing: 70.0, twist: 30.0 },
    Def { name: "shin_left", bones: &["leftleg", "leftlowerleg", "leftcalf", "calfl"], ends: &["leftfoot", "footl"], parent: Some(7), swing: 75.0, twist: 10.0 },
    Def { name: "thigh_right", bones: &["rightupleg", "rightupperleg", "rightthigh", "thighr"], ends: &["rightleg", "rightlowerleg", "rightcalf", "calfr"], parent: Some(0), swing: 70.0, twist: 30.0 },
    Def { name: "shin_right", bones: &["rightleg", "rightlowerleg", "rightcalf", "calfr"], ends: &["rightfoot", "footr"], parent: Some(9), swing: 75.0, twist: 10.0 },
];
/// Part names, in order (the script and the report use them).
pub fn names() -> impl Iterator<Item = &'static str> { DEFS.iter().map(|d| d.name) }

/// Bones of one part, found in the model.
#[derive(Clone)]
struct Part { def: usize, bone: Entity, end: Option<Entity>,
    /// Bones from the parent part's bone (or from the object, for the pelvis) down to this one, both left out.
    chain: Vec<Entity> }

#[derive(Component)]
pub struct Ragdoll {
    pub def: core::physics::Ragdoll,
    /// Physics now drives the bones.
    pub on: bool,
    parts: Option<Vec<Part>>,
    /// Body of each part while on.
    bodies: Vec<Entity>,
    joints: Vec<Entity>,
    /// Where each part's bone was last frame (speed at the switch).
    last: Vec<Vec3>,
    /// From the object to the pelvis at the switch: the object follows the pelvis with it.
    offset: Vec3,
    /// Bone poses just before the fall: where getting up goes when the animation doesn't move a bone.
    before: Vec<(Entity, Transform)>,
    /// Getting up: per bone the fallen pose, the pose to reach and what was written last frame; seconds since.
    blend: Option<(Vec<Rise>, f32)>,
    /// Switch asked by the script, done in the next frame.
    want: Option<bool>,
    hits: Vec<(String, Vec3)>,
}

#[derive(Clone)]
struct Rise { bone: Entity, from: Transform, to: Transform, wrote: Option<Transform> }

pub fn plugin(app: &mut App) {
    use bevy::{app::AnimationSystems, transform::TransformSystems};
    app.add_systems(PostUpdate, (switch, pose).chain().after(AnimationSystems).before(TransformSystems::Propagate).run_if(any_with_component::<Ragdoll>))
        .add_systems(PostUpdate, remember.after(TransformSystems::Propagate).run_if(any_with_component::<Ragdoll>));
}

pub fn attach(world: &mut World, e: Entity, def: &core::physics::Ragdoll) {
    world.entity_mut(e).insert(Ragdoll { def: def.clone(), on: false, parts: None, bodies: vec![], joints: vec![], last: vec![], offset: Vec3::ZERO, before: vec![], blend: None, want: def.active.then_some(true), hits: vec![] });
}

/// Script: physics on (falls) or off (gets up).
pub fn set(world: &mut World, id: &str, on: bool) -> Result<(), String> {
    let mut r = find(world, id)?;
    r.want = Some(on);
    Ok(())
}
/// Script: pushes one part (part name or bone name) with an impulse in N·s. Turns the ragdoll on if it was off.
pub fn hit(world: &mut World, id: &str, part: &str, j: Vec3) -> Result<(), String> {
    let mut r = find(world, id)?;
    let key = core::glb::bone_key(part);
    if !DEFS.iter().any(|d| d.name.replace('_', "") == key || d.bones.contains(&key.as_str())) {
        return Err(format!("'{id}': the ragdoll has no part '{part}'; use {}", names().collect::<Vec<_>>().join(", ")));
    }
    if !r.on { r.want = Some(true); }
    r.hits.push((key, j));
    Ok(())
}
pub fn is_on(world: &World, id: &str) -> bool {
    world.resource::<Index>().0.get(id).and_then(|e| world.get::<Ragdoll>(*e)).is_some_and(|r| r.on || r.want == Some(true))
}
fn find<'w>(world: &'w mut World, id: &str) -> Result<Mut<'w, Ragdoll>, String> {
    let e = world.resource::<Index>().0.get(id).copied().ok_or_else(|| format!("'{id}' isn't in the scene"))?;
    world.get_mut::<Ragdoll>(e).ok_or_else(|| format!("'{id}' has no ragdoll component"))
}

/// Finds the parts in the model under `e`. None while the model hasn't loaded, or when it has no pelvis.
fn rig(world: &World, e: Entity) -> Option<Vec<Part>> {
    let mut named: Vec<(String, Entity)> = vec![];
    let mut todo: Vec<Entity> = world.get::<Children>(e).map(|c| c.to_vec()).unwrap_or_default();
    while let Some(k) = todo.pop() {
        if world.get::<Obj>(k).is_some() { continue; }
        if let Some(n) = world.get::<Name>(k) { named.push((core::glb::bone_key(n.as_str()), k)); }
        if let Some(c) = world.get::<Children>(k) { todo.extend(c.iter()); }
    }
    let under = |top: Entity, mut k: Entity| -> Option<Vec<Entity>> {
        // Bones between `top` and `k`, top-down, or None when `k` isn't below `top`.
        let mut path = vec![];
        loop {
            let p = world.get::<ChildOf>(k)?.parent();
            if p == top { path.reverse(); return Some(path); }
            path.push(p);
            k = p;
        }
    };
    let mut parts: Vec<Part> = vec![];
    for (i, d) in DEFS.iter().enumerate() {
        let top = match d.parent { Some(p) => parts.iter().find(|x| x.def == p)?.bone, None => e };
        let pick = |keys: &[&str], from: Entity| keys.iter().find_map(|k| named.iter().find(|(n, b)| n == k && *b != from && under(from, *b).is_some()).map(|x| x.1));
        let Some(bone) = pick(d.bones, top) else { if d.parent.is_none() { return None } else { continue } };
        // Chest can't be the bone where the pelvis ends if a higher one exists (Hips > Spine > Chest).
        let end = pick(d.ends, bone);
        parts.push(Part { def: i, bone, end, chain: under(top, bone)? });
    }
    Some(parts)
}

fn global(world: &World, e: Entity) -> GlobalTransform { world.get::<GlobalTransform>(e).copied().unwrap_or_default() }

/// Keeps last frame's bone positions (speed at the switch).
fn remember(world: &mut World) {
    let mut q = world.query::<(Entity, &Ragdoll)>();
    let todo: Vec<Entity> = q.iter(world).filter(|(_, r)| !r.on).map(|x| x.0).collect();
    for e in todo {
        if world.get::<Ragdoll>(e).is_some_and(|r| r.parts.is_none()) && let Some(p) = rig(world, e) { world.get_mut::<Ragdoll>(e).unwrap().parts = Some(p); }
        let Some(parts) = world.get::<Ragdoll>(e).and_then(|r| r.parts.clone()) else { continue };
        let at: Vec<Vec3> = parts.iter().map(|p| global(world, p.bone).translation()).collect();
        world.get_mut::<Ragdoll>(e).unwrap().last = at;
    }
}

/// Os ossos que o ragdoll guardou sumiram (set_model trocou o modelo, ou o modelo saiu): esquece as partes e, se estava
/// caido, desliga as pecas e devolve o corpo do objeto. Caido, cai de novo assim que o modelo novo carregar os ossos.
fn stale(world: &mut World) {
    let gone = |w: &World, x: Entity| w.get::<Transform>(x).is_none();
    let mut q = world.query::<(Entity, &Ragdoll)>();
    let todo: Vec<Entity> = q.iter(world).filter(|(_, r)| r.parts.as_ref().is_some_and(|ps| ps.iter().any(|p| gone(world, p.bone) || p.end.is_some_and(|x| gone(world, x)) || p.chain.iter().any(|c| gone(world, *c))))).map(|x| x.0).collect();
    for e in todo {
        let (on, bodies, joints) = { let r = world.get::<Ragdoll>(e).unwrap(); (r.on, r.bodies.clone(), r.joints.clone()) };
        for x in joints.into_iter().chain(bodies) { if let Ok(w) = world.get_entity_mut(x) { w.despawn(); } }
        if on { world.entity_mut(e).remove::<(ColliderDisabled, RigidBodyDisabled)>(); }
        let mut r = world.get_mut::<Ragdoll>(e).unwrap();
        (r.on, r.parts, r.bodies, r.joints, r.last, r.before, r.blend) = (false, None, vec![], vec![], vec![], vec![], None);
        if on && r.want.is_none() { r.want = Some(true); }
    }
}

fn switch(world: &mut World) {
    stale(world);
    let mut q = world.query::<(Entity, &Ragdoll)>();
    let todo: Vec<(Entity, bool)> = q.iter(world).filter_map(|(e, r)| r.want.map(|w| (e, w))).collect();
    for (e, want) in todo {
        if world.get::<Ragdoll>(e).is_some_and(|r| r.parts.is_none()) && let Some(p) = rig(world, e) { world.get_mut::<Ragdoll>(e).unwrap().parts = Some(p); }
        if world.get::<Ragdoll>(e).is_some_and(|r| r.parts.is_none()) { continue; }
        world.get_mut::<Ragdoll>(e).unwrap().want = None;
        let on = world.get::<Ragdoll>(e).unwrap().on;
        if want && !on { fall(world, e); } else if !want && on { rise(world, e); }
    }
    // Pushes asked by the script.
    let mut q = world.query::<(Entity, &Ragdoll)>();
    type Asked = (Entity, Vec<Entity>, Vec<(String, Vec3)>);
    let hits: Vec<Asked> = q.iter(world).filter(|(_, r)| r.on && !r.hits.is_empty()).map(|(e, r)| (e, r.bodies.clone(), r.hits.clone())).collect();
    for (e, bodies, list) in hits {
        let parts = world.get::<Ragdoll>(e).unwrap().parts.clone().unwrap_or_default();
        for (key, j) in list {
            let Some(k) = parts.iter().position(|p| { let d = &DEFS[p.def]; d.name.replace('_', "") == key || d.bones.contains(&key.as_str()) }) else { continue };
            let Some(&b) = bodies.get(k) else { continue };
            let inv = world.get::<ComputedMass>(b).map_or(1.0, |m| m.inverse());
            if let Some(mut v) = world.get_mut::<LinearVelocity>(b) { v.0 += j * inv; }
        }
        world.get_mut::<Ragdoll>(e).unwrap().hits.clear();
    }
}

/// Animation off, bodies and joints on, with the pose and the speed of the last frame.
fn fall(world: &mut World, e: Entity) {
    let (def, parts, last) = { let r = world.get::<Ragdoll>(e).unwrap(); (r.def.clone(), r.parts.clone().unwrap(), r.last.clone()) };
    let dt = world.resource::<Time>().delta_secs().max(1e-3);
    let g: Vec<GlobalTransform> = parts.iter().map(|p| global(world, p.bone)).collect();
    // Size of the person: pelvis to head, or to the chest's end.
    let reach = parts.iter().filter(|p| DEFS[p.def].name == "head" || DEFS[p.def].name == "chest").map(|p| global(world, p.bone).translation().distance(g[0].translation())).fold(0.0f32, f32::max).max(0.3);
    let mut shapes = vec![];
    for (k, p) in parts.iter().enumerate() {
        let d = &DEFS[p.def];
        let at = g[k].translation();
        let rot = g[k].rotation();
        let end = p.end.map(|x| global(world, x).translation());
        // Without an end bone (a head with no tip), the part keeps going the way its parent went.
        let to = end.unwrap_or_else(|| at + (at - d.parent.and_then(|q| parts.iter().position(|x| x.def == q)).map_or(at - Vec3::Y * 0.2, |q| g[q].translation())).normalize_or(Vec3::Y) * reach * 0.35);
        let local = rot.inverse() * (to - at);
        let len = local.length().max(0.02);
        let r = match d.name { "pelvis" | "chest" => reach * 0.3, "head" => reach * 0.2, _ => (len * def.thickness.clamp(0.1, 0.5)).clamp(0.02, reach * 0.2) };
        shapes.push((local, len, r));
    }
    let weights: Vec<f32> = shapes.iter().map(|(_, len, r)| r * r * (len + r)).collect();
    let total: f32 = weights.iter().sum::<f32>().max(1e-6);
    let mut bodies = vec![];
    for (k, p) in parts.iter().enumerate() {
        let (local, len, r) = shapes[k];
        let dir = local.normalize_or(Vec3::Y);
        let shape = if DEFS[p.def].name == "head" { Collider::sphere(r) } else { Collider::capsule(r, (len - 2.0 * r).max(0.01)) };
        let collider = Collider::compound(vec![(dir * len * 0.5, Quat::from_rotation_arc(Vec3::Y, dir), shape)]);
        let speed = last.get(k).map_or(Vec3::ZERO, |l| (g[k].translation() - *l) / dt);
        let speed = if speed.length() > 30.0 { Vec3::ZERO } else { speed };
        let b = world.spawn((Name::new(format!("ragdoll {}", DEFS[p.def].name)), RigidBody::Dynamic, collider, Mass(def.mass.max(1.0) * weights[k] / total),
            Transform::from_translation(g[k].translation()).with_rotation(g[k].rotation()), LinearVelocity(speed), AngularDamping(0.8), LinearDamping(0.05))).id();
        bodies.push(b);
    }
    let mut joints = vec![];
    for (k, p) in parts.iter().enumerate() {
        let d = &DEFS[p.def];
        let Some(q) = d.parent.and_then(|q| parts.iter().position(|x| x.def == q)) else { continue };
        let (pr, cr) = (g[q].rotation(), g[k].rotation());
        let anchor = pr.inverse() * (g[k].translation() - g[q].translation());
        let twist = shapes[k].0.normalize_or(Vec3::Y);
        let loose = def.looseness.clamp(0.1, 3.0);
        let (s, t) = ((d.swing * loose).min(170.0).to_radians(), (d.twist * loose).min(170.0).to_radians());
        let j = SphericalJoint::new(bodies[q], bodies[k]).with_local_anchor1(anchor).with_local_anchor2(Vec3::ZERO)
            .with_local_basis1(pr.inverse() * cr).with_local_basis2(Quat::IDENTITY).with_twist_axis(twist).with_swing_limits(-s, s).with_twist_limits(-t, t);
        joints.push(world.spawn((Name::new("ragdoll joint"), j, JointCollisionDisabled)).id());
    }
    // The character's own collider and body stop while the parts fall.
    if world.get::<Collider>(e).is_some() { world.entity_mut(e).insert(ColliderDisabled); }
    if world.get::<RigidBody>(e).is_some() { world.entity_mut(e).insert(RigidBodyDisabled); }
    play(world, e, false);
    let offset = g[0].translation() - global(world, e).translation();
    let before: Vec<(Entity, Transform)> = parts.iter().filter_map(|p| world.get::<Transform>(p.bone).map(|t| (p.bone, *t))).collect();
    let mut r = world.get_mut::<Ragdoll>(e).unwrap();
    (r.on, r.bodies, r.joints, r.offset, r.before, r.blend) = (true, bodies, joints, offset, before, None);
}

/// Bodies off, the character stands where the pelvis fell, animation back with a blend from the fallen pose.
fn rise(world: &mut World, e: Entity) {
    let (bodies, joints, secs, before) = { let r = world.get::<Ragdoll>(e).unwrap(); (r.bodies.clone(), r.joints.clone(), r.def.blend, r.before.clone()) };
    let pelvis = bodies.first().and_then(|b| world.get::<Transform>(*b)).map(|t| t.translation);
    // Ground under the pelvis, not counting the parts nor the character itself.
    let ground = pelvis.and_then(|p| {
        let mut skip = bodies.clone();
        skip.push(e);
        let mut st = bevy::ecs::system::SystemState::<SpatialQuery>::new(world);
        let q = st.get(world).ok()?;
        q.cast_ray(p + Vec3::Y * 0.5, Dir3::NEG_Y, 6.0, true, &SpatialQueryFilter::from_excluded_entities(skip)).map(|h| p.y + 0.5 - h.distance)
    });
    for j in joints { if let Ok(w) = world.get_entity_mut(j) { w.despawn(); } }
    for b in bodies { if let Ok(w) = world.get_entity_mut(b) { w.despawn(); } }
    // Bones start from the fallen pose and go to the pose before the fall, or to the animation where it moves them.
    let mut rises = vec![];
    for (b, to) in before {
        let Some(mut t) = world.get_mut::<Transform>(b) else { continue };
        rises.push(Rise { bone: b, from: *t, to, wrote: None });
        *t = to;
    }
    world.entity_mut(e).remove::<(ColliderDisabled, RigidBodyDisabled)>();
    // Stands on the ground under the pelvis.
    if let Some(p) = pelvis {
        if let Some(mut t) = world.get_mut::<Transform>(e) { t.translation = Vec3::new(p.x, ground.unwrap_or(t.translation.y), p.z); }
        if let Some(mut v) = world.get_mut::<LinearVelocity>(e) { v.0 = Vec3::ZERO; }
    }
    play(world, e, true);
    if secs > 0.0 {
        for x in &mut rises { if let Some(mut t) = world.get_mut::<Transform>(x.bone) { *t = x.from; x.wrote = Some(x.from); } }
    }
    let mut r = world.get_mut::<Ragdoll>(e).unwrap();
    (r.on, r.bodies, r.joints, r.blend) = (false, vec![], vec![], (secs > 0.0).then_some((rises, 0.0)));
}

/// Pauses or resumes the animation players inside the object.
fn play(world: &mut World, e: Entity, on: bool) {
    let mut todo = vec![e];
    while let Some(k) = todo.pop() {
        if k != e && world.get::<Obj>(k).is_some() { continue; }
        if let Some(mut p) = world.get_mut::<AnimationPlayer>(k) { if on { p.resume_all(); } else { p.pause_all(); } }
        if let Some(c) = world.get::<Children>(k) { todo.extend(c.iter()); }
    }
}

/// Bones follow the bodies (on), or blend from the fallen pose to the animation (getting up).
pub(crate) fn pose(world: &mut World) {
    let dt = world.resource::<Time>().delta_secs();
    let mut q = world.query::<(Entity, &Ragdoll)>();
    let todo: Vec<Entity> = q.iter(world).filter(|(_, r)| r.on || r.blend.is_some()).map(|x| x.0).collect();
    for e in todo {
        let r = world.get::<Ragdoll>(e).unwrap();
        if !r.on {
            let (mut rises, t) = r.blend.clone().unwrap();
            let secs = r.def.blend.max(1e-3);
            let k = ((t + dt) / secs).clamp(0.0, 1.0);
            let k = k * k * (3.0 - 2.0 * k);
            for x in &mut rises {
                let Some(mut tf) = world.get_mut::<Transform>(x.bone) else { continue };
                // Changed since we wrote it: the animation moved this bone, and that's the pose to reach. Otherwise the one
                // before the fall.
                if x.wrote.is_none_or(|w| w != *tf) { x.to = *tf; }
                let out = Transform { translation: x.from.translation.lerp(x.to.translation, k), rotation: x.from.rotation.slerp(x.to.rotation, k), scale: x.to.scale };
                *tf = out;
                x.wrote = Some(out);
            }
            let mut r = world.get_mut::<Ragdoll>(e).unwrap();
            r.blend = if t + dt >= secs { None } else { Some((rises, t + dt)) };
            continue;
        }
        let Some(parts) = r.parts.clone() else { continue };
        let (bodies, offset) = (r.bodies.clone(), r.offset);
        let body: Vec<Option<Transform>> = bodies.iter().map(|b| world.get::<Transform>(*b).copied()).collect();
        let Some(pelvis) = body[0] else { continue };
        // The object goes with the pelvis (camera and script follow it).
        let root = {
            let parent = world.get::<ChildOf>(e).map(|p| global(world, p.parent()).affine()).unwrap_or_default();
            let Some(mut t) = world.get_mut::<Transform>(e) else { continue };
            t.translation = parent.inverse().transform_point3(pelvis.translation - offset);
            parent * t.compute_affine()
        };
        // World pose of each part's bone, top-down (parents come first in DEFS).
        let mut placed: Vec<Option<bevy::math::Affine3A>> = vec![None; parts.len()];
        for (k, p) in parts.iter().enumerate() {
            let d = &DEFS[p.def];
            let top = match d.parent.and_then(|q| parts.iter().position(|x| x.def == q)) { Some(q) => match placed[q] { Some(a) => a, None => continue }, None => root };
            let mut above = top;
            for c in &p.chain { if let Some(t) = world.get::<Transform>(*c) { above *= t.compute_affine(); } }
            let Some(b) = body[k] else { continue };
            let (_, up_rot, _) = above.to_scale_rotation_translation();
            let Some(mut tf) = world.get::<Transform>(p.bone).copied() else { continue };
            tf.rotation = up_rot.inverse() * b.rotation;
            if d.parent.is_none() { tf.translation = above.inverse().transform_point3(b.translation); }
            placed[k] = Some(above * tf.compute_affine());
            if let Some(mut t) = world.get_mut::<Transform>(p.bone) { *t = tf; }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_has_a_parent_that_comes_before() {
        for (i, d) in DEFS.iter().enumerate() { if let Some(p) = d.parent { assert!(p < i, "{}", d.name); } }
        assert_eq!(names().count(), 11);
    }
}
