#!/usr/bin/env bash
# Prova na janela do editor das pecas genericas (docs/PECAS_GENERICAS.md, item 34): cada projeto de testes/ aberto
# no editor de verdade, cada cena aberta, jogada uns 3 s e parada, com foto do editor e do jogo, quadros do jogo
# e os erros do log. Abre a janela; nada vai para o celular.
#
# Uso (na raiz do projeto, no Mac):
#   scripts/prova-editor.sh                 # compila o editor em release (pela fila) e prova todos os testes/
#   scripts/prova-editor.sh telas som       # so esses projetos
#   scripts/prova-editor.sh --sem-build ... # usa o que ja esta compilado
# Variaveis: SAIDA (/tmp/forja-prova-<hora>), CARGO_TARGET_DIR (target), ERRO_ESPERADO (cenas com erro de proposito).
# Saida: SAIDA/<projeto>/ com as fotos, manifest.json e folha.png (janela, cena e jogo lado a lado, uma linha por cena);
# SAIDA/resumo.txt com a tabela. Sai com 1 se algum projeto falhou.
set -euo pipefail
cd "$(dirname "$0")/.."

SAIDA=${SAIDA:-/tmp/forja-prova-$(date +%H%M%S)}
BUILD=1
PROJETOS=()
for a in "$@"; do
  case "$a" in
    --sem-build) BUILD=0 ;;
    -*) echo "opcao desconhecida: $a"; exit 2 ;;
    *) PROJETOS+=("$a") ;;
  esac
done
BIN=${CARGO_TARGET_DIR:-target}/release
if [ "$BUILD" = 1 ]; then sh scripts/fila.sh cargo build --release -p forja_editor -p forja_cli -p forja_player; fi
if [ ${#PROJETOS[@]} = 0 ]; then
  for d in testes/*/; do [ -f "$d/forja.json" ] && PROJETOS+=("$(basename "$d")"); done
fi

# Pecas que cada projeto prova e partes do roteiro alem de abrir e jogar as cenas.
pecas() {
  case "$1" in
    basico) echo "2 11" ;; telas) echo "1 2 3" ;; materiais|luz) echo "4" ;; shader) echo "5" ;; particulas) echo "6" ;;
    veiculo) echo "7 11" ;; caminhos) echo "8 11" ;; som) echo "9" ;; terreno) echo "10" ;; animacao) echo "12" ;;
    dados) echo "14" ;; servicos) echo "15" ;; celular) echo "16 11" ;; regioes) echo "20" ;; *) echo "-" ;;
  esac
}
extra() {
  case "$1" in
    basico) echo ",montar" ;; telas) echo ",montar-telas" ;; regioes) echo ",regioes" ;; *) echo "" ;;
  esac
}

mkdir -p "$SAIDA"
falhou=0
for p in "${PROJETOS[@]}"; do
  dir="testes/$p"
  [ -f "$dir/forja.json" ] || { echo "sem projeto: $dir"; falhou=1; continue; }
  cenas=$(cd "$dir/scenes" && ls *.scene.json | sed 's/\.scene\.json$//' | paste -sd, -)
  echo "== $p: $cenas"
  out="$SAIDA/$p"
  mkdir -p "$out"
  if FORJA_EDITOR_TEST="$out" FORJA_EDITOR_SUITE="pecas$(extra "$p")" FORJA_EDITOR_CENAS="$cenas" \
      FORJA_EDITOR_ERRO_ESPERADO="${ERRO_ESPERADO:-}" "$BIN/forja_editor" "$dir" > "$out/saida.txt" 2>&1; then
    echo "   ok"
  else
    echo "   FALHOU: $(grep -m1 'FALHOU' "$out/saida.txt" || tail -1 "$out/saida.txt")"
    falhou=1
  fi
done

# Tabela: por cena, entrar no Jogar, FPS e p95 do jogo, erros, avisos e a variacao da foto do jogo.
python3 - "$SAIDA" "${PROJETOS[@]}" <<'PY' | tee "$SAIDA/resumo.txt"
import json, sys, os, re
saida, projetos = sys.argv[1], sys.argv[2:]
print(f"{'projeto':<11} {'cena':<22} {'Jogar ms':>8} {'FPS':>5} {'p95':>6} {'erros':>5} {'avisos':>6} {'foto':>5}")
for p in projetos:
    m = os.path.join(saida, p, "manifest.json")
    if not os.path.exists(m):
        print(f"{p:<11} sem manifest (o editor caiu antes do fim)"); continue
    j = json.load(open(m))
    b = {x["medida"]: x for x in j.get("bench", [])}
    cenas = [k[len("log da cena "):] for k in b if k.startswith("log da cena ")]
    for c in cenas:
        jg, q, lg, ft = b.get(f"entrar no Jogar {c}", {}), b.get(f"jogo {c}", {}), b[f"log da cena {c}"], b.get(f"foto do jogo {c}: variacao", {})
        print(f"{p:<11} {c:<22} {str(jg.get('ms')):>8} {str(q.get('fps')):>5} {str(q.get('quadro_ms_p95')):>6} {len(lg['erros']):>5} {lg['avisos']:>6} {str(ft.get('valor')):>5}")
    print(f"{p:<11} {'-> ' + ('OK' if j['ok'] else 'FALHOU: ' + str(j['error'])[:160])}")
    for w in j.get("warnings", []): print(f"{'':<11} aviso: {w[:160]}")
PY
echo "fotos e folhas em $SAIDA"
exit $falhou
