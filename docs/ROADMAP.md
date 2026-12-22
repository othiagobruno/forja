# Platform roadmap

16/12/2026. Owner: Rodrigo. User's decision: **first finish the whole platform**; nothing on a physical
iPhone or Android, TestFlight or Play for now. User's decision (16/12, night): **no iPhone simulator and no Android emulator until he asks**.
The only proofs are `forja run` and the editor window on the Mac.

## Fronts in progress (priority in this order)
**Focus now (user, 16/12 night): scene effects, light, camera and animation** ([EFFECTS.md](EFFECTS.md)), with 4 new devs
(Júlio, Renan, Heitor, Sabrina). People already on large projects finish that part and then help with the effects.
**Rule (user, 17/12): generic engine, configurable for any game** ([AGENTS.md](../AGENTS.md)). Whatever belongs to a
specific game stays in that game's repository, in scripts, data and presets.
**New front (user, 17/12): generic pieces** ([GENERIC_PIECES.md](GENERIC_PIECES.md)): screens, materials, project
shader, particles from data, configurable vehicle, sound, network, phone services, with an owner per item. The migration itself is not for now.
0. (rule for everything) **Forja LEVE** (lightweight, [LIGHTWEIGHT.md](LIGHTWEIGHT.md)): little CPU and little memory, and **performance in large projects** (cost by what changed, not by size). User's request. Comes before everything.
1. **Real time** ([REAL_TIME.md](REAL_TIME.md)): hub, watcher, live apply, edit while playing, hot script. **Test mode** (user's request, 17/12): "See on phone" opens the game in the Android emulator with live changes (scene, script, image, model, sound), without building the app again. Owner: Mateus. iPhone simulator and real device stay on hold.
2. **Visual 2.0** ([EDITOR_THEME.md](EDITOR_THEME.md)).
3. **Game features** (user's request, below).
4. **Mobile services** ([MOBILE_SERVICES.md](MOBILE_SERVICES.md)): in the Android and iPhone apps since 22/12/2026, except notifications sent by a server; waits for the user to be seen on an emulator, simulator or phone.

## Unity parity (user, 18/12: "let's implement everything")
Goal: Unity level **for mobile games**. Same rules as always: LEVE first (commit cites before/after), generic engine,
English outside the editor UI, builds through `scripts/queue.sh`, a new crate only with Rodrigo's ok and a
license that fits its part (`LICENSING.md`). Each piece comes with schema, `script_api`, inspector, texts (Lara), test scene and `run` test (Thaís).

| # | Piece | Owner | Help |
|---|---|---|---|
| U1 | **Prefabs**: reusable asset file used in any scene, instances with overrides (apply / revert), nested prefabs, `create`/`take` accept a prefab | Caio (core, runtime, MCP) | Fernanda (editor), Yasmin (design) |
| U2 | **Animator**: state machine with parameters and transitions, blend trees (1D/2D), layers with masks, events; **blend shapes** (morph weights from `.glb`) | Heitor | Fernanda (graph window), Yasmin |
| U3 | **Profiler** in the editor: time per part (scripts per file, physics, render, UI, audio), memory, draw calls, history with spikes | André (data), Fernanda (panel) | Thaís |
| U4 | **Script debugger**: breakpoints, step, variables, call stack, also while playing | Caio (Rhai side, MCP) | Fernanda (script editor) |
| U5 | **Light**: lamp and spot shadows in the project shader, reflection probes, physical fog and metal reflections, decals | Júlio | Sabrina (shader format) |
| U6 | **Shader graph**: build a project shader with blocks, generates the same WGSL file | Sabrina | Júlio, Yasmin |
| U7 | **Physics**: ragdoll, cloth, dynamic body on terrain relief (bug) | André | Heitor (ragdoll pose) |
| U8 | **Navigation and multiplayer**: agents avoid each other; real-time sync (rooms, authority, interpolation, prediction) over WebSocket | Dev Senior | Caio (script API) |
| U9 | **Cameras**: smooth switch between cameras, objects between camera and target turn transparent | Renan | |
| U10 | **More platforms**: desktop player export (Mac first; Windows and Linux) and Web | Mateus | |
| U11 | **Product and quality**: criteria per piece in GAME_FEATURES, texts, test scenes and LEVE numbers for each | Lara, Thaís | |

Waits for the user: real devices, iPhone simulator, stores, accounts (AdMob, Play, Firebase, Apple), any install
outside the project. Out for now: consoles (need devkits and accounts), VR (needs a headset), asset store (needs a server).

## Store publishing (user, 18/12: "publish the app 100% complete through MCP")
Goal: everything a store needs, done from MCP (and the CLI and the editor): build upload, signing, store listing
(titles, descriptions, keywords, what's new), screenshots and preview video made by playing the game, tracks and
TestFlight, rollout and submit for review. Google Play Developer API (service account JSON) and App Store Connect
API (key `.p8`, key id, issuer id, plus distribution certificate and profiles).

**Safety rules (they do not change):**
- Credentials stay outside the project: macOS Keychain, or `~/.forja/credentials/` with mode 600, referenced by name.
  Never in MCP arguments or results, chat, `forja.json`, logs, the repository or the Console.
- Everything is dry-run by default: `validate` (offline limits) and `plan` (exact difference between the project and
  the store). **Anything that reaches a store (upload, listing change, rollout, submit for review) runs only after
  the user approves that action**, every time. Tests run against a local fake server; the first real call waits for
  the user.
- The app record itself (first creation in Play Console and App Store Connect) is made by the user on the site,
  if the APIs do not allow it (owner checks the official docs).
- New crates only in `forja_cli` (never in the player), with Rodrigo's ok and a GPL-3 compatible license.

| # | Piece | Owner | Help |
|---|---|---|---|
| S1 | **Credentials**: `forja store login google/apple`, saved in the Keychain; check with a read-only call; no secret ever printed | Mateus | Caio (MCP) |
| S2 | **Google Play**: upload AAB, tracks (internal, closed, open, production), staged rollout, release notes per language, listing, graphics and screenshots | Mateus | |
| S3 | **Apple**: `.ipa` (archive and export, signing through the API), upload, TestFlight groups, App Store version, localizations, screenshots per device size, age rating, review info, submit for review | Mateus | Caio |
| S4 | **Screenshots and preview video by playing**: `forja run` with a bot plan captures at the exact sizes each store asks, per language and device (raw prints; the final store image is made by the user's AI); App Store preview video | Renan | Thaís, Sabrina |
| S5 | **Listing as project data**: `store/` folder (texts per language, screenshots, notes), `validate` with the store limits, MCP tool `store` (status, validate, plan, push with approval), guide topic and skill `forja-store` | Caio | Lara |
| S6 | **Publish screen** in the editor | Fernanda | Yasmin |
| S7 | **Store forms and texts**: limits per field, privacy and data safety, age rating, export compliance, ads declaration, ASO keywords | Lara | Thaís |

## Game features
| # | Feature | What is missing | Owner | Files |
|---|---|---|---|---|
| 1 | Animation | **done** (30 characters in `forja run`: 1.85 ms per frame, BENCH.md): animation by name, with 0.2 s blending | Dev Senior | `runtime/anim.rs` |
| 2 | Game screens | image, panel, scrolling list, text field (runtime); build the screen by dragging in the editor | André (runtime), Fernanda (editor) | `runtime/fx`/`ui`, Game tab |
| 3 | Making money | ads, purchases, Firebase, push, login | Mateus (native), Caio (script API) | see SERVICOS_MOBILE |
| 4 | 2D | **runtime done**: frame by frame, mirror, tile map; missing: painting in the editor | Dev Senior (runtime), Fernanda (brush) | `core/tiles.rs`, `runtime/tilemap.rs`, `flat.rs` |
| 5 | Smart enemies | **done**, also on terrain and measured in `forja run` and in the editor (BENCH.md): `nav_agent`, `go_to`, `follow` and a button that shows where things can walk | Dev Senior | `runtime/nav.rs` |
| 6 | Phone | vibration (code only; proof on an emulator or device waits until the user asks) | Mateus | native bridge |
| 7 | Large scenery | terrain, LOD (lighter model far away); pre-calculated light later | André | `runtime/terrain.rs` |
| 8 | Fade out | `fade_to(alvo, segundos)` like `move_to`/`scale_to`; transparency component | Caio | `script_api`, `runtime/script.rs` |
| 9 | Drag with the finger | `on_drag_start`/`on_drag`/`on_drop(alvo)` on the touched object, same ray as `on_tap`; mouse in the editor | Caio (script), André (touch) | `runtime/input.rs` |
| 10 | Several languages | `languages/pt.json` (and en, es) in the project, `t("chave")` in the script and on screen; device language with manual switch | Caio (core), Lara (texts) | `core/idioma.rs` |
| 11 | Music | looping soundtrack, smooth switch between songs, volume separate from effects (`play_music`, `music_volume`) | André, after the idle CPU work | `runtime/audio.rs` |
Items 8 to 11 come from RECURSOS_JOGO §8 (Lara): the most common mobile games use them. Rodrigo's decision
(16/12): they go into v1, after items 1 to 7 of each owner. Criteria in RECURSOS_JOGO.
Out for now: custom effects (water, outline) and online play.

Each feature comes with: a component in the schema, script functions in the single table (`script_api`),
fields in the inspector, texts in the catalog (Lara), a test scene and a test in `run` (Thaís).
A new crate only with Rodrigo's ok and a license that fits its part (`LICENSING.md`).
