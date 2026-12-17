//! Minimapa (`minimap`, docs/TCR.md item 11): uma camera de cima desenha numa imagem pequena, mostrada num canto
//! da tela, com o alvo no centro e pontos coloridos para os objetos marcados.
//!
//! Para ficar leve, a camera do mapa so fica ligada nos quadros em que redesenha (`fps` vezes por segundo, 10 por
//! padrao), sem MSAA, numa imagem de `resolution` pixels. Os pontos so se mexem nesses quadros, junto com a imagem.
//! No editor parado nada disto existe.
use crate::*;
use bevy::camera::{RenderTarget, ScalingMode, ClearColorConfig};
use bevy::render::render_resource::TextureFormat;
use std::time::{Duration, Instant};

/// Camera do minimapa: as outras partes do motor que procuram "a camera do jogo" pulam esta.
#[derive(Component)]
pub struct MiniCam;
/// Filtro das cameras do jogo (sem a do minimapa), para quem precisa da camera que o jogador ve.
pub type GameCam = (With<Camera3d>, Without<MiniCam>);

/// Minimapa ligado no objeto: camera, moldura, pontos e o relogio do proximo redesenho.
#[derive(Component)]
pub struct Mini { def: core::Minimap, cam: Entity, frame: Entity, center: Entity, marks: Vec<Entity>, wait: f32, screen: Vec2 }

/// Tempo gasto pelo minimapa (CPU), para o relatorio do `forja run`.
#[derive(Resource, Default)]
pub struct Cost { pub total: Duration, pub frames: u32, pub draws: u32 }

pub fn plugin(app: &mut App) {
    app.init_resource::<Cost>()
        // Antes de propagar: a pose nova da camera ja vale neste quadro, e as sombras do sol sao calculadas para ela
        // so quando esta ligada (ligar depois disso derruba o desenho).
        .add_systems(PostUpdate, (attach, run.run_if(any_with_component::<Mini>)).chain().before(TransformSystems::Propagate));
}

/// Liga o minimapa nos objetos que tem o componente (e troca quando a cena muda o componente).
fn attach(world: &mut World, mut seen: Local<bool>) {
    if world.contains_resource::<EditMode>() {
        // Parado no editor: sem mapa. No proximo Jogar procura de novo.
        *seen = false;
        let old: Vec<Entity> = world.query_filtered::<Entity, With<Mini>>().iter(world).collect();
        for e in old { remove(world, e); }
        return;
    }
    let list: Vec<(Entity, core::Minimap)> = if *seen {
        world.query_filtered::<(Entity, &Obj), Changed<Obj>>().iter(world).filter_map(|(e, o)| o.def.components.minimap.clone().map(|m| (e, m))).collect()
    } else {
        *seen = true;
        world.query::<(Entity, &Obj)>().iter(world).filter_map(|(e, o)| o.def.components.minimap.clone().map(|m| (e, m))).collect()
    };
    for (e, def) in list {
        if world.get::<Mini>(e).is_some_and(|m| m.def == def) { continue; }
        remove(world, e);
        spawn(world, e, def);
    }
}

fn remove(world: &mut World, e: Entity) {
    let Some(m) = world.entity_mut(e).take::<Mini>() else { return };
    for x in [m.cam, m.frame] { if let Ok(x) = world.get_entity_mut(x) { x.despawn(); } }
}

fn spawn(world: &mut World, owner: Entity, def: core::Minimap) {
    let px = def.resolution.clamp(32, 2048);
    let image = world.resource_mut::<Assets<Image>>().add(Image::new_target_texture(px, px, TextureFormat::Rgba8UnormSrgb, None));
    let own = fx::OwnedBy(owner);
    let proj = Projection::Orthographic(OrthographicProjection { scaling_mode: ScalingMode::Fixed { width: def.area, height: def.area }, near: 0.1, far: 600.0, ..OrthographicProjection::default_3d() });
    let cam = world.spawn((Camera3d::default(), Camera { order: -10, is_active: false, clear_color: ClearColorConfig::Custom(Color::srgb(0.08, 0.09, 0.11)), ..default() },
        RenderTarget::from(image.clone()), proj, Msaa::Off, Transform::default(), MiniCam, own.clone(), Name::new("minimapa"))).id();
    let radius = if def.round { BorderRadius::MAX } else { BorderRadius::all(Val::Px(10.0)) };
    let dot = |size: f32, color: Color| (Node { position_type: PositionType::Absolute, width: Val::Px(size), height: Val::Px(size), left: Val::Percent(50.0), top: Val::Percent(50.0),
        margin: UiRect { left: Val::Px(-size / 2.0), top: Val::Px(-size / 2.0), ..default() }, border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::MAX, ..default() },
        BackgroundColor(color), BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.7)));
    // Alvo: ponto com um bico para a frente (no mapa que nao gira, o bico mostra para onde ele vai).
    let nose = world.spawn((Node { position_type: PositionType::Absolute, width: Val::Px(4.0), height: Val::Px(6.0), left: Val::Px(3.0), top: Val::Px(-7.0), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() },
        BackgroundColor(spawn::color(&def.color)))).id();
    let center = world.spawn(dot(14.0, spawn::color(&def.color))).add_child(nose).id();
    let marks: Vec<Entity> = def.marks.iter().map(|k| world.spawn(dot(10.0, spawn::color(&k.color))).id()).collect();
    let frame = world.spawn((Node { position_type: PositionType::Absolute, border: UiRect::all(Val::Px(3.0)), border_radius: radius, overflow: Overflow::clip(), ..default() },
        ImageNode::new(image), BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.75)), GlobalZIndex(1000), own, Name::new("minimapa"))).id();
    world.entity_mut(frame).add_children(&marks).add_child(center);
    // O primeiro quadro ja desenha.
    world.entity_mut(owner).insert(Mini { def, cam, frame, center, marks, wait: 0.0, screen: Vec2::ZERO });
}

type Parts<'a> = (&'a mut Node, Option<&'a mut UiTransform>);

#[allow(clippy::too_many_arguments)] // sistema do Bevy: cada parametro e um recurso
fn run(mut minis: Query<(Entity, &mut Mini)>, mut cams: Query<(&mut Camera, &mut Transform), With<MiniCam>>, main: Query<&Camera, (With<Obj>, Without<MiniCam>)>,
    poses: Query<&GlobalTransform>, vis: Query<&InheritedVisibility>, mut parts: Query<Parts>, ix: Res<Index>, time: Res<Time<Virtual>>, screen: Res<Screen>, mut cost: ResMut<Cost>,
    mut cmd: Commands) {
    let t0 = Instant::now();
    // No `forja run` a camera do jogo so desenha perto das fotos: o mapa acompanha.
    let drawing = main.iter().any(|c| c.is_active);
    let real = if time.relative_speed() > 0.0 { time.delta_secs() / time.relative_speed() } else { 0.0 };
    for (owner, mut m) in &mut minis {
        let m = &mut *m;
        let shown = vis.get(m.frame).is_ok_and(|v| v.get());
        m.wait -= real;
        let due = m.wait <= 0.0 && drawing && shown;
        if let Ok((mut c, mut t)) = cams.get_mut(m.cam) {
            if c.is_active != due { c.is_active = due; }
            if due {
                m.wait = 1.0 / m.def.fps.max(0.5);
                let who = m.def.target.as_deref().and_then(|id| ix.0.get(id).copied()).unwrap_or(owner);
                if let Ok(g) = poses.get(who) {
                    let (p, f) = (g.translation(), g.forward().as_vec3());
                    let fwd = if f.xz().length() > 1e-3 { Vec3::new(f.x, 0.0, f.z).normalize() } else { Vec3::NEG_Z };
                    let up = if m.def.rotate { fwd } else { Vec3::NEG_Z };
                    let want = Transform::from_translation(p + Vec3::Y * 200.0).looking_to(Vec3::NEG_Y, up);
                    if *t != want { *t = want; }
                    // Pontos: posicao no mapa a partir do alvo; quem esta fora fica na borda.
                    let right = Vec3::NEG_Y.cross(up);
                    let half = m.def.area / 2.0;
                    for (k, e) in m.def.marks.iter().zip(&m.marks) {
                        let Some(q) = ix.0.get(&k.id).and_then(|x| poses.get(*x).ok()) else { continue };
                        let d = q.translation() - p;
                        let mut v = Vec2::new(d.dot(right), d.dot(up)) / half;
                        let edge = if m.def.round { v.length() } else { v.x.abs().max(v.y.abs()) };
                        if edge > 0.92 { v *= 0.92 / edge; }
                        if let Ok((mut n, _)) = parts.get_mut(*e) {
                            let (l, tp) = (Val::Percent(50.0 + v.x * 50.0), Val::Percent(50.0 - v.y * 50.0));
                            if n.left != l || n.top != tp { (n.left, n.top) = (l, tp); }
                        }
                    }
                    // Mapa parado no norte: o bico do alvo gira para onde ele vai.
                    let angle = if m.def.rotate { 0.0 } else { (-fwd.x).atan2(-fwd.z) };
                    match parts.get_mut(m.center) {
                        Ok((_, Some(mut u))) => { let r = Rot2::radians(-angle); if u.rotation != r { u.rotation = r; } }
                        Ok((_, None)) if angle != 0.0 => { cmd.entity(m.center).insert(UiTransform { rotation: Rot2::radians(-angle), ..default() }); }
                        _ => {}
                    }
                }
            }
        }
        // Tamanho e canto acompanham a tela.
        if m.screen != screen.0 && let Ok((mut n, _)) = parts.get_mut(m.frame) {
            m.screen = screen.0;
            let side = (screen.0.min_element() * m.def.size.clamp(0.05, 1.0)).round();
            let gap = Val::Px((screen.0.min_element() * 0.03).round());
            n.width = Val::Px(side);
            n.height = Val::Px(side);
            let (top, left) = match m.def.corner { core::Corner::TopRight => (true, false), core::Corner::TopLeft => (true, true), core::Corner::BottomRight => (false, false), core::Corner::BottomLeft => (false, true) };
            (n.top, n.bottom) = if top { (gap, Val::Auto) } else { (Val::Auto, gap) };
            (n.left, n.right) = if left { (gap, Val::Auto) } else { (Val::Auto, gap) };
        }
        if due { cost.draws += 1; }
    }
    cost.total += t0.elapsed();
    cost.frames += 1;
}

#[cfg(test)]
mod tests {
    use forja_core::{RunPlan, ops};
    use serde_json::{Value, json};

    /// Minimapa no canto, girando com o carro, com a viatura marcada; redesenha so algumas vezes por segundo.
    #[test]
    fn minimap_draws_a_few_times_per_second() {
        let root = std::env::temp_dir().join(format!("forja-minimapa-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Teste", "com.teste.minimapa").unwrap();
        let mut s = ops::load_scene(&root, "main").unwrap();
        ops::upsert(&mut s, &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}}}),
            json!({"id": "chao", "components": {"mesh": {"shape": "plane", "size": [200, 1, 200], "color": "#557755"}}}),
            json!({"id": "carro", "components": {"mesh": {"shape": "box", "size": [1.8, 1, 4], "color": "#2266ff"}, "script": {"path": "scripts/dono.rhai"}}}),
            json!({"id": "policia", "position": [10, 0.5, 10], "components": {"mesh": {"shape": "box", "size": [1.8, 1, 4], "color": "#ff3030"}}}),
            json!({"id": "mapa", "components": {"minimap": {"target": "carro", "area": 60, "fps": 10, "marks": [{"id": "policia"}]}}}),
        ]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        ops::write(&root.join("scripts/dono.rhai"), "fn on_update(dt) { translate(this.id, 0, 0, -5.0 * dt); }\n").unwrap();
        let out = root.join("saida");
        std::fs::create_dir_all(&out).unwrap();
        // Foto a cada 5 quadros: a camera do jogo desenha sempre, e o mapa so 10 vezes por segundo.
        let shots: Vec<u32> = (1..=12).map(|i| i * 5).collect();
        let plan: RunPlan = serde_json::from_value(json!({"frames": 60, "screen": [320, 240], "screenshots": shots})).unwrap();
        crate::auto::run(&root, plan, &out);
        let rep: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(rep["errors"], json!([]), "{:#}", rep["errors"]);
        let draws = rep["timing"]["minimap_draws"].as_u64().unwrap();
        assert!((9..=12).contains(&draws), "redesenhos: {draws}");
    }
}
