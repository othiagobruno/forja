//! Reaproveitar objetos: take/give_back no script e a multidao (`crowd`), que povoa uma rede de caminhos so em volta
//! da camera. Guardado, o objeto nao aparece, nao colide, nao roda script e nao custa nada por passo.
use crate::{paths::{self, PathNet, Rider}, *};
use avian3d::prelude::{Position, Rotation};

/// Guardado para o proximo take. Os scripts nao enxergam.
#[derive(Component)]
pub struct Pooled;

pub fn plugin(app: &mut App) { app.add_systems(FixedUpdate, crowds.before(script::snapshot).run_if(running)); }

fn family(world: &mut World, e: Entity) -> Vec<Entity> {
    let mut q = world.query::<&Children>();
    std::iter::once(e).chain(q.query(world).iter_descendants(e)).filter(|e| world.get::<Obj>(*e).is_some()).collect()
}
fn show(world: &mut World, e: Entity, on: bool) {
    let vis = if on { Visibility::Inherited } else { Visibility::Hidden };
    world.entity_mut(e).insert(vis);
    let parts: Vec<Entity> = world.get::<fx::Owns>(e).map(|o| o.iter().collect()).unwrap_or_default();
    for p in parts { world.entity_mut(p).insert(vis); }
    sound::pause(world, e, !on);
}

/// Guarda o objeto com tudo o que esta dentro dele.
pub fn give(world: &mut World, e: Entity) {
    let Some(id) = world.get::<Obj>(e).map(|o| o.def.id.clone()) else { return };
    if world.get::<Pooled>(e).is_some() { return; }
    script::with(world, |s| { if let Some(t) = id.split('#').next() { s.pool.entry(t.into()).or_default().push(id.clone()); } });
    for k in family(world, e) {
        paths::stop(world, k);
        life::stop(world, k);
        tween::stop(world, k, None);
        show(world, k, false);
        crate::particles::set_on(world, k, false);
        script::shelve(world, k, false);
        world.entity_mut(k).insert(Pooled);
        script::forget(world, k);
    }
}
/// Devolve a cena o objeto guardado com este nome, como se tivesse acabado de ser criado.
pub fn take(world: &mut World, id: &str, pos: Vec3) {
    let Some(e) = world.resource::<Index>().0.get(id).copied() else { return };
    for k in family(world, e) {
        let Some(o) = world.get::<Obj>(k).map(|o| o.def.clone()) else { continue };
        if world.entity_mut(k).take::<Pooled>().is_none() { continue; }
        script::recall(world, k);
        if let Some(mut t) = world.get_mut::<Transform>(k) { *t = Transform { translation: if k == e { pos } else { o.position.into() }, rotation: spawn::rotation(o.rotation), scale: t.scale }; }
        script::shelve(world, k, true);
        show(world, k, true);
        crate::particles::set_on(world, k, o.components.particles.is_some());
        if let Some(s) = &o.components.script { script::attach(world, &o.id, s); }
    }
}

/// Quem esta na multidao agora.
#[derive(Component)]
pub struct Crowd { pub count: usize, full: bool, members: Vec<Member>, near: Vec<usize>, at: Vec3 }
struct Member { e: Entity, walking: Option<bool> }
pub fn attach(world: &mut World, e: Entity, c: &core::Crowd) { world.entity_mut(e).insert(Crowd { count: c.count as usize, full: false, members: vec![], near: vec![], at: Vec3::INFINITY }); }
pub fn set_count(world: &mut World, e: Entity, n: usize) { if let Some(mut c) = world.get_mut::<Crowd>(e) { c.count = n; } }

type Crowds = QueryState<(Entity, &'static Obj), With<Crowd>>;
pub fn crowds(world: &mut World, mut tick: Local<u32>, mut q: Local<Option<Crowds>>) {
    *tick = tick.wrapping_add(1);
    if !tick.is_multiple_of(6) && *tick > 2 { return; }
    let mut all: Vec<(String, Entity, core::Crowd)> = q.get_or_insert_with(|| world.query_filtered()).iter(world).filter_map(|(e, o)| Some((o.def.id.clone(), e, o.def.components.crowd.clone()?))).collect();
    // Os sorteios saem sempre na mesma ordem.
    all.sort_by(|a, b| a.0.cmp(&b.0));
    for (_, e, def) in all {
        let Some(mut c) = world.entity_mut(e).take::<Crowd>() else { continue };
        update(world, &def, &mut c);
        world.entity_mut(e).insert(c);
    }
}

fn update(world: &mut World, def: &core::Crowd, c: &mut Crowd) {
    let Some(graph) = world.resource::<Index>().0.get(&def.graph).copied() else { return };
    let Some(net) = world.get::<PathNet>(graph).map(|n| n.net.clone()) else { return };
    let cam = world.query::<(&Camera, &Transform, Entity)>().iter(world).find(|c| c.0.is_active).map(|c| (c.0.clone(), c.2));
    let cam = cam.map(|(c, e)| (c, GlobalTransform::from(joint::pose(world, e))));
    let around = def.around.as_ref().and_then(|id| world.resource::<Index>().0.get(id).copied()).map(|e| joint::pose(world, e).translation);
    let Some(mid) = around.or(cam.as_ref().map(|c| c.1.translation())) else { return };
    let seen = |p: Vec3| cam.as_ref().is_some_and(|(c, g)| c.world_to_ndc(g, p + Vec3::Y).is_some_and(|n| n.x.abs() < 1.1 && n.y.abs() < 1.2 && n.z > 0.0 && n.z < 1.0));

    // Quem saiu do jogo (o script apagou ou devolveu) da lugar a outro.
    c.members.retain(|m| world.get_entity(m.e).is_ok_and(|e| !e.contains::<Pooled>()));
    // As ligacoes por perto: refeito so quando o centro anda.
    if c.at.distance(mid) > def.far * 0.15 {
        c.at = mid;
        c.near = (0..net.edges.len()).filter(|i| { let e = &net.edges[*i]; let s = (mid - e.p).dot(e.dir).clamp(0.0, e.len); (e.p + e.dir * s).distance(mid) < def.far * 1.2 }).collect();
    }
    let mut far = vec![];
    for (i, m) in c.members.iter().enumerate() { if let Some(t) = world.get::<Transform>(m.e) { let d = t.translation.distance(mid); if d > def.far * 1.1 && !seen(t.translation) || d > def.far * 1.5 { far.push((i, d)); } } }
    far.sort_by(|a, b| b.1.total_cmp(&a.1));
    // Gente demais: guarda primeiro quem esta longe ou fora da vista.
    let mut over = c.members.len().saturating_sub(c.count);
    if over > 0 {
        let mut out: Vec<usize> = far.iter().map(|f| f.0).collect();
        out.extend((0..c.members.len()).filter(|i| !far.iter().any(|f| f.0 == *i) && world.get::<Transform>(c.members[*i].e).is_some_and(|t| !seen(t.translation))));
        out.truncate(over);
        over = out.len();
        out.sort_unstable();
        for i in out.into_iter().rev() { let m = c.members.swap_remove(i); give(world, m.e); }
        if over > 0 { return; }
    }
    let missing = c.count.saturating_sub(c.members.len());
    if (missing > 0 || !far.is_empty()) && !c.near.is_empty() {
        let first = !c.full;
        // Longe de quem ja esta por ali, desta rede ou de outra.
        let mut taken: Vec<(Vec3, f32)> = world.query::<(&Rider, &Transform)>().iter(world).map(|(r, t)| (t.translation, r.long)).collect();
        let total: f32 = c.near.iter().map(|e| net.edges[*e].len).sum();
        let rnd = || script::with(world, |s| s.random());
        let crossings = world.resource::<paths::Crossings>();
        let mut spot = |long: f32| (0..if first { 30 } else { 12 }).find_map(|_| {
            let mut k = rnd() * total;
            let e = *c.near.iter().find(|e| { k -= net.edges[**e].len; k <= 0.0 }).unwrap_or(&c.near[0]);
            let x = &net.edges[e];
            let s = rnd() * x.len;
            let p = x.p + x.dir * s;
            let d = p.distance(mid);
            if d > def.far || (!first && (d < def.near || (seen(p) && d < def.far * 0.85))) { return None; }
            let room = crossings.room(graph, e, x.len, s, long / 2.0)?;
            if taken.iter().any(|o| o.0.distance_squared(p) < ((o.1 + long) * 0.75 + 0.5).powi(2)) { return None; }
            taken.push((p, long));
            // Nasce andando, mas podendo parar antes do que vem na frente.
            Some((e, s, (5.0 * room).sqrt()))
        });
        // Poucos por vez, para nao pesar num quadro so. No comeco da cena entram todos.
        let max = if first { usize::MAX } else { 4 };
        let mut jobs = vec![];
        for (i, _) in far.iter().take(max) { let long = world_long(world, c.members[*i].e); if let Some(p) = spot(long) { jobs.push((Some(c.members[*i].e), p)); } }
        let long = c.members.first().map_or(4.0, |m| world_long(world, m.e));
        for _ in 0..missing.min(max) { if let Some(p) = spot(long) { jobs.push((None, p)); } }
        for (who, at) in jobs { bring(world, def, &net, c, who, at); }
        c.full = true;
    }
    if def.move_animation.is_some() || def.idle_animation.is_some() {
        for m in &mut c.members {
            let go = world.get::<Rider>(m.e).is_some_and(|r| r.v > 0.1);
            if m.walking == Some(go) { continue; }
            m.walking = Some(go);
            if let Some(n) = if go { &def.move_animation } else { &def.idle_animation } && let Some(mut a) = world.get_mut::<anim::Anim>(m.e) { a.play(n, anim::FADE, false); }
        }
    }
}
fn world_long(world: &World, e: Entity) -> f32 { world.get::<Rider>(e).map_or(1.0, |r| r.long) }

/// Poe alguem neste lugar da rede: quem ja existe e so levado para la.
fn bring(world: &mut World, def: &core::Crowd, net: &paths::Net, c: &mut Crowd, who: Option<Entity>, (edge, s, fast): (usize, f32, f32)) {
    let x = &net.edges[edge];
    let ground = x.p + x.dir * s;
    let rnd = || script::with(world, |s| s.random());
    let (pick, top) = (rnd(), def.speed[0] + (def.speed[1] - def.speed[0]) * rnd());
    let scene = world.resource::<Current>().scene.clone();
    let e = match who {
        Some(e) => e,
        None => {
            let t = &def.templates[((pick * def.templates.len() as f32) as usize).min(def.templates.len() - 1)];
            let Some(o) = scene.as_ref().and_then(|s| s.objects.iter().find(|o| &o.id == t)) else { return };
            let p = ground + Vec3::Y * paths::foot(o, scene.as_deref());
            let id = script::with(world, |s| s.pooled(t).ok_or(s.name(t)));
            let id = match id { Ok(id) => { take(world, &id, p); id } Err(id) => { spawn::template(world, t, &id, p); id } };
            let Some(e) = world.resource::<Index>().0.get(&id).copied() else { return };
            c.members.push(Member { e, walking: None });
            e
        }
    };
    let Some(o) = world.get::<Obj>(e).map(|o| o.def.clone()) else { return };
    let at = Transform { translation: ground + Vec3::Y * paths::foot(&o, scene.as_deref()), rotation: Quat::from_rotation_y((-x.dir.x).atan2(-x.dir.z)), scale: o.scale.into() };
    if let Some(mut t) = world.get_mut::<Transform>(e) { *t = at; }
    if world.get::<Position>(e).is_some() { world.entity_mut(e).insert((Position(at.translation), Rotation(at.rotation))); }
    if who.is_none() { paths::order(world, e, &def.graph, paths::To::Roam, Some(top)); }
    let v = fast.min(top * 0.7);
    paths::place(world, e, edge, s, v);
    if let Some(mut l) = world.get_mut::<LinearVelocity>(e) { l.0 = x.dir * v; }
    if let Some(mut v) = world.get_mut::<AngularVelocity>(e) { v.0 = Vec3::ZERO; }
}
