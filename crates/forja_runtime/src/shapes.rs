//! The shapes of the engine (`mesh.shape`), with the picture of `mesh.texture` standing on every side: who looks at a side from
//! outside sees the top of the picture up, and never as in a mirror. Around something round, the middle of the picture is at the
//! front (+z) and its ends meet at the back.
//!
//! The points are Bevy's. It counts a picture from the bottom, so the front of a box showed it upside down, the left and the right
//! side lying down, and a ball had its poles to the front and to the back.
use crate::*;
use bevy::mesh::{Mesh, VertexAttributeValues};
use crate::core::{Shape, V3};
use std::f32::consts::{PI, TAU};

/// `pieces`: how many on each side of a plane (`mesh.divisions`); the other shapes have their own. `tile`: meters for each repeat
/// of the picture (`mesh.texture_tile`), the same on all sides; 0 = one picture on each side.
pub fn build(shape: Shape, [x, y, z]: V3, pieces: u32, tile: f32) -> Mesh {
    let r = x.min(z) / 2.0;
    // How many pictures go in this many meters, and around something round, where the last one has to meet the first.
    let fit = |meters: f32| if tile > 0.0 { meters / tile } else { 1.0 };
    let around = |r: f32| if tile > 0.0 { fit(TAU * r).round().max(1.0) } else { 1.0 };
    // A flat side. `at`: to the right and down from its middle, in meters. `first`: the corner where the first picture starts.
    let flat = |at: Vec2, half: Vec2, first: Vec2| if tile > 0.0 { (at - first) / tile } else { at / half.max(Vec2::splat(1e-6)) * 0.5 + 0.5 };
    // A wall starts at the floor. What looks up or down starts at its top left corner.
    let wall = |right: f32, p: Vec3, wide: f32| { let half = Vec2::new(wide, y) / 2.0; flat(Vec2::new(right, -p.y), half, half * Vec2::new(-1.0, 1.0)) };
    let floor = |p: Vec3, n: Vec3, wide: f32, deep: f32| { let half = Vec2::new(wide, deep) / 2.0; flat(Vec2::new(p.x, p.z * n.y.signum()), half, -half) };
    match shape {
        Shape::Box => lay(Cuboid::new(x, y, z).into(), |p, n, _| {
            if n.y.abs() > 0.5 { return floor(p, n, x, z); }
            let right = Vec3::Y.cross(n);
            wall(p.dot(right), p, Vec3::new(x, y, z).dot(right.abs()))
        }),
        Shape::Plane => lay(Plane3d::default().mesh().size(x, z).subdivisions(pieces - 1).into(), |p, n, _| floor(p, n, x, z)),
        Shape::Sphere => lay(turned(Sphere::new(x / 2.0).mesh().uv(32, 18), |[a, b, c]| [-b, c, -a]), |_, _, uv| uv * Vec2::new(around(x / 2.0), fit(PI * x / 2.0))),
        Shape::Cylinder => lay(turned(Cylinder::new(r, y).mesh().resolution(28).into(), back), |p, n, uv| {
            if n.y.abs() > 0.5 { floor(p, n, r * 2.0, r * 2.0) } else { Vec2::new((1.0 - uv.x) * around(r), wall(0.0, p, 1.0).y) }
        }),
        Shape::Capsule => lay(turned(Capsule3d::new(r, (y - 2.0 * r).max(0.01)).mesh().longitudes(24).latitudes(12).into(), back), |_, _, uv| (1.0 - uv) * Vec2::new(around(r), fit(y.max(r * 2.0)))),
        Shape::Torus => {
            let (tube, ring) = (y / 2.0, (x - y).max(0.01) / 2.0);
            lay(turned(bevy::prelude::Torus { minor_radius: tube, major_radius: ring }.mesh().into(), back), |_, _, uv| (1.0 - uv) * Vec2::new(around(ring), around(tube)))
        }
        // Like a roof seen from above, with the middle of a picture at the tip.
        Shape::Cone => lay(Cone { radius: r, height: y }.mesh().resolution(28).into(), |p, n, _| {
            if n.y < -0.5 { floor(p, n, r * 2.0, r * 2.0) } else { Vec2::new(p.x, p.z) / (r * 2.0).max(1e-6) * fit(2.0 * r.hypot(y)) + 0.5 }
        }),
    }
}

/// A quarter of a turn: what was on the right goes to the back.
fn back([x, y, z]: [f32; 3]) -> [f32; 3] { [z, y, -x] }
fn turned(mut m: Mesh, turn: fn([f32; 3]) -> [f32; 3]) -> Mesh {
    for a in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
        if let Some(VertexAttributeValues::Float32x3(list)) = m.attribute_mut(a) { for v in list { *v = turn(*v); } }
    }
    m
}
/// Lays the picture again: `f` gets the point, where it looks and what it had.
fn lay(mut m: Mesh, f: impl Fn(Vec3, Vec3, Vec2) -> Vec2) -> Mesh {
    let new: Vec<[f32; 2]> = match (m.attribute(Mesh::ATTRIBUTE_POSITION), m.attribute(Mesh::ATTRIBUTE_NORMAL), m.attribute(Mesh::ATTRIBUTE_UV_0)) {
        (Some(VertexAttributeValues::Float32x3(p)), Some(VertexAttributeValues::Float32x3(n)), Some(VertexAttributeValues::Float32x2(uv))) =>
            p.iter().zip(n).zip(uv).map(|((p, n), uv)| f((*p).into(), (*n).into(), (*uv).into()).to_array()).collect(),
        _ => return m,
    };
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, new);
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Shape; 7] = [Shape::Box, Shape::Sphere, Shape::Capsule, Shape::Cylinder, Shape::Cone, Shape::Plane, Shape::Torus];

    /// Each triangle of a shape: its middle, where it looks, and how many meters and to where the picture goes to its right and down.
    fn sides(m: &Mesh) -> Vec<(Vec3, Vec3, Vec3, Vec3)> {
        let (Some(VertexAttributeValues::Float32x3(p)), Some(VertexAttributeValues::Float32x2(uv))) = (m.attribute(Mesh::ATTRIBUTE_POSITION), m.attribute(Mesh::ATTRIBUTE_UV_0)) else { panic!() };
        let i: Vec<usize> = m.indices().unwrap().iter().collect();
        i.as_chunks::<3>().0.iter().filter_map(|t| {
            let ([a, b, c], [ua, ub, uc]) = (t.map(|i| Vec3::from(p[i])), t.map(|i| Vec2::from(uv[i])));
            let (b, c, ub, uc) = (b - a, c - a, ub - ua, uc - ua);
            let (n, area) = (b.cross(c), ub.perp_dot(uc));
            // The tip of a ball is a triangle with no size.
            (n.length() > 1e-6).then(|| (a + (b + c) / 3.0, n.normalize(), (b * uc.y - c * ub.y) / area, (c * ub.x - b * uc.x) / area))
        }).collect()
    }

    #[test]
    fn the_picture_stands_on_every_side() {
        for shape in ALL { for tile in [0.0, 0.7] {
            let list = sides(&build(shape, [2.0, 1.4, 2.0], 3, tile));
            assert!(list.len() >= 12, "{shape:?}");
            for (at, n, right, down) in list {
                let what = format!("{shape:?}, tile {tile}, the side that looks to {n} at {at}: {right} {down}");
                assert!(right.is_finite() && down.is_finite(), "{what}");
                assert!(right.cross(down).dot(n) < 0.0, "as in a mirror: {what}");
                // The hole of a ring has the picture of its outside, seen from behind.
                if n.y.abs() > 0.7 || shape == Shape::Cone || shape == Shape::Torus && n.dot(Vec3::new(at.x, 0.0, at.z)) < 0.0 { continue; }
                assert!(right.normalize().dot(Vec3::Y.cross(n).normalize()) > 0.7 && down.normalize().y < -0.6, "not standing: {what}");
            }
        } }
    }

    /// A long wall, a thin post and a floor with the same bricks: they have the same size everywhere, and no side is stretched.
    #[test]
    fn a_repeat_has_the_same_size_on_every_side() {
        for size in [[32.0, 6.0, 0.3], [0.3, 6.0, 32.0], [0.16, 2.7, 0.16], [10.0, 0.2, 20.0]] {
            for (_, n, right, down) in sides(&build(Shape::Box, size, 1, 2.0)) {
                assert!((right.length() - 2.0).abs() < 1e-3 && (down.length() - 2.0).abs() < 1e-3, "{size:?}, the side that looks to {n}: {right} {down}");
            }
        }
        // Around something round there is a whole number of them, near the size that was asked for.
        for (shape, most) in [(Shape::Cylinder, 0.12), (Shape::Sphere, 0.12)] {
            for (_, n, right, down) in sides(&build(shape, [2.0, 3.0, 2.0], 1, 0.5)).into_iter().filter(|s| s.1.y.abs() < 0.1) {
                assert!((right.length() - 0.5).abs() < most * 0.5 && (down.length() - 0.5).abs() < most * 0.5, "{shape:?} {n}: {right} {down}");
            }
        }
    }

    /// The first row of a wall is whole at the floor, and a floor starts at its corner, as a plane does.
    #[test]
    fn where_the_first_picture_is() {
        let corners = |m: &Mesh, look: Vec3| {
            let (Some(VertexAttributeValues::Float32x3(p)), Some(VertexAttributeValues::Float32x3(n)), Some(VertexAttributeValues::Float32x2(uv))) =
                (m.attribute(Mesh::ATTRIBUTE_POSITION), m.attribute(Mesh::ATTRIBUTE_NORMAL), m.attribute(Mesh::ATTRIBUTE_UV_0)) else { panic!() };
            let mut v: Vec<([f32; 3], [f32; 2])> = p.iter().zip(n).zip(uv).filter(|((_, n), _)| Vec3::from(**n) == look).map(|((p, _), uv)| (*p, *uv)).collect();
            v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            v
        };
        let wall = build(Shape::Box, [4.0, 3.0, 1.0], 1, 2.0);
        assert_eq!(corners(&wall, Vec3::Z), [([-2.0, -1.5, 0.5], [0.0, 0.0]), ([-2.0, 1.5, 0.5], [0.0, -1.5]), ([2.0, -1.5, 0.5], [2.0, 0.0]), ([2.0, 1.5, 0.5], [2.0, -1.5])]);
        let top = |m: &Mesh| corners(m, Vec3::Y).into_iter().map(|c| c.1).collect::<Vec<_>>();
        assert_eq!(top(&wall), [[0.0, 0.0], [0.0, 0.5], [2.0, 0.0], [2.0, 0.5]]);
        assert_eq!(top(&wall), top(&build(Shape::Plane, [4.0, 1.0, 1.0], 1, 2.0)));
        // Without repeats, one whole picture on each side.
        let one = build(Shape::Box, [4.0, 3.0, 1.0], 1, 0.0);
        for look in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z] {
            let mut uv: Vec<[f32; 2]> = corners(&one, look).into_iter().map(|c| c.1).collect();
            uv.sort_by(|a, b| a.partial_cmp(b).unwrap());
            assert_eq!(uv, [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]], "{look}");
        }
    }
}
