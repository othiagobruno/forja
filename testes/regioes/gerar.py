"""Gera a cena de teste das regioes: uma cidade de blocos bem maior que a tela (peca 20).
Uso, nesta pasta: python3 gerar.py"""
import json, os, random, struct, zlib
random.seed(7)
N, PASSO = 30, 12.0          # 30 x 30 quarteiroes de 12 m: 360 m de lado

def png(path, rgb):
    """Imagem 64 x 64 de uma cor so, sem biblioteca: cada fileira de fachada tem a sua (prova de memoria)."""
    w = h = 64
    raw = b"".join(b"\0" + bytes(rgb) * w for _ in range(h))
    chunk = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xffffffff)
    open(path, "wb").write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b""))
os.makedirs("images", exist_ok=True)
for j in range(N):
    png(f"images/fachada_{j}.png", (60 + j * 6, 90, 200 - j * 4))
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
        # Uma textura por fileira (z): as das fileiras longe so carregam quando a regiao entra, e saem com ela.
        if i % 3 == 0:
            objs[-1]["components"]["mesh"]["texture"] = f"images/fachada_{j}.png"
        if (i + j) % 6 == 0:
            objs.append({"id": f"poste_{i}_{j}", "position": [x + 5, 0, z + 5], "components": {"model": {"path": "models/poste.glb"}}})
        if (i * 7 + j) % 45 == 0:
            objs.append({"id": f"fogo_{i}_{j}", "position": [x + 5, 0.5, z - 5], "components": {"particles": {"preset": "fire"}}})
# Uma figura animada em cada ponta, com modelos diferentes: a do comeco sai do cache de animacao quando a regiao dela sai.
for nome, arquivo, z in [("figura_inicio", "models/figura.glb", 160), ("figura_fim", "models/figura_alta.glb", -160)]:
    objs.append({"id": nome, "position": [3, 0, z], "components": {"model": {"path": arquivo, "animations_from": ["animacoes/base.glb"], "animation": "andar"}}})
# A camera atravessa a cidade de ponta a ponta; o gerente (etiqueta always) conta as regioes.
objs[0]["components"]["script"] = {"path": "scripts/camera.rhai"}
objs.append({"id": "gerente", "tags": ["always"], "components": {"script": {"path": "scripts/gerente.rhai"}}})
json.dump({"objects": objs}, open("scenes/cidade.scene.json", "w"), indent=1, ensure_ascii=False)
reg = {"settings": {"regions": {"size": 48, "load": 110, "sleep": 70}}, "objects": objs}
json.dump(reg, open("scenes/cidade_regioes.scene.json", "w"), indent=1, ensure_ascii=False)
print(len(objs), "objetos")
