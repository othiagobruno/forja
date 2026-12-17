//! Motorista automatico: dirige um `vehicle` com o volante, o acelerador e o freio de verdade, como um jogador.
//! Vai a um ponto, segue um caminho, persegue e foge. So custa para o carro que tem motorista: uns poucos raios por passo.
use crate::{vehicle::Vehicle, *};
use avian3d::prelude::{Position, Rotation};
use std::collections::VecDeque;

/// Distancia entre os pontos da linha que o carro segue, em metros.
const STEP: f32 = 2.0;
/// Quanto do canto a curva corta, em metros.
const CORNER: f32 = 7.0;
/// Metros entre os centros dos carros quando um persegue o outro e o script nao diz.
pub const GAP: f32 = 7.0;

#[derive(Clone, PartialEq, Debug)]
pub enum Goal { Point(Vec3), Path(Vec<Vec3>), Chase(String, f32), Flee(String), /// A rede de caminhos decide aonde mirar e a que velocidade, a cada passo (paths.rs).
    Guide(Vec3, f32) }

/// Todo carro tem um; sem `goal` ele obedece ao drive() do script.
#[derive(Component, Default)]
pub struct Driver {
    goal: Option<Goal>,
    top: Option<f32>,
    /// Linha que o carro segue: o caminho com as curvas arredondadas, ou o rastro de quem ele persegue.
    line: VecDeque<Vec3>,
    /// Pontos da linha que ja ficaram para tras.
    at: usize,
    lap: bool,
    /// Rumo de fuga e quantos passos faltam para pensar de novo.
    away: Vec3,
    think: u32,
    stuck: u32,
    back: u32,
    /// Ja alcancou o alvo: on_arrive() vem uma vez a cada alcance.
    near: bool,
}
impl Driver {
    pub fn guide(&mut self, aim: Vec3, top: f32) { self.goal = Some(Goal::Guide(aim, top)); }
    pub fn driving(&self) -> bool { self.goal.is_some() }
    /// Repetir o mesmo pedido so troca a velocidade: pode ficar em on_update.
    pub fn go(&mut self, goal: Option<Goal>, top: Option<f32>) {
        if self.goal == goal { self.top = top; return; }
        let mut line = VecDeque::new();
        let mut lap = false;
        if let Some(Goal::Path(p)) = &goal {
            lap = p.len() > 2 && p[0].distance(p[p.len() - 1]) < 1.0;
            line = round(p, lap, STEP, CORNER).into();
        }
        *self = Driver { goal, top, line, lap, at: usize::MAX, ..default() };
    }
}

pub fn plugin(app: &mut App) { app.add_systems(FixedUpdate, steer.after(script::run).before(vehicle::simulate).run_if(running)); }

fn flat(v: Vec3) -> Vec3 { v.with_y(0.0) }

/// Caminho com os cantos arredondados e um ponto a cada `step` metros.
pub fn round(p: &[Vec3], lap: bool, step: f32, corner: f32) -> Vec<Vec3> {
    let n = p.len();
    let mut out = vec![];
    let mut to = |q: Vec3| {
        let Some(&l) = out.last() else { out.push(q); return };
        let l: Vec3 = l;
        let k = (l.distance(q) / step).floor() as usize;
        for i in 1..=k { out.push(l + (q - l).normalize() * step * i as f32); }
    };
    for i in 0..n {
        let (prev, next) = match (i, lap) {
            (0, true) => (p[n - 2], p[1]),
            (0, false) => { to(p[0]); continue }
            (i, false) if i == n - 1 => { to(p[i]); continue }
            _ => (p[i - 1], p[if i == n - 1 { 1 } else { i + 1 }]),
        };
        let d = corner.min(p[i].distance(prev) * 0.45).min(p[i].distance(next) * 0.45);
        let (a, b) = (p[i] + (prev - p[i]).normalize_or_zero() * d, p[i] + (next - p[i]).normalize_or_zero() * d);
        // A volta fecha onde o arco do primeiro ponto comeca.
        if lap && i == n - 1 { to(a); continue }
        for k in 0..=8 { let t = k as f32 / 8.0; to(a.lerp(p[i], t).lerp(p[i].lerp(b, t), t)); }
    }
    out
}

/// Raio da curva que passa por tres pontos, visto de cima.
fn radius(a: Vec3, b: Vec3, c: Vec3) -> f32 {
    let (u, v) = (flat(b - a), flat(c - b));
    let turn = u.angle_between(v);
    if turn.is_nan() || turn < 0.02 { f32::MAX } else { (u.length() + v.length()) * 0.5 / turn }
}

type Cars<'a> = (Entity, &'a Obj, &'a mut Vehicle, &'a mut Driver, &'a Position, &'a Rotation, &'a LinearVelocity);
#[allow(clippy::too_many_arguments)] // sistema do Bevy
pub fn steer(mut cars: Query<Cars>, others: Query<(&GlobalTransform, Option<&LinearVelocity>)>, sensors: Query<(), With<Sensor>>, bodies: Query<(&RigidBody, &Obj)>,
    space: SpatialQuery, index: Res<Index>, gravity: Res<Gravity>, sc: Res<script::Scripts>) {
    let mut events = vec![];
    for (me, obj, mut car, mut drv, pos, rot, vel) in &mut cars {
        if !drv.driving() { continue; }
        let d = drv.bypass_change_detection();
        let (pos, fwd, right) = (pos.0, flat(rot.0 * Vec3::NEG_Z).normalize_or(Vec3::NEG_Z), flat(rot.0 * Vec3::X).normalize_or(Vec3::X));
        let speed = vel.0.dot(fwd);
        let (def, base) = car.shape();
        let mass = obj.def.components.rigidbody.as_ref().map_or(1.0, |b| b.mass).max(1.0);
        let top = d.top.unwrap_or(def.max_speed).clamp(0.0, def.max_speed);
        // Aceleracao que os pneus seguram na curva e no freio, com folga.
        let g = gravity.0.length().max(0.1);
        let (hold, stop) = (def.grip * g * 0.75, (def.grip * g).min(def.brake_force / mass) * 0.55);
        let ahead = 4.0 + speed.max(0.0) * 0.45;
        let mut limit = top;
        let aim;
        let mut done = None;
        let mut target = None;
        match d.goal.clone().expect("tem destino") {
            Goal::Point(p) => {
                let left = flat(p - pos).length();
                aim = p;
                limit = limit.min((2.0 * stop * (left - 1.0).max(0.0)).sqrt());
                if left < 2.5 || (left < 6.0 && flat(p - pos).dot(fwd) < 0.0) { done = Some(true); }
            }
            Goal::Guide(p, v) => (aim, limit) = (p, limit.min(v)),
            Goal::Path(_) => {
                let n = d.line.len();
                // Na primeira vez, entra pelo ponto mais perto; depois so anda para a frente.
                if d.at == usize::MAX { d.at = (0..n).min_by(|a, b| d.line[*a].distance_squared(pos).total_cmp(&d.line[*b].distance_squared(pos))).unwrap_or(0); }
                let get = |i: usize| if d.lap { d.line[i % n] } else { d.line[i.min(n - 1)] };
                let mut at = d.at;
                for i in d.at..d.at + 8 { if flat(get(i) - pos).length_squared() < flat(get(at) - pos).length_squared() { at = i; } }
                d.at = if d.lap { at % n } else { at.min(n - 1) };
                aim = get(d.at + (ahead / STEP).ceil() as usize);
                limit = limit.min(corners(|i| get(d.at + i), if d.lap { n } else { n - d.at }, speed, hold, stop));
                if !d.lap {
                    let left = (n - 1 - d.at) as f32 * STEP;
                    limit = limit.min((2.0 * stop * left).sqrt());
                    if left < STEP { done = Some(true); }
                }
            }
            Goal::Chase(id, gap) => {
                let Some((e, (t, v))) = index.0.get(&id).and_then(|e| Some((*e, others.get(*e).ok()?))) else { done = Some(false); drive(&mut car, 0.0, 0.0, 1.0); finish(d, &mut events, obj, done); continue };
                target = Some(e);
                let (p, v) = (t.translation(), v.map(|v| flat(v.0)).unwrap_or_default());
                // O rastro do alvo mostra o caminho quando ele some atras de um predio.
                if d.line.back().is_none_or(|b| b.distance(p) > STEP) { d.line.push_back(p); if d.line.len() > 400 { d.line.pop_front(); } }
                let left = flat(p - pos).length();
                let seen = clear(&space, &sensors, &bodies, &car, &index, me, Some(e), pos, flat(p - pos), left, true).is_none();
                if seen {
                    d.line.drain(..d.line.len() - 1);
                    aim = p + v * (left / speed.max(8.0)).min(0.6);
                } else {
                    // Segue as marcas a partir da mais perto.
                    let near = (0..d.line.len()).min_by(|a, b| d.line[*a].distance_squared(pos).total_cmp(&d.line[*b].distance_squared(pos))).unwrap_or(0);
                    d.line.drain(..near);
                    let line = &d.line;
                    let get = |i: usize| line[i.min(line.len() - 1)];
                    aim = line[((ahead / STEP).ceil() as usize).min(line.len() - 1)];
                    limit = limit.min(corners(get, d.line.len(), speed, hold, stop));
                }
                // Encosta na velocidade do alvo: perto demais, segura.
                limit = limit.min((v.dot(flat(p - pos).normalize_or_zero()).max(0.0) + (left - gap) * 1.2).max(0.0));
                let near = left < gap + 1.5;
                if near && !d.near { events.push((obj.def.id.clone(), true)); }
                d.near = near || (d.near && left < gap + 6.0);
            }
            Goal::Flee(id) => {
                let Some((t, _)) = index.0.get(&id).and_then(|e| others.get(*e).ok()) else { done = Some(false); drive(&mut car, 0.0, 0.0, 1.0); finish(d, &mut events, obj, done); continue };
                if d.think == 0 {
                    d.think = 12;
                    let from = flat(pos - t.translation()).normalize_or(fwd);
                    // Entre os rumos livres, o que mais afasta sem precisar de meia-volta.
                    let score = |a: f32| {
                        let dir = Quat::from_rotation_y(a.to_radians()) * fwd;
                        let room = clear(&space, &sensors, &bodies, &car, &index, me, None, pos, dir, 45.0, true).unwrap_or(45.0);
                        (dir, room / 45.0 * 1.6 + dir.dot(from) * 0.5 + dir.dot(fwd) * 0.35 + dir.dot(d.away) * 0.35)
                    };
                    d.away = [0.0, 18.0, -18.0, 40.0, -40.0, 65.0, -65.0, 90.0, -90.0].map(score).into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).map_or(fwd, |b| b.0);
                }
                d.think -= 1;
                aim = pos + d.away * ahead.max(8.0);
            }
        }
        if let Some(ok) = done { drive(&mut car, 0.0, 0.0, 1.0); finish(d, &mut events, obj, Some(ok)); continue; }

        // Desvia: se o rumo esta bloqueado, o mais parecido que esteja livre. Na frente de tudo fechado, freia.
        let look = flat(aim - pos);
        let walls = !matches!(d.goal, Some(Goal::Path(_)));
        let guided = matches!(d.goal, Some(Goal::Guide(..)));
        let reach = (5.0 + speed.max(0.0) * 0.8).min(look.length().max(5.0));
        let mut way = look.normalize_or(fwd);
        if !guided && way.dot(fwd) > -0.2 && let Some(first) = clear(&space, &sensors, &bodies, &car, &index, me, target, pos, way, reach, walls) {
            let mut best = (way, first);
            for a in [14.0f32, -14.0, 28.0, -28.0, 45.0, -45.0, 70.0, -70.0] {
                let dir = Quat::from_rotation_y(a.to_radians()) * look.normalize_or(fwd);
                let room = clear(&space, &sensors, &bodies, &car, &index, me, target, pos, dir, reach, walls).unwrap_or(reach);
                if room > best.1 + 0.5 { best = (dir, room); }
                if room >= reach { break; }
            }
            way = best.0;
            limit = limit.min((2.0 * stop * (best.1 - 3.5).max(0.0)).sqrt().max(2.0));
        }

        // Volante: o arco que leva o carro ao ponto de mira.
        let side = way.dot(right);
        let behind = way.dot(fwd) < 0.0;
        let dist = look.length().clamp(4.0, ahead.max(4.0));
        let bend = if behind { side.signum() } else { 2.0 * side / dist };
        // So vai tao rapido quanto os pneus seguram neste arco.
        if bend.abs() > 0.01 { limit = limit.min((hold * 1.3 / bend.abs()).sqrt().max(4.0)); }
        let lock = def.max_steer.to_radians() / (1.0 + 1.5 * (speed.abs() / def.max_speed).min(1.0));
        let mut turn = ((base * bend).atan() / lock).clamp(-1.0, 1.0);

        let over = speed - limit;
        let (mut gas, mut brake) = if over < 0.0 { ((-over * 0.5).clamp(0.15, 1.0), 0.0) } else { (0.0, if guided { over * 0.7 } else { (over - 0.5) * 0.25 }.clamp(0.0, 1.0)) };
        if limit < 0.3 && speed.abs() < 1.0 { (gas, brake) = (0.0, 1.0); }
        // Preso: da re virando para o outro lado e tenta de novo.
        d.stuck = if gas > 0.1 && speed.abs() < 0.6 { d.stuck + 1 } else { 0 };
        if d.stuck > 50 { (d.back, d.stuck) = (75, 0); }
        if d.back > 0 { d.back -= 1; (gas, brake, turn) = (-0.8, 0.0, -turn.signum() * 0.8); }
        drive(&mut car, gas, turn, brake);
    }
    if !events.is_empty() { sc.shared.lock().unwrap().reached.extend(events); }
}

fn drive(car: &mut Vehicle, gas: f32, turn: f32, brake: f32) { (car.throttle, car.steer, car.brake) = (gas, turn, brake); }
fn finish(d: &mut Driver, events: &mut Vec<(String, bool)>, obj: &Obj, ok: Option<bool>) {
    *d = Driver::default();
    events.push((obj.def.id.clone(), ok == Some(true)));
}

/// Velocidade que cabe agora para chegar em cada curva da frente ja na velocidade dela.
fn corners(get: impl Fn(usize) -> Vec3, n: usize, speed: f32, hold: f32, stop: f32) -> f32 {
    let far = (((speed * speed / (2.0 * stop) + 12.0) / STEP) as usize).min(n.saturating_sub(3)).min(60);
    (0..far).map(|i| { let r = radius(get(i), get(i + 1), get(i + 2)); if r == f32::MAX { f32::MAX } else { (hold * r + 2.0 * stop * i as f32 * STEP).sqrt() } }).fold(f32::MAX, f32::min)
}

/// Distancia ate o primeiro obstaculo neste rumo, com a largura do carro; None = livre.
/// `walls` false so ve o que se mexe: quem segue um caminho confia nele.
#[allow(clippy::too_many_arguments)]
fn clear(space: &SpatialQuery, sensors: &Query<(), With<Sensor>>, bodies: &Query<(&RigidBody, &Obj)>, car: &Vehicle, index: &Index, me: Entity, target: Option<Entity>, pos: Vec3, dir: Vec3, max: f32, walls: bool) -> Option<f32> {
    let d = Dir3::new(flat(dir)).ok()?;
    let filter = SpatialQueryFilter::from_excluded_entities(std::iter::once(me).chain(target).chain(car.parts(index)));
    let side = d.cross(Vec3::Y) * 0.9;
    [side, -side].into_iter().filter_map(|o| {
        let h = space.cast_ray_predicate(pos + o + Vec3::Y * 0.2, d, max, true, &filter, &|e| !sensors.contains(e) && match bodies.get(e) {
            // Caixa leve nao e obstaculo: o carro passa por cima.
            Ok((RigidBody::Dynamic, o)) => o.def.components.rigidbody.as_ref().is_none_or(|b| b.mass > 60.0),
            Ok((b, _)) => walls || *b != RigidBody::Static,
            Err(_) => walls,
        })?;
        // Rampa nao e parede.
        (h.normal.y < 0.5).then_some(h.distance)
    }).min_by(f32::total_cmp)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Canto reto vira um arco, sem pontos duplicados; volta fechada emenda no comeco.
    #[test]
    fn corners_are_rounded() {
        let p = [Vec3::ZERO, Vec3::new(0.0, 0.0, -40.0), Vec3::new(40.0, 0.0, -40.0)];
        let l = round(&p, false, STEP, CORNER);
        assert!(l.windows(2).all(|w| (w[0].distance(w[1]) - STEP).abs() < 0.01), "{l:?}");
        assert!(l.iter().all(|q| q.distance(p[1]) > 2.0), "passou pelo canto");
        assert!(l.windows(3).all(|w| radius(w[0], w[1], w[2]) > 3.0));
        let v = corners(|i| l[i.min(l.len() - 1)], l.len(), 20.0, 9.0, 8.0);
        assert!(v > 18.0 && v < 30.0, "longe da curva ainda pode correr: {v}");
    }
}
