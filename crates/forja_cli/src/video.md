# Cinematic video: a scene with life, filmed by itself

A scene with life is a game that plays itself: the `run` bot plays the player's part, scripts drive
the other characters, the camera changes angle at the right times and effects set the mood. Then just
record: `record_video` (or `video` in `run`) makes an MP4 with the game sound in `.forja/videos/`.

## Pieces
- Cars that drive themselves (the `vehicle` component, child wheels), in a "director" script or in the `bot`:
  `drive_path(id, [[x, y, z], ...], speed)` follows a path and brakes before curves;
  `chase(id, target, meters, speed)` chases (follows the trail when the target vanishes behind a building);
  `flee(id, from, speed)` runs away; `drive_to(id, point)` goes to a point. `stop(id)` removes the driver.
  By hand: `drive(id, throttle, steering, brake)`.
- A player with no person: `bot` in the plan, a script with `fn on_update(dt)` that sees the game and acts with
  `bot_axis`, `bot_press` or the car functions above.
- People, animals, birds, drones, balls: the same commands. `go_path`, `chase(id, target)`, `flee(id, from)` and
  `wander(id, meters)` (walks around by itself; great for the background). With `nav_agent` it walks; without it, it flies or glides.
- Camera shots: `shots` in the plan, a list of switches at set times: `{"at": 3, "camera": "top",
  "target": "car"}`. Ready-made kinds that follow the target: `chase` (behind, with lag), `side`, `top`
  (from above), `low` (skimming the ground), `orbit` (circles around, `speed` in degrees per second), `fixed` (still, looking at the
  target; `point` picks where), `dolly` (moves in to `to` meters), `crane` (rises to `to` meters), `mount` (attached to the target
  at the `point` offset, like an onboard camera) and `free` (free, moving with the `action` joystick); `roll` tilts. Adjust with
  `distance`, `height` and `fov` (lens). `transition`: `cut` (hard cut) or `blend` (smooth over `secs`).
  `time_scale` 0.3 = slow motion from that shot on; 1 goes back to normal. `camera` also takes the id of an
  object (a viewpoint or a `camera_rail`). In a script: `camera_shot`, `camera_to`, `play_rail`.
- Main camera following from behind: `camera_rig` with `follow`, `behind: true`, `offset` [0, height, distance],
  `turn_smooth` (lag in curves) and `lean` (sway). Shake: `shake(strength, seconds)`. Ending:
  `fade_screen("#000000", 1, 1.0)`.
- Mood: `visual` on the camera with `preset` (`fim_de_tarde` = golden hour, `por_do_sol` = sunset, `noite` = night, `retro`); the sun (`sun`, already
  exists) with `time_of_day` (17.5 = late afternoon); police light bar = two lights with `flicker: "siren"`, red with
  `flicker_offset` 0 and blue with 0.5.
- Effects: `particles` with `preset` (`smoke`, `dust`, `sparks`, `fire`, `explosion`) on a child of the car;
  `emit(id, "explosion")` fires an effect once.
- Sound: `audio` with `looped: true` (engine, siren, music) and `play_sound(file, volume)` at key moments. The video
  mixes everything at the right times. New file: `file_add`.

## Record
- `record_video` with `plan` (the same as `run`: `shots`, `bot`, `inputs`, `edits`...) and `format`:
  `vertical` (1080x1920, TikTok, Reels, Shorts), `horizontal` (1920x1080, YouTube) or `square`.
  `seconds` sets the length; `fps` 30 or 60; `quality` high (default) or normal. It returns the MP4 path and a frame
  from the middle for you to check.
- Playing step by step: `play_step` also takes `shots` (with `at` counted from now) and `play_stop` with
  `video: true` films the whole match.
- Before recording 20 s, check the shots with a short `run` and `screenshots` at the seconds of each switch.

## Full example: a police chase in 7 shots, with slow motion (copy and adjust)
1. `scene_edit` on the `main` scene (the `ground`, the `sun` and the `camera` already exist and get adjusted):
```json
[
 {"id": "ground", "position": [0, -0.5, -150], "components": {"mesh": {"size": [60, 1, 360], "color": "#4a4e54"}, "collider": {"friction": 0.9}}},
 {"id": "sun", "rotation": [-25, 50, 0], "components": {"light": {"intensity": 8000, "time_of_day": 17.5}}},
 {"id": "camera", "components": {"camera_rig": {"follow": "car", "behind": true, "offset": [0, 2.6, 7.5], "turn_smooth": 0.45, "lean": 4, "look_height": 0.8}, "visual": {"preset": "fim_de_tarde"}}},
 {"id": "car", "position": [0, 0.9, 0], "components": {"mesh": {"shape": "box", "size": [1.8, 0.7, 4], "color": "#d62828"}, "collider": {"shape": "box", "size": [1.8, 0.7, 4]},
   "rigidbody": {"kind": "dynamic", "mass": 1200}, "vehicle": {"wheels": [{"object": "c_fl", "steer": true}, {"object": "c_fr", "steer": true}, {"object": "c_rl", "drive": true}, {"object": "c_rr", "drive": true}], "engine_force": 12000, "max_speed": 18, "grip": 1.8}}},
 {"id": "c_fl", "parent": "car", "position": [-0.9, -0.35, -1.3]}, {"id": "c_fr", "parent": "car", "position": [0.9, -0.35, -1.3]},
 {"id": "c_rl", "parent": "car", "position": [-0.9, -0.35, 1.3]}, {"id": "c_rr", "parent": "car", "position": [0.9, -0.35, 1.3]},
 {"id": "smoke", "parent": "car", "position": [0, -0.4, 2.1], "components": {"particles": {"preset": "smoke", "rate": 30}}},
 {"id": "police", "position": [0, 0.9, 22], "components": {"mesh": {"shape": "box", "size": [1.8, 0.8, 4], "color": "#1d3557"}, "collider": {"shape": "box", "size": [1.8, 0.8, 4]},
   "rigidbody": {"kind": "dynamic", "mass": 1300}, "vehicle": {"wheels": [{"object": "p_fl", "steer": true}, {"object": "p_fr", "steer": true}, {"object": "p_rl", "drive": true}, {"object": "p_rr", "drive": true}], "engine_force": 14000, "max_speed": 20, "grip": 1.8}}},
 {"id": "p_fl", "parent": "police", "position": [-0.9, -0.35, -1.3]}, {"id": "p_fr", "parent": "police", "position": [0.9, -0.35, -1.3]},
 {"id": "p_rl", "parent": "police", "position": [-0.9, -0.35, 1.3]}, {"id": "p_rr", "parent": "police", "position": [0.9, -0.35, 1.3]},
 {"id": "siren_red", "parent": "police", "position": [-0.4, 0.6, 0], "components": {"light": {"kind": "point", "color": "#ff2020", "intensity": 80000, "range": 14, "flicker": "siren", "flicker_offset": 0}}},
 {"id": "siren_blue", "parent": "police", "position": [0.4, 0.6, 0], "components": {"light": {"kind": "point", "color": "#2060ff", "intensity": 80000, "range": 14, "flicker": "siren", "flicker_offset": 0.5}}},
 {"id": "building1", "position": [-20, 6, -40], "components": {"mesh": {"shape": "box", "size": [10, 12, 14], "color": "#8d99ae"}, "collider": {"shape": "box", "size": [10, 12, 14]}}},
 {"id": "building2", "position": [21, 9, -110], "components": {"mesh": {"shape": "box", "size": [10, 18, 16], "color": "#adb5bd"}, "collider": {"shape": "box", "size": [10, 18, 16]}}},
 {"id": "building3", "position": [-20, 5, -190], "components": {"mesh": {"shape": "box", "size": [10, 10, 20], "color": "#6c757d"}, "collider": {"shape": "box", "size": [10, 10, 20]}}},
 {"id": "director", "components": {"script": {"path": "scripts/director.rhai"}}}
]
```
2. `script_write` to `scripts/director.rhai`: the car flees along a curvy path and the police follow.
```rust
fn on_start() {
    drive_path("car", [[0.0, 0.0, -30.0], [12.0, 0.0, -70.0], [-10.0, 0.0, -120.0], [10.0, 0.0, -170.0], [0.0, 0.0, -290.0]], 17.0);
    chase("police", "car", 6.0, 19.0);
    after(17.0, "ending");
}
fn ending() { fade_screen("#000000", 1.0, 1.0); }
```
3. `record_video`, with the shots:
```json
{"format": "vertical", "seconds": 18, "plan": {"shots": [
 {"at": 0, "camera": "chase", "target": "car"},
 {"at": 3, "camera": "top", "target": "car", "height": 22},
 {"at": 5.5, "camera": "side", "target": "car", "distance": 7},
 {"at": 8, "camera": "low", "target": "police"},
 {"at": 10, "camera": "fixed", "target": "car", "time_scale": 0.35},
 {"at": 12, "camera": "orbit", "target": "car", "speed": 40, "time_scale": 1},
 {"at": 14.5, "camera": "chase", "target": "car", "transition": "blend", "secs": 0.8}
]}}
```
Look at the returned frame: if a shot looks bad (camera inside a building, car out of frame), record
a short `run` with `screenshots` at the seconds of that shot, adjust `distance`, `height` or `point` and record
again. The same seed gives the same video.
