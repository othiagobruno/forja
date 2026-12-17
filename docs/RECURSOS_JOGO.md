# Recursos de jogo: critérios de aceite

Versão 1, 16/12/2026. Dona: Lara (Produto). Divisão e prioridade: `ROADMAP.md` (Rodrigo).
Tudo é provado no `forja run` (bot + `expect` + fotos), no simulador de iPhone e no emulador
Android. Nada em aparelho real por enquanto (decisão do usuário).

**Regra para todo recurso** (do roadmap): componente no esquema, funções na `script_api`, campos no
inspetor (rótulos de até 14 letras), textos no catálogo, cena de teste e teste no `run`. Este
documento diz **o que precisa funcionar para o recurso estar pronto**, pensando em quem não programa
e na IA que monta o jogo pelo MCP.

Referência: os jogos da BrunoGames em `/Users/thiago/Desktop/jogos`. A coluna "Usado em" mostra
qual jogo precisa do recurso.

| # | Recurso | Dono | Usado em |
|---|---|---|---|
| 1 | Animação de personagem | Dev Senior | TCR (pedestres, piloto), Car Racing (piloto vivo) |
| 2 | Telas do jogo | André (runtime), Fernanda (editor) | todos: loja, mapa de fases, pausa, vitória, perfil |
| 3 | Ganhar dinheiro | Mateus (nativo), Caio (script) | todos (ver `SERVICOS_MOBILE.md`) |
| 4 | 2D: quadro a quadro, espelhar, mapa de blocos | Dev Senior (runtime), Fernanda (pincel) | Car Racing (2D), puzzles |
| 5 | Inimigos que acham caminho | Dev Senior | TCR (pedestres, polícia) |
| 6 | Vibração | Mateus | todos (combo, vitória, batida) |
| 7 | Cenário grande (terreno e LOD) | André | TCR (cidade aberta) |

A numeração é a do `ROADMAP.md`.

---

## 1. Animação de personagem (Dev Senior, `anim.rs`)

**História:** "Meu personagem fica parado respirando, anda quando mexo o joystick e pula quando
toco no botão, sem travar entre um e outro."

### Critérios de aceite
- [ ] Um modelo `.glb` com várias animações mostra a lista com os **nomes** do arquivo no inspetor (não números).
- [ ] O script troca de animação pelo nome, com transição suave em segundos (ex.: 0,2 s); sem "pulo" visível entre poses.
- [ ] Velocidade da animação ajustável pelo script (andar mais rápido quando corre).
- [ ] Animação que não repete (pulo, ataque) avisa o script quando acaba, para voltar ao "parado".
- [ ] Nome de animação errado aparece em Problemas e no Console com a lista dos nomes válidos; o jogo não para.
- [ ] No `run`, o relatório diz qual animação cada objeto está tocando, e o `expect` consegue conferir.
- [ ] 30 personagens animados na mesma cena a 60 fps no simulador.
- [ ] Editar jogando (§15 de `UX_FLUXOS.md`): trocar a animação no inspetor com o jogo rodando muda na hora.

**v1:** troca por nome, transição, velocidade, aviso de fim. **Fase 2:** misturar duas animações (andar + acenar), máquina de estados visual.

## 2. Telas do jogo (André no runtime, Fernanda no editor)

**História:** "Quero uma loja com lista de itens que rola com o dedo, um menu de pausa por cima do
jogo e uma tela para digitar o nome do jogador."

### Critérios de aceite: runtime
- [ ] **Imagem** na tela, com ajuste que não deforma as bordas de botões e painéis ("9 fatias").
- [ ] **Painel** com cor de fundo, cantos arredondados e margem interna, que agrupa outros itens e move junto.
- [ ] Painel por cima do jogo **bloqueia o toque** no que está atrás (o menu de pausa não deixa o jogador pular).
- [ ] **Lista com rolagem**: 50 itens rolam com o dedo, com inércia, a 60 fps; o script recebe qual item foi tocado.
- [ ] **Campo de texto**: abre o teclado do simulador e do emulador, devolve o texto ao script quando confirma e respeita um limite de letras.
- [ ] Tudo segue a regra de tela atual (390 pontos no lado menor, `anchor` + `offset`, área segura do entalhe) e fica certo nos 4 aparelhos da aba Jogo.
- [ ] Mostrar e esconder uma tela inteira com uma chamada de script (ex.: abrir a loja).
- [ ] No `run`, o bot consegue tocar num item da lista e digitar num campo.

### Critérios de aceite: editor ("montar a tela arrastando")
- [ ] Na aba Jogo, clicar num item de tela seleciona; arrastar move e grava `offset`; puxar o canto muda o tamanho.
- [ ] Ao arrastar perto de um canto ou do centro, o item "encaixa" e o `anchor` muda sozinho, com uma linha guia.
- [ ] Um passo de desfazer por arrasto.
- [ ] Funciona com o jogo parado e jogando (editar jogando).

**v1:** imagem, painel, lista, campo de texto, montar arrastando. **Fase 2:** layout automático em grade, animação de entrada das telas.

## 3. Ganhar dinheiro

Critérios em `SERVICOS_MOBILE.md` §6. Com a decisão de 16/12, tudo é provado no emulador e no
simulador com ids de teste e loja de teste; os critérios que pedem aparelho real ficam para depois.

---

## 4. 2D (Dev Senior no runtime, Fernanda no pincel)

**História:** "Meu personagem 2D tem uma folha de desenhos (sprite sheet), corre para os dois lados e
anda num mapa feito de blocos que eu pinto no editor."

### Critérios de aceite
- [ ] **Quadro a quadro**: uma imagem com vários quadros vira animação, com quadros por segundo ajustáveis; o script troca de sequência pelo nome (como na §1).
- [ ] **Espelhar** na horizontal e na vertical pelo inspetor e pelo script (virar para a esquerda sem desenho novo).
- [ ] **Mapa de blocos**: uma grade usa os blocos de uma imagem de blocos (tileset); cada tipo de bloco pode ser sólido ou não.
- [ ] O personagem 2D anda e pula sobre o mapa de blocos sem atravessar e sem "agarrar" nas emendas.
- [ ] Mapa de 200 × 50 blocos a 60 fps no simulador.
- [ ] **Pincel no editor**: escolher um bloco, pintar, apagar e balde (preencher área); cada pincelada é um passo de desfazer.
- [ ] A IA pinta pelo MCP com o mesmo formato (linhas de texto ou lista de blocos), e a mudança aparece no editor em < 100 ms.

**v1:** tudo acima. **Fase 2:** blocos animados (água), blocos automáticos que escolhem a borda certa (auto-tile).

## 5. Inimigos que acham caminho (Dev Senior, `nav.rs`)

**História:** "O guarda me persegue pelo labirinto desviando das paredes, e os pedestres andam pela calçada."

### Critérios de aceite
- [ ] A área onde dá para andar é calculada sozinha a partir dos objetos parados com Colisão; botão no editor para **ver** essa área por cima da cena.
- [ ] O script manda um objeto ir até um ponto ou seguir outro objeto, com velocidade e "tamanho" do agente.
- [ ] O script fica sabendo quando chegou ou quando não há caminho.
- [ ] No `run`, um inimigo sai de um canto de um labirinto e chega ao jogador sem atravessar parede (teste com `track` e `expect`).
- [ ] 20 agentes andando ao mesmo tempo a 60 fps no simulador.
- [ ] Mudar uma parede no editor (ou jogando) recalcula a área em menos de 1 s.

**v1:** caminho em área plana com rampas, seguir e ir até. **Fase 2:** portas e obstáculos que se movem, agentes que desviam uns dos outros.

## 6. Vibração (Mateus, ponte nativa)

### Critérios de aceite
- [ ] O script pede vibração em três forças: leve, média e forte (sem precisar saber milissegundos).
- [ ] Desliga com uma opção do jogo (o script respeita a preferência do jogador).
- [ ] No computador e no `run`, a vibração vira uma linha no Console/relatório (para o bot conferir).
- [ ] No emulador e no simulador, a chamada chega ao lado nativo sem erro. A sensação em aparelho real fica para quando houver aparelho.

## 7. Cenário grande (André, `terrain.rs` e LOD)

**História:** "Quero uma cidade ou um campo grande onde o carro anda livre, sem o jogo ficar lento."

### Critérios de aceite
- [ ] **Terreno** a partir de uma imagem de relevo (tons de cinza = altura), com tamanho em metros e altura máxima.
- [ ] Terreno com pelo menos 2 texturas (ex.: grama e terra) misturadas por uma imagem de pintura.
- [ ] Carro (`vehicle`) e personagem andam sobre o terreno com a colisão certa.
- [ ] Terreno de 1 km × 1 km a 60 fps no simulador.
- [ ] **LOD**: um modelo pode ter versões mais leves; longe da câmera, troca sozinho, sem salto visível.
- [ ] Cena de estresse da cidade (definida pela Thaís) mostra no `forja bench` a queda de triângulos com LOD ligado.

**v1:** terreno por imagem, 2 a 4 texturas, colisão, LOD por versões. **Fase 2:** esculpir o terreno no editor, luz pré-calculada, carregar pedaços do mapa sob demanda.

---

## 8. Faltam no roadmap (proposta para o Rodrigo decidir)

Os jogos de referência usam estes recursos, e hoje o Forja não tem nenhum deles:

| Recurso | Por quê | Usado em |
|---|---|---|
| **Sumir aos poucos** | `move_to`, `rotate_to` e `scale_to` já existem; falta o mesmo para transparência (aparecer e sumir suave) | Candy Pop, Shelf Pop, Potion Pop (peças que somem), telas |
| **Arrastar objeto com o dedo** | tocar num objeto do mundo, arrastar e soltar em outro lugar (hoje só há `on_tap` no objeto e `touch()` livre na tela) | Shelf Pop (arrastar produto), Candy Pop (trocar peças) |
| **Vários idiomas** | textos do jogo em PT, EN e ES, trocados pelo idioma do aparelho | Shelf Pop, Potion Pop (3 idiomas) |
| **Música** | hoje só há `play_sound` (efeito curto). Falta trilha que repete, troca suave entre músicas e volume separado de efeitos | todos |
