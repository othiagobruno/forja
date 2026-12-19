"""Exposure with every tonemapping: a gray plane under a known light, seen from above. Run in test_scenes/light:
python3 generate_exposure.py (scenes exposure_<tonemapping>_<ev>). The exposure must change the brightness with
tonemapping "none" too, as with "neutral": +1 EV = twice the linear light."""
import json

def scene(tonemapping, ev):
    return {"settings": {"sky_color": "#000000", "ambient_color": "#ffffff", "ambient_brightness": 300.0, "bloom": False},
            "objects": [
                {"id": "camera", "position": [0, 3, 0.01], "rotation": [-89.9, 0, 0],
                 "components": {"camera": {"fov": 30}, "visual": {"tonemapping": tonemapping, "exposure": ev, "bloom_intensity": 0}}},
                {"id": "plano", "components": {"mesh": {"shape": "box", "size": [20, 0.1, 20], "color": "#808080", "roughness": 1.0}}},
                {"id": "sol", "rotation": [-90, 0, 0], "components": {"light": {"kind": "directional", "intensity": 1000}}},
            ]}

for t in ["none", "neutral"]:
    for ev in [0, 1]:
        json.dump(scene(t, ev), open(f"scenes/exposure_{t}_{ev}.scene.json", "w"), indent=1)
