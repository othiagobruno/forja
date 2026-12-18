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

- The prompts are in `scripts/assets/codex/<name>/prompt.txt`. To remake one: `CODEX=<codex binary> PY=<python with Pillow> scripts/assets/codex/run.sh character`, check `out/preview.png` and copy the file into place.
- The size of the sprite and the tile in the world comes from `width`/`height` and `tile_size`, not from the pixels.
