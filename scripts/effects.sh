#!/bin/sh
# Luz e visual (docs/EFFECTS.md): foto e custo de cada estilo em cada qualidade, sem abrir janela.
#   scripts/effects.sh [pasta_de_saida]        (padrao /tmp/forja-efeitos)
# Usa test_scenes/light. Cada rodada desenha todos os quadros (until "false" + foto no fim), entao frame_ms
# inclui o desenho; a memoria e o pico do processo (/usr/bin/time -l). "base" = mesma cena sem o
# componente visual (o visual antigo), para comparar. QUALS="high" mede so uma qualidade; NOBUILD=1 usa os binarios que ja existem.
set -e
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
OUT="${1:-/tmp/forja-efeitos}"
FRAMES="${FRAMES:-300}"
BIN="${BIN:-debug}"
mkdir -p "$OUT"
[ -n "$NOBUILD" ] || { [ "$BIN" = release ] && sh scripts/queue.sh cargo build -q --release -p forja_cli -p forja_player || sh scripts/queue.sh cargo build -q -p forja_cli -p forja_player; }
F="target/$BIN/forja"

run() { # nome qualidade visual hora
  plan="{\"frames\":$FRAMES,\"until\":\"false\",\"screenshots\":[$FRAMES],\"screen\":[1280,720],\"quality\":\"$2\",\"edits\":[{\"frame\":1,\"upsert\":[
    {\"id\":\"camera\",\"components\":{\"camera\":{\"fov\":55},\"visual\":$3}},
    {\"id\":\"sol\",\"components\":{\"light\":{\"kind\":\"directional\",\"color\":\"#fff4e0\",\"intensity\":9000,\"shadows\":true,\"time_of_day\":$4}}}]}]}"
  rep=$( { /usr/bin/time -l "$F" -p test_scenes/light run "$plan" > "$OUT/$1_$2.json"; } 2>&1 || true )
  mem=$(echo "$rep" | awk '/maximum resident set size/ {printf "%.0f", $1/1048576}')
  cp test_scenes/light/.forja/run/frame_$(printf %05d "$FRAMES").png "$OUT/$1_$2.png" 2>/dev/null || true
  python3 -c "
import json,sys
r=json.load(open('$OUT/$1_$2.json')); t=r.get('timing',{}).get('frame_ms',{})
print('%-11s %-7s ok=%-5s quadro avg %5s ms  p50 %5s  p95 %5s  memoria %s MB' % ('$1','$2',r.get('ok'),t.get('avg'),t.get('p50'),t.get('p95'),'$mem'))"
}

for q in ${QUALS:-low medium high}; do
  run base "$q" null 13
  run dia "$q" '{"preset":"dia"}' 13
  run por_do_sol "$q" '{"preset":"por_do_sol"}' 17.6
  run noite "$q" '{"preset":"noite"}' 23
  run retro "$q" '{"preset":"retro"}' 16
done
echo "fotos e relatorios em $OUT"
