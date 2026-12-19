//! Rede de caminhos (`path_graph`): pontos ligados por onde qualquer objeto anda. Cada um sabe so em que ligacao esta
//! e quantos metros ja andou nela; por isso guardar distancia, esperar a vez e desviar custam quase nada por pessoa,
//! e o tamanho da rede nao pesa. Quem esta longe da camera pensa 8 vezes menos.
use crate::{driver::{self, Driver}, *};
use avian3d::prelude::ColliderAabb;
use std::{collections::{BinaryHeap, HashSet, VecDeque}, sync::Arc};

const DT: f32 = 1.0 / 60.0;
/// Mais longe que isto da camera, em metros, calcula 1 passo em cada 8 e nao olha obstaculos.
const NEAR: f32 = 80.0;
const SKIP: u32 = 8;
/// Segundos parado por um obstaculo ate avisar o script.
const PATIENCE: f32 = 3.0;

/// Ligacao num sentido so, ja no mundo e na faixa certa. Vai de `p` a `q`; as curvas ligam uma na outra.
pub struct Edge { pub a: usize, pub b: usize, pub p: Vec3, pub q: Vec3, pub dir: Vec3, pub len: f32, tail: f32, pub limit: f32, priority: i32, back: Option<usize>, turns: Vec<Turn> }
/// Curva do fim de uma ligacao ao comeco da outra.
struct Turn { to: usize, pts: [Vec3; 9], len: f32, limit: f32 }
/// A rede pronta para andar. Nao muda: os scripts e o motor leem a mesma.
pub struct Net { pub points: Vec<Vec3>, pub edges: Vec<Edge>, pub out: Vec<Vec<usize>>, cross: Vec<bool>, room: f32, pub long: f32 }

fn right(d: Vec3) -> Vec3 { d.cross(Vec3::Y).normalize_or_zero() }

impl Net {
    pub fn new(g: &core::PathGraph, at: &GlobalTransform) -> Self {
        let points: Vec<Vec3> = g.points.iter().map(|p| at.transform_point((*p).into())).collect();
        let n = points.len();
        let mut near: Vec<HashSet<usize>> = vec![default(); n];
        let links: Vec<_> = g.links.iter().map(|l| (l.a as usize, l.b as usize, l)).filter(|(a, b, _)| a != b && *a < n && *b < n && points[*a].distance(points[*b]) > 0.05).collect();
        for (a, b, _) in &links { near[*a].insert(*b); near[*b].insert(*a); }
        let cross: Vec<bool> = near.iter().map(|v| v.len() > 2).collect();
        let mut edges: Vec<Edge> = vec![];
        let mut add = |a: usize, b: usize, l: &core::PathLink, side: f32, back: Option<usize>| {
            let (u, v) = (points[a], points[b]);
            let (dir, len) = ((v - u).normalize(), u.distance(v));
            let off = right(dir) * side;
            // No cruzamento, a linha de espera fica fora da faixa de quem cruza.
            let inset = |i: usize| if near[i].len() < 2 { 0.0 } else { (if cross[i] { g.corner.max(side.abs() * 2.0) } else { g.corner }).min(len * 0.4) };
            let (s, t) = (inset(a), inset(b));
            edges.push(Edge { a, b, p: u + dir * s + off, q: v - dir * t + off, dir, len: len - s - t, tail: t, limit: l.speed.unwrap_or(f32::MAX), priority: l.priority, back, turns: vec![] });
        };
        let mut i = 0;
        for (a, b, l) in &links {
            if l.one_way { add(*a, *b, l, 0.0, None); i += 1; } else { add(*a, *b, l, g.side, Some(i + 1)); add(*b, *a, l, g.side, Some(i)); i += 2; }
        }
        let mut out = vec![vec![]; n];
        for (i, e) in edges.iter().enumerate() { out[e.a].push(i); }
        for i in 0..edges.len() {
            let e = &edges[i];
            let next: Vec<usize> = out[e.b].iter().copied().filter(|f| edges[*f].b != e.a).collect();
            // Meia-volta so no fim da linha.
            let next = if next.is_empty() { out[e.b].clone() } else { next };
            let turns = next.into_iter().map(|f| turn(e, f, &edges[f], g.side.abs())).collect();
            edges[i].turns = turns;
        }
        let long = edges.iter().map(|e| e.len).sum();
        Self { points, edges, out, cross, room: g.room, long }
    }
    pub fn nearest(&self, p: Vec3) -> usize { (0..self.points.len()).min_by(|a, b| self.points[*a].distance_squared(p).total_cmp(&self.points[*b].distance_squared(p))).unwrap_or(0) }
    fn time(&self, e: usize) -> f32 { let e = &self.edges[e]; (e.len + e.tail) / e.limit.min(40.0) + 0.1 }
    /// Trajeto mais rapido que comeca numa destas ligacoes e chega no ponto. Vazio = nao ha.
    fn route(&self, from: &[usize], goal: usize) -> Vec<usize> {
        let mut best: HashMap<usize, (f32, Option<usize>)> = default();
        let mut open = BinaryHeap::new();
        let key = |t: f32, e: usize| (std::cmp::Reverse((t * 1000.0) as u64), e);
        for e in from { best.insert(*e, (self.time(*e), None)); open.push(key(self.time(*e), *e)); }
        while let Some((t, e)) = open.pop() {
            let now = best[&e].0;
            if ((now * 1000.0) as u64) < t.0 { continue; }
            if self.edges[e].b == goal {
                let mut v = VecDeque::from([e]);
                let mut at = e;
                while let Some(p) = best[&at].1 { v.push_front(p); at = p; }
                return v.into();
            }
            for x in &self.edges[e].turns {
                let t = now + x.len / 10.0 + self.time(x.to);
                if best.get(&x.to).is_none_or(|b| t < b.0) { best.insert(x.to, (t, Some(e))); open.push(key(t, x.to)); }
            }
        }
        vec![]
    }
    /// Pontos do trajeto, para o script.
    pub fn find(&self, a: usize, b: usize) -> Vec<usize> {
        if a == b { return vec![a]; }
        let r = self.route(&self.out[a], b);
        if r.is_empty() { vec![] } else { std::iter::once(a).chain(r.iter().map(|e| self.edges[*e].b)).collect() }
    }
    fn turn(&self, e: usize, to: usize) -> Option<&Turn> { self.edges[e].turns.iter().find(|t| t.to == to) }
    /// Ligacao mais perto e os metros nela; entre a ida e a volta, a faixa do lado em que ja esta.
    fn join(&self, p: Vec3) -> Option<(usize, f32)> {
        self.edges.iter().enumerate().map(|(i, e)| { let s = (p - e.p).dot(e.dir).clamp(0.0, e.len); (i, s, (e.p + e.dir * s).distance_squared(p)) })
            .min_by(|a, b| a.2.total_cmp(&b.2)).map(|x| (x.0, x.1))
    }
}

fn turn(e: &Edge, to: usize, f: &Edge, side: f32) -> Turn {
    let (a, b) = (e.q, f.p);
    let (u, v) = (e.dir.with_y(0.0), f.dir.with_y(0.0));
    let k = u.x * v.z - u.z * v.x;
    let d = b - a;
    let mid = if k.abs() > 0.1 { a + e.dir * ((d.x * v.z - d.z * v.x) / k).clamp(0.0, d.length().max(0.01)) } else if u.dot(v) < 0.0 { (a + b) / 2.0 + e.dir * side * 2.0 } else { (a + b) / 2.0 };
    let mid = mid.with_y((a.y + b.y) / 2.0);
    let pts: [Vec3; 9] = std::array::from_fn(|i| { let t = i as f32 / 8.0; a.lerp(mid, t).lerp(mid.lerp(b, t), t) });
    let len: f32 = pts.windows(2).map(|w| w[0].distance(w[1])).sum();
    let angle = u.angle_between(v);
    // Curva fechada se faz devagar.
    let limit = if angle.is_nan() || angle < 0.1 { f32::MAX } else { (4.0 * len / angle).sqrt().max(1.5) };
    Turn { to, pts, len, limit }
}

/// A rede no mundo, com as ligacoes em que o script mandou esperar.
#[derive(Component)]
pub struct PathNet { pub net: Arc<Net>, held: HashSet<usize> }

/// Lugar onde duas faixas se cruzam sem ponto em comum, como a calcada que atravessa a rua: a que distancia fica do
/// comeco deste trecho, e de que lado da dupla este trecho esta.
struct Cross { other: Entity, id: u32, side: usize, s: f32, sin: f32, cos: f32 }
/// Os cruzamentos entre faixas da cena inteira, por trecho: a parte reta (None) ou a curva para a ligacao seguinte.
#[derive(Resource, Default)]
pub struct Crossings(HashMap<(Entity, usize, Option<usize>), Vec<Cross>>);
impl Crossings {
    /// Quantos metros ha livres na frente de quem nasce em `s`, ate a primeira faixa que cruza ou o fim da ligacao.
    /// None = nasceria em cima de uma delas.
    pub fn room(&self, net: Entity, edge: usize, len: f32, s: f32, half: f32) -> Option<f32> {
        let mut end = len;
        for c in self.0.get(&(net, edge, None)).into_iter().flatten() { if c.s + 1.8 > s - half { if c.s - 1.8 < s + half { return None; } end = end.min(c.s - 1.8); } }
        (end > s + half).then_some(end - s - half)
    }
    fn new<'a>(nets: impl Iterator<Item = (Entity, &'a Net)>) -> Self {
        struct Part { key: (Entity, usize, Option<usize>), ends: [usize; 3], a: Vec3, b: Vec3, s: f32 }
        let mut parts: Vec<Part> = vec![];
        for (n, net) in nets { for (i, e) in net.edges.iter().enumerate() {
            parts.push(Part { key: (n, i, None), ends: [e.a, e.b, e.b], a: e.p, b: e.q, s: 0.0 });
            for t in &e.turns {
                let mut s = 0.0;
                for w in t.pts.windows(2) { parts.push(Part { key: (n, i, Some(t.to)), ends: [e.a, e.b, net.edges[t.to].b], a: w[0], b: w[1], s }); s += w[0].distance(w[1]); }
            }
        } }
        const SIDE: f32 = 8.0;
        let mut grid: HashMap<(i32, i32), Vec<usize>> = default();
        let (mut out, mut id) = (Self::default(), 0);
        let mut done: HashSet<(usize, usize)> = default();
        for (i, p) in parts.iter().enumerate() {
            let (lo, hi) = (p.a.min(p.b) / SIDE, p.a.max(p.b) / SIDE);
            for x in lo.x.floor() as i32..=hi.x.floor() as i32 { for z in lo.z.floor() as i32..=hi.z.floor() as i32 {
                let here = grid.entry((x, z)).or_default();
                for j in here.iter().copied() {
                    let o = &parts[j];
                    // Na mesma rede, quem divide um ponto ja se entende no cruzamento dele.
                    if o.key.0 == p.key.0 && o.ends.iter().any(|e| p.ends.contains(e)) { continue; }
                    let (u, v, w) = ((p.b - p.a).xz(), (o.b - o.a).xz(), (o.a - p.a).xz());
                    let k = u.perp_dot(v);
                    if k.abs() < 1e-4 { continue; }
                    let (t, q) = (w.perp_dot(v) / k, w.perp_dot(u) / k);
                    if !(0.0..1.0).contains(&t) || !(0.0..1.0).contains(&q) || (p.a.y + (p.b.y - p.a.y) * t - o.a.y - (o.b.y - o.a.y) * q).abs() > 2.5 || !done.insert((j, i)) { continue; }
                    let (sin, cos) = ((k / (u.length() * v.length())).abs().max(0.25), (u.dot(v) / (u.length() * v.length())).abs());
                    for (side, a, t, other) in [(0, p, t, o.key.0), (1, o, q, p.key.0)] { out.0.entry(a.key).or_default().push(Cross { other, id, side, s: a.s + a.a.distance(a.b) * t, sin, cos }); }
                    id += 1;
                }
                here.push(i);
            } }
        }
        for v in out.0.values_mut() { v.sort_by(|a, b| a.s.total_cmp(&b.s)); }
        out
    }
}
/// Vez que o objeto ja tem num cruzamento entre faixas, ate a traseira sair dele (`end`, em metros andados).
struct Zone { id: u32, side: usize, end: f32 }

/// Objeto que anda numa rede. Existe so enquanto anda.
#[derive(Component)]
pub struct Rider {
    /// Ordem de entrada na rede. Decide os empates: o numero interno do objeto muda com o que foi compilado junto, e com ele
    /// mudaria o resultado da mesma partida.
    born: u64,
    net: Entity,
    pub edge: usize,
    pub s: f32,
    pub v: f32,
    top: f32,
    /// Freio em m/s2.
    stop: f32,
    /// Proximas ligacoes. Vazio = para no fim desta.
    plan: VecDeque<usize>,
    roam: bool,
    goal: usize,
    /// Ja tem a vez no cruzamento da frente, e desde quando espera por ela.
    pass: bool,
    asked: Option<u32>,
    /// Metros fora da linha, agora e aonde quer chegar.
    off: f32,
    aim: f32,
    pub long: f32,
    wide: f32,
    /// Obstaculo que segura: metros livres, quem e, e ha quanto tempo.
    gap: f32,
    by: Option<Entity>,
    stuck: f32,
    look: u32,
    yaw: Option<f32>,
    /// Metros das ligacoes ja deixadas para tras: com `s`, quanto andou ao todo.
    base: f32,
    /// Vezes que ja tem onde a faixa cruza outra, e desde quando espera pela proxima.
    zones: Vec<Zone>,
    waits: Option<u32>,
}

/// Quantos ja entraram em alguma rede.
#[derive(Resource, Default)]
struct Born(u64);

pub fn plugin(app: &mut App) {
    app.init_resource::<Born>().init_resource::<Crossings>().add_systems(FixedUpdate, ((build, cross).chain().before(script::snapshot).before(pool::crowds), run.after(script::run).before(driver::steer)).run_if(running));
}

/// Objeto com `path_graph`.
#[derive(Component)]
pub struct Graph;
type Redrawn = (With<Graph>, Or<(Changed<GlobalTransform>, Changed<Obj>)>);
/// Monta a rede quando ela aparece ou muda de lugar.
fn build(mut cmd: Commands, q: Query<(Entity, &Obj), Redrawn>, at: TransformHelper, old: Query<&PathNet>, sc: Res<script::Scripts>) {
    for (e, o) in &q {
        let Some(g) = &o.def.components.path_graph else { continue };
        let net = Arc::new(Net::new(g, &at.compute_global_transform(e).unwrap_or_default()));
        let held = old.get(e).map(|n| n.held.iter().copied().filter(|e| *e < net.edges.len()).collect()).unwrap_or_default();
        sc.shared.lock().unwrap().nets.insert(o.def.id.clone(), net.clone());
        cmd.entity(e).try_insert(PathNet { net, held });
    }
}
/// Refaz os cruzamentos entre faixas quando alguma rede muda.
fn cross(fresh: Query<(), Changed<PathNet>>, all: Query<(Entity, &PathNet, &Obj)>, mut c: ResMut<Crossings>) {
    if fresh.is_empty() { return; }
    let mut nets: Vec<_> = all.iter().collect();
    nets.sort_by(|a, b| a.2.def.id.cmp(&b.2.def.id));
    *c = Crossings::new(nets.into_iter().map(|(e, n, _)| (e, &*n.net)));
}
pub fn hold(world: &mut World, id: &str, a: usize, b: usize, on: bool) {
    let Some(e) = world.resource::<Index>().0.get(id).copied() else { return };
    let Some(mut n) = world.get_mut::<PathNet>(e) else { return };
    let net = n.net.clone();
    for i in &net.out[a] { if net.edges[*i].b == b { if on { n.held.insert(*i); } else { n.held.remove(i); } } }
}

/// Comprimento e largura de quem anda, para guardar distancia.
fn size(o: &core::GameObject) -> (f32, f32) {
    let c = &o.components;
    let s = spawn::collider_shape(c).map(|s| s.1).or(c.mesh.as_ref().map(|m| m.size));
    s.map_or((0.5, 0.5), |s| (s[2] * o.scale[2], s[0] * o.scale[0]))
}

pub enum To { Roam, Point(usize) }
/// Poe o objeto na rede. Repetir o mesmo pedido so troca a velocidade. Devolve false se nao ha caminho.
pub fn order(world: &mut World, e: Entity, net: &str, to: To, speed: Option<f32>) -> bool {
    let Some(ne) = world.resource::<Index>().0.get(net).copied() else { return false };
    let Some(g) = world.get::<PathNet>(ne).map(|n| n.net.clone()) else { return false };
    let top = speed.unwrap_or_else(|| world.get::<Obj>(e).and_then(|o| o.def.components.nav_agent.as_ref()).map_or(if world.get::<Driver>(e).is_some() { 12.0 } else { 5.0 }, |a| a.speed));
    let (roam, goal) = match to { To::Roam => (true, 0), To::Point(i) => (false, i) };
    if let Some(mut r) = world.get_mut::<Rider>(e) && r.net == ne && r.roam == roam && r.goal == goal { r.bypass_change_detection().top = top; return true; }
    let pos = joint::pose(world, e).translation;
    let Some((edge, s)) = g.join(pos) else { return false };
    let (mut edge, mut s, mut plan) = (edge, s, VecDeque::new());
    if !roam {
        // Veiculo segue para onde aponta e so da meia-volta se nao houver outro jeito; o resto vira no lugar.
        let turned = joint::pose(world, e).rotation * Vec3::NEG_Z;
        let mut start: Vec<usize> = std::iter::once(edge).chain(g.edges[edge].back).collect();
        start.sort_by(|a, b| g.edges[*b].dir.dot(turned).total_cmp(&g.edges[*a].dir.dot(turned)));
        let r = if world.get::<Driver>(e).is_some() { let r = g.route(&start[..1], goal); if r.is_empty() { g.route(&start, goal) } else { r } } else { g.route(&start, goal) };
        let Some(first) = r.first() else { return false };
        if *first != edge { s = (pos - g.edges[*first].p).dot(g.edges[*first].dir).clamp(0.0, g.edges[*first].len); edge = *first; }
        plan = r[1..].to_vec().into();
    }
    let v = world.get::<LinearVelocity>(e).map_or(0.0, |v| v.0.dot(g.edges[edge].dir).clamp(0.0, top));
    leave(world, e);
    let Some((long, wide)) = world.get::<Obj>(e).map(|o| size(&o.def)) else { return false };
    let stop = if world.get::<Driver>(e).is_some() { 4.0 } else { (top * 1.5).clamp(3.0, 6.0) };
    let born = { let mut b = world.resource_mut::<Born>(); b.0 += 1; b.0 };
    world.entity_mut(e).insert(Rider { born, net: ne, edge, s, v, top, stop, plan, roam, goal, pass: false, asked: None, off: 0.0, aim: 0.0, long, wide, gap: f32::MAX, by: None, stuck: 0.0, look: (born % 6) as u32, yaw: None, base: 0.0, zones: vec![], waits: None });
    true
}
/// Muda quem ja anda de lugar na rede, sem criar nada: a multidao usa para trazer de longe para perto.
pub fn place(world: &mut World, e: Entity, edge: usize, s: f32, v: f32) {
    let Some(mut r) = world.get_mut::<Rider>(e) else { return };
    (r.edge, r.s, r.v, r.pass, r.asked, r.off, r.aim, r.gap, r.by, r.stuck, r.yaw, r.base, r.waits) = (edge, s, v, false, None, 0.0, 0.0, f32::MAX, None, 0.0, None, 0.0, None);
    r.plan.clear();
    r.zones.clear();
}
/// Outros pedidos de movimento saem de cena.
fn leave(world: &mut World, e: Entity) {
    world.entity_mut(e).remove::<life::Mover>();
    if let Some(mut a) = world.get_mut::<nav::Agent>(e) { a.go(None, None); }
    if let Some(mut d) = world.get_mut::<Driver>(e) { d.go(None, None); }
}
/// Altura do centro do objeto acima do chao.
pub fn foot(o: &core::GameObject, scene: Option<&core::Scene>) -> f32 {
    let c = &o.components;
    if let Some(v) = &c.vehicle {
        let low = v.wheels.iter().filter_map(|w| scene?.objects.iter().find(|o| o.id == w.object).map(|o| w.radius.unwrap_or(v.wheel_radius) - o.position[1])).fold(f32::MIN, f32::max);
        if low > f32::MIN { return low; }
    }
    match (spawn::collider_shape(c), &c.mesh) {
        (Some((core::Shape::Plane, _)), _) => 0.0,
        (Some((_, s)), _) => s[1] * o.scale[1] / 2.0,
        (None, Some(m)) => m.size[1] * o.scale[1] / 2.0,
        _ => 0.0,
    }
}

/// Lugar a `s` metros do comeco da ligacao, seguindo pela curva e pelas proximas.
fn at(net: &Net, r: &Rider, s: f32) -> (Vec3, Vec3) {
    let (mut e, mut s) = (r.edge, s);
    for next in r.plan.iter().map(Some).chain([None]) {
        let x = &net.edges[e];
        let Some(t) = next.and_then(|n| net.turn(e, *n)).filter(|_| s > x.len) else { break };
        s -= x.len;
        if s < t.len {
            for w in t.pts.windows(2) {
                let l = w[0].distance(w[1]);
                if s <= l || l == 0.0 && s <= 0.0 { let d = (w[1] - w[0]).normalize_or(x.dir); return (w[0] + d * s, d); }
                s -= l;
            }
            return (t.pts[8], net.edges[t.to].dir);
        }
        s -= t.len;
        e = t.to;
    }
    let x = &net.edges[e];
    (x.p + x.dir * s, x.dir)
}
/// Dois trajetos no mesmo cruzamento se encontram.
fn meets(net: &Net, a: (usize, usize), b: (usize, usize), wide: f32) -> bool {
    if a.0 == b.0 { return false; }
    if a.1 == b.1 { return true; }
    let (Some(x), Some(y)) = (net.turn(a.0, a.1), net.turn(b.0, b.1)) else { return true };
    x.pts.iter().any(|p| y.pts.windows(2).any(|w| {
        let d = w[1] - w[0];
        let t = ((*p - w[0]).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
        p.distance_squared(w[0] + d * t) < wide * wide
    }))
}

/// O que cada um mostra aos outros neste passo.
struct Seen { e: Entity, net: Entity, edge: usize, next: Option<usize>, s: f32, v: f32, long: f32, wide: f32, pos: Vec3, dir: Vec3, pass: bool, by: Option<Entity>, stuck: f32 }
#[derive(Default)]
struct Buf { order: Vec<(u64, Entity)>, halt: Vec<f32>, seen: Vec<Seen>, lanes: HashMap<(Entity, usize), Vec<usize>>, grid: HashMap<(i32, i32), Vec<usize>>, tick: u32 }
/// Quem esta no cruzamento ou espera nele: de onde vem, para onde vai, largura, e se ja tem a vez.
type Entry = (usize, usize, f32, bool);
/// Pedido de passagem onde faixas se cruzam: de quantos metros a frente ate quantos, e cada cruzamento com seu lado e fim.
struct Ask { rank: (i32, u32), who: usize, from: f32, body: f32, to: f32, ids: Vec<(u32, usize, f32)> }
const CELL: f32 = 4.0;
fn cell(p: Vec3) -> (i32, i32) { ((p.x / CELL).floor() as i32, (p.z / CELL).floor() as i32) }

type Body<'a> = (Entity, &'a Obj, &'a mut Rider, &'a mut Transform, Option<&'a RigidBody>, Option<&'a mut LinearVelocity>, Option<&'a mut AngularVelocity>, Option<&'a mut Driver>, Option<&'a ColliderAabb>, Option<&'a ChildOf>);
#[allow(clippy::too_many_arguments)] // sistema do Bevy
fn run(mut cmd: Commands, mut q: Query<Body>, nets: Query<&PathNet>, globals: Query<&GlobalTransform>, ups: Query<&ChildOf>, cams: Query<&GlobalTransform, With<Camera3d>>, sensors: Query<(), With<Sensor>>, moving: Query<&LinearVelocity, Without<Rider>>,
    space: SpatialQuery, sc: Res<script::Scripts>, names: Query<&Obj>, mut b: Local<Buf>, crossings: Res<Crossings>) {
    let b = &mut *b;
    if q.is_empty() { return; }
    b.tick = b.tick.wrapping_add(1);
    let tick = b.tick;
    b.seen.clear();
    for v in b.lanes.values_mut() { v.clear(); }
    if b.grid.len() > 4096 { b.grid.clear(); } else { for v in b.grid.values_mut() { v.clear(); } }
    let cam = cams.iter().next().map(|c| c.translation());
    let mut s = sc.shared.lock().unwrap();

    // 1. Quem anda onde. Ordem fixa, de entrada na rede: o resultado e o mesmo em todo teste e em toda compilacao.
    b.order.clear();
    b.order.extend(q.iter().map(|x| (x.2.born, x.0)));
    b.order.sort_unstable();
    for (_, e) in &b.order {
        let Ok((e, _, mut r, t, _, vel, _, car, _, up)) = q.get_mut(*e) else { continue };
        let r = r.bypass_change_detection();
        let Ok(n) = nets.get(r.net) else { cmd.entity(e).try_remove::<Rider>(); continue };
        let net = &*n.net;
        if r.edge >= net.edges.len() || r.plan.iter().any(|e| *e >= net.edges.len()) { cmd.entity(e).try_remove::<Rider>(); continue; }
        // Passeio: sempre com duas ligacoes sorteadas na frente.
        while r.roam && r.plan.len() < 2 {
            let t = &net.edges[*r.plan.back().unwrap_or(&r.edge)].turns;
            if t.is_empty() { break; }
            r.plan.push_back(t[((s.random() * t.len() as f32) as usize).min(t.len() - 1)].to);
        }
        let pos = up.and_then(|u| globals.get(u.parent()).ok()).map_or(t.translation, |g| g.transform_point(t.translation));
        if car.is_some() {
            // O veiculo anda com as proprias rodas: aqui so se mede onde ele esta.
            r.v = vel.map_or(0.0, |v| v.0.length());
            let (mut best, mut d) = (r.s, f32::MAX);
            for i in 0..=8 { let x = r.s + i as f32 * (0.1 + r.v * 0.01); let p = at(net, r, x).0.xz().distance_squared(pos.xz()); if p < d { (best, d) = (x, p); } }
            r.s = best;
        }
        b.seen.push(Seen { e, net: r.net, edge: r.edge, next: r.plan.front().copied(), s: r.s, v: r.v, long: r.long, wide: r.wide, pos, dir: at(net, r, r.s).1, pass: r.pass, by: r.by, stuck: r.stuck });
    }
    let Buf { seen, lanes, grid, halt, .. } = b;
    for (i, x) in seen.iter().enumerate() {
        lanes.entry((x.net, x.edge)).or_default().push(i);
        grid.entry(cell(x.pos)).or_default().push(i);
    }
    for v in lanes.values_mut() { v.sort_by(|a, b| seen[*a].s.total_cmp(&seen[*b].s)); }
    let lane = |n: Entity, e: usize| lanes.get(&(n, e)).map_or(&[][..], |v| v);

    // 2. A vez no cruzamento: prioridade da ligacao, depois quem chegou antes.
    let mut asks: Vec<(i32, u32, usize)> = vec![];
    for (i, x) in seen.iter().enumerate() {
        let Ok(n) = nets.get(x.net) else { continue };
        let net = &*n.net;
        let e = &net.edges[x.edge];
        let (Some(_), true, false) = (x.next, net.cross[e.b] , x.pass) else { continue };
        let Ok((_, _, mut r, ..)) = q.get_mut(x.e) else { continue };
        let r = r.bypass_change_detection();
        let line = e.len - x.s - x.long / 2.0;
        if line > x.v * x.v / (2.0 * r.stop) + 3.0 + r.top * 0.5 { continue; }
        // Passou da linha sem a vez (nasceu ali, ou foi empurrado): segue, para nao trancar o cruzamento.
        if line < -x.long / 2.0 - 0.5 { r.pass = true; continue; }
        if n.held.contains(&x.edge) { continue; }
        asks.push((-e.priority, *r.asked.get_or_insert(tick), i));
    }
    if !asks.is_empty() {
        asks.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(a.2.cmp(&b.2)));
        let key = |x: &Seen| nets.get(x.net).ok().map(|n| (x.net, n.net.edges[x.edge].b));
        let mut inside: HashMap<(Entity, usize), Vec<Entry>> = default();
        // Quem ja entrou na ligacao seguinte mas ainda tem a traseira no cruzamento tambem conta.
        for x in seen.iter().filter(|x| x.pass) { if let (Some(k), Some(f)) = (key(x), x.next) { inside.entry(k).or_default().push((x.edge, f, x.wide, true)); } }
        for (_, _, i) in asks {
            let x = &seen[i];
            let Ok(n) = nets.get(x.net) else { continue };
            let net = &*n.net;
            let (Some(k), Some(f)) = (key(x), x.next) else { continue };
            let list = inside.entry(k).or_default();
            // So entra quem cabe do outro lado.
            let ahead = list.iter().filter(|h| h.1 == f && h.3).count() as f32;
            let full = lane(x.net, f).first().is_some_and(|j| { let o = &seen[*j]; o.v < 1.0 && o.s - o.long / 2.0 < (x.long + 0.8) * (ahead + 1.0) });
            if full { continue; }
            let free = !list.iter().any(|h| meets(net, (x.edge, f), (h.0, h.1), (x.wide + h.2) / 2.0 + 0.3))
                && !lane(x.net, f).first().is_some_and(|j| { let o = &seen[*j]; o.s < o.long / 2.0 && o.edge == f && o.v < 0.3 });
            list.push((x.edge, f, x.wide, free));
            if free && let Ok((_, _, mut r, ..)) = q.get_mut(x.e) { let r = r.bypass_change_detection(); (r.pass, r.asked) = (true, None); }
        }
    }

    // 3. A vez onde uma faixa cruza outra. Quem chega pede de uma vez tudo o que atravessa sem lugar para parar no meio.
    halt.clear();
    halt.resize(seen.len(), f32::MAX);
    if !crossings.0.is_empty() {
        // De cada lado: quem tem a vez, e se ha alguem esperando ha mais tempo.
        let mut state: HashMap<u32, ([u32; 2], [bool; 2])> = default();
        let mut asks: Vec<Ask> = vec![];
        // O corpo, e o lugar a deixar para ele. Virando, quem e comprido ocupa mais largura: a frente abre e a traseira varre.
        let mut widest: HashMap<Entity, [f32; 2]> = default();
        for x in seen.iter() { let w = widest.entry(x.net).or_default(); for (w, k) in w.iter_mut().zip([0.1, 0.2]) { *w = w.max(x.wide / 2.0 + x.long * k); } }
        for (i, x) in seen.iter().enumerate() {
            let (Ok((_, _, mut r, ..)), Ok(n)) = (q.get_mut(x.e), nets.get(x.net)) else { continue };
            let r = r.bypass_change_detection();
            let (half, run) = (r.long / 2.0, r.base + r.s);
            r.zones.retain(|z| run - half < z.end);
            for z in &r.zones { state.entry(z.id).or_default().0[z.side] += 1; }
            let reach = r.v * r.v / (2.0 * r.stop) + half + 2.0 + r.top * 0.5;
            let mut ask: Option<Ask> = None;
            let (mut d, mut e) = (-r.s, r.edge);
            'path: for next in r.plan.iter().map(|e| Some(*e)).chain([None]) {
                let len = n.net.edges[e].len;
                for (part, base) in [(None, d), (next, d + len)] {
                    if part.is_none() && base > d { break; }
                    for c in crossings.0.get(&(x.net, e, part)).into_iter().flatten() {
                        // Espaco para o mais largo que anda na outra rede, com folga.
                        let w = widest.get(&c.other).copied().unwrap_or([0.3; 2]);
                        let wide = (w[1] + 0.45 + r.wide / 2.0 * c.cos) / c.sin;
                        // Onde os corpos se tocam mesmo, sem a folga.
                        let body = base + c.s - (w[0] + r.wide / 2.0 * c.cos) / c.sin;
                        let (from, to) = (base + c.s - wide, base + c.s + wide);
                        if to + half < 0.0 || r.zones.iter().any(|z| z.id == c.id) { continue; }
                        match &mut ask {
                            Some(a) if from < a.to + r.long + 0.4 => { a.to = a.to.max(to); a.from = a.from.min(from); a.body = a.body.min(body); a.ids.push((c.id, c.side, run + to)); }
                            Some(_) => break 'path,
                            None if from > reach => break 'path,
                            None => ask = Some(Ask { rank: (-n.net.edges[r.edge].priority, 0), who: i, from, body, to, ids: vec![(c.id, c.side, run + to)] }),
                        }
                    }
                }
                let Some(t) = next.and_then(|f| n.net.turn(e, f)) else { break };
                d += len + t.len;
                e = t.to;
                if ask.is_none() && d > reach { break; }
            }
            if let Some(mut a) = ask { a.rank.1 = *r.waits.get_or_insert(tick); asks.push(a); } else { r.waits = None; }
        }
        asks.sort_by(|a, b| a.rank.cmp(&b.rank).then(a.who.cmp(&b.who)));
        for a in asks {
            let x = &seen[a.who];
            let half = x.long / 2.0;
            // Ja esta em cima (nasceu ali, ou foi empurrado): segue para sair. Quem esta so na folga, como na esquina, espera.
            let inside = a.body < 0.0;
            let busy = a.ids.iter().any(|(id, side, _)| state.get(id).is_some_and(|s| s.0[1 - side] > 0 || s.1[1 - side]));
            // Quem vai na frente esta parado logo depois: espera fora, para nao trancar a outra faixa.
            let own = lane(x.net, x.edge);
            let lead = own.iter().position(|j| *j == a.who).and_then(|k| own.get(k + 1)).map(|j| (&seen[*j], seen[*j].s - x.s));
            let full = lead.is_some_and(|(o, d)| o.v < 1.0 && d > a.from && d - o.long / 2.0 < a.to + x.long + 0.5);
            if !inside && (busy || full) {
                halt[a.who] = a.from - half - 0.1 - half * 0.2;
                if !full { for (id, side, _) in &a.ids { state.entry(*id).or_default().1[*side] = true; } }
                continue;
            }
            for (id, side, _) in &a.ids { state.entry(*id).or_default().0[*side] += 1; }
            if let Ok((_, _, mut r, ..)) = q.get_mut(x.e) { let r = r.bypass_change_detection(); r.waits = None; r.zones.extend(a.ids.iter().map(|(id, side, end)| Zone { id: *id, side: *side, end: *end })); }
        }
    }

    // 4. Cada um escolhe a velocidade e anda.
    for (i, x) in seen.iter().enumerate() {
        let far = cam.is_some_and(|c| c.distance_squared(x.pos) > NEAR * NEAR);
        let Ok((me, o, mut r, mut t, body, vel, spin, car, aabb, up)) = q.get_mut(x.e) else { continue };
        let skip = far && car.is_none();
        if skip && !(tick + i as u32).is_multiple_of(SKIP) { continue; }
        let dt = if skip { DT * SKIP as f32 } else { DT };
        let r = r.bypass_change_detection();
        let Ok(n) = nets.get(r.net) else { continue };
        let net = &*n.net;
        let e = &net.edges[r.edge];
        let stop = r.stop;
        let until = |d: f32, v: f32| (v * v + 2.0 * stop * d.max(0.0)).sqrt() * (d > 0.0 || v > 0.0) as u8 as f32;
        let half = r.long / 2.0;
        let see = r.v * r.v / (2.0 * stop) + half + 1.5;
        let mut want = r.top.min(e.limit);
        // O veiculo demora um pouco para responder ao freio.
        let slack = if car.is_some() { r.v * 0.15 + 0.2 } else { 0.0 };

        // As proximas curvas, ligacoes e quem esta nelas.
        let own = lane(r.net, r.edge);
        let rank = own.iter().position(|j| *j == i).unwrap_or(0);
        let mut lead = own.get(rank + 1).map(|j| (&seen[*j], seen[*j].s - r.s));
        let mut base = e.len - r.s;
        let mut cur = r.edge;
        for next in &r.plan {
            let Some(t) = net.turn(cur, *next) else { break };
            want = want.min(if base > 0.0 { until(base, t.limit) } else { t.limit });
            base += t.len;
            if lead.is_none() && let Some(j) = lane(r.net, *next).first() { lead = Some((&seen[*j], base + seen[*j].s)); }
            if base > see + 2.0 { break; }
            want = want.min(until(base, net.edges[*next].limit));
            // O cruzamento depois deste ainda nao foi pedido: chega nele podendo parar.
            let f = &net.edges[*next];
            base += f.len;
            if net.cross[f.b] { want = want.min(until(base - half, 0.0)); }
            cur = *next;
        }
        if let Some((l, d)) = lead && l.e != me { 
            let gap = d - half - l.long / 2.0 - 0.3 - half * 0.4;
            // Perto demais: abre espaco em vez de so acompanhar.
            want = want.min(if gap > 0.0 { until(gap, l.v) } else { l.v * 0.6 });
        }
        // A vez, o semaforo do script e o fim do trajeto.
        let line = e.len - r.s - half;
        let held = n.held.contains(&r.edge);
        if held && line > -0.5 && (!r.pass || r.v * r.v / (2.0 * stop) < line + 0.5) { (r.pass, r.asked) = (false, None); want = want.min(until(line, 0.0)); }
        else if net.cross[e.b] && !r.pass && !r.plan.is_empty() { want = want.min(until(line, 0.0)); }
        if halt[i] < f32::MAX { want = want.min(until(halt[i] - slack, 0.0)); }
        let last = r.plan.is_empty();
        let end = e.len + e.tail - r.s;
        if last { want = want.min(until(end, 0.0).max(0.2)); }

        // O que esta parado no caminho, e quem cruza vindo de outra rede. So de perto.
        if far { (r.gap, r.by, r.aim) = (f32::MAX, None, 0.0); }
        else {
            r.look += 1;
            if r.look >= 6 {
                r.look = 0;
                (r.gap, r.by, r.aim) = look(r, net.room, see + 0.5, |r, off, from, to| ahead(net, r, off, from, to, &space, &sensors, &ups, seen, grid, i));
            } else if r.gap < f32::MAX { r.gap -= r.v * dt; }
            if r.gap < f32::MAX { let v = r.by.and_then(|e| moving.get(e).ok()).map_or(0.0, |v| v.0.dot(x.dir).max(0.0)); want = want.min(until(r.gap - 0.4 - half * 0.3, v)); }
        }
        if r.by.is_some() && r.v < 0.2 {
            let was = r.stuck;
            r.stuck += dt;
            if was < PATIENCE && r.stuck >= PATIENCE && let Some(by) = r.by.and_then(|e| names.get(e).ok()) { s.blocked.push((o.def.id.clone(), by.def.id.clone())); }
        } else if r.by.is_none() { r.stuck = 0.0; }
        let turn = (r.v.max(0.3) * 0.6).min(1.5) * dt;
        r.off += (r.aim - r.off).clamp(-turn, turn);

        // Anda.
        let arrive = last && end < if car.is_some() { half.max(1.0) } else { 0.06 };
        if let Some(mut d) = car {
            // Mira perto, e puxa de volta o que ja saiu da linha: mirando longe, ele cortaria a curva por cima da calcada.
            let (p, dir) = at(net, r, r.s + half.max(1.5) + r.v * 0.3);
            let (line, d0) = at(net, r, r.s);
            let p = p + right(d0) * ((line - x.pos).dot(right(d0)) + r.off) * 0.5;
            d.bypass_change_detection().guide(p + right(dir) * r.off, if arrive { 0.0 } else { want });
        } else {
            let acc = (r.top).clamp(1.5, 4.0);
            let v = r.v + (want - r.v).clamp(-stop * 2.0 * dt, acc * dt);
            let parent = up.and_then(|u| globals.get(u.parent()).ok()).map(|g| g.affine());
            let foot = match aabb { Some(b) if b.min.y.is_finite() && b.min.y <= x.pos.y && b.max.y >= x.pos.y => x.pos.y - b.min.y, _ => self::foot(&o.def, None) };
            let falls = body.is_some_and(|b| b.is_dynamic());
            let (p0, d0) = at(net, r, r.s);
            let away = { let d = p0 + right(d0) * r.off + Vec3::Y * foot - x.pos; if falls { d.with_y(0.0) } else { d } };
            // Fora da linha (entrou agora, ou levou um empurrao): primeiro volta, depois avanca.
            r.v = v;
            if away.length() < 0.5 + v * dt * 2.0 { r.s += v * dt; }
            let (p, d) = at(net, r, r.s);
            let to = p + right(d) * r.off + Vec3::Y * foot - x.pos;
            let to = if falls { to.with_y(0.0) } else { to };
            let step = to.clamp_length_max((v * 1.5).max(r.top) * dt);
            match (body, vel) {
                (Some(_), Some(mut l)) => { let w = step / dt; l.0 = if falls { w.with_y(l.0.y) } else { w }; }
                _ => { let w = x.pos + step; t.translation = parent.map_or(w, |g| g.inverse().transform_point3(w)); }
            }
            if step.with_y(0.0).length() > 0.02 * dt / DT * 0.1 && v > 0.05 {
                let d = if away.length() > 0.6 { step.normalize_or(d) } else { (at(net, r, r.s + half * 0.6 + 0.1).0 - at(net, r, r.s - half * 0.6).0).normalize_or(d) };
                let now = *r.yaw.get_or_insert_with(|| t.rotation.to_euler(EulerRot::YXZ).0);
                let diff = ((-d.x).atan2(-d.z) - now + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                let yaw = now + diff * (1.0 - (-10.0 * dt).exp());
                // Quem e comprido acompanha a subida; gente fica em pe.
                let pitch = if r.long > 1.5 && !falls { d.y.clamp(-1.0, 1.0).asin() } else { 0.0 };
                if diff.abs() > 0.001 || pitch != 0.0 {
                    let q = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
                    t.rotation = parent.map_or(q, |g| g.to_scale_rotation_translation().1.inverse() * q);
                }
                r.yaw = Some(yaw);
                if let Some(mut a) = spin { a.0 = Vec3::ZERO; }
            }
        }
        // Troca de ligacao.
        while let Some(next) = r.plan.front().copied() {
            let full = net.edges[r.edge].len + net.turn(r.edge, next).map_or(0.0, |t| t.len);
            if r.s < full { break; }
            r.s -= full;
            r.base += full;
            r.edge = next;
            r.plan.pop_front();
            (r.pass, r.asked) = (false, None);
        }
        if arrive {
            s.reached.push((o.def.id.clone(), true));
            cmd.entity(me).queue_silenced(|mut w: EntityWorldMut| { let e = w.id(); w.world_scope(|w| { self::stop(w, e); }); });
        }
    }
}
/// Confere a linha e, se algo estiver nela, procura o menor desvio livre. Devolve os metros livres, quem segura e o desvio.
fn look(r: &Rider, room: f32, reach: f32, blocked: impl Fn(&Rider, f32, f32, f32) -> Option<(f32, Entity, bool)>) -> (f32, Option<Entity>, f32) {
    let half = r.long / 2.0;
    const CLEAR: (f32, Option<Entity>) = (f32::MAX, None);
    let put = |h: Option<(f32, Entity, bool)>, aim: f32| { let (g, b) = h.map_or(CLEAR, |h| (h.0, Some(h.1))); (g, b, aim) };
    // Para voltar a linha, ela tem de estar livre tambem ao lado: o obstaculo pode estar ali.
    let first = blocked(r, 0.0, if r.aim == 0.0 { half } else { -half - 0.8 }, reach);
    // Quem esta passando nao se contorna: espera-se.
    if first.is_none_or(|h| !h.2) || room <= 0.0 { return put(first, 0.0); }
    let from = half.min(0.3);
    // Ja desviando: continua no mesmo desvio enquanto ele servir.
    if r.aim != 0.0 && blocked(r, r.aim, from, reach).is_none() { return put(None, r.aim); }
    let side = if r.aim < 0.0 { -1.0 } else { 1.0 };
    let n = (room / 0.4).ceil() as i32;
    match (1..=n).flat_map(|k| [side, -side].map(|d| d * (k as f32 * 0.4).min(room))).find(|o| blocked(r, *o, from, reach + 1.0).is_none()) {
        Some(o) => put(None, o),
        None if r.aim != 0.0 => put(blocked(r, r.aim, from, reach), r.aim),
        None => put(first, 0.0),
    }
}

/// Primeiro obstaculo no caminho, deslocado `off` metros da linha: metros livres da frente do objeto ate ele,
/// quem e, e se da para contornar.
#[allow(clippy::too_many_arguments)]
fn ahead(net: &Net, r: &Rider, off: f32, from: f32, to: f32, space: &SpatialQuery, sensors: &Query<(), With<Sensor>>, ups: &Query<&ChildOf>, seen: &[Seen], grid: &HashMap<(i32, i32), Vec<usize>>, me: usize) -> Option<(f32, Entity, bool)> {
    let my = &seen[me];
    let half = r.long / 2.0;
    // Depois do fim do trajeto nao interessa.
    let to = if r.plan.is_empty() { let e = &net.edges[r.edge]; to.min(e.len + e.tail - r.s + half) } else { to };
    let line = |s: f32| { let (p, d) = at(net, r, r.s + s); p + right(d) * off };
    // Gente e veiculos da rede: os da mesma fila ja foram vistos; aqui entram os de outra rede e os que vem de frente.
    let mut best: Option<(f32, Entity, bool)> = None;
    let mut d = from.max(half);
    while d <= to {
        let p = line(d);
        let c = cell(p);
        for k in [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 0), (0, 1), (1, -1), (1, 0), (1, 1)] {
            for j in grid.get(&(c.0 + k.0, c.1 + k.1)).into_iter().flatten() {
                let o = &seen[*j];
                let facing = o.net == my.net && net.edges[my.edge].back == Some(o.edge);
                if *j == me || (o.net == my.net && !facing) || (o.pos.y - my.pos.y).abs() > 3.0 { continue; }
                // Faixas que se cruzam ja tem a vez combinada (Crossings).
                if !facing && o.dir.dot(my.dir).abs() < 0.9 { continue; }
                if o.by == Some(my.e) && my.stuck > 1.5 && me < *j { continue; }
                let x = (p - o.pos).with_y(0.0);
                let (a, s) = (x.dot(o.dir), x.dot(right(o.dir)).abs());
                let w = r.wide / 2.0 + if facing { 0.05 } else { 0.2 };
                if a.abs() < o.long / 2.0 + w && s < o.wide / 2.0 + w && best.is_none_or(|b| d - half < b.0) { best = Some((d - half, o.e, facing || o.v < 0.1)); }
            }
        }
        if best.is_some() { break; }
        d += 0.5;
    }
    // O resto do mundo: raios na altura do corpo, dos dois lados.
    let (a, b) = (line(from), line(to));
    let up = Vec3::Y * (my.pos.y - at(net, r, r.s).0.y).clamp(0.3, 1.0);
    let Ok(dir) = Dir3::new(b - a) else { return best };
    let reach = a.distance(b);
    let w = right(*dir) * (r.wide * 0.45);
    let rays = [Vec3::ZERO, w, -w];
    for o in &rays[..if r.wide > 0.3 { 3 } else { 1 }] {
        let h = space.cast_ray_predicate(a + up + *o, dir, reach, true, &SpatialQueryFilter::default(), &|e| {
            if sensors.contains(e) { return false; }
            let mut x = e;
            loop { if seen[me].e == x || seen.iter().any(|s| s.e == x) { return false; } match ups.get(x) { Ok(u) => x = u.parent(), Err(_) => return true } }
        });
        if let Some(h) = h && h.normal.y < 0.5 && best.is_none_or(|b| h.distance + from - half < b.0) { best = Some((h.distance + from - half, h.entity, true)); }
    }
    best
}

/// Sai da rede e para onde estiver.
pub fn stop(world: &mut World, e: Entity) -> bool {
    let Ok(mut w) = world.get_entity_mut(e) else { return false };
    if w.take::<Rider>().is_none() { return false; }
    let falls = world.get::<RigidBody>(e).is_some_and(|b| b.is_dynamic());
    if let Some(mut d) = world.get_mut::<Driver>(e) {
        d.go(None, None);
        if let Some(mut c) = world.get_mut::<vehicle::Vehicle>(e) { (c.throttle, c.steer, c.brake) = (0.0, 0.0, 1.0); }
    } else if let Some(mut v) = world.get_mut::<LinearVelocity>(e) { v.0 = if falls { v.0 * Vec3::Y } else { Vec3::ZERO }; }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn net(points: &[[f32; 3]], links: &[(u32, u32, bool)], side: f32) -> Net {
        let g = core::PathGraph { points: points.to_vec(), links: links.iter().map(|l| core::PathLink { a: l.0, b: l.1, one_way: l.2, ..default() }).collect(), side, ..default() };
        Net::new(&g, &GlobalTransform::IDENTITY)
    }
    #[test]
    fn routes_respect_one_way_and_lanes() {
        // Quadrado 0-1-2-3 com 0>1 so de ida.
        let n = net(&[[0., 0., 0.], [20., 0., 0.], [20., 0., 20.], [0., 0., 20.]], &[(0, 1, true), (1, 2, false), (2, 3, false), (3, 0, false)], 1.0);
        assert_eq!(n.find(0, 1), [0, 1]);
        assert_eq!(n.find(1, 0), [1, 2, 3, 0], "a mao unica nao volta");
        assert_eq!(n.find(2, 2), [2]);
        // Mao dupla: cada sentido na sua direita, 2 m um do outro.
        let (a, b) = (&n.edges[1], &n.edges[2]);
        assert!((a.p.x - 19.0).abs() < 0.01 && (b.p.x - 21.0).abs() < 0.01, "{} {}", a.p, b.p);
    }
    #[test]
    fn crossing_paths_meet_and_parallel_ones_do_not() {
        let n = net(&[[0., 0., 0.], [0., 0., -30.], [0., 0., 30.], [-30., 0., 0.], [30., 0., 0.]], &[(0, 1, false), (0, 2, false), (0, 3, false), (0, 4, false)], 2.0);
        let e = |a, b| n.edges.iter().position(|e| e.a == a && e.b == b).unwrap();
        let (north, south, east) = ((e(2, 0), e(0, 1)), (e(1, 0), e(0, 2)), (e(3, 0), e(0, 4)));
        assert!(meets(&n, north, east, 2.2) && meets(&n, south, east, 2.2));
        assert!(!meets(&n, north, south, 2.2), "cada um na sua mao");
        assert!(n.edges[e(1, 0)].turns.iter().all(|t| t.to != e(0, 1)), "sem meia-volta no meio da rede");
    }
}
