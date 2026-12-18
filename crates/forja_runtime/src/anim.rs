//! Animacao por nome: clipes de um modelo 3D (.glb) ou quadros de uma imagem 2D, com as mesmas funcoes de script.
use crate::{core::Sprite, *};
use bevy::{gltf::Gltf, prelude::*};
use std::time::Duration;

/// Tempo de mistura entre duas poses quando o script nao diz outro.
pub const FADE: f32 = 0.2;

#[derive(Component)]
pub struct Anim {
    src: Src,
    /// Animacao pedida. Vazio = nenhuma
    pub name: String,
    pub speed: f32,
    once: bool,
    fade: f32,
    /// Falta comecar a tocar `name`
    pending: bool,
    done: bool,
}
enum Src {
    /// `from`: arquivos so com animacoes que tocam neste modelo (retarget). `sets`: conjuntos trocaveis (nome,
    /// arquivo), e `set` o ativo ("" = nenhum)
    Model { path: String, from: Vec<String>, sets: Vec<(String, String)>, set: String, players: Vec<Entity> },
    Sheet { flip: (bool, bool), at: f32, shown: Option<(u32, bool, bool)> },
}
impl Anim {
    fn new(src: Src, name: Option<&String>, speed: f32) -> Self {
        Self { src, name: name.cloned().unwrap_or_default(), speed, once: false, fade: 0.0, pending: name.is_some(), done: false }
    }
    pub fn model(m: &core::Model) -> Self {
        let sets = m.animation_sets.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        Self::new(Src::Model { path: m.path.clone(), from: m.animations_from.clone(), sets, set: m.animation_set.clone().unwrap_or_default(), players: vec![] }, m.animation.as_ref(), m.animation_speed)
    }
    pub fn sheet(s: &Sprite) -> Self { Self::new(Src::Sheet { flip: (s.flip_x, s.flip_y), at: 0.0, shown: None }, s.animation.as_ref().or(s.animations.first().map(|a| &a.name)), 1.0) }
    /// Pedir de novo a mesma animacao nao a recomeca: da para chamar em todo on_update.
    pub fn play(&mut self, name: &str, fade: f32, once: bool) {
        if self.name == name && self.once == once && !self.done { return; }
        (self.name, self.fade, self.once, self.pending, self.done) = (name.into(), fade.max(0.0), once, true, false);
    }
    /// The animation plays once and stops (play_once), instead of repeating.
    pub fn once(&self) -> bool { self.once }
    pub fn flip(&mut self, x: bool, y: bool) { if let Src::Sheet { flip, .. } = &mut self.src { *flip = (x, y); } }
    /// Troca o conjunto ativo. A animacao que esta tocando passa para a versao do conjunto novo, com mistura.
    pub fn set_set(&mut self, name: &str) -> Result<(), String> {
        let Src::Model { sets, set, .. } = &mut self.src else { return Err("animation sets only work on a model".into()) };
        if !name.is_empty() && !sets.iter().any(|s| s.0 == name) {
            let all: Vec<&str> = sets.iter().map(|s| s.0.as_str()).collect();
            return Err(format!("animation set \"{name}\" doesn\'t exist. {}", if all.is_empty() { "Put the files in animation_sets.".into() } else { format!("Use: {}.", all.join(", ")) }));
        }
        if set == name { return Ok(()); }
        *set = name.into();
        if !(self.once && self.done) { (self.pending, self.fade) = (true, FADE); }
        Ok(())
    }
}

/// Grafo de animacao de cada arquivo, dividido por todos os objetos que usam o mesmo modelo (e os mesmos
/// arquivos de animacao: a chave e o modelo seguido deles, um por linha).
#[derive(Resource, Default)]
struct Rigs { files: HashMap<String, Handle<Gltf>>, ready: HashMap<String, Rig> }
/// `clips`: as do modelo e de animations_from. `sets`: as de cada conjunto, no mesmo grafo, para a troca misturar.
struct Rig { graph: Handle<AnimationGraph>, clips: Vec<(String, AnimationNodeIndex)>, sets: HashMap<String, Vec<(String, AnimationNodeIndex)>> }
impl Rig {
    fn find(&self, set: &str, name: &str) -> Option<AnimationNodeIndex> {
        let by_name = |l: &[(String, AnimationNodeIndex)]| l.iter().find(|c| c.0 == name).map(|c| c.1);
        self.sets.get(set).and_then(|l| by_name(l)).or_else(|| by_name(&self.clips)).or_else(|| self.clips.get(name.parse::<usize>().ok()?).map(|c| c.1))
    }
    fn names(&self, set: &str) -> Vec<String> {
        let mut all: Vec<String> = self.clips.iter().map(|c| c.0.clone()).collect();
        for (n, _) in self.sets.get(set).into_iter().flatten() { if !all.contains(n) { all.push(n.clone()); } }
        all
    }
}
fn rig_key(path: &str, from: &[String], sets: &[(String, String)]) -> String {
    std::iter::once(path.to_string()).chain(from.iter().cloned()).chain(sets.iter().map(|(n, f)| format!("{n}={f}"))).collect::<Vec<_>>().join("\n")
}
fn rig_model(key: &str) -> &str { key.split('\n').next().unwrap_or(key) }

pub fn plugin(app: &mut App) { app.init_resource::<Rigs>().init_resource::<retarget::Shared>().add_systems(Update, (models, sheets)); }

/// Modelos com animacao guardados agora (relatorio do `run`: a regiao que sai solta os dela).
pub fn cached(world: &World) -> Vec<String> { let mut v: Vec<String> = world.resource::<Rigs>().files.keys().cloned().collect(); v.sort(); v }

/// Solta os modelos que a cena nao usa.
pub fn keep(world: &mut World, models: &std::collections::HashSet<&str>) {
    let mut r = world.resource_mut::<Rigs>();
    r.files.retain(|p, _| models.contains(p.as_str()));
    r.ready.retain(|p, _| models.contains(rig_model(p)));
    world.resource_mut::<retarget::Shared>().keep(models);
}

fn unknown(sc: &script::Scripts, id: &str, name: &str, file: &str, all: Vec<String>) {
    let has = if all.is_empty() { "The file has no animations.".into() } else { format!("Use: {}.", all.join(", ")) };
    sc.shared.lock().unwrap().error(format!("{id}: animation \"{name}\" doesn\'t exist in {file}. {has}"));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)] // sistema do Bevy
fn models(mut cmd: Commands, mut q: Query<(Entity, &Obj, &mut Anim)>, tree: Query<(Option<&Children>, Has<Obj>, Has<AnimationPlayer>)>, mut players: Query<(&mut AnimationPlayer, Option<&mut AnimationTransitions>)>,
    server: Res<AssetServer>, gltfs: Res<Assets<Gltf>>, mut graphs: ResMut<Assets<AnimationGraph>>, mut rigs: ResMut<Rigs>, sc: Res<script::Scripts>, mut changed: MessageReader<AssetEvent<Gltf>>,
    (mut shared, mut clips, disk, time, mut every): (ResMut<retarget::Shared>, ResMut<Assets<AnimationClip>>, Option<Res<DiskRoot>>, Res<Time<Real>>, Local<f32>)) {
    // O arquivo mudou: a lista de animacoes e relida.
    for ev in changed.read() { if let AssetEvent::Modified { id } = ev { let r = &mut *rigs; r.ready.retain(|p, _| r.files.get(rig_model(p)).is_none_or(|h| h.id() != *id)); } }
    // No editor, um arquivo de animacoes trocado no disco refaz a adaptacao (uma olhada por segundo).
    let mut redo = vec![];
    if let Some(d) = &disk && { *every += time.delta_secs(); *every >= 1.0 } {
        *every = 0.0;
        redo = shared.stale(&d.0);
        rigs.ready.retain(|k, _| !redo.iter().any(|m| m == rig_model(k)));
    }
    for (e, obj, mut a) in &mut q {
        // Os scripts so leem o nome, e quem troca o nome avisa. Sem isto, todo modelo parado contaria como mudado.
        let a = a.bypass_change_detection();
        let Src::Model { path, from, sets, set, players: mine } = &mut a.src else { continue };
        if a.name.is_empty() { continue; }
        if redo.contains(path) { a.pending = true; }
        if !a.pending && !a.once { continue; }
        let rigs = &mut *rigs;
        let key = rig_key(path, from, sets);
        if !rigs.ready.contains_key(&key) {
            let h = rigs.files.entry(path.clone()).or_insert_with(|| server.load(path.clone()));
            let Some(g) = gltfs.get(&*h) else { continue };
            // Clipes de outros arquivos, adaptados a este esqueleto. Enquanto algum le, espera.
            let mut extra: Vec<(String, Handle<AnimationClip>)> = vec![];
            let mut packs: Vec<(String, Vec<(String, Handle<AnimationClip>)>)> = vec![];
            let mut wait = false;
            for (f, pack) in from.iter().map(|f| (f, None)).chain(sets.iter().map(|(n, f)| (f, Some(n)))) {
                match shared.get(&server, &mut clips, disk.as_ref().map(|d| d.0.as_path()), path, f) {
                    retarget::State::Wait => wait = true,
                    retarget::State::Ready(c) => match pack { None => extra.extend(c.iter().cloned()), Some(n) => packs.push((n.clone(), c.to_vec())) },
                    retarget::State::Failed(m) => sc.shared.lock().unwrap().error(format!("{}: {} {m}", obj.def.id, pack.map_or("animations_from".into(), |n| format!("animation_sets.{n}")))),
                }
            }
            if wait { continue; }
            let name = |i: usize| g.named_animations.iter().find(|(_, h)| **h == g.animations[i]).map_or_else(|| i.to_string(), |(n, _)| n.to_string());
            let mut all: Vec<(String, Handle<AnimationClip>)> = (0..g.animations.len()).map(|i| (name(i), g.animations[i].clone())).collect();
            // Nome repetido: vale o do proprio modelo, depois o do primeiro arquivo.
            for (n, h) in extra { if !all.iter().any(|(m, _)| *m == n) { all.push((n, h)); } }
            let base = all.len();
            let (graph, nodes) = AnimationGraph::from_clips(all.iter().map(|c| c.1.clone()).chain(packs.iter().flat_map(|p| p.1.iter().map(|c| c.1.clone()))));
            let mut nodes = nodes.into_iter();
            let clips = all.into_iter().zip(nodes.by_ref().take(base)).map(|((name, _), n)| (name, n)).collect();
            let sets = packs.into_iter().map(|(set, l)| { let l = l.into_iter().zip(nodes.by_ref()).map(|((name, _), n)| (name, n)).collect(); (set, l) }).collect();
            rigs.ready.insert(key.clone(), Rig { graph: graphs.add(graph), clips, sets });
        }
        let rig = &rigs.ready[&key];
        let Some(node) = rig.find(set, &a.name) else {
            unknown(&sc, &obj.def.id, &a.name, path, rig.names(set));
            (a.pending, a.once) = (false, false);
            continue;
        };
        if a.pending {
            // O esqueleto aparece alguns quadros depois do objeto. Outro objeto dentro deste cuida das proprias animacoes.
            mine.retain(|p| players.contains(*p));
            if mine.is_empty() {
                let mut todo: Vec<Entity> = tree.get(e).ok().and_then(|t| t.0).into_iter().flatten().copied().collect();
                while let Some(k) = todo.pop() {
                    let Ok((kids, object, player)) = tree.get(k) else { continue };
                    if object { continue; }
                    if player { mine.push(k); }
                    todo.extend(kids.into_iter().flatten());
                }
                // Modelo sem animacao propria tocando as de outro arquivo: os ossos ganham alvo aqui.
                if mine.is_empty() && !(from.is_empty() && sets.is_empty()) { cmd.queue(move |w: &mut World| { retarget::bind(w, e); }); }
            }
            if mine.is_empty() { continue; }
            let repeat = if a.once { bevy::animation::RepeatAnimation::Never } else { bevy::animation::RepeatAnimation::Forever };
            for p in mine.iter() {
                let Ok((mut player, old)) = players.get_mut(*p) else { continue };
                // Zero viraria divisao por zero na mistura.
                let fade = Duration::from_secs_f32(a.fade.max(1e-3));
                match old {
                    Some(mut t) => {
                        t.play(&mut player, node, fade).replay();
                        if let Some(x) = player.animation_mut(node) { x.set_repeat(repeat).set_speed(a.speed); }
                        // O grafo pode ter sido refeito (arquivo trocado no disco).
                        cmd.entity(*p).insert(AnimationGraphHandle(rig.graph.clone()));
                    }
                    None => {
                        let mut t = AnimationTransitions::new();
                        t.play(&mut player, node, fade).set_repeat(repeat).set_speed(a.speed);
                        cmd.entity(*p).insert((AnimationGraphHandle(rig.graph.clone()), t));
                    }
                }
            }
            a.pending = false;
        } else if !a.done && mine.iter().any(|p| players.get(*p).is_ok_and(|(p, _)| p.animation(node).is_some_and(|x| x.is_finished()))) {
            a.done = true;
            sc.shared.lock().unwrap().ended.push((obj.def.id.clone(), a.name.clone()));
        }
    }
}
/// Troca o conjunto de animacoes do objeto. Fica tambem no objeto: set_model mantem o conjunto.
pub fn set_animation_set(world: &mut World, e: Entity, name: &str) -> Result<(), String> {
    let Some(mut a) = world.get_mut::<Anim>(e) else { return Err("the object has no model".into()) };
    a.set_set(name)?;
    if let Some(mut o) = world.get_mut::<Obj>(e) && let Some(m) = &mut o.bypass_change_detection().def.components.model {
        m.animation_set = (!name.is_empty()).then(|| name.to_string());
    }
    Ok(())
}
/// Muda a velocidade do que ja esta tocando.
pub fn speed(world: &mut World, e: Entity, v: f32) {
    let Some(mut a) = world.get_mut::<Anim>(e) else { return };
    a.speed = v;
    let Src::Model { players, .. } = &a.src else { return };
    for p in players.clone() {
        let main = world.get::<AnimationTransitions>(p).and_then(|t| t.get_main_animation());
        if let Some(n) = main && let Some(mut p) = world.get_mut::<AnimationPlayer>(p) && let Some(x) = p.animation_mut(n) { x.set_speed(v); }
    }
}

fn sheets(mut q: Query<(&Obj, &mut Anim, &mut Mesh3d)>, time: Res<Time>, mut cache: ResMut<spawn::Cache>, mut meshes: ResMut<Assets<Mesh>>, sc: Res<script::Scripts>) {
    for (obj, mut a, mut mesh) in &mut q {
        // Igual a `models`: passar de quadro nao e mudanca para os scripts.
        let a = a.bypass_change_detection();
        let (Src::Sheet { flip, at, shown }, Some(def)) = (&mut a.src, &obj.def.components.sprite) else { continue };
        let (first, last) = if a.name.is_empty() { (0, def.frames() - 1) } else {
            match def.animation(&a.name) {
                Some(c) => (c.from, c.to.max(c.from)),
                None => {
                    if a.pending { unknown(&sc, &obj.def.id, &a.name, &def.image, def.animations.iter().map(|c| c.name.clone()).collect()); a.pending = false; }
                    continue;
                }
            }
        };
        if std::mem::take(&mut a.pending) { *at = 0.0; } else { *at += time.delta_secs() * a.speed * def.fps; }
        let n = (last - first + 1) as f32;
        let k = if a.once { at.clamp(0.0, n - 1.0) } else { at.rem_euclid(n) };
        if a.once && !a.done && *at >= n { a.done = true; sc.shared.lock().unwrap().ended.push((obj.def.id.clone(), a.name.clone())); }
        let want = (first + (k as u32).min(last - first), flip.0, flip.1);
        if *shown != Some(want) { *shown = Some(want); mesh.0 = spawn::quad(&mut cache, &mut meshes, def, want); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Milhares de sprites parados nao podem ser relidos pelos scripts a cada passo.
    #[test]
    fn sprite_parado_nao_conta_como_mudado() {
        let mut app = App::new();
        script::plugin(&mut app);
        let w = app.world_mut();
        w.init_resource::<Time>();
        w.init_resource::<spawn::Cache>();
        w.init_resource::<Assets<Mesh>>();
        let def: core::GameObject = serde_json::from_value(serde_json::json!({"id": "s", "components": {"sprite": {"image": "a.png", "columns": 4}}})).unwrap();
        let a = Anim::sheet(def.components.sprite.as_ref().unwrap());
        let e = w.spawn((Obj { def }, a, Mesh3d::default())).id();
        let mut run = IntoSystem::into_system(sheets);
        run.initialize(w);
        let _ = run.run((), w);
        w.increment_change_tick();
        let since = w.change_tick();
        w.increment_change_tick();
        let _ = run.run((), w);
        let seen = w.entity(e).get_change_ticks::<Anim>().unwrap();
        assert!(!seen.is_changed(since, w.change_tick()), "tocar a animacao marcou o objeto como mudado");
    }
}
