"""Cena de teste neutra da rede de caminhos (path_graph), da multidao (crowd) e do objeto reaproveitado.
Quarteiroes de caixas, 60 veiculos com fisica e 100 pessoas so em volta da camera, que passeia pela cena.
- main: 12 x 12 quarteiroes. Com o argumento "grande", gera tambem 40 x 40 (1 MB, fora do git), para provar que o
  tamanho da cena nao pesa.
- vazia: a mesma de main sem ninguem, para medir a diferenca.
Rodar: python3 testes/caminhos/gerar.py"""
import json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
STEP = 50          # metros de um cruzamento ao outro
WALK = 8           # do centro da rua ate a calcada


def box(i, at, size, color, **more):
    return {"id": i, "position": at, "components": {"mesh": {"shape": "box", "size": size, "color": color}, **more}}


def city(n, people=100, cars=60):
    half = STEP * (n - 1) / 2
    road = {"points": [[x * STEP, 0, z * STEP] for x in range(n) for z in range(n)], "links": [], "side": 2.2, "corner": 11, "room": 1}
    for x in range(n):
        for z in range(n):
            i = x * n + z
            # As avenidas (uma a cada tres) tem a preferencia e andam mais rapido.
            if z + 1 < n: road["links"].append({"from": i, "to": i + 1, "speed": 13 if x % 3 == 0 else 9, **({"priority": 1} if x % 3 == 0 else {})})
            if x + 1 < n: road["links"].append({"from": i, "to": i + n, "speed": 9})
    walk, corner = {"points": [], "links": [], "side": 0.5, "corner": 0.6, "room": 1.2}, {}
    for x in range(n - 1):
        for z in range(n - 1):
            for k, (a, b) in enumerate([(WALK, WALK), (STEP - WALK, WALK), (STEP - WALK, STEP - WALK), (WALK, STEP - WALK)]):
                corner[x, z, k] = len(walk["points"])
                walk["points"].append([x * STEP + a, 0, z * STEP + b])
            for k in range(4): walk["links"].append({"from": corner[x, z, k], "to": corner[x, z, (k + 1) % 4]})
    for x in range(n - 1):
        for z in range(n - 1):
            if x + 1 < n - 1: walk["links"] += [{"from": corner[x, z, 1], "to": corner[x + 1, z, 0]}, {"from": corner[x, z, 2], "to": corner[x + 1, z, 3]}]
            if z + 1 < n - 1: walk["links"] += [{"from": corner[x, z, 3], "to": corner[x, z + 1, 0]}, {"from": corner[x, z, 2], "to": corner[x, z + 1, 1]}]
    o = [
        {"id": "camera", "position": [0, 16, 30], "rotation": [-25, 0, 0], "components": {"camera": {"fov": 60}, "camera_rig": {"follow": "centro", "offset": [0, 17, 26], "look_at": "centro", "smooth": 0.3}}},
        {"id": "sol", "rotation": [-50, 35, 0], "components": {"light": {"kind": "directional", "intensity": 9000}}},
        {"id": "chao", "position": [0, 0, 0], "components": {"mesh": {"shape": "plane", "size": [STEP * n + 40, 1, STEP * n + 40], "color": "#4a4e55"}, "collider": {}}},
        {"id": "ruas", "position": [-half, 0, -half], "components": {"path_graph": road}},
        {"id": "calcadas", "position": [-half, 0, -half], "components": {"path_graph": walk}},
        {"id": "centro", "position": [0, 0, 0], "components": {"script": {"path": "scripts/passeio.rhai"}}},
    ]
    colors = ["#c9b79c", "#9fb3c8", "#c8a09f", "#a9c3a5", "#b9b4cf"]
    for x in range(n - 1):
        for z in range(n - 1):
            a, b = x * STEP - half + STEP / 2, z * STEP - half + STEP / 2
            o.append(box(f"quadra_{x}_{z}", [a, 0.04, b], [STEP - 10, 0.08, STEP - 10], "#8d9299"))
            h = 6 + (x * 7 + z * 11) % 5 * 3
            o.append(box(f"predio_{x}_{z}", [a, h / 2, b], [STEP - 24, h, STEP - 24], colors[(x * 3 + z) % 5], collider={}, rigidbody={"kind": "static"}))
    if people + cars:
        for k, color in enumerate(["#d9534f", "#3f7fd0"]):
            v = f"veiculo_{k}"
            o.append({"id": v, "active": False, "tags": ["veiculo"], "components": {"mesh": {"shape": "box", "size": [1.8, 0.7, 4], "color": color}, "collider": {}, "rigidbody": {"kind": "dynamic", "mass": 1100},
                      "vehicle": {"wheels": [{"object": f"{v}_r{i}", "steer": i < 2, "drive": i > 1} for i in range(4)], "wheel_radius": 0.35}}})
            o.append({**box(f"{v}_teto", [0, 0.6, 0.2], [1.5, 0.55, 2], "#22262c"), "parent": v})
            for i, (a, b) in enumerate([(-0.85, -1.3), (0.85, -1.3), (-0.85, 1.3), (0.85, 1.3)]):
                o.append({"id": f"{v}_r{i}", "parent": v, "position": [a, -0.35, b], "rotation": [0, 0, 90], "components": {"mesh": {"shape": "cylinder", "size": [0.7, 0.25, 0.7], "color": "#15171a"}}})
        for k, color in enumerate(["#f0c060", "#60c0a0", "#e08060"]):
            o.append({"id": f"pessoa_{k}", "active": False, "tags": ["pessoa"], "components": {"mesh": {"shape": "capsule", "size": [0.5, 1.2, 0.5], "color": color}}})
            o.append({"id": f"pessoa_{k}_cabeca", "parent": f"pessoa_{k}", "position": [0, 0.8, 0], "components": {"mesh": {"shape": "sphere", "size": [0.4, 0.4, 0.4], "color": "#e8c39e"}}})
        o.append({"id": "transito", "components": {"crowd": {"graph": "ruas", "templates": ["veiculo_0", "veiculo_1"], "count": cars, "near": 40, "far": 110, "around": "centro", "speed": [8, 13]}}})
        o.append({"id": "gente", "components": {"crowd": {"graph": "calcadas", "templates": ["pessoa_0", "pessoa_1", "pessoa_2"], "count": people, "near": 25, "far": 75, "around": "centro", "speed": [1.1, 1.9]}}})
    return {"settings": {"sky_color": "#a9c8e8", "ambient_brightness": 400}, "objects": o}


if __name__ == "__main__":
    os.makedirs(f"{HERE}/scenes", exist_ok=True)
    for name, scene in {"main": city(12), "vazia": city(12, 0, 0), **({"grande": city(40)} if "grande" in sys.argv else {})}.items():
        json.dump(scene, open(f"{HERE}/scenes/{name}.scene.json", "w"), separators=(",", ":"))
    json.dump({"name": "Rede de caminhos", "bundle_id": "com.forja.testes.caminhos", "version": "0.1.0", "start_scene": "main", "orientation": "landscape"}, open(f"{HERE}/forja.json", "w"), indent=2)
