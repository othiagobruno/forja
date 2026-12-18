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

def room(probe, decals=25, shadows=True):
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
        obj("lampada_e", pos=[-3, 3.2, 1.5], light={"kind": "point", "color": "#ffb066", "intensity": 90000, "range": 12, "shadows": shadows}),
        obj("lampada_d", pos=[3, 3.2, 1.5], light={"kind": "point", "color": "#ffd8a0", "intensity": 90000, "range": 12, "shadows": shadows}),
        obj("spot", pos=[0, 3.9, 2.5], rot=[-60, 0, 0], light={"kind": "spot", "color": "#cfe3ff", "intensity": 140000, "range": 10, "angle": 50, "shadows": shadows}),
        obj("camera", pos=[0, 2.0, 7.5], rot=[-9, 0, 0], camera={"fov": 60}),
    ]
    if probe: objs.append(obj("sala", pos=[0, 2, 0], reflection_probe={"size": [10, 4, 10]}))
    # 25 decals on the floor (both halves): stains, footprints, a burn mark and a tire track.
    imgs = ["stain", "footprint", "scorch", "footprint", "stain"]
    cols = 5 if decals <= 25 else 10
    for i in range(decals):
        x, z = (i % cols) * (9.0 / cols) - 4.0, (i // cols) * (8.0 / max(1, (decals + cols - 1) // cols)) - 3.0
        img = imgs[i % 5]
        size = [0.9, 1.0, 0.9] if img != "footprint" else [0.6, 1.0, 0.8]
        objs.append(obj(f"marca{i:02}", pos=[x, 0.0, z], rot=[0, (i * 37) % 360, 0], decal={"image": f"textures/decals/{img}.png", "size": size, "opacity": 0.9}))
    if decals: objs.append(obj("pneu", pos=[1.2, 0.0, 2.6], rot=[0, 90, 0], decal={"image": "textures/decals/tire_mark.png", "size": [0.5, 1.0, 6.0]}))
    return objs

save("room", room(True), NIGHT)
save("room_without_probe", room(False), NIGHT)
# Cost scenes (measure_u5.py): the same room without the piece being measured.
save("room_bare", room(False, decals=0), NIGHT)
save("room_no_shadows", room(False, decals=0, shadows=False), NIGHT)
save("room_probe", room(True, decals=0), NIGHT)
save("room_decals100", room(False, decals=100), NIGHT)
live = room(True, decals=0)
live[-1]["components"]["reflection_probe"]["update_every"] = 30
save("room_probe_live", live, NIGHT)

# Fog in a valley: exponential fog with density, full up to 9 m and thinning above, sun low behind the hills (glow).
# 25 decals on the terrain relief (burn marks and stains) near the camera.
def valley(fog):
    objs = [
        obj("camera", pos=[0, 40, 150], rot=[-10, 0, 0], camera={"fov": 55}),
        obj("sol", rot=[-12, 160, 0], light={"kind": "directional", "intensity": 9000, "shadows": True}),
        obj("chao", terrain={"heightmap": "images/heightmap.png", "size": [400, 45, 400], "layers": [{"texture": "images/grass.png"}], "texture_scale": 6.0, "lod_distance": 60.0}),
    ]
    for i in range(25):
        x, z = (i % 5) * 7 - 14, (i // 5) * 7 + 95
        objs.append(obj(f"queimado{i:02}", pos=[x, 20, z], rot=[0, i * 41 % 360, 0], decal={"image": f"textures/decals/{['scorch', 'stain'][i % 2]}.png", "size": [4, 60, 4]}))
    s = {"sky": "gradient", "sky_color": "#7fa8d8", "horizon_color": "#e8d8c0", "ambient_brightness": 250}
    if fog: s.update({"fog_density": 0.03, "fog_height": 9, "fog_thickness": 5, "fog_color": "#c8ccd4"})
    return objs, s

save("valley_fog", *valley(True))
save("valley", *valley(False))
