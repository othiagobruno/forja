//! Linha do tempo do objeto (`timeline` na cena): toca as marcas com a conta de `core::timeline` e
//! escreve pelo mesmo caminho do tween. So custa enquanto toca; parada, o sistema nem roda.
use crate::{tween::{Field, Val}, *};
use crate::core::timeline::Sample;

/// Linha do tempo de um objeto e onde ela esta.
#[derive(Component)]
pub struct Player { def: core::timeline::Timeline, len: f32, pub at: f32, playing: bool, last: Vec<Option<Sample>> }
impl Player {
    fn new(def: &core::timeline::Timeline) -> Self {
        Self { len: def.length(), at: 0.0, playing: def.autoplay, last: vec![None; def.tracks.len()], def: def.clone() }
    }
}
/// Marcador: tem linha do tempo tocando. O sistema so roda com alguem marcado.
#[derive(Component)]
struct Playing;

pub fn plugin(app: &mut App) { app.add_systems(FixedUpdate, run.after(tween::run).run_if(running).run_if(any_with_component::<Playing>)); }

pub fn attach(world: &mut World, e: Entity, def: &core::timeline::Timeline) {
    let p = Player::new(def);
    let on = p.playing;
    let mut w = world.entity_mut(e);
    w.insert(p);
    if on { w.insert(Playing); }
}
/// A cena mudou com o jogo rodando: marcas novas, mesmo ponto do tempo.
pub fn refit(world: &mut World, e: Entity, def: &core::timeline::Timeline) {
    let Some(mut p) = world.get_mut::<Player>(e) else { return attach(world, e, def) };
    let at = p.at.min(def.length());
    let playing = p.playing;
    *p = Player::new(def);
    (p.at, p.playing) = (at, playing);
}
/// O componente saiu da cena.
pub fn detach(world: &mut World, e: Entity) { if let Ok(mut w) = world.get_entity_mut(e) { w.remove::<(Player, Playing)>(); } }
/// Toca do comeco.
pub fn play(world: &mut World, e: Entity) -> bool {
    let Some(mut p) = world.get_mut::<Player>(e) else { return false };
    (p.at, p.playing) = (0.0, true);
    p.last.iter_mut().for_each(|l| *l = None);
    world.entity_mut(e).insert(Playing);
    true
}
/// Esta tocando agora.
pub fn playing(world: &World, e: Entity) -> bool { world.get::<Playing>(e).is_some() }
/// Para onde esta.
pub fn stop(world: &mut World, e: Entity) {
    if let Some(mut p) = world.get_mut::<Player>(e) { p.playing = false; }
    if let Ok(mut w) = world.get_entity_mut(e) { w.remove::<Playing>(); }
}

pub fn run(world: &mut World) {
    let dt = world.resource::<Time<Fixed>>().timestep().as_secs_f32();
    let list: Vec<Entity> = world.query_filtered::<Entity, With<Playing>>().iter(world).collect();
    let mut ended = vec![];
    for e in list {
        let Some(mut p) = world.get_mut::<Player>(e) else { continue };
        let t = p.at.min(p.len);
        // So o que mudou desde o ultimo passo e escrito.
        let mut out = vec![];
        let p = &mut *p;
        for (i, tr) in p.def.tracks.iter().enumerate() {
            let Some(s) = tr.sample(t) else { continue };
            if p.last[i] != Some(s) { p.last[i] = Some(s); out.push((tr.field, s)); }
        }
        let end = p.at >= p.len;
        if end && p.def.looped && p.len > 0.0 { p.at -= p.len; }
        else if end { p.playing = false; }
        let over = !p.playing;
        if !over { p.at += dt; }
        for (f, s) in out { tween::write(world, e, f, val(f, s)); }
        if over {
            world.entity_mut(e).remove::<Playing>();
            if let Some(o) = world.get::<Obj>(e) && o.def.components.script.is_some() { ended.push((o.def.id.clone(), None)); }
        }
    }
    if !ended.is_empty() { script::with(world, |s| s.tween_ended.extend(ended)); }
}

fn val(f: Field, s: Sample) -> Val {
    match (f, s) {
        (Field::Rotation, Sample::Vector(v)) => Val::Q(spawn::rotation(v)),
        (_, Sample::Vector(v)) => Val::V(v.into()),
        (_, Sample::Color(c)) => Val::C(c.into()),
        (_, Sample::Number(n)) => Val::F(n),
    }
}
