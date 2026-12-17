# Assets padrão: de onde vêm e como refazer

Decisão do usuário (17/12/2026): os sons dos jogos de exemplo saem do **ElevenLabs** e as imagens padrão saem do **Codex** (geração de imagem embutida). Nada de som ou textura sintetizado por código nos jogos de exemplo.

## Sons (ElevenLabs)

| Projeto | Arquivo | O que é | Tipo |
|---|---|---|---|
| ilha | `sounds/jump.wav`, `coin.wav`, `hit.wav` | pulo, moeda, dano | efeito |
| parque | `sounds/latido.wav`, `asas.wav`, `chute.wav` | cachorro, pombo voando, chute na bola | efeito |
| parque | `sounds/passaros.wav` | ambiente de parque | loop |
| parque | `sounds/musica.ogg` | trilha acústica leve | música |
| perseguicao | `sounds/derrapada.wav`, `batida.wav` | pneu, batida | efeito |
| perseguicao | `sounds/motor.wav`, `sirene.wav` | motor, sirene | loop |
| perseguicao | `sounds/musica.ogg` | trilha de perseguição | música |

- Modelos: efeitos e loops com `eleven_text_to_sound_v3` (loops com `loop: true`), músicas com `eleven_music_v2_5` instrumental, 30 s. Os pedidos estão no flow "Forja - sons dos jogos de exemplo" do ElevenLabs.
- A versão escolhida de cada som (4 por pedido) foi a de melhor medida: sem silêncio no começo, sem estourar, emenda limpa nos loops. A tabela `PICK` em `scripts/assets/converte_sons.py` diz qual.
- `converte_sons.py` (precisa de numpy e soundfile numa venv local, e de ffmpeg): efeitos e loops viram WAV mono 44,1 kHz com o mesmo volume médio do som antigo (a mixagem das cenas continua valendo) e pico de no máximo -1 dB. Músicas viram OGG Vorbis estéreo, sem o fade-out final e com emenda de 400 ms para o loop não ter corte.
- Formatos que o motor lê: WAV e OGG (features `wav` e `vorbis` do Bevy). MP3 não.

## Imagens (Codex)

| Arquivo | O que é | Tamanho |
|---|---|---|
| `crates/forja_editor/assets/2d/boneco.png` | sprite animado do menu Adicionar: 4×2 quadros de 32 px (andar 0-3, pular 4-7) | 128×64 |
| `crates/forja_editor/assets/2d/blocos.png` | mapa de blocos do menu Adicionar: 4×2 blocos de 32 px (0-3 sólidos) | 128×64 |
| `projects/perseguicao/images/rua.png`, `cruzamento.png`, `calcada.png` | rua, cruzamento e calçada vistos de cima | 112×320, 224×224, 256×256 |
| `projects/perseguicao/images/predio0..4.png` | 5 fachadas que emendam dos lados | 256×512 |
| `projects/parque/images/grama.png` | grama que emenda nos 4 lados | 512×512 |
| `crates/forja_editor/assets/particulas/<estilo>.png` | 18 miniaturas da galeria de partículas do inspetor, fundo #121316 (pedido `particulas`) | 112×112 |
| `crates/forja_editor/assets/materiais/texturas/<nome>.png` | 12 texturas da biblioteca de materiais que se repetem nos 4 lados; `grass` é a grama do parque (pedido `materiais`) | 512×512 |
| `crates/forja_editor/assets/materiais/miniaturas/<nome>.png` | 21 esferas da galeria de materiais, fundo #121316 (pedido `materiais`) | 112×112 |

- Os pedidos estão em `scripts/assets/codex/<nome>/prompt.txt`. Para refazer: `CODEX=<binário do codex> PY=<python com Pillow> scripts/assets/codex/run.sh boneco`, revisar `out/preview.png` e copiar o arquivo para o lugar.
- As texturas mantêm o tamanho em pixels de antes, então a memória de vídeo não muda (LEVE). O tamanho do sprite e do bloco no mundo vem de `width`/`height` e `tile_size`, não dos pixels.

## `gerar.py` dos projetos

`projects/parque/gerar.py` e `projects/perseguicao/gerar.py` não sobrescrevem mais um som ou imagem que já existe. Para voltar ao sintetizado, apague o arquivo e rode o script.
