//! Economia de memoria: cada imagem fica so na placa de video, e o que saiu da cena sai da memoria.
use crate::*;
use bevy::{asset::{AssetEventSystems, RenderAssetUsages}, image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor}, light::{DirectionalLightShadowMap, PointLightShadowMap}, render::RenderApp};
use std::collections::HashSet;

/// What an image needs besides the plain way of reading it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Need {
    /// `pixel_art`: hard pixels.
    Sharp,
    /// `texture_tile` and shader images: repeats instead of stretching the border.
    Repeat,
    /// Texture of a 3D object: smaller versions for far away (mips.rs).
    Mips,
}
/// Image files that need each thing.
#[derive(Resource, Default)]
pub(crate) struct Needs { pub(crate) sharp: HashSet<String>, repeat: HashSet<String>, pub(crate) mips: HashSet<String> }
/// O jogo roda sem placa de video (testes): os pontos das imagens nao servem para nada.
#[derive(Resource)]
struct Blind(bool);

/// Sombra do sol no jogo.
const SHADOW: usize = 2048;
/// Editor parado: pesa 24 MB a menos e ninguem ve a diferenca.
const EDIT_SHADOW: usize = 1024;
/// Lamp (cube) shadow, per face, on every quality (Rodrigo, 18/12: lightness first; 512 is enough edge for a phone).
/// FORJA_X_LAMP_1024=1 goes back to 1024 on high, only to measure the difference.
const LAMP_SHADOW: usize = 512;
/// A Bevy reserva a textura de sombra mesmo sem nenhuma luz com sombra; assim ela custa quase nada.
const NONE: usize = 16;

pub fn plugin(app: &mut App) {
    let blind = app.get_sub_app(RenderApp).is_none();
    app.init_resource::<Needs>().insert_resource(Blind(blind))
        .insert_resource(DirectionalLightShadowMap { size: NONE }).insert_resource(PointLightShadowMap { size: NONE })
        .add_systems(PostUpdate, (images.after(AssetEventSystems), shadows))
        .add_systems(Last, cascades);
}

/// Cameras e sois com sombra, para `cascades`.
type Suns = (Query<'static, 'static, (Entity, &'static Camera)>, Query<'static, 'static, (&'static DirectionalLight, &'static bevy::light::Cascades)>);

/// Toda camera ligada tem as cascatas de sombra de cada sol antes de desenhar.
///
/// A Bevy calcula as cascatas no PostUpdate, so para as cameras ja ligadas, e o desenho le `cascades[camera]` com
/// unwrap (bevy_pbr light.rs). Camera ligada ou criada depois disso no mesmo quadro (as 6 da sonda de reflexo, o
/// `forja run` que so desenha perto das fotos, o jogo voltando do segundo plano numa troca de cena) fechava o jogo.
/// Aqui, no fim do quadro, quem ficou sem cascatas ganha o calculo de novo. Parado, e uma busca num mapa por camera.
pub fn cascades(world: &mut World, mut state: Local<Option<bevy::ecs::system::SystemState<Suns>>>) {
    let st = state.get_or_insert_with(|| bevy::ecs::system::SystemState::new(world));
    let Ok((cams, suns)) = st.get(world) else { return };
    let missing = suns.iter().filter(|(l, _)| l.shadow_maps_enabled)
        .any(|(_, c)| cams.iter().any(|(e, cam)| cam.is_active && !c.cascades.contains_key(&e)));
    if !missing { return; }
    // Na ordem da Bevy: cascatas, os recortes delas e o que cada recorte ve (sem isso a sombra sai vazia).
    let _ = world.run_system_cached(bevy::light::cascade::build_directional_light_cascades);
    let _ = world.run_system_cached(bevy::light::update_directional_light_frusta);
    let _ = world.run_system_cached(bevy::light::check_dir_light_mesh_visibility);
}

/// Says how the image is read. The same file stays one image in memory. If it is already on the video card without
/// something in `all`, it loads again: once, however many things are new.
pub fn need(world: &mut World, path: &str, all: &[Need]) {
    let Some(mut s) = world.get_resource_mut::<Needs>() else { return };
    let mut new = false;
    for n in all {
        let set = match n { Need::Sharp => &mut s.sharp, Need::Repeat => &mut s.repeat, Need::Mips => &mut s.mips };
        new |= !set.contains(path) && set.insert(path.into());
    }
    let Some(server) = world.get_resource::<AssetServer>().filter(|_| new) else { return };
    if server.get_handle::<Image>(path.to_string()).is_some_and(|h| server.is_loaded(h.id())) { server.reload(path.to_string()); }
}

/// What the images of an object need, as the scene says. Whoever loads files before the objects exist tells `need`
/// first: found out only when the object appeared, the image was already on the video card and the file was read and
/// decoded again, up to 3 times.
pub fn needs(c: &core::Components) -> Vec<(String, &'static [Need])> {
    use Need::*;
    let mut v: Vec<(String, &'static [Need])> = vec![];
    let flat = |sharp: bool| -> &'static [Need] { if sharp { &[Sharp, Mips] } else { &[Mips] } };
    if let Some(s) = &c.sprite { v.push((s.image.clone(), flat(s.pixel_art))); }
    if let Some(m) = &c.tilemap { v.push((m.image.clone(), flat(m.pixel_art))); }
    if let Some(m) = &c.mesh && let Some(t) = &m.texture { v.push((t.clone(), if spawn::tile_uv(m) == Vec2::ONE { &[Mips] } else { &[Repeat, Mips] })); }
    // The same file may also be a shader's image.
    if let Some(s) = &c.shader {
        let image = |p: &&str| [".png", ".jpg", ".jpeg"].iter().any(|x| p.to_lowercase().ends_with(x));
        v.extend(s.params.values().filter_map(|p| p.as_str()).filter(image).map(|p| (p.to_string(), &[Repeat, Mips] as &'static [Need])));
    }
    v
}

/// Imagem de arquivo: depois de enviada para a placa de video, a copia na memoria comum e descartada.
#[allow(clippy::too_many_arguments)] // sistema do Bevy: cada parametro e um recurso
fn images(mut ev: MessageReader<AssetEvent<Image>>, mut all: ResMut<Assets<Image>>, mut mats: ResMut<Assets<StandardMaterial>>, server: Option<Res<AssetServer>>, needs: Res<Needs>, blind: Res<Blind>) {
    let Some(server) = server else { return };
    for e in ev.read() {
        let (id, again) = match e { AssetEvent::Added { id } => (*id, false), AssetEvent::Modified { id } => (*id, true), _ => continue };
        let Some(path) = server.get_path(id) else { continue };
        // Sem evento de mudanca: o envio para a placa acontece ainda neste quadro.
        let Some(i) = all.get_mut_untracked(id) else { continue };
        // Lida so pelo processador (relevo do terreno): fica como esta.
        if !i.asset_usage.contains(RenderAssetUsages::RENDER_WORLD) { continue; }
        let file = path.path().to_string_lossy().replace('\\', "/");
        if path.label().is_none() && needs.sharp.contains(&file) { i.sampler = ImageSampler::nearest(); }
        if path.label().is_none() && needs.repeat.contains(&file) { i.sampler = repeat(&i.sampler); }
        if blind.0 { i.data = None; } else { i.asset_usage = RenderAssetUsages::RENDER_WORLD; }
        if !again { continue; }
        // O material guarda a textura antiga na placa de video ate ser tocado.
        let users: Vec<_> = mats.iter().filter(|(_, m)| m.base_color_texture.as_ref().is_some_and(|h| h.id() == id)).map(|(id, _)| id).collect();
        for m in users { if let Some(mut m) = mats.get_mut(m) { let t = m.base_color_texture.take(); m.base_color_texture = t; } }
    }
}

/// O mesmo jeito de ler (nitido ou suave), repetindo nas duas direcoes.
fn repeat(s: &ImageSampler) -> ImageSampler {
    let d = match s { ImageSampler::Descriptor(d) => d.clone(), ImageSampler::Default => ImageSamplerDescriptor::linear() };
    ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::Repeat, ..d })
}

/// So reserva as texturas de sombra quando a cena tem uma luz que usa. Unico lugar que muda esses tamanhos.
/// Qualidade (visual.rs): na baixa e na media o sol usa 1024; lampada 512 na media e na alta (na baixa ela nem tem sombra).
fn shadows(edit: Option<Res<EditMode>>, q: Option<Res<visual::QualityLevel>>, sun: Query<&DirectionalLight>, lamp: Query<&PointLight>, spot: Query<&SpotLight>, mut big: ResMut<DirectionalLightShadowMap>, mut cube: ResMut<PointLightShadowMap>) {
    let high = q.is_none_or(|q| q.0 == core::Quality::High);
    // Holofotes dividem a textura do sol.
    let want = if sun.iter().any(|l| l.shadow_maps_enabled) || spot.iter().any(|l| l.shadow_maps_enabled) { if edit.is_some() || !high { EDIT_SHADOW } else { SHADOW } } else { NONE };
    if big.size != want { big.size = want; }
    let want = if lamp.iter().any(|l| l.shadow_maps_enabled) { if high && std::env::var_os("FORJA_X_LAMP_1024").is_some() { 1024 } else { LAMP_SHADOW } } else { NONE };
    if cube.size != want { cube.size = want; }
}

/// No Mac, o sistema segura a memoria ja liberada "por garantia": com imagens grandes, mais de 100 MB parados.
/// Esta opcao devolve na hora, mas so vale se existir antes de o programa comecar; por isso ele se reabre uma vez.
/// Chamar na primeira linha do main.
pub fn lean() {
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::process::CommandExt;
        const KEY: &str = "MallocSpaceEfficient";
        if std::env::var_os(KEY).is_some() { return; }
        let Ok(exe) = std::env::current_exe() else { return };
        // So volta daqui se nao conseguir reabrir; nesse caso o programa segue como estava.
        let _ = std::process::Command::new(exe).args(std::env::args_os().skip(1)).env(KEY, "1").exec();
    }
}

/// So o guardado para reaproveitar ainda segura este item.
pub fn idle<T: Asset>(h: &Handle<T>) -> bool { matches!(h, Handle::Strong(a) if std::sync::Arc::strong_count(a) == 1) }

/// Arquivos que uma cena usa: modelos e imagens.
pub fn files(s: &core::Scene) -> (HashSet<&str>, HashSet<&str>) {
    let (mut models, mut images) = (HashSet::new(), HashSet::new());
    for c in s.objects.iter().map(|o| &o.components) {
        models.extend(c.model.as_ref().map(|m| m.path.as_str()));
        images.extend([c.sprite.as_ref().map(|x| &x.image), c.tilemap.as_ref().map(|x| &x.image), c.mesh.as_ref().and_then(|x| x.texture.as_ref())].into_iter().flatten().map(String::as_str));
    }
    (models, images)
}

/// Depois de montar uma cena: solta o que so a anterior usava.
pub fn sweep(world: &mut World) {
    world.resource_mut::<spawn::Cache>().sweep();
    world.resource_scope(|world, mut cur: Mut<Current>| {
        let cur = &mut *cur;
        let Some(s) = &cur.scene else { return };
        let (models, images) = files(s);
        // Scripts e shaders do projeto ficam: moldes criados depois e o arquivo salvo de novo leem daqui.
        cur.files.retain(|(p, _)| p.ends_with(".rhai") || p.ends_with(".wgsl") || models.contains(p.as_str()) || images.contains(p.as_str()));
        anim::keep(world, &models);
        hull::keep(world, &models);
        if let Some(mut s) = world.get_resource_mut::<Needs>() { s.sharp.retain(|p| images.contains(p.as_str())); }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varredura_solta_so_o_que_ninguem_usa() {
        let mut w = World::new();
        w.init_resource::<spawn::Cache>();
        w.init_resource::<Assets<Mesh>>();
        w.init_resource::<Assets<StandardMaterial>>();
        let used = spawn::mesh(&mut w, core::Shape::Box, [1.0; 3]);
        let lost = spawn::mesh(&mut w, core::Shape::Sphere, [1.0; 3]).id();
        w.resource_mut::<spawn::Cache>().sweep();
        assert_eq!(spawn::mesh(&mut w, core::Shape::Box, [1.0; 3]), used, "quem esta em uso continua dividido");
        assert_ne!(spawn::mesh(&mut w, core::Shape::Sphere, [1.0; 3]).id(), lost, "a esfera sem dono saiu");
    }
}
