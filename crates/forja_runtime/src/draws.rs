//! Who puts the draws of the 3D in order: the graphics card or the processor.
//!
//! By default Bevy leaves it to the card: for each different material, in the picture and again in each shadow, the card runs
//! small programs in every frame that write down what to draw, and then draws from that list. It pays where one order draws a whole
//! list (Vulkan). On the Mac and the iPhone (Metal) the list is ordered one draw at a time anyway, so nothing is saved and the
//! small programs are left over: many different materials made a frame three times longer (docs/BENCH.md, "Draws ordered by the
//! processor"). There the processor orders the draws itself. The picture is the same: what is out of the camera was already
//! left out before.
//!
//! `settings.occlusion` (on high: leave out what is hidden behind something else) only exists on the card's way, so a scene that
//! asks for it gets that way. DirectX 12, some phones and the browser have only one way, and nothing changes there.
use crate::*;
use bevy::{
    core_pipeline::{
        core_3d::{Opaque3d, extract_camera_prepass_phase, extract_core_3d_camera_phases},
        mip_generation::experimental::depth::{DownsampleDepthPipelines, create_downsample_depth_pipelines},
    },
    pbr::Shadow,
    render::{
        Extract, ExtractSchedule, Render, RenderApp, RenderSystems,
        batching::gpu_preprocessing::{GpuPreprocessingMode, GpuPreprocessingSupport},
        camera::extract_cameras, occlusion_culling::OcclusionCulling, render_phase::ViewBinnedRenderPhases, renderer::RenderAdapterInfo,
        settings::Backends, view::RetainedViewEntity,
    },
};

pub(crate) fn plugin(app: &mut App) {
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    let on = |k: &str| std::env::var(k).ok().map(|v| v == "1");
    render.insert_resource(Asked(on("FORJA_X_INDIRECT").or(on("FORJA_X_RETIDO").filter(|v| *v))))
        .add_systems(ExtractSchedule, choose.before(extract_cameras).before(extract_core_3d_camera_phases).before(extract_camera_prepass_phase))
        // Bevy prepares what the hidden part needs only once, when the game starts, and only if the card orders the draws by then.
        .add_systems(Render, create_downsample_depth_pipelines.after(RenderSystems::Prepare).before(RenderSystems::Render)
            .run_if(|s: Res<GpuPreprocessingSupport>, made: Option<Res<DownsampleDepthPipelines>>| s.is_culling_supported() && made.is_none()));
}

/// To measure: `FORJA_X_INDIRECT=1` is always the card and `0` always the processor. `FORJA_X_RETIDO=1` (perf.rs) leaves the cut by
/// the camera to the card, so it needs the card's way too.
#[derive(Resource)]
struct Asked(Option<bool>);

/// The card orders the draws where one order draws a whole list, and in a scene that leaves out what is hidden.
fn by_card(metal: bool, occlusion: bool, asked: Option<bool>) -> bool { asked.unwrap_or(occlusion || !metal) }

/// Picks the way before Bevy prepares the cameras of the frame. A camera or a lamp that already draws keeps the lists it was made
/// with, so the way only changes when all of them are gone: when another scene opens.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // a Bevy system
fn choose(
    mut support: ResMut<GpuPreprocessingSupport>, mut way: Local<Option<GpuPreprocessingMode>>, asked: Res<Asked>, card: Res<RenderAdapterInfo>,
    pictures: Res<ViewBinnedRenderPhases<Opaque3d>>, shadows: Res<ViewBinnedRenderPhases<Shadow>>,
    cameras: Extract<Query<(&Camera, Has<OcclusionCulling>), With<Camera3d>>>, lamps: Extract<Query<(), Or<(With<PointLight>, With<SpotLight>)>>>,
) {
    use GpuPreprocessingMode::{Culling, PreprocessingOnly};
    // This device has only one way.
    if way.is_none() && support.max_supported_mode != Culling { return; }
    let now = way.get_or_insert(Culling);
    let metal = Backends::from(card.backend) == Backends::METAL;
    let want = if by_card(metal, cameras.iter().any(|(_, o)| o), asked.0) { Culling } else { PreprocessingOnly };
    if *now != want {
        // The shadow of the sun belongs to a camera; the shadow of a lamp, to the lamp.
        let drawing = |v: &RetainedViewEntity| cameras.get(v.auxiliary_entity.unwrap_or(v.main_entity).id()).is_ok_and(|(c, _)| c.is_active) || lamps.contains(v.main_entity.id());
        if !pictures.keys().chain(shadows.keys()).any(drawing) { *now = want; }
    }
    if support.max_supported_mode != *now { support.max_supported_mode = *now; }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_orders_the_draws_only_where_it_pays() {
        assert!(!by_card(true, false, None), "Mac and iPhone: the processor");
        assert!(by_card(true, true, None), "a scene that leaves out what is hidden needs the card");
        assert!(by_card(false, false, None), "Vulkan: Bevy's way");
        assert!(by_card(true, false, Some(true)) && !by_card(false, true, Some(false)), "whoever measures picks");
    }
}
