"""Smooth image, proof and costs (scenes from generate_street.py).

1. Photos: the camera walks down the street (5 cm per frame) and two photos in a row (frames 70 and 71) are compared on
   the far part of the street. Shimmer = mean change of brightness between the two (0 to 255): jagged poles and
   edges jump from one frame to the next. One photo per way of smoothing the edges.
2. Costs: ms per frame (p50 of 300 drawn frames, 1280x720), each option, interleaved rounds.

Usage (repository root, forja and forja_player built in release):
  sh scripts/queue.sh python3 test_scenes/light/proof_street.py target/release/forja [out_dir] [rounds]
Only the standard library and macOS `sips`. Nothing is written in test_scenes.
"""
import json, os, shutil, statistics, struct, subprocess, sys

forja = os.path.abspath(sys.argv[1])
out = sys.argv[2] if len(sys.argv) > 2 else "/tmp/forja-street"
rounds = int(sys.argv[3]) if len(sys.argv) > 3 else 3
here = os.path.dirname(os.path.abspath(__file__))
W, H = 1280, 720
FAR = (430, 330, 850, 400)  # x0, y0, x1, y1: the far street
BOT = 'fn on_update(dt) { let n = get_var("n", 0) + 1; set_var("n", n); set_position("camera", 0.0, 1.4, -0.05 * n); }'

proj = os.path.join(out, "project")
shutil.rmtree(out, ignore_errors=True)
shutil.copytree(here, proj, ignore=shutil.ignore_patterns(".forja", "__pycache__", "probes", "lightmaps"))


def run(scene, quality, mips, plan_extra):
    plan = {"scene": scene, "quality": quality, "screen": [W, H], **plan_extra}
    env = dict(os.environ)
    env.pop("FORJA_X_SEM_MIPS", None)
    if not mips:
        env["FORJA_X_SEM_MIPS"] = "1"
    r = subprocess.run([forja, "--project", proj, "run", json.dumps(plan)], capture_output=True, text=True, timeout=600, env=env)
    try:
        rep = json.loads(r.stdout)
    except Exception:
        sys.exit(f"{scene} {quality}: no report (exit {r.returncode})\n{r.stderr[-2000:]}")
    if rep.get("errors"):
        sys.exit(f"{scene} {quality}: errors {rep['errors'][:3]}")
    return rep


def gray(png):
    bmp = png + ".bmp"
    subprocess.run(["sips", "-s", "format", "bmp", png, "--out", bmp], capture_output=True, check=True)
    d = open(bmp, "rb").read()
    os.remove(bmp)
    off, = struct.unpack_from("<I", d, 10)
    w, h = struct.unpack_from("<ii", d, 18)
    bp = struct.unpack_from("<H", d, 28)[0] // 8
    row = (abs(w) * bp + 3) & ~3
    def at(x, y):
        yy = (abs(h) - 1 - y) if h > 0 else y
        i = off + yy * row + x * bp
        return 0.0722 * d[i] + 0.7152 * d[i + 1] + 0.2126 * d[i + 2]
    return at


def shimmer(a, b):
    x0, y0, x1, y1 = FAR
    ga, gb = gray(a), gray(b)
    n = s = 0
    for y in range(y0, y1, 2):
        for x in range(x0, x1, 2):
            s += abs(ga(x, y) - gb(x, y)); n += 1
    return s / n


CASES = [  # name, scene, quality, mips, what
    ("media_off", "street_off", "medium", True, "medium without edge smoothing (before 19/12)"),
    ("media_fxaa", "street", "medium", True, "medium, default: FXAA"),
    ("media_smaa", "street_smaa", "medium", True, "medium with SMAA"),
    ("media_fxaa_cas", "street_fxaa_cas", "medium", True, "medium, FXAA and sharpening 0.4"),
    ("alta_msaa", "street", "high", True, "high, default: MSAA 4x"),
]
print("1. Photos and shimmer (far street, frames 70 -> 71, lower = steadier)")
for name, scene, q, mips, what in CASES:
    rep = run(scene, q, mips, {"frames": 72, "bot": BOT, "screenshots": [70, 71]})
    shots = sorted(rep["screenshots"])
    for f, s in zip((70, 71), shots):
        shutil.copy(s, os.path.join(out, f"{name}_{f}.png"))
    print(f"  {name:18} {shimmer(*[os.path.join(out, f'{name}_{f}.png') for f in (70, 71)]):6.2f}   {what}", flush=True)

COSTS = [  # name, scene, quality, mips
    ("medium off", "street_off", "medium", True),
    ("medium fxaa", "street_fxaa", "medium", True),
    ("medium smaa", "street_smaa", "medium", True),
    ("medium fxaa+cas", "street_fxaa_cas", "medium", True),
    ("high off", "street_off", "high", True),
    ("high msaa", "street_msaa", "high", True),
    ("high smaa", "street_smaa", "high", True),
]
print(f"\n2. Cost, ms per frame (p50 of 300 drawn frames, {W}x{H}, {rounds} interleaved rounds)")
times = {c[0]: [] for c in COSTS}
for r in range(rounds):
    for name, scene, q, mips in COSTS:
        rep = run(scene, q, mips, {"frames": 300, "screenshots": [300], "until": "false"})
        times[name].append(rep["timing"]["frame_ms"]["p50"])
        print(f"  round {r + 1} {name:20} {times[name][-1]:.2f}", flush=True)
print("\n  summary (median | min-max)")
for name, v in times.items():
    print(f"  {name:20} {statistics.median(v):6.2f} | {min(v):.2f}-{max(v):.2f}")
print(f"\nPhotos in {out}")
