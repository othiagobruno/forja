# Forja: guia para IAs

Motor de jogos mobile em Rust. Tudo e texto: cenas em JSON, logica em Rhai. Nao existe editor visual a operar.

## Ciclo de trabalho
1. `project_info` para ver cenas e arquivos. `project_create` se ainda nao ha projeto.
   `file_read` le qualquer arquivo: script, cena e idioma como texto; imagem volta como imagem para voce ver.
   `file_add` traz imagem, som ou modelo 3D (endereco https, caminho no computador ou base64). `file_rename` corrige as cenas que usam o arquivo; `file_delete` manda para a lixeira e `file_restore` traz de volta. `object_rename` troca o nome de um objeto e corrige filhos, parametros e scripts.
   Modelo 3D: `model_import` traz FBX, OBJ, STL e glTF como .glb; personagem do Mixamo com varias animacoes vira um modelo so. Leia `guide` com topic `mixamo`.
2. `guide` com topic `components` ou `script` antes de usar algo pela primeira vez.
3. `scene_edit` para criar e mudar objetos. `script_write` para a logica. Os dois devolvem os problemas achados.
4. `run` com um roteiro: simula, toca na tela, tira fotos e confere expressoes em `expect`.
   Para ver o jogo como a pessoa ve: `inspect: [quadros]` lista cada objeto visivel e cada texto, botao, joystick e barra com `rect` e `center` na tela (0 a 1, canto de cima a esquerda, o mesmo sistema do toque: toque no `center` de um botao para aperta-lo) e `closeups: [{"frame": 60, "id": "placar"}]` manda uma foto de perto.
   Para jogar aos poucos, olhando a cada passo: `play_start` abre a partida, `play_step` avanca alguns quadros com toques e botoes (`tap: "pular"` toca no centro do botao pelo id) e devolve foto e tela; `play_stop` fecha e devolve o roteiro, que serve de `plan` no `run`.
   Video da tela com o som do jogo (MP4 em `.forja/videos/`): `play_stop` com `video: true` filma a partida que voce jogou; no `run`, `"video": {"from": 1, "to": 600, "fps": 30}`. Para TikTok ou Reels, use `screen: [1080, 1920]`.
   Cena com vida e video cinematografico (carros que se dirigem sozinhos, perseguicao, planos de camera, camera lenta): `guide` com topic `video` e `record_video`.
5. Leia `errors` e `expect` no relatorio, olhe as fotos, corrija e repita.
6. Errou? `history` lista o que voce mudou; `undo` com o numero volta atras. Desfaca das mais novas para as mais antigas.
7. App para celular e lojas: `guide` com topic `app` (nome, id, versao, icone), `build` (gerar APK ou AAB) e `ci` (pipeline no GitHub Actions ou Codemagic). O Forja nunca publica em loja.

## Regras
- Unidades: metros, segundos, graus. Y para cima, -Z para frente, X para a direita. 60 passos por segundo.
- `id` e unico e e o nome usado em scripts. Edicao e JSON Merge Patch: envie so o que muda; null remove.
- Um objeto com `active: false` e um molde. `create("molde", x, y, z)` cria copias, com os filhos.
- Interface usa pontos: o lado menor da tela vale 390. `anchor` escolhe o canto; `offset` desloca (Y para baixo). O entalhe ja e descontado.
- Corpo dinamico: mova com `set_velocity` ou `impulse`. `set_position` teleporta.
- Moeda ou linha de chegada: `collider` com `sensor: true`.
- Toda cena precisa de uma camera e, em 3D, de uma light directional. Use sombra em uma luz so.
- A mesma semente e o mesmo roteiro dao o mesmo resultado na mesma maquina.
- Celular: prefira reaproveitar cores e tamanhos iguais; objetos iguais sao desenhados juntos.
- Para provar que uma fase tem fim, use `bot` e `until` em `run`: o bot joga olhando o estado do jogo.
- Tempo real: com o editor da pessoa aberto, cada `scene_edit` e `script_write` aparece na hora no editor e no jogo rodando, sem reiniciar. Script salvo com o jogo rodando mantem as variaveis de `this`; use `on_reload()` para iniciar as novas.
- Para testar uma mudanca com o jogo em andamento, use `edits` em `run`: `[{"frame": 120, "upsert": [...], "remove": [...]}]` muda a cena naquele passo, sem reiniciar.
- Varios idiomas: textos ficam em `idiomas/<codigo>.json` (`pt`, `en`, `es`), um mapa de chave para texto. Na cena, escreva `"@loja.comprar"` no lugar do texto; no script, `t("loja.comprar")` ou `t("fase.n", #{n: 3})` com `{n}` no texto. `languages` mostra o que falta traduzir; `language_set` grava. Para conferir se cabe na tela, use `"language": "en"` em `run` e olhe as fotos.
- Mapa 2D: `tilemap` num objeto so, com uma linha de texto por linha do mapa (`.` vazio, `0` a `9`, `a` a `z`, `A` a `Z` = blocos da imagem). Ja tem colisao; `solid_tiles` diz quais letras bloqueiam. Nao crie um objeto por bloco.
- Inimigo que persegue: `nav_agent` com `follow`, ou `go_to`/`follow` no script. Anda sobre o que esta parado e tem collider; nao precisa gerar mapa antes. No `run`, `show_nav: true` pinta nas capturas onde da para andar.
- Camera de cinema: `camera_rig` no objeto da `camera` (seguir com `smooth`, `dead_zone`, `look_ahead`, limites `min`/`max`, `look_at`, `fade_in`). No script: `shake`, `camera_zoom`, `camera_to` (outra camera ou objeto vazio como ponto de vista; o id da propria camera volta) e `fade_screen`. Abertura: `camera_rail` num objeto (pontos a partir dele, `duration`, `look_at`, `curve`, `blend_time` para voltar), sozinho com `autoplay` ou com `play_rail(id)`/`stop_rail()`. Perseguicao: `camera_rig` com `behind`, `turn_smooth` e `lean` (fica atras do carro, com atraso e inclinando na curva). Planos prontos sem objeto na cena: `camera_shot(alvo, tipo[, segundos, opcoes])` com chase, side, top, low, orbit, fixed, dolly e crane; `set_time_scale(0.3)` e camera lenta. No `run`, a lista `shots` [{at, camera, target, transition, secs, time_scale}] troca a camera em horas marcadas. Confira com `camera_info()` no `expect` e com fotos.
- Luz e visual: `light` directional com `time_of_day` (0 a 24) gira o sol e muda a cor; `day_seconds` faz o dia passar; sem hora, o sol aponta da posicao dele para `target` (mover o objeto muda a luz). `flicker` (torch, pulse, broken, siren) faz lampada e tocha piscarem; giroflex de policia = duas luzes `siren` com `flicker_offset` 0 e 0.5, e a malha com emissive no mesmo objeto pisca junto. Na cena: `sky` (color, gradient, atmosphere), `horizon_color`, `fog_start`/`fog_end`/`fog_color` e `ambient_from_sky`. Na camera, o componente `visual` com `preset` (dia, fim_de_tarde, por_do_sol, noite, retro) e campos por cima (bloom_intensity, exposure, saturation, contrast, temperature, vignette, chromatic_aberration, depth_of_field + focus_distance). Qualidade low/medium/high (`quality` no roteiro do run, `set_quality` no script): a baixa tira brilho, desfoque, vinheta e sombra de lampada. No script: `set_visual`, `set_time_of_day`, `time_of_day()`, `light_flicker`.
- Particulas: `particles` com `"preset"` (fire, smoke, sparks, dust, rain, explosion, water) ja e o efeito inteiro; os campos escritos junto mudam so aquilo (`{"preset": "fire", "color": "#66aaff"}`). Chuva: objeto no alto, a `area` cobre o chao. No script, `emit(id, "explosao")` solta um efeito uma vez no lugar do objeto, `emit(id, n)` solta n do emissor dele, e `particle_count(id)` serve no `expect`. Limite por emissor em `max_particles`; a cena toda para em 10 mil (4 mil no celular).
- Animacao: `play_animation(id, nome)` para model e sprite; folha de quadros com `columns`, `rows` e `animations` no sprite.
- Tweens: `move_to`, `rotate_to`, `scale_to`, `fade_to`, `color_to`, `light_to` com curva (15 nomes, como `back`, `elastic`, `bounce`); `tween(id, campo, valor, segundos, #{delay, repeat, yoyo, curve, name})` e `sequence(id, passos)` para atraso, repeticao, vai e volta, sequencia e paralelo. `on_tween_end(nome)` avisa o fim. Confira com `color(id)`, `intensity(id)`, `alpha(id)` e `tweening(id)` no `expect`.
- Linha do tempo: componente `timeline` com `tracks` (`field`: position, rotation, scale, color, intensity ou alpha) e `keys` (`time`, `value`, `curve` de chegada). Toca sozinha (`autoplay`), repete com `looped`; `play_timeline(id)` recomeca. Boa para a abertura da cena: ponha na camera.
