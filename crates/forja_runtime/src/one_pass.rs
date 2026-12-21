//! The solid objects, the sky and the see-through objects in one pass of the video card.
//!
//! Bevy draws them in two, and the second one starts from what the first left in memory. With smooth edges (MSAA) that is
//! 4 colors and 4 depths for each pixel: 118 and 59 MB at 2560x1440, which only the card uses, and only until the end of
//! the picture. In one pass nothing has to wait in memory:
//! - The 4 colors live in the small memory inside the card, tile by tile, and only the smooth picture is written. The
//!   same goes for the depth when nobody else uses it (`own_depth`). That memory exists on the Mac and on the iPhone.
//! - On the other cards the pass says that nobody reads them later. A phone then does not write them, nor read them back
//!   between the solid objects and the see-through ones.
//!
//! Two passes stay when something has to read the picture in the middle (`alone`): the shade of the corners, glass, the
//! sky with air, or another camera on the same picture.
//!
//! A picture with too many triangles does not fit in the memory inside the card, and Metal refuses it (120 million on an
//! M5 Max at 2560x1440). Then our copy of wgpu-hal gives memory to these textures and the game goes on
//! (`third_party/README.md`).
//!
//! LEVE: nothing new runs. It is one pass less where a scene has see-through objects.
use crate::ambient_occlusion::AmbientOcclusion;
use bevy::{
    camera::{Camera3dDepthLoadOp, ClearColorConfig, MainPassResolutionOverride, MsaaWriteback, Viewport},
    core_pipeline::{
        Core3d, Core3dSystems,
        core_3d::{AlphaMask3d, CORE_3D_DEPTH_FORMAT, Opaque3d, Transparent3d, main_opaque_pass_3d, main_transparent_pass_3d},
        prepass::DepthPrepass,
        skybox::{SkyboxBindGroup, SkyboxPipelineId},
    },
    ecs::{entity::EntityHashMap, schedule::ScheduleCleanupPolicy::RemoveSystemsOnly},
    pbr::{GpuAtmosphereSettings, Transmissive3d},
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        camera::ExtractedCamera,
        diagnostic::RecordDiagnostics,
        render_phase::{ViewBinnedRenderPhases, ViewSortedRenderPhases},
        render_resource::{
            LoadOp, Operations, PipelineCache, RenderPassColorAttachment, RenderPassDepthStencilAttachment, RenderPassDescriptor, StoreOp, TextureDescriptor, TextureDimension,
            TextureFormat, TextureUsages,
        },
        renderer::{RenderAdapterInfo, RenderContext, RenderDevice, ViewQuery},
        texture::{CachedTexture, TextureCache},
        view::{ExtractedView, ViewDepthStencilTexture, ViewTarget, ViewUniformOffset},
    },
};

pub fn plugin(app: &mut App) {
    // WebGL needs an empty pass after one that draws in a part of the picture, and Bevy's have it.
    if cfg!(target_arch = "wasm32") { return; }
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    let off = std::env::var("FORJA_X_ONE_PASS").is_ok_and(|v| v == "0");
    render.insert_resource(OnePass { off, ..default() })
        .add_systems(RenderStartup, take_over)
        .add_systems(Render, prepare.in_set(RenderSystems::PrepareResources));
}

/// The views of this frame that are drawn in one pass. To measure and to compare: `off` (`FORJA_X_ONE_PASS=0`) always draws in two.
#[derive(Resource, Default)]
pub struct OnePass { pub off: bool, views: EntityHashMap<Own> }
impl OnePass {
    /// How many views this frame draws in one pass.
    pub fn views(&self) -> usize { self.views.len() }
}

/// What the pass of a view uses instead of Bevy's textures, and whether somebody reads the depth after it.
struct Own { color: Option<CachedTexture>, depth: Option<(CachedTexture, f32)>, keep: bool }

/// Bevy's two passes get a condition: they draw only the views that are not in `OnePass`. A system that is already in a
/// schedule takes no condition, so they leave it and come back. What the others say about their order goes on.
fn take_over(world: &mut World) {
    world.schedule_scope(Core3d, |world, core| {
        let out = [core.remove_systems_in_set(main_opaque_pass_3d, world, RemoveSystemsOnly), core.remove_systems_in_set(main_transparent_pass_3d, world, RemoveSystemsOnly)];
        debug_assert!(out.iter().all(|n| matches!(n, Ok(1))), "{out:?}");
        core.add_systems((main_opaque_pass_3d.run_if(two_passes), draw.run_if(not(two_passes)), main_transparent_pass_3d.run_if(two_passes)).chain().in_set(Core3dSystems::MainPass));
    });
}
fn two_passes(view: ViewQuery<()>, one: Res<OnePass>) -> bool { !one.views.contains_key(&view.entity()) }

/// Nobody reads or continues the picture between the solid objects and the see-through ones, and nothing was in it before.
fn alone(camera: &ExtractedCamera, all: &Query<&ExtractedCamera>, reads: bool) -> bool {
    !reads && !matches!(camera.clear_color, ClearColorConfig::None) && !matches!(camera.msaa_writeback, MsaaWriteback::Always)
        && all.iter().filter(|c| c.target == camera.target).count() == 1
}

/// The depth of the main pass can stay inside the card: no other pass wrote it before, and none reads it later.
fn own_depth(prepass: bool, camera: &Camera3d) -> Option<f32> {
    match camera.depth_load_op {
        Camera3dDepthLoadOp::Clear(far) if !prepass && !kept(camera) => Some(far),
        _ => None,
    }
}
/// Who uses the depth after the main pass (the fog, the blurs...) asks for it in the camera.
fn kept(camera: &Camera3d) -> bool { !(TextureUsages::from(camera.depth_texture_usages) - TextureUsages::RENDER_ATTACHMENT).is_empty() }

type Views<'w, 's> = Query<'w, 's, (Entity, &'static ExtractedCamera, &'static ExtractedView, &'static ViewTarget, &'static Camera3d, &'static Msaa, Has<DepthPrepass>, Has<AmbientOcclusion>, Has<GpuAtmosphereSettings>)>;

fn prepare(mut one: ResMut<OnePass>, mut cache: ResMut<TextureCache>, device: Res<RenderDevice>, card: Res<RenderAdapterInfo>, glass: Res<ViewSortedRenderPhases<Transmissive3d>>, views: Views, all: Query<&ExtractedCamera>) {
    one.views.clear();
    if one.off { return; }
    let inside = cfg!(any(target_os = "macos", target_os = "ios")) && card.transient_saves_memory == Some(true);
    for (view, camera, extracted, target, camera_3d, msaa, prepass, shade, air) in &views {
        let glass = glass.get(&extracted.retained_view_entity).is_some_and(|p| !p.items.is_empty());
        if !alone(camera, &all, shade || air || glass) { continue; }
        let mut new = |label, format: TextureFormat| cache.get(&device, TextureDescriptor {
            label: Some(label), size: target.main_texture().size(), mip_level_count: 1, sample_count: msaa.samples(), dimension: TextureDimension::D2, format,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TRANSIENT_ATTACHMENT, view_formats: &[],
        });
        one.views.insert(view, Own {
            color: (inside && msaa.samples() > 1).then(|| new("forja_one_pass_color", target.main_texture_format())),
            depth: own_depth(prepass, camera_3d).filter(|_| inside).map(|far| (new("forja_one_pass_depth", CORE_3D_DEPTH_FORMAT), far)),
            keep: kept(camera_3d),
        });
    }
}

type Seen = (&'static ExtractedCamera, &'static ExtractedView, &'static ViewTarget, &'static ViewDepthStencilTexture, Option<&'static SkyboxPipelineId>, Option<&'static SkyboxBindGroup>, &'static ViewUniformOffset, Option<&'static MainPassResolutionOverride>);

/// What Bevy's `main_opaque_pass_3d` and `main_transparent_pass_3d` draw, in the same order.
#[allow(clippy::too_many_arguments)]
fn draw(world: &World, view: ViewQuery<Seen>, one: Res<OnePass>, solid: Res<ViewBinnedRenderPhases<Opaque3d>>, masked: Res<ViewBinnedRenderPhases<AlphaMask3d>>, clear: Res<ViewSortedRenderPhases<Transparent3d>>, pipelines: Res<PipelineCache>, mut ctx: RenderContext) {
    let entity = view.entity();
    let (camera, extracted, target, depth, sky, sky_group, offset, size) = view.into_inner();
    let id = &extracted.retained_view_entity;
    let (Some(own), Some(solid), Some(masked)) = (one.views.get(&entity), solid.get(id), masked.get(id)) else { return };
    // Bevy's picture counts as started from here on: the next pass on it does not clear it.
    let bevy = target.get_color_attachment();
    let smooth = bevy.resolve_target.is_some();
    let color = match (&own.color, bevy.ops.load) {
        (Some(t), LoadOp::Clear(c)) => RenderPassColorAttachment { view: &t.default_view, ops: Operations { load: LoadOp::Clear(c), store: StoreOp::Discard }, ..bevy },
        (_, load) => RenderPassColorAttachment { ops: Operations { load, store: if smooth { StoreOp::Discard } else { StoreOp::Store } }, ..bevy },
    };
    let depth = match &own.depth {
        Some((t, far)) => RenderPassDepthStencilAttachment { view: &t.default_view, depth_ops: Some(Operations { load: LoadOp::Clear(*far), store: StoreOp::Discard }), stencil_ops: None },
        None => depth.get_attachment(if own.keep { StoreOp::Store } else { StoreOp::Discard }),
    };
    let times = ctx.diagnostic_recorder();
    let times = times.as_deref();
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("forja_one_pass"), color_attachments: &[Some(color)], depth_stencil_attachment: Some(depth), timestamp_writes: None, occlusion_query_set: None, multiview_mask: None,
    });
    let span = times.pass_span(&mut pass, "main_opaque_pass_3d");
    if let Some(v) = Viewport::from_viewport_and_override(camera.viewport.as_ref(), size) { pass.set_camera_viewport(&v); }
    if !solid.is_empty() && let Err(e) = solid.render(&mut pass, world, entity) { error!("the solid objects were not drawn: {e:?}"); }
    if !masked.is_empty() && let Err(e) = masked.render(&mut pass, world, entity) { error!("the objects with cut-out images were not drawn: {e:?}"); }
    if let (Some(sky), Some(SkyboxBindGroup(group))) = (sky, sky_group) && let Some(pipeline) = pipelines.get_render_pipeline(sky.0) {
        pass.set_render_pipeline(pipeline);
        pass.set_bind_group(0, &group.0, &[offset.offset, group.1]);
        pass.draw(0..3, 0..1);
    }
    span.end(&mut pass);
    let Some(clear) = clear.get(id).filter(|p| !p.items.is_empty()) else { return };
    let span = times.pass_span(&mut pass, "main_transparent_pass_3d");
    if let Err(e) = clear.render(&mut pass, world, entity) { error!("the see-through objects were not drawn: {e:?}"); }
    span.end(&mut pass);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::camera::Camera3dDepthTextureUsage;

    #[test]
    fn the_depth_stays_in_the_card_only_when_nobody_else_uses_it() {
        let camera = Camera3d::default();
        assert_eq!((own_depth(false, &camera), own_depth(true, &camera)), (Some(0.0), None), "the pass before the colors already wrote it");
        let read = Camera3d { depth_texture_usages: Camera3dDepthTextureUsage::from(TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING), ..default() };
        assert_eq!((own_depth(false, &read), kept(&read), kept(&camera)), (None, true, false), "the fog reads it later");
        assert_eq!(own_depth(false, &Camera3d { depth_load_op: Camera3dDepthLoadOp::Load, ..default() }), None, "it goes on from another camera");
    }
}
