//! Scripts Rhai. Cada objeto com script tem seu proprio `this`, com `this.id` e `this.params`.
use crate::{input::Input, *};
use bevy::window::AppLifecycle;
use rhai::{AST, Array, CallFnOptions, Dynamic, Engine, EvalAltResult, Map, Scope};
use std::{collections::{BTreeMap, BTreeSet, HashSet}, sync::{Arc, Mutex}};

type R<T> = Result<T, Box<EvalAltResult>>;
#[cold]
fn no_object(id: &str) -> Box<EvalAltResult> { format!("object '{id}' doesn't exist").into() }

#[derive(Clone, Default)]
pub struct State { pub pos: Vec3, rot: Vec3, scale: Vec3, pub vel: Vec3, /// Passo em que o chao foi conferido, e o resultado
    grounded: (u64, bool), tags: Vec<String>, parent: Option<Transform>, anim: Option<String>, alpha: Option<f32>, going: Option<bool>,
    /// Vazio enquanto create() ainda nao virou entidade
    entity: Option<Entity>,
    /// The step in which it was read from the game, with what the scripts changed since.
    read: u64,
    /// It is in `Shared::moved`.
    moved: bool,
    /// Tem nav_agent
    walks: bool }
impl State {
    /// Reads the object as it is in the game now.
    fn update(&mut self, w: &World, e: Entity) {
        let Ok(e) = w.get_entity(e) else { return };
        let Some(t) = e.get::<Transform>() else { return };
        (self.pos, self.rot, self.scale) = (t.translation, live::degrees(t.rotation), t.scale);
        self.parent = e.get::<ChildOf>().map(|p| joint::pose(w, p.parent()));
        self.vel = e.get::<LinearVelocity>().map(|v| v.0).unwrap_or_default();
        self.alpha = e.get::<fade::Opacity>().map(|a| a.0);
        // Parado entre dois pontos de um passeio ainda conta como indo.
        let goes = e.get::<nav::Agent>();
        self.going = if e.contains::<life::Mover>() || e.contains::<paths::Rider>() { Some(true) } else { goes.map(|g| g.going()).or(e.get::<driver::Driver>().map(|c| c.driving())) };
        self.walks = goes.is_some();
        match (&mut self.anim, e.get::<anim::Anim>()) { (Some(n), Some(a)) => if *n != a.name { n.clone_from(&a.name); }, (n, a) => *n = a.map(|a| a.name.clone()) }
    }
    /// Only where it is, for `at`.
    fn place(&mut self, w: &World, e: Entity) {
        if let Some(t) = w.get::<Transform>(e) { self.pos = t.translation; }
        self.parent = w.get::<ChildOf>(e).map(|p| joint::pose(w, p.parent()));
    }
    fn world(&self) -> Transform { let t = Transform { translation: self.pos, rotation: spawn::rotation(self.rot.into()), scale: self.scale }; self.parent.map_or(t, |p| p * t) }
    /// No mundo, mesmo que o objeto seja filho de outro.
    fn at(&self) -> Vec3 { self.parent.map_or(self.pos, |p| p.transform_point(self.pos)) }
    fn facing(&self) -> Vec3 { self.parent.map_or(Quat::IDENTITY, |p| p.rotation) * spawn::rotation(self.rot.into()) * Vec3::NEG_Z }
}
/// Chamada marcada por after ou every.
struct Timer { f: String, left: f32, every: Option<f32> }
enum Cmd {
    Pos(String), Rot(String), Scale(String), Vel(String), Spin(String, Vec3), Impulse(String, Vec3, bool), Destroy(String), Spawn(String, String, Vec3),
    /// Copy of a prefab: its objects already with the copy's ids.
    Place(Vec<core::GameObject>, Vec3),
    /// Decal made by add_decal, and clear_decals.
    Decal(Box<crate::decal::Request>), ClearDecals,
    Text(String, String), TextKey(String, String, serde_json::Map<String, serde_json::Value>), Color(String, String), Bar(String, f32), Visible(String, bool), Style(String, String), Theme(String), Enabled(String, bool), Emit(String, u32), Effect(String, String), SetEmitter(String, String), EmitterOn(String, bool), Wind(Vec3), Sound(i64, Box<sound::Spec>, Place), SoundChange(Voice, sound::Change), SoundStop(Voice, f32), Music(i64, Box<sound::Spec>), MusicStop(f32), Channel(String, f32, Option<f32>), SoundPause(bool),
    Drive(String, Vec3), Car(String, Box<dyn FnOnce(&mut vehicle::Vehicle) + Send + Sync>), Model(String, String), ImpulseAt(String, Vec3, Vec3, bool), Parent(String, String), Physics(String, bool), Part(String, String, parts::Pose), Live(String, life::Goal, Option<f32>), RideHeight(String, f32), Attach(String, String), Joint(String, Box<core::Joint>), Split(Box<core::GameObject>), Detach(String), Motor(String, f32),
    Tween(String, Box<tween::Play>), Timeline(String, bool), Stop(String), Trail(String, bool), Anim(String, String, f32, bool), AnimSpeed(String, f32), AnimSet(String, String), Ik(String, String, ik::Change), Spring(String, String, Box<springs::Change>), Param(String, String, f32), Trigger(String, String), LayerWeight(String, String, f32), Shape(String, String, f32), Flip(String, bool, bool), Tiles(String), Go(String, nav::Goal, Option<f32>),
    Camera(rig::Order),
    Travel(String, String, paths::To, Option<f32>), Hold(String, usize, usize, bool), Take(String, Vec3), Give(String), Crowd(String, usize),
    Visual(core::VisualPreset), Hour(f32), Flicker(String, core::Flicker, f32, f32), Quality(core::Quality), RenderScale(f32),
    Material(String, String, Option<serde_json::Value>),
    ShaderParam(String, String, serde_json::Value),
    /// Pedido de tela (screen.rs): lista, campo, aba e animacao de item.
    Ui(Box<dyn FnOnce(&mut World) + Send + Sync>),
    /// Multiplayer room (sync.rs).
    Net(crate::sync::Ask),
}
/// Onde um som toca, ainda pelo nome.
enum Place { Everywhere, Object(String), Point(Vec3) }
/// Um som que ja toca: o numero de play_sound ou o objeto com `audio`.
enum Voice { Id(i64), Object(String) }
/// Mapa por nome com conta rapida: e consultado varias vezes por objeto a cada passo.
type Fast<T> = std::collections::HashMap<String, T, bevy::platform::hash::FixedHasher>;
/// Reads `prefabs/<name>.prefab.json` from the project folder or from the phone's game files.
pub type PrefabRead = Arc<dyn Fn(&str) -> Result<Vec<u8>, String> + Send + Sync>;
/// Estado partilhado entre o motor e as funcoes de script.
#[derive(Default)]
pub struct Shared {
    pub objs: Fast<State>,
    /// Quem tem cada etiqueta, em ordem de nome.
    tagged: HashMap<String, BTreeSet<String>>,
    /// The last step in which a script asked about all the objects (`everyone`); 0 = it is not worth to know who moved.
    asked: u64,
    /// Who may be in another place since then: the new ones, the ones that a script used and the ones that left their parent.
    /// The game knows the others.
    moved: Vec<Entity>,
    /// Ler tudo de novo no proximo passo.
    all: bool,
    pub vars: Map,
    pub saves: BTreeMap<String, serde_json::Value>,
    saves_dirty: bool,
    /// The game asked for a quality in this opening.
    quality_asked: bool,
    /// Step of the next try after the progress couldn't be written.
    save_again: u64,
    /// Pastas de dados do proprio app, onde read_app_file procura (app_dirs): a 1a que tiver o arquivo vale.
    pub app_dirs: Vec<std::path::PathBuf>,
    /// `forja run`: delete_app_file so finge, para o proximo run achar o arquivo de novo (como o save, que o run nao grava).
    pub app_files_keep: bool,
    /// Where the phone keeps the preferences of the app (read_app_pref), and what was read there on the first call.
    pub app_prefs_dir: Option<std::path::PathBuf>,
    app_prefs: Option<BTreeMap<String, crate::app_prefs::Pref>>,
    templates: HashSet<String>,
    /// Prefab files read by create and take, only for names that are not templates in the scene.
    prefabs: HashMap<String, Arc<Vec<core::GameObject>>>,
    /// Names already looked up with no prefab file: only the scene template is left.
    no_prefab: HashSet<String>,
    /// Decal images already found in the game files.
    decal_images: HashSet<String>,
    prefab_read: Option<PrefabRead>,
    /// When open_url opened the last link (seconds of `uptime`).
    link_at: Option<f64>,
    held: BTreeSet<String>, just: BTreeSet<String>, axes: BTreeMap<String, Vec2>, fingers: Vec<Finger>, pinch: crate::input::Pinch, screen: Vec2, screen_px: Vec2,
    pub(crate) time: f32,
    /// Script que esta rodando agora, e as chamadas marcadas de cada objeto.
    current: Option<(String, Arc<Code>)>,
    timers: BTreeMap<String, Vec<Timer>>,
    step: u64,
    pub rng: u64,
    next: u64,
    cmds: Vec<Cmd>,
    /// Hora do sol com time_of_day (visual.rs); None = a cena nao tem.
    pub hour: Option<f32>,
    /// Scale the game's camera is drawn at (render_scale.rs); None = full.
    pub render_scale: Option<f32>,
    /// Frames drawn per second now, and the most the game asked for, 0 = the program's own (frame_rate.rs).
    pub fps: f32,
    max_fps: u32,
    next_scene: Option<String>,
    pub logs: Vec<String>,
    pub errors: Vec<String>,
    pub sounds: Vec<String>,
    /// Sons tocados sem caixa de som (`forja run`): segundos de video, arquivo, volume e se repete. O video usa.
    pub sound_log: Vec<(f32, String, f32, bool)>,
    /// Volume de cada canal de som que o script pediu; sem o canal = 1.
    pub volumes: BTreeMap<String, f32>,
    voices: i64,
    /// Quem chegou (true) ou ficou sem caminho (false).
    pub reached: Vec<(String, bool)>,
    /// Quem esta preso ha tempo demais numa rede de caminhos, e em quem.
    pub blocked: Vec<(String, String)>,
    /// Redes de caminhos da cena, prontas para consultar.
    pub nets: HashMap<String, Arc<paths::Net>>,
    /// Objetos guardados por molde, para o proximo take.
    pub pool: HashMap<String, Vec<String>>,
    pub maps: BTreeMap<String, tilemap::Live>,
    /// Relevo de cada terreno, para terrain_height.
    pub grounds: HashMap<String, Arc<crate::terrain::Surface>>,
    /// Animacoes que terminaram: objeto e nome.
    pub ended: Vec<(String, String)>,
    /// Eventos do animator que tocaram: objeto e nome (a funcao do script com esse nome, ou on_animation_event).
    pub anim_events: Vec<(String, String)>,
    /// Animacoes (tween) que terminaram: objeto e nome; None = a linha do tempo dele.
    pub tween_ended: Vec<(String, Option<String>)>,
    pub contacts: usize,
    /// Particulas vivas de cada objeto (o emissor dele e os emit(id, estilo) que ele soltou).
    pub particles: HashMap<String, u32>,
    pub bot_axes: BTreeMap<String, Vec2>,
    pub bot_held: BTreeSet<String>,
    /// Regioes que entraram (true) e sairam (false) da cena: todos os scripts recebem on_region (region.rs).
    pub regions: Vec<(String, bool)>,
    /// Objetos longe da camera que dormem: sem on_update nem chamadas marcadas ate acordar (region.rs).
    pub asleep: HashSet<String>,
    /// Textos de `idiomas/*.json` e o idioma em uso. `lang_gen` sobe a cada troca: quem mostra `@chave` redesenha.
    pub langs: core::lang::Langs,
    pub lang: String,
    pub hardware: crate::hardware::Hardware,
    pub lang_gen: u64,
    /// Estado da camera de cinema, para camera_info().
    pub cam: rig::Info,
    /// HTTP e WebSocket (net.rs).
    pub net: net::Net,
    /// Multiplayer room as scripts see it (sync.rs).
    pub room: crate::sync::Mirror,
    /// Vibrar, galeria, compartilhar e servicos nativos (device.rs).
    pub device: crate::device::Device,
    /// Anuncios, compras, login e o resto dos servicos do celular (services.rs).
    pub svc: crate::services::State,
    /// Pacotes extras de arquivos (packs.rs): pack_load, pack_unload e on_pack.
    pub packs: crate::packs::Packs,
    /// Arquivos de data/ (data.rs).
    pub data: data::Store,
    /// Relogio de mentira do `forja run` (segundos desde 1970); None = o do aparelho.
    pub clock: Option<i64>,
    /// Segundos de jogo desde que abriu, sem voltar a zero na troca de cena.
    uptime: f64,
    /// Fotos da tela tiradas sem nome, para numerar as proximas.
    shots: u32,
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
    /// The object as the scripts see it. It is read from the game when someone asks for it, once in each step: an object that moves
    /// costs nothing when no script looks at it. While the scripts of a step run the game does not change, so it does not matter
    /// when that is.
    fn obj(&mut self, id: &str) -> R<&mut State> {
        let Some(o) = self.objs.get_mut(id) else { return Err(no_object(id)) };
        if o.read != self.step && let Some(e) = o.entity && ray::with_world(|w| o.update(w, e)).is_some() {
            o.read = self.step;
            if self.asked != 0 && !std::mem::replace(&mut o.moved, true) { self.moved.push(e); }
        }
        Ok(o)
    }
    /// For an order, that only needs the object to be there.
    fn known(&self, id: &str) -> R<()> { if self.objs.contains_key(id) { Ok(()) } else { Err(no_object(id)) } }
    /// Puts every object where it is now. Only the ones that moved since the last time are read.
    fn everyone(&mut self) {
        let Shared { objs, moved: list, step, asked, .. } = self;
        if asked == step { return; }
        ray::with_world(|w| {
            let mut st = w.resource::<Places>().0.lock().unwrap();
            let Ok((moved, kids, ids)) = st.get(w) else { return };
            // What a script changed in this step stays.
            let now = |o: &mut State| { o.moved = false; if let Some(e) = o.entity && o.read != *step { o.place(w, e); } };
            if std::mem::replace(asked, *step) == 0 { list.clear(); objs.values_mut().for_each(now); return; }
            let mut read = |e: Entity| if let Ok(o) = ids.get(e) && let Some(o) = objs.get_mut(&o.def.id) && o.entity == Some(e) { now(o); };
            for e in list.drain(..).chain(&moved) { read(e); kids.iter_descendants(e).for_each(&mut read); }
        });
    }
    fn drop_obj(&mut self, id: &str) -> bool {
        let Some(o) = self.objs.remove(id) else { return false };
        for t in &o.tags { if let Some(v) = self.tagged.get_mut(t) { v.remove(id); } }
        true
    }
    /// Removes an object the way destroy does (sync.rs, when its owner removed it in another device).
    pub(crate) fn remove(&mut self, id: &str) { if self.drop_obj(id) { self.cmds.push(Cmd::Destroy(id.into())); } }
    /// A copy made by another player (net_spawn there): scripts see it like one made with create.
    pub(crate) fn adopt(&mut self, id: &str, at: Vec3) { self.objs.entry(id.into()).or_insert(State { pos: at, scale: Vec3::ONE, ..default() }); }
    fn net(&self, id: &str) -> R<Arc<paths::Net>> { self.nets.get(id).cloned().ok_or_else(|| format!("'{id}' is not an object with path_graph").into()) }
    /// Nome para uma copia nova deste molde, e o da proxima copia guardada.
    pub fn name(&mut self, t: &str) -> String { self.next += 1; format!("{t}#{}", self.next) }
    pub fn pooled(&mut self, t: &str) -> Option<String> { self.pool.get_mut(t)?.pop() }
    /// What create and take copy: the prefab file `t` (read once), else the scene template `t` (None).
    fn source(&mut self, t: &str) -> Result<Option<Arc<Vec<core::GameObject>>>, String> {
        if let Some(p) = self.prefabs.get(t) { return Ok(Some(p.clone())); }
        let not_here = || format!("there is no prefab '{t}' and no template '{t}' in the scene");
        if !self.no_prefab.contains(t) && let Some(read) = self.prefab_read.clone().filter(|_| core::data::name_ok(t)) {
            let mut p = core::prefab::Prefabs::from_fn(|n| {
                let b = read(n)?;
                serde_json::from_slice(&b).map_err(|e| format!("{}/{n}{}: {e}", core::prefab::DIR, core::prefab::EXT))
            });
            match p.get(t) {
                Ok(objs) => { let a = Arc::new((*objs).clone()); self.prefabs.insert(t.into(), a.clone()); return Ok(Some(a)); }
                // Only "this file does not exist" falls back to the template; a broken file is an error to fix.
                Err(e) if e.starts_with(&format!("prefab '{t}' not found")) => { self.no_prefab.insert(t.into()); }
                Err(e) => return Err(e),
            }
        }
        if self.templates.contains(t) { Ok(None) } else { Err(not_here()) }
    }
    fn travel(&mut self, id: &str, net: &str, to: paths::To, speed: Option<f32>) -> R<()> {
        self.net(net)?;
        self.obj(id)?.going = Some(true);
        if speed.is_some_and(|v| v.is_nan() || v <= 0.0) { return Err("speed must be above zero; to stop, use stop(id)".into()); }
        self.cmds.push(Cmd::Travel(id.into(), net.into(), to, speed));
        Ok(())
    }
    fn map(&mut self, id: &str) -> R<&mut tilemap::Live> { self.known(id)?; self.maps.get_mut(id).ok_or_else(|| format!("'{id}' has no tilemap").into()) }
    fn go(&mut self, id: &str, g: nav::Goal, speed: Option<f32>) -> R<()> {
        let o = self.obj(id)?;
        if !o.walks {
            let g = match g { nav::Goal::Point(p) => life::Goal::Point(p), nav::Goal::Object(id) => life::Goal::Chase(id, None) };
            return self.ride(id, g, speed);
        }
        o.going = Some(true);
        self.cmds.push(Cmd::Go(id.into(), g, speed));
        Ok(())
    }
    /// Pedido de movimento para qualquer objeto: o motor escolhe dirigir, andar ou voar.
    fn ride(&mut self, id: &str, g: life::Goal, speed: Option<f32>) -> R<()> {
        self.obj(id)?.going = Some(true);
        if speed.is_some_and(|v| v.is_nan() || v <= 0.0) { return Err("speed must be above zero; to stop, use stop(id)".into()); }
        self.cmds.push(Cmd::Live(id.into(), g, speed));
        Ok(())
    }
    fn tween(&mut self, id: &str, p: Play) -> R<()> { self.known(id)?; self.cmds.push(Cmd::Tween(id.into(), Box::new(p))); Ok(()) }
    fn animate(&mut self, id: &str, name: &str, fade: f32, once: bool) -> R<()> {
        let o = self.obj(id)?;
        if o.anim.is_none() { return Err(format!("'{id}' has no model or sprite to animate").into()); }
        o.anim = Some(name.into());
        self.cmds.push(Cmd::Anim(id.into(), name.into(), fade, once));
        Ok(())
    }
    /// Lista de chamadas do script atual, depois de conferir que a funcao existe nele.
    /// Objeto cujo script esta rodando: ele recebe on_http e on_ws.
    fn owner(&self) -> R<String> { self.current.as_ref().map(|c| c.0.clone()).ok_or_else(|| "the network only works inside a script".into()) }
    fn timers(&mut self, f: &str) -> R<&mut Vec<Timer>> {
        let Some((id, ast)) = &self.current else { return Err("after and every only work inside a script".into()) };
        if !ast.has(f, 0) { return Err(format!("this script has no function '{f}' without parameters").into()); }
        let v = self.timers.entry(id.clone()).or_default();
        if v.len() >= 100 { return Err("more than 100 calls scheduled on the same object; after inside on_update schedules a new one every step".into()); }
        Ok(v)
    }
    /// Texto de tela: `@chave` vira o texto no idioma atual; o resto fica como esta.
    pub fn text(&self, s: &str) -> String {
        match core::lang::key_of(s) { Some(k) => self.langs.text(&self.lang, k, &Default::default()), None => s.into() }
    }
    fn set_language(&mut self, code: &str) -> R<()> {
        if !self.langs.tables.contains_key(code) {
            return Err(format!("the game has no language '{code}'; it has: {}. Create languages/{code}.json", self.langs.codes().join(", ")).into());
        }
        if self.lang != code { self.lang = code.into(); self.lang_gen += 1; }
        self.saves.insert(SAVED_LANG.into(), code.into());
        self.saves_dirty = true;
        Ok(())
    }
    /// Segundos desde 1970 (UTC): o relogio do aparelho, ou o do plano do `forja run` andando com o jogo.
    fn now(&self) -> i64 { self.clock.map_or_else(data::system_now, |c| c + self.uptime as i64) }
    /// Parte do modelo vira objeto novo, com os componentes pedidos. Devolve o id dele.
    fn split(&mut self, id: &str, part: &str, comps: Map) -> R<String> {
        self.known(id)?;
        let at = match ray::with_world(|w| ent_of(w, id).map(|e| parts::rest(w, e, part).map(|p| joint::pose(w, e) * p))).flatten() {
            Some(Err(m)) => return Err(m.into()),
            None => return Err(format!("'{id}' was just created: use split_part in the next step").into()),
            Some(Ok(t)) => t,
        };
        let name = format!("{id}/{part}");
        if self.objs.contains_key(&name) { return Err(format!("part '{part}' of '{id}' is already the object '{name}'").into()); }
        let mut v: serde_json::Value = rhai::serde::from_dynamic(&comps.into()).map_err(|e| e.to_string())?;
        v["model_part"] = serde_json::json!({"of": id, "part": part});
        let components: core::Components = serde_json::from_value(v).map_err(|e| format!("split_part: {e}"))?;
        let o = core::GameObject { id: name.clone(), parent: None, active: true, tags: vec![], position: at.translation.into(), rotation: live::degrees(at.rotation).into(), scale: at.scale.into(), fixed: false, cast_shadows: true, render_layer: 0, components, prefab: None, overrides: Default::default() };
        self.objs.insert(name.clone(), State { pos: at.translation, rot: live::degrees(at.rotation), scale: at.scale, ..default() });
        self.cmds.push(Cmd::Split(Box::new(o)));
        Ok(name)
    }
    /// Numero novo para um som.
    pub fn voice(&mut self) -> i64 { self.voices += 1; self.voices }
    /// Guarda `name: v` dentro do progresso salvo `key`.
    pub fn remember(&mut self, key: &str, name: &str, v: f32) {
        let m = self.saves.entry(key.into()).or_insert_with(|| serde_json::json!({}));
        if let Some(m) = m.as_object_mut() { m.insert(name.into(), v.into()); self.saves_dirty = true; }
    }
    fn set_volume(&mut self, channel: &str, v: &Dynamic, secs: Option<&Dynamic>) -> R<()> {
        let (c, v) = (sound::channel_name(channel), num(v)?.clamp(0.0, 1.0));
        let secs = secs.map(num).transpose()?;
        if self.volumes.insert(c.clone(), v) != Some(v) || secs.is_none() { self.cmds.push(Cmd::Channel(c, v, secs)); }
        Ok(())
    }
    fn sound_of(&mut self, v: &Dynamic) -> R<Voice> {
        if let Ok(i) = v.as_int() { return Ok(Voice::Id(i)); }
        let Ok(id) = v.clone().into_string() else { return Err(format!("expected the number play_sound returns or the id of an object with audio, got {v}").into()) };
        self.known(&id)?;
        Ok(Voice::Object(id))
    }
    fn play(&mut self, path: &str, opts: &Map) -> R<i64> {
        let (spec, place) = sound_spec(path, opts, false)?;
        if let Place::Object(id) = &place { self.known(id)?; }
        let id = self.voice();
        self.cmds.push(Cmd::Sound(id, Box::new(spec), place));
        Ok(id)
    }
    /// add_decal: checks everything here, so the error points at the script line.
    fn decal(&mut self, image: &str, at: Vec3, opts: &Map) -> R<()> {
        let (mut size, mut angle, mut color, mut opacity, mut max) = (Vec3::ONE, 0.0, "#ffffff".to_string(), 1.0, core::decal::MAX_DEFAULT);
        for (k, v) in opts {
            match k.as_str() {
                "size" => size = match v.read_lock::<Array>() {
                    Some(a) if a.len() == 3 => Vec3::new(num(&a[0])?, num(&a[1])?, num(&a[2])?),
                    Some(_) => return Err("size is a number or [width, reach, length]".into()),
                    None => Vec3::splat(num(v)?),
                },
                "angle" => angle = num(v)?,
                "color" => { color = v.to_string(); if core::parse_color(&color).is_none() { return Err(format!("invalid color '{color}', use #rrggbb").into()); } }
                "opacity" => opacity = num(v)?.clamp(0.0, 1.0),
                "max" => max = num(v)?.max(1.0) as u32,
                _ => return Err(format!("option '{k}' doesn't exist; use size, angle, color, opacity and max").into()),
            }
        }
        if size.min_element() <= 0.0 { return Err("size must be greater than 0".into()); }
        // The file is looked up once per image (project folder or the phone's game files).
        if !self.decal_images.contains(image) {
            let found = core::ops::inside(std::path::Path::new("/"), image).is_ok() && ray::with_world(|w| game_file_exists(w, image)).unwrap_or(true);
            if !found { return Err(format!("image '{image}' isn't in the project").into()); }
            self.decal_images.insert(image.into());
        }
        let l = spawn::color(&color).to_linear();
        self.cmds.push(Cmd::Decal(Box::new(crate::decal::Request { image: image.into(), at, rotation: Quat::from_rotation_y(angle.to_radians()), size, color: [l.red, l.green, l.blue, l.alpha * opacity], max })));
        Ok(())
    }
    pub fn error(&mut self, m: String) { if !self.errors.contains(&m) && self.errors.len() < 100 { bevy::log::error!("{m}"); self.errors.push(m); } }
}

/// Script compilado e os nomes das funcoes dele: perguntar ao Rhai a cada chamada monta a lista inteira de novo.
pub struct Code {
    ast: AST,
    fns: HashMap<String, Vec<usize>>,
    /// What the calls of this script found out about its functions and the ones of its modules, for the next call. Without it,
    /// each call of each frame looks all of them up again.
    found: Mutex<rhai::Caches>,
}
impl Code {
    fn new(ast: AST) -> Arc<Self> {
        let mut fns: HashMap<String, Vec<usize>> = default();
        for f in ast.iter_functions() { fns.entry(f.name.into()).or_default().push(f.params.len()); }
        Arc::new(Self { ast, fns, found: default() })
    }
    fn has(&self, name: &str, args: usize) -> bool { self.fns.get(name).is_some_and(|v| v.contains(&args)) }
}

struct Inst { id: String, path: String, ast: Arc<Code>, this: Dynamic, started: bool }
#[derive(Resource)]
pub struct Scripts { engine: Arc<Engine>, pub shared: Arc<Mutex<Shared>>, list: Vec<Inst>, asts: HashMap<String, Arc<Code>>, modules: crate::modules::Resolver }
impl Scripts {
    /// Where `import` finds modules (modules.rs).
    pub fn modules(&self) -> &crate::modules::Resolver { &self.modules }
}
#[derive(Resource, Default)]
struct Contacts(Vec<Met>);
/// Two objects that began to touch, and the colliders of each that met (the object's own, or one inside of it).
struct Met { who: [Entity; 2], shapes: [Entity; 2] }

pub fn with<T>(world: &World, f: impl FnOnce(&mut Shared) -> T) -> T { f(&mut world.resource::<Scripts>().shared.lock().unwrap()) }
pub fn error(world: &World, m: String) { with(world, |s| s.error(m)); }
/// A script has an on_start still to run (idle.rs: the first frame of a script is never skipped).
pub fn starting(world: &World) -> bool { world.resource::<Scripts>().list.iter().any(|i| !i.started) }
pub fn take_scene_request(world: &World) -> Option<String> { with(world, |s| s.next_scene.take()) }
pub fn reset(world: &mut World) {
    // Changing scene leaves the multiplayer room, like it closes the WebSockets.
    crate::sync::leave(world);
    with(world, |s| { s.objs.clear(); s.tagged.clear(); s.moved.clear(); s.asked = 0; s.all = true; s.cmds.clear(); s.templates.clear(); s.prefabs.clear(); s.no_prefab.clear(); s.timers.clear(); s.ended.clear(); s.anim_events.clear(); s.tween_ended.clear(); s.maps.clear(); s.grounds.clear(); s.reached.clear(); s.blocked.clear(); s.nets.clear(); s.pool.clear(); s.net.reset(); s.device.reset(); });
    let mut sc = world.resource_mut::<Scripts>();
    sc.list.clear();
    sc.asts.clear();
    world.resource_mut::<Contacts>().0.clear();
    // Decals made by scripts do not carry over to the next round.
    if world.contains_resource::<crate::decal::Decals>() { crate::decal::clear_scripted(world); }
}

/// Zera o jogo inteiro, como se o app abrisse de novo. O progresso gravado fica.
pub fn restart(world: &mut World) {
    with(world, |s| {
        s.vars.clear(); s.logs.clear(); s.errors.clear(); s.time = 0.0; s.next_scene = None; s.max_fps = 0;
        s.svc.outs.clear(); s.svc.unheard = waiting(s);
        (s.svc.pushed, s.svc.server) = (false, false);
    });
    world.insert_resource(frame_rate::MaxFps::default());
    world.insert_resource(Front::default());
}

pub fn plugin(app: &mut App) {
    let shared = Arc::new(Mutex::new(Shared { rng: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1), ..default() }));
    // import finds modules among the game files, not in the folder the process runs in (modules.rs).
    let modules = crate::modules::Resolver::default();
    let mut eng = engine(shared.clone(), &mut vec![]);
    eng.set_module_resolver(modules.clone());
    let places = Places(Mutex::new(bevy::ecs::system::SystemState::new(app.world_mut())));
    app.insert_resource(Scripts { engine: Arc::new(eng), shared, list: vec![], asts: default(), modules })
        .init_resource::<Contacts>().init_resource::<Gone>().insert_resource(places)
        .insert_resource(LiveScripts(Mutex::new(core::live::Hub::global().subscribe("jogo-scripts"))))
        .init_resource::<Front>().add_message::<AppLifecycle>()
        .add_systems(Update, (live_scripts, tell_front.run_if(front)))
        .add_systems(PreUpdate, crate::modules::follow)
        .add_systems(Startup, load_saves)
        .add_systems(FixedUpdate, (contacts, snapshot, run).chain().run_if(running));
}

/// Corpo de http_post: texto vai como texto; mapa ou lista vai como JSON.
fn post_body(v: &Dynamic) -> R<(String, &'static str)> {
    if let Ok(t) = v.clone().into_string() { return Ok((t, "text/plain; charset=utf-8")); }
    if v.is_map() || v.is_array() { let j: serde_json::Value = rhai::serde::from_dynamic(v)?; return Ok((j.to_string(), "application/json")); }
    Err(format!("the http_post body must be text, a map or a list, got {}", v.type_name()).into())
}
fn headers_of(m: Map) -> Vec<(String, String)> { m.into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() }
/// ws_send: texto, mapa ou lista (vira JSON) ou blob (dados binarios).
fn ws_data(v: &Dynamic) -> R<net::Data> {
    if v.is_blob() { return Ok(net::Data::Bytes(v.clone().into_blob()?)); }
    Ok(net::Data::Text(post_body(v).map_err(|_| format!("ws_send needs text, a map, a list or a blob, got {}", v.type_name()))?.0))
}
/// Resposta que e JSON (comeca com { ou [) chega como mapa ou lista; o resto, como texto.
fn json_or_text(t: &str) -> Dynamic {
    let s = t.trim_start();
    if (s.starts_with('{') || s.starts_with('[')) && let Ok(v) = serde_json::from_str::<serde_json::Value>(s) && let Ok(d) = rhai::serde::to_dynamic(&v) { return d; }
    t.into()
}
fn ws_dynamic(d: &net::Data) -> Dynamic {
    match d { net::Data::None => Dynamic::UNIT, net::Data::Text(t) => json_or_text(t), net::Data::Bytes(b) => Dynamic::from_blob(b.clone()) }
}

fn num(v: &Dynamic) -> R<f32> {
    v.as_float().or_else(|_| v.as_int().map(|i| i as f32)).map_err(|t| format!("expected a number, got {t}").into())
}
fn v3(x: &Dynamic, y: &Dynamic, z: &Dynamic) -> R<Vec3> {
    let v = Vec3::new(num(x)?, num(y)?, num(z)?);
    if v.is_finite() { Ok(v) } else { Err("invalid number (infinite or NaN)".into()) }
}
/// Ponto do mundo: [x, y, z] ou #{x, y, z}, como position() devolve.
fn point(v: &Dynamic) -> R<Vec3> {
    if let Some(m) = v.read_lock::<Map>() && let (Some(x), Some(z)) = (m.get("x"), m.get("z")) { return v3(x, m.get("y").unwrap_or(&Dynamic::from(0.0f32)), z); }
    if let Some(a) = v.read_lock::<Array>() && a.len() == 3 { return v3(&a[0], &a[1], &a[2]); }
    Err(format!("expected a point [x, y, z] or position(id), got {v}").into())
}
/// Ponto de uma rede de caminhos: o numero dele ou um lugar do mundo.
fn node(n: &paths::Net, v: &Dynamic) -> R<usize> {
    if let Ok(i) = v.as_int() { return usize::try_from(i).ok().filter(|i| *i < n.points.len()).ok_or_else(|| format!("the network has points 0 to {}, got {i}", n.points.len().saturating_sub(1)).into()); }
    Ok(n.nearest(point(v)?))
}
fn points(a: &Array) -> R<Vec<Vec3>> {
    if a.len() < 2 { return Err("the path needs at least 2 points: [[0, 0, 0], [0, 0, -40]]".into()); }
    if a.len() > 500 { return Err("path with more than 500 points".into()); }
    a.iter().map(point).collect()
}
/// Efeito de particulas pelo nome ou apelido: o arquivo particles/<nome>.particles.json do projeto ou a biblioteca.
fn preset(n: &str) -> R<String> {
    core::particles::find(n).map(|x| x.0).ok_or_else(|| {
        let mut all = core::particles::project_names();
        let lib: Vec<String> = core::particles::library_names().into_iter().map(String::from).filter(|l| !all.contains(l)).collect();
        all.extend(lib);
        format!("particle effect '{n}' isn't in particles/ or in the library; use {}", all.join(", ")).into()
    })
}
/// `layers` das opcoes de um raio: lista de nomes de camada.
fn layers(o: &Map) -> R<Option<Vec<String>>> {
    let Some(v) = o.get("layers") else { return Ok(None) };
    let Some(a) = v.clone().try_cast::<rhai::Array>() else { return Err("layers: a list of layer names, like [\"curb\"]".into()) };
    Ok(Some(a.into_iter().map(|x| x.to_string()).collect()))
}
fn map3(v: Vec3) -> Map { Map::from([("x".into(), v.x.into()), ("y".into(), v.y.into()), ("z".into(), v.z.into())]) }
/// A free finger for the scripts: where it is and where it started, from 0 to 1 of the screen.
#[derive(Clone, Copy)]
struct Finger { id: i64, at: Vec2, start: Vec2 }
fn map2(v: Vec2) -> Map { Map::from([("x".into(), v.x.into()), ("y".into(), v.y.into())]) }

fn hit(h: Option<ray::Hit>) -> Map {
    let mut m = map3(h.as_ref().map_or(Vec3::ZERO, |h| h.at));
    m.insert("hit".into(), h.is_some().into());
    m.insert("id".into(), h.as_ref().map_or(String::new(), |h| h.id.clone()).into());
    m.insert("distance".into(), h.as_ref().map_or(0.0, |h| h.distance).into());
    m.insert("normal".into(), map3(h.map_or(Vec3::ZERO, |h| h.normal)).into());
    m
}

use tween::{Curve, Field, Play, Step, Val};
fn curve(name: &str) -> R<Curve> { Curve::parse(name).ok_or_else(|| format!("curve '{name}' doesn't exist; use {}", Curve::names()).into()) }
fn field_named(name: &str) -> R<Field> { Field::parse(name).ok_or_else(|| format!("field '{name}' doesn't exist; use {}", Field::names()).into()) }
fn ent_of(w: &World, id: &str) -> Option<Entity> { w.resource::<Index>().0.get(id).copied() }
/// Valor no tipo do campo: [x, y, z] ou #{x, y, z} (graus no giro; um numero so na escala), "#rrggbb" ou numero.
fn value(f: Field, v: &Dynamic) -> R<Val> {
    use crate::core::timeline::Kind;
    let vec = || -> R<Vec3> {
        if let Some(m) = v.read_lock::<Map>() {
            let g = |k: &str| m.get(k).map(num).unwrap_or(Ok(0.0));
            return Ok(Vec3::new(g("x")?, g("y")?, g("z")?));
        }
        if let Some(a) = v.read_lock::<Array>() && a.len() == 3 { return v3(&a[0], &a[1], &a[2]); }
        if f == Field::Scale && let Ok(n) = num(v) { return Ok(Vec3::splat(n)); }
        Err(format!("'{}' expects [x, y, z], got {v}", f.name()).into())
    };
    Ok(match (f, f.kind()) {
        (Field::Rotation, _) => Val::Q(spawn::rotation(vec()?.into())),
        (Field::Scale, _) => Val::V(vec()?.max(Vec3::splat(0.001))),
        (_, Kind::Vector) => Val::V(vec()?),
        (_, Kind::Color) => Val::C(v.clone().into_string().ok().and_then(|c| core::parse_color(&c)).ok_or_else(|| format!("invalid color {v}, use \"#rrggbb\""))?.into()),
        (Field::Alpha, _) => Val::F(num(v)?.clamp(0.0, 1.0)),
        _ => Val::F(num(v)?.max(0.0)),
    })
}
/// Opcoes de tween e sequence.
struct Opts { curve: Curve, delay: f32, times: i32, yoyo: bool, name: Option<String> }
impl Opts {
    fn read(m: &Map) -> R<Opts> {
        let mut o = Opts { curve: Curve::Smooth, delay: 0.0, times: 1, yoyo: false, name: None };
        for (k, v) in m {
            match k.as_str() {
                "curve" => o.curve = curve(&v.to_string())?,
                "delay" => o.delay = num(v)?,
                "repeat" => o.times = num(v)? as i32,
                "yoyo" => o.yoyo = v.as_bool().map_err(|_| "yoyo is true or false")?,
                "name" => o.name = Some(v.to_string()),
                _ => return Err(format!("option '{k}' doesn't exist; use curve, delay, repeat, yoyo and name").into()),
            }
        }
        Ok(o)
    }
    fn apply(self, p: Play) -> Play {
        let mut p = p.delay(self.delay).times(self.times).yoyo(self.yoyo);
        if let Some(n) = self.name { p.name = n; }
        p
    }
}
/// Passos de sequence: #{field, to, secs, curve}, #{wait: segundos}, ou uma lista deles andando juntos.
fn steps_of(steps: &Array, c: Curve) -> R<Vec<Vec<Step>>> {
    if steps.len() > 200 { return Err("sequence takes up to 200 steps".into()); }
    let step = |x: &Dynamic| -> R<Step> {
        let Some(m) = x.read_lock::<Map>() else { return Err(format!("each step is #{{field, to, secs}} or #{{wait: seconds}}, got {x}").into()) };
        if let Some(w) = m.get("wait") { return Ok(Step::Wait(num(w)?)); }
        for k in m.keys() { if !["field", "to", "secs", "curve"].contains(&k.as_str()) { return Err(format!("'{k}' doesn't work in a step; use field, to, secs and curve, or wait").into()); } }
        let need = |k: &str| m.get(k).ok_or_else(|| -> Box<EvalAltResult> { format!("the step is missing '{k}'; use #{{field, to, secs}}").into() });
        let f = field_named(&need("field")?.to_string())?;
        let ease = match m.get("curve") { Some(n) => curve(&n.to_string())?, None => c };
        Ok(Step::Go(f, value(f, need("to")?)?, num(need("secs")?)?, ease))
    };
    steps.iter().map(|x| match x.read_lock::<Array>() {
        Some(a) => a.iter().map(step).collect(),
        None => Ok(vec![step(x)?]),
    }).collect()
}

/// Opcoes de play_sound e play_music.
fn sound_spec(path: &str, opts: &Map, music: bool) -> R<(sound::Spec, Place)> {
    let mut s = sound::Spec::new(path);
    let mut at = Place::Everywhere;
    if music { (s.channel, s.looped, s.fade) = ("music".into(), true, 1.0); }
    for (k, v) in opts {
        let yes = |v: &Dynamic| v.as_bool().map_err(|_| format!("{k} is true or false"));
        match k.as_str() {
            "volume" => s.volume = num(v)?.clamp(0.0, 4.0), "pitch" => s.pitch = num(v)?.clamp(0.05, 8.0), "looped" => s.looped = yes(v)?, "bpm" => s.bpm = Some(num(v)?.max(0.0)),
            "secs" => s.fade = num(v)?.max(0.0), "start" => s.start = num(v)?.max(0.0), "channel" => s.channel = sound::channel_name(&v.to_string()), "muffle" => s.muffle = num(v)?.clamp(0.0, 1.0),
            "at" if !music => { at = match v.clone().into_string() { Ok(id) => Place::Object(id), Err(_) => Place::Point(point(v)?) }; if s.far == 0.0 { s.far = 40.0; } }
            "near" if !music => s.near = num(v)?.max(0.0), "far" if !music => s.far = num(v)?.max(0.0), "falloff" if !music => s.falloff = num(v)?.max(0.05), "far_muffle" if !music => s.far_muffle = num(v)?.clamp(0.0, 1.0),
            "doppler" if !music => s.doppler = num(v)?.clamp(0.0, 5.0), "reverb" if !music => s.reverb = Some(num(v)?.clamp(0.0, 1.0)),
            _ if music => return Err(format!("option '{k}' doesn't exist; use secs, volume, pitch, looped, start, bpm, channel and muffle").into()),
            _ => return Err(format!("option '{k}' doesn't exist; use volume, pitch, looped, channel, secs, start, bpm, muffle, at, near, far, falloff, far_muffle, doppler and reverb").into()),
        }
    }
    Ok((s, at))
}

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
    f!("alpha", |s, id: &str| -> f32 { Ok(s.obj(id)?.alpha.unwrap_or(1.0)) });
    f!("set_position", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.obj(id)?.pos = v3(&x, &y, &z)?; s.cmds.push(Cmd::Pos(id.into())); Ok(()) });
    f!("translate", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.obj(id)?.pos += v3(&x, &y, &z)?; s.cmds.push(Cmd::Pos(id.into())); Ok(()) });
    f!("set_rotation", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.obj(id)?.rot = v3(&x, &y, &z)?; s.cmds.push(Cmd::Rot(id.into())); Ok(()) });
    f!("set_scale", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.obj(id)?.scale = v3(&x, &y, &z)?.max(Vec3::splat(0.001)); s.cmds.push(Cmd::Scale(id.into())); Ok(()) });
    f!("set_velocity", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.obj(id)?.vel = v3(&x, &y, &z)?; s.cmds.push(Cmd::Vel(id.into())); Ok(()) });
    f!("set_spin", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.known(id)?; s.cmds.push(Cmd::Spin(id.into(), v3(&x, &y, &z)? * std::f32::consts::PI / 180.0)); Ok(()) });
    // Giro em graus por segundo, nos eixos do mundo (como set_spin).
    f!("set_angular_velocity", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.known(id)?; s.cmds.push(Cmd::Spin(id.into(), v3(&x, &y, &z)? * std::f32::consts::PI / 180.0)); Ok(()) });
    f!("angular_velocity", |s, id: &str| -> Map {
        s.known(id)?;
        // O pedido deste passo vale antes do mundo, como em velocity depois de set_velocity.
        let asked = s.cmds.iter().rev().find_map(|c| match c { Cmd::Spin(x, r) if x == id => Some(*r), _ => None });
        let w = asked.or_else(|| ray::with_world(|w| w.resource::<Index>().0.get(id).and_then(|e| w.get::<AngularVelocity>(*e)).map(|v| v.0)).flatten()).unwrap_or_default();
        Ok(map3(w * 180.0 / std::f32::consts::PI))
    });
    f!("impulse", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.known(id)?; s.cmds.push(Cmd::Impulse(id.into(), v3(&x, &y, &z)?, false)); Ok(()) });
    f!("grounded", |s, id: &str| -> bool {
        // So custa para quem pergunta, e uma vez por passo.
        let step = s.step;
        let o = s.obj(id)?;
        if o.grounded.0 != step { o.grounded = (step, ray::grounded(id)); }
        Ok(o.grounded.1)
    });
    f!("drive", |s, id: &str, throttle: Dynamic, steer: Dynamic, brake: Dynamic| -> () { s.known(id)?; s.cmds.push(Cmd::Drive(id.into(), v3(&throttle, &steer, &brake)?)); Ok(()) });
    // Acerto do carro com o jogo rodando. Confere na hora, para o erro sair na linha certa do script.
    macro_rules! car { ($s:ident, $id:expr, $read:expr) => {{ $s.known($id)?; ray::with_world(|w| ent_of(w, $id).and_then(|e| w.get::<vehicle::Vehicle>(e)).map($read)).flatten().ok_or_else(|| format!("'{}' is not a car: it needs a vehicle with wheels", $id))? }}; }
    f!("set_wheel", |s, id: &str, which: &str, opts: Map| -> () {
        let ids = car!(s, id, |c| c.pick(which).into_iter().map(|i| (i, c.wheel_id(i).to_string())).collect::<Vec<_>>());
        if ids.is_empty() { return Err(format!("'{id}' has no wheel '{which}'; use all, front, rear, left, right or the wheel id").into()); }
        let mut f = vehicle::Fit::default();
        for (k, v) in &opts {
            match k.as_str() {
                "radius" => f.radius = Some(num(v)?), "width" => f.width = Some(num(v)?), "camber" => f.camber = Some(num(v)?),
                "offset" => f.offset = Some(num(v)?), "pressure" => f.pressure = Some(num(v)?), "grip" => f.grip = Some(num(v)?), "brake" => f.brake = Some(num(v)?),
                "suspension_hz" => f.hz = Some(num(v)?), "suspension_damping" => f.damping = Some(num(v)?), "suspension_travel" => f.travel = Some(num(v)?), "steer_angle" => f.turn = Some(num(v)?),
                "drive" => f.drive = Some(v.as_bool().map_err(|_| "drive is true or false")?), "steer" => f.steer = Some(v.as_bool().map_err(|_| "steer is true or false")?),
                "model" => for (_, w) in &ids { s.cmds.push(Cmd::Model(w.clone(), v.to_string())); },
                _ => return Err(format!("option '{k}' doesn't exist; use radius, width, camber, offset, pressure, grip, brake, suspension_hz, suspension_damping, suspension_travel, steer_angle, drive, steer and model").into()),
            }
        }
        s.cmds.push(Cmd::Car(id.into(), Box::new(move |c| for (i, _) in ids { c.fit(i, &f); })));
        Ok(())
    });
    f!("set_vehicle", |s, id: &str, opts: Map| -> () {
        // Sobre o que ja foi pedido neste passo e nos anteriores: cada chamada muda so os campos que traz.
        let mut v = car!(s, id, |c| serde_json::to_value(&c.def).unwrap_or_default());
        if opts.contains_key("wheels") { return Err("wheels change with set_wheel(id, wheel, options)".into()); }
        let patch: serde_json::Value = rhai::serde::from_dynamic(&opts.clone().into()).map_err(|e| e.to_string())?;
        core::ops::merge(&mut v, &patch);
        serde_json::from_value::<core::Vehicle>(v).map_err(|e| format!("set_vehicle: {e}"))?;
        s.cmds.push(Cmd::Car(id.into(), Box::new(move |c| {
            let Ok(mut v) = serde_json::to_value(&c.def) else { return };
            core::ops::merge(&mut v, &patch);
            if let Ok(d) = serde_json::from_value(v) { c.tune(d); }
        })));
        Ok(())
    });
    f!("vehicle_info", |s, id: &str| -> Map {
        let (r, g, d, w, p, t) = car!(s, id, |c| (c.rpm, c.gear, c.slip, c.contacts, c.pressure(), c.throttle));
        Ok(Map::from([("rpm".into(), r.into()), ("gear".into(), (g as rhai::INT).into()), ("slip".into(), d.into()), ("wheels".into(), (w as rhai::INT).into()), ("pressure".into(), p.into()), ("throttle".into(), t.into())]))
    });
    f!("wheel_info", |s, id: &str, which: &str| -> Map {
        let found = car!(s, id, |c| c.pick(which).first().map(|i| c.contact(*i)));
        let Some((c, radius, grip)) = found else { return Err(format!("'{id}' has no wheel '{which}'; use all, front, rear, left, right or the wheel id").into()) };
        let ground = c.ground.and_then(|e| ray::with_world(|w| w.get::<Obj>(e).map(|o| o.def.id.clone())).flatten()).unwrap_or_default();
        let mut m = map3(c.at);
        for (k, v) in [("on_ground", c.ground.is_some().into()), ("ground", ground.into()), ("load", c.load.into()), ("skid", c.skid.into()), ("spin", c.spin.into()), ("radius", radius.into()), ("grip", Dynamic::from(grip))] { m.insert(k.into(), v); }
        Ok(m)
    });
    // Forca continua: chamada a cada passo, soma a mesma aceleracao em qualquer aparelho.
    f!("force", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.known(id)?; s.cmds.push(Cmd::Impulse(id.into(), v3(&x, &y, &z)? / 60.0, true)); Ok(()) });
    f!("force_at", |s, id: &str, at: Dynamic, j: Dynamic| -> () { s.known(id)?; let (p, j) = (point(&at)?, point(&j)?); s.cmds.push(Cmd::ImpulseAt(id.into(), p, j / 60.0, true)); Ok(()) });
    f!("impulse_at", |s, id: &str, at: Dynamic, j: Dynamic| -> () { s.known(id)?; let (p, j) = (point(&at)?, point(&j)?); s.cmds.push(Cmd::ImpulseAt(id.into(), p, j, false)); Ok(()) });
    f!("set_parent", |s, id: &str, to: &str| -> () {
        s.known(id)?;
        if !to.is_empty() { s.known(to)?; }
        let up = |s: &mut Shared, id: &str| ray::with_world(|w| ent_of(w, id).and_then(|e| w.get::<ChildOf>(e)).and_then(|p| w.get::<Obj>(p.parent())).map(|o| o.def.id.clone())).flatten().filter(|i| s.objs.contains_key(i));
        let mut at = Some(to.to_string());
        while let Some(x) = at { if x == id { return Err(format!("'{to}' is inside '{id}'").into()); } at = up(s, &x); }
        s.cmds.push(Cmd::Parent(id.into(), to.into())); Ok(())
    });
    f!("set_physics", |s, id: &str, on: bool| -> () { s.known(id)?; s.cmds.push(Cmd::Physics(id.into(), on)); Ok(()) });
    // Ragdoll and cloth (U7, ragdoll.rs and cloth.rs).
    f!("ragdoll", |s, id: &str, on: bool| -> () {
        s.known(id)?; let id = id.to_string();
        s.cmds.push(Cmd::Ui(Box::new(move |w| if let Err(e) = crate::ragdoll::set(w, &id, on) { error(w, e); }))); Ok(())
    });
    f!("ragdoll_hit", |s, id: &str, part: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () {
        s.known(id)?; let (id, part, j) = (id.to_string(), part.to_string(), v3(&x, &y, &z)?);
        s.cmds.push(Cmd::Ui(Box::new(move |w| if let Err(e) = crate::ragdoll::hit(w, &id, &part, j) { error(w, e); }))); Ok(())
    });
    f!("is_ragdoll", |s, id: &str| -> bool { s.known(id)?; Ok(ray::with_world(|w| crate::ragdoll::is_on(w, id)).unwrap_or(false)) });
    f!("set_cloth_wind", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () {
        s.known(id)?; let (id, v) = (id.to_string(), v3(&x, &y, &z)?);
        s.cmds.push(Cmd::Ui(Box::new(move |w| crate::cloth::set_wind(w, &id, v)))); Ok(())
    });
    f!("cloth_pin", |s, id: &str, on: bool| -> () { s.known(id)?; let id = id.to_string(); s.cmds.push(Cmd::Ui(Box::new(move |w| crate::cloth::pin(w, &id, on)))); Ok(()) });
    f!("set_part", |s, id: &str, part: &str, opts: Map| -> () {
        s.known(id)?;
        let mut p = parts::Pose::default();
        for (k, v) in &opts {
            match k.as_str() {
                "rotation" => p.rotation = Some(spawn::rotation(point(v)?.into())), "position" => p.position = Some(point(v)?),
                "scale" => p.scale = Some(num(v).map(Vec3::splat).or_else(|_| point(v))?), "secs" => p.secs = num(v)?.max(0.0),
                "visible" => p.visible = Some(v.as_bool().map_err(|_| "visible is true or false")?),
                _ => return Err(format!("option '{k}' doesn't exist; use rotation, position, scale, visible and secs").into()),
            }
        }
        s.cmds.push(Cmd::Part(id.into(), part.into(), p)); Ok(())
    });
    f!("set_model", |s, id: &str, path: &str| -> () {
        s.known(id)?;
        if !path.ends_with(".glb") && !path.ends_with(".gltf") { return Err(format!("set_model expects a .glb from the project, got '{path}'").into()); }
        s.cmds.push(Cmd::Model(id.into(), path.into())); Ok(())
    });
    f!("drive_to", |s, id: &str, to: Dynamic| -> () { s.ride(id, life::Goal::Point(point(&to)?), None) });
    f!("drive_to", |s, id: &str, to: Dynamic, speed: Dynamic| -> () { s.ride(id, life::Goal::Point(point(&to)?), Some(num(&speed)?)) });
    f!("drive_path", |s, id: &str, path: Array| -> () { s.ride(id, life::Goal::Path(points(&path)?), None) });
    f!("drive_path", |s, id: &str, path: Array, speed: Dynamic| -> () { s.ride(id, life::Goal::Path(points(&path)?), Some(num(&speed)?)) });
    f!("go_path", |s, id: &str, path: Array| -> () { s.ride(id, life::Goal::Path(points(&path)?), None) });
    f!("go_path", |s, id: &str, path: Array, speed: Dynamic| -> () { s.ride(id, life::Goal::Path(points(&path)?), Some(num(&speed)?)) });
    f!("chase", |s, id: &str, to: &str| -> () { s.known(to)?; s.ride(id, life::Goal::Chase(to.into(), None), None) });
    f!("chase", |s, id: &str, to: &str, gap: Dynamic| -> () { s.known(to)?; s.ride(id, life::Goal::Chase(to.into(), Some(num(&gap)?)), None) });
    f!("chase", |s, id: &str, to: &str, gap: Dynamic, speed: Dynamic| -> () { s.known(to)?; s.ride(id, life::Goal::Chase(to.into(), Some(num(&gap)?)), Some(num(&speed)?)) });
    f!("flee", |s, id: &str, from: &str| -> () { s.known(from)?; s.ride(id, life::Goal::Flee(from.into()), None) });
    f!("flee", |s, id: &str, from: &str, speed: Dynamic| -> () { s.known(from)?; s.ride(id, life::Goal::Flee(from.into()), Some(num(&speed)?)) });
    f!("wander", |s, id: &str, r: Dynamic| -> () { s.ride(id, life::Goal::Wander(num(&r)?.max(0.1)), None) });
    f!("wander", |s, id: &str, r: Dynamic, speed: Dynamic| -> () { s.ride(id, life::Goal::Wander(num(&r)?.max(0.1)), Some(num(&speed)?)) });
    f!("roam", |s, id: &str, net: &str| -> () { s.travel(id, net, paths::To::Roam, None) });
    f!("roam", |s, id: &str, net: &str, speed: Dynamic| -> () { s.travel(id, net, paths::To::Roam, Some(num(&speed)?)) });
    f!("travel", |s, id: &str, net: &str, to: Dynamic| -> () { let p = node(&*s.net(net)?, &to)?; s.travel(id, net, paths::To::Point(p), None) });
    f!("travel", |s, id: &str, net: &str, to: Dynamic, speed: Dynamic| -> () { let p = node(&*s.net(net)?, &to)?; s.travel(id, net, paths::To::Point(p), Some(num(&speed)?)) });
    f!("hold_path", |s, net: &str, a: i64, b: i64, on: bool| -> () {
        let n = s.net(net)?;
        let (a, b) = (node(&n, &a.into())?, node(&n, &b.into())?);
        if !n.out[a].iter().any(|e| n.edges[*e].b == b) { return Err(format!("'{net}' has no link from {a} to {b}").into()); }
        s.cmds.push(Cmd::Hold(net.into(), a, b, on));
        Ok(())
    });
    f!("find_path", |s, net: &str, a: i64, b: i64| -> Array { let n = s.net(net)?; Ok(n.find(node(&n, &a.into())?, node(&n, &b.into())?).into_iter().map(|i| (i as i64).into()).collect()) });
    f!("path_point", |s, net: &str, i: i64| -> Map { let n = s.net(net)?; Ok(map3(n.points[node(&n, &i.into())?])) });
    f!("nearest_path_point", |s, net: &str, p: Dynamic| -> i64 { Ok(s.net(net)?.nearest(point(&p)?) as i64) });
    f!("path_links", |s, net: &str, i: i64| -> Array { let n = s.net(net)?; Ok(n.out[node(&n, &i.into())?].iter().map(|e| (n.edges[*e].b as i64).into()).collect()) });
    f!("set_crowd", |s, id: &str, n: i64| -> () { s.known(id)?; s.cmds.push(Cmd::Crowd(id.into(), n.clamp(0, 2000) as usize)); Ok(()) });
    f!("attach", |s, id: &str, to: &str| -> () { s.known(id)?; s.known(to)?; s.cmds.push(Cmd::Attach(id.into(), to.into())); Ok(()) });
    f!("attach", |s, id: &str, to: &str, opts: Map| -> () {
        s.known(id)?;
        if !to.is_empty() { s.known(to)?; }
        if id == to { return Err("the joint needs two different objects; \"\" holds it to the world".into()); }
        for x in [id, to] { if !x.is_empty() && !ray::with_world(|w| ent_of(w, x).is_none_or(|e| w.get::<RigidBody>(e).is_some())).unwrap_or(true) { return Err(format!("'{x}' has no rigidbody: the joint needs one on both sides").into()); } }
        let mut v: serde_json::Value = rhai::serde::from_dynamic(&opts.into()).map_err(|e| e.to_string())?;
        v.as_object_mut().expect("came from a map").entry("kind").or_insert("fixed".into());
        let mut j: core::Joint = serde_json::from_value(v).map_err(|e| format!("attach: {e}"))?;
        j.to = (!to.is_empty()).then(|| to.to_string());
        s.cmds.push(Cmd::Joint(id.into(), Box::new(j))); Ok(())
    });
    f!("split_part", |s, id: &str, part: &str| -> String { s.split(id, part, Map::new()) });
    f!("split_part", |s, id: &str, part: &str, comps: Map| -> String { s.split(id, part, comps) });
    f!("detach", |s, id: &str| -> () { s.known(id)?; s.cmds.push(Cmd::Detach(id.into())); Ok(()) });
    f!("set_motor", |s, id: &str, v: Dynamic| -> () { s.known(id)?; s.cmds.push(Cmd::Motor(id.into(), num(&v)?)); Ok(()) });
    f!("set_ride_height", |s, id: &str, h: Dynamic| -> () { s.known(id)?; s.cmds.push(Cmd::RideHeight(id.into(), num(&h)?)); Ok(()) });
    f!("speed", |s, id: &str| -> f32 { let o = s.obj(id)?; Ok(o.vel.dot(spawn::rotation(o.rot.into()) * Vec3::NEG_Z)) });
    f!("world_position", |s, id: &str| -> Map { Ok(map3(s.obj(id)?.at())) });
    f!("forward", |s, id: &str| -> Map { Ok(map3(s.obj(id)?.facing())) });
    f!("look_at", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () {
        let o = s.obj(id)?;
        let d = o.parent.map_or(Quat::IDENTITY, |p| p.rotation.inverse()) * (v3(&x, &y, &z)? - o.at());
        if d.length() > 1e-4 {
            o.rot = Vec3::new(d.y.atan2(d.xz().length()), if d.xz().length() > 1e-4 { (-d.x).atan2(-d.z) } else { o.rot.y.to_radians() }, 0.0) * 180.0 / std::f32::consts::PI;
            s.cmds.push(Cmd::Rot(id.into()));
        }
        Ok(())
    });
    f!("raycast", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic, max: Dynamic| -> Map { let from = s.obj(id)?.at(); Ok(hit(ray::cast(from, v3(&x, &y, &z)?, num(&max)?, id))) });
    f!("raycast_from", |_s, x: Dynamic, y: Dynamic, z: Dynamic, dx: Dynamic, dy: Dynamic, dz: Dynamic, max: Dynamic| -> Map { Ok(hit(ray::cast(v3(&x, &y, &z)?, v3(&dx, &dy, &dz)?, num(&max)?, ""))) });
    // Com #{layers: ["curb", "default"]}: so essas camadas de colisao (collider.layer).
    f!("raycast", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic, max: Dynamic, opts: Map| -> Map { let from = s.obj(id)?.at(); Ok(hit(ray::cast_in(from, v3(&x, &y, &z)?, num(&max)?, id, layers(&opts)?.as_deref()))) });
    f!("raycast_from", |_s, x: Dynamic, y: Dynamic, z: Dynamic, dx: Dynamic, dy: Dynamic, dz: Dynamic, max: Dynamic, opts: Map| -> Map { Ok(hit(ray::cast_in(v3(&x, &y, &z)?, v3(&dx, &dy, &dz)?, num(&max)?, "", layers(&opts)?.as_deref()))) });
    f!("sees", |s, a: &str, b: &str| -> bool {
        let (p, q) = (s.obj(a)?.at(), s.obj(b)?.at());
        Ok(ray::cast(p, q - p, p.distance(q), a).is_none_or(|h| ray::inside(&h.id, b)))
    });
    f!("nearby", |s, id: &str, max: Dynamic| -> Array {
        let (p, max) = (s.obj(id)?.at(), num(&max)?);
        s.everyone();
        let mut v: Vec<_> = s.objs.iter().filter(|(k, _)| *k != id).map(|(k, o)| (o.at().distance(p), k)).filter(|(d, _)| *d <= max).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(b.1)));
        Ok(v.into_iter().map(|(_, k)| k.clone().into()).collect())
    });
    f!("after", |s, secs: Dynamic, f: &str| -> () { let left = num(&secs)?; s.timers(f)?.push(Timer { f: f.into(), left, every: None }); Ok(()) });
    f!("every", |s, secs: Dynamic, f: &str| -> () {
        let secs = num(&secs)?;
        if secs <= 0.0 || secs.is_nan() { return Err("every needs a time above zero".into()); }
        let v = s.timers(f)?;
        // Repetir o mesmo pedido nao reinicia a contagem, para poder ficar em on_update.
        if v.iter().any(|t| t.f == f && t.every == Some(secs)) { return Ok(()); }
        v.retain(|t| t.f != f || t.every.is_none());
        v.push(Timer { f: f.into(), left: secs, every: Some(secs) });
        Ok(())
    });
    f!("cancel", |s, f: &str| -> () { s.timers(f)?.retain(|t| t.f != f); Ok(()) });
    // Animacao: tudo vira um tween::Play (tween.rs); a linha do tempo fica em timeline.rs.
    macro_rules! to { ($name:literal, $f:ident, $val:expr) => {
        f!($name, |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic, secs: Dynamic| -> () { let v: Vec3 = v3(&x, &y, &z)?; s.tween(id, Play::one(Field::$f, $val(v), num(&secs)?, Curve::Smooth)) });
        f!($name, |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic, secs: Dynamic, ease: &str| -> () { let v: Vec3 = v3(&x, &y, &z)?; s.tween(id, Play::one(Field::$f, $val(v), num(&secs)?, curve(ease)?)) });
    }; }
    to!("move_to", Position, Val::V);
    to!("rotate_to", Rotation, |v: Vec3| Val::Q(spawn::rotation(v.into())));
    to!("scale_to", Scale, |v: Vec3| Val::V(v.max(Vec3::splat(0.001))));
    macro_rules! one { ($name:literal, $f:ident, $p:ident) => {
        f!($name, |s, id: &str, $p: Dynamic, secs: Dynamic| -> () { s.tween(id, Play::one(Field::$f, value(Field::$f, &$p)?, num(&secs)?, Curve::Smooth)) });
        f!($name, |s, id: &str, $p: Dynamic, secs: Dynamic, ease: &str| -> () { s.tween(id, Play::one(Field::$f, value(Field::$f, &$p)?, num(&secs)?, curve(ease)?)) });
    }; }
    one!("fade_to", Alpha, alpha);
    one!("color_to", Color, color);
    one!("light_to", Intensity, intensity);
    f!("tween", |s, id: &str, field: &str, v: Dynamic, secs: Dynamic| -> () { let f = field_named(field)?; s.tween(id, Play::one(f, value(f, &v)?, num(&secs)?, Curve::Smooth)) });
    f!("tween", |s, id: &str, field: &str, v: Dynamic, secs: Dynamic, opts: Map| -> () {
        let (f, o) = (field_named(field)?, Opts::read(&opts)?);
        let c = o.curve;
        s.tween(id, o.apply(Play::one(f, value(f, &v)?, num(&secs)?, c)))
    });
    f!("sequence", |s, id: &str, steps: Array| -> () { s.tween(id, Play::new(steps_of(&steps, Curve::Smooth)?, "sequence")) });
    f!("sequence", |s, id: &str, steps: Array, opts: Map| -> () { let o = Opts::read(&opts)?; let g = steps_of(&steps, o.curve)?; s.tween(id, o.apply(Play::new(g, "sequence"))) });
    f!("tweening", |s, id: &str| -> bool { s.known(id)?; Ok(ray::with_world(|w| ent_of(w, id).is_some_and(|e| tween::busy(w, e) || timeline::playing(w, e))).unwrap_or(false)) });
    f!("color", |s, id: &str| -> String {
        s.known(id)?;
        match ray::with_world(|w| ent_of(w, id).and_then(|e| tween::read(w, e, Field::Color))).flatten() {
            Some(Val::C(c)) => Ok(tween::hex(c)),
            _ => Err(format!("'{id}' has no color (needs mesh, sprite, light or a screen item with a color)").into()),
        }
    });
    f!("intensity", |s, id: &str| -> f32 {
        s.known(id)?;
        match ray::with_world(|w| ent_of(w, id).and_then(|e| tween::read(w, e, Field::Intensity))).flatten() {
            Some(Val::F(i)) => Ok(i),
            _ => Err(format!("'{id}' has no light").into()),
        }
    });
    f!("play_timeline", |s, id: &str| -> () {
        s.known(id)?;
        if ray::with_world(|w| ent_of(w, id).is_some_and(|e| w.get::<timeline::Player>(e).is_some())) == Some(false) { return Err(format!("'{id}' has no timeline").into()); }
        s.cmds.push(Cmd::Timeline(id.into(), true));
        Ok(())
    });
    f!("stop_timeline", |s, id: &str| -> () { s.known(id)?; s.cmds.push(Cmd::Timeline(id.into(), false)); Ok(()) });
    f!("go_to", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.go(id, nav::Goal::Point(v3(&x, &y, &z)?), None) });
    f!("go_to", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic, speed: Dynamic| -> () { s.go(id, nav::Goal::Point(v3(&x, &y, &z)?), Some(num(&speed)?)) });
    f!("follow", |s, id: &str, to: &str| -> () { s.known(to)?; s.go(id, nav::Goal::Object(to.into()), None) });
    f!("follow", |s, id: &str, to: &str, speed: Dynamic| -> () { s.known(to)?; s.go(id, nav::Goal::Object(to.into()), Some(num(&speed)?)) });
    f!("going", |s, id: &str| -> bool { Ok(s.obj(id)?.going == Some(true)) });
    f!("stop", |s, id: &str| -> () { s.known(id)?; s.cmds.push(Cmd::Stop(id.into())); Ok(()) });
    f!("camera_follow", |s, id: &str| -> () { if !id.is_empty() { s.known(id)?; } s.cmds.push(Cmd::Camera(rig::Order::Follow(id.into(), None))); Ok(()) });
    f!("camera_follow", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.known(id)?; let v = v3(&x, &y, &z)?; s.cmds.push(Cmd::Camera(rig::Order::Follow(id.into(), Some(v)))); Ok(()) });
    f!("camera_look_at", |s, id: &str| -> () { if !id.is_empty() { s.known(id)?; } s.cmds.push(Cmd::Camera(rig::Order::Look(id.into()))); Ok(()) });
    f!("shake", |s, force: Dynamic, secs: Dynamic| -> () { let (f, t) = (num(&force)?, num(&secs)?); s.cmds.push(Cmd::Camera(rig::Order::Shake(f.clamp(0.0, 1.0), t.max(0.0)))); Ok(()) });
    f!("camera_zoom", |s, k: Dynamic, secs: Dynamic| -> () {
        let k = num(&k)?;
        if k.is_nan() || k <= 0.0 { return Err("camera_zoom needs a value above zero: 1 = normal, 2 = twice as close".into()); }
        s.cmds.push(Cmd::Camera(rig::Order::Zoom(k, num(&secs)?)));
        Ok(())
    });
    f!("camera_to", |s, id: &str, secs: Dynamic| -> () { s.known(id)?; s.cmds.push(Cmd::Camera(rig::Order::To(id.into(), num(&secs)?, core::curve::Curve::Smooth))); Ok(()) });
    f!("camera_to", |s, id: &str, secs: Dynamic, ease: &str| -> () {
        s.known(id)?;
        let e = core::curve::Curve::parse(ease).ok_or_else(|| format!("curve '{ease}' doesn't exist; use {}", core::curve::Curve::names()))?;
        s.cmds.push(Cmd::Camera(rig::Order::To(id.into(), num(&secs)?, e)));
        Ok(())
    });
    f!("fade_screen", |s, c: &str, a: Dynamic, secs: Dynamic| -> () {
        let Some([r, g, b, _]) = core::parse_color(c) else { return Err(format!("invalid color '{c}', use #rrggbb").into()) };
        s.cmds.push(Cmd::Camera(rig::Order::Fade([r, g, b], num(&a)?, num(&secs)?)));
        Ok(())
    });
    macro_rules! shot { ($s:ident, $id:expr, $kind:expr, $secs:expr, $opts:expr) => {{
        $s.known($id)?;
        let secs = $secs;
        let mut m: Map = $opts;
        // Numero inteiro (to: 9) vale como decimal, tambem dentro de listas (point: [0, 3, 10]).
        fn floats(v: &mut Dynamic) {
            if let Ok(i) = v.as_int() { *v = (i as rhai::FLOAT).into(); }
            else if v.is_array() { let mut a = v.clone().into_array().unwrap_or_default(); a.iter_mut().for_each(floats); *v = a.into(); }
        }
        m.values_mut().for_each(floats);
        m.insert("camera".into(), $kind.into());
        m.insert("target".into(), $id.into());
        m.insert("secs".into(), secs.into());
        m.insert("transition".into(), (if secs > 0.0 { "blend" } else { "cut" }).into());
        let p: core::CameraShot = rhai::serde::from_dynamic(&m.into()).map_err(|e| format!("camera_shot: {e}"))?;
        if !core::SHOT_KINDS.contains(&p.camera.as_str()) { return Err(format!("shot type '{}' doesn't exist; use {}", p.camera, core::SHOT_KINDS.join(", ")).into()); }
        $s.cmds.push(Cmd::Camera(rig::Order::Plan(p)));
        Ok(())
    }}; }
    f!("camera_shot", |s, id: &str, kind: &str| -> () { shot!(s, id, kind, 0.0f32, Map::new()) });
    f!("camera_shot", |s, id: &str, kind: &str, secs: Dynamic| -> () { shot!(s, id, kind, num(&secs)?, Map::new()) });
    f!("camera_shot", |s, id: &str, kind: &str, secs: Dynamic, opts: Map| -> () { shot!(s, id, kind, num(&secs)?, opts) });
    f!("shake", |s, name: &str| -> () {
        if !rig::SHAKES.split(", ").any(|k| k == name) && !["explosão", "explosion", "step", "earthquake", "hit", "crash", "light"].contains(&name) {
            return Err(format!("shake '{name}' doesn't exist; use explosion, step, earthquake, hit or light").into());
        }
        s.cmds.push(Cmd::Camera(rig::Order::ShakeKind(name.into())));
        Ok(())
    });
    f!("hit_stop", |s, secs: Dynamic| -> () { let v = num(&secs)?; s.cmds.push(Cmd::Camera(rig::Order::HitStop(v.clamp(0.0, 1.0)))); Ok(()) });
    f!("camera_director", |s, id: &str| -> () {
        if id.is_empty() { s.cmds.push(Cmd::Camera(rig::Order::Director(None))); return Ok(()); }
        s.known(id)?;
        s.cmds.push(Cmd::Camera(rig::Order::Director(Some(rig::DirectorSpec { target: id.into(), kinds: vec![], min: 2.5, max: 4.5, slow_motion: true, rivals: vec![] }))));
        Ok(())
    });
    f!("camera_director", |s, id: &str, opts: Map| -> () {
        s.known(id)?;
        let num_of = |k: &str, d: f32| -> R<f32> { opts.get(k).map_or(Ok(d), num) };
        let list = |k: &str| -> Vec<String> { opts.get(k).and_then(|v| v.clone().into_array().ok()).map(|a| a.into_iter().map(|x| x.to_string()).collect()).unwrap_or_default() };
        let spec = rig::DirectorSpec { target: id.into(), kinds: list("shots"), min: num_of("min", 2.5)?, max: num_of("max", 4.5)?,
            slow_motion: opts.get("slow_motion").is_none_or(|v| v.as_bool().unwrap_or(true)), rivals: list("rivals") };
        for k in &spec.kinds { if !core::SHOT_KINDS.contains(&k.as_str()) { return Err(format!("shot type '{k}' doesn't exist; use {}", core::SHOT_KINDS.join(", ")).into()); } }
        for r in &spec.rivals { s.known(r)?; }
        s.cmds.push(Cmd::Camera(rig::Order::Director(Some(spec))));
        Ok(())
    });
    f!("camera_focus", |s, id: &str| -> () { if !id.is_empty() { s.known(id)?; } s.cmds.push(Cmd::Camera(rig::Order::Focus(id.into()))); Ok(()) });
    f!("set_time_scale", |s, v: Dynamic| -> () {
        let v = num(&v)?;
        if v.is_nan() || v < 0.0 { return Err("set_time_scale needs 0 or more: 1 = normal, 0.3 = slow motion, 0 = the world pauses".into()); }
        s.cmds.push(Cmd::Camera(rig::Order::TimeScale(v)));
        Ok(())
    });
    f!("play_rail", |s, id: &str| -> () { s.known(id)?; s.cmds.push(Cmd::Camera(rig::Order::Rail(id.into()))); Ok(()) });
    f!("add_decal", |s, image: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () { let p = v3(&x, &y, &z)?; s.decal(image, p, &Map::new()) });
    f!("add_decal", |s, image: &str, x: Dynamic, y: Dynamic, z: Dynamic, opts: Map| -> () { let p = v3(&x, &y, &z)?; s.decal(image, p, &opts) });
    f!("clear_decals", |s| -> () { s.cmds.push(Cmd::ClearDecals); Ok(()) });
    f!("stop_rail", |s| -> () { s.cmds.push(Cmd::Camera(rig::Order::RailStop)); Ok(()) });
    f!("set_lens_shift", |s, id: &str, x: Dynamic, y: Dynamic| -> () { lens_shift(s, id, &x, &y, 0.0) });
    f!("set_lens_shift", |s, id: &str, x: Dynamic, y: Dynamic, secs: Dynamic| -> () { let t = num(&secs)?; lens_shift(s, id, &x, &y, t) });
    f!("camera_priority", |s, id: &str, n: i64| -> () { s.known(id)?; s.cmds.push(Cmd::Camera(rig::Order::Priority(id.into(), n.clamp(i32::MIN as i64, i32::MAX as i64) as i32))); Ok(()) });
    f!("camera_use", |s, id: &str| -> () { if !id.is_empty() { s.known(id)?; } s.cmds.push(Cmd::Camera(rig::Order::Use(id.into(), None))); Ok(()) });
    f!("camera_use", |s, id: &str, secs: Dynamic| -> () { if !id.is_empty() { s.known(id)?; } let t = num(&secs)?; s.cmds.push(Cmd::Camera(rig::Order::Use(id.into(), Some(t.max(0.0))))); Ok(()) });
    f!("shake_at", |s, id: &str, name: &str, radius: Dynamic| -> () {
        s.known(id)?;
        if !rig::SHAKES.split(", ").any(|k| k == name) && !["explosão", "explosion", "step", "earthquake", "hit", "crash", "light"].contains(&name) {
            return Err(format!("shake '{name}' doesn't exist; use explosion, step, earthquake, hit or light").into());
        }
        s.cmds.push(Cmd::Camera(rig::Order::ShakeAt { at: id.into(), shake: rig::Shake::Kind(name.into()), radius: num(&radius)?.max(0.01) }));
        Ok(())
    });
    f!("shake_at", |s, id: &str, force: Dynamic, secs: Dynamic, radius: Dynamic| -> () {
        s.known(id)?;
        let shake = rig::Shake::Force(num(&force)?.clamp(0.0, 1.0), num(&secs)?.max(0.0));
        s.cmds.push(Cmd::Camera(rig::Order::ShakeAt { at: id.into(), shake, radius: num(&radius)?.max(0.01) }));
        Ok(())
    });
    f!("screenshot", |s| -> String { s.shots += 1; let n = format!("captura_{}", s.shots); screenshot(s, &n) });
    f!("screenshot", |s, name: &str| -> String { screenshot(s, name) });
    f!("camera_info", |s| -> Map {
        let c = &s.cam;
        Ok(Map::from([("zoom".into(), (if c.zoom > 0.0 { c.zoom } else { 1.0 }).into()), ("shake".into(), c.shake.into()), ("fade".into(), c.fade.into()),
            ("view".into(), c.view.clone().into()), ("follow".into(), c.follow.clone().into()), ("look".into(), c.look.clone().into()), ("rail".into(), c.rail.clone().into()),
            ("time_scale".into(), (if c.time_scale > 0.0 { c.time_scale } else { 1.0 }).into()), ("director".into(), c.director.into()),
            ("focus".into(), c.focus.into()), ("orbit".into(), c.orbit.into()), ("pulled".into(), c.pulled.into()),
            ("live".into(), c.live.clone().into()), ("see_through".into(), (c.see_through as i64).into()),
            ("lens_shift".into(), Dynamic::from_array(c.lens_shift.iter().map(|v| Dynamic::from_float(*v as rhai::FLOAT)).collect()))]))
    });
    f!("set_visual", |s, name: &str| -> () {
        let p = core::VisualPreset::from_name(name).ok_or_else(|| format!("style '{name}' doesn't exist; use day, sunset, night, retro or neutro"))?;
        s.cmds.push(Cmd::Visual(p));
        Ok(())
    });
    f!("set_time_of_day", |s, h: Dynamic| -> () { let h = num(&h)?; s.hour = Some(h.rem_euclid(24.0)); s.cmds.push(Cmd::Hour(h)); Ok(()) });
    f!("time_of_day", |s| -> f32 { Ok(s.hour.unwrap_or(-1.0)) });
    f!("light_flicker", |s, id: &str, force: Dynamic, speed: Dynamic| -> () { s.known(id)?; let (f, v) = (num(&force)?, num(&speed)?); s.cmds.push(Cmd::Flicker(id.into(), core::Flicker::Torch, f, v)); Ok(()) });
    f!("light_flicker", |s, id: &str, force: Dynamic, speed: Dynamic, kind: &str| -> () {
        s.known(id)?;
        let k = match kind { "tocha" | "torch" => core::Flicker::Torch, "pulsar" | "pulse" => core::Flicker::Pulse, "falhando" | "broken" => core::Flicker::Broken, "giroflex" | "siren" => core::Flicker::Siren,
            _ => return Err(format!("kind '{kind}' doesn't exist; use torch, pulse, broken or siren").into()) };
        let (f, v) = (num(&force)?, num(&speed)?);
        s.cmds.push(Cmd::Flicker(id.into(), k, f, v));
        Ok(())
    });
    f!("set_material", |s, id: &str, part: &str, m: Map| -> () {
        let v: serde_json::Value = rhai::serde::from_dynamic(&Dynamic::from_map(m)).map_err(|e| format!("set_material: {e}"))?;
        s.known(id)?;
        crate::material::merge(&Default::default(), part, Some(&v))?;
        s.cmds.push(Cmd::Material(id.into(), part.into(), Some(v)));
        Ok(())
    });
    f!("reset_material", |s, id: &str, part: &str| -> () { s.known(id)?; s.cmds.push(Cmd::Material(id.into(), part.into(), None)); Ok(()) });
    f!("set_shader_param", |s, id: &str, name: &str, v: Dynamic| -> () {
        let v: serde_json::Value = rhai::serde::from_dynamic(&v).map_err(|e| format!("set_shader_param: {e}"))?;
        s.known(id)?;
        s.cmds.push(Cmd::ShaderParam(id.into(), name.into(), v));
        Ok(())
    });
    f!("set_quality", |s, name: &str| -> () {
        let q = core::Quality::from_name(name).ok_or_else(|| format!("quality '{name}' doesn't exist; use low, medium or high"))?;
        s.opens_with(name);
        s.cmds.push(Cmd::Quality(q));
        Ok(())
    });
    f!("set_render_scale", |s, scale: Dynamic| -> () {
        let v = num(&scale)?;
        if v != 0.0 && !(render_scale::LEAST..=1.0).contains(&v) { return Err(format!("render scale {v} is out of range; use 0.25 to 1 (0.75 = 75% of the screen's resolution), or 0 for the camera's own").into()); }
        s.cmds.push(Cmd::RenderScale(v));
        Ok(())
    });
    f!("render_scale", |s| -> f32 { Ok(s.render_scale.unwrap_or(1.0)) });
    f!("set_max_fps", |s, fps: Dynamic| -> () {
        let (v, r) = (num(&fps)?, frame_rate::RANGE);
        let n = v.round() as u32;
        if v != 0.0 && !(v > 0.0 && r.contains(&n)) { return Err(format!("set_max_fps: {v} is out of range; use {} to {} (30 saves battery, 60 is the usual), or 0 for the engine's own", r.start(), r.end()).into()); }
        s.max_fps = n;
        s.cmds.push(Cmd::Ui(Box::new(move |w| w.insert_resource(frame_rate::MaxFps((n > 0).then_some(n))))));
        Ok(())
    });
    f!("max_fps", |s| -> i64 { Ok(s.max_fps as i64) });
    f!("fps", |s| -> f32 { Ok(s.fps) });
    f!("device_info", |s| -> Map {
        let h = &s.hardware;
        Ok(Map::from([("phone".into(), h.phone().into()), ("platform".into(), h.platform.clone().into()), ("model".into(), h.model.clone().into()), ("api".into(), h.api.clone().into()), ("memory_mb".into(), (h.memory_mb as rhai::INT).into()), ("cores".into(), (h.cores as rhai::INT).into()), ("gpu".into(), h.gpu.clone().into()), ("quality".into(), h.quality().name().into())]))
    });
    f!("exists", |s, id: &str| -> bool { Ok(s.objs.contains_key(id)) });
    f!("has_tag", |s, id: &str, tag: &str| -> bool { Ok(s.objs.get(id).is_some_and(|o| o.tags.iter().any(|t| t == tag))) });
    f!("find_tag", |s, tag: &str| -> Array { Ok(s.tagged.get(tag).into_iter().flatten().map(|k| k.clone().into()).collect()) });
    f!("distance", |s, a: &str, b: &str| -> f32 { let p = s.obj(a)?.at(); Ok(p.distance(s.obj(b)?.at())) });
    f!("destroy", |s, id: &str| -> () { 
        if s.drop_obj(id) { s.cmds.push(Cmd::Destroy(id.into())); }
        // Apagar duas vezes o que ja saiu e normal (duas batidas no mesmo passo); nome que nunca existiu e engano.
        else if !id.contains('#') && !s.templates.contains(id) { return Err(format!("object '{id}' isn't in the scene").into()); }
        Ok(())
    });
    // The prefab file with that name comes first; otherwise the template in the scene (old projects).
    f!("create", |s, t: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> String {
        let pf = s.source(t)?;
        let p = v3(&x, &y, &z)?;
        s.next += 1;
        let id = format!("{t}#{}", s.next);
        s.objs.insert(id.clone(), State { pos: p, scale: Vec3::ONE, ..default() });
        s.cmds.push(match pf { Some(o) => Cmd::Place(core::prefab::place(t, &id, &o), p), None => Cmd::Spawn(t.into(), id.clone(), p) });
        Ok(id)
    });
    f!("take", |s, t: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> String {
        let pf = s.source(t)?;
        let p = v3(&x, &y, &z)?;
        let old = s.pooled(t);
        let id = old.clone().unwrap_or_else(|| s.name(t));
        s.objs.insert(id.clone(), State { pos: p, scale: Vec3::ONE, ..default() });
        s.cmds.push(match (old, pf) {
            (Some(_), _) => Cmd::Take(id.clone(), p),
            (None, Some(o)) => Cmd::Place(core::prefab::place(t, &id, &o), p),
            (None, None) => Cmd::Spawn(t.into(), id.clone(), p),
        });
        Ok(id)
    });
    f!("give_back", |s, id: &str| -> () {
        if !id.contains('#') || id.contains('/') { return Err(format!("'{id}' didn't come from take or create").into()); }
        if s.drop_obj(id) { s.cmds.push(Cmd::Give(id.into())); }
        Ok(())
    });
    f!("set_text", |s, id: &str, v: Dynamic| -> () { s.known(id)?; s.cmds.push(Cmd::Text(id.into(), v.to_string())); Ok(()) });
    f!("set_text", |s, id: &str, key: &str, v: Map| -> () {
        s.known(id)?;
        if core::lang::key_of(key).is_none() { return Err(format!("set_text with values needs a key with @: set_text(\"{id}\", \"@score\", #{{n: 5}}); got '{key}'").into()); }
        s.cmds.push(Cmd::TextKey(id.into(), key.into(), rhai::serde::from_dynamic(&v.into())?)); Ok(())
    });
    f!("set_color", |s, id: &str, c: &str| -> () { s.known(id)?; if core::parse_color(c).is_none() { return Err(format!("invalid color '{c}', use #rrggbb").into()); } s.cmds.push(Cmd::Color(id.into(), c.into())); Ok(()) });
    f!("set_bar", |s, id: &str, v: Dynamic| -> () { s.known(id)?; s.cmds.push(Cmd::Bar(id.into(), num(&v)?)); Ok(()) });
    f!("set_visible", |s, id: &str, v: bool| -> () { s.known(id)?; s.cmds.push(Cmd::Visible(id.into(), v)); Ok(()) });
    f!("set_style", |s, id: &str, estilo: &str| -> () { s.known(id)?; s.cmds.push(Cmd::Style(id.into(), estilo.into())); Ok(()) });
    f!("set_theme", |s, tema: &str| -> () { s.cmds.push(Cmd::Theme(tema.into())); Ok(()) });
    f!("set_enabled", |s, id: &str, ligado: bool| -> () { s.known(id)?; s.cmds.push(Cmd::Enabled(id.into(), ligado)); Ok(()) });
    f!("emit", |s, id: &str, n: i64| -> () { s.known(id)?; s.cmds.push(Cmd::Emit(id.into(), n.clamp(0, 500) as u32)); Ok(()) });
    f!("emit", |s, id: &str, estilo: &str| -> () { s.known(id)?; s.cmds.push(Cmd::Effect(id.into(), preset(estilo)?)); Ok(()) });
    f!("set_emitter", |s, id: &str, estilo: &str| -> () { s.known(id)?; s.cmds.push(Cmd::SetEmitter(id.into(), preset(estilo)?)); Ok(()) });
    f!("emitter_on", |s, id: &str, on: bool| -> () { s.known(id)?; s.cmds.push(Cmd::EmitterOn(id.into(), on)); Ok(()) });
    f!("set_wind", |s, x: Dynamic, y: Dynamic, z: Dynamic| -> () { s.cmds.push(Cmd::Wind(Vec3::new(num(&x)?, num(&y)?, num(&z)?))); Ok(()) });
    f!("particle_count", |s, id: &str| -> i64 { s.known(id)?; Ok(s.particles.get(id).copied().unwrap_or(0) as i64) });
    f!("set_trail", |s, id: &str, on: bool| -> () { s.known(id)?; s.cmds.push(Cmd::Trail(id.into(), on)); Ok(()) });
    macro_rules! anim { ($name:literal, $once:literal) => {
        f!($name, |s, id: &str, a: &str| -> () { s.animate(id, a, anim::FADE, $once) });
        f!($name, |s, id: &str, a: &str, secs: Dynamic| -> () { s.animate(id, a, num(&secs)?, $once) });
    }; }
    anim!("play_animation", false);
    anim!("play_once", true);
    f!("set_animation_speed", |s, id: &str, v: Dynamic| -> () { s.known(id)?; s.cmds.push(Cmd::AnimSpeed(id.into(), num(&v)?)); Ok(()) });
    f!("animation", |s, id: &str| -> String { Ok(s.obj(id)?.anim.clone().unwrap_or_default()) });
    f!("set_animation_set", |s, id: &str, nome: &str| -> () {
        if s.obj(id)?.anim.is_none() { return Err(format!("'{id}' has no model to change the animation set").into()); }
        s.cmds.push(Cmd::AnimSet(id.into(), nome.into())); Ok(())
    });
    f!("set_param", |s, id: &str, nome: &str, v: Dynamic| -> () {
        s.known(id)?;
        let v = if let Ok(b) = v.as_bool() { b as u8 as f32 } else { num(&v).map_err(|_| format!("set_param: the value of '{nome}' is a number or true/false"))? };
        s.cmds.push(Cmd::Param(id.into(), nome.into(), v)); Ok(())
    });
    f!("set_trigger", |s, id: &str, nome: &str| -> () { s.known(id)?; s.cmds.push(Cmd::Trigger(id.into(), nome.into())); Ok(()) });
    f!("state", |s, id: &str| -> String { Ok(s.obj(id)?.anim.clone().unwrap_or_default()) });
    f!("set_layer_weight", |s, id: &str, camada: Dynamic, v: Dynamic| -> () {
        s.known(id)?;
        s.cmds.push(Cmd::LayerWeight(id.into(), camada.to_string(), num(&v)?)); Ok(())
    });
    f!("set_blend_shape", |s, id: &str, nome: &str, v: Dynamic| -> () { s.known(id)?; s.cmds.push(Cmd::Shape(id.into(), nome.into(), num(&v)?)); Ok(()) });
    f!("set_ik", |s, id: &str, osso: &str, opts: Map| -> () {
        s.known(id)?;
        let mut c = ik::Change::default();
        for (k, v) in &opts {
            match k.as_str() {
                "target" => { let t = v.clone().into_string().map_err(|_| "target is the id of an object, or \"\" to step on the ground")?; if !t.is_empty() { s.known(&t)?; } c.target = Some((!t.is_empty()).then_some(t)); }
                "weight" => c.weight = Some(num(v)?.clamp(0.0, 1.0)),
                "offset" => c.offset = Some(point(v)?),
                _ => return Err(format!("option '{k}' doesn't exist; use target, weight and offset").into()),
            }
        }
        s.cmds.push(Cmd::Ik(id.into(), osso.into(), c)); Ok(())
    });
    f!("set_spring", |s, id: &str, bone: &str, opts: Map| -> () {
        s.known(id)?;
        let mut c = springs::Change::default();
        for (k, v) in &opts {
            match k.as_str() {
                "stiffness" => c.stiffness = Some(num(v)?.clamp(0.0, 1.0)),
                "damping" => c.damping = Some(num(v)?.clamp(0.0, 1.0)),
                "gravity" => c.gravity = Some(num(v)?),
                "wind" => c.wind = Some(num(v)?.max(0.0)),
                "max_angle" => c.max_angle = Some(num(v)?.clamp(0.0, 180.0)),
                "push" => c.push = Some(point(v)?),
                _ => return Err(format!("option '{k}' doesn't exist; use stiffness, damping, gravity, wind, max_angle and push").into()),
            }
        }
        s.cmds.push(Cmd::Spring(id.into(), bone.into(), Box::new(c))); Ok(())
    });
    f!("set_flip", |s, id: &str, x: bool, y: bool| -> () { s.known(id)?; s.cmds.push(Cmd::Flip(id.into(), x, y)); Ok(()) });
    f!("terrain_height", |s, id: &str, x: Dynamic, z: Dynamic| -> f32 {
        let t = s.obj(id)?.world();
        let g = s.grounds.get(id).cloned().ok_or_else(|| format!("'{id}' has no terrain (or the heightmap image didn't load)"))?;
        let p = t.to_matrix().inverse().transform_point3(Vec3::new(num(&x)?, t.translation.y, num(&z)?));
        Ok(t.transform_point(Vec3::new(p.x, g.height(p.x, p.z), p.z)).y)
    });
    f!("tile", |s, id: &str, x: i64, y: i64| -> i64 { Ok(s.map(id)?.grid.get(x, y).map_or(-1, |t| t as i64)) });
    f!("tile_at", |s, id: &str, x: Dynamic, y: Dynamic| -> Map {
        let p = v3(&x, &y, &Dynamic::ZERO)?;
        let t = s.obj(id)?.world();
        let m = s.map(id)?;
        let p = t.to_matrix().inverse().transform_point3(p.truncate().extend(t.translation.z));
        let (x, y) = m.def.cell(p.x, p.y);
        Ok(Map::from([("column".into(), x.into()), ("row".into(), y.into()), ("tile".into(), m.grid.get(x, y).map_or(-1, |t| t as i64).into())]))
    });
    f!("tile_center", |s, id: &str, x: i64, y: i64| -> Map { let t = s.obj(id)?.world(); let (x, y) = s.map(id)?.def.center(x, y); Ok(map3(t.transform_point(Vec3::new(x, y, 0.0)))) });
    f!("set_tile", |s, id: &str, x: i64, y: i64, n: i64| -> () {
        let m = s.map(id)?;
        let max = m.def.tiles() as i64;
        if n >= max { return Err(format!("tile {n} doesn't exist: the image has 0 to {}, and -1 erases", max - 1).into()); }
        if !m.grid.set(x, y, u32::try_from(n).ok()) { return Err(format!("column {x}, row {y} is outside the map").into()); }
        if !std::mem::replace(&mut m.dirty, true) { s.cmds.push(Cmd::Tiles(id.into())); }
        Ok(())
    });
    f!("play_sound", |s, p: &str| -> i64 { s.play(p, &Map::new()) });
    f!("play_sound", |s, p: &str, v: Dynamic| -> i64 { let m = v.read_lock::<Map>().map(|m| m.clone()); let m = match m { Some(m) => m, None => Map::from([("volume".into(), num(&v)?.into())]) }; s.play(p, &m) });
    f!("set_sound", |s, v: Dynamic, opts: Map| -> () {
        let v = s.sound_of(&v)?;
        let mut c = sound::Change::default();
        for (k, x) in &opts {
            match k.as_str() {
                "volume" => c.volume = Some(num(x)?.clamp(0.0, 4.0)), "pitch" => c.pitch = Some(num(x)?.clamp(0.05, 8.0)), "muffle" => c.muffle = Some(num(x)?.clamp(0.0, 1.0)),
                "secs" => c.secs = num(x)?.max(0.0), "paused" => c.paused = Some(x.as_bool().map_err(|_| "paused is true or false")?),
                _ => return Err(format!("option '{k}' doesn't exist; use volume, pitch, muffle, paused and secs").into()),
            }
        }
        s.cmds.push(Cmd::SoundChange(v, c)); Ok(())
    });
    f!("stop_sound", |s, v: Dynamic| -> () { let v = s.sound_of(&v)?; s.cmds.push(Cmd::SoundStop(v, 0.03)); Ok(()) });
    f!("stop_sound", |s, v: Dynamic, secs: Dynamic| -> () { let v = s.sound_of(&v)?; s.cmds.push(Cmd::SoundStop(v, num(&secs)?)); Ok(()) });
    f!("sound_info", |s, v: Dynamic| -> Map { let v = s.sound_of(&v)?; Ok(sound_map(ray::with_world(|w| voice(w, &v).and_then(|i| w.resource::<sound::Sounds>().info(i))).flatten())) });
    f!("play_music", |s, p: &str| -> () { let (x, _) = sound_spec(p, &Map::new(), true)?; let i = s.voice(); s.cmds.push(Cmd::Music(i, Box::new(x))); Ok(()) });
    f!("play_music", |s, p: &str, v: Dynamic| -> () { let m = v.read_lock::<Map>().map(|m| m.clone()); let m = match m { Some(m) => m, None => Map::from([("secs".into(), num(&v)?.into())]) }; let (x, _) = sound_spec(p, &m, true)?; let i = s.voice(); s.cmds.push(Cmd::Music(i, Box::new(x))); Ok(()) });
    f!("stop_music", |s| -> () { s.cmds.push(Cmd::MusicStop(1.0)); Ok(()) });
    f!("stop_music", |s, secs: Dynamic| -> () { s.cmds.push(Cmd::MusicStop(num(&secs)?)); Ok(()) });
    f!("music_info", |_s| -> Map { Ok(sound_map(ray::with_world(|w| { let x = w.resource::<sound::Sounds>(); x.music().and_then(|m| x.info(m.0)) }).flatten())) });
    f!("channel_volume", |s, c: &str| -> f32 { Ok(s.volumes.get(&sound::channel_name(c)).copied().unwrap_or(1.0)) });
    f!("channel_volume", |s, c: &str, v: Dynamic| -> () { s.set_volume(c, &v, None) });
    f!("channel_volume", |s, c: &str, v: Dynamic, secs: Dynamic| -> () { s.set_volume(c, &v, Some(&secs)) });
    f!("sound_volume", |s, v: Dynamic| -> () { s.set_volume("effects", &v, None) });
    f!("sound_volume", |s| -> f32 { Ok(s.volumes.get("effects").copied().unwrap_or(1.0)) });
    f!("music_volume", |s, v: Dynamic| -> () { s.set_volume("music", &v, None) });
    f!("music_volume", |s| -> f32 { Ok(s.volumes.get("music").copied().unwrap_or(1.0)) });
    f!("pause_sounds", |s, on: bool| -> () { s.cmds.push(Cmd::SoundPause(on)); Ok(()) });
    f!("axis", |s, a: &str| -> Map { Ok(map2(s.axes.get(a).copied().unwrap_or_default())) });
    f!("pressed", |s, a: &str| -> bool { Ok(s.held.contains(a) || s.just.contains(a)) });
    f!("just_pressed", |s, a: &str| -> bool { Ok(s.just.contains(a)) });
    f!("pinch", |s| -> Map {
        let p = s.pinch;
        Ok(Map::from([("scale".into(), p.scale.into()), ("dx".into(), p.moved.x.into()), ("dy".into(), p.moved.y.into()), ("active".into(), p.active.into())]))
    });
    f!("screen_size", |s| -> Map {
        // Points: the unit of screen items (the short side has core::UI_SHORT_SIDE points).
        let k = (s.screen.min_element() / core::UI_SHORT_SIDE).max(1e-3);
        let (w, h) = (s.screen.x / k, s.screen.y / k);
        let [top, right, bottom, left] = core::safe_insets(s.screen.max(Vec2::ONE).into()).map(|v| Dynamic::from(v / k));
        Ok(Map::from([("w".into(), w.into()), ("h".into(), h.into()), ("aspect".into(), (w / h.max(1e-3)).into()), ("safe".into(), vec![left, top, right, bottom].into()),
            ("pixels_w".into(), s.screen_px.x.round().into()), ("pixels_h".into(), s.screen_px.y.round().into())]))
    });
    f!("touch", |s| -> Map {
        let t = s.fingers.first();
        let mut m = map2(t.map_or(Vec2::ZERO, |t| t.at));
        m.insert("down".into(), t.is_some().into());
        m.insert("id".into(), t.map_or(0, |t| t.id).into());
        Ok(m)
    });
    f!("touches", |s| -> Array {
        Ok(s.fingers.iter().map(|t| {
            let mut m = map2(t.at);
            m.extend([("id".into(), t.id.into()), ("start_x".into(), t.start.x.into()), ("start_y".into(), t.start.y.into())]);
            m.into()
        }).collect())
    });
    f!("get_var", |s, k: &str| -> Dynamic { Ok(s.vars.get(k).cloned().unwrap_or(Dynamic::UNIT)) });
    f!("get_var", |s, k: &str, d: Dynamic| -> Dynamic { Ok(s.vars.get(k).cloned().unwrap_or(d)) });
    f!("set_var", |s, k: &str, v: Dynamic| -> () { s.vars.insert(k.into(), v); Ok(()) });
    f!("t", |s, k: &str| -> String { Ok(s.langs.text(&s.lang, k, &Default::default())) });
    f!("t", |s, k: &str, v: Map| -> String { let v: serde_json::Map<String, serde_json::Value> = rhai::serde::from_dynamic(&v.into())?; Ok(s.langs.text(&s.lang, k, &v)) });
    f!("language", |s| -> String { Ok(s.lang.clone()) });
    f!("languages", |s| -> Array { Ok(s.langs.tables.keys().map(|c| Dynamic::from(c.clone())).collect()) });
    f!("set_language", |s, code: &str| -> () { s.set_language(code) });
    f!("save", |s, k: &str, v: Dynamic| -> () { s.saves.insert(k.into(), rhai::serde::from_dynamic(&v)?); s.saves_dirty = true; Ok(()) });
    f!("load", |s, k: &str, d: Dynamic| -> Dynamic { match s.saves.get(k) { Some(v) => rhai::serde::to_dynamic(v), None => Ok(d) } });
    f!("app_file_exists", |s, name: &str| -> bool { Ok(app_file(s, name)?.is_some()) });
    f!("read_app_file", |s, name: &str| -> Dynamic {
        let Some(f) = app_file(s, name)? else { return Ok(Dynamic::UNIT) };
        let n = std::fs::metadata(&f).map(|m| m.len()).unwrap_or(0);
        if n > APP_FILE_MAX { return Err(format!("read_app_file('{name}'): the file has {} MB; the limit is 32 MB", n / 1_048_576).into()); }
        let b = std::fs::read(&f).map_err(|e| format!("read_app_file('{name}'): {e}"))?;
        let t = String::from_utf8(b).map_err(|_| format!("read_app_file('{name}'): the file is not text"))?;
        Ok(t.strip_prefix('\u{feff}').map(String::from).unwrap_or(t).into())
    });
    f!("delete_app_file", |s, name: &str| -> bool {
        if app_name(name)? == std::path::Path::new(SAVE_FILE) { return Err(format!("delete_app_file('{name}'): that is the game's own progress (save and load)").into()); }
        let mut gone = false;
        for d in s.app_dirs.clone() {
            let f = d.join(name);
            if !f.is_file() { continue; }
            gone = true;
            if s.app_files_keep { s.logs.push(format!("run: delete_app_file('{name}') kept the file, so the next run finds it again")); continue; }
            std::fs::remove_file(&f).map_err(|e| format!("delete_app_file('{name}'): {e}"))?;
        }
        Ok(gone)
    });
    f!("parse_json", |_s, text: &str| -> Dynamic {
        match serde_json::from_str::<serde_json::Value>(text.trim_start_matches('\u{feff}')) { Ok(v) => rhai::serde::to_dynamic(&v), Err(_) => Ok(Dynamic::UNIT) }
    });
    f!("read_app_pref", |s, name: &str| -> Dynamic {
        use crate::app_prefs::Pref;
        if s.app_prefs.is_none() {
            let (all, bad) = s.app_prefs_dir.as_deref().map(crate::app_prefs::read).unwrap_or_default();
            for e in bad { s.error(e); }
            s.app_prefs = Some(all);
        }
        Ok(match s.app_prefs.as_ref().and_then(|p| p.get(name)) {
            Some(Pref::Int(n)) => (*n).into(),
            Some(Pref::Float(n)) => (*n as f32).into(),
            Some(Pref::Bool(b)) => (*b).into(),
            Some(Pref::Text(t)) => t.clone().into(),
            None => Dynamic::UNIT,
        })
    });
    f!("load_scene", |s, n: &str| -> () { s.next_scene = Some(n.into()); Ok(()) });
    f!("bot_axis", |s, a: &str, x: Dynamic, y: Dynamic| -> () { let v = v3(&x, &y, &Dynamic::ZERO)?; s.bot_axes.insert(a.into(), v.truncate()); Ok(()) });
    f!("bot_press", |s, a: &str| -> () { s.bot_held.insert(a.into()); Ok(()) });
    // Telas (screen.rs). Confere o componente na hora, para o erro sair na linha certa do script.
    macro_rules! ui { ($s:ident, $id:expr, $comp:literal) => {{ $s.known($id)?; if !ray::with_world(|w| screen::has(w, $id, $comp)).unwrap_or(false) { return Err(format!("'{}' has no {}", $id, $comp).into()); } }}; }
    f!("set_list", |s, id: &str, items: rhai::Array| -> () {
        ui!(s, id, "list");
        let v = items.iter().map(rhai::serde::from_dynamic::<serde_json::Value>).collect::<Result<Vec<_>, _>>().map_err(|e| format!("set_list: {e}"))?;
        let id = id.to_string();
        s.cmds.push(Cmd::Ui(Box::new(move |w| screen::set_list(w, &id, v))));
        Ok(())
    });
    f!("set_size", |s, id: &str, w: Dynamic, h: Dynamic| -> () {
        ui!(s, id, "panel, image, button, bar, list or text");
        let (size, id) = ([num(&w)?.max(0.0), num(&h)?.max(0.0)], id.to_string());
        s.cmds.push(Cmd::Ui(Box::new(move |w| screen::set_size(w, &id, size))));
        Ok(())
    });
    f!("set_image", |s, id: &str, path: &str| -> () {
        ui!(s, id, "image");
        let (id, path) = (id.to_string(), path.to_string());
        s.cmds.push(Cmd::Ui(Box::new(move |w| screen::set_image(w, &id, &path))));
        Ok(())
    });
    // Item de tela gira no plano da tela: um numero so, em graus (positivo = anti-horario). Objeto 3D usa x, y, z.
    f!("set_rotation", |s, id: &str, deg: Dynamic| -> () {
        ui!(s, id, "panel, image, button or text");
        let (d, id) = (num(&deg)?, id.to_string());
        s.cmds.push(Cmd::Ui(Box::new(move |w| screen::set_rotation(w, &id, d))));
        Ok(())
    });
    f!("list_tapped", |s, id: &str| -> rhai::INT { ui!(s, id, "list"); Ok(ray::with_world(|w| screen::tapped(w, id)).unwrap_or(-1)) });
    f!("scroll_to", |s, id: &str, i: rhai::INT| -> () { ui!(s, id, "list"); let id = id.to_string(); s.cmds.push(Cmd::Ui(Box::new(move |w| screen::scroll_to(w, &id, i.max(0) as usize)))); Ok(()) });
    f!("field_text", |s, id: &str| -> String { ui!(s, id, "text_field"); Ok(ray::with_world(|w| screen::field_text(w, id)).unwrap_or_default()) });
    f!("field_done", |s, id: &str| -> bool { ui!(s, id, "text_field"); Ok(ray::with_world(|w| screen::field_done(w, id)).unwrap_or(false)) });
    f!("set_field_text", |s, id: &str, t: Dynamic| -> () { ui!(s, id, "text_field"); let (id, t) = (id.to_string(), t.to_string()); s.cmds.push(Cmd::Ui(Box::new(move |w| screen::set_field_text(w, &id, &t)))); Ok(()) });
    f!("tab", |s, id: &str| -> rhai::INT { ui!(s, id, "tabs"); Ok(ray::with_world(|w| screen::tab(w, id)).unwrap_or(-1)) });
    f!("set_tab", |s, id: &str, i: rhai::INT| -> () { ui!(s, id, "tabs"); let id = id.to_string(); s.cmds.push(Cmd::Ui(Box::new(move |w| screen::set_tab(w, &id, i.max(0) as usize)))); Ok(()) });
    fn look(o: &Map) -> R<screen::Look> {
        let mut l = screen::Look::default();
        for (k, v) in o {
            match k.as_str() {
                "offset" => { let a = v.clone().into_typed_array::<Dynamic>().map_err(|_| "offset is [x, y]")?; if a.len() != 2 { return Err("offset is [x, y]".into()); } l.offset = Some(Vec2::new(num(&a[0])?, num(&a[1])?)); }
                "alpha" => l.alpha = Some(num(v)?.clamp(0.0, 1.0)),
                "scale" => l.scale = Some(num(v)?.max(0.0)),
                "size" => { let a = v.clone().into_typed_array::<Dynamic>().map_err(|_| "size is [w, h]")?; if a.len() != 2 { return Err("size is [w, h]".into()); } l.size = Some(Vec2::new(num(&a[0])?, num(&a[1])?).max(Vec2::ZERO)); }
                "rotation" => l.rotation = Some(num(v)?),
                _ => return Err(format!("option '{k}' doesn't exist; use offset, alpha, scale, size and rotation").into()),
            }
        }
        Ok(l)
    }
    f!("ui_to", |s, id: &str, o: Map, secs: Dynamic| -> () { s.known(id)?; let (l, t, id) = (look(&o)?, num(&secs)?, id.to_string()); s.cmds.push(Cmd::Ui(Box::new(move |w| screen::animate_to(w, &id, l, t, Curve::Smooth)))); Ok(()) });
    f!("ui_to", |s, id: &str, o: Map, secs: Dynamic, c: &str| -> () { s.known(id)?; let (l, t, c, id) = (look(&o)?, num(&secs)?, curve(c)?, id.to_string()); s.cmds.push(Cmd::Ui(Box::new(move |w| screen::animate_to(w, &id, l, t, c)))); Ok(()) });
    f!("time", |s| -> f32 { Ok(s.time) });
    f!("data", |s, file: &str| -> Dynamic { Ok(s.data.all(file)?) });
    f!("data", |s, file: &str, id: Dynamic| -> Dynamic { Ok(s.data.row(file, &id.to_string())?) });
    f!("data_ids", |s, file: &str| -> Array { Ok(s.data.ids(file)?) });
    f!("now", |s| -> i64 { Ok(s.now()) });
    f!("today", |s| -> Map { Ok(data::map(data::local(s.now()))) });
    f!("date", |_s, t: i64| -> Map { Ok(data::map(data::local(t))) });
    f!("days_between", |_s, a: i64, b: i64| -> i64 { Ok(data::days_between(a, b)) });
    f!("time_at", |_s, y: i64, m: i64, d: i64| -> i64 { Ok(data::make(y, m, d, 0, 0, 0)?) });
    f!("time_at", |_s, y: i64, m: i64, d: i64, h: i64, mi: i64| -> i64 { Ok(data::make(y, m, d, h, mi, 0)?) });
    f!("random", |s, a: Dynamic, b: Dynamic| -> f32 { let (a, b) = (num(&a)?, num(&b)?); Ok(a + (b - a) * s.random()) });
    f!("http_get", |s, url: &str| -> i64 { let o = s.owner()?; Ok(s.net.http(&o, "GET", url, None, vec![])?) });
    f!("http_get", |s, url: &str, headers: Map| -> i64 { let o = s.owner()?; Ok(s.net.http(&o, "GET", url, None, headers_of(headers))?) });
    f!("http_delete", |s, url: &str| -> i64 { let o = s.owner()?; Ok(s.net.http(&o, "DELETE", url, None, vec![])?) });
    f!("http_delete", |s, url: &str, headers: Map| -> i64 { let o = s.owner()?; Ok(s.net.http(&o, "DELETE", url, None, headers_of(headers))?) });
    // POST, PUT and PATCH carry a body: a map or list goes as JSON, text as text.
    macro_rules! send { ($name:literal, $m:literal) => {
        f!($name, |s, url: &str, body: Dynamic| -> i64 { let o = s.owner()?; Ok(s.net.http(&o, $m, url, Some(post_body(&body)?), vec![])?) });
        f!($name, |s, url: &str, body: Dynamic, headers: Map| -> i64 { let o = s.owner()?; Ok(s.net.http(&o, $m, url, Some(post_body(&body)?), headers_of(headers))?) });
    } }
    send!("http_post", "POST");
    send!("http_put", "PUT");
    send!("http_patch", "PATCH");
    f!("ws_connect", |s, url: &str| -> i64 { let o = s.owner()?; Ok(s.net.ws_connect(&o, url)?) });
    f!("ws_send", |s, conexao: i64, value: Dynamic| -> () { Ok(s.net.ws_send(conexao, ws_data(&value)?)?) });
    f!("ws_close", |s, conexao: i64| -> bool { Ok(s.net.ws_close(conexao)) });
    f!("ws_connected", |s, conexao: i64| -> bool { Ok(s.net.ws_open(conexao)) });
    // Multiplayer (sync.rs).
    fn ws_url(url: &str) -> R<()> {
        if !(url.starts_with("ws://") || url.starts_with("wss://")) || url.len() < 7 { return Err(format!("address '{url}' must start with ws:// or wss://").into()); }
        Ok(())
    }
    fn join(s: &mut Shared, url: &str, room: &str, name: &str, create: bool) -> R<()> {
        ws_url(url)?;
        if room.is_empty() || room.len() > 64 { return Err("the room name has 1 to 64 characters".into()); }
        s.cmds.push(Cmd::Net(crate::sync::Ask::Join { url: url.into(), room: room.into(), name: name.into(), create }));
        Ok(())
    }
    fn in_room(s: &Shared) -> R<String> {
        if s.room.me.is_empty() { return Err("not in a room yet: call net_join and wait for on_net(\"joined\", ...)".into()); }
        Ok(s.room.me.clone())
    }
    f!("net_join", |s, url: &str, room: &str| -> () { join(s, url, room, "", false) });
    f!("net_join", |s, url: &str, room: &str, name: &str| -> () { join(s, url, room, name, false) });
    f!("net_create", |s, url: &str, room: &str| -> () { join(s, url, room, "", true) });
    f!("net_create", |s, url: &str, room: &str, name: &str| -> () { join(s, url, room, name, true) });
    f!("net_rooms", |s, url: &str| -> () { ws_url(url)?; s.cmds.push(Cmd::Net(crate::sync::Ask::Rooms(url.into()))); Ok(()) });
    f!("net_set", |s, key: &str, value: Dynamic| -> () { in_room(s)?; s.cmds.push(Cmd::Net(crate::sync::Ask::Set(key.into(), rhai::serde::from_dynamic(&value)?))); Ok(()) });
    f!("net_add", |s, key: &str, n: Dynamic| -> () { in_room(s)?; s.cmds.push(Cmd::Net(crate::sync::Ask::Add(key.into(), num(&n)? as f64))); Ok(()) });
    f!("net_get", |s, key: &str| -> Dynamic { Ok(s.room.vars.get(key).and_then(|v| rhai::serde::to_dynamic(v).ok()).unwrap_or(Dynamic::UNIT)) });
    f!("net_correct", |s, id: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> () {
        let me = in_room(s)?;
        if s.room.host != me { return Err("only the room host corrects objects (net_is_host)".into()); }
        s.known(id)?;
        s.cmds.push(Cmd::Net(crate::sync::Ask::Correct(id.into(), v3(&x, &y, &z)?)));
        Ok(())
    });
    f!("net_simulate", |s, delay_ms: Dynamic, loss: Dynamic| -> () { s.cmds.push(Cmd::Net(crate::sync::Ask::Simulate(num(&delay_ms)?, num(&loss)?))); Ok(()) });
    f!("net_leave", |s| -> () { s.cmds.push(Cmd::Net(crate::sync::Ask::Leave)); Ok(()) });
    f!("net_joined", |s| -> bool { Ok(s.room.on && !s.room.me.is_empty()) });
    f!("net_me", |s| -> String { Ok(s.room.me.clone()) });
    f!("net_is_host", |s| -> bool { Ok(!s.room.me.is_empty() && s.room.me == s.room.host) });
    f!("net_peers", |s| -> Array { Ok(s.room.peers.iter().map(|(id, n)| { let mut m = Map::new(); m.insert("id".into(), id.clone().into()); m.insert("name".into(), n.clone().into()); m.into() }).collect()) });
    f!("net_send", |s, value: Dynamic| -> () {
        in_room(s)?;
        s.cmds.push(Cmd::Net(crate::sync::Ask::Send { to: None, data: rhai::serde::from_dynamic(&value)? }));
        Ok(())
    });
    f!("net_send_to", |s, peer: &str, value: Dynamic| -> () {
        in_room(s)?;
        s.cmds.push(Cmd::Net(crate::sync::Ask::Send { to: Some(peer.into()), data: rhai::serde::from_dynamic(&value)? }));
        Ok(())
    });
    f!("net_spawn", |s, t: &str, x: Dynamic, y: Dynamic, z: Dynamic| -> String {
        let me = in_room(s)?;
        if !s.templates.contains(t) { return Err(format!("template '{t}' isn't in the scene").into()); }
        let p = v3(&x, &y, &z)?;
        s.room.made += 1;
        let id = format!("{t}@{me}#{}", s.room.made);
        s.objs.insert(id.clone(), State { pos: p, scale: Vec3::ONE, ..default() });
        s.room.owners.insert(id.clone(), me);
        s.cmds.push(Cmd::Spawn(t.into(), id.clone(), p));
        s.cmds.push(Cmd::Net(crate::sync::Ask::Spawn { tpl: t.into(), nid: id.clone(), at: p }));
        Ok(id)
    });
    f!("net_take", |s, id: &str| -> () {
        let me = in_room(s)?;
        s.known(id)?;
        s.room.owners.insert(id.into(), me);
        s.cmds.push(Cmd::Net(crate::sync::Ask::Take(id.into())));
        Ok(())
    });
    f!("net_owner", |s, id: &str| -> String { Ok(s.room.owner(id).to_string()) });
    f!("net_mine", |s, id: &str| -> bool { Ok(s.room.mine(id)) });
    f!("net_ping", |s| -> f32 { Ok(s.room.rtt as f32) });
    // Celular (device.rs): no computador e no run, cada pedido vira uma linha no Console e a resposta e simulada.
    f!("vibrate", |s, force: Dynamic| -> () {
        let (f, ms) = match force.clone().into_string() {
            Ok(n) => crate::device::strength(&n).ok_or_else(|| format!("vibration strength '{n}' doesn\'t exist; use \"light\", \"medium\" or \"strong\", or vibrate(0.5, 0.04)"))?,
            Err(_) => (num(&force)?, 35),
        };
        vibrate(s, f, ms)
    });
    f!("vibrate", |s, force: Dynamic, secs: Dynamic| -> () { let ms = (num(&secs)?.clamp(0.0, 1.0) * 1000.0) as u32; vibrate(s, num(&force)?, ms) });
    f!("set_vibration", |s, on: bool| -> () { s.saves.insert(SAVED_VIBRATION.into(), on.into()); s.saves_dirty = true; Ok(()) });
    f!("vibration", |s| -> bool { Ok(vibration_on(s)) });
    f!("save_image", |s, file: &str| -> i64 { native(s, "save_image", serde_json::json!({}), Some(file)) });
    f!("share", |s, text: &str| -> i64 { native(s, "share", serde_json::json!({"text": text}), None) });
    f!("share", |s, text: &str, file: &str| -> i64 { native(s, "share", serde_json::json!({"text": text}), Some(file)) });
    f!("open_url", |s, url: &str| -> i64 {
        crate::device::check_url(url)?;
        // A held button calls it at every step: one page, not sixty.
        if s.link_at.is_some_and(|t| s.uptime - t < 1.0) { return Err("open_url: a link was opened less than 1 second ago; call it once per tap".into()); }
        s.link_at = Some(s.uptime);
        native(s, "open_url", serde_json::json!({"url": url}), None)
    });
    f!("open_settings", |s| -> i64 { native(s, "open_settings", serde_json::json!({}), None) });
    f!("copy_text", |s, text: Dynamic| -> i64 {
        let t = text.to_string();
        if t.len() > COPY_MAX { return Err(format!("copy_text: the text has {} bytes; copy up to {COPY_MAX}", t.len()).into()); }
        native(s, "copy_text", serde_json::json!({"text": t}), None)
    });
    f!("native", |s, name: &str, data: Dynamic| -> i64 {
        let d: serde_json::Value = if data.is_unit() { serde_json::json!({}) } else { rhai::serde::from_dynamic(&data)? };
        native(s, name, d, None)
    });
    // Pacotes extras de arquivos (packs.rs): no celular quem baixa e o aparelho; no computador, tudo esta no projeto.
    f!("pack_state", |s, name: &str| -> Map { Ok(pack_map(&s.packs.info(name)?)) });
    f!("pack_load", |s, name: &str| -> () { let root = s.device.root.clone(); let t = s.packs.load(name, root.as_deref())?; pack_todo(s, name, t) });
    f!("pack_unload", |s, name: &str| -> () {
        let folders = s.packs.folders(name);
        let t = s.packs.unload(name)?;
        // O que veio do pacote e ninguem usa sai da memoria (packs::forget).
        if !matches!(t, crate::packs::Todo::Nothing) { s.cmds.push(Cmd::Ui(Box::new(move |w| crate::packs::forget(w, &folders)))); }
        pack_todo(s, name, t)
    });
    f!("bot_pack", |s, name: &str, secs: Dynamic| -> () { Ok(s.packs.bot(name, num(&secs)? as f64, None)?) });
    f!("bot_pack", |s, name: &str, secs: Dynamic, error: &str| -> () { Ok(s.packs.bot(name, num(&secs)? as f64, Some(error.into()))?) });
    f!("bot_native", |s, name: &str, answer: Dynamic| -> () { let v: serde_json::Value = rhai::serde::from_dynamic(&answer)?; s.device.answers.insert(name.into(), v); Ok(()) });
    // Servicos do celular (services.rs), por cima do native: no computador e no run respondem como o modo teste.
    use crate::services::{self as sv, Ask};
    f!("track", |s, name: &str| -> () { track(s, name, serde_json::json!({})) });
    f!("track", |s, name: &str, params: Map| -> () { let p: serde_json::Value = rhai::serde::from_dynamic(&params.into())?; track(s, name, p) });
    f!("crash_log", |s, text: &str| -> () { svc(s, "crash.log", serde_json::json!({"text": text}), Ask::Silent).map(|_| ()) });
    f!("crash_key", |s, key: &str, v: Dynamic| -> () { svc(s, "crash.key", serde_json::json!({"key": key, "value": v.to_string()}), Ask::Silent).map(|_| ()) });
    f!("remote", |s, key: &str, default: Dynamic| -> Dynamic {
        if s.svc.first("remote") { let d = serde_json::to_value(&s.svc.config.remote_defaults).unwrap_or_default(); svc(s, "remote.fetch", serde_json::json!({"defaults": d}), Ask::Remote)?; }
        let d: serde_json::Value = rhai::serde::from_dynamic(&default)?;
        rhai::serde::to_dynamic(s.svc.remote(key, d))
    });
    f!("ad_ready", |s, t: &str| -> bool { sv::check_one("ad type", t, &sv::AD_TYPES)?; if no_ads(s, t)? { return Ok(false); } load_ad(s, t)?; Ok(s.svc.ad_ready(t)) });
    f!("show_ad", |s, t: &str| -> () { show_ad(s, t, "bottom") });
    // Where the banner goes. The other kinds take the whole screen.
    f!("show_ad", |s, t: &str, place: &str| -> () { show_ad(s, t, place) });
    f!("hide_banner", |s| -> () { if std::mem::take(&mut s.svc.banner) { svc(s, "ad.hide", serde_json::json!({"type": "banner"}), Ask::Silent)?; } Ok(()) });
    // Who is playing: the ads, the privacy message and Analytics follow the rules of that age. In a game with ads, the message
    // comes right after it, and Analytics starts with its answer.
    f!("set_audience", |s, who: &str| -> () {
        sv::check_one("audience", who, &sv::AUDIENCES)?;
        if s.svc.audience == who { return Ok(()); }
        s.svc.audience = who.into();
        svc(s, "audience.set", serde_json::json!({"who": who}), Ask::Silent)?;
        // The message and the ads that were ready were for someone else.
        if s.svc.forget("consent") || s.svc.config.admob.here() { consent(s)?; }
        for t in s.svc.drop_ads() { svc(s, "ad.load", serde_json::json!({"type": t}), Ask::AdLoad(t))?; }
        Ok(())
    });
    f!("ad_privacy_needed", |s| -> bool { Ok(s.svc.privacy) });
    f!("show_ad_privacy", |s| -> () { svc(s, "consent.options", serde_json::json!({}), Ask::Privacy).map(|_| ()) });
    f!("products", |s| -> Array {
        if s.svc.first("products") { let ids = s.svc.product_ids(); svc(s, "iap.products", serde_json::json!({"ids": ids}), Ask::Products)?; }
        Ok(s.svc.products().iter().filter_map(|p| rhai::serde::to_dynamic(p).ok()).collect())
    });
    f!("buy", |s, id: &str| -> () {
        let Some(kind) = s.svc.kind(id) else { return Err(format!("product '{id}' isn't in services.store.products of forja.json; it has: {}", s.svc.product_ids().join(", ")).into()) };
        svc(s, "iap.buy", serde_json::json!({"id": id, "kind": kind}), Ask::Buy(id.into())).map(|_| ())
    });
    f!("restore_purchases", |s| -> () { svc(s, "iap.restore", serde_json::json!({}), Ask::Restore).map(|_| ()) });
    // After the game's server approved the receipt: consumes (consumable) or confirms the purchase in the store.
    f!("finish_purchase", |s, id: &str| -> () { finish_purchase(s, id, None) });
    f!("finish_purchase", |s, id: &str, receipt: Map| -> () { finish_purchase(s, id, Some(&rhai::serde::from_dynamic(&receipt.into())?)) });
    f!("owns", |s, id: &str| -> bool { owns(s, id) });
    f!("login", |s, provider: &str| -> () { sv::check_one("provedor", provider, &sv::PROVIDERS)?; svc(s, "login.start", serde_json::json!({"provider": provider}), Ask::Login(provider.into())).map(|_| ()) });
    // A fresh token for the game's server (they expire); it arrives in on_login.
    f!("login_token", |s| -> () { let p = s.svc.provider(); svc(s, "login.token", serde_json::json!({"provider": p}), Ask::Login(p.unwrap_or_default())).map(|_| ()) });
    f!("logout", |s| -> () { svc(s, "login.out", serde_json::json!({}), Ask::Logout).map(|_| ()) });
    f!("player", |s| -> Dynamic { Ok(match s.svc.player() { Some(p) => rhai::serde::to_dynamic(p)?, None => Dynamic::UNIT }) });
    f!("notify", |s, title: &str, text: &str, secs: Dynamic| -> () {
        let secs = num(&secs)?;
        if !(1.0..=2_592_000.0).contains(&secs) { return Err("notify: seconds from 1 to 30 days (2592000)".into()); }
        svc(s, "notify.schedule", serde_json::json!({"title": title, "text": text, "seconds": secs.round() as i64}), Ask::Silent).map(|_| ())
    });
    f!("cancel_notifications", |s| -> () { svc(s, "notify.cancel", serde_json::json!({}), Ask::Silent).map(|_| ()) });
    f!("ask_push", |s| -> () { svc(s, "push.ask", serde_json::json!({}), Ask::Allow).map(|_| ()) });
    f!("ask_review", |s| -> () { svc(s, "review.ask", serde_json::json!({}), Ask::Silent).map(|_| ()) });
    f!("bot_app", |s, state: &str| -> () {
        sv::check_one("app state", state, &["background", "foreground"])?;
        let out = state == "background";
        s.cmds.push(Cmd::Ui(Box::new(move |w| w.resource_mut::<Front>().bot = Some(out))));
        Ok(())
    });
    f!("bot_ad", |s, res: &str| -> () {
        sv::check_one("ad result", res, &sv::AD_RESULTS)?;
        s.device.answers.insert("ad.show".into(), serde_json::json!({"ok": res != "failed", "result": res}));
        Ok(())
    });
    f!("bot_purchase", |s, res: &str| -> () {
        sv::check_one("purchase result", res, &sv::PURCHASE_RESULTS)?;
        s.device.answers.insert("iap.buy".into(), serde_json::json!({"ok": res == "ok", "result": res}));
        Ok(())
    });
    // A purchase that arrives with nobody waiting: paid later, or the game closed in the middle of it.
    f!("bot_late_purchase", |s, id: &str| -> () {
        if s.svc.kind(id).is_none() { return Err(format!("product '{id}' isn't in services.store.products of forja.json; it has: {}", s.svc.product_ids().join(", ")).into()); }
        let receipt = s.svc.test_receipt(id);
        let old = s.device.answers.insert("iap.watch".into(), serde_json::json!({"ok": true, "purchases": [{"id": id, "receipt": receipt}]}));
        let r = svc(s, "iap.watch", serde_json::json!({}), Ask::Watch);
        match old { Some(o) => s.device.answers.insert("iap.watch".into(), o), None => s.device.answers.remove("iap.watch") };
        r.map(|_| ())
    });
    f!("remote_set", |s, key: &str, v: Dynamic| -> () { let v: serde_json::Value = rhai::serde::from_dynamic(&v)?; s.svc.overrides.insert(key.into(), v); Ok(()) });
    f!("log", |s, v: Dynamic| -> () { let m = v.to_string(); bevy::log::info!("[script] {m}"); if s.logs.len() < 500 { s.logs.push(m); } Ok(()) });
    e
}

/// Avalia uma expressao com as mesmas funcoes dos scripts (usado nas verificacoes).
pub fn eval(world: &World, expr: &str) -> Result<bool, String> {
    let engine = world.resource::<Scripts>().engine.clone();
    // What the game looks like now, after the step.
    with(world, |s| s.step += 1);
    ray::scope(world, || engine.eval_expression::<bool>(expr)).map_err(|e| e.to_string())
}

pub fn attach(world: &mut World, id: &str, s: &core::Script) {
    if world.contains_resource::<EditMode>() { return; }
    let cached = world.resource::<Scripts>().asts.get(&s.path).cloned();
    let ast = match cached { Some(a) => a, None => {
        let src = match world.get_resource::<DiskRoot>() {
            Some(r) => core::ops::inside(&r.0, &s.path).ok().and_then(|p| std::fs::read_to_string(p).ok()),
            None => { let h = world.resource::<AssetServer>().load::<ScriptAsset>(s.path.clone()); world.resource::<Assets<ScriptAsset>>().get(&h).map(|a| a.0.clone()) }
        };
        let Some(src) = src else { error(world, format!("script '{}' didn't load", s.path)); return };
        match world.resource::<Scripts>().engine.compile(src) {
            Ok(mut a) => { a.set_source(s.path.clone()); let a = Code::new(a); world.resource_mut::<Scripts>().asts.insert(s.path.clone(), a.clone()); a }
            Err(e) => { error(world, format!("{}: {}", s.path, core::validate::parse_error(&e))); return }
        }
    } };
    let params = rhai::serde::to_dynamic(&s.params).unwrap_or_else(|_| Map::new().into());
    let this = Map::from([("id".into(), id.to_string().into()), ("params".into(), params)]);
    if hears(&ast) { hear(world, id, true); }
    services_heard(world, &ast);
    world.resource_mut::<Scripts>().list.push(Inst { id: id.into(), path: s.path.clone(), ast, this: this.into(), started: false });
}
/// The events of the phone services that a script which came in hears: some requests are only made for a game that wants the answer.
fn services_heard(world: &World, ast: &Code) {
    let (pushed, server) = (ast.has("on_push", 1), ast.has("on_receipt", 2));
    if pushed || server { with(world, |s| { s.svc.pushed |= pushed; s.svc.server |= server; }); }
}

/// Desliga o script do objeto, com as chamadas marcadas dele.
pub fn detach(world: &mut World, id: &str) {
    let Some(mut sc) = world.get_resource_mut::<Scripts>() else { return };
    sc.list.retain(|i| i.id != id);
    sc.shared.lock().unwrap().timers.remove(id);
    hear(world, id, false);
}
/// O script do objeto mudou no editor: os parametros novos entram no `this` que ja roda; outro arquivo comeca do zero.
pub fn refit(world: &mut World, id: &str, s: Option<&core::Script>) {
    if world.contains_resource::<EditMode>() || !world.contains_resource::<Scripts>() { return; }
    if let Some(s) = s && let Some(i) = world.resource_mut::<Scripts>().list.iter_mut().find(|i| i.id == id && i.path == s.path) {
        if let Some(mut m) = i.this.write_lock::<Map>() { m.insert("params".into(), rhai::serde::to_dynamic(&s.params).unwrap_or_else(|_| Map::new().into())); }
        return;
    }
    detach(world, id);
    if let Some(s) = s { attach(world, id, s); }
}
/// A lista de moldes e refeita no proximo passo, para create() enxergar os novos.
pub fn refresh_templates(world: &World) { if let Some(sc) = world.get_resource::<Scripts>() { sc.shared.lock().unwrap().templates.clear(); } }

/// Script quente: recompila `path` e troca as funcoes de todos os objetos que usam esse script,
/// mantendo o `this` de cada um (vidas, pontos...). Quem tiver `on_reload()` recebe a chamada para
/// iniciar variaveis novas. Erro de compilacao: a versao anterior continua rodando e o erro vai
/// para o Console. Devolve quantos objetos trocaram.
pub fn reload(world: &mut World, path: &str, src: &str) -> Result<usize, String> {
    let engine = world.resource::<Scripts>().engine.clone();
    // A module may have changed: imports compile it again.
    world.resource::<Scripts>().modules.forget();
    let ast = match engine.compile(src) {
        Ok(mut a) => { a.set_source(path); Code::new(a) }
        Err(e) => { let m = format!("{path}: {} (the game keeps the previous version)", core::validate::parse_error(&e)); error(world, m.clone()); return Err(m) }
    };
    let sh = world.resource::<Scripts>().shared.clone();
    let mut sc = world.resource_mut::<Scripts>();
    // Sem cache antigo: um objeto criado depois (spawn) ja nasce com a versao nova.
    sc.asts.insert(path.into(), ast.clone());
    let mut list = std::mem::take(&mut sc.list);
    let has_reload = ast.has("on_reload", 0);
    let mut n = 0;
    ray::scope(world, || for inst in list.iter_mut().filter(|i| i.path == path) {
        inst.ast = ast.clone();
        n += 1;
        if !has_reload || !inst.started { continue; }
        sh.lock().unwrap().current = Some((inst.id.clone(), ast.clone()));
        let opt = CallFnOptions::new().eval_ast(false).bind_this_ptr(&mut inst.this);
        if let Err(e) = engine.call_fn_with_options::<Dynamic>(opt, &mut Scope::new(), &ast.ast, "on_reload", ()) {
            sh.lock().unwrap().error(format!("{} ({}) in on_reload: {}", inst.path, inst.id, core::validate::runtime_error(&e)));
        }
    });
    sh.lock().unwrap().current = None;
    let who: Vec<String> = list.iter().filter(|i| i.path == path).map(|i| i.id.clone()).collect();
    world.resource_mut::<Scripts>().list = list;
    if n > 0 { services_heard(world, &ast); }
    for id in who { hear(world, &id, hears(&ast)); }
    Ok(n)
}

/// Patches de script vindos do hub (editor, IA, disco, celular) viram [`reload`] no jogo rodando.
#[derive(Resource)]
struct LiveScripts(Mutex<std::sync::mpsc::Receiver<Arc<core::live::Patch>>>);
fn live_scripts(world: &mut World) {
    use forja_core::live::Change;
    let patches: Vec<_> = world.resource::<LiveScripts>().0.lock().unwrap().try_iter().collect();
    // Arquivo de idioma salvo: textos novos na hora, mantendo o idioma atual.
    let langs_changed = patches.iter().any(|p| matches!(&p.change, Change::Asset { path } | Change::Removed { path } if (path.starts_with(core::lang::DIR) || path.starts_with(core::lang::OLD_DIR)) && path.ends_with(".json")));
    // Estilo ou tema salvo: a tela repinta na hora, no jogo rodando e no editor parado.
    let styles_changed = patches.iter().any(|p| matches!(&p.change, Change::Asset { path } | Change::Removed { path } if path.starts_with("styles/") && path.ends_with(".json")));
    if styles_changed && world.contains_resource::<crate::style::Styles>() && let Some(root) = world.get_resource::<DiskRoot>().map(|d| d.0.clone()) { crate::style::reload(world, &root); }
    if langs_changed && let Some(root) = world.get_resource::<DiskRoot>().map(|d| d.0.clone()) {
        let main = core::ops::load_project(&root).map(|p| p.main_language).unwrap_or_else(|_| "pt".into());
        let now = with(world, |s| s.lang.clone());
        set_langs(world, core::lang::Langs::load(&root, &main), Some(&now));
    }
    // Arquivo de dados salvo: o proximo data() ja le o novo.
    let data_changed = patches.iter().any(|p| matches!(&p.change, Change::Asset { path } | Change::Removed { path } if path.starts_with(&format!("{}/", core::data::DIR))));
    if data_changed && let Some(root) = world.get_resource::<DiskRoot>().map(|d| d.0.clone()) { set_data(world, data::from_disk(&root)); }
    let got: Vec<(String, String)> = patches.iter()
        .filter_map(|p| match &p.change { Change::Script { path, source } => Some((path.clone(), source.clone())), _ => None }).collect();
    // Shader salvo: monta de novo na hora, parado ou rodando (o objeto parado tambem mostra o shader).
    for p in &patches {
        if let Change::Asset { path } = &p.change && path.ends_with(".wgsl") && crate::wgsl::reload(world, path) > 0 { bevy::log::info!("[shader] {path} recarregado"); }
    }
    // Parado (editando), nao ha jogo para trocar: o Jogar le o disco de novo.
    if got.is_empty() || world.contains_resource::<EditMode>() { return; }
    // Varios salvamentos seguidos do mesmo script: so o ultimo conta.
    let mut last: Vec<(String, String)> = vec![];
    for (p, s) in got { last.retain(|(q, _)| *q != p); last.push((p, s)); }
    for (p, s) in last {
        if let Ok(n) = reload(world, &p, &s) && n > 0 { bevy::log::info!("[script] {p} reloaded on {n} object(s)"); }
    }
}

const BOT: &str = "@bot";
/// Jogador automatico dos testes.
pub fn attach_bot(world: &mut World, src: &str) {
    let ast = world.resource::<Scripts>().engine.compile(src);
    match ast {
        // So funcoes rodam: sem elas o bot nao faria nada, calado.
        Ok(a) if !a.iter_functions().any(|f| matches!(f.name, "on_start" | "on_update")) => error(world, "bot: write fn on_start() { ... } or fn on_update(dt) { ... }; commands outside a function don't run".into()),
        Ok(a) => {
            let ast = Code::new(a);
            services_heard(world, &ast);
            world.resource_mut::<Scripts>().list.push(Inst { id: BOT.into(), path: "bot".into(), ast, this: Map::new().into(), started: false });
        }
        Err(e) => error(world, format!("bot: {e}")),
    }
}
pub fn has_bot(world: &World) -> bool { world.resource::<Scripts>().list.iter().any(|i| i.id == BOT) }

/// Whether the app is out of the screen, as the scripts know it, and what the test bot says (bot_app).
#[derive(Resource, Default)]
struct Front { out: bool, bot: Option<bool> }
/// The app left the screen or came back: another screen covers the game (device::away) or the phone is stopping it. By frame and
/// not by step: before it stops a game, the phone gives it one last frame, and that frame may have no step.
fn front(flow: Res<Flow>, mut life: MessageReader<AppLifecycle>, f: Res<Front>, mut stopped: Local<bool>) -> bool {
    for l in life.read() { *stopped = matches!(l, AppLifecycle::WillSuspend | AppLifecycle::Suspended); }
    f.bot.unwrap_or(*stopped || crate::device::away()) != f.out && matches!(*flow, Flow::Running)
}
/// on_app in every script. What they save and send there goes out in this same frame: there may be no other.
fn tell_front(world: &mut World) {
    let mut f = world.resource_mut::<Front>();
    f.out = !f.out;
    let state = if f.out { "background" } else { "foreground" };
    let (sh, engine) = { let s = world.resource::<Scripts>(); (s.shared.clone(), s.engine.clone()) };
    let mut list = std::mem::take(&mut world.resource_mut::<Scripts>().list);
    ray::scope(world, || for inst in list.iter_mut().filter(|i| i.started && i.ast.has("on_app", 1)) {
        let ast = inst.ast.clone();
        {
            let mut s = sh.lock().unwrap();
            if inst.id != BOT && (!s.objs.contains_key(&inst.id) || s.asleep.contains(&inst.id)) { continue; }
            s.current = Some((inst.id.clone(), ast.clone()));
        }
        invoke(&engine, &sh, None, &ast, inst, "on_app", vec![state.into()]);
    });
    { let mut s = sh.lock().unwrap(); s.current = None; s.save_again = 0; }
    world.resource_mut::<Scripts>().list = list;
    apply(world);
    save(world);
}

fn contacts(mut r: MessageReader<CollisionStart>, mut c: ResMut<Contacts>) {
    c.0.extend(r.read().map(|e| Met { who: [e.body1.unwrap_or(e.collider1), e.body2.unwrap_or(e.collider2)], shapes: [e.collider1, e.collider2] }));
}
/// A script with on_collision(other) or on_collision(other, hit).
fn hears(ast: &Code) -> bool { ast.has("on_collision", 1) || ast.has("on_collision", 2) }
/// The push that a hit gives, in N·s: what stops each of its points (or sends it back, with bounce). The push at one point changes
/// the speed at the others, so it goes around until they agree. The physics' own number (normal_impulse) does not serve: it adds the same push
/// again in each part of the step, 3 times in a fall of 5 m.
fn push(world: &World, p: &ContactPair, m: &ContactManifold) -> f32 {
    if !p.generates_constraints() { return 0.0; }
    // How much each body gives way, moving and turning, and the side it is pushed to. One that pushes do not move gives nothing.
    let bodies = [(p.body1, -m.normal), (p.body2, m.normal)].map(|(e, dir)| {
        let b = e.and_then(|e| world.get_entity(e).ok()?.get_components::<avian3d::dynamics::rigid_body::RigidBodyQueryReadOnly>().ok());
        (b.map_or((Vec3::ZERO, ComputedAngularInertia::INFINITY.inverse()), |b| (b.effective_inverse_mass(), b.effective_global_angular_inertia().inverse())), dir)
    });
    let mut gained = [(Vec3::ZERO, Vec3::ZERO); 2];
    let mut pushes = vec![0.0f32; m.points.len()];
    for _ in 0..100 {
        let mut most = 0.0f32;
        for (c, push) in m.points.iter().zip(&mut pushes) {
            let arms = [c.anchor1, c.anchor2];
            let (mut speed, mut give) = (c.normal_speed + m.restitution * c.normal_speed.min(0.0), 0.0);
            for ((((mass, turn), dir), arm), (v, w)) in bodies.into_iter().zip(arms).zip(gained) {
                speed += (v + w.cross(arm)).dot(dir);
                give += (mass * dir).dot(dir) + arm.cross(dir).dot(turn * arm.cross(dir));
            }
            if give <= 0.0 { return 0.0; }
            let more = (*push - speed / give).max(0.0) - *push;
            *push += more;
            most = most.max(more.abs());
            for ((((mass, turn), dir), arm), (v, w)) in bodies.into_iter().zip(arms).zip(&mut gained) {
                *v += mass * dir * more;
                *w += turn * arm.cross(dir) * more;
            }
        }
        if most < 1e-3 * pushes.iter().fold(0.0f32, |a, b| a.max(*b)) { break; }
    }
    pushes.iter().sum()
}
/// Where and how hard two colliders met, for on_collision(other, hit): `mine` is of who gets the event. The scripts run right
/// after the step in which they met, so the physics still has it.
fn met(world: &World, [mine, other]: [Entity; 2]) -> Map {
    let pair = world.get_resource::<ContactGraph>().and_then(|g| g.get(mine, other)).map(|(_, p)| p);
    let speed = |m: &ContactManifold| m.points.iter().fold(0.0f32, |s, p| s.max(-p.normal_speed));
    // A relief has one group of points for each side it was touched on: the fastest says where the hit was.
    let best = pair.and_then(|p| p.manifolds.iter().filter(|m| !m.points.is_empty()).max_by(|a, b| speed(a).total_cmp(&speed(b))).map(|m| (p, m)));
    let (at, normal, speed, impulse) = match best {
        // The physics points from the first to the second; here it is the side the object gets pushed to.
        Some((p, m)) => (m.points.iter().map(|c| c.point).sum::<Vec3>() / m.points.len() as f32, if p.collider1 == mine { -m.normal } else { m.normal }, speed(m), push(world, p, m)),
        None => (world.get::<GlobalTransform>(mine).map_or(Vec3::ZERO, |t| t.translation()), Vec3::ZERO, 0.0, 0.0),
    };
    let mut out = map3(at);
    out.extend([("normal".into(), map3(normal).into()), ("speed".into(), speed.into()), ("impulse".into(), impulse.into())]);
    out
}

/// O script deste objeto tem on_collision.
#[derive(Component)]
pub struct Hears;
/// Dois corpos que a fisica nao empurra so se encontram para avisar um script. Sem ninguem ouvindo, o par nem entra na conta.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Quiet<'w, 's> { bodies: Query<'w, 's, (&'static RigidBody, Has<Hears>)> }
impl CollisionHooks for Quiet<'_, '_> {
    fn filter_pairs(&self, a: Entity, b: Entity, _: &mut Commands) -> bool {
        self.bodies.get_many([a, b]).map_or(true, |p| p.iter().any(|(b, hears)| b.is_dynamic() || *hears))
    }
    /// Relief and exact models: many triangle manifolds become at most 4 (contacts.rs).
    fn modify_contacts(&self, contacts: &mut avian3d::prelude::ContactPair, _: &mut Commands) -> bool { crate::contacts::merge(&mut contacts.manifolds); true }
}
fn hear(world: &mut World, id: &str, on: bool) {
    let Some(e) = world.get_resource::<Index>().and_then(|i| i.0.get(id).copied()) else { return };
    let Ok(mut e) = world.get_entity_mut(e) else { return };
    if on { e.insert(Hears); } else { e.remove::<Hears>(); }
}

/// Objects that left the game since the last step, and the ones that came back from where `give_back` keeps them.
#[derive(Resource, Default)]
pub struct Gone { left: Vec<(Entity, String)>, back: Vec<Entity> }
/// Chamado quando um objeto deixa de existir, por qualquer caminho.
pub fn gone(mut w: bevy::ecs::world::DeferredWorld, c: bevy::ecs::lifecycle::HookContext) {
    let Some(id) = w.get::<Obj>(c.entity).map(|o| o.def.id.clone()) else { return };
    if let Some(mut g) = w.get_resource_mut::<Gone>() { g.left.push((c.entity, id)); }
}

/// Who changed place, and what is inside of it (`Shared::everyone`).
type Whereabouts = (Query<'static, 'static, Entity, (With<Obj>, Or<(Changed<Transform>, Changed<ChildOf>)>)>, Query<'static, 'static, &'static Children>, Query<'static, 'static, &'static Obj>);
#[derive(Resource)]
struct Places(Mutex<bevy::ecs::system::SystemState<Whereabouts>>);

/// Starts a step for the scripts: the objects that are new, the ones that left and the tags. Each script reads from the game the
/// objects that it asks for (`Shared::obj`), so the others cost nothing, however many they are.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // sistema do Bevy
pub fn snapshot(sc: Res<Scripts>, time: Res<Time<Fixed>>, virt: Res<Time<Virtual>>, cur: Res<Current>, mut gone: ResMut<Gone>, all: Query<(Entity, &Obj), (With<Transform>, Without<pool::Pooled>)>, new: Query<Entity, Changed<Obj>>, mut lost: RemovedComponents<ChildOf>, files: PrefabFiles) {
    let mut s = sc.shared.lock().unwrap();
    let s = &mut *s;
    s.step += 1;
    s.opened();
    for (e, id) in gone.left.drain(..) { if s.objs.get(&id).is_some_and(|o| o.entity == Some(e)) { s.drop_obj(&id); } }
    let mut todo = std::mem::take(&mut gone.back);
    if std::mem::take(&mut s.all) { todo.extend(all.iter().map(|x| x.0)); } else { todo.extend(&new); }
    for e in todo {
        let Ok((e, o)) = all.get(e) else { continue };
        let n = s.objs.entry(o.def.id.clone()).or_default();
        n.entity = Some(e);
        if s.asked != 0 && !std::mem::replace(&mut n.moved, true) { s.moved.push(e); }
        if n.tags != o.def.tags {
            for t in std::mem::replace(&mut n.tags, o.def.tags.clone()) { if let Some(v) = s.tagged.get_mut(&t) { v.remove(&o.def.id); } }
            for t in &o.def.tags { s.tagged.entry(t.clone()).or_default().insert(o.def.id.clone()); }
        }
    }
    // One minute with no question: the next one reads them all again.
    if s.step > s.asked + 3600 { s.asked = 0; s.moved.clear(); }
    if s.asked != 0 { s.moved.extend(lost.read().filter(|e| all.contains(*e))); }
    // Pausa do mundo (set_time_scale(0)): o script roda pelas telas, mas o relogio do jogo fica parado.
    if virt.relative_speed() > 0.0 { s.time += time.timestep().as_secs_f32(); }
    // O relogio de now() no run anda sempre, como o de verdade.
    s.uptime += time.timestep().as_secs_f64();
    if s.templates.is_empty() && let Some(c) = &cur.scene { s.templates = c.objects.iter().map(|o| o.id.clone()).collect(); }
    if s.prefab_read.is_none() { s.prefab_read = Some(files.reader()); }
}

/// Whether a file is among the game files: the project folder, or the asset source (`forja run`, phone).
fn game_file_exists(world: &World, path: &str) -> bool {
    if let Some(r) = world.get_resource::<DiskRoot>() { return core::ops::inside(&r.0, path).is_ok_and(|p| p.is_file()); }
    let Some(server) = world.get_resource::<AssetServer>() else { return true };
    let Ok(src) = server.get_source(bevy::asset::io::AssetSourceId::Default) else { return true };
    bevy::tasks::block_on(src.reader().read(std::path::Path::new(path))).is_ok()
}

/// Where create and take read prefab files: the project folder, or the game files on the phone.
#[derive(bevy::ecs::system::SystemParam)]
pub struct PrefabFiles<'w> { disk: Option<Res<'w, crate::DiskRoot>>, server: Option<Res<'w, AssetServer>> }
impl PrefabFiles<'_> {
    pub(crate) fn reader(&self) -> PrefabRead {
        let missing = |n: &str| format!("prefab '{n}' not found ({}/{n}{})", core::prefab::DIR, core::prefab::EXT);
        if let Some(d) = &self.disk {
            let root = d.0.clone();
            return Arc::new(move |n| core::prefab::path(&root, n).and_then(|p| std::fs::read(p).map_err(|_| missing(n))));
        }
        let Some(server) = self.server.as_deref().cloned() else { return Arc::new(move |n| Err(missing(n))) };
        Arc::new(move |n| {
            if !core::data::name_ok(n) { return Err(missing(n)); }
            let src = server.get_source(bevy::asset::io::AssetSourceId::Default).map_err(|e| e.to_string())?;
            let path = format!("{}/{n}{}", core::prefab::DIR, core::prefab::EXT);
            bevy::tasks::block_on(async {
                let mut r = src.reader().read(std::path::Path::new(&path)).await.map_err(|_| missing(n))?;
                let mut b = vec![];
                r.read_to_end(&mut b).await.map_err(|e| e.to_string())?;
                Ok(b)
            })
        })
    }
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

fn groups(world: &World, id: String) -> Vec<String> {
    let mut e = world.resource::<Index>().0.get(&id).copied();
    let mut v = vec![id];
    while let Some(p) = e.and_then(|e| world.get::<ChildOf>(e)).map(|p| p.parent()) { if let Some(o) = world.get::<Obj>(p) { v.push(o.def.id.clone()); } e = Some(p); }
    v
}
/// Chamadas marcadas que vencem neste passo.
fn due(s: &mut Shared, id: &str, dt: f32) -> Vec<String> {
    if s.timers.is_empty() { return vec![]; }
    let Some(v) = s.timers.get_mut(id) else { return vec![] };
    let mut out = vec![];
    v.retain_mut(|t| {
        t.left -= dt;
        if t.left > dt * 0.01 { return true; }
        out.push(t.f.clone());
        if let Some(n) = t.every { t.left += n.max(dt); }
        t.every.is_some()
    });
    out
}

/// Calls a function of a script that has it with this many arguments. An error goes to the Console with its place, and gives false.
fn invoke(engine: &Engine, sh: &Mutex<Shared>, clock: Option<&Mutex<crate::profiler::Clock>>, ast: &Code, inst: &mut Inst, f: &str, args: Vec<Dynamic>) -> bool {
    if !ast.has(f, args.len()) { return true; }
    let opt = CallFnOptions::new().eval_ast(true).bind_this_ptr(&mut inst.this);
    let t = clock.map(|_| bevy::platform::time::Instant::now());
    let mut found = std::mem::take(&mut *ast.found.lock().unwrap());
    let r = engine.call_fn_with_caches::<Dynamic>(opt, &mut found, &mut Scope::new(), &ast.ast, f, args);
    *ast.found.lock().unwrap() = found;
    let well = r.is_ok();
    if let Err(e) = r {
        let e = core::validate::runtime_error(&e);
        sh.lock().unwrap().error(format!("{} ({}) in {f}: {e}", inst.path, inst.id));
    }
    if let (Some(c), Some(t)) = (clock, t) { c.lock().unwrap().add(&inst.path, f, t.elapsed().as_secs_f32() * 1000.0); }
    well
}

pub fn run(world: &mut World) {
    let (taps, screen) = (std::mem::take(&mut world.resource_mut::<Input>().taps), world.resource::<Screen>().0);
    let taps = tapped(world, taps);
    let sh = world.resource::<Scripts>().shared.clone();
    {
        let mut i = world.resource_mut::<Input>();
        let mut s = sh.lock().unwrap();
        s.just = std::mem::take(&mut i.just);
        s.held = i.held.clone();
        s.axes = i.axes.clone();
        let size = screen.max(Vec2::ONE);
        s.fingers.clear();
        s.fingers.extend(i.free_touches().map(|t| Finger { id: t.id, at: t.pos / size, start: t.start / size }));
        s.pinch = i.take_pinch();
        s.screen = screen;
    }
    // Real pixels: the window's scale (2 on a Retina Mac, 3 on many phones); 1 without a window (run).
    let scale = world.query::<&Window>().iter(world).next().map_or(1.0, |w| w.scale_factor());
    sh.lock().unwrap().screen_px = screen * scale;
    let pairs = std::mem::take(&mut world.resource_mut::<Contacts>().0);
    let name = |e: Entity| world.get::<Obj>(e).map(|o| o.def.id.clone());
    let pairs: Vec<([String; 2], [Entity; 2])> = pairs.into_iter().filter_map(|t| Some(([name(t.who[0])?, name(t.who[1])?], t.shapes))).collect();
    sh.lock().unwrap().contacts += pairs.len();
    let mut touching: HashMap<&str, Vec<(&str, [Entity; 2])>> = default();
    for ([a, b], [x, y]) in &pairs {
        touching.entry(a).or_default().push((b, [*x, *y]));
        if a != b { touching.entry(b).or_default().push((a, [*y, *x])); }
    }

    // Quem recebe o fim da animacao e o objeto e tambem os grupos onde ele esta.
    let ended: Vec<(Vec<String>, String)> = { let v = std::mem::take(&mut sh.lock().unwrap().ended); v.into_iter().map(|(id, n)| (groups(world, id), n)).collect() };
    let anim_events: Vec<(Vec<String>, String)> = { let v = std::mem::take(&mut sh.lock().unwrap().anim_events); v.into_iter().map(|(id, n)| (groups(world, id), n)).collect() };

    let reached = std::mem::take(&mut sh.lock().unwrap().reached);
    let blocked = std::mem::take(&mut sh.lock().unwrap().blocked);
    let net = sh.lock().unwrap().net.drain();
    // Multiplayer (sync.rs): with no room, one look per step and nothing per script.
    let (room_on, room) = { let mut s = sh.lock().unwrap(); (s.room.on, std::mem::take(&mut s.room.events)) };
    let room: Vec<(&'static str, Dynamic)> = room.into_iter().map(|(k, v)| (k, rhai::serde::to_dynamic(&v).unwrap_or(Dynamic::UNIT))).collect();
    let (native, svc_out, paid) = {
        let mut s = sh.lock().unwrap();
        let s = &mut *s;
        // Jogo aberto por uma notificacao: pergunta uma vez, so se algum script tem on_push.
        if s.svc.pushed && s.svc.first("push") && let Err(e) = svc(s, "push.opened", serde_json::json!({}), crate::services::Ask::Push) { s.error(e.to_string()); }
        // On a phone, a game that sells something hears about the purchases that nobody waits for: one request that stays open.
        if !s.svc.config.store.products.is_empty() && s.svc.first("watch") {
            // The store may not have heard, before the game closed, about the ones that still wait for a script: it would bring them again,
            // as if they were others.
            for o in waiting(s).iter().filter(|o| o.event == "on_receipt") {
                if let Err(e) = finish_purchase(s, o.args[0].as_str().unwrap_or(""), Some(&o.args[1])) { s.error(e.to_string()); }
            }
            tell_store(s);
            if ON_PHONE && let Err(e) = svc(s, "iap.watch", serde_json::json!({}), crate::services::Ask::Watch) { s.error(e.to_string()); }
        }
        let mut all = s.device.drain();
        all.retain(|ev| s.packs.answer(ev.id, &ev.value).is_none());
        follow_device_language(s);
        let (native, mut outs) = services_split(s, all);
        let paid = purchases(s, &world.resource::<Scripts>().list, &mut outs);
        (native, outs, paid)
    };
    // Pacotes que terminaram de baixar (ou falharam): o relogio anda mesmo com o jogo em pausa.
    let packs = {
        let step = world.resource::<Time<Fixed>>().timestep().as_secs_f64();
        let mut s = sh.lock().unwrap();
        let ended = s.packs.step(step);
        for l in std::mem::take(&mut s.packs.lines) { bevy::log::info!("{l}"); if s.logs.len() < 500 { s.logs.push(l); } }
        ended
    };
    let tweens = std::mem::take(&mut sh.lock().unwrap().tween_ended);
    let regions = std::mem::take(&mut sh.lock().unwrap().regions);

    let engine = world.resource::<Scripts>().engine.clone();
    let dt = if world.resource::<Time<Virtual>>().relative_speed() > 0.0 { world.resource::<Time<Fixed>>().timestep().as_secs_f32() } else { 0.0 };
    let mut list = std::mem::take(&mut world.resource_mut::<Scripts>().list);
    // Receipts of the purchases whose on_purchase stopped with an error.
    let mut broken: Vec<serde_json::Value> = vec![];
    // Profiler (U3) on: each call is timed into its clock. Off: one None here and nothing per call.
    let clock = crate::profiler::clock(world);
    ray::scope(world, || for inst in &mut list {
        let alive = |id: &str| id == BOT || sh.lock().unwrap().objs.contains_key(id);
        if !alive(&inst.id) { continue; }
        let ast = inst.ast.clone();
        sh.lock().unwrap().current = Some((inst.id.clone(), ast.clone()));
        let answer = |inst: &mut Inst, f: &str, args: Vec<Dynamic>| invoke(&engine, &sh, clock.as_deref(), &ast, inst, f, args);
        let call = |inst: &mut Inst, f: &str, args: Vec<Dynamic>| { answer(inst, f, args); };
        for (r, on) in &regions { if alive(&inst.id) { call(inst, "on_region", vec![r.clone().into(), (if *on { "entrou" } else { "saiu" }).into()]); } }
        // Dormindo (longe da camera, region.rs): nada roda e as chamadas marcadas esperam ate acordar.
        if sh.lock().unwrap().asleep.contains(&inst.id) { continue; }
        // Multiplayer: script fields that came from the object's owner.
        let fields = if room_on { sh.lock().unwrap().room.fields_in.remove(&inst.id) } else { None };
        if let Some(f) = fields && let Some(mut m) = inst.this.write_lock::<Map>() {
            for (k, v) in f { m.insert(k.into(), rhai::serde::to_dynamic(&v).unwrap_or(Dynamic::UNIT)); }
        }
        let due = due(&mut sh.lock().unwrap(), &inst.id, dt);
        if !inst.started { inst.started = true; call(inst, "on_start", vec![]); }
        for f in due { if alive(&inst.id) { call(inst, &f, vec![]); } }
        if !alive(&inst.id) { continue; }
        call(inst, "on_update", vec![dt.into()]);
        for (other, shapes) in touching.get(inst.id.as_str()).into_iter().flatten() {
            if alive(&inst.id) { call(inst, "on_collision", vec![other.to_string().into()]); }
            if ast.has("on_collision", 2) && alive(&inst.id) { call(inst, "on_collision", vec![other.to_string().into(), met(world, *shapes).into()]); }
        }
        for (ids, n) in &ended { if ids.contains(&inst.id) && alive(&inst.id) { call(inst, "on_animation_end", vec![n.clone().into()]); } }
        // Evento do animator: a funcao do script com o nome do evento; sem ela, on_animation_event(nome).
        for (ids, n) in &anim_events {
            if !ids.contains(&inst.id) || !alive(&inst.id) { continue; }
            if let Some(st) = n.strip_prefix(crate::animator::ENTERED) { call(inst, "on_state_enter", vec![st.into()]); }
            else if ast.has(n, 0) { call(inst, n, vec![]); } else { call(inst, "on_animation_event", vec![n.clone().into()]); }
        }
        for (id, n) in &tweens {
            if *id != inst.id || !alive(&inst.id) { continue; }
            match n { Some(n) => call(inst, "on_tween_end", vec![n.clone().into()]), None => call(inst, "on_timeline_end", vec![]) }
        }
        for (id, ok) in &reached { if *id == inst.id && alive(&inst.id) { call(inst, if *ok { "on_arrive" } else { "on_no_path" }, vec![]); } }
        for (id, by) in &blocked { if *id == inst.id && alive(&inst.id) { call(inst, "on_blocked", vec![by.clone().into()]); } }
        for t in &taps { if *t == inst.id && alive(&inst.id) { call(inst, "on_tap", vec![]); } }
        for ev in &net {
            match ev {
                net::Event::Http { owner, id, status, body, .. } if *owner == inst.id && alive(&inst.id) =>
                    call(inst, "on_http", vec![(*id).into(), (*status).into(), json_or_text(body)]),
                net::Event::Ws { owner, id, kind, data, .. } if *owner == inst.id && alive(&inst.id) =>
                    call(inst, "on_ws", vec![(*id).into(), (*kind).into(), ws_dynamic(data)]),
                _ => {}
            }
        }
        for (k, v) in &room { if alive(&inst.id) { call(inst, "on_net", vec![(*k).into(), v.clone()]); } }
        for (name, st) in &packs { if alive(&inst.id) { call(inst, "on_pack", vec![name.clone().into(), st.name().into()]); } }
        // Multiplayer: our object's shared script fields that changed go with its next update.
        if room_on {
            let mut s = sh.lock().unwrap();
            let s = &mut *s;
            if s.room.on && let Some(names) = s.room.fields.get(&inst.id) && s.room.mine(&inst.id) && let Some(this) = inst.this.read_lock::<Map>() {
                let now: serde_json::Map<String, serde_json::Value> = names.iter().filter_map(|k| Some((k.clone(), rhai::serde::from_dynamic(this.get(k.as_str())?).ok()?))).collect();
                let old = s.room.fields_sent.get(&inst.id);
                let diff: serde_json::Map<String, serde_json::Value> = now.iter().filter(|(k, v)| old.and_then(|o| o.get(*k)) != Some(*v)).map(|(k, v)| (k.clone(), v.clone())).collect();
                if !diff.is_empty() { s.room.fields_out.entry(inst.id.clone()).or_default().extend(diff); s.room.fields_sent.insert(inst.id.clone(), now); }
            }
        }
        for (i, o) in svc_out.iter().enumerate() {
            let args = || o.args.iter().map(|a| if a.is_null() { Dynamic::UNIT } else { rhai::serde::to_dynamic(a).unwrap_or(Dynamic::UNIT) }).collect();
            // The receipt comes right before its purchase.
            if alive(&inst.id) && !answer(inst, o.event, args()) && o.paid() { broken.extend(svc_out[..i].iter().rfind(|x| x.event == "on_receipt").map(|x| x.args[1].clone())); }
        }
        for ev in &native {
            if ev.owner == inst.id && alive(&inst.id) {
                let v = rhai::serde::to_dynamic(&ev.value).unwrap_or(Dynamic::UNIT);
                call(inst, "on_native", vec![ev.id.into(), ev.name.clone().into(), v]);
            }
        }
    });
    {
        let mut s = sh.lock().unwrap();
        let s = &mut *s;
        s.current = None;
        for (id, receipt) in paid {
            if broken.contains(&receipt) { s.error(format!("on_purchase stopped with an error, so the store wasn't told that the game gave '{id}': this purchase comes again when the game opens")); }
            // The script may have finished it already.
            else if let Some(r) = s.svc.take_receipt(&id, Some(&receipt)) && let Err(e) = finish_purchase(s, &id, Some(&r)) { s.error(e.to_string()); }
        }
        list.retain(|i| i.id == BOT || s.objs.contains_key(&i.id));
        s.timers.retain(|id, v| !v.is_empty() && (id == BOT || s.objs.contains_key(id)));
        let objs = &s.objs;
        s.net.retain(|id| id == BOT || objs.contains_key(id));
    }
    world.resource_mut::<Scripts>().list = list;
    apply(world);
    save(world);
}

/// Corpo e collider guardados enquanto a fisica do objeto esta desligada (set_physics).
#[derive(Component)]
struct Shelved(Option<RigidBody>, Option<Collider>);
pub fn shelve(world: &mut World, e: Entity, on: bool) {
    if !on {
        if world.get::<Shelved>(e).is_some() { return; }
        let mut w = world.entity_mut(e);
        let (b, c) = (w.take::<RigidBody>(), w.take::<Collider>());
        if b.is_some() || c.is_some() { w.insert(Shelved(b, c)); }
        return;
    }
    let Some(s) = world.entity_mut(e).take::<Shelved>() else { return };
    // O corpo volta onde o objeto esta agora, sem a velocidade de antes.
    let t = joint::pose(world, e);
    let mut w = world.entity_mut(e);
    w.insert((avian3d::prelude::Position(t.translation), avian3d::prelude::Rotation(t.rotation), LinearVelocity::ZERO, AngularVelocity::ZERO));
    if let Some(c) = s.1 { w.insert(c); }
    if let Some(b) = s.0 { w.insert(b); }
}

/// Tira o objeto da vista dos scripts: foi guardado.
pub fn forget(world: &mut World, e: Entity) { if let Some(id) = world.get::<Obj>(e).map(|o| o.def.id.clone()) { world.resource_mut::<Gone>().left.push((e, id)); } }
/// It is back: the scripts see it again.
pub fn recall(world: &mut World, e: Entity) { world.resource_mut::<Gone>().back.push(e); }

fn apply(world: &mut World) {
    let (cmds, objs) = with(world, |s| { let s = &mut *s; s.maps.retain(|id, _| s.objs.contains_key(id)); (std::mem::take(&mut s.cmds), std::mem::take(&mut s.objs)) });
    // Forcas (force, force_at) deste passo, para set_velocity e set_angular_velocity nao apagarem (como no Unity: a
    // forca vale no passo de fisica, depois da velocidade pedida). Impulso continua imediato: set_velocity depois o troca.
    let mut kick: HashMap<Entity, (Vec3, Vec3)> = HashMap::new();
    for c in cmds {
        let ent = |w: &World, id: &str| w.resource::<Index>().0.get(id).copied();
        match c {
            Cmd::Spawn(t, id, p) => spawn::template(world, &t, &id, p),
            Cmd::Place(made, p) => spawn::copy(world, made, p),
            Cmd::Net(a) => crate::sync::ask(world, a),
            Cmd::Take(id, p) => pool::take(world, &id, p),
            Cmd::Give(id) => if let Some(e) = ent(world, &id) { pool::give(world, e); },
            Cmd::Crowd(id, n) => if let Some(e) = ent(world, &id) { pool::set_count(world, e, n); },
            Cmd::Hold(id, a, b, on) => paths::hold(world, &id, a, b, on),
            Cmd::Travel(id, net, to, v) => if let Some(e) = ent(world, &id) && !paths::order(world, e, &net, to, v) { with(world, |s| s.reached.push((id, false))); },
            Cmd::Destroy(id) => if let Some(e) = world.resource_mut::<Index>().0.remove(&id) {
                // Os filhos saem junto; tira tambem do indice.
                let kids: Vec<Entity> = { let mut q = world.query::<&Children>(); q.query(world).iter_descendants(e).collect() };
                world.resource_mut::<Index>().0.retain(|_, v| !kids.contains(v));
                if let Ok(e) = world.get_entity_mut(e) { e.despawn(); }
            },
            Cmd::Pos(id) | Cmd::Rot(id) | Cmd::Scale(id) if !objs.contains_key(&id) => {}
            Cmd::Pos(id) => if let Some(e) = ent(world, &id) && let Some(mut t) = world.get_mut::<Transform>(e) { t.translation = objs[&id].pos; tween::stop(world, e, Some(Field::Position)); },
            Cmd::Rot(id) => if let Some(e) = ent(world, &id) && let Some(mut t) = world.get_mut::<Transform>(e) { t.rotation = spawn::rotation(objs[&id].rot.into()); tween::stop(world, e, Some(Field::Rotation)); },
            Cmd::Scale(id) => if let Some(e) = ent(world, &id) && let Some(mut t) = world.get_mut::<Transform>(e) { t.scale = objs[&id].scale; tween::stop(world, e, Some(Field::Scale)); },
            Cmd::Vel(id) => if let (Some(e), Some(o)) = (ent(world, &id), objs.get(&id)) {
                tween::stop(world, e, Some(Field::Position));
                let k = kick.get(&e).map_or(Vec3::ZERO, |k| k.0);
                if let Some(mut v) = world.get_mut::<LinearVelocity>(e) { v.0 = o.vel + k; }
            },
            Cmd::Spin(id, r) => if let Some(e) = ent(world, &id) {
                let k = kick.get(&e).map_or(Vec3::ZERO, |k| k.1);
                if let Some(mut v) = world.get_mut::<AngularVelocity>(e) { v.0 = r + k; }
            },
            Cmd::Impulse(id, j, keep) => if let Some(e) = ent(world, &id) {
                let m = world.get::<Obj>(e).and_then(|o| o.def.components.rigidbody.as_ref().map(|b| b.mass)).unwrap_or(1.0);
                if let Some(mut v) = world.get_mut::<LinearVelocity>(e) { v.0 += j / m; if keep { kick.entry(e).or_default().0 += j / m; } }
            },
            Cmd::Text(id, t) => if let Some(e) = ent(world, &id) { for x in ui_parts(world, e) { if let Some(mut l) = world.get_mut::<bevy::prelude::Text>(x) && l.0 != t { l.0 = t.clone(); } } },
            // Chave com valores: mostra ja no idioma atual e guarda os valores para a troca de idioma (fx::words).
            Cmd::TextKey(id, key, vars) => if let Some(e) = ent(world, &id) {
                let shown = with(world, |s| fx::keyed_text(s, &key, &vars));
                for x in ui_parts(world, e) { if let Some(mut l) = world.get_mut::<bevy::prelude::Text>(x) { if l.0 != shown { l.0 = shown.clone(); } world.entity_mut(x).insert(fx::Keyed { key: key.clone(), vars: vars.clone(), shown: shown.clone() }); } }
            },
            Cmd::Bar(id, v) => if let Some(e) = ent(world, &id) { for x in ui_parts(world, e) { if let Some(mut b) = world.get_mut::<fx::BarFill>(x) { b.0 = v; } } },
            Cmd::Style(id, n) => match crate::style::check_style(world, &n) {
                Ok(n) => if let Some(e) = ent(world, &id) { crate::style::set_style(world, e, &n); },
                Err(m) => error(world, format!("set_style({id}): {m}")),
            },
            Cmd::Theme(n) => if let Err(m) = crate::style::set_theme(world, &n) { error(world, m); },
            Cmd::Enabled(id, on) => if let Some(e) = ent(world, &id) { crate::style::set_enabled(world, e, on); },
            Cmd::Visible(id, v) => if let Some(e) = ent(world, &id) {
                let vis = if v { Visibility::Inherited } else { Visibility::Hidden };
                world.entity_mut(e).insert(vis);
                let parts: Vec<Entity> = world.get::<fx::Owns>(e).map(|o| o.iter().collect()).unwrap_or_default();
                for p in parts { world.entity_mut(p).insert(vis); }
            },
            Cmd::Color(id, col) => if let (Some(e), Some(c)) = (ent(world, &id), core::parse_color(&col)) {
                let def = world.get::<Obj>(e).and_then(|o| o.def.components.mesh.clone());
                if let Some(mut m) = def {
                    // The objects of one color share a material.
                    tween::untint(world, e);
                    m.color = col;
                    let h = spawn::mesh_material(world, &m);
                    // Guarda a cor pedida: color() le, color_to sai dela e o fade nao volta para a cor da cena.
                    world.entity_mut(e).insert((tween::Tint(c.into()), MeshMaterial3d(h)));
                    // Trocar a cor de um objeto meio transparente mantem a transparencia.
                    if let Some(a) = world.get::<fade::Opacity>(e).map(|a| a.0) { world.entity_mut(e).remove::<fade::Opacity>(); fade::set(world, e, a); }
                    screen::dye(world, e, c.into());
                } else {
                    tween::stop(world, e, Some(Field::Color));
                    tween::paint(world, e, c.into());
                }
            },
            Cmd::Emit(id, n) => if let Some(e) = ent(world, &id) { crate::particles::burst(world, e, n); },
            Cmd::Effect(id, p) => if let Some(e) = ent(world, &id) { crate::particles::shot(world, e, &id, &p); },
            Cmd::SetEmitter(id, p) => if let Some(e) = ent(world, &id) { crate::particles::set_preset(world, e, &id, &p); },
            Cmd::EmitterOn(id, on) => if let Some(e) = ent(world, &id) { crate::particles::set_on(world, e, on); },
            Cmd::Wind(v) => crate::particles::set_wind(world, v),
            Cmd::Drive(id, v) => if let Some(e) = ent(world, &id) && let Some(mut c) = world.get_mut::<vehicle::Vehicle>(e) {
                (c.throttle, c.steer, c.brake) = (v.x.clamp(-1.0, 1.0), v.y.clamp(-1.0, 1.0), v.z.clamp(0.0, 1.0));
                // Quem pega o volante dispensa o motorista.
                world.entity_mut(e).remove::<life::Mover>();
                if let Some(mut d) = world.get_mut::<driver::Driver>(e) && d.driving() { d.go(None, None); }
            },
            Cmd::Car(id, f) => if let Some(e) = ent(world, &id) && let Some(mut c) = world.get_mut::<vehicle::Vehicle>(e) { f(&mut c); },
            Cmd::Part(id, name, p) => if let Some(e) = ent(world, &id) { parts::order(world, e, &name, p); },
            Cmd::ImpulseAt(id, at, j, keep) => if let Some(e) = ent(world, &id) && let (Some(m), Some(i), Some(c)) = (world.get::<ComputedMass>(e).map(|m| m.inverse()), world.get::<ComputedAngularInertia>(e).copied(), world.get::<ComputedCenterOfMass>(e).map(|c| c.0)) {
                let t = joint::pose(world, e);
                let turn = i.rotated(t.rotation).inverse() * (at - (t.translation + t.rotation * c)).cross(j);
                if let Some(mut v) = world.get_mut::<LinearVelocity>(e) { v.0 += j * m; if keep { kick.entry(e).or_default().0 += j * m; } }
                if let Some(mut v) = world.get_mut::<AngularVelocity>(e) { v.0 += turn; if keep { kick.entry(e).or_default().1 += turn; } }
            },
            Cmd::Parent(id, to) => if let Some(e) = ent(world, &id) {
                // Fica no mesmo lugar do mundo; set_position e set_rotation passam a contar a partir do pai.
                let me = joint::pose(world, e);
                let up = ent(world, &to);
                let local = up.map_or(me, |p| { let m = joint::pose(world, p).to_matrix().inverse() * me.to_matrix(); Transform::from_matrix(m) });
                match up { Some(p) => { world.entity_mut(e).insert(ChildOf(p)); } None => { world.entity_mut(e).remove::<ChildOf>(); } }
                if let Some(mut t) = world.get_mut::<Transform>(e) { *t = local; }
            },
            Cmd::Physics(id, on) => if let Some(e) = ent(world, &id) { shelve(world, e, on); },
            Cmd::Model(id, path) => if let Some(e) = ent(world, &id) {
                let mut m = world.get::<Obj>(e).and_then(|o| o.def.components.model.clone()).unwrap_or_default();
                // Repetir o mesmo modelo nao recarrega: pode ficar em on_update.
                if m.path != path {
                    m.path = path;
                    if let Some(mut o) = world.get_mut::<Obj>(e) { o.def.components.model = Some(m.clone()); }
                    spawn::model(world, e, &m);
                }
            },
            Cmd::Live(id, g, speed) => if let Some(e) = ent(world, &id) { life::order(world, e, g, speed); },
            Cmd::Attach(id, to) => if let Some(e) = ent(world, &id) && let Some(mut j) = world.get::<Obj>(e).and_then(|o| o.def.components.joint.clone()) {
                j.to = Some(to);
                joint::attach(world, e, &j);
            },
            Cmd::Joint(id, j) => if let Some(e) = ent(world, &id) { joint::attach(world, e, &j); },
            Cmd::Split(o) => { let o = Def::from(*o); spawn::object(world, o.clone()); parts::place(world, &o); spawn::join(world, &o); }
            Cmd::Detach(id) => if let Some(e) = ent(world, &id) { joint::cut(world, e); },
            Cmd::Tween(id, p) => if let Some(e) = ent(world, &id) { tween::start(world, e, *p); },
            Cmd::Timeline(id, on) => if let Some(e) = ent(world, &id) { if on { timeline::play(world, e); } else { timeline::stop(world, e); } },
            Cmd::Stop(id) => if let Some(e) = ent(world, &id) {
                life::stop(world, e);
                if let Some(mut d) = world.get_mut::<driver::Driver>(e) && d.driving() { d.go(None, None); if let Some(mut c) = world.get_mut::<vehicle::Vehicle>(e) { (c.throttle, c.steer, c.brake) = (0.0, 0.0, 1.0); } }
                tween::stop(world, e, None); timeline::stop(world, e); if let Some(mut a) = world.get_mut::<nav::Agent>(e) && a.goal().is_some() { a.go(None, None); if let Some(mut v) = world.get_mut::<LinearVelocity>(e) { v.0 = Vec3::ZERO; } } },
            Cmd::Trail(id, on) => if let Some(e) = ent(world, &id) && let Some(mut t) = world.get_mut::<trail::Trail>(e) { t.on = on; },
            Cmd::Anim(id, n, fade, once) => if let Some(e) = ent(world, &id) && let Some(mut a) = world.get_mut::<anim::Anim>(e) { a.play(&n, fade, once); },
            Cmd::AnimSpeed(id, v) => if let Some(e) = ent(world, &id) { anim::speed(world, e, v); },
            Cmd::AnimSet(id, n) => if let Some(e) = ent(world, &id) && let Err(m) = anim::set_animation_set(world, e, &n) { with(world, |s| s.errors.push(format!("{id}: {m}"))); },
            Cmd::Ik(id, bone, c) => if let Some(e) = ent(world, &id) && let Err(m) = ik::change(world, e, &bone, c) { with(world, |s| s.errors.push(format!("{id}: {m}"))); },
            Cmd::Spring(id, bone, c) => if let Some(e) = ent(world, &id) && let Err(m) = springs::change(world, e, &bone, &c) { with(world, |s| s.errors.push(format!("{id}: {m}"))); },
            Cmd::Param(id, n, v) => if let Some(e) = ent(world, &id) && let Err(m) = crate::animator::set_param(world, e, &n, v) { with(world, |s| s.errors.push(format!("{id}: set_param: {m}"))); },
            Cmd::Trigger(id, n) => if let Some(e) = ent(world, &id) && let Err(m) = crate::animator::set_trigger(world, e, &n) { with(world, |s| s.errors.push(format!("{id}: set_trigger: {m}"))); },
            Cmd::LayerWeight(id, l, v) => if let Some(e) = ent(world, &id) && let Err(m) = crate::animator::set_layer_weight(world, e, &l, v) { with(world, |s| s.errors.push(format!("{id}: set_layer_weight: {m}"))); },
            Cmd::Shape(id, n, v) => if let Some(e) = ent(world, &id) { crate::animator::set_shape(world, e, &n, v); },
            Cmd::Flip(id, x, y) => if let Some(e) = ent(world, &id) && let Some(mut a) = world.get_mut::<anim::Anim>(e) { a.flip(x, y); },
            Cmd::Go(id, g, speed) => if let Some(e) = ent(world, &id) {
                world.entity_mut(e).remove::<life::Mover>();
                if let Some(mut a) = world.get_mut::<nav::Agent>(e) { a.go(Some(g), speed); a.stop_at(None); }
            },
            Cmd::Tiles(id) => if let Some(e) = ent(world, &id) { tilemap::refresh(world, e, &id); },
            Cmd::Motor(id, v) => if let Some(e) = ent(world, &id) { joint::motor(world, e, Some(v)); },
            Cmd::RideHeight(id, h) => if let Some(e) = ent(world, &id) && let Some(mut c) = world.get_mut::<vehicle::Vehicle>(e) { c.lift(h.clamp(-0.5, 1.0)); },
            Cmd::Sound(id, mut s, at) => {
                s.place = match at { Place::Everywhere => sound::Place::Everywhere, Place::Point(p) => sound::Place::Point(p), Place::Object(o) => match ent(world, &o) { Some(e) => sound::Place::Object(e), None => continue } };
                sound::play(world, id, *s, false);
            }
            Cmd::SoundChange(v, c) => if let Some(i) = voice(world, &v) { world.resource_mut::<sound::Sounds>().change(i, c); },
            Cmd::SoundStop(v, secs) => if let Some(i) = voice(world, &v) { world.resource_mut::<sound::Sounds>().stop(i, secs); },
            Cmd::Music(id, s) => sound::music(world, id, *s),
            Cmd::MusicStop(secs) => { let mut s = world.resource_mut::<sound::Sounds>(); if let Some((i, _)) = s.music() { s.stop(i, secs); } }
            Cmd::Channel(c, v, secs) => sound::channel_volume(world, &c, v, secs),
            Cmd::SoundPause(on) => sound::pause_all(world, on),
            Cmd::Camera(o) => rig::order(world, o),
            Cmd::Visual(p) => crate::visual::set_visual(world, core::Visual { preset: p, ..default() }, true),
            Cmd::Ui(f) => f(world),
            Cmd::Hour(h) => crate::visual::set_time_of_day(world, h),
            Cmd::Flicker(id, k, f, v) => if let Some(e) = ent(world, &id) { crate::visual::set_flicker(world, e, k, v, f.clamp(0.0, 1.0)); },
            Cmd::Quality(q) => crate::visual::set_quality(world, q),
            Cmd::RenderScale(v) => crate::render_scale::set(world, v),
            Cmd::Decal(r) => crate::decal::add(world, *r),
            Cmd::ClearDecals => crate::decal::clear_scripted(world),
            Cmd::Material(id, part, patch) => if let Some(e) = ent(world, &id) && let Err(m) = crate::material::change(world, e, &part, patch.as_ref()) { with(world, |s| s.errors.push(format!("{id}: {m}"))); },
            Cmd::ShaderParam(id, name, v) => if let Some(e) = ent(world, &id) && let Err(m) = crate::wgsl::set_param(world, e, &name, v) { with(world, |s| s.errors.push(format!("{id}: {m}"))); },
        }
    }
    with(world, |s| s.objs = objs);
}
fn voice(world: &World, v: &Voice) -> Option<i64> {
    match v { Voice::Id(i) => Some(*i), Voice::Object(id) => world.resource::<sound::Sounds>().of(ent_of(world, id)?) }
}
fn sound_map(i: Option<sound::Info>) -> Map {
    let i = i.unwrap_or_default();
    Map::from([("file".into(), i.file.into()), ("playing".into(), i.playing.into()), ("position".into(), i.position.into()), ("length".into(), i.length.into()), ("volume".into(), i.volume.into()), ("pitch".into(), i.pitch.into()),
        ("level".into(), i.level.into()), ("beat".into(), (i.beat as rhai::INT).into()), ("beat_phase".into(), i.beat.fract().into()), ("doppler".into(), i.doppler.into())])
}
fn ui_parts(world: &World, e: Entity) -> Vec<Entity> {
    let Some(o) = world.get::<fx::Owns>(e) else { return vec![] };
    o.iter().flat_map(|x| std::iter::once(x).chain(world.get::<Children>(x).into_iter().flat_map(|c| c.iter()))).collect()
}

/// The phone's clipboard refuses about 1 MB; no game text gets near this.
const COPY_MAX: usize = 100_000;
const SAVED_VIBRATION: &str = "@vibracao";
/// Key of the saved progress with the quality that the game asked for when it opened.
const SAVED_QUALITY: &str = "@quality";
/// The first second of the game, in steps: a quality that is asked for in it is the one that the game opens with.
const OPENING: u64 = 60;
/// The quality of the last opening. A game sets the one that the player chose in its first step, after the first scene was already
/// prepared with another one, and every shader was made twice. The next opening starts with it.
pub(crate) fn opening_quality(world: &World) -> Option<core::Quality> { with(world, |s| core::Quality::from_name(s.saves.get(SAVED_QUALITY)?.as_str()?)) }
impl Shared {
    fn opens_with(&mut self, name: &str) {
        if self.step > OPENING { return; }
        self.quality_asked = true;
        if self.saves.get(SAVED_QUALITY).and_then(|v| v.as_str()) != Some(name) { self.saves.insert(SAVED_QUALITY.into(), name.into()); self.saves_dirty = true; }
    }
    /// The game no longer asks for one when it opens: back to the one of the device.
    fn opened(&mut self) {
        if self.step != OPENING + 1 || self.quality_asked || self.saves.remove(SAVED_QUALITY).is_none() { return; }
        self.saves_dirty = true;
        self.cmds.push(Cmd::Quality(crate::visual::QualityLevel::of(&self.hardware).0));
    }
}
fn vibration_on(s: &Shared) -> bool { s.saves.get(SAVED_VIBRATION).and_then(|v| v.as_bool()).unwrap_or(true) }
fn vibrate(s: &mut Shared, force: f32, ms: u32) -> R<()> {
    if !force.is_finite() { return Err("invalid vibration strength".into()); }
    if !vibration_on(s) || force <= 0.0 { return Ok(()); }
    let now = s.time;
    if let Some(l) = s.device.vibrate(now, force, ms) { bevy::log::info!("{l}"); if s.logs.len() < 500 { s.logs.push(l); } }
    Ok(())
}
const ON_PHONE: bool = cfg!(any(target_os = "android", target_os = "ios"));
/// A line of the engine itself in the next crash report, like `crash_log` of the scripts.
pub(crate) fn crash_log(world: &World, text: &str) {
    if let Some(s) = world.get_resource::<Scripts>() { let _ = svc(&mut s.shared.lock().unwrap(), "crash.log", serde_json::json!({"text": text}), crate::services::Ask::Silent); }
}
/// Pedido de servico do celular (services.rs): sem dono, a resposta vira on_ad, on_receipt, on_purchase, on_login ou on_push.
/// No computador, sem resposta escolhida pelo bot, vale a do modo teste.
fn svc(s: &mut Shared, name: &'static str, data: serde_json::Value, ask: crate::services::Ask) -> R<i64> {
    let test = !ON_PHONE;
    // Test mode: the bot's answer or the simulated one, with the fake tokens and receipts a real store would send.
    let bot = if test { s.device.answers.get(name).cloned() } else { None };
    if test {
        let o = owned(s);
        let base = bot.clone().unwrap_or_else(|| s.svc.simulated(name, &data, &o));
        let a = s.svc.test_values(name, &data, base, &o);
        s.device.answers.insert(name.into(), a);
    }
    let r = s.device.call("", name, data, None, None);
    if test { match bot { Some(b) => { s.device.answers.insert(name.into(), b); } None => { s.device.answers.remove(name); } } }
    let (id, line) = r?;
    if let Some(l) = line { bevy::log::info!("{l}"); if s.logs.len() < 500 { s.logs.push(l); } }
    s.svc.pending.insert(id, ask);
    Ok(id)
}
fn track(s: &mut Shared, name: &str, params: serde_json::Value) -> R<()> {
    if !crate::services::event_name_ok(name) { return Err(format!("track: '{name}' must be snake_case (lowercase letters, numbers and _), up to 40 letters, like level_complete").into()); }
    svc(s, "analytics.event", serde_json::json!({"name": name, "params": params}), crate::services::Ask::Silent).map(|_| ())
}
/// Consentimento (UMP e ATT) antes do primeiro anuncio do jogo.
fn consent(s: &mut Shared) -> R<()> {
    if s.svc.first("consent") { svc(s, "consent.ask", serde_json::json!({}), crate::services::Ask::Consent)?; }
    Ok(())
}
fn show_ad(s: &mut Shared, t: &str, place: &str) -> R<()> {
    use crate::services as sv;
    sv::check_one("ad type", t, &sv::AD_TYPES)?;
    sv::check_one("banner place", place, &sv::AD_PLACES)?;
    if no_ads(s, t)? {
        // The game goes on as if the player had closed it.
        if t != "banner" { s.svc.outs.push(sv::Out { event: "on_ad", args: vec![t.into(), "closed".into()] }); }
        return Ok(());
    }
    consent(s)?;
    let mut data = serde_json::json!({"type": t});
    if t == "banner" { s.svc.banner = true; data["place"] = place.into(); }
    svc(s, "ad.show", data, sv::Ask::Ad(t.into())).map(|_| ())
}
/// The player has the product that takes away the banner and the interstitial (services::NO_ADS).
fn no_ads(s: &mut Shared, t: &str) -> R<bool> {
    use crate::services::NO_ADS;
    if t == "rewarded" || s.svc.kind(NO_ADS).is_none() { return Ok(false); }
    owns(s, NO_ADS)
}
/// The first time, asks the store too: the player may have bought it on another phone.
fn owns(s: &mut Shared, id: &str) -> R<bool> {
    if s.svc.first("owned") { svc(s, "iap.owned", serde_json::json!({}), crate::services::Ask::Owned)?; }
    Ok(owned(s).iter().any(|x| x == id))
}
/// Uses up (consumable) or confirms the purchase in the store, as soon as the progress is on the disk (save). `which` = the receipt of
/// one of them, also from another session; without it, the oldest that waits.
fn finish_purchase(s: &mut Shared, id: &str, which: Option<&serde_json::Value>) -> R<()> {
    let Some(kind) = s.svc.kind(id) else { return Err(format!("product '{id}' isn't in services.store.products of forja.json; it has: {}", s.svc.product_ids().join(", ")).into()) };
    let receipt = s.svc.take_receipt(id, which).or_else(|| which.cloned());
    s.svc.closing.push(serde_json::json!({"id": id, "kind": kind, "receipt": receipt}));
    Ok(())
}
fn load_ad(s: &mut Shared, t: &str) -> R<()> {
    if !s.svc.needs_load(t) { return Ok(()); }
    consent(s)?;
    s.svc.loading(t);
    svc(s, "ad.load", serde_json::json!({"type": t}), crate::services::Ask::AdLoad(t.into())).map(|_| ())
}
/// Compras permanentes e assinaturas ja feitas, gravadas no aparelho.
fn owned(s: &Shared) -> Vec<String> {
    s.saves.get(crate::services::OWNED_KEY).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
}
/// Respostas dos servicos: atualiza o estado e devolve os eventos para os scripts; o resto vai para on_native.
fn services_split(s: &mut Shared, all: Vec<crate::device::Event>) -> (Vec<crate::device::Event>, Vec<crate::services::Out>) {
    let mut outs = std::mem::take(&mut s.svc.outs);
    let mut rest = vec![];
    s.svc.now = s.uptime;
    for ev in all {
        let Some(ask) = s.svc.pending.remove(&ev.id) else { rest.push(ev); continue };
        // Nobody reads this answer in a script: what went wrong goes to the Console, once for each reason.
        if ev.value["ok"] == false && let Some(e) = ev.value["error"].as_str() && s.svc.told.insert(format!("{} {}", ev.name, e.split(':').next().unwrap_or(e))) {
            let l = format!("phone: {}: {e}", ev.name);
            bevy::log::warn!("{l}");
            if s.logs.len() < 500 { s.logs.push(l); }
        }
        let o = owned(s);
        let r = s.svc.handle(ask, &ev.value, &o);
        if let Some(list) = r.owned { s.saves.insert(crate::services::OWNED_KEY.into(), serde_json::json!(list)); s.saves_dirty = true; }
        // On a computer there is no store to watch: bot_late_purchase answers once.
        for (name, data, ask) in r.then.into_iter().filter(|t| ON_PHONE || t.0 != "iap.watch") { if let Err(e) = svc(s, name, data, ask) { s.error(e.to_string()); } }
        outs.extend(r.outs);
    }
    (rest, outs)
}
/// Paid purchases on their way to the scripts. None is lost: with no script to hear it now (the scene is changing), it waits. Gives the
/// ones the engine finishes in the store after this step, with their receipts, because no script checks them and there is no server to
/// wait for.
fn purchases(s: &mut Shared, list: &[Inst], outs: &mut Vec<crate::services::Out>) -> Vec<(String, serde_json::Value)> {
    use crate::services::{Out, WAITING_KEY};
    // LEVE: what waits is looked at twice per second.
    if !s.svc.unheard.is_empty() && s.step.is_multiple_of(30) { outs.splice(0..0, std::mem::take(&mut s.svc.unheard)); }
    if !outs.iter().any(Out::paid) { return vec![]; }
    let heard = list.iter().any(|i| i.ast.has("on_purchase", 2) && (i.id == BOT || s.objs.contains_key(&i.id) && !s.asleep.contains(&i.id)));
    // What the engine itself remembers (owns) is delivered even with nobody to hear it. With no script at all the scene is still coming, and
    // it may be the one that knows about the server. The receipt comes right before its purchase.
    let mut done = vec![];
    if !s.svc.server && !list.is_empty() {
        let kept = |id: &str| s.svc.kind(id).is_some_and(|k| k != core::services::ProductKind::Consumable);
        for (r, o) in outs.iter().zip(outs.iter().skip(1)).filter(|(r, o)| r.event == "on_receipt" && o.paid()) {
            if let Some(id) = o.args[0].as_str().filter(|id| heard || kept(id)) { done.push((id.to_string(), r.args[1].clone())); }
        }
    }
    if !heard {
        let mut again = false;
        for o in outs.extract_if(.., |o| o.event == "on_receipt" || o.paid()) {
            // A payment that already waits, and that the store brought once more.
            if o.event == "on_receipt" { again = s.svc.unheard.iter().any(|x| x.event == o.event && crate::services::same(&x.args[1], &o.args[1])); }
            if !again { s.svc.unheard.push(o); }
        }
    }
    // The store doesn't send again what the engine finished: until a script hears it, it stays with the progress.
    let old = s.saves.remove(WAITING_KEY);
    let ours: Vec<serde_json::Value> = done.iter().map(|(id, _)| id.as_str().into()).chain(old.iter().flat_map(Out::back).map(|o| o.args[0].clone())).collect();
    let now: Vec<_> = s.svc.unheard.iter().filter(|o| ours.contains(&o.args[0])).map(Out::kept).collect();
    let now = (!now.is_empty()).then(|| serde_json::Value::from(now));
    s.saves_dirty |= now != old;
    if let Some(v) = now { s.saves.insert(WAITING_KEY.into(), v); }
    done
}
/// The purchases that the engine finished and no script heard yet, from the progress.
fn waiting(s: &Shared) -> Vec<crate::services::Out> { s.saves.get(crate::services::WAITING_KEY).map(crate::services::Out::back).unwrap_or_default() }
/// Tells the store about the purchases that the game gave. Only when what it gave is on the disk.
fn tell_store(s: &mut Shared) {
    if s.saves_dirty { return; }
    for d in std::mem::take(&mut s.svc.closing) { if let Err(e) = svc(s, "iap.finish", d, crate::services::Ask::Silent) { s.error(e.to_string()); } }
}

/// Mapa de pack_state.
fn pack_map(i: &crate::packs::Info) -> Map {
    Map::from([("state".into(), i.state.name().into()), ("progress".into(), Dynamic::from(i.progress as rhai::FLOAT)), ("ready".into(), (i.state == crate::packs::St::Ready).into()),
        ("bytes".into(), (i.bytes as i64).into()), ("total".into(), (i.total as i64).into()), ("error".into(), i.error.clone().into())])
}
/// Pacotes do forja.json. No celular, pede ao aparelho o estado dos que nao sao de instalacao ("pack.states"):
/// o app do Modo de teste serve a qualquer projeto e so sabe os nomes por aqui.
pub fn set_packs(s: &mut Shared, packs: &[core::native::AssetPack]) {
    let ask = s.packs.set(packs);
    if ask.is_empty() { return; }
    match s.device.call("", "pack.states", serde_json::json!({"names": ask}), None, None) {
        Ok((id, _)) => { s.packs.asks.insert(id, String::new()); }
        Err(e) => s.error(format!("phone: pack.states: {e}")),
    }
}
/// Depois de pack_load e pack_unload: pedido ao aparelho (sem dono, sobrevive a troca de cena) ou linha do Console.
fn pack_todo(s: &mut Shared, name: &str, t: crate::packs::Todo) -> R<()> {
    match t {
        crate::packs::Todo::Nothing => {}
        crate::packs::Todo::Line(l) => { bevy::log::info!("{l}"); if s.logs.len() < 500 { s.logs.push(l); } }
        crate::packs::Todo::Native(n) => { let (id, _) = s.device.call("", n, serde_json::json!({"name": name}), None, None)?; s.packs.asks.insert(id, name.into()); }
    }
    Ok(())
}

/// Pedido ao lado nativo; a resposta chega em on_native do script que pediu.
fn native(s: &mut Shared, name: &str, data: serde_json::Value, image: Option<&str>) -> R<i64> {
    let Some((owner, _)) = &s.current else { return Err("the phone only answers inside a script".into()) };
    let owner = owner.clone();
    let gallery = (!s.cam.shot_dir.is_empty()).then(|| std::path::Path::new(&s.cam.shot_dir).join("gallery"));
    let (id, line) = s.device.call(&owner, name, data, image, gallery)?;
    if let Some(l) = line { bevy::log::info!("{l}"); if s.logs.len() < 500 { s.logs.push(l); } }
    Ok(id)
}

/// set_lens_shift: deslocamento de lente da camera do jogo ou de uma camera virtual (unidades de tela, -2 a 2).
fn lens_shift(s: &mut Shared, id: &str, x: &Dynamic, y: &Dynamic, secs: f32) -> R<()> {
    s.known(id)?;
    let v = Vec2::new(num(x)?, num(y)?);
    if !v.is_finite() || v.abs().max_element() > 2.0 { return Err(format!("set_lens_shift: use -2 to 2 (screen units: 0.3 moves the picture up 15% of the screen), got {}, {}", v.x, v.y).into()); }
    s.cmds.push(Cmd::Camera(rig::Order::LensShift(id.into(), v, if secs.is_finite() { secs.max(0.0) } else { 0.0 })));
    Ok(())
}

/// Caminho da foto na pasta de capturas (rig::Info.shot_dir), so com letras, numeros, - e _ no nome.
fn screenshot(s: &mut Shared, name: &str) -> R<String> {
    let clean: String = name.trim_end_matches(".png").chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
    if clean.is_empty() { return Err("screenshot: the name is empty".into()); }
    if s.cam.shot_dir.is_empty() { return Err("screenshot: this game has no folder to save pictures".into()); }
    let path = std::path::Path::new(&s.cam.shot_dir).join(format!("{clean}.png"));
    s.cmds.push(Cmd::Camera(rig::Order::Screenshot(path.clone())));
    Ok(path.to_string_lossy().into())
}

/// Arquivo do progresso do jogo (save e load), na pasta de dados do app.
const SAVE_FILE: &str = "save.json";
/// Maior arquivo que read_app_file le de uma vez.
const APP_FILE_MAX: u64 = 32 * 1_048_576;

fn save_path(_world: &World) -> Option<std::path::PathBuf> {
    #[cfg(target_os = "android")]
    { return bevy::android::ANDROID_APP.get()?.internal_data_path().map(|p| p.join(SAVE_FILE)); }
    #[cfg(target_os = "ios")]
    { return Some(std::path::PathBuf::from(std::env::var_os("HOME")?).join("Documents").join(SAVE_FILE)); }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    { Some(_world.get_resource::<DiskRoot>().map(|d| d.0.join(".forja")).or_else(|| std::env::var_os("FORJA_SAVE_DIR").map(Into::into))?.join(SAVE_FILE)) }
}

/// Pastas de dados do proprio app, para ler arquivos deixados por uma versao antiga (outro motor) no mesmo id de loja.
/// - Android: a interna (getFilesDir, /data/data/<pacote>/files) e a externa do app (getExternalFilesDir,
///   /storage/emulated/0/Android/data/<pacote>/files, onde o Unity grava o persistentDataPath na maioria dos aparelhos).
///   As duas sao so do pacote e ficam quando o app e atualizado pela loja; somem so ao desinstalar.
/// - iPhone: Documents do app (o mesmo do Application.persistentDataPath do Unity), que fica na atualizacao pela loja.
/// - Computador, editor e `forja run`: `.forja/app_files/` do projeto (ou FORJA_SAVE_DIR/app_files), para testar.
fn app_dirs(_world: &World) -> Vec<std::path::PathBuf> {
    #[cfg(target_os = "android")]
    { return bevy::android::ANDROID_APP.get().map(|a| [a.internal_data_path(), a.external_data_path()].into_iter().flatten().collect()).unwrap_or_default(); }
    #[cfg(target_os = "ios")]
    { return std::env::var_os("HOME").map(|h| vec![std::path::PathBuf::from(h).join("Documents")]).unwrap_or_default(); }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    { _world.get_resource::<DiskRoot>().map(|d| d.0.join(".forja")).or_else(|| std::env::var_os("FORJA_SAVE_DIR").map(Into::into)).map(|d| vec![d.join("app_files")]).unwrap_or_default() }
}

/// Nome de um arquivo da pasta de dados do app: relativo, sem `..`, sem `/` no comeco e sem `\\`.
fn app_name(name: &str) -> R<&std::path::Path> {
    let p = std::path::Path::new(name);
    let ok = !name.is_empty() && !name.contains('\\') && p.components().all(|c| matches!(c, std::path::Component::Normal(_)));
    if ok { Ok(p) } else { Err(format!("app file '{name}': use a name inside the app's folder, like \"save.dat\" or \"data/player.json\" (no .., no / at the start)").into()) }
}
/// O arquivo na primeira pasta de dados que o tiver.
fn app_file(s: &Shared, name: &str) -> R<Option<std::path::PathBuf>> {
    let p = app_name(name)?;
    Ok(s.app_dirs.iter().map(|d| d.join(p)).find(|f| f.is_file()))
}
pub fn load_saves(world: &mut World) {
    // `forja run` ja disse a pasta (auto.rs): fica a dele.
    let (dirs, prefs) = (app_dirs(world), app_prefs_dir(world));
    with(world, |s| {
        if s.app_dirs.is_empty() { s.app_dirs = dirs }
        if s.app_prefs_dir.is_none() { s.app_prefs_dir = prefs }
    });
    if !world.contains_resource::<Sandbox>()
        && let Some(v) = save_path(world).and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()) { with(world, |s| { s.saves = v; s.svc.unheard = waiting(s); }); }
    // Rodando de uma pasta (editor, `forja run`): os idiomas vem direto do disco.
    if let Some(root) = world.get_resource::<DiskRoot>().map(|d| d.0.clone()) {
        with(world, |s| s.device.root = Some(root.clone()));
        let main = core::ops::load_project(&root).map(|p| p.main_language).unwrap_or_else(|_| "pt".into());
        set_langs(world, core::lang::Langs::load(&root, &main), None);
        set_data(world, data::from_disk(&root));
        if let Ok(p) = core::ops::load_project(&root) { with(world, |s| { set_packs(s, &p.android.asset_packs); s.svc.config = p.services; }); }
    }
}

/// Troca os arquivos de data/; erro de JSON vai para o Console com arquivo e linha.
pub fn set_data(world: &World, files: Vec<(String, String)>) { with(world, |s| for e in s.data.set(files) { s.error(e); }); }

/// Chave do progresso gravado com o idioma escolhido pelo jogador.
const SAVED_LANG: &str = "@idioma";

/// Idioma do aparelho, como "pt-BR" (device.rs: o do celular, senao o do sistema).
fn device_language() -> Option<String> { crate::device::language() }
/// Where the phone keeps the small values of this app (app_prefs.rs); on the computer, a folder of the project, to test.
fn app_prefs_dir(_world: &World) -> Option<std::path::PathBuf> {
    #[cfg(target_os = "android")]
    { return Some(bevy::android::ANDROID_APP.get()?.internal_data_path()?.parent()?.join("shared_prefs")); }
    #[cfg(target_os = "ios")]
    { return Some(std::path::PathBuf::from(std::env::var_os("HOME")?).join("Library/Preferences")); }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    { Some(_world.get_resource::<DiskRoot>().map(|d| d.0.join(".forja")).or_else(|| std::env::var_os("FORJA_SAVE_DIR").map(Into::into))?.join("app_prefs")) }
}


/// A pessoa trocou o idioma do celular com o jogo aberto: segue o aparelho, a nao ser que o jogador tenha
/// escolhido um idioma no jogo (`@idioma` gravado). Sem troca: so le um atomico.
fn follow_device_language(s: &mut Shared) {
    if !s.device.language_moved() || s.device.lang_pinned || s.saves.contains_key(SAVED_LANG) || s.langs.tables.is_empty() { return; }
    let l = s.langs.pick(&device_language().unwrap_or_default());
    if l != s.lang { s.lang = l; s.lang_gen += 1; }
}

/// Carrega os idiomas do jogo e escolhe o atual: `prefer` (plano do run, seletor do editor, idioma do
/// aparelho no celular), senao a escolha gravada do jogador, senao o idioma do sistema, senao o base.
pub fn set_langs(world: &World, langs: core::lang::Langs, prefer: Option<&str>) {
    with(world, |s| {
        let saved = s.saves.get(SAVED_LANG).and_then(|v| v.as_str()).filter(|c| langs.tables.contains_key(*c)).map(String::from);
        let forced = prefer.filter(|c| langs.tables.contains_key(*c)).map(String::from);
        // Escolhido por fora (plano do run, seletor do editor): o aparelho nao troca depois, e recarregar os
        // idiomas mantem a escolha. Recarregar passando o idioma de agora nao conta como escolha.
        if forced.is_some() && forced.as_deref() != Some(s.lang.as_str()) { s.device.lang_pinned = true; }
        let keep = (s.device.lang_pinned && langs.tables.contains_key(&s.lang)).then(|| s.lang.clone());
        s.lang = forced.or(keep).or(saved).unwrap_or_else(|| langs.pick(&prefer.map(String::from).or_else(device_language).unwrap_or_default()));
        s.langs = langs;
        s.lang_gen += 1;
        // O idioma do aparelho de agora ja foi usado na escolha: so uma troca depois disto muda o jogo.
        s.device.language_moved();
    });
}

/// Troca o idioma por fora (seletor da aba Jogo no editor). Nao grava a escolha; o aparelho para de mandar.
pub fn set_language(world: &World, code: &str) -> Result<(), String> {
    with(world, |s| {
        if !s.langs.tables.contains_key(code) { return Err(format!("the game has no language '{code}'")); }
        s.device.lang_pinned = true;
        if s.lang != code { s.lang = code.into(); s.lang_gen += 1; }
        Ok(())
    })
}

/// "Do aparelho" no seletor: volta a seguir o idioma do aparelho (a escolha gravada do jogador ainda vale mais).
pub fn follow_device(world: &World) {
    with(world, |s| {
        s.device.lang_pinned = false;
        let saved = s.saves.get(SAVED_LANG).and_then(|v| v.as_str()).filter(|c| s.langs.tables.contains_key(*c)).map(String::from);
        let l = saved.unwrap_or_else(|| s.langs.pick(&device_language().unwrap_or_default()));
        if s.lang != l { s.lang = l; s.lang_gen += 1; }
    })
}

/// Texto de tela com `@chave` resolvido no idioma atual.
pub fn text(world: &World, s: &str) -> String { with(world, |x| x.text(s)) }
/// Steps until the next try, after the progress couldn't be written (5 seconds).
const SAVE_AGAIN: u64 = 300;
/// Writes the progress when it changed and, after that, tells the store about the purchases that the game gave.
fn save(world: &mut World) {
    let Some(data) = with(world, |s| {
        if s.saves_dirty { (s.step >= s.save_again).then(|| Some(serde_json::to_string(&s.saves).unwrap())) } else { (!s.svc.closing.is_empty()).then_some(None) }
    }) else { return };
    if let Some(data) = data && !world.contains_resource::<Sandbox>() && let Some(p) = save_path(world) && let Err(e) = core::ops::write(&p, &data) {
        with(world, |s| s.save_again = s.step + SAVE_AGAIN);
        error(world, format!("progress wasn't saved: {e}. It tries again in a few seconds"));
        return;
    }
    with(world, |s| { s.saves_dirty = false; tell_store(s); });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A permanent product paid later, in a scene that doesn't hear it. The store is told only after the progress is on the disk (here it
    /// can't be, at first), and the event arrives in another session, once.
    #[test]
    fn a_purchase_waits_for_a_script_in_the_progress() {
        let dir = std::env::temp_dir().join(format!("forja-paid-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // A file where the folder of the progress goes: like a full disk, nothing can be written.
        std::fs::write(dir.join(".forja"), "").unwrap();
        let open = |src: &str| {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins).insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::ZERO)).insert_resource(Flow::Running);
            plugin(&mut app);
            app.init_resource::<Input>().init_resource::<Screen>().insert_resource(DiskRoot(dir.clone()));
            app.update();
            load_saves(app.world_mut());
            // On a phone, forja.json comes after the progress.
            with(app.world(), |s| s.svc.config.store.products = vec![core::services::Product { id: "pack".into(), kind: core::services::ProductKind::Permanent }]);
            let engine = app.world().resource::<Scripts>().engine.clone();
            app.world_mut().resource_mut::<Scripts>().list = vec![Inst { id: BOT.into(), path: "a".into(), ast: Code::new(engine.compile(src).unwrap()), this: Map::new().into(), started: true }];
            app
        };
        let steps = |app: &mut App, n: u64| for _ in 0..n { with(app.world(), |s| s.step += 1); run(app.world_mut()); };
        let told = |app: &App| with(app.world(), |s| s.logs.iter().filter(|l| l.contains("iap.finish")).count());
        let disk = || std::fs::read_to_string(dir.join(".forja").join(SAVE_FILE)).unwrap_or_default();

        let mut app = open("fn on_update(dt) { if get_var(\"n\") == () { set_var(\"n\", 1); bot_late_purchase(\"pack\"); } }");
        steps(&mut app, 10);
        assert_eq!((told(&app), disk()), (0, String::new()));
        std::fs::remove_file(dir.join(".forja")).unwrap();
        steps(&mut app, SAVE_AGAIN);
        assert!(told(&app) == 1 && disk().contains(crate::services::WAITING_KEY), "{} {}", told(&app), disk());

        let hears = "fn on_purchase(id, r) { save(\"gems\", load(\"gems\", 0) + 500); }";
        // The store hears again while the event waits: the game may have closed before it did.
        for again in [1, 0] {
            let mut app = open(hears);
            steps(&mut app, 60);
            assert_eq!((told(&app), disk().as_str()), (again, "{\"@compras\":[\"pack\"],\"gems\":500}"));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The last frame that a phone gives a game before it stops may have no step: on_app runs in it anyway, once, and what it
    /// saves is on the disk when the frame ends.
    #[test]
    fn the_last_frame_tells_the_scripts() {
        let dir = std::env::temp_dir().join(format!("forja-front-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::ZERO)).insert_resource(Flow::Running);
        plugin(&mut app);
        app.update();
        app.insert_resource(DiskRoot(dir.clone()));
        let engine = app.world().resource::<Scripts>().engine.clone();
        let code = |src: &str| Code::new(engine.compile(src).unwrap());
        let one = |src: &str, started| Inst { id: BOT.into(), path: "a".into(), ast: code(src), this: Map::new().into(), started };
        app.world_mut().resource_mut::<Scripts>().list = vec![one("fn on_app(s) { save(\"seen\", load(\"seen\", \"\") + s + \" \"); }", true), one("fn on_app(s) { save(\"early\", s); }", false)];
        let disk = || std::fs::read_to_string(dir.join(".forja").join(SAVE_FILE)).unwrap_or_default();
        app.update();
        assert_eq!(disk(), "", "nothing happened yet");
        for l in [AppLifecycle::WillSuspend, AppLifecycle::Suspended] { app.world_mut().write_message(l); }
        app.update();
        assert_eq!(disk(), "{\"seen\":\"background \"}", "a script that has not started is not told");
        app.update();
        for l in [AppLifecycle::WillResume, AppLifecycle::Running] { app.world_mut().write_message(l); }
        app.update();
        app.update();
        assert_eq!(disk(), "{\"seen\":\"background foreground \"}");
        // What each frame pays to know that nothing changed.
        let mut quiet = IntoSystem::into_system(front);
        quiet.initialize(app.world_mut());
        let t = bevy::platform::time::Instant::now();
        for _ in 0..100_000 { assert!(!quiet.run((), app.world_mut()).unwrap()); }
        let ns = t.elapsed().as_nanos() as f64 / 100_000.0;
        eprintln!("on_app, per frame with nothing new: {ns:.0} ns");
        assert!(ns < 5_000.0, "{ns} ns");
        let _ = std::fs::remove_dir_all(&dir);
    }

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

    /// Item 27: trocar o idioma do aparelho com o jogo aberto muda o jogo, menos com escolha gravada do jogador
    /// ou idioma escolhido por fora (plano do run, seletor do editor).
    #[test]
    fn idioma_do_aparelho_com_o_jogo_aberto() {
        use serde_json::json;
        let _one = crate::device::LANG_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let langs = core::lang::Langs::from_files("pt", [("pt".to_string(), "{\"a\": \"oi\"}".to_string()), ("es".to_string(), "{\"a\": \"hola\"}".to_string())]);
        let mut s = Shared { langs, lang: "pt".into(), ..Default::default() };
        s.device.language_moved();
        follow_device_language(&mut s);
        assert_eq!(s.lang, "pt", "sem troca, nada muda");
        crate::device::set_language("es-AR");
        follow_device_language(&mut s);
        assert_eq!((s.lang.as_str(), s.lang_gen), ("es", 1), "segue o aparelho e redesenha");
        s.lang = "pt".into();
        s.device.lang_pinned = true;
        crate::device::set_language("pt-PT");
        crate::device::set_language("es-CL");
        follow_device_language(&mut s);
        assert_eq!(s.lang, "pt", "escolhido por fora: o aparelho nao manda");
        s.device.lang_pinned = false;
        s.saves.insert(SAVED_LANG.into(), json!("pt"));
        crate::device::set_language("es-UY");
        follow_device_language(&mut s);
        assert_eq!(s.lang, "pt", "escolha gravada do jogador vale mais");
    }

    /// The next opening starts with the quality of this one, and a game that stops asking goes back to the one of the device.
    #[test]
    fn a_game_opens_with_the_quality_of_the_last_time() {
        let mut s = Shared { step: 1, ..Default::default() };
        s.opens_with("low");
        assert_eq!((s.saves.get(SAVED_QUALITY).and_then(|v| v.as_str()), s.saves_dirty), (Some("low"), true));
        s.saves_dirty = false;
        s.opens_with("low");
        s.step = OPENING + 1;
        s.opened();
        s.opens_with("high");
        assert_eq!((s.saves[SAVED_QUALITY].as_str(), s.saves_dirty, s.cmds.len()), (Some("low"), false, 0), "only the first second counts");
        let mut next = Shared { step: OPENING, saves: s.saves.clone(), ..Default::default() };
        next.opened();
        assert!(next.saves.contains_key(SAVED_QUALITY), "the second is not over");
        next.step += 1;
        next.opened();
        assert!(!next.saves.contains_key(SAVED_QUALITY) && matches!(next.cmds[..], [Cmd::Quality(_)]));
    }

    /// t(), language() e set_language() no jogo rodando, com o idioma escolhido pelo plano do run.
    #[test]
    fn languages_in_scripts() {
        use forja_core::{RunPlan, ops};
        use serde_json::json;
        let root = std::env::temp_dir().join(format!("forja-idiomas-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Teste", "com.teste.idiomas").unwrap();
        forja_core::lang::set(&root, "pt", json!({"ola": "Ola {nome}, fase {n}", "so.pt": "Só pt"}).as_object().unwrap()).unwrap();
        forja_core::lang::set(&root, "en", json!({"ola": "Hi {nome}, level {n}"}).as_object().unwrap()).unwrap();
        let mut s = ops::load_scene(&root, "main").unwrap();
        ops::upsert(&mut s, &[json!({"id": "hud", "components": {"script": {"path": "scripts/hud.rhai"}}})]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        ops::write(&root.join("scripts/hud.rhai"), "fn on_start() {\n  set_var(\"a\", t(\"ola\", #{nome: \"Ana\", n: 3}));\n  set_var(\"b\", t(\"so.pt\"));\n  set_var(\"c\", t(\"nada\"));\n\
            set_var(\"antes\", language());\n  set_language(\"pt\");\n  set_var(\"d\", t(\"ola\", #{nome: \"Ana\", n: 3}));\n  set_var(\"n\", languages().len());\n}\n").unwrap();
        let expect = [r#"get_var("a") == "Hi Ana, level 3""#, r#"get_var("b") == "Só pt""#, r#"get_var("c") == "[nada]""#,
            r#"get_var("antes") == "en""#, r#"language() == "pt""#, r#"get_var("d") == "Ola Ana, fase 3""#, r#"get_var("n") == 2"#];
        let plan: RunPlan = serde_json::from_value(json!({"frames": 5, "language": "en", "expect": expect})).unwrap();
        let out = root.join("out");
        crate::auto::run(&root, plan, &out);
        let rep: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(rep["errors"], json!([]), "{:#}", rep["errors"]);
        assert!(rep["expect"].as_array().unwrap().iter().all(|c| c["pass"] == true), "{:#}", rep["expect"]);
    }

    /// Objeto sem script (chao com mesh e collider) tambem sai com destroy; id que nao existe da erro.
    #[test]
    fn destroy_works_on_objects_without_script() {
        use forja_core::{RunPlan, ops};
        use serde_json::json;
        let root = std::env::temp_dir().join(format!("forja-destroy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Teste", "com.teste.destroy").unwrap();
        let mut s = ops::load_scene(&root, "main").unwrap();
        ops::upsert(&mut s, &[json!({"id": "chao", "position": [0, -1, 0], "components": {"mesh": {"shape": "box"}, "collider": {"shape": "box"}}}),
            json!({"id": "pedra", "components": {"mesh": {"shape": "box"}}}),
            json!({"id": "chefe", "components": {"script": {"path": "scripts/chefe.rhai"}}})]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        ops::write(&root.join("scripts/chefe.rhai"), "fn on_start() {\n  set_var(\"viu\", exists(\"chao\"));\n  destroy(\"chao\");\n  set_position(\"pedra\", 5, 0, 0);\n}\n").unwrap();
        let expect = [r#"get_var("viu") == true"#, r#"!exists("chao")"#, r#"position("pedra").x == 5.0"#];
        let plan: RunPlan = serde_json::from_value(json!({"frames": 5, "expect": expect})).unwrap();
        let out = root.join("out");
        crate::auto::run(&root, plan, &out);
        let rep: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(rep["errors"], json!([]), "{:#}", rep["errors"]);
        assert!(rep["expect"].as_array().unwrap().iter().all(|c| c["pass"] == true), "{:#}", rep["expect"]);
    }

    /// Salvar o script com o jogo rodando troca as funcoes e mantem o estado de cada objeto.
    #[test]
    fn hot_reload_keeps_state() {
        let shared: Arc<Mutex<Shared>> = Default::default();
        let engine = Arc::new(engine(shared.clone(), &mut vec![]));
        let mut world = World::new();
        let v1 = Code::new(engine.compile("fn on_update(dt) { this.pontos += 1; }").unwrap());
        let this: Dynamic = Map::from([("id".into(), "a".into()), ("pontos".into(), Dynamic::from(7_i64))]).into();
        let inst = |id: &str, this: Dynamic| Inst { id: id.into(), path: "scripts/a.rhai".into(), ast: v1.clone(), this, started: true };
        world.insert_resource(Scripts { engine, shared, list: vec![inst("a", this.clone()), inst("b", this)], asts: default(), modules: default() });
        let n = reload(&mut world, "scripts/a.rhai", "fn on_update(dt) { this.pontos += 10; } fn on_reload() { this.vidas = 3; }").unwrap();
        assert_eq!(n, 2);
        let sc = world.resource::<Scripts>();
        let m = sc.list[0].this.read_lock::<Map>().unwrap().clone();
        assert_eq!((m["pontos"].as_int().unwrap(), m["vidas"].as_int().unwrap()), (7, 3), "estado mantido e on_reload chamado");
        assert!(sc.list[0].ast.has("on_reload", 0));
        assert!(sc.asts.contains_key("scripts/a.rhai"));
        // Erro de sintaxe: a versao anterior continua.
        let e = reload(&mut world, "scripts/a.rhai", "fn on_update(dt) {").unwrap_err();
        assert!(e.contains("previous version") && e.contains("line 1"), "{e}");
        assert!(world.resource::<Scripts>().list[0].ast.has("on_reload", 0));
    }

    /// HTTP e WebSocket pelo script, no forja run, com servidores de eco locais: GET, POST com mapa (vira JSON),
    /// PUT, PATCH e DELETE (save na nuvem),
    /// resposta JSON vira mapa, endereco sem servidor da status 0, 20 mensagens e um blob voltam pelo on_ws.
    #[test]
    fn network_in_scripts() {
        use forja_core::{RunPlan, ops};
        use serde_json::json;
        let (hp, wp) = (crate::net::tests::http_echo(), crate::net::tests::ws_echo());
        let root = std::env::temp_dir().join(format!("forja-rede-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Teste", "com.teste.rede").unwrap();
        let mut s = ops::load_scene(&root, "main").unwrap();
        ops::upsert(&mut s, &[json!({"id": "rede", "components": {"script": {"path": "scripts/rede.rhai"}}})]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        let src = format!(r#"fn on_start() {{
  this.get = http_get("http://127.0.0.1:{hp}/oi", #{{"x-jogo": "teste"}});
  this.post = http_post("http://127.0.0.1:{hp}/placar", #{{nome: "ana", pontos: 7}});
  this.ruim = http_get("http://127.0.0.1:1/nada");
  this.put = http_put("http://127.0.0.1:{hp}/save/1", #{{coins: 5}});
  this.patch = http_patch("http://127.0.0.1:{hp}/save/1", "coins=6", #{{"x-jogo": "teste"}});
  this.del = http_delete("http://127.0.0.1:{hp}/save/1");
  this.ws = ws_connect("ws://127.0.0.1:{wp}/");
  set_var("nn", this.nada ?? 5);
}}
fn on_http(pedido, status, corpo) {{
  if pedido == this.get {{ set_var("get", corpo.path); set_var("status", status); }}
  if pedido == this.post {{ set_var("post", corpo.body); }}
  if pedido == this.ruim {{ set_var("ruim", status); }}
  if pedido == this.put || pedido == this.patch || pedido == this.del {{ set_var(corpo.method, corpo.path + " " + corpo.body); }}
}}
fn on_ws(c, tipo, dados) {{
  if tipo == "open" {{
    set_var("aberto", ws_connected(c));
    for i in 0..20 {{ ws_send(c, #{{carro: i, x: 1.5}}); }}
    let b = blob(4); b.write_le(0, 4, 3.5); ws_send(c, b);
  }}
  if tipo == "message" {{
    if type_of(dados) == "blob" {{ set_var("blob", dados.parse_le_float(0, 4)); }}
    else {{ set_var("eco", get_var("eco", 0) + 1); set_var("ultimo", dados.carro); }}
  }}
}}
"#);
        ops::write(&root.join("scripts/rede.rhai"), &src).unwrap();
        let until = r#"get_var("eco", 0) == 20 && get_var("blob", 0.0) == 3.5 && get_var("post", "") != "" && get_var("get", "") != "" && get_var("ruim", -1) == 0 && get_var("DELETE", "") != "" && get_var("PUT", "") != "" && get_var("PATCH", "") != """#;
        let expect = [r#"get_var("status") == 200"#, r#"get_var("get") == "/oi""#, r#"get_var("post") == "{\"nome\":\"ana\",\"pontos\":7}""#,
            r#"get_var("ruim") == 0"#, r#"get_var("aberto") == true"#, r#"get_var("eco") == 20"#, r#"get_var("ultimo") == 19"#, r#"get_var("blob") == 3.5"#, r#"get_var("nn") == 5"#,
            r#"get_var("PUT") == "/save/1 {\"coins\":5}""#, r#"get_var("PATCH") == "/save/1 coins=6""#, r#"get_var("DELETE") == "/save/1 ""#];
        let plan: RunPlan = serde_json::from_value(json!({"frames": 200000, "until": until, "expect": expect})).unwrap();
        let out = root.join("out");
        crate::auto::run(&root, plan, &out);
        let rep: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(rep["errors"], json!([]), "{:#}", rep["errors"]);
        assert!(rep["expect"].as_array().unwrap().iter().all(|c| c["pass"] == true), "{:#}", rep["expect"]);
    }

    /// Troca de cena varias vezes: cada script (o da cena e o bot do roteiro) roda no maximo um on_update por quadro,
    /// tambem no quadro da troca.
    #[test]
    fn one_on_update_per_frame_across_scene_changes() {
        use forja_core::{RunPlan, ops};
        use serde_json::json;
        let root = std::env::temp_dir().join(format!("forja-troca-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Teste", "com.teste.troca").unwrap();
        let mut s = ops::load_scene(&root, "main").unwrap();
        ops::upsert(&mut s, &[json!({"id": "conta", "components": {"script": {"path": "scripts/conta.rhai"}}})]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        ops::save_scene(&root, "other", &s).unwrap();
        let count = |p: &str| format!(r#"
    let t = time();
    if t == get_var("{p}_last", -1.0) {{ set_var("{p}_dup", get_var("{p}_dup", 0) + 1); }}
    if dt == 0.0 {{ set_var("{p}_zero", get_var("{p}_zero", 0) + 1); }}
    set_var("{p}_last", t);
    let n = get_var("{p}_n", 0) + 1; set_var("{p}_n", n);"#);
        ops::write(&root.join("scripts/conta.rhai"), &format!("fn on_update(dt) {{{}\n}}\n", count("s"))).unwrap();
        let bot = format!(r#"fn on_update(dt) {{{}
    if n % 4 == 0 {{ let other = !get_var("side", false); set_var("side", other); load_scene(if other {{ "other" }} else {{ "main" }}); set_var("swaps", get_var("swaps", 0) + 1); }}
}}"#, count("b"));
        let plan: RunPlan = serde_json::from_value(json!({"frames": 120, "bot": bot})).unwrap();
        let out = root.join("out");
        crate::auto::run(&root, plan, &out);
        let rep: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        // Antes: 159 chamadas em 120 quadros com 39 trocas (o quadro da troca rodava e nao contava) e mais 3 da cena
        // aberta depois do fim.
        let (v, frames) = (&rep["vars"], rep["frames"].as_i64().unwrap());
        assert_eq!(rep["errors"], json!([]), "{:#}", rep["errors"]);
        assert_eq!(frames, 120);
        assert!(v["swaps"].as_i64().unwrap() >= 25, "{v:#}");
        for p in ["b", "s"] {
            let n = v[format!("{p}_n")].as_i64().unwrap();
            assert!(n <= frames && n >= frames - 2, "{p}: {n} calls in {frames} frames: {v:#}");
            assert!(v.get(format!("{p}_dup")).is_none() && v.get(format!("{p}_zero")).is_none(), "{p}: two calls in one frame: {v:#}");
            // The game clock moved one step per call: no frame played without its scripts.
            assert!((v[format!("{p}_last")].as_f64().unwrap() * 60.0 - n as f64).abs() < 1.5, "{p}: {v:#}");
        }
    }

    /// O limite de tempo real vem do plano (timeout_s): passou dele, o jogo para e o relatorio diz quanto era.
    #[test]
    fn run_stops_at_the_plan_time_limit() {
        use forja_core::{RunPlan, ops};
        let root = std::env::temp_dir().join(format!("forja-limite-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Teste", "com.teste.limite").unwrap();
        let plan: RunPlan = serde_json::from_value(serde_json::json!({"frames": 36000, "timeout_s": 0})).unwrap();
        assert_eq!(plan.timeout(), 0);
        assert_eq!(RunPlan::default().timeout(), 120);
        let out = root.join("out");
        crate::auto::run(&root, plan, &out);
        let rep: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert!(rep["errors"].to_string().contains("went over 0 seconds (raise timeout_s"), "{:#}", rep["errors"]);
    }

    /// Script que cresce sem parar vira erro, nao trava nem esgota a memoria.
    #[test]
    fn runaway_scripts_stop() {
        let e = engine(Default::default(), &mut vec![]);
        // The last three grow through a property: only a number or a flag skips the full measure (third_party/README.md).
        for src in ["let s = \"x\"; loop { s += s; }", "let a = []; loop { a.push(1); }", "fn f(n) { f(n + 1) } f(0)", "loop { }",
            "let m = #{a: 1}; loop { let c = m; m.a = #{p: c, q: c}; }", "let m = #{a: \"x\"}; loop { m.a += m.a; }", "let m = #{a: [1]}; loop { m.a += m.a; }"] {
            assert!(e.run(src).is_err(), "{src}");
        }
        assert!(e.run("let a = []; for i in 0..1000 { a.push(i); } let s = \"\"; for i in 0..100 { s += \"abc\"; }").is_ok(), "uso normal continua");
        assert_eq!(e.eval::<rhai::INT>("let m = #{n: 0, on: false, list: [1, 2]}; for i in 0..1000 { m.n += 1; m.on = i > 500; m.extra = i; } m.n + m.list.len()").unwrap(), 1002);
    }

    /// Two tables larger than a script could hold before (10,000 items, 65,536 letters in all), like the map of a large game.
    fn long_tables() -> Arc<Mutex<Shared>> {
        let sh: Arc<Mutex<Shared>> = Default::default();
        let rows: Vec<_> = (0..6000).map(|i| serde_json::json!({"id": format!("row{i}"), "at": [i, 0.5, 2], "about": format!("a text of thirty letters {i:05}")})).collect();
        let files = vec![("rows.json".into(), serde_json::to_string(&rows).unwrap()), ("numbers.json".into(), serde_json::to_string(&(0..11_000).collect::<Vec<_>>()).unwrap())];
        assert_eq!(sh.lock().unwrap().data.set(files), Vec::<String>::new());
        sh
    }

    /// A long table of the project reaches the script whole, and a script can join, change and keep long lists.
    #[test]
    fn long_tables_and_lists_work() {
        let e = engine(long_tables(), &mut vec![]);
        for (src, want) in [
            ("let n = 0; for r in data(\"rows\") { n += r.at[2]; } n", 12_000),
            ("let a = data(\"numbers\"); a += data(\"numbers\"); a.len", 22_000),
            ("let a = data(\"numbers\") + data(\"rows\"); a.push(1); a.len", 17_001),
            ("let all = #{rows: data(\"rows\"), numbers: data(\"numbers\")}; all.rows[5999].at[0] = 7; all.rows[5999].at[0] + all.numbers[10999]", 11_006),
            ("let a = []; for i in 0..12000 { a.push(i); } while a.len > 11500 { a.pop(); } a.len", 11_500),
            ("let m = #{}; for i in 0..12000 { m[\"key\" + i] = i; } m.len()", 12_000),
            ("data(\"numbers\").map(|x| x * 2).filter(|x| x > 10).len", 10_994),
        ] {
            assert_eq!(e.eval::<i64>(src).map_err(|x| core::validate::runtime_error(&x)), Ok(want), "{src}");
        }
        // Kept in `this` from one call to the next, as the script of an object does.
        let ast = e.compile("fn on_start() { this.all = data(\"numbers\"); this.all += data(\"rows\"); this.n = 0; } fn on_update(dt) { this.all[this.n] = -1; this.n += 1; this.all.len }").unwrap();
        let (mut this, mut caches) = (Dynamic::from_map(Map::new()), rhai::Caches::default());
        let mut call = |name: &str, args: Vec<Dynamic>| e.call_fn_with_caches::<Dynamic>(CallFnOptions::new().bind_this_ptr(&mut this), &mut caches, &mut Scope::new(), &ast, name, args).map_err(|x| core::validate::runtime_error(&x));
        assert!(call("on_start", vec![]).unwrap().is_unit());
        for _ in 0..3 { assert_eq!(call("on_update", vec![0.1f32.into()]).unwrap().as_int(), Ok(17_000)); }
    }

    /// A step that goes through a long list counts as more steps, so a loop without an end over it stops as early as any other:
    /// also when the engine calls a function of the script for each item.
    #[test]
    fn runaway_scripts_with_long_lists_stop() {
        let mut e = engine(long_tables(), &mut vec![]);
        // A tenth of the steps of a game: the same rule, in a tenth of the time.
        e.set_max_operations(200_000);
        let e = Arc::new(e);
        for body in ["loop { let c = a; c[0] = 1; }", "loop { let c = a + [1]; }", "loop { a.contains(5); }", "loop { a.sort(); }", "loop { a.shift(); a.push(1); }", "loop { a.extract(1); }",
            "let b = a; b[0] = 1; loop { let same = a == b; }", "loop { a.map(|x| x + 1); }", "loop { a.filter(|x| x > 1); }", "loop { a.find(|x| x > 1); }", "loop { a.sort(|x, y| x - y); }",
            "let few = []; few.pad(9000, 1); loop { few.map(|x| { let c = a; c[0] = x; x }); }", "let few = []; few.pad(9000, 1); loop { few.map(|x| { for i in 0..100 { x += i; } x }); }",
            "let rows = data(\"rows\"); loop { for r in rows { r.x = 1; } }"] {
            for src in [format!("let a = []; a.pad(900000, 1); {body}"), format!("fn play() {{ let a = []; a.pad(900000, 1); {body} }} play()")] {
                // In another thread: if nothing stops it, the test fails and does not hang.
                let (send, answer) = std::sync::mpsc::channel();
                let (e, code) = (e.clone(), src.clone());
                std::thread::spawn(move || { let _ = send.send(e.run(&code).map_err(|x| core::validate::runtime_error(&x))); });
                let said = answer.recv_timeout(std::time::Duration::from_secs(60)).unwrap_or_else(|_| panic!("nothing stops it: {src}")).expect_err(&src);
                assert!(said.contains("took too long"), "{src}: {said}");
            }
        }
    }

    #[test]
    fn pad_with_an_empty_text_is_an_error() {
        let e = engine(Default::default(), &mut vec![]);
        // With nothing to fill with, the function of the language never came back, and no limit saw it.
        let err = e.run("let s = \"7\"; s.pad(3, \"\");").unwrap_err().to_string();
        assert!(err.contains("the text to fill with is empty"), "{err}");
        assert_eq!(e.eval::<String>("let s = \"7\"; s.pad(4, \"ab\"); s.pad(2, \"\"); s").unwrap(), "7aba");
    }
}
