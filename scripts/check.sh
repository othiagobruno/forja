#!/bin/sh
# Checagem obrigatoria antes de pedir revisao: compila, testa e passa o clippy sem avisos.
# No maximo 2 compilacoes ao mesmo tempo no Mac, de qualquer pasta ou copia: scripts/queue.sh.
set -e
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
# No maximo 2 compilacoes ao mesmo tempo no Mac (scripts/queue.sh): espera uma vaga e segura ate o fim.
[ -n "${FORJA_FILA_VAGA:-}" ] || exec sh scripts/queue.sh sh scripts/check.sh "$@"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
echo "== jobs: $CARGO_BUILD_JOBS"
# Engine generica (AGENTS.md): palavra de jogo barra (GUARDA_ESTRITO=0 so avisa).
sh scripts/guard-generic.sh
# Licenses (LICENSING.md): nothing that blocks closed games inside the player, and the notices up to date.
python3 scripts/notices.py --check
# A test file missing from tests/all.rs would never run.
for f in crates/forja_runtime/tests/*.rs; do
  n=$(basename "$f" .rs)
  case $n in all) continue ;; esac
  grep -qx "mod $n;" crates/forja_runtime/tests/all.rs || grep -qx "name = \"$n\"" crates/forja_runtime/Cargo.toml || { echo "$f never runs: add \"mod $n;\" to crates/forja_runtime/tests/all.rs"; exit 1; }
done
# Clippy does everything `cargo check` does, so running both compiled the workspace twice. First: it fails fastest.
cargo clippy --workspace --all-targets -- -D warnings
# O teste de captura da loja (forja_cli/tests/capture.rs) roda o jogo: forja_player precisa existir ao lado do forja.
# --workspace --bin: the same pieces as the tests below. `-p forja_player` compiled Bevy once more just for it.
cargo build --workspace --bin forja_player
cargo test --workspace
echo "CHECK OK"
