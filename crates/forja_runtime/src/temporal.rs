//! Temporal smoothing (`visual.antialias: "taa"` on the camera): the pixels of the last frames are kept and mixed with the new
//! ones, so thin lines, leaves, shiny bumps and the edges of everything get as many samples as frames, and they do not blink.
//!
//! How:
//! - Each frame looks at another place inside each pixel (`place`): the camera is moved by less than a pixel (`aside`).
//! - At the end of the frame, `gather` finds where each pixel of the screen was on the last picture (motion.rs: the camera
//!   and the objects that moved) and mixes what was there with the new colors. What cannot be there anymore (something
//!   passed in front, the light changed) is brought to the colors around it, so nothing leaves a ghost behind.
//! - A line thinner than a pixel is not in every frame: while the camera stays in its place, the past is trusted there.
//! - A picture that moves is read between its pixels and gets softer each time: then fewer frames are kept.
//! - `finish` brings it to the screen, a little sharper, and the UI goes over it (render_scale.rs `show`).
//! - With a render scale, the picture is smaller and the mix has the size of the screen: the places that the last frames
//!   looked at fill what is missing. Far sharper than enlarging one picture.
//!
//! LEVE: one sample per pixel instead of the four of MSAA, and what is kept takes 4 bytes per pixel, twice (MSAA keeps 48 on
//! high). Nothing of this exists without it.
use crate::{motion::Motion, *};
use bevy::{
    diagnostic::FrameCount,
    ecs::system::SystemParam,
    render::{
        RenderApp, RenderStartup,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        render_resource::{
            BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, BindingResource, CachedRenderPipelineId, ColorTargetState, ColorWrites, DynamicUniformBuffer,
            Extent3d, FilterMode, FragmentState, LoadOp, Operations, PipelineCache, RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, Sampler,
            SamplerBindingType, SamplerDescriptor, ShaderStages, ShaderType, StoreOp, TextureAspect, TextureDescriptor, TextureDimension, TextureFormat,
            TextureSampleType, TextureUsages, TextureView, TextureViewDescriptor, VertexState,
            binding_types::{sampler, texture_2d, texture_depth_2d, uniform_buffer},
        },
        renderer::{RenderContext, RenderDevice, RenderQueue},
        view::ViewDepthStencilTexture,
    },
    shader::Shader,
};
use forja_core::Quality;

/// On the camera that smooths over time. How much sharper its finished image gets.
#[derive(Component, Clone, Copy, Debug, PartialEq, ExtractComponent)]
#[extract_app(RenderApp)]
pub struct Temporal { pub sharpen: f32 }

/// Frames that a picture needs to be smooth: a photo waits for them, and so does a game before it rests (idle.rs).
pub const SETTLE: u32 = 24;
/// The mix is a little soft: this much is always given back.
const SHARPEN: f32 = 0.2;

const SHADER: Handle<Shader> = bevy::asset::uuid_handle!("5d0e83b7-914f-4c26-a7d8-60b1f2c93e7a");
/// What is kept: 10 bits for each color, in the square root of the light, and 2 for how many frames agreed with it.
const KEPT: TextureFormat = TextureFormat::Rgb10a2Unorm;

/// What the two passes need (a uniform).
#[derive(Clone, Copy, Debug, Default, ShaderType)]
struct Frame { before_from_now: Mat4, small: Vec4, full: Vec4, shake: Vec4, more: Vec4 }

pub fn plugin(app: &mut App) {
    if let Some(mut s) = app.world_mut().get_resource_mut::<Assets<Shader>>() { let _ = s.insert(SHADER.id(), Shader::from_wesl(include_str!("temporal.wesl"), "forja/temporal.wesl")); }
    app.add_plugins(ExtractComponentPlugin::<Temporal>::default());
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render.init_resource::<Past>().init_resource::<Frames>().add_systems(RenderStartup, init);
}

/// Can a camera smooth over time here? Not on low, on the Web (WebGL2 does not read the depth of the picture this way), nor in
/// the editor's scene, which only draws when something changes.
pub fn works(world: &World, q: Quality) -> bool { q >= Quality::Medium && !cfg!(target_arch = "wasm32") && !world.contains_resource::<EditMode>() }

/// Puts (or removes) it on a camera. Called by `visual::camera`, before the render scale.
pub fn camera(w: &mut EntityWorldMut, on: bool, sharpen: f32) {
    if on { w.insert(Temporal { sharpen: SHARPEN + sharpen.clamp(0.0, 1.0) }); } else { w.remove::<Temporal>(); }
}

/// Frames that the pictures need to be done: `least`, or `SETTLE` when a camera smooths over time.
pub fn warm_up(world: &mut World, least: u32) -> u32 { if world.query_filtered::<(), With<Temporal>>().iter(world).next().is_some() { least.max(SETTLE) } else { least } }

/// The place inside a pixel that frame `k` looks at, from -0.5 to 0.5 on each side: two frames in a row are never close, and a
/// few of them fill the pixel evenly (Halton's numbers).
fn place(k: u32) -> Vec2 {
    let part = |base: u32| {
        let (mut i, mut size, mut at) = (k + 1, 1.0, 0.0);
        while i > 0 { size /= base as f32; at += size * (i % base) as f32; i /= base; }
        at - 0.5
    };
    vec2(part(2), part(3))
}
/// How many pixels of the screen each pixel of the picture covers.
fn times(full: UVec2, size: UVec2) -> f32 { full.as_vec2().element_product() / size.as_vec2().element_product().max(1.0) }
/// How much of the color of a pixel of the screen each frame brings (`weights` in the shader), on average: a quarter with half
/// of the size on each side.
fn usual(times: f32) -> f32 { 1.0 / (times.max(1.0) + 0.4) }
/// The place of this frame. A smaller picture needs more of them until each pixel of the screen had its own.
pub(crate) fn shake(frame: u32, full: UVec2, size: UVec2) -> Vec2 { place(frame % ((8.0 * times(full, size)).round() as u32).clamp(8, 64)) }
/// How far that takes the picture, from -1 to 1 on each side.
pub(crate) fn moved(shake: Vec2, size: UVec2) -> Vec2 { shake * vec2(-2.0, 2.0) / size.as_vec2() }
/// The lens of the camera moved aside: the middle of each pixel shows what is at `shake` from it.
pub(crate) fn aside(lens: Mat4, shake: Vec2, size: UVec2) -> Mat4 { Mat4::from_translation(moved(shake, size).extend(0.0)) * lens }

/// What each camera keeps from one frame to the next.
#[derive(Resource, Default)]
pub(crate) struct Past(HashMap<Entity, Kept>);
struct Kept {
    size: UVec2,
    images: [TextureView; 2],
    turn: usize,
    /// The last frame that was mixed, and how many there were since the picture started (the first one, or a jump of the camera).
    frame: u32,
    since: u32,
}
#[derive(Resource, Default)]
pub(crate) struct Frames(DynamicUniformBuffer<Frame>);

#[derive(Resource)]
pub(crate) struct Pipe { gather: BindGroupLayoutDescriptor, finish: BindGroupLayoutDescriptor, linear: Sampler }

/// One camera in one frame.
pub(crate) struct Work { gather: CachedRenderPipelineId, read: TextureView, write: TextureView, offset: u32 }

fn init(mut cmd: Commands, device: Res<RenderDevice>) {
    let read = || texture_2d(TextureSampleType::Float { filterable: false });
    cmd.insert_resource(Pipe {
        linear: device.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..default() }),
        gather: BindGroupLayoutDescriptor::new("forja_temporal_layout", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (
            uniform_buffer::<Frame>(true), read(), texture_depth_2d(), read(), texture_2d(TextureSampleType::Float { filterable: true }), sampler(SamplerBindingType::Filtering),
        ))),
        finish: BindGroupLayoutDescriptor::new("forja_temporal_finish_layout", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (uniform_buffer::<Frame>(true), read()))),
    });
}

/// What render_scale.rs asks for while it prepares the last pass of the cameras.
#[derive(SystemParam)]
pub(crate) struct Kit<'w> { past: ResMut<'w, Past>, frames: ResMut<'w, Frames>, pipe: Option<Res<'w, Pipe>>, frame: Res<'w, FrameCount>, device: Res<'w, RenderDevice>, queue: Res<'w, RenderQueue> }

/// A camera that smooths over time, as render_scale.rs knows it.
pub(crate) struct Cam<'a> { pub entity: Entity, pub full: UVec2, pub size: UVec2, pub shake: Vec2, pub motion: Option<&'a Motion>, pub temporal: &'a Temporal }

impl Kit<'_> {
    /// Before the cameras of a frame: who left gives its images back.
    pub fn start(&mut self, here: impl Fn(Entity) -> bool) {
        self.past.0.retain(|e, _| here(*e));
        self.frames.0.clear();
    }
    pub fn end(&mut self) { self.frames.0.write_buffer(&self.device, &self.queue); }

    /// The pipeline that mixes the frames (`screen` = None) or the one that brings the mix to a screen of this format. `gamma`:
    /// the screen gets gamma numbers.
    pub fn pipeline(&self, cache: &mut PipelineCache, vertex: VertexState, screen: Option<TextureFormat>, gamma: bool) -> Option<CachedRenderPipelineId> {
        let pipe = self.pipe.as_ref()?;
        let mut defs = vec![];
        if screen.is_some() { defs.push("FINISH".into()); }
        if gamma { defs.push("TO_GAMMA".into()); }
        Some(cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some("forja_temporal".into()),
            layout: vec![if screen.is_some() { pipe.finish.clone() } else { pipe.gather.clone() }],
            vertex,
            fragment: Some(FragmentState { shader: SHADER, shader_defs: defs, entry_point: Some(if screen.is_some() { "finish" } else { "gather" }.into()),
                targets: vec![Some(ColorTargetState { format: screen.unwrap_or(KEPT), blend: None, write_mask: ColorWrites::ALL })], ..default() }),
            ..default()
        }))
    }

    /// The images and the numbers of a camera in this frame.
    pub fn work(&mut self, c: Cam, gather: CachedRenderPipelineId) -> Work {
        let (now, device) = (self.frame.0, &self.device);
        let new = || Kept { size: c.full, turn: 0, frame: now.wrapping_sub(2), since: 0, images: [0, 1].map(|_| device.create_texture(&TextureDescriptor {
            label: Some("forja_temporal"), size: Extent3d { width: c.full.x, height: c.full.y, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1,
            dimension: TextureDimension::D2, format: KEPT, usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING, view_formats: &[],
        }).create_view(&default())) };
        let kept = self.past.0.entry(c.entity).or_insert_with(new);
        if kept.size != c.full { *kept = new(); }
        // A frame that was not drawn in between leaves a picture that is too old; so does a camera that jumped.
        let back = c.motion.and_then(Motion::before_from_now).filter(|_| kept.frame == now.wrapping_sub(1));
        kept.since = if back.is_some() { kept.since.saturating_add(1) } else { 0 };
        let area = times(c.full, c.size);
        let numbers = Frame {
            before_from_now: back.unwrap_or_default(),
            small: sides(c.size), full: sides(c.full),
            shake: vec4(c.shake.x, c.shake.y, back.is_some() as u32 as f32, (now % 64) as f32 * 5.588238),
            more: vec4(c.temporal.sharpen, kept.since as f32 * usual(area), 0.0, 0.0),
        };
        kept.frame = now;
        kept.turn ^= 1;
        let [a, b] = [kept.turn ^ 1, kept.turn].map(|i| kept.images[i].clone());
        Work { gather, read: a, write: b, offset: self.frames.0.push(&numbers) }
    }
}
fn sides(s: UVec2) -> Vec4 { let s = s.as_vec2(); vec4(s.x, s.y, 1.0 / s.x, 1.0 / s.y) }

/// What the passes read besides their own images.
pub(crate) struct Reads<'a> { pub picture: &'a TextureView, pub depth: &'a ViewDepthStencilTexture, pub objects: &'a TextureView }

/// Mixes the picture of this frame with what the last ones left. Gives the group of `finish`, with the place of its numbers.
pub(crate) fn gather(work: &Work, reads: Reads, ctx: &mut RenderContext, cache: &PipelineCache, pipe: &Pipe, frames: &Frames) -> Option<(bevy::render::render_resource::BindGroup, u32)> {
    let (pipeline, numbers) = (cache.get_render_pipeline(work.gather)?, frames.0.binding()?);
    let device = ctx.render_device().clone();
    let depth = reads.depth.texture().create_view(&TextureViewDescriptor { aspect: TextureAspect::DepthOnly, ..default() });
    let group = device.create_bind_group("forja_temporal", &cache.get_bind_group_layout(&pipe.gather),
        &BindGroupEntries::sequential((numbers.clone(), reads.picture, &depth, reads.objects, &work.read, &pipe.linear)));
    {
        let mut rp = ctx.command_encoder().begin_render_pass(&RenderPassDescriptor { label: Some("forja_temporal_gather"), color_attachments: &[Some(RenderPassColorAttachment {
            view: &work.write, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(default()), store: StoreOp::Store } })], ..default() });
        rp.set_pipeline(pipeline);
        rp.set_bind_group(0, &group, &[work.offset]);
        rp.draw(0..3, 0..1);
    }
    let last: (BindingResource, _) = (numbers, &work.write);
    Some((device.create_bind_group("forja_temporal_finish", &cache.get_bind_group_layout(&pipe.finish), &BindGroupEntries::sequential(last)), work.offset))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::camera::CameraProjection;

    /// The places of a pixel are spread: each quarter of it gets its share, and their middle is the middle of the pixel.
    #[test]
    fn the_frames_look_all_over_the_pixel() {
        for (full, size) in [(uvec2(1080, 2400), uvec2(1080, 2400)), (uvec2(1080, 2400), uvec2(540, 1200))] {
            let count = if full == size { 8 } else { 32 };
            let all: Vec<Vec2> = (0..count).map(|k| shake(k, full, size)).collect();
            assert_eq!(shake(count, full, size), all[0], "after {count} frames it starts again");
            for q in 0..4 {
                let n = all.iter().filter(|p| (p.x > 0.0) as u32 + 2 * (p.y > 0.0) as u32 == q).count() as u32;
                assert!((count / 4 - 1..=count / 4 + 1).contains(&n), "{n} of {count} in quarter {q}");
            }
            let middle = all.iter().sum::<Vec2>() / count as f32;
            assert!(middle.length() < 0.1 && all.iter().all(|p| p.abs().max_element() <= 0.5), "{middle}");
        }
    }

    /// With the lens moved aside, the middle of a pixel shows what was at `shake` from it, near and far, in both kinds of
    /// picture.
    #[test]
    fn the_lens_moves_by_less_than_a_pixel() {
        let (size, shift) = (uvec2(640, 360), vec2(0.25, -0.4));
        let flat = OrthographicProjection { near: 0.0, far: 100.0, area: Rect::new(-4.0, -2.0, 4.0, 2.0), ..OrthographicProjection::default_3d() };
        for lens in [PerspectiveProjection::default().get_clip_from_view(), flat.get_clip_from_view()] {
            for p in [vec3(0.2, 0.3, -1.0), vec3(-1.5, 0.7, -40.0)] {
                let pixel = |m: Mat4| (m.project_point3(p).xy() * vec2(0.5, -0.5) + 0.5) * size.as_vec2();
                let gone = pixel(aside(lens, shift, size)) - pixel(lens);
                assert!((gone + shift).length() < 1e-3, "{p}: {gone}");
            }
        }
    }

    #[test]
    fn a_smaller_picture_needs_more_frames() {
        assert_eq!(times(uvec2(1080, 2400), uvec2(540, 1200)), 4.0);
        assert_eq!(times(uvec2(100, 100), UVec2::ZERO), 10_000.0);
        // A quarter of the pixels brings about a quarter of the color.
        assert!((usual(4.0) / usual(1.0) - 0.3).abs() < 0.05 && usual(1.0) < 1.0, "{} {}", usual(1.0), usual(4.0));
        assert_eq!(usual(0.25), usual(1.0), "a picture bigger than the screen");
    }
}
