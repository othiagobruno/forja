//! Camera extra numa imagem da tela (`camera_view`, docs/GENERIC_PIECES.md item 11): retrovisor, mapa visto de cima, camera de
//! seguranca, janela dentro da tela. A camera aponta para onde o objeto dela aponta; com `follow`, acompanha outro
//! objeto a uma distancia, girando junto ou nao.
//!
//! Para ficar leve, a camera so fica ligada nos quadros em que redesenha (`fps` vezes por segundo, 10 por padrao),
//! sem suavizacao de bordas, numa imagem de `resolution` pixels de altura. No editor parado nada disto existe.
use crate::*;
use bevy::camera::{ClearColorConfig, RenderTarget, ScalingMode};
use bevy::render::render_resource::TextureFormat;
use std::time::Duration;
use bevy::platform::time::Instant;

/// Camera de uma camera_view: as partes do motor que procuram "a camera do jogo" pulam esta.
#[derive(Component)]
pub struct ViewCam;
/// Filtro das cameras do jogo (sem as das camera_view), para quem precisa da camera que o jogador ve.
pub type GameCam = (With<Camera3d>, Without<ViewCam>);

/// camera_view ligada no objeto: camera, imagem na tela e o tempo ate o proximo redesenho.
#[derive(Component)]
pub struct View { def: core::CameraView, cam: Entity, frame: Entity, wait: f32 }

/// Tempo gasto pelas camera_view (CPU) e redesenhos, para o relatorio do `forja run`.
#[derive(Resource, Default)]
pub struct Cost { pub total: Duration, pub frames: u32, pub draws: u32 }

pub fn plugin(app: &mut App) {
    app.init_resource::<Cost>()
        // Antes de propagar: a pose nova da camera ja vale neste quadro, e as sombras do sol sao calculadas para ela
        // so quando esta ligada (ligar depois disso derruba o desenho).
        .add_systems(PostUpdate, (attach, run.run_if(any_with_component::<View>)).chain().before(TransformSystems::Propagate));
}

/// Liga a camera_view nos objetos que tem o componente (e troca quando a cena muda o componente).
fn attach(world: &mut World, mut seen: Local<bool>) {
    if world.contains_resource::<EditMode>() {
        // Parado no editor: nada ligado. No proximo Jogar procura de novo.
        *seen = false;
        let old: Vec<Entity> = world.query_filtered::<Entity, With<View>>().iter(world).collect();
        for e in old { remove(world, e); }
        return;
    }
    let list: Vec<(Entity, core::CameraView)> = if *seen {
        world.query_filtered::<(Entity, &Obj), Changed<Obj>>().iter(world).filter_map(|(e, o)| o.def.components.camera_view.clone().map(|m| (e, m))).collect()
    } else {
        *seen = true;
        world.query::<(Entity, &Obj)>().iter(world).filter_map(|(e, o)| o.def.components.camera_view.clone().map(|m| (e, m))).collect()
    };
    for (e, def) in list {
        if world.get::<View>(e).is_some_and(|m| m.def == def) { continue; }
        remove(world, e);
        spawn(world, e, def);
    }
}

fn remove(world: &mut World, e: Entity) {
    let Some(m) = world.entity_mut(e).take::<View>() else { return };
    for x in [m.cam, m.frame] { if let Ok(x) = world.get_entity_mut(x) { x.despawn(); } }
}

fn spawn(world: &mut World, owner: Entity, def: core::CameraView) {
    let h = def.resolution.clamp(16, 2048);
    let w = ((h as f32 * def.size[0] / def.size[1].max(1.0)).round() as u32).clamp(16, 2048);
    let image = world.resource_mut::<Assets<Image>>().add(Image::new_target_texture(w, h, TextureFormat::Rgba8UnormSrgb, None));
    let own = fx::OwnedBy(owner);
    let proj = match def.orthographic {
        Some(v) => Projection::Orthographic(OrthographicProjection { scaling_mode: ScalingMode::FixedVertical { viewport_height: v }, near: 0.1, far: 1000.0, ..OrthographicProjection::default_3d() }),
        None => Projection::Perspective(PerspectiveProjection { fov: def.fov.clamp(1.0, 170.0).to_radians(), ..default() }),
    };
    let cam = world.spawn((Camera3d::default(), Camera { order: -10, is_active: false, ..default() }, RenderTarget::from(image.clone()), proj, Msaa::Off,
        Transform::default(), ViewCam, own.clone(), Name::new("camera_view"))).id();
    if let Some(c) = world.get_resource::<ClearColor>().map(|c| c.0) { world.entity_mut(cam).get_mut::<Camera>().unwrap().clear_color = ClearColorConfig::Custom(c); }
    let border = (!def.border_color.is_empty()).then(|| spawn::color(&def.border_color));
    let node = Node { position_type: PositionType::Absolute, border: UiRect::all(Val::Px(if border.is_some() { 3.0 } else { 0.0 })),
        border_radius: if def.round { BorderRadius::MAX } else { BorderRadius::all(Val::Px(8.0)) }, ..default() };
    let frame = world.spawn((node, ImageNode { image, flip_x: def.mirror, ..default() }, BorderColor::all(border.unwrap_or(Color::NONE)),
        fx::UiBox(def.anchor, def.offset, def.size), own, Name::new("camera_view"))).id();
    world.entity_mut(owner).insert(View { def, cam, frame, wait: 0.0 });
}

#[allow(clippy::too_many_arguments)] // sistema do Bevy: cada parametro e um recurso
fn run(mut views: Query<(Entity, &mut View, &Obj)>, mut cams: Query<(&mut Camera, &mut Transform), With<ViewCam>>, main: Query<&Camera, (With<Obj>, Without<ViewCam>)>,
    poses: Query<&GlobalTransform>, vis: Query<&InheritedVisibility>, ix: Res<Index>, time: Res<Time<Virtual>>, mut cost: ResMut<Cost>) {
    let t0 = Instant::now();
    // No `forja run` a camera do jogo so desenha perto das fotos: a camera_view acompanha.
    let drawing = main.iter().any(|c| c.is_active);
    let real = if time.relative_speed() > 0.0 { time.delta_secs() / time.relative_speed() } else { 0.0 };
    for (owner, mut v, obj) in &mut views {
        let v = &mut *v;
        v.wait -= real;
        let due = v.wait <= 0.0 && drawing && vis.get(v.frame).is_ok_and(|x| x.get());
        let Ok((mut c, mut t)) = cams.get_mut(v.cam) else { continue };
        if c.is_active != due { c.is_active = due; }
        if !due { continue; }
        v.wait = if v.def.fps > 0.0 { 1.0 / v.def.fps } else { 0.0 };
        // Com follow: o alvo mais a distancia (girando junto, se pedido), apontando como o objeto aponta. Sem follow:
        // onde o objeto esta, com o pai dele (filho de um carro, anda junto).
        let want = match v.def.follow.as_deref().and_then(|id| ix.0.get(id)).and_then(|e| poses.get(*e).ok()) {
            Some(g) => {
                let f = g.forward().as_vec3();
                let turn = if v.def.follow_turn && f.xz().length() > 1e-3 { Quat::from_rotation_y((-f.x).atan2(-f.z)) } else { Quat::IDENTITY };
                Transform { translation: g.translation() + turn * Vec3::from(v.def.follow_offset), rotation: turn * spawn::rotation(obj.def.rotation), scale: Vec3::ONE }
            }
            None => match poses.get(owner) { Ok(g) => { let mut x = g.compute_transform(); x.scale = Vec3::ONE; x } Err(_) => continue },
        };
        if *t != want { *t = want; }
        cost.draws += 1;
    }
    cost.total += t0.elapsed();
    cost.frames += 1;
}

#[cfg(test)]
mod tests {
    use forja_core::{RunPlan, ops};
    use serde_json::{Value, json};

    /// Mapa visto de cima num canto, acompanhando e girando com o objeto; redesenha so 10 vezes por segundo.
    #[test]
    fn camera_view_draws_a_few_times_per_second() {
        let root = std::env::temp_dir().join(format!("forja-camera-view-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Teste", "com.teste.view").unwrap();
        let mut s = ops::load_scene(&root, "main").unwrap();
        ops::upsert(&mut s, &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}}}),
            json!({"id": "chao", "components": {"mesh": {"shape": "plane", "size": [200, 1, 200], "color": "#557755"}}}),
            json!({"id": "caixa", "components": {"mesh": {"shape": "box", "size": [1.8, 1, 4], "color": "#2266ff"}, "script": {"path": "scripts/dono.rhai"}}}),
            json!({"id": "outra", "position": [10, 0.5, 10], "components": {"mesh": {"shape": "box", "size": [1.8, 1, 4], "color": "#ff3030"}}}),
            json!({"id": "vista", "rotation": [-90, 0, 0], "components": {"camera_view": {"follow": "caixa", "follow_offset": [0, 100, 0], "follow_turn": true, "orthographic": 60, "round": true}}}),
        ]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        ops::write(&root.join("scripts/dono.rhai"), "fn on_update(dt) { translate(this.id, 0, 0, -5.0 * dt); }\n").unwrap();
        let out = root.join("out");
        std::fs::create_dir_all(&out).unwrap();
        // Foto a cada 5 quadros: a camera do jogo desenha sempre, e a camera_view so 10 vezes por segundo.
        let shots: Vec<u32> = (1..=12).map(|i| i * 5).collect();
        let plan: RunPlan = serde_json::from_value(json!({"frames": 60, "screen": [320, 240], "screenshots": shots,
            "expect": ["position(\"caixa\").z < -4.0"]})).unwrap();
        crate::auto::run(&root, plan, &out);
        let rep: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(rep["errors"], json!([]), "{:#}", rep["errors"]);
        let draws = rep["timing"]["camera_view_draws"].as_u64().unwrap();
        assert!((9..=12).contains(&draws), "redesenhos: {draws}");
    }

    #[test]
    fn default_box_stays_inside_the_screen() {
        let d = forja_core::CameraView::default();
        for screen in [[1280.0, 720.0], [720.0, 1280.0], [390.0, 844.0]] {
            let [x, y, w, h] = forja_core::ui_rect(d.anchor, d.offset, d.size, screen);
            assert!(x >= 0.0 && y >= 0.0 && x + w <= screen[0] && y + h <= screen[1], "{screen:?}: {:?}", [x, y, w, h]);
        }
    }
}
