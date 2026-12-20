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
    cams: Query<'w, 's, (Entity, &'static Camera, &'static VisibleEntities)>,
    cut: Option<Res<'w, hidden::Cut>>,
    suns: Query<'w, 's, &'static CascadesVisibleEntities>,
    lamps: Query<'w, 's, &'static CubemapVisibleEntities>,
    spots: Query<'w, 's, &'static VisibleMeshEntities>,
}
impl Lists<'_, '_> {
    /// Every 3D object that some camera or some shadow draws, each one once.
    pub(crate) fn meshes(&self) -> EntityHashSet {
        // Without what was left out for being behind something (hidden.rs).
        let left = |c: Entity| self.cut.as_ref().map_or(&[][..], |k| k.left(c));
        let seen = self.cams.iter().filter(|(_, c, _)| c.is_active).filter_map(|(e, _, v)| Some((left(e), v.entities.get(&TypeId::of::<Mesh3d>())?)))
            .flat_map(|(gone, list)| list.iter().filter(move |e| gone.binary_search(e).is_err()));
        let shadows = self.suns.iter().flat_map(|s| s.entities.values()).flatten().chain(self.lamps.iter().flat_map(|c| c.iter())).chain(&self.spots).flat_map(|v| &v.entities);
        seen.chain(shadows).copied().collect()
    }
}

/// Contagem por quadro no `run`: malhas que a camera desenha, malhas na cena e malhas nas sombras.
#[derive(Resource, Default)]
pub struct Drawn { pub frames: u32, total: u64, shadow: u64,
    /// Of the main camera: the frames counted, what it drew, and what it left out for being behind something.
    counted: u32, cam: u64, cam_max: u32, cam_min: u32, serie: Vec<u32>, behind: u64,
    /// In view on the last frame, whose answer may never come: the run ended.
    waiting: u32 }
impl Drawn {
    /// What the main camera drew on a frame, and what it left out for being behind something. Comes on the next frame when the
    /// camera asked what is hidden (hidden.rs).
    pub(crate) fn camera(&mut self, n: usize, hidden: usize) {
        let n = n as u32;
        self.counted += 1;
        (self.cam, self.behind) = (self.cam + n as u64, self.behind + hidden as u64);
        (self.cam_max, self.cam_min) = (self.cam_max.max(n), if self.counted == 1 { n } else { self.cam_min.min(n) });
        if self.counted % 30 == 1 { self.serie.push(n); }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Drawn>().add_systems(PostUpdate, count.after(VisibilitySystems::CheckVisibility).run_if(resource_exists::<Sandbox>).run_if(running));
}

pub(crate) fn count(mut d: ResMut<Drawn>, cut: Option<ResMut<hidden::Cut>>, cams: Query<(Entity, &Camera, &VisibleEntities), With<Camera3d>>, meshes: Query<(), With<Mesh3d>>,
    suns: Query<&CascadesVisibleEntities>, lamps: Query<&CubemapVisibleEntities>, spots: Query<&VisibleMeshEntities>) {
    // So a camera principal (ordem 0): a camera_view e outras extras ficam no proprio custo delas.
    // No `run` a camera so desenha perto das fotos (ou com until): quadro sem desenho nao conta.
    let Some((n, camera)) = cams.iter().filter(|(_, c, _)| c.is_active && c.order == 0)
        .map(|(e, _, v)| (v.entities.get(&TypeId::of::<Mesh3d>()).map_or(0, Vec::len), e)).max() else { return };
    let shadow: usize = suns.iter().flat_map(|s| s.entities.values()).flat_map(|c| c.iter()).map(|v| v.entities.len()).sum::<usize>()
        + lamps.iter().flat_map(|c| c.iter()).map(|v| v.entities.len()).sum::<usize>()
        + spots.iter().map(|v| v.entities.len()).sum::<usize>();
    d.frames += 1;
    d.total += meshes.iter().count() as u64;
    d.shadow += shadow as u64;
    d.waiting = n as u32;
    if !cut.is_some_and(|mut c| c.counts(camera)) { d.camera(n, 0); }
}

/// `timing.drawn` do relatorio: media, menor e maior por quadro; `serie` a cada 30 quadros. `hidden`: in view, but left out for
/// being behind something.
pub fn report(d: &Drawn) -> Option<serde_json::Value> {
    if d.frames == 0 { return None; }
    let r = |v: u64, f: u32| (v as f64 / f as f64 * 10.0).round() / 10.0;
    // Not one answer came: what was in view on the last frame.
    let w = d.waiting;
    let (cam, n, lo, hi, behind) = if d.counted == 0 { (w as u64, 1, w, w, 0) } else { (d.cam, d.counted, d.cam_min, d.cam_max, d.behind) };
    Some(serde_json::json!({"camera": r(cam, n), "camera_min": lo, "camera_max": hi, "hidden": r(behind, n), "scene": r(d.total, d.frames), "shadows": r(d.shadow, d.frames), "serie": d.serie}))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A run whose last answer never came says what was in view.
    #[test]
    fn without_an_answer_it_says_what_was_in_view() {
        let r = report(&Drawn { frames: 3, total: 30, waiting: 7, ..default() }).unwrap();
        assert_eq!((r["camera"].as_f64(), r["hidden"].as_f64(), r["scene"].as_f64(), r["camera_max"].as_f64()), (Some(7.0), Some(0.0), Some(10.0), Some(7.0)), "{r}");
        let mut d = Drawn { frames: 2, ..default() };
        d.camera(10, 50);
        d.camera(20, 40);
        let r = report(&d).unwrap();
        assert_eq!((r["camera"].as_f64(), r["hidden"].as_f64(), r["camera_min"].as_f64()), (Some(15.0), Some(45.0), Some(10.0)), "{r}");
    }
}
