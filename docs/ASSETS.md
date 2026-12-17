# Assets padrão: de onde vêm e como refazer

Decisão do usuário (17/12/2026): sons saem do **ElevenLabs** e imagens padrão saem do **Codex** (geração de imagem embutida). Nada de som ou textura sintetizado ou desenhado por código.

## Sons (ElevenLabs)

- Modelos: efeitos e laços com `eleven_text_to_sound_v3` (laços com `loop: true`), músicas com `eleven_music_v2_5`
  instrumental. Cada pedido gera 4 versões; fica a de melhor medida (sem silêncio no começo, sem estourar, emenda
  limpa nos laços).
- Formatos que o motor lê: WAV e OGG (features `wav` e `vorbis` do Bevy). MP3 não. Efeitos em WAV mono 44,1 kHz
  com pico de no máximo -1 dB; músicas em OGG Vorbis estéreo, com emenda suave para repetir sem corte.
- `testes/som/sounds`: três laços do mesmo motor em giros diferentes (`motor_lento`, `motor_medio`, `motor_rapido`, 4 s cada, mono) e
  duas músicas de 24 s (`calma` a 100 e `agitada` a 120 batidas por minuto), em OGG.
- Os sons dos jogos de exemplo e o conversor usado neles ficam em `../forja-exemplos`.

## Imagens (Codex)

| Arquivo | O que é | Tamanho |
|---|---|---|
| `crates/forja_editor/assets/2d/boneco.png` | sprite animado do menu Adicionar: 4×2 quadros de 32 px (andar 0-3, pular 4-7) | 128×64 |
| `crates/forja_editor/assets/2d/blocos.png` | mapa de blocos do menu Adicionar: 4×2 blocos de 32 px (0-3 sólidos) | 128×64 |
| `crates/forja_editor/assets/particulas/<estilo>.png` | 18 miniaturas da galeria de partículas do inspetor, fundo #121316 (pedido `particulas`) | 112×112 |
| `crates/forja_editor/assets/materiais/texturas/<nome>.png` | 12 texturas da biblioteca de materiais que se repetem nos 4 lados (pedido `materiais`) | 512×512 |
| `crates/forja_editor/assets/materiais/miniaturas/<nome>.png` | 21 esferas da galeria de materiais, fundo #121316 (pedido `materiais`) | 112×112 |
| `crates/forja_core/library/styles/images/<nome>.png` | 3 molduras de 9 fatias da biblioteca de estilos de tela (painel, botão, campo), brancas e cinzas para o tema pintar (pedido `estilos`, `docs/KIT_TELAS.md`) | 128×128, 128×64, 96×48 |

- Os pedidos estão em `scripts/assets/codex/<nome>/prompt.txt`. Para refazer: `CODEX=<binário do codex> PY=<python com Pillow> scripts/assets/codex/run.sh boneco`, revisar `out/preview.png` e copiar o arquivo para o lugar.
- O tamanho do sprite e do bloco no mundo vem de `width`/`height` e `tile_size`, não dos pixels.
