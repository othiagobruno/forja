//! Scripts Rhai. Cada objeto com script tem seu proprio `this`, com `this.id` e `this.params`.
use crate::{input::Input, *};
use rhai::{AST, Array, CallFnOptions, Dynamic, Engine, EvalAltResult, Map, Scope};
use std::{collections::{BTreeMap, BTreeSet, HashSet}, sync::{Arc, Mutex}};

type R<T> = Result<T, Box<EvalAltResult>>;

#[derive(Clone, Default)]
pub struct State { pub pos: Vec3, rot: Vec3, scale: Vec3, pub vel: Vec3, grounded: bool, tags: Vec<String> }
enum Cmd {
    Pos(String), Rot(String), Scale(String), Vel(String), Spin(String, Vec3), Impulse(String, Vec3), Destroy(String), Spawn(String, String, Vec3),
    Text(String, String), Color(String, String), Bar(String, f32), Visible(String, bool), Emit(String, u32), Sound(String, f32),
    Drive(String, Vec3), RideHeight(String, f32), Attach(String, String), Detach(String), Motor(String, f32),
}
/// Estado partilhado entre o motor e as funcoes de script.
#[derive(Default)]
pub struct Shared {
    pub objs: BTreeMap<String, State>,
    pub vars: Map,
    pub saves: BTreeMap<String, serde_json::Value>,
    saves_dirty: bool,
    templates: HashSet<String>,
    held: BTreeSet<String>, just: BTreeSet<String>, axes: BTreeMap<String, Vec2>, touch: Option<Vec2>,
    time: f32,
    pub rng: u64,
    next: u64,
    cmds: Vec<Cmd>,
    next_scene: Option<String>,
    pub logs: Vec<String>,
    pub errors: Vec<String>,
    pub sounds: Vec<String>,
    pub contacts: usize,
    pub bot_axes: BTreeMap<String, Vec2>,
    pub bot_held: BTreeSet<String>,
}
impl Shared {
    /// 0 a 1, repetivel com a mesma semente (splitmix64).
    pub fn random(&mut self) -> f32 {
        self.rng = self.rng.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }
    fn obj(&mut self, id: &str) -> R<&mut State> { self.objs.get_mut(id).ok_or_else(|| format!("objeto '{id}' nao existe").into()) }
    fn error(&mut self, m: String) { if !self.errors.contains(&m) && self.errors.len() < 100 { bevy::log::error!("{m}"); self.errors.push(m); } }
}

struct Inst { id: String, path: String, ast: Arc<AST>, this: Dynamic, started: bool }
#[derive(Resource)]
pub struct Scripts { engine: Arc<Engine>, pub shared: Arc<Mutex<Shared>>, list: Vec<Inst>, asts: HashMap<String, Arc<AST>> }
#[derive(Resource, Default)]
struct Contacts(Vec<(Entity, Entity)>);

pub fn with<T>(world: &World, f: impl FnOnce(&mut Shared) -> T) -> T { f(&mut world.resource::<Scripts>().shared.lock().unwrap()) }
pub fn error(world: &World, m: String) { with(world, |s| s.error(m)); }
pub fn take_scene_request(world: &World) -> Option<String> { with(world, |s| s.next_scene.take()) }
pub fn reset(world: &mut World) {
    with(world, |s| { s.objs.clear(); s.cmds.clear(); s.templates.clear(); });
    let mut sc = world.resource_mut::<Scripts>();
    sc.list.clear();
    sc.asts.clear();
    world.resource_mut::<Contacts>().0.clear();
}

/// Zera o jogo inteiro, como se o app abrisse de novo. O progresso gravado fica.
pub fn restart(world: &mut World) {
    with(world, |s| { s.vars.clear(); s.logs.clear(); s.errors.clear(); s.time = 0.0; s.next_scene = None; });
}

pub fn plugin(app: &mut App) {
    let shared = Arc::new(Mutex::new(Shared { rng: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1), ..default() }));
    app.insert_resource(Scripts { engine: Arc::new(engine(shared.clone(), &mut vec![])), shared, list: vec![], asts: default() })
        .init_resource::<Contacts>()
        .add_systems(Startup, load_saves)
        .add_systems(FixedUpdate, (contacts, ground, run).chain().run_if(running));
}

fn num(v: &Dynamic) -> R<f32> {
    v.as_float().or_else(|_| v.as_int().map(|i| i as f32)).map_err(|t| format!("esperava um numero, recebi {t}").into())
}
fn v3(x: &Dynamic, y: &Dynamic, z: &Dynamic) -> R<Vec3> {
    let v = Vec3::new(num(x)?, num(y)?, num(z)?);
    if v.is_finite() { Ok(v) } else { Err("numero invalido (infinito ou NaN)".into()) }
}
fn map3(v: Vec3) -> Map { Map::from([("x".into(), v.x.into()), ("y".into(), v.y.into()), ("z".into(), v.z.into())]) }
fn map2(v: Vec2) -> Map { Map::from([("x".into(), v.x.into()), ("y".into(), v.y.into())]) }

/// Registra as funcoes de script. Nome e parametros de cada uma estao em `core::script_api::FUNCS`,
/// que a IA e o editor leem; `reg` recebe (nome, parametros) de cada registro para o teste conferir.
fn engine(sh: Arc<Mutex<Shared>>, reg: &mut Vec<(&'static str, usize)>) -> Engine {
    let mut e = Engine::new();
    // Um laco infinito vira erro em vez de travar o jogo.
    e.set_max_operations(2_000_000);
    core::validate::limit(&mut e);
    macro_rules! f { ($name:literal, |$s:ident $(, $a:ident : $t:ty)*| -> $r:ty $b:block) => {{
        let sh = sh.clone();
        reg.push(($name, <[&str]>::len(&[$(stringify!($a)),*])));
        e.register_fn($name, move |$($a: $t),*| -> R<$r> { let mut g = sh.lock().unwrap(); let $s = &mut *g; $b });
    }}; }
    f!("position", |s, id: &str| -> Map { Ok(map3(s.obj(id)?.pos)) });
    f!("rotation", |s, id: &str| -> Map { Ok(map3(s.obj(id)?.rot)) });
    f!("velocity", |s, id: &str| -> Map { Ok(map3(s.obj(id)?.vel)) });
    f!("set_position", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.obj(id)?.pos = v3(&x, &y, &z)?; s.cmds.push(Cmd::Pos(id.into())); Ok(()) });
    f!("translate", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.obj(id)?.pos += v3(&x, &y, &z)?; s.cmds.push(Cmd::Pos(id.into())); Ok(()) });
    f!("set_rotation", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.obj(id)?.rot = v3(&x, &y, &z)?; s.cmds.push(Cmd::Rot(id.into())); Ok(()) });
    f!("set_scale", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.obj(id)?.scale = v3(&x, &y, &z)?.max(Vec3::splat(0.001)); s.cmds.push(Cmd::Scale(id.into())); Ok(()) });
    f!("set_velocity", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.obj(id)?.vel = v3(&x, &y, &z)?; s.cmds.push(Cmd::Vel(id.into())); Ok(()) });
    f!("set_spin", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.obj(id)?; s.cmds.push(Cmd::Spin(id.into(), v3(&x, &y, &z)? * std::f32::consts::PI / 180.0)); Ok(()) });
    f!("impulse", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.obj(id)?; s.cmds.push(Cmd::Impulse(id.into(), v3(&x, &y, &z)?)); Ok(()) });
    f!("grounded", |s, id: &str| -> bool { Ok(s.obj(id)?.grounded) });
    f!("drive", |s, id: &str, throttle: Dynamic, steer: Dynamic, brake: Dynamic| -> () { s.obj(id)?; s.cmds.push(Cmd::Drive(id.into(), v3(&throttle, &steer, &brake)?)); Ok(()) });
    f!("attach", |s, id: &str, to: &str| -> () { s.obj(id)?; s.obj(to)?; s.cmds.push(Cmd::Attach(id.into(), to.into())); Ok(()) });
    f!("detach", |s, id: &str| -> () { s.obj(id)?; s.cmds.push(Cmd::Detach(id.into())); Ok(()) });
    f!("set_motor", |s, id: &str, v: Dynamic| -> () { s.obj(id)?; s.cmds.push(Cmd::Motor(id.into(), num(&v)?)); Ok(()) });
    f!("set_ride_height", |s, id: &str, h: Dynamic| -> () { s.obj(id)?; s.cmds.push(Cmd::RideHeight(id.into(), num(&h)?)); Ok(()) });
    f!("speed", |s, id: &str| -> f32 { let o = s.obj(id)?; Ok(o.vel.dot(spawn::rotation(o.rot.into()) * Vec3::NEG_Z)) });
    f!("exists", |s, id: &str| -> bool { Ok(s.objs.contains_key(id)) });
    f!("has_tag", |s, id: &str, tag: &str| -> bool { Ok(s.objs.get(id).is_some_and(|o| o.tags.iter().any(|t| t == tag))) });
    f!("find_tag", |s, tag: &str| -> Array { Ok(s.objs.iter().filter(|(_, o)| o.tags.iter().any(|t| t == tag)).map(|(k, _)| k.clone().into()).collect()) });
    f!("distance", |s, a: &str, b: &str| -> f32 { let p = s.obj(a)?.pos; Ok(p.distance(s.obj(b)?.pos)) });
    f!("destroy", |s, id: &str| -> () { if s.objs.remove(id).is_some() { s.cmds.push(Cmd::Destroy(id.into())); } Ok(()) });
    f!("create", |s, t: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> String {
        if !s.templates.contains(t) { return Err(format!("molde '{t}' nao existe na cena").into()); }
        let p = v3(&x, &y, &z)?;
        s.next += 1;
        let id = format!("{t}#{}", s.next);
        s.objs.insert(id.clone(), State { pos: p, scale: Vec3::ONE, ..default() });
        s.cmds.push(Cmd::Spawn(t.into(), id.clone(), p));
        Ok(id)
    });
    f!("set_text", |s, id: &str, v: Dynamic| -> () { s.obj(id)?; s.cmds.push(Cmd::Text(id.into(), v.to_string())); Ok(()) });
    f!("set_color", |s, id: &str, c: &str| -> () { s.obj(id)?; if core::parse_color(c).is_none() { return Err(format!("cor invalida '{c}', use #rrggbb").into()); } s.cmds.push(Cmd::Color(id.into(), c.into())); Ok(()) });
    f!("set_bar", |s, id: &str, v: Dynamic| -> () { s.obj(id)?; s.cmds.push(Cmd::Bar(id.into(), num(&v)?)); Ok(()) });
    f!("set_visible", |s, id: &str, v: bool| -> () { s.obj(id)?; s.cmds.push(Cmd::Visible(id.into(), v)); Ok(()) });
    f!("emit", |s, id: &str, n: i64| -> () { s.obj(id)?; s.cmds.push(Cmd::Emit(id.into(), n.clamp(0, 500) as u32)); Ok(()) });
    f!("play_sound", |s, p: &str| -> () { s.cmds.push(Cmd::Sound(p.into(), 1.0)); Ok(()) });
    f!("play_sound", |s, p: &str, v: Dynamic| -> () { s.cmds.push(Cmd::Sound(p.into(), num(&v)?)); Ok(()) });
    f!("axis", |s, a: &str| -> Map { Ok(map2(s.axes.get(a).copied().unwrap_or_default())) });
    f!("pressed", |s, a: &str| -> bool { Ok(s.held.contains(a) || s.just.contains(a)) });
    f!("just_pressed", |s, a: &str| -> bool { Ok(s.just.contains(a)) });
    f!("touch", |s| -> Map { let mut m = map2(s.touch.unwrap_or_default()); m.insert("down".into(), s.touch.is_some().into()); Ok(m) });
    f!("get_var", |s, k: &str| -> Dynamic { Ok(s.vars.get(k).cloned().unwrap_or(Dynamic::UNIT)) });
    f!("get_var", |s, k: &str, d: Dynamic| -> Dynamic { Ok(s.vars.get(k).cloned().unwrap_or(d)) });
    f!("set_var", |s, k: &str, v: Dynamic| -> () { s.vars.insert(k.into(), v); Ok(()) });
    f!("save", |s, k: &str, v: Dynamic| -> () { s.saves.insert(k.into(), rhai::serde::from_dynamic(&v)?); s.saves_dirty = true; Ok(()) });
    f!("load", |s, k: &str, d: Dynamic| -> Dynamic { match s.saves.get(k) { Some(v) => rhai::serde::to_dynamic(v), None => Ok(d) } });
    f!("load_scene", |s, n: &str| -> () { s.next_scene = Some(n.into()); Ok(()) });
    f!("bot_axis", |s, a: &str, x: Dynamic, y: Dynamic| -> () { let v = v3(&x, &y, &Dynamic::ZERO)?; s.bot_axes.insert(a.into(), v.truncate()); Ok(()) });
    f!("bot_press", |s, a: &str| -> () { s.bot_held.insert(a.into()); Ok(()) });
    f!("time", |s| -> f32 { Ok(s.time) });
    f!("random", |s, a: Dynamic, b: Dynamic| -> f32 { let (a, b) = (num(&a)?, num(&b)?); Ok(a + (b - a) * s.random()) });
    f!("log", |s, v: Dynamic| -> () { let m = v.to_string(); bevy::log::info!("[script] {m}"); if s.logs.len() < 500 { s.logs.push(m); } Ok(()) });
    e
}

/// Avalia uma expressao com as mesmas funcoes dos scripts (usado nas verificacoes).
pub fn eval(world: &World, expr: &str) -> Result<bool, String> {
    let engine = world.resource::<Scripts>().engine.clone();
    engine.eval_expression::<bool>(expr).map_err(|e| e.to_string())
}

pub fn attach(world: &mut World, id: &str, s: &core::Script) {
    if world.contains_resource::<EditMode>() { return; }
    let cached = world.resource::<Scripts>().asts.get(&s.path).cloned();
    let ast = match cached { Some(a) => a, None => {
        let src = match world.get_resource::<DiskRoot>() {
            Some(r) => core::ops::inside(&r.0, &s.path).ok().and_then(|p| std::fs::read_to_string(p).ok()),
            None => { let h = world.resource::<AssetServer>().load::<ScriptAsset>(s.path.clone()); world.resource::<Assets<ScriptAsset>>().get(&h).map(|a| a.0.clone()) }
        };
        let Some(src) = src else { error(world, format!("script '{}' nao carregou", s.path)); return };
        match world.resource::<Scripts>().engine.compile(src) {
            Ok(a) => { let a = Arc::new(a); world.resource_mut::<Scripts>().asts.insert(s.path.clone(), a.clone()); a }
            Err(e) => { error(world, format!("{}: {e}", s.path)); return }
        }
    } };
    let params = rhai::serde::to_dynamic(&s.params).unwrap_or_else(|_| Map::new().into());
    let this = Map::from([("id".into(), id.to_string().into()), ("params".into(), params)]);
    world.resource_mut::<Scripts>().list.push(Inst { id: id.into(), path: s.path.clone(), ast, this: this.into(), started: false });
}

const BOT: &str = "@bot";
/// Jogador automatico dos testes.
pub fn attach_bot(world: &mut World, src: &str) {
    let ast = world.resource::<Scripts>().engine.compile(src);
    match ast {
        Ok(a) => world.resource_mut::<Scripts>().list.push(Inst { id: BOT.into(), path: "bot".into(), ast: Arc::new(a), this: Map::new().into(), started: false }),
        Err(e) => error(world, format!("bot: {e}")),
    }
}
pub fn has_bot(world: &World) -> bool { world.resource::<Scripts>().list.iter().any(|i| i.id == BOT) }

fn contacts(mut r: MessageReader<CollisionStart>, mut c: ResMut<Contacts>) {
    c.0.extend(r.read().map(|e| (e.body1.unwrap_or(e.collider1), e.body2.unwrap_or(e.collider2))));
}

fn ground(q: Query<(Entity, &Obj, &Transform, Option<&vehicle::Vehicle>), With<RigidBody>>, space: SpatialQuery, sensors: Query<(), With<Sensor>>, sc: Res<Scripts>) {
    for (e, o, t, car) in &q {
        let c = &o.def.components;
        if c.script.is_none() { continue; }
        let Some((shape, size)) = spawn::collider_shape(c) else { continue };
        let half = if shape == core::Shape::Sphere { size[0] } else { size[1] } * t.scale.y / 2.0;
        // Centro e quatro pontos em volta: na beirada da plataforma o centro ja esta no ar, mas o pe ainda apoia.
        let r = if shape == core::Shape::Sphere { size[0] } else { size[0].min(size[2]) } * t.scale.x.min(t.scale.z) / 2.0 * 0.7;
        let filter = SpatialQueryFilter::from_excluded_entities([e]);
        let hit = if let Some(car) = car { car.contacts > 0 } else {
            [Vec3::ZERO, Vec3::X * r, Vec3::NEG_X * r, Vec3::Z * r, Vec3::NEG_Z * r].into_iter()
                .any(|o| space.cast_ray_predicate(t.translation + o, Dir3::NEG_Y, half + 0.12, true, &filter, &|x| !sensors.contains(x)).is_some())
        };
        if let Some(s) = sc.shared.lock().unwrap().objs.get_mut(&o.def.id) { s.grounded = hit; }
    }
}

fn snapshot(world: &mut World) {
    let sh = world.resource::<Scripts>().shared.clone();
    let mut q = world.query::<(&Obj, &Transform, Option<&LinearVelocity>)>();
    let mut s = sh.lock().unwrap();
    let mut old = std::mem::take(&mut s.objs);
    for (o, t, v) in q.iter(world) {
        let (y, x, z) = t.rotation.to_euler(EulerRot::YXZ);
        let grounded = old.remove(&o.def.id).is_some_and(|p| p.grounded);
        s.objs.insert(o.def.id.clone(), State { pos: t.translation, rot: Vec3::new(x, y, z) * 180.0 / std::f32::consts::PI, scale: t.scale, vel: v.map(|v| v.0).unwrap_or_default(), grounded, tags: o.def.tags.clone() });
    }
    s.time += world.resource::<Time<Fixed>>().timestep().as_secs_f32();
    if s.templates.is_empty() && let Some(c) = &world.resource::<Current>().scene { s.templates = c.objects.iter().map(|o| o.id.clone()).collect(); }
}

/// O que foi tocado na cena: lanca um raio da camera para cada toque.
fn tapped(world: &mut World, taps: Vec<Vec2>) -> Vec<String> {
    if taps.is_empty() { return vec![]; }
    let mut st = bevy::ecs::system::SystemState::<(Query<(&Camera, &GlobalTransform)>, SpatialQuery, Query<&Obj>)>::new(world);
    let Ok((cams, space, objs)) = st.get(world) else { return vec![] };
    let Some((cam, g)) = cams.iter().next() else { return vec![] };
    taps.into_iter().filter_map(|p| {
        let ray = cam.viewport_to_world(g, p).ok()?;
        let hit = space.cast_ray(ray.origin, ray.direction, 500.0, true, &SpatialQueryFilter::default())?;
        Some(objs.get(hit.entity).ok()?.def.id.clone())
    }).collect()
}

pub fn run(world: &mut World) {
    snapshot(world);
    let (taps, screen) = (std::mem::take(&mut world.resource_mut::<Input>().taps), world.resource::<Screen>().0);
    let taps = tapped(world, taps);
    let sh = world.resource::<Scripts>().shared.clone();
    {
        let mut i = world.resource_mut::<Input>();
        let mut s = sh.lock().unwrap();
        s.just = std::mem::take(&mut i.just);
        s.held = i.held.clone();
        s.axes = i.axes.clone();
        s.touch = i.free_touch().map(|p| p / screen.max(Vec2::ONE));
    }
    let pairs = std::mem::take(&mut world.resource_mut::<Contacts>().0);
    let name = |e: Entity| world.get::<Obj>(e).map(|o| o.def.id.clone());
    let pairs: Vec<(String, String)> = pairs.into_iter().filter_map(|(a, b)| Some((name(a)?, name(b)?))).collect();
    sh.lock().unwrap().contacts += pairs.len();

    let engine = world.resource::<Scripts>().engine.clone();
    let dt = world.resource::<Time<Fixed>>().timestep().as_secs_f32();
    let mut list = std::mem::take(&mut world.resource_mut::<Scripts>().list);
    for inst in &mut list {
        let alive = |id: &str| id == BOT || sh.lock().unwrap().objs.contains_key(id);
        if !alive(&inst.id) { continue; }
        let ast = inst.ast.clone();
        let call = |inst: &mut Inst, f: &str, args: Vec<Dynamic>| {
            if !ast.iter_functions().any(|d| d.name == f && d.params.len() == args.len()) { return; }
            let opt = CallFnOptions::new().eval_ast(true).bind_this_ptr(&mut inst.this);
            if let Err(e) = engine.call_fn_with_options::<Dynamic>(opt, &mut Scope::new(), &ast, f, args) {
                sh.lock().unwrap().error(format!("{} ({}) em {f}: {e}", inst.path, inst.id));
            }
        };
        if !inst.started { inst.started = true; call(inst, "on_start", vec![]); }
        call(inst, "on_update", vec![dt.into()]);
        for (a, b) in &pairs {
            let other = if *a == inst.id { b } else if *b == inst.id { a } else { continue };
            if alive(&inst.id) { call(inst, "on_collision", vec![other.clone().into()]); }
        }
        for t in &taps { if *t == inst.id && alive(&inst.id) { call(inst, "on_tap", vec![]); } }
    }
    list.retain(|i| i.id == BOT || sh.lock().unwrap().objs.contains_key(&i.id));
    world.resource_mut::<Scripts>().list = list;
    apply(world);
    save(world);
}

fn apply(world: &mut World) {
    let (cmds, objs) = with(world, |s| (std::mem::take(&mut s.cmds), s.objs.clone()));
    for c in cmds {
        let ent = |w: &World, id: &str| w.resource::<Index>().0.get(id).copied();
        match c {
            Cmd::Spawn(t, id, p) => spawn::template(world, &t, &id, p),
            Cmd::Destroy(id) => if let Some(e) = world.resource_mut::<Index>().0.remove(&id) {
                // Os filhos saem junto; tira tambem do indice.
                let kids: Vec<Entity> = { let mut q = world.query::<&Children>(); q.query(world).iter_descendants(e).collect() };
                world.resource_mut::<Index>().0.retain(|_, v| !kids.contains(v));
                if let Ok(e) = world.get_entity_mut(e) { e.despawn(); }
            },
            Cmd::Pos(id) | Cmd::Rot(id) | Cmd::Scale(id) if !objs.contains_key(&id) => {}
            Cmd::Pos(id) => if let Some(e) = ent(world, &id) && let Some(mut t) = world.get_mut::<Transform>(e) { t.translation = objs[&id].pos; },
            Cmd::Rot(id) => if let Some(e) = ent(world, &id) && let Some(mut t) = world.get_mut::<Transform>(e) { t.rotation = spawn::rotation(objs[&id].rot.into()); },
            Cmd::Scale(id) => if let Some(e) = ent(world, &id) && let Some(mut t) = world.get_mut::<Transform>(e) { t.scale = objs[&id].scale; },
            Cmd::Vel(id) => if let (Some(e), Some(o)) = (ent(world, &id), objs.get(&id)) && let Some(mut v) = world.get_mut::<LinearVelocity>(e) { v.0 = o.vel; },
            Cmd::Spin(id, r) => if let Some(e) = ent(world, &id) && let Some(mut v) = world.get_mut::<AngularVelocity>(e) { v.0 = r; },
            Cmd::Impulse(id, j) => if let Some(e) = ent(world, &id) {
                let m = world.get::<Obj>(e).and_then(|o| o.def.components.rigidbody.as_ref().map(|b| b.mass)).unwrap_or(1.0);
                if let Some(mut v) = world.get_mut::<LinearVelocity>(e) { v.0 += j / m; }
            },
            Cmd::Text(id, t) => if let Some(e) = ent(world, &id) { for x in ui_parts(world, e) { if let Some(mut l) = world.get_mut::<bevy::prelude::Text>(x) && l.0 != t { l.0 = t.clone(); } } },
            Cmd::Bar(id, v) => if let Some(e) = ent(world, &id) { for x in ui_parts(world, e) { if let Some(mut b) = world.get_mut::<fx::BarFill>(x) { b.0 = v; } } },
            Cmd::Visible(id, v) => if let Some(e) = ent(world, &id) {
                let vis = if v { Visibility::Inherited } else { Visibility::Hidden };
                world.entity_mut(e).insert(vis);
                let parts: Vec<Entity> = world.get::<fx::Owns>(e).map(|o| o.iter().collect()).unwrap_or_default();
                for p in parts { world.entity_mut(p).insert(vis); }
            },
            Cmd::Color(id, col) => if let Some(e) = ent(world, &id) {
                let def = world.get::<Obj>(e).and_then(|o| o.def.components.mesh.clone());
                if let Some(mut m) = def { m.color = col.clone(); let h = spawn::mesh_material(world, &m); world.entity_mut(e).insert(MeshMaterial3d(h)); }
                for x in ui_parts(world, e) { if let Some(mut c) = world.get_mut::<TextColor>(x) { c.0 = spawn::color(&col); } }
            },
            Cmd::Emit(id, n) => if let Some(e) = ent(world, &id) && let Some(mut m) = world.get_mut::<fx::Emitter>(e) { m.burst += n; },
            Cmd::Drive(id, v) => if let Some(e) = ent(world, &id) && let Some(mut c) = world.get_mut::<vehicle::Vehicle>(e) {
                (c.throttle, c.steer, c.brake) = (v.x.clamp(-1.0, 1.0), v.y.clamp(-1.0, 1.0), v.z.clamp(0.0, 1.0));
            },
            Cmd::Attach(id, to) => if let Some(e) = ent(world, &id) && let Some(mut j) = world.get::<Obj>(e).and_then(|o| o.def.components.joint.clone()) {
                j.to = Some(to);
                joint::attach(world, e, &j);
            },
            Cmd::Detach(id) => if let Some(e) = ent(world, &id) { joint::cut(world, e); },
            Cmd::Motor(id, v) => if let Some(e) = ent(world, &id) { joint::motor(world, e, Some(v)); },
            Cmd::RideHeight(id, h) => if let Some(e) = ent(world, &id) && let Some(mut c) = world.get_mut::<vehicle::Vehicle>(e) { c.ride_height = h.clamp(-0.5, 1.0); },
            Cmd::Sound(p, v) => fx::sound(world, &p, v, false, None),
        }
    }
}
fn ui_parts(world: &World, e: Entity) -> Vec<Entity> {
    let Some(o) = world.get::<fx::Owns>(e) else { return vec![] };
    o.iter().flat_map(|x| std::iter::once(x).chain(world.get::<Children>(x).into_iter().flat_map(|c| c.iter()))).collect()
}

fn save_path(_world: &World) -> Option<std::path::PathBuf> {
    #[cfg(target_os = "android")]
    { return bevy::android::ANDROID_APP.get()?.internal_data_path().map(|p| p.join("save.json")); }
    #[cfg(target_os = "ios")]
    { return Some(std::path::PathBuf::from(std::env::var_os("HOME")?).join("Documents/save.json")); }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    { Some(_world.get_resource::<DiskRoot>().map(|d| d.0.join(".forja")).or_else(|| std::env::var_os("FORJA_SAVE_DIR").map(Into::into))?.join("save.json")) }
}
pub fn load_saves(world: &mut World) {
    if world.contains_resource::<Sandbox>() { return; }
    if let Some(v) = save_path(world).and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()) { with(world, |s| s.saves = v); }
}
fn save(world: &mut World) {
    let Some(data) = with(world, |s| std::mem::take(&mut s.saves_dirty).then(|| serde_json::to_string(&s.saves).unwrap())) else { return };
    if world.contains_resource::<Sandbox>() { return; }
    if let Some(p) = save_path(world) && let Err(e) = core::ops::write(&p, &data) { error(world, format!("progresso nao foi salvo: {e}")); }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Toda funcao registrada esta na tabela de core::script_api, e vice-versa.
    #[test]
    fn registry_matches_table() {
        let mut reg = vec![];
        engine(Default::default(), &mut reg);
        let mut table: Vec<_> = core::script_api::FUNCS.iter().map(|f| (f.name, f.params.len())).collect();
        reg.sort();
        table.sort();
        let missing: Vec<_> = reg.iter().filter(|r| !table.contains(r)).collect();
        let extra: Vec<_> = table.iter().filter(|t| !reg.contains(t)).collect();
        assert!(missing.is_empty() && extra.is_empty(), "registradas sem entrada em script_api: {missing:?}; na tabela sem registro: {extra:?}");
    }

    /// Script que cresce sem parar vira erro, nao trava nem esgota a memoria.
    #[test]
    fn runaway_scripts_stop() {
        let e = engine(Default::default(), &mut vec![]);
        for src in ["let s = \"x\"; loop { s += s; }", "let a = []; loop { a.push(1); }", "fn f(n) { f(n + 1) } f(0)", "loop { }"] {
            assert!(e.run(src).is_err(), "{src}");
        }
        assert!(e.run("let a = []; for i in 0..1000 { a.push(i); } let s = \"\"; for i in 0..100 { s += \"abc\"; }").is_ok(), "uso normal continua");
    }
}
