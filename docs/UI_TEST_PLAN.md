# Editor UI test plan (Brasa)

Version 1, 16/12/2026. Owner: Thaís (QA). Based on `DESIGN_SYSTEM.md` v1 and `UI_PLAN.md` v1.
Read only, no changes: `crates/forja_editor/src` (main.rs, doc.rs, theme.rs, view.rs, inspector.rs).

How to use: each item is a box to tick in the PR. **[A]** = covered by the automated script
(`FORJA_EDITOR_TEST`), **[M]** = manual, **[F]** = regression photo.
Default setup: macOS, 1440×900 window, 1× and 2× scale (Retina), mouse and trackpad, ABNT2 and US
keyboards.

---

## 1. AA contrast of the tokens (§2.1)

WCAG 2.x formula (sRGB relative luminance). Colors with transparency were blended over
`bg.panel` (or `bg.sidebar` where noted). Limits: **text 4.5:1**, large text (≥ 18.66 px
semibold) 3:1, **control outlines and focus 3:1** (WCAG 1.4.11). Anyone can redo the math from
this table (the values are reproducible).

### 1.1 Text on backgrounds

| text \ background | bg.app | bg.sidebar | bg.panel | bg.elevated | bg.input | hover (panel) | active (panel) | selected (panel) | accent.muted (panel) | selected (sidebar) |
|---|---|---|---|---|---|---|---|---|---|---|
| `text.primary` | 15.51 | 14.90 | 14.36 | 13.35 | 13.92 | 13.02 | 11.92 | 11.63 | 11.20 | 12.20 |
| `text.secondary` | 7.68 | 7.38 | 7.11 | 6.61 | 6.89 | 6.45 | 5.91 | 5.76 | 5.55 | 6.05 |
| `text.muted` | **3.81** | **3.66** | **3.53** | **3.28** | **3.42** | **3.20** | **2.93** | **2.86** | **2.75** | **3.00** |
| `text.disabled` | 2.27 | 2.18 | 2.10 | 1.95 | 2.03 | 1.90 | 1.74 | 1.70 | 1.64 | 1.78 |
| `accent` | 7.40 | 7.11 | 6.85 | 6.37 | 6.64 | 6.21 | 5.69 | 5.55 | 5.34 | 5.82 |
| `accent.hover` | 8.52 | 8.19 | 7.89 | 7.34 | 7.65 | 7.16 | 6.55 | 6.39 | 6.16 | 6.71 |
| `success` | 7.70 | 7.40 | 7.13 | 6.63 | 6.91 | 6.46 | 5.92 | 5.77 | 5.56 | 6.06 |
| `warning` | 9.16 | 8.80 | 8.48 | 7.89 | 8.22 | 7.69 | 7.04 | 6.87 | 6.62 | 7.21 |
| `danger` | 5.77 | 5.54 | 5.34 | 4.96 | 5.18 | 4.84 | **4.43** | **4.33** | **4.17** | 4.54 |
| `info` | 6.92 | 6.65 | 6.41 | 5.95 | 6.21 | 5.81 | 5.32 | 5.19 | 5.00 | 5.45 |
| `ai` | 7.05 | 6.77 | 6.52 | 6.06 | 6.32 | 5.92 | 5.42 | 5.28 | 5.09 | 5.55 |

**§2.1 requirement met:** `text.primary` (14.36) and `text.secondary` (7.11) pass easily on `bg.panel`, and on every other background too.

### 1.2 Text on solid color (buttons, badges)

| Pair | Ratio | Result |
|---|---|---|
| `on.accent` on `accent` | 7.54 | pass |
| `on.accent` on `accent.hover` | 8.68 | pass |
| `text.primary` on `accent` | **2.10** | fail: the primary button must use `on.accent` |
| `text.primary` on `danger` (Delete/Stop button) | **2.69** | fail |
| `text.primary` on `success` (Play button) | **2.01** | fail |
| `text.primary` on `info` | **2.24** | fail |
| dark text `#140A04` on `danger` / `success` / `info` | 5.88 / 7.84 / 7.05 | pass |

### 1.3 Outlines, focus and code

| Pair | Ratio | Result (minimum 3:1) |
|---|---|---|
| `border.subtle` on panel | 1.16 | decorative divider: exempt |
| `border.default` on `bg.input` | **1.28** | fail: the text field does not stand out from the panel |
| `border.strong` (hover) on `bg.input` | **1.58** | fail |
| `focus.ring` (accent at 60%) on app / panel / input / elevated | 3.31 / 3.22 / 3.17 / 3.13 | pass, barely |
| `focus.ring` on a selected row (`bg.selected`) | **2.92** | fail |
| `focus.ring` on the primary button (orange on orange) | **1.00** | fail: the focus is invisible |
| Syntax: comment `#5C6370` on app / panel | **3.17 / 2.94** | fail |
| Syntax: keyword, function, string, number, type, operator | 7.1 to 13.9 | pass |
| X / Y / Z axes on `bg.app` | 5.77 / 7.70 / 6.92 | pass |

### 1.4 What fails and suggestions

> **Decided by Rodrigo (DESIGN_SYSTEM 1.1):** all accepted. `text.muted #82868F`, comment
> `#7A818E`, `on.danger/on.success/on.info #140A04`, `border.input #666970` on fields and controls
> (`border.default` stays decorative, `border.strong #82858D` on hover), `focus.ring` at 100%, 2 px,
> 2 px away. The test now checks that the code uses these tokens (§6).

| # | Problem | Suggestion | Effect |
|---|---|---|---|
| C1 | `text.muted` 3.53 on panel. It is used for hints and placeholders, which count as text. | `#82868F` (4.87 panel, 4.52 elevated, 4.72 input) or `#90949D` (passes everywhere, selection included, but gets close to `secondary`) | Line numbers can stay `muted` (they are decorative) |
| C2 | Light text on `danger`/`success`/`info` | Create `on.danger`, `on.success` and `on.info` = `#140A04`; or use an outlined "danger" button (`danger` text on `bg.panel`, 5.34) | Avoids an unreadable Play/Delete button |
| C3 | Fields with no visible outline (1.28) | Field outline in `#666970` (3.13 on input) **or** accept it like Cursor does and make sure every field has a visible label next to it | 1.4.11 is AA |
| C4 | Focus invisible on the accent and weak on the selection | Ring at 100% accent (5.55 on the selection) with a 2 px gap (outer ring); on the primary button, a 1 px `text.primary` ring inside + accent outside | Keyboard first (§1.4) depends on it |
| C5 | `danger` on selection 4.17 to 4.43 | Error inside a selected row: use an icon + `text.primary`, or `danger` `#F66262` | Rare case (a selected object with an error) |
| C6 | Code comment 2.94 | `#7A818E` (4.53 on panel) | Thin italics read worse, so raising it is worth it |
| C7 | `text.disabled` 2.10 | WCAG exempts disabled controls. Keep it, but **every disabled control needs a tooltip that says why** | Checklist item §2 |

Recheck required when: any hex in §2.1 changes, the light theme is created (phase 2), or the
hover/active/selected opacity changes.

---

## 2. Checklist per component (`--galeria` gallery)

### 2.1 Rules for every control

For each component, the gallery shows one row per state. Tick all of them:

| State | What to check |
|---|---|
| Normal | colors only from `ds::tokens`; height `md 28` (or sm 24 / lg 32); radius from the token; 13 px Inter text |
| Hover | changes in ≤ 120 ms (0 ms with "Reduce motion"); hand cursor on clickable items; tooltip after ~500 ms when there is one |
| Active (pressed) | `bg.active`; does not "jump" in size; the action fires on release, and dragging out cancels |
| Focus (keyboard) | reached with Tab/⇧Tab in visual order; visible ring (see C4); Enter/Space activates; Esc closes/cancels |
| Disabled | `text.disabled`; does not react to hover or click; tooltip explains why; does not take focus |
| Error | `danger` outline/highlight + `InlineError` with text that says how to fix it; the error goes away once fixed |

Also for all of them: [M] long text (an 80-character name, accents "ação, pôr, ü"), [M] nothing is
cut off at 1×, 2× and the minimum window size, [F] a photo of each state in the gallery.

### 2.2 Per component

**Actions**
- `Button` primary/secondary/ghost/danger × sm/md/lg: `on.accent` text on primary (C2); with an icon on the left; shortcut on the right in `Kbd`; only 1 primary per area.
- `IconButton`: tooltip required (no visible text); clickable area ≥ 24 px even with a 14 px icon.
- `SplitButton` ("Build app ▾"): a click on the main part ≠ a click on the arrow; the menu opens from the keyboard (↓); the last target used is remembered.
- `Segmented` (W/E/R): exactly 1 active; W/E/R on the keyboard change the selection; ←/→ arrows when focused.

**Fields**
- `TextInput`: placeholder in `muted` (C1); selects all when focused with Tab; ⌘A/⌘C/⌘V/⌘Z inside the field do **not** trigger editor actions; Enter confirms and Esc reverts.
- `SearchInput`: the clear button only shows when there is text; Esc clears, then leaves; search ignores accents (typing "camera" finds "Câmera").
- `NumberField`: dragging changes the value (⇧ = fine, ⌥ = coarse); typing "1,5" and "1.5" both give 1.5; invalid text shows an error and goes back to the previous value; accepts expressions? (to decide); min/max limits respected; a whole drag becomes **1** undo step.
- `Vec3Field`: X/Y/Z labels in axis colors; Tab goes X→Y→Z; pasting "1, 2, 3" fills all three (nice to have).
- `Select`: opens with Space/↓; typing a letter jumps to the option; closes with Esc without changing.
- `Checkbox` / `Switch`: Space toggles; clickable label; mixed state (multi-selection, phase 2).
- `Slider`: ←/→ change one step; numeric value visible; dragging past the end stops at the limit.
- `ColorField`: accepts `#rrggbb` and `#rrggbbaa` (same as the core validation); checkerboard swatch when there is alpha; invalid color = error.
- `AssetPicker`: lists only files of the right type; a file gone from disk shows as an error (`missing_file` from the validator); clearing goes back to "none".

**Navigation**
- `ActivityBar`: active item with an indicator; clicking the active item again collapses the bar (like ⌘B); count `Badge`.
- `Tabs`: "unsaved" dot; × shows on hover and on the active tab; closing a dirty tab asks (Save / Discard / Cancel); middle click closes; many tabs = scrolling, never overlapping.
- `Breadcrumb`: every part clickable; truncates in the middle with "…".
- `TreeRow`: 12 px indent per level; the arrow expands/collapses (←/→ on the keyboard); inline rename (F2/Enter, Esc cancels, duplicate name = error); dragging shows the drop line (before/inside/after); does not let an object drop inside its own child (cycle, `parent_cycle`).

**Structure**
- `PanelHeader`: title in `title`; actions always show (not only on hover) if they are the only way to reach them.
- `Section`: collapsing remembers the state per component; menu (remove, reset, copy/paste).
- `Splitter`: resize cursor; minimum/maximum limit; double click goes back to the default; size saved in the preferences.
- `Card`, `EmptyState`: an empty state always has an action ("Create object", "Open project").

**Overlays**
- `Menu`/`ContextMenu`: shortcuts aligned right and **the same** as in §5; ↑/↓/Enter/Esc; disabled items with a reason; does not go off screen near the edge.
- `Tooltip`: does not cover its own control; goes away on click; shows `Kbd`.
- `Dialog`: focus trapped inside; Esc = cancel; Enter = main action; a destructive action is **not** the Enter default.
- `CommandPalette`: see screen §3.10.
- `Toast`: goes away on its own (~4 s) except errors; at most 3 stacked; does not cover the Play button; "Undo" action when it makes sense.

**Feedback**
- `Badge`, `Chip`/`Tag`, `Kbd`: contrast (`primary` or `on.*` text); "99+" above 99.
- `Spinner`, `ProgressBar`: with "Reduce motion" they become the text "Loading…"; indeterminate progress when there is no percentage.
- `StatusItem`: a click goes to the right panel (⚠ 2 → Problems).
- `InlineError`: the text says what happened and how to fix it (voice §6).

---

## 3. Checklist per screen

### 3.1 Start screen
- [A][F] opens with no project; recent projects as cards; a recent project gone from disk shows disabled with "Remove from list".
- [M] "Create game": an empty name or an invalid package id shows an error with an example (`com.estudio.jogo`, same rule as `api::create`); a folder that already has a project = clear error.
- [M] "Open project": a folder without `forja.json` = clear error; opening by dragging the folder onto the window (nice to have).

### 3.2 Toolbar and status bar
- [A][F] project name, scene, undo/redo (disabled when there is nothing to undo), Play/Pause/Stop, Build app, AI, preferences.
- [M] Play turns into Stop and the rest of editing is locked (today `edit` ignores input in play mode: check for a visible notice).
- [A] status bar: mode, scene, object count, ⚠ problems, AI connected/disconnected, fps. For photos, fps is hidden (see §5).

### 3.3 Scene (viewport)
- [A][F] grid, axis gizmo in axis colors, orientation gizmo; W/E/R switch the tool.
- [M] click selects; clicking empty space clears; F focuses the selection; dragging the gizmo makes **1** undo step.
- [M] an object the AI changed flashes (2.5 s flash in `doc.rs`) and shows in the AI panel.

### 3.4 Hierarchy
- [A] create, duplicate (⌘D copies children: already tested in the selftest), delete (⌫ takes the children), rename (F2).
- [M] drag to change the parent and reorder; undo restores the order; multi-selection ⇧/⌘.
- [M] search with highlight; show/hide; context menu with every item and shortcut.
- [M] scene with 1,500 objects: smooth scrolling (the runtime performance target is 1,500 objects).

### 3.5 Inspector
- [A][F] an object with every component (mesh, collider, rigidbody, script, light, camera, audio, particles, text, button, bar).
- [M] each field in the 6 states; an invalid value shows the validator error (`bad_scale`, `bad_color`, `missing_file`…) next to the field, not only in the console.
- [M] remove component, reset, copy/paste values; undo for each one.

### 3.6 Code
- [A][F] script open with highlighting; [A][F] a script with an error shows an underline on the line and the Rhai message with line and column.
- [M] several tabs, unsaved dot, ⌘S saves only the active tab, closing with changes asks.
- [M] find/replace, go to line, autocomplete with the `script.md` API.
- [M] the AI changes an open script **without** local changes → reloads on its own; **with** local changes → does not overwrite and warns (today `doc.rs` only reloads if `text == saved`: check the warning).

### 3.7 AI panel (⌘L)
- [A][F] MCP connection status; ready-made commands to copy; timeline of AI changes.
- [A] "undo" on an AI change restores the disk (current selftest, step 7).
- [M] "view" goes to the object/file; AI disconnected = empty state with instructions.

### 3.8 Console and Problems
- [A][F] colors per level (`tint`: Info, AI, Ok, Warning, Error) with the contrast from §1.
- [M] clicking a problem selects the object; filter by level; the 500-line limit does not freeze.

### 3.9 Build (bottom panel tab)
- [M] pick a target, progress, live log, "Open folder", error with a suggested fix; cancel the build.
- [M] machine without Android SDK/Xcode: diagnostic checklist, without freezing the editor.

### 3.10 Command palette (⌘K)
- [A][F] opens focused; fuzzy search ("ply" finds "Play"); ↑/↓/Enter/Esc; shows each command's shortcut.
- [A] **every** registered command shows up (compare the central registry with the table in §5: automated test).
- [M] opens objects, files and scenes; a disabled command shows with a reason.

### 3.11 Preferences (⌘,) and shortcut list (⌘⇧/)
- [M] "Reduce motion" stops animations at once; panel sizes remembered between launches (close and reopen the app).
- [M] a corrupted preferences file on disk → back to defaults without freezing (today `recent.json` already does this; check the new file).
- [A][F] the shortcut list shows the whole table from §5.

### 3.12 Dialogs and toasts
- [F] confirm delete, close a dirty tab, quit with unsaved changes (⌘Q).

---

## 4. Shortcuts (§5)

Test each one in 4 contexts: **(a)** focus on the scene, **(b)** focus on a text field, **(c)** code
tab, **(d)** playing. Tick the expected result:

| Action | Shortcut | (a) scene | (b) field | (c) code | (d) playing |
|---|---|---|---|---|---|
| Palette | ⌘K | opens | opens | opens | opens |
| Play/stop | ⌘P | plays | plays | plays | stops |
| Pause | ⌘⇧P | — | — | — | pauses (must **not** stop the game, see R1) |
| Save | ⌘S | saves scene | saves | saves file | ignored |
| Undo/redo | ⌘Z / ⇧⌘Z | scene | **field text** | **code text** | ignored |
| Duplicate / delete | ⌘D / ⌫ | object | does **not** delete the object | **no** | ignored |
| Rename | F2 / Enter | renames | — | — | — |
| Focus | F | focuses | types "f" | types "f" | — |
| Move/rotate/scale | W/E/R | switches | types | types | — |
| Sidebar/panel/AI | ⌘B / ⌘J / ⌘L | toggles | toggles | toggles | toggles |
| Close/next tab | ⌘W / ⌃Tab | tab | tab | tab | tab (does **not** close the window) |
| Find/replace | ⌘F / ⌥⌘F | search in the hierarchy? (to define) | — | search in the file | — |
| Preferences | ⌘, | opens | opens | opens | opens |
| Shortcuts | ⌘⇧/ | opens | opens | opens | opens |

**Decided (DESIGN_SYSTEM 1.1):** exact modifiers, with ⇧/⌥ tested first; ⌘⇧/ also accepts
`Key::Questionmark`; ⌘F outside code focuses the search of the active panel; ⌫ deletes without
asking and shows the toast "Deleted · Undo".

Extra tests:
- [A] **Order of modifier checks.** In egui, `consume_key(⌘, P)` also accepts ⌘⇧P, because Shift and Alt that are not in the pattern are ignored. The current code already handles this for ⌘Z/⇧⌘Z by testing the Shift one first. The same applies to ⌘P/⌘⇧P and ⌘F/⌥⌘F. Automated test: send ⌘⇧P and check that the game **pauses and does not stop**.
- [M] **ABNT2 keyboard:** on ABNT2, ⌘⇧/ is the `;/` key with Shift, which produces "?". Check that the list opens; if not, also accept `Key::Questionmark`.
- [M] System shortcuts must not be swallowed: ⌘Q, ⌘H, ⌘M, ⌘` (switch window).
- [M] Today ⌫ outside a field deletes the object **without asking**. With undo, that is fine; check that it shows a toast with "Undo".
- [A] The shortcut text in menus, tooltips, the palette and the list comes from **the same** source as the code that handles the key (avoids "the menu says ⌘L, the key is another one").

---

## 5. Automated script with photos: proposal for `FORJA_EDITOR_TEST`

### 5.1 How it is today (`main.rs:532-559`)
- 13 steps fired by **wall-clock time** (`steps = [3.0, 4.0, …]` seconds), 4 photos (`1-cena`, `2-ia`, `3-jogando`, `4-fim`) and `TESTE OK` at the end.
- It edits the **real project** that is open (writes `scenes/main.scene.json`): if the test dies halfway, the project stays changed.
- It calls the CLI synchronously inside `Update` (step 5), which freezes the frame.
- Known problem: "undo the AI" fails in 1 out of 6 runs.
  - **Hypothesis, not yet confirmed:** before step 7, a silent edit (`edit_quiet`) or the disk read every 330 ms leaves a pending `base`. Then `step(true)` first commits that `base` and undoes it, instead of the AI change.
  - Either way, the fixed timing is fragile: it depends on the speed of the machine.

### 5.2 Proposal (approved by Rodrigo)

Decided: baseline photos in `/Users/thiago/OpenBot/Shared/forja/fotos-base`; comparison with the
`image` 0.25 crate (already in Cargo.lock) in a `forja_editor` binary/test; no CI for now, it runs
locally with Thaís. It starts after Fernanda's F0 lands on main.
1. **Steps by condition, not by clock.** Replace the list of times with a list of steps:
   `Do(action)`, `Wait(condition, max_time)`, `Settle(n_frames)`, `Shot(name)`, `Check(condition, message)`.
   Example: "AI edited" → `Wait(|ed| has "torre" && doc.base.is_none(), 5 s)` → `Do(undo)`.
   Going over the max time = failure with a clear message, never an endless wait.
2. **Throwaway project.** The script copies `test_scenes/basic` to a temporary folder and opens the copy. The repository is never changed.
3. **Stable photo:**
   - fixed 1440×900 window and forced scale (one run at 1×, another optional one at 2×);
   - embedded fonts (the current `theme.rs` reads `/System/Library/Fonts/SFNS.ttf`, which changes the photo from machine to machine; F0.2 already fixes this);
   - "Reduce motion" on and a text cursor that does not blink;
   - fps, clock and timings hidden or replaced with "--";
   - fixed seed and the mouse parked outside the window;
   - `Settle(3)` frames before each photo.
4. **Suites by variable:** `FORJA_EDITOR_TEST=<folder>` + `FORJA_EDITOR_SUITE=fluxo|telas|galeria|tudo` (default `tudo`).
   - `fluxo`: the current script (edit, undo, duplicate, AI, play), now by condition.
   - `telas`: one photo per screen and state:
     `01-inicio`, `02-inicio-criar-erro`, `03-cena`, `04-cena-selecao`, `05-hierarquia-menu`, `06-hierarquia-renomear`, `07-inspetor-completo`, `08-inspetor-erro`, `09-codigo`, `10-codigo-erro`, `11-ia`, `12-console`, `13-problemas`, `14-build`, `15-preferencias`, `16-paleta`, `17-atalhos`, `18-dialogo-excluir`, `19-toast`, `20-jogando`, `21-paineis-recolhidos`, `22-janela-minima`.
   - `galeria`: `--galeria` with a parameter to **force the state** (hover, focus, active, disabled, error) without depending on the mouse. One photo per group in §3 of the design system, for example `g-acoes.png`, `g-campos.png`, `g-navegacao.png`, `g-estrutura.png`, `g-sobreposicao.png` and `g-feedback.png`. Each photo is a component × state grid.
   - Shortcuts: a step that sends the keys from §4 as keyboard events and checks the effect (includes the ⌘⇧P case).
   - At the end, `manifest.json` with the name, screen, size and hash of each photo, and `TESTE OK`.
5. **Compare before/after** (Thaís, on every visual PR):
   - Run the suite on `main` to make the baseline, and on the PR branch to make the new result.
   - Pixel comparison with tolerance: a difference of up to 2 per channel is ignored, and the photo fails if more than 0.1% of the pixels change.
   - Writes `diff-<name>.png` with the changes in magenta and a `RELATORIO.md` with the list "same / changed / new / gone", which goes in the PR comment.
   - Tool: a small test binary in the workspace using the `image` crate (0.25, which **is already in Cargo.lock** through Bevy). No new dependency, but I will confirm with Rodrigo first.
   - Intentional visual change: the PR updates the baseline and the report shows before and after.
6. **Where to keep the baseline:** option A, `tests/shots/` in git (about 30 PNGs of 200 to 400 KB, around 10 MB, growing with each update); option B, `/Users/thiago/OpenBot/Shared/forja/shots/<commit>/`, outside git, regenerated from `main`. I recommend **B** while the design changes a lot and **A** once it settles.
7. **Where to run:** locally, **one at a time** (several bots compiling at once freeze the Mac). On GitHub CI, the photos need GPU/Metal on the macOS runner, which is not guaranteed. At first, CI runs only `fluxo`, without comparing photos.

### 5.2.1 How to run (already built: `crates/forja_editor/src/selftest.rs`)

```sh
# 1. Build (the script uses the `forja` CLI to stand in for the AI)
cargo build -p forja_cli -p forja_editor -p forja_player
# 2. Run (one editor window at a time); photos and manifest.json go to the folder
FORJA_EDITOR_TEST=/tmp/fotos-novas target/debug/forja_editor test_scenes/basic
#    FORJA_EDITOR_SUITE=fluxo,telas,build also builds the APK (minutes)
# 3. Compare with the baseline (exits 1 if any photo changed or is gone)
cargo run -p forja_editor --example compare_photos -- /Users/thiago/OpenBot/Shared/forja/fotos-base/<commit> /tmp/fotos-novas
#    report and diff-*.png (magenta = changed) in /tmp/fotos-novas/comparacao
```

Photos today (12): `00-inicio`, `01-cena`, `02-ia`, `03-jogando`, `10-cena-sem-selecao`,
`11-cena-de-cima`, `12-jogo-parado`, `13-codigo`, `14-codigo-erro`, `15-problemas`, `16-ia`,
`17-build-ambiente` (+ `20/21-build-*` in the build suite). In 4 runs in a row, 10 come out identical
pixel for pixel; `02-ia`, `03-jogando` and `16-ia` vary by nature and only raise a warning.
Intentional visual change: run, check the report and copy the photos to a new
`fotos-base/<commit>` folder.

### 5.3 Full flow (end to end) [M], later [A]
Create game → add object → change color in the inspector → write a script → see the error → fix it →
Play → Stop → undo → Build APK. All **without a terminal**, done by someone who does not code,
timed. This is the "Done when" criterion in `UI_PLAN.md`.

---

## 6. Criteria to approve a visual PR
- [ ] `cargo check`, `cargo test`, `cargo clippy -- -D warnings`
- [ ] the `fluxo` script passes 5 times in a row (aimed at the 1-in-6 flake)
- [ ] photo report with no unexpected change
- [ ] no hex/size outside `ds::tokens` (search for `Color32::from_rgb` and loose numbers outside `ds/`)
- [ ] no loose emoji/symbol used as an icon (`⮪ ⮫ ⟲ ✨ ▶ ■`)
- [ ] §2 checklist for the components touched
