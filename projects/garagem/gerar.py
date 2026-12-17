"""Gera o carro de teste da garagem (models/carro.glb) e as cenas. Carro proprio, feito so de caixas e cilindros,
com uma peca por no (lataria, capo, teto, vidros, farois, lanternas, rodas) e materiais com os nomes que o
componente paint reconhece (tinta, vidro, farol, lanterna). Rodar: python3 projects/garagem/gerar.py"""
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
        """tris: lista de (p0, p1, p2) com normal plana."""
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
        root = {"name": "carro", "children": list(range(len(s.nodes)))}
        s.nodes.append(root)
        j = {"asset": {"version": "2.0", "generator": "forja garagem"}, "scene": 0, "scenes": [{"nodes": [len(s.nodes) - 1]}],
             "nodes": s.nodes, "meshes": s.meshes, "accessors": s.accs, "bufferViews": s.views, "buffers": [{"byteLength": len(s.buf)}],
             "materials": [{"name": k, "pbrMetallicRoughness": {"baseColorFactor": [*(lin(c) for c in v[0]), 1], "metallicFactor": v[1], "roughnessFactor": v[2]},
                            **({"emissiveFactor": [lin(c) for c in v[0]]} if v[3] else {})} for k, v in mats.items()]}
        js = json.dumps(j, separators=(",", ":")).encode()
        js += b" " * (-len(js) % 4)
        while len(s.buf) % 4: s.buf.append(0)
        out = struct.pack("<III", 0x46546C67, 2, 12 + 8 + len(js) + 8 + len(s.buf))
        out += struct.pack("<II", len(js), 0x4E4F534A) + js + struct.pack("<II", len(s.buf), 0x004E4942) + bytes(s.buf)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        open(path, "wb").write(out)


def lin(c): c /= 255; return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def box(c, h, top=None):
    """Caixa com centro c e meia-medida h. top = (dz_frente, dz_tras): estreita o topo para dar caimento."""
    (x, y, z), (a, b, d) = c, h
    f, t = top or (0, 0)
    v = [(x - a, y - b, z - d), (x + a, y - b, z - d), (x + a, y - b, z + d), (x - a, y - b, z + d),
         (x - a, y + b, z - d + f), (x + a, y + b, z - d + f), (x + a, y + b, z + d - t), (x - a, y + b, z + d - t)]
    q = [(0, 1, 2, 3), (7, 6, 5, 4), (4, 5, 1, 0), (6, 7, 3, 2), (5, 6, 2, 1), (7, 4, 0, 3)]
    out = []
    for i, j, k, l in q: out += [(v[i], v[j], v[k]), (v[i], v[k], v[l])]
    return out


def wheel(cx, cy, cz, r, w, n=18):
    side, tris = (1 if cx > 0 else -1), []
    for i in range(n):
        a0, a1 = math.tau * i / n, math.tau * (i + 1) / n
        p = lambda a, x: (x, cy + r * math.cos(a), cz + r * math.sin(a))
        x0, x1 = cx - w / 2, cx + w / 2
        tris += [(p(a0, x0), p(a1, x0), p(a1, x1)), (p(a0, x0), p(a1, x1), p(a0, x1))]
        tris += [((x1, cy, cz), p(a0, x1), p(a1, x1)), ((x0, cy, cz), p(a1, x0), p(a0, x0))]
    tris = [t if side > 0 else t for t in tris]
    return tris


def car(path):
    g = Glb()
    g.part("lataria", "tinta", box((0, .56, 0), (.9, .26, 2.15)))
    g.part("capo", "tinta", box((0, .84, -1.42), (.86, .03, .7)))
    g.part("porta_malas", "tinta", box((0, .84, 1.72), (.86, .03, .4)))
    g.part("vidros", "vidro", box((0, 1.06, .2), (.8, .22, .95), top=(.45, .3)))
    g.part("teto", "tinta", box((0, 1.29, .28), (.78, .025, .5)))
    for s, n in ((-1, "e"), (1, "d")):
        g.part(f"farol_{n}", "farol", box((s * .6, .68, -2.16), (.2, .06, .03)))
        g.part(f"lanterna_{n}", "lanterna", box((s * .62, .7, 2.16), (.2, .05, .03)))
        g.part(f"retrovisor_{n}", "tinta", box((s * .95, .98, -.55), (.07, .05, .08)))
    g.part("para_choque_f", "preto", box((0, .36, -2.18), (.92, .08, .05)))
    g.part("para_choque_t", "preto", box((0, .36, 2.18), (.92, .08, .05)))
    g.part("placa", "placa", box((0, .5, 2.2), (.26, .07, .01)))
    for x in (-.86, .86):
        for z in (-1.38, 1.38):
            k = f"{'e' if x < 0 else 'd'}{'f' if z < 0 else 't'}"
            g.part(f"pneu_{k}", "pneu", wheel(x, .34, z, .34, .24))
            g.part(f"aro_{k}", "aro", wheel(x + (.125 if x > 0 else -.125), .34, z, .22, .01))
    g.save(path, {"tinta": ((176, 24, 24), .5, .4, 0), "vidro": ((14, 18, 26), .3, .1, 0), "farol": ((255, 244, 220), 0, .3, 0),
                  "lanterna": ((255, 20, 14), 0, .3, 0), "preto": ((20, 20, 22), 0, .7, 0), "placa": ((225, 225, 220), 0, .6, 0),
                  "pneu": ((14, 14, 15), 0, .9, 0), "aro": ((190, 192, 198), 1, .25, 0)})


def obj(id, pos=None, rot=None, parent=None, **comp):
    o = {"id": id, "components": comp}
    if parent: o["parent"] = parent
    if pos: o["position"] = pos
    if rot: o["rotation"] = rot
    return o


def scene(name, objs, settings):
    os.makedirs(os.path.join(HERE, "scenes"), exist_ok=True)
    json.dump({"settings": settings, "objects": objs}, open(os.path.join(HERE, "scenes", f"{name}.scene.json"), "w"), indent=1, ensure_ascii=False)


NIGHT = {"sky_color": "#0b0f1a", "ambient_color": "#8090b0", "ambient_brightness": 120}
DAY = {"sky_color": "#9cc4e8", "ambient_color": "#ffffff", "ambient_brightness": 500}


def paint(color, metallic=.5, roughness=.4, clearcoat=1.0):
    """Pintura de carro = material generico na parte "tinta" do modelo."""
    return {"color": color, "metallic": metallic, "roughness": roughness, "clearcoat": clearcoat, "clearcoat_roughness": .06}


def lights(car, on):
    """Farol: brilho nos materiais farol/lanterna e um spot normal preso ao carro (sem sombra)."""
    return [obj(f"{car}_farol", [0, .68, -2.3], [-7, 0, 0], car, light={"kind": "spot", "intensity": 400000 if on else 0, "range": 30, "angle": 60, "color": "#fff2dc", "shadows": False})]


def neon(car, color, on):
    """Neon: uma placa fina que brilha embaixo da lataria e uma luz normal no chao."""
    return [obj(f"{car}_neon", [0, .27, 0], None, car, mesh={"shape": "box", "size": [1.44, .025, 3.44], "color": color, "emissive": 6}),
            obj(f"{car}_neon_luz", [0, .2, 0], None, car, light={"kind": "point", "intensity": 80000 if on else 0, "range": 3.9, "color": color, "shadows": False})]


def main():
    car(os.path.join(HERE, "models", "carro.glb"))
    floor = obj("chao", [0, 0, 0], mesh={"shape": "plane", "size": [40, 1, 40], "color": "#3a3c40", "roughness": .35, "metallic": .1})
    # Garagem: o script do projeto (scripts/pinturas.rhai) troca 6 pinturas usando so pecas genericas.
    scene("main", [
        floor,
        obj("parede", [0, 3, 6], mesh={"shape": "box", "size": [20, 6, .2], "color": "#22252b"}),
        obj("carro", [0, 0, 0], [0, -25, 0], model={"path": "models/carro.glb"}, materials={"tinta": paint("#b01818")}, script={"path": "scripts/pinturas.rhai"}),
        *lights("carro", False), *neon("carro", "#00e0ff", False),
        obj("sol", None, [-35, 150, 0], light={"kind": "directional", "intensity": 5000, "color": "#fff4e8", "shadows": True}),
        obj("luz_e", [-2, 4, -3], light={"kind": "point", "intensity": 400000, "range": 14, "color": "#ffe8cc"}),
        obj("luz_d", [3.5, 3.5, 1], light={"kind": "point", "intensity": 250000, "range": 14, "color": "#cce0ff"}),
        obj("camera", [4.6, 2.1, -5.4], [-12, 140, 0], camera={"fov": 45}, visual={}),
    ], NIGHT)
    # Frota: 30 carros, 6 pinturas, para medir o custo (forja run com e sem materiais e luzes).
    looks = [{"tinta": paint("#b01818")}, {"tinta": paint("#1f4fd8", .9, .3)},
             {"tinta": paint("#f2f2ee", .2, .35), "capo": {"color": "#111111"}, "teto": {"color": "#111111"}},
             {"tinta": paint("#2a2a2c", 0, .85, 0), "vidro": {"color": "#050608", "opacity": .95}},
             {"tinta": paint("#f0c020", .3, .35), "farol": {"emissive": 14}, "lanterna": {"emissive": 5}},
             {"tinta": paint("#7a20c0"), "farol": {"emissive": 14}, "lanterna": {"emissive": 5}}]
    cars, extras = [], []
    for i in range(30):
        x, z, id = (i % 6) * 3.2 - 8, (i // 6) * 5.5 - 11, f"c{i}"
        cars.append(obj(id, [x, 0, z], [0, 20 * (i % 3), 0], model={"path": "models/carro.glb"}, materials=looks[i % 6]))
        if i % 6 >= 4: extras += lights(id, True)
        if i % 6 == 5: extras += neon(id, "#00e0ff", True)
    sun = obj("sol", None, [-40, 135, 0], light={"kind": "directional", "intensity": 9000, "shadows": True})
    cam = obj("camera", [0, 14, 16], [-38, 0, 0], camera={"fov": 55}, visual={"preset": "dia"})
    scene("frota", [floor, *cars, *extras, sun, cam], DAY)
    # A mesma frota sem materiais nem luzes: a base da medida.
    scene("frota_sem", [floor, *[{**c, "components": {"model": c["components"]["model"]}} for c in cars], sun, cam], DAY)


main()
