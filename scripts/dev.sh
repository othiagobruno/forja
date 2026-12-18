#!/bin/bash
# Modo dev do Forja (parecido com "yarn dev"): compila, abre o editor e, quando o codigo muda,
# recompila e reabre sozinho. Se a compilacao falhar, a versao aberta continua e o erro aparece aqui.
#
#   scripts/dev.sh                     abre na tela inicial e reabre com commit novo, depois de 15 s sem outro
#   scripts/dev.sh caminho/do/projeto  abre um projeto direto
#   scripts/dev.sh --arquivos          reabre ~3 s depois de qualquer arquivo salvo (com muitos bots editando,
#                                      recompila sem parar e pega codigo pela metade; bom quando so voce edita)
#   Ctrl+C fecha tudo. Fechar a janela do editor tambem encerra.
#   CALMA=15 scripts/dev.sh            segundos de calma antes de compilar (padrao 15 com commits, 3 com --arquivos)
# O editor so e reaberto quando o programa compilado mudou de verdade (doc ou comentario nao reabre), e
# volta no mesmo projeto, cena, selecao, camera e aba (FORJA_DEV_RESTORE).
set -u
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
# Log do Bevy so com avisos e erros; RUST_LOG=info scripts/dev.sh mostra tudo.
export RUST_LOG="${RUST_LOG:-warn,bevy_egui=error}"
# O editor guarda e restaura a sessao (projeto, cena, selecao, camera, aba) entre uma reabertura e outra.
export FORJA_DEV_RESTORE=1

# Sem projeto: o editor abre na tela inicial, como o app de verdade (pedido do usuario).
PROJ=""
MODE="commits"
for a in "$@"; do
  case "$a" in
    --arquivos) MODE="arquivos" ;;
    --commits) MODE="commits" ;;
    -h|--help) sed -n '2,11p' "$0"; exit 0 ;;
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
    find crates Cargo.toml -type f \( -name '*.rs' -o -name '*.toml' -o -name '*.md' -o -name '*.ttf' -o -name '*.wesl' -o -name '*.wgsl' -o -name '*.png' \) -exec stat -f '%m' {} + 2>/dev/null | sort -n | tail -1
  fi
}
build() {
  say "compilando..."
  local t0=$SECONDS
  # Prioridade baixa: o editor aberto e o resto do Mac continuam respondendo enquanto compila.
  # Primeiro so o editor (e o que ele precisa para abrir); a CLI e o player vem depois, em segundo plano.
  if nice -n 10 sh scripts/queue.sh cargo build -q -p forja_editor; then
    say "pronto em $((SECONDS - t0)) s"
    ( nice -n 15 sh scripts/queue.sh cargo build -q -p forja_cli -p forja_player >/dev/null 2>&1 & )
  else
    say "a compilacao falhou (veja acima); a versao aberta continua"
    return 1
  fi
}
binmark() { stat -f '%m %z' "$BIN" 2>/dev/null; }
start() { if [ -n "$PROJ" ]; then "$BIN" "$PROJ" & else "$BIN" & fi; PID=$!; say "editor aberto: ${PROJ:-tela inicial} ($(git log -1 --format='%h %s' | cut -c1-70))"; }
stop() { [ -n "$PID" ] && kill "$PID" 2>/dev/null && wait "$PID" 2>/dev/null; PID=""; }
trap 'stop; say "fechado"; exit 0' INT TERM

say "modo: reinicia a cada $( [ "$MODE" = commits ] && echo 'commit novo' || echo 'arquivo salvo' )"
# Abre na hora a versao que ja existe e compila a nova por tras; quando ficar pronta, troca
# (voltando no mesmo projeto e camera). Antes, esperava a compilacao inteira para abrir (~50 s).
seen="$(stamp)"
if [ -x "$BIN" ]; then
  say "abrindo a versao anterior enquanto compila a nova"
  start
  before="$(binmark)"
  if build && [ "$(binmark)" != "$before" ]; then stop; start; fi
else
  build || exit 1
  start
fi
while true; do
  sleep 2
  if [ -n "$PID" ] && ! kill -0 "$PID" 2>/dev/null; then say "janela fechada"; exit 0; fi
  now="$(stamp)"
  [ "$now" = "$seen" ] && continue
  calma="${CALMA:-$( [ "$MODE" = commits ] && echo 15 || echo 3 )}"
  if [ "$MODE" = "commits" ]; then
    say "commit novo: $(git log -1 --format='%h %s' | cut -c1-70) (recompila depois de $calma s sem outro)"
  fi
  # Espera parar de mudar: so compila depois de $calma s sem arquivo salvo (ou commit novo).
  quiet=0
  while [ "$quiet" -lt "$calma" ]; do
    sleep 1; quiet=$((quiet + 1))
    if [ -n "$PID" ] && ! kill -0 "$PID" 2>/dev/null; then say "janela fechada"; exit 0; fi
    [ "$(stamp)" != "$now" ] && { now="$(stamp)"; quiet=0; }
  done
  before="$(binmark)"
  # Se falhar (codigo de alguem pela metade), tenta de novo na proxima mudanca ou depois da mesma calma.
  if build; then
    seen="$now"
    if [ "$(binmark)" = "$before" ]; then say "nada mudou no programa; o editor continua aberto"; else stop; start; fi
  else
    sleep "$calma"
  fi
done
