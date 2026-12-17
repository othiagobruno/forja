//! Carro com suspensao por raio: cada roda mede o chao e empurra o corpo, sem colisor proprio.
//! Estavel em 60 passos por segundo e barato no celular (um raio por roda).
use crate::{core, *};
use avian3d::prelude::{CenterOfMass, ComputedMass, Forces, NoAutoCenterOfMass, ReadRigidBodyForces, WriteRigidBodyForces};
use std::f32::consts::TAU;

const DT: f32 = 1.0 / 60.0;

#[derive(Component)]
pub struct Vehicle {
    def: core::Vehicle,
    wheels: Vec<Wheel>,
    /// Comandos do script. Valem ate a proxima chamada de drive()
    pub throttle: f32,
    pub steer: f32,
    pub brake: f32,
    pub ride_height: f32,
    angle: f32,
    /// Rodas tocando o chao no ultimo passo
    pub contacts: usize,
}
struct Wheel { id: String, pos: Vec3, base: Quat, steer: bool, drive: bool, spin: f32 }

impl Vehicle {
    /// Definicao e distancia entre os eixos, para o motorista automatico.
    pub fn shape(&self) -> (&core::Vehicle, f32) {
        let z = self.wheels.iter().map(|w| w.pos.z);
        (&self.def, (z.clone().fold(f32::MIN, f32::max) - z.fold(f32::MAX, f32::min)).max(0.5))
    }
    pub fn parts<'a>(&'a self, index: &'a Index) -> impl Iterator<Item = Entity> + 'a { self.wheels.iter().filter_map(|w| index.0.get(&w.id).copied()) }
}

pub fn plugin(app: &mut App) { app.add_systems(FixedUpdate, simulate.after(script::run).run_if(running)); }

/// `car` e o id do objeto na cena; numa copia de molde as rodas se chamam "copia/roda".
pub fn attach(world: &mut World, e: Entity, car: &str, def: &core::Vehicle) {
    let objs = world.resource::<Current>().scene.as_ref().map_or(&[][..], |s| &s.objects);
    let wheels: Vec<Wheel> = def.wheels.iter().filter_map(|w| {
        let o = objs.iter().find(|o| o.id == w.object)?;
        let id = if car.contains('#') { format!("{car}/{}", w.object) } else { w.object.clone() };
        Some(Wheel { id, pos: o.position.into(), base: spawn::rotation(o.rotation), steer: w.steer, drive: w.drive, spin: 0.0 })
    }).collect();
    // Peso na altura das rodas: o carro inclina na curva sem capotar a toa.
    let low = wheels.iter().map(|w| w.pos.y).fold(0.0, f32::min);
    world.entity_mut(e).insert((CenterOfMass(Vec3::Y * low), NoAutoCenterOfMass, driver::Driver::default(),
        Vehicle { def: def.clone(), wheels, throttle: 0.0, steer: 0.0, brake: 0.0, ride_height: 0.0, angle: 0.0, contacts: 0 }));
}

pub fn simulate(mut cars: Query<(Entity, &mut Vehicle, Forces, &ComputedMass)>, mut looks: Query<&mut Transform, Without<Vehicle>>, sensors: Query<(), With<Sensor>>, joints: Query<(Entity, &joint::Joint)>,
    space: SpatialQuery, index: Res<Index>, gravity: Res<Gravity>) {
    for (entity, mut car, mut body, mass) in &mut cars {
        let car = &mut *car;
        if car.wheels.is_empty() { continue; }
        let d = &car.def;
        let (pos, rot) = (body.position(), body.rotation());
        let up = rot * Vec3::Y;
        let speed = body.linear_velocity().dot(rot * Vec3::NEG_Z);

        // Volante gradual, e mais curto em alta velocidade.
        let want = -car.steer * d.max_steer.to_radians() / (1.0 + 1.5 * (speed.abs() / d.max_speed).min(1.0));
        let turn = 3.5 * DT;
        car.angle += (want - car.angle).clamp(-turn, turn);

        let share = mass.value() / car.wheels.len() as f32;
        let omega = TAU * d.suspension_hz;
        let (k, c) = (share * omega * omega, 2.0 * d.suspension_damping * share * omega);
        let sag = gravity.0.length() / (omega * omega);
        let driven = car.wheels.iter().filter(|w| w.drive).count().max(1) as f32;
        // Corpo com o peso, sem as proprias rodas.
        let own = std::iter::once(entity).chain(car.wheels.iter().filter_map(|w| index.0.get(&w.id).copied()));
        // Numa curva fechada o reboque entra embaixo do carro: a roda nao pode subir nele.
        let towed = joints.iter().filter_map(|(a, j)| { let b = j.passes_through()?; if a == entity { Some(b) } else { (b == entity).then_some(a) } });
        let filter = SpatialQueryFilter::from_excluded_entities(own.chain(towed));
        let Ok(down) = Dir3::new(-up) else { continue };
        let reach = d.suspension_travel + sag + d.wheel_radius;
        let com = pos + rot * Vec3::Y * car.wheels.iter().map(|w| w.pos.y).fold(0.0, f32::min);
        car.contacts = 0;

        for w in &mut car.wheels {
            let mount = w.pos - Vec3::Y * car.ride_height;
            let start = pos + rot * (mount + Vec3::Y * d.suspension_travel);
            let hit = space.cast_ray_predicate(start, down, reach, true, &filter, &|e| !sensors.contains(e));
            let mut drop = sag;
            let yaw = if w.steer { Quat::from_rotation_y(car.angle) } else { Quat::IDENTITY };
            if let Some(h) = hit {
                car.contacts += 1;
                drop = h.distance - d.wheel_radius - d.suspension_travel;
                let at = start + *down * h.distance;
                let v = body.velocity_at_point(at);
                let load = (k * (reach - h.distance) - c * v.dot(up)).max(0.0);
                body.apply_force_at_point(up * load, at);

                let fwd = (rot * yaw * Vec3::NEG_Z).reject_from(h.normal).normalize_or_zero();
                let side = fwd.cross(h.normal);
                let (vf, vs) = (v.dot(fwd), v.dot(side));
                // Forca que pararia esta parte do carro em um passo; 0.6 evita tremer.
                let stop = 0.6 * share / DT;
                let mut along = 0.0;
                if w.drive {
                    let top = if car.throttle >= 0.0 { d.max_speed } else { d.max_speed * 0.35 };
                    let room = (1.0 - vf * car.throttle.signum() / top).clamp(0.0, 1.0);
                    along += car.throttle * d.engine_force / driven * room;
                }
                let hold = car.brake * d.brake_force / d.wheels.len() as f32 + if car.throttle == 0.0 { share * 0.6 } else { 0.0 };
                along += (-vf * stop).clamp(-hold, hold);
                let tire = (fwd * along - side * vs * stop).clamp_length_max(d.grip * load);
                // Um pouco acima do chao: menos inclinacao, mais controle no toque.
                body.apply_force_at_point(tire, at + up * (com - at).dot(up) * 0.6);
                w.spin = (w.spin + vf / d.wheel_radius * DT) % TAU;
            } else if w.drive { w.spin = (w.spin + car.throttle * 20.0 * DT) % TAU; }
            if let Some(mut t) = index.0.get(&w.id).and_then(|e| looks.get_mut(*e).ok()) {
                t.translation = mount - Vec3::Y * drop;
                t.rotation = yaw * Quat::from_rotation_x(-w.spin) * w.base;
            }
        }
    }
}
