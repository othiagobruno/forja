//! Files saved on disk (by the person, by the AI or by another program) enter the scene and the running game (`Act::Files`).
//!
//! Models need care that Bevy does not take alone. Without it an old model stayed on the screen:
//! - with the game stopped, only the scene of a model is in use, not its file, and then Bevy does not read the file again.
//!   Here the file is held while it loads;
//! - two loads of the same file may end out of order, and the older content would stay. Here each model has one load at a
//!   time, and the newest content goes next: shaping with the mouse saves a file per frame;
//! - the pieces of a model only change when its last change was more than 3 frames ago (`WorldInstanceSpawner`), and a
//!   skipped change never comes back. Here the last one is told again. Shapes and colors do not wait for that; a piece
//!   that was added or removed does.
//!
//! LEVE: stopped, this only looks at an empty list.
use bevy::{asset::{AssetEventSystems, UntypedAssetLoadFailedEvent}, gltf::{Gltf, GltfAssetLabel}, platform::collections::HashSet, prelude::*, window::RequestRedraw};
use std::{collections::HashMap, ops::DerefMut, time::{Duration, Instant}};

/// Models that changed a moment ago.
#[derive(Resource, Default)]
struct Loads(HashMap<String, Load>);
#[derive(Default)]
struct Load {
    scene: AssetId<WorldAsset>,
    /// The file changed and the new content was not read yet
    news: bool,
    /// The file, held while it is read, and when that began. None: nothing in course
    file: Option<Handle<Gltf>>,
    began: Option<Instant>,
    /// Frames since the last change that arrived or the last load that began, and whether Bevy may have skipped the change
    quiet: u32,
    doubt: bool,
}
/// Frames after a change in which Bevy may skip the next one, with some room.
const QUIET: u32 = 5;
/// No answer, good or bad, in this time: the model is left alone, and the editor can sleep.
const GIVE_UP: Duration = Duration::from_secs(30);

pub fn plugin(app: &mut App) {
    // After repaint.rs, which throws away requests for a new frame made before it.
    app.init_resource::<Loads>().add_systems(PostUpdate, follow.after(AssetEventSystems).after(bevy_egui::EguiPostUpdateSet::PostProcessOutput));
}

/// Every model that changed is already in the scene as it is now.
pub fn idle(world: &World) -> bool { world.resource::<Loads>().0.is_empty() }

/// Loads again what changed on disk. Scripts have their own way (forja_runtime::live).
pub fn files(world: &mut World, paths: &[String]) {
    let server = world.resource::<AssetServer>().clone();
    let mut loads = world.resource_mut::<Loads>();
    for p in paths.iter().filter(|p| !p.ends_with(".rhai")) {
        // Images, sounds and models that are not in the scene: there is nothing to follow.
        let Some(scene) = server.get_handle::<WorldAsset>(GltfAssetLabel::Scene(0).from_asset(p.clone())) else { server.reload(p.clone()); continue };
        let l = loads.0.entry(p.clone()).or_default();
        if l.scene != scene.id() { *l = Load { scene: scene.id(), ..default() }; }
        l.news = true;
    }
}

fn follow(mut loads: ResMut<Loads>, mut changed: MessageReader<AssetEvent<Gltf>>, mut failed: MessageReader<UntypedAssetLoadFailedEvent>, server: Res<AssetServer>, mut scenes: ResMut<Assets<WorldAsset>>, mut frame: MessageWriter<RequestRedraw>) {
    if loads.0.is_empty() { changed.clear(); failed.clear(); return; }
    let changed: HashSet<AssetId<Gltf>> = changed.read().filter_map(|e| match e { AssetEvent::Added { id } | AssetEvent::Modified { id } => Some(*id), _ => None }).collect();
    let failed: HashSet<String> = failed.read().map(|e| e.path.path().to_string_lossy().replace('\\', "/")).collect();
    loads.0.retain(|path, l| {
        // The object left the scene with the load in course.
        if server.get_id_handle(l.scene).is_none() { return false; }
        l.quiet += 1;
        let arrived = l.file.as_ref().is_some_and(|f| changed.contains(&f.id()));
        if arrived { (l.doubt, l.quiet) = (l.quiet < QUIET, 0); }
        if arrived || failed.contains(path) || l.began.is_some_and(|t| t.elapsed() > GIVE_UP) { l.began = None; }
        // The scene may be reading it for the first time, and maybe still the old content: that one ends first.
        if l.news && l.began.is_none() && !server.load_state(l.scene).is_loading() {
            // Held by the running game, by the animations or by the load before this one: only a reload reads it again.
            let held: Option<Handle<Gltf>> = server.get_handle(path.clone());
            let file = held.clone().unwrap_or_else(|| server.load(path.clone()));
            if held.is_some() || !server.load_state(&file).is_loading() { server.reload(path.clone()); }
            (l.file, l.began, l.news, l.quiet) = (Some(file), Some(Instant::now()), false, 0);
        }
        if l.news || l.began.is_some() || l.quiet < QUIET { return true; }
        if !std::mem::take(&mut l.doubt) { return false; }
        // Touching it is what tells Bevy that it changed. It takes a few frames more to be on the screen.
        if let Some(mut s) = scenes.get_mut(l.scene) { s.deref_mut(); }
        l.quiet = 0;
        true
    });
    // Stopped, the editor sleeps until something happens, and the end of a load does not wake it up.
    frame.write(RequestRedraw);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{audio::AudioPlugin, camera::primitives::MeshAabb, image::{CompressedImageFormatSupport, CompressedImageFormats}, log::LogPlugin, render::{RenderPlugin, settings::WgpuSettings}, window::ExitCondition, winit::WinitPlugin};
    use forja_core::{ops, ready::{FOLDER, File, Ready, stamp}};
    use forja_import::sculpt;
    use forja_runtime::ready::{ProjectFiles, register};
    use std::path::Path;

    const MODEL: &str = "models/post.glb";

    /// The editor without a window and without a video card, with this project open.
    fn editor(root: &Path) -> App {
        let (mut app, project) = (App::new(), ProjectFiles::default());
        project.open(root);
        register(&mut app, &project);
        app.add_plugins(DefaultPlugins
            .set(WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, ..default() })
            .set(RenderPlugin { render_creation: WgpuSettings { backends: None, ..default() }.into(), ..default() })
            .disable::<WinitPlugin>().disable::<LogPlugin>().disable::<AudioPlugin>());
        plugin(&mut app);
        app.finish();
        app.cleanup();
        // As if the video card could read what `forja textures` makes: the ready files are only used then.
        app.insert_resource(CompressedImageFormatSupport(CompressedImageFormats::BC));
        app
    }
    /// Puts the model in the scene the way the stopped editor does: only its scene is in use.
    fn place(app: &mut App) -> Entity {
        let scene = app.world().resource::<AssetServer>().load(GltfAssetLabel::Scene(0).from_asset(MODEL));
        app.world_mut().spawn((WorldAssetRoot(scene), Transform::default(), Visibility::default())).id()
    }
    /// A post and, with `hat`, a second piece of 0.5 m.
    fn save(root: &Path, height: f32, hat: bool) {
        let text = format!("post = box(1, 1, {height}, z0=0)\n{}", if hat { "hat = box(0.5, 0.5, 0.5, z0=9)\n" } else { "" });
        sculpt::write_glb(root, "models/post.sculta", &sculpt::build(&text).unwrap()).unwrap();
    }
    fn news(app: &mut App) { files(app.world_mut(), &[MODEL.to_string()]); }
    /// Height of each piece that is in the world now, from the lowest to the highest.
    fn pieces(app: &mut App) -> Vec<f32> {
        let mut q = app.world_mut().query::<&Mesh3d>();
        let (w, mut v) = (app.world(), vec![]);
        for m in q.iter(w) { if let Some(b) = w.resource::<Assets<Mesh>>().get(m).and_then(MeshAabb::get_aabb) { v.push(b.half_extents.y * 2.0); } }
        v.sort_by(f32::total_cmp);
        v
    }
    /// A frame long enough for a load to end in it: changes in a row are what Bevy skips.
    fn frame(app: &mut App) { app.update(); std::thread::sleep(Duration::from_millis(5)); }
    fn same(a: &[f32], b: &[f32]) -> bool { a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-3) }
    fn until(app: &mut App, what: &str, done: impl Fn(&mut App) -> bool) {
        let t = Instant::now();
        while !done(app) { frame(app); assert!(t.elapsed() < Duration::from_secs(8), "{what}: waited too long, {:?}", pieces(app)); }
    }
    /// The last frame that the stopped editor asks for already shows these pieces: after it the editor sleeps.
    fn shows(app: &mut App, want: &[f32], what: &str) {
        frame(app);
        until(app, what, |a| idle(a.world()));
        let now = pieces(app);
        assert!(same(&now, want), "{what}: {now:?}, expected {want:?}");
    }

    #[test]
    fn the_newest_model_is_what_stays() {
        let root = std::env::temp_dir().join(format!("forja-reload-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        save(&root, 1.0, false);
        let mut app = editor(&root);
        let server = app.world().resource::<AssetServer>().clone();
        let here = place(&mut app);
        until(&mut app, "the first load", |a| same(&pieces(a), &[1.0]));
        assert!(server.get_handle::<Gltf>(MODEL).is_none(), "the stopped scene holds only the scene of the model");
        save(&root, 2.0, false); news(&mut app);
        shows(&mut app, &[2.0], "one change");
        // The mouse pulls a face, a file per frame, and on the way the AI adds a piece.
        for k in 1..=30 { save(&root, 1.0 + k as f32 * 0.1, k > 10); news(&mut app); frame(&mut app); }
        shows(&mut app, &[0.5, 4.0], "a new piece");
        // Two quick changes, and the second one takes the piece away.
        save(&root, 2.0, true); news(&mut app); frame(&mut app);
        save(&root, 3.0, false); news(&mut app);
        shows(&mut app, &[3.0], "a piece that left");
        // Programs that save in two steps: a file that is not there, half a file, and then the whole one.
        std::fs::remove_file(root.join(MODEL)).unwrap(); news(&mut app);
        shows(&mut app, &[3.0], "no file");
        std::fs::write(root.join(MODEL), b"half a model").unwrap(); news(&mut app); frame(&mut app);
        std::fs::remove_file(root.join(MODEL)).unwrap();
        save(&root, 1.5, false); news(&mut app);
        shows(&mut app, &[1.5], "after a file that did not open");
        // The running game holds the file too.
        let game: Handle<Gltf> = server.load(MODEL);
        until(&mut app, "the game loads the file", |_| server.is_loaded(&game));
        save(&root, 2.5, true); news(&mut app);
        shows(&mut app, &[0.5, 2.5], "a file in use");
        drop(game);
        // It changes while the scene still reads it for the first time.
        app.world_mut().entity_mut(here).despawn();
        until(&mut app, "an empty scene", |a| pieces(a).is_empty());
        place(&mut app);
        save(&root, 3.5, false); news(&mut app);
        shows(&mut app, &[3.5], "a change during the first load");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// `forja textures` made a ready version of the model: it enters the stopped scene, and the next change takes it out.
    #[test]
    fn the_ready_version_stays_until_the_next_change() {
        let root = std::env::temp_dir().join(format!("forja-reload-ready-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Ready", "com.test.ready").unwrap();
        save(&root, 1.0, false);
        let mut app = editor(&root);
        place(&mut app);
        until(&mut app, "the first load", |a| same(&pieces(a), &[1.0]));
        // Another height, only to tell one from the other.
        std::fs::create_dir_all(root.join(FOLDER)).unwrap();
        std::fs::write(root.join(FOLDER).join("post.glb"), sculpt::build("post = box(1, 1, 7, z0=0)").unwrap().glb).unwrap();
        let list = vec![vec![File { path: MODEL.into(), stamp: stamp(&root.join(MODEL)).unwrap(), ready: "post.glb".into() }]];
        Ready::new(list, default(), &ops::load_project(&root).unwrap().build).save(&root).unwrap();
        let fresh = app.world().resource::<ProjectFiles>().look();
        assert_eq!(fresh, [MODEL]);
        files(app.world_mut(), &fresh);
        shows(&mut app, &[7.0], "the ready version");
        save(&root, 2.0, false); news(&mut app);
        shows(&mut app, &[2.0], "the next change");
        let _ = std::fs::remove_dir_all(&root);
    }
}
