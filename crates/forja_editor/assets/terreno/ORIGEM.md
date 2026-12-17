# Relevo do terreno pronto

`relevo.png`: 513x513, tons de cinza de 16 bits (claro = alto), vale atravessando, morros dos lados, uma serra no
alto e uma área plana embaixo à direita. Usado pelo item Terreno do menu Adicionar, que copia para
`images/terreno/relevo.png` do projeto (só se ainda não existir). As texturas do terreno pronto são as da
biblioteca de materiais (`../materiais/texturas/`), copiadas para `images/materiais/` como faria um material.

Origem: gerado pelo **Codex** (geração de imagem embutida), não desenhado por código. O Python só converteu para
16 bits, reduziu e suavizou. Pedido: `scripts/assets/codex/terreno/prompt.txt` (o mesmo pedido fez a pintura da
cena de teste `testes/terreno`). Para refazer: `CODEX=<binário do codex> PY=<python com Pillow>
scripts/assets/codex/run.sh terreno`, revisar `out/preview.png` e copiar `out/relevo.png` para cá.
