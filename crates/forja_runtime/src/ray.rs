//! Raios para os scripts: o que esta na frente, o que esta no caminho.
use crate::*;
use bevy::ecs::system::SystemState;
use std::{cell::Cell, sync::Mutex};

type Params = (SpatialQuery<'static, 'static>, Query<'static, 'static, &'static Children>, Query<'static, 'static, (), With<Sensor>>);
#[derive(Resource)]
struct Rays(Mutex<SystemState<Params>>);
pub struct Hit { pub id: String, pub at: Vec3, pub normal: Vec3, pub distance: f32 }

thread_local! { static WORLD: Cell<Option<std::ptr::NonNull<World>>> = const { Cell::new(None) }; }

pub fn plugin(app: &mut App) {
    let s = SystemState::new(app.world_mut());
    app.insert_resource(Rays(Mutex::new(s)));
}

/// Deixa as funcoes de script lancarem raios enquanto `f` roda.
pub fn scope<T>(world: &World, f: impl FnOnce() -> T) -> T {
    struct Reset(Option<std::ptr::NonNull<World>>);
    impl Drop for Reset { fn drop(&mut self) { WORLD.set(self.0); } }
    let _r = Reset(WORLD.replace(Some(world.into())));
    f()
}

/// Primeiro collider no caminho, sem contar sensores nem `skip` e os filhos dele.
pub fn cast(from: Vec3, dir: Vec3, max: f32, skip: &str) -> Option<Hit> {
    let d = Dir3::new(dir).ok()?;
    // SAFETY: o ponteiro so existe dentro de `scope`, que segura um `&World` vivo nesta mesma thread.
    let world = unsafe { WORLD.get()?.as_ref() };
    let mut st = world.resource::<Rays>().0.lock().unwrap();
    let (space, kids, sensors) = st.get(world).ok()?;
    let own = world.resource::<Index>().0.get(skip).copied();
    let filter = SpatialQueryFilter::from_excluded_entities(own.into_iter().flat_map(|e| std::iter::once(e).chain(kids.iter_descendants(e))));
    let h = space.cast_ray_predicate(from, d, max, true, &filter, &|e| !sensors.contains(e))?;
    let id = world.get::<Obj>(h.entity).map(|o| o.def.id.clone()).unwrap_or_default();
    Some(Hit { id, at: from + *d * h.distance, normal: h.normal, distance: h.distance })
}
/// `id` e `of` ou um filho dele.
pub fn inside(id: &str, of: &str) -> bool {
    // SAFETY: igual a `cast`.
    let Some(world) = WORLD.get().map(|p| unsafe { p.as_ref() }) else { return false };
    let ix = &world.resource::<Index>().0;
    let (Some(mut e), Some(top)) = (ix.get(id).copied(), ix.get(of).copied()) else { return false };
    loop {
        if e == top { return true; }
        match world.get::<ChildOf>(e) { Some(p) => e = p.parent(), None => return false }
    }
}
