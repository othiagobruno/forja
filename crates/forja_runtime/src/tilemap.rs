//! Mapa de blocos: uma malha so para o mapa inteiro e um colisor que conhece os blocos vizinhos,
//! por isso quem anda em cima nao engancha nas emendas.
use crate::{core::{Tilemap, tiles::Grid}, *};
use bevy::{asset::RenderAssetUsages, mesh::{Indices, PrimitiveTopology}};

/// Espessura do mapa, para segurar tambem quem esta um pouco na frente ou atras do plano.
const DEPTH: f32 = 1.0;

/// O mapa como esta no jogo, com o que os scripts ja trocaram.
pub struct Live { pub def: Tilemap, pub grid: Grid, pub dirty: bool }

pub fn attach(world: &mut World, e: Entity, id: &str, m: &Tilemap) {
    let grid = m.grid();
    show(world, e, m, &grid);
    let mat = spawn::material(world, "#ffffff", 0.0, 1.0, 0.0, Some(&m.image), true);
    world.entity_mut(e).insert((MeshMaterial3d(mat), bevy::light::NotShadowCaster, Friction::new(m.friction).with_combine_rule(CoefficientCombine::Min), Restitution::new(0.0)));
    world.entity_mut(e).insert_if_new(CollisionEventsEnabled);
    if m.pixel_art { thrift::need(world, &m.image, &[thrift::Need::Sharp]); }
    if world.contains_resource::<script::Scripts>() { script::with(world, |s| s.maps.insert(id.into(), Live { def: m.clone(), grid, dirty: false })); }
}
/// Refaz desenho e colisao depois que um script trocou blocos.
pub fn refresh(world: &mut World, e: Entity, id: &str) {
    let Some((def, grid)) = script::with(world, |s| s.maps.get_mut(id).map(|m| { m.dirty = false; (m.def.clone(), m.grid.clone()) })) else { return };
    show(world, e, &def, &grid);
}
fn show(world: &mut World, e: Entity, m: &Tilemap, g: &Grid) {
    let h = world.resource_mut::<Assets<Mesh>>().add(mesh(m, g));
    let solid = collider(m, g);
    let mut w = world.entity_mut(e);
    w.insert(Mesh3d(h));
    // A fisica reaproveita o contato de quem esta parado e nao ve a forma nova; tirar e por de novo refaz os contatos.
    w.remove::<Collider>();
    if let Some(c) = solid { w.insert(c); w.insert_if_new(RigidBody::Static); } else { w.remove::<RigidBody>(); }
}

fn mesh(m: &Tilemap, g: &Grid) -> Mesh {
    let (s, c, r) = (m.tile_size, m.columns.max(1), m.rows.max(1));
    let (w, h) = (1.0 / c as f32, 1.0 / r as f32);
    // Folga minima para o vizinho na imagem nao aparecer na beirada.
    let k = if c * r == 1 { 0.0 } else if m.pixel_art { 0.002 } else { 0.01 };
    let (mut pos, mut uv, mut ix) = (vec![], vec![], vec![]);
    for (x, y, t) in g.filled().filter(|t| t.2 < c * r) {
        let (x0, y0) = (x as f32 * s, -(y as f32) * s);
        // Conta a partir da grade: cantos vizinhos dao o mesmo numero e nao sobra risco entre blocos.
        let (x1, y1) = ((x + 1) as f32 * s, -((y + 1) as f32) * s);
        let (u0, v0) = (((t % c) as f32 + k) * w, ((t / c) as f32 + k) * h);
        let (u1, v1) = (u0 + w * (1.0 - 2.0 * k), v0 + h * (1.0 - 2.0 * k));
        let b = pos.len() as u32;
        pos.extend([[x0, y0, 0.0], [x0, y1, 0.0], [x1, y1, 0.0], [x1, y0, 0.0]]);
        uv.extend([[u0, v0], [u0, v1], [u1, v1], [u1, v0]]);
        ix.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    let n = vec![[0.0, 0.0, 1.0]; pos.len()];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv).with_inserted_indices(Indices::U32(ix))
}
pub fn collider(m: &Tilemap, g: &Grid) -> Option<Collider> {
    let cells: Vec<IVec3> = g.filled().filter(|t| m.solid(t.2)).flat_map(|(x, y, _)| [-1, 0].map(|z| IVec3::new(x as i32, -(y as i32) - 1, z))).collect();
    (!cells.is_empty()).then(|| Collider::voxels(Vec3::new(m.tile_size, m.tile_size, DEPTH / 2.0), &cells))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colisor_cobre_so_os_blocos_solidos() {
        let m: Tilemap = serde_json::from_value(serde_json::json!({"image": "a.png", "columns": 4, "tile_size": 0.5, "map": ["..1", "012"], "solid_tiles": "01"})).unwrap();
        let c = collider(&m, &m.grid()).unwrap();
        let hit = |x: i64, y: i64| { let (x, y) = m.center(x, y); c.contains_point(Vec3::ZERO, Quat::IDENTITY, Vec3::new(x, y, 0.0)) };
        assert_eq!([hit(0, 0), hit(2, 0), hit(0, 1), hit(1, 1), hit(2, 1)], [false, true, true, true, false]);
        assert_eq!(mesh(&m, &m.grid()).count_vertices(), 16);
    }
}
