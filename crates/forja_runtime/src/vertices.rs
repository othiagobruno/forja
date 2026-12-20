//! Smaller vertices: what the video card keeps of each model, in half the bytes and with the same look.
//!
//! A vertex of a model had 32 bytes (point 12, normal 12, UV 8), 48 with the tangent of a bump image and 72 with bones.
//! Here the normal and the tangent become two short numbers each (4 bytes), and the point and the UVs are measured from
//! the box of the mesh in 16 bits (8 and 4 bytes): 16, 20 and 36 bytes. The shaders of Bevy read both kinds.
//!
//! 16 bits are enough when the mesh is small. In one with a whole neighborhood, the points would move some millimeters
//! and open cracks between two meshes that touch; a UV that repeats an image a hundred times would slide over it. Those
//! keep the point and the UVs as they came, and only the normal and the tangent get smaller.
//!
//! In common memory nothing changes: colliders, decals and the editor read the points as the file has them.
use bevy::{mesh::{AttributeQuantization, VertexAttributeValues}, prelude::*, render::{mesh::allocator::MeshAllocatorSettings, slab_allocator::SlabAllocatorSettings}, tasks::ComputeTaskPool};

/// Half the size, in meters, of the biggest mesh with short points: at most a quarter of a millimeter off.
const REACH: f32 = 16.0;
/// How many times short UVs may repeat the image: at most an eighth of a pixel off, in one of 2048.
const SPREAD: f32 = 8.0;
/// With more vertices than this in the same frame, every processor helps.
const MANY: usize = 10_000;

/// Bevy keeps the meshes of the same kind together in one buffer, and when it is full makes another, 1.5 times bigger,
/// and copies everything: a third of it can be empty, and while it copies both exist. Many buffers of 32 MB leave less
/// empty than one of 128, and the small games start with a quarter of the megabyte of each kind.
pub(crate) fn buffers() -> MeshAllocatorSettings {
    MeshAllocatorSettings { slab_allocator_settings: SlabAllocatorSettings { min_slab_size: 256 << 10, max_slab_size: 32 << 20, ..default() }, ..default() }
}

/// Does something to each one. With many vertices in the same frame, every processor helps.
pub(crate) fn each<T: Send>(list: &mut [T], vertices: impl Fn(&T) -> usize, f: impl Fn(&mut T) + Sync) {
    match ComputeTaskPool::try_get().filter(|_| list.len() > 1 && list.iter().map(vertices).sum::<usize>() > MANY) {
        Some(pool) => { pool.scope(|s| for x in list { let f = &f; s.spawn(async move { f(x) }); }); }
        None => list.iter_mut().for_each(f),
    }
}

/// Makes the vertices of a mesh smaller. It still has all its data. `size`: how many times bigger it is in the world than
/// in its file.
pub(crate) fn shrink(m: &mut Mesh, size: f32) {
    if m.count_vertices() == 0 { return; }
    // Each one says no by itself when the mesh does not have that part, or has it in another format.
    let _ = m.compress_normals();
    let _ = m.compress_tangents();
    m.compress_indices();
    if fits(m, size) {
        let _ = m.compress_positions();
        let _ = m.compress_uv0();
        let _ = m.compress_uv1();
    }
    let _ = m.quantize_joint_weights(AttributeQuantization::Unorm16);
    let Some(VertexAttributeValues::Float32x4(c)) = m.attribute(Mesh::ATTRIBUTE_COLOR) else { return };
    if c.iter().flatten().all(|v| (0.0..=1.0).contains(v)) { let _ = m.quantize_colors(AttributeQuantization::Unorm16); }
}

/// The point and the UVs lose nothing that shows.
fn fits(m: &Mesh, size: f32) -> bool {
    let Some(VertexAttributeValues::Float32x3(p)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else { return false };
    let near = spread(p).is_some_and(|s| s.iter().all(|s| *s * size <= REACH * 2.0));
    near && [Mesh::ATTRIBUTE_UV_0, Mesh::ATTRIBUTE_UV_1].into_iter().all(|a| match m.attribute(a) {
        Some(VertexAttributeValues::Float32x2(uv)) => spread(uv).is_some_and(|s| s.iter().all(|s| *s <= SPREAD)),
        _ => true,
    })
}
/// The size of the box around the values. None: there is one that is not a number.
fn spread<const N: usize>(v: &[[f32; N]]) -> Option<[f32; N]> {
    v.iter().flatten().all(|x| x.is_finite()).then(|| std::array::from_fn(|i| {
        let (lo, hi) = v.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), x| (lo.min(x[i]), hi.max(x[i])));
        hi - lo
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{asset::RenderAssetUsages, mesh::{Indices, PrimitiveTopology, octahedral_decode_signed, octahedral_decode_tangent}};

    /// A ball of points with everything that a model can have.
    fn model(size: f32, tiles: f32) -> Mesh {
        let at = |i: usize| { let (a, b) = (i as f32 * 2.399, 1.0 - (i as f32 + 0.5) / 250.0); let r = (1.0 - b * b).max(0.0).sqrt(); Vec3::new(a.cos() * r, b, a.sin() * r) };
        let n: Vec<Vec3> = (0..500).map(at).collect();
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, n.iter().map(|n| (*n * size + Vec3::new(3.0, -1.0, 0.5)).to_array()).collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n.iter().map(|n| n.to_array()).collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, n.iter().enumerate().map(|(i, n)| n.any_orthonormal_vector().extend(if i % 2 == 0 { 1.0 } else { -1.0 }).to_array()).collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, n.iter().map(|n| (n.xy() * 0.5 * tiles).to_array()).collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, n.iter().map(|n| (*n * 0.5 + 0.5).extend(1.0).to_array()).collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, VertexAttributeValues::Uint16x4(vec![[0, 1, 2, 3]; 500]))
            .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, vec![[0.5f32, 0.3, 0.15, 0.05]; 500])
            .with_inserted_indices(Indices::U32((0..498).flat_map(|i| [i, i + 1, i + 2]).collect()))
    }
    /// The same numbers that the shader of Bevy reads (`decompress_vertex`).
    fn point(m: &Mesh, i: usize) -> Vec3 {
        let b = m.final_aabb.unwrap();
        match m.attribute(Mesh::ATTRIBUTE_POSITION).unwrap() {
            VertexAttributeValues::Snorm16x4(p) => Vec3::from(b.min + b.max) * 0.5 + Vec3::from(b.max - b.min) * 0.5 * Vec3::from_array([0, 1, 2].map(|k| p[i][k] as f32 / 32767.0)),
            x => panic!("{x:?}"),
        }
    }
    fn short(v: &VertexAttributeValues, i: usize) -> Vec2 { let VertexAttributeValues::Snorm16x2(v) = v else { panic!("not short") }; Vec2::new(v[i][0] as f32, v[i][1] as f32) / 32767.0 }

    #[test]
    fn a_small_model_weighs_half_and_looks_the_same() {
        let whole = model(1.5, 2.0);
        let mut m = whole.clone();
        shrink(&mut m, 1.0);
        let size = |m: &Mesh| m.attributes().map(|(a, _)| a.format.size()).sum::<u64>();
        assert_eq!((size(&whole), size(&m)), (12 + 12 + 16 + 8 + 16 + 8 + 16, 8 + 4 + 4 + 4 + 8 + 8 + 8));
        let (Some(VertexAttributeValues::Float32x3(p)), Some(VertexAttributeValues::Float32x3(n)), Some(VertexAttributeValues::Float32x4(t)), Some(VertexAttributeValues::Float32x2(uv))) =
            (whole.attribute(Mesh::ATTRIBUTE_POSITION), whole.attribute(Mesh::ATTRIBUTE_NORMAL), whole.attribute(Mesh::ATTRIBUTE_TANGENT), whole.attribute(Mesh::ATTRIBUTE_UV_0)) else { panic!() };
        let VertexAttributeValues::Unorm16x2(short_uv) = m.attribute(Mesh::ATTRIBUTE_UV_0).unwrap() else { panic!("long UVs") };
        let range = m.final_uv_ranges[0].unwrap();
        for i in 0..p.len() {
            assert!(point(&m, i).distance(Vec3::from(p[i])) < 1e-4, "point {i}");
            assert!(octahedral_decode_signed(short(m.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap(), i)).angle_between(Vec3::from(n[i])).to_degrees() < 0.06, "normal {i}");
            let (d, side) = octahedral_decode_tangent(short(m.attribute(Mesh::ATTRIBUTE_TANGENT).unwrap(), i));
            assert!(d.angle_between(Vec4::from(t[i]).truncate()).to_degrees() < 0.06 && side == t[i][3], "tangent {i}");
            let back = range.min + (range.max - range.min) * Vec2::new(short_uv[i][0] as f32, short_uv[i][1] as f32) / 65535.0;
            assert!(back.distance(Vec2::from(uv[i])) < 1.0 / 16384.0, "uv {i}");
        }
    }

    #[test]
    fn big_meshes_and_repeated_images_keep_their_exact_place() {
        // Too big, small but in a node that makes it big, an image that repeats a lot.
        for (half, tiles, size) in [(40.0, 1.0, 1.0), (1.0, 1.0, 50.0), (1.0, 30.0, 1.0)] {
            let whole = model(half, tiles);
            let mut m = whole.clone();
            shrink(&mut m, size);
            assert_eq!(m.attribute(Mesh::ATTRIBUTE_POSITION), whole.attribute(Mesh::ATTRIBUTE_POSITION));
            assert_eq!(m.attribute(Mesh::ATTRIBUTE_UV_0), whole.attribute(Mesh::ATTRIBUTE_UV_0));
            assert!(matches!(m.attribute(Mesh::ATTRIBUTE_NORMAL), Some(VertexAttributeValues::Snorm16x2(_))), "the normal does not depend on the size");
        }
        // A file in centimeters.
        let mut m = model(150.0, 1.0);
        shrink(&mut m, 0.01);
        assert!(matches!(m.attribute(Mesh::ATTRIBUTE_POSITION), Some(VertexAttributeValues::Snorm16x4(_))));
        // Colors brighter than white stay.
        let mut m = model(1.0, 1.0).with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[4.0f32, 1.0, 1.0, 1.0]; 500]);
        shrink(&mut m, 1.0);
        assert!(matches!(m.attribute(Mesh::ATTRIBUTE_COLOR), Some(VertexAttributeValues::Float32x4(_))));
    }

    #[test]
    fn odd_meshes_do_not_stop_the_game() {
        let empty = || Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        let mut odd = [empty(), empty().with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, Vec::<[f32; 3]>::new()), empty().with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[f32::NAN, 0.0, 1.0]; 3]),
            empty().with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[2.0f32, 2.0, 2.0]; 3]).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32; 3]; 3])];
        each(&mut odd, Mesh::count_vertices, |m| shrink(m, 1.0));
        assert!(matches!(odd[2].attribute(Mesh::ATTRIBUTE_POSITION), Some(VertexAttributeValues::Float32x3(_))), "not a number: left alone");
        assert_eq!(point(&odd[3], 0), Vec3::splat(2.0), "a mesh without size stays in its place");
    }
}
