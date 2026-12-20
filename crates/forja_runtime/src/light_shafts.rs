//! Light shafts (`light_shafts` in the scene's settings): the sun lights the air, and what is in its way leaves a shade in it.
//! Its light comes in rays through windows, between the leaves and under the clouds.
//!
//! How (medium and high):
//! - `march` follows the way of each pixel in a picture of a quarter of the size on each side, and asks the sun's shadow map
//!   at a few places of it if the sun gets there. Each pixel starts at another place, so few steps are enough.
//! - `soften` puts the 16 starts of each 4 x 4 square together, without mixing near and far things.
//! - `add` brings it to the size of the picture, as far as each pixel is, and adds the light to it. The air sends most of the
//!   light forward: towards the sun the shafts are stronger.
//! - With the physical fog (fog.rs) the air is the fog: as thick as it is, by height, and what is deep in it gives less light.
//!
//! LEVE: without `light_shafts`, on low, on the Web, or without a sun with shadows, nothing of this runs.
use crate::*;
use bevy::{
    camera::{Camera3dDepthTextureUsage, Exposure, Hdr},
    core_pipeline::{Core3dSystems, FullscreenShader, schedule::Core3d},
    light::CascadeShadowConfig,
    pbr::{GpuLights, LightMeta, MAX_CASCADES_PER_LIGHT, MAX_DIRECTIONAL_LIGHTS, MAX_RECT_LIGHTS, ShadowSamplers, ViewLightsUniformOffset, ViewShadowBindings},
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        camera::ExtractedCamera,
        extract_component::{ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin, UniformComponentPlugin},
        render_resource::{
            BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, BlendComponent, BlendFactor, BlendOperation, BlendState, CachedRenderPipelineId, ColorTargetState, ColorWrites, Extent3d,
            FragmentState, LoadOp, Operations, PipelineCache, RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, SamplerBindingType, ShaderStages,
            ShaderType, StoreOp, TextureAspect, TextureDescriptor, TextureDimension, TextureFormat, TextureSampleType, TextureUsages, TextureView, TextureViewDescriptor,
            binding_types::{sampler, texture_2d, texture_2d_array, texture_depth_2d, texture_depth_2d_multisampled, uniform_buffer},
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::{CachedTexture, TextureCache},
        view::{ExtractedView, ViewDepthStencilTexture, ViewTarget},
    },
    shader::{Shader, ShaderDefVal},
};
use forja_core::Quality;

/// How much light each meter of air gives back with `light_shafts` 1 and no fog: a room with dust in the air.
const AIR: f32 = 0.01;
/// The same as in light_shafts.wesl: a pixel of the small picture is this many pixels of the big one, on each side.
const PART: u32 = 4;

/// What the passes need, per camera (a uniform).
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, ShaderType, ExtractComponent)]
#[extract_app(RenderApp)]
pub struct LightShafts {
    world_from_clip: Mat4,
    /// xyz: where the camera is; w: how far the light of the air is counted
    eye: Vec4,
    /// xyz: where it looks; w: its exposure
    forward: Vec4,
    /// x: how much light each meter of air gives back; y: height where the air is full; z: 1 / thickness above it; w: steps
    air: Vec4,
    /// x: how much each meter of fog hides; y: where the fog starts; zw: size of the small picture (the render side fills it)
    fog: Vec4,
}

/// The scene's settings for one camera.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Settings { strength: f32, density: f32, height: Option<f32>, thickness: f32, start: f32, steps: f32 }

const SHADER: Handle<Shader> = bevy::asset::uuid_handle!("c25f80d3-4b7e-4a19-8e6c-915d3fa7b042");
/// r: light of the air; g: how long the way of the pixel is.
const SMALL: TextureFormat = TextureFormat::Rg16Float;
const PASSES: [&str; 3] = ["march", "soften", "add"];
/// The light goes on top of the picture.
const ADD: BlendComponent = BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Add };

pub fn plugin(app: &mut App) {
    if let Some(mut s) = app.world_mut().get_resource_mut::<Assets<Shader>>() { let _ = s.insert(SHADER.id(), Shader::from_wesl(include_str!("light_shafts.wesl"), "forja/light_shafts.wesl")); }
    app.add_plugins((ExtractComponentPlugin::<LightShafts>::default(), UniformComponentPlugin::<LightShafts>::default()))
        .add_systems(PostUpdate, follow.after(bevy::camera::CameraUpdateSystems).after(TransformSystems::Propagate).run_if(any_with_component::<Settings>));
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render.add_systems(RenderStartup, init)
        .add_systems(Render, (sizes.in_set(RenderSystems::PrepareViews), prepare.in_set(RenderSystems::PrepareResources)))
        // Over the fog, and before what finishes the picture: the light of the air glows and gets the blur as the rest.
        .add_systems(Core3d, pass.after(Core3dSystems::MainPass).after(fog::pass).before(motion_blur::pass).before(auto_exposure::pass).before(Core3dSystems::EarlyPostProcess).before(Core3dSystems::PostProcess));
}

/// Puts (or removes) it on a camera, by the scene's settings and the quality. Called by `visual::camera`.
pub fn camera(w: &mut EntityWorldMut, s: &core::SceneSettings, q: Quality) {
    w.remove::<(Settings, LightShafts)>();
    let strength = if s.light_shafts.is_finite() { s.light_shafts.min(1.0) } else { 0.0 };
    // The Web goes without it: in WebGL2 a shader cannot read the depth of the picture this way.
    if strength <= 0.0 || q == Quality::Low || cfg!(target_arch = "wasm32") { return; }
    let density = if s.fog_density > 0.0 { s.fog_density } else if s.fog_height.is_some() { 0.05 } else { 0.0 };
    let steps = if q == Quality::High { 20.0 } else { 12.0 };
    // The light is added before the colors are brought to what the screen can show.
    w.insert((Settings { strength, density, height: s.fog_height, thickness: s.fog_thickness.max(0.1), start: if density > 0.0 { s.fog_start.unwrap_or(0.0).max(0.0) } else { 0.0 }, steps }, Hdr));
    if let Some(mut c) = w.get_mut::<Camera3d>() {
        let u: TextureUsages = c.depth_texture_usages.into();
        c.depth_texture_usages = Camera3dDepthTextureUsage::from(u | TextureUsages::TEXTURE_BINDING);
    }
}

/// Where the camera is and how it sees, every frame. Without a sun that makes shadows, the passes do not run.
#[allow(clippy::type_complexity)]
fn follow(mut cmd: Commands, cams: Query<(Entity, &Camera, &GlobalTransform, &Settings, Option<&Exposure>, Has<LightShafts>)>, suns: Query<(&DirectionalLight, &CascadeShadowConfig)>) {
    let far = suns.iter().filter(|(l, _)| l.shadow_maps_enabled && l.illuminance > 0.0).filter_map(|(_, c)| c.bounds.last()).copied().reduce(f32::max);
    for (e, cam, g, s, exposure, on) in &cams {
        let Some(far) = far else { if on { cmd.entity(e).try_remove::<LightShafts>(); } continue };
        cmd.entity(e).try_insert(LightShafts {
            world_from_clip: g.to_matrix() * cam.clip_from_view().inverse(),
            eye: g.translation().extend(far),
            forward: g.forward().extend(exposure.copied().unwrap_or_default().exposure()),
            air: vec4(s.strength * s.density.max(AIR), s.height.unwrap_or(0.0), s.height.map_or(0.0, |_| 1.0 / s.thickness), s.steps),
            fog: vec4(s.density, s.start, 1.0, 1.0),
        });
    }
}

#[derive(Resource)]
struct Pipe { layouts: [[BindGroupLayoutDescriptor; 3]; 2] }

/// The small pictures and the pipelines (`PASSES`) of one camera.
#[derive(Component)]
struct Work { raw: CachedTexture, soft: CachedTexture, ids: [CachedRenderPipelineId; 3], msaa: bool }

fn init(mut cmd: Commands) {
    let layout = |pass: &str, msaa: bool| {
        let depth = if msaa { texture_depth_2d_multisampled() } else { texture_depth_2d() };
        let small = texture_2d(TextureSampleType::Float { filterable: false });
        let (own, lights) = (uniform_buffer::<LightShafts>(true), uniform_buffer::<GpuLights>(true));
        let both = ShaderStages::FRAGMENT;
        let entries = match pass {
            "march" => BindGroupLayoutEntries::with_indices(both, ((0, own), (1, lights), (2, texture_2d_array(TextureSampleType::Depth)), (3, sampler(SamplerBindingType::Comparison)), (4, depth))).to_vec(),
            "soften" => BindGroupLayoutEntries::with_indices(both, ((0, own), (5, small))).to_vec(),
            _ => BindGroupLayoutEntries::with_indices(both, ((0, own), (1, lights), (4, depth), (5, small))).to_vec(),
        };
        BindGroupLayoutDescriptor::new(format!("forja_light_shafts_{pass}_layout"), &entries)
    };
    cmd.insert_resource(Pipe { layouts: [false, true].map(|msaa| PASSES.map(|p| layout(p, msaa))) });
}

/// The size of the small picture, before the numbers go to the card.
fn small(size: UVec2) -> UVec2 { size.map(|s| s.div_ceil(PART).max(1)) }
fn sizes(mut cams: Query<(&ExtractedCamera, &mut LightShafts)>) {
    for (cam, mut s) in &mut cams {
        let size = small(cam.physical_target_size.unwrap_or(UVec2::ONE));
        (s.fog.z, s.fog.w) = (size.x as f32, size.y as f32);
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn prepare(mut cmd: Commands, cache: Res<PipelineCache>, pipe: Option<Res<Pipe>>, fullscreen: Res<FullscreenShader>, device: Res<RenderDevice>, mut textures: ResMut<TextureCache>,
    views: Query<(Entity, &ExtractedCamera, &ExtractedView, &Msaa), With<LightShafts>>, mut made: Local<HashMap<(TextureFormat, bool), [CachedRenderPipelineId; 3]>>) {
    let Some(pipe) = pipe else { return };
    for (e, cam, view, msaa) in &views {
        // A camera over part of the screen goes without it: the passes work on the whole image.
        let Some(size) = cam.physical_target_size.filter(|_| cam.viewport.is_none()) else { cmd.entity(e).remove::<Work>(); continue };
        let msaa = msaa.samples() > 1;
        let ids = *made.entry((view.target_format, msaa)).or_insert_with(|| std::array::from_fn(|i| {
            let last = PASSES[i] == "add";
            // Sizes of the lists of lights, as Bevy writes them.
            let mut defs: Vec<_> = [("MAX_DIRECTIONAL_LIGHTS", MAX_DIRECTIONAL_LIGHTS), ("MAX_CASCADES_PER_LIGHT", MAX_CASCADES_PER_LIGHT), ("MAX_RECT_LIGHTS", MAX_RECT_LIGHTS)].map(|(n, v)| ShaderDefVal::UInt(n.into(), v as u32)).into();
            if msaa { defs.push("MSAA".into()); }
            let blend = last.then_some(BlendState { color: ADD, alpha: ADD });
            cache.queue_render_pipeline(RenderPipelineDescriptor {
                label: Some(format!("forja_light_shafts_{}", PASSES[i]).into()),
                layout: vec![pipe.layouts[msaa as usize][i].clone()],
                vertex: fullscreen.to_vertex_state(),
                fragment: Some(FragmentState { shader: SHADER, shader_defs: defs, entry_point: Some(PASSES[i].into()),
                    targets: vec![Some(ColorTargetState { format: if last { view.target_format } else { SMALL }, blend, write_mask: if last { ColorWrites::COLOR } else { ColorWrites::ALL } })], ..default() }),
                ..default()
            })
        }));
        let size = small(size);
        let mut image = |label| textures.get(&device, TextureDescriptor {
            label: Some(label), size: Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1,
            dimension: TextureDimension::D2, format: SMALL, usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING, view_formats: &[],
        });
        let (raw, soft) = (image("forja_light_shafts_raw"), image("forja_light_shafts_soft"));
        cmd.entity(e).insert(Work { raw, soft, ids, msaa });
    }
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn pass(view: ViewQuery<(&ViewTarget, &ViewDepthStencilTexture, &DynamicUniformIndex<LightShafts>, &ViewLightsUniformOffset, &ViewShadowBindings, &Work)>, cache: Res<PipelineCache>, pipe: Res<Pipe>,
    uniforms: Res<ComponentUniforms<LightShafts>>, lights: Res<LightMeta>, samplers: Res<ShadowSamplers>, device: Res<RenderDevice>, mut ctx: RenderContext) {
    let (target, depth, index, sun, shadows, work) = view.into_inner();
    let [Some(march), Some(soften), Some(add)] = work.ids.map(|id| cache.get_render_pipeline(id)) else { return };
    let (Some(own), Some(lights)) = (uniforms.uniforms().binding(), lights.view_gpu_lights.binding()) else { return };
    let depth = depth.texture().create_view(&TextureViewDescriptor { aspect: TextureAspect::DepthOnly, ..default() });
    let layout = |i: usize| cache.get_bind_group_layout(&pipe.layouts[work.msaa as usize][i]);
    let (raw, soft) = (&work.raw.default_view, &work.soft.default_view);
    let groups = [
        device.create_bind_group("forja_light_shafts_march", &layout(0), &BindGroupEntries::with_indices((
            (0, own.clone()), (1, lights.clone()), (2, &shadows.directional_light_depth_texture_view), (3, &samplers.directional_light_comparison_sampler), (4, &depth)))),
        device.create_bind_group("forja_light_shafts_soften", &layout(1), &BindGroupEntries::with_indices(((0, own.clone()), (5, raw)))),
        device.create_bind_group("forja_light_shafts_add", &layout(2), &BindGroupEntries::with_indices(((0, own), (1, lights), (4, &depth), (5, soft)))),
    ];
    let offsets: [&[u32]; 3] = [&[index.index(), sun.offset], &[index.index()], &[index.index(), sun.offset]];
    let outs: [(&str, &TextureView, LoadOp<_>); 3] = [("forja_light_shafts_march", raw, LoadOp::Clear(default())), ("forja_light_shafts_soften", soft, LoadOp::Clear(default())), ("forja_light_shafts_add", target.main_texture_view(), LoadOp::Load)];
    for (i, (pipeline, (label, out, load))) in [march, soften, add].into_iter().zip(outs).enumerate() {
        let mut rp = ctx.command_encoder().begin_render_pass(&RenderPassDescriptor { label: Some(label), color_attachments: &[Some(RenderPassColorAttachment {
            view: out, depth_slice: None, resolve_target: None, ops: Operations { load, store: StoreOp::Store } })], ..default() });
        rp.set_pipeline(pipeline);
        rp.set_bind_group(0, &groups[i], offsets[i]);
        rp.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_only_exists_with_the_setting_and_a_sun_with_shadows() {
        let mut app = App::new();
        app.add_systems(Update, follow);
        let w = app.world_mut();
        let e = w.spawn((Camera3d::default(), Camera::default(), GlobalTransform::from_xyz(1.0, 2.0, 3.0))).id();
        let set = |w: &mut World, strength: f32, q| {
            camera(&mut w.entity_mut(e), &core::SceneSettings { light_shafts: strength, fog_density: 0.02, fog_height: Some(5.0), ..default() }, q);
            w.get::<Settings>(e).copied()
        };
        for (strength, q) in [(0.0, Quality::High), (-1.0, Quality::High), (f32::NAN, Quality::High), (1.0, Quality::Low)] { assert_eq!(set(w, strength, q), None, "{strength} {q:?}"); }
        assert!(w.get::<Hdr>(e).is_none());
        assert_eq!(set(w, 3.0, Quality::Medium).map(|s| (s.strength, s.steps)), Some((1.0, 12.0)));
        assert!(w.get::<Hdr>(e).is_some(), "the light is added before the colors are cut to what the screen shows");
        app.update();
        assert!(app.world().get::<LightShafts>(e).is_none(), "no sun");
        let sun = app.world_mut().spawn((DirectionalLight { illuminance: 10_000.0, shadow_maps_enabled: false, ..default() }, CascadeShadowConfig { bounds: vec![8.0, 45.0], overlap_proportion: 0.2, minimum_distance: 0.1 })).id();
        app.update();
        assert!(app.world().get::<LightShafts>(e).is_none(), "a sun without shadows");
        app.world_mut().get_mut::<DirectionalLight>(sun).unwrap().shadow_maps_enabled = true;
        app.update();
        let s = *app.world().get::<LightShafts>(e).unwrap();
        assert_eq!((s.eye, s.air.x, s.air.y, s.fog.x), (vec4(1.0, 2.0, 3.0, 45.0), 0.02, 5.0, 0.02), "{s:?}");
        app.world_mut().despawn(sun);
        app.update();
        assert!(app.world().get::<LightShafts>(e).is_none(), "the sun left");
    }

    #[test]
    fn the_small_picture_is_a_quarter_on_each_side() {
        assert_eq!([uvec2(1920, 1080), uvec2(1080, 2401), uvec2(1, 3)].map(small), [uvec2(480, 270), uvec2(270, 601), uvec2(1, 1)]);
    }
}
