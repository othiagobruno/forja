//! Luz e pos-processamento (docs/EFFECTS.md): hora do dia, luz que pisca, ceu em degrade ou atmosfera,
//! neblina e o perfil visual da camera, cada um com nivel de qualidade para o celular.
//! Regra da LEVE: com o tempo parado (editor) nada aqui roda por quadro; so recalcula quando algo muda.
use crate::{core::{Antialias, Flicker, Quality, Sky, Tonemap, Visual, visual as look}, *};
use bevy::{
    anti_alias::{contrast_adaptive_sharpening::ContrastAdaptiveSharpening, fxaa::Fxaa, smaa::{Smaa, SmaaPreset}},
    camera::Hdr,
    core_pipeline::{prepass::DepthPrepass, tonemapping::Tonemapping},
    light::{Atmosphere, CascadeShadowConfig, CascadeShadowConfigBuilder, NotShadowCaster, NotShadowReceiver, atmosphere::ScatteringMedium},
    pbr::AtmosphereSettings,
    post_process::{bloom::{Bloom, BloomPrefilter}, dof::{DepthOfField, DepthOfFieldMode}, effect_stack::{ChromaticAberration, Vignette}},
    render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection},
};

/// Qualidade dos efeitos neste aparelho. Celular comeca na media; `FORJA_QUALITY=low|medium|high` troca.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct QualityLevel(pub Quality);
impl QualityLevel {
    /// Editor: media, para o jogo rodando na aba Jogo gastar menos (MSAA 4x, sombra 2048 e lampada com sombra
    /// so quando a pessoa pede). `FORJA_QUALITY=high` volta para a alta.
    pub fn editor() -> Self {
        Self(asked().unwrap_or(Quality::Medium))
    }
    /// The one that a game opens with on this device when nobody chose.
    pub(crate) fn of(h: &crate::hardware::Hardware) -> Self { if h.phone() { Self(asked().unwrap_or(h.quality())) } else { Self::default() } }
}

/// The plan of a run says the quality: it does not follow the device.
#[derive(Resource)]
pub(crate) struct Fixed;

/// A lamp or a spot light that just appeared.
type NewLamp = Or<(Added<PointLight>, Added<SpotLight>)>;
impl Default for QualityLevel {
    fn default() -> Self {
        Self(asked().unwrap_or(if cfg!(any(target_os = "ios", target_os = "android")) { Quality::Medium } else { Quality::High }))
    }
}
/// `FORJA_QUALITY=low|medium|high`.
fn asked() -> Option<Quality> { std::env::var("FORJA_QUALITY").ok().and_then(|s| Quality::from_name(&s)) }

/// Sol com hora do dia.
#[derive(Component, Clone, Debug)]
pub struct SunClock { pub hour: f32, pub hours_per_sec: f32, azimuth: f32, color: LinearRgba, intensity: f32 }
/// Luz que pisca. `base` e a forca sem o piscar: quem anima a forca (tween) muda `base`, e o piscar vai por cima.
#[derive(Component, Clone, Debug)]
pub struct Flick { kind: Flicker, speed: f32, amount: f32, seed: f32, offset: f32, pub base: f32, glow: Option<(Handle<StandardMaterial>, LinearRgba)> }
/// Sol que aponta da posicao do objeto para um ponto: mover o objeto muda a direcao da luz.
#[derive(Component, Clone, Copy, Debug)]
pub struct SunTarget(pub Vec3);

/// Para onde o sol aponta: o `target` da luz, ou o centro quando o objeto nao tem rotacao salva (cenas antigas
/// com rotacao continuam iguais).
pub fn sun_target(l: &core::Light, rotation: core::V3) -> Option<Vec3> {
    if l.kind != core::LightKind::Directional || l.time_of_day.is_some() { return None; }
    l.target.map(Vec3::from).or((rotation == [0.0; 3]).then_some(Vec3::ZERO))
}
/// Giro de quem esta em `from` olhando para `to`. None quando os dois sao o mesmo ponto.
fn aim_rotation(from: Vec3, to: Vec3) -> Option<Quat> {
    let d = (to - from).try_normalize()?;
    let up = if d.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y };
    Some(Transform::default().looking_to(d, up).rotation)
}

/// Ceu da cena atual.
#[derive(Resource, Default)]
struct SkyState { sky: Sky, day: (look::Rgb, look::Rgb), sky_color: Color, fog: Option<Color>, ambient: (Color, f32), from_sky: bool, sky_light: f32, shadow: Option<f32>, dirty: bool, hour: Option<f32>,
    dome: Option<(Entity, Handle<bevy::prelude::Mesh>)>, atmosphere: Option<Entity> }
#[derive(Component)]
struct SkyDome;
const DOME_RADIUS: f32 = 800.0;

pub fn plugin(app: &mut App) {
    app.init_resource::<QualityLevel>().init_resource::<SkyState>()
        .add_systems(Startup, (crate::hardware::read, as_last_time, crate::card::limit, crate::envmap::early).chain().after(script::load_saves))
        .add_systems(Update, ((clock, flicker).run_if(|t: Res<Time<Virtual>>| !t.is_paused()), refresh.run_if(|s: Res<SkyState>| s.dirty), dome_follow).chain())
        // Roda tambem com o editor parado, mas so quando o sol foi movido.
        .add_systems(PostUpdate, aim.before(TransformSystems::Propagate))
        .add_systems(PostUpdate, requality.run_if(resource_changed::<QualityLevel>))
        .add_systems(PostUpdate, budget.after(TransformSystems::Propagate).run_if(|q: Query<(), NewLamp>| !q.is_empty()));
}

/// The game opens with the quality that it asked for in the last opening, and the first time with the one that fits the phone. `FORJA_QUALITY` and the editor keep their own.
fn as_last_time(world: &mut World) {
    if world.contains_resource::<EditMode>() || !world.contains_resource::<script::Scripts>() || std::env::var_os("FORJA_QUALITY").is_some() { return; }
    if let Some(q) = script::opening_quality(world) { world.insert_resource(QualityLevel(q)); return; }
    let h = world.resource::<crate::hardware::Hardware>();
    if h.phone() && !world.contains_resource::<Fixed>() { let q = QualityLevel::of(h); world.insert_resource(q); }
}

fn rgb(s: &str) -> look::Rgb { let c = spawn::color(s).to_linear(); [c.red, c.green, c.blue] }
fn lin(c: look::Rgb) -> Color { Color::linear_rgb(c[0], c[1], c[2]) }

/// Qualidade de uma camera: a do aparelho, com o teto do visual.
fn quality_for(world: &World, v: Option<&Visual>) -> Quality {
    let q = world.get_resource::<QualityLevel>().copied().unwrap_or_default().0;
    v.and_then(|v| v.quality).map_or(q, |cap| q.min(cap))
}
pub(crate) fn device_quality(world: &World) -> Quality { world.get_resource::<QualityLevel>().copied().unwrap_or_default().0 }

/// Ceu que de fato aparece: a atmosfera so existe na qualidade alta, e numa placa que consegue (card.rs).
fn effective_sky(sky: Sky, q: Quality, can: bool) -> Sky { if sky == Sky::Atmosphere && (q < Quality::High || !can) { Sky::Gradient } else { sky } }

/// Configuracoes de ceu, ambiente e neblina da cena. Chamado por `spawn::settings`.
pub fn settings(world: &mut World, s: &core::SceneSettings) {
    world.init_resource::<SkyState>();
    let q = device_quality(world);
    let sky = effective_sky(s.sky, q, crate::card::air(world));
    let zen = rgb(&s.sky_color);
    let hor = s.horizon_color.as_deref().map(rgb).unwrap_or_else(|| look::default_horizon(zen));
    let (old_dome, old_atmo) = {
        let mut st = world.resource_mut::<SkyState>();
        st.sky = sky;
        st.day = (zen, hor);
        st.sky_color = spawn::color(&s.sky_color);
        // Ceu de uma cor so, sem fog_color: a nevoa usa a cor do ceu, com o alfa dela, como sempre foi.
        st.fog = s.fog_color.as_deref().map(spawn::color).or((sky == Sky::Color).then(|| spawn::color(&s.sky_color)));
        st.ambient = (spawn::color(&s.ambient_color), s.ambient_brightness);
        st.from_sky = s.ambient_from_sky;
        st.sky_light = s.sky_light;
        st.shadow = s.shadow_distance;
        st.dirty = true;
        (if sky == Sky::Gradient { None } else { st.dome.take() }, if sky == Sky::Atmosphere { None } else { st.atmosphere.take() })
    };
    // The distance changed with the sun already there (live edit).
    let new = cascades(world);
    for mut c in world.query::<&mut CascadeShadowConfig>().iter_mut(world) { if c.bounds != new.bounds { *c = new.clone(); } }
    if let Some((e, _)) = old_dome && let Ok(e) = world.get_entity_mut(e) { e.despawn(); }
    if let Some(e) = old_atmo && let Ok(e) = world.get_entity_mut(e) { e.despawn(); }
    if sky == Sky::Gradient && world.resource::<SkyState>().dome.is_none() && world.contains_resource::<Assets<bevy::prelude::Mesh>>() {
        let mesh = world.resource_mut::<Assets<bevy::prelude::Mesh>>().add(Sphere::new(DOME_RADIUS).mesh().uv(48, 24));
        let mat = world.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial { base_color: Color::WHITE, unlit: true, fog_enabled: false, cull_mode: None, ..default() });
        let e = world.spawn((Name::new("ceu"), SkyDome, Mesh3d(mesh.clone()), MeshMaterial3d(mat), Transform::default(), Visibility::default(), NotShadowCaster, NotShadowReceiver)).id();
        world.resource_mut::<SkyState>().dome = Some((e, mesh));
    }
    if sky == Sky::Atmosphere && world.resource::<SkyState>().atmosphere.is_none()
        && let Some(medium) = world.get_resource_mut::<Assets<ScatteringMedium>>().map(|mut a| a.add(ScatteringMedium::earth(256, 256))) {
        let e = world.spawn((Name::new("atmosfera"), Atmosphere::earth(medium))).id();
        world.resource_mut::<SkyState>().atmosphere = Some(e);
    }
}

/// Sombra liberada para esta luz na qualidade do aparelho. Sol: sempre. Lampada e spot: media e alta, com um
/// limite de quantas (`shadow_budget`); as mais perto da camera ficam com a sombra (`budget`).
pub fn shadows_allowed(world: &World, l: &core::Light) -> bool {
    let q = device_quality(world);
    l.shadows && (l.kind == core::LightKind::Directional || q >= Quality::Medium)
}
/// U5: how many lamps (point) and spotlights keep their shadow on each quality. A lamp draws the scene 6 times
/// (cube) and a spot once (it shares the sun's texture). Low: none; medium (phone): 1 lamp and 2 spots; high: 2 lamps
/// and 4 spots (Rodrigo, 18/12: 2 lamps and 1 spot with shadow cost +3.1 ms on high, docs/EFFECTS.md).
pub fn shadow_budget(q: Quality) -> (usize, usize) { match q { Quality::Low => (0, 0), Quality::Medium => (1, 2), Quality::High => (2, 4) } }

/// Applies `shadow_budget` when a lamp or spot is created (scene, live edit, quality change): the ones nearest to the
/// camera keep the shadow, the rest light without one, and the Console says which (once per change).
#[allow(clippy::type_complexity)] // sistema do Bevy
fn budget(mut points: Query<(&Obj, &GlobalTransform, &mut PointLight), Without<SpotLight>>,
    mut spots: Query<(&Obj, &GlobalTransform, &mut SpotLight), Without<PointLight>>, cams: Query<&GlobalTransform, crate::view::GameCam>, q: Option<Res<QualityLevel>>,
    scripts: Option<Res<script::Scripts>>, mut said: Local<Vec<String>>) {
    let q = q.map_or_else(|| QualityLevel::default().0, |q| q.0);
    let (max_point, max_spot) = shadow_budget(q);
    let eye = cams.iter().next().map_or(Vec3::ZERO, |g| g.translation());
    let wants = |o: &Obj| o.def.components.light.as_ref().is_some_and(|l| l.shadows);
    let mut left = vec![];
    // Order: nearest first (same distance: by id), so the choice is the same on every run.
    let order = |d: Vec<(f32, String)>| { let mut i: Vec<usize> = (0..d.len()).collect(); i.sort_by(|&a, &b| d[a].0.total_cmp(&d[b].0).then_with(|| d[a].1.cmp(&d[b].1))); i };
    let mut p: Vec<_> = points.iter_mut().filter(|(o, ..)| wants(o)).collect();
    for (rank, i) in order(p.iter().map(|(o, g, _)| (g.translation().distance_squared(eye), o.def.id.clone())).collect()).into_iter().enumerate() {
        let keep = rank < max_point;
        if p[i].2.shadow_maps_enabled != keep { p[i].2.shadow_maps_enabled = keep; }
        if !keep { left.push(p[i].0.def.id.clone()); }
    }
    let mut s: Vec<_> = spots.iter_mut().filter(|(o, ..)| wants(o)).collect();
    for (rank, i) in order(s.iter().map(|(o, g, _)| (g.translation().distance_squared(eye), o.def.id.clone())).collect()).into_iter().enumerate() {
        let keep = rank < max_spot;
        if s[i].2.shadow_maps_enabled != keep { s[i].2.shadow_maps_enabled = keep; }
        if !keep { left.push(s[i].0.def.id.clone()); }
    }
    left.sort();
    if left == *said { return; }
    if !left.is_empty() {
        let m = format!("warning: {} without shadow on {} quality (limit: {max_point} lamps and {max_spot} spots with shadow; the nearest to the camera keep it): {}",
            if left.len() == 1 { "1 light" } else { "these lights" }, format!("{q:?}").to_lowercase(), left.join(", "));
        bevy::log::warn!("{m}");
        if let Some(sc) = scripts { let mut s = sc.shared.lock().unwrap(); if s.logs.len() < 500 { s.logs.push(m); } }
    }
    *said = left;
}
/// Steps (cascades) of the sun's shadow, for this device and the scene's `shadow_distance`.
pub fn cascades(world: &World) -> CascadeShadowConfig { steps(device_quality(world), world.get_resource::<SkyState>().and_then(|s| s.shadow)) }
/// Each step draws the scene once more. The first one is short, so the shadow near the camera stays sharp; a long
/// distance gets a third one in between. Low: a single step. The end fades out (shader_fix.rs).
fn steps(q: Quality, asked: Option<f32>) -> CascadeShadowConfig {
    let far = asked.unwrap_or(match q { Quality::Low => 30.0, Quality::Medium => 45.0, Quality::High => 60.0 }).clamp(1.0, 1000.0);
    let num_cascades = if q == Quality::Low { 1 } else if far > 60.0 { 3 } else { 2 };
    CascadeShadowConfigBuilder { num_cascades, maximum_distance: far, first_cascade_far_bound: (far * 14.0 / 45.0).min(14.0), ..default() }.build()
}

/// Hora do dia e piscar de uma luz recem-montada.
pub fn light(world: &mut World, e: Entity, l: &core::Light, id: &str, rotation: core::V3) {
    world.init_resource::<SkyState>();
    let rot_y = rotation[1];
    let mut w = world.entity_mut(e);
    w.remove::<(SunClock, Flick, SunTarget)>();
    if let Some(t) = sun_target(l, rotation) {
        w.insert(SunTarget(t));
        let from = w.get::<Transform>().map(|t| t.translation).unwrap_or_default();
        if let (Some(r), Some(mut tf)) = (aim_rotation(from, t), w.get_mut::<Transform>()) { tf.rotation = r; }
    }
    let base = spawn::color(&l.color).to_linear();
    if let (core::LightKind::Directional, Some(h)) = (l.kind, l.time_of_day) {
        let speed = if l.day_seconds > 0.0 { 24.0 / l.day_seconds } else { 0.0 };
        w.insert(SunClock { hour: h, hours_per_sec: speed, azimuth: rot_y, color: base, intensity: l.intensity });
        pose_sun(&mut w);
        if let Some(sc) = world.get_resource::<script::Scripts>() { sc.shared.lock().unwrap().hour = Some(h.rem_euclid(24.0)); }
    } else if l.flicker != Flicker::None {
        let glow = own_glow(world, e);
        world.entity_mut(e).insert(Flick { kind: l.flicker, speed: l.flicker_speed, amount: l.flicker_amount, seed: look::seed(id), offset: l.flicker_offset, base: l.intensity, glow });
    }
    world.resource_mut::<SkyState>().dirty = true;
}

/// Gira e pinta o sol pela hora.
fn pose_sun(w: &mut EntityWorldMut) {
    let Some(c) = w.get::<SunClock>().cloned() else { return };
    let s = look::sun_at(c.hour, c.azimuth);
    let dir = Vec3::from(s.dir);
    let up = if dir.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y };
    if let Some(mut t) = w.get_mut::<Transform>() { t.rotation = Transform::default().looking_to(dir, up).rotation; }
    if let Some(mut d) = w.get_mut::<DirectionalLight>() {
        d.color = LinearRgba::rgb(c.color.red * s.tint[0], c.color.green * s.tint[1], c.color.blue * s.tint[2]).into();
        d.illuminance = c.intensity * s.strength;
    }
}

/// Sol movido (arrastar no editor, live, script): aponta de novo para o alvo; com hora do dia, a hora manda.
type Moved<'a> = (&'a mut Transform, Option<&'a SunTarget>, Option<&'a SunClock>);
type SunMoved = (Changed<Transform>, Or<(With<SunTarget>, With<SunClock>)>);
fn aim(mut q: Query<Moved, SunMoved>) {
    for (mut t, target, clock) in &mut q {
        let want = match (clock, target) {
            (Some(c), _) => { let d = Vec3::from(look::sun_at(c.hour, c.azimuth).dir); aim_rotation(Vec3::ZERO, d) }
            (None, Some(g)) => aim_rotation(t.translation, g.0),
            _ => None,
        };
        if let Some(r) = want && t.rotation.angle_between(r) > 1e-4 { t.rotation = r; }
    }
}

fn clock(mut q: Query<(Entity, &mut SunClock)>, time: Res<Time<Virtual>>, mut st: ResMut<SkyState>, mut cmd: Commands, sc: Option<Res<script::Scripts>>) {
    let dt = time.delta_secs();
    for (e, mut c) in &mut q {
        if c.hours_per_sec == 0.0 { continue; }
        c.hour = (c.hour + c.hours_per_sec * dt).rem_euclid(24.0);
        if let Some(sc) = &sc { sc.shared.lock().unwrap().hour = Some(c.hour); }
        cmd.queue(move |world: &mut World| { if let Ok(mut w) = world.get_entity_mut(e) { pose_sun(&mut w); } });
        // O ceu so e repintado quando a hora andou o bastante para a cor mudar.
        if st.hour.is_none_or(|h| (h - c.hour).abs() > 0.02) { st.dirty = true; }
    }
}

/// Malha com brilho no mesmo objeto da luz que pisca: ganha um material so dela, para piscar junto sem
/// mexer nos outros objetos que dividem o material. None quando nao tem malha ou brilho.
fn own_glow(world: &mut World, e: Entity) -> Option<(Handle<StandardMaterial>, LinearRgba)> {
    let h = world.get::<MeshMaterial3d<StandardMaterial>>(e)?.0.clone();
    let mut mats = world.get_resource_mut::<Assets<StandardMaterial>>()?;
    let m = mats.get(&h)?.clone();
    if m.emissive == LinearRgba::BLACK { return None; }
    let base = m.emissive;
    let mine = mats.add(m);
    world.entity_mut(e).insert(MeshMaterial3d(mine.clone()));
    Some((mine, base))
}

type Lamp<'a> = (&'a Flick, Option<&'a mut PointLight>, Option<&'a mut SpotLight>, Option<&'a mut DirectionalLight>);
fn flicker(mut q: Query<Lamp>, time: Res<Time<Virtual>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let t = time.elapsed_secs();
    for (f, p, s, d) in &mut q {
        let k = look::flicker(f.kind, t + f.offset / f.speed.max(0.01), f.speed, f.amount, f.seed);
        let v = f.base * k;
        if let Some(mut p) = p { p.intensity = v; }
        if let Some(mut s) = s { s.intensity = v; }
        if let Some(mut d) = d { d.illuminance = v; }
        if let Some((h, e)) = &f.glow && let Some(mut m) = mats.get_mut(h) { m.emissive = *e * k; }
    }
}

/// Cores atuais do ceu: (alto, horizonte, sol), com a hora do primeiro sol que tiver.
fn colors(world: &mut World) -> (look::Rgb, look::Rgb, Option<look::SunAt>) {
    let sun = world.query::<&SunClock>().iter(world).next().map(|c| look::sun_at(c.hour, c.azimuth));
    let st = world.resource::<SkyState>();
    let (z, h) = match sun { Some(s) => look::sky_colors(s.height, st.day), None => st.day };
    (z, h, sun)
}

/// Repinta ceu, ambiente e neblina. So roda quando algo mudou.
fn refresh(world: &mut World) {
    let (zen, hor, sun) = colors(world);
    let hour = world.query::<&SunClock>().iter(world).next().map(|c| c.hour);
    let mut st = world.resource_mut::<SkyState>();
    st.dirty = false;
    st.hour = hour;
    let (sky, fog, (amb_c, amb_b), from_sky, dome, sky_color) = (st.sky, st.fog, st.ambient, st.from_sky, st.dome.as_ref().map(|d| d.1.clone()), st.sky_color);
    let sky_light = st.sky_light;
    let clear = if sky == Sky::Atmosphere { atmosphere_backdrop(zen, hor, sun) } else if sky == Sky::Color && sun.is_some() { lin(look::mix(zen, hor, 0.5)) } else if sky == Sky::Color { sky_color } else { lin(hor) };
    world.insert_resource(ClearColor(clear));
    if from_sky || sun.is_some() || sky_light > 0.0 {
        let k = sun.map_or(1.0, |s| s.ambient);
        let c = if from_sky { let a = amb_c.to_linear(); lin(look::mix([a.red, a.green, a.blue], hor, 0.5)) } else { amb_c };
        world.insert_resource(crate::envmap::ambient(c, amb_b * k, sky_light));
    }
    if let Some(h) = dome && let Some(mut m) = world.resource_mut::<Assets<bevy::prelude::Mesh>>().get_mut(&h) { paint_dome(&mut m, zen, hor, sun); }
    // O reflexo e a luz do ceu (sky_light) veem o ceu que aparece: com uma cor so, o fundo; senao, alto e horizonte.
    let (rz, rh) = if sky == Sky::Color { let c = clear.to_linear(); ([c.red, c.green, c.blue], [c.red, c.green, c.blue]) } else { (zen, hor) };
    crate::envmap::paint(world, rz, rh, sky_light);
    // Com hora do dia, a nevoa sem cor propria acompanha o horizonte.
    let fog_c = match fog { Some(c) if !(sun.is_some() && sky == Sky::Color && c == sky_color) => c, _ => lin(hor) };
    let glow = sun.filter(|s| !s.moon).map_or(Color::NONE, |s| Color::linear_rgba(s.tint[0], s.tint[1], s.tint[2], 0.5 * s.strength));
    for mut f in world.query::<&mut DistanceFog>().iter_mut(world) { f.color = fog_c; f.directional_light_color = glow; }
    crate::fog::colors(world, fog_c, glow);
}

/// Fundo do ceu com Atmosfera. O ceu fisico e somado por cima do fundo (render_sky da Bevy): fundo claro somava o
/// horizonte inteiro ao ceu e deixava tudo branco acinzentado, entao de dia o fundo e preto e fica so o ceu de
/// verdade. Com o sol no horizonte (o sol da Forja apaga perto dele) o ceu fisico some; ai o fundo vira a cor do
/// crepusculo do degrade, entrando aos poucos conforme o sol desce (sem pular com a hora andando).
fn atmosphere_backdrop(zen: look::Rgb, hor: look::Rgb, sun: Option<look::SunAt>) -> Color {
    let w = sun.map_or(0.0, |s| if s.moon { 1.0 } else { 1.0 - look::smooth(0.05, 0.35, s.height) });
    let c = look::mix(zen, hor, 0.5);
    Color::linear_rgb(c[0] * w, c[1] * w, c[2] * w)
}

/// Cor de cada vertice da cupula: horizonte embaixo, alto em cima e um brilho em volta do sol.
fn paint_dome(m: &mut bevy::prelude::Mesh, zen: look::Rgb, hor: look::Rgb, sun: Option<look::SunAt>) {
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) = m.attribute(bevy::prelude::Mesh::ATTRIBUTE_POSITION) else { return };
    let to_sun = sun.map(|s| -Vec3::from(s.dir));
    let cols: Vec<[f32; 4]> = pos.iter().map(|p| {
        let n = Vec3::from(*p) / DOME_RADIUS;
        let mut c = if n.y >= 0.0 { look::mix(hor, zen, n.y.powf(0.55)) } else { look::mix(hor, [hor[0] * 0.55, hor[1] * 0.55, hor[2] * 0.6], (-n.y * 3.0).min(1.0)) };
        if let (Some(s), Some(d)) = (sun, to_sun) {
            let g = n.dot(d).max(0.0).powf(if s.moon { 64.0 } else { 10.0 }) * if s.moon { 0.15 } else { 0.9 * s.strength };
            c = [c[0] + s.tint[0] * g, c[1] + s.tint[1] * g, c[2] + s.tint[2] * g];
        }
        [c[0], c[1], c[2], 1.0]
    }).collect();
    m.insert_attribute(bevy::prelude::Mesh::ATTRIBUTE_COLOR, cols);
}

/// A cupula do ceu anda junto com a camera ativa.
fn dome_follow(cams: Query<(&Camera, &GlobalTransform), crate::view::GameCam>, mut dome: Query<&mut Transform, With<SkyDome>>) {
    let Ok(mut t) = dome.single_mut() else { return };
    let Some((_, g)) = cams.iter().find(|(c, _)| c.is_active) else { return };
    let p = g.translation();
    if t.translation != p { t.translation = p; }
}

/// Monta o visual da camera: tonemapping, cor, brilho, vinheta, borda colorida, desfoque, neblina e ceu.
/// Tambem serve para trocar com o jogo rodando. `visual: None` mantem o visual antigo da cena (bloom das configuracoes).
pub fn camera(world: &mut World, e: Entity, visual: Option<&Visual>, s: &core::SceneSettings) {
    world.init_resource::<SkyState>();
    let q = quality_for(world, visual);
    let sky = world.resource::<SkyState>().sky;
    let (_, hor, _) = colors(world);
    let fog_c = world.resource::<SkyState>().fog.unwrap_or(lin(hor));
    let mut w = world.entity_mut(e);
    w.remove::<(Bloom, DepthOfField, Vignette, ChromaticAberration, AtmosphereSettings, DistanceFog, ColorGrading, Hdr, DepthPrepass, Fxaa, Smaa, ContrastAdaptiveSharpening)>();
    // Reflexo do ceu nos metais lisos (envmap.rs): media e alta.
    crate::envmap::camera(world, e, q);
    let temporal = visual.is_some_and(|v| v.antialias == Some(Antialias::Taa)) && crate::temporal::works(world, q);
    let sharpen = visual.and_then(|v| v.sharpen).unwrap_or(0.0);
    crate::temporal::camera(&mut world.entity_mut(e), temporal, sharpen);
    crate::render_scale::camera(world, e, visual);
    let mut w = world.entity_mut(e);
    crate::ambient_occlusion::camera(&mut w, visual.and_then(|v| v.ambient_occlusion), visual.and_then(|v| v.ambient_occlusion_radius), q);
    let blur = crate::motion_blur::camera(&mut w, visual.and_then(|v| v.motion_blur), q);
    crate::motion::camera(&mut w, blur || temporal);
    crate::auto_exposure::camera(&mut w, visual, q);
    crate::contact_shadows::camera(&mut w, visual.and_then(|v| v.contact_shadows), temporal, q);
    antialias(&mut w, visual.and_then(|v| v.antialias), sharpen, q);
    // Profundidade da cena para a fase transparente (particulas somem macio onde encostam em qualquer objeto,
    // particles.wesl). So na alta: custa um passe a mais de todos os objetos (docs/EFFECTS.md).
    // FORJA_X_SEM_PREPASS=1 tira, so para medir o custo.
    if q == Quality::High && std::env::var_os("FORJA_X_SEM_PREPASS").is_none() {
        w.insert(DepthPrepass);
    }
    crate::hidden::camera(&mut w, s.occlusion);
    // U5: fog with density or height (fog.rs) takes the place of the linear one.
    let physical = s.fog_density > 0.0 || s.fog_height.is_some();
    if let Some(end) = s.fog_end && !physical {
        let start = s.fog_start.unwrap_or(end * 0.4).min(end - 0.01);
        w.insert(DistanceFog { color: fog_c, falloff: FogFalloff::Linear { start, end }, ..default() });
    }
    crate::fog::camera(world, e, s, q, fog_c);
    let mut w = world.entity_mut(e);
    crate::light_shafts::camera(&mut w, s, q);
    if sky == Sky::Atmosphere { w.insert(AtmosphereSettings::default()); }
    let Some(v) = visual else {
        w.insert(Tonemapping::KhronosPbrNeutral);
        if s.bloom && q >= Quality::Medium { w.insert(Bloom { intensity: 0.09, ..Bloom::NATURAL }); }
        world.resource_mut::<SkyState>().dirty = true;
        return;
    };
    let l = v.look();
    w.insert(match l.tonemapping {
        Tonemap::Neutral => Tonemapping::KhronosPbrNeutral, Tonemap::Aces => Tonemapping::AcesFitted, Tonemap::Agx => Tonemapping::AgX,
        Tonemap::Film => Tonemapping::TonyMcMapface, Tonemap::Blender => Tonemapping::BlenderFilmic, Tonemap::Reinhard => Tonemapping::Reinhard,
        // No curve, but exposure, color and contrast still apply (Bevy's None skips the whole pass, so the exposure
        // did nothing; Unity applies it with any tonemapping). Same cost as any other curve: one pass.
        Tonemap::None => Tonemapping::Linear,
    });
    // Cor sai de graca: vai no mesmo passo do tonemapping.
    let global = ColorGradingGlobal { exposure: l.exposure, temperature: l.temperature * 0.06, ..default() };
    w.insert(ColorGrading::with_identical_sections(global, ColorGradingSection { saturation: l.saturation, contrast: l.contrast, ..default() }));
    if q >= Quality::Medium {
        if l.bloom_intensity > 0.0 {
            let base = if l.bloom_threshold > 0.0 { Bloom::OLD_SCHOOL } else { Bloom::NATURAL };
            w.insert(Bloom { intensity: l.bloom_intensity, prefilter: BloomPrefilter { threshold: l.bloom_threshold * 1.5, threshold_softness: 0.5 },
                max_mip_dimension: if q == Quality::High { 512 } else { 256 }, ..base });
        }
        if l.vignette > 0.0 { w.insert(Vignette { intensity: l.vignette, radius: 0.85, smoothness: 2.5, ..default() }); }
        if l.chromatic_aberration > 0.0 { w.insert(ChromaticAberration { intensity: l.chromatic_aberration * 0.03, max_samples: if q == Quality::High { 8 } else { 4 }, ..default() }); }
        if l.depth_of_field > 0.0 {
            w.insert(DepthOfField { mode: if q == Quality::High { DepthOfFieldMode::Bokeh } else { DepthOfFieldMode::Gaussian }, focal_distance: l.focus_distance,
                aperture_f_stops: 8.0 - 7.6 * l.depth_of_field, max_circle_of_confusion_diameter: if q == Quality::High { 64.0 } else { 24.0 }, ..default() });
        }
    }
    world.resource_mut::<SkyState>().dirty = true;
}

/// Smoothing of jagged edges (`visual.antialias`; empty = by quality: off on low, FXAA on medium, MSAA 4x on high) and
/// the optional light sharpening (`visual.sharpen`, CAS, any quality). On part of the Android devices MSAA crashes the
/// app (bevy#8229): there MSAA becomes FXAA. TAA smooths and sharpens in its own last pass (temporal.rs); where it does not
/// work it is FXAA. Cost and photos in docs/EFFECTS.md ("Smooth edges").
fn antialias(w: &mut EntityWorldMut, pick: Option<Antialias>, sharpen: f32, q: Quality) {
    let android = cfg!(target_os = "android");
    let temporal = w.contains::<crate::temporal::Temporal>();
    let aa = match pick.unwrap_or(Antialias::for_quality(q, android)) { Antialias::Msaa if android => Antialias::Fxaa, Antialias::Taa if !temporal => Antialias::Fxaa, a => a };
    if sharpen > 0.0 && !temporal { w.insert(ContrastAdaptiveSharpening { enabled: true, sharpening_strength: sharpen.min(1.0), denoise: false }); }
    w.insert(if aa == Antialias::Msaa { Msaa::Sample4 } else { Msaa::Off });
    match aa {
        Antialias::Fxaa => { w.insert(Fxaa::default()); }
        Antialias::Smaa => { w.insert(Smaa { preset: if q == Quality::High { SmaaPreset::High } else { SmaaPreset::Medium } }); }
        Antialias::Off | Antialias::Msaa | Antialias::Taa => {}
    }
}

/// Qualidade mudou: remonta luzes, cameras e ceu.
fn requality(world: &mut World) {
    // Particulas (Sabrina) seguem a mesma qualidade: menos particulas na media e na baixa.
    let q = device_quality(world);
    world.insert_resource(crate::particles::Quality::of(q));
    let Some(scene) = world.resource::<Current>().scene.clone() else { return };
    spawn::settings(world, &scene.settings);
    let objs: Vec<(Entity, Def)> = world.query::<(Entity, &Obj)>().iter(world).filter(|(_, o)| o.def.components.light.is_some() || o.def.components.camera.is_some()).map(|(e, o)| (e, o.def.clone())).collect();
    for (e, o) in objs {
        if let Some(l) = &o.components.light { spawn::light(world, e, l); }
        if o.components.camera.is_some() { camera(world, e, o.components.visual.as_ref(), &scene.settings); }
    }
}

/// Troca a qualidade dos efeitos com o jogo rodando.
pub fn set_quality(world: &mut World, q: Quality) {
    let q = q.min(crate::card::best(world));
    if world.resource::<QualityLevel>().0 != q { world.insert_resource(QualityLevel(q)); }
}

/// Muda a hora de todos os sois com hora do dia (`set_time_of_day` do script).
pub fn set_time_of_day(world: &mut World, hour: f32) {
    let es: Vec<Entity> = world.query_filtered::<Entity, With<SunClock>>().iter(world).collect();
    for e in es {
        let mut w = world.entity_mut(e);
        if let Some(mut c) = w.get_mut::<SunClock>() { c.hour = hour.rem_euclid(24.0); }
        pose_sun(&mut w);
        if let Some(sc) = world.get_resource::<script::Scripts>() { sc.shared.lock().unwrap().hour = Some(hour.rem_euclid(24.0)); }
    }
    world.resource_mut::<SkyState>().dirty = true;
}

/// Troca o estilo do visual da camera da cena (`set_visual` do script); com `with_hour`, o sol vai para a hora do estilo.
pub fn set_visual(world: &mut World, v: Visual, with_hour: bool) {
    let Some(settings) = world.resource::<Current>().scene.as_ref().map(|s| s.settings.clone()) else { return };
    let cams: Vec<Entity> = world.query::<(Entity, &Obj)>().iter(world).filter(|(_, o)| o.def.components.camera.is_some()).map(|(e, _)| e).collect();
    for e in cams {
        // A style picked by a script keeps the camera's edge smoothing, sharpening, resolution, corner shade, contact shadows,
        // motion blur and auto exposure (not part of the look).
        let mut v = v.clone();
        let old = world.get::<Obj>(e).and_then(|o| o.def.components.visual.as_ref());
        if v.antialias.is_none() { v.antialias = old.and_then(|o| o.antialias); }
        if v.sharpen.is_none() { v.sharpen = old.and_then(|o| o.sharpen); }
        if v.render_scale.is_none() { v.render_scale = old.and_then(|o| o.render_scale); }
        if v.render_scale_min.is_none() { v.render_scale_min = old.and_then(|o| o.render_scale_min); }
        if v.ambient_occlusion.is_none() { v.ambient_occlusion = old.and_then(|o| o.ambient_occlusion); }
        if v.ambient_occlusion_radius.is_none() { v.ambient_occlusion_radius = old.and_then(|o| o.ambient_occlusion_radius); }
        if v.contact_shadows.is_none() { v.contact_shadows = old.and_then(|o| o.contact_shadows); }
        if v.motion_blur.is_none() { v.motion_blur = old.and_then(|o| o.motion_blur); }
        if v.auto_exposure.is_none() { v.auto_exposure = old.and_then(|o| o.auto_exposure); }
        if v.auto_exposure_limit.is_none() { v.auto_exposure_limit = old.and_then(|o| o.auto_exposure_limit); }
        if v.auto_exposure_seconds.is_none() { v.auto_exposure_seconds = old.and_then(|o| o.auto_exposure_seconds); }
        if let Some(mut o) = world.get_mut::<Obj>(e) { o.def.components.visual = Some(v.clone()); }
        camera(world, e, Some(&v), &settings);
    }
    if with_hour && let Some(h) = v.preset.hour() { set_time_of_day(world, h); }
}

/// Liga, muda ou desliga (`amount` 0) o piscar de uma luz.
pub fn set_flicker(world: &mut World, e: Entity, kind: Flicker, speed: f32, amount: f32) {
    let old = world.get::<Flick>(e).cloned();
    let base = old.as_ref().map(|f| f.base)
        .or_else(|| world.get::<PointLight>(e).map(|l| l.intensity)).or_else(|| world.get::<SpotLight>(e).map(|l| l.intensity));
    let Some(base) = base else { return };
    let id = world.get::<Obj>(e).map(|o| o.def.id.clone()).unwrap_or_default();
    if kind == Flicker::None || amount <= 0.0 {
        let mut w = world.entity_mut(e);
        w.remove::<Flick>();
        if let Some(mut p) = w.get_mut::<PointLight>() { p.intensity = base; }
        if let Some(mut s) = w.get_mut::<SpotLight>() { s.intensity = base; }
        if let Some((h, c)) = old.and_then(|f| f.glow) && let Some(mut m) = world.resource_mut::<Assets<StandardMaterial>>().get_mut(&h) { m.emissive = c; }
    } else {
        let (offset, glow) = match old { Some(f) => (f.offset, f.glow), None => (0.0, own_glow(world, e)) };
        world.entity_mut(e).insert(Flick { kind, speed, amount, seed: look::seed(&id), offset, base, glow });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// First opening on a weak phone: low. The player's choice and the plan of a run come first, and a computer stays as it was.
    #[test]
    fn a_weak_phone_opens_on_low() {
        use crate::hardware::{Hardware, Kind};
        let opens = |h: Hardware, saved: Option<&str>, fixed: bool| {
            let mut app = App::new();
            script::plugin(&mut app);
            let w = app.world_mut();
            w.insert_resource(QualityLevel(Quality::High));
            w.insert_resource(h);
            if fixed { w.insert_resource(Fixed); }
            if let Some(q) = saved { script::with(w, |s| { s.saves.insert("@quality".into(), q.into()); }); }
            crate::hardware::read(w);
            as_last_time(w);
            w.resource::<QualityLevel>().0
        };
        let weak = Hardware { kind: Kind::Android, memory_mb: 3700, cores: 8, gpu: "Mali-G52".into(), ..default() };
        let good = Hardware { memory_mb: 7500, gpu: "Adreno (TM) 740".into(), ..weak.clone() };
        assert_eq!((opens(weak.clone(), None, false), opens(good, None, false)), (Quality::Low, Quality::Medium));
        assert_eq!((opens(weak.clone(), Some("medium"), false), opens(weak, None, true)), (Quality::Medium, Quality::High));
        assert_eq!(opens(Hardware::default(), None, false), Quality::High);
    }

    /// Particulas macias contra qualquer objeto leem a profundidade da cena: so na qualidade alta.
    #[test]
    fn profundidade_da_cena_so_na_alta() {
        let mut w = World::new();
        let e = w.spawn(Camera3d::default()).id();
        w.insert_resource(QualityLevel(Quality::High));
        camera(&mut w, e, None, &core::SceneSettings::default());
        assert!(w.get::<DepthPrepass>(e).is_some());
        w.insert_resource(QualityLevel(Quality::Medium));
        camera(&mut w, e, None, &core::SceneSettings::default());
        assert!(w.get::<DepthPrepass>(e).is_none(), "media sem prepass (celular, LEVE)");
        // What is behind a wall is left out on every quality, unless the scene says no.
        assert!(w.get::<crate::hidden::Hides>(e).is_some());
        camera(&mut w, e, None, &core::SceneSettings { occlusion: false, ..default() });
        assert!(w.get::<crate::hidden::Hides>(e).is_none());
    }

    /// Every quality but low smooths the edges, with only one way at a time; the camera's choice wins and changing it
    /// leaves nothing behind; sharpening only when asked.
    #[test]
    fn bordas_por_qualidade_e_por_escolha() {
        let mut w = World::new();
        let e = w.spawn(Camera3d::default()).id();
        let s = core::SceneSettings::default();
        for (q, msaa, fxaa) in [(Quality::High, Msaa::Sample4, false), (Quality::Medium, Msaa::Off, true), (Quality::Low, Msaa::Off, false)] {
            w.insert_resource(QualityLevel(q));
            camera(&mut w, e, None, &s);
            assert_eq!((w.get::<Msaa>(e), w.get::<Fxaa>(e).is_some(), w.get::<Smaa>(e).is_some()), (Some(&msaa), fxaa, false), "{q:?}");
        }
        w.insert_resource(QualityLevel(Quality::High));
        let smaa = Visual { antialias: Some(Antialias::Smaa), sharpen: Some(0.4), ..default() };
        camera(&mut w, e, Some(&smaa), &s);
        assert_eq!((w.get::<Msaa>(e), w.get::<Fxaa>(e).is_some(), w.get::<Smaa>(e).is_some()), (Some(&Msaa::Off), false, true));
        assert_eq!(w.get::<ContrastAdaptiveSharpening>(e).map(|c| c.sharpening_strength), Some(0.4));
        camera(&mut w, e, Some(&Visual { antialias: Some(Antialias::Off), ..default() }), &s);
        assert_eq!((w.get::<Msaa>(e), w.get::<Fxaa>(e).is_some(), w.get::<Smaa>(e).is_some()), (Some(&Msaa::Off), false, false));
        assert!(w.get::<ContrastAdaptiveSharpening>(e).is_none());
    }

    /// tonemapping "none" keeps exposure and color: Bevy's Linear (no curve, the grading pass runs), not None (no pass).
    #[test]
    fn sem_curva_a_exposicao_vale() {
        let mut w = World::new();
        let e = w.spawn(Camera3d::default()).id();
        w.insert_resource(QualityLevel(Quality::High));
        let v: Visual = serde_json::from_value(serde_json::json!({"tonemapping": "none", "exposure": 1.0})).unwrap();
        camera(&mut w, e, Some(&v), &core::SceneSettings::default());
        assert_eq!(w.get::<Tonemapping>(e), Some(&Tonemapping::Linear));
        assert!(w.get::<Tonemapping>(e).unwrap().is_enabled(), "the tonemapping pass (with the grading) runs");
        assert_eq!(w.get::<ColorGrading>(e).unwrap().global.exposure, 1.0);
    }

    /// Fase 2, item 29: ao meio-dia o fundo da atmosfera e preto (nao clareia o ceu fisico); no crepusculo entra a cor
    /// do degrade, sem pulo de uma hora para a outra.
    #[test]
    fn fundo_da_atmosfera_so_no_crepusculo() {
        let day = ([0.2, 0.4, 0.8], [0.7, 0.8, 0.9]);
        let at = |h: f32| { let s = look::sun_at(h, 0.0); let (z, o) = look::sky_colors(s.height, day); atmosphere_backdrop(z, o, Some(s)).to_linear() };
        assert_eq!(at(12.0), LinearRgba::BLACK);
        assert_eq!(atmosphere_backdrop(day.0, day.1, None).to_linear(), LinearRgba::BLACK, "sol sem hora: so o ceu fisico");
        assert!(at(6.0).red > 0.1, "amanhecer com cor: {:?}", at(6.0));
        let mut last = at(9.0).red;
        for i in 1..=60 {
            let c = at(9.0 - i as f32 * 0.05).red;
            assert!((c - last).abs() < 0.05, "sem pulo perto de {} h", 9.0 - i as f32 * 0.05);
            last = c;
        }
    }

    /// U5: medium keeps the shadow of 1 lamp and 2 spots, the nearest to the camera; the rest light without one.
    #[test]
    fn sombra_das_lampadas_pelo_limite_da_qualidade() {
        use bevy::ecs::system::RunSystemOnce;
        let mut w = World::new();
        w.insert_resource(QualityLevel(Quality::Medium));
        w.spawn((Camera3d::default(), GlobalTransform::default()));
        let obj = |id: &str, kind: &str, shadows: bool| Obj { def: serde_json::from_value::<core::GameObject>(serde_json::json!({"id": id, "components": {"light": {"kind": kind, "intensity": 1000, "shadows": shadows}}})).unwrap().into() };
        let at = |x: f32| GlobalTransform::from_translation(Vec3::new(x, 0.0, 0.0));
        let p_far = w.spawn((obj("lamp_far", "point", true), at(9.0), PointLight { shadow_maps_enabled: true, ..default() })).id();
        let p_near = w.spawn((obj("lamp_near", "point", true), at(2.0), PointLight { shadow_maps_enabled: true, ..default() })).id();
        let p_off = w.spawn((obj("lamp_off", "point", false), at(1.0), PointLight::default())).id();
        let s: Vec<Entity> = (0..3).map(|i| w.spawn((obj(&format!("spot{i}"), "spot", true), at(i as f32 + 1.0), SpotLight { shadow_maps_enabled: true, ..default() })).id()).collect();
        w.run_system_once(budget).unwrap();
        assert!(w.get::<PointLight>(p_near).unwrap().shadow_maps_enabled);
        assert!(!w.get::<PointLight>(p_far).unwrap().shadow_maps_enabled, "only 1 lamp on medium");
        assert!(!w.get::<PointLight>(p_off).unwrap().shadow_maps_enabled, "the scene did not ask");
        let on: Vec<bool> = s.iter().map(|e| w.get::<SpotLight>(*e).unwrap().shadow_maps_enabled).collect();
        assert_eq!(on, [true, true, false], "the 2 nearest spots");
        assert_eq!(shadow_budget(Quality::Low), (0, 0));
        assert_eq!(shadow_budget(Quality::High), (2, 4));
    }

    #[test]
    fn atmosfera_vira_degrade_fora_da_alta() {
        assert_eq!(effective_sky(Sky::Atmosphere, Quality::High, true), Sky::Atmosphere);
        assert_eq!(effective_sky(Sky::Atmosphere, Quality::High, false), Sky::Gradient, "a card that cannot draw it");
        assert_eq!(effective_sky(Sky::Atmosphere, Quality::Medium, true), Sky::Gradient);
        assert_eq!(effective_sky(Sky::Color, Quality::Low, false), Sky::Color);
    }

    /// `shadow_distance` of the scene: without it, the distance of each quality; a long one gets a third step, and a
    /// change reaches the sun that is already in the scene.
    #[test]
    fn sun_shadow_distance_follows_the_scene() {
        let bounds = |q, d| steps(q, d).bounds.iter().map(|b| b.round()).collect::<Vec<_>>();
        assert_eq!(bounds(Quality::Low, None), [30.0]);
        assert_eq!(bounds(Quality::Medium, None), [14.0, 45.0]);
        assert_eq!(bounds(Quality::High, None), [14.0, 60.0]);
        assert_eq!(bounds(Quality::High, Some(150.0)), [14.0, 46.0, 150.0]);
        assert_eq!(bounds(Quality::Low, Some(150.0)), [150.0]);
        assert_eq!(bounds(Quality::High, Some(0.0)).len(), 2, "a wrong number does not close the game");
        let mut w = World::new();
        w.insert_resource(QualityLevel(Quality::High));
        let sun = w.spawn(steps(Quality::High, None)).id();
        settings(&mut w, &core::SceneSettings { shadow_distance: Some(90.0), ..default() });
        let end = *w.get::<CascadeShadowConfig>(sun).unwrap().bounds.last().unwrap();
        assert!((end - 90.0).abs() < 0.01, "{end}");
    }

    #[test]
    fn hora_do_dia_gira_e_pinta_o_sol() {
        let mut w = World::new();
        w.init_resource::<SkyState>();
        w.insert_resource(QualityLevel(Quality::High));
        let e = w.spawn((Transform::default(), DirectionalLight { illuminance: 10_000.0, ..default() })).id();
        let l = core::Light { kind: core::LightKind::Directional, color: "#ffffff".into(), intensity: 10_000.0, range: 20.0, angle: 45.0, shadows: true,
            target: None, time_of_day: Some(17.6), day_seconds: 0.0, flicker: Flicker::None, flicker_speed: 4.0, flicker_amount: 0.5, flicker_offset: 0.0, baked: false };
        light(&mut w, e, &l, "sol", [0.0; 3]);
        let d = w.get::<DirectionalLight>(e).unwrap();
        let c = d.color.to_linear();
        assert!(c.blue < c.red * 0.7, "fim de tarde e laranja: {c:?}");
        assert!(d.illuminance > 5_000.0 && d.illuminance < 10_000.0);
        let fwd = w.get::<Transform>(e).unwrap().forward();
        assert!(fwd.y < 0.0 && fwd.y > -0.3, "sol baixo: {fwd:?}");
        set_time_of_day(&mut w, 12.0);
        assert_eq!(w.get::<DirectionalLight>(e).unwrap().illuminance, 10_000.0);
        assert!(w.resource::<SkyState>().dirty);
    }

    /// Pedido do usuario: arrastar o sol muda a luz, inclusive com o editor parado.
    #[test]
    fn mover_o_sol_muda_a_direcao_da_luz() {
        let mut app = App::new();
        app.add_systems(PostUpdate, aim);
        let l = core::Light { kind: core::LightKind::Directional, color: "#ffffff".into(), intensity: 10_000.0, range: 20.0, angle: 45.0, shadows: true,
            target: None, time_of_day: None, day_seconds: 0.0, flicker: Flicker::None, flicker_speed: 4.0, flicker_amount: 0.5, flicker_offset: 0.0, baked: false };
        assert_eq!(sun_target(&l, [0.0; 3]), Some(Vec3::ZERO), "sem rotacao, aponta para o centro");
        assert_eq!(sun_target(&l, [-50.0, 30.0, 0.0]), None, "cena antiga com rotacao continua igual");
        assert_eq!(sun_target(&core::Light { target: Some([1.0, 0.0, 2.0]), ..l.clone() }, [-50.0, 30.0, 0.0]), Some(Vec3::new(1.0, 0.0, 2.0)));
        let e = app.world_mut().spawn((Transform::from_xyz(10.0, 10.0, 0.0), DirectionalLight::default())).id();
        light(app.world_mut(), e, &l, "sol", [0.0; 3]);
        let f = app.world().get::<Transform>(e).unwrap().forward();
        assert!(f.x < -0.6 && f.y < -0.6, "do lado +X a luz vai para -X: {f:?}");
        app.world_mut().get_mut::<Transform>(e).unwrap().translation = Vec3::new(-10.0, 10.0, 0.0);
        app.update();
        let f = app.world().get::<Transform>(e).unwrap().forward();
        assert!(f.x > 0.6 && f.y < -0.6, "movido para -X, a luz vai para +X: {f:?}");
    }


    /// Giroflex: a malha com brilho pisca junto, sem mexer nos outros objetos do mesmo material.
    #[test]
    fn brilho_da_malha_pisca_com_a_luz() {
        let mut w = World::new();
        w.init_resource::<Assets<StandardMaterial>>();
        let shared = w.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial { emissive: LinearRgba::rgb(5.0, 0.0, 0.0), ..default() });
        let other = w.spawn(MeshMaterial3d(shared.clone())).id();
        let e = w.spawn((Transform::default(), PointLight::default(), MeshMaterial3d(shared.clone()))).id();
        let l = core::Light { kind: core::LightKind::Point, color: "#ff0000".into(), intensity: 1000.0, range: 10.0, angle: 45.0, shadows: false,
            target: None, time_of_day: None, day_seconds: 0.0, flicker: Flicker::Siren, flicker_speed: 2.0, flicker_amount: 1.0, flicker_offset: 0.5, baked: false };
        light(&mut w, e, &l, "giro", [0.0; 3]);
        let mine = w.get::<MeshMaterial3d<StandardMaterial>>(e).unwrap().0.clone();
        assert_ne!(mine, shared, "material proprio");
        assert_eq!(w.get::<MeshMaterial3d<StandardMaterial>>(other).unwrap().0, shared, "o outro objeto continua no material dividido");
        let f = w.get::<Flick>(e).unwrap();
        assert_eq!((f.offset, f.glow.as_ref().map(|g| g.1)), (0.5, Some(LinearRgba::rgb(5.0, 0.0, 0.0))));
    }

}
