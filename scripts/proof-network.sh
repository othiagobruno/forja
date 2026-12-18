#!/usr/bin/env bash
# Network proof (U8, docs/MULTIPLAYER.md): a local room server and two games in `forja run` a second apart, with
# 150 ms added each way and 2% of the position updates lost; then the 50 agents crossing the corridor. Everything runs
# on this Mac; nothing goes to the internet.
#
# Usage (repository root):
#   scripts/proof-network.sh              # builds forja and forja_player in release (through the queue) first
#   scripts/proof-network.sh --no-build   # uses what is already built
# Output: OUT (/tmp/forja-network-<time>)/first.json, second.json and corridor.json. Exits with 1 if any check failed.
set -euo pipefail
cd "$(dirname "$0")/.."
OUT=${OUT:-/tmp/forja-network-$(date +%H%M%S)}
BIN=${CARGO_TARGET_DIR:-target}/release
[ "${1:-}" = "--no-build" ] || sh scripts/queue.sh cargo build --release -p forja_cli -p forja_player
mkdir -p "$OUT"
P=test_scenes/network
"$BIN/forja" room-server --addr 127.0.0.1:7777 2>"$OUT/server.txt" &
SERVER=$!
trap 'kill $SERVER 2>/dev/null || true' EXIT
sleep 0.5
"$BIN/forja" --project "$P" run "$(cat $P/proof.json)" >"$OUT/first.json" &
FIRST=$!
sleep 1
"$BIN/forja" --project "$P" run "$(cat $P/proof.json)" >"$OUT/second.json"
wait $FIRST
"$BIN/forja" --project "$P" run "$(cat $P/proof_corridor.json)" >"$OUT/corridor.json"
fail=0
for f in first second corridor; do
  python3 - "$OUT/$f.json" "$f" <<'PY' || fail=1
import json, sys
r = json.load(open(sys.argv[1]))
net = r.get("net", {})
print(f"{sys.argv[2]:9} ok={r.get('ok')} vars={json.dumps(r.get('vars', {}), sort_keys=True)}")
if net: print(f"          net={json.dumps(net, sort_keys=True)}")
print(f"          timing nav_ms={r.get('timing', {}).get('nav_ms')} net_ms={r.get('timing', {}).get('net_ms_avg')}")
for e in r.get("expect", []):
    if not e.get("pass"): print("          FAILED:", e)
sys.exit(0 if r.get("ok") else 1)
PY
done
echo "files in $OUT"
exit $fail
