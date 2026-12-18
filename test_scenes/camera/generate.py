"""Gera scenes/many.scene.json: 200 caixas com colisor em volta do personagem, a camera do jogo com see_through
e uma camera virtual com zona. Mede o custo da checagem do alvo escondido (meta U9: < 0,2 ms com 200 objetos)."""
import json, os
objs = [
    {"id": "chao", "tags": ["never_fade"], "components": {"mesh": {"shape": "plane", "size": [80, 1, 80], "color": "#6b7380"}, "collider": {}}},
    {"id": "sol", "rotation": [-50, 35, 0], "components": {"light": {"kind": "directional", "intensity": 9000}}},
    {"id": "camera", "position": [0, 5, 12], "components": {"camera": {"fov": 55}, "camera_rig": {"follow": "heroi", "look_at": "heroi", "smooth": 0.2, "see_through": True}}},
    {"id": "heroi", "position": [0, 1, 0], "components": {"mesh": {"shape": "capsule", "color": "#e0a030"}, "script": {"path": "scripts/hero.rhai"}}},
    {"id": "area", "position": [0, 1, -10], "scale": [8, 4, 8]},
    {"id": "portao", "position": [0, 8, -20], "components": {"virtual_camera": {"target": "heroi", "zone": "area", "see_through": True}}},
]
# 200 caixas numa grade de 20 x 10, de 2 em 2 m; as da frente ficam entre a camera e o personagem.
for i in range(200):
    # Fileiras impares andam 1 m: uma coluna fica bem na linha entre a camera e o personagem.
    x, z = ((i % 20) - 9.5) * 2.0 + (i // 20 % 2), (i // 20) * 2.0 - 8.0
    objs.append({"id": f"caixa{i}", "position": [x, 1.5, z if abs(z) > 1.5 else z + 3.0],
                 "components": {"mesh": {"shape": "box", "size": [0.8, 3.0, 0.8], "color": "#4a78c0"}, "collider": {}}})
scene = {"settings": {"sky_color": "#9cc4e8", "ambient_brightness": 500}, "objects": objs}
here = os.path.dirname(os.path.abspath(__file__))
with open(os.path.join(here, "scenes", "many.scene.json"), "w") as f: json.dump(scene, f, indent=1, ensure_ascii=False)
