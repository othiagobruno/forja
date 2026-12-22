# Generic platform pieces

17/12/2026. Owner: Rodrigo. Goal: Forja has the pieces a complete mobile game needs (screens, materials,
shaders, particles, vehicles, sound, camera, animation, network, data, phone services, large games), all
**generic and configurable for any game** (`AGENTS.md`). Nothing for a specific game goes into the repository: each
game builds its own parts (effects, screens, cameras, rules) with scripts, data and presets on top of these pieces.

Standing rules: LEVE comes before everything (the commit states before/after). Each piece comes with a component in the schema,
functions in the single table (`script_api`), fields in the inspector, texts in the catalog (PT and EN), a neutral test scene and
a test in `forja run`. A new crate only with Rodrigo's ok and a license that fits its part (`LICENSING.md`). Nothing on a device, simulator
or store; emulator only in Test mode. Acceptance criteria: `GAME_FEATURES.md`, section "Generic pieces".

| # | Generic piece | Owner | Status |
|---|---|---|---|
| 1 | Screens: `image` (9-slice), `panel`, `list` with scrolling, `text_field`, `tabs`, show/hide groups, item tweens | André | done (proof `test_scenes/screens` scene list_and_tabs, with world pause, mouse wheel and scroll bar); missing: the phone keyboard (Mateus's native bridge) |
| 2 | Build screens by dragging in the editor | Fernanda | done: stopped, paused (fb2be06) and with the game running (item 24) |
| 3 | Screen styles and themes as project files (`styles/*.json`); neutral library that the editor copies into the project | Yasmin | done (proof `test_scenes/screens` scene styles, pictures approved by Lara; `docs/SCREEN_KIT.md`); missing: `make lightweight` of the idle editor (opens a window) |
| 4 | Full material, also per model part (color, metallic, roughness, clear coat, emissive, tint, texture, mask), changed by script per node or per `.glb` material; lights as normal components attached to nodes | Júlio | done |
| 5 | Project shader (`.wgsl`) with parameters in the inspector; examples (water, sky, puddle) as example files | Júlio | done: `shader` component, `set_shader_param`, 6 examples in `library/shaders`, proof in `test_scenes/shader` (EFFECTS.md) |
| 6 | Particles defined by project data (`particles/*.json`, all parameters open); neutral library copied into the project | Sabrina | done |
| 7 | Configurable vehicle: wheels (radius, width, camber, suspension, grip, drive, steering), engine and gears by curve, forces and grip from script, joints to hitch objects, 2-wheel balance | Dev Senior | done |
| 8 | Path graph with path following, avoidance and priority; reuse objects (pool); compute only near the camera | Dev Senior | done |
| 9 | Sound: pitch and volume per playing sound, mix loops, music read from the file a little at a time with smooth switching, volume channels | Dev Senior | done |
| 10 | Terrain from a height image with blended textures; LOD by distance | Sabrina | done (LOD: 20 thousand triangles versus 524 thousand without LOD; since 20/12 the engine makes the lighter versions by itself) |
| 11 | Camera attached to an object with an offset, orbit by touch, free camera, camera drawing into a screen image, screen picture (`screenshot`) | Renan | done |
| 12 | Animation: retarget between models, swappable animation sets, 2-bone IK | Heitor | done (proof in `test_scenes/animation`) |
| 13 | Network: HTTP and WebSocket from script, without blocking the frame | Caio | done |
| 14 | Project data in JSON with references validated by `check`; real date and time | Caio | done |
| 15 | Phone services: ads, purchases, analytics, crash, remote config, login, notifications, consent, rating | Mateus (native), Caio (script) | script done; native parts without an SDK done (notifications, asking for push, pause when another screen covers the game, d918b45); missing what needs an SDK and an account (ads, purchases, analytics, crash, remote config, login, consent, rating): answers `sem_sdk` |
| 16 | Sensors and native output: tilt, vibration, save to gallery, share | Mateus | done (seen in the emulator: tilt, vibration, gallery, share) |
| 17 | Large game: compressed textures, extra file packs, load on demand | Mateus | ASTC textures (dcce64e; of models and shaders too, and BC7 on computers, 20/12) and extra `install_time` packs (f5d0775) done; missing `fast_follow`/`on_demand`, loading and releasing packs from script, and the proof with a 1.5 GB AAB |
| 18 | Scale proof with a large generated project (many models, textures and sounds) | Thaís | done: `forja bench midia`, `scripts/bench-media.sh` (`escala` suite in the editor), measurements in docs/BENCH.md |
| 19 | Acceptance criteria in generic terms and PT/EN texts | Lara | done |
| 20 | Scene built around the camera: draw only what the camera sees (cut by the view on every kind of object, cut what is hidden behind something solid, on every quality and any graphics card), scene split into regions loaded and released by distance in the background, far objects sleep (physics, script, animation) | André (engine), Thaís (proof) | done (83f3ad3: 181 → 265 FPS, memory goes up and down with the camera) |

## Phase 2: complete the platform (user, 17/12: "let's go ahead with all of them")
Same rules as above (LEVE with before/after, generic, queue of 2 builds, neutral test scene, PT/EN texts).

| # | What is missing | Owner | Status |
|---|---|---|---|
| 21 | Large game, rest of 17: `fast_follow` and `on_demand` packs, local proof with a 1.5 GB AAB (bundletool, nothing uploaded) | Mateus | done: the 3 delivery types in `android.asset_packs`, the `asset-delivery` 2.3.0 library only in the Gradle of the game that uses it (SDK exception), Play limits in `check`, `forja project` and the build record (PIPELINE_BUILD §7.6); proof: unsigned 1.5 GB AAB validated by `bundletool` |
| 22 | Load and release packs from script (`pack_load`, `pack_unload`, progress, event when it finishes) | Caio (script), Mateus (native) | done: script by Caio; native side by Mateus (`ForjaPacks.java` with Play: `pack.states`, `pack.fetch`, `pack.remove`, `onPack` -> `packs::report`; the phone's file reader and sound go through `packs::find`). A real download from Play is not proven: it needs the app on Play |
| 23 | Phone keyboard in `text_field` (native bridge), proof in the Test mode emulator | Mateus | done on Android: the device keyboard (letters or numbers, `keyboard` field), limit when typing and pasting, Done confirms, Back closes without losing the text, the screen moves up when the keyboard covers the field; proof in the Test mode emulator in portrait and landscape (scene `test_scenes/screens/teclado`). iPhone waits for the iOS bridge |
| 24 | Build screens by dragging with the game running | Fernanda | done (cb4d28d): Build screen (⌘⇧M) while playing; an item outside the safe area gets a warning outline and a tag. LEVE: off 0, on while playing 0.08 ms |
| 25 | 2D tile map brush in the editor | Fernanda (Yasmin on design) | done (c80c3aa, approved by Yasmin): Paint, Erase, Fill, palette, Blocks movement, undo per stroke, stopped and playing; scene `test_scenes/tilemap`. Bucket 200×50 in 0.55 ms. Missing: the AI painting through MCP in < 100 ms (Caio) |
| 26 | Particle gallery with thumbnails in the editor | Sabrina (Yasmin on design) | done: grid in the inspector (In this project / Library, 2 rows and "+N") and a "See all" window with search and categories; name, description, group and thumbnail in the effect file; 22 Codex thumbnails at 224 px; open and idle, it asks for no frame; inspector 0.86 → 0.43 MB (`panels/effects.rs`, EFFECTS.md). Missing: animate on mouse hover (not in the design, LEVE) |
| 27 | Languages: `@chave` on screen switching right away, device language, picker in the Game tab | André (screen), Mateus (device), Fernanda (picker) | screen done (André): `@chave` in text, button, field, tabs, list and `set_text` (also with values) switches in the same frame as `set_language`; proof `test_scenes/screens` scene `idiomas` and `tests/languages.rs`. Device done (Mateus): phone language on open and when it changes with the game open, without a restart (Android), `sys-locale` on Mac, Windows, Linux and iPhone, languages read from the package on the phone; proof in the Test mode emulator. Picker done (Fernanda, f37a029): Game tab bar with "Device language" and the project languages, stopped and playing. Missing: iPhone (iOS bridge) |
| 28 | Project shader receives shadows and accepts textures in parameters | Júlio | done (EFFECTS.md, `test_scenes/shader` scene `texture`) |
| 29 | Physical sky that does not get too bright (exposure with the atmosphere on) | Júlio | done (EFFECTS.md, `test_scenes/light` scene `atmosphere`) |
| 30 | Pre-calculated light (lightmap) for large scenery, baked in the editor or in the build | André | done, optional; missing a proof on the device (`forja_runtime::bake`, `forja_bake`, `tests/baked_light.rs`, scene `test_scenes/baked_light`; measurement in BENCH.md). Button in the editor: Fernanda. 20/12: light grid, for what moves (`bake_grid.rs`, `light_grid.wesl`, `tests/light_grid.rs`) |
| 31 | Measure 30 animated characters in `forja run` | Heitor | done: 30 characters at 1920x1080 in 1.85 ms per frame (empty 1.45 ms, p95 2.24 ms); BENCH.md, `scripts/bench-animation.sh`, `test_scenes/animation` scene `thirty`. Missing: the editor (Thaís, 34) and the phone |
| 32 | Enemies walking on terrain (`nav_agent` with terrain) and measurement in `run` and in the editor | Dev Senior | done: height read straight from the grid (no ray and no body test where the slope is gentle), search with large cells for long paths and small cells for narrow passages, a target out of reach costs nothing, `nav_ms` in the `run` report and the editor's `walk` suite; 20 agents on routes of 200 to 460 m: 4 → 20 arrive, frame p50 4.1 → 0.8 ms (BENCH.md). Missing: agents moving around each other |
| 33 | `make lightweight` of the idle editor | Yasmin | done (main 6e76c9b, debug, 17/12 19:51, user away and the Mac under a load of ~10-13 of 18 cores): idle editor **CPU 0.1%** (max 0.1), footprint **197 MB** (graphics 64, malloc 72, images 32; RSS 352 MB) — targets < 2% and < 250 MB ✓; `forja run` 600 frames peak 112 MB (target < 150 ✓, but it was 101 MB on 16/12) and 1.27 s of CPU |
| 34 | Proof in the editor window of pieces 1 to 20 and of phase 2 | Thaís | in progress: `scripts/proof-editor.sh` (`pecas` suite of the self-test) opens each scene of the 15 projects in `test_scenes/` in the editor, plays, stops and checks the log, with pictures of the window, the scene and the game and `folha.png`; 37 of 37 scenes with no errors (test_scenes/phone passes since Renan's 497f510, `screenshot()` in the editor), plus `montar`, `montar-telas` and `regioes`; items 28 and 29 proven (shader and light, 10 scenes). Missing: pictures of the window and of the game image come out black while the Mac screen is locked (redo with the screen unlocked); 13, 17, 18 and 19 are not window items (automatic tests, build, `bench-media.sh --editor`, docs); items 21 to 33 as they arrive |
| 35 | Acceptance criteria and PT/EN texts for phase 2 | Lara | done (045e415): F21 to F35 in `GAME_FEATURES.md`, texts in `TEXTS.md` §23.3 and EN; still replacing the "proposal" keys and reviewing the pictures of each item |
| 36 | What every app needs outside the game: `open_url` (web page or e-mail) and `copy_text` | Thiago | done: only http, https and mailto, one link per second; Android bridge (not tried on a device yet), Mac for real in `forja play` and in the exported game, Windows and Linux written and never tried, line in the Console in the editor and in `run` (`tests/phone.rs`). The iPhone answers "this device doesn't have this service yet" until its bridge exists |
| 37 | Password field: `text_field.password` | Thiago | done: one dot for each letter on the screen, the script reads the real text with `field_text`, and the phone's keyboard neither suggests nor learns it (Android, not tried on a device yet) (`tests/screens.rs`, scene `keyboard`) |
| 38 | The app left the screen or came back: `on_app(state)` | Thiago | done: "background" and "foreground" in every script, also in the last frame that the phone gives before it stops the game, with the save on the disk in that same frame; `bot_app` does it in the editor and in `run`. Android not tried on a device yet (`tests/phone.rs`) |

Waits for the user: SDKs with an account (ads, purchases, Firebase, login, rating), iPhone, real device and stores.

## Where the proof lives
Only neutral test scenes, with generic names ("vehicle", "materials", "screens", "sound", "camera"). The example
games live outside the repository, in `../forja-exemplos`.
