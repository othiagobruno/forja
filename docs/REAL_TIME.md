# Real time and performance

12/16/2026. Owner: Rodrigo. User request: "everything must happen in real time: develop the
game in real time and update the player in real time, with good performance; be at least
5 times faster than Unity".

## 1. Principle
**Never wait.** Every change (editor, AI over MCP, script, image/sound file, settings)
shows up in less than a frame in the editor, in the game running inside the editor and on the connected
phone or emulator, without restarting, without recompiling and without losing the game state.

## 2. Targets (measured by Thaís on the team Mac, with the basic scene (`test_scenes/basic`) and the 1500-object stress scene)
| Action | Forja target | Today |
|---|---|---|
| Open project | < 1 s | to measure |
| Enter Play mode | < 150 ms | to measure |
| Stop and go back to editing | < 100 ms | to measure |
| Change a value in the inspector with the game running → visible | next frame (< 16 ms) | blocked today ("Stop the game to edit") |
| Save a script → effect in the running game, keeping state | < 100 ms | to measure |
| AI change (MCP) → visible in the editor and the game | < 100 ms | ~330 ms (disk read 3x/s) |
| Saved change → shows on the connected phone/emulator | < 300 ms, no build | does not exist (build only) |
| Swap an image/sound/model → updated | < 200 ms | model: 7.6 ms with the game stopped, 8.1 ms with it running (debug, 20/12, `docs/BENCH.md`); image and sound: to measure |
| Idle editor | < 2% CPU | to measure |
| Editor with 1500 objects | 60 fps, frame < 8 ms | to measure |
| Incremental APK build / iOS app | < 45 s / < 70 s (only to publish) | ~40 s / ~67 s |
Comparison with Unity (enter Play, recompile a script, see it on the phone): Thaís
records the times of an equivalent Unity project, if the user provides one, to prove
"5 times faster". Without that, the absolute targets above apply.

## 3. Architecture
```mermaid
flowchart LR
  ED[Editor] -- patch --> HUB[Live hub<br/>forja_core::live]
  MCP[AI over MCP] -- patch --> HUB
  FS[Files on disk<br/>watcher] -- patch --> HUB
  HUB --> RT[Game in the editor<br/>forja_runtime applies without restarting]
  HUB -- TCP on the local network / adb reverse --> PL[Player on the phone<br/>dev mode]
```
- **One patch**: every change becomes the same JSON Merge Patch the MCP already uses (scene, object,
  component, script, file). One path for the editor, the AI and the phone.
- **File watcher** instead of reading 3x/s (the `notify` crate, approved by the CTO), with a 30 ms debounce.
- **Runtime applies the patch live**: creates/removes/changes entities and components in place; physics
  (avian3d) gets the new collider/body without rebuilding the world; light, material and camera change within the frame.
- **Hot script (Rhai)**: recompiles only the changed script, swaps the functions and keeps the object's state
  variables; a compile error keeps the previous version running and shows up in the Console.
- **Edit while playing**: the inspector and the hierarchy work in Play mode. The change goes to the scene
  (it is saved) and, at the same time, to the live object. What the game moved by itself is not saved.
- **Dev player on the phone**: a development build of `forja_player` that opens a connection to the
  editor (Android: `adb reverse`; iOS simulator: localhost; physical device: local network IP with a
  pairing code), downloads the project and then receives only patches. A "View on phone" button in the editor.
- **Performance**: no folder scans per frame; index by id; the editor only redraws when
  something changes (it is already desktop_app); measure with `forja bench` before and after each runtime change.

## 4. Split
| Who | Part |
|---|---|
| Caio | `forja_core::live` (patch format, hub), watcher with `notify`, MCP publishes to the hub, hot Rhai script with state |
| André | runtime applies the patch live (entities, components, physics, light, material); `forja bench` with the stress scene |
| Dev Senior | edit while playing: inspector and hierarchy active in Play mode, with the patch going to the live object |
| Mateus | dev player (connection, pairing, project download, patches), "View on phone" for Android and the iOS simulator |
| Fernanda | live indicators in the status bar (connected to the phone, latency, fps) |
| Thaís | measure every target in §2, before/after table in `docs/BENCH.md`, automatic latency test |
| Lara | "edit while playing" and "view on phone" flows with acceptance criteria |
Order: Caio delivers the patch format and the hub first (one small commit). André, Dev Senior and
Mateus build on top of it.
