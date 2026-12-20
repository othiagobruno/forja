#!/usr/bin/env bash
# Mede o jogo com 1500 objetos no editor (suite bench, so a cena de estresse, sem vsync) com e sem cada
# chave de teste do runtime (crates/forja_runtime/src/perf.rs, `switches`) e monta a tabela sozinho.
#
# Uso (na raiz do projeto, com a janela do editor livre na frente e ninguem compilando):
#   scripts/bench-keys.sh --so-build     # antes da janela: compila debug e release do editor
#   scripts/bench-keys.sh --sem-build    # na janela: so mede (2 perfis x 4 chaves x 3 rodadas, ~6 min)
#   scripts/bench-keys.sh --tabela DIR   # remonta a tabela de uma pasta ja medida
# Variaveis: RODADAS (3), PERFIS ("debug release"), CHAVES ("base retido sem_indireto ambos"),
#            PROJETO (test_scenes/basic), SAIDA (/tmp/forja-chaves-<hora>).
# Rodadas intercaladas (rodada 1 de tudo, depois a 2...), para a carga do Mac pesar igual em todos.
set -euo pipefail
cd "$(dirname "$0")/.."

RODADAS=${RODADAS:-3}
PERFIS=${PERFIS:-"debug release"}
CHAVES=${CHAVES:-"base retido sem_indireto ambos"}
PROJETO=${PROJETO:-test_scenes/basic}
SAIDA=${SAIDA:-/tmp/forja-chaves-$(date +%H%M%S)}
modo=${1:-}

tabela() {
python3 -I - "$1" <<'EOF'
import json, os, sys, statistics as st
out = sys.argv[1]
fases = ["fixo", "post", "p_transform", "p_visibilidade", "fora", "render_preparo", "r_fila", "r_preparar", "r_janela", "render_grafo", "paineis"]
dados = {}
for nome in sorted(os.listdir(out)):
    m = os.path.join(out, nome, "manifest.json")
    if not os.path.isfile(m): continue
    perfil, chave, _ = nome.split("__")
    try: bench = json.load(open(m)).get("bench", [])
    except Exception: continue
    d = dados.setdefault((perfil, chave), {"ed_m": [], "ed_p": [], "jo_m": [], "jo_p": [], **{f: [] for f in fases}})
    for b in bench:
        if b.get("medida") == "editor com 1500 objetos":
            d["ed_m"].append(b["quadro_ms_media"]); d["ed_p"].append(b["quadro_ms_p95"])
        if b.get("medida") == "jogo com 1500 objetos":
            d["jo_m"].append(b["quadro_ms_media"]); d["jo_p"].append(b["quadro_ms_p95"])
            for f in fases:
                v = (b.get("fases") or {}).get(f)
                if v: d[f].append(v["media"])
med = lambda v: round(st.median(v), 2) if v else None
fmt = lambda v: "—" if v is None else f"{v:.2f}".replace(".", ",")
linhas = ["# Jogo com 1500 objetos no editor, com e sem cada chave", "",
          f"Pasta: `{out}`. Mediana das rodadas, ms por quadro, sem vsync. Meta: jogo < 3 ms (media) e p95 < 4 ms, em release.", "",
          "| Perfil | Chave | Rodadas | Editor media | Editor p95 | Jogo media | Jogo p95 | Jogo vs base |", "|---|---|---|---|---|---|---|---|"]
res = {}
for (perfil, chave), d in sorted(dados.items()):
    r = {k: med(v) for k, v in d.items()}; r["rodadas"] = len(d["jo_m"]); res[f"{perfil}/{chave}"] = r
for (perfil, chave), d in sorted(dados.items()):
    r = res[f"{perfil}/{chave}"]; b = res.get(f"{perfil}/base", {})
    vs = "—" if not (b.get("jo_m") and r["jo_m"]) or chave == "base" else f"{(r['jo_m'] / b['jo_m'] - 1) * 100:+.0f}%"
    linhas.append(f"| {perfil} | {chave} | {r['rodadas']} | {fmt(r['ed_m'])} | {fmt(r['ed_p'])} | {fmt(r['jo_m'])} | {fmt(r['jo_p'])} | {vs} |")
linhas += ["", "Jogo, media por fase (ms):", "", "| Perfil | Chave | " + " | ".join(fases) + " |", "|---|---|" + "---|" * len(fases)]
for (perfil, chave) in sorted(dados):
    r = res[f"{perfil}/{chave}"]
    linhas.append(f"| {perfil} | {chave} | " + " | ".join(fmt(r[f]) for f in fases) + " |")
texto = "\n".join(linhas) + "\n"
open(os.path.join(out, "tabela.md"), "w").write(texto)
json.dump(res, open(os.path.join(out, "tabela.json"), "w"), indent=1)
print(texto)
EOF
}

if [ "$modo" = "--tabela" ]; then tabela "${2:?pasta}"; exit 0; fi

if [ "$modo" != "--sem-build" ]; then
    for p in $PERFIS; do
        if [ "$p" = release ]; then FORJA_QUEUE_EXACT=1 nice -n 10 sh scripts/queue.sh cargo build --release -p forja_editor; else nice -n 10 sh scripts/queue.sh cargo build -p forja_editor; fi
    done
    [ "$modo" = "--so-build" ] && exit 0
fi

n=$(pgrep -f "cargo (test|check|build|clippy)" | wc -l | tr -d ' ')
[ "$n" -gt 0 ] && echo "AVISO: $n cargo rodando agora; os numeros podem sair com ruido."

env_de() {
    case "$1" in
        base) echo "" ;;
        retido) echo "FORJA_X_RETIDO=1" ;;
        sem_indireto) echo "FORJA_X_SEM_INDIRETO=1" ;;
        ambos) echo "FORJA_X_RETIDO=1 FORJA_X_SEM_INDIRETO=1" ;;
        *) echo "chave desconhecida: $1" >&2; exit 2 ;;
    esac
}

mkdir -p "$SAIDA"
echo "Saida: $SAIDA"
for r in $(seq 1 "$RODADAS"); do
    for p in $PERFIS; do
        bin=target/$p/forja_editor
        [ -x "$bin" ] || { echo "falta $bin (rode com --so-build)"; exit 1; }
        for c in $CHAVES; do
            dir="$SAIDA/${p}__${c}__$r"
            mkdir -p "$dir"
            echo "rodada $r, $p, $c"
            # shellcheck disable=SC2046
            env $(env_de "$c") FORJA_EDITOR_SUITE=bench FORJA_BENCH_SO_QUADROS=1 FORJA_EDITOR_TEST="$dir" "$bin" "$PROJETO" >"$dir/log.txt" 2>&1 &
            pid=$!
            for _ in $(seq 1 180); do kill -0 "$pid" 2>/dev/null || break; sleep 1; done
            if kill -0 "$pid" 2>/dev/null; then echo "  passou de 180 s, encerrando"; kill "$pid"; fi
            wait "$pid" 2>/dev/null || echo "  saiu com erro (veja $dir/log.txt)"
        done
    done
done
tabela "$SAIDA"
