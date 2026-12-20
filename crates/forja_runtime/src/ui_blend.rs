//! `ui_blend: "gamma"` in forja.json: see-through screen items mix with what is behind them in gamma, like Unity in a
//! Gamma color space project (a dark glass at alpha 0.5 looks darker than in linear). Default `linear`: nothing here runs.
//!
//! How (exact, not an alpha guess):
//! - Before the UI pass, one pass turns the finished image into gamma numbers (sRGB curve).
//! - The UI draws gamma numbers: its colors go to the GPU already encoded and its images load without the sRGB
//!   decode, so the GPU blend mixes gamma numbers, the same math as Unity.
//! - After the UI pass, one pass turns the image back to linear for the screen.
//!
//! Cost: two full-screen passes per frame on the interface camera, only with gamma. Gradients and camera views shown on screen keep linear colors.
use crate::*;
use bevy::{
    core_pipeline::{Core2dSystems, Core3dSystems, FullscreenShader, schedule::{Core2d, Core3d}, upscaling::upscaling},
    image::ImageLoaderSettings,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_resource::{
            BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId, ColorTargetState, ColorWrites,
            FragmentState, Operations, PipelineCache, RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, ShaderStages,
            TextureFormat, TextureSampleType, binding_types::texture_2d,
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        view::{ExtractedView, ViewTarget},
    },
    shader::Shader,
    ui_render::{ExtractedUiItem, ExtractedUiNodes, box_shadow::ExtractedBoxShadows, ui_pass, ui_texture_slice_pipeline::ExtractedUiTextureSlices},
};

/// Present = the project mixes the interface in gamma.
#[derive(Resource, Clone, Copy, ExtractResource)]
#[extract_app(RenderApp)]
pub struct UiGamma;

/// Camera that draws the interface on the screen (window): gets the two passes.
#[derive(Component, Clone, Copy, ExtractComponent)]
#[extract_app(RenderApp)]
struct GammaView;

pub(crate) const SHADER: Handle<Shader> = bevy::asset::uuid_handle!("3b8e51c2-94d7-4e0a-a6f3-5c21d7e9b804");

pub fn plugin(app: &mut App) {
    if let Some(mut s) = app.world_mut().get_resource_mut::<Assets<Shader>>() { let _ = s.insert(SHADER.id(), Shader::from_wesl(include_str!("ui_blend.wesl"), "forja/ui_blend.wesl")); }
    app.add_plugins((ExtractResourcePlugin::<UiGamma>::default(), ExtractComponentPlugin::<GammaView>::default()))
        .add_systems(PostUpdate, mark.run_if(resource_exists::<UiGamma>));
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render.add_systems(RenderStartup, init)
        .add_systems(Render, (prepare.in_set(RenderSystems::Prepare), encode_colors.in_set(RenderSystems::Queue)).run_if(resource_exists::<UiGamma>))
        .add_systems(Core3d, (to_gamma.after(Core3dSystems::PostProcess).before(ui_pass), to_linear.after(ui_pass).before(upscaling)))
        .add_systems(Core2d, (to_gamma.after(Core2dSystems::PostProcess).before(ui_pass), to_linear.after(ui_pass).before(upscaling)));
}

/// The project's choice, read once when forja.json opens.
pub fn set(world: &mut World, b: core::UiBlend) {
    match b { core::UiBlend::Gamma => world.insert_resource(UiGamma), core::UiBlend::Linear => { world.remove_resource::<UiGamma>(); } }
}

/// Image of a screen item: with gamma, read without the sRGB decode (the numbers of the file, as Unity mixes them).
pub(crate) fn load(server: &AssetServer, path: String, gamma: bool) -> Handle<Image> {
    if gamma { server.load_builder().with_settings(|s: &mut ImageLoaderSettings| s.is_srgb = false).load(path) } else { server.load(path) }
}

/// The camera that draws the interface carries the passes (probes and camera views don't).
fn mark(cams: Query<Entity, (With<IsDefaultUiCamera>, Without<GammaView>)>, mut cmd: Commands) {
    for e in &cams { cmd.entity(e).try_insert(GammaView); }
}

/// Linear color -> the same color in gamma numbers (the shader takes them as they are).
fn enc(c: &mut LinearRgba) { let s = Srgba::from(*c); *c = LinearRgba::new(s.red, s.green, s.blue, c.alpha); }

/// Colors of the interface items extracted this frame: encoded once. The render world keeps items that didn't
/// change from frame to frame (same render entity), so only new entities are encoded.
fn encode_colors(nodes: Option<ResMut<ExtractedUiNodes>>, shadows: Option<ResMut<ExtractedBoxShadows>>, slices: Option<ResMut<ExtractedUiTextureSlices>>,
    mut done: Local<bevy::ecs::entity::EntityHashSet>, mut now: Local<bevy::ecs::entity::EntityHashSet>) {
    now.clear();
    if let Some(mut n) = nodes {
        for (_, list) in n.uinodes.values_mut() {
            for (e, x) in list.iter_mut() {
                now.insert(*e);
                if done.contains(e) { continue; }
                match &mut x.item {
                    ExtractedUiItem::Node { color, .. } => enc(color),
                    ExtractedUiItem::Glyphs { glyphs } => for g in glyphs { enc(&mut g.color); },
                }
            }
        }
    }
    if let Some(mut s) = shadows {
        for (_, list) in s.box_shadows.values_mut() { for (e, x) in list.iter_mut() { now.insert(*e); if !done.contains(e) { enc(&mut x.color); } } }
    }
    if let Some(mut s) = slices {
        for (_, list) in s.slices.values_mut() { for (e, x) in list.iter_mut() { now.insert(*e); if !done.contains(e) { enc(&mut x.color); } } }
    }
    std::mem::swap(&mut *done, &mut *now);
}

#[derive(Resource)]
struct Pipe { layout: BindGroupLayoutDescriptor }
/// The two pipelines of a camera, by its image format: [to gamma, to linear].
#[derive(Component)]
struct PipeIds([CachedRenderPipelineId; 2]);

fn init(mut cmd: Commands) {
    cmd.insert_resource(Pipe { layout: BindGroupLayoutDescriptor::new("forja_ui_blend_layout", &BindGroupLayoutEntries::single(ShaderStages::FRAGMENT, texture_2d(TextureSampleType::Float { filterable: false }))) });
}

fn prepare(mut cmd: Commands, cache: Res<PipelineCache>, pipe: Option<Res<Pipe>>, fullscreen: Res<FullscreenShader>,
    views: Query<(Entity, &ExtractedView, Option<&PipeIds>), With<GammaView>>, mut made: Local<HashMap<TextureFormat, [CachedRenderPipelineId; 2]>>) {
    let Some(pipe) = pipe else { return };
    for (e, view, had) in &views {
        let ids = *made.entry(view.target_format).or_insert_with(|| ["to_gamma", "to_linear"].map(|entry| cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some(format!("forja_ui_{entry}").into()),
            layout: vec![pipe.layout.clone()],
            vertex: fullscreen.to_vertex_state(),
            fragment: Some(FragmentState { shader: SHADER, entry_point: Some(entry.into()),
                targets: vec![Some(ColorTargetState { format: view.target_format, blend: None, write_mask: ColorWrites::ALL })], ..default() }),
            ..default()
        })));
        if had.is_none_or(|h| h.0 != ids) { cmd.entity(e).try_insert(PipeIds(ids)); }
    }
}

fn to_gamma(view: ViewQuery<(&ViewTarget, &PipeIds)>, small: Res<render_scale::Small>, cache: Res<PipelineCache>, pipe: Option<Res<Pipe>>, device: Res<RenderDevice>, ctx: RenderContext) {
    // With a render scale, the pass that enlarges the image does both.
    if small.shows(view.entity()) { return; }
    let (t, ids) = view.into_inner();
    convert(t, ids.0[0], &cache, pipe.as_deref(), &device, ctx, "forja_ui_to_gamma");
}
fn to_linear(view: ViewQuery<(&ViewTarget, &PipeIds)>, small: Res<render_scale::Small>, cache: Res<PipelineCache>, pipe: Option<Res<Pipe>>, device: Res<RenderDevice>, ctx: RenderContext) {
    if small.shows(view.entity()) { return; }
    let (t, ids) = view.into_inner();
    convert(t, ids.0[1], &cache, pipe.as_deref(), &device, ctx, "forja_ui_to_linear");
}

/// One full-screen pass: reads the image and writes it into the other one with the curve.
fn convert(target: &ViewTarget, id: CachedRenderPipelineId, cache: &PipelineCache, pipe: Option<&Pipe>, device: &RenderDevice, mut ctx: RenderContext, label: &'static str) {
    let (Some(pipeline), Some(pipe)) = (cache.get_render_pipeline(id), pipe) else { return };
    let post = target.post_process_write();
    let group = device.create_bind_group(label, &cache.get_bind_group_layout(&pipe.layout), &BindGroupEntries::single(post.source));
    let mut rp = ctx.command_encoder().begin_render_pass(&RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(RenderPassColorAttachment { view: post.destination, depth_slice: None, resolve_target: None, ops: Operations::default() })],
        depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None,
    });
    rp.set_pipeline(pipeline);
    rp.set_bind_group(0, &group, &[]);
    rp.draw(0..3, 0..1);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Black glass at alpha 0.5 over white: linear gives 0.5 (looks light); gamma gives 0.214 (as Unity Gamma).
    #[test]
    fn vidro_escuro_em_gama_fica_escuro() {
        let (mut glass, mut white) = (LinearRgba::new(0.0, 0.0, 0.0, 0.5), LinearRgba::WHITE);
        enc(&mut glass);
        enc(&mut white);
        let mixed = glass.red * glass.alpha + white.red * (1.0 - glass.alpha);
        let back = LinearRgba::from(Srgba::new(mixed, mixed, mixed, 1.0)).red;
        assert!((back - 0.214).abs() < 0.002, "{back}");
        // Mid gray stays mid gray in gamma numbers.
        let mut g = LinearRgba::from(Srgba::new(0.5, 0.5, 0.5, 1.0));
        enc(&mut g);
        assert!((g.red - 0.5).abs() < 1e-4);
    }
}
