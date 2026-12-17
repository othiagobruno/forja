//! Carro, reboque e moto com suspensao por raio: cada roda mede o chao e empurra o corpo, sem colisor proprio.
//! Estavel em 60 passos por segundo e barato no celular (um raio por roda; veiculo parado dorme e nao custa nada).
//! Tudo muda com o jogo rodando: rodas, pressao, freio e aderencia por roda, forca, marchas e estabilidade. O que e de
//! um jogo (turbo, freio de mao, derrapagem que pontua) e script dele, com estas pecas.
use crate::{core, *};
use avian3d::{dynamics::solver::islands::{SleepBody, WakeBody}, prelude::{CenterOfMass, ComputedMass, Forces, NoAutoCenterOfMass, ReadRigidBodyForces, Sleeping, WriteRigidBodyForces}};
use std::f32::consts::TAU;

const DT: f32 = 1.0 / 60.0;
/// Fim de cada marcha, como parte da velocidade maxima, quando o veiculo nao diz.
const GEARS: [f32; 5] = [0.22, 0.4, 0.6, 0.8, 1.0];

#[derive(Component)]
pub struct Vehicle {
    pub def: core::Vehicle,
    wheels: Vec<Wheel>,
    /// Comandos do script. Valem ate a proxima chamada de drive()
    pub throttle: f32,
    pub steer: f32,
    pub brake: f32,
    ride_height: f32,
    pub rpm: f32,
    /// 1 em diante; 0 = parado, -1 = re.
    pub gear: i32,
    /// Graus entre para onde o carro aponta e para onde ele anda.
    pub slip: f32,
    angle: f32,
    /// Rodas tocando o chao no ultimo passo
    pub contacts: usize,
    /// O proprio carro, as rodas e o que ele puxa: os raios das rodas passam por eles.
    filter: Option<SpatialQueryFilter>,
    still: u32,
    slept: bool,
}
struct Wheel {
    id: String, pos: Vec3, base: Quat, steer: bool, drive: bool, rear: bool, spin: f32,
    /// Raio pedido e o de agora: trocar a roda levanta o carro aos poucos, sem pulo.
    want: f32, r: f32, width: f32, camber: f32, offset: f32,
    /// 1 = cheio, 0 = vazio
    pressure: f32,
    grip: f32,
    /// Freio so desta roda, de 0 a 1, alem do geral.
    brake: f32,
    /// Escala e direcao do eixo no modelo da roda, lidas na primeira vez.
    look: Option<(Vec3, Vec3)>,
    /// Suspensao e giro so desta roda; None = os do veiculo.
    hz: Option<f32>, damping: Option<f32>, travel: Option<f32>, turn: Option<f32>,
    pub seen: Contact,
}
/// O que a roda sentiu no ultimo passo, para o script.
#[derive(Clone, Copy, Debug, Default)]
pub struct Contact {
    /// Objeto embaixo da roda; None = no ar.
    pub ground: Option<Entity>, pub at: Vec3,
    /// Peso em cima dela, em newtons.
    pub load: f32,
    /// 0 = agarra, 1 = no limite: canta ou escorrega.
    pub skid: f32,
    /// Giro, em voltas por segundo.
    pub spin: f32,
}
/// Mudancas de roda pedidas pelo script; None = fica como esta.
#[derive(Default, Debug)]
pub struct Fit { pub radius: Option<f32>, pub width: Option<f32>, pub camber: Option<f32>, pub offset: Option<f32>, pub pressure: Option<f32>, pub grip: Option<f32>, pub brake: Option<f32>,
    pub hz: Option<f32>, pub damping: Option<f32>, pub travel: Option<f32>, pub turn: Option<f32>, pub drive: Option<bool>, pub steer: Option<bool> }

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
    pub fn contact(&self, i: usize) -> (Contact, f32, f32) { let w = &self.wheels[i]; (w.seen, w.r, w.grip) }
    pub fn fit(&mut self, i: usize, f: &Fit) {
        let w = &mut self.wheels[i];
        let now = (w.want, w.width, w.camber, w.offset, w.pressure, w.hz, w.travel);
        if let Some(v) = f.radius { w.want = v.max(0.05); }
        if let Some(v) = f.width { w.width = v.max(0.05); }
        if let Some(v) = f.camber { w.camber = v.clamp(-60.0, 60.0); }
        if let Some(v) = f.offset { w.offset = v; }
        if let Some(v) = f.pressure { w.pressure = v.clamp(0.0, 1.0); }
        if let Some(v) = f.grip { w.grip = v.max(0.0); }
        if let Some(v) = f.brake { w.brake = v.clamp(0.0, 1.0); }
        if let Some(v) = f.hz { w.hz = Some(v.clamp(0.3, 12.0)); }
        if let Some(v) = f.damping { w.damping = Some(v.clamp(0.0, 2.0)); }
        if let Some(v) = f.travel { w.travel = Some(v.clamp(0.0, 2.0)); }
        if let Some(v) = f.turn { w.turn = Some(v.clamp(-80.0, 80.0)); }
        if let Some(v) = f.drive { w.drive = v; }
        if let Some(v) = f.steer { w.steer = v; }
        if now != (w.want, w.width, w.camber, w.offset, w.pressure, w.hz, w.travel) { self.still = 0; }
    }
    /// Acerto novo do motor, dos pneus ou da suspensao. Repetir o mesmo nao acorda o carro parado.
    pub fn tune(&mut self, d: core::Vehicle) { if self.def != d { self.def = d; self.still = 0; } }
    pub fn lift(&mut self, h: f32) { if self.ride_height != h { self.ride_height = h; self.still = 0; } }
    /// Pneu mais vazio do carro, de 0 a 1.
    pub fn pressure(&self) -> f32 { self.wheels.iter().map(|w| w.pressure).fold(1.0, f32::min) }
    fn idle(&self) -> bool { self.throttle == 0.0 && self.angle == 0.0 && self.steer == 0.0 && self.wheels.iter().all(|w| w.r == w.want) }
    /// Cambio automatico: giro e marcha pela velocidade.
    fn gearbox(&mut self, speed: f32) {
        let gears: &[f32] = if self.def.gears.is_empty() { &GEARS } else { &self.def.gears };
        let [idle, limit] = self.def.rpm;
        let (span, last) = (limit - idle, gears.len());
        let k = (speed.abs() / self.def.max_speed).min(1.3);
        let want = if speed < -0.5 && self.throttle < 0.0 { self.gear = -1; idle + (k / 0.35).min(1.0) * span * 0.75 } else {
            let mut g = self.gear.clamp(1, last as i32) as usize;
            while g < last && k > gears[g - 1] * 0.97 { g += 1; }
            while g > 1 && k < gears[g - 2] * 0.72 { g -= 1; }
            self.gear = if speed.abs() < 0.3 && self.throttle == 0.0 { 0 } else { g as i32 };
            idle + span * (k / gears[g - 1]).clamp(if g == 1 { 0.0 } else { 0.12 }, 1.08)
        };
        // Na arrancada, ou com as rodas do motor freadas, ele gira mais que elas.
        let held = speed.abs() < 3.0 && self.wheels.iter().any(|w| w.drive && w.brake > 0.5);
        let want = want.max(idle + span * self.throttle.abs() * if held { 0.95 } else { 0.35 });
        let rate = span * if want > self.rpm { 1.5 } else { 2.3 };
        self.rpm += (want - self.rpm).clamp(-rate * DT, rate * DT);
    }
    /// Parte da forca que o motor da neste giro.
    fn torque(&self) -> f32 {
        let c = &self.def.engine_curve;
        let (Some(a), Some(z)) = (c.first(), c.last()) else { return 1.0 };
        let x = ((self.rpm - self.def.rpm[0]) / (self.def.rpm[1] - self.def.rpm[0])).clamp(0.0, 1.0);
        if x <= a[0] { return a[1]; }
        c.windows(2).find(|p| x <= p[1][0]).map_or(z[1], |p| p[0][1] + (p[1][1] - p[0][1]) * (x - p[0][0]) / (p[1][0] - p[0][0]).max(1e-4))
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
        Some(Wheel { id, pos: o.position.into(), base: spawn::rotation(o.rotation), steer: w.steer, drive: w.drive, rear: false, spin: 0.0, want: r, r, width: w.width, camber: w.camber, offset: w.wheel_offset, pressure: 1.0, grip: w.grip, brake: 0.0, look: None,
            hz: w.suspension_hz, damping: w.suspension_damping, travel: w.suspension_travel, turn: w.steer_angle, seen: default() })
    }).collect();
    let middle = wheels.iter().map(|w| w.pos.z).sum::<f32>() / wheels.len().max(1) as f32;
    for w in &mut wheels { w.rear = w.pos.z > middle + 0.01; }
    // Peso na altura das rodas: o carro inclina na curva sem capotar a toa.
    let low = wheels.iter().map(|w| w.pos.y).fold(0.0, f32::min);
    world.entity_mut(e).insert((CenterOfMass(Vec3::Y * low), NoAutoCenterOfMass, driver::Driver::default(),
        Vehicle { def: def.clone(), wheels, throttle: 0.0, steer: 0.0, brake: 0.0, ride_height: 0.0, rpm: def.rpm[0], gear: 0, slip: 0.0, angle: 0.0, contacts: 0, filter: None, still: 0, slept: false }));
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
        // Acordado por fora (batida, empurrao): conta o tempo parado de novo.
        if !asleep && std::mem::take(&mut car.slept) { car.still = 0; }
        if asleep {
            car.slept = true;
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

        let force = d.engine_force * car.torque();
        let loose = ((1.0 - d.slide_grip) * 2.0).clamp(0.0, 1.0);

        // Volante gradual, e mais curto em alta velocidade.
        let want = -car.steer * d.max_steer.to_radians() / (1.0 + 1.5 * (speed.abs() / d.max_speed).min(1.0));
        let turn = 3.5 * DT;
        car.angle += (want - car.angle).clamp(-turn, turn);

        let share = mass.value() / car.wheels.len() as f32;
        let driven = car.wheels.iter().filter(|w| w.drive).count().max(1) as f32;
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
            // Pneu vazio: roda mais baixa, com menos aderencia e arrastando.
            let r = w.r * (0.72 + 0.28 * w.pressure);
            let out = w.pos.x.signum() * w.offset * if w.pos.x.abs() > 0.01 { 1.0 } else { 0.0 };
            let mount = w.pos + Vec3::new(out, -car.ride_height, 0.0);
            let omega = TAU * w.hz.unwrap_or(d.suspension_hz);
            let (k, c) = (share * omega * omega, 2.0 * w.damping.unwrap_or(d.suspension_damping) * share * omega);
            let (sag, travel) = (g / (omega * omega), w.travel.unwrap_or(d.suspension_travel));
            let start = pos + rot * (mount + Vec3::Y * travel);
            let reach = travel + sag + r;
            let hit = space.cast_ray_predicate(start, down, reach, true, filter, &|e| !sensors.contains(e));
            let (mut drop, was) = (sag, w.spin);
            w.seen = default();
            let yaw = if w.steer { Quat::from_rotation_y(car.angle * w.turn.map_or(1.0, |t| t / d.max_steer.max(0.1))) } else { Quat::IDENTITY };
            if let Some(h) = hit {
                car.contacts += 1;
                drop = h.distance - r - travel;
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
                    along += car.throttle * force / driven * room;
                }
                let hold = (car.brake + w.brake * 2.0) * d.brake_force / d.wheels.len() as f32
                    + if car.throttle == 0.0 { share * 0.6 } else { 0.0 } + (1.0 - w.pressure) * share * 1.5;
                along += (-vf * stop).clamp(-hold, hold);
                let mut grip = d.grip * w.grip * (0.55 + 0.45 * w.pressure) * (1.0 - w.camber.abs() / 90.0);
                // Escorregando: sobra slide_grip da aderencia. Roda travada pelo proprio freio quase nao segura de lado.
                let slide = ((vs.abs() / (vf.abs() + 3.0) - 0.1) / 0.3).clamp(0.0, 1.0);
                if w.rear { grip *= 1.0 + (d.slide_grip - 1.0) * slide; }
                grip *= 1.0 - 0.6 * w.brake;
                let most = grip * load;
                let mut tire = (fwd * along - side * vs * stop).clamp_length_max(most);
                // Com pneu que solta, o motor vem antes de segurar de lado: o veiculo desliza sem morrer.
                if loose > 0.0 && w.drive && w.brake == 0.0 && car.throttle > 0.0 {
                    let a = along.clamp(-most * 0.85, most * 0.85);
                    let b = (most * most - a * a).sqrt();
                    tire = tire.lerp(fwd * a - side * (vs * stop).clamp(-b, b), loose);
                }
                // Quanto do limite do pneu foi pedido. Roda travada tambem arrasta.
                let asked = (vs.abs() * stop).hypot(along) / most.max(1.0);
                let locked = if w.brake > 0.5 { (vf.abs() * 0.5).min(1.0) } else { 0.0 };
                w.seen = Contact { ground: Some(h.entity), at, load, skid: ((asked - 0.8) * 2.0).clamp(0.0, 1.0).max(locked), spin: 0.0 };
                // Um pouco acima do chao: menos inclinacao, mais controle no toque.
                body.apply_force_at_point(tire, at + up * (com - at).dot(up) * 0.6);
                w.spin = if w.brake > 0.5 { w.spin } else { (w.spin + vf / r * DT) % TAU };
            } else if w.drive { w.spin = (w.spin + car.throttle * 20.0 * DT) % TAU; }
            let turned = (w.spin - was + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI;
            w.seen.spin = turned / TAU / DT;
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
        car.slip = if flat.length() > 2.0 { flat.angle_between(ahead * speed.signum()).to_degrees() } else { 0.0 };

        // Controle de estabilidade: passou do angulo permitido, resiste a rodar.
        if d.stability > 0.0 && d.balance == 0.0 && car.contacts >= 2 && speed > 2.0 && flat.length() > 4.0 {
            let (way, heading) = (flat.normalize(), ahead.reject_from(up).normalize_or(ahead));
            let beta = way.cross(heading).dot(up).atan2(way.dot(heading));
            let over = beta.abs() - d.stability.to_radians();
            if over > 0.0 {
                let turning = body.angular_velocity().dot(up);
                body.apply_angular_acceleration(up * (-over * beta.signum() * 40.0 - if turning * beta > 0.0 { turning * 7.0 } else { 0.0 }));
            }
        }

        // Duas rodas: inclina para dentro da curva e fica em pe parada. Deitada de vez (batida), nao levanta sozinha.
        if d.balance > 0.0 && up.y > 0.35 {
            let spin = body.angular_velocity();
            let max = d.balance.to_radians();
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
