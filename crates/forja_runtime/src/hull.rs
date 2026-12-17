//! Collider tirado de um modelo 3D: envoltorio simples ou cada triangulo.
use crate::{core::Fit, *};
use avian3d::prelude::Collider;
use bevy::{gltf::{Gltf, GltfMesh, GltfNode}, mesh::{Indices, VertexAttributeValues}};

/// Um collider por arquivo e tipo; copias do mesmo modelo dividem a mesma forma.
#[derive(Resource, Default)]
struct Shapes(HashMap<(String, bool), Collider>);

pub fn plugin(app: &mut App) { app.init_resource::<Shapes>(); }
pub fn clear(world: &mut World) { world.resource_mut::<Shapes>().0.clear(); }

/// O modelo ja deve estar carregado. Na cena parada do editor ele pode nao estar, e ai nao ha collider.
pub fn collider(world: &mut World, path: &str, fit: Fit) -> Option<Collider> {
    let key = (path.to_string(), fit == Fit::Exact);
    if let Some(c) = world.resource::<Shapes>().0.get(&key) { return Some(c.clone()); }
    let h = world.resource::<AssetServer>().get_handle::<Gltf>(path.to_string())?;
    let g = world.resource::<Assets<Gltf>>().get(&h)?;
    let nodes = world.resource::<Assets<GltfNode>>();
    let mut inner = std::collections::HashSet::new();
    for n in g.nodes.iter().filter_map(|h| nodes.get(h)) { inner.extend(n.children.iter().map(|c| c.id())); }
    let mut todo: Vec<(Handle<GltfNode>, Transform)> = g.nodes.iter().filter(|h| !inner.contains(&h.id())).map(|h| (h.clone(), Transform::IDENTITY)).collect();
    let (mut points, mut faces) = (vec![], vec![]);
    while let Some((h, up)) = todo.pop() {
        let Some(n) = nodes.get(&h) else { continue };
        let t = up * n.transform;
        todo.extend(n.children.iter().map(|c| (c.clone(), t)));
        let Some(m) = n.mesh.as_ref().and_then(|m| world.resource::<Assets<GltfMesh>>().get(m)) else { continue };
        for p in &m.primitives {
            let Some(mesh) = world.resource::<Assets<Mesh>>().get(&p.mesh) else { continue };
            let Some(VertexAttributeValues::Float32x3(v)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { continue };
            let base = points.len() as u32;
            points.extend(v.iter().map(|p| t.transform_point(Vec3::from(*p))));
            let ix: Vec<u32> = match mesh.indices() {
                Some(Indices::U16(i)) => i.iter().map(|i| *i as u32).collect(),
                Some(Indices::U32(i)) => i.clone(),
                None => (0..v.len() as u32).collect(),
            };
            faces.extend(ix.as_chunks::<3>().0.iter().map(|f| f.map(|i| i + base)));
        }
    }
    let c = if points.len() < 3 { None } else if fit == Fit::Exact { Collider::try_trimesh(points, faces).ok() } else { Collider::convex_hull(&points) };
    match &c {
        Some(c) => { world.resource_mut::<Shapes>().0.insert(key, c.clone()); }
        None => script::error(world, format!("nao deu para criar o collider de '{path}'; use collider.shape e collider.size")),
    }
    c
}
