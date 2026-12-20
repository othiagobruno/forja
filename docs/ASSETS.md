# Default assets: where they come from and how to remake them

User's decision (17/12/2026): sounds come from **ElevenLabs** and default images come from **Codex** (built-in image generation). No sound or texture synthesized or drawn by code.

## Sounds (ElevenLabs)

- Models: effects and loops with `eleven_text_to_sound_v3` (loops with `loop: true`), music with `eleven_music_v2_5`
  instrumental. Each request makes 4 versions; we keep the one that measures best (no silence at the start, no clipping, clean
  join in loops).
- Formats the engine reads: WAV and OGG (Bevy's `wav` and `vorbis` features). Not MP3. Effects in mono WAV 44.1 kHz
  with a peak of at most -1 dB; music in stereo OGG Vorbis, with a smooth join so it repeats without a cut.
- `test_scenes/sound/sounds`: three loops of the same engine at different RPM (`engine_slow`, `engine_mid`, `engine_fast`, 4 s each, mono) and
  two 24 s songs (`calm` at 100 and `upbeat` at 120 beats per minute), in OGG.
- `test_scenes/store_media/sounds/upbeat.ogg`: copy of `test_scenes/sound/sounds/upbeat.ogg` (same origin), music of the store media proof.
- The sounds of the example games and the converter used for them live in `../forja-exemplos`.

## Images (Codex)

| File | What it is | Size |
|---|---|---|
| `crates/forja_editor/assets/2d/character.png` | animated sprite from the Add menu: 4×2 frames of 32 px (walk 0-3, jump 4-7) | 128×64 |
| `crates/forja_editor/assets/2d/tilemap.png` | tile map from the Add menu: 4×2 tiles of 32 px (0-3 solid) | 128×64 |
| `crates/forja_editor/assets/particles/<style>.png` | 18 thumbnails for the particle gallery in the inspector, background #121316 (prompt `particles`) | 112×112 |
| `crates/forja_editor/assets/materials/textures/<name>.png` | 12 textures for the material library that repeat seamlessly on all 4 sides (prompt `materials`) | 512×512 |
| `crates/forja_editor/assets/materials/thumbnails/<name>.png` | 21 spheres for the material gallery, background #121316 (prompt `materials`) | 112×112 |
| `crates/forja_core/library/styles/images/<name>.png` | 3 nine-slice frames for the screen style library (panel, button, field), white and gray so the theme can color them (prompt `styles`, `docs/SCREEN_KIT.md`) | 128×128, 128×64, 96×48 |
| `test_scenes/shader/textures/flower.png`, `figure.png` | one tile of `test_scenes/tilemap/images/` each (same origin), with a clear border of 2 pixels, for the cutout proof | 36×36 |

- The prompts are in `scripts/assets/codex/<name>/prompt.txt`. To remake one: `CODEX=<codex binary> PY=<python with Pillow> scripts/assets/codex/run.sh character`, check `out/preview.png` and copy the file into place.
- The size of the sprite and the tile in the world comes from `width`/`height` and `tile_size`, not from the pixels.

## Test models made by script (boxes, no drawing)

Simple box models for the neutral test scenes, written by a Python script with no other program, like
`test_scenes/materials/generate.py`. To remake them: `python3 test_scenes/animation/generate.py` and
`python3 test_scenes/terrain/generate_scatter.py` (same bytes every time).

| File | What it is |
|---|---|
| `test_scenes/animation/models/figure.glb`, `figure_tall.glb` | box figures with a 16-bone skeleton (the second with "mixamorig:" names, taller, other bone axes), no animation of their own |
| `test_scenes/animation/animations/base.glb`, `happy.glb`, `tired.glb` | bones and animations only (idle, walk, sit), for `animations_from` and the animation sets |
| `test_scenes/animation/animations/locomotion.glb` | animator clips (U2): idle, walk, run, walk_left, walk_right, walk_back, wave (right arm only), jump (once) and walk_forward (the hips walk 1.4 m: root motion) |
| `test_scenes/animation/models/face.glb` | box head with no skeleton and two blend shapes (morph targets): `smile` (the lower half opens) and `blink` (the top comes down), and the animation `blink` that moves them |
| `test_scenes/terrain/models/tuft.glb`, `boulder.glb`, `tree.glb` | what `scatter` spreads: a tuft of 10 flat blades (50 points), an uneven stone (240 points) and a tree of a trunk and 4 cones |
| `test_scenes/sculpt/models/stand.glb` | a stand with four legs, built from the text beside it (`stand.sculta`). To remake it: `forja -p test_scenes/sculpt sculpt '{"action": "build", "name": "stand"}'` |
