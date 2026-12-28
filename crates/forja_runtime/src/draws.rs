//! Who puts the draws of the 3D in order: the graphics card or the processor.
//!
//! By default Bevy leaves it to the card: for each different material, in the picture and again in each shadow, the card runs
//! small programs in every frame that write down what to draw, and then draws from that list. It pays where one order draws a whole
//! list (Vulkan). On the Mac and the iPhone (Metal) the list is ordered one draw at a time anyway, so nothing is saved and the
//! small programs are left over: many different materials made a frame three times longer (docs/BENCH.md, "Draws ordered by the
//! processor"). There the processor orders the draws itself. The picture is the same: what is out of the camera was already
//! left out before.
//!
//! DirectX 12, some phones and the browser have only one way, and nothing changes there. What is hidden behind something else is
//! left out before any of the two (hidden.rs).
use crate::*;
use bevy::render::{
    ExtractSchedule, RenderApp,
    batching::gpu_preprocessing::{GpuPreprocessingMode, GpuPreprocessingSupport},
    camera::extract_cameras, renderer::RenderAdapterInfo, settings::Backends,
};
use bevy::core_pipeline::core_3d::{extract_camera_prepass_phase, extract_core_3d_camera_phases};

pub(crate) fn plugin(app: &mut App) {
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    let on = |k: &str| std::env::var(k).ok().map(|v| v == "1");
    render.insert_resource(Asked(on("FORJA_X_INDIRECT").or(on("FORJA_X_RETIDO").filter(|v| *v))))
        .add_systems(ExtractSchedule, choose.before(extract_cameras).before(extract_core_3d_camera_phases).before(extract_camera_prepass_phase));
}

/// To measure: `FORJA_X_INDIRECT=1` is always the card and `0` always the processor. `FORJA_X_RETIDO=1` (perf.rs) leaves the cut by
/// the camera to the card, so it needs the card's way too.
#[derive(Resource)]
pub struct Asked(pub Option<bool>);

/// The processor also prepares every object, as on most Android phones (card.rs).
#[derive(Resource)]
pub(crate) struct ByProcessor;

/// The card orders the draws where one order draws a whole list.
fn by_card(metal: bool, asked: Option<bool>) -> bool { asked.unwrap_or(!metal) }

/// Picks the way once, before Bevy prepares the cameras of the first frame: a camera keeps the lists that it was made with.
fn choose(mut support: ResMut<GpuPreprocessingSupport>, mut done: Local<bool>, asked: Res<Asked>, card: Res<RenderAdapterInfo>, all: Option<Res<ByProcessor>>) {
    if std::mem::replace(&mut *done, true) { return; }
    if all.is_some() { support.max_supported_mode = GpuPreprocessingMode::None; }
    let metal = Backends::from(card.backend) == Backends::METAL;
    // A device without the best way has only one.
    if support.max_supported_mode == GpuPreprocessingMode::Culling && !by_card(metal, asked.0) { support.max_supported_mode = GpuPreprocessingMode::PreprocessingOnly; }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_orders_the_draws_only_where_it_pays() {
        assert!(!by_card(true, None), "Mac and iPhone: the processor");
        assert!(by_card(false, None), "Vulkan: Bevy's way");
        assert!(by_card(true, Some(true)) && !by_card(false, Some(false)), "whoever measures picks");
    }
}
