# Performance measurements (docs/REAL_TIME.md §2)

Owner: Thaís (QA). "Before" table from 16/12/2026, on main `c247dc5` plus the `bench` suite. "After" table and
the Unity comparison are also from 16/12/2026, further down.

## How to measure
```sh
# Editor (opens a copy of `test_scenes/basic`; the window must not be in use by another test)
FORJA_EDITOR_SUITE=bench FORJA_EDITOR_TEST=/tmp/saida target/debug/forja_editor test_scenes/basic
# each measurement comes out as "MEDIDA {...}" and in /tmp/saida/manifest.json (bench field)
# Runtime with no window, stress scene
target/debug/forja bench            # 1500 objects, 600 bodies, 300 scripts, 600 frames
# Scale test (80 models, 900 textures, 250 sounds), release; --editor also measures in the window
scripts/bench-media.sh
# APK: twice in a row on the same copy (the 2nd is the incremental one)
target/debug/forja -p <copy> build android
```
- **Clock:** the suite runs inside the editor, after each frame's `work`.
- **User action** (open, Play, Stop): wakes the window the way a click would.
- **Outside change** (AI, disk): wakes nothing; what counts is the real pace of the idle editor, which repaints every 300 ms and reads the disk every 330 ms.
- **Rounds:** 5 rounds, and the table uses the median. Open, Play and Stop take 5 measurements per round.
- **Machine:** Apple M5 Max, 18 cores, 48 GB, macOS 27.2.1. The window sits on the 144 Hz monitor.
- **Build:** dev profile (`opt-level` 1 for Forja, 3 for dependencies). The release build would be faster.

## Before (16/12/2026)
| Action | Target | Today (median; range) | Status |
|---|---|---|---|
| Open the app with the project | < 1 s | 494 ms (265–655) | within |
| Reopen project | < 1 s | 10 ms (9–40) | within |
| Enter Play mode (`test_scenes/basic`) | < 150 ms | 20 ms (5–121) | within |
| Stop and go back to editing (`test_scenes/basic`) | < 100 ms | 8 ms (3–26) | within |
| Change a value in the inspector while the game runs | next frame | blocked ("Stop the game to edit") | missing |
| Save script → effect in the running game | < 100 ms | does not happen (5 of 5: nothing in 3 s) | missing |
| AI change (MCP) → visible in the editor | < 100 ms | 316 ms (12–327) | over (3x) |
| AI change (MCP) → visible in the running game | < 100 ms | does not happen (5 of 5) | missing |
| Saved change → phone/emulator | < 300 ms | missing (only through a build) | missing |
| Swap image → updated | < 200 ms | 264 ms (181–303) | over |
| **Idle editor, CPU** | **< 2%** | **164% (97–201%)** | **far over** |
| Open the 1500-object scene | - | 63 ms (47–69) | - |
| Editor with 1500 objects (window awake) | 60 fps, frame < 8 ms | 126 fps, mean 7.9 ms, p95 11.9 ms | fps ok; p95 over |
| Enter Play with 1500 objects | < 150 ms | 29 ms (25–49) | within |
| Game with 1500 objects (in the editor) | 60 fps, frame < 8 ms | 131 fps, mean 7.6 ms, p95 10.3 ms | fps ok; p95 over |
| Stop with 1500 objects | < 100 ms | 22 ms (14–52) | within |
| `forja bench` with no window (1500/600/300) | frame < 8 ms | mean 7.55 ms, p50 6.65, p95 11.44, max 71; scripts 1.67 ms, physics 2.61 ms | mean ok; p95 over |
| APK build, fresh copy / incremental | < 45 s | 91 s / 12 s | incremental within |
| iOS app | < 70 s | ~67 s (Mateus's measurement, not redone) | within |

## What stands out
1. **Idle CPU at 164%.** The editor open on `test_scenes/basic`, with nobody touching it, uses more than one and a half cores. I checked from the outside with `ps` on a normal editor, no test: 15.6 s of CPU in 10 s. The target is < 2%, and this drains the laptop battery all the time. It is the first thing to look into: something repaints or works nonstop, even with `desktop_app`.
2. **The AI takes about 316 ms to show up.** The idle editor wakes every 300 ms (`request_repaint_after`) and only reads the disk once 330 ms have passed. The value is stuck to that pace; the watcher with `notify` and the hub fix it.
3. **Nothing gets in while the game runs.** Neither the saved script nor the AI change reaches the game: `poll()` stops outside Edit mode. This is exactly what the hub and the live runtime will change.
4. **p95 frame of 10 to 12 ms with 1500 objects,** above the 8 ms. The mean passes, but spikes show up (max 71 ms with no window).
5. **Unity comparison:** done later, on a new project in `/tmp` (section below).

Round files: each round's `manifest.json` and the logs in
`/Users/thiago/OpenBot/Agents/agent-6cd56f8d-42c9-4a2d-82d4-8a291c24cca6/bench/` (before) and `bench2/` (after and Unity).

## After (16/12/2026, evening) and Forja × Unity

**Forja:** main between `4af20c8` and `8db7ea0`, with teammates' work in progress (hub, edit while playing), dev profile.
3 rounds of the `bench` suite, median. "Open from launch" uses `FORJA_BENCH_LAUNCH_MS` (the time the process
was launched), the same as what was measured in Unity.

**Unity:** 6000.6.3f1, a NEW project `/tmp/unity-bench/Estresse` created with `-batchmode -createProject` (no
user project was opened). Built-in pipeline, default options: Play with domain reload, Android with IL2CPP and ARM64.
The license was already active; it did not ask for a login. The scene is generated by an editor script (`BenchRunner.Generate`) with the
same math as `forja_core::bench`: 1500 objects, 600 bodies (box/sphere with Rigidbody), 300 cylinders spinning
by script (`Spin.cs`, same as `spin.rhai`) and 600 decorations. Unity has no cone; the decorations are capsules without
a collider. Directional light with soft shadow. The measurements run inside the editor (`BenchRunner.cs`, a state machine
driven by files), 5 times each, median.

| Action (stress scene, unless noted) | Forja before | Forja after | Unity 6000.6.3f1 | Winner |
|---|---|---|---|---|
| Open the app with the project (from launch) | 494 ms¹ | 321 ms (290 without the launch) | 3.7 s (1st time, cold: 7.4 s) | Forja, ~11x |
| Create a new project | - | - | 19.7 s (batch) | - |
| Enter Play | 29 ms | 25 ms | 990 ms (967–1050) | Forja, ~39x |
| Stop and go back to editing | 22 ms | 12 ms | 95 ms (88–105) | Forja, ~8x |
| Save script → effect, while editing | - | (the script only runs in Play) | 1.8 s of recompiling (1.7–2.1) | Forja |
| Save script → effect, with the game running | does not happen | 51 ms, without restarting the game | 1.9 s, recompiles and reloads | Forja, ~37x |
| AI change (MCP) → editor / running game | 316 ms / does not happen | 5 ms / 5 ms | no native equivalent | Forja |
| Swap image → updated (`test_scenes/basic`) | 264 ms | 62 ms | not measured | - |
| Idle editor, CPU | 164% | 204% (179–252); after `6bc4b0c`: **~1% (0.0–2.2)** | 1.9% | tie (see below) |
| Game with 1500 objects, mean / p95 frame | 7.6 / 10.3 ms (131 fps) | 7.1 / 9.8 ms (141 fps)² | 3.3 / 3.6 ms (304 fps) | Unity, ~2x |
| Editor with 1500 objects, mean / p95 frame | 7.9 / 11.9 ms | 6.9 / 8.3 ms (144 fps)² | not measured (Scene view) | - |
| `forja bench` with no window, mean / p95 | 7.55 / 11.44 ms | 5.5 / 6.3 ms (scripts 1.4, physics 2.0) | - | - |
| APK, first time | 91 s (`test_scenes/basic`) | 68 s (`test_scenes/basic`) | 57 s (stress, 118 MB) | Unity, slightly |
| APK again, no change | 12 s | 12 s | 1.7 s | Unity, ~7x |
| APK after changing a script | - | 7–8 s³ | 20.7 s (28 s for the whole process) | Forja, ~3x |

1. "Before" without the launch time (only up to the first ready screen); the "after" column has both.
2. Rounds at 94–144 fps: the window is locked to the 144 Hz monitor (6.9 ms), so Forja shows no more than that.
   Unity measured the game with the game's own `unscaledDeltaTime`, without that cap. One Forja round had a p95 of 29 ms
   (another cargo was compiling in parallel); the other two stayed at 8–10 ms.
3. With Mateus's build (cargo-ndk) running in parallel; without it the number should drop, not rise.

**Conditions that favor one side or the other**
- Forja was on the dev profile (`opt-level` 1). Unity is an engine compiled in release. For the 1500-object frame,
  part of the gap is that; Forja's release build needs to be measured before drawing conclusions.
- Forja's APK is from `test_scenes/basic` (a small scene); Unity's is from the stress scene. APK time barely depends on the scene
  in either (it is compiling and packaging), but it is not the same scene.
- Unity has domain reload on (the default). With it off, Unity's Play drops a lot, but then static state is not
  reset; we measured the default, which is what people use.
- Same machine (Apple M5 Max), same day, one tool at a time, except where note 3 says otherwise.

**Summary**
- Forja already wins by a wide margin on everything in the work loop: open (~11x), Play (~39x), Stop (~8x), changing a script
  with the game running (51 ms vs 1.9 s) and APK after changing a script (7–8 s vs 21 s).
- **Idle CPU:** it was ~200% vs Unity's 1.9%. Fixed in `6bc4b0c` (André): now ~1%, on par with Unity.
- Forja loses on the **frame with 1500 objects** (~2x) and on the **APK with no change** (12 s vs 1.7 s: Unity notices that
  nothing changed and skips almost everything).

## Idle editor after `6bc4b0c` (16/12/2026, evening)
`scripts/lightweight.sh` (dev profile), 6 rounds, one window at a time (without `make dev` open):

| Round | Mean CPU (worst 2 s sample) | Memory |
|---|---|---|
| 1 | 8.8% (81%)¹ | 438 MB |
| 2 | 0.0% (0.1%) | 299 MB |
| 3 | 1.1% (10%) | 444 MB |
| 4 | 1.1% (10%) | 302 MB |
| 5 | 2.2% (21%) | 306 MB |
| 6 | 0.1% (0.1%) | 304 MB |

1. Another agent was opening and closing editor windows at the same time.

- **CPU:** median ~1%, within the 2% target. Isolated spikes of 10–21% in a 2 s sample remain, in 3 of 6
  rounds: something still wakes up now and then (maybe the disk check every 2 s, or the end of an animation).
- **Memory on two levels:** ~300 MB in 4 rounds and ~440 MB in 2, with nothing changed between them. This explains the
  297 × 432 MB gap in LIGHTWEIGHT.md. The target is < 250 MB; the owner is André.
- `forja run` 600 frames: peak of 107–111 MB (target < 150 MB).

Unity files: `bench2/unity/` (results.jsonl, logs for creation, opening, round and build; the C# scripts used).

## Cost of relaunching the app on the Mac (`thrift::lean`, 16/12/2026)
On the Mac, the editor and the player relaunch themselves once with `MallocSpaceEfficient=1`, so the system gives back
freed memory. Measured **without opening a window**, release profile, alternating rounds, median:

| What | With the relaunch | Without the relaunch | Difference |
|---|---|---|---|
| Editor, from launch to the start of `main` (40 rounds) | 11.8 ms (10.5–14.1) | 7.0 ms (6.2–8.1) | **+4.8 ms** |
| `forja_player`, `test_scenes/basic` loaded and 1 frame, no graphics card (20 rounds) | 48.3 ms | 40.5 ms (option set to 0) | **+7.8 ms** |

Agreed limit: 50 ms. **Missing:** "Open the app with the project" with `FORJA_BENCH_LAUNCH_MS`, with and without the option.
That measurement opens a window and needs the Mac to be free.

## Round of 17/12/2026 (Rodrigo)

**Forja:** main at `d6ac2aa`, dev profile, same machine. Other team builds running in parallel (load ~10),
at normal priority. Unity: numbers from 16/12 (section above), not measured again.

| Measurement | 16/12 evening | 17/12 | Unity 6000.6.3f1 |
|---|---|---|---|
| Open the app with the project | 321 ms | 381 ms (1 measurement; opening again: 7 ms) | 3.7 s |
| Enter Play (median of 5) | 25 ms | 19 ms | 990 ms |
| Stop and go back to editing (median of 5) | 12 ms | 7.8 ms | 95 ms |
| Save script → effect, game running | 51 ms | 62 ms | 1.9 s |
| AI change → editor / running game | 5 / 5 ms | 3.4 / 2.9 ms | — |
| Swap image → updated | 62 ms | 56 ms | — |
| Idle editor, CPU (`make lightweight`, 20 s) | 204% | **0.1%** (footprint 296 MB) | 1.9% |
| Editor with 1500 objects, mean / p95 frame | 6.9 / 8.3 ms | 7.1 / 9.2 ms (144 Hz) | — |
| Game with 1500 objects in the editor, mean / p95 | 7.1 / 9.8 ms | 6.9 / 7.4 ms (144 Hz) | 3.3 / 3.6 ms |
| `forja bench` with no window, mean / p95 (3 rounds) | 5.5 / 6.3 ms | **2.3 / 3.3 ms** (scripts 0.5, physics 0.75) | — |
| APK, first time (fresh copy of `test_scenes/basic`) | 68 s | 68.5 s | 57 s |
| APK again, no change | 12 s | **5.1 s** | 1.7 s |
| APK after changing a script | 7–8 s | **5.0 s** | 20.7 s |

Notes:
- The idle editor CPU measured by the selftest `bench` suite (135%) does not count: the suite runs one step per
  frame and keeps the editor awake. The right measurement is `make lightweight` (editor alone, 20 s idle).
- The APK was only built, in a copy in /tmp; nothing was installed or opened on a phone or emulator.
- After this table (17/12, Mateus): APK again with no change **0.03 s**, after changing a script **0.6 s**
  and after swapping an image **0.6 s**, without Gradle. Measured 3 times each; see BUILD_PIPELINE.md §11c.
- Files: `/tmp/forja-bench-0046/manifest.json` and `log.txt`; APK logs in `/tmp/apk-*.log`.

## Scripts and physics with 1500 objects (17/12/2026, Dev Senior)
`forja bench --frames 800`, no window and no cap, 7 interleaved rounds (before and after at the same time, with other
builds running). Median, in ms:

| | frame p50 | p95 | scripts | physics |
|---|---|---|---|---|
| release, before | 2.18 | 3.16 | 0.48 | 0.67 |
| release, after | **1.65** | 2.93 | 0.42 | **0.41** |
| debug, before | 2.42 | 3.42 | 0.53 | 0.78 |
| debug, after | **1.61** | 2.87 | 0.39 | **0.43** |
| release, 10 thousand objects: before → after | 3.72 → **2.99** | 4.96 → 4.20 | 1.41 → 1.25 | 1.44 → **0.78** |

- **Contacts nobody listens to:** a scripted spinning object touching the ground recomputed the contact every step (0.3 ms),
  even without `on_collision`. Now the pair only counts if one of the two is dynamic or has `on_collision`.
- **Script reads:** an object that was both used and moved was read twice, and the lookup by name now uses faster math.
- The 600 bodies really sleep (`bodies_awake` in the report, 0 after ~2.5 s). `physics_parts_ms` splits
  physics into tree, pairs, contacts and solver.
- **Threads:** 1 to 3 instead of 18 gave a 5 to 25% lower p50 in this scene; with 3000 awake bodies, 3 or more
  ties with 18. Measured while drawing on 20/12, and changed: "Threads of the game", at the end.

## Game with 1500 objects in final mode, drawing (17/12/2026, Rodrigo)
Main at `7cf4fce`, `cargo build --release -p forja_cli`, Júlio's procedure (`forja run` on the stress scene, 600 frames,
drawing every frame at 900x1600, no window and no vsync), 5 rounds interleaved by quality. Busy Mac (load ~10).

| Quality | mean frame (median) | p95 | scripts | physics | memory |
|---|---|---|---|---|---|
| medium (the editor's) | **3.79 ms** (3.15–3.97) | 5.24 | 0.46 | 0.64 | 206 MB |
| high | 3.78 ms (3.56–4.15) | 5.50 | 0.47 | 0.62 | 207 MB |
| Unity 6000.6.3f1 (16/12) | 3.3 ms | 3.6 | - | - | - |

Before (Júlio, same measurement, before Dev Senior's physics and script improvements): medium 4.77 ms, high 5.14 ms.
The gap to Unity dropped from ~2x (with the 144 Hz cap) to ~15%. The p95 is still higher than Unity's.
Missing: measure in the editor window with the Mac free, with André's switches (below).

## Test switches for the game with 1500 objects (17/12/2026, André)
Tweaks behind a switch, off by default until a measurement proves the gain (`crates/forja_runtime/src/perf.rs`, `switches`):

| Switch | What it changes |
|---|---|
| `FORJA_X_RETIDO=1` | Every object with a mesh gets `NoCpuCulling`: visibility is only rechecked when it changes (Bevy 0.20 keeps it in a table, in the main world and in the render queue), and camera culling is left to the GPU, which then also orders the draws. |
| `FORJA_X_INDIRECT=1` or `0` | Who orders the draws: the graphics card or the processor. Without it, the processor on the Mac and the iPhone and the card on Vulkan ("Draws ordered by the processor", at the end). |

`scripts/bench-keys.sh` runs the `bench` suite only on the stress scene (`FORJA_BENCH_SO_QUADROS=1`), in debug and in
release, with each switch (base, retido, indirect), 3 interleaved rounds, and writes `tabela.md` and
`tabela.json` to the output folder. `--so-build` compiles before the window; `--sem-build` only measures (~5 min); `--tabela DIR`
rebuilds the table. It needs the editor window free in front and nobody compiling.

## Path network and crowd (17/12/2026)

`test_scenes/paths`, release build on a Mac, no window, 1800 frames (the crowd: median of 5
rounds for before and after, of 3 in the table; the scenery: of 3; the big map: 1 round, with 79 ms on the frame where the scene opens).

| Scene | Frame p50 | p95 |
|---|---|---|
| Scenery only (12 x 12 blocks) | 0.59 ms | |
| + 60 vehicles with physics and 100 people | 0.96 ms | 1.1 ms |
| The same crowd on 40 x 40 blocks (11 times more scenery) | 1.01 ms | 1.1 ms |

Right of way where the street crosses the sidewalk did not change the cost (0.91 ms before and after) and took contacts between vehicle and
person from 29 (seed 1) to 0 (10 seeds), over 60 s. To check the contacts:
`forja -p test_scenes/paths run "$(cat test_scenes/paths/proof.json)"`. Not measured on a phone.

Turns that do not cut the sidewalk and the same result on every build (60 vehicles and 100 people, median of 12 interleaved
rounds, load 14 to 18): p50 2.10 → 2.10 ms, p95 3.79 → 3.81 ms, 35.8 → 35.3 billion instructions. Over 100
seeds, 0 contacts; the smallest distance was 0.37 m. Before, 5 of 60 seeds had a contact.

## Configurable vehicle and joints (T7)

Mac, release, no window, 1800 frames, `test_scenes/vehicle` scene `many` (40 vehicles with 4 spinning wheels), median of 15
interleaved rounds. "Vehicle only" is the previous version plus this piece; "after" is that day's main:

| | p50 | p95 | physics per frame | instructions for the whole round |
|---|---|---|---|---|
| before | 1.21 ms | 1.85 ms | 0.23 ms | 16.0 billion |
| vehicle only | 0.99 ms | 1.81 ms | 0.23 ms | 15.8 billion |
| after | 1.06 ms | 1.87 ms | 0.20 ms | 16.2 billion |

The first measurement had given a p95 of 2.3 to 2.6 ms before and 3.1 to 3.9 ms after, over three rounds; with 15 the rise does not
repeat. The Mac was still busy (load 13 to 16, never below 5), hence the instructions column, which barely changes
with load: the three versions stay within the round-to-round variation.
A model part as an object (`model_part`) only does work when the model arrives; after that it costs nothing per frame.

## Sound (T9)

Mac, release, no window, `test_scenes/sound`, 30 s of game, 3 alternating rounds. In the game, mixing runs on the sound thread, not in the
frame; here `run` measures it in `audio.mix_ms_total`.

| | mixing in 30 s | per 60 fps frame | process memory |
|---|---|---|---|
| no sound | 0 | 0 | 70 MB |
| 1 track of 3 min 12 s (2.7 MB OGG), streamed | 19 to 24 ms | 0.01 ms | 71 to 72 MB |
| 10 of those tracks, switching every 3 s | 23 to 27 ms | 0.02 ms | 72 to 73 MB |
| 200 loops with distance and muffling (32 mixed, the rest only advance) | 437 to 457 ms (1.5% of one core) | 0.25 ms | 71 to 72 MB |

Memory for one playing track: at most 0.26 MB of sound in the queue. Before, the whole file stayed in memory (2.7 MB for each of those
tracks, every one already played); fully decoded it would be 32 MB. On the Mac's sound output, mute, loop and track advanced
0.98 s in 1 s measured, with no data shortfall. Not measured on a phone and not checked by ear.

## Scale test: large project with media (piece 18, 17/12/2026, Thaís)

`forja bench midia` generates a project with **80 .glb models, 900 textures and 250 sounds**, copied from the real files
in the repository: Codex textures from the material library resized to 256 px (half), 512 (30%), 1024 (15%) and
2048 (5%), ElevenLabs sounds from `test_scenes/basic`, and the models from `test_scenes/materials` and the runtime tests. That is
609 MB of media in three neutral scenes, and each scene uses its own share of the textures and sounds, so the whole project
is counted:

- `pequena`: 200 pieces, 10 models, 100 textures, 27 sounds
- `media`: 1000 pieces, 40 models, 300 textures, 84 sounds
- `cheia`: 3000 pieces, 80 models, 500 textures, 139 sounds

To redo it after each finished front, in release: `scripts/bench-media.sh` (no window) or
`scripts/bench-media.sh --editor` (also opens the editor window, `escala` suite). The table goes to `<folder>/tabela.md`.
Memory = "peak memory footprint" from macOS `/usr/bin/time -l`, which includes what the graphics card uses.

Mac (M5 Max, 48 GB), release, main `ca84fc9` plus this change, median of 3 rounds of 300 frames. At the time, the Mac
had a load of 47 to 60 with other agents' builds; the editor p95 carries that noise.

No window, with the graphics card on (photo on the last frame). Correction from 17/12: `run` only draws near the
photos, so the load and memory below are valid, but the p50/p95 frame in this table is almost entirely without drawing. Drawing
every frame (`"until": "false"`, as `scripts/bench-media.sh` does now), with the Mac at load 12: base 3.1 / 4.5 ms,
pequena 3.5 / 4.9 ms, media 4.2 / 5.4 ms, cheia 5.2 / 7.5 ms (p50 / p95):

| Scene | Load | Frame p50 | Frame p95 | Memory |
|---|---|---|---|---|
| `test_scenes/basic` (base) | 310 ms | 2.43 ms | 7.25 ms | 585 MB |
| pequena | 472 ms | 1.56 ms | 5.77 ms | 782 MB |
| media | 751 ms | 1.80 ms | 5.03 ms | 1182 MB |
| cheia | 1090 ms | 2.37 ms | 5.99 ms | 1635 MB |

Checking the whole project: 8 ms. Reading the 3 scenes: 5 ms. First load with shaders not yet compiled: 7.7 to 11 s
(only the first time on the Mac; after that macOS caches the shaders and it drops to 0.5 s).

In the editor (1440 × 900 window, vsync on; session memory peak: 1684 MB):

| Scene | Open the scene | Until the last texture | Enter Play | Stop | Editor mean / p95 | Game mean / p95 |
|---|---|---|---|---|---|---|
| pequena | 43 ms | 199 ms | 15 ms | 15 ms | 7.7 / 15.3 ms | 8.2 / 19.5 ms |
| media | 16 ms | 475 ms | 40 ms | 31 ms | 7.0 / 12.5 ms | 8.9 / 22.9 ms |
| cheia | 28 ms | 1059 ms | 65 ms | 29 ms | 8.4 / 17.3 ms | 8.8 / 20.8 ms |

Open the app with the project: 492 ms. "Open the scene" is the switch on screen; the textures arrive later, without freezing the window.

Targets (confirmed by Rodrigo, 17/12):

| Target | Value | Today |
|---|---|---|
| Open the scene with everything loaded | < 2 s | ✓ 1.06 s on cheia |
| Enter Play | < 300 ms | ✓ up to 65 ms |
| Frame p95 with no window (release) | < 16.7 ms | ✓ up to 6 ms |
| Frame p95 in the editor | < 16.7 ms | ✓ 2.2 to 3.4 ms with the Mac free (load 4, 17/12 14:25; game on cheia: mean 2.5, p95 3.4 ms); at load 50 it had given 19.5 to 22.9 ms |
| Memory | above the base; the fixed number comes after piece 17 (compressed textures) | pequena +197 MB, media +597 MB, cheia +1050 MB |

**Why the base gives 585 MB here and about 110 MB in `make lightweight`:** they are different measurements, not a regression.
`make lightweight` runs `forja run` without a photo, so the game does not turn on the graphics card, and it reads the "maximum resident set size".
This test takes a photo on the last frame, which turns on the graphics card, and reads the "peak memory footprint", which adds
graphics card memory. The same `forja_player`, on the same basic scene, in release (17/12, 3 identical rounds):

| | Resident memory (what leve reads) | Peak footprint (what this test reads) |
|---|---|---|
| without drawing (as in leve) | 80 MB | 22 MB |
| drawing (as in this test) | 181 MB | 559 MB |

Midway through a drawing run, macOS `footprint` shows 306 MB, and 225 MB of that is graphics card memory
(render targets, shadows, pipelines), plus 144 MB the system can take back. The 559 MB peak includes
startup (compiling and preparing the pipelines). That is why the memory target here counts what sits above the base,
always with the same measurement.

What weighs is uncompressed textures: memory above the base matches width × height × 4 bytes for each texture
in the scene (cheia: about 915 MB predicted, 1050 measured). The 25 textures of 2048 px are 5% of cheia and almost half
of its memory. Compressed textures (piece 17) should cut that weight 4 to 8 times; the memory target makes more
sense after them, counted above the base. Sounds and models barely show up: with no window sound is off, and
the repository models are small (10 to 44 KB).

Not tested: phone (user rule), sound playing in the no-window test, large models (the repository only has
small .glb files to copy), switching scenes from a script with all of this loaded.

## ASTC compressed textures (piece 17, 17/12/2026, Mateus)

The Android build writes material textures as ASTC 4x4 (KTX2, `android.compress_textures`, on by default). To
measure on the Mac, `FORJA_TEXTURAS=astc scripts/bench-media.sh` makes the scale test project match the app's (`bc7` = the one
for computers, since 20/12). It is the
same `forja_player` in release, with 3 rounds of 300 frames, and memory is the "peak memory footprint":

| Scene | PNG memory (MB) | ASTC memory (MB) | Above the base, PNG → ASTC | Load PNG → ASTC (ms) |
|---|---|---|---|---|
| basic (no texture) | 586 | 586 | 0 → 0 | 244 → 242 |
| pequena (100 textures) | 783 | 661 | +197 → +75 | 343 → 326 |
| media (500) | 1184 | 752 | +598 → +166 | 596 → 390 |
| cheia (1500 with a texture) | 1654 | 917 | +1068 → +331 (−69%) | 859 → 944 |

The math for the 900 textures matches the measurement: 1642 MB uncompressed and 411 MB in ASTC 4x4. Media on disk dropped from
609 to 445 MB. Compressing the 900 took 67 s the first time (astcenc with 4 cores). After that, only a texture that
changes is compressed again. The p50 frame rose in both columns, even in the basic scene with no texture (1.60 → 2.45 ms):
the Mac was busier in the second round, and it is not an ASTC cost. In ASTC, the GPU reads 4 times fewer bytes per
texture.

## Screens idle and scrolling (piece 1, 17/12/2026, André)
Scene `test_scenes/screens` (window with tabs, a list of 80 items with a template, a field, pause), 600 frames without drawing,
release, 5 interleaved rounds before (2a51e2b) and after (f6269fd), median. "Update" is the phase where the screen
systems run; "post" is Bevy's layout.

| Case | Frame before | Frame after | Update before | Update after |
|---|---|---|---|---|
| Idle screen | 1.50 ms | 1.21 ms | 0.12 ms | 0.09 ms |
| Scrolling list (8 drags) | 1.33 ms | 1.40 ms | 0.14 ms | 0.14 ms |

- When idle, screens no longer do anything: layout, touch targets, list, field, tabs, `ui_to` and transparency only
  run when something changes. `Screen` only changes when the window changes size. Same scene with and without the screens
  (after): Update 0.08 vs 0.10 ms.
- What remains is Bevy's own work, which rebuilds the stack and geometry of the screen nodes every frame: post 0.36 ms
  without screens and 0.75 ms with them (about 100 nodes). Lowering that needs fewer nodes or Bevy skipping
  idle layout (I did not touch Bevy).
- When scrolling, rows that stay in view only change position. A row that leaves keeps its nodes and comes back as the next
  one that enters, swapping only the `{campo}` texts.
- High noise on this machine (others' builds running): single rounds ranged from 1.1 to 2.9 ms.

## Scene built around the camera: the route test (piece 20, Thaís)

The same scale test gained the `percurso` scene: a 1200 × 56 m strip with 3600 pieces (half models, half
textured boxes). Textures, models and sounds are laid out in order along it, and each stretch uses its own. The camera travels
end to end in 30 s of game (1800 frames), always drawing. `scripts/bench-media.sh` measures, per round:

- mean FPS and p95 frame;
- largest frame and the second it falls on (`timing.per_second`, enabled by `FORJA_SERIE=1`);
- meshes the camera draws per frame (André's `timing.drawn`);
- memory above the base along the route, with `footprint` samples every 0.5 s. With regions, it has to rise
  and fall; without them, it stays flat at the maximum.

Side-by-side round (17/12, 12:52, release, Mac at load 9 to 12, 1 round each; numbers still noisy):
"before" is main `3125dc4` plus only the `cull.rs` count; "after" is main `15fe86a` (with André's `db80f7c`).

| Binary, variant | Mean FPS | Frame p95 | Largest frame | Camera meshes (mean, max) | Regions (entered / left, worst work) | Memory above the base, from 0% to 100% |
|---|---|---|---|---|---|---|
| before, no regions | 130 | 9.1 ms | 11.6 ms | 5385, 11295 | — | 1811 → 1806 MB, not released |
| after, no regions (with occlusion) | 125 | 9.4 ms | 14.8 ms | 5385, 11295 | — | 1823 → 1813 MB, not released |
| after, no regions, no occlusion | 176 | 6.7 ms | 10.4 ms | 5385, 11295 | — | 1786 → 1782 MB |
| after, 64 m regions, 160 m load | 217 | 5.7 ms | 8.3 ms | 1268, 1754 | 34 / 32, 2.15 ms | 1718 → 1715 MB, not released |
| after, regions + sleep at 60 m | 225 | 5.5 ms | 8.2 ms | 1268, 1754 | 34 / 32, 2.13 ms (3464 sleeping) | 1717 → 1714 MB |

After the memory fix and occlusion turned off by default (main `2a4d1ba`, 13:24, load 13 to 16, 1 round):

| Variant | Mean FPS | Frame p95 | Camera meshes (mean, max) | Regions (entered / left, worst work) | Images in memory (start / peak / end) | Memory above the base (start / peak / end) |
|---|---|---|---|---|---|---|
| no regions | 124 | 9.6 ms | 5385, 11295 | — | — | 1813 / 1813 / 1808 MB |
| 64 m regions, 160 m load | 160 | 9.0 ms | 1221, 1705 | 34 / 32, 2.27 ms | 131 / 467 / 290 | 321 / 926 / 632 MB |
| regions + sleep at 60 m | 184 | 8.0 ms | 1223, 1704 | 34 / 32, 2.18 ms | 131 / 467 / 290 | 325 / 858 / 708 MB |

Memory above the base along the route, with regions (MB): 321, 514, 629, 773, 858, 856, 889, 926, 749, 774, 632
(from 0% to 100%, every 10%). Now it rises and falls. It falls less than it rises because macOS is slow to take back
graphics card memory, and because animated models stay in the animation cache (`anim::Rigs`) while the scene is
open (André's caveat; half the pieces are models, and one of the two .glb files has animation).

With `8fd422e` (the starting region also leaves, an animated model leaves the cache when nobody uses it, leaving happens before
entering; 14:10, load 14, 1 round):

| Variant | Mean FPS | Frame p95 | Camera meshes (mean, max) | Regions (worst work) | Images in memory (start / peak / end) | Memory above the base (start / peak / end) |
|---|---|---|---|---|---|---|
| 64 m regions, 160 m load | 168 | 8.4 ms | 1223, 1703 | 34 / 32 (2.31 ms) | 131 / 350 / 173 | 324 / 660 / 511 MB |
| regions + sleep at 60 m | 190 | 7.8 ms | 1225, 1705 | 34 / 32 (2.24 ms) | 131 / 350 / 173 | 325 / 660 / 575 MB |

Along the route, with regions (MB, every 10%): 324, 515, 552, 576, 660, 636, 651, 574, 570, 647, 511. In the middle of the
route memory sits on a plateau (regions enter and leave at the same rate) instead of growing. Without regions: 1812 MB, flat.

The largest frame at load 16 to 19 varied between 15 and 70 ms, on different seconds each round: it is noise from the busy
Mac, not a fixed region switch. Region work per frame stayed steady at 2.2 ms (2 ms budget).

What the test shows:
- Regions cut what the camera draws by 4 times, and memory follows the route (from +1.8 GB flat to +0.3 to +0.9 GB).
- Occlusion cost about 2.4 ms per frame here, so it was off from then on. Since 20/12 it is another thing, made by the processor, and on
  ("Objects hidden behind walls").

Official round, Mac free (17/12, release, 3 rounds, median; "before" at 14:18 with load 7, "after" at 14:22 with
load 4; after = main with `8fd422e`):

| Binary, variant | Mean FPS | Frame p95 | Largest frame | Camera meshes (mean, max) | Regions (worst work) | Images (start / peak / end) | Memory above the base (start / peak / end) |
|---|---|---|---|---|---|---|---|
| before, no regions | 181 | 7.6 ms | 11.7 ms | 5385, 11295 | — | — | 1805 / 1811 / 1805 MB |
| after, no regions | 197 | 5.8 ms | 9.9 ms | 5385, 11295 | — | — | 1810 / 1814 / 1810 MB |
| after, 64 m regions, 160 m load | 265 | 5.9 ms | 12.2 ms | 1219, 1703 | 34 / 32 (2.14 ms) | 131 / 350 / 173 | 358 / 660 / 510 MB |
| after, regions + sleep at 60 m | 267 | 6.1 ms | 11.1 ms | 1219, 1697 | 34 / 32 (2.13 ms), 3464 sleeping | 131 / 350 / 173 | 326 / 658 / 610 MB |

With regions: +47% FPS over "before", 4.4 times fewer meshes drawn, the largest frame at most 12 ms (no spike
on a region switch) and a third of the memory, which rises and falls along the route. Sleeping does not change FPS here: the pieces only
spin (a light script) and have no physics. Full tables: `/tmp/thais-p20-antes/tabela.md` and
`/tmp/thais-p20-depois/tabela.md`.

André's fixes after this test (17/12):
- Occlusion off by default, on high quality too. (Until 20/12: see "Objects hidden behind walls".)
- Loading only asks for the files of what is born with the scene (what is always there and the nearby regions, `region::first`).
  Each region asks for its own on entering, and they leave memory when it leaves. In the city in `test_scenes/regions` (one
  texture per row), images in memory were 39 → 39 → 39 (start, peak, end). Now they are
  20 → 39 → 31, and the test `regioes_nascem_e_saem_pelo_caminho` checks this.
- On the first frame, the newly created camera was still at zero. That loaded the middle of the map and released the start
  for nothing. Now the engine waits for its position. In the city, regions entered dropped from 38 to 32, which is the
  real route.
- Editor on a huge scene (`regioes` selftest, 8100 boxes, above `editor_limit` 5000): opening dropped from
  70 ms to 39–46 ms, and the engine holds 2048 objects instead of 8100. An object picked outside the view loads
  in 11 to 14 ms. Saving with 75% of the scene outside the engine writes all 8100 boxes, checked on disk.

## Camera on screen (`camera_view`, 17/12/2026, Renan)
Main at `2ecb74e`, release build, `scripts/camera-view-bench.sh` (`test_scenes/light`, with shadows and 8 torches, drawing
every frame at 1280x720, no window, 600 frames). The camera_view sits on an object 40 m up, looking down,
round and orthographic, with a 256 px image. 9 interleaved rounds. Each round is compared with the base of the
same round. Busy Mac (load ~16, with 2 compilations in the queue the whole time), so the range is wide.

| Variant | frame p50 | mean | p95 | extra per frame (median; range without the 2 extremes) | redraws in 600 frames |
|---|---|---|---|---|---|
| no camera_view | 12.42 ms | 12.66 | 13.56 | - | 0 |
| default camera_view (10 per second) | 12.65 ms | 13.00 | 14.54 | **+0.32 ms** (−0.04 to 0.62) | 86 |
| camera_view with `fps: 0` (every frame) | 13.65 ms | 13.81 | 16.23 | +0.94 ms (0.77 to 2.79) | 602 |

- Each redraw costs ~0.9 ms, and nearly all of it is drawing (the whole scene again, with shadows). The CPU part of
  camera_view, outside drawing, stays at 0.001 ms per frame.
- At the default 10 per second, the cost is close to the 0.3 ms per frame target. To spend less, use a lower `fps`
  or a lower `resolution`. When the image is hidden or the game camera is off, it does not draw.
- Not measured: phone, the editor window and a free Mac.

## 30 animated characters in `forja run` (piece 31, 17/12/2026, Heitor)
Main at `fd1b282`, release build, `scripts/bench-animation.sh` (`test_scenes/animation`, drawing every frame at 1920x1080,
no window and no vsync, 600 frames, with shadow). 30 figures with a 16-bone skeleton and skin (2 different
bodies, animations from another file retargeted to the body). 18 walk in circles moved by the script, 12 stand still,
and all switch animation sets every 2.5 s (0.2 s blend). 5 interleaved rounds, median. Busy Mac
(load ~11, with 2 compilations in the queue).

| Scene | animated models | mean frame (range) | p50 | p95 | skeleton | IK | scripts | memory |
|---|---|---|---|---|---|---|---|---|
| `thirty_empty` (only ground, light and camera) | 0 | 1.45 ms (1.42–1.56) | 1.37 | 1.81 | - | - | 0.04 | 191 MB |
| `thirty` | 30 | **1.85 ms** (1.73–2.40) | 1.79 | 2.24 | 0.15 | - | 0.12 | 205 MB |
| `thirty_ik` (IK on both feet of every figure) | 30 | 1.91 ms (1.87–2.87) | 1.85 | 2.23 | 0.15 | 0.04 | 0.13 | 205 MB |

- **60 fps target (16.7 ms) met with plenty of room:** 30 characters cost +0.40 ms per frame and +14 MB. The worst p95
  (2.24 ms) is ~13% of the budget.
- **Where the 0.4 ms goes:** Bevy's skeletal animation costs 0.15 ms (`skeleton_ms_avg`, new in the
  `run` report). The rest splits between moving the bones to the world, the script that moves the 18 figures, and preparing the skins
  for the GPU. A round with `FORJA_PERF=1` shows post +0.24 ms, the fixed step +0.37 ms and render prep
  +0.1 ms. That mode is heavier than normal, so the numbers only work as proportions.
- **IK on the 60 feet:** +0.04 ms (a ray down to the ground at each foot).
- **How to repeat:** `scripts/bench-animation.sh` compiles through the queue. `--sem-build` only measures. `BIN=` measures a copy of the
  binary, so another compilation does not swap the file mid-measurement.
- **Not measured:** phone, the editor window and a free Mac. The "in the editor" target (GAME_FEATURES.md) is left for
  Thaís's test (34).

## Animator: 30 characters with a state machine (U2, 18/12/2026, Heitor)
Before = main at `b2bf37b` (no animator), after = the same main plus only the animator changes (what reached main in `63cfe6a`),
both release builds, run one after the other on the same scene files (`test_scenes/animation`, 1920x1080, 600 frames,
drawing every frame, no window). `thirty_animator` has the 30 figures of `thirty`, each with an animator from one shared
file (`animators/crowd.animator.json`): 2 layers (a 1D blend tree idle/walk/run by speed, and an arm layer with a bone
mask that waves on and off every 2.5 s) and `speed` set by the script every frame. 10 interleaved rounds, median.
**Very busy Mac** (load 14 to 18, 2 compilations of other agents in the queue), so the ranges are wide.

| Build | Scene | mean frame (range) | p50 | p95 | skeleton | animator | scripts | memory |
|---|---|---|---|---|---|---|---|---|
| before | `thirty_empty` | 1.96 ms (1.61–4.08) | 1.91 | 2.71 | - | - | 0.07 | 192 MB |
| after | `thirty_empty` | 1.83 ms (1.59–3.87) | 1.83 | 2.64 | - | - | 0.06 | 192 MB |
| before | `thirty` (no animator) | 2.75 ms (2.35–4.05) | 2.46 | 3.31 | 0.20 | - | 0.19 | 206 MB |
| after | `thirty` (no animator) | 2.53 ms (2.36–4.58) | **2.45** | 3.23 | 0.18 | - | 0.18 | 206 MB |
| after | `thirty_animator` | 2.67 ms (2.30–3.62) | **2.54** | 3.33 | 0.18 | **0.04** | 0.20 | 206 MB |

- **A character without an animator costs the same as before** (p50 2.46 → 2.45 ms, the difference is noise): the
  animator systems only run when some object has one (`run_if`), and `anim.rs` only gained a `Without<Machine>` filter.
- **30 characters with an animator cost +0.09 ms per frame (p50) over `thirty`**: 0.04 ms is the state machine itself
  (`animator_ms_avg`, new in the `run` report: parameters, transitions, blend weights, events and the weights of every
  clip), the rest is the extra clips Bevy blends (blend tree and arm layer). No extra memory. The worst p95 (3.33 ms) is
  20% of the 60 fps budget (16.7 ms).
- **Shared:** one Bevy animation graph per model + animator file, built once and used by every figure.
- **How to repeat:** `scripts/bench-animation.sh` now also measures `thirty_animator` and has an `animator` column
  (`--no-build`, `ROUNDS=`, `SCREEN=`, `SCENES=` and `BIN=`). The before/after above used two copied binaries.
- **Not measured:** phone, the editor window, and a free Mac.

## Project shader with shadow and image, physical sky (phase 2 items 28 and 29, 17/12/2026, Júlio)
`forja run` drawing every frame (photo on the last one), **release** (`FORJA_PLAYER=target/release/forja_player`), high,
1280x720, 300 frames, 5 interleaved rounds (each round goes through the 5 scenes), Mac at load ~11 (other builds).
How to repeat: `python3 test_scenes/shader/measure_release.py 5` (build `forja_player` in release through the queue first).

| Scene | p50 (range) | p50 median | p95 median |
|---|---|---|---|
| `test_scenes/shader` `many_without`: 200 objects, regular material | 1.84 to 2.99 ms | 2.16 ms | 3.03 ms |
| `many`: the same with 4 project shaders, with sun shadow | 1.30 to 3.14 ms | 2.24 ms | 3.13 ms |
| `many_tex`: the same with `textured` (512x512 image and shadow) | 1.19 to 3.17 ms | 2.22 ms | 2.84 ms |
| `test_scenes/light` `main`: gradient sky | 7.32 to 9.48 ms | 7.95 ms | 9.90 ms |
| `test_scenes/light` `atmosphere`: physical sky | 7.82 to 8.85 ms | 8.23 ms | 9.58 ms |

Within the noise in both cases. Details in docs/EFFECTS.md (items 28 and 29).


## Baked lighting (piece 30, 17/12/2026, André)
Optional feature: only those who mark objects `static` and a `baked` light pay for it; a scene without `lightmaps/` stays the same (the systems do not run).
Bake: `forja_bake <project> <scene>` (or the editor button), 4 cores, deterministic; the neighborhood took 1.4 s (2.3 s since 20/12, with the light grid and the edges of the walls).
`forja run` in release, 600 frames, 3 alternating rounds:

| Scene `test_scenes/baked_light` (257 static blocks, baked sun) | p50 | p95 | Meshes | Shadows drawn | Memory |
|---|---|---|---|---|---|
| Real-time light (no `lightmaps/`) | 1.5 to 2.9 ms | 2.4 to 3.4 ms | 102 | 24 | 173 MB |
| Baked light (3 MB in `lightmaps/neighborhood/`) | 2.6 to 3.2 ms | 3.3 to 3.9 ms | 102 | 0 | 185 MB |

On the Mac it costs ~0.5 ms of CPU in preparation; the expected gain is on the phone GPU, still unproven on a device. Per `FORJA_PERF`, the difference is render prep (`r_preparar` 0.92 -> 1.41 ms). Status: done, optional;
device test missing.

## AI painting 2D tiles through MCP (F25, phase 2 item 25, 17/12/2026, Caio)
Test `api::tests::mcp_paints_tiles_and_editor_follows` (`cargo test -p forja_cli --bin forja mcp_paints -- --nocapture`),
on the neutral scene `test_scenes/tilemap`, test profile (optimized with debug info). Each request is a `scene_edit` with `paint`:
it writes the scene and the history, sends the change over the local network to the open editor's hub, and the editor applies it to its copy.
The clock covers all of that. 5 rounds, median (range). Busy Mac, with other compilations in the queue.

| Request (200 × 50 map) | request time |
|---|---|
| Batch of 220 cells (`cells`; the 16 × 6 map grows to 200 × 50) | 1.48 ms (1.36–1.67) |
| 100 × 15 area (`rect`) | 1.15 ms (0.95–1.21) |
| Bucket fill on empty space, ~8 thousand cells (`fill`) | 1.25 ms (1.16–1.39) |
| Erase: bucket back and 20 cells (`tile: -1`) | 1.05 ms (1.02–1.37) |
| Undo each of the 4 (`undo`, one step per request) | 0.85 to 1.16 ms |

- **< 100 ms target met with plenty of room:** the worst request is ~1.7% of the target. The test has no clock limit. It
  checks that the editor sees the same map as the disk after each request and each undo.
- **LEVE, request size:** before, the AI rewrote the whole `map` in `upsert` (10,200 bytes for the area). With
  `paint` it is 46 bytes.
- **Undo memory:** the history keeps the map before and after each request, 70 KB for 4 requests (~17 KB each
  on a 200 × 50 map). The history already has a cap of 100 steps and 4 MB.
- **Not measured:** drawing in the editor window (the frame after the change arrives) and the phone.

## Enemies on terrain (piece 32, 17/12/2026, Dev Senior)
`test_scenes/terrain`, scenes `walk` (400 x 400 m relief with cliffs; 20 kinematic `nav_agent` agents following a target
that moves, each 108–235 m from it, with detours of 200 to 460 m) and `walk_large` (1 x 1 km, 40 agents at 120–300 m).
Release, no window, 5 interleaved rounds, median, Mac load 10 to 13. `nav_ms` is new in the `run` report:
time spent finding paths and walking per step (mean and worst).

| Scene | | arrived | no path | frame p50 | p95 | mean `nav_ms` | worst step | instructions | memory |
|---|---|---|---|---|---|---|---|---|---|
| `walk` (90 s) | before | 4 of 20 | 16 | 4.13 ms | 5.30 ms | 3.16 ms | 7.1 ms | 164 bn | 108 MB |
| | after | **20 of 20** | 0 | **0.77 ms** | 3.21 ms | **0.37 ms** | 4.9 ms | 62 bn | 39 MB |
| `walk_large` (90 s) | before | 40 of 40 | 1 | 0.74 ms | 1.62 ms | 0.04 ms | 12.4 ms | 44.4 bn | 40 MB |
| | after | 40 of 40 | 0 | 0.71 ms | 1.57 ms | 0.02 ms | 1.0 ms | 42.5 bn | 40 MB |
| 20 agents at 60–110 m (40 s) | before | 19 of 20 | 1 | 0.93 ms | 2.04 ms | 0.30 ms | 4.4 ms | 22.8 bn | 54 MB |
| | after | 20 of 20 | 0 | 0.66 ms | 1.53 ms | 0.04 ms | 4.2 ms | 18.3 bn | 39 MB |

In the first 5 seconds of `walk`, when all 20 search at once: `nav_ms` 2.46 → 1.23 ms, worst step
4.96 → 2.04 ms (4 rounds).

**In the editor window** (`walk` suite, `FORJA_EDITOR_SUITE=andar forja_editor test_scenes/terrain`, release, load ~7,
2 rounds before and 3 after, not counting the 1st warm-up one):

| | editor idle on the scene | walkable area ready (button) | game, 5 s searching | game, 20 s walking |
|---|---|---|---|---|
| before | 1.8–1.9 ms | 65–67 ms | 2.0 ms (p95 3.8) | 2.0–2.1 ms (p95 4.4–4.5) |
| after | 1.8 ms | 62–64 ms | **1.8 ms** (p95 3.0) | **1.8 ms** (p95 3.0) |

What changed:
- **Relief read straight from the grid.** Height and slope come from the terrain image, with no ray. Where the slope is gentle
  around the body, it fits with no body test. The body test against the relief did not work before either:
  physics answered "don't know" and the body went through the cliffs.
- **Big cells for long paths.** A search with 0.2 m cells stopped at 60 thousand cells (about 50 x 50 m) and
  said "no path". Now it first tries cells of up to 8 m, checking each straight stretch, and the small cells
  are kept for narrow passages.
- **Target out of reach.** Before, each agent searched again every 1 s forever, spending the whole step. Now the
  agent looks around the target and retries more and more slowly, up to 8 s. If the target or the scenery changes, it retries right away.
- **At most 4 start searching per step**, and the cost counts the real tests. That is why the worst step dropped.
- In the button's area, the tiles follow the slope.
- **Dynamic body:** all 20 also arrive, but a body can leave the ground when running over a hill (up to a 3.6 m
  drop in the test), because it is real physics. The kinematic one stays glued to the ground: at most 0.21 m above and 0.03 m
  below the drawn surface.

Not measured: phone. The photos from the suite and from `run` came out black or were not saved: the Mac screen was asleep.
Agents do not yet avoid each other.

## Navigation and multiplayer (U8, 18/12/2026, Dev Senior)
Release, no window, base `fe991d4` (main) vs the U8 commit on top of it. Instructions retired are the steady measure;
the Mac had a load of 24 to 27 (other builds), so times are noisy. Medians of interleaved rounds.

**Nothing new costs anything when it is not used** (`test_scenes/basic`, no agents and no room, 600 frames, 6 rounds):
5.559 → 5.591 billion instructions (+0.6%, inside the noise: 4.80–5.85 vs 5.44–5.83). With no room there is no thread
and no system; with no agent walking, the avoidance does not even list who is near.

| Scene | | arrived | closest two agents | mean `nav_ms` | worst step | instructions |
|---|---|---|---|---|---|---|
| `test_scenes/network` corridor: 50 agents, 25 each way, 20 m x 6 m | before (no avoidance) | 50 in 12 s | **0.00 m (on top of each other)** | 0.09 ms | 1.88 ms | 29.0 bn |
| | after | 50 in 18.5 s | **0.62 m** (bodies 0.70 m) | 0.19 ms | 1.88 ms | 29.7 bn (+2.7%) |
| `test_scenes/terrain` walk: 20 agents on relief, 90 s | before | 20 of 20 | | 0.60 ms | | 41.9 bn |
| | after | 20 of 20 | | 0.66 ms | | 42.9 bn (+2.5%) |

The 50 agents take longer because they now walk around each other instead of through; none stands still for 2 s
(test `fifty_cross_a_corridor`, 10 cm in any 2 s until it arrives) and none goes into a wall. Goal of the criteria:
50 agents under 1 ms per frame; measured 0.19 ms (0.11 ms in the test without load).

**Multiplayer** (`crates/forja_runtime/tests/multiplayer.rs`, example room server on this Mac):

| | round trip | drawn behind | lost | data per player | network step |
|---|---|---|---|---|---|
| 2 games, 150 ms added each way, 2% of position updates lost | 317 ms | ~200 ms (+ one update) | 5 | 2.5 KB/s | |
| 8 players (1 game + 7 bots), each sending its character 20 times per second | 17 ms | | 0 | **7.6–7.8 KB/s** (goal < 10) | 0.02 ms |

Before the rounding fix the 8 players used 14.3 KB/s: numbers went out as `0.47900000214576721`. Now positions go in
centimeters and rotations with 3 digits, and the server sends the others' updates together every 50 ms.

On the other player's screen, its character moves at the speed it walks (2.0 m/s on average) with no jump above
1.6x and no stop below 0.4x in 180 steps, with the bad network on. Room values (a counter both add to) end equal on
both; a script field (`hp`) reaches the other one even when position updates are lost.

Not measured: phone, and the editor window (with Thaís). Captures of `run` were not saved: the Mac screen was asleep.

## Profiler, physics on the relief, ragdoll, cloth and the idle game (U3, U7, idle; 18/12/2026, André)
Mac M-series, dev profile (optimized + debug info), 4 build jobs, other builds in the queue (noise ~0.3 ms). Thaís
checks and fills the U3 and U7 lines of the table below.

| Measure | Before | After | Goal |
|---|---|---|---|
| Box 1 m on the 22° ramp of `test_scenes/physics` (relief 257 × 257 over 80 m) | slid 9.8 m down, up to 2.96 m/s | still: 0.003 m/s, 0 m moved | rests |
| Menu standing still (`test_scenes/screens`, dev player, 2 rounds, `FORJA_IDLE=0` vs on) | 140% and 78% CPU | 9.1% and 8.4% | < 5% (exported, release) |
| 10 ragdolls falling at once (`ten` vs `ten_still`), physics per frame | 0.30 ms | 0.81 ms (+0.5) | < 2 ms added |
| Cape 20 × 20 (400 points, 2 spheres, wind), per 60 Hz frame | — | 0.27 ms | < 0.5 ms |
| Profiler collecting, `relief` frame (2 rounds) | 2.06 / 1.50 ms | 2.09 / 2.01 ms | < 0.3 ms; off = 0 |
| Profiler physics vs `run` physics | 0.31 / 0.29 ms | 0.30 / 0.29 ms | within 10% |

The idle game still draws 4 frames per second (it wakes every 0.25 s so the game clock never loses time) and runs
the fixed steps, so scripts and timers keep their pace. In the dev player that is the 8%; the exported release game
should be lower (Mateus measures the `.app`). The second profiler round is noise: the "off" run fell to 1.50 ms.
In `forja run` without captures nothing is drawn, so drawing, draw calls and objects are 0 there; with a capture
frame or in the editor and the player they are measured.

## `forja run` memory: 16/12 vs 17/12 (Thaís)
Rodrigo's request: Yasmin's `make lightweight` gave 112 MB for `forja run` (16/12: 101 MB). Comparison of 581d500 (the 16/12 measurement) with 2ea4c14
(main on 17/12), on clean copies (`git archive`), with the same project (the 16/12 `projects/ilha`), interleaved rounds and the Mac at load
10 to 14. RSS = peak RSS from `/usr/bin/time -l`, the `make lightweight` number. Footprint = peak memory footprint of `forja_player` itself, which
runs wrapped in `/usr/bin/time -l`.

| Profile | RSS 581d500 | RSS 2ea4c14 | Player footprint 581d500 | Player footprint 2ea4c14 | Code (player `__TEXT`) |
|---|---|---|---|---|---|
| release (5 rounds) | 79.2 MB (78.2 to 80.8) | 81.8 MB (81.3 to 82.4) | 41.5 MB | **22.8 MB** | 65.7 → 74.0 MB |
| debug (4 rounds) | 103.8 MB (102.5 to 105.2) | 106.6 MB (106.4 to 106.9) | 47.8 MB | **27.3 MB** | 93 → 104 MB |

- The +11 MB does not repeat: RSS rises 2.6 to 2.8 MB, and only because of code. The code actually resident in memory went from 33 to 37 MB.
  That is clean memory, which the system drops and rereads from disk. The code grew with the new features added up (networking with rustls, ring and
  webpki-roots, sound mixer, packs, languages, regions); no single commit explains it.
- The player's dirty memory halved (Malloc Small 31 → 16 MB, Malloc Large 6 → 0). Graphics are not included: run without photos uses no
  graphics card memory.
- Today's `test_scenes/basic` project gives the same as the 16/12 ilha (106.9 MB in debug).
- Since then `scripts/lightweight.sh` shows both lines: RSS (target < 150 MB) and the game's peak footprint (must not rise above the base above).
  First release round with the new line: RSS 87 MB, footprint 23.3 MB.

## Unity parity: base before U1 to U10 and the line of each piece (U11, Thaís)
Base measured on 18/12 at `bbf4172` (main before any U piece), Mac busy with other team builds (load 12 to 14),
3 rounds. Every U piece repeats the same set before it becomes "done" (GAME_FEATURES, "Unity parity"); a number worse than
the base by more than the spread below becomes a notice to the owner and to Rodrigo.

The set, every step through `scripts/queue.sh`: `make lightweight` (debug) and `BIN=release make lightweight`, then, in
release, `forja bench`, `forja bench --objects 10000` and `forja bench grande`.

| Measurement | debug | release | Goal |
|---|---|---|---|
| Idle editor, CPU | 0.1% (2 rounds; the 1st had someone moving the mouse over the window) | 0.1 and 0.7% | < 2% |
| Idle editor, memory (RSS) | 351 to 353 MB | 318 to 341 MB | < 250 MB (still above, as on 17/12) |
| `forja run` 600 frames, RSS | 107.2 MB (106.9 to 107.4) | 82.2 MB | < 150 MB |
| `forja run` 600 frames, game peak footprint | 27.5 MB (27.2 to 28.0) | 23.0 MB | not above 17/12: 27.3 / 22.8 MB ✓ (noise) |

**`make lightweight` measured a player that does not ship.** It built the player in the same `cargo build` as the
editor, so Cargo merged the features and the player got editor-only code: 114.7 MB RSS and 29.0 MB footprint in debug
(24.1 MB in release), against 107.2 / 27.5 MB for the player built alone (3 interleaved rounds, same commit). It looked like
a +1.6 MB regression since 17/12; bisecting showed no commit that causes it. `scripts/lightweight.sh` now builds the
editor and the game in two separate builds, and the base above is the player built alone.

| `forja bench` (release, median of 3) | frame p50 | p95 | mean | scripts | physics | load |
|---|---|---|---|---|---|---|
| 1500 objects, 600 bodies, 300 scripts | 2.07 ms (1.83 to 2.42) | 3.34 | 2.27 | 0.49 | 0.47 | 42 ms |
| 10 thousand objects (2 rounds) | 2.05 ms | 2.9 | 2.14 | 0.53 | 0.42 | 88 ms |
| `bench grande` (10 thousand objects, 61 scenes, 200 scripts) | 3.58 ms (3.55 to 4.7) | 5.15 | 3.73 | 1.60 | 0.83 | 125 ms |

`bench grande`, also: `check` 132 ms (126 to 141), `check` after changing 1 file 60.8 ms, `edit` of 1 object in the CLI
40.2 ms, history after 5 edits 1817 bytes.

**After the first U commits** (`d888493`: U5 decals and fog, U6 graph core, U2 animator, U9 cameras, U10 Mac export),
2 rounds, fixed script: `forja run` RSS 108 to 109 MB debug and 83 to 84 MB release (+1 to 2 MB of code), footprint
27.4 to 27.5 MB debug and 22.5 to 23.2 MB release (same as the base); idle editor 0.1% in debug (the release rounds had
someone typing into the window). The benches ran with load 20 and 200 MB of free memory (stress p50 2.8 to 3.5 ms): not
comparable, they are measured again with the Mac calm.

**Line of each piece.** Scene names and goals come from GAME_FEATURES, "Unity parity" (Lara). The `run` test goes in
`crates/forja_runtime/tests/` (or `forja_cli/tests/` for MCP and builds) and runs in `check.sh`.

| # | Piece | Proof scene | Goal (GAME_FEATURES) | Measured | Status |
|---|---|---|---|---|---|
| U1 | Templates | `test_scenes/prefabs` (`generate_u1.py`) | 200 copies share models and materials; opening a scene with 200 copies, no spike above 2 ms | 200 copies of a template: frame p50 **0.72 ms**, the same 200 written out 0.73 (no extra cost); opening 88 and 88 ms; largest frame **1.72 ms**. Making 50 copies a second and giving the oldest back above 200: p50 0.75 ms, largest frame 1.47 (release `0452e6c`, high, 1280x576, 600 frames, middle of 5 interleaved rounds) | `tests/prefab.rs` ✓ |
| U2 | Animator, shapes | `test_scenes/animation` (`thirty_animator`, `thirty`, `thirty_empty`) | 30 characters with Animator at 60 fps in `run`; extra cost over F31 | 30 characters with the Animator: frame p50 **0.72 ms**; with `play_animation` 0.71; without characters 0.65. The processor of all the threads: 1.50, 1.46 and 1.09 ms. The Animator adds **0.01 ms** to the frame and 0.04 ms of processor over the clips (release `0452e6c`, 5 interleaved rounds) | `tests/animation_scene.rs` ✓ |
| U3 | Performance | `test_scenes/profiler` | closed tab costs nothing; recording < 0.3 ms per frame; numbers within 10% of `forja bench` | recording **+0.04 to +0.05 ms** per frame (`relief` 1.07 → 1.12 ms, `profiler` 4.19 → 4.23 ms, median of 3, release); profile physics = `run` physics (0.17 / 0.17, 0.19 / 0.19 ms); 2 spikes found in 300 frames; proof 1/1 | `tests/profiler.rs` ✓ (André); editor window ✓ scene; Performance tab not in the suite yet (Fernanda) |
| U4 | Pause points | `test_scenes/pause_points` | no pause point: scripts at most 3% slower (bench, 300 scripts) | — | waiting |
| U5 | Light | `test_scenes/light` (`generate_u5.py`) | 2 lamps and 1 spot with shadows < 2 ms per frame; 100 decals < 1 ms | shadows of 2 lamps and a spot **+0.59 ms** per frame (`room_bare` 1.25 vs `room_no_shadows` 0.66 ms); 25 decals +0.05 ms, 100 decals **+0.06 ms**; the reflection probe +0.02 ms per frame (release `0452e6c`, 5 interleaved rounds) | `tests/decal_script.rs`, `tests/light_grid.rs` ✓; the probe's capture draws one face per frame: largest frame 13.0 ms (17.4 before), the faces' first shaders (see below); with the sky's reflection in the faces (20/12) a live probe compiles once instead of twice (6 pipelines instead of 9), the first capture ~1 ms longer (14.1 ms) |
| U6 | Shader graph | `test_scenes/shader` (`many_water_graph`, `many_water`) | graph water at most 5% over the hand-written one | graph water: frame p50 **0.60 ms**, the hand-written one 0.60 (p95 0.66 and 0.67; release `0452e6c`, 5 interleaved rounds): the same | `tests/shader_moves.rs` ✓ |
| U7 | Physics | `test_scenes/physics` | 10 ragdolls < 2 ms of physics; 400-point cape < 0.5 ms | 10 ragdolls **+0.46 ms** of physics (`ten` 0.65 vs `ten_still` 0.19 ms, release, 3 rounds); cape 20 × 20 **0.24 ms** per frame (dev, 3 rounds); proofs 7/7 (`relief`), 5/5 (`people`), 2/2 (`ten`) in release | `tests/physics.rs` ✓ (André); editor window ✓ (4 scenes, 0 errors) |
| U8 | Navigation, network | `test_scenes/network` | 8 players at 20 updates/s < 10 KB/s each; 50 agents avoiding < 1 ms | 8 players (7 that send their state 20 times a second): **7.7 KB/s** for one player, sent and received together (11 KB out and 68 KB in over 10 s); 50 agents in `corridor`: navigation **0.10 ms** per frame (scripts 0.28 ms, frame p50 0.64 ms; release `0452e6c`, 5 interleaved rounds) | `tests/multiplayer.rs` (`eight_players_use_little_data`, < 10 KB/s), `tests/nav.rs` ✓ |
| U9 | Cameras | `test_scenes/camera` | hidden-target check < 0.2 ms with 200 objects | **0.004 ms** per frame with 200 boxes and see_through on (0.004 off); frame 1.22 vs 1.17 ms (release, 3 interleaved rounds, noise); `proof.json` 13/13 in release | `tests/camera.rs` ✓; editor window ✓ (see below) |
| U10 | Mac, Windows, Linux, Web | `test_scenes/basic`, `test_scenes/screens` | Mac player in a menu < 5% CPU; empty game < 30 MB on Mac, < 15 MB compressed on Web | — | waiting |

U1, U2, U5, U6 and U8 measured on 20/12 (`docs/BENCH.md` numbers of the evening). In U5 the reflection probe drew its six
faces in one frame: 17 ms when `room_probe` opened. Since 20/12 it draws one face per frame and filters once per capture:
the largest frame is 13.0 ms (17.4 before, release, 5 interleaved rounds), all of it the first compile of the faces' shaders
(5 pipelines, once per scene); a live probe (`update_every: 30`): p95 3.28 -> 2.28 ms, worst frame after the first 2 s
4.24 -> 2.84 ms (`docs/EFFECTS.md`, "Probe capture, one face per frame").

U9 in the editor window (`scripts/proof-editor.sh camera`, release, `d27768a`): scenes `main` and `many` open, play and
stop with 0 errors and 0 warnings in the log, Play in 5.5 and 7.2 ms, 135 to 137 frames/s; in the Game tab of `main` the
wall between the camera and the character is faded. The separate game photo of the suite came out black (variation 0.0)
for both scenes and also for `test_scenes/basic`, so it is the suite's photo, not U9: the `run` photos stand in for it.

U3 and U7 in the editor window (`scripts/proof-editor.sh physics profiler`, release, `13c63e3`): `people`, `relief`, `ten`,
`ten_still` and the profiler `main` open, play and stop with 0 errors and 0 warnings, Play in 7.2 to 7.6 ms, 136 to 144
frames/s. Same black suite photo as above. In `forja run` the profile shows "screens" at 0.33 to 0.43 ms and "other" at
0.45 ms in scenes with no screen at all (`relief`, `profiler`): asked André whether that is real cost or how it is split.

## Store screenshots and preview made by playing (S4, 18/12/2026, Thaís)
`forja capture` on a copy of `test_scenes/store_media` (`9b580fc`, debug, through `scripts/queue.sh`, load ~20):
PT-BR and EN-US, 30 screenshots (5 per size: phone 1080 x 1920, iphone_6_3 1206 x 2622, iphone_6_9 1320 x 2868), 2 feature
graphics 1024 x 500 and 2 preview videos of 20 s at 886 x 1920.

| Measurement | Value |
|---|---|
| Time, whole set | 52 s |
| Peak memory (`/usr/bin/time -l`, the run included) | 975 MB RSS, 102 MB footprint |
| Files | 86 MB: screenshots 34 MB, videos 52 MB (10.9 Mbit/s each) |
| PNG | all 34 at the right size, no alpha (`sips`) |
| Video (`ffprobe`) | H.264 High 4.0, yuv420p, 30 fps, 20.0 s, AAC stereo 48 kHz (silent: the scene has no sound) |

- Outside `store/` only the `.forja/` cache changes.
- Since `6417023` the capture writes only raw game prints, to `store/captures/`. The final store image (background,
  caption, art) is made by the game maker's AI in `store/screenshots/`, which the capture never writes or deletes. The
  numbers above were measured before that change, with the old frame and caption.
- `crates/forja_cli/tests/capture.rs` (in `check.sh`, 8 s): short bot plan, 2 sizes, 2 languages and the feature graphic;
  checks size, no alpha, that the game runs in each language (the title changes), no flat band at the top, and that an
  image in `store/screenshots/` survives a new capture. The video is only checked by hand (it needs ffmpeg on the Mac).

## Screens for the migration: clip, horizontal list, set_size, text box (18/12/2026, Dev Senior)

Load-independent A/B: instructions retired (`/usr/bin/time -l`), 5 interleaved runs of the existing screen test
`lista_rola_toca_digita_e_pausa` (80-item vertical list scrolled by finger and wheel, tabs, field, pause panel), test
binary at base `e7121d9` vs this change.

| | Median | Runs (billions) |
|---|---|---|
| Before | 4.009 | 4.215, 4.009, 3.986, 3.999, 4.014 |
| After | 4.022 (+0.3%, noise) | 4.220, 4.022, 3.995, 4.016, 4.037 |

- Everything is opt-in: a scene without `clip`, `direction`, text `width` or `outline` builds the same nodes as before.
- Touch clipping walks up each touchable's parents only when the screen moved (same rule as before for list rows).
- Outline = 4 copies of the text behind it (like Unity's Outline); they only update when that text or its size changes.
- Text shadow offset now scales with the screen like everything else (same 1.5 points; 1.5 px on a 390-point phone).

## Screens for the migration: rotation and `ui_blend` (19/12/2026, Dev Senior)

Load-independent A/B: instructions retired (`/usr/bin/time -l`), 5 interleaved runs of the screen test
`lista_rola_toca_digita_e_pausa`, test binary at base `4cea3f0` vs this change.

| | Median | Runs (billions) |
|---|---|---|
| Before | 4.072 | 4.033, 4.062, 4.103, 4.072, 4.080 |
| After | 4.081 (+0.2%, noise) | 4.197, 4.036, 4.084, 4.081, 4.074 |

- `rotation`: the turn system only runs while some screen item has a turn; touch keeps the plain box test for items that
  aren't turned and only maps the finger into a turned item's own space for turned ones.
- `ui_blend: "gamma"`: off by default, nothing runs. On, it costs two full-screen passes per frame on the interface camera
  (image to gamma before the UI, back to linear after) and re-encodes the colors of UI items only when they are re-extracted.

## Screens for the migration: draw order, list template order, scale with shadow and outline, set_image (19/12/2026, Dev Senior)

Same A/B (instructions retired, 5 interleaved runs of `lista_rola_toca_digita_e_pausa`), base `3d46615`.

| | Median | Runs (billions) |
|---|---|---|
| Before | 4.232 | 4.325, 4.172, 4.222, 4.251, 4.232 |
| After | 4.234 (+0.05%, noise) | 4.362, 4.194, 4.212, 4.241, 4.234 |

- Draw order costs nothing per frame: each screen item gets a `ZIndex` from its place in the scene once, when it spawns.
- `ui_to` scale now goes through the same pose system as rotation, which only runs while an item is turned or scaled.

## Closed screens cost (almost) nothing (19/12/2026, Dev Senior)

Neutral scene: camera, ground, a HUD text and 5 screens (`panel` roots) with 826 items each (text, image, panel, button
in turn: 4,135 objects, ~12,900 entities), all closed with `set_visible(root, false)` in `on_start`. Control: the same
4,135 objects with no screen components. Instructions retired per frame (`forja_player` under `/usr/bin/time -l`,
(1,500 frames - 300 frames) / 1,200), 3 interleaved runs each, base `1ca0747`.

| Per frame | Base | After |
|---|---|---|
| 5 closed screens | 35.7 M (35.7, 36.0, 35.7) | 10.96 M (10.3, 11.0, 10.96) |
| Same objects, no screens | 7.9 M | 7.9 M |
| Cost of the closed screens | 27.8 M | 3.1 M (-89%) |

`forja run` wall time p50 on the same scene after the change: 0.97 ms closed screens vs 0.80 ms control.

- A closed root takes the `Node` off itself and everything inside (kept in `Stowed`): Bevy UI walks the tree from
  rooted Nodes every frame (layout sync, stack, clipping), so the closed subtree is no longer walked. Opening puts the
  Nodes back before the layout of the same frame (test `closed_screen_leaves_ui_and_comes_back_the_same`).
- An item closed inside an open screen leaves the layout with `Display::None` and comes back with its old display.
- What is left (~3 M) is Bevy scanning components that still exist (text, colors) for changes.
- Also: the button color system only looks at buttons when the pressed actions change, the joystick knob only writes
  its Node when it moves (it rewrote it every frame, which redid the layout), and bars only when their value changes.

## `stretch` on panel and image (19/12/2026, Dev Senior)

Same A/B (instructions retired, 5 interleaved runs of `lista_rola_toca_digita_e_pausa`), base `a8d6d64` built in its
own target folder.

| | Median | Runs (billions) |
|---|---|---|
| Before | 4.024 | 4.167, 4.011, 4.024, 4.000, 4.041 |
| After | 4.030 (+0.15%, noise) | 4.181, 4.050, 4.028, 4.029, 4.030 |

- Nothing per frame when nothing changes: stretch is part of the screen layout, which only runs when the screen size
  changes or an item is added, moves or is resized. Stretched items are placed outside-in in that pass, so a child
  that also stretches (or is anchored right) counts from its parent's new size in the same frame.

## The editor's Play on a large scene: 20.6 -> 7.3 ms per frame (19/12/2026, Dev Senior)

A large open-world game scene (2,571 objects, ~1,000 screen items), Play in the release editor (1440x900 window),
`FORJA_EDITOR_SUITE=jogar FORJA_EDITOR_CENAS=<scene>` (new selftest suite: frames in the editor and in Play, with the
per-phase meter of perf.rs). Found with a `bevy/trace_chrome` build: `style::paint` took 8.2 ms of every frame.

| | Before | After |
|---|---|---|
| Editor, scene open (avg / p95) | 16.1 / 18.1 ms | 5.4 / 6.3 ms |
| Play in the editor (avg / p95) | 20.6 / 32.0 ms (49 fps) | 7.3 / 10.4 ms (138 fps) |
| Update phase in Play | 9.3 ms | 0.37 ms |

- Cause: the editor viewport wrote `Screen` every frame (same size), and a changed `Screen` repaints every styled
  screen item and redoes the screen layout. It now writes only when the size changes.
- The standalone player never had it (p50 11.2 ms medium 1280x720 with the car driving, profile draws every frame now).
## Agents' builds and tests (19/12/2026)
User: the test builds the agents run use too much CPU and memory. Debug, 4 jobs, 2 test threads, through the queue, Mac at
load 6 to 13. Builds and tests: 1 round each. `forja run`: median of 3 interleaved rounds. CPU = user + system.

| What | Before | After |
|---|---|---|
| `cargo test -p forja_runtime --no-run` after an engine change | 41.9 s, 223 s of CPU | **26.1 s, 104 s of CPU** |
| Running those tests (the same 354, all passing) | 202 s, 261 s of CPU | **73 s, 103 s of CPU** |
| `target/` after the first build of those tests | 17.0 GB | **5.6 GB** |
| `forja run`, 4 scenes without photos (18 → 2 threads) | 1.09 to 2.34 s of CPU | **0.47 to 0.88 s** |
| `forja run`, 2 scenes with photos (18 → 2 threads) | 2.54 to 2.58 s of CPU | **1.45 to 1.61 s** |
| `forja run`, 18 tests of a large open-world game, no photos: memory (median) | 2,140 MB | **369 MB** |
| The same 18 tests: CPU and time, added up | 466 s of CPU, 363 s | **228 s of CPU, 196 s** |
| Those 18 tests, pictures not opened: largest memory, footprint and resident | 2,082 and 2,173 MB | **237 and 518 MB** |
| The same, scripts of the 3 tests that make decals | 18.6 s | **14.2 s** |
| The same, scripts of 14 others (the last one only waits for a server) | 68.2 s | **63.0 s** |
| The same 18 with these 3 changes: CPU and time, added up | 194 s of CPU, 166 s | **172 s of CPU, 152 s** |
| A test that follows the clock: 25 s of a small scene | wait in a script loop: 25.0 s of CPU | **`"real_time": true`: 1.6 s of CPU** |
| The same option, after a short stall: the next 54 frames (0.90 s of the clock) | 0.76 s: faster than the clock | **0.87 s** |
| 3 tests of a large game that end by themselves (`until`) and take pictures from the script: CPU and time, added up | 67 s of CPU, 50 s | **41 s of CPU, 28 s** |
| Largest process of the build (memory) | 2.2 to 2.4 GB | the same |
| Builds at the same time | 2, with 4 cores each | **1, with 2 cores** |
| Pieces compiled again by `cargo build -p forja_player` after `check.sh` | 153 (50 of Bevy) | **1 (the program)** |
| The same for `cargo test -p forja_runtime` | 156 (50 of Bevy) | **0** |
| The same for `cargo build -p forja_editor` | 169 (53 of Bevy) | **1 (the program)** |
| The same for `cargo build -p forja_cli -p forja_player` (`dev.sh`) | 83 (48 of Bevy) | **1 (the program)** |
| A script in a slot that calls `cargo` 6 times (build, and the tests of 4 crates): times it compiles `forja_runtime`, `forja_core` and the pieces of Bevy | 3, 6 and 170 | **1, 1 and 69** |
| A folder of your own, ready to build and test | clone and compile from zero: 504 s, 1,020 s of CPU | **`warm.sh --copy`: 5 s** |
| First build of a new clone or worktree (`cargo build -p forja_player`) | Bevy and 500 libraries again | **only our 3 crates: 124 s, 225 s of CPU** |
| The same build in a folder that pulled a change in `third_party/` | Bevy again | **only our 3 crates: 122 s, 229 s of CPU** |
| `check.sh` on a commit that changed `forja_core` (everything of ours compiled again, 803 tests) | a clone first: the 504 s above, and then the check | **`warm.sh`: 409 s, 728 s of CPU, 2.6 GB** |
| The tests of that commit again, nothing changed | | **0.6 s** |
| `cargo build --release -p forja_player` after an engine change | 355 s, 592 s of CPU, 6.4 GB | **301 s, 589 s of CPU, 4.1 GB** |
| Build slot held by scripts that only wait for a fix (20/12, 44 turns of one session in 24 h) | 2.6 of the 11.2 hours it held the slot | **the slot goes to the next build after 60 s** |
| A build behind a script that works 2 s, waits 12 s and works 2 s, and a second build (mock, `FORJA_QUEUE_IDLE=4`) | first waits 16.3 s, second 19.2 s, all done in 24.2 s | **10.4 s, 15.2 s, 20.3 s** |

- 41 test programs became 3 (`tests/all.rs`, `packs`, `multiplayer`). Dependencies have no debug info in dev.
- 2 threads: same report as with 18 in the 6 scenes, and no scene slower.
- `check.sh` no longer runs `cargo check` before clippy, which checks the same code.
- A run with no photos, video or `profile` plays without the video card: no texture or model goes to its memory. Before,
  one script that mentioned `screenshot(` turned the card on for every run of that game. Now the run starts over with the
  card only when a script really takes a picture. Those 18 tests, debug player, 1 round, card off and on one after the
  other: same checks, errors, positions, sounds and variables (only what follows the computer clock changed).
- Without the card the pictures are not opened either: only the size is read from the file, and the pictures inside a model
  become 1 pixel (`blind.rs`). Models are read a few at a time. The same 18 tests, the player of before and the one with the
  3 changes taking turns, 2 rounds: same reports. Largest memory 2,082 → 237 MB (resident 2,173 → 518): the scene with 75
  vehicles went from 2,082 to 181 and loads in 0.3 s instead of 0.9. Median 268 → 222 MB (resident 616 → 507).
- Without the card decals are not cut (`decal.rs`): nobody sees them, and it was up to a third of the script time of a test.
  The list, the limits and the fading stay.
- Putting a number in a property (`this.speed = 3`) made Rhai measure everything inside `this`, for the limit of sizes. Now
  only a value that has a size does it (`third_party/README.md`). This one is also for the game of the player. Measured with
  the two changes above, in the same 2 rounds: the tests with decals have part of it too.
- `"real_time": true` in the plan: 60 frames per second of the clock, and the wait uses no CPU. Online tests waited in a
  loop of the script (`while t.elapsed < 0.0165 { }`), and each one held a core for as long as it ran.
- After a stall, `real_time` (and a multiplayer room) goes on at the speed of the clock, and makes up for two frames at most
  (21/12). Before, the game ran as fast as it could until it reached the clock again: 90 frames with a stall of 1 s in the
  middle took 1.5 s, as if nothing had happened. For that time it was ahead of its server and of the other copy, and in a
  test with two copies the one that had stalled acted before the server let it.
- A run waits for the files that the game asks for while it plays: the model that a script changes, the pictures of an object
  that is born (21/12, `arrived` in `auto.rs`). The faster the runs got, the more frames passed while a file came: 240 frames
  went from 4.2 to 1.3 s of the clock, and a picture of the last one had no car where there was one before. One test of a
  game failed in 10 of 40 runs. Now the next frame has the file, in every run. `timing.files_ms` has the time of the wait,
  and `frame_ms` does not count it. `real_time` and multiplayer rooms do not wait, as in the game of a player.
- A scene that changed while the models of its scripts were still coming never opened when the next one had the same models
  (21/12, `model_files.rs`), in a run and in the game of a player. The same for a scene that opened again with a .glb that has
  no scene inside. Now the first opens, and the second opens and says what is wrong with the file.
- A plan with `until` drew every frame, for the picture of the last one. A plan with no list of pictures has no such picture:
  now the camera rests between the pictures that the script takes, as in a plan without `until` (21/12). A camera that smooths
  over time (`antialias: "taa"`) does not rest: its picture needs the frames before it. Debug player, by turns with the same
  plan drawing every frame, 1 or 2 rounds: same checks, and at most 0.14% of the points of a picture differ.
- `scripts/warm.sh` keeps one folder compiled, in `~/Library/Caches/forja-warm` (18 GB, safe to delete), and checks your
  commit there without the edits of others. `--copy` gives a folder of your own that shares the disk with it until a file
  changes, and takes no turn in the queue. Our programs that keep the path of their folder are compiled again in the copy:
  the rest of the 16 GB stays as it came. A script that compiles now counts as a build in `queue.sh`, also when its name
  does not say so: before, two builds could run side by side like that.
- A script in the build slot that only waits gives the slot away (20/12, `queue.sh`). Agents run whole turns in one
  slot, and after a failed step the turn waited up to 5 minutes for the fix inside it: in 24 hours, 2.6 of the 11.2
  hours that one session held the slot (23%), on a day when those turns alone waited 8.5 hours for it. Now the oldest
  build in line looks every 5 s: when everything under that script is only a shell, `sleep`, `git` or a small text tool
  for 60 s (`FORJA_QUEUE_IDLE`), it takes the slot. The script's next `cargo` or `queue.sh` waits first in line, only
  for the command that has the slot now. Only a build passes its slot on (a game may be measuring), and only a slot
  taken by this version of the queue: an older one frees the slot by its name when its script ends. A lock keeps the
  handover from crossing with the script ending at that moment. Checked with mock builds that only spin: 5 cases, 8
  rounds of 4 scripts and 5 builds at random, and 19 scripts that end within a second of the handover. Never two builds
  at once, none lost its slot while working, and the queue always ended empty. Each handover and each return is written
  in `/tmp/forja-fila/log`.
- Bevy and the libraries are compiled once for the whole Mac (20/12, `scripts/share_compiled.py`, which `queue.sh` calls
  before each `cargo`). `third_party/` has copies of `bevy_ecs`, `wgpu-core` and others, and Cargo only looks at the dates of
  their files: every new clone, and every folder that pulled a change there, compiled Bevy again. In the 5 hours before this
  it was compiled 18 times in 5 folders, counting apart the pieces of clippy, of the tests and of release. Now such a folder
  takes them from one that made them from the same source: the one of `warm.sh`, or one that compiled lately. It is a copy
  that shares the disk, in 3 s, for debug and for release with the 16 pieces below. A source that nobody compiled yet is
  compiled there, as before, and then the others take it. Only pieces that are good by Cargo's own rule are taken, and nothing
  while Cargo works in one of the two folders. When there is nothing to take, the check costs 0.03 s.
- The build scripts of the copies of `wgpu-hal` and `wgpu-core` say that they only read themselves. Without that, a change in
  any file of those crates compiled Bevy again, also in code that only Android uses.
- `tmutil`, which keeps a new build folder out of Time Machine, waits 11 s for its service. The same mark is written directly,
  in 2 ms.
- A whole debug build from zero (`cargo test --workspace --no-run`, 2 cores): 504 s, 1,020 s of CPU, 3.5 GB at the
  peak (all its processes, sampled every second). After a change in `forja_runtime`: 1.3 to 1.5 GB.
- Each form of `-p` had its own Bevy: the crates chosen decide the features of about 20 small crates (serde,
  bevy_utils...), and everything above them is compiled again. `queue.sh` adds forja_editor and forja_cli to the choice,
  which gives the features of the whole project, and names the targets so only what was asked is built. Pieces counted
  in Cargo's own unit graph and confirmed with the real commands. `lightweight.sh` keeps the exact form
  (`FORJA_QUEUE_EXACT=1`): it measures the player as it ships.
- The same rules hold for the `cargo` that a script calls while it holds a slot: `queue.sh` puts `scripts/in_slot/cargo` first
  in its PATH, and that one comes back to the queue. Most scripts of the agents call `cargo` by themselves, so each `-p`
  compiled the engine again and their release builds still took 6.4 GB. To compare two release players, build both in the
  same way.
- A release build through `queue.sh` compiles `forja_runtime` and `forja_core` in 16 pieces instead of 1: that is what used
  the memory. The player that comes out, against the one that ships (4 rounds, one after the other, 3 of those tests without
  pictures and 1 with): same reports, CPU -0.4% to +0.5%, scripts within 1% and physics within 2%, skeletons up to 0.2 ms a frame
  more with 51 people, program 90.3 MB instead of 87.6. What ships and the scripts that measure (`make-app.sh`, `lightweight.sh`,
  `bench-*.sh`, `camera-view-bench.sh`) stay in 1 piece, with `FORJA_QUEUE_EXACT=1`.

## Open world: view distance measured, unseen characters stop posing (19/12/2026, Dev Senior)
Large open-world game scene (1,002 models over ~1,360 x 1,130 m, 51 animated people), standalone player, release,
medium quality, 1280x720, bot driving, 900 frames, `FORJA_PERF=1 FORJA_PERF_GPU=1`. Rounds interleaved; Mac at load 5
to 8 (emulator and builds of other agents), so the absolute times are high and only the A/B side by side counts.

**View distance (not turned on):** the camera's far plane cut from 1000 m to 250 m (temporary build, not on main):

| | 1000 m | 250 m |
|---|---|---|
| GPU per frame | 5.56 to 5.75 ms | 5.49 ms |
| `r_preparar` | 5.36 ms | 5.17 ms |
| Frame p50 | 18.3 to 18.5 ms | 17.9 to 18.3 ms |

- Under 2%, inside the noise: the cost is the city near the camera (half the models within 220 m of the map's middle),
  and copies of a model already go in one draw. A cut changes the horizon (needs fog) for almost nothing: no option now.
- LOD: the engine has it (`lod`), but it needs lighter models made by the game. The most repeated models first. (Since 20/12
  the engine makes them by itself: `docs/BUILD_PIPELINE.md`, 17.3.)
- The sun's shadow is already short: 1 cascade up to 30 m on low, 2 up to 45 m on medium and high
  (since 19/12: 60 m on high, and `shadow_distance` in the scene changes it, docs/EFFECTS.md).

**Unseen characters stop posing (`offscreen.rs`, on by default):** a probe of `Changed<Transform>` showed 1,275 bones
written per frame, all of them really moving (only 18 rewrites with the same value): the 51 people's skeletons, also
behind the camera. Now a model whose skinned meshes no camera and no shadow saw last frame leaves the animation step
(the clip time keeps running). `FORJA_X_ANIM_ALL=1` turns it off for an A/B.

| | Every model posed | Only seen ones |
|---|---|---|
| Bones written per frame | 1,275 | 941 (11 to 27 of 51 people resting) |
| `animation` part of the profiler | 3.82 / 3.89 ms | **2.52 / 2.85 ms** |
| `p_transform` | 3.84 / 4.18 ms | 3.27 / 3.47 ms |
| Instructions (900 frames, whole run) | 208.4 / 207.9 G | 207.7 / 207.3 G (-0.4%) |
| Frame p50 | 13.85 / 14.14 ms | 13.64 / 14.40 ms (noise) |

- Small on the Mac (the animation step is parallel, so the frame barely changes); on a phone with 4 to 8 slower cores
  the parallel step weighs more. Most people stay posed because the sun's shadow sees them (correct: their shadow shows).
- Nothing changes on screen except the frame a model comes into view: it still has the pose it had when it left.
- Test: `animation_scene::unseen_figures_rest_and_wake_up` (camera away: 40 of 40 rest; turned around: all move).
  The `run` report has `timing.offscreen` (models, asleep_avg, asleep_max).

**Characters seen small pose less often (`offscreen.rs`, on by default, 20/12):** a model under 15% of the height of the
view poses its bones every 1/30 s, under 7.5% every 1/20 s and under 4% every 1/15 s, each one on its own frames
(`docs/EFFECTS.md`). `FORJA_X_ANIM_RATE=0` turns it off for an A/B (the unseen ones still rest). Release, M5 Max, high,
1280x576, 600 frames, every frame drawn, all the cores, median of 5 interleaved rounds:

| | Every frame | By the size on the screen |
|---|---|---|
| Open map: models that skip the frame, mean (10.6 more are not seen and rest) | 0 | **25.1** |
| Open map: the skeletons (`skeleton_ms_avg`) | 0.24 ms | **0.18 ms** |
| Open map: `p_transform` | 0.35 ms | **0.27 ms** |
| Open map: processor in each frame, all the threads together | 10.68 ms | **10.50 ms** |
| Open map: frame p50 / p95 | 3.55 / 5.68 ms | 3.55 / 5.68 ms |
| `crowd_far` (12 walkers in four rows): skeletons and `p_transform` | 0.04 and 0.08 ms | 0.03 and 0.06 ms |
| A street without characters: frame p50 | 0.97 ms | 0.97 ms |

- The frame of the Mac does not change: the skeletons and the transforms are parallel, and the frame waits for other things.
  What drops is the work of the processor; on a phone with 4 to 8 slower cores the same work weighs more.
- The near ones do not change: in `crowd_far` the hand of the near walker moves on 96 of 99 frames, the far ones on 25 and 23
  (`animation_scene::small_figures_pose_less_often`). `timing.offscreen` has skipped_avg and skipped_max.

## Memory of a big open map, step by step (20/12/2026)
Large open-world game scene (757 models of 308 files, 2,864 objects, 32 animated people), standalone player, release, high
quality, 1280x576, Mac M5 Max, every frame drawn. The number is the footprint (what macOS and the phone count) when it
stops changing. The small scene is a street with 84 objects. `scripts/queue.sh` gives 2 threads.

| Version | Small scene | Big open map |
|---|---|---|
| Before | 633 MB | 2,425 MB |
| Letters in small sheets, models that keep only what is read again, adapted animations, lists of free space | 601 MB | 2,184 MB |
| One Metal command buffer per frame, no second check of the draws | 527 MB | 2,087 MB |
| Images that no material uses leave the memory | 524 MB | 2,033 MB |
| Compressed textures (`forja textures`, and every build) | | 1,304 MB (1,360 on the day of the next rows) |
| Smaller vertices on the video card | 520 MB | 1,277 MB |
| The code of the shaders leaves when the scene is ready | 519 MB | 1,272 MB |
| Compact models, with lighter versions far away | 516 MB | 1,208 MB (1,256 for the row above on the same day) |
| Objects that point into the scene, Bevy's tables without spare rows, upload buffers used again | 508 MB | 1,146 MB |
| The points of the models stay packed in memory | **508 MB** | **1,142 MB** |

Who asked for the common memory of the big map (debug player, `malloc_history`):

| | Before | After |
|---|---|---|
| Models | 245.0 MB | 127.6 MB |
| Animations adapted to another skeleton | 101.7 MB | 6.1 MB |
| Letters | 58.9 MB | 13.5 MB |
| Lists of free mesh space | 40.8 MB | 0.1 MB |
| Everything | 1,237.8 MB | 863.8 MB |

- The same picture: 222 photos of the 111 test scenes are equal byte for byte before and after the command buffers. With
  compressed textures the photo of the big map changes 0.7 levels of 255 on average (45 dB).
- **Speed did not pay for it** (4 rounds in turns, 600 frames, no thread limit): the big map 14.5 -> 14.8 ms per frame, the
  slowest 5% 22.1 -> 20.9 ms, opening 1.06 -> 0.98 s; the small scene 4.27 -> 4.11 ms.
- **Smaller vertices** (`crates/forja_runtime/src/vertices.rs`): a point of a model takes 16 bytes on the video card instead
  of 32, 20 instead of 48 with a bump image and 36 instead of 72 with bones. 188 of the 222 photos are equal byte for byte;
  in the worst one, 20 of 518,400 pixels changed by more than 6 levels. The big map: 13.9 -> 12.9 ms per frame, the slowest
  5% 20.8 -> 18.4 ms. In a whole game with 769 models, 1,053 -> 547 MB of points.
- **The code of the shaders** (`shader_code` in `thrift.rs`): 60 MB of the big map in 133,000 small pieces, which nobody reads
  after the variants are ready. What the program has in use goes from 530 to 471 MB (`heap`), and the pages it wrote from 482
  to 440 (`vmmap`); in the small scene, 54 -> 49 MB. The total of the table hardly moves: the Mac counts as "reclaimable", and
  leaves out of it, 314 of the 560 MB where those pieces live, also while they are in use. So compare versions by what is in
  use too. Frame cost in turns: the big map 14.9 -> 14.4 ms (slowest 5% 23.3 -> 22.6), the small scene 4.04 -> 4.03 ms.
- **Lighter versions of the models** (`docs/BUILD_PIPELINE.md`, 17.3): the big map draws 2.47 -> 0.92 million
  triangles per frame, and the photo is the same (38.8 dB; two runs of the same version give 40.8). Frame cost in
  turns: 14.7 -> 14.2 ms (the slowest 5% 20.6 -> 20.4), where the frame waits for the processor that gives the card its
  orders; with the draws ordered by the processor (`FORJA_X_SEM_INDIRETO=1`) 8.3 -> 7.0 ms (11.2 -> 10.1). Opening:
  607 -> 614 ms.
- **Entities** (our copy of `bevy_ecs`): each component that an object gets moves it to another table, and the tables on the way
  stayed, with room for rows that they do not have. 178 -> 39 MB in the big map (debug player, `malloc_history`).
- **Objects point into the scene** (`crates/forja_runtime/src/def.rs`): the scene had one copy of the text of each object and the object
  another one: 17.7 -> 0.4 MB.
- **Upload buffers used again** (our copy of `wgpu-core`) **and few lamps on the processor** (`lamp_grid.rs`): they are about the cost
  of a frame, in the next table. With the two lines above, what the program has in use goes from 474 to 345 MB in the big map and
  from 48 to 33 MB in the street (`heap`).
- **Packed points** (`crates/forja_core/src/compact.rs`, used by `thrift.rs`): what the engine keeps of a model to read it again
  (colliders, decals, lightmaps) is packed like in the file, and opens only while somebody reads it. 92 -> 48 MB (debug player,
  `malloc_history`), and what the program has in use goes from 345 to 299 MB.
- The driver's blocks for the triangles of a frame change by some 40 MB from one day to the next with the same program: compare
  versions in turns, not with a number of another day.
- **What is left in the big map** is mostly the video card's: textures about 260 MB, meshes about 130 MB and the two
  points below.
- **280 MB are the Metal driver's on this Mac**, before the first object: blocks of 8 MB, 21 to draw and 14 more for the
  first compute pass. They do not depend on the scene. 24 command buffers in a frame cost 110 MB more.
- **The triangles of the heaviest pass cost memory too.** An Apple card keeps the whole list of a pass before it paints: 35
  bytes for each vertex drawn with 4 values between the shaders. 2 million triangles in one pass are about 200 MB, and the
  driver never gives them back. `ioreg -l -w0 -c IOAccelerator` shows it as `Allocated PB Size`. The way down is fewer
  triangles far away.

### The common memory, a second round (21/12/2026)
The same map, debug player with the profiler on, high quality, 1280x576, 20 s after it opens, 2 rounds in turns. "In use" is what the
program asked for and still holds (`heap`), "written" the part of it that the footprint counts.

| Version | In use | Pieces | Written | Total |
|---|---|---|---|---|
| Before | 296.5 MB | 1,129,000 | 165 MB | 1,226 MB |
| A file of `data/` is read one item at a time | 275.2 MB | 959,000 | 148 MB | 1,201 MB |
| The world of a model has only what its nodes use, and shorter lists of components | 254.8 MB | 846,000 | 134 MB | 1,186 MB |

The last row is from 3 rounds of its own, where the one before it took 272.9 MB, 964,000 pieces, 147 MB and 1,199 MB. The peak goes from
1,246 to 1,233 MB.

- **Files of `data/`** (`crates/forja_runtime/src/data.rs`): the map has 189, with 6.6 MB of text. A value of a script takes three to four
  times its text, and each file became values whole on the first question, with the text next to them: 38 MB. Scripts ask the big
  tables for one item by its id, so now only that item becomes a value. A file that is asked for whole becomes values as before,
  and its text leaves. The answers and the errors are the same.
- **The world of a model** (`World::compact` in `third_party/bevy_ecs`, called in `crates/forja_runtime/src/model_files.rs`): the nodes of
  a model are a small world, which stays in memory as long as the model. Each component that a node gets moves it to another kind
  of entity, with its own table, so a model with a few nodes had tens of them, and most had nothing inside. When the file finished
  loading, only the ones with nodes stay, without room to spare.
- **Lists of components** (`ImmutableSparseSet` in `third_party/bevy_ecs`): each table and each kind of entity finds a component by its
  number, in a list as long as the highest one, which is 1,800 in a game. A place had 4 bytes, up to 7 KB in each list, for some
  tens of components. Now it has 1.
- **The time of a frame is the same**: 4.30 ms before and after (median of 4 rounds of 900 frames in turns), with 11.2 and 11.1 ms of
  processor. The lists alone, in a world with 4,096 kinds of entity: a system that asks for one component takes 2.5 ns for each
  kind, and took 3.8. With four components it is 6.8 and 7.0 ns, and to get a component of one entity 2.2 both ways.

### The points of the models only in their files (22/12/2026)
The same map, high quality, 1280x576, 32 s after it opens, 3 rounds in turns with the same program (debug player, profiler on).

| Points and triangles of the models | In use | Total | Peak |
|---|---|---|---|
| Packed in memory all the time | 257.4 MB | 1,162 MB | 1,255 MB |
| Only in the file while nobody reads them | **229.5 MB** | **1,098 MB** | 1,159 MB |

The total moves by some 50 MB from one run to the next, so what to count on is the 28 MB in use.

- **What reads them:** colliders made out of a model, and marks on the ground (`thrift.rs`, `bring`). Five seconds after the last time, they
  leave the memory and only their place in the file stays (`Points` in `model_files.rs`). Before that, another thread reads them
  from the file and compares: when the file has something else, or cannot be read, they stay in memory.
- **To come back** a mesh takes 0.07 ms (median of the 736 of the map, 0.33 ms in the slowest 5%), about as long as it takes to
  open one that was in memory. All of them at once take 77 ms. In 40 s of the map nobody asked: its colliders were ready before.
- **The time of a frame does not change:** 6,000 frames as fast as they come, p50 5.43 ms with the points in the file and 5.39 ms
  with them in memory, processor 56.7 and 57.9 s in all (3 and 2 runs, the same program). The last 3 of the 8 runs are left out:
  other programs filled the Mac, and both ways took 8 to 11 ms.
- In the browser they stay in memory (its files come through the network), and in the editor they stay open, for the mouse. On
  Android a file inside the app is read whole, so there all the meshes of the model come back together. Not tried on a phone.

### The cost of a frame, before and after those four changes
Release, high quality, 1280x576, 900 frames, 4 rounds in turns (3 in the street), no thread limit. Median of a frame and the slowest
5%, in ms.

| Scene | Before | After |
|---|---|---|
| Big open map, the video card orders the draws | 14.6 / 21.1 | **11.7 / 17.1** |
| Big open map, the processor orders the draws | 6.8 / 10.0 | **6.3 / 9.3** |
| The same, with Bevy's boxes for the lamps (`FORJA_X_LAMP_GRID=card`) | | 6.5 / 9.4 |
| Street with 84 objects | 2.66 / 3.23 | **2.02 / 2.78** |

The picture is the same: 210 of the 232 photos of the 116 test scenes are equal byte for byte, and in the others (rooms with many lamps)
no pixel changes by more than 8 of 255.

## Opening a scene: shader variants (20/12/2026)
The same big open map and the same street, release, high quality, 1280x576, in turns. `forja run` waits for every shader
before the first frame; here Metal had them from the time before, so this is what the engine itself does each time that a
scene opens.

| Version | Small scene | Big open map |
|---|---|---|
| Before | 217 ms | 942 ms |
| Smaller vertices: each new kind of vertex is one more variant of some shaders | 218 ms | 1,162 ms |
| Each material once, and variants joined from ready parts | **135 ms** | **598 ms** |

The first row is from another run of the same day, where the second version took 213 and 1,124 ms.

- **A variant** is a shader with its options chosen: with bones or not, with a bump image, with shadows, for this kind of vertex.
  The big map asks for 198. Bevy puts each one together from 10 to 30 files, and its assembler (`wesl`) read, checked and renamed
  all of them again each time: 0.8 s of the opening. Our copy keeps each file as ready parts (`third_party/README.md`): the 170
  variants of the materials go from 1,115 to 68 ms, with the same text.
- **Each material was compiled twice**: the light of the sky reached the video card one frame after the camera, so the first frame
  compiled 22 variants without it, for nothing. The sky is now ready before the first camera.
- **A game that opens for the first time** still waits for the driver to compile each variant (4 to 5 s of one processor in the
  big map, on the Mac). After that the Mac and the iPhone keep them.
- **On Android** nobody kept them for Vulkan, so each opening was like the first. Now a file of the app does
  (`third_party/README.md`, wgpu-hal). 400 pipelines with Vulkan on the Mac (MoltenVK): 0.26 s with the file and 0.66 s
  without it, where Metal still keeps its own part; the very first time took 30 s. Not measured on a phone.

## Draws ordered by the processor (20/12/2026)
Bevy leaves the list of what to draw to the graphics card. For each different material, in the picture and again in each shadow,
the card runs small programs in every frame that write the list, and then one order draws the whole list. Metal (Mac and iPhone)
has no such order: the list goes one draw at a time, so the work of the card was left over. There the processor now orders the
draws itself (`crates/forja_runtime/src/draws.rs`).

Measured on an M5 Max, release, no window, 1080x2400 (a phone's screen), 3 to 8 interleaved rounds, the median of each. "Processor time" is
what a frame costs all the cores together. "Different materials" also counts an object with values of its own.

| Scene of `test_scenes` | p50, card | p50, processor | p95 | Processor time |
|---|---|---|---|---|
| `shader/own`, medium: 90 tufts in the wind, each with a value of its own | 13.72 ms | **4.08 ms** | 14.34 → 4.38 | 12.12 → 6.93 |
| `shader/moving`, medium: water and the same 90 tufts | 11.72 ms | **3.98 ms** | 12.54 → 4.41 | 10.77 → 6.86 |
| `light/street`, high: lamps with shadow | 4.91 ms | **3.33 ms** | 5.27 → 4.68 | 6.12 → 5.44 |
| `terrain/scatter`, medium: 4,000 plants | 5.19 ms | **4.44 ms** | 8.53 → 7.51 | 7.38 → 7.11 |
| `regions/city`, medium | 4.33 ms | 3.95 ms | 6.77 → 5.96 | 8.03 → 8.00 |
| `regions/city`, high | 4.30 ms | 4.61 ms | 6.98 → 7.15 | 8.16 → 8.12 |
| `vehicle/many`, medium | 3.90 ms | 3.53 ms | 5.95 → 5.32 | 6.99 → 6.82 |
| `animation/main`, medium | 4.09 ms | 3.69 ms | 6.31 → 5.68 | 7.03 → 7.03 |
| `light/port`, medium (the rounds of the two ways overlap) | 2.71 ms | 4.00 ms | 3.22 → 4.71 | 5.49 → 5.76 |

An open map with 2,865 objects (11,280 entities), on high at 1280x576, 900 frames, 3 rounds: p50 12.90 → **7.02 ms**, p95 20.10 → 9.98 ms,
load 596 → 578 ms.

**Where the processor loses:** thousands of different shapes with few materials, the best case of the card's way. Each row has that many
objects on the screen:

| Objects | p50 on medium, card → processor | p50 on high |
|---|---|---|
| 1,500 equal ones | 3.89 → 3.61 ms | 4.30 → 4.02 ms |
| 200 shapes | 3.66 → 3.22 ms | 4.11 → 3.98 ms |
| 600 shapes | 3.32 → 3.85 ms | 4.24 → 4.15 ms |
| 1,500 shapes | 4.08 → 4.19 ms | 4.44 → 4.57 ms |
| 4,000 shapes | 4.45 → 4.93 ms | 5.27 → 6.14 ms |

A game rarely has 4,000 different shapes on the screen at once, and it very often has dozens of materials: that is why the rule is the same
for every scene.

- **The picture is the same**, pixel by pixel, in the 9 test scenes compared (lamps and sun with shadow, terrain, copies, a city).
- **Equal objects with an image do not flicker any more.** On the card's way their order changed from one frame to the next, and
  with it some pixels on the edges of the triangles (scene `many_tex`: 720 to 1,766 of 921 thousand). Now it is 0.
- **`settings.occlusion`** (leaves out what is hidden behind something else) was made by the card, so a scene that asked for it kept the
  card's way. Now the processor does it too ("Objects hidden behind walls"), and the way no longer depends on the scene.
- **Vulkan** (Android, Windows, Linux) stays with the card: there one order really draws the whole list, and it was not measured.
  `FORJA_X_INDIRECT=1` (card) or `0` (processor) compares the two ways on any device. DirectX 12 already had only the processor's.
- **Draw calls** in the profiler now count each group of equal objects, as the limit of 150 for phones does. On the card's way a
  whole list counted as one, so the same scene shows a bigger number than before.

## Threads of the game (20/12/2026)
A frame is hundreds of small systems. Bevy gives them one thread for each core that is left (10 of the 18 of this Mac, 4 of 8), and
waking up one more thread for a system that takes a few millionths of a second costs more than its help. Now every Forja app (the
game, `forja run` and the editor) gives them **2 threads** (`thrift::threads`), besides the one of the game and the one that draws.

Measured while drawing at 1080 x 2400, 5 runs of 720 frames for each number (`FORJA_X_WORKERS`). The last number is the work of the
processor, all the threads together, for each frame. Milliseconds, with 10, 4 and 2 threads:

| Scene | Frame, p50 | Frame, p95 | Processor |
| --- | --- | --- | --- |
| `shader/main`, medium | 3.05, 2.77, **2.63** | 4.33, 4.16, **2.90** | 5.81, 4.56, **3.22** |
| `light/street`, medium | 4.65, 3.65, **3.26** | 4.96, 4.66, **4.35** | 6.59, 4.95, **3.56** |
| `regions/city`, high | 3.56, 2.90, **3.14** | 6.30, 4.47, **4.97** | 6.44, 4.69, **3.46** |
| `vehicle/many`, medium | 3.16, 3.09, **2.99** | 5.05, 4.93, **4.86** | 5.57, 4.33, **3.16** |
| `animation/main`, medium | 2.90, 3.11, **3.00** | 5.02, 4.97, **4.92** | 5.70, 4.23, **2.99** |
| `terrain/walk_large`, medium | 1.93, 1.81, **1.68** | 2.68, 2.53, **2.38** | 5.07, 4.06, **2.83** |
| `terrain/scatter`, medium | 2.17, 3.17, **3.00** | 3.08, 5.13, **4.48** | 5.50, 4.73, **3.48** |

`scatter` changes a lot from one run to the next with any number (p50 from 2.15 to 4.81 with 10 threads, from 1.89 to 4.02 with 2),
so its row says nothing about the frame, only about the processor. Without a picture (`forja bench`, 600 frames), where the work
of the game is all there is, with 10, 4 and 2 threads:

| Scene | Frame, p50 | Processor, whole run |
| --- | --- | --- |
| 1,500 objects, 600 bodies, 300 scripts | 1.21, 1.03, **0.93** ms | 1.46, 1.12, **0.93** s |
| 20,000 objects, 600 bodies, 300 scripts | 1.34, 1.29, **1.13** ms | 1.65, 1.54, **1.30** s |
| 1,500 objects, 5,000 bodies, 10 scripts | 1.51, 1.40, **1.25** ms | 2.20, 1.89, **1.57** s |

Memory is the same (`light/street` 523 MB, `regions/city` 665 MB). Opening a scene takes almost the same with 10 and with 2 (120
textures 219 and 216 ms, `light/street` 117 and 115 ms, `regions/city` 122 and 129 ms, the same city in regions 118 and 124 ms), and
spends less of the processor (1.04 and 0.84 s, 0.66 and 0.44 s, 0.48 and 0.40 s). Walking through the regions for 10 s, 32 of them
come in: frame p50 2.45 and 2.42 ms, slowest one 5.0 and 5.4 ms, processor 2.30 and 1.79 s.

- **Loading still uses every core.** The smaller versions of the textures were made by those same threads: with only 2 of them, 120
  textures would take 84 ms instead of 30. Now `mips.rs` starts its own threads while images arrive, one for each 512 x 512 pixels
  of work up to the number of cores, they end there, and it stays at 30 ms. The models do the same, one for each 10,000 vertices
  (`vertices.rs`).
- The threads that read files and prepare shaders are others. They stay as Bevy splits them and only work while something loads.
- A phone with 6 cores already got 2 from Bevy. What changes is a phone with 8 (4 before) and every computer. Not measured on a
  phone, and the window of the editor was not measured either: its Play runs the same systems.
- `FORJA_X_WORKERS=n` changes the number, only to measure. `FORJA_THREADS=n` still limits everything together (`scripts/queue.sh`).

**The systems of the game run in order, in the thread of the game** (`thrift::in_order`). Even with 2 threads, most systems are
smaller than the time that it takes to hand one over and hear back. Measured in the same way (runs of 480 frames), 2 threads and
then in order, in milliseconds:

| Scene | Frame, p50 | Frame, p95 | Processor |
| --- | --- | --- | --- |
| `shader/main`, medium | 2.61, **2.43** | 2.82, **2.74** | 3.15, **2.54** |
| `light/street`, medium | 3.75, **3.76** | 4.44, **4.16** | 3.69, **3.00** |
| `regions/city`, high | 3.11, **3.45** | 4.69, **3.78** | 3.48, **2.75** |
| `vehicle/many`, medium | 3.10, **3.08** | 5.04, **3.73** | 3.61, **3.01** |
| `animation/main`, medium | 3.09, **2.95** | 5.01, **3.27** | 3.19, **2.65** |
| `terrain/walk_large`, medium | 3.45, **3.34** | 5.70, **3.60** | 3.42, **2.87** |
| `terrain/scatter`, medium | 3.99, **4.01** | 4.53, **4.42** | 3.46, **2.87** |

Without a picture, where there is the most to gain from a second thread, and it still loses:

| Scene | Frame, p50 | Processor, whole run |
| --- | --- | --- |
| 1,500 objects, 600 bodies, 300 scripts | 1.08, **0.54** ms | 1.04, **0.53** s |
| 20,000 objects, 600 bodies, 300 scripts | 1.15, **0.75** ms | 1.29, **0.90** s |
| 1,500 objects, 5,000 bodies, 10 scripts | 1.19, **0.79** ms | 1.55, **1.13** s |
| 20,000 objects, 3,000 bodies, 2,000 scripts | 3.06, **2.68** ms | 2.90, **2.48** s |

- Two systems that nobody put in an order could run in a different one on each device. Now it is always the same.
- The 2 threads stay for what is big and cuts its own list (physics, visibility) and for the long systems of the drawing (below).
- `FORJA_X_PARALLEL=1` goes back to several threads, only to measure.

**The systems that draw stay in one thread too, and only the long ones leave it** (`SharingExecutor`, `third_party/README.md`,
"bevy_ecs"). Drawing a frame is about 300 systems in five groups. Bevy makes a task of each one and hands it to another thread,
even when it takes 2 millionths of a second. Now the thread that draws runs them one after the other. A system that takes more
than 50 millionths goes to another thread, and only when there is something else to do meanwhile. What has to come first still
comes first.

Measured as in a window, where the processor prepares the next frame while the card draws this one (release, high quality,
1280x576, 600 frames, 7 rounds in turns). The last number is the work of all the threads together for each frame. Milliseconds
with the one of Bevy, with everything in one thread, and now:

| Scene | Frame, p50 | Frame, p95 | Processor |
| --- | --- | --- | --- |
| a street with 84 objects | 0.91, 0.63, **0.49** | 1.04, 0.71, **0.56** | 2.55, 1.92, **1.51** |
| a big open map | 3.43, 3.40, **3.39** | 5.02, 4.92, **4.88** | 12.37, 11.87, **11.55** |

- The frame of the big map waits for the thread of the game (96% busy, more than a third of it scripts), not for the one that
  draws (46%). There only the work of the processor goes down.
- `forja run` waits for the card at the end of each frame, so its own numbers are higher: 0.98 and 5.33 ms for the same two scenes.

## 3D models made from text: panel, mouse and the change on the screen (20/12/2026)
Editor self-test, suite `sculpt` (`test_scenes/sculpt`: a stand of 2 pieces and 60 triangles, with a ball on it), debug
build, Mac M5 Max, window of 1440 x 900 points.

| What | Measured |
|---|---|
| AI tool answered -> new model on the screen, game stopped | 7.6 / 7.2 ms |
| The same with the game running (model, collision and the ball that stands on it) | 8.1 ms |
| The same after the game stops | 6.6 ms |
| Open panel, per frame | 34 us (worst 43 us) |
| Pulling a face: find, build the model, save the `.glb` and draw the panel, per frame | 561 us (worst 939 us) |
| CPU of the idle editor: nothing selected / panel open | 0.3% / 0.3% |

What it costs to who does not use it, before (main, 1703bb5) and after, debug, 2 rounds one after the other:

| | Before | After |
|---|---|---|
| Idle editor on `test_scenes/basic`: CPU | 0.1% / 0.1% | 0.1% / 0.1% |
| Idle editor: footprint / RSS | 176 / 177 MB, RSS 314 / 313 MB | 179 / 178 MB, RSS 315 / 313 MB |
| Game without a window, `basic`, 600 frames: peak footprint of `forja_player` | 29.3 / 29.6 MB | 29.4 / 29.3 MB |
| The same with 1 thread, median of 6 rounds: instructions, peak footprint | 4.56 G, 28.6 MB | 4.55 G, 28.8 MB |
| Game without a window, `materials`, 600 frames: peak footprint | 29.3 / 29.5 MB | 29.3 / 29.6 MB |
| The same with 1 thread, median of 6 rounds: instructions, peak footprint | 3.87 G, 28.6 MB | 3.86 G, 28.6 MB |
| Size of the programs: `forja_player` (goes into games) | 245.3 MB | 245.3 MB |
| `forja_editor` and `forja` (tools) | 280.2 MB and 44.3 MB | 284.4 MB and 48.2 MB |

- Before this, with the game stopped, a `.glb` that changed on disk stayed old on the screen: Bevy only reads again a file
  that somebody holds, and the stopped scene holds only the model's scene. `reload.rs` holds the file while it is read.
- Changes in a row (one per frame while the mouse pulls) could leave the last one out. `reload.rs` keeps one load per
  model at a time, the newest content goes next, and a change that Bevy may have skipped is told once more.
- The game gets only the `.glb`: no package of the modeling engine goes into it (`cargo tree -p forja_player`).
- The box of the selected object has the size of its model (`viewport.rs`). Before, every 3D model had the same 0.8 m cube.

## Scripts: the same programs in a third of the time (20/12/2026)
Our copy of the script language (Rhai, `third_party/README.md`) against its release 1.27. The programs are the kind that a game
writes; both versions print, return and leave in `this` the same things. Release, M5 Max, one core, middle of 9 interleaved rounds,
in millionths of a second for each `on_update`:

| Program | Release 1.27 | Ours |
|---|---|---|
| A car with vectors as lists: add, subtract, measure, for 4 wheels | 28.1 | **16.0** |
| A pool of objects in `this`, each one read, moved and drawn | 551.9 | **132.4** |
| 12 objects taken out of a list, changed and put back | 43.4 | **18.2** |
| Tables in constants, and in another file | 51.6 | **29.9** |
| 20 questions to the engine (`position`) | 21.5 | **15.1** |
| 60 sums and comparisons, with calls | 27.0 | **18.4** |
| Texts put together | 5.4 | **4.7** |
| All of them | 728.9 | **234.7** |

A real game: the open map of before, with 54 script files and 9,951 lines, on high at 1280x576, every frame drawn:

| | Before | After |
|---|---|---|
| Scripts in each frame, middle of 4 interleaved rounds | 3.17 ms | **1.79 ms** |
| The heaviest file | 0.53 ms | **0.27 ms** |
| The whole game without drawing: a frame, middle of 7 rounds | 3.79 ms | **2.35 ms** |
| The same, the slowest 5% | 6.58 ms | **3.43 ms** |
| Common memory in use | 299.0 MB in 1,086,753 blocks | 298.4 MB in 1,071,987 blocks |

- **Why it was slow:** every time that a script read `this.pool` or a list in a constant, the language copied it, with everything
  inside. `this.pool[i].speed` copied the whole pool to read one number, and the size limits walked through all of `this` after
  each change. Now a list is copied only when somebody changes it while somebody else still has it.
- **Nothing to change in a script.** The habit of taking a list out of `this` to make it faster (`let pool = this.pool`) does not
  help any more, and does not hurt.
- **The same answers:** `cargo test -p forja_runtime --test all script_rules` runs 58 programs with the answers that the release
  gives. 400,000 programs made at random were compared too: the 185 thousand that the release runs to the end gave the same
  4 million lines, with the errors and the place of each one. One thing that was an error works now: changing a copy of a
  constant that was put in a list.
- **What is drawn takes the same time** on that map: there the drawing decides how long a frame takes, and the game waits for it.
  The time that is left over is work that the processor does not do any more.
- **One mistake of the release is gone:** `const A = #{x: 1}; A.x = 2;` closed the game. Now it is an error of the script.

**Long texts.** The release counts the letters of a text from its start to find any place in it. A script that keeps a table in a
text and reads it piece by piece walked through all of it for each piece, and made a list of its letters. Now it jumps to the
place in blocks of 32 letters and copies only the piece. Same map, the first 150 frames, 3 interleaved rounds:

| | Before | After |
|---|---|---|
| 200 pieces of a text with 12,000 letters | 1,050 µs | **96 µs** |
| A script that reads such a table, in the 6 frames when it does | 37 ms | **3.8 ms** |
| Frames of more than 20 ms | 6 | **0** |
| The slowest frame | 45.8 ms | **17.5 ms** |

**In steps, not in a tree.** The release reads a script as a tree: for `a.x + b * 2` each part is a call of some functions, each name
is looked for again, and each value is copied on the way. Now a function that is called for the second time, or that has a loop,
becomes a short list of steps, where each variable has a numbered place (`third_party/rhai/src/machine/`). One step does what is
common (a sum of two numbers, `this.pool[i].speed`) and everything else goes through the same functions as before. The same
programs, the three versions in turns, middle of 9 rounds, in millionths of a second for each `on_update`:

| Program | Release 1.27 | The changes above | In steps |
|---|---|---|---|
| A car with vectors as lists | 27.2 | 15.2 | **3.9** |
| A pool of objects in `this` | 534.0 | 127.7 | **37.7** |
| 12 objects taken out of a list, changed and put back | 42.5 | 17.2 | **9.9** |
| Tables in constants, and in another file | 49.5 | 28.2 | **11.6** |
| 20 questions to the engine | 20.5 | 14.5 | **5.1** |
| 60 sums and comparisons, with calls | 26.8 | 18.1 | **5.3** |
| Texts put together | 5.2 | 4.6 | **2.7** |
| 200 pieces of a long text, as numbers | 934.4 | 86.9 | **55.7** |
| All of them | 1,640.1 | 312.4 | **131.9** |

The same real game and map, in the same build, with the steps and without them. Measured as in a window, where the processor
prepares the next frame while the card draws this one (high, 1280x576, 600 frames, 5 rounds in turns):

| | In the tree | In steps |
|---|---|---|
| Scripts in each frame | 1.40 ms | **0.87 ms** |
| The heaviest file | 0.24 ms | **0.11 ms** |
| Frame, p50 | 3.36 ms | **2.83 ms** |
| Frame, p95 | 4.75 ms | **4.15 ms** |
| Processor for each frame, all the threads together | 11.51 ms | **10.94 ms** |
| Common memory in use | 293.7 MB | 297.8 MB |

- **The same answers again:** more than 500,000 programs made at random, some of them of several files that import each other, ran in
  both forms: what they print, give back and leave in `this` is the same, with the words and the place of each error. The test
  `the_short_form_answers_like_the_tree` keeps comparing the two.
- **What it costs:** a function takes about 3 KB when it ran, and 6 millionths of a second to become steps. Of the 2,223 functions of
  that game, 12 stay in the tree: they make a function without a name that uses a variable from outside it.
- A street with 84 objects and few scripts takes the same time (p50 0.50 and 0.49 ms).

**The top of a file stays.** What is outside the functions of a script, the `import` and the `const` lines, ran again before each
call of one of its functions. Now it runs once, and stays until a script changes. A list or a map in a constant is given out as it
was the first time, whatever a function does with its own copy. A file that does something else up there (a call, a `let`) goes on
as before. The same game and map, 5 rounds in turns:

| | Before | The top stays |
|---|---|---|
| Scripts in each frame | 0.88 ms | **0.82 ms** |
| Frame, p50 | 2.81 ms | **2.77 ms** |
| Frame, p95 | 4.24 ms | **4.15 ms** |
| Processor for each frame, all the threads together | 10.95 ms | **10.87 ms** |

48,000 programs made at random, half of them of several files, gave the same answers, errors and number of operations in both forms.

**Long lists and whole tables (22/12).** A script could hold a list of 10,000 items at most, with everything inside it, and 65,536
letters in all its texts. A table of a large game has 274,000 items, so `data("map")` was an error. Now the most is 1,000,000 items,
1,000,000 fields of maps and 4,000,000 letters. The list keeps its count while items come and go, so making one is faster too.
Release, best of 6 rounds in turns:

| | Before | After |
|---|---|---|
| `push` 9,000 numbers | 38.4 ms | **0.41 ms** |
| `+=` 9,000 numbers | 38.1 ms | **0.25 ms** |
| `pop` 9,000 numbers | 38.1 ms | **0.67 ms** |
| `push` 3,000 lists of 2 | 8.6 ms | **0.24 ms** |
| A queue of 100 (`push` and `shift`), 9,000 times | 2.54 ms | **0.88 ms** |
| 3 items out of a list of 9,000 (`extract`), 900 times | 7.7 ms | **0.13 ms** |
| 9,000 calls of a function of the engine, of the script | 0.363, 0.211 ms | 0.358, 0.204 ms |
| 9,000 numbers written in a list of `this` | 0.290 ms | 0.292 ms |
| Read 5,000 rows of a table with 255,000 items | error | **0.2 ms** |
| Join two lists of 10,614 and 11,036 items | error | **0.12 ms** |
| `push` 100,000 numbers | error | **6 to 7 ms** |

- **A loop without an end still stops:** going through a long list counts as steps, 1 for each 32 items, and so does each call of a
  function by `map`, `filter`, `find` or `sort`. 34 such loops, on lists of 900,000 items, stop in 1.2 s at most.
- **The error says what to do:** "a list is too long (the most is 1,000,000 items, with the ones of the lists inside it). Check the
  loop that adds to it, or split it". Before: "Size of array/BLOB too big".

**An object is read when a script asks for it.** Before each step the engine copied the place, the turn, the size, the speed and a few
more things of every object that had moved, for scripts that look at some of them. Now a script gets an object from the game when it
asks for it, once in each step. While the scripts of a step run nothing in the game moves, so they see the same as before. Who asks
about all of them (`nearby`) brings up to date only the places of the ones that moved since the last time. The same game and map, 5
rounds in turns, both without the cut of what is hidden behind walls:

| | Before | Only what is asked for |
|---|---|---|
| Scripts in each frame | 0.83 ms | **0.65 ms** |
| Frame, p50 | 2.62 ms | **2.51 ms** |
| Frame, p95 | 4.05 ms | **3.96 ms** |
| Processor for each frame, all the threads together | 10.89 ms | **10.68 ms** |

The photos of the 120 test scenes are the same, and the test `nearby_follows_everything_that_moves` compares the two ways of asking
with objects that fall, change parent, come and go.

**A shader value set every frame copies nothing (20/12).** `set_shader_param` copied all the parameters of the object and the
header of its shader file at each call, to change one value. Now it reads the header where it is and writes the value in place.
And the engine looked at every object of the scene in every frame to find the buttons, joysticks and tilts (2,866 objects in the
open map); now it keeps the list and makes it again only when an object changes, comes or goes. The same game and map, 2,400
frames, 2 rounds in turns:

| | Before | After |
|---|---|---|
| Scripts in each frame | 0.76 ms | **0.70 ms** |
| The rest of the game's work (`other` in the profiler) | 0.20 ms | **0.17 ms** |
| Frame, average | 3.28 ms | **3.24 ms** |
| Frame, p50 | 3.19 ms | 3.20 ms |

In a sample of the game's thread (frames 600 to 2,400), the step that carries out what the scripts asked went from 3.2% to 0.8%
of the thread, and reading the controls from 0.94% to 0.05%. Tests: `wgsl::tests::equal_objects_share_the_material` (the value
the object already has writes nothing, another one goes only to that object) and `input::tests::gamepad_drives_joystick_and_buttons`.

## Objects hidden behind walls (20/12/2026)
In a city the camera has hundreds of objects in front of it, and most of them are behind a building. In 160 places of an open map there
were 416 objects in view, and 302 of them were completely hidden, on average. All of them were drawn. What Bevy has for this runs on
the graphics card, needs the depth of the last frame, works on few cards and cost more than it gave, so it was off.

Now the processor leaves them out before the card hears of them (`crates/forja_runtime/src/hidden.rs`), on every quality and with any
card, phones and the browser too. On every frame it draws the walls that cover most of the screen in a small picture that has only
depths (37 thousand points, up to 2,048 triangles, the biggest ones of each model), and asks it for the box of each object in view.

The game only asks: the walls and the boxes of each camera go in a question, a thread of the pool draws the small picture and
answers, and the thread that draws the frame takes what is hidden out of the list of the camera before it prepares anything. The
game never waits for the answer.

The open map of before, release, M5 Max, high, 1280x576, 600 frames, middle of 5 interleaved rounds, with the processor waiting
for the card at each frame (as `forja run` does) and with it a frame ahead (as a game in a window does):

| | Without | With |
|---|---|---|
| Objects that the camera draws in a place of the city, mean of the frames | 627 | **390** (237 left out) |
| The same along a drive | 458 | **270** |
| A place of the city: a frame, p50 / p95, waiting for the card | 3.60 / 5.67 ms | **3.53 / 5.62 ms** |
| The same, a frame ahead | 2.40 / 3.97 ms | **2.37** / 3.99 ms |
| A drive along the streets, waiting for the card | 3.36 / 5.61 ms | **3.29 / 5.55 ms** |
| The same, a frame ahead | 2.30 / 4.10 ms | **2.24 / 4.06 ms** |
| Opening the scene | 525 ms | 524 ms |

Where nothing hides anything it sleeps and costs nothing: a street with 84 objects takes 0.50 ms without it and 0.51 with it
(a frame ahead).

The first numbers here (a place of the city 6.10 -> 5.85 ms, a drive 5.13 -> 4.98, the work of the card 1.64 -> 1.55 ms per
frame, of that the points of the main picture 0.49 -> 0.38) were measured with the cut on the game's thread, waiting for the
card at each frame. With the processor a frame ahead, that cut cost more than it saved, 2.62 -> 2.77 ms: the game waited for
the answer at the end of each frame. Since the evening of 20/12 it runs as above; it leaves out the same objects, and of the
240 photos of the test scenes 234 are equal byte by byte (the other 6, moving physics and the first frames of TAA, differ as two
equal runs do; since 21/12 the ones of TAA are the same in every run: `docs/EFFECTS.md`, "Smoothing over time").

- **Nothing to prepare and nothing to mark.** The walls of a model come with it, and the ones of that whole map take 0.7 MB and 10 ms
  when it opens. An object leaves after 4 frames behind something, and comes back in the same frame in which it can show.
- **It never leaves out what shows:** the 160 places were compared with a big picture of all the triangles of the map. It hid 224 of
  the 302 and none by mistake. The box is asked with a margin, 1% nearer, and the small picture moves a little from frame to frame,
  so that a thin gap between two walls counts as a gap.
- **What hides** is what is solid: no holes, nothing see-through, nothing with bones or moved by a shader, no object that is mixing with
  another version of itself. The relief (`terrain`) does not hide yet.
- **The shadows and the game do not change.** What is hidden goes on casting its shadow, and it goes on being "in view" for
  animations and scripts.
- **Photos:** the 116 test scenes give the same 232 photos with it and without it, byte by byte, also the six where it leaves
  something out: the city of `test_scenes/regions` goes from 1,258 objects drawn to 65. In 40 places of the open map, three times each
  way, never more than 100 of the 414,720 points changed, by a little, where two surfaces touch, and nothing was missing. The rest of
  what differs there also differs between two equal runs: people and cars that move.
- **To turn it off:** `"occlusion": false` in the settings of the scene. `FORJA_X_HIDDEN=0` does the same for a measurement, and the report
  of `forja run` has how many objects were left out (`timing.drawn.hidden`).

## Open screens that do not change (20/12/2026)
In every frame Bevy UI went through every item of every open screen: its size and place, who is in front of whom, and which one is under
the pointer. The open map of before has 977 items in 61 separate panels, and almost all of them stand still.

Now sizes and places are worked out only in a frame where something that tells them changed, and the order too
(`crates/forja_runtime/src/still.rs`). The search for the item under the pointer runs only when an item asks for its answer: the touches
of the engine have a way of their own. In 600 frames of that map something changed size in 277, and the order changed in 4. Release,
M5 Max, high, 1280x576, 600 frames, 5 rounds in turns, both without the cut of what is hidden behind walls:

| | Before | Now |
|---|---|---|
| Frame, p50 | 2.51 ms | **2.41 ms** |
| Frame, p95 | 3.96 ms | 3.97 ms |
| Processor for each frame, all the threads together | 10.68 ms | **10.61 ms** |

- A frame in which a screen changes does the same work as before: the slowest frames stay as they were.
- Tests: `screens_at_rest_are_the_same_screens` makes 1,000 changes at random (sizes, texts, parents, order, items that come and go) in two
  games, one with this and one without, and every item has the same place, size and order in both. `a_screen_at_rest_does_not_run`
  counts the frames that did the work. The photos of the 120 test scenes are the same.

## Mesh bind groups made again only when they change (21/12/2026)
Our copy of `bevy_pbr` (`third_party/README.md`). Bevy made all the mesh bind groups again in every frame, for each phase
(the picture, the shadows, the depth), and let go of the old ones. They change only when a buffer, a mesh slab or a lightmap
that goes into them changes. The buffers of the objects, of the bones and of the blend shapes swap in every frame, so each
phase keeps the set of the frame before and uses it again when it matches. A buffer that grows is a new buffer, so its sets
are made again.

The open map of the memory section (2,864 objects, 32 animated people), release, high, 1280x576, 2,400 frames, 3 rounds in
turns. The middle round of each:

| | Before | After |
|---|---|---|
| Processor for each frame, all the threads together | 6.64 ms | **6.52 ms** |
| Drawing (`drawing` in the profiler) | 1.48 ms | **1.45 ms** |
| Frame, p50 | 3.19 ms | **3.17 ms** |
| Frame, p95 | 4.02 ms | **3.99 ms** |

- In a sample of all the threads (frames 600 to 2,400), `prepare_mesh_bind_groups` went from 3.23% of the samples to 0.14%.
- In its first round the new build had some slow frames (average 3.75 ms, p50 3.23 ms) that its other two rounds did not have.
- The picture is the same: the 258 photos of the 129 test scenes are equal byte for byte (the scene that shows today's date
  taken again on the same day).
- Test: `animation_scene::a_pose_changed_every_frame_is_drawn_in_its_own_frame`. Two figures change their pose, a face its
  blend shape and a box its place in every frame, and each photo is equal to the one of a run that holds that pose. A copy
  whose key leaves out the buffers fails it.
- Phones without the card's preprocessing (`draws.rs`: older Adreno and Mali drivers, OpenGL) keep one set for all the phases
  and use it again the same way. Not measured on a phone.

## The warm-up waits for the shaders still being made (21/12/2026)
`compiling.rs`. Bevy makes the version of a shader that a kind of object needs (a pipeline) the first time a camera draws
one. On phones, Windows and Linux it makes it in the background, and the object is not drawn until it is ready, so a scene
started after its 5 frames of warm-up with its objects still appearing one by one, the game already playing. Now the warm-up
goes on until no version has been in the making for 3 frames (4 seconds at most), with the game's time stopped as before,
and there a black cover hides the screen meanwhile. The cover's own version is made when the game opens, before any scene's.
A version whose shader can't load fails at once each time Bevy tries it, so it never holds the start.

On the Mac and on the web Bevy makes the versions inside the frame, and so it does everywhere when the game asks for it
(`forja run` and the tests): there the warm-up keeps its 6 frames and has no cover (`compiling::WarmCover` turns it on). The
open map of the memory section, release, high, 1280x576, 2,400 frames drawn, 12 runs (3 times 2 rounds in turns, the third
time in the other order). The median of the runs without a stall of the machine:

| | Before | After |
|---|---|---|
| Warm-up frames on the Mac | 6 | 6 |
| Load, until the game starts | 559 ms | 552 ms |
| Frame, average | 3.29 ms | 3.29 ms |
| Frame, p50 | 3.23 ms | 3.23 ms |
| Frame, p95 | 4.11 ms | 4.13 ms |

- 4 of the 12 runs had one frame of about 320 ms (3 of the new build, 1 of the old one). It came from the machine: in the
  other order it went to the old build. They are left out of the medians.
- While the game plays nothing more is done: the extract reads one resource and goes on. The versions are counted only
  during a warm-up.
- A first try covered the screen on the Mac too. There the load took about 40 ms more (571 → 609 ms and 525 → 569 ms), to
  make the cover's own version, which that map does not use otherwise. The Mac gains nothing from the cover, so it has none.
- What the game's scripts turn on after the start is not in the warm-up: on that map the people, the cars and the pieces
  that show by distance still make 25 versions in the 3rd frame of the game (about 77 ms on the Mac), before and after.
- Photos: 249 of the 258 photos of the 129 test scenes are equal byte for byte. In 7 of the other 9, some people in the back
  of a group hold another step of their animation: resources are entities in Bevy 0.20, so the new ones give the objects
  made after them other numbers, and `offscreen.rs` spreads the updates of people out of view by that number. The people in
  front are the same. In the last 2 (a yard with baked light) about 10 pixels on the edges of spheres change, by at most 12
  of 255.
- Tests: `scene_switch::a_scene_opens_covered_until_it_starts` (with the cover turned on: each warm-up covered with the time
  stopped, the cover never in a frame of the game, 6 frames each, at the first scene and after a switch) and the unit tests
  in `compiling.rs` (it waits for the versions in the making and 3 frames after them, ends at the longest wait, has no cover
  in the editor, waits without the cover).
- Not measured on a phone: on the Mac Bevy always makes the versions inside the frame, so the wait itself never happens here.

## The launch screen stays until the scene starts (24/12/2026)
`opening.rs`. The cover above is black, and so is the screen while the files of a scene come. In a game with `splash` both now
show its color and logo. A big game, Android emulator 2400x1080, the time with a black screen, from the tap
on the icon to the first screen of the game:

| | Without `splash` | `splash`, 0.2.7 | `splash`, 0.2.8 |
|---|---|---|---|
| First opening, card drawn by the processor (SwiftShader) | about 5.5 s | about 5.6 s | 0.8 s |
| Second opening, the same | about 5.6 s | about 4 s | under 2 s (one photo) |

- One photo a second, except the 0.8 s, from a recording of the screen. It is the change from the phone's picture to the first
  one drawn by the game.
- With the Mac's card, the first time in the biggest scene showed the logo for more than 10 s, all of it black before.
- While the game plays nothing is done: the step takes the resource, sees that nothing is on the screen and goes on.
- SwiftShader itself fell (inside `libvk_swiftshader`) in a 3D scene of that game, so only the opening was measured on it. Not
  tried on a phone.

## The smooth edges stay inside the video card (21/12/2026)
`one_pass.rs`. With MSAA each pixel has 4 colors and 4 depths until the end of the picture. Bevy draws the solid objects and the
see-through ones in two passes, and what is between them waits in memory: 118 MB of colors at 2560x1440. Now both are one pass. On the
Mac and the iPhone the 4 colors never leave the small memory inside the card, and where no other pass uses the depth (medium and low,
without fog and blurs) it does not leave it either.

Memory of the same big open map as in the memory section, with the same programs in turns (`FORJA_X_ONE_PASS=0` draws in two passes),
20 s after it opens, 2 rounds. This map asks for MSAA on every quality. The street of `test_scenes/light` uses what each quality
brings: FXAA on medium, nothing on low.

| Scene | Quality | Screen | Two passes | One pass |
|---|---|---|---|---|
| Big open map | high | 1280x576 | 1,181 MB | **1,139 MB** |
| | high | 2560x1440 | 1,424 MB | **1,243 MB** |
| | medium | 1280x576 | 1,179 MB | **1,133 MB** |
| | medium | 2560x1440 | 1,401 MB | **1,225 MB** |
| Street | medium | 2560x1440 | 520 MB | **505 MB** |
| | low | 2560x1440 | 472 MB | **457 MB** |

At 1280x576 the street takes 2.5 MB less. In the map the difference is bigger than the 4 colors: the driver also keeps less memory of its
own for each picture, and we did not look further into it.

Time of a frame of the map on high, median of the rounds in turns:

| Screen | | Two passes | One pass |
|---|---|---|---|
| 1280x576 (900 frames, 4 rounds) | p50 | 4.29 ms | **4.11 ms** |
| | p95 | 5.94 ms | **5.76 ms** |
| | processor, all the threads | 11.09 ms | **10.90 ms** |
| 2560x1440 (1,500 frames, 8 rounds) | p50 | 4.45 ms | **4.24 ms** |
| | p95 | 5.46 ms | **5.24 ms** |
| | processor, all the threads | 9.38 ms | **9.29 ms** |

- **The picture is the same:** the 260 photos of the 130 test scenes are equal byte for byte on high, and the 260 on medium too.
- **Too many triangles:** the memory inside the card also holds the triangles of the pass. A model of 200,000 triangles seen 300 times
  at 2560x1440 fits. Seen 600 times it does not: Metal refuses the pass, and from the next frames on the 4 colors use common
  memory (`third_party/README.md`, wgpu-hal, change 4). There it happened in the warm-up, so 10 photos in the first 14 frames, with
  the camera walking, are equal to the ones of two passes. Without that change every photo is black. In a game that gets to that
  point while it plays, a few frames come out black, once.
- **Not done:** the depth in the card also on high, without the pass that draws it before the colors. In a small program that draws the
  same passes it saves 85 MB more with half a million triangles at 2560x1440. But with 2 million at 1280x576 the card takes almost twice
  the time (1.8 → 3.2 ms, and 1.9 → 3.8 ms when half of them have holes).
- Tests: `one_pass::one_pass_draws_the_same_picture_as_two` (10 choices of quality, smoothing, fog, blur and size: not one pixel changes),
  `one_pass::whoever_reads_the_picture_in_the_middle_gets_two_passes` and the unit test of `one_pass.rs`.
- Not measured on a phone.

## The phone services weigh nothing in the engine (22/12/2026)
Ads, purchases, sign-in and Firebase are in the phone apps of the games that ask for them. This is what the engine itself pays for that.
Before = 0.2.3, after = 0.2.5, both in **release**, in turns, on the same Mac:

| | Before | After |
|---|---|---|
| `test_scenes/basic`, `forja run`, 600 frames, 6 rounds: "maximum resident set size" | 81.2 MB | **77.1 MB** |
| the same: "peak memory footprint" | 22.9 MB | **21.6 MB** |
| the same: processor (user + system) | 0.13 + 0.02 s | 0.12 + 0.02 s |
| A game with a whole city, 730 frames, 1600x900, medium, 4 rounds: frame, median of 4 places | 4.91 ms | **4.87 ms** |
| the same: "maximum resident set size" | 1,016 MB | **1,004 MB** |
| the same: processor, all the threads | 9.1 s | 9.0 s |

- **It is a draw:** the difference between two rounds of the same engine is bigger than the one between the two engines.
- **The first run of a new engine doesn't count:** it took 7.3 ms a frame against 4.8 ms, because the Mac still prepares the shaders of a
  program that it never ran. From the second run on they are equal. Measure a new engine once and throw that round away.
- What the libraries of each service cost in the size of the app is in `MOBILE_SERVICES.md`.
- Not measured on a phone.

## Many objects on most Android phones (27/12/2026)
Bevy does not trust the drivers of most Android phones (Adreno up to 730, Mali with a driver older than 48) with the small programs
that prepare the objects on the card. There the processor does it. It read every visible object again in every frame, and wrote the
place and the material of each one again for the picture and for each shadow. Now it does that once, when something in the object
changes (`third_party/README.md`, bevy_pbr, change 2).

Release on this Mac with `"card": "old_phone"`, 1080x2400, medium, every frame drawn (`"profile": true`), 200 frames, before and after
in turns, median of 5 rounds. The two scenes with many objects were made for this: boxes, spheres and cylinders of 40 colors under a sun.

| Scene | | Before | After |
|---|---|---|---|
| 3,000 objects (1,680 in view) | prepare the draws, p95 | 0.41 ms | **0.30 ms** |
| | processor, all the threads, per frame | 4.35 ms | **4.10 ms** |
| | frame, p50 | 3.17 ms | 3.22 ms (the same) |
| 8,000 objects (4,500 in view) | prepare the draws, p95 | 1.16 ms | **0.60 ms** |
| | processor, all the threads, per frame | 8.20 ms | **7.80 ms** |
| | frame, p50 | 7.52 ms | **7.18 ms** |
| Big open map (18,000 objects, 330 in view) | prepare the draws, p95 | 0.61 ms | **0.50 ms** |
| | processor, all the threads, per frame | 24.75 ms | 24.75 ms (the same) |
| | frame, p50 | 6.24 ms | 6.22 ms (the same) |

- **Without `"profile": true` or a photo in each frame, `forja run` hardly draws**: the times are then of the rules of the game only.
- **The pictures are the same byte for byte:** the 131 scenes on medium and 66 of them on high, 2 pictures each. `animation/main` is the only
  one that changes, and it also does from one run to the next of the same program.
- **Compare two programs only if they were compiled with the same command.** `-p forja_player` alone and together with `-p forja_cli` gave up to 15
  different points in 4 scenes, and a gain that was not there.
- **The rest of the frame of the big map is flat:** no function takes more than 8% of the processor. What is left to win there is
  in each game: how many objects are in the scene, and what its scripts do.
- Test: `draws::an_old_phone_shows_what_changes`.
- Not measured on a phone.

## Shaders are made once, at the opening (28/12/2026)
Bevy makes the version of a shader that a kind of object needs (a pipeline) when a camera first draws the kind, and makes all of them again when
the way that the camera draws changes. On the Mac the very first time costs 240 to 350 ms for each one, in the middle of the frame. A phone
makes them in the background: the object shows late and a core is busy. Three changes:

- **What is out of the view is asked for too (`first_look.rs`).** The engine asks for the version of every object that is born, for the picture
  and for the shadows, while the scene warms up. Nothing is drawn for it. 18,000 parts are 64 kinds.
- **The local reflection waits for its images (`probe.rs`).** Where a camera draws one reflection at a time (most Android phones), it took
  the one of the box it is in before the images were on the card. For some frames it had none, and every material was made again without it,
  and once more with it.
- **The game opens with the quality of the last time (`script.rs`, `visual.rs`).** A game calls `set_quality` with the player's choice in its first
  step, when the scene was already prepared for another one. What it asks for in the first second is kept with the progress, and the next
  opening starts with it. A game that stops asking goes back to the one of the device.

Release on this Mac, `"card": "old_phone"`, `"profile": true`, `FORJA_THREADS=2`: a camera that crosses a big open map (18,000 meshes) in 600 frames,
before and after in turns, 3 rounds, median.

| | Before | After |
|---|---|---|
| Versions made at the opening, medium | 98 | **55** |
| Versions made after the first second, while the camera moves | 8 | **2** |
| The last one | frame 550 | **frame 66** |
| Frame, p50 | 4.11 ms | 4.06 ms (the same) |
| Frame, p95 | 7.54 ms | 7.52 ms (the same) |
| Memory | 1,284 MB | 1,296 MB |

- The 12 MB are the versions that this flight never needed.
- The opening of a game whose script asks for another quality still makes both sets the first time: 106 before, 118 now. The next one makes 55.
- With regions (`regions: {size: 100, load: 200}`) the same flight takes 0.68 ms per frame and 693 MB, and a version is made when the region
  arrives, 200 m away. That flight has no scripts, and the regions also took away the hidden objects that the game keeps in the middle of the map
  for its scripts to use. The whole game, with its scripts and those objects kept (`always`), gains much less, two runs each: 6.2 and 6.3 ms
  without regions, 5.7 and 5.6 ms with them, and what is past 200 m disappears. With only what the game already hid by distance in regions the time
  is the same. Without its plants, the ones in view and the 16,000 kept for later, 5.4 and 5.0 ms and 112 MB less.
- Tried and left out: meshes that stay hidden taken out of the check of what the cameras see (`NoCpuCulling` after 60 frames, back in the
  same frame that shows them). With 15,573 of 17,918 meshes out, that check takes half the time, but it was only about 0.1 ms: the frame went from
  4.62 to 4.60 ms (p50, middle of three rounds each, 1800 frames of the whole game, simulated old phone, low). The plants weigh
  by what is in view (54 more draws) and by many small loops, not by this check.
- Tried and left out: not drawing what is a point or two on the screen (810 → 794 draws, the same frame time), and asking for the files of a
  region little by little (no difference).
- The photo of frame 300 of that flight is the same byte for byte; in the one of frame 120, 10 points change by 1 of 255, also with
  `FORJA_X_FIRST_LOOK=0`.
- Tests: `first_look::turning_the_camera_makes_no_shader` (fails with `FORJA_X_FIRST_LOOK=0`), `probe::tests::one_face_per_frame`,
  `script::tests::a_game_opens_with_the_quality_of_the_last_time`.
- Not measured on a phone.

## A weak phone opens on low (28/12/2026)

Every phone opened on medium. Now the first opening looks at the memory, the processors and the graphics card (`hardware.rs`), and a weak one opens on
low. The script reads the same facts, and the model, the system and what draws, with `device_info()`.

What the change of level is worth, in a whole city game: the same drive of 600 frames, release on this Mac, `"card": "old_phone"`, 2400x1080,
`"profile": true`, `FORJA_THREADS=2`, `FORJA_PERF_GPU=1`.

| | medium (before, on a weak phone) | low (now) |
|---|---|---|
| Draws per frame, average (camera + shadows) | 986 (418 + 568) | **698** (416 + 281) |
| Frame, p50 | 7.3 ms (two runs: 7.29 and 7.33) | **6.05 ms** |
| The same at 70% of the resolution | 7.09 ms | 5.81 ms |

- On this Mac the time is almost all of the processor: the graphics card has far more strength than the one of a phone, so what low saves there (glow,
  edge smoothing and a second band of sun shadow) does not show in these numbers.
- LEVE: read once when the game opens. Nothing runs per frame, and a computer opens as before.
- Tests: `hardware::tests`, `visual::tests::a_weak_phone_opens_on_low`, `phone::the_script_knows_the_device`.
- Not measured on a phone.

## Fewer draws for the screens (28/12)

A screen with many small images and texts between them asked the card for a draw at each change of image. Now small images (up to 256 points)
share one sheet on the card, and items that nothing covers go together (`ui_batch.rs`). `FORJA_UI_BATCH=0` turns it off, to compare.

- Draws of the screen, counted from the real list of items of a whole game (163 images in its screens): **about 120 → 30** while playing,
  **about 240 → 57** with every panel open.
- Memory: up to 4 MB, only when a screen shows 8 different small images or more.
- Frame on this Mac, first version, two rounds in turns: 4.56 → 4.63 and 5.00 → 4.87 ms (p50), **no gain that can be told**. It ran among systems
  that read the images at the same time; it was moved after that, and this is not measured yet. Not measured on a phone.
- Photos of the whole game, six frames: at most 48 of 921,600 points change (the same engine twice: up to 3).
- The profiler counted every item of a sorted list as a draw. It counts the groups now, so its number for screens is lower and right.
