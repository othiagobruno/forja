//! Pintura de carro (componente `paint`, docs/TCR.md item 4). Troca os materiais do modelo pelo papel de cada um
//! (lataria, vidro, farol, lanterna, ou peca com cor propria) e poe o facho do farol e o neon embaixo.
//! So trabalha quando a pintura muda ou o modelo termina de carregar: parado, nao gasta nada (docs/LEVE.md).
//! Carros com a mesma pintura dividem os mesmos materiais, e o motor desenha os iguais de uma vez.
use crate::{core::paint::Role, *};
use bevy::{math::Affine3A, light::NotShadowCaster, mesh::VertexAttributeValues, world_serialization::WorldInstanceReady};
use forja_core::visual::Quality;

/// Pintura atual do objeto. Mudar este componente repinta o carro no proximo quadro.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct CarPaint(pub core::Paint);
/// Material que veio do modelo, antes da pintura: a base de toda repintura.
#[derive(Component, Clone)]
struct Original(Handle<StandardMaterial>);
/// Facho do farol e neon que a pintura criou. Saem a cada repintura.
#[derive(Component)]
struct Extra;

/// Materiais pintados, pela base e pela pintura. Mesmo teto e limpeza do cache de spawn.
#[derive(Resource, Default)]
struct Painted(HashMap<String, Handle<StandardMaterial>>);
const CACHE_MAX: usize = 512;

pub fn plugin(app: &mut App) {
    app.init_resource::<Painted>()
        .add_observer(|ev: On<WorldInstanceReady>, mut q: Query<&mut CarPaint>| { if let Ok(mut p) = q.get_mut(ev.entity) { p.set_changed(); } })
        .add_systems(Update, repaint)
        .add_systems(PostUpdate, (|mut q: Query<&mut CarPaint>| q.iter_mut().for_each(|mut p| p.set_changed())).run_if(resource_changed::<crate::visual::QualityLevel>));
}

pub fn attach(world: &mut World, e: Entity, p: &core::Paint) { world.entity_mut(e).insert(CarPaint(p.clone())); }
/// Tira a pintura: o modelo volta aos materiais dele, e o facho e o neon somem.
pub fn detach(world: &mut World, e: Entity) {
    if world.entity_mut(e).take::<CarPaint>().is_none() { return; }
    let mut todo: Vec<Entity> = world.get::<Children>(e).map(|c| c.iter().collect()).unwrap_or_default();
    while let Some(x) = todo.pop() {
        if world.get::<Obj>(x).is_some() { continue; }
        if world.get::<Extra>(x).is_some() { world.entity_mut(x).despawn(); continue; }
        if let Some(c) = world.get::<Children>(x) { todo.extend(c.iter()); }
        if let Some(o) = world.entity_mut(x).take::<Original>() { world.entity_mut(x).insert(MeshMaterial3d(o.0)); }
    }
}

/// Junta uma mudanca na pintura (campos do `paint`; `parts` soma as pecas, `null` apaga o campo).
pub fn change(world: &mut World, e: Entity, patch: &serde_json::Value) -> Result<(), String> {
    let cur = world.get::<CarPaint>(e).map(|p| p.0.clone()).unwrap_or_default();
    let next = merge(&cur, patch)?;
    if next != cur { world.entity_mut(e).insert(CarPaint(next)); }
    Ok(())
}
pub fn merge(cur: &core::Paint, patch: &serde_json::Value) -> Result<core::Paint, String> {
    use serde_json::Value;
    let mut v = serde_json::to_value(cur).map_err(|e| e.to_string())?;
    let (Value::Object(base), Some(p)) = (&mut v, patch.as_object()) else { return Err("a pintura precisa de um mapa, como #{color: \"#ff0000\"}".into()) };
    for (k, x) in p {
        match (k.as_str(), x) {
            (_, Value::Null) => { base.remove(k); }
            ("parts", Value::Object(add)) => {
                let have = base.entry("parts").or_insert_with(|| Value::Object(Default::default()));
                let Value::Object(have) = have else { continue };
                for (pk, pv) in add { if pv.is_null() { have.remove(pk); } else { have.insert(pk.clone(), pv.clone()); } }
            }
            _ => { base.insert(k.clone(), x.clone()); }
        }
    }
    let p: core::Paint = serde_json::from_value(v).map_err(|e| format!("pintura invalida: {e}"))?;
    if let Some(c) = p.colors().find(|c| core::parse_color(c).is_none()) { return Err(format!("cor invalida '{c}'; use #rrggbb")); }
    Ok(p)
}

fn repaint(world: &mut World) {
    let todo: Vec<Entity> = world.query_filtered::<Entity, Changed<CarPaint>>().iter(world).collect();
    for e in todo { apply(world, e); }
}

/// Caixa em volta do carro, no espaco do objeto, e o centro dos farois.
#[derive(Default)]
struct Shape { body: Option<(Vec3, Vec3)>, all: Option<(Vec3, Vec3)>, lights: Vec<Vec3> }
fn grow(b: &mut Option<(Vec3, Vec3)>, a: Vec3, c: Vec3) { *b = Some(match *b { Some((x, y)) => (x.min(a), y.max(c)), None => (a, c) }); }
impl Shape {
    fn add(&mut self, a: Vec3, b: Vec3, body: bool) { grow(&mut self.all, a, b); if body { grow(&mut self.body, a, b); } }
}

fn apply(world: &mut World, e: Entity) {
    let Some(p) = world.get::<CarPaint>(e).map(|p| p.0.clone()) else { return };
    let old: Vec<Entity> = world.get::<Children>(e).map(|c| c.iter().filter(|&k| world.get::<Extra>(k).is_some()).collect()).unwrap_or_default();
    for k in old { world.entity_mut(k).despawn(); }
    let mut shape = Shape::default();
    // Malha simples: ela mesma e a lataria.
    if let Some(m) = world.get::<Obj>(e).and_then(|o| o.def.components.mesh.clone()) {
        let base = spawn::mesh_material(world, &m);
        let h = painted(world, &base, Role::Body, None, &p);
        world.entity_mut(e).insert(MeshMaterial3d(h));
        if let Some((a, b)) = bounds(world, e) { shape.add(a, b, true); }
    }
    // Modelo: cada parte pelo nome do material ou da peca. Outros objetos da cena (rodas) ficam de fora.
    let mut todo: Vec<(Entity, Affine3A)> = world.get::<Children>(e).map(|c| c.iter().map(|k| (k, Affine3A::IDENTITY)).collect()).unwrap_or_default();
    while let Some((x, up)) = todo.pop() {
        if world.get::<Obj>(x).is_some() || world.get::<Extra>(x).is_some() { continue; }
        let here = up * world.get::<Transform>(x).map_or(Affine3A::IDENTITY, |t| t.compute_affine());
        if let Some(c) = world.get::<Children>(x) { todo.extend(c.iter().map(|k| (k, here))); }
        let Some(cur) = world.get::<MeshMaterial3d<StandardMaterial>>(x).map(|m| m.0.clone()) else { continue };
        let base = match world.get::<Original>(x) { Some(o) => o.0.clone(), None => { world.entity_mut(x).insert(Original(cur.clone())); cur } };
        let mat = world.get::<bevy::gltf::GltfMaterialName>(x).map(|n| n.0.clone()).unwrap_or_default();
        let node = world.get::<ChildOf>(x).and_then(|c| world.get::<Name>(c.parent())).map(|n| n.as_str().to_string()).unwrap_or_default();
        let own = world.get::<Name>(x).map(|n| n.as_str().to_string()).unwrap_or_default();
        let part = p.part_color(&[&mat, &node, &own]).map(str::to_string);
        let role = match Role::of(&mat) { Role::Other => Role::of(&node), r => r };
        let h = painted(world, &base, role, part.as_deref(), &p);
        world.entity_mut(x).insert(MeshMaterial3d(h));
        if let Some((a, b)) = bounds(world, x) {
            let (a, b) = moved(here, a, b);
            shape.add(a, b, role == Role::Body);
            if role == Role::Headlight { shape.lights.push((a + b) / 2.0); }
        }
    }
    extras(world, e, &p, &shape);
}

/// Caixa da malha da entidade, no espaco dela.
fn bounds(world: &World, x: Entity) -> Option<(Vec3, Vec3)> {
    let m = world.resource::<Assets<bevy::prelude::Mesh>>().get(&world.get::<Mesh3d>(x)?.0)?;
    if let Some(b) = m.final_aabb { return Some((b.min.into(), b.max.into())); }
    let Some(VertexAttributeValues::Float32x3(v)) = m.attribute(bevy::prelude::Mesh::ATTRIBUTE_POSITION) else { return None };
    let mut it = v.iter().map(|p| Vec3::from(*p));
    let f = it.next()?;
    Some(it.fold((f, f), |(a, b), p| (a.min(p), b.max(p))))
}
fn moved(t: Affine3A, a: Vec3, b: Vec3) -> (Vec3, Vec3) {
    let (c, h) = ((a + b) / 2.0, (b - a) / 2.0);
    let c = t.transform_point3(c);
    let m = t.matrix3;
    let h = Vec3::new(m.x_axis.x.abs() * h.x + m.y_axis.x.abs() * h.y + m.z_axis.x.abs() * h.z,
        m.x_axis.y.abs() * h.x + m.y_axis.y.abs() * h.y + m.z_axis.y.abs() * h.z,
        m.x_axis.z.abs() * h.x + m.y_axis.z.abs() * h.y + m.z_axis.z.abs() * h.z);
    (c - h, c + h)
}

/// Material pintado a partir do material do modelo. Iguais saem do cache.
fn painted(world: &mut World, base: &Handle<StandardMaterial>, role: Role, part: Option<&str>, p: &core::Paint) -> Handle<StandardMaterial> {
    let look = match (role, part) {
        (Role::Body, c) => format!("b{}|{}|{}|{}", c.unwrap_or(&p.color), p.metallic, p.roughness, p.clearcoat),
        (_, Some(c)) => format!("c{c}"),
        (Role::Glass, None) => match p.tint { Some(t) => format!("g{t}"), None => return base.clone() },
        (Role::Headlight | Role::Taillight, None) => format!("l{}", p.lights),
        (Role::Other, None) => return base.clone(),
    };
    let key = format!("{:?}|{role:?}|{look}", base.id());
    if let Some(h) = world.resource::<Painted>().0.get(&key) { return h.clone(); }
    let Some(mut m) = world.resource::<Assets<StandardMaterial>>().get(base).cloned() else { return base.clone() };
    let keep_alpha = |c: Color, a: f32| c.with_alpha(a);
    match (role, part) {
        (Role::Body, c) => {
            m.base_color = keep_alpha(spawn::color(c.unwrap_or(&p.color)), m.base_color.alpha());
            m.metallic = p.metallic.clamp(0.0, 1.0);
            m.perceptual_roughness = p.roughness.clamp(0.04, 1.0);
            m.clearcoat = p.clearcoat.clamp(0.0, 1.0);
            m.clearcoat_perceptual_roughness = 0.06;
        }
        (_, Some(c)) => m.base_color = spawn::color(c),
        (Role::Glass, None) => {
            let [r, g, b, a] = core::Paint::glass(p.tint.unwrap_or(0.0));
            (m.base_color, m.alpha_mode, m.metallic, m.perceptual_roughness, m.reflectance) = (Color::srgba(r, g, b, a), AlphaMode::Blend, 0.0, 0.05, 0.7);
        }
        (Role::Headlight, None) => m.emissive = if p.lights { m.base_color.to_linear() * 14.0 } else { LinearRgba::BLACK },
        (Role::Taillight, None) => m.emissive = if p.lights { m.base_color.to_linear() * 5.0 } else { LinearRgba::BLACK },
        (Role::Other, None) => {}
    }
    let h = world.resource_mut::<Assets<StandardMaterial>>().add(m);
    let cache = &mut world.resource_mut::<Painted>().0;
    if cache.len() >= CACHE_MAX { cache.retain(|_, h| !thrift::idle(h)); if cache.len() >= CACHE_MAX { cache.clear(); } }
    cache.insert(key, h.clone());
    h
}

/// Facho do farol (uma luz so, sem sombra, na media e na alta) e neon embaixo (faixa que brilha e, fora da baixa, luz no chao).
fn extras(world: &mut World, e: Entity, p: &core::Paint, s: &Shape) {
    // O neon fica embaixo da lataria (sem as rodas); sem lataria conhecida, embaixo do modelo inteiro.
    let Some((min, max)) = s.body.or(s.all) else { return };
    let q = crate::visual::device_quality(world);
    if p.lights && q >= Quality::Medium && !s.lights.is_empty() {
        let at = s.lights.iter().copied().sum::<Vec3>() / s.lights.len() as f32;
        let tf = Transform::from_translation(at + Vec3::NEG_Z * 0.15).looking_to(Vec3::new(0.0, -0.12, -1.0), Vec3::Y);
        world.spawn((Extra, ChildOf(e), tf, SpotLight { color: Color::srgb(1.0, 0.95, 0.85), intensity: 400_000.0, range: 30.0,
            outer_angle: 0.55, inner_angle: 0.3, shadow_maps_enabled: false, ..default() }));
    }
    let Some(c) = p.neon.as_deref() else { return };
    let col = spawn::color(c);
    let (size, mid) = (max - min, (min + max) / 2.0);
    let strip = spawn::mesh(world, Shape3::Box, [size.x * 0.8, 0.025, size.z * 0.8]);
    let mat = spawn::material(world, c, 0.0, 1.0, 6.0, None, false);
    world.spawn((Extra, ChildOf(e), Transform::from_xyz(mid.x, min.y - 0.015, mid.z), Mesh3d(strip), MeshMaterial3d(mat), NotShadowCaster));
    if q >= Quality::Medium {
        world.spawn((Extra, ChildOf(e), Transform::from_xyz(mid.x, min.y - 0.05, mid.z),
            PointLight { color: col, intensity: 80_000.0, range: (size.z * 0.9).max(2.5), shadow_maps_enabled: false, ..default() }));
    }
}
type Shape3 = core::Shape;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn mudanca_soma_as_pecas_e_apaga_com_null() {
        let p = merge(&core::Paint::default(), &json!({"color": "#00ff00", "parts": {"capo": "#000000"}})).unwrap();
        let p = merge(&p, &json!({"parts": {"teto": "#ffffff"}, "neon": "#00aaff"})).unwrap();
        assert_eq!((p.color.as_str(), p.parts.len(), p.neon.as_deref()), ("#00ff00", 2, Some("#00aaff")));
        let p = merge(&p, &json!({"parts": {"capo": null}, "neon": null})).unwrap();
        assert_eq!((p.parts.len(), p.neon.as_deref()), (1, None));
        assert!(merge(&core::Paint::default(), &json!({"parts": {"capo": null}})).unwrap().parts.is_empty(), "tirar peca que nao tinha");
        assert!(merge(&p, &json!({"cor": "#fff"})).is_err(), "campo que nao existe");
        assert!(merge(&p, &json!({"color": "vermelho"})).is_err(), "cor invalida");
    }
}
