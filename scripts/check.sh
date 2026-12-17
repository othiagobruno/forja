#!/bin/sh
# Checagem obrigatoria antes de pedir revisao: compila, testa e passa o clippy sem avisos.
# Todos trabalham na mesma pasta (a main), entao o target/ e um so e o lock do cargo enfileira os builds.
set -e
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}"
echo "== jobs: $CARGO_BUILD_JOBS"
# Engine generica (AGENTS.md): palavra de jogo barra (GUARDA_ESTRITO=0 so avisa).
sh scripts/guarda-generico.sh
cargo check --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
echo "CHECK OK"
