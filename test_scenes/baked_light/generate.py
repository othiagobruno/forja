"""Gera a cena de teste da luz assada (peca 30): um bairro de blocos fixos num chao fixo, sol assado com sombra.
A mesma cena roda com luz em tempo real (sem a pasta lightmaps/) e com a luz assada (depois de assar).
Uso, nesta pasta: python3 generate.py"""
import json, random
random.seed(11)
N, PASSO = 16, 10.0          # 16 x 16 blocos de 10 m: 160 m de lado, regioes de 40 m
objs = [
    {"id": "camera", "position": [0, 45, 95], "rotation": [-28, 0, 0], "components": {"camera": {"fov": 60.0}}},
    {"id": "sol", "rotation": [-50, -30, 0], "components": {"light": {"kind": "directional", "intensity": 8000.0, "shadows": True, "baked": True}}},
    {"id": "chao", "static": True, "components": {"mesh": {"shape": "plane", "size": [180, 1, 180], "color": "#7a8088"}}},
]
for i in range(N):
    for j in range(N):
        x, z = (i - N / 2 + 0.5) * PASSO, (j - N / 2 + 0.5) * PASSO
        h = random.choice([3, 5, 8, 12, 16])
        cor = random.choice(["#c9c2b5", "#a8b0ba", "#d6b89a", "#9fb59a"])
        objs.append({"id": f"bloco_{i}_{j}", "static": True, "position": [x, h / 2, z], "components": {"mesh": {"shape": "box", "size": [6, h, 6], "color": cor}}})
# Duas bolas que se mexem: continuam com luz e sombra em tempo real.
objs.append({"id": "bola_a", "position": [-5, 2, 5], "components": {"mesh": {"shape": "sphere", "size": [2, 2, 2], "color": "#e05040"}, "script": {"path": "scripts/back_and_forth.rhai"}}})
json.dump({"objects": objs, "settings": {"regions": {"size": 40, "load": 400}}}, open("scenes/neighborhood.scene.json", "w"), indent=1, ensure_ascii=False)

# The light grid: a yard with a wall, a covered way and a red wall. The same three objects (matte, metal and a shader of the project)
# stand in the sun, in the shade, under the roof and by the red wall, and a box goes over the baked floor.
fixed = lambda id, at, size, color, shape="box": {"id": id, "static": True, "position": at, "components": {"mesh": {"shape": shape, "size": size, "color": color}}}
objs = [
    {"id": "camera", "position": [2, 8.5, 15], "rotation": [-27, 0, 0], "components": {"camera": {"fov": 50.0}}},
    {"id": "sun", "rotation": [-42, 62, 0], "components": {"light": {"kind": "directional", "intensity": 9000.0, "shadows": True, "baked": True}}},
    {"id": "lamp", "position": [-7, 2.6, -3.5], "components": {"light": {"kind": "point", "color": "#ffc080", "intensity": 60000.0, "range": 9, "shadows": True, "baked": True}}},
    fixed("floor", [0, 0, 0], [44, 1, 34], "#b8b0a4", "plane"),
    fixed("wall", [0, 2, 1], [0.5, 4, 8], "#d8d0c4"),
    fixed("roof", [-7, 3.65, -4], [7, 0.3, 6], "#a8a098"), fixed("way_left", [-10.35, 1.75, -4], [0.3, 3.5, 6], "#d8d0c4"), fixed("way_back", [-7, 1.75, -6.85], [6.4, 3.5, 0.3], "#d8d0c4"), fixed("way_right", [-3.65, 1.75, -4], [0.3, 3.5, 6], "#d8d0c4"),
    fixed("red_wall", [7, 1.5, -3.5], [8, 3, 0.4], "#e02818"),
]
for place, (x, z) in {"sun": (3.5, 4), "shade": (-3, 4), "roof": (-7.8, -2.2), "red": (6, -2)}.items():
    for i, (kind, look) in enumerate([("matte", {"color": "#f4f4f4"}), ("metal", {"color": "#f4f4f4", "metallic": 1.0, "roughness": 0.15}), ("shader", {})]):
        c = {"mesh": {"shape": "sphere", "size": [1.1, 1.1, 1.1], **look}}
        if kind == "shader": c["shader"] = {"path": "shaders/matte.wgsl"}
        objs.append({"id": f"{kind}_{place}", "position": [x + i * 1.3 - 1.3, 0.75, z], "components": c})
objs.append({"id": "box", "position": [6, 1.6, 7], "components": {"mesh": {"shape": "box", "size": [1.2, 1.2, 1.2], "color": "#4080e0"}, "script": {"path": "scripts/cross.rhai"}}})
json.dump({"objects": objs, "settings": {"sky": "gradient", "sky_color": "#4080d8", "horizon_color": "#c8d8e8", "ambient_brightness": 500}}, open("scenes/yard.scene.json", "w"), indent=1, ensure_ascii=False)
