//! Cena montada pela camera (peca 20): regioes que nascem e saem pela distancia, e objetos longe que dormem.
//!
//! Regioes (`settings.regions.size` > 0, fora do editor): na carga, so nasce quem fica sempre (etiqueta `always`,
//! camera, sol, terreno, rede de caminhos, multidao, objeto maior que uma regiao) e as regioes perto da camera. Depois,
//! a cada quadro em que a camera anda, a regiao que entra no raio `load` le os arquivos dela em segundo plano e so entao
//! cria os objetos, poucos por quadro (ate 2 ms); a que passa de 1,25 x `load` solta os objetos e os arquivos. Os
//! scripts recebem on_region(regiao, "entrou" ou "saiu"). O objeto volta como novo (on_start de novo).
//!
//! Dormir (`settings.regions.sleep` > 0): objeto do topo da cena alem dessa distancia para a fisica, o on_update e as
//! animacoes, e volta onde estava ao chegar a 0,9 x `sleep`.
use crate::{core::{ALWAYS_TAG, GameObject, Regions}, *};
use bevy::{asset::UntypedHandle, gltf::GltfAssetLabel};
use std::collections::{BTreeMap, HashSet, VecDeque};
use std::time::{Duration, Instant};

type Cell = (i32, i32);
/// Uma familia: o objeto do topo e os filhos dele, na ordem da cena.
type Family = Vec<GameObject>;

enum State { Loading(Vec<UntypedHandle>), Live }

#[derive(Resource, Default)]
pub struct Streaming {
    def: Option<Regions>,
    cells: HashMap<Cell, Vec<Family>>,
    state: BTreeMap<Cell, State>,
    /// Trabalho do quadro: criar uma familia de uma regiao, ou tirar um objeto.
    jobs: VecDeque<Job>,
    /// Familias que ainda faltam em cada regiao que esta nascendo.
    left: HashMap<Cell, usize>,
    last: Option<Vec3>,
    /// Quem dorme agora, pelo id.
    pub asleep: HashSet<String>,
    /// Para o relatorio do `run`: regioes que entraram e sairam, e o maior quadro de trabalho delas.
    pub entered: u32, pub left_count: u32, pub worst: Duration,
}
enum Job { Spawn(Cell, Family), Remove(String) }

pub fn plugin(app: &mut App) {
    app.init_resource::<Streaming>().add_systems(Update, (stream, sleep).chain().run_if(running));
}

/// Nome da regiao para os scripts: "x_z".
fn name(c: Cell) -> String { format!("{}_{}", c.0, c.1) }

/// Fica sempre presente, nunca entra nas regioes.
fn keeps(o: &GameObject, size: f32) -> bool {
    let c = &o.components;
    let big = c.mesh.as_ref().is_some_and(|m| m.size[0] * o.scale[0] > size || m.size[2] * o.scale[2] > size);
    o.tags.iter().any(|t| t == ALWAYS_TAG) || c.camera.is_some() || c.terrain.is_some() || c.path_graph.is_some() || c.crowd.is_some() || big
        || c.light.as_ref().is_some_and(|l| l.kind == core::LightKind::Directional)
}

/// Separa os objetos da cena: os que nascem agora e os que esperam a regiao deles. Sem regioes (ou no editor),
/// todos nascem agora.
pub fn split<'a>(world: &mut World, live: Vec<std::borrow::Cow<'a, GameObject>>, def: Option<&Regions>) -> Vec<std::borrow::Cow<'a, GameObject>> {
    let mut st = Streaming { def: def.cloned(), ..default() };
    let Some(r) = def.filter(|r| r.size > 0.0 && !world.contains_resource::<EditMode>()) else { world.insert_resource(st); return live; };
    // Do topo de cada objeto: o id e a posicao dele, e se ele fica sempre.
    let (tops, stay, at): (HashMap<String, String>, HashSet<String>, HashMap<String, core::V3>) = {
        let by_id: HashMap<&str, &GameObject> = live.iter().map(|o| (o.id.as_str(), o.as_ref())).collect();
        let top = |o: &GameObject| { let mut t = o; let mut n = 0; while let Some(p) = t.parent.as_deref().and_then(|p| by_id.get(p)) { t = p; n += 1; if n > by_id.len() { break; } } t.id.clone() };
        (live.iter().map(|o| (o.id.clone(), top(o))).collect(),
         live.iter().filter(|o| o.parent.is_none() && keeps(o, r.size)).map(|o| o.id.clone()).collect(),
         live.iter().filter(|o| o.parent.is_none()).map(|o| (o.id.clone(), o.position)).collect())
    };
    let cam = live.iter().find(|o| o.components.camera.is_some()).map_or(Vec3::ZERO, |o| Vec3::from(o.position));
    let mut fams: BTreeMap<String, (Cell, Family)> = BTreeMap::new();
    let mut now = vec![];
    for o in live {
        let t = tops[&o.id].clone();
        let t = &t;
        if stay.contains(t) { now.push(o); continue; }
        let p = at.get(t).copied().unwrap_or_default();
        let cell = ((p[0] / r.size).floor() as i32, (p[2] / r.size).floor() as i32);
        fams.entry(t.clone()).or_insert((cell, vec![])).1.push(o.into_owned());
    }
    for (_, (cell, f)) in fams { st.cells.entry(cell).or_default().push(f); }
    // As regioes perto da camera nascem junto com a cena (tela de carga), sem esperar quadro.
    let first: Vec<Cell> = st.cells.keys().copied().filter(|c| gap(*c, r.size, cam) <= r.load).collect();
    let mut born = vec![];
    for c in first {
        for f in st.cells.get(&c).cloned().unwrap_or_default() { born.extend(f); }
        st.state.insert(c, State::Live);
    }
    st.last = Some(cam);
    world.insert_resource(st);
    now.extend(born.into_iter().map(std::borrow::Cow::Owned));
    now
}

/// Distancia (no chao) da camera ate a borda da regiao.
fn gap(c: Cell, size: f32, at: Vec3) -> f32 {
    let lo = Vec2::new(c.0 as f32, c.1 as f32) * size;
    let p = Vec2::new(at.x, at.z);
    (p - p.clamp(lo, lo + size)).length()
}

fn eye(world: &mut World) -> Option<Vec3> {
    world.query_filtered::<&GlobalTransform, crate::view::GameCam>().iter(world).next().map(|g| g.translation())
}

/// Arquivos que a familia usa: modelo, textura e imagem. Lidos antes de criar os objetos.
fn files(world: &World, f: &Family) -> Vec<UntypedHandle> {
    let s = world.resource::<AssetServer>();
    let mut v = vec![];
    for o in f {
        let c = &o.components;
        if let Some(m) = &c.model { let h = s.load(GltfAssetLabel::Scene(0).from_asset(m.path.clone())); v.push(WorldAssetRoot(h).0.untyped()); }
        if let Some(t) = c.mesh.as_ref().and_then(|m| m.texture.clone()) { v.push(s.load::<Image>(t).untyped()); }
        if let Some(sp) = &c.sprite { v.push(s.load::<Image>(sp.image.clone()).untyped()); }
    }
    v
}

fn stream(world: &mut World) {
    let Some(r) = world.resource::<Streaming>().def.clone().filter(|r| r.size > 0.0) else { return };
    if world.contains_resource::<EditMode>() { return; }
    let t0 = Instant::now();
    let mut events: Vec<(String, bool)> = vec![];
    // 1. A camera andou um oitavo de regiao: confere quem entra e quem sai.
    if let Some(at) = eye(world) && world.resource::<Streaming>().last.is_none_or(|l| l.distance(at) > r.size / 8.0) {
        world.resource_mut::<Streaming>().last = Some(at);
        let cells: Vec<Cell> = world.resource::<Streaming>().cells.keys().copied().collect();
        for c in cells {
            let d = gap(c, r.size, at);
            let known = world.resource::<Streaming>().state.contains_key(&c);
            if d <= r.load && !known {
                let fams = world.resource::<Streaming>().cells.get(&c).cloned().unwrap_or_default();
                let h: Vec<UntypedHandle> = fams.iter().flat_map(|f| files(world, f)).collect();
                world.resource_mut::<Streaming>().state.insert(c, State::Loading(h));
            } else if d > r.load * 1.25 && known {
                let mut st = world.resource_mut::<Streaming>();
                if matches!(st.state.remove(&c), Some(State::Live)) { st.left_count += 1; events.push((name(c), false)); }
                st.left.remove(&c);
                // Familias desta regiao que ainda nem nasceram saem da fila; as que nasceram saem do jogo.
                st.jobs.retain(|j| !matches!(j, Job::Spawn(x, _) if *x == c));
                let ids: Vec<String> = st.cells.get(&c).into_iter().flatten().filter_map(|f| f.first().map(|o| o.id.clone())).collect();
                st.jobs.extend(ids.into_iter().map(Job::Remove));
            }
        }
    }
    // 2. Regiao com os arquivos prontos: as familias entram na fila.
    let ready: Vec<Cell> = {
        let s = world.resource::<AssetServer>();
        world.resource::<Streaming>().state.iter().filter_map(|(c, st)| match st {
            State::Loading(h) if h.iter().all(|h| s.is_loaded_with_dependencies(h.id()) || s.load_state(h.id()).is_failed()) => Some(*c),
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
                for o in &f { spawn::object(world, o.clone()); }
                for o in &f { spawn::link(world, o); }
                for o in &f { parts::place(world, o); }
                for o in &f { spawn::join(world, o); }
                let mut st = world.resource_mut::<Streaming>();
                if let Some(n) = st.left.get_mut(&c) { *n -= 1; if *n == 0 { st.left.remove(&c); done.push(c); } }
            }
        }
    }
    let freed = events.iter().any(|e| !e.1);
    for c in done { world.resource_mut::<Streaming>().entered += 1; events.push((name(c), true)); }
    // Saiu regiao: as texturas que so o cache segurava podem sair da memoria.
    if freed { spawn::forget_textures(world); }
    if !events.is_empty() { script::with(world, |s| s.regions.extend(events)); }
    let took = t0.elapsed();
    let mut st = world.resource_mut::<Streaming>();
    if took > st.worst { st.worst = took; }
}

/// Objetos do topo longe da camera dormem; perto, acordam onde estavam.
fn sleep(world: &mut World, mut tick: Local<u32>) {
    let Some(far) = world.resource::<Streaming>().def.as_ref().map(|r| r.sleep).filter(|s| *s > 0.0) else { return };
    if world.contains_resource::<EditMode>() { return; }
    // Uma olhada a cada 10 quadros basta: dormir e acordar nao precisa ser no quadro exato.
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
        "worst_ms": (st.worst.as_secs_f64() * 1e5).round() / 100.0, "asleep": st.asleep.len()}))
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
}
