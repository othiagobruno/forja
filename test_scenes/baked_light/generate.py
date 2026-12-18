"""Gera a cena de teste da luz assada (peca 30): um bairro de blocos fixos num chao fixo, sol assado com sombra.
A mesma cena roda com luz em tempo real (sem a pasta lightmaps/) e com a luz assada (depois de assar).
Uso, nesta pasta: python3 generate.py"""
import json, random
random.seed(11)
N, PASSO = 16, 10.0          # 16 x 16 blocos de 10 m: 160 m de lado, regioes de 40 m
objs = [
    {"id": "camera", "position": [0, 45, 95], "rotation": [-28, 0, 0], "components": {"camera": {"fov": 60.0}}},
    {"id": "sol", "rotation": [-50, -30, 0], "components": {"light": {"kind": "directional", "intensity": 8000.0, "shadows": True, "baked": True}}},
    {"id": "chao", "static": True, "components": {"mesh": {"shape": "plane", "size": [180, 1, 180], "color": "#7a8088"}}},
]
for i in range(N):
    for j in range(N):
        x, z = (i - N / 2 + 0.5) * PASSO, (j - N / 2 + 0.5) * PASSO
        h = random.choice([3, 5, 8, 12, 16])
        cor = random.choice(["#c9c2b5", "#a8b0ba", "#d6b89a", "#9fb59a"])
        objs.append({"id": f"bloco_{i}_{j}", "static": True, "position": [x, h / 2, z], "components": {"mesh": {"shape": "box", "size": [6, h, 6], "color": cor}}})
# Duas bolas que se mexem: continuam com luz e sombra em tempo real.
objs.append({"id": "bola_a", "position": [-5, 2, 5], "components": {"mesh": {"shape": "sphere", "size": [2, 2, 2], "color": "#e05040"}, "script": {"path": "scripts/back_and_forth.rhai"}}})
json.dump({"objects": objs, "settings": {"regions": {"size": 40, "load": 400}}}, open("scenes/neighborhood.scene.json", "w"), indent=1, ensure_ascii=False)
