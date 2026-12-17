"""Gera as cenas de prova do shader do projeto (peca 5). Rode na pasta testes/shader: python3 gerar.py"""
import json, math

def obj(id, pos=None, rot=None, **comps):
    o = {"id": id}
    if pos: o["position"] = pos
    if rot: o["rotation"] = rot
    o["components"] = comps
    return o

def mesh(shape, size, color="#ffffff", **kw): return dict(shape=shape, size=size, color=color, **kw)
def sh(path, **params):
    d = {"path": f"shaders/{path}.wgsl"}
    if params: d["params"] = params
    return d

sol = obj("sol", rot=[-40, 35, 0], light={"kind": "directional", "intensity": 9000, "shadows": True})
cam = lambda p, r: obj("camera", pos=p, rot=r, camera={"fov": 50})

def save(name, objs, settings=None):
    s = {"objects": objs}
    if settings: s["settings"] = settings
    json.dump(s, open(f"scenes/{name}.scene.json", "w"), indent=1, ensure_ascii=False)

# Vitrine: os seis exemplos juntos, mais uma esfera comum para comparar.
save("main", [
    obj("ceu", mesh=mesh("sphere", [300, 300, 300]), shader=sh("sky", nuvens=0.55)),
    obj("piso", mesh=mesh("plane", [16, 1, 16]), shader=sh("reflection", chao="#77706a", tamanho=0.2)),
    obj("agua", pos=[-4.2, 0.02, -2.5], mesh=mesh("plane", [5, 1, 4]), shader=sh("water")),
    obj("pintura", pos=[-0.6, 0.75, -0.5], mesh=mesh("sphere", [1.4, 1.4, 1.4]), shader=sh("sparkle_paint")),
    obj("pulsa", pos=[1.4, 0.5, -1.2], mesh=mesh("box", [1, 1, 1]), shader=sh("pulse")),
    obj("comum", pos=[-2.6, 0.6, 1.2], mesh=mesh("sphere", [1.2, 1.2, 1.2], "#c0c4c8", roughness=0.4)),
    obj("personagem", pos=[3.6, 1, 0.8], mesh=mesh("capsule", [0.6, 2, 0.6], "#e0a040"), script={"path": "scripts/vitrine.rhai"}),
    obj("parede", pos=[3.6, 1.4, 2.6], mesh=mesh("box", [3.4, 2.8, 0.25]), shader=sh("see_through", raio=0.9, borda=0.35)),
    sol, cam([0.4, 3.4, 10], [-14, 0, 0]),
])

# Erro: o jogo comeca certo (o Jogar recusa cena com erro); o plano prova_erro.json troca o shader para o quebrado
# com o jogo rodando, como quem salva o arquivo errado. Ele fica xadrez e o Console mostra a linha; o vizinho segue.
save("erro", [
    obj("piso", mesh=mesh("plane", [10, 1, 10], "#8a8c90")),
    obj("quebrado", pos=[-1, 0.6, 0], mesh=mesh("box", [1.2, 1.2, 1.2]), shader=sh("pulse")),
    obj("certo", pos=[1, 0.6, 0], mesh=mesh("box", [1.2, 1.2, 1.2]), shader=sh("pulse")),
    sol, cam([0, 2, 5], [-15, 0, 0]),
])

# Custo: 200 objetos com shader do projeto contra os mesmos 200 com material comum.
def muitos(com):
    objs = [obj("piso", mesh=mesh("plane", [40, 1, 40], "#8a8c90"))]
    for i in range(200):
        x, z = (i % 20) * 1.6 - 15, (i // 20) * 1.6 - 14
        m = mesh("box" if i % 2 else "sphere", [1, 1, 1], "#%02x80c0" % (i % 256))
        o = obj(f"o{i}", pos=[x, 0.5, z], mesh=m)
        if com: o["components"]["shader"] = sh(["pulse", "sparkle_paint", "reflection", "water"][i % 4])
        objs.append(o)
    return objs + [sol, cam([0, 14, 22], [-35, 0, 0])]
save("muitos", muitos(True))
save("muitos_sem", muitos(False))
