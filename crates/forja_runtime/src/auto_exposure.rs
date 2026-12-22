//! Auto exposure: the picture gets used to the light of the place, as eyes do (`visual.auto_exposure` on the camera). Out of a
//! dark room, the street is too bright for a moment.
//!
//! How (medium and high):
//! - Before the glow, one small calculation on the graphics card measures the light of 48 x 27 squares of the picture, finds how
//!   bright it is, without the darkest and the brightest parts, and takes the exposure a little closer to it.
//! - That number is copied over the exposure that the camera gives to the pass of the colors (tonemapping), in the same frame
//!   and without leaving the graphics card: the processor never waits to read it.
//! - The first picture of a camera starts already used to its light, and so does a new shot (the camera jumps to another
//!   place). While a scene opens, with its time stopped, things are still arriving: each picture starts again. Time goes by
//!   the game's clock, so it is the same at 30 and at 120 frames per second, and a frame that was not drawn counts too.
//!
//! LEVE: without `auto_exposure`, on low, on the Web or on a graphics card that only draws, nothing of this exists.
use crate::*;
use bevy::{
    camera::Hdr,
    core_pipeline::{Core3dSystems, schedule::Core3d},
    math::Affine3A,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        camera::ExtractedCamera,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        render_resource::{
            BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, Buffer, BufferDescriptor, BufferUsages, CachedComputePipelineId, CachedRenderPipelineId,
            ComputePassDescriptor, ComputePipelineDescriptor, DynamicUniformBuffer, FilterMode, PipelineCache, Sampler, SamplerBindingType, SamplerDescriptor, ShaderStages,
            ShaderType, TextureSampleType,
            binding_types::{sampler, storage_buffer_sized, texture_2d, uniform_buffer},
        },
        renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery},
        view::{ColorGradingUniform, ExtractedView, ViewTarget, ViewUniform, ViewUniformOffset, ViewUniforms},
    },
    shader::Shader,
};
use forja_core::Quality;

/// The light that stays as it is: a picture with this brightness gets no change.
const MIDDLE: f32 = 0.3;
/// The most that it changes, in stops, when the camera does not say.
const LIMIT: f32 = 3.0;
/// Seconds to get used to a brighter place, when the camera does not say. A darker one takes twice that.
const SECONDS: f32 = 1.0;
/// Threads that count together, as in auto_exposure.wesl.
const THREADS: u32 = 128;

/// On the camera that gets used to the light.
#[derive(Component, Clone, Copy, Debug, PartialEq, ExtractComponent)]
#[extract_app(RenderApp)]
pub struct AutoExposure {
    /// How much of the difference is taken back, from 0 to 1.
    pub amount: f32,
    pub limit: f32,
    /// 0 = at once.
    pub seconds: f32,
}

/// What the passes need (a uniform).
#[derive(Clone, Copy, Debug, Default, ShaderType, PartialEq)]
struct Eyes { aim: Vec4, way: Vec4, part: Vec4 }

const SHADER: Handle<Shader> = bevy::asset::uuid_handle!("7e19c4b2-3f60-4d8a-92e5-a4c8d1706f3b");

pub fn plugin(app: &mut App) {
    if let Some(mut s) = app.world_mut().get_resource_mut::<Assets<Shader>>() { let _ = s.insert(SHADER.id(), Shader::from_wesl(include_str!("auto_exposure.wesl"), "forja/auto_exposure.wesl")); }
    app.add_plugins(ExtractComponentPlugin::<AutoExposure>::default());
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render.init_resource::<Past>().init_resource::<Uniforms>()
        .add_systems(RenderStartup, init)
        .add_systems(Render, prepare.in_set(RenderSystems::PrepareResourcesFlush))
        // The whole scene is there, and the glow did not spread yet.
        .add_systems(Core3d, pass.after(Core3dSystems::MainPass).after(fog::pass).after(motion_blur::pass).before(Core3dSystems::EarlyPostProcess).before(Core3dSystems::PostProcess));
}

/// Puts (or removes) it on a camera. Called by `visual::camera`.
pub fn camera(w: &mut EntityWorldMut, v: Option<&core::Visual>, q: Quality) {
    w.remove::<AutoExposure>();
    let within = |n: Option<f32>, usual: f32, most: f32| n.filter(|n| n.is_finite()).unwrap_or(usual).clamp(0.0, most);
    let Some(v) = v else { return };
    let amount = within(v.auto_exposure, 0.0, 1.0);
    // The Web goes without it: there, a number cannot go from a picture to the numbers of the camera this way.
    if amount <= 0.0 || q == Quality::Low || cfg!(target_arch = "wasm32") { return; }
    // The editor's scene only draws when something changes: there the picture is always used to the light.
    let seconds = if w.world().contains_resource::<EditMode>() { 0.0 } else { within(v.auto_exposure_seconds, SECONDS, 60.0) };
    // The light is measured before the colors are brought to what the screen can show.
    w.insert((AutoExposure { amount, limit: within(v.auto_exposure_limit, LIMIT, 8.0), seconds }, Hdr));
}

/// Frames that the pictures need to be done: `least`, or the ones that getting used to the dark takes. A game that stands still
/// only rests after them (idle.rs).
pub fn warm_up(world: &mut World, least: u32) -> u32 {
    let seconds = world.query::<&AutoExposure>().iter(world).map(|a| a.seconds).fold(0.0, f32::max);
    least.max((seconds * 2.0 * 60.0) as u32)
}

#[derive(Resource)]
pub(crate) struct Pipe { layout: BindGroupLayoutDescriptor, linear: Sampler, adapt: CachedComputePipelineId }
#[derive(Resource, Default)]
pub(crate) struct Uniforms(DynamicUniformBuffer<Eyes>);

/// What each camera keeps from one frame to the next.
#[derive(Resource, Default)]
pub(crate) struct Past(HashMap<Entity, Kept>);
struct Kept {
    /// The exposure, one number on the graphics card.
    exposure: Buffer,
    last: Option<Last>,
    offset: u32,
}
/// The last frame of a camera: when it was, when the shot started, the exposure that the camera asked for, where it was and how
/// far it had gone.
#[derive(Clone, Copy)]
struct Last { time: f64, start: f64, base: f32, eye: Affine3A, step: f32 }

fn init(mut cmd: Commands, device: Res<RenderDevice>, cache: Res<PipelineCache>) {
    // A card that only draws goes without it.
    let most = device.limits();
    if most.max_compute_invocations_per_workgroup < THREADS || most.max_storage_buffers_per_shader_stage == 0 { return; }
    let layout = BindGroupLayoutDescriptor::new("forja_auto_exposure_layout", &BindGroupLayoutEntries::sequential(ShaderStages::COMPUTE, (
        uniform_buffer::<Eyes>(true),
        texture_2d(TextureSampleType::Float { filterable: true }),
        sampler(SamplerBindingType::Filtering),
        storage_buffer_sized(false, std::num::NonZero::new(4)),
    )));
    let adapt = cache.queue_compute_pipeline(ComputePipelineDescriptor {
        label: Some("forja_auto_exposure".into()), layout: vec![layout.clone()], shader: SHADER, entry_point: Some("adapt".into()), zero_initialize_workgroup_memory: false, ..default()
    });
    let linear = device.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..default() });
    cmd.insert_resource(Pipe { layout, linear, adapt });
}

/// The numbers of a frame. `base`: the exposure that the camera asks for now and that it asked for on the last frame; `passed`:
/// seconds since then, None = there is no last frame; `part`: what the camera draws of the picture.
fn numbers(a: &AutoExposure, base: (f32, f32), passed: Option<f32>, part: Vec4) -> Eyes {
    // In `seconds`, 95% of the way is done. The dark takes twice as long, as for real eyes.
    let left = |seconds: f32| passed.map_or(0.0, |p| (-3.0 * p.max(0.0) / seconds.max(1e-3)).exp());
    Eyes {
        aim: vec4(a.amount, a.limit, MIDDLE.log2(), base.0),
        way: vec4(base.0 - base.1, left(a.seconds), left(a.seconds * 2.0), if passed.is_some() && a.seconds > 0.0 { 1.0 } else { 0.0 }),
        part,
    }
}
/// The part of the picture, from 0 to 1, that this rectangle (corner and size, in pixels) takes.
fn part(of: UVec4, picture: UVec2) -> Vec4 {
    let (of, side) = (of.as_vec4(), picture.max(UVec2::ONE).as_vec2());
    (of.xy() / side).extend(of.z / side.x).extend(of.w / side.y)
}

#[allow(clippy::too_many_arguments)]
fn prepare(all: Query<(), With<AutoExposure>>, views: Query<(Entity, &AutoExposure, &ExtractedView, &ExtractedCamera)>, mut past: ResMut<Past>, pipe: Option<Res<Pipe>>, mut cache: ResMut<PipelineCache>, mut uniforms: ResMut<Uniforms>, time: Option<Res<Time>>,
    device: Res<RenderDevice>, queue: Res<RenderQueue>) {
    let Some(pipe) = pipe else { return };
    past.0.retain(|e, _| all.contains(*e));
    if views.is_empty() { return; }
    // A small shader: waiting for it once is better than a first picture that is too dark. (Bevy has no function that waits for
    // this kind, but both kinds are in the same list.)
    cache.block_on_render_pipeline(CachedRenderPipelineId::new(pipe.adapt.id()));
    if cache.get_compute_pipeline(pipe.adapt).is_none() { return; }
    let now = time.map_or(0.0, |t| t.elapsed_secs_f64());
    uniforms.0.clear();
    for (e, a, view, cam) in &views {
        let kept = past.0.entry(e).or_insert_with(|| {
            let exposure = device.create_buffer(&BufferDescriptor { label: Some("forja_auto_exposure"), size: 4, usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC, mapped_at_creation: false });
            Kept { exposure, last: None, offset: 0 }
        });
        let base = view.color_grading.global.exposure;
        let part = cam.physical_target_size.map_or(Vec4::new(0.0, 0.0, 1.0, 1.0), |s| part(view.viewport, s));
        let eye = view.world_from_view.affine();
        let (step, cut) = kept.last.map_or((0.0, false), |l| motion::shot(&l.eye, &eye, l.step));
        let start = kept.last.filter(|_| !cut).map_or(now, |l| l.start);
        let last = kept.last.filter(|_| now > start);
        kept.offset = uniforms.0.push(&numbers(a, (base, last.map_or(base, |l| l.base)), last.map(|l| (now - l.time) as f32), part));
        kept.last = Some(Last { time: now, start, base, eye, step });
    }
    uniforms.0.write_buffer(&device, &queue);
}

/// Where the exposure is among the numbers of a camera, in bytes.
fn place() -> u64 { <ViewUniform as ShaderType>::METADATA.offset(13) + <ColorGradingUniform as ShaderType>::METADATA.offset(7) }

pub(crate) fn pass(view: ViewQuery<(&ViewTarget, &ViewUniformOffset), With<AutoExposure>>, past: Res<Past>, pipe: Option<Res<Pipe>>, cache: Res<PipelineCache>, uniforms: Res<Uniforms>, cameras: Res<ViewUniforms>, mut ctx: RenderContext) {
    let (Some(kept), Some(pipe)) = (past.0.get(&view.entity()), pipe) else { return };
    let (Some(adapt), Some(binding), Some(numbers)) = (cache.get_compute_pipeline(pipe.adapt), uniforms.0.binding(), cameras.uniforms.buffer()) else { return };
    let (target, at) = view.into_inner();
    let group = ctx.render_device().create_bind_group("forja_auto_exposure", &cache.get_bind_group_layout(&pipe.layout),
        &BindGroupEntries::sequential((binding, target.main_texture_view(), &pipe.linear, kept.exposure.as_entire_binding())));
    let mut cp = ctx.command_encoder().begin_compute_pass(&ComputePassDescriptor { label: Some("forja_auto_exposure"), timestamp_writes: None });
    cp.set_pipeline(adapt);
    cp.set_bind_group(0, &group, &[kept.offset]);
    cp.dispatch_workgroups(1, 1, 1);
    drop(cp);
    ctx.command_encoder().copy_buffer_to_buffer(&kept.exposure, 0, numbers, at.offset as u64 + place(), 4u64);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No compute pipeline of the engine asks the driver to zero its workgroup memory: on Vulkan without
    /// VK_KHR_zero_initialize_workgroup_memory naga zeroes it with a loop over `WorkgroupSize`, which MoltenVK (the Android
    /// emulator on a Mac) cannot turn into Metal; the device is lost as the game opens. The shader zeroes it itself.
    #[test]
    fn no_compute_pipeline_asks_the_driver_to_zero_workgroup_memory() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let ask = ["zero_initialize_workgroup_memory", ": true"].concat();
        for f in std::fs::read_dir(&dir).unwrap().flatten() {
            let text = std::fs::read_to_string(f.path()).unwrap_or_default();
            assert!(!text.contains(&ask), "{}: zero the workgroup memory in the shader instead", f.path().display());
        }
        let shader = include_str!("auto_exposure.wesl");
        assert!(shader.contains("atomicStore(&all, 0u)") && shader.contains("atomicStore(&steps[me], 0u)"), "the shader zeroes its counts");
    }

    #[test]
    fn it_only_exists_when_asked_for() {
        let mut w = World::new();
        let e = w.spawn(Camera3d::default()).id();
        let set = |w: &mut World, v: Option<core::Visual>, q| {
            camera(&mut w.entity_mut(e), v.as_ref(), q);
            w.get::<AutoExposure>(e).copied()
        };
        let with = |amount: f32| Some(core::Visual { auto_exposure: Some(amount), ..default() });
        for nothing in [None, Some(core::Visual::default()), with(0.0), with(-1.0), with(f32::NAN)] { assert_eq!(set(&mut w, nothing, Quality::High), None); }
        assert!(w.get::<Hdr>(e).is_none());
        assert_eq!(set(&mut w, with(0.5), Quality::Low), None);
        assert_eq!(set(&mut w, with(0.5), Quality::Medium), Some(AutoExposure { amount: 0.5, limit: LIMIT, seconds: SECONDS }));
        assert!(w.get::<Hdr>(e).is_some(), "the light is measured before the colors are cut to what the screen shows");
        let all = core::Visual { auto_exposure: Some(5.0), auto_exposure_limit: Some(1.5), auto_exposure_seconds: Some(0.2), ..default() };
        assert_eq!(set(&mut w, Some(all.clone()), Quality::High), Some(AutoExposure { amount: 1.0, limit: 1.5, seconds: 0.2 }));
        // The editor's scene does not wait, and a game that stands still waits for the dark before it rests.
        assert_eq!(warm_up(&mut w, 3), 24);
        w.insert_resource(EditMode);
        assert_eq!(set(&mut w, Some(all), Quality::High).map(|a| a.seconds), Some(0.0));
        assert_eq!(warm_up(&mut w, 3), 3);
    }

    /// The way that is left is the same for one second in one frame or in sixty, and the dark takes twice as long.
    #[test]
    fn it_follows_the_time_and_not_the_frames() {
        let a = AutoExposure { amount: 0.5, limit: 3.0, seconds: 1.0 };
        let all = part(uvec4(0, 0, 800, 600), uvec2(800, 600));
        let left = |passed: f32| numbers(&a, (0.0, 0.0), Some(passed), all).way;
        assert!((left(1.0).y - left(1.0 / 60.0).y.powi(60)).abs() < 1e-3);
        assert!((left(1.0).y - 0.05).abs() < 0.01 && (left(2.0).z - left(1.0).y).abs() < 1e-5, "{:?}", left(1.0));
        // The first picture, and one that is used to everything at once.
        assert_eq!(numbers(&a, (0.0, 0.0), None, all).way.w, 0.0);
        assert_eq!(numbers(&AutoExposure { seconds: 0.0, ..a }, (0.0, 0.0), Some(0.1), all).way.w, 0.0);
        // What the camera asks for is there at once.
        assert_eq!(numbers(&a, (1.5, 1.0), Some(0.1), all).way.x, 0.5);
        // A camera over the right half of the screen only looks at what it draws.
        assert_eq!((all, part(uvec4(400, 0, 400, 600), uvec2(800, 600))), (vec4(0.0, 0.0, 1.0, 1.0), vec4(0.5, 0.0, 0.5, 1.0)));
    }

    /// The exposure is written over the one of the camera: its place comes from the order of Bevy's numbers.
    #[test]
    fn the_exposure_is_where_bevy_reads_it() {
        use bevy::render::{render_resource::encase::UniformBuffer, view::{ColorGrading, ColorGradingGlobal}};
        let bytes = |exposure: f32| {
            let grading = ColorGrading { global: ColorGradingGlobal { exposure, ..default() }, ..default() };
            let view = ViewUniform {
                clip_from_world: default(), unjittered_clip_from_world: default(), world_from_clip: default(), world_from_view: default(), view_from_world: default(), clip_from_view: default(), view_from_clip: default(),
                world_position: default(), exposure: 0.0, viewport: default(), main_pass_viewport: default(), frustum: default(), lod_view_world_position: default(), color_grading: grading.into(), mip_bias: 0.0, frame_count: 0,
            };
            let mut b = UniformBuffer::new(Vec::<u8>::new());
            b.write(&view).unwrap();
            b.into_inner()
        };
        let (a, b, at) = (bytes(0.0), bytes(123.456), place() as usize);
        assert_eq!(b[at..at + 4], 123.456f32.to_le_bytes());
        assert_eq!((a[..at].to_vec(), a[at + 4..].to_vec()), (b[..at].to_vec(), b[at + 4..].to_vec()), "only the exposure changed");
    }
}
