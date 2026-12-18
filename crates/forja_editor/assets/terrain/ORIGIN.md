# Ready-made terrain height map

`heightmap.png`: 513x513, 16-bit grayscale (light = high), a valley across the middle, hills on the sides, a ridge at the
top and a flat area at the bottom right. Used by the Terrain item in the Add menu, which copies it to the project's
`images/terrain/heightmap.png` (only if it is not there yet). The ready-made terrain uses the textures from the
material library (`../materials/textures/`), copied to `images/materiais/` the same way a material would be.

Source: made by **Codex** (built-in image generation), not drawn by code. Python only converted it to
16 bits, scaled it down and smoothed it. Prompt: `scripts/assets/codex/terrain/prompt.txt` (the same prompt made the painting
of the test scene `test_scenes/terrain`). To make it again: `CODEX=<codex binary> PY=<python with Pillow>
scripts/assets/codex/run.sh terrain`, review `out/preview.png`, and copy `out/relevo.png` here as `heightmap.png`.
