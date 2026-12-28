//! The 3D drawn smaller than the screen and enlarged with clean edges (`visual.render_scale` on the camera,
//! `set_render_scale` in a script, or by itself, auto_scale.rs). The screens (UI) stay at full
//! resolution.
//!
//! How:
//! - For the graphics card, the camera's screen is smaller (`shrink`): all its images (color, depth, MSAA) are created at
//!   that size, and lamps, glass, fog, glow, color and edge smoothing work on them without knowing. Less work and memory.
//! - One last pass writes the enlarged image on the real screen and draws the UI over it (`show`). It takes the place of
//!   Bevy's two last passes (the UI one and the copy to the screen), so there is no full-size image in between.
//! - Textures keep their detail: the mip bias follows the scale.
//! - With `ui_blend: "gamma"` that pass writes gamma numbers on an image, and a second one brings them to the screen.
//! - A camera that smooths over time (temporal.rs) goes through here too, also with its full size: what is on the screen is
//!   the mix of its last frames, instead of the enlarged image.
//!
//! LEVE: without a scale, or with 1, nothing of this runs.
use crate::{auto_scale::Between, motion::Motion, temporal::{self, Temporal}, *};
use bevy::{
    camera::CameraOutputMode,
    core_pipeline::{FullscreenShader, schedule::Core3d, upscaling::upscaling},
    diagnostic::FrameCount,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        camera::{ExtractedCamera, MipBias},
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        render_phase::ViewSortedRenderPhases,
        render_resource::{
            BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId, ColorTargetState, ColorWrites, Extent3d,
            FilterMode, FragmentState, LoadOp, Operations, PipelineCache, RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor,
            Sampler, SamplerBindingType, SamplerDescriptor, ShaderStages, StoreOp, TextureDescriptor, TextureDimension, TextureFormat,
            TextureSampleType, TextureUsages, TextureView, binding_types::{sampler, texture_2d},
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::{CachedTexture, TextureCache},
        view::{ExtractedView, RetainedViewEntity, ViewDepthStencilTexture, ViewTarget},
    },
    shader::Shader,
    ui_render::{TransparentUi, UiCameraView, UiViewTarget, ui_pass},
};
use std::collections::HashSet;

/// Smallest part of the screen's resolution the 3D is drawn at.
pub const LEAST: f32 = 0.25;

/// On the camera: part of the screen's resolution its 3D is drawn at. Only exists below 1.
#[derive(Component, Clone, Copy, Debug, PartialEq, ExtractComponent)]
#[extract_app(RenderApp)]
pub struct RenderScale(pub f32);

/// The scale the game picked on this device (`set_render_scale`); it goes over the camera's and stays between scenes.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Picked(pub Option<f32>);

const SHADER: Handle<Shader> = bevy::asset::uuid_handle!("c1f0a7d3-52be-4a86-9e1d-7b4d0c63f2a5");
/// Image with the gamma numbers of `ui_blend: "gamma"`.
const GAMMA: TextureFormat = TextureFormat::Rgba8Unorm;

pub fn plugin(app: &mut App) {
    if let Some(mut s) = app.world_mut().get_resource_mut::<Assets<Shader>>() { let _ = s.insert(SHADER.id(), Shader::from_wesl(include_str!("render_scale.wesl"), "forja/render_scale.wesl")); }
    app.init_resource::<Picked>().add_plugins(ExtractComponentPlugin::<RenderScale>::default());
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render.init_resource::<Small>()
        .add_systems(RenderStartup, init)
        .add_systems(Render, (
            shrink.after(RenderSystems::ExtractCommands).before(RenderSystems::CreateViews),
            aim.after(RenderSystems::PrepareViews).before(RenderSystems::Queue),
            steady.after(RenderSystems::Queue).before(RenderSystems::Prepare),
        ))
        .add_systems(Core3d, show.after(ui_pass).before(upscaling));
}

/// The scale that applies to a camera: the one picked on the device, then the camera's. 1 = full resolution.
pub fn of(world: &World, camera: Option<f32>) -> f32 {
    world.get_resource::<Picked>().and_then(|p| p.0).or(camera).filter(|s| s.is_finite()).unwrap_or(1.0).clamp(LEAST, 1.0)
}

/// The scale of a camera by its `visual`. With `render_scale_min` it follows the graphics card from there up (auto_scale.rs),
/// a phone does it also without, and the one picked on the device never changes by itself. Called by `visual::camera`.
pub fn camera(world: &mut World, e: Entity, visual: Option<&core::Visual>) {
    let most = of(world, visual.and_then(|v| v.render_scale));
    let picked = world.get_resource::<Picked>().is_some_and(|p| p.0.is_some());
    let least = visual.and_then(|v| v.render_scale_min).or_else(|| world.get_resource::<auto_scale::Follow>()?.usual);
    let range = least.filter(|l| !picked && *l < most).map(|l| Between { least: l.max(LEAST), most });
    let mut w = world.entity_mut(e);
    match range { Some(r) => { w.insert(r); } None => { w.remove::<Between>(); } }
    let scale = range.map_or(most, |r| auto_scale::now(world, &r));
    put(world, e, scale);
}
/// Puts (or removes) the scale on a camera, as it is drawn from now on.
pub(crate) fn put(world: &mut World, e: Entity, scale: f32) {
    let Ok(mut w) = world.get_entity_mut(e) else { return };
    w.remove::<(RenderScale, MipBias)>();
    // The textures are read as if the image had its full size, otherwise they lose detail twice. Smoothing over time sees
    // more than one sample per pixel, and can show a little more.
    let bias = scale.log2() - if w.contains::<Temporal>() { 0.5 } else { 0.0 };
    if scale < 1.0 { w.insert(RenderScale(scale)); }
    if bias < 0.0 { w.insert(MipBias(bias)); }
    if let Some(s) = world.get_resource::<script::Scripts>() { s.shared.lock().unwrap().render_scale = Some(scale); }
}

/// `set_render_scale`: 0 goes back to the camera's.
pub fn set(world: &mut World, scale: f32) {
    let new = Picked((scale > 0.0).then_some(scale.clamp(LEAST, 1.0)));
    if world.get_resource::<Picked>() == Some(&new) { return; }
    world.insert_resource(new);
    let cams: Vec<(Entity, Option<core::Visual>)> = world.query::<(Entity, &Obj)>().iter(world).filter(|(_, o)| o.def.components.camera.is_some())
        .map(|(e, o)| (e, o.def.components.visual.clone())).collect();
    for (e, own) in cams { camera(world, e, own.as_ref()); }
}

/// Size of the smaller image, in pixels. None = it is the full one.
fn small(full: UVec2, scale: f32) -> Option<UVec2> {
    let s = (full.as_vec2() * scale).round().as_uvec2().max(UVec2::ONE);
    (s.x < full.x || s.y < full.y).then_some(s)
}

/// The smaller cameras of this frame (render world).
#[derive(Resource, Default)]
pub(crate) struct Small {
    cams: Vec<One>,
    /// What `show` draws for each one. Empty while its pass is not compiled: Bevy stretches the small image, UI included.
    show: HashMap<Entity, Show>,
}
/// A camera, the full size of its screen, the one it draws at, and where it looks at inside each pixel (temporal.rs).
struct One { camera: Entity, full: UVec2, size: UVec2, shake: Option<Vec2> }
struct Show { enlarge: CachedRenderPipelineId, temporal: Option<temporal::Work>, ui: Option<(Entity, RetainedViewEntity)>, gamma: Option<(CachedTexture, CachedRenderPipelineId)> }

impl Small {
    /// This camera's UI and last pass are done here.
    pub(crate) fn shows(&self, camera: Entity) -> bool { self.show.contains_key(&camera) }
    /// How far the lens of this camera was moved aside in this frame, from -1 to 1 on each side of the picture.
    pub(crate) fn aside(&self, camera: Entity) -> Vec2 {
        self.cams.iter().find(|c| c.camera == camera).and_then(|c| Some(temporal::moved(c.shake?, c.size))).unwrap_or_default()
    }
}

#[derive(Resource)]
struct Pipe { layout: BindGroupLayoutDescriptor, smooth: Sampler }

fn init(mut cmd: Commands, device: Res<RenderDevice>) {
    cmd.insert_resource(Pipe {
        layout: BindGroupLayoutDescriptor::new("forja_render_scale_layout", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (
            texture_2d(TextureSampleType::Float { filterable: true }),
            sampler(SamplerBindingType::Filtering),
        ))),
        smooth: device.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..default() }),
    });
}

/// From here on this frame, the camera's screen is the small one. A camera over part of the screen, or that shares the
/// screen with another one, keeps its size: Bevy gives the same images to both.
#[allow(clippy::type_complexity)]
fn shrink(mut now: ResMut<Small>, frame: Res<FrameCount>, mut cams: Query<(Entity, &mut ExtractedCamera, &mut ExtractedView, Option<&RenderScale>, Has<Temporal>)>) {
    now.cams.clear();
    now.show.clear();
    if cams.iter().all(|c| c.3.is_none() && !c.4) { return; }
    let screens: Vec<_> = cams.iter().map(|c| c.1.target.clone()).collect();
    for (e, mut cam, mut view, scale, temporal) in &mut cams {
        let alone = cam.viewport.is_none() && screens.iter().filter(|t| **t == cam.target).count() == 1;
        let Some(full) = cam.physical_target_size.filter(|_| alone) else { continue };
        let less = scale.and_then(|s| small(full, s.0));
        if less.is_none() && !temporal { continue; }
        let size = less.unwrap_or(full);
        if less.is_some() {
            cam.physical_target_size = less;
            cam.physical_viewport_size = less;
            view.viewport = UVec4::new(0, 0, size.x, size.y);
        }
        let shake = temporal.then(|| temporal::shake(frame.0, full, size));
        if let Some(s) = shake { view.clip_from_view = temporal::aside(view.clip_from_view, s, size); }
        now.cams.push(One { camera: e, full, size, shake });
    }
}

/// Bevy's two last passes step aside for the smaller cameras: the UI takes the screen's format (its pipelines are picked
/// right after this) and has no camera to draw on, and the copy to the screen is skipped.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn aim(mut now: ResMut<Small>, mut cams: Query<(&mut ExtractedCamera, &ViewTarget, Option<&UiCameraView>, Option<&Temporal>, Option<&Motion>)>, mut uis: Query<(&mut ExtractedView, &mut UiViewTarget)>,
    mut cache: ResMut<PipelineCache>, pipe: Option<Res<Pipe>>, fullscreen: Res<FullscreenShader>, gamma: Option<Res<ui_blend::UiGamma>>, device: Res<RenderDevice>,
    mut textures: ResMut<TextureCache>, mut kit: temporal::Kit, mut made: Local<HashMap<(Pass, TextureFormat), CachedRenderPipelineId>>) {
    let Some(pipe) = pipe else { return };
    let Small { cams: list, show } = &mut *now;
    kit.start(|e| list.iter().any(|c| c.camera == e && c.shake.is_some()));
    for One { camera: e, full, size, shake } in list.iter() {
        let (e, full) = (*e, *full);
        let Ok((mut cam, target, ui, temporal, motion)) = cams.get_mut(e) else { continue };
        let Some(screen) = target.out_texture_view_format() else { continue };
        let format = if gamma.is_some() { GAMMA } else { screen };
        let mut ready = |pass: Pass, format: TextureFormat| {
            let id = match made.get(&(pass, format)) {
                Some(id) => *id,
                None => {
                    let (vertex, gamma) = (fullscreen.to_vertex_state(), format == GAMMA);
                    let id = match pass {
                        Pass::Gather => kit.pipeline(&mut cache, vertex, None, false)?,
                        Pass::Finish => kit.pipeline(&mut cache, vertex, Some(format), gamma)?,
                        Pass::Enlarge | Pass::ToLinear => cache.queue_render_pipeline(RenderPipelineDescriptor {
                            label: Some("forja_render_scale".into()),
                            layout: vec![pipe.layout.clone()],
                            vertex,
                            fragment: Some(FragmentState {
                                shader: if pass == Pass::Enlarge { SHADER } else { ui_blend::SHADER },
                                shader_defs: if pass == Pass::Enlarge && gamma { vec!["TO_GAMMA".into()] } else { vec![] },
                                entry_point: Some(if pass == Pass::Enlarge { "enlarge" } else { "to_linear" }.into()),
                                targets: vec![Some(ColorTargetState { format, blend: None, write_mask: ColorWrites::ALL })],
                                ..default()
                            }),
                            ..default()
                        }),
                    };
                    made.insert((pass, format), id);
                    id
                }
            };
            // A small shader: waiting for it once is better than some frames with a blurred UI.
            cache.block_on_render_pipeline(id);
            cache.get_render_pipeline(id).map(|_| id)
        };
        let (first, mix) = match shake {
            Some(_) => (Pass::Finish, ready(Pass::Gather, screen)),
            None => (Pass::Enlarge, None),
        };
        if shake.is_some() && mix.is_none() { continue; }
        let Some(enlarge) = ready(first, format) else { continue };
        let gamma = if gamma.is_some() {
            let Some(finish) = ready(Pass::ToLinear, screen) else { continue };
            let image = textures.get(&device, TextureDescriptor {
                label: Some("forja_render_scale_gamma"), size: Extent3d { width: full.x, height: full.y, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1,
                dimension: TextureDimension::D2, format: GAMMA, usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING, view_formats: &[],
            });
            Some((image, finish))
        } else { None };
        let ui = ui.and_then(|ui| {
            let (mut view, mut to) = uis.get_mut(ui.0).ok()?;
            view.target_format = format;
            to.0 = Entity::PLACEHOLDER;
            Some((ui.0, view.retained_view_entity))
        });
        cam.output_mode = CameraOutputMode::Skip;
        let temporal = mix.zip(*shake).zip(temporal).map(|((mix, shake), temporal)| kit.work(temporal::Cam { entity: e, full, size: *size, shake, motion, temporal }, mix));
        show.insert(e, Show { enlarge, temporal, ui, gamma });
    }
    kit.end();
}

/// The passes that end up on the screen: the small image enlarged or the mix of the last frames (and what makes it), and the
/// gamma numbers brought to the screen.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Pass { Enlarge, Gather, Finish, ToLinear }

/// The frame that turns the scale on or off waits for the UI's pipelines of the new format: an options menu that changes
/// it must not blink.
fn steady(now: Res<Small>, cams: Query<(Entity, &UiCameraView)>, views: Query<&ExtractedView>, phases: Res<ViewSortedRenderPhases<TransparentUi>>,
    mut cache: ResMut<PipelineCache>, mut before: Local<HashSet<Entity>>) {
    for (e, ui) in &cams {
        let on = now.shows(e);
        if before.contains(&e) == on { continue; }
        if on { before.insert(e); } else { before.remove(&e); }
        let Some(phase) = views.get(ui.0).ok().and_then(|v| phases.get(&v.retained_view_entity)) else { continue };
        for item in phase.items.values() { cache.block_on_render_pipeline(item.pipeline); }
    }
}

/// The last pass of a smaller camera: its finished image, enlarged, on the real screen, and the UI over it.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show(world: &World, view: ViewQuery<(&ViewTarget, Option<&ViewDepthStencilTexture>, Option<&motion::Objects>)>, now: Res<Small>, phases: Res<ViewSortedRenderPhases<TransparentUi>>, cache: Res<PipelineCache>,
    pipe: Option<Res<Pipe>>, (frames, smooth, still): (Res<temporal::Frames>, Option<Res<temporal::Pipe>>, Option<Res<motion::Pipe>>), mut ctx: RenderContext) {
    let (Some(s), Some(pipe)) = (now.show.get(&view.entity()), pipe) else { return };
    let (target, depth, objects) = view.into_inner();
    let (Some(enlarge), Some(screen)) = (cache.get_render_pipeline(s.enlarge), target.out_texture_color_attachment(Some(LinearRgba::BLACK))) else { return };
    let device = ctx.render_device().clone();
    let group = |image: &TextureView| device.create_bind_group("forja_render_scale", &cache.get_bind_group_layout(&pipe.layout), &BindGroupEntries::sequential((image, &pipe.smooth)));
    let full = s.gamma.as_ref().map(|g| group(&g.0.default_view));
    let (small, at) = match &s.temporal {
        Some(work) => {
            let (Some(depth), Some(smooth), Some(still)) = (depth, smooth, still) else { return };
            let reads = temporal::Reads { picture: target.main_texture_view(), depth, objects: objects.map_or(&still.nothing, |o| &o.image.default_view) };
            let Some((group, at)) = temporal::gather(work, reads, &mut ctx, &cache, &smooth, &frames) else { return };
            (group, vec![at])
        }
        None => (group(target.main_texture_view()), vec![]),
    };
    let (first, last) = match &s.gamma {
        Some((image, _)) => (RenderPassColorAttachment { view: &image.default_view, depth_slice: None, resolve_target: None,
            ops: Operations { load: LoadOp::Clear(LinearRgba::BLACK.into()), store: StoreOp::Store } }, Some(screen)),
        None => (screen, None),
    };
    {
        let mut rp = ctx.begin_tracked_render_pass(RenderPassDescriptor { label: Some("forja_render_scale"), color_attachments: &[Some(first)], ..default() });
        rp.set_render_pipeline(enlarge);
        rp.set_bind_group(0, &small, &at);
        rp.draw(0..3, 0..1);
        if let Some((ui, id)) = &s.ui && let Some(phase) = phases.get(id) && let Err(e) = phase.render(&mut rp, world, *ui) { error!("the UI was not drawn: {e:?}"); }
    }
    let (Some(last), Some(full), Some(finish)) = (last, full, s.gamma.as_ref().and_then(|g| cache.get_render_pipeline(g.1))) else { return };
    let mut rp = ctx.begin_tracked_render_pass(RenderPassDescriptor { label: Some("forja_render_scale_to_linear"), color_attachments: &[Some(last)], ..default() });
    rp.set_render_pipeline(finish);
    rp.set_bind_group(0, &full, &[]);
    rp.draw(0..3, 0..1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_small_image_follows_the_scale() {
        let phone = UVec2::new(1080, 2400);
        assert_eq!(small(phone, 0.75), Some(UVec2::new(810, 1800)));
        assert_eq!(small(phone, 1.0), None);
        // So close to 1 that no pixel is saved: nothing runs.
        assert_eq!(small(UVec2::new(100, 100), 0.999), None);
        assert_eq!(small(UVec2::new(1, 1), 0.25), None);
    }

    /// The device's pick goes over the camera's, 0 gives the camera's back, and out of range values are held.
    #[test]
    fn the_device_pick_goes_first() {
        let mut w = World::new();
        assert_eq!(of(&w, None), 1.0);
        assert_eq!(of(&w, Some(0.8)), 0.8);
        w.insert_resource(Picked(Some(0.5)));
        assert_eq!(of(&w, Some(0.8)), 0.5);
        w.insert_resource(Picked(None));
        assert_eq!(of(&w, Some(0.8)), 0.8);
        assert_eq!((of(&w, Some(0.01)), of(&w, Some(3.0)), of(&w, Some(f32::NAN))), (LEAST, 1.0, 1.0));
    }

    /// Two cameras on the same screen keep the full size (Bevy gives them the same images); one alone gets the small one.
    #[test]
    fn only_a_camera_alone_on_its_screen_shrinks() {
        use bevy::camera::NormalizedRenderTarget;
        let cam = |order: isize| (ExtractedCamera {
            target: Some(NormalizedRenderTarget::None { width: 200, height: 100 }), physical_viewport_size: Some(UVec2::new(200, 100)), physical_target_size: Some(UVec2::new(200, 100)),
            viewport: None, schedule: bevy::ecs::schedule::ScheduleLabel::intern(&Core3d), order, output_mode: default(), msaa_writeback: default(), clear_color: default(),
            sorted_camera_index_for_target: 0, exposure: 1.0, hdr: false,
        }, ExtractedView {
            retained_view_entity: RetainedViewEntity::new(Entity::PLACEHOLDER.into(), None, 0), clip_from_view: Mat4::IDENTITY, world_from_view: default(), clip_from_world: None,
            target_format: GAMMA, viewport: UVec4::new(0, 0, 200, 100), color_grading: default(), invert_culling: false,
        }, RenderScale(0.5));
        let mut w = World::new();
        w.init_resource::<Small>();
        w.init_resource::<FrameCount>();
        let here = |w: &World| w.resource::<Small>().cams.iter().map(|c| (c.camera, c.full, c.size, c.shake.is_some())).collect::<Vec<_>>();
        let a = w.spawn(cam(0)).id();
        w.run_system_cached(shrink).unwrap();
        assert_eq!((w.get::<ExtractedCamera>(a).unwrap().physical_target_size, w.get::<ExtractedView>(a).unwrap().viewport), (Some(UVec2::new(100, 50)), UVec4::new(0, 0, 100, 50)));
        assert_eq!(here(&w), [(a, UVec2::new(200, 100), UVec2::new(100, 50), false)]);
        // Smoothing over time goes through here with its full size too, and only then the lens moves.
        assert_eq!(w.get::<ExtractedView>(a).unwrap().clip_from_view, Mat4::IDENTITY);
        w.entity_mut(a).remove::<RenderScale>().insert((cam(0).0, cam(0).1, Temporal { sharpen: 0.0 }));
        w.run_system_cached(shrink).unwrap();
        assert_eq!(here(&w), [(a, UVec2::new(200, 100), UVec2::new(200, 100), true)]);
        assert_ne!(w.get::<ExtractedView>(a).unwrap().clip_from_view, Mat4::IDENTITY);
        w.entity_mut(a).remove::<Temporal>();
        // The next frame arrives from the game at full size again, now with a second camera.
        w.entity_mut(a).insert(cam(0));
        let b = w.spawn(cam(1)).id();
        w.run_system_cached(shrink).unwrap();
        for e in [a, b] { assert_eq!(w.get::<ExtractedCamera>(e).unwrap().physical_target_size, Some(UVec2::new(200, 100))); }
        assert!(w.resource::<Small>().cams.is_empty());
    }
}
