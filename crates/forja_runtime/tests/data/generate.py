#!/usr/bin/env python3
"""Makes the files that the tests use: robot.glb (still, walk, jump), character.png, tilemap.png (4 x 2 tiles), the images with 8 and
16 bits per color and plates.gltf."""
import base64, json, math, os, struct, zlib
here = os.path.dirname(os.path.abspath(__file__))

# Robo de caixas: corpo, cabeca, dois bracos e duas pernas que giram no quadril. A frente e -Z.
buf, views, accs = b"", [], []
def acc(data, fmt, typ, comp, lo=None, hi=None):
    global buf
    raw = b"".join(struct.pack("<" + fmt, *d) for d in data)
    views.append({"buffer": 0, "byteOffset": len(buf), "byteLength": len(raw)})
    a = {"bufferView": len(views) - 1, "componentType": comp, "count": len(data), "type": typ}
    if lo: a["min"], a["max"] = lo, hi
    accs.append(a); buf += raw + b"\0" * (-len(raw) % 4)
    return len(accs) - 1
pos, nor, idx = [], [], []
for ax in range(3):
    for s in (-1, 1):
        n = [0, 0, 0]; n[ax] = s; b = len(pos)
        for u, v in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
            p = [0, 0, 0]; p[ax] = s / 2; p[(ax + 1) % 3] = u / 2; p[(ax + 2) % 3] = v / 2
            pos.append(p); nor.append(n)
        idx += [b, b + 1, b + 2, b, b + 2, b + 3] if s > 0 else [b, b + 2, b + 1, b, b + 3, b + 2]
P, N = acc(pos, "3f", "VEC3", 5126, [-.5] * 3, [.5] * 3), acc(nor, "3f", "VEC3", 5126)
I = acc([(i,) for i in idx], "H", "SCALAR", 5123)
mats = [{"pbrMetallicRoughness": {"baseColorFactor": c, "metallicFactor": 0, "roughnessFactor": .6}} for c in ([.18, .43, .92, 1], [.95, .95, .97, 1], [.1, .12, .18, 1])]
meshes = [{"primitives": [{"attributes": {"POSITION": P, "NORMAL": N}, "indices": I, "material": m}]} for m in range(3)]
nodes = [{"name": "Robo", "children": [1]}, {"name": "Corpo", "translation": [0, 1.05, 0], "children": [2, 3, 5, 7, 9, 11]},
         {"name": "Tronco", "mesh": 0, "scale": [.6, .7, .35]}, {"name": "Pescoco", "translation": [0, .55, 0], "children": [4]}, {"name": "Cabeca", "mesh": 1, "scale": [.42, .36, .38]}]
def limb(name, at, size, mat):
    nodes.append({"name": name, "translation": at, "children": [len(nodes) + 1]})
    nodes.append({"name": name + "_malha", "mesh": mat, "translation": [0, -size[1] / 2, 0], "scale": size})
    return len(nodes) - 2
arms = [limb("BracoE", [-.4, .3, 0], [.16, .6, .18], 1), limb("BracoD", [.4, .3, 0], [.16, .6, .18], 1)]
legs = [limb("PernaE", [-.17, -.35, 0], [.2, .7, .22], 2), limb("PernaD", [.17, -.35, 0], [.2, .7, .22], 2)]
def rx(a): return [math.sin(a / 2), 0, 0, math.cos(a / 2)]
def clip(name, secs, n, tracks):
    t = [secs * i / n for i in range(n + 1)]
    T = acc([(x,) for x in t], "f", "SCALAR", 5126, [0], [secs])
    ch, sa = [], []
    for node, path, f in tracks:
        v = [f(i / n) for i in range(n + 1)]
        sa.append({"input": T, "output": acc(v, f"{len(v[0])}f", "VEC4" if len(v[0]) == 4 else "VEC3", 5126)})
        ch.append({"sampler": len(sa) - 1, "target": {"node": node, "path": path}})
    return {"name": name, "channels": ch, "samplers": sa}
w = lambda k: math.sin(k * math.tau)
anims = [
    clip("parado", 2, 16, [(1, "translation", lambda k: [0, 1.05 + .02 * w(k), 0])] + [(l, "rotation", lambda k: rx(0)) for l in legs] + [(a, "rotation", lambda k: rx(.08 * w(k))) for a in arms]),
    clip("andar", .8, 16, [(1, "translation", lambda k: [0, 1.05 + .04 * abs(w(k)), 0])] + [(l, "rotation", lambda k, s=s: rx(s * .7 * w(k))) for l, s in zip(legs, (1, -1))] + [(a, "rotation", lambda k, s=s: rx(s * .6 * w(k))) for a, s in zip(arms, (-1, 1))]),
    clip("pular", .6, 12, [(1, "translation", lambda k: [0, 1.05 + .9 * math.sin(k * math.pi), 0])] + [(l, "rotation", lambda k: rx(.9 * math.sin(k * math.pi))) for l in legs] + [(a, "rotation", lambda k: rx(2.6 * math.sin(k * math.pi))) for a in arms]),
]
doc = {"asset": {"version": "2.0", "generator": "forja tests"}, "scene": 0, "scenes": [{"nodes": [0]}], "nodes": nodes, "meshes": meshes, "materials": mats, "animations": anims, "accessors": accs, "bufferViews": views, "buffers": [{"byteLength": len(buf)}]}
js = json.dumps(doc, separators=(",", ":")).encode(); js += b" " * (-len(js) % 4)
with open(os.path.join(here, "robot.glb"), "wb") as f:
    f.write(b"glTF" + struct.pack("<II", 2, 28 + len(js) + len(buf)) + struct.pack("<I", len(js)) + b"JSON" + js + struct.pack("<I", len(buf)) + b"BIN\0" + buf)

# Boneco 16 x 16 por quadro: linha 0 anda (4 quadros), linha 1 pula (4 quadros). O braco aponta para a direita.
S, W, H = 16, 64, 32
px = [[(0, 0, 0, 0)] * W for _ in range(H)]
def box(fx, fy, x, y, w, h, c):
    for j in range(y, y + h):
        for i in range(x, x + w): px[fy * S + j][fx * S + i] = c + (255,)
for f in range(8):
    x, y = f % 4, f // 4
    up = [0, 0, 0, 0] if y == 0 else [0, 2, 3, 1]
    d = 4 - up[x]
    box(x, y, 6, d - 1, 5, 4, (250, 214, 170)); box(x, y, 10, d, 1, 1, (20, 20, 30))
    box(x, y, 6, d + 3, 5, 5, (47, 111, 235)); box(x, y, 11, d + 4, 3, 1, (250, 214, 170))
    a, b = [(0, 3), (1, 2), (3, 0), (2, 1)][x] if y == 0 else [(1, 2)] * 4 and (0, 3)
    box(x, y, 6 + a, d + 8, 2, 3, (40, 44, 60)); box(x, y, 6 + b, d + 8, 2, 3, (70, 76, 100))
raw = b"".join(b"\0" + b"".join(bytes(p) for p in row) for row in px)
chunk = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
with open(os.path.join(here, "character.png"), "wb") as f:
    f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", W, H, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))

# Blocos 16 x 16, 4 x 2: grama, terra, tijolo, caixa / nuvem, flor, espinho, moeda. Os tres primeiros da linha 1 tem fundo vazio.
W, H = 64, 32
px = [[(0, 0, 0, 0)] * W for _ in range(H)]
def fill(t, f):
    for j in range(16):
        for i in range(16):
            c = f(i, j)
            if c: px[t // 4 * 16 + j][t % 4 * 16 + i] = c + (255,)
soil = lambda i, j: (120, 82, 54) if (i * 7 + j * 5) % 11 else (98, 64, 42)
fill(0, lambda i, j: ((96, 190, 80) if j < 3 else (70, 158, 62)) if j < 4 + (i * 3 % 4 == 0) else soil(i, j))
fill(1, soil)
fill(2, lambda i, j: (150, 150, 160) if j % 8 == 7 or (i + (j // 8) * 8) % 16 == 15 else (196, 92, 70))
fill(3, lambda i, j: (112, 72, 36) if i in (0, 15) or j in (0, 15) or abs(i - j) < 2 else (190, 134, 72))
fill(4, lambda i, j: (235, 244, 255) if (i - 8) ** 2 / 60 + (j - 9) ** 2 / 20 < 1 else None)
fill(5, lambda i, j: (240, 90, 130) if (i - 8) ** 2 + (j - 7) ** 2 < 9 else (60, 150, 60) if i in (7, 8) and j > 8 else None)
fill(6, lambda i, j: (200, 205, 215) if abs(i % 8 - 4) * 4 < j else None)
fill(7, lambda i, j: (255, 206, 60) if (i - 8) ** 2 + (j - 8) ** 2 < 36 else None)
raw = b"".join(b"\0" + b"".join(bytes(p) for p in row) for row in px)
with open(os.path.join(here, "tilemap.png"), "wb") as f:
    f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", W, H, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))

# The same orange with 8 and with 16 bits per color, and a ramp that goes from 0.5 to 0.508 in 64 steps: 8 bits have 3 numbers for it.
def flat(name, w, h, bits, kind, row):
    data = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, bits, kind, 0, 0, 0)) + chunk(b"IDAT", zlib.compress((b"\0" + row) * h, 9)) + chunk(b"IEND", b"")
    if name:
        with open(os.path.join(here, name), "wb") as f: f.write(data)
    return data
eight = lambda c, name=None: flat(name, 8, 8, 8, 2, bytes(c) * 8)
sixteen = lambda c, name=None: flat(name, 8, 8, 16, 2, b"".join(struct.pack(">H", v * 257) for v in c) * 8)
orange, up = (191, 124, 71), (128, 128, 255)
flat("ramp_16_bits.png", 64, 4, 16, 0, b"".join(struct.pack(">H", 32768 + x * 8) for x in range(64)))

# Two plates with that orange and a flat normal map, all of it inside the model: the left one with 8 bits, the right one with 16.
uri = lambda kind, data: f"data:{kind};base64,{base64.b64encode(data).decode()}"
corner = [(-.45, -.45), (.45, -.45), (.45, .45), (-.45, .45)]
parts = [struct.pack("<12f", *(v for x, y in corner for v in (x, y, 0))), struct.pack("<12f", *(0, 0, 1) * 4), struct.pack("<8f", *(v for x, y in corner for v in (x + .5, .5 - y))), struct.pack("<6H", 0, 1, 2, 0, 2, 3)]
pictures = [eight(orange, "color_8_bits.png"), eight(up), sixteen(orange, "color_16_bits.png"), sixteen(up)]
plates = {"asset": {"version": "2.0", "generator": "forja tests"}, "scene": 0, "scenes": [{"nodes": [0, 1]}],
    "nodes": [{"name": n, "mesh": i, "translation": [i - .5, 0, 0]} for i, n in enumerate(("bits_8", "bits_16"))],
    "meshes": [{"primitives": [{"attributes": {"POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2}, "indices": 3, "material": i}]} for i in range(2)],
    "materials": [{"pbrMetallicRoughness": {"baseColorTexture": {"index": 2 * i}, "metallicFactor": 0, "roughnessFactor": 1}, "normalTexture": {"index": 2 * i + 1}} for i in range(2)],
    "textures": [{"source": i} for i in range(4)], "images": [{"uri": uri("image/png", p)} for p in pictures],
    "accessors": [{"bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-.45, -.45, 0], "max": [.45, .45, 0]}, {"bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3"},
        {"bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2"}, {"bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR"}],
    "bufferViews": [{"buffer": 0, "byteOffset": sum(map(len, parts[:i])), "byteLength": len(p)} for i, p in enumerate(parts)],
    "buffers": [{"byteLength": sum(map(len, parts)), "uri": uri("application/octet-stream", b"".join(parts))}]}
with open(os.path.join(here, "plates.gltf"), "w") as f: json.dump(plates, f, separators=(",", ":"))
