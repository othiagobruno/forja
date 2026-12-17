//! Camera de cinema (`camera_rig`, docs/EFEITOS.md): segue com suavidade, folga, adianto e limites, olha para
//! um objeto, treme, faz zoom suave, passa para o ponto de vista de outro objeto e cobre a tela com uma cor (fade).
//!
//! A camera guarda a pose "de casa" (a que seguir e olhar calculam) separada da que aparece: a tremida e a
//! troca de camera se somam por cima e nunca entram na conta do seguir. Quem mexe na camera por fora (script,
//! move_to) vira a nova casa. No editor parado nada disto roda.
//!
//! O trilho (`camera_rail`) leva a camera por pontos numa curva suave (Catmull-Rom), com velocidade igual em
//! todo o caminho; no fim volta para casa em `blend_time` segundos.
use crate::*;
use forja_core::curve::Curve as Curva;
use std::time::{Duration, Instant};

/// Pedido de script para a camera.
pub enum Order {
    /// Segue este objeto ("" para de seguir), com a distancia dada ou a atual.
    Follow(String, Option<Vec3>),
    /// Olha para este objeto ("" para de olhar).
    Look(String),
    Shake(f32, f32),
    Zoom(f32, f32),
    /// Vai para o ponto de vista deste objeto em tantos segundos; o id da propria camera volta para casa.
    To(String, f32, Curva),
    /// Cor, alfa final e segundos.
    Fade([f32; 3], f32, f32),
    /// Passeio pelo trilho deste objeto.
    Rail(String),
    /// Para o passeio e volta para casa.
    RailStop,
}
/// Objeto com trilho que comeca sozinho quando o jogo roda.
#[derive(Component)]
pub struct PendingRail;

/// O que `camera_info()` le no script.
#[derive(Clone, Default)]
pub struct Info { pub zoom: f32, pub shake: f32, pub fade: f32, pub view: String, pub follow: String, pub look: String, pub rail: String }

#[derive(Clone, Copy, PartialEq)]
enum Lens { Fov, Ortho, Other }

/// Troca de camera. Comeco e lente se acertam no primeiro quadro, com a camera ja medida.
struct Shot { id: String, to: Option<Entity>, from: Option<Transform>, lens: Option<(bool, f32)>, lens_from: f32, lens_to: f32, at: f32, secs: f32, ease: Curva }

/// Passeio pelo trilho: o caminho vira uma lista de pontos com a distancia acumulada, medida uma vez.
struct Ride { id: String, samples: Vec<Vec3>, dist: Vec<f32>, look: Option<String>, curve: Curva, secs: f32, looped: bool, blend: f32, at: f32, turn: Option<Quat> }
impl Ride {
    fn new(id: String, pts: &[Vec3], d: &core::CameraRail) -> Self {
        let mut samples = vec![];
        if pts.len() == 1 { samples.push(pts[0]); }
        for i in 0..pts.len().saturating_sub(1) {
            let p = |j: isize| pts[(i as isize + j).clamp(0, pts.len() as isize - 1) as usize];
            let (p0, p1, p2, p3) = (p(-1), p(0), p(1), p(2));
            for k in 0..SEG { samples.push(catmull(p0, p1, p2, p3, k as f32 / SEG as f32)); }
        }
        if let Some(l) = pts.last() && pts.len() > 1 { samples.push(*l); }
        let mut dist = vec![0.0];
        for w in samples.windows(2) { dist.push(dist.last().unwrap() + w[0].distance(w[1])); }
        Self { id, samples, dist, look: d.look_at.clone(), curve: d.curve, secs: d.duration.max(0.01), looped: d.looped, blend: d.blend_time.max(0.0), at: 0.0, turn: None }
    }
    /// Ponto a uma fracao `f` (0 a 1) do comprimento do trilho.
    fn at_frac(&self, f: f32) -> Vec3 {
        let total = *self.dist.last().unwrap_or(&0.0);
        if self.samples.len() < 2 || total <= 0.0 { return self.samples.first().copied().unwrap_or_default(); }
        let d = f.clamp(0.0, 1.0) * total;
        let i = self.dist.partition_point(|x| *x < d).clamp(1, self.samples.len() - 1);
        let k = (d - self.dist[i - 1]) / (self.dist[i] - self.dist[i - 1]).max(1e-6);
        self.samples[i - 1].lerp(self.samples[i], k)
    }
    fn done(&self) -> bool { !self.looped && self.at >= self.secs }
}
/// Pontos por trecho entre dois pontos do trilho.
const SEG: usize = 24;
fn catmull(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let (t2, t3) = (t * t, t * t * t);
    0.5 * (2.0 * p1 + (p2 - p0) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2 + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3)
}

#[derive(Component)]
pub struct Rig {
    pub def: core::CameraRig,
    offset: Option<Vec3>,
    /// Pose sem tremida nem troca de camera.
    home: Option<Transform>,
    /// O que foi escrito no Transform no ultimo quadro: se mudou, alguem mexeu na camera por fora.
    written: Option<Transform>,
    /// Pose mostrada sem a tremida: comeco de uma troca de camera.
    view: Option<Transform>,
    /// Onde o alvo estava, para o adianto.
    last_target: Option<Vec3>,
    lead: Vec3,
    lens: Option<(Lens, f32)>,
    /// Lente antes do zoom (fov em radianos ou altura da camera 2D).
    now_lens: f32,
    zoom: (f32, f32, f32, f32),
    shake: (f32, f32, f32),
    clock: f32,
    shot: Option<Shot>,
    ride: Option<Ride>,
    started: bool,
}
impl Rig {
    pub fn new(def: core::CameraRig) -> Self {
        Self { offset: def.offset.map(Vec3::from), def, home: None, written: None, view: None, last_target: None, lead: Vec3::ZERO, lens: None, now_lens: 0.0,
            zoom: (1.0, 1.0, 0.0, 0.0), shake: (0.0, 0.0, 0.0), clock: 0.0, shot: None, ride: None, started: false }
    }
    fn zoom_now(&self) -> f32 { let (from, to, at, secs) = self.zoom; if secs <= 0.0 || at >= secs { to } else { from + (to - from) * tween::smooth(at / secs) } }
    /// Forca da tremida agora: cai ate zero no tempo pedido.
    fn shake_now(&self) -> f32 { let (force, left, secs) = self.shake; if left <= 0.0 || secs <= 0.0 { 0.0 } else { force * (left / secs).powi(2) } }
}

/// Cor que cobre a tela, por cima de tudo, e passa de uma cena para outra.
#[derive(Resource, Default)]
pub struct Curtain { rgb: [f32; 3], from: f32, to: f32, at: f32, secs: f32, pub alpha: f32, node: Option<Entity> }

/// Tempo gasto pela camera, para o relatorio do `forja run`.
#[derive(Resource, Default)]
pub struct Cost { pub total: Duration, pub frames: u32 }

pub fn plugin(app: &mut App) {
    app.init_resource::<Curtain>().init_resource::<Cost>()
        .add_systems(PostUpdate, (autoplay.run_if(any_with_component::<PendingRail>), run, curtain).chain().before(TransformSystems::Propagate));
}

/// Liga os trilhos com `autoplay` quando o jogo roda (no editor parado esperam o Jogar).
fn autoplay(world: &mut World) {
    if world.contains_resource::<EditMode>() { return; }
    let list: Vec<(Entity, String)> = world.query_filtered::<(Entity, &Obj), With<PendingRail>>().iter(world).map(|(e, o)| (e, o.def.id.clone())).collect();
    for (e, id) in list { world.entity_mut(e).remove::<PendingRail>(); order(world, Order::Rail(id)); }
}

/// Liga a camera de cinema no objeto da camera, se ainda nao tiver. Herda o `camera.follow` antigo.
fn ensure(world: &mut World) -> Option<Entity> {
    let cam = world.query_filtered::<Entity, (With<Camera3d>, With<Obj>)>().iter(world).next()?;
    if world.get::<Rig>(cam).is_some() { return Some(cam); }
    let mut def = world.get::<Obj>(cam).and_then(|o| o.def.components.camera_rig.clone()).unwrap_or_default();
    let mut offset = None;
    if let Some(f) = world.entity_mut(cam).take::<fx::Follow>() {
        def.follow = Some(f.target);
        def.smooth = 3.0 / f.speed.max(0.01);
        offset = f.offset;
    }
    let mut r = Rig::new(def);
    r.offset = r.offset.or(offset);
    world.entity_mut(cam).insert(r);
    Some(cam)
}

pub fn order(world: &mut World, o: Order) {
    if let Order::Fade(rgb, to, secs) = o {
        let mut c = world.resource_mut::<Curtain>();
        let from = c.alpha;
        (c.rgb, c.from, c.to, c.at, c.secs) = (rgb, from, to.clamp(0.0, 1.0), 0.0, secs.max(0.0));
        return;
    }
    let Some(cam) = ensure(world) else { script::error(world, "a cena nao tem camera".into()); return };
    let found = |w: &World, id: &str| w.resource::<Index>().0.get(id).copied();
    let lens_of = |w: &World, id: &str| -> Option<(bool, f32)> {
        let c = w.resource::<Current>().scene.as_ref()?.objects.iter().find(|o| o.id == id)?.components.camera.clone()?;
        Some(match c.orthographic { Some(h) => (true, h), None => (false, c.fov.to_radians()) })
    };
    let view = match &o { Order::To(id, ..) if found(world, id) != Some(cam) => lens_of(world, id), _ => None };
    let target = match &o { Order::To(id, ..) | Order::Rail(id) => found(world, id), _ => None };
    // Pontos do trilho no mundo, a partir do objeto que tem o trilho.
    let ride = match (&o, target) {
        (Order::Rail(id), Some(e)) => {
            let Some(d) = world.get::<Obj>(e).and_then(|x| x.def.components.camera_rail.clone()) else { script::error(world, format!("'{id}' nao tem camera_rail")); return };
            let t = if world.get::<ChildOf>(e).is_some() { world.get::<GlobalTransform>(e).map(|g| g.compute_transform()) } else { world.get::<Transform>(e).copied() }.unwrap_or_default();
            let pts: Vec<Vec3> = d.points.iter().map(|p| t.transform_point(Vec3::from(*p))).collect();
            if pts.is_empty() { script::error(world, format!("o trilho de '{id}' nao tem pontos")); return; }
            Some(Ride::new(id.clone(), &pts, &d))
        }
        _ => None,
    };
    let mut r = world.get_mut::<Rig>(cam).expect("ensure acabou de ligar");
    match o {
        Order::Follow(id, off) => {
            r.def.follow = (!id.is_empty()).then_some(id);
            r.offset = off;
            r.last_target = None;
        }
        Order::Look(id) => r.def.look_at = (!id.is_empty()).then_some(id),
        Order::Shake(force, secs) => {
            // Uma tremida por cima de outra fica com a mais forte.
            let force = force.max(r.shake_now());
            r.shake = (force, secs.max(r.shake.1), secs.max(r.shake.1));
        }
        Order::Zoom(to, secs) => { let from = r.zoom_now(); r.zoom = (from, to.max(0.01), 0.0, secs.max(0.0)); }
        Order::To(id, secs, ease) => {
            let Some(e) = target else { return };
            let to = (e != cam).then_some(e);
            r.ride = None;
            r.shot = Some(Shot { id: if to.is_some() { id } else { String::new() }, to, from: None, lens: view, lens_from: f32::NAN, lens_to: f32::NAN, at: 0.0, secs: secs.max(0.0), ease });
        }
        Order::Rail(_) => { r.shot = None; r.ride = ride; }
        Order::RailStop => if let Some(ride) = r.ride.take() { r.shot = Some(back_home(ride.blend)); },
        Order::Fade(..) => unreachable!(),
    }
}

/// Volta para a pose de casa a partir do que aparece agora.
fn back_home(secs: f32) -> Shot { Shot { id: String::new(), to: None, from: None, lens: None, lens_from: f32::NAN, lens_to: f32::NAN, at: 0.0, secs, ease: Curva::Smooth } }

type Cams<'a> = (&'a mut Rig, &'a mut Transform, &'a mut Projection);
type Poses<'a> = (&'a Transform, &'a GlobalTransform, Has<ChildOf>);

#[allow(clippy::too_many_arguments)] // sistema do Bevy: cada parametro e um recurso
fn run(mut cams: Query<Cams>, others: Query<Poses, Without<Rig>>, ix: Res<Index>, time: Res<Time<Virtual>>, edit: Option<Res<EditMode>>,
    mut curtain: ResMut<Curtain>, mut cost: ResMut<Cost>, sc: Option<Res<script::Scripts>>) {
    if edit.is_some() || cams.is_empty() { return; }
    let t0 = Instant::now();
    let dt = time.delta_secs();
    let pose = |id: &str| -> Option<Transform> {
        let (t, g, child) = others.get(*ix.0.get(id)?).ok()?;
        Some(if child { g.compute_transform() } else { *t })
    };
    for (mut r, mut t, mut proj) in &mut cams {
        let r = &mut *r;
        if !r.started {
            r.started = true;
            if r.def.fade_in > 0.0 && curtain.alpha <= 0.0 {
                *curtain = Curtain { rgb: [0.0; 3], from: 1.0, to: 0.0, at: 0.0, secs: r.def.fade_in, alpha: 1.0, node: curtain.node };
            }
        }
        if r.lens.is_none() {
            r.lens = Some(match &*proj {
                Projection::Perspective(p) => (Lens::Fov, p.fov),
                Projection::Orthographic(o) => match o.scaling_mode { bevy::camera::ScalingMode::FixedVertical { viewport_height } => (Lens::Ortho, viewport_height), _ => (Lens::Other, 1.0) },
                _ => (Lens::Other, 1.0),
            });
            r.now_lens = r.lens.unwrap().1;
        }
        let (kind, base) = r.lens.unwrap();
        // Alguem mexeu na camera por fora: o que ficou e a nova casa.
        let ours = r.written == Some(*t);
        let mut home = match r.home { Some(h) if ours => h, _ => *t };
        let shown = if ours { r.view.unwrap_or(home) } else { home };

        if let Some(p) = r.def.follow.as_deref().and_then(&pose).map(|p| p.translation) {
            if dt > 0.0 {
                let v = r.last_target.map_or(Vec3::ZERO, |l| (p - l) / dt);
                let want = v * r.def.look_ahead;
                r.lead = r.lead.lerp(want, ease_k(dt, 0.5));
                r.last_target = Some(p);
            }
            let off = *r.offset.get_or_insert(home.translation - p);
            let mut goal = p + off + r.lead;
            let d = goal - home.translation;
            let dz = r.def.dead_zone.max(0.0);
            let len = d.length();
            if dz > 0.0 { goal = home.translation + if len > dz { d * ((len - dz) / len) } else { Vec3::ZERO }; }
            home.translation = if r.def.smooth <= 0.0 { goal } else { home.translation.lerp(goal, ease_k(dt, r.def.smooth)) };
        }
        if let Some(lo) = r.def.min { home.translation = home.translation.max(Vec3::from(lo)); }
        if let Some(hi) = r.def.max { home.translation = home.translation.min(Vec3::from(hi)); }
        if let Some(p) = r.def.look_at.as_deref().and_then(&pose).map(|p| p.translation + Vec3::Y * r.def.look_height) {
            let dir = p - home.translation;
            if dir.length() > 1e-4 && dir.normalize().y.abs() < 0.999 {
                let want = Transform::IDENTITY.looking_to(dir, Vec3::Y).rotation;
                home.rotation = if r.def.look_smooth <= 0.0 { want } else { home.rotation.slerp(want, ease_k(dt, r.def.look_smooth)) };
            }
        }

        // Trilho e troca de camera por cima da casa.
        let mut view = home;
        let mut lens = base;
        if let Some(ride) = &mut r.ride {
            ride.at += dt;
            let k = if ride.looped { (ride.at / ride.secs).fract() } else { (ride.at / ride.secs).min(1.0) };
            let f = ride.curve.at(k);
            view.translation = ride.at_frac(f);
            let aim = match ride.look.as_deref().and_then(&pose) {
                Some(p) => Some(p.translation - view.translation),
                // Sem alvo, olha para onde o trilho vai; no fim, para onde vinha.
                None => { let (a, b) = if f < 0.99 { (view.translation, ride.at_frac(f + 0.01)) } else { (ride.at_frac(f - 0.01), view.translation) }; Some(b - a) }
            };
            if let Some(d) = aim.filter(|d| d.length() > 1e-4 && d.normalize().y.abs() < 0.999) {
                let want = Transform::IDENTITY.looking_to(d, Vec3::Y).rotation;
                ride.turn = Some(match ride.turn { Some(q) if ride.look.is_none() => q.slerp(want, ease_k(dt, 0.25)), _ => want });
            }
            view.rotation = ride.turn.unwrap_or(home.rotation);
        }
        if r.ride.as_ref().is_some_and(|x| x.done() && x.blend > 0.0) {
            let blend = r.ride.take().map_or(0.0, |x| x.blend);
            let mut s = back_home(blend);
            s.from = Some(view);
            r.shot = Some(s);
        }
        let mut back = false;
        if let Some(s) = &mut r.shot {
            let from = *s.from.get_or_insert(shown);
            if s.lens_from.is_nan() {
                s.lens_from = r.now_lens;
                s.lens_to = match (kind, s.lens) { (Lens::Fov, Some((false, f))) | (Lens::Ortho, Some((true, f))) => f, _ => base };
            }
            s.at += dt;
            let goal = match s.to { Some(e) => others.get(e).ok().map(|(t, g, c)| if c { g.compute_transform() } else { *t }).unwrap_or(home), None => home };
            let k = if s.secs <= 0.0 { 1.0 } else { s.ease.at((s.at / s.secs).clamp(0.0, 1.0)) };
            view.translation = from.translation + (goal.translation - from.translation) * k;
            let to = if from.rotation.dot(goal.rotation) < 0.0 { -goal.rotation } else { goal.rotation };
            view.rotation = (Quat::from_scaled_axis((to * from.rotation.inverse()).to_scaled_axis() * k) * from.rotation).normalize();
            lens = s.lens_from + (s.lens_to - s.lens_from) * k;
            // De volta em casa, a troca acabou; num ponto de vista, fica nele.
            back = s.to.is_none() && s.at >= s.secs;
        }
        if back { r.shot = None; }
        if r.lens.is_some() { r.now_lens = lens; }

        // Tremida: ruido suave de ~15 Hz, igual em toda execucao.
        let mut out = view;
        let force = r.shake_now();
        if force > 0.0 {
            r.clock += dt;
            let n = |f: f32, ph: f32| { let c = r.clock; (c * f + ph).sin() * 0.6 + (c * f * 1.73 + ph * 2.1).sin() * 0.4 };
            let size = if kind == Lens::Ortho { lens * 0.04 } else { 0.25 };
            out.translation += (view.rotation * Vec3::new(n(83.0, 0.0), n(97.0, 1.3), 0.0)) * size * force;
            out.rotation = view.rotation * Quat::from_euler(EulerRot::YXZ, n(71.0, 2.9) * 0.02 * force, n(89.0, 4.1) * 0.02 * force, n(61.0, 5.3) * 0.015 * force);
        }
        if r.shake.1 > 0.0 { r.shake.1 = (r.shake.1 - dt).max(0.0); }
        if r.zoom.2 < r.zoom.3 { r.zoom.2 += dt; }

        let z = r.zoom_now();
        match (&mut *proj, kind) {
            (Projection::Perspective(p), Lens::Fov) => { let f = 2.0 * ((lens / 2.0).tan() / z).atan(); if (p.fov - f).abs() > 1e-6 { p.fov = f; } }
            (Projection::Orthographic(o), Lens::Ortho) => {
                let h = lens / z;
                let same = matches!(o.scaling_mode, bevy::camera::ScalingMode::FixedVertical { viewport_height } if (viewport_height - h).abs() < 1e-6);
                if !same { o.scaling_mode = bevy::camera::ScalingMode::FixedVertical { viewport_height: h }; }
            }
            _ => {}
        }
        if *t != out { *t = out; }
        (r.written, r.home, r.view) = (Some(out), Some(home), Some(view));
        if let Some(sc) = &sc {
            let mut s = sc.shared.lock().unwrap();
            let info = &mut s.cam;
            info.zoom = z;
            info.shake = force;
            info.fade = curtain.alpha;
            info.view.clone_from(r.shot.as_ref().map_or(&String::new(), |s| &s.id));
            info.follow = r.def.follow.clone().unwrap_or_default();
            info.look = r.def.look_at.clone().unwrap_or_default();
            info.rail.clone_from(r.ride.as_ref().map_or(&String::new(), |x| &x.id));
        }
    }
    cost.total += t0.elapsed();
    cost.frames += 1;
}

/// Quanto andar neste quadro para chegar a ~95% em `secs` segundos, igual em qualquer taxa de quadros.
fn ease_k(dt: f32, secs: f32) -> f32 { if secs <= 0.0 { 1.0 } else { 1.0 - (-3.0 * dt / secs).exp() } }

/// Cortina por cima da tela: so existe depois do primeiro fade e some de vez quando fica transparente.
fn curtain(mut cmd: Commands, mut c: ResMut<Curtain>, mut nodes: Query<(&mut BackgroundColor, &mut Visibility)>, time: Res<Time<Virtual>>, edit: Option<Res<EditMode>>, sc: Option<Res<script::Scripts>>) {
    if edit.is_some() {
        // No editor parado a tela fica limpa.
        if c.alpha > 0.0 || c.to > 0.0 { (c.alpha, c.to, c.from, c.secs) = (0.0, 0.0, 0.0, 0.0); }
    } else if c.alpha != c.to {
        c.at += time.delta_secs();
        let k = if c.secs <= 0.0 { 1.0 } else { tween::smooth((c.at / c.secs).clamp(0.0, 1.0)) };
        c.alpha = c.from + (c.to - c.from) * k;
        if let Some(sc) = &sc { sc.shared.lock().unwrap().cam.fade = c.alpha; }
    }
    let color = Color::srgba(c.rgb[0], c.rgb[1], c.rgb[2], c.alpha);
    match c.node.and_then(|n| nodes.get_mut(n).ok()) {
        Some((mut bg, mut vis)) => {
            if bg.0 != color { bg.0 = color; }
            let want = if c.alpha > 0.0 { Visibility::Inherited } else { Visibility::Hidden };
            if *vis != want { *vis = want; }
        }
        None if c.alpha > 0.0 => {
            let n = cmd.spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                BackgroundColor(color), GlobalZIndex(i32::MAX - 1), Name::new("cortina"))).id();
            c.node = Some(n);
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use forja_core::{RunPlan, ops};
    use serde_json::{Value, json};

    fn run(name: &str, objs: &[Value], script: &str, plan: Value) -> Value {
        let root = std::env::temp_dir().join(format!("forja-rig-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Teste", "com.teste.rig").unwrap();
        let mut s = ops::load_scene(&root, "main").unwrap();
        ops::upsert(&mut s, objs).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        ops::write(&root.join("scripts/dono.rhai"), script).unwrap();
        let out = root.join("saida");
        crate::auto::run(&root, serde_json::from_value::<RunPlan>(plan).unwrap(), &out);
        let rep: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(rep["errors"], json!([]), "{:#}", rep["errors"]);
        assert!(rep["expect"].as_array().unwrap().iter().all(|c| c["pass"] == true), "{:#}", rep["expect"]);
        rep
    }

    /// Segue com a distancia do comeco, sem passar do limite, e olha para o alvo.
    #[test]
    fn follows_with_limits_and_looks() {
        run("segue", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}, "camera_rig": {"follow": "bola", "smooth": 0.2, "max": [6, 10, 20], "look_at": "bola"}}}),
            json!({"id": "bola", "components": {"mesh": {"shape": "sphere"}, "script": {"path": "scripts/dono.rhai"}}}),
        ], "fn on_update(dt) { translate(\"bola\", 6.0 * dt, 0, 0); }\n", json!({"frames": 120, "expect": [
            // 2 s a 6 m/s: a bola foi a x = 12, a camera parou no limite x = 6 e vira para a bola.
            "position(\"bola\").x > 11.9", "position(\"camera\").x > 5.99 && position(\"camera\").x < 6.01",
            "position(\"camera\").y > 3.99 && position(\"camera\").y < 4.01", "rotation(\"camera\").y < -10.0",
            "camera_info().follow == \"bola\"",
        ]}));
    }

    /// Tremida passa, zoom chega ao fim, a tela escurece e a camera vai para outro ponto de vista e volta.
    #[test]
    fn shake_zoom_fade_and_cut() {
        run("efeitos", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}, "script": {"path": "scripts/dono.rhai"}}}),
            json!({"id": "alto", "position": [0, 20, 0], "rotation": [-90, 0, 0], "components": {"camera": {"fov": 30}}}),
        ], "fn on_start() { shake(1.0, 0.5); camera_zoom(2.0, 0.5); fade_screen(\"#000000\", 1.0, 0.25); camera_to(\"alto\", 0.5, \"linear\"); after(0.9, \"volta\"); }\n\
            fn volta() { set_var(\"no_alto\", position(\"camera\").y); set_var(\"info\", camera_info()); camera_to(\"camera\", 0.4); fade_screen(\"#ffffff\", 0.0, 0.1); }\n\
            fn on_update(dt) { if time() < 0.2 && camera_info().shake > 0.0 { set_var(\"tremeu\", true); } }\n",
            json!({"frames": 120, "expect": [
                "get_var(\"tremeu\") == true", "camera_info().shake == 0.0", "camera_info().zoom == 2.0",
                "get_var(\"no_alto\") > 19.99", "get_var(\"info\").view == \"alto\"", "get_var(\"info\").fade == 1.0",
                "camera_info().view == \"\"", "camera_info().fade == 0.0",
                "position(\"camera\").y > 3.99 && position(\"camera\").y < 4.01",
            ]}));
    }

    /// O trilho comeca sozinho, passa pelos pontos (a partir do objeto do trilho) e volta para casa no fim.
    #[test]
    fn rail_rides_and_comes_back() {
        run("trilho", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}, "script": {"path": "scripts/dono.rhai"}}}),
            json!({"id": "passeio", "position": [0, 2, 0], "components": {"camera_rail": {"points": [[-10, 0, 0], [0, 6, -5], [10, 0, 0]], "duration": 1.0, "curve": "linear", "blend_time": 0.5}}}),
            json!({"id": "alvo", "components": {"mesh": {"shape": "box"}}}),
        ], "fn on_update(dt) {\n  if time() > 0.02 && time() < 0.04 { set_var(\"comeco\", position(\"camera\")); set_var(\"no_trilho\", camera_info().rail); }\n              if time() > 0.5 && time() < 0.52 { set_var(\"meio\", position(\"camera\")); }\n}\n",
            json!({"frames": 120, "expect": [
                "get_var(\"no_trilho\") == \"passeio\"",
                // Comeca perto do primeiro ponto (-10, 2, 0), passa pelo alto do meio e volta para (0, 4, 9).
                "get_var(\"comeco\").x < -8.5 && get_var(\"comeco\").y < 3.0",
                "get_var(\"meio\").y > 7.0 && get_var(\"meio\").x > -2.5 && get_var(\"meio\").x < 2.5",
                "camera_info().rail == \"\"", "position(\"camera\").z > 8.99 && position(\"camera\").y > 3.99 && position(\"camera\").y < 4.01",
            ]}));
    }

    /// fade_in abre a cena do preto.
    #[test]
    fn scene_opens_from_black() {
        run("abre", &[json!({"id": "camera", "components": {"camera": {}, "camera_rig": {"fade_in": 0.5}, "script": {"path": "scripts/dono.rhai"}}})],
            "fn on_update(dt) { if time() < 0.1 { set_var(\"comeco\", camera_info().fade); } }\n",
            json!({"frames": 60, "expect": ["get_var(\"comeco\") > 0.85", "camera_info().fade == 0.0"]}));
    }
}
