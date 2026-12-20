//! Luz assada no jogo (peca 30). O jogo so le: `lightmaps/<cena>/map.lightmap.json` (num projeto antigo,
//! `luz/<cena>/mapa.lightmap.json`) diz, para cada objeto `static`, a imagem
//! e o retangulo dele; o objeto ganha o `Lightmap` do Bevy (segundo UV da malha) e as luzes `baked` deixam de somar a
//! parte difusa nele. A imagem e de quem usa: a regiao que sai solta a luz dela junto. O assador mora em bake.rs.
use crate::*;
use bevy::{asset::RenderAssetUsages, pbr::Lightmap, render::render_resource::{Extent3d, TextureDimension, TextureFormat}};

/// Mapa da luz assada da cena atual (vazio = cena sem luz assada: tudo em tempo real, como antes).
#[derive(Resource, Default)]
pub struct Baked { pub dir: String, pub map: Option<core::lightmap::Map> }

#[derive(Asset, TypePath)]
pub struct MapAsset(pub core::lightmap::Map);

/// Objeto `static` de modelo que espera as malhas do .glb para ganhar a luz.
#[derive(Component)]
struct Wants(Handle<Image>, Rect);

pub fn plugin(app: &mut App) {
    app.init_resource::<Baked>().init_resource::<Uv1>().init_asset::<MapAsset>().init_asset_loader::<MapLoader>().init_asset_loader::<LightmapLoader>()
        .add_systems(Update, (attach, models, lights, ambient.run_if(resource_changed::<GlobalAmbientLight>)).run_if(|b: Res<Baked>| b.map.is_some()));
}

#[derive(Default, TypePath)]
struct MapLoader;
impl AssetLoader for MapLoader {
    type Asset = MapAsset;
    type Settings = ();
    type Error = std::io::Error;
    async fn load(&self, r: &mut dyn Reader, _: &(), _: &mut LoadContext<'_>) -> Result<MapAsset, std::io::Error> {
        let mut b = vec![];
        r.read_to_end(&mut b).await?;
        serde_json::from_slice(&b).map(MapAsset).map_err(std::io::Error::other)
    }
    fn extensions(&self) -> &[&str] { &["lightmap.json"] }
}

/// Imagem assada: "FLUZ", largura, altura e versao (u32 cada), depois os texels em RGB9E5. Fica so na placa de video.
#[derive(Default, TypePath)]
struct LightmapLoader;
impl AssetLoader for LightmapLoader {
    type Asset = Image;
    type Settings = ();
    type Error = std::io::Error;
    async fn load(&self, r: &mut dyn Reader, _: &(), _: &mut LoadContext<'_>) -> Result<Image, std::io::Error> {
        let mut b = vec![];
        r.read_to_end(&mut b).await?;
        decode(b).map_err(std::io::Error::other)
    }
    fn extensions(&self) -> &[&str] { &[core::lightmap::EXT, core::lightmap::OLD_EXT] }
}
pub fn decode(mut b: Vec<u8>) -> Result<Image, String> {
    if b.len() < 16 || &b[..4] != b"FLUZ" { return Err("invalid baked light image".into()); }
    let u = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
    let (w, h) = (u(4), u(8));
    if b.len() != 16 + (w * h * 4) as usize { return Err(format!("baked light image is cut short ({w}x{h})")); }
    b.drain(..16);
    let mut img = Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, b, TextureFormat::Rgb9e5Ufloat, RenderAssetUsages::RENDER_WORLD);
    img.sampler = bevy::image::ImageSampler::linear();
    Ok(img)
}
pub fn encode(w: u32, h: u32, texels: &[[f32; 3]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(16 + texels.len() * 4);
    out.extend_from_slice(b"FLUZ");
    for v in [w, h, 1] { out.extend_from_slice(&v.to_le_bytes()); }
    for t in texels { out.extend_from_slice(&rgb9e5(*t).to_le_bytes()); }
    out
}
/// Cor HDR em 4 bytes: 9 bits por canal e um expoente comum (formato da placa de video).
pub fn rgb9e5([r, g, b]: [f32; 3]) -> u32 {
    const MAX: f32 = 65408.0; // (2^9 - 1) / 2^9 * 2^16
    let c = |v: f32| if v.is_finite() { v.clamp(0.0, MAX) } else { 0.0 };
    let (r, g, b) = (c(r), c(g), c(b));
    let m = r.max(g).max(b);
    let mut e = (m.max(f32::MIN_POSITIVE).log2().floor() as i32).max(-16) + 1 + 15;
    let mut d = 2f32.powi(e - 15 - 9);
    if (m / d + 0.5).floor() as u32 == 512 { d *= 2.0; e += 1; }
    let q = |v: f32| ((v / d + 0.5).floor() as u32).min(511);
    q(r) | (q(g) << 9) | (q(b) << 18) | ((e as u32) << 27)
}

/// Segundo UV das formas que o jogo desenha (o assador usa o mesmo): caixa em 6 quadros (3 x 2), plano e esfera com o
/// UV deles. As outras formas ainda nao tem desdobra e ficam com luz em tempo real.
pub fn uv1(shape: core::Shape, mesh: &bevy::prelude::Mesh) -> Option<Vec<[f32; 2]>> {
    let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) = mesh.attribute(bevy::prelude::Mesh::ATTRIBUTE_UV_0) else { return None };
    match shape {
        core::Shape::Plane | core::Shape::Sphere => Some(uv.clone()),
        core::Shape::Box => {
            const PAD: f32 = 0.04;
            Some(uv.iter().enumerate().map(|(i, t)| {
                let f = (i / 4) as f32;
                let (col, row) = (f % 3.0, (f / 3.0).floor());
                [(col + PAD + t[0] * (1.0 - 2.0 * PAD)) / 3.0, (row + PAD + t[1] * (1.0 - 2.0 * PAD)) / 2.0]
            }).collect())
        }
        _ => None,
    }
}
/// Por que a forma fica de fora do assado (None = entra).
pub fn shape_skip(shape: core::Shape) -> Option<&'static str> {
    (!matches!(shape, core::Shape::Box | core::Shape::Plane | core::Shape::Sphere)).then_some("shape has no second UV (use box, plane, sphere or a model with TEXCOORD_1)")
}

/// Malha com o segundo UV, uma por malha de forma (as formas iguais dividem a mesma).
#[derive(Resource, Default)]
struct Uv1(HashMap<AssetId<bevy::prelude::Mesh>, Handle<bevy::prelude::Mesh>>);

/// Le o mapa da cena que vai nascer: do disco (editor e `forja run`) ou do pacote (ja carregado com os arquivos).
/// `packed` traz o mapa e a pasta dele (a nova `lightmaps/<cena>` ou, num projeto antigo, `luz/<cena>`).
pub fn prepare(world: &mut World, scene: &str, packed: Option<(core::lightmap::Map, String)>) {
    let found = match world.get_resource::<DiskRoot>() {
        Some(root) => core::lightmap::find(&root.0, scene),
        None => packed,
    };
    let (map, dir) = found.map_or((None, String::new()), |(m, d)| (Some(m), d));
    world.insert_resource(Baked { dir, map });
}

fn rect(r: [f32; 4]) -> Rect { Rect::new(r[0], r[1], r[2], r[3]) }

#[allow(clippy::type_complexity)] // sistema do Bevy
fn attach(mut cmds: Commands, q: Query<(Entity, &Obj, Option<&Mesh3d>), Added<Obj>>, baked: Res<Baked>, server: Res<AssetServer>,
    mut meshes: ResMut<Assets<bevy::prelude::Mesh>>, mut cache: ResMut<Uv1>) {
    let Some(map) = &baked.map else { return };
    for (e, o, mesh) in &q {
        // The copies of `scatter` are many places, and the baked image is of one.
        if !o.def.fixed || o.def.components.scatter.is_some() { continue; }
        let Some(entry) = map.objects.get(&o.def.id) else { continue };
        let image: Handle<Image> = server.load(format!("{}/{}", baked.dir, entry.file));
        if let (Some(m), Some(def)) = (mesh, &o.def.components.mesh) {
            let h = match cache.0.get(&m.0.id()) {
                Some(h) => h.clone(),
                None => {
                    let Some(mut with) = meshes.get(&m.0).cloned() else { continue };
                    let Some(uv) = uv1(def.shape, &with) else { continue };
                    with.insert_attribute(bevy::prelude::Mesh::ATTRIBUTE_UV_1, uv);
                    let h = meshes.add(with);
                    cache.0.insert(m.0.id(), h.clone());
                    h
                }
            };
            cmds.entity(e).try_insert((Mesh3d(h), Lightmap { image, uv_rect: rect(entry.rect), bicubic_sampling: false }, bevy::light::NotShadowReceiver, bevy::light::NotShadowCaster));
        } else if o.def.components.model.is_some() {
            cmds.entity(e).try_insert(Wants(image, rect(entry.rect)));
        }
    }
}

/// Malhas do .glb de um objeto `static`: as que tem segundo UV ganham a luz do objeto.
fn models(mut cmds: Commands, q: Query<(Entity, &Mesh3d), Added<Mesh3d>>, up: Query<&ChildOf>, wants: Query<&Wants>, meshes: Res<Assets<bevy::prelude::Mesh>>, slim: Res<thrift::Slim>) {
    for (e, m) in &q {
        let Some(w) = up.iter_ancestors(e).find_map(|a| wants.get(a).ok()) else { continue };
        if slim.uv1(m.0.id(), &meshes) {
            cmds.entity(e).try_insert(Lightmap { image: w.0.clone(), uv_rect: w.1, bicubic_sampling: false });
        }
    }
}

/// Luz `baked`: nos objetos com luz assada so o brilho; a parte difusa ja esta na imagem.
#[allow(clippy::type_complexity)] // sistema do Bevy
fn lights(mut q: Query<(&Obj, Option<&mut DirectionalLight>, Option<&mut PointLight>, Option<&mut SpotLight>), Or<(Added<Obj>, Changed<DirectionalLight>, Changed<PointLight>, Changed<SpotLight>)>>) {
    for (o, d, p, s) in &mut q {
        if !o.def.components.light.as_ref().is_some_and(|l| l.baked) { continue; }
        if let Some(mut d) = d && d.affects_lightmapped_mesh_diffuse { d.affects_lightmapped_mesh_diffuse = false; }
        if let Some(mut p) = p && p.affects_lightmapped_mesh_diffuse { p.affects_lightmapped_mesh_diffuse = false; }
        if let Some(mut s) = s && s.affects_lightmapped_mesh_diffuse { s.affects_lightmapped_mesh_diffuse = false; }
    }
}
/// O ceu (luz ambiente) tambem ja esta na imagem.
fn ambient(mut a: ResMut<GlobalAmbientLight>, mut cams: Query<&mut AmbientLight>) {
    if a.affects_lightmapped_meshes { a.affects_lightmapped_meshes = false; }
    for mut c in &mut cams { if c.affects_lightmapped_meshes { c.affects_lightmapped_meshes = false; } }
}
