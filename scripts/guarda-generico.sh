#!/bin/sh
# Guarda da engine generica (AGENTS.md): acusa nome ou regra de um jogo especifico no repositorio
# inteiro (codigo, docs, README, skills, testes, scripts). O Forja serve para qualquer jogo; o que e de um jogo so fica no projeto dele.
#
# Uso: scripts/guarda-generico.sh        resumo por arquivo
#      scripts/guarda-generico.sh -v     cada linha encontrada
# Modo aviso por padrao (sai 0). Com GUARDA_ESTRITO=1 falha quando acha algo. Quando as conversoes de docs/PECAS_GENERICAS.md
# terminarem, troque o padrao abaixo para 1 e o check.sh passa a barrar.
# Excecoes (caminhos fora da busca): scripts/guarda-generico.excecoes, um pathspec do git por linha.
cd "$(dirname "$0")/.." || exit 1
ESTRITO="${GUARDA_ESTRITO:-0}"

# Nomes de jogos que ja estiveram aqui, codificados para o nome nao voltar ao repositorio pelo proprio guarda.
NOMES=$(printf '%s' 'YnJ1bm9nYW1lc3xicnVub19nYW1lc3xzaGVsZlsgX10/cG9wfGlsaGEgZGFzIG1vZWRhc3xjb2luWyBfXT9pc2xhbmR8Y2Fycm9zIHJlYmFpeGFkb3M=' | base64 -d)
SIGLA=$(printf '%s' 'dGNy' | base64 -d)
# Pedacos de palavra: pegam tambem NeonGlow, set_neon, flat_tire, camera_hood...
PEDACOS='nitro|neon|lataria|garagem|minimap|photo_?mode|modo[ _]foto|insulfilm|livery|rebaixad|flat_?tire|pneu[ _]furado|selo_preco|cartao_item|barra_xp|far(o|ó)is|farol|headlight|taillight|persegui(c|ç)'"|$NOMES"
# Palavras inteiras: curtas demais para buscar como pedaco ("xp" esta em "expand").
# "loja" fica de fora: no codigo quer dizer publicar na App Store ou no Google Play.
PALAVRAS='xp|'"$SIGLA"'|hood|r(a|á)dio|drift|tr(a|â)nsito|traffic|parque|ilha'

EXC=""
if [ -f scripts/guarda-generico.excecoes ]; then
  EXC=$(grep -v '^[[:space:]]*#' scripts/guarda-generico.excecoes | grep -v '^[[:space:]]*$' | sed 's/^/:!/')
fi
# shellcheck disable=SC2086
achados=$( {
  git grep --untracked -I -i -n -E "$PEDACOS" -- . ':!scripts/guarda-generico.sh' ':!scripts/guarda-generico.excecoes' $EXC
  git grep --untracked -I -i -n -w -E "$PALAVRAS" -- . ':!scripts/guarda-generico.sh' ':!scripts/guarda-generico.excecoes' $EXC
} 2>/dev/null | sort -u -t: -k1,1 -k2,2n)

if [ -z "$achados" ]; then
  echo "== guarda generico: nada de jogo especifico no repositorio"
  exit 0
fi

arquivos=$(printf '%s\n' "$achados" | cut -d: -f1 | sort -u | wc -l | tr -d ' ')
modo="aviso; vira erro quando as conversoes de docs/PECAS_GENERICAS.md terminarem"
[ "$ESTRITO" = 1 ] && modo="erro"
echo "== guarda generico ($modo): $arquivos arquivos com nome de jogo especifico (AGENTS.md)"
if [ "$1" = "-v" ]; then
  printf '%s\n' "$achados" | cut -c1-220 | sed 's/^/  /'
else
  printf '%s\n' "$achados" | awk -F: -v p="$PEDACOS" -v q="(^|[^a-z0-9_])($PALAVRAS)($|[^a-z0-9_])" '
    { n[$1]++; texto = tolower(substr($0, length($1) + length($2) + 3))
      linha = texto
      while (match(linha, p)) { w[$1, substr(linha, RSTART, RLENGTH)] = 1; linha = substr(linha, RSTART + RLENGTH) }
      linha = texto
      while (match(linha, q)) { m = substr(linha, RSTART, RLENGTH); gsub(/^[^a-z0-9_]|[^a-z0-9_]$/, "", m)
        w[$1, m] = 1; linha = substr(linha, RSTART + RLENGTH) } }
    END { for (f in n) { ws = ""; for (k in w) { split(k, a, SUBSEP); if (a[1] == f) ws = ws (ws ? ", " : "") a[2] }
          printf "  %s: %d linhas (%s)\n", f, n[f], ws } }' | sort
  echo "  cada linha: scripts/guarda-generico.sh -v"
fi
[ "$ESTRITO" = 1 ] && exit 1
exit 0
