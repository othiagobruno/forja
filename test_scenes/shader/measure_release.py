"""Itens 28 e 29 da fase 2: rodadas intercaladas em release (forja run desenhando, alta, 1280x720, 300 quadros).
Antes: sh scripts/queue.sh cargo build --release -p forja_player (e o forja em debug). Uso: python3 test_scenes/shader/measure_release.py [rodadas]"""
import json, os, subprocess, statistics, sys
R = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
env = dict(os.environ, FORJA_PLAYER=f"{R}/target/release/forja_player")
CASES = [("shader", "many_without"), ("shader", "many"), ("shader", "many_tex"), ("light", "main"), ("light", "atmosphere")]
rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 5
out = {c: [] for c in CASES}
for r in range(rounds):
    for proj, scene in CASES:
        plan = {"scene": scene, "frames": 300, "screenshots": [300], "quality": "high", "screen": [1280, 720]}
        res = json.loads(subprocess.run([f"{R}/target/debug/forja", "-p", f"{R}/test_scenes/{proj}", "run", json.dumps(plan)], capture_output=True, text=True, env=env).stdout)
        t = res["timing"]["frame_ms"]; out[(proj, scene)].append((t["p50"], t["p95"]))
        print(r + 1, scene, t["p50"], t["p95"], res["errors"][:1], flush=True)
print("\nresumo (p50 min-max | mediana; p95 mediana)")
for (proj, scene), v in out.items():
    p50 = [x[0] for x in v]; p95 = [x[1] for x in v]
    print(f"{scene:11} p50 {min(p50):.2f}-{max(p50):.2f} | {statistics.median(p50):.2f}; p95 {statistics.median(p95):.2f}")
