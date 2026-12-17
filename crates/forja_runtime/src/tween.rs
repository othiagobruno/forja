//! Animacao de valores (tween): posicao, giro, escala, cor, forca da luz e transparencia, com curva,
//! atraso, repeticao, ida e volta, sequencia e paralelo. `move_to`, `rotate_to`, `scale_to`, `fade_to`,
//! `tween`, `sequence` e a linha do tempo passam todos por aqui.
//!
//! Custo: so objetos com animacao andando entram no passo; um valor so e escrito quando muda.
use crate::*;
use bevy::color::Alpha as _;
pub use crate::core::{curve::Curve, timeline::Field};

/// Valor animado: vetor (posicao, escala), giro, cor sRGB (0 a 1) ou numero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Val { V(Vec3), Q(Quat), C(Vec4), F(f32) }
impl Val {
    /// `k` vem da curva e pode passar de 1 (back, elastic): por isso o giro nao usa slerp limitado.
    fn mix(self, b: Val, k: f32) -> Val {
        match (self, b) {
            (Val::V(a), Val::V(b)) => Val::V(a + (b - a) * k),
            (Val::Q(a), Val::Q(b)) => Val::Q(Quat::from_scaled_axis((b * a.inverse()).to_scaled_axis() * k) * a),
            (Val::C(a), Val::C(b)) => Val::C(a + (b - a) * k),
            (Val::F(a), Val::F(b)) => Val::F(a + (b - a) * k),
            _ => b,
        }
    }
}

/// Um campo indo ate um valor, dentro de uma animacao.
struct Track { field: Field, to: Val, secs: f32, curve: Curve, start: f32, from: Option<Val>, last: f32, settle: bool, off: bool }
/// Pedaco de uma animacao.
pub enum Step { Go(Field, Val, f32, Curve), Wait(f32) }

/// Uma animacao: grupos de passos que andam juntos (paralelo), um grupo depois do outro (sequencia).
pub struct Play { tracks: Vec<Track>, len: f32, delay: f32, times: i32, yoyo: bool, back: bool, at: f32, done: bool, pub name: String }
impl Play {
    pub fn new(groups: Vec<Vec<Step>>, name: &str) -> Play {
        let (mut tracks, mut at) = (vec![], 0.0f32);
        for g in groups {
            let mut long = 0.0f32;
            for s in g {
                match s {
                    Step::Go(field, to, secs, curve) => {
                        let secs = secs.max(0.0);
                        long = long.max(secs);
                        tracks.push(Track { field, to, secs, curve, start: at, from: None, last: f32::NAN, settle: false, off: false });
                    }
                    Step::Wait(s) => long = long.max(s.max(0.0)),
                }
            }
            at += long;
        }
        // Ordem de comeco: o primeiro de cada campo le o valor do objeto, os outros seguem do anterior.
        tracks.sort_by(|a, b| a.start.total_cmp(&b.start));
        Play { tracks, len: at, delay: 0.0, times: 1, yoyo: false, back: false, at: 0.0, done: false, name: name.into() }
    }
    pub fn one(field: Field, to: Val, secs: f32, curve: Curve) -> Play { Play::new(vec![vec![Step::Go(field, to, secs, curve)]], field.name()) }
    /// Espera antes de comecar, em segundos.
    pub fn delay(mut self, s: f32) -> Self { self.delay = s.max(0.0); self }
    /// Quantas vezes toca (com ida e volta, cada vez e ida e volta); 0 ou negativo = sem fim.
    pub fn times(mut self, n: i32) -> Self { self.times = if n <= 0 { -1 } else { n }; self }
    pub fn yoyo(mut self, on: bool) -> Self { self.yoyo = on; self }
    pub fn fields(&self) -> impl Iterator<Item = Field> + '_ { self.tracks.iter().filter(|t| !t.off).map(|t| t.field) }
}

/// Animacoes andando neste objeto.
#[derive(Component, Default)]
pub struct Tweens(Vec<Play>);

/// Cor pedida por tween ou linha do tempo (sRGB, 0 a 1). Sem isto vale a cor da cena.
#[derive(Component, Clone, Copy)]
pub struct Tint(pub Vec4);
/// Material so deste objeto, para mudar a cor a cada quadro sem criar um material novo por quadro.
#[derive(Component)]
struct OwnMaterial(Handle<StandardMaterial>);

pub fn plugin(app: &mut App) { app.add_systems(FixedUpdate, run.after(script::run).run_if(running).run_if(any_with_component::<Tweens>)); }

/// Comeca uma animacao. Os campos dela saem das animacoes que ja andavam no objeto: pedir de novo troca.
pub fn start(world: &mut World, e: Entity, play: Play) {
    let fields: Vec<Field> = play.fields().collect();
    stop_fields(world, e, &fields);
    let Ok(mut w) = world.get_entity_mut(e) else { return };
    match w.get_mut::<Tweens>() { Some(mut t) => t.0.push(play), None => { w.insert(Tweens(vec![play])); } }
}
/// Para onde esta. `None` = todos os campos.
pub fn stop(world: &mut World, e: Entity, field: Option<Field>) {
    match field {
        Some(f) => stop_fields(world, e, &[f]),
        None => { stop_fields(world, e, &Field::ALL); if let Ok(mut w) = world.get_entity_mut(e) { w.remove::<Tweens>(); } }
    }
}
fn stop_fields(world: &mut World, e: Entity, fields: &[Field]) {
    let Some(mut tw) = world.get_mut::<Tweens>(e) else { return };
    let (mut moved, mut turned) = (false, false);
    for p in &mut tw.0 {
        for t in p.tracks.iter_mut().filter(|t| !t.off && fields.contains(&t.field)) {
            t.off = true;
            moved |= t.field == Field::Position;
            turned |= t.field == Field::Rotation;
        }
    }
    // Uma animacao so de espera fica: ela nao muda campo nenhum.
    tw.0.retain(|p| p.tracks.is_empty() || p.tracks.iter().any(|t| !t.off));
    if tw.0.is_empty() { world.entity_mut(e).remove::<Tweens>(); }
    if moved && let Some(mut v) = world.get_mut::<LinearVelocity>(e) { v.0 = Vec3::ZERO; }
    if turned && let Some(mut v) = world.get_mut::<AngularVelocity>(e) { v.0 = Vec3::ZERO; }
}
pub fn busy(world: &World, e: Entity) -> bool { world.get::<Tweens>(e).is_some_and(|t| !t.0.is_empty()) }

/// Corpo que anda por velocidade, para empurrar e carregar o que encosta nele.
#[derive(Clone, Copy)]
struct Body { moves: bool, dynamic: bool }
fn body(world: &World, e: Entity) -> Body {
    let b = world.get::<RigidBody>(e);
    Body { moves: world.get::<ChildOf>(e).is_none() && matches!(b, Some(RigidBody::Dynamic | RigidBody::Kinematic)), dynamic: matches!(b, Some(RigidBody::Dynamic)) }
}

pub fn run(world: &mut World) {
    let dt = world.resource::<Time<Fixed>>().timestep().as_secs_f32();
    let list: Vec<Entity> = world.query_filtered::<Entity, With<Tweens>>().iter(world).collect();
    let mut ended: Vec<(String, Option<String>)> = vec![];
    for e in list {
        let Some(mut tw) = world.get_mut::<Tweens>(e).map(|mut t| std::mem::take(&mut t.0)) else { continue };
        let b = body(world, e);
        tw.retain_mut(|p| {
            let over = advance(world, e, p, dt, b);
            if over && !p.name.is_empty() && let Some(o) = world.get::<Obj>(e) && o.def.components.script.is_some() { ended.push((o.def.id.clone(), Some(std::mem::take(&mut p.name)))); }
            !over
        });
        let Ok(mut w) = world.get_entity_mut(e) else { continue };
        // Pode ter chegado outra animacao enquanto esta andava (nao chega, mas sem perder nada).
        if let Some(mut t) = w.get_mut::<Tweens>() { tw.append(&mut t.0); t.0 = tw; if t.0.is_empty() { w.remove::<Tweens>(); } }
    }
    if !ended.is_empty() { script::with(world, |s| s.tween_ended.extend(ended)); }
}

/// Anda `dt` segundos. true = acabou (e os corpos ja pararam).
fn advance(world: &mut World, e: Entity, p: &mut Play, dt: f32, b: Body) -> bool {
    if !p.done {
        let mut dt = dt;
        if p.delay > 0.0 {
            p.delay -= dt;
            if p.delay > 0.0 { return false; }
            dt = -p.delay;
            p.delay = 0.0;
        }
        p.at += dt;
        if p.len <= 0.0 { p.done = true; }
        while !p.done && p.at >= p.len - 1e-6 {
            if p.yoyo && !p.back { p.back = true; p.at -= p.len; continue; }
            if p.times > 0 { p.times -= 1; }
            if p.times == 0 { p.done = true; break; }
            p.back = false;
            p.at -= p.len;
        }
    }
    let t = if p.done { if p.yoyo { 0.0 } else { p.len } } else if p.back { p.len - p.at } else { p.at };
    let mut pending = false;
    for i in 0..p.tracks.len() {
        let tr = &p.tracks[i];
        if tr.off { continue; }
        let same = |j: &Track| j.field == tr.field && !j.off;
        // Cada campo tem uma trilha valendo agora: a ultima que ja comecou, ou a primeira, antes de comecar.
        let later = p.tracks[i + 1..].iter().any(|j| same(j) && j.start <= t);
        let first = !p.tracks[..i].iter().any(same);
        if later || (tr.start > t && !(first && tr.from.is_some())) { continue; }
        if p.tracks[i].from.is_none() {
            let prev = p.tracks[..i].iter().rev().find(|j| same(j)).map(|j| j.to);
            let field = p.tracks[i].field;
            let Some(from) = prev.or_else(|| read(world, e, field)) else {
                p.tracks[i].off = true;
                if let Some(o) = world.get::<Obj>(e) { script::error(world, format!("{}: nao da para animar '{}' ({})", o.def.id.clone(), field.name(), need(field))); }
                continue;
            };
            let tr = &mut p.tracks[i];
            // Os dois sinais dizem o mesmo giro; este e o caminho mais curto.
            if let (Val::Q(a), Val::Q(z)) = (from, tr.to) && a.dot(z) < 0.0 { tr.to = Val::Q(-z); }
            tr.from = Some(from);
        }
        let tr = &mut p.tracks[i];
        let k = if tr.secs <= 0.0 { 1.0 } else { ((t - tr.start) / tr.secs).clamp(0.0, 1.0) };
        let from = tr.from.expect("acabou de ler");
        let value = |k: f32| from.mix(tr.to, tr.curve.at(k));
        let by_speed = b.moves && matches!(tr.field, Field::Position | Field::Rotation);
        if k == tr.last {
            // Corpo: um passo depois de chegar, para e encaixa no lugar.
            if tr.settle {
                tr.settle = false;
                settle(world, e, tr.field, value(k), b);
            }
            continue;
        }
        let now = value(k);
        if by_speed {
            let before = value(if tr.last.is_nan() { 0.0 } else { tr.last });
            push(world, e, now, before, dt, b);
            tr.settle = true;
            pending = true;
        } else {
            write(world, e, tr.field, now);
        }
        tr.last = k;
    }
    p.done && !pending
}

fn need(f: Field) -> &'static str {
    match f { Field::Intensity => "precisa de light", Field::Color => "precisa de mesh, sprite, text ou light", _ => "valor invalido" }
}

/// Corpo andando: velocidade para chegar em `now` no proximo passo da fisica.
fn push(world: &mut World, e: Entity, now: Val, before: Val, dt: f32, b: Body) {
    let Some(cur) = world.get::<Transform>(e).copied() else { return };
    match (now, before) {
        (Val::V(now), Val::V(before)) => {
            // Um corpo dinamico barrado no caminho empurra com forca limitada em vez de atravessar.
            let late = before - cur.translation;
            let late = if b.dynamic { late.clamp_length_max(0.05) } else { late };
            if let Some(mut v) = world.get_mut::<LinearVelocity>(e) { v.0 = (now - before + late) / dt; }
        }
        (Val::Q(now), _) => {
            let d = now * cur.rotation.inverse();
            if let Some(mut v) = world.get_mut::<AngularVelocity>(e) { v.0 = (if d.w < 0.0 { -d } else { d }).to_scaled_axis() / dt; }
        }
        _ => {}
    }
}
fn settle(world: &mut World, e: Entity, field: Field, end: Val, b: Body) {
    if field == Field::Position && let Some(mut v) = world.get_mut::<LinearVelocity>(e) { v.0 = Vec3::ZERO; }
    if field == Field::Rotation && let Some(mut v) = world.get_mut::<AngularVelocity>(e) { v.0 = Vec3::ZERO; }
    if !b.dynamic { write(world, e, field, end); }
}

/// Valor atual do campo no objeto. None quando o objeto nao tem o que o campo muda.
pub fn read(world: &World, e: Entity, field: Field) -> Option<Val> {
    let t = world.get::<Transform>(e);
    Some(match field {
        Field::Position => Val::V(t?.translation),
        Field::Rotation => Val::Q(t?.rotation),
        Field::Scale => Val::V(t?.scale),
        Field::Alpha => Val::F(world.get::<fade::Opacity>(e).map_or(1.0, |a| a.0)),
        Field::Intensity => Val::F(world.get::<PointLight>(e).map(|l| l.intensity).or_else(|| world.get::<SpotLight>(e).map(|l| l.intensity))
            .or_else(|| world.get::<DirectionalLight>(e).map(|l| l.illuminance))?),
        Field::Color => Val::C(match world.get::<Tint>(e) { Some(t) => t.0, None => Vec4::from(base_color(world, e)?) }),
    })
}
/// Cor da cena: mesh, sprite, luz ou texto, nesta ordem.
fn base_color(world: &World, e: Entity) -> Option<[f32; 4]> {
    let c = &world.get::<Obj>(e)?.def.components;
    let s = c.mesh.as_ref().map(|m| &m.color).or(c.sprite.as_ref().map(|m| &m.color)).or(c.light.as_ref().map(|m| &m.color))
        .or(c.text.as_ref().map(|m| &m.color)).or(c.button.as_ref().map(|m| &m.color))?;
    core::parse_color(s)
}

/// Escreve o valor no objeto.
pub fn write(world: &mut World, e: Entity, field: Field, v: Val) {
    match (field, v) {
        (Field::Position, Val::V(p)) => if let Some(mut t) = world.get_mut::<Transform>(e) { t.translation = p; },
        (Field::Rotation, Val::Q(q)) => if let Some(mut t) = world.get_mut::<Transform>(e) { t.rotation = q.normalize(); },
        (Field::Scale, Val::V(s)) => if let Some(mut t) = world.get_mut::<Transform>(e) { t.scale = s.max(Vec3::splat(0.001)); },
        (Field::Alpha, Val::F(a)) => fade::set(world, e, a),
        (Field::Intensity, Val::F(i)) => {
            let i = i.max(0.0);
            if let Some(mut l) = world.get_mut::<PointLight>(e) { l.intensity = i; }
            if let Some(mut l) = world.get_mut::<SpotLight>(e) { l.intensity = i; }
            if let Some(mut l) = world.get_mut::<DirectionalLight>(e) { l.illuminance = i; }
        }
        (Field::Color, Val::C(c)) => paint(world, e, c.clamp(Vec4::ZERO, Vec4::ONE)),
        _ => {}
    }
}

/// Troca a cor do objeto (material proprio), da luz e dos textos dele, mantendo a transparencia.
pub fn paint(world: &mut World, e: Entity, c: Vec4) {
    world.entity_mut(e).insert(Tint(c));
    recolor(world, e);
}
/// Volta a valer a cor da cena (set_color): tira a cor animada e o material proprio.
pub fn untint(world: &mut World, e: Entity) {
    stop(world, e, Some(Field::Color));
    if let Ok(mut w) = world.get_entity_mut(e) { w.remove::<(Tint, OwnMaterial)>(); }
}
/// Aplica a `Tint` de novo com a transparencia atual (o fade chama depois de mudar o alfa).
pub fn recolor(world: &mut World, e: Entity) {
    let Some(Tint(c)) = world.get::<Tint>(e).copied() else { return };
    let a = world.get::<fade::Opacity>(e).map_or(1.0, |o| o.0);
    let col = Color::srgba(c.x, c.y, c.z, c.w * a);
    if let Some(h) = world.get::<MeshMaterial3d<StandardMaterial>>(e).map(|m| m.0.clone()) {
        let mine = world.get::<OwnMaterial>(e).filter(|o| o.0 == h).map(|o| o.0.clone());
        let h = match mine {
            Some(h) => h,
            None => {
                let mut mats = world.resource_mut::<Assets<StandardMaterial>>();
                let Some(m) = mats.get(&h).cloned() else { return };
                let own = mats.add(m);
                world.entity_mut(e).insert((MeshMaterial3d(own.clone()), OwnMaterial(own.clone())));
                own
            }
        };
        let glow = world.get::<Obj>(e).and_then(|o| o.def.components.mesh.as_ref().map(|m| m.emissive)).unwrap_or(0.0);
        if let Some(mut m) = world.resource_mut::<Assets<StandardMaterial>>().get_mut(&h) {
            m.base_color = col;
            m.emissive = col.to_linear() * glow;
            if !m.unlit { m.alpha_mode = if col.alpha() < 1.0 { AlphaMode::Blend } else { AlphaMode::Opaque }; }
        }
    }
    let lc = Color::srgb(c.x, c.y, c.z);
    if let Some(mut l) = world.get_mut::<PointLight>(e) { l.color = lc; }
    if let Some(mut l) = world.get_mut::<SpotLight>(e) { l.color = lc; }
    if let Some(mut l) = world.get_mut::<DirectionalLight>(e) { l.color = lc; }
    let parts: Vec<Entity> = world.get::<fx::Owns>(e).map(|o| o.iter().flat_map(|x| std::iter::once(x).chain(world.get::<Children>(x).into_iter().flat_map(|c| c.iter()))).collect()).unwrap_or_default();
    for x in parts { if let Some(mut t) = world.get_mut::<TextColor>(x) { t.0 = col; } }
}

/// Texto "#rrggbb" (ou "#rrggbbaa" com transparencia) de uma cor de 0 a 1.
pub fn hex(c: Vec4) -> String {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    if b(c.w) == 255 { format!("#{:02x}{:02x}{:02x}", b(c.x), b(c.y), b(c.z)) } else { format!("#{:02x}{:02x}{:02x}{:02x}", b(c.x), b(c.y), b(c.z), b(c.w)) }
}

// Nomes antigos, usados pela camera (rig.rs) enquanto ela passa para `Curve`.
pub type Ease = fn(f32) -> f32;
pub const EASES: &str = "linear, smooth, in, out, in_out, cubic_in, cubic_out, cubic_in_out, back_in, back, back_in_out, elastic_in, elastic, bounce_in, bounce";
pub fn smooth(k: f32) -> f32 { Curve::Smooth.at(k) }
/// Curva pelo nome, como funcao.
pub fn ease(name: &str) -> Option<Ease> {
    macro_rules! each { ($($c:ident),*) => { match Curve::parse(name)? { $(Curve::$c => |k| Curve::$c.at(k),)* } }; }
    Some(each!(Linear, Smooth, In, Out, InOut, CubicIn, CubicOut, CubicInOut, BackIn, Back, BackInOut, ElasticIn, Elastic, BounceIn, Bounce))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_names_follow_the_curves() {
        assert_eq!(EASES, Curve::names());
        for c in Curve::ALL { assert_eq!(ease(c.name()).unwrap()(0.3), c.at(0.3)); }
        assert!(ease("lenta").is_none());
    }
    #[test]
    fn hex_skips_full_alpha() {
        assert_eq!(hex(Vec4::new(1.0, 0.5, 0.0, 1.0)), "#ff8000");
        assert_eq!(hex(Vec4::new(1.0, 0.5, 0.0, 0.5)), "#ff800080");
    }

    fn world() -> (World, Entity) {
        let mut w = World::new();
        let e = w.spawn(Transform::default()).id();
        (w, e)
    }
    fn steps(w: &mut World, e: Entity, p: &mut Play, n: usize) -> bool {
        let b = body(w, e);
        (0..n).map(|_| advance(w, e, p, 0.1, b)).last().unwrap_or(false)
    }
    fn x(w: &World, e: Entity) -> f32 { w.get::<Transform>(e).unwrap().translation.x }

    #[test]
    fn sequence_continues_from_the_last_step_and_parallel_runs_together() {
        let (mut w, e) = world();
        let go = |x: f32, s: f32| Step::Go(Field::Position, Val::V(Vec3::X * x), s, Curve::Linear);
        let mut p = Play::new(vec![vec![go(1.0, 1.0)], vec![Step::Wait(0.5)], vec![go(3.0, 1.0), Step::Go(Field::Scale, Val::V(Vec3::splat(2.0)), 0.5, Curve::Linear)]], "s");
        assert!((p.len - 2.5).abs() < 1e-6);
        steps(&mut w, e, &mut p, 5);
        assert!((x(&w, e) - 0.5).abs() < 1e-4, "{}", x(&w, e));
        steps(&mut w, e, &mut p, 10);
        assert!((x(&w, e) - 1.0).abs() < 1e-4, "parado na espera: {}", x(&w, e));
        steps(&mut w, e, &mut p, 5);
        assert!((x(&w, e) - 2.0).abs() < 1e-4 && (w.get::<Transform>(e).unwrap().scale.x - 2.0).abs() < 1e-4, "{} do segundo passo, escala no fim", x(&w, e));
        assert!(steps(&mut w, e, &mut p, 6), "acabou");
        assert!((x(&w, e) - 3.0).abs() < 1e-4);
    }
    #[test]
    fn delay_repeat_and_yoyo() {
        let (mut w, e) = world();
        let mut p = Play::one(Field::Position, Val::V(Vec3::X * 2.0), 1.0, Curve::Linear).delay(0.5).times(2).yoyo(true);
        steps(&mut w, e, &mut p, 5);
        assert_eq!(x(&w, e), 0.0, "ainda esperando");
        steps(&mut w, e, &mut p, 10);
        assert!((x(&w, e) - 2.0).abs() < 1e-4, "ida: {}", x(&w, e));
        steps(&mut w, e, &mut p, 5);
        assert!((x(&w, e) - 1.0).abs() < 1e-4, "volta: {}", x(&w, e));
        assert!(!steps(&mut w, e, &mut p, 5), "segunda vez ainda vai");
        assert!(steps(&mut w, e, &mut p, 21), "duas idas e voltas");
        assert!(x(&w, e).abs() < 1e-4, "termina onde comecou: {}", x(&w, e));
        // Sem fim nao acaba.
        let mut p = Play::one(Field::Position, Val::V(Vec3::X), 0.2, Curve::Linear).times(0);
        assert!(!steps(&mut w, e, &mut p, 100));
    }
    #[test]
    fn a_new_request_replaces_the_same_field_only() {
        let (mut w, e) = world();
        start(&mut w, e, Play::one(Field::Position, Val::V(Vec3::X), 1.0, Curve::Linear));
        start(&mut w, e, Play::one(Field::Scale, Val::V(Vec3::splat(2.0)), 1.0, Curve::Linear));
        start(&mut w, e, Play::one(Field::Position, Val::V(Vec3::Y), 1.0, Curve::Linear));
        let t = w.get::<Tweens>(e).unwrap();
        assert_eq!(t.0.len(), 2);
        assert_eq!(t.0.iter().flat_map(|p| p.fields()).collect::<Vec<_>>(), [Field::Scale, Field::Position]);
        stop(&mut w, e, None);
        assert!(!busy(&w, e) && w.get::<Tweens>(e).is_none());
    }
    #[test]
    fn rotation_takes_the_short_way_and_light_and_alpha_need_their_parts() {
        let (mut w, e) = world();
        w.entity_mut(e).insert(PointLight { intensity: 100.0, ..default() });
        let mut p = Play::new(vec![vec![
            Step::Go(Field::Rotation, Val::Q(-spawn::rotation([0.0, 90.0, 0.0])), 1.0, Curve::Linear),
            Step::Go(Field::Intensity, Val::F(500.0), 1.0, Curve::Linear),
        ]], "luz");
        steps(&mut w, e, &mut p, 5);
        let r = w.get::<Transform>(e).unwrap().rotation;
        assert!(r.angle_between(spawn::rotation([0.0, 45.0, 0.0])) < 1e-3, "{r:?}");
        assert!((w.get::<PointLight>(e).unwrap().intensity - 300.0).abs() < 1e-2);
        assert_eq!(read(&w, e, Field::Intensity), Some(Val::F(300.0)));
        let bare = w.spawn(Transform::default()).id();
        assert_eq!(read(&w, bare, Field::Intensity), None);
        assert_eq!(read(&w, bare, Field::Color), None);
        assert_eq!(read(&w, bare, Field::Alpha), Some(Val::F(1.0)));
    }
}
