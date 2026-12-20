"""The light of the sky (settings.sky_light): a court with blocks, balls and a roof in the sun, and the same court without
it. Run in test_scenes/light: python3 generate_sky_light.py (scenes sky_light and sky_light_off, and sky_light_shader with
the colors drawn by a project shader). The shadows must be soft and a little blue, not black, with more light on what faces up."""
import json

def mesh(id, shape, size, pos, color, shader, rot=None, rough=0.8, metal=0.0):
    c = {"mesh": {"shape": shape, "size": size, "color": color, "roughness": rough, "metallic": metal}}
    if shader: c["shader"] = {"path": "shaders/lit.wgsl", "params": {"color": color}}
    o = {"id": id, "position": pos, "components": c}
    if rot: o["rotation"] = rot
    return o

def scene(sky_light, ambient, shader=False, sky="gradient"):
    s = {"sky": sky, "sky_color": "#87b9e8", "ambient_brightness": ambient}
    if sky_light: s["sky_light"] = sky_light
    m = lambda *a, **k: mesh(*a, shader, **k)
    return {"settings": s, "objects": [
        {"id": "camera", "position": [0, 3.4, 11], "rotation": [-12, 0, 0], "components": {"camera": {"fov": 50}}},
        {"id": "sun", "rotation": [-48, 40, 0], "components": {"light": {"kind": "directional", "intensity": 9000, "shadows": True}}},
        m("ground", "box", [60, 0.2, 60], [0, -0.1, 0], "#b9b2a3"),
        m("white", "box", [2, 2, 2], [-5, 1, 0], "#f2f2f2", rot=[0, 25, 0]),
        m("gray", "box", [2, 2, 2], [-1.8, 1, -1], "#808080", rot=[0, 25, 0]),
        m("red", "box", [2, 2, 2], [1.6, 1, 0], "#c0392b", rot=[0, 25, 0]),
        m("ball", "sphere", [2, 2, 2], [4.8, 1, 1], "#e8e4dc"),
        m("post_a", "box", [0.3, 3.2, 0.3], [-4.5, 1.6, -6], "#d8d2c4"),
        m("post_b", "box", [0.3, 3.2, 0.3], [4.5, 1.6, -6], "#d8d2c4"),
        m("roof", "box", [10, 0.3, 5], [0, 3.35, -7], "#c9c2b2"),
        m("wall", "box", [10, 3.2, 0.3], [0, 1.6, -9.3], "#e3ddcf"),
    ]}

if __name__ == "__main__":
    for name, s in {"sky_light": scene(1.0, 80.0), "sky_light_off": scene(0.0, 300.0), "sky_light_shader": scene(1.0, 80.0, shader=True)}.items():
        json.dump(s, open(f"scenes/{name}.scene.json", "w"), indent=1)
