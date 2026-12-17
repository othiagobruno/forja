//! Achar caminho. Nao ha malha para gerar antes: cada casa do chao e testada na hora em que a busca passa por ela
//! (raio para achar o chao e o espaco que o corpo ocupa) e fica guardada ate uma parede por perto mudar.
//! Por isso abrir a fase nao custa nada e mexer no cenario vale no passo seguinte.
use crate::{core::NavAgent, *};
use avian3d::{collision::collider::contact_query::intersection_test, prelude::Collider};
use std::{cmp::Ordering, collections::{BinaryHeap, HashSet}};

/// Casas abertas por passo, somando todos os agentes. Mantem 60 quadros por segundo com muita gente andando.
const BUDGET: usize = 1500;
/// Casas que uma busca abre antes de desistir.
const LIMIT: usize = 60_000;
/// Lado dos grupos de paredes, em metros.
const GROUP: f32 = 8.0;

/// Objeto parado que segura o agente ou serve de chao.
struct Wall { shape: Collider, at: Vec3, rot: Quat, size: Vec3, min: Vec3, max: Vec3 }
#[derive(Resource, Default)]
pub struct Ground { walls: HashMap<Entity, Wall>, groups: HashMap<IVec3, Vec<Entity>>, wide: Vec<Entity>, changed: Vec<(Vec3, Vec3)>, version: u32 }
/// O que cada medida de agente ja descobriu do chao.
#[derive(Resource, Default)]
pub struct Fields(HashMap<[u32; 5], Field>);

fn cells(min: Vec3, max: Vec3) -> (IVec3, IVec3) { ((min / GROUP).floor().as_ivec3(), (max / GROUP).floor().as_ivec3()) }
fn each(a: IVec3, b: IVec3) -> impl Iterator<Item = IVec3> { (a.x..=b.x).flat_map(move |x| (a.y..=b.y).flat_map(move |y| (a.z..=b.z).map(move |z| IVec3::new(x, y, z)))) }

impl Ground {
    fn put(&mut self, e: Entity, w: Wall) {
        self.take(e);
        self.forget(w.min, w.max);
        let (a, b) = cells(w.min, w.max);
        let n = (b - a + IVec3::ONE).as_i64vec3().element_product();
        if n > 2000 { self.wide.push(e); } else { for c in each(a, b) { self.groups.entry(c).or_default().push(e); } }
        self.walls.insert(e, w);
    }
    fn take(&mut self, e: Entity) {
        let Some(w) = self.walls.remove(&e) else { return };
        self.wide.retain(|x| *x != e);
        let (a, b) = cells(w.min, w.max);
        if (b - a + IVec3::ONE).as_i64vec3().element_product() <= 2000 { for c in each(a, b) { if let Some(v) = self.groups.get_mut(&c) { v.retain(|x| *x != e); } } }
        self.forget(w.min, w.max);
    }
    /// Anota a area que mudou. As casas guardadas ali sao esquecidas no proximo passo.
    fn forget(&mut self, min: Vec3, max: Vec3) {
        self.version += 1;
        let full = self.changed.len() > 64;
        match self.changed.last_mut() { Some(c) if full => *c = (c.0.min(min), c.1.max(max)), _ => self.changed.push((min, max)) }
    }
    fn near(&self, min: Vec3, max: Vec3) -> impl Iterator<Item = &Wall> {
        let (a, b) = cells(min, max);
        each(a, b).filter_map(|c| self.groups.get(&c)).flatten().chain(&self.wide).map(|e| &self.walls[e]).filter(move |w| w.min.cmple(max).all() && w.max.cmpge(min).all())
    }
    /// Primeiro chao para baixo deste ponto: altura e inclinacao (1 = plano).
    fn floor(&self, from: Vec3, down: f32) -> Option<(f32, f32)> {
        let (d, n) = self.near(from - Vec3::Y * down, from).filter_map(|w| w.shape.cast_ray(w.at, w.rot, from, Vec3::NEG_Y, down, true)).min_by(|a, b| a.0.total_cmp(&b.0))?;
        // Distancia zero: o ponto esta dentro de alguma coisa.
        (d > 1e-4).then_some((from.y - d, n.y))
    }
    /// Cabe um corpo com o pe nesta altura.
    fn fits(&self, s: &Spec, p: Vec3) -> bool {
        let half = Vec3::new(s.radius, s.body / 2.0, s.radius);
        let c = if s.flat { p } else { p + Vec3::Y * (s.lift + s.body / 2.0) };
        !self.near(c - half, c + half).any(|w| intersection_test(&w.shape, w.at, w.rot, &s.shape(), c, Quat::IDENTITY).unwrap_or(false))
    }
    /// Altura do chao que segura um pe neste ponto, vindo da altura `y`.
    fn foot(&self, s: &Spec, x: f32, y: f32, z: f32) -> Option<f32> {
        let rise = s.rise();
        let at = |dx: f32, dz: f32| self.floor(Vec3::new(x + dx, y + rise, z + dz), rise * 2.0).filter(|f| f.1 >= s.steep).map(|f| f.0);
        // Fresta no chao, como entre uma rampa e o patamar: vale o apoio dos dois lados, como um pe de verdade.
        let r = s.radius * 0.5;
        at(0.0, 0.0).or_else(|| [(r, 0.0), (0.0, r)].into_iter().find_map(|(a, b)| Some(at(a, b)?.max(at(-a, -b)?))))
    }
    /// O chao neste ponto, vindo de uma altura parecida. None = nao da para ficar aqui.
    fn stand(&self, s: &Spec, x: f32, y: f32, z: f32) -> Option<Vec3> {
        if s.flat { let p = Vec3::new(x, y, z); return self.fits(s, p).then_some(p); }
        let h = self.foot(s, x, y, z)?;
        let p = Vec3::new(x, h, z);
        self.fits(s, p).then_some(p)
    }
    /// Da para ir em linha reta de um ponto ao outro.
    fn clear(&self, s: &Spec, a: Vec3, b: Vec3) -> bool {
        let n = (s.flatten(b - a).length() / s.cell).ceil().max(1.0) as usize;
        let mut p = a;
        for i in 1..=n {
            let q = a.lerp(b, i as f32 / n as f32);
            match self.stand(s, q.x, if s.flat { q.y } else { p.y }, q.z) { Some(x) => p = x, None => return false }
        }
        s.flat || (p.y - b.y).abs() < s.height
    }
}

/// Medidas do agente, ja prontas para a busca.
#[derive(Clone, Copy, Debug)]
pub struct Spec { radius: f32, height: f32, climb: f32, steep: f32, flat: bool, cell: f32, lift: f32, body: f32, round: bool }
type Cell = (i32, i32, i32);
impl Spec {
    fn new(n: &NavAgent, flat: bool) -> Self {
        let (r, slope) = (n.agent_radius.max(0.05), n.max_slope.clamp(0.0, 85.0).to_radians());
        // O corpo comeca acima do degrau que ele sobe, e acima de onde a rampa encosta nele.
        let lift = n.max_climb.max(r * (1.0 / slope.cos() - 1.0)) + 0.02;
        let round = n.agent_height - lift >= 2.0 * r;
        let lift = if round { lift } else { n.max_climb.max(r * slope.tan()).min(n.agent_height * 0.8) + 0.02 };
        Self { radius: r, height: n.agent_height, climb: n.max_climb, steep: slope.cos() - 0.01, flat, cell: (r * 0.5).clamp(0.08, 1.0), lift, body: if flat { 2.0 * r } else { (n.agent_height - lift).max(0.05) }, round }
    }
    fn key(&self) -> [u32; 5] { [self.radius.to_bits(), self.height.to_bits(), self.climb.to_bits(), self.steep.to_bits(), self.flat as u32] }
    fn shape(&self) -> Collider {
        // Uma folga minima: um corredor da largura exata do agente ainda serve.
        let r = self.radius * 0.97;
        if self.flat { Collider::sphere(r) } else if self.round { Collider::capsule(r, (self.body - 2.0 * r).max(0.01)) } else { Collider::cylinder(r, self.body) }
    }
    /// Quanto o chao pode subir ou descer de uma casa para a outra.
    fn rise(&self) -> f32 { self.climb.max(self.cell * 1.42 * (1.0 - self.steep * self.steep).max(0.0).sqrt() / self.steep.max(0.05)) + 0.15 }
    fn flatten(&self, v: Vec3) -> Vec3 { if self.flat { v.with_z(0.0) } else { v.with_y(0.0) } }
    /// A casa de um ponto. O terceiro numero separa andares.
    fn cell(&self, p: Vec3) -> Cell {
        let i = |v: f32| (v / self.cell).round() as i32;
        if self.flat { (i(p.x), i(p.y), (p.z * 4.0).round() as i32) } else { (i(p.x), i(p.z), (p.y * 4.0).round() as i32) }
    }
    fn point(&self, c: Cell) -> Vec3 {
        let (a, b, c) = (c.0 as f32 * self.cell, c.1 as f32 * self.cell, c.2 as f32 / 4.0);
        if self.flat { Vec3::new(a, b, c) } else { Vec3::new(a, c, b) }
    }
}
/// O que ja se sabe do chao para agentes de uma medida.
struct Field { spec: Spec, seen: HashMap<Cell, Option<Vec3>> }
impl Field {
    /// Esquece so as casas perto do que mudou.
    fn forget(&mut self, min: Vec3, max: Vec3) {
        let s = self.spec;
        let side = s.radius + s.cell;
        let (a, b) = if s.flat { (min - side, max + side) } else { (min - Vec3::new(side, s.height + s.rise(), side), max + Vec3::new(side, s.rise() + 0.5, side)) };
        self.seen.retain(|k, _| { let p = s.point(*k); p.cmplt(a).any() || p.cmpgt(b).any() });
    }
    /// Guarda pela altura de onde se vem, arredondada.
    fn stand(&mut self, g: &Ground, c: Cell) -> Option<Vec3> {
        if let Some(v) = self.seen.get(&c) { return *v; }
        if self.seen.len() > 200_000 { self.seen.clear(); }
        let p = self.spec.point(c);
        let v = g.stand(&self.spec, p.x, p.y, p.z);
        self.seen.insert(c, v);
        v
    }
    /// Casa livre mais perto do ponto, para quem esta encostado na parede.
    fn nearest(&mut self, g: &Ground, p: Vec3, reach: f32) -> Option<(Cell, Vec3)> {
        let (c, n) = (self.spec.cell(p), (reach / self.spec.cell).ceil() as i32);
        let mut best: Option<(f32, Cell, Vec3)> = None;
        for r in 0..=n {
            for x in -r..=r { for y in -r..=r {
                if x.abs().max(y.abs()) != r { continue; }
                let k = (c.0 + x, c.1 + y, c.2);
                let Some(q) = self.stand(g, k) else { continue };
                let d = self.spec.flatten(q - p).length_squared();
                if best.is_none_or(|b| d < b.0) { best = Some((d, self.spec.cell(q), q)); }
            } }
            if best.is_some() && r > 0 { break; }
        }
        best.map(|(_, c, p)| (c, p))
    }
}

struct Open(f32, u32, Cell);
impl PartialEq for Open { fn eq(&self, o: &Self) -> bool { self.cmp(o) == Ordering::Equal } }
impl Eq for Open {}
impl PartialOrd for Open { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }
impl Ord for Open { fn cmp(&self, o: &Self) -> Ordering { o.0.total_cmp(&self.0).then(self.1.cmp(&o.1)) } }
/// Busca que pode durar varios passos.
struct Search { open: BinaryHeap<Open>, came: HashMap<Cell, (Cell, f32, Vec3)>, done: HashSet<Cell>, goal: Cell, end: Vec3, count: u32 }
enum Found { Path(Vec<Vec3>), Nothing, More }
impl Search {
    fn new(start: (Cell, Vec3), goal: (Cell, Vec3), end: Vec3) -> Self {
        Self { open: BinaryHeap::from([Open(0.0, 0, start.0)]), came: HashMap::from([(start.0, (start.0, 0.0, start.1))]), done: HashSet::new(), goal: goal.0, end, count: 0 }
    }
    fn run(&mut self, g: &Ground, f: &mut Field, budget: &mut usize) -> Found {
        let size = f.spec.cell;
        while *budget > 0 {
            let Some(Open(_, _, c)) = self.open.pop() else { return Found::Nothing };
            if !self.done.insert(c) { continue; }
            *budget -= 1;
            if c.0 == self.goal.0 && c.1 == self.goal.1 && (c.2 - self.goal.2).abs() <= 2 {
                let (mut v, mut at) = (vec![self.end], c);
                loop { let (from, _, p) = self.came[&at]; v.push(p); if from == at { break; } at = from; }
                v.reverse();
                return Found::Path(v);
            }
            if self.done.len() > LIMIT { return Found::Nothing; }
            let (_, cost, _) = self.came[&c];
            let mut side = [false; 4];
            for (i, (x, y)) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)].into_iter().enumerate() {
                // Na diagonal os dois lados precisam estar livres: nao corta quina.
                if i >= 4 && !(side[i - 4] && side[(i - 3) % 4]) { continue; }
                let Some(p) = f.stand(g, (c.0 + x, c.1 + y, c.2)) else { continue };
                if i < 4 { side[i] = true; }
                let k = (c.0 + x, c.1 + y, f.spec.cell(p).2);
                let new = cost + if i < 4 { size } else { size * std::f32::consts::SQRT_2 };
                if self.done.contains(&k) || self.came.get(&k).is_some_and(|o| o.1 <= new) { continue; }
                self.came.insert(k, (c, new, p));
                let (dx, dy) = ((k.0 - self.goal.0).abs() as f32, (k.1 - self.goal.1).abs() as f32);
                let left = (dx.max(dy) + 0.414 * dx.min(dy)) * size;
                self.count += 1;
                self.open.push(Open(new + left * 1.1, self.count, k));
            }
        }
        Found::More
    }
}
/// Tira as curvas que nao precisam existir.
fn straighten(g: &Ground, s: &Spec, v: Vec<Vec3>) -> Vec<Vec3> {
    let (mut out, mut i) = (vec![], 0);
    while i + 1 < v.len() {
        // Salta cada vez mais longe enquanto a reta esta livre, e depois acerta o ponto.
        let (mut ok, mut jump) = (i + 1, 2);
        while i + jump < v.len() && g.clear(s, v[i], v[i + jump]) { ok = i + jump; jump *= 2; }
        let mut bad = (i + jump).min(v.len());
        while bad - ok > 1 { let m = (ok + bad) / 2; if g.clear(s, v[i], v[m]) { ok = m; } else { bad = m; } }
        out.push(v[ok]);
        i = ok;
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub enum Goal { Point(Vec3), Object(String) }
#[derive(Component)]
pub struct Agent {
    def: NavAgent, spec: Spec, goal: Option<Goal>, speed: f32, path: Vec<Vec3>, at: usize, search: Option<Search>,
    planned: Option<Vec3>, version: u32, wait: f32, stop: Option<f32>, arrived: bool, failed: bool, mark: (f32, Vec3),
}
impl Agent {
    /// Distancia em que para, diferente da do componente.
    pub fn stop_at(&mut self, m: Option<f32>) { self.stop = m; }
    pub fn pace(&self, v: Option<f32>) -> f32 { v.unwrap_or(self.def.speed) }
    pub fn new(n: &NavAgent, flat: bool) -> Self {
        Self { def: n.clone(), spec: Spec::new(n, flat), goal: n.follow.clone().map(Goal::Object), speed: n.speed, path: vec![], at: 0, search: None, planned: None, version: 0, wait: 0.0, stop: None, arrived: false, failed: false, mark: (0.0, Vec3::ZERO) }
    }
    pub fn go(&mut self, goal: Option<Goal>, speed: Option<f32>) {
        self.speed = speed.unwrap_or(self.def.speed);
        // Repetir o pedido nao recomeca a busca: pode ficar em on_update.
        let same = match (&self.goal, &goal) { (Some(Goal::Point(a)), Some(Goal::Point(b))) => a.distance(*b) < 0.05, (a, b) => a == b };
        if same { return; }
        *self = Self { def: self.def.clone(), spec: self.spec, goal, speed: self.speed, ..Self::new(&self.def, self.spec.flat) };
    }
    /// Valores novos do editor, sem esquecer para onde ia.
    pub fn refit(&mut self, n: &NavAgent) {
        let (goal, follow) = (self.goal.clone(), self.def.follow != n.follow);
        let flat = self.spec.flat;
        *self = Self::new(n, flat);
        if !follow { self.goal = goal; }
    }
    pub fn goal(&self) -> Option<Goal> { self.goal.clone() }
    pub fn going(&self) -> bool { self.goal.is_some() && !self.arrived && !self.failed }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Ground>().init_resource::<Fields>().init_resource::<ShowArea>()
        .add_systems(PostUpdate, notice.after(TransformSystems::Propagate))
        .add_systems(FixedUpdate, run.after(script::run).after(tween::run).run_if(running))
        .add_systems(Update, area.run_if(|s: Res<ShowArea>| s.on || s.made.is_some()));
}
pub fn attach(world: &mut World, e: Entity, n: &NavAgent, c: &core::Components) {
    if world.contains_resource::<EditMode>() { return; }
    world.entity_mut(e).insert(Agent::new(n, c.rigidbody.as_ref().is_some_and(|b| b.lock_2d)));
}

type Still<'a> = (Entity, &'a Collider, &'a GlobalTransform, &'a RigidBody, Has<Sensor>);
type Fresh = Or<(Changed<Collider>, Changed<GlobalTransform>, Changed<RigidBody>, Added<Sensor>)>;
/// Mantem a lista do que esta parado na cena. Vale tambem com a cena montada e parada no editor.
fn notice(mut g: ResMut<Ground>, new: Query<Still, Fresh>, all: Query<(), (With<Collider>, With<RigidBody>)>, mut gone: RemovedComponents<Collider>) {
    for e in gone.read() { if !all.contains(e) { g.take(e); } }
    for (e, c, t, b, sensor) in &new {
        if *b != RigidBody::Static || sensor { g.take(e); continue; }
        let t = t.compute_transform();
        let size = t.scale.abs();
        if g.walls.get(&e).is_some_and(|w| w.at == t.translation && w.rot == t.rotation && w.size == size && std::ptr::addr_eq(&**w.shape.shape(), &**c.shape())) { continue; }
        let mut shape = c.clone();
        shape.set_scale(size, 8);
        let b = shape.aabb(t.translation, t.rotation, 0.0);
        let raw = c.clone();
        g.put(e, Wall { at: t.translation, rot: t.rotation, size, min: b.min, max: b.max, shape: if raw.scale() == size { raw } else { shape } });
    }
}

fn still(v: &mut Option<Mut<LinearVelocity>>, body: Option<RigidBody>, flat: bool) {
    let Some(v) = v else { return };
    let now = v.0;
    v.0 = if flat { now * Vec3::Z } else if body == Some(RigidBody::Dynamic) { now * Vec3::Y } else { Vec3::ZERO };
}
type Body<'a> = (Entity, &'a Obj, &'a mut Agent, &'a mut Transform, Option<&'a RigidBody>, Option<&'a mut LinearVelocity>, Option<&'a mut AngularVelocity>, Option<&'a ColliderAabb>);
pub fn run(mut q: Query<Body>, others: Query<&GlobalTransform>, ix: Res<Index>, (mut g, mut fields): (ResMut<Ground>, ResMut<Fields>), sc: Res<script::Scripts>, time: Res<Time<Fixed>>, mut tick: Local<usize>) {
    let mut order: Vec<(&String, Entity)> = q.iter().filter(|b| b.2.goal.is_some()).map(|b| (&b.1.def.id, b.0)).collect();
    let changed = std::mem::take(&mut g.changed);
    if order.is_empty() { fields.0.clear(); return; }
    for (a, b) in changed { for f in fields.0.values_mut() { f.forget(a, b); } }
    let ground = &*g;
    // Ordem fixa, e cada passo comeca por um agente diferente: mesmo resultado sempre, e ninguem fica para tras.
    order.sort();
    let n = order.len();
    *tick += 1;
    order.rotate_left(*tick % n);
    let order: Vec<Entity> = order.into_iter().map(|o| o.1).collect();
    let dt = time.timestep().as_secs_f32();
    let mut budget = BUDGET;
    let mut events = vec![];
    for (i, e) in order.into_iter().enumerate() {
        let Ok((_, o, mut a, mut t, body, mut vel, spin, aabb)) = q.get_mut(e) else { continue };
        let a = &mut *a;
        let s = a.spec;
        let pos = t.translation;
        // Do centro do objeto ate o pe.
        let foot = if s.flat { 0.0 } else { aabb.map(|b| pos.y - b.min.y).filter(|f| f.is_finite() && *f >= 0.0)
            .unwrap_or_else(|| o.def.components.mesh.as_ref().map_or(0.0, |m| m.size[1] * t.scale.y / 2.0)) };
        let kind = body.copied();
        let target = match a.goal.as_ref().unwrap() {
            Goal::Point(p) => *p,
            Goal::Object(id) => match ix.0.get(id).and_then(|e| others.get(*e).ok()) {
                Some(g) => g.translation(),
                None => { a.go(None, None); events.push((o.def.id.clone(), false)); still(&mut vel, kind, s.flat); continue; }
            },
        };
        let chase = matches!(a.goal, Some(Goal::Object(_)));
        let target = if s.flat { target.with_z(pos.z) } else { target };
        let away = s.flatten(target - pos).length();
        if a.arrived {
            if away <= a.stop.unwrap_or(a.def.stop_distance) * 1.25 + 0.2 { still(&mut vel, kind, s.flat); continue; }
            (a.arrived, a.planned) = (false, None);
        }

        // Pedir caminho: primeiro a reta; so procura se houver algo no meio.
        a.wait -= dt;
        let moved = a.planned.is_none_or(|p| p.distance(target) > 0.3f32.max(away * 0.1));
        if a.search.is_none() && a.wait <= 0.0 && (moved || a.version != ground.version) {
            (a.planned, a.version, a.wait) = (Some(target), ground.version, 0.2);
            let feet = if s.flat { pos } else { ground.floor(pos, foot + 3.0).map_or(pos - Vec3::Y * foot, |f| pos.with_y(f.0)) };
            let end = if s.flat { target } else { ground.floor(target + Vec3::Y * 0.5, 8.0).map_or(target, |f| target.with_y(f.0)) };
            let f = fields.0.entry(s.key()).or_insert_with(|| Field { spec: s, seen: HashMap::new() });
            let reach = s.radius * 2.0 + s.cell;
            match (f.nearest(ground, feet, reach), f.nearest(ground, end, reach + a.stop.unwrap_or(a.def.stop_distance))) {
                (Some(_), Some(_)) if ground.clear(&s, feet, end) => { (a.path, a.at, a.failed) = (vec![end], 0, false); }
                (Some(from), Some(to)) => {
                    // Alvo encostado na parede: o caminho termina na casa livre mais perto dele.
                    let last = if ground.clear(&s, to.1, end) { end } else { to.1 };
                    a.search = Some(Search::new(from, to, last));
                }
                _ => a.search = Some(Search { open: BinaryHeap::new(), came: HashMap::new(), done: HashSet::new(), goal: (0, 0, 0), end, count: 0 }),
            }
        }
        if let Some(mut x) = a.search.take() {
            let f = fields.0.entry(s.key()).or_insert_with(|| Field { spec: s, seen: HashMap::new() });
            let mut mine = (budget / (n - i)).max(50).min(budget);
            let had = mine;
            let r = x.run(ground, f, &mut mine);
            budget -= had - mine;
            match r {
                Found::More => a.search = Some(x),
                Found::Path(v) => { (a.path, a.at, a.failed) = (straighten(ground, &s, v), 0, false); }
                Found::Nothing => {
                    (a.path, a.at) = (vec![], 0);
                    if !std::mem::replace(&mut a.failed, true) { events.push((o.def.id.clone(), false)); }
                    // Quem persegue tenta de novo: o alvo pode descer, ou uma porta abrir.
                    if chase { (a.planned, a.wait) = (None, 1.0); } else { a.goal = None; }
                }
            }
        }

        // Andar.
        while a.at + 1 < a.path.len() && s.flatten(a.path[a.at] - pos).length() < (a.speed * dt * 1.5).max(0.08) { a.at += 1; }
        let Some(next) = a.path.get(a.at).copied() else { still(&mut vel, kind, s.flat); continue };
        let last = a.at + 1 == a.path.len();
        let d = s.flatten(next - pos);
        let left = d.length() + a.path[a.at..].windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
        let stop = a.stop.unwrap_or(a.def.stop_distance).max(0.03);
        if left <= stop || (chase && last && away <= stop) {
            if chase && away > stop * 1.25 + 0.2 && a.search.is_none() { a.planned = None; still(&mut vel, kind, s.flat); continue; }
            (a.path, a.at, a.arrived) = (vec![], 0, chase);
            if !chase { a.goal = None; }
            events.push((o.def.id.clone(), true));
            still(&mut vel, kind, s.flat);
            continue;
        }
        // Preso em alguma coisa que se move: procura de novo.
        a.mark.0 += dt;
        if a.mark.0 > 1.0 { if a.mark.1.distance(pos) < a.speed * 0.15 { (a.planned, a.version) = (None, u32::MAX); } a.mark = (0.0, pos); }

        let dir = d.normalize_or_zero();
        let go = dir * a.speed.min(if last { (left - stop).max(0.0) / dt + 0.02 } else { f32::MAX });
        let here = pos + go * dt;
        // Sem apoio embaixo (uma fresta), segue a altura do caminho.
        let up = if s.flat { 0.0 } else { ground.foot(&s, here.x, pos.y - foot, here.z).unwrap_or(next.y) + foot - pos.y };
        match (body, vel) {
            (Some(RigidBody::Dynamic), Some(mut v)) => {
                v.0 = if s.flat { go.with_z(v.0.z) } else { go.with_y(v.0.y) };
                // Degrau logo a frente: um empurrao para subir.
                if !s.flat && let Some(f) = ground.floor(pos + dir * (s.radius + 0.1) + Vec3::Y * (s.climb + 0.05 - foot), s.climb + 0.02) && f.1 > s.steep && f.0 - (pos.y - foot) > 0.03 { v.0.y = v.0.y.max((2.0 * 9.81 * (f.0 - (pos.y - foot) + 0.05)).sqrt()); }
            }
            (Some(_), Some(mut v)) => v.0 = go.with_y(if s.flat { go.y } else { (up / dt).clamp(-12.0, 12.0) }),
            _ => t.translation = here + Vec3::Y * up.clamp(-12.0 * dt, 12.0 * dt),
        }
        if a.def.turn && !s.flat && dir != Vec3::ZERO {
            let (now, want) = (t.rotation.to_euler(EulerRot::YXZ).0, (-dir.x).atan2(-dir.z));
            let diff = (want - now + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            if diff.abs() > 0.01 { t.rotation = Quat::from_rotation_y(now + diff.clamp(-12.0 * dt, 12.0 * dt)); }
            if let Some(mut v) = spin { v.0 = Vec3::ZERO; }
        }
    }
    sc.shared.lock().unwrap().reached.extend(events);
}

/// Mostra por cima da cena onde os agentes dela conseguem andar.
#[derive(Resource, Default)]
pub struct ShowArea { pub on: bool, /// Ainda calculando.
    pub busy: bool, drawn: Option<Entity>, made: Option<(u32, Vec<(String, Vec3)>)>, work: Vec<(Field, Vec<Cell>)>, tiles: Vec<(Vec3, f32, bool)> }
/// Ate onde a area aparece em volta de cada agente, em metros, e quantas casas no maximo.
const AROUND: f32 = 40.0;
const TILES: usize = 60_000;

fn area(world: &mut World) {
    if !world.resource::<ShowArea>().on {
        if world.resource::<ShowArea>().made.is_some() {
            let old = std::mem::take(&mut *world.resource_mut::<ShowArea>());
            if let Some(e) = old.drawn && let Ok(e) = world.get_entity_mut(e) { e.despawn(); }
        }
        return;
    }
    let agents: Vec<(String, Vec3, Spec)> = { let mut v: Vec<_> = world.query::<(&Obj, &GlobalTransform)>().iter(world).filter_map(|(o, t)| {
        let c = &o.def.components;
        Some((o.def.id.clone(), t.translation(), Spec::new(c.nav_agent.as_ref()?, c.rigidbody.as_ref().is_some_and(|b| b.lock_2d))))
    }).collect(); v.sort_by(|a, b| a.0.cmp(&b.0)); v };
    world.resource_scope(|world, mut show: Mut<ShowArea>| {
        let show = &mut *show;
        let g = world.resource::<Ground>();
        // Andar um pouco nao muda a area; mudar uma parede, sim.
        let stale = show.made.as_ref().is_none_or(|(v, at)| *v != g.version || at.len() != agents.len() || at.iter().zip(&agents).any(|(a, b)| a.0 != b.0 || a.1.distance(b.1) > 4.0));
        if stale {
            show.made = Some((g.version, agents.iter().map(|a| (a.0.clone(), a.1)).collect()));
            show.tiles.clear();
            show.work = agents.iter().filter_map(|(_, p, s)| {
                let mut f = Field { spec: *s, seen: HashMap::new() };
                let feet = if s.flat { *p } else { p.with_y(g.floor(*p + Vec3::Y * 0.1, 20.0)?.0) };
                let start = f.nearest(g, feet, s.radius * 4.0)?.0;
                f.seen.clear();
                Some((f, vec![start]))
            }).collect();
            show.busy = true;
        }
        if !show.busy { return; }
        let mut budget = 2500i32;
        let centers: Vec<Vec3> = agents.iter().map(|a| a.1).collect();
        for (f, todo) in &mut show.work {
            while budget > 0 && show.tiles.len() < TILES && let Some(c) = todo.pop() {
                for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let k = (c.0 + x, c.1 + y, c.2);
                    if f.seen.contains_key(&k) { continue; }
                    budget -= 1;
                    let Some(p) = f.stand(g, k) else { continue };
                    let up = f.spec.cell(p).2;
                    if up != c.2 { if f.seen.contains_key(&(k.0, k.1, up)) { continue; } f.seen.insert((k.0, k.1, up), Some(p)); }
                    if centers.iter().all(|c| c.distance(p) > AROUND) { continue; }
                    show.tiles.push((p, f.spec.cell, f.spec.flat));
                    todo.push((k.0, k.1, up));
                }
            }
        }
        if show.tiles.len() < TILES && show.work.iter().any(|w| !w.1.is_empty()) { return; }
        show.busy = false;
        show.work.clear();
        let mesh = tiles(&show.tiles);
        let h = world.resource_mut::<Assets<Mesh>>().add(mesh);
        let m = world.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial { base_color: Color::srgba(0.18, 0.44, 0.92, 0.45), unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, ..default() });
        if let Some(e) = show.drawn.take() && let Ok(e) = world.get_entity_mut(e) { e.despawn(); }
        show.drawn = Some(world.spawn((Mesh3d(h), MeshMaterial3d(m), bevy::light::NotShadowCaster, bevy::light::NotShadowReceiver)).id());
    });
}
fn tiles(v: &[(Vec3, f32, bool)]) -> Mesh {
    let (mut pos, mut ix) = (vec![], vec![]);
    for (p, s, flat) in v {
        let h = s * 0.5;
        let b = pos.len() as u32;
        for (x, y) in [(-h, -h), (-h, h), (h, h), (h, -h)] { pos.push(if *flat { [p.x + x, p.y + y, p.z + 0.6] } else { [p.x + x, p.y + 0.04, p.z + y] }); }
        ix.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    let n = vec![[0.0, 1.0, 0.0]; pos.len()];
    Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n).with_inserted_indices(bevy::mesh::Indices::U32(ix))
}
