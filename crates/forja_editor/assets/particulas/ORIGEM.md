# Miniaturas da galeria de partículas
Uma por estilo (`ParticlePreset`, nome em inglês), 112x112 (56 pt em 2x), RGB opaco, fundo exatamente #121316 do editor.
Origem: geradas pelo **Codex** (geração de imagem embutida), decisão do usuário de 17/12/2026 (docs/MATERIAIS.md, Parte A).
Substituem as capturas do motor, que ficavam escuras demais na galeria. Não são desenhadas por código; o Python só
reduziu o tamanho e acertou o fundo.
Pedido: `scripts/assets/codex/particulas/prompt.txt`. Para refazer: `CODEX=<binário do codex> PY=<python com Pillow>
scripts/assets/codex/run.sh particulas`, revisar `out/preview.png` e copiar os 18 PNG para cá.
Cada imagem deve lembrar o efeito que o motor desenha de verdade (Sabrina confere); se prometer mais, refaça o pedido.
Embutidas no binário (`include_bytes!` no inspetor): a galeria não lê o disco.
