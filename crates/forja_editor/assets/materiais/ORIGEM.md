# Biblioteca de materiais do editor
Decisão do usuário de 17/12/2026 (docs/MATERIAIS.md, Parte C). Valores de cada material: tabela da seção C2.

- `texturas/<nome>.png`: 12 texturas de 512×512, RGB, que se repetem nos 4 lados (asphalt, brick, concrete, dirt,
  grass, lava, planks, sand, snow, stone, tiles, wood). O tamanho no mundo vem de `texture_tile`, não dos pixels.
- `miniaturas/<nome>.png`: 21 esferas de 112×112 (56 pt em 2x), RGB, fundo exatamente #121316, para a galeria.

Origem: geradas pelo **Codex** (geração de imagem embutida), não desenhadas por código. O Python só reduziu,
emendou as bordas e conferiu. `grass.png` é a grama do parque (a mesma imagem do exemplo Parque, hoje em `forja-exemplos`), também do Codex.
Comprimidas sem perda com `oxipng -o 4 --strip safe` (pixels iguais aos originais).
Pedido: `scripts/assets/codex/materiais/prompt.txt`. Para refazer: `CODEX=<binário do codex> PY=<python com Pillow>
scripts/assets/codex/run.sh materiais`, revisar `out/preview.png` e `out/preview_tiles.png` e copiar para cá.
A pasta `work/` do Codex é rascunho (77 MB) e fica fora do git.

LEVE: o editor só lê uma imagem quando ela aparece na tela e a solta quando a galeria fecha. Ao aplicar um material,
a textura é copiada para `images/materiais/<nome>.png` do projeto (só se ainda não existir); o jogo leva só o que
foi copiado.
