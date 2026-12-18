//! Objetos entre a camera e o alvo ficam transparentes (`see_through` no camera_rig e na virtual_camera).
//!
//! A camera de cinema (rig.rs) lista quem esta no caminho a cada quadro; aqui cada um ganha uma copia do proprio
//! material, que desbota ate o alfa pedido pela camera (`see_through_alpha`) e volta. Quando volta ao normal, o material original e devolvido e a copia sai.
//! Sem ninguem no caminho e sem nada desbotando, este sistema nem roda.
use crate::*;

/// Segundos para desbotar ou voltar.
const SECS: f32 = 0.2;

#[derive(Resource, Default)]
pub struct SeeThrough {
    /// Objetos no caminho neste quadro e o alfa pedido (o rig preenche).
    pub want: Vec<(Entity, f32)>,
    fading: Vec<Faded>,
}
impl SeeThrough {
    /// Tem algo para desbotar ou voltar.
    pub fn busy(&self) -> bool { !self.want.is_empty() || !self.fading.is_empty() }
    /// Objetos transparentes (ou ficando) agora.
    pub fn shown(&self) -> usize { self.fading.iter().filter(|f| f.on).count() }
}

/// Um objeto desbotado: alfa atual e, por malha, o material original, a copia e o alfa original.
struct Faded { obj: Entity, alpha: f32, goal: f32, on: bool, parts: Vec<(Entity, Handle<StandardMaterial>, Handle<StandardMaterial>, f32)> }

/// Malhas do objeto e dos filhos dele com material padrao (os de shader proprio ficam como estao).
fn meshes(world: &World, root: Entity, out: &mut Vec<(Entity, Handle<StandardMaterial>)>) {
    let mut stack = vec![root];
    while let Some(e) = stack.pop() {
        if let Some(m) = world.get::<MeshMaterial3d<StandardMaterial>>(e) { out.push((e, m.0.clone())); }
        if let Some(c) = world.get::<Children>(e) { stack.extend(c.iter()); }
    }
}

pub fn fade(world: &mut World) {
    let t0 = std::time::Instant::now();
    let dt = world.resource::<Time<Real>>().delta_secs();
    let mut st = std::mem::take(&mut *world.resource_mut::<SeeThrough>());
    let want = std::mem::take(&mut st.want);
    for f in &mut st.fading { if let Some((_, a)) = want.iter().find(|w| w.0 == f.obj) { (f.on, f.goal) = (true, *a); } else { f.on = false; } }
    for (e, goal) in want {
        if st.fading.iter().any(|f| f.obj == e) || world.get_entity(e).is_err() { continue; }
        let mut list = vec![];
        meshes(world, e, &mut list);
        let mut parts = vec![];
        for (m, orig) in list {
            let mut mats = world.resource_mut::<Assets<StandardMaterial>>();
            let Some(base) = mats.get(&orig).cloned() else { continue };
            let a = base.base_color.alpha();
            let copy = mats.add(base);
            world.entity_mut(m).insert(MeshMaterial3d(copy.clone()));
            parts.push((m, orig, copy, a));
        }
        st.fading.push(Faded { obj: e, alpha: 1.0, goal, on: true, parts });
    }
    st.fading.retain_mut(|f| {
        // Desbota e volta em SECS segundos, qualquer que seja o alfa pedido.
        let step = dt * (1.0 - f.goal).max(0.05) / SECS;
        let goal = if f.on { f.goal } else { 1.0 };
        f.alpha = if f.alpha < goal { (f.alpha + step).min(goal) } else { (f.alpha - step).max(goal) };
        let done = !f.on && f.alpha >= 1.0;
        for (m, orig, copy, a) in &f.parts {
            if done {
                // Devolve o original so se ninguem trocou o material no meio (set_material, tween).
                if let Ok(mut w) = world.get_entity_mut(*m) && w.get::<MeshMaterial3d<StandardMaterial>>().is_some_and(|x| x.0 == *copy) { w.insert(MeshMaterial3d(orig.clone())); }
                world.resource_mut::<Assets<StandardMaterial>>().remove(copy);
                continue;
            }
            let mut mats = world.resource_mut::<Assets<StandardMaterial>>();
            if let Some(mut mat) = mats.get_mut(copy) {
                let want = a * f.alpha;
                if (mat.base_color.alpha() - want).abs() > 1e-4 {
                    mat.base_color.set_alpha(want);
                    if want < 1.0 { mat.alpha_mode = AlphaMode::Blend; }
                }
            }
        }
        !done
    });
    world.resource_mut::<SeeThrough>().fading = st.fading;
    // Entra no custo da camera do relatorio do `forja run`.
    world.resource_mut::<crate::rig::Cost>().total += t0.elapsed();
}
