//! An object that follows a bone of the model of its parent (component `bone_attachment`): a sword in the hand, a hat
//! on the head, a camera on the eyes. Each frame, after the animation, the ik, the ragdoll and the spring bones, and
//! before the positions of the frame are worked out, the object goes where the bone is, seen from the object with the
//! model. The size of the bone does not count (a model made in centimeters would shrink what it holds); the scale of
//! the object stays its own. What is inside the object moves with it in the same frame.
use crate::*;
use bevy::world_serialization::WorldInstanceReady;

/// The bone that the object follows, once it is found.
#[derive(Component)]
pub(crate) struct OnBone {
    key: String,
    name: String,
    /// Where the object sits on the bone.
    at: Transform,
    bone: Option<Entity>,
    /// Look for the bone in this frame.
    look: bool,
    /// The model was made: a bone that is not there now is a wrong name.
    ready: bool,
}

pub fn plugin(app: &mut App) {
    app.add_systems(PostUpdate, follow.after(bevy::app::AnimationSystems).after(crate::ik::solve).after(crate::ragdoll::pose).after(crate::springs::sway)
        .before(TransformSystems::Propagate).run_if(any_with_component::<OnBone>))
        // The model of the parent arrived, or was made again: the bone is looked for again.
        .add_observer(|ev: On<WorldInstanceReady>, mut q: Query<(&ChildOf, &mut OnBone)>| {
            for (up, mut b) in &mut q { if up.parent() == ev.entity { (b.look, b.ready) = (true, true); } }
        });
}

pub fn attach(world: &mut World, e: Entity, def: &core::BoneAttachment) {
    let at = Transform { translation: Vec3::from(def.offset), rotation: spawn::rotation(def.rotation), ..default() };
    world.entity_mut(e).insert(OnBone { key: core::glb::bone_key(&def.bone), name: def.bone.clone(), at, bone: None, look: true, ready: false });
}
pub fn detach(world: &mut World, e: Entity) { world.entity_mut(e).remove::<OnBone>(); }

/// The bone with that name nearest to the model's top, without going into other objects.
fn find(model: Entity, key: &str, kids: &Query<&Children>, names: &Query<&Name>, objects: &Query<(), With<Obj>>) -> Option<Entity> {
    let mut todo: Vec<Entity> = kids.get(model).map(|k| k.iter().collect()).unwrap_or_default();
    let mut i = 0;
    while let Some(&k) = todo.get(i) {
        i += 1;
        if objects.contains(k) { continue; }
        if names.get(k).is_ok_and(|n| core::glb::bone_key(n.as_str()) == key) { return Some(k); }
        if let Ok(c) = kids.get(k) { todo.extend(c.iter()); }
    }
    None
}

/// Where the bone is, seen from the model: its place and its turn. None = it is no longer in that model.
fn seen_from(model: Entity, bone: Entity, tf: &Query<&mut Transform>, up: &Query<&ChildOf>) -> Option<(Vec3, Quat)> {
    let (mut t, mut at) = (Transform::IDENTITY, bone);
    for _ in 0..256 {
        t = *tf.get(at).ok()? * t;
        let p = up.get(at).ok()?.parent();
        if p == model { return Some((t.translation, t.rotation.normalize())); }
        at = p;
    }
    None
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)] // a system of Bevy
fn follow(mut q: Query<(Entity, &ChildOf, &Obj, &mut OnBone)>, mut tf: Query<&mut Transform>, up: Query<&ChildOf>, kids: Query<&Children>, names: Query<&Name>, objects: Query<(), With<Obj>>, mut cmd: Commands) {
    for (e, parent, o, mut b) in &mut q {
        let model = parent.parent();
        let b = b.bypass_change_detection();
        let mut place = b.bone.and_then(|bone| seen_from(model, bone, &tf, &up));
        // The model was swapped, or the object went to another parent: the bone is looked for there.
        if place.is_none() && b.bone.take().is_some() { b.look = true; }
        if b.look {
            let ready = std::mem::take(&mut b.ready);
            b.look = false;
            b.bone = find(model, &b.key, &kids, &names, &objects);
            place = b.bone.and_then(|bone| seen_from(model, bone, &tf, &up));
            if b.bone.is_none() && ready {
                let m = format!("{}: the model of the parent has no bone '{}' to follow", o.def.id, b.name);
                cmd.queue(move |w: &mut World| script::error(w, m));
            }
        }
        let Some((at, turn)) = place else { continue };
        let (at, turn) = (at + turn * b.at.translation, turn * b.at.rotation);
        if let Ok(mut t) = tf.get_mut(e) && (t.translation != at || t.rotation != turn) { (t.translation, t.rotation) = (at, turn); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obj(id: &str) -> Obj { Obj { def: serde_json::from_value::<core::GameObject>(serde_json::json!({"id": id})).unwrap().into() } }

    /// A model made in centimeters: the top of the file at 0.01, an arm and a hand.
    fn scene(app: &mut App) -> (Entity, Entity, Entity) {
        let w = app.world_mut();
        let model = w.spawn((Transform::from_xyz(3.0, 0.0, 1.0).with_scale(Vec3::splat(2.0)), obj("x"))).id();
        let top = w.spawn((Name::new("Armature"), Transform::from_scale(Vec3::splat(0.01)), ChildOf(model))).id();
        let arm = w.spawn((Name::new("mixamorig:RightArm"), Transform::from_xyz(0.0, 140.0, 0.0).with_rotation(Quat::from_rotation_z(0.5)), ChildOf(top))).id();
        let hand = w.spawn((Name::new("mixamorig:RightHand"), Transform::from_xyz(0.0, 30.0, 0.0).with_rotation(Quat::from_rotation_x(0.3)), ChildOf(arm))).id();
        (model, arm, hand)
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_systems(Update, follow);
        app
    }

    /// Where the object should be, worked out with the whole positions of the frame.
    fn expected(app: &mut App, model: Entity, hand: Entity, def: &core::BoneAttachment) -> (Vec3, Quat) {
        let w = app.world_mut();
        let world = |w: &mut World, e: Entity| { let mut t = *w.get::<Transform>(e).unwrap(); let mut at = e; while let Some(p) = w.get::<ChildOf>(at) { at = p.parent(); t = *w.get::<Transform>(at).unwrap() * t; } t };
        let (m, h) = (world(w, model), world(w, hand));
        // The bone seen from the model, without its size, then the place on the bone.
        let rel = Transform::from_matrix(m.to_matrix().inverse() * h.to_matrix());
        let turn = rel.rotation * spawn::rotation(def.rotation);
        (rel.translation + rel.rotation * Vec3::from(def.offset), turn)
    }

    #[test]
    fn it_follows_the_bone_without_its_size() {
        let mut app = app();
        let (model, arm, hand) = scene(&mut app);
        let def = core::BoneAttachment { bone: "RightHand".into(), offset: [0.0, 0.1, 0.05], rotation: [0.0, 90.0, 0.0] };
        let sword = app.world_mut().spawn((Transform::from_scale(Vec3::splat(1.5)), obj("x"), ChildOf(model))).id();
        attach(app.world_mut(), sword, &def);
        for step in 0..3 {
            app.update();
            let (at, turn) = expected(&mut app, model, hand, &def);
            let t = *app.world().get::<Transform>(sword).unwrap();
            assert!(t.translation.distance(at) < 1e-5 && t.rotation.dot(turn).abs() > 1.0 - 1e-6, "step {step}: {t:?}, wanted {at} {turn}");
            assert_eq!(t.scale, Vec3::splat(1.5), "the scale stays the object's own");
            // The hand is about 1.7 m up (140 + 30 cm, turned): the size of the file does not shrink it.
            assert!((1.4..1.8).contains(&t.translation.y), "{}", t.translation);
            // The arm moves: the sword goes with it in the same frame.
            app.world_mut().get_mut::<Transform>(arm).unwrap().rotate_z(0.4);
        }
    }

    #[test]
    fn a_new_model_is_followed_and_a_wrong_name_moves_nothing() {
        let mut app = app();
        let (model, _, hand) = scene(&mut app);
        let def = core::BoneAttachment { bone: "RightHand".into(), ..default() };
        let hat = app.world_mut().spawn((Transform::from_xyz(5.0, 5.0, 5.0), obj("x"), ChildOf(model))).id();
        attach(app.world_mut(), hat, &def);
        app.update();
        let first = *app.world().get::<Transform>(hat).unwrap();
        // The model is made again (set_model): the old bones go, new ones come with the same names.
        app.world_mut().entity_mut(hand).despawn();
        let top = app.world_mut().spawn((Name::new("Armature"), Transform::default(), ChildOf(model))).id();
        let new = app.world_mut().spawn((Name::new("RightHand"), Transform::from_xyz(0.0, 0.5, 0.0), ChildOf(top))).id();
        app.update();
        assert_eq!(app.world().get::<OnBone>(hat).unwrap().bone, Some(new));
        assert!(app.world().get::<Transform>(hat).unwrap().translation.distance(Vec3::new(0.0, 0.5, 0.0)) < 1e-5);
        assert!(first.translation.distance(Vec3::new(0.0, 0.5, 0.0)) > 0.5);
        // A name that is not in the model: the object stays where it is.
        let lost = app.world_mut().spawn((Transform::from_xyz(5.0, 5.0, 5.0), obj("x"), ChildOf(model))).id();
        attach(app.world_mut(), lost, &core::BoneAttachment { bone: "Tail".into(), ..default() });
        app.update();
        assert_eq!(app.world().get::<Transform>(lost).unwrap().translation, Vec3::splat(5.0));
        // Other objects inside the model are not part of it: their bones are not followed.
        let other = app.world_mut().spawn((obj("x"), Transform::default(), ChildOf(model))).id();
        app.world_mut().spawn((Name::new("Tail"), Transform::from_xyz(0.0, 9.0, 0.0), ChildOf(other)));
        app.world_mut().get_mut::<OnBone>(lost).unwrap().look = true;
        app.update();
        assert_eq!(app.world().get::<Transform>(lost).unwrap().translation, Vec3::splat(5.0));
    }
}
