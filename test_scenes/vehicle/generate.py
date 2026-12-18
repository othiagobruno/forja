"""Cena de teste neutra do veiculo configuravel, das juntas e da parte do modelo que vira objeto.
- main: um veiculo de 4 rodas puxa um reboque, troca roda, cambagem e suspensao andando, leva uma forca pelo script e
  perde aderencia numa placa lisa (o script le o chao com wheel_info); um de 2 rodas parado e outro andando; um armario
  cuja porta (no do .glb) abre numa dobradica com motor e cuja tampa o script solta com split_part.
- muitos: 40 veiculos de 4 rodas andando em circulo, para medir o custo.
Rodar: python3 test_scenes/vehicle/generate.py"""
import json, math, os, struct

HERE = os.path.dirname(os.path.abspath(__file__))


def glb(path, parts):
    """parts: (nome, lugar do no, [(centro, tamanho)], material). Uma malha de caixas por no."""
    buf, views, accs, meshes, nodes = bytearray(), [], [], [], []

    def acc(fmt, data, kind, comp, target, mm=None):
        off = len(buf)
        for d in data: buf.extend(struct.pack(fmt, *d))
        views.append({"buffer": 0, "byteOffset": off, "byteLength": len(buf) - off, "target": target})
        a = {"bufferView": len(views) - 1, "componentType": comp, "count": len(data), "type": kind}
        if mm: a["min"], a["max"] = mm
        accs.append(a)
        return len(accs) - 1

    for name, at, boxes, mat in parts:
        pos, nor, idx = [], [], []
        for c, s in boxes:
            for axis in range(3):
                for sign in (-1, 1):
                    u, v = (axis + 1) % 3, (axis + 2) % 3
                    k = len(pos)
                    for du, dv in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                        p = [0, 0, 0]; p[axis], p[u], p[v] = sign, du, dv
                        pos.append(tuple(c[i] + p[i] * s[i] / 2 for i in range(3)))
                        nor.append(tuple(float(sign) if i == axis else 0.0 for i in range(3)))
                    idx += [(k + a,) for a in ((0, 1, 2, 0, 2, 3) if sign > 0 else (0, 2, 1, 0, 3, 2))]
        mm = ([min(p[i] for p in pos) for i in range(3)], [max(p[i] for p in pos) for i in range(3)])
        meshes.append({"name": name, "primitives": [{"attributes": {"POSITION": acc("<3f", pos, "VEC3", 5126, 34962, mm), "NORMAL": acc("<3f", nor, "VEC3", 5126, 34962)},
                                                     "indices": acc("<I", idx, "SCALAR", 5125, 34963), "material": mat}]})
        nodes.append({"name": name, "mesh": len(meshes) - 1, "translation": at})
    nodes.append({"name": "raiz", "children": list(range(len(parts)))})
    js = json.dumps({"asset": {"version": "2.0", "generator": "forja test_scenes/vehicle"}, "scene": 0, "scenes": [{"nodes": [len(nodes) - 1]}], "nodes": nodes, "meshes": meshes, "accessors": accs,
                     "bufferViews": views, "buffers": [{"byteLength": len(buf)}],
                     "materials": [{"name": n, "pbrMetallicRoughness": {"baseColorFactor": c, "metallicFactor": 0, "roughnessFactor": .6}} for n, c in (("corpo", [.2, .25, .32, 1]), ("porta", [.75, .4, .12, 1]))]}, separators=(",", ":")).encode()
    js += b" " * (-len(js) % 4)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(struct.pack("<III", 0x46546C67, 2, 28 + len(js) + len(buf)) + struct.pack("<II", len(js), 0x4E4F534A) + js + struct.pack("<II", len(buf), 0x004E4942) + bytes(buf))


def box(i, at, size, color, **more):
    return {"id": i, "position": at, "components": {"mesh": {"shape": "box", "size": size, "color": color}, **more}}


def wheel(i, parent, at, r=.35, w=.25):
    return {"id": i, "parent": parent, "position": at, "rotation": [0, 0, 90], "components": {"mesh": {"shape": "cylinder", "size": [2 * r, w, 2 * r], "color": "#15171a"}}}


def car(i, at, color, script=None, rot=0):
    o = box(i, at, [1.8, .6, 4], color, collider={}, rigidbody={"kind": "dynamic", "mass": 1100},
            vehicle={"grip": 2.0, "wheels": [{"object": f"{i}_r{k}", **({"steer": True} if k < 2 else {"drive": True, "steer": True, "steer_angle": -5})} for k in range(4)]},
            **({"script": {"path": script}} if script else {}))
    if rot: o["rotation"] = [0, rot, 0]
    return [o, {**box(f"{i}_cabine", [0, .55, .2], [1.5, .5, 2], "#22262c"), "parent": i}, *[wheel(f"{i}_r{k}", i, [x, -.35, z]) for k, (x, z) in enumerate([(-.85, -1.3), (.85, -1.3), (-.85, 1.3), (.85, 1.3)])]]


def bike(i, at, color):
    return [box(i, at, [.35, .8, 1.8], color, collider={}, rigidbody={"kind": "dynamic", "mass": 220},
                vehicle={"engine_force": 2400, "brake_force": 3000, "max_steer": 30, "balance": 45, "wheels": [{"object": f"{i}_f", "steer": True}, {"object": f"{i}_t", "drive": True}]}),
            wheel(f"{i}_f", i, [0, -.35, -.75], w=.12), wheel(f"{i}_t", i, [0, -.35, .75], w=.12)]


def save(name, objs):
    os.makedirs(os.path.join(HERE, "scenes"), exist_ok=True)
    with open(os.path.join(HERE, "scenes", f"{name}.scene.json"), "w") as f:
        json.dump({"settings": {"sky_color": "#9cc4e8", "ambient_brightness": 500}, "objects": objs}, f, indent=1, ensure_ascii=False)


sol = {"id": "sol", "rotation": [-50, 35, 0], "components": {"light": {"kind": "directional", "intensity": 9000, "shadows": True}}}
chao = {"id": "chao", "components": {"mesh": {"shape": "plane", "size": [600, 1, 600], "color": "#5a5f67"}, "collider": {}}}
# Armario: a origem da porta fica na borda da dobradica.
glb(os.path.join(HERE, "models", "cabinet.glb"), [
    ("corpo", [0, 0, 0], [([0, .05, 0], [1.2, .1, .8]), ([0, 1, -.36], [1.2, 2, .08]), ([-.56, 1, 0], [.08, 2, .8]), ([.56, 1, 0], [.08, 2, .8])], 0),
    ("porta", [-.6, 1, .42], [([.6, 0, 0], [1.18, 1.9, .05]), ([1.05, 0, .05], [.05, .3, .05])], 1),
    ("tampa", [0, 2.05, 0], [([0, 0, 0], [1.3, .08, .9])], 1),
])
save("main", [
    chao, sol,
    {"id": "camera", "position": [9, 7, 14], "components": {"camera": {"fov": 60}, "camera_rig": {"follow": "carro", "offset": [7, 6, 11], "look_at": "carro"}}},
    *car("carro", [0, .75, 0], "#d9534f", "scripts/car.rhai"),
    box("reboque", [0, 1.0, 4.6], [1.6, .5, 2.4], "#3f7fd0", collider={}, rigidbody={"kind": "dynamic", "mass": 350}, joint={"kind": "ball", "to": "carro", "anchor": [0, -.2, -2.2]},
        vehicle={"wheels": [{"object": "reboque_e"}, {"object": "reboque_d"}]}),
    wheel("reboque_e", "reboque", [-.9, -.3, .2]), wheel("reboque_d", "reboque", [.9, -.3, .2]),
    {"id": "liso", "position": [0, .02, -95], "components": {"mesh": {"shape": "box", "size": [40, .04, 40], "color": "#cfe8f5"}, "collider": {}}},
    *bike("duas_parada", [-6, .8, 2], "#4caf7a"), *bike("duas_andando", [-12, .8, 2], "#e0a030"),
    {"id": "armario", "position": [6, 0, -4], "components": {"model": {"path": "models/cabinet.glb"}, "collider": {"fit": "exact"}, "rigidbody": {"kind": "static"}, "script": {"path": "scripts/cabinet.rhai"}}},
    {"id": "porta", "components": {"model_part": {"of": "armario", "part": "porta"}, "collider": {}, "rigidbody": {"kind": "dynamic", "mass": 8},
                                   "joint": {"kind": "hinge", "to": "armario", "axis": [0, 1, 0], "min": -100, "max": 0, "motor_speed": -60, "motor_force": 60}}},
])
many = [chao, sol, {"id": "camera", "position": [0, 45, 60], "rotation": [-38, 0, 0], "components": {"camera": {"fov": 60}}}]
for i in range(40): many += car(f"c{i}", [(i % 8 - 3.5) * 16, .75, (i // 8 - 2) * 16], ["#d9534f", "#3f7fd0", "#4caf7a", "#e0a030"][i % 4], "scripts/circle.rhai")
save("muitos", many)
