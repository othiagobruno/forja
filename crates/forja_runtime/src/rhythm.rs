//! The rhythm of the frames on a phone: each picture stays on the screen for the same time as the one before.
//!
//! A screen only changes the picture at its own beat. 60 pictures per second on a screen of 90 Hz are shown for 22, 11, 22, 11 ms,
//! and a phone that reaches 43 on a screen of 60 Hz shows them for 17, 33, 17, 33: both look like the game is stuttering, however
//! light it is. So, on Android:
//!
//! - The screen goes to the beat that fits the limit of the game (`pick`): 60 Hz for 60 frames, on a phone of 90, 120 or 144.
//! - When the phone cannot reach the limit, and a smaller picture (auto_scale.rs) does not help any more, the game goes to the
//!   next even number that it does reach (`steady`): 45, 40 or 30, whatever the beats of this screen give. The steps of the game stay
//!   60 per second: it is never slower.
//! - Now and then it tries the whole limit again, only when the processor has the time for it. When that is too much it goes
//!   back, and the next try takes twice as long.
//!
//! The program that shows the game turns it on, and holds the frames with `Rhythm::wait` (forja_player).
use crate::*;
use bevy::platform::time::Instant;
use std::{sync::Mutex, time::Duration};

/// What the phone says about its screen (forja_player): the beats it can take with this size, and the one of now. In Hz.
static SCREEN: Mutex<(Vec<f32>, f32)> = Mutex::new((vec![], 0.0));
pub fn set_screen(rates: &[f32], now: f32) {
    let ok = |hz: &f32| (20.0..=500.0).contains(hz);
    let mut all: Vec<f32> = rates.iter().copied().filter(ok).collect();
    all.sort_by(f32::total_cmp);
    all.dedup_by(|a, b| (*a - *b).abs() < 0.5);
    *SCREEN.lock().unwrap() = (all, if ok(&now) { now } else { 0.0 });
}

/// How many beats each picture stays, for up to `most` pictures per second. None = it only fits far below that.
fn beats(hz: f32, most: f32) -> Option<u32> {
    let n = (hz / most - 0.04).ceil().max(1.0);
    (hz / n >= most * 0.9).then_some(n as u32)
}
/// The beat for up to `most` pictures per second: the slowest one that fits spends less battery.
fn pick(rates: &[f32], most: f32) -> Option<f32> { rates.iter().copied().find(|hz| beats(*hz, most).is_some()) }
/// The fewest pictures per second that it goes to by itself.
const LEAST: f32 = 19.5;
/// The even rhythm for a phone that reaches `fps`: the pictures per second, and the beat. None = staying as it is looks better.
fn steady(rates: &[f32], fps: f32, most: f32) -> Option<(f32, f32)> {
    if fps >= most * 0.92 { return None; }
    let mut best: Option<(f32, f32)> = None;
    for hz in rates {
        for n in 1..=8 {
            let s = hz / n as f32;
            if s > fps * 0.98 || s < LEAST || best.is_some_and(|b| s <= b.0 + 0.5) { continue; }
            best = Some((s, *hz));
        }
    }
    // A bit fewer and even is better than uneven. Many fewer only pays when the game is far from the limit anyway.
    best.filter(|(s, _)| *s >= fps * 0.8 || (fps < most / 1.35 && *s >= 29.0))
}

/// What is not measured: the first moments of a scene, and the frames after a change, in ms.
const OPENING: f32 = 3000.0;
const CHANGING: f32 = 500.0;
/// Slow seconds in a row before an even rhythm.
const SLOW: u32 = 4;
/// Seconds in an even rhythm before trying the whole limit again. It doubles each time it goes wrong, up to `LONG`.
const CALM: f32 = 20.0;
const LONG: f32 = 320.0;

/// The decision. Only numbers: no clock and no screen.
#[derive(Debug)]
struct Hold {
    /// Pictures per second, and the beat of the screen.
    at: Option<(f32, f32)>,
    /// The second being measured: how long each frame took, and how long the game worked in all of them, in ms.
    frames: Vec<f32>,
    busy: f32,
    skip: f32,
    slow: u32,
    calm: f32,
    patience: f32,
    /// Seconds since it went back to the whole limit.
    tried: Option<f32>,
}
impl Default for Hold { fn default() -> Self { Self { at: None, frames: vec![], busy: 0.0, skip: OPENING, slow: 0, calm: 0.0, patience: CALM, tried: None } } }
impl Hold {
    fn again(&mut self, ms: f32) { self.frames.clear(); (self.busy, self.skip) = (0.0, self.skip.max(ms)); }
    fn go(&mut self, at: Option<(f32, f32)>) { (self.at, self.slow, self.calm) = (at, 0, 0.0); self.again(CHANGING); }
    /// One more frame: how long it took, and how much of that the game worked, in ms. `done` = a smaller picture does not help.
    fn frame(&mut self, ms: f32, busy: f32, most: f32, rates: &[f32], done: bool) {
        if self.skip > 0.0 { self.skip -= ms; return; }
        self.frames.push(ms);
        self.busy += busy;
        let total: f32 = self.frames.iter().sum();
        if total < 1000.0 || self.frames.len() < 10 { return; }
        // A hitch is not a slow game: the longest frames stay out.
        self.frames.sort_by(f32::total_cmp);
        let n = self.frames.len() * 9 / 10;
        let (fps, busy) = (1000.0 * n as f32 / self.frames[..n].iter().sum::<f32>(), self.busy / self.frames.len() as f32);
        self.again(0.0);
        self.second(fps, busy, total / 1000.0, most, rates, done);
    }
    fn second(&mut self, fps: f32, busy: f32, took: f32, most: f32, rates: &[f32], done: bool) {
        if let Some(t) = &mut self.tried { *t += took; }
        let Some((s, _)) = self.at else {
            let Some(to) = steady(rates, fps, most).filter(|_| done) else { self.slow = 0; return };
            self.slow += 1;
            // Right after a try, one second is enough to know.
            let failed = self.tried.is_some_and(|t| t < 5.0);
            if self.slow < SLOW && !failed { return; }
            if let Some(t) = self.tried.take() { self.patience = if t < 60.0 { (self.patience * 2.0).min(LONG) } else { CALM }; }
            return self.go(Some(to));
        };
        // Not even this one: a lower one, or none.
        if fps < s * 0.93 {
            self.slow += 1;
            if self.slow >= SLOW { self.go(steady(rates, fps, most)); }
            return;
        }
        self.slow = 0;
        self.calm += took;
        if self.calm >= self.patience && busy < 900.0 / most { self.tried = Some(0.0); self.go(None); }
    }
}

#[derive(Resource, Default)]
pub struct Rhythm {
    /// The program that shows the game turns it on, on phones.
    pub on: bool,
    /// The limit of that program, when the game asks for none. None = no limit.
    pub own: Option<u32>,
    hold: Hold,
    /// The start of this frame, and how long the last one worked.
    start: Option<Instant>,
    busy: f32,
    /// When the next frame starts, in a rhythm of more than one beat.
    next: Option<Instant>,
    /// The beat asked for.
    asked: f32,
}
impl Rhythm {
    pub fn new(on: bool, own: Option<u32>) -> Self { Self { on, own, ..default() } }
    /// In an even rhythm below the limit now.
    pub fn held(&self) -> bool { self.hold.at.is_some() }
    /// How long to wait at the end of a frame that started at `start`.
    pub fn wait(&mut self, asked: MaxFps, start: Instant) -> Duration {
        let now = Instant::now();
        let Some(most) = asked.0.or(self.own) else { return Duration::ZERO };
        let (fps, hz) = (self.hold.at.map_or(most as f32, |h| h.0), SCREEN.lock().unwrap().1);
        // One picture in each beat: the screen itself holds it. A computer does not say its beat.
        let n = if hz > 0.0 { beats(hz, fps) } else if fps <= 30.0 { Some(2) } else { None };
        let Some(n) = n.filter(|n| *n > 1) else {
            self.next = None;
            return frame_rate::gap(fps.round() as u32).saturating_sub(now - start);
        };
        // More than one: the screen would show it at the first one. The game counts them, from a clock that does not add up delays.
        let each = Duration::from_secs_f32(if hz > 0.0 { n as f32 / hz } else { 1.0 / fps });
        let next = self.next.map_or(start + each, |t| t + each);
        let next = if next + each < now { now } else { next };
        self.next = Some(next);
        next.saturating_duration_since(now)
    }
}

use frame_rate::MaxFps;

fn tend(mut r: ResMut<Rhythm>, max: Res<MaxFps>, flow: Res<Flow>, idle: Option<Res<idle::Idle>>, scale: Option<Res<auto_scale::Follow>>) {
    if !r.on { return; }
    let r = &mut *r;
    let now = Instant::now();
    let ms = r.start.replace(now).map_or(0.0, |l| (now - l).as_secs_f32() * 1000.0);
    let busy = std::mem::take(&mut r.busy);
    let (rates, _) = SCREEN.lock().unwrap().clone();
    let Some(most) = max.0.or(r.own).map(|n| n as f32) else { return };
    if rates.is_empty() { return; }
    if !matches!(*flow, Flow::Running) { r.hold.again(OPENING); }
    else if idle.is_some_and(|i| i.resting) { r.hold.again(CHANGING); }
    else {
        // The game asked for less than the rhythm it is in.
        if r.hold.at.is_some_and(|h| h.0 >= most * 0.92) { r.hold.go(None); }
        r.hold.frame(ms, busy, most, &rates, scale.is_none_or(|s| s.no_more()));
    }
    let want = r.hold.at.map(|h| h.1).or_else(|| pick(&rates, most)).unwrap_or(0.0);
    if want != r.asked { r.asked = want; device::screen_rate(want); }
}
/// After the rules of the frame, before the program holds it.
fn worked(mut r: ResMut<Rhythm>) { if let Some(s) = r.start.filter(|_| r.on) { r.busy = s.elapsed().as_secs_f32() * 1000.0; } }

pub fn plugin(app: &mut App) { app.init_resource::<Rhythm>().add_systems(First, tend).add_systems(PostUpdate, worked); }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_screen_takes_the_beat_of_the_game() {
        assert_eq!(pick(&[60.0, 90.0], 60.0), Some(60.0));
        assert_eq!(pick(&[60.0, 90.0, 120.0], 120.0), Some(120.0));
        assert_eq!(pick(&[59.94, 119.88], 60.0), Some(59.94));
        assert_eq!(pick(&[60.0, 120.0], 30.0), Some(60.0));
        // Only 90: nothing even is close to 60, and it stays as it was. Only 120: two beats each.
        assert_eq!(pick(&[90.0], 60.0), None);
        assert_eq!((pick(&[120.0], 60.0), beats(120.0, 60.0)), (Some(120.0), Some(2)));
    }

    #[test]
    fn a_slow_phone_gets_an_even_rhythm() {
        let to = |rates: &[f32], fps: f32| steady(rates, fps, 60.0).map(|s| (s.0.round(), s.1));
        for (fps, only60, with90, with120) in [
            (59.0, None, None, None),
            (52.0, None, Some((45.0, 90.0)), None),
            (47.0, None, Some((45.0, 90.0)), Some((40.0, 120.0))),
            (43.0, Some((30.0, 60.0)), Some((30.0, 60.0)), Some((40.0, 120.0))),
            (33.0, Some((30.0, 60.0)), Some((30.0, 60.0)), Some((30.0, 60.0))),
            (28.0, None, Some((23.0, 90.0)), Some((24.0, 120.0))),
        ] {
            assert_eq!(to(&[60.0], fps), only60, "{fps}");
            assert_eq!(to(&[60.0, 90.0], fps), with90, "{fps}");
            assert_eq!(to(&[60.0, 120.0], fps), with120, "{fps}");
        }
    }

    /// Plays so many seconds with frames that take `work(second)` ms. Gives the pictures per second after each change.
    fn play(h: &mut Hold, seconds: f32, rates: &[f32], work: impl Fn(f32) -> f32) -> Vec<f32> {
        let (mut t, mut out) = (0.0, vec![]);
        while t < seconds {
            let was = h.at;
            let ms = work(t).max(1000.0 / h.at.map_or(60.0, |a| a.0));
            h.frame(ms, work(t), 60.0, rates, true);
            if h.at != was { out.push(h.at.map_or(60.0, |a| a.0.round())); }
            t += ms / 1000.0;
        }
        out
    }

    #[test]
    fn it_tries_the_whole_limit_more_and_more_rarely() {
        // The graphics card is the slow one: the processor says it could, and only a try tells. 20, 40, 80, 160, 320 s.
        let mut h = Hold::default();
        let (mut t, mut tries) = (0.0f32, 0);
        while t < 1200.0 {
            let was = h.at;
            let ms = 24.0f32.max(1000.0 / h.at.map_or(60.0, |a| a.0));
            h.frame(ms, 8.0, 60.0, &[60.0], true);
            if was.is_some() && h.at.is_none() { tries += 1; }
            t += ms / 1000.0;
        }
        assert!((3..=7).contains(&tries) && h.at.is_some(), "{tries}");
        // The processor is the slow one: it knows, and does not try.
        assert_eq!(play(&mut Hold::default(), 1200.0, &[60.0], |_| 24.0), [30.0]);
    }

    #[test]
    fn it_comes_back_when_the_phone_can() {
        let mut h = Hold::default();
        assert_eq!(play(&mut h, 300.0, &[60.0], |t| if t < 60.0 { 25.0 } else { 10.0 }), [30.0, 60.0]);
        // A few slow seconds change nothing.
        assert!(play(&mut Hold::default(), 100.0, &[60.0], |t| if (50.0..52.0).contains(&t) { 30.0 } else { 10.0 }).is_empty());
    }

    /// While a smaller picture still helps, the rhythm waits for it.
    #[test]
    fn a_smaller_picture_comes_first() {
        let mut h = Hold::default();
        for _ in 0..3000 { h.frame(25.0, 8.0, 60.0, &[60.0], false); }
        assert!(h.at.is_none());
    }

    /// 30 per second in a screen of 60: with the gap of before (31 ms), a picture stayed one beat instead of two now and then.
    #[test]
    fn two_beats_are_two_beats() {
        let mut r = Rhythm { on: true, own: Some(30), ..default() };
        let t = Instant::now();
        let mut start = t;
        for _ in 0..30 { let w = r.wait(MaxFps(None), start); std::thread::sleep(w); start = Instant::now(); }
        let each = t.elapsed().as_secs_f32() / 30.0;
        assert!((each - 1.0 / 30.0).abs() < 0.001, "{each}");
    }
}
