"""Gera as cenas de prova do shader do projeto (peca 5; textura e sombra: fase 2, item 28). Rode na pasta test_scenes/shader: python3 generate.py"""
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
    obj("piso", mesh=mesh("plane", [16, 1, 16]), shader=sh("reflection", ground="#77706a", size=0.2)),
    obj("agua", pos=[-4.2, 0.02, -2.5], mesh=mesh("plane", [5, 1, 4]), shader=sh("water")),
    obj("pintura", pos=[-0.6, 0.75, -0.5], mesh=mesh("sphere", [1.4, 1.4, 1.4]), shader=sh("sparkle_paint")),
    obj("pulsa", pos=[1.4, 0.5, -1.2], mesh=mesh("box", [1, 1, 1]), shader=sh("pulse")),
    obj("comum", pos=[-2.6, 0.6, 1.2], mesh=mesh("sphere", [1.2, 1.2, 1.2], "#c0c4c8", roughness=0.4)),
    obj("personagem", pos=[3.6, 1, 0.8], mesh=mesh("capsule", [0.6, 2, 0.6], "#e0a040"), script={"path": "scripts/showcase.rhai"}),
    obj("parede", pos=[3.6, 1.4, 2.6], mesh=mesh("box", [3.4, 2.8, 0.25]), shader=sh("see_through", raio=0.9, borda=0.35)),
    sol, cam([0.4, 3.4, 10], [-14, 0, 0]),
])

# Late afternoon: the lake, the wet floor and the paint reflect the orange sky, and the sun only where it shines. The plain ball
# has the common material, to compare.
save("dusk", [
    cam([0, 1.7, 9], [-9, 0, 0]),
    obj("sun", rot=[-14, 150, 0], light={"kind": "directional", "intensity": 5000, "color": "#ffb070", "shadows": True}),
    obj("ground", mesh=mesh("plane", [40, 1, 40], "#5a544c")),
    obj("lake", pos=[-4.5, 0.02, -4], mesh=mesh("plane", [8, 1, 12]), shader=sh("water")),
    obj("wet", pos=[4.5, 0.02, -2], mesh=mesh("plane", [8, 1, 10]), shader=sh("reflection", ground="#4a4642", size=0.5)),
    obj("paint", pos=[0.2, 1.1, 1.5], mesh=mesh("sphere", [2, 2, 2]), shader=sh("sparkle_paint")),
    obj("plain", pos=[3.4, 0.8, 1], mesh=mesh("sphere", [1.4, 1.4, 1.4], "#8a1020", metallic=0, roughness=0.1)),
    obj("post", pos=[6, 1.5, -3], mesh=mesh("box", [0.5, 3, 0.5], "#d0c8b8")),
], {"sky": "gradient", "sky_color": "#3a2a5c", "horizon_color": "#ff9a50", "ambient_color": "#ffd0b0", "ambient_brightness": 250, "sky_light": 1})

# Erro: o jogo comeca certo (o Jogar recusa cena com erro); o plano proof_error.json troca o shader para o quebrado
# com o jogo rodando, como quem salva o arquivo errado. Ele fica xadrez e o Console mostra a linha; o vizinho segue.
save("error", [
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
save("many", muitos(True))
save("many_without", muitos(False))

# Fase 2, item 28: textura nos parametros e sombra do sol no shader do projeto. Piso de tabuas e parede de tijolos
# com o exemplo textured; o pilar e a bola (material comum) fazem sombra nos dois. O cubo azul comeca sem imagem e o
# script troca para tijolos; o plano proof_texture.json poe com o jogo rodando um cubo com imagem que nao existe
# (fica xadrez, o Console diz o parametro).
save("texture", [
    obj("piso", mesh=mesh("plane", [12, 1, 12]), shader=sh("textured", imagem="textures/planks.png", repetir=[6, 6])),
    obj("parede", pos=[0, 1.5, -3], mesh=mesh("box", [8, 3, 0.3]), shader=sh("textured", imagem="textures/brick.png", repetir=[4, 2], cor="#ffe8d8")),
    obj("pilar", pos=[-1.5, 1.2, -0.5], mesh=mesh("box", [0.6, 2.4, 0.6], "#c0c4c8")),
    obj("bola", pos=[1.6, 0.7, 0.6], mesh=mesh("sphere", [1.4, 1.4, 1.4], "#e0a040")),
    obj("sem_imagem", pos=[3.4, 0.5, -1.2], mesh=mesh("box", [1, 1, 1]), shader=sh("textured", cor="#5aa0e0"), script={"path": "scripts/swap_image.rhai"}),
    obj("sol", rot=[-35, 30, 0], light={"kind": "directional", "intensity": 9000, "shadows": True}),
    cam([0, 3.2, 8], [-16, 0, 0]),
])

# Custo da textura e da sombra: os mesmos 200 objetos do "many", todos com o textured (le imagem e sombra).
def muitos_tex():
    objs = muitos(False)
    for o in objs[1:201]:
        o["components"]["shader"] = sh("textured", imagem=["textures/planks.png", "textures/brick.png"][int(o["id"][1:]) % 2])
    return objs
save("many_tex", muitos_tex())

# Imagem de dados (texture linear): a mesma imagem lida como dado (esquerda) e como cor (direita), sem luz e sem
# tonemapping, de cima. O valor que chegou ao shader e a foto desfeita da conversao da tela (sRGB): a esquerda deve
# bater com os numeros do arquivo. "data" usa o relevo (cinza de 16 bits) e "data8" usa as tabuas (PNG de 8 bits).
# "data16": the relief only as numbers, so it keeps its 16 bits. In "data" something also shows it as a color: 8 bits.
def dados(img): return [
    obj("dado", pos=[-1.05, 0, 0], mesh=mesh("plane", [2, 1, 2]), shader=sh("show_data", dado=img, cor=img)),
    obj("cor", pos=[1.05, 0, 0], mesh=mesh("plane", [2, 1, 2]), shader=sh("show_data", dado=img, cor=img, usar_cor=1)),
    obj("camera", pos=[0, 6, 0], rot=[-90, 0, 0], camera={"fov": 22}, visual={"preset": "proprio", "tonemapping": "none"}),
]
save("data", dados("textures/heightmap.png"))
save("data8", dados("textures/planks.png"))
save("data16", [obj("number", pos=[0, 0, 0], mesh=mesh("plane", [2, 1, 2]), shader=sh("show_data", dado="textures/heightmap.png")), dados("")[2]])

# U5.1: lamp and spotlight, with their shadows, in the project shader. Night (no sun, low ambient). Left half uses
# the textured example (project shader), right half the plain material with the same colors: the light and the
# shadows must match. A point lamp between the two pillars casts both shadows on floor and wall; a spotlight from
# above casts the ball's shadow.
NIGHT = {"sky": "color", "sky_color": "#05070c", "ambient_color": "#8090b0", "ambient_brightness": 15}
def lamps():
    objs = [
        obj("piso_shader", pos=[-3, 0, 0], mesh=mesh("plane", [6, 1, 10]), shader=sh("textured", imagem="textures/planks.png", repetir=[3, 5])),
        obj("piso_comum", pos=[3, 0, 0], mesh=mesh("plane", [6, 1, 10], "#ffffff", texture="textures/planks.png", texture_tile=2)),
        obj("parede_shader", pos=[-3, 2, -4], mesh=mesh("box", [6, 4, 0.3]), shader=sh("textured", cor="#d8d0c8")),
        obj("parede_comum", pos=[3, 2, -4], mesh=mesh("box", [6, 4, 0.3], "#d8d0c8")),
        obj("pilar_e", pos=[-1.5, 1.1, -1.2], mesh=mesh("box", [0.5, 2.2, 0.5], "#c0c4c8")),
        obj("pilar_d", pos=[1.5, 1.1, -1.2], mesh=mesh("box", [0.5, 2.2, 0.5], "#c0c4c8")),
        obj("bola_e", pos=[-3.5, 0.6, 2], mesh=mesh("sphere", [1.2, 1.2, 1.2], "#e0a040")),
        obj("bola_d", pos=[3.5, 0.6, 2], mesh=mesh("sphere", [1.2, 1.2, 1.2], "#e0a040")),
        obj("lampada", pos=[0, 1.4, 0.4], light={"kind": "point", "color": "#ffb066", "intensity": 120000, "range": 14, "shadows": True}),
        obj("spot_e", pos=[-3.5, 4.5, 3.2], rot=[-75, 0, 0], light={"kind": "spot", "color": "#cfe3ff", "intensity": 160000, "range": 12, "angle": 50, "shadows": True}),
        obj("spot_d", pos=[3.5, 4.5, 3.2], rot=[-75, 0, 0], light={"kind": "spot", "color": "#cfe3ff", "intensity": 160000, "range": 12, "angle": 50, "shadows": True}),
        cam([0, 4.2, 9.5], [-20, 0, 0]),
    ]
    return objs
save("lamps", lamps(), NIGHT)

# Cost of the lamps in the shader: the 200 objects of "many_tex" (all textured) and of "many_without" (plain material)
# with 4 lamps with shadows over the field.
def com_lampadas(objs):
    out = [o for o in objs if o["id"] != "sol"]
    for i, (x, z) in enumerate([(-8, -6), (8, -6), (-8, 6), (8, 6)]):
        out.append(obj(f"lampada{i}", pos=[x, 2.5, z], light={"kind": "point", "color": "#ffd0a0", "intensity": 200000, "range": 14, "shadows": True}))
    return out
save("many_tex_lamps", com_lampadas(muitos_tex()), NIGHT)
save("many_without_lamps", com_lampadas(muitos(False)), NIGHT)

# Points that move (`displace`): a sea with waves that rise, grass held at the base and a banner held at the top, with the
# scene's wind. The shadows on the sand move along. Grass and banner are upright planes with `divisions`.
def upright(id, pos, area, turn, pieces, **params):
    return obj(id, pos=[pos[0], round(pos[1] + area[1] / 2, 3), pos[2]], rot=[90, turn, 0], mesh=mesh("plane", [area[0], 1, area[1]], divisions=pieces), shader=sh("wind", **params))
def grass(n, x0, x1, z0, z1):
    out = []
    for i in range(n):
        x, z, tall = (round((i * k) % 1.0, 3) for k in (0.754878, 0.569840, 0.43))
        tall = round(0.8 + 0.5 * tall, 2)
        out.append(upright(f"grass{i}", [round(x0 + (x1 - x0) * x, 2), 0.3, round(z0 + (z1 - z0) * z, 2)], [0.16, tall], (i * 67) % 180, 8,
            held=-tall / 2, size=1.3, sway=0.5, color=["#6f9a45", "#86ad52", "#5f8a3e"][i % 3]))
    return out
save("moving", [
    obj("sea", pos=[0, -0.5, -24], mesh=mesh("plane", [80, 1, 56], divisions=160), shader=sh("waves", height=0.9, spacing=9, direction=70)),
    obj("sand", pos=[0, -0.2, 6], mesh=mesh("box", [80, 1, 12], "#d8c49a")),
    obj("post_left", pos=[1.6, 1.7, 3], mesh=mesh("box", [0.12, 2.8, 0.12], "#7a5a3c")),
    obj("post_right", pos=[4.4, 1.7, 3], mesh=mesh("box", [0.12, 2.8, 0.12], "#7a5a3c")),
    obj("bar", pos=[3, 3, 3], mesh=mesh("box", [3.1, 0.12, 0.12], "#7a5a3c")),
    upright("banner", [3, 1.14, 3], [2.4, 1.8], 0, 24, held=0.9, size=1.8, sway=0.5, flutter=0.03, color="#d8553a"),
    *grass(90, -6, 0.6, 2.2, 5.6),
    obj("ball", pos=[-7.2, 0.9, 3.4], mesh=mesh("sphere", [1.2, 1.2, 1.2], "#e0a040")),
    obj("sun", rot=[-32, 120, 0], light={"kind": "directional", "intensity": 9000, "shadows": True}),
    cam([-0.6, 2.4, 10.5], [-9, 0, 0]),
], {"wind": [7, 0, 2], "sky": "gradient", "sky_color": "#4d86c8", "horizon_color": "#cfdde6"})

# Cost: 200 planes that sway, each with its own shadow.
save("many_moving", [obj("piso", mesh=mesh("plane", [40, 1, 40], "#8a8c90"))]
    + [upright(f"p{i}", [(i % 20) * 1.6 - 15, 0, (i // 20) * 1.6 - 14], [0.8, 1.6], (i * 37) % 180, 8, held=-0.8, size=1.6, sway=0.5) for i in range(200)]
    + [sol, cam([0, 14, 22], [-35, 0, 0])], {"wind": [7, 0, 2]})

# Cutout: the clear parts of an image are holes, in the shadow too. Each flower is two crossed planes that sway with the
# wind; the paper figures use the common material, with `blend` in `materials`.
def cut(o):
    if "shader" in o["components"]: o["components"]["shader"]["blend"] = "cutout"
    else: o["components"]["materials"] = {"*": {"blend": "cutout"}}
    return o
def flowers(n, x0, x1, z0, z1):
    out = []
    for i in range(n):
        x, z, size = (round((i * k) % 1.0, 3) for k in (0.754878, 0.569840, 0.43))
        size, pos = round(0.7 + 0.35 * size, 2), [round(x0 + (x1 - x0) * x, 2), -0.05, round(z0 + (z1 - z0) * z, 2)]
        out += [cut(upright(f"flower{i}_{k}", pos, [size, size], (i * 67) % 90 + 90 * k, 6, image="textures/flower.png", color="#ffffff",
            held=-size / 2, size=size, sway=0.25, flutter=0.01)) for k in range(2)]
    return out
def figure(id, x, z, turn): return cut(obj(id, pos=[x, 0.75, z], rot=[90, turn, 0], mesh=mesh("plane", [1.7, 1, 1.7], texture="textures/figure.png")))
save("cutout", [
    obj("ground", mesh=mesh("plane", [60, 1, 60], "#8aa564")),
    *flowers(60, -5.5, 5.5, -4.5, 2.6),
    figure("figure_near", -1.7, 2.4, 12), figure("figure_right", 2.3, 1.2, -18), figure("figure_far", 0.4, -2.4, 5),
    obj("sun", rot=[-38, 38, 0], light={"kind": "directional", "intensity": 9000, "shadows": True}),
    cam([0, 1.9, 6.6], [-13, 0, 0]),
], {"wind": [5, 0, 1], "sky": "gradient", "sky_color": "#4d86c8", "horizon_color": "#cfdde6"})

# Two more examples. `triplanar`: the same bricks on walls of any size, with a green top; the first wall has `textured`, which
# stretches the image. `toon`: light in flat steps, a hard highlight and a light edge, with 1, 2 and 3 steps.
def wall(id, pos, size, rot=None, shape="box", green=0.5):
    return obj(id, pos=pos, rot=rot, mesh=mesh(shape, size), shader=sh("triplanar", image="textures/brick.png", tile=1.6, top_color="#7fa650", top_amount=green))
def toon(id, shape, pos, size, color, steps, rot=None): return obj(id, pos=pos, rot=rot, mesh=mesh(shape, size), shader=sh("toon", color=color, steps=steps))
save("styles", [
    obj("ground", mesh=mesh("plane", [60, 1, 60], "#b8b2a6")),
    obj("stretched", pos=[-5.9, 0.6, 2.2], mesh=mesh("box", [2, 1.2, 2]), shader=sh("textured", imagem="textures/brick.png", repetir=[1.25, 1.25])),
    wall("low", [-3.4, 0.6, 2.2], [2, 1.2, 2]),
    wall("tall", [-5.6, 1.7, -1.4], [1.2, 3.4, 1.2], [0, 20, 0]),
    wall("ramp", [-3.2, 0.9, -1.6], [2.8, 1.6, 2], [0, 15, 24]),
    wall("round", [-1.3, 0.9, 0.2], [1.9, 1.9, 1.9], shape="sphere"),
    toon("ball", "sphere", [1.2, 0.9, 1.6], [1.8, 1.8, 1.8], "#e2574c", 1),
    toon("ring", "torus", [3.4, 1.15, 1.2], [2.2, 0.6, 2.2], "#f2b632", 2, [70, 0, 20]),
    toon("cone", "cone", [5.6, 1, 1.6], [1.7, 2, 1.7], "#4ca66b", 3),
    toon("pill", "capsule", [2.2, 1.3, -1.6], [1.2, 2.6, 1.2], "#4a82d8", 2),
    toon("box", "box", [4.8, 0.9, -1.8], [1.8, 1.8, 1.8], "#9a6fd0", 2, [0, 30, 0]),
    obj("sun", rot=[-40, 40, 0], light={"kind": "directional", "intensity": 9000, "shadows": True}),
    cam([0, 3, 11.6], [-10, 0, 0]),
], {"sky": "gradient", "sky_color": "#4d86c8", "horizon_color": "#cfdde6"})
