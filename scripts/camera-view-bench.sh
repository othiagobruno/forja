#!/bin/sh
# Custo da camera_view (camera desenhando numa imagem da tela), sem abrir janela.
#   scripts/camera-view-bench.sh [pasta_de_saida]     (padrao /tmp/forja-camera-view)
# Usa test_scenes/light (sombras e 8 tochas). Cada rodada desenha todos os quadros (until "false" + foto no fim).
# Variantes: base (sem camera_view), cv10 (padrao, 10 redesenhos/s) e cv0 (fps 0, redesenha todo quadro).
# RODADAS=5 rodadas intercaladas; a tabela usa a mediana. BIN=release (padrao) ou debug; NOBUILD=1 nao compila.
set -e
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
OUT="${1:-/tmp/forja-camera-view}"
FRAMES="${FRAMES:-600}"
BIN="${BIN:-release}"
RODADAS="${RODADAS:-5}"
mkdir -p "$OUT"
if [ -z "$NOBUILD" ]; then
  if [ "$BIN" = release ]; then FORJA_QUEUE_EXACT=1 sh scripts/queue.sh cargo build -q --release -p forja_cli; else sh scripts/queue.sh cargo build -q -p forja_cli; fi
fi
F="target/$BIN/forja"

run() { # nome rodada componente
  edits=""
  [ "$3" = null ] || edits=",\"edits\":[{\"frame\":1,\"upsert\":[{\"id\":\"vista\",\"position\":[0,40,0],\"rotation\":[-90,0,0],\"components\":{\"camera_view\":$3}}]}]"
  plan="{\"frames\":$FRAMES,\"until\":\"false\",\"screenshots\":[$FRAMES],\"screen\":[1280,720]$edits}"
  "$F" -p test_scenes/light run "$plan" > "$OUT/$1_$2.json" 2>/dev/null || true
  cp test_scenes/light/.forja/run/frame_$(printf %05d "$FRAMES").png "$OUT/$1.png" 2>/dev/null || true
}

i=1
while [ "$i" -le "$RODADAS" ]; do
  run base "$i" null
  run cv10 "$i" '{"orthographic":30,"round":true}'
  run cv0 "$i" '{"orthographic":30,"round":true,"fps":0}'
  i=$((i + 1))
done

python3 - "$OUT" "$RODADAS" <<'EOF'
import json, statistics, sys
out, n = sys.argv[1], int(sys.argv[2])
def med(xs): return round(statistics.median(xs), 2) if xs else None
def load(v, i):
    try:
        r = json.load(open(f"{out}/{v}_{i}.json"))
        return r["timing"] if r.get("ok") else None
    except Exception: return None
base = [load("base", i) for i in range(1, n + 1)]
print("| Variante | quadro p50 | média | p95 | a mais na média (por rodada) | CPU da camera_view | redesenhos |")
print("|---|---|---|---|---|---|---|")
for v in ("base", "cv10", "cv0"):
    t = [load(v, i) for i in range(1, n + 1)]
    ok = [x for x in t if x]
    f = lambda k: med([x["frame_ms"][k] for x in ok])
    # Cada rodada contra a base da mesma rodada: tira o ruido do Mac ocupado.
    d = [x["frame_ms"]["avg"] - b["frame_ms"]["avg"] for x, b in zip(t, base) if x and b]
    cv = med([x.get("camera_view_ms_avg", 0) for x in ok])
    dr = med([x.get("camera_view_draws", 0) for x in ok])
    print(f"| {v} ({len(ok)}/{n}) | {f('p50')} | {f('avg')} | {f('p95')} | {'-' if v == 'base' else med(d)} | {cv} | {dr} |")
EOF
echo "relatorios e fotos em $OUT"
