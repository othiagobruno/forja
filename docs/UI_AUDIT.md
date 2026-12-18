# Visual and usability audit of the editor (Brasa 2.0)

16/12/2026. Owner: Yasmin (editor UI/UX). Requested by Rodrigo. Base: code on main at 528fdc7.

**Summary:** the toolbar, the tree, the inspector, the code tabs and the gallery are already on 2.0 and look
good. What still makes the editor look old are the screens that **nobody moved to 2.0** (start screen,
bottom panel, Scene/Game tabs, AI window) and the **missing components in `ds`**: each panel draws its own
tab, its own row and its own empty state, so nothing matches.

## Screenshots

All taken without opening a window, through the screenshot tests (`ds::foto`). The 3D scene needs the
graphics card, so in the full-window screenshots the center only shows a notice; the rest is the real editor.

```
FORJA_FOTOS=<pasta> cargo test -p forja_editor fotos   # all
FORJA_FOTOS=<pasta> cargo test -p forja_editor fotos_da_janela   # only the full window (new)
```

Folder: `/Users/thiago/OpenBot/Shared/forja/fotos-yasmin/auditoria/`

| Screenshot | What it shows |
|---|---|
| `janela-00-inicio.png` | start screen |
| `janela-01-cena.png` | full window, Scene tab, `player` selected, Activity with 4 rows |
| `janela-02-problemas.png` | empty Problems tab |
| `janela-03-ia.png` | AI window open (no connection) |
| `janela-04-codigo.png` | code tab with two scripts |
| `janela-05-jogando.png` | playing |
| `janela-06-build.png` | Build app tab in the bottom panel |
| `toolbar-*.png`, `status-*.png` | top bar and status bar in the 3 modes |
| `hierarquia.png`, `inspetor-*.png` | tree and inspector on 6 objects |
| `caio-codigo.png`, `caio-ia.png`, `caio-arquivos.png` | Code, AI and Files (Caio, 2.0) |
| `build-*.png`, `galeria.png` | Build panel and `ds` gallery |

Before 2.0, to compare: `/Users/thiago/OpenBot/Shared/forja/fotos-base/2026-12-16/auto/` (Thaís).

---

## 1. The 10 things that most make the editor look old or confusing

Order: from what weighs most for someone opening the editor for the first time.

### 1. The start screen is still 1.0
**Screenshot:** `janela-00-inicio.png`
**What you see:** "Forja" in blue at 44 px as if it were a logo, a card with only a field + "Create…",
"Open a project…" loose below, recent items with the full path
(`~/Desktop/projetos/forja/crates/forja_editor/../../jogos/meujogo`). Top half of the screen empty.
**Why it weighs:** it is the first impression. The rest of the editor is already on 2.0 and the front door
is not. The new texts (`inicio.cartao.*`, `inicio.recente.aberto_em`) already exist in the catalog and are
not used.

```
BEFORE                                  AFTER
        Forja (blue, 44)                 ◆ Forja                       (logo 22, white)
  Make mobile games...                   Make mobile games together with your AI
 ┌────────────────────────┐
 │ New game               │             ┌─────────────┐ ┌─────────────┐ ┌─────────────┐
 │ [Meu Jogo    ][Create…]│             │ ＋           │ │ 📂           │ │ ✦ (lilac)    │
 │ [Open a project…]      │             │ New game    │ │ Open        │ │ Connect     │
 │ Recent                 │             │ from scratch│ │ project     │ │ AI          │
 │ Meu Jogo        │             └─────────────┘ └─────────────┘ └─────────────┘
 │ ~/Desktop/.../meujogo  │              (only the 1st with the blue accent)
 └────────────────────────┘             RECENT
                                         Meu Jogo   ~/…/jogos/meujogo    2 hours ago
                                         Carro             ~/Jogos/carro         yesterday
```
**Proposal:** 3 cards (UX_FLOWS §2), recent items in a 32 px list with name, folder shortened in the middle
(`~/…/jogos/meujogo`) in `text.muted` and relative time on the right, mono. The name field leaves the card:
"New game" opens a small dialog with name + folder preview (`inicio.novo.previa`).
**Who:** Yasmin (`welcome.rs`, visual only; same flow as today, agreed with Lara).

### 2. Two different tabs in the same strip
**Screenshots:** `janela-04-codigo.png`, `janela-06-build.png`
**What you see:** "Scene" and "Game" are pills with a light blue background (egui `selectable_label`); the
scripts next to them are flat tabs with a blue line on top. Different heights: the "Scene" text sits
7 px above the "coin.rhai" text. On the right, a "Save" text button that ⌘S and the tab dot already cover.
**Why it weighs:** the tab strip is what the eye reads most in the window. Two styles side by side look
like two apps glued together.
```
BEFORE ( Scene ) Game  player.rhai │ coin.rhai │                      [Save]
AFTER  ▔▔▔▔▔▔▔
       ⬚ Scene │ ▷ Game │ </> player.rhai • │ </> coin.rhai ×  │
       (flat tabs of 32 px, icon 14, active one with bg.app background and 2 px blue line)
```
**Proposal:** a single `ds::Tab` (the `code::tab_strip` drawing moves up into `ds`), used by Scene, Game,
scripts and the bottom panel. Strip of exactly 32 px, without the 5 px margin. "Save" goes away.
**Who:** Yasmin makes `ds::Tab`; Fernanda swaps it in `toolbar::tabs` and Caio in `code::tab_strip`.

### 3. Move, Rotate and Scale look like tabs
**Screenshot:** `janela-01-cena.png` (right corner of the tab strip)
**What you see:** three words in the tab strip, the active one as a blue pill just like the "Scene" tab.
**Why it weighs:** a scene tool far from the scene, looking like a tab. In Unity 6 and in any current editor
they float inside the scene. The `ds::Segmented` with icon and shortcut already exists in the gallery and is
not used.
```
AFTER    ┌ scene ─────────────────────────────────────────┐
         │ [✥ ⟳ ⤢]  [Local ▾] [⌗ snap]           XYZ axes │
         │                                                │
```
**Proposal:** icon-only `Segmented` (tooltip with name and shortcut W/E/R) floating in the top left corner
of the scene, in a `bg.elevated` 90% pill; next to it, local/global and snap. Hidden while playing.
**Who:** André (scene overlay), with the `ds` `Segmented`.

### 4. Left panel: pills, scripts in two places and a width that jumps
**Screenshots:** `janela-01-cena.png`, `hierarquia.png`, `caio-arquivos.png`
**What you see:** "Hierarchy | Files" as pills at the top (temporary until the activity bar). Below the
tree, another **SCRIPTS** list that repeats what is already in Files. The panel changes width when switching
pills (Thaís M7).
**Why it weighs:** two doors to the scripts are confusing ("which one do I use?"), and the tree loses 1/4 of
its height.
```
AFTER
┌──┬──────────────┐
│⋮⋮│ OBJECTS    ＋ │   44 px activity bar: Objects, Files, Search
│▢ │ [⌕ Search  ] │   icon 18, active one with a 2 px blue bar on the left
│⌕ │ ▸ camera     │   tree with the full height
│  │ ▾ player     │
└──┴──────────────┘
```
**Proposal:** activity bar (EDITOR_THEME §2.5), fixed panel width when switching, and the SCRIPTS list leaves the
hierarchy (it stays only in Files; the object's script opens from the inspector).
**Who:** Fernanda (shell). Yasmin makes `ds::ActivityBar`. Lara reviews the removal of the SCRIPTS list.

### 5. The AI is a loose window that covers the inspector
**Screenshot:** `janela-03-ia.png`
**What you see:** a floating window over the scene **and** the inspector, title "AI" centered with ×
(looks like an old dialog). The connection commands show the path of the build binary
(`/Users/.../target/debug/build/forja_editor/910d806.../out/forja`) over 6 lines. Steps 1, 2, 3 at the top
and "4." way down at the bottom. Copy icons to the left of the ideas, far from the text they copy.
**Why it weighs:** it is the feature that sells Forja the most and it looks like a technical notice. A build
path scares people who don't code.
```
AFTER (right column, ⌘L)
 Inspector │ ✦ AI  ▔▔▔▔                    flat tabs at the top of the column
 ● Waiting for the AI
 1 Choose    [Claude Code ▾]
 2 Copy      [ forja mcp …/meujogo   ⧉ Copy ]  1 line, cut in the middle
 3 Paste into the terminal and ask for something
 WHAT THE AI CHANGED …
```
**Proposal:** the AI becomes a tab of the right column, next to the Inspector (same width, nothing covered).
Numbered steps in a single block; one Claude Code/Codex picker instead of two blocks; command on 1 line
with the middle cut and "Copy" on the right. In the timeline, "View" and "Undo" as ghost `sm` buttons
on the same line as the text (today they sit on a second line, far away: `caio-ia.png`).
**Who:** Fernanda (column with tabs, ⌘L), Caio (content), Yasmin (drawing and `ds::Tab`).

### 6. The bottom panel is still the 1.0 one
**Screenshots:** `janela-01-cena.png`, `janela-02-problemas.png`
**What you see:** pill tabs ("Activity", "Problems (0)", "Build app"); the tab is called "Build app",
same as the menu in the top bar; each log line painted entirely in one color and the error underlined from
end to end; no icon, no time, no filter; "No problems in this scene" loose in green; "Clear"
as a filled button. Texts hard-coded, outside the catalog (`console.titulo` says "Console").
**Why it weighs:** four strong colors stacked turn into a rainbow; you can't glance at it and find the error.
```
BEFORE                                       AFTER
(Activity) Problems (0) Build app  [Clear]      Console  Problems ②  Build        All·Warnings·Errors  ⌫
Project opened: Meu Jogo (white)       ⓘ  Project opened: Meu Jogo            12:04
AI: created coin             (blue)           ✦  created coin                     AI        12:05
The camera follows nobody    (yellow)         ⚠  The camera follows nobody                  12:05
scripts/player.rhai:10: ...  (red underlined) ⊗  function set_postion does not exist  player.rhai:10 ↗
```
**Proposal:** flat tabs (`ds::Tab`) with a count `Badge`; 22 px row with a 14 icon in the level's color,
text in `text.primary`, source and time in `text.muted` mono, script link only on the
`player.rhai:10` part. All/Warnings/Errors filters (`console.filtro.*`). Empty state with `ds::EmptyState`
(icon, "No problems in this scene", secondary text). "Clear" becomes an icon. The "Build app" tab becomes
"Build" (text with Lara).
**Who:** Yasmin (`console.rs`, visual) with `ds::EmptyState`; Lara for the texts.

### 7. "Build app" doesn't look like a button and Preferences is missing
**Screenshot:** `toolbar-editando.png`
**What you see:** "Build app" is plain white text, with no icon and no menu arrow: it looks like a label.
There is no ⚙. The rest of the bar is good (breadcrumb, undo, center group).
**Proposal:** `⬆ Build app ▾` ghost with icon and arrow; `⚙` (Preferences, ⌘,) at the end; 8 px between AI
and ⚙.
```
[● ● ●] Meu Jogo / main  ↶ ↷        [▷ ❚❚ ▢]        ⬆ Build app ▾   ✦ AI   ⚙
```
**Who:** Yasmin (`toolbar.rs`, visual only, agreed with Fernanda). The ⚙ opens the preferences screen
once it exists (F2, Fernanda); until then it stays out.

### 8. Inspector: the object has no "header" and the numbers don't follow the standard
**Screenshots:** `inspetor-player.png`, `inspetor-camera.png`
**What you see:** the object name is a gray field like all the others (nothing says "you are editing the
player"); "Tags" is free text; numbers with a dot and different decimals (`0.0` in position, `1.00` in
scale) when the catalog asks for a comma; values from 0 to 1 (Metallic, Roughness) as a plain number, with no
bar; in Collision, "Shape" and "Size" switches that look like on/off but mean "use own
value".
**Proposal:**
```
 ▢ player                       ● active    type icon + name 15 semibold (click to edit)
 [player] [hero] ＋                          tags as chips
 ── TRANSFORM ────────────────────────
 Position  X 0,00   Y 1,20   Z 2,00          always 2 decimals, comma, mono
 Metallic  ━━━━○─────────  0,00              Slider for 0 to 1, value on the right
 Shape     Automatic ▾                       instead of the "use own" switch
```
**Who:** Yasmin makes `ds::Slider`, editable `ds::Chip` and the number format (`ds::fields::num`);
Dev Senior/Fernanda swap them in `inspector.rs`. Lara decides the text for "Automatic".

### 9. Status bar only half done
**Screenshots:** `status-editando.png`, `status-jogando.png`
**What you see:** on the left, mode and scene; on the right, nothing (only FPS while playing). The AI state is
missing (`status.ia_*` is already in the catalog), and so is an "all good" when there are no problems.
**Proposal:** on the right: clickable `⊗ 2  ⚠ 1` (or muted `✓` when zero), `✦ AI connected` (lilac with
a green dot, clicking opens the AI), FPS while playing. Height and font as they are.
**Who:** Fernanda (`status.rs`) with the AI state from Caio; Yasmin reviews the screenshot.

### 10. The feedback components are missing: notice, empty state, loading, tooltip
**Screenshots:** `janela-02-problemas.png`, `janela-06-build.png` ("Checking…" with a spinning dash),
`caio-arquivos.png`
**What you see:** there is no floating notice (toast) anywhere: saving, APK ready and "the AI changed
something" only show up in the console. Each panel does its own empty state and its own "loading" in its own
way. The tooltips are the egui ones, without the shortcut key drawn.
**Why it weighs:** principle 5 of the design system ("never a click without a response") is not met: the
person saves and nothing visible happens.
**Proposal:** in `ds`: `Toast` (bottom right corner, 4 s, errors stay, with "Undo"), `EmptyState`,
`Spinner` (only animates while visible, LIGHTWEIGHT rule) and `Tooltip` with `Kbd`. Then each panel swaps its own.
**Who:** Yasmin (`ds`); Fernanda hooks the Toast to the events (save, build, AI).

---

## 2. What Brasa 2.0 is missing to reach the level of Cursor and Unity 6

| Topic | Today | Cursor / Unity 6 | What to do |
|---|---|---|---|
| **Density** | tree 24 px ✓, inspector 28 px ✓; bottom panel with 31 px rows and a margin of 8 | rows of 22 to 24, margins of 6 to 8 | console and lists at 22 px; side margin of panels 8 → 6 in lists |
| **Text hierarchy** | almost everything in 13 regular; the 15 semibold title shows up in no panel | 3 clear levels: title of what is open, section, content | object name in the inspector and AI tab title in 15 semibold; sections in 11 uppercase (✓ already); content 13; meta (time, path) 11 muted |
| **Icons** | Phosphor regular 14 ✓; loose sizes (10, 11, 16) in several panels; tree with the same cube on 30 objects | one size per place; the icon says the type | tokens `ICON_SM 12` / `ICON 14` / `ICON_BAR 18`; icon per main component (shape, light, particle, camera, text, button, sound) |
| **States** | `ds` has the 6 states on buttons and fields ✓; but 12 places still use egui `selectable_label` (tabs, pills, filters) and don't follow the states | every control with the same hover, focus and active | everything that is "pick one" becomes `ds::Tab` or `ds::Segmented` |
| **Spacing** | multiples of 4 ✓ in `ds`; 18 loose sizes in the panels (`welcome` 7, `inspector` 6, `build` 4) | 4/8 grid everywhere | only `tokens::space`; the screenshot review catches it |
| **Components** | in `ds`: Button, IconButton, Segmented, TextField, Switch, Kbd, Badge, Chip, section, transport | — | missing: **Tab/Tabs, ActivityBar, PanelHeader, EmptyState, Toast, Tooltip+Kbd, Spinner, ProgressBar, Slider, Select, ColorField, NumberField with unit, TreeRow, Menu with shortcut**. Today `files.rs`, `hierarchy.rs` and `code.rs` each have their own row and their own tab |
| **Code** | highlighting ✓, tabs ✓; error underlined in orange (warning color); no current line highlight; no error mark in the margin | current line with a light background, red dot in the margin | `danger` underline for errors and `warning` for warnings; `bg.hover` background on the cursor line; dot in the margin (Caio) |
| **Motion** | hover with no transition; AI window opens with a fade | 120 ms on hover, 160 ms on open | only where something changes, and it stops at the end (LIGHTWEIGHT) |
| **Legacy** | `theme.rs` still exports `ACCENT`, `PANEL`, `DIM`… used in `welcome`, `console` and `hierarchy` | — | swap for the `tokens` and delete the old names |

---

## 3. Inspectors and styles for effects (light, camera, animation, particles)

Proposed standard for Júlio, Renan, Heitor and Sabrina, **to be agreed with Fernanda** (owner of the
inspector). It applies to every new component in `EFFECTS.md`.

```
 ⌄ ✸ PARTICLES                      [Style ▾]   ⋯     header: icon + name + styles + menu
 Style       Fire ▾                                   1st line: the style (preset), insp.estilo.*
 Amount      ━━━━━━○──────  120                       Slider with mono value on the right
 Duration    [ 1,5      s ]                           number with muted unit inside the field
 Color       [■] #ff7a3d  →  [■] #3a1a0a              ColorField; gradient = 2 colors
 Curve       [╭─ Smooth ▾]                            Select with a still thumbnail of the curve
 › Advanced                                           the rest collapsed
 Cost: 0,4 ms per frame                               muted caption footer (insp.custo)
 ⚠ Heavy for the phone. Use Low quality.              only when it goes over the limit
```

Rules:
1. **Style first.** People who don't code pick "Fire", "Sunset", "Light shake" and adjust 2 or 3
   fields. Applying a style is a single step in undo.
2. **At most 6 fields in view**; the rest in "Advanced".
3. **Nothing moves in the idle editor** (LIGHTWEIGHT): curve and color thumbnails are still drawings; the live
   preview only with "Effects preview" turned on in the scene bar (starts off, `cena.previa`).
4. **No new color.** Icons in `icon.default`; blue only for selection and focus; lilac only for what the AI did.
5. **Timeline** (Heitor): "Timeline" tab in the bottom panel, 24 px rows, ruler with a
   comma (`timeline.tempo`), key as an 8 px diamond, blue when selected.
6. `ds` components this needs: `Slider`, `NumberField` with unit, `Select`, `ColorField`,
   `CurveField` (still thumbnail), `PresetMenu`. I make them in `ds` first, so nobody draws their own.

---

## 4. Order of attack

| # | What | Who | Type |
|---|---|---|---|
| 1 | `ds::Tab`, `ds::EmptyState`, `ds::PanelHeader`, icon tokens, gallery and screenshots | **Yasmin** | visual only |
| 2 | Bottom panel on 2.0 (item 6) | **Yasmin** | visual only (texts: Lara) |
| 3 | Start screen on 2.0 (item 1) | **Yasmin** | visual; create flow with Lara |
| 4 | `ds::Slider`, `NumberField` with unit, `Select`, `ColorField`, number format with comma | **Yasmin** | visual only; needed before any of the effects work |
| 5 | Toolbar: Build app with icon and arrow (item 7) | **Yasmin** | visual only |
| 6 | Scene/Game tabs with `ds::Tab`, without "Save" (item 2) | **Fernanda** (Caio on `tab_strip`) | shell |
| 7 | Activity bar and end of the SCRIPTS list (item 4) | **Fernanda** | shell and flow |
| 8 | AI as a tab of the right column (item 5) | **Fernanda** + Caio | shell and flow |
| 9 | `ds::Toast`, `Tooltip`, `Spinner` (item 10) and hooking them to the events | **Yasmin** (ds) + **Fernanda** (events) | mixed |
| 10 | Object header, chips, sliders in the inspector (item 8) | **Fernanda**/Dev Senior | inspector |
| 11 | Status with AI and problems (item 9) | **Fernanda** + Caio | shell |
| 12 | Tools floating in the scene (item 3) | **André** | overlay |
| 13 | Code: current line, error in red, dot in the margin | **Caio** | code |

Rule for everyone: each change comes with the before and after screenshot from the screenshot tests, and
nothing that animates keeps redrawing while the editor is idle.
