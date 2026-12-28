//! A steady clock for the frames of a game on a screen.
//!
//! The screen shows the frames in even times, but the processor starts them a bit early or late: with a perfect 60 frames per
//! second the clock says 14, 19, 15, 18 ms, and what moves goes that much more or less in each frame. Here the frame moves the
//! game by the usual time of the last frames, and the clock of the game follows the real one little by little.
//!
//! - A frame close to the usual one (`CLOSE`) counts as the usual one, plus a small part of what the two clocks differ (`PULL`).
//! - Any other is what it was: a hitch, a dropped frame, another pace. The two clocks are the same again right there.
//!
//! The clocks never differ by more than a part of a frame, so timers, music and the network see no change. Only the program that
//! shows the game uses it (forja_player): `forja run` and the tests have a clock of their own.
use bevy::{platform::time::Instant, prelude::*, time::{TimeSystems, TimeUpdateStrategy}};
use std::time::Duration;

/// How many frames say which one is the usual.
const LAST: usize = 9;
/// How far from the usual a frame can be, in parts of it. A dropped frame is a whole one away.
const CLOSE: f32 = 0.4;
/// How much of the difference between the clocks goes away in each frame, and the most that it changes a frame, in parts of it.
const PULL: f32 = 0.1;
const MOST: f32 = 0.05;

/// The decision. Only numbers, in ms.
#[derive(Default)]
struct Even { last: [f32; LAST], n: usize, behind: f32 }
impl Even {
    /// One more frame: how long the clock says it took, and how long it is for the game.
    fn frame(&mut self, ms: f32) -> f32 {
        let known = self.n >= LAST;
        let mut all = self.last;
        all.sort_by(f32::total_cmp);
        // The middle one, and then the mean of the ones like it: what one frame was late the next one was early.
        let middle = all[LAST / 2];
        let (sum, n) = all.iter().filter(|x| (*x - middle).abs() <= middle * CLOSE).fold((0.0, 0), |a, x| (a.0 + x, a.1 + 1));
        let usual = sum / n.max(1) as f32;
        self.last[self.n % LAST] = ms;
        self.n += 1;
        self.behind += ms;
        let out = if known && (ms - usual).abs() <= usual * CLOSE && (self.behind - usual).abs() <= usual * CLOSE * 2.0 {
            usual + ((self.behind - usual) * PULL).clamp(-usual * MOST, usual * MOST)
        } else { self.behind.max(0.0) };
        self.behind -= out;
        out
    }
}

/// `real` = the clock in the last frame, `shown` = where the clock of the game was.
#[derive(Resource, Default)]
struct Clock { even: Even, real: Option<Instant>, shown: Option<Instant> }

fn tick(mut c: ResMut<Clock>, mut how: ResMut<TimeUpdateStrategy>) {
    let now = Instant::now();
    let (Some(real), Some(shown)) = (c.real.replace(now), c.shown) else {
        c.shown = Some(now);
        *how = TimeUpdateStrategy::ManualInstant(now);
        return;
    };
    let ms = c.even.frame((now - real).as_secs_f32() * 1000.0);
    let shown = shown + Duration::from_secs_f32(ms / 1000.0);
    c.shown = Some(shown);
    *how = TimeUpdateStrategy::ManualInstant(shown);
}

pub fn plugin(app: &mut App) { app.init_resource::<Clock>().add_systems(First, tick.before(TimeSystems)); }

#[cfg(test)]
mod tests {
    use super::*;

    /// The frames of a screen of `hz`, seen by a processor that is up to `late` ms late: the times for the game, and the worst
    /// difference between two frames in a row, before and after.
    fn play(hz: f32, late: f32, frames: usize) -> (Vec<f32>, f32, f32) {
        let each = 1000.0 / hz;
        let mut seed = 7u32;
        let mut noise = || { seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (seed >> 8) as f32 / 16_777_216.0 * late };
        let at: Vec<f32> = (0..=frames).map(|i| i as f32 * each + noise()).collect();
        let raw: Vec<f32> = at.windows(2).map(|w| w[1] - w[0]).collect();
        let mut e = Even::default();
        let out: Vec<f32> = raw.iter().map(|ms| e.frame(*ms)).collect();
        let worst = |v: &[f32]| v[30..].iter().map(|ms| (ms / each - 1.0).abs()).fold(0.0, f32::max);
        let (before, after) = (worst(&raw), worst(&out));
        assert!((out.iter().sum::<f32>() - raw.iter().sum::<f32>()).abs() < each, "the clocks went apart");
        (out, before, after)
    }

    #[test]
    fn an_even_screen_moves_evenly() {
        for hz in [30.0, 45.0, 60.0, 90.0, 120.0] {
            let (_, before, after) = play(hz, 200.0 / hz, 2000);
            eprintln!("{hz} per second: a frame is up to {:.0}% off by the clock, {:.0}% steady", before * 100.0, after * 100.0);
            assert!(before > 0.15 && after < before / 3.0, "{hz}: {before} {after}");
        }
    }

    /// A hitch and another pace are not hidden: the game is never more than a part of a frame from the clock.
    #[test]
    fn it_never_hides_what_is_real() {
        let mut e = Even::default();
        let (mut real, mut shown) = (0.0f32, 0.0f32);
        for i in 0..600 {
            let ms = match i { 100 => 180.0, 200..300 => 33.3, 300..400 => [16.7, 33.3][i % 2], 400..500 => 22.0, 500 => 0.0, _ => 16.7 };
            let out = e.frame(ms);
            assert!(out >= 0.0);
            (real, shown) = (real + ms, shown + out);
            assert!((real - shown).abs() < 16.7, "frame {i}: {real} {shown}");
            if i == 100 { assert!(out > 150.0); }
        }
        assert!((real - shown).abs() < 1.0, "{real} {shown}");
    }

    /// In a game: the clock of the rules follows the real one.
    #[test]
    fn the_game_follows_the_clock() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, plugin));
        app.update();
        let t = std::time::Instant::now();
        for _ in 0..40 { std::thread::sleep(Duration::from_millis(5)); app.update(); }
        let (real, game) = (t.elapsed().as_secs_f32(), app.world().resource::<Time<Real>>().elapsed_secs());
        assert!((real - game).abs() < 0.02, "{real} {game}");
    }
}
