#!/bin/bash
# Modo dev do Forja (parecido com "yarn dev"): compila, abre o editor e, quando o codigo muda,
# recompila e reabre sozinho. Se a compilacao falhar, a versao aberta continua e o erro aparece aqui.
#
#   scripts/dev.sh                     abre na tela inicial (escolher projeto) e reinicia a cada commit novo
#   scripts/dev.sh caminho/do/projeto  abre outro projeto
#   scripts/dev.sh --arquivos          reinicia a cada arquivo salvo (mais rapido, mas pega codigo pela metade)
#   Ctrl+C fecha tudo. Fechar a janela do editor tambem encerra.
#   CALMA=60 scripts/dev.sh            com commits chegando, so recompila depois de N s sem commit novo
#                                      (padrao 60; com 11 bots enviando, recompilar a cada um travava o Mac)
set -u
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
# Log do Bevy so com avisos e erros; RUST_LOG=info scripts/dev.sh mostra tudo.
export RUST_LOG="${RUST_LOG:-warn,bevy_egui=error}"

# Sem projeto: o editor abre na tela inicial, como o app de verdade (pedido do usuario).
PROJ=""
MODE="commits"
for a in "$@"; do
  case "$a" in
    --arquivos) MODE="arquivos" ;;
    -h|--help) sed -n '2,9p' "$0"; exit 0 ;;
    *) PROJ="$a" ;;
  esac
done
[ -z "$PROJ" ] || [ -f "$PROJ/forja.json" ] || { echo "Nao achei um projeto Forja em '$PROJ' (falta forja.json)."; exit 1; }

BIN="${CARGO_TARGET_DIR:-target}/debug/forja_editor"
PID=""
say() { printf '\033[1;38;5;209m[forja dev]\033[0m %s\n' "$*"; }

# Marca do que ja foi visto: o commit atual, ou o arquivo de codigo mais recente.
stamp() {
  if [ "$MODE" = "commits" ]; then
    git rev-parse HEAD 2>/dev/null
  else
    find crates -type f \( -name '*.rs' -o -name '*.toml' -o -name '*.md' -o -name '*.ttf' \) -exec stat -f '%m' {} + 2>/dev/null | sort -n | tail -1
  fi
}
build() {
  say "compilando..."
  local t0=$SECONDS
  # Prioridade baixa: o editor aberto e o resto do Mac continuam respondendo enquanto compila.
  if nice -n 10 cargo build -q -p forja_editor -p forja_cli -p forja_player; then
    say "pronto em $((SECONDS - t0)) s"
  else
    say "a compilacao falhou (veja acima); a versao aberta continua"
    return 1
  fi
}
start() { if [ -n "$PROJ" ]; then "$BIN" "$PROJ" & else "$BIN" & fi; PID=$!; say "editor aberto: ${PROJ:-tela inicial} ($(git log -1 --format='%h %s' | cut -c1-70))"; }
stop() { [ -n "$PID" ] && kill "$PID" 2>/dev/null && wait "$PID" 2>/dev/null; PID=""; }
trap 'stop; say "fechado"; exit 0' INT TERM

say "modo: reinicia a cada $( [ "$MODE" = commits ] && echo 'commit novo' || echo 'arquivo salvo' )"
build || exit 1
start
seen="$(stamp)"
while true; do
  sleep 2
  if [ -n "$PID" ] && ! kill -0 "$PID" 2>/dev/null; then say "janela fechada"; exit 0; fi
  now="$(stamp)"
  [ "$now" = "$seen" ] && continue
  if [ "$MODE" = "commits" ]; then
    # Espera a fila de commits acalmar: so compila quando ficar CALMA s sem commit novo.
    say "commit novo: $(git log -1 --format='%h %s' | cut -c1-70) (recompila depois de ${CALMA:-60} s sem outro)"
    quiet=0
    while [ "$quiet" -lt "${CALMA:-60}" ]; do
      sleep 5; quiet=$((quiet + 5))
      if [ -n "$PID" ] && ! kill -0 "$PID" 2>/dev/null; then say "janela fechada"; exit 0; fi
      [ "$(stamp)" != "$now" ] && { now="$(stamp)"; quiet=0; }
    done
  else
    say "codigo mudou"
    sleep 1 # deixa terminar de gravar
  fi
  # Se falhar (codigo de algum bot pela metade), tenta de novo depois da mesma calma, sem esperar commit.
  if build; then seen="$now"; stop; start; else say "tento de novo em ${CALMA:-60} s"; fi
done
