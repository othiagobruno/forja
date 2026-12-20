//! Material por parte do modelo (componente `materials`). Cada parte do .glb (pelo nome do no
//! ou do material) ou a malha simples ("*") ganha os campos pedidos por cima do material que ja tinha.
//! So trabalha quando o componente muda ou o modelo termina de carregar: parado, nao gasta nada (docs/LIGHTWEIGHT.md).
//! Partes com o mesmo material de origem e os mesmos campos dividem o material, e o motor desenha juntas.
use crate::*;
use bevy::{app::SceneSpawnerSystems, world_serialization::WorldInstanceReady};
use forja_core::MaterialSpec;

/// Materiais atuais do objeto. Mudar este componente troca os materiais no proximo quadro.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct PartMaterials(pub core::Materials);
/// Material que veio do modelo: a base de toda troca.
#[derive(Component, Clone)]
struct Original(Handle<StandardMaterial>);

/// Materiais trocados, pela base e pelos campos. Mesmo teto do cache de spawn.
#[derive(Resource, Default)]
struct Made(HashMap<String, Handle<StandardMaterial>>);
const CACHE_MAX: usize = 512;
/// An object that does not look like its file: materials of its own, or a shader of the project.
type OwnLook = Or<(With<PartMaterials>, With<crate::wgsl::Active>)>;
/// Objects with a look of their own whose pieces were just made: the model arrived, or its file changed.
#[derive(Resource, Default)]
struct Fresh(Vec<Entity>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Made>().init_resource::<Fresh>()
        .add_observer(|ev: On<WorldInstanceReady>, own: Query<(), OwnLook>, mut new: ResMut<Fresh>| {
            if own.contains(ev.entity) { new.0.push(ev.entity); }
        })
        .add_systems(Update, refresh)
        // In the same frame, before it is drawn: the pieces never show the look of the file.
        .add_systems(SpawnScene, dress.run_if(|new: Res<Fresh>| !new.0.is_empty()).after(SceneSpawnerSystems::WorldInstanceSpawn));
}
fn dress(world: &mut World) {
    for e in std::mem::take(&mut world.resource_mut::<Fresh>().0) { apply(world, e); crate::wgsl::apply(world, e); }
}

pub fn attach(world: &mut World, e: Entity, m: &core::Materials) { world.entity_mut(e).insert(PartMaterials(m.clone())); }
/// Tira o componente: o modelo volta aos materiais dele.
pub fn detach(world: &mut World, e: Entity) {
    if world.entity_mut(e).take::<PartMaterials>().is_none() { return; }
    for x in parts(world, e) {
        if let Some(o) = world.entity_mut(x).take::<Original>() { world.entity_mut(x).insert(MeshMaterial3d(o.0)); }
    }
}

/// Aplica de novo (o shader do projeto saiu e as partes voltaram ao material de origem).
pub fn touch(world: &mut World, e: Entity) { if let Some(mut p) = world.get_mut::<PartMaterials>(e) { p.set_changed(); } }

/// `set_material(id, parte, mapa)`: junta os campos na parte; `None` tira a parte (volta ao original).
pub fn change(world: &mut World, e: Entity, part: &str, patch: Option<&serde_json::Value>) -> Result<(), String> {
    let cur = world.get::<PartMaterials>(e).map(|p| p.0.clone()).unwrap_or_default();
    let next = merge(&cur, part, patch)?;
    if next != cur { world.entity_mut(e).insert(PartMaterials(next)); }
    Ok(())
}
pub fn merge(cur: &core::Materials, part: &str, patch: Option<&serde_json::Value>) -> Result<core::Materials, String> {
    let mut next = cur.clone();
    let part = if part.is_empty() { "*" } else { part };
    let Some(patch) = patch else { next.0.remove(part); return Ok(next) };
    let mut v = serde_json::to_value(next.0.get(part).cloned().unwrap_or_default()).map_err(|e| e.to_string())?;
    let (serde_json::Value::Object(base), Some(p)) = (&mut v, patch.as_object()) else { return Err("the material needs a map, like #{color: \"#ff0000\"}".into()) };
    for (k, x) in p { if x.is_null() { base.remove(k); } else { base.insert(k.clone(), x.clone()); } }
    let m: MaterialSpec = serde_json::from_value(v).map_err(|e| format!("invalid material: {e}"))?;
    if let Some(c) = m.colors().find(|c| core::parse_color(c).is_none()) { return Err(format!("invalid color '{c}'; use #rrggbb")); }
    next.0.insert(part.to_string(), m);
    Ok(next)
}

fn refresh(world: &mut World) {
    let todo: Vec<Entity> = world.query_filtered::<Entity, Changed<PartMaterials>>().iter(world).collect();
    for e in todo { apply(world, e); }
}

/// Entidades com malha que sao do modelo deste objeto (sem entrar em outros objetos da cena, como rodas).
fn parts(world: &World, e: Entity) -> Vec<Entity> {
    let mut out = vec![];
    let mut todo: Vec<Entity> = world.get::<Children>(e).map(|c| c.iter().collect()).unwrap_or_default();
    while let Some(x) = todo.pop() {
        if world.get::<Obj>(x).is_some() || world.get::<crate::scatter::Copies>(x).is_some() { continue; }
        if let Some(c) = world.get::<Children>(x) { todo.extend(c.iter()); }
        if world.get::<MeshMaterial3d<StandardMaterial>>(x).is_some() { out.push(x); }
    }
    out
}

fn apply(world: &mut World, e: Entity) {
    let Some(ms) = world.get::<PartMaterials>(e).map(|p| p.0.clone()) else { return };
    // Com shader do projeto, ele desenha o objeto inteiro; os materiais voltam quando ele sair.
    if world.get::<crate::wgsl::Active>(e).is_some() { return; }
    // Malha simples: vale o "*".
    if let Some(m) = world.get::<Obj>(e).and_then(|o| o.def.components.mesh.clone()) {
        let own = ms.for_part(&["*"]);
        spawn::repeat(world, e, &m, own.as_ref());
        let base = spawn::mesh_material(world, &m);
        let h = own.map_or(base.clone(), |spec| made(world, &base, &spec));
        world.entity_mut(e).insert(MeshMaterial3d(h));
    }
    for x in parts(world, e) {
        let Some(cur) = world.get::<MeshMaterial3d<StandardMaterial>>(x).map(|m| m.0.clone()) else { continue };
        let base = match world.get::<Original>(x) { Some(o) => o.0.clone(), None => { world.entity_mut(x).insert(Original(cur.clone())); cur } };
        let mat = world.get::<bevy::gltf::GltfMaterialName>(x).map(|n| n.0.clone()).unwrap_or_default();
        let node = world.get::<ChildOf>(x).and_then(|c| world.get::<Name>(c.parent())).map(|n| n.as_str().to_string()).unwrap_or_default();
        let own = world.get::<Name>(x).map(|n| n.as_str().to_string()).unwrap_or_default();
        let h = ms.for_part(&[&mat, &node, &own]).map_or(base.clone(), |spec| made(world, &base, &spec));
        world.entity_mut(x).insert(MeshMaterial3d(h));
    }
}

/// Material de origem com os campos da `spec` por cima. Iguais saem do cache.
fn made(world: &mut World, base: &Handle<StandardMaterial>, spec: &MaterialSpec) -> Handle<StandardMaterial> {
    let key = format!("{:?}|{spec:?}", base.id());
    if let Some(h) = world.resource::<Made>().0.get(&key) { return h.clone(); }
    let Some(mut m) = world.resource::<Assets<StandardMaterial>>().get(base).cloned() else { return base.clone() };
    if let Some(c) = &spec.color { m.base_color = spawn::color(c); }
    if let Some(v) = spec.metallic { m.metallic = v.clamp(0.0, 1.0); }
    if let Some(v) = spec.roughness { m.perceptual_roughness = v.clamp(0.04, 1.0); }
    if let Some(v) = spec.clearcoat { m.clearcoat = v.clamp(0.0, 1.0); }
    if let Some(v) = spec.clearcoat_roughness { m.clearcoat_perceptual_roughness = v.clamp(0.0, 1.0); }
    if let Some(a) = spec.opacity { m.base_color = m.base_color.with_alpha(a.clamp(0.0, 1.0)); }
    // A model's leaves (MASK in the .glb) keep their holes when only the color changes.
    if (spec.color.is_some() || spec.opacity.is_some()) && !(cut_out(&m) && m.base_color.alpha() >= 1.0) {
        m.alpha_mode = if m.base_color.alpha() < 1.0 { AlphaMode::Blend } else { AlphaMode::Opaque };
    }
    if spec.emissive.is_some() || spec.emissive_color.is_some() {
        let c = spec.emissive_color.as_deref().map_or(m.base_color, spawn::color).to_linear();
        m.emissive = c * spec.emissive.unwrap_or(1.0).max(0.0);
    }
    if let Some(t) = &spec.texture {
        if !t.is_empty() { thrift::need(world, t, &[thrift::Need::Mips]); }
        m.base_color_texture = (!t.is_empty()).then(|| world.resource::<AssetServer>().load::<Image>(t.clone()));
    }
    if let Some(u) = spec.unlit { m.unlit = u; }
    // Additive: Bevy adds color x alpha to what is behind (dst + src.rgb * src.a), with no sorting by alpha.
    match spec.blend {
        Some(core::material::Blend::Additive) => m.alpha_mode = AlphaMode::Add,
        // Through the holes the inside shows: both sides are drawn. The rest is solid, whatever the opacity.
        Some(core::material::Blend::Cutout) => {
            m.base_color.set_alpha(1.0);
            (m.alpha_mode, m.double_sided, m.cull_mode) = (AlphaMode::Mask(core::material::CUT), true, None);
            let file = m.base_color_texture.as_ref().and_then(|t| Some(world.get_resource::<AssetServer>()?.get_path(t.id())?.into_owned()));
            if let Some(f) = file.filter(|f| f.label().is_none()) { thrift::need(world, &f.path().to_string_lossy().replace('\\', "/"), &[thrift::Need::Mips, thrift::Need::Cut]); }
        }
        Some(core::material::Blend::Normal) if m.alpha_mode == AlphaMode::Add || cut_out(&m) => m.alpha_mode = if m.base_color.alpha() < 1.0 { AlphaMode::Blend } else { AlphaMode::Opaque },
        _ => {}
    }
    let h = world.resource_mut::<Assets<StandardMaterial>>().add(m);
    let cache = &mut world.resource_mut::<Made>().0;
    if cache.len() >= CACHE_MAX { cache.retain(|_, h| !thrift::idle(h)); if cache.len() >= CACHE_MAX { cache.clear(); } }
    cache.insert(key, h.clone());
    h
}

/// Holes by the image (`blend: "cutout"`, MASK in a .glb). `Mask(0.0)` cuts nothing: it only mixes light versions (lod.rs).
pub fn cut_out(m: &StandardMaterial) -> bool { matches!(m.alpha_mode, AlphaMode::Mask(cut) if cut > 0.0) }

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn junta_campos_e_tira_parte() {
        let m = merge(&core::Materials::default(), "tinta", Some(&json!({"color": "#00ff00", "clearcoat": 1.0}))).unwrap();
        let m = merge(&m, "tinta", Some(&json!({"roughness": 0.3, "clearcoat": null}))).unwrap();
        let t = &m.0["tinta"];
        assert_eq!((t.color.as_deref(), t.roughness, t.clearcoat), (Some("#00ff00"), Some(0.3), None));
        let m = merge(&m, "", Some(&json!({"opacity": 0.5}))).unwrap();
        assert!(m.0.contains_key("*"), "parte vazia vale como \"*\"");
        let m = merge(&m, "tinta", None).unwrap();
        assert!(!m.0.contains_key("tinta"));
        assert!(merge(&m, "x", Some(&json!({"cor": "#fff"}))).is_err(), "campo que nao existe");
        assert!(merge(&m, "x", Some(&json!({"color": "vermelho"}))).is_err(), "cor invalida");
    }

    /// blend additive: Bevy's Add (color x alpha added to what is behind); normal goes back to blend or opaque.
    #[test]
    fn aditivo_soma_e_normal_volta() {
        use forja_core::material::Blend;
        let mut w = World::new();
        w.init_resource::<Assets<StandardMaterial>>();
        w.init_resource::<Made>();
        let base = w.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial::default());
        let mode = |w: &World, h: &Handle<StandardMaterial>| w.resource::<Assets<StandardMaterial>>().get(h).unwrap().alpha_mode;
        let add = made(&mut w, &base, &MaterialSpec { blend: Some(Blend::Additive), opacity: Some(0.5), ..default() });
        assert_eq!(mode(&w, &add), AlphaMode::Add);
        let back = made(&mut w, &add, &MaterialSpec { blend: Some(Blend::Normal), ..default() });
        assert_eq!(mode(&w, &back), AlphaMode::Blend, "opacity 0.5 stays transparent");
        let solid = made(&mut w, &base, &MaterialSpec { blend: Some(Blend::Normal), ..default() });
        assert_eq!(mode(&w, &solid), AlphaMode::Opaque);
        let leaf = made(&mut w, &base, &MaterialSpec { blend: Some(Blend::Cutout), ..default() });
        let m = w.resource::<Assets<StandardMaterial>>().get(&leaf).unwrap();
        assert!(cut_out(m) && m.double_sided && m.cull_mode.is_none(), "holes show the inside: both sides");
        let whole = made(&mut w, &leaf, &MaterialSpec { blend: Some(Blend::Normal), ..default() });
        assert_eq!(mode(&w, &whole), AlphaMode::Opaque);
        let autumn = made(&mut w, &leaf, &MaterialSpec { color: Some("#c06020".into()), ..default() });
        assert_eq!(mode(&w, &autumn), mode(&w, &leaf), "another color keeps the holes");
        let faint = made(&mut w, &leaf, &MaterialSpec { opacity: Some(0.4), ..default() });
        assert_eq!(mode(&w, &faint), AlphaMode::Blend);
    }

    /// A painted model never shows the colors of its file, not even in the frame in which its pieces appear.
    #[test]
    fn pieces_are_born_painted() {
        use forja_core::ops;
        use std::sync::{Arc, Mutex};
        #[derive(Resource, Default)]
        struct Born(bool);
        let root = std::env::temp_dir().join(format!("forja-born-painted-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Painted", "com.test.painted").unwrap();
        std::fs::create_dir_all(root.join("models")).unwrap();
        std::fs::copy(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/robot.glb"), root.join("models/robot.glb")).unwrap();
        let mut s = ops::load_scene(&root, "main").unwrap();
        ops::upsert(&mut s, &[json!({"id": "robot", "components": {"model": {"path": "models/robot.glb"}, "materials": {"*": {"color": "#1040ff"}}}})]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        // Pieces and painted pieces in each frame in which a model is made.
        let seen: Arc<Mutex<Vec<(usize, usize)>>> = Default::default();
        let log = seen.clone();
        crate::auto::run_with(&root, serde_json::from_value(json!({"frames": 10})).unwrap(), &root.join("out"), move |app| {
            app.init_resource::<Born>().add_observer(|_: On<WorldInstanceReady>, mut b: ResMut<Born>| b.0 = true);
            app.add_systems(PostUpdate, move |world: &mut World| {
                if !std::mem::take(&mut world.resource_mut::<Born>().0) { return; }
                let Some(e) = world.query_filtered::<Entity, With<PartMaterials>>().iter(world).next() else { return };
                let (all, mats) = (parts(world, e), world.resource::<Assets<StandardMaterial>>());
                let blue = |x: &&Entity| world.get::<MeshMaterial3d<StandardMaterial>>(**x).and_then(|m| mats.get(&m.0)).is_some_and(|m| m.base_color == spawn::color("#1040ff"));
                log.lock().unwrap().push((all.len(), all.iter().filter(blue).count()));
            });
        });
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(*seen.lock().unwrap(), [(6, 6)], "pieces, and how many were painted");
    }

    /// Numa malha simples, set_material troca o material no lugar (mesma entidade) e reset_material volta.
    #[test]
    fn script_troca_material_sem_recarregar() {
        use forja_core::{RunPlan, ops};
        let root = std::env::temp_dir().join(format!("forja-material-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Teste", "com.teste.material").unwrap();
        let mut s = ops::load_scene(&root, "main").unwrap();
        ops::upsert(&mut s, &[json!({"id": "caixa", "components": {"mesh": {"shape": "box", "color": "#ff8800"}, "materials": {"*": {"clearcoat": 1.0}}, "script": {"path": "scripts/caixa.rhai"}}})]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        ops::write(&root.join("scripts/caixa.rhai"), "fn on_update(dt) { if this.n == () { this.n = 0; } this.n += 1;\n\
            if this.n == 5 { set_material(\"caixa\", \"*\", #{color: \"#1040ff\", metallic: 0.9, opacity: 0.5}); }\n\
            if this.n == 10 { reset_material(\"caixa\", \"*\"); } }\n").unwrap();
        let plan: RunPlan = serde_json::from_value(json!({"frames": 20})).unwrap();
        let out = root.join("out");
        crate::auto::run(&root, plan, &out);
        let rep: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(rep["errors"], json!([]), "{:#}", rep["errors"]);
    }
}
