# 3D models written as text
You write a short text and Forja builds the 3D model: `models/<name>.sculta` becomes `models/<name>.glb`. The open game and
the open editor change the model at once. Good for props, tools, furniture, machines, buildings and low poly scenery. Not for
characters or organic shapes: bring those with `model_import`.

## Steps
1. `model_sculpt` with `{"action": "write", "name": "crate", "source": "...", "preview": true}`. Look at the picture.
2. `scene_edit`: put `{"model": {"path": "models/crate.glb"}}` on an object.
3. To adjust, `{"action": "set", "name": "crate", "values": {"width": 1.4}}`. `get` returns the text, `list` the models.

An error saves nothing and says what to fix. `undo` gives back the old text and the old model.

## Numbers the person can change
A line with only a number becomes a slider in the editor. Say the range, the step and what it is:

```
width  = 1.2   # @param 0.5..3 step 0.1 Width
height = 0.8   # @param 0.3..2 step 0.1 Height
edge   = 0.03  # @param 0.01..0.1 step 0.01 Rounded edge

body = box(width, width, height, z0=0) | bevel(sharp, edge, segs=2) | mat("wood", color=(0.55, 0.36, 0.2), roughness=0.8)
lid  = box(width + 0.06, width + 0.06, 0.08) | bevel(sharp, 0.01) | on(body) | mat("iron", color=(0.3, 0.3, 0.33), metallic=1, roughness=0.4)
```

Put every important measure in a named number and use the name in the shapes: the person changes one and the model follows.

## In the editor
With the object selected, the Modeling panel of the Scene tab shows the sliders and three tools for the mouse: pull a face
(P), make a smaller face inside it (I) and round its edges (B; close to an edge, only that one). Each one adds a line to the
end of the text, like `body = body | extrude("top", 0.2)`. Keep those lines when you write the text again: they are the person's work.
A line with fixed coordinates (`add(extrude2d(...))`, `"x>0.5"`) came from a face without a name: it does not follow the
numbers when a measure changes. When the person asks for a change that breaks it, write the shape with names instead.

## Rules
- In the text Z is up and the unit is the meter. In the game the model stands on Y, and the front of the text (-Y) looks at +Z.
- Start at the ground: `z0=0` puts the base of a shape at height 0, so the object's position is where it stands.
- One name is one part. A name that starts with `_` is a helper and does not go into the model.
- A shape used to cut also stays out: `hole = cyl(0.2, 3)` then `body = box(1, 1, 1) | cut(hole)`.
- Every part must be a closed solid.
- Many equal pieces (bars, bolts, planks): write one helper and place it. `_bar = box(0.1, 0.1, 1, z0=0)` then
  `bars = inst(_bar, at=[(-1, 0, 0), (0, 0, 0), (1, 0, 0)])`. The copies share one mesh, so they cost almost nothing. A copy
  has the shape that the helper had on that line, and the mouse tools do not change it.
- `load(...)` and every other way to read files are off.
- Few sides are lighter: `cyl(r, h, segs=12)`. The answer says the triangles of each part.

## Language
