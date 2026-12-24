//! The launch screen of forja.json (`splash`: color and logo) goes on inside the game until the first scene starts.
//!
//! The phone shows its own launch screen only until the game draws its first frame. From there until the scene started the
//! screen was black: the files of the scene, then its shaders (compiling.rs, up to 4 s in each opening). Now the game draws the
//! same color and logo there. A change of scene is the same wait: it stays as it was for `LATE`, so a quick one shows no logo,
//! and a longer one shows the launch screen instead of nothing.
//!
//! Only where a scene opens covered (`compiling::WarmCover`: phones, exported Windows and Linux games) and only in a game with
//! `splash`. Without it nothing changes.
use crate::{compiling::WarmCover, *};
use bevy::{asset::io::AssetSourceId, camera::ClearColorConfig, platform::time::Instant};
use std::{path::Path, time::Duration};

/// How long a change of scene waits before the launch screen shows.
pub(crate) const LATE: Duration = Duration::from_millis(500);
/// Biggest side of the logo: the icon of Android's own launch screen has this size, so it does not jump between the two.
const LOGO: f32 = 288.0;

/// The launch screen of this game, and what of it is on the screen now.
#[derive(Resource)]
pub(crate) struct Opening {
    color: Color,
    image: Option<Handle<Image>>,
    /// Since when a scene is opening
    since: Option<Instant>,
    /// The game is opening: the launch screen of the phone was there until now, so there is nothing to wait for
    first: bool,
    root: Option<Entity>,
    /// Draws while there is no scene, so no camera either
    camera: Option<Entity>,
    logo: bool,
}

/// Before the first frame: forja.json is one small file, read at once, because a frame later the screen would already be black.
pub(crate) fn read(world: &mut World) {
    if !world.get_resource::<WarmCover>().is_some_and(|c| c.0) || world.contains_resource::<EditMode>() { return; }
    let server = world.resource::<AssetServer>().clone();
    // A forja.json with an error is told by who opens the project.
    let Some(p) = text(&server, "forja.json").and_then(|b| serde_json::from_slice::<core::Project>(&b).ok()) else { return };
    let Some(s) = p.splash else { return };
    let image = s.image.or(p.icon).map(|i| server.load::<Image>(i));
    world.insert_resource(Opening { color: spawn::color(&s.color), image, since: None, first: true, root: None, camera: None, logo: false });
}

fn text(server: &AssetServer, path: &str) -> Option<Vec<u8>> {
    let src = server.get_source(AssetSourceId::Default).ok()?;
    bevy::tasks::block_on(async {
        let (mut r, mut b) = (src.reader().read(Path::new(path)).await.ok()?, vec![]);
        r.read_to_end(&mut b).await.ok()?;
        Some(b)
    })
}

/// Each frame, with the step that the opening of the scene is in.
pub(crate) fn step(world: &mut World, flow: &Flow) {
    let Some(mut o) = world.remove_resource::<Opening>() else { return };
    if matches!(flow, Flow::Running | Flow::Failed) { o.leave(world); }
    else if o.since.get_or_insert_with(Instant::now).elapsed() >= LATE || o.first { o.show(world, matches!(flow, Flow::Warmup(_))); }
    world.insert_resource(o);
}

impl Opening {
    fn show(&mut self, world: &mut World, warming: bool) {
        // The cameras of the scene are there from its warm-up on: the screen passes to them, and two would draw everything twice.
        if warming && world.query_filtered::<(), (With<Camera>, Without<Of>)>().iter(world).next().is_some() {
            if let Some(e) = self.camera.take() { world.despawn(e); }
        } else if self.camera.is_none() {
            let camera = Camera { clear_color: ClearColorConfig::Custom(self.color), ..default() };
            self.camera = Some(world.spawn((Of, Name::new("launch screen camera"), Camera2d, camera, Msaa::Off)).id());
        }
        let color = self.color;
        let root = *self.root.get_or_insert_with(|| world.spawn((Of, Name::new("launch screen"),
            Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0),
                align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() },
            BackgroundColor(color), GlobalZIndex(i32::MAX))).id());
        if self.logo { return; }
        // Until the logo is read (or if it can't be), the color alone.
        let Some((image, size)) = self.image.as_ref().and_then(|h| Some((h.clone(), world.resource::<Assets<Image>>().get(h)?.size_f32()))) else { return };
        let size = size * (LOGO / size.max_element().max(1.0));
        world.spawn((ImageNode::new(image), Node { width: Val::Px(size.x), height: Val::Px(size.y), ..default() }, ChildOf(root)));
        self.logo = true;
    }
    fn leave(&mut self, world: &mut World) {
        for e in [self.root.take(), self.camera.take()].into_iter().flatten() { if let Ok(e) = world.get_entity_mut(e) { e.despawn(); } }
        (self.since, self.first, self.logo) = (None, false, false);
    }
}

/// What is of the launch screen, and not of the game.
#[derive(Component)]
struct Of;

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> World {
        let mut w = World::new();
        w.init_resource::<Assets<Image>>();
        w.insert_resource(Opening { color: Color::srgb(0.1, 0.2, 0.3), image: None, since: None, first: true, root: None, camera: None, logo: false });
        w
    }
    /// (launch screens, cameras of the launch screen) on the screen.
    fn seen(w: &mut World) -> (usize, usize) {
        (w.query_filtered::<(), (With<Of>, With<Node>)>().iter(w).count(), w.query_filtered::<(), (With<Of>, With<Camera>)>().iter(w).count())
    }

    #[test]
    fn it_is_there_from_the_first_frame_until_the_scene_starts() {
        let mut w = world();
        step(&mut w, &Flow::Boot);
        assert_eq!(seen(&mut w), (1, 1), "no black frame while the files come: it brings its own camera");
        step(&mut w, &Flow::Warmup(5));
        assert_eq!(seen(&mut w), (1, 1), "a scene without a camera still has something to draw it");
        w.spawn(Camera::default());
        for n in (0..5).rev() { step(&mut w, &Flow::Warmup(n)); assert_eq!(seen(&mut w), (1, 0), "the camera of the scene draws it"); }
        step(&mut w, &Flow::Running);
        assert_eq!(seen(&mut w), (0, 0), "nothing of it stays in the game");
    }

    #[test]
    fn a_quick_change_of_scene_does_not_show_it_and_a_long_one_does() {
        let mut w = world();
        step(&mut w, &Flow::Boot);
        step(&mut w, &Flow::Running);
        step(&mut w, &Flow::Warmup(5));
        assert_eq!(seen(&mut w), (0, 0), "quick: as it was");
        w.resource_mut::<Opening>().since = Some(Instant::now() - LATE);
        step(&mut w, &Flow::Warmup(4));
        assert_eq!(seen(&mut w).0, 1, "long: the launch screen");
        step(&mut w, &Flow::Running);
        step(&mut w, &Flow::Warmup(5));
        assert_eq!(seen(&mut w), (0, 0), "each change counts its own time");
    }

    #[test]
    fn the_logo_keeps_its_shape_and_a_scene_that_fails_takes_the_screen_away() {
        let mut w = world();
        let wide = Image::new_target_texture(600, 200, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, None);
        let h = w.resource_mut::<Assets<Image>>().add(wide);
        w.resource_mut::<Opening>().image = Some(h);
        step(&mut w, &Flow::Boot);
        step(&mut w, &Flow::Boot);
        let logos: Vec<(Val, Val)> = w.query_filtered::<&Node, With<ImageNode>>().iter(&w).map(|n| (n.width, n.height)).collect();
        assert_eq!(logos, [(Val::Px(288.0), Val::Px(96.0))], "one logo, as wide as the one of the phone");
        step(&mut w, &Flow::Failed);
        assert_eq!(seen(&mut w), (0, 0));
        assert_eq!(w.query::<&ImageNode>().iter(&w).count(), 0);
    }
}
