#!/bin/bash
# Modo dev com hot patch: salvou um .rs do editor ou do runtime, o codigo novo entra na janela aberta,
# sem fechar e sem perder projeto, cena, selecao nem camera.
#
#   make dev-hot                   abre na tela inicial
#   make dev-hot P=projects/ilha   abre um projeto direto
#   Ctrl+C fecha tudo. Fechar a janela do editor tambem encerra.
#
# Usa o `dx serve --hot-patch` do Dioxus (na mesma versao do subsecond que o Bevy usa) e compila SO em
# target/hot: a feature hotpatch muda o Bevy, e no target/ do make dev isso recompilaria tudo de novo.
# A primeira vez compila o editor inteiro em target/hot (minutos); depois, so o que mudou.
#
# Quando o patch nao cabe (struct ou campo novo, Cargo.toml, codigo de inicio do app, static), o dx
# recompila e reabre; o editor volta onde estava (FORJA_DEV_RESTORE) e o motivo aparece aqui.
# Sem o dx certo, cai no make dev de sempre (reabre a janela) e diz por que.
set -u
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="$PWD/target/hot"
export RUST_LOG="${RUST_LOG:-warn,bevy_egui=error}"
export FORJA_DEV_RESTORE=1
# Sessao propria: com o make dev aberto junto, um nao reabre no projeto do outro.
export FORJA_DEV_SESSION="${FORJA_DEV_SESSION:-$HOME/.forja/dev-session-hot.json}"

say() { printf '\033[1;38;5;209m[forja dev-hot]\033[0m %s\n' "$*"; }

PROJ="${1:-}"
[ -z "$PROJ" ] || [ -f "$PROJ/forja.json" ] || { echo "Nao achei um projeto Forja em '$PROJ' (falta forja.json)."; exit 1; }
# O dx abre o app de dentro do pacote .app, em outra pasta: o projeto vai com caminho completo.
[ -z "$PROJ" ] || PROJ="$(cd "$PROJ" && pwd)"

fallback() {
  say "sem hot patch: $1"
  say "usando o modo de reabrir (make dev): a cada mudanca a janela reabre no mesmo projeto e camera"
  exec ./scripts/dev.sh ${PROJ:+"$PROJ"}
}
# O dx tem que ser da mesma versao do subsecond do Bevy (Cargo.lock), senao o patch nao conversa com o app.
WANT="$(awk '$0 == "name = \"subsecond\"" { getline; gsub(/[^0-9.]/, ""); print; exit }' Cargo.lock)"
command -v dx >/dev/null 2>&1 || fallback "falta o dx $WANT (cargo install dioxus-cli --version $WANT --locked)"
HAVE="$(dx --version 2>/dev/null | awk '{ print $2 }')"
[ "$HAVE" = "$WANT" ] || fallback "o dx instalado e $HAVE, mas o Bevy usa o subsecond $WANT (cargo install dioxus-cli --version $WANT --locked --force)"

FIFO="$(mktemp -u /tmp/forja-dev-hot.XXXXXX)"
mkfifo "$FIFO" || fallback "nao consegui criar $FIFO"
DX=""
stop() { [ -n "$DX" ] && kill "$DX" 2>/dev/null && wait "$DX" 2>/dev/null; DX=""; }
trap 'stop; rm -f "$FIFO"; say "fechado"; exit 0' INT TERM
trap 'rm -f "$FIFO"' EXIT

say "compilando em target/hot (a primeira vez demora; depois so o que mudou)"
while true; do
  # Prioridade baixa: o Mac e a janela aberta continuam respondendo enquanto compila.
  nice -n 10 dx serve --hot-patch -p forja_editor --features hotpatch --interactive false --always-on-top false \
    ${PROJ:+--args "$PROJ"} >"$FIFO" 2>&1 &
  DX=$!
  again=""
  while IFS= read -r line; do
    plain="$(printf '%s' "$line" | sed $'s/\033\\[[0-9;]*m//g')"
    case "$plain" in
      *"[forja dev-hot]"*) say "${plain##*\[forja dev-hot\] }" ;;
      *"Hot-patching: "*" took "*) say "patch pronto: ${plain##*Hot-patching: }" ;;
      *"Build completed successfully"*) say "compilado: ${plain##*successfully in }" ;;
      *"Starting full rebuild: "*) say "reabrindo: o patch nao coube (${plain##*full rebuild: }); recompila e volta no mesmo projeto e camera" ;;
      *"Failed to hot-patch app"*) say "o patch falhou: ${plain##*hot-patch app: }" ;;
      *"no ASLR reference"*) say "patch ignorado: a janela ainda nao estava conectada ao dx; salve de novo" ;;
      *"requires a full rebuild"*) say "reabrindo: abrir de novo um app com hot patch pede compilacao inteira" ;;
      *"Build failed"*) echo "$line"; say "a compilacao falhou (veja acima); a janela aberta continua com o codigo de antes" ;;
      *"exited gracefully"*) say "janela fechada"; stop; exit 0 ;;
      *"exited with error"*)
        say "reabrindo: o editor caiu (${plain##*exited with error: }). Depois de um patch, quase sempre e struct ou campo novo, que so entra recompilando."
        again=1; stop; break ;;
      *"A new dx version"*|*"Serving your app"*|*"Press "*|*"----------"*|*"Bindless textures"*) ;;
      *) echo "$line" ;;
    esac
  done <"$FIFO"
  [ -n "$again" ] || { stop; say "o dx parou"; exit 1; }
done
