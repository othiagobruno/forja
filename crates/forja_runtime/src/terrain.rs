//! Terreno: relevo de uma imagem em tons de cinza, ate 4 texturas misturadas por uma imagem de pintura (ou pelo
//! proprio relevo) e pedacos com versoes mais simples de longe. A troca de versao e suave (a Bevy mistura as duas
//! por um instante) e cada pedaco tem uma saia para baixo que tapa a fresta entre versoes diferentes.
use crate::{core::terrain::{Relief, MAX_LAYERS}, *};
use bevy::{
    asset::{uuid_handle, RenderAssetUsages},
    camera::visibility::VisibilityRange,
    image::{ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    mesh::{Indices, PrimitiveTopology},
    pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin},
    render::{render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat}, RenderApp},
    shader::{Shader, ShaderRef},
};
use std::{collections::HashSet, sync::Arc};

/// Quadrados de lado em cada pedaco, na versao mais detalhada.
const CHUNK: usize = 64;
/// Versoes de cada pedaco: 64, 32, 16 e 8 quadrados de lado.
const LEVELS: usize = 4;
/// "Sem fim" para a ultima versao: infinito vira NaN na conta da mistura da placa de video.
const FAR: f32 = 1.0e7;
const SHADER: Handle<Shader> = uuid_handle!("5b0c2f3e-7d4a-4b8e-9a61-2f1d3c4b5a69");

pub type GroundMaterial = ExtendedMaterial<StandardMaterial, Ground>;

/// O que o shader do terreno recebe alem do material comum.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct Ground {
    #[uniform(100)]
    pub info: GroundInfo,
    /// O jeito de ler desta imagem vale para todas: repete, suaviza e usa as versoes menores de longe.
    #[texture(101)]
    #[sampler(102)]
    pub layer0: Option<Handle<Image>>,
    #[texture(103)]
    pub layer1: Option<Handle<Image>>,
    #[texture(104)]
    pub layer2: Option<Handle<Image>>,
    #[texture(105)]
    pub layer3: Option<Handle<Image>>,
    #[texture(106)]
    pub splat: Option<Handle<Image>>,
}
#[derive(Clone, Copy, Debug, Default, Reflect, ShaderType)]
pub struct GroundInfo {
    /// Repeticoes das texturas na largura e na profundidade
    pub tiles: Vec2,
    /// Quantas texturas existem (1 a 4)
    pub count: f32,
    /// Pixels de lado da pintura, para nao ler a beirada do outro lado
    pub splat_px: f32,
    pub tint: [Vec4; 4],
}
impl MaterialExtension for Ground {
    fn fragment_shader() -> ShaderRef { SHADER.into() }
}

/// O relevo pronto para consultar: altura em metros num ponto do terreno.
pub struct Surface { pub relief: Relief, pub size: core::V3 }
impl Surface {
    /// Altura em metros, no espaco do objeto (x e z a partir do centro).
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let (u, v) = (x / self.size[0] + 0.5, z / self.size[2] + 0.5);
        self.relief.at(u, v) * self.size[1]
    }
}

/// Pedaco desenhado do terreno ou versao leve de um modelo: feito pelo motor, some junto com o objeto.
#[derive(Component)]
pub struct Made;
/// Terreno esperando a imagem de relevo chegar.
#[derive(Component)]
struct Pending { image: Handle<Image>, id: String, def: core::Terrain }
/// Imagens de textura do terreno: ganham as versoes menores (mipmaps) ao chegar.
#[derive(Resource, Default)]
struct Mips(HashSet<AssetId<Image>>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Mips>().add_systems(Update, pending).add_systems(PostUpdate, mips.after(bevy::asset::AssetEventSystems));
    if app.get_sub_app(RenderApp).is_none() { return; }
    if let Some(mut s) = app.world_mut().get_resource_mut::<Assets<Shader>>() { let _ = s.insert(SHADER.id(), Shader::from_wesl(include_str!("terrain.wesl"), "forja/terrain.wesl")); }
    app.add_plugins(MaterialPlugin::<GroundMaterial>::default());
}

/// Imagem que so o processador le (relevo): fica fora da placa de video.
fn cpu(server: &AssetServer, path: &str) -> Handle<Image> {
    server.load_builder().with_settings(|s: &mut ImageLoaderSettings| { s.is_srgb = false; s.expand_grayscale = false; s.asset_usage = RenderAssetUsages::MAIN_WORLD; }).load(path.to_string())
}
/// Pintura: valores, nao cores; nao repete.
fn mask(server: &AssetServer, path: &str) -> Handle<Image> {
    server.load_builder().with_settings(|s: &mut ImageLoaderSettings| { s.is_srgb = false; s.sampler = ImageSampler::linear(); }).load(path.to_string())
}
/// Textura do chao: repete e fica nitida olhando de lado.
fn layer(server: &AssetServer, path: &str) -> Handle<Image> {
    server.load_builder().with_settings(|s: &mut ImageLoaderSettings| {
        s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::Repeat,
            mag_filter: ImageFilterMode::Linear, min_filter: ImageFilterMode::Linear, mipmap_filter: ImageFilterMode::Linear,
            anisotropy_clamp: 8, ..default()
        });
    }).load(path.to_string())
}

/// Arquivos dos terrenos da cena, pedidos antes de montar (com o jeito certo de ler cada um).
pub fn preload(world: &mut World, grounds: &[core::Terrain]) -> Vec<(String, UntypedHandle)> {
    let server = world.resource::<AssetServer>().clone();
    let mut out = vec![];
    for t in grounds {
        if !t.heightmap.is_empty() { out.push((t.heightmap.clone(), cpu(&server, &t.heightmap).untyped())); }
        if let Some(s) = &t.splatmap { out.push((s.clone(), mask(&server, s).untyped())); }
        for l in t.layers.iter().take(MAX_LAYERS) {
            let h = layer(&server, &l.texture);
            world.resource_mut::<Mips>().0.insert(h.id());
            out.push((l.texture.clone(), h.untyped()));
        }
    }
    out
}

pub fn attach(world: &mut World, e: Entity, id: &str, t: &core::Terrain) {
    clear(world, e);
    if t.heightmap.trim().is_empty() { return; }
    let image = cpu(world.resource::<AssetServer>(), &t.heightmap);
    world.entity_mut(e).insert(Pending { image, id: id.into(), def: t.clone() });
    // Ja carregada (cena aberta pelo jogo): monta agora, para o script ja achar o chao no primeiro passo.
    build_if_ready(world, e);
}

/// Tira os pedacos e a colisao de antes (mudanca ao vivo).
fn clear(world: &mut World, e: Entity) {
    let old: Vec<Entity> = world.get::<Children>(e).map(|c| c.iter().filter(|k| world.get::<Made>(*k).is_some()).collect()).unwrap_or_default();
    for k in old { world.entity_mut(k).despawn(); }
    world.entity_mut(e).remove::<(Pending, Collider)>();
}

fn pending(world: &mut World) {
    let waiting: Vec<Entity> = world.query_filtered::<Entity, With<Pending>>().iter(world).collect();
    for e in waiting { build_if_ready(world, e); }
}

fn build_if_ready(world: &mut World, e: Entity) {
    let Some(p) = world.get::<Pending>(e) else { return };
    let (h, id, def) = (p.image.clone(), p.id.clone(), p.def.clone());
    let server = world.resource::<AssetServer>();
    if server.load_state(h.id()).is_failed() {
        world.entity_mut(e).remove::<Pending>();
        if world.contains_resource::<script::Scripts>() { script::error(world, format!("'{id}': heightmap image '{}' didn't load", def.heightmap)); }
        return;
    }
    let Some(img) = world.resource::<Assets<Image>>().get(&h) else { return };
    let Some(relief) = relief(img) else {
        world.entity_mut(e).remove::<Pending>();
        if world.contains_resource::<script::Scripts>() { script::error(world, format!("'{id}': heightmap image '{}' is empty or in a format the terrain can't read", def.heightmap)); }
        return;
    };
    world.entity_mut(e).remove::<Pending>();
    build(world, e, &id, &def, relief);
}

/// Tons de cinza de 0 a 1. Imagem de 8 bits sai suavizada (sem degraus).
pub fn relief(img: &Image) -> Option<Relief> {
    let (w, h) = (img.width() as usize, img.height() as usize);
    if w < 2 || h < 2 || img.data.is_none() { return None; }
    img.get_color_at(0, 0).ok()?;
    let eight = matches!(img.texture_descriptor.format, TextureFormat::R8Unorm | TextureFormat::Rg8Unorm | TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb | TextureFormat::Bgra8Unorm | TextureFormat::Bgra8UnormSrgb);
    Some(Relief::new(w, h, |x, y| img.get_color_at(x as u32, y as u32).map_or(0.0, |c| c.to_linear().red), eight))
}

fn build(world: &mut World, e: Entity, id: &str, t: &core::Terrain, relief: Relief) {
    let size = t.size;
    let solid = solid(&relief, size);
    {
        let mut w = world.entity_mut(e);
        w.insert((solid, Friction::new(t.friction), Restitution::new(0.0)));
        w.insert_if_new(RigidBody::Static);
        w.insert_if_new(CollisionEventsEnabled);
    }
    let ranges = ranges(t.lod_distance);
    let material = material(world, t, &relief, ranges.len() > 1);
    let pieces = pieces(&relief, size, ranges.len());
    for (center, levels) in pieces {
        for (l, mesh) in levels.into_iter().enumerate() {
            let h = world.resource_mut::<Assets<Mesh>>().add(mesh);
            let mut k = world.spawn((Made, Name::new("terreno"), Mesh3d(h), Transform::from_translation(center), Visibility::Inherited, bevy::light::NotShadowCaster, ChildOf(e)));
            match &material { Ok(m) => k.insert(MeshMaterial3d(m.clone())), Err(m) => k.insert(MeshMaterial3d(m.clone())) };
            if ranges.len() > 1 { k.insert(ranges[l].clone()); }
        }
    }
    if world.contains_resource::<script::Scripts>() { script::with(world, |s| s.grounds.insert(id.into(), Arc::new(Surface { relief, size }))); }
}

/// Colisao: o mesmo relevo, ponto a ponto. O parry guarda a grade coluna por coluna (Z dentro de X) e conta as
/// linhas como Z: a grade vai com nz linhas e nx colunas.
/// Com FIX_INTERNAL_EDGES: sem isso o corpo que escorrega ou rola bate na aresta entre dois triangulos (como num
/// degrau), pula um pouco, perde o atrito e nunca para numa rampa.
fn solid(r: &Relief, size: core::V3) -> Collider {
    use avian3d::parry::{shape::{HeightFieldFlags, SharedShape}, utils::Array2};
    let flat: Vec<f32> = (0..r.nx).flat_map(|x| (0..r.nz).map(move |z| (x, z))).map(|(x, z)| r.get(x, z)).collect();
    SharedShape::heightfield_with_flags(Array2::new(r.nz, r.nx, flat), Vec3::new(size[0], size[1], size[2]), HeightFieldFlags::FIX_INTERNAL_EDGES).into()
}

/// Faixa de distancia de cada versao: a 1a ate `d`, cada uma depois ate o dobro. A troca dura 10% da distancia.
fn ranges(d: f32) -> Vec<VisibilityRange> {
    if d <= 0.0 { return vec![VisibilityRange::abrupt(0.0, FAR)]; }
    (0..LEVELS).map(|l| {
        let from = if l == 0 { 0.0 } else { d * (1 << (l - 1)) as f32 };
        let to = if l + 1 == LEVELS { FAR } else { d * (1 << l) as f32 };
        VisibilityRange { start_margin: from * 0.9..from, end_margin: if to >= FAR { FAR..FAR } else { to * 0.9..to }, use_aabb: false }
    }).collect()
}

/// Material do chao. Sem a placa de video (testes), o material comum com a 1a textura.
/// `lod`: com versoes, o material passa a poder descartar (Mask com corte 0, que nunca corta). So assim a Bevy faz
/// a mistura das versoes tambem na passada de profundidade (qualidade alta); sem isso a mistura abre buracos.
fn material(world: &mut World, t: &core::Terrain, relief: &Relief, lod: bool) -> Result<Handle<GroundMaterial>, Handle<StandardMaterial>> {
    let server = world.resource::<AssetServer>().clone();
    let layers: Vec<Handle<Image>> = t.layers.iter().take(MAX_LAYERS).map(|l| layer(&server, &l.texture)).collect();
    for h in &layers { world.resource_mut::<Mips>().0.insert(h.id()); }
    let base = StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.92, reflectance: 0.3, alpha_mode: if lod { AlphaMode::Mask(0.0) } else { AlphaMode::Opaque }, ..default() };
    if !world.contains_resource::<Assets<GroundMaterial>>() {
        let tex = layers.first().cloned();
        return Err(world.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial { base_color_texture: tex, ..base }));
    }
    let n = layers.len().max(1);
    let (splat, px) = match &t.splatmap {
        Some(p) => (mask(&server, p), 0.0),
        None => {
            let px = relief.auto_splat(n, t.size);
            let mut img = Image::new(Extent3d { width: relief.nx as u32, height: relief.nz as u32, depth_or_array_layers: 1 }, TextureDimension::D2,
                px.into_iter().flatten().collect(), TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD);
            img.sampler = ImageSampler::linear();
            (world.resource_mut::<Assets<Image>>().add(img), relief.nx.max(relief.nz) as f32)
        }
    };
    let tint: [Vec4; 4] = std::array::from_fn(|i| t.layers.get(i).map_or(Vec4::ONE, |l| Vec4::from(spawn::color(&l.color).to_linear().to_f32_array())));
    let scale = t.texture_scale.max(0.01);
    let info = GroundInfo { tiles: Vec2::new(t.size[0] / scale, t.size[2] / scale), count: n as f32, splat_px: px, tint };
    let mut l = layers.into_iter();
    Ok(world.resource_mut::<Assets<GroundMaterial>>().add(ExtendedMaterial {
        base,
        extension: Ground { info, layer0: l.next(), layer1: l.next(), layer2: l.next(), layer3: l.next(), splat: Some(splat) },
    }))
}

/// Pedacos do terreno: centro de cada um e uma malha por versao, da mais detalhada a mais simples.
fn pieces(r: &Relief, size: core::V3, levels: usize) -> Vec<(Vec3, Vec<Mesh>)> {
    let (sx, sz) = r.step(size);
    let at = |x: usize, z: usize| Vec3::new(x as f32 * sx - size[0] / 2.0, r.get(x, z) * size[1], z as f32 * sz - size[2] / 2.0);
    let mut out = vec![];
    for z0 in (0..r.nz - 1).step_by(CHUNK) {
        for x0 in (0..r.nx - 1).step_by(CHUNK) {
            let (x1, z1) = ((x0 + CHUNK).min(r.nx - 1), (z0 + CHUNK).min(r.nz - 1));
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for z in z0..=z1 { for x in x0..=x1 { let h = r.get(x, z); lo = lo.min(h); hi = hi.max(h); } }
            let center = Vec3::new((at(x0, z0).x + at(x1, z0).x) / 2.0, (lo + hi) / 2.0 * size[1], (at(x0, z0).z + at(x0, z1).z) / 2.0);
            let meshes = (0..levels).map(|l| piece(r, size, (x0, x1), (z0, z1), 1 << l, center, &at)).collect();
            out.push((center, meshes));
        }
    }
    out
}

/// Pontos de `a` ate `b` pulando de `s` em `s`, sempre com o ultimo.
fn ticks(a: usize, b: usize, s: usize) -> Vec<usize> {
    let mut v: Vec<usize> = (a..b).step_by(s).collect();
    v.push(b);
    v
}

fn piece(r: &Relief, size: core::V3, (x0, x1): (usize, usize), (z0, z1): (usize, usize), step: usize, center: Vec3, at: &impl Fn(usize, usize) -> Vec3) -> Mesh {
    let (xs, zs) = (ticks(x0, x1, step), ticks(z0, z1, step));
    let (w, d) = (xs.len(), zs.len());
    let (mut pos, mut nor, mut uv, mut ix) = (vec![], vec![], vec![], vec![]);
    let (u, v) = ((r.nx - 1) as f32, (r.nz - 1) as f32);
    for &z in &zs {
        for &x in &xs {
            pos.push((at(x, z) - center).to_array());
            nor.push(r.normal(x, z, size));
            uv.push([x as f32 / u, z as f32 / v]);
        }
    }
    for j in 0..d - 1 {
        for i in 0..w - 1 {
            let (a, b, c, e) = ((j * w + i) as u32, (j * w + i + 1) as u32, ((j + 1) * w + i) as u32, ((j + 1) * w + i + 1) as u32);
            ix.extend([a, c, b, b, c, e]);
        }
    }
    // Saia: a borda repetida mais abaixo, virada para fora. Tapa a fresta quando o vizinho esta noutra versao.
    // Na beirada do terreno inteiro nao precisa (e apareceria por baixo).
    let drop = (size[1] * 0.04).max(r.step(size).0.max(r.step(size).1) * step as f32);
    let mut skirt = |edge: Vec<usize>, flip: bool| {
        let base = pos.len() as u32;
        for &k in &edge {
            let p = pos[k];
            pos.push([p[0], p[1] - drop, p[2]]);
            nor.push(nor[k]);
            uv.push(uv[k]);
        }
        for i in 0..edge.len() - 1 {
            let (a, b, c, e) = (edge[i] as u32, edge[i + 1] as u32, base + i as u32, base + i as u32 + 1);
            if flip { ix.extend([a, c, b, b, c, e]); } else { ix.extend([a, b, c, b, e, c]); }
        }
    };
    if z0 > 0 { skirt((0..w).collect(), false); }
    if z1 < r.nz - 1 { skirt((0..w).map(|i| (d - 1) * w + i).collect(), true); }
    if x0 > 0 { skirt((0..d).map(|j| j * w).collect(), true); }
    if x1 < r.nx - 1 { skirt((0..d).map(|j| j * w + w - 1).collect(), false); }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv).with_inserted_indices(Indices::U32(ix))
}

/// Versoes menores das texturas do chao, feitas na hora em que chegam: sem elas, a grama de longe chuvisca.
fn mips(mut ev: MessageReader<AssetEvent<Image>>, mut all: ResMut<Assets<Image>>, want: Res<Mips>) {
    for e in ev.read() {
        let AssetEvent::Added { id } = e else { continue };
        if !want.0.contains(id) { continue; }
        // Sem evento de mudanca: o envio para a placa de video acontece ainda neste quadro.
        let Some(i) = all.get_mut_untracked(*id) else { continue };
        chain(i);
    }
}
/// Media de 2 x 2 em luz linear, nivel por nivel, ate 1 pixel.
pub fn chain(i: &mut Image) {
    let srgb = match i.texture_descriptor.format { TextureFormat::Rgba8UnormSrgb => true, TextureFormat::Rgba8Unorm => false, _ => return };
    if i.texture_descriptor.mip_level_count > 1 || i.texture_descriptor.size.depth_or_array_layers > 1 { return; }
    let Some(data) = i.data.as_mut() else { return };
    let (mut w, mut h) = (i.texture_descriptor.size.width as usize, i.texture_descriptor.size.height as usize);
    let lin: Vec<f32> = (0..256).map(|v| { let c = v as f32 / 255.0; if srgb { if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } } else { c } }).collect();
    let back = |x: f32| { let c = if srgb { if x <= 0.0031308 { x * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 } } else { x }; (c * 255.0).round().clamp(0.0, 255.0) as u8 };
    let mut level: Vec<u8> = data.clone();
    let mut count = 1;
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut next = vec![0u8; nw * nh * 4];
        for y in 0..nh {
            for x in 0..nw {
                for c in 0..4 {
                    let px = |xx: usize, yy: usize| level[((yy.min(h - 1)) * w + xx.min(w - 1)) * 4 + c];
                    let s = [px(2 * x, 2 * y), px(2 * x + 1, 2 * y), px(2 * x, 2 * y + 1), px(2 * x + 1, 2 * y + 1)];
                    next[(y * nw + x) * 4 + c] = if c == 3 { ((s.iter().map(|&v| v as u32).sum::<u32>() + 2) / 4) as u8 } else { back(s.iter().map(|&v| lin[v as usize]).sum::<f32>() / 4.0) };
                }
            }
        }
        data.extend_from_slice(&next);
        level = next;
        (w, h) = (nw, nh);
        count += 1;
    }
    i.texture_descriptor.mip_level_count = count;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rampa() -> Relief { Relief::new(129, 65, |x, _| x as f32 / 128.0, false) }

    #[test]
    fn pedacos_e_versoes() {
        let r = rampa();
        let p = pieces(&r, [128.0, 10.0, 64.0], LEVELS);
        assert_eq!(p.len(), 2, "128 x 64 quadrados = 2 pedacos de 64");
        let tris = |m: &Mesh| m.indices().unwrap().len() / 3;
        let full = &p[0].1[0];
        // 64 x 64 quadrados = 8192 triangulos, mais a saia do lado que encosta no vizinho (64 x 2).
        assert_eq!(tris(full), 64 * 64 * 2 + 64 * 2);
        assert_eq!(tris(&p[0].1[3]), 8 * 8 * 2 + 8 * 2, "a versao mais simples tem 8 x 8");
        // O centro do pedaco fica no meio dele, na altura media.
        assert!((p[0].0.x - -32.0).abs() < 1e-3 && (p[0].0.z).abs() < 1e-3, "{:?}", p[0].0);
    }

    #[test]
    fn faixas_dobram_e_se_cruzam() {
        let r = ranges(50.0);
        assert_eq!(r.len(), LEVELS);
        assert_eq!((r[0].end_margin.clone(), r[1].start_margin.clone()), (45.0..50.0, 45.0..50.0));
        assert_eq!(r[2].start_margin, 90.0..100.0);
        assert_eq!(r[3].end_margin.end, FAR);
        assert_eq!(ranges(0.0).len(), 1, "0 = so a versao detalhada");
    }

    #[test]
    fn colisao_segue_a_imagem() {
        // Sobe para +X e para +Z, cada um de um jeito: grade trocada ou espelhada nao passa.
        let r = Relief::new(129, 65, |x, z| x as f32 / 128.0 * 0.7 + z as f32 / 64.0 * 0.3, false);
        let c = solid(&r, [128.0, 10.0, 64.0]);
        let hit = |x: f32, z: f32| c.cast_ray(Vec3::ZERO, Quat::IDENTITY, Vec3::new(x, 50.0, z), Vec3::NEG_Y, 100.0, true).map(|(t, _)| 50.0 - t);
        let s = Surface { relief: r, size: [128.0, 10.0, 64.0] };
        for (x, z) in [(-60.0, 0.0), (0.0, -20.0), (60.0, 30.0), (31.3, 17.0)] {
            let y = hit(x, z).unwrap();
            assert!((y - s.height(x, z)).abs() < 0.05, "colisao {y} e desenho {} em {x}", s.height(x, z));
        }
        assert!((s.height(64.0, 32.0) - 10.0).abs() < 1e-3 && s.height(-64.0, -32.0).abs() < 1e-3);
    }

    #[test]
    fn versoes_menores_da_textura() {
        let mut i = Image::new(Extent3d { width: 4, height: 2, depth_or_array_layers: 1 }, TextureDimension::D2, [[255, 0, 0, 255], [0, 0, 0, 255]].repeat(4).concat(), TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::all());
        chain(&mut i);
        assert_eq!(i.texture_descriptor.mip_level_count, 3, "4 x 2, 2 x 1, 1 x 1");
        assert_eq!(i.data.as_ref().unwrap().len(), (8 + 2 + 1) * 4);
        // Meio vermelho, meio preto: em luz linear a media e 0,5, que em sRGB e 188.
        assert_eq!(i.data.as_ref().unwrap()[32], 188);
    }
}
