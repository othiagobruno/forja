"""Fase 2, item 29: fotos do run as 6, 12, 18 e 22 h com ceu Atmosfera e Degrade, e o brilho medio de cada uma.
Rode na pasta test_scenes/light (Mac, precisa do forja compilado): python3 proof_hours.py [pasta_de_saida]"""
import json, os, shutil, struct, subprocess, sys, tempfile

FORJA = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../target/debug/forja")
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(tempfile.gettempdir(), "forja_horas")
os.makedirs(OUT, exist_ok=True)

def luma(png):
    """Brilho medio (0 a 255) da foto inteira, lida pelo sips como BMP."""
    bmp = png + ".bmp"
    subprocess.run(["sips", "-s", "format", "bmp", png, "--out", bmp], capture_output=True, check=True)
    d = open(bmp, "rb").read(); os.remove(bmp)
    off, = struct.unpack_from("<I", d, 10); w, h = struct.unpack_from("<ii", d, 18); bp = struct.unpack_from("<H", d, 28)[0] // 8
    row = (abs(w) * bp + 3) & ~3
    total = n = 0
    for y in range(0, abs(h), 4):
        for x in range(0, abs(w), 4):
            i = off + y * row + x * bp
            total += 0.0722 * d[i] + 0.7152 * d[i + 1] + 0.2126 * d[i + 2]; n += 1
    return total / n

sun = json.load(open("scenes/main.scene.json"))
sol = next(o for o in sun["objects"] if o["id"] == "sol")
for scene, sky in (("main", "degrade"), ("atmosphere", "atmosfera")):
    for hour in (6, 12, 18, 22):
        s = json.loads(json.dumps(sol)); s["components"]["light"]["time_of_day"] = hour
        plan = {"scene": scene, "frames": 40, "screenshots": [35], "quality": "high", "screen": [640, 360], "edits": [{"frame": 1, "upsert": [s]}]}
        r = json.loads(subprocess.run([FORJA, "run", json.dumps(plan)], capture_output=True, text=True).stdout)
        dst = os.path.join(OUT, f"{sky}_{hour:02d}h.png")
        shutil.copy(r["screenshots"][0], dst)
        print(f"{sky:9} {hour:2d} h  brilho medio {luma(dst):5.1f}  erros {len(r['errors'])}")
