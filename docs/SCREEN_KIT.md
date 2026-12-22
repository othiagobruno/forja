# Screen styles and themes

Owner: Yasmin (piece 3 of `GENERIC_PIECES.md`). Rule from `AGENTS.md`: style is **project data**, not code. The
engine only reads the format; the library is neutral and the editor (or the MCP) copies it into the project, which
edits its own copy.

## How a game uses it
- Any screen item (`text`, `button`, `bar` and the ones from piece 1: `image`, `panel`, `list`, `text_field`, `tabs`)
  has the `style` field with the name of a style: `"button": {"action": "jogar", "label": "Jogar", "style": "button_primary"}`.
- With a style, the style decides the look. What it doesn't say is left out (no background, no border, no shadow);
  the text color and size, if the style doesn't say, stay as the item's.
- The theme gives names to colors. The style writes `"$primary"` and the theme says which color it is.
  `set_theme("dark")` repaints the whole screen at once, without redoing anything.
- In the script: `set_theme(tema)`, `set_style(id, estilo)` and `set_enabled(id, ligado)` (a disabled button doesn't
  respond to touch and uses the `disabled` look). `set_style` changes only that object: what is inside of its panel,
  image or list keeps its own style. A color given by `set_color` or `color_to` goes over the style, also after another
  theme or state, until `set_style`.
- Saving a file in `styles/` with the game running (or the editor stopped) repaints right away.

## Files
- `styles/<nome>.style.json`: a style. File name = style name.
- `styles/<nome>.theme.json`: a theme.
- `styles/images/<nome>.png`: frame images that came from the library (your own images can be in any folder).
- The on-screen name of each style and theme lives in the file itself, in `names` (`{"pt": "...", "en": "..."}`).

### Style
| Field | What it is |
|---|---|
| `names` | On-screen name per language |
| `for` | Items it was made for (`button`, `bar`, `text`, `panel`...). Only filters the editor list |
| `background` | Background color: `#rrggbb`, `#rrggbbaa` or a theme `$cor` |
| `border_color`, `border_width` | Border; width in points |
| `radius` | Corners, in points. Half the height or more becomes a pill (the library uses 999) |
| `shadow` | `{color, x, y, blur, spread}`, in points. On text with no background, it becomes a shadow on the letters |
| `text_color`, `font_size`, `font` | The item's text; `font` is a `.ttf`/`.otf` from the project |
| `image`, `slices`, `image_color` | Background image in 9 slices: `slices` = `[top, right, bottom, left]` in image pixels (the corners don't stretch); `image_color` tints the image (multiplies), so a light image becomes any theme color |
| `fill` | Color of what fills: full part of the bar, scroll handle |
| `placeholder_color` | Example text of an empty field |
| `padding` | Room around a text (badge, label) `[sides, top and bottom]`, in points. In a `panel`, the panel's own `padding` applies |
| `opacity` | 0 to 1, the whole item |
| `scale` | 1 = normal; 0.96 when pressed gives a light sink |
| `pressed`, `disabled`, `selected` | States: the same look fields, they change only what they write. Order: selected, pressed, disabled |

### Theme
`{"names": {...}, "default": true, "colors": {"primary": "#2f6feb", ...}}`. The game starts on the project theme
marked with `default` (with none, the first in name order; with no theme in the project, the library's `light`).

Library colors (both themes have all of them): `primary`, `primary_pressed`, `on_primary`, `secondary`,
`secondary_pressed`, `on_secondary`, `danger`, `danger_pressed`, `on_danger`, `surface`, `on_surface`, `background`,
`on_background`, `muted`, `border`, `track`, `accent`, `shadow`, `field`, `selected`, `disabled`, `on_disabled`.
Text on a button (`on_*`) passes AA contrast (large text) in both themes.

## Neutral library
`crates/forja_core/library/styles/`: 16 styles and 2 themes.

| Style | For | Note |
|---|---|---|
| `button_primary`, `button_secondary`, `button_danger`, `button_ghost`, `button_round` | button | sinks when pressed; turns gray when disabled |
| `button_framed`, `panel_framed`, `field_framed` | button, panel, field | 9-slice frame by Codex, tinted by the theme |
| `panel`, `card` | panel, list item | `card` has `selected` with a border in the primary color |
| `bar` | bar | track and fill |
| `badge` | text | pill badge |
| `text_field` | field | `selected` = focused |
| `tab` | tabs | `selected` = open tab |
| `title`, `label` | text | title and plain text |

Images: `library/styles/images/` (3 PNG, 3.3 KB), made by Codex with `scripts/assets/codex/styles/prompt.txt`
(`docs/ASSETS.md`). White and gray, no hue, for the theme to tint.

## Errors
`check` (and the Problems panel) warns, with the fix: a `styles/` file that can't be read, a style that doesn't exist
(with the similar name: "did you mean 'button_primary'?"), a `$x` color that some theme lacks, a missing image or
font. With the game running, the same error goes once to the Console and the item stays as it was; the game doesn't
stop.

## Editor and AI
- Inspector: the Style field lists the project's styles and then the library ones that fit that item; picking one
  from the library copies the file, the image and the themes to `styles/`, only what is missing.
- MCP: `style_list` (styles and themes with values), `guide` topic `styles` (format) and `scene_edit` with `"style"`
  copies from the library the first time; a wrong name refuses the edit with a suggestion.

## LIGHTWEIGHT
Nothing runs per frame. An item is only painted when its style, state, theme or the screen size changes (test
`parado_nao_repinta`). Measurement (`forja run`, 600 frames, no window, debug, 3 times): basic scene before 0.73 to
1.15 s / 101 MB, after 0.82 to 0.95 s / 101 MB; test screen without style 0.68 to 0.74 s / 95 MB, with style 0.59 to
0.69 s / 100 MB.

## Proof
`test_scenes/screens`, scene `styles`, only with styles from the project's `styles/`: menu (title, badge, buttons of every
type, one disabled, bar), pause (panel with a frame) and options (panel with a scrolling list of 12 cards), both
windows on top of a veil (`panel` with `layer` 10 and `block`) that darkens the menu and holds the touch.
`crates/forja_runtime/tests/styles.rs` runs on the 4 devices of the Game tab: switches the theme twice, opens and
closes the pause twice, taps Play behind the veil (doesn't count), opens the options and scrolls the list, and taps
the disabled button, which doesn't respond. `FORJA_FOTOS=pasta` saves menu, pause and options in the 2 themes.

Pending: `make lightweight` with the editor stopped (opens a window; run it when the Mac is free).
