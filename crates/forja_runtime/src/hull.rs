//! Collider tirado de um modelo 3D: envoltorio simples ou cada triangulo.
use crate::{core::Fit, *};
use avian3d::prelude::Collider;
use bevy::{gltf::{Gltf, GltfMesh, GltfNode}, mesh::{Indices, VertexAttributeValues}};

/// Um collider por arquivo e tipo; copias do mesmo modelo dividem a mesma forma.
#[derive(Resource, Default)]
struct Shapes(HashMap<(String, bool), Collider>);

/// Modelos que mudaram no disco e ainda esperam carregar de novo para refazer o collider.
#[derive(Resource, Default)]
struct Changed(std::collections::HashSet<String>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Shapes>().init_resource::<Changed>().add_systems(Update, (notice, refit).chain());
}
/// Solta as formas dos modelos que a cena nao usa.
pub fn keep(world: &mut World, models: &std::collections::HashSet<&str>) { world.resource_mut::<Shapes>().0.retain(|(p, _), _| models.contains(p.split('#').next().unwrap_or(p))); }
/// Esquece as formas de um arquivo; as outras continuam guardadas.
fn forget(shapes: &mut HashMap<(String, bool), Collider>, path: &str) { shapes.retain(|(p, _), _| p.split('#').next() != Some(path)); }

/// Tempo real: um .glb salvo de novo vira collider novo nos objetos que usam a forma dele.
fn notice(mut ev: MessageReader<AssetEvent<Gltf>>, server: Res<AssetServer>, mut changed: ResMut<Changed>) {
    for e in ev.read() {
        if let AssetEvent::Modified { id } = e && let Some(p) = server.get_path(*id) { changed.0.insert(p.path().to_string_lossy().replace('\\', "/")); }
    }
}
fn refit(world: &mut World) {
    if world.resource::<Changed>().0.is_empty() { return; }
    let server = world.resource::<AssetServer>().clone();
    // So depois que o modelo e as malhas dele terminaram de carregar.
    let ready: Vec<String> = world.resource::<Changed>().0.iter()
        .filter(|p| server.get_handle::<Gltf>(p.to_string()).is_some_and(|h| server.is_loaded_with_dependencies(h.id()))).cloned().collect();
    for path in ready {
        world.resource_mut::<Changed>().0.remove(&path);
        forget(&mut world.resource_mut::<Shapes>().0, &path);
        let users: Vec<(Entity, Fit)> = world.query::<(Entity, &Obj)>().iter(world)
            .filter_map(|(e, o)| spawn::collider_model(&o.def.components).filter(|(p, _)| *p == path).map(|(_, f)| (e, f))).collect();
        for (e, fit) in users { if let Some(c) = collider(world, &path, fit) { world.entity_mut(e).remove::<Collider>().insert(c); } }
    }
}

/// O modelo ja deve estar carregado. Na cena parada do editor ele pode nao estar, e ai nao ha collider.
pub fn collider(world: &mut World, path: &str, fit: Fit) -> Option<Collider> {
    let key = (path.to_string(), fit == Fit::Exact);
    if let Some(c) = world.resource::<Shapes>().0.get(&key) { return Some(c.clone()); }
    let h = world.resource::<AssetServer>().get_handle::<Gltf>(path.to_string())?;
    let g = world.resource::<Assets<Gltf>>().get(&h)?;
    let nodes = world.resource::<Assets<GltfNode>>();
    let mut inner = std::collections::HashSet::new();
    for n in g.nodes.iter().filter_map(|h| nodes.get(h)) { inner.extend(n.children.iter().map(|c| c.id())); }
    let todo = g.nodes.iter().filter(|h| !inner.contains(&h.id())).map(|h| (h.clone(), Transform::IDENTITY)).collect();
    let c = shape(world, todo, fit);
    match &c {
        Some(c) => { world.resource_mut::<Shapes>().0.insert(key, c.clone()); }
        None => script::error(world, format!("nao deu para criar o collider de '{path}'; use collider.shape e collider.size")),
    }
    c
}
/// Collider de uma parte do modelo, visto dela mesma: sem a pose que ela tem no arquivo.
pub fn part(world: &mut World, path: &str, name: &str, node: Handle<GltfNode>, fit: Fit) -> Option<Collider> {
    let key = (format!("{path}#{name}"), fit == Fit::Exact);
    if let Some(c) = world.resource::<Shapes>().0.get(&key) { return Some(c.clone()); }
    let undo = world.resource::<Assets<GltfNode>>().get(&node)?.transform.to_matrix().inverse();
    let c = shape(world, vec![(node, Transform::from_matrix(undo))], fit);
    match &c {
        Some(c) => { world.resource_mut::<Shapes>().0.insert(key, c.clone()); }
        None => script::error(world, format!("a parte '{name}' de '{path}' nao tem malha para virar collider; use collider.shape e collider.size")),
    }
    c
}
fn shape(world: &World, mut todo: Vec<(Handle<GltfNode>, Transform)>, fit: Fit) -> Option<Collider> {
    let nodes = world.resource::<Assets<GltfNode>>();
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
    if points.len() < 3 { None } else if fit == Fit::Exact { Collider::try_trimesh(points, faces).ok() } else { Collider::convex_hull(&points) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn esquecer_um_modelo_nao_apaga_os_outros() {
        let mut m = HashMap::new();
        for (p, exact) in [("a.glb", false), ("a.glb", true), ("b.glb", false)] { m.insert((p.to_string(), exact), Collider::sphere(1.0)); }
        forget(&mut m, "a.glb");
        assert_eq!(m.keys().map(|k| k.0.as_str()).collect::<Vec<_>>(), vec!["b.glb"]);
    }
}
