#!/bin/sh
# Medida de 30 personagens animados no `forja run` (peca 31, docs/BENCH.md).
# Cenas de test_scenes/animation: thirty_empty (so o cenario), thirty (30 figuras com esqueleto, 18 andando, troca de
# conjunto a cada 2,5 s) e thirty_ik (as mesmas com IK nos pes). Versao release, desenhando todo quadro sem janela
# nem vsync, rodadas intercaladas; a tabela usa a mediana.
#
#   scripts/bench-animation.sh                 compila (pela fila) e mede, 5 rodadas de 600 quadros
#   scripts/bench-animation.sh --sem-build     so mede
#   RODADAS=3 TELA=1280x720 scripts/bench-animation.sh
#   BIN=/tmp/copia/forja scripts/bench-animation.sh --sem-build    mede um binario copiado (outro build nao troca no meio)
#
# Saida em /tmp/bench-animacao (SAIDA muda): um JSON por execucao, tabela.md e tabela.json.
set -e
cd "$(dirname "$0")/.."
SAIDA=${SAIDA:-/tmp/bench-animacao}
RODADAS=${RODADAS:-5}
TELA=${TELA:-1920x1080}
BIN=${BIN:-target/release/forja}
W=${TELA%x*}; H=${TELA#*x}
[ "$1" = "--sem-build" ] || sh scripts/queue.sh cargo build --release -p forja_cli -p forja_player
mkdir -p "$SAIDA"
rm -f "$SAIDA"/*.json "$SAIDA"/*.mem
k=1
while [ $k -le "$RODADAS" ]; do
    for s in thirty_empty thirty thirty_ik; do
        /usr/bin/time -l "$BIN" -p test_scenes/animation run \
            "{\"scene\":\"$s\",\"frames\":600,\"screen\":[$W,$H],\"screenshots\":[600]}" \
            > "$SAIDA/${s}_$k.json" 2> "$SAIDA/${s}_$k.mem"
    done
    echo "rodada $k de $RODADAS"
    k=$((k + 1))
done
python3 - "$SAIDA" "$RODADAS" "$TELA" <<'EOF'
import json, re, statistics, sys
out, n, tela = sys.argv[1], int(sys.argv[2]), sys.argv[3]
med = lambda v: round(statistics.median(v), 2) if v else None
rows, tab = [], {}
for s in ("thirty_empty", "thirty", "thirty_ik"):
    r = [json.load(open(f"{out}/{s}_{k}.json")) for k in range(1, n + 1)]
    bad = [e for x in r for e in x.get("errors", [])]
    mem = [int(re.search(r"(\d+)\s+maximum resident set size", open(f"{out}/{s}_{k}.mem").read()).group(1)) / 2**20 for k in range(1, n + 1)]
    t = [x["timing"] for x in r]
    g = lambda f: med([v for v in map(f, t) if v is not None])
    d = {"p50": g(lambda x: x["frame_ms"]["p50"]), "p95": g(lambda x: x["frame_ms"]["p95"]), "avg": g(lambda x: x["frame_ms"]["avg"]),
         "faixa_avg": [min(x["frame_ms"]["avg"] for x in t), max(x["frame_ms"]["avg"] for x in t)],
         "esqueleto": g(lambda x: x.get("skeleton_ms_avg")), "ik": g(lambda x: x.get("ik_ms_avg")), "scripts": g(lambda x: x.get("scripts_ms_avg")),
         "modelos": t[0].get("animated_models", 0), "malhas": t[0].get("drawn", {}).get("camera"), "memoria_mb": med(mem), "erros": bad}
    tab[s] = d
    rows.append(f"| {s} | {d['modelos']} | **{d['avg']} ms** ({d['faixa_avg'][0]}–{d['faixa_avg'][1]}) | {d['p50']} | {d['p95']} | {d['esqueleto']} | {d['ik']} | {d['scripts']} | {d['malhas']} | {round(d['memoria_mb'])} MB |")
md = [f"Tela {tela}, 600 quadros, {n} rodadas intercaladas (mediana).", "",
      "| Cena | modelos animados | quadro médio | p50 | p95 | esqueleto | IK | scripts | malhas | memória |", "|---|---|---|---|---|---|---|---|---|---|"] + rows
open(f"{out}/tabela.md", "w").write("\n".join(md) + "\n")
json.dump(tab, open(f"{out}/tabela.json", "w"), indent=1, ensure_ascii=False)
print("\n".join(md))
if any(d["erros"] for d in tab.values()): print("ERROS:", {s: d["erros"][:3] for s, d in tab.items() if d["erros"]}); sys.exit(1)
EOF
