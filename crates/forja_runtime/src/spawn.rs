//! Transforma a descricao dos objetos em entidades do motor.
use crate::{core::*, *};
use bevy::camera::{ScalingMode, RenderTarget};

/// Reaproveita malhas e materiais iguais. Objetos iguais viram uma so chamada de desenho.
#[derive(Resource, Default)]
pub struct Cache { meshes: HashMap<String, Handle<bevy::prelude::Mesh>>, materials: HashMap<String, Handle<StandardMaterial>> }
/// Teto do cache. Passou disso, esvazia: quem ja usa continua com o seu, e o que ninguem usa sai da memoria.
/// Evita crescer sem fim quando um script troca de cor a cada quadro.
const CACHE_MAX: usize = 512;
fn remember<T: Clone>(map: &mut HashMap<String, T>, key: String, v: &T) {
    if map.len() >= CACHE_MAX { map.clear(); }
    map.insert(key, v.clone());
}

impl Cache {
    /// Solta formas e materiais que nenhum objeto usa mais.
    pub fn sweep(&mut self) {
        self.meshes.retain(|_, h| !thrift::idle(h));
        self.materials.retain(|_, h| !thrift::idle(h));
    }
}

pub fn color(s: &str) -> Color {
    let [r, g, b, a] = parse_color(s).unwrap_or([1.0, 0.0, 1.0, 1.0]);
    Color::srgba(r, g, b, a)
}
pub fn rotation(d: V3) -> Quat { Quat::from_euler(EulerRot::YXZ, d[1].to_radians(), d[0].to_radians(), d[2].to_radians()) }

/// `pieces`: how many on each side of a plane (`mesh.divisions`); the other shapes have their own.
pub fn mesh(world: &mut World, shape: Shape, s: V3, pieces: u32) -> Handle<bevy::prelude::Mesh> {
    let key = format!("{shape:?}{s:?}{pieces}");
    if let Some(h) = world.resource::<Cache>().meshes.get(&key) { return h.clone(); }
    let r = s[0].min(s[2]) / 2.0;
    let m: bevy::prelude::Mesh = match shape {
        Shape::Box => Cuboid::new(s[0], s[1], s[2]).into(),
        Shape::Sphere => Sphere::new(s[0] / 2.0).mesh().uv(32, 18),
        Shape::Capsule => Capsule3d::new(r, (s[1] - 2.0 * r).max(0.01)).mesh().longitudes(24).latitudes(12).into(),
        Shape::Cylinder => Cylinder::new(r, s[1]).mesh().resolution(28).into(),
        Shape::Cone => Cone { radius: r, height: s[1] }.mesh().resolution(28).into(),
        Shape::Plane => Plane3d::default().mesh().size(s[0], s[2]).subdivisions(pieces - 1).into(),
        Shape::Torus => bevy::prelude::Torus { minor_radius: s[1] / 2.0, major_radius: (s[0] - s[1]).max(0.01) / 2.0 }.mesh().into(),
    };
    let h = world.resource_mut::<Assets<bevy::prelude::Mesh>>().add(m);
    remember(&mut world.resource_mut::<Cache>().meshes, key, &h);
    h
}

/// Esquece os materiais com textura do cache: quem ainda usa fica com o seu, e a textura que ninguem mais usa sai
/// da memoria (regiao que saiu da cena).
pub fn forget_textures(world: &mut World) { world.resource_mut::<Cache>().materials.retain(|k, _| k.contains("|None|")); }
/// Esquece os materiais cuja textura e um destes arquivos (pacote solto). Quem ja usa continua com o seu.
pub fn forget_files(world: &mut World, gone: impl Fn(&str) -> bool) {
    world.resource_mut::<Cache>().materials.retain(|k, _| !k.split('|').nth(4).and_then(|t| t.strip_prefix("Some(\"")).and_then(|t| t.strip_suffix("\")")).is_some_and(&gone));
}

pub fn material(world: &mut World, c: &str, metallic: f32, roughness: f32, emissive: f32, texture: Option<&str>, unlit: bool) -> Handle<StandardMaterial> {
    material_uv(world, c, metallic, roughness, emissive, texture, unlit, Vec2::ONE)
}
/// `uv`: quantas vezes a textura repete em cada direcao (texture_tile); 1 = estica como antes.
#[allow(clippy::too_many_arguments)]
fn material_uv(world: &mut World, c: &str, metallic: f32, roughness: f32, emissive: f32, texture: Option<&str>, unlit: bool, uv: Vec2) -> Handle<StandardMaterial> {
    let key = format!("{c}|{metallic}|{roughness}|{emissive}|{texture:?}|{unlit}|{uv}");
    if let Some(h) = world.resource::<Cache>().materials.get(&key) { return h.clone(); }
    if let Some(t) = texture { thrift::need(world, t, if uv == Vec2::ONE { &[thrift::Need::Mips] } else { &[thrift::Need::Repeat, thrift::Need::Mips] }); }
    let tex = texture.map(|t| world.resource::<AssetServer>().load::<Image>(t.to_string()));
    let base = color(c);
    let alpha = if unlit || base.alpha() < 1.0 { AlphaMode::Blend } else { AlphaMode::Opaque };
    let h = world.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial {
        base_color: base, base_color_texture: tex, metallic, perceptual_roughness: roughness,
        emissive: base.to_linear() * emissive, alpha_mode: alpha, unlit, cull_mode: if unlit { None } else { Some(bevy::render::render_resource::Face::Back) },
        uv_transform: bevy::math::Affine2::from_scale(uv), ..default()
    });
    remember(&mut world.resource_mut::<Cache>().materials, key, &h);
    h
}
pub fn mesh_material(world: &mut World, m: &core::Mesh) -> Handle<StandardMaterial> {
    material_uv(world, &m.color, m.metallic, m.roughness, m.emissive, m.texture.as_deref(), false, tile_uv(m))
}
/// Quantas vezes a textura cabe no objeto com `texture_tile` (metros por repeticao). Cada face vai de 0 a 1:
/// na largura conta o x; na outra direcao, a profundidade no plano e o maior entre altura e profundidade nas
/// outras formas (chao baixo usa a profundidade, parede usa a altura).
pub fn tile_uv(m: &core::Mesh) -> Vec2 {
    if m.texture_tile <= 0.0 || m.texture.is_none() { return Vec2::ONE; }
    let s = m.size;
    let (u, v) = match m.shape { Shape::Plane => (s[0], s[2]), _ => (s[0], s[1].max(s[2])) };
    // Arredonda para o cache juntar objetos do mesmo tamanho.
    (Vec2::new(u, v) / m.texture_tile * 1000.0).round().max(Vec2::splat(1.0)) / 1000.0
}

const PLANE_DEPTH: f32 = 0.5;
fn collider(shape: Shape, s: V3) -> avian3d::prelude::Collider {
    use avian3d::prelude::Collider as C;
    let r = s[0].min(s[2]) / 2.0;
    match shape {
        Shape::Box => C::cuboid(s[0], s[1], s[2]),
        // Placa grossa para baixo, com o topo na altura do plano: objeto rapido nao atravessa o chao.
        Shape::Plane => C::compound(vec![(Vec3::new(0.0, -PLANE_DEPTH / 2.0, 0.0), Quat::IDENTITY, C::cuboid(s[0], PLANE_DEPTH, s[2]))]),
        Shape::Sphere => C::sphere(s[0] / 2.0),
        Shape::Capsule => C::capsule(r, (s[1] - 2.0 * r).max(0.01)),
        Shape::Cylinder => C::cylinder(r, s[1]),
        Shape::Cone => C::cone(r, s[1]),
        Shape::Torus => C::cylinder(s[0] / 2.0, s[1]),
    }
}
/// O modelo que da a forma do collider, quando nenhuma forma foi escolhida.
pub fn collider_model(c: &Components) -> Option<(&str, Fit)> {
    let (k, m) = (c.collider.as_ref()?, c.model.as_ref()?);
    (k.shape.is_none() && (c.mesh.is_none() || k.fit.is_some())).then(|| (m.path.as_str(), k.fit.unwrap_or(Fit::Hull)))
}
/// Forma e tamanho efetivos do collider. None tambem quando a forma vem do modelo.
pub fn collider_shape(c: &Components) -> Option<(Shape, V3)> {
    let k = c.collider.as_ref()?;
    if collider_model(c).is_some() { return None; }
    let m = c.mesh.as_ref();
    Some((k.shape.or(m.map(|m| m.shape))?, k.size.or(m.map(|m| m.size)).unwrap_or([1.0; 3])))
}

pub fn clear(world: &mut World) {
    let all: Vec<Entity> = world.query_filtered::<Entity, Or<(With<Obj>, With<crate::particles::Shot>, With<joint::Pin>, With<trail::Ribbon>)>>().iter(world).collect();
    for e in all { if let Ok(e) = world.get_entity_mut(e) { e.despawn(); } }
    world.resource_mut::<Index>().0.clear();
    crate::lightmap::leave(world);
    world.remove_resource::<crate::live::Waiting>();
    if let Some(mut s) = world.get_resource_mut::<crate::live::Still>() { s.0 = false; }
    sound::clear(world);
    script::reset(world);
}

/// Objetos que existem no jogo: um molde inativo esconde tambem os filhos dele, e so a primeira camera vale.
pub fn live_objects(scene: &core::Scene) -> Vec<std::borrow::Cow<'_, GameObject>> {
    let by_id: HashMap<&str, &GameObject> = scene.objects.iter().rev().map(|o| (o.id.as_str(), o)).collect();
    let active = |o: &GameObject| {
        let (mut at, mut steps) = (Some(o), 0);
        while let Some(x) = at {
            if !x.active { return false; }
            steps += 1;
            if steps > scene.objects.len() { break; }
            at = x.parent.as_deref().and_then(|p| by_id.get(p).copied());
        }
        true
    };
    let mut has_camera = false;
    scene.objects.iter().filter(|o| active(o)).map(|o| {
        if o.components.camera.is_none() || !std::mem::replace(&mut has_camera, true) { return std::borrow::Cow::Borrowed(o); }
        let mut o = o.clone();
        o.components.camera = None;
        std::borrow::Cow::Owned(o)
    }).collect()
}
/// Ceu, luz ambiente e gravidade da cena.
pub fn settings(world: &mut World, s: &SceneSettings) {
    world.insert_resource(Gravity(Vec3::from(s.gravity)));
    crate::particles::set_wind(world, Vec3::from(s.wind));
    world.insert_resource(ClearColor(color(&s.sky_color)));
    world.insert_resource(GlobalAmbientLight { color: color(&s.ambient_color), brightness: s.ambient_brightness, ..default() });
    crate::visual::settings(world, s);
    crate::layers::settings(world, s);
}

pub fn scene(world: &mut World, scene: impl Into<std::sync::Arc<core::Scene>>) {
    let scene = scene.into();
    settings(world, &scene.settings);
    world.resource_mut::<Current>().scene = Some(scene.clone());
    // Com regioes (peca 20), so nasce agora quem fica sempre e o que esta perto da camera.
    let live = crate::region::split(world, live_objects(&scene), scene.settings.regions.as_ref());
    for o in &live { object(world, Def::of(&scene, o)); }
    for o in &live { link(world, o); }
    for o in &live { parts::place(world, o); }
    for o in &live { join(world, o); }
}
/// Depois de ligar os pais, para os dois lados ja estarem no lugar certo.
pub fn join(world: &mut World, o: &GameObject) {
    if let Some(j) = &o.components.joint && let Some(&e) = world.resource::<Index>().0.get(&o.id) { joint::attach(world, e, j); }
}
pub fn link(world: &mut World, o: &GameObject) {
    let Some(p) = &o.parent else { return };
    let ix = &world.resource::<Index>().0;
    if let (Some(&c), Some(&p)) = (ix.get(&o.id), ix.get(p)) { compound(world, o, c); world.entity_mut(c).insert(ChildOf(p)); }
}
/// Collider sem rigidbody dentro de um corpo que se move entra no corpo do pai (colisor composto, como no Unity):
/// sem corpo proprio, o avian o prende ao ancestral quando o ChildOf entra (por isso antes dele). A massa fica a do
/// rigidbody do pai, sem somar a do filho.
fn compound(world: &mut World, o: &GameObject, e: Entity) {
    if o.components.collider.is_none() || o.components.rigidbody.is_some() { return; }
    let (mut at, mut steps) = (o.parent.clone(), 0);
    while let Some(id) = at.take() && steps < 64 {
        steps += 1;
        let Some(&p) = world.resource::<Index>().0.get(&id) else { return };
        let Some(def) = world.get::<Obj>(p).map(|x| &x.def) else { return };
        match &def.components.rigidbody {
            Some(b) if b.kind == BodyKind::Static => return,
            Some(_) => {
                world.entity_mut(e).remove::<(RigidBody, avian3d::prelude::ActiveCollisionHooks)>();
                world.entity_mut(p).insert(NoAutoMass);
                return;
            }
            None => at = def.parent.clone(),
        }
    }
}

/// Copia um molde, com tudo que esta dentro dele.
pub fn template(world: &mut World, id: &str, new_id: &str, pos: Vec3) {
    let Some(scene) = &world.resource::<Current>().scene else { return };
    let mut family = vec![id.to_string()];
    let mut i = 0;
    while i < family.len() {
        let p = family[i].clone();
        family.extend(scene.objects.iter().filter(|o| o.parent.as_deref() == Some(&p)).map(|o| o.id.clone()));
        i += 1;
    }
    let name = |x: &str| if x == id { new_id.to_string() } else { format!("{new_id}/{x}") };
    let mut made = vec![];
    for f in &family {
        let Some(mut o) = scene.objects.iter().find(|o| &o.id == f).cloned() else { continue };
        o.active = true;
        o.parent = if f == id { None } else { o.parent.as_deref().map(name) };
        if f == id { o.position = pos.into(); }
        o.id = name(f);
        if let Some(p) = o.components.model_part.as_mut() && family.contains(&p.of) { p.of = name(&p.of); }
        // Juntas entre partes do mesmo molde ligam as partes da copia.
        if let Some(t) = o.components.joint.as_mut().and_then(|j| j.to.as_mut()) && family.contains(t) { *t = name(t); }
        made.push(Def::from(o));
    }
    for o in &made { object(world, o.clone()); }
    for o in &made { link(world, o); }
    for o in &made { parts::place(world, o); }
    for o in &made { join(world, o); }
}

/// A copy of a prefab (create and take): objects already named for the copy; the root goes to `pos`.
pub fn copy(world: &mut World, mut made: Vec<GameObject>, pos: Vec3) {
    if let Some(r) = made.first_mut() { (r.parent, r.position, r.active) = (None, pos.into(), true); }
    let made: Vec<Def> = made.into_iter().map(Def::from).collect();
    for o in &made { object(world, o.clone()); }
    for o in &made { link(world, o); }
    for o in &made { parts::place(world, o); }
    for o in &made { join(world, o); }
}

pub fn object(world: &mut World, o: Def) { object_with(world, o, true); }
/// `script: false` monta o objeto sem ligar o script: quem chama mantem o script que ja roda (mudanca ao vivo).
pub fn object_with(world: &mut World, o: Def, script: bool) -> Entity {
    let def = o.clone();
    let c = &def.components;
    let tf = Transform { translation: o.position.into(), rotation: rotation(o.rotation), scale: o.scale.into() };
    let id = o.id.clone();
    let e = world.spawn((Name::new(id.clone()), Obj { def: o }, tf, Visibility::default())).id();
    world.resource_mut::<Index>().0.insert(id.clone(), e);

    if let Some(m) = &c.mesh { mesh_parts(world, e, m); }
    if let Some(s) = &c.sprite {
        let h = world.resource_scope(|w, mut cache: Mut<Cache>| quad(&mut cache, &mut w.resource_mut::<Assets<bevy::prelude::Mesh>>(), s, (0, s.flip_x, s.flip_y)));
        let mat = material(world, &s.color, 0.0, 1.0, 0.0, Some(&s.image), true);
        world.entity_mut(e).insert((Mesh3d(h), MeshMaterial3d(mat), bevy::light::NotShadowCaster, anim::Anim::sheet(s)));
        if s.pixel_art { thrift::need(world, &s.image, &[thrift::Need::Sharp]); }
    }
    if let Some(m) = &c.tilemap { tilemap::attach(world, e, &id, m); }
    if let Some(t) = &c.terrain { crate::terrain::attach(world, e, &id, t); }
    if let Some(k) = &c.cloth { crate::cloth::attach(world, e, k); }
    if let Some(r) = &c.ragdoll { crate::ragdoll::attach(world, e, r); }
    if let Some(m) = &c.model { model(world, e, m); }
    if let Some(l) = &c.lod { crate::lod::attach(world, e, l); }
    if let Some(m) = &c.materials { crate::material::attach(world, e, m); }
    if let Some(s) = &c.shader { crate::wgsl::attach(world, e, s); }
    if let Some(s) = &c.scatter { crate::scatter::attach(world, e, s); }
    if let Some(l) = &c.light { light(world, e, l); }
    if let Some(k) = &c.camera {
        let target = world.get_resource::<OffscreenTarget>().cloned();
        let proj = match k.orthographic {
            Some(h) => Projection::Orthographic(OrthographicProjection { scaling_mode: ScalingMode::FixedVertical { viewport_height: h }, ..OrthographicProjection::default_3d() }),
            None => Projection::Perspective(PerspectiveProjection { fov: k.fov.to_radians(), ..default() }),
        };
        world.entity_mut(e).insert((Camera3d::default(), proj, IsDefaultUiCamera));
        // Render layers it draws (empty = all once some layer is in use).
        crate::render_layers::view(world, e, &k.render_layers);
        let mut w = world.entity_mut(e);
        if let Some(s) = k.lens_shift.filter(|s| *s != [0.0, 0.0]) { w.insert(crate::lens_shift::LensShift(Vec2::from(s))); }
        if let Some(t) = target { w.insert(RenderTarget::Image(bevy::camera::ImageRenderTarget { handle: t.image, scale_factor: t.scale })); }
        // A camera de cinema substitui o seguir simples.
        if let Some(r) = &c.camera_rig { w.insert(rig::Rig::new(r.clone())); }
        else if let Some(t) = &k.follow { w.insert(fx::Follow { target: t.clone(), speed: k.follow_speed, offset: None }); }
        // Tonemapping, MSAA, brilho, cor, vinheta, desfoque, neblina e ceu, conforme a qualidade.
        let scene = world.resource::<Current>().scene.clone();
        crate::visual::camera(world, e, c.visual.as_ref(), scene.as_ref().map_or(&SceneSettings::default(), |s| &s.settings));
    }
    let shape = match collider_model(c) {
        Some((path, fit)) => hull::collider(world, path, fit),
        None => collider_shape(c).map(|(shape, size)| collider(shape, size)),
    };
    if let Some(s) = shape { solid(world, e, c, s); }
    if let Some(b) = &c.rigidbody {
        let kind = match b.kind { BodyKind::Dynamic => RigidBody::Dynamic, BodyKind::Static => RigidBody::Static, BodyKind::Kinematic => RigidBody::Kinematic };
        let mut lock = LockedAxes::new();
        if b.lock_rotation { lock = lock.lock_rotation_x().lock_rotation_y().lock_rotation_z(); }
        if b.lock_2d { lock = lock.lock_translation_z().lock_rotation_x().lock_rotation_y(); }
        let mut w = world.entity_mut(e);
        w.insert((kind, Mass(b.mass), GravityScale(b.gravity_scale), LinearDamping(b.linear_damping), AngularDamping(b.angular_damping), lock));
        // Centro de massa fixo: so o pedido vale, sem somar o dos colliders filhos.
        if let Some(c) = b.center_of_mass { w.insert((CenterOfMass(Vec3::from(c)), NoAutoCenterOfMass)); }
        if b.kind != BodyKind::Static { w.insert(TransformInterpolation); }
    }
    if world.get::<RigidBody>(e).is_some_and(|b| b.is_kinematic()) && world.get::<avian3d::prelude::Collider>(e).is_some() { world.entity_mut(e).insert(avian3d::prelude::ActiveCollisionHooks::FILTER_PAIRS); }
    if let Some(n) = &c.nav_agent { nav::attach(world, e, n, c); }
    if let Some(n) = &c.net_sync { crate::sync::attach(world, e, &id, n); }
    if let Some(n) = &c.nav_obstacle && !world.contains_resource::<EditMode>() { nav::obstacle(world, e, n); }
    if let Some(v) = &c.vehicle { vehicle::attach(world, e, &id, v); }
    if let Some(p) = &c.particles { crate::particles::attach(world, e, &id, p); }
    if let Some(t) = &c.trail { trail::attach(world, e, t); }
    if c.camera_rail.as_ref().is_some_and(|r| r.autoplay) { world.entity_mut(e).insert(rig::PendingRail); }
    if let Some(v) = &c.virtual_camera { world.entity_mut(e).insert(rig::VCam::new(v.clone())); }
    if c.path_graph.is_some() { world.entity_mut(e).insert(crate::paths::Graph); }
    if let Some(w) = &c.crowd && !world.contains_resource::<EditMode>() { crate::pool::attach(world, e, w); }
    if let Some(t) = &c.timeline { crate::timeline::attach(world, e, t); }
    if let Some(k) = &c.ik { crate::ik::attach(world, e, k); }
    if let Some(a) = &c.animator && c.model.is_some() { crate::animator::attach(world, e, a); }
    if let Some(a) = &c.audio { sound::start(world, e, a); }
    fx::ui(world, e, c);
    if let Some(s) = &c.script && script { script::attach(world, &id, s); }
    // No shadow and render layer (render_layers.rs): only objects that use them.
    let (cast, layer) = world.get::<Obj>(e).map_or((true, 0), |o| (o.def.cast_shadows, o.def.render_layer));
    if !cast || layer != 0 { crate::render_layers::apply(world, e, cast, layer); }
    e
}
/// Liga a forma de colisao no objeto.
pub fn solid(world: &mut World, e: Entity, c: &Components, shape: avian3d::prelude::Collider) {
    let Some(k) = &c.collider else { return };
    let mut w = world.entity_mut(e);
    w.insert((shape, Friction::new(k.friction), Restitution::new(k.bounce), CollisionEventsEnabled));
    if k.sensor { w.insert(Sensor); }
    if let Some(l) = crate::layers::of(world, k) { world.entity_mut(e).insert(l); }
    let mut w = world.entity_mut(e);
    // Com script, o objeto costuma ser movido todo quadro: cinematico custa menos que mover um estatico.
    if c.rigidbody.is_none() { w.insert(if c.script.is_some() { RigidBody::Kinematic } else { RigidBody::Static }); }
}
/// Poe ou troca o modelo do objeto.
pub fn model(world: &mut World, e: Entity, m: &core::Model) {
    let scene = world.resource::<AssetServer>().load(GltfAssetLabel::Scene(0).from_asset(m.path.clone()));
    world.entity_mut(e).insert((WorldAssetRoot(scene), anim::Anim::model(m)));
    crate::animator::start_shapes(world, e, m);
}
/// Retangulo que mostra um quadro da imagem. Objetos no mesmo quadro dividem a malha, e o motor desenha todos de uma vez.
pub fn quad(cache: &mut Cache, meshes: &mut Assets<bevy::prelude::Mesh>, s: &core::Sprite, (frame, flip_x, flip_y): (u32, bool, bool)) -> Handle<bevy::prelude::Mesh> {
    let k = format!("quad{}x{}:{}x{}:{frame}:{}{}{}", s.width, s.height, s.columns, s.rows, flip_x as u8, flip_y as u8, s.pixel_art as u8);
    if let Some(h) = cache.meshes.get(&k) { return h.clone(); }
    let (c, r) = (s.columns.max(1), s.rows.max(1));
    let (mut x, mut y, mut w, mut h) = ((frame % c) as f32 / c as f32, (frame / c % r) as f32 / r as f32, 1.0 / c as f32, 1.0 / r as f32);
    // Com a imagem suavizada, uma folga minima evita que a borda do quadro vizinho apareca.
    if !s.pixel_art && c * r > 1 { (x, y, w, h) = (x + w * 0.004, y + h * 0.004, w * 0.992, h * 0.992); }
    let ((u0, u1), (v0, v1)) = (if flip_x { (x + w, x) } else { (x, x + w) }, if flip_y { (y + h, y) } else { (y, y + h) });
    // Mesma ordem de cantos do Rectangle: direita-cima, esquerda-cima, esquerda-baixo, direita-baixo.
    let m = bevy::prelude::Mesh::from(Rectangle::new(s.width, s.height)).with_inserted_attribute(bevy::prelude::Mesh::ATTRIBUTE_UV_0, vec![[u1, v0], [u0, v0], [u0, v1], [u1, v1]]);
    let m = meshes.add(m);
    remember(&mut cache.meshes, k, &m);
    m
}
/// Forma e material de uma malha. Tambem serve para trocar os dois com o jogo rodando.
pub fn mesh_parts(world: &mut World, e: Entity, m: &core::Mesh) {
    let pieces = if m.shape == Shape::Plane { m.divisions.unwrap_or(1).clamp(1, core::MAX_DIVISIONS) } else { 1 };
    let (h, mat) = (mesh(world, m.shape, m.size, pieces), mesh_material(world, m));
    world.entity_mut(e).insert((Mesh3d(h), MeshMaterial3d(mat)));
}
/// Luz do objeto. Troca de tipo sem sobrar a luz antiga.
/// Com hora do dia, o sol gira e muda de cor; com piscar, a forca varia (visual.rs).
pub fn light(world: &mut World, e: Entity, l: &core::Light) {
    world.entity_mut(e).remove::<(DirectionalLight, PointLight, SpotLight, bevy::light::CascadeShadowConfig)>();
    let col = color(&l.color);
    // Na qualidade baixa, lampada e spot ficam sem sombra.
    let shadows = crate::visual::shadows_allowed(world, l);
    let cascades = crate::visual::cascades(world);
    let mut w = world.entity_mut(e);
    match l.kind {
        LightKind::Directional => { w.insert((DirectionalLight { color: col, illuminance: l.intensity, shadow_maps_enabled: shadows, ..default() }, cascades)); }
        LightKind::Point => { w.insert(PointLight { color: col, intensity: l.intensity, range: l.range, shadow_maps_enabled: shadows, ..default() }); }
        LightKind::Spot => { w.insert(SpotLight { color: col, intensity: l.intensity, range: l.range, shadow_maps_enabled: shadows,
            outer_angle: (l.angle / 2.0).to_radians(), inner_angle: (l.angle / 2.6).to_radians(), ..default() }); }
    }
    let (id, rot) = w.get::<Obj>().map(|o| (o.def.id.clone(), o.def.rotation)).unwrap_or_default();
    crate::visual::light(world, e, l, &id, rot);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// MATERIALS.md C1: chao de 20 m com texture_tile 2 repete 10 x 10; 0 estica como antes.
    #[test]
    fn textura_repete_pelo_tamanho_do_objeto() {
        let m = |shape, size, tile| core::Mesh { shape, size, color: "#ffffff".into(), metallic: 0.0, roughness: 1.0, emissive: 0.0, texture: Some("images/g.png".into()), texture_tile: tile, divisions: None, material: None };
        assert_eq!(tile_uv(&m(Shape::Plane, [20.0, 1.0, 20.0], 2.0)), Vec2::new(10.0, 10.0));
        assert_eq!(tile_uv(&m(Shape::Plane, [20.0, 1.0, 20.0], 0.0)), Vec2::ONE, "0 estica");
        assert_eq!(tile_uv(&m(Shape::Box, [20.0, 0.2, 10.0], 2.0)), Vec2::new(10.0, 5.0), "chao baixo usa a profundidade");
        assert_eq!(tile_uv(&m(Shape::Box, [6.0, 3.0, 0.2], 1.5)), Vec2::new(4.0, 2.0), "parede usa a altura");
        assert_eq!(tile_uv(&core::Mesh { texture: None, ..m(Shape::Plane, [20.0, 1.0, 20.0], 2.0) }), Vec2::ONE, "sem imagem nao repete nada");
    }

    /// `mesh.divisions`: 4 pieces on each side are 5 x 5 points, on the same size; planes with other divisions don't mix.
    #[test]
    fn a_plane_can_have_more_points() {
        let mut w = World::new();
        w.init_resource::<Assets<bevy::prelude::Mesh>>();
        w.init_resource::<Cache>();
        let size = [6.0, 1.0, 2.0];
        let (whole, four) = (mesh(&mut w, Shape::Plane, size, 1), mesh(&mut w, Shape::Plane, size, 4));
        assert_eq!(mesh(&mut w, Shape::Plane, size, 4), four, "the same plane is the same mesh");
        let points = |w: &World, h: &Handle<bevy::prelude::Mesh>| w.resource::<Assets<bevy::prelude::Mesh>>().get(h).unwrap().count_vertices();
        assert_eq!((points(&w, &whole), points(&w, &four)), (4, 25));
    }

    #[test]
    fn cache_esvazia_no_teto() {
        let mut m: HashMap<String, u32> = HashMap::new();
        for i in 0..CACHE_MAX { remember(&mut m, i.to_string(), &1); }
        assert_eq!(m.len(), CACHE_MAX);
        remember(&mut m, "novo".into(), &2);
        assert_eq!(m.len(), 1);
        assert_eq!(m["novo"], 2);
    }

    #[test]
    fn plano_tem_topo_na_altura_e_espessura_para_baixo() {
        let b = collider(Shape::Plane, [4.0, 1.0, 4.0]).aabb(Vec3::ZERO, Quat::IDENTITY, 0.0);
        assert!(b.max.y.abs() < 1e-4, "topo em {}", b.max.y);
        assert!((b.min.y + PLANE_DEPTH).abs() < 1e-4, "fundo em {}", b.min.y);
    }
}
