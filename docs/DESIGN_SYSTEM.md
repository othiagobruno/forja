# Brasa: Forja design system (desktop editor)

Version 1.1, 16/12/2026 (contrast reviewed with Thaís). Owner: Rodrigo (CTO). Implementation: Fernanda (Editor & UX).

Style reference: the sober look of modern editors like Cursor (almost black background,
subtle borders, high density, a single accent, AI in a side panel). **Only the visual
language.** No Cursor logo, icons, names, texts or files. Brand, accent colors,
icon and name belong to Forja.

## 1. Principles

1. **The game is the star.** The editor is neutral (grays); color only where it means something
   (accent, state, axis, error).
2. **Dense, but with room to breathe.** 28 px controls, 13 px text, spacing in multiples of 4.
3. **Only one accent.** Brasa orange for the main action, focus and selection. Never to decorate.
4. **Keyboard first.** Every action has a place in the command palette (⌘K) and, if frequent, a shortcut.
5. **Immediate feedback.** Hover in 120 ms, toasts for results, never a click without a response.
6. **Simple for people who don't code.** Texts in plain words (Portuguese and English catalogs), no jargon.

## 2. Tokens

All values live in one place: `crates/forja_editor/src/ds/tokens.rs`.
No screen uses a "loose" color, size or radius: always a token. Clippy does not catch this; review does.

### 2.1 Colors (dark theme, default)

| Token | Hex | Use |
|---|---|---|
| `bg.app` | `#0E0F11` | window background, empty central area |
| `bg.sidebar` | `#131417` | activity bar and side bars |
| `bg.panel` | `#17181B` | panels (inspector, console, tabs) |
| `bg.elevated` | `#1D1F23` | menus, popovers, palette, dialogs |
| `bg.input` | `#1A1B1F` | text and number fields |
| `bg.hover` | white 4% | row/button with the mouse over it |
| `bg.active` | white 7% | pressed, active tab |
| `bg.selected` | accent 14% | selected item (tree, list) |
| `border.subtle` | `#232529` | dividers between panels |
| `border.default` | `#2C2F35` | card outline (decorative) |
| `border.input` | `#666970` | outline of fields and controls (3:1, WCAG 1.4.11) |
| `border.strong` | `#82858D` | field on hover (lighter than `border.input`) |
| `text.primary` | `#E6E7EA` | main text |
| `text.secondary` | `#A1A4AB` | labels, descriptions |
| `text.muted` | `#82868F` | hints, placeholders, line numbers |
| `text.disabled` | `#4A4D54` | disabled |
| `accent` | `#FF7A3D` | Brasa: main action, focus, selection |
| `accent.hover` | `#FF8F5C` | |
| `accent.muted` | accent 16% | chip and selection background |
| `on.accent` | `#140A04` | text on the accent |
| `on.danger / on.success / on.info` | `#140A04` | text on a state button (light text does not pass AA) |
| `focus.ring` | accent 100%, 2 px, 2 px away from the control | keyboard focus outline (also visible on the primary button and on the selection) |
| `success` | `#3FB97A` | ok, play |
| `warning` | `#E5A84B` | warnings |
| `danger` | `#EF5B5B` | error, stop, delete |
| `info` | `#5B9BFF` | information, links |
| `ai` | `#A78BFA` | everything the AI did or shows |
| `axis.x / y / z` | `#EF5B5B / #3FB97A / #5B9BFF` | gizmos and vector fields |

Minimum contrast: all text at AA (4.5:1) on the background where it shows; controls and focus at 3:1.
Table worked out in `PLANO_TESTES_UI.md` §1 (Thaís).

Syntax (Rhai): keyword `#C792EA`, function `#82AAFF`, text `#C3E88D`, number `#F78C6C`,
comment `#7A818E` (italic), type/const `#FFCB6B`, operator `text.secondary`.

Light theme: phase 2. The tokens are born with semantic names to allow this.

### 2.2 Typography

Fonts embedded in the binary (`include_bytes!`), OFL license: **Inter** (interface) and
**JetBrains Mono** (code and numbers). Nothing read from `/System/Library` (breaks outside the Mac).

| Token | Size | Weight | Use |
|---|---|---|---|
| `caption` | 11 | regular | hints, status bar, badges |
| `small` | 12 | regular | field labels, tabs |
| `body` | 13 | regular | default |
| `body.strong` | 13 | semibold | section titles |
| `title` | 15 | semibold | panel/dialog title |
| `heading` | 20 | semibold | start screen |
| `display` | 32 | bold | logo/welcome |
| `mono` | 12.5 | regular | code, console, values |

### 2.3 Space, radius, sizes

- Space (px): `2 4 6 8 12 16 20 24 32`.
- Radius: `xs 4` (chips), `sm 6` (buttons, fields), `md 8` (cards, menus), `lg 12` (dialogs), `full` (pills).
- Control height: `sm 24`, `md 28` (default), `lg 32`.
- Icons: 14 px inside controls, 16 px in the activity bar and toolbar.
- Fixed layout: toolbar 40, tab bar 34, status bar 24, activity bar 44 wide,
  tree/list row 26.

### 2.4 Elevation and motion

- `shadow.popover`: y 8, blur 24, black 40%. `shadow.dialog`: y 16, blur 48, black 50%.
- Motion: hover 120 ms, open panel/menu 160 ms, ease-out. The "Reduce motion" preference turns it all off.

### 2.5 Icons

A single icon set in a font (suggestion: Phosphor via the `egui-phosphor` crate, MIT license;
Fernanda confirms it works with the egui version of `bevy_egui 0.43`). No emoji and no
loose Unicode symbols (today: `⮪ ⮫ ⟲ ✨ ▶ ■`).

## 3. Components

Module `crates/forja_editor/src/ds/`. Each component is a function or a struct with a builder,
with no global state, and shows up in the **gallery** (`forja-editor --galeria`).

| Group | Components |
|---|---|
| Actions | `Button` (primary, secondary, ghost, danger; sm/md/lg; with icon and shortcut), `IconButton`, `SplitButton`, `Segmented` (W/E/R tools) |
| Fields | `TextInput`, `SearchInput` (icon + clear), `NumberField` (drag to change), `Vec3Field` (X/Y/Z labels with axis color), `Select`, `Checkbox`, `Switch`, `Slider`, `ColorField` (swatch + picker), `AssetPicker` |
| Navigation | `ActivityBar`, `Tabs` (editor, with unsaved mark and close), `Breadcrumb`, `TreeRow` (indent, arrow, icon, inline rename, drag) |
| Structure | `PanelHeader` (title + actions), `Section` (collapsible, with icon and menu), `Splitter`, `Card`, `EmptyState` (icon, text, action) |
| Overlay | `Menu` / `ContextMenu` (with shortcuts on the right), `Tooltip` (text + `Kbd`), `Dialog`, `CommandPalette`, `Toast` |
| Feedback | `Badge` (count), `Chip`/`Tag`, `Kbd`, `Spinner`, `ProgressBar`, `StatusItem`, `InlineError` |

Required states for every control: normal, hover, active, focus (keyboard), disabled, error.

## 4. Window layout

```
┌────────────────────────────────────────────────────────────────────────────┐
│ ◆ My Game ▾ Scene: main ▾  ↶ ↷        ▶ Play   ⏸  ■        Build app ▾  AI  ⚙ │ toolbar 40
├──┬──────────────┬───────────────────────────────────────┬─────────────────┤
│▣ │ HIERARCHY    │ Scene │ Game │ player.rhai •  ×       │ Inspector │ AI  │ tabs 34
│⌕ │ ▸ player     │                                       │                 │
│▤ │   camera     │        viewport / game / code         │  collapsible    │
│⚙ │ FILES        │                                       │  sections       │
│  │ ▸ scripts    │───────────────────────────────────────│                 │
│  │              │ Console │ Problems 2 │ Build          │                 │
├──┴──────────────┴───────────────────────────────────────┴─────────────────┤
│ ● Editing   main · 24 objects   ⚠ 2         AI connected   60 fps   Forja │ status 24
└────────────────────────────────────────────────────────────────────────────┘
```

Activity bar: Hierarchy, Files, Search, (phase 2: Assets). Side bars and the bottom panel
collapse (⌘B, ⌘J) and remember their size between sessions (saved in the user preferences).

## 5. Shortcuts

| Action | Shortcut |
|---|---|
| Command palette (includes open file, object, scene) | ⌘K |
| Play / stop (keeps the Unity flow) | ⌘P |
| Pause | ⌘⇧P |
| Save | ⌘S |
| Undo / redo | ⌘Z / ⇧⌘Z |
| Duplicate / delete | ⌘D / ⌫ |
| Rename | F2 or Enter |
| Focus selection in the scene | F |
| Move / rotate / scale | W / E / R |
| Side bar / bottom panel / AI panel | ⌘B / ⌘J / ⌘L |
| Close tab / next tab | ⌘W / ⌃Tab |
| Search in file / replace | ⌘F / ⌥⌘F |
| Preferences | ⌘, |
| Shortcut list | ⌘⇧/ (on ABNT2 it becomes ⌘?; accept both) |
| Search outside code (focuses the search of the active panel) | ⌘F |

Shortcut rules: check the exact modifiers (egui accepts ⌘⇧P as ⌘P); combinations with
⇧/⌥ are tested before the plain ones. ⌫ deletes without asking and shows the toast "Deleted · Undo".

## 6. Texts (voice)

Brazilian Portuguese first (English in `TEXTOS_EN.md`, same keys), short sentences, verb first ("Create game", "Open project").
An error says what happened and how to fix it. No "Oops!", no blaming the user. Lara reviews them all.
Catalog: `TEXTOS.md`, implemented in `ds/textos.rs` (no new crate). Engine problems are
translated in the editor by the problem's `code` key; the text the AI receives does not change.

## 7. DX (for people who code the editor)

- `ds::tokens` and `ds::*` are the only way in for color/size/component.
- Gallery: `cargo run -p forja_editor -- --galeria` shows all components and states.
- Regression screenshots: the `FORJA_EDITOR_TEST` script takes screenshots of the main screens and the gallery;
  Thaís compares before/after on each visual PR.
- `main.rs` becomes only the app setup; each panel in `src/panels/<nome>.rs`.
- Checks before merge: `cargo check`, `cargo test`, `cargo clippy -- -D warnings`, screenshot script.
