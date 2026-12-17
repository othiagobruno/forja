# Miniaturas da galeria de partículas
Uma por efeito da biblioteca (`crates/forja_core/library/particles/<nome>.particles.json`, mesmo nome), 224x224
(112 pt em 2x, o cartão da janela "Ver todos"; o inspetor usa a mesma reduzida), RGB opaco, fundo exatamente #121316
do editor.
Origem: geradas pelo **Codex** (geração de imagem embutida), decisão do usuário de 17/12/2026 (docs/MATERIAIS.md,
Parte A); 224 px pelo desenho da Yasmin (docs/DESENHO_FASE2.md, seção 26). Não são desenhadas por código; o Python
só reduziu o tamanho e acertou o fundo.
Pedido: `scripts/assets/codex/particulas224/prompt.txt` (refaz as 22 a partir das atuais). Para refazer: copiar
estes PNG para `scripts/assets/codex/particulas224/ref/`, rodar `CODEX=<binário do codex> PY=<python com Pillow>
scripts/assets/codex/run.sh particulas224`, revisar `out/preview.png` e copiar os 22 PNG para cá.
Efeito novo na biblioteca: a imagem com o mesmo nome entra aqui e na lista `THUMBS` de `panels/efeitos.rs` (o teste
`toda_a_biblioteca_tem_miniatura` cobra).
Cada imagem deve lembrar o efeito que o motor desenha de verdade (Sabrina confere); se prometer mais, refaça o pedido.
Embutidas no binário do editor (`include_bytes!`): a galeria não lê o disco para elas. Efeito do projeto com imagem
própria usa o campo `thumbnail` do arquivo do efeito, lido do disco quando o cartão aparece.
