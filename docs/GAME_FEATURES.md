# Game features: acceptance criteria

Version 1, 2026-12-16. Owner: Lara (Product). Split and priority: `ROADMAP.md` (Rodrigo).
Everything is proven in `forja run` (bot + `expect` + photos) and in the editor window on the Mac.

> **User decision (2026-12-16): finish the platform first.** No iPhone simulator, Android emulator or real
> device for now; nobody checks anything on them until the user asks.
> Criteria marked *(phone, later)* are kept for that return.
>
> **Exception (user, 2026-12-17):** **Test mode** on the Android emulator, in the Build app panel, is allowed
> (owner: Mateus; `UX_FLOWS.md` §16). Only for that feature. iPhone simulator and real device stay paused.

**Rule for every feature** (from the roadmap): component in the schema, functions in `script_api`, fields in the
inspector (labels up to 14 letters), texts in the catalog, a test scene and a test in `run`. This document says
**what must work for the feature to be done**, thinking of people who do not code and of the AI that builds the
game through MCP.

**Cost rule (front 0, `LIGHTWEIGHT.md`, user decision on 2026-12-16):** low CPU and memory come before any feature
here. A feature only goes in if `make lightweight` does not get worse (idle editor < 2% CPU and < 250 MB, `forja run`
< 150 MB, phone < 150 MB), and the commit shows the before and after.
What weighs the most, and how to stay light:
- **Terrain and large worlds (§7):** the most expensive in memory; texture and height map at a limited size, LOD on by default.
- **Animation (§1) and 2D (§4):** images, models and animations loaded once and shared, never one copy per object.
- **Paths (§5):** walkable area computed only when the scene changes, never every frame.
- **Screens and scrolling lists (§2):** only draws the visible items of the list.
- **Music (§11):** after idle CPU is fixed; playing must not raise CPU while the game is stopped.
- **Languages (§10):** loads only the language in use and the main one.

The "Good for" column shows examples of use in any genre.

| # | Feature | Owner | Good for |
|---|---|---|---|
| 1 | Character animation | Dev Senior | characters, creatures and drivers |
| 2 | Game screens | André (runtime), Fernanda (editor) | all: shop, level map, pause, victory, profile |
| 3 | Making money | Mateus (native), Caio (script) | all (see `MOBILE_SERVICES.md`) |
| 4 | 2D: frame by frame, flip, tile map | Dev Senior (runtime), Fernanda (brush) | 2D games and puzzles |
| 5 | Enemies that find their way | Dev Senior | enemies, crowds and computer-driven vehicles |
| 6 | Vibration | Mateus | all (combo, victory, crash) |
| 7 | Large world (terrain and LOD) | André | open worlds |

Numbering follows `ROADMAP.md`.

---

## 1. Character animation (Dev Senior, `anim.rs`)

**Story:** "My character stands still breathing, walks when I move the joystick and jumps when I tap the
button, without freezing between one and the other."

### Acceptance criteria
- [x] A `.glb` model with several animations shows the list with the file's **names** in the inspector (not numbers).
  (20/12: `inspector.rs` `clips`, names of the model, of `animations_from` and of the sets, read by `glb::animations`, the
  same list Problems shows; an old scene that kept a number shows its name.)
- [x] The script switches animation by name, with a smooth blend in seconds (e.g. 0.2 s); no visible "jump" between poses.
  (20/12: `animation_scene::switching_by_name_with_a_blend_does_not_jump`: a figure that waves and starts to walk; with
  no blend its hand jumps 1.13 m in one frame, with the 0.2 s blend the biggest step is 0.15 m, the move spread over the
  12 frames.)
- [x] Animation speed can be set from the script (walk faster when running). (`set_animation_speed`;
  `animation::speed_changes_how_long_it_takes`.)
- [x] An animation that does not loop (jump, attack) tells the script when it ends, so it can go back to "idle".
  (`play_once` and `on_animation_end(name)`, once, at the right time: `animation::script_changes_animation_and_hears_the_end`.)
- [x] A wrong animation name shows in Problems and in the Console with the list of valid names; the game does not stop.
  (`animation::wrong_name_lists_the_right_ones`.)
- [x] In `run`, the report says which animation each object is playing, and `expect` can check it. (`animations` in the
  report, `animation(id)` in `expect`; `test_scenes/animation/proof.json`.)
- [ ] 30 animated characters in the same scene at 60 fps in `forja run` and in the editor. (`run` done: `thirty`
  1.85 ms per frame at 1920x1080, `thirty_animator` 2.54 ms, BENCH.md. Missing: the editor, with
  `scripts/proof-editor.sh animation` and the Mac screen unlocked.)
- [x] Edit while playing (§15 of `UX_FLOWS.md`): changing the animation in the inspector while the game runs changes it right away.
  (The inspector sends the scene to the running game with `live::request`, the same path as `edits` in a run plan:
  `animation::changing_it_in_the_editor_while_playing`.)

**v1:** switch by name, blend, speed, end notice. **Phase 2:** blend two animations (walk + wave), visual state machine.

## 2. Game screens (André in the runtime, Fernanda in the editor)

**Story:** "I want a shop with a list of items that scrolls with the finger, a pause menu on top of the game and
a screen to type the player's name."

### Acceptance criteria: runtime
- [ ] **Image** on screen, with scaling that does not stretch the edges of buttons and panels ("9-slice").
- [ ] **Panel** with background color, rounded corners and inner margin, that groups other items and moves with them.
- [ ] A panel on top of the game **blocks touch** on what is behind it (the pause menu does not let the player jump).
- [ ] **Scrolling list**: 50 items scroll with the finger, with inertia, at 60 fps; the script receives which item was tapped.
- [ ] **Text field**: takes the computer keyboard in the editor and in `run`, gives the text back to the script when confirmed and respects a letter limit. *(phone, later)* phone keyboard.
- [ ] Everything follows the current screen rule (390 points on the short side, `anchor` + `offset`, notch safe area) and looks right on the 4 devices of the Game tab.
- [ ] Show and hide a whole screen with one script call (e.g. open the shop).
- [ ] In `run`, the bot can tap an item of the list and type in a field.

### Acceptance criteria: editor ("build the screen by dragging")
- [ ] In the Game tab, clicking a screen item selects it; dragging moves it and saves `offset`; pulling the corner changes the size.
- [ ] When dragged near a corner or the center, the item "snaps" and `anchor` changes by itself, with a guide line.
- [ ] One undo step per drag.
- [ ] Works with the game stopped and playing (edit while playing).

**v1:** image, panel, list, text field, build by dragging. **Phase 2:** automatic grid layout, entry animation for screens.

## 3. Making money

Criteria in `MOBILE_SERVICES.md` §6. The libraries are in the Android and iPhone apps since 22/12/2026 (§3.2 there); in `run`
everything is simulated (§4 there). What is left is seeing it on a phone.

---

## 4. 2D (Dev Senior in the runtime, Fernanda on the brush)

**Status:** runtime done on main (Dev Senior, e43a50c). Frame by frame and flip live inside the 2D Image (`columns`, `rows`, `fps`, `animations`, `flip_x`, `flip_y`, `pixel_art`); the map is the `tilemap` component. Script functions: `tile`, `tile_at`, `tile_center`, `set_tile`. Missing: the brush in the editor (Fernanda, after the LEVE front) and a check in the editor window.

**Story:** "My 2D character has a sheet of drawings (sprite sheet), runs both ways and walks on a map made of
tiles that I paint in the editor."

### Acceptance criteria
- [ ] **Frame by frame**: an image with several frames becomes an animation, with adjustable frames per second; the script switches sequence by name (as in §1).
- [ ] **Flip** horizontally and vertically from the inspector and from the script (face left with no new drawing).
- [ ] **Tile map**: a grid uses the tiles of a tile image (tileset); each tile type can be solid or not.
- [ ] The 2D character walks and jumps on the tile map without passing through and without "catching" on the seams.
- [ ] A 200 × 50 tile map at 60 fps in `forja run` and in the editor.
- [ ] **Brush in the editor**: pick a tile, paint, erase and bucket (fill an area); each stroke is one undo step.
- [ ] The AI paints through MCP with the same format (text rows or a list of tiles), and the change shows in the editor in < 100 ms.

**v1:** all of the above. **Phase 2:** animated tiles (water), automatic tiles that pick the right edge (auto-tile).

## 5. Enemies that find their way (Dev Senior, `nav.rs`)

**Status:** done on main (Dev Senior, e43a50c): `nav_agent` component, functions `go_to`, `follow`, `going`, `stop`, events `on_arrive` and `on_no_path`, `show_nav` in `run` and the button in the Scene that shows where you can walk (only asks for frames while computing). With terrain (item 32): walks on the relief and goes around cliffs, 20 agents in `run` and in the editor window (BENCH.md, "Enemies on terrain").

**Story:** "The guard chases me through the maze, avoiding the walls, and the people walk on the sidewalk."

### Acceptance criteria
- [ ] The walkable area is computed by itself from the still objects with Collision; a button in the editor to **see** that area on top of the scene.
- [ ] The script tells an object to go to a point or follow another object, with speed and agent "size".
- [ ] The script learns when it arrived or when there is no path.
- [ ] In `run`, an enemy leaves one corner of a maze and reaches the player without passing through a wall (test with `track` and `expect`).
- [ ] 20 agents walking at the same time at 60 fps in `forja run` and in the editor.
- [ ] Changing a wall in the editor (or while playing) recomputes the area in less than 1 s.

**v1:** paths on flat areas with ramps, follow and go to. **Phase 2:** doors and moving obstacles, agents that avoid each other.

## 6. Vibration (Mateus, native bridge)

### Acceptance criteria
- [ ] The script asks for vibration in three strengths: light, medium and strong (no need to know milliseconds).
- [ ] Turns off with a game option (the script respects the player's preference).
- [ ] On the computer and in `run`, the vibration becomes a line in the Console/report (so the bot can check it).
- [ ] *(phone, later)* On the emulator, the simulator and the device, the call reaches the native side and vibrates.

## 7. Large world (André, `terrain.rs` and LOD)

**Story:** "I want a city or a large field where the car drives freely, without the game getting slow."

### Acceptance criteria
- [ ] **Terrain** from a height image (shades of gray = height), with size in meters and maximum height.
- [ ] Terrain with at least 2 textures (e.g. grass and dirt) blended by a paint image.
- [ ] Car (`vehicle`) and character move on the terrain with the right collision.
- [ ] 1 km × 1 km terrain at 60 fps in `forja run` and in the editor.
- [x] **LOD**: a model can have lighter versions; far from the camera, it switches by itself, with no visible jump. (20/12:
  the engine also makes them by itself, `docs/BUILD_PIPELINE.md`, 17.3.)
- [ ] The city stress scene (defined by Thaís) shows in `forja bench` the drop in triangles with LOD on.

**v1:** terrain from an image, 2 to 4 textures, collision, LOD by versions. **Phase 2:** sculpt the terrain in the editor, baked light, load map chunks on demand.

---

## 8. Fade out (Caio)

Approved by Rodrigo on 2026-12-16 (proposal of this section, now items 8 to 11 of `ROADMAP.md`).

**Story:** "When I match three products, they fade away slowly instead of vanishing at once."

**Status:** script done on main (Caio, 40064c6). Missing: a check with the test scene (Thaís) and the shortcut in the inspector.

### Acceptance criteria
- [ ] `fade_to(id, target, seconds[, curve])` takes the opacity from 0 (invisible) to 1 (normal), with the same curves as `move_to` (linear, smooth, in, out, back, bounce, elastic). `alpha(id)` reads the current value.
- [ ] Works on 3D Shape, 3D Model, 2D Image, Text, Button, Bar and on game screens (§2); on a parent, the children fade together.
- [ ] `stop(id)` also stops `fade_to`. Asking for another `fade_to` replaces the previous one, as with the other movements.
- [ ] An object made invisible by `fade_to` still exists and collides; to remove it for good, the script calls `destroy` (ideally with `after`).
- [ ] Fixed opacity is the color's alpha (`#rrggbbaa`). In the inspector, the "Transparency" field (0 to 1) is only a shortcut to that alpha and also works while playing.
- [ ] In `run`, the report shows the opacity and `expect` checks it; the test scene fades 30 pieces at the same time at 60 fps.

## 9. Drag with the finger (Caio in the script, André on touch)

**Story:** "I drag the product from one shelf and drop it on another; if it does not fit, it goes back to its place."

### Acceptance criteria
- [ ] Touching an object with Collision calls `on_drag_start`; moving the finger calls `on_drag` with the position; releasing calls `on_drop(target)` with the object under the finger, or nothing (`()`).
- [ ] A quick tap without moving is still `on_tap`, with no `on_drag_start`. The threshold (a few points of distance) is the same on every device.
- [ ] The script decides what happens: follow the finger, go back with `move_to`, snap. Forja does not move the object by itself.
- [ ] Works with the mouse on the computer and in the editor's Game tab, the same as the finger.
- [ ] A screen item on top (a panel that blocks touch, §2) prevents dragging what is behind it.
- [ ] The `run` bot can drag from one object to another (`bot_drag`), and `expect` checks where it ended up.
- [ ] One finger at a time in v1. **Phase 2:** two fingers (pinch to zoom, rotate).

## 10. Languages (Caio in the core, Lara on the texts)

**Story:** "The game opens in English on the phone of someone who speaks English, and the player can switch to Portuguese in the menu."

### How it works (for game makers)
- The project gets the `languages/` folder (old projects: `idiomas/`, still read) with one file per language: `pt.json`, `en.json`, `es.json`. Each is a list of key and text, for example `"shop.buy": "Buy"`.
- Screen text and buttons can use a key instead of the text (e.g. `@shop.buy`), and the script uses `t("shop.buy")`. Texts with values use `{name}`: `t("level.n", #{n: 3})`.
- The language comes from the device. The script can switch with `set_language("en")`, read the current one with `language()` and the list with `languages()`; the player's choice is saved.
- The main language is `main_language` in `forja.json` (default `pt`). Lookup order: chosen language, then the main one, last `[key]`.
- The AI uses the `languages` (what is missing) and `language_set` (saves the texts) tools through MCP; in `run`, `"language": "en"` takes the photos in that language.

**Status:** core, script, problems, `run` and MCP done on main (Caio, e5ebff9). Missing: `@key` showing on screen and switching right away (André), device language on the phone (André and Mateus), selector in the Game tab (Fernanda).

### Acceptance criteria
- [ ] Switching the language changes right away all screen texts that use a key, without restarting the scene.
- [ ] A device language the game does not have: uses the project's main language (`forja.json`).
- [ ] A key missing in one language: shows the main language text and appears in Problems, with the list of what is missing per language. A key that exists in none: shows the key itself in brackets, never empty.
- [ ] In the editor's Game tab, a language selector shows the game in each language without touching the phone.
- [ ] In `run`, the plan picks the language, and the photos come out in it (to check that the text fits).
- [ ] The AI can list the missing keys and fill them in through MCP.
- [ ] The app name in the store per language belongs to the services (phase 2).

## 11. Music (André, after fixing idle CPU)

**Story:** "The menu music keeps playing when I enter the level and slowly changes to the level music."

### Acceptance criteria
- [x] `play_music(file)` plays in a loop, with no click at the seam. `play_music(file, seconds)` switches from the current music to the new one, lowering one and raising the other over the given time.
- [x] `stop_music(seconds)` stops slowly. Playing the same music that is already playing does not restart it.
- [x] Music keeps playing when switching scenes with `load_scene`.
- [x] `music_volume(v)` and `sound_volume(v)` are separate, from 0 to 1, and saved between launches (for the game's options menu).
- [ ] Music pauses when the app goes to the background (done, not checked on a device) and when an ad shows (`MOBILE_SERVICES.md`), and comes back after.
- [x] In `run`, the report says which music is playing and the volume; the bot needs no speaker.
- [x] Music is light: playing music does not raise CPU use while the game is stopped (André's item before this one).

---

# Generic pieces: acceptance criteria (`GENERIC_PIECES.md`)

Version 3, 2026-12-17. Plan and owners: `docs/GENERIC_PIECES.md` (Rodrigo). **User rule (`AGENTS.md`): Forja is
generic and configurable for any game, and nothing from a specific game goes into the repository** (not in the code,
not in the docs, not in the tests). The example games live outside the repository, in `../forja-exemplos`. Each item
below is a piece that serves any genre. Anything that belongs to one game only (its effects, screens, cameras and
rules) lives in that game's repository, made with scripts, data and presets on top of these pieces.

**These apply to every item T1 to T19** (on top of the rule for every feature, at the top of this file):
- [ ] **3-genre test:** the commit says in one line how a puzzle, a platformer and a racing game would use the piece.
      If only one would use it, it does not go in.
- [ ] **Generic names everywhere:** component, field, function, option, library preset, catalog text, test scene
      and example in the AI manual ("force", "joint", "material per part"), never the name of a game.
- [ ] **The library is data:** ready-made styles, materials and particles are files the editor copies into the
      project; the engine only reads the format, and the game edits its own copy. The library holds only neutral
      things.
- [ ] **Proof in a neutral test scene in `test_scenes/<nome>`** (like `test_scenes/basic`, `test_scenes/light`, `test_scenes/materials`,
      `test_scenes/screens`), which runs in `run` with `expect` and photos. The example games live outside the repository,
      in `../forja-exemplos`, and do not count as proof.
- [ ] The commit quotes `make lightweight` (and `forja bench grande` when it touches the game) before and after; it cannot
      get worse.
- [ ] The AI uses the piece through MCP with no help; the manual shows examples from more than one genre.
- [ ] A mistake by the game maker becomes a Problem and a Console line with the fix; the game does not stop.
- [ ] Phone-only features answer with a fake response in `run` and in the editor, and the report shows the call.
- [ ] Screen texts: the owner asks me for the keys when the schema is settled; I deliver PT and EN on the same day.

Items marked **(gap)** are needs I found that the first plan did not have, already written as a generic piece.

## T1. Game screens in the runtime (André) — completes §2
- [ ] Everything in §2 (runtime) above.
- [ ] **9-slice image:** the same image on a 120-point and a 300-point button keeps the same corners.
- [ ] **Tabs:** a group shows one page at a time; the script knows which one is open and switches it.
- [ ] **List with template:** the list repeats a template item (any mix of image, text, button) for each row of a
      data list from the script, and only draws the visible ones. As a list and as a grid (2 to 4 columns).
- [ ] **Enter and exit animation** for items and groups (slide, fade in, grow) with the `move_to` curves, which keeps
      running while the game is paused.
- [ ] **World pause:** the script pauses physics, animations and world scripts; the screens keep responding.
- [ ] Proof (`test_scenes/screens`): an 80-item list with template scrolling at 60 fps in `run`; the bot switches tabs,
      scrolls to item 60, taps a button and types in a field.

## T2. Build the screen by dragging (Fernanda)
- [ ] Everything in §2 (editor) above, also for a list with template, tabs and a group with children.
- [ ] See the screen on the 4 devices of the Game tab, portrait and landscape, with no item leaving the safe area.
- [ ] An item hidden by the script can still be selected in the Hierarchy.

## T3. Screen styles and themes (Yasmin)
- [ ] A style is a project file (`styles/*.json`) with the look of any screen item (9-slice image, color, font,
      size, pressed and disabled states); the item uses the style by name.
- [ ] The editor offers a **neutral library** (primary, secondary and danger button; panel; progress bar; badge;
      text field), copied into the project when chosen.
- [ ] Library images come from Codex, with the 9 slices marked.
- [ ] A theme (a set of styles) is switched with one line of script, without rebuilding the screen.
- [ ] Changing the style file while the game runs updates right away.
- [ ] Proof (`test_scenes/screens`): a menu screen, a pause screen and a list use only project styles and look good on the
      4 devices and in the 2 themes (`run` photos approved by me).

## T4. Full material, per part of the model (Júlio)
- [ ] "Materials per part" component and `set_material(id, parte, {...})` / `reset_material(id, parte)`: the part is
      the name of a node or a material in the `.glb` (no fixed list of names), and "*" means all of them. Fields:
      color, metallic, roughness, clear coat, clear coat roughness, emission and emission color, transparency,
      texture, unlit.
- [ ] The Inspector shows the parts the model has and lets you tune each one; the AI lists the parts through MCP.
- [ ] Changing it from the script does not reload the model; objects with the same material share memory until
      someone changes one.
- [ ] **Color mask (gap):** an image says where each of 2 to 4 colors applies on a part (stripes, patterns).
- [ ] **Text on a surface (gap):** a text from the script becomes an image on a part of the model and changes while
      the player types (sign, name on a shirt, billboard).
- [ ] **Light attached to a node (gap):** any light can follow a node of the model (flashlight in a hand, a robot's
      light).
- [ ] The material state fits in a value that can be saved (`save`) and sent over the network (T13).
- [ ] Proof (`test_scenes/materials`): a model with 4 parts switches 6 combinations from the script, with photos in `run`;
      30 copies with different materials add no more than 1 ms per frame.

## T5. Project shader (Júlio)
- [x] A project `.wgsl` becomes a material; the parameters it declares show up in the Inspector with name, range and
      color, and the script changes them by name.
- [x] Shader with an error: line and message in the Console and in Problems; the object gets a warning material.
- [x] Saving the `.wgsl` while the game runs updates right away.
- [x] Neutral examples (water with foam at the shore, sky with clouds and stars, reflective surface, paint with
      sparkle flakes) are **example files** the editor copies into the project; none built in.
- [x] **Open around a point (gap):** an example makes the surface transparent within a radius around a point given
      by the script (foliage or a wall between the camera and the character).
- [x] The AI creates a simple shader (pulsing color) through MCP and sees the error if it gets it wrong.

## T6. Particles as data (Sabrina)
- [ ] An effect is a project file (`particles/*.json`) with every parameter open; the component uses the effect by
      file name. The style enum leaves the code.
- [ ] The neutral library (fire, smoke, sparks, dust, rain, snow, explosion, water, glow, leaves, fog...) is copied
      into the project when chosen, with the Codex thumbnail; the gallery lists library + project.
- [ ] An emitter that follows a node of the model and turns on by whatever the script says (speed, contact, any
      value).
- [ ] Changing the file while the game runs updates right away; old scenes that used a style stay the same.
- [ ] Proof (`test_scenes/particles`): the library presets run together at 60 fps; the cost of each one in `EFFECTS.md`.
      No preset with a game name in the code or in the library.

## T7. Generic vehicle and joints (Dev Senior)
- [x] Configurable wheels (radius, width, camber, suspension, grip, drive, steering), changed while the game runs
      without the vehicle jumping.
- [x] Engine and gears by curve (force by RPM); the script reads RPM, gear and speed.
- [x] The script applies force and impulse on the body or on a wheel, and changes the grip of each wheel (boost,
      ice, worn tires and jumps are up to the game, using these three things).
- [x] **Joints:** fixed, ball and **hinge with limits and motor** (door, lever, drawbridge), created from the
      Inspector and from the script; attach and detach.
- [x] **Part of the model as an object (gap):** a node of the `.glb` can be treated as an object (move, rotate, add a
      joint), without splitting the file.
- [x] Balance for 2 wheels: does not fall when stopped, leans in turns.
- [x] Proof (`test_scenes/vehicle`): a 4-wheel vehicle changes wheel and camber from the script and stays stable; gets a
      force and loses rear grip from the script; pulls a trailer through a turn; a door opens on its hinge; a
      2-wheel one stays upright when stopped in `run`. No effect or rule from a game built into the vehicle.

## T8. Paths and reuse (Dev Senior)
- [x] Path graph (linked points, one-way or two-way, priority at junctions) drawn in the editor and read by the
      script; objects follow the path, wait at the junction and steer around obstacles.
- [x] Reuse objects (pool): take and return a ready object without creating or destroying it.
- [x] Only near the camera: far objects stop computing and come back when the camera gets close.
- [ ] Proof (`test_scenes/paths`): 60 vehicles + 100 people walking on a graph at 60 fps in `run`, cost by what is
      nearby. Works the same for tower defense enemies and farm animals.

## T9. Sound (Dev Senior) — completes §11
- [ ] Everything in §11 above (still missing: the ad pausing the music, with T15).
- [x] Pitch and volume per playing sound, changed every frame without a click; mix loops from the script.
- [x] Music streamed from the file; 10 registered songs add no more than 5 MB.
- [x] Volume channels (music, effects, voice and any the game creates) with saved volume.
- [x] **Volume by distance (gap):** an object's sound gets quieter with distance along an adjustable curve and can
      lose the highs when far away (filter).
- [x] **Level and beat (gap):** the script reads the current level and the beat (BPM) of the playing sound (rhythm
      game, light that pulses with the music).
- [x] Proof (`test_scenes/sound`): a generic engine with 3 loops mixed by the value of a slider switches without a click; a
      song list switches with a fade; a sound moves away and gets muffled.
- [x] **Sound of the place** (20/12): `doppler` in `audio` and in `play_sound` (the pitch rises while a sound comes
      closer and drops while it goes away) and `reverb_zone` (a ball or a turned box where the sounds of the world echo, from
      a small room to a huge cave, blending at the edges). Proof: the scene `place`, an engine that passes by the camera at
      30 m/s inside a zone that echoes (`docs/EFFECTS.md`).

## T10. Terrain, LOD and large scenery (André) — completes §7
- [ ] Everything in §7 above.
- [ ] **Turn on by distance (gap):** a group of objects only shows up when the camera is closer than X meters,
      checked a few times per second.
- [ ] **Merge still scenery (gap):** still objects with the same material become a single draw, without the person
      doing anything; `bench` shows the drop in draw calls.
- [ ] View distance adjustable by the game (graphics option).

## T11. Camera pieces (Renan)
- [ ] Camera attached to an object or node with offset and smoothing.
- [ ] Orbit around a target by touch (finger and pinch; mouse and wheel on the computer), with limits.
- [ ] Free camera controlled by the script.
- [ ] **Camera into a screen image:** a second camera draws into an image used by a screen item, with adjustable
      size and rate; costs < 0.3 ms at 256 px (top-down map, rearview mirror, photo of an object for an icon).
- [ ] `screenshot()` saves the screen (with or without the game screens) as PNG in `run`; on the phone, gallery
      through T16.
- [x] Smooth switch between two cameras; **objects between the camera and the target** can turn transparent (gap,
      with T5). Done in U9: `virtual_camera` (priority and blend, Cinemachine style), `camera_priority`, `camera_use`,
      `timeline.cameras`, `see_through` in `camera_rig` and `virtual_camera` (or `collide` moves closer), `shake_at`.
      Proof: `test_scenes/camera` (`proof.json`).
- [ ] Proof (`test_scenes/camera`): the four pieces and the screenshot in one scene; the old camera types leave the engine.

## T12. Animation (Heitor) — completes §1
- [x] An animation from one file (e.g. Mixamo) plays on another model with a different human skeleton.
- [x] Animation sets switchable by name (a pack of several animations).
- [x] 2-bone IK: foot on the ground on a slope, hand attached to a moving point.
- [x] Proof (`test_scenes/animation`): 40 characters with animations shared in memory at 60 fps in `run`; one of them with
      its hand attached to a turning lever.
- [x] Spring bones (20/12): hair, a tail, ears or a strap sway after the animation, as one chain, the same at any frame rate
      (`spring_bones`, `set_spring`; docs/EFFECTS.md).
- [x] Things held by bones (20/12): a sword in the hand, a hat on the head, a camera on the eyes follow a bone of the model
      in the same frame (`bone_attachment`; docs/EFFECTS.md).

## T13. Network (Caio)
- [ ] HTTP (GET/POST with JSON) and WebSocket (text and small binary) from the script; the answer arrives as an
      event, never freezes the frame. Reconnects with growing waits and tells the script.
- [ ] Timeouts and network errors become an event with a simple message. `https`/`wss` work; an invalid certificate
      is refused and reported.
- [ ] In the editor, calls show up in the Console (address and time), without showing a password or token.
- [ ] Binary size cost measured in the commit.
- [ ] Proof (test with a local echo server in `run`): 20 messages per second with no frame spike; positions of
      8 remote objects smoothed.

## T14. Project data (Caio)
- [ ] JSON files in `data/` read by the script as tables.
- [ ] A rules file states required fields, types and references between files; `check` and the editor point to the
      error with file and line.
- [ ] Real date and time, day of the week and difference between dates.
- [ ] 300 scripts in the project without the editor getting slow to open or the game slow to start (measure).
- [ ] The AI edits a data file through MCP and sees the validation error.
- [ ] Proof (`test_scenes/data`): a neutral 80-item catalog validated in < 1 s, with a broken reference pointed out.

## T15. Phone services (Mateus on native, Caio on script)
- [ ] The criteria of `MOBILE_SERVICES.md` stages 0 to 4, with fake responses in `run` and in the editor: ads
      (rewarded, interstitial, banner), purchases (consumable, permanent, subscription, restore), analytics, crash,
      remote config, Google and Apple sign-in, local notification, consent before ads, rating request.
- [ ] Music pauses during the ad and comes back after (§11).
- [ ] Nothing on a real device or store until the user asks.

## T16. Sensors and native output (Mateus) — completes §6
- [ ] Everything in §6 above.
- [ ] Device tilt (with sensitivity and dead zone); simulated with keys on the computer and by the bot plan in `run`.
- [ ] Save an image to the gallery and share text + image, with a fake response in `run` and in the editor.

## T17. Large game (Mateus)
- [ ] Textures compressed for phones at build time, with nothing for the person to convert; size before and after in
      the log.
- [ ] Extra file packs (Play and iOS) to go past 150 MB; the game knows whether a pack has downloaded and its progress.
- [ ] Load and unload a set of files on demand from the script.
- [ ] **Load a scene in the background (gap):** switch scenes without freezing, with the percentage for a progress bar.
- [ ] A 1.5 GB test project builds a valid AAB; on the emulator only in Test mode.

## T18. Scale proof (Thaís)
- [ ] Project generated with neutral test assets: 80 models, 900 textures, 250 sounds, 3 scenes.
- [ ] Table in `BENCH.md` with target and result: open the editor, open each scene, Play, editor and `run` memory,
      frame time with 30 vehicles and T8 on.
- [ ] Runs again on every closed item; a regression becomes a warning to the owner and to Rodrigo.

## T19. Criteria and texts (Lara)
- [x] Criteria T1 to T18 generic, with proof in a neutral scene (version 3, 2026-12-17).
- [ ] PT and EN texts for each new field, component and message, on the day the owner asks, with generic names only.
- [ ] Preset names (materials, particles, styles) live in the preset file itself, in PT and EN, not in the editor
      catalog. When each owner converts, I remove the old keys left unused from the catalog.
- [ ] Review the `run` photo of each proof scene before marking the item as done.

---

# Phase 2: acceptance criteria (items 21 to 35 of `GENERIC_PIECES.md`)

Version 1, 2026-12-17. User request: "bora seguir com todos" (let's go with all of them). Owners and status:
`docs/GENERIC_PIECES.md`, Phase 2 section (Rodrigo). **All general rules from T1 to T19 apply** (the 3-genre test,
generic names, proof in `test_scenes/<nome>` with `run`, `expect` and photos, `make lightweight` before and after, AI through MCP,
an error becomes a Problem and a Console line, anything phone-only gives a fake answer in `run` and in the editor).
Screen texts: `TEXTS.md` §23.3 (PT) and `TEXTS_EN.md` (EN); keys marked "proposal" change to the real name when the
owner settles the schema.

An item is only "done" with: a commit on main, an automated test in `check.sh`, a proof in the editor window (Thaís,
item 34) and `run` photos approved by me.

## F21. Packs that arrive later (Mateus) — completes T17
- [ ] `android.asset_packs` accepts the 3 delivery modes: `install_time` (with the app), `fast_follow` (right after
      install, on its own) and `on_demand` (only when the script asks). The Problem "delivery mode does not exist yet"
      goes away.
- [ ] `check` checks the Play size limits before the build (per pack and in total), with the numbers from the official
      docs cited in the commit, and says in plain words which pack went over and by how much.
- [ ] Local proof with a 1.5 GB AAB: `bundletool` validates the AAB and lists one module per pack with the right
      delivery mode; the `bundletool` local test (`--local-testing`) shows the game finding each pack. **Nothing is sent
      to Play** and the test game APK is not installed on the emulator (the user said "not yet").
- [ ] The filler files of the 1.5 GB project are neutral (existing Codex images, repeated); nothing with a game name.
- [ ] Build time and the size of each pack go into the build log.
- [ ] The Play Asset Delivery library or any other Gradle dependency only after Rodrigo's OK (name, version and
      license).
- [ ] Proof (`test_scenes/packs`): one pack of each delivery mode.

## F22. Loading and unloading packs from the script (Caio on the script, Mateus on native)
- [ ] `pack_load(nome)` requests the pack; `pack_state(nome)` returns the state (waiting, downloading, waiting for
      Wi-Fi, ready, failed) and the progress from 0 to 1; an event tells the script when the pack is ready or fails. The
      final names live in the single `script_api` table (Caio).
- [x] `pack_unload(nome)` frees the files of an `on_demand` pack from memory; the `run` report shows memory before and
      after. Done (André): `packs::forget` drops what came from the pack and no object uses; one still in the scene
      leaves with the object. `test_scenes/packs/proof_memory.json`, images in memory: 5.95 MB before, 13.95 MB loaded,
      9.95 MB released with one photo still on screen, 5.95 MB when it leaves (before the fix it stayed at 13.95 MB).
- [ ] Requesting a pack that is already ready fires the event right away, without downloading again. Requesting it again
      while it downloads does not start another download.
- [ ] No internet or no space: state "failed" with the reason in plain words; the game does not stop.
- [ ] Large download on mobile data: the game only asks; the confirmation shown is Play's own.
- [ ] Using a pack file that has not arrived yet: Problem and Console line with the pack name and the file name; the
      object gets a warning and the game does not stop.
- [ ] On the computer and in `run`: a fake answer with progress moving over a time the bot plan picks (e.g. 3 s), and a
      Console line; `expect` checks the states and the event.
- [ ] Proof (`test_scenes/packs`): a screen with a progress bar made only with library styles; photos at 0%, halfway and
      ready.

## F23. Phone keyboard in the text field (Mateus)
- [ ] Tapping a `text_field` opens the device keyboard. If the keyboard covers the field, the screen moves up until the
      field is visible, and moves back down when the keyboard closes.
- [ ] The Keyboard field picks the type (Letters or Numbers). The letter limit (`max_length`) applies when typing and
      when pasting.
- [ ] Confirming on the keyboard closes it and hands the text to the script (the same event as on the computer).
      Tapping outside closes it without losing what was typed. The Android Back button closes the keyboard first.
- [ ] Accents and ç show correctly; a letter the font does not have does not break the game.
- [ ] Nothing changes on the computer and in `run`: the computer keyboard and the bot typing.
- [ ] Proof: emulator only through **Test mode** in the Build app panel, one emulator at a time, closed when done;
      photos with the keyboard open in portrait and landscape, and the field visible in both.

## F24. Building screens by dragging while the game runs (Fernanda) — completes T2
- [ ] **Build screen** button (⌘⇧M) in the Game tab bar, only while playing. When on, the mouse drags screen items
      instead of touching the game, and the game keeps running. When off, the mouse is the player's finger again.
- [ ] Clicking an item also selects it in the Hierarchy and the Inspector; dragging changes `offset`; pulling the corner
      changes `size`.
- [ ] Near a corner or the center, the item snaps with a guide line, `anchor` changes by itself and "Pinned to:
      {canto}" shows.
- [ ] What you build this way stays saved in the scene when you stop (rule 1 of edit while playing, `UX_FLOWS.md`
      §15). One undo step per drag.
- [ ] Works for a list with a template, tabs and a group with children (moves the whole group). An item hidden by the
      script can still be selected in the Hierarchy.
- [ ] An item outside the safe area of the chosen device gets a warning outline.
- [ ] LEVE: Build screen mode does not request frames by itself while the game is paused; an idle editor stays under 2%
      CPU.
- [ ] Proof (`test_scenes/screens`): in the editor window, move the pause button to the other corner and resize a card while
      the game runs; photos on the 4 devices of the Game tab.

## F25. 2D tile map brush (Fernanda; design by Yasmin) — completes §4
- [ ] With a Tile map selected, the **Tiles** panel shows thumbnails of the tiles in the tile image, and the Paint,
      Erase and Fill modes. Right-click erases. With no tile image, the panel says how to start.
- [ ] The chosen tile shows over the grid under the mouse before the click. Dragging fast paints a line with no gaps.
- [ ] One stroke (from click to release) is one undo step. Fill on a 200 × 50 map finishes in < 100 ms.
- [ ] From the panel you can mark a tile as solid ("Blocks movement", the Solid tiles field). ⌥ click in the scene
      picks the tile (eyedropper). Design and shortcuts in `DESIGN_PHASE2.md` (Yasmin).
- [ ] While playing, painting a solid tile makes the character collide with it on the next frame.
- [x] The AI paints through MCP in the same format and the change shows in the editor in < 100 ms. (Caio: `paint` in
      `scene_edit`, ~1.5 ms per request and one undo step each; `docs/BENCH.md`, test
      `mcp_paints_tiles_and_editor_follows`.)
- [ ] LEVE: an open, idle panel does not request frames; the commit includes the undo memory after 100 strokes.
- [ ] Proof: a neutral 2D scene in `test_scenes/` with a tile map; paint a platform, fill an area, erase and undo, with
      photos in the editor window.

## F26. Particle gallery with thumbnails (Sabrina; design by Yasmin) — completes T6
- [ ] In the Particles inspector, a grid gallery shows each effect with a thumbnail and a name (the PT and EN name comes
      from the effect file itself), in two groups: **In this project** and **Library**, with "See all" opening the
      window with search by name and the categories from the design (`DESIGN_PHASE2.md`, Yasmin); an effect with no
      category goes to Other.
- [ ] Choosing from the library copies the effect to `particles/` and says so; choosing from the project only swaps it.
      It can be undone.
- [ ] A library thumbnail is the Codex image. A project effect with no thumbnail shows a neutral icon (or a photo of the
      effect itself, taken once and kept); nothing drawn by code.
- [x] **Still** thumbnail: hovering only highlights the border (1 px `BORDER_STRONG`) and the tooltip shows the full
      name and description; nothing animates on hover or in the window (`DESIGN_PHASE2.md` §26). **An open, idle gallery
      does not request frames** (idle editor < 2% CPU). Rodrigo's decision (2026-12-17): an animated preview would make
      the editor request frames nonstop, against LEVE. Met in Sabrina's delivery (1b99cc2), test
      `janela_parada_nao_pede_quadro_e_abre_rapido`.
- [ ] With 30 effects, the gallery opens in < 200 ms and only loads the visible thumbnails; the commit includes the
      extra memory.
- [ ] Proof (`test_scenes/particles`): a photo of the gallery with the editor in Portuguese and in English.

## F27. Full languages (André on screen, Mateus on the device, Fernanda on the selector) — completes §10
- [ ] Text and button with `@chave` show the text in the current language in `run`, in the editor and on the phone.
      `set_language` switches right away, without restarting the scene, also inside a list with a template and tabs.
      Text with values (`{n}`) switches too.
- [ ] On first launch the game uses the device language; if the game does not have that language, it uses
      `main_language`. The player's choice, once saved, wins over the device.
- [ ] On the computer and in `run`, the language comes from the bot plan or from the Game tab selector (simulated
      device).
- [ ] **Language** selector in the Game tab bar, with the project languages and "Device language". It only changes the
      view: it does not touch the project or the player's saved choice.
- [ ] In the Inspector, a Text field that starts with @ shows "Showing in {idioma}: {texto}" below it.
- [ ] LEVE: only the current language and the base language stay in memory; switching language does not raise memory.
- [ ] Proof (`test_scenes/screens`): the same screen in Portuguese and in English, `run` photos of both; switch with the
      selector while the game runs.

## F28. Project shader receives shadows and accepts an image (Júlio) — completes T5
- [ ] An object with a Project shader receives the Sun's shadow, like a normal material. `@no_shadow` still turns it
      off. **Known gap (Júlio, 2026-12-17):** lamps and spots do not light the project shader yet, so they cast no
      shadow on it.
- [ ] An image parameter shows in the Inspector with the project image picker; the script swaps it by file name.
- [ ] An image that does not exist: a **warning** in Problems (`shader_texture`, not an error) and a Console line with
      the parameter and the file; the object turns pink and black checkerboard and the game does not stop.
- [ ] Swapping the image while playing updates right away. The same image on many objects is in memory only once.
- [ ] At least one example shader uses an image and shows shadows; the AI creates a shader with an image through MCP.
- [ ] Proof (`test_scenes/shader`): a photo with a cube's shadow falling on an object with a project shader and an image
      parameter swapped by the script; shadow cost in the commit.

## F29. Physical sky without too much brightness (Júlio)
- [ ] With Sky type **Atmosphere**, the scene at noon has a brightness close to the Gradient sky; the commit includes the
      average brightness of both photos.
- [ ] A white object at noon does not turn flat white; sunset and night stay dark without losing the sky.
- [ ] The fix is in the sky background, with no automatic exposure correction and no new field (Júlio, 2026-12-17). The
      Exposure field still works as before. An old scene with Atmosphere changes little (before and after photos in the
      commit).
- [ ] With the time of day moving (Day length), brightness changes smoothly, without flicker.
- [ ] Proof (`test_scenes/light`): photos at 6:00, 12:00, 18:00 and 22:00, with Atmosphere and Gradient side by side.

## F30. Pre-calculated lighting for large scenery (André; proposal to Rodrigo before starting)
- [ ] A button calculates the lighting of the still objects in the scene, with a percentage and Cancel; the editor stays
      usable while it calculates.
- [ ] The result lives in project files (format from the approved proposal) and comes back on open; an object that moves
      keeps normal lighting.
- [ ] The scenery changed after calculating: a warning in Problems that the lighting is out of date (it does not block
      Play or Build app).
- [ ] Before Build app, the panel shows how much the calculated lighting takes (MB) and the phone limit from the
      proposal.
- [ ] The game gets lighter with calculated lighting: `forja bench grande` before and after in `BENCH.md`.
- [ ] Proof (`test_scenes/terrain` or `test_scenes/regions`): photos with and without calculated lighting, and the time to
      calculate.

## F31. 30 animated characters in `forja run` (Heitor) — measures §1
- [ ] A proof scene in `test_scenes/animation` with 30 characters animated at the same time.
- [ ] Number in `BENCH.md`: FPS, frame p95 and memory, with the Mac free (no other build in the queue).
- [ ] Goal from §1: 60 fps. If it misses, the commit says where the time goes and what it proposes.

## F32. Enemies walking on terrain (Dev Senior) — completes §5 and T10
- [ ] `nav_agent` works out where it can walk on the Terrain, respecting Max slope and Max step, and avoids still
      objects on top of it.
- [ ] The "Show where things can walk" button draws the area over the relief.
- [ ] Calculating the area does not freeze the frame (it runs in the background); time and memory in the commit, with a
      1 km² terrain.
- [ ] 20 agents chasing the player over the terrain at 60 fps in `run` and in the editor.
- [ ] Proof (`test_scenes/terrain` or `test_scenes/paths`): with `track` and `expect`, an agent leaves the foot of a hill, goes
      up the slope it can climb and reaches the player without cutting through the steep part.

## F33. `make lightweight` with the editor idle (Yasmin)
- [ ] `make lightweight` measures the idle editor with a project open: CPU < 2% and memory < 250 MB; number in `LIGHTWEIGHT.md`.
- [ ] It also measures idle with each new Phase 2 panel open (brush, particle gallery, build screen).
- [ ] It goes through the queue (`scripts/queue.sh`) and ends with an error when it goes over the goal.

## F34. Proof in the editor window (Thaís)
- [ ] Pieces 1 to 20 and each item F21 to F33 checked in the editor window on the Mac, with a photo and a date.
- [ ] One automated test per delivery, running in `check.sh`.
- [ ] A failure becomes a notice to the owner and to Rodrigo.

## F35. Phase 2 criteria and texts (Lara)
- [x] Criteria F21 to F35 are generic, with proof in a neutral scene (version 1, 2026-12-17).
- [x] Phase 2 PT and EN texts in the catalog (`TEXTS.md` §23.3) and the English for §20 (2D, paths, screens and
      languages).
- [ ] Swap the "proposal" keys for the real name on the same day each owner settles the schema.
- [ ] Review the `run` photos of each proof before the item becomes "done".

---

# Unity parity: acceptance criteria (U1 to U11 of `ROADMAP.md`)

Version 1, 2026-12-18. User request: "Vamos implementar tudo!" (let's implement everything), meaning Unity level **for
mobile games**. Plan and owners: `docs/ROADMAP.md`, "Unity parity" section (Rodrigo, 032beb0). Screens of U1, U2, U3, U4
and U6: `docs/DESIGN_UNITY_PARITY.md` (Yasmin); screen names follow it (Template, Pause point, Performance, Shapes). **All general rules
from T1 to T19 apply** (the 3-genre test, generic names, proof in `test_scenes/<nome>` with `run`, `expect` and photos,
`make lightweight` before and after, AI through MCP, an error becomes a Problem and a Console line, anything
phone-only gives a fake answer in `run` and in the editor).

**On top of that, for every item U1 to U10:**
- [ ] **Unity level means what a mobile game maker uses in Unity**, not every Unity option. Each item has a "Like in
      Unity" line (the reference) and a "Not in this round" line (the limit). Something outside both lines needs
      Rodrigo's OK before it is built.
- [ ] **Project files are readable text** (JSON or WGSL) that the AI edits through MCP; `check` validates them and
      points to the file and line of the error.
- [ ] **Old projects open with no change** and play the same; nothing the game already uses stops working
      (`play_animation`, `create`/`take` with a template, `camera_to`, project shader by hand).
- [ ] **The numbers below are goals.** An owner who cannot reach one says why in the commit and proposes another
      number; Rodrigo decides. A goal is measured on the Mac with no other build in the queue.
- [ ] **Each item has a Thaís line in `LIGHTWEIGHT.md` or `BENCH.md`** (cost per frame and memory) before it becomes
      "done".
- [ ] Screen texts: the owner asks me for the keys when the schema is settled; I deliver PT and EN in `TEXTS.md` and
      `TEXTS_EN.md` on the same day.

An item is only "done" with: a commit on main, an automated test in `check.sh`, the proof in the editor window
(Thaís), the LEVE numbers (Thaís) and `run` photos approved by me.

## U1. Templates, the prefabs (Caio on core, runtime and MCP; Fernanda on the editor; design by Yasmin)
Like in Unity: prefab asset, instances with overrides, apply and revert, nested prefabs, variants.
Screen names (glossary, `DESIGN_UNITY_PARITY.md` §1, Yasmin): **Molde / Template** for the file and **cópia / copy** for
a placed object linked to it; "prefab" never shows on screen. **Decision (Lara, 2026-12-18; Caio confirms the data
side):** the template file replaces today's hidden template in the scene; "Transformar em molde" becomes "Criar molde",
which creates the file. The file is `prefabs/<nome>.prefab.json` (Caio, 2026-12-18).
- [ ] **A template is a project file** with an object, its children, components and scripts. "Create template" in the
      Hierarchy right-click menu and in the palette, dragging a Hierarchy row onto the Files panel, or MCP creates it
      with no dialog, and that object becomes its first copy. Several selected objects: one template each, one undo
      step.
- [ ] **Copy:** dragging the template file into the Scene or the Hierarchy, "Copy of a template…" in the "+" menu, or
      `create(nome, x, y, z)` and `take(nome, x, y, z)` in the script. The script finds the file first, then the old
      hidden template, so old projects keep working; an old hidden template gets "Save as template file".
- [ ] The Hierarchy marks a copy with the template icon; the Inspector shows the template bar with **Open**, the number
      of changes in this copy, **Revert all** and **Apply to template** (design §1.4 and §1.5). "Unlink from template"
      turns the copy into a normal object.
- [ ] **Template mode** (double click on the file, Open, or the row arrow): the Scene shows the template alone; each
      change saves the file; going back (Esc or "Back to scene") updates the copies in the open scene, and the other
      scenes when they open, with no extra step.
- [ ] **Changes in a copy:** a changed field gets the mark and its label in semibold, with "Apply to template" and
      "Revert to template" on right-click; added or removed children and components count too. Name, parent,
      position, rotation and scale of the root never count as changes (Caio, as in Unity). Apply and Revert ask no confirmation and show a toast with Undo
      ("Template coin updated: 12 copies in 3 scenes."); each one is one undo step.
- [ ] **Nested templates:** a template inside another one. Changing the inner one updates the outer one; a change on
      the outer copy stays; Apply asks which template gets it (innermost first).
- [ ] **Variant:** a template based on another one, with its own changes (a faster enemy, a coin of another color);
      changing the base updates the variant in the fields the variant did not change.
- [ ] **While playing** (rule of `REAL_TIME.md`): everything stays editable, and Apply and Revert go to the file.
- [ ] Renaming or moving the template file in Files keeps the copies linked. A missing template file: a Problem and a
      Console line with the file name; the copy keeps its last data with the "file is gone" mark, and the game does
      not stop. A template that contains itself is refused with a message.
- [ ] The AI creates a template, places copies, changes a field on a copy, applies it and lists the copies of a
      template, all through MCP.
- [ ] LEVE: 200 copies of the same template share models and materials in memory; opening a scene with 200 copies
      takes at most 10% more than with 200 plain objects; creating 50 per second from a template in `run` causes no
      frame spike above 2 ms.
- [ ] Not in this round: templates shared between projects.
- [ ] Proof (`test_scenes/templates`): a template with 3 children used in 2 scenes; changing its color changes both; a
      copy with a change keeps it; a nested template and a variant; the script creates 100 copies in `run`.

## U2. Animator and blend shapes (Heitor; Animator tab by Fernanda; design by Yasmin)
Like in Unity: Animator Controller with parameters, transitions, blend trees, layers with masks, animation events,
root motion; blend shapes from the model.
- [ ] **The Animator component uses a project file** with states (each one an animation or a blend tree) and
      transitions with conditions on parameters (Number, Whole number, Yes/no, Trigger), blend time and "wait for the
      end of the animation". "From any state" transitions exist. Screens: `DESIGN_UNITY_PARITY.md` §2 (Yasmin).
- [ ] **From the script:** set a parameter, fire a trigger, read the current state; the object's script gets an event
      when it enters a state. The final names go in the single `script_api` table.
- [ ] **Blend tree 1D** (stopped, walk and run by speed) and **2D** (direction x and y, for walking sideways), with no
      jump between poses.
- [ ] **Layers with a mask by bones:** the upper body waves while the legs run; layer weight from 0 to 1.
      The first layer moves the whole body.
- [x] **Layers that add** (20/12): `"additive": true` in a layer puts the movement of its animations, counted from their
      first frame, on top of the layers below (a nod or a breath while walking), by the weight of the layer
      (`docs/EFFECTS.md`, "Layers of the animator that add").
- [x] **Small on screen, fewer poses** (20/12): a character under 15% of the height of the view poses its bones every
      1/30 s, under 7.5% every 1/20 s and under 4% every 1/15 s, with nothing to set (Unreal's "update rate
      optimization"; `docs/EFFECTS.md`, "Characters seen small pose less often").
- [ ] **Animation events:** a mark at a time of an animation calls the script function with that name, or
      `on_animation_event(name)` (footstep sound); it fires only once per loop, also inside a blend tree, counting on
      the strongest animation of the state.
- [ ] **Root motion** on or off per Animator: the animation moves the object.
- [ ] **Animator tab** in the bottom panel (the shared graph canvas): states as boxes and transitions as arrows, created
      by dragging; while playing, the current state and the transition in progress light up live, and the parameters
      can be changed by hand. A transition with no condition and no "wait for the end" shows the warning style.
- [ ] **Blend shapes ("Shapes" in the Inspector):** the morph targets of the `.glb` come in on import; the Inspector
      lists them by name with a 0 to 100 slider (search from 9 shapes on); the script changes them by name; animations
      in the `.glb` that move them play together with the skeleton, and the slider is disabled while an animation
      drives it.
- [ ] A transition to a state that does not exist, or a parameter that does not exist: a Problem and a Console line; the
      character stays in the current state.
- [ ] The AI builds a 3-state machine (stopped, run, jump) through MCP and connects it to the joystick by script.
- [ ] LEVE: 30 characters with an Animator (2 layers, 1 blend tree) at 60 fps in `run`; the extra cost compared with F31
      goes into `BENCH.md`. The closed tab costs nothing; open with the game stopped, it does not request frames.
- [ ] Not in this round: animation retargeting beyond what T12 already does, state machines inside states,
      "can be interrupted" on a transition, pose preview with the game stopped (v2 in Heitor's format and Yasmin's
      design, b81d618).
- [ ] Proof (`test_scenes/animator`): a character blends stopped, walk and run by the joystick, jumps by a trigger, waves
      on the upper layer, the footstep event shows in the Console; a face model with a smile blend shape at 0, 50 and
      100 (photos). The model with morph targets has its origin in `ASSETS.md`.

## U3. Performance, the profiler (André on the data; Fernanda on the panel; Thaís checks)
Like in Unity: Profiler window with CPU by area, memory, rendering and a frame history.
Screen name: **Desempenho / Performance** (`DESIGN_UNITY_PARITY.md` §4, Yasmin).
- [ ] **Performance tab** in the bottom panel (Time, Memory and Drawing), collecting **only while the game plays and the
      tab is open**: frame time split into Scripts (by file, and the 5 most expensive functions), Physics, Drawing,
      Screens, Sound, Animation and Other; GPU time where the Mac gives it.
- [ ] **Memory:** total, textures, models, sounds, scripts; number of objects. **Drawing:** draw calls and triangles,
      with a plain-words tip when a limit for phones is passed (limits from André, text from me).
- [ ] **History:** a chart of the last 10 seconds; a frame above the goal (16.6 ms) gets a spike mark, with "previous
      spike" and "next spike". Clicking a frame freezes the view and shows its breakdown. When the game stops, the last
      10 s stay on screen.
- [ ] `forja run --profile` (final name from André) saves the same data to a file the panel opens.
- [ ] The numbers agree with `forja bench` within 10%.
- [ ] The AI reads a summary (the 5 most expensive parts and the spikes) through MCP to find what is slow.
- [ ] LEVE: with the tab closed or the game stopped, collecting costs nothing; recording costs < 0.3 ms per frame, and
      the chart redraws at most 10 times per second. Open while the game is stopped, the tab does not request frames
      (idle editor < 2% CPU).
- [ ] Not in this round: a connection to a game running on a phone (waits for the user), a GPU breakdown by draw.
- [ ] Proof (`test_scenes/profiler`): a scene with a slow script on purpose (heavy loop) and a spike every 2 s; the
      Performance tab puts that file first and marks the spikes; photos in PT and EN.

## U4. Pause points, the script debugger (Caio on the Rhai side and MCP; Fernanda on the Code tab)
Like in Unity with an attached code editor: breakpoints, step, variables, call stack, pause on error.
Screen name: **ponto de pausa / pause point** and the **Pausa / Pause** tab; the glossary avoids "debug"
(`DESIGN_UNITY_PARITY.md` §5, Yasmin).
- [ ] Clicking the margin of the Code tab (or F9 on the cursor line) sets a **pause point** (red dot); ⌘ click turns it
      off without deleting it. It is saved in the local settings of the project, never in the exported game. A line
      with no code shows a gray ring and the tooltip "This line has no code. The game doesn't stop here."
- [ ] While playing, reaching that line **pauses the game** (no game time passes) and brings the file to the front at
      the line, with the Pause tab showing the **values** (this part, the object, the script; what changed in the last
      step gets a dot) and the **call path** (each function with its line; clicking one shows its values).
- [ ] **Continue (F5), Next line (F10), Go into function (F11), Finish function (⇧F11) and Stop game (⇧F5)**, as buttons
      in the pause bar and in the palette.
- [ ] **Pause on error** (off by default, a checkbox in the Pause tab): a script error pauses at its line, with the
      message, instead of only going to the Console.
- [ ] Editing the script while paused saves it, and the new code runs on Continue. Pause points move with their lines.
- [ ] The AI sets a pause point, plays, reads the values and the call path and steps forward, all through MCP.
- [ ] LEVE: with no pause point, scripts are at most 3% slower (bench with 300 scripts); with pause points, at most
      10%. While paused, the editor uses no CPU. In `run` and in the exported game, pause points cost nothing.
- [ ] Not in this round: changing a value while paused and pause points with a condition (v2, Caio's call); pausing a
      game running on a phone.
- [ ] Proof (`test_scenes/pause_points`): a script with a loop and a function call; the automated test stops at the
      line, reads a value, goes into the function, sees 2 levels in the call path and continues.

## U5. Light: lamp shadows, reflection probes, fog and decals (Júlio; shader format with Sabrina)
Like in Unity (URP, mobile): point and spot shadows, reflection probes, fog, decals, quality levels.
- [ ] **Lamps and spots cast shadows** on normal materials and on the project shader, and they light the project shader
      (this closes the known gap of F28). Shadow on or off per light.
- [ ] Too many lights with shadows for the quality level: a warning that says which ones were left without a shadow.
- [ ] **Reflection probe:** a component with a box area and a **Calculate** button; metal objects inside the box reflect
      the place; moving from one box to another blends the two; outside every box, the sky is reflected. An option to
      update while playing every N frames, with its cost shown.
- [ ] **Fog:** color, density and start; fog by height (valley, mist on the ground); works with the Atmosphere sky and
      on the project shader.
- [ ] **Decals:** a project image projected onto surfaces (terrain and models) with size, color and fade; the script
      creates one at a point (tire mark, footprint, stain) with a maximum count, and the oldest one fades out.
- [ ] Each piece can be turned off by graphics quality (low, medium, high) for weak phones.
- [ ] The AI places a probe, calculates it, turns on fog and creates a decal through MCP.
- [ ] LEVE: 2 lamps and 1 spot with shadows add < 2 ms per frame in `run`; 100 decals < 1 ms; the memory of each probe
      goes into the commit.
- [ ] Not in this round: probes on moving objects, volumetric light.
- [ ] Proof (`test_scenes/light`): a room at night with 2 lamps and 1 spot casting shadows on a normal material and on a
      project shader; a metal sphere reflecting the room; fog in a valley; 50 decals on the floor and on the terrain
      (photos).

## U6. Shader graph (Sabrina; Júlio and Yasmin help)
Like in Unity: Shader Graph with blocks, live preview and properties in the Inspector.
- [ ] **Shader tab** in the bottom panel (the shared graph canvas, `DESIGN_UNITY_PARITY.md` §3, Yasmin): blocks (numbers
      and math, image, time, position and UV, color, normal, edge light, noise, mix, parameter) joined by wires, and an
      output block (color, metallic, roughness, emission, transparency, normal, unlit).
- [ ] The graph is a project file in `shaders/` and **generates the same `.wgsl` project shader** of T5, 250 ms after a
      change ends (never on every frame of a drag); its parameters show in the Inspector in the same way, and the
      script changes them by name. The generated `.wgsl` opened in the Code tab shows a bar saying hand changes are
      lost, with "Open graph".
- [ ] **The preview is the object itself in the Scene**, which changes live above the bottom panel; no preview window
      and no preview per block.
- [ ] A wire between types that do not fit is refused with a tooltip; an error in the generated shader points to the
      block that caused it.
- [ ] Copy, paste (also between graphs) and undo per action; one drag is one undo step.
- [ ] Neutral examples copied into the project: water with foam, dissolve, edge light, scrolling image.
- [ ] The AI builds a graph through MCP (adds blocks, connects them) and sees the same errors.
- [ ] LEVE: the water example made with the graph costs at most 5% more than the hand-written one; the closed tab costs
      nothing and the open tab with the game stopped does not request frames.
- [ ] Not in this round: shaders for screens and particles, sub-graphs shared between projects.
- [ ] Proof (`test_scenes/shader`): 3 graph materials on objects, and the water from the graph next to the hand-written
      water (photos).

## U7. Physics: ragdoll, cloth and the terrain bug (André; ragdoll pose with Heitor)
Like in Unity: ragdoll from the skeleton, Cloth component, bodies stable on Terrain.
- [ ] **Ragdoll:** a button (and MCP) creates the bodies and joints of a character from its skeleton, with limits. The
      script switches between animation and physics keeping the pose and the speed, and back to the animation with a
      blend (getting up). A force can hit one bone.
- [ ] **Cloth:** a component on a model (flag, cape, curtain) with fixed points, wind, and collision with spheres and
      capsules of the character.
- [ ] **Terrain bug:** a dynamic body on the relief does not fall through and does not shake. A ball rolls down a hill,
      a box rests on a slope, a vehicle drives over the relief; a regression test in `check.sh`.
- [ ] The AI creates a ragdoll and a cloth through MCP.
- [ ] LEVE: 10 ragdolls at once add < 2 ms of physics per frame; a 400-point cape < 0.5 ms.
- [ ] Not in this round: cloth that collides with every object, breakable objects.
- [ ] Proof (`test_scenes/physics`): a character falls as a ragdoll from a hit and gets up; a cape and a flag in the
      wind; the ball, the box and the vehicle on the relief (photos and `expect`).

## U8. Navigation and multiplayer (Dev Senior; script API with Caio)
Like in Unity: NavMesh agents that avoid each other and moving obstacles; multiplayer with rooms, ownership, synced
objects, interpolation and prediction.
- [ ] **Agents avoid each other** (radius and priority): 50 agents crossing a corridor in two directions do not overlap,
      and none stays stuck for more than 2 s.
- [ ] **Moving obstacle:** an object marked as an obstacle opens a hole in the walkable area when it stops (door, box)
      and closes it when it leaves.
- [ ] **Rooms:** create, join, leave and list, from the script; an event when a player enters or leaves.
- [ ] **Authority:** each object has an owner; the server decides what matters (score, life). A player who leaves
      hands over or removes their objects, as the game chooses.
- [ ] **Synced object:** a component says what goes over the network (position, rotation, Animator parameters, script
      fields); remote objects move with **interpolation**; the player's own character responds right away
      (**prediction**) and is corrected by the server with no visible jump.
- [ ] **Network events** to everyone or to one player, from the script.
- [ ] **A room server** that runs on the computer with a `forja` command (final name from Dev Senior), over WebSocket
      (T13); no paid service and no account.
- [ ] **Bad network simulation** in the editor and in `run`: delay and packet loss chosen by hand or by the bot plan;
      two game copies run on the same Mac for testing.
- [ ] The AI creates a room, marks an object as synced and reads who is connected through MCP.
- [ ] LEVE: 8 players with 20 updates per second use < 10 KB/s each (number in the commit); 50 agents avoiding each
      other add < 1 ms per frame.
- [ ] Not in this round: matchmaking, accounts, voice chat, a server published on the internet (waits for the user).
- [ ] Proof (`test_scenes/network`): a local server and 2 clients in `run` with 150 ms of delay; remote movement smooth,
      the own character responsive, a shared counter the same on both; 50 agents in the corridor (`expect`).

## U9. Cameras (Renan)
Like in Unity (Cinemachine): several cameras with priority, smooth blend between them, and the target never hidden.
- [x] **Several cameras in the scene:** the active one is the one with the highest priority; changing the priority or
      calling it from the script switches with a blend of position, rotation and lens (0 = hard cut). The default blend
      time and curve live in the scene settings. (`virtual_camera`, `camera_priority`, `camera_use`, `timeline.cameras`;
      settings `camera_blend` and `camera_curve`; priority 0 or less = standby, called only by script or timeline.)
- [x] A switch in the middle of another blend starts from where the camera is, with no jump; the blend works with both
      cameras moving. (Test `blend_leaves_a_moving_camera`.)
- [x] **Camera zone:** entering an area switches to another camera, and leaving goes back (with no script).
      (`virtual_camera.zone`: the box of an object; test `zone_switches_the_camera`.)
- [x] **Target never hidden:** objects between the camera and the target fade to a transparency you choose in 0.2 s and
      come back when clear; marked objects (the ground) never fade. Option for the camera to move closer instead.
      Works with the project shader (T5). (`see_through`, `see_through_alpha`, tag `never_fade`, `collide` moves closer;
      project shader through `wgsl::set_fade`, Júlio.)
- [ ] In the Scene view, each camera shows its view frame and the active one stands out while playing; the selected
      camera shows a small preview. Done: frames, live camera stands out, line to the target and zone box; "look through
      the camera" also on virtual cameras. Missing: the small preview.
- [ ] The AI creates 2 cameras, a zone and turns on "target never hidden" through MCP.
- [x] LEVE: the hidden-target check runs a few times per second and costs < 0.2 ms with 200 objects. (10 per second;
      camera 0.006 ms per frame with the fade, `test_scenes/camera` `many`, EFFECTS.md.)
- [ ] Not in this round: split screen, cameras following a spline path beyond `camera_rail`.
- [x] Proof (`test_scenes/camera`): 3 cameras switching with a blend, a zone that changes the camera, walls between the
      camera and the character fading (photos and `expect`). (`proof.json`: 13/13 expect, 8 photos; `run` photos approved by
      Lara on 2026-12-18; the editor window proof with Thaís still to do.)

## U10. More platforms: Mac, Windows, Linux and Web (Mateus)
Like in Unity: Build Settings with desktop and WebGL targets from the same project.
- [ ] The Build app panel gets the targets **Mac** (first), **Windows**, **Linux** and **Web**, with no change to the
      project.
- [ ] **Mac:** an `.app` that opens the game with no editor installed; window, full screen, resolution and quit;
      keyboard, mouse and gamepad drive the same actions as touch and the joystick; saves in the user folder. Not
      signed or notarized (that needs an Apple account and waits for the user).
- [ ] **Windows and Linux:** the build is made from the Mac. If it needs a tool installed outside the project, Mateus
      asks Rodrigo, who asks the user. Running it on a real machine waits for one.
- [ ] **Web:** opens in the browser from a local server; sound starts after the first click (a browser rule) with a
      notice; saves in browser storage; touch works in a phone browser. The size of the download goes into the log.
- [ ] Phone-only services (ads, purchases, vibration, packs) give a fake answer with a Console line on desktop and Web.
      `check` warns before the build about features a target does not have.
- [ ] Build time and size of each target go into the build log.
- [ ] Nothing is published (no store, no site, no game portal) until the user asks.
- [ ] LEVE: the Mac player in a menu screen uses < 5% CPU; an empty game is < 30 MB on Mac and < 15 MB compressed on
      Web (numbers in the commit).
- [ ] Not in this round: consoles, signing, installers, Mac App Store.
- [ ] Proof: `test_scenes/basic` and `test_scenes/screens` exported to Mac and Web, photos of each running; the bot plan
      plays the exported Mac app.

## U11. Product and quality (Lara and Thaís)
- [x] Criteria U1 to U10 with a Unity reference, a limit and a proof in a neutral scene (version 1, 2026-12-18),
      aligned with the screens of `DESIGN_UNITY_PARITY.md` (Yasmin, efb1b16).
- [ ] PT and EN texts for each new field, panel and message, on the day the owner asks (Lara).
- [ ] Review the `run` photos of each proof before the item becomes "done" (Lara).
- [ ] A user guide "Coming from Unity" in `docs/guides/` with what each Unity piece is called in Forja, written when
      half of U1 to U10 is done (Lara).
- [ ] A neutral test scene in `test_scenes/` and a `run` test for each piece as it is delivered (Thaís).
- [ ] The LEVE numbers of each piece (`make lightweight`, `forja bench`) in `LIGHTWEIGHT.md` or `BENCH.md`; any regression
      becomes a notice to the owner and to Rodrigo (Thaís).

---

# Store publishing: acceptance criteria (S1 to S7 of `ROADMAP.md`)

Version 1, 2026-12-18. User request: "publish the app 100% complete through MCP". Plan and owners: `ROADMAP.md`,
"Store publishing" section (Rodrigo, 365830e). Limits, image sizes and forms, with sources: `STORE_RULES.md`. Keyword
guide: `guides/store-keywords.md`.

**These apply to every item S1 to S7:**
- [ ] **Nothing reaches a store without the user's approval of that action, every time**: upload, listing change,
      screenshots, rollout, submit for review, form answers. The approval shows exactly what changes (the `plan`).
- [ ] **Dry-run by default:** `validate` (offline) and `plan` (the exact difference between the project and the store)
      run with no credentials and change nothing.
- [ ] **Secrets never show:** credentials live in the macOS Keychain or `~/.forja/credentials/` (mode 600), referenced
      by name; never in MCP arguments or results, chat, `forja.json`, logs, the Console or the repository. A test
      looks for the secret in every output and fails if it finds it.
- [ ] **Tests against a local fake server** for Play and App Store Connect; `check.sh` never calls a real store. The
      first real call waits for the user.
- [ ] **What only the site can do** (create the app record, Apple App Privacy, Play content rating, "Contains ads",
      sign-in details, target audience) shows as a step for the user with the link and the answers to copy, and
      Forja marks it done only when the user says so.
- [ ] A store error becomes a plain-words line in the Console and in Problems, with the fix; the raw answer goes to
      the log without secrets.
- [ ] The AI does all of it through MCP, and the same through the CLI and the Publish screen.
- [ ] Generic: the example listing in tests and docs is "Meu Jogo" / "My Game", with no real game or studio name.
- [ ] Screen texts: the owner asks me for the keys; I deliver PT and EN on the same day.

## S1. Credentials (Mateus; MCP with Caio)
- [ ] `forja store login google` takes the service account JSON path and `forja store login apple` takes the `.p8`
      path, key id and issuer id; both save to the Keychain and delete nothing of the user's.
- [ ] Each login checks itself with one read-only call and says in plain words what is wrong (file not found, key
      revoked, no access to the app, clock out of sync).
- [ ] `forja store status` shows which stores are connected and since when, never the secret.
- [ ] `forja store logout` removes the saved credential.
- [ ] Proof: with the fake server, a good key, a bad key and a key with no access to the app.

## S2. Google Play (Mateus)
- [ ] Upload the AAB to a track (internal, closed, open, production), with release notes per language (500 characters
      each, `STORE_RULES.md` §1).
- [ ] Staged rollout: start at a percentage, raise, pause and resume.
- [ ] Listing per language: name, short and full description, icon, feature graphic, phone screenshots (and tablet,
      when present), video URL. Image types from the API list (`STORE_RULES.md` §2).
- [ ] Data safety from `store/forms/privacy.json`, sent as the CSV the API expects.
- [ ] Each change is one edit: `plan` shows it, the user approves it, then Forja commits it; on any error Forja deletes
      the edit and changes nothing.
- [ ] Proof with the fake server: a first internal release, a listing change in 2 languages, a 10% rollout raised to
      50%.

## S3. Apple (Mateus; MCP with Caio)
- [ ] Archive and export the `.ipa` with signing through the API (certificate and profiles), on the Mac, through
      `scripts/queue.sh`.
- [ ] Upload the build and wait for processing, showing progress; set export compliance (`usesNonExemptEncryption`)
      from `store/forms/export_compliance.json`.
- [ ] TestFlight: groups, testers by email, notes per language.
- [ ] App Store version: localizations (name, subtitle, keywords, description, promotional text, what's new, URLs),
      screenshots per device size, preview video, age rating from `store/forms/age_rating.json`, review information
      from `store/forms/review.json` (demo password read from the Keychain), submit for review.
- [ ] Proof with the fake server: a TestFlight build to one group, then a version with 2 languages submitted for review.
      Nothing real until the user asks (no Apple account in use today).

## S4. Screenshots and preview video by playing (Renan; Thaís and Sabrina help)
- [x] `forja run` with a bot plan captures, per language, the sizes of `STORE_RULES.md` §2 ("The capture set Forja
      makes"), in the game's orientation, with no alpha. (`store/capture.json`, `forja capture`, MCP `store_capture`;
      docs/STORE_MEDIA.md.)
- [x] The screens switch language through `set_language` (F27); each language gets its own set. (The run starts in
      the language: store code pt-BR, then pt; `all` = one set for every language.)
- [x] ~~Optional caption frame~~: dropped by the user (18/12). Forja only takes the prints (`store/captures/`, raw game
      screens at store size); the final store image (background, caption, art) is made by the user's AI in
      `store/screenshots/`, which the `store` tool uploads. Capturing again never touches those images.
- [x] App Store preview video: 15 to 30 s, 30 fps, at the preview size, H.264 (`STORE_RULES.md` §2); with sound from
      the game. (H.264 High 4.0, 11 Mbps, AAC 256k stereo; silent track when the game has no sound.)
- [ ] `validate` checks each file (size, format, count) before any upload.
- [x] LEVE: captures go through `scripts/queue.sh`, one game at a time; time and disk size in the log. (`seconds` and
      `bytes` in the result; test_scenes/store_media: 87.5 s and 86 MB for PT + EN.)
- [ ] Proof (`test_scenes/screens`): 5 captures in PT and EN at each size, and a 20 s preview; photos approved by me.
      Done in `test_scenes/store_media` (a scene that plays, PT and EN, captions): 5 captures per size and language,
      feature graphic and a 20 s preview. `test_scenes/store_media` accepted as the proof scene (Lara, 2026-12-18). Photos
      and preview approved by Lara on 2026-12-18 after two fixes (f5c3334: captures 1 s after each block passes the
      player; the preview plays `upbeat.ogg`, -22 dB average). Thaís's check still to do.

## S5. Listing as project data (Caio; Lara helps)
- [ ] `store/` folder: texts per language, screenshots, notes, and `store/forms/` with the answers of
      `STORE_RULES.md` §4. Readable JSON the AI edits through MCP.
- [ ] `validate` uses every limit and warning of `STORE_RULES.md` §1 and §2 (Apple keywords counted in UTF-8 bytes)
      and points to the file and field.
- [ ] A missing form answer is an error ("Answer X in Publish"), never a guess.
- [ ] MCP tool `store`: status, validate, plan, push; push asks for approval with the plan.
- [ ] Guide topic and the `forja-store` skill (in English), with `guides/store-keywords.md`.
- [ ] Proof (`test_scenes/store`): a neutral listing in PT and EN; one text over the limit and one banned word are
      pointed out; `plan` against the fake server shows the exact difference.

## S6. Publish screen (Fernanda; design by Yasmin)
- [ ] One place with: connected stores, listing per language with a live character counter per field, screenshots,
      forms with what is answered and what is missing, and the steps that only the site can do.
- [ ] **Send** shows the plan and asks for approval; nothing goes out by itself.
- [ ] Problems from `validate` show next to the field.
- [ ] LEVE: the closed screen costs nothing; open and idle, it does not request frames.
- [ ] Texts in PT and EN (keys from me).
- [ ] Proof: photos of the screen in PT and EN with one listing over the limit.

## S7. Store forms and texts (Lara; Thaís checks)
- [x] Limits per field, image sizes and the forms of both stores, with sources and date, in `STORE_RULES.md`
      (2026-12-18).
- [x] How the answers live as project data (`STORE_RULES.md` §4, proposal for Caio).
- [x] Keyword guide in English, `guides/store-keywords.md`, for the `forja-store` skill.
- [x] Criteria S1 to S7 (version 1, 2026-12-18).
- [x] Publish screen texts in PT and EN from Yasmin's design (`DESIGN_PUBLISH.md` §10), with store fields and forms:
      `TEXTS.md` §26 (e13f7b6). New keys come on the day Fernanda builds the screen.
- [ ] Check `STORE_RULES.md` again before the first real release, and when a store announces a change.
