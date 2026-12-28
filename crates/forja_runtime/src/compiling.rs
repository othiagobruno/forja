//! The first frame that a scene shows has all of it: its warm-up waits for the shaders that are still being made.
//!
//! Bevy makes the version of a shader that a kind of object needs (a pipeline) the first time a camera draws one. On phones,
//! Windows and Linux it makes them in the background, and an object whose version is not ready is not drawn. A scene used to
//! start after its 5 frames of warm-up while its objects were still appearing one by one, the game already playing. Now the
//! warm-up goes on until no version has been in the making for `QUIET` frames, `LONGEST` at most, with the time of the game
//! stopped as before, and there a black cover hides what is drawn meanwhile (black like the camera's `fade_in`, which starts
//! after it). On the Mac and on the web Bevy makes the versions inside the frame, which waits for them, and so it does
//! everywhere when the game asks for it (`forja run` and the tests): there the warm-up keeps its frames and shows what it
//! always showed (`WarmCover` turns the cover on).
//!
//! A game with a launch screen shows it over this cover (opening.rs).
//!
//! What is behind the camera or far away gets its version in the warm-up too (first_look.rs). What a script turns on later gets it
//! when it shows.
use crate::*;
use bevy::platform::time::Instant;
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderPlugin, RenderSystems, view::ExtractedWindow,
    render_resource::{CachedPipelineState, PipelineCache, SpecializedRenderPipelines, TextureFormat}};
use bevy::ui_render::{UiPipeline, UiPipelineKey};
use std::{sync::{Arc, atomic::{AtomicU32, Ordering::Relaxed}}, time::Duration};

/// Frames in a row with no version on the way that end the warm-up. The thread that draws is one frame behind the game.
pub(crate) const QUIET: u8 = 3;
/// The longest a warm-up waits for versions (a slow phone the first time the game opens): then the game starts with what it has.
pub(crate) const LONGEST: Duration = Duration::from_secs(4);
/// Bevy makes the versions in the background here (phones, Windows, Linux).
pub const BACKGROUND: bool = cfg!(not(any(target_os = "macos", target_arch = "wasm32")));

/// A black cover over the screen while a scene warms up. When the game opens it is on where Bevy makes the versions in the
/// background and the game did not ask for them inside the frame (`synchronous_pipeline_compilation`, as `forja run` and the
/// tests do). Insert it before the game opens to choose: the cover's own version is made then.
#[derive(Resource)]
pub struct WarmCover(pub bool);

/// Versions in the making when the frame that the game just made was handed to the thread that draws. Counted only while a
/// scene warms up.
#[derive(Resource, Clone, Default)]
pub(crate) struct OnTheWay(pub(crate) Arc<AtomicU32>);

/// The warm-up of the scene that is opening.
#[derive(Resource)]
pub(crate) struct Warm { since: Instant, quiet: u8, cover: Option<Entity> }

/// The black cover over the screen during a warm-up.
#[derive(Component)]
pub(crate) struct Cover;

pub(crate) struct Compiling;
impl Plugin for Compiling {
    fn build(&self, app: &mut App) { app.init_resource::<OnTheWay>(); }
    fn finish(&self, app: &mut App) {
        let inside = app.get_added_plugins::<RenderPlugin>().first().is_none_or(|p| p.synchronous_pipeline_compilation);
        let cover = app.world_mut().get_resource_or_insert_with(|| WarmCover(BACKGROUND && !inside)).0;
        let way = app.world().resource::<OnTheWay>().clone();
        let Some(r) = app.get_sub_app_mut(RenderApp) else { return };
        r.insert_resource(way).add_systems(ExtractSchedule, count);
        if cover { r.add_systems(Render, cover_ready.in_set(RenderSystems::Queue)); }
    }
}

/// In the extract, where the game waits: pipelines change state only in the render step of the frame before, before it draws.
/// Only versions still being made count: one whose shader can't load (a file with an error) fails at once, and again every
/// few frames, so it never holds the start.
fn count(warm: Extract<Option<Res<Warm>>>, cache: Res<PipelineCache>, way: Res<OnTheWay>) {
    if warm.is_none() { return; }
    let n = cache.pipelines().filter(|p| matches!(&p.state, CachedPipelineState::Creating(t) if !t.is_finished())).count();
    way.0.store(n as u32, Relaxed);
}

/// The version of the cover is made when the game opens, long before a scene: made together with the scene's, it could be
/// ready after some of them, and those objects would show before the cover. A screen box is drawn in the format of the
/// camera's picture (`CameraMainPassTextureFormats`): HDR, the window's, or a picture's.
fn cover_ready(cache: Res<PipelineCache>, ui: Option<Res<UiPipeline>>, made: Option<ResMut<SpecializedRenderPipelines<UiPipeline>>>,
    windows: Query<&ExtractedWindow>, mut done: Local<(bool, Vec<TextureFormat>)>) {
    let (Some(ui), Some(mut made)) = (ui, made) else { return };
    if done.0 { return; }
    // A window of Bgra8UnormSrgb is drawn in Rgba8UnormSrgb (Bevy's `normalize_bgra8`).
    let window: Vec<TextureFormat> = windows.iter().filter_map(|w| w.swap_chain_texture_view_format)
        .map(|f| if f == TextureFormat::Bgra8UnormSrgb { TextureFormat::Rgba8UnormSrgb } else { f }).collect();
    done.0 = !window.is_empty();
    for f in [TextureFormat::Rgba16Float, TextureFormat::Rgba8UnormSrgb].into_iter().chain(window) {
        if done.1.contains(&f) { continue; }
        done.1.push(f);
        made.specialize(&cache, &ui, UiPipelineKey { target_format: f, anti_alias: true });
    }
}

/// A scene was just made: its warm-up starts. The editor's scene, which does not play, has no cover.
pub(crate) fn start(world: &mut World) {
    finish(world);
    world.resource::<OnTheWay>().0.store(0, Relaxed);
    let on = world.get_resource::<WarmCover>().is_some_and(|c| c.0) && !world.contains_resource::<EditMode>();
    let cover = on.then(|| world.spawn((Cover, Name::new("warm-up cover"),
        Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
        BackgroundColor(Color::BLACK), GlobalZIndex(i32::MAX - 1))).id());
    world.insert_resource(Warm { since: Instant::now(), quiet: 0, cover });
}

/// A frame of the warm-up, `left` frames before it may end. True: the scene starts in this frame, and the cover is gone.
pub(crate) fn done(world: &mut World, left: u32) -> bool {
    let busy = world.resource::<OnTheWay>().0.load(Relaxed) > 0;
    let Some(mut w) = world.get_resource_mut::<Warm>() else { return left == 0 };
    w.quiet = if busy { 0 } else { w.quiet.saturating_add(1) };
    if left > 0 || (w.quiet < QUIET && w.since.elapsed() < LONGEST) { return false; }
    finish(world);
    true
}

/// The warm-up ends: the scene starts, or it left before (the editor stopped the game, the scene failed).
pub(crate) fn finish(world: &mut World) {
    let Some(w) = world.remove_resource::<Warm>() else { return };
    if let Some(e) = w.cover.and_then(|e| world.get_entity_mut(e).ok()) { e.despawn(); }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(edit: bool) -> World {
        let mut w = World::new();
        w.init_resource::<OnTheWay>();
        w.insert_resource(WarmCover(true));
        if edit { w.insert_resource(EditMode); }
        w
    }
    fn covers(w: &mut World) -> usize { w.query_filtered::<(), With<Cover>>().iter(w).count() }
    fn on_the_way(w: &World, n: u32) { w.resource::<OnTheWay>().0.store(n, Relaxed); }

    #[test]
    fn with_nothing_on_the_way_it_takes_the_frames_it_always_took() {
        let mut w = world(false);
        start(&mut w);
        assert_eq!(covers(&mut w), 1, "a black cover while it warms up");
        for left in (1..=5).rev() { assert!(!done(&mut w, left), "the 5 frames of the warm-up stay"); }
        assert!(done(&mut w, 0), "the scene starts after them");
        assert_eq!(covers(&mut w), 0, "and the cover is gone in that frame");
        assert!(!w.contains_resource::<Warm>());
    }

    #[test]
    fn it_waits_for_the_versions_on_the_way_and_for_a_few_frames_after_them() {
        let mut w = world(false);
        start(&mut w);
        for left in (1..=5).rev() { on_the_way(&w, 7); assert!(!done(&mut w, left)); }
        for _ in 0..50 { assert!(!done(&mut w, 0), "a version still on the way holds the scene"); }
        assert_eq!(covers(&mut w), 1);
        on_the_way(&w, 0);
        for _ in 1..QUIET { assert!(!done(&mut w, 0), "the thread that draws is a frame behind: a few quiet frames first"); }
        on_the_way(&w, 2);
        assert!(!done(&mut w, 0), "a new version on the way counts again from zero");
        on_the_way(&w, 0);
        for _ in 1..QUIET { assert!(!done(&mut w, 0)); }
        assert!(done(&mut w, 0));
        assert_eq!(covers(&mut w), 0);
    }

    #[test]
    fn a_version_that_takes_too_long_does_not_hold_the_game_forever() {
        let mut w = world(false);
        start(&mut w);
        on_the_way(&w, 1);
        assert!(!done(&mut w, 0));
        w.resource_mut::<Warm>().since = Instant::now() - LONGEST;
        assert!(done(&mut w, 0), "after the longest wait the game starts with what it has");
        assert_eq!(covers(&mut w), 0);
    }

    #[test]
    fn the_editor_has_no_cover_and_a_new_scene_takes_the_old_cover_away() {
        let mut w = world(true);
        start(&mut w);
        assert_eq!(covers(&mut w), 0, "the editor's scene is not covered");
        w.remove_resource::<EditMode>();
        start(&mut w);
        start(&mut w);
        assert_eq!(covers(&mut w), 1, "one cover, also when a second scene opens during the warm-up");
        finish(&mut w);
        assert_eq!(covers(&mut w), 0, "a warm-up that ends without the scene (the editor stopped it) takes its cover");
        finish(&mut w);
    }

    #[test]
    fn without_the_cover_it_still_waits() {
        let mut w = world(false);
        w.insert_resource(WarmCover(false));
        start(&mut w);
        assert_eq!(covers(&mut w), 0);
        on_the_way(&w, 3);
        for _ in 0..20 { assert!(!done(&mut w, 0)); }
        on_the_way(&w, 0);
        for _ in 1..QUIET { assert!(!done(&mut w, 0)); }
        assert!(done(&mut w, 0));
    }
}
