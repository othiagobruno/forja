//! What a script, a tween, a timeline, a path or a wheel moves glides on the screen, at any number of frames per second.
//!
//! The rules of the game run 60 times per second, and the frames come when the phone can: at 45 frames per second an object that
//! moves the same in every step jumped one step in some frames and two in others, and at 90 it stood still in every third one.
//! Bodies of the physics did not have this problem (`TransformInterpolation`). Now nothing has it:
//!
//! - After the steps of a frame, each object that a step moved is shown between its last two places, where the clock of this
//!   frame is. The screen is up to one step (17 ms) late, together with the bodies and with the camera that follows them.
//! - Before the next step it goes back to its real place: the rules never see the one of the screen.
//! - A jump is not a movement (`jumped`): the first step after a rest, or much farther than the step before, shows at once.
//! - What moves outside the steps (the camera rig, animations, the editor) is left alone.
//!
//! LEVE: only what moved in the last step is in the list; a still object costs nothing here. `forja run` and the tests play one step
//! in each frame, where there is nothing between two places, so it is off there.
use crate::*;
use avian3d::prelude::TransformInterpolation;
use bevy::{app::{RunFixedMainLoop, RunFixedMainLoopSystems}, ecs::{change_detection::Tick, entity::EntityHashMap, system::SystemChangeTick}};

/// An object on the move: its place in the last two steps, and the one that is on the screen.
struct Glide { from: Transform, to: Transform, shown: Transform }
impl Glide {
    /// What somebody else changed since it was shown (a camera that turns to look at something, in every frame) stays as it was
    /// put. The rest is still of the steps: whoever only turned an object did not see its real place.
    fn keep(&mut self, t: &Transform) {
        if *t == self.shown { return; }
        if t.translation != self.shown.translation { (self.from.translation, self.to.translation) = (t.translation, t.translation); }
        if t.rotation != self.shown.rotation { (self.from.rotation, self.to.rotation) = (t.rotation, t.rotation); }
        if t.scale != self.shown.scale { (self.from.scale, self.to.scale) = (t.scale, t.scale); }
        self.shown = *t;
    }
}

#[derive(Resource, Default)]
pub struct Glides {
    /// None = on in a game, off in `forja run` and with the scene stopped in the editor.
    pub on: Option<bool>,
    list: EntityHashMap<Glide>,
    /// When the step that is running started.
    start: Tick,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Glides>()
        .add_systems(FixedFirst, back.run_if(wanted))
        .add_systems(FixedLast, moved.run_if(wanted))
        .add_systems(RunFixedMainLoop, show.in_set(RunFixedMainLoopSystems::AfterFixedMainLoop).run_if(wanted));
}
fn wanted(g: Res<Glides>, run: Option<Res<Sandbox>>, edit: Option<Res<EditMode>>) -> bool { g.on.unwrap_or(run.is_none() && edit.is_none()) }

/// Before a step: everything in its real place.
fn back(mut g: ResMut<Glides>, mut all: Query<&mut Transform>, tick: SystemChangeTick) {
    let g = &mut *g;
    g.list.retain(|e, m| {
        let Ok(mut t) = all.get_mut(*e) else { return false };
        m.keep(&t);
        if *t != m.to { *t = m.to; m.shown = m.to; }
        true
    });
    g.start = tick.this_run();
}

/// After a step: who moved in it, and from where to where.
#[allow(clippy::type_complexity)] // a system of Bevy
fn moved(mut g: ResMut<Glides>, all: Query<&Transform>, new: Query<(Entity, Ref<Transform>), (Changed<Transform>, With<Obj>, Without<TransformInterpolation>)>, tick: SystemChangeTick) {
    let g = &mut *g;
    let start = g.start;
    g.list.retain(|e, m| {
        let Ok(t) = all.get(*e) else { return false };
        // Two steps in the same place: at rest.
        if *t == m.to && m.from == m.to { return false; }
        let from = if jumped(&m.from, &m.to, t) { *t } else { m.to };
        *m = Glide { from, to: *t, shown: *t };
        true
    });
    for (e, t) in &new {
        // Only what this step moved: not the camera rig, nor what was just put on the screen.
        if t.is_added() || !t.last_changed().is_newer_than(start, tick.this_run()) { continue; }
        g.list.entry(e).or_insert(Glide { from: *t, to: *t, shown: *t });
    }
}

/// After the steps of the frame: each one between its two places.
fn show(mut g: ResMut<Glides>, mut all: Query<&mut Transform>, clock: Res<Time<Fixed>>) {
    if g.list.is_empty() { return; }
    let k = clock.overstep_fraction();
    g.list.retain(|e, m| {
        let Ok(mut t) = all.get_mut(*e) else { return false };
        m.keep(&t);
        let now = between(&m.from, &m.to, k);
        if now != m.shown { *t = now; m.shown = now; }
        true
    });
}

fn between(a: &Transform, b: &Transform, k: f32) -> Transform {
    if a == b { return *b; }
    Transform { translation: a.translation.lerp(b.translation, k), rotation: a.rotation.slerp(b.rotation, k), scale: a.scale.lerp(b.scale, k) }
}

/// From `b` to `c` it did not move, it was put there: much more than from `a` to `b`, the step before. Half a meter in a step
/// (108 km/h) or 45 degrees are never a jump after a step that moved too.
fn jumped(a: &Transform, b: &Transform, c: &Transform) -> bool {
    const MUCH: f32 = 4.0;
    let (was, is) = (a.translation.distance(b.translation), b.translation.distance(c.translation));
    let (turned, turns) = (a.rotation.angle_between(b.rotation), b.rotation.angle_between(c.rotation));
    is > (was * MUCH).max(0.5) || turns > (turned * MUCH).max(std::f32::consts::FRAC_PI_4)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    fn thing() -> Obj { Obj { def: Def::from(serde_json::from_value::<core::GameObject>(serde_json::json!({"id": "x"})).unwrap()) } }

    #[derive(Resource)]
    struct Place(fn(u32) -> f32, u32);
    /// An object that each step puts at `x(step)`, and the place on the screen in each frame, with these times from frame to frame.
    fn play(x: fn(u32) -> f32, on: bool, frames: &[f32]) -> Vec<f32> {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin)).insert_resource(Time::<Fixed>::from_hz(60.0)).insert_resource(Place(x, 0));
        plugin(&mut app);
        app.world_mut().resource_mut::<Glides>().on = Some(on);
        let e = app.world_mut().spawn((Transform::default(), thing())).id();
        app.add_systems(FixedUpdate, move |mut p: ResMut<Place>, mut q: Query<&mut Transform>| { p.1 += 1; let v = (p.0)(p.1); q.get_mut(e).unwrap().translation.x = v; });
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        app.update();
        frames.iter().map(|ms| {
            app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(ms / 1000.0)));
            app.update();
            app.world().get::<Transform>(e).unwrap().translation.x
        }).collect()
    }
    /// How far from an even movement the picture is, at 6 meters per second: the worst frame, in parts of what it should have moved.
    fn uneven(on: bool, frames: &[f32]) -> f32 {
        let x = play(|n| n as f32 * 0.1, on, frames);
        (10..x.len()).map(|i| ((x[i] - x[i - 1]) / (frames[i] * 0.006) - 1.0).abs()).fold(0.0, f32::max)
    }

    /// 6 meters per second at 40, 45, 50, 90 and 120 frames per second, and with the uneven frames of a phone that cannot keep up.
    #[test]
    fn it_glides_at_any_frame_rate() {
        let same = |ms: f32| vec![ms; 200];
        let phone: Vec<f32> = (0..200).map(|i| [17.0, 31.0, 14.0, 21.0, 36.0, 48.0][i % 6]).collect();
        for (name, frames) in [("40", same(25.0)), ("45", same(22.2)), ("50", same(20.0)), ("90", same(11.1)), ("120", same(8.33)), ("phone", phone)] {
            let (before, after) = (uneven(false, &frames), uneven(true, &frames));
            eprintln!("{name}: the worst frame is {:.0}% off without, {:.1}% with", before * 100.0, after * 100.0);
            assert!(before > 0.15 && after < 0.01, "{name}: {before} {after}");
        }
    }

    /// The rules always find the real place, and a jump shows at once, never in the middle.
    #[test]
    fn a_jump_is_not_a_movement() {
        // Walks, and every 20 steps goes back to the start.
        let x = play(|n| (n % 20) as f32 * 0.1, true, &[11.1; 200]);
        let mut backs = 0;
        for w in x.windows(2) { if w[1] < w[0] { backs += 1; assert!(w[0] > 1.79 && w[1] < 0.11, "{w:?}"); } }
        assert!(backs >= 5, "{backs}");
        // Put somewhere once, after a rest.
        let x = play(|n| if n < 30 { 0.0 } else { 3.0 }, true, &[11.1; 100]);
        assert!(x.iter().all(|v| *v == 0.0 || *v == 3.0) && x.last() == Some(&3.0), "{x:?}");
    }

    /// Who another system moves between the steps stays where it was put, and a still object leaves the list.
    #[test]
    fn it_leaves_the_others_alone() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin)).insert_resource(Time::<Fixed>::from_hz(60.0)).insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(10)));
        plugin(&mut app);
        app.world_mut().resource_mut::<Glides>().on = Some(true);
        let mut new = || app.world_mut().spawn((Transform::default(), thing())).id();
        let (rig, step) = (new(), new());
        #[derive(Resource, Default)]
        struct N(u32);
        app.init_resource::<N>().add_systems(PostUpdate, move |mut q: Query<&mut Transform>, mut n: ResMut<N>| { n.0 += 1; q.get_mut(rig).unwrap().translation.x = n.0 as f32; })
            .add_systems(FixedUpdate, move |mut q: Query<&mut Transform>, n: Res<N>| if n.0 < 30 { q.get_mut(step).unwrap().translation.x += 0.1; });
        for i in 1..=60u32 {
            app.update();
            assert_eq!(app.world().get::<Transform>(rig).unwrap().translation.x, i as f32);
            assert!(!app.world().resource::<Glides>().list.contains_key(&rig));
            if i == 20 { assert!(app.world().resource::<Glides>().list.contains_key(&step)); }
        }
        assert!(app.world().resource::<Glides>().list.is_empty());
    }

    /// A script walks from where the object is, and something else turns it in every frame: it walks the whole way.
    #[test]
    fn who_only_turns_it_does_not_hold_it() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin)).insert_resource(Time::<Fixed>::from_hz(60.0)).insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(10)));
        plugin(&mut app);
        app.world_mut().resource_mut::<Glides>().on = Some(true);
        let e = app.world_mut().spawn((Transform::default(), thing())).id();
        app.add_systems(PostUpdate, move |mut q: Query<&mut Transform>| q.get_mut(e).unwrap().rotate_y(0.01))
            .add_systems(FixedUpdate, move |mut q: Query<&mut Transform>| q.get_mut(e).unwrap().translation.x += 0.1);
        for _ in 0..301 { app.update(); }
        // 3 seconds at 6 meters per second.
        let x = app.world().get::<Transform>(e).unwrap().translation.x;
        assert!((x - 18.0).abs() < 0.15, "{x}");
    }

    /// What it costs: a map of 3,000 still objects, and 200 on the move.
    #[test]
    fn what_it_costs() {
        for moving in [0usize, 200] {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins).insert_resource(Time::<Fixed>::from_hz(60.0)).insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
            plugin(&mut app);
            app.world_mut().resource_mut::<Glides>().on = Some(true);
            let all: Vec<Entity> = (0..3000).map(|_| app.world_mut().spawn((Transform::default(), thing())).id()).collect();
            let some = all[..moving].to_vec();
            app.add_systems(FixedUpdate, move |mut q: Query<&mut Transform>| for e in &some { q.get_mut(*e).unwrap().translation.x += 0.1; });
            let mut time = |on: bool| {
                app.world_mut().resource_mut::<Glides>().on = Some(on);
                for _ in 0..50 { app.update(); }
                let t = std::time::Instant::now();
                for _ in 0..500 { app.update(); }
                t.elapsed().as_secs_f64() * 1e6 / 500.0
            };
            let (off, on) = (time(false), time(true));
            eprintln!("3,000 objects, {moving} moving: {:.1} us more in each frame", on - off);
        }
    }
}
