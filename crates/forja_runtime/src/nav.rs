//! Achar caminho. Nao ha malha para gerar antes: cada casa do chao e testada na hora em que a busca passa por ela
//! (raio para achar o chao e o espaco que o corpo ocupa) e fica guardada ate uma parede por perto mudar.
//! Por isso abrir a fase nao custa nada e mexer no cenario vale no passo seguinte.
use crate::{core::NavAgent, *};
use avian3d::{collision::collider::contact_query::intersection_test, prelude::Collider};
use bevy::platform::collections::{HashMap, HashSet};
use std::{cmp::Ordering, collections::BinaryHeap, sync::atomic::{AtomicUsize, Ordering::Relaxed}};

/// Casas abertas por passo, somando todos os agentes. Mantem 60 quadros por segundo com muita gente andando.
const BUDGET: usize = 1500;
/// Casas que uma busca abre antes de desistir.
const LIMIT: usize = 60_000;
/// Casas pequenas abertas antes de tentar com as grandes, quando o alvo esta perto mas a volta pode ser longa.
const SMALL: usize = 12_000;
/// Casas vistas a partir do alvo para saber se ele esta num lugar fechado (em cima de uma pedra, atras de um muro).
const CLOSED: usize = 6_000;
/// Agentes que comecam a procurar caminho no mesmo passo. Os outros ficam para os passos seguintes.
const STARTS: usize = 4;
/// Lado dos grupos de paredes, em metros.
const GROUP: f32 = 8.0;

/// Objeto parado que segura o agente ou serve de chao.
struct Wall { shape: Collider, at: Vec3, rot: Quat, size: Vec3, min: Vec3, max: Vec3, land: bool }
/// Relevo (terrain): a altura e a inclinacao saem direto da grade, sem raio nem teste de corpo. Vale para o terreno
/// em pe (pode girar em volta do eixo Y).
impl Wall {
    fn grid(&self) -> &avian3d::parry::shape::HeightField { self.shape.shape_scaled().as_heightfield().expect("only with land") }
    /// Altura e normal do relevo neste ponto. None = fora do terreno.
    fn height(&self, x: f32, z: f32) -> Option<(f32, Vec3)> {
        let g = self.grid();
        let p = self.rot.inverse() * (Vec3::new(x, self.at.y, z) - self.at);
        let (i, j) = g.cell_at_point(p)?;
        let (h, k) = (g.heights(), g.scale());
        let (u, v) = ((p.x / k.x + 0.5) / g.unit_cell_width() - j as f32, (p.z / k.z + 0.5) / g.unit_cell_height() - i as f32);
        // Os mesmos dois triangulos da colisao, divididos na diagonal.
        let (b, c) = (h[(i, j + 1)], h[(i + 1, j)]);
        let (y, dx, dz) = if u + v <= 1.0 { let a = h[(i, j)]; (a + u * (b - a) + v * (c - a), b - a, c - a) }
            else { let d = h[(i + 1, j + 1)]; (d + (1.0 - u) * (c - d) + (1.0 - v) * (b - d), d - c, d - b) };
        let n = Vec3::new(-dx * k.y / g.cell_width(), 1.0, -dz * k.y / g.cell_height()).normalize();
        Some((y * k.y + self.at.y, self.rot * n))
    }
    /// First face of this body below `from`, up to `down` meters: how far it is and where it faces. 0 = the point is inside.
    fn under(&self, from: Vec3, down: f32) -> Option<(f32, Vec3)> {
        if self.land { return self.height(from.x, from.z).map(|(y, n)| (from.y - y, n)).filter(|h| (0.0..=down).contains(&h.0)); }
        self.shape.cast_ray(self.at, self.rot, from, Vec3::NEG_Y, down, true)
    }
    /// Nenhuma encosta ingreme demais a menos de `r` deste ponto.
    fn gentle(&self, x: f32, z: f32, r: f32, steep: f32) -> bool {
        let g = self.grid();
        let p = self.rot.inverse() * (Vec3::new(x, self.at.y, z) - self.at);
        let (h, k, most) = (g.heights(), g.scale(), 1.0 / (steep * steep).max(1e-4) - 1.0);
        let ((i0, j0), (i1, j1)) = (g.closest_cell_at_point(p - Vec3::new(r, 0.0, r)), g.closest_cell_at_point(p + Vec3::new(r, 0.0, r)));
        let (kx, kz) = (k.y / g.cell_width(), k.y / g.cell_height());
        let ok = |dx: f32, dz: f32| (dx * kx).powi(2) + (dz * kz).powi(2) <= most;
        (i0..=i1).all(|i| (j0..=j1).all(|j| {
            let (a, b, c, d) = (h[(i, j)], h[(i, j + 1)], h[(i + 1, j)], h[(i + 1, j + 1)]);
            ok(b - a, c - a) && ok(d - c, d - b)
        }))
    }
    /// O corpo com centro em `c` encosta no relevo. O teste pronto do parry nao sabe ler relevo: aqui vai triangulo
    /// por triangulo, so os que ficam embaixo do corpo.
    fn touches(&self, shape: &Collider, c: Vec3, half: Vec3) -> bool {
        use avian3d::parry::{math::Pose, query::intersection_test};
        let g = self.grid();
        let p = self.rot.inverse() * (c - self.at);
        let ((i0, j0), (i1, j1)) = (g.closest_cell_at_point(p - half), g.closest_cell_at_point(p + half));
        let (body, at) = (&**shape.shape_scaled(), Pose::from_translation(p));
        (i0..=i1).any(|i| (j0..=j1).any(|j| { let t = g.triangles_at(i, j); [t.0, t.1].into_iter().flatten().any(|t|
            t.a.y.max(t.b.y).max(t.c.y) > p.y - half.y && intersection_test(&Pose::IDENTITY, &t, &at, body).is_ok_and(|x| x.intersecting)) }))
    }
}
#[derive(Resource, Default)]
pub struct Ground { walls: HashMap<Entity, Wall>, groups: HashMap<IVec3, Vec<Entity>>, wide: Vec<Entity>, lands: Vec<Entity>, changed: Vec<(Vec3, Vec3)>, version: u32,
    /// Testes de chao e de corpo feitos desde a ultima conta: e o que custa de verdade numa busca.
    work: AtomicUsize }
/// O que cada medida de agente ja descobriu do chao.
#[derive(Resource, Default)]
pub struct Fields(HashMap<[u32; 5], Field>);

/// What stands still over an area, to put thousands of things on the ground in one go (`scatter`).
pub(crate) struct Area<'a> {
    /// What can have things on it, and the rest.
    ground: Vec<&'a Wall>,
    others: Vec<&'a Wall>,
    /// Where there is none of `ground`, anything is ground.
    any: bool,
}
/// What stands on the ground keeps its place clear up to this many meters: a house, a stone, a road. A bridge or a treetop
/// above it does not.
const CLEAR: f32 = 3.0;
impl Area<'_> {
    /// Height of the ground below this point, up to `down` meters, and where it faces. None = no ground, or something on it.
    pub(crate) fn at(&self, from: Vec3, down: f32) -> Option<(f32, Vec3)> {
        let over = |w: &&&Wall| (w.min.x..=w.max.x).contains(&from.x) && (w.min.z..=w.max.z).contains(&from.z);
        // A body around the starting point (an invisible wall, the box of a level) is not a ground.
        let first = |list: &[&Wall]| list.iter().filter(over).filter_map(|w| w.under(from, down)).filter(|h| h.0 > 1e-4).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(d, n)| (from.y - d, n));
        let Some((y, n)) = first(&self.ground) else { return if self.any { first(&self.others) } else { None } };
        let top = Vec3::new(from.x, y + CLEAR, from.z);
        (!self.others.iter().filter(over).any(|w| w.under(top, CLEAR - 0.01).is_some())).then_some((y, n))
    }
}

fn cells(min: Vec3, max: Vec3) -> (IVec3, IVec3) { ((min / GROUP).floor().as_ivec3(), (max / GROUP).floor().as_ivec3()) }
fn each(a: IVec3, b: IVec3) -> impl Iterator<Item = IVec3> { (a.x..=b.x).flat_map(move |x| (a.y..=b.y).flat_map(move |y| (a.z..=b.z).map(move |z| IVec3::new(x, y, z)))) }

impl Ground {
    /// O trabalho feito desde a ultima conta, na mesma medida de BUDGET (uma casa nova = ate 8 testes).
    fn spent(&self) -> usize { self.work.swap(0, Relaxed) / 8 }
    fn put(&mut self, e: Entity, w: Wall) {
        self.take(e);
        self.forget(w.min, w.max);
        let (a, b) = cells(w.min, w.max);
        let n = (b - a + IVec3::ONE).as_i64vec3().element_product();
        if n > 2000 { self.wide.push(e); } else { for c in each(a, b) { self.groups.entry(c).or_default().push(e); } }
        if w.land { self.lands.push(e); }
        self.walls.insert(e, w);
    }
    fn take(&mut self, e: Entity) {
        let Some(w) = self.walls.remove(&e) else { return };
        self.wide.retain(|x| *x != e);
        self.lands.retain(|x| *x != e);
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
    /// Changes every time something still enters, leaves or is put somewhere else.
    pub(crate) fn version(&self) -> u32 { self.version }
    fn inside(&self, min: Vec3, max: Vec3) -> impl Iterator<Item = (Entity, &Wall)> {
        self.walls.iter().filter(move |(_, w)| w.min.cmple(max).all() && w.max.cmpge(min).all()).map(|(e, w)| (*e, w))
    }
    /// A number that stays the same while the ground of this box does (`only` as in `area`). `all` also counts what stands on
    /// the ground. `skip` = an object that does not count.
    pub(crate) fn mark(&self, min: Vec3, max: Vec3, only: Option<&dyn Fn(Entity) -> bool>, skip: Entity, all: bool) -> u64 {
        use std::hash::{Hash, Hasher};
        let all = all || (only.is_none() && !self.inside(min, max).any(|(_, w)| w.land));
        // Added up: the order they come in does not matter.
        self.inside(min, max).filter(|(e, w)| *e != skip && (all || only.map_or(w.land, |f| f(*e)))).fold(0, |sum, (e, w)| {
            let mut h = std::hash::DefaultHasher::new();
            (e.to_bits(), std::ptr::addr_of!(**w.shape.shape()) as *const () as usize).hash(&mut h);
            for v in [w.min, w.max, w.at, w.size] { v.to_array().map(f32::to_bits).hash(&mut h); }
            w.rot.to_array().map(f32::to_bits).hash(&mut h);
            sum.wrapping_add(h.finish())
        })
    }
    /// The ground of this box. `only` = the objects that can have things on them; None = the terrain or, where there is none,
    /// anything that stands still. `skip` = an object that does not count.
    pub(crate) fn area(&self, min: Vec3, max: Vec3, only: Option<&dyn Fn(Entity) -> bool>, skip: Entity) -> Area<'_> {
        let (ground, others): (Vec<_>, Vec<_>) = self.inside(min, max).filter(|(e, _)| *e != skip).partition(|(e, w)| only.map_or(w.land, |f| f(*e)));
        let walls = |v: Vec<(Entity, _)>| v.into_iter().map(|x| x.1).collect();
        Area { ground: walls(ground), others: walls(others), any: only.is_none() }
    }
    /// Primeiro chao para baixo deste ponto: altura e normal (Y 1 = plano).
    fn floor(&self, from: Vec3, down: f32) -> Option<(f32, Vec3)> {
        let (d, n) = self.near(from - Vec3::Y * down, from).filter_map(|w| w.under(from, down)).min_by(|a, b| a.0.total_cmp(&b.0))?;
        // Distancia zero: o ponto esta dentro de alguma coisa.
        (d > 1e-4).then_some((from.y - d, n))
    }
    /// Cabe um corpo com o pe nesta altura.
    fn fits(&self, s: &Spec, p: Vec3) -> bool {
        let half = Vec3::new(s.radius, s.body / 2.0, s.radius);
        let c = if s.flat { p } else { p + Vec3::Y * (s.lift + s.body / 2.0) };
        // Relevo sem encosta ingreme por perto nunca alcanca o corpo: ele comeca acima da rampa mais forte que sobe.
        let under = |w: &Wall| !s.flat && w.land && w.gentle(p.x, p.z, s.radius, s.steep) && w.height(p.x, p.z).is_some_and(|h| p.y > h.0 - 0.01);
        let shape = s.shape();
        !self.near(c - half, c + half).any(|w| !under(w) && if w.land { w.touches(&shape, c, half) } else { intersection_test(&w.shape, w.at, w.rot, &shape, c, Quat::IDENTITY).unwrap_or(false) })
    }
    /// Altura do chao que segura um pe neste ponto, vindo da altura `y`.
    fn foot(&self, s: &Spec, x: f32, y: f32, z: f32) -> Option<f32> {
        let rise = s.rise();
        let at = |dx: f32, dz: f32| self.floor(Vec3::new(x + dx, y + rise, z + dz), rise * 2.0).filter(|f| f.1.y >= s.steep).map(|f| f.0);
        // Fresta no chao, como entre uma rampa e o patamar: vale o apoio dos dois lados, como um pe de verdade.
        let r = s.radius * 0.5;
        at(0.0, 0.0).or_else(|| [(r, 0.0), (0.0, r)].into_iter().find_map(|(a, b)| Some(at(a, b)?.max(at(-a, -b)?))))
    }
    /// O chao neste ponto, vindo de uma altura parecida. None = nao da para ficar aqui.
    fn stand(&self, s: &Spec, x: f32, y: f32, z: f32) -> Option<Vec3> {
        self.work.fetch_add(1, Relaxed);
        if s.flat { let p = Vec3::new(x, y, z); return self.fits(s, p).then_some(p); }
        let h = self.foot(s, x, y, z)?;
        let p = Vec3::new(x, h, z);
        self.fits(s, p).then_some(p)
    }
    /// Anda em linha reta, subindo e descendo com o chao. Devolve onde o pe parou. None = algo no meio.
    fn walk(&self, s: &Spec, a: Vec3, b: Vec3) -> Option<Vec3> {
        if let Some(p) = self.open(s, a, b) { return Some(p); }
        let n = (s.flatten(b - a).length() / s.cell).ceil().max(1.0) as usize;
        let mut p = a;
        for i in 1..=n {
            let q = a.lerp(b, i as f32 / n as f32);
            p = self.stand(s, q.x, if s.flat { q.y } else { p.y }, q.z)?;
        }
        Some(p)
    }
    /// O mesmo no caso mais comum de cenario grande: so relevo, sem encosta ingreme e sem nada por cima. Custa
    /// umas poucas leituras da grade.
    fn open(&self, s: &Spec, a: Vec3, b: Vec3) -> Option<Vec3> {
        if s.flat { return None; }
        let land = self.lands.iter().find(|e| self.walls[*e].height(a.x, a.z).is_some_and(|h| (h.0 - a.y).abs() < 0.05))?;
        let w = &self.walls[land];
        let n = (s.flatten(b - a).length() / s.radius).ceil().max(1.0) as usize;
        // Cada ponto lido custa como um teste de chao.
        self.work.fetch_add(n + 1, Relaxed);
        let (mut lo, mut hi, mut end) = (a.y, a.y, a.y);
        for i in 0..=n {
            let q = a.lerp(b, i as f32 / n as f32);
            if !w.gentle(q.x, q.z, s.radius * 1.5, s.steep) { return None; }
            end = w.height(q.x, q.z)?.0;
            (lo, hi) = (lo.min(end), hi.max(end));
        }
        let side = Vec3::new(s.radius, 0.0, s.radius);
        let (min, max) = (a.min(b).with_y(lo - s.rise()) - side, a.max(b).with_y(hi + s.lift + s.body) + side);
        self.near(min, max).all(|o| std::ptr::eq(o, w)).then_some(b.with_y(end))
    }
    /// Da para ir em linha reta de um ponto ao outro.
    fn clear(&self, s: &Spec, a: Vec3, b: Vec3) -> bool {
        // Em pedacos: uma pedra no meio do campo so pesa no pedaco dela.
        let n = (s.flatten(b - a).length() / GROUP).ceil().max(1.0) as usize;
        let mut p = a;
        for i in 1..=n {
            let q = a.lerp(b, i as f32 / n as f32);
            match self.walk(s, p, if s.flat { q } else { q.with_y(p.y) }) { Some(x) => p = x, None => return false }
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
/// Busca que pode durar varios passos. `plan`: tamanho da casa (em casas pequenas) e quantas abrir em cada
/// tentativa. Com casas grandes a busca atravessa um mapa inteiro; as pequenas acham as passagens estreitas.
struct Search { open: BinaryHeap<Open>, came: HashMap<Cell, (Cell, f32, Vec3)>, done: HashSet<Cell>, start: (Cell, Vec3), goal: (Cell, Vec3), end: Vec3, count: u32, plan: Vec<(i32, usize)>,
    /// O lugar do alvo, visto de dentro para fora: casas a abrir e as ja vistas.
    back: Option<(Vec<Cell>, HashSet<Cell>)> }
enum Found { Path(Vec<Vec3>), Nothing, More }
impl Search {
    fn new(s: &Spec, start: (Cell, Vec3), goal: (Cell, Vec3), end: Vec3) -> Self {
        let away = s.flatten(goal.1 - start.1).length();
        let big = ((s.radius * 4.0).max(away / 80.0).min(GROUP) / s.cell).round() as i32;
        let plan = if s.flat || big < 2 { vec![(1, LIMIT)] } else if away < s.cell * 150.0 { vec![(1, SMALL), (big, LIMIT), (1, LIMIT)] } else { vec![(big, LIMIT), (1, LIMIT)] };
        let mut x = Self { open: BinaryHeap::new(), came: HashMap::default(), done: HashSet::default(), start, goal, end, count: 0, plan, back: None };
        x.begin();
        x
    }
    /// Alvo ou comeco fora de qualquer chao.
    fn lost() -> Self { Self { open: BinaryHeap::new(), came: HashMap::default(), done: HashSet::default(), start: default(), goal: default(), end: Vec3::ZERO, count: 0, plan: vec![(1, 0)], back: None } }
    fn begin(&mut self) {
        self.open.clear(); self.came.clear(); self.done.clear();
        self.open.push(Open(0.0, 0, self.start.0));
        self.came.insert(self.start.0, (self.start.0, 0.0, self.start.1));
    }
    fn check_goal(&mut self) { self.back = Some((vec![self.goal.0], HashSet::default())); }
    fn path(&self, mut at: Cell) -> Found {
        let mut v = vec![self.end];
        loop { let (from, _, p) = self.came[&at]; v.push(p); if from == at { break; } at = from; }
        v.reverse();
        Found::Path(v)
    }
    fn run(&mut self, g: &Ground, f: &mut Field, budget: &mut usize) -> Found {
        let s = f.spec;
        while *budget > 0 {
            if let Some((todo, seen)) = &mut self.back {
                let Some(c) = todo.pop() else { return Found::Nothing };
                if seen.len() > CLOSED || (c.0 == self.start.0.0 && c.1 == self.start.0.1 && (c.2 - self.start.0.2).abs() <= 2) { self.back = None; continue; }
                *budget -= 1;
                for (x, y) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                    let Some(p) = f.stand(g, (c.0 + x, c.1 + y, c.2)) else { continue };
                    let k = (c.0 + x, c.1 + y, s.cell(p).2);
                    if seen.insert(k) { todo.push(k); }
                }
                *budget = budget.saturating_sub(g.spent());
                continue;
            }
            let (step, limit) = self.plan[0];
            let next = if self.done.len() < limit { self.open.pop() } else { None };
            let Some(Open(_, _, c)) = next else {
                // Tudo o que da para alcancar ja foi visto, casa por casa: nao ha caminho.
                if (step == 1 && self.open.is_empty()) || self.plan.len() == 1 { return Found::Nothing; }
                self.plan.remove(0);
                self.begin();
                self.check_goal();
                continue;
            };
            if !self.done.insert(c) { continue; }
            *budget -= 1;
            let (_, cost, here) = self.came[&c];
            let goal = self.goal.0;
            if step == 1 { if c.0 == goal.0 && c.1 == goal.1 && (c.2 - goal.2).abs() <= 2 { return self.path(c); } }
            else if (c.0 - goal.0).abs() <= step && (c.1 - goal.1).abs() <= step && g.walk(&s, here, self.goal.1.with_y(here.y)).is_some_and(|p| (p.y - self.goal.1.y).abs() < 0.5) { return self.path(c); }
            let size = s.cell * step as f32;
            let mut side = [false; 4];
            for (i, (x, y)) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)].into_iter().enumerate() {
                let k = (c.0 + x * step, c.1 + y * step, c.2);
                let p = if step == 1 {
                    // Na diagonal os dois lados precisam estar livres: nao corta quina.
                    if i >= 4 && !(side[i - 4] && side[(i - 3) % 4]) { continue; }
                    f.stand(g, k)
                } else { g.walk(&s, here, s.point(k).with_y(here.y)) };
                let Some(p) = p else { continue };
                if i < 4 { side[i] = true; }
                let k = (k.0, k.1, s.cell(p).2);
                let new = cost + if i < 4 { size } else { size * std::f32::consts::SQRT_2 };
                if self.done.contains(&k) || self.came.get(&k).is_some_and(|o| o.1 <= new) { continue; }
                self.came.insert(k, (c, new, p));
                let (dx, dy) = ((k.0 - goal.0).abs() as f32, (k.1 - goal.1).abs() as f32);
                let left = (dx.max(dy) + 0.414 * dx.min(dy)) * s.cell;
                self.count += 1;
                self.open.push(Open(new + left * 1.1, self.count, k));
            }
            *budget = budget.saturating_sub(g.spent());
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
    planned: Option<Vec3>, version: u32, wait: f32, stop: Option<f32>, arrived: bool, failed: bool, mark: (f32, Vec3), tries: u32,
    /// Por onde ele andou desde que a busca comecou: o caminho novo sai do comeco dela, nao de onde ele esta agora.
    trail: Vec<Vec3>,
    /// Velocity it walked with in the last step (others read it to step aside).
    vel: Vec3,
    /// Where it was going last (kept after it arrives): who stops next to it knows if they wanted the same place.
    aim: Option<Vec3>,
    /// Seconds since it last stepped aside: off its path, so each step checks that it does not walk into a wall.
    pushed: f32,
}
impl Agent {
    /// Distancia em que para, diferente da do componente.
    pub fn stop_at(&mut self, m: Option<f32>) { self.stop = m; }
    pub fn pace(&self, v: Option<f32>) -> f32 { v.unwrap_or(self.def.speed) }
    pub fn new(n: &NavAgent, flat: bool) -> Self {
        Self { def: n.clone(), spec: Spec::new(n, flat), goal: n.follow.clone().map(Goal::Object), speed: n.speed, path: vec![], at: 0, search: None, planned: None, version: 0, wait: 0.0, stop: None, arrived: false, failed: false, mark: (0.0, Vec3::ZERO), tries: 0, trail: vec![], vel: Vec3::ZERO, aim: None, pushed: 9.0 }
    }
    pub fn go(&mut self, goal: Option<Goal>, speed: Option<f32>) {
        self.speed = speed.unwrap_or(self.def.speed);
        // Repetir o pedido nao recomeca a busca: pode ficar em on_update.
        let same = match (&self.goal, &goal) { (Some(Goal::Point(a)), Some(Goal::Point(b))) => a.distance(*b) < 0.05, (a, b) => a == b };
        if same { return; }
        *self = Self { def: self.def.clone(), spec: self.spec, goal, speed: self.speed, aim: self.aim, ..Self::new(&self.def, self.spec.flat) };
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
        .add_systems(PostUpdate, (notice, carve.run_if(|q: Query<(), With<Obstacle>>| !q.is_empty())).after(TransformSystems::Propagate))
        .add_systems(FixedUpdate, run.after(script::run).after(tween::run).run_if(running))
        .add_systems(Update, area.run_if(|s: Res<ShowArea>| s.on || s.made.is_some()));
}
pub fn attach(world: &mut World, e: Entity, n: &NavAgent, c: &core::Components) {
    if world.contains_resource::<EditMode>() { return; }
    world.entity_mut(e).insert(Agent::new(n, c.rigidbody.as_ref().is_some_and(|b| b.lock_2d)));
}

type Still<'a> = (Entity, &'a Collider, &'a GlobalTransform, &'a RigidBody, Has<Sensor>);
/// nav_obstacle: counts as a wall only after standing still for a while.
#[derive(Component)]
pub struct Obstacle { def: core::NavObstacle, still: f32, at: Option<(Vec3, Quat)>, cut: bool }
fn wall(c: &Collider, t: &GlobalTransform) -> Wall {
    let t = t.compute_transform();
    let size = t.scale.abs();
    let mut shape = c.clone();
    shape.set_scale(size, 8);
    let b = shape.aabb(t.translation, t.rotation, 0.0);
    let land = shape.shape_scaled().as_heightfield().is_some() && (t.rotation * Vec3::Y).y > 0.9999;
    Wall { at: t.translation, rot: t.rotation, size, min: b.min, max: b.max, land, shape: if c.scale() == size { c.clone() } else { shape } }
}
/// Obstacles: a hole in the walkable area while still, none while moving.
fn carve(mut g: ResMut<Ground>, mut q: Query<(Entity, &mut Obstacle, &Collider, &GlobalTransform)>, time: Res<Time>) {
    let dt = time.delta_secs();
    for (e, mut o, c, t) in &mut q {
        let (_, rot, pos) = t.to_scale_rotation_translation();
        let moved = o.at.is_none_or(|(p, r)| p.distance(pos) > 0.02 || r.angle_between(rot) > 0.01);
        if moved {
            o.at = Some((pos, rot));
            o.still = 0.0;
            if std::mem::take(&mut o.cut) { g.take(e); }
            continue;
        }
        o.still += dt;
        if !o.cut && o.def.carve && o.still >= o.def.still_time { o.cut = true; g.put(e, wall(c, t)); }
    }
}
pub fn obstacle(world: &mut World, e: Entity, n: &core::NavObstacle) { world.entity_mut(e).insert(Obstacle { def: n.clone(), still: 0.0, at: None, cut: false }); }
type Fresh = Or<(Changed<Collider>, Changed<GlobalTransform>, Changed<RigidBody>, Added<Sensor>)>;
/// Mantem a lista do que esta parado na cena. Vale tambem com a cena montada e parada no editor.
pub(crate) fn notice(mut g: ResMut<Ground>, new: Query<Still, (Fresh, Without<Obstacle>)>, all: Query<(), (With<Collider>, With<RigidBody>)>, mut gone: RemovedComponents<Collider>) {
    for e in gone.read() { if !all.contains(e) { g.take(e); } }
    for (e, c, gt, b, sensor) in &new {
        if *b != RigidBody::Static || sensor { g.take(e); continue; }
        let t = gt.compute_transform();
        let size = t.scale.abs();
        if g.walls.get(&e).is_some_and(|w| w.at == t.translation && w.rot == t.rotation && w.size == size && std::ptr::addr_eq(&**w.shape.shape(), &**c.shape())) { continue; }
        g.put(e, wall(c, gt));
    }
}

fn still(v: &mut Option<Mut<LinearVelocity>>, body: Option<RigidBody>, flat: bool) {
    let Some(v) = v else { return };
    let now = v.0;
    v.0 = if flat { now * Vec3::Z } else if body == Some(RigidBody::Dynamic) { now * Vec3::Y } else { Vec3::ZERO };
}
type Body<'a> = (Entity, &'a Obj, &'a mut Agent, &'a mut Transform, Option<&'a RigidBody>, Option<&'a mut LinearVelocity>, Option<&'a mut AngularVelocity>, Option<&'a ColliderAabb>);
/// Bodies that move and are not agents: the agents step aside from them.
type Mover<'a> = (Entity, &'a GlobalTransform, Option<&'a RigidBody>, Option<&'a LinearVelocity>, &'a ColliderAabb, Option<&'a Obstacle>);
/// Seconds ahead an agent looks to step aside, and side of the cells used to find who is near, in meters.
const HORIZON: f32 = 1.5;
const NEAR_CELL: f32 = 4.0;
/// Someone an agent may have to step aside from, as it was at the start of the step.
struct Other { e: Entity, pos: Vec3, vel: Vec3, radius: f32, height: f32, avoids: bool, priority: f32, agent: bool, settled: bool, aim: Option<Vec3> }
#[allow(clippy::too_many_arguments)]
pub fn run(mut q: Query<Body, Without<crate::sync::Remote>>, others: Query<&GlobalTransform>, movers: Query<Mover, (Without<Agent>, Without<Sensor>)>, ix: Res<Index>, (mut g, mut fields): (ResMut<Ground>, ResMut<Fields>), sc: Res<script::Scripts>, time: Res<Time<Fixed>>, (mut tick, mut prev): (Local<usize>, Local<HashMap<Entity, Vec3>>)) {
    let mut order: Vec<(&String, Entity)> = q.iter().filter(|b| b.2.goal.is_some()).map(|b| (&b.1.def.id, b.0)).collect();
    let changed = std::mem::take(&mut g.changed);
    if order.is_empty() { fields.0.clear(); prev.clear(); return; }
    for (a, b) in changed { for f in fields.0.values_mut() { f.forget(a, b); } }
    let ground = &*g;
    // Ordem fixa, e cada passo comeca por um agente diferente: mesmo resultado sempre, e ninguem fica para tras.
    order.sort();
    let n = order.len();
    *tick += 1;
    order.rotate_left(*tick % n);
    let order: Vec<Entity> = order.into_iter().map(|o| o.1).collect();
    let dt = time.timestep().as_secs_f32();
    // Everyone near enough to matter, as they were before anyone moves in this step: the result does not depend on
    // the order. Only when some agent steps aside.
    let flat = q.iter().all(|b| b.2.spec.flat);
    let plane = move |v: Vec3| if flat { Vec2::new(v.x, v.y) } else { Vec2::new(v.x, v.z) };
    let mut crowd: Vec<Other> = vec![];
    let mut cells: HashMap<IVec2, Vec<u32>> = HashMap::default();
    if q.iter().any(|b| b.2.def.avoid && b.2.goal.is_some()) {
        for (e, _, a, t, body, v, _, _) in &q {
            let vel = match (body, v) { (Some(RigidBody::Dynamic), Some(v)) => v.0, _ => a.vel };
            let going = a.going() && a.def.avoid;
            crowd.push(Other { e, pos: t.translation, vel, radius: a.spec.radius, height: a.spec.height, avoids: going, priority: a.def.priority.clamp(0.0, 100.0), agent: true, settled: !a.going(), aim: a.aim });
        }
        let mut seen = HashMap::default();
        for (e, t, b, v, bx, obstacle) in &movers {
            // Still walls are in the walkable area already; an obstacle counts until it cuts its hole.
            if obstacle.map_or(b.is_none_or(|b| *b == RigidBody::Static), |o| o.cut) { continue; }
            let (p, half) = (t.translation(), (bx.max - bx.min) * 0.5);
            if !half.is_finite() { continue; }
            let moved = prev.get(&e).map_or(Vec3::ZERO, |o| (p - *o) / dt.max(1e-3));
            seen.insert(e, p);
            let vel = v.map(|v| v.0).filter(|v| v.length_squared() > 1e-4).unwrap_or(moved);
            let r = if flat { half.x.max(half.y) } else { half.x.max(half.z) };
            if r > 8.0 { continue; }
            crowd.push(Other { e, pos: (bx.min + bx.max) * 0.5, vel, radius: r, height: if flat { 1.0 } else { half.y * 2.0 }, avoids: false, priority: 0.0, agent: false, settled: false, aim: None });
        }
        *prev = seen;
        for (i, o) in crowd.iter().enumerate() { cells.entry((plane(o.pos) / NEAR_CELL).floor().as_ivec2()).or_default().push(i as u32); }
    }
    let (mut budget, mut starts) = (BUDGET, STARTS);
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
        let was = std::mem::replace(&mut a.vel, Vec3::ZERO);
        a.aim = Some(target);
        // Who is near, nearest first. The chased object is not someone to step aside from.
        let near: Vec<&Other> = if a.def.avoid && !crowd.is_empty() {
            let skip = match &a.goal { Some(Goal::Object(id)) => ix.0.get(id).copied(), _ => None };
            let (me, reach) = (plane(pos), (a.speed * HORIZON + s.radius + 2.0).min(12.0));
            let (lo, hi) = (((me - reach) / NEAR_CELL).floor().as_ivec2(), ((me + reach) / NEAR_CELL).floor().as_ivec2());
            let mut v: Vec<(f32, &Other)> = vec![];
            for x in lo.x..=hi.x { for y in lo.y..=hi.y {
                for i in cells.get(&IVec2::new(x, y)).into_iter().flatten() {
                    let o = &crowd[*i as usize];
                    if o.e == e || Some(o.e) == skip { continue; }
                    let d = plane(o.pos).distance(me) - o.radius;
                    let up = if s.flat { 0.0 } else { (o.pos.y - pos.y).abs() };
                    if d < reach && up < (s.height + o.height) * 0.5 + 0.3 { v.push((d, o)); }
                }
            } }
            v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.e.cmp(&b.1.e)));
            v.truncate(avoid::MAX_NEAR);
            v.into_iter().map(|x| x.1).collect()
        } else { vec![] };
        // A crowd around the same goal: whoever touches an agent already stopped there (it stands on the goal, or it
        // wanted the same place and stopped closer) stops too. Someone stopped on the way to another place is walked
        // around, not a reason to stop.
        let held = |to: Vec3| {
            let (mine, goal) = (plane(pos).distance(plane(to)), plane(to));
            near.iter().any(|o| o.agent && o.settled && plane(o.pos).distance(plane(pos)) < s.radius + o.radius + 0.25 && plane(o.pos).distance(goal) < mine
                && (plane(o.pos).distance(goal) < s.radius + o.radius + 0.1 || o.aim.is_some_and(|g| plane(g).distance(goal) < 0.75)))
        };
        if a.arrived {
            if away <= a.stop.unwrap_or(a.def.stop_distance) * 1.25 + 0.2 || held(target) { still(&mut vel, kind, s.flat); continue; }
            (a.arrived, a.planned) = (false, None);
        }

        // Pedir caminho: primeiro a reta; so procura se houver algo no meio.
        a.wait -= dt;
        let far = a.planned.map(|p| p.distance(target));
        let (moved, fresh) = (far.is_none_or(|d| d > 0.3f32.max(away * 0.1)), a.version != ground.version);
        // Alvo sem caminho: o cenario ou o alvo mudou, tenta de novo logo.
        if a.failed && (fresh || far.is_some_and(|d| d > 2.0)) { a.wait = a.wait.min(1.0); }
        if a.search.is_none() && starts > 0 && budget > 0 && a.wait <= 0.0 && (moved || fresh || a.failed) {
            starts -= 1;
            a.trail.clear();
            if fresh { a.tries = 0; }
            (a.planned, a.version, a.wait) = (Some(target), ground.version, 0.2);
            let feet = if s.flat { pos } else { ground.floor(pos, foot + 3.0).map_or(pos - Vec3::Y * foot, |f| pos.with_y(f.0)) };
            let end = if s.flat { target } else { ground.floor(target + Vec3::Y * 0.5, 8.0).map_or(target, |f| target.with_y(f.0)) };
            let f = fields.0.entry(s.key()).or_insert_with(|| Field { spec: s, seen: HashMap::default() });
            let reach = s.radius * 2.0 + s.cell;
            a.trail.push(feet);
            match (f.nearest(ground, feet, reach), f.nearest(ground, end, reach + a.stop.unwrap_or(a.def.stop_distance))) {
                (Some(_), Some(_)) if ground.clear(&s, feet, end) => { (a.path, a.at, a.failed, a.tries) = (vec![end], 0, false, 0); }
                (Some(from), Some(to)) => {
                    // Alvo encostado na parede: o caminho termina na casa livre mais perto dele.
                    let last = if ground.clear(&s, to.1, end) { end } else { to.1 };
                    let mut x = Search::new(&s, from, to, last);
                    if a.failed { x.check_goal(); }
                    a.search = Some(x);
                }
                _ => a.search = Some(Search::lost()),
            }
            budget = budget.saturating_sub(ground.spent());
        }
        if let Some(mut x) = a.search.take() {
            let f = fields.0.entry(s.key()).or_insert_with(|| Field { spec: s, seen: HashMap::default() });
            let mut mine = (budget / (n - i)).max(50).min(budget);
            let had = mine;
            let r = x.run(ground, f, &mut mine);
            budget -= had - mine;
            match r {
                Found::More => a.search = Some(x),
                Found::Path(v) => { (a.path, a.at, a.failed, a.tries) = ({
                        let here = if s.flat { pos } else { pos - Vec3::Y * foot };
                        straighten(ground, &s, std::iter::once(here).chain(a.trail.drain(..).rev()).chain(v).collect())
                    }, 0, false, 0); }
                Found::Nothing => {
                    (a.path, a.at) = (vec![], 0);
                    if !std::mem::replace(&mut a.failed, true) { events.push((o.def.id.clone(), false)); }
                    // Quem persegue tenta de novo: o alvo pode descer, ou uma porta abrir.
                    // Cada vez mais devagar, ate 8 s: um alvo que nao da para alcancar nao pode pesar no jogo.
                    if chase { a.wait = (1u32 << a.tries.min(3)) as f32; a.tries += 1; } else { a.goal = None; }
                }
            }
            budget = budget.saturating_sub(ground.spent());
        }

        // Andar.
        while a.at + 1 < a.path.len() && s.flatten(a.path[a.at] - pos).length() < (a.speed * dt * 1.5).max(0.08) {
            if a.search.is_some() { a.trail.push(a.path[a.at]); }
            a.at += 1;
        }
        let Some(next) = a.path.get(a.at).copied() else { still(&mut vel, kind, s.flat); continue };
        let last = a.at + 1 == a.path.len();
        let d = s.flatten(next - pos);
        let left = d.length() + a.path[a.at..].windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
        let stop = a.stop.unwrap_or(a.def.stop_distance).max(0.03);
        let crowded = last && a.search.is_none() && held(if chase { target } else { next });
        if left <= stop || (chase && last && away <= stop) || crowded {
            if chase && !crowded && away > stop * 1.25 + 0.2 && a.search.is_none() { a.planned = None; still(&mut vel, kind, s.flat); continue; }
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
        let mut go = dir * a.speed.min(if last { (left - stop).max(0.0) / dt + 0.02 } else { f32::MAX });
        if !near.is_empty() {
            let back = |v: Vec2| if s.flat { Vec3::new(v.x, v.y, 0.0) } else { Vec3::new(v.x, 0.0, v.y) };
            // Both step aside, the bigger priority less; someone who does not step aside leaves all the work to us.
            let mine = a.def.priority.clamp(0.0, 100.0);
            let list: Vec<avoid::Near> = near.iter().map(|o| avoid::Near { pos: plane(o.pos), vel: plane(o.vel), radius: o.radius,
                share: if o.avoids { (o.priority + 1.0) / (mine + o.priority + 2.0) } else { 1.0 } }).collect();
            let now = match (body, vel.as_ref()) { (Some(RigidBody::Dynamic), Some(v)) => v.0, _ => was };
            let side = back(avoid::velocity(plane(pos), plane(now), s.radius, plane(go), a.speed, HORIZON, dt, &list));
            // Stepping aside must not walk into a wall: a body with physics is held by it; the others check.
            let p = pos + side * dt - Vec3::Y * foot;
            let fits = matches!(body, Some(RigidBody::Dynamic)) || side.distance(go) < 1e-3
                || ground.stand(&s, p.x, p.y, p.z).is_some();
            if fits { go = side; }
            a.pushed = 0.0;
        }
        // Pushed off its path, the straight line to the next point can cut a corner: a body with physics is held by
        // the wall, the others slide along it and look for a new path from where they are.
        a.pushed += dt;
        if a.pushed < 2.0 && !matches!(body, Some(RigidBody::Dynamic)) && go != Vec3::ZERO {
            let ok = |g: Vec3| { let p = pos + g * dt - Vec3::Y * foot; ground.stand(&s, p.x, p.y, p.z).is_some() };
            if !ok(go) {
                let turn = |k: f32| if s.flat { Quat::from_rotation_z(k) * go } else { Quat::from_rotation_y(k) * go };
                go = [0.5f32, -0.5, 1.0, -1.0, 1.5, -1.5].into_iter().map(turn).find(|g| ok(*g)).unwrap_or(Vec3::ZERO);
                a.planned = None;
            }
        }
        let dir = go.normalize_or(dir);
        let here = pos + go * dt;
        // Encosta forte demais debaixo do pe (empurrado para la): segue o chao mesmo assim. Sem apoio nenhum (uma
        // fresta), segue a altura do caminho.
        let up = if s.flat { 0.0 } else { ground.foot(&s, here.x, pos.y - foot, here.z)
            .or_else(|| ground.floor(here - Vec3::Y * (foot - s.rise()), s.rise() * 2.0).map(|f| f.0)).unwrap_or(next.y) + foot - pos.y };
        match (body, vel) {
            (Some(RigidBody::Dynamic), Some(mut v)) => {
                v.0 = if s.flat { go.with_z(v.0.z) } else { go.with_y(v.0.y) };
                // Degrau logo a frente: um empurrao para subir.
                if !s.flat && let Some(f) = ground.floor(pos + dir * (s.radius + 0.1) + Vec3::Y * (s.climb + 0.05 - foot), s.climb + 0.02) && f.1.y > s.steep && f.0 - (pos.y - foot) > 0.03 { v.0.y = v.0.y.max((2.0 * 9.81 * (f.0 - (pos.y - foot) + 0.05)).sqrt()); }
            }
            (Some(_), Some(mut v)) => v.0 = go.with_y(if s.flat { go.y } else { (up / dt).clamp(-12.0, 12.0) }),
            _ => t.translation = here + Vec3::Y * up.clamp(-12.0 * dt, 12.0 * dt),
        }
        a.vel = go;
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
impl ShowArea {
    /// A area ja esta desenhada.
    pub fn ready(&self) -> bool { !self.busy && self.drawn.is_some() }
}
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
                let mut f = Field { spec: *s, seen: HashMap::default() };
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
    // Inclinacao de cada casa pelas vizinhas: a placa acompanha a encosta em vez de entrar nela.
    let key = |p: Vec3, s: f32| ((p.x / s).round() as i32, (p.z / s).round() as i32, (p.y / s).round() as i32);
    let at: HashMap<(i32, i32), Vec<f32>> = v.iter().filter(|t| !t.2).fold(HashMap::default(), |mut m, (p, s, _)| { let k = key(*p, *s); m.entry((k.0, k.1)).or_default().push(p.y); m });
    let near = |x: i32, z: i32, y: f32, s: f32| at.get(&(x, z)).and_then(|v| v.iter().copied().filter(|h| (h - y).abs() < s * 2.0).min_by(|a, b| (a - y).abs().total_cmp(&(b - y).abs())));
    let (mut pos, mut ix) = (vec![], vec![]);
    for (p, s, flat) in v {
        let h = s * 0.5;
        let b = pos.len() as u32;
        let (k, s) = (key(*p, *s), *s);
        let slope = |a: Option<f32>, b: Option<f32>| match (a, b) { (Some(a), Some(b)) => (b - a) / (2.0 * s), (Some(a), None) => (p.y - a) / s, (None, Some(b)) => (b - p.y) / s, _ => 0.0 };
        let (gx, gz) = if *flat { (0.0, 0.0) } else { (slope(near(k.0 - 1, k.1, p.y, s), near(k.0 + 1, k.1, p.y, s)), slope(near(k.0, k.1 - 1, p.y, s), near(k.0, k.1 + 1, p.y, s))) };
        for (x, y) in [(-h, -h), (-h, h), (h, h), (h, -h)] { pos.push(if *flat { [p.x + x, p.y + y, p.z + 0.6] } else { [p.x + x, p.y + 0.04 + gx * x + gz * y, p.z + y] }); }
        ix.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    let n = vec![[0.0, 1.0, 0.0]; pos.len()];
    Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n).with_inserted_indices(bevy::mesh::Indices::U32(ix))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Morro com vale e um paredao, num terreno que nao e quadrado e esta girado e fora da origem.
    fn ground() -> Ground {
        let n = (65, 49);
        let h = |x: usize, z: usize| { let (a, b) = (x as f32 / 64.0, z as f32 / 48.0); 0.4 + 0.25 * (a * 9.0).sin() * (b * 7.0).cos() + if a > 0.7 { 0.3 } else { 0.0 } };
        let flat: Vec<f32> = (0..n.0).flat_map(|x| (0..n.1).map(move |z| h(x, z))).collect();
        let shape = Collider::heightfield(flat.chunks(n.0).map(<[f32]>::to_vec).collect(), Vec3::new(60.0, 12.0, 40.0));
        let (at, rot) = (Vec3::new(13.0, 4.0, -21.0), Quat::from_rotation_y(0.6));
        let b = shape.aabb(at, rot, 0.0);
        let mut g = Ground::default();
        g.put(Entity::from_raw_u32(1).unwrap(), Wall { at, rot, size: Vec3::ONE, min: b.min, max: b.max, shape, land: true });
        g
    }
    fn points() -> impl Iterator<Item = (f32, f32)> { (0..60).flat_map(|i| (0..60).map(move |j| (-25.0 + i as f32 * 1.27, -55.0 + j as f32 * 1.13))) }

    #[test]
    fn relevo_lido_da_grade_e_igual_ao_raio() {
        let g = ground();
        let w = g.walls.values().next().unwrap();
        let mut n = 0;
        for (x, z) in points() {
            let ray = w.shape.cast_ray(w.at, w.rot, Vec3::new(x, 50.0, z), Vec3::NEG_Y, 100.0, true);
            let Some((y, nor)) = w.height(x, z) else { assert!(ray.is_none(), "fora da grade em {x} {z}"); continue };
            let (d, m) = ray.unwrap();
            assert!((y - (50.0 - d)).abs() < 0.01, "altura em {x} {z}: {y} e {}", 50.0 - d);
            // Em cima de uma aresta os dois triangulos valem.
            if (nor.y - m.y).abs() < 0.01 { n += 1; }
        }
        assert!(n > 1500, "so {n} normais iguais");
    }
    /// `scatter`: the terrain is the ground where there is one, what stands on it keeps its place clear, and a bridge does not.
    #[test]
    fn things_on_the_ground_keep_their_place_clear() {
        let id = |i: u32| Entity::from_raw_u32(i).unwrap();
        let mut g = Ground::default();
        let put = |g: &mut Ground, i: u32, at: Vec3, size: Vec3, land: bool| {
            let shape = if land { Collider::heightfield(vec![vec![0.0; 3]; 3], Vec3::new(size.x, 1.0, size.z)) } else { Collider::cuboid(size.x, size.y, size.z) };
            let b = shape.aabb(at, Quat::IDENTITY, 0.0);
            g.put(id(i), Wall { at, rot: Quat::IDENTITY, size: Vec3::ONE, min: b.min, max: b.max, shape, land });
        };
        let (min, max) = (Vec3::new(-10.0, -5.0, -10.0), Vec3::new(10.0, 5.0, 10.0));
        let from = |x: f32| Vec3::new(x, 5.0, 0.0);
        put(&mut g, 1, Vec3::ZERO, Vec3::new(20.0, 1.0, 20.0), true);
        let bare = g.mark(min, max, None, id(9), false);
        put(&mut g, 2, Vec3::new(4.0, 1.0, 0.0), Vec3::splat(2.0), false);
        put(&mut g, 3, Vec3::new(-4.0, 4.0, 0.0), Vec3::new(2.0, 0.2, 2.0), false);
        let a = g.area(min, max, None, id(9));
        assert!(a.at(from(0.0), 10.0).is_some_and(|(y, n)| y.abs() < 1e-3 && n.y > 0.999));
        assert!(a.at(from(4.0), 10.0).is_none(), "inside the house");
        assert!(a.at(from(-4.0), 10.0).is_some_and(|(y, _)| y.abs() < 1e-3), "below the bridge");
        assert!(a.at(from(15.0), 10.0).is_none(), "out of the terrain");
        // The game only looks at what holds the copies; the editor, at everything.
        assert_eq!(g.mark(min, max, None, id(9), false), bare);
        assert_ne!(g.mark(min, max, None, id(9), true), bare);
        // Only what has the tag is ground: the roof, and not the terrain.
        let roof = |e: Entity| e == id(2);
        let a = g.area(min, max, Some(&roof), id(9));
        assert!(a.at(from(4.0), 10.0).is_some_and(|(y, _)| (y - 2.0).abs() < 1e-3) && a.at(from(0.0), 10.0).is_none());
        // No terrain: anything that stands still is ground.
        g.take(id(1));
        let a = g.area(min, max, None, id(9));
        assert!(a.at(from(4.0), 10.0).is_some_and(|(y, _)| (y - 2.0).abs() < 1e-3) && a.at(from(0.0), 10.0).is_none());
    }
    #[test]
    fn relevo_suave_nunca_toca_o_corpo() {
        // O atalho so pode dizer "cabe" onde o teste de corpo completo tambem diz.
        let g = ground();
        let w = g.walls.values().next().unwrap();
        for (r, h, climb) in [(0.4, 1.8, 0.3), (1.2, 1.5, 0.2), (0.3, 0.9, 0.05)] {
            let s = Spec::new(&NavAgent { agent_radius: r, agent_height: h, max_climb: climb, ..default() }, false);
            let mut n = 0;
            for (x, z) in points() {
                let Some((y, _)) = w.height(x, z) else { continue };
                if !w.gentle(x, z, s.radius, s.steep) { continue; }
                n += 1;
                let c = Vec3::new(x, y + s.lift + s.body / 2.0, z);
                assert!(!w.touches(&s.shape(), c, Vec3::new(s.radius, s.body / 2.0, s.radius)), "raio {r} encosta em {x} {z}");
            }
            assert!(n > 300, "so {n} pontos suaves");
            // E ao lado do paredao o corpo encosta mesmo.
            assert!(points().any(|(x, z)| w.height(x, z).is_some_and(|(y, _)| w.touches(&s.shape(), Vec3::new(x, y + s.lift + s.body / 2.0, z), Vec3::new(s.radius, s.body / 2.0, s.radius)))), "raio {r} nunca encosta");
        }
    }
}
