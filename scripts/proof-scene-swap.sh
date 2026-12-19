#!/usr/bin/env bash
# Scene change under stress: for every scene of test_scenes, `forja run` with a bot that calls load_scene every 2 to 5
# frames (the same scene and another of the project, in turns) while it plays animations, swaps models, shifts the
# lens, animates screen items, creates/takes/destroys copies and lays decals, in the very step of the change. The run
# only draws near the screenshots (60 and 90), so the late first draw also falls in the middle of the changes.
# A crash (panic), a hang (no report in TIMEOUT seconds) or a run that stops before the end is a failure.
#
# Usage (repository root):
#   scripts/proof-scene-swap.sh                  # builds forja and forja_player (the game runs in it) in release (through the queue), with line tables for traces
#   scripts/proof-scene-swap.sh --no-build       # uses what is already built
#   scripts/proof-scene-swap.sh --no-build light/room_probe animation   # only these projects or project/scene
#   SKIP=add_decal,set_model scripts/proof-scene-swap.sh --no-build   # leaves these calls out (to look past a known crash)
# Output: OUT (/tmp/forja-scene-swap-<time>)/summary.txt, plus <project>__<scene>.err (stderr) of each failure.
# The projects are copied to OUT first: nothing is written in test_scenes. The games run one at a time, in one
# queue slot. Exits with 1 if any scene failed.
set -euo pipefail
cd "$(dirname "$0")/.."
OUT=${OUT:-/tmp/forja-scene-swap-$(date +%H%M%S)}
BIN=${CARGO_TARGET_DIR:-$PWD/target}/release
if [ "${1:-}" = "--no-build" ]; then shift; else
  # Release strips symbols; keep line tables so a crash says where it happened.
  CARGO_PROFILE_RELEASE_STRIP=false CARGO_PROFILE_RELEASE_DEBUG=line-tables-only sh scripts/queue.sh cargo build -q --release -p forja_cli -p forja_player
fi
mkdir -p "$OUT/projects"
cp -R test_scenes/. "$OUT/projects/"
# Every copy gets a skinned model and a decal image, so scenes without them also load a model and lay a decal.
for d in "$OUT"/projects/*/; do
  mkdir -p "$d/models" "$d/textures/decals"
  cp test_scenes/animation/models/figure.glb "$d/models/swap_figure.glb"
  cp test_scenes/light/textures/decals/stain.png "$d/textures/decals/swap_stain.png"
done
exec sh scripts/queue.sh python3 -I - "$BIN/forja" "$OUT" "${TIMEOUT:-240}" "$@" <<'PY'
import json, os, re, struct, subprocess, sys, time
forja, out, timeout, only = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4:]
root = os.path.join(out, "projects")
skip = set(filter(None, os.environ.get("SKIP", "").split(",")))
FRAMES = 120

def anims(path):
    """Animation names of a .glb (JSON chunk)."""
    try:
        with open(path, "rb") as f:
            head = f.read(20)
            if head[:4] != b"glTF": return []
            n = struct.unpack("<I", head[12:16])[0]
            j = json.loads(f.read(n))
        return [a.get("name") for a in j.get("animations", []) if a.get("name")]
    except Exception:
        return []

def walk(objs):
    for o in objs:
        yield o
        yield from walk(o.get("children", []))

def files(proj, ext, under=""):
    r = []
    for d, _, fs in os.walk(os.path.join(proj, under)):
        if "/.forja" in d: continue
        r += [os.path.relpath(os.path.join(d, f), proj) for f in fs if f.endswith(ext)]
    return sorted(r)

def bot(proj, scene, other):
    s = json.load(open(os.path.join(proj, "scenes", scene + ".scene.json")))
    objs = list(walk(s.get("objects", [])))
    c = lambda k: [o for o in objs if k in o.get("components", {})]
    models = c("model") or c("animator")
    meshes = [o["id"] for o in c("mesh") if o.get("active") is not False]
    # No model in the scene: the first mesh object becomes one (set_model) and plays its animations.
    model = models[0]["id"] if models else (meshes[0] if meshes else None)
    clips = []
    for o in models[:3]:
        m = o["components"].get("model", {})
        for f in [m.get("path") or ""] + list(m.get("animations_from") or []):
            clips += anims(os.path.join(proj, f))
        if m.get("animation"): clips.append(m["animation"])
    clips = sorted(set(clips))[:2] or sorted(set(anims(os.path.join(proj, "models/swap_figure.glb"))))[:2] or ["idle"]
    glbs = files(proj, ".glb", "models") or files(proj, ".glb")
    cams = [o["id"] for o in c("camera") + c("virtual_camera")]
    ui = [o["id"] for o in objs if set(o.get("components", {})) & {"panel", "text", "button", "image", "bar", "list"}]
    templates = [o["id"] for o in objs if o.get("active") is False]
    prefabs = [os.path.basename(p)[:-len(".prefab.json")] for p in files(proj, ".prefab.json", "prefabs")]
    copy = (templates + prefabs + ([model] if model else []) + [o["id"] for o in c("mesh")])[:1]
    pngs = files(proj, ".png", "textures/decals") or files(proj, ".png", "textures") or ["textures/decals/stain.png"]
    q = json.dumps
    L = []
    L.append("fn on_update(dt) {")
    L.append(' let n = get_var("sw_n", 0) + 1; set_var("sw_n", n);')
    L.append(' let next = get_var("sw_next", 2);')
    L.append(" let swap = n < %d && n >= next;" % (FRAMES - 20))
    if model:
        L.append(f" try {{ play_animation({q(model)}, if n % 2 == 0 {{ {q(clips[0])} }} else {{ {q(clips[-1])} }}); }} catch {{}}")
        if len(glbs) >= 1:
            a, b = glbs[0], glbs[-1] if len(glbs) > 1 else glbs[0]
            L.append(f" if swap || n % 3 == 0 {{ try {{ set_model({q(model)}, if n % 2 == 0 {{ {q(a)} }} else {{ {q(b)} }}); }} catch {{}} }}")
    for cam in cams[:2]:
        L.append(f" try {{ set_lens_shift({q(cam)}, if n % 2 == 0 {{ 0.3 }} else {{ -0.2 }}, 0.1, 0.4); }} catch {{}}")
    for u in ui[:2]:
        L.append(f" try {{ ui_to({q(u)}, #{{offset: [0, -20], alpha: 0.6, scale: 1.1, size: [180, 40]}}, 0.3); }} catch {{}}")
    if copy:
        t = q(copy[0])
        L.append(f" try {{ let a = create({t}, 0.5, 1.0, 0.5); if n % 2 == 0 {{ destroy(a); }} }} catch {{}}")
        L.append(f" try {{ let b = take({t}, -0.5, 1.0, 0.5); give_back(b); }} catch {{}}")
    L.append(f" try {{ add_decal({q(pngs[0])}, 0.0, 0.0, 0.0, #{{size: 1.5}}); }} catch {{}}")
    L = [l for l in L if not any(f"{name}(" in l for name in skip)]
    L.append(" if swap {")
    L.append('  let k = get_var("sw_k", 0) + 1; set_var("sw_k", k);')
    L.append("  let gaps = [2, 3, 5, 4, 2, 5, 3]; set_var(\"sw_next\", n + gaps[k % 7]);")
    L.append(f"  if k % 2 == 0 {{ load_scene({q(scene)}); }} else {{ load_scene({q(other)}); }}")
    L.append(" }")
    L.append("}")
    calls = dict(model=model, clips=clips, glbs=glbs[:2], cams=cams[:2], ui=ui[:2], copy=copy, decal=pngs[0])
    return "\n".join(L), calls

def crash_line(err):
    m = re.search(r"panicked at ([^\n]+)\n([^\n]*)", err)
    if not m: m = re.search(r"(Encountered an error[^\n]{0,160})()", err)
    return f"{m.group(1)} {m.group(2)}".strip() if m else ""

projects = sorted(d for d in os.listdir(root) if os.path.isdir(os.path.join(root, d, "scenes")))
rows, failed = [], 0
t0 = time.time()
for p in projects:
    proj = os.path.join(root, p)
    scenes = sorted(f[:-len(".scene.json")] for f in os.listdir(os.path.join(proj, "scenes")) if f.endswith(".scene.json"))
    for i, sc in enumerate(scenes):
        if only and p not in only and f"{p}/{sc}" not in only: continue
        other = scenes[(i + 1) % len(scenes)]
        code, calls = bot(proj, sc, other)
        plan = {"scene": sc, "frames": FRAMES, "bot": code, "screenshots": [60, 90], "screen": [480, 270]}
        rep = os.path.join(proj, ".forja", "run", "report.json")
        if os.path.exists(rep): os.remove(rep)
        env = dict(os.environ, RUST_BACKTRACE="1")
        start = time.time()
        try:
            r = subprocess.run([forja, "--project", proj, "run", json.dumps(plan)], capture_output=True, text=True, timeout=timeout, env=env)
            rc, err = r.returncode, r.stderr
            try: err += "\n" + (json.loads(r.stdout).get("error") or "")
            except Exception: err += "\n" + r.stdout[-4000:]
        except subprocess.TimeoutExpired as e:
            rc, err = "timeout", (e.stderr or b"").decode(errors="replace") if isinstance(e.stderr, bytes) else (e.stderr or "")
        secs = time.time() - start
        # The game runs in forja_player; its whole output (panic and trace) is in log.txt.
        logf = os.path.join(proj, ".forja", "run", "log.txt")
        log = open(logf, errors="replace").read() if os.path.exists(logf) else ""
        err += "\n" + log
        report = json.load(open(rep)) if os.path.exists(rep) else None
        vars_ = (report or {}).get("vars", {})
        swaps, frames = vars_.get("sw_k", 0), vars_.get("sw_n", 0)
        if rc == "timeout" or "got stuck" in err or "time is up" in json.dumps((report or {}).get("errors")): verdict = "HANG"
        elif "panicked at" in err: verdict = "CRASH"
        elif rc != 0 and report is None: verdict = f"EXIT {rc}"
        elif frames < FRAMES - 5: verdict = "SHORT"
        else: verdict = "ok"
        errors = len((report or {}).get("errors") or [])
        line = f"{p+'/'+sc:38} {verdict:6} {secs:5.1f}s swaps={swaps:<3} frames={frames:<4} script_errors={errors:<3} {crash_line(err)}"
        print(line, flush=True)
        rows.append(line)
        if verdict != "ok":
            failed += 1
            with open(os.path.join(out, f"{p}__{sc}.err"), "w") as f:
                f.write(f"plan: {json.dumps(plan)}\ncalls: {json.dumps(calls)}\nexit: {rc}\n\n{err}")
summary = "\n".join(rows) + f"\n\n{len(rows)} scenes, {failed} failed, {time.time() - t0:.0f} s\n"
open(os.path.join(out, "summary.txt"), "w").write(summary)
print(f"\n{len(rows)} scenes, {failed} failed, {time.time() - t0:.0f} s. Files in {out}")
sys.exit(1 if failed else 0)
PY
