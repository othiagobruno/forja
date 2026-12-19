//! Deslocamento de lente (`camera.lens_shift`): a imagem anda na tela sem girar a camera, com as linhas retas.
//!
//! Usa a sub-vista do proprio Bevy (`Camera::sub_camera_view`): a projecao continua perspectiva (ou 2D), entao fov,
//! zoom, profundidade de campo e o clique na tela seguem iguais. O Bevy calcula o recorte do que aparece (frustum) sem a
//! sub-vista; aqui ele e refeito com ela, senao o que entra pela borda deslocada some.
//! Custo zero sem uso: so cameras com `LensShift` entram, e ele so existe quando a cena pede.
use bevy::camera::visibility::VisibilitySystems;
use bevy::camera::{CameraUpdateSystems, SubCameraView, primitives::Frustum};
use bevy::prelude::*;
use bevy::shape::ViewFrustum;

/// Deslocamento em unidades de tela (-1 a 1 = a tela toda); y positivo sobe a imagem, x positivo leva para a direita.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct LensShift(pub Vec2);

pub fn plugin(app: &mut App) {
    app.add_systems(PostUpdate, (
        apply.before(CameraUpdateSystems).after(crate::rig::RigSystems),
        frustum.after(VisibilitySystems::UpdateFrusta).before(VisibilitySystems::CheckVisibility),
    ));
}

/// Sub-vista do tamanho da tela inteira, empurrada pelo deslocamento: a janela da camera vai para o lado oposto.
pub fn sub_view(shift: Vec2, size: UVec2) -> Option<SubCameraView> {
    if shift == Vec2::ZERO || size.x == 0 || size.y == 0 { return None; }
    let s = size.as_vec2();
    Some(SubCameraView { full_size: size, size, offset: Vec2::new(-shift.x * 0.5 * s.x, shift.y * 0.5 * s.y) })
}

/// Escreve a sub-vista so quando muda (deslocamento ou tamanho da tela), para nao refazer a projecao todo quadro.
fn apply(mut cams: Query<(&mut Camera, &LensShift)>) {
    for (mut cam, ls) in &mut cams {
        let Some(size) = cam.physical_viewport_size() else { continue };
        let want = sub_view(ls.0, size);
        if cam.sub_camera_view != want { cam.sub_camera_view = want; }
    }
}

/// Recorte do que aparece com a sub-vista (o do Bevy e o da camera sem deslocamento).
fn frustum(mut cams: Query<(&Camera, &Projection, &GlobalTransform, &mut Frustum), With<LensShift>>) {
    for (cam, proj, gt, mut f) in &mut cams {
        let Some(sv) = cam.sub_camera_view else { continue };
        let clip = proj.get_clip_from_view_for_sub(&sv) * gt.affine().inverse();
        *f = Frustum(ViewFrustum::from_clip_from_world_custom_far(&clip, &gt.translation(), &gt.back(), proj.far()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::camera::CameraProjection;

    /// 0,3 para cima: um ponto no centro da tela vai para y = +0,3 (como a matriz do Unity com m12 = -0,3).
    #[test]
    fn shift_moves_the_picture_by_screen_units() {
        let p = PerspectiveProjection { fov: 60f32.to_radians(), aspect_ratio: 1080.0 / 1920.0, near: 0.1, far: 100.0, ..default() };
        let sv = sub_view(Vec2::new(0.2, 0.3), UVec2::new(1080, 1920)).unwrap();
        let m = p.get_clip_from_view_for_sub(&sv);
        let c = m * Vec4::new(0.0, 0.0, -10.0, 1.0);
        let ndc = c.truncate() / c.w;
        assert!((ndc.x - 0.2).abs() < 1e-4 && (ndc.y - 0.3).abs() < 1e-4, "{ndc}");
        // O resto da lente nao muda: um ponto na borda de cima sem deslocamento fica 0,3 acima dela.
        let top = (30f32.to_radians()).tan() * 10.0;
        let c = m * Vec4::new(0.0, top, -10.0, 1.0);
        assert!((c.y / c.w - 1.3).abs() < 1e-4);
        assert_eq!(sub_view(Vec2::ZERO, UVec2::new(10, 10)), None);
    }
}
