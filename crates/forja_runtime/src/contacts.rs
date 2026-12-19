//! Bodies resting on dense ground (terrain relief, a model with `fit: exact`).
//!
//! Each triangle under a body gives Avian one contact manifold. Above 4 manifolds in a pair, Avian skips warm
//! starting (it doesn't carry the impulses of the last step), so friction never builds up: a box on a ramp slides
//! down, a dropped box tumbles to the bottom, a body at rest trembles. Here, for those shapes only, manifolds with
//! nearly the same normal become one (at most 4 points each), and the pair keeps at most 4: warm starting works and
//! the body rests like on a single flat collider.
use crate::*;
use avian3d::{collision::contact_types::PackedFeatureId, prelude::{ActiveCollisionHooks, Collider, ContactManifold}};

pub fn plugin(app: &mut App) { app.add_observer(mark); }

/// Relief and exact model colliders ask for the merge (hook `MODIFY_CONTACTS`, script::Quiet). Marked when the
/// collider goes in, before Avian puts it in its tree (the tree reads the hooks once).
fn mark(t: On<Insert<Collider>>, q: Query<(&Collider, Option<&ActiveCollisionHooks>)>, mut cmd: Commands) {
    let Ok((c, hooks)) = q.get(t.entity) else { return };
    let s = c.shape_scaled();
    if s.as_heightfield().is_none() && s.as_trimesh().is_none() { return; }
    let h = hooks.copied().unwrap_or(ActiveCollisionHooks::empty());
    if !h.contains(ActiveCollisionHooks::MODIFY_CONTACTS) { cmd.entity(t.entity).try_insert(h | ActiveCollisionHooks::MODIFY_CONTACTS); }
}

/// Joins manifolds with nearly the same normal (within about 11°), then the closest ones until there are 4.
pub fn merge(m: &mut Vec<ContactManifold>) {
    if m.len() <= 1 { return; }
    let mut out: Vec<(Vec3, ContactManifold)> = vec![];
    for x in m.drain(..) {
        let w = x.points.len() as f32;
        match out.iter_mut().find(|o| o.1.normal.dot(x.normal) > 0.98) {
            Some(o) => { o.0 += x.normal * w; o.1.points.extend(x.points); }
            None => out.push((x.normal * w, x)),
        }
    }
    while out.len() > 4 {
        let mut pair = (0, 1, f32::MIN);
        for i in 0..out.len() { for j in i + 1..out.len() { let d = out[i].1.normal.dot(out[j].1.normal); if d > pair.2 { pair = (i, j, d); } } }
        let b = out.swap_remove(pair.1);
        let a = &mut out[pair.0];
        a.0 += b.0;
        a.1.points.extend(b.1.points);
    }
    for (sum, mut x) in out {
        x.normal = sum.try_normalize().unwrap_or(x.normal);
        // Feature ids repeat from triangle to triangle (each has its own vertex 0, 1 and 2): unknown ids make Avian
        // match last step's impulses by position instead, so a point never gets another triangle's push.
        for p in &mut x.points { (p.feature_id1, p.feature_id2) = (PackedFeatureId::UNKNOWN, PackedFeatureId::UNKNOWN); }
        if x.points.len() > 4 { x.prune_points(); }
        m.push(x);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use avian3d::prelude::ContactPoint;

    fn manifold(n: Vec3, x: f32) -> ContactManifold {
        ContactManifold::new([ContactPoint::new(Vec3::new(x, 0.0, 0.0), Vec3::new(x, 0.5, 0.0), Vec3::new(x, 0.0, 0.0), 0.01)], n.normalize())
    }

    #[test]
    fn many_triangles_under_a_box_become_one_manifold() {
        let mut m: Vec<_> = (0..12).map(|i| manifold(Vec3::new(0.01 * (i % 3) as f32, 1.0, 0.0), i as f32 * 0.1)).collect();
        merge(&mut m);
        assert_eq!(m.len(), 1);
        assert!(m[0].points.len() <= 4);
        assert!(m[0].normal.is_normalized());
    }

    #[test]
    fn rough_ground_keeps_at_most_four() {
        let mut m: Vec<_> = (0..9).map(|i| manifold(Vec3::new((i as f32 * 0.7).sin(), 1.0, (i as f32 * 0.7).cos()), i as f32)).collect();
        merge(&mut m);
        assert!(m.len() <= 4 && !m.is_empty());
        let total: usize = m.iter().map(|x| x.points.len()).sum();
        assert!(total >= 4);
    }

    #[test]
    fn different_slopes_stay_apart() {
        let mut m: Vec<_> = (0..3).map(|i| manifold(Vec3::new(i as f32, 1.0, 0.0), 0.0)).collect();
        let before = m.iter().map(|x| x.normal).collect::<Vec<_>>();
        merge(&mut m);
        assert_eq!(m.len(), 3);
        for (a, b) in m.iter().zip(before) { assert!(a.normal.distance(b) < 1e-5); }
    }
}
