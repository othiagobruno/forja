#!/bin/zsh
# Gera assets padrao com o Codex (geracao de imagem embutida). Cada pasta tem um prompt.txt; o resultado sai em <pasta>/out/.
# Uso: CODEX=/caminho/do/codex PY=/caminho/python-com-pillow scripts/assets/codex/run.sh [boneco blocos rua predios grama]
# Depois de revisar out/preview.png, copie os arquivos para o lugar (veja docs/ASSETS.md).
SELF=${0:A}; cd "${SELF:h}"
C=${CODEX:-codex}; [[ -n $PY ]] || { echo "defina PY (python com Pillow e numpy, numa venv local)"; exit 1; }
one() { local j=$1; mkdir -p $j/out; local t0=$SECONDS
  sed "s#PYTHON_AQUI#$PY#" $j/prompt.txt | "$C" exec --skip-git-repo-check -C "$PWD/$j" -s workspace-write - > $j/codex.log 2>&1
  echo "$j saida=$? $((SECONDS-t0))s $(ls $j/out | tr '\n' ' ')"; }
for j in ${@:-boneco blocos rua predios grama}; do one $j & done; wait
