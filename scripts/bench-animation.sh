#!/bin/sh
# Measure of 30 animated characters in `forja run` (piece 31 and U2, docs/BENCH.md).
# Scenes of test_scenes/animation: thirty_empty (only the set), thirty (30 figures with a skeleton, 18 walking, animation
# set swap every 2.5 s), thirty_ik (the same with IK on the feet) and thirty_animator (the same 30 with an animator:
# 1D blend by speed and an arm layer with a bone mask). Release build, drawing every frame with no window or vsync,
# interleaved rounds; the table uses the median.
#
#   scripts/bench-animation.sh                 builds (through the queue) and measures, 5 rounds of 600 frames
#   scripts/bench-animation.sh --no-build      only measures
#   ROUNDS=3 SCREEN=1280x720 scripts/bench-animation.sh
#   BIN=/tmp/copy/forja scripts/bench-animation.sh --no-build    measures a copied binary (another build can't swap it midway)
#   SCENES="thirty_empty thirty" scripts/bench-animation.sh --no-build
#
# Output in /tmp/bench-animation (OUT changes it): one JSON per run, table.md and table.json.
set -e
cd "$(dirname "$0")/.."
OUT=${OUT:-/tmp/bench-animation}
ROUNDS=${ROUNDS:-5}
SCREEN=${SCREEN:-1920x1080}
BIN=${BIN:-target/release/forja}
SCENES=${SCENES:-thirty_empty thirty thirty_ik thirty_animator}
W=${SCREEN%x*}; H=${SCREEN#*x}
case "$1" in --no-build|--sem-build) ;; *) FORJA_QUEUE_EXACT=1 sh scripts/queue.sh cargo build --release -p forja_cli -p forja_player ;; esac
mkdir -p "$OUT"
rm -f "$OUT"/*.json "$OUT"/*.mem
k=1
while [ $k -le "$ROUNDS" ]; do
    for s in $SCENES; do
        /usr/bin/time -l "$BIN" -p test_scenes/animation run \
            "{\"scene\":\"$s\",\"frames\":600,\"screen\":[$W,$H],\"screenshots\":[600]}" \
            > "$OUT/${s}_$k.json" 2> "$OUT/${s}_$k.mem"
    done
    echo "round $k of $ROUNDS"
    k=$((k + 1))
done
python3 - "$OUT" "$ROUNDS" "$SCREEN" $SCENES <<'EOF'
import json, re, statistics, sys
out, n, screen, scenes = sys.argv[1], int(sys.argv[2]), sys.argv[3], sys.argv[4:]
med = lambda v: round(statistics.median(v), 2) if v else None
rows, tab = [], {}
for s in scenes:
    r = [json.load(open(f"{out}/{s}_{k}.json")) for k in range(1, n + 1)]
    bad = [e for x in r for e in x.get("errors", [])]
    mem = [int(re.search(r"(\d+)\s+maximum resident set size", open(f"{out}/{s}_{k}.mem").read()).group(1)) / 2**20 for k in range(1, n + 1)]
    t = [x["timing"] for x in r]
    g = lambda f: med([v for v in map(f, t) if v is not None])
    d = {"p50": g(lambda x: x["frame_ms"]["p50"]), "p95": g(lambda x: x["frame_ms"]["p95"]), "avg": g(lambda x: x["frame_ms"]["avg"]),
         "avg_range": [min(x["frame_ms"]["avg"] for x in t), max(x["frame_ms"]["avg"] for x in t)],
         "skeleton": g(lambda x: x.get("skeleton_ms_avg")), "ik": g(lambda x: x.get("ik_ms_avg")), "animator": g(lambda x: x.get("animator_ms_avg")),
         "scripts": g(lambda x: x.get("scripts_ms_avg")), "models": t[0].get("animated_models", 0), "meshes": t[0].get("drawn", {}).get("camera"),
         "memory_mb": med(mem), "errors": bad}
    tab[s] = d
    rows.append(f"| {s} | {d['models']} | **{d['avg']} ms** ({d['avg_range'][0]}–{d['avg_range'][1]}) | {d['p50']} | {d['p95']} | {d['skeleton']} | {d['ik']} | {d['animator']} | {d['scripts']} | {d['meshes']} | {round(d['memory_mb'])} MB |")
md = [f"Screen {screen}, 600 frames, {n} interleaved rounds (median).", "",
      "| Scene | animated models | average frame | p50 | p95 | skeleton | IK | animator | scripts | meshes | memory |", "|---|---|---|---|---|---|---|---|---|---|---|"] + rows
open(f"{out}/table.md", "w").write("\n".join(md) + "\n")
json.dump(tab, open(f"{out}/table.json", "w"), indent=1, ensure_ascii=False)
print("\n".join(md))
if any(d["errors"] for d in tab.values()): print("ERRORS:", {s: d["errors"][:3] for s, d in tab.items() if d["errors"]}); sys.exit(1)
EOF
