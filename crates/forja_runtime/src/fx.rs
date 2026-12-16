//! Camera que segue, particulas, som e interface.
use crate::{core::*, input::Input, *};
use bevy::audio::Volume;

#[derive(Component)]
pub struct Follow { pub target: String, pub speed: f32, pub offset: Option<Vec3> }
#[derive(Component)]
pub struct Emitter { pub def: Particles, pub debt: f32, pub burst: u32 }
#[derive(Component)]
pub struct Particle { vel: Vec3, age: f32, life: f32, gravity: f32, size: f32, size_end: f32 }
#[derive(Component)]
pub struct OneShot;
#[derive(Component)]
pub struct TextLabel { size: f32 }
#[derive(Component)]
struct TextBox([f32; 2]);
#[derive(Component)]
struct UiBox(Anchor, [f32; 2], [f32; 2]);
#[derive(Component)]
struct Knob(String);
#[derive(Component)]
struct ButtonFace(String, Color);
#[derive(Component)]
pub struct BarFill(pub f32);

/// Nunito, licenca OFL: tem todos os acentos do portugues.
const FONT: &[u8] = include_bytes!("../assets/Nunito.ttf");
fn font(size: f32) -> TextFont { TextFont { font_size: FontSize::Px(size), weight: FontWeight(800), ..default() } }

/// Respiro lateral dos textos, em pontos.
const SIDE: f32 = 16.0;
const MAX_PARTICLES: usize = 500;

pub fn plugin(app: &mut App) {
    let _ = app.world_mut().resource_mut::<Assets<Font>>().insert(AssetId::default(), Font::from_bytes(FONT.to_vec()));
    app.add_systems(FixedUpdate, particles.after(script::run).run_if(running))
        .add_systems(Update, (layout, controls))
        .add_systems(PostUpdate, follow.before(TransformSystems::Propagate));
}

fn follow(mut cams: Query<(&mut Follow, &mut Transform)>, targets: Query<&Transform, Without<Follow>>, edit: Option<Res<EditMode>>, ix: Res<Index>, time: Res<Time<Virtual>>) {
    if edit.is_some() { return; }
    for (mut f, mut t) in &mut cams {
        let Some(g) = ix.0.get(&f.target).and_then(|e| targets.get(*e).ok()) else { continue };
        let off = *f.offset.get_or_insert(t.translation - g.translation);
        let k = 1.0 - (-f.speed * time.delta_secs()).exp();
        t.translation = t.translation.lerp(g.translation + off, k);
    }
}

fn particles(world: &mut World) {
    let dt = world.resource::<Time<Fixed>>().timestep().as_secs_f32();
    let mut dead = vec![];
    let mut alive = 0;
    for (e, mut p, mut t) in world.query::<(Entity, &mut Particle, &mut Transform)>().iter_mut(world) {
        p.age += dt;
        if p.age >= p.life { dead.push(e); continue; }
        alive += 1;
        p.vel.y += p.gravity * dt;
        t.translation += p.vel * dt;
        t.scale = Vec3::splat((p.size + (p.size_end - p.size) * p.age / p.life).max(0.001));
    }
    for e in dead { world.despawn(e); }
    let mut births = vec![];
    for (mut em, g) in world.query::<(&mut Emitter, &GlobalTransform)>().iter_mut(world) {
        em.debt += em.def.rate * dt;
        let n = em.debt.floor();
        em.debt -= n;
        let n = n as u32 + std::mem::take(&mut em.burst);
        if n > 0 { births.push((em.def.clone(), g.translation(), n)); }
    }
    for (d, at, n) in births {
        let m = spawn::particle_mesh(world);
        let mat = spawn::material(world, &d.color, 0.0, 0.8, d.emissive, None, false);
        let dir = Vec3::from(d.direction).try_normalize().unwrap_or(Vec3::Y);
        for _ in 0..n {
            if alive >= MAX_PARTICLES { return; }
            alive += 1;
            let (a, b, c) = script::with(world, |s| (s.random(), s.random(), s.random()));
            let tilt = a * (d.spread / 2.0).to_radians();
            let v = Quat::from_rotation_arc(Vec3::Y, dir) * (Quat::from_rotation_y(b * std::f32::consts::TAU) * Quat::from_rotation_z(tilt) * Vec3::Y);
            world.spawn((Mesh3d(m.clone()), MeshMaterial3d(mat.clone()), bevy::light::NotShadowCaster,
                Transform::from_translation(at).with_scale(Vec3::splat(d.size)),
                Particle { vel: v * d.speed * (0.6 + 0.4 * c), age: 0.0, life: d.lifetime.max(0.05), gravity: d.gravity, size: d.size, size_end: d.size_end }));
        }
    }
}

pub fn sound(world: &mut World, path: &str, volume: f32, looped: bool, on: Option<Entity>) {
    if world.contains_resource::<EditMode>() { return; }
    if world.contains_resource::<Sandbox>() { script::with(world, |s| s.sounds.push(path.to_string())); return; }
    let h = world.resource::<AssetServer>().load::<AudioSource>(path.to_string());
    let set = if looped { PlaybackSettings::LOOP } else if on.is_some() { PlaybackSettings::ONCE } else { PlaybackSettings::DESPAWN }.with_volume(Volume::Linear(volume));
    match on { Some(e) => { world.entity_mut(e).insert((AudioPlayer::new(h), set)); } None => { world.spawn((AudioPlayer::new(h), set, OneShot)); } }
}

pub fn ui(world: &mut World, e: Entity, c: &Components) {
    let abs = || Node { position_type: PositionType::Absolute, ..default() };
    let round = |n: Node, r: f32| Node { border_radius: BorderRadius::all(Val::Percent(r)), ..n };
    // A interface fica em entidades proprias, presas ao objeto por OwnedBy, para nao herdar a posicao 3D.
    let own = OwnedBy(e);
    if let Some(t) = &c.text {
        let f = t.anchor.fraction();
        let pick = |v: f32| if v == 0.0 { (JustifyContent::FlexStart, AlignItems::FlexStart) } else if v == 0.5 { (JustifyContent::Center, AlignItems::Center) } else { (JustifyContent::FlexEnd, AlignItems::FlexEnd) };
        let label = world.spawn((bevy::prelude::Text::new(t.text.clone()), TextColor(spawn::color(&t.color)), font(t.size),
            TextShadow { offset: Vec2::splat(1.5), color: Color::srgba(0.0, 0.0, 0.0, 0.45) }, TextLayout::justify(if f[0] == 0.0 { Justify::Left } else if f[0] == 0.5 { Justify::Center } else { Justify::Right }), TextLabel { size: t.size })).id();
        world.spawn((Node { width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: pick(f[0]).0, align_items: pick(f[1]).1, ..abs() }, TextBox(t.offset), own.clone())).add_child(label);
    }
    if let Some(b) = &c.button {
        let col = spawn::color(&b.color);
        let label = world.spawn((bevy::prelude::Text::new(b.label.clone()), font(20.0), TextLabel { size: 20.0 })).id();
        let n = Node { justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..abs() };
        let square = (b.size[0] - b.size[1]).abs() < 1.0;
        let n = if square { round(n, 50.0) } else { Node { border_radius: BorderRadius::all(px(18)), ..n } };
        world.spawn((n, BackgroundColor(col), UiBox(b.anchor, b.offset, b.size), ButtonFace(b.action.clone(), col), own.clone())).add_child(label);
    }
    if let Some(j) = &c.joystick {
        let knob = world.spawn((round(Node { width: Val::Percent(44.0), height: Val::Percent(44.0), ..abs() }, 50.0), BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.75)), Knob(j.action.clone()))).id();
        world.spawn((round(abs(), 50.0), BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.28)), UiBox(j.anchor, j.offset, [j.size; 2]), own.clone())).add_child(knob);
    }
    if let Some(b) = &c.bar {
        let fill = world.spawn((round(Node { height: Val::Percent(100.0), ..default() }, 50.0), BackgroundColor(spawn::color(&b.color)), BarFill(b.value))).id();
        world.spawn((round(abs(), 50.0), BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.4)), UiBox(b.anchor, b.offset, b.size), own)).add_child(fill);
    }
}
/// Liga um elemento de interface ao seu objeto; some junto com ele.
#[derive(Component, Clone)]
#[relationship(relationship_target = Owns)]
pub struct OwnedBy(pub Entity);
#[derive(Component)]
#[relationship_target(relationship = OwnedBy, linked_spawn)]
pub struct Owns(Vec<Entity>);

fn layout(screen: Res<Screen>, mut boxes: Query<(&UiBox, &mut Node), Without<TextBox>>, mut texts: Query<(&TextBox, &mut Node), Without<UiBox>>, mut fonts: Query<(&TextLabel, &mut TextFont)>) {
    if screen.0.min_element() <= 0.0 { return; }
    let s = [screen.0.x, screen.0.y];
    let k = screen.0.min_element() / UI_SHORT_SIDE;
    for (b, mut n) in &mut boxes {
        let r = ui_rect(b.0, b.1, b.2, s);
        let want = (px(r[0]), px(r[1]), px(r[2]), px(r[3]));
        if (n.left, n.top, n.width, n.height) != want { (n.left, n.top, n.width, n.height) = want; }
    }
    let i = safe_insets(s);
    for (t, mut n) in &mut texts {
        let want = (px(t.0[0] * k), px(t.0[1] * k), UiRect { top: px(i[0]), right: px(i[1] + SIDE * k), bottom: px(i[2]), left: px(i[3] + SIDE * k) });
        if (n.left, n.top, n.padding) != want { (n.left, n.top, n.padding) = want; }
    }
    for (l, mut f) in &mut fonts { let want = FontSize::Px(l.size * k); if f.font_size != want { f.font_size = want; } }
}
fn controls(inp: Res<Input>, mut knobs: Query<(&Knob, &mut Node), Without<BarFill>>, mut faces: Query<(&ButtonFace, &mut BackgroundColor)>, mut bars: Query<(&BarFill, &mut Node), Without<Knob>>) {
    for (k, mut n) in &mut knobs {
        let v = inp.axes.get(&k.0).copied().unwrap_or_default();
        (n.left, n.top) = (Val::Percent(28.0 + v.x * 28.0), Val::Percent(28.0 - v.y * 28.0));
    }
    for (f, mut c) in &mut faces { let want = if inp.held.contains(&f.0) { f.1.lighter(0.18) } else { f.1 }; if c.0 != want { c.0 = want; } }
    for (b, mut n) in &mut bars { let want = Val::Percent(b.0.clamp(0.0, 1.0) * 100.0); if n.width != want { n.width = want; } }
}
