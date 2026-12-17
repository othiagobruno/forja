# Video cinematografico: uma cena com vida, filmada sozinha

Uma cena com vida e um jogo que se joga sozinho: o bot do `run` faz o papel do jogador, scripts dirigem
os outros personagens, a camera troca de angulo nas horas certas e os efeitos dao clima. Depois e so
gravar: `record_video` (ou `video` no `run`) gera um MP4 com o som do jogo em `.forja/videos/`.

## Pecas
- Carros que se dirigem sozinhos (componente `vehicle`, rodas filhas), no script de um "diretor" ou no `bot`:
  `drive_path(id, [[x, y, z], ...], velocidade)` segue um caminho e freia antes das curvas;
  `chase(id, alvo, metros, velocidade)` persegue (segue o rastro quando o alvo some atras de um predio);
  `flee(id, de, velocidade)` foge; `drive_to(id, ponto)` vai ate um ponto. `stop(id)` tira o motorista.
  Na mao: `drive(id, acelerador, volante, freio)`.
- Jogador sem pessoa: `bot` no plano, um script com `fn on_update(dt)` que enxerga o jogo e age com
  `bot_axis`, `bot_press` ou as funcoes de carro acima.
- Gente, bicho, passaro, drone, bola: os mesmos comandos. `go_path`, `chase(id, alvo)`, `flee(id, de)` e
  `wander(id, metros)` (passeia sozinho; otimo para o fundo da cena). Com `nav_agent` anda, sem ele voa ou desliza.
- Planos de camera: `shots` no plano, uma lista de trocas em horas marcadas: `{"at": 3, "camera": "top",
  "target": "carro"}`. Tipos prontos que acompanham o alvo: `chase` (atras, com atraso), `side` (lateral), `top`
  (de cima), `low` (rasante), `orbit` (gira em volta, `speed` em graus por segundo), `fixed` (parada, olhando o
  alvo; `point` escolhe onde), `dolly` (aproxima ate `to` metros), `crane` (sobe ate `to` metros), `mount` (presa ao alvo
  no deslocamento `point`, como uma camera de bordo) e `free` (livre, andando pelo joystick `action`); `roll` inclina. Ajuste com
  `distance`, `height` e `fov` (lente). `transition`: `cut` (corte seco) ou `blend` (passa suave em `secs`).
  `time_scale` 0.3 = camera lenta a partir daquele plano; 1 volta ao normal. `camera` tambem aceita o id de um
  objeto (ponto de vista ou `camera_rail`). No script: `camera_shot`, `camera_to`, `play_rail`.
- Camera principal que segue por tras: `camera_rig` com `follow`, `behind: true`, `offset` [0, altura, distancia],
  `turn_smooth` (atraso na curva) e `lean` (balanco). Tremida: `shake(forca, segundos)`. Fim:
  `fade_screen("#000000", 1, 1.0)`.
- Clima: `visual` na camera com `preset` (`fim_de_tarde`, `por_do_sol`, `noite`, `retro`); o sol (`sun`, ja
  existe) com `time_of_day` (17.5 = fim de tarde); giroflex = duas luzes com `flicker: "siren"`, vermelha com
  `flicker_offset` 0 e azul com 0.5.
- Efeitos: `particles` com `preset` (`smoke`, `dust`, `sparks`, `fire`, `explosion`) num filho do carro;
  `emit(id, "explosao")` solta um efeito de uma vez.
- Som: `audio` com `looped: true` (motor, sirene, musica) e `play_sound(arquivo, volume)` nos momentos. O video
  mistura tudo nos tempos certos. Arquivo novo: `file_add`.

## Gravar
- `record_video` com `plan` (o mesmo do `run`: `shots`, `bot`, `inputs`, `edits`...) e `format`:
  `vertical` (1080x1920, TikTok, Reels, Shorts), `horizontal` (1920x1080, YouTube) ou `square`.
  `seconds` diz a duracao; `fps` 30 ou 60; `quality` high (padrao) ou normal. Volta o caminho do MP4 e um quadro
  do meio para voce conferir.
- Jogando aos poucos: `play_step` tambem aceita `shots` (com `at` contado a partir de agora) e `play_stop` com
  `video: true` filma a partida inteira.
- Antes de gravar 20 s, confira os planos com `run` curto e `screenshots` nos segundos de cada troca.

## Exemplo completo: fuga da policia em 7 planos, com camera lenta (copie e ajuste)
1. `scene_edit` na cena `main` (o chao `ground`, o sol `sun` e a `camera` ja existem e sao ajustados):
```json
[
 {"id": "ground", "position": [0, -0.5, -150], "components": {"mesh": {"size": [60, 1, 360], "color": "#4a4e54"}, "collider": {"friction": 0.9}}},
 {"id": "sun", "rotation": [-25, 50, 0], "components": {"light": {"intensity": 8000, "time_of_day": 17.5}}},
 {"id": "camera", "components": {"camera_rig": {"follow": "carro", "behind": true, "offset": [0, 2.6, 7.5], "turn_smooth": 0.45, "lean": 4, "look_height": 0.8}, "visual": {"preset": "fim_de_tarde"}}},
 {"id": "carro", "position": [0, 0.9, 0], "components": {"mesh": {"shape": "box", "size": [1.8, 0.7, 4], "color": "#d62828"}, "collider": {"shape": "box", "size": [1.8, 0.7, 4]},
   "rigidbody": {"kind": "dynamic", "mass": 1200}, "vehicle": {"wheels": [{"object": "c_fe", "steer": true}, {"object": "c_fd", "steer": true}, {"object": "c_te", "drive": true}, {"object": "c_td", "drive": true}], "engine_force": 12000, "max_speed": 18, "grip": 1.8}}},
 {"id": "c_fe", "parent": "carro", "position": [-0.9, -0.35, -1.3]}, {"id": "c_fd", "parent": "carro", "position": [0.9, -0.35, -1.3]},
 {"id": "c_te", "parent": "carro", "position": [-0.9, -0.35, 1.3]}, {"id": "c_td", "parent": "carro", "position": [0.9, -0.35, 1.3]},
 {"id": "fumaca", "parent": "carro", "position": [0, -0.4, 2.1], "components": {"particles": {"preset": "smoke", "rate": 30}}},
 {"id": "policia", "position": [0, 0.9, 22], "components": {"mesh": {"shape": "box", "size": [1.8, 0.8, 4], "color": "#1d3557"}, "collider": {"shape": "box", "size": [1.8, 0.8, 4]},
   "rigidbody": {"kind": "dynamic", "mass": 1300}, "vehicle": {"wheels": [{"object": "p_fe", "steer": true}, {"object": "p_fd", "steer": true}, {"object": "p_te", "drive": true}, {"object": "p_td", "drive": true}], "engine_force": 14000, "max_speed": 20, "grip": 1.8}}},
 {"id": "p_fe", "parent": "policia", "position": [-0.9, -0.35, -1.3]}, {"id": "p_fd", "parent": "policia", "position": [0.9, -0.35, -1.3]},
 {"id": "p_te", "parent": "policia", "position": [-0.9, -0.35, 1.3]}, {"id": "p_td", "parent": "policia", "position": [0.9, -0.35, 1.3]},
 {"id": "giro_v", "parent": "policia", "position": [-0.4, 0.6, 0], "components": {"light": {"kind": "point", "color": "#ff2020", "intensity": 80000, "range": 14, "flicker": "siren", "flicker_offset": 0}}},
 {"id": "giro_a", "parent": "policia", "position": [0.4, 0.6, 0], "components": {"light": {"kind": "point", "color": "#2060ff", "intensity": 80000, "range": 14, "flicker": "siren", "flicker_offset": 0.5}}},
 {"id": "predio1", "position": [-20, 6, -40], "components": {"mesh": {"shape": "box", "size": [10, 12, 14], "color": "#8d99ae"}, "collider": {"shape": "box", "size": [10, 12, 14]}}},
 {"id": "predio2", "position": [21, 9, -110], "components": {"mesh": {"shape": "box", "size": [10, 18, 16], "color": "#adb5bd"}, "collider": {"shape": "box", "size": [10, 18, 16]}}},
 {"id": "predio3", "position": [-20, 5, -190], "components": {"mesh": {"shape": "box", "size": [10, 10, 20], "color": "#6c757d"}, "collider": {"shape": "box", "size": [10, 10, 20]}}},
 {"id": "diretor", "components": {"script": {"path": "scripts/diretor.rhai"}}}
]
```
2. `script_write` em `scripts/diretor.rhai`: o carro foge por um caminho com curvas e a policia vai atras.
```rust
fn on_start() {
    drive_path("carro", [[0.0, 0.0, -30.0], [12.0, 0.0, -70.0], [-10.0, 0.0, -120.0], [10.0, 0.0, -170.0], [0.0, 0.0, -290.0]], 17.0);
    chase("policia", "carro", 6.0, 19.0);
    after(17.0, "fim");
}
fn fim() { fade_screen("#000000", 1.0, 1.0); }
```
3. `record_video`, com os planos:
```json
{"format": "vertical", "seconds": 18, "plan": {"shots": [
 {"at": 0, "camera": "chase", "target": "carro"},
 {"at": 3, "camera": "top", "target": "carro", "height": 22},
 {"at": 5.5, "camera": "side", "target": "carro", "distance": 7},
 {"at": 8, "camera": "low", "target": "policia"},
 {"at": 10, "camera": "fixed", "target": "carro", "time_scale": 0.35},
 {"at": 12, "camera": "orbit", "target": "carro", "speed": 40, "time_scale": 1},
 {"at": 14.5, "camera": "chase", "target": "carro", "transition": "blend", "secs": 0.8}
]}}
```
Olhe o quadro devolvido: se algum plano ficou ruim (camera dentro de um predio, carro fora do quadro), grave
um `run` curto com `screenshots` nos segundos daquele plano, ajuste `distance`, `height` ou `point` e grave de
novo. A mesma semente da o mesmo video.
