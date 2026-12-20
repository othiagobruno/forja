//! Versoes leves de um modelo: cada malha ganha a faixa de distancia da camera em que aparece, e a Bevy mistura
//! as duas versoes por um instante na troca (sem salto). Cada versao e um modelo inteiro, filho do objeto.
use crate::{terrain::Made, *};
use bevy::{camera::visibility::VisibilityRange, world_serialization::WorldInstanceReady};

/// Distancias de cada versao, comecando pelo modelo principal.
#[derive(Component)]
pub struct Levels(Vec<(f32, f32)>);
/// Modelo mais leve: qual versao (1 em diante).
#[derive(Component)]
struct Lighter(usize);

pub fn plugin(app: &mut App) { app.add_observer(ready); }

pub fn attach(world: &mut World, e: Entity, l: &core::Lod) {
    detach(world, e);
    let ranges = l.ranges();
    world.entity_mut(e).insert(Levels(ranges));
    for (i, v) in l.sorted().into_iter().enumerate() {
        if v.model.is_empty() { continue; }
        let scene = world.resource::<AssetServer>().load(GltfAssetLabel::Scene(0).from_asset(v.model.clone()));
        world.spawn((Made, Lighter(i + 1), Name::new(format!("versao {}", i + 1)), WorldAssetRoot(scene), Transform::default(), Visibility::Inherited, ChildOf(e)));
    }
    // O modelo principal ja pode estar montado (mudanca ao vivo).
    mark(world, e, 0);
}
pub fn detach(world: &mut World, e: Entity) {
    let old: Vec<Entity> = world.get::<Children>(e).map(|c| c.iter().filter(|k| world.get::<Lighter>(*k).is_some()).collect()).unwrap_or_default();
    for k in old { world.entity_mut(k).despawn(); }
    if world.entity_mut(e).take::<Levels>().is_some() { unmark(world, e); }
}

fn ready(ev: On<WorldInstanceReady>, mut cmd: Commands) {
    let e = ev.entity;
    cmd.queue(move |world: &mut World| {
        if world.get::<Levels>(e).is_some() { mark(world, e, 0); }
        else if let Some(&Lighter(i)) = world.get::<Lighter>(e) && let Some(&ChildOf(owner)) = world.get::<ChildOf>(e) { mark(world, owner, i); }
    });
}

/// Faixa da versao `i` em cada malha dela. A versao 0 sao as malhas do proprio objeto, fora das versoes leves.
fn mark(world: &mut World, owner: Entity, i: usize) {
    let Some(r) = world.get::<Levels>(owner).and_then(|l| l.0.get(i).copied()) else { return };
    let range = range(r);
    let root = if i == 0 { Some(owner) } else { world.get::<Children>(owner).and_then(|c| c.iter().find(|k| world.get::<Lighter>(*k).is_some_and(|l| l.0 == i))) };
    let Some(root) = root else { return };
    for m in meshes(world, root) {
        world.entity_mut(m).insert(range.clone());
        // Mascara com corte 0 (nunca corta): so assim a Bevy mistura as versoes tambem na passada de profundidade
        // (qualidade alta); opaco, a troca abre buracos. Vale para todos que usam o mesmo material, sem mudar o visual.
        if let Some(h) = world.get::<MeshMaterial3d<StandardMaterial>>(m).map(|h| h.0.clone()) { mixes(world, &h); }
    }
}
/// This material can mix with the distance in the depth pass too.
pub(crate) fn mixes(world: &mut World, h: &Handle<StandardMaterial>) {
    if let Some(mut all) = world.get_resource_mut::<Assets<StandardMaterial>>() { mix(&mut all, h.id()); }
}
pub(crate) fn mix(all: &mut Assets<StandardMaterial>, id: AssetId<StandardMaterial>) {
    if all.get(id).is_some_and(|x| x.alpha_mode == AlphaMode::Opaque) && let Some(mut x) = all.get_mut(id) { x.alpha_mode = AlphaMode::Mask(0.0); }
}
fn unmark(world: &mut World, e: Entity) {
    for m in meshes(world, e) { world.entity_mut(m).remove::<VisibilityRange>(); }
}
/// Malhas abaixo de `root`, sem entrar nas versoes leves nem em outros objetos da cena.
fn meshes(world: &World, root: Entity) -> Vec<Entity> {
    let (mut out, mut stack) = (vec![], vec![root]);
    while let Some(x) = stack.pop() {
        if world.get::<Mesh3d>(x).is_some() { out.push(x); }
        for k in world.get::<Children>(x).into_iter().flatten() {
            if world.get::<Lighter>(*k).is_none() && world.get::<Obj>(*k).is_none() && world.get::<crate::scatter::Copies>(*k).is_none() { stack.push(*k); }
        }
    }
    out
}
/// A troca dura os ultimos 10% de cada faixa.
fn range((from, to): (f32, f32)) -> VisibilityRange {
    let to = to.min(1.0e7);
    VisibilityRange { start_margin: from * 0.9..from, end_margin: if to >= 1.0e7 { to..to } else { to * 0.9..to }, use_aabb: false }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn troca_suave_no_fim_de_cada_faixa() {
        let l: core::Lod = serde_json::from_value(serde_json::json!({"levels": [{"model": "b.glb", "distance": 30}, {"model": "", "distance": 120}]})).unwrap();
        let r = range(l.ranges()[1]);
        assert_eq!((r.start_margin, r.end_margin), (27.0..30.0, 108.0..120.0));
        assert_eq!(range(l.ranges()[2]).end_margin, 1.0e7..1.0e7, "depois da ultima versao com modelo, nada");
    }
}
