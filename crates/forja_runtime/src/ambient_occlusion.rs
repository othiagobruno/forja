//! Soft shade in corners and where things touch (ambient occlusion): `visual.ambient_occlusion` on the camera.
//!
//! How (medium and high):
//! - After the solid objects and before the glass and the see-through ones, the depth of the picture tells how closed each
//!   point is. One pass at half the size makes a few readings around each point (`shade`), and a second one removes the
//!   grain without crossing the edge of an object (`soften`).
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
            RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, ShaderStages, ShaderType, StoreOp, TextureAspect,
            TextureDescriptor, TextureDimension, TextureFormat, TextureSampleType, TextureUsages, TextureView, TextureViewDescriptor,
            binding_types::{texture_2d, texture_depth_2d, texture_depth_2d_multisampled, uniform_buffer},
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
    pub view_from_clip: Mat4,
    /// x: strength; y: radius in meters; z: zoom of the camera; w: 1 = perspective, 0 = orthographic
    pub params: Vec4,
    /// x: readings around each point; y: how far apart in depth two pixels of the same surface can be; z: start of the
    /// linear fog; w: 1 / its length (0 = no fog)
    pub more: Vec4,
}

const SHADER: Handle<Shader> = bevy::asset::uuid_handle!("8d5f0e7b-2c64-4b19-a3d8-90e1c7f45b36");
/// r: how open the point is; g: its depth.
const HALF: TextureFormat = TextureFormat::Rg16Float;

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
    w.insert(AmbientOcclusion { view_from_clip: Mat4::IDENTITY, params: Vec4::new(strength, radius, 1.0, 1.0), more: Vec4::X * if q == Quality::High { 12.0 } else { 8.0 } });
    // The passes read the depth of the main drawing.
    if let Some(mut c) = w.get_mut::<Camera3d>() {
        let u: TextureUsages = c.depth_texture_usages.into();
        c.depth_texture_usages = Camera3dDepthTextureUsage::from(u | TextureUsages::TEXTURE_BINDING);
    }
}

/// The lens and the linear fog of the camera, which change while the game runs (zoom, size of the screen, style).
fn follow(mut cams: Query<(&Camera, &mut AmbientOcclusion, Option<&DistanceFog>)>) {
    for (cam, mut a, fog) in &mut cams {
        let lens = cam.clip_from_view();
        let perspective = lens.w_axis.w != 1.0;
        // Perspective: 2.5% of the distance. Orthographic: a part of the radius, in the unit of the depth.
        let apart = if perspective { 0.025 } else { 0.2 * a.params.y * lens.z_axis.z.abs() };
        let (start, per_meter) = match fog.map(|f| &f.falloff) { Some(FogFalloff::Linear { start, end }) => (*start, 1.0 / (end - start).max(0.01)), _ => (0.0, 0.0) };
        let new = AmbientOcclusion {
            view_from_clip: lens.inverse(),
            params: Vec4::new(a.params.x, a.params.y, lens.y_axis.y, if perspective { 1.0 } else { 0.0 }),
            more: Vec4::new(a.more.x, apart, start, per_meter),
        };
        a.set_if_neq(new);
    }
}

#[derive(Resource)]
struct Pipe { layouts: [BindGroupLayoutDescriptor; 2] }

/// Half-size images and pipelines (shade, soften, darken) of one camera.
#[derive(Component)]
struct Work { raw: CachedTexture, soft: CachedTexture, ids: [CachedRenderPipelineId; 3], msaa: bool }

fn init(mut cmd: Commands) {
    cmd.insert_resource(Pipe { layouts: [false, true].map(|msaa| BindGroupLayoutDescriptor::new("forja_ambient_occlusion_layout", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (
        uniform_buffer::<AmbientOcclusion>(true),
        if msaa { texture_depth_2d_multisampled() } else { texture_depth_2d() },
        texture_2d(TextureSampleType::Float { filterable: false }),
    )))) });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn prepare(mut cmd: Commands, cache: Res<PipelineCache>, pipe: Option<Res<Pipe>>, fullscreen: Res<FullscreenShader>, device: Res<RenderDevice>, mut textures: ResMut<TextureCache>,
    views: Query<(Entity, &ExtractedCamera, &ExtractedView, &Msaa), With<AmbientOcclusion>>, mut made: Local<HashMap<(TextureFormat, u32), [CachedRenderPipelineId; 3]>>) {
    let Some(pipe) = pipe else { return };
    for (e, cam, view, msaa) in &views {
        // A camera over part of the screen goes without it: the passes work on the whole image.
        let Some(size) = cam.physical_target_size.filter(|_| cam.viewport.is_none()) else { cmd.entity(e).remove::<Work>(); continue };
        let (format, samples) = (view.target_format, msaa.samples());
        let ids = *made.entry((format, samples)).or_insert_with(|| ["shade", "soften", "darken"].map(|entry| {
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
                    ColorTargetState { format: HALF, blend: None, write_mask: ColorWrites::ALL }
                })], ..default() }),
                ..default()
            })
        }));
        let mut half = |label| textures.get(&device, TextureDescriptor {
            label: Some(label), size: Extent3d { width: size.x.div_ceil(2), height: size.y.div_ceil(2), depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1,
            dimension: TextureDimension::D2, format: HALF, usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING, view_formats: &[],
        });
        let (raw, soft) = (half("forja_ambient_occlusion_raw"), half("forja_ambient_occlusion_soft"));
        cmd.entity(e).insert(Work { raw, soft, ids, msaa: samples > 1 });
    }
}

#[allow(clippy::type_complexity)]
fn pass(view: ViewQuery<(&ViewTarget, &ViewDepthStencilTexture, &DynamicUniformIndex<AmbientOcclusion>, &Work, &AmbientOcclusion)>, cache: Res<PipelineCache>, pipe: Res<Pipe>,
    uniforms: Res<ComponentUniforms<AmbientOcclusion>>, device: Res<RenderDevice>, mut ctx: RenderContext) {
    let (target, depth, index, work, _) = view.into_inner();
    let [Some(shade), Some(soften), Some(darken)] = work.ids.map(|id| cache.get_render_pipeline(id)) else { return };
    let Some(binding) = uniforms.uniforms().binding() else { return };
    let depth_view = depth.texture().create_view(&TextureViewDescriptor { aspect: TextureAspect::DepthOnly, ..default() });
    let layout = cache.get_bind_group_layout(&pipe.layouts[work.msaa as usize]);
    let group = |half: &TextureView| device.create_bind_group("forja_ambient_occlusion", &layout, &BindGroupEntries::sequential((binding.clone(), &depth_view, half)));
    let (raw, soft) = (&work.raw.default_view, &work.soft.default_view);
    let half = |view| RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(default()), store: StoreOp::Store } };
    for (label, pipeline, reads, out) in [("forja_ambient_occlusion_shade", shade, soft, half(raw)), ("forja_ambient_occlusion_soften", soften, raw, half(soft)),
        ("forja_ambient_occlusion_darken", darken, soft, target.get_color_attachment())] {
        let mut rp = ctx.command_encoder().begin_render_pass(&RenderPassDescriptor { label: Some(label), color_attachments: &[Some(out)], ..default() });
        rp.set_pipeline(pipeline);
        rp.set_bind_group(0, &group(reads), &[index.index()]);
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
