//! What moved on the picture since the last frame: the camera and the objects. Whoever needs it puts `Motion` on the camera
//! (motion_blur.rs, temporal.rs).
//!
//! How:
//! - The camera: the picture has the depth of each pixel, so one matrix tells where the pixel was on the last picture
//!   (`Motion::before_from_now`). Nothing is drawn again for this.
//! - The objects: only the ones that moved are drawn again, the same light version that is on the screen, with their place
//!   now and before. They fill an image with how far each pixel went (`Objects`). What the picture does not show (it is
//!   behind something, or in the hole of a fence) is left out by the depth. A character moves bone by bone.
//! - A pixel without an object in that image follows the camera.
//!
//! What it does not see: water, flags and shaders that move points by themselves follow the camera, as if they were still.
//!
//! LEVE: without a camera that asks for it, nothing of this runs. With one, standing objects cost nothing.
use crate::*;
use bevy::{
    camera::{Camera3dDepthTextureUsage, primitives::Aabb, visibility::ViewVisibility},
    core_pipeline::{Core3dSystems, schedule::Core3d},
    diagnostic::FrameCount,
    ecs::entity::EntityHashMap,
    math::{Affine3A, Mat3A, Vec3A},
    mesh::{MeshAttributeCompressionFlags, MeshVertexBufferLayoutRef, PrimitiveTopology, VertexBufferLayout, skinning::SkinnedMesh},
    pbr::{SkinUniforms, skins_use_uniform_buffers},
    render::{
        Extract, ExtractSchedule, Render, RenderApp, RenderStartup, RenderSystems,
        camera::ExtractedCamera,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        mesh::{RenderMesh, RenderMeshBufferInfo, allocator::MeshAllocator},
        render_asset::RenderAssets,
        render_resource::{
            BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, BufferUsages, CachedRenderPipelineId, ColorTargetState, ColorWrites,
            Extent3d, FragmentState, IndexFormat, LoadOp, Operations, PipelineCache, PrimitiveState, RawBufferVec, RenderPassColorAttachment, RenderPassDescriptor,
            RenderPipelineDescriptor, ShaderStages, StoreOp, TextureAspect, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages, TextureView,
            TextureViewDescriptor, VertexAttribute, VertexFormat, VertexState, VertexStepMode,
            binding_types::{storage_buffer_read_only, texture_depth_2d, texture_depth_2d_multisampled},
        },
        renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery},
        sync_world::{MainEntity, MainEntityHashMap},
        texture::{CachedTexture, TextureCache},
        view::ViewDepthStencilTexture,
    },
    shader::{Shader, ShaderDefVal},
};
use std::ops::Range;

/// Turns of more than this in one frame (a fast wheel) count as this much: the way of a point would not be a line anymore.
const MOST_TURN: f32 = 1.0;
/// Objects drawn again in one frame, at most: the biggest ones on the picture.
const MOST_OBJECTS: usize = 1024;

/// On the cameras that need to know what moved: where they were and how they saw.
#[derive(Component, Clone, Copy, Debug, Default, ExtractComponent)]
#[extract_app(RenderApp)]
pub struct Motion {
    now: Option<Eye>,
    /// Empty on the first frame and when the camera jumped to another place.
    before: Option<Eye>,
    /// How far it went in the last frame, in meters.
    step: f32,
    /// How long the last frame took.
    pub seconds: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Eye { world_from_view: Affine3A, clip_from_view: Mat4 }

impl Motion {
    /// How the camera sees now.
    pub fn lens(&self) -> Option<Mat4> { Some(self.now?.clip_from_view) }
    /// From a point of the picture (x and y from -1 to 1, depth) to its place on the last picture, for what did not move in
    /// the world. None = there is no last picture to compare with.
    pub fn before_from_now(&self) -> Option<Mat4> {
        let (now, before) = (self.now?, self.before?);
        let (n, b) = (now.world_from_view, before.world_from_view);
        // The two places are subtracted first: far from the middle of the world, small numbers keep their precision.
        let back = b.matrix3.inverse();
        let view = Affine3A { matrix3: back * n.matrix3, translation: back * (n.translation - b.translation) };
        Some(before.clip_from_view * Mat4::from(view) * now.clip_from_view.inverse())
    }
}

/// Did something jump from one place to another instead of moving there? `last` = how far it went the frame before.
pub(crate) fn jumped(step: f32, last: f32) -> bool { step > 1.5 + 6.0 * last }
/// How far a camera went since its last frame, and if this is another shot of the film: nothing of the last picture is here.
/// `last` = how far it went the frame before.
pub(crate) fn shot(was: &Affine3A, now: &Affine3A, last: f32) -> (f32, bool) {
    let step = was.translation.distance(now.translation);
    (step, jumped(step, last) || was.matrix3.z_axis.dot(now.matrix3.z_axis) < 0.7)
}

/// Where each object that moves was. Lives in the game's world: a frame that is not drawn counts too.
#[derive(Resource, Default)]
struct Moved {
    was: EntityHashMap<Was>,
    /// What moved in this frame, and from where.
    list: Vec<(Entity, Affine3A)>,
}
struct Was { at: Affine3A, step: f32, frame: u32 }

const SHADER: Handle<Shader> = bevy::asset::uuid_handle!("3a7c1e90-58d4-4f2b-b6c3-27d9f0a4e815");
/// How far a pixel went, in parts of the picture. 11 bits of the number: 1/1000 of the way.
pub const FORMAT: TextureFormat = TextureFormat::Rg16Float;

pub fn plugin(app: &mut App) {
    if let Some(mut s) = app.world_mut().get_resource_mut::<Assets<Shader>>() { let _ = s.insert(SHADER.id(), Shader::from_wesl(include_str!("motion.wesl"), "forja/motion.wesl")); }
    app.init_resource::<Moved>().add_plugins(ExtractComponentPlugin::<Motion>::default())
        .add_systems(PostUpdate, (eyes.after(bevy::camera::CameraUpdateSystems), objects).after(TransformSystems::Propagate).run_if(any_with_component::<Motion>));
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render.init_resource::<Movers>().init_resource::<Instances>()
        .add_systems(RenderStartup, init)
        .add_systems(ExtractSchedule, extract)
        .add_systems(Render, prepare.in_set(RenderSystems::PrepareResources))
        .add_systems(Core3d, pass.after(Core3dSystems::MainPass).before(Core3dSystems::EarlyPostProcess).before(Core3dSystems::PostProcess));
}

/// Puts (or removes) it on a camera. The depth of the main drawing is read after it.
pub fn camera(w: &mut EntityWorldMut, on: bool) {
    if !on { w.remove::<Motion>(); return; }
    if !w.contains::<Motion>() { w.insert(Motion::default()); }
    if let Some(mut c) = w.get_mut::<Camera3d>() {
        let u: TextureUsages = c.depth_texture_usages.into();
        c.depth_texture_usages = Camera3dDepthTextureUsage::from(u | TextureUsages::TEXTURE_BINDING);
    }
}

fn eyes(time: Res<Time<Real>>, mut cams: Query<(&Camera, &GlobalTransform, &mut Motion)>) {
    for (cam, g, mut m) in &mut cams {
        let now = Eye { world_from_view: g.affine(), clip_from_view: cam.clip_from_view() };
        let (step, cut) = m.now.map_or((0.0, false), |was| shot(&was.world_from_view, &now.world_from_view, m.step));
        *m = Motion { now: Some(now), before: m.now.filter(|_| !cut), step, seconds: time.delta_secs() };
    }
}

#[allow(clippy::type_complexity)]
fn objects(mut moved: ResMut<Moved>, frame: Res<FrameCount>, mut last: Local<u32>, things: Query<(Entity, Ref<GlobalTransform>), (With<Mesh3d>, Without<SkinnedMesh>, Changed<GlobalTransform>)>) {
    let (Moved { was, list }, frame) = (&mut *moved, frame.0);
    list.clear();
    // It was off until now: the places are old.
    if frame != last.wrapping_add(1) { was.clear(); }
    *last = frame;
    for (e, g) in &things {
        // A new object was nowhere before.
        if g.is_added() { continue; }
        let now = g.affine();
        let Some(old) = was.get_mut(&e) else { was.insert(e, Was { at: now, step: 0.0, frame }); continue };
        let (at, step) = (old.at, old.at.translation.distance(now.translation));
        if at != now && !jumped(step, old.step) { list.push((e, less_turn(at, now))); }
        *old = Was { at: now, step, frame };
    }
    // Who left the scene, or stopped long ago.
    if frame.is_multiple_of(256) { was.retain(|_, w| frame.wrapping_sub(w.frame) < 256); }
}

/// The place before, with the turn held at `MOST_TURN`.
fn less_turn(before: Affine3A, now: Affine3A) -> Affine3A {
    let back = now.matrix3.inverse();
    if !back.is_finite() { return before; }
    let (axis, angle) = Quat::from_mat3a(&(before.matrix3 * back)).normalize().to_axis_angle();
    let angle = if angle > std::f32::consts::PI { angle - std::f32::consts::TAU } else { angle };
    if angle.is_nan() || angle.abs() <= MOST_TURN { return before; }
    Affine3A { matrix3: Mat3A::from_quat(Quat::from_axis_angle(axis, MOST_TURN.copysign(angle))) * now.matrix3, translation: before.translation }
}

/// What moved in this frame, for the video card's side.
#[derive(Resource, Default)]
struct Movers(Vec<Mover>);
struct Mover {
    entity: MainEntity,
    mesh: AssetId<Mesh>,
    now: Affine3A,
    before: Affine3A,
    /// Middle and half size of the object, to leave out what the camera does not see.
    size: (Vec3A, Vec3A),
    /// Middle and half size of the box that short points are counted from.
    pack: (Vec3A, Vec3A),
    skinned: bool,
}

#[allow(clippy::type_complexity)]
fn extract(mut out: ResMut<Movers>, cams: Extract<Query<(), With<Motion>>>, moved: Extract<Res<Moved>>, meshes: Extract<Res<Assets<Mesh>>>,
    things: Extract<Query<(&GlobalTransform, &Mesh3d, &ViewVisibility, Option<&Aabb>)>>, skins: Extract<Query<(Entity, &Mesh3d, &ViewVisibility), With<SkinnedMesh>>>) {
    out.0.clear();
    if cams.is_empty() { return; }
    let pack = |id: AssetId<Mesh>| meshes.get(id).and_then(|m| m.final_aabb).map_or((Vec3A::ZERO, Vec3A::ONE), |b| ((b.min + b.max) * 0.5, (b.max - b.min) * 0.5));
    for (e, before) in &moved.list {
        let Ok((g, m, seen, size)) = things.get(*e) else { continue };
        if !seen.get() { continue; }
        out.0.push(Mover { entity: (*e).into(), mesh: m.id(), now: g.affine(), before: *before, size: size.map_or((Vec3A::ZERO, Vec3A::splat(1e4)), |a| (a.center, a.half_extents)), pack: pack(m.id()), skinned: false });
    }
    for (e, m, seen) in &skins {
        if !seen.get() { continue; }
        out.0.push(Mover { entity: e.into(), mesh: m.id(), now: Affine3A::IDENTITY, before: Affine3A::IDENTITY, size: default(), pack: pack(m.id()), skinned: true });
    }
}

/// What the shader gets for each object.
struct Instance {
    /// From the object to the picture, now and before. For a character, from the world.
    now: Mat4,
    before: Mat4,
    /// x: how far from the depth of the picture a point can be (a part of it; below zero, a number); yz: how far the lens was
    /// moved aside in this frame (temporal.rs); w: first bone
    more: Vec4,
    /// For a character: the box that its points are counted from.
    middle: Vec4,
    half: Vec4,
}
/// `Instance` on the way to the card, 16 bytes at a time.
type Packed = [Vec4; 11];
impl Instance {
    fn packed(&self) -> Packed {
        let (n, b) = (self.now, self.before);
        [n.x_axis, n.y_axis, n.z_axis, n.w_axis, b.x_axis, b.y_axis, b.z_axis, b.w_axis, self.more, self.middle, self.half]
    }
}
#[derive(Resource)]
pub(crate) struct Instances(RawBufferVec<Packed>);
impl Default for Instances { fn default() -> Self { Self(RawBufferVec::new(BufferUsages::VERTEX)) } }

#[derive(Resource)]
pub struct Pipe {
    /// Depth of the picture, with and without MSAA.
    depth: [BindGroupLayoutDescriptor; 2],
    bones: BindGroupLayoutDescriptor,
    /// Takes the place of `Objects` when nothing moved: one pixel that says "follow the camera".
    pub nothing: TextureView,
}

/// The image of one camera with how far its objects went. Only exists when something moved.
#[derive(Component)]
pub struct Objects { pub image: CachedTexture, draws: Vec<Draw>, msaa: bool }
struct Draw { pipeline: CachedRenderPipelineId, mesh: AssetId<Mesh>, skinned: bool, instances: Range<u32> }

fn init(mut cmd: Commands, device: Res<RenderDevice>, queue: Res<RenderQueue>) {
    let size = Extent3d { width: 1, height: 1, depth_or_array_layers: 1 };
    let pixel = device.create_texture_with_data(&queue, &TextureDescriptor {
        label: Some("forja_motion_nothing"), size, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2, format: FORMAT, usage: TextureUsages::TEXTURE_BINDING, view_formats: &[],
    // The number 16 in 16 bits, twice.
    }, default(), &[0x00, 0x4c, 0x00, 0x4c]);
    cmd.insert_resource(Pipe {
        depth: [false, true].map(|msaa| BindGroupLayoutDescriptor::new("forja_motion_depth_layout", &BindGroupLayoutEntries::single(ShaderStages::FRAGMENT, if msaa { texture_depth_2d_multisampled() } else { texture_depth_2d() }))),
        bones: BindGroupLayoutDescriptor::new("forja_motion_bones_layout", &BindGroupLayoutEntries::sequential(ShaderStages::VERTEX, (storage_buffer_read_only::<Vec<Mat4>>(false), storage_buffer_read_only::<Vec<Mat4>>(false)))),
        nothing: pixel.create_view(&default()),
    });
}

/// Pipeline of a mesh: the place of its points in memory, how its triangles are written, bones, MSAA.
type Kind = (MeshVertexBufferLayoutRef, PrimitiveTopology, Option<IndexFormat>, bool, bool);

fn pipeline(cache: &PipelineCache, pipe: &Pipe, (layout, topology, strip, skinned, msaa): &Kind) -> Option<CachedRenderPipelineId> {
    let mut points = vec![Mesh::ATTRIBUTE_POSITION.at_shader_location(0)];
    if *skinned { points.extend([Mesh::ATTRIBUTE_JOINT_INDEX.at_shader_location(12), Mesh::ATTRIBUTE_JOINT_WEIGHT.at_shader_location(13)]); }
    let points = layout.0.get_layout(&points).ok()?;
    let each = VertexBufferLayout { array_stride: size_of::<Packed>() as u64, step_mode: VertexStepMode::Instance,
        attributes: (0..if *skinned { 11 } else { 9 }).map(|i| VertexAttribute { format: VertexFormat::Float32x4, offset: i as u64 * 16, shader_location: i + 1 }).collect() };
    let defs = |on: &[(bool, &'static str)]| -> Vec<ShaderDefVal> { on.iter().filter(|d| d.0).map(|d| d.1.into()).collect() };
    Some(cache.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("forja_motion".into()),
        layout: [Some(pipe.depth[*msaa as usize].clone()), skinned.then(|| pipe.bones.clone())].into_iter().flatten().collect(),
        vertex: VertexState { shader: SHADER, shader_defs: defs(&[(*skinned, "SKINNED"), (*msaa, "MSAA")]), entry_point: Some("place".into()), buffers: vec![points, each], ..default() },
        // Both sides of each triangle: the depth of the picture decides.
        primitive: PrimitiveState { topology: *topology, strip_index_format: *strip, cull_mode: None, ..default() },
        fragment: Some(FragmentState { shader: SHADER, shader_defs: defs(&[(*skinned, "SKINNED"), (*msaa, "MSAA")]), entry_point: Some("way".into()),
            targets: vec![Some(ColorTargetState { format: FORMAT, blend: None, write_mask: ColorWrites::ALL })], ..default() }),
        ..default()
    }))
}

/// A camera in one frame, for the objects: places are counted from it, so small numbers keep their precision far from the
/// middle of the world.
struct View { at: Vec3A, view_from_world: Mat3A, clip_from_view: Mat4 }
impl View {
    fn new(e: &Eye) -> Self { Self { at: e.world_from_view.translation, view_from_world: e.world_from_view.matrix3.inverse(), clip_from_view: e.clip_from_view } }
    fn see(&self, at: Vec3A) -> Vec3A { self.view_from_world * (at - self.at) }
    fn clip(&self, m: &Affine3A) -> Mat4 { self.clip_from_view * Mat4::from(Affine3A { matrix3: self.view_from_world * m.matrix3, translation: self.see(m.translation) }) }
    /// The half size of a ball on the picture, in parts of half its height. None = out of the picture.
    fn ball(&self, middle: Vec3A, radius: f32) -> Option<f32> {
        let v = self.see(middle).extend(1.0);
        let rows = self.clip_from_view.transpose();
        for side in [rows.w_axis + rows.x_axis, rows.w_axis - rows.x_axis, rows.w_axis + rows.y_axis, rows.w_axis - rows.y_axis] {
            if side.dot(v) < -radius * side.truncate().length() { return None; }
        }
        let w = rows.w_axis.dot(v);
        (w > -radius).then(|| radius * rows.y_axis.y.abs() / w.max(0.01 * radius).max(1e-6))
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn prepare(mut cmd: Commands, movers: Res<Movers>, views: Query<(Entity, &ExtractedCamera, &Msaa, &Motion)>, meshes: Res<RenderAssets<RenderMesh>>, skins: Option<Res<SkinUniforms>>,
    (device, queue): (Res<RenderDevice>, Res<RenderQueue>), mut textures: ResMut<TextureCache>, cache: Res<PipelineCache>, pipe: Option<Res<Pipe>>, mut instances: ResMut<Instances>,
    small: Res<render_scale::Small>, mut made: Local<HashMap<Kind, Option<CachedRenderPipelineId>>>, mut known: Local<MainEntityHashMap<u32>>) {
    instances.0.clear();
    if views.is_empty() { known.clear(); return; }
    // A character has bones of the last frame only if it was there: new ones keep still for one frame.
    let bones: MainEntityHashMap<u32> = match skins.filter(|_| !skins_use_uniform_buffers(&device.limits())) {
        Some(s) => movers.0.iter().filter(|m| m.skinned).filter_map(|m| Some((m.entity, s.skin_index(m.entity)?))).collect(),
        None => default(),
    };
    let before_bones = std::mem::replace(&mut *known, bones.clone());
    for (e, cam, msaa, motion) in &views {
        let mut list: Vec<(f32, CachedRenderPipelineId, &Mover, Instance)> = vec![];
        if let (Some(pipe), Some(now), Some(before), Some(size), None) = (&pipe, &motion.now, &motion.before, cam.physical_target_size, &cam.viewport) {
            let (now, before, tall) = (View::new(now), View::new(before), size.y as f32 * 0.5);
            // How far from the depth of the picture a point can be: 0.3% of the distance, or 2 centimeters on an orthographic one.
            let near = if now.clip_from_view.w_axis.w == 1.0 { -0.02 * now.clip_from_view.z_axis.z.abs() } else { 0.003 };
            let aside = small.aside(e);
            let more = |bone: u32| vec4(near, aside.x, aside.y, bone as f32);
            for m in &movers.0 {
                let Some(mesh) = meshes.get(m.mesh) else { continue };
                let (big, instance) = if m.skinned {
                    let Some(first) = bones.get(&m.entity).filter(|i| before_bones.get(&m.entity) == Some(*i)) else { continue };
                    let world = Affine3A::IDENTITY;
                    (f32::MAX, Instance { now: now.clip(&world), before: before.clip(&world), more: more(*first), middle: m.pack.0.extend(0.0), half: m.pack.1.extend(0.0) })
                } else {
                    let radius = { let h = m.now.matrix3; h.x_axis.length().max(h.y_axis.length()).max(h.z_axis.length()) * m.size.1.length() };
                    let Some(big) = now.ball(m.now.transform_point3a(m.size.0), radius) else { continue };
                    // Its own way, without the camera's: less than a tenth of a pixel is nothing.
                    let turn = m.now.matrix3 - m.before.matrix3;
                    let way = m.now.translation.distance(m.before.translation) + (turn.x_axis.length() + turn.y_axis.length() + turn.z_axis.length()) * m.size.1.length();
                    if big * tall < 1.0 || way * big / radius.max(1e-6) * tall < 0.1 { continue; }
                    let short = mesh.layout.0.get_attribute_compression().contains(MeshAttributeCompressionFlags::COMPRESS_POSITION);
                    let unpack = if short { Affine3A { matrix3: Mat3A::from_diagonal(m.pack.1.into()), translation: m.pack.0 } } else { Affine3A::IDENTITY };
                    (big, Instance { now: now.clip(&(m.now * unpack)), before: before.clip(&(m.before * unpack)), more: more(0), middle: Vec4::ZERO, half: Vec4::ONE })
                };
                let topology = mesh.primitive_topology();
                let strip = match topology { PrimitiveTopology::TriangleList => None, PrimitiveTopology::TriangleStrip => mesh.index_format(), _ => continue };
                let kind = (mesh.layout.clone(), topology, strip, m.skinned, msaa.samples() > 1);
                let Some(id) = *made.entry(kind).or_insert_with_key(|k| pipeline(&cache, pipe, k)) else { continue };
                list.push((big, id, m, instance));
            }
        }
        if list.is_empty() { cmd.entity(e).remove::<Objects>(); continue; }
        if list.len() > MOST_OBJECTS { list.sort_by(|a, b| b.0.total_cmp(&a.0)); list.truncate(MOST_OBJECTS); }
        // Copies of the same mesh go in one drawing.
        list.sort_by_key(|l| (l.1.id(), l.2.mesh));
        let mut draws: Vec<Draw> = vec![];
        for (_, id, m, instance) in list {
            let at = instances.0.push(instance.packed()) as u32;
            match draws.last_mut() {
                Some(d) if d.pipeline == id && d.mesh == m.mesh => d.instances.end = at + 1,
                _ => draws.push(Draw { pipeline: id, mesh: m.mesh, skinned: m.skinned, instances: at..at + 1 }),
            }
        }
        let size = cam.physical_target_size.unwrap_or(UVec2::ONE);
        let image = textures.get(&device, TextureDescriptor {
            label: Some("forja_motion"), size: Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1,
            dimension: TextureDimension::D2, format: FORMAT, usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING, view_formats: &[],
        });
        cmd.entity(e).insert(Objects { image, draws, msaa: msaa.samples() > 1 });
    }
    if !instances.0.is_empty() { instances.0.write_buffer(&device, &queue); }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn pass(view: ViewQuery<(&Objects, &ViewDepthStencilTexture)>, pipe: Res<Pipe>, cache: Res<PipelineCache>, instances: Res<Instances>, meshes: Res<RenderAssets<RenderMesh>>,
    memory: Res<MeshAllocator>, skins: Option<Res<SkinUniforms>>, device: Res<RenderDevice>, mut ctx: RenderContext) {
    let (o, depth) = view.into_inner();
    let Some(each) = instances.0.buffer() else { return };
    let depth_view = depth.texture().create_view(&TextureViewDescriptor { aspect: TextureAspect::DepthOnly, ..default() });
    let depth = device.create_bind_group("forja_motion_depth", &cache.get_bind_group_layout(&pipe.depth[o.msaa as usize]), &BindGroupEntries::single(&depth_view));
    let bones = skins.filter(|_| o.draws.iter().any(|d| d.skinned)).map(|s| device.create_bind_group("forja_motion_bones", &cache.get_bind_group_layout(&pipe.bones),
        &BindGroupEntries::sequential((s.current_buffer.as_entire_binding(), s.prev_buffer.as_entire_binding()))));
    let follow_the_camera = LinearRgba::new(16.0, 16.0, 0.0, 0.0).into();
    let mut rp = ctx.begin_tracked_render_pass(RenderPassDescriptor { label: Some("forja_motion"), color_attachments: &[Some(RenderPassColorAttachment {
        view: &o.image.default_view, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(follow_the_camera), store: StoreOp::Store } })], ..default() });
    rp.set_bind_group(0, &depth, &[]);
    rp.set_vertex_buffer(1, each.slice(..));
    for d in &o.draws {
        let (Some(pipeline), Some(mesh), Some(points)) = (cache.get_render_pipeline(d.pipeline), meshes.get(d.mesh), memory.mesh_vertex_slice(&d.mesh)) else { continue };
        if d.skinned { let Some(b) = &bones else { continue }; rp.set_bind_group(1, b, &[]); }
        rp.set_render_pipeline(pipeline);
        rp.set_vertex_buffer(0, points.buffer.slice(..));
        match &mesh.buffer_info {
            RenderMeshBufferInfo::Indexed { count, index_format } => {
                let Some(order) = memory.mesh_index_slice(&d.mesh) else { continue };
                rp.set_index_buffer(order.buffer.slice(..), *index_format);
                rp.draw_indexed(order.range.start..order.range.start + count, points.range.start as i32, d.instances.clone());
            }
            RenderMeshBufferInfo::NonIndexed => rp.draw(points.range.clone(), d.instances.clone()),
        }
    }
}

/// A camera that went from one place to another in some time, for the tests of who uses it.
#[cfg(test)]
pub(crate) fn went(before: Transform, now: Transform, seconds: f32) -> Motion {
    use bevy::camera::CameraProjection;
    let [before, now] = [before, now].map(|t| Some(Eye { world_from_view: t.compute_affine(), clip_from_view: PerspectiveProjection::default().get_clip_from_view() }));
    Motion { now, before, step: 0.0, seconds }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::camera::CameraProjection;

    fn eye(at: Vec3, look: Vec3, fov: f32) -> Eye {
        let lens = PerspectiveProjection { fov, aspect_ratio: 1.7, near: 0.1, ..default() };
        Eye { world_from_view: Transform::from_translation(at).looking_at(look, Vec3::Y).compute_affine(), clip_from_view: lens.get_clip_from_view() }
    }
    /// Where a point of the world is on the picture of a camera: x and y from -1 to 1, and its depth.
    fn on(e: &Eye, p: Vec3) -> Vec3 { e.clip_from_view.project_point3(e.world_from_view.inverse().transform_point3(p)) }

    /// The matrix of the shader takes a pixel back to where it was, near and far, turning, walking and with zoom, and also
    /// very far from the middle of the world.
    #[test]
    fn the_camera_knows_where_each_pixel_was() {
        for middle in [Vec3::ZERO, vec3(5000.0, 20.0, -7000.0)] {
            let (now, before) = (eye(middle + vec3(1.0, 2.0, 3.0), middle + vec3(0.0, 1.5, -9.0), 0.9), eye(middle + vec3(0.7, 2.1, 3.4), middle + vec3(0.6, 1.0, -9.0), 1.0));
            let m = Motion { now: Some(now), before: Some(before), ..default() }.before_from_now().unwrap();
            for p in [vec3(0.0, 0.0, 0.0), vec3(2.0, 1.0, -8.0), vec3(-30.0, 12.0, -90.0)] {
                let (a, b) = (on(&now, middle + p), on(&before, middle + p));
                let back = m.project_point3(a);
                // Half a thousandth of the picture: less than a third of a pixel of a phone.
                assert!((back.xy() - b.xy()).length() < 5e-4, "{middle} {p}: {back} and it was at {b}");
            }
            // The sky has depth 0 and only follows the turn, not the steps.
            let way = vec3(0.1, 0.2, -1.0).normalize();
            let sky = on(&now, middle + way * 1e6);
            let back = m.project_point3(vec3(sky.x, sky.y, 0.0));
            let b = on(&before, middle + way * 1e6);
            assert!((back.xy() - b.xy()).length() < 2e-3, "{middle}: the sky went to {back} and it was at {b}");
        }
    }

    #[test]
    fn a_jump_is_not_a_movement() {
        let mut w = World::new();
        w.insert_resource(Time::<Real>::default());
        let e = w.spawn((Camera::default(), GlobalTransform::default(), Motion::default())).id();
        let mut go = |t: Transform| { w.entity_mut(e).insert(GlobalTransform::from(t)); w.run_system_cached(eyes).unwrap(); w.get::<Motion>(e).unwrap().before.is_some() };
        assert!(!go(Transform::default()), "the first frame has nothing before it");
        assert!(go(Transform::from_xyz(0.0, 0.0, 1.0)));
        assert!(go(Transform::from_xyz(0.0, 0.0, 4.0)), "it goes faster and faster");
        assert!(!go(Transform::from_xyz(0.0, 0.0, 90.0)), "it was taken to another place");
        let mut turned = Transform::from_xyz(0.0, 0.0, 91.0);
        turned.rotate_y(2.0);
        assert!(!go(turned), "it looks at the other side");
        turned.rotate_y(0.2);
        assert!(go(turned));
    }

    /// Only what moved is in the list, with the place where it was. New objects and jumps are left out.
    #[test]
    fn the_list_has_what_moved() {
        let mut w = World::new();
        w.init_resource::<Moved>();
        w.insert_resource(FrameCount(7));
        let [a, _] = [0.0, 5.0].map(|x| w.spawn((Mesh3d::default(), GlobalTransform::from(Transform::from_xyz(x, 0.0, 0.0)))).id());
        let run = w.register_system(objects);
        let mut go = |x: f32| {
            w.entity_mut(a).get_mut::<GlobalTransform>().unwrap().set_if_neq(Transform::from_xyz(x, 0.0, 0.0).into());
            w.run_system(run).unwrap();
            w.resource_mut::<FrameCount>().0 += 1;
            w.resource::<Moved>().list.iter().map(|(e, at)| (*e, at.translation.x)).collect::<Vec<_>>()
        };
        assert!(go(0.0).is_empty(), "both are new");
        assert!(go(1.0).is_empty(), "its first step: nobody wrote down where it was");
        assert_eq!(go(2.0), [(a, 1.0)]);
        assert!(go(2.0).is_empty(), "it stopped");
        assert_eq!(go(3.0), [(a, 2.0)]);
        assert!(go(300.0).is_empty(), "it was taken to another place");
        assert_eq!(go(301.0), [(a, 300.0)]);
        // The camera that asked left for some frames: the old places are worth nothing.
        w.resource_mut::<FrameCount>().0 += 10;
        w.entity_mut(a).get_mut::<GlobalTransform>().unwrap().set_if_neq(Transform::from_xyz(302.0, 0.0, 0.0).into());
        w.run_system(run).unwrap();
        assert!(w.resource::<Moved>().list.is_empty());
    }

    #[test]
    fn a_fast_wheel_turns_less() {
        let now = Affine3A::from_scale_rotation_translation(Vec3::splat(0.4), Quat::from_rotation_x(1.0), vec3(3.0, 0.4, 0.0));
        let turn = |angle: f32| {
            let before = Affine3A::from_scale_rotation_translation(Vec3::splat(0.4), Quat::from_rotation_x(1.0 - angle), vec3(2.0, 0.4, 0.0));
            let held = less_turn(before, now);
            assert_eq!(held.translation, before.translation);
            let (scale, rotation, _) = held.to_scale_rotation_translation();
            assert!((scale - Vec3::splat(0.4)).length() < 1e-4);
            rotation.angle_between(Quat::from_rotation_x(1.0))
        };
        assert!((turn(0.3) - 0.3).abs() < 1e-3);
        assert!((turn(2.5) - MOST_TURN).abs() < 1e-3);
        // Squashed to nothing on one side: the place before stays as it is.
        let flat = Affine3A::from_scale(vec3(1.0, 0.0, 1.0));
        assert_eq!(less_turn(now, flat), now);
    }

    #[test]
    fn what_the_camera_does_not_see_is_left_out() {
        let v = View::new(&eye(Vec3::ZERO, Vec3::NEG_Z, 1.0));
        let big = v.ball(vec3a(0.0, 0.0, -10.0), 1.0).unwrap();
        assert!((big - 0.1 / 0.5f32.tan()).abs() < 1e-3, "{big}");
        assert!(v.ball(vec3a(0.0, 0.0, 5.0), 1.0).is_none(), "behind");
        assert!(v.ball(vec3a(60.0, 0.0, -10.0), 1.0).is_none(), "to the side");
        assert!(v.ball(vec3a(0.0, 0.0, 0.5), 2.0).is_some(), "around the camera");
        assert!(v.ball(vec3a(0.0, 6.0, -10.0), 1.0).is_some(), "a piece of it is on the top edge");
    }
}
