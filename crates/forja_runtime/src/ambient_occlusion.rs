//! Soft shade in corners and where things touch (ambient occlusion): `visual.ambient_occlusion` on the camera.
//!
//! How (medium and high):
//! - After the solid objects and before the glass and the see-through ones, the depth of the picture tells how closed each
//!   point is. At half the size, a first pass copies the distance of each point (`distances`), the next one makes a few
//!   readings of that small copy around each point (`shade`), and another removes the grain without crossing the edge of
//!   an object (`soften`). The depth itself is big, and on high it has 4 samples per pixel: it is read once per point.
//! - The last pass multiplies the picture (`darken`): it works with MSAA and with every material, project shaders and
//!   terrain included. The physical fog comes later and covers the shade; with the linear one, the shade fades with it.
//!
//! LEVE: without `ambient_occlusion`, on low, or on the Web, nothing of this runs.
use crate::*;
use bevy::{
    camera::Camera3dDepthTextureUsage,
    core_pipeline::{Core3dSystems, FullscreenShader, core_3d::{main_opaque_pass_3d, main_transparent_pass_3d}, schedule::Core3d},
    pbr::main_transmissive_pass_3d,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        camera::ExtractedCamera,
        extract_component::{ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin, UniformComponentPlugin},
        render_resource::{
            BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, BlendComponent, BlendFactor, BlendOperation, BlendState,
            CachedRenderPipelineId, ColorTargetState, ColorWrites, Extent3d, FragmentState, LoadOp, MultisampleState, Operations, PipelineCache,
            RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, Sampler, SamplerBindingType, SamplerDescriptor, ShaderStages,
            ShaderType, StoreOp, TextureAspect, TextureDescriptor, TextureDimension, TextureFormat, TextureSampleType, TextureUsages, TextureView, TextureViewDescriptor,
            binding_types::{sampler, texture_2d, texture_depth_2d, texture_depth_2d_multisampled, uniform_buffer},
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::{CachedTexture, TextureCache},
        view::{ExtractedView, ViewDepthStencilTexture, ViewTarget},
    },
    shader::{Shader, ShaderDefVal},
};
use forja_core::Quality;

/// How far the shade reaches without `ambient_occlusion_radius`, in meters.
const RADIUS: f32 = 0.5;

/// What the passes need, per camera (a uniform).
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, ShaderType, ExtractComponent)]
#[extract_app(RenderApp)]
pub struct AmbientOcclusion {
    /// xy: where the top left corner of the picture is, 1 meter in front of the camera; zw: size of the picture there
    pub lens: Vec4,
    /// x: strength; y: radius in meters; z: zoom of the camera; w: 1 = perspective, 0 = orthographic
    pub params: Vec4,
    /// x: readings around each point; y: how far apart in depth two pixels of the same surface can be; z: start of the
    /// linear fog; w: 1 / its length (0 = no fog)
    pub more: Vec4,
    /// xy: the depth times x plus y grows in a straight line over a flat surface: 1 / distance in perspective, the distance
    /// in an orthographic picture
    pub line: Vec4,
}

const SHADER: Handle<Shader> = bevy::asset::uuid_handle!("8d5f0e7b-2c64-4b19-a3d8-90e1c7f45b36");
/// Distance of each point, in meters. 16 bits are not enough: flat ground would turn into steps.
const FAR: TextureFormat = TextureFormat::R32Float;
/// r: how open the point is; g: its depth.
const HALF: TextureFormat = TextureFormat::Rg16Float;
/// The passes, in order.
const PASSES: [&str; 4] = ["distances", "shade", "soften", "darken"];

pub fn plugin(app: &mut App) {
    if let Some(mut s) = app.world_mut().get_resource_mut::<Assets<Shader>>() { let _ = s.insert(SHADER.id(), Shader::from_wesl(include_str!("ambient_occlusion.wesl"), "forja/ambient_occlusion.wesl")); }
    app.add_plugins((ExtractComponentPlugin::<AmbientOcclusion>::default(), UniformComponentPlugin::<AmbientOcclusion>::default()))
        .add_systems(PostUpdate, follow.after(bevy::camera::CameraUpdateSystems));
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render.add_systems(RenderStartup, init)
        .add_systems(Render, prepare.in_set(RenderSystems::PrepareResources))
        .add_systems(Core3d, pass.in_set(Core3dSystems::MainPass).after(main_opaque_pass_3d).before(main_transmissive_pass_3d).before(main_transparent_pass_3d));
}

/// Puts (or removes) the shade on a camera. Called by `visual::camera`.
pub fn camera(w: &mut EntityWorldMut, strength: Option<f32>, radius: Option<f32>, q: Quality) {
    w.remove::<AmbientOcclusion>();
    let strength = strength.filter(|s| s.is_finite()).unwrap_or(0.0).min(1.0);
    // The Web goes without it: in WebGL2 a shader cannot read the depth of the picture this way (naga refuses to convert it).
    if strength <= 0.0 || q == Quality::Low || cfg!(target_arch = "wasm32") { return; }
    let radius = radius.filter(|r| *r > 0.0).unwrap_or(RADIUS).clamp(0.01, 50.0);
    w.insert(AmbientOcclusion { params: Vec4::new(strength, radius, 1.0, 1.0), more: Vec4::X * if q == Quality::High { 12.0 } else { 8.0 }, ..default() });
    // The passes read the depth of the main drawing.
    if let Some(mut c) = w.get_mut::<Camera3d>() {
        let u: TextureUsages = c.depth_texture_usages.into();
        c.depth_texture_usages = Camera3dDepthTextureUsage::from(u | TextureUsages::TEXTURE_BINDING);
    }
}

/// The lens and the linear fog of the camera, which change while the game runs (zoom, size of the screen, style).
fn follow(mut cams: Query<(&Camera, &mut AmbientOcclusion, Option<&DistanceFog>)>) {
    for (cam, mut a, fog) in &mut cams {
        let matrix = cam.clip_from_view();
        let (lens, line, perspective) = optics(matrix);
        // Perspective: 2.5% of the distance. Orthographic: a part of the radius, in meters.
        let apart = if perspective { 0.025 } else { 0.2 * a.params.y };
        let (start, per_meter) = match fog.map(|f| &f.falloff) { Some(FogFalloff::Linear { start, end }) => (*start, 1.0 / (end - start).max(0.01)), _ => (0.0, 0.0) };
        let new = AmbientOcclusion {
            lens, line,
            params: Vec4::new(a.params.x, a.params.y, matrix.y_axis.y, if perspective { 1.0 } else { 0.0 }),
            more: Vec4::new(a.more.x, apart, start, per_meter),
        };
        a.set_if_neq(new);
    }
}

/// `lens` and `line` of a camera matrix, and whether it is a perspective. From the corners of the picture, so a shifted
/// lens works too.
pub(crate) fn optics(clip_from_view: Mat4) -> (Vec4, Vec4, bool) {
    let (back, perspective) = (clip_from_view.inverse(), clip_from_view.w_axis.w != 1.0);
    let corner = |x: f32, y: f32| { let v = back.project_point3(vec3(x, y, 0.5)); if perspective { v.xy() / -v.z } else { v.xy() } };
    let (first, last) = (corner(-1.0, 1.0), corner(1.0, -1.0));
    let (m, n) = (clip_from_view.z_axis.z, clip_from_view.w_axis.z);
    let (times, plus) = if perspective { (1.0 / n, m / n) } else { (-1.0 / m, n / m) };
    (vec4(first.x, first.y, last.x - first.x, last.y - first.y), vec4(times, plus, 0.0, 0.0), perspective)
}

#[derive(Resource)]
struct Pipe { layouts: [BindGroupLayoutDescriptor; 2], nearest: Sampler }

/// Half-size images and pipelines (`PASSES`) of one camera.
#[derive(Component)]
struct Work { far: CachedTexture, raw: CachedTexture, soft: CachedTexture, ids: [CachedRenderPipelineId; 4], msaa: bool }

fn init(mut cmd: Commands, device: Res<RenderDevice>) {
    cmd.insert_resource(Pipe { nearest: device.create_sampler(&SamplerDescriptor::default()), layouts: [false, true].map(|msaa| BindGroupLayoutDescriptor::new("forja_ambient_occlusion_layout", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (
        uniform_buffer::<AmbientOcclusion>(true),
        if msaa { texture_depth_2d_multisampled() } else { texture_depth_2d() },
        texture_2d(TextureSampleType::Float { filterable: false }),
        sampler(SamplerBindingType::NonFiltering),
    )))) });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn prepare(mut cmd: Commands, cache: Res<PipelineCache>, pipe: Option<Res<Pipe>>, fullscreen: Res<FullscreenShader>, device: Res<RenderDevice>, mut textures: ResMut<TextureCache>,
    views: Query<(Entity, &ExtractedCamera, &ExtractedView, &Msaa), With<AmbientOcclusion>>, mut made: Local<HashMap<(TextureFormat, u32), [CachedRenderPipelineId; 4]>>) {
    let Some(pipe) = pipe else { return };
    for (e, cam, view, msaa) in &views {
        // A camera over part of the screen goes without it: the passes work on the whole image.
        let Some(size) = cam.physical_target_size.filter(|_| cam.viewport.is_none()) else { cmd.entity(e).remove::<Work>(); continue };
        let (format, samples) = (view.target_format, msaa.samples());
        let ids = *made.entry((format, samples)).or_insert_with(|| PASSES.map(|entry| {
            let last = entry == "darken";
            let defs: Vec<ShaderDefVal> = if samples > 1 { vec!["MSAA".into()] } else { vec![] };
            // The picture times the shade; its alpha stays.
            let times = BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::Src, operation: BlendOperation::Add };
            cache.queue_render_pipeline(RenderPipelineDescriptor {
                label: Some(format!("forja_ambient_occlusion_{entry}").into()),
                layout: vec![pipe.layouts[(samples > 1) as usize].clone()],
                vertex: fullscreen.to_vertex_state(),
                multisample: MultisampleState { count: if last { samples } else { 1 }, ..default() },
                fragment: Some(FragmentState { shader: SHADER, shader_defs: defs, entry_point: Some(entry.into()), targets: vec![Some(if last {
                    ColorTargetState { format, blend: Some(BlendState { color: times, alpha: times }), write_mask: ColorWrites::COLOR }
                } else {
                    ColorTargetState { format: if entry == "distances" { FAR } else { HALF }, blend: None, write_mask: ColorWrites::ALL }
                })], ..default() }),
                ..default()
            })
        }));
        let mut half = |label, format| textures.get(&device, TextureDescriptor {
            label: Some(label), size: Extent3d { width: size.x.div_ceil(2), height: size.y.div_ceil(2), depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1,
            dimension: TextureDimension::D2, format, usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING, view_formats: &[],
        });
        let (far, raw, soft) = (half("forja_ambient_occlusion_far", FAR), half("forja_ambient_occlusion_raw", HALF), half("forja_ambient_occlusion_soft", HALF));
        cmd.entity(e).insert(Work { far, raw, soft, ids, msaa: samples > 1 });
    }
}

#[allow(clippy::type_complexity)]
fn pass(view: ViewQuery<(&ViewTarget, &ViewDepthStencilTexture, &DynamicUniformIndex<AmbientOcclusion>, &Work, &AmbientOcclusion)>, cache: Res<PipelineCache>, pipe: Res<Pipe>,
    uniforms: Res<ComponentUniforms<AmbientOcclusion>>, device: Res<RenderDevice>, mut ctx: RenderContext) {
    let (target, depth, index, work, _) = view.into_inner();
    let [Some(distances), Some(shade), Some(soften), Some(darken)] = work.ids.map(|id| cache.get_render_pipeline(id)) else { return };
    let Some(binding) = uniforms.uniforms().binding() else { return };
    let depth_view = depth.texture().create_view(&TextureViewDescriptor { aspect: TextureAspect::DepthOnly, ..default() });
    let layout = cache.get_bind_group_layout(&pipe.layouts[work.msaa as usize]);
    let group = |half: &TextureView| device.create_bind_group("forja_ambient_occlusion", &layout, &BindGroupEntries::sequential((binding.clone(), &depth_view, half, &pipe.nearest)));
    let (far, raw, soft) = (&work.far.default_view, &work.raw.default_view, &work.soft.default_view);
    let half = |view| RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(default()), store: StoreOp::Store } };
    // `distances` reads no small image: it gets one that the next passes fill.
    for (label, pipeline, reads, out) in [("forja_ambient_occlusion_distances", distances, raw, half(far)), ("forja_ambient_occlusion_shade", shade, far, half(raw)),
        ("forja_ambient_occlusion_soften", soften, raw, half(soft)), ("forja_ambient_occlusion_darken", darken, soft, target.get_color_attachment())] {
        let mut rp = ctx.command_encoder().begin_render_pass(&RenderPassDescriptor { label: Some(label), color_attachments: &[Some(out)], ..default() });
        rp.set_pipeline(pipeline);
        rp.set_bind_group(0, &group(reads), &[index.index()]);
        rp.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the shader does with `lens` and `line`: from a point of the picture and its depth back to the point itself.
    #[test]
    fn the_shader_finds_each_point_again() {
        use bevy::camera::{CameraProjection, SubCameraView};
        let wide = PerspectiveProjection { fov: 1.0, aspect_ratio: 0.45, near: 0.1, ..default() };
        let shifted = SubCameraView { full_size: uvec2(1080, 2400), offset: vec2(150.0, -300.0), size: uvec2(1080, 2400) };
        let flat = OrthographicProjection { near: 0.0, far: 1000.0, area: Rect::new(-4.0, -5.0, 4.5, 6.0), ..OrthographicProjection::default_3d() };
        for (name, matrix) in [("perspective", wide.get_clip_from_view()), ("shifted", wide.get_clip_from_view_for_sub(&shifted)), ("orthographic", flat.get_clip_from_view())] {
            let (lens, line, perspective) = optics(matrix);
            assert_eq!(perspective, name != "orthographic");
            for at in [vec3(0.2, -0.4, -1.0), vec3(-1.5, 2.0, -9.0), vec3(3.0, 4.0, -80.0)] {
                let clip = matrix.project_point3(at);
                let s = clip.z * line.x + line.y;
                let dist = if perspective { 1.0 / s } else { s };
                let way = lens.xy() + vec2(clip.x * 0.5 + 0.5, 0.5 - clip.y * 0.5) * lens.zw();
                let back = (way * if perspective { dist } else { 1.0 }).extend(-dist);
                assert!((back - at).length() < 1e-3 * at.length(), "{name}: {at} turned into {back}");
            }
        }
    }

    #[test]
    fn it_only_exists_when_asked_for() {
        let mut w = World::new();
        let e = w.spawn(Camera3d::default()).id();
        let mut set = |strength, radius, q| {
            camera(&mut w.entity_mut(e), strength, radius, q);
            w.get::<AmbientOcclusion>(e).map(|a| (a.params.x, a.params.y, a.more.x))
        };
        assert_eq!(set(None, None, Quality::High), None);
        assert_eq!(set(Some(0.0), Some(1.0), Quality::High), None);
        assert_eq!(set(Some(f32::NAN), None, Quality::High), None);
        assert_eq!(set(Some(0.5), None, Quality::Low), None);
        assert_eq!(set(Some(0.5), None, Quality::Medium), Some((0.5, RADIUS, 8.0)));
        assert_eq!(set(Some(7.0), Some(2.0), Quality::High), Some((1.0, 2.0, 12.0)));
        // Turned off again: nothing stays behind.
        assert_eq!(set(None, Some(2.0), Quality::High), None);
    }
}
