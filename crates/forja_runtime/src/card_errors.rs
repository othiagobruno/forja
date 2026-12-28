//! What a published game does when the graphics card or its driver refuses something.
//!
//! By itself, Bevy closes the game at the first error of any kind, and says why only in the log of the system, which nobody has:
//! on a phone the game disappeared a few seconds after it opened, with no reason in any report.
//!
//! - An error that leaves the card working (a texture that did not fit, a draw that the driver refused): what it was for is missing
//!   from the picture, and the game goes on. The reason goes to the crash report (`crash.log`), once for each error.
//! - `MOST` of them with less than `CALM` between one and the next: the picture will not come back, and a screen that blinks can hurt.
//!   The game ends.
//! - The card is lost: it can't be started again, because the models and the textures are only there (thrift.rs). The game ends.
//!
//! A phone ends as a crash that has the reason and the name of the card in it, so that Google Play, Crashlytics and Apple show it.
//! `forja run`, the test app and the tests keep the way of Bevy: there an error has to show.
use crate::*;
use bevy::{app::AppExit, platform::time::Instant, render::{error_handler::{ErrorType, RenderError, RenderErrorHandler, RenderErrorPolicy}, renderer::RenderAdapterInfo}};
use std::time::Duration;

/// About half a second of frames that all fail.
const MOST: u32 = 30;
const CALM: Duration = Duration::from_secs(5);
/// Different errors that go to the crash report. The rest would push out what the game itself wrote there.
const TOLD: usize = 4;

#[derive(Resource, Default)]
struct Errors { told: Vec<String>, row: u32, last: Option<Instant> }

impl Errors {
    /// One more, now: does the game end?
    fn ends(&mut self, ty: ErrorType, now: Instant) -> bool {
        if self.last.replace(now).is_none_or(|l| now - l > CALM) { self.row = 0; }
        self.row += 1;
        matches!(ty, ErrorType::DeviceLost) || self.row >= MOST
    }
    fn is_new(&mut self, text: &str) -> bool {
        let new = self.told.len() < TOLD && !self.told.iter().any(|t| t == text);
        if new { self.told.push(text.into()); }
        new
    }
}

/// For the program of a published game, before or after the plugins of Bevy.
pub fn keep_playing(app: &mut App) { app.init_resource::<Errors>().insert_resource(RenderErrorHandler(handle)); }

fn handle(error: &RenderError, world: &mut World, _: &mut World) -> RenderErrorPolicy {
    let text = told(error, world.get_resource::<RenderAdapterInfo>());
    let mut errors = world.get_resource_or_init::<Errors>();
    let (new, ends) = (errors.is_new(&text), errors.ends(error.ty, Instant::now()));
    if !ends {
        if new { script::crash_log(world, &text); }
        return RenderErrorPolicy::Ignore;
    }
    // The player turns this into the crash that Android knows about (android::watched).
    if cfg!(any(target_os = "android", target_os = "ios")) { panic!("{text}"); }
    error!("{text}");
    world.write_message(AppExit::error());
    RenderErrorPolicy::StopRendering
}

/// One line: what happened, and on which card.
fn told(e: &RenderError, card: Option<&RenderAdapterInfo>) -> String {
    let what = match e.ty {
        ErrorType::DeviceLost => "the graphics card stopped",
        ErrorType::OutOfMemory => "the graphics card has no memory left",
        ErrorType::Validation | ErrorType::Internal => "the graphics card refused to draw",
    };
    // The last cause is the one that says the most, and the first ones have the names of what was being drawn.
    let mut why = e.description.split_whitespace().collect::<Vec<_>>().join(" ");
    if why.len() > 400 { why = why.chars().take(400).collect(); }
    let card = card.map_or(String::new(), |c| format!(" [{}, {} {}]", c.name, c.driver, c.driver_info));
    format!("{what}: {why}{card}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error(ty: ErrorType, why: &str) -> RenderError { RenderError { ty, description: why.into(), source: None } }

    #[test]
    fn one_error_does_not_end_the_game_and_many_in_a_row_do() {
        let (mut e, t) = (Errors::default(), Instant::now());
        for n in 0..MOST - 1 { assert!(!e.ends(ErrorType::Validation, t + Duration::from_millis(16) * n), "{n}"); }
        assert!(!e.ends(ErrorType::OutOfMemory, t + CALM * 3), "it was calm for a while: it counts from the start");
        for n in 1..MOST - 1 { assert!(!e.ends(ErrorType::Validation, t + CALM * 3 + Duration::from_millis(16) * n)); }
        assert!(e.ends(ErrorType::Validation, t + CALM * 3 + Duration::from_secs(1)));
        assert!(Errors::default().ends(ErrorType::DeviceLost, t), "nothing draws any more");
    }

    #[test]
    fn the_report_has_each_error_once() {
        let mut e = Errors::default();
        assert!(e.is_new("a") && !e.is_new("a") && e.is_new("b") && e.is_new("c") && e.is_new("d"));
        assert!(!e.is_new("e"), "no more than {TOLD}");
        assert_eq!(told(&error(ErrorType::DeviceLost, "Parent device\n  is lost"), None), "the graphics card stopped: Parent device is lost");
        assert_eq!(told(&error(ErrorType::Validation, &"é ".repeat(900)), None).chars().count(), "the graphics card refused to draw: ".chars().count() + 400);
    }

    /// With a real card: a draw that it refuses, and then the card that goes away.
    #[test]
    fn a_game_goes_on_after_a_refused_draw_and_ends_without_the_card() {
        use bevy::{render::{RenderPlugin, renderer::RenderDevice}, window::ExitCondition, winit::WinitPlugin};
        let mut app = App::new();
        app.add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, ..default() })
            .set(RenderPlugin { synchronous_pipeline_compilation: true, render_creation: thrift::settings().into(), ..default() })
            .disable::<WinitPlugin>().disable::<bevy::log::LogPlugin>().disable::<bevy::audio::AudioPlugin>());
        keep_playing(&mut app);
        app.finish();
        app.cleanup();
        for _ in 0..3 { app.update(); }
        let Some(device) = app.world().get_resource::<RenderDevice>().cloned() else { return };
        let bad = || drop(device.wgpu_device().create_buffer(&bevy::render::render_resource::BufferDescriptor { label: Some("too big"), size: u64::MAX / 2, usage: bevy::render::render_resource::BufferUsages::VERTEX, mapped_at_creation: false }));
        bad();
        for _ in 0..4 { app.update(); }
        assert_eq!(app.should_exit(), None, "one refused draw closed the game");
        assert_eq!(app.world().resource::<Errors>().told.len(), 1);
        for _ in 0..3 { bad(); for _ in 0..4 { app.update(); } }
        assert_eq!((app.should_exit(), app.world().resource::<Errors>().told.len()), (None, 1));
        device.wgpu_device().destroy();
        // The news of it comes with the next question.
        let _ = device.poll(bevy::render::render_resource::PollType::Poll);
        for _ in 0..4 { app.update(); }
        assert_eq!(app.should_exit(), Some(AppExit::error()), "without a card there is nothing to go on with");
        assert!(app.world().resource::<Errors>().told[1].starts_with("the graphics card stopped"));
    }
}
