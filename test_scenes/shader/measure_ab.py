"""Before/after in release: the same scenes with two players, interleaved (one round runs every player on every scene
before the next round). forja run drawing, high, 1280x720, 300 frames.
Usage: python3 test_scenes/shader/measure_ab.py rounds before_player after_player scene [scene ...]
Each player is a forja_player built in release (for example a clean clone at the commit before)."""
import json, os, subprocess, statistics, sys
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
rounds, players, scenes = int(sys.argv[1]), {"before": sys.argv[2], "after": sys.argv[3]}, sys.argv[4:]
out = {(p, s): [] for p in players for s in scenes}
for r in range(rounds):
    for p, exe in players.items():
        for scene in scenes:
            plan = {"scene": scene, "frames": 300, "screenshots": [300], "quality": "high", "screen": [1280, 720]}
            env = dict(os.environ, FORJA_PLAYER=exe)
            res = json.loads(subprocess.run([f"{R}/target/debug/forja", "-p", f"{R}/test_scenes/shader", "run", json.dumps(plan)], capture_output=True, text=True, env=env).stdout)
            t = res["timing"]["frame_ms"]; out[(p, scene)].append((t["p50"], t["p95"]))
            print(r + 1, p, scene, t["p50"], t["p95"], res["errors"][:1], flush=True)
print("\nsummary (p50 min-max | median; p95 median)")
for (p, scene), v in out.items():
    p50 = [x[0] for x in v]; p95 = [x[1] for x in v]
    print(f"{p:6} {scene:20} p50 {min(p50):.2f}-{max(p50):.2f} | {statistics.median(p50):.2f}; p95 {statistics.median(p95):.2f}")
