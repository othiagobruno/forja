"""U5 costs in release: each scene against the same scene without the piece, interleaved (one round runs every scene before
the next). forja run drawing, 1280x720, 300 frames.
Usage: python3 test_scenes/light/measure_u5.py rounds quality player [scene ...]
(player: a forja_player built in release; quality: low, medium or high)"""
import json, os, statistics, subprocess, sys
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
rounds, quality, player = int(sys.argv[1]), sys.argv[2], sys.argv[3]
scenes = sys.argv[4:] or ["room_bare", "room_no_shadows", "room_probe", "room_decals100", "valley", "valley_fog"]
out = {s: [] for s in scenes}
for r in range(rounds):
    for scene in scenes:
        plan = {"scene": scene, "frames": 300, "screenshots": [300], "quality": quality, "screen": [1280, 720]}
        res = json.loads(subprocess.run([f"{R}/target/debug/forja", "-p", f"{R}/test_scenes/light", "run", json.dumps(plan)], capture_output=True, text=True,
                                        env=dict(os.environ, FORJA_PLAYER=player)).stdout)
        t = res["timing"]["frame_ms"]; out[scene].append((t["p50"], t["p95"]))
        print(r + 1, scene, t["p50"], t["p95"], res["errors"][:1], flush=True)
print(f"\nsummary, {quality} (p50 min-max | median; p95 median)")
for scene, v in out.items():
    p50 = [x[0] for x in v]; p95 = [x[1] for x in v]
    print(f"{scene:16} p50 {min(p50):.2f}-{max(p50):.2f} | {statistics.median(p50):.2f}; p95 {statistics.median(p95):.2f}")
