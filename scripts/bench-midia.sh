#!/usr/bin/env bash
# Prova de escala (docs/BENCH.md, "Prova de escala"): projeto gerado com 80 modelos, 900 texturas e 250 sons,
# copiados dos arquivos reais do repositorio, medido em release. Rode de novo a cada frente fechada.
#
# Uso (na raiz do projeto, no Mac, com ninguem compilando):
#   scripts/bench-midia.sh              # compila em release e mede sem janela (RODADAS por cena)
#   scripts/bench-midia.sh --editor     # tambem no editor: abrir a cena, Jogar, quadros e Parar (abre a janela)
#   scripts/bench-midia.sh --sem-build  # usa o que ja esta compilado
# Variaveis: RODADAS (3), QUADROS (300), SAIDA (/tmp/forja-midia-<hora>), CARGO_TARGET_DIR (target).
# Memoria = "peak memory footprint" do /usr/bin/time -l do macOS: inclui o que a placa de video usa.
set -euo pipefail
cd "$(dirname "$0")/.."

RODADAS=${RODADAS:-3}
QUADROS=${QUADROS:-300}
SAIDA=${SAIDA:-/tmp/forja-midia-$(date +%H%M%S)}
EDITOR=0
BUILD=1
for a in "$@"; do
  case "$a" in
    --editor) EDITOR=1 ;;
    --sem-build) BUILD=0 ;;
    *) echo "opcao desconhecida: $a"; exit 2 ;;
  esac
done
BIN=${CARGO_TARGET_DIR:-target}/release

if [ "$BUILD" = 1 ]; then
  pkgs="-p forja_cli -p forja_player"
  if [ "$EDITOR" = 1 ]; then pkgs="$pkgs -p forja_editor"; fi
  # shellcheck disable=SC2086
  sh scripts/fila.sh cargo build --release $pkgs
fi

mkdir -p "$SAIDA"
PROJ="$SAIDA/projeto"
echo "gerando e medindo sem janela em $PROJ"
"$BIN/forja" bench midia --keep "$PROJ" --frames "$QUADROS" > "$SAIDA/bench.json"
cp -R testes/basico "$SAIDA/basico"

# Cada cena direto no forja_player, uma rodada de tudo por vez, para a carga do Mac pesar igual em todas.
for r in $(seq 1 "$RODADAS"); do
  for cena in basica pequena media cheia; do
    dir="$SAIDA/rodadas/$cena-$r"
    mkdir -p "$dir"
    if [ "$cena" = basica ]; then proj="$SAIDA/basico"; plano="{\"frames\":$QUADROS,\"seed\":1,\"screenshots\":[$QUADROS]}"
    else proj="$PROJ"; plano="{\"scene\":\"$cena\",\"frames\":$QUADROS,\"seed\":1,\"screenshots\":[$QUADROS]}"; fi
    echo "$plano" > "$dir/plan.json"
    /usr/bin/time -l "$BIN/forja_player" "$proj" --plan "$dir/plan.json" --out "$dir" > "$dir/log.txt" 2> "$dir/time.txt" || true
  done
done

if [ "$EDITOR" = 1 ]; then
  echo "editor: abre a janela e mede cena a cena"
  /usr/bin/time -l env FORJA_EDITOR_TEST="$SAIDA/editor" FORJA_EDITOR_SUITE=escala "$BIN/forja_editor" "$PROJ" \
    > "$SAIDA/editor.log" 2> "$SAIDA/editor-time.txt" || echo "editor falhou: veja $SAIDA/editor.log"
fi

python3 -I - "$SAIDA" <<'EOF'
import json, os, re, sys, statistics as st
out = sys.argv[1]
b = json.load(open(os.path.join(out, "bench.json")))
def pico(f):
    try: m = re.search(r"(\d+)\s+peak memory footprint", open(f).read())
    except OSError: return None
    return int(m.group(1)) / 1e6 if m else None
med = lambda v: round(st.median(v), 2) if v else None
fmt = lambda v, d=1: "—" if v is None else f"{v:.{d}f}".replace(".", ",")
cenas = ["basica", "pequena", "media", "cheia"]
dados = {c: {"load": [], "p50": [], "p95": [], "mem": [], "ok": []} for c in cenas}
pasta = os.path.join(out, "rodadas")
for nome in sorted(os.listdir(pasta)):
    cena = nome.rsplit("-", 1)[0]
    d = os.path.join(pasta, nome)
    try: r = json.load(open(os.path.join(d, "report.json")))
    except Exception: dados[cena]["ok"].append(False); continue
    t = r["timing"]
    dados[cena]["ok"].append(r["ok"])
    dados[cena]["load"].append(t["load_ms"]); dados[cena]["p50"].append(t["frame_ms"]["p50"]); dados[cena]["p95"].append(t["frame_ms"]["p95"])
    m = pico(os.path.join(d, "time.txt"))
    if m: dados[cena]["mem"].append(m)
L = ["# Prova de escala", "",
     f"Pasta: `{out}`. Projeto: {b['models']} modelos, {b['textures']} texturas, {b['sounds']} sons, {fmt(b['media_mb'])} MB de midia. "
     f"Release, sem janela, com a placa de video (foto no ultimo quadro). Mediana de {len(dados['cheia']['load'])} rodadas de {b['frames']} quadros.", "",
     f"- Checar o projeto inteiro: {fmt(b['check_ms'])} ms ({b['check_errors']} erros). Ler as 3 cenas: {fmt(b['read_scenes_ms'])} ms. Gerar: {fmt(b['make_ms'] / 1000)} s.",
     f"- Primeira carga (compila os shaders): {b['first_load_ms']} ms.", "",
     "| Cena | Objetos | Modelos | Com textura | Sons | Carga (ms) | Quadro p50 (ms) | Quadro p95 (ms) | Memoria (MB) | ok |",
     "|---|---|---|---|---|---|---|---|---|---|"]
for c in cenas:
    d, s = dados[c], b["scenes"].get(c, {})
    ok = "sim" if d["ok"] and all(d["ok"]) else "nao"
    L.append(f"| {c} | {s.get('objects', '—')} | {s.get('models', '—')} | {s.get('textured', '—')} | {s.get('sounds', '—')} | "
             f"{fmt(med(d['load']), 0)} | {fmt(med(d['p50']), 2)} | {fmt(med(d['p95']), 2)} | {fmt(med(d['mem']), 0)} | {ok} |")
ed = os.path.join(out, "editor", "manifest.json")
if os.path.isfile(ed):
    m = json.load(open(ed))
    L += ["", f"Editor (janela, vsync ligado): {'ok' if m.get('ok') else 'FALHOU: ' + str(m.get('error'))}. "
          f"Pico de memoria da sessao: {fmt(pico(os.path.join(out, 'editor-time.txt')), 0)} MB.", "", "| Medida | Valor |", "|---|---|"]
    for x in m.get("bench", []):
        v = f"{fmt(x['ms'], 0)} ms" if "ms" in x else f"media {fmt(x.get('quadro_ms_media'), 2)} ms, p95 {fmt(x.get('quadro_ms_p95'), 2)} ms"
        L.append(f"| {x['medida']} | {v} |")
texto = "\n".join(L) + "\n"
open(os.path.join(out, "tabela.md"), "w").write(texto)
print(texto)
EOF
