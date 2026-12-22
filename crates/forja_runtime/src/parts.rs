//! Mexer numa parte do modelo pelo nome dela no .glb (porta, torre, tampa, cabeca): girar, deslocar, esconder.
//! Os valores contam a partir da pose do arquivo. So custa enquanto a parte se move.
use crate::{tween, *};
use bevy::{gltf::{Gltf, GltfNode}, world_serialization::WorldInstanceReady};

/// Objeto que e uma parte do modelo de outro (componente `model_part`).
#[derive(Component)]
struct Piece { of: Entity, placed: bool }

#[derive(Clone, Debug, Default)]
pub struct Pose { pub rotation: Option<Quat>, pub position: Option<Vec3>, pub scale: Option<Vec3>, pub visible: Option<bool>, pub secs: f32 }
struct Order { name: String, pose: Pose, waited: f32 }
struct Going { node: Entity, from: Transform, to: Transform, at: f32, secs: f32 }
#[derive(Component, Default)]
pub struct Parts { orders: Vec<Order>, going: Vec<Going>, rest: HashMap<Entity, Transform> }

pub fn plugin(app: &mut App) {
    app.add_systems(FixedUpdate, run.after(script::run).run_if(running))
        // O modelo terminou de montar (ou foi trocado no disco): as partes soltas dele vao para os objetos delas.
        .add_observer(|ev: On<WorldInstanceReady>, pieces: Query<(Entity, &Piece)>, mut cmd: Commands| {
            for (e, p) in &pieces { if p.of == ev.entity { cmd.queue(move |w: &mut World| settle(w, e)); } }
        });
}

/// How the error of `find` ends while the file is on its way.
const LOADING: &str = "is still loading";
/// Pose da parte vista do objeto do modelo, como esta no arquivo, e o no dela.
fn find(world: &World, of: Entity, name: &str) -> Result<(Transform, Handle<GltfNode>), String> {
    let o = world.get::<Obj>(of).ok_or("the model's object doesn't exist")?;
    let path = &o.def.components.model.as_ref().ok_or_else(|| format!("'{}' has no model", o.def.id))?.path;
    let g = world.resource::<AssetServer>().get_handle::<Gltf>(path.clone()).and_then(|h| world.resource::<Assets<Gltf>>().get(&h)).ok_or_else(|| format!("model '{path}' {LOADING}"))?;
    let nodes = world.resource::<Assets<GltfNode>>();
    let Some(want) = g.named_nodes.get(name) else {
        let mut all: Vec<&str> = g.named_nodes.keys().map(|k| &**k).collect();
        all.sort_unstable();
        return Err(format!("the model of '{}' has no part '{name}'; it has: {}", o.def.id, all.join(", ")));
    };
    let mut up: HashMap<AssetId<GltfNode>, AssetId<GltfNode>> = HashMap::new();
    for h in &g.nodes { for c in nodes.get(h).into_iter().flat_map(|n| &n.children) { up.insert(c.id(), h.id()); } }
    let (mut at, mut t) = (want.id(), Transform::IDENTITY);
    loop {
        t = nodes.get(at).map(|n| n.transform).unwrap_or_default() * t;
        match up.get(&at) { Some(p) => at = *p, None => return Ok((t, want.clone())) }
    }
}
pub fn rest(world: &World, of: Entity, name: &str) -> Result<Transform, String> { find(world, of, name).map(|x| x.0) }

/// Liga o objeto a parte do modelo. Chame com os pais ja ligados e antes das juntas.
pub fn place(world: &mut World, o: &core::GameObject) {
    let Some(p) = &o.components.model_part else { return };
    let ix = &world.resource::<Index>().0;
    let (Some(e), Some(of)) = (ix.get(&o.id).copied(), ix.get(&p.of).copied()) else { return };
    world.entity_mut(e).insert(Piece { of, placed: false });
    settle(world, e);
}
/// Poe o objeto onde a parte esta e traz a parte para dentro dele. O que ainda nao carregou fica para quando o modelo chegar.
fn settle(world: &mut World, e: Entity) {
    let Some((of, placed)) = world.get::<Piece>(e).map(|p| (p.of, p.placed)) else { return };
    let Some(def) = world.get::<Obj>(e).map(|o| o.def.clone()) else { return };
    let Some(part) = def.components.model_part.as_ref().map(|p| p.part.clone()) else { return };
    if world.get_entity(of).is_err() { return; }
    if !placed {
        let (local, node) = match find(world, of, &part) {
            Ok(x) => x,
            Err(m) => { if !m.ends_with(LOADING) { script::error(world, format!("{}: {m}", def.id)); } return; }
        };
        let here = joint::pose(world, of) * local;
        let up = world.get::<ChildOf>(e).map(|c| c.parent());
        let t = match up { Some(p) if p == of => local, Some(p) => Transform::from_matrix(joint::pose(world, p).to_matrix().inverse() * here.to_matrix()), None => here };
        world.entity_mut(e).insert((t, Piece { of, placed: true }));
        // A forma da colisao vem da parte, quando nenhuma foi escolhida.
        if let Some(k) = &def.components.collider && k.shape.is_none() && def.components.mesh.is_none() {
            let path = world.get::<Obj>(of).and_then(|o| o.def.components.model.as_ref().map(|m| m.path.clone())).unwrap_or_default();
            if let Some(s) = hull::part(world, &path, &part, node, k.fit.unwrap_or(core::Fit::Hull)) { spawn::solid(world, e, &def.components, s); }
        }
        // O modelo chegou depois da junta (cena parada no editor): prende de novo, agora no lugar certo.
        if world.get::<joint::Joint>(e).is_some() { spawn::join(world, &def); }
    }
    let mut todo: Vec<Entity> = world.get::<Children>(of).map(|c| c.iter().collect()).unwrap_or_default();
    while let Some(n) = todo.pop() {
        if world.get::<Obj>(n).is_some() { continue; }
        if world.get::<Name>(n).is_some_and(|s| s.as_str() == part) { world.entity_mut(n).insert((ChildOf(e), Transform::IDENTITY)); return; }
        todo.extend(world.get::<Children>(n).into_iter().flat_map(|c| c.iter()));
    }
}


pub fn order(world: &mut World, e: Entity, name: &str, pose: Pose) {
    if world.get::<Parts>(e).is_none() { world.entity_mut(e).insert(Parts::default()); }
    let mut p = world.get_mut::<Parts>(e).expect("was just added");
    // O ultimo pedido da mesma parte vale.
    match p.orders.iter_mut().find(|o| o.name == name) { Some(o) => o.pose = pose, None => p.orders.push(Order { name: name.into(), pose, waited: 0.0 }) }
}

fn run(mut cmd: Commands, mut q: Query<(Entity, &Obj, &mut Parts)>, tree: Query<(Option<&Children>, Option<&Name>, Has<Obj>)>, mut poses: Query<&mut Transform>, sc: Res<script::Scripts>, time: Res<Time<Fixed>>) {
    let dt = time.timestep().as_secs_f32();
    for (e, o, mut p) in &mut q {
        let p = p.bypass_change_detection();
        if p.orders.is_empty() && p.going.is_empty() { continue; }
        let mut wait = vec![];
        for mut x in std::mem::take(&mut p.orders) {
            // Desce so pelo modelo: um objeto filho tem as partes dele.
            let (mut todo, mut names, mut found) = (vec![e], vec![], None);
            while let Some(n) = todo.pop() {
                let Ok((kids, name, object)) = tree.get(n) else { continue };
                if object && n != e { continue; }
                if let Some(s) = name && n != e { if s.as_str() == x.name { found = Some(n); break; } names.push(s.as_str().to_string()); }
                todo.extend(kids.into_iter().flatten());
            }
            let Some(n) = found else {
                // O modelo pode estar carregando.
                x.waited += dt;
                if names.is_empty() && x.waited < 5.0 || x.waited < 0.1 { wait.push(x); continue; }
                names.sort(); names.dedup();
                sc.shared.lock().unwrap().errors.push(format!("set_part: the model of '{}' has no part '{}'; it has: {}", o.def.id, x.name, names.join(", ")));
                continue;
            };
            if let Some(v) = x.pose.visible { cmd.entity(n).try_insert(if v { Visibility::Inherited } else { Visibility::Hidden }); }
            let Ok(now) = poses.get(n).copied() else { continue };
            let rest = *p.rest.entry(n).or_insert(now);
            // O que o pedido nao traz fica como esta.
            let to = Transform { rotation: x.pose.rotation.map_or(now.rotation, |r| rest.rotation * r), translation: x.pose.position.map_or(now.translation, |v| rest.translation + v), scale: x.pose.scale.map_or(now.scale, |v| rest.scale * v) };
            p.going.retain(|g| g.node != n);
            if to != now { p.going.push(Going { node: n, from: now, to, at: 0.0, secs: x.pose.secs }); }
        }
        p.orders = wait;
        p.going.retain_mut(|g| {
            g.at += dt;
            let k = if g.secs <= 0.0 { 1.0 } else { tween::smooth((g.at / g.secs).min(1.0)) };
            let Ok(mut t) = poses.get_mut(g.node) else { return false };
            *t = Transform { translation: g.from.translation.lerp(g.to.translation, k), rotation: g.from.rotation.slerp(g.to.rotation, k), scale: g.from.scale.lerp(g.to.scale, k) };
            g.at < g.secs
        });
    }
}
