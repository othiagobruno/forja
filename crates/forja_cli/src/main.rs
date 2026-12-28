//! `forja`: linha de comando e servidor MCP. A saida e sempre JSON; codigo de saida 0 = certo, 1 = problema.
mod animation;
mod api;
mod capture;
mod ci;
mod desktop;
mod device;
mod doctor;
mod files;
mod geometry;
mod iphone;
mod iphone_packs;
mod mcp;
mod mobile;
mod native;
mod prebuilt;
mod project;
mod publish;
mod quick;
mod screens;
mod sculpt;
mod session;
mod signing;
mod store;
mod textures;
use clap::{Parser, Subcommand};
use serde_json::{Value, json};
use std::{io::Read, path::PathBuf};

#[derive(Parser)]
#[command(name = "forja", version, about = "Mobile game engine made for AI")]
struct Cli {
    /// Project folder
    #[arg(short, long, global = true, default_value = ".")]
    project: PathBuf,
    #[command(subcommand)]
    cmd: Cmd,
}
#[derive(Subcommand)]
enum Cmd {
    /// Create a project
    New { name: String, bundle_id: String },
    /// Settings, scenes and files
    Info,
    /// Manual: overview, script, components, object, settings, run, prefab or a component
    Guide { #[arg(default_value = "overview")] topic: String },
    /// Read a scene or some of its objects
    Scene { name: String, ids: Vec<String> },
    /// Edit a scene. JSON with scene, upsert, remove and settings; "-" reads from standard input
    Edit { json: String },
    /// Calculate the reflection probes of a scene (probes/<scene>/<id>.probe)
    Probes { scene: String },
    /// Prefabs: JSON with action (list, open, create, place, changes, apply, revert, edit) and its fields; "-" reads from standard input
    Prefab { json: String },
    /// Create animations for a character, a model or any object: JSON with action (inspect, library, create, get, preview)
    /// and its fields; "-" reads from standard input. Read `forja guide animation`
    Animation { json: String },
    /// Bring 3D models into models/ as .glb: fbx, obj, stl, glb (and blend, dae, 3ds, ply with Blender).
    /// Several Mixamo FBX files (character and animations) become one model, one animation per file
    Import {
        files: Vec<PathBuf>,
        /// Path in the project, like models/hero.glb. Without it, models/<character name>.glb
        #[arg(long)] to: Option<String>,
        /// Keep animations that move on their own (root motion) in place
        #[arg(long)] in_place: bool,
        /// Extra scale (the file unit already turns into meters)
        #[arg(long)] scale: Option<f32>,
        /// Half turn to face -Z (default: only models with a skeleton); --turn-around false turns it off
        #[arg(long)] turn_around: Option<bool>,
    },
    /// 3D models written as text (models/<name>.sculta builds models/<name>.glb): JSON with action (list, get, write, set,
    /// build) and its fields; "-" reads from standard input. Read `forja guide sculpt`
    Sculpt { json: String },
    /// Save a script; the code comes from standard input
    Script { path: String },
    /// Check all scenes and scripts
    Check,
    /// Latest changes made by the AI or the command line
    History { #[arg(default_value_t = 20)] limit: usize },
    /// Undo a change from the history by its number
    Undo { seq: u64 },
    /// Play without a window, following a JSON plan; "-" reads from standard input
    Run { #[arg(default_value = "{}")] plan: String },
    /// Measure the engine with the stress scene (no window): load and frame time, physics and scripts
    Bench {
        /// "grande" (large): measure check, edit and play on a project with 10,000 objects, 61 scenes and 200 scripts.
        /// "midia" (media): scale test with many models, textures and sounds, played on the graphics card
        #[arg(value_parser = ["grande", "midia"])] kind: Option<String>,
        /// With "grande" or "midia": keep the project in this new folder instead of deleting it at the end
        #[arg(long, requires = "kind")] keep: Option<PathBuf>,
        /// With "midia": how many .glb models, textures and sounds the project has
        #[arg(long, default_value_t = 80)] models: u32,
        #[arg(long, default_value_t = 900)] textures: u32,
        #[arg(long, default_value_t = 250)] sounds: u32,
        #[arg(long, default_value_t = 1500)] objects: u32,
        #[arg(long, default_value_t = 600)] bodies: u32,
        #[arg(long, default_value_t = 300)] scripts: u32,
        #[arg(long, default_value_t = 600)] frames: u32,
    },
    /// Open the game in a window
    Play,
    /// Prepare the textures of 3D objects for the video card of this computer (BC7, or ASTC on a Mac with Apple's chip). play,
    /// run and the editor use them in the place of the images: 4 times less video memory or better, and faster loading. The
    /// project does not change, and only what changed is made again
    Textures,
    /// Build the app
    Build {
        target: mobile::Target,
        /// One JSON line per event (stage, progress, log) while building; the result comes on the last line
        #[arg(long)]
        stream: bool,
    },
    /// Check that this computer has what it needs to build the app (Android SDK, Xcode, Rust) and say how to fix what is missing
    Doctor { target: Option<mobile::Target> },
    /// Check that the engine of a Forja release, in the folder FORJA_PREBUILT, serves the app of this project. With that folder set,
    /// `forja build` puts the ready engine in the app and never compiles it. For CI (docs/BUILD_PIPELINE.md)
    Prebuilt {
        #[arg(required_unless_present = "services")] targets: Vec<mobile::Target>,
        /// Compile the engine into the folder. Only to make a Forja release (scripts/prebuilt.sh pack)
        #[arg(long)] make: bool,
        /// With --make: put the players of this folder in it, and compile nothing (scripts/prebuilt.sh player)
        #[arg(long, requires = "make", value_name = "FOLDER")] players: Option<PathBuf>,
        /// Compile the phone services of the iPhone app with the Xcode of this computer, once with none and once with all of them.
        /// Nothing stays. Only to check a Forja release: the pipeline of each game compiles its own
        #[arg(long)] services: bool,
    },
    /// See on phone (Test mode): start the Android emulator, install the test app only when the engine
    /// changes and connect it to the open editor (or to `forja live`): scenes, scripts, images and sounds update there right away.
    /// --restart sends the game back to the start; --stop turns it off (with --close-emulator it also closes the emulator)
    Device {
        target: mobile::Target,
        #[arg(long)] stream: bool,
        #[arg(long)] restart: bool,
        #[arg(long)] stop: bool,
        #[arg(long, requires = "stop")] close_emulator: bool,
    },
    /// Live updates without the editor: open the project port and send what changes on disk, until Ctrl-C
    Live,
    /// Add to the game project the pipeline that builds the app on GitHub Actions or Codemagic (it only writes the
    /// file; it publishes nothing). --forja-ref is the tag of the Forja release that builds the app, like v1.2.3
    Ci { service: ci::Service, #[arg(long)] forja_ref: Option<String>, #[arg(long)] force: bool },
    /// Android upload key (kept outside the project; the password goes in the macOS Keychain). With no arguments, shows what is missing.
    /// --password-stdin reads the password from standard input and saves it in the Keychain (never on the command line).
    /// Apple: --apple-team, --apple-key (.p8 outside the project), --apple-issuer and --apple-key-id; empty text deletes
    Signing {
        #[arg(long)] keystore: Option<PathBuf>,
        #[arg(long)] alias: Option<String>,
        #[arg(long)] password_stdin: bool,
        #[arg(long)] apple_team: Option<String>,
        #[arg(long)] apple_key: Option<PathBuf>,
        #[arg(long)] apple_issuer: Option<String>,
        #[arg(long)] apple_key_id: Option<String>,
    },
    /// Project settings (name, bundle_id, version, orientation, start_scene, icon), checked.
    /// With --set, changes only the fields in the JSON ("-" reads from standard input); icon: null removes the icon
    Project { #[arg(long)] set: Option<String> },
    /// Store screenshots and App Store preview video made by playing (store/capture.json)
    Capture {
        /// Only these devices (iphone_6_9, iphone_6_5, iphone_6_3, ipad_13, phone, tablet_7, tablet_10, feature_graphic, iphone, ipad)
        #[arg(long, value_delimiter = ',')] devices: Vec<String>,
        /// Only these languages
        #[arg(long, value_delimiter = ',')] languages: Vec<String>,
        /// Skip the preview video
        #[arg(long)] no_preview: bool,
        /// Only the preview video
        #[arg(long)] only_preview: bool,
    },
    /// App stores (Google Play and App Store Connect): saved credentials. Nothing reaches a store without approval
    Store { #[command(subcommand)] cmd: StoreCmd },
    /// Minimal multiplayer room server for local tests (protocol in docs/MULTIPLAYER.md). Runs until stopped
    RoomServer {
        /// Address to listen on. 0.0.0.0:7777 lets phones on the same Wi-Fi join
        #[arg(long, default_value = "127.0.0.1:7777")] addr: String,
    },
    /// Rooms of a multiplayer room server and who is in each one
    Rooms {
        #[arg(long, default_value = "ws://127.0.0.1:7777")] url: String,
        /// Opens a room with this name that stays while empty
        #[arg(long)] open: Option<String>,
    },
    /// MCP server
    Mcp,
}
#[derive(Subcommand)]
enum StoreCmd {
    /// Save a store credential by name. The secret goes to the macOS Keychain (or ~/.forja/credentials, mode 600) and never shows again
    Login { #[command(subcommand)] which: Login },
    /// Check a saved credential with a read-only call to the store
    Check { name: String },
    /// List saved credentials: names, kind and account, never secrets
    List,
    /// Delete a saved credential
    Remove { name: String },
    /// Store page and publishing: JSON with action (init, validate, status, categories, checklist, data_safety_import,
    /// plan, push, upload, release, submit); "-" reads from standard input. Nothing reaches a store without a plan's confirm code
    Run { json: String },
    /// Compare the project with a store (google or apple) and list the exact changes, each with an id. Nothing is sent
    Plan {
        #[arg(default_value = "google")] store: String,
        #[command(flatten)] what: StoreWhat,
    },
    /// Send only the actions approved from the plan (their ids, comma separated). If the store changed since the plan, nothing is sent
    Push {
        #[arg(default_value = "google")] store: String,
        #[command(flatten)] what: StoreWhat,
        #[arg(long, value_delimiter = ',', required = true)] approve: Vec<String>,
    },
}
#[derive(clap::Args)]
struct StoreWhat {
    /// Saved credential name (default: the store name)
    #[arg(long)] credential: Option<String>,
    /// Google Play track: internal, closed, open or production
    #[arg(long, default_value = "internal")] track: String,
    /// Google Play: share of people who get the release, from 0 to 1
    #[arg(long, default_value_t = 1.0)] rollout: f64,
    /// App Store: TestFlight groups that get the build (comma separated)
    #[arg(long, value_delimiter = ',')] testflight: Vec<String>,
    /// App Store: send the version to App Review
    #[arg(long)] submit: bool,
}
/// Plano ou envio numa loja, com o que o projeto quer.
fn store_run(root: &std::path::Path, v: &store::cred::Vault, s: &str, w: StoreWhat, approve: Option<&[String]>) -> api::Res {
    let cred = w.credential.clone().unwrap_or_else(|| s.to_string());
    match s {
        "google" => { let want = store::play::want_from_project(root, &w.track, w.rollout)?; match approve { Some(a) => store::play::push(v, &cred, &want, a), None => store::play::plan(v, &cred, &want) } }
        "apple" => { let want = store::apple::want_from_project(root, w.testflight, w.submit)?; match approve { Some(a) => store::apple::push(v, &cred, &want, a), None => store::apple::plan(v, &cred, &want) } }
        _ => Err(format!("unknown store '{s}': use google or apple")),
    }
}
#[derive(Subcommand)]
enum Login {
    /// Google Play: the service account JSON key file (docs/guides/store-credentials.md)
    Google {
        #[arg(long)] json: PathBuf,
        #[arg(long, default_value = "google")] name: String,
    },
    /// A plain secret, like the password of the demo account for Apple's review. Type it on standard input (never as an argument)
    Password { #[arg(long)] name: String },
    /// App Store Connect: the API key (.p8) with its key id and issuer id (docs/guides/store-credentials.md)
    Apple {
        #[arg(long)] key: PathBuf,
        #[arg(long)] key_id: String,
        #[arg(long)] issuer: String,
        #[arg(long, default_value = "apple")] name: String,
    },
    /// App Store: a distribution certificate you already have (.p12). Type its password on standard input. Saved as <name>-distribution
    AppleCert {
        #[arg(long)] p12: PathBuf,
        #[arg(long, default_value = "apple")] name: String,
    },
}
fn input(s: String) -> Result<String, String> {
    if s != "-" { return Ok(s); }
    let mut b = String::new();
    std::io::stdin().read_to_string(&mut b).map_err(|e| e.to_string())?;
    Ok(b)
}
fn parse<T: serde::de::DeserializeOwned>(s: String) -> Result<T, String> { serde_json::from_str(&input(s)?).map_err(|e| format!("Invalid JSON: {e}")) }

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let c = Cli::parse();
    let p = c.project;
    let r: api::Res = match c.cmd {
        Cmd::New { name, bundle_id } => api::create(&p, &name, &bundle_id),
        Cmd::Info => api::info(&p),
        Cmd::Guide { topic } => api::guide(&topic),
        Cmd::Scene { name, ids } => api::scene_get(&p, &name, &ids),
        Cmd::Edit { json } => parse(json).and_then(|e| api::scene_edit(&p, "cli", e)),
        Cmd::Probes { scene } => api::probes(&p, &scene),
        Cmd::Prefab { json } => parse(json).and_then(|e| api::prefab(&p, "cli", e)),
        Cmd::Animation { json } => parse(json).and_then(|e| animation::animation(&p, "cli", e)),
        Cmd::Import { files: list, to, in_place, scale, turn_around } => {
            let list: Vec<PathBuf> = list.into_iter().map(|f| if f.is_absolute() { f } else { std::env::current_dir().map(|d| d.join(&f)).unwrap_or(f) }).collect();
            files::import(&p, "cli", &list, to.as_deref(), forja_import::Options { in_place, scale, turn_around, ..Default::default() })
        }
        Cmd::Sculpt { json } => parse(json).and_then(|e| sculpt::sculpt(&p, "cli", e)),
        Cmd::Script { path } => input("-".into()).and_then(|s| api::script_write(&p, "cli", &path, &s)),
        Cmd::Check => api::check(&p),
        Cmd::History { limit } => api::history(&p, limit),
        Cmd::Undo { seq } => api::undo(&p, "cli", seq),
        Cmd::Run { plan } => parse(plan).and_then(|x| api::run(&p, x)),
        Cmd::Bench { kind: Some(k), keep, models, textures, sounds, frames, .. } if k == "midia" =>
            api::bench_media(forja_core::bench::Media { models, textures, sounds }, keep.as_deref(), frames),
        Cmd::Bench { kind: Some(_), keep, .. } => api::bench_big(keep.as_deref()),
        Cmd::Bench { objects, bodies, scripts, frames, .. } => api::bench(forja_core::bench::Stress { objects, bodies, scripts }, frames),
        Cmd::Play => api::play(&p),
        Cmd::Textures => api::textures(&p),
        Cmd::Rooms { url, open } => forja_core::room::rooms(&url, open.as_deref(), false),
        Cmd::RoomServer { addr } => match forja_core::room::serve(&addr) {
            Ok(s) => {
                let host = addr.rsplit_once(':').map_or(addr.as_str(), |h| h.0);
                eprintln!("room server on ws://{host}:{} (Ctrl+C stops it)", s.port);
                loop { std::thread::sleep(std::time::Duration::from_secs(3600)); }
            }
            Err(e) => Err(format!("couldn't listen on {addr}: {e}")),
        },
        Cmd::Build { target, stream: false } => mobile::build(&p, target),
        Cmd::Build { target, stream: true } => mobile::build_with(&p, target, &mut |e| println!("{e}")),
        Cmd::Prebuilt { services: true, .. } => iphone::check(),
        Cmd::Prebuilt { targets, make, players, .. } => prebuilt::command(&p, &targets, make, players.as_deref()),
        Cmd::Doctor { target } => Ok(doctor::report(target)),
        Cmd::Device { target, stream, restart, stop, close_emulator } => {
            let a = if stop { device::Action::Stop { close: close_emulator } } else if restart { device::Action::Restart } else { device::Action::Open };
            device::act(&p, target, a, &mut |e| if stream { println!("{e}") })
        }
        Cmd::Live => device::live(&p),
        Cmd::Ci { service, forja_ref, force } => ci::setup(&p, service, forja_ref, force),
        Cmd::Signing { keystore, alias, password_stdin, apple_team, apple_key, apple_issuer, apple_key_id } => {
            let password = if password_stdin {
                let mut t = String::new();
                std::io::Read::read_to_string(&mut std::io::stdin(), &mut t).map(|_| Some(t.trim_end_matches(['\n', '\r']).to_string())).map_err(|e| e.to_string())
            } else { Ok(None) };
            password.and_then(|password| signing::command(&p, signing::Set { keystore, alias, apple_team, apple_key, apple_issuer, apple_key_id, password }))
        }
        Cmd::Project { set: None } => project::get(&p),
        Cmd::Project { set: Some(j) } => parse::<serde_json::Map<String, Value>>(j).and_then(|m| project::set(&p, &m)),
        Cmd::Capture { devices, languages, no_preview, only_preview } =>
            capture::run(&p, capture::Only { devices, languages, preview: !no_preview, screenshots: !only_preview }),
        Cmd::Store { cmd } => {
            let v = store::cred::Vault::from_env();
            match cmd {
                StoreCmd::Login { which: Login::Google { json, name } } => store::cred::login_google(&v, &name, &json),
                StoreCmd::Login { which: Login::Apple { key, key_id, issuer, name } } => store::cred::login_apple(&v, &name, &key, &key_id, &issuer),
                StoreCmd::Login { which: Login::Password { name } } => input("-".into()).and_then(|s| store::cred::login_password(&v, &name, s.trim_end_matches(['\n', '\r']))),
                StoreCmd::Login { which: Login::AppleCert { p12, name } } => input("-".into()).and_then(|s| store::cred::login_apple_cert(&v, &name, &p12, s.trim_end_matches(['\n', '\r']))),
                StoreCmd::Check { name } => store::cred::check(&v, &name),
                StoreCmd::List => Ok(store::cred::list(&v)),
                StoreCmd::Remove { name } => store::cred::remove(&v, &name),
                StoreCmd::Run { json } => parse(json).and_then(|e| publish::store(&p, "cli", e)),
                StoreCmd::Plan { store: s, what } => store_run(&p, &v, &s, what, None),
                StoreCmd::Push { store: s, what, approve } => store_run(&p, &v, &s, what, Some(&approve)),
            }
        }
        Cmd::Mcp => { if let Err(e) = mcp::serve(p).await { eprintln!("{e}"); std::process::exit(1); } return }
    };
    let (v, ok) = match r { Ok(v) => { let ok = v["ok"] != false; (v, ok) } Err(e) => (json!({"ok": false, "error": e}), false) };
    match v { Value::String(s) => println!("{s}"), v => println!("{v}") }
    std::process::exit(if ok { 0 } else { 1 });
}
