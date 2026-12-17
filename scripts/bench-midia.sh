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
# Percurso (peca 20, cena montada pela camera): a camera anda 1200 m em 30 s; a tabela traz FPS, maior quadro,
# malhas desenhadas por quadro e a memoria acima da base ao longo do caminho (amostras do `footprint` a cada 0,5 s).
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

# Memoria ao longo da execucao: o footprint do macOS (inclui a placa de video) a cada meio segundo, "ms MB".
agora() { perl -MTime::HiRes=time -e 'printf "%d\n", time * 1000'; }
amostra() {
  t0=$(agora)
  while kill -0 "$1" 2>/dev/null; do
    footprint -p "$1" 2>/dev/null | awk -v t="$(( $(agora) - t0 ))" '/Footprint:/ { for (i = 1; i < NF; i++) if ($i == "Footprint:") { v = $(i + 1); u = $(i + 2) }
      if (u == "GB") v *= 1024; if (u == "KB") v /= 1024; printf "%d %.0f\n", t, v; exit }' >> "$2"
    sleep 0.5
  done
}

# Cada cena direto no forja_player, uma rodada de tudo por vez, para a carga do Mac pesar igual em todas.
# "until": "false" faz o jogo desenhar todo quadro (sem ele, o run so desenha perto das fotos).
# percurso (peca 20): a camera anda de ponta a ponta de uma faixa de 1200 m em 30 s; FORJA_SERIE conta as malhas desenhadas.
PERCURSO_Q=1800
for r in $(seq 1 "$RODADAS"); do
  for cena in basica pequena media cheia percurso; do
    dir="$SAIDA/rodadas/$cena-$r"
    mkdir -p "$dir"
    q=$QUADROS
    if [ "$cena" = percurso ]; then q=$PERCURSO_Q; fi
    if [ "$cena" = basica ]; then proj="$SAIDA/basico"; plano="{\"frames\":$q,\"seed\":1,\"screenshots\":[$q],\"until\":\"false\"}"
    else proj="$PROJ"; plano="{\"scene\":\"$cena\",\"frames\":$q,\"seed\":1,\"screenshots\":[$q],\"until\":\"false\"}"; fi
    echo "$plano" > "$dir/plan.json"
    FORJA_SERIE=1 /usr/bin/time -l "$BIN/forja_player" "$proj" --plan "$dir/plan.json" --out "$dir" > "$dir/log.txt" 2> "$dir/time.txt" &
    pid=$!
    sleep 0.2
    # /usr/bin/time e o pai: a memoria e do forja_player, filho dele.
    jogo=$(pgrep -P "$pid" forja_player || echo "$pid")
    if [ "$cena" = basica ] || [ "$cena" = percurso ]; then amostra "$jogo" "$dir/mem.txt"; fi
    wait "$pid" || true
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
dados = {c: {"load": [], "p50": [], "p95": [], "mem": [], "ok": []} for c in cenas + ["percurso"]}
amostras = {"basica": [], "percurso": []}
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
    mf = os.path.join(d, "mem.txt")
    if cena in amostras and os.path.isfile(mf):
        amostras[cena].append({"mem": [tuple(map(float, l.split())) for l in open(mf) if len(l.split()) == 2], "rep": r})
L = ["# Prova de escala", "",
     f"Pasta: `{out}`. Projeto: {b['models']} modelos, {b['textures']} texturas, {b['sounds']} sons, {fmt(b['media_mb'])} MB de midia. "
     f"Release, sem janela, desenhando todo quadro. Mediana de {len(dados['cheia']['load'])} rodadas de {b['frames']} quadros.", "",
     f"- Checar o projeto inteiro: {fmt(b['check_ms'])} ms ({b['check_errors']} erros). Ler as 3 cenas: {fmt(b['read_scenes_ms'])} ms. Gerar: {fmt(b['make_ms'] / 1000)} s.",
     f"- Primeira carga (compila os shaders): {b['first_load_ms']} ms.", "",
     "| Cena | Objetos | Modelos | Com textura | Sons | Carga (ms) | Quadro p50 (ms) | Quadro p95 (ms) | Memoria (MB) | ok |",
     "|---|---|---|---|---|---|---|---|---|---|"]
for c in cenas:
    d, s = dados[c], b["scenes"].get(c, {})
    ok = "sim" if d["ok"] and all(d["ok"]) else "nao"
    L.append(f"| {c} | {s.get('objects', '—')} | {s.get('models', '—')} | {s.get('textured', '—')} | {s.get('sounds', '—')} | "
             f"{fmt(med(d['load']), 0)} | {fmt(med(d['p50']), 2)} | {fmt(med(d['p95']), 2)} | {fmt(med(d['mem']), 0)} | {ok} |")
# Percurso: FPS, picos, malhas desenhadas e memoria acima da base ao longo do caminho.
base = med([v for a in amostras["basica"] for _, v in a["mem"]])
if amostras["percurso"]:
    L += ["", "## Percurso (peca 20)", "",
          f"Faixa de {fmt(b.get('path', {}).get('length_m'), 0)} m com {b.get('path', {}).get('objects')} objetos; a camera anda de ponta a ponta em 30 s. "
          f"Base (testes/basico, mediana do footprint durante a execucao): {fmt(base, 0)} MB.", "",
          "| Rodada | FPS medio | Quadro p95 | Maior quadro (segundo) | Malhas desenhadas (min / media / max) | Memoria acima da base (min / max / fim) | Solta memoria |",
          "|---|---|---|---|---|---|---|"]
    for k, a in enumerate(amostras["percurso"], 1):
        t = a["rep"]["timing"]; dr = t.get("drawn") or {}
        pts = t.get("per_second") or []
        pior = max(pts, key=lambda x: x["max_ms"]) if pts else None
        # So depois da carga: o comeco da execucao ainda esta montando a cena.
        corte = [v - base for ms, v in a["mem"] if ms >= (t.get("load_ms") or 0)] if base else []
        solta = "—" if not corte else ("sim" if max(corte) - corte[-1] > 0.25 * max(max(corte), 1) else "nao")
        L.append(f"| {k} | {fmt(1000 / t['frame_ms']['avg'], 0) if t['frame_ms'].get('avg') else '—'} | {fmt(t['frame_ms']['p95'], 2)} ms | "
                 f"{fmt(pior['max_ms'], 1) + ' ms (' + str(pior['s']) + ' s)' if pior else '—'} | {dr.get('camera_min', '—')} / {fmt(dr.get('camera'), 0) if dr else '—'} / {dr.get('camera_max', '—')} | "
                 f"{fmt(min(corte), 0) if corte else '—'} / {fmt(max(corte), 0) if corte else '—'} / {fmt(corte[-1], 0) if corte else '—'} MB | {solta} |")
    a = amostras["percurso"][-1]
    load = a["rep"]["timing"].get("load_ms") or 0
    pts = [(ms, v) for ms, v in a["mem"] if ms >= load]
    if base and len(pts) > 1:
        # Pelo trecho do caminho: o jogo anda em ritmo fixo por quadro, entao o tempo apos a carga e a posicao.
        ini, fim = pts[0][0], pts[-1][0]
        marcos = [min(pts, key=lambda p: abs(p[0] - (ini + (fim - ini) * k / 10))) for k in range(11)]
        L += ["", "Memoria acima da base ao longo do caminho (ultima rodada):", "", "| Trecho | " + " | ".join(f"{k * 10}%" for k in range(11)) + " |",
              "|---|" + "---|" * 11, "| MB | " + " | ".join(fmt(v - base, 0) for _, v in marcos) + " |"]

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
