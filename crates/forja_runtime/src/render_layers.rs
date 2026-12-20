//! Object render options (ports from other engines): `cast_shadows: false` and `render_layer` on the object, and the `render_layers`
//! masks of the camera and the reflection probe. Uses Bevy's RenderLayers: a camera only draws meshes that share a
//! layer with it, and a light only shadows meshes that share a layer with it.
//!
//! - **Zero cost without use:** nothing is inserted and no system runs until an object turns its shadow off or a
//!   layer is used (object, camera or probe).
//! - **Unity's "Everything":** once a layer is in use, every camera and light without its own mask gets all 32 layers,
//!   so the editor camera, the extra camera views and the lights keep seeing and lighting everything.
//! - **Model parts:** the options go to the object's mesh and to the meshes of its model (again when the model
//!   finishes loading); child objects keep their own.
use crate::*;
use bevy::{camera::visibility::{RenderLayers, VisibilitySystems}, light::NotShadowCaster, world_serialization::WorldInstanceReady};

/// Highest layer (32 layers, as in Unity).
pub const MAX: u8 = 31;

/// The object's render options while they are not the default.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Look { pub cast: bool, pub layer: u8 }
const PLAIN: Look = Look { cast: true, layer: 0 };

/// This mesh is without shadow because of `cast_shadows: false`; true = it was this module that put NotShadowCaster.
#[derive(Component)]
pub struct NoCast(pub(crate) bool);
/// This mesh got its RenderLayers from the object's `render_layer`.
#[derive(Component)]
struct Layered;

/// Some layer is in use: cameras and lights without a mask get all layers.
#[derive(Resource, Default)]
pub struct InUse;

/// All 32 layers.
pub fn all() -> RenderLayers { RenderLayers::from_layers(&(0..=MAX as usize).collect::<Vec<_>>()) }
/// The layers of a list (above 31 counts as 31).
pub fn mask(list: &[u8]) -> RenderLayers { RenderLayers::from_layers(&list.iter().map(|l| (*l).min(MAX) as usize).collect::<Vec<_>>()) }

pub fn plugin(app: &mut App) {
    app.add_observer(|ev: On<WorldInstanceReady>, q: Query<(), With<Look>>, mut cmd: Commands| {
        let e = ev.entity;
        if q.contains(e) { cmd.queue(move |w: &mut World| refresh(w, e)); }
    })
    .add_systems(PostUpdate, fill.run_if(resource_exists::<InUse>).before(VisibilitySystems::CheckVisibility));
}

/// Applies the object's options (spawn and live changes). Default options on an object that never had others: nothing.
pub fn apply(world: &mut World, e: Entity, cast: bool, layer: u8) {
    let look = Look { cast, layer: layer.min(MAX) };
    if look == PLAIN && world.get::<Look>(e).is_none() { return; }
    if look.layer != 0 { world.init_resource::<InUse>(); }
    world.entity_mut(e).insert(look);
    refresh(world, e);
    if look == PLAIN { world.entity_mut(e).remove::<Look>(); }
}

/// The camera's (or probe photo's) mask: empty = all layers once some layer is in use.
pub fn view(world: &mut World, e: Entity, list: &[u8]) {
    if list.is_empty() {
        if world.contains_resource::<InUse>() { world.entity_mut(e).insert(all()); }
        return;
    }
    world.init_resource::<InUse>();
    world.entity_mut(e).insert(mask(list));
}

/// The object's mesh and its model's meshes (not other scene objects, like wheels).
fn meshes(world: &World, e: Entity) -> Vec<Entity> {
    let mut out = vec![];
    if world.get::<Mesh3d>(e).is_some() { out.push(e); }
    let mut todo: Vec<Entity> = world.get::<Children>(e).map(|c| c.iter().collect()).unwrap_or_default();
    while let Some(x) = todo.pop() {
        if world.get::<Obj>(x).is_some() { continue; }
        if let Some(c) = world.get::<Children>(x) { todo.extend(c.iter()); }
        if world.get::<Mesh3d>(x).is_some() { out.push(x); }
    }
    out
}

pub(crate) fn refresh(world: &mut World, e: Entity) {
    let look = world.get::<Look>(e).copied().unwrap_or(PLAIN);
    for x in meshes(world, e) {
        let mut w = world.entity_mut(x);
        if !look.cast {
            if !w.contains::<NoCast>() { let added = !w.contains::<NotShadowCaster>(); w.insert((NotShadowCaster, NoCast(added))); }
        } else if let Some(NoCast(added)) = w.take::<NoCast>() && added && !w.contains::<crate::wgsl::NoShadow>() {
            w.remove::<NotShadowCaster>();
        }
        if look.layer != 0 { w.insert((RenderLayers::layer(look.layer as usize), Layered)); }
        else if w.take::<Layered>().is_some() { w.remove::<RenderLayers>(); }
    }
}

/// Cameras and lights without a mask see and light every layer (only runs once some layer is in use).
#[allow(clippy::type_complexity)]
fn fill(mut cmd: Commands, q: Query<Entity, (Or<(With<Camera>, With<PointLight>, With<SpotLight>, With<DirectionalLight>)>, Without<RenderLayers>)>) {
    for e in &q { cmd.entity(e).try_insert(all()); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    fn obj(w: &mut World, id: &str) -> Entity {
        let def: core::GameObject = serde_json::from_value(serde_json::json!({"id": id})).unwrap();
        w.spawn((Obj { def: def.into() }, Mesh3d::default())).id()
    }

    /// cast_shadows: false puts NotShadowCaster on the mesh and the model part, not on a child object; back to true,
    /// it leaves. A sprite that was already without shadow stays without.
    #[test]
    fn sem_sombra_na_malha_e_nas_partes() {
        let mut w = World::new();
        let e = obj(&mut w, "letreiro");
        let part = w.spawn((Mesh3d::default(), ChildOf(e))).id();
        let other = obj(&mut w, "roda");
        w.entity_mut(other).insert(ChildOf(e));
        apply(&mut w, e, false, 0);
        assert!(w.get::<NotShadowCaster>(e).is_some() && w.get::<NotShadowCaster>(part).is_some());
        assert!(w.get::<NotShadowCaster>(other).is_none(), "child object keeps its own");
        assert!(!w.contains_resource::<InUse>(), "no layer: the fill system stays off");
        apply(&mut w, e, true, 0);
        assert!(w.get::<NotShadowCaster>(e).is_none() && w.get::<NotShadowCaster>(part).is_none() && w.get::<Look>(e).is_none());
        let sprite = obj(&mut w, "placa");
        w.entity_mut(sprite).insert(NotShadowCaster);
        apply(&mut w, sprite, false, 0);
        apply(&mut w, sprite, true, 0);
        assert!(w.get::<NotShadowCaster>(sprite).is_some(), "it was already without shadow");
    }

    /// render_layer goes to the meshes; cameras and lights without a mask get all layers; a mask is a mask.
    #[test]
    fn camadas_e_mascaras() {
        let mut w = World::new();
        let plain = obj(&mut w, "chao");
        apply(&mut w, plain, true, 0);
        assert!(w.get::<RenderLayers>(plain).is_none() && w.get::<Look>(plain).is_none(), "default: nothing");
        let e = obj(&mut w, "softbox");
        apply(&mut w, e, true, 3);
        assert_eq!(w.get::<RenderLayers>(e), Some(&RenderLayers::layer(3)));
        assert!(w.contains_resource::<InUse>());
        let cam = w.spawn(Camera::default()).id();
        let lamp = w.spawn(PointLight::default()).id();
        let masked = w.spawn(Camera::default()).id();
        view(&mut w, masked, &[0, 2]);
        w.run_system_once(fill).unwrap();
        assert_eq!(w.get::<RenderLayers>(cam), Some(&all()));
        assert_eq!(w.get::<RenderLayers>(lamp), Some(&all()));
        assert_eq!(w.get::<RenderLayers>(masked), Some(&RenderLayers::from_layers(&[0, 2])));
        assert!(!w.get::<RenderLayers>(masked).unwrap().intersects(w.get::<RenderLayers>(e).unwrap()), "the camera does not draw layer 3");
        apply(&mut w, e, true, 0);
        assert!(w.get::<RenderLayers>(e).is_none(), "back to layer 0");
    }
}
