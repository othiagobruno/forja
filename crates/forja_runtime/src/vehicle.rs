//! Carro, reboque e moto com suspensao por raio: cada roda mede o chao e empurra o corpo, sem colisor proprio.
//! Estavel em 60 passos por segundo e barato no celular (um raio por roda; veiculo parado dorme e nao custa nada).
//! Rodas, cambagem, pneu furado, nitro, freio de mao e acerto do motor mudam com o jogo rodando.
use crate::{core, *};
use avian3d::{dynamics::solver::islands::{SleepBody, WakeBody}, prelude::{CenterOfMass, ComputedMass, Forces, NoAutoCenterOfMass, ReadRigidBodyForces, Sleeping, WriteRigidBodyForces}};
use std::f32::consts::TAU;

const DT: f32 = 1.0 / 60.0;
/// Giro do motor parado e no limite, por minuto.
const IDLE: f32 = 900.0;
const REDLINE: f32 = 7000.0;
/// Fim de cada marcha, como parte da velocidade maxima.
const GEARS: [f32; 5] = [0.22, 0.4, 0.6, 0.8, 1.0];

#[derive(Component)]
pub struct Vehicle {
    pub def: core::Vehicle,
    wheels: Vec<Wheel>,
    /// Comandos do script. Valem ate a proxima chamada de drive()
    pub throttle: f32,
    pub steer: f32,
    pub brake: f32,
    pub handbrake: f32,
    pub nitro: bool,
    /// Quanto resta no tanque, de 0 a 1.
    pub tank: f32,
    ride_height: f32,
    pub rpm: f32,
    /// 1 a 5; 0 = parado, -1 = re.
    pub gear: i32,
    /// Graus entre para onde o carro aponta e para onde ele anda.
    pub drift: f32,
    angle: f32,
    /// Rodas tocando o chao no ultimo passo
    pub contacts: usize,
    /// O proprio carro, as rodas e o que ele puxa: os raios das rodas passam por eles.
    filter: Option<SpatialQueryFilter>,
    still: u32,
}
struct Wheel {
    id: String, pos: Vec3, base: Quat, steer: bool, drive: bool, rear: bool, spin: f32,
    /// Raio pedido e o de agora: trocar a roda levanta o carro aos poucos, sem pulo.
    want: f32, r: f32, width: f32, camber: f32, offset: f32,
    /// 1 = cheio, 0 = furado
    air: f32,
    /// Escala e direcao do eixo no modelo da roda, lidas na primeira vez.
    look: Option<(Vec3, Vec3)>,
}
/// Mudancas de roda pedidas pelo script; None = fica como esta.
#[derive(Default, Debug)]
pub struct Fit { pub radius: Option<f32>, pub width: Option<f32>, pub camber: Option<f32>, pub offset: Option<f32>, pub air: Option<f32> }

impl Vehicle {
    /// Definicao e distancia entre os eixos, para o motorista automatico.
    pub fn shape(&self) -> (&core::Vehicle, f32) {
        let z = self.wheels.iter().map(|w| w.pos.z);
        (&self.def, (z.clone().fold(f32::MIN, f32::max) - z.fold(f32::MAX, f32::min)).max(0.5))
    }
    pub fn parts<'a>(&'a self, index: &'a Index) -> impl Iterator<Item = Entity> + 'a { self.wheels.iter().filter_map(|w| index.0.get(&w.id).copied()) }
    /// Rodas escolhidas por nome: todas, frente, tras, esquerda, direita ou o id de uma.
    pub fn pick(&self, which: &str) -> Vec<usize> {
        let hit = |w: &Wheel| match which {
            "todas" | "all" => true,
            "frente" | "front" => !w.rear,
            "tras" | "trás" | "rear" => w.rear,
            "esquerda" | "left" => w.pos.x < 0.0,
            "direita" | "right" => w.pos.x > 0.0,
            id => w.id == id || w.id.rsplit('/').next() == Some(id),
        };
        (0..self.wheels.len()).filter(|i| hit(&self.wheels[*i])).collect()
    }
    pub fn wheel_id(&self, i: usize) -> &str { &self.wheels[i].id }
    pub fn fit(&mut self, i: usize, f: &Fit) {
        let w = &mut self.wheels[i];
        let now = (w.want, w.width, w.camber, w.offset, w.air);
        if let Some(v) = f.radius { w.want = v.max(0.05); }
        if let Some(v) = f.width { w.width = v.max(0.05); }
        if let Some(v) = f.camber { w.camber = v.clamp(-60.0, 60.0); }
        if let Some(v) = f.offset { w.offset = v; }
        if let Some(v) = f.air { w.air = v.clamp(0.0, 1.0); }
        if now != (w.want, w.width, w.camber, w.offset, w.air) { self.still = 0; }
    }
    /// Acerto novo do motor, dos pneus ou da suspensao. Repetir o mesmo nao acorda o carro parado.
    pub fn tune(&mut self, d: core::Vehicle) { if self.def != d { self.def = d; self.still = 0; } }
    pub fn lift(&mut self, h: f32) { if self.ride_height != h { self.ride_height = h; self.still = 0; } }
    /// Pneu mais vazio do carro, de 0 a 1.
    pub fn air(&self) -> f32 { self.wheels.iter().map(|w| w.air).fold(1.0, f32::min) }
    fn idle(&self) -> bool { self.throttle == 0.0 && self.angle == 0.0 && self.steer == 0.0 && self.wheels.iter().all(|w| w.r == w.want) }
    /// Cambio automatico: so para o som e o painel, a forca nao depende dele.
    fn gearbox(&mut self, speed: f32) {
        let k = (speed.abs() / self.def.max_speed).min(1.3);
        let want = if speed < -0.5 && self.throttle < 0.0 { self.gear = -1; IDLE + (k / 0.35).min(1.0) * 4500.0 } else {
            let mut g = self.gear.clamp(1, 5) as usize;
            while g < 5 && k > GEARS[g - 1] * 0.97 { g += 1; }
            while g > 1 && k < GEARS[g - 2] * 0.72 { g -= 1; }
            self.gear = if speed.abs() < 0.3 && self.throttle == 0.0 { 0 } else { g as i32 };
            let low = if g == 1 { 0.0 } else { IDLE + (REDLINE - IDLE) * 0.12 };
            low.max(IDLE + (REDLINE - IDLE) * (k / GEARS[g - 1]).min(1.08))
        };
        // Na arrancada, ou com o freio de mao puxado, o motor gira mais que as rodas.
        let rev = self.throttle.abs() * if self.handbrake > 0.5 && speed.abs() < 3.0 { 0.95 } else { 0.35 };
        let want = want.max(IDLE + (REDLINE - IDLE) * rev);
        let rate = if want > self.rpm { 9000.0 } else { 14000.0 };
        self.rpm += (want - self.rpm).clamp(-rate * DT, rate * DT);
    }
}

pub fn plugin(app: &mut App) { app.add_systems(FixedUpdate, simulate.after(script::run).run_if(running)); }

/// `car` e o id do objeto na cena; numa copia de molde as rodas se chamam "copia/roda".
pub fn attach(world: &mut World, e: Entity, car: &str, def: &core::Vehicle) {
    let objs = world.resource::<Current>().scene.as_ref().map_or(&[][..], |s| &s.objects);
    let mut wheels: Vec<Wheel> = def.wheels.iter().filter_map(|w| {
        let o = objs.iter().find(|o| o.id == w.object)?;
        let id = if car.contains('#') { format!("{car}/{}", w.object) } else { w.object.clone() };
        let r = w.radius.unwrap_or(def.wheel_radius);
        Some(Wheel { id, pos: o.position.into(), base: spawn::rotation(o.rotation), steer: w.steer, drive: w.drive, rear: false, spin: 0.0, want: r, r, width: 1.0, camber: w.camber, offset: 0.0, air: 1.0, look: None })
    }).collect();
    let middle = wheels.iter().map(|w| w.pos.z).sum::<f32>() / wheels.len().max(1) as f32;
    for w in &mut wheels { w.rear = w.pos.z > middle + 0.01; }
    // Peso na altura das rodas: o carro inclina na curva sem capotar a toa.
    let low = wheels.iter().map(|w| w.pos.y).fold(0.0, f32::min);
    world.entity_mut(e).insert((CenterOfMass(Vec3::Y * low), NoAutoCenterOfMass, driver::Driver::default(),
        Vehicle { def: def.clone(), wheels, throttle: 0.0, steer: 0.0, brake: 0.0, handbrake: 0.0, nitro: false, tank: 1.0, ride_height: 0.0, rpm: IDLE, gear: 0, drift: 0.0, angle: 0.0, contacts: 0, filter: None, still: 0 }));
}

type Towed<'w, 's> = Query<'w, 's, (Entity, &'static joint::Joint)>;
#[allow(clippy::too_many_arguments)] // sistema do Bevy
pub fn simulate(mut cmd: Commands, mut cars: Query<(Entity, &mut Vehicle, Forces, &ComputedMass, Has<Sleeping>)>, mut looks: Query<&mut Transform, Without<Vehicle>>, sensors: Query<(), With<Sensor>>,
    joints: Towed, hitched: Query<(), Changed<joint::Joint>>, mut loose: RemovedComponents<joint::Joint>, space: SpatialQuery, index: Res<Index>, gravity: Res<Gravity>) {
    let rehitch = loose.read().count() > 0 || !hitched.is_empty();
    let g = gravity.0.length();
    for (entity, mut car, mut body, mass, asleep) in &mut cars {
        let car = &mut *car;
        if car.wheels.is_empty() { continue; }
        if rehitch { (car.filter, car.still) = (None, 0); }
        if asleep {
            if car.idle() && car.still > 0 { continue; }
            cmd.queue(WakeBody(entity));
        } else if car.still > 45 && car.idle() {
            // Sem empurrar neste passo: qualquer forca agora contaria como mudanca e acordaria o corpo.
            cmd.queue(SleepBody(entity));
            continue;
        }
        let (pos, rot) = (body.position(), body.rotation());
        let (up, ahead) = (rot * Vec3::Y, rot * Vec3::NEG_Z);
        let velocity = body.linear_velocity();
        let speed = velocity.dot(ahead);
        car.gearbox(speed);
        let d = &car.def;

        // Nitro gasta o tanque so enquanto acelera.
        let mut push = 1.0;
        if car.nitro && car.tank > 0.0 && car.throttle > 0.0 && d.nitro_boost > 0.0 {
            push += d.nitro_boost;
            car.tank = (car.tank - DT / d.nitro_seconds.max(0.1)).max(0.0);
        } else if d.nitro_recharge > 0.0 { car.tank = (car.tank + DT / d.nitro_recharge).min(1.0); }
        let top_speed = d.max_speed * (1.0 + (push - 1.0) * 0.4);

        // Volante gradual, e mais curto em alta velocidade.
        let want = -car.steer * d.max_steer.to_radians() / (1.0 + 1.5 * (speed.abs() / d.max_speed).min(1.0));
        let turn = 3.5 * DT;
        car.angle += (want - car.angle).clamp(-turn, turn);

        let share = mass.value() / car.wheels.len() as f32;
        let omega = TAU * d.suspension_hz;
        let (k, c) = (share * omega * omega, 2.0 * d.suspension_damping * share * omega);
        let sag = g / (omega * omega);
        let driven = car.wheels.iter().filter(|w| w.drive).count().max(1) as f32;
        let rears = car.wheels.iter().filter(|w| w.rear).count().max(1) as f32;
        if car.filter.is_none() {
            // Corpo com o peso, sem as proprias rodas.
            let own = std::iter::once(entity).chain(car.wheels.iter().filter_map(|w| index.0.get(&w.id).copied()));
            // Numa curva fechada o reboque entra embaixo do carro: a roda nao pode subir nele.
            let towed = joints.iter().filter_map(|(a, j)| { let b = j.passes_through()?; if a == entity { Some(b) } else { (b == entity).then_some(a) } });
            car.filter = Some(SpatialQueryFilter::from_excluded_entities(own.chain(towed)));
        }
        let filter = car.filter.as_ref().expect("criado acima");
        let Ok(down) = Dir3::new(-up) else { continue };
        let com = pos + rot * Vec3::Y * car.wheels.iter().map(|w| w.pos.y).fold(0.0, f32::min);
        car.contacts = 0;

        for w in &mut car.wheels {
            w.r += (w.want - w.r).clamp(-0.4 * DT, 0.4 * DT);
            // Pneu furado: roda mais baixa, com menos aderencia e arrastando.
            let r = w.r * (0.72 + 0.28 * w.air);
            let out = w.pos.x.signum() * w.offset * if w.pos.x.abs() > 0.01 { 1.0 } else { 0.0 };
            let mount = w.pos + Vec3::new(out, -car.ride_height, 0.0);
            let start = pos + rot * (mount + Vec3::Y * d.suspension_travel);
            let reach = d.suspension_travel + sag + r;
            let hit = space.cast_ray_predicate(start, down, reach, true, filter, &|e| !sensors.contains(e));
            let mut drop = sag;
            let yaw = if w.steer { Quat::from_rotation_y(car.angle) } else { Quat::IDENTITY };
            if let Some(h) = hit {
                car.contacts += 1;
                drop = h.distance - r - d.suspension_travel;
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
                    let top = if car.throttle >= 0.0 { top_speed } else { d.max_speed * 0.35 };
                    let room = (1.0 - vf * car.throttle.signum() / top).clamp(0.0, 1.0);
                    along += car.throttle * d.engine_force * push / driven * room;
                }
                let hand = if w.rear { car.handbrake } else { 0.0 };
                let hold = car.brake * d.brake_force / d.wheels.len() as f32 + hand * d.brake_force * 0.5 / rears
                    + if car.throttle == 0.0 { share * 0.6 } else { 0.0 } + (1.0 - w.air) * share * 1.5;
                along += (-vf * stop).clamp(-hold, hold);
                let mut grip = d.grip * (0.55 + 0.45 * w.air) * (1.0 - w.camber.abs() / 90.0);
                if w.rear {
                    // Escorregando, a traseira de um carro de drift nao agarra de volta na hora.
                    let slide = ((vs.abs() / (vf.abs() + 3.0) - 0.1) / 0.3).clamp(0.0, 1.0);
                    grip *= (1.0 - 0.5 * d.drift.min(1.0) * slide) * (1.0 - 0.6 * hand);
                }
                let most = grip * load;
                let mut tire = (fwd * along - side * vs * stop).clamp_length_max(most);
                // No drift o motor vem antes de segurar de lado: o carro desliza sem morrer.
                if d.drift > 0.0 && w.drive && hand == 0.0 && car.throttle > 0.0 {
                    let a = along.clamp(-most * 0.85, most * 0.85);
                    let b = (most * most - a * a).sqrt();
                    tire = tire.lerp(fwd * a - side * (vs * stop).clamp(-b, b), d.drift.min(1.0));
                }
                // Um pouco acima do chao: menos inclinacao, mais controle no toque.
                body.apply_force_at_point(tire, at + up * (com - at).dot(up) * 0.6);
                w.spin = if hand > 0.5 { w.spin } else { (w.spin + vf / r * DT) % TAU };
            } else if w.drive { w.spin = (w.spin + car.throttle * 20.0 * DT) % TAU; }
            if let Some(mut t) = index.0.get(&w.id).and_then(|e| looks.get_mut(*e).ok()) {
                let (scale, axle) = *w.look.get_or_insert_with(|| (t.scale, (w.base.inverse() * Vec3::X).abs()));
                let size = w.r / d.wheel_radius;
                let pose = Transform {
                    translation: mount - Vec3::Y * drop,
                    // Cambagem negativa: o topo da roda cai para dentro dos dois lados.
                    rotation: yaw * Quat::from_rotation_z(-w.pos.x.signum() * w.camber.to_radians()) * Quat::from_rotation_x(-w.spin) * w.base,
                    scale: scale * (Vec3::splat(size) * (Vec3::ONE - axle) + axle * w.width),
                };
                if *t != pose { *t = pose; }
            }
        }

        let flat = velocity.reject_from(up);
        car.drift = if flat.length() > 2.0 { flat.angle_between(ahead * speed.signum()).to_degrees() } else { 0.0 };

        // Derrapagem com volta: passou do angulo que da para segurar, o carro resiste a rodar. O de drift segura bem mais.
        let heading = ahead.reject_from(up).normalize_or(ahead);
        let beta = if speed > 2.0 && flat.length() > 4.0 { flat.normalize().cross(heading).dot(up).atan2(flat.normalize().dot(heading)) } else { 0.0 };
        let keep = (14.0 + 22.0 * d.drift.min(1.0) + 8.0 * car.handbrake).to_radians();
        if beta.abs() > keep && car.contacts >= 2 && d.lean == 0.0 {
            let over = beta - keep * beta.signum();
            let turning = body.angular_velocity().dot(up);
            body.apply_angular_acceleration(up * (-over * 40.0 - if turning * beta > 0.0 { turning * 7.0 } else { 0.0 }));
        }

        // Moto: inclina para dentro da curva e fica em pe parada. Deitada de vez (batida), nao levanta sozinha.
        if d.lean > 0.0 && up.y > 0.35 {
            let spin = body.angular_velocity();
            let max = d.lean.to_radians();
            let want = (speed * spin.y / g.max(0.1)).atan().clamp(-max, max);
            let roll = (rot * Vec3::X).y.clamp(-1.0, 1.0).asin();
            let back = -ahead;
            body.apply_angular_acceleration(back * ((want - roll) * 160.0 - spin.dot(back) * 22.0));
        }

        // Parado de verdade, o corpo dorme; acelerar, virar ou levar uma batida acorda.
        let calm = car.idle() && velocity.length_squared() < 0.004 && body.angular_velocity().length_squared() < 0.004 && car.contacts > 0;
        car.still = if calm { car.still + 1 } else { 0 };
    }
}
