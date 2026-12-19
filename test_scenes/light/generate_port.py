"""Proof scenes for render options used by ports from other engines: an object without shadow, an additive
material, render layers (camera and reflection probe) and a reflection probe with 6 ready-made faces.
Run in test_scenes/light: python3 generate_port.py

- port: a glowing strip that casts no shadow next to a box that does; an additive glow on the floor; a chrome sphere
  whose probe draws layers 0 and 3 (the white panel on layer 3 shows only in the reflection) while the camera draws
  layers 0 and 2 (the pink ring on layer 2 shows only in the camera).
- port_plain: the same scene with every option at its default (strip with shadow, normal blend, no layers).
- port_faces: the probe takes 6 images (images/cube/*.png, made from the probe that port calculated, by
  faces_from_probe.py) instead of capturing; the sphere must look the same as in port.
"""
import json

def obj(id, pos=None, rot=None, extra=None, **comps):
    o = {"id": id}
    if pos: o["position"] = pos
    if rot: o["rotation"] = rot
    if extra: o.update(extra)
    o["components"] = comps
    return o

def mesh(shape, size, color="#ffffff", **kw): return dict(shape=shape, size=size, color=color, **kw)
def save(name, objs, settings=None):
    s = {"objects": objs}
    if settings: s["settings"] = settings
    json.dump(s, open(f"scenes/{name}.scene.json", "w"), indent=1, ensure_ascii=False)

DARK = {"sky": "color", "sky_color": "#05070c", "ambient_color": "#8090b0", "ambient_brightness": 15}
FACES = [f"images/cube/{n}.png" for n in ["px", "nx", "py", "ny", "pz", "nz"]]

def port(options, faces=False):
    on = options
    objs = [
        obj("piso", mesh=mesh("plane", [14, 1, 14], "#30343c", roughness=0.6)),
        obj("parede", pos=[0, 2.5, -4], mesh=mesh("box", [14, 5, 0.2], "#4a505c")),
        # The strip glows and, with the option, casts no shadow on the wall; the box beside it does.
        obj("faixa", pos=[-3.2, 1.6, -2.4], extra={"cast_shadows": False} if on else None,
            mesh=mesh("box", [0.15, 2.4, 0.15], "#ffffff", emissive=6.0)),
        obj("caixa", pos=[-1.8, 0.6, -2.4], mesh=mesh("box", [1.0, 1.2, 1.0], "#c08040")),
        # Additive glow in front of the strip and the box: adds light (the box stays visible behind it, brighter);
        # with the normal blend the box fades behind the orange. Additive surfaces still cast shadows: hence cast_shadows.
        obj("brilho", pos=[-2.6, 0.9, -1.6], rot=[90, 0, 0], extra={"cast_shadows": False} if on else None, mesh=mesh("plane", [2.2, 1, 1.4], "#ff7a20"),
            materials={"*": {"blend": "additive", "opacity": 0.7, "unlit": True}} if on else {"*": {"opacity": 0.7, "unlit": True}}),
        obj("esfera", pos=[1.4, 1.2, -0.6], mesh=mesh("sphere", [1.8, 1.8, 1.8], "#f4f4f4", metallic=1.0, roughness=0.04)),
        # Layer 3: only in the reflection (the camera draws 0 and 2). Layer 2: only in the camera (the probe draws 0 and 3).
        obj("painel", pos=[-0.8, 2.8, 1.6], rot=[-60, 20, 0], extra={"render_layer": 3} if on else None,
            mesh=mesh("box", [3.0, 0.1, 1.6], "#ffffff", emissive=8.0)),
        obj("anel", pos=[4.2, 1.4, -1.6], rot=[90, 0, 0], extra={"render_layer": 2} if on else None,
            mesh=mesh("torus", [1.4, 0.3, 1.4], "#ff3cc8", emissive=5.0)),
        # Project shader with // @additive: a round glow in front of the ring (the ring shows through it). In port_plain
        # the component's blend "normal" overrides the file, and the plane hides the ring.
        obj("halo", pos=[4.2, 1.4, -1.0], rot=[90, 0, 0], extra={"cast_shadows": False}, mesh=mesh("plane", [2.2, 1, 2.2]),
            shader={"path": "shaders/glow.wgsl", **({} if on else {"blend": "normal"})}),
        obj("sol", rot=[-35, 30, 0], light={"kind": "directional", "intensity": 3000, "shadows": True}),
        obj("spot", pos=[-2.4, 4.5, 1.5], rot=[-65, -20, 0], light={"kind": "spot", "color": "#fff0dd", "intensity": 120000, "range": 12, "angle": 55, "shadows": True}),
        obj("camera", pos=[0, 2.2, 7.0], rot=[-10, 0, 0], camera={"fov": 55, **({"render_layers": [0, 2]} if on else {})}),
    ]
    probe = {"size": [14, 6, 10]}
    if on: probe["render_layers"] = [0, 3]
    if faces: probe = {"size": [14, 6, 10], "faces": FACES}
    objs.append(obj("estudio", pos=[1.4, 1.2, -0.6], reflection_probe=probe))
    return objs

save("port", port(True), DARK)
save("port_plain", port(False), DARK)
save("port_faces", port(True, faces=True), DARK)
