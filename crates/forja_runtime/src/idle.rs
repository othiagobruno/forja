//! Stops drawing when nothing moves (a menu standing still, a paused screen): the game loop waits for the next
//! touch, key or window event instead of drawing 60 frames per second. Back to every frame on the first event.
//!
//! Opt in with `Idle::enabled` (the player turns it on; the editor keeps drawing for its own panels). A frame is
//! busy when any of these happens: input or window event, scene still loading, a script with `on_update`, an
//! `on_start` to run or a scheduled call, a body awake and moving, a transform or sprite that changed, an
//! animation playing, particles alive, a tween, timeline or screen animation running. After `STILL` quiet frames
//! the loop switches to reactive (wakes on events, or every `WAKE` to read network and phone answers).
//!
//! `FORJA_IDLE_LOG=1` prints why the game stays awake, once per change.
use crate::*;
use avian3d::prelude::{AngularVelocity, LinearVelocity, RigidBody, Sleeping};
use bevy::{
    input::{gamepad::GamepadEvent, keyboard::KeyboardInput, mouse::{MouseButtonInput, MouseWheel}, touch::TouchInput},
    window::{CursorMoved, WindowFocused, WindowResized},
    winit::{UpdateMode, WinitSettings},
};
use std::time::Duration;

/// Quiet frames before the loop rests: the last change still gets drawn.
pub const STILL: u32 = 3;
/// While resting, the game still wakes this often (network messages, phone service answers, downloads).
pub const WAKE: Duration = Duration::from_millis(500);

#[derive(Resource, Default)]
pub struct Idle {
    /// Rest when nothing moves. Off by default.
    pub enabled: bool,
    /// Resting now (the loop waits for events).
    pub resting: bool,
    /// Quiet frames in a row.
    pub quiet: u32,
    /// Frames that were drawn while resting (each event or `WAKE`), for the measures.
    pub woke: u64,
    /// What kept the last busy frame awake.
    pub reason: &'static str,
    saved: Option<UpdateMode>,
    log: bool,
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Idle { log: std::env::var_os("FORJA_IDLE_LOG").is_some(), ..default() })
        .add_systems(Last, (check.run_if(|i: Res<Idle>| i.enabled), wake.run_if(|i: Res<Idle>| !i.enabled && i.resting)));
}

/// Inputs and window events of this frame.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Events<'w, 's> {
    keys: MessageReader<'w, 's, KeyboardInput>,
    buttons: MessageReader<'w, 's, MouseButtonInput>,
    wheel: MessageReader<'w, 's, MouseWheel>,
    cursor: MessageReader<'w, 's, CursorMoved>,
    touch: MessageReader<'w, 's, TouchInput>,
    pad: MessageReader<'w, 's, GamepadEvent>,
    resized: MessageReader<'w, 's, WindowResized>,
    focus: MessageReader<'w, 's, WindowFocused>,
}
impl Events<'_, '_> {
    fn any(&mut self) -> bool {
        // Every reader is read to the end, so the next frame only sees new events.
        let n = self.keys.read().count() + self.buttons.read().count() + self.wheel.read().count() + self.cursor.read().count()
            + self.touch.read().count() + self.pad.read().count() + self.resized.read().count() + self.focus.read().count();
        n > 0
    }
}

#[allow(clippy::type_complexity)]
#[derive(bevy::ecs::system::SystemParam)]
pub struct Motion<'w, 's> {
    bodies: Query<'w, 's, (&'static RigidBody, &'static LinearVelocity, &'static AngularVelocity), Without<Sleeping>>,
    moved: Query<'w, 's, (), Or<(Changed<Transform>, Changed<Sprite>)>>,
    players: Query<'w, 's, &'static AnimationPlayer>,
    emitters: Query<'w, 's, &'static particles::Emitter>,
    timelines: Query<'w, 's, (), With<timeline::Playing>>,
    screens: Query<'w, 's, (), With<screen::Anim>>,
    tweens: Query<'w, 's, (), With<tween::Tweens>>,
}

fn busy(world_events: &mut Events, m: &Motion, flow: &Flow, scripts: bool) -> Option<&'static str> {
    if world_events.any() { return Some("input"); }
    if !matches!(flow, Flow::Running) { return Some("loading"); }
    if scripts { return Some("script"); }
    if m.bodies.iter().any(|(b, v, w)| !b.is_static() && (v.0.length_squared() > 1e-6 || w.0.length_squared() > 1e-6)) { return Some("physics"); }
    if !m.moved.is_empty() { return Some("transform"); }
    if m.players.iter().any(|p| !p.all_finished() && !p.all_paused()) { return Some("animation"); }
    if m.emitters.iter().any(|e| e.active()) { return Some("particles"); }
    if !m.timelines.is_empty() { return Some("timeline"); }
    if !m.screens.is_empty() { return Some("screen"); }
    if !m.tweens.is_empty() { return Some("tween"); }
    None
}

fn check(world: &mut World, state: &mut bevy::ecs::system::SystemState<(Events, Motion, Res<Flow>)>) {
    let scripts = world.contains_resource::<script::Scripts>() && script::ticking(world);
    let Ok((mut e, m, f)) = state.get_mut(world) else { return };
    let reason = busy(&mut e, &m, &f, scripts);
    let mut idle = world.resource_mut::<Idle>();
    if idle.resting { idle.woke += 1; }
    match reason {
        Some(r) => {
            if idle.log && (idle.resting || idle.reason != r) { info!("idle: awake ({r})"); }
            (idle.quiet, idle.reason) = (0, r);
            if idle.resting { wake(world); }
        }
        None => {
            idle.quiet += 1;
            if idle.quiet < STILL || idle.resting { return; }
            if idle.log { info!("idle: resting"); }
            idle.resting = true;
            let saved = world.get_resource_mut::<WinitSettings>().map(|mut w| std::mem::replace(&mut w.focused_mode, UpdateMode::reactive_low_power(WAKE)));
            world.resource_mut::<Idle>().saved = saved;
        }
    }
}

/// Back to the mode the game had before resting.
fn wake(world: &mut World) {
    let mut idle = world.resource_mut::<Idle>();
    idle.resting = false;
    let saved = idle.saved.take();
    if let (Some(s), Some(mut w)) = (saved, world.get_resource_mut::<WinitSettings>()) { w.focused_mode = s; }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin, bevy::window::WindowPlugin { primary_window: None, ..default() }))
            .insert_resource(WinitSettings::game()).insert_resource(Flow::Running);
        plugin(&mut app);
        app.world_mut().resource_mut::<Idle>().enabled = true;
        app
    }

    #[test]
    fn rests_after_quiet_frames_and_wakes_on_a_touch() {
        let mut app = app();
        for _ in 0..STILL + 1 { app.update(); }
        let i = app.world().resource::<Idle>();
        assert!(i.resting, "{}", i.reason);
        assert!(matches!(app.world().resource::<WinitSettings>().focused_mode, UpdateMode::Reactive { .. }));
        app.world_mut().write_message(TouchInput { phase: bevy::input::touch::TouchPhase::Started, position: Vec2::ZERO, window: Entity::PLACEHOLDER, force: None, id: 0 });
        app.update();
        assert!(!app.world().resource::<Idle>().resting);
        assert_eq!(app.world().resource::<Idle>().reason, "input");
        assert!(matches!(app.world().resource::<WinitSettings>().focused_mode, UpdateMode::Continuous));
    }

    #[test]
    fn a_moving_object_keeps_it_awake() {
        let mut app = app();
        let e = app.world_mut().spawn(Transform::default()).id();
        for k in 0..10 {
            app.world_mut().get_mut::<Transform>(e).unwrap().translation.x = k as f32;
            app.update();
        }
        assert!(!app.world().resource::<Idle>().resting);
        assert_eq!(app.world().resource::<Idle>().reason, "transform");
        for _ in 0..STILL + 1 { app.update(); }
        assert!(app.world().resource::<Idle>().resting);
    }

    #[test]
    fn off_by_default_and_turning_off_wakes() {
        let mut app = app();
        app.world_mut().resource_mut::<Idle>().enabled = false;
        for _ in 0..STILL + 2 { app.update(); }
        assert!(!app.world().resource::<Idle>().resting);
        app.world_mut().resource_mut::<Idle>().enabled = true;
        for _ in 0..STILL + 1 { app.update(); }
        assert!(app.world().resource::<Idle>().resting);
        app.world_mut().resource_mut::<Idle>().enabled = false;
        app.update();
        assert!(!app.world().resource::<Idle>().resting);
        assert!(matches!(app.world().resource::<WinitSettings>().focused_mode, UpdateMode::Continuous));
    }
}
