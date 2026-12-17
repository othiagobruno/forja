//! Particulas (docs/EFEITOS.md): simulacao em CPU, uma lista por emissor, e desenho com instancias: um
//! quadrado virado para a camera por particula, todas de um emissor numa chamada so, sem entidade por
//! particula. Sem placa de video (`forja run`, `forja bench`) a simulacao roda igual; so nao desenha.
//! Editor parado: nada anima. So o objeto com `Preview` roda, com o tempo real.
use crate::{core::{Blend, EmitShape, ParticlePreset}, *};
use bevy::{
    asset::RenderAssetUsages,
    core_pipeline::core_3d::{CORE_3D_DEPTH_FORMAT, Transparent3d, TransparentSortingInfo3d},
    ecs::{entity::EntityHashMap, system::{SystemParamItem, lifetimeless::{Read, SRes}}},
    image::Image,
    mesh::VertexBufferLayout,
    pbr::{MeshPipeline, MeshPipelineKey, MeshPipelineSystems, SetMeshViewBindGroup, ViewKeyCache},
    render::{
        Extract, ExtractSchedule, Render, RenderApp, RenderStartup, RenderSystems,
        render_asset::RenderAssets,
        render_phase::{AddRenderCommand, DrawFunctions, PhaseItem, PhaseItemExtraIndex, RenderCommand, RenderCommandResult, SetItemPipeline, TrackedRenderPass, ViewSortedRenderPhases},
        render_resource::{binding_types::{sampler, texture_2d}, *},
        renderer::{RenderDevice, RenderQueue},
        sync_world::{MainEntity, TemporaryRenderEntity},
        texture::GpuImage,
        view::ExtractedView,
    },
    shader::Shader,
};
use std::f32::consts::TAU;

/// Bytes por particula na placa de video: centro e tamanho, cor, eixo de alongar e giro.
const STRIDE: u64 = 48;

/// Teto de particulas vivas na cena toda e quanto de cada emissor a qualidade deixa sair.
#[derive(Resource, Clone, Copy, Debug)]
pub struct Quality { pub scale: f32, pub cap: usize }
impl Default for Quality { fn default() -> Self { Self::of(if MOBILE { core::Quality::Medium } else { core::Quality::High }) } }
const MOBILE: bool = cfg!(any(target_os = "android", target_os = "ios"));
impl Quality {
    /// Alta 1, media 0,5, baixa 0,25 de cada emissor; teto de 10 mil no computador e 4 mil no celular.
    pub fn of(q: core::Quality) -> Self {
        let scale = match q { core::Quality::Low => 0.25, core::Quality::Medium => 0.5, core::Quality::High => 1.0 };
        Self { scale, cap: if MOBILE { 4_000 } else { 10_000 } }
    }
}

#[derive(Component)]
pub struct Emitter {
    pub def: core::Particles,
    /// Particulas pedidas de uma vez (rajada do comeco e emit(id, n)).
    pub burst: u32,
    /// Desligado, a taxa para; as que ja sairam terminam a vida.
    pub on: bool,
    /// Objeto da cena dono deste emissor (o proprio, ou quem chamou emit(id, estilo)).
    owner: String,
    debt: f32,
    rng: u32,
    ps: Vec<P>,
    inst: Vec<Vec4>,
    order: Vec<(u32, u32)>,
    from: LinearRgba,
    to: LinearRgba,
    image: Handle<Image>,
}
/// Efeito avulso de emit(id, estilo): some sozinho quando a ultima particula acaba.
#[derive(Component)]
pub struct Shot;
/// Previa no editor parado. Quem liga e desliga e o editor (objeto selecionado ou botao Previa).
#[derive(Component)]
pub struct Preview;

#[derive(Clone, Copy)]
struct P { pos: Vec3, vel: Vec3, age: f32, inv: f32, angle: f32, spin: f32, scale: f32 }

/// Ponto redondo e macio usado quando o emissor nao tem imagem.
#[derive(Resource, Clone, Default)]
struct Dot(Handle<Image>);
#[derive(Resource)]
struct ParticleShader(Handle<Shader>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Quality>().add_systems(Update, simulate);
    let dot = app.world_mut().get_resource_mut::<Assets<Image>>().map(|mut a| a.add(dot_image())).unwrap_or_default();
    app.insert_resource(Dot(dot));
    let Some(shader) = app.world_mut().get_resource_mut::<Assets<Shader>>().map(|mut s| s.add(Shader::from_wesl(include_str!("particles.wesl"), "forja/particles.wesl"))) else { return };
    let Some(r) = app.get_sub_app_mut(RenderApp) else { return };
    r.insert_resource(ParticleShader(shader))
        .init_resource::<SpecializedRenderPipelines<ParticlePipeline>>()
        .add_render_command::<Transparent3d, DrawParticles>()
        .add_systems(RenderStartup, init_pipeline.after(MeshPipelineSystems))
        .add_systems(ExtractSchedule, extract)
        .add_systems(Render, (queue.in_set(RenderSystems::QueueMeshes), prepare.in_set(RenderSystems::PrepareResources)));
}

fn dot_image() -> Image {
    const N: u32 = 64;
    let data = (0..N * N).flat_map(|i| {
        let (x, y) = ((i % N) as f32 + 0.5, (i / N) as f32 + 0.5);
        let d = (Vec2::new(x, y) / N as f32 * 2.0 - 1.0).length();
        let a = (1.0 - d).clamp(0.0, 1.0);
        [255, 255, 255, (a * a * (3.0 - 2.0 * a) * 255.0) as u8]
    }).collect();
    Image::new(Extent3d { width: N, height: N, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD)
}

/// Liga o emissor de um objeto da cena.
pub fn attach(world: &mut World, e: Entity, id: &str, def: &core::Particles) {
    let em = emitter(world, id, def.clone());
    world.entity_mut(e).insert(em);
}
fn emitter(world: &mut World, owner: &str, def: core::Particles) -> Emitter {
    let lin = |c: &str| { let c = spawn::color(c).to_linear(); let k = 1.0 + def.emissive.max(0.0); LinearRgba::new(c.red * k, c.green * k, c.blue * k, c.alpha) };
    let from = lin(&def.color);
    let to = def.color_end.as_deref().map_or(from, lin);
    let image = match &def.image { Some(p) => world.resource::<AssetServer>().load(p.clone()), None => world.resource::<Dot>().0.clone() };
    // Mesma semente do jogo, mesmo resultado (forja run com seed).
    let seed = script::with(world, |s| s.random()).to_bits() ^ owner.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
    Emitter { burst: def.burst, on: true, owner: owner.into(), debt: 0.0, rng: seed | 1, ps: vec![], inst: vec![], order: vec![], from, to, image, def }
}
/// emit(id, n): solta n particulas do emissor do objeto.
pub fn burst(world: &mut World, e: Entity, n: u32) { if let Some(mut m) = world.get_mut::<Emitter>(e) { m.burst += n; } }
/// emit(id, estilo): o efeito inteiro uma vez, no lugar do objeto. Nao precisa de particles no objeto.
pub fn shot(world: &mut World, e: Entity, owner: &str, p: ParticlePreset) {
    let Some(at) = world.get::<GlobalTransform>(e).map(|g| g.compute_transform()) else { return };
    let mut def = p.def();
    if def.burst == 0 { def.burst = (def.rate * 0.5).ceil() as u32; }
    def.rate = 0.0;
    let em = emitter(world, owner, def);
    world.spawn((em, Shot, Transform { scale: Vec3::ONE, ..at }, Visibility::default()));
}
/// set_emitter(id, estilo): troca o emissor do objeto por um estilo pronto; as particulas vivas continuam.
pub fn set_preset(world: &mut World, e: Entity, owner: &str, p: ParticlePreset) {
    let mut em = emitter(world, owner, p.def());
    if let Some(old) = world.get_mut::<Emitter>(e).map(|mut o| std::mem::take(&mut o.ps)) { em.ps = old; em.burst = 0; }
    world.entity_mut(e).insert(em);
}
pub fn set_on(world: &mut World, e: Entity, on: bool) { if let Some(mut m) = world.get_mut::<Emitter>(e) && m.on != on { m.on = on; } }

fn rnd(r: &mut u32) -> f32 { *r ^= *r << 13; *r ^= *r >> 17; *r ^= *r << 5; (*r >> 8) as f32 / 16_777_216.0 }
/// Direcao ao acaso dentro de um cone em volta de +Y, com abertura total `spread` graus (360 = todas).
fn cone(r: &mut u32, spread: f32) -> Vec3 {
    let half = (spread.clamp(0.0, 360.0) / 2.0).to_radians();
    let y = 1.0 - rnd(r) * (1.0 - half.cos());
    let s = (1.0 - y * y).max(0.0).sqrt();
    let a = rnd(r) * TAU;
    Vec3::new(s * a.cos(), y, s * a.sin())
}
fn born(d: &core::Particles, at: Vec3, rot: Quat, r: &mut u32) -> P {
    let aim = Quat::from_rotation_arc(Vec3::Y, (rot * Vec3::from(d.direction)).try_normalize().unwrap_or(Vec3::Y));
    let (off, dir) = match d.shape {
        EmitShape::Point => (Vec3::ZERO, aim * cone(r, d.spread)),
        EmitShape::Cone => {
            let (k, a) = (d.radius * rnd(r).sqrt(), rnd(r) * TAU);
            (aim * Vec3::new(k * a.cos(), 0.0, k * a.sin()), aim * cone(r, d.spread))
        }
        EmitShape::Sphere => { let u = cone(r, 360.0); (u * d.radius * rnd(r).cbrt(), u) }
        EmitShape::Box => ((rot * ((Vec3::new(rnd(r), rnd(r), rnd(r)) - 0.5) * Vec3::from(d.area))), aim * cone(r, d.spread)),
    };
    let life = d.lifetime.max(0.02) * (0.8 + 0.4 * rnd(r));
    P { pos: at + off, vel: dir * d.speed * (0.75 + 0.5 * rnd(r)), age: 0.0, inv: 1.0 / life, angle: rnd(r) * TAU, spin: rnd(r) * 2.0 - 1.0, scale: 0.7 + 0.6 * rnd(r) }
}

type Sim<'a> = (Entity, &'a mut Emitter, &'a GlobalTransform, Has<Preview>, Has<Shot>);
#[allow(clippy::too_many_arguments)]
fn simulate(mut cmd: Commands, mut q: Query<Sim>, time: Res<Time<Virtual>>, real: Res<Time<Real>>, edit: Option<Res<EditMode>>, flow: Res<Flow>, k: Res<Quality>,
    cams: Query<(&GlobalTransform, &Camera), With<Camera3d>>, sc: Res<script::Scripts>) {
    let editing = edit.is_some();
    if !editing && !matches!(*flow, Flow::Running) { return; }
    let dt = if editing { real.delta_secs().min(0.1) } else { time.delta_secs() };
    let eye = cams.iter().find(|(_, c)| c.is_active).map(|(g, _)| g.translation());
    let mut total: usize = q.iter().map(|x| x.1.ps.len()).sum();
    let mut counts: Vec<(String, u32)> = vec![];
    for (e, mut em, g, preview, shot) in &mut q {
        if editing && !preview {
            if !em.ps.is_empty() || !em.inst.is_empty() { em.ps.clear(); em.inst.clear(); }
            continue;
        }
        if dt > 0.0 { step(&mut em, g, dt, &k, &mut total, eye); }
        if shot && em.ps.is_empty() && em.burst == 0 { cmd.entity(e).despawn(); }
        if !editing { counts.push((em.owner.clone(), em.ps.len() as u32)); }
    }
    if editing || counts.is_empty() { return; }
    let mut s = sc.shared.lock().unwrap();
    s.particles.clear();
    for (o, n) in counts { *s.particles.entry(o).or_default() += n; }
}

fn step(em: &mut Emitter, g: &GlobalTransform, dt: f32, k: &Quality, total: &mut usize, eye: Option<Vec3>) {
    let Emitter { def: d, burst, on, debt, rng, ps, inst, order, from, to, .. } = em;
    if *on { *debt += d.rate * k.scale * dt; }
    let mut n = debt.floor() as usize;
    *debt -= n as f32;
    n += (std::mem::take(burst) as f32 * k.scale).ceil() as usize;
    let max = ((d.max_particles as f32 * k.scale).ceil() as usize).max(1);
    let n = n.min(max.saturating_sub(ps.len())).min(k.cap.saturating_sub(*total));
    let (_, rot, at) = g.to_scale_rotation_translation();
    for _ in 0..n { ps.push(born(d, at, rot, rng)); }
    *total += n;
    let (grav, drag, stretch) = (d.gravity * dt, (1.0 - d.drag * dt).max(0.0), d.stretch);
    let (s0, s1, c0, c1) = (d.size, d.size_end, Vec4::from_array(from.to_f32_array()), Vec4::from_array(to.to_f32_array()));
    inst.clear();
    let mut i = 0;
    while i < ps.len() {
        let p = &mut ps[i];
        p.age += dt * p.inv;
        if p.age >= 1.0 { ps.swap_remove(i); *total -= 1; continue; }
        p.vel.y += grav;
        p.vel *= drag;
        p.pos += p.vel * dt;
        p.angle += p.spin * dt;
        let t = p.age;
        inst.extend([p.pos.extend((s0 + (s1 - s0) * t) * p.scale), c0.lerp(c1, t), (p.vel * stretch).extend(p.angle)]);
        i += 1;
    }
    // Transparente comum precisa ir de tras para frente; somar luz nao liga para a ordem.
    if d.blend == Blend::Alpha && ps.len() > 1 && let Some(eye) = eye {
        order.clear();
        order.extend(inst.as_chunks::<3>().0.iter().enumerate().map(|(i, v)| (u32::MAX - v[0].truncate().distance_squared(eye).to_bits(), i as u32)));
        order.sort_unstable();
        let old = std::mem::take(inst);
        inst.extend(order.iter().flat_map(|(_, i)| old[*i as usize * 3..*i as usize * 3 + 3].iter().copied()));
    }
}

// ---------- Desenho ----------

#[derive(Component)]
struct Drawn { inst: Vec<Vec4>, add: bool, image: AssetId<Image>, center: Vec3 }

type Shown<'a> = (Entity, &'a Emitter, &'a GlobalTransform, Option<&'a InheritedVisibility>);
fn extract(mut cmd: Commands, q: Extract<Query<Shown>>) {
    for (e, em, g, vis) in &q {
        if em.inst.is_empty() || vis.is_some_and(|v| !v.get()) { continue; }
        cmd.spawn((Drawn { inst: em.inst.clone(), add: em.def.blend == Blend::Add, image: em.image.id(), center: g.translation() }, MainEntity::from(e), TemporaryRenderEntity::default()));
    }
}

#[derive(Resource)]
struct ParticlePipeline { mesh: MeshPipeline, layout: BindGroupLayoutDescriptor, shader: Handle<Shader> }
fn init_pipeline(mut cmd: Commands, mesh: Res<MeshPipeline>, shader: Res<ParticleShader>) {
    let layout = BindGroupLayoutDescriptor::new("forja particulas imagem", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT,
        (texture_2d(TextureSampleType::Float { filterable: true }), sampler(SamplerBindingType::Filtering))));
    cmd.insert_resource(ParticlePipeline { mesh: mesh.clone(), layout, shader: shader.0.clone() });
    cmd.insert_resource(Gpu { buf: RawBufferVec::new(BufferUsages::VERTEX), ranges: default(), groups: default() });
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Key { view: MeshPipelineKey, add: bool }
impl SpecializedRenderPipeline for ParticlePipeline {
    type Key = Key;
    fn specialize(&self, k: Key) -> RenderPipelineDescriptor {
        let view = self.mesh.get_view_layout(k.view.into());
        let tonemap = k.view.contains(MeshPipelineKey::TONEMAP_IN_SHADER);
        let attr = |i: u32| VertexAttribute { format: VertexFormat::Float32x4, offset: i as u64 * 16, shader_location: i };
        let add = BlendState {
            color: BlendComponent { src_factor: BlendFactor::SrcAlpha, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
            alpha: BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
        };
        RenderPipelineDescriptor {
            label: Some("forja particulas".into()),
            layout: vec![view.main_layout.clone(), self.layout.clone()],
            vertex: VertexState {
                shader: self.shader.clone(), entry_point: Some("vertex".into()), shader_defs: vec![], constants: vec![],
                buffers: vec![VertexBufferLayout { array_stride: STRIDE, step_mode: VertexStepMode::Instance, attributes: vec![attr(0), attr(1), attr(2)] }],
            },
            fragment: Some(FragmentState {
                shader: self.shader.clone(), entry_point: Some(if tonemap { "fragment_tonemap" } else { "fragment" }.into()),
                targets: vec![Some(ColorTargetState { format: k.view.target_format(), blend: Some(if k.add { add } else { BlendState::ALPHA_BLENDING }), write_mask: ColorWrites::ALL })],
                ..default()
            }),
            // Le a profundidade (some atras das paredes) mas nao escreve: as particulas nao se cortam.
            depth_stencil: Some(DepthStencilState { format: CORE_3D_DEPTH_FORMAT, depth_write_enabled: Some(false), depth_compare: Some(CompareFunction::GreaterEqual),
                stencil: default(), bias: default() }),
            multisample: MultisampleState { count: k.view.msaa_samples(), mask: !0, alpha_to_coverage_enabled: false },
            ..default()
        }
    }
}

#[derive(Resource)]
struct Gpu { buf: RawBufferVec<Vec4>, ranges: EntityHashMap<(u32, u32)>, groups: HashMap<AssetId<Image>, BindGroup> }

#[allow(clippy::too_many_arguments)]
fn prepare(gpu: Option<ResMut<Gpu>>, q: Query<(Entity, &Drawn)>, device: Res<RenderDevice>, queue: Res<RenderQueue>, images: Res<RenderAssets<GpuImage>>,
    pipe: Option<Res<ParticlePipeline>>, cache: Res<PipelineCache>) {
    let (Some(mut gpu), Some(pipe)) = (gpu, pipe) else { return };
    let gpu = &mut *gpu;
    gpu.ranges.clear();
    gpu.groups.clear();
    gpu.buf.clear();
    for (e, d) in &q {
        let Some(img) = images.get(d.image) else { continue };
        let start = (gpu.buf.len() / 3) as u32;
        gpu.buf.values_mut().extend_from_slice(&d.inst);
        gpu.ranges.insert(e, (start, (d.inst.len() / 3) as u32));
        if let std::collections::hash_map::Entry::Vacant(v) = gpu.groups.entry(d.image) {
            let layout = cache.get_bind_group_layout(&pipe.layout);
            v.insert(device.create_bind_group("forja particulas imagem", &layout, &BindGroupEntries::sequential((&img.texture_view, &img.sampler))));
        }
    }
    if !gpu.buf.is_empty() { gpu.buf.write_buffer(&device, &queue); }
}

#[allow(clippy::too_many_arguments)]
fn queue(fns: Res<DrawFunctions<Transparent3d>>, pipe: Option<Res<ParticlePipeline>>, mut pipes: ResMut<SpecializedRenderPipelines<ParticlePipeline>>, cache: Res<PipelineCache>,
    drawn: Query<(Entity, &MainEntity, &Drawn)>, mut phases: ResMut<ViewSortedRenderPhases<Transparent3d>>, views: Query<&ExtractedView>, keys: Res<ViewKeyCache>) {
    let Some(pipe) = pipe else { return };
    if drawn.is_empty() { return; }
    let f = fns.read().id::<DrawParticles>();
    for view in &views {
        let (Some(phase), Some(&vk)) = (phases.get_mut(&view.retained_view_entity), keys.get(&view.retained_view_entity)) else { continue };
        for (e, main, d) in &drawn {
            let pipeline = pipes.specialize(&cache, &pipe, Key { view: vk, add: d.add });
            phase.add_transient(Transparent3d { sorting_info: TransparentSortingInfo3d::Sorted { mesh_center: d.center, depth_bias: 0.0 }, entity: (e, *main),
                pipeline, draw_function: f, distance: 0.0, batch_range: 0..1, extra_index: PhaseItemExtraIndex::None, indexed: false });
        }
    }
}

type DrawParticles = (SetItemPipeline, SetMeshViewBindGroup<0>, DrawInstances);
struct DrawInstances;
impl<P: PhaseItem> RenderCommand<P> for DrawInstances {
    type Param = SRes<Gpu>;
    type ViewQuery = ();
    type ItemQuery = Read<Drawn>;
    fn render<'w>(item: &P, _: (), d: Option<&'w Drawn>, gpu: SystemParamItem<'w, '_, Self::Param>, pass: &mut TrackedRenderPass<'w>) -> RenderCommandResult {
        let gpu = gpu.into_inner();
        let (Some(d), Some(&(start, n)), Some(buf)) = (d, gpu.ranges.get(&item.entity()), gpu.buf.buffer()) else { return RenderCommandResult::Skip };
        let Some(group) = gpu.groups.get(&d.image) else { return RenderCommandResult::Skip };
        pass.set_bind_group(1, group, &[]);
        pass.set_vertex_buffer(0, buf.slice(start as u64 * STRIDE..(start + n) as u64 * STRIDE));
        pass.draw(0..6, 0..n);
        RenderCommandResult::Success
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(def: core::Particles, secs: f32) -> Emitter {
        let mut em = Emitter { burst: def.burst, on: true, owner: "t".into(), debt: 0.0, rng: 7, ps: vec![], inst: vec![], order: vec![], from: LinearRgba::WHITE, to: LinearRgba::WHITE, image: default(), def };
        let (mut total, k) = (0, Quality::of(core::Quality::High));
        let g = GlobalTransform::from_translation(Vec3::new(0.0, 1.0, 0.0));
        for _ in 0..(secs * 60.0) as usize { step(&mut em, &g, 1.0 / 60.0, &k, &mut total, Some(Vec3::new(0.0, 2.0, 8.0))); }
        assert_eq!(total, em.ps.len());
        em
    }
    #[test]
    fn taxa_e_vida_dao_o_numero_certo_de_vivas() {
        // 70 por segundo vivendo 0,9 s (0,72 a 1,08): perto de 63 vivas.
        let em = run(ParticlePreset::Fire.def(), 3.0);
        assert!((50..=76).contains(&em.ps.len()), "{}", em.ps.len());
        assert_eq!(em.inst.len(), em.ps.len() * 3);
    }
    #[test]
    fn rajada_sai_uma_vez_e_some() {
        let em = run(ParticlePreset::Explosion.def(), 0.5);
        assert!(em.ps.len() > 100);
        let em = run(ParticlePreset::Explosion.def(), 2.0);
        assert!(em.ps.is_empty() && em.burst == 0);
    }
    #[test]
    fn limite_e_qualidade_seguram_o_celular() {
        let mut d = ParticlePreset::Rain.def();
        d.max_particles = 300;
        // Nascem ate o limite; as que morrem no passo abrem vaga para o proximo.
        let n = run(d.clone(), 2.0).ps.len();
        assert!((280..=300).contains(&n), "{n}");
        let mut em = Emitter { burst: 0, on: true, owner: "t".into(), debt: 0.0, rng: 7, ps: vec![], inst: vec![], order: vec![], from: LinearRgba::WHITE, to: LinearRgba::WHITE, image: default(), def: d };
        let (mut total, k) = (0, Quality { scale: 0.25, cap: 50 });
        for _ in 0..120 { step(&mut em, &GlobalTransform::IDENTITY, 1.0 / 60.0, &k, &mut total, None); }
        assert_eq!(em.ps.len(), 50, "teto da cena vale mesmo com limite maior");
    }
    /// Custo da simulacao: `cargo test -p forja_runtime custo_10_mil -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn custo_10_mil() {
        for (nome, pre) in [("somar (chuva)", ParticlePreset::Rain), ("transparente com ordem (fumaca)", ParticlePreset::Smoke)] {
            let k = Quality::of(core::Quality::High);
            let mut d = pre.def();
            (d.max_particles, d.rate, d.lifetime) = (1000, 2000.0, 1.0);
            let mut ems: Vec<Emitter> = (0..10).map(|i| Emitter { burst: 0, on: true, owner: "t".into(), debt: 0.0, rng: 7 + i, ps: vec![], inst: vec![], order: vec![], from: LinearRgba::WHITE, to: LinearRgba::WHITE, image: default(), def: d.clone() }).collect();
            let (mut total, g, eye) = (0, GlobalTransform::IDENTITY, Some(Vec3::new(0.0, 2.0, 8.0)));
            let mut tempo = std::time::Duration::ZERO;
            for f in 0..600 {
                let t = std::time::Instant::now();
                for em in &mut ems { step(em, &g, 1.0 / 60.0, &k, &mut total, eye); }
                if f >= 120 { tempo += t.elapsed(); }
            }
            let ms = tempo.as_secs_f64() * 1000.0 / 480.0;
            println!("{nome}: {total} vivas, {ms:.3} ms por quadro, {:.1} ns por particula", ms * 1e6 / total as f64);
        }
    }
    #[test]
    fn transparente_sai_de_tras_para_frente() {
        let em = run(ParticlePreset::Smoke.def(), 2.0);
        let eye = Vec3::new(0.0, 2.0, 8.0);
        let d: Vec<f32> = em.inst.as_chunks::<3>().0.iter().map(|v| v[0].truncate().distance(eye)).collect();
        assert!(d.windows(2).all(|w| w[0] >= w[1]), "{d:?}");
    }
}
