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
pub fn cast(from: Vec3, dir: Vec3, max: f32, skip: &str) -> Option<Hit> { cast_in(from, dir, max, skip, None) }
/// O mesmo, so com os colliders destas camadas (`collider.layer`; sem camada = "default").
pub fn cast_in(from: Vec3, dir: Vec3, max: f32, skip: &str, layers: Option<&[String]>) -> Option<Hit> {
    let d = Dir3::new(dir).ok()?;
    // SAFETY: o ponteiro so existe dentro de `scope`, que segura um `&World` vivo nesta mesma thread.
    let world = unsafe { WORLD.get()?.as_ref() };
    let mut st = world.resource::<Rays>().0.lock().unwrap();
    let (space, kids, sensors) = st.get(world).ok()?;
    let own = world.resource::<Index>().0.get(skip).copied();
    let mut filter = SpatialQueryFilter::from_excluded_entities(own.into_iter().flat_map(|e| std::iter::once(e).chain(kids.iter_descendants(e))));
    if let Some(n) = layers { filter = filter.with_mask(world.get_resource::<crate::layers::Layers>().map_or(LayerMask(u32::from(n.iter().any(|x| x == crate::layers::DEFAULT))), |l| l.mask(n))); }
    let h = space.cast_ray_predicate(from, d, max, true, &filter, &|e| !sensors.contains(e))?;
    let id = world.get::<Obj>(h.entity).map(|o| o.def.id.clone()).unwrap_or_default();
    Some(Hit { id, at: from + *d * h.distance, normal: h.normal, distance: h.distance })
}
/// Le o mundo dentro de `scope` (funcoes de script que perguntam algo que o snapshot nao guarda).
pub fn with_world<T>(f: impl FnOnce(&World) -> T) -> Option<T> {
    // SAFETY: igual a `cast`.
    WORLD.get().map(|p| f(unsafe { p.as_ref() }))
}
/// O objeto esta apoiado em alguma coisa?
pub fn grounded(id: &str) -> bool {
    // SAFETY: igual a `cast`.
    let Some(world) = WORLD.get().map(|p| unsafe { p.as_ref() }) else { return false };
    let Some(&e) = world.resource::<Index>().0.get(id) else { return false };
    if let Some(car) = world.get::<vehicle::Vehicle>(e) { return car.contacts > 0; }
    let (Some(o), Some(t), Some(_)) = (world.get::<Obj>(e), world.get::<Transform>(e), world.get::<RigidBody>(e)) else { return false };
    // Meio, meia altura e raio do pe. Forma tirada do modelo: vale a caixa em volta dela.
    let (mid, half, r) = match (spawn::collider_shape(&o.def.components), world.get::<ColliderAabb>(e)) {
        (Some((shape, size)), _) => {
            let ball = shape == core::Shape::Sphere;
            (t.translation, if ball { size[0] } else { size[1] } * t.scale.y / 2.0, if ball { size[0] } else { size[0].min(size[2]) } * t.scale.x.min(t.scale.z) / 2.0)
        }
        (None, Some(b)) => { let h = (b.max - b.min) / 2.0; ((b.min + b.max) / 2.0, h.y, h.x.min(h.z)) }
        _ => return false,
    };
    let mut st = world.resource::<Rays>().0.lock().unwrap();
    let Ok((space, _, sensors)) = st.get(world) else { return false };
    // Centro e quatro pontos em volta: na beirada da plataforma o centro ja esta no ar, mas o pe ainda apoia.
    let r = r * 0.7;
    let filter = SpatialQueryFilter::from_excluded_entities([e]);
    [Vec3::ZERO, Vec3::X * r, Vec3::NEG_X * r, Vec3::Z * r, Vec3::NEG_Z * r].into_iter()
        .any(|o| space.cast_ray_predicate(mid + o, Dir3::NEG_Y, half + 0.12, true, &filter, &|x| !sensors.contains(x)).is_some())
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
