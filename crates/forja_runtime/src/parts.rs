//! Mexer numa parte do modelo pelo nome dela no .glb (porta, torre, tampa, cabeca): girar, deslocar, esconder.
//! Os valores contam a partir da pose do arquivo. So custa enquanto a parte se move.
use crate::{tween, *};

#[derive(Clone, Debug, Default)]
pub struct Pose { pub rotation: Option<Quat>, pub position: Option<Vec3>, pub scale: Option<Vec3>, pub visible: Option<bool>, pub secs: f32 }
struct Order { name: String, pose: Pose, waited: f32 }
struct Going { node: Entity, from: Transform, to: Transform, at: f32, secs: f32 }
#[derive(Component, Default)]
pub struct Parts { orders: Vec<Order>, going: Vec<Going>, rest: HashMap<Entity, Transform> }

pub fn plugin(app: &mut App) { app.add_systems(FixedUpdate, run.after(script::run).run_if(running)); }

pub fn order(world: &mut World, e: Entity, name: &str, pose: Pose) {
    if world.get::<Parts>(e).is_none() { world.entity_mut(e).insert(Parts::default()); }
    let mut p = world.get_mut::<Parts>(e).expect("acabou de entrar");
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
                sc.shared.lock().unwrap().errors.push(format!("set_part: o modelo de '{}' nao tem a parte '{}'; tem: {}", o.def.id, x.name, names.join(", ")));
                continue;
            };
            if let Some(v) = x.pose.visible { cmd.entity(n).insert(if v { Visibility::Inherited } else { Visibility::Hidden }); }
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
