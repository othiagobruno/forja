# Unity parity design: templates, animator, shader graph, performance, pause points

18/12/2026. Design owner: Yasmin. Plan: [ROADMAP.md](ROADMAP.md), "Unity parity". Theme: [EDITOR_THEME.md](EDITOR_THEME.md)
and [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md); token names as in `ds/tokens.rs`. Accent **blue** (`ACCENT` #2F6FEB);
warnings in orange-yellow (`WARNING` #E5A84B). Final PT/EN texts: Lara. The key tables in each section are a proposal:
whoever builds the screen adds the keys to `TEXTS.md` and `TEXTS_EN.md` in the same commit.

| § | Screen | Code | Status |
|---|---|---|---|
| 1 | U1 Templates (prefabs) | Caio (data), Fernanda (editor) | ready |
| 2 | U2 Animator | Heitor (data), Fernanda (graph window) | ready |
| 3 | U6 Shader graph | Sabrina | ready |
| 4 | U3 Performance (profiler) | André (data), Fernanda (panel) | ready |
| 5 | U4 Pause points (script debugger) | Caio (Rhai side), Fernanda (code tab) | ready |

---

## 0. Rules for all five

- **LIGHTWEIGHT** ([LIGHTWEIGHT.md](LIGHTWEIGHT.md)): a closed tab costs zero. An open tab with the game stopped
  only redraws on mouse, keyboard or file change. Anything "live" (active state, performance chart, values) only
  updates while the game is playing **and** the tab is on screen. Each commit cites the before/after measurement.
- **Where they live.** The center area stays for what the person *looks at* (Scene, Game, Code). The new work tools
  go into the **bottom panel**, next to Console, Problems and Build, so the Scene or Game stays visible above them.
  That matters: the shader graph preview *is* the object in the Scene, and the Animator is followed while the
  game plays in the Game tab.

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ toolbar                                                                      │
├────────────┬──────────────────────────────────────────────┬──────────────────┤
│ Hierarchy  │ Scene │ Game │ player.rhai                    │ Inspector        │
│            │                                              │ (shows what is   │
│            │        the object / the game                 │  selected in the │
│            ├──────────────────────────────────────────────┤  graph too)      │
│            │ Console │ Problems │ Build │ Animator · player × │ Shader · glow × │ Performance │ Pause │
│            │                                              │                  │
│            │   graph or chart (bottom panel, resizable)   │                  │
├────────────┴──────────────────────────────────────────────┴──────────────────┤
│ status bar                                                                   │
└──────────────────────────────────────────────────────────────────────────────┘
```

- **Bottom panel tabs.** Flat `ds::tab` with icon 14 + name. Animator (an object) and Shader (a file) have a close
  button (×); **one tab per kind**: opening another object or file swaps it in the same tab. Performance and Pause open from the
  palette (⌘K) and close with ×. When a graph tab opens and the panel is shorter than 280, it grows to 45% of the
  center height (remembered, like today).
- **Expand.** Animator and Shader have an icon button `ARROWS_OUT` "Expand (⇧Space)" at the right end of their
  toolbar: the bottom panel takes the whole center height; again (`ARROWS_IN`) or Esc puts it back.
- **Shared graph canvas.** Animator and Shader graph use the **same** canvas in `ds` (suggestion: `ds::graph`, no
  new crate): background, grid, pan and zoom, node frame, pin, wire, selection box. Sabrina builds it first, generic,
  with no shader names in it; Fernanda reuses it for the Animator. It goes into the gallery (`--galeria`).
- **Graph canvas (both):**

| Part | Size and token |
|---|---|
| Background | `BG_APP`; dot grid 1 px white 6% every 24 (at 100%); hidden below 50% zoom |
| Pan | two-finger scroll, middle button drag, or Space + drag |
| Zoom | pinch or ⌘ + scroll, 25% to 200%, around the mouse. Chip in the bottom-right corner, 11 mono `TEXT_SECONDARY` on `BG_ELEVATED` 90%: "100%"; click goes back to 100% |
| Frame | **F** frames the selection (or everything when nothing is selected) |
| Select | click; ⇧ click adds; drag on the background draws a box (1 px `ACCENT` + `ACCENT` 10%); ⌘A selects all |
| Move | drag a node; snaps to 8 (hold ⌘ to move freely); arrows move 8 |
| Edit | ⌫ deletes, ⌘D duplicates, ⌘C / ⌘V copy and paste (also between files of the same kind), ⌘Z undo. One drag = one undo step |
| Node frame | radius `md` 8, border 1 `BORDER_DEFAULT`; hover border `BORDER_STRONG`; selected 2 px `ACCENT`; keyboard focus `FOCUS_RING` 2 px, 2 away |
| Below 50% zoom | nodes show only the title (no fields, no pin labels): easier to read and cheaper to draw |
| Positions | saved in the file (editor-only field). No automatic layout at open time |

- Shortcuts on the canvas only work with the mouse over it and no text field in focus.
- Every new piece: normal, hover, selected, focus, disabled and error states, and a window-free photo (`FORJA_FOTOS`)
  for my review before the final commit.
- No game names in texts, icons or examples.

---

## 1. U1 Templates (prefabs)

### 1.1 Name
The glossary already has **molde / template** for "an object that scripts copy", and it forbids "prefab" on screen.
The new piece is the same idea, saved as a **file** that works in any scene. So it keeps the name:
**Molde (PT) / Template (EN)**. A placed object linked to a template is a **cópia / copy**.

**Recommendation (decision: Lara and Caio):** the template file replaces today's hidden template in the scene.
"Transformar em molde" becomes "Criar molde", which creates the file. Old hidden templates keep working and get a
menu item "Salvar como arquivo de molde" to move to the new form. `create("nome", x, y, z)` finds the file first,
then the old one. Folder and extension of the file: Caio's call.

### 1.2 Create from the selection
- **Hierarchy context menu:** "Create template" (`hier.menu.criar_molde`), also in the palette (⌘K).
- **Drag** a Hierarchy row onto the Files panel or one of its folders (the folder under the mouse gets `BG_HOVER` +
  1 px `ACCENT` outline while dragging).
- No dialog: the name is the object's name (`coin` → `coin`; a clash gets `_2`). Rename later in Files (F2).
- The object becomes a copy right away (its icon turns into the template icon, §1.4).
- Toast: "Template coin created. This object is now a copy." with the button "Show file".
- Several selected objects: one template each. One undo step for all of them.

### 1.3 Place a copy
- Drag the template file from Files into the **Scene** (drops on the ground under the mouse) or into the
  **Hierarchy** (drops at that place in the tree).
- Hierarchy "+" menu: "Copy of a template…" opens an `AssetPicker` listing only templates.
- Each copy gets the template name + the next number if the name exists (`coin`, `coin_2`).

### 1.4 Hierarchy

```
 HIERARCHY
 ▸ ⌂ camera
 ▾ ⬡ chest            ← copy: template icon in ACCENT_TEXT
     ⬡ coin           ← nested copy, same mark
     ◦ lid
     ◦ glow  +        ← added only in this copy
 ▸ ⬡ coin_2         ›  ← on hover: "Open template" arrow
   ⛓ barrel           ← template file missing: LINK_BREAK in WARNING
```

| Part | How it looks |
|---|---|
| Copy (root) | icon `CUBE` 14 in `ACCENT_TEXT` (#6CA0FF, 6.9:1) instead of the type icon; name stays `TEXT_PRIMARY` |
| Children of a copy | their normal icon; nothing else (keeps the tree calm) |
| Object added only in this copy | small `PLUS` 10 in `ACCENT_TEXT` after the name; tooltip "Only in this copy" |
| Hover | `CARET_RIGHT` 14 icon button at the right end of the row: "Open template" |
| Selected | full `BG_SELECTED` row as today; the icon turns `ON_SELECTED` white |
| Missing file | icon `LINK_BREAK` in `WARNING`; tooltip "The template file is gone. This copy stays as it is." |
| Old hidden template | keeps the `hier.molde` tag as today |

Context menu of a copy adds: "Open template", "Show template file", "Unlink from template"
(becomes a normal object; one undo step).

### 1.5 Inspector of a copy

```
 ┌──────────────────────────────────────────────┐
 │ ⬡ Template  coin                 Open   ⋯   │  row 1, 28
 │ 3 changes in this copy   Revert all  [Apply] │  row 2, 28, only with changes
 └──────────────────────────────────────────────┘
 TRANSFORM
 ▎Position   X 2.0   Y 0.0   Z 4.0             ← changed: 2 px ACCENT bar + label in semibold
  Rotation   X 0     Y 0     Z 0
 ...
 LIGHT                        only in this copy   ← component added in the copy (chip)
 ⊖ Sound: removed in this copy        Revert   ← component removed in the copy
```

| Part | Size and token |
|---|---|
| Template bar | right below the object name, above the first section. Background `BG_PANEL`, radius `sm` 6, padding 8, 8 from the edges |
| Row 1 | `CUBE` 14 `ACCENT_TEXT`; "Template" 12 `TEXT_SECONDARY`; name 13 `TEXT_PRIMARY` (click selects the file in Files; underline on hover). Right side: ghost `sm` button "Open" and icon button `DOTS_THREE` (menu: Show file, Unlink from template, Revert all) |
| Row 2 | only when there are changes: "3 changes in this copy" 12 `TEXT_SECONDARY`; ghost `sm` "Revert all"; **secondary** `sm` "Apply to template" (not primary: the screen's primary stays Play) |
| Changed field | 2 px `ACCENT` bar on the left edge of the row (full 28 height) + label `TEXT_PRIMARY` semibold instead of `TEXT_SECONDARY` regular |
| Changed field, tooltip on the label | "Different from the template (was 1.0)" |
| Changed field, right click on the label | menu "Apply to template" / "Revert to template (1.0)" |
| Added component | chip on the section header, 11, `ACCENT_TEXT` on `BG_CONTROL`, radius `xs`: "only in this copy" |
| Removed component | 28 row at the end: `MINUS_CIRCLE` 14 `ICON` + "Sound: removed in this copy" 12 `TEXT_MUTED` + ghost `sm` "Revert" |
| Missing file | the bar turns: `LINK_BREAK` 14 `WARNING` + "The template file coin is gone. This copy stays as it is." + ghost "Unlink" |

- **Apply** changes the file; every copy in every scene that did not change that field follows. No confirmation:
  toast "Template coin updated: 12 copies in 3 scenes." with **Undo** (same rule as delete).
- **Revert all**: no confirmation, toast with Undo.
- Fields the copy always keeps for itself (name, position and rotation of the root) never count as changes and never
  get the bar. Caio confirms the list.
- **Nested copy:** when the changed field belongs to an inner template, "Apply" becomes a small menu: "Apply to
  coin" / "Apply to chest" (innermost first).

### 1.6 Edit the template (template mode)
Opens with a double click on the file in Files, "Open" in the Inspector or the arrow on the Hierarchy row.
The **Scene tab** shows the template alone:

```
 Scene                                                            2 px ACCENT line on top
┌──────────────────────────────────────────────────────────────────────────┐
│ ⬡ Editing template coin · changes go to every copy    [← Back to scene] │ bar 32
├──────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│                     the template alone, grid, default light              │
│                                                                          │
└──────────────────────────────────────────────────────────────────────────┘
 toolbar breadcrumb:  My Game / main / ⬡ coin
 Hierarchy header:    TEMPLATE  (only the template root and its children)
```

| Part | Size and token |
|---|---|
| Mode line | 2 px `ACCENT` across the top of the Scene tab |
| Bar | 32, `BG_PANEL`, border-bottom 1 `BORDER_SUBTLE`. `CUBE` 14 `ACCENT_TEXT` + "Editing template **coin**" 13 + " · changes go to every copy" 12 `TEXT_MUTED`. Right: ghost `sm` button `ARROW_U_UP_LEFT` "Back to scene" + `Kbd` Esc |
| Scene | the template root at the origin, the scene grid, default light and sky (not the scene's). Camera frames the template |
| Breadcrumb | the toolbar breadcrumb gains a third level with the template icon. Clicking "main" goes back |
| Inspector | the template's own fields, no change marks. On the root: `insp.molde.dica` ("Scripts create copies with create(…)") |

- **Saving:** each change saves the file (one undo step per change, like the tile brush). Copies in the open scene
  update when the person goes back. No save dialog.
- **Back:** "Back to scene", Esc (no text field in focus), or the breadcrumb. Camera and selection come back as they were.
- **Play** while in template mode: goes back to the scene and plays, in one click.
- Nested copies inside the template show the same `CUBE` icon and open one level deeper (the breadcrumb grows).

### 1.7 Files panel
Template files: icon `CUBE` 14 in `ACCENT_TEXT`. Double click opens template mode. Tooltip: "Template · 12 copies".

### 1.8 While the game plays
Same rule as [REAL_TIME.md](REAL_TIME.md): everything stays editable. Apply and Revert work and go to the file.
An object created by the game from a template keeps today's notice (`ao_vivo.criado_aviso`), and
"See the template" (`ao_vivo.ver_molde`) now opens template mode.

### 1.9 New texts (proposal for Lara)
| Key | PT | EN |
|---|---|---|
| `hier.menu.criar_molde` | Criar molde | Create template |
| `hier.menu.abrir_molde` | Abrir molde | Open template |
| `hier.menu.mostrar_arquivo_molde` | Mostrar arquivo do molde | Show template file |
| `hier.menu.desligar_molde` | Desligar do molde | Unlink from template |
| `hier.menu.salvar_molde_arquivo` | Salvar como arquivo de molde | Save as template file |
| `hier.add.copia_molde` | Cópia de um molde… | Copy of a template… |
| `hier.so_nesta_copia` | Só nesta cópia | Only in this copy |
| `hier.molde_sumiu` | O arquivo do molde sumiu. Esta cópia continua como está. | The template file is gone. This copy stays as it is. |
| `molde.criado` | Molde {nome} criado. Este objeto agora é uma cópia. | Template {nome} created. This object is now a copy. |
| `molde.mostrar_arquivo` | Mostrar arquivo | Show file |
| `molde.barra.titulo` | Molde | Template |
| `molde.abrir` | Abrir | Open |
| `molde.mudancas_um` | 1 mudança nesta cópia | 1 change in this copy |
| `molde.mudancas_varios` | {n} mudanças nesta cópia | {n} changes in this copy |
| `molde.reverter_tudo` | Reverter tudo | Revert all |
| `molde.aplicar` | Aplicar no molde | Apply to template |
| `molde.aplicar_em` | Aplicar em {nome} | Apply to {nome} |
| `molde.campo_diferente` | Diferente do molde (era {valor}) | Different from the template (was {valor}) |
| `molde.reverter_campo` | Reverter para o molde ({valor}) | Revert to template ({valor}) |
| `molde.so_nesta_copia` | só nesta cópia | only in this copy |
| `molde.removido` | {componente}: removido nesta cópia | {componente}: removed in this copy |
| `molde.reverter` | Reverter | Revert |
| `molde.aplicado_um` | Molde {nome} atualizado: 1 cópia. | Template {nome} updated: 1 copy. |
| `molde.aplicado_varios` | Molde {nome} atualizado: {n} cópias em {cenas} cenas. | Template {nome} updated: {n} copies in {cenas} scenes. |
| `molde.sumiu` | O arquivo do molde {nome} sumiu. Esta cópia continua como está. | The template file {nome} is gone. This copy stays as it is. |
| `molde.desligar` | Desligar | Unlink |
| `molde.editando` | Editando o molde {nome} | Editing template {nome} |
| `molde.editando.apoio` | as mudanças vão para todas as cópias | changes go to every copy |
| `molde.voltar` | Voltar para a cena | Back to scene |
| `molde.hierarquia` | Molde | Template |
| `arquivos.molde.dica_um` | Molde · 1 cópia | Template · 1 copy |
| `arquivos.molde.dica_varios` | Molde · {n} cópias | Template · {n} copies |

---

## 2. U2 Animator

Data format: Heitor, `crates/forja_core/src/animator.rs` (18/12). The animator is a **component of the object**
(`animator` in the scene), not a separate file. It opens from the Animator component in the Inspector
("Edit states", `animador.editar`) or from the palette with the object selected. Bottom panel tab
`PERSON_SIMPLE_RUN` "Animator · player" (the object's name). Selecting another object with an animator swaps the
tab to it.

```
 Animator · player ×
┌───────────────────────┬──────────────────────────────────────────────────────────────┐
│ LAYERS             +  │ Base layer › Locomotion                 + State   ⛶   ⤢      │ toolbar 32
│ ▌Base layer      1.0  ├──────────────────────────────────────────────────────────────┤
│  Upper body      0.8  │  (Entry)───────►┌──────────────┐        ┌──────────────┐     │
│                       │                 │⚑ idle        │───────►│ ⧉ locomotion │     │
│ PARAMETERS         +  │  (Any state)    └──────────────┘◄───────└──────────────┘     │
│  speed    0.0   [2.4] │        │               ▲ ▔▔▔▔▔▔▔▔ live progress              │
│  grounded       [☑]   │        ▼               │                                     │
│  jump           (○)   │   ┌──────────────┐     │                                     │
│                       │   │ ◦ fall       │─────┘                          100%       │
│ 220                   │   └──────────────┘                                           │
└───────────────────────┴──────────────────────────────────────────────────────────────┘
 Inspector (right column): the selected state, transition or layer
```

### 2.1 Left column (220, `BG_SIDEBAR`, border-right 1 `BORDER_SUBTLE`)

| Part | Size and token |
|---|---|
| Section headers | "LAYERS" and "PARAMETERS", 11 semibold all caps `TEXT_MUTED`, `SECTION_TRACKING`; icon button `PLUS` 14 on the right |
| Layer row | 28: name 13 `TEXT_PRIMARY` + weight `NumberField` 48 wide, mono, on the right (the first layer moves the whole body: always 1.0, disabled, no body parts). Selected: `BG_SELECTED`. The graph shows the selected layer. Drag (`DOTS_SIX_VERTICAL` on hover) changes the order |
| Parameter row | 28: name 13 + the value control on the right: **Number** and **Whole number** `NumberField` 56 mono; **Yes/no** `Checkbox`; **Trigger** round button 16 (`CIRCLE` in `ICON`; filled `ACCENT` for the frame it fires). Double click or F2 renames, ⌫ deletes |
| Parameter type | shown as a tooltip on the name ("Number", "Whole number", "Yes/no", "Trigger") and chosen in the "+" menu |
| Many parameters | from 9 on, a `SearchInput` sm appears below the header |
| While playing | values follow the game live and editing one changes the game right away |

### 2.2 Graph

| Part | Size and token |
|---|---|
| State | 168 × 36, fill `BG_CONTROL`, frame as in §0. Icon 14 `ICON` + name 13 `TEXT_PRIMARY` (ends with "…"). Icon: `PERSON_SIMPLE_RUN` for an animation, `SLIDERS_HORIZONTAL` for a blend tree |
| Starting state | `FLAG` icon instead of the type icon + the Entry wire points to it. Tooltip "Starting state". Right click → "Use as starting state" |
| Empty state | no clip and no blend tree is **valid**: it plays nothing (on an upper layer it lets the layer below show). Border 1 dashed `BORDER_STRONG`, icon `CIRCLE_DASHED`, name `TEXT_SECONDARY`; tooltip "Empty: plays nothing." No warning |
| State with a problem | blend tree with no motion: border 1 `WARNING` + `WARNING` 14 at the right end; tooltip "No motion. Add one in the Inspector." |
| Plays once | `looped: false`: small `ARROW_LINE_RIGHT` 12 `ICON` after the name; tooltip "Plays once and stops on the last pose" |
| Entry / Any state | pill 120 × 28, radius full, `BG_PANEL`, border 1 `BORDER_DEFAULT`, text 12 `TEXT_SECONDARY`, icons `SIGN_IN`, `SHUFFLE`. Cannot be deleted. Entry draws the layer's `start`; Any state is `from: "*"` (its transitions are checked first). No Exit node: the format has no nested state machines |
| Transition | straight line between the node edges, 1.5 px `ICON`, triangle arrow 8 at the middle. A↔B pair: two parallel lines 6 apart. Hit area 8 |
| Transition hover / selected | 2 px `BORDER_STRONG` / 2 px `ACCENT` |
| Transition that fires at once | no condition and no "wait for the end": dashed 1.5 px `WARNING`; tooltip "No condition: this happens right away." |
| **Live** (playing, the object of this animator selected) | active state: border 2 `SUCCESS` + 3 px bar at the bottom inside the node, in `SUCCESS`, filling with the animation time. During a transition, the wire turns `SUCCESS` and fills from source to target. Nothing moves when stopped |
| Live data | from `animator::live(world, entity)` (Heitor): per layer, state, normalized time, transition in progress with its progress, parameter values. Asked only while the tab is on screen |

Creating:
- **State:** right click on the background → "New state" / "New blend tree"; or drag an animation from Files
  (or a `.glb` clip) onto the canvas: creates a state with the clip's name.
- **Transition:** drag from the node edge (6 inside the border the cursor becomes a `Crosshair`; dragging the body
  moves the node), or right click on a state → "Create transition" and click the target. Esc cancels. While
  dragging, the line follows the mouse and the node under it gets the hover border.
- **Blend tree:** double click or Enter goes inside (breadcrumb grows; Esc or the breadcrumb goes back).
- **New animator:** only Entry and Any state + `EmptyState` in the middle: icon `PERSON_SIMPLE_RUN`,
  "Drag an animation from Files here, or right click to create a state." and ghost button "New state".

Toolbar (32, `BG_PANEL`): breadcrumb ("Base layer › Locomotion") on the left; on the right ghost `sm` `PLUS`
"State", icon `FRAME_CORNERS` "Frame all (F)", icon `ARROWS_OUT` "Expand (⇧Space)".

### 2.3 Inspector (right column)
Clicking a state, transition or layer shows it in the Inspector (as in Unity); clicking an object in the Scene or
Hierarchy goes back to the object. Header: icon + name, like an object.

- **State:** Name · Animation (`AssetPicker` of clips) · Speed (`NumberField`, "×") · Speed from parameter
  (`Select` of Number parameters, optional) · Loop (`Switch`; off = stops on the last pose and calls
  `on_animation_end`) · **Events**: rows "time (s) `NumberField` 64" + "name `TextInput`" + × on hover; ghost
  "+ Event". Hint 11 `TEXT_MUTED` below: "Calls the function with this name in the object's script, or
  on_animation_event(name)." Time counts on the strongest animation of the state. · **Transitions out**: list of
  "→ run" rows in priority order (drag to reorder; click selects the transition). Any state transitions show
  first, in their own group, because they are checked first.
- **Transition:** title "idle → run" · **Conditions**: rows `[parameter Select] [comparison Select] [value]`
  (Number and Whole number: "greater than", "less than", "equals", "is not"; Yes/no: "is yes", "is no"; a trigger
  has no comparison and turns itself off when used), × on hover, ghost "+ Condition"; all must be true · Wait for
  the end of the animation (`Switch`) + "at" `NumberField` % (`exit_time` 0–1 shown as 0–100 %) · Blend time (s,
  `fade`) · v2: "Can be interrupted" (today any transition can cut in).
- **Layer:** Name · Weight (`Slider` 0–1) · Body parts: summary "14 of 52 bones" + secondary `sm` "Choose…" →
  `Dialog` 420 wide with the bone tree (`TreeRow` + `Checkbox`; checking a bone takes everything below it, as in
  the format), "Check all" / "Uncheck all", `SearchInput`. The first layer has no Weight and no Body parts.
  v2: Mixing "Replace" / "Add" (only Replace exists today, so no control is shown).

### 2.4 Blend tree (inside)
The canvas gives way to the blend editor (same tab, breadcrumb "Base layer › locomotion").

```
 X [speed ▾]      Y [none ▾]          (Y set = 2D)
 MOTIONS
 [walk ▾]   at [1.0]   speed [1.0×]   ×
 [run  ▾]   at [4.0]   speed [1.0×]   ×
 + Motion
 ─────────────────────────────────────────────────────────────
   idle            walk                          run
    ◆───────────────◆──────────────│──────────────◆      track 48
    0               1             2.4             4        ← needle = parameter value
```

| Part | Size and token |
|---|---|
| Motion row | 28: clip `AssetPicker` 160, "at" `NumberField` 56 (1D) or "X" and "Y" (2D), speed `NumberField` 56, × on hover. All motions play in step (feet land together) |
| 1D track | full width × 48, line 1 px `BORDER_DEFAULT`; each motion a 10 diamond `BG_CONTROL` border 1 `TEXT_SECONDARY` with the name 11 `TEXT_MUTED` above; values 11 mono below |
| 2D plot | square, side = min(panel height − 80, 320), background `BG_INPUT`, axes 1 px `BORDER_DEFAULT` with the two parameter names 11 `TEXT_MUTED`; each motion an 8 dot + name |
| Needle (stopped) | hidden for now (pose preview with the game stopped is v2) |
| Needle (playing) | `SUCCESS`, follows the live parameter, not draggable |
| Drag a diamond or dot | changes its "at" / X, Y (snaps to 0.1; ⌘ free) |

### 2.5 Blend shapes ("Shapes" in the Inspector)
In the model component, when the `.glb` has morph targets: section "SHAPES" with one `Slider` 0–100 % per shape
(name from the file), `SearchInput` from 9 on, ghost "Reset all". While an animation drives a shape, its slider is
disabled with the tooltip "Controlled by the animation" (list from `glb::animated_blend_shapes`; names from
`glb::blend_shapes`). Stored 0–1 in `model.blend_shapes`, shown 0–100 %.

### 2.6 New texts (proposal for Lara)
| Key | PT | EN |
|---|---|---|
| `animador.aba` | Animador · {objeto} | Animator · {objeto} |
| `animador.editar` | Editar estados | Edit states |
| `animador.camadas` | Camadas | Layers |
| `animador.camada_base` | Camada base | Base layer |
| `animador.parametros` | Parâmetros | Parameters |
| `animador.tipo.numero` | Número | Number |
| `animador.tipo.inteiro` | Número inteiro | Whole number |
| `animador.tipo.sim_nao` | Sim/não | Yes/no |
| `animador.tipo.gatilho` | Gatilho | Trigger |
| `animador.estado` | Estado | State |
| `animador.novo_estado` | Novo estado | New state |
| `animador.nova_mistura` | Nova mistura (blend tree) | New blend tree |
| `animador.estado_inicial` | Estado inicial | Starting state |
| `animador.usar_inicial` | Usar como estado inicial | Use as starting state |
| `animador.entrada` | Entrada | Entry |
| `animador.qualquer` | Qualquer estado | Any state |
| `animador.criar_transicao` | Criar transição | Create transition |
| `animador.estado_vazio` | Vazio: não toca nada. | Empty: plays nothing. |
| `animador.sem_movimento` | Sem movimento. Adicione um no Inspector. | No motion. Add one in the Inspector. |
| `animador.uma_vez` | Toca uma vez e para na última pose | Plays once and stops on the last pose |
| `animador.evento.dica` | Chama a função com esse nome no script do objeto, ou on_animation_event(nome). | Calls the function with this name in the object's script, or on_animation_event(name). |
| `animador.qualquer.grupo` | De qualquer estado | From any state |
| `animador.cmp.diferente` | diferente de | is not |
| `animador.sem_condicao` | Sem condição: isto acontece na hora. | No condition: this happens right away. |
| `animador.vazio` | Arraste uma animação dos Arquivos para cá, ou clique com o botão direito para criar um estado. | Drag an animation from Files here, or right click to create a state. |
| `animador.enquadrar` | Enquadrar tudo (F) | Frame all (F) |
| `animador.expandir` | Expandir (⇧Espaço) | Expand (⇧Space) |
| `campo.animacao` | Animação | Animation |
| `campo.velocidade` | Velocidade | Speed |
| `campo.velocidade_param` | Velocidade por parâmetro | Speed from parameter |
| `campo.repetir` | Repetir | Loop |
| `animador.eventos` | Eventos | Events |
| `animador.evento.add` | Evento | Event |
| `animador.evento.nome` | nome | name |
| `animador.saidas` | Transições de saída | Transitions out |
| `animador.condicoes` | Condições | Conditions |
| `animador.condicao.add` | Condição | Condition |
| `animador.cmp.maior` | maior que | greater than |
| `animador.cmp.menor` | menor que | less than |
| `animador.cmp.igual` | igual a | equals |
| `animador.cmp.sim` | é sim | is yes |
| `animador.cmp.nao` | é não | is no |
| `animador.esperar_fim` | Esperar o fim da animação | Wait for the end of the animation |
| `animador.em` | em | at |
| `animador.tempo_mistura` | Tempo de mistura | Blend time |
| `campo.peso` | Peso | Weight |
| `animador.partes` | Partes do corpo | Body parts |
| `animador.partes.resumo` | {n} de {total} ossos | {n} of {total} bones |
| `animador.marcar_tudo` | Marcar tudo | Check all |
| `animador.desmarcar_tudo` | Desmarcar tudo | Uncheck all |
| `animador.movimentos` | Movimentos | Motions |
| `animador.movimento.add` | Movimento | Motion |
| `insp.formas` | Formas | Shapes |
| `insp.formas.zerar` | Zerar tudo | Reset all |
| `insp.formas.pela_animacao` | Controlado pela animação | Controlled by the animation |

---

## 3. U6 Shader graph

Data and WGSL: Sabrina (her plan of 18/12). The graph lives in `shaders/<name>.shadergraph.json`; the `.wgsl` next
to it is generated again on each change and the object in the Scene changes live. **No preview per node and no
preview window**: the preview is the object itself in the Scene, which stays visible above the bottom panel.

Opens with a double click on the graph file in Files, "Edit graph" on the shader component in the Inspector, or
"New graph" (Files "+" menu and palette). Bottom panel tab `GRAPH` "Shader · glow".

```
 Shader · glow ×
┌───────────────────────┬──────────────────────────────────────────────────────────────┐
│ [Parameters|Blocks]   │ glow.shadergraph                ✓ Ready   View code   ⤢      │ toolbar 32
│ ⌕ Search blocks       ├──────────────────────────────────────────────────────────────┤
│ INPUT                 │ ┌─ Time ──────┐      ┌─ Multiply ───┐   ┌─ Output ─────────┐ │
│  ◷ Time               │ │     seconds ●──────● a       out ●───● Base color       │ │
│  ↔ UV                 │ └─────────────┘   ┌──● b            │   ○ Emission  [■]   │ │
│ MATH                  │ ┌─ Color ─────┐   │  └──────────────┘   ○ Metal     [0.0] │ │
│  × Multiply           │ │ [■] tint   ●┼───┘                     ○ Smoothness[0.5] │ │
│  ⟷ Mix                │ └─────────────┘                         ...               │ │
│ ...                   │                                         ☐ Unlit           │ │
│ 220                   │                                         ☐ Transparent     │ │
└───────────────────────┴─────────────────────────────────────────└───────────────────┘─┘
```

### 3.1 Left column (220, `BG_SIDEBAR`)
`Segmented` at the top: **Parameters | Blocks**.
- **Parameters:** the graph's parameters (they become fields in the object's Inspector). Row 28: type pin 10 +
  name 13 (the default value is edited in the parameter block itself, not in the row). "+" menu: Number, Color,
  Vector 2, Vector 3, Texture. Drag a row onto the canvas → a parameter block. Texture has a `Select`
  "Color / Data" (for `dado/linear`), with the tooltip "Data: normal maps and masks, not shown as color".
- **Blocks:** `SearchInput` + the groups (header 11 all caps `TEXT_MUTED`): Input, Parameter, Constant, Math,
  Noise, Surface, UV. Row 26: group icon 14 `ICON` + name 13. Drag onto the canvas, or double click to add at the
  center of the view.

### 3.2 Node

```
 ┌─ ✕ Multiply ──────────────┐   header 26, BG_CONTROL
 │ ● a                 out ● │   rows 24, BG_ELEVATED
 │ ○ b   [ 2.0 ]             │   unconnected input: inline value
 └───────────────────────────┘
```

| Part | Size and token |
|---|---|
| Width | 168 (constant and input blocks: 140; parameter blocks: 176, so Name, Default and Min/Max fit; Output: 208) |
| Header | 26, `BG_CONTROL`, top radius 8; group icon 12 `ICON` + title 12 semibold `TEXT_PRIMARY` (one line, "…") |
| Body | `BG_ELEVATED`, padding 4 top/bottom; rows of 24 (the height of the ds `NumberField`) |
| Input | pin centered on the left edge; label 12 `TEXT_SECONDARY` 10 from the edge. **Without a wire**: the value right after the label: `NumberField` 56 × 20 mono 11, or color swatch 20 × 14 (opens the `ColorField` picker), or for vectors three compact fields 40 each |
| Output | pin centered on the right edge; label 12 `TEXT_SECONDARY` aligned right |
| Doesn't reach Output | the whole node at 55% opacity (it doesn't change the result). Computed only when the graph changes |
| Error | border 1.5 `DANGER`; below the node a chip 11 `TEXT_PRIMARY` on `DANGER` 18%, radius 4: the message in one line (full text in the tooltip) |

### 3.3 Pins and wires
New tokens in `ds/tokens.rs` (`color::port`), reusing the syntax colors (no new hex for the types):

| Type | Token | Color | Contrast on `BG_ELEVATED` | Shape |
|---|---|---|---|---|
| Number | `PORT_NUMBER` = `TEXT_SECONDARY` | #A1A4AB | 6.6:1 | circle |
| Vector 2 | `PORT_VEC2` = `syntax::STRING` | #C3E88D | 12.0:1 | circle |
| Vector 3 | `PORT_VEC3` = `syntax::CONSTANT` | #FFCB6B | 11.0:1 | circle |
| Color / Vector 4 | `PORT_COLOR` = `syntax::KEYWORD` | #C792EA | 6.9:1 | circle |
| Texture | `PORT_TEXTURE` = `syntax::FUNCTION` | #82AAFF | 7.2:1 | **square** (radius 2) |

| Part | How it looks |
|---|---|
| Pin | 10 across. Without a wire: ring 1.5 in the type color, center `BG_ELEVATED`. With a wire: filled |
| Pin hover | 2 px `TEXT_PRIMARY` ring around it, 2 away; tooltip with the type ("Color") |
| Wire | cubic curve, 2 px, color of the **output** type; horizontal handles = max(40, half the distance) |
| Wire hover / selected | 3 px / 3 px + white 2 px halo underneath (`BG_APP` stays visible at the edges) |
| Dragging a wire | the line follows the mouse; pins that **accept** the type grow to 12 with a `FOCUS_RING` ring; the others drop to 30% |
| Number into a vector | allowed (fills all parts). Vector into a number: not allowed |
| Drop on a pin that does not accept | nothing connects; tooltip at the mouse for 2 s: "Color doesn't fit into Number. Use Split." |
| Drop on the background | opens "Add block" filtered to blocks that accept the type, and connects the new block |
| Drag a connected input | picks the wire up (to move it or drop on the background to remove it) |

### 3.4 Output node
Fixed, starts at the right center of the view. Header `SIGN_OUT` "Output". ⌫ does nothing (tooltip "The graph
always has one output"). Inputs: Base color, Emission (color), Metal, Smoothness, Transparency (number),
Normal, Move points (vector 3, meters, `displace`, 20/12; no field of its own, only a wire). Below a 1 px
`BORDER_SUBTLE` divider, the options as checkbox rows (box 14, `BG_INPUT`, 1 px `BORDER_STRONG`, 4.5:1 on
`BG_ELEVATED`; checked: `ACCENT` fill + white check): Unlit,
Transparent, Two sides, No shadow. **Transparency is disabled** (`TEXT_DISABLED`, tooltip "Turn on Transparent")
while Transparent is off. With something in Move points, one more row: "Reach", a `NumberField` in meters. The options
live in the node, not in the toolbar: they belong to the output.

### 3.5 Toolbar (32, `BG_PANEL`)
File name 12 `TEXT_SECONDARY` on the left. On the right:
- **State:** `CHECK_CIRCLE` 14 `SUCCESS` + "Ready"; with an error, `X_CIRCLE` 14 `DANGER` + the first line of the
  message (ends with "…"), in the screen language (a text key, never the core's English string). No "Generating…":
  generation takes under 1 ms. Click on the error: selects the node with the problem when known; else copies the
  full message, with the toast `toast.copiado`.
- Ghost `sm` `FILE_CODE` "View code": opens the `.wgsl` in a Code tab, read-only.
- Icon `FRAME_CORNERS` "Frame all (F)" and `ARROWS_OUT` "Expand (⇧Space)".

### 3.6 Add block
Opens with right click on the background, **Space** (mouse over the canvas), or a wire dropped on the background.
Popover 320 × up to 360, `BG_ELEVATED`, radius 8, `shadow.popover`, at the mouse. `SearchInput` focused (searches
the PT and EN name and a few extra words, like "lerp" for Mix). Groups with headers; row 26: icon + name + type hint
11 `TEXT_MUTED` on the right ("number → number"). Arrows move, Enter adds, Esc closes. The new block lands where the
popover opened.

### 3.7 Empty graph and generated file
- **New graph:** only the Output node + a pill in the middle (`BG_ELEVATED` 90%, 12 `TEXT_SECONDARY`): "Right click
  or press Space to add a block." It never covers a node: 24 below the Output node (or 32 above the canvas bottom
  when there is no room). Goes away with the first block.
- **The `.wgsl` opened in the Code tab:** a 28 bar on top, `WARNING` 14% background, `WARNING` icon + "This file is
  made by the graph glow. Hand changes are lost the next time." + ghost "Open graph".
- **Inspector of the object:** in the shader component, ghost `sm` `GRAPH` "Edit graph" when the shader has a graph.

### 3.8 LIGHTWEIGHT
- The `.wgsl` is generated when a change **ends** (mouse release, Enter, field leaves focus), 250 ms after the last
  one, never on every frame of a drag in a number field.
- Opacity of unused nodes and pin compatibility are computed on change, not on every frame.

### 3.9 New texts (proposal for Lara)
| Key | PT | EN |
|---|---|---|
| `grafo.aba` | Shader · {nome} | Shader · {nome} |
| `grafo.novo` | Novo grafo de shader | New shader graph |
| `grafo.editar` | Editar grafo | Edit graph |
| `grafo.parametros` | Parâmetros | Parameters |
| `grafo.blocos` | Blocos | Blocks |
| `grafo.buscar` | Buscar bloco | Search blocks |
| `grafo.adicionar` | Adicionar bloco | Add block |
| `grafo.vazio` | Clique com o botão direito ou aperte Espaço para adicionar um bloco. | Right click or press Space to add a block. |
| `grafo.pronto` | Pronto | Ready |
| `grafo.ver_codigo` | Ver código | View code |
| `grafo.arquivo_gerado` | Este arquivo é feito pelo grafo {nome}. Mudanças à mão se perdem na próxima vez. | This file is made by the graph {nome}. Hand changes are lost the next time. |
| `grafo.abrir_grafo` | Abrir grafo | Open graph |
| `grafo.tipo_nao_encaixa` | {de} não entra em {para}. Use Separar. | {de} doesn't fit into {para}. Use Split. |
| `grafo.uma_saida` | O grafo sempre tem uma saída | The graph always has one output |
| `grafo.ligue_transparente` | Ligue Transparente | Turn on Transparent |
| `grafo.textura.dado.dica` | Dado: mapas de normal e máscaras, não aparece como cor | Data: normal maps and masks, not shown as color |
| `grafo.tipo.numero` / `vec2` / `vec3` / `cor` / `textura` | Número / Vetor 2 / Vetor 3 / Cor / Textura | Number / Vector 2 / Vector 3 / Color / Texture |
| `grafo.textura.cor` / `.dado` | Cor / Dado | Color / Data |
| `grafo.grupo.*` | Entrada, Parâmetro, Constante, Matemática, Ruído, Superfície, UV | Input, Parameter, Constant, Math, Noise, Surface, UV |
| `grafo.bloco.*` (Input) | UV, Posição, Normal, Direção da câmera, Tempo, Posição na tela, Sol, Ambiente | UV, Position, Normal, Camera direction, Time, Screen position, Sun, Ambient |
| `grafo.bloco.*` (Math) | Somar, Subtrair, Multiplicar, Dividir, Potência, Mínimo, Máximo, Misturar, Limitar, 1 − x, Valor absoluto, Fração, Piso, Seno, Cosseno, Suavizar (smoothstep), Degrau, Produto escalar, Comprimento, Normalizar, Remapear, Separar, Juntar | Add, Subtract, Multiply, Divide, Power, Minimum, Maximum, Mix, Clamp, 1 − x, Absolute, Fraction, Floor, Sine, Cosine, Smooth step, Step, Dot product, Length, Normalize, Remap, Split, Combine |
| `grafo.bloco.*` (Noise, Surface, UV) | Ruído, Aleatório, Fresnel (borda), Ler textura, Repetir e deslocar, Rolar com o tempo | Noise, Random, Fresnel (edge), Sample texture, Tile and offset, Scroll over time |
| `grafo.saida` | Saída | Output |
| `grafo.saida.*` | Cor base, Brilho emitido, Metal, Lisura, Transparência, Deslocamento | Base color, Emission, Metal, Smoothness, Transparency, Displacement |
| `grafo.opcao.*` | Sem luz, Transparente, Dois lados, Sem sombra | Unlit, Transparent, Two sides, No shadow |

---

## 4. U3 Performance (profiler)

Bottom panel tab `GAUGE` "Performance". **Collects only while the game plays and this tab is open**: closed tab or
stopped game = zero cost. When the game stops, the last 10 s stay on screen, frozen.

```
 Performance ×
┌────────────────────────────────────────────────────────────────────────────────────────┐
│ [Time | Memory | Drawing]   Frame 1284 · 21.4 ms · 47 fps   ‹ Spike  Spike ›  [❄ Live] ⋯│ toolbar 32
├────────────────────────────────────────────────────────────────────────────────────────┤
│ ▲    ▲                                         ▲                                       │ spike marks
│ █▆▅▅▆█▅▅▅▆▅▅▅▆▅▅▅▅▅▆▅▅▅▅▅▅▅▅▅▅▅▅▅▅▅▅▅▅▅▅▅▅▅▅▅▅█▅▅▅▅▅▅▅▅▅▅▅▅▅▅▅│▅▅▅▅▅▅▅▅▅▅▅▅▅▅  30 fps│ chart 112
│ ─────────────────────────────────────────────────────────────────────────────── 60 fps │
├───────────────────────────┬────────────────────────────────────────────────────────────┤
│ ■ Scripts        6.1 ms ☑ │ PART              TIME     %    CALLS                      │
│ ■ Physics        3.0 ms ☑ │ ▾ Scripts        9.8 ms   46%                              │
│ ■ Drawing        5.2 ms ☑ │     enemy.rhai   7.2 ms   34%   240                        │
│ ■ Screens        1.1 ms ☑ │     player.rhai  2.6 ms   12%    1                         │
│ ■ Sound          0.3 ms ☑ │   Drawing        6.1 ms   28%                              │
│ ■ Animation      0.9 ms ☑ │   ...                                                      │
│ ■ Other          0.4 ms ☑ │                                                            │
└───────────────────────────┴────────────────────────────────────────────────────────────┘
```

### 4.1 Toolbar (32, `BG_PANEL`)
- `Segmented`: **Time | Memory | Drawing**.
- Frame summary, 12 mono: "Frame 1284 · 21.4 ms · 47 fps". The ms turn `WARNING` when above the goal.
- Ghost `sm` "‹ Spike" / "Spike ›" (keys **[** and **]**): jump to the previous / next frame above the goal.
- **Live:** while the chart follows the game, a `Switch`-like ghost button "Live" is on; clicking a frame turns it
  off (the chart stops moving, the game keeps running); clicking "Live" again resumes.
- `DOTS_THREE` menu: Goal (30 fps / 60 fps, default 60, saved in the project), Clear.

### 4.2 Time
| Part | Size and token |
|---|---|
| Chart | full width × 112, `BG_APP`. One stacked bar per frame (3 px + 1 gap; as many frames as fit, up to 600), bottom to top in the legend order, part colors below |
| Goal lines | dashed 1 px `BORDER_STRONG` at 16.7 ms ("60 fps") and 33.3 ms ("30 fps"), labels 11 `TEXT_MUTED` at the right end. Scale: the highest bar of the last 10 s, at least 40 ms; it changes at most once per second |
| Spike | frame above the goal: `TRIANGLE` 8 in `WARNING` above the bar |
| Hover a bar | `BG_HOVER` column + tooltip: "Frame 1284 · 21.4 ms" and the 3 biggest parts |
| Selected frame | 1 px `TEXT_PRIMARY` vertical line over the bar; the table below shows that frame |
| Legend (left, 260) | row 24: 10 × 10 swatch radius 2 + name 13 + average ms 12 mono (last second) + `Checkbox` to hide that part in the chart |
| Table (right) | columns Part · Time (ms) · % · Calls; row 22, mono for numbers; sort by any column. **Scripts expands per file**, then per function (`on_update`, `on_tap`…) |
| Heavy part | time in `WARNING` when a single part takes more than half the goal (8.3 ms at 60 fps) |

Part colors (new tokens `color::chart`, categorical, only in charts; contrast on `BG_SIDEBAR`):

| Part | Token | Color | Contrast |
|---|---|---|---|
| Scripts | `CHART_SCRIPTS` | #60A5FA | 7.1:1 |
| Physics | `CHART_PHYSICS` | #4ADE80 | 10.3:1 |
| Drawing (render) | `CHART_RENDER` | #C084FC | 6.8:1 |
| Screens (UI) | `CHART_UI` | #F472B6 | 6.8:1 |
| Sound | `CHART_AUDIO` | #22D3EE | 9.9:1 |
| Animation | `CHART_ANIMATION` | #FB923C | 7.9:1 |
| Other | `CHART_OTHER` | #6B7280 | 3.7:1 |

The spike mark uses `WARNING` and always sits **above** the bar, so it is not confused with Animation.

### 4.3 Memory
- Row of big numbers (20 semibold mono + label 11 `TEXT_MUTED`): Total, Images, Models, Sounds, Scripts, Other (MB).
- Line chart of the total, same width × 80, 1.5 px `TEXT_SECONDARY`, sampled twice per second.
- "Biggest files": top 10 images and models, row 22: name + size mono; click selects the file in Files.

### 4.4 Drawing
- Big numbers: Draw calls, Triangles, Objects drawn, Lights with shadow.
- Line chart of draw calls (as in Memory).
- A phone hint per number when above the limit André sets: `WARNING` 14 + 12 text, e.g. "Many draw calls for a
  phone. Group objects with the same material." (the limits and texts come from André and Lara).

### 4.5 LIGHTWEIGHT
- 600-frame ring buffer (≈10 s at 60 fps), memory sampled twice per second.
- The chart redraws at most **10 times per second** while live, not every game frame.
- André measures and cites the cost of collecting (with the tab open and closed) in the commit.

### 4.6 New texts (proposal for Lara)
| Key | PT | EN |
|---|---|---|
| `desempenho.aba` | Desempenho | Performance |
| `desempenho.tempo` | Tempo | Time |
| `desempenho.memoria` | Memória | Memory |
| `desempenho.desenho` | Desenho | Drawing |
| `desempenho.quadro` | Quadro {n} · {ms} ms · {fps} fps | Frame {n} · {ms} ms · {fps} fps |
| `desempenho.pico_anterior` | Pico anterior ([) | Previous spike ([) |
| `desempenho.proximo_pico` | Próximo pico (]) | Next spike (]) |
| `desempenho.ao_vivo` | Ao vivo | Live |
| `desempenho.meta` | Meta | Goal |
| `desempenho.limpar` | Limpar | Clear |
| `desempenho.vazio` | Aperte Jogar para medir o jogo. | Press Play to measure the game. |
| `desempenho.parte` | Parte | Part |
| `desempenho.chamadas` | Chamadas | Calls |
| `desempenho.parte.*` | Scripts, Física, Desenho, Telas, Som, Animação, Outros | Scripts, Physics, Drawing, Screens, Sound, Animation, Other |
| `desempenho.mem.*` | Total, Imagens, Modelos, Sons, Scripts, Outros | Total, Images, Models, Sounds, Scripts, Other |
| `desempenho.maiores` | Maiores arquivos | Biggest files |
| `desempenho.desenhos` | Chamadas de desenho | Draw calls |
| `desempenho.triangulos` | Triângulos | Triangles |
| `desempenho.objetos` | Objetos desenhados | Objects drawn |
| `desempenho.luzes_sombra` | Luzes com sombra | Lights with shadow |

Empty state (tab open, game never played): `EmptyState` with `GAUGE`, `desempenho.vazio` and a ghost `PLAY`
"Play" button (not primary: the screen's primary stays Play in the toolbar).

---

## 5. U4 Pause points (script debugger)

The glossary avoids "debug mode". On screen the piece is called **pause point** (ponto de pausa): the game pauses
at that line of the script.

### 5.1 In the Code tab

```
 player.rhai ×
┌──────────────────────────────────────────────────────────────────────────────┐
│ ❚❚ Paused in on_update · line 12       ▶   ↷   ↘   ↖   ■                     │ bar 32 (only while paused)
├──────────────────────────────────────────────────────────────────────────────┤
│     10   let speed = 4.0;                                                    │
│  ●  11   if grounded {                                                       │
│  ➜  12       move_by(speed * dt, 0.0, 0.0);      ← line in WARNING 8%       │
│  ○  13   }                                       ← turned-off point          │
└──────────────────────────────────────────────────────────────────────────────┘
```

| Part | Size and token |
|---|---|
| Margin | new 16 column to the left of the line numbers, `BG_APP` |
| Margin hover | `CIRCLE` 10 in `DANGER` at 35% on the line under the mouse |
| Pause point | filled circle 10 `DANGER` (5.7:1). Click or **F9** on the cursor line adds / removes |
| Turned off | ring 1.5 `DANGER` (from the list in §5.3 or ⌘ click) |
| Line with no code | ring 1.5 `TEXT_DISABLED` + tooltip "This line has no code. The game doesn't stop here." |
| Paused line | full line in `WARNING` 8% + `ARROW_RIGHT` 12 `WARNING` in the margin (over the circle). Comments on that line use `TEXT_SECONDARY` (contrast stays above 4.5:1) |
| A line further up the call path (§5.3) | `WARNING` 4%, no arrow |
| Pause bar | 32, `BG_PANEL`, only while paused: `PAUSE` 14 `WARNING` + "Paused in **on_update** · line 12" 12. Right: icon buttons 28 with tooltip + `Kbd`: `PLAY` Continue (F5), `ARROW_ARC_RIGHT` Next line (F10), `ARROW_ELBOW_DOWN_RIGHT` Go into function (F11), `ARROW_LINE_UP` Finish function (⇧F11), `STOP` in `DANGER` Stop game (⇧F5) |

When the game pauses at a point: the Code tab with that file comes to the front at the line, and the bottom panel
switches to the **Pause** tab. The function keys may need fn on the Mac; every action is also in the palette (⌘K).

### 5.2 Elsewhere while paused
- **Toolbar:** the play group shows Pause pressed, as in a normal pause. Play/Resume = Continue.
- **Status bar:** `PAUSE` `WARNING` + "Paused in the script" (click → goes to the line).
- **Game tab:** pill at the top center, `BG_ELEVATED` 90%, 12: "Paused in player.rhai, line 12 · Continue (F5)".
- The game is frozen (no game time passes) and the editor is idle: zero CPU while paused.

### 5.3 "Pause" tab (bottom panel)
Bottom panel tab `PAUSE` "Pause". Opens by itself when the game pauses at a point; also from the palette.

```
 Pause ×
┌──────────────────────────────────────────┬────────────────────────┬──────────────────────────┐
│ VALUES                                   │ CALL PATH              │ PAUSE POINTS      ⋯      │
│ ▾ In this part                           │ ▸ on_update  :12       │ ☑ player.rhai:11         │
│     speed         4.0          number    │   tick       :40       │ ☑ player.rhai:12         │
│   • hits          3            number    │                        │ ☐ enemy.rhai:8           │
│ ▾ Object                                 │                        │                          │
│     name          "player"     text      │                        │ ☑ Pause on error         │
│   ▸ position      [2.0, 0, 4]  vector    │                        │                          │
│ ▸ Script                                 │                        │                          │
└──────────────────────────────────────────┴────────────────────────┴──────────────────────────┘
```

| Part | Size and token |
|---|---|
| Columns | Values (fills the rest, at least 320) · Call path (240) · Pause points (260); dividers 1 `BORDER_SUBTLE` |
| Headers | 11 semibold all caps `TEXT_MUTED`, 28 tall |
| Values | rows 22: caret for lists and maps; name 12 mono `TEXT_PRIMARY`; value 12 mono in the syntax color (number `NUMBER`, text `STRING`, yes/no `KEYWORD`); type 11 `TEXT_MUTED` on the right. Groups: "In this part" (local), "Object" (the script's object: name, position, tags), "Script" (variables of the whole script) |
| Changed since the last step | 6 dot in `ACCENT` before the name; tooltip "Changed in the last step" |
| Long value | ends with "…"; tooltip and right click "Copy value" |
| Call path | rows 22: function 12 `TEXT_PRIMARY` + ":12" mono `TEXT_MUTED`; the top one selected (`BG_SELECTED`). Clicking another shows its values and its line (§5.1) |
| Pause points | rows 24: `Checkbox` (on/off) + "player.rhai:12" 12 mono + function 11 `TEXT_MUTED`; × on hover; click opens the line. `DOTS_THREE` menu: Turn all off, Delete all |
| Pause on error | `Checkbox` at the end of the list: a script error pauses at its line instead of only going to the Console. Default: off |
| Not paused | Values and Call path show `EmptyState`: `PAUSE`, "The game is not paused. Click the margin of a script to add a pause point." |

- Editing values while paused: v2 (Caio's call).
- Editing the script while paused: it saves; the new code runs on Continue (hot script, [REAL_TIME.md](REAL_TIME.md)).
  Pause points move with the lines when the person types above them.
- The AI also sees and sets pause points through MCP (Caio); the screen is the same.

### 5.4 New texts (proposal for Lara)
| Key | PT | EN |
|---|---|---|
| `pausa.aba` | Pausa | Pause |
| `pausa.ponto` | Ponto de pausa | Pause point |
| `pausa.margem.dica` | Clique para pausar o jogo nesta linha (F9) | Click to pause the game at this line (F9) |
| `pausa.sem_codigo` | Esta linha não tem código. O jogo não para aqui. | This line has no code. The game doesn't stop here. |
| `pausa.pausado_em` | Pausado em {funcao} · linha {linha} | Paused in {funcao} · line {linha} |
| `pausa.continuar` | Continuar (F5) | Continue (F5) |
| `pausa.proxima_linha` | Próxima linha (F10) | Next line (F10) |
| `pausa.entrar` | Entrar na função (F11) | Go into function (F11) |
| `pausa.sair` | Terminar a função (⇧F11) | Finish function (⇧F11) |
| `pausa.parar` | Parar o jogo (⇧F5) | Stop game (⇧F5) |
| `pausa.status` | Pausado no script | Paused in the script |
| `pausa.jogo` | Pausado em {arquivo}, linha {linha} · Continuar (F5) | Paused in {arquivo}, line {linha} · Continue (F5) |
| `pausa.valores` | Valores | Values |
| `pausa.neste_trecho` | Neste trecho | In this part |
| `pausa.objeto` | Objeto | Object |
| `pausa.script` | Script | Script |
| `pausa.mudou` | Mudou no último passo | Changed in the last step |
| `pausa.copiar_valor` | Copiar valor | Copy value |
| `pausa.caminho` | Caminho das chamadas | Call path |
| `pausa.pontos` | Pontos de pausa | Pause points |
| `pausa.desligar_todos` | Desligar todos | Turn all off |
| `pausa.apagar_todos` | Apagar todos | Delete all |
| `pausa.no_erro` | Pausar quando der erro | Pause on error |
| `pausa.vazio` | O jogo não está pausado. Clique na margem de um script para criar um ponto de pausa. | The game is not paused. Click the margin of a script to add a pause point. |
| `pausa.tipo.*` | número, texto, sim/não, lista, mapa, vetor, objeto | number, text, yes/no, list, map, vector, object |

---

## 6. How to check
For each screen, window-free photos (`FORJA_FOTOS`) before the final commit, and I review them:
- U1: Hierarchy with a copy, a nested copy, an added object and a missing file; Inspector of a copy with changes;
  template mode.
- U2: graph with 4 states, a selected transition, the warning wire, an empty state and a new
  animator; a 1D and a 2D blend tree;
  a live state (photo during `run`).
- U6: graph with 6 blocks, an unused node, an error, a wire being dragged (compatible pins), the empty graph and the
  "Add block" popover.
- U3: Time with spikes and the Scripts table open; Memory; Drawing with a phone hint.
- U4: Code tab paused (bar, line, points on and off) and the Pause tab paused and not paused.
