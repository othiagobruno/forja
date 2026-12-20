//! Cena montada pela camera (peca 20): regioes que nascem e saem pela distancia, e objetos longe que dormem.
//!
//! Regioes (`settings.regions.size` > 0): na carga, so nasce quem fica sempre (etiqueta `always`, camera, sol,
//! terreno, rede de caminhos, multidao, objeto maior que uma regiao) e as regioes perto da camera. Depois, a cada
//! quadro em que a camera anda, a regiao que entra no raio `load` le os arquivos dela em segundo plano e so entao cria
//! os objetos, poucos por quadro (ate 2 ms); a que passa de 1,25 x `load` solta os objetos e os arquivos. Os scripts
//! recebem on_region(regiao, "entrou" ou "saiu"). O objeto volta como novo (on_start de novo).
//!
//! A regiao guarda so os ids: quem nasce sai da cena de agora (`Current`), entao uma mudanca feita no editor num
//! objeto que nao estava carregado aparece quando a regiao dele entra.
//!
//! No editor tudo fica carregado, salvo cena com mais de `editor_limit` objetos: ai o editor carrega em volta do
//! ponto que a camera dele olha (`Eye`), e o objeto escolhido (`Wanted`) traz a regiao dele. O editor grava o
//! documento dele, que tem todos os objetos: nada se perde por nao estar carregado.
//!
//! Dormir (`settings.regions.sleep` > 0, so no jogo): objeto do topo alem dessa distancia para a fisica, o on_update e
//! as animacoes, e volta onde estava ao chegar a 0,9 x `sleep`.
use crate::{core::{ALWAYS_TAG, GameObject, Regions, Scene}, *};
use bevy::{asset::UntypedHandle, gltf::GltfAssetLabel};
use std::collections::{BTreeMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::Duration;
use bevy::platform::time::Instant;

pub type Cell = (i32, i32);
/// Uma familia: o id do objeto do topo e os dos filhos dele, na ordem da cena.
type Family = Vec<String>;

enum State { Loading(Vec<UntypedHandle>), Live }

/// Ponto do chao que o editor olha (o editor poe a cada quadro). None = a camera do jogo.
#[derive(Resource, Default)]
pub struct Eye(pub Option<Vec3>);
/// Objeto escolhido no editor: se estiver numa regiao fora, ela nasce e fica enquanto ele estiver escolhido.
#[derive(Resource, Default)]
pub struct Wanted(pub Option<String>);

#[derive(Resource, Default)]
pub struct Streaming {
    def: Option<Regions>,
    /// Regioes ligadas nesta cena (no editor, so acima de `editor_limit`).
    on: bool,
    cells: HashMap<Cell, Vec<Family>>,
    cell_of: HashMap<String, Cell>,
    state: BTreeMap<Cell, State>,
    /// Trabalho do quadro: criar uma familia de uma regiao, ou tirar um objeto.
    jobs: VecDeque<Job>,
    /// Familias que ainda faltam em cada regiao que esta nascendo.
    left: HashMap<Cell, usize>,
    last: Option<Vec3>,
    /// Regiao segura pelo objeto escolhido no editor.
    pinned: Option<(String, Cell)>,
    /// Cena de onde saem os objetos, e onde cada id esta nela.
    scene: Option<Arc<Scene>>,
    at: HashMap<String, usize>,
    /// Quem dorme agora, pelo id.
    pub asleep: HashSet<String>,
    /// Para o relatorio do `run`: regioes que entraram e sairam, e o maior quadro de trabalho delas.
    pub entered: u32, pub left_count: u32, pub worst: Duration,
    /// Imagens na memoria: no primeiro quadro, no maior momento e agora (prova de que a regiao que sai solta as dela).
    pub images: Option<(usize, usize, usize)>,
    /// Saiu regiao: soltar os caches quando os objetos dela terminarem de sair.
    release: bool,
    /// `forja run` e testes: o passo da simulacao esta parado ate a regiao terminar de carregar (quadros esperando).
    held: Option<u32>,
    gave_up: bool,
    /// Entradas e saidas pelo passo da simulacao (relatorio do `run`): "120:+0_-1", "300:-0_3".
    pub log: Vec<String>,
}
enum Job { Spawn(Cell, Family), Remove(String) }

pub fn plugin(app: &mut App) {
    app.init_resource::<Streaming>().init_resource::<Eye>().init_resource::<Wanted>()
        .add_systems(Update, (stream, sleep.run_if(running)).chain());
}

/// Nome da regiao para os scripts: "x_z".
fn name(c: Cell) -> String { format!("{}_{}", c.0, c.1) }

/// Fica sempre presente, nunca entra nas regioes.
fn keeps(o: &GameObject, size: f32) -> bool {
    let c = &o.components;
    let big = c.mesh.as_ref().is_some_and(|m| m.size[0] * o.scale[0] > size || m.size[2] * o.scale[2] > size)
        || c.scatter.as_ref().is_some_and(|s| s.area[0] > size || s.area[1] > size);
    o.tags.iter().any(|t| t == ALWAYS_TAG) || c.camera.is_some() || c.terrain.is_some() || c.path_graph.is_some() || c.crowd.is_some() || big
        || c.light.as_ref().is_some_and(|l| l.kind == core::LightKind::Directional)
}

/// Separa os objetos da cena: os que nascem agora e os que esperam a regiao deles. Sem regioes (ou no editor com
/// poucos objetos), todos nascem agora.
pub fn split<'a>(world: &mut World, live: Vec<std::borrow::Cow<'a, GameObject>>, def: Option<&Regions>) -> Vec<std::borrow::Cow<'a, GameObject>> {
    let edit = world.contains_resource::<EditMode>();
    let mut st = Streaming { def: def.cloned(), ..default() };
    let all = world.contains_resource::<Everything>();
    let Some(r) = def.filter(|r| r.size > 0.0 && !all && (!edit || live.len() > r.editor_limit as usize)) else { world.insert_resource(st); return live; };
    st.on = true;
    let cam = world.resource::<Eye>().0.filter(|_| edit).unwrap_or_else(|| camera(live.iter().map(|o| o.as_ref())));
    let near = |c: Cell| gap(c, r.size, cam) <= r.load;
    let place = partition(&live.iter().map(|o| o.as_ref()).collect::<Vec<_>>(), r);
    let mut fams: BTreeMap<String, (Cell, Family)> = BTreeMap::new();
    let mut now = vec![];
    for (o, p) in live.into_iter().zip(place) {
        let Some((t, cell)) = p else { now.push(o); continue };
        st.cell_of.insert(o.id.clone(), cell);
        fams.entry(t).or_insert((cell, vec![])).1.push(o.id.clone());
        // As regioes perto da camera nascem junto com a cena (tela de carga), sem esperar quadro.
        if near(cell) { now.push(o); }
    }
    for (_, (cell, f)) in fams {
        if near(cell) { st.state.insert(cell, State::Live); }
        st.cells.entry(cell).or_default().push(f);
    }
    st.last = Some(cam);
    world.insert_resource(st);
    now
}

fn camera<'a>(mut objs: impl Iterator<Item = &'a GameObject>) -> Vec3 {
    objs.find(|o| o.components.camera.is_some()).map(|o| Vec3::from(o.position)).unwrap_or(Vec3::ZERO)
}

/// Onde cada objeto fica: `None` fica sempre (nasce com a cena); `Some((topo, regiao))` vai com a familia do topo.
/// Assador da luz (peca 30): a cena nasce inteira, sem regioes, para todos os objetos fixos entrarem.
#[derive(Resource)]
pub struct Everything;
/// Regiao de cada objeto da cena (None = fica sempre ou cena sem regioes): a luz assada fica num arquivo por regiao.
pub fn cells(scene: &Scene) -> HashMap<String, Option<Cell>> {
    let live = spawn::live_objects(scene);
    let refs: Vec<&GameObject> = live.iter().map(|o| o.as_ref()).collect();
    match scene.settings.regions.as_ref().filter(|r| r.size > 0.0) {
        Some(r) => partition(&refs, r).into_iter().zip(&refs).map(|(p, o)| (o.id.clone(), p.map(|(_, c)| c))).collect(),
        None => refs.iter().map(|o| (o.id.clone(), None)).collect(),
    }
}
fn partition(live: &[&GameObject], r: &Regions) -> Vec<Option<(String, Cell)>> {
    let by_id: HashMap<&str, &GameObject> = live.iter().map(|o| (o.id.as_str(), *o)).collect();
    fn top<'a>(o: &'a GameObject, by_id: &HashMap<&str, &'a GameObject>) -> &'a GameObject {
        let (mut t, mut n) = (o, 0);
        while let Some(p) = t.parent.as_deref().and_then(|p| by_id.get(p)) { t = p; n += 1; if n > by_id.len() { break; } }
        t
    }
    let cell_at = |p: core::V3| ((p[0] / r.size).floor() as i32, (p[2] / r.size).floor() as i32);
    live.iter().map(|o| { let t = top(o, &by_id); (!keeps(t, r.size)).then(|| (t.id.clone(), cell_at(t.position))) }).collect()
}

/// A cena sem os objetos de regiao que `far` escolhe (pela distancia da regiao ate a camera da cena, na carga).
fn without(scene: &Scene, far: impl Fn(f32, &Regions) -> bool) -> std::borrow::Cow<'_, Scene> {
    use std::borrow::Cow;
    let Some(r) = scene.settings.regions.as_ref().filter(|r| r.size > 0.0) else { return Cow::Borrowed(scene) };
    let live = spawn::live_objects(scene);
    let refs: Vec<&GameObject> = live.iter().map(|o| o.as_ref()).collect();
    let cam = camera(refs.iter().copied());
    let out: HashSet<&str> = partition(&refs, r).into_iter().zip(&refs)
        .filter_map(|(p, o)| p.filter(|(_, c)| far(gap(*c, r.size, cam), r)).map(|_| o.id.as_str())).collect();
    if out.is_empty() { return Cow::Borrowed(scene); }
    let mut s = scene.clone();
    s.objects.retain(|o| !out.contains(o.id.as_str()));
    Cow::Owned(s)
}

/// A cena so com quem nasce na carga do jogo (quem fica sempre e as regioes perto da camera): a carga pede os
/// arquivos so destes; cada regiao que entra depois pede os dela, e os da que sai podem sair da memoria.
pub fn first(scene: &Scene) -> std::borrow::Cow<'_, Scene> { without(scene, |d, r| d > r.load) }

/// A cena sem nenhum objeto de regiao (quem fica sempre e os moldes): so os arquivos destes a cena segura ate o fim.
/// Os das regioes ficam com os objetos vivos e saem com eles, tambem os da regiao do comeco.
pub fn held(scene: &Scene) -> std::borrow::Cow<'_, Scene> { without(scene, |_, _| true) }

/// O objeto existe na cena mas espera a regiao dele (nao nasce por uma mudanca do editor).
pub fn waiting(world: &World, id: &str) -> bool {
    let st = world.resource::<Streaming>();
    st.on && st.cell_of.get(id).is_some_and(|c| !matches!(st.state.get(c), Some(State::Live)))
}

/// A cena nova nao cabe numa troca so do que mudou: as regioes ligam, desligam ou mudam de tamanho, ou chegou
/// outra cena por cima de uma com regioes (muitos ids que ninguem conhece). Ai o editor remonta tudo.
pub fn reshape(world: &World, scene: &Scene) -> bool {
    let st = world.resource::<Streaming>();
    let def = scene.settings.regions.as_ref();
    let wants = def.is_some_and(|r| r.size > 0.0 && scene.objects.len() > r.editor_limit as usize && crate::spawn::live_objects(scene).len() > r.editor_limit as usize);
    if wants != st.on || (st.on && def != st.def.as_ref()) { return true; }
    if !st.on { return false; }
    let index = world.resource::<crate::Index>();
    scene.objects.iter().filter(|o| !st.cell_of.contains_key(&o.id) && !index.0.contains_key(&o.id)).take(65).count() > 64
}

/// Distancia (no chao) da camera ate a borda da regiao.
fn gap(c: Cell, size: f32, at: Vec3) -> f32 {
    let lo = Vec2::new(c.0 as f32, c.1 as f32) * size;
    let p = Vec2::new(at.x, at.z);
    (p - p.clamp(lo, lo + size)).length()
}

fn eye(world: &mut World) -> Option<Vec3> {
    if world.contains_resource::<EditMode>() && let Some(p) = world.resource::<Eye>().0 { return Some(p); }
    // Camera recem-criada ainda sem a posicao do mundo (zero ate a propagacao): espera o quadro seguinte, senao a
    // cena carregava o meio do mapa e soltava o comeco no primeiro quadro.
    let (g, t) = world.query_filtered::<(&GlobalTransform, &Transform), crate::view::GameCam>().iter(world).next()?;
    (g.translation() != Vec3::ZERO || t.translation == Vec3::ZERO).then(|| g.translation())
}

/// O objeto como a cena diz agora. Refaz o mapa de ids quando a cena muda (editor ou edits do `run`).
fn def(world: &mut World, id: &str) -> Option<GameObject> {
    let scene = world.resource::<Current>().scene.clone()?;
    let mut st = world.resource_mut::<Streaming>();
    if !st.scene.as_ref().is_some_and(|s| Arc::ptr_eq(s, &scene)) {
        st.at = scene.objects.iter().enumerate().map(|(i, o)| (o.id.clone(), i)).collect();
        st.scene = Some(scene.clone());
    }
    st.at.get(id).map(|i| scene.objects[*i].clone())
}

/// Arquivos que a familia usa: modelo, textura e imagem. Lidos antes de criar os objetos.
fn files(world: &mut World, f: &Family) -> Vec<UntypedHandle> {
    let defs: Vec<GameObject> = f.iter().filter_map(|id| def(world, id)).collect();
    for (p, n) in defs.iter().flat_map(|o| crate::thrift::needs(&o.components)) { crate::thrift::need(world, &p, n); }
    let s = world.resource::<AssetServer>();
    let mut v = vec![];
    for o in &defs {
        let c = &o.components;
        if let Some(m) = &c.model { let h = s.load(GltfAssetLabel::Scene(0).from_asset(m.path.clone())); v.push(WorldAssetRoot(h).0.untyped()); }
        if let Some(t) = c.mesh.as_ref().and_then(|m| m.texture.clone()) { v.push(s.load::<Image>(t).untyped()); }
        if let Some(sp) = &c.sprite { v.push(s.load::<Image>(sp.image.clone()).untyped()); }
    }
    v
}

/// Cria a familia com os objetos como a cena diz agora. Quem saiu da cena (apagado no editor) fica de fora.
fn spawn_family(world: &mut World, f: &Family) {
    let mut defs: Vec<GameObject> = f.iter().filter_map(|id| def(world, id)).collect();
    defs.retain(|o| !world.resource::<Index>().0.contains_key(&o.id));
    for o in &defs { spawn::object(world, o.clone()); }
    for o in &defs { spawn::link(world, o); }
    for o in &defs { parts::place(world, o); }
    for o in &defs { spawn::join(world, o); }
}

fn stream(world: &mut World) {
    let Some(r) = world.resource::<Streaming>().def.clone().filter(|_| world.resource::<Streaming>().on) else { return };
    let t0 = Instant::now();
    let n = world.resource::<Assets<Image>>().len();
    { let mut st = world.resource_mut::<Streaming>(); let (first, peak, _) = st.images.unwrap_or((n, n, n)); st.images = Some((first, peak.max(n), n)); }
    let mut events: Vec<(String, bool)> = vec![];
    // 0. Objeto escolhido no editor numa regiao fora: ela nasce agora, inteira, e fica enquanto ele estiver escolhido.
    let want = world.resource::<Wanted>().0.clone();
    if world.resource::<Streaming>().pinned.as_ref().map(|p| &p.0) != want.as_ref() {
        let cell = want.as_ref().and_then(|w| world.resource::<Streaming>().cell_of.get(w).copied());
        // Soltar o objeto deixa a regiao dele sair: confere todas de novo neste quadro.
        { let mut st = world.resource_mut::<Streaming>(); st.pinned = want.clone().zip(cell); st.last = None; }
        if let Some(c) = cell && !matches!(world.resource::<Streaming>().state.get(&c), Some(State::Live)) {
            let fams = world.resource::<Streaming>().cells.get(&c).cloned().unwrap_or_default();
            { let mut st = world.resource_mut::<Streaming>(); st.state.insert(c, State::Live); st.left.remove(&c); st.jobs.retain(|j| !matches!(j, Job::Spawn(x, _) if *x == c)); }
            for f in &fams { spawn_family(world, f); }
        }
    }
    let pinned = world.resource::<Streaming>().pinned.as_ref().map(|p| p.1);
    // 1. A camera andou um oitavo de regiao: confere quem entra e quem sai.
    if let Some(at) = eye(world) && world.resource::<Streaming>().last.is_none_or(|l| l.distance(at) > r.size / 8.0) {
        world.resource_mut::<Streaming>().last = Some(at);
        // Em ordem: on_region chega aos scripts sempre na mesma sequencia.
        let mut cells: Vec<Cell> = world.resource::<Streaming>().cells.keys().copied().collect();
        cells.sort();
        for c in cells {
            let d = gap(c, r.size, at);
            let known = world.resource::<Streaming>().state.contains_key(&c);
            if d <= r.load && !known {
                let fams = world.resource::<Streaming>().cells.get(&c).cloned().unwrap_or_default();
                let h: Vec<UntypedHandle> = fams.iter().flat_map(|f| files(world, f)).collect();
                world.resource_mut::<Streaming>().state.insert(c, State::Loading(h));
            } else if d > r.load * 1.25 && known && pinned != Some(c) {
                let mut st = world.resource_mut::<Streaming>();
                if matches!(st.state.remove(&c), Some(State::Live)) { st.left_count += 1; events.push((name(c), false)); }
                st.left.remove(&c);
                // Familias desta regiao que ainda nem nasceram saem da fila; as que nasceram saem do jogo.
                st.jobs.retain(|j| !matches!(j, Job::Spawn(x, _) if *x == c));
                let ids: Vec<String> = st.cells.get(&c).into_iter().flatten().filter_map(|f| f.first().cloned()).collect();
                // Tirar vem antes de criar: e barato, baixa o pico de memoria e deixa os caches soltarem logo,
                // mesmo com a fila cheia de regioes entrando (maquina lenta).
                for id in ids { st.jobs.push_front(Job::Remove(id)); }
            }
        }
    }
    // 2. Regiao com os arquivos prontos: as familias entram na fila.
    let ready: Vec<Cell> = {
        let s = world.resource::<AssetServer>();
        world.resource::<Streaming>().state.iter().filter_map(|(c, st)| match st {
            State::Loading(h) if h.iter().all(|h| crate::settled(s, h.id())) => Some(*c),
            _ => None,
        }).collect()
    };
    for c in ready {
        let mut st = world.resource_mut::<Streaming>();
        let fams = st.cells.get(&c).cloned().unwrap_or_default();
        st.left.insert(c, fams.len());
        st.state.insert(c, State::Live);
        st.jobs.extend(fams.into_iter().map(|f| Job::Spawn(c, f)));
    }
    // 3. Fila com prazo: ate 2 ms por quadro, para nao travar.
    let mut done: Vec<Cell> = vec![];
    while t0.elapsed() < Duration::from_millis(2) {
        let Some(job) = world.resource_mut::<Streaming>().jobs.pop_front() else { break };
        match job {
            Job::Remove(id) => crate::live::remove(world, &id),
            Job::Spawn(c, f) => {
                spawn_family(world, &f);
                let mut st = world.resource_mut::<Streaming>();
                if let Some(n) = st.left.get_mut(&c) { *n -= 1; if *n == 0 { st.left.remove(&c); done.push(c); } }
            }
        }
    }
    if events.iter().any(|e| !e.1) { world.resource_mut::<Streaming>().release = true; }
    for c in done { world.resource_mut::<Streaming>().entered += 1; events.push((name(c), true)); }
    // Saiu regiao e os objetos dela ja sairam: solta o que so os caches seguravam (texturas, animacoes, formas).
    let gone = !world.resource::<Streaming>().jobs.iter().any(|j| matches!(j, Job::Remove(_)));
    if gone && std::mem::take(&mut world.resource_mut::<Streaming>().release) { release(world); }
    if world.contains_resource::<Sandbox>() && !events.is_empty() {
        let step = (world.resource::<Time<Virtual>>().elapsed_secs_f64() / world.resource::<Time<Fixed>>().timestep().as_secs_f64()).round() as u64;
        world.resource_mut::<Streaming>().log.extend(events.iter().map(|(n, e)| format!("{step}:{}{n}", if *e { '+' } else { '-' })));
    }
    if !events.is_empty() && !world.contains_resource::<EditMode>() { script::with(world, |s| s.regions.extend(events)); }
    let took = t0.elapsed();
    { let mut st = world.resource_mut::<Streaming>(); if took > st.worst { st.worst = took; } }
    hold(world);
}

/// `forja run` e testes: o resultado nao pode depender do relogio do Mac. No jogo, a regiao carrega ao longo dos
/// quadros (arquivos em segundo plano, 2 ms de trabalho por quadro). No run, o passo da simulacao espera parado ate a
/// regiao terminar de carregar e nascer: a mesma cena da sempre as mesmas entradas e saidas, nos mesmos passos.
fn hold(world: &mut World) {
    const MAX: u32 = 1800;
    if !world.contains_resource::<Sandbox>() || world.resource::<Streaming>().gave_up { return; }
    let st = world.resource::<Streaming>();
    let busy = !st.jobs.is_empty() || st.state.values().any(|s| matches!(s, State::Loading(_)));
    match (busy, st.held) {
        (true, None) if !world.resource::<Time<Virtual>>().is_paused() => {
            world.resource_mut::<Time<Virtual>>().pause();
            world.resource_mut::<Streaming>().held = Some(0);
        }
        (true, Some(n)) if n < MAX => world.resource_mut::<Streaming>().held = Some(n + 1),
        (true, Some(_)) => {
            script::error(world, format!("regions: the files didn't arrive in {MAX} frames; the game went on without waiting"));
            world.resource_mut::<Time<Virtual>>().unpause();
            let mut st = world.resource_mut::<Streaming>();
            (st.held, st.gave_up) = (None, true);
        }
        (false, Some(_)) => {
            world.resource_mut::<Time<Virtual>>().unpause();
            world.resource_mut::<Streaming>().held = None;
        }
        _ => {}
    }
}

/// Caches por arquivo ficam so com o que algum objeto vivo usa: texturas dos materiais, animacoes e formas dos
/// modelos. Quem voltar a precisar le de novo (a regiao que entra pede os arquivos dela).
pub(crate) fn release(world: &mut World) {
    spawn::forget_textures(world);
    let models: HashSet<String> = world.query::<&Obj>().iter(world).filter_map(|o| o.def.components.model.as_ref().map(|m| m.path.clone())).collect();
    let models: HashSet<&str> = models.iter().map(String::as_str).collect();
    anim::keep(world, &models);
    hull::keep(world, &models);
}

/// Objetos do topo longe da camera dormem; perto, acordam onde estavam.
fn sleep(world: &mut World, mut tick: Local<u32>) {
    let Some(far) = world.resource::<Streaming>().def.as_ref().map(|r| r.sleep).filter(|s| *s > 0.0) else { return };
    if world.contains_resource::<EditMode>() { return; }
    // Uma olhada a cada 10 quadros basta: dormir e acordar nao precisa ser no quadro exato.
    // Conta passos do jogo, nao quadros: parado (pausa, ou o run esperando uma regiao) nao conta.
    if world.resource::<Time<Virtual>>().delta().is_zero() { return; }
    *tick += 1;
    if *tick % 10 != 1 { return; }
    let Some(at) = eye(world) else { return };
    let tops: Vec<(Entity, String, f32, bool)> = world.query_filtered::<(Entity, &Obj, &GlobalTransform), (Without<ChildOf>, Without<pool::Pooled>)>().iter(world)
        .map(|(e, o, g)| (e, o.def.id.clone(), g.translation().distance(at), o.def.tags.iter().any(|t| t == ALWAYS_TAG) || o.def.components.camera.is_some() || o.def.components.crowd.is_some()))
        .collect();
    let mut changed = false;
    for (e, id, d, keep) in tops {
        let asleep = world.resource::<Streaming>().asleep.contains(&id);
        let want = !keep && if asleep { d > far * 0.9 } else { d > far };
        if want == asleep { continue; }
        changed = true;
        let family: Vec<Entity> = { let mut q = world.query::<&Children>(); std::iter::once(e).chain(q.query(world).iter_descendants(e)).collect() };
        for k in family {
            if world.get::<Obj>(k).is_some() { script::shelve(world, k, !want); }
            if let Some(mut p) = world.get_mut::<AnimationPlayer>(k) { if want { p.pause_all(); } else { p.resume_all(); } }
        }
        let mut st = world.resource_mut::<Streaming>();
        if want { st.asleep.insert(id); } else { st.asleep.remove(&id); }
    }
    if changed { let ids = world.resource::<Streaming>().asleep.clone(); script::with(world, |s| s.asleep = ids); }
}

/// Para o relatorio do `run`.
pub fn report(st: &Streaming) -> Option<serde_json::Value> {
    let r = st.def.as_ref()?;
    Some(serde_json::json!({"size": r.size, "live": st.state.values().filter(|s| matches!(s, State::Live)).count(), "entered": st.entered, "left": st.left_count,
        "worst_ms": (st.worst.as_secs_f64() * 1e5).round() / 100.0, "asleep": st.asleep.len(),
        "log": st.log, "images": st.images.map(|(first, peak, now)| serde_json::json!({"first": first, "peak": peak, "now": now}))}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distancia_ate_a_borda_da_regiao() {
        assert_eq!(gap((0, 0), 10.0, Vec3::new(5.0, 0.0, 5.0)), 0.0, "dentro");
        assert_eq!(gap((1, 0), 10.0, Vec3::new(5.0, 3.0, 5.0)), 5.0, "a direita, altura nao conta");
        assert!((gap((1, 1), 10.0, Vec3::new(7.0, 0.0, 6.0)) - 5.0).abs() < 1e-4, "no canto: 3 e 4 da 5");
    }

    #[test]
    fn quem_fica_sempre() {
        let o = |c: serde_json::Value, tags: &[&str]| -> GameObject { serde_json::from_value(serde_json::json!({"id": "x", "tags": tags, "components": c})).unwrap() };
        assert!(keeps(&o(serde_json::json!({}), &["always"]), 64.0));
        assert!(keeps(&o(serde_json::json!({"camera": {}}), &[]), 64.0));
        assert!(keeps(&o(serde_json::json!({"mesh": {"shape": "plane", "size": [400, 1, 400]}}), &[]), 64.0), "chao maior que a regiao");
        assert!(!keeps(&o(serde_json::json!({"mesh": {"shape": "box", "size": [7, 7, 7]}}), &[]), 64.0));
    }

    #[test]
    fn a_carga_pede_so_os_arquivos_de_quem_nasce() {
        let s: Scene = serde_json::from_value(serde_json::json!({"settings": {"regions": {"size": 50, "load": 60}}, "objects": [
            {"id": "camera", "components": {"camera": {}}},
            {"id": "perto", "position": [10, 0, 10], "components": {"mesh": {"shape": "box", "texture": "images/perto.png"}}},
            {"id": "longe", "position": [400, 0, 0], "components": {"mesh": {"shape": "box", "texture": "images/longe.png"}}},
            {"id": "filho", "parent": "longe", "components": {"model": {"path": "models/longe.glb"}}},
            {"id": "placa", "position": [400, 0, 0], "tags": ["always"], "components": {"model": {"path": "models/placa.glb"}}},
        ]})).unwrap();
        let f = first(&s);
        let (models, images) = crate::thrift::files(&f);
        assert_eq!(images, ["images/perto.png"].into(), "a textura de longe espera a regiao");
        assert_eq!(models, ["models/placa.glb"].into(), "o modelo do filho de longe espera; o que fica sempre vem");
        let mut sem = s.clone();
        sem.settings.regions = None;
        let f = first(&sem);
        assert_eq!(crate::thrift::files(&f).1.len(), 2, "sem regioes, tudo na carga");
    }
}
