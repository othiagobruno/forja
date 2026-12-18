"""U5 proof scenes (light: lamp shadows, reflection probe, fog, decals). Run in test_scenes/light: python3 generate_u5.py"""
import json

def obj(id, pos=None, rot=None, **comps):
    o = {"id": id}
    if pos: o["position"] = pos
    if rot: o["rotation"] = rot
    o["components"] = comps
    return o

def mesh(shape, size, color="#ffffff", **kw): return dict(shape=shape, size=size, color=color, **kw)
def save(name, objs, settings=None):
    s = {"objects": objs}
    if settings: s["settings"] = settings
    json.dump(s, open(f"scenes/{name}.scene.json", "w"), indent=1, ensure_ascii=False)

NIGHT = {"sky": "gradient", "sky_color": "#0a1020", "horizon_color": "#1a2440", "ambient_color": "#8090b0", "ambient_brightness": 20}

def room(probe):
    objs = [
        # Floor: left half with the project shader (textured), right half plain material with the same image.
        obj("piso_shader", pos=[-2.5, 0, 0], mesh=mesh("plane", [5, 1, 10]), shader={"path": "shaders/textured.wgsl", "params": {"imagem": "textures/planks.png", "repetir": [2.5, 5]}}),
        obj("piso_comum", pos=[2.5, 0, 0], mesh=mesh("plane", [5, 1, 10], texture="textures/planks.png", texture_tile=2)),
        obj("parede_fundo", pos=[0, 2, -5], mesh=mesh("box", [10, 4, 0.2], "#c8b8a8")),
        obj("parede_esq", pos=[-5, 2, 0], mesh=mesh("box", [0.2, 4, 10], "#8a3030")),
        obj("parede_dir", pos=[5, 2, 0], mesh=mesh("box", [0.2, 4, 10], "#305a8a")),
        obj("teto", pos=[0, 4.05, 0], mesh=mesh("box", [10, 0.1, 10], "#d0d0d0")),
        obj("caixa", pos=[-2.6, 0.6, -2.4], rot=[0, 25, 0], mesh=mesh("box", [1.2, 1.2, 1.2], "#e0a040")),
        obj("coluna", pos=[2.6, 1.0, -2.2], mesh=mesh("cylinder", [0.6, 2.0, 0.6], "#40c070")),
        obj("esfera_metal", pos=[0, 0.9, 0], mesh=mesh("sphere", [1.6, 1.6, 1.6], "#f0f0f0", metallic=1.0, roughness=0.05)),
        obj("lampada_e", pos=[-3, 3.2, 1.5], light={"kind": "point", "color": "#ffb066", "intensity": 90000, "range": 12, "shadows": True}),
        obj("lampada_d", pos=[3, 3.2, 1.5], light={"kind": "point", "color": "#ffd8a0", "intensity": 90000, "range": 12, "shadows": True}),
        obj("spot", pos=[0, 3.9, 2.5], rot=[-60, 0, 0], light={"kind": "spot", "color": "#cfe3ff", "intensity": 140000, "range": 10, "angle": 50, "shadows": True}),
        obj("camera", pos=[0, 2.0, 7.5], rot=[-9, 0, 0], camera={"fov": 60}),
    ]
    if probe: objs.append(obj("sala", pos=[0, 2, 0], reflection_probe={"size": [10, 4, 10]}))
    return objs

save("room", room(True), NIGHT)
save("room_without_probe", room(False), NIGHT)
