//! Juntas: prendem um corpo a outro, ou a um ponto do mundo, com motor, limite e quebra por forca.
use crate::{core::{self, JointKind}, *};
use avian3d::prelude::*;
use std::f32::consts::TAU;

/// Junta em uso neste objeto. O motor de fisica so aceita a junta em si numa entidade separada dos corpos: `link`.
#[derive(Component)]
pub struct Joint { def: core::Joint, other: Entity, link: Entity }
impl Joint {
    /// O outro lado, quando os dois nao colidem entre si.
    pub fn passes_through(&self) -> Option<Entity> { (!self.def.collide).then_some(self.other) }
}
/// Peca auxiliar deste objeto: a junta em si ou o corpo parado que a segura no mundo.
#[derive(Component)]
pub struct Pin(Entity);
/// Mola que ainda espera a massa do corpo para saber a propria forca.
#[derive(Component)]
struct Spring { hz: f32 }

pub fn plugin(app: &mut App) { app.add_systems(FixedUpdate, (tune, watch).chain().after(script::run).run_if(running)); }

/// Posicao e giro no mundo, sem esperar o motor propagar os pais.
pub fn pose(world: &World, e: Entity) -> Transform {
    let mut t = world.get::<Transform>(e).copied().unwrap_or_default();
    let mut cur = e;
    while let Some(p) = world.get::<ChildOf>(cur) { cur = p.parent(); t = world.get::<Transform>(cur).copied().unwrap_or_default() * t; }
    t
}

/// Prende `e` conforme `def`. Deve rodar quando os dois objetos ja existem.
pub fn attach(world: &mut World, e: Entity, def: &core::Joint) {
    cut(world, e);
    let body = |w: &World, e: Entity| w.get::<RigidBody>(e).is_some();
    if !body(world, e) { return; }
    let a = pose(world, e);
    let at = a.transform_point(def.anchor.into());
    let other = match &def.to {
        Some(id) => match world.resource::<Index>().0.get(id).copied() { Some(o) if o != e && body(world, o) => o, _ => return },
        None => world.spawn((RigidBody::Static, Transform::from_translation(at), Pin(e))).id(),
    };
    let b = pose(world, other);
    let to = match def.to_anchor { Some(p) if def.to.is_some() => b.transform_point(p.into()), _ => at };
    // Os dois lados guardam o mesmo ponto e o mesmo giro, cada um visto do proprio corpo.
    let (p1, p2) = (a.rotation.inverse() * (at - a.translation), b.rotation.inverse() * (to - b.translation));
    let q2 = b.rotation.inverse() * a.rotation;
    let axis = Vec3::from(def.axis).normalize_or(Vec3::Y);
    let (f1, f2) = (Isometry3d::new(p1, Quat::IDENTITY), Isometry3d::new(p2, q2));
    let length = def.length.unwrap_or_else(|| at.distance(to));
    let limits = (def.min.is_some() || def.max.is_some()).then(|| (def.min.unwrap_or(f32::NEG_INFINITY), def.max.unwrap_or(f32::INFINITY)));
    let mut w = world.spawn(Pin(e));
    match def.kind {
        JointKind::Fixed => { w.insert(FixedJoint::new(other, e).with_local_frame1(f2).with_local_frame2(f1)); }
        JointKind::Hinge => {
            let mut j = RevoluteJoint::new(other, e).with_local_frame1(f2).with_local_frame2(f1).with_hinge_axis(axis).with_motor(AngularMotor::new_disabled(MotorModel::DEFAULT));
            if let Some((min, max)) = limits { j = j.with_angle_limits(min.max(-180.0).to_radians(), max.min(180.0).to_radians()); }
            w.insert(j);
        }
        JointKind::Ball => { w.insert(SphericalJoint::new(other, e).with_local_frame1(f2).with_local_frame2(f1)); }
        JointKind::Slider => {
            let mut j = PrismaticJoint::new(other, e).with_local_frame1(f2).with_local_frame2(f1).with_slider_axis(axis).with_motor(LinearMotor::new_disabled(MotorModel::DEFAULT));
            if let Some((min, max)) = limits { j = j.with_limits(min.max(-1e6), max.min(1e6)); }
            w.insert(j);
        }
        JointKind::Rope => { w.insert(DistanceJoint::new(other, e).with_local_anchor1(p2).with_local_anchor2(p1).with_limits(0.0, length)); }
        JointKind::Spring => {
            w.insert((DistanceJoint::new(other, e).with_local_anchor1(p2).with_local_anchor2(p1).with_limits(length, length), Spring { hz: def.spring_hz },
                JointDamping { linear: 2.0 * def.spring_damping * TAU * def.spring_hz, angular: 0.0 }));
        }
    }
    if !def.collide { w.insert(JointCollisionDisabled); }
    if def.break_force.is_some() { w.insert(JointForces::new()); }
    let link = w.id();
    world.entity_mut(e).insert(Joint { def: def.clone(), other, link });
    motor(world, e, def.motor_speed);
}

/// Solta o objeto. Nao faz nada se ele nao esta preso.
pub fn cut(world: &mut World, e: Entity) {
    let Ok(mut w) = world.get_entity_mut(e) else { return };
    let Some(j) = w.take::<Joint>() else { return };
    // Um corpo dormindo ficaria parado no ar.
    w.remove::<Sleeping>();
    if let Ok(l) = world.get_entity_mut(j.link) { l.despawn(); }
    let Ok(mut o) = world.get_entity_mut(j.other) else { return };
    if o.contains::<Pin>() { o.despawn(); } else { o.remove::<Sleeping>(); }
}

/// Graus por segundo na dobradica, metros por segundo no trilho. 0 segura parado; None solta o motor.
pub fn motor(world: &mut World, e: Entity, speed: Option<f32>) {
    let Some((link, max)) = world.get::<Joint>(e).map(|j| (j.link, j.def.motor_force.unwrap_or(f32::MAX))) else { return };
    // No avian 0.8 `damping` e a fracao do erro de velocidade corrigida por passo: acima de 1 o motor dispara.
    let model = MotorModel::AccelerationBased { stiffness: 0.0, damping: 1.0 };
    let Ok(mut w) = world.get_entity_mut(link) else { return };
    if let Some(mut j) = w.get_mut::<RevoluteJoint>() { j.motor = AngularMotor { enabled: speed.is_some(), target_velocity: speed.unwrap_or(0.0).to_radians(), max_torque: max, ..AngularMotor::new(model) }; }
    if let Some(mut j) = w.get_mut::<PrismaticJoint>() { j.motor = LinearMotor { enabled: speed.is_some(), target_velocity: speed.unwrap_or(0.0), max_force: max, ..LinearMotor::new(model) }; }
    world.entity_mut(e).remove::<Sleeping>();
}

fn tune(mut cmd: Commands, mut q: Query<(Entity, &Spring, &mut DistanceJoint)>, mass: Query<&ComputedMass>) {
    for (e, s, mut j) in &mut q {
        let Ok(m) = mass.get(j.body2) else { continue };
        if m.value() <= 0.0 || !m.value().is_finite() { continue; }
        let w = TAU * s.hz;
        j.compliance = 1.0 / (m.value() * w * w);
        cmd.entity(e).try_remove::<Spring>();
    }
}
/// Quebra a junta forcada demais e solta quem estava preso em algo que sumiu.
fn watch(mut cmd: Commands, q: Query<(Entity, &Joint)>, forces: Query<&JointForces>, bodies: Query<(), With<RigidBody>>, pins: Query<(Entity, &Pin)>) {
    for (e, j) in &q {
        let broke = j.def.break_force.zip(forces.get(j.link).ok()).is_some_and(|(max, f)| f.force().length() > max);
        if broke || !bodies.contains(j.other) { cmd.queue(move |w: &mut World| cut(w, e)); }
    }
    for (e, p) in &pins { if !bodies.contains(p.0) { cmd.entity(e).try_despawn(); } }
}
