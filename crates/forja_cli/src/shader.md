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
- `position`, `normal`, `uv`, `view` (toward the camera), `camera`, `time`, `screen`;
- `sun_dir`, `sun_color`, `ambient` (the ambient light plus the light of the sky, `sky_light`), `shadow` (sun shadow: 1 in sun,
  0 in shadow);
- `quality`: 0 low, 1 medium, 2 high. Skip the expensive parts on the phone.

Helpers: `forja_light(s, color, brightness)` (it already darkens in the sun's shadow), `forja_noise(v2)`,
`forja_hash(v2)`.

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
  which always reads the full image. The value in the scene is the image path.

## Options

- `// @blend`: transparent by alpha.
- `// @additive` (or `// @blend additive`): adds color × alpha to what is behind (glow, halo, neon); black adds nothing. The component's `"blend": "additive"` or `"normal"` overrides the file. It still casts shadows: give the object `"cast_shadows": false`.
- `// @double_sided`: draws both sides.
- `// @no_shadow`: no shadow.

## From a script

`set_shader_param(id, "name", value)` can run every frame. The value is a number, `"#rrggbb"`, `[x, y, z]`,
`position(id)`, or the image path of a texture.

## Shader graph (blocks instead of text)

`script_write` with `shaders/<name>.shadergraph.json` saves the graph and writes `shaders/<name>.wgsl` next to it.
Use that `.wgsl` as the `shader` path, and never edit it by hand.

```json
{"nodes": [{"id": 1, "kind": "output", "values": {"smooth": 0.5}},
           {"id": 2, "kind": "param_color", "values": {"name": "tint", "default": "#ff8800", "help": "Surface color"}}],
 "links": [{"from": 2, "out": "rgb", "to": 1, "in": "base"}]}
```

- One `output` block, with inputs base, emission, metal, smooth, alpha and normal. Options at the top: `unlit`,
  `blend`, `double_sided`, `no_shadow`.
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
