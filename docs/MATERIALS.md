# Ready-made materials, image viewer and galleries with images

17/12/2026. Owner: Lara (product). User requests:
- "create a folder of reusable assets for users... like grass, metal, gold";
- "open images straight from the editor";
- "this menu [particle style gallery] looks awful... use a more realistic image, made by Codex".

Rules for everything here:
- **LEVE (docs/LIGHTWEIGHT.md):** nothing runs per frame while the editor is idle; an image is read only when it
  shows up and leaves memory when it goes away; the user's game ships only what it uses.
- **Assets (docs/ASSETS.md):** images come from Codex (`scripts/assets/codex/run.sh`), never drawn by code.
- New screen text goes into `docs/TEXTS.md` and `docs/TEXTS_EN.md` (Lara writes it; ask her for the keys).

## Part A. Galleries with Codex images (priority 1, this is what the user saw)

> **Change (AGENTS.md, 17/12):** particle styles leave the code and become data presets
> (`particles/*.json`). The thumbnail now lives next to the preset in the library, and the gallery lists
> what is in the library and in the project, not a fixed enum. The library only has neutral styles: the ones
> that belong to a single game (tire smoke, exhaust) leave it and stay with the game that needs them
> (`AGENTS.md`: nothing game-specific in the repository).

Today the particle style gallery shows colored dots. The engine captures in
`crates/forja_editor/assets/particles/` came out dark and small and are not hooked up.

- **Images:** 18 new thumbnails, one per style, with the same file names as today (`fire.png`,
  `magic.png`...), 112×112 opaque PNG, background #121316. Ready prompt in `scripts/assets/codex/particles/prompt.txt`.
- **Who:** Yasmin runs Codex and approves the look (the set must feel like one family);
  Fernanda swaps the dots for the images in the inspector.
- **Behavior:** the image loads when the gallery shows up and leaves memory when the component
  closes. The name below stays the same. The selected one keeps today's blue border.
- **Honesty check:** the image illustrates the style, it is not a promise. Sabrina checks that each one
  looks like the effect the engine draws (e.g. "Snow" must not look like a movie blizzard if the effect
  is light). If one is misleading, she redoes its prompt.
- **Done when:** all 18 show in the inspector, the gallery photo from the photo test shows the
  images, idle editor memory goes up no more than 2 MB with the gallery open, idle CPU stays ~0.
- The old engine captures leave the repository (or stay only in Sabrina's showcase), so there are not
  two sets.

## Part B. Image viewer in the editor (priority 2)

Today, double-clicking an image in the Files panel does nothing (only `.rhai` files and scenes open).

- **Open:** double-clicking a `.png` or `.jpg` in the Files panel opens an "Image" tab in the center,
  the same way scripts open. One tab per file; opening it again only focuses the tab.
- **In the tab:**
  - image centered, fitted to the area; checkerboard background where it is transparent;
  - zoom with the wheel/pinch and "Fit" and "100%" buttons; above 100% pixels stay sharp
    (no blur), because Forja sprites are 32 px pixel art;
  - info line: "512 × 512 px · 340 KB · with transparency" (or "no transparency");
  - for a sprite sheet (component with frames), a "Show grid" option with the frame size;
  - "Open in default app" button (Preview on the Mac).
- **File changed on disk** (Codex, another app): the tab reloads by itself, through the existing file watcher.
- **LEVE:** reads and creates the texture only when the tab opens; frees it when it closes; an image larger than
  4096 px is scaled down only for display; no redraw without user input.
- **JPG:** today the editor only reads PNG (`image` with the `png` feature). Turn on `jpeg` in the editor; the engine already reads it.
- **Who:** Fernanda.
- **Later (not now):** thumbnail on hover in the Files panel and a thumbnail next to the
  Image/Texture field in the inspector.

## Part C. Library of ready-made materials (priority 3)

Someone who downloads Forja picks "Gold", "Grass" or "Brick" on a 3D object and is done. The AI does the same through MCP.

### C1. First of all: a texture that repeats (André)
Today the texture stretches: on a 20 m floor, grass turns into a blur. It needs a new field in `mesh`:
- `texture_tile` (meters per repeat; 0 = stretch as today, so old scenes do not change).
  E.g. a 20×20 floor with `texture_tile: 2` repeats the grass 10×10 times.
- Image with a repeating sampler. The same image on many objects is still a single one in memory.
- Done when: a scene with repeating grass is no slower and no heavier (measure
  with `scripts/lightweight.sh` before and after).
- **Done (André, 17/12):** `mesh.texture_tile` on main (7c17ab3). An image used with repetition is marked in `thrift::tile` and
  read with repeat, with no copy: it stays a single one in memory. In an example scene, 121 grass tiles became a single 132 m lawn
  with `texture_tile: 12`, identical in the photo. Measurements (debug, other builds running):

  | | before | after |
  |---|---|---|
  | lawn scene in `forja run` (900x1600, high, 300 frames, median of 3) | 2.81 ms, p95 3.32, 257 MB | 2.64 ms, p95 3.11, 250 MB |
  | `scripts/lightweight.sh`, `forja run` 600 frames | 106 MB | 107 MB |
  | `scripts/lightweight.sh`, idle editor | 137% (someone else's typing landed in the test window) | 0.1%, 332 MB |

- **The image stands on every side (20/12, `crates/forja_runtime/src/shapes.rs`).** Who looks at any side of a shape from outside
  sees the top of the image up, never as in a mirror. Before, the front of a box showed it upside down, the left and the right side
  lying down, and a ball had its poles to the front and to the back.
  - Each side counts its own meters, so a repeat has the same size on all of them: a wall of 32 x 6 x 0.3 m has the same bricks on
    its front and on its ends. Before, the number of repeats came from the width and from the bigger of the height and the depth.
  - A wall starts with a whole image at the bottom left, so the first row of bricks is whole at the floor. What looks up or down
    starts at its top left corner.
  - Around a ball, a post or a ring there is a whole number of repeats, the nearest one to the size asked for, so no seam shows.
    The middle of the image is at the front (+z) and its ends meet at the back.
  - The repeats are in the points of the mesh: walls of any size with the same image share one material.
  - Tests: `shapes::tests` and `shapes::*` (photos of an image with a color in each quarter).
- **Also in `materials` (20/12):** `"materials": {"*": {"texture": "images/wall.png", "texture_tile": 2}}` on a shape repeats the image
  in the same way, and so does `set_material(id, "*", #{texture_tile: 2})` while the game runs. Before, the field was accepted and did
  nothing. A model keeps the places that its file gives to the image: there `validate` says that the field does nothing.

### C2. The materials (Lara writes the list; Yasmin runs Codex)
A material is just a set of values that already exist in `mesh`: color, metallic, roughness, emissive,
texture and `texture_tile`. Starting values (tune by looking in the editor):

| Name (key) | On screen (pt) | Color | Metallic | Roughness | Emissive | Texture (512 px, repeats) | Repeats every |
|---|---|---|---|---|---|---|---|
| gold | Ouro | #ffcf6b | 1 | 0.25 | 0 | — | — |
| silver | Prata | #f0f0f0 | 1 | 0.2 | 0 | — | — |
| iron | Ferro | #8a8a8a | 1 | 0.55 | 0 | — | — |
| copper | Cobre | #d98c5f | 1 | 0.35 | 0 | — | — |
| chrome | Cromado | #ffffff | 1 | 0.05 | 0 | — | — |
| plastic | Plástico | #e84a4a | 0 | 0.4 | 0 | — | — |
| rubber | Borracha | #222222 | 0 | 0.95 | 0 | — | — |
| glass | Vidro | #cfe8ff59 | 0 | 0.05 | 0 | — | — |
| glow | Luminoso | #39ff88 | 0 | 0.5 | 3 | — | — |
| grass | Grama | #ffffff | 0 | 0.9 | 0 | grass.png | 2 m |
| dirt | Terra | #ffffff | 0 | 0.95 | 0 | dirt.png | 2 m |
| sand | Areia | #ffffff | 0 | 0.9 | 0 | sand.png | 2 m |
| stone | Pedra | #ffffff | 0 | 0.8 | 0 | stone.png | 2 m |
| snow | Neve | #ffffff | 0 | 0.7 | 0 | snow.png | 2 m |
| wood | Madeira | #ffffff | 0 | 0.7 | 0 | wood.png | 1 m |
| planks | Tábuas | #ffffff | 0 | 0.75 | 0 | planks.png | 2 m |
| brick | Tijolo | #ffffff | 0 | 0.85 | 0 | brick.png | 2 m |
| concrete | Concreto | #ffffff | 0 | 0.9 | 0 | concrete.png | 2 m |
| asphalt | Asfalto | #ffffff | 0 | 0.9 | 0 | asphalt.png | 2 m |
| tiles | Azulejo | #ffffff | 0 | 0.3 | 0 | tiles.png | 1 m |
| lava | Lava | #ffffff | 0 | 0.6 | 1.5 | lava.png | 2 m |

- Each material also has a 112×112 thumbnail (sphere with the material, background #121316) for the gallery.
- Ready prompt in `scripts/assets/codex/materials/prompt.txt`.
- Water stays out for now: still water with no motion looks bad; it comes in when there is a moving texture.

### C3. Where they live and how they get into the game
- The library lives in the editor: `crates/forja_editor/assets/materials/` (`texturas/<name>.png` and
  `miniaturas/<name>.png`, named after the key; already on main, see the folder's ORIGEM.md).
- **`AGENTS.md` rule (user, 17/12): a ready-made library is DATA, not code.** Each material is a
  preset file (`<name>.json`, in the same format as Júlio's generic material, item 4:
  color, metallic, roughness, clearcoat, emissive, unlit, texture, repeat), with the on-screen name in PT and EN
  inside the file itself. The engine only reads the format; no list of named materials in `forja_core`.
- When a material is picked, the editor copies the preset to the project's `materials/<name>.json` and the texture
  to `images/materials/<name>.png`, only if they do not exist yet. Each game edits its own copy. The game and the
  app ship only what was copied. Nothing changes in the runtime besides C1.
- **Applying copies the values** into the `mesh` fields and saves `material: "gold"` only as a tag
  (one undo step). Changing any of those fields later switches the tag to "Custom".
  That way old scenes stay the same, the runtime does not need to know about materials, and the user can tweak.

### C4. Editor (Fernanda; look by Yasmin)
- In the "3D shape" inspector, above Color: a "Material" gallery, like the particle one (thumbnail + name),
  with "None" first. Same memory rule as Part A.
- "Custom" tag when the object was tweaked afterwards.

### C5. AI through MCP (Caio)
- The AI picks by name: applying `material: "brick"` to an object does the same as the click (copies the
  preset and the texture, fills the fields). The AI lists what is in the library and in the project through an
  MCP tool, instead of a fixed list in the manual.
- `validate` warns about a material with an unknown name and suggests the closest one.

### Done when (all of Part C)
- A cube, a floor and a sphere with Gold, Grass and Brick, made in the editor and by the AI, look
  the same in the editor and in `forja run`.
- A new project with no material gets no extra file.
- Idle editor: CPU ~0 and memory within the LEVE target with the gallery open and closed.
- Thaís: a test that applying and undoing goes back exactly to the old values.

## Order
1. Part A (Yasmin + Fernanda), now.
2. Part B (Fernanda), after A.
3. C1 (André) in parallel; then C2 (images), C3/C5 (Caio), C4 (Fernanda).
Rodrigo decides if anything competes with the LEVE track.
