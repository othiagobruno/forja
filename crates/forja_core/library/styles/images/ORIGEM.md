# Origem das molduras

Geradas pelo Codex (geração de imagem embutida) com `scripts/assets/codex/estilos/prompt.txt`:
`CODEX=<codex> PY=<python com Pillow> scripts/assets/codex/run.sh estilos`, depois copiadas de
`scripts/assets/codex/estilos/out/` e comprimidas sem perda com `oxipng -o 4 --strip safe`.

- `panel_frame.png` (128×128, cantos 32), `button_frame.png` (128×64, cantos 24), `field_frame.png` (96×48, cantos 16).
- Só branco e cinza (sem matiz): o estilo pinta com `image_color`, que vem do tema.
- Embutidas no `forja_core` (`style::library_image`): o estilo da biblioteca funciona antes de ser copiado; ao
  copiar, a imagem vai para `styles/images/` do projeto.
