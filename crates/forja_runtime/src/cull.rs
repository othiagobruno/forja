//! Cena montada pela camera (peca 20): quanto a camera desenha por quadro, e o que fica de fora.
//!
//! O recorte pela visao e do Bevy: cada malha tem uma caixa (Aabb) e so entra no desenho quem cruza a piramide
//! da camera. Aqui ficam a contagem para o relatorio do `run` e os consertos do que escapava dele.
use crate::*;
use bevy::{camera::visibility::{CascadesVisibleEntities, CubemapVisibleEntities, VisibilitySystems, VisibleEntities, VisibleMeshEntities}, ecs::{entity::EntityHashSet, system::SystemParam}};
use std::any::TypeId;

/// What is drawn on this frame: a list per camera, and the lists of the lights with shadows.
#[derive(SystemParam)]
pub(crate) struct Lists<'w, 's> {
    cams: Query<'w, 's, (&'static Camera, &'static VisibleEntities)>,
    suns: Query<'w, 's, &'static CascadesVisibleEntities>,
    lamps: Query<'w, 's, &'static CubemapVisibleEntities>,
    spots: Query<'w, 's, &'static VisibleMeshEntities>,
}
impl Lists<'_, '_> {
    /// Every 3D object that some camera or some shadow draws, each one once.
    pub(crate) fn meshes(&self) -> EntityHashSet {
        let seen = self.cams.iter().filter(|(c, _)| c.is_active).filter_map(|(_, v)| v.entities.get(&TypeId::of::<Mesh3d>())).flatten();
        let shadows = self.suns.iter().flat_map(|s| s.entities.values()).flatten().chain(self.lamps.iter().flat_map(|c| c.iter())).chain(&self.spots).flat_map(|v| &v.entities);
        seen.chain(shadows).copied().collect()
    }
}

/// Contagem por quadro no `run`: malhas que a camera desenha, malhas na cena e malhas nas sombras.
#[derive(Resource, Default)]
pub struct Drawn { pub frames: u32, cam: u64, cam_max: u32, cam_min: u32, total: u64, shadow: u64, serie: Vec<u32>, behind: u64, now: usize }
impl Drawn {
    /// How many objects the main camera left out on this frame, for being behind something (hidden.rs).
    pub(crate) fn hidden(&mut self, n: usize) { self.now = n; }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Drawn>().add_systems(PostUpdate, count.after(VisibilitySystems::CheckVisibility).run_if(resource_exists::<Sandbox>).run_if(running));
}

pub(crate) fn count(mut d: ResMut<Drawn>, cams: Query<(&Camera, &VisibleEntities), With<Camera3d>>, meshes: Query<(), With<Mesh3d>>,
    suns: Query<&CascadesVisibleEntities>, lamps: Query<&CubemapVisibleEntities>, spots: Query<&VisibleMeshEntities>) {
    // So a camera principal (ordem 0): a camera_view e outras extras ficam no proprio custo delas.
    // No `run` a camera so desenha perto das fotos (ou com until): quadro sem desenho nao conta.
    let Some(n) = cams.iter().filter(|(c, _)| c.is_active && c.order == 0)
        .map(|(_, v)| v.entities.get(&TypeId::of::<Mesh3d>()).map_or(0, Vec::len)).max() else { return };
    let n = n as u32;
    let shadow: usize = suns.iter().flat_map(|s| s.entities.values()).flat_map(|c| c.iter()).map(|v| v.entities.len()).sum::<usize>()
        + lamps.iter().flat_map(|c| c.iter()).map(|v| v.entities.len()).sum::<usize>()
        + spots.iter().map(|v| v.entities.len()).sum::<usize>();
    d.frames += 1;
    d.cam += n as u64;
    d.cam_max = d.cam_max.max(n);
    d.cam_min = if d.frames == 1 { n } else { d.cam_min.min(n) };
    d.total += meshes.iter().count() as u64;
    d.shadow += shadow as u64;
    d.behind += d.now as u64;
    if d.frames % 30 == 1 { d.serie.push(n); }
}

/// `timing.drawn` do relatorio: media, menor e maior por quadro; `serie` a cada 30 quadros. `hidden`: in view, but left out for
/// being behind something.
pub fn report(d: &Drawn) -> Option<serde_json::Value> {
    if d.frames == 0 { return None; }
    let f = d.frames as f64;
    let r = |v: u64| (v as f64 / f * 10.0).round() / 10.0;
    Some(serde_json::json!({"camera": r(d.cam), "camera_min": d.cam_min, "camera_max": d.cam_max, "hidden": r(d.behind), "scene": r(d.total), "shadows": r(d.shadow), "serie": d.serie}))
}
