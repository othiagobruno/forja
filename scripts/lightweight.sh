#!/usr/bin/env bash
# Mede quanto o Forja gasta de CPU e memoria (docs/LIGHTWEIGHT.md).
#   scripts/lightweight.sh            editor parado na copia da cena basica (test_scenes/basic) + `forja run` sem janela
#   BIN=release scripts/lightweight.sh  mesmo, com os binarios de target/release
# Abre UMA janela do editor por ~35 s: nao rode junto com outro teste de janela.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
PERFIL="${BIN:-debug}"
T="${CARGO_TARGET_DIR:-target}/$PERFIL"
# Two builds: built together with the editor, Cargo merges features and the player gets editor-only code
# (bake, ...), +7.7 MB RSS and +1.6 MB footprint in `forja run` (BENCH.md, "Unity parity"). The game is measured as it ships.
if [ "$PERFIL" = release ]; then REL=--release; else REL=; fi
export FORJA_QUEUE_EXACT=1
sh scripts/queue.sh cargo build -q $REL -p forja_editor
sh scripts/queue.sh cargo build -q $REL -p forja_cli -p forja_player

TMP="$(mktemp -d /tmp/forja-leve.XXXX)"
cp -R test_scenes/basic "$TMP/basico"
rm -rf "$TMP/basico/.forja"

# 1. Editor parado: abre, espera 15 s assentar e amostra 10 vezes a cada 2 s (top, que mede o intervalo).
# FORJA_REDESENHO=1: o editor anota a cada segundo acordado quantos quadros fez e quem pediu (egui, eventos
# da janela, hub). Parado nao imprime nada; o trecho so aparece no fim quando CPU ou memoria fogem do normal.
FORJA_REDESENHO=1 RUST_LOG=error "$T/forja_editor" "$TMP/basico" >/dev/null 2>"$TMP/editor.log" &
PID=$!
trap 'kill $PID 2>/dev/null || true; rm -rf "$TMP"' EXIT
sleep 15
top -l 11 -s 2 -pid "$PID" -stats cpu,mem 2>/dev/null | awk '/^[0-9. ]+[0-9]+[KMG]/ {print}' | tail -10 > "$TMP/top.txt" || true
RSS=$(ps -o rss= -p "$PID" | awk '{printf "%.0f", $1/1024}')
# Por categoria (graficos, malloc, codigo): mostra o que sobe quando o numero pula.
FOOT=$(footprint "$PID" 2>/dev/null | head -14 || true)
CPU=$(awk '{s+=$1; n++; if ($1>m) m=$1} END {if (n) printf "%.1f (max %.1f)", s/n, m; else print "?"}' "$TMP/top.txt")
kill "$PID" 2>/dev/null || true; wait "$PID" 2>/dev/null || true

# 2. Jogo sem janela: pico de memoria e tempo de CPU de 600 quadros da cena basica.
# RSS conta tambem o codigo carregado (limpo, o sistema rele do disco): sobe com o tamanho do binario. O footprint
# de pico do proprio forja_player e a memoria suja, a que o celular cobra. Para medir so o player, ele roda
# embrulhado no /usr/bin/time -l, numa pasta com uma copia do forja (o forja procura o forja_player ao lado dele).
TA="$(cd "$T" && pwd)"
W="$TMP/medir"
mkdir -p "$W"
cp "$TA/forja" "$W/forja"
cat > "$W/forja_player" <<EOF
#!/bin/bash
/usr/bin/time -l "$TA/forja_player" "\$@" 2> >(tee -a "$W/player.log" >&2)
EOF
chmod +x "$W/forja_player"
RUN=$( { /usr/bin/time -l "$W/forja" -p "$TMP/basico" run '{"frames": 600}' >/dev/null; } 2>&1 || true )
sleep 0.3
PICO=$(echo "$RUN" | awk '/maximum resident set size/ {printf "%.0f", $1/1048576}')
USER=$(echo "$RUN" | awk '/ user / {print $3}')
PFOOT=$(awk '/peak memory footprint/ {printf "%.1f", $1/1048576}' "$W/player.log" 2>/dev/null)

echo "LEVE perfil=$PERFIL"
echo "  editor parado: CPU media ${CPU}%  memoria ${RSS} MB   (meta: < 2% e < 250 MB)"
[ -n "${FOOT:-}" ] && echo "$FOOT" | sed 's/^/    /'
MAXCPU=$(awk '{if ($1>m) m=$1} END {printf "%.0f", m}' "$TMP/top.txt")
if [ "${MAXCPU:-0}" -gt 20 ] || [ "${RSS:-0}" -gt 400 ]; then
  echo "  fora do normal: o que acordou o editor nos ultimos segundos (FORJA_REDESENHO):"
  grep -E '^(bevy|redesenho|hub)' "$TMP/editor.log" | tail -8 | cut -c1-240 | sed 's/^/    /'
fi
echo "  forja run 600 quadros: pico de memoria ${PICO:-?} MB (RSS), CPU ${USER:-?} s de usuario   (meta: < 150 MB)"
echo "  forja run 600 quadros: footprint de pico do jogo ${PFOOT:-?} MB   (meta: nao subir da base de 17/12: 27,3 MB debug, 22,8 MB release)"
