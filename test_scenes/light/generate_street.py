"""Smooth image (mipmaps and edges): a long straight street with a repeated texture, thin poles on both sides and the camera low, looking
down the street (the floor seen almost from the side). Without mipmaps the far planks "rain" and shimmer; without
antialiasing the poles and the edges of the street are jagged and tremble.
Run in test_scenes/light: python3 generate_street.py (scenes street, street_off, street_fxaa, street_smaa,
street_msaa and street_fxaa_cas (FXAA with sharpening 0.4); `street` uses the quality's default). Proof and costs: proof_street.py."""
import json


def scene(antialias, sharpen):
    visual = {"preset": "dia"}
    if antialias:
        visual["antialias"] = antialias
    if sharpen:
        visual["sharpen"] = sharpen
    objs = [
        {"id": "camera", "position": [0, 1.4, 0], "rotation": [-4, 0, 0],
         "components": {"camera": {"fov": 60}, "visual": visual}},
        {"id": "sol", "rotation": [-35, 30, 0], "components": {"light": {"kind": "directional", "intensity": 9000, "shadows": True}}},
        {"id": "rua", "position": [0, 0, -300], "components": {"mesh": {"shape": "plane", "size": [8, 1, 600], "color": "#ffffff",
                                                                         "texture": "textures/planks.png", "texture_tile": 2}}},
        {"id": "grama", "position": [0, -0.02, -300], "components": {"mesh": {"shape": "plane", "size": [300, 1, 600], "color": "#ffffff",
                                                                               "texture": "images/grass.png", "texture_tile": 4}}},
    ]
    for i in range(40):
        for side in (-1, 1):
            objs.append({"id": f"poste{i:02d}{'e' if side < 0 else 'd'}", "position": [side * 4.6, 2.5, -6 - i * 8],
                         "components": {"mesh": {"shape": "box", "size": [0.12, 5, 0.12], "color": "#30333a", "roughness": 0.5}}})
    return {"settings": {"sky": "gradient", "bloom": False}, "objects": objs}


for name, aa, sharpen in [("street", None, 0), ("street_off", "off", 0), ("street_fxaa", "fxaa", 0), ("street_smaa", "smaa", 0),
                          ("street_msaa", "msaa", 0), ("street_fxaa_cas", "fxaa", 0.4)]:
    json.dump(scene(aa, sharpen), open(f"scenes/{name}.scene.json", "w"), indent=1)
