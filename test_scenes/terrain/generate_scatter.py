"""Neutral test scene of the copies spread over an area (component `scatter`): grass that sways, stones that lean with the
ground and trees, on the terrain of this project.
Makes, from simple shapes and with the same bytes every time:
- models/tuft.glb: 10 blades of grass, 50 points;
- models/boulder.glb: a rough ball with flat faces, 240 points;
- models/tree.glb: a trunk and 4 cones;
- scenes/scatter.scene.json and proof_scatter.json.
To run it: python3 test_scenes/terrain/generate_scatter.py"""
import json, math, os, random, struct

HERE = os.path.dirname(os.path.abspath(__file__))


class Glb:
    def __init__(s): s.meshes, s.buf, s.views, s.accs = [], bytearray(), [], []

    def acc(s, data, fmt, kind, comp, target, mm=None):
        while len(s.buf) % 4: s.buf.append(0)
        off = len(s.buf)
        for d in data: s.buf += struct.pack(fmt, *d) if isinstance(d, tuple) else struct.pack(fmt, d)
        s.views.append({"buffer": 0, "byteOffset": off, "byteLength": len(s.buf) - off, "target": target})
        a = {"bufferView": len(s.views) - 1, "componentType": comp, "count": len(data), "type": kind}
        if mm: a["min"], a["max"] = mm
        s.accs.append(a)
        return len(s.accs) - 1

    def part(s, name, pos, nor, uv, index):
        r = [tuple(struct.unpack("<f", struct.pack("<f", v))[0] for v in p) for p in pos]
        mm = ([min(p[i] for p in r) for i in range(3)], [max(p[i] for p in r) for i in range(3)])
        at = {"POSITION": s.acc(pos, "<3f", "VEC3", 5126, 34962, mm), "NORMAL": s.acc(nor, "<3f", "VEC3", 5126, 34962)}
        if uv: at["TEXCOORD_0"] = s.acc(uv, "<2f", "VEC2", 5126, 34962)
        s.meshes.append({"name": name, "primitives": [{"attributes": at, "indices": s.acc(index, "<H", "SCALAR", 5123, 34963)}]})

    def flat(s, name, triangles):
        """Triangles with a face each: the edges show."""
        pos, nor = [], []
        for t in triangles: pos += t; nor += [normal(*t)] * 3
        s.part(name, pos, nor, None, list(range(len(pos))))

    def save(s, path, mats):
        """One node and one material for each part, in the same order."""
        for i, m in enumerate(s.meshes): m["primitives"][0]["material"] = i
        n = len(s.meshes)
        j = {"asset": {"version": "2.0", "generator": "forja test_scenes/terrain/generate_scatter.py"}, "scene": 0, "scenes": [{"nodes": [n]}],
             "nodes": [{"name": m["name"], "mesh": i} for i, m in enumerate(s.meshes)] + [{"name": "root", "children": list(range(n))}],
             "meshes": s.meshes, "accessors": s.accs, "bufferViews": s.views, "buffers": [{"byteLength": len(s.buf)}],
             "materials": [{"name": m["name"], "pbrMetallicRoughness": {"baseColorFactor": [*map(lin, c), 1], "metallicFactor": 0, "roughnessFactor": .95}} for m, c in zip(s.meshes, mats)]}
        js = json.dumps(j, separators=(",", ":")).encode()
        js += b" " * (-len(js) % 4)
        while len(s.buf) % 4: s.buf.append(0)
        out = struct.pack("<III", 0x46546C67, 2, 12 + 8 + len(js) + 8 + len(s.buf))
        out += struct.pack("<II", len(js), 0x4E4F534A) + js + struct.pack("<II", len(s.buf), 0x004E4942) + bytes(s.buf)
        open(os.path.join(HERE, path), "wb").write(out)


def lin(c): c /= 255; return round(c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4, 5)
def unit(v): l = math.sqrt(sum(x * x for x in v)) or 1; return tuple(x / l for x in v)
def normal(a, b, c):
    u, v = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
    return unit((u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]))


def tuft():
    """Blades that open outwards. The light sees them almost like the ground, so the grass does not flicker from side to side.
    The image goes from the tip (0) to the base (1)."""
    r, pos, nor, uv, index, n = random.Random(7), [], [], [], [], 10
    for k in range(n):
        a = math.tau * (k + r.uniform(-.3, .3)) / n
        out, side = (math.cos(a), math.sin(a)), (-math.sin(a + r.uniform(-.7, .7)), math.cos(a + r.uniform(-.7, .7)))
        root, tall, lean, half = r.uniform(.02, .2), r.uniform(.3, .55), r.uniform(.08, .24), r.uniform(.013, .02)
        first = len(pos)
        for up, wide, far in ((0, 1, 0), (.55, .8, .32), (1, 0, 1)):
            c = [out[i] * (root + lean * far) for i in (0, 1)]
            for s in ((-1, 1) if wide else (0,)):
                pos.append((c[0] + side[0] * half * wide * s, tall * up, c[1] + side[1] * half * wide * s))
                nor.append(unit((out[0] * .4, 1, out[1] * .4)))
                uv.append((.5 + .5 * s, 1 - tall * up / .55))
        index += [first + i for i in (0, 1, 2, 1, 3, 2, 2, 3, 4)]
    g = Glb(); g.part("blades", pos, nor, uv, index); g.save("models/tuft.glb", [(122, 160, 84)])


def boulder():
    t = (1 + math.sqrt(5)) / 2
    v = [unit(p) for p in ((-1, t, 0), (1, t, 0), (-1, -t, 0), (1, -t, 0), (0, -1, t), (0, 1, t), (0, -1, -t), (0, 1, -t), (t, 0, -1), (t, 0, 1), (-t, 0, -1), (-t, 0, 1))]
    f = ((0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11), (1, 5, 9), (5, 11, 4), (11, 10, 2), (10, 7, 6), (7, 1, 8), (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8), (3, 8, 9),
         (4, 9, 5), (2, 4, 11), (6, 2, 10), (8, 6, 7), (9, 8, 1))
    far = {}
    def rough(p):
        k = tuple(round(x, 4) for x in p)
        if k not in far: far[k] = random.Random(repr(k)).uniform(.78, 1.12)
        return (p[0] * far[k] * .5, p[1] * far[k] * .36 + .2, p[2] * far[k] * .42)
    out = []
    for a, b, c in f:
        a, b, c = v[a], v[b], v[c]
        ab, bc, ca = (unit(tuple(x + y for x, y in zip(p, q))) for p, q in ((a, b), (b, c), (c, a)))
        out += [tuple(map(rough, s)) for s in ((a, ab, ca), (ab, b, bc), (ca, bc, c), (ab, bc, ca))]
    g = Glb(); g.flat("stone", out); g.save("models/boulder.glb", [(142, 138, 130)])


def tree():
    def ring(y, r, n, wild=0):
        q = random.Random(f"{y} {r}")
        return [((r + q.uniform(-wild, wild)) * math.cos(math.tau * i / n), y + q.uniform(-wild, wild) * .5, (r + q.uniform(-wild, wild)) * math.sin(math.tau * i / n)) for i in range(n)]
    low, high, trunk = ring(-.3, .2, 7), ring(2, .13, 7), []
    for i in range(7):
        j = (i + 1) % 7
        trunk += [(low[i], high[i], high[j]), (low[i], high[j], low[j])]
    crown = []
    for y, r, up in ((1.3, 1.7, 2.2), (2.5, 1.4, 2), (3.6, 1.05, 1.8), (4.6, .7, 1.7)):
        edge = ring(y, r, 14, .12)
        for i in range(14):
            j = (i + 1) % 14
            crown += [(edge[i], (0, y + up, 0), edge[j]), (edge[i], edge[j], (0, y + .35, 0))]
    g = Glb(); g.flat("trunk", trunk); g.flat("crown", crown); g.save("models/tree.glb", [(96, 72, 52), (70, 104, 62)])


def scene():
    grass = {"path": "shaders/wind.wgsl", "params": {"color": "#a4d65a", "sway": .35, "size": .55, "flutter": .006, "breeze": 4, "shine": .05, "through": .6, "dark_base": .6}}
    objects = [
        {"id": "camera", "position": [-40, 14.2, 75], "rotation": [-7, 35, 0], "components": {"camera": {"fov": 55}}},
        {"id": "sun", "rotation": [-38, 80, 0], "components": {"light": {"kind": "directional", "intensity": 9000, "shadows": True}}},
        {"id": "ground", "components": {"terrain": {"heightmap": "images/heightmap.png", "size": [400, 45, 400], "splatmap": "images/paint.png", "texture_scale": 4, "lod_distance": 60,
                                                    "layers": [{"texture": f"images/{n}.png"} for n in ("grass", "dirt", "stone", "sand")]}}},
        {"id": "grass", "cast_shadows": False, "position": [-54, 12, 54], "components": {"model": {"path": "models/tuft.glb"}, "shader": grass,
                                                                                         "scatter": {"count": 16000, "area": [64, 64], "size": [.7, 1.3], "vary_color": "#78a850", "distance": 45, "max_slope": 35}}},
        {"id": "stones", "position": [-60, 10, 45], "components": {"model": {"path": "models/boulder.glb"},
                                                                   "scatter": {"count": 260, "area": [110, 110], "size": [.3, 1.6], "tilt": 15, "vary_color": "#8f8578", "follow_slope": True, "sink": .08, "max_slope": 50, "distance": 120, "seed": 2}}},
        {"id": "trees", "position": [-95, 10, -20], "components": {"model": {"path": "models/tree.glb"},
                                                                   "scatter": {"count": 220, "area": [200, 170], "size": [.8, 1.7], "tilt": 3, "vary_color": "#a89a6a", "max_slope": 30, "distance": 0, "seed": 3}}},
    ]
    save("scenes/scatter.scene.json", {"settings": {"sky_color": "#9fc4e8", "ambient_brightness": 180.0, "horizon_color": "#d8e6f0", "fog_end": 900.0}, "objects": objects})
    save("proof_scatter.json", {"scene": "scatter", "frames": 90, "screenshots": [30, 90], "quality": "high", "screen": [1280, 720]})


def save(path, d): open(os.path.join(HERE, path), "w").write(json.dumps(d, indent=1) + "\n")


if __name__ == "__main__":
    tuft(); boulder(); tree(); scene()
