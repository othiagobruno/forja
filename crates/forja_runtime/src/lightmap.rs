//! Luz assada no jogo (peca 30). O jogo so le: `lightmaps/<cena>/map.lightmap.json` (num projeto antigo,
//! `luz/<cena>/mapa.lightmap.json`) diz, para cada objeto `static`, a imagem
//! e o retangulo dele; o objeto ganha o `Lightmap` do Bevy (segundo UV da malha) e as luzes `baked` deixam de somar a
//! parte difusa nele. A imagem e de quem usa: a regiao que sai solta a luz dela junto. O assador mora em bake.rs.
//!
//! The light grid (`Map::grid`) is one light volume of Bevy for the whole scene, read in our way (light_grid.wesl). With it,
//! whatever has no baked image gets the light and the shade of its place, and the baked floor gets the shadow of what moves.
use crate::*;
use bevy::{asset::{RenderAssetUsages, uuid_handle}, light::IrradianceVolume, pbr::Lightmap, render::{render_resource::{Extent3d, TextureDimension, TextureFormat}, renderer::RenderDevice}};

/// How the light grid is read. The path is the name that the other shaders import: `forja_runtime::light_grid`.
const SHADER: Handle<Shader> = uuid_handle!("3c87b880-ac6d-463d-a05a-7d429aee536a");

/// Mapa da luz assada da cena atual (vazio = cena sem luz assada: tudo em tempo real, como antes).
#[derive(Resource, Default)]
pub struct Baked { pub dir: String, pub map: Option<core::lightmap::Map> }

/// The map in the files of the game, with the image of its grid.
#[derive(Asset, TypePath)]
pub struct MapAsset(pub core::lightmap::Map, #[dependency] Option<Handle<Image>>);

/// Objeto `static` de modelo que espera as malhas do .glb para ganhar a luz.
#[derive(Component)]
struct Wants(Handle<Image>, Rect);

pub fn plugin(app: &mut App) {
    if let Some(mut s) = app.world_mut().get_resource_mut::<Assets<Shader>>() { let _ = s.insert(SHADER.id(), Shader::from_wesl(include_str!("light_grid.wesl"), "embedded://forja_runtime/light_grid.wesl")); }
    app.init_resource::<Baked>().init_resource::<Uv1>().init_asset::<MapAsset>().init_asset_loader::<MapLoader>().init_asset_loader::<LightmapLoader>()
        .add_systems(Update, (attach, models, lights, ambient.run_if(resource_changed::<GlobalAmbientLight>)).run_if(|b: Res<Baked>| b.map.is_some()));
}

#[derive(Default, TypePath)]
struct MapLoader;
impl AssetLoader for MapLoader {
    type Asset = MapAsset;
    type Settings = ();
    type Error = std::io::Error;
    async fn load(&self, r: &mut dyn Reader, _: &(), ctx: &mut LoadContext<'_>) -> Result<MapAsset, std::io::Error> {
        let mut b = vec![];
        r.read_to_end(&mut b).await?;
        let map: core::lightmap::Map = serde_json::from_slice(&b).map_err(std::io::Error::other)?;
        let dir = ctx.path().path().parent().unwrap_or(std::path::Path::new("")).to_string_lossy().to_string();
        let grid = map.grid.as_ref().map(|g| ctx.load(format!("{dir}/{}", g.file)));
        Ok(MapAsset(map, grid))
    }
    fn extensions(&self) -> &[&str] { &["lightmap.json"] }
}

/// Imagem assada: "FLUZ", largura, altura e versao (u32 cada), depois os texels em RGB9E5. Fica so na placa de video.
/// Version 2 is the light grid: the depth after the version, then 4 bytes per texel (RGBA).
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
    if b.len() < 20 || &b[..4] != b"FLUZ" { return Err("invalid baked light image".into()); }
    let u = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
    let (w, h) = (u(4), u(8));
    let (depth, head, dimension, format) = if u(12) == 2 { (u(16), 20, TextureDimension::D3, TextureFormat::Rgba8Unorm) } else { (1, 16, TextureDimension::D2, TextureFormat::Rgb9e5Ufloat) };
    if b.len() as u64 != head as u64 + w as u64 * h as u64 * depth as u64 * 4 { return Err(format!("baked light image is cut short ({w}x{h})")); }
    b.drain(..head);
    let mut img = Image::new(Extent3d { width: w, height: h, depth_or_array_layers: depth }, dimension, b, format, RenderAssetUsages::RENDER_WORLD);
    img.sampler = bevy::image::ImageSampler::linear();
    Ok(img)
}
pub fn encode_grid([w, h, depth]: [u32; 3], rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(20 + rgba.len());
    out.extend_from_slice(b"FLUZ");
    for v in [w, h, 2, depth] { out.extend_from_slice(&v.to_le_bytes()); }
    out.extend_from_slice(rgba);
    out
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

/// Second UV of the shapes that the game draws (the baker uses the same one): a box in 6 frames, a plane and a sphere once over the
/// whole shape. The other shapes have none yet, and keep their light in real time. `side`: see `core::lightmap::Entry`.
pub fn uv1(shape: core::Shape, mesh: &bevy::prelude::Mesh, side: Option<u32>) -> Option<Vec<[f32; 2]>> {
    let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) = mesh.attribute(bevy::prelude::Mesh::ATTRIBUTE_UV_0) else { return None };
    match shape {
        // The picture of the object may repeat (`mesh.texture_tile`); its light doesn't.
        core::Shape::Plane | core::Shape::Sphere => {
            let most = uv.iter().fold([f32::MIN_POSITIVE; 2], |m, t| [m[0].max(t[0]), m[1].max(t[1])]);
            Some(uv.iter().map(|t| [t[0] / most[0], t[1] / most[1]]).collect())
        }
        core::Shape::Box => Some(frames(&corners(), side)),
        _ => None,
    }
}
/// Where the 24 points of a box are in their sides: as Bevy has them, and not as `shapes.rs` lays the picture, so that a light baked
/// before it keeps its place.
pub(crate) fn corners() -> Vec<[f32; 2]> {
    match bevy::prelude::Mesh::from(Cuboid::default()).remove_attribute(bevy::prelude::Mesh::ATTRIBUTE_UV_0) { Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) => uv, _ => vec![] }
}
/// The 6 faces of a box in 3 x 2 frames of one square. The edge of a face falls on the middle of a point of its own: the video card
/// mixes each place with the points around it, and there it finds no point of another face.
pub(crate) fn frames(uv: &[[f32; 2]], side: Option<u32>) -> Vec<[f32; 2]> {
    let gap = side.map_or([0.04; 2], |n| [1.5 / n as f32, 1.0 / n as f32]);
    uv.iter().enumerate().map(|(i, t)| {
        let (f, n) = ([i / 4 % 3, i / 12], [3.0, 2.0]);
        std::array::from_fn(|k| (f[k] as f32 + gap[k] + t[k] * (1.0 - 2.0 * gap[k])) / n[k])
    }).collect()
}
/// Por que a forma fica de fora do assado (None = entra).
pub fn shape_skip(shape: core::Shape) -> Option<&'static str> {
    (!matches!(shape, core::Shape::Box | core::Shape::Plane | core::Shape::Sphere)).then_some("shape has no second UV (use box, plane, sphere or a model with TEXCOORD_1)")
}

/// Meshes with the second UV: equal shapes share the same one (boxes, when their squares have the same size too).
#[derive(Resource, Default)]
struct Uv1(HashMap<(AssetId<bevy::prelude::Mesh>, Option<u32>), Handle<bevy::prelude::Mesh>>);

/// Le o mapa da cena que vai nascer: do disco (editor e `forja run`) ou do pacote (ja carregado em `files`, na pasta nova
/// `lightmaps/<cena>` ou, num projeto antigo, `luz/<cena>`).
/// True: the light grid is on its way to the video card, and the scene has to come one frame later. Bevy gives a camera its light
/// volume only when the image was there before that frame: with both in the same frame, every material is compiled twice.
pub fn prepare(world: &mut World, scene: &str, files: &[(String, UntypedHandle)]) -> bool {
    if world.query::<&IrradianceVolume>().iter(world).next().is_some() { return false; }
    let found = match world.get_resource::<DiskRoot>() {
        Some(root) => core::lightmap::find(&root.0, scene),
        None => files.iter().find(|(p, _)| p.ends_with(".lightmap.json")).and_then(|(p, h)| {
            let m = world.resource::<Assets<MapAsset>>().get(h.id().typed::<MapAsset>())?;
            Some((m.0.clone(), p.rsplit_once('/').map_or(String::new(), |(d, _)| d.to_string())))
        }),
    };
    let (map, dir) = found.map_or((None, String::new()), |(m, d)| (Some(m), d));
    let grid = map.as_ref().and_then(|m| m.grid.as_ref()).filter(|g| fits(world, g)).map(|g| {
        let (size, voxels) = (Vec3::from(g.size()), world.resource::<AssetServer>().load(format!("{dir}/{}", g.file)));
        (IrradianceVolume { voxels, intensity: g.peak, affects_lightmapped_meshes: false }, Transform { translation: Vec3::from(g.min) + size / 2.0, scale: size, ..default() })
    });
    world.insert_resource(Baked { dir, map });
    let late = grid.is_some();
    if let Some(g) = grid { world.spawn((g, crate::render_layers::all(), Visibility::Visible)); }
    late
}
/// Another scene comes: the grid goes away. Its file is read again when it is the same one, for the light may be new.
pub fn leave(world: &mut World) {
    let old: Vec<Entity> = world.query_filtered::<Entity, With<IrradianceVolume>>().iter(world).collect();
    for e in old { world.despawn(e); }
}
/// The image of the light grid of a scene that comes from the disk. In the game files it comes with the map.
pub fn grid_file(root: &std::path::Path, scene: &str) -> Option<String> {
    let (map, dir) = core::lightmap::find(root, scene)?;
    Some(format!("{dir}/{}", map.grid?.file))
}
/// Without a picture nobody sees the grid, a browser has no light volumes in Bevy, and a simple card limits the sides of an image.
fn fits(world: &World, g: &core::lightmap::Grid) -> bool {
    let most = world.get_resource::<RenderDevice>().map_or(0, |d| d.limits().max_texture_dimension_3d);
    cfg!(not(target_arch = "wasm32")) && g.image().iter().all(|n| *n <= most)
}

fn rect(r: [f32; 4]) -> Rect { Rect::new(r[0], r[1], r[2], r[3]) }

/// The mesh of a shape with its second UV.
fn second(meshes: &mut Assets<bevy::prelude::Mesh>, cache: &mut Uv1, mesh: &Handle<bevy::prelude::Mesh>, shape: core::Shape, side: Option<u32>) -> Option<Handle<bevy::prelude::Mesh>> {
    let key = (mesh.id(), side);
    if let Some(h) = cache.0.get(&key) { return Some(h.clone()); }
    let mut with = meshes.get(mesh)?.clone();
    let uv = uv1(shape, &with, side)?;
    with.insert_attribute(bevy::prelude::Mesh::ATTRIBUTE_UV_1, uv);
    let h = meshes.add(with);
    cache.0.insert(key, h.clone());
    Some(h)
}
/// Another mesh for a shape that is already there: with baked light, it needs its second UV too.
pub(crate) fn again(world: &mut World, e: Entity, shape: core::Shape, mesh: Handle<bevy::prelude::Mesh>) -> Handle<bevy::prelude::Mesh> {
    if world.get::<Lightmap>(e).is_none() { return mesh; }
    let side = world.get::<Obj>(e).and_then(|o| world.get_resource::<Baked>()?.map.as_ref()?.objects.get(&o.def.id)).and_then(|o| o.side);
    world.resource_scope(|w, mut cache: Mut<Uv1>| second(&mut w.resource_mut(), &mut cache, &mesh, shape, side)).unwrap_or(mesh)
}

#[allow(clippy::type_complexity)] // sistema do Bevy
fn attach(mut cmds: Commands, q: Query<(Entity, &Obj, Option<&Mesh3d>), Added<Obj>>, baked: Res<Baked>, server: Res<AssetServer>, grid: Query<(), With<IrradianceVolume>>,
    mut meshes: ResMut<Assets<bevy::prelude::Mesh>>, mut cache: ResMut<Uv1>) {
    let Some(map) = &baked.map else { return };
    for (e, o, mesh) in &q {
        // The copies of `scatter` are many places, and the baked image is of one.
        if !o.def.fixed || o.def.components.scatter.is_some() { continue; }
        let Some(entry) = map.objects.get(&o.def.id) else { continue };
        let image: Handle<Image> = server.load(format!("{}/{}", baked.dir, entry.file));
        if let (Some(m), Some(def)) = (mesh, &o.def.components.mesh) {
            let Some(h) = second(&mut meshes, &mut cache, &m.0, def.shape, entry.side) else { continue };
            let mut e = cmds.entity(e);
            e.try_insert((Mesh3d(h), Lightmap { image, uv_rect: rect(entry.rect), bicubic_sampling: false }, bevy::light::NotShadowCaster));
            // Without the grid, a shadow here would only take the shine of the light: the image has the rest.
            if grid.is_empty() { e.try_insert(bevy::light::NotShadowReceiver); }
        } else if o.def.components.model.is_some() {
            cmds.entity(e).try_insert(Wants(image, rect(entry.rect)));
        }
    }
}

/// Malhas do .glb de um objeto `static`: as que tem segundo UV ganham a luz do objeto.
/// With the grid, what is baked takes real shadows, and the one of the model itself is already in the images.
fn models(mut cmds: Commands, q: Query<(Entity, &Mesh3d), Added<Mesh3d>>, up: Query<&ChildOf>, wants: Query<&Wants>, meshes: Res<Assets<bevy::prelude::Mesh>>, slim: Res<thrift::Slim>, grid: Query<(), With<IrradianceVolume>>) {
    for (e, m) in &q {
        let Some(w) = up.iter_ancestors(e).find_map(|a| wants.get(a).ok()) else { continue };
        if slim.uv1(m.0.id(), &meshes) {
            let mut e = cmds.entity(e);
            e.try_insert(Lightmap { image: w.0.clone(), uv_rect: w.1, bicubic_sampling: false });
            if !grid.is_empty() { e.try_insert(bevy::light::NotShadowCaster); }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// On the edge of a face the video card reads only points of that face: there it stands right on the middle of one.
    #[test]
    fn each_face_of_a_box_ends_in_the_middle_of_its_own_points() {
        let corners: Vec<[f32; 2]> = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].repeat(6);
        for side in [6, 18, 1020] {
            for (i, uv) in frames(&corners, Some(side)).into_iter().enumerate() {
                let at = uv.map(|v| v * side as f32 - 0.5);
                assert!(at.iter().all(|v| (v - v.round()).abs() < 1e-3), "corner {i} of a square of {side} points is at {at:?}");
                let frame = [at[0].round() as u32 / (side / 3), at[1].round() as u32 / (side / 2)];
                assert_eq!(frame, [i as u32 / 4 % 3, i as u32 / 12], "corner {i} of a square of {side} points");
            }
        }
        // A light baked before keeps the place it had.
        let old = frames(&corners, None);
        assert!((old[0][0] - 0.04 / 3.0).abs() < 1e-6 && (old[0][1] - 0.02).abs() < 1e-6, "{:?}", old[0]);
    }

    /// `shapes.rs` lays the picture of a shape in its own way, and a light baked before that still falls on the same places: those of
    /// Bevy's points. (A ball turned, and `core::lightmap::hash` asks for a new light.)
    #[test]
    fn a_light_baked_before_the_pictures_stood_keeps_its_place() {
        let uv = |m: bevy::prelude::Mesh| match m.attribute(bevy::prelude::Mesh::ATTRIBUTE_UV_0) { Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) => uv.clone(), _ => panic!("no UV") };
        let size = [4.0, 3.0, 2.0];
        let before = (uv(Cuboid::new(4.0, 3.0, 2.0).into()), uv(Plane3d::default().mesh().size(4.0, 2.0).subdivisions(2).into()));
        for tile in [0.0, 0.7, 5.0] {
            let now = |shape, side| uv1(shape, &crate::shapes::build(shape, size, 3, tile), side).unwrap();
            for side in [None, Some(60)] { assert_eq!(now(core::Shape::Box, side), frames(&before.0, side), "a box, {tile} m for each repeat"); }
            for (i, (a, b)) in now(core::Shape::Plane, None).iter().zip(&before.1).enumerate() {
                assert!((a[0] - b[0]).abs() < 1e-5 && (a[1] - b[1]).abs() < 1e-5, "point {i} of a plane, {tile} m for each repeat: {a:?}, and before {b:?}");
            }
        }
    }
}
