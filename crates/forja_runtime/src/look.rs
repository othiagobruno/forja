//! O que esta na tela, para a IA "ver" o jogo pelo `forja run`: objetos com ponto e caixa na tela,
//! interface (texto, botao, joystick, barra) com caixa e texto, e a camera.
//! Tela de 0 a 1 a partir do canto de cima a esquerda: o mesmo sistema do toque (`Touch`) no roteiro,
//! entao o centro de uma caixa ja serve para tocar nela. So roda nos quadros pedidos.
use crate::*;
use bevy::{camera::primitives::Aabb, ui::{ComputedNode, UiGlobalTransform}};
use serde_json::{Value, json};

/// Objetos na lista, no maximo: cena grande nao vira um relatorio gigante.
const MAX_OBJECTS: usize = 300;

fn r(v: f32) -> f64 { (v as f64 * 1000.0).round() / 1000.0 }
fn v3(v: Vec3) -> Value { json!([r(v.x), r(v.y), r(v.z)]) }
fn rect_json(b: [f32; 4]) -> Value { json!(b.map(r)) }

/// Camera do jogo: a de maior ordem entre os objetos da cena com camera.
fn camera(world: &mut World) -> Option<(String, Camera, GlobalTransform)> {
    world.query::<(&Obj, &Camera, &GlobalTransform)>().iter(world).filter(|(o, _, _)| o.def.components.camera.is_some())
        .max_by_key(|(_, c, _)| (c.is_active, c.order)).map(|(o, c, g)| (o.def.id.clone(), c.clone(), *g))
}

/// Caixa na tela (0 a 1) de tudo que tem malha no objeto e nos filhos dele.
fn object_rect(world: &World, e: Entity, cam: &Camera, cg: &GlobalTransform, size: Vec2) -> Option<[f32; 4]> {
    let mut lo = Vec2::splat(f32::MAX);
    let mut hi = Vec2::splat(f32::MIN);
    let mut todo = vec![e];
    while let Some(x) = todo.pop() {
        if let Some(ch) = world.get::<Children>(x) { todo.extend(ch.iter()); }
        let (Some(b), Some(g)) = (world.get::<Aabb>(x), world.get::<GlobalTransform>(x)) else { continue };
        for i in 0..8 {
            let s = Vec3::new(if i & 1 == 0 { -1.0 } else { 1.0 }, if i & 2 == 0 { -1.0 } else { 1.0 }, if i & 4 == 0 { -1.0 } else { 1.0 });
            let corner = g.transform_point(Vec3::from(b.center) + Vec3::from(b.half_extents) * s);
            if let Ok(p) = cam.world_to_viewport(cg, corner) { lo = lo.min(p / size); hi = hi.max(p / size); }
        }
    }
    (lo.x <= hi.x).then_some([lo.x, lo.y, hi.x, hi.y])
}

fn on_screen(b: [f32; 4]) -> bool { b[2] > 0.0 && b[0] < 1.0 && b[3] > 0.0 && b[1] < 1.0 }
/// Centro da parte que aparece: tocar nele sempre acerta o objeto.
fn center(b: [f32; 4]) -> Value { json!([r((b[0].max(0.0) + b[2].min(1.0)) / 2.0), r((b[1].max(0.0) + b[3].min(1.0)) / 2.0)]) }
/// Passa da borda da tela (meio ponto de folga).
fn past_edge(b: [f32; 4]) -> bool { b[0] < -0.005 || b[1] < -0.005 || b[2] > 1.005 || b[3] > 1.005 }

/// Caixa de um no de interface, de 0 a 1.
fn node_rect(world: &World, e: Entity, phys: Vec2) -> Option<[f32; 4]> {
    let (n, t) = (world.get::<ComputedNode>(e)?, world.get::<UiGlobalTransform>(e)?);
    // Girado: a caixa que cobre os 4 cantos.
    let h = n.size / 2.0;
    let (mut a, mut b) = (Vec2::MAX, Vec2::MIN);
    for p in [Vec2::new(-h.x, -h.y), Vec2::new(h.x, -h.y), Vec2::new(-h.x, h.y), h] { let q = t.transform_point2(p); a = a.min(q); b = b.max(q); }
    let (a, b) = (a / phys, b / phys);
    Some([a.x, a.y, b.x, b.y])
}

/// Texto do primeiro filho com texto.
fn child_text(world: &World, e: Entity) -> Option<(Entity, String)> {
    world.get::<Children>(e)?.iter().find_map(|c| world.get::<bevy::prelude::Text>(c).map(|t| (c, t.0.clone())))
}

/// Estado da tela agora. Objetos fora da tela ou sem malha so entram na contagem `objects_off_screen`.
pub fn inspect(world: &mut World) -> Value {
    let Some((cam_id, cam, cg)) = camera(world) else { return json!({"error": "the scene has no camera"}) };
    let size = cam.logical_viewport_size().filter(|s| s.min_element() > 0.0).unwrap_or(Vec2::ONE);
    let phys = cam.physical_target_size().map(|s| s.as_vec2()).filter(|s| s.min_element() > 0.0).unwrap_or(size);
    let list: Vec<(Entity, String, GlobalTransform, bool, Option<Vec3>, bool)> = world.query::<(Entity, &Obj, &GlobalTransform, Option<&InheritedVisibility>, Option<&LinearVelocity>)>()
        .iter(world).map(|(e, o, g, v, vel)| (e, o.def.id.clone(), *g, v.is_none_or(|v| v.get()), vel.map(|v| v.0), o.def.components.camera.is_some())).collect();
    let mut objects = vec![];
    let mut off = 0;
    for (e, id, g, visible, vel, is_cam) in list {
        if is_cam { continue; }
        let Some(b) = object_rect(world, e, &cam, &cg, size).filter(|b| on_screen(*b)) else { off += 1; continue };
        let (scale, rot, pos) = g.to_scale_rotation_translation();
        let (y, x, z) = rot.to_euler(EulerRot::YXZ);
        let mut j = json!({"id": id, "position": v3(pos), "rect": rect_json(b), "center": center(b), "visible": visible});
        if let Ok(p) = cam.world_to_viewport(&cg, pos) { j["screen"] = json!([r(p.x / size.x), r(p.y / size.y)]); }
        let rot = Vec3::new(x, y, z) * 180.0 / std::f32::consts::PI;
        if rot.length() > 0.01 { j["rotation"] = v3(rot); }
        if (scale - Vec3::ONE).length() > 0.001 { j["scale"] = v3(scale); }
        if let Some(v) = vel.filter(|v| v.length() > 0.01) { j["velocity"] = v3(v); }
        objects.push(j);
    }
    objects.sort_by_key(|o| o["id"].as_str().unwrap_or("").to_string());
    let cut = objects.len().saturating_sub(MAX_OBJECTS);
    objects.truncate(MAX_OBJECTS);

    let nodes: Vec<(Entity, Entity, bool)> = world.query::<(Entity, &fx::OwnedBy, Option<&InheritedVisibility>)>().iter(world).map(|(e, o, v)| (e, o.0, v.is_none_or(|v| v.get()))).collect();
    let mut ui = vec![];
    for (e, owner, visible) in nodes {
        let Some(od) = world.get::<Obj>(owner).map(|o| o.def.clone()) else { continue };
        let c = &od.components;
        let text = child_text(world, e);
        let (kind, rect) = if world.get::<fx::TextBox>(e).is_some() {
            ("text", text.as_ref().and_then(|(t, _)| node_rect(world, *t, phys)))
        } else if world.get::<fx::ButtonFace>(e).is_some() {
            ("button", node_rect(world, e, phys))
        } else if c.joystick.is_some() && world.get::<Children>(e).is_some_and(|ch| ch.iter().any(|x| world.get::<fx::Knob>(x).is_some())) {
            ("joystick", node_rect(world, e, phys))
        } else {
            ("bar", node_rect(world, e, phys))
        };
        let Some(b) = rect else { continue };
        let mut j = json!({"id": od.id, "kind": kind, "rect": rect_json(b), "center": center(b), "visible": visible && on_screen(b)});
        // Item girado: o rect e a caixa de fora; o giro vai junto, em graus (positivo = anti-horario).
        if let Some(t) = world.get::<crate::screen::Turn>(e) && t.0 != 0.0 { j["rotation"] = json!(r(t.0)); }
        if past_edge(b) { j["cut"] = json!(true); }
        if let Some((_, t)) = text { j["text"] = json!(t); }
        if kind == "bar" && let Some(f) = world.get::<Children>(e).and_then(|ch| ch.iter().find_map(|x| world.get::<fx::BarFill>(x).map(|f| f.0))) { j["value"] = json!(r(f)); }
        ui.push(j);
    }
    ui.sort_by(|a, b| (a["id"].as_str(), a["kind"].as_str()).cmp(&(b["id"].as_str(), b["kind"].as_str())));

    let (_, rot, pos) = cg.to_scale_rotation_translation();
    let (y, x, z) = rot.to_euler(EulerRot::YXZ);
    let mut out = json!({"camera": {"id": cam_id, "position": v3(pos), "rotation": v3(Vec3::new(x, y, z) * 180.0 / std::f32::consts::PI)},
        "screen": [r(size.x), r(size.y)], "objects": objects, "ui": ui, "objects_off_screen": off});
    if cut > 0 { out["objects_not_listed"] = json!(cut); }
    out
}

/// Caixa (0 a 1) de um objeto ou da interface dele, numa foto de `inspect`, com folga em volta.
pub fn closeup_rect(look: &Value, id: &str) -> Option<[f32; 4]> {
    let boxes: Vec<[f32; 4]> = ["objects", "ui"].iter().flat_map(|k| look[*k].as_array().into_iter().flatten())
        .filter(|o| o["id"] == id).filter_map(|o| serde_json::from_value(o["rect"].clone()).ok()).collect();
    let b = boxes.into_iter().reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])?;
    let pad = ((b[2] - b[0]).max(b[3] - b[1]) * 0.15).max(0.02);
    let b = [(b[0] - pad).max(0.0), (b[1] - pad).max(0.0), (b[2] + pad).min(1.0), (b[3] + pad).min(1.0)];
    (b[2] > b[0] && b[3] > b[1]).then_some(b.map(|v| (v * 1000.0).round() / 1000.0))
}
