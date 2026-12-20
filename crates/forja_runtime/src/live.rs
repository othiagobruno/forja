//! Mudanca ao vivo (docs/REAL_TIME.md): aplica uma versao nova da cena sobre a que esta rodando,
//! mexendo so no que mudou. Posicao, cor, luz e textos mudam no mesmo objeto, sem perder velocidade,
//! juntas nem o `this` do script. So o que muda a natureza do objeto (corpo, colisor, modelo...) e remontado.
use crate::{core::{self, GameObject}, *};
pub use crate::spawn::{live_objects, rotation};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// O que a mudanca fez, objeto por objeto.
#[derive(Default, Debug, PartialEq)]
pub struct Applied {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    /// So posicao, giro, escala, pai ou etiquetas.
    pub moved: Vec<String>,
    /// Malha, luz ou interface trocadas no proprio objeto.
    pub updated: Vec<String>,
    /// Remontados do zero (o script que ja roda continua, com o mesmo estado).
    pub rebuilt: Vec<String>,
    /// O script do objeto mudou: parametros trocados no lugar, ou outro arquivo ligado.
    pub scripts: Vec<String>,
}

/// Componentes que mudam no lugar. Qualquer outro pede remontar o objeto.
const IN_PLACE: [&str; 17] = ["tilemap", "terrain", "lod", "scatter", "nav_agent", "mesh", "materials", "shader", "light", "text", "button", "joystick", "bar", "timeline", "spring_bones", "bone_attachment", "reverb_zone"];

/// O que esta montado e a cena parada do editor, sem nada que o jogo tenha mexido.
#[derive(Resource, Default)]
pub struct Still(pub bool);

/// Versao da cena que espera arquivos novos chegarem (script, modelo ou imagem que o jogo ainda nao tinha).
#[derive(Resource)]
pub struct Waiting { scene: core::Scene, files: Vec<(String, UntypedHandle)> }

/// A versao mais nova da cena: a que espera arquivos, ou a que esta no jogo. Um patch entra por cima desta.
pub fn latest(world: &World) -> Option<core::Scene> {
    world.get_resource::<Waiting>().map(|w| w.scene.clone()).or_else(|| world.resource::<Current>().scene.as_deref().cloned())
}

/// Como `apply`, mas carrega antes o que a versao nova usa e o jogo ainda nao tem. Sem isto um objeto novo
/// nasceria sem script e sem o collider do modelo. Sem arquivo novo, aplica na hora; senao devolve `None` e
/// aplica sozinho quando tudo chegar. Vale so a ultima versao pedida.
pub fn request(world: &mut World, new: core::Scene) -> Option<Applied> {
    let server = world.resource::<AssetServer>().clone();
    let known: HashSet<&str> = world.resource::<Current>().files.iter().map(|f| f.0.as_str()).collect();
    let (models, images) = thrift::files(&new.objects);
    // Com a pasta do projeto a mao (editor), o script e lido direto do disco.
    let scripts: HashSet<&str> = if world.contains_resource::<DiskRoot>() { default() } else { new.objects.iter().filter_map(|o| o.components.script.as_ref()).map(|s| s.path.as_str()).collect() };
    let fresh = |set: HashSet<&str>| set.into_iter().filter(|p| !known.contains(p)).map(String::from).collect::<Vec<_>>();
    let (models, images, scripts) = (fresh(models), fresh(images), fresh(scripts));
    let mut files: Vec<(String, UntypedHandle)> = vec![];
    files.extend(models.into_iter().map(|p| { let h = server.load::<bevy::gltf::Gltf>(p.clone()).untyped(); (p, h) }));
    files.extend(images.into_iter().map(|p| { let h = server.load::<Image>(p.clone()).untyped(); (p, h) }));
    files.extend(scripts.into_iter().map(|p| { let h = server.load::<ScriptAsset>(p.clone()).untyped(); (p, h) }));
    world.insert_resource(Waiting { scene: new, files });
    land(world)
}
/// Aplica a versao que espera, quando os arquivos dela chegaram (ou falharam).
pub fn land(world: &mut World) -> Option<Applied> {
    let server = world.get_resource::<AssetServer>()?.clone();
    if !world.get_resource::<Waiting>()?.files.iter().all(|(_, h)| crate::settled(&server, h.id())) { return None; }
    let w = world.remove_resource::<Waiting>()?;
    for (p, h) in &w.files { if let Some(e) = crate::load_error(world, p, h.id()) { script::error(world, e); } }
    // Segura os arquivos enquanto a cena viver, como os do comeco.
    world.resource_mut::<Current>().files.extend(w.files);
    Some(apply(world, w.scene))
}

/// Aplica `new` sobre a cena em execucao. Sem cena montada, monta do zero.
pub fn apply(world: &mut World, new: core::Scene) -> Applied { change(world, new, false) }
/// Igual a `apply`, com a cena parada: cada objeto fica exatamente onde a cena diz.
pub fn change(world: &mut World, new: core::Scene, still: bool) -> Applied {
    let Some(old) = world.resource::<Current>().scene.clone() else {
        spawn::scene(world, new.clone());
        return Applied { added: spawn::live_objects(&new).iter().map(|o| o.id.clone()).collect(), ..default() };
    };
    let new = std::sync::Arc::new(new);
    let mut out = Applied::default();
    let settings_changed = old.settings != new.settings;
    if settings_changed { spawn::settings(world, &new.settings); }
    let was = spawn::live_objects(&old);
    let before: HashMap<&str, &std::borrow::Cow<GameObject>> = was.iter().map(|o| (o.id.as_str(), o)).collect();
    let after = spawn::live_objects(&new);
    let keep: HashSet<&str> = after.iter().map(|o| o.id.as_str()).collect();
    // Moldes e configuracao vem daqui (create() copia os moldes da cena atual).
    world.resource_mut::<Current>().scene = Some(new.clone());

    let mut gone: Vec<&str> = before.keys().copied().filter(|id| !keep.contains(id)).collect();
    gone.sort();
    for id in gone { remove(world, id); out.removed.push(id.into()); }

    let mut rebuilt = HashSet::new();
    for o in &after {
        let Some(&prev) = before.get(o.id.as_str()) else { continue };
        let Some(e) = world.resource::<Index>().0.get(&o.id).copied() else { continue };
        // Arrastar na tela mexe direto no objeto: parado, quem manda e sempre a cena.
        if still && o.components.model_part.is_none() && o.components.bone_attachment.is_none() && let Some(mut t) = world.get_mut::<Transform>(e) { let want = saved(o); if *t != want { *t = want; } }
        // Quase todos: comparar direto e muito mais barato que abrir cada componente.
        let same = prev == o;
        if same {
            // It points to the new version too: the old one only leaves the memory when nobody does.
            if let Some(mut obj) = world.get_mut::<Obj>(e) && obj.def.from_scene() { obj.bypass_change_detection().def = Def::of(&new, o); }
            if !(settings_changed && o.components.camera.is_some()) { continue; }
        }
        let changed = changed_components(prev, o);
        // A camera guarda nevoa e bloom da configuracao da cena.
        let camera_settings = settings_changed && o.components.camera.is_some();
        if changed.iter().any(|c| c == "script") { out.scripts.push(o.id.clone()); }
        let blocks = prev.components.tilemap.is_some() != o.components.tilemap.is_some();
        if blocks || camera_settings || changed.iter().any(|c| c != "script" && !IN_PLACE.contains(&c.as_str())) {
            rebuild(world, e, prev, Def::of(&new, o));
            rebuilt.insert(o.id.clone());
            out.rebuilt.push(o.id.clone());
            continue;
        }
        let in_place: Vec<&String> = changed.iter().filter(|c| *c != "script").collect();
        if !in_place.is_empty() { update(world, e, o, &in_place); out.updated.push(o.id.clone()); }
        let moved = prev.position != o.position || prev.rotation != o.rotation || prev.scale != o.scale || prev.parent != o.parent || prev.tags != o.tags;
        if moved {
            place(world, e, prev, o);
            if in_place.is_empty() { out.moved.push(o.id.clone()); }
        }
        if prev.cast_shadows != o.cast_shadows || prev.render_layer != o.render_layer { crate::render_layers::apply(world, e, o.cast_shadows, o.render_layer); }
        if let Some(mut obj) = world.get_mut::<Obj>(e) { obj.def = Def::of(&new, o); }
    }

    // Objeto de uma regiao que nao esta carregada (cena grande no editor) espera a regiao dele: nao nasce aqui.
    let fresh: Vec<&std::borrow::Cow<GameObject>> = after.iter().filter(|o| !world.resource::<Index>().0.contains_key(&o.id) && !crate::region::waiting(world, &o.id)).collect();
    for o in &fresh { spawn::object(world, Def::of(&new, o)); out.added.push(o.id.clone()); }
    for o in &fresh { spawn::link(world, o); }
    for o in after.iter().filter(|o| out.added.contains(&o.id) || rebuilt.contains(&o.id) || o.components.model_part.as_ref().is_some_and(|p| rebuilt.contains(&p.of))) { parts::place(world, o); }
    // Juntas por ultimo, com os dois lados ja no lugar: as novas, as remontadas e as que apontam para remontados.
    for o in &after {
        let Some(j) = &o.components.joint else { continue };
        let other = |t: &String| rebuilt.contains(t) || out.added.contains(t) || out.removed.contains(t);
        let touched = rebuilt.contains(&o.id) || out.added.contains(&o.id) || j.to.as_ref().is_some_and(other);
        if touched { spawn::join(world, o); }
    }
    for id in &out.scripts {
        let s = after.iter().find(|o| &o.id == id).and_then(|o| o.components.script.as_ref());
        script::refit(world, id, s);
    }
    script::refresh_templates(world);
    out
}

fn json<T: serde::Serialize>(v: &T) -> Value { serde_json::to_value(v).unwrap_or(Value::Null) }

/// Nomes dos componentes que mudaram (incluindo os que entraram ou sairam).
fn changed_components(a: &GameObject, b: &GameObject) -> Vec<String> {
    let (Value::Object(x), Value::Object(y)) = (json(&a.components), json(&b.components)) else { return vec![] };
    let mut names: Vec<String> = x.keys().chain(y.keys()).filter(|k| x.get(*k) != y.get(*k)).cloned().collect();
    names.sort();
    names.dedup();
    names
}

/// Tira o objeto e os filhos dele do jogo e do indice.
pub(crate) fn remove(world: &mut World, id: &str) {
    let Some(e) = world.resource_mut::<Index>().0.remove(id) else { return };
    let kids: Vec<Entity> = { let mut q = world.query::<&Children>(); q.query(world).iter_descendants(e).collect() };
    world.resource_mut::<Index>().0.retain(|_, v| !kids.contains(v));
    let ids: Vec<String> = kids.iter().chain([&e]).filter_map(|e| world.get::<Obj>(*e)).map(|o| o.def.id.clone()).collect();
    for id in ids { script::detach(world, &id); }
    joint::cut(world, e);
    if let Ok(w) = world.get_entity_mut(e) { w.despawn(); }
}

/// Monta o objeto de novo, mantendo filhos, posicao no indice, velocidade e o script que ja roda.
fn rebuild(world: &mut World, e: Entity, prev: &GameObject, o: Def) {
    let tf = pose(world, e, prev, &o);
    let speed = (world.get::<LinearVelocity>(e).copied(), world.get::<AngularVelocity>(e).copied());
    let goal = world.get::<nav::Agent>(e).and_then(|a| a.goal());
    // Pedacos do terreno e versoes leves sao refeitos junto com o objeto.
    let kids: Vec<Entity> = world.get::<Children>(e).map(|c| c.iter().filter(|k| world.get::<crate::terrain::Made>(*k).is_none() && world.get::<crate::cloth::Drawn>(*k).is_none()).collect()).unwrap_or_default();
    for k in &kids { world.entity_mut(*k).remove::<ChildOf>(); }
    joint::cut(world, e);
    world.entity_mut(e).despawn();
    let n = spawn::object_with(world, o.clone(), false);
    world.entity_mut(n).insert(tf);
    if let (Some(l), Some(a)) = speed && o.components.rigidbody.is_some() { world.entity_mut(n).insert((l, a)); }
    if goal.is_some() && let Some(mut a) = world.get_mut::<nav::Agent>(n) { a.go(goal, None); }
    spawn::link(world, &o);
    for k in kids { world.entity_mut(k).insert(ChildOf(n)); }
}

/// Troca malha, luz e interface no proprio objeto.
fn update(world: &mut World, e: Entity, o: &GameObject, changed: &[&String]) {
    let c = &o.components;
    match &c.mesh {
        Some(m) => spawn::mesh_parts(world, e, m, c.materials.as_ref()),
        None if c.sprite.is_none() && c.tilemap.is_none() => { world.entity_mut(e).remove::<(Mesh3d, MeshMaterial3d<StandardMaterial>)>(); }
        None => {}
    }
    // Depois da malha: os materiais por parte vao por cima da cor nova.
    match &c.materials { Some(m) => material::attach(world, e, m), None => material::detach(world, e) }
    // Por ultimo: o shader troca o material que a malha e os materiais acabaram de por.
    match &c.shader { Some(s) => crate::wgsl::attach(world, e, s), None => crate::wgsl::detach(world, e) }
    if changed.iter().any(|c| *c == "nav_agent") {
        match &c.nav_agent {
            Some(n) => match world.get_mut::<nav::Agent>(e) { Some(mut a) => a.refit(n), None => nav::attach(world, e, n, c) },
            None => { world.entity_mut(e).remove::<nav::Agent>(); }
        }
    }
    if let Some(m) = &c.tilemap && changed.iter().any(|c| *c == "tilemap") { tilemap::attach(world, e, &o.id, m); }
    if changed.iter().any(|c| *c == "terrain") && let Some(t) = &c.terrain { crate::terrain::attach(world, e, &o.id, t); }
    if changed.iter().any(|c| *c == "lod") { match &c.lod { Some(l) => crate::lod::attach(world, e, l), None => crate::lod::detach(world, e) } }
    if changed.iter().any(|c| *c == "scatter") { match &c.scatter { Some(s) => crate::scatter::attach(world, e, s), None => crate::scatter::detach(world, e) } }
    if changed.iter().any(|c| *c == "spring_bones") { match &c.spring_bones { Some(s) => crate::springs::attach(world, e, s), None => crate::springs::detach(world, e) } }
    if changed.iter().any(|c| *c == "bone_attachment") { match &c.bone_attachment { Some(b) => crate::bone_attachment::attach(world, e, b), None => crate::bone_attachment::detach(world, e) } }
    if changed.iter().any(|c| *c == "reverb_zone") { match &c.reverb_zone { Some(z) => { world.entity_mut(e).insert(sound::EchoZone(z.clone())); } None => { world.entity_mut(e).remove::<sound::EchoZone>(); } } }
    if changed.iter().any(|c| *c == "timeline") {
        match &c.timeline { Some(t) => timeline::refit(world, e, t), None => timeline::detach(world, e) }
    }
    match &c.light {
        Some(l) => spawn::light(world, e, l),
        None => { world.entity_mut(e).remove::<(DirectionalLight, PointLight, SpotLight)>(); }
    }
    world.entity_mut(e).despawn_related::<fx::Owns>();
    fx::ui(world, e, c);
}

fn saved(o: &GameObject) -> Transform { Transform { translation: o.position.into(), rotation: spawn::rotation(o.rotation), scale: o.scale.into() } }
/// Onde o objeto fica: o numero que a pessoa mudou vale, e os outros seguem como o jogo deixou.
/// Assim, mudar a altura de um carro andando nao o leva de volta para a largada.
fn pose(world: &World, e: Entity, prev: &GameObject, o: &GameObject) -> Transform {
    let saved = saved(o);
    let Some(live) = world.get::<Transform>(e).filter(|_| prev.parent == o.parent) else { return saved };
    let mix = |live: Vec3, a: core::V3, b: core::V3| Vec3::from(std::array::from_fn::<f32, 3, _>(|i| if a[i] == b[i] { live[i] } else { b[i] }));
    Transform {
        translation: mix(live.translation, prev.position, o.position),
        rotation: if prev.rotation == o.rotation { live.rotation } else { spawn::rotation(mix(degrees(live.rotation), prev.rotation, o.rotation).into()) },
        scale: mix(live.scale, prev.scale, o.scale),
    }
}
/// Giro em graus, na mesma ordem do campo `rotation` da cena.
pub fn degrees(q: Quat) -> Vec3 { let (y, x, z) = q.to_euler(EulerRot::YXZ); Vec3::new(x, y, z) * 180.0 / std::f32::consts::PI }

/// Posicao, giro, escala, pai e etiquetas.
fn place(world: &mut World, e: Entity, prev: &GameObject, o: &GameObject) {
    let tf = pose(world, e, prev, o);
    let parent = o.parent.as_ref().and_then(|p| world.resource::<Index>().0.get(p).copied());
    let mut w = world.entity_mut(e);
    w.insert(tf);
    match parent { Some(p) => { w.insert(ChildOf(p)); } None => { w.remove::<ChildOf>(); } }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> World {
        let mut w = World::new();
        w.insert_resource(EditMode);
        w.init_resource::<Index>();
        w.init_resource::<Current>();
        w.init_resource::<spawn::Cache>();
        w.init_resource::<Assets<Mesh>>();
        w.init_resource::<Assets<StandardMaterial>>();
        w
    }
    fn scene(objs: Value) -> core::Scene { serde_json::from_value(serde_json::json!({"objects": objs})).unwrap() }
    fn ent(w: &World, id: &str) -> Entity { w.resource::<Index>().0[id] }
    fn base() -> Value {
        serde_json::json!([
            {"id": "box", "position": [0, 1, 0], "components": {"mesh": {"shape": "box", "color": "#ff0000"}, "collider": {}}},
            {"id": "hat", "parent": "box", "position": [0, 1, 0], "components": {"mesh": {"shape": "cone", "color": "#00ff00"}}},
        ])
    }

    #[test]
    fn mover_e_trocar_cor_nao_recriam_o_objeto() {
        let mut w = world();
        apply(&mut w, scene(base()));
        let (e, mat) = (ent(&w, "box"), w.get::<MeshMaterial3d<StandardMaterial>>(ent(&w, "box")).unwrap().0.clone());
        let mut v = base();
        v[0]["position"] = serde_json::json!([3, 1, 0]);
        let r = apply(&mut w, scene(v.clone()));
        assert_eq!(r.moved, vec!["box"]);
        assert_eq!(ent(&w, "box"), e);
        assert_eq!(w.get::<Transform>(e).unwrap().translation, Vec3::new(3.0, 1.0, 0.0));
        v[0]["components"]["mesh"]["color"] = "#0000ff".into();
        let r = apply(&mut w, scene(v));
        assert_eq!((r.updated, r.rebuilt), (vec!["box".to_string()], vec![]));
        assert_eq!(ent(&w, "box"), e);
        assert_ne!(w.get::<MeshMaterial3d<StandardMaterial>>(e).unwrap().0, mat);
        assert_eq!(w.get::<Obj>(e).unwrap().def.components.mesh.as_ref().unwrap().color, "#0000ff");
    }

    #[test]
    fn trocar_o_colisor_remonta_e_mantem_os_filhos() {
        let mut w = world();
        apply(&mut w, scene(base()));
        let (old, hat) = (ent(&w, "box"), ent(&w, "hat"));
        let mut v = base();
        v[0]["components"]["collider"] = serde_json::json!({"sensor": true});
        let r = apply(&mut w, scene(v));
        assert_eq!(r.rebuilt, vec!["box"]);
        let new = ent(&w, "box");
        assert_ne!(new, old);
        assert!(w.get_entity(old).is_err(), "a entidade antiga precisa sumir");
        assert_eq!(ent(&w, "hat"), hat, "o filho continua o mesmo");
        assert_eq!(w.get::<ChildOf>(hat).unwrap().parent(), new);
        assert!(w.get::<avian3d::prelude::Sensor>(new).is_some());
    }

    #[test]
    fn remover_o_pai_tira_os_filhos_e_novo_objeto_aparece() {
        let mut w = world();
        apply(&mut w, scene(base()));
        let r = apply(&mut w, scene(serde_json::json!([{"id": "lamp", "components": {"light": {"kind": "point", "intensity": 1000.0}}}])));
        assert_eq!((r.removed, r.added), (vec!["box".to_string(), "hat".to_string()], vec!["lamp".to_string()]));
        let ix = &w.resource::<Index>().0;
        assert!(!ix.contains_key("hat") && !ix.contains_key("box"));
        assert!(w.get::<PointLight>(ix["lamp"]).is_some());
    }

    #[test]
    fn trocar_o_tipo_da_luz_nao_deixa_a_antiga() {
        let mut w = world();
        apply(&mut w, scene(serde_json::json!([{"id": "lamp", "components": {"light": {"kind": "point", "intensity": 1000.0}}}])));
        let e = ent(&w, "lamp");
        let r = apply(&mut w, scene(serde_json::json!([{"id": "lamp", "components": {"light": {"kind": "spot", "intensity": 1000.0}}}])));
        assert_eq!(r.updated, vec!["lamp"]);
        assert!(w.get::<PointLight>(e).is_none() && w.get::<SpotLight>(e).is_some());
    }

    /// Editor parado: arrastar mexe no objeto sem avisar a cena. Desfazer tem de voltar ao lugar da cena.
    #[test]
    fn parado_o_objeto_volta_para_onde_a_cena_diz() {
        let mut w = world();
        change(&mut w, scene(base()), true);
        let e = ent(&w, "box");
        w.get_mut::<Transform>(e).unwrap().translation = Vec3::new(7.0, 7.0, 7.0);
        let r = change(&mut w, scene(base()), true);
        assert_eq!(r, Applied::default(), "a cena e a mesma: nada e remontado");
        assert_eq!((ent(&w, "box"), w.get::<Transform>(e).unwrap().translation), (e, Vec3::new(0.0, 1.0, 0.0)));
    }

    /// Numa cena enorme, mudar um objeto nao pode custar o mesmo que montar a cena.
    #[test]
    fn mudar_um_de_dez_mil_mexe_so_nele() {
        let mut w = world();
        let objs = |x: f32| (0..10_000).map(|i| serde_json::json!({"id": format!("o{i}"), "position": [if i == 5000 { x } else { 0.0 }, 0, i], "components": {"mesh": {"shape": "box"}, "collider": {}}})).collect::<Vec<_>>();
        let t = std::time::Instant::now();
        change(&mut w, scene(objs(0.0).into()), true);
        let (full, next) = (t.elapsed(), scene(objs(3.0).into()));
        let t = std::time::Instant::now();
        let r = change(&mut w, next, true);
        println!("montar {full:?}, mudar um {:?}", t.elapsed());
        assert_eq!((r.moved, r.updated.len() + r.rebuilt.len() + r.added.len() + r.removed.len()), (vec!["o5000".to_string()], 0));
    }

    /// Uma segunda camera nao desliga a primeira, nem montando do zero nem mudando ao vivo.
    #[test]
    fn so_a_primeira_camera_vale() {
        let s = scene(serde_json::json!([{"id": "a", "components": {"camera": {}}}, {"id": "b", "components": {"camera": {}}}]));
        let on: Vec<bool> = live_objects(&s).iter().map(|o| o.components.camera.is_some()).collect();
        assert_eq!(on, [true, false]);
    }
}
