#!/usr/bin/env bash
# Prova de escala (docs/BENCH.md, "Prova de escala"): projeto gerado com 80 modelos, 900 texturas e 250 sons,
# copiados dos arquivos reais do repositorio, medido em release. Rode de novo a cada frente fechada.
#
# Uso (na raiz do projeto, no Mac, com ninguem compilando):
#   scripts/bench-media.sh              # compila em release e mede sem janela (RODADAS por cena)
#   scripts/bench-media.sh --editor     # tambem no editor: abrir a cena, Jogar, quadros e Parar (abre a janela)
#   scripts/bench-media.sh --sem-build  # usa o que ja esta compilado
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
  sh scripts/queue.sh cargo build --release $pkgs
fi

mkdir -p "$SAIDA"
PROJ="$SAIDA/projeto"
echo "gerando e medindo sem janela em $PROJ"
"$BIN/forja" bench midia --keep "$PROJ" --frames "$QUADROS" > "$SAIDA/bench.json"
cp -R test_scenes/basic "$SAIDA/basico"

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
  for cena in basica pequena media cheia percurso percurso_sem_oclusao percurso_regioes percurso_dormir; do
    # Variacao que este binario nao gerou (medida de antes): pula.
    arq=${cena%_sem_oclusao}
    if [ "$cena" != basica ] && [ ! -f "$PROJ/scenes/$arq.scene.json" ]; then continue; fi
    dir="$SAIDA/rodadas/$cena-$r"
    mkdir -p "$dir"
    q=$QUADROS
    case "$cena" in percurso*) q=$PERCURSO_Q ;; esac
    # A variavel vazia ja desligaria a oclusao (o jogo so olha se ela existe): so entra nesta cena.
    extra=FORJA_SERIE=1
    if [ "$cena" = percurso_sem_oclusao ]; then extra="FORJA_SERIE=1 FORJA_X_SEM_OCLUSAO=1"; fi
    if [ "$cena" = basica ]; then proj="$SAIDA/basico"; plano="{\"frames\":$q,\"seed\":1,\"screenshots\":[$q],\"until\":\"false\"}"
    else proj="$PROJ"; plano="{\"scene\":\"$arq\",\"frames\":$q,\"seed\":1,\"screenshots\":[$q],\"until\":\"false\"}"; fi
    echo "$plano" > "$dir/plan.json"
    # shellcheck disable=SC2086
    env $extra /usr/bin/time -l "$BIN/forja_player" "$proj" --plan "$dir/plan.json" --out "$dir" > "$dir/log.txt" 2> "$dir/time.txt" &
    pid=$!
    sleep 0.2
    # /usr/bin/time e o pai: a memoria e do forja_player, filho dele.
    jogo=$(pgrep -P "$pid" forja_player || echo "$pid")
    case "$cena" in basica|percurso*) amostra "$jogo" "$dir/mem.txt" ;; esac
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
variacoes = ["percurso", "percurso_sem_oclusao", "percurso_regioes", "percurso_dormir"]
dados = {c: {"load": [], "p50": [], "p95": [], "mem": [], "ok": []} for c in cenas + variacoes}
amostras = {c: [] for c in ["basica"] + variacoes}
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
# Percurso: FPS, picos, malhas desenhadas e memoria acima da base ao longo do caminho, por variacao.
base = med([v for a in amostras["basica"] for _, v in a["mem"]])
def depois_da_carga(a):
    load = a["rep"]["timing"].get("load_ms") or 0
    # A ultima amostra pode cair no fechamento do jogo (memoria ja solta): fica de fora.
    return [(ms, v - base) for ms, v in a["mem"] if ms >= load][:-1]
nomes = {"percurso": "sem regioes", "percurso_sem_oclusao": "sem regioes, sem oclusao", "percurso_regioes": "regioes (64 m, carga 160 m)",
         "percurso_dormir": "regioes + dormir a 60 m"}
feitas = [v for v in variacoes if amostras[v]]
if feitas and base:
    p = b.get("path", {})
    L += ["", "## Percurso (peca 20)", "",
          f"Faixa de {fmt(p.get('length_m'), 0)} m com {p.get('objects')} objetos; a camera anda de ponta a ponta em 1800 quadros, desenhando todos. "
          f"Base (test_scenes/basic, footprint durante a execucao): {fmt(base, 0)} MB. Mediana das rodadas; memoria da ultima rodada.", "",
          "| Variacao | FPS medio | Quadro p95 | Maior quadro (segundo) | Malhas desenhadas media (min-max) | Regioes entraram / sairam, pior trabalho | Imagens na memoria (inicio / pico / fim) | Dormindo no fim | Memoria acima da base (min / max / fim) | Solta memoria |",
          "|---|---|---|---|---|---|---|---|---|---|"]
    for v in feitas:
        rs = [a["rep"]["timing"] for a in amostras[v]]
        fps = med([1000 / t["frame_ms"]["avg"] for t in rs if t["frame_ms"].get("avg")])
        p95 = med([t["frame_ms"]["p95"] for t in rs])
        piores = [max(t.get("per_second") or [{"max_ms": t["frame_ms"]["max"], "s": "?"}], key=lambda x: x["max_ms"]) for t in rs]
        pior = sorted(piores, key=lambda x: x["max_ms"])[len(piores) // 2]
        dr = [t.get("drawn") or {} for t in rs]
        cam = med([d["camera"] for d in dr if d])
        rg = rs[-1].get("regions")
        reg = f"{rg['entered']} / {rg['left']}, {fmt(rg['worst_ms'], 2)} ms" if rg else "—"
        dorm = str(rg["asleep"]) if rg else "—"
        im = (rg or {}).get("images")
        imgs = f"{im['first']} / {im['peak']} / {im['now']}" if im else "—"
        c = depois_da_carga(amostras[v][-1])
        mv = [x for _, x in c]
        # Solta: depois do pico, a memoria cai pelo menos 10% dele em algum ponto (com regioes ela sobe e desce).
        top = mv.index(max(mv)) if mv else 0
        solta = "—" if not mv else ("sim" if max(mv) - min(mv[top:]) >= 0.1 * max(max(mv), 1) else "nao")
        L.append(f"| {nomes[v]} | {fmt(fps, 0)} | {fmt(p95, 2)} ms | {fmt(pior['max_ms'], 1)} ms ({pior['s']} s) | "
                 f"{fmt(cam, 0)} ({dr[-1].get('camera_min', '—')}-{dr[-1].get('camera_max', '—')}) | {reg} | {imgs} | {dorm} | "
                 f"{fmt(min(mv), 0) if mv else '—'} / {fmt(max(mv), 0) if mv else '—'} / {fmt(mv[-1], 0) if mv else '—'} MB | {solta} |")
    for v in feitas:
        c = depois_da_carga(amostras[v][-1])
        if len(c) < 2: continue
        ini, fim = c[0][0], c[-1][0]
        marcos = [min(c, key=lambda q: abs(q[0] - (ini + (fim - ini) * k / 10))) for k in range(11)]
        if v == feitas[0]:
            L += ["", "Memoria acima da base ao longo do caminho (MB, ultima rodada):", "", "| Variacao | " + " | ".join(f"{k * 10}%" for k in range(11)) + " |", "|---|" + "---|" * 11]
        L.append(f"| {nomes[v]} | " + " | ".join(fmt(x, 0) for _, x in marcos) + " |")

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
