# Forja LEVE (lightweight): little CPU and little memory

16/12/2026. Owner: Rodrigo. User's request: **"let's focus on using little CPU and memory"**.
This becomes **front 0** of the ROADMAP: it comes before real time, visuals and new features. A new feature
that makes these numbers worse does not go in.

## How to measure
`scripts/lightweight.sh` (or `BIN=release scripts/lightweight.sh`): opens the editor on a copy of the basic scene (`test_scenes/basic`) in /tmp, waits
15 s, measures 20 s idle and runs `forja run` for 600 frames. Opens a window for ~35 s.

## Targets
| What | Today (16/12, dev profile) | Target |
|---|---|---|
| Idle editor, CPU | 171% → **0.1–0.7%** (6bc4b0c) ✓ | **< 2%** (0 frames/s when nothing changes) |
| Idle editor, memory | 308 MB; ~300 or ~440 MB depending on the window (Thaís, BENCH.md); FXAA (af79e08) and 1024 shadow when idle (cef5eac): **footprint 294 MB** in debug, graphics 122, malloc ~132; release ~288 MB (before the shadow) | **< 250 MB** |
| Editor in the background or minimized | redraws | 0 frames/s; with the game running it drops to 10 frames/s |
| Editor with the game running (basic scene) | locked at 144 Hz | 60 frames/s by default (option 30/60/120) |
| `forja run` 600 frames, memory (RSS) | 107 → **101 MB** (Bevy with only what the game uses, 6a522dd) ✓; 17/12: 106.6 MB debug, 81.8 MB release (+2.6 MB coming only from the code, which is clean memory; BENCH.md "`forja run` memory") | **< 150 MB** |
| `forja run` 600 frames, peak footprint of `forja_player` (dirty memory, the kind the phone counts) | 17/12 (2ea4c14): **27.3 MB** debug, **22.8 MB** release; on 16/12 it was 47.8 and 41.5 | **must not go above the 17/12 baseline** |
| Big open map in the game (757 models, 2,864 objects, release, high quality; footprint) | 20/12: 2,425 → **1,142 MB**, with 2.47 → **0.92 million** triangles per frame; a street with 84 objects 633 → **508 MB** (280 MB of them are the Metal driver's; `docs/BENCH.md`, "Memory of a big open map") | **less at every step**, with the same picture |
| Opening that map and that street (the shaders already compiled by the system; `docs/BENCH.md`, "Opening a scene") | 20/12: 942 → **598 ms**; 217 → **135 ms** | **less at every step** |
| Shaders made while a camera crosses that map (`docs/BENCH.md`, "Shaders are made once, at the opening") | 28/12: 98 → **55** at the opening, 8 → **2** after the first second | **0 while playing** |
| `forja mcp` / `forja live` idle | not measured | ~0% CPU, < 40 MB |
| Game on the phone | later: the user asked not to test on an emulator or simulator now | code ready for a 60 frames/s cap and to stop in the background; measure when he asks |
| History (`history.jsonl`) | grows without limit | size limit, AI panel without rereading whole scenes |

User's order (16/12, night): **nobody runs anything on the phone** (simulator, emulator, device,
`forja build ios|android`, `forja device`, adb, simctl) until he asks. Only `forja run` and the editor on the Mac.

## Who does what
1. **André (runtime and idle editor):** finish the idle editor (TextInputPlugin off and the wake-up timer
   in `repaint.rs`), remove `DIAG-TEMP` before committing, the viewport only renders when something changes,
   game in the editor capped at 60 frames/s, background at 0/10 frames/s, measure in release.
2. **Fernanda (panels):** no `request_repaint_after` without a condition. The AI panel (500 ms, always) only
   wakes up on a notice from the hub; the Build app status item (250 ms) only while a build is running; the
   deleted file notice (1 s) only while it shows. UI animations stop when they end.
3. **Caio (core, hub, MCP):** `history.jsonl` with a limit and compaction; the AI panel reads only the summary
   (no `timeline` with hundreds of whole scenes in memory); hub, watcher and MCP with no busy-waiting
   threads; measure idle `forja mcp` and `forja live`.
4. **Mateus (player and builds):** only the Bevy features each binary uses (`default-features = false`
   in the player, measure memory in `forja run` before and after; APK size only when the user asks for the phone); on Android and iPhone, stop drawing
   in the background and a 60 frames/s cap (code and `forja run` only; no emulator or simulator until the user asks).
5. **Dev Senior (assets and animation):** images and models loaded once and shared, unload
   what left the scene, sprite sheets and animations with no copy per object.
6. **Rodrigo:** `scripts/lightweight.sh`, review of each commit in this front and the "today" table kept up to date.

Each commit in this front states the number before and after in its message (output of `scripts/lightweight.sh`).

## Large projects (user's request, 16/12 night)
"Let's focus more on performance, especially in large projects." Rule: **the cost of an action
depends on what changed, not on the size of the project.** A still object costs nothing per frame; editing one
object does not reread, revalidate, rewrite or rebuild the whole scene.

Measurement project (release, no window): a scene with 10 thousand objects, 60 scenes with a thousand each, 200 scripts. The generator
is `forja bench grande` (with `--keep pasta`, the project is kept for other measurements).

| What | Today | Target |
|---|---|---|
| Scripts per frame, 300 scripts, 20 thousand objects | 4.39 → **0.44 ms** (1,500 objects: 0.34); frame 6.49 → 2.27 ms ✓ | **< 1 ms**, almost the same with 1,500 or 20 thousand |
| Scripts per frame in a real open map, 54 files and 9,951 lines | 3.17 → 1.79 → 0.87 → 0.82 → **0.65 ms** ✓ (our copy of the script language; `docs/BENCH.md`, "Scripts") | **< 1 ms** |
| `forja edit` of 1 object in the 10 thousand scene | 690 → 140 ms in the CLI (a new process compiles the 200 scripts); **~30 ms** in MCP, which stays open | **< 30 ms** |
| `forja check` of the whole project | 2.5 s → **134 ms** ✓; after changing 1 file, 41 ms in MCP | **< 300 ms**; after changing 1 file, only that file (< 20 ms) |
| History per edit | 3.6 MB and 21.5 ms → **~0.3 KB and 7.4 ms** (91ad0fe, 602fa57) ✓; undo 76 → 28 ms | **only what changed** (< 10 KB for a small edit) |
| Editor: change 1 object (inspector, AI or disk) → screen | no longer rebuilds: engine part 38 → **11 ms**; still to measure in the window | **< 16 ms**, without rebuilding |
| Editor: undo | copy of the whole scene | only the difference |
| Editor: object list and panels with 10 thousand rows | draws everything | only the visible rows, < 2 ms |
| Open a project with the 10 thousand scene | not measured | **< 1 s**, memory < 500 MB |
| Game with 20 thousand objects | not measured | 60 frames/s (instances, culling outside the camera, LOD) |

| Owner | Part |
|---|---|
| Dev Senior | `forja bench grande`; scripts only look at objects that have a script or that changed (`script.rs`, `live.rs`, `spawn.rs`); incremental `ops` and `validate` (edit and check); the editor's `Act::Show` uses `live::apply` instead of rebuilding |
| Caio | `history.jsonl` storing only the difference (JSON Merge Patch from `live`); AI panel and AI undo built on top of that |
| Fernanda | editor undo without copying the scene; object, file and console lists drawing only the visible rows; `Doc::poll` without revalidating everything |
| André | drawing 20 thousand objects (instances, culling, LOD) and physics with many still bodies sleeping |
| Mateus | build and `forja run` of the large project without rereading what did not change |
| Rodrigo | "today" table kept up to date, review of each commit |
