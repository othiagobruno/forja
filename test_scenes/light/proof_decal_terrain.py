"""Decals on the terrain while the game draws (real frames, with photos).

The terrain pieces live only on the GPU: after the first draw their mesh data is gone from the CPU, and reading it
panicked in bevy_mesh ("Mesh has been extracted to RenderWorld") the first time a script called add_decal. The unit
tests never drew, so they never saw it.

This runs `forja run` on the scene `valley` twice with the same bot, which lays tire marks on the terrain from frame 30
to 105 (before and after the first draw):
  - marks: add_decal on, photos at 60, 90 and 110;
  - plain: the same bot without add_decal.
It fails if the game crashes, the script reports an error, or the photos with marks are not darker than the plain ones
where the marks are (the marks really are drawn, not only made without a crash).

Usage (repository root, after building forja and forja_player in release):
  sh scripts/queue.sh python3 test_scenes/light/proof_decal_terrain.py target/release/forja [out_dir]
Photos and logs go to out_dir (default /tmp/forja-decal-terrain). Nothing is written in test_scenes.
Only the standard library and macOS `sips` (photos read as BMP).
"""
import json, os, shutil, struct, subprocess, sys

forja = os.path.abspath(sys.argv[1])
out = sys.argv[2] if len(sys.argv) > 2 else "/tmp/forja-decal-terrain"
here = os.path.dirname(os.path.abspath(__file__))
SHOTS = [60, 90, 110]

BOT = """fn on_update(dt) {
    let n = get_var("n", 0) + 1; set_var("n", n);
    if n >= 30 && n <= 105 && n % 5 == 0 {
        let k = (n - 30) / 5;
        let x = -21.0 + k * 3.0;
        let z = 118.0 + (k % 2) * 4.0;
        // The heightmap may still be loading on the first frames: that mark is skipped.
        let y = (); try { y = terrain_height("chao", x, z); } catch {}
        if type_of(y) != "()" { set_var("laid", get_var("laid", 0) + 1); MARK }
    }
}"""
CALL = 'add_decal("textures/decals/tire_mark.png", x, y, z, #{size: [2.5, 30.0, 9.0], color: "#202020", max: 50});'


def run(name, mark):
    proj = os.path.join(out, name)
    shutil.rmtree(proj, ignore_errors=True)
    shutil.copytree(here, proj, ignore=shutil.ignore_patterns(".forja", "__pycache__"))
    plan = {"scene": "valley", "frames": 120, "bot": BOT.replace("MARK", CALL if mark else ""), "screenshots": SHOTS, "screen": [640, 360]}
    r = subprocess.run([forja, "--project", proj, "run", json.dumps(plan)], capture_output=True, text=True, timeout=600, env=dict(os.environ, RUST_BACKTRACE="1"))
    logf = os.path.join(proj, ".forja", "run", "log.txt")
    log = open(logf, errors="replace").read() if os.path.exists(logf) else ""
    if r.returncode != 0 or "panicked at" in log + r.stderr:
        sys.exit(f"{name}: the game failed (exit {r.returncode})\n{r.stderr[-3000:]}\n{log[-3000:]}")
    rep = json.load(open(os.path.join(proj, ".forja", "run", "report.json")))
    if rep.get("errors"):
        sys.exit(f"{name}: script errors {rep['errors']}")
    print(f"{name}: {rep.get('vars', {}).get('laid', 0)} points on the terrain")
    shots = sorted(rep.get("screenshots") or [])
    if len(shots) != len(SHOTS):
        sys.exit(f"{name}: {len(shots)} photos, expected {len(SHOTS)}")
    for i, s in enumerate(shots):
        shutil.copy(s, os.path.join(out, f"{name}_{SHOTS[i]}.png"))
    return [gray(os.path.join(out, f"{name}_{f}.png")) for f in SHOTS]


def gray(png):
    """Brightness (0 to 255) of every pixel, read through sips as BMP."""
    bmp = png + ".bmp"
    subprocess.run(["sips", "-s", "format", "bmp", png, "--out", bmp], capture_output=True, check=True)
    d = open(bmp, "rb").read()
    os.remove(bmp)
    off, = struct.unpack_from("<I", d, 10)
    w, h = struct.unpack_from("<ii", d, 18)
    bp = struct.unpack_from("<H", d, 28)[0] // 8
    row = (abs(w) * bp + 3) & ~3
    return [0.0722 * d[off + y * row + x * bp] + 0.7152 * d[off + y * row + x * bp + 1] + 0.2126 * d[off + y * row + x * bp + 2]
            for y in range(abs(h)) for x in range(abs(w))]


os.makedirs(out, exist_ok=True)
marks, plain = run("marks", True), run("plain", False)
ok = True
for f, a, b in zip(SHOTS, marks, plain):
    # plain - marks: where the marks darken the ground.
    changed = sum(1 for x, y in zip(a, b) if y - x > 25) / len(a) * 100
    print(f"frame {f}: {changed:.2f}% of the photo darker by the marks")
    # Frame 60 already has the marks laid before the first draw; later ones add more.
    if changed < 0.3:
        ok = False
print(("OK" if ok else "FAILED: the marks did not show") + f". Photos (plain_*.png and marks_*.png) in {out}")
sys.exit(0 if ok else 1)
