<p align="center">
  <img src="docs/img/icon.png" width="128" alt="Forja icon">
</p>

<h1 align="center">Forja</h1>

<p align="center">
  <b>Mobile game engine in Rust, made for building games together with your AI.</b><br>
  Desktop editor, JSON scenes, Rhai scripts, physics and app builds for Android and iPhone.
</p>

<p align="center">
  <a href="LICENSING.md"><img alt="License: engine MIT or Apache-2.0, editor GPL-3.0" src="https://img.shields.io/badge/license-engine%20MIT%2FApache--2.0%20%7C%20editor%20GPL--3.0-blue"></a>
  <img alt="Rust 1.100" src="https://img.shields.io/badge/rust-1.100-orange">
  <img alt="Bevy 0.20" src="https://img.shields.io/badge/bevy-0.20-232326">
  <img alt="Status: in development" src="https://img.shields.io/badge/status-in%20development-yellow">
</p>

> Forja is a free and open source mobile game engine written in Rust. It has a
> desktop editor inspired by the Unity workflow (scenes, components, scripts, play mode, mobile builds),
> plain-text projects (JSON scenes, Rhai scripts) and a built-in MCP server, so an AI such as Claude Code
> or Codex can build, test and fix games alongside you.

---

![Forja editor: test scene, hierarchy and inspector](docs/img/scene.png)

## Why Forja

- **Made to work with AI.** The whole project is text: scenes in JSON and logic in Rhai. The AI
  connects through MCP, creates and changes objects, writes scripts, plays the game without a window and checks the
  result. What it changes shows up in the editor right away, and **⌘Z undoes it**.
- **A familiar workflow.** If you have used Unity, you will feel at home: hierarchy, inspector, components, scene and game,
  Play/Pause/Stop, move/rotate/scale (W/E/R).
- **Made for phones.** The same project builds the Android app (APK for testing and AAB for
  Google Play) and the app for the iPhone simulator, with joystick, buttons, text and bars ready
  for touch screens. Real iPhones and sending to the stores are in progress.
- **Fast every day.** Rust + Bevy, avian3d physics, scripts with time and memory limits.
  Playing, stopping and changing a script while the game is playing take milliseconds (see below).
- **Free, and your game is yours.** The engine inside the game is MIT or Apache-2.0, so a game can be closed and sold.
  The editor and the tools are GPL-3.0-or-later ([LICENSING.md](LICENSING.md)).

## Forja × Unity

Same stress scene (1500 objects, 600 bodies with physics, 300 spinning by script), same machine
(Apple M5 Max). Forja measured again on 17/12/2026 (development profile, median of 5 rounds);
Unity 6000.6.3f1 measured on 16/12/2026, default options, new project.

| What you do | Forja | Unity | Who wins |
|---|---|---|---|
| Open the editor with the project | 0.38 s | 3.7 s | **Forja, ~10x** |
| Press Play | 19 ms | 990 ms | **Forja, ~52x** |
| Stop and go back to editing | 8 ms | 95 ms | **Forja, ~12x** |
| Save a script while the game is playing → effect on screen | 62 ms, without restarting the game | 1.9 s, recompiles and reloads | **Forja, ~31x** |
| Change made by the AI → shows up in the editor | 3 ms | no built-in equivalent | **Forja** |
| Build the APK after changing a script | 0.6 s² | 21 s | **Forja, ~35x** |
| Build the APK again, with no changes | 0.03 s² | 1.7 s | **Forja, ~57x** |
| Build the APK for the first time | 68 s | 57 s | Unity, slightly |
| Idle editor, CPU use | 0.1% | 1.9% | **Forja, ~19x** |
| Game with 1500 objects, time per frame | 3.8 ms¹ | 3.3 ms | Unity, ~15% |

1. Measured on 17/12/2026 with the code from main in release mode, without the monitor's frame cap, drawing every
   frame at 900x1600 at medium quality, which is the editor's quality (`forja run`, 600 frames, median of 5 rounds;
   p95 5.2 ms; at high quality, 3.8 ms). Before: 6.9 ms with the 144 Hz cap and 4.8 ms in release mode
   without the cap. What changed: lighter physics and scripts (only objects that need it work out contacts) and medium quality
   in the editor. Scripts cost 0.5 ms and physics 0.6 ms per frame. The Mac was busy with other builds;
   Unity was measured with it free. The measurement inside the editor window is still missing.
2. Measured on 17/12/2026 on a small test project, 3 times each (before: 5 s in both cases). With no changes, Forja
   returns the APK that already exists. When a scene, script, image or sound changed, it swaps only those files inside the
   APK and signs it again, without Gradle. Swapping an image also takes 0.6 s. Icon, version and permissions
   still go through Gradle, with the daemon already open (1.1 to 1.8 s). The store AAB only benefits from the
   "no changes" case. Details in [docs/BUILD_PIPELINE.md](docs/BUILD_PIPELINE.md) §11c.

**Large project** (scene with 10,000 objects, 61 scenes, 200 scripts): scripts cost 0.44 ms per frame
with 20,000 objects, checking the whole project takes 0.14 s and changing 1 object through the AI ~30 ms. The cost
depends on what changed, not on the size of the project ([docs/LIGHTWEIGHT.md](docs/LIGHTWEIGHT.md)).
Conditions, notes and full numbers in [docs/BENCH.md](docs/BENCH.md).

## Screens

| Start screen: new game, open, connect AI and recent | Game playing inside a phone screen |
|---|---|
| ![Forja start screen](docs/img/start.png) | ![Game tab with the test scene playing](docs/img/playing.png) |

| Code with highlighting, autocomplete and errors on the line | AI panel: what it changed, with View and Undo |
|---|---|
| ![Code editor](docs/img/code.png) | ![AI panel](docs/img/ai.png) |

| Build app: test APK, store AAB, iPhone app and See on phone |
|---|
| ![Build app panel](docs/img/build.png) |

## Videos made by the engine itself

The AI sets up the scene, brings it to life (driving, walking, flying, chasing, running away), picks the camera angles and records the
vertical video with sound in one command, without opening a window. Click the preview to open the video with sound.

The example games are kept outside this repository, in `forja-exemplos` (Forja does not come with a game inside).

## Scene effects

Light with time of day, sky and fog, ready-made visual styles, particles and a cinema camera. Each effect has
a measured cost and low, medium (phone) and high (computer) quality. Details in [docs/EFFECTS.md](docs/EFFECTS.md).

| Day | Sunset | Night | Retro |
|---|---|---|---|
| ![Day style](docs/img/effects/day_high.jpg) | ![Sunset style](docs/img/effects/sunset_high.jpg) | ![Night style](docs/img/effects/night_high.jpg) | ![Retro style](docs/img/effects/retro_high.jpg) |

| Particles: fire, sparks, smoke, explosion and rain | Camera: fade in from black, follow, shake, zoom and camera switch |
|---|---|
| ![Particles](docs/img/effects/particles.jpg) | ![Camera in 9 frames](docs/img/effects/camera.jpg) |

## What it has so far

| Area | Features |
|---|---|
| Editor | start screen with recent projects, hierarchy with drag and drop, rename (F2) that also fixes the scripts, search, inspector built from the component schema, undo/redo, Files panel with trash, console and Problems with a link to the line |
| Scene | free camera, move/rotate/scale handles, grid, clickable orientation axes, focus on selection (F) |
| Game | Game tab inside a phone screen (iPhone, Android, iPad), portrait or landscape |
| Code | multiple tabs, Rhai highlighting, find and replace, go to line, autocomplete with the signature of each function, warning for functions that don't exist |
| Components | `mesh`, `model` (glTF), `sprite`, `tilemap`, `light`, `camera`, `camera_rig`, `camera_rail`, `visual`, `rigidbody`, `collider`, `vehicle`, `joint`, `nav_agent`, `script`, `audio`, `particles`, `trail`, `timeline`, `text`, `button`, `joystick`, `bar` |
| Effects | light with time of day and target (dragging the sun changes the light), flickering torches, gradient or atmosphere sky, fog, Day/Sunset/Night/Retro styles, layered particles (fire, smoke, sparks, dust, rain, explosion, water) |
| Camera and animation | smooth follow, shake, zoom, camera switch, fade, camera rail; 15 motion curves, tweens for position/rotation/scale/color/light/transparency, timeline with keyframes; animations made by AI for any character, model or object (`animation` tool and `forja animation`: ready-made walk, run, idle, jump and wave, or your own keyframes, with pictures to check) |
| 3D models | brings in FBX, OBJ, STL and glTF (`model_import`); makes props, furniture, machines and buildings from a short text (`model_sculpt` tool, `forja sculpt`): the AI writes it, sliders change its measures and the mouse pulls, borders and rounds its faces in the Scene tab, with the game open |
| Game features | 2D with frame-by-frame animation and tile maps, enemies that find their way, multiple languages, fade out |
| AI | MCP server (`forja mcp`) with 25 tools: create a project, read and edit scenes, files with trash, scripts, check, play step by step, see the screen and its elements, screenshots and video with sound, history and undo, build and pipeline |
| Build app | Android APK for testing, signed AAB for Google Play, app for the iPhone simulator, project icon and version, pipeline on GitHub Actions or Codemagic (`forja ci`), computer check-up (`forja doctor`) |
| Phone services | ads, purchases, sign-in with Google and Apple, Analytics, Crashlytics, Remote Config, rating window and notifications set by the game: the official library of each one goes into the Android and iPhone app only when the game turns it on ([`docs/MOBILE_SERVICES.md`](docs/MOBILE_SERVICES.md)); on the computer, simulated |
| Tests | `forja run` plays without a window following a test plan (or a bot) and checks expressions; same seed, same result; `forja bench grande` measures a project with 10,000 objects |

In progress: test mode on the emulator with live changes (See on phone), cinematic videos
made by the AI (camera shots, cars that follow a planned route), effect inspectors in the editor and
notifications sent by a server.

## Getting started

### Requirements

- macOS (tested on Apple Silicon). Linux and Windows are not tested yet.
- [Rust](https://rustup.rs) installed with `rustup`. The right version (1.100.1) is picked automatically
  by `rust-toolchain.toml`.
- For Android: Android Studio with SDK and NDK, Java 17+ and `cargo-ndk`.
- For iPhone: Xcode.
- `forja doctor` tells you what is missing on your computer and how to fix it.
- Accounts, keys and stores (Apple, Google Play, phone on a cable): step by step in
  [`docs/guides/`](docs/guides/README.md).

### Start the editor

```sh
git clone https://github.com/othiagobruno/forja.git
cd forja
make dev                       # builds, opens the editor on the start screen and reopens it when commits stop coming in
```

Other ways:

```sh
make dev P=test_scenes/basic        # opens a project directly (here, the basic test scene)
make dev-arquivos              # reopens on every saved file
cargo run -p forja_editor -- test_scenes/basic
make app                       # builds dist/Forja.app
INSTALL=1 make app             # builds it and installs it in /Applications
```

**Releases:** every tag `v*` pushed to GitHub runs the "Forja - release" workflow
(`.github/workflows/release.yml`). It publishes a release with Forja.app for Mac (Apple chip) and the ready
engine that the games' pipelines use ([docs/BUILD_PIPELINE.md](docs/BUILD_PIPELINE.md), section 9.1), each with its
SHA-256. Every release takes a new number: change `version` in `Cargo.toml`, run `cargo update --workspace`, commit
and push, then use the same number in the tag. `forja --version` and the app show it:

```sh
git tag v0.2.0 && git push origin v0.2.0
```

### Connect your AI

In the editor, click **Connect AI** and copy the command. It looks like this:

```sh
claude mcp add forja -- /caminho/para/forja -p /caminho/do/jogo mcp   # Claude Code
codex mcp add forja -- /caminho/para/forja -p /caminho/do/jogo mcp    # Codex
```

Then just ask, for example: *"create a level with 10 coins and an enemy that patrols"*.

### Command line

The output is always JSON (exit code 0 = OK, 1 = problem).

```sh
forja -p mygame new "My Game" com.studio.mygame  # creates the project in the mygame folder
forja -p mygame info                      # scenes and files
forja -p mygame guide script              # script manual
forja -p mygame check                     # checks scenes and scripts
forja -p mygame run '{"frames": 300}'     # plays 5 s without a window and returns errors and screenshots
forja -p mygame play                      # opens the game in a window
forja -p mygame textures                  # compresses the textures: less video memory in play and run
forja -p mygame build android             # builds the APK for testing (or ios_simulator)
forja -p mygame signing --keystore ~/AndroidKeys/mygame.jks --alias upload  # Google Play key
forja -p mygame build android_release     # builds the signed AAB for Google Play (does not send it)
forja doctor                               # what the computer is missing to build the app
forja -p mygame mcp                       # MCP server for the AI
```

## What a project looks like

```
mygame/
├── forja.json              name, package ID, version, orientation, start scene, icon
├── scenes/main.scene.json  objects with position, rotation, scale and components
├── scripts/*.rhai          game logic
├── images/ models/ sounds/ files used by the game
└── .forja/                 generated (builds, AI history); kept out of git
```

A Rhai script (a coin that spins and floats):

```rust
fn on_start() { this.y = position(this.id).y; this.t = position(this.id).x; }
fn on_update(dt) {
    this.t += dt;
    let p = position(this.id);
    set_position(this.id, p.x, this.y + (this.t * 3.0).sin() * 0.12, p.z);
    set_rotation(this.id, 90, this.t * 140.0, 0);
}
```

## Architecture

| Crate | Role |
|---|---|
| `forja_core` | project and scene model, editing with JSON Merge Patch, validation, history, script API table, real-time hub; no Bevy |
| `forja_runtime` | the game while it plays: Bevy 0.20, avian3d physics, Rhai scripts, touch input, interface, effects |
| `forja_editor` | the desktop app (bevy_egui) with the Brasa design system |
| `forja_player` | the game player for desktop, Android and iPhone |
| `forja_cli` | the `forja` binary: command line, MCP server and mobile build |

Design documents are in [`docs/`](docs/): design system, interface plan, UX flows,
texts, test plan, real time and mobile services. The guides for people who use Forja are in
[`docs/guides/`](docs/guides/README.md).

## Contributing

1. Before each push, run `make check` (`cargo check`, `cargo test` and
   `cargo clippy -- -D warnings`). Nothing goes in with a clippy warning.
2. Small commits, with the message starting with the area: `editor:`, `core:`, `runtime:`, `cli:`,
   `player:`, `docs:`, `test:`.
3. Interface in Brazilian Portuguese, with the texts from the catalog [`docs/TEXTS.md`](docs/TEXTS.md)
   and the colors and sizes from `ds::tokens`.
4. Visual changes come with screenshots from the test plan (`FORJA_EDITOR_TEST=pasta forja_editor test_scenes/basic`).

By contributing, you agree that your contribution is licensed under the license of the part you change
([LICENSING.md](LICENSING.md)).

## License

Copyright (C) 2026 Thiago Bruno Miranda and Forja contributors.

**Your game is yours: you can sell it and keep its code closed.**

| Part | License |
|---|---|
| What goes inside the game: `forja_core`, `forja_runtime`, `forja_player`, `templates/` | [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), you choose |
| Library copied into your project: materials, particles, styles, shaders, terrain | [CC0-1.0](LICENSE-CC0), free use |
| The tools: editor, `forja` command line and MCP server, model importer | [GPL-3.0-or-later](LICENSE) |

The full map, with platform SDKs and what the tools write, is in [LICENSING.md](LICENSING.md). Forja comes
**without any warranty**; see each license for details.

### Third-party components

| Component | License |
|---|---|
| [Bevy](https://bevyengine.org), [egui](https://github.com/emilk/egui) / bevy_egui, [avian3d](https://github.com/Jondolf/avian), [Rhai](https://rhai.rs) and the other crates in `Cargo.lock` | MIT and/or Apache-2.0 (each crate includes its own) |
| [Phosphor](https://phosphoricons.com) icons (via `egui-phosphor`) | MIT |
| Inter and JetBrains Mono fonts (`crates/forja_editor/assets/fonts`) | SIL Open Font License 1.1 |
| Nunito font (`crates/forja_runtime/assets`) | SIL Open Font License 1.1 |

The font licenses are next to each font file. Every game build carries the notices of the libraries inside it, in
`assets/THIRD_PARTY_NOTICES.txt`.
