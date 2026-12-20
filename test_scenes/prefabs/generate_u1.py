"""U1 proof scenes (templates): 200 copies of the coin template against the same 200 objects written out, and a script that
makes 50 copies a second (giving the oldest back above 200) against the same script making none. They share the camera, the
sun and the ground of `main`. Run in test_scenes/prefabs: python3 generate_u1.py"""
import json

BASE = json.load(open("scenes/main.scene.json"))
FIRST = [o for o in BASE["objects"] if o["id"] in ("camera", "sun", "ground")]
COIN = json.load(open("prefabs/coin.prefab.json"))["objects"]
TURN = [90.0, 0.0, 0.0]

# One object per line, as in `main`.
def save(name, objs):
    lines = ",\n".join("    " + json.dumps(o) for o in FIRST + objs)
    open(f"scenes/{name}.scene.json", "w").write('{\n  "settings": ' + json.dumps(BASE["settings"]) + ',\n  "objects": [\n' + lines + "\n  ]\n}\n")

# The same grid as the script: 20 in a row, 0.9 m apart.
def spot(i): return [round((i % 20) * 0.9 - 8.55, 2) + 0.0, 1.0, round((i // 20) * -0.9, 2) + 0.0]

save("copies200", [{"id": f"c{i}", "prefab": "coin", "position": spot(i), "rotation": TURN} for i in range(200)])
plain = []
for i in range(200):
    for part in COIN:
        if "parent" in part:
            plain.append({"id": f"c{i}_{part['id']}", "parent": f"c{i}", "position": part["position"], "components": part["components"]})
        else:
            plain.append({"id": f"c{i}", "position": spot(i), "rotation": TURN, "components": part["components"]})
save("plain200", plain)
for n in (50, 0):
    save(f"spawn{n}", [{"id": "spawner", "components": {"script": {"path": f"scripts/spawn{n}.rhai"}}}])
