//! IK de 2 ossos (componente `ik`): a ponta de uma corrente (mao ou pe) vai ate um objeto ou pisa no chao, e os
//! dois ossos de cima (cotovelo e ombro, joelho e coxa) dobram no plano em que a animacao ja dobrava. Roda depois
//! da animacao e antes de os giros descerem pela arvore, so nos objetos com o componente: sem `ik` na cena, o custo
//! e uma consulta vazia.
//!
//! - Alvo: o ponto do objeto (mais `offset`, no espaco dele), lido da pose deste quadro (alavanca girando nao
//!   atrasa um quadro).
//! - Chao: um raio para baixo embaixo do pe. O pe guarda a altura que a animacao da sobre a base do objeto (o passo
//!   continua levantando o pe) e inclina com a rampa. Quando um pe precisa descer mais do que a perna alcanca, o
//!   quadril desce junto.
//! - O que o IK escreveu e desfeito no quadro seguinte quando a animacao nao escreveu por cima: sem animacao, o
//!   resultado nao se acumula.
use crate::*;
use bevy::transform::TransformSystems;

#[derive(Component)]
pub struct Ik { chains: Vec<Chain>, wrote: Vec<(Entity, Transform, Transform)> }
struct Chain { def: core::IkChain, key: String, bones: Option<[Entity; 3]> }

/// Mudanca pedida pelo script (`set_ik`): so os campos com valor mudam.
#[derive(Default)]
pub struct Change { pub target: Option<Option<String>>, pub weight: Option<f32>, pub offset: Option<Vec3> }

/// Tempo gasto e o maior erro da ponta (metros) nas correntes com peso 1 e alvo ao alcance, para o relatorio do `run`.
#[derive(Resource, Default)]
pub struct Cost { pub total: std::time::Duration, pub frames: u32, pub worst: f32 }

pub fn plugin(app: &mut App) {
    app.init_resource::<Cost>().add_systems(PostUpdate, solve.after(bevy::app::AnimationSystems).before(TransformSystems::Propagate));
}

pub fn attach(world: &mut World, e: Entity, k: &core::Ik) {
    let chains = k.chains.iter().map(|d| Chain { def: d.clone(), key: core::glb::bone_key(&d.bone), bones: None }).collect();
    world.entity_mut(e).insert(Ik { chains, wrote: vec![] });
}

pub fn change(world: &mut World, e: Entity, bone: &str, c: Change) -> Result<(), String> {
    let Some(mut ik) = world.get_mut::<Ik>(e) else { return Err("the object has no ik component".into()) };
    let key = core::glb::bone_key(bone);
    let names: Vec<String> = ik.chains.iter().map(|k| k.def.bone.clone()).collect();
    let Some(k) = ik.chains.iter_mut().find(|k| k.key == key) else { return Err(format!("the ik has no chain with the tip \"{bone}\". Use: {}.", names.join(", "))) };
    if let Some(t) = c.target { k.def.target = t; }
    if let Some(w) = c.weight { k.def.weight = w; }
    if let Some(o) = c.offset { k.def.offset = o.into(); }
    Ok(())
}

/// Pose no mundo a partir dos `Transform` deste quadro (a propagacao ainda nao rodou).
pub(crate) fn world_of(mut e: Entity, tf: &Query<&mut Transform>, up: &Query<&ChildOf>) -> Transform {
    let mut acc = Transform::IDENTITY;
    loop {
        if let Ok(t) = tf.get(e) { acc = t.mul_transform(acc); }
        match up.get(e) { Ok(p) => e = p.parent(), Err(_) => return acc }
    }
}

/// Osso pelo nome dentro do modelo do objeto, sem entrar em outro objeto filho.
fn find_bone(e: Entity, key: &str, kids: &Query<&Children>, names: &Query<(&Name, Has<Obj>)>) -> Option<Entity> {
    let mut todo: Vec<Entity> = kids.get(e).map(|c| c.to_vec()).unwrap_or_default();
    while let Some(k) = todo.pop() {
        let Ok((n, obj)) = names.get(k) else { if let Ok(c) = kids.get(k) { todo.extend(c.iter()); } continue };
        if obj { continue; }
        if core::glb::bone_key(n.as_str()) == key { return Some(k); }
        if let Ok(c) = kids.get(k) { todo.extend(c.iter()); }
    }
    None
}

/// Giros a somar (do lado local) no osso de cima e no do meio para a ponta `c` chegar em `t` (Holden, "Simple Two
/// Joint IK").
/// `hint`: para que lado dobrar quando a animacao vem com o membro todo esticado.
pub fn two_bone(a: Vec3, b: Vec3, c: Vec3, t: Vec3, a_gr: Quat, b_gr: Quat, hint: Vec3) -> (Quat, Quat) {
    let eps = 1e-4;
    let (lab, lcb) = ((b - a).length(), (b - c).length());
    let lat = (t - a).length().clamp(eps, lab + lcb - eps);
    let angle = |x: Vec3, y: Vec3| x.normalize_or_zero().dot(y.normalize_or_zero()).clamp(-1.0, 1.0).acos();
    let (ac_ab_0, ba_bc_0, ac_at_0) = (angle(c - a, b - a), angle(a - b, c - b), angle(c - a, t - a));
    let ac_ab_1 = ((lcb * lcb - lab * lab - lat * lat) / (-2.0 * lab * lat)).clamp(-1.0, 1.0).acos();
    let ba_bc_1 = ((lat * lat - lab * lab - lcb * lcb) / (-2.0 * lab * lcb)).clamp(-1.0, 1.0).acos();
    let mut axis0 = (c - a).cross(b - a);
    if axis0.length_squared() < 1e-8 { axis0 = (c - a).cross(hint); }
    let axis0 = axis0.normalize_or(Vec3::X);
    let axis1 = (c - a).cross(t - a).normalize_or_zero();
    let r0 = Quat::from_axis_angle(a_gr.inverse() * axis0, ac_ab_1 - ac_ab_0);
    let r1 = Quat::from_axis_angle(b_gr.inverse() * axis0, ba_bc_1 - ba_bc_0);
    let r2 = if axis1 == Vec3::ZERO { Quat::IDENTITY } else { Quat::from_axis_angle(a_gr.inverse() * axis1, ac_at_0) };
    // No mundo: primeiro dobra (r0 e r1, a direcao de `a` para `c` nao muda), depois vira para o alvo (r2).
    (r2 * r0, r1)
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)] // sistema do Bevy
pub(crate) fn solve(mut q: Query<(Entity, &mut Ik)>, mut tf: Query<&mut Transform>, up: Query<&ChildOf>, kids: Query<&Children>, names: Query<(&Name, Has<Obj>)>,
    index: Res<Index>, space: SpatialQuery, sensors: Query<(), With<Sensor>>, mut cost: ResMut<Cost>) {
    if q.is_empty() { return; }
    let start = bevy::platform::time::Instant::now();
    for (e, mut ik) in &mut q {
        let ik = &mut *ik;
        // Desfaz o que o IK escreveu e a animacao nao trocou (osso parado, peso que caiu para 0).
        for (b, wrote, before) in ik.wrote.drain(..) { if let Ok(mut t) = tf.get_mut(b) && *t == wrote { *t = before; } }
        let mut wrote: Vec<(Entity, Transform, Transform)> = vec![];
        // Ossos (uma vez; de novo se o modelo foi trocado).
        for k in &mut ik.chains {
            if k.bones.is_some_and(|b| b.iter().any(|x| tf.get(*x).is_err())) { k.bones = None; }
            if k.bones.is_none() && let Some(c) = find_bone(e, &k.key, &kids, &names) && let Ok(b) = up.get(c) && let Ok(a) = up.get(b.parent()) {
                k.bones = Some([a.parent(), b.parent(), c]);
            }
        }
        let root = world_of(e, &tf, &up);
        let fwd = root.rotation * Vec3::NEG_Z;
        let inside = |x: Entity| { let mut x = x; loop { if x == e { return true; } match up.get(x) { Ok(p) => x = p.parent(), Err(_) => return false } } };
        // Chao embaixo de cada pe: onde a ponta precisa ficar, e o quanto o quadril desce.
        let mut ground: Vec<Option<(Vec3, Vec3)>> = vec![None; ik.chains.len()];
        let mut drop = 0.0f32;
        let mut hips = None;
        for (i, k) in ik.chains.iter().enumerate() {
            let (Some([a, b, c]), None) = (k.bones, &k.def.target) else { continue };
            if k.def.weight <= 0.0 { continue; }
            let (pa, pc) = (world_of(a, &tf, &up).translation, world_of(c, &tf, &up).translation);
            let reach = (world_of(b, &tf, &up).translation - pa).length() + (pc - world_of(b, &tf, &up).translation).length();
            let Ok(d) = Dir3::new(Vec3::NEG_Y) else { continue };
            let from = pc + Vec3::Y * reach;
            let Some(h) = space.cast_ray_predicate(from, d, reach * 2.0, true, &SpatialQueryFilter::default(), &|x| !sensors.contains(x) && !inside(x)) else { continue };
            let floor = from.y - h.distance;
            let want = Vec3::new(pc.x, floor + (pc.y - root.translation.y), pc.z) + Vec3::from(k.def.offset).y * Vec3::Y;
            ground[i] = Some((want, h.normal));
            drop = drop.min((want.y - pc.y) * k.def.weight).max(-0.5 * reach);
            if hips.is_none() { hips = up.get(a).ok().map(|p| p.parent()); }
        }
        if drop < -1e-4 && let Some(h) = hips {
            let parent = up.get(h).map(|p| world_of(p.parent(), &tf, &up)).unwrap_or_default();
            if let Ok(mut t) = tf.get_mut(h) {
                let before = *t;
                t.translation += parent.rotation.inverse() * (Vec3::Y * drop) / parent.scale;
                wrote.push((h, *t, before));
            }
        }
        for (i, k) in ik.chains.iter().enumerate() {
            let Some([a, b, c]) = k.bones else { continue };
            let w = k.def.weight.clamp(0.0, 1.0);
            if w <= 0.0 { continue; }
            let (target, normal) = match &k.def.target {
                Some(id) => {
                    let Some(t) = index.0.get(id) else { continue };
                    (world_of(*t, &tf, &up).transform_point(k.def.offset.into()), None)
                }
                None => match ground[i] { Some((p, n)) => (p, Some(n)), None => continue },
            };
            let pa = up.get(a).map(|p| world_of(p.parent(), &tf, &up)).unwrap_or_default();
            let (Ok(ta), Ok(tb), Ok(tc)) = (tf.get(a).copied(), tf.get(b).copied(), tf.get(c).copied()) else { continue };
            let ga = pa.mul_transform(ta);
            let gb = ga.mul_transform(tb);
            let gc = gb.mul_transform(tc);
            let (da, db) = two_bone(ga.translation, gb.translation, gc.translation, target, ga.rotation, gb.rotation, fwd);
            let na = ta.rotation.slerp(ta.rotation * da, w);
            let nb = tb.rotation.slerp(tb.rotation * db, w);
            if w >= 1.0 && (target - ga.translation).length() < (gb.translation - ga.translation).length() + (gc.translation - gb.translation).length() - 1e-3 {
                let tip = pa.mul_transform(Transform { rotation: na, ..ta }).mul_transform(Transform { rotation: nb, ..tb }).transform_point(tc.translation);
                cost.worst = cost.worst.max((tip - target).length());
            }
            if let Ok(mut t) = tf.get_mut(a) { let before = *t; t.rotation = na; wrote.push((a, *t, before)); }
            if let Ok(mut t) = tf.get_mut(b) { let before = *t; t.rotation = nb; wrote.push((b, *t, before)); }
            // Pe no chao: inclina com a rampa (ate 45 graus), mantendo o giro que a animacao deu no mundo.
            if let Some(n) = normal {
                let tilt = Quat::from_rotation_arc(Vec3::Y, n.normalize_or(Vec3::Y));
                let (axis, ang) = tilt.to_axis_angle();
                let tilt = Quat::from_axis_angle(axis, ang.min(std::f32::consts::FRAC_PI_4) * w);
                let gb_new = pa.rotation * na * nb;
                if let Ok(mut t) = tf.get_mut(c) { let before = *t; t.rotation = gb_new.inverse() * tilt * gc.rotation; wrote.push((c, *t, before)); }
            }
        }
        ik.wrote = wrote;
    }
    cost.total += start.elapsed();
    cost.frames += 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Braco de 2 ossos de 1 m apontando para +X, dobrado um pouco: a ponta tem de chegar no alvo.
    fn reach(target: Vec3) -> f32 {
        let (ra, rb) = (Quat::from_rotation_z(0.1), Quat::from_rotation_z(-0.2));
        let a = Vec3::ZERO;
        let b = a + ra * Vec3::X;
        let c = b + ra * rb * Vec3::X;
        let (da, db) = two_bone(a, b, c, target, ra, ra * rb, Vec3::Y);
        let (na, nb) = (ra * da, rb * db);
        let c2 = a + na * Vec3::X + na * nb * Vec3::X;
        (c2 - target).length()
    }

    #[test]
    fn a_ponta_chega_no_alvo_que_o_braco_alcanca() {
        for t in [Vec3::new(1.2, 0.5, 0.0), Vec3::new(0.3, 1.0, 0.4), Vec3::new(-0.5, -0.8, 0.6), Vec3::new(1.0, 0.0, -1.0)] {
            assert!(reach(t) < 1e-3, "{t}: ficou a {} m", reach(t));
        }
    }

    #[test]
    fn alvo_longe_demais_estica_o_braco_na_direcao_dele() {
        let t = Vec3::new(0.0, 5.0, 0.0);
        // Esticado, a ponta fica a 2 m da base, na direcao do alvo.
        assert!(reach(t) < 3.0 + 1e-2, "{}", reach(t));
    }
}
