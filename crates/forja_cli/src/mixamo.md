# Bring in a Mixamo character (and other 3D models)

The game only reads glTF (.glb), which is light and good for the phone. Other formats become .glb when they enter the project,
on the computer: `model_import` (MCP) or `forja import` (command line). None of this goes to the phone.

## Formats
- FBX (Mixamo, Unity Asset Store, most packs): mesh, texture, skeleton and animations.
- OBJ (with the .mtl next to it) and STL: shape only, no animation.
- glTF (.glb, .gltf): goes in as it is.
- .blend, .dae, .3ds and .ply: only with Blender installed on the computer (Forja runs it in the background). Without
  Blender, the error explains how to export to FBX or glTF.
- The file's unit becomes meters by itself (Mixamo comes in centimeters). Anything with a skeleton gets a half turn to
  face -Z, Forja's forward (`turn_around: false` turns that off).

## Mixamo character with several animations
1. On mixamo.com, download the character as FBX "With Skin" and each animation as FBX "Without Skin" (run, jump,
   idle, dance). Tick "In Place" on the ones that walk, or use `in_place: true` here.
2. `model_import` with all the files together (full paths on the computer or https:// addresses):
```json
{"files": ["/Users/you/Downloads/hero.fbx", "/Users/you/Downloads/idle.fbx", "/Users/you/Downloads/run.fbx", "/Users/you/Downloads/jump.fbx"], "to": "models/hero.glb", "in_place": true}
```
   It becomes ONE .glb with one animation per file, named after the file (run.fbx -> "run"). The answer has
   `clips` (name and seconds), `size` (width, height and depth in meters), `bones`, `root_motion` (animations
   that move by themselves, if not pinned) and `ms` (conversion time). The 1-frame still pose that Mixamo adds
   to the character is dropped, with a warning.
3. In the scene, the model on an object and the animations in the script:
```json
{"id": "hero", "components": {"model": {"path": "models/hero.glb"}, "script": {"path": "scripts/hero.rhai"}}}
```
```rust
fn on_start() { play_animation(this.id, "idle"); }
fn on_update(dt) {
    let a = axis("move");
    if a.y > 0.1 { play_animation(this.id, "run"); } else { play_animation(this.id, "idle"); }
    if just_pressed("jump") { play_once(this.id, "jump"); }
}
```
   `play_animation` loops with 0.2 s of blending between poses; `play_once` plays once and calls
   `on_animation_end(name)`. Asking again does not restart it, so it can stay in `on_update`.
4. Check with `run`: `screenshots` and `expect` with `animation("hero") == "run"`.

## A single file
- `file_add` with `path: "models/barrel.fbx"` (or .obj, .stl) and `from` (path or https) already saves
  `models/barrel.glb`.
- Command line: `forja import barrel.obj`, `forja import hero.fbx idle.fbx run.fbx --to models/hero.glb --in-place`.

## An animation is missing
The `animation` tool makes it on the character that is already in the game, without Mixamo: `{"action": "create", "scene": "main", "object": "hero", "name": "walk", "from": "walk", "preview": true}`. Read `guide` with topic `animation`.
