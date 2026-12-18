# Phase 2 design: tile brush (25) and particle gallery (26)

17/12/2026. Design owner: Yasmin. Code: Fernanda (25) and Sabrina (26). Final PT/EN texts: Lara (item 35);
the new keys below are a proposal. Brasa 2.0 tokens (`ds/tokens.rs`). The accent color is **blue** (`ACCENT`
#2F6FEB); orange was dropped.

Rules for both pieces:
- **LIGHTWEIGHT:** nothing animates. The outline, the square under the mouse and the thumbnails only change when
  the mouse moves or the person clicks. A thumbnail or tile image is loaded when it appears and leaves memory the
  frame after it disappears (`ds::miniaturas`; each new gallery goes into `GRUPOS`).
- States for every control: normal, hover, selected, keyboard focus (`FOCUS_RING` 2 px) and disabled.
- No game names in any text, icon or example.

---

## 25. Tile map brush

Shows up when **one** object with a `tilemap` is selected, in the Scene tab, with the game stopped. It goes away
when the game plays, when the tab changes or when another object is selected.

### "Tiles" floating panel

```
 Scene tab                                                  12 ┐
┌───────────────────────────────────────────────┬──────────────────────────┐
│                                               │ ▦ Tiles           Esc  ⌄ │ header 32
│                                               ├──────────────────────────┤
│                                               │ [✎][⌫][◍]   ▣ Tile 3     │ tools 28
│        ┌ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┐              │ ┌──┬──┬──┬──┐           │
│        │ ▒▒▒▒▒▒   ┏━━┓          │              │ │▒▒│▓▓│░░│██│           │ palette
│        │ ▒▒▒▒▒▒   ┃▓▓┃ ← mouse  │              │ ├──┼──┼──┼──┤  (tiles   │
│        │ ██████████┗━━┛██████  │              │ │  │╳╳│  │  │   from    │
│        └ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┘              │ └──┴──┴──┘──┘   image)   │
│                                               │ ☑ Blocks movement        │ 24
│                                               │ Pick a tile and drag     │ hint
│ column 12, row 4                              │ in the scene to paint.…  │
└───────────────────────────────────────────────┴──────────────────────────┘
```

| Part | Size and token |
|---|---|
| Place | right side of the Scene tab, 12 pt from the right edge and **104 pt from the top**, below the axis compass (it does not cover the compass or W/E/R). Max height = scene height − 104 − 12; when space runs out, the palette shrinks and scrolls first |
| Box | fixed width **232**; background `BG_ELEVATED`, border 1 px `BORDER_DEFAULT`, radius `md` 8, shadow `shadow.popover`; padding 12 |
| Brush on | the border turns 1 px `ACCENT`, and the header shows `Kbd` "Esc" in `TEXT_MUTED` (it is the way out) |
| Header | 32 tall: icon `GRID_FOUR` 14 in `ICON`, "Tiles" (`pincel.titulo`) 12 semibold `TEXT_PRIMARY`; on the right, an icon button `CARET_DOWN` that collapses the panel to just the header (remembered for the session) |
| Tools | compact `Segmented` **with icons only** (like W/E/R in the bar), 28 × 28 each: `PAINT_BRUSH` Paint (B), `ERASER` Erase (D), `PAINT_BUCKET` Fill (G). Tooltip for each: "Paint (B)". Brush off = none selected |
| Current tile | to the right of the tools: the tile at 20 × 20 (radius 4) + "Tile 3" 12 `TEXT_SECONDARY` |
| Palette | the image cut into columns × rows. Tile side = `clamp(floor((208 − 2 × (columns − 1)) / columns), 20, 40)`; gap 2. Checker background 8 px (`BG_INPUT`/`BG_CONTROL`) so transparent parts show. More than 6 rows: scrolls inside, max height 6 tiles |
| Tile in the palette | hover: 1 px `BORDER_STRONG`; selected: 2 px `ACCENT` inside. Tooltip: "Tile 3 · letter 3 · blocks" |
| Blocks movement | `Checkbox` for the selected tile. Writes `solid_tiles` (without `solid_tiles` every tile blocks: when the first one is unchecked, the field starts with every letter except that one). Replaces typing letters in the Inspector |
| Blocks movement (look) | the ds `Checkbox`: box 16, filled `ACCENT` with a white tick when checked, label 12 `TEXT_PRIMARY` |
| Hint | `pincel.dica`, 12 `TEXT_MUTED`, wraps. The eyedropper hint (`pincel.conta_gotas`) goes on its own line right below, with a non-breaking space between ⌥ and "click" |
| No image | only the header and `pincel.sem_tileset` in `TEXT_SECONDARY`; no empty palette |

### In the scene

| What | How it looks |
|---|---|
| Map outline | whenever the panel shows: dashed rectangle 1 px `BORDER_STRONG` at 70%, at the current map size |
| Grid | only with the brush on: white lines at 6% inside the outline. Only the lines on screen; hidden when a tile is smaller than 6 px on screen |
| Under the mouse, Paint | the selected tile at 60% + outline 1.5 px `ACCENT` |
| Under the mouse, Erase (or right button) | outline 1.5 px `DANGER` + `DANGER` fill at 18% |
| Under the mouse, Fill | outline 1.5 px `ACCENT` + `ACCENT_MUTED`. No preview of the whole area (costly on a large map) |
| Outside the map, left or above | outline 1.5 px `TEXT_DISABLED` and it does not paint (the map only grows right and down). Nice to have in v2: grow toward those sides by moving the object one tile for each column or row added, so nothing moves out of place |
| Cursor | `Crosshair` over the map plane with the brush on |
| Position | chip in the bottom-left corner of the scene, 11 mono `TEXT_SECONDARY` on `BG_ELEVATED` at 90%: "column 12, row 4" (`pincel.posicao`). Helps people who use `tile_at` in a script |

### Behavior
- Picking a tile or a tool turns the brush on; **Esc** turns it off and dragging rotates the camera again.
  W, E or R also turn it off and switch the tool.
- Left button drag: paints (or erases/fills, by tool). Right button drag: erases.
- A fast drag leaves no gaps: it joins the previous cell to the current one (a line between the two).
- **⌥ click** picks the tile from the scene (eyedropper) and goes back to Paint. **[** and **]** go to the previous
  and next tile.
- One stroke (press until release) is **one** undo step; the file is saved on release.
- Shortcuts B, D, G, [, ] and Esc work only with the panel on screen and no text field in focus.
- Scroll and the middle button still move the camera with the brush on.

### New texts (proposal for Lara)
| Key | PT | EN |
|---|---|---|
| `pincel.ferramentas.pintar.dica` | Pintar (B) | Paint (B) |
| `pincel.ferramentas.apagar.dica` | Apagar (D) | Erase (D) |
| `pincel.ferramentas.preencher.dica` | Preencher (G) | Fill (G) |
| `pincel.bloco` | Bloco {n} | Tile {n} |
| `pincel.bloco.dica` | Bloco {n} · letra {letra} | Tile {n} · letter {letter} |
| `pincel.bloqueia` | Bloqueia passagem | Blocks movement |
| `pincel.posicao` | coluna {c}, linha {l} | column {c}, row {r} |
| `pincel.recolher` | Recolher | Collapse |
| `pincel.conta_gotas` | ⌥ clique pega o bloco da cena | ⌥ click picks the tile from the scene |

---

## 26. Particle gallery

Part of Sabrina's proposal (17/12), with these decisions.

### In the Inspector (Particles component)

```
 Style                                ⊞ See all
 IN THIS PROJECT
 ┌────┐ ┌────┐
 │ ░░ │ │ ▓▓ │
 └────┘ └────┘
 smoke   my_fire
 LIBRARY
 ┌────┐ ┌────┐ ┌────┐ ┌────┐
 │    │ │    │ │    │ │    │
 └────┘ └────┘ └────┘ └────┘
 ┌────┐ ┌────┐ ┌────┐ ┌────┐
 │    │ │    │ │    │ │+14 │   ← the last slot opens the window
 └────┘ └────┘ └────┘ └────┘
```

- **Groups:** "In this project" and "Library", title 11 `TEXT_MUTED` in uppercase with `SECTION_TRACKING`, 8 above
  and 4 below. An empty group is hidden. The library only shows what the project does not have yet (as today).
- **Tile:** still the 56 pt `gallery_tile`, gap 4.
- **Limit:** each group shows at most **2 rows** in the Inspector. Past that, the last slot becomes a "+N" tile
  (background `BG_CONTROL`, "+14" 13 semibold `TEXT_SECONDARY`, hover `BG_CONTROL_HOVER`) that opens the window.
- **See all:** small ghost button (`sm`, 24 tall) with icon `SQUARES_FOUR` + "See all", on the right of the same
  line as the "Style" label. Always shown.
- **No search in the Inspector.** With 2 rows per group it is not worth the space; search lives in the window.
- A selected effect that falls outside the 2 rows takes the first slot of its group, so the person always sees what
  they are using.

### "Particle effects" window

Uses the ds `Dialog` (same modal standard), with icon `SPARKLE`.

```
┌──────────────────────────────────────────────────────────────────────────┐
│ [✦]  Particle effects                                                  × │
│      Click to use it on the object. Library effects become project files │
├──────────────────────────────────────────────────────────────────────────┤
│ [⌕ Search effects                                                      ] │
│                                                                          │
│ IN THIS PROJECT  2                                                       │
│ ┌──────────┐ ┌──────────┐                                                │
│ │  112×112 │ │          │                                                │
│ └──────────┘ └──────────┘                                                │
│ Smoke        My fire                                                     │
│ Rises slowly Tall flame…                                                 │
│                                                                          │
│ FIRE AND SMOKE  4                                                        │
│ ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐                      │
│ ...                                                      (scrolls)       │
└──────────────────────────────────────────────────────────────────────────┘
```

| Part | Size and token |
|---|---|
| Window | width **680**; height up to 80% of the editor window (at most 600), **fixed while open** (search must not shrink the window and pull the field out from under the cursor); the body scrolls with 20 of space at the bottom, header and search stay put |
| Search | full-width `SearchInput`, 28 tall, focused on open (typing searches right away). Looks in the PT/EN name, the file name, the `aliases` and the description |
| Sections | "In this project" first, then the library categories: **Fire and smoke, Sparks and impact, Weather, Magic and glow, Ground light**, and "Other" for anything without a category. Title 11 `TEXT_MUTED` uppercase + count in `TEXT_DISABLED`; 20 above, 8 below. An empty section is hidden. No chip filters: search and sections are enough |
| Grid | **5 columns** of 112 (5 × 112 + 4 × 12 = 608, fits in the 640 available); gap 12 horizontal and 16 vertical |
| Card | thumbnail 112 × 112, radius 8, background #121316; 6 below, the name 13 semibold `TEXT_PRIMARY` on one line with "…"; 2 below, the description 12 `TEXT_MUTED` on one line with "…" (full text in the tooltip) |
| Hover | border 1 px `BORDER_STRONG` on the thumbnail |
| In use | border 2 px `ACCENT` + `CHECK_CIRCLE` 14 `ACCENT` in the top-right corner of the thumbnail, on a `BG_ELEVATED` circle |
| Keyboard | arrows move between cards (focus: 2 px `FOCUS_RING`), down arrow in the search enters the grid, Enter in the search applies the first result, ⌘F goes back to the search, Esc closes |
| Click | applies it to the object and closes. From the library: copies the file to `particles/` as today. One undo step |
| No results | `EmptyState`: icon `MAGNIFYING_GLASS`, "No effects match “{query}”." and ghost button "Clear search" |
| Footer | none: a click already applies, and Esc, × and clicking outside close it (the `Dialog` standard) |

### Thumbnails
- **Size:** the window shows 112 pt, which is 224 px on a retina screen. Today's are 112 px and would look blurry.
  Ask Codex for new ones at **224 px** (the 4 missing ones, and today's 18 redone at the same size); the Inspector
  uses the same image scaled down. Memory with the window open: 22 × 224 × 224 × 4 B ≈ 4.4 MB, freed on close.
- **From the project:** optional `thumbnail` field in the effect file, pointing to an image in the project (read
  from disk, so `ds::miniaturas` needs an entry per path, besides the built-in one). Without it, the library one with
  the same name; with none at all, the `SPARKLE` icon in `TEXT_DISABLED` in the center (criterion F26: nothing drawn
  by code). The Inspector keeps the image scaled down to 112 px; the window keeps 224 px only for the cards on screen.
- **Description and category** live in the effect file, like the screen styles: `names {pt, en}`,
  `description {pt, en}` and `category` with one of these neutral values: `fire_smoke`, `sparks_impact`, `weather`,
  `magic_glow`, `ground_light`.
- Nothing animates on hover or in the window (LIGHTWEIGHT). No running preview.

### New texts (proposal for Lara)
| Key | PT | EN |
|---|---|---|
| `particulas.do_projeto` | Do projeto | In this project |
| `particulas.biblioteca` | Biblioteca | Library |
| `particulas.ver_todos` | Ver todos | See all |
| `particulas.mais.dica` | Ver os {n} efeitos | See all {n} effects |
| `particulas.janela.titulo` | Efeitos de partículas | Particle effects |
| `particulas.janela.apoio` | Clique para usar no objeto. Os da biblioteca viram arquivo do projeto. | Click to use it on the object. Library effects become project files. |
| `particulas.buscar` | Buscar efeito | Search effects |
| `particulas.nenhum` | Nenhum efeito com “{busca}”. | No effects match “{query}”. |
| `particulas.limpar_busca` | Limpar busca | Clear search |
| `particulas.cat.fire_smoke` | Fogo e fumaça | Fire and smoke |
| `particulas.cat.sparks_impact` | Faíscas e impacto | Sparks and impact |
| `particulas.cat.weather` | Clima | Weather |
| `particulas.cat.magic_glow` | Magia e brilho | Magic and glow |
| `particulas.cat.ground_light` | Luz no chão | Ground light |
| `particulas.cat.outros` | Outros | Other |
| `particulas.da_biblioteca.dica` | Da biblioteca: ao escolher, vira um arquivo do projeto em particles/. | From the library: picking it creates a project file in particles/. |
| `insp.miniatura` | Miniatura | Thumbnail |

### How to check
Window-free photo (`FORJA_FOTOS`) of the Inspector with 2 project effects and the library cut off at "+N", and of
the window with an empty search, with the search "fog" and with no results. I review the photos before the final
commit.
