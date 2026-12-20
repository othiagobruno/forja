//! Motion blur: what moves fast leaves a trail, as on a real camera (`visual.motion_blur` on the camera).
//!
//! How (medium and high):
//! - motion.rs tells how far each pixel went since the last frame: by the camera (its depth) and by the objects that moved.
//!   The length of the trail is how long the shutter stays open, in time: the same at 30 and at 120 frames per second.
//! - One pass over the finished 3D picture, before the glow. The picture is split in squares; the fastest thing of each one
//!   and of the squares around it is known first (three small passes), so a car leaves its trail over the road too, not only
//!   inside its own outline. Where nothing moves around, a pixel costs one reading.
//! - What is still in front of a moving thing stays sharp, and so does what goes along with the camera.
//!
//! LEVE: without `motion_blur`, on low, on the Web or in the editor's scene nothing of this exists. When neither the camera
//! nor an object moves, no pass runs.
use crate::{motion::Motion, *};
use bevy::{
    core_pipeline::{Core3dSystems, FullscreenShader, schedule::Core3d},
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        camera::ExtractedCamera,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        render_resource::{
            BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId, ColorTargetState, ColorWrites, DynamicUniformBuffer, Extent3d,
            FilterMode, FragmentState, LoadOp, Operations, PipelineCache, RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, Sampler,
            SamplerBindingType, SamplerDescriptor, ShaderStages, ShaderType, StoreOp, TextureAspect, TextureDescriptor, TextureDimension, TextureFormat,
            TextureSampleType, TextureUsages, TextureView, TextureViewDescriptor,
            binding_types::{sampler, texture_2d, texture_depth_2d, texture_depth_2d_multisampled, uniform_buffer},
        },
        renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery},
        texture::{CachedTexture, TextureCache},
        view::{ExtractedView, ViewDepthStencilTexture, ViewTarget},
    },
    shader::{Shader, ShaderDefVal},
};
use forja_core::Quality;

/// How long the shutter stays open with `motion_blur` 1, in seconds.
const SHUTTER: f32 = 1.0 / 30.0;
/// The longest trail, in parts of the smaller side of the picture.
const LONGEST: f32 = 0.08;

/// On the camera: how long the shutter stays open, 0 to 1 (1 = `SHUTTER`).
#[derive(Component, Clone, Copy, Debug, PartialEq, ExtractComponent)]
#[extract_app(RenderApp)]
pub struct MotionBlur { pub amount: f32, pub readings: f32 }

/// What the passes need (a uniform).
#[derive(Clone, Copy, Debug, Default, ShaderType)]
pub(crate) struct Blur { before_from_now: Mat4, size: Vec4, params: Vec4, line: Vec4, more: Vec4 }

const SHADER: Handle<Shader> = bevy::asset::uuid_handle!("b24f6d81-0e9c-4a57-8f13-c5a7e2d06b94");
/// The fastest way of each square.
const SQUARES: TextureFormat = TextureFormat::Rgba16Float;
/// The passes, in order.
const PASSES: [&str; 4] = ["cells", "longest", "around", "smear"];

pub fn plugin(app: &mut App) {
    if let Some(mut s) = app.world_mut().get_resource_mut::<Assets<Shader>>() { let _ = s.insert(SHADER.id(), Shader::from_wesl(include_str!("motion_blur.wesl"), "forja/motion_blur.wesl")); }
    app.add_plugins(ExtractComponentPlugin::<MotionBlur>::default());
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render.init_resource::<Uniforms>()
        .add_systems(RenderStartup, init)
        .add_systems(Render, prepare.in_set(RenderSystems::PrepareResourcesFlush))
        // After the fog, which goes with the things it covers, and before the glow of the lights, which gets their trail.
        .add_systems(Core3d, pass.after(motion::pass).after(fog::pass).before(Core3dSystems::EarlyPostProcess).before(Core3dSystems::PostProcess));
}

/// Puts (or removes) the blur on a camera and tells whether it is there. Called by `visual::camera`.
pub fn camera(w: &mut EntityWorldMut, amount: Option<f32>, q: Quality) -> bool {
    w.remove::<MotionBlur>();
    let amount = amount.filter(|a| a.is_finite()).unwrap_or(0.0).min(1.0);
    // The Web goes without it: in WebGL2 a shader cannot read the depth of the picture this way. In the editor's scene it
    // would only get in the way of who looks around.
    if amount <= 0.0 || q == Quality::Low || cfg!(target_arch = "wasm32") || w.world().contains_resource::<EditMode>() { return false; }
    w.insert(MotionBlur { amount, readings: if q == Quality::High { 16.0 } else { 9.0 } });
    true
}

#[derive(Resource)]
pub(crate) struct Pipe { layouts: [BindGroupLayoutDescriptor; 2], linear: Sampler }
#[derive(Resource, Default)]
pub(crate) struct Uniforms(DynamicUniformBuffer<Blur>);

/// One camera in a frame that has something to blur.
#[derive(Component)]
pub(crate) struct Work { cells: CachedTexture, squares: CachedTexture, around: CachedTexture, ids: [CachedRenderPipelineId; 4], msaa: bool, offset: u32 }

fn init(mut cmd: Commands, device: Res<RenderDevice>) {
    cmd.insert_resource(Pipe {
        linear: device.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..default() }),
        layouts: [false, true].map(|msaa| BindGroupLayoutDescriptor::new("forja_motion_blur_layout", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (
            uniform_buffer::<Blur>(true),
            if msaa { texture_depth_2d_multisampled() } else { texture_depth_2d() },
            texture_2d(TextureSampleType::Float { filterable: false }),
            texture_2d(TextureSampleType::Float { filterable: false }),
            texture_2d(TextureSampleType::Float { filterable: true }),
            sampler(SamplerBindingType::Filtering),
        )))),
    });
}

/// The numbers of the passes. None = nothing to blur: the camera stands still and no object moved, or there is no last frame.
fn numbers(b: &MotionBlur, m: &Motion, size: UVec2, objects: bool, frame: u32) -> Option<Blur> {
    let before_from_now = m.before_from_now()?;
    let pixels = size.as_vec2();
    let times = b.amount * SHUTTER / m.seconds.max(1e-4);
    // Does the camera alone move a pixel? Looked at in the corners and in the middle, far away and half a meter from it.
    let lens = m.lens()?;
    let perspective = lens.w_axis.w != 1.0;
    let close = if perspective { (lens.w_axis.z * 2.0).min(1.0) } else { 1.0 };
    let turned = || [(0.0, 0.0), (-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].into_iter().flat_map(|(x, y)| [vec3(x, y, 0.0), vec3(x, y, close)])
        .any(|p| ((before_from_now.project_point3(p) - p).xy() * 0.5 * pixels).length() * times > 0.25);
    if !objects && !turned() { return None; }
    let most = (LONGEST * pixels.min_element()).max(4.0);
    // As in ambient_occlusion.rs, but growing towards the camera in both kinds of picture.
    let (_, line, _) = ambient_occlusion::optics(lens);
    let line = if perspective { vec4(line.x, line.y, 0.02, 1e-6) } else { vec4(-line.x, -line.y, 0.0, 0.1) };
    Some(Blur {
        before_from_now, size: pixels.extend(1.0 / pixels.x).extend(1.0 / pixels.y),
        params: vec4(times, most, (most * 0.125).ceil() * 4.0, b.readings), line,
        more: Vec4::X * 5.588238 * (frame % 64) as f32,
    })
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn prepare(mut cmd: Commands, cache: Res<PipelineCache>, pipe: Option<Res<Pipe>>, fullscreen: Res<FullscreenShader>, (device, queue): (Res<RenderDevice>, Res<RenderQueue>), mut textures: ResMut<TextureCache>,
    views: Query<(Entity, &ExtractedCamera, &ExtractedView, &Msaa, &MotionBlur, &Motion, Has<motion::Objects>)>, mut uniforms: ResMut<Uniforms>,
    mut made: Local<HashMap<(TextureFormat, bool), [CachedRenderPipelineId; 4]>>, mut frame: Local<u32>) {
    let Some(pipe) = pipe else { return };
    if views.is_empty() { return; }
    *frame = frame.wrapping_add(1);
    uniforms.0.clear();
    for (e, cam, view, msaa, b, m, objects) in &views {
        let (format, msaa) = (view.target_format, msaa.samples() > 1);
        // Asked for before the first movement, so the first trail does not wait for the shader.
        let ids = *made.entry((format, msaa)).or_insert_with(|| PASSES.map(|entry| {
            let defs: Vec<ShaderDefVal> = if msaa { vec!["MSAA".into()] } else { vec![] };
            cache.queue_render_pipeline(RenderPipelineDescriptor {
                label: Some(format!("forja_motion_blur_{entry}").into()),
                layout: vec![pipe.layouts[msaa as usize].clone()],
                vertex: fullscreen.to_vertex_state(),
                fragment: Some(FragmentState { shader: SHADER, shader_defs: defs, entry_point: Some(entry.into()),
                    targets: vec![Some(ColorTargetState { format: if entry == "smear" { format } else { SQUARES }, blend: None, write_mask: ColorWrites::ALL })], ..default() }),
                ..default()
            })
        }));
        // A camera over part of the screen goes without it: the passes work on the whole image.
        let size = cam.physical_target_size.filter(|_| cam.viewport.is_none());
        let Some((size, n)) = size.and_then(|s| Some((s, numbers(b, m, s, objects, *frame)?))) else { cmd.entity(e).remove::<Work>(); continue };
        let side = n.params.z as u32;
        let mut image = |label, side: u32| {
            let grid = size.map(|s| s.div_ceil(side));
            textures.get(&device, TextureDescriptor {
                label: Some(label), size: Extent3d { width: grid.x, height: grid.y, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1,
                dimension: TextureDimension::D2, format: SQUARES, usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING, view_formats: &[],
            })
        };
        let (cells, squares, around) = (image("forja_motion_blur_cells", side / 4), image("forja_motion_blur_squares", side), image("forja_motion_blur_around", side));
        cmd.entity(e).insert(Work { cells, squares, around, ids, msaa, offset: uniforms.0.push(&n) });
    }
    uniforms.0.write_buffer(&device, &queue);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn pass(view: ViewQuery<(&ViewTarget, &ViewDepthStencilTexture, &Work, Option<&motion::Objects>)>, cache: Res<PipelineCache>, pipe: Res<Pipe>, still: Res<motion::Pipe>,
    uniforms: Res<Uniforms>, device: Res<RenderDevice>, mut ctx: RenderContext) {
    let (target, depth, work, objects) = view.into_inner();
    let [Some(cells), Some(longest), Some(around), Some(smear)] = work.ids.map(|id| cache.get_render_pipeline(id)) else { return };
    let Some(binding) = uniforms.0.binding() else { return };
    let depth_view = depth.texture().create_view(&TextureViewDescriptor { aspect: TextureAspect::DepthOnly, ..default() });
    let objects = objects.map_or(&still.nothing, |o| &o.image.default_view);
    let layout = cache.get_bind_group_layout(&pipe.layouts[work.msaa as usize]);
    let post = target.post_process_write();
    let group = |squares: &TextureView| device.create_bind_group("forja_motion_blur", &layout, &BindGroupEntries::sequential((binding.clone(), &depth_view, objects, squares, post.source, &pipe.linear)));
    let [first, second, third] = [&work.cells, &work.squares, &work.around].map(|t| &t.default_view);
    // `cells` reads no squares: it gets an image that a later pass fills.
    for (label, pipeline, reads, out) in [("forja_motion_blur_cells", cells, third, first), ("forja_motion_blur_longest", longest, first, second),
        ("forja_motion_blur_around", around, second, third), ("forja_motion_blur_smear", smear, third, post.destination)] {
        let mut rp = ctx.command_encoder().begin_render_pass(&RenderPassDescriptor { label: Some(label), color_attachments: &[Some(RenderPassColorAttachment {
            view: out, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(default()), store: StoreOp::Store } })], ..default() });
        rp.set_pipeline(pipeline);
        rp.set_bind_group(0, &group(reads), &[work.offset]);
        rp.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_only_exists_when_asked_for() {
        let mut w = World::new();
        let e = w.spawn(Camera3d::default()).id();
        let set = |w: &mut World, amount, q| {
            camera(&mut w.entity_mut(e), amount, q);
            w.get::<MotionBlur>(e).map(|b| (b.amount, b.readings))
        };
        assert_eq!(set(&mut w, None, Quality::High), None);
        assert_eq!(set(&mut w, Some(0.0), Quality::High), None);
        assert_eq!(set(&mut w, Some(-1.0), Quality::High), None);
        assert_eq!(set(&mut w, Some(f32::NAN), Quality::High), None);
        assert_eq!(set(&mut w, Some(0.5), Quality::Low), None);
        assert_eq!(set(&mut w, Some(0.5), Quality::Medium), Some((0.5, 9.0)));
        assert_eq!(set(&mut w, Some(3.0), Quality::High), Some((1.0, 16.0)));
        assert_eq!(set(&mut w, None, Quality::High), None);
        // Who builds the scene in the editor looks around without a trail.
        w.insert_resource(EditMode);
        assert_eq!(set(&mut w, Some(0.5), Quality::High), None);
    }

    /// The trail has the length of the shutter's time at any frame rate, and nothing runs while everything stands still.
    #[test]
    fn the_trail_follows_the_time_and_not_the_frames() {
        let size = uvec2(1280, 720);
        let blur = MotionBlur { amount: 0.5, readings: 16.0 };
        let at = |x: f32, seconds| motion::went(Transform::default(), Transform::from_xyz(x, 0.0, 0.0), seconds);
        // Half a shutter (1/60 s) is the whole way of a frame at 60 per second and half of it at 30.
        assert!((numbers(&blur, &at(0.1, 1.0 / 60.0), size, false, 1).unwrap().params.x - 1.0).abs() < 1e-3);
        assert!((numbers(&blur, &at(0.1, 1.0 / 30.0), size, false, 1).unwrap().params.x - 0.5).abs() < 1e-3);
        assert!(numbers(&blur, &at(0.0, 1.0 / 60.0), size, false, 1).is_none(), "nothing moves");
        assert!(numbers(&blur, &at(0.0, 1.0 / 60.0), size, true, 1).is_some(), "the camera stands still and an object moves");
        assert!(numbers(&blur, &Motion::default(), size, true, 1).is_none(), "the first frame");
        // Nothing crosses the whole screen in one trail, and a square is as big as half of the longest one: 4 whole cells.
        let n = numbers(&blur, &at(0.1, 1.0 / 60.0), size, false, 1).unwrap();
        assert_eq!((n.params.y, n.params.z), (LONGEST * 720.0, 32.0));
        for size in [uvec2(1, 1), uvec2(320, 180), uvec2(1080, 2400), uvec2(3840, 2160)] {
            let n = numbers(&blur, &at(5.0, 1.0 / 60.0), size, false, 1).unwrap().params;
            assert!(n.z >= n.y * 0.5 && n.z < n.y * 0.5 + 4.0 && n.z % 4.0 == 0.0, "{size}: a trail of {} and squares of {}", n.y, n.z);
        }
    }
}
