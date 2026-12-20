"""Cena de teste neutra da animacao: retarget, conjuntos trocaveis e IK de 2 ossos.
Gera (feitos de caixas, sem desenho):
- models/figure.glb: boneco com esqueleto de 16 ossos (nomes simples: Hips, LeftArm...), sem animacao propria;
- models/figure_tall.glb: outro esqueleto (prefixo "mixamorig:", 20% mais alto, ossos com outros eixos);
- animations/base.glb: so ossos e animacoes (parado, andar, sentado), do esqueleto da figura;
- animations/happy.glb e animations/tired.glb: conjuntos com outro "parado" e outro "andar";
e as cenas:
- main: figura sentada com a mao presa a uma manivela que gira, duas na rampa (com e sem IK nos pes) e uma
  andando rampa acima;
- crowd / crowd_no_ik: 40 figuras dos 2 corpos com as mesmas animacoes, trocando de conjunto pelo script;
- thirty / thirty_ik / thirty_empty: medida de 30 personagens animados (docs/BENCH.md). 18 andam em dois circulos e
  12 ficam paradas no meio, com sombra e troca de conjunto a cada 2,5 s; _ik poe IK nos pes de todas; _vazio e o
  mesmo cenario sem ninguem (a base da conta).
Animator (peca U2):
- animations/locomotion.glb: idle, walk, run, walk_left, walk_right, walk_back, wave (so o braco direito) e jump
  (uma vez, sem repetir);
- models/face.glb: cabeca de caixa sem esqueleto com dois blend shapes (smile, blink) e a animacao "blink", que
  move os pesos;
- animator: uma figura com maquina de estados (blend 1D parado/andar/correr pela velocidade, 2D de lado e de costas,
  pulo por gatilho, eventos de passo e camada do braco com mascara), uma que anda com root motion (walk_forward
  leva o quadril 1,4 m para a frente por volta) e tres cabecas (peso de partida + script, timeline e animator);
- faces: tres cabecas de perto com o sorriso em 0, 50% e 100% (foto do blend shape);
- ragdoll_animator: figura com animator e root motion que cai como ragdoll e levanta andando;
- thirty_animator: as 30 figuras da medida, cada uma com animator (blend 1D e camada do braco);
- animators/hero.animator.json e animators/crowd.animator.json: os animators em arquivo do projeto (controller),
  o segundo dividido pelas 30 figuras; o andarilho e as cabecas tem o animator dentro da cena.
Bones that sway by themselves (`spring_bones`):
- models/strands.glb: a head of boxes on a stand, with a tail of 6 bones and two strands of 3; animations/strands.glb
  turns the head ("shake");
- models/antenna.glb: three rods one on top of the other, pieces without a skeleton;
- springs: one head that shakes, one that goes from side to side, one that stands still, and the antenna on a cart that
  brakes; scripts/springs.rhai moves them and turns the wind on.
Things held by bones (`bone_attachment`):
- held: a figure that waves, with a hat on the head and a stick in the hand (the stick inside an object that follows the
  hand), and a figure that walks, with a cap whose bone is written with the prefix of Mixamo.
Layers that add (`additive` in a layer of the animator):
- animations/layers.glb: "look" (the head turns from side to side), "nod" (the head nods and the left arm swings, counted
  from a first frame that is not the rest pose, and the hips move), "both" (what the two make together, worked out
  here) and "neck" (the same, with the nod only from the neck up);
- additive: "plain" plays "both", "layered" plays "look" with "nod" in a layer that adds, "alone" plays "look", "neck"
  plays "neck" and "masked" plays "look" with "nod" in a layer that adds with the mask ["Neck"]; small boxes on the heads
  and on the left hands show where the bones are.
Small on screen, fewer poses:
- crowd_far: 12 figures that walk in four rows, at 6, 16, 32 and 60 m from the camera (each row a little wider), two of
  each row by `model.animation` and one by the animator; boxes follow a hand of a near one and of two of the farthest.
Rodar: python3 test_scenes/animation/generate.py"""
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
        j["asset"] = {"version": "2.0", "generator": "forja test_scenes/animation/generate.py"}
        j["buffers"] = [{"byteLength": len(s.buf)}]
        j["bufferViews"], j["accessors"] = s.views, s.accs
        js = json.dumps(j, separators=(",", ":")).encode()
        while len(js) % 4: js += b" "
        out = struct.pack("<III", 0x46546C67, 2, 12 + 8 + len(js) + 8 + len(s.buf)) + struct.pack("<II", len(js), 0x4E4F534A) + js + struct.pack("<II", len(s.buf), 0x004E4942) + bytes(s.buf)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        open(path, "wb").write(out)
        print(os.path.relpath(path, HERE), len(out) // 1024, "KB")

def skeleton(prefix="", grow=(1.0, 1.0), twist=False, bones=BONES):
    """Nos do esqueleto: (nome, pai, giro de descanso no mundo, posicao no mundo). `twist` monta cada osso com outro
    eixo (como outros programas fazem), sem mudar a forma."""
    out = []
    for i, (n, p, pos, *_r) in enumerate(bones):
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

def body(path, prefix, grow, twist, colors, bones=BONES):
    sk = skeleton(prefix, grow, twist, bones)
    nodes, idx = nodes_of(sk, "Figura")
    g = Glb()
    parts = {m: ([], [], [], []) for m in range(4)}  # posicao, normal, junta, indice
    for j, (n, _p, pos, center, size, m) in enumerate(bones):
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

def side(t, d):
    """Passo de lado: as pernas abrem e fecham, o quadril balanca para o lado `d` (1 = direita)."""
    a = math.sin(2 * math.pi * t)
    k = lambda ph: max(0.0, math.sin(2 * math.pi * t + ph))
    return {
        "Hips": euler(z=-3 * a * d), "Spine": euler(z=2 * a * d), "Head": euler(y=-10 * d),
        "LeftUpLeg": euler(z=-20 * k(0)), "RightUpLeg": euler(z=20 * k(math.pi)),
        "LeftLeg": euler(x=-8 - 20 * k(0)), "RightLeg": euler(x=-8 - 20 * k(math.pi)),
        "LeftArm": euler(z=-10, x=3), "RightArm": euler(z=10, x=3), "LeftForeArm": euler(x=12), "RightForeArm": euler(x=12),
        "_hips": (0.04 * a * d, 0.95 - 0.02 * abs(a), 0),
    }
def wave(t):
    """So o braco direito: sobe de lado e acena com o antebraco."""
    return {"RightArm": euler(z=150), "RightForeArm": euler(z=25 * math.sin(2 * math.pi * 2 * t)), "RightHand": euler(z=10 * math.sin(2 * math.pi * 2 * t + 1))}
def jump(t):
    """0,8 s: agacha, sobe com as pernas dobradas e cai agachando."""
    up = max(0.0, math.sin(math.pi * (t - 0.2) / 0.45)) if 0.2 <= t <= 0.65 else 0.0
    crouch = max(0.0, 1 - abs(t - 0.12) / 0.12) + max(0.0, 1 - abs(t - 0.72) / 0.08)
    bend = 50 * crouch + 60 * up
    return {
        "Spine": euler(x=10 * crouch), "Head": euler(x=-5 * crouch),
        "LeftUpLeg": euler(x=bend), "RightUpLeg": euler(x=bend), "LeftLeg": euler(x=-1.6 * bend), "RightLeg": euler(x=-1.6 * bend),
        "LeftFoot": euler(x=0.6 * bend), "RightFoot": euler(x=0.6 * bend),
        "LeftArm": euler(z=-20 - 120 * up), "RightArm": euler(z=20 + 120 * up), "LeftForeArm": euler(x=20), "RightForeArm": euler(x=20),
        "_hips": (0, 0.95 - 0.18 * crouch + 0.45 * up, 0),
    }

def look(t):
    """The head turns from side to side in 2 s; the hips stay where they are."""
    return {"Head": euler(y=35 * math.sin(math.pi * t)), "_hips": (0, 0.95, 0)}
def nod(t):
    """For a layer that adds: the head nods and the left arm swings from a first frame that is not the rest pose, and
    the hips go a little to the side and up."""
    a = math.sin(2 * math.pi * t)
    return {"Head": euler(x=12 + 18 * a), "LeftArm": euler(z=-50 - 20 * a), "_hips": (0.08 * a, 0.95 + 0.03 * a, 0)}
def both(t):
    """What "nod" added to "look" gives: the turn of the nod since its first frame, put before the turn of the look; the
    arm of the nod (the look does not move it); the hips of the look plus how far the nod moved them."""
    n, n0, l = nod(t % 1.0), nod(0.0), look(t)
    return {"Head": qmul(qmul(n["Head"], qinv(n0["Head"])), l["Head"]), "LeftArm": n["LeftArm"],
            "_hips": tuple(l["_hips"][i] + n["_hips"][i] - n0["_hips"][i] for i in range(3))}
def neck(t):
    """"both" with the nod only from the neck up (a layer with the mask ["Neck"]): the arm and the hips of the look."""
    return {"Head": both(t)["Head"], "_hips": look(t)["_hips"]}

def face(path):
    """Cabeca de caixa (sem esqueleto) com os blend shapes smile (a metade de baixo abre) e blink (o topo desce), e a
    animacao "blink" que fecha e abre o topo uma vez por segundo."""
    g = Glb()
    P, N, I = [], [], []
    h = 0.15
    for ax in range(3):
        for sgn in (-1, 1):
            nrm = [0, 0, 0]; nrm[ax] = sgn
            u, v = [a for a in range(3) if a != ax]
            base = len(P)
            for du, dv in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                p = [0, 0, 0]; p[ax] = sgn * h; p[u] = du * h; p[v] = dv * h
                P.append(tuple(p)); N.append(tuple(nrm))
            flip = (sgn > 0) != ((u, v) in ((1, 2), (2, 0), (0, 1)))
            for a, b, d in [(0, 1, 2), (0, 2, 3)]: I += [base + a, base + d, base + b] if flip else [base + a, base + b, base + d]
    smile = [((0.06 if p[0] > 0 else -0.06), 0.02, 0.0) if p[1] < 0 else (0.0, 0.0, 0.0) for p in P]
    blink = [(0.0, -0.12, 0.0) if p[1] > 0 else (0.0, 0.0, 0.0) for p in P]
    mm = lambda L: ([min(p[i] for p in L) for i in range(3)], [max(p[i] for p in L) for i in range(3)])
    prim = {"attributes": {"POSITION": g.acc(P, "<3f", "VEC3", 5126, 34962, mm(P)), "NORMAL": g.acc(N, "<3f", "VEC3", 5126, 34962)},
            "indices": g.acc(I, "<H", "SCALAR", 5123, 34963), "material": 0,
            "targets": [{"POSITION": g.acc(smile, "<3f", "VEC3", 5126, 34962, mm(smile))}, {"POSITION": g.acc(blink, "<3f", "VEC3", 5126, 34962, mm(blink))}]}
    times = [i / 30 for i in range(31)]
    shut = lambda t: max(0.0, 1 - abs(t - 0.5) / 0.15)
    inp = g.acc(times, "<f", "SCALAR", 5126, None, ([0.0], [1.0]))
    out = g.acc([w for t in times for w in (0.0, shut(t))], "<f", "SCALAR", 5126)
    anim = {"name": "blink", "channels": [{"sampler": 0, "target": {"node": 0, "path": "weights"}}], "samplers": [{"input": inp, "output": out, "interpolation": "LINEAR"}]}
    mats = [{"name": "pele", "pbrMetallicRoughness": {"baseColorFactor": [0.93, 0.78, 0.65, 1], "metallicFactor": 0.0, "roughnessFactor": 0.6}}]
    g.write(path, {"scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"name": "Face", "mesh": 0}],
                   "meshes": [{"name": "Face", "primitives": [prim], "weights": [0.0, 0.0], "extras": {"targetNames": ["smile", "blink"]}}], "materials": mats, "animations": [anim]})

def clips_file(path, clips, once=(), bones=BONES):
    """`once`: animacoes que tocam uma vez (a ultima pose nao volta para a primeira)."""
    sk = skeleton(bones=bones)
    nodes, idx = nodes_of(sk, "Armature")
    g = Glb()
    anims = []
    for name, (fn, secs) in clips.items():
        n = int(secs * 30)
        times = [i / 30 for i in range(n + 1)]
        frames = [fn(min(t, secs) if name in once else t % secs) for t in times]
        if name not in once: frames[-1] = frames[0]
        inp = g.acc(times, "<f", "SCALAR", 5126, None, ([0.0], [times[-1]]))
        ch, sm = [], []
        for bone in (b[0] for b in bones):
            if bone not in frames[0]: continue
            sm.append({"input": inp, "output": g.acc([f[bone] for f in frames], "<4f", "VEC4", 5126), "interpolation": "LINEAR"})
            ch.append({"sampler": len(sm) - 1, "target": {"node": idx[bone], "path": "rotation"}})
        if "_hips" in frames[0]:
            sm.append({"input": inp, "output": g.acc([f["_hips"] for f in frames], "<3f", "VEC3", 5126), "interpolation": "LINEAR"})
            ch.append({"sampler": len(sm) - 1, "target": {"node": idx["Hips"], "path": "translation"}})
        anims.append({"name": name, "channels": ch, "samplers": sm})
    g.write(path, {"scene": 0, "scenes": [{"nodes": [0]}], "nodes": nodes, "animations": anims})

# ---------------------------------------------------------------- ossos que balancam
STRANDS = [("Stand", None, (0, 0, 0), (0, 0.5, 0), (0.06, 1.0, 0.06), 2), ("Head", "Stand", (0, 1.0, 0), (0, 0.15, 0), (0.26, 0.30, 0.26), 1)]
for k in range(6):  # tail: from the back of the head, going away and a little down
    STRANDS.append((f"Tail{k + 1}", f"Tail{k}" if k else "Head", (0, 1.20 - 0.03 * k, 0.13 + 0.12 * k), (0, -0.015, 0.06), (0.09 - 0.011 * k, 0.09 - 0.011 * k, 0.115), 0))
for way, sx in (("Left", -1), ("Right", 1)):  # strands: from the top, hanging along the head
    for k in range(3):
        STRANDS.append((f"{way}Strand{k + 1}", f"{way}Strand{k}" if k else "Head", (0.155 * sx, 1.27 - 0.13 * k, -0.04), (0, -0.065, 0), (0.045 - 0.008 * k, 0.125, 0.10 - 0.02 * k), 0))
def shake(t):
    """The head says no, twice in a second."""
    return {"Head": euler(y=38 * math.sin(2 * math.pi * 2 * t), x=6 * math.sin(2 * math.pi * t))}
def antenna(path):
    """A plate and three rods, each one inside the other, with the origin at its foot."""
    g = Glb()
    nodes, meshes = [{"name": "Plate", "mesh": 0, "children": [1]}], []
    for k, (size, up) in enumerate([((0.5, 0.12, 0.3), 0.06)] + [((0.035 - 0.008 * r, 0.3, 0.035 - 0.008 * r), 0.15) for r in range(3)]):
        P, N, I = [], [], []
        for ax in range(3):
            for sgn in (-1, 1):
                nrm = [0, 0, 0]; nrm[ax] = sgn
                u, v = [a for a in range(3) if a != ax]
                base = len(P)
                for du, dv in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                    q = [0, up, 0]; q[ax] += sgn * size[ax] / 2; q[u] += du * size[u] / 2; q[v] += dv * size[v] / 2
                    P.append(tuple(q)); N.append(tuple(nrm))
                flip = (sgn > 0) != ((u, v) in ((1, 2), (2, 0), (0, 1)))
                for a, b, d in [(0, 1, 2), (0, 2, 3)]: I += [base + a, base + d, base + b] if flip else [base + a, base + b, base + d]
        mm = ([min(p[i] for p in P) for i in range(3)], [max(p[i] for p in P) for i in range(3)])
        meshes.append({"name": f"Piece{k}", "primitives": [{"attributes": {"POSITION": g.acc(P, "<3f", "VEC3", 5126, 34962, mm), "NORMAL": g.acc(N, "<3f", "VEC3", 5126, 34962)},
                       "indices": g.acc(I, "<H", "SCALAR", 5123, 34963), "material": min(k, 1)}]})
        if k:
            n = {"name": f"Rod{k}", "mesh": k, "translation": [0, 0.12 if k == 1 else 0.3, 0]}
            if k < 3: n["children"] = [k + 1]
            nodes.append(n)
    mats = [{"name": c, "pbrMetallicRoughness": {"baseColorFactor": v, "metallicFactor": 0.0, "roughnessFactor": 0.5}} for c, v in (("plate", [0.25, 0.28, 0.33, 1]), ("rod", [0.9, 0.55, 0.15, 1]))]
    g.write(path, {"scene": 0, "scenes": [{"nodes": [0]}], "nodes": nodes, "meshes": meshes, "materials": mats})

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
FIG = {"path": "models/figure.glb", "animations_from": ["animations/base.glb"]}
SETS = {"alegre": "animations/happy.glb", "cansado": "animations/tired.glb"}
def figure(id, anim, pos, rot=None, alta=False, ik=None, sets=False):
    m = dict(FIG, animation=anim)
    if alta: m["path"] = "models/figure_tall.glb"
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
    body(os.path.join(HERE, "models/figure.glb"), "", (1.0, 1.0), False, [[0.20, 0.45, 0.80, 1], [0.93, 0.78, 0.65, 1], [0.25, 0.25, 0.30, 1], [0.15, 0.12, 0.10, 1]])
    body(os.path.join(HERE, "models/figure_tall.glb"), "mixamorig:", (1.08, 1.22), True, [[0.85, 0.35, 0.25, 1], [0.70, 0.52, 0.40, 1], [0.30, 0.35, 0.25, 1], [0.12, 0.12, 0.12, 1]])
    clips_file(os.path.join(HERE, "animations/base.glb"), {"parado": (idle, 2.0), "andar": (walk, 1.0), "sentado": (seated, 2.5)})
    clips_file(os.path.join(HERE, "animations/happy.glb"), {
        "parado": (lambda t: idle(t, f=1.0, arm_out=40, elbow=60, sway=6, bob=0.05), 1.0),
        "andar": (lambda t: walk(t, f=1.3, swing=32, arms=50, elbow=55, lean=-4, bob=0.06), 1 / 1.3)})
    clips_file(os.path.join(HERE, "animations/tired.glb"), {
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
        obj("manivela", {"script": {"path": "scripts/crank.rhai"}}, (1.22, 0.8, -0.30)),
        obj("manivela_eixo", box("#30343a", (0.04, 0.3, 0.04), shape="cylinder"), (0.12, 0, 0), (0, 0, 90), parent="manivela"),
        obj("manivela_braco", box("#c0c4ca", (0.04, 0.14, 0.04)), (0, 0.07, 0), parent="manivela"),
        obj("punho", box("#e0a030", (0.07, 0.07, 0.07), shape="sphere"), (-0.05, 0.14, 0), parent="manivela"),
        obj("camera", {"camera": {"fov": 45}, "script": {"path": "scripts/camera.rhai"}}, (0.0, 1.35, -3.8), (-8, 180, 0)),
    ]
    scene("main", main_objs)
    for name, ik in (("crowd", True), ("crowd_no_ik", False)):
        o = LIGHTS + [obj("camera", {"camera": {"fov": 50}, "script": {"path": "scripts/crowd.rhai"}}, (0, 4.2, -9.0), (-20, 180, 0))]
        for i in range(40):
            x, z = (i % 8) * 1.4 - 4.9, (i // 8) * 1.6 - 3.2
            o.append(figure(f"p{i}", ["parado", "andar"][i % 2], (x, 0, z), alta=i % 3 == 0, sets=True, ik=feet if ik and i % 4 == 0 else None))
        scene(name, o)
    # Medida de 30 personagens: as que andam sao movidas por scripts/thirty.rhai (a0..a17); as paradas sao b0..b11.
    cam30 = lambda script: obj("camera", {"camera": {"fov": 50}, **({"script": {"path": "scripts/thirty.rhai"}} if script else {})}, (0, 6.5, -11.0), (-28, 180, 0))
    scene("thirty_empty", LIGHTS + [cam30(False)])
    for name, ik in (("thirty", False), ("thirty_ik", True)):
        o = LIGHTS + [cam30(True)]
        for i in range(18):
            r, n, k = (2.5, 8, i) if i < 8 else (4.0, 10, i - 8)
            a = 2 * math.pi * k / n
            o.append(figure(f"a{i}", "andar", (r * math.cos(a), 0, r * math.sin(a)), alta=i % 3 == 0, sets=True, ik=feet if ik else None))
        for i in range(12):
            o.append(figure(f"b{i}", "parado", ((i % 4) - 1.5, 0, (i // 4) - 1.0), alta=i % 3 == 1, sets=True, ik=feet if ik else None))
        scene(name, o)

    # Animator (U2).
    clips_file(os.path.join(HERE, "animations/locomotion.glb"), {
        "idle": (idle, 2.0), "walk": (walk, 1.0), "run": (lambda t: walk(t, f=1.6, swing=42, arms=40, elbow=70, lean=12, bob=0.06), 1 / 1.6),
        "walk_left": (lambda t: side(t, -1), 1.0), "walk_right": (lambda t: side(t, 1), 1.0), "walk_back": (lambda t: walk(1.0 - t, lean=-3), 1.0),
        "wave": (wave, 1.0), "jump": (jump, 0.8),
        # Root motion: o quadril anda 1,4 m para a frente (-Z) por volta, como uma animacao do Mixamo sem "In Place".
        "walk_forward": (lambda t: dict(walk(t), _hips=(0, walk(t)["_hips"][1], -1.4 * t)), 1.0)}, once=("jump",))
    face(os.path.join(HERE, "models/face.glb"))
    LOCO = {"path": "models/figure.glb", "animations_from": ["animations/locomotion.glb"]}
    arms = {"name": "arms", "mask": ["RightArm"], "states": [{"name": "none"}, {"name": "wave", "clip": "wave"}],
            "transitions": [{"from": "none", "to": "wave", "conditions": [{"param": "wave"}], "fade": 0.3},
                            {"from": "wave", "to": "none", "conditions": [{"param": "wave", "op": "not"}], "fade": 0.3}]}
    hero = {
        "parameters": [{"name": "speed"}, {"name": "side"}, {"name": "forward"}, {"name": "strafe", "kind": "bool"},
                       {"name": "jump", "kind": "trigger"}, {"name": "wave", "kind": "bool"}],
        "layers": [
            {"name": "base", "states": [
                {"name": "move", "position": [0, 0], "events": [{"time": 0.25, "name": "footstep"}, {"time": 0.75, "name": "footstep"}],
                 "blend": {"x": "speed", "clips": [{"clip": "idle", "x": 0}, {"clip": "walk", "x": 1.5}, {"clip": "run", "x": 4}]}},
                {"name": "strafe", "position": [240, 0], "blend": {"x": "side", "y": "forward", "clips": [
                    {"clip": "idle"}, {"clip": "walk", "y": 1}, {"clip": "walk_back", "y": -1}, {"clip": "walk_left", "x": -1}, {"clip": "walk_right", "x": 1}]}},
                {"name": "jump", "clip": "jump", "looped": False, "position": [120, 140], "events": [{"time": 0.2, "name": "takeoff"}]}],
             "transitions": [
                {"from": "*", "to": "jump", "conditions": [{"param": "jump"}], "fade": 0.1},
                {"from": "jump", "to": "move", "exit_time": 1.0, "fade": 0.2},
                {"from": "move", "to": "strafe", "conditions": [{"param": "strafe"}], "fade": 0.3},
                {"from": "strafe", "to": "move", "conditions": [{"param": "strafe", "op": "not"}], "fade": 0.3}]},
            arms]}
    faces = [
        obj("rosto_script", {"model": {"path": "models/face.glb", "blend_shapes": {"smile": 0.6}}}, (-0.8, 1.6, 0.6)),
        obj("rosto_timeline", {"model": {"path": "models/face.glb"}, "timeline": {"looped": True, "shapes": [
            {"name": "smile", "keys": [{"time": 0, "value": 0}, {"time": 1, "value": 1}, {"time": 2, "value": 0}]}]}}, (0.0, 1.6, 0.6)),
        obj("rosto_animator", {"model": {"path": "models/face.glb"}, "animator": {"layers": [{"name": "base", "states": [{"name": "blink", "clip": "blink"}]}]}}, (0.8, 1.6, 0.6)),
    ]
    def animator_file(name, a):
        os.makedirs(os.path.join(HERE, "animators"), exist_ok=True)
        json.dump(a, open(os.path.join(HERE, "animators", name + ".animator.json"), "w"), indent=1, ensure_ascii=False)
        print("animators/" + name)
        return {"controller": f"animators/{name}.animator.json"}
    scene("animator", LIGHTS + faces + [
        obj("heroi", {"model": LOCO, "animator": animator_file("hero", hero), "script": {"path": "scripts/hero.rhai"}}, (0, 0, 0)),
        obj("andarilho", {"model": LOCO, "animator": {"root_motion": True, "layers": [{"name": "base", "states": [{"name": "walk", "clip": "walk_forward"}]}]}}, (1.6, 0, 1.5), (0, 90, 0)),
        obj("camera", {"camera": {"fov": 45}}, (0.0, 1.3, -4.2), (-6, 180, 0)),
    ])
    # Ragdoll + animator com root motion: anda, cai com um empurrao, levanta e volta a andar.
    walker = {"root_motion": True, "layers": [{"name": "base", "states": [{"name": "walk", "clip": "walk_forward",
              "events": [{"time": 0.25, "name": "footstep"}, {"time": 0.75, "name": "footstep"}]}]}]}
    scene("ragdoll_animator", LIGHTS + [
        obj("caminhante", {"model": LOCO, "animator": walker, "ragdoll": {}, "script": {"path": "scripts/ragdoll_walker.rhai"}}, (3.0, 0, 0), (0, 90, 0)),
        obj("camera", {"camera": {"fov": 50}}, (0.0, 1.6, -6.5), (-8, 180, 0)),
    ])
    # Foto de perto do blend shape smile em 0, 50% e 100%.
    scene("faces", LIGHTS + [obj(f"smile_{int(w * 100)}", {"model": {"path": "models/face.glb", "blend_shapes": {"smile": w}}}, (x, 1.0, 0.0), (0, 180, 0))
                             for x, w in ((0.45, 0.0), (0.0, 0.5), (-0.45, 1.0))] + [obj("camera", {"camera": {"fov": 30}}, (0.0, 1.05, -1.6), (-2, 180, 0))])
    # Medida: as mesmas 30 figuras de thirty, cada uma com animator (blend 1D pela velocidade e camada do braco).
    crowd = {"parameters": [{"name": "speed"}, {"name": "wave", "kind": "bool"}], "layers": [
        {"name": "base", "states": [{"name": "move", "blend": {"x": "speed", "clips": [{"clip": "idle", "x": 0}, {"clip": "walk", "x": 1.5}, {"clip": "run", "x": 4}]}}]},
        arms]}
    crowd = animator_file("crowd", crowd)
    o = LIGHTS + [obj("camera", {"camera": {"fov": 50}, "script": {"path": "scripts/thirty_animator.rhai"}}, (0, 6.5, -11.0), (-28, 180, 0))]
    for i in range(18):
        r, n, k = (2.5, 8, i) if i < 8 else (4.0, 10, i - 8)
        a = 2 * math.pi * k / n
        m = dict(LOCO, path="models/figure_tall.glb" if i % 3 == 0 else LOCO["path"])
        o.append(obj(f"a{i}", {"model": m, "animator": crowd}, (r * math.cos(a), 0, r * math.sin(a))))
    for i in range(12):
        m = dict(LOCO, path="models/figure_tall.glb" if i % 3 == 1 else LOCO["path"])
        o.append(obj(f"b{i}", {"model": m, "animator": crowd}, ((i % 4) - 1.5, 0, (i // 4) - 1.0)))
    scene("thirty_animator", o)

    # Bones that sway by themselves.
    body(os.path.join(HERE, "models/strands.glb"), "", (1.0, 1.0), False, [[0.72, 0.30, 0.16, 1], [0.93, 0.78, 0.65, 1], [0.30, 0.32, 0.36, 1], [0.15, 0.12, 0.10, 1]], STRANDS)
    clips_file(os.path.join(HERE, "animations/strands.glb"), {"shake": (shake, 1.0), "still": (lambda t: {"Head": (0, 0, 0, 1)}, 1.0)}, bones=STRANDS)
    antenna(os.path.join(HERE, "models/antenna.glb"))
    sway = {"chains": [{"bone": "Tail1", "stiffness": 0.38, "wind": 0.5}, {"bone": "Tail4", "stiffness": 0.28, "damping": 0.2, "wind": 1.0},
                       {"bone": "LeftStrand1", "stiffness": 0.3, "gravity": 0.3, "wind": 0.8, "radius": 0.025}, {"bone": "RightStrand1", "stiffness": 0.3, "gravity": 0.3, "wind": 0.8, "radius": 0.025}],
            "colliders": [{"bone": "Head", "radius": 0.13, "offset": [0, 0.15, 0]}]}
    head = lambda clip: {"path": "models/strands.glb", "animations_from": ["animations/strands.glb"], "animation": clip}
    scene("springs", LIGHTS + [
        obj("shakes", {"model": head("shake"), "spring_bones": sway}, (-1.5, 0, 0), (0, -60, 0)),
        obj("goes", {"model": head("still"), "spring_bones": sway, "script": {"path": "scripts/springs.rhai"}}, (0, 0, 0), (0, -60, 0)),
        obj("still", {"model": head("still"), "spring_bones": sway}, (1.5, 0, 0), (0, -60, 0)),
        obj("cart", {"model": {"path": "models/antenna.glb"}, "spring_bones": {"chains": [{"bone": "Rod1", "stiffness": 0.7, "damping": 0.08}]}}, (0, 0.2, -1.4)),
        obj("camera", {"camera": {"fov": 45}}, (0.0, 1.3, -4.6), (-7, 180, 0)),
    ])

    # Things held by bones.
    loco = {"path": "models/figure.glb", "animations_from": ["animations/locomotion.glb"]}
    scene("held", LIGHTS + [
        obj("waves", {"model": dict(loco, animation="wave")}, (-0.6, 0, 0), (0, 180, 0)),
        obj("hat", dict(box("#2a2e36", (0.24, 0.1, 0.24), shape="cylinder"), bone_attachment={"bone": "Head", "offset": [0, 0.28, 0]}), parent="waves"),
        obj("hand", {"bone_attachment": {"bone": "RightHand", "offset": [0, -0.06, 0]}}, parent="waves"),
        obj("stick", box("#d9a441", (0.03, 0.03, 0.45)), (0, 0, 0.18), parent="hand"),
        obj("walks", {"model": dict(loco, animation="walk")}, (0.6, 0, 0), (0, 150, 0)),
        obj("cap", dict(box("#b23a2e", (0.22, 0.08, 0.22), shape="cylinder"), bone_attachment={"bone": "mixamorig:Head", "offset": [0, 0.27, 0], "rotation": [-10, 0, 0]}), parent="walks"),
        obj("camera", {"camera": {"fov": 40}}, (0.0, 1.3, -3.6), (-6, 180, 0)),
    ])

    # Layers that add.
    clips_file(os.path.join(HERE, "animations/layers.glb"), {"look": (look, 2.0), "nod": (nod, 1.0), "both": (both, 2.0), "neck": (neck, 2.0)})
    lay = {"path": "models/figure.glb", "animations_from": ["animations/layers.glb"]}
    base = lambda clip: {"name": "base", "states": [{"name": clip, "clip": clip}]}
    def probes(fig, color):
        return [obj(fig + "_head", dict(box(color, (0.05, 0.05, 0.05)), bone_attachment={"bone": "Head", "offset": [0, 0.2, 0.15]}), parent=fig),
                obj(fig + "_hand", dict(box(color, (0.05, 0.05, 0.05)), bone_attachment={"bone": "LeftHand", "offset": [0, -0.08, 0]}), parent=fig)]
    adds = lambda **kw: dict({"name": "nod", "additive": True, "states": [{"name": "nod", "clip": "nod"}]}, **kw)
    scene("additive", LIGHTS + [
        obj("plain", {"model": lay, "animator": {"layers": [base("both")]}}, (2.4, 0, 0), (0, 180, 0)),
        obj("layered", {"model": lay, "animator": {"layers": [base("look"), adds()]}}, (1.2, 0, 0), (0, 180, 0)),
        obj("alone", {"model": lay, "animator": {"layers": [base("look")]}}, (0, 0, 0), (0, 180, 0)),
        obj("masked", {"model": lay, "animator": {"layers": [base("look"), adds(mask=["Neck"])]}}, (-1.2, 0, 0), (0, 180, 0)),
        obj("neck", {"model": lay, "animator": {"layers": [base("neck")]}}, (-2.4, 0, 0), (0, 180, 0)),
        *probes("plain", "#d9a441"), *probes("layered", "#3a8fd9"), *probes("alone", "#b23a2e"), *probes("masked", "#3a8fd9"), *probes("neck", "#d9a441"),
        obj("camera", {"camera": {"fov": 45}}, (0.0, 1.1, -5.6), (-3, 180, 0)),
    ])

    # Small on screen, fewer poses.
    walker = {"layers": [{"name": "base", "states": [{"name": "walk", "clip": "walk"}]}]}
    rows = []
    for row, z in (("near", 0), ("mid", 10), ("far", 26), ("tiny", 54)):
        for i, x in enumerate((-1.5, 0.0, 1.5)):
            c = {"model": dict(lay, path="models/figure.glb", animations_from=["animations/locomotion.glb"], animation="walk")} if i < 2 else \
                {"model": dict(lay, animations_from=["animations/locomotion.glb"]), "animator": walker}
            rows.append(obj(f"{row}{i}", c, (x * (1 + z / 12), 0, z), (0, 180, 0)))
    hands = [obj(f + "_hand", dict(box("#d9a441", (0.06, 0.06, 0.06)), bone_attachment={"bone": "LeftHand"}), parent=f) for f in ("near0", "tiny0", "tiny2")]
    scene("crowd_far", [LIGHTS[0], obj("piso", box("#4a4d52", (240, 1, 240), True, "plane"))] + rows + hands + [
        obj("camera", {"camera": {"fov": 50}}, (0.0, 1.6, -6.0), (0, 180, 0))])

if __name__ == "__main__":
    main()
