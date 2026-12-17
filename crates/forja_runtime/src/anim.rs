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
    Model { path: String, players: Vec<Entity> },
    Sheet { flip: (bool, bool), at: f32, shown: Option<(u32, bool, bool)> },
}
impl Anim {
    fn new(src: Src, name: Option<&String>, speed: f32) -> Self {
        Self { src, name: name.cloned().unwrap_or_default(), speed, once: false, fade: 0.0, pending: name.is_some(), done: false }
    }
    pub fn model(m: &core::Model) -> Self { Self::new(Src::Model { path: m.path.clone(), players: vec![] }, m.animation.as_ref(), m.animation_speed) }
    pub fn sheet(s: &Sprite) -> Self { Self::new(Src::Sheet { flip: (s.flip_x, s.flip_y), at: 0.0, shown: None }, s.animation.as_ref().or(s.animations.first().map(|a| &a.name)), 1.0) }
    /// Pedir de novo a mesma animacao nao a recomeca: da para chamar em todo on_update.
    pub fn play(&mut self, name: &str, fade: f32, once: bool) {
        if self.name == name && self.once == once && !self.done { return; }
        (self.name, self.fade, self.once, self.pending, self.done) = (name.into(), fade.max(0.0), once, true, false);
    }
    pub fn flip(&mut self, x: bool, y: bool) { if let Src::Sheet { flip, .. } = &mut self.src { *flip = (x, y); } }
}

/// Grafo de animacao de cada arquivo, dividido por todos os objetos que usam o mesmo modelo.
#[derive(Resource, Default)]
struct Rigs { files: HashMap<String, Handle<Gltf>>, ready: HashMap<String, Rig> }
struct Rig { graph: Handle<AnimationGraph>, clips: Vec<(String, AnimationNodeIndex)> }

pub fn plugin(app: &mut App) { app.init_resource::<Rigs>().add_systems(Update, (models, sheets)); }

/// Solta os modelos que a cena nao usa.
pub fn keep(world: &mut World, models: &std::collections::HashSet<&str>) {
    let mut r = world.resource_mut::<Rigs>();
    r.files.retain(|p, _| models.contains(p.as_str()));
    r.ready.retain(|p, _| models.contains(p.as_str()));
}

fn unknown(sc: &script::Scripts, id: &str, name: &str, file: &str, all: Vec<String>) {
    let has = if all.is_empty() { "O arquivo não tem animações.".into() } else { format!("Use: {}.", all.join(", ")) };
    sc.shared.lock().unwrap().error(format!("{id}: a animação \"{name}\" não existe em {file}. {has}"));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)] // sistema do Bevy
fn models(mut cmd: Commands, mut q: Query<(Entity, &Obj, &mut Anim)>, tree: Query<(Option<&Children>, Has<Obj>, Has<AnimationPlayer>)>, mut players: Query<(&mut AnimationPlayer, Option<&mut AnimationTransitions>)>,
    server: Res<AssetServer>, gltfs: Res<Assets<Gltf>>, mut graphs: ResMut<Assets<AnimationGraph>>, mut rigs: ResMut<Rigs>, sc: Res<script::Scripts>, mut changed: MessageReader<AssetEvent<Gltf>>) {
    // O arquivo mudou: a lista de animacoes e relida.
    for ev in changed.read() { if let AssetEvent::Modified { id } = ev { let r = &mut *rigs; r.ready.retain(|p, _| r.files.get(p).is_none_or(|h| h.id() != *id)); } }
    for (e, obj, mut a) in &mut q {
        // Os scripts so leem o nome, e quem troca o nome avisa. Sem isto, todo modelo parado contaria como mudado.
        let a = a.bypass_change_detection();
        let Src::Model { path, players: mine } = &mut a.src else { continue };
        if a.name.is_empty() { continue; }
        if !a.pending && !a.once { continue; }
        let rigs = &mut *rigs;
        if !rigs.ready.contains_key(path.as_str()) {
            let h = rigs.files.entry(path.clone()).or_insert_with(|| server.load(path.clone()));
            let Some(g) = gltfs.get(&*h) else { continue };
            let (graph, nodes) = AnimationGraph::from_clips(g.animations.iter().cloned());
            let name = |i: usize| g.named_animations.iter().find(|(_, h)| **h == g.animations[i]).map_or_else(|| i.to_string(), |(n, _)| n.to_string());
            let clips = nodes.into_iter().enumerate().map(|(i, n)| (name(i), n)).collect();
            rigs.ready.insert(path.clone(), Rig { graph: graphs.add(graph), clips });
        }
        let rig = &rigs.ready[path.as_str()];
        let Some(node) = rig.clips.iter().find(|c| c.0 == a.name).or_else(|| rig.clips.get(a.name.parse::<usize>().ok()?)).map(|c| c.1) else {
            unknown(&sc, &obj.def.id, &a.name, path, rig.clips.iter().map(|c| c.0.clone()).collect());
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
            }
            if mine.is_empty() { continue; }
            let repeat = if a.once { bevy::animation::RepeatAnimation::Never } else { bevy::animation::RepeatAnimation::Forever };
            for p in mine.iter() {
                let Ok((mut player, old)) = players.get_mut(*p) else { continue };
                // Zero viraria divisao por zero na mistura.
                let fade = Duration::from_secs_f32(a.fade.max(1e-3));
                match old {
                    Some(mut t) => { t.play(&mut player, node, fade).replay(); if let Some(x) = player.animation_mut(node) { x.set_repeat(repeat).set_speed(a.speed); } }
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
            match def.animations.iter().find(|c| c.name == a.name) {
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
