//! Versoes leves de um modelo: cada malha ganha a faixa de distancia da camera em que aparece, e a Bevy mistura
//! as duas versoes por um instante na troca (sem salto). Cada versao e um modelo inteiro, filho do objeto.
use crate::{terrain::Made, *};
use bevy::{camera::visibility::VisibilityRange, shader::{Shader, Source}, world_serialization::WorldInstanceReady};

/// Distancias de cada versao, comecando pelo modelo principal.
#[derive(Component)]
pub struct Levels(Vec<(f32, f32)>);
/// Modelo mais leve: qual versao (1 em diante).
#[derive(Component)]
struct Lighter(usize);

pub fn plugin(app: &mut App) { app.add_observer(ready).add_systems(Update, fix_prepass); }

/// Conserto da Bevy 0.20: na passada so de profundidade (DepthPrepass, ligada na qualidade alta) o shader do material
/// mascarado nao faz a mistura das versoes. A profundidade das duas fica inteira e a troca abre buracos com o fundo.
/// Quando o shader chega, a mistura entra no texto dele, igual a da passada com normais. Se a Bevy mudar o arquivo
/// e o trecho nao bater, nada muda (a troca so volta a ter buracos na qualidade alta).
fn fix_prepass(mut done: Local<bool>, server: Res<AssetServer>, mut shaders: ResMut<Assets<Shader>>) {
    if *done { return; }
    let Some(h) = server.get_handle::<Shader>("embedded://bevy_pbr/render/pbr_prepass.wesl") else { *done = true; return };
    if !shaders.contains(&h) { return; }
    *done = true;
    let Some(text) = shaders.get(&h).and_then(|s| if let Source::Wesl(t) = &s.source { Some(t.to_string()) } else { None }) else { return };
    let Some(fixed) = with_dither(&text) else { bevy::log::warn!("versoes leves: o shader de profundidade da Bevy mudou; a troca pode abrir buracos na qualidade alta"); return };
    if let Some(mut s) = shaders.get_mut(&h) { s.source = Source::Wesl(fixed.into()); }
}
/// O texto do shader com a mistura na passada so de profundidade, ou None se o trecho nao estiver la.
fn with_dither(text: &str) -> Option<String> {
    const OLD: &str = "fn fragment(in: prepass_io::VertexOutput) {\n    pbr_prepass_functions::prepass_sample_color_and_alpha_discard(in);";
    const NEW: &str = "fn fragment(in: prepass_io::VertexOutput) {\n@if(!MESHLET_MESH_MATERIAL_PASS && VISIBILITY_RANGE_DITHER)\n    pbr_functions::visibility_range_dither(in.position, in.visibility_range_dither);\n    pbr_prepass_functions::prepass_sample_color_and_alpha_discard(in);";
    (text.matches(OLD).count() == 1).then(|| text.replace(OLD, NEW))
}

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
        if let Some(h) = world.get::<MeshMaterial3d<StandardMaterial>>(m).map(|h| h.0.clone())
            && world.resource::<Assets<StandardMaterial>>().get(&h).is_some_and(|x| x.alpha_mode == AlphaMode::Opaque)
            && let Some(mut x) = world.resource_mut::<Assets<StandardMaterial>>().get_mut(&h) { x.alpha_mode = AlphaMode::Mask(0.0); }
    }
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
            if world.get::<Lighter>(*k).is_none() && world.get::<Obj>(*k).is_none() { stack.push(*k); }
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
    fn conserto_da_passada_de_profundidade_bate_com_a_bevy() {
        // Fim do bevy_pbr 0.20.1 render/pbr_prepass.wesl, como esta no arquivo.
        let text = "    return out;\n}\n@else\n@fragment\nfn fragment(in: prepass_io::VertexOutput) {\n    pbr_prepass_functions::prepass_sample_color_and_alpha_discard(in);\n}\n";
        let fixed = with_dither(text).unwrap();
        assert!(fixed.contains("{\n@if(!MESHLET_MESH_MATERIAL_PASS && VISIBILITY_RANGE_DITHER)\n    pbr_functions::visibility_range_dither(in.position, in.visibility_range_dither);\n    pbr_prepass"));
        assert!(with_dither(&fixed).is_none(), "uma vez so");
    }

    #[test]
    fn troca_suave_no_fim_de_cada_faixa() {
        let l: core::Lod = serde_json::from_value(serde_json::json!({"levels": [{"model": "b.glb", "distance": 30}, {"model": "", "distance": 120}]})).unwrap();
        let r = range(l.ranges()[1]);
        assert_eq!((r.start_margin, r.end_margin), (27.0..30.0, 108.0..120.0));
        assert_eq!(range(l.ranges()[2]).end_margin, 1.0e7..1.0e7, "depois da ultima versao com modelo, nada");
    }
}
