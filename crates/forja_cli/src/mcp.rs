//! MCP server over standard input and output.
use crate::{animation, api, doctor, files, mobile, project, sculpt, session, signing};
use base64::Engine;
use forja_core::{RunPlan, history};
use rmcp::{ServerHandler, ServiceExt, handler::server::wrapper::Parameters, model::*, tool, tool_handler, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct Forja { root: PathBuf }

#[derive(Deserialize, JsonSchema)]
struct At<T> {
    /// Project folder. Without it, uses the folder the server was opened in
    #[serde(default)]
    project: Option<PathBuf>,
    #[serde(flatten)]
    args: T,
}
#[derive(Deserialize, JsonSchema)]
struct None_ {}
#[derive(Deserialize, JsonSchema)]
struct Rooms {
    /// Room server address. Default ws://127.0.0.1:7777 (the one `forja room-server` opens)
    #[serde(default)]
    url: Option<String>,
    /// Runs the local room server inside this MCP server when nothing answers on that address (127.0.0.1 only)
    #[serde(default)]
    start: bool,
    /// Opens a room with this name that stays while empty
    #[serde(default)]
    open: Option<String>,
}
#[derive(Deserialize, JsonSchema)]
struct Topic {
    /// overview, script, components, object, settings, run, prefab (prefab file format), store (store page files), store_capture (raw store screens made by playing), shader (project shaders: the .wgsl file, parameters, textures and the shader graph blocks), styles, video (scene with life and cinematic video), mixamo (Mixamo characters and 3D models: fbx, obj, stl), animation (create animations for characters and objects), sculpt (3D models written as text), app (set up the app), build (build the app), ci (cloud pipeline), game (how to create or improve the person's game) or the name of a component
    #[serde(default)]
    topic: String,
}
#[derive(Deserialize, JsonSchema)]
struct Create {
    name: String,
    /// Store identifier, like com.studio.game
    bundle_id: String,
}
#[derive(Deserialize, JsonSchema)]
struct Get {
    scene: String,
    /// Without ids: scene summary. With ids: these objects in full
    #[serde(default)]
    ids: Vec<String>,
}
#[derive(Deserialize, JsonSchema)]
struct Edit {
    /// Scene name. A new scene is created if it does not exist
    scene: String,
    /// Objects to create or change (JSON Merge Patch). Each one needs an "id"; null removes a field
    #[serde(default)]
    upsert: Vec<serde_json::Map<String, Value>>,
    /// ids to remove, together with their children
    #[serde(default)]
    remove: Vec<String>,
    /// settings fields to change
    #[serde(default)]
    settings: Option<serde_json::Map<String, Value>>,
    /// Tilemap tiles, after upsert, in order: {"id", "tile" (-1 erases), and "cells" [[column, row], ...],
    /// "rect" [column, row, width, height] or "fill" [column, row] (bucket)}. Column 0 is the left one; row 0, the top one
    #[serde(default)]
    paint: Vec<forja_core::tiles::Paint>,
}
#[derive(Deserialize, JsonSchema)]
struct Write {
    /// Relative path, like scripts/player.rhai (or data/items.json in data_write)
    path: String,
    /// Whole file content
    source: String,
}
#[derive(Deserialize, JsonSchema)]
struct History {
    /// How many changes, newest first. Default 20
    #[serde(default)]
    limit: Option<usize>,
}
#[derive(Deserialize, JsonSchema)]
struct Undo {
    /// Change number, seen in history or in the "history" field of the scene_edit and script_write answer
    seq: u64,
}
#[derive(Deserialize, JsonSchema)]
struct Run { plan: RunPlan }
#[derive(Deserialize, JsonSchema)]
struct Build { target: mobile::Target }
#[derive(Deserialize, JsonSchema)]
struct Probes {
    /// Scene whose reflection probes are calculated
    scene: String,
}
#[derive(Deserialize, JsonSchema)]
struct CiSetup {
    /// github (GitHub Actions) or codemagic
    service: crate::ci::Service,
    /// The Forja release that builds the app, like v0.3.0: the pipeline takes the engine ready from it. Required
    #[serde(default)]
    forja_ref: Option<String>,
    /// Replaces the pipeline file if it already exists
    #[serde(default)]
    force: bool,
}
#[derive(Deserialize, JsonSchema)]
struct ProjectSet {
    /// Fields to change: name, bundle_id, version (like 1.2.3), orientation (portrait or landscape), start_scene, icon (square PNG inside the project; null removes it), main_language (base language, like en), splash ({color, image}), names (name per language), android and ios (native settings; see guide('app')), services (firebase, remote_defaults, admob, store, login, push)
    changes: serde_json::Map<String, Value>,
}
#[derive(Deserialize, JsonSchema)]
struct LanguageSet {
    /// Language code, like pt, en or es (file languages/<code>.json)
    language: String,
    /// Key and text, like {"shop.buy": "Buy", "level.n": "Level {n}"}. null deletes the key
    texts: serde_json::Map<String, Value>,
}
#[derive(Deserialize, JsonSchema)]
struct FilePath {
    /// Path relative to the project, like images/coin.png, scripts/player.rhai or scenes/main.scene.json. A folder lists its files
    path: String,
}
#[derive(Deserialize, JsonSchema)]
struct FileAdd {
    /// Where to save: images/ (png, jpg), sounds/ (ogg, wav) or models/ (glb, gltf, bin). Subfolders are fine. If it already exists, the old one goes to the trash
    path: String,
    /// https:// address to download, or the full path of a file on the computer
    #[serde(default)]
    from: Option<String>,
    /// Content in base64 (accepts "data:image/png;base64,..."), instead of from
    #[serde(default)]
    base64: Option<String>,
}
#[derive(Deserialize, JsonSchema)]
struct ModelImport {
    /// Model files: full paths on the computer or https:// addresses. fbx, obj, stl, glb (and blend, dae, 3ds, ply with Blender installed).
    /// Several Mixamo FBX files (the character "With Skin" and the animations "Without Skin") become one model, one animation per file, named after the file
    files: Vec<String>,
    /// Where to save, like models/hero.glb. Without it, models/<character name>.glb
    #[serde(default)]
    to: Option<String>,
    /// Pins in place the animations that move by themselves (root motion): the script moves the character
    #[serde(default)]
    in_place: bool,
    /// Extra scale. The file's unit already becomes meters by itself (Mixamo comes in centimeters)
    #[serde(default)]
    scale: Option<f32>,
    /// Half turn to face -Z, Forja's forward. Without it: only models with a skeleton
    #[serde(default)]
    turn_around: Option<bool>,
}
#[derive(Deserialize, JsonSchema)]
struct Signing {
    /// Android upload key (.jks or .keystore): full path on the computer, OUTSIDE the project folder
    #[serde(default)]
    keystore: Option<String>,
    /// Name (alias) of the key inside the file
    #[serde(default)]
    alias: Option<String>,
    /// Apple: Team ID (10 letters and digits, developer.apple.com > Membership)
    #[serde(default)]
    apple_team: Option<String>,
    /// Apple: full path of the App Store Connect API key (AuthKey_XXXX.p8), OUTSIDE the project
    #[serde(default)]
    apple_key: Option<String>,
    /// Apple: the key's Issuer ID (UUID)
    #[serde(default)]
    apple_issuer: Option<String>,
    /// Apple: the key's Key ID (10 letters and digits)
    #[serde(default)]
    apple_key_id: Option<String>,
}
#[derive(Deserialize, JsonSchema)]
struct FileRename {
    /// Current path, like images/coin.png
    path: String,
    /// New name in the same folder, with or without extension (without, it keeps the old one)
    to: String,
}
#[derive(Deserialize, JsonSchema)]
struct FileRestore {
    /// Path returned by file_delete, like .forja/trash/1765900000000/images/coin.png
    trashed: String,
}
fn yes() -> bool { true }
#[derive(Deserialize, JsonSchema)]
struct PlayStart {
    /// Scene to play. Without it, the start scene
    #[serde(default)]
    scene: Option<String>,
    /// Seed for random(); the same seed repeats the same match
    #[serde(default)]
    seed: Option<u64>,
    /// Screen width and height in pixels (default 390 x 844, phone upright)
    #[serde(default)]
    screen: Option<[u32; 2]>,
    /// Game language, like "en"
    #[serde(default)]
    language: Option<String>,
}
fn thirty() -> u32 { 30 }
#[derive(Deserialize, JsonSchema)]
struct StoreCaptureArgs {
    /// Writes store/capture.json first (the bot plan, the screenshot frames, devices, languages, feature graphic and
    /// preview video). Without it, uses the file already in the project
    #[serde(default)]
    capture: Option<forja_core::capture::StoreCapture>,
    /// Only these devices (iphone_6_9, iphone_6_5, iphone_6_3, ipad_13, phone, tablet_7, tablet_10, feature_graphic; for the
    /// video, iphone and ipad). Without it, all of the plan
    #[serde(default)]
    devices: Vec<String>,
    /// Only these languages. Without it, all of the plan
    #[serde(default)]
    languages: Vec<String>,
    /// Makes the screenshots (default true)
    #[serde(default = "yes")]
    screenshots: bool,
    /// Makes the App Store preview video, if the plan has one (default true)
    #[serde(default = "yes")]
    preview: bool,
}
#[derive(Deserialize, JsonSchema)]
struct RecordVideo {
    /// Plan as in run (bot, inputs, edits, scene, seed...). Without it, the start scene runs by itself
    #[serde(default)]
    plan: Option<RunPlan>,
    /// vertical (1080x1920, default: TikTok, Reels, Shorts), horizontal (1920x1080, YouTube) or square (1080x1080)
    #[serde(default)]
    format: Option<forja_core::VideoFormat>,
    /// Length in seconds (default 15, max 120 at 30 fps)
    #[serde(default)]
    seconds: Option<f32>,
    /// 30 (default) or 60
    #[serde(default)]
    fps: Option<u32>,
    /// high (default, for posting) or normal
    #[serde(default)]
    quality: Option<forja_core::VideoQuality>,
    /// File name in .forja/videos/, without extension
    #[serde(default)]
    name: Option<String>,
}
#[derive(Deserialize, JsonSchema)]
struct PlayStep {
    /// Match returned by play_start
    session: String,
    /// Frames to advance, from 1 to 3600 (60 = 1 second). Default 30
    #[serde(default = "thirty")]
    frames: u32,
    /// Inputs as in run (touch, button, axis), with frame counted from now (1 = next frame)
    #[serde(default)]
    inputs: Vec<Value>,
    /// Taps the center of this object or UI element (id), based on the last look. Needs frames >= 8
    #[serde(default)]
    tap: Option<String>,
    /// Scene changes with the game running, like edits in run, with frame counted from now
    #[serde(default)]
    edits: Vec<Value>,
    /// Script expressions checked at the end of the step, like get_var("lives") == 3
    #[serde(default)]
    expect: Vec<String>,
    /// ids for a close-up picture at the end of the step
    #[serde(default)]
    closeups: Vec<String>,
    /// Camera shots as in run (chase, side, top, low, orbit, fixed, dolly, crane or an id), with at in seconds from now; time_scale makes slow motion
    #[serde(default)]
    shots: Vec<Value>,
}
#[derive(Deserialize, JsonSchema)]
struct PlayStop {
    /// Match returned by play_start
    session: String,
    /// Films the whole match into an MP4, with the game sound, in .forja/videos/. For TikTok, start the match with screen [1080, 1920]
    #[serde(default)]
    video: bool,
    /// Video frames per second: 30 (default) or 60
    #[serde(default)]
    fps: Option<u32>,
}
/// Result with the pictures attached: close-ups first, then the full screen.
fn with_images(rep: api::Res) -> CallToolResult {
    let close = rep.as_ref().ok().and_then(|r| r["closeups"].as_array()).into_iter().flatten().filter_map(|c| c["file"].as_str().map(String::from));
    let full = rep.as_ref().ok().and_then(|r| r["screenshots"].as_array()).into_iter().flatten().filter_map(|s| s.as_str().map(String::from));
    let shots: Vec<String> = close.chain(full).collect();
    let mut res = out(rep);
    for s in shots.iter().take(8) {
        if let Ok(b) = std::fs::read(s) { res.content.push(ContentBlock::image(base64::engine::general_purpose::STANDARD.encode(b), "image/png")); }
    }
    res
}
#[derive(Deserialize, JsonSchema)]
struct ObjectRename {
    scene: String,
    /// Current name (id) of the object
    from: String,
    /// New name
    to: String,
    /// Also changes the name in the text of scripts that mention the object (default: yes)
    #[serde(default = "yes")]
    scripts: bool,
}
#[derive(Deserialize, JsonSchema)]
struct Doctor {
    /// android or ios_simulator. Without it, checks both
    #[serde(default)]
    target: Option<mobile::Target>,
}

fn out(r: api::Res) -> CallToolResult {
    match r {
        Ok(Value::String(s)) => CallToolResult::success(vec![ContentBlock::text(s)]),
        Ok(v) => CallToolResult::success(vec![ContentBlock::text(v.to_string())]),
        Err(e) => CallToolResult::error(vec![ContentBlock::text(e)]),
    }
}
/// Heavy work outside the server queue.
async fn slow(f: impl FnOnce() -> api::Res + Send + 'static) -> api::Res { tokio::task::spawn_blocking(f).await.unwrap_or_else(|e| Err(e.to_string())) }

#[tool_router]
impl Forja {
    fn at(&self, p: Option<PathBuf>) -> Result<PathBuf, String> { project_dir(&self.root, p) }
    /// Runs `f` in the project folder, or returns the path error. Marks the AI contact for the editor.
    fn on(&self, tool: &str, p: Option<PathBuf>, f: impl FnOnce(&Path) -> api::Res) -> CallToolResult {
        out(self.at(p).and_then(|r| { let res = f(&r); history::touch_mcp(&r, tool); res }))
    }

    #[tool(description = "Engine manual. Read 'overview' first; then 'script' and the components you will use.", annotations(read_only_hint = true))]
    async fn guide(&self, Parameters(t): Parameters<Topic>) -> CallToolResult { out(api::guide(&t.topic)) }

    #[tool(description = "Creates a game project with a start scene, camera, light and ground.")]
    async fn project_create(&self, Parameters(a): Parameters<At<Create>>) -> CallToolResult { self.on("project_create", a.project, |r| api::create(r, &a.args.name, &a.args.bundle_id)) }

    #[tool(description = "Shows the project settings, scenes and files.", annotations(read_only_hint = true))]
    async fn project_info(&self, Parameters(a): Parameters<At<None_>>) -> CallToolResult { self.on("project_info", a.project, api::info) }

    #[tool(description = "Changes the app settings (name and name per language, package id, version, orientation, start scene, icon, base language, splash screen and native android and ios settings). Read guide(app) first. Checks everything first and saves nothing if any field would be invalid; returns the problem and the fix per field.")]
    async fn project_update(&self, Parameters(a): Parameters<At<ProjectSet>>) -> CallToolResult { self.on("project_update", a.project, |r| project::set(r, &a.args.changes)) }

    #[tool(description = "Reads a scene: a summary, or full objects when given ids.", annotations(read_only_hint = true))]
    async fn scene_get(&self, Parameters(a): Parameters<At<Get>>) -> CallToolResult { self.on("scene_get", a.project, |r| api::scene_get(r, &a.args.scene, &a.args.ids)) }

    #[tool(description = "Creates, changes and removes objects in a scene and paints tilemap tiles (paint: cells, rectangle, bucket, -1 erases) in a single call, all or nothing; each call is one undo step and the open editor sees it at once. Returns the problems found and how to fix them.")]
    async fn scene_edit(&self, Parameters(a): Parameters<At<Edit>>) -> CallToolResult {
        let e = a.args;
        self.on("scene_edit", a.project, |r| api::scene_edit(r, "mcp", api::SceneEdit { scene: e.scene, upsert: e.upsert, remove: e.remove, settings: e.settings, paint: e.paint }))
    }

    #[tool(description = "Prefabs: an object with its children saved in prefabs/<name>.prefab.json and placed in any scene. An instance keeps only what it changed; parts are named \"<instance>/<part>\" (\"enemy_1/gun\"). Actions: list, open, create, place, changes, apply, revert, edit. Scripts: create(name, x, y, z) and take also take a prefab name. Read guide(), part Prefabs.")]
    async fn prefab(&self, Parameters(a): Parameters<At<api::PrefabCall>>) -> CallToolResult { self.on("prefab", a.project, |r| api::prefab(r, "mcp", a.args)) }

    #[tool(description = "Creates animations for anything: a character that walks, runs or waves, a model that opens or spins, any object of the scene. Actions: inspect (parts of the model or object), library (ready-made walk, run, idle, jump, wave), create (from the library or from your own keyframes, in the character's axes; saves animations/<name>.glb, or the timeline of an object without a model), get (tracks of an animation, to change it), preview (pictures of the model playing it). For a character: create with scene, object, name \"walk\", from \"walk\" and preview true. Read guide('animation').")]
    async fn animation(&self, Parameters(a): Parameters<At<animation::AnimationCall>>) -> CallToolResult {
        let root = match self.at(a.project) { Ok(r) => r, Err(e) => return out(Err(e)) };
        history::touch_mcp(&root, "animation");
        with_images(slow(move || animation::animation(&root, "mcp", a.args)).await)
    }

    #[tool(description = "Saves a Rhai script (.rhai) or a project shader (.wgsl) and checks it, with the line and column of any error. A shader comes back with the parameters it declares (// @param lines); the open game swaps it at once. Read guide(), part Project shader.")]
    async fn script_write(&self, Parameters(a): Parameters<At<Write>>) -> CallToolResult { self.on("script_write", a.project, |r| api::script_write(r, "mcp", &a.args.path, &a.args.source)) }

    #[tool(description = "Saves a game data file (data/<name>.json: a list of items with id, or an object where each key is an id) or their rules (data/_rules.json: per file, key, and in fields the type, required, min, max, one_of and ref to ids in another file). The script reads it with data(\"name\"). Returns the problems of all data with file and line; broken JSON is not saved.")]
    async fn data_write(&self, Parameters(a): Parameters<At<Write>>) -> CallToolResult { self.on("data_write", a.project, |r| api::data_write(r, "mcp", &a.args.path, &a.args.source)) }

    #[tool(description = "Lists the latest changes made by the AI or the command line, newest first.", annotations(read_only_hint = true))]
    async fn history(&self, Parameters(a): Parameters<At<History>>) -> CallToolResult { self.on("history", a.project, |r| api::history(r, a.args.limit.unwrap_or(20))) }

    #[tool(description = "Undoes a change from the history by its number. Refuses if the scene or script changed after it; undo the newest ones first.")]
    async fn undo(&self, Parameters(a): Parameters<At<Undo>>) -> CallToolResult { self.on("undo", a.project, |r| api::undo(r, "mcp", a.args.seq)) }

    #[tool(description = "Ready-made materials (gold, silver, iron, chrome, plastic, rubber, glass, grass, dirt, sand, stone, snow, wood, planks, brick, concrete, asphalt, tile, lava...): the project's and the library's, with display name and values. Apply by name in scene_edit: \"mesh\": {\"material\": \"brick\"} on a shape or \"materials\": {\"*\": \"gold\"} on a model; the preset and texture go into the project only the first time.", annotations(read_only_hint = true))]
    async fn material_list(&self, Parameters(a): Parameters<At<None_>>) -> CallToolResult { self.on("material_list", a.project, api::materials) }

    #[tool(description = "Screen styles and themes (primary, secondary, danger, outline, round and framed buttons; panel; card; bar; badge; text field; tab; title; text) and the light and dark themes: the project's (styles/) and the library's, with display name, which item they are for and values. Use by name in the style field of any screen item in scene_edit; the copy goes into the project only the first time.", annotations(read_only_hint = true))]
    async fn style_list(&self, Parameters(a): Parameters<At<None_>>) -> CallToolResult { self.on("style_list", a.project, api::styles) }

    #[tool(description = "Game languages: the texts of each language, keys missing a translation per language and keys in use (@key on screen, t(\"key\") in a script) that exist in none.", annotations(read_only_hint = true))]
    async fn languages(&self, Parameters(a): Parameters<At<None_>>) -> CallToolResult { self.on("languages", a.project, api::languages) }

    #[tool(description = "Saves texts in a language (creates languages/<language>.json if missing), merging with what is already there. Returns what is still missing a translation in it.")]
    async fn language_set(&self, Parameters(a): Parameters<At<LanguageSet>>) -> CallToolResult {
        self.on("language_set", a.project, |r| api::language_set(r, "mcp", &a.args.language, &a.args.texts))
    }

    #[tool(description = "Reads a project file: script, scene, language or forja.json come back as text; an image comes back as an image for you to see; a folder lists its files.", annotations(read_only_hint = true))]
    async fn file_read(&self, Parameters(a): Parameters<At<FilePath>>) -> CallToolResult {
        let root = match self.at(a.project) { Ok(r) => r, Err(e) => return out(Err(e)) };
        history::touch_mcp(&root, "file_read");
        let path = a.args.path;
        let rep = files::read(&root, &path);
        let image = rep.as_ref().is_ok_and(|r| r["image"] == true);
        let mut res = out(rep);
        if image && let Ok(b) = std::fs::read(root.join(&path)) {
            let mime = if path.to_ascii_lowercase().ends_with(".png") { "image/png" } else { "image/jpeg" };
            res.content.push(ContentBlock::image(base64::engine::general_purpose::STANDARD.encode(b), mime));
        }
        res
    }

    #[tool(description = "Brings an image, sound or 3D model into the project: from an https:// address, a file on the computer or base64. Checks that the content really matches the extension. An FBX, OBJ or STL model in models/ becomes .glb by itself (several Mixamo files: model_import). Firebase's google-services.json and GoogleService-Info.plist go in config/ with those names and turn on services.firebase in forja.json. The editor and the open game reload at once.")]
    async fn file_add(&self, Parameters(a): Parameters<At<FileAdd>>) -> CallToolResult {
        let root = match self.at(a.project) { Ok(r) => r, Err(e) => return out(Err(e)) };
        history::touch_mcp(&root, "file_add");
        let f = a.args;
        out(slow(move || files::add(&root, "mcp", &f.path, f.from.as_deref(), f.base64.as_deref())).await)
    }

    #[tool(description = "Brings a 3D model into the project as .glb (the format the game reads): FBX, OBJ, STL, glTF, and .blend, .dae, .3ds and .ply with Blender installed. A Mixamo character with several animations becomes one model; returns the animation names (for play_animation), the size in meters, the bones and the time taken. Read guide('mixamo').")]
    async fn model_import(&self, Parameters(a): Parameters<At<ModelImport>>) -> CallToolResult {
        let root = match self.at(a.project) { Ok(r) => r, Err(e) => return out(Err(e)) };
        history::touch_mcp(&root, "model_import");
        let m = a.args;
        out(slow(move || files::import_from(&root, "mcp", &m.files, m.to.as_deref(), forja_import::Options { in_place: m.in_place, scale: m.scale, turn_around: m.turn_around, ..Default::default() })).await)
    }

    #[tool(description = "Makes 3D models from a short text: props, tools, furniture, machines, buildings, low poly scenery (characters: model_import). models/<name>.sculta builds models/<name>.glb, and the open game changes at once. Actions: list, get, write, set (change named numbers), build. preview returns a picture from four sides. An error saves nothing. Read guide('sculpt') before the first one.")]
    async fn model_sculpt(&self, Parameters(a): Parameters<At<sculpt::SculptCall>>) -> CallToolResult {
        let root = match self.at(a.project) { Ok(r) => r, Err(e) => return out(Err(e)) };
        history::touch_mcp(&root, "model_sculpt");
        with_images(slow(move || sculpt::sculpt(&root, "mcp", a.args)).await)
    }

    #[tool(description = "App signing for the stores. With no fields, shows what is registered and what is missing; with keystore and alias, registers the Android upload key (it stays outside the project); with apple_team, apple_key (.p8 outside the project), apple_issuer and apple_key_id, registers the Apple API key. The password NEVER goes through here: android_password only says whether it is already stored in the macOS Keychain, and each problem's fix says how to store it (editor or Terminal).")]
    async fn signing(&self, Parameters(a): Parameters<At<Signing>>) -> CallToolResult {
        let g = a.args;
        self.on("signing", a.project, |r| signing::command(r, signing::Set { keystore: g.keystore.map(PathBuf::from), alias: g.alias, apple_team: g.apple_team,
            apple_key: g.apple_key.map(PathBuf::from), apple_issuer: g.apple_issuer, apple_key_id: g.apple_key_id, password: None }))
    }

    #[tool(description = "Renames a file (image, sound, model, script or scene) in the same folder and fixes the scenes that point to it. Reports which scripts mention the old path in their text.")]
    async fn file_rename(&self, Parameters(a): Parameters<At<FileRename>>) -> CallToolResult { self.on("file_rename", a.project, |r| files::rename_file(r, "mcp", &a.args.path, &a.args.to)) }

    #[tool(description = "Moves a file or folder to the project trash (.forja/trash). Reports which objects still use the file. Undo with file_restore.")]
    async fn file_delete(&self, Parameters(a): Parameters<At<FilePath>>) -> CallToolResult { self.on("file_delete", a.project, |r| files::delete(r, "mcp", &a.args.path)) }

    #[tool(description = "Brings a file back from the trash, by the path file_delete returned.")]
    async fn file_restore(&self, Parameters(a): Parameters<At<FileRestore>>) -> CallToolResult { self.on("file_restore", a.project, |r| files::restore(r, "mcp", &a.args.trashed)) }

    #[tool(description = "Renames a scene object without breaking what refers to it: children, camera, joints, wheels, script parameters and, by default, the script text (position(\"old\") becomes position(\"new\")). Goes into the history.")]
    async fn object_rename(&self, Parameters(a): Parameters<At<ObjectRename>>) -> CallToolResult {
        self.on("object_rename", a.project, |r| files::rename_object(r, "mcp", &a.args.scene, &a.args.from, &a.args.to, a.args.scripts))
    }

    #[tool(description = "Multiplayer rooms: lists the rooms of a room server and who is in each one (id and name). start: true runs the local server here when none answers; open creates a room that stays while empty. Games join with net_join(url, room) in a script; mark what all players see with \"net_sync\": {} in scene_edit. Read guide('net_sync').")]
    async fn rooms(&self, Parameters(a): Parameters<Rooms>) -> CallToolResult {
        let url = a.url.unwrap_or_else(|| "ws://127.0.0.1:7777".into());
        out(tokio::task::spawn_blocking(move || forja_core::room::rooms(&url, a.open.as_deref(), a.start)).await.unwrap_or_else(|e| Err(e.to_string())))
    }

    #[tool(description = "Checks all the project's scenes, scripts and data (data/*.json with the rules in data/_rules.json).", annotations(read_only_hint = true))]
    async fn validate(&self, Parameters(a): Parameters<At<None_>>) -> CallToolResult { self.on("validate", a.project, api::check) }

    #[tool(description = "Store page and publishing (Google Play and App Store) from the project's store/ folder: texts per language, screenshots, forms, build, release and review. Actions: init, validate, status, categories, checklist, data_safety_import, plan, push, upload, release, submit. Reaching a store needs the person's yes EVERY time: call plan, show the person each action (say which are public), ask them, and only with their yes call push (or upload, release, submit) with the plan's confirm code. Never answer a store form for the person and never put a password or key anywhere: credentials are names. Read guide('store') and the forja-store skill first.")]
    async fn store(&self, Parameters(a): Parameters<At<crate::publish::StoreCall>>) -> CallToolResult { self.on("store", a.project, |r| crate::publish::store(r, "mcp", a.args)) }

    #[tool(description = "Calculates the reflection probes (reflection_probe) of a scene: runs it for a moment and saves each one in probes/<scene>/<id>.probe, so shiny surfaces reflect the place. Do it again after moving walls, lights or the probe. Returns the files saved and a picture.")]
    async fn probes_calculate(&self, Parameters(a): Parameters<At<Probes>>) -> CallToolResult {
        let root = match self.at(a.project) { Ok(r) => r, Err(e) => return out(Err(e)) };
        history::touch_mcp(&root, "probes_calculate");
        out(slow(move || api::probes(&root, &a.args.scene)).await)
    }

    #[tool(description = "Runs the game without a window with a plan of inputs. Returns errors, checks, positions and screen pictures. With inspect, says what is on screen at each frame (objects and UI with box and center from 0 to 1, the same system as touch); with closeups, sends close-up pictures of an object or button. Use it after each change.")]
    async fn run(&self, Parameters(a): Parameters<At<Run>>) -> CallToolResult {
        let root = match self.at(a.project) { Ok(r) => r, Err(e) => return out(Err(e)) };
        history::touch_mcp(&root, "run");
        let rep = slow(move || api::run(&root, a.args.plan)).await;
        with_images(rep)
    }

    #[tool(description = "Records an MP4 video of the game playing by itself, with the game sound, ready to post (vertical 1080x1920 by default). Read guide('video') to build a scene with life: a bot as the player, cars and chasers, camera cuts, mood and effects. Returns the MP4 path and a frame from the middle for you to check.")]
    async fn record_video(&self, Parameters(a): Parameters<At<RecordVideo>>) -> CallToolResult {
        let root = match self.at(a.project) { Ok(r) => r, Err(e) => return out(Err(e)) };
        history::touch_mcp(&root, "record_video");
        let r = a.args;
        let mut plan = r.plan.unwrap_or_default();
        let from = plan.video.as_ref().map_or(1, |v| v.from);
        plan.video = Some(forja_core::Video { from, to: None, fps: r.fps.unwrap_or(30), seconds: Some(r.seconds.unwrap_or(15.0)),
            format: Some(r.format.unwrap_or(forja_core::VideoFormat::Vertical)), quality: r.quality.unwrap_or_default(), name: r.name });
        let rep = slow(move || api::run(&root, plan).map(|rep| {
            let tail = |k: &str| rep[k].as_array().map(|a| serde_json::json!(a[a.len().saturating_sub(20)..])).unwrap_or_default();
            serde_json::json!({"ok": rep["ok"], "video": rep["video"], "errors": rep["errors"], "expect": rep["expect"], "vars": rep["vars"], "logs": tail("logs"), "issues": rep["issues"]})
        })).await;
        let thumb = rep.as_ref().ok().and_then(|r| r["video"]["thumbnail"].as_str().map(String::from));
        let mut res = out(rep);
        if let Some(t) = thumb && let Ok(b) = std::fs::read(t) { res.content.push(ContentBlock::image(base64::engine::general_purpose::STANDARD.encode(b), "image/png")); }
        res
    }

    #[tool(description = "Store screenshots and App Store preview video made by playing the game (no phone or simulator): runs the bot plan of store/capture.json on each device size and language and saves the raw game screens in store/captures/<apple|google>/<device>/<language>/01.png..., a raw Google Play feature graphic (1024x500) and store/preview/apple/<iphone|ipad>/<language>.mp4 (15 to 30 s, H.264, as the App Store asks). It draws no frame or caption: you make the final store images from these, at the same size, in store/screenshots/ (what the store tool uploads). Sizes come from the official store docs (guide('store_capture')). Returns every file with its size and a few pictures to check.")]
    async fn store_capture(&self, Parameters(a): Parameters<At<StoreCaptureArgs>>) -> CallToolResult {
        let root = match self.at(a.project) { Ok(r) => r, Err(e) => return out(Err(e)) };
        history::touch_mcp(&root, "store_capture");
        let g = a.args;
        if let Some(c) = &g.capture && let Err(e) = forja_core::ops::write(&root.join(forja_core::capture::FILE), &serde_json::to_string_pretty(c).unwrap_or_default()) { return out(Err(e)); }
        let only = crate::capture::Only { devices: g.devices, languages: g.languages, preview: g.preview, screenshots: g.screenshots };
        let r2 = root.clone();
        let rep = slow(move || crate::capture::run(&r2, only)).await;
        // Uma foto por aparelho (a primeira, no primeiro idioma), reduzida, para conferir sem abrir os arquivos.
        let picks: Vec<PathBuf> = rep.as_ref().ok().and_then(|r| r["files"].as_array()).into_iter().flatten()
            .filter(|f| f["file"].as_str().is_some_and(|p| p.ends_with("01.png") || p.contains("feature_graphic")))
            .filter_map(|f| f["file"].as_str().map(|p| root.join(p))).take(4).collect();
        let mut res = out(rep);
        for p in picks {
            let Ok(img) = image::open(&p) else { continue };
            let mut b = std::io::Cursor::new(vec![]);
            if img.resize(720, 720, image::imageops::FilterType::Triangle).write_to(&mut b, image::ImageFormat::Png).is_ok() {
                res.content.push(ContentBlock::image(base64::engine::general_purpose::STANDARD.encode(b.into_inner()), "image/png"));
            }
        }
        res
    }

    #[tool(description = "Starts a match to play step by step: returns the screen picture and what is on it (objects and UI with center from 0 to 1). Then use play_step to advance with taps and buttons, looking at each step. Finish with play_stop.")]
    async fn play_start(&self, Parameters(a): Parameters<At<PlayStart>>) -> CallToolResult {
        let root = match self.at(a.project) { Ok(r) => r, Err(e) => return out(Err(e)) };
        history::touch_mcp(&root, "play_start");
        let p = a.args;
        with_images(slow(move || session::start(&root, p.scene, p.seed, p.screen, p.language)).await)
    }

    #[tool(description = "Advances a match: a few frames with inputs (touch, button, joystick), a tap on the center of a button or object by id (tap), camera switches (shots), scene changes and expressions to check. Returns the picture and what is on screen at the last frame, the variables and the errors. Changed a script or the scene midway? The next step already uses the new version.")]
    async fn play_step(&self, Parameters(a): Parameters<At<PlayStep>>) -> CallToolResult {
        let p = a.args;
        let st = session::Step { frames: p.frames, inputs: p.inputs, tap: p.tap, edits: p.edits, expect: p.expect, closeups: p.closeups, shots: p.shots };
        let id = p.session;
        with_images(slow(move || session::step(&id, st)).await)
    }

    #[tool(description = "Closes a match and returns its whole plan (works as the run plan to repeat it or turn it into a test). With video: true, films the whole match you played and returns the MP4 path.")]
    async fn play_stop(&self, Parameters(a): Parameters<At<PlayStop>>) -> CallToolResult {
        let p = a.args;
        let v = p.video.then(|| forja_core::Video { fps: p.fps.unwrap_or(30), ..Default::default() });
        out(slow(move || session::stop(&p.session, v)).await)
    }

    #[tool(description = "Builds the app: android (test APK), android_release (signed AAB for Google Play, needs the upload key), ios_simulator, ios_release (signed .ipa for the App Store, needs the distribution certificate and profile: the store plan makes them after approval), mac (Mac .app, signed only for this Mac), windows, linux or web (these three need tools installed first: doctor lists them). The first time takes a few minutes. Never publishes. Read guide('build') first.")]
    async fn build(&self, Parameters(a): Parameters<At<Build>>) -> CallToolResult {
        let root = match self.at(a.project) { Ok(r) => r, Err(e) => return out(Err(e)) };
        history::touch_mcp(&root, "build");
        out(slow(move || mobile::build(&root, a.args.target)).await)
    }

    #[tool(description = "Adds to the game project the pipeline that builds the app in the cloud: github (GitHub Actions, .github/workflows/forja.yml) or codemagic (codemagic.yaml). Only writes the file and lists the secrets to register; publishes nothing. Read guide('ci') first.")]
    async fn ci_setup(&self, Parameters(a): Parameters<At<CiSetup>>) -> CallToolResult { self.on("ci_setup", a.project, |r| crate::ci::setup(r, a.args.service, a.args.forja_ref, a.args.force)) }

    #[tool(description = "Checks whether the computer has what it needs to build the app (Android SDK, NDK, Java, Xcode, Rust targets; with a target, also mac, windows, linux or web). Returns what is missing and how to fix it.", annotations(read_only_hint = true))]
    async fn doctor(&self, Parameters(d): Parameters<Doctor>) -> CallToolResult { out(slow(move || Ok(doctor::report(d.target))).await) }
}

#[tool_handler]
impl ServerHandler for Forja {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build()).with_instructions("Forja: a mobile game engine run by AI. Start with guide(topic: overview).")
    }
}

/// Project folder asked for by the AI. Only valid inside the server root: the AI does not read or write outside it.
fn project_dir(root: &Path, p: Option<PathBuf>) -> Result<PathBuf, String> {
    let Some(p) = p else { return Ok(root.to_path_buf()) };
    let rel = if p.is_absolute() { p.strip_prefix(root).map(Path::to_path_buf).unwrap_or(p) } else { p };
    if rel.as_os_str().is_empty() || rel == Path::new(".") { return Ok(root.to_path_buf()); }
    let s = rel.to_str().ok_or("invalid path: use plain letters in the folder name")?;
    forja_core::ops::inside(root, s).map_err(|e| format!("{e}. The server only works inside {}", root.display()))
}

pub async fn serve(root: PathBuf) -> Result<(), String> {
    let root = root.canonicalize().map_err(|e| format!("folder {}: {e}", root.display()))?;
    let s = Forja { root }.serve(rmcp::transport::stdio()).await.map_err(|e| e.to_string())?;
    s.waiting().await.map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_stays_inside_root() {
        let root = Path::new("/p/jogos");
        assert_eq!(project_dir(root, None).unwrap(), root);
        assert_eq!(project_dir(root, Some(".".into())).unwrap(), root);
        assert_eq!(project_dir(root, Some("meu_jogo".into())).unwrap(), root.join("meu_jogo"));
        assert_eq!(project_dir(root, Some("/p/jogos/meu_jogo".into())).unwrap(), root.join("meu_jogo"));
        for bad in ["/Users/thiago", "../fora", "meu_jogo/../../fora", "/p/jogos/../fora", "/p/jogosx"] {
            let e = project_dir(root, Some(bad.into())).unwrap_err();
            assert!(e.contains("invalid path"), "{bad}: {e}");
        }
    }
}
