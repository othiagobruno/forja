# Editor material library
User decision of 17/12/2026 (docs/MATERIAIS.md, Part C). Values for each material: the table in section C2.

- `texturas/<name>.png`: 12 textures, 512×512, RGB, that tile on all 4 sides (asphalt, brick, concrete, dirt,
  grass, lava, planks, sand, snow, stone, tiles, wood). The size in the world comes from `texture_tile`, not from the pixels.
- `miniaturas/<name>.png`: 21 spheres, 112×112 (56 pt at 2x), RGB, background exactly #121316, for the gallery.

Source: made by **Codex** (built-in image generation), not drawn by code. Python only scaled them down,
matched the edges and checked them. `grass.png` is the same grass image as a sample project (now in `forja-exemplos`), also from Codex.
Compressed without loss with `oxipng -o 4 --strip safe` (same pixels as the originals).
Prompt: `scripts/assets/codex/materiais/prompt.txt`. To make them again: `CODEX=<codex binary> PY=<python with Pillow>
scripts/assets/codex/run.sh materiais`, review `out/preview.png` and `out/preview_tiles.png`, and copy them here.
Codex's `work/` folder is a draft (77 MB) and stays out of git.

LEVE (light): the editor reads an image only when it shows on screen and drops it when the gallery closes. When you apply a material,
its texture is copied to the project's `images/materiais/<name>.png` (only if it is not there yet); the game ships only what
was copied.
