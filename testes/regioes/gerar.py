"""Gera a cena de teste das regioes: uma cidade de blocos bem maior que a tela (peca 20).
Uso, nesta pasta: python3 gerar.py"""
import json, random
random.seed(7)
N, PASSO = 30, 12.0          # 30 x 30 quarteiroes de 12 m: 360 m de lado
objs = [
    {"id": "camera", "position": [0, 6, 190], "rotation": [-8, 0, 0], "components": {"camera": {"fov": 60.0}}},
    {"id": "sol", "rotation": [-45, -30, 0], "components": {"light": {"kind": "directional", "intensity": 6000.0, "shadows": True}}},
    {"id": "chao", "components": {"mesh": {"shape": "plane", "size": [400, 1, 400], "color": "#4a5058"}}},
]
for i in range(N):
    for j in range(N):
        x, z = (i - N / 2) * PASSO, (j - N / 2) * PASSO
        h = random.choice([4, 6, 8, 12, 18, 26])
        cor = random.choice(["#8a9099", "#a39b8f", "#6f7a86", "#b5b0a5"])
        objs.append({"id": f"predio_{i}_{j}", "position": [x, h / 2, z], "components": {"mesh": {"shape": "box", "size": [7, h, 7], "color": cor}}})
        if (i + j) % 6 == 0:
            objs.append({"id": f"poste_{i}_{j}", "position": [x + 5, 0, z + 5], "components": {"model": {"path": "models/poste.glb"}}})
        if (i * 7 + j) % 45 == 0:
            objs.append({"id": f"fogo_{i}_{j}", "position": [x + 5, 0.5, z - 5], "components": {"particles": {"preset": "fire"}}})
# A camera atravessa a cidade de ponta a ponta; o gerente (etiqueta always) conta as regioes.
objs[0]["components"]["script"] = {"path": "scripts/camera.rhai"}
objs.append({"id": "gerente", "tags": ["always"], "components": {"script": {"path": "scripts/gerente.rhai"}}})
json.dump({"objects": objs}, open("scenes/cidade.scene.json", "w"), indent=1, ensure_ascii=False)
reg = {"settings": {"regions": {"size": 48, "load": 110, "sleep": 70}}, "objects": objs}
json.dump(reg, open("scenes/cidade_regioes.scene.json", "w"), indent=1, ensure_ascii=False)
print(len(objs), "objetos")
