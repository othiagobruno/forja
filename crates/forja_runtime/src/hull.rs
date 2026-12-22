//! Collider tirado de um modelo 3D: envoltorio simples ou cada triangulo.
use crate::{core::Fit, *};
use avian3d::prelude::Collider;
use bevy::gltf::{Gltf, GltfMesh, GltfNode};

/// Um collider por arquivo e tipo; copias do mesmo modelo dividem a mesma forma.
#[derive(Resource, Default)]
struct Shapes(Kept);
/// Each shape remembers the load of the file that it came from.
type Kept = HashMap<(String, bool), (AssetId<Gltf>, Collider)>;

/// Modelos que mudaram no disco e ainda esperam carregar de novo para refazer o collider.
#[derive(Resource, Default)]
struct Changed(std::collections::HashSet<String>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Shapes>().init_resource::<Changed>().add_systems(Update, (notice, refit).chain());
}
/// Solta as formas dos modelos que a cena nao usa.
pub fn keep(world: &mut World, models: &std::collections::HashSet<&str>) { world.resource_mut::<Shapes>().0.retain(|(p, _), _| models.contains(p.split('#').next().unwrap_or(p))); }
/// Esquece as formas de um arquivo; as outras continuam guardadas.
fn forget(shapes: &mut Kept, path: &str) { shapes.retain(|(p, _), _| p.split('#').next() != Some(path)); }
/// Is there a shape that came from another load of this file?
fn outdated(shapes: &Kept, path: &str, file: AssetId<Gltf>) -> bool { shapes.iter().any(|((p, _), (from, _))| *from != file && p.split('#').next() == Some(path)) }

/// Tempo real: um .glb salvo de novo vira collider novo nos objetos que usam a forma dele.
fn notice(mut ev: MessageReader<AssetEvent<Gltf>>, server: Res<AssetServer>, shapes: Res<Shapes>, mut changed: ResMut<Changed>) {
    for e in ev.read() {
        // Modified: the file was in use. Added: nobody held it anymore (models of regions, the stopped editor), and it was read again.
        let (id, used) = match e { AssetEvent::Modified { id } => (*id, true), AssetEvent::Added { id } => (*id, false), _ => continue };
        let Some(p) = server.get_path(id).map(|p| p.path().to_string_lossy().replace('\\', "/")) else { continue };
        if used || outdated(&shapes.0, &p, id) { changed.0.insert(p); }
    }
}
fn refit(world: &mut World) {
    if world.resource::<Changed>().0.is_empty() { return; }
    let server = world.resource::<AssetServer>().clone();
    // So depois que o modelo e as malhas dele terminaram de carregar.
    let ready: Vec<String> = world.resource::<Changed>().0.iter()
        .filter(|p| server.get_handle::<Gltf>(p.to_string()).is_some_and(|h| crate::settled(&server, h.id()))).cloned().collect();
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
    if let Some((_, c)) = world.resource::<Shapes>().0.get(&key) { return Some(c.clone()); }
    let h = world.resource::<AssetServer>().get_handle::<Gltf>(path.to_string())?;
    let g = world.resource::<Assets<Gltf>>().get(&h)?;
    let nodes = world.resource::<Assets<GltfNode>>();
    let mut inner = std::collections::HashSet::new();
    for n in g.nodes.iter().filter_map(|h| nodes.get(h)) { inner.extend(n.children.iter().map(|c| c.id())); }
    let todo = g.nodes.iter().filter(|h| !inner.contains(&h.id())).map(|h| (h.clone(), Transform::IDENTITY)).collect();
    let c = shape(world, todo, fit);
    match &c {
        Some(c) => { world.resource_mut::<Shapes>().0.insert(key, (h.id(), c.clone())); }
        None => script::error(world, format!("couldn't build the collider of '{path}'; use collider.shape and collider.size")),
    }
    c
}
/// Collider de uma parte do modelo, visto dela mesma: sem a pose que ela tem no arquivo.
pub fn part(world: &mut World, path: &str, name: &str, node: Handle<GltfNode>, fit: Fit) -> Option<Collider> {
    let key = (format!("{path}#{name}"), fit == Fit::Exact);
    if let Some((_, c)) = world.resource::<Shapes>().0.get(&key) { return Some(c.clone()); }
    let file = world.resource::<AssetServer>().get_handle::<Gltf>(path.to_string())?.id();
    let undo = world.resource::<Assets<GltfNode>>().get(&node)?.transform.to_matrix().inverse();
    let c = shape(world, vec![(node, Transform::from_matrix(undo))], fit);
    match &c {
        Some(c) => { world.resource_mut::<Shapes>().0.insert(key, (file, c.clone())); }
        None => script::error(world, format!("part '{name}' of '{path}' has no mesh to become a collider; use collider.shape and collider.size")),
    }
    c
}
fn shape(world: &mut World, mut todo: Vec<(Handle<GltfNode>, Transform)>, fit: Fit) -> Option<Collider> {
    let nodes = world.resource::<Assets<GltfNode>>();
    let mut parts = vec![];
    while let Some((h, up)) = todo.pop() {
        let Some(n) = nodes.get(&h) else { continue };
        let t = up * n.transform;
        todo.extend(n.children.iter().map(|c| (c.clone(), t)));
        let Some(m) = n.mesh.as_ref().and_then(|m| world.resource::<Assets<GltfMesh>>().get(m)) else { continue };
        parts.extend(m.primitives.iter().map(|p| (p.mesh.id(), t)));
    }
    thrift::bring(world, &parts.iter().map(|p| p.0).collect::<Vec<_>>());
    let (mut points, mut faces) = (vec![], vec![]);
    for (id, t) in parts {
        let Some(s) = thrift::surface(world, id) else { continue };
        let base = points.len() as u32;
        points.extend(s.points.iter().map(|p| t.transform_point(Vec3::from(*p))));
        faces.extend(s.triangles.as_chunks::<3>().0.iter().map(|f| f.map(|i| i + base)));
    }
    if points.len() < 3 { None } else if fit == Fit::Exact { Collider::try_trimesh(points, faces).ok() } else { Collider::convex_hull(&points) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn esquecer_um_modelo_nao_apaga_os_outros() {
        let mut m = Kept::new();
        for (p, exact) in [("a.glb", false), ("a.glb", true), ("b.glb", false)] { m.insert((p.to_string(), exact), (AssetId::default(), Collider::sphere(1.0))); }
        forget(&mut m, "a.glb");
        assert_eq!(m.keys().map(|k| k.0.as_str()).collect::<Vec<_>>(), vec!["b.glb"]);
    }
    /// The first load of a model builds its shape once; a file read again after everybody let it go gives a new one.
    #[test]
    fn a_file_read_again_is_not_the_one_of_the_shape() {
        let files = Assets::<Gltf>::default();
        let (first, again) = (files.reserve_handle().id(), files.reserve_handle().id());
        let mut m = Kept::new();
        assert!(!outdated(&m, "a.glb", first), "no shape yet");
        m.insert(("a.glb#door".into(), false), (first, Collider::sphere(1.0)));
        assert!(!outdated(&m, "a.glb", first), "the load that made it");
        assert!(outdated(&m, "a.glb", again), "another load, and the shape is of a part");
        assert!(!outdated(&m, "b.glb", again), "another file");
    }
}
