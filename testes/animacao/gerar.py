"""Cena de teste neutra da animacao: retarget, conjuntos trocaveis e IK de 2 ossos.
Gera (feitos de caixas, sem desenho):
- models/figura.glb: boneco com esqueleto de 16 ossos (nomes simples: Hips, LeftArm...), sem animacao propria;
- models/figura_alta.glb: outro esqueleto (prefixo "mixamorig:", 20% mais alto, ossos com outros eixos);
- animacoes/base.glb: so ossos e animacoes (parado, andar, sentado), do esqueleto da figura;
- animacoes/alegre.glb e animacoes/cansado.glb: conjuntos com outro "parado" e outro "andar";
e as cenas:
- main: figura sentada com a mao presa a uma manivela que gira, duas na rampa (com e sem IK nos pes) e uma
  andando rampa acima;
- multidao / multidao_sem_ik: 40 figuras dos 2 corpos com as mesmas animacoes, trocando de conjunto pelo script;
- trinta / trinta_ik / trinta_vazio: medida de 30 personagens animados (docs/BENCH.md). 18 andam em dois circulos e
  12 ficam paradas no meio, com sombra e troca de conjunto a cada 2,5 s; _ik poe IK nos pes de todas; _vazio e o
  mesmo cenario sem ninguem (a base da conta).
Rodar: python3 testes/animacao/gerar.py"""
import json, math, os, struct

HERE = os.path.dirname(os.path.abspath(__file__))

# ---------------------------------------------------------------- matematica (quaternion x, y, z, w)
def qmul(a, b):
    ax, ay, az, aw = a; bx, by, bz, bw = b
    return (aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz)
def qaxis(ax, deg):
    h = math.radians(deg) / 2; s = math.sin(h)
    return (ax[0] * s, ax[1] * s, ax[2] * s, math.cos(h))
def euler(x=0.0, y=0.0, z=0.0):
    return qmul(qaxis((0, 1, 0), y), qmul(qaxis((1, 0, 0), x), qaxis((0, 0, 1), z)))
def qinv(q): return (-q[0], -q[1], -q[2], q[3])
def qrot(q, v):
    p = qmul(qmul(q, (v[0], v[1], v[2], 0.0)), qinv(q))
    return (p[0], p[1], p[2])
def mat(q, t):
    """Matriz 4x4 (coluna por coluna, como o glTF) de giro q e posicao t."""
    x, y, z, w = q
    r = [[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
         [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
         [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]]
    return [r[0][0], r[1][0], r[2][0], 0, r[0][1], r[1][1], r[2][1], 0, r[0][2], r[1][2], r[2][2], 0, t[0], t[1], t[2], 1]

# ---------------------------------------------------------------- esqueleto
# (osso, pai, posicao no mundo em pe, caixa: centro e tamanho a partir da junta, material)
BONES = [
    ("Hips", None, (0, 0.95, 0), (0, 0.02, 0), (0.30, 0.14, 0.18), 0),
    ("Spine", "Hips", (0, 1.07, 0), (0, 0.09, 0), (0.28, 0.18, 0.16), 0),
    ("Chest", "Spine", (0, 1.25, 0), (0, 0.10, 0), (0.36, 0.22, 0.20), 0),
    ("Neck", "Chest", (0, 1.45, 0), (0, 0.04, 0), (0.08, 0.08, 0.08), 1),
    ("Head", "Neck", (0, 1.53, 0), (0, 0.12, 0), (0.20, 0.24, 0.22), 1),
]
for side, sx in (("Left", -1), ("Right", 1)):
    BONES += [
        (side + "Arm", "Chest", (0.20 * sx, 1.40, 0), (0, -0.14, 0), (0.09, 0.28, 0.09), 0),
        (side + "ForeArm", side + "Arm", (0.20 * sx, 1.12, 0), (0, -0.125, 0), (0.08, 0.25, 0.08), 0),
        (side + "Hand", side + "ForeArm", (0.20 * sx, 0.87, 0), (0, -0.06, 0), (0.07, 0.12, 0.05), 1),
        (side + "UpLeg", "Hips", (0.10 * sx, 0.90, 0), (0, -0.21, 0), (0.13, 0.42, 0.13), 2),
        (side + "Leg", side + "UpLeg", (0.10 * sx, 0.48, 0), (0, -0.21, 0), (0.11, 0.42, 0.11), 2),
        (side + "Foot", side + "Leg", (0.10 * sx, 0.06, 0), (0, -0.03, -0.05), (0.10, 0.06, 0.22), 3),
    ]
NAMES = [b[0] for b in BONES]

class Glb:
    def __init__(s): s.buf, s.views, s.accs = bytearray(), [], []
    def acc(s, data, fmt, kind, comp, target=None, mm=None):
        while len(s.buf) % 4: s.buf.append(0)
        off = len(s.buf)
        for d in data: s.buf += struct.pack(fmt, *d) if isinstance(d, (tuple, list)) else struct.pack(fmt, d)
        v = {"buffer": 0, "byteOffset": off, "byteLength": len(s.buf) - off}
        if target: v["target"] = target
        s.views.append(v)
        a = {"bufferView": len(s.views) - 1, "componentType": comp, "count": len(data), "type": kind}
        if mm: a["min"], a["max"] = mm
        s.accs.append(a)
        return len(s.accs) - 1
    def write(s, path, j):
        while len(s.buf) % 4: s.buf.append(0)
        j["asset"] = {"version": "2.0", "generator": "forja testes/animacao/gerar.py"}
        j["buffers"] = [{"byteLength": len(s.buf)}]
        j["bufferViews"], j["accessors"] = s.views, s.accs
        js = json.dumps(j, separators=(",", ":")).encode()
        while len(js) % 4: js += b" "
        out = struct.pack("<III", 0x46546C67, 2, 12 + 8 + len(js) + 8 + len(s.buf)) + struct.pack("<II", len(js), 0x4E4F534A) + js + struct.pack("<II", len(s.buf), 0x004E4942) + bytes(s.buf)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        open(path, "wb").write(out)
        print(os.path.relpath(path, HERE), len(out) // 1024, "KB")

def skeleton(prefix="", grow=(1.0, 1.0), twist=False):
    """Nos do esqueleto: (nome, pai, giro de descanso no mundo, posicao no mundo). `twist` monta cada osso com outro
    eixo (como outros programas fazem), sem mudar a forma."""
    out = []
    for i, (n, p, pos, *_r) in enumerate(BONES):
        rest = euler(y=(i * 37) % 360 - 180, x=(i * 23) % 50 - 25) if twist else (0, 0, 0, 1)
        out.append((prefix + n, p and prefix + p, rest, (pos[0] * grow[0], pos[1] * grow[1], pos[2] * grow[0])))
    return out

def nodes_of(sk, root_name):
    """Nos do glTF: raiz + ossos, com giro e posicao locais."""
    idx = {n: i + 1 for i, (n, *_r) in enumerate(sk)}
    by = {n: (rest, pos) for n, _p, rest, pos in sk}
    nodes = [{"name": root_name, "children": []}]
    for n, p, rest, pos in sk:
        if p is None:
            local_r, local_t = rest, pos
            nodes[0]["children"].append(idx[n])
        else:
            pr, pp = by[p]
            local_r = qmul(qinv(pr), rest)
            local_t = qrot(qinv(pr), (pos[0] - pp[0], pos[1] - pp[1], pos[2] - pp[2]))
        nodes.append({"name": n, "rotation": [round(x, 6) for x in local_r], "translation": [round(x, 6) for x in local_t], "children": []})
    for n, p, *_r in sk:
        if p is not None: nodes[idx[p]]["children"].append(idx[n])
    for x in nodes:
        if not x["children"]: del x["children"]
    return nodes, idx

def body(path, prefix, grow, twist, colors):
    sk = skeleton(prefix, grow, twist)
    nodes, idx = nodes_of(sk, "Figura")
    g = Glb()
    parts = {m: ([], [], [], []) for m in range(4)}  # posicao, normal, junta, indice
    for j, (n, _p, pos, center, size, m) in enumerate(BONES):
        wp = sk[j][3]
        c = (wp[0] + center[0] * grow[0], wp[1] + center[1] * grow[1], wp[2] + center[2] * grow[0])
        h = (size[0] / 2 * grow[0], size[1] / 2 * grow[1], size[2] / 2 * grow[0])
        P, N, J, I = parts[m]
        for ax in range(3):
            for sgn in (-1, 1):
                nrm = [0, 0, 0]; nrm[ax] = sgn
                u, v = [a for a in range(3) if a != ax]
                base = len(P)
                for du, dv in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                    p = [0, 0, 0]; p[ax] = sgn * h[ax]; p[u] = du * h[u]; p[v] = dv * h[v]
                    P.append((c[0] + p[0], c[1] + p[1], c[2] + p[2])); N.append(tuple(nrm)); J.append((j, 0, 0, 0))
                tri = [(0, 1, 2), (0, 2, 3)]
                # Frente das faces para fora.
                flip = (sgn > 0) != ((u, v) in ((1, 2), (2, 0), (0, 1)))
                for a, b, d in tri: I += [base + a, base + d, base + b] if flip else [base + a, base + b, base + d]
    prims = []
    for m, (P, N, J, I) in parts.items():
        if not P: continue
        mm = ([min(p[i] for p in P) for i in range(3)], [max(p[i] for p in P) for i in range(3)])
        prims.append({"attributes": {"POSITION": g.acc(P, "<3f", "VEC3", 5126, 34962, mm), "NORMAL": g.acc(N, "<3f", "VEC3", 5126, 34962),
                      "JOINTS_0": g.acc(J, "<4H", "VEC4", 5123, 34962), "WEIGHTS_0": g.acc([(1.0, 0.0, 0.0, 0.0)] * len(P), "<4f", "VEC4", 5126, 34962)},
                      "indices": g.acc(I, "<H", "SCALAR", 5123, 34963), "material": m})
    ibm = []
    for _n, _p, rest, pos in sk:
        # Inversa de (giro, posicao): giro inverso e posicao -(giro inverso * posicao).
        ri = qinv(rest); t = qrot(ri, pos)
        ibm.append(mat(ri, (-t[0], -t[1], -t[2])))
    skin = {"joints": [idx[n] for n, *_r in sk], "inverseBindMatrices": g.acc(ibm, "<16f", "MAT4", 5126), "skeleton": idx[sk[0][0]]}
    nodes.append({"name": "Corpo", "mesh": 0, "skin": 0})
    nodes[0]["children"].append(len(nodes) - 1)
    mats = [{"name": n, "pbrMetallicRoughness": {"baseColorFactor": c, "metallicFactor": 0.0, "roughnessFactor": 0.7}} for n, c in zip(["roupa", "pele", "calca", "sapato"], colors)]
    g.write(path, {"scene": 0, "scenes": [{"nodes": [0]}], "nodes": nodes, "meshes": [{"name": "Corpo", "primitives": prims}], "skins": [skin], "materials": mats})

# ---------------------------------------------------------------- animacoes (giros locais sobre a pose em pe)
def walk(t, f=1.0, swing=25.0, arms=20.0, elbow=15.0, lean=4.0, bob=0.03, bounce=1.0):
    a = math.sin(2 * math.pi * f * t)
    k = lambda ph: max(0.0, math.sin(2 * math.pi * f * t + ph))
    return {
        "Hips": euler(y=4 * a), "Spine": euler(x=lean, y=-6 * a), "Chest": euler(y=-4 * a), "Head": euler(x=-lean / 2),
        "LeftUpLeg": euler(x=swing * a), "RightUpLeg": euler(x=-swing * a),
        "LeftLeg": euler(x=-8 - 45 * k(math.pi)), "RightLeg": euler(x=-8 - 45 * k(0)),
        "LeftFoot": euler(x=6 + 12 * k(math.pi)), "RightFoot": euler(x=6 + 12 * k(0)),
        "LeftArm": euler(x=-arms * a, z=-6), "RightArm": euler(x=arms * a, z=6),
        "LeftForeArm": euler(x=elbow + elbow * max(0, -a)), "RightForeArm": euler(x=elbow + elbow * max(0, a)),
        "_hips": (0, 0.95 - bob + bob * bounce * abs(math.cos(2 * math.pi * f * t)), 0),
    }
def idle(t, f=0.5, arm_out=6.0, elbow=10.0, sway=2.0, bob=0.0, slump=0.0):
    a = math.sin(2 * math.pi * f * t)
    return {
        "Spine": euler(x=slump + 1.5 * a, z=sway * a), "Chest": euler(x=slump / 2 + a), "Head": euler(x=slump - 2 * a, y=5 * a),
        "LeftArm": euler(z=-arm_out - 2 * a, x=3), "RightArm": euler(z=arm_out + 2 * a, x=3),
        "LeftForeArm": euler(x=elbow), "RightForeArm": euler(x=elbow),
        "LeftUpLeg": euler(x=4), "RightUpLeg": euler(x=4), "LeftLeg": euler(x=-8), "RightLeg": euler(x=-8), "LeftFoot": euler(x=4), "RightFoot": euler(x=4),
        "_hips": (0, 0.947 - bob * (1 - abs(math.cos(math.pi * 2 * f * t))), 0),
    }
def seated(t):
    a = math.sin(2 * math.pi * 0.4 * t)
    return {
        "Spine": euler(x=-4 + 1.5 * a), "Chest": euler(x=2), "Head": euler(x=-3 + 2 * a, y=8 * a),
        "LeftUpLeg": euler(x=88, y=-6), "RightUpLeg": euler(x=88, y=6), "LeftLeg": euler(x=-92), "RightLeg": euler(x=-92), "LeftFoot": euler(x=4), "RightFoot": euler(x=4),
        "LeftArm": euler(x=30, z=-8), "RightArm": euler(x=45, z=8), "LeftForeArm": euler(x=40), "RightForeArm": euler(x=50),
        "_hips": (0, 0.56, 0.02),
    }

def clips_file(path, clips):
    sk = skeleton()
    nodes, idx = nodes_of(sk, "Armature")
    g = Glb()
    anims = []
    for name, (fn, secs) in clips.items():
        n = int(secs * 30)
        times = [i / 30 for i in range(n + 1)]
        frames = [fn(t % secs) for t in times]
        frames[-1] = frames[0]
        inp = g.acc(times, "<f", "SCALAR", 5126, None, ([0.0], [times[-1]]))
        ch, sm = [], []
        for bone in NAMES:
            if bone not in frames[0]: continue
            sm.append({"input": inp, "output": g.acc([f[bone] for f in frames], "<4f", "VEC4", 5126), "interpolation": "LINEAR"})
            ch.append({"sampler": len(sm) - 1, "target": {"node": idx[bone], "path": "rotation"}})
        sm.append({"input": inp, "output": g.acc([f["_hips"] for f in frames], "<3f", "VEC3", 5126), "interpolation": "LINEAR"})
        ch.append({"sampler": len(sm) - 1, "target": {"node": idx["Hips"], "path": "translation"}})
        anims.append({"name": name, "channels": ch, "samplers": sm})
    g.write(path, {"scene": 0, "scenes": [{"nodes": [0]}], "nodes": nodes, "animations": anims})

# ---------------------------------------------------------------- cenas
def obj(id, comps=None, pos=None, rot=None, scale=None, parent=None, **kw):
    o = {"id": id, "components": comps or {}}
    if parent: o["parent"] = parent
    if pos: o["position"] = list(pos)
    if rot: o["rotation"] = list(rot)
    if scale: o["scale"] = list(scale)
    o.update(kw)
    return o
def box(color, size, collide=False, shape="box"):
    c = {"mesh": {"shape": shape, "size": list(size), "color": color, "roughness": 0.6}}
    if collide: c["collider"] = {}
    return c
FIG = {"path": "models/figura.glb", "animations_from": ["animacoes/base.glb"]}
SETS = {"alegre": "animacoes/alegre.glb", "cansado": "animacoes/cansado.glb"}
def figure(id, anim, pos, rot=None, alta=False, ik=None, sets=False):
    m = dict(FIG, animation=anim)
    if alta: m["path"] = "models/figura_alta.glb"
    if sets: m["animation_sets"] = SETS
    c = {"model": m}
    if ik: c["ik"] = {"chains": ik}
    return obj(id, c, pos, rot)
LIGHTS = [obj("sol", {"light": {"kind": "directional", "intensity": 4000, "shadows": True}}, rot=(-45, 140, 0)),
          obj("piso", box("#4a4d52", (40, 1, 40), True, "plane"))]
SETTINGS = {"sky_color": "#c9d3de", "ambient_color": "#d8dde6", "ambient_brightness": 400}
RAMP = 22.0
RAMP_X = -1.4
def ramp_y(x, cx=RAMP_X, h=0.45):
    """Altura da rampa (caixa de 0,2 m girada RAMP graus em Z) no ponto x."""
    return h + 0.1 / math.cos(math.radians(RAMP)) + (x - cx) * math.tan(math.radians(RAMP))
def scene(name, objects, settings=SETTINGS):
    os.makedirs(os.path.join(HERE, "scenes"), exist_ok=True)
    json.dump({"settings": settings, "objects": objects}, open(os.path.join(HERE, "scenes", name + ".scene.json"), "w"), indent=1, ensure_ascii=False)
    print("scenes/" + name)

def main():
    body(os.path.join(HERE, "models/figura.glb"), "", (1.0, 1.0), False, [[0.20, 0.45, 0.80, 1], [0.93, 0.78, 0.65, 1], [0.25, 0.25, 0.30, 1], [0.15, 0.12, 0.10, 1]])
    body(os.path.join(HERE, "models/figura_alta.glb"), "mixamorig:", (1.08, 1.22), True, [[0.85, 0.35, 0.25, 1], [0.70, 0.52, 0.40, 1], [0.30, 0.35, 0.25, 1], [0.12, 0.12, 0.12, 1]])
    clips_file(os.path.join(HERE, "animacoes/base.glb"), {"parado": (idle, 2.0), "andar": (walk, 1.0), "sentado": (seated, 2.5)})
    clips_file(os.path.join(HERE, "animacoes/alegre.glb"), {
        "parado": (lambda t: idle(t, f=1.0, arm_out=40, elbow=60, sway=6, bob=0.05), 1.0),
        "andar": (lambda t: walk(t, f=1.3, swing=32, arms=50, elbow=55, lean=-4, bob=0.06), 1 / 1.3)})
    clips_file(os.path.join(HERE, "animacoes/cansado.glb"), {
        "parado": (lambda t: idle(t, f=0.3, arm_out=2, elbow=4, sway=1, slump=18), 1 / 0.3),
        "andar": (lambda t: walk(t, f=0.7, swing=14, arms=6, elbow=5, lean=22, bob=0.015), 1 / 0.7)})

    hand = [{"bone": "RightHand", "target": "punho"}]
    feet = [{"bone": "LeftFoot"}, {"bone": "RightFoot"}]
    main_objs = LIGHTS + [
        obj("rampa", box("#8a8f96", (3.2, 0.2, 2.4), True), (RAMP_X, 0.45, 0.0), (0, 0, RAMP)),
        figure("na_rampa_com_ik", "parado", (-1.0, ramp_y(-1.0), -0.3), ik=feet),
        figure("na_rampa_sem_ik", "parado", (-1.9, ramp_y(-1.9), -0.3)),
        figure("subindo_com_ik", "andar", (-1.45, ramp_y(-1.45), 0.75), (0, -90, 0), ik=feet),
        obj("banco", box("#6b5440", (0.5, 0.5, 0.5), True), (1.0, 0.25, 0.05)),
        figure("sentada", "sentado", (1.0, 0.0, 0.0), ik=hand),
        obj("manivela", {"script": {"path": "scripts/manivela.rhai"}}, (1.22, 0.8, -0.30)),
        obj("manivela_eixo", box("#30343a", (0.04, 0.3, 0.04), shape="cylinder"), (0.12, 0, 0), (0, 0, 90), parent="manivela"),
        obj("manivela_braco", box("#c0c4ca", (0.04, 0.14, 0.04)), (0, 0.07, 0), parent="manivela"),
        obj("punho", box("#e0a030", (0.07, 0.07, 0.07), shape="sphere"), (-0.05, 0.14, 0), parent="manivela"),
        obj("camera", {"camera": {"fov": 45}, "script": {"path": "scripts/camera.rhai"}}, (0.0, 1.35, -3.8), (-8, 180, 0)),
    ]
    scene("main", main_objs)
    for name, ik in (("multidao", True), ("multidao_sem_ik", False)):
        o = LIGHTS + [obj("camera", {"camera": {"fov": 50}, "script": {"path": "scripts/multidao.rhai"}}, (0, 4.2, -9.0), (-20, 180, 0))]
        for i in range(40):
            x, z = (i % 8) * 1.4 - 4.9, (i // 8) * 1.6 - 3.2
            o.append(figure(f"p{i}", ["parado", "andar"][i % 2], (x, 0, z), alta=i % 3 == 0, sets=True, ik=feet if ik and i % 4 == 0 else None))
        scene(name, o)
    # Medida de 30 personagens: as que andam sao movidas por scripts/trinta.rhai (a0..a17); as paradas sao b0..b11.
    cam30 = lambda script: obj("camera", {"camera": {"fov": 50}, **({"script": {"path": "scripts/trinta.rhai"}} if script else {})}, (0, 6.5, -11.0), (-28, 180, 0))
    scene("trinta_vazio", LIGHTS + [cam30(False)])
    for name, ik in (("trinta", False), ("trinta_ik", True)):
        o = LIGHTS + [cam30(True)]
        for i in range(18):
            r, n, k = (2.5, 8, i) if i < 8 else (4.0, 10, i - 8)
            a = 2 * math.pi * k / n
            o.append(figure(f"a{i}", "andar", (r * math.cos(a), 0, r * math.sin(a)), alta=i % 3 == 0, sets=True, ik=feet if ik else None))
        for i in range(12):
            o.append(figure(f"b{i}", "parado", ((i % 4) - 1.5, 0, (i // 4) - 1.0), alta=i % 3 == 1, sets=True, ik=feet if ik else None))
        scene(name, o)

if __name__ == "__main__":
    main()
