# Brasa 2.0: visual polish of the editor

16/12/2026. Owner: Rodrigo. User request: "the design system still looks odd; improve
typography, panels, colors, the window and organize the buttons; more modern".
Based on: Thaís's screenshots in `/Users/thiago/OpenBot/Shared/forja/fotos-base/2026-12-16/`.
This document **replaces** whatever conflicts with it in `DESIGN_SYSTEM.md` 1.1.

## 1. What looks odd today (diagnosis)

| # | Problem seen in the screenshots | Why it looks old |
|---|---|---|
| 1 | Separate native macOS title bar, with the toolbar below it | modern apps put the toolbar in the title bar |
| 2 | Every button and field with a light outline (`border.input #666970`) | "little boxes" everywhere: visual noise |
| 3 | Big green Play button and the build text running over it | the middle of the bar became a mess |
| 4 | Tabs (Scene, Game, script) and "Hierarchy/Files" as outlined pills | looks like a form, not an editor |
| 5 | Repeated titles ("Hierarchy" in the tab and in the header), all with the same weight | no typographic hierarchy |
| 6 | Side panels, center and footer with the same background, no clear divider | everything "sticks" together |
| 7 | Tree icons in rainbow colors | competes with the scene |
| 8 | Orange in many places (Connect AI, Create, active tabs) | the accent loses strength |
| 9 | Start screen: one card with a field + a repeated list of recent projects | empty and no clear action |
| 10 | No status bar; build status goes to the toolbar | information in the wrong place |

## 2. Decisions

### 2.1 Window
- Transparent title bar with full-screen content (macOS): `titlebar_transparent`,
  `fullsize_content_view`, no title. The 3 macOS buttons sit inside the toolbar, which keeps
  78 px free on the left. (Fernanda confirms the names of the `Window` fields in Bevy 0.20.)
- 44 px toolbar, `bg.sidebar` background, drag it (empty area) to move the window.
- 24 px status bar at the bottom, `bg.sidebar` background.

### 2.2a Accent color: BLUE (user decision, 16/12/2026)
The accent is no longer orange. This applies to everything that said "accent"/"Brasa" in this document.
| Token | Before | Now | Use |
|---|---|---|---|
| `accent` | `#FF7A3D` | `#2F6FEB` | primary button, focus, selection bar, progress (white text on top: 4.7:1) |
| `accent.hover` | `#FF8F5C` | `#3F7DF0` | |
| `accent.text` | - | `#6CA0FF` | accent text and icon on a dark background (links, active tab) |
| `accent.muted` | orange 16% | blue 18% | selection and chip background |
| `on.accent` | `#140A04` | `#FFFFFF` | text on the primary button |
| `focus.ring` | orange | `#6CA0FF`, 2 px, 2 px away | |
| `info` | `#5B9BFF` | `#38BDF8` | so it isn't confused with the accent |

**Full brand blue (user request, 16/12 night):** "get rid of this weak blue and use the brand blue".
| Token | Before | Now |
|---|---|---|
| `bg.selected` (tree row, chosen pill, segmented option, accent chip) | blue 18% | full `#2F6FEB`, white `on.selected` text and icon (4.6:1) |
| `focus.ring` | `#6CA0FF` | `#2F6FEB` (3.9:1 on the side panels) |
| `accent.text` | text, icon and focus | **only** blue text on a dark background (link), where the brand blue doesn't pass AA |
| `accent.muted` | selection and chips | **only** search match inside the code (30%) |
| `bg.control` (new) | - | `#2A2B30`, hover `#33353B`: background of secondary buttons and of egui, one step above the field |
| `border.subtle` | `#26272B` | `#2A2B30`: more visible divider between panels |
| `bg.hover` / `bg.active` | 5% / 7% | 6% / 9% |
Primary and danger buttons with SemiBold text. Panel tabs (Console, Problems, Build): `ds::tab`, flat, 2 px blue line below.

`warning` (`#E5A84B`) stays orange-yellow for warnings; `ai` stays lilac; X/Y/Z axes don't change.

### 2.2 Colors (changes from 1.1)
| Token | 1.1 | 2.0 | Reason |
|---|---|---|---|
| `bg.app` (center, scene) | `#0E0F11` | `#101113` | |
| `bg.sidebar` (toolbar, side panels, status) | `#131417` | `#16171A` | side panels a bit lighter than the center |
| `bg.panel` (headers, inactive tabs) | `#17181B` | `#1A1B1F` | |
| `bg.input` | `#1A1B1F` | `#222327` | **filled** field, no outline |
| `bg.hover` | white 4% | white 5% | |
| `border.subtle` (dividers) | `#232529` | `#26272B` | 1 px between panels, always |
| `border.input` | `#666970` | **only on hover** `#3A3C42`; on focus it becomes the accent | no more little boxes |
| `text.primary` | `#E6E7EA` | `#E4E5E9` | |
| `icon.default` | - | `#8B8F98` | neutral icons; color only for state |

Contrast (Thaís, §1.4 of the test plan): the field no longer has a 3:1 outline and is instead
recognized by its fill + an always visible label + a 2 px focus ring. Accepted by the CTO, as
in Cursor and VS Code.

Orange accent only on: the screen's primary action (1 per screen), focus, selected item (2 px bar on the
left + `accent.muted` background), progress. "Connect AI" uses the `ai` color (lilac), no outline.

### 2.3 Typography
| Use | Font | Size/weight | Color |
|---|---|---|---|
| Section header ("HIERARCHY", "TRANSFORM") | Inter | 11 / SemiBold, ALL CAPS, spacing +0.6 | `text.muted` |
| Interface text | Inter | 13 / Regular | `text.primary` |
| Field label | Inter | 12 / Regular | `text.secondary` |
| Dialog and start screen title | Inter | 15 and 22 / SemiBold | `text.primary` |
| Numbers (position, hex color, %) and code | JetBrains Mono | 12 / Regular, fixed-width digits | `text.primary` |
| Status bar, hints | Inter | 11 / Regular | `text.muted` |
No repeated titles: the tab already says the name; the panel header only has actions.

### 2.4 Buttons and toolbar layout
```
[● ● ●]  My Game ▾ / main ▾   ↶ ↷          [ ▶ ❚❚ ■ ]          ⬆ Build app   ✦ AI   ⚙
 78 px   project / scene (breadcrumb)  undo      fixed center group      actions on the right (ghost)
```
- Variants: `primary` (accent, 1 per screen), `secondary` (filled `bg.input`), `ghost` (no
  background, hover `bg.hover`), `icon` (28×28, ghost), `danger`. **No** variant has an outline.
- Play/Pause/Stop group: 3 icons in a single `bg.input` block, radius 6; while playing, Play turns
  filled green `success` and Stop becomes active. No text, with a hint + shortcut.
- Build progress leaves the toolbar and goes to the status bar (text + thin bar).
- Move/Rotate/Scale tools: segmented icons floating in the top left corner of the scene.

### 2.5 Panels
- Side panels and footer in `bg.sidebar`, center in `bg.app`, 1 px `border.subtle` divider.
- Tabs (editor and bottom panel): flat, 32 px, `text.secondary` text; the active one with `text.primary`,
  `bg.app` background and a 2 px accent line on top. Close (×) shows on hover or when unsaved (•).
- 44 px vertical activity bar on the left (Hierarchy, Files, Search), 18 px icons, the active one with a
  2 px accent bar. Replaces the "Hierarchy | Files" pills.
- Panel header: 32 px, title as a section (11 all caps) + action icons on the right.
- Tree: 24 px row, 14 px `icon.default` icon, selected with `accent.muted` background and the bar.
- Inspector: flat sections with a collapsible header (no card), split by `border.subtle`.
  28 px rows, label on the left (96 px), value on the right. Vec3 with X/Y/Z inside the field,
  letter in the axis color. Checkboxes become `Switch`.
- Scene overlays (hints, object labels): `bg.elevated` pill at 90%, text 11.

### 2.6 Start screen
Logo + one sentence; 3 action cards side by side (New game, Open project, Connect AI) with icon,
title and one line; below, Recent with no repeats: name, folder in `text.muted`, "2 hours ago".

## 3. Who does what
| Who | Part |
|---|---|
| Fernanda | 2.0 tokens, window (titlebar), toolbar, activity bar, tabs, status bar, button/field/switch/segmented variants in `ds`, start screen, updated gallery |
| Dev Senior | hierarchy and inspector in the 2.0 style (flat sections, Vec3, switch) |
| André | scene overlays and floating segmented tools |
| Caio | Code (flat tabs), AI and Files in the 2.0 style |
| Mateus | Build: progress in the status bar, panel in the 2.0 style |
| Thaís | before/after screenshots of each screen, contrast of the new set |
| Lara | new texts (activity bar, status, start screen) |
Order: Fernanda pushes 2.0 tokens + `ds` variants first (the others wait for that commit to
switch), then each person switches their own panel.
