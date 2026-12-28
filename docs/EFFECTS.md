# Scene effects: light, camera and animation

16/12/2026. Owner: Rodrigo. User request: **"focus now on scene effects, light effects, camera effects
and animations, let's try to make something cool."**

This is the main track now. Track 0 (LIGHTWEIGHT.md) still stands as a **rule**: a new effect must not
make the idle editor use CPU, and each effect has a measured cost and a way to turn it off on phones
(low/medium/high quality). No phone or simulator until the user asks: proofs come from `forja run`
(photos) and the editor.

## What "cool" means (the showcase)
A new scene, `projects/vitrine`, that shows everything together and serves as proof:
sunset with sky and fog, bloom on coins and lanterns, flickering torch lights with shadows,
water and dust particles, a camera that follows the player smoothly, shake on jump, a scene cut with
a fade, and an opening camera that tours the scene. Before and after photos, side by side in the README.

## Pieces
| Area | What goes in | Owner |
|---|---|---|
| Light | sun with time of day, sky (atmosphere), distance fog, point and spot lights with shadows, flickering/pulsing lights, ambient light that follows the sky | **Júlio** (new) with André |
| Post-processing | the camera's "Visual" profile: tonemapping, bloom, exposure, color (saturation, contrast, temperature), vignette, aberration, depth of field; ready presets (Day, Sunset, Night, Retro) | **Júlio** |
| Camera | smooth follow with limits, look at, shake with strength and duration, smooth zoom, transition between cameras, camera rail (tour) and screen fade/cut | **Renan** (new) |
| Animation | tweens with curves (ease in/out, elastic, bounce) for position, rotation, scale, color, light and opacity; sequence and parallel; simple timeline (keyframes) saved in the scene | **Heitor** (new) with Dev Senior |
| Particles and VFX | emitters (fire, smoke, sparks, dust, rain, explosion, trail), presets, simple floor collision, measured cost per particle | **Sabrina** (new) |
| Script | functions in the single table (`script_api`): `shake`, `camera_follow`, `fade_screen`, `tween`, `light_flicker`, `emit`, `set_visual("pôr do sol")` | Caio, with each owner |
| Editor | inspector for each new component, preset button, live preview in the Scene tab without Play, simple timeline | Fernanda |
| Showcase and texts | `projects/vitrine` scene, texts in the catalog | Lara (texts), Rodrigo (showcase) |

## How each piece goes in
Component in the schema (`forja_core`), functions in `script_api`, fields in the inspector, texts (Lara),
a `forja run` test with a photo and `expect`, cost in `forja bench` (ms per frame and memory) and a quality
level for phones. A new crate only with Rodrigo's OK and a license that fits its part (`LICENSING.md`) (prefer what
Bevy 0.20 already ships).

## Light and visual (Júlio), delivery 1, 17/12
Code: `forja_core/src/visual.rs` (schema, time of day, sky colors, flicker, styles) and
`forja_runtime/src/visual.rs` (engine). Proof: `scripts/effects.sh` (scene `projects/luz`, no window).

- **Light** (`light`): `time_of_day` (0 to 24) turns the sun, makes the light orange late in the afternoon and turns it into a dim
  blue moon at night; `day_seconds` makes the day go by. Without a time, the sun points from its position to `target`, and moving
  the object changes the light and the shadow (with no saved rotation it aims at [0,0,0]; an old scene with rotation stays the same).
  `flicker`: `torch`, `pulse`, `broken`, with `flicker_speed` and `flicker_amount`.
- **Sky and fog** (scene settings): `sky` = `color` (as before), `gradient` (a gradient dome that
  follows the time of day) or `atmosphere` (Bevy's physical sky, high quality only; on medium and low it becomes the gradient);
  `horizon_color`, `fog_start`, `fog_color` (with no color, the fog follows the horizon), `ambient_from_sky`,
  `sky_light` (light that comes from the sky; section "Light of the sky") and `light_shafts` (the sun in the air; section "Light shafts").
- **Camera visual** (`visual` component): `preset` (`dia`, `por_do_sol`, `noite`, `retro`; `proprio` =
  neutral) and fields on top (tonemapping, exposure, bloom_intensity/threshold, saturation, contrast,
  temperature, vignette, chromatic_aberration, depth_of_field + focus_distance, quality, render_scale, render_scale_min, ambient_occlusion, motion_blur,
  auto_exposure + auto_exposure_limit + auto_exposure_seconds, contact_shadows). Without the component,
  the camera stays as it was.
- **Script**: `set_visual(name)` (the sun moves to the style's time too), `set_time_of_day(h)`,
  `time_of_day()`, `light_flicker(id, strength, speed[, kind])`, `set_quality(name)`, `set_render_scale(scale)`,
  `render_scale()`, `device_info()`.
- **Idle editor**: nothing runs per frame. Sky and fog are only recomputed when something changes; the sun only
  recomputes its aim when it is moved.

### Quality
| | low | medium (phone) | high (Mac) |
|---|---|---|---|
| Bloom, vignette, colored edge | — | ✓ (bloom at 256) | ✓ |
| Blur (depth of field) | — | fast (gaussian) | lens (bokeh) |
| Motion blur | — | 9 readings | 16 readings |
| Auto exposure | — | ✓ | ✓ |
| Light shafts | — | 12 steps | 20 steps |
| Contact shadows | — | — | ✓ |
| Sun shadow | 1024, 1 cascade | 1024 | 2048 |
| Sun shadow distance (`shadow_distance` in the scene changes it) | 30 m | 45 m | 60 m |
| Spot shadow | — | ✓ | ✓ |
| Lamp (point) shadow | — | — | ✓ |
| Atmosphere | gradient | gradient | ✓ |
| Edge smoothing (`antialias`) | — | FXAA | MSAA 4x (FXAA on Android) |
| Smoothing over time (`antialias: "taa"`) | FXAA | ✓ | ✓ |
| Color, tonemapping, fog, flicker, time of day | ✓ | ✓ | ✓ |
- **Which one a phone opens with** (`hardware.rs`): the last one that the game asked for in its first second. With none, the one that fits
  the device: medium, or low on an Android phone with less than 5,000 MB of memory, fewer than 6 processors or a weak graphics card
  (Adreno below 640, Mali-G57 and below, G310, G510, PowerVR; G68 and an unknown name need 7,000 MB for medium), and on an iPhone X or
  older. Never high: that is for the player to choose. `device_info()` gives the script the same facts, and
  `"device": {"memory_mb": 3700, "gpu": "Mali-G52"}` in the plan of a run acts like that phone.

Sabrina's particles follow the same quality (`particles::Quality`).

### Simple graphics cards (many phones), 20/12
Many phones have a graphics card that does less than the one of a computer. The game does something else there (`card.rs`), and what
it cannot draw never leaves the picture in silence:

| The card does not have | The game on it, before | Now |
|---|---|---|
| lists of textures (binding arrays) | everything with **baked light** was missing from the picture, on medium and high, and the report of the run said that all was fine | drawn, the same picture as on a computer |
| smoothing of images with 32 bits per color | `sky: "atmosphere"` on high **closed the game** | the gradient, as on medium |
| images with 16 bits per color | an image like that in a material or in a project shader **closed the game** | one with numbers goes to the card as half floats: the same size, at most 1 part in 2048 away from the file. One that shows a color has 8 bits on every card ("PNG with 16 bits per color", below) |
| a driver that Bevy trusts with the small programs that prepare the objects (Adreno up to 730, Mali with a driver older than 48: most Android phones) | the processor prepares every object in each frame | the same picture, with less work ("Many objects on most Android phones" in `docs/BENCH.md`) |
| more than 16 images in each shader (the least that a browser promises) | the terrain on high **closed the game** (it needs 17) | there the best quality is medium |

- **To see a game like that on a computer:** `"card": "phone"` in the plan of `forja run` (and of the `run` tool) takes the first 3
  from the card of the computer; `"card": "old_phone"` takes the first 4, and `"card": "browser"` the first 3 and the last one.
- **A shader that the card refuses** is now an error in the report of the run, with the name and the reason. When the card closes the
  game, `forja run` shows the first error; before it only showed the last lines of the log, which do not say why.
- **How it was found:** the 116 scenes of `test_scenes`, on medium and high, on both cards (`browser`): 15 of the 232 runs closed the
  game. The others give the same picture, but for a local reflection: there it is one for the whole picture ("Reflection probe"). Baked
  light was missing in a small scene with a floor, a block and a ball: only the ball and the sky were in the picture.
- **Cost:** nothing per frame. Not seen on a real phone.
- Tests: `tests/simple_card.rs` (the same scene on both cards, pixel by pixel) and `tests/shader_fix.rs`.

### Cost (17/12, debug, no window, 1280x720, 300 frames, M5 Max with other builds running)
Scene `projects/luz`: sun with shadow, 4 torches and 1 spot with shadow and flicker, 37 objects. Frame p50 in ms
and the process's peak memory. "base" = the same scene without the visual component.

| | low | medium | high |
|---|---|---|---|
| base | 4.5 ms · 199 MB | 4.4 ms · 216 MB | 13.6 ms · 307 MB |
| Day | 4.5 · 194 | 6.0 · 210 | 15.8 · 304 |
| Sunset | 3.6 · 196 | 6.0 · 213 | 15.7 · 306 |
| Night | 4.6 · 200 | 4.9 · 213 | 14.9 · 305 |
| Retro | 3.9 · 199 | 6.1 · 214 | 15.6 · 307 |

The visual costs ~1.5 to 2 ms. The most expensive part is **lamp shadows**: 4 torches with shadows cost ~9 ms and
~90 MB, because each one draws the scene 6 times. That is why they only exist on high.

Photos (high): `docs/img/effects/{dia,por_do_sol,noite,retro}_alta.jpg`; low: `por_do_sol_baixa.jpg`;
sun moved to the side: `sol_alvo_direita.jpg` and `sol_alvo_esquerda.jpg` (the shadow switches sides).

### Missing / limits
- ~~The atmosphere is too bright~~: fixed in phase 2, item 29 (section "Physical sky without over-brightening").
- The gradient dome has an 800 m radius: anything farther than that disappears behind the sky.
- Visual preview in the Scene tab and the inspector fields: Fernanda (`visual::camera` is public for the editor camera).

## Alternating lights (siren) and late afternoon style (Júlio), 17/12
- **Alternating**: `flicker: "siren"` makes two quick blinks per cycle. Two lights on the same object, one with
  `flicker_offset: 0` and the other with `0.5`, take turns and never light up together (beacon, alarm, hazard warning).
  The glowing mesh (`emissive`) on the same object as the light blinks along, with a material of its own. In script:
  `light_flicker(id, 1, 1.6, "giroflex")` (also accepts `"siren"`).
- **Late afternoon**: the visual's `fim_de_tarde` style (sun at 16.9, golden, bloom 0.15). `set_visual("fim_de_tarde")`
  moves the sun along. To keep a long road in the sun, turn the sun (Y rotation) so it sets in the direction of the road.
- **Cost** (debug, no window, 1080x1920, scene `test_scenes/light` `beacon`, p50): without the lights 6.3/5.8 ms (medium/high),
  with both lights 4.5/6.4 ms. The difference is within noise, and memory does not change (~223 MB). They are 2 lights without shadows.
- Photos: `docs/img/effects/beacon_red.jpg` and `giroflex_azul.jpg`.

Recipe (two children of any object, here `sinalizador`):
```json
{"id": "luz_vermelha", "parent": "sinalizador", "position": [-0.35, 1.12, -0.2],
 "components": {"mesh": {"shape": "box", "size": [0.45, 0.14, 0.25], "color": "#ff2a2a", "roughness": 0.3, "emissive": 30},
   "light": {"kind": "point", "color": "#ff2a2a", "intensity": 150000, "range": 14,
     "flicker": "siren", "flicker_speed": 1.6, "flicker_amount": 1.0, "flicker_offset": 0.0}}},
{"id": "luz_azul", "parent": "sinalizador", "position": [0.35, 1.12, -0.2],
 "components": {"mesh": {"shape": "box", "size": [0.45, 0.14, 0.25], "color": "#2a5bff", "roughness": 0.3, "emissive": 30},
   "light": {"kind": "point", "color": "#2a5bff", "intensity": 150000, "range": 14,
     "flicker": "siren", "flicker_speed": 1.6, "flicker_amount": 1.0, "flicker_offset": 0.5}}}
```
Scene: `"sky": "gradient"`, `"horizon_color": "#f3d2a6"`, `"fog_start": 30`, `"fog_end": 140`, `"ambient_from_sky": true`, `"sky_light": 1`;
sun `time_of_day: 16.9`; camera with `"visual": {"preset": "fim_de_tarde"}`.

## Quality in the editor (Júlio), 17/12
The game running in the Game tab uses **medium** quality (`QualityLevel::editor()`); `FORJA_QUALITY=high` asks for high.
The exported game on the Mac stays on high and phones on medium.
Measurement: the `forja bench` stress scene (1500 objects, 600 bodies, 300 scripts), `forja run` drawing every
frame at 900x1600, no window or vsync, 600 frames, median of 5 interleaved rounds, with other builds running
on the Mac (±0.4 ms noise). "Rest" = frame minus scripts and physics, which is almost only drawing.

| Release | average frame | p95 | rest | memory |
|---|---|---|---|---|
| high (MSAA 4x, sun 2048, 2 cascades) | 5.14 ms | 6.72 | 3.35 | 207 MB |
| medium (no MSAA, sun 1024, 2 cascades) | 4.77 | 6.32 | 3.09 | 206 MB |
| low (no MSAA, sun 1024, 1 cascade) | 4.57 | 6.00 | 2.89 | 205 MB |
| low with no shadows at all | 4.56 | 6.10 | 2.84 | 206 MB |

Debug (3 rounds): high 5.39 / p95 7.29 → medium 5.30 / p95 6.89.
Conclusion: on the M5 Max, shadows, MSAA and bloom weigh little: high → medium saves ~0.4 ms, and the sun shadow with 1
cascade costs almost nothing. FXAA instead of MSAA costs the same as MSAA (tested), so medium did without
edge smoothing until 19/12 (see "Smooth edges"). Most of the frame is CPU: scripts, physics, extraction and egui (André and Dev Senior).

## Sky reflection on metals (Júlio), 17/12

Lara's request: Chrome, Gold and Silver from the library came out gray and dull in `forja run`, because there was nothing to
reflect. Now the camera gets a sky reflection (`envmap.rs`): a cube of 32 px per side, painted with the scene's sky
colors (top, horizon and a dark ground), used only for specular. The diffuse part is black, so walls, floor
and plastic keep the same light as before. The cube is only repainted when the sky color changes (time of day, `set_visual`),
and nothing runs per frame. It works on medium and high quality; low stays as before. `FORJA_X_SEM_REFLEXO=1` turns it off,
for measuring only.

Proof: `test_scenes/materials`, scene `metals` (default sky, spheres with Chrome, Gold, Silver, Copper and Plastic from the
library). Photo `docs/img/effects/sky_reflection.jpg`: top without reflection, bottom with reflection.

| debug, high, 300 frames drawing every one, median of 5 rounds (Mac load 13 to 14) | without reflection | with reflection |
|---|---|---|
| `metals` (5 spheres) | 0.56 ms | 0.57 ms |
| `many` (30 lamps) | 0.62 ms | 0.64 ms |

The difference is 0.01 to 0.02 ms, within noise. Memory goes up 24 KB (the cube).

## Material per model part, item 4 (Júlio), 17/12

Generic piece (AGENTS.md). Replaces the car `paint`, which left the engine. A `materials` component on the object
of a model or a shape: the key is the node or material name in the .glb (ignoring case and accents),
and `"*"` applies to every part (on a simple shape, only `"*"` exists). There is no list of fixed names in the
engine. Each part gets a `MaterialSpec` (`forja_core::material`), with optional fields: `color`,
`metallic`, `roughness`, `clearcoat`, `clearcoat_roughness`, `emissive`, `emissive_color`, `opacity`, `texture`
and `unlit`. An empty field stays as it came from the model, and a part named explicitly wins over `"*"`. The materials
library in MATERIALS.md (Caio) uses the same format.

- **Script:** `set_material(id, part, #{...})` merges the fields and `reset_material(id, part)` goes back to the original.
  Changes right away, without reloading the model.
- **Lights:** they are normal components (child object with `light`); the script turns them on with `tween(id, "intensity", ...)`.
- **LEVE:** only works when the component changes or the model finishes loading. Parts with the same source and
  the same fields share the material.
- **Later (item 5, project shader):** color mask and image layers on top of the material.

Neutral proof: `test_scenes/materials`, a lamp generated by `generate.py` (base, stem, shade, bulb, glass).
The `main` scene switches 6 looks in 4.5 s (photo `docs/img/effects/materials_parts.jpg`). The `many` scenes
(30 lamps with materials, 10 with the light on) and `many_without` (the same ones, without materials or lights) measure the cost.
The `material::tests` test runs `set_material` and `reset_material` in `forja run`, with no errors.

| 30 lamps, debug, high quality, 300 frames, median of 5 rounds (Mac load 18) | Average | Median |
|---|---|---|
| Without materials | 1.38 ms | 1.38 ms |
| With materials and 10 lights | 1.55 ms | 1.30 ms |

The difference is below 0.2 ms and within noise, far from the +1 ms target. The release measurement waits for
the Mac to have fewer builds running.

## Project shader, piece 5 (Júlio), 17/12

Generic piece (`GENERIC_PIECES.md`, item 5). A `.wgsl` file from the project folder becomes the object's material
(the shape or every part of the model): a `shader` component with `path` and `params`. The file only writes
`fn surface(s: Surface, p: Params) -> vec4<f32>`; Forja builds the rest around it (`forja_core::shader::compose`):
the input, the parameters, the fog and the camera tonemapping.

- **Input (`s`):** `position`, `normal`, `uv` (on a shape, 0 to 1 over each side, from its top left corner), `view` (direction to the camera), `camera`, `time`, `sun_dir`,
  `sun_color` (exposure already applied), `ambient` (with the light of the sky, `sky_light`), `screen` and `quality` (0 low, 1 medium, 2 high). Helpers:
  `forja_light(s, color, brightness)`, `forja_noise(v2)` and `forja_hash(v2)`.
- **Parameters:** one comment line per parameter, `// @param speed float = 1 0..4 Help text`
  (types `float`, `color`, `vec2`, `vec3` and `vec4`; up to 16). In the inspector, each one shows with its name, help and
  a control for its type: a range becomes a slider, a color becomes a color picker, a vector becomes X Y Z. The scene saves only what differs from the default.
  In script, `set_shader_param(id, name, value)` accepts a number, `"#rrggbb"`, a list or `position(id)`, and only writes
  the value (it can run every frame).
- **File options:** `// @blend` makes it transparent by alpha, `// @double_sided` draws both sides and
  `// @no_shadow` removes the shadow.
- **Errors:** `check` (CLI, MCP, Problems tab) compiles the file with naga (`shader_check` feature, only in the
  editor and the CLI) and shows `file:line:column` in the user's file. With the game running, the object turns into a pink and black
  checkerboard and the Console shows the line; the other objects stay normal. Play refuses a scene with an error, as
  with scripts.
- **Live:** saving the `.wgsl` (editor, the AI through `script_write`, or another program) swaps the shader right away,
  idle or running. Each file has a fixed shader slot, and all objects using it share the pipeline.
- **Neutral examples (none built into the game):** `pulse` (pulsing color), `water` (waves and foam at the
  edge), `sky` (gradient, clouds and stars, on a sphere around the camera), `reflection` (puddle or wet floor),
  `sparkle_paint` (paint with sparkling dots; these three reflect what is around, section of 20/12), `see_through` (opens up around a point the
  script sends, for foliage or a wall between the camera and the character), `toon` (cartoon light) and `triplanar` (an
  image from three sides, with no stretching). They live in
  `crates/forja_core/library/shaders`; the component's Examples menu copies them to the project's `shaders/`.
- **AI:** `script_write` also writes `.wgsl` and returns the parameters or the error with line and column. The MCP guide
  explains the format.

Neutral proof: `test_scenes/shader`. The `main` scene shows the six examples and a plain sphere (`proof.json`); the `error`
scene switches an object to `shaders/broken.wgsl` with the game running (`proof_error.json`) and the report shows
`broken.wgsl:6:23`. Photo `docs/img/effects/shader_project.jpg`: top the showcase, bottom the warning checkerboard. The inspector with water
(`docs/img/effects/shader_inspector.jpg`) shows the file's eight parameters, each in its type's control.
Tests: `shader::tests` (header, values, assembly, error on the right line, the six examples compile),
`inspector::tests::shader_mostra_os_parametros_do_arquivo` (looking does not change the scene; a copied example becomes a file) and
`wgsl::tests` (saving the file rebuilds it; in `forja run`, a parameter from script, a wrong name and a file with an
error show up with the line).

| 200 objects, debug, high, 1280x720, 300 frames drawing every one, 3 rounds (Mac load 39) | p50 | average |
|---|---|---|
| Plain material (`many_without`) | 0.92 to 0.98 ms | 2.0 to 3.3 ms |
| Project shader, 4 examples mixed (`many`) | 0.94 to 0.98 ms | 1.6 to 1.9 ms |
| Same scene, low quality | 0.96 ms | 2.0 ms |

The difference is within noise. Loading the scene does not change either (23 to 66 ms in both). Memory: 272 bytes of
uniform per object. Checking a `.wgsl` costs 0.5 ms per file (`forja check`, debug) and only happens when it
changes. Compilation: naga already came with Bevy (same version, `Cargo.lock` only gained the link to `forja_core`),
so no new crate is compiled.

### Missing / limits
- ~~The shader does not receive shadows~~ and ~~no textures in the parameters~~: done in phase 2, item 28 (section below).
- In the packaged game (player without naga), a file with an error disappears instead of showing the checkerboard; the build's `check`
  blocks it first.
- The release measurement waits for the Mac to have fewer builds running.

## Project shader with shadows and textures, phase 2 item 28 (Júlio), 17/12
- **Sun shadow:** `s.shadow` (1 in the sun, 0 in shadow) comes from the same shadow map as the plain material, with the
  cascades and the filter of the quality level. `forja_light` already uses it, so `water`, `reflection` and the files that call
  it darken by themselves. Only a file that uses it (`forja_light` or `.shadow` in the text) reads the shadow: the others
  pay nothing.
- **Textures in the parameters:** `// @param stone texture = textures/stone.png Help` (or `= white`), up to 4 per
  file, outside the 16 numbers. The file reads it with `tex_stone(uv)` or `tex_stone_level(uv, level)` (the latter works inside
  an `if` that depends on the pixel). The image repeats at the edges and is the same one in memory for everyone who uses it. In the scene the
  value is the path; in the inspector, a file picker (empty = "No image", white); in script,
  `set_shader_param(id, "stone", "textures/other.png")` swaps the image (the old one stays on screen until the new one loads).
  A missing image: a `shader_texture` warning in Problems, the Console names the parameter, and the object turns into a pink and black
  checkerboard (the game goes on). This also applies to the packaged game, when the image fails to load.
- **`@no_shadow`** now also removes received shadows (sky, glass).
- **New example:** `textured` (repeated image, tint, sun, shadow and ambient, plus a data mask
  `shine_map` that says where the sun shines), a starting point for floors and walls.
- **Data image (`linear`):** `// @param height texture linear = textures/height.png`. Height maps, masks, normal
  maps and noise are numbers, not colors: the shader receives the value stored in the file. Bevy does not load the same
  file in two ways (the second request ignores the settings, bevy#11111), so there is a single image, and the runtime records,
  when it arrives, whether the GPU reads it as color (8-bit PNG) or not (16-bit PNG that only holds numbers); only for color images does the shader undo the
  conversion (bits in `forja_values[16].y`). Cost: one calculation per read, only on `linear` images.
  Proof: `proof_data.json` (height map, 16-bit gray) and `proof_data8.json` (planks, 8-bit), scenes `data` and
  `data8`: the same image read as data (left) and as color (right), with no light or tonemapping. Value that reached the
  shader, taken from the photo, against the file:

  | image, point | file | `linear` | without `linear` |
  |---|---|---|---|
  | planks 8-bit, (0.75, 0.75) | 0.584 | 0.591 | 0.305 |
  | planks 8-bit, (0.3, 0.6) | 0.627 | 0.631 | 0.352 |
  | height map 16-bit, (0.75, 0.75) | 0.318 | 0.319 | 0.084 |
  | height map 16-bit, (0.3, 0.6) | 0.055 | 0.058 | 0.005 |

  Photo `docs/img/effects/shader_data.jpg` (top the height map, bottom the planks).
- **PNG with 16 bits per color (20/12):** paint programs and texture libraries save them. Video cards have no color format of 16
  bits, so Bevy hands over the numbers of the file as they are, and the picture came out **too bright**, with twice the memory and no
  smaller versions for far away. Now (`image_bits.rs`) the file becomes an image of 8 bits while it is read, where it shows a color:
  a material, a model, a project shader. It keeps its 16 bits where they are numbers: the relief and the mask of a terrain, and an
  image that shaders only read as `linear`. Where one shader reads numbers in a file and something else shows it as a color, 8
  bits are right for both.

  The same orange on a box of the same photo, with a file of 8 and with one of 16 bits: before, (194, 129, 82) and (245, 200, 136) of 255;
  now both are (194, 129, 82). An image of 2048 x 2048 takes 22.4 MB of video memory, with its smaller versions, instead of 33.6 MB
  without them. A scene with 8 of them opens in 126 ms, 10 ms more than with 8-bit files (before, 8 ms more). Nothing runs per frame.

  Not covered: a material that starts to show, in the middle of the game, a file that is already open only as numbers of a shader. It
  stays with 16 bits, too bright: use two files. Test: `tests/image_bits.rs` (every use of the same image in one photo, on a common
  and on a simple graphics card).

Proof: `test_scenes/shader`, plan `proof_texture.json` on the `texture` scene (plank floor and brick wall with
`textured`; the pillar and the ball, with plain material, cast shadows on both; the blue cube starts without an image and the script
switches it to bricks; with the game running, a cube with a missing image comes in). Photo
`docs/img/effects/shader_texture_shadow.jpg`: top is frame 10, bottom is frame 55 (image swapped by the script); on the
left the checkerboard, and the report has `parameter 'image': image 'textures/nao_existe.png' doesn't exist`. In the photo, the wall in the
pillar's shadow is (79, 32, 6) against (205, 107, 59) in the sun; the floor in the ball's shadow, (84, 47, 3).
Tests: `shader::tests::textura_no_parametro` and `textura_e_sombra_compilam`, plus the inspector
(`shader_mostra_os_parametros_do_arquivo` now opens `textured` and checks the image picker).

| 200 objects, **release**, high, 1280x720, 300 frames drawing, 5 interleaved rounds (Mac load ~11) | p50 (range) | p50 median | p95 median |
|---|---|---|---|
| Plain material (`many_without`) | 1.84 to 2.99 ms | 2.16 ms | 3.03 ms |
| 4 examples mixed, with shadows where `forja_light` is used (`many`) | 1.30 to 3.14 ms | 2.24 ms | 3.13 ms |
| All with `textured`: 512x512 image and shadow (`many_tex`) | 1.19 to 3.17 ms | 2.22 ms | 2.84 ms |

The difference is within noise (+0.06 to +0.08 ms on the median; each one's range covers the others'). In debug,
3 rounds, it had been 1.92-2.41 / 2.38-2.63 / 2.33-2.56 ms. Measurement: `python3 test_scenes/shader/measure_release.py` (forja run with
`FORJA_PLAYER=target/release/forja_player`, one round goes through all 5 scenes before the next). Memory: the scene's two images
(512x512) only once, ~2 MB on the GPU; nothing per object besides the 272 bytes of uniform. Phones: the same on every
quality level (the shadow follows the sun's: on low, one 1024 cascade), like the plain material.

Missing: lamp and spotlight shadows in the shader (sun only); fog and metal reflections still use the gradient colors, not
the physical sky's (item 29). The images of shader parameters are compressed in the build like the ones of materials (20/12,
`docs/BUILD_PIPELINE.md`, section 17).

## Physical sky without over-brightening, phase 2 item 29 (Júlio), 17/12
The atmosphere (Bevy's physical sky, high quality only) came out grayish white. The cause was not exposure: the
physical sky is added on top of the background color, and the background was the horizon color, which is bright. Added up, everything ended up close
to white, and lowering exposure only made the gray darker (measured: -1, -2 and -3 exposure were still
gray). Now, with the atmosphere on, the background is black during the day and the sky is only the physical one: blue at the top, bright at the
horizon, with the same ~9000 lux sun and without touching the objects' exposure (the ground and houses look the same as with the
gradient). With the sun at the horizon (Forja's sun fades out near it), the physical sky disappears; then the background gets the gradient's
twilight color, fading in as the sun goes down, with no jump as time moves. There is no automatic
exposure correction: the Exposure field works as before, on top.

| sky at the top of the photo (RGB) | before | after |
|---|---|---|
| Day, camera looking at the road | (179, 185, 192) gray | (120, 155, 187) blue |
| Day, camera looking 35° up | (175, 184, 192) | (72, 111, 153) |

Average brightness of the whole photo (0 to 255), `python3 proof_hours.py` in `test_scenes/light` (high, 640x360):

| hour | Gradient | Atmosphere before | Atmosphere now |
|---|---|---|---|
| 6 h | 51.7 | — | 29.2 |
| 12 h | 146.9 | gray sky (photo before) | 140.8 |
| 18 h | 49.6 | — | 29.2 |
| 22 h | 40.5 | — | 43.6 |

Without the twilight background, 6 h and 18 h gave 10 (black sky). Photo `docs/img/effects/atmosphere_hours.jpg`: top the
gradient, bottom the atmosphere, at 6, 12, 18 and 22 h. Also `atmosfera_antes.jpg`, `atmosfera_depois.jpg` (scene
`atmosphere`, day) and `atmosfera_tarde.jpg` (scene `atmosphere_afternoon`). Test: `visual::tests::fundo_da_atmosfera_so_no_crepusculo`.
Cost: only the background color changed (computed together with the sky, when time moves), nothing new per frame. Measured in
release (high, 1280x720, 300 frames drawing, 5 rounds interleaved with item 28's, scene `test_scenes/light`):
gradient p50 7.32 to 9.48 ms (median 7.95, p95 9.90), atmosphere 7.82 to 8.85 ms (median 8.23, p95 9.58). The
atmosphere itself (light tables and the sky pass) costs ~0.3 ms on the median; the item 29 change costs nothing. Phones: still the gradient on medium and low.
Missing: distance fog and metal reflections still use the gradient colors (horizon), not the physical
sky's; in a scene with heavy fog, the sky's horizon and the fog may not match.

## Particles, round 2 (Sabrina), 17/12
User request: "let's implement everything" (the 8 proposed improvements).
- **Animated fire and smoke**: the image of the ready-made drawings became 8x4 (1024x512, generated by the engine). Smoke,
  fire and fireball have 8 frames each, played over the particle's life, blending between two frames
  (no jump). The flame is a tongue that ripples and thins out; the smoke curls and breaks up.
- **Light**: far from the camera, fewer come out (full up to 25 m, a quarter at 60 m, none beyond 120 m). Off screen,
  a quarter comes out and the drawing is neither built nor sorted. With no active camera (tests), everything counts.
- **Wind**: `settings.wind` and `set_wind(x, y, z)`. The air pulls the velocity on the plane; falling does not change.
- **Splash**: a spark that hits the floor splits into two smaller ones; a drop splashes.
- **Smoke with real light**: it counts the effect's own light (smoke from fire and explosions turns orange) and
  the sun's shadow (one ray per emitter; behind a building, the sun is at 25%).
- **10 new styles** (now in the data library, see below): impact, flash, sparkle, magic, heal, snow,
  leaves, fireflies, mist, smoke_jet. New drawings: leaf, four-pointed star and ring. The ring lies flat
  on the floor. Fireflies and sparkles blink.
- **Soft on any object**: with `DepthPrepass` on the camera (high quality only; André turns it on in
  visual), the drawing reads the scene depth and fades softly into walls, vehicles and buildings. Without it, only
  the floor stays soft. The ring lying on the floor is left out. Proof: the showcase's `macio` scene, with and without.
- **Gallery with thumbnails in the editor**: done (Sabrina, F26), see "Particle gallery" below.

## Effects become data (Sabrina), 17/12
Generic engine rule (AGENTS.md): no named effect lives in code.
- **Format**: `particles/<name>.particles.json` in the project, `{"aliases": [...], "layers": [{...}, ...]}`. Each
  layer has every field of `particles`, including the ones that used to be hidden: `on_floor`, `delay`,
  `on_hit` ([layer, n]), `blink`, `flat`, `follow`, `bolt`, and the new generic ones `emit_from` (object, wheels,
  wheel_slip, contacts), `rate_by_speed` (m/s for the full rate) and `inherit` (0 to 1 of the object's velocity).
- **In the scene**: `{"preset": "<name>"}` uses the file; fields written alongside change only the main layer. The name
  works without accents or capitals, and through the file's `aliases` (`emit(id, "explosao")`).
- **Where it looks**: first in the project's `particles/`, then in the library (`crates/forja_core/library/particles/`,
  22 effects with generic names). The editor copies from the library to the project when one is picked; until then, the
  library's applies, and old scenes still open (`tire_smoke` is an alias of `low_smoke`).
- **Loading**: the editor reads the folder from disk when it opens; `forja run` and phones load the whole folder
  (`load_folder`) before the scene, because the scene uses the names.
- **Library**: fire, smoke, sparks, dust, rain, explosion, water, impact, flash, sparkle, magic, heal, snow,
  leaves, fireflies, mist, lightning, low_smoke (skidding wheels), smoke_jet, flame_jet (attached jet that follows the
  object), contact_sparks (sliding contact points), ground_glow (flat patches that follow the object).
- **Proof**: `test_scenes/particles`, scene `contact` (a vehicle scraping two walls: contact sparks, glow on the
  floor, a jet and an effect from the project itself, `fast_smoke`, driven by speed) and scene `lightning`.
- **Cost**: same as before (same simulation; only where the values come from changed). Loading 22 effects: < 1 ms.

## Particle gallery (Sabrina, F26), 17/12
Design by Yasmin (`docs/DESIGN_PHASE2.md`, section 26); code in `crates/forja_editor/src/panels/effects.rs`.
- **Data in the effect file** (the game uses none of these): `names {pt, en}`, `description {pt, en}` (one
  line), `category` (`fire_smoke`, `sparks_impact`, `weather`, `magic_glow`, `ground_light`; another value or no
  value falls into "Other") and `thumbnail` (a project image shown in the gallery). All 22 in the library have a name,
  description and group.
- **Inspector**: "Style" with "See all" on the right; "From project" and "Library" groups with at most 2 rows of
  56 px squares; beyond that, the last spot becomes "+N" and opens the window. The effect in use always shows.
  A project effect gets a **Thumbnail** field (picks a project image and saves `thumbnail` in the file).
  Picking from the library copies it to `particles/` and says so in the Console ("fire copiado para particles/").
- **"Particle effects" window**: 680 wide, height fixed when it opens (80% of the screen, up to 600), search with
  focus (PT/EN name, file name, aliases and description, ignoring accents), "From project" and the 5 categories, 112 px
  cards in 5 columns with name and description, a check on the effect in use. Arrow keys move, Enter applies, ⌘F goes back to search, Esc
  closes. Clicking applies and closes (one undo step).
- **Thumbnails**: 22 from Codex at 224 px (`assets/particles/ORIGIN.md`). An effect without an image shows the dimmed
  sparkle icon; nothing drawn by code.
- **LEVE**: nothing animates. An image is only read when its card shows up and is scaled down to screen size before going to
  the GPU (112 px in the inspector, 224 in the window); it leaves memory the frame after the gallery disappears.
  Measurement (test `janela_parada_nao_pede_quadro_e_abre_rapido`, 30 effects): inspector **0.86 → 0.43 MB** (before, the
  18 images of 112 were always loaded; now only the 9 that show up); window open 0.96 MB with 5 cards in view
  (at most 4.2 MB with everything scrolled), opens in ~5 ms, and **open and idle it requests no frame** (search cursor not
  blinking, idle scrollbar invisible). Closed: 0 MB.
- **Proof**: `FORJA_FOTOS=folder cargo test -p forja_editor fotos_da_galeria_de_particulas` (inspector and empty window,
  with "fog" and with no result, in PT and EN); tests `secoes_e_busca`, `duas_linhas_e_o_mais`,
  `miniatura_propria_no_arquivo`, `toda_a_biblioteca_tem_miniatura` and the core's
  `biblioteca_tem_grupo_e_projeto_pode_ter_imagem`.
- **Left out**: animating the square on hover (Lara's F26 criterion). The design Yasmin approved is static
  (LEVE) and there is no Codex frame sheet for each effect; it waits until there is one.

## Scene depth for soft particles (André), 17/12
On **high** quality, game cameras get `DepthPrepass` (`visual::camera`); the Scene tab camera only with
`FORJA_QUALITY=high`. Medium and low go without (phones, LEVE). Depth reaches the particle shader through the
view bind group (`SetMeshViewBindGroup<0>`, key `DEPTH_PREPASS`/`MULTISAMPLED`), with no bind group of its own.
`FORJA_X_SEM_PREPASS=1` turns it off, for measuring only.

Cost: `forja run` drawing every frame at 900x1600, no window, 600 frames, high, debug, 5 interleaved rounds,
median, with other builds running (±0.3 ms noise):

| Scene | without prepass (average / p95) | with prepass (average / p95) | paired difference | memory |
|---|---|---|---|---|
| showcase `macio` (Sabrina) | 1.56 / 1.99 ms | 1.73 / 2.17 ms | +0.14 ms | 217 MB in both |
| example with vehicles (outside the repository) | 2.15 / 2.54 ms | 2.11 / 2.51 ms | +0.02 ms (noise) | 261 MB in both |

With the prepass, the fog and smoke in the `macio` scene stop cutting straight through the box and the wall.


## Baked light (piece 30, 17/12/2026, André)
Optional feature: only those who mark objects `static` and a light `baked` pay for it; a scene without `lightmaps/` stays the same (the systems do not run).
Bake: `forja_bake <project> <scene>` (or the editor button), 4 cores, deterministic; the neighborhood took 1.4 s (2.3 s since 20/12, with the light grid and the edges of the walls; the light that bounces 3 times adds 31% to it).

**Light that bounces (20/12/2026).** Each ray that hit something took the color and the direction of the first triangle of the scene, not
the ones of what it hit. A red wall gave no red to the floor beside it, and a red object that came first in the scene painted all the
rest red. Now the light that comes back is the one of what the ray hit. In `neighborhood` the light of each object goes up by 0 to 8%
(4% the middle one), and its red divided by its blue, that was 1.00 to 1.02 in all of them, goes from 0.97 to 1.11: each one gets the
color of what is around it. The images have the same size. Bake again to get it: `validate` and the editor say that a light baked before is
out of date. Test: `the_light_that_bounces_has_the_color_of_what_it_hits` in `tests/baked_light.rs`.

![A white block beside a red wall in the sun, with baked light: before, its shade is gray; now the wall paints it](img/effects/bounce.jpg)

`forja run` in release, 600 frames, 3 alternating rounds:

| Scene `test_scenes/baked_light` (257 static blocks, baked sun) | p50 | p95 | Meshes | Shadows drawn | Memory |
|---|---|---|---|---|---|
| Real-time light (no `lightmaps/`) | 1.5 to 2.9 ms | 2.4 to 3.4 ms | 102 | 24 | 173 MB |
| Baked light (3 MB in `lightmaps/neighborhood/`) | 2.6 to 3.2 ms | 3.3 to 3.9 ms | 102 | 0 | 185 MB |

On the Mac it costs ~0.5 ms of CPU in preparation; the expected gain is on the phone GPU, still without proof on a device. According to `FORJA_PERF`, the difference is render preparation (`r_preparar` 0.92 -> 1.41 ms). Status: done, optional;
missing proof on a device.

**Edges of the walls (20/12/2026).** The 6 faces of a box share one square of the image, and the light of one face showed at the edge of
the next one: a band of daylight on the inside of every wall, next to the corners. In a closed room, the inside of a wall
had 395 cd/m² in its middle and 764 at its end (the outside of the same wall has 1500); now it has 395 up to the end. In the photo, the
same wall went from 119 to 130 of 255, and now from 116 to 117. The images of `neighborhood` go from 3.15 to 3.41 MB and its bake from
1.4 to 1.7 s; nothing more per frame.
Now each face has half a point to spare all around, the blur that takes out the grain stays inside the face, and the edge of a face
takes the light of a bit further in, not the one behind the next wall. Bake again to get it: a light baked before looks as it did.

![The inside of a closed room with baked light: before, daylight at the edges of the walls; now none](img/effects/bake_edges.jpg)

**Light that bounces again and again (20/12/2026).** Each ray that hit a wall brought back the direct light of that wall and half of
the light of the sky. It was a guess: no room ever got dark, and the back of a house had as much light as its door. Now the light
bounces for real, as many times as `lightmap.bounces` in `forja.json` says (3 when it does not say; 1 = once, with no guess). The
first bounce is the one of before, with the shadows of the baked lights. Each other one casts a quarter of the rays of `samples`, takes
the light that the place it hits got in the bounce before, and is blurred twice as much, because that light changes slowly. Only what
comes in through openings and from baked lamps lights a room:
- a closed room with no lamp: its floor had 4% of the light of the lawn outside (125 against 3056), and now has 0;
- a room of 8 x 8 m lit by one window (photo below, light of the photo from 0 to 1): the patch of sun stays (0.48 to 0.44), and the
  floor and the walls far from it go from 0.05 to 0.006. The light that comes in spreads over about 40 times the area of the patch,
  and takes the color of what it hits. A lamp, `auto_exposure` or `exposure` lights it up again;
- open scenes barely change: the photo of `neighborhood` gets 2% lighter, the one of `yard` 0.1%.

The images have the same size and nothing changes per frame. The bake of `neighborhood` goes from 3.3 to 4.3 s and the one of `yard`
from 68 to 76 ms (median of 3 rounds, in turns). Bake again to get it: `validate` and the editor say that a light baked before is out
of date. Tests: `a_closed_room_gets_none_of_the_sky` and `the_light_bounces_as_many_times_as_the_project_says` in
`tests/baked_light.rs`.

What moves no longer leaves a mark in a baked shade. Where its shadow fell, it took out of the image the light of the sun that the grid
saw there, and the grid, coarser than the image, sees a bit of the sun next to the shade of a wall. Now it only takes the part of the
sun that the image has. Beside a metal ball in the shade of a wall, the floor is 0.45% darker than without the ball. The test
`metal_in_the_open_shines_as_before` now compares the same place with and without the ball: two places of the floor differ by the
grain of the bake and by the angle of the camera.

![A room lit by one window, with baked light: before, the walls and the floor far from the window are almost as light as near it; now the light comes from the patch of sun](img/effects/bounces.jpg)

### Light grid: what moves in a scene with baked light (20/12/2026)
Baked light was only on the `static` objects. In the same scene, whatever moves stayed in full sun inside the shade of a baked wall,
got the light of baked lamps through the walls, showed the sky in its shine inside a closed room, and threw no shadow on a baked floor.

- **What the bake does now:** besides the images, it saves `lightmaps/<scene>/grid.lightmap`: a box full of points over the `static`
  objects. Each point has the light that gets there from 6 sides (with the bounce: next to a red wall it is red), and how much is seen
  from there of the baked sun, of the sky and of the baked lamps. The light that comes from a wall is the one of the finished image of
  that wall: what moves is as bright as the place around it. Nothing to set up in the scene.
- **What has no baked image** (it is not `static`, or has no second UV, or uses a shader of the project) gets in each pixel: the light of
  its place instead of the flat ambient light, the baked sun and lamps only as far as they are seen from there, and the light of the
  place in its shine, with the sky only as far as it is seen. A shader of the project gets the same in `s.shadow`, `s.ambient`, `forja_lamps` and
  `forja_reflect`, without a change in the file.
- **What is baked** now takes the shadow of what moves, as deep as the shade around it: a shadow over a baked shade does not show, and
  nothing throws the shadow of a sun that does not get in. The shine of a baked light goes away in its baked shade (before, a wet floor
  shone in the shade of a wall, and a polished one inside a closed room). Decals show on it, with the light of their place (before, a
  decal over a baked floor was not drawn).
- **How far apart the points are:** `lightmap.grid` in `forja.json`, 2 m when it is not there (0 = no grid). A small scene gets them up to
  4 times closer, and a big one up to 4 times farther, so that they fit in 1/64 and in 1/8 of `lightmap.max_mb`. In a scene too big for
  that there is no grid, and the bake says so.
- **A light baked before this** looks exactly as it did. `validate` and the editor say that it is out of date (`lightmap_old`), and baking
  again brings the grid. `lightmap_no_grid` is for a fresh light without one: the scene is too big for it.
- **Limits:** the edge of the shade on what moves is as wide as the space between two points, and a wall thinner than that lets a little
  light through. The points inside such a wall take the room, so its outside can get a little of the shade of the room, in the shine
  and in the shadow of what moves. A baked model does not throw a real-time shadow on what moves any more: the grid gives its shade. Off the box of the
  `static` objects the light is the one of the open scene. In a browser there is no grid (Bevy has no light volumes there).

![The same yard with baked light, before and now: what is under the roof, behind the wall and beside the red wall gets the light of its place, and throws a shadow on the baked floor](img/effects/light_grid.jpg)

| Scene `test_scenes/baked_light`, 1080x2400 | without the grid: p50 / p95 | with it: p50 / p95 | processor per frame | file |
|---|---|---|---|---|
| `yard`, low | 1.84 / 2.17 ms | 2.15 / 2.73 ms | 2.08 → 2.12 ms | 490 KB |
| `yard`, medium | 2.89 / 3.69 ms | 3.44 / 4.31 ms | 3.13 → 3.08 ms | 490 KB |
| `yard`, high | 3.11 / 3.78 ms | 3.23 / 4.50 ms | 3.39 → 3.43 ms | 490 KB |
| `neighborhood`, medium | 2.38 / 2.74 ms | 2.76 / 3.26 ms | 2.18 → 2.26 ms | 2485 KB |
| `neighborhood`, high | 2.75 / 3.34 ms | 3.29 / 4.03 ms | 2.61 → 2.76 ms | 2485 KB |

What it costs is the shadow of the sun that a baked floor takes now, as it does in real time. In a picture of 4096 x 4096, `yard` goes
from 1.91 to 2.26 ms on low and from 2.91 to 3.64 ms on medium (in real time: 2.08 and 3.43). Of that, the shadow is 0.29 and 0.44 ms,
the reflections are 0.02 and 0.21 ms, and the light of the place is the rest. The bake of `neighborhood` takes 2.3 s, 0.6 of them for
the grid. `"grid": 0` takes all of it away. Tests: `tests/light_grid.rs` (a yard, a night with lamps and a closed room, each one with and without the grid) and
`bake_grid.rs`.

**Points inside walls (20/12/2026).** A point of the grid that falls inside a wall, a floor or a ceiling takes the light of a place right
outside it. It took the nearest side, and a wall halfway between two points has both sides at the same distance: often it was the
outside, and a closed room got the sky in the shine of its floor and of its ceiling, most of all where they meet the walls (a bluish
line on medium and high, where there is a sky to shine). Now it takes the side with something under it (never the empty space under
the world) that is the most closed in. The surfaces also read the grid half a point off them along their normal (it was a quarter of
a point, and a mirror read it along the way it looks): a wall, a floor or a ceiling halfway between two points reads none of the
points inside it, so a roof does not get the dark of the room under it.

![A room with a window, before and now: the blue line where the left wall meets the floor and the ceiling is gone, and the ceiling no longer shines with the sky](img/effects/grid_walls.jpg)

| What | before | now |
|---|---|---|
| Closed room of the tests, medium: blue over red and green where the walls meet the floor and the ceiling (4 places) | 0.0017 to 0.0046 | 0 |
| Room with a window, 960x540: bluish pixels out of the window, high / medium / low | 1355 / 1378 / 0 | 0 / 0 / 0 |
| The same picture on high: whole / band of the ceiling | 0.106 / 0.142 | 0.100 / 0.123 |
| Bake of `yard` / `neighborhood` (release, median of 3) | 51 ms / 2.62 s | 55 ms / 2.74 s |

Each frame does the same three reads of the grid, and the files are the same size. To choose the side, a quick look with 32 rays says
whether a place is open and how much sky it sees; only the side it takes gets the full look. Tests: `bake_grid.rs` (the points inside
a wall take the room, the ones inside the ground take the air above it) and `tests/light_grid.rs` (no blue where the walls of the
closed room meet the floor and the ceiling).

## U5 Light, part 1: lamps and spotlights with shadows in the project shader (Júlio), 18/12
- **What changed:** `forja_light` (used by `textured`, `water`, `reflection` and any project file) now also adds the
  lamps (point) and spotlights that touch the pixel, each with its own shadow, from the same shadow maps as the plain
  material. Files that already exist get it without any edit. This closes the gap noted in item 28.
- **Two engine functions for any file** (and for the shader graph, U6, agreed with Sabrina):
  - `forja_lamps(s, diffuse, spec, gloss) -> vec3<f32>`: the sum of the lamps and spotlights, with shadows and exposure.
    `diffuse` is the matte color, `spec` the shine color (0.04 for plastic, the base color for metal), `gloss` 0 = rough,
    1 = mirror. (`smooth` is a reserved word in WGSL, so the name is `gloss`.)
  - `forja_reflect(s, dir, gloss) -> vec3<f32>`: what the surroundings reflect in a direction: the reflection probe
    that covers the pixel (part 2), else the camera's sky cube (medium and high), else the ambient color (low).
  - No new field in `Surface`. `@no_shadow` also turns off the lamp shadows (the light still comes).
  - `forja_lit(s, base, metal, gloss)` (Sabrina's, for the shader graph): sun with shadow, ambient, lamps and the
    reflection with Fresnel, like a plain material with metallic and roughness. It also reads the sun shadow.
- **How:** Bevy's light clusters: the shader reads which lights touch the pixel's cluster and walks only those. A pixel
  with no lamp near it reads one number and skips the loop.
- **Shadow budget per quality** (`visual::shadow_budget`): low none (as before); medium (phone) 1 lamp and 2
  spotlights; high 4 and 4. Before, lamps had a shadow only on high and spots had no limit. The ones nearest to the
  camera keep the shadow; the others still light, without a shadow, and the Console says which, once:
  `warning: these lights without shadow on medium quality (limit: 1 lamps and 2 spots with shadow; the nearest to the camera keep it): ...`.
  Test: `visual::tests::sombra_das_lampadas_pelo_limite_da_qualidade`.
- **Fade for the camera (Renan, U9):** `wgsl::set_fade(world, mesh_entity, alpha)` multiplies the alpha the file returns
  (`forja_values[16].z` = 1 - alpha) and turns blending on while alpha < 1; 1 goes back to the file's mode. Test
  `wgsl::tests::fade_liga_mistura_e_volta`.

Proof: `test_scenes/shader`, scene `lamps` (night; left half with `textured`, right half with the plain material and
the same colors; a lamp between two pillars, a spotlight over each ball). Photos
`docs/img/effects/u5_lamps_before.jpg` (before: the left half is dark, only ambient) and `docs/img/effects/u5_lamps.jpg`
(after). Mirrored points in the photo (left = project shader, right = plain material):

| point | left | right |
|---|---|---|
| floor lit by the lamp | (137, 56, 0) | (143, 60, 1) |
| wall in the pillar's shadow | (0, 2, 5) | (0, 1, 2) |
| floor in the ball's shadow | (8, 3, 0) | (9, 3, 0) |
| floor under the spotlight | (54, 29, 2) | (55, 29, 3) |
| wall lit by the lamp | (89, 51, 6) | (90, 52, 5) |

Cost, **release**, high, 1280x720, 300 frames drawing, 5 interleaved rounds (before and after players in clean clones;
`python3 test_scenes/shader/measure_ab.py 5 <before> <after> many_without many_tex many_tex_lamps many_without_lamps`):

| 200 objects | before p50 median (range) | after p50 median (range) |
|---|---|---|
| plain material, sun (`many_without`) | 2.10 ms (1.59 to 2.81) | 1.96 ms (1.65 to 2.42) |
| all `textured`, sun (`many_tex`) | 1.97 ms (1.63 to 2.83) | 2.17 ms (1.23 to 2.33) |
| all `textured`, 4 lamps with shadows (`many_tex_lamps`) | 6.95 ms (5.45 to 7.98), lamps did not light the shader | 6.74 ms (6.00 to 8.44) |
| plain material, 4 lamps with shadows (`many_without_lamps`) | 6.93 ms (6.67 to 7.54) | 6.67 ms (6.05 to 7.25) |

Scenes without lamps: within noise (the ranges overlap). With lamps, the project shader now costs the same as the plain
material (6.74 against 6.67 ms). The ~4.7 ms of the 4 lamps is the cube shadows (each lamp draws the 200 objects 6
times), the same before and after: that is why medium keeps only 1 lamp. Memory: nothing new per object; the lamp
shadow textures are the ones Bevy already had (1024 per cube face on high, 512 on medium).

## Cameras like Cinemachine, U9 (Renan), 18/12
- **Virtual cameras** (`virtual_camera` on any object): the active one with the highest priority takes the game camera,
  blending position, rotation and lens over `blend` seconds with `curve` (without them, the scene's `camera_blend` and
  `camera_curve`). Priority 0 or less = standby. `camera_priority(id, n)`, `camera_use(id[, s])` (ahead of the
  priorities; "" gives back), `timeline.cameras` (marks), `set_visible(id, false)` turns one off. Without `kind` the camera
  stands where the object is (child of a car moves with it) and looks at `target`; with `kind` it is a ready-made shot.
- **Blend from a moving camera:** the camera that was on screen keeps moving during the switch; a switch in the middle
  of another starts from where the camera is.
- **Zone:** `zone` = an object whose box (position, rotation, scale) is the area; the camera only counts while the target
  (or whoever the game camera follows) is inside.
- **Target never hidden:** `see_through` (camera_rig and virtual_camera) fades what is between the camera and the target
  to `see_through_alpha` in 0.2 s and back; tag `never_fade` keeps an object solid; `collide` moves closer instead.
  Looks 10 times per second (one ray, up to 8 objects). Each faded mesh gets a copy of its material while faded; the
  original comes back at the end (unless something else changed the material meanwhile). Project shader (`shader`)
  meshes fade through `wgsl::set_fade` (Júlio): all parts of an object share that material and fade together.
- **Shake from a point:** `shake_at(id, name | strength, [seconds,] radius)`: full strength with the camera on the
  object, nothing beyond the radius.
- Scene view: each virtual camera shows its frame; while playing the one in charge stands out; selected, the line to
  the target and the zone box.

Cost (`forja run`, debug, no window, 600 frames, M5 Max with other builds running):

| Scene | camera ms/frame | frame avg (median of runs) |
|---|---|---|
| Without the feature (copy of `test_scenes/camera` with no virtual camera and no see_through), before | 0.004 | 1.20 ms (5 runs) |
| Same scene, after | 0.004 | 1.14 ms (5 runs, noise) |
| `test_scenes/camera` (`proof.json`: 3 cameras, timeline, zone, see-through, shake_at; 13/13 expect) | 0.007 | 2.22 ms (drawing 8 photos) |
| `test_scenes/camera` `many` (200 boxes with collider, see_through on) | 0.006 (check + fade) | 1.31 ms (3 runs) |
| Same, see_through off (collide moves closer) | 0.005 | 1.20 ms (3 runs) |

Without virtual cameras and without see_through nothing new runs: the system that turns on the cinema camera and the
fade system have run conditions; the camera only checks an empty query.

## Shader graph, U6 (Sabrina), 18/12
A project shader built from connected blocks, like Unity's Shader Graph, with no change to the runtime or the build: the
graph (`shaders/<name>.shadergraph.json`, `forja_core::shader_graph`) generates the same `.wgsl` of piece 5, with the
`// @param` lines and `fn surface`, and the object changes live in the Scene. Design: Yasmin
(`DESIGN_UNITY_PARITY.md` §3); lighting: `forja_lit(s, base, metal, gloss)`, agreed with Júlio (sun, lamps and
spotlights with their shadows, reflection probe or sky; U5).
- **Blocks** (`KINDS`, 58): input (UV, position, normal, camera direction and position, time, screen, sun, ambient, color
  of the points; for Move points: position in the object, place of the object, wind),
  parameter (number, color, vector 2/3/4, texture with "Data" for `linear`), constant, math (add to remap, dot,
  length, distance, normalize, split, combine), noise and random, fresnel, sample texture, tile and offset, scroll
  over time, rotate UV, and one output (base color, emission, metal, smoothness, transparency, normal, move points; options
  unlit, transparent, cutout, two sides, no shadow, reach). Types float, vec2, vec3, vec4 and texture: a number fits any vector, math
  follows the widest input, a vector does not go into a number in the editor (tooltip "Use Split") and a texture only
  goes into "Sample texture". Blocks that do not reach the output generate no code (55% in the editor); parameters
  always go into the header, so the Inspector shows all of them and `set_shader_param` changes them by name.
- **Errors:** the graph is checked (unknown block, missing output, loop, repeated name, more than 16 parameters or 4
  textures) and then the `.wgsl` is compiled with naga as in piece 5; a compiler error on a `let nN` line points to
  block N. With an error, the graph is saved and the old `.wgsl` stays.
- **Editor:** "Shader · name" tab in the bottom panel, on the generic graph canvas `ds::graph` (grid, pan, zoom
  25-200%, node frame, pins, wires, box selection; also in `--galeria` and reusable for the Animator). Left column
  Parameters | Blocks (search in PT and EN, drag onto the canvas or double click); "Add block" with right click,
  Space or a wire dropped on the background (filtered by the type); copy, paste (also between graphs), duplicate,
  delete, undo per action, F frames, ⇧Space expands. The `.wgsl` is written 250 ms after a change ends, never during
  a drag. The Inspector's shader component has "New shader graph" (empty or one of the examples) and "Edit graph";
  the generated `.wgsl` opened in Code shows a bar with "Open graph".
- **AI:** `script_write` with a `.shadergraph.json` saves the graph and its `.wgsl` and returns the parameters, or the
  error with the `node` and the block list (`kind(inputs) -> outputs`); the MCP guide explains the format.
- **Neutral examples** (`crates/forja_core/library/shader_graphs`): water with foam, dissolve, edge light, scrolling
  image, flag.
- **Move points (20/12):** the output's last input (`displace`) takes each point of the mesh somewhere else: waves, wind, a
  flag, a pulse. The shadow, the depth and the light go with it. It generates the same `fn displace` a person would write,
  next to `fn surface`: one drawing of blocks, two functions, each one only with the blocks it needs. A block that both use is
  in both, and reads the point in one and the pixel in the other (a texture is read without its smaller versions, as there are
  no neighbor pixels). Some blocks only exist on one side (the way to the camera and the light for the colors; position in the
  object, place of the object and wind for the points): there the block gets the error, in the language of the editor. `reach`
  (empty = 1 m) is how far a point can go, and shows in the output only when something moves. A graph that moves nothing
  generates the same file as before.
- **Not in this round:** shaders for screens and particles, shared sub-graphs.

Proof: `test_scenes/shader`, plan `proof_graph.json` on the `graph` scene (`graph.py`): the graph water (left) next to
the hand-written water (right), edge light, dissolve (the script moves `amount` and the rim color by name) and the
scrolling image. Photo `docs/img/effects/shader_graph.jpg`: top frame 40, bottom frame 140.
Tests: `shader_graph::tests` (types and conversions, blocks off the output, errors on the right block, loops refused,
header read back by piece 5, save writes only on change, a wired normal, every block compiles lit, unlit and in Move points
or says why not, the examples compile and install), `shader_moves::the_blocks_move_like_the_text` in the engine (the photo of
the blocks is the photo of the text, on high and medium) and `panels::shader_graph::tests` (names in both languages; the open tab at rest does
not ask for frames, a change saves 250 ms after it ends as one undo step, closing frees the state; photos with
`FORJA_FOTOS`).

| LEVE | before | after |
|---|---|---|
| 200 planes with water, debug `forja run`, high, 1280x720, 300 frames, 5 alternating rounds (Mac load ~12): p50 median / p95 median | hand-written 2.35 / 3.12 ms | graph 2.35 / 2.97 ms (ratio 1.00; goal ≤ 1.05) |
| Shader tab closed | (no tab) | no state in memory |
| Shader tab open, editor idle | (no tab) | no frame requested (`repaint_delay` = MAX) |
| Shader tab open, water example (33 blocks) | (no tab) | 1.9 ms per frame drawn (debug, only on mouse or keyboard) |

Measurement: `python3 test_scenes/shader/measure_graph.py` (FORJA and FORJA_PLAYER choose the binaries). The release
line stays with Thaís (U11).

## U5 Light, parts 2 to 4: reflection probe, physical fog, decals (Júlio), 18/12
Proof project: `test_scenes/light` (`python3 generate_u5.py` makes the scenes). Photos in `docs/img/effects/u5_*.jpg`,
release player, high, 1280x720.

### Reflection probe (`reflection_probe`)
- **What it does:** metal and glass inside the box reflect the place (walls, floor, lamps), not only the sky. Boxes
  with a soft edge (`blend`) mix with their neighbors; outside every box, the camera's sky cube (as before).
- **Where the picture comes from:** the file `probes/<scene>/<id>.probe` (RGB9E5, 4 bytes per pixel; 128 px = 0.4 MB on
  disk). Without the file, the game photographs the box once when the scene starts, 30 frames after it opens (models and
  images arrive first). **Calculate:** in the editor, `probe::calculate(world, entity)` (button: Fernanda); without the
  editor, `forja run` with `FORJA_BAKE_PROBES=<project folder>` saves every probe of the scene and writes in the report
  `probe sala: saved probes/room/sala.probe (0.4 MB)`. MCP and `forja probes`: Caio.
- **How:** 6 cameras (one per face) children of the box, so the cube matches a box that is not a cube (Bevy reads the
  cube in the box's own space, with parallax). **One face per frame** (like Unity's "individual faces" time slicing): each
  camera is on for one frame and its photo comes back to the CPU (`ReadbackOnce`), so a capture takes 6 frames and draws
  the scene 6 times in all, never 6 in one frame. A photo that does not come back in 30 frames draws its face again. The
  faces reflect the sky as the game camera does. A capture in which a shader was still compiling (Android, Windows,
  Linux) draws its faces again once every shader is ready (see "Probe faces with the sky's reflection" below). The
  photos become one RGB9E5 cube, and Bevy filters it on the GPU (`GeneratedEnvironmentMapLight`) **once**: the extract of
  the render world says when the filter runs on the new cube, and the next frame turns it off (it waits up to 240 frames
  while a phone still compiles the filter). Then the cameras leave: nothing runs per frame.
- **The filter's diffuse part is Forja's** (`probe_filter.wesl`, a copy of Bevy's with one change, loaded in its place):
  256 samples that read the blurred levels of the cube, instead of Bevy's 1024 that read the sharp level. Against a
  reference of 16384 samples (`room_probe`, 1280x720) its worst channel is 5/255 off, Bevy's 13/255; ~1.7 ms less of the
  video card per capture here. `FORJA_X_PROBE_FILTER=bevy` puts Bevy's back, only to measure. The copy is tied to
  bevy_pbr 0.20.1: a test fails when Bevy changes version.
- **Live update (`update_every: N`):** captures again N frames after the last capture ended; the cameras stay (off)
  between captures. The Console says the cost of each capture.
- **Quality:** medium and high; low has none (as before). Phones whose GPU has no binding arrays (Bevy turns off
  per-pixel probes there): the camera takes the cube of the box it is in (`camera_fallback`). Not proven on a device; to see it
  on a computer: `"card": "phone"` in the plan of `forja run`.
- **Project shader:** `forja_reflect` reads the same probes, so `forja_lit` and the shader graph reflect the room too.
- **Memory per probe (GPU):** 128 px: source cube 0.4 MB + filtered cube with levels ~1.0 MB + diffuse 0.05 MB = ~1.5 MB;
  64 px ~0.4 MB; 256 px ~6 MB. While capturing (a few frames), 6 images of 128x128 RGBA16F (0.8 MB).
- Proof: `room` against `room_without_probe` (`u5_room.jpg`, `u5_room_without_probe.jpg`): the chrome sphere shows the
  red wall on its left, the blue wall on its right and the floor below. Sphere, left side (585-605, 320-340): (69, 20, 7)
  with the probe, (6, 12, 35) with only the night sky; right side: (36, 38, 35) against (8, 15, 36).
  Test: `probe::tests::caixa_no_lugar_e_sem_probe_na_baixa`; file format: `core::probe` tests.

### Physical fog (`fog_density`, `fog_height`, `fog_thickness`)
- `fog_density`: fog per meter, from `fog_start` on, growing like real air (exponential) and lit towards the sun.
  `fog_height`: up to this height the fog is full, above it it thins (`fog_thickness` meters to fall to about a third):
  valley mist, fog on the ground. The linear fog (`fog_end`) stays as it was when these are not used.
- **Medium and high:** one pass over the drawn scene, before the glow, the depth of field and the vignette (`fog.rs`,
  `fog.wesl`; test `fog::the_finish_goes_over_the_fog`). It reads the depth,
  finds each pixel in the world and integrates the fog along the ray in closed form (no ray marching). It covers what is
  already drawn: plain material, project shader, terrain, decals, and the sky (Atmosphere too: the ray to infinity).
- **Low:** Bevy's exponential fog in each material, same density, no height (no extra pass).
- Nothing exists when the scene does not use them.
- Proof: `valley_fog` against `valley` (`u5_valley_fog.jpg`, `u5_valley.jpg`): the valleys fill with mist and the
  peaks stay clear. Valley floor (200-260, 420-450): (122, 135, 126) with fog, (32, 74, 9) without; hill top
  (300-360, 250-270): (59, 83, 55) against (29, 66, 14).

### Decals (`decal` and `add_decal`)
- A project image projected down (the object's -Y) onto what is inside the box: floor, models and the terrain relief.
  `size` (width, reach, length), `color`, `opacity`. Images made with Codex: `test_scenes/light/textures/decals/`
  (stain, tire_mark, footprint, scorch), prompt in `scripts/assets/codex/decals/`.
- **How:** when the decal appears, the triangles inside the box are cut to it once on the CPU (terrain: the grid
  triangles of its relief under the box, because the terrain pieces have no triangles on the CPU). All decals of one image are one mesh: 100 decals
  = one draw, lit like the floor, with fog. When a model or the terrain arrives later, the decals that touch it are cut
  again. Nothing runs per frame, except while a decal fades.
- **Scripts (Caio):** `add_decal` at a point, up to a maximum per image (50 by default): past it, the oldest fades out in
  1 s.
- Every quality. Limits: a decal does not follow a receiver that moves later; skinned models do not receive.
- Proof: `room` (25 decals on both halves of the floor, project shader and plain material, plus a tire track) and
  `valley_fog` (25 decals on the terrain). Tests: `decal::tests::*` (cut to the box, the wall does not receive, the oldest
  fades).

### Costs (release, 1280x720, 300 frames drawing, 5 interleaved rounds, Mac with load ~19 from the team's builds)
`python3 test_scenes/light/measure_u5.py 5 <quality> <player>`; each scene is the room or the valley with only the piece in
question changed.

| p50 median (range) | high | medium |
|---|---|---|
| room, 2 lamps and 1 spot **without** shadow (`room_no_shadows`) | 3.62 ms (2.57 to 4.41) | 3.31 ms (2.51 to 4.02) |
| room, 2 lamps and 1 spot **with** shadow (`room_bare`) | 6.62 ms (6.27 to 8.10) | 5.26 ms (4.58 to 5.86) |
| + reflection probe (`room_probe`) | 7.24 ms (6.54 to 7.99) | 5.01 ms (4.66 to 5.38) |
| + 100 decals (`room_decals100`) | 7.12 ms (6.16 to 8.42) | 5.35 ms (4.64 to 5.75) |
| valley (`valley`) | 3.43 ms (3.09 to 3.54) | 3.26 ms (2.60 to 3.51) |
| valley with height fog (`valley_fog`) | 3.21 ms (2.83 to 3.91) | 2.87 ms (2.61 to 4.30) |

- **Lamp shadows:** +3.0 ms on high (two cube shadows of 1024 per face plus the spot), +1.95 ms on medium (the budget
  keeps 1 lamp and the spot; cubes of 512). The criterion (< 2 ms) holds on medium, the phone level; on high it does not on
  this loaded Mac. To decide: smaller cubes on high (512) or 1 lamp with shadow on high too.
- **Decision (Rodrigo, 18/12): cube of 512 on high too, and at most 2 lamps with shadow on high (spots stay 4).**
  Measured again, release, high, 7 interleaved rounds, the same player with `FORJA_X_LAMP_1024=1` for "before" (load 16
  to 21: the team's builds did not stop):

  | room, 2 lamps and 1 spot | p50 median (range) | p95 median |
  |---|---|---|
  | without shadow (`room_no_shadows`) | 2.01 ms (1.84 to 2.11) | 2.61 ms |
  | with shadow, cube 1024 (before) | 5.13 ms (4.71 to 5.68) | 6.08 ms |
  | with shadow, cube 512 (now) | 5.12 ms (4.80 to 5.52) | 5.89 ms |

  The size of the cube does not change the time: the cost is the 13 shadow views (6 faces per lamp plus the spot), each
  one a pass over the objects, about 0.24 ms each here. 512 saves GPU memory (6 faces of depth, 4 bytes per pixel: 24 MB per
  lamp at 1024, 6 MB at 512, so 18 MB less per lamp), not time. So 2 lamps and 1 spot with shadow still add ~3.1 ms on high: over the 2 ms target.
  The limit of 2 lamps on high keeps a scene with more lamps from going further; the scene of the criterion already has
  only 2. What would reach < 2 ms on high is 1 lamp with shadow (as on medium: +1.95 ms) or lamps casting shadow only
  from the objects near them.
- **Probe, 100 decals and fog:** within the noise (each range covers the base one), on both levels. Criterion "100 decals
  < 1 ms": +0.5 ms on high, +0.09 ms on medium.
- **Live probe (`update_every: 30`, `room_probe_live`):** p50 5.77 -> 6.25 ms; p95 6.93 -> 16.52 ms (the capture frames:
  the scene drawn 6 more times in one frame, plus 1.0 ms of CPU to build the cube, as the Console says). Since 20/12 a
  capture draws one face per frame: see "Probe capture, one face per frame" below.
- Memory: probe above; fog: no texture (the pass reads the depth that already exists, plus a 144-byte uniform per
  camera); decals: the image (once) and one mesh per image with the cut triangles.

### Probe capture, one face per frame (20/12)
Before, a capture drew the scene 6 times in one frame and Bevy's filter ran twice per capture. Now each face draws in a
frame of its own, the filter runs once per capture, and its diffuse part reads the blurred levels of the cube
(`probe_filter.wesl`). Release, high, 1280x576, 600 frames, 5 interleaved rounds (first round left out), both queue slots
free; main `c3f10e5` against the new player:

| `test_scenes/light` | main | now |
|---|---|---|
| `room_bare` (no probe), p50 / p95 | 1.26 / 1.39 ms | 1.24 / 1.34 ms |
| `room_probe` (one capture), largest frame | 17.37 ms | **12.99 ms** |
| `room_probe_live` (`update_every: 30`), p50 / p95 | 1.32 / 3.28 ms | 1.33 / **2.28 ms** |
| `room_probe_live`, worst frame after the first 2 s | 4.24 ms | **2.84 ms** |
| `room_probe_live`, CPU per frame (all threads) | 2.44 ms | 2.27 ms |

- **What is left in the largest frames:** the first shaders of the face cameras (`pipelines_compiled` in the report,
  with their names in `names`): 5 + 1 pipelines in the first capture (frames 29 and 30): 2 of Bevy's PBR mesh pipelines,
  tonemapping, blit and Bevy's post-processing stack, then 1 more mesh pipeline. The faces draw in HDR and the game camera
  of this scene does not, so none of them is shared. After that nothing compiles (see the next section for the second
  capture).
- **The filter pass:** the first one (frame 38 of `room_probe`) takes 4.68 ms with Forja's shader and 6.23 ms with
  Bevy's (the same player with `FORJA_X_PROBE_FILTER=bevy`, 5 rounds); later ones are under the 2.84 ms above.
- **Picture:** `room_probe` at frame 120 (1280x720) against a reference filter of 16384 samples: Forja's shader is at most
  5/255 off on any channel (10 channels over 4/255), Bevy's 13/255 (263 channels over 4/255).
### Probe faces with the sky's reflection, and every shader ready (20/12)
- **The faces reflect the sky** as the game camera does (envmap.rs): Unity's default reflection in a capture. Before, a
  face had no reflection until a live probe's second capture, where it began to see the probe itself, and 2 + 1 more
  pipelines compiled then (frames 68 and 69 of `room_probe_live`). Now the faces keep the same shaders from the first
  capture on. The sphere of `room_probe`, seen through the probe, is a little brighter (at most 30/255 in a few pixels).
- **Every shader ready:** on Android, Windows and Linux Bevy compiles a new pipeline in the background and leaves out
  whatever uses it until it is ready; on the Mac it waits. The first capture always brings new pipelines (above), so its
  photos could miss walls and keep the sky in their place, and a probe without a calculated file would keep that
  reflection. The extract of the render world counts, while a probe captures, the frames that ended with a pipeline on the
  way (waiting, compiling, or its shader file still loading). A capture with such a frame waits until a frame ends with
  none and draws its faces again: up to 3 times, and it keeps its photos after 2 s of waiting (a shader file that never
  comes). Each new try writes a line to the Console and counts in the probe report (`again`). On the Mac nothing
  changes: same frames, the same picture (0 channels differ).
- **Release, 1280x576, 600 frames, 4 interleaved rounds, both queue slots free;** `29dd6e2` (before) against the new
  player:

| `test_scenes/light` | before | now |
|---|---|---|
| `room_probe_live`, high: pipelines compiled | 9 (frames 27, 28, 68, 69) | **6** (frames 27, 28) |
| `room_probe_live`, high: frames 68 / 69 | 12.6 / 6.5 ms | normal frames |
| `room_probe_live`, high: largest frame (first capture) | 13.23 ms | 14.11 ms |
| `room_probe`, high: largest frame | 13.34 ms | 14.40 ms |
| `room_probe`, medium: largest frame | 12.47 ms | 13.62 ms |
| `room_probe_live`, medium: p50 / p95 | 1.04 / 2.01 ms | 1.04 / 2.02 ms |

- The first capture's shaders are ~1 ms longer to compile: they now include the reflection. The live probe pays it once
  instead of a second 13 ms frame.

## Render options for ports from other engines (Júlio), 18/12
Asked by the port of a 3D garage from Unity. Four generic options, each one costing nothing in a scene that does not use it.

- **`cast_shadows: false` on the object:** its mesh and model parts get Bevy's `NotShadowCaster` (also when the model
  finishes loading); child objects keep their own. It still receives shadows. Additive surfaces still cast shadows, so a
  halo or light strip takes `cast_shadows: false` too.
- **Additive blend:** `"materials": {"*": {"blend": "additive"}}` (Bevy's `AlphaMode::Add`: `dst + color × alpha`, no
  sorting by alpha; `opacity` sets how much, black adds nothing). In a project shader: `// @additive` (or
  `// @blend additive`) in the file, or `"blend"` in the `shader` component, which overrides the file; the composed
  shader sends `(rgb × a, 0)` under the `FORJA_ADDITIVE` define, because Bevy blends Add as premultiplied.
- **Render layers:** `render_layer` (0 to 31) on the object; `render_layers` on the `camera` and on the
  `reflection_probe` (empty = all). Bevy's `RenderLayers` (render_layers.rs). Once any layer is in use, every camera and light
  without its own mask gets all 32 layers (Unity's "Everything"): the editor camera, extra camera views and the lights
  keep seeing and lighting everything. Before that, nothing is inserted and the system that fills them does not run.
- **Ready-made cube in the probe:** `faces` with 6 project images (+X, -X, +Y, -Y, +Z, -Z; square, the same size, a power
  of two from 16 to 1024). They load with their pixels on the CPU, turn into the same RGB9E5 cube as a capture (taken as a
  photo with the camera's exposure; `intensity` scales it), and the images leave memory. No capture, no Calculate, and
  `update_every` is ignored. Unity's faces go in as they are when the export turns Unity's (x, y, z) into (x, y, -z):
  Bevy reads the cube with z flipped, which matches Unity's left-handed cube. A wrong image says why in the Console and
  the probe captures the place instead. GPU memory: 6 × side² × 4 bytes (128 px = 0.4 MB) plus Bevy's filtered levels,
  as a captured probe.

Proof: `test_scenes/light/generate_port.py` (scenes `port`, `port_plain`, `port_faces`; `faces_from_probe.py` turns
the probe that `port` calculated into the 6 images of `port_faces`).

![port (top left), port_plain (top right), port_faces (bottom left), sphere of port and of port_faces (bottom right)](img/effects/port_options.jpg)

- `port`: the strip makes no shadow on the wall (in `port_plain` it does); through the orange additive glow the strip
  stays white and the box shows (in `port_plain` they fade into the orange); the blue glow of the project shader adds
  light around the ring (with `"blend": "normal"` it is an opaque square); the white panel on layer 3 shows only in the
  sphere (the camera draws 0 and 2; in `port_plain` it is in front of the wall), and the pink ring on layer 2 shows in the
  camera but not in the reflection (in `port_plain` it lights the floor's reflection pink).
- `port_faces`: the sphere reflects the same as in `port` (same place and direction of the panel and the box), from the
  images; only the brightest part is clipped, because a PNG stops at 1.

Cost (release, high, 1280x720, 300 frames drawing, 5 interleaved rounds, load ~7):
`python3 test_scenes/light/measure_u5.py 5 high <player> port_plain port port_faces`

| p50 median (range) | p95 median |
|---|---|
| `port_plain` (no option) | 1.43 ms (1.34 to 1.89) | 1.71 ms |
| `port` (all four but the faces) | 1.43 ms (1.37 to 1.54) | 1.86 ms |
| `port_faces` (ready-made cube) | 1.44 ms (1.42 to 1.46) | 1.67 ms |

Within the noise. Phone: the four options work on every quality (the probe itself, as before, only on medium and high).

## Lens shift (Renan), 19/12
`camera.lens_shift: [x, y]` moves the picture on the screen without turning the camera (lines stay straight), in
screen units: 0.3 = up 15% of the screen. Unity: projection m02/m12 = -x/-y. `virtual_camera.lens_shift` blends in
the switch like the lens and goes back to the game camera's after; `camera_to` another camera takes its shift.
Script: `set_lens_shift(id, x, y[, seconds])` on the game camera or a virtual camera (on screen = now, else on its
next switch); with seconds it eases from what shows now.
- How: Bevy's own sub view (`Camera::sub_camera_view`, full size = viewport, offset = shift), so the projection
  stays perspective/2D (fov, zoom, depth of field, tapping the screen unchanged). Bevy culls with the frustum
  without the sub view; `lens_shift.rs` rebuilds the frustum with it (else objects at the shifted edge vanish).
- Cost: zero without use; the `LensShift` component only exists when the scene asks (camera, or a virtual camera
  that takes over). With it: one sub view write when the shift or screen size changes, one frustum per frame.
- Proof (`forja run`, 960 x 540, fov 60): with [0, 0.3] the sphere at the center goes up 81 px (0.3 x 270); a box
  just below the unshifted bottom edge shows whole; the one just above the new top edge is gone.
- Limit: directional shadow cascades are sized from the unshifted frustum (Bevy); with big shifts, shadows at the
  far shifted edge may cut. Not seen at 0.3.

## Exposure with tonemapping "none" (Júlio), 19/12
`visual.exposure` did nothing with `tonemapping: "none"`: Bevy's `Tonemapping::None` skips the whole tonemapping pass,
and the exposure, color and contrast live in that pass. Now "none" is Bevy's `Tonemapping::Linear`: no curve, but the
grading runs, as in Unity (exposure works with any tonemapping). Cost: the same single pass every other curve already
runs (the default, neutral, pays it too).

Proof (`test_scenes/light/generate_exposure.py`: a #808080 plane under a 1000 lux sun, seen from above; center pixel, sRGB):

| scene | before | after |
|---|---|---|
| none, exposure 0 | 92 | 92 |
| none, exposure 1 | 92 | 127 (linear 0.107 x 2 = 0.214: exactly +1 EV) |
| neutral, exposure 0 | 73 | 73 |
| neutral, exposure 1 | 116 | 116 |

## Decals on the terrain while the game draws (Júlio), 19/12
- **Crash:** `add_decal` on a scene with terrain, after the first draw, closed the game in bevy_mesh ("Mesh has been
  extracted to RenderWorld"): the cut read the triangles of the terrain pieces, which live only on the GPU
  (`RENDER_WORLD`). Unit tests never draw, so they never saw it (found by `scripts/proof-scene-swap.sh`).
- **Fix:** the cut never reads a mesh whose data already went to the GPU (`try_attribute_option`, skipped on error) and
  never cuts terrain pieces as meshes; the terrain is cut from its relief. No CPU copy of any mesh is kept.
- **Holes in the marks:** the old 12x12 grid of heights over the box sank under the drawn terrain triangles in places
  (left of the photo). Now the terrain decal uses the relief's own grid triangles, with the same split as the drawn
  piece, so every vertex of the mark is on the drawn ground (right). At most 1024 cells per decal (2048 triangles; the
  old grid was always 288); bigger boxes skip grid points. The light far versions of a piece are coarser, so far away a
  mark may still sink a little.
- **Cost:** nothing per frame (the cut happens once when the decal is made); a small mark has fewer triangles than
  before.
- **Proof with real frames:** `sh scripts/queue.sh python3 test_scenes/light/proof_decal_terrain.py target/release/forja`
  runs `valley` twice with the same bot laying 16 tire marks from frame 30 to 105, with and without `add_decal`, photos at
  60, 90 and 110. It fails on a crash, a script error, or if the marks do not darken the photo: 0.93%, 1.29% and 1.38%
  of the photo. `scripts/proof-scene-swap.sh --no-build light/valley light/valley_fog`: ok. Tests:
  `decal::tests::malha_so_na_placa_nao_derruba`, `decal::tests::terreno_usa_os_triangulos_do_relevo`.

![Tire marks on the terrain: before (grid of heights) and after (relief triangles)](img/effects/decal_terrain.jpg)

## Mipmaps on every 3D texture (Júlio), 19/12
- **Problem:** the player image was grainy: asphalt, stone sidewalks and sand "rained" in black and white and
  shimmered, and a car's paint had dark dots. Only the terrain had mipmaps; every other 3D texture had one level, so
  each far pixel picked one random texel.
- **Fix (`crates/forja_runtime/src/mips.rs`):** every image a 3D material uses (models' .glb/.gltf textures, the
  `texture` of shapes and materials, project shader textures, cloth, decals) gets the chain of smaller versions when it
  loads: 2 x 2 average in linear light (sRGB images) or plain (data), and normal maps average the directions and
  renormalize. Not UI images, particles or `pixel_art`. It goes to the video card with the image and the RAM copy is
  dropped as before (thrift.rs). KTX2 from the phone build already has its levels (Mateus, build) and only gets the
  filter. A shader texture used as a table reads `tex_<name>_level(uv, 0.0)`, always the full image (up to the size of
  the quality, see "Texture size per quality" below).
- **Each file is read once (19/12):** the first object that used an image loaded it, and each other way of using it
  (mipmaps, repeat, hard pixels) loaded the same file again, so opening a scene read each texture 2 or 3 times. Now
  `thrift::needs` says what the whole scene (or map region) asks of each image before the first read. Test
  `texture::opening_a_scene_reads_each_image_once`: reads before 3, 3, 3 and 2; now 1 each.
- **A file that changes while the game or the editor is open is new in every level (21/12):** Bevy wrote the new image over
  the texture on the video card, but only its first level, so whoever painted a texture again still saw the old one from far
  away. Now the card gets a new texture. Test `texture::an_image_that_changes_is_new_near_and_far`: before, the wall near the
  camera changed its color and the one far away did not.
- **The cores share the work (19/12):** the second level is cut in bands of 64 rows, so one big image does not wait for a
  single core, and the sums are in whole numbers. One 2048 x 2048 image on 1 core: color 6.7 -> 4.0 ms, plain values
  4.2 -> 0.7 ms, normal map 7.7 -> 3.3 ms. The pixels are the same (biggest difference 1 of 255).
- **Loading an open map, before and after these two (20/12):** 310 to 325 textures, release, Mac, 1280x576, the two
  versions in turns, 5 rounds, median: mipmaps 250 -> 51 ms in all, slowest frame of them 79 -> 14 ms, whole load
  1145 -> 1092 ms (1090-1192 before, 1072-1118 after).
- **Angled filter (anisotropic):** 4x on medium, 8x on high, off on low. With mipmaps alone a floor seen almost from
  the side blurs (middle of the photo); with the filter it stays sharp (right).
- **Cost** (release, Mac, medium, 1280x576; an open-map game scene, 286 textures):

| | before | mipmaps | mipmaps + angled filter |
|---|---|---|---|
| video memory of images (profile `images_mb`) | 548 MB | 691 MB | 691 MB |
| loading, CPU (all textures); 51 ms since 20/12, above | | 219 ms (0.76 ms each; slowest frame 73 ms) | 210 ms |
| frame p50, 1800-frame drive, 2 interleaved rounds | 13.72 ms | 14.32 ms (one noisy round) | 13.83 ms |
| frame p95 | 21.66 ms | 29.31 ms | 22.31 ms |

  +26% of image memory (+33% on the textures that got levels; UI images did not). Per frame there is no difference
  beyond the noise of the Mac under load (rounds vary by 1 ms). The video card's own time is not measured by
  `forja run` yet; the angled filter is read there.
- **Every quality**, editor and player. `FORJA_X_SEM_MIPS=1` (no mipmaps) and `FORJA_X_SEM_ANISO=1` (no angled
  filter) exist only to photograph and measure; `FORJA_X_MIPS_TEMPO=1` writes the loading time on stderr.
- **Proof:** `test_scenes/light`, scene `street` (`generate_street.py`): a long street of planks with grass and
  poles, camera low. Left: before (grainy grass, noisy far planks); middle: mipmaps only (blurred); right: mipmaps and
  the angled filter. Tests: `mips::tests::*` (checker becomes gray in linear light, normals keep length 1, repeat kept,
  filter per quality).

![Street before, with mipmaps only, with mipmaps and the angled filter](img/effects/mipmaps_street.jpg)

### Texture size per quality (20/12)
- **Problem:** a 4096 texture (common in imported models) took its full size on the video card on every quality, also
  on a phone, where medium is the default. In Unity a texture gets at most 2048 unless the game asks for more (the
  importer's default Max Size), and its Low quality halves the textures; Unreal's phone profiles do the same per
  texture group.
- **Fix (`mips.rs`, `biggest` and `keep_up_to`):** on medium a 3D texture keeps at most 2048 pixels on its biggest
  side, on low 1024, on high it stays as it came. The levels above that size are dropped when the image arrives, before
  it goes to the video card, so the file and the project do not change. It works on the levels the engine makes (PNG,
  JPG) and on the ones that come ready (KTX2 with BC7 or ASTC; on DirectX 12 these stop at a size of whole blocks). Smaller
  textures do not change. `FORJA_X_FULL_TEXTURES=1` keeps every texture at its size, only to measure.
- **Cost and gain** (release, Mac, 1280x576, the same player with the limit on and off, 2 interleaved rounds, `profile`
  `images_mb` = images on the video card; footprint = the memory macOS and the phone count):

| Scene | Quality | Images on the video card | Footprint | Frame p50 |
|---|---|---|---|---|
| One 4096 x 1536 texture (a plant sheet), seen up close | medium | 39.7 -> **15.7 MB** | 474.9 -> **433.4 MB** | 1.17 -> 1.17 ms |
| | low | 39.7 -> **9.7 MB** | 471.2 -> **424.6 MB** | 0.80 -> 0.79 ms |
| | high | 39.7 -> 39.7 MB (as it came) | 512.5 -> 512.7 MB | 1.12 -> 1.12 ms |
| Open-map game scene (PNG and JPG textures, no 3D one above 2048) | medium | 999.6 -> 999.6 MB (nothing changes) | 1,937.3 -> 1,968.0 MB (noise of ± 20 MB) | 6.34 -> 6.29 ms |
| | low | 999.6 -> **982.2 MB** (2 textures) | 1,958.5 -> 1,950.9 MB | 6.37 -> 6.37 ms |

- **The picture:** on medium the photo of the 4096 texture up close is the same, pixel for pixel (at 1280 pixels the
  video card already read the smaller levels); on low it is softer (2.1 of 255 on average). A BC7 texture of 1344 x 752
  on low (one level less, 1 MB) also draws right. Loading: the 4096 texture took 2.7 ms before and 2.9 ms after.
- Tests: `mips::tests::big_textures_start_at_a_smaller_level` (the levels kept are the same bytes, RGBA and BC7; a
  compressed texture stops at whole blocks where the card asks for them; one without levels or with missing bytes stays as
  it is).

## Smooth edges: FXAA on medium, choice per camera, SMAA and sharpening (Júlio), 19/12
- **Problem:** phones run on medium, and medium drew every edge as a staircase that trembles while moving (poles,
  curbs, car outlines). Android had nothing on high either (MSAA crashes some phones, bevy#8229).
- **Default per quality:** low nothing; medium FXAA (one pass over the finished image, before the game's screens);
  high MSAA 4x, FXAA on Android.
- **Choice per camera:** `visual.antialias` = `fxaa`, `smaa`, `msaa`, `taa` or `off` (empty = the quality's default;
  `msaa` becomes FXAA on Android; `taa` has its own section, "Smoothing over time"). `visual.sharpen` (0 to 1, CAS) gives back the detail FXAA or a reduced resolution
  softens; 0 = off. Both are in the inspector (Visual, Advanced) and are kept when a script picks a style.
- **Which is better:** on the street below, FXAA smooths the poles more than SMAA (medium preset) and costs the same;
  FXAA with sharpening 0.4 keeps the edges smooth and the texture sharp. MSAA 4x is the cleanest on high.
- **Cost**, `test_scenes/light` street (`proof_street.py`), release, Mac under load, 1280x720, p50 of 300 drawn
  frames, median of 3 interleaved rounds (min-max):

| medium | ms | high | ms |
|---|---|---|---|
| off | 3.93 (3.45-4.28) | off | 4.51 (4.34-4.73) |
| FXAA (default) | 4.10 (4.07-4.12) | MSAA 4x (default) | 4.70 (4.37-4.93) |
| SMAA | 3.96 (3.95-4.13) | SMAA | 4.62 (3.82-5.07) |
| FXAA + sharpen 0.4 | 3.48 (3.44-4.17) | | |

  Every option is within the noise of the rounds. A first measurement (scene `main`, medium, 5 rounds) at three
  screen sizes gave the same: off / FXAA / MSAA 7.68 / 7.96 / 7.95 ms at 1280x720, 8.43 / 8.61 / 8.43 at 2868x1320 and
  10.24 / 10.70 / 10.62 at 4096x2304, memory the same. **Not measured on a phone yet.**
- **Where the 4 colors live** (`one_pass.rs`, 21/12): MSAA keeps 4 colors for each pixel until the end of the picture. The solid
  objects, the sky and the see-through objects are now drawn in one pass, so on the Mac and on the iPhone those colors stay in
  the small memory inside the video card, and only the smooth picture is written. On a big map that is 42 MB less
  at 1280x576 and 181 MB less at 2560x1440, with 0.2 ms less for each frame, and the picture is the same point by point
  (`docs/BENCH.md`). On medium and low the depth stays there too, unless the fog or a blur reads it.
  - Two passes stay where something reads the picture in the middle: the shade of the corners (`ambient_occlusion`), glass, the
    sky with air, or a second camera on the same picture.
  - The memory inside the card has room for a number of triangles. When a picture has more, Metal does not draw that pass: a
    few frames come out black, once, the log says it, and from then on the 4 colors use common memory as before. On an M5 Max, at
    2560x1440, 60 million triangles still fit and 120 million did not. Not measured on a phone.
- Tests: `visual::tests::bordas_por_qualidade_e_por_escolha`, `one_pass::*`.

![Poles at 3 times their size: off, FXAA, SMAA, FXAA + sharpen 0.4, MSAA 4x](img/effects/edges.jpg)

## Sun shadow: it fades out at the end, and the scene picks the distance, 19/12
- **Problem:** the sun's shadow ended in a hard line 45 m from the camera (30 m on low), and the line walked with the
  camera: the shadow of each pole popped in already dark. The distance was also fixed: a camera more than 45 m above
  the ground had **no sun shadow at all**.
- **Fade (`crates/forja_runtime/src/shader_fix.rs`):** Bevy does not fade after the last cascade. When its shader
  (`shadows.wesl`) loads, it gets the fade: the last 20% of the distance goes to no shadow. Every material follows
  (plain, terrain, project shader), on every quality. The same file keeps the older change to the depth shader (`lod`).
  If a new Bevy changes one of them, the test `shader_fix` fails, and a game only goes back to the hard line.
- **Distance (`shadow_distance`, scene settings):** 1 to 1000 m, changes live in the editor. Empty = 30 m on low, 45 m
  on medium and 60 m on high (it was 45: with the fade, 60 keeps the full shadow up to 48 m). Above 60 m, medium and
  high use 3 cascades instead of 2, so the shadow near the camera stays as sharp. Low always has 1: longer = softer.
- **Cost**, release, Mac with other builds running, 1280x720, p50 in ms of 240 drawn frames, median of 5 interleaved
  rounds (min-max):

| | before, 45 m | fade, 45 m | fade, 60 m | fade, 100 m, 3 cascades |
|---|---|---|---|---|
| `light/street`, medium | 3.79 (3.25-4.00) | 3.96 (3.81-4.02) | 4.00 (3.83-4.02) | 4.13 (3.88-4.17) |
| `light/street`, high | 4.42 (4.41-4.51) | 4.41 (4.37-4.49) | 4.43 (4.38-4.45) | 4.56 (4.51-4.62) |
| `regions/city`, medium | 3.78 (3.75-4.15) | 3.79 (3.74-4.08) | 3.80 (3.75-4.12) | 4.17 (4.13-4.47) |
| `regions/city`, high | 4.15 (3.89-4.25) | 4.25 (3.96-4.33) | 4.26 (3.96-4.40) | 4.42 (3.40-4.54) |
| objects drawn in the shadow, `city` | 216 | 216 | 354 | 1017 |
| peak memory, `city` high | 229 MB | 229 MB | 229 MB | 231 MB |

  On low (30 m, `street`): 2.77 ms before and after. The fade and the 60 m stay inside the noise; 100 m costs 0.15 to
  0.4 ms and 2 to 3 MB. Phones use medium, where 60 m draws 64% more objects in the shadow of the city: medium keeps
  45 m until it is **measured on a phone**.
- **Small things** that this shadow misses, like a pebble or a cable: section "Contact shadows".
- **Proof:** `test_scenes/light`, scene `high_camera` (camera at 95 m, `shadow_distance` 220). The first photo is the
  scene `street` with the camera at 14 m: before, the fade, and `shadow_distance` 100. Tests:
  `visual::tests::sun_shadow_distance_follows_the_scene`, `shader_fix::tests::*` and `tests/shader_fix.rs`.

![Street from above, medium: hard end, fade, shadow_distance 100](img/effects/shadow_fade.jpg)

![Camera at 95 m, medium: before, and with shadow_distance 220](img/effects/shadow_distance.jpg)

## Render scale: the 3D drawn smaller than the screen, 20/12
- **Problem:** a phone screen has 2 to 4 million pixels, and most 3D games do not draw them all. Forja always did: when
  the graphics card was the limit, the only way out was lower quality.
- **Use:** `visual.render_scale` on the camera, 0.25 to 1 (empty = 1, full), or `set_render_scale(0.75)` in a script, for
  an options menu: it goes over the camera's, stays between scenes, and 0 goes back. 0.75 draws 56% of the pixels, 0.5
  draws 25%. The default is full on every quality.
- **How (`crates/forja_runtime/src/render_scale.rs`):** for the graphics card the camera's screen is smaller, so every
  image of the 3D (color, depth, MSAA, glow) has that size, and lamps, glass, fog, blur and project shaders need no
  change. One last pass writes the enlarged image on the real screen and draws the UI over it, at full resolution and
  without one more full-size image. Textures are read as in the full size (`MipBias`), or they would lose detail twice.
- **The enlargement (`render_scale.wesl`):** flat areas (about 90% of the screen) cost 3 reads. Where there is an edge, 12
  pixels are mixed along it and not across it, so the steps become a clean line; the result never leaves the range of
  the 4 pixels around, so there is no halo. The mix is made as the eye sees it (square root of the light).
- **With `antialias: "taa"`** the last frames fill what the small picture does not have, and this enlargement stays off: the best
  picture at 0.5 to 0.75 (section "Smoothing over time").
- **Keeps its full size:** a camera over part of the screen, or two cameras on the same screen.
- **Project shaders:** nothing to change; `tex_<name>(uv)` carries the same bias (0 at full scale).
- **Time** (Mac, release, phone screen of 1080x2400, 240 frames, middle of 5 interleaved rounds, ms per frame):

  | Scene | full | 0.85 | 0.75 | 0.5 |
  |---|---|---|---|---|
  | `light/street`, high | 5.51 | 5.44 | 5.17 | 4.52 |
  | `light/street`, medium | 5.27 | 5.18 | 4.90 | 4.34 |
  | `light/port`, medium | 5.24 | 4.83 | 4.50 | 3.82 |
  | `light/valley_fog`, medium | 4.72 | 4.66 | 4.36 | 3.87 |
  | `regions/city`, medium | 4.63 | 4.29 | 4.05 | 3.57 |
  | `regions/city`, low | 3.58 | 3.26 | 3.22 | 2.90 |

  The graphics card of this Mac is strong, so the gain is small, and at 0.85 the last pass takes part of it. Not measured
  on a phone yet.
- **Memory** (highest of the game, scale written in the scene; full, 0.75, 0.5): `light/street` high 828, 739, 674 MB;
  medium 628, 607, 591 MB; `light/port` medium 787, 775, 766 MB; `regions/city` low 573, 563, 556 MB. A script that changes
  the scale creates the images again, and for 3 frames the old ones are still there (`light/street` high: 915 MB): do it
  in a menu or when the scene starts, not all the time.
- **Without a scale, nothing of this runs:** before and after, `light/street` 5.24 and 5.21 ms, `regions/city` 4.67 and
  4.62 ms, `screens/list_and_tabs` 2.80 and 2.72 ms.
- **Looks:** the UI of `screens/list_and_tabs` is the same, pixel by pixel, at every scale. With the camera walking, the
  ground of `light/street` blinks less than at full size (mean change between two frames: 2.96 of 255 full, 1.73 at 0.75).
  Fine texture, like grass, gets softer: `sharpen` from 0.3 to 0.6 in the same `visual` brings part of it back.
- **By itself:** with `visual.render_scale_min` the scale follows the graphics card; see the next section.
- **Tests:** `render_scale::a_script_picks_the_scale`, `render_scale::a_smaller_image_shows_the_same_picture`.

![Lamps of materials/many at 3 times their size, on high: full, 0.75 and 0.5](img/effects/render_scale.jpg)

## Render scale that follows the graphics card (`render_scale_min`), 20/12
- **Problem:** one `render_scale` for every phone is wrong for most of them: the fast ones lose sharpness for nothing, and the
  slow ones are still slow. A phone also gets slower by itself when it heats up.
- **Use:** `visual.render_scale_min` on the camera, 0.25 to 1: how low the game may go by itself. 0.6 is a good start, and it
  is what a phone uses when it is empty (since 27/12: before, a game that did not ask for it was slow on a slow phone). 1 = the
  scale never changes by itself, and on a computer empty means the same. `render_scale` is the highest. A scale picked by `set_render_scale` stays fixed, and
  `set_render_scale(0)` lets it follow the card again. `render_scale()` tells the one of now, for a text in an options menu.
- **How (`crates/forja_runtime/src/auto_scale.rs`):** once per second it looks at how long the frames took, without the longest
  10% (a hitch is not a slow game), and at how much of that the game spent waiting for the graphics card. It uses no timer
  inside the card: many phones do not have one, or it is wrong.
  - Two slow seconds (less than 57 frames) with the card behind: down 0.1, or 0.2 when it is far from 60.
  - If two steps down did not make the frames shorter, the card was not the reason (a phone that saves battery at 30 frames, a
    screen of 50 Hz): back to where it was, and the next try comes 20 s later, then 40, up to 5 minutes.
  - 10 s without a slow second: up 0.1. If that is too much, down again in the next second, and the next try takes twice as long.
  - A slow processor changes nothing: the game does not wait for the card then.
- **Few changes on purpose:** each one makes the images of the 3D again. On a card that takes 28 ms at full size it stops at 0.7
  after 5 seconds and changes 12 times in the first 10 minutes (test with a made-up card). The next scene starts where this one
  stopped.
- **Where:** in the game, in the test app and in the editor's Play. Not in `forja run`, where the pictures have to be the same on
  every computer (`FORJA_AUTO_SCALE=1` turns it on, to measure).
- **A card that is slow for real (Mac, release, 2048x2048, a wall with a shader made heavy on purpose):** a frame of 28.1 ms comes
  down to 15.5 with the scale at 0.7, and one of 45.3 ms to 14.8 at 0.5. Both take about 6 seconds, and the scale stays there.
- **A fast card:** nothing changes. `light/street` on high in 4096x4096 takes 5.87 ms with a fixed scale and 5.67 with this on,
  always at 1.0, with the same 2,125 MB. Not measured on a phone.
- **Tests:** `auto_scale::tests` (slow card, slow processor, hot phone, phone that saves battery), `render_scale::the_scale_follows_the_card`.


## Smooth movement on any phone (28/12)
- **Problem:** the rules of the game run 60 times per second, and a phone draws when it can. What a script, a tween, a timeline or a
  path moves jumped one step in some frames and two in others, or none on a screen of 90 Hz. A game at 45 frames looked like it
  was at 25, and one at 90 trembled. Only the bodies of the physics were smooth.
- **Use:** nothing to set. In `forja run` and in the tests each frame has exactly one step, so there it changes nothing.
- **Movement between two steps (`glide.rs`):** each object that a step moved is shown between its last two places. The rules always see
  the real one. An object that was put somewhere else (a door, a new start) shows there at once. A still object costs nothing.
- **An even clock (`steady.rs`):** the processor starts the frames a bit early or late, and the screen shows them in even times. The
  game now moves by the usual time of the last frames. A hitch is still a hitch: the clock never hides it.
- **The beat of the screen (`rhythm.rs`, Android):** 60 pictures per second on a screen of 90 Hz stay 22, 11, 22, 11 ms. The game asks the phone
  for the beat that fits its limit (60, or the one of `set_max_fps`). When the phone cannot reach the limit, not even with a smaller
  picture (`render_scale_min`), it goes to the next even number that it reaches: 45, 40 or 30. It tries the whole limit again
  after 20 s, then 40, up to 5 minutes, and only when the processor has the time.
- **After a hitch** a phone plays at most 6 steps in a frame (15 before, which made another hitch).
- **Numbers:** an object at 6 meters per second, the worst frame against an even movement: at 40, 45, 50, 90 and 120 frames per second it was 33, 50,
  67, 100 and 100% off, now 0%. Frames that the clock called up to 20% uneven move the game by 3% at most. With 3,000 objects on the
  move it costs 0.03 ms per frame (release, this Mac). Not measured on a phone.
- **Tests:** `glide::tests`, `steady::tests`, `rhythm::tests`.

## Light of the sky: shadows that are not black (`sky_light`), 20/12
- **Problem:** in an open place the shadow was almost black. The only light in it was the flat ambient light, the same
  from every side: 300 cd/m2 against a sun of 9000 lux, about a tenth of the sun, and the tones of the camera take most
  of that away. Outside, the sky gives 15 to 20% of the sun, blue, and more from above than from the sides.
- **Light (`sky_light`, scene settings):** the sky lights the dull surfaces: the color of the top from above, the
  color of the horizon from the sides and a third of it back from the ground. 1 = like a real sky; 0 = off, as before. It
  follows the hour, `sky_color` and `horizon_color`, and adds to `ambient_brightness`. With `sky: color`, the one color
  behind the scene lights it.
- **Where it starts on:** a new project and a new scene (with 80 of ambient instead of 300). An older scene has no field
  and stays as it was: turning it on is one number.
- **How (`crates/forja_runtime/src/envmap.rs`):** Bevy already reads two small cubes of the sky per pixel, the reflection
  and the light, and Forja gave a black one for the light. Now it has 8 x 8 pixels per side with what each direction
  receives. The colors of the sky depend only on the height, so 4 numbers per color give it without summing the sky
  direction by direction: 1.4% off at most. It is painted again only when the sky changes.
- **Who gets it:** every material, project shaders (inside `s.ambient`, so the files do not change), particles, and the
  baked light. An object inside a `reflection_probe` gets the light of the probe instead. On low quality there are no
  cubes: the mean of the sky joins the ambient light of the camera, the same on every side.
- **Numbers** of the photo below, shadow against lit, light on the screen (high quality):

| | before (`ambient_brightness` 300) | `sky_light` 1, ambient 80 | low quality, before and after |
|---|---|---|---|
| ground | 5.1% | 22.4% | 3.9% and 9.2% |
| wall under the roof | 9.3% | 34.8% | 7.5% and 15.6% |
| side of the gray block | 3.8% | 15.4% | 2.1% and 6.7% |

- **Cost:** none that can be measured. A frame of a street with 84 objects takes 3.74 ms with and without it on medium, and 4.17
  against 4.06 ms on high, where the runs go from 4.00 to 4.42 (M5 Max, 1280x576, 4 rounds in turns, 20/12).
- **Proof:** `test_scenes/light`, scenes `sky_light_off`, `sky_light` and `sky_light_shader` (the same colors drawn by a
  project shader; `generate_sky_light.py` makes the three). Tests: `envmap::tests::*` (the sum against the sky direction
  by direction, the cube follows the setting, low quality), `shader::tests::*` and `tests/baked_light.rs`.

![The same scene before, and with sky_light 1](img/effects/sky_light.jpg)

## Ambient occlusion: soft shade where things touch, 20/12
- **Problem:** without a lamp or a sun with shadow right there, a box on the floor looks like it floats: nothing tells that
  the light has a hard time getting in the corner.
- **Use:** `visual.ambient_occlusion` on the camera, 0 to 1 (empty = off), and `ambient_occlusion_radius`, how far the shade
  reaches in meters (empty = 0.5; 1 to 2 for buildings). Medium and high quality; low and the Web go without it.
- **How (`crates/forja_runtime/src/ambient_occlusion.rs`):** after the solid objects and before glass, particles and
  physical fog, four small passes: one writes the distance of each point in an image of half the size, one reads that image
  around each point (8 readings on medium, 12 on high), one removes the grain without crossing the edge of an object, and
  the last one multiplies the picture. It works with MSAA, with any material, project shader or terrain, and with
  `render_scale`. No extra drawing of the scene.
- **Good to know:** it also darkens the direct light in the corner (the price of not drawing the scene twice), so from 0.5
  to 0.8 looks more natural than 1. Glass and particles do not get it. It only knows what is on the screen. A camera over part
  of the screen goes without it. A baked map (`lightmap`) already has the shade of what does not move.
- **Time** (Mac, release, phone screen of 1080x2400, 240 frames, middle of 7 interleaved rounds, ms per frame, strength 1):

  | Scene | off | on | on, radius 1.5 | on, `render_scale` 0.75 |
  |---|---|---|---|---|
  | `light/street`, high | 5.41 | 6.52 | 6.75 | 5.70 |
  | `light/street`, medium | 4.90 | 5.76 | 5.89 | 5.08 |
  | `regions/city`, medium | 4.49 | 5.13 | 5.49 | 4.31 |
  | `light/port`, medium | 4.97 | 5.75 | 6.05 | 4.67 |

  Less than 1 ms on medium, which `render_scale` 0.75 gives back, and a little more on high because of MSAA: the picture and
  the depth have 4 samples in each pixel. The first version worked out the distance from the full depth in every reading, and
  cost 1.1 to 1.3 ms on medium and 2.4 on high. Not measured on a phone yet.
- **Memory** (highest of the game, off and on): `light/street` medium 529 and 539 MB, high 721 and 732 MB; `regions/city` medium
  530 and 539 MB.
- **Without the field, nothing of this runs:** 8 scenes are the same as before, pixel by pixel, on medium and high.
- **Looks** (strength 1): the floor at the foot of a box gets 18% darker, and the shade is gone about 50 cm away. Empty flat
  ground does not change, near or far.
- **Tests:** `ambient_occlusion::it_darkens_where_things_touch_and_nothing_else`,
  `ambient_occlusion::low_quality_and_thick_fog_go_without_it`.

![The same place on high: without it, and with strength 1](img/effects/ambient_occlusion.jpg)

## Motion blur: what moves fast leaves a trail, 20/12
- **Problem:** at 60 frames per second a car that goes fast jumps from place to place, 20 pixels at a time. A film at 24
  looks smoother, because its camera keeps the shutter open while things move.
- **Use:** `visual.motion_blur` on the camera, 0 to 1 (empty = off): how long the shutter stays open, where 1 is 1/30 of a
  second. 0.3 to 0.5 looks natural. Medium and high quality; low, the Web and the editor's scene go without it.
- **How:** the depth of the picture tells where each pixel was on the last frame, when only the camera moves
  (`crates/forja_runtime/src/motion.rs`). The objects that moved on their own are drawn once more in a small pass, where they
  are and where they were, bones included; the ones that stand still cost nothing. Then one pass over the 3D picture, before the
  glow and the colors (`motion_blur.rs`), reads along the way of each pixel: 9 readings on medium, 16 on high. It knows the
  fastest thing around each place, so the trail goes over the road behind the car too, not only inside the car.
- **Good to know:** the trail has the same length at 30 and at 120 frames per second. What goes along with the camera (the car
  that it follows) stays sharp. A camera that jumps to another place, or a new shot, has no trail in that frame. Water, flags
  and shaders that move the points by themselves follow the camera.
- **Time** (Mac, release, high, 4096x2304 so that the card always works at full speed, 300 frames, middle of 4 interleaved rounds, ms per
  frame): a street where the camera walks and turns, 3.53 → 6.21, so 0.28 ms for each million pixels when all of them move; a big open
  map, where the processor decides, 9.50 → 9.69. Not measured on a phone yet.
- **Memory:** on the screen of a phone (1080x2400, high), the whole game goes from 670 to 681 MB: 4 bytes for each pixel.
- **Without the field, nothing of this runs.**
- **Tests:** `motion_blur::*` (what moves leaves a trail, what stands still does not, and neither does a jump of the camera) and
  `motion::tests`.

![A camera that goes along a street at 65 km/h: without it, and with strength 0.5](img/effects/motion_blur.jpg)

## Smoothing over time: thin lines and leaves that do not blink (`antialias: "taa"`), 20/12
- **Problem:** FXAA and SMAA see one picture and no more: a wire thinner than a pixel, a fence far away or a shiny bump blinks while
  the camera walks. MSAA looks at the edge of each triangle in 4 places, but not at what is on it: leaves and bumps go on blinking. And
  with `render_scale` below 1, what a small picture does not have is just missing.
- **Use:** `visual.antialias` = `taa` on the camera. Medium and high quality; low, the Web and the editor's scene use FXAA. `sharpen` goes on top, as always.
- **How (`crates/forja_runtime/src/temporal.rs`):** each frame looks at another place inside each pixel, and the last frames are kept
  and mixed with the new one. The depth tells where each pixel was on the last frame, and the objects that moved on their own are
  drawn once more in a small pass, bones included, as for the motion blur (`motion.rs`). What was not there a frame ago, or has
  another light now, comes back to the colors around it, so nothing leaves a ghost behind.
- **With `render_scale` below 1** what is kept has the size of the screen: the frames fill what the small picture does not have. Half the
  size with it is 1.3 to 5 times closer to the exact picture than half the size with FXAA.
- **How far from the exact picture** (the same place drawn with hundreds of samples in each pixel; mean of all the points, and the worst
  one in a thousand; 0 to 255, high):

  | | Still | Things that move | Walking along a street | Walking by trees |
  |---|---|---|---|---|
  | off | 2.20, 122 | 2.16, 122 | 1.67, 68 | 3.40, 150 |
  | FXAA | 1.41, 56 | 1.22, 55 | 1.53, 45 | 2.96, 97 |
  | SMAA | 0.80, 78 | 0.68, 50 | 1.43, 49 | 2.94, 115 |
  | MSAA 4x | **0.41, 34** | **0.39, 34** | **1.19, 28** | 3.69, 165 |
  | **`taa`** | 0.78, 34 | 1.53, 70 | 1.65, 35 | **2.40, 70** |
  | half the size, FXAA | 5.24, 172 | 5.39, 170 | 3.43, 74 | 7.73, 138 |
  | half the size, **`taa`** | **0.98, 56** | **2.79, 156** | **2.63, 57** | **3.99, 100** |

  A picture that moves is read between its pixels, so it gets a little softer than MSAA makes it. Leaves, bumps and everything at a
  smaller size win by far.
- **Good to know:** water, flags and shaders that move the points by themselves follow the camera. A camera that jumps to another
  place, or a new shot, starts again from one picture, for a few frames.
- **The photos of a plan (`forja run`) are the same in every run (21/12):** where the camera looks inside each pixel follows the number of
  the frame, and what it saw while the scene was opening stayed in the mix. A scene takes more frames to open on a busy computer, so
  with 3 other games running, 20 of 59 photos of the same plan were different (3,017 to 54,563 of 230,400 pixels). Now each scene of
  a plan starts at the same number and with nothing kept, and 89 of 89 are equal. The grain of the motion blur follows the same number.
- **Time** (Mac, release, high, 4096x2304 so that the card always works at full speed, 300 frames, middle of 4 interleaved rounds, ms per frame):

  | | MSAA 4x (the default) | `taa` | `taa`, `render_scale` 0.5 |
  |---|---|---|---|
  | A street where the camera walks and turns | 3.53 | 3.88 | 3.11 |
  | A big open map | 9.50 | 9.42 | 8.97 |

  On the map the processor decides, so the differences there are noise. Not measured on a phone yet.
- **Memory:** less than MSAA: on the screen of a phone (1080x2400, high), the whole game goes from 670 to 546 MB, and to 494 MB with `render_scale` 0.5.
- **Without it, nothing of this runs.**
- **Tests:** `temporal::*` (thin lines, half the size, no ghost behind what moves, no blinking, the same photo however long the scene
  took to open) and `temporal::tests`.

![The same scene drawn at half the size (`render_scale` 0.5), made bigger here: with FXAA, and with `taa`](img/effects/taa.jpg)

## Auto exposure: the picture gets used to the light, 20/12
- **Problem:** one exposure for the whole game is wrong somewhere. The one that looks right inside a house makes the street white, and
  the one of the street makes the house black. Eyes do not work like that: they get used to the place.
- **Use:** `visual.auto_exposure` on the camera, 0 to 1 (empty = off): how much of the difference between places is taken back. 0.5
  looks natural: a cave still looks darker than a beach. `auto_exposure_limit`: the most that it changes, in stops (empty = 3, which is
  8 times the light). `auto_exposure_seconds`: how long it takes in a brighter place (empty = 1); a darker place takes twice that.
  `exposure` goes on top. Medium and high quality; low and the Web go without it.
- **How (`crates/forja_runtime/src/auto_exposure.rs`):** one small calculation on the graphics card looks at 48 x 27 squares of the
  picture, those in the middle count more, and finds how bright it is, without the darkest 40% and the brightest 5%: a black sky or
  a lamp do not decide for the rest. The exposure goes a little closer to it, in the same frame. The number never leaves the card, so
  the processor does not wait for it.
- **Good to know:** the first picture of a scene, and the first one after a jump of the camera, are already used to their light.
  The time is the one of the game's clock: the same at 30 and at 120 frames per second.
- **A scene that is still opening (21/12):** its things arrive one after the other, and the light of the first, almost empty picture
  used to stay. A gray wall that arrived one frame late was white (1.0 instead of 0.34) when the game started, and still 0.39 a
  second later. Now each picture starts again until the clock runs.
- **Time** (Mac, release, high, 4096x2304 so that the card always works at full speed, 300 frames, middle of 4 interleaved rounds, ms per frame): a street where the camera
  walks and turns, 3.53 → 3.74; a big open map, 9.50 → 9.39.
- **Memory:** a few kilobytes.
- **Without the field, nothing of this runs.**
- **Tests:** `auto_exposure::*` (dark and bright rooms end with the same light, the limit, the time, a jump of the camera, a scene that
  is still opening).

![Inside a hall (above) and on the street next to it (below), with the same settings: without it, and with 0.6](img/effects/auto_exposure.jpg)

## Light shafts: the sun in the air, 20/12
- **Problem:** the sun lit the things and never the air between them: no rays through a window, under the trees or behind a building.
- **Use:** `light_shafts` in the settings of the scene, 0 to 1 (0 = off): how much light the air gives back. 0.3 is a light haze, 1 a
  place full of dust. With `fog_density` the air is the fog, with its height. It needs a sun with `shadows`. Medium and high
  quality; low and the Web go without it.
- **How (`crates/forja_runtime/src/light_shafts.rs`):** the way of each pixel is followed in a picture with a quarter of the size on each
  side, and at a few places of it (12 on medium, 20 on high) the shadow of the sun tells if the light gets there. Each pixel starts at
  another place, and a second pass puts the 16 starts together, without mixing what is near with what is far. The last one adds the
  light to the picture. The air sends most of the light forward, so the rays are stronger towards the sun.
- **Good to know:** the light of the air is counted as far as the shadow of the sun goes (`shadow_distance`). Only the first sun with
  shadows makes rays; lamps do not.
- **Right amount of light:** the light behind a gap in a roof was compared with the sum done by hand: 0.92 to 1.01 of it.
- **Time** (Mac, release, high, 4096x2304 so that the card always works at full speed, 300 frames, middle of 4 interleaved rounds, ms per frame): a street with fog where the
  camera walks and turns, 3.68 → 4.21; a big open map with fog, 9.46 → 9.87.
- **Memory:** on the screen of a phone (1080x2400, high), the whole game goes from 670 to 672 MB.
- **Without the field, nothing of this runs.**
- **Tests:** `light_shafts::*` (the light that comes through a gap, and how much of it) and `light_shafts::tests`.

![Holes in the roof of a hall: without it, and with `light_shafts` 1](img/effects/light_shafts.jpg)

## Contact shadows: small things touch the floor, 20/12
- **Problem:** the shadow of a light is a picture with points of some centimeters, and it starts a little away from each thing, or the
  thing would shade itself. So a pebble, a cable or the sole of a shoe had no shadow, or one that did not touch it, and looked like it floated.
- **Use:** `visual.contact_shadows` on the camera: how far each one reaches, in meters (empty = off; 0.3 works for most scenes; up to
  10). For the sun and for every lamp with `shadows`. High quality only.
- **How (`crates/forja_runtime/src/contact_shadows.wesl`):** each pixel with light walks that far to the light, over the depth of the
  picture, in up to 16 steps, and stops at the first thing in the way. What counts has to be above the plane of its own triangle, so a
  surface never shades itself: Bevy's version, left out until now, put a pattern of dots on walls that the sun barely touches. How deep the way goes into a
  thing is measured straight into its surface, so thin things seen from a low angle count too. Floors with baked light also get it.
- **Good to know:** it only knows what is on the screen. Only the front of things is in the picture, so each one counts as a third
  of that distance thick. With `antialias: "taa"` the edge gets softer. Also with an orthographic camera.
- **Time** (Mac, release, high, 4096x2304 so that the card always works at full speed, 300 frames, middle of 4 interleaved rounds, ms per frame): a street where the camera
  walks and turns, 3.53 → 4.29; a big open map, 9.50 → 9.38.
- **Memory:** nothing more: high already draws that depth.
- **Without the field, nothing of this runs.**
- **Tests:** `contact_shadows::*` (a thin plate over the floor, the wall that the sun barely touches, MSAA, FXAA, half the size, `taa`,
  orthographic) and `light_grid::a_contact_shadow_falls_on_a_baked_floor`.

![Small things on a floor, made bigger here: without it, and with a reach of 0.1 (both with `taa`)](img/effects/contact_shadows.jpg)

## Spring bones: hair, ears and tails that sway, 20/12
- **Problem:** hair, a tail, ears, an antenna or a strap only moved when someone animated them by hand, in every animation. When the
  character ran, jumped or turned around, they stayed stiff.
- **Use:** `spring_bones` next to `model`: `{"chains": [{"bone": "Tail1", "stiffness": 0.4}]}`. `bone` is the first bone of the
  chain, and the ones below it sway too. `stiffness` from 0 (a rope) to 1 (an antenna), `damping` from 0 to 1, `gravity` (0 = the pose
  already has its weight, 1 = it hangs), `wind` (the scene's wind and its own movement push it), `max_angle` in degrees, and
  `colliders`: a ball on a bone, or a capsule from one bone to another, to keep the hair out of the head. It works with every
  animation, the animator, `ik` and the ragdoll. In scripts: `set_spring(id, bone, #{stiffness: 0.2, push: [0, 3, 0]})`.
- **How (`crates/forja_runtime/src/springs.rs`):** after the animation, each bone of a chain is a rod held where the one above it ends.
  Gravity and the air push its end, a spring turns it back to the pose of the animation, and it never stretches. All the bones are
  solved together, from the tips to the body and back, at the end of each step: a bone that turns also pulls the one that holds it,
  as in a real chain, and nothing blows up however firm it is. So `stiffness` is the swing of the whole chain: about 3 swings per
  second at 0.5, with 1, 3, 6 or 12 bones, straight or bent. A frame is split in steps of up to 1/120 s, and it looks the same at
  30, 60 or 144 frames per second.
- **Good to know:** the pose of the model is the rest. A character that turns around at once, or a game that stalls, takes the
  chain along, and only the rest swings: no whip. Taken to another place at once, it starts from the pose there. A piece hung on a
  bone, without a skin, sways too. `forja run` reports `timing.spring_bones` (bones and ms per frame).
- **Time** (the engine's test build, M5 Max): 20 chains of 5 bones, 0.02 ms per frame. A model that nobody sees costs nothing, and
  a chain at rest only reads its bones.
- **Without the component, nothing of this runs.**
- **Tests:** `springs::` (the swing and the damping of the whole chain with 1 to 12 bones and bent, 300 random chains moved in three
  ways that never come apart, go past their angle or spin out of control, a rope, a fork, a ball, the frame rate, the wind, the pause)
  and `spring_bones::` (heads and an antenna in a scene, and wrong names that say what to use).

## Things held by bones: a sword in the hand, a hat on the head, 20/12
- **Problem:** the bones of a model are not objects of the scene, so nothing could be put in a hand or on a head. A sword
  stayed where it was while the arm moved, unless a script moved it each frame, one frame late.
- **Use:** an object inside the character with `bone_attachment`: `{"bone": "RightHand", "offset": [0, 0.05, 0], "rotation":
  [0, 90, 0]}`. The model of the sword can be in the same object or inside it. To take it from the back to the hand, a script
  calls `set_parent` into another object with `bone_attachment`, then `set_position` and `set_rotation` to 0.
- **How (`crates/forja_runtime/src/bone_attachment.rs`):** each frame, after the animation, the ik, the ragdoll and the spring
  bones, and before the positions of the frame are worked out, the object goes where the bone is, seen from the object with
  the model. So what is inside it moves in the same frame, without lag. The size of the bone does not count: a model made in
  centimeters would shrink what it holds to a hundredth. The scale of the object stays its own.
- **Good to know:** the name can have the prefix of Mixamo or not. When the model is swapped (`set_model`), the object looks
  for the bone with the same name in the new one; if it is not there, the errors of the game say so. In the editor, the object
  is drawn on the bone of the pose that the model has there.
- **Time:** a few multiplications per object and frame; a model that stands still changes nothing in the frame.
- **Without the component, nothing of this runs.**
- **Tests:** `bone_attachment::` (the place and the turn of the bone without its size, in the same frame as the arm; a new
  model; a wrong name; bones of other objects inside the model) and the scene `held` (a hat and a stick on a figure that
  waves, a cap on one that walks, the model swapped for one without hands).

## Layers of the animator that add: a nod, a breath or a hit on top of walking, 20/12
- **Problem:** a layer of the animator covered the layers below by its weight. To nod while walking, the nod had to be made
  with the walk inside it, once for each animation below (walk, run, stand), or it stopped the legs where its mask did not
  reach. Unity calls the missing piece a layer with "Blending: Additive".
- **Use:** `"additive": true` in a layer that is not the first: `{"name": "head", "additive": true, "mask": ["Neck"],
  "states": [{"name": "none"}, {"name": "nod", "clip": "nod"}], ...}`. Its animations add their movement to what the layers
  below do. The weight of the layer (`set_layer_weight`) and the fades between its states say how much of the movement goes
  in. In the Inspector it is the box "Add on top" of the layer.
- **How (`crates/forja_runtime/src/animator.rs`):** what is added is how far each bone went from the first frame of the
  animation: a turn is put before the turn that comes from below, a place and a size are summed. So the first frame of an
  animation made for this is the pose it starts from (standing, looking ahead), and only the difference counts. In the graph
  of Bevy the layer is a node that adds, with the layers below first and then each animation twice: stopped at its first
  frame with the weight turned negative (taken away), and playing. The first frame also goes into the layers below with a
  very small weight, so a bone that nothing below moves starts from it and does not jump to the place of the movement alone.
- **Good to know:** where the pose below is far from the first frame, the turn added is put before it, so a big nod on a
  head that already looks to the side turns a little differently from the same nod made with the head turned. Bones that
  only the layer moves stay at its first frame when the layer stops. Events and the mask work as in the other layers.
- **Time:** an animation of a layer that adds is read three times (playing, and at its first frame twice). Without
  `additive` the graph is the same as before.
- **Tests:** `animator::tests::an_additive_layer_adds_by_its_own_weight` (weights, the file, the first layer) and
  `additive_layers::` with the scene `additive`: a figure that plays "look" with "nod" in a layer that adds stands like one
  that plays "both", what the two make together worked out in `generate.py` (the head, an arm that only the nod moves and the
  hips that the nod moves); with the mask ["Neck"] only the head nods; with the layer at weight 0 it stands like the one that
  only looks.

## Sound of the place: Doppler and zones that echo, 20/12
- **Problem:** a car that passed by the camera kept the same pitch, and a cave sounded like an open field. Unity has the
  Doppler level of an Audio Source and the Audio Reverb Zone; Unreal has the same in its attenuation and reverb volumes.
- **Use:** `"doppler": 1` in `audio` (or `doppler` in the options of `play_sound`): the pitch rises while the sound and
  the camera come closer and drops while they go apart; 0 = never (the default), 1 = as in real life, more = stronger
  (validate takes up to 5). It needs a place (`far`). An object with `reverb_zone` makes the sounds in the world echo while
  the camera is inside it: `radius` (a ball) or `area` (a box that turns with the object), `fade` (meters past the edge where
  the echo fades out), `room` (0 = a small room, 1 = a huge cave), `damping` (0 = stone and tiles, 1 = curtains, plants and
  snow) and `level` (0 to 1). `reverb` in `audio` says how much of each sound echoes: empty = all for a sound with `far`,
  none for music and sounds without a place. `sound_info(n).doppler` reads the pitch the Doppler gives now.
- **How (`crates/forja_runtime/src/sound.rs`):** each frame the game works out how fast each sound with Doppler and the
  camera go (from where they were, smoothed over 0.1 s, because objects of the physics move in little jerks; a jump faster
  than 200 m/s is a cut of the camera, not a movement) and sends the mixer `(343 + camera toward) / (343 + sound away)`,
  between 0.5 and 2; the mixer changes the pitch in a ramp, without clicks. The zones blend by how far inside each one the
  camera is. The echo is Jezar's Freeverb (public domain): 8 combs and 4 all-passes on each side, fed by each voice by its
  `reverb`. It exists only while a zone is heard (about 110 KB), keeps sounding after the last voice until it dies out, and
  is let go when the camera leaves the zones.
- **Good to know:** the echo is the same for every sound in the place, by where the camera is (like Unity); a sound in a
  cave heard from outside does not echo. The pitch of a sound with Doppler follows its speed toward the camera, so a sound
  on the camera (the engine of the player's car with a following camera) does not change. `forja run` turns the cameras
  off on the frames that take no picture; the sounds are still heard from the camera in use there (before, a sound that
  moved kept the volume and muffle of the first frames, and `audio.wav` did not have them).
- **Time:** the echo costs about 24 small filters per sample of sound while a zone is heard; nothing without zones. Doppler
  is a few multiplications per sound and frame. Release, M5 Max, the scene `place` for 10 s, middle of 5 interleaved rounds,
  time of the mixer per second of sound: 0.23 ms without the zone and 0.93 ms with it for one sound; 3.68 and 4.58 ms for 32
  sounds that pass at the same time. Under 0.1% of one core, also with 32 voices.
- **Tests:** `sound::tests::doppler_rises_coming_closer_and_drops_going_away` (head on, apart, the camera moving, sideways,
  faster than sound, the smoothed speed and the jump), `sound::tests::the_echo_sounds_after_the_sound_and_dies_out`,
  `sound::tests::zones_blend_by_how_far_inside_the_ear_is` (a ball and a turned box), and `sound::` with the scene `place`
  (an engine that passes by the camera at 30 m/s: higher while it comes, lower while it goes, inside a zone that echoes).

## Characters seen small pose less often, 20/12
- **Problem:** every animated character wrote the pose of all its bones every frame, also a person 60 m away who is 30
  pixels tall on the screen. Each written bone is propagated again and sent to the video card as skin. Unreal calls the
  missing piece "update rate optimization"; in Unity each game writes it in a script.
- **Use:** nothing to set: it is on in the game, and in `run` while a camera draws. `FORJA_X_ANIM_RATE=0` poses every
  seen character every frame again (to compare); `FORJA_X_ANIM_ALL=1` also poses the unseen ones.
- **How (`crates/forja_runtime/src/offscreen.rs`):** each model is measured every 8 frames, each one on its own frame: its
  meshes as a ball around their box, from each camera, against the height the camera sees at that distance. Under 15% of the
  height of the view it poses every 1/30 s, under 7.5% every 1/20 s and under 4% every 1/15 s; to pose every frame again it
  has to grow past 17%, so one at the edge does not switch back and forth. Each model starts at its own point of the wait,
  so the work spreads over the frames. On the frames between, the link of each of its bones to the animation player points
  to no player (changed in place, nothing moves in memory): Bevy's animation step skips them, and the transforms and the
  skin after it have no new work for them. The clock of the animations, the states, the transitions and the events keep
  running every frame: only the pose waits.
- **Good to know:** a small character moves in steps of 1/15 s at most, which the eye does not see at that size. Models with
  ik, a ragdoll, spring bones or root motion pose every frame (they read the pose of the bones every frame), and so does
  everything in the editor and without a camera. The `run` report has `skipped_avg` and `skipped_max` in
  `timing.offscreen`: how many models waited for their next pose per frame.
- **Time:** see `docs/BENCH.md`, "Unseen characters stop posing".
- **Tests:** `animation_scene::small_figures_pose_less_often` with the scene `crowd_far` (12 figures walking at 6 to 60 m,
  by `model.animation` and by the animator): a box on a hand of a near one moves every frame, one on a hand of the farthest
  ones moves one frame in four, and the report counts the waits of all the rows.

## Project shader that moves the surface: wind and waves, 20/12
- **Problem:** a project shader only painted. A plant stood still in the wind, and water was a flat plate with a drawing on
  top. The way out was a skeleton per plant, or a script moving each object.
- **Use:** a second function in the same `.wgsl`, `displace(v: Point, p: Params) -> vec3<f32>`, returns how far each point of
  the mesh goes, in meters (`guide('shader')`, "Moving the surface"). The parameters are the ones of the file, so the
  inspector, `set_shader_param` and `tween` already work. It also gets the scene's wind (`settings.wind`, `set_wind`).
- **Ready examples:** `wind` (plants, vines, signs, cloth: held at one height, each object at its own moment) and `waves`
  (the water really rises, with foam on the crests and the surroundings reflected).
- **`mesh.divisions`:** cuts the plane, up to 256 pieces on each side. A plane has only 4 corners, and a wave needs points to
  bend.
- **How (`crates/forja_runtime/src/wgsl.rs`):** the file becomes two shaders, the color and the vertex step. The color, the
  depth and the shadow use the same step, so the shadow moves with the plant. The direction of the light is worked out again
  from 3 nearby points. `// @reach 2` grows the box that says if the object is on the screen.
- **No holes on high:** high quality draws the depth first and then the color only where the depth is the same. The position
  is marked `@invariant`, so the card rounds both steps in the same way. Without the mark, a cloth in the wind had holes.
- **Without `displace`, nothing changes:** Bevy's own step is used, with the same cost.
- **Good to know:** the physics does not see the movement: the collider stays where it was.
- **Time (Mac, release, 1920x1080, ms per frame, standing still / moving):** 200 equal plants (`many_moving`) 3.82 / 3.90 on
  medium and 4.18 / 4.29 on high. A sea of 160 x 160 pieces (`moving`) costs the same when it moves: 4.04 / 4.01 on medium.
- **An object with values of its own** is a separate order to the graphics card, when it moves also in each shadow. The 90 tufts of
  `moving` have 90 heights: on the Mac and the iPhone they cost about as much as equal ones since the processor orders the draws
  (11.72 → 3.98 ms on medium at 1080x2400; docs/BENCH.md, "Draws ordered by the processor"). On Android the card still orders them,
  and there a few kinds of values are better than a different one for each object. Not measured on a phone.
- **Tests:** `shader_moves::` (the picture and the shadow move), `shader::` in the core (the text of each step) and
  `validate` (reach and divisions out of range).

![Wind on the plants and waves on the water, medium quality](img/effects/shader_moves.jpg)

## Cutout: leaves, fences and grates with holes in the shadow, 20/12
- **Problem:** an image with holes (leaf, fence, grate) had only `transparent`: no depth, so one leaf could show over the
  leaf in front of it, and the shadow was the one of the whole plate.
- **Use:** `"blend": "cutout"` in the material (`materials`) or in the `shader` component, or `// @cutout` in the project
  file. A hole where the alpha is below 0.5, solid in the rest. The shadow has the same holes, and both sides are drawn.
- **Smooth edges on high:** with MSAA, the edge covers part of the samples of the pixel instead of all or nothing. Medium
  has FXAA. The Web version keeps the simple edge (WebGL2 does not let a shader pick the samples).
- **Far away (`mips.rs`, `core/texture.rs`):** an averaged image loses its thin parts, and a tree far away went bald. Each
  smaller version now keeps the same solid part as the full image, when someone uses the image with cutout. A pattern too
  small for the version (a fence far away) becomes evenly spread dots, instead of a solid wall or nothing. The compressed
  textures of `forja textures` and of the builds follow the same rule; they are made again once.
- **How:** the material uses Bevy's `Mask`; the project file gets a third shader, only for the depth and the shadow, that
  calls `surface` and opens the same holes (`wgsl.rs`, `cutter`). It is only compiled when an object uses it.
- **Good to know:** leave 2 clear pixels around the image: it repeats at the edges, so the other side would show as a thin
  line. In a project file, the alpha cannot depend on the camera or on the light, because the shadow calls it too.
- **Time (Mac, release, 1920x1080, ms per frame):** a scene full of leaves, cutout / transparent / whole plates: 6.24 / 6.51 /
  5.98 on medium, 7.66 / 6.99 / 7.31 on high, where the smooth edges cost a little. Not measured on a phone.
- **Tests:** `cutout::the_hole_is_in_the_picture_and_in_the_shadow` (the same frame drawn with a hole and built of four
  pieces), `mips::a_cut_image_keeps_its_bars_far_away`, `textures::a_cut_image_keeps_its_holes_in_every_level`,
  `shader::a_file_can_cut_holes`.

![Flowers and figures: whole image, transparent and cutout](img/effects/cutout.jpg)

## Project shader: equal objects are drawn together, 20/12
- **Problem:** each object with a project shader had a material of its own, even with the same file and the same values. The
  graphics card got one order per object: 200 equal plants were 200 orders in the picture, and 200 more in each shadow.
- **Now (`crates/forja_runtime/src/wgsl.rs`, `Shared`):** objects with the same file, values, images and options share one
  material, and the ones of the same shape are drawn in one go. Nothing to turn on, and the picture is the same. Where the
  graphics card orders the draws (Android), 1 to 2 thousand of 921 thousand pixels of balls with an image, on the edges of the
  triangles, change a little from one frame to the next (at most 40 of 255 on medium, 16 on high), as with the engine's own
  material. On the Mac and the iPhone the processor orders them (docs/BENCH.md), and none changes.
- **A value of its own:** `set_shader_param` and the camera that fades what is in front of it (`see_through`) give the object a
  copy, so the others stay as they are. A script that repeats the value the object already has writes nothing. When the fade
  ends, the object shares again.
- **For many objects:** a few kinds of values (3 heights, 4 colors) instead of a random one per object.
- **Time (Mac, release, 1920x1080, ms per frame, a material for each one / shared):** scene `many` 9.43 / 4.04 on medium and
  9.99 / 4.15 on high; with an image (`many_tex`) 5.57 / 2.18 on medium; 200 plants in the wind (`many_moving`) 14.08 / 3.83 on
  medium and 18.43 / 4.31 on high. The scene `main`, where no two objects are equal, takes the same: 3.86 / 3.87. Not measured
  on a phone.
- **Tests:** `wgsl::equal_objects_share_the_material`.

## Copies spread over an area: grass, stones, trees, 20/12
- **Problem:** a field needs thousands of tufts, and an object for each one costs too much: the scene file gets huge, and the
  processor looks at every object in every frame.
- **Use:** the component `scatter` on an object with `mesh` or `model`. The object is the model of the copies and the center of
  the `area`; `count` says how many. The same `seed` always gives the same places, on every device and in the editor.
- **Where they go:** each copy comes down on the `terrain`, or on any still collider where there is no terrain. `ground_tag`
  picks the ground by tag, `max_slope` leaves cliffs empty, `mask_image` (white = copies) leaves a path clear, and nothing grows
  inside what stands on the ground. A shape rests on its lowest point, and a model on its origin.
- **How it is drawn (`crates/forja_runtime/src/scatter.rs`):** the area is split in pieces, so what is out of the screen is not
  drawn. Up to 256 points, the copies of a piece become one mesh; above that (trees), each copy is a light object with the same
  mesh and material, and the graphics card draws them in one go.
- **Far away there are fewer:** the copies are in 4 groups, which end at 40%, 60%, 80% and 100% of `distance`, each one fading
  on its last stretch. Only the pieces that are fading pay for it: the near ones are as solid as any object. `distance` 0 = always
  all of them (trees seen from afar).
- **Follows the object:** its material, its shader (`wind` sways each copy on its own), its shadow and its render layer. In the
  editor the copies go along with the object and come down again when it stops, when the ground changes and when the mask is
  saved.
- **A color for each copy:** `vary_color` gives each one a color between the object's and the object's times this one: dry tufts
  in green grass, darker stones. The color goes in the points of the mesh (4 more bytes for each point), so the copies still
  share one material and one draw. Above 256 points, the mesh gets 3 more versions, each one with a color. A project shader
  reads it in `s.color`, which is also the color painted on the points of any model (block *Vertex color* in the shader graph).
- **Cost:** each point of a small shape takes 20 bytes for each copy, and 36 with a shader that moves the points (it has to
  know the copy it is in). 10 thousand tufts of 50 points are 10 MB, or 18 MB with wind. The copies are made out of the mesh,
  so a model that is copied keeps the pieces it needs whole in common memory (the other models keep only their points). Short
  grass looks the same without a shadow: `"cast_shadows": false` next to the `id`. Above half a million points on the screen
  at once, the Console says that it is too much for a phone.
- **The copies are only a picture:** no collision and no script. `validate` says when there is nothing to copy, when no ground is
  found, and when the object also has `collider` or `lod`.
- **`wind` got two values for leaves:** `through` (how much of the sun passes to the other side) and `dark_base` (the bottom of
  the image gets dark, as plants do near the ground).
- **Time (Mac, release, 1920x1080, ms per frame):** the scene `scatter` (16 thousand tufts in the wind, 260 stones, 220 trees)
  takes 5.78 on medium and 5.71 on high, and 4.02 and 4.28 without the copies. Not measured on a phone.
- **Against objects put by hand:** 4 thousand tufts take the same time both ways (4.31 ms: the card already draws equal objects
  in one go), but 821 objects in the world instead of 20,799, and 575 MB instead of 685 (557 without tufts).
- **Tests:** `scatter::` in the engine's photo tests (copies against the same objects put by hand, one by one) and
  `scatter`, `nav` inside the crates. Scene: `scatter` in `test_scenes/terrain` (`python3 generate_scatter.py` makes it again).

![Grass, stones and trees of the scene scatter](img/effects/scatter.jpg)

## Shader examples: cartoon light and an image from three sides, 20/12

Two more neutral examples in the component's Examples menu, copied to the project's `shaders/` like the others:

- **`toon`:** light in flat steps (1 to 5), a tint on the dark side, a hard highlight and a light edge around the object. The
  sun's shadow falls in the same flat steps. Lamps add their usual soft light.
- **`triplanar`:** lays the image from the three sides of the object, by its place in the world. The bricks keep their size
  on a wall of any size, and no UV is needed, so it also suits a rock or a model without a map. Neighbours join without a seam. The top
  can have an image or a color of its own (grass, snow, moss): `top_amount` says how much. The image stays with the world,
  so it is for objects that do not move.

Proof: `test_scenes/shader`, scene `styles` (`proof_styles.json`). Photo `img/effects/shader_styles.jpg`: the wall on the left
has the example `textured`, which squashes the same bricks; the next four have `triplanar`; the colored shapes have `toon` with
1, 2 and 3 steps. `shader::tests::exemplos_compilam` compiles every example.

One wall with the same image filling a 1080x2400 screen, sun with shadows, release, Mac, 7 rounds, median of the frame:

| Frame time | Medium | High |
|---|---|---|
| Plain material | 4.74 ms | 4.73 ms |
| `textured` | 4.00 ms | 3.94 ms |
| `triplanar` (4 image reads) | 4.33 ms | 4.25 ms |
| `toon` | 3.39 ms | 3.95 ms |

Not measured on a phone. A game that does not use them pays nothing: the examples are not in the game.

The manual for project shaders (`guide` topic `shader`) now lists `forja_lit`, `forja_lamps` and `forja_reflect`, which existed
without a description.

## Water, wet floor and sparkle paint reflect the place they are in, 20/12
- **Problem:** the examples `water` and `reflection` had the colors of a blue sky written in the file, and `sparkle_paint` had no
  reflection. At sunset the lake stayed blue-gray under an orange sky. The sun also glinted on the water and on the wet floor
  in the shade.
- **Now** the three ask the engine what is around them (`forja_reflect`): the reflection probe of the place, or else the sky of
  the scene. They follow the hour of the day and the room they are in, and the sun glints only where it shines. On low there is
  no picture of the sky, so they reflect the ambient color.
- **Values:** `water` has 3 colors (`deep`, `shallow`, `foam`), `shore` (width of the foam), `ripples`, `height`, `speed` and `shine`.
  `reflection` has the color of the `ground`, `wet` (how much of it has water), `size` of the puddles, `mirror` and `ripples`.
  `sparkle_paint` has `color`, `flakes`, their `size` and `amount`, and `varnish`. Flakes smaller than a pixel fade out, so paint
  far away does not flicker.
- **A project that already copied them keeps its own copy**, with the old names of the values. To get the new one, delete the
  file from `shaders/` and pick the example again.
- **Time (Mac, release, one plane over a picture of 4096x4096, sun with shadows, 5 rounds in turns, median of the frame, before ->
  now):**

  | Frame time | Low | Medium | High |
  |---|---|---|---|
  | `water` | 4.33 -> 4.61 ms | 4.17 -> 4.32 ms | 4.03 -> 4.34 ms |
  | `reflection` | 4.56 -> 4.53 ms | 4.69 -> 4.23 ms | 3.92 -> 4.46 ms |
  | `sparkle_paint` | 4.55 -> 4.63 ms | 4.64 -> 4.28 ms | 4.24 -> 4.31 ms |

  The water costs up to 0.3 ms more, over 6.5 times the pixels of a 1080x2400 screen. In the other two the difference goes both ways,
  and the rounds of the same file are up to 1.9 ms apart: nothing to see. Not measured on a phone.
- **Tests:** `shine::` (the three under an orange and a blue sky, in the sun and in the shade) and
  `shader::tests::exemplos_compilam`. Scene: `dusk` in `test_scenes/shader`.

![Late afternoon on medium, before and now: the lake, the wet floor and the big ball](img/effects/shine.jpg)
