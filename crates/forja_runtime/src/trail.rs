//! Rastro: fita que fica por onde o objeto passou (pneu, espada, projetil) e some aos poucos.
use crate::*;
use bevy::{camera::primitives::Aabb, mesh::Indices};
use std::collections::VecDeque;

#[derive(Component)]
pub struct Trail { pub on: bool, ribbon: Entity }
/// A fita e uma entidade a parte: continua sumindo depois que o dono deixa de existir.
#[derive(Component)]
pub struct Ribbon { def: core::Trail, owner: Entity, points: VecDeque<Point>, tint: LinearRgba }
/// `cut`: nao liga com o ponto anterior.
#[derive(Clone, Copy)]
struct Point { at: Vec3, age: f32, cut: bool }

const MAX_POINTS: usize = 256;
/// Acima disto (m/s) o objeto foi teleportado, e a fita recomeca.
const TELEPORT: f32 = 400.0;

pub fn plugin(app: &mut App) { app.add_systems(PostUpdate, update.after(TransformSystems::Propagate).before(bevy::camera::visibility::VisibilitySystems::CheckVisibility).run_if(running)); }

pub fn attach(world: &mut World, e: Entity, def: &core::Trail) {
    if world.contains_resource::<EditMode>() { return; }
    let mat = spawn::material(world, "#ffffff", 0.0, 1.0, 0.0, None, true);
    let mesh = world.resource_mut::<Assets<Mesh>>().add(Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, default()));
    let c = spawn::color(&def.color).to_linear();
    // Cor acima de 1 vira brilho quando a cena tem bloom.
    let k = 1.0 + def.emissive.max(0.0);
    let tint = LinearRgba::new(c.red * k, c.green * k, c.blue * k, c.alpha);
    let ribbon = world.spawn((Ribbon { def: def.clone(), owner: e, points: default(), tint }, Mesh3d(mesh), MeshMaterial3d(mat), Visibility::Hidden,
        Aabb::default(), bevy::light::NotShadowCaster, bevy::light::NotShadowReceiver)).id();
    world.entity_mut(e).insert(Trail { on: def.on, ribbon });
}

type Drawn<'a> = (Entity, &'a mut Ribbon, &'a Mesh3d, &'a mut Visibility, &'a mut Aabb);
fn update(mut cmd: Commands, mut q: Query<Drawn>, owners: Query<(&Trail, &GlobalTransform)>, cams: Query<&GlobalTransform, crate::view::GameCam>, mut meshes: ResMut<Assets<Mesh>>, time: Res<Time<Virtual>>) {
    let dt = time.delta_secs();
    if dt <= 0.0 { return; }
    let eye = cams.iter().next().map_or(Vec3::Y * 1000.0, |c| c.translation());
    for (e, mut r, mesh, mut vis, mut aabb) in &mut q {
        let (life, width) = (r.def.lifetime.max(0.01), r.def.width);
        let owner = owners.get(r.owner).ok().filter(|(t, _)| t.ribbon == e);
        let head = owner.filter(|(t, _)| t.on).map(|(_, g)| g.translation());
        advance(&mut r.points, head, dt, life, width);
        if r.points.len() < 2 {
            if owner.is_none() && r.points.is_empty() { cmd.entity(e).try_despawn(); }
            vis.set_if_neq(Visibility::Hidden);
            continue;
        }
        let (pos, col, ix) = build(&r, eye);
        if ix.is_empty() { vis.set_if_neq(Visibility::Hidden); continue; }
        // Caixa da fita de agora: fora da camera, nao e desenhada (antes ia sempre, com NoFrustumCulling).
        let (lo, hi) = pos.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(Vec3::from(*p)), b.max(Vec3::from(*p))));
        aabb.set_if_neq(Aabb::from_min_max(lo, hi));
        if let Some(mut m) = meshes.get_mut(&mesh.0) {
            m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
            m.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
            m.insert_indices(Indices::U32(ix));
        }
        vis.set_if_neq(Visibility::Visible);
    }
}

/// Envelhece a fita e leva a ponta ate `head`. Sem `head`, o rastro esta desligado.
fn advance(p: &mut VecDeque<Point>, head: Option<Vec3>, dt: f32, life: f32, width: f32) {
    for x in p.iter_mut() { x.age += dt; }
    while p.front().is_some_and(|x| x.age >= life) { p.pop_front(); }
    if let Some(x) = p.front_mut() { x.cut = true; }
    let Some(at) = head else {
        // A ponta solta marca onde a fita recomeca quando ligar de novo.
        if let Some(x) = p.back_mut() && x.age <= dt * 1.5 { x.age = x.age.max(dt * 2.0); }
        return;
    };
    let live = p.back().is_some_and(|x| x.age <= dt * 1.5 && x.at.distance(at) < TELEPORT * dt);
    let step = (width * 0.5).clamp(0.03, 0.5);
    let n = p.len();
    if live && n >= 2 && !p[n - 1].cut && p[n - 2].at.distance(at) < step {
        // Ainda perto do ultimo ponto fixo: so a ponta anda.
        let x = p.back_mut().unwrap();
        (x.at, x.age) = (at, 0.0);
    } else {
        p.push_back(Point { at, age: 0.0, cut: !live });
        if p.len() > MAX_POINTS { p.pop_front(); p[0].cut = true; }
    }
}

type Geometry = (Vec<[f32; 3]>, Vec<[f32; 4]>, Vec<u32>);
fn build(r: &Ribbon, eye: Vec3) -> Geometry {
    let (p, d, life) = (&r.points, &r.def, r.def.lifetime.max(0.01));
    let (mut pos, mut col, mut ix) = (Vec::with_capacity(p.len() * 2), Vec::with_capacity(p.len() * 2), Vec::with_capacity(p.len() * 6));
    let mut side = Vec3::X;
    for i in 0..p.len() {
        let a = if p[i].cut { p[i].at } else { p[i - 1].at };
        let b = p.get(i + 1).filter(|n| !n.cut).map_or(p[i].at, |n| n.at);
        let up = if d.flat { Vec3::Y } else { eye - p[i].at };
        // Parado, ou vindo reto para a camera, mantem o lado anterior.
        if let Some(s) = (b - a).cross(up).try_normalize() { side = s; }
        let k = (p[i].age / life).clamp(0.0, 1.0);
        let w = side * (d.width + (d.width_end - d.width) * k) / 2.0;
        let c = [r.tint.red, r.tint.green, r.tint.blue, r.tint.alpha * (1.0 - k)];
        pos.extend([(p[i].at - w).to_array(), (p[i].at + w).to_array()]);
        col.extend([c, c]);
        if !p[i].cut { let n = i as u32 * 2; ix.extend([n - 2, n - 1, n, n, n - 1, n + 1]); }
    }
    (pos, col, ix)
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;

    fn ribbon(points: VecDeque<Point>, flat: bool) -> Ribbon {
        Ribbon { def: core::Trail { flat, width: 0.4, lifetime: 1.0, ..default() }, owner: Entity::PLACEHOLDER, points, tint: LinearRgba::WHITE }
    }
    /// Anda 10 m/s em +x por `n` quadros a partir de `from`.
    fn walk(p: &mut VecDeque<Point>, from: f32, n: u32) { for i in 0..n { advance(p, Some(Vec3::X * (from + i as f32 * 10.0 * DT)), DT, 1.0, 0.4); } }

    #[test]
    fn follows_and_fades() {
        let mut p = VecDeque::new();
        walk(&mut p, 0.0, 120);
        let (first, last) = (p[0], p[p.len() - 1]);
        assert!((last.at.x - 119.0 * 10.0 * DT).abs() < 1e-3 && last.age == 0.0);
        assert!((last.at.x - first.at.x - 10.0).abs() < 0.5, "um segundo de rastro tem 10 m: {}", last.at.x - first.at.x);
        for _ in 0..61 { advance(&mut p, None, DT, 1.0, 0.4); }
        assert!(p.is_empty());
    }
    #[test]
    fn breaks_when_off_or_teleported() {
        let mut p = VecDeque::new();
        walk(&mut p, 0.0, 10);
        for _ in 0..3 { advance(&mut p, None, DT, 1.0, 0.4); }
        walk(&mut p, 3.0, 10);
        walk(&mut p, 500.0, 10);
        assert_eq!(p.iter().filter(|x| x.cut).count(), 3);
        let r = ribbon(p, true);
        let (pos, _, ix) = build(&r, Vec3::Y * 10.0);
        for t in ix.as_chunks::<3>().0 { let x: Vec<f32> = t.iter().map(|i| pos[*i as usize][0]).collect(); assert!((x[0] - x[1]).abs() < 1.0 && (x[0] - x[2]).abs() < 1.0, "triangulo atravessa o corte: {x:?}"); }
    }
    #[test]
    fn standing_still_costs_nothing() {
        let mut p = VecDeque::new();
        for _ in 0..600 { advance(&mut p, Some(Vec3::ONE), DT, 1.0, 0.4); }
        assert!(p.len() <= 3, "{}", p.len());
    }
    #[test]
    fn flat_ribbon_lies_on_the_ground() {
        let mut p = VecDeque::new();
        walk(&mut p, 0.0, 30);
        let (pos, col, _) = build(&ribbon(p, true), Vec3::ZERO);
        assert!(pos.iter().all(|v| v[1].abs() < 1e-6 && v[2].abs() > 0.1));
        assert!(col[0][3] < col[col.len() - 1][3]);
    }
}
