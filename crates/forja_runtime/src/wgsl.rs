//! Shader do projeto (componente `shader`, peca 5): o `.wgsl` da pasta do projeto vira o material do objeto
//! (a malha ou todas as partes do modelo). Cada arquivo e montado uma vez num shader de verdade
//! (`core::shader::compose`), guardado num lugar fixo (`slot`); todos os objetos com o mesmo arquivo dividem o
//! shader e cada um tem os seus valores num uniform de 16 vec4 e ate 4 imagens (parametros `texture`, que repetem nas
//! bordas e ficam uma so na memoria). Mudar um valor pelo script so escreve o uniform (ou troca a imagem).
//!
//! Objects with the same file and the same values share one material (`Shared`), and the graphics card draws the ones of the
//! same shape in one go: 200 equal plants are 1 draw, not 200. A value of its own (`set_shader_param`, fade) takes the object
//! out with a copy (`own`).
//!
//! A file with `displace` also moves the points of the mesh (wind, waves): its vertex step is a second shader (`mover`), used
//! by the color, the depth and the shadow alike. A file without it keeps Bevy's own step and costs the same as before.
//! A cutout (`@cutout` or the component's `blend`) has holes where the file's alpha is below 0.5: a third shader (`cutter`)
//! opens the same ones in the depth and in the shadow.
//!
//! Arquivo com erro: linha e mensagem no Console, e o objeto fica xadrez rosa e preto ate o arquivo ser salvo
//! certo. Salvar o arquivo com o jogo rodando troca o shader na hora (aviso do hub, `reload`).
//! Parado, nao gasta nada: so trabalha quando o componente muda, o modelo termina de carregar ou o arquivo e salvo.
use crate::{image_bits::ReadAs, thrift::Pictures as _, *};
use bevy::{
    asset::uuid::Uuid,
    camera::{primitives::Aabb, visibility::VisibilitySystems},
    math::Vec3A,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin, MeshPipelineKey},
    render::render_resource::{AsBindGroup, FragmentState, RenderPipelineDescriptor, SpecializedMeshPipelineError},
    shader::Shader,
};
use forja_core::shader::{self as sh, Header};

/// Material de um objeto com shader do projeto.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(Key)]
pub struct ProjectMaterial {
    #[uniform(0)]
    values: [Vec4; sh::VALUES],
    // Parametros `texture`, na ordem do arquivo. Sem imagem = branca.
    #[texture(1)]
    #[sampler(2)]
    t0: Option<Handle<Image>>,
    #[texture(3)]
    #[sampler(4)]
    t1: Option<Handle<Image>>,
    #[texture(5)]
    #[sampler(6)]
    t2: Option<Handle<Image>>,
    #[texture(7)]
    #[sampler(8)]
    t3: Option<Handle<Image>>,
    slot: u32,
    blend: bool,
    /// Adds color x alpha to what is behind (`@additive` or the component's `blend: additive`).
    additive: bool,
    double_sided: bool,
    /// `@blend` in the file: what `set_fade(.., 1.0)` goes back to.
    #[allow(dead_code)] // read by set_fade, which the camera see-through (U9) calls
    file_blend: bool,
    /// The file has `displace`: the points of the mesh move.
    moves: bool,
    /// Holes where the file's alpha is below 0.5.
    cutout: bool,
}
/// Qual shader montado o pipeline usa e se desenha os dois lados.
#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
pub struct Key { slot: u32, double_sided: bool, additive: bool, moves: bool, cutout: bool }
impl From<&ProjectMaterial> for Key { fn from(m: &ProjectMaterial) -> Key { Key { slot: m.slot, double_sided: m.double_sided, additive: m.additive, moves: m.moves, cutout: m.cutout } } }

impl ProjectMaterial {
    /// None = something behind it shows, or its points move. true = it is drawn from both sides.
    pub(crate) fn solid(&self) -> Option<bool> { (!self.blend && !self.additive && !self.moves && !self.cutout).then_some(self.double_sided) }
}

impl crate::thrift::Pictures for ProjectMaterial {
    fn pictures(&self) -> impl Iterator<Item = &Handle<Image>> { [&self.t0, &self.t1, &self.t2, &self.t3].into_iter().flatten() }
}

impl Material for ProjectMaterial {
    fn alpha_mode(&self) -> AlphaMode {
        if self.additive { return AlphaMode::Add; }
        if self.blend { return AlphaMode::Blend; }
        // Bevy draws the depth and the shadow of an opaque object without its values, which `displace` and the holes need.
        // Mask gives them, object by object: the others keep the cheaper path. Its number is not read: the file cuts.
        if self.moves || self.cutout { AlphaMode::Mask(0.0) } else { AlphaMode::Opaque }
    }
    fn specialize(_: &MaterialPipeline, d: &mut RenderPipelineDescriptor, layout: &MeshVertexBufferLayoutRef, key: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data.double_sided { d.primitive.cull_mode = None; }
        let depth = d.label.as_deref() == Some("prepass_pipeline");
        if key.bind_group_data.moves {
            d.vertex.shader = mover(key.bind_group_data.slot);
            if depth { with_normal(d, layout)?; }
            with_copies(d, layout)?;
        }
        // Sombra e profundidade ficam com o shader do motor (ou so com o passo que move os pontos e o que abre os furos): a
        // cor vem do arquivo.
        if depth {
            // Mixing with the distance (`lod`, `scatter`) leaves the same pixels out of the depth, or they would be holes.
            let mix = key.mesh_key.contains(MeshPipelineKey::VISIBILITY_RANGE_DITHER);
            let step = if key.bind_group_data.cutout { Some(cutter(key.bind_group_data.slot)) } else if mix { Some(MIXER) } else { None };
            if let Some(shader) = step { d.fragment = Some(FragmentState { shader, shader_defs: d.vertex.shader_defs.clone(), ..default() }); }
            return Ok(());
        }
        if let Some(f) = d.fragment.as_mut() {
            f.shader = handle(key.bind_group_data.slot);
            // Bevy blends Add as premultiplied: the file's color goes out as (rgb x alpha, 0).
            if key.bind_group_data.additive { f.shader_defs.push("FORJA_ADDITIVE".into()); }
            if key.bind_group_data.cutout {
                f.shader_defs.push("FORJA_CUTOUT".into());
                // Smooth edges need the MSAA samples, and WebGL2 does not let a shader pick them.
                if d.multisample.count > 1 && !cfg!(target_arch = "wasm32") { f.shader_defs.push("FORJA_SMOOTH".into()); }
            }
        }
        Ok(())
    }
}

/// The depth and shadow passes do not read the mesh's normal, and `displace` can use it: it goes in as one more input.
fn with_normal(d: &mut RenderPipelineDescriptor, layout: &MeshVertexBufferLayoutRef) -> Result<(), SpecializedMeshPipelineError> {
    use bevy::mesh::MeshAttributeCompressionFlags as Packed;
    const PLACE: u32 = 3;
    let Some(b) = d.vertex.buffers.first_mut() else { return Ok(()) };
    if b.attributes.iter().any(|a| a.shader_location == PLACE) || !layout.0.contains(Mesh::ATTRIBUTE_NORMAL) { return Ok(()); }
    b.attributes.extend(layout.0.get_layout(&[Mesh::ATTRIBUTE_NORMAL.at_shader_location(PLACE)])?.attributes);
    d.vertex.shader_defs.push("FORJA_NORMAL".into());
    if layout.0.get_attribute_compression().contains(Packed::COMPRESS_NORMAL) { d.vertex.shader_defs.push("FORJA_NORMAL_PACKED".into()); }
    Ok(())
}

/// A mesh that holds many copies (`scatter`) says where each one is: two more inputs for the step that moves the points.
fn with_copies(d: &mut RenderPipelineDescriptor, layout: &MeshVertexBufferLayoutRef) -> Result<(), SpecializedMeshPipelineError> {
    use crate::scatter::{PLACE, TURN};
    let Some(b) = d.vertex.buffers.first_mut() else { return Ok(()) };
    if !layout.0.contains(PLACE) || !layout.0.contains(TURN) { return Ok(()); }
    b.attributes.extend(layout.0.get_layout(&[PLACE.at_shader_location(sh::PLACE_AT), TURN.at_shader_location(sh::TURN_AT)])?.attributes);
    d.vertex.shader_defs.push("FORJA_COPY".into());
    Ok(())
}

/// Lugar fixo do shader montado de um arquivo: trocar o conteudo recompila quem usa, sem mexer nos materiais.
fn handle(slot: u32) -> Handle<Shader> { Handle::Uuid(Uuid::from_u128(0x466f_726a_6153_6864_0000_0000_0000_0000 | slot as u128), Default::default()) }

/// Place of the step that moves the points (`displace`), next to the file's color shader.
fn mover(slot: u32) -> Handle<Shader> { Handle::Uuid(Uuid::from_u128(0x466f_726a_6153_6864_0000_0001_0000_0000 | slot as u128), Default::default()) }

/// Place of the step that opens the holes in the depth and in the shadow, next to the file's color shader.
fn cutter(slot: u32) -> Handle<Shader> { Handle::Uuid(Uuid::from_u128(0x466f_726a_6153_6864_0000_0002_0000_0000 | slot as u128), Default::default()) }

/// The depth of an object that mixes with the distance, for the files without holes.
const MIXER: Handle<Shader> = Handle::Uuid(Uuid::from_u128(0x466f_726a_6153_6864_0000_0003_0000_0000), std::marker::PhantomData);
const MIX: &str = "\
import bevy_pbr::prepass::io::VertexOutput;
import bevy_pbr::render::pbr_functions::visibility_range_dither;
@fragment
fn fragment(in: VertexOutput) { @if(VISIBILITY_RANGE_DITHER) { visibility_range_dither(in.position, in.visibility_range_dither); } }
";

/// Desenho de aviso: xadrez rosa e preto no mundo, sem parametros.
const WARNING: &str = "fn surface(s: Surface, p: Params) -> vec4<f32> {\n    let c = floor(s.position * 4.0 + 0.001);\n    let k = abs(c.x + c.y + c.z) % 2.0;\n    return vec4(mix(vec3(1.0, 0.0, 1.0), vec3(0.05), k), 1.0);\n}\n";

/// Texto do .wgsl lido pelo carregador do Bevy (jogo empacotado, sem pasta no disco).
#[derive(Asset, TypePath)]
pub struct WgslText(pub String);

struct File { slot: u32, header: Option<Header> }
/// Arquivos montados; o lugar 0 e o do xadrez de aviso (objeto com imagem que nao existe), montado na primeira vez.
#[derive(Resource, Default)]
struct Files { by_path: HashMap<String, File>, next: u32, warning: bool }
/// Objetos esperando o arquivo carregar (shader trocado com o jogo rodando, no jogo empacotado).
#[derive(Resource, Default)]
struct Waiting(Vec<Entity>);

/// Shader atual do objeto. Mudar este componente remonta o material no proximo quadro.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Active(pub core::CustomShader);
/// The object's material: the one of every object that draws the same, or (`own`) a copy with values only of this one.
#[derive(Component)]
struct Mat { of: Handle<ProjectMaterial>, own: bool }
/// Materials in use, by what they draw. It does not keep them alive.
#[derive(Resource, Default)]
struct Shared(HashMap<Same, AssetId<ProjectMaterial>>);
/// What makes two materials the same. The quality and the wind stay out: they change in all of them together.
#[derive(PartialEq, Eq, Hash)]
struct Same { key: Key, blend: bool, values: [[u32; 4]; sh::VALUES], images: [Option<AssetId<Image>>; sh::MAX_TEXTURES] }
impl Same {
    fn of(m: &ProjectMaterial) -> Same {
        let mut v = m.values;
        (v[sh::EXTRA].x, v[sh::WIND]) = (0.0, Vec4::ZERO);
        Same { key: m.into(), blend: m.blend, values: v.map(|v| v.to_array().map(f32::to_bits)), images: [&m.t0, &m.t1, &m.t2, &m.t3].map(|t| t.as_ref().map(Handle::id)) }
    }
}
/// Material de antes, na malha que trocou de material: volta quando o shader sai.
#[derive(Component)]
struct Saved(Handle<StandardMaterial>);
/// Formato das imagens pedidas por shaders: le como cor (sRGB) ou nao. Anotado quando a imagem chega, porque logo
/// depois ela sai da memoria comum e fica so na placa (thrift).
#[derive(Resource, Default)]
struct Formats { srgb: HashMap<AssetId<Image>, bool>, asked: std::collections::HashSet<AssetId<Image>>, again: std::collections::HashSet<AssetId<Image>> }
fn formats(mut ev: MessageReader<AssetEvent<Image>>, all: Option<Res<Assets<Image>>>, mut f: ResMut<Formats>, mats: Option<Res<Assets<ProjectMaterial>>>, mut users: Query<(&Mat, &mut Active)>) {
    let Some(all) = all else { return };
    let mut other = std::collections::HashSet::new();
    for e in ev.read() {
        let (AssetEvent::Added { id } | AssetEvent::Modified { id }) = e else { continue };
        if !f.asked.contains(id) { continue; }
        let Some(srgb) = all.get(*id).map(|i| i.texture_descriptor.format.is_srgb()) else { continue };
        if f.srgb.insert(*id, srgb).is_some_and(|was| was != srgb) { other.insert(*id); }
    }
    // The file changed from color to numbers, or back: who draws with it is put together again.
    let Some(mats) = mats.filter(|_| !other.is_empty()) else { return };
    for (m, mut a) in &mut users { if mats.get(&m.of).is_some_and(|m| m.pictures().any(|h| other.contains(&h.id()))) { a.set_changed(); } }
}
/// Ja se sabe como a imagem le? Se ela ja chegou antes de alguem perguntar e saiu da memoria, pede de novo uma vez.
/// Also once more when it came as numbers for another object and this one shows it as a color (image_bits.rs).
fn known(world: &mut World, h: &Handle<Image>, path: &str, linear: bool) -> bool {
    let id = h.id();
    let srgb = world.resource::<Formats>().srgb.get(&id).copied()
        .or_else(|| world.get_resource::<Assets<Image>>().and_then(|a| a.get(id)).map(|i| i.texture_descriptor.format.is_srgb()));
    let bright = srgb == Some(false) && !linear && world.get_resource::<ReadAs>().is_some_and(|r| r.both(path));
    let mut f = world.resource_mut::<Formats>();
    if let Some(x) = srgb { f.srgb.insert(id, x); }
    if srgb.is_some() && !bright { return true; }
    f.asked.insert(id);
    let first = f.again.insert(id);
    if first && let Some(server) = world.get_resource::<AssetServer>() && server.is_loaded(id) { server.reload(path.to_string()); }
    bright && !first
}

/// Imagens seguradas enquanto carregam (sem ninguem segurando, a Bevy solta e o pedido recomeca a cada quadro).
#[derive(Component)]
struct Holding(#[allow(dead_code)] Vec<Handle<Image>>);
/// O shader pediu sem sombra (`@no_shadow`): a Forja pos o NotShadowCaster e tira quando o shader sai.
#[derive(Component)]
pub(crate) struct NoShadow;

pub fn plugin(app: &mut App) {
    // Sem placa de video (testes sem janela) nao ha onde desenhar: o componente fica so como dado.
    if let Some(mut s) = app.world_mut().get_resource_mut::<Assets<Shader>>() {
        let _ = s.insert(MIXER.id(), Shader::from_wesl(MIX, "forja/mix.wesl"));
        app.add_plugins(MaterialPlugin::<ProjectMaterial>::default())
            .add_systems(PostUpdate, crate::thrift::changed::<ProjectMaterial>.after(bevy::asset::AssetEventSystems));
    }
    app.init_resource::<Files>().init_resource::<Waiting>().init_resource::<Formats>().init_resource::<Shared>()
        .add_systems(PostUpdate, formats.after(bevy::asset::AssetEventSystems).after(crate::mips::made))
        .init_asset::<WgslText>()
        .register_asset_loader(Loader)
        .add_systems(Update, (refresh, requality.run_if(resource_exists_and_changed::<crate::visual::QualityLevel>), blow.run_if(resource_exists_and_changed::<crate::particles::Wind>)))
        .add_systems(PostUpdate, grow.run_if(any_with_component::<Reach>).after(VisibilitySystems::CalculateBounds).before(VisibilitySystems::CheckVisibility));
}

#[derive(TypePath)]
struct Loader;
impl bevy::asset::AssetLoader for Loader {
    type Asset = WgslText;
    type Settings = ();
    type Error = std::io::Error;
    async fn load(&self, r: &mut dyn bevy::asset::io::Reader, _: &(), _: &mut bevy::asset::LoadContext<'_>) -> Result<WgslText, std::io::Error> {
        let mut b = vec![];
        r.read_to_end(&mut b).await?;
        String::from_utf8(b).map(WgslText).map_err(std::io::Error::other)
    }
    fn extensions(&self) -> &[&str] { &[sh::EXT] }
}

pub fn attach(world: &mut World, e: Entity, s: &core::CustomShader) {
    if world.get::<Active>(e).is_some_and(|a| a.0 == *s) { world.get_mut::<Active>(e).unwrap().set_changed(); return; }
    world.entity_mut(e).insert(Active(s.clone()));
}
/// Tira o shader: cada malha volta ao material de antes, e os materiais por parte valem de novo.
pub fn detach(world: &mut World, e: Entity) {
    if world.entity_mut(e).take::<Active>().is_none() { return; }
    world.entity_mut(e).remove::<Mat>();
    for x in std::iter::once(e).chain(parts(world, e)) {
        shadow(world, x, false);
        reach(world, x, 0.0);
        let Some(s) = world.entity_mut(x).take::<Saved>() else { continue };
        world.entity_mut(x).remove::<MeshMaterial3d<ProjectMaterial>>().insert(MeshMaterial3d(s.0));
    }
    crate::material::touch(world, e);
}

/// Texto do arquivo: do disco (editor) ou do carregador (jogo empacotado).
fn source(world: &World, path: &str) -> Result<String, String> {
    if let Some(root) = world.get_resource::<DiskRoot>() {
        let p = core::ops::inside(&root.0, path)?;
        return std::fs::read_to_string(&p).map_err(|_| format!("file '{path}' doesn't exist"));
    }
    // O fluxo de abrir a cena carregou e segura o arquivo (Current.files).
    let id = world.get_resource::<Current>().and_then(|c| c.files.iter().find(|(p, _)| p == path).map(|(_, h)| h.id()));
    let state = id.map(|i| world.resource::<AssetServer>().load_state(i));
    id.and_then(|i| world.resource::<Assets<WgslText>>().get(i.typed::<WgslText>())).map(|t| t.0.clone())
        .ok_or_else(|| format!("file '{path}' didn't load{}", state.map(|s| format!(" ({s:?})")).unwrap_or_default()))
}

/// Monta o arquivo no lugar dele. Com erro, o lugar recebe o desenho de aviso e o Console mostra a linha.
fn build(world: &mut World, path: &str, slot: u32) -> Option<Header> {
    let got = source(world, path).and_then(|src| sh::check(&src).map(|h| (src, h)).map_err(|e| e.show(path)));
    let (src, h) = match got {
        Ok(x) => (x.0, Some(x.1)),
        Err(e) => { say(world, format!("shader {e}")); (WARNING.to_string(), None) }
    };
    let full = sh::compose(&src, h.as_ref().unwrap_or(&Header::default()), sh::Target::Gpu).0;
    if let Some(mut shaders) = world.get_resource_mut::<Assets<Shader>>() {
        let _ = shaders.insert(handle(slot).id(), Shader::from_wesl(full, format!("forja/projeto/shader_{slot}.wesl")));
        if let Some(h) = &h {
            if h.moves { let _ = shaders.insert(mover(slot).id(), Shader::from_wesl(sh::compose(&src, h, sh::Target::Vertex).0, format!("forja/projeto/shader_{slot}_move.wesl"))); }
            // Any file can be cut by the component; the text is only compiled when an object uses it.
            let _ = shaders.insert(cutter(slot).id(), Shader::from_wesl(sh::compose(&src, h, sh::Target::Depth).0, format!("forja/projeto/shader_{slot}_cut.wesl")));
        }
    }
    h
}

/// Erro no Console do jogo (sem scripts, como nos testes de mundo pequeno, so no log).
pub(crate) fn say(world: &World, m: String) { if world.contains_resource::<script::Scripts>() { script::error(world, m) } else { bevy::log::error!("{m}") } }

/// Lugar e cabecalho do arquivo, montando na primeira vez.
fn file(world: &mut World, path: &str) -> (u32, Option<Header>) {
    if let Some(f) = world.resource::<Files>().by_path.get(path) { return (f.slot, f.header.clone()); }
    let slot = { let mut f = world.resource_mut::<Files>(); f.next += 1; f.next };
    let header = build(world, path, slot);
    world.resource_mut::<Files>().by_path.insert(path.to_string(), File { slot, header: header.clone() });
    (slot, header)
}

/// Arquivo salvo (editor, IA ou disco): monta de novo e remonta quem usa. Devolve quantos objetos usam.
pub fn reload(world: &mut World, path: &str) -> usize {
    let Some(slot) = world.resource::<Files>().by_path.get(path).map(|f| f.slot) else { return 0 };
    let header = build(world, path, slot);
    world.resource_mut::<Files>().by_path.get_mut(path).unwrap().header = header;
    let who: Vec<Entity> = world.query::<(Entity, &Active)>().iter(world).filter(|(_, a)| a.0.path == path).map(|(e, _)| e).collect();
    for e in &who { world.get_mut::<Active>(*e).unwrap().set_changed(); }
    who.len()
}

fn refresh(world: &mut World) {
    let mut todo: Vec<Entity> = world.query_filtered::<Entity, Changed<Active>>().iter(world).collect();
    if let Some(mut w) = world.get_resource_mut::<Waiting>() { todo.append(&mut w.0); }
    for e in todo { apply(world, e); }
}

/// O texto ja pode ser lido? Sem pasta no disco, arquivo que a cena nao pediu ao abrir (trocado depois) comeca a
/// carregar aqui e fica segurado junto com os da cena.
fn ready(world: &mut World, path: &str) -> bool {
    if world.contains_resource::<DiskRoot>() || world.resource::<Files>().by_path.contains_key(path) { return true; }
    let Some(server) = world.get_resource::<AssetServer>().cloned() else { return true };
    let known = world.get_resource::<Current>().and_then(|c| c.files.iter().find(|(p, _)| p == path).map(|(_, h)| h.id()));
    let id = known.unwrap_or_else(|| {
        let h = server.load::<WgslText>(path.to_string()).untyped();
        let id = h.id();
        if let Some(mut c) = world.get_resource_mut::<Current>() { c.files.push((path.to_string(), h)); }
        id
    });
    let st = server.load_state(id);
    st.is_loaded() || st.is_failed()
}

/// Partes com malha do modelo deste objeto (sem entrar em outros objetos da cena).
fn parts(world: &World, e: Entity) -> Vec<Entity> {
    let mut out = vec![];
    let mut todo: Vec<Entity> = world.get::<Children>(e).map(|c| c.iter().collect()).unwrap_or_default();
    while let Some(x) = todo.pop() {
        if world.get::<Obj>(x).is_some() || world.get::<crate::scatter::Copies>(x).is_some() { continue; }
        if let Some(c) = world.get::<Children>(x) { todo.extend(c.iter()); }
        if world.get::<Mesh3d>(x).is_some() { out.push(x); }
    }
    out
}

/// Valores do uniform; parametro errado vira aviso e fica o padrao do arquivo.
fn values(world: &mut World, id: &str, h: Option<&Header>, s: &core::CustomShader) -> [Vec4; sh::VALUES] {
    let mut out = [Vec4::ZERO; sh::VALUES];
    out[sh::EXTRA].x = quality(world);
    out[sh::WIND] = wind(world);
    let Some(h) = h else { return out };
    let v = sh::values(h, &s.params).unwrap_or_else(|e| {
        say(world, format!("{id}: shader {}: {e}", s.path));
        sh::values(h, &Default::default()).unwrap_or([[0.0; 4]; sh::MAX_PARAMS])
    });
    for (i, x) in v.into_iter().enumerate() { out[i] = Vec4::from_array(x); }
    out
}
/// Imagem de um parametro `texture`: repete nas bordas (thrift::Need::Repeat) e e a mesma das outras que usam o arquivo.
fn image(world: &mut World, path: Option<&str>, cutout: bool) -> Option<Handle<Image>> {
    use crate::thrift::Need::*;
    let path = path?;
    let server = world.get_resource::<AssetServer>()?.clone();
    // Mipmaps like any 3D texture; a table read at an exact spot uses tex_<name>_level(uv, 0.0) and is not blurred.
    crate::thrift::need(world, path, if cutout { &[Repeat, Mips, Cut] } else { &[Repeat, Mips] });
    let h = server.load::<Image>(path.to_string());
    if let Some(mut f) = world.get_resource_mut::<Formats>() { f.asked.insert(h.id()); }
    Some(h)
}
/// Lugar do xadrez de aviso, montado na primeira vez que alguem precisa.
fn warning(world: &mut World) -> u32 {
    if !world.resource::<Files>().warning {
        world.resource_mut::<Files>().warning = true;
        let full = sh::compose(WARNING, &Header::default(), sh::Target::Gpu).0;
        if let Some(mut shaders) = world.get_resource_mut::<Assets<Shader>>() { let _ = shaders.insert(handle(0).id(), Shader::from_wesl(full, "forja/projeto/aviso.wesl")); }
    }
    0
}
/// Como ficaram as imagens do objeto.
#[derive(PartialEq)]
enum Images { Ready, Loading, Missing }
/// Imagens dos parametros `texture`. Imagem que nao existe (no disco, ou que falhou ao carregar no jogo empacotado):
/// aviso no Console com o parametro e `Missing` (o objeto fica xadrez ate o caminho ser corrigido).
fn images(world: &mut World, id: &str, h: Option<&Header>, s: &core::CustomShader, cutout: bool) -> ([Option<Handle<Image>>; sh::MAX_TEXTURES], Images) {
    let mut out: [Option<Handle<Image>>; sh::MAX_TEXTURES] = Default::default();
    let Some(h) = h else { return (out, Images::Ready) };
    let list = sh::textures(h, &s.params).unwrap_or_else(|_| sh::textures(h, &Default::default()).unwrap_or_default());
    let params: Vec<(String, bool)> = h.textures().map(|p| (p.name.clone(), p.linear)).collect();
    // All of them before the first one is asked for: the same file may be in two.
    if let Some(r) = world.get_resource::<ReadAs>() { for (p, (_, linear)) in list.iter().zip(&params) { if let Some(f) = p { r.say(f, *linear); } } }
    let mut state = Images::Ready;
    let disk = world.contains_resource::<DiskRoot>();
    for (i, p) in list.into_iter().enumerate().take(sh::MAX_TEXTURES) {
        let Some(f) = p else { continue };
        // Sem pasta no disco: a que ja falhou fica falha (pedir de novo faria a Bevy tentar de novo, todo quadro).
        let failed = |w: &World| w.get_resource::<AssetServer>().and_then(|a| a.get_handle::<Image>(f.clone()).map(|h| a.load_state(h.id()).is_failed())).unwrap_or(false);
        let missing = if let Some(root) = world.get_resource::<DiskRoot>() { !core::ops::inside(&root.0, &f).is_ok_and(|x| x.is_file()) } else { failed(world) };
        let img = if missing { None } else { image(world, Some(&f), cutout) };
        // Espera carregar: o jeito de ler (cor ou dado) depende do formato da imagem. Jogo empacotado: so da para
        // saber se existe depois de tentar carregar.
        let load = img.as_ref().and_then(|h| world.get_resource::<AssetServer>().map(|a| a.load_state(h.id())));
        if missing || (!disk && load.as_ref().is_some_and(|l| l.is_failed())) {
            say(world, format!("{id}: shader {}: parameter '{}': image '{f}' doesn't exist", s.path, params[i].0));
            state = Images::Missing;
            continue;
        }
        let waiting = load.as_ref().is_some_and(|l| !l.is_loaded() && !l.is_failed());
        // Carregada, mas o formato ainda nao foi anotado (sem placa de video, nos testes, nao importa).
        let unknown = !waiting && load.is_some_and(|l| l.is_loaded()) && world.contains_resource::<Assets<Image>>() && img.as_ref().is_some_and(|h| !known(world, h, &f, params[i].1));
        if (waiting || unknown) && state == Images::Ready { state = Images::Loading; }
        out[i] = img;
    }
    (out, state)
}

/// Bits das imagens que a placa le como cor (sRGB): so nelas a `texture linear` desfaz a conversao.
fn srgb_bits(world: &World, t: [&Option<Handle<Image>>; sh::MAX_TEXTURES]) -> u32 {
    let f = world.resource::<Formats>();
    t.iter().enumerate().filter(|(_, h)| h.as_ref().is_some_and(|h| f.srgb.get(&h.id()).copied().unwrap_or(false))).fold(0, |m, (i, _)| m | 1 << i)
}

/// `s.quality` do shader: 0 baixa, 1 media, 2 alta (o arquivo pode pular o que e caro no celular).
fn quality(world: &World) -> f32 { crate::visual::device_quality(world) as u8 as f32 }
/// Qualidade trocada (set_quality, editor): so escreve o numero nos materiais, sem remontar.
fn requality(world: &mut World) {
    let q = quality(world);
    let Some(mut mats) = world.get_resource_mut::<Assets<ProjectMaterial>>() else { return };
    // So pega para escrever quem mudou: pegar para escrever ja manda o material de novo para a placa.
    let old: Vec<_> = mats.iter().filter(|(_, m)| m.values[sh::EXTRA].x != q).map(|(id, _)| id).collect();
    for id in old { if let Some(mut m) = mats.get_mut(id) { m.values[sh::EXTRA].x = q; } }
}

/// The scene's wind (`settings.wind`, `set_wind`), for the files that move the points.
fn wind(world: &World) -> Vec4 { world.get_resource::<crate::particles::Wind>().map_or(Vec4::ZERO, |w| w.0.extend(0.0)) }
/// Wind changed: only who moves with it is written again.
fn blow(world: &mut World) {
    let w = wind(world);
    let Some(mut mats) = world.get_resource_mut::<Assets<ProjectMaterial>>() else { return };
    let old: Vec<_> = mats.iter().filter(|(_, m)| m.moves && m.values[sh::WIND] != w).map(|(id, _)| id).collect();
    for id in old { if let Some(mut m) = mats.get_mut(id) { m.values[sh::WIND] = w; } }
}

/// How far the file's `displace` can take the points: the box that tells if the object is on the screen grows by it.
/// `of` = the box Bevy made and the one that grew from it.
#[derive(Component)]
pub(crate) struct Reach { pub(crate) meters: f32, pub(crate) of: Option<(Aabb, Aabb)> }
#[allow(clippy::type_complexity)]
fn grow(mut q: Query<(&mut Reach, &GlobalTransform, &mut Aabb), Or<(Changed<Reach>, Changed<Aabb>, Changed<GlobalTransform>)>>) {
    for (mut r, at, mut now) in &mut q {
        let own = match r.of { Some((own, grown)) if grown == *now => own, _ => *now };
        let size = at.to_scale_rotation_translation().0.abs().max(Vec3::splat(0.0001));
        let grown = Aabb { half_extents: own.half_extents + Vec3A::from(r.meters / size), ..own };
        // Turning changes the last digits of the size: only a real difference is written.
        if now.center == grown.center && now.half_extents.abs_diff_eq(grown.half_extents, 0.001) { continue; }
        r.of = Some((own, grown));
        *now = grown;
    }
}
/// Puts (or takes) the reach on a mesh of the object.
fn reach(world: &mut World, x: Entity, meters: f32) {
    let mut w = world.entity_mut(x);
    if meters > 0.0 {
        if let Some(mut r) = w.get_mut::<Reach>() { r.meters = meters; } else { w.insert(Reach { meters, of: None }); }
    } else if let Some(Reach { of: Some((own, _)), .. }) = w.take::<Reach>() && let Some(mut b) = w.get_mut::<Aabb>() { *b = own; }
}

/// The shader of this mesh moves its points.
pub(crate) fn moves(world: &World, x: Entity) -> bool {
    world.get::<MeshMaterial3d<ProjectMaterial>>(x).zip(world.get_resource::<Assets<ProjectMaterial>>()).and_then(|(m, all)| all.get(&m.0)).is_some_and(|m| m.moves)
}
/// The mesh `x` of the object `e` already has the material of the object's shader (or there is none to have).
pub(crate) fn dressed(world: &World, e: Entity, x: Entity) -> bool {
    world.get::<Active>(e).is_none() || world.get::<MeshMaterial3d<ProjectMaterial>>(x).is_some() || !world.contains_resource::<Assets<ProjectMaterial>>()
}
/// A copy of this mesh (`scatter`) moves as far as the mesh does.
pub(crate) fn same_reach(world: &mut World, from: Entity, to: Entity) {
    let meters = world.get::<Reach>(from).map_or(0.0, |r| r.meters);
    reach(world, to, meters);
}

pub(crate) fn apply(world: &mut World, e: Entity) {
    let Some(s) = world.get::<Active>(e).map(|a| a.0.clone()) else { return };
    let id = world.get::<Obj>(e).map(|o| o.def.id.clone()).unwrap_or_default();
    if !ready(world, &s.path) { if let Some(mut w) = world.get_resource_mut::<Waiting>() { w.0.push(e); } return; }
    let (slot, h) = file(world, &s.path);
    let flag = |f: fn(&Header) -> bool| h.as_ref().is_some_and(f);
    let cutout = match s.blend { Some(b) => b == core::material::Blend::Cutout, None => flag(|h| h.cutout) };
    let ([t0, t1, t2, t3], state) = images(world, &id, h.as_ref(), &s, cutout);
    // Imagem ainda carregando: tenta de novo no proximo quadro (o material antigo, se tinha, continua).
    if state == Images::Loading {
        world.entity_mut(e).insert(Holding([t0, t1, t2, t3].into_iter().flatten().collect()));
        if let Some(mut w) = world.get_resource_mut::<Waiting>() { w.0.push(e); }
        return;
    }
    world.entity_mut(e).remove::<Holding>();
    let found = state == Images::Ready;
    let slot = if found { slot } else { warning(world) };
    let mut v = values(world, &id, h.as_ref(), &s);
    v[sh::EXTRA].y = srgb_bits(world, [&t0, &t1, &t2, &t3]) as f32;
    let blend = found && !cutout && flag(|h| h.blend);
    let additive = found && match s.blend { Some(b) => b == core::material::Blend::Additive, None => flag(|h| h.additive) };
    // Through the holes the inside shows: both sides are drawn.
    let cutout = found && cutout;
    let m = ProjectMaterial { values: v, t0, t1, t2, t3, slot, blend, additive, double_sided: cutout || flag(|h| h.double_sided), file_blend: blend, moves: found && flag(|h| h.moves), cutout };
    let far = if m.moves { h.as_ref().map_or(0.0, |h| h.reach) } else { 0.0 };
    let no_shadow = flag(|h| h.no_shadow);
    let Some(mat) = shared(world, m) else { return };
    world.entity_mut(e).insert(Mat { of: mat.clone(), own: false });
    for x in meshes(world, e) {
        // O material padrao da malha (ou o novo, depois de trocar a cor) fica guardado para quando o shader sair.
        if let Some(std) = world.entity_mut(x).take::<MeshMaterial3d<StandardMaterial>>() { world.entity_mut(x).insert(Saved(std.0)); }
        world.entity_mut(x).insert(MeshMaterial3d(mat.clone()));
        shadow(world, x, no_shadow);
        reach(world, x, far);
    }
}
/// The meshes the object draws with its shader: its own and the ones of its model.
fn meshes(world: &World, e: Entity) -> Vec<Entity> {
    let mut v = parts(world, e);
    if world.get::<Mesh3d>(e).is_some() { v.push(e); }
    v
}
/// The material that draws `m`: the one another object already uses, or a new one.
fn shared(world: &mut World, m: ProjectMaterial) -> Option<Handle<ProjectMaterial>> {
    let same = Same::of(&m);
    let id = world.resource::<Shared>().0.get(&same).copied();
    let mut mats = world.get_resource_mut::<Assets<ProjectMaterial>>()?;
    if let Some(h) = id.and_then(|id| mats.get_strong_handle(id)) { return Some(h); }
    let h = mats.add(m);
    world.resource_scope(|world, mut list: Mut<Shared>| {
        // The ones nobody draws with any more leave the list now and then.
        if list.0.len() >= 64 && list.0.len().is_power_of_two() { let mats = world.resource::<Assets<ProjectMaterial>>(); list.0.retain(|_, id| mats.contains(*id)); }
        list.0.insert(same, h.id());
    });
    Some(h)
}
/// The object's material to write a value of its own. A shared one becomes a copy first: the others stay as they are.
fn own(world: &mut World, e: Entity) -> Option<Handle<ProjectMaterial>> {
    let (h, mine) = world.get::<Mat>(e).map(|m| (m.of.clone(), m.own))?;
    if mine { return Some(h); }
    let mut mats = world.get_resource_mut::<Assets<ProjectMaterial>>()?;
    let copy = mats.get(&h)?.clone();
    let copy = mats.add(copy);
    world.entity_mut(e).insert(Mat { of: copy.clone(), own: true });
    for x in meshes(world, e) {
        if world.get::<MeshMaterial3d<ProjectMaterial>>(x).is_some_and(|m| m.0 == h) { world.entity_mut(x).insert(MeshMaterial3d(copy.clone())); }
    }
    Some(copy)
}
fn shadow(world: &mut World, x: Entity, off: bool) {
    use bevy::light::NotShadowCaster;
    let mut w = world.entity_mut(x);
    if off && !w.contains::<NotShadowCaster>() { w.insert((NotShadowCaster, NoShadow)); }
    // The object's cast_shadows: false (render_layers.rs) keeps it.
    if !off && w.take::<NoShadow>().is_some() && !w.contains::<crate::render_layers::NoCast>() { w.remove::<NotShadowCaster>(); }
}

/// Fade of a mesh drawn with a project shader (camera see-through, U9): `alpha` 1 = as the file draws it, less = more
/// transparent. Multiplies the alpha that `surface` returns (`forja_values[16].z` holds 1 - alpha) and turns blending on
/// while alpha < 1; with 1, it goes back to the file's own mode. `e` is the mesh entity (the object or a model part);
/// all parts of the same object share the material, so they fade together. Other objects with the same material do not: this
/// one takes a copy, and shares again when the fade is over. Returns false if `e` has no project shader.
/// Only writes when the value changes (a write sends the material to the GPU again).
#[allow(dead_code)] // called by the camera see-through (U9, see_through.rs)
pub fn set_fade(world: &mut World, e: Entity, alpha: f32) -> bool {
    let Some(h) = world.get::<MeshMaterial3d<ProjectMaterial>>(e).map(|m| m.0.clone()) else { return false };
    let Some(mats) = world.get_resource::<Assets<ProjectMaterial>>() else { return false };
    let a = alpha.clamp(0.0, 1.0);
    let Some(m) = mats.get(&h) else { return false };
    let (fade, blend) = (1.0 - a, m.file_blend || a < 1.0);
    if m.values[sh::EXTRA].z == fade && m.blend == blend { return true; }
    let object = std::iter::successors(Some(e), |x| world.get::<ChildOf>(*x).map(|c| c.parent())).find(|x| world.get::<Mat>(*x).is_some());
    let h = object.and_then(|o| own(world, o)).unwrap_or(h);
    if let Some(mut m) = world.resource_mut::<Assets<ProjectMaterial>>().get_mut(&h) { m.values[sh::EXTRA].z = fade; m.blend = blend; }
    if a == 1.0 && let Some(o) = object && let Some(mut x) = world.get_mut::<Active>(o) { x.set_changed(); }
    true
}

/// `set_shader_param(id, nome, valor)`: confere contra o arquivo e escreve so o uniform.
/// A script may call it for many objects every frame: it reads the file's header where it is and writes the value
/// into the object's parameters without copying them (in a big scene the copies were most of its cost).
pub fn set_param(world: &mut World, e: Entity, name: &str, v: serde_json::Value) -> Result<(), String> {
    let Some(a) = world.get::<Active>(e) else { return Err("the object has no shader".into()) };
    if !world.resource::<Files>().by_path.contains_key(&a.0.path) { let p = a.0.path.clone(); file(world, &p); }
    let (kind, i) = {
        let Some(a) = world.get::<Active>(e) else { return Err("the object has no shader".into()) };
        let path = &a.0.path;
        let Some(h) = world.resource::<Files>().by_path.get(path).and_then(|f| f.header.as_ref()) else {
            return Err(format!("shader {path} has an error; see the Console"));
        };
        let Some(found) = h.slot(name) else {
            let names: Vec<&str> = h.params.iter().map(|p| p.name.as_str()).collect();
            return Err(format!("shader {path} has no parameter '{name}' (it has: {})", names.join(", ")));
        };
        found
    };
    let v = vec_from_map(v, kind.count());
    if kind == sh::Kind::Texture { return set_image(world, e, name, i, v); }
    let packed = sh::pack(kind, &v).map_err(|e| format!("parameter '{name}': {e}"))?;
    // Sem marcar mudanca: remontar o material a cada quadro seria desperdicio; o uniform basta.
    if let Some(mut a) = world.get_mut::<Active>(e) {
        let params = &mut a.bypass_change_detection().0.params;
        if let Some(x) = params.get_mut(name) { *x = v; } else { params.insert(name.into(), v); }
    }
    let packed = Vec4::from_array(packed);
    // A script that repeats the value every frame writes nothing.
    let now = world.get::<Mat>(e).and_then(|m| world.get_resource::<Assets<ProjectMaterial>>()?.get(&m.of)).map(|m| m.values[i]);
    if now == Some(packed) { return Ok(()); }
    if let Some(h) = own(world, e) && let Some(mut m) = world.resource_mut::<Assets<ProjectMaterial>>().get_mut(&h) { m.values[i] = packed; }
    Ok(())
}
/// An image parameter. Trocar imagem e raro (nao e todo quadro): remonta o material, que espera a imagem nova carregar
/// com a antiga na tela e vira xadrez se ela nao existir.
fn set_image(world: &mut World, e: Entity, name: &str, i: usize, v: serde_json::Value) -> Result<(), String> {
    let Some(path) = world.get::<Active>(e).map(|a| a.0.path.clone()) else { return Err("the object has no shader".into()) };
    let Some(h) = world.resource::<Files>().by_path.get(&path).and_then(|f| f.header.clone()) else { return Err(format!("shader {path} has an error; see the Console")) };
    let mut one = serde_json::Map::new();
    one.insert(name.into(), v.clone());
    let list = sh::textures(&h, &one)?;
    let image = list.get(i).cloned().flatten();
    if let (Some(f), Some(root)) = (&image, world.get_resource::<DiskRoot>()) && !core::ops::inside(&root.0, f).is_ok_and(|x| x.is_file()) {
        return Err(format!("parameter '{name}': image '{f}' doesn't exist"));
    }
    if let Some(mut a) = world.get_mut::<Active>(e) { a.0.params.insert(name.into(), v); }
    Ok(())
}
/// `position(id)` devolve #{x, y, z}: vira lista para o shader.
fn vec_from_map(v: serde_json::Value, n: usize) -> serde_json::Value {
    let serde_json::Value::Object(m) = &v else { return v };
    let k = ["x", "y", "z", "w"];
    if !m.contains_key("x") { return v; }
    serde_json::Value::Array(k[..n.min(4)].iter().map(|k| m.get(*k).cloned().unwrap_or(serde_json::json!(0.0))).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn mapa_de_posicao_vira_lista() {
        assert_eq!(vec_from_map(json!({"x": 1.0, "y": 2.0, "z": 3.0}), 3), json!([1.0, 2.0, 3.0]));
        assert_eq!(vec_from_map(json!(2.0), 1), json!(2.0));
    }

    /// O exemplo de aviso compila como qualquer arquivo do projeto.
    #[test]
    fn aviso_compila() { assert!(sh::check(WARNING).is_ok(), "{:?}", sh::check(WARNING)); }

    fn project(tag: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("forja-wgsl-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        core::ops::create_project(&root, "Teste", "com.teste.shader").unwrap();
        root
    }
    const PULSA: &str = "// @param cor color = #ff0000 Cor\n// @param velocidade float = 1 0..10 Pulsos por segundo\n\
        fn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(p.cor.rgb * (0.5 + 0.5 * sin(s.time * p.velocidade)), 1.0); }\n";

    /// Salvar o .wgsl troca o shader no mesmo lugar e remonta quem usa (o parametro novo ja vale).
    #[test]
    fn salvar_o_arquivo_monta_de_novo() {
        let root = project("recarga");
        core::ops::write(&root.join("shaders/a.wgsl"), PULSA).unwrap();
        let mut w = World::new();
        w.init_resource::<Files>();
        w.init_resource::<Assets<Shader>>();
        w.insert_resource(DiskRoot(root.clone()));
        let (slot, h) = file(&mut w, "shaders/a.wgsl");
        assert_eq!(h.unwrap().params.len(), 2);
        let e = w.spawn(Active(core::CustomShader { path: "shaders/a.wgsl".into(), ..Default::default() })).id();
        w.clear_trackers();
        core::ops::write(&root.join("shaders/a.wgsl"), &format!("// @param brilho float = 2 0..4 Brilho\n{PULSA}")).unwrap();
        assert_eq!(reload(&mut w, "shaders/a.wgsl"), 1);
        assert_eq!(file(&mut w, "shaders/a.wgsl").0, slot, "mesmo lugar");
        assert_eq!(w.resource::<Files>().by_path["shaders/a.wgsl"].header.as_ref().unwrap().params[0].name, "brilho");
        let Some(sh) = w.resource::<Assets<Shader>>().get(handle(slot).id()) else { panic!("sem shader") };
        assert!(format!("{:?}", sh.source).contains("brilho: f32"));
        assert!(w.query_filtered::<Entity, Changed<Active>>().iter(&w).any(|x| x == e), "quem usa remonta");
        // Arquivo com erro: o lugar recebe o aviso e o cabecalho some (o objeto fica xadrez).
        core::ops::write(&root.join("shaders/a.wgsl"), "fn surface(s: Surface, p: Params) -> vec4<f32> {\n    return 1;\n}\n").unwrap();
        reload(&mut w, "shaders/a.wgsl");
        let _ = std::fs::remove_dir_all(&root);
        assert!(w.resource::<Files>().by_path["shaders/a.wgsl"].header.is_none());
    }

    /// set_fade (camera see-through, U9): less than 1 turns blending on and stores 1 - alpha; 1 goes back to the
    /// file's mode (opaque here, blend in a `@blend` file). A mesh without a project shader says false.
    #[test]
    fn fade_liga_mistura_e_volta() {
        let mut w = World::new();
        w.init_resource::<Assets<ProjectMaterial>>();
        let mk = |file_blend| ProjectMaterial { values: [Vec4::ZERO; sh::VALUES], t0: None, t1: None, t2: None, t3: None, slot: 1, blend: file_blend, additive: false, double_sided: false, file_blend, moves: false, cutout: false };
        let opaque = w.resource_mut::<Assets<ProjectMaterial>>().add(mk(false));
        let glass = w.resource_mut::<Assets<ProjectMaterial>>().add(mk(true));
        let a = w.spawn(MeshMaterial3d(opaque.clone())).id();
        let b = w.spawn(MeshMaterial3d(glass.clone())).id();
        let none = w.spawn_empty().id();
        let get = |w: &World, h: &Handle<ProjectMaterial>| { let m = w.resource::<Assets<ProjectMaterial>>().get(h).unwrap(); (m.blend, m.values[sh::EXTRA].z) };
        assert!(set_fade(&mut w, a, 0.25) && set_fade(&mut w, b, 0.25));
        assert_eq!(get(&w, &opaque), (true, 0.75));
        assert_eq!(get(&w, &glass), (true, 0.75));
        assert!(set_fade(&mut w, a, 1.0) && set_fade(&mut w, b, 1.0));
        assert_eq!(get(&w, &opaque), (false, 0.0));
        assert_eq!(get(&w, &glass), (true, 0.0), "@blend stays blend");
        assert!(!set_fade(&mut w, none, 0.5));
    }

    /// Objects that draw the same share one material. A value of its own takes a copy, and the others stay as they were.
    #[test]
    fn equal_objects_share_the_material() {
        let root = project("share");
        core::ops::write(&root.join("shaders/a.wgsl"), PULSA).unwrap();
        let mut w = World::new();
        w.init_resource::<Files>();
        w.init_resource::<Formats>();
        w.init_resource::<Shared>();
        w.init_resource::<Assets<Shader>>();
        w.init_resource::<Assets<ProjectMaterial>>();
        w.insert_resource(DiskRoot(root.clone()));
        let put = |w: &mut World, params: serde_json::Value| {
            let e = w.spawn((Mesh3d(Handle::default()), Active(serde_json::from_value(json!({"path": "shaders/a.wgsl", "params": params})).unwrap()))).id();
            apply(w, e);
            e
        };
        let (a, b, c) = (put(&mut w, json!({})), put(&mut w, json!({})), put(&mut w, json!({"velocidade": 3})));
        let of = |w: &World, e: Entity| w.get::<MeshMaterial3d<ProjectMaterial>>(e).unwrap().0.clone();
        let speed = |w: &World, e: Entity| w.resource::<Assets<ProjectMaterial>>().get(&of(w, e)).unwrap().values[1].x;
        assert!(of(&w, a) == of(&w, b) && of(&w, a) != of(&w, c));
        // The value it already has changes nothing; another one is only of this object, and the next ones stay in its copy.
        set_param(&mut w, b, "velocidade", json!(1.0)).unwrap();
        assert_eq!(of(&w, a), of(&w, b));
        set_param(&mut w, b, "velocidade", json!(2.0)).unwrap();
        let mine = of(&w, b);
        assert!(mine != of(&w, a) && (speed(&w, a), speed(&w, b)) == (1.0, 2.0));
        set_param(&mut w, b, "velocidade", json!(3.0)).unwrap();
        assert_eq!(of(&w, b), mine);
        // Put together again, it has the same values as the third one.
        apply(&mut w, b);
        assert_eq!(of(&w, b), of(&w, c));
        // The fade of one does not reach the other, and they share again when it ends.
        assert!(set_fade(&mut w, b, 0.5));
        let faded = |w: &World, e: Entity| w.resource::<Assets<ProjectMaterial>>().get(&of(w, e)).unwrap().blend;
        assert!(faded(&w, b) && !faded(&w, c));
        w.clear_trackers();
        assert!(set_fade(&mut w, b, 1.0));
        assert!(w.query_filtered::<Entity, Changed<Active>>().iter(&w).any(|x| x == b), "it is put together again");
        apply(&mut w, b);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(of(&w, b), of(&w, c));
    }

    /// Pelo forja run (jogo empacotado, sem pasta no disco): o shader carrega, o script muda os parametros
    /// pelo nome, e o erro de nome ou de arquivo aparece no relatorio com a linha.
    #[test]
    fn script_muda_parametro_e_erro_mostra_a_linha() {
        use forja_core::{RunPlan, ops};
        use serde_json::json;
        let root = project("run");
        ops::write(&root.join("shaders/pulsa.wgsl"), PULSA).unwrap();
        ops::write(&root.join("shaders/ruim.wgsl"), "// @param cor color = #00ff00 Cor\nfn surface(s: Surface, p: Params) -> vec4<f32> {\n    return vec4(cor_que_nao_existe, 1.0);\n}\n").unwrap();
        let mut s = ops::load_scene(&root, "main").unwrap();
        ops::upsert(&mut s, &[
            json!({"id": "caixa", "components": {"mesh": {"shape": "box"}, "shader": {"path": "shaders/pulsa.wgsl", "params": {"velocidade": 3}}, "script": {"path": "scripts/caixa.rhai"}}}),
            json!({"id": "bola", "position": [2, 0, 0], "components": {"mesh": {"shape": "sphere"}, "shader": {"path": "shaders/ruim.wgsl"}}}),
        ]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        ops::write(&root.join("scripts/caixa.rhai"), "fn on_update(dt) { if this.n == () { this.n = 0; } this.n += 1;\n\
            set_shader_param(\"caixa\", \"cor\", \"#00ff88\"); set_shader_param(\"caixa\", \"velocidade\", this.n * 0.1);\n\
            if this.n == 5 { set_shader_param(\"caixa\", \"sumiu\", 1.0); } }\n").unwrap();
        let plan: RunPlan = serde_json::from_value(json!({"frames": 12})).unwrap();
        let out = root.join("out");
        crate::auto::run(&root, plan, &out);
        let rep: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        let errs: Vec<String> = rep["errors"].as_array().unwrap().iter().map(|e| e.as_str().unwrap_or("").to_string()).collect();
        assert!(errs.iter().any(|e| e.contains("has no parameter 'sumiu'")), "{errs:?}");
        assert!(errs.iter().any(|e| e.contains("shaders/ruim.wgsl:3:")), "erro com a linha do arquivo: {errs:?}");
        assert_eq!(errs.len(), 2, "{errs:?}");
    }
}
