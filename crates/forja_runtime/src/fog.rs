//! Physical fog (U5): density per meter, a start distance and fog by height (valley, mist on the ground). The scene's
//! settings `fog_density`, `fog_height` and `fog_thickness` (core::SceneSettings).
//!
//! - **Medium and high:** one pass over the drawn scene, before the glow and the rest of the finish: it reads the depth of each pixel, rebuilds
//!   where it is in the world and adds up how much fog the ray from the camera crosses (exponential by height, with the
//!   exact integral, no ray marching). It works on everything already drawn: plain material, project shader, terrain,
//!   sky (Atmosphere too: the sky is fogged by the ray's path to infinity). The sun lights the fog towards it.
//! - **Low:** Bevy's exponential fog in each material (no height, no extra pass).
//! - **LEVE:** without `fog_density` and without `fog_height`, nothing of this exists (no pass, no depth reading).
use crate::*;
use bevy::{
    camera::{Camera3dDepthTextureUsage, Exposure},
    core_pipeline::{Core3dSystems, FullscreenShader, schedule::Core3d},
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        extract_component::{ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin, UniformComponentPlugin},
        render_resource::{
            BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId, ColorTargetState, ColorWrites,
            FragmentState, Operations, PipelineCache, RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, Sampler,
            SamplerBindingType, SamplerDescriptor, ShaderStages, ShaderType, TextureFormat, TextureSampleType, TextureUsages, TextureViewDescriptor,
            binding_types::{sampler, texture_2d, texture_depth_2d, texture_depth_2d_multisampled, uniform_buffer},
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        view::{ExtractedView, ViewDepthStencilTexture, ViewTarget},
    },
    shader::{Shader, ShaderDefVal},
};
use forja_core::Quality;

/// What the pass needs, per camera (a uniform). Rebuilt every frame for the cameras that have fog by height.
#[derive(Component, Clone, Copy, Default, ShaderType, ExtractComponent, Debug)]
#[extract_app(RenderApp)]
pub struct HeightFog {
    pub world_from_clip: Mat4,
    /// xyz: camera position; w: distance used for the sky (no depth)
    pub camera: Vec4,
    /// rgb: fog color; a: the most the fog covers (1 = hides everything far)
    pub color: Vec4,
    /// xyz: direction towards the sun; w: how tight the sun's glow in the fog is
    pub sun_dir: Vec4,
    /// rgb: the sun's glow in the fog (already with the exposure)
    pub sun_color: Vec4,
    /// x: density per meter; y: height where the fog is full; z: 1 / thickness (0 = same at every height); w: start
    pub params: Vec4,
}

/// The scene's fog for one camera: the settings, applied every frame to `HeightFog`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct FogSettings { pub density: f32, pub height: Option<f32>, pub thickness: f32, pub start: f32, pub color: Color, pub glow: Color }

const SHADER: Handle<Shader> = bevy::asset::uuid_handle!("6f2a9a51-7c1e-4f0b-9d6a-1f6a0b8c4e21");

pub fn plugin(app: &mut App) {
    if let Some(mut s) = app.world_mut().get_resource_mut::<Assets<Shader>>() { let _ = s.insert(SHADER.id(), Shader::from_wesl(include_str!("fog.wesl"), "forja/fog.wesl")); }
    app.add_plugins((ExtractComponentPlugin::<HeightFog>::default(), UniformComponentPlugin::<HeightFog>::default()))
        .add_systems(PostUpdate, update.after(bevy::camera::CameraUpdateSystems).after(TransformSystems::Propagate).run_if(any_with_component::<FogSettings>));
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render.add_systems(RenderStartup, init)
        .add_systems(Render, prepare.in_set(RenderSystems::Prepare))
        // Before everything that finishes the image (glow, depth of field, vignette, color shift). Each of these passes swaps the
        // image the next one reads: without a fixed order the swaps and the drawing got out of step, and the scene went black.
        .add_systems(Core3d, pass.after(Core3dSystems::MainPass).before(Core3dSystems::EarlyPostProcess).before(Core3dSystems::PostProcess));
}

/// Puts (or removes) the fog on a camera, by the scene's settings and the quality. Called by `visual::camera`.
pub fn camera(world: &mut World, e: Entity, s: &core::SceneSettings, q: Quality, color: Color) {
    let physical = s.fog_density > 0.0 || s.fog_height.is_some();
    let mut w = world.entity_mut(e);
    w.remove::<(FogSettings, HeightFog)>();
    if !physical { return; }
    let density = if s.fog_density > 0.0 { s.fog_density } else { 0.05 };
    if q == Quality::Low {
        // Low: Bevy's fog in each material, same density, no height.
        w.insert(DistanceFog { color, falloff: FogFalloff::Exponential { density }, ..default() });
        return;
    }
    w.insert(FogSettings { density, height: s.fog_height, thickness: s.fog_thickness.max(0.1), start: s.fog_start.unwrap_or(0.0).max(0.0), color, glow: Color::NONE });
    // The pass reads the depth of the main drawing.
    if let Some(mut c) = w.get_mut::<Camera3d>() {
        let u: TextureUsages = c.depth_texture_usages.into();
        c.depth_texture_usages = Camera3dDepthTextureUsage::from(u | TextureUsages::TEXTURE_BINDING);
    }
}

/// Fog color and the sun's glow, when the sky changes (visual::refresh).
pub fn colors(world: &mut World, color: Color, glow: Color) {
    for mut f in world.query::<&mut FogSettings>().iter_mut(world) {
        if f.color != color || f.glow != glow { f.color = color; f.glow = glow; }
    }
}

#[allow(clippy::type_complexity)]
fn update(mut cams: Query<(Entity, &Camera, &GlobalTransform, &FogSettings, Option<&Exposure>, Has<light_shafts::LightShafts>)>, sun: Query<(&DirectionalLight, &GlobalTransform)>, mut cmd: Commands) {
    let sun = sun.iter().next();
    for (e, cam, g, f, exp, shafts) in &mut cams {
        let world_from_clip = g.to_matrix() * cam.clip_from_view().inverse();
        let c = f.color.to_linear();
        let (sun_dir, sun_color) = match (sun, f.glow.to_linear()) {
            // With light shafts, they are the light of the sun in the fog.
            (Some((l, t)), glow) if glow.alpha > 0.0 && !shafts => {
                let k = l.illuminance * exp.copied().unwrap_or_default().exposure() * glow.alpha;
                let lc = l.color.to_linear();
                (t.back().as_vec3().extend(8.0), Vec4::new(lc.red * glow.red * k, lc.green * glow.green * k, lc.blue * glow.blue * k, 0.0))
            }
            _ => (Vec4::new(0.0, 1.0, 0.0, 8.0), Vec4::ZERO),
        };
        let k = f.height.map_or(0.0, |_| 1.0 / f.thickness);
        cmd.entity(e).try_insert(HeightFog {
            world_from_clip,
            camera: g.translation().extend(2000.0),
            color: Vec4::new(c.red, c.green, c.blue, 1.0),
            sun_dir, sun_color,
            params: Vec4::new(f.density, f.height.unwrap_or(0.0), k, f.start),
        });
    }
}

#[derive(Resource)]
pub(crate) struct Pipe { layouts: [BindGroupLayoutDescriptor; 2], sampler: Sampler }
/// Pipeline of each camera: by its image format and whether the depth has MSAA.
#[derive(Component)]
pub(crate) struct PipeId(CachedRenderPipelineId, bool);

fn layout(msaa: bool) -> BindGroupLayoutDescriptor {
    BindGroupLayoutDescriptor::new("forja_fog_layout", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (
        texture_2d(TextureSampleType::Float { filterable: true }),
        sampler(SamplerBindingType::Filtering),
        if msaa { texture_depth_2d_multisampled() } else { texture_depth_2d() },
        uniform_buffer::<HeightFog>(true),
    )))
}

fn init(mut cmd: Commands, device: Res<RenderDevice>) {
    cmd.insert_resource(Pipe { layouts: [layout(false), layout(true)], sampler: device.create_sampler(&SamplerDescriptor::default()) });
}

fn prepare(mut cmd: Commands, cache: Res<PipelineCache>, pipe: Option<Res<Pipe>>, fullscreen: Res<FullscreenShader>,
    views: Query<(Entity, &ExtractedView, &Msaa, Option<&PipeId>), With<HeightFog>>, mut made: Local<HashMap<(TextureFormat, bool), CachedRenderPipelineId>>) {
    let Some(pipe) = pipe else { return };
    for (e, view, msaa, had) in &views {
        let ms = msaa.samples() > 1;
        let id = *made.entry((view.target_format, ms)).or_insert_with(|| {
            let defs: Vec<ShaderDefVal> = if ms { vec!["MSAA".into()] } else { vec![] };
            cache.queue_render_pipeline(RenderPipelineDescriptor {
                label: Some("forja_fog".into()),
                layout: vec![pipe.layouts[ms as usize].clone()],
                vertex: fullscreen.to_vertex_state(),
                fragment: Some(FragmentState { shader: SHADER, shader_defs: defs,
                    targets: vec![Some(ColorTargetState { format: view.target_format, blend: None, write_mask: ColorWrites::ALL })], ..default() }),
                ..default()
            })
        });
        if had.is_none_or(|h| h.0 != id) { cmd.entity(e).try_insert(PipeId(id, ms)); }
    }
}

pub(crate) fn pass(view: ViewQuery<(&ViewTarget, &ViewDepthStencilTexture, &DynamicUniformIndex<HeightFog>, &PipeId)>, cache: Res<PipelineCache>, pipe: Res<Pipe>,
    uniforms: Res<ComponentUniforms<HeightFog>>, device: Res<RenderDevice>, mut ctx: RenderContext) {
    let (target, depth, index, id) = view.into_inner();
    let (Some(pipeline), Some(binding)) = (cache.get_render_pipeline(id.0), uniforms.uniforms().binding()) else { return };
    // Only the depth (the texture has no stencil, but the view has to say so for the shader).
    let depth_view = depth.texture().create_view(&TextureViewDescriptor { aspect: bevy::render::render_resource::TextureAspect::DepthOnly, ..default() });
    let post = target.post_process_write();
    let group = device.create_bind_group("forja_fog", &cache.get_bind_group_layout(&pipe.layouts[id.1 as usize]),
        &BindGroupEntries::sequential((post.source, &pipe.sampler, &depth_view, binding)));
    let mut rp = ctx.command_encoder().begin_render_pass(&RenderPassDescriptor {
        label: Some("forja_fog"),
        color_attachments: &[Some(RenderPassColorAttachment { view: post.destination, depth_slice: None, resolve_target: None, ops: Operations::default() })],
        depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None,
    });
    rp.set_pipeline(pipeline);
    rp.set_bind_group(0, &group, &[index.index()]);
    rp.draw(0..3, 0..1);
}
