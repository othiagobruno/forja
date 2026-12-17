//! Sumir e aparecer aos poucos (`fade_to`): a transparencia do objeto, dos filhos e da interface
//! dele, no mesmo molde de `move_to`/`scale_to` (mesmas curvas). Vale para objetos com `mesh`,
//! textos e paineis da tela; modelos 3D (.glb) ficam como estao.
use crate::*;
use bevy::color::Alpha as _;

struct Track { from: f32, to: f32, at: f32, secs: f32, ease: tween::Ease }
/// Fade em andamento; pedir outro troca o anterior.
#[derive(Component)]
pub struct Fade(Track);
/// Transparencia aplicada agora (1 = inteiro, 0 = invisivel). Sem o componente, vale 1.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct Opacity(pub f32);
/// Transparencia original de um fundo da interface, para o fade multiplicar e nao acumular.
#[derive(Component, Clone, Copy)]
struct BaseAlpha(f32);

/// Degraus de transparencia: no maximo 51 materiais por cor no cache, e nada muda a cada quadro a toa.
const STEPS: f32 = 50.0;

pub fn plugin(app: &mut App) { app.add_systems(FixedUpdate, run.after(script::run).run_if(running)); }

pub fn start(world: &mut World, e: Entity, to: f32, secs: f32, ease: tween::Ease) {
    let from = world.get::<Opacity>(e).map_or(1.0, |a| a.0);
    world.entity_mut(e).insert(Fade(Track { from, to: to.clamp(0.0, 1.0), at: 0.0, secs: secs.max(0.0), ease }));
}
/// Para onde esta.
pub fn stop(world: &mut World, e: Entity) { world.entity_mut(e).remove::<Fade>(); }

fn run(world: &mut World) {
    let dt = world.resource::<Time<Fixed>>().timestep().as_secs_f32();
    let mut q = world.query::<(Entity, &mut Fade)>();
    let mut out = vec![];
    for (e, mut f) in q.iter_mut(world) {
        let t = &mut f.0;
        t.at += dt;
        let k = if t.secs <= 0.0 { 1.0 } else { (t.ease)((t.at / t.secs).clamp(0.0, 1.0)) };
        out.push((e, t.from + (t.to - t.from) * k, t.at >= t.secs));
    }
    for (e, a, done) in out {
        set(world, e, a);
        if done { world.entity_mut(e).remove::<Fade>(); }
    }
}

/// Aplica a transparencia `a` no objeto, nos filhos e na interface dele.
pub fn set(world: &mut World, e: Entity, a: f32) {
    let a = (a.clamp(0.0, 1.0) * STEPS).round() / STEPS;
    if world.get::<Opacity>(e).is_some_and(|x| x.0 == a) { return; }
    let mut todo = vec![e];
    while let Some(x) = todo.pop() {
        if let Some(c) = world.get::<Children>(x) { todo.extend(c.iter()); }
        world.entity_mut(x).insert(Opacity(a));
        let mesh = world.get::<Obj>(x).and_then(|o| o.def.components.mesh.clone());
        if let Some(mut m) = mesh {
            let [r, g, b, a0] = core::parse_color(&m.color).unwrap_or([1.0; 4]);
            m.color = hex([r, g, b, a0 * a]);
            let h = spawn::mesh_material(world, &m);
            world.entity_mut(x).insert(MeshMaterial3d(h));
        }
        if let Some(mut t) = world.get_mut::<TextColor>(x) { t.0.set_alpha(a); }
        if let Some(bg) = world.get::<BackgroundColor>(x).map(|b| b.0.alpha()) {
            let base = match world.get::<BaseAlpha>(x) { Some(b) => b.0, None => { world.entity_mut(x).insert(BaseAlpha(bg)); bg } };
            if let Some(mut b) = world.get_mut::<BackgroundColor>(x) { b.0.set_alpha(base * a); }
        }
        if let Some(o) = world.get::<fx::Owns>(x) { todo.extend(o.iter()); }
    }
}

fn hex(c: [f32; 4]) -> String {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}{:02x}", b(c[0]), b(c[1]), b(c[2]), b(c[3]))
}

#[cfg(test)]
mod tests {
    use forja_core::{RunPlan, ops};
    use serde_json::json;

    /// fade_to some aos poucos, com curva; alpha() le o valor e stop para no meio.
    #[test]
    fn fade_to_goes_away_slowly() {
        let root = std::env::temp_dir().join(format!("forja-fade-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Teste", "com.teste.fade").unwrap();
        let mut s = ops::load_scene(&root, "main").unwrap();
        ops::upsert(&mut s, &[
            json!({"id": "caixa", "components": {"mesh": {"shape": "box", "color": "#ff8800"}, "script": {"path": "scripts/caixa.rhai"}}}),
            json!({"id": "placa", "position": [0, 0, 2], "components": {"mesh": {"shape": "box"}}}),
        ]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        ops::write(&root.join("scripts/caixa.rhai"), "fn on_start() { fade_to(\"caixa\", 0.0, 0.5); fade_to(\"placa\", 0.0, 1.0, \"linear\"); }\n\
            fn on_update(dt) { if this.parou == () && alpha(\"placa\") < 0.6 { stop(\"placa\"); this.parou = true; } }\n").unwrap();
        let plan: RunPlan = serde_json::from_value(json!({"frames": 90, "expect": ["alpha(\"caixa\") == 0.0", "alpha(\"placa\") > 0.45 && alpha(\"placa\") < 0.6"]})).unwrap();
        let out = root.join("saida");
        crate::auto::run(&root, plan, &out);
        let rep: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(rep["errors"], json!([]), "{:#}", rep["errors"]);
        assert!(rep["expect"].as_array().unwrap().iter().all(|c| c["pass"] == true), "{:#}", rep["expect"]);
    }

    #[test]
    fn hex_keeps_the_color_and_sets_alpha() {
        assert_eq!(super::hex([1.0, 0.5, 0.0, 0.5]), "#ff800080");
        assert_eq!(forja_core::parse_color(&super::hex([0.2, 0.4, 0.6, 0.0])).unwrap()[3], 0.0);
    }
}
