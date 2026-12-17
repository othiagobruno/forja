"""Cena de teste neutra do material por parte do modelo (componente `materials`, set_material).
Gera models/luminaria.glb (caixas e cilindros, um no por peca: base, haste, cupula, lampada, vidro) e as cenas:
- main: o script troca 6 aparencias em 4,5 s so com set_material/reset_material e uma luz normal;
- muitos / muitos_sem: 30 luminarias com e sem `materials`, para medir o custo.
Rodar: python3 testes/materiais/gerar.py"""
import json, math, os, struct

HERE = os.path.dirname(os.path.abspath(__file__))


class Glb:
    def __init__(s): s.nodes, s.meshes, s.buf, s.views, s.accs = [], [], bytearray(), [], []

    def acc(s, data, fmt, kind, comp, target, mm=None):
        while len(s.buf) % 4: s.buf.append(0)
        off = len(s.buf)
        for d in data: s.buf += struct.pack(fmt, *d) if isinstance(d, tuple) else struct.pack(fmt, d)
        s.views.append({"buffer": 0, "byteOffset": off, "byteLength": len(s.buf) - off, "target": target})
        a = {"bufferView": len(s.views) - 1, "componentType": comp, "count": len(data), "type": kind}
        if mm: a["min"], a["max"] = mm
        s.accs.append(a)
        return len(s.accs) - 1

    def part(s, name, mat, tris):
        pos, nor = [], []
        for a, b, c in tris:
            u, v = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
            n = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
            l = math.sqrt(sum(x * x for x in n)) or 1
            n = tuple(x / l for x in n)
            pos += [a, b, c]; nor += [n, n, n]
        mm = ([min(p[i] for p in pos) for i in range(3)], [max(p[i] for p in pos) for i in range(3)])
        p = s.acc(pos, "<3f", "VEC3", 5126, 34962, mm)
        n = s.acc(nor, "<3f", "VEC3", 5126, 34962)
        i = s.acc(list(range(len(pos))), "<I", "SCALAR", 5125, 34963)
        s.meshes.append({"name": name, "primitives": [{"attributes": {"POSITION": p, "NORMAL": n}, "indices": i, "material": mat}]})
        s.nodes.append({"name": name, "mesh": len(s.meshes) - 1})

    def save(s, path, mats):
        names = list(mats)
        for m in s.meshes:
            for pr in m["primitives"]: pr["material"] = names.index(pr["material"])
        s.nodes.append({"name": "luminaria", "children": list(range(len(s.nodes)))})
        j = {"asset": {"version": "2.0", "generator": "forja testes/materiais"}, "scene": 0, "scenes": [{"nodes": [len(s.nodes) - 1]}],
             "nodes": s.nodes, "meshes": s.meshes, "accessors": s.accs, "bufferViews": s.views, "buffers": [{"byteLength": len(s.buf)}],
             "materials": [{"name": k, "pbrMetallicRoughness": {"baseColorFactor": [*(lin(c) for c in v[0]), 1], "metallicFactor": v[1], "roughnessFactor": v[2]}} for k, v in mats.items()]}
        js = json.dumps(j, separators=(",", ":")).encode()
        js += b" " * (-len(js) % 4)
        while len(s.buf) % 4: s.buf.append(0)
        out = struct.pack("<III", 0x46546C67, 2, 12 + 8 + len(js) + 8 + len(s.buf))
        out += struct.pack("<II", len(js), 0x4E4F534A) + js + struct.pack("<II", len(s.buf), 0x004E4942) + bytes(s.buf)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        open(path, "wb").write(out)


def lin(c): c /= 255; return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def cyl(cy, h, r0, r1=None, n=24, caps=True):
    """Cilindro (ou cone cortado) em pe, de cy a cy + h, raio r0 embaixo e r1 em cima."""
    r1 = r0 if r1 is None else r1
    p = lambda a, r, y: (r * math.cos(a), y, r * math.sin(a))
    t = []
    for i in range(n):
        a0, a1 = math.tau * i / n, math.tau * (i + 1) / n
        t += [(p(a0, r0, cy), p(a0, r1, cy + h), p(a1, r1, cy + h)), (p(a0, r0, cy), p(a1, r1, cy + h), p(a1, r0, cy))]
        if caps:
            t += [((0, cy + h, 0), p(a1, r1, cy + h), p(a0, r1, cy + h)), ((0, cy, 0), p(a0, r0, cy), p(a1, r0, cy))]
    return t


def model(path):
    g = Glb()
    g.part("base", "metal", cyl(0, .06, .32))
    g.part("haste", "metal", cyl(.06, .9, .03))
    g.part("cupula", "pintura", cyl(.82, .26, .34, .14, caps=False) + [(c, b, a) for a, b, c in cyl(.82, .26, .335, .135, caps=False)])
    g.part("vidro", "vidro", cyl(.84, .02, .33, caps=True))
    g.part("lampada", "lampada", cyl(.9, .12, .07, .05))
    g.save(path, {"metal": ((150, 152, 158), 1, .35), "pintura": ((40, 120, 90), 0, .5), "vidro": ((220, 230, 240), 0, .1), "lampada": ((255, 240, 210), 0, .4)})


def obj(id, pos=None, rot=None, parent=None, **comp):
    o = {"id": id, "components": comp}
    if parent: o["parent"] = parent
    if pos: o["position"] = pos
    if rot: o["rotation"] = rot
    return o


def scene(name, objs, settings):
    os.makedirs(os.path.join(HERE, "scenes"), exist_ok=True)
    json.dump({"settings": settings, "objects": objs}, open(os.path.join(HERE, "scenes", f"{name}.scene.json"), "w"), indent=1, ensure_ascii=False)


def main():
    model(os.path.join(HERE, "models", "luminaria.glb"))
    piso = obj("piso", mesh={"shape": "plane", "size": [30, 1, 30], "color": "#3a3c40", "roughness": .4})
    luz = lambda id, parent, on: obj(id, [0, .85, 0], None, parent, light={"kind": "point", "intensity": 40000 if on else 0, "range": 4, "color": "#ffe2b8", "shadows": False})
    escuro = {"sky_color": "#101318", "ambient_color": "#8090b0", "ambient_brightness": 150}
    dia = {"sky_color": "#9cc4e8", "ambient_color": "#ffffff", "ambient_brightness": 500}
    scene("main", [
        piso,
        obj("parede", [0, 2, 3], mesh={"shape": "box", "size": [12, 4, .2], "color": "#2a2d33"}),
        obj("luminaria", [0, 0, 0], model={"path": "models/luminaria.glb"}, materials={"pintura": {"clearcoat": 1.0, "clearcoat_roughness": .06}},
            script={"path": "scripts/aparencias.rhai"}),
        luz("luminaria_luz", "luminaria", False),
        obj("sol", None, [-40, 150, 0], light={"kind": "directional", "intensity": 3000, "shadows": True}),
        obj("lampada_sala", [-2, 3, -2], light={"kind": "point", "intensity": 200000, "range": 10, "color": "#e8eeff"}),
        obj("camera", [1.05, 1.15, -1.45], [-12, 144, 0], camera={"fov": 45}, visual={}),
    ], escuro)
    looks = [{"pintura": {"color": "#c0302a", "clearcoat": 1.0}}, {"pintura": {"color": "#2050d0", "metallic": .9, "roughness": .3}},
             {"*": {"roughness": .8}, "cupula": {"color": "#f0f0ea"}}, {"vidro": {"color": "#0a0c10", "opacity": .9}},
             {"lampada": {"emissive": 8}}, {"metal": {"color": "#d8b060", "metallic": 1, "roughness": .25}, "lampada": {"emissive": 8}}]
    lamps, extra = [], []
    for i in range(30):
        id = f"l{i}"
        lamps.append(obj(id, [(i % 6) * 1.4 - 3.5, 0, (i // 6) * 1.6 - 3.2], model={"path": "models/luminaria.glb"}, materials=looks[i % 6]))
        if i % 6 >= 4: extra.append(luz(f"{id}_luz", id, True))
    sol = obj("sol", None, [-40, 135, 0], light={"kind": "directional", "intensity": 9000, "shadows": True})
    cam = obj("camera", [0, 6, 8], [-38, 0, 0], camera={"fov": 55}, visual={"preset": "dia"})
    scene("muitos", [piso, *lamps, *extra, sol, cam], dia)
    scene("muitos_sem", [piso, *[{**o, "components": {"model": o["components"]["model"]}} for o in lamps], sol, cam], dia)


main()
