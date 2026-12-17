#!/bin/sh
# Guarda da engine generica (AGENTS.md): acusa nome ou regra de um jogo especifico no repositorio
# inteiro (codigo, docs, README, skills, testes, scripts, Cargo.toml). O Forja serve para qualquer jogo;
# o que e de um jogo so fica no projeto dele, fora deste repositorio.
#
# Uso: scripts/guarda-generico.sh        resumo por arquivo
#      scripts/guarda-generico.sh -v     cada linha encontrada
#      scripts/guarda-generico.sh -l     mostra as listas de palavras
# Estrito por padrao: palavra da lista ERRO faz o check.sh falhar. GUARDA_ESTRITO=0 so avisa.
# A lista AVISO tem palavras comuns que ja foram nome de exemplo antigo: so avisa, nunca barra.
# Excecoes (caminhos fora da busca): scripts/guarda-generico.excecoes, um pathspec do git por linha.
#
# As listas ficam codificadas para que nenhuma palavra de jogo volte ao repositorio pelo proprio guarda.
# Para mudar: scripts/guarda-generico.sh -l, edite o texto e codifique com: printf '%s' 'a|b|c' | base64
cd "$(dirname "$0")/.." || exit 1
ESTRITO="${GUARDA_ESTRITO:-1}"
d() { printf '%s' "$1" | base64 -d; }

# ERRO, pedacos de palavra (pegam tambem nomes compostos e CamelCase).
ERRO_PEDACOS=$(d 'bml0cm98bGF0YXJpYXxnYXJhZ2VtfG1pbmltYXB8cGhvdG9fP21vZGV8bW9kb1sgX11mb3RvfGluc3VsZmlsbXxsaXZlcnl8cmViYWl4YWR8ZmxhdF8/dGlyZXxwbmV1WyBfXWZ1cmFkb3xzZWxvX3ByZWNvfGNhcnRhb19pdGVtfGJhcnJhX3hwfGZhcihvfMOzKWlzfGZhcm9sfGhlYWRsaWdodHx0YWlsbGlnaHR8cGVyc2VndWkoY3zDpyl8YnJ1bm9nYW1lc3xicnVub19nYW1lc3xzaGVsZlsgX10/cG9wfGlsaGEgZGFzIG1vZWRhc3xjb2luWyBfXT9pc2xhbmQ=')
# ERRO, palavras inteiras (curtas demais para pedaco), em qualquer caixa.
ERRO_PALAVRAS=$(d 'dGNy')
# AVISO, palavras inteiras.
AVISO_PALAVRAS=$(d 'aWxoYXxwYXJxdWV8ZHJpZnR8aG9vZHx4cHxyKGF8w6EpZGlvfHRyKGF8w6IpbnNpdG98dHJhZmZpYw==')
# Fora das listas de proposito: "loja" (no codigo e publicar na App Store ou Google Play) e "neon"
# (tipo de material generico, de brilho; decisao do CTO).

if [ "$1" = "-l" ]; then
  printf 'ERRO (pedacos): %s\nERRO (palavras): %s\nAVISO (palavras): %s\n' "$ERRO_PEDACOS" "$ERRO_PALAVRAS" "$AVISO_PALAVRAS"
  exit 0
fi

EXC=""
if [ -f scripts/guarda-generico.excecoes ]; then
  EXC=$(grep -v '^[[:space:]]*#' scripts/guarda-generico.excecoes | grep -v '^[[:space:]]*$' | sed 's/^/:!/')
fi
# busca <palavra|pedaco> <padrao>
busca() {
  w=""; [ "$1" = palavra ] && w="-w"
  # shellcheck disable=SC2086
  git grep --untracked -I -i -n $w -E "$2" -- . ':!scripts/guarda-generico.sh' ':!scripts/guarda-generico.excecoes' $EXC 2>/dev/null
}
erros=$( { busca pedaco "$ERRO_PEDACOS"; busca palavra "$ERRO_PALAVRAS"; } | sort -u -t: -k1,1 -k2,2n)
avisos=$(busca palavra "$AVISO_PALAVRAS" | sort -u -t: -k1,1 -k2,2n)

# mostra <titulo> <linhas> <pedacos> <palavras>
mostra() {
  [ -z "$2" ] && return
  echo "== guarda generico, $1: $(printf '%s\n' "$2" | cut -d: -f1 | sort -u | wc -l | tr -d ' ') arquivos (AGENTS.md)"
  if [ "$VERBOSO" = 1 ]; then printf '%s\n' "$2" | cut -c1-220 | sed 's/^/  /'; return; fi
  printf '%s\n' "$2" | awk -F: -v p="${3:-^$}" -v q="(^|[^a-z0-9_])($4)($|[^a-z0-9_])" '
    { n[$1]++; texto = tolower(substr($0, length($1) + length($2) + 3))
      linha = texto
      while (p != "^$" && match(linha, p)) { w[$1, substr(linha, RSTART, RLENGTH)] = 1; linha = substr(linha, RSTART + RLENGTH) }
      linha = texto
      while (match(linha, q)) { m = substr(linha, RSTART, RLENGTH); gsub(/^[^a-z0-9_]|[^a-z0-9_]$/, "", m)
        w[$1, m] = 1; linha = substr(linha, RSTART + RLENGTH) } }
    END { for (f in n) { ws = ""; for (k in w) { split(k, a, SUBSEP); if (a[1] == f) ws = ws (ws ? ", " : "") a[2] }
          printf "  %s: %d linhas (%s)\n", f, n[f], ws } }' | sort
}
VERBOSO=0; [ "$1" = "-v" ] && VERBOSO=1

if [ -z "$erros" ] && [ -z "$avisos" ]; then
  echo "== guarda generico: nada de jogo especifico no repositorio"
  exit 0
fi
titulo="ERRO"; [ "$ESTRITO" = 1 ] || titulo="erro (so aviso, GUARDA_ESTRITO=0)"
mostra "$titulo" "$erros" "$ERRO_PEDACOS" "$ERRO_PALAVRAS"
mostra "aviso" "$avisos" "" "$AVISO_PALAVRAS"
[ "$VERBOSO" = 1 ] || echo "  cada linha: scripts/guarda-generico.sh -v"
if [ -n "$erros" ] && [ "$ESTRITO" = 1 ]; then
  echo "== guarda generico: tire o nome de jogo das linhas acima (o que e de um jogo fica no projeto dele)"
  exit 1
fi
exit 0
