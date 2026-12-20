# Animations made by you

The `animation` tool (CLI: `forja animation '<json>'`) creates animations for anything in the game:

- **Character or model with bones**: writes `animations/<name>.glb`. Other characters with the same kind of skeleton can play the same file.
- **Model made of pieces, without bones** (a cabinet, a robot, a vehicle): the same, with the names of its pieces.
- **Object without a model**, or any object moved as a whole: the movement goes in the `timeline` of the object and its children.

## Character that walks, in two calls

```json
{"action": "create", "scene": "main", "object": "hero", "name": "walk", "from": "walk", "preview": true}
```

It saves the file, adds it to the object's `animations_from` and returns pictures. `ground_speed` in the answer is the speed (meters per second, with the object at scale 1) where the feet do not slide: move the character at that speed. In the script:

```rhai
fn on_update(dt) {
  let m = axis("move");
  if m.x != 0.0 || m.y != 0.0 { play_animation(this.id, "walk"); } else { play_animation(this.id, "idle"); }
}
```

Library: `walk`, `run`, `idle`, `jump` (plays once), `wave`. They fit any model with two legs, of any size. `"seconds": 1.3` makes it slower. Your tracks change only what you want:

```json
{"action": "create", "model": "models/hero.glb", "name": "walk_tired", "from": "walk", "seconds": 1.4,
 "tracks": [{"part": "chest", "field": "turn", "keys": [{"time": 0, "value": [-18, 0, 0]}]},
            {"part": "head", "field": "turn", "keys": [{"time": 0, "value": [-15, 0, 0]}]}]}
```

## Writing one from zero

1. `{"action": "inspect", "model": "models/hero.glb"}`: the parts, where they are and where each one points. The names on the left work on every character: `pelvis`, `spine`, `chest`, `neck`, `head`, and with `_left` / `_right`: `shoulder`, `upper_arm`, `forearm`, `hand`, `thigh`, `shin`, `foot`, `toes`. The exact name of a bone or piece also works (tail, wheel, lid).
2. `create` with `seconds`, `loop` and `tracks`.
3. Look at the pictures (`preview`), fix and create again with the same name. `get` returns the tracks of one that exists.

Everything is in the axes of the character, never of the bone: **right is +X, up is +Y, forward is -Z**. Each track is one part and one field:

| field | value | use it for |
|---|---|---|
| `turn` | degrees [x, y, z] from the rest pose | trunk, head, a leg that kicks, lids and doors. `+x` raises what points forward and swings a hanging leg or arm forward (so the trunk leans forward with `-x`), `+y` turns to the left, `+z` tilts to the left |
| `point` | direction [x, y, z] | arms. `[0, -1, 0]` = hanging, `[0, 0, -1]` = forward, `[1, 0, 0]` = out to the right, `[0, 1, 0]` = up. Works the same on a model with open arms (T pose) |
| `reach` | place [x, y, z] of a foot or hand | feet on the ground: `[0, 0, 0]` is where the foot stands at rest, and the knee bends alone. A hand counts from its shoulder |
| `move` | meters [x, y, z] from the rest place | pelvis going up and down, drawers, pistons |
| `scale` | a number or [x, y, z] | 1 = original |

- `"mirror": 0.5` also plays the track on the other side, half an animation later (the other leg of a walk). `"mirror": 0` = both sides together.
- Without `curve`, the movement flows through the keys. `"curve": "linear"` on a foot that stays on the ground keeps the speed constant and the foot does not slide. `"in"`, `"out"`, `"bounce"` and the others work too.
- With `loop: true`, leave out the last key: it comes back to the first one by itself.
- One key only = the part holds that pose the whole time.
- `"unit": "leg"`: 1 = the leg of the model, in `move` and `reach`. The same animation fits a child and a giant.

A kick, played once:

```json
{"action": "create", "scene": "main", "object": "hero", "name": "kick", "seconds": 0.7, "preview": true, "tracks": [
 {"part": "pelvis", "field": "move", "keys": [{"time": 0, "value": [0, -0.03, 0]}]},
 {"part": "foot_left", "field": "reach", "keys": [{"time": 0, "value": [0, 0, 0]}]},
 {"part": "thigh_right", "field": "turn", "keys": [{"time": 0, "value": [0, 0, 0]}, {"time": 0.2, "value": [-30, 0, 0]}, {"time": 0.35, "value": [80, 0, 0]}, {"time": 0.7, "value": [0, 0, 0]}]},
 {"part": "shin_right", "field": "turn", "keys": [{"time": 0, "value": [0, 0, 0]}, {"time": 0.2, "value": [-70, 0, 0]}, {"time": 0.35, "value": [0, 0, 0]}, {"time": 0.7, "value": [0, 0, 0]}]},
 {"part": "upper_arm_left", "field": "point", "mirror": 0, "keys": [{"time": 0, "value": [-0.3, -1, 0]}]}]}
```

`warnings` in the answer say what looks wrong: a foot under the ground, a foot that slides, a loop that jumps, a limb that does not get there. Always look at the pictures too.

## Object without a model

`part` is `""` for the object itself or the id of a child. `turn`, `move` and `scale` count from how it is in the scene. `"play": true` starts it with the scene; without it, `play_timeline(id)`.

```json
{"action": "create", "scene": "main", "object": "coin", "name": "spin", "seconds": 2, "loop": true, "play": true, "tracks": [
 {"part": "", "field": "turn", "keys": [{"time": 0, "value": [0, 0, 0]}, {"time": 2, "value": [0, 360, 0], "curve": "linear"}]},
 {"part": "", "field": "move", "keys": [{"time": 0, "value": [0, 0, 0]}, {"time": 1, "value": [0, 0.2, 0]}]}]}
```

## When the model does not bend

A model with a single piece and no skeleton can only move as a whole (`inspect` says so). To walk it needs bones: bring a version with a skeleton (Mixamo adds one for free, read `guide('mixamo')`).
