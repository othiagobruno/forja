//! Particulas (docs/EFFECTS.md): simulacao em CPU, uma lista por emissor, e desenho com instancias: um
//! quadrado virado para a camera por particula, todas de um emissor numa chamada so, sem entidade por
//! particula. Sem placa de video (`forja run`, `forja bench`) a simulacao roda igual; so nao desenha.
//! Editor parado: nada anima. So o objeto com `Preview` roda, com o tempo real.
use crate::{core::{Blend, EmitFrom, EmitShape}, *};
use bevy::{
    asset::RenderAssetUsages,
    camera::primitives::{Frustum, Sphere},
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
    shader::{Shader, ShaderDefVal},
};
use std::f32::consts::{PI, TAU};

/// Bytes por particula na placa de video: centro e tamanho, cor, eixo de alongar e giro, chao e desenho.
const STRIDE: u64 = 64;
/// Sem chao embaixo.
const NO_FLOOR: f32 = -1.0e9;

/// Teto de particulas vivas na cena toda e quanto de cada emissor a qualidade deixa sair.
#[derive(Resource, Clone, Copy, Debug)]
pub struct Quality { pub scale: f32, pub cap: usize }
/// Vento da cena em m/s (settings.wind, set_wind no script): leva o que e leve, a chuva entorta.
#[derive(Resource, Default, Clone, Copy)]
pub struct Wind(pub Vec3);
pub fn set_wind(world: &mut World, v: Vec3) { world.insert_resource(Wind(v)); }
impl Default for Quality { fn default() -> Self { Self::of(if MOBILE { core::Quality::Medium } else { core::Quality::High }) } }
const MOBILE: bool = cfg!(any(target_os = "android", target_os = "ios"));
impl Quality {
    /// Alta 1, media 0,5, baixa 0,25 de cada emissor; teto de 10 mil no computador e 4 mil no celular.
    pub fn of(q: core::Quality) -> Self {
        let scale = match q { core::Quality::Low => 0.25, core::Quality::Medium => 0.5, core::Quality::High => 1.0 };
        Self { scale, cap: if MOBILE { 4_000 } else { 10_000 } }
    }
}

/// Emissor de um objeto: a camada principal (a da cena) e as extras do estilo.
#[derive(Component)]
pub struct Emitter {
    /// Particulas pedidas de uma vez para a camada principal (emit(id, n)).
    pub burst: u32,
    /// Desligado, a taxa para; as que ja sairam terminam a vida.
    pub on: bool,
    /// Objeto da cena dono deste emissor (o proprio, ou quem chamou emit(id, estilo)).
    owner: String,
    layers: Vec<Layer>,
    /// Altura do chao embaixo do emissor.
    floor: f32,
    /// Luz que o efeito solta ao redor (filha do emissor) e o relogio do piscar.
    lamp: Option<Entity>,
    clock: f32,
    /// Raio que as particulas alcancam (para saber se aparecem na tela); 0 = ainda nao medido.
    reach: f32,
    /// Onde o objeto estava no passo anterior: velocidade dele e o que segue junto (follow).
    last: Option<(Vec3, Quat)>,
    /// Semente do raio, igual para todas as camadas (o halo cai no mesmo zigue-zague).
    seed: u32,
}
impl Emitter {
    /// Still has something to show: emitting, a burst asked for, or particles alive (idle.rs).
    pub fn active(&self) -> bool { self.on || self.burst > 0 || self.layers.iter().any(|l| l.burst > 0 || !l.ps.is_empty()) }
}
struct Layer { def: core::Particles, clock: f32, heat: f32, burst: u32, debt: f32, rng: u32, ps: Vec<P>, inst: Vec<Vec4>, order: Vec<(u32, u32)>, colors: [Vec4; 3], mid: bool, image: Handle<Image>, tex: Option<(u32, u32)>, shade: f32,
    /// Onde particulas de outra camada bateram no chao: nascem aqui no proximo passo (respingo).
    pending: Vec<(Vec3, u32)>, hits: Vec<Vec3>,
    /// Raios que esta camada ja soltou (com a semente do emissor, da o mesmo desenho em todas as camadas).
    strikes: u32 }
impl Emitter { fn alive(&self) -> usize { self.layers.iter().map(|l| l.ps.len()).sum() } }
/// Efeito avulso de emit(id, estilo): some sozinho quando a ultima particula acaba.
#[derive(Component)]
pub struct Shot;
/// Luz que um efeito solta ao redor (fogo, explosao). Fica fora da conta de luz das proprias particulas.
#[derive(Component)]
pub struct Lamp;
/// Previa no editor parado. Quem liga e desliga e o editor (objeto selecionado ou botao Previa).
#[derive(Component)]
pub struct Preview;

#[derive(Clone, Copy)]
struct P { pos: Vec3, vel: Vec3, age: f32, inv: f32, angle: f32, spin: f32, scale: f32, seed: f32, hit: bool }

/// Desenhos prontos (ponto macio, fumaca, fogo, faisca, gota, bola de fogo), gerados uma vez numa imagem so.
#[derive(Resource, Clone, Default)]
struct Atlas(Handle<Image>);
#[derive(Resource)]
struct ParticleShader(Handle<Shader>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Quality>().add_systems(Update, simulate);
    let atlas = app.world_mut().get_resource_mut::<Assets<Image>>().map(|mut a| a.add(atlas())).unwrap_or_default();
    app.insert_resource(Atlas(atlas));
    let Some(shader) = app.world_mut().get_resource_mut::<Assets<Shader>>().map(|mut s| s.add(Shader::from_wesl(include_str!("particles.wesl"), "forja/particles.wesl"))) else { return };
    let Some(r) = app.get_sub_app_mut(RenderApp) else { return };
    r.insert_resource(ParticleShader(shader))
        .init_resource::<SpecializedRenderPipelines<ParticlePipeline>>()
        .add_render_command::<Transparent3d, DrawParticles>()
        .add_systems(RenderStartup, init_pipeline.after(MeshPipelineSystems))
        .add_systems(ExtractSchedule, extract)
        .add_systems(Render, (queue.in_set(RenderSystems::QueueMeshes), prepare.in_set(RenderSystems::PrepareResources)));
}

// ---------- Desenhos prontos ----------

/// Imagem unica com todos os desenhos: 8 colunas x 4 linhas de 128 px. Os de cima sao parados; fumaca,
/// fogo e bola de fogo tem 8 quadros cada, tocados ao longo da vida da particula (a chama ondula e afina,
/// a fumaca se enrola e se desfaz).
const TILE: u32 = 128;
const COLS: u32 = 8;
const ROWS: u32 = 4;
/// Primeiro quadro e quantidade de quadros de cada desenho pronto.
fn frames(t: core::ParticleTexture) -> (u32, u32) {
    use crate::core::ParticleTexture as T;
    match t { T::Soft => (0, 1), T::Sparks => (1, 1), T::Water => (2, 1), T::Leaves => (3, 1), T::Sparkle => (4, 1), T::Ring => (5, 1),
        T::Smoke => (8, 8), T::Fire => (16, 8), T::Explosion => (24, 8) }
}
fn hash(x: i32, y: i32, z: i32, s: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263) ^ (z as u32).wrapping_mul(2_147_483_647) ^ s.wrapping_mul(2_246_822_519);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    (h ^ (h >> 16)) as f32 / u32::MAX as f32
}
/// Ruido de valor em 3D: x e y no desenho, z no tempo (quadro).
fn noise(x: f32, y: f32, z: f32, s: u32) -> f32 {
    let (ix, iy, iz) = (x.floor() as i32, y.floor() as i32, z.floor() as i32);
    let f = |v: f32| { let t = v - v.floor(); t * t * (3.0 - 2.0 * t) };
    let (u, v, w) = (f(x), f(y), f(z));
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let plane = |k: i32| l(l(hash(ix, iy, k, s), hash(ix + 1, iy, k, s), u), l(hash(ix, iy + 1, k, s), hash(ix + 1, iy + 1, k, s), u), v);
    l(plane(iz), plane(iz + 1), w)
}
fn fbm(x: f32, y: f32, z: f32, s: u32) -> f32 { (0..4).map(|o| { let k = (1 << o) as f32; noise(x * k, y * k, z * k, s + o) / k }).sum::<f32>() / 1.875 }
fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// Brilho e transparencia de cada desenho; x e y de -1 a 1, y para cima; `z` de 0 a 1 ao longo dos quadros.
fn texel(tile: u32, x: f32, y: f32) -> (f32, f32) {
    let r = (x * x + y * y).sqrt();
    let z = (tile % 8) as f32 / 7.0;
    match tile {
        // Ponto macio
        0 => (1.0, smooth(1.0, 0.0, r).powf(1.6)),
        // Faisca: miolo forte e halo
        1 => (1.0, ((-r * r * 28.0).exp() + 0.35 * (-r * r * 5.0).exp()).min(1.0) * smooth(1.0, 0.8, r)),
        // Gota: borda mais densa e um reflexo
        2 => {
            let spec = (-((x + 0.32).powi(2) + (y - 0.32).powi(2)) * 55.0).exp();
            ((0.75 + 0.25 * spec).min(1.0), (smooth(1.0, 0.82, r) * (0.45 + 0.35 * smooth(0.3, 0.95, r)) + spec * 0.9).min(1.0))
        }
        // Folha: ponta fina, nervura no meio
        3 => {
            let w = 0.42 * (1.0 - (y / 0.88).powi(2)).max(0.0).sqrt() * (1.0 - 0.25 * y);
            let d = (x.abs() / w.max(0.01)).max(y.abs() / 0.88);
            let vein = (-x * x * 900.0).exp() * 0.25;
            (0.85 - vein + 0.1 * y, smooth(1.0, 0.85, d))
        }
        // Estrela de quatro pontas (brilho de moeda, magia)
        4 => {
            let a = (-r * r * 30.0).exp().max((-(x * x * 500.0 + y * y * 2.5)).exp()).max((-(y * y * 500.0 + x * x * 2.5)).exp());
            (1.0, (a * smooth(1.0, 0.7, r)).min(1.0))
        }
        // Anel que abre (onda de impacto, cura)
        5 => (1.0, (-((r - 0.74) / 0.09).powi(2)).exp() * smooth(1.0, 0.92, r)),
        // Fumaca: nuvem que se enrola, sobe e se desfaz
        8..=15 => {
            let n = fbm(x * 1.8 + 7.3, y * 1.8 + 2.1 - z * 0.8, z * 1.3, 11);
            let fine = fbm(x * 4.0 - 1.3, y * 4.0 - z * 1.5, z * 2.0, 13);
            let mask = smooth(1.0, 0.1, r * (1.0 + 0.12 * z) + (n - 0.5) * (0.7 + 0.3 * z));
            ((0.62 + 0.45 * (n * 0.7 + fine * 0.3) + 0.08 * y).min(1.0), (mask * (0.75 + 0.9 * n) - 0.2 * z * (1.0 - fine)).clamp(0.0, 1.0))
        }
        // Fogo: lingua que sobe ondulando, base redonda e ponta fina que se rasga
        16..=23 => {
            let h = (y + 1.0) * 0.5;
            let sway = (fbm(y * 1.3 - z * 2.0, 0.5 + z, z, 29) - 0.5) * 0.7 * h;
            let xs = x - sway;
            let base = if y < -0.55 { (1.0 - ((y + 0.55) / 0.35).powi(2)).max(0.0).sqrt() } else { 1.0 };
            let w = 0.6 * (1.0 - h).max(0.0).powf(0.6) * base * (1.0 - 0.2 * z) + 0.001;
            let shape = smooth(1.0, 0.25, xs.abs() / w);
            let n = fbm(xs * 2.5 + 3.7, y * 1.6 - z * 2.4, z * 1.1, 23);
            let a = shape * smooth(0.15, 0.55, n + 0.75 - h * (0.9 + 0.4 * z));
            ((0.65 + 0.45 * smooth(0.9, 0.1, xs.abs() / w) * (1.0 - 0.4 * h)).min(1.0), a)
        }
        // Bola de fogo: couve-flor com borda firme e dobras que escurecem
        _ => {
            let n = fbm(x * 2.4 + 1.7, y * 2.4 - 3.3, z * 0.9, 37);
            let fine = fbm(x * 5.0 - 2.2, y * 5.0 + 4.4, z * 1.4, 41);
            let a = smooth(0.0, 0.18, (1.0 - r) * 1.1 + (n - 0.5) * 0.9 - 0.12 - 0.2 * z);
            ((0.45 + 0.55 * smooth(0.25 + 0.15 * z, 0.75, fine * 0.6 + n * 0.4) + 0.1 * y).clamp(0.0, 1.0), a)
        }
    }
}
fn atlas() -> Image {
    let (w, h) = (TILE * COLS, TILE * ROWS);
    let mut data = vec![0u8; (w * h * 4) as usize];
    for t in (0..6u32).chain(8..32) {
        let (ox, oy) = ((t % COLS) * TILE, (t / COLS) * TILE);
        for j in 0..TILE {
            for i in 0..TILE {
                let (x, y) = ((i as f32 + 0.5) / TILE as f32 * 2.0 - 1.0, 1.0 - (j as f32 + 0.5) / TILE as f32 * 2.0);
                let (v, a) = texel(t, x, y);
                let k = (((oy + j) * w + ox + i) * 4) as usize;
                let v = (v * 255.0) as u8;
                data[k..k + 4].copy_from_slice(&[v, v, v, (a * 255.0) as u8]);
            }
        }
    }
    Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD)
}

// ---------- Simulacao ----------

/// Liga o emissor de um objeto da cena.
pub fn attach(world: &mut World, e: Entity, id: &str, def: &core::Particles) {
    let mut em = emitter(world, id, def, false);
    // Num vehicle as particulas saem das rodas conforme ele anda: nada de nuvem parada na largada.
    if world.get::<crate::vehicle::Vehicle>(e).is_some() { for l in &mut em.layers { l.burst = 0; } }
    world.entity_mut(e).insert(em);
}
fn emitter(world: &mut World, owner: &str, def: &core::Particles, shot: bool) -> Emitter {
    let mut defs = vec![def.clone()];
    // As camadas extras vem do arquivo do efeito (projeto ou biblioteca) e nao mudam com os campos da cena.
    if let Some(p) = def.preset.as_deref().and_then(core::particles::preset) { defs.extend(p.layers.iter().skip(1).cloned()); }
    let layers = defs.into_iter().enumerate().map(|(i, mut d)| {
        if shot { if d.burst == 0 { d.burst = (d.rate * 0.5).ceil() as u32; } d.rate = 0.0; }
        layer(world, owner, i, d)
    }).collect();
    let seed = owner.bytes().fold(2_166_136_261u32, |h, b| (h ^ b as u32).wrapping_mul(16_777_619)) ^ script::with(world, |s| s.random()).to_bits();
    Emitter { burst: 0, on: true, owner: owner.into(), layers, floor: NO_FLOOR, lamp: None, clock: 0.0, reach: 0.0, last: None, seed }
}
/// Cores linear (inicio, meio, fim), ja com o brilho proprio.
fn colors(def: &core::Particles) -> [Vec4; 3] {
    let lin = |c: &str| { let c = spawn::color(c).to_linear(); let k = 1.0 + def.emissive.max(0.0); Vec4::new(c.red * k, c.green * k, c.blue * k, c.alpha) };
    let from = lin(&def.color);
    let to = def.color_end.as_deref().map_or(from, lin);
    [from, def.color_mid.as_deref().map_or((from + to) * 0.5, lin), to]
}
fn layer(world: &mut World, owner: &str, i: usize, def: core::Particles) -> Layer {
    let (image, tex) = match &def.image { Some(p) => (world.resource::<AssetServer>().load(p.clone()), None), None => (world.resource::<Atlas>().0.clone(), Some(frames(def.texture))) };
    let shade = if def.image.is_none() && def.blend == Blend::Alpha && matches!(def.texture, core::ParticleTexture::Smoke | core::ParticleTexture::Explosion) { 1.0 } else { 0.0 };
    // Deitada no chao: o desenho le 4 a mais.
    let shade = shade + if def.flat { 4.0 } else { 0.0 };
    // Mesma semente do jogo, mesmo resultado (forja run com seed).
    let seed = script::with(world, |s| s.random()).to_bits() ^ owner.bytes().fold(2_166_136_261u32 ^ i as u32, |h, b| (h ^ b as u32).wrapping_mul(16_777_619));
    Layer { clock: 0.0, heat: 0.0, burst: def.burst, debt: 0.0, rng: seed | 1, ps: vec![], inst: vec![], order: vec![], colors: colors(&def), mid: def.color_mid.is_some(), image, tex, shade, pending: vec![], hits: vec![], strikes: 0, def }
}
/// emit(id, n): solta n particulas da camada principal do emissor do objeto.
pub fn burst(world: &mut World, e: Entity, n: u32) { if let Some(mut m) = world.get_mut::<Emitter>(e) { m.burst += n; } }
/// emit(id, efeito): o efeito inteiro uma vez, no lugar do objeto. Nao precisa de particles no objeto.
pub fn shot(world: &mut World, e: Entity, owner: &str, name: &str) {
    let Some(at) = world.get::<GlobalTransform>(e).map(|g| g.compute_transform()) else { return };
    let Some((name, p)) = core::particles::find(name) else { return };
    let em = emitter(world, owner, &p.main(&name), true);
    world.spawn((em, Shot, Transform { scale: Vec3::ONE, ..at }, Visibility::default()));
}
/// set_emitter(id, efeito): troca o emissor do objeto por um efeito pronto; as particulas vivas terminam a vida.
pub fn set_preset(world: &mut World, e: Entity, owner: &str, name: &str) {
    let Some((name, p)) = core::particles::find(name) else { return };
    let mut em = emitter(world, owner, &p.main(&name), false);
    if let Some(mut old) = world.get_mut::<Emitter>(e) {
        for (n, o) in em.layers.iter_mut().zip(old.layers.iter_mut()) { n.ps = std::mem::take(&mut o.ps); n.burst = 0; }
    }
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
fn born(d: &core::Particles, at: Vec3, rot: Quat, floor: f32, r: &mut u32) -> P {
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
    let mut pos = at + off;
    if d.on_floor && floor > NO_FLOOR { pos.y = floor + 0.02; }
    let life = d.lifetime.max(0.02) * (0.8 + 0.4 * rnd(r));
    // Lingua de fogo fica de pe; o resto gira devagar.
    let upright = d.image.is_none() && d.texture == core::ParticleTexture::Fire;
    let (angle, spin) = if upright { ((rnd(r) - 0.5) * 0.5, 0.0) } else { (rnd(r) * TAU, rnd(r) * 2.0 - 1.0) };
    P { pos, vel: dir * d.speed * (0.75 + 0.5 * rnd(r)), age: 0.0, inv: 1.0 / life, angle, spin, scale: 0.7 + 0.6 * rnd(r), seed: rnd(r) * 100.0, hit: false }
}

type Sim<'a> = (Entity, &'a mut Emitter, &'a GlobalTransform, Has<Preview>, Has<Shot>);
type Cars<'w, 's> = Query<'w, 's, (&'static crate::vehicle::Vehicle, &'static Obj, &'static LinearVelocity, &'static AngularVelocity)>;
type Bodies<'w, 's> = Query<'w, 's, (&'static LinearVelocity, &'static AngularVelocity)>;

/// De onde as particulas saem: o centro do emissor, as rodas de um vehicle ou os pontos de contato (ponto, peso, velocidade herdada).
struct Source { rot: Quat, points: Vec<(Vec3, f32, Vec3)>, seed: u32 }

/// Num vehicle, cada roda no chao solta particulas. Com wheel_slip, pelo quanto a roda derrapa (de lado, freada
/// forte, arrancada); com wheels, pela velocidade.
fn wheels(e: Entity, g: &GlobalTransform, skid: bool, cars: &Cars, index: &Index, all: &Query<&GlobalTransform>) -> Option<Source> {
    let (car, o, lin, ang) = cars.get(e).ok()?;
    let def = o.def.components.vehicle.as_ref()?;
    let (_, rot, body) = g.to_scale_rotation_translation();
    let (right, fwd, up) = (rot * Vec3::X, rot * Vec3::NEG_Z, rot * Vec3::Y);
    let grounded = car.contacts > 0;
    let points = def.wheels.iter().filter_map(|w| {
        let id = if o.def.id.contains('#') { format!("{}/{}", o.def.id, w.object) } else { w.object.clone() };
        let at = all.get(*index.0.get(&id)?).ok()?.translation() - up * def.wheel_radius;
        let v = lin.0 + ang.0.cross(at - body);
        let (vf, vs) = (v.dot(fwd), v.dot(right).abs());
        let weight = if !grounded { 0.0 } else if skid {
            let side = ((vs - 1.2) / 4.0).clamp(0.0, 1.0);
            let brake = if vf.abs() > 4.0 { car.brake.clamp(0.0, 1.0) * 0.8 } else { 0.0 };
            let launch = if w.drive && car.throttle > 0.8 && vf.abs() < 5.0 { 0.6 } else { 0.0 };
            (side + brake + launch).min(1.5)
        } else { (vf.abs() / def.max_speed.max(1.0) * 1.5).min(1.0) };
        Some((at, weight, v * 0.15))
    }).collect();
    Some(Source { rot, points, seed: 0 })
}
/// emit_from contacts: sai de cada ponto onde o objeto encosta em outro deslizando, com a velocidade de
/// deslizar daquele ponto. Parado ou sem encostar, nada.
fn contacts(e: Entity, g: &GlobalTransform, bodies: &Bodies, touch: &Collisions) -> Option<Source> {
    let (lin, ang) = bodies.get(e).ok()?;
    let (_, rot, body) = g.to_scale_rotation_translation();
    let mut points = vec![];
    for pair in touch.collisions_with(e).filter(|p| p.is_touching()) {
        for m in &pair.manifolds {
            for c in m.points.iter().filter(|c| c.penetration > -0.02) {
                let at: Vec3 = c.point;
                let v = lin.0 + ang.0.cross(at - body);
                // So o que desliza raspa: tira a parte que vai contra a superficie.
                let n: Vec3 = m.normal;
                let slide = (v - n * v.dot(n)).length();
                let weight = ((slide - 1.0) / 8.0).clamp(0.0, 1.5);
                if weight > 0.0 { points.push((at, weight, v * 0.45)); }
            }
        }
    }
    Some(Source { rot, points, seed: 0 })
}
type Lights<'w, 's> = ((Option<Res<'w, GlobalAmbientLight>>, Option<Res<'w, crate::envmap::SkyLight>>), Query<'w, 's, (&'static DirectionalLight, &'static GlobalTransform)>, Query<'w, 's, (&'static PointLight, &'static GlobalTransform), Without<Lamp>>);
type Lamps<'w, 's> = Query<'w, 's, (&'static mut PointLight, &'static GlobalTransform), With<Lamp>>;
/// Luz que chega numa particula transparente (fumaca, poeira, gota), ja com a exposicao da camera:
/// sem isto ela brilharia sozinha numa cena escura. Conta ambiente, sol (com sombra: fumaca atras do predio
/// fica escura), lampadas e a luz dos efeitos (a fumaca do fogo fica laranja embaixo).
fn light_at(p: Vec3, ((amb, sky), dirs, points): &Lights, lamps: &Lamps, exposure: f32, shadow: impl Fn(Vec3) -> bool) -> Vec3 {
    let lin = |c: Color| { let l = c.to_linear(); Vec3::new(l.red, l.green, l.blue) };
    let mut lux = amb.as_ref().map_or(Vec3::ZERO, |a| lin(a.color) * a.brightness) + sky.as_ref().map_or(Vec3::ZERO, |s| s.mean());
    for (d, g) in dirs {
        let high = (-g.forward().y).max(0.0);
        let shade = if shadow(-g.forward().as_vec3()) { 0.25 } else { 1.0 };
        lux += lin(d.color) * d.illuminance * (0.35 + 0.65 * high) / PI * shade;
    }
    let mut point = |l: &PointLight, at: Vec3, near: f32| {
        let d2 = at.distance_squared(p).max(near);
        if d2 > l.range * l.range || l.intensity <= 0.0 { return; }
        let fade = 1.0 - (d2 / (l.range * l.range)).powi(2);
        lux += lin(l.color) * l.intensity / (4.0 * PI * d2) / PI * fade;
    };
    for (l, g) in points { point(l, g.translation(), 0.25); }
    // A luz do proprio efeito nasce dentro dele: conta como se viesse de um metro.
    for (l, g) in lamps { point(l, g.translation(), 1.0); }
    (lux * exposure).min(Vec3::splat(3.0))
}
/// Zigue-zague do raio, do objeto ate o chao embaixo dele (ou 40 m abaixo): divide ao meio e empurra o meio
/// para o lado, varias vezes; e um galho que sai do meio. Mesma semente e mesmo numero = mesmo desenho.
fn bolt(src: &Source, floor: f32, n: usize, strike: u32) -> Vec<(Vec3, Vec3)> {
    let top = src.points.first().map_or(Vec3::ZERO, |p| p.0);
    let end = Vec3::new(top.x, if floor > NO_FLOOR { floor } else { top.y - 40.0 }, top.z);
    let mut r = (src.seed ^ strike.wrapping_mul(2_654_435_761)) | 1;
    let mut path = vec![top, end];
    let mut push = (top.y - end.y).abs() * 0.22;
    while path.len() <= n * 3 / 4 {
        let mut next = Vec::with_capacity(path.len() * 2);
        for w in path.windows(2) {
            let mid = (w[0] + w[1]) * 0.5 + Vec3::new(rnd(&mut r) - 0.5, (rnd(&mut r) - 0.5) * 0.3, rnd(&mut r) - 0.5) * push;
            next.extend([w[0], mid]);
        }
        next.push(*path.last().unwrap());
        path = next;
        push *= 0.55;
    }
    let mut seg: Vec<(Vec3, Vec3)> = path.windows(2).map(|w| (w[0], w[1])).collect();
    // Galho: sai de um ponto do meio, mais curto, para o lado e para baixo.
    let from = path[path.len() / 3 + (rnd(&mut r) * (path.len() / 3) as f32) as usize];
    let side = rnd(&mut r) * TAU;
    let dir = Vec3::new(side.cos(), -0.9, side.sin()).normalize();
    let len = (top.y - end.y).abs() * 0.25;
    let mut a = from;
    while seg.len() < n {
        let b = a + (dir + Vec3::new(rnd(&mut r) - 0.5, 0.0, rnd(&mut r) - 0.5) * 0.6) * (len / 6.0);
        seg.push((a, b));
        a = b;
    }
    seg
}
/// Quanto do efeito vale a pena soltar pela distancia da camera: cheio ate 25 m, um quarto a 60 m, nada depois de 120 m.
fn lod(d: f32) -> f32 {
    if d < 25.0 { 1.0 } else if d < 60.0 { 1.0 - 0.75 * (d - 25.0) / 35.0 } else { (0.25 * (1.0 - (d - 60.0) / 60.0)).max(0.0) }
}
/// Raio que as particulas do emissor alcancam, para saber se aparecem na tela.
fn reach(layers: &[Layer]) -> f32 {
    layers.iter().map(|l| {
        let d = &l.def;
        let life = d.lifetime.max(0.02) * 1.2;
        let shape = match d.shape { EmitShape::Box => Vec3::from(d.area).length() * 0.5, EmitShape::Point => 0.0, _ => d.radius };
        let travel = if d.drag > 0.0 { (d.speed / d.drag).min(d.speed * life) } else { d.speed * life };
        shape + travel + (0.5 * d.gravity.abs() * life * life).min(20.0) + d.size.max(d.size_end) + d.turbulence * life
    }).fold(1.0, f32::max).min(80.0)
}
/// Cameras 3D com o que a simulacao precisa: onde estao, se estao ligadas, exposicao e o que enxergam.
type Cams<'w, 's> = Query<'w, 's, (&'static GlobalTransform, &'static Camera, Option<&'static bevy::camera::Exposure>, Option<&'static Frustum>), crate::view::GameCam>;
#[allow(clippy::too_many_arguments)]
fn simulate(mut cmd: Commands, mut q: Query<Sim>, (time, real): (Res<Time<Virtual>>, Res<Time<Real>>), edit: Option<Res<EditMode>>, flow: Res<Flow>, k: Res<Quality>,
    cams: Cams, sc: Res<script::Scripts>, space: SpatialQuery, lights: Lights, mut lamps: Lamps,
    (cars, bodies): (Cars, Bodies), (index, all, parents): (Res<Index>, Query<&GlobalTransform>, Query<&ChildOf>), wind: Option<Res<Wind>>, touch: Collisions) {
    let editing = edit.is_some();
    if !editing && !matches!(*flow, Flow::Running) { return; }
    let dt = if editing { real.delta_secs().min(0.1) } else { time.delta_secs() };
    let cam = cams.iter().find(|(_, c, _, _)| c.is_active);
    let eye = cam.map(|(g, ..)| g.translation());
    let exposure = cam.and_then(|(_, _, x, _)| x.copied()).unwrap_or_default().exposure();
    let wind = wind.map_or(Vec3::ZERO, |w| w.0);
    let mut total: usize = q.iter().map(|x| x.1.alive()).sum();
    let mut counts: Vec<(String, u32)> = vec![];
    for (e, mut em, g, preview, shot) in &mut q {
        if editing && !preview {
            if em.layers.iter().any(|l| !l.ps.is_empty() || !l.inst.is_empty()) { for l in &mut em.layers { l.ps.clear(); l.inst.clear(); l.heat = 0.0; } }
            if let Some(mut p) = em.lamp.and_then(|x| lamps.get_mut(x).ok()) && p.0.intensity != 0.0 { p.0.intensity = 0.0; }
            continue;
        }
        if dt > 0.0 {
            let at = g.translation();
            // Longe solta menos; fora da tela solta um quarto e nem monta o desenho. Sem camera (teste), tudo.
            let (near, seen) = match cam {
                Some((cg, _, _, f)) if !editing => {
                    if em.reach <= 0.0 { em.reach = reach(&em.layers); }
                    let sphere = Sphere { center: at.into(), radius: em.reach };
                    (lod(cg.translation().distance(at)), f.is_none_or(|f| f.intersects_sphere(&sphere, true)))
                }
                _ => (1.0, true),
            };
            let kk = Quality { scale: k.scale * near * if seen { 1.0 } else { 0.25 }, cap: k.cap };
            // Chao embaixo do emissor: as particulas somem macias nele e, com hit_ground, quicam.
            // Fora o proprio objeto e quem o carrega: o brilho preso embaixo de algo acha o chao, nao o pai.
            let filter = SpatialQueryFilter::from_excluded_entities(std::iter::once(e).chain(parents.iter_ancestors(e).take(8)));
            em.floor = space.cast_ray(at + Vec3::Y * 0.05, Dir3::NEG_Y, 60.0, true, &filter).map_or(NO_FLOOR, |h| at.y + 0.05 - h.distance);
            // So o que nao tem brilho proprio recebe a luz da cena; a chama da explosao brilha sozinha.
            let lit_layer = |l: &Layer| l.def.blend == Blend::Alpha && l.def.emissive <= 0.0;
            let shadow = |sun: Vec3| Dir3::new(sun).is_ok_and(|d| space.cast_ray(at + sun * 1.5 + Vec3::Y * 0.5, d, 80.0, true, &filter).is_some());
            let lit = (seen && em.layers.iter().any(lit_layer)).then(|| light_at(at, &lights, &lamps, exposure, shadow));
            // De onde sai vem da camada principal (emit_from); o resto do efeito sai do mesmo lugar.
            let (from, by_speed, inherit) = em.layers.first().map_or((EmitFrom::Object, 0.0, 0.0), |l| (l.def.emit_from, l.def.rate_by_speed, l.def.inherit));
            let (_, rot, at) = g.to_scale_rotation_translation();
            // Quanto o objeto andou: o que segue junto (follow) anda e gira com ele; rate_by_speed solta pela velocidade.
            let (moved, turn) = em.last.map_or((Vec3::ZERO, Quat::IDENTITY), |(p, r)| (at - p, rot * r.inverse()));
            let (last_at, speed) = (em.last.map_or(at, |l| l.0), moved.length() / dt);
            em.last = Some((at, rot));
            for l in em.layers.iter_mut().filter(|l| l.def.follow) {
                for p in &mut l.ps { p.pos = at + turn * (p.pos - last_at); p.vel = turn * p.vel; }
            }
            let src = match from {
                EmitFrom::Contacts => contacts(e, g, &bodies, &touch),
                EmitFrom::Wheels | EmitFrom::WheelSlip => wheels(e, g, from == EmitFrom::WheelSlip, &cars, &index, &all),
                EmitFrom::Object => None,
            };
            let mut src = src.unwrap_or_else(|| {
                // Do objeto: com rate_by_speed, parado sai pouco; inherit leva parte do movimento dele.
                let w = if by_speed > 0.0 { (speed / by_speed).clamp(0.08, 1.0) } else { 1.0 };
                Source { rot, points: vec![(at, w, moved / dt * inherit)], seed: 0 }
            });
            src.seed = em.seed;
            let Emitter { burst, on, layers, floor, .. } = &mut *em;
            for i in 0..layers.len() {
                let l = &mut layers[i];
                if i == 0 { l.burst += std::mem::take(burst); }
                let light = if lit_layer(l) { lit } else { None };
                step(l, *on, &src, *floor, dt, &kk, &mut total, eye, light, wind, seen);
                // Respingo: onde esta camada bateu no chao, a camada alvo solta as suas.
                if let Some((t, n)) = l.def.on_hit && !l.hits.is_empty() {
                    let hits = std::mem::take(&mut l.hits);
                    if let Some(tl) = layers.get_mut(t) { tl.pending.extend(hits.into_iter().map(|h| (h, n))); }
                }
            }
        }
        lamp(&mut cmd, e, &mut em, &mut lamps, dt, &k, g.translation().y);
        let n = em.alive();
        if shot && n == 0 && em.layers.iter().all(|l| l.burst == 0) { cmd.entity(e).try_despawn(); }
        if !editing { counts.push((em.owner.clone(), n as u32)); }
    }
    if editing || counts.is_empty() { return; }
    let mut s = sc.shared.lock().unwrap();
    s.particles.clear();
    for (o, n) in counts { *s.particles.entry(o).or_default() += n; }
}

/// A luz do efeito segue o brilho da camada principal: a explosao acende e apaga, o fogo pisca.
fn lamp(cmd: &mut Commands, e: Entity, em: &mut Emitter, lamps: &mut Lamps, dt: f32, k: &Quality, at_y: f32) {
    let Some(main) = em.layers.first() else { return };
    let lumens = main.def.light;
    // Na qualidade baixa a luz extra sai: cada lampada custa no celular.
    if lumens <= 0.0 || k.scale <= 0.25 { return; }
    let Some(x) = em.lamp else {
        // O raio clareia de longe e a luz fica perto do chao, onde ele cai (o objeto esta no alto).
        let (range, y) = if main.def.bolt { (60.0, (em.floor - at_y).min(0.0) * 0.8 + 2.0) } else { ((lumens.sqrt() / 30.0).clamp(4.0, 20.0), 0.4) };
        em.lamp = Some(cmd.spawn((PointLight { intensity: 0.0, range, ..default() }, Transform::from_xyz(0.0, y, 0.0), Lamp, ChildOf(e))).id());
        return;
    };
    let Ok((mut p, _)) = lamps.get_mut(x) else { return };
    em.clock += dt;
    let t = em.clock;
    let flicker = if main.def.rate > 0.0 { 0.84 + 0.1 * (t * 13.1).sin() + 0.06 * (t * 29.7 + 1.3).sin() } else { 1.0 };
    let c = main.colors[1].truncate();
    let c = c / c.max_element().max(1e-3);
    let want = lumens * main.heat.min(1.5) * flicker;
    if (p.intensity - want).abs() > 1.0 { p.intensity = want; p.color = Color::linear_rgb(c.x, c.y, c.z); }
}

#[allow(clippy::too_many_arguments)]
fn step(l: &mut Layer, on: bool, src: &Source, floor: f32, dt: f32, k: &Quality, total: &mut usize, eye: Option<Vec3>, light: Option<Vec3>, wind: Vec3, draw: bool) {
    let Layer { def: d, clock, heat, burst, debt, rng, ps, inst, order, colors: [c0, c2, c1], mid, tex, shade, pending, hits, strikes, .. } = l;
    // Camada que espera: as faiscas da explosao saem depois da chama.
    *clock += dt;
    if *clock < d.delay { return; }
    let max = ((d.max_particles as f32 * k.scale).ceil() as usize).max(1);
    // Respingo do que bateu no chao na camada de cima.
    for (at, n) in pending.drain(..) {
        let n = ((n as f32 * k.scale).ceil() as usize).min(max.saturating_sub(ps.len())).min(k.cap.saturating_sub(*total));
        for _ in 0..n { ps.push(born(d, at, Quat::IDENTITY, floor, rng)); }
        *total += n;
    }
    // Nas rodas, a taxa vale por roda e segue o peso de cada uma; estilo de rajada (poeira) vira taxa.
    let wheel = src.points.len() > 1 || src.points.first().is_some_and(|p| p.2 != Vec3::ZERO);
    let rate = if wheel && d.rate <= 0.0 { d.burst as f32 * 3.0 } else { d.rate };
    let weight: f32 = src.points.iter().map(|p| p.1).sum();
    if on { *debt += rate * weight * k.scale * dt; }
    let mut n = debt.floor() as usize;
    *debt -= n as f32;
    let b = std::mem::take(burst);
    // No raio, a rajada e o tamanho (segmentos), nao a quantidade: uma rajada = um raio.
    let pulses = n + (b > 0) as usize;
    n += (b as f32 * k.scale).ceil() as usize;
    if d.bolt {
        // Raio: cada rajada (ou cada vez que a taxa completa um) e um zigue-zague inteiro, sem particula avulsa.
        for _ in 0..pulses.min(4) {
            *strikes += 1;
            let seg = bolt(src, floor, d.burst.max(4) as usize, *strikes);
            let room = max.saturating_sub(ps.len()).min(k.cap.saturating_sub(*total));
            for &(a, b) in seg.iter().take(room) {
                let mut p = born(d, (a + b) * 0.5, Quat::IDENTITY, floor, rng);
                // O eixo de alongar e o proprio segmento: a particula nao anda (ver abaixo).
                // Um pouco mais comprido que o segmento, para emendar sem falha entre um e outro.
                (p.vel, p.angle) = ((b - a) * 1.3, 0.0);
                ps.push(p);
            }
            *total += seg.len().min(room);
        }
    }
    let n = if d.bolt { 0 } else { n.min(max.saturating_sub(ps.len())).min(k.cap.saturating_sub(*total)) };
    for _ in 0..n {
        // Roda escolhida pelo peso: a que derrapa mais solta mais.
        let mut pick = rnd(rng) * weight;
        let &(at, _, vel) = src.points.iter().find(|p| { pick -= p.1; pick <= 0.0 }).or(src.points.first()).expect("at least one point");
        let mut p = born(d, at, src.rot, floor, rng);
        p.vel += vel;
        ps.push(p);
    }
    *total += n;
    let (grav, drag, stretch, turb) = (d.gravity * dt, (1.0 - d.drag * dt).max(0.0), d.stretch, d.turbulence * dt * 3.0);
    // Com vento, o ar anda: o freio puxa para a velocidade dele, so no plano (a queda continua a mesma).
    let air = (1.0 - (d.drag.max(0.0) + 0.3) * dt).max(0.0);
    let windy = wind != Vec3::ZERO;
    let (s0, s1) = (d.size, d.size_end);
    let ground = d.hit_ground && floor > NO_FLOOR;
    let splash = d.on_hit.is_some();
    inst.clear();
    let mut glow = 0.0;
    let mut i = 0;
    while i < ps.len() {
        let p = &mut ps[i];
        p.age += dt * p.inv;
        if p.age >= 1.0 { ps.swap_remove(i); *total -= 1; continue; }
        if d.bolt {
            // Segmento de raio fica parado; o vel guarda o segmento. Pisca forte e apaga.
            let t = p.age;
            let mut c = if *mid { if t < 0.35 { c0.lerp(*c2, t / 0.35) } else { c2.lerp(*c1, (t - 0.35) / 0.65) } } else { c0.lerp(*c1, t) };
            let b = 0.5 + 0.5 * (p.age / p.inv * d.blink * TAU).sin();
            c.w *= 0.25 + 0.75 * b * b;
            glow += c.w * c.truncate().max_element();
            i += 1;
            if draw { inst.extend([p.pos.extend((s0 + (s1 - s0) * t) * p.scale), c, p.vel.extend(0.0), Vec4::new(NO_FLOOR, -1.0, tex.map_or(-1.0, |t| t.0 as f32), *shade)]); }
            continue;
        }
        p.vel.y += grav;
        if turb > 0.0 {
            let t = p.age / p.inv + p.seed;
            p.vel += Vec3::new((t * 5.3).sin(), 0.35 * (t * 4.1).sin(), (t * 4.7).cos()) * turb;
        }
        if windy {
            p.vel.x = wind.x + (p.vel.x - wind.x) * air;
            p.vel.z = wind.z + (p.vel.z - wind.z) * air;
            p.vel.y = wind.y + (p.vel.y - wind.y) * drag;
        } else {
            p.vel *= drag;
        }
        p.pos += p.vel * dt;
        if ground && p.pos.y < floor + 0.01 {
            // Quica perdendo forca e escorrega com atrito; na primeira batida forte, respinga.
            p.pos.y = floor + 0.01;
            if splash && !p.hit && p.vel.y < -0.8 && hits.len() < 64 { p.hit = true; hits.push(p.pos); }
            p.vel.y = if p.vel.y < -0.4 { -p.vel.y * 0.35 } else { 0.0 };
            p.vel.x *= 0.6;
            p.vel.z *= 0.6;
        }
        p.angle += p.spin * dt;
        let t = p.age;
        // Cresce rapido e assenta; a cor passa pelo meio; aparece aos poucos para nao piscar.
        let size = (s0 + (s1 - s0) * (1.0 - (1.0 - t) * (1.0 - t))) * p.scale;
        let mut c = if *mid { if t < 0.35 { c0.lerp(*c2, t / 0.35) } else { c2.lerp(*c1, (t - 0.35) / 0.65) } } else { c0.lerp(*c1, t) };
        c.w *= (t / 0.06).min(1.0);
        if d.blink > 0.0 { let b = 0.5 + 0.5 * (p.age / p.inv * d.blink * TAU + p.seed).sin(); c.w *= b * b; }
        glow += c.w * c.truncate().max_element();
        i += 1;
        if !draw { continue; }
        if let Some(l) = light { c = (c.truncate() * l).extend(c.w); }
        // Quadro do desenho pela idade, com o proximo para misturar (sem saltos).
        let (tile, next) = match *tex {
            None => (-1.0, -1.0),
            Some((first, 1)) => (first as f32, first as f32),
            Some((first, n)) => { let f = t * (n - 1) as f32; let k = f.floor(); (first as f32 + k, (first as f32 + (k + 1.0).min((n - 1) as f32)) + (f - k).min(0.999)) }
        };
        inst.extend([p.pos.extend(size), c, (p.vel * stretch).extend(p.angle), Vec4::new(floor, next, tile, *shade)]);
    }
    // Brilho medio, para a luz do efeito: 1 = cheio como no estilo.
    let peak = c0.w.max(c2.w) * c0.truncate().max_element().max(c2.truncate().max_element());
    *heat = glow / peak.max(1e-3) / (d.burst as f32).max(d.rate * d.lifetime).max(1.0) / k.scale.max(0.01);
    // Transparente comum precisa ir de tras para frente; somar luz nao liga para a ordem.
    if draw && d.blend == Blend::Alpha && ps.len() > 1 && let Some(eye) = eye {
        order.clear();
        order.extend(inst.as_chunks::<4>().0.iter().enumerate().map(|(i, v)| (u32::MAX - v[0].truncate().distance_squared(eye).to_bits(), i as u32)));
        order.sort_unstable();
        let old = std::mem::take(inst);
        inst.extend(order.iter().flat_map(|(_, i)| old[*i as usize * 4..*i as usize * 4 + 4].iter().copied()));
    }
}

// ---------- Desenho ----------

#[derive(Component)]
struct Drawn { inst: Vec<Vec4>, add: bool, image: AssetId<Image>, center: Vec3 }

type Shown<'a> = (Entity, &'a Emitter, &'a GlobalTransform, Option<&'a InheritedVisibility>);
fn extract(mut cmd: Commands, q: Extract<Query<Shown>>, cams: Extract<Query<(&Camera, &bevy::camera::primitives::Frustum)>>) {
    for (e, em, g, vis) in &q {
        if vis.is_some_and(|v| !v.get()) { continue; }
        for l in em.layers.iter().filter(|l| !l.inst.is_empty()) {
            // Recorte pela visao (peca 20): camada que nenhuma camera ve nao vai para a placa.
            if !seen(&l.inst, &cams) { continue; }
            cmd.spawn((Drawn { inst: l.inst.clone(), add: l.def.blend == Blend::Add, image: l.image.id(), center: g.translation() }, MainEntity::from(e), TemporaryRenderEntity::default()));
        }
    }
}

/// Alguma camera ligada ve a esfera em volta destas particulas (posicao e tamanho na 1a linha de cada uma)?
fn seen(inst: &[Vec4], cams: &Query<(&Camera, &bevy::camera::primitives::Frustum)>) -> bool {
    let (mut lo, mut hi, mut big) = (Vec3::MAX, Vec3::MIN, 0.0f32);
    for p in inst.iter().step_by(4) { lo = lo.min(p.truncate()); hi = hi.max(p.truncate()); big = big.max(p.w); }
    let ball = bevy::camera::primitives::Sphere { center: ((lo + hi) * 0.5).into(), radius: (hi - lo).length() * 0.5 + big };
    cams.iter().any(|(c, f)| c.is_active && f.intersects_sphere(&ball, false))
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
        // Camera com DepthPrepass (qualidade alta): o desenho le a profundidade e some macio em qualquer objeto.
        let mut defs: Vec<ShaderDefVal> = vec![];
        if k.view.contains(MeshPipelineKey::DEPTH_PREPASS) {
            defs.push("DEPTH_PREPASS".into());
            if k.view.msaa_samples() > 1 { defs.push("MULTISAMPLED".into()); }
        }
        let attr = |i: u32| VertexAttribute { format: VertexFormat::Float32x4, offset: i as u64 * 16, shader_location: i };
        let add = BlendState {
            color: BlendComponent { src_factor: BlendFactor::SrcAlpha, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
            alpha: BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add },
        };
        RenderPipelineDescriptor {
            label: Some("forja particulas".into()),
            layout: vec![view.main_layout.clone(), self.layout.clone()],
            vertex: VertexState {
                shader: self.shader.clone(), entry_point: Some("vertex".into()), shader_defs: defs.clone(), constants: vec![],
                buffers: vec![VertexBufferLayout { array_stride: STRIDE, step_mode: VertexStepMode::Instance, attributes: vec![attr(0), attr(1), attr(2), attr(3)] }],
            },
            fragment: Some(FragmentState {
                shader: self.shader.clone(), entry_point: Some(if tonemap { "fragment_tonemap" } else { "fragment" }.into()), shader_defs: defs,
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
        let start = (gpu.buf.len() / 4) as u32;
        gpu.buf.values_mut().extend_from_slice(&d.inst);
        gpu.ranges.insert(e, (start, (d.inst.len() / 4) as u32));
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

    /// Camadas de um efeito da biblioteca.
    fn lib(n: &str) -> Vec<core::Particles> { core::particles::preset(n).unwrap().layers.clone() }
    fn layer_of(def: core::Particles, rng: u32) -> Layer {
        Layer { clock: 0.0, heat: 0.0, burst: def.burst, debt: 0.0, rng, ps: vec![], inst: vec![], order: vec![], colors: colors(&def), mid: def.color_mid.is_some(), image: default(), tex: Some(frames(def.texture)), shade: 0.0, pending: vec![], hits: vec![], strikes: 0, def }
    }
    fn run(def: core::Particles, secs: f32) -> Layer {
        let mut l = layer_of(def, 7);
        let (mut total, k) = (0, Quality::of(core::Quality::High));
        let g = Source { rot: Quat::IDENTITY, points: vec![(Vec3::new(0.0, 1.0, 0.0), 1.0, Vec3::ZERO)], seed: 0 };
        for _ in 0..(secs * 60.0) as usize { step(&mut l, true, &g, 0.0, 1.0 / 60.0, &k, &mut total, Some(Vec3::new(0.0, 2.0, 8.0)), None, Vec3::ZERO, true); }
        assert_eq!(total, l.ps.len());
        l
    }
    #[test]
    fn taxa_e_vida_dao_o_numero_certo_de_vivas() {
        // 100 por segundo vivendo 0,7 s (0,56 a 0,84): perto de 70 vivas.
        let l = run(lib("fire")[0].clone(), 3.0);
        assert!((54..=86).contains(&l.ps.len()), "{}", l.ps.len());
        assert_eq!(l.inst.len(), l.ps.len() * 4);
    }
    #[test]
    fn rajada_sai_uma_vez_e_some() {
        let l = run(lib("explosion")[0].clone(), 0.3);
        assert!(l.ps.len() > 20);
        let l = run(lib("explosion")[0].clone(), 2.0);
        assert!(l.ps.is_empty() && l.burst == 0);
    }
    #[test]
    fn explosao_cresce_primeiro_e_as_faiscas_saem_depois() {
        let faisca = lib("explosion")[3].clone();
        assert_eq!(run(faisca.clone(), 0.1).ps.len(), 0, "antes da chama crescer, nada de faisca");
        assert!(!run(faisca, 0.3).ps.is_empty());
        // A luz acende com a chama e depois apaga.
        let (cedo, tarde) = (run(lib("explosion")[0].clone(), 0.15).heat, run(lib("explosion")[0].clone(), 1.0).heat);
        assert!(cedo > 0.5 && tarde < cedo * 0.5, "{cedo} {tarde}");
    }
    #[test]
    fn estilos_tem_camadas_extras() {
        assert_eq!(lib("fire").len(), 4);
        assert_eq!(lib("explosion").len(), 5);
    }
    #[test]
    fn faisca_que_bate_no_chao_se_parte_em_menores() {
        let mut ls: Vec<Layer> = lib("sparks").into_iter().enumerate().map(|(i, d)| layer_of(d, 7 + i as u32)).collect();
        let (mut total, k) = (0, Quality::of(core::Quality::High));
        let g = Source { rot: Quat::IDENTITY, points: vec![(Vec3::new(0.0, 1.0, 0.0), 1.0, Vec3::ZERO)], seed: 0 };
        let mut most = 0;
        for _ in 0..90 {
            for i in 0..ls.len() {
                step(&mut ls[i], true, &g, 0.0, 1.0 / 60.0, &k, &mut total, None, None, Vec3::ZERO, true);
                if let Some((t, n)) = ls[i].def.on_hit { let h = std::mem::take(&mut ls[i].hits); ls[t].pending.extend(h.into_iter().map(|h| (h, n))); }
            }
            most = most.max(ls[2].ps.len());
        }
        assert!(most > 5, "estilhacos no chao: {most}");
        assert!(ls[2].ps.iter().all(|p| p.pos.y >= -0.05 && p.pos.y < 1.0), "nascem no chao, nao no emissor");
    }
    #[test]
    fn vento_leva_a_fumaca_e_longe_solta_menos() {
        let mut l = layer_of(lib("smoke")[0].clone(), 7);
        let (mut total, k) = (0, Quality::of(core::Quality::High));
        let g = Source { rot: Quat::IDENTITY, points: vec![(Vec3::ZERO, 1.0, Vec3::ZERO)], seed: 0 };
        for _ in 0..180 { step(&mut l, true, &g, NO_FLOOR, 1.0 / 60.0, &k, &mut total, None, None, Vec3::new(4.0, 0.0, 0.0), true); }
        let x = l.ps.iter().map(|p| p.pos.x).sum::<f32>() / l.ps.len() as f32;
        assert!(x > 1.5, "vai com o vento: {x}");
        assert_eq!((lod(10.0), lod(200.0)), (1.0, 0.0));
        assert!((lod(60.0) - 0.25).abs() < 1e-4);
        // Fora da tela: continuam vivas, sem montar desenho.
        step(&mut l, true, &g, NO_FLOOR, 1.0 / 60.0, &k, &mut total, None, None, Vec3::ZERO, false);
        assert!(!l.ps.is_empty() && l.inst.is_empty());
    }
    #[test]
    fn raio_vai_do_objeto_ate_o_chao_e_o_halo_cai_no_mesmo_lugar() {
        let ls = lib("lightning");
        let (mut total, k) = (0, Quality::of(core::Quality::High));
        let g = Source { rot: Quat::IDENTITY, points: vec![(Vec3::new(2.0, 20.0, -1.0), 1.0, Vec3::ZERO)], seed: 99 };
        let mut core = layer_of(ls[0].clone(), 7);
        let mut halo = layer_of(ls[1].clone(), 8);
        step(&mut core, true, &g, 0.0, 1.0 / 60.0, &k, &mut total, None, None, Vec3::ZERO, true);
        step(&mut halo, true, &g, 0.0, 1.0 / 60.0, &k, &mut total, None, None, Vec3::ZERO, true);
        assert_eq!(core.ps.len(), 34);
        let ends: Vec<Vec3> = core.ps.iter().flat_map(|p| [p.pos - p.vel * 0.5 / 1.3, p.pos + p.vel * 0.5 / 1.3]).collect();
        let (lo, hi) = ends.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v.y), hi.max(v.y)));
        assert!(lo.abs() < 0.01 && (hi - 20.0).abs() < 0.6, "do alto ate o chao: {lo} {hi}");
        assert!(core.ps.iter().zip(&halo.ps).all(|(a, b)| a.pos.distance(b.pos) < 1e-4), "halo no mesmo zigue-zague");
        // Parado: o segmento nao anda nem cai.
        let before = core.ps[3].pos;
        step(&mut core, true, &g, 0.0, 1.0 / 60.0, &k, &mut total, None, None, Vec3::ZERO, true);
        assert_eq!(core.ps[3].pos, before);
    }
    #[test]
    fn jato_preso_segue_o_objeto_e_sai_para_tras() {
        let ls = lib("flame_jet");
        assert!(ls.iter().all(|l| l.follow) && lib("ground_glow")[0].follow);
        let l = run(ls[0].clone(), 0.5);
        assert!(!l.ps.is_empty() && l.ps.iter().all(|p| p.pos.z > -0.1), "jato para tras (+Z)");
        assert_eq!(lib("contact_sparks")[0].emit_from, EmitFrom::Contacts);
        assert_eq!(lib("low_smoke")[0].emit_from, EmitFrom::WheelSlip);
    }
    #[test]
    fn vaga_lume_pisca() {
        let l = run(lib("fireflies")[0].clone(), 4.0);
        let a: Vec<f32> = l.inst.as_chunks::<4>().0.iter().map(|v| v[1].w).collect();
        let (lo, hi) = a.iter().fold((f32::MAX, 0.0f32), |(lo, hi), &x| (lo.min(x), hi.max(x)));
        assert!(hi > 0.3 && lo < 0.1, "{lo} {hi}");
    }
    #[test]
    fn faisca_quica_no_chao_e_nao_atravessa() {
        let mut d = lib("sparks")[0].clone();
        d.lifetime = 3.0;
        let l = run(d, 2.0);
        assert!(l.ps.iter().all(|p| p.pos.y >= 0.0), "nenhuma abaixo do chao");
    }
    #[test]
    fn limite_e_qualidade_seguram_o_celular() {
        let mut d = lib("rain")[0].clone();
        d.max_particles = 300;
        // Nascem ate o limite; as que morrem no passo abrem vaga para o proximo.
        let n = run(d.clone(), 2.0).ps.len();
        assert!((270..=300).contains(&n), "{n}");
        let mut l = layer_of(d, 7);
        let (mut total, k) = (0, Quality { scale: 0.25, cap: 50 });
        for _ in 0..120 { step(&mut l, true, &Source { rot: Quat::IDENTITY, points: vec![(Vec3::ZERO, 1.0, Vec3::ZERO)], seed: 0 }, NO_FLOOR, 1.0 / 60.0, &k, &mut total, None, None, Vec3::ZERO, true); }
        assert!((45..=50).contains(&l.ps.len()), "teto da cena vale mesmo com limite maior: {}", l.ps.len());
    }
    /// Custo da simulacao: `cargo test -p forja_runtime custo_10_mil -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn custo_10_mil() {
        for (nome, pre) in [("somar (chuva)", "rain"), ("transparente com ordem (fumaca)", "smoke")] {
            let k = Quality::of(core::Quality::High);
            let mut d = lib(pre)[0].clone();
            (d.max_particles, d.rate, d.lifetime, d.turbulence) = (1000, 2000.0, 1.0, 0.5);
            let mut ls: Vec<Layer> = (0..10).map(|i| layer_of(d.clone(), 7 + i)).collect();
            let (mut total, g, eye) = (0, Source { rot: Quat::IDENTITY, points: vec![(Vec3::ZERO, 1.0, Vec3::ZERO)], seed: 0 }, Some(Vec3::new(0.0, 2.0, 8.0)));
            let mut tempo = std::time::Duration::ZERO;
            for f in 0..600 {
                let t = std::time::Instant::now();
                for l in &mut ls { step(l, true, &g, 0.0, 1.0 / 60.0, &k, &mut total, eye, Some(Vec3::ONE), Vec3::ZERO, true); }
                if f >= 120 { tempo += t.elapsed(); }
            }
            let ms = tempo.as_secs_f64() * 1000.0 / 480.0;
            println!("{nome}: {total} vivas, {ms:.3} ms por quadro, {:.1} ns por particula", ms * 1e6 / total as f64);
        }
    }
    #[test]
    fn transparente_sai_de_tras_para_frente() {
        let l = run(lib("smoke")[0].clone(), 2.0);
        let eye = Vec3::new(0.0, 2.0, 8.0);
        let d: Vec<f32> = l.inst.as_chunks::<4>().0.iter().map(|v| v[0].truncate().distance(eye)).collect();
        assert!(d.windows(2).all(|w| w[0] >= w[1]), "{d:?}");
    }
    #[test]
    fn desenhos_prontos_tem_borda_transparente() {
        let img = atlas();
        let data = img.data.as_ref().unwrap();
        let w = TILE * COLS;
        for t in (0..6u32).chain(8..32) {
            let (ox, oy) = ((t % COLS) * TILE, (t / COLS) * TILE);
            let at = |i: u32, j: u32| data[(((oy + j) * w + ox + i) * 4 + 3) as usize];
            assert_eq!(at(0, 0), 0, "canto do desenho {t}");
            let (i, j) = match t { 5 => (TILE / 2 + 47, TILE / 2), 16..=23 => (TILE / 2, TILE / 2 + 20), _ => (TILE / 2, TILE / 2) };
            if t % 8 < 4 || t < 8 { assert!(at(i, j) > 60, "miolo do desenho {t}: {}", at(i, j)); }
        }
    }
    /// Salva a imagem dos desenhos prontos para olhar: FORJA_ATLAS=/caminho.png cargo test salvar_desenhos -- --ignored
    #[test]
    #[ignore]
    fn salvar_desenhos() {
        let Ok(path) = std::env::var("FORJA_ATLAS") else { return };
        // Sobre fundo azul escuro, para ver brilho e transparencia juntos.
        let mut img = atlas();
        for px in img.data.as_mut().unwrap().as_chunks_mut::<4>().0 {
            let a = px[3] as f32 / 255.0;
            let v = px[0] as f32 * a;
            *px = [(v + 30.0 * (1.0 - a)) as u8, (v + 45.0 * (1.0 - a)) as u8, (v + 70.0 * (1.0 - a)) as u8, 255];
        }
        img.texture_descriptor.format = TextureFormat::Rgba8UnormSrgb;
        img.try_into_dynamic().unwrap().save(path).unwrap();
    }
    #[test]
    fn quadros_mudam_ao_longo_da_vida() {
        // Fogo: 8 quadros a partir do 16; o primeiro e o ultimo sao diferentes.
        assert_eq!(frames(core::ParticleTexture::Fire), (16, 8));
        let a: Vec<_> = (0..64).map(|i| texel(16, i as f32 / 32.0 - 1.0, 0.1).1).collect();
        let b: Vec<_> = (0..64).map(|i| texel(23, i as f32 / 32.0 - 1.0, 0.1).1).collect();
        assert!(a.iter().zip(&b).map(|(x, y)| (x - y).abs()).sum::<f32>() > 1.0);
    }

}
