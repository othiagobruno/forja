"""Cria o parque inteiro (cena, gente, bichos, animacoes, texturas e sons) so com a biblioteca padrao do Python.
Rode daqui: python3 gerar.py. Tudo e feito por conta, sem arquivo de terceiros."""
import json, math, os, random, struct, wave, zlib
random.seed(11)
for d in ("scenes", "scripts", "models", "images", "sounds"): os.makedirs(d, exist_ok=True)
sin, cos, pi, tau = math.sin, math.cos, math.pi, math.tau

def png(path, w, h, px):
    if os.path.exists(path): return  # texturas reais (Codex) ja estao no projeto; apague o arquivo para voltar a procedural
    raw = b"".join(b"\0" + bytes(v for x in range(w) for v in px(x, y)) for y in range(h))
    c = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    open(path, "wb").write(b"\x89PNG\r\n\x1a\n" + c(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + c(b"IDAT", zlib.compress(raw, 9)) + c(b"IEND", b""))
N = 512; cells = [[random.random() for _ in range(33)] for _ in range(33)]
for k in range(33): cells[k][32] = cells[k][0]; cells[32][k] = cells[0][k]
def noise(x, y, s):
    a, b = x * s / N % 32, y * s / N % 32; i, j = int(a), int(b); u, v = a - i, b - j; u, v = u * u * (3 - 2 * u), v * v * (3 - 2 * v)
    return (cells[j][i] * (1 - u) + cells[j][i + 1] * u) * (1 - v) + (cells[j + 1][i] * (1 - u) + cells[j + 1][i + 1] * u) * v
def grass(x, y):
    k = noise(x, y, 8) * .5 + noise(x, y, 32) * .3 + random.random() * .2
    return (int(84 + 40 * k), int(128 + 44 * k), int(52 + 22 * k))
png("images/grama.png", N, N, grass)

# ---------- modelos com ossos simples: cada parte e um no que gira ----------
def qaxis(ax, deg): a = math.radians(deg) / 2; s = sin(a); return tuple(s if k == ax else 0 for k in range(3)) + (cos(a),)
def qmul(a, b):
    ax, ay, az, aw = a; bx, by, bz, bw = b
    return (aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz)
def euler(x=0, y=0, z=0): return qmul(qmul(qaxis(1, y), qaxis(0, x)), qaxis(2, z))
class Model:
    def __init__(s): s.nodes, s.clips, s.mats = [], {}, {}
    def node(s, name, at=(0, 0, 0), parent=None, rot=None): s.nodes.append({"name": name, "at": at, "parent": parent, "rot": rot, "tris": {}}); return s
    def mat(s, n, c, rough=.85, metal=0, glow=0): s.mats[n] = (c, rough, metal, glow)
    def tri(s, m, a, b, c):
        u, v = [b[i] - a[i] for i in range(3)], [c[i] - a[i] for i in range(3)]
        n = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]); l = math.sqrt(sum(k * k for k in n))
        if l > 1e-10: s.nodes[-1]["tris"].setdefault(m, []).extend((p, tuple(k / l for k in n)) for p in (a, b, c))
    def ball(s, m, c, r, la=6, lo=10):
        """Elipsoide facetado: raio [x, y, z]."""
        P = [[(c[0] + r[0] * sin(pi * i / la) * cos(tau * k / lo), c[1] + r[1] * cos(pi * i / la), c[2] + r[2] * sin(pi * i / la) * sin(tau * k / lo)) for k in range(lo)] for i in range(la + 1)]
        for i in range(la):
            for k in range(lo): a, b, d, e = P[i][k], P[i][(k + 1) % lo], P[i + 1][(k + 1) % lo], P[i + 1][k]; s.tri(m, a, b, d); s.tri(m, a, d, e)
    def tube(s, m, a, b, ra, rb, lo=8):
        """Membro entre dois pontos, com pontas arredondadas."""
        d = [b[i] - a[i] for i in range(3)]; l = math.sqrt(sum(k * k for k in d)); d = [k / l for k in d]
        u = (1, 0, 0) if abs(d[0]) < .8 else (0, 0, 1); x = (u[1] * d[2] - u[2] * d[1], u[2] * d[0] - u[0] * d[2], u[0] * d[1] - u[1] * d[0]); n = math.sqrt(sum(k * k for k in x)); x = [k / n for k in x]
        y = (d[1] * x[2] - d[2] * x[1], d[2] * x[0] - d[0] * x[2], d[0] * x[1] - d[1] * x[0])
        R = [(a, 0, -ra), (a, ra * .75, -ra * .6), (a, ra, 0), (b, rb, 0), (b, rb * .75, rb * .6), (b, 0, rb)]
        P = [[tuple(c[i] + d[i] * h + (x[i] * cos(tau * k / lo) + y[i] * sin(tau * k / lo)) * r for i in range(3)) for k in range(lo)] for c, r, h in R]
        for i in range(5):
            for k in range(lo): p, q, v, w = P[i][k], P[i][(k + 1) % lo], P[i + 1][(k + 1) % lo], P[i + 1][k]; s.tri(m, p, q, v); s.tri(m, p, v, w)
    def flat(s, m, *pts):
        """Placa fina vista dos dois lados."""
        for i in range(1, len(pts) - 1): s.tri(m, pts[0], pts[i], pts[i + 1]); s.tri(m, pts[0], pts[i + 1], pts[i])
    def clip(s, name, secs, f, keys=12):
        """f(fase 0..1) devolve {no: quaternio ou (x, y, z)}."""
        fr = [f(i / keys) for i in range(keys + 1)]; s.clips[name] = ([secs * i / keys for i in range(keys + 1)], {n: [x[n] for x in fr] for n in fr[0]})
    def save(s, path):
        data, views, acc = b"", [], []
        def put(rows, typ, mm=False):
            nonlocal data
            b = b"".join(struct.pack(f"<{len(r)}f", *r) for r in rows); views.append({"buffer": 0, "byteOffset": len(data), "byteLength": len(b)}); data += b
            a = {"bufferView": len(views) - 1, "componentType": 5126, "count": len(rows), "type": typ}
            if mm: a["min"], a["max"] = ([f(r[j] for r in rows) for j in range(len(rows[0]))] for f in (min, max))
            acc.append(a); return len(acc) - 1
        names = list(s.mats); ix = {n["name"]: i for i, n in enumerate(s.nodes)}; nodes, meshes = [], []
        for n in s.nodes:
            j = {"name": n["name"], "translation": list(n["at"])}
            if n["rot"]: j["rotation"] = list(n["rot"])
            if n["tris"]:
                j["mesh"] = len(meshes)
                meshes.append({"primitives": [{"attributes": {"POSITION": put([p[0] for p in v], "VEC3", True), "NORMAL": put([p[1] for p in v], "VEC3")}, "material": names.index(m)} for m, v in n["tris"].items()]})
            kids = [ix[k["name"]] for k in s.nodes if k["parent"] == n["name"]]
            if kids: j["children"] = kids
            nodes.append(j)
        anims = []
        for name, (ts, ch) in s.clips.items():
            t = put([(x,) for x in ts], "SCALAR", True); a = {"name": name, "samplers": [], "channels": []}
            for n, vals in ch.items():
                a["samplers"].append({"input": t, "output": put(vals, "VEC4" if len(vals[0]) == 4 else "VEC3")})
                a["channels"].append({"sampler": len(a["samplers"]) - 1, "target": {"node": ix[n], "path": "rotation" if len(vals[0]) == 4 else "translation"}})
            anims.append(a)
        lin = lambda c: [(k / 255) ** 2.2 for k in c]
        mats = [{"name": n, "pbrMetallicRoughness": {"baseColorFactor": [*lin(c), 1], "metallicFactor": me, "roughnessFactor": ro}, **({"emissiveFactor": lin(c)} if g else {})} for n, (c, ro, me, g) in s.mats.items()]
        j = {"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [i for i, n in enumerate(s.nodes) if n["parent"] is None]}], "nodes": nodes, "meshes": meshes, "materials": mats, "accessors": acc, "bufferViews": views, "buffers": [{"byteLength": len(data)}]}
        if anims: j["animations"] = anims
        t = json.dumps(j).encode(); t += b" " * (-len(t) % 4)
        open(path, "wb").write(struct.pack("<III", 0x46546C67, 2, 28 + len(t) + len(data)) + struct.pack("<II", len(t), 0x4E4F534A) + t + struct.pack("<II", len(data), 0x004E4942) + data)

def person(path, skin, hair, shirt, pants, shoes, long_hair=False, k=1.0):
    m = Model()
    for n, c in (("pele", skin), ("cabelo", hair), ("camisa", shirt), ("calca", pants), ("sapato", shoes), ("olho", (24, 22, 26))): m.mat(n, c)
    S = lambda *p: tuple(v * k for v in p)
    m.node("quadril", S(0, .92, 0)); m.ball("calca", S(0, .0, 0), S(.155, .12, .115))
    m.node("tronco", S(0, .06, 0), "quadril"); m.tube("camisa", S(0, .08, 0), S(0, .40, 0), .135 * k, .165 * k, 10); m.tube("pele", S(0, .50, 0), S(0, .58, 0), .05 * k, .05 * k)
    m.node("cabeca", S(0, .60, 0), "tronco"); m.ball("pele", S(0, .13, -.005), S(.105, .135, .115)); m.ball("cabelo", S(0, .175, .02), S(.118, .115, .122)); m.ball("pele", S(0, .10, -.118), S(.018, .02, .02), 4, 6)
    if long_hair: m.tube("cabelo", S(0, .12, .09), S(0, -.13, .11), .075 * k, .035 * k)
    for x in (-.042, .042): m.ball("olho", S(x, .135, -.107), S(.014, .019, .01), 4, 6)
    for n, x in (("e", -1), ("d", 1)):
        m.node("braco_" + n, S(x * .205, .42, 0), "tronco"); m.tube("camisa", S(x * .005, 0, 0), S(x * .03, -.15, 0), .058 * k, .052 * k); m.tube("pele", S(x * .03, -.16, 0), S(x * .035, -.26, 0), .04 * k, .037 * k)
        m.node("mao_" + n, S(x * .035, -.27, 0), "braco_" + n); m.tube("pele", (0, 0, 0), S(0, -.20, -.01), .037 * k, .03 * k); m.ball("pele", S(0, -.26, -.015), S(.032, .05, .04), 4, 6)
        m.node("coxa_" + n, S(x * .085, -.03, 0), "quadril"); m.tube("calca", (0, 0, 0), S(0, -.38, 0), .078 * k, .058 * k)
        m.node("perna_" + n, S(0, -.41, 0), "coxa_" + n); m.tube("calca", (0, 0, 0), S(0, -.36, 0), .056 * k, .042 * k); m.ball("sapato", S(0, -.435, -.045), S(.05, .045, .115), 5, 8)
    def gait(arm, leg, knee, bend, lean, bob):
        def f(t):
            o = {"quadril": S(0, .92 - bob + bob * cos(2 * tau * t), 0), "tronco": euler(-lean, 6 * sin(tau * t)), "cabeca": euler(lean * .7)}
            for n, p in (("e", 0), ("d", .5)):
                s, u = sin(tau * (t + p)), tau * (t + p)
                o["coxa_" + n] = euler(leg * s + (leg * .15)); o["perna_" + n] = euler(-knee * max(0, cos(u + .35)) - 4)
                o["braco_" + n] = euler(-arm * s, 0, (-1 if n == "e" else 1) * 5); o["mao_" + n] = euler(bend)
            return o
        return f
    m.clip("andar", .95, gait(26, 27, 46, 14, 2, .02)); m.clip("correr", .58, gait(52, 48, 88, 78, 12, .045))
    def idle(t):
        s = sin(tau * t); o = {"quadril": S(0, .92, 0), "tronco": euler(-1 + s), "cabeca": euler(s * 2, 14 * sin(tau * t))}
        for n, x in (("e", -1), ("d", 1)): o["coxa_" + n] = euler(); o["perna_" + n] = euler(-2); o["braco_" + n] = euler(2 * s, 0, x * 6); o["mao_" + n] = euler(12)
        return o
    m.clip("parado", 3.2, idle); m.save(path)
person("models/lia.glb", (236, 188, 150), (92, 52, 30), (232, 92, 74), (52, 70, 110), (240, 240, 236), True)
person("models/theo.glb", (150, 100, 70), (30, 24, 22), (246, 190, 50), (70, 96, 74), (40, 42, 50), k=.74)
person("models/ana.glb", (208, 154, 116), (26, 22, 24), (86, 150, 170), (214, 204, 186), (120, 70, 50), True)
person("models/davi.glb", (240, 200, 168), (176, 120, 60), (92, 108, 160), (60, 58, 64), (210, 90, 60))

def beast(path, fur, light, dark, cat):
    m = Model(); k = .52 if cat else 1.0
    for n, c in (("pelo", fur), ("claro", light), ("escuro", dark)): m.mat(n, c, .95)
    S = lambda *p: tuple(v * k for v in p)
    m.node("corpo", S(0, .50, 0)); m.tube("pelo", S(0, .02, -.24), S(0, .0, .24), .165 * k, .135 * k, 10); m.ball("claro", S(0, -.05, -.26), S(.115, .13, .12))
    m.node("cabeca", S(0, .17, -.38), "corpo"); m.tube("pelo", S(0, -.12, .12), S(0, .02, .0), .085 * k, .085 * k); m.ball("pelo", S(0, .08, -.04), S(.115, .11, .12))
    s = .6 if cat else 1
    m.tube("claro", S(0, .05, -.12), S(0, .035, -.12 - .10 * s), .058 * k, .045 * k); m.ball("escuro", S(0, .06, -.19 - .07 * s), S(.024, .02, .018), 4, 6)
    for x in (-1, 1):
        m.ball("escuro", S(x * .055, .115, -.14), S(.017, .02, .014), 4, 6)
        if cat: m.flat("pelo", S(x * .09, .15, -.04), S(x * .025, .17, -.04), S(x * .075, .27, -.03))
        else: m.ball("escuro", S(x * .11, .07, -.01), S(.03, .085, .05), 4, 6)
    m.node("rabo", S(0, .07, .33), "corpo"); m.tube("pelo", (0, 0, 0), S(0, .20, .20 if not cat else .30), .035 * k, .022 * k)
    for n, x, z in (("fe", -.09, -.24), ("fd", .09, -.24), ("te", -.09, .25), ("td", .09, .25)):
        m.node("pata_" + n, S(x, -.06, z), "corpo"); m.tube("pelo", (0, 0, 0), S(0, -.19, 0), .055 * k, .038 * k)
        m.node("pe_" + n, S(0, -.20, 0), "pata_" + n); m.tube("claro", (0, 0, 0), S(0, -.18, 0), .034 * k, .03 * k); m.ball("claro", S(0, -.215, -.02), S(.04, .025, .055), 4, 6)
    def run(amp, knee, offs, bob, pitch):
        def f(t):
            o = {"corpo": S(0, .50 + bob * sin(tau * t), 0), "cabeca": euler(-pitch * sin(tau * t + .6)), "rabo": euler(-20 + 14 * sin(tau * t), 16 * sin(tau * 2 * t))}
            for n, p in zip(("fe", "fd", "te", "td"), offs): u = tau * (t + p); o["pata_" + n] = euler(amp * sin(u)); o["pe_" + n] = euler((1 if n[0] == "t" else -1) * knee * max(0, cos(u)))
            return o
        return f
    m.clip("andar", .7, run(24, 30, (0, .5, .5, 0), .012, 3)); m.clip("correr", .40, run(54, 62, (0, .08, .5, .58), .06, 10))
    def idle(t):
        o = {"corpo": S(0, .50, 0), "cabeca": euler(3 * sin(tau * t), 18 * sin(tau * t)), "rabo": euler(0, 34 * sin(tau * t * (1 if cat else 5)))}
        for n in ("fe", "fd", "te", "td"): o["pata_" + n] = euler(); o["pe_" + n] = euler()
        return o
    m.clip("parado", 2.4, idle, 30); m.save(path)
beast("models/cachorro.glb", (196, 134, 72), (244, 226, 200), (44, 32, 28), False)
beast("models/gato.glb", (92, 94, 104), (226, 226, 230), (28, 28, 34), True)

def bird(path, body, belly, wing, k=1.0, butterfly=False):
    m = Model(); S = lambda *p: tuple(v * k for v in p)
    for n, c in (("corpo", body), ("barriga", belly), ("asa", wing), ("bico", (240, 160, 50)), ("olho", (20, 20, 24))): m.mat(n, c)
    m.node("pomba")
    if butterfly: m.tube("corpo", S(0, 0, -.10), S(0, 0, .12), .022 * k, .014 * k, 6)
    else:
        m.tube("corpo", S(0, .01, -.07), S(0, .0, .12), .075 * k, .045 * k, 9); m.ball("barriga", S(0, -.025, -.06), S(.062, .062, .09)); m.ball("corpo", S(0, .075, -.155), S(.048, .048, .052))
        m.tube("bico", S(0, .068, -.20), S(0, .062, -.235), .013 * k, .004 * k, 5); m.flat("asa", S(-.03, .01, .14), S(.03, .01, .14), S(.06, .015, .29), S(-.06, .015, .29))
        for x in (-1, 1): m.ball("olho", S(x * .036, .09, -.175), S(.008, .01, .009), 4, 5)
    for n, x in (("e", -1), ("d", 1)):
        m.node("asa_" + n, S(x * .045, .03, -.03), "pomba")
        if butterfly: m.flat("asa", (0, 0, S(-.06)[0]), S(x * .22, 0, -.20), S(x * .24, 0, -.02), S(x * .06, 0, .02)); m.flat("barriga", S(0, 0, .0), S(x * .18, 0, .04), S(x * .14, 0, .17), S(x * .02, 0, .07))
        else:
            m.flat("asa", S(0, 0, -.07), S(x * .20, .0, -.10), S(x * .20, 0, .06), S(0, 0, .08))
            m.node("ponta_" + n, S(x * .20, 0, 0), "asa_" + n); m.flat("asa", S(0, 0, -.10), S(x * .22, 0, -.03), S(x * .16, 0, .05), S(0, 0, .06))
    def flap(amp, tip, base=0):
        def f(t):
            o = {}
            for n, x in (("e", -1), ("d", 1)):
                o["asa_" + n] = euler(0, 0, x * (amp * sin(tau * t) + base))
                if not butterfly: o["ponta_" + n] = euler(0, 0, x * tip * sin(tau * t - 1.1))
            return o
        return f
    m.clip("voar", .16 if butterfly else .34, flap(62 if butterfly else 48, 34, 12)); m.clip("planar", 1.6, flap(5, 5, 9))
    def idle(t):
        o = {"pomba": euler(-28 * max(0, sin(tau * 2 * t)) ** 2)}
        for n, x in (("e", -1), ("d", 1)):
            o["asa_" + n] = euler(0, x * -74, x * -14)
            if not butterfly: o["ponta_" + n] = euler(0, x * -12, 0)
        return o
    m.clip("parado", 2.1, idle, 24); m.save(path)
bird("models/pomba.glb", (236, 236, 240), (250, 250, 250), (206, 212, 224), 1.35)
bird("models/andorinha.glb", (44, 62, 110), (236, 226, 210), (34, 46, 84), 1.2)
bird("models/borboleta.glb", (40, 30, 30), (250, 206, 84), (244, 130, 40), .7, True)

def tree(path, leaf, seed, pine=False):
    m = Model(); m.mat("tronco", (98, 70, 48), .95); m.mat("folha", leaf, .95); m.node("arvore"); R = random.Random(seed)
    m.tube("tronco", (0, 0, 0), (0, 2.0, 0), .20, .13)
    if pine:
        for i in range(4):
            y, r = 1.3 + i * .95, 1.55 - i * .33
            for k in range(9): a, b = (tau * (k + j) / 9 for j in (0, 1)); m.tri("folha", (0, y + 1.5, 0), (r * cos(b), y, r * sin(b)), (r * cos(a), y, r * sin(a))); m.tri("folha", (0, y + .1, 0), (r * cos(a), y, r * sin(a)), (r * cos(b), y, r * sin(b)))
    else:
        for x, y, z, r in ((0, 3.5, 0, 1.35), (.95, 2.9, .3, .95), (-.85, 3.0, -.35, 1.0), (.1, 2.85, .95, .85), (.2, 4.3, -.3, .85)): m.ball("folha", (x, y, z), (r * R.uniform(.9, 1.1), r * .86, r * R.uniform(.9, 1.1)), 5, 9)
    m.save(path)
tree("models/arvore0.glb", (86, 132, 54), 1); tree("models/arvore1.glb", (126, 148, 56), 2); tree("models/pinheiro.glb", (52, 98, 66), 3, True)
m = Model(); m.mat("folha", (98, 150, 60), .95); m.node("tufo")
for k in range(9): a, r = tau * k / 9 + .3, .05 + .05 * (k % 3); x, z = r * cos(a), r * sin(a); m.flat("folha", (x - .02, 0, z), (x + .02, 0, z), (x * 2.6, .20 + .05 * (k % 4), z * 2.6))
m.save("models/tufo.glb")
for i, c in enumerate(((250, 120, 150), (255, 214, 84), (250, 250, 250))):
    m = Model(); m.mat("caule", (84, 136, 58), .95); m.mat("petala", c, .8); m.mat("meio", (240, 170, 40), .8); m.node("flor")
    for x, z, h in ((0, 0, .34), (.17, .10, .26), (-.12, .15, .30)):
        m.tube("caule", (x, 0, z), (x, h, z), .012, .009, 5); m.ball("meio", (x, h + .015, z), (.03, .02, .03), 4, 6)
        for k in range(5): a = tau * k / 5; m.ball("petala", (x + .055 * cos(a), h + .01, z + .055 * sin(a)), (.036, .012, .036), 4, 6)
    m.save(f"models/flor{i}.glb")
m = Model(); m.mat("madeira", (158, 108, 66), .8); m.mat("ferro", (52, 56, 62), .5, .6); m.node("banco")
for z in (-.16, 0, .16): m.tube("madeira", (-.8, .45, z), (.8, .45, z), .045, .045, 6)
for y in (.66, .84): m.tube("madeira", (-.8, y, .24), (.8, y, .24), .045, .045, 6)
for x in (-.65, .65): m.tube("ferro", (x, 0, -.15), (x, .42, -.15), .03, .03, 6); m.tube("ferro", (x, 0, .2), (x, .88, .25), .03, .03, 6)
m.save("models/banco.glb")

# ---------- sons ----------
SR = 22050
def wav(path, secs, f):
    if os.path.exists(path) or os.path.exists(path[:-4] + ".ogg"): return  # sons reais (ElevenLabs) ja estao no projeto; apague o arquivo para voltar ao sintetizado
    n = int(secs * SR); s = [f(i / SR) for i in range(n)]; m = max(map(abs, s)) or 1
    with wave.open(path, "wb") as w: w.setnchannels(1); w.setsampwidth(2); w.setframerate(SR); w.writeframes(b"".join(struct.pack("<h", int(v / m * 27000)) for v in s))
def hz(n): return 440 * 2 ** ((n - 69) / 12)
BEAT = 60 / 104; CH = [(60, 64, 67, 71), (57, 60, 64, 67), (65, 69, 72, 76), (55, 59, 62, 65)]; MEL = [76, None, 79, 76, 74, None, 72, 74, 76, None, 72, None, 69, 72, 74, None, 77, None, 76, 74, 72, None, 69, 72, 74, 71, None, 74, 79, None, 74, None]
def pluck(f, t, d): return math.exp(-d * t) * (sin(tau * f * t) + .35 * sin(tau * 2 * f * t) * math.exp(-d * t) + .12 * sin(tau * 3 * f * t)) if t >= 0 else 0
def music(t):
    b = t / BEAT; bar = int(b / 4) % 4; e = int(b * 2); o = 0
    for back in range(3):
        i = e - back
        if i < 0: i += 32
        c = CH[(i // 8) % 4]; o += .30 * pluck(hz(c[(0, 2, 1, 3, 2, 1, 3, 2)[i % 8]]), t - (e - back) * BEAT / 2, 4)
        n = MEL[i % 32]
        if n: o += .42 * pluck(hz(n), t - (e - back) * BEAT / 2, 3.2)
    q = t - int(b / 2) * 2 * BEAT; return o + .5 * pluck(hz(CH[bar][0] - 24), q, 1.6) + .1 * sin(tau * hz(CH[bar][1] - 12) * t)
wav("sounds/musica.wav", BEAT * 16, music)
rnd = random.Random(5); CHIRPS = [(rnd.uniform(0, 5.6), rnd.uniform(2600, 4200), rnd.randint(2, 5)) for _ in range(12)]
def birds(t):
    o = 0
    for s, f, n in CHIRPS:
        for k in range(n):
            u = t - s - k * .11
            if 0 <= u < .08: o += sin(pi * u / .08) * sin(tau * (f + 900 * sin(u * 60)) * u)
    return o
wav("sounds/passaros.wav", 6, birds)
g = random.Random(9); H = [g.uniform(-1, 1) for _ in range(SR)]
def air(t): return H[int(t * SR) % SR]
def bark(t): return sum(math.exp(-16 * u) * min(1, u * 120) * ((2 * ((u * (330 - 500 * u)) % 1) - 1) + .5 * air(u)) for u in (t, t - .28) if u >= 0)
wav("sounds/latido.wav", .6, bark)
wav("sounds/asas.wav", 1.5, lambda t: sum(max(0, sin(tau * (11 + k) * t + k)) ** 4 * air(t * (.5 + k * .1) + k * .1) for k in range(4)) * max(0, 1 - t / 1.5))
wav("sounds/chute.wav", .25, lambda t: math.exp(-22 * t) * (sin(tau * (150 - 260 * t) * t) + .3 * air(t) * math.exp(-60 * t)))

# ---------- cena ----------
objs = []
def add(id, pos, comp, rot=None, parent=None, active=True):
    o = {"id": id, "position": [round(v, 2) for v in pos]}
    if rot: o["rotation"] = [round(v, 1) for v in rot]
    if parent: o["parent"] = parent
    if not active: o["active"] = False
    objs.append({**o, "components": comp})
add("camera", [0, 5, 22], {"camera": {"fov": 55}, "visual": {"preset": "dia", "bloom_intensity": .12, "saturation": 1.12, "depth_of_field": .25}}, [-10, 0, 0])
add("sol", [20, 40, 20], {"light": {"kind": "directional", "intensity": 10000, "shadows": True, "time_of_day": 16.2}}, [-38, 48, 0])
add("chao", [0, -.5, 0], {"mesh": {"shape": "box", "size": [160, 1, 160], "color": "#8fbc5a", "roughness": 1}, "rigidbody": {"kind": "static"}, "collider": {"friction": .9}})
# Um gramado so, com a imagem repetindo a cada 12 m (texture_tile), no lugar de 121 placas.
add("grama", [0, .005, 0], {"mesh": {"shape": "plane", "size": [132, 1, 132], "texture": "images/grama.png", "roughness": 1, "texture_tile": 12}})
# Caminho de areia em curva suave; a Lia anda por ele.
track = [(x, 5.5 * sin(x * .13)) for x in [k * 1.0 - 34 for k in range(69)]]
for k, (x, z) in enumerate(track): add(f"trilha_{k}", [x, .0 + .001 * (k % 2), z], {"mesh": {"shape": "cylinder", "size": [3.2, .05, 3.2], "color": "#d9c08f", "roughness": 1}})
onpath = lambda x, z, r: any((x - a) ** 2 + (z - b) ** 2 < r * r for a, b in track)
LAKE = (13, -13)
add("areia_lago", [LAKE[0], .0, LAKE[1]], {"mesh": {"shape": "cylinder", "size": [15.5, .05, 12.5], "color": "#cdb98a", "roughness": 1}})
add("lago", [LAKE[0], .02, LAKE[1]], {"mesh": {"shape": "cylinder", "size": [14, .06, 11], "color": "#3f93b8", "roughness": .08, "metallic": .35}, "rigidbody": {"kind": "static"}, "collider": {"shape": "cylinder", "size": [13, 1.6, 10]}})
onlake = lambda x, z, r: ((x - LAKE[0]) / (7.7 + r)) ** 2 + ((z - LAKE[1]) / (6.2 + r)) ** 2 < 1
FIELD = (-12, -12)  # gramado livre do jogo de bola e da corrida
n = 0
while n < 46:
    a = random.random() * tau; r = random.uniform(13, 50); x, z = r * cos(a), r * sin(a) * .9
    if onpath(x, z, 3.2) or onlake(x, z, 1.8) or math.hypot(x - FIELD[0], z - FIELD[1]) < 9 or (z > 4 and abs(x) < 16 and r < 24): continue
    k = random.choice(("arvore0", "arvore1", "pinheiro")); s = random.uniform(.9, 1.5)
    add(f"arvore_{n}", [x, 0, z], {"model": {"path": f"models/{k}.glb"}}, [0, random.random() * 360, 0]); objs[-1]["scale"] = [round(s, 2)] * 3
    add(f"tronco_{n}", [x, 1, z], {"rigidbody": {"kind": "static"}, "collider": {"shape": "cylinder", "size": [.5, 2, .5]}}); n += 1
for k in range(34): a = tau * k / 34; add(f"fundo_{k}", [62 * cos(a), 0, 62 * sin(a)], {"model": {"path": f"models/{('arvore0', 'pinheiro', 'arvore1')[k % 3]}.glb"}}, [0, k * 47, 0]); objs[-1]["scale"] = [2 + .3 * (k % 3)] * 3
for k in range(260):
    x, z = random.uniform(-26, 26), random.uniform(-26, 24)
    if onpath(x, z, 1.9) or onlake(x, z, .5): continue
    add(f"tufo_{k}", [x, 0, z], {"model": {"path": "models/tufo.glb" if k % 4 else f"models/flor{k // 4 % 3}.glb"}}, [0, random.random() * 360, 0]); objs[-1]["scale"] = [round(random.uniform(.8, 1.4), 2)] * 3
for k, (x, z, r) in enumerate(((-6, 3.0, 180), (8, 1.9, 0), (20, 6.5, 0))):
    zz = 5.5 * sin(x * .13); add(f"banco{k}", [x, 0, zz + (2.3 if r == 0 else -2.3)], {"model": {"path": "models/banco.glb"}, "rigidbody": {"kind": "static"}, "collider": {"shape": "box", "size": [1.8, 1.6, .6]}}, [0, r, 0])

def walker(id, pos, model, h, w, speed, script, params=None, rot=0, anim="parado"):
    """Corpo no centro, modelo filho com os pes no chao."""
    add(id, [pos[0], h / 2 + .02, pos[1]], {"collider": {"shape": "capsule", "size": [w, h, w], "friction": .1}, "rigidbody": {"kind": "dynamic", "mass": 50 * h, "lock_rotation": True},
        "nav_agent": {"speed": speed, "agent_radius": w / 2, "agent_height": h, "stop_distance": .6}, "script": {"path": f"scripts/{script}.rhai", "params": params or {}}}, [0, rot, 0])
    add(id + "_corpo", [0, -h / 2, 0], {"model": {"path": f"models/{model}.glb", "animation": anim}}, parent=id)
walker("lia", track[14], "lia", 1.75, .6, 1.5, "gente", {"faz": "caminho"}, -90)
walker("ana", (6, -4), "ana", 1.75, .6, 1.2, "gente", {"faz": "passeio"})
walker("davi", (22, 2), "davi", 1.75, .6, 1.2, "gente", {"faz": "passeio"})
walker("theo", (FIELD[0] + 3, FIELD[1] + 5), "theo", 1.3, .5, 4.2, "theo")
walker("cachorro", (-17, 8), "cachorro", .72, .45, 6.3, "cachorro", rot=-90)
walker("gato", (-12.5, 8.6), "gato", .42, .3, 6.2, "gato", rot=-90)
add("bola", [FIELD[0], .24, FIELD[1] + 2], {"mesh": {"shape": "sphere", "size": [.44, .44, .44], "color": "#f4f4f0", "roughness": .5}, "collider": {"bounce": .55, "friction": .5}, "rigidbody": {"kind": "dynamic", "mass": .45, "linear_damping": .7, "angular_damping": .6}})
for k in range(5): a = tau * k / 5; add(f"gomo{k}", [.17 * cos(a), .06 * (-1) ** k, .17 * sin(a)], {"mesh": {"shape": "sphere", "size": [.13, .13, .13], "color": "#d8423a"}}, parent="bola")
for k in range(14):
    a, r = k * 2.4, .7 * math.sqrt(k) + .4; x, z = -1.5 + r * cos(a), 6.8 + r * sin(a) * .8
    add(f"passaro{k}", [x, .19, z], {"model": {"path": f"models/{'andorinha' if k % 3 == 0 else 'pomba'}.glb", "animation": "parado", "animation_speed": round(.8 + (k * 37 % 10) / 20, 2)}, "script": {"path": "scripts/passaro.rhai", "params": {"n": k}}}, [0, k * 77 % 360, 0])
for k, (x, z) in enumerate(((-4, 4), (3, 3.4), (7, -1), (-9, -3), (12, 3), (-14, -8))): add(f"borboleta{k}", [x, 1.0, z], {"model": {"path": "models/borboleta.glb", "animation": "voar"}, "script": {"path": "scripts/borboleta.rhai"}})
add("trilha_sonora", [0, 0, 0], {"audio": {"path": "sounds/musica.ogg", "volume": .5, "looped": True}})
add("ambiente", [0, 0, 0], {"audio": {"path": "sounds/passaros.wav", "volume": .14, "looped": True}})
json.dump({"settings": {"sky_color": "#7fbdf0", "horizon_color": "#e6f0ea", "sky": "gradient", "ambient_brightness": 900, "fog_start": 45, "fog_end": 190}, "objects": objs}, open("scenes/main.scene.json", "w"), indent=1)
json.dump({"name": "Parque", "bundle_id": "com.forja.parque", "version": "0.1.0", "start_scene": "main", "orientation": "portrait"}, open("forja.json", "w"), indent=2)
print(len(objs), "objetos")
