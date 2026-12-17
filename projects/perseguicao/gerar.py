"""Cria o projeto inteiro (cena, carros, predios, texturas e sons) so com a biblioteca padrao do Python.
Rode daqui: python3 gerar.py. Tudo e feito por conta, sem arquivo de terceiros."""
import json, math, os, random, struct, wave, zlib
random.seed(7)
for d in ("scenes", "scripts", "models", "images", "sounds"): os.makedirs(d, exist_ok=True)

# ---------- texturas ----------
def png(path, w, h, px):
    if os.path.exists(path): return  # texturas reais (Codex) ja estao no projeto; apague o arquivo para voltar a procedural
    raw = b"".join(b"\0" + bytes(v for x in range(w) for v in px(x, y)) for y in range(h))
    c = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    open(path, "wb").write(b"\x89PNG\r\n\x1a\n" + c(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + c(b"IDAT", zlib.compress(raw, 9)) + c(b"IEND", b""))
def grain(c, n): k = random.randint(-n, n); return tuple(max(0, min(255, v + k)) for v in c)
ASPHALT = (86, 89, 96)
def street(x, y):  # 14 m x 40 m: 112 x 320
    m = x / 8
    if abs(m - 7) < 0.1 and (y / 8) % 6 < 3.2: return grain((215, 205, 170), 8)
    if abs(m - 0.5) < 0.07 or abs(m - 13.5) < 0.07: return grain((190, 190, 185), 8)
    return grain(ASPHALT, 6)
png("images/rua.png", 112, 320, street)
def cross(x, y):  # 14 x 14 m, faixa de pedestre nas quatro bordas
    a, b = x / 16, y / 16
    for p, q in ((a, b), (b, a)):
        if (0.5 < q < 2.6 or 11.4 < q < 13.5) and 2.8 < p < 11.2 and (p - 2.8) % 1.2 < 0.65: return grain((200, 200, 195), 8)
    return grain(ASPHALT, 6)
png("images/cruzamento.png", 224, 224, cross)
def pave(x, y): return grain((128, 124, 118) if x % 32 and y % 32 else (98, 95, 92), 5)
png("images/calcada.png", 256, 256, pave)
WALLS = [(176, 120, 92), (196, 182, 160), (120, 128, 140), (150, 98, 84), (206, 196, 180)]
def facade(i, floors, cols):
    W, H = 256, 512
    fw, fh = W / cols, H / floors
    lit = {(a, b): random.random() < 0.22 for a in range(cols) for b in range(floors)}
    wall = WALLS[i]
    def px(x, y):
        a, b = int(x / fw), int(y / fh)
        u, v = x / fw - a, y / fh - b
        if b == floors - 1:  # terreo: vitrines e portas
            return (255, 206, 130) if 0.12 < u < 0.88 and 0.25 < v < 0.9 and a % 3 else grain((52, 48, 50), 5)
        if v > 0.93: return tuple(int(c * 0.72) for c in wall)
        if 0.22 < u < 0.78 and 0.2 < v < 0.78:
            if abs(u - 0.5) < 0.02: return (46, 46, 52)
            return (255, 200, 120) if lit[a, b] else (52 + int(50 * (1 - v)), 66 + int(54 * (1 - v)), 88 + int(50 * (1 - v)))
        return grain(wall, 4)
    png(f"images/predio{i}.png", W, H, px)
for i, (f, c) in enumerate([(6, 5), (9, 6), (12, 7), (5, 4), (8, 6)]): facade(i, f, c)

# ---------- modelos ----------
class Glb:
    def __init__(s): s.parts = {}
    def tri(s, m, a, b, c):
        u, v = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
        n = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
        l = math.sqrt(sum(k * k for k in n))
        if l < 1e-9: return
        s.parts.setdefault(m, []).extend((p, tuple(k / l for k in n)) for p in (a, b, c))
    def quad(s, m, a, b, c, d): s.tri(m, a, b, c); s.tri(m, a, c, d)
    def box(s, m, c, z):
        x0, y0, z0 = (c[i] - z[i] / 2 for i in range(3)); x1, y1, z1 = (c[i] + z[i] / 2 for i in range(3))
        s.quad(m, (x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)); s.quad(m, (x1, y0, z0), (x0, y0, z0), (x0, y1, z0), (x1, y1, z0))
        s.quad(m, (x0, y0, z0), (x0, y0, z1), (x0, y1, z1), (x0, y1, z0)); s.quad(m, (x1, y0, z1), (x1, y0, z0), (x1, y1, z0), (x1, y1, z1))
        s.quad(m, (x0, y1, z1), (x1, y1, z1), (x1, y1, z0), (x0, y1, z0)); s.quad(m, (x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1))
    def disc(s, m, x, y, z, r, side, n=20):  # disco virado para +x ou -x
        for i in range(n):
            a, b = (math.tau * (i + k) / n for k in (0, 1))
            p, q = (x, y + r * math.sin(a), z + r * math.cos(a)), (x, y + r * math.sin(b), z + r * math.cos(b))
            s.tri(m, (x, y, z), q, p) if side > 0 else s.tri(m, (x, y, z), p, q)
    def save(s, path, mats):
        names, data, views, acc, prims = list(s.parts), b"", [], [], []
        for i, m in enumerate(names):
            v = s.parts[m]
            for k, kind in ((0, "POSITION"), (1, "NORMAL")):
                b = b"".join(struct.pack("<3f", *p[k]) for p in v)
                views.append({"buffer": 0, "byteOffset": len(data), "byteLength": len(b)}); data += b
                a = {"bufferView": len(views) - 1, "componentType": 5126, "count": len(v), "type": "VEC3"}
                if k == 0: a["min"], a["max"] = ([f(p[0][j] for p in v) for j in range(3)] for f in (min, max))
                acc.append(a)
            prims.append({"attributes": {"POSITION": i * 2, "NORMAL": i * 2 + 1}, "material": i})
        def mat(n):
            c, metal, rough, glow = mats[n]
            return {"name": n, "pbrMetallicRoughness": {"baseColorFactor": [*(((k / 255) ** 2.2) for k in c), 1], "metallicFactor": metal, "roughnessFactor": rough}, **({"emissiveFactor": [((k / 255) ** 2.2) * glow for k in c]} if glow else {})}
        j = {"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0}], "meshes": [{"primitives": prims}], "materials": [mat(n) for n in names], "accessors": acc, "bufferViews": views, "buffers": [{"byteLength": len(data)}]}
        t = json.dumps(j).encode(); t += b" " * (-len(t) % 4)
        open(path, "wb").write(struct.pack("<III", 0x46546C67, 2, 28 + len(t) + len(data)) + struct.pack("<II", len(t), 0x4E4F534A) + t + struct.pack("<II", len(data), 0x004E4942) + data)

def loft(g, stations, paint):
    """Corpo feito de fatias: z, meia largura, fundo, cintura, topo."""
    def ring(s):
        z, w, lo, belt, top = s
        half = [(w * 0.9, lo), (w, lo + 0.1), (w * 1.0, (lo + belt) / 2), (w * 0.97, belt), (w * 0.86, top), (0, top + 0.02)]
        return [(x, y, z) for x, y in half] + [(-x, y, z) for x, y in reversed(half[:-1])]
    rings = [ring(s) for s in stations]
    for i, (a, b) in enumerate(zip(rings, rings[1:])):
        for k in range(len(a) - 1): g.quad(paint(i, k), a[k], a[k + 1], b[k + 1], b[k])
        g.quad("preto", a[-1], a[0], b[0], b[-1])
    for r, flip in ((rings[0], True), (rings[-1], False)):
        for k in range(1, len(r) - 1): g.tri(paint(0, 3), r[0], *((r[k + 1], r[k]) if flip else (r[k], r[k + 1])))

def car(path, body, police):
    g = Glb()
    st = [(-2.12, .70, -.34, -.12, .00), (-1.95, .86, -.42, -.02, .08), (-1.3, .90, -.42, .06, .16), (-.75, .90, -.42, .10, .22), (.0, .90, -.42, .12, .24),
          (.9, .90, -.42, .13, .25), (1.45, .90, -.42, .13, .25), (1.95, .86, -.40, .10, .24), (2.12, .76, -.32, .04, .18)]
    loft(g, st, lambda i, k: ("branco" if i in (3, 4) and k in (0, 1, 2, 3, 6, 7, 8, 9) else "tinta") if police else "tinta")
    # Cabine: vidro escuro inclinado, teto e colunas na cor do carro.
    base, roof = [(-.80, .76), (1.50, .74)], [(-.12, .58), (.95, .57)]
    (z0, w0), (z1, w1) = base; (r0, v0), (r1, v1) = roof; b, t = .23, .66
    A, B, C, D = (-w0, b, z0), (w0, b, z0), (w1, b, z1), (-w1, b, z1)
    E, F, G, H = (-v0, t, r0), (v0, t, r0), (v1, t, r1), (-v1, t, r1)
    g.quad("vidro", B, A, E, F); g.quad("vidro", C, B, F, G); g.quad("vidro", D, C, G, H); g.quad("vidro", A, D, H, E)
    top = "branco" if police else "tinta"
    g.box(top, (0, t + .015, (r0 + r1) / 2), (v0 * 2 + .04, .05, r1 - r0 + .10))
    def bar(p, q, r):  # coluna: caixa fina entre dois pontos
        s = r / 2; off = [(-s, 0, -s), (s, 0, -s), (s, 0, s), (-s, 0, s)]
        P, Q = [tuple(p[i] + o[i] for i in range(3)) for o in off], [tuple(q[i] + o[i] for i in range(3)) for o in off]
        for k in range(4): g.quad(top, P[k], Q[k], Q[(k + 1) % 4], P[(k + 1) % 4])
    for p, q in ((A, E), (B, F), (C, G), (D, H)): bar(p, q, .07)
    for s in (-1, 1): bar((s * .765, b, .42), (s * .585, t, .42), .07)
    for s in (-1, 1):
        for z in (-1.3, 1.3):
            g.disc("preto", s * .907, -.32, z, .42, s)
        g.box("farol", (s * .60, -.06, -2.06), (.36, .12, .12)); g.box("lanterna", (s * .60, .06, 2.09), (.38, .11, .10))
        g.box("tinta", (s * .93, .28, -.55), (.16, .11, .14))  # retrovisor
    g.box("preto", (0, -.20, -2.10), (.80, .16, .10)); g.box("preto", (0, -.30, 2.06), (1.4, .16, .14)); g.box("placa", (0, -.10, 2.125), (.42, .13, .03))
    if police: g.box("preto", (0, t + .07, .35), (1.10, .07, .30))
    else: g.box("preto", (0, .46, 1.92), (1.5, .04, .30)); [g.box("preto", (s * .6, .36, 1.92), (.05, .22, .12)) for s in (-1, 1)]
    g.save(path, {"tinta": (body, .35, .28, 0), "branco": ((235, 236, 240), .1, .35, 0), "vidro": ((14, 18, 26), .6, .08, 0), "preto": ((18, 18, 20), 0, .7, 0),
                  "farol": ((255, 244, 214), 0, .3, 1), "lanterna": ((255, 22, 16), 0, .3, 1), "placa": ((220, 220, 215), 0, .6, 0)})
car("models/heroi.glb", (214, 40, 24), False)
car("models/policia.glb", (20, 24, 34), True)
PARKED = [(52, 86, 130), (196, 198, 200), (72, 78, 74), (206, 150, 46)]
for i, c in enumerate(PARKED): car(f"models/parado{i}.glb", c, False)

g = Glb(); n = 22; r, w = .35, .13  # roda: eixo em x
for i in range(n):
    a, b = (math.tau * (i + k) / n for k in (0, 1))
    p = lambda x, k, q=r: (x, q * math.sin(k), q * math.cos(k))
    g.quad("pneu", p(-w, a), p(w, a), p(w, b), p(-w, b))
for s in (-1, 1):
    g.disc("pneu", s * w, 0, 0, r, s, n); g.disc("aro", s * (w + .005), 0, 0, .235, s, n)
    for k in range(5):
        a = math.tau * k / 5; g.box("furo", (s * (w + .004), .14 * math.sin(a), .14 * math.cos(a)), (.012, .075, .075))
g.save("models/roda.glb", {"pneu": ((20, 20, 22), 0, .9, 0), "aro": ((190, 194, 200), .8, .3, 0), "furo": ((24, 24, 26), 0, .8, 0)})

def blob(g, m, c, r, seed):  # copa facetada
    R = random.Random(seed); la, lo = 5, 8
    pts = [[(c[0] + (q := r * R.uniform(.85, 1.1)) * math.sin(math.pi * i / la) * math.cos(math.tau * k / lo), c[1] + q * .85 * math.cos(math.pi * i / la), c[2] + q * math.sin(math.pi * i / la) * math.sin(math.tau * k / lo)) for k in range(lo)] for i in range(la + 1)]
    for i in range(la):
        for k in range(lo):
            a, b, d, e = pts[i][k], pts[i][(k + 1) % lo], pts[i + 1][(k + 1) % lo], pts[i + 1][k]
            if i == 0: a = b = (c[0], c[1] + r * .85, c[2])
            if i == la - 1: d = e = (c[0], c[1] - r * .85, c[2])
            g.tri(m, a, b, d); g.tri(m, a, d, e)
for i in range(2):
    g = Glb(); g.box("tronco", (0, 1.2, 0), (.26, 2.4, .26)); blob(g, "folha", (0, 3.4, 0), 1.5, i); blob(g, "folha", (.6, 2.7, .4), .95, i + 9)
    g.save(f"models/arvore{i}.glb", {"tronco": ((86, 62, 44), 0, .9, 0), "folha": (((74, 104, 52), (112, 112, 48))[i], 0, .9, 0)})
g = Glb(); g.box("metal", (0, 3, 0), (.14, 6, .14)); g.box("metal", (0, 5.95, -.8), (.1, .1, 1.7)); g.box("lampada", (0, 5.86, -1.5), (.26, .08, .5))
g.save("models/poste.glb", {"metal": ((70, 74, 80), .6, .5, 0), "lampada": ((255, 214, 150), 0, .4, 1)})

# ---------- sons ----------
SR = 22050
def wav(path, secs, f):
    if os.path.exists(path) or os.path.exists(path[:-4] + ".ogg"): return  # sons reais (ElevenLabs) ja estao no projeto; apague o arquivo para voltar ao sintetizado
    n = int(secs * SR); s = [f(i / SR) for i in range(n)]; m = max(map(abs, s)) or 1
    with wave.open(path, "wb") as w:
        w.setnchannels(1); w.setsampwidth(2); w.setframerate(SR); w.writeframes(b"".join(struct.pack("<h", int(v / m * 29000)) for v in s))
def saw(p): return 2 * (p % 1) - 1
def noise(seed, k):  # chiado filtrado, para ler por tempo
    R = random.Random(seed); y = 0; out = []
    for _ in range(SR * 2): y += k * (R.uniform(-1, 1) - y); out.append(y)
    return lambda t: out[int(t * SR) % len(out)]
rumble, hiss, air = noise(1, .12), noise(2, .8), noise(3, .35)
# 2 s exatos e frequencias inteiras: emenda sem estalo.
wav("sounds/motor.wav", 2, lambda t: (.6 * saw(t * 62) + .5 * saw(t * 124) + .3 * math.sin(math.tau * 31 * t)) * (.8 + .2 * math.sin(math.tau * 15.5 * 2 * t)) + 1.2 * rumble(t))
phase = [0.0]
def siren(t):  # sobe e desce em 1 s
    phase[0] += (760 + 420 * math.sin(math.tau * t)) / SR
    return math.sin(math.tau * phase[0]) + .35 * math.sin(math.tau * 2 * phase[0]) + .15 * math.sin(math.tau * 3 * phase[0])
wav("sounds/sirene.wav", 4, siren)
def skid(t): e = min(1, t * 12) * max(0, 1 - t / 1.3) ** .6; return e * (saw(t * (920 + 60 * math.sin(40 * t))) * .4 + math.sin(math.tau * 1340 * t) * .3 + 1.1 * air(t))
wav("sounds/derrapada.wav", 1.3, skid)
wav("sounds/batida.wav", .9, lambda t: math.exp(-7 * t) * (rumble(t) * 5 + hiss(t) * .6) + math.exp(-12 * t) * math.sin(math.tau * 70 * t) * 1.5)
BPM = 132; beat = 60 / BPM; NOTES = [55, 55, 65.41, 49]
def music(t):
    b = t / beat; bar = int(b / 4) % 4; k = b % 1; n8 = (b * 2) % 1
    kick = math.exp(-9 * k * beat) * math.sin(math.tau * (45 * k * beat + 9 * (1 - math.exp(-28 * k * beat)))) * 1.5
    snare = math.exp(-14 * k * beat) * hiss(t) * .9 if int(b) % 2 else 0
    hat = math.exp(-50 * n8 * beat / 2) * hiss(t + .3) * .28
    f = NOTES[bar] * (2 if int(b * 2) % 8 in (3, 6) else 1)
    bass = (saw(t * f) + saw(t * f * 1.006)) * .42 * math.exp(-3 * n8 * beat / 2)
    lead = sum(math.sin(math.tau * NOTES[bar] * m * t) for m in (4, 4.757, 5.993)) * .09 * (.6 + .4 * math.sin(math.tau * t / beat / 8))
    return kick + snare + hat + bass + lead
wav("sounds/musica.wav", beat * 16, music)

# ---------- cena ----------
P, W = 54, 14  # de rua a rua; largura da rua
IX, IZ = range(-3, 4), range(-5, 3)
objs = []
def add(id, pos, comp, rot=None, parent=None):
    o = {"id": id, "position": [round(v, 2) for v in pos]}
    if rot: o["rotation"] = rot
    if parent: o["parent"] = parent
    o["components"] = comp; objs.append(o); return o
box = lambda size, **k: {"shape": "box", "size": size, **k}
add("camera", [0, 4, 40], {"camera": {"fov": 60}, "camera_rig": {"follow": "heroi", "behind": True, "offset": [0, 2.4, 7], "turn_smooth": .4, "lean": 4, "look_height": .8},
    "visual": {"preset": "fim_de_tarde"}})
add("sol", [40, 60, 30], {"light": {"kind": "directional", "intensity": 9000, "shadows": True, "time_of_day": 16.9}}, [-24, 160, 0])
add("chao", [0, -.5, -54], {"mesh": box([900, 1, 900], color="#4d4f55", roughness=.95), "rigidbody": {"kind": "static"}, "collider": {"friction": .8}})
for i in IX:
    for j in IZ:
        x, z = i * P, j * P
        add(f"cruz_{i}_{j}", [x, .01, z], {"mesh": box([W, .02, W], texture="images/cruzamento.png", roughness=.9)})
        if j < IZ[-1]: add(f"rua_z{i}_{j}", [x, .01, z + P / 2], {"mesh": box([W, .02, P - W], texture="images/rua.png", roughness=.9)})
        if i < IX[-1]: add(f"rua_x{i}_{j}", [x + P / 2, .01, z], {"mesh": box([W, .02, P - W], texture="images/rua.png", roughness=.9)}, [0, 90, 0])
        if i == IX[-1] or j == IZ[-1]: continue
        cx, cz, q = x + P / 2, z + P / 2, f"{i}_{j}"
        add(f"quadra_{q}", [cx, .09, cz], {"mesh": box([P - W, .18, P - W], texture="images/calcada.png", roughness=.95)})
        for k, (sx, sz) in enumerate(((-1, -1), (1, -1), (-1, 1), (1, 1))):
            h, t = random.choice([10, 13, 16, 20, 26]), random.randrange(5)
            a, b = 15.5 - random.random() * 2, 15.5 - random.random() * 2
            p = [cx + sx * 8.3, h / 2, cz + sz * 8.3]
            add(f"predio_{q}_{k}", p, {"mesh": box([a, h, b], texture=f"images/predio{t}.png", roughness=.85), "rigidbody": {"kind": "static"}, "collider": {}})
            add(f"teto_{q}_{k}", [p[0], h + .15, p[2]], {"mesh": box([a + .5, .4, b + .5], color="#54504e", roughness=.9)})
        for k, (dx, dz) in enumerate(((-18.6, -7), (18.6, 8), (-8, 18.6), (7, -18.6))):
            add(f"arvore_{q}_{k}", [cx + dx, .15, cz + dz], {"model": {"path": f"models/arvore{(i + j + k) % 2}.glb"}}, [0, random.randrange(360), 0])
        for k, (dx, dz, r) in enumerate(((-19, 9, 90), (19, -9, -90))):
            add(f"poste_{q}_{k}", [cx + dx, .1, cz + dz], {"model": {"path": "models/poste.glb"}}, [0, r, 0])
        for k, (dx, dz, r) in enumerate(((-21.1, 4, 0), (21.1, -8, 180), (5, 21.1, 90), (-9, -21.1, 270))):
            if random.random() < .5: add(f"parado_{q}_{k}", [cx + dx, .72, cz + dz], {"model": {"path": f"models/parado{random.randrange(4)}.glb"}, "rigidbody": {"kind": "static"}, "collider": {"shape": "box", "size": [1.8, .9, 4.2]}}, [0, r, 0])
            if objs[-1]["id"] == f"parado_{q}_{k}":
                for m, (wx, wz) in enumerate(((-.8, -1.3), (.8, -1.3), (-.8, 1.3), (.8, 1.3))): add(f"pr_{q}_{k}_{m}", [wx, -.37, wz], {"model": {"path": "models/roda.glb"}}, parent=f"parado_{q}_{k}")

def vehicle(id, pos, model, script, **veh):
    w = lambda n: f"{id}_{n}"
    add(id, pos, {"model": {"path": model}, "rigidbody": {"kind": "dynamic", "mass": 1200}, "collider": {"shape": "box", "size": [1.8, .7, 4.2], "friction": .15},
        "vehicle": {"wheels": [{"object": w("fe"), "steer": True}, {"object": w("fd"), "steer": True}, {"object": w("te"), "drive": True}, {"object": w("td"), "drive": True}], "engine_force": 14000, "max_speed": 26, "max_steer": 34, "suspension_hz": 1.8, **veh},
        "particles": {"preset": "tire_smoke"}, **({"script": {"path": script}} if script else {})})
    for n, x, z in (("fe", -.8, -1.3), ("fd", .8, -1.3), ("te", -.8, 1.3), ("td", .8, 1.3)): add(w(n), [x, -.35, z], {"model": {"path": "models/roda.glb"}}, parent=id)
    for n, x in (("te", -.8), ("td", .8)): add(f"marca_{id}_{n}", [x, -.66, 1.3], {"trail": {"flat": True, "width": .24, "width_end": .24, "lifetime": 6, "color": "#10131a90"}}, parent=id)
vehicle("heroi", [0, .75, 30], "models/heroi.glb", "scripts/heroi.rhai", grip=1.35)
for k, p in ((1, [-2.2, .75, 46]), (2, [2.4, .75, 53])):
    vehicle(f"policia{k}", p, "models/policia.glb", "scripts/policia.rhai", grip=1.6)
    for n, x, c, o in (("v", -.36, "#ff1a1a", 0), ("a", .36, "#1a4dff", .5)):
        add(f"giro_{n}{k}", [x, .80, .35], {"mesh": box([.42, .13, .26], color=c, emissive=30), "light": {"kind": "point", "color": c, "intensity": 150000, "range": 14, "shadows": False, "flicker": "siren", "flicker_speed": 1.6, "flicker_amount": 1.0, "flicker_offset": o}}, parent=f"policia{k}")
# Caixas de papelao no caminho: o heroi atravessa em camera lenta.
for k in range(12):
    add(f"caixa{k}", [54 + (k % 4 - 1.5) * 1.0, .42 + (k // 4) * .82, -120], {"mesh": box([.8, .8, .8], color="#b98a56", roughness=.95), "rigidbody": {"kind": "dynamic", "mass": 6}, "collider": {}})
add("trilha", [0, 0, 0], {"audio": {"path": "sounds/musica.ogg", "volume": .5, "looped": True}})
o = add("sirene", [0, 0, 0], {"audio": {"path": "sounds/sirene.wav", "volume": .22, "looped": True}}); o["active"] = False  # molde: a policia liga com create()
add("motor", [0, 0, 0], {"audio": {"path": "sounds/motor.wav", "volume": .28, "looped": True}})
json.dump({"settings": {"ambient_brightness": 850, "sky": "gradient", "ambient_from_sky": True, "horizon_color": "#f3d2a6", "fog_start": 40, "fog_end": 240}, "objects": objs}, open("scenes/main.scene.json", "w"), indent=1)
json.dump({"name": "Perseguição", "bundle_id": "com.forja.perseguicao", "version": "0.1.0", "start_scene": "main", "orientation": "portrait"}, open("forja.json", "w"), indent=2, ensure_ascii=False)
print(len(objs), "objetos")
