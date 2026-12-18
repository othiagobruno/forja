"""Shader graph LEVE (U6): 200 planes with the graph water against the same 200 with the hand-written water, in rounds
that alternate the two (forja run drawing, high, 1280x720, 300 frames). Uso: python3 test_scenes/shader/measure_graph.py [rounds]
FORJA and FORJA_PLAYER choose the binaries (default target/debug/forja and its player)."""
import json, os, subprocess, statistics, sys
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
forja = os.environ.get("FORJA", f"{R}/target/debug/forja")
rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 5
out = {"many_water": [], "many_water_graph": []}
for r in range(rounds):
    for scene in out:
        plan = {"scene": scene, "frames": 300, "screenshots": [300], "quality": "high", "screen": [1280, 720]}
        res = json.loads(subprocess.run([forja, "-p", f"{R}/test_scenes/shader", "run", json.dumps(plan)], capture_output=True, text=True).stdout)
        t = res["timing"]["frame_ms"]; out[scene].append((t["p50"], t["p95"]))
        print(r + 1, scene, t["p50"], t["p95"], res["errors"][:1], flush=True)
print("\nsummary (p50 min-max | median; p95 median)")
for scene, v in out.items():
    p50 = [x[0] for x in v]; p95 = [x[1] for x in v]
    print(f"{scene:17} p50 {min(p50):.2f}-{max(p50):.2f} | {statistics.median(p50):.2f}; p95 {statistics.median(p95):.2f}")
a = statistics.median(x[0] for x in out["many_water"]); b = statistics.median(x[0] for x in out["many_water_graph"])
print(f"graph / hand (p50 median): {b / a:.3f}")
