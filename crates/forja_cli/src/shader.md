# Project shaders

A `shader` on an object with `mesh` or `model` draws it with a project file instead of the material:

```json
"shader": {"path": "shaders/water.wgsl", "params": {"speed": 2}}
```

Save the file with `script_write`: it returns the error with its line. An error in the file turns the object into a
pink and black checkerboard, and `validate` shows `shader_error` with the line.

## The .wgsl file

It only writes one function:

```wgsl
fn surface(s: Surface, p: Params) -> vec4<f32>
```

`s` has:
- `position`, `normal`, `uv`, `view` (toward the camera), `camera`, `time`, `screen`. On a shape, `uv` goes from 0 to 1 over each
  side, from its top left corner (with `texture_tile`, over each repeat);
- `sun_dir`, `sun_color`, `ambient` (the ambient light plus the light of the sky, `sky_light`), `shadow` (sun shadow: 1 in sun,
  0 in shadow);
- `color`: the color painted on the points of the mesh, white without one. Multiply yours by `s.color.rgb`: it is also how
  `vary_color` of `scatter` gives each copy its own color;
- `quality`: 0 low, 1 medium, 2 high. Skip the expensive parts on the phone.

Helpers:
- `forja_light(s, color, shine)`: the color with the sun, its shadow, the ambient and the lamps. The cheap one;
- `forja_lit(s, color, metal, smooth)`: closer to the plain material, with metal and what the surroundings reflect;
- `forja_lamps(s, color, shine_color, smooth)`: only the lamps and spotlights, to add to a light of your own (`toon`);
- `forja_reflect(s, direction, smooth)`: what the surroundings reflect in a direction (reflection probe, sky or ambient);
- `forja_noise(v2)`, `forja_hash(v2)`: 0 to 1, smooth or a different number per point.

For a light of your own, the color of a matte surface in the sun is
`color * (s.ambient + s.sun_color * max(dot(normalize(s.normal), s.sun_dir), 0.0) * s.shadow / 3.14159)`.

## Moving the surface (optional)

A second function, `displace`, moves each point of the mesh: wind on plants, waves, a flag, a pulse. The shadow and the
light follow it.

```wgsl
// @reach 2
fn displace(v: Point, p: Params) -> vec3<f32> {
    return vec3(0.0, sin(v.position.x * 2.0 + v.time) * p.height, 0.0);
}
```

It returns how far the point goes, in meters, in the world's axes. `v` has:
- `position` and `normal` in the world, `uv`, `color` (the vertex color, white without one), `time`;
- `origin`: the object's place in the world. Use it to give each object its own moment. With `scatter`, each copy is an
  object here: it has its own `origin` and `local`;
- `local`: the point in the object, before its size and rotation;
- `wind`: the scene's wind in m/s (`settings.wind`, `set_wind`).

Good to know:
- Only the points of the mesh move, and a `plane` has just the 4 corners. Give it `"divisions": 64` in the `mesh` for
  waves (up to 256 pieces on each side).
- `// @reach 2` says how far a point can go, in meters (empty = 1). An object that goes farther can disappear near the
  edge of the screen.
- Read an image here with `tex_name_level(uv, 0.0)`; `tex_name(uv)` only works in `surface`.
- The light follows a movement that depends on `position` or `local`. One that depends only on `uv` moves the surface
  but keeps the old light.
- The physics does not see it: the collider stays where it was.
- Ready examples: `wind` and `waves`. For grass and leaves, `wind` has `through` (0.5 = half of the sun's light passes to the
  other side, so they are not dark from behind) and `dark_base` (the bottom of the image gets dark).

## Parameters

A parameter is a comment line. It becomes a field in the inspector and `p.<name>` in the shader:

```wgsl
// @param speed float = 1 0..4 Help text
```

Types: float, color, vec2, vec3, vec4. Up to 16.

## Textures

Up to 4:

```wgsl
// @param stone texture = textures/stone.png
```

- Use `= white` for no image.
- A data image (height, mask, normal map, noise) takes `linear` before the `=`; the shader gets the number stored in
  the file.
- Read it with `tex_stone(uv)`, outside an `if` that depends on the pixel, or with `tex_stone_level(uv, 0.0)`
  anywhere.
- The image repeats at the edges and gets smaller versions (mipmaps): far away `tex_stone(uv)` reads an averaged
  version, with no shimmer. A table read at an exact spot (palette, color ramp) uses `tex_stone_level(uv, 0.0)`,
  which always reads the full image (on medium and low, up to 2048 and 1024 pixels on its biggest side). The value in the scene is the image path.

## Options

- `// @blend`: transparent by alpha.
- `// @additive` (or `// @blend additive`): adds color × alpha to what is behind (glow, halo, neon); black adds nothing. The component's `"blend": "additive"` or `"normal"` overrides the file. It still casts shadows: give the object `"cast_shadows": false`.
- `// @cutout`: a hole where `surface` returns an alpha below 0.5, solid in the rest (leaf, fence, grate). The shadow has
  the same holes. It costs less than `@blend` and never shows in the wrong order. The component's `"blend": "cutout"`
  does the same to any file that returns the image's alpha, like the example `wind`.
  - The shadow calls `surface` too: the alpha cannot depend on `camera`, `view`, `shadow` or the light.
  - Leave 2 clear pixels around the image. It repeats at the edges, so the other side would show as a thin line.
- `// @double_sided`: draws both sides.
- `// @no_shadow`: no shadow.

## From a script

`set_shader_param(id, "name", value)` can run every frame. The value is a number, `"#rrggbb"`, `[x, y, z]`,
`position(id)`, or the image path of a texture.

## Many objects

Objects of the same shape, with the same file and the same values, are drawn together: 200 equal plants cost about the
same as one. Each different value makes one more group, so use a few kinds (3 heights, 4 colors) instead of a random value
per object. For variety without a new value, tint by place in the file: `forja_noise(s.position.xz * 0.2)` changes slowly
from one spot to the next. An object that a script changes with `set_shader_param` is drawn alone.

## Shader graph (blocks instead of text)

`script_write` with `shaders/<name>.shadergraph.json` saves the graph and writes `shaders/<name>.wgsl` next to it.
Use that `.wgsl` as the `shader` path, and never edit it by hand.

```json
{"nodes": [{"id": 1, "kind": "output", "values": {"smooth": 0.5}},
           {"id": 2, "kind": "param_color", "values": {"name": "tint", "default": "#ff8800", "help": "Surface color"}}],
 "links": [{"from": 2, "out": "rgb", "to": 1, "in": "base"}]}
```

- One `output` block, with inputs base, emission, metal, smooth, alpha, normal and displace. Options at the top: `unlit`,
  `blend`, `cutout`, `double_sided`, `no_shadow`, `reach`.
- `displace` moves the points of the mesh, in meters (the `displace` function above, with the same care: a `plane` needs
  `divisions`). `reach` says how far a point can go (empty = 1). `local`, `origin` and `wind` only work for it; `view`,
  `camera`, `screen`, `sun`, `ambient` and `fresnel` only for the other inputs. Ready example: `flag`.
- An input without a wire uses `values.<input>`: a number, a list or `"#rrggbb"`.
- Parameter blocks (`param_float`, `param_color`, `param_vec2` to `param_vec4`, `texture`) take `name`, `default`,
  `min`/`max`, `help`, and `linear` for a data texture. They become the inspector fields and the `set_shader_param`
  names.
- A `texture` connects only to `sample_texture`.
- A number fits any vector; math blocks follow the widest input.
- On an error, the answer has the `node` that caused it and the block list. The full list is in `graph_blocks` below,
  as `kind(inputs) -> outputs`.

## Examples

The editor copies these into `shaders/`; their names are in `examples` below. They are neutral starting points.
