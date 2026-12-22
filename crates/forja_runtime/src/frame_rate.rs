//! Frames per second: the most the game draws (`set_max_fps`) and how many it is drawing (`fps`).
//!
//! The game only says the number here. The program that shows the game holds the frames (forja_player): the editor and
//! `forja run` keep their own pace. The steps of the scripts and of the physics stay 60 per second: with fewer frames the game
//! looks less smooth, and never slower.
use crate::*;
use std::time::Duration;

/// The most frames per second that the game asked for. None = the program decides (60 on phones and in exported games).
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaxFps(pub Option<u32>);
/// What `set_max_fps` takes. Below it the game looks stopped, and no phone has a screen above it.
pub const RANGE: std::ops::RangeInclusive<u32> = 10..=240;

/// From the start of a frame to the start of the next one. A bit less than the whole time: the screen holds the rest. With the
/// whole time, a 60 Hz screen would lose the moment now and then, and show half of the frames.
pub fn gap(fps: u32) -> Duration { Duration::from_secs_f64(0.93 / fps.max(1) as f64) }

/// Twice per second, how many frames were drawn per second since the last time.
fn count(time: Res<Time<Real>>, scripts: Res<script::Scripts>, mut n: Local<(u32, f32)>) {
    n.0 += 1;
    n.1 += time.delta_secs();
    if n.1 < 0.5 { return; }
    scripts.shared.lock().unwrap().fps = n.0 as f32 / n.1;
    *n = (0, 0.0);
}

pub fn plugin(app: &mut App) { app.init_resource::<MaxFps>().add_systems(Last, count.run_if(running)); }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gap_is_a_bit_less_than_the_frame() {
        assert_eq!(gap(60).as_micros(), 15_500);
        assert_eq!(gap(30).as_micros(), 31_000);
        assert_eq!(gap(120).as_micros(), 7_750);
    }

    /// 40 ms from one frame to the next are 25 per second. Also what the count costs in each frame.
    #[test]
    fn it_counts_the_frames() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_millis(40))).insert_resource(Flow::Running);
        // Only the numbers that scripts read, without the scripts.
        let mut other = App::new();
        script::plugin(&mut other);
        app.insert_resource(other.world_mut().remove_resource::<script::Scripts>().unwrap());
        plugin(&mut app);
        for _ in 0..30 { app.update(); }
        let fps = app.world().resource::<script::Scripts>().shared.lock().unwrap().fps;
        assert!((fps - 25.0).abs() < 0.1, "{fps}");
        app.insert_resource(Time::<Real>::default());
        let mut each = IntoSystem::into_system(count);
        each.initialize(app.world_mut());
        let t = bevy::platform::time::Instant::now();
        for _ in 0..100_000 { each.run((), app.world_mut()).unwrap(); }
        let ns = t.elapsed().as_nanos() as f64 / 100_000.0;
        eprintln!("frames per second, count in each frame: {ns:.0} ns");
        assert!(ns < 5_000.0, "{ns} ns");
    }
}
