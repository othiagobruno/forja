//! Reflexo do ceu: um cubo pequeno (32 px por lado) pintado com as cores do ceu da cena (alto, horizonte e um chao
//! escuro), usado so como reflexo (especular). Metal liso (cromado, ouro, prata) passa a mostrar o ceu, e o resto
//! da cena fica com a mesma luz de antes: a parte difusa e preta, quem ilumina o fosco continua sendo o ambiente.
//! LEVE: o cubo so e repintado quando as cores do ceu mudam (refresh do visual); nada roda por quadro.
//! Qualidade: media e alta. Na baixa, sem reflexo (como antes).
use crate::*;
use bevy::{asset::RenderAssetUsages, light::EnvironmentMapLight, render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension}};
use forja_core::{Quality, visual as look};

const SIZE: u32 = 32;
/// Forca do reflexo em cd/m2. Com a exposicao padrao do Bevy (EV100 9,7), 1000 deixa o ceu refletido perto do fundo.
pub const INTENSITY: f32 = 1000.0;

/// Os dois cubos: o do reflexo (repintado com o ceu) e o difuso, preto, de 1 px.
#[derive(Resource)]
struct Env { specular: Handle<Image>, diffuse: Handle<Image>, last: Option<[u8; 6]> }

fn cube(size: u32, data: Vec<u8>) -> Image {
    let mut img = Image::new(Extent3d { width: size, height: size, depth_or_array_layers: 6 }, TextureDimension::D2, data,
        TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default());
    img.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
    img
}

fn env(world: &mut World) -> Option<(Handle<Image>, Handle<Image>)> {
    if let Some(e) = world.get_resource::<Env>() { return Some((e.specular.clone(), e.diffuse.clone())); }
    let mut images = world.get_resource_mut::<Assets<Image>>()?;
    let specular = images.add(cube(SIZE, vec![0; (SIZE * SIZE * 6 * 4) as usize]));
    let diffuse = images.add(cube(1, [0, 0, 0, 255].repeat(6)));
    world.insert_resource(Env { specular: specular.clone(), diffuse: diffuse.clone(), last: None });
    Some((specular, diffuse))
}

/// Liga ou tira o reflexo do ceu numa camera, pela qualidade.
pub fn camera(world: &mut World, e: Entity, q: Quality) {
    // FORJA_X_SEM_REFLEXO=1 tira, so para medir o custo.
    if q < Quality::Medium || std::env::var_os("FORJA_X_SEM_REFLEXO").is_some() { world.entity_mut(e).remove::<EnvironmentMapLight>(); return; }
    // Sem imagens (testes sem render), sem reflexo.
    let Some((specular_map, diffuse_map)) = env(world) else { return };
    world.entity_mut(e).insert(EnvironmentMapLight { diffuse_map, specular_map, intensity: INTENSITY, ..default() });
}

/// Cor do ceu numa direcao com altura `y` (-1 = chao, 1 = alto), em linear.
pub fn sky_at(y: f32, zen: look::Rgb, hor: look::Rgb) -> look::Rgb {
    if y >= 0.0 { look::mix(hor, zen, look::smooth(0.0, 0.6, y)) }
    else { look::mix(hor, [hor[0] * 0.18, hor[1] * 0.18, hor[2] * 0.2], look::smooth(0.0, 0.25, -y)) }
}

/// Repinta o cubo com as cores do ceu. So mexe na imagem quando a cor muda de verdade (passo de 1/255).
pub fn paint(world: &mut World, zen: look::Rgb, hor: look::Rgb) {
    let Some(e) = world.get_resource::<Env>() else { return };
    let q = |c: look::Rgb| c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    let (a, b) = (q(zen), q(hor));
    let key = [a[0], a[1], a[2], b[0], b[1], b[2]];
    if e.last == Some(key) { return; }
    let h = e.specular.clone();
    world.resource_mut::<Env>().last = Some(key);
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
    if let Some(mut img) = world.resource_mut::<Assets<Image>>().get_mut(&h) { img.data = Some(data); }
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
}
