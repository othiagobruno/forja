//! The 3D resolution that goes down by itself when the graphics card cannot keep 60 frames per second, and comes back when it
//! can: `visual.render_scale_min` on the camera, and `PHONE` on a phone when the camera says nothing. `render_scale.rs` draws
//! smaller; here is only when.
//!
//! How:
//! - Once per second it looks at how long the frames took, and at how much of that the game spent waiting for the graphics
//!   card. No timer inside the card: many phones do not have one, or it is wrong.
//! - Two slow seconds with the card behind: one step down in `STEPS`, or two. When that does not help, the card was not the
//!   reason (a phone that saves battery at 30 frames, a screen of 50 Hz): it goes back, and the next try comes much later.
//! - The goal is 60 frames per second, or fewer when the game asks for fewer (`set_max_fps`).
//! - A good while without a slow second: one step up. When that is too much it goes down again, and the next try takes twice as
//!   long.
//! - Each change makes the images of the 3D again: so there are few steps and few changes, and the next scene starts where this
//!   one stopped.
//!
//! LEVE: with `render_scale_min` 1, or empty on a computer, the decision does not run.
use crate::*;
use bevy::{platform::time::Instant, render::{Render, RenderApp, RenderSystems, view::{ExtractedWindow, create_surfaces, prepare_windows}}};
use std::{sync::{Arc, atomic::{AtomicU32, Ordering::Relaxed}}, time::Duration};

/// On a camera that follows the graphics card: its scale goes from `most` down to `least`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Between { pub least: f32, pub most: f32 }
impl Between {
    fn at(&self, step: usize) -> f32 { (self.most * STEPS[step]).max(self.least) }
    /// The step that reaches `least`.
    fn bottom(&self) -> usize { STEPS.iter().position(|s| self.most * s <= self.least).unwrap_or(STEPS.len() - 1) }
}

/// How low a phone goes when the camera does not say: 36% of the pixels.
pub const PHONE: f32 = 0.6;

/// Where it can stop, as parts of `most`.
const STEPS: [f32; 9] = [1.0, 0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.25];
/// One frame at 60 per second, in ms: the goal, or a longer one when the game asks for fewer frames (set_max_fps). From `SLOW`
/// goals on the game is slow, and from `MUCH` on one step is not enough.
const FRAME: f32 = 1000.0 / 60.0;
const SLOW: f32 = 1.05;
const MUCH: f32 = 1.35;
/// What is not measured: the first moments of a scene, and the frames right after a change, in ms.
const OPENING: f32 = 2000.0;
const CHANGING: f32 = 300.0;
/// How long without a slow second before a step up, and before another try when going down did not help. Both double each time
/// it goes wrong, up to `LONG`. In seconds.
const CALM: f32 = 10.0;
const PAUSE: f32 = 20.0;
const LONG: f32 = 300.0;

/// The decision. Only numbers: no clock and no graphics card.
#[derive(Debug)]
struct Pace {
    /// How long a frame may take, in ms.
    goal: f32,
    /// Place in `STEPS`.
    step: usize,
    /// The second being measured: how long each frame took, and the wait for the card in all of them, in ms.
    frames: Vec<f32>,
    wait: f32,
    skip: f32,
    /// Slow seconds in a row.
    slow: u32,
    calm: f32,
    patience: f32,
    /// Seconds since the last step up.
    raised: Option<f32>,
    /// Where it was and how long a frame took when it started to go down.
    before: Option<(usize, f32)>,
    rest: f32,
    pause: f32,
    /// In the last second, a smaller picture had nothing more to give.
    done: bool,
}
impl Default for Pace {
    fn default() -> Self { Self { goal: FRAME, step: 0, frames: vec![], wait: 0.0, skip: OPENING, slow: 0, calm: 0.0, patience: CALM, raised: None, before: None, rest: 0.0, pause: PAUSE, done: false } }
}
impl Pace {
    /// A scene is opening. Only the step stays: this one can be lighter.
    fn open(&mut self) { *self = Self { goal: self.goal, step: self.step, frames: std::mem::take(&mut self.frames), ..default() }; self.frames.clear(); }
    /// The game asked for another number of frames per second. Above 60 the picture is not made worse to get there.
    fn aim(&mut self, max: Option<u32>) {
        let goal = max.map_or(FRAME, |n| 1000.0 / n.clamp(1, 60) as f32);
        if goal != self.goal { self.goal = goal; self.before = None; self.again(CHANGING); }
    }
    /// Starts measuring again, after these `ms`.
    fn again(&mut self, ms: f32) { self.frames.clear(); (self.wait, self.skip) = (0.0, self.skip.max(ms)); }
    fn go(&mut self, step: usize) -> bool {
        if step == self.step { return false; }
        (self.step, self.calm) = (step, 0.0);
        self.again(CHANGING);
        true
    }
    /// One more frame: how long it took and how much of that was the wait for the card, in ms. `bottom` = the last step this
    /// camera can go to. True = the step changed.
    fn frame(&mut self, ms: f32, wait: f32, bottom: usize) -> bool {
        if self.step > bottom { return self.go(bottom); }
        if self.skip > 0.0 { self.skip -= ms; return false; }
        self.frames.push(ms);
        self.wait += wait;
        let total: f32 = self.frames.iter().sum();
        if total < 1000.0 || self.frames.len() < 10 { return false; }
        // A hitch (a file, a new shader) is not a slow game: the longest frames stay out.
        self.frames.sort_by(f32::total_cmp);
        let n = self.frames.len() * 9 / 10;
        let usual = self.frames[..n].iter().sum::<f32>() / n as f32;
        // On the Web the browser waits for the card, and not the game.
        let card = cfg!(target_arch = "wasm32") || self.wait > total * 0.08;
        self.again(0.0);
        self.second(usual, card, total / 1000.0, bottom)
    }
    /// One more second: how long its frames usually took, whether the game waited for the card, and how long it really was.
    fn second(&mut self, ms: f32, card: bool, took: f32, bottom: usize) -> bool {
        self.rest = (self.rest - took).max(0.0);
        if let Some(r) = &mut self.raised { *r += took; }
        if ms <= self.goal * SLOW {
            (self.slow, self.before) = (0, None);
            self.calm += took;
            if self.step == 0 || self.calm < self.patience { return false; }
            self.raised = Some(0.0);
            return self.go(self.step - 1);
        }
        self.calm = 0.0;
        self.slow += 1;
        self.done = !card || self.rest > 0.0 || self.step >= bottom;
        if let Some(r) = self.raised.take() {
            self.patience = if r < 60.0 { (self.patience * 2.0).min(LONG) } else { CALM };
            // The first second after a step up: it was too much.
            if r <= took { return self.go((self.step + 1).min(bottom)); }
        }
        if let Some((start, was)) = self.before && (self.step >= start + 2 || self.step >= bottom) {
            self.before = None;
            if ms > was * 0.95 {
                (self.rest, self.pause, self.slow) = (self.pause, (self.pause * 2.0).min(LONG), 0);
                return self.go(start);
            }
        }
        if !card || self.rest > 0.0 || self.step >= bottom || self.slow < 2 { return false; }
        self.before.get_or_insert((self.step, ms));
        self.go((self.step + if ms > self.goal * MUCH { 2 } else { 1 }).min(bottom))
    }
}

/// Follows the graphics card on this device. The step it found goes on to the next scene.
#[derive(Resource)]
pub struct Follow {
    /// Off in `forja run`: its pictures are the same on every computer. FORJA_AUTO_SCALE=1 turns it on, to measure.
    pub on: bool,
    /// The lowest scale of a camera that does not say its own. None = it never changes by itself, as on a computer.
    pub usual: Option<f32>,
    /// For tests, a made-up card: how long a frame takes at this scale and how much of it is the wait, in ms.
    pub card: Option<fn(f32) -> (f32, f32)>,
    pace: Pace,
    last: Option<Instant>,
    wait: Wait,
}
impl Default for Follow { fn default() -> Self { Self { on: true, usual: cfg!(any(target_os = "android", target_os = "ios")).then_some(PHONE), card: None, pace: Pace::default(), last: None, wait: Wait::default() } } }

impl Follow {
    /// The game is slow and a smaller picture does not help, or cannot get smaller (rhythm.rs).
    pub(crate) fn no_more(&self) -> bool { !self.on || self.last.is_none() || self.pace.done }
}

/// Time the game waited for the graphics card, in microseconds: the thread that draws adds to it, and `tend` takes it.
#[derive(Resource, Clone, Default)]
pub(crate) struct Wait(Arc<AtomicU32>);
impl Wait {
    pub(crate) fn add(&self, t: Duration) { self.0.fetch_add(t.as_micros() as u32, Relaxed); }
    fn take(&self) -> f32 { self.0.swap(0, Relaxed) as f32 / 1000.0 }
}
pub fn plugin(app: &mut App) {
    let follow = Follow::default();
    let wait = follow.wait.clone();
    app.insert_resource(follow).add_systems(First, tend.run_if(any_with_component::<Between>));
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    // With the card behind, the next image of the window only comes when it finishes one.
    render.insert_resource(wait).add_systems(Render, next_image.in_set(RenderSystems::PrepareViews).after(create_surfaces).before(prepare_windows));
}

/// Waits for the next image of the window in the thread that draws: Bevy runs a system that asks for the whole world there. Any
/// other system may go to the thread of the game, which takes whatever is in the line while it waits for a part of its own
/// work, and then the whole game would stand still until the screen has an image to give.
fn next_image(world: &mut World, windows: &mut QueryState<&ExtractedWindow>) {
    // Bevy's own turn, right after this one, finds the image there. Not with a new size: then it has to give the old one back first.
    if windows.iter(world).any(|w| w.size_changed || w.present_mode_changed) { return; }
    let start = Instant::now();
    if world.run_system_cached(prepare_windows).is_ok() { world.resource::<Wait>().add(start.elapsed()); }
}

/// The scale of a camera that follows the card, as things are now.
pub(crate) fn now(world: &World, b: &Between) -> f32 { world.get_resource::<Follow>().filter(|f| f.on).map_or(b.most, |f| b.at(f.pace.step)) }

#[allow(clippy::too_many_arguments)] // a system of Bevy
fn tend(mut f: ResMut<Follow>, cams: Query<(Entity, &Between, &Camera)>, flow: Option<Res<Flow>>, edit: Option<Res<EditMode>>, idle: Option<Res<idle::Idle>>, max: Option<Res<frame_rate::MaxFps>>, rhythm: Option<Res<rhythm::Rhythm>>, mut cmds: Commands) {
    let Some(b) = cams.iter().find(|c| c.2.is_active).map(|c| *c.1).filter(|_| f.on) else { return };
    let (clock, waited) = (Instant::now(), f.wait.take());
    let ms = f.last.replace(clock).map_or(0.0, |l| (clock - l).as_secs_f32() * 1000.0);
    if edit.is_some() || !flow.is_some_and(|f| matches!(*f, Flow::Running)) { f.pace.open(); return; }
    // Nothing moves, and the game only draws now and then.
    if idle.is_some_and(|i| i.resting) { f.pace.again(CHANGING); return; }
    // In a rhythm of fewer frames (rhythm.rs) it stays as small as it is: the phone rests, and can come back to the whole one.
    if rhythm.is_some_and(|r| r.held()) { f.pace.again(CHANGING); return; }
    f.pace.aim(max.and_then(|m| m.0));
    let (ms, waited) = f.card.map_or((ms, waited), |card| card(b.at(f.pace.step)));
    if !f.pace.frame(ms, waited, b.bottom()) { return; }
    for (e, b, _) in &cams {
        let scale = b.at(f.pace.step);
        cmds.queue(move |w: &mut World| render_scale::put(w, e, scale));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `next_image` and `forja run` (auto.rs) trust this: a system that asks for the whole world never leaves the thread that runs
    /// its group, while the others go to whoever is free.
    #[test]
    fn who_waits_stays_in_its_own_thread() {
        use bevy::ecs::schedule::MultiThreadedExecutor;
        #[derive(Resource, Default)]
        struct Seen([Option<std::thread::ThreadId>; 2]);
        let here = || Some(std::thread::current().id());
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).init_resource::<Seen>().edit_schedule(Last, |s| { s.set_executor(MultiThreadedExecutor::new()); });
        app.add_systems(Last, (move |w: &mut World| w.resource_mut::<Seen>().0[0] = here(), move |mut s: ResMut<Seen>| s.0[1] = here()).chain());
        for _ in 0..50 {
            app.update();
            let [whole, other] = app.world().resource::<Seen>().0;
            assert_eq!(whole, here());
            assert_ne!(other, here(), "the group does not share its systems any more: nothing here is needed");
        }
    }

    /// Plays so many seconds. `processor` and `card(seconds, scale)` = what a frame costs each one, in ms; no frame is shorter
    /// than `least`. Gives the scale after each change.
    fn play(p: &mut Pace, seconds: f32, processor: f32, least: f32, card: impl Fn(f32, f32) -> f32) -> Vec<f32> {
        let (b, mut t, mut out) = (Between { least: 0.5, most: 1.0 }, 0.0, vec![]);
        while t < seconds {
            let ms = card(t, b.at(p.step)).max(processor).max(least);
            if p.frame(ms, ms - processor, b.bottom()) { out.push(b.at(p.step)); }
            t += ms / 1000.0;
        }
        out
    }

    /// 28 ms at full size: in some seconds it finds the largest step that keeps 60 frames, and then it tries more and more rarely.
    #[test]
    fn a_slow_card_finds_its_size() {
        let card = |_: f32, s: f32| 6.0 + 22.0 * s * s;
        let mut p = Pace::default();
        assert_eq!(play(&mut p, 9.0, 6.0, FRAME, card), [0.8, 0.7]);
        let tries = play(&mut p, 600.0, 6.0, FRAME, card);
        assert!(tries.len() <= 12 && p.step == 3, "{tries:?}");
        // Much slower: the lowest the camera allows, and it stays there.
        let mut p = Pace::default();
        assert_eq!(play(&mut p, 300.0, 6.0, FRAME, |_, s| 8.0 + 52.0 * s * s), [0.8, 0.6, 0.5]);
    }

    /// A slow processor does not get better with fewer pixels: nothing changes. A phone that saves battery at 30 frames looks like
    /// a slow card: a short try, back to the full size, and the next one much later.
    #[test]
    fn it_only_goes_down_when_it_helps() {
        assert!(play(&mut Pace::default(), 600.0, 25.0, FRAME, |_, s| 4.0 + 8.0 * s * s).is_empty());
        let mut p = Pace::default();
        let tries = play(&mut p, 600.0, 6.0, 2.0 * FRAME, |_, s| 3.0 + 6.0 * s * s);
        assert!(tries.len() <= 12 && tries.chunks(2).all(|t| t == [0.8, 1.0]), "{tries:?}");
    }

    /// The game asked for 30 frames per second: 33 ms is on time and the picture stays whole, and only a card that does not reach
    /// 30 makes it smaller. More than 60 does not make the picture worse to get there.
    #[test]
    fn it_follows_the_limit_of_the_game() {
        let mut p = Pace::default();
        p.aim(Some(30));
        assert!(play(&mut p, 600.0, 6.0, 2.0 * FRAME, |_, s| 10.0 + 18.0 * s * s).is_empty());
        assert!(!play(&mut p, 9.0, 6.0, 2.0 * FRAME, |_, s| 10.0 + 40.0 * s * s).is_empty());
        let mut p = Pace::default();
        p.aim(Some(120));
        assert!(p.goal == FRAME && play(&mut p, 600.0, 6.0, FRAME, |_, s| 12.0 * s).is_empty());
    }

    /// The phone gets hot and the card slower: it goes down. It cools: back to the full size.
    #[test]
    fn it_follows_the_card_both_ways() {
        let mut p = Pace::default();
        let card = |t: f32, s: f32| (4.0 + 10.0 * s * s) * if (100.0..200.0).contains(&t) { 1.7 } else { 1.0 };
        let all = play(&mut p, 600.0, 6.0, FRAME, card);
        assert!(all.contains(&0.7) && p.step == 0, "{all:?}");
    }

    #[test]
    fn the_steps_stay_between_the_two_scales() {
        let b = Between { least: 0.5, most: 0.8 };
        assert_eq!((b.at(0), b.at(b.bottom()), b.bottom()), (0.8, 0.5, 4));
        // Another camera, that does not go as low: it goes back to what this one allows.
        let mut p = Pace { step: 5, ..Pace::default() };
        assert!(p.frame(16.0, 0.0, b.bottom()) && p.step == 4);
    }
}
