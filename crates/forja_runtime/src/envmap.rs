//! What the sky gives to a camera, in two small cubes: the reflection (32 px per side, painted with the scene's sky
//! colors: top, horizon and a dark ground) and the light (8 px, `settings.sky_light`): the sky's color from above, the
//! horizon's from the sides and what the ground gives back from below. With `sky_light` 0 the light cube is 1 black
//! pixel and the ambient light alone lights the dull surfaces, as always.
//! LEVE: the cubes are painted only when the sky changes (refresh in visual.rs); nothing runs per frame, and Bevy's
//! shader already reads both. Quality: medium and high. Low has no cubes: there the mean of the sky's light joins the
//! ambient light of the camera.
use crate::*;
use bevy::{asset::RenderAssetUsages, light::EnvironmentMapLight, render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension}};
use forja_core::{Quality, visual as look};

const SIZE: u32 = 32;
const LIGHT_SIZE: u32 = 8;
/// Forca do reflexo em cd/m2. Com a exposicao padrao do Bevy (EV100 9,7), 1000 deixa o ceu refletido perto do fundo.
pub const INTENSITY: f32 = 1000.0;
/// How much of the horizon's color the ground gives back as light.
const GROUND: f32 = 0.35;

/// The two cubes and the colors they were painted with.
#[derive(Resource)]
struct Env { specular: Handle<Image>, diffuse: Handle<Image>, last: Option<[u8; 6]>, light: SkyLight }

/// Light that the sky gives to the scene now, in cd/m2 (`Default` = none). The color depends only on the height of the
/// direction, so 4 numbers per color keep all of it (spherical harmonics: bands 0, 1, 2 and 4; band 3 adds nothing to
/// what a surface receives). Band 4 takes the biggest error from 4% to 1.4%.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct SkyLight { zen: Vec3, hor: Vec3, strength: f32, bands: [Vec3; 4] }
/// Shape of band 4.
fn band4(y: f32) -> f32 { (35.0 * y * y * y * y - 30.0 * y * y + 3.0) / 8.0 }
impl SkyLight {
    pub fn new(zen: look::Rgb, hor: look::Rgb, strength: f32) -> Self {
        if strength <= 0.0 { return Self::default(); }
        let mut s = Self { zen: zen.into(), hor: hor.into(), strength, bands: [Vec3::ZERO; 4] };
        const STEPS: usize = 64;
        for i in 0..STEPS {
            let y = (i as f32 + 0.5) / STEPS as f32 * 2.0 - 1.0;
            let c = s.toward(y) / STEPS as f32;
            s.bands[0] += c;
            s.bands[1] += c * 3.0 * y;
            s.bands[2] += c * 5.0 * (1.5 * y * y - 0.5);
            s.bands[3] += c * 9.0 * band4(y);
        }
        s
    }
    pub fn on(&self) -> bool { self.strength > 0.0 }
    /// What is seen looking in a direction with height `y` (-1 = down, 1 = up).
    pub fn toward(&self, y: f32) -> Vec3 {
        let c = if y >= 0.0 { self.hor.lerp(self.zen, look::smooth(0.0, 0.6, y)) } else { self.hor * (1.0 + (GROUND - 1.0) * look::smooth(0.0, 0.25, -y)) };
        c * INTENSITY * self.strength
    }
    /// What reaches a surface whose normal has height `y`: 1 = it faces up, 0 = a wall, -1 = it faces down.
    pub fn at(&self, y: f32) -> Vec3 {
        let [a, b, c, d] = self.bands;
        (a + b * (2.0 / 3.0 * y) + c * (0.25 * (1.5 * y * y - 0.5)) - d * (band4(y) / 24.0)).max(Vec3::ZERO)
    }
    /// The same light with no direction: the mean of every surface.
    pub fn mean(&self) -> Vec3 { self.bands[0] }
}

fn cube(size: u32, data: Vec<u8>, format: TextureFormat) -> Image {
    let mut img = Image::new(Extent3d { width: size, height: size, depth_or_array_layers: 6 }, TextureDimension::D2, data, format, RenderAssetUsages::default());
    img.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
    img
}
fn black() -> Image { cube(1, [0, 0, 0, 255].repeat(6), TextureFormat::Rgba8UnormSrgb) }

fn env(world: &mut World) -> Option<(Handle<Image>, Handle<Image>)> {
    if let Some(e) = world.get_resource::<Env>() { return Some((e.specular.clone(), e.diffuse.clone())); }
    let mut images = world.get_resource_mut::<Assets<Image>>()?;
    let specular = images.add(cube(SIZE, vec![0; (SIZE * SIZE * 6 * 4) as usize], TextureFormat::Rgba8UnormSrgb));
    let diffuse = images.add(black());
    world.insert_resource(Env { specular: specular.clone(), diffuse: diffuse.clone(), last: None, light: SkyLight::default() });
    Some((specular, diffuse))
}

/// A game camera without the cubes (low quality): the mean of the sky's light goes into its ambient light.
#[derive(Component)]
struct Flat;

/// FORJA_X_SEM_REFLEXO=1 tira, so para medir o custo.
fn wanted(q: Quality) -> bool { q >= Quality::Medium && std::env::var_os("FORJA_X_SEM_REFLEXO").is_none() }

/// Makes the cubes when the game starts, before there is a camera. Bevy gives a camera its environment map only when the
/// images were on the video card before that frame. Made together with the first camera, they came one frame late: every
/// material was compiled without the reflection, and then all of them again with it.
pub fn early(world: &mut World) {
    if wanted(crate::visual::device_quality(world)) { env(world); }
}

/// Liga ou tira o reflexo do ceu numa camera, pela qualidade.
pub fn camera(world: &mut World, e: Entity, q: Quality) {
    // Sem imagens (testes sem render), sem reflexo.
    let cubes = if wanted(q) { env(world) } else { None };
    let mut w = world.entity_mut(e);
    if let Some((specular_map, diffuse_map)) = cubes {
        w.remove::<(Flat, AmbientLight)>().insert(EnvironmentMapLight { diffuse_map, specular_map, intensity: INTENSITY, ..default() });
        return;
    }
    w.remove::<EnvironmentMapLight>().insert(Flat);
    // A camera made after the last change of the sky gets its light now.
    let light = world.get_resource::<SkyLight>().copied().unwrap_or_default();
    flat(world, &light);
}

/// Cor do ceu numa direcao com altura `y` (-1 = chao, 1 = alto), em linear.
pub fn sky_at(y: f32, zen: look::Rgb, hor: look::Rgb) -> look::Rgb {
    if y >= 0.0 { look::mix(hor, zen, look::smooth(0.0, 0.6, y)) }
    else { look::mix(hor, [hor[0] * 0.18, hor[1] * 0.18, hor[2] * 0.2], look::smooth(0.0, 0.25, -y)) }
}

/// Repinta os cubos com as cores do ceu. So mexe na imagem quando a cor muda de verdade (passo de 1/255).
pub fn paint(world: &mut World, zen: look::Rgb, hor: look::Rgb, sky_light: f32) {
    let light = SkyLight::new(zen, hor, sky_light);
    world.insert_resource(light);
    flat(world, &light);
    let Some(e) = world.get_resource::<Env>() else { return };
    let q = |c: look::Rgb| c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    let (a, b) = (q(zen), q(hor));
    let key = [a[0], a[1], a[2], b[0], b[1], b[2]];
    let (new_sky, new_light) = (e.last != Some(key), e.light.strength != light.strength);
    if !new_sky && !new_light { return; }
    let (specular, diffuse, was_on) = (e.specular.clone(), e.diffuse.clone(), e.light.on());
    let mut e = world.resource_mut::<Env>();
    (e.last, e.light) = (Some(key), light);
    let mut images = world.resource_mut::<Assets<Image>>();
    if new_sky && let Some(mut img) = images.get_mut(&specular) { img.data = Some(reflection(zen, hor)); }
    if (light.on() || was_on) && let Some(mut img) = images.get_mut(&diffuse) { *img = if light.on() { light_cube(&light) } else { black() }; }
}

fn reflection(zen: look::Rgb, hor: look::Rgb) -> Vec<u8> {
    // Altura da direcao de cada linha do lado (a coluna nao muda a altura nos lados; em cima e embaixo e fixa).
    let row = |r: u32| -(2.0 * (r as f32 + 0.5) / SIZE as f32 - 1.0);
    let srgb = |c: look::Rgb| { let s = Color::linear_rgb(c[0], c[1], c[2]).to_srgba(); [s.red, s.green, s.blue].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8) };
    let mut data = Vec::with_capacity((SIZE * SIZE * 6 * 4) as usize);
    for face in 0..6 {
        for r in 0..SIZE {
            let y = match face { 2 => 1.0, 3 => -1.0, _ => row(r) };
            let [cr, cg, cb] = srgb(sky_at(y, zen, hor));
            for _ in 0..SIZE { data.extend_from_slice(&[cr, cg, cb, 255]); }
        }
    }
    data
}

/// The light of every direction: each pixel is what a surface that faces it receives (in parts of `INTENSITY`).
fn light_cube(light: &SkyLight) -> Image {
    let at = |i: u32| 2.0 * (i as f32 + 0.5) / LIGHT_SIZE as f32 - 1.0;
    let mut data = Vec::with_capacity((LIGHT_SIZE * LIGHT_SIZE * 6 * 4) as usize);
    for face in 0..6 {
        for r in 0..LIGHT_SIZE {
            for c in 0..LIGHT_SIZE {
                let len = (1.0 + at(r) * at(r) + at(c) * at(c)).sqrt();
                let y = match face { 2 => 1.0, 3 => -1.0, _ => -at(r) } / len;
                data.extend_from_slice(&crate::lightmap::rgb9e5((light.at(y) / INTENSITY).to_array()).to_le_bytes());
            }
        }
    }
    cube(LIGHT_SIZE, data, TextureFormat::Rgb9e5Ufloat)
}

/// The scene's ambient light. With `sky_light`, a negative alpha tells the project shaders to add the light cube
/// (core/shader.rs, `forja_sky`): no shader reads the alpha of the ambient light, and one look at it is cheaper than
/// reading the cube in every scene that has no light in it.
pub fn ambient(color: Color, brightness: f32, sky_light: f32) -> GlobalAmbientLight {
    if sky_light > 0.0 { GlobalAmbientLight { color: color.with_alpha(-1.0), brightness: brightness.max(0.001), ..default() } }
    else { GlobalAmbientLight { color, brightness, ..default() } }
}

/// Cameras without the cubes: ambient light of the scene plus the mean of the sky's light.
fn flat(world: &mut World, light: &SkyLight) {
    let cams: Vec<Entity> = world.query_filtered::<Entity, With<Flat>>().iter(world).collect();
    let Some(a) = world.get_resource::<GlobalAmbientLight>().cloned() else { return };
    let c = a.color.to_linear();
    let sum = Vec3::new(c.red, c.green, c.blue) * a.brightness + light.mean();
    for e in cams {
        let mut w = world.entity_mut(e);
        if light.on() { w.insert(AmbientLight { color: Color::linear_rgb(sum.x, sum.y, sum.z), brightness: 1.0, affects_lightmapped_meshes: a.affects_lightmapped_meshes }); }
        else { w.remove::<AmbientLight>(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alto_e_ceu_horizonte_no_meio_chao_escuro() {
        let (zen, hor) = ([0.1, 0.3, 0.9], [0.8, 0.85, 0.9]);
        let perto = |a: look::Rgb, b: look::Rgb| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-5);
        assert!(perto(sky_at(1.0, zen, hor), zen));
        assert!(perto(sky_at(0.0, zen, hor), hor));
        let chao = sky_at(-1.0, zen, hor);
        assert!(chao[0] < 0.2 && chao[2] < 0.2, "{chao:?}");
    }

    /// The bands give the same light as summing the sky seen by a surface, direction by direction.
    #[test]
    fn sky_light_is_the_sum_of_what_each_surface_sees() {
        let s = SkyLight::new([0.24, 0.48, 0.8], [0.66, 0.77, 0.91], 1.0);
        for k in -4..=4 {
            let y = k as f32 / 4.0;
            let n = Vec3::new((1.0 - y * y).max(0.0).sqrt(), y, 0.0);
            let (mut sum, mut weight) = (Vec3::ZERO, 0.0);
            for i in 0..200 { for j in 0..200 {
                let h = (i as f32 + 0.5) / 100.0 - 1.0;
                let a = (j as f32 + 0.5) / 200.0 * std::f32::consts::TAU;
                let r = (1.0 - h * h).sqrt();
                let k = Vec3::new(r * a.cos(), h, r * a.sin()).dot(n).max(0.0);
                sum += s.toward(h) * k;
                weight += k;
            } }
            let (got, want) = (s.at(y), sum / weight);
            assert!((got - want).abs().max_element() < 0.02 * want.max_element(), "height {y}: {got} instead of {want}");
        }
        assert!(s.at(1.0).y > s.at(0.0).y && s.at(0.0).y > s.at(-1.0).y && s.at(-1.0).y > 0.0, "more light from above, never black");
        assert!(s.at(1.0).z > s.at(1.0).x, "blue from above");
        let twice = SkyLight::new([0.24, 0.48, 0.8], [0.66, 0.77, 0.91], 2.0);
        assert!((twice.at(0.3) - s.at(0.3) * 2.0).length() < 0.5);
        assert!(!SkyLight::new([1.0; 3], [1.0; 3], 0.0).on() && SkyLight::default().at(1.0) == Vec3::ZERO);
    }

    fn world() -> World {
        let mut w = World::new();
        w.insert_resource(Assets::<Image>::default());
        w.insert_resource(ambient(Color::WHITE, 100.0, 0.0));
        w
    }
    fn light_image(w: &World) -> &Image { w.resource::<Assets<Image>>().get(&w.resource::<Env>().diffuse).unwrap() }

    /// Off: 1 black pixel, as always. On: the light cube. Off again: black again. The sky that did not change is not
    /// painted twice.
    #[test]
    fn the_light_cube_follows_the_setting() {
        let mut w = world();
        let cam = w.spawn_empty().id();
        camera(&mut w, cam, Quality::Medium);
        let (zen, hor) = ([0.1, 0.3, 0.9], [0.8, 0.85, 0.9]);
        paint(&mut w, zen, hor, 0.0);
        assert_eq!((light_image(&w).width(), light_image(&w).data.as_deref()), (1, Some(&[0, 0, 0, 255].repeat(6)[..])));
        paint(&mut w, zen, hor, 1.0);
        assert_eq!((light_image(&w).width(), light_image(&w).texture_descriptor.format), (LIGHT_SIZE, TextureFormat::Rgb9e5Ufloat));
        assert!(w.get::<EnvironmentMapLight>(cam).is_some() && w.get::<AmbientLight>(cam).is_none(), "with the cube, the camera keeps the scene's ambient light");
        let h = w.resource::<Env>().diffuse.clone();
        w.resource_mut::<Assets<Image>>().get_mut(&h).unwrap().data = None;
        paint(&mut w, zen, hor, 1.0);
        assert!(light_image(&w).data.is_none(), "nothing changed, nothing painted");
        paint(&mut w, zen, hor, 2.0);
        assert!(light_image(&w).data.is_some());
        paint(&mut w, zen, hor, 0.0);
        assert_eq!(light_image(&w).width(), 1);
        assert!(!w.resource::<SkyLight>().on());
    }

    /// The cubes are there before the first camera, and it takes the same ones. Low quality makes none.
    #[test]
    fn the_cubes_come_before_the_camera() {
        for (q, made) in [(Quality::Low, 0), (Quality::Medium, 2), (Quality::High, 2)] {
            let mut app = App::new();
            app.add_plugins(crate::visual::plugin).insert_resource(Assets::<Image>::default()).insert_resource(crate::visual::QualityLevel(q));
            app.world_mut().run_schedule(Startup);
            let count = |w: &World| w.resource::<Assets<Image>>().len();
            assert_eq!(count(app.world()), made, "{q:?}");
            let cam = app.world_mut().spawn_empty().id();
            camera(app.world_mut(), cam, q);
            assert_eq!((count(app.world()), app.world().get::<EnvironmentMapLight>(cam).is_some()), (made, made > 0), "{q:?}");
        }
    }

    /// Low quality has no cubes: the camera gets the ambient light plus the mean of the sky's light, and loses it when
    /// the setting goes back to 0 or the quality goes up.
    #[test]
    fn low_quality_gets_the_mean_of_the_sky() {
        let mut w = world();
        let cam = w.spawn_empty().id();
        camera(&mut w, cam, Quality::Low);
        paint(&mut w, [0.5; 3], [0.5; 3], 0.0);
        assert!(w.get::<AmbientLight>(cam).is_none());
        paint(&mut w, [0.5; 3], [0.5; 3], 1.0);
        let a = w.get::<AmbientLight>(cam).unwrap();
        let got = a.color.to_linear().green * a.brightness;
        assert!(got > 400.0 && got < 600.0, "100 of ambient plus the mean of a half bright sky: {got}");
        paint(&mut w, [0.5; 3], [0.5; 3], 0.0);
        assert!(w.get::<AmbientLight>(cam).is_none());
        paint(&mut w, [0.5; 3], [0.5; 3], 1.0);
        let late = w.spawn_empty().id();
        camera(&mut w, late, Quality::Low);
        assert_eq!(w.get::<AmbientLight>(late).map(|a| a.color), w.get::<AmbientLight>(cam).map(|a| a.color), "a camera made later gets it too");
        camera(&mut w, cam, Quality::High);
        assert!(w.get::<AmbientLight>(cam).is_none() && w.get::<EnvironmentMapLight>(cam).is_some());
    }

    /// The project shaders read the light cube only when the alpha of the ambient light is negative.
    #[test]
    fn the_ambient_tells_the_shaders_about_the_sky() {
        let alpha = |b, s| { let a = ambient(Color::WHITE, b, s); a.color.to_linear().alpha * a.brightness };
        assert!(alpha(300.0, 0.0) > 0.0 && alpha(300.0, 1.0) < 0.0 && alpha(0.0, 1.0) < 0.0);
        assert_eq!(ambient(Color::WHITE, 300.0, 1.0).brightness, 300.0);
    }
}
