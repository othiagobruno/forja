# Forja: guia para IAs

Motor de jogos mobile em Rust. Tudo e texto: cenas em JSON, logica em Rhai. Nao existe editor visual a operar.

## Ciclo de trabalho
1. `project_info` para ver cenas e arquivos. `project_create` se ainda nao ha projeto.
2. `guide` com topic `components` ou `script` antes de usar algo pela primeira vez.
3. `scene_edit` para criar e mudar objetos. `script_write` para a logica. Os dois devolvem os problemas achados.
4. `run` com um roteiro: simula, toca na tela, tira fotos e confere expressoes em `expect`.
5. Leia `errors` e `expect` no relatorio, olhe as fotos, corrija e repita.
6. Errou? `history` lista o que voce mudou; `undo` com o numero volta atras. Desfaca das mais novas para as mais antigas.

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
