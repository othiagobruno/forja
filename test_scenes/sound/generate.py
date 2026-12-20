"""Cena de teste neutra do som: lacos misturados por um controle, musica que troca, som que se afasta e abafa, luz na batida.
The scene `place`: an engine that passes by the camera with Doppler, inside a zone that echoes.
Os sons vieram do ElevenLabs (docs/ASSETS.md). Rodar: python3 test_scenes/sound/generate.py"""
import json, os

HERE = os.path.dirname(os.path.abspath(__file__))


def box(i, at, size, color, **more):
    return {"id": i, "position": at, "components": {"mesh": {"shape": "box", "size": size, "color": color}, **more}}


def save(name, objs):
    with open(os.path.join(HERE, "scenes", f"{name}.scene.json"), "w") as f:
        json.dump({"settings": {"sky_color": "#1b2230", "ambient_brightness": 300}, "objects": objs}, f, indent=1, ensure_ascii=False)


base = [
    {"id": "camera", "position": [0, 3, 8], "rotation": [-15, 0, 0], "components": {"camera": {"fov": 60}}},
    {"id": "sol", "rotation": [-50, 35, 0], "components": {"light": {"kind": "directional", "intensity": 5000}}},
    {"id": "chao", "components": {"mesh": {"shape": "plane", "size": [60, 1, 60], "color": "#4a4e55"}}},
]
save("main", base + [
    box("maquina", [-2, .75, 0], [1.5, 1.5, 1.5], "#d9822b", script={"path": "scripts/machine.rhai"}),
    {"id": "controle", "components": {"joystick": {"action": "giro", "anchor": "bottom_left", "offset": [22, -18]}}},
    box("caixa", [2, .6, 4], [.8, 1.2, .8], "#3f7fd0", audio={"path": "sounds/engine_mid.ogg", "looped": True, "volume": .8, "near": 3, "far": 40, "far_muffle": .9}, script={"path": "scripts/push_away.rhai"}),
    {"id": "luz", "position": [0, 3, 1], "components": {"light": {"kind": "point", "intensity": 0, "range": 12, "color": "#ffd9a0"}, "script": {"path": "scripts/crash.rhai"}}},
    {"id": "musica", "components": {"script": {"path": "scripts/music.rhai"}}},
])
save("other", base + [{"id": "musica", "components": {"script": {"path": "scripts/keep_going.rhai"}}}])
# 200 objetos com laco proprio: so os 32 mais altos sao somados.
save("many", base + [box(f"c{i}", [(i % 20 - 9.5) * 3, .5, -(i // 20) * 3], [1, 1, 1], "#777d88", audio={"path": f"sounds/engine_{['slow', 'mid', 'fast'][i % 3]}.ogg", "looped": True, "volume": .4, "pitch": .8 + i % 7 * .06, "near": 2, "far": 25, "far_muffle": .5}) for i in range(200)])
save("many_without", base + [box(f"c{i}", [(i % 20 - 9.5) * 3, .5, -(i // 20) * 3], [1, 1, 1], "#777d88") for i in range(200)])
# The sound of the place: an engine passes by the camera at 30 m/s with Doppler, inside a zone that echoes.
save("place", [
    {"id": "camera", "position": [0, 1.6, 0], "components": {"camera": {"fov": 60}}},
    base[1], base[2],
    box("passing", [3, .6, -60], [1.6, 1.2, 3.6], "#c9452b", audio={"path": "sounds/engine_fast.ogg", "looped": True, "near": 2, "far": 80, "doppler": 1},
        script={"path": "scripts/pass_by.rhai"}),
    {"id": "cave", "position": [0, 1.6, 0], "components": {"reverb_zone": {"radius": 8, "room": 0.85, "damping": 0.3, "level": 0.5}}},
])
