//! Dar vida a qualquer objeto: seguir caminho, perseguir, fugir e passear com o mesmo comando.
//! Carro (`vehicle`) dirige (driver.rs), personagem (`nav_agent`) anda desviando das paredes (nav.rs), e o resto
//! (passaro, drone, peixe, plataforma, bola) se move por aqui. So custa para quem esta em movimento.
use crate::{driver::{self, Driver}, *};
use avian3d::prelude::{GravityScale, LockedAxes};

const DT: f32 = 1.0 / 60.0;
/// Longe assim de quem assusta, para de fugir.
const SAFE: f32 = 25.0;

#[derive(Clone, PartialEq, Debug)]
pub enum Goal { Point(Vec3), Path(Vec<Vec3>), Chase(String, Option<f32>), Flee(String), Wander(f32) }

/// Existe so enquanto o objeto cumpre um pedido.
#[derive(Component)]
pub struct Mover {
    goal: Goal,
    speed: Option<f32>,
    line: Vec<Vec3>,
    at: usize,
    lap: bool,
    vel: Vec3,
    /// Centro do passeio, proximo ponto dele e segundos parado.
    home: Option<Vec3>,
    spot: Option<Vec3>,
    wait: f32,
    yaw: Option<f32>,
    bank: f32,
    near: bool,
}

pub fn plugin(app: &mut App) { app.add_systems(FixedUpdate, run.after(script::run).before(nav::run).before(driver::steer).run_if(running)); }

/// Entrega o pedido a quem sabe cumprir. Repetir o mesmo pedido nao recomeca.
pub fn order(world: &mut World, e: Entity, goal: Goal, speed: Option<f32>) {
    paths::stop(world, e);
    let wander = matches!(goal, Goal::Wander(_));
    if world.get::<Driver>(e).is_some() && !wander {
        world.entity_mut(e).remove::<Mover>();
        let g = match goal { Goal::Point(p) => driver::Goal::Point(p), Goal::Path(p) => driver::Goal::Path(p), Goal::Chase(id, m) => driver::Goal::Chase(id, m.unwrap_or(driver::GAP)), Goal::Flee(id) => driver::Goal::Flee(id), Goal::Wander(_) => return };
        if let Some(mut d) = world.get_mut::<Driver>(e) { d.bypass_change_detection().go(Some(g), speed); }
        return;
    }
    if world.get::<nav::Agent>(e).is_some() && matches!(goal, Goal::Point(_) | Goal::Chase(..)) {
        world.entity_mut(e).remove::<Mover>();
        let (g, stop) = match goal { Goal::Point(p) => (nav::Goal::Point(p), None), Goal::Chase(id, m) => (nav::Goal::Object(id), m), _ => return };
        if let Some(mut a) = world.get_mut::<nav::Agent>(e) { a.go(Some(g), speed); a.stop_at(stop); }
        return;
    }
    if let Some(mut m) = world.get_mut::<Mover>(e) && m.goal == goal { m.bypass_change_detection().speed = speed; return; }
    // Quem ja vinha voando nao perde o embalo ao trocar de pedido.
    let old = world.get::<Mover>(e).map(|m| (m.vel, m.yaw, m.bank)).unwrap_or_default();
    let walks = world.get::<nav::Agent>(e).is_some();
    let v = speed.unwrap_or(SPEED);
    let (mut line, mut lap) = (vec![], false);
    if let Goal::Path(p) = &goal {
        lap = p.len() > 2 && p[0].distance(p[p.len() - 1]) < 0.5;
        line = if walks { p.clone() } else { driver::round(p, lap, (v * 0.08).clamp(0.1, 2.0), (v * 0.6).clamp(0.3, 7.0)) };
    }
    world.entity_mut(e).insert(Mover { goal, speed, line, at: usize::MAX, lap, vel: old.0, home: None, spot: None, wait: 0.0, yaw: old.1, bank: old.2, near: false });
}
/// Metros por segundo de quem nao tem velocidade propria.
const SPEED: f32 = 5.0;

/// Para onde estiver. Devolve se estava cumprindo um pedido.
pub fn stop(world: &mut World, e: Entity) {
    paths::stop(world, e);
    if world.entity_mut(e).take::<Mover>().is_none() { return; }
    let falls = world.get::<RigidBody>(e).is_some_and(|b| b.is_dynamic());
    if let Some(mut v) = world.get_mut::<LinearVelocity>(e) { v.0 = if falls { v.0 * Vec3::Y } else { Vec3::ZERO }; }
}

type Body<'a> = (Entity, &'a Obj, &'a mut Mover, &'a mut Transform, Option<&'a RigidBody>, Option<&'a mut LinearVelocity>, Option<&'a mut nav::Agent>, Option<&'a mut Driver>, Option<&'a GravityScale>, Option<&'a LockedAxes>, Option<&'a ChildOf>);
#[allow(clippy::too_many_arguments)] // sistema do Bevy
fn run(mut cmd: Commands, mut q: Query<Body>, others: Query<&GlobalTransform>, speeds: Query<&LinearVelocity, Without<Mover>>, index: Res<Index>, sc: Res<script::Scripts>, space: SpatialQuery, sensors: Query<(), With<Sensor>>, gravity: Res<Gravity>) {
    if q.is_empty() { return; }
    let mut s = sc.shared.lock().unwrap();
    let mut events = vec![];
    for (me, o, mut m, mut t, body, vel, agent, car, scale, lock, up) in &mut q {
        let m = m.bypass_change_detection();
        let id = &o.def.id;
        let parent = up.and_then(|u| others.get(u.parent()).ok()).map(|g| g.affine());
        let pos = parent.map_or(t.translation, |p| p.transform_point3(t.translation));
        let home = *m.home.get_or_insert(pos);
        let find = |id: &str| index.0.get(id).and_then(|e| others.get(*e).ok().map(|g| (*e, g.translation())));
        // Ponto sorteado do passeio; quem voa tambem muda de altura.
        let mut spot = |r: f32, high: f32| {
            let (a, d, h) = (s.random() * std::f32::consts::TAU, s.random().sqrt() * r, s.random() - 0.5);
            home + Vec3::new(a.cos() * d, h * high, a.sin() * d)
        };

        // Carro so passeia por aqui: o resto e do motorista.
        if let (Some(mut c), Goal::Wander(r)) = (car, &m.goal) {
            if !c.driving() { c.go(Some(driver::Goal::Point(spot(*r, 0.0))), Some(m.speed.unwrap_or(8.0))); }
            continue;
        }
        if let Some(mut a) = agent {
            let v = m.speed;
            match &m.goal {
                Goal::Path(_) => {
                    let n = m.line.len();
                    if m.at == usize::MAX { m.at = (0..n).min_by(|a, b| m.line[*a].distance_squared(pos).total_cmp(&m.line[*b].distance_squared(pos))).unwrap_or(0); }
                    let p = m.line[m.at];
                    let last = m.at + 1 >= n;
                    // Passa pelo canto sem parar nele.
                    if (last && !m.lap) || (p - pos).with_y(0.0).length() > a.pace(v) * 0.2 + 0.3 { a.go(Some(nav::Goal::Point(p)), v); a.stop_at(None); }
                    else { m.at = if last { 1 } else { m.at + 1 }; a.go(Some(nav::Goal::Point(m.line[m.at])), v); a.stop_at(None); }
                    if last && !m.lap { cmd.entity(me).try_remove::<Mover>(); }
                }
                Goal::Flee(who) => {
                    let Some((_, p)) = find(who) else { events.push((id.clone(), false)); a.go(None, None); cmd.entity(me).try_remove::<Mover>(); continue };
                    m.wait -= DT;
                    if m.wait > 0.0 { continue; }
                    m.wait = 0.3;
                    let off = (pos - p).with_y(0.0);
                    if off.length() > SAFE { a.go(None, None); continue; }
                    let off = off.normalize_or(Vec3::X);
                    let keep = m.vel;
                    let best = [0.0f32, 25.0, -25.0, 50.0, -50.0, 80.0, -80.0, 115.0, -115.0].map(|g| {
                        let d = Quat::from_rotation_y(g.to_radians()) * off;
                        let room = free(&space, &sensors, &[me], pos, d, 9.0);
                        (d, room, room / 9.0 * 1.5 + d.dot(off) + d.dot(keep) * 0.4)
                    }).into_iter().max_by(|a, b| a.2.total_cmp(&b.2)).expect("fixed list");
                    m.vel = best.0;
                    a.go(Some(nav::Goal::Point(pos + best.0 * (best.1 - 0.6).max(0.5))), v);
                    a.stop_at(None);
                }
                Goal::Wander(r) => if a.goal().is_none() {
                    m.wait -= DT;
                    if m.wait <= 0.0 { a.go(Some(nav::Goal::Point(spot(*r, 0.0))), v); a.stop_at(None); m.wait = 0.5 + (pos.x * 7.3 + pos.z * 3.1).sin().abs() * 1.5; }
                },
                Goal::Point(_) | Goal::Chase(..) => { cmd.entity(me).try_remove::<Mover>(); }
            }
            continue;
        }

        // Voar, nadar, deslizar ou rolar.
        let v = m.speed.unwrap_or(SPEED).max(0.0);
        let acc = v * 2.5;
        let rolls = body.is_some_and(|b| b.is_dynamic()) && scale.map_or(1.0, |g| g.0) != 0.0 && gravity.0 != Vec3::ZERO;
        let flat = o.def.components.rigidbody.as_ref().is_some_and(|b| b.lock_2d) || o.def.components.sprite.is_some();
        // No chao o objeto so escolhe para onde rolar; em 2D, o plano da tela.
        let keep = |v: Vec3| if flat { v.with_z(0.0) } else if rolls { v.with_y(0.0) } else { v };
        let mut skip = vec![me];
        let mut done = None;
        let mut want = Vec3::ZERO;
        let brake = |left: f32| v.min((2.0 * acc * left.max(0.0)).sqrt());
        match &m.goal {
            Goal::Point(p) => {
                let d = keep(*p - pos);
                want = d.normalize_or_zero() * brake(d.length());
                if d.length() < (v * DT * 1.5).max(0.05) { done = Some(true); }
            }
            Goal::Path(_) => {
                let n = m.line.len();
                if n < 2 { done = Some(true); } else {
                    let step = m.line[0].distance(m.line[1]).max(0.05);
                    let get = |i: usize| if m.lap { m.line[i % n] } else { m.line[i.min(n - 1)] };
                    if m.at == usize::MAX { m.at = (0..n).min_by(|a, b| m.line[*a].distance_squared(pos).total_cmp(&m.line[*b].distance_squared(pos))).unwrap_or(0); }
                    let mut at = m.at;
                    for i in m.at..m.at + 8 { if keep(get(i) - pos).length_squared() <= keep(get(at) - pos).length_squared() { at = i; } }
                    m.at = if m.lap { at % n } else { at.min(n - 1) };
                    let d = keep(get(m.at + ((v * 0.3) / step).ceil() as usize + 1) - pos);
                    let left = if m.lap { f32::MAX } else { keep(get(n - 1) - pos).length().max((n - 1 - m.at) as f32 * step) };
                    want = d.normalize_or_zero() * if m.lap { v } else { brake(left) };
                    if left < (v * DT * 1.5).max(0.05) || (!m.lap && m.at == n - 1 && left < step) { done = Some(true); }
                }
            }
            Goal::Chase(who, gap) => match find(who) {
                None => done = Some(false),
                Some((e, p)) => {
                    skip.push(e);
                    let gap = gap.unwrap_or(1.5);
                    let d = keep(p - pos);
                    let pull = (d.length() - gap) * 2.5;
                    let theirs = speeds.get(e).map(|v| keep(v.0)).unwrap_or_default();
                    want = (d.normalize_or_zero() * pull + theirs).clamp_length_max(v);
                    let near = d.length() < gap + 0.5;
                    if near && !m.near { events.push((id.clone(), true)); }
                    m.near = near || (m.near && d.length() < gap + 2.0);
                }
            },
            Goal::Flee(who) => match find(who) {
                None => done = Some(false),
                // Foge para longe e um pouco para cima, como passaro assustado.
                Some((_, p)) => { let d = keep(pos - p); if d.length() < SAFE { want = keep(d.with_y(d.y.abs() * 0.4 + d.length() * 0.15)).normalize_or(m.vel.normalize_or(Vec3::X)) * v; } }
            },
            Goal::Wander(r) => {
                let far = |p: Vec3| keep(p - pos).length() > v * 0.5 + 0.2;
                // Ponto que nao da para alcancar e trocado depois de um tempo.
                m.wait += DT;
                if !m.spot.is_some_and(far) || m.wait > 2.0 * r / v.max(0.1) + 2.0 { (m.spot, m.wait) = (Some(spot(*r, if flat { *r * 2.0 } else { r * 0.5 })), 0.0); }
                want = keep(m.spot.unwrap_or(home) - pos).normalize_or_zero() * v;
            }
        }
        if let Some(ok) = done {
            events.push((id.clone(), ok));
            if let Some(mut x) = vel { x.0 = if rolls { x.0 * Vec3::Y } else { Vec3::ZERO }; }
            cmd.entity(me).try_remove::<Mover>();
            continue;
        }
        // Desvia do que esta na frente: para os lados, e por cima quando voa. Quem tem caminho confia nele.
        if want != Vec3::ZERO && !flat && !matches!(m.goal, Goal::Path(_)) {
            let reach = (v * 0.9 + 0.8).min(match &m.goal { Goal::Point(p) => p.distance(pos), _ => f32::MAX });
            let d = want.normalize();
            let first = free(&space, &sensors, &skip, pos, d, reach);
            if first < reach {
                let side = d.cross(Vec3::Y).normalize_or(Vec3::X);
                let mut best = (d, first);
                let turns = [30.0f32, -30.0, 60.0, -60.0, 95.0, -95.0].map(|g| Quat::from_rotation_y(g.to_radians()) * d);
                let climb = [35.0f32, 70.0].map(|g| Quat::from_axis_angle(side, g.to_radians()) * d);
                for c in turns.iter().take(2).chain(climb.iter().filter(|_| !rolls)).chain(turns.iter().skip(2)) {
                    let room = free(&space, &sensors, &skip, pos, *c, reach);
                    if room > best.1 + 0.2 { best = (*c, room); }
                    if room >= reach { break; }
                }
                want = best.0 * v;
            }
        }
        let now = match &vel { Some(x) if rolls => keep(x.0), _ => m.vel };
        m.vel = now + (want - now).clamp_length_max(acc * DT);
        match (body, vel) {
            (Some(_), Some(mut x)) => x.0 = if rolls { m.vel.with_y(x.0.y) } else { m.vel },
            _ => { let p = pos + m.vel * DT; t.translation = parent.map_or(p, |g| g.inverse().transform_point3(p)); }
        }
        // A frente (-Z) acompanha o rumo, com o bico subindo e descendo e a inclinacao da curva. Bola que rola gira sozinha.
        let free_spin = rolls && !lock.is_some_and(|l| l.is_rotation_x_locked() && l.is_rotation_z_locked());
        if flat || free_spin || m.vel.with_y(0.0).length() < 0.2 { continue; }
        let aim = (-m.vel.x).atan2(-m.vel.z);
        let old = *m.yaw.get_or_insert_with(|| t.rotation.to_euler(EulerRot::YXZ).0);
        let k = 1.0 - (-9.0 * DT).exp();
        let turn = ((aim - old + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI) * k;
        m.yaw = Some(old + turn);
        let lean = if rolls { 0.0 } else { (turn / DT * m.vel.length() / 9.8).atan().clamp(-0.9, 0.9) };
        m.bank += (lean - m.bank) * (1.0 - (-5.0 * DT).exp());
        let pitch = if rolls { 0.0 } else { (m.vel.y.atan2(m.vel.with_y(0.0).length()) * 0.7).clamp(-0.8, 0.8) };
        let r = Quat::from_euler(EulerRot::YXZ, old + turn, pitch, m.bank);
        t.rotation = parent.map_or(r, |g| g.to_scale_rotation_translation().1.inverse() * r);
    }
    s.reached.extend(events);
}

/// Metros livres neste rumo.
fn free(space: &SpatialQuery, sensors: &Query<(), With<Sensor>>, skip: &[Entity], from: Vec3, dir: Vec3, max: f32) -> f32 {
    let Ok(d) = Dir3::new(dir) else { return max };
    space.cast_ray_predicate(from, d, max, true, &SpatialQueryFilter::from_excluded_entities(skip.iter().copied()), &|e| !sensors.contains(e)).map_or(max, |h| h.distance)
}
