//! Animator do objeto (`animator` na cena): a conta da maquina de estados fica em `core::animator`; aqui ela vira
//! pesos e tempos dos clipes no tocador do Bevy. Cada objeto com animator tem um grafo proprio de clipes (dividido
//! por quem tem o mesmo modelo, arquivos e animator), em cadeia por camada:
//!   raiz = [camada N-1: clipes com mascara] + [embaixo: camada N-2 ...] ... + [camada 0: clipes]
//! O Bevy faz a media pelos pesos em cada no; a camada de cima entra com `core::animator::over`, e os ossos fora
//! da mascara dela ficam so com o que esta embaixo.
//! An additive layer is a node that adds (Bevy's `Add`): first the layers below, then each of its animations twice,
//! stopped at the first frame with the weight turned negative, and playing. What is added is the movement from the
//! first frame: a turn is put before the one below, a place and a size are summed. The first frame also goes below,
//! with a weight so small that it only counts where nothing below moves that bone: without it, that bone would be
//! left with the movement alone, away from its place.
//! LEVE: objeto sem animator nao entra aqui, e sem nenhum animator na cena o sistema nem roda.
use crate::{anim::{Anim, Load, Src}, core::animator::{Animator, Out, Run}, *};
use bevy::animation::{AnimationTargetId, graph::AnimationMask};
use std::sync::Arc;

/// Na fila de eventos do script, o que comeca com isto e entrada em estado (on_state_enter), nao evento.
pub const ENTERED: &str = "\u{1}enter:";

/// Animator de um objeto e onde ele esta.
#[derive(Component)]
pub struct Machine {
    def: Arc<Animator>,
    /// Texto do animator: entra na chave do grafo dividido
    text: String,
    pub(crate) run: Run,
    built: Option<Built>,
    /// Nos com peso no quadro anterior: zeram antes do quadro novo
    lit: Vec<AnimationNodeIndex>,
    /// Root motion: osso do quadril, onde ele fica parado e onde a animacao o pos no quadro anterior
    root: Option<Root>,
}
struct Root { bone: Entity, rest: Vec3, last: Option<Vec3> }
/// Grafo pronto para um objeto.
struct Built { key: String, shared: Arc<Shared>, players: Vec<Entity> }
/// Grafo dividido: no de cada (camada, estado, clipe) e a duracao de cada animacao pelo nome.
struct Shared { graph: Handle<AnimationGraph>, nodes: Vec<Vec<Vec<Option<AnimationNodeIndex>>>>, all: Vec<AnimationNodeIndex>, lens: HashMap<String, f32>,
    /// Additive layers: the nodes of the first frame of each animation that plays (taken away, and kept below).
    firsts: HashMap<AnimationNodeIndex, [AnimationNodeIndex; 2]> }
/// Weight of the first frame of an additive animation among the layers below: it only counts where they move nothing.
const BELOW: f32 = 1e-4;
#[derive(Resource, Default)]
struct Graphs(HashMap<String, Arc<Shared>>);
/// Tempo do animator (conta e pesos) por quadro, para o relatorio do `run`.
#[derive(Resource, Default)]
pub struct Cost { pub total: std::time::Duration, pub frames: u32 }

pub fn plugin(app: &mut App) {
    app.init_resource::<Graphs>().init_resource::<Cost>()
        .add_systems(Update, drive.run_if(any_with_component::<Machine>))
        .add_systems(PostUpdate, root_motion.after(bevy::app::AnimationSystems).before(crate::ik::solve).run_if(any_with_component::<Machine>))
        .add_systems(Update, shapes.run_if(any_with_component::<Shapes>));
}

pub fn attach(world: &mut World, e: Entity, def: &Animator) {
    let id = world.get::<Obj>(e).map(|o| o.def.id.clone()).unwrap_or_default();
    // Arquivo de animator do projeto (controller): lido uma vez e dividido.
    let def = match def.resolve(|p| read(world, p)) {
        Ok(d) => d,
        Err(m) => { script::error(world, format!("{id}: animator: {m}")); return; }
    };
    let def = &def;
    // Problema no animator (estado ou parametro que nao existe): uma linha no Console; o personagem segue no estado
    // em que esta (a transicao quebrada nunca vale).
    for p in def.problems() { script::error(world, format!("{id}: animator: {p}")); }
    // A animacao de partida do modelo (model.animation) nao vale: quem escolhe e o animator.
    if let Some(mut a) = world.get_mut::<Anim>(e) { a.name.clear(); a.pending = false; }
    let text = serde_json::to_string(def).unwrap_or_default();
    world.entity_mut(e).insert(Machine { run: Run::new(def), def: Arc::new(def.clone()), text, built: None, lit: vec![], root: None });
}

/// Texto dos arquivos de animator ja lidos no jogo (no editor e no `run` le do disco toda vez: o arquivo muda).
#[derive(Resource, Default)]
struct Files(HashMap<String, Option<String>>);
fn read(world: &mut World, path: &str) -> Option<String> {
    if let Some(d) = world.get_resource::<DiskRoot>() { return core::ops::inside(&d.0, path).ok().and_then(|p| std::fs::read_to_string(p).ok()); }
    if let Some(t) = world.get_resource::<Files>().and_then(|f| f.0.get(path).cloned()) { return t; }
    let text = {
        let server = world.resource::<AssetServer>().clone();
        server.get_source(bevy::asset::io::AssetSourceId::Default).ok().and_then(|src| bevy::tasks::block_on(async {
            let mut r = src.reader().read(std::path::Path::new(path)).await.ok()?;
            let mut b = vec![];
            r.read_to_end(&mut b).await.ok()?;
            String::from_utf8(b).ok()
        }))
    };
    world.get_resource_or_insert_with(Files::default).0.insert(path.into(), text.clone());
    text
}

/// O que o editor mostra ao vivo (Fernanda, janela do animator): por camada, o estado, onde ele esta (0 a 1 por
/// volta), de onde veio e quanto da mistura ja foi (1 = terminou), e os parametros. Custa so quando alguem pede.
#[derive(Clone, Debug, PartialEq)]
pub struct Live { pub layers: Vec<LiveLayer>, pub params: Vec<(String, f32)> }
#[derive(Clone, Debug, PartialEq)]
pub struct LiveLayer { pub state: String, pub time: f32, pub from: Option<String>, pub progress: f32, pub weight: f32 }
pub fn live(world: &World, e: Entity) -> Option<Live> {
    let m = world.get::<Machine>(e)?;
    let layers = m.def.layers.iter().zip(&m.run.layers).filter_map(|(ld, lr)| {
        let cur = lr.playing.last()?;
        let s = &ld.states[cur.state];
        let from = lr.playing.len().checked_sub(2).map(|i| ld.states[lr.playing[i].state].name.clone());
        Some(LiveLayer { state: s.name.clone(), time: if s.looped { cur.time.fract() } else { cur.time.min(1.0) }, from, progress: cur.weight, weight: lr.weight })
    }).collect();
    Some(Live { layers, params: m.def.parameters.iter().map(|p| p.name.clone()).zip(m.run.params.iter().copied()).collect() })
}
/// Muda um parametro (script e editor ao vivo).
pub fn set_param(world: &mut World, e: Entity, name: &str, v: f32) -> Result<(), String> {
    let mut m = world.get_mut::<Machine>(e).ok_or("the object has no animator")?;
    let m = &mut *m;
    m.run.set_param(&m.def, name, v)
}
pub fn set_trigger(world: &mut World, e: Entity, name: &str) -> Result<(), String> {
    let mut m = world.get_mut::<Machine>(e).ok_or("the object has no animator")?;
    let m = &mut *m;
    m.run.trigger(&m.def, name)
}
/// Goes to the state now, with blending (multiplayer: the owner's state wins over the local machine).
pub fn play_state(world: &mut World, e: Entity, layer: usize, name: &str, fade: f32) -> Result<(), String> {
    let mut m = world.get_mut::<Machine>(e).ok_or("the object has no animator")?;
    let m = &mut *m;
    if layer >= m.def.layers.len() { return Err(format!("layer {layer} does not exist")); }
    m.run.play(&m.def, layer, name, fade)
}
pub fn set_layer_weight(world: &mut World, e: Entity, layer: &str, w: f32) -> Result<(), String> {
    let mut m = world.get_mut::<Machine>(e).ok_or("the object has no animator")?;
    let i = Run::layer(&m.def, layer)?;
    m.run.set_layer_weight(i, w);
    Ok(())
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)] // sistema do Bevy
fn drive(mut cmd: Commands, mut q: Query<(Entity, &Obj, &mut Anim, &mut Machine)>, tree: Query<(Option<&Children>, Has<Obj>, Has<AnimationPlayer>)>,
    mut players: Query<&mut AnimationPlayer>, targets: Query<(&AnimationTargetId, Option<&Name>)>, up: Query<(&ChildOf, Option<&Name>)>, kids: Query<&Children>,
    mut load: Load, mut graphs: ResMut<Graphs>, time: Res<Time>, mut cost: ResMut<Cost>) {
    let started = std::time::Instant::now();
    let dt = time.delta_secs();
    for (e, obj, mut a, mut m) in &mut q {
        // Como em anim::models: tocar nao conta como mudanca para os scripts; so a troca de estado conta (abaixo).
        let a = a.bypass_change_detection();
        let Src::Model { path, from, sets, set, players: mine } = &mut a.src else { continue };
        let key = anim::rig_key(path, from, sets);
        if !load.rig(&key, &obj.def.id, path, from, sets) { continue; }
        let m = &mut *m;
        let id = &obj.def.id;
        // play_animation(id, estado) ou conjunto trocado (set_animation_set): o grafo e o estado podem mudar.
        if std::mem::take(&mut a.pending) && !a.name.is_empty() && m.run.state(&m.def, 0) != Some(a.name.as_str()) {
            let fade = a.fade;
            match m.run.play(&m.def, 0, &a.name, fade) {
                Ok(()) => load.sc.shared.lock().unwrap().anim_events.push((id.clone(), format!("{ENTERED}{}", a.name))),
                Err(err) => load.sc.shared.lock().unwrap().error(format!("{id}: play_animation: {err}")),
            }
        }
        mine.retain(|p| players.contains(*p));
        if mine.is_empty() {
            anim::players_of(&mut cmd, e, mine, &tree, !(from.is_empty() && sets.is_empty()));
            if mine.is_empty() { continue; }
        }
        // Grafo do modelo + conjunto + animator: montado uma vez e dividido.
        let gkey = format!("{key}\n#{set}\n#{}", m.text);
        if m.built.as_ref().is_none_or(|b| b.key != gkey || b.players != *mine) {
            let shared = match graphs.0.get(&gkey) {
                Some(s) => s.clone(),
                None => {
                    let Some(s) = build(&mut load, &key, set, &m.def, id, path, mine[0], &targets, &up, &kids) else { continue };
                    let s = Arc::new(s);
                    graphs.0.insert(gkey.clone(), s.clone());
                    s
                }
            };
            for p in mine.iter() {
                let Ok(mut player) = players.get_mut(*p) else { continue };
                player.stop_all();
                // Todos os clipes "tocando" parados no tempo: quem anda e o animator (seek), com peso 0 ate entrar.
                for n in &shared.all { player.play(*n).set_speed(0.0).set_weight(0.0); }
                // `try_`: como em anim::models, a cena pode ter sido trocada antes de o comando rodar.
                cmd.entity(*p).try_insert(AnimationGraphHandle(shared.graph.clone())).try_remove::<AnimationTransitions>();
            }
            m.built = Some(Built { key: gkey, shared, players: mine.clone() });
            m.lit.clear();
            m.root = None;
        }
        // Dormindo (regioes, longe da camera): o tocador fica pausado e o animator espera junto.
        if players.get(mine[0]).is_ok_and(|p| p.all_paused()) { continue; }
        let built = m.built.as_ref().unwrap();
        let lens = &built.shared.lens;
        let len = |c: &str| lens.get(c).copied().unwrap_or(1.0);
        let mut out = vec![];
        m.run.step(&m.def, dt * a.speed, len, &mut out);
        // Pesos: zera os do quadro anterior e escreve os de agora.
        let mut lit = std::mem::take(&mut m.lit);
        let mut now: Vec<(AnimationNodeIndex, f32, f32)> = vec![];
        m.run.pose(&m.def, len, |p| if let Some(Some(n)) = built.shared.nodes.get(p.layer).and_then(|l| l.get(p.state)).and_then(|s| s.get(p.clip)) { now.push((*n, p.weight, p.seconds)); });
        for pe in &built.players {
            let Ok(mut player) = players.get_mut(*pe) else { continue };
            for n in &lit { if let Some(x) = player.animation_mut(*n) { x.set_weight(0.0); } }
            for (n, w, t) in &now {
                if let Some(x) = player.animation_mut(*n) { x.set_weight(*w).set_seek_time(*t); }
                for f in built.shared.firsts.get(n).into_iter().flatten() { if let Some(x) = player.animation_mut(*f) { x.set_weight(*w).set_seek_time(0.0); } }
            }
        }
        lit.clear();
        lit.extend(now.iter().flat_map(|x| std::iter::once(x.0).chain(built.shared.firsts.get(&x.0).into_iter().flatten().copied())));
        m.lit = lit;
        // Estado da primeira camada (o de partida e cada troca): o script ve em state(id) e animation(id).
        if let Some(s) = m.run.state(&m.def, 0) && s != a.name {
            a.name = s.to_string();
            cmd.entity(e).queue_silenced(|mut w: EntityWorldMut| { if let Some(mut a) = w.get_mut::<Anim>() { a.set_changed(); } });
        }
        if !out.is_empty() {
            let mut sh = load.sc.shared.lock().unwrap();
            for o in out {
                match o { Out::Ended(s) => sh.ended.push((id.clone(), s)), Out::Event(n) => sh.anim_events.push((id.clone(), n)), Out::Entered(s) => sh.anim_events.push((id.clone(), format!("{ENTERED}{s}"))) }
            }
        }
    }
    cost.total += started.elapsed();
    cost.frames += 1;
}

/// Relatorio do `run`: estado de cada camada e parametros de cada objeto com animator. None = a cena nao usa.
/// Does the animator of `e` move the object by the hips (root motion)? It reads the pose of the bones every frame.
pub(crate) fn moves_by_hips(world: &World, e: Entity) -> bool { world.get::<Machine>(e).is_some_and(|m| m.def.root_motion) }

pub fn report(world: &mut World) -> Option<serde_json::Value> {
    let mut out = serde_json::Map::new();
    for (o, m) in world.query::<(&Obj, &Machine)>().iter(world) {
        let layers: serde_json::Map<String, serde_json::Value> = m.def.layers.iter().enumerate().map(|(i, l)| (l.name.clone(), m.run.state(&m.def, i).unwrap_or("").into())).collect();
        let params: serde_json::Map<String, serde_json::Value> = m.def.parameters.iter().zip(&m.run.params).map(|(p, v)| (p.name.clone(), ((*v * 1000.0).round() / 1000.0).into())).collect();
        out.insert(o.def.id.clone(), serde_json::json!({"layers": layers, "params": params}));
    }
    (!out.is_empty()).then_some(serde_json::Value::Object(out))
}
/// Relatorio do `run`: peso de cada blend shape dos modelos, por objeto. None = nenhum modelo tem.
pub fn shapes_report(world: &mut World) -> Option<serde_json::Value> {
    let objs: Vec<(Entity, String)> = world.query::<(Entity, &Obj)>().iter(world).filter(|(_, o)| o.def.components.model.is_some()).map(|(e, o)| (e, o.def.id.clone())).collect();
    let mut out = serde_json::Map::new();
    for (e, id) in objs {
        let mut shapes = serde_json::Map::new();
        let mut todo: Vec<Entity> = world.get::<Children>(e).map(|c| c.to_vec()).unwrap_or_default();
        while let Some(k) = todo.pop() {
            if world.get::<Obj>(k).is_some() { continue; }
            if let Some(mw) = world.get::<MorphWeights>(k) {
                let names = mw.first_mesh().and_then(|h| world.resource::<Assets<Mesh>>().get(h)).and_then(|m| m.try_morph_target_names().ok().flatten().map(<[String]>::to_vec)).unwrap_or_default();
                for (i, w) in mw.weights().iter().enumerate() { shapes.insert(names.get(i).cloned().unwrap_or_else(|| i.to_string()), ((*w as f64 * 1000.0).round() / 1000.0).into()); }
            }
            todo.extend(world.get::<Children>(k).into_iter().flatten());
        }
        if !shapes.is_empty() { out.insert(id, serde_json::Value::Object(shapes)); }
    }
    (!out.is_empty()).then_some(serde_json::Value::Object(out))
}

/// Monta o grafo em cadeia (ver o topo do arquivo). None = algum osso ainda nao tem alvo; tenta no proximo quadro.
#[allow(clippy::too_many_arguments)]
fn build(load: &mut Load, key: &str, set: &str, def: &Animator, id: &str, path: &str, player: Entity, targets: &Query<(&AnimationTargetId, Option<&Name>)>,
    up: &Query<(&ChildOf, Option<&Name>)>, kids: &Query<&Children>) -> Option<Shared> {
    let rig = &load.rigs.ready[key];
    let base = load.graphs.get(&rig.graph)?;
    // Clipe de cada nome, pelo grafo do modelo (mesma busca do play_animation: conjunto ativo primeiro).
    let mut handles: HashMap<String, Handle<AnimationClip>> = HashMap::default();
    let mut missing = vec![];
    for n in def.clip_names() {
        match rig.find(set, n).and_then(|i| base.get(i)).map(|x| &x.node_type) {
            Some(AnimationNodeType::Clip(h)) => { handles.insert(n.to_string(), h.clone()); }
            _ => missing.push(n),
        }
    }
    for n in missing { anim::unknown(&load.sc, id, n, path, rig.names(set)); }
    let lens: HashMap<String, f32> = handles.iter().map(|(n, h)| (n.clone(), load.clips.get(h).map_or(1.0, |c| c.duration()).max(1e-3))).collect();
    // Alvos (ossos e malhas) do modelo: os de fora da mascara de cada camada entram no grupo dela.
    let mut all_targets: Vec<(AnimationTargetId, Entity)> = vec![];
    let mut todo = vec![player];
    while let Some(k) = todo.pop() {
        if let Ok((t, _)) = targets.get(k) { all_targets.push((*t, k)); }
        if let Ok(c) = kids.get(k) { todo.extend(c.iter()); }
    }
    if all_targets.is_empty() { return None; }
    let mut g = AnimationGraph::new();
    for (li, l) in def.layers.iter().enumerate().skip(1).filter(|(_, l)| !l.mask.is_empty()).take(63) {
        let keys: Vec<String> = l.mask.iter().map(|b| core::glb::bone_key(b)).collect();
        for (t, e) in &all_targets {
            if !inside(*e, player, &keys, targets, up) { g.add_target_to_mask_group(*t, li as u32); }
        }
    }
    let mut nodes: Vec<Vec<Vec<Option<AnimationNodeIndex>>>> = def.layers.iter().map(|l| l.states.iter().map(|s| vec![None; s.clips().len()]).collect()).collect();
    let (mut all, mut firsts) = (vec![], HashMap::default());
    let mut parent = g.root;
    for li in (0..def.layers.len()).rev() {
        let l = &def.layers[li];
        let mask: AnimationMask = if li > 0 && li < 64 && !l.mask.is_empty() { 1 << li } else { 0 };
        // An additive layer adds to the ones below: they come first in its node (Bevy adds in the order of the nodes).
        let add = (li > 0 && l.additive).then(|| g.add_additive_blend(1.0, parent));
        let at = add.unwrap_or(parent);
        // Camadas de baixo: um no de mistura com peso 1 ao lado dos clipes desta.
        let below = if li > 0 { Some(g.add_blend(1.0, at)) } else { None };
        for (si, s) in l.states.iter().enumerate() {
            for (ci, c) in s.clips().into_iter().enumerate() {
                let Some(h) = handles.get(c) else { continue };
                if let (Some(_), Some(b)) = (add, below) {
                    // The first frame: taken away from the movement, and kept below for the bones that nothing there moves.
                    let pair = [g.add_clip_with_mask(h.clone(), mask, -1.0, at), g.add_clip_with_mask(h.clone(), mask, BELOW, b)];
                    let n = g.add_clip_with_mask(h.clone(), mask, 1.0, at);
                    firsts.insert(n, pair);
                    all.extend(pair);
                    nodes[li][si][ci] = Some(n);
                    all.push(n);
                    continue;
                }
                let n = g.add_clip_with_mask(h.clone(), mask, 1.0, parent);
                nodes[li][si][ci] = Some(n);
                all.push(n);
            }
        }
        if let Some(b) = below { parent = b; }
    }
    Some(Shared { graph: load.graphs.add(g), nodes, all, lens, firsts })
}
/// O alvo `e` esta embaixo de um osso da mascara (ou e um deles)?
fn inside(mut e: Entity, top: Entity, keys: &[String], targets: &Query<(&AnimationTargetId, Option<&Name>)>, up: &Query<(&ChildOf, Option<&Name>)>) -> bool {
    loop {
        let name = targets.get(e).ok().and_then(|t| t.1).or_else(|| up.get(e).ok().and_then(|u| u.1));
        if name.is_some_and(|n| keys.contains(&core::glb::bone_key(n.as_str()))) { return true; }
        if e == top { return false; }
        match up.get(e) { Ok((p, _)) => e = p.parent(), Err(_) => return false }
    }
}

/// Root motion: o quanto o quadril andou para frente e para os lados neste quadro vira passo do objeto, e o quadril
/// volta para cima dele. Altura (pulo, balanco) fica com a animacao. Um salto grande (volta da animacao ao inicio)
/// nao conta.
#[allow(clippy::type_complexity)]
fn root_motion(mut q: Query<(&mut Machine, &mut Transform, Option<&ChildOf>), With<Obj>>, mut bones: Query<&mut Transform, Without<Obj>>, names: Query<(Entity, &Name)>,
    kids: Query<&Children>, globals: Query<&GlobalTransform>, up: Query<&ChildOf>, players: Query<&AnimationPlayer>) {
    for (mut m, mut tf, parent) in &mut q {
        if !m.def.root_motion { continue; }
        let Some(player) = m.built.as_ref().and_then(|b| b.players.first().copied()) else { continue };
        // Animacao pausada (ragdoll, regiao dormindo): o quadril e de outro dono. Ao voltar, o primeiro quadro nao conta.
        if players.get(player).is_ok_and(|p| p.all_paused()) {
            if let Some(r) = m.root.as_mut() { r.last = None; }
            continue;
        }
        if m.root.is_none() {
            // Quadril: o osso "hips" ou "pelvis"; sem ele, o primeiro osso com nome embaixo do tocador.
            let mut todo = vec![player];
            let (mut hips, mut first) = (None, None);
            while let Some(k) = todo.pop() {
                if let Ok((_, n)) = names.get(k) && k != player && bones.contains(k) {
                    let key = core::glb::bone_key(n.as_str());
                    if hips.is_none() && (key == "hips" || key == "pelvis") { hips = Some(k); }
                    if first.is_none() && kids.get(k).is_ok_and(|c| c.len() > 1) { first = Some(k); }
                }
                if let Ok(c) = kids.get(k) { todo.splice(0..0, c.iter().rev()); }
            }
            let Some(bone) = hips.or(first) else { continue };
            let Ok(t) = bones.get(bone) else { continue };
            m.root = Some(Root { bone, rest: t.translation, last: None });
        }
        let root = m.root.as_mut().unwrap();
        let Ok(mut bt) = bones.get_mut(root.bone) else { m.root = None; continue };
        let now = bt.translation;
        let step = root.last.map_or(Vec3::ZERO, |l| Vec3::new(now.x - l.x, 0.0, now.z - l.z));
        root.last = Some(now);
        (bt.translation.x, bt.translation.z) = (root.rest.x, root.rest.z);
        if step.length() > 0.5 || step == Vec3::ZERO { continue; }
        // Do espaco do pai do osso para o mundo, e do mundo para o pai do objeto.
        let Some(bone_parent) = up.get(root.bone).ok().map(|p| p.parent()) else { continue };
        let Ok(g) = globals.get(bone_parent) else { continue };
        let world = g.affine().transform_vector3(step);
        let local = match parent.and_then(|p| globals.get(p.parent()).ok()) { Some(pg) => pg.affine().inverse().transform_vector3(world), None => world };
        tf.translation += local;
    }
}

// ---------------------------------------------------------------- blend shapes

/// Pesos pedidos para os blend shapes do modelo (cena, script, timeline). So custa quando muda.
#[derive(Component, Default)]
pub struct Shapes { want: Vec<(String, f32)>, pending: bool }
/// Pede o peso de um blend shape; aplica no proximo quadro (o modelo pode ainda estar carregando).
pub fn set_shape(world: &mut World, e: Entity, name: &str, w: f32) {
    let w = if w.is_finite() { w.clamp(0.0, 1.0) } else { 0.0 };
    let mut ent = world.entity_mut(e);
    if ent.get::<Shapes>().is_none() { ent.insert(Shapes::default()); }
    let mut s = ent.get_mut::<Shapes>().unwrap();
    if s.want.iter().any(|(n, v)| n == name && *v == w) { return; }
    match s.want.iter_mut().find(|(n, _)| n == name) { Some(x) => x.1 = w, None => s.want.push((name.to_string(), w)) }
    s.pending = true;
}
/// Pesos de partida da cena (`model.blend_shapes`).
pub fn start_shapes(world: &mut World, e: Entity, m: &core::Model) { for (n, w) in &m.blend_shapes { set_shape(world, e, n, *w); } }

fn shapes(mut q: Query<(Entity, &Obj, &mut Shapes)>, kids: Query<&Children>, objs: Query<(), With<Obj>>, mut morphs: Query<&mut MorphWeights>, meshes: Res<Assets<Mesh>>,
    sc: Res<script::Scripts>) {
    for (e, obj, mut s) in &mut q {
        if !s.pending { continue; }
        // O modelo ainda nao apareceu (a cena do arquivo entra como filho, e os nos dela depois): espera.
        let ready = kids.get(e).into_iter().flatten().filter(|k| !objs.contains(**k)).any(|k| kids.get(*k).is_ok_and(|c| !c.is_empty()));
        if !ready { continue; }
        let mut found: Vec<String> = vec![];
        let mut done = vec![false; s.want.len()];
        let mut todo: Vec<Entity> = kids.get(e).map(|c| c.to_vec()).unwrap_or_default();
        while let Some(k) = todo.pop() {
            if objs.contains(k) { continue; }
            if let Ok(mut mw) = morphs.get_mut(k) {
                let names: Vec<String> = mw.first_mesh().and_then(|h| meshes.get(h)).and_then(|m| m.try_morph_target_names().ok().flatten().map(<[String]>::to_vec)).unwrap_or_default();
                for (i, (n, w)) in s.want.iter().enumerate() {
                    if let Some(j) = names.iter().position(|x| x == n) && let Some(x) = mw.weights_mut().get_mut(j) { *x = *w; done[i] = true; }
                }
                found.extend(names);
            }
            if let Ok(c) = kids.get(k) { todo.extend(c.iter()); }
        }
        for (n, _) in s.want.iter().zip(&done).filter(|(_, d)| !**d).map(|(x, _)| x) {
            let has = if found.is_empty() { "The model has no blend shapes.".to_string() } else { format!("Use: {}.", found.join(", ")) };
            sc.shared.lock().unwrap().error(format!("{}: blend shape \"{n}\" doesn't exist. {has}", obj.def.id));
        }
        // Os que nao existem saem da lista: o aviso nao se repete.
        let keep: Vec<(String, f32)> = s.want.iter().zip(&done).filter(|(_, d)| **d).map(|(x, _)| x.clone()).collect();
        s.want = keep;
        s.pending = false;
    }
}
