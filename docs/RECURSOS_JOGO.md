# Recursos de jogo: critérios de aceite

Versão 1, 16/12/2026. Dona: Lara (Produto). Divisão e prioridade: `ROADMAP.md` (Rodrigo).
Tudo é provado no `forja run` (bot + `expect` + fotos) e na janela do editor no Mac.

> **Decisão do usuário (16/12/2026): primeiro terminar a plataforma.** Nada de simulador de iPhone,
> emulador Android nem aparelho real por enquanto; ninguém confere nada neles até o usuário pedir.
> Os critérios marcados *(celular, depois)* ficam guardados para essa volta.
>
> **Exceção (usuário, 17/12/2026):** o **Modo de teste** no emulador Android, no painel Gerar app, está liberado
> (dono: Mateus; `UX_FLUXOS.md` §16). Só para esse recurso. Simulador de iPhone e aparelho real continuam parados.

**Regra para todo recurso** (do roadmap): componente no esquema, funções na `script_api`, campos no
inspetor (rótulos de até 14 letras), textos no catálogo, cena de teste e teste no `run`. Este
documento diz **o que precisa funcionar para o recurso estar pronto**, pensando em quem não programa
e na IA que monta o jogo pelo MCP.

**Regra de custo (frente 0, `LEVE.md`, decisão do usuário em 16/12/2026):** pouca CPU e memória vêm
antes de qualquer recurso daqui. Cada recurso só entra se o `make leve` não piorar (editor parado
< 2% de CPU e < 250 MB, `forja run` < 150 MB, celular < 150 MB) e o commit traz o antes e o depois.
Quem pesa mais, e como ficar leve:
- **Terreno e cenário grande (§7):** o mais caro em memória; textura e relevo em tamanho limitado, LOD ligado por padrão.
- **Animação (§1) e 2D (§4):** imagens, modelos e animações carregados uma vez e compartilhados, nunca uma cópia por objeto.
- **Caminhos (§5):** área calculada só quando a cena muda, nunca a cada quadro.
- **Telas e lista com rolagem (§2):** só desenha os itens visíveis da lista.
- **Música (§11):** depois da CPU parada; tocar não pode subir a CPU com o jogo parado.
- **Vários idiomas (§10):** carrega só o idioma em uso e o base.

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
- [ ] 30 personagens animados na mesma cena a 60 fps no `forja run` e no editor.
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
- [ ] **Campo de texto**: recebe o teclado do computador no editor e no `run`, devolve o texto ao script quando confirma e respeita um limite de letras. *(celular, depois)* teclado do celular.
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

Critérios em `SERVICOS_MOBILE.md` §6. É o último da fila e depende do celular, então fica todo
para depois da plataforma pronta; por enquanto, só a simulação no `run` (§4 de lá).

---

## 4. 2D (Dev Senior no runtime, Fernanda no pincel)

**Situação:** runtime pronto na main (Dev Senior, e43a50c). Quadro a quadro e espelhar ficam dentro da Imagem 2D (`columns`, `rows`, `fps`, `animations`, `flip_x`, `flip_y`, `pixel_art`); o mapa é o componente `tilemap`. Funções de script: `tile`, `tile_at`, `tile_center`, `set_tile`. Falta: pincel no editor (Fernanda, depois da frente LEVE) e conferir na janela do editor.

**História:** "Meu personagem 2D tem uma folha de desenhos (sprite sheet), corre para os dois lados e
anda num mapa feito de blocos que eu pinto no editor."

### Critérios de aceite
- [ ] **Quadro a quadro**: uma imagem com vários quadros vira animação, com quadros por segundo ajustáveis; o script troca de sequência pelo nome (como na §1).
- [ ] **Espelhar** na horizontal e na vertical pelo inspetor e pelo script (virar para a esquerda sem desenho novo).
- [ ] **Mapa de blocos**: uma grade usa os blocos de uma imagem de blocos (tileset); cada tipo de bloco pode ser sólido ou não.
- [ ] O personagem 2D anda e pula sobre o mapa de blocos sem atravessar e sem "agarrar" nas emendas.
- [ ] Mapa de 200 × 50 blocos a 60 fps no `forja run` e no editor.
- [ ] **Pincel no editor**: escolher um bloco, pintar, apagar e balde (preencher área); cada pincelada é um passo de desfazer.
- [ ] A IA pinta pelo MCP com o mesmo formato (linhas de texto ou lista de blocos), e a mudança aparece no editor em < 100 ms.

**v1:** tudo acima. **Fase 2:** blocos animados (água), blocos automáticos que escolhem a borda certa (auto-tile).

## 5. Inimigos que acham caminho (Dev Senior, `nav.rs`)

**Situação:** pronto na main (Dev Senior, e43a50c): componente `nav_agent`, funções `go_to`, `follow`, `going`, `stop`, eventos `on_arrive` e `on_no_path`, `show_nav` no `run` e o botão na Cena que mostra onde dá para andar (só pede quadro enquanto calcula). Falta conferir na janela do editor e com terreno.

**História:** "O guarda me persegue pelo labirinto desviando das paredes, e os pedestres andam pela calçada."

### Critérios de aceite
- [ ] A área onde dá para andar é calculada sozinha a partir dos objetos parados com Colisão; botão no editor para **ver** essa área por cima da cena.
- [ ] O script manda um objeto ir até um ponto ou seguir outro objeto, com velocidade e "tamanho" do agente.
- [ ] O script fica sabendo quando chegou ou quando não há caminho.
- [ ] No `run`, um inimigo sai de um canto de um labirinto e chega ao jogador sem atravessar parede (teste com `track` e `expect`).
- [ ] 20 agentes andando ao mesmo tempo a 60 fps no `forja run` e no editor.
- [ ] Mudar uma parede no editor (ou jogando) recalcula a área em menos de 1 s.

**v1:** caminho em área plana com rampas, seguir e ir até. **Fase 2:** portas e obstáculos que se movem, agentes que desviam uns dos outros.

## 6. Vibração (Mateus, ponte nativa)

### Critérios de aceite
- [ ] O script pede vibração em três forças: leve, média e forte (sem precisar saber milissegundos).
- [ ] Desliga com uma opção do jogo (o script respeita a preferência do jogador).
- [ ] No computador e no `run`, a vibração vira uma linha no Console/relatório (para o bot conferir).
- [ ] *(celular, depois)* No emulador, no simulador e no aparelho, a chamada chega ao lado nativo e vibra.

## 7. Cenário grande (André, `terrain.rs` e LOD)

**História:** "Quero uma cidade ou um campo grande onde o carro anda livre, sem o jogo ficar lento."

### Critérios de aceite
- [ ] **Terreno** a partir de uma imagem de relevo (tons de cinza = altura), com tamanho em metros e altura máxima.
- [ ] Terreno com pelo menos 2 texturas (ex.: grama e terra) misturadas por uma imagem de pintura.
- [ ] Carro (`vehicle`) e personagem andam sobre o terreno com a colisão certa.
- [ ] Terreno de 1 km × 1 km a 60 fps no `forja run` e no editor.
- [ ] **LOD**: um modelo pode ter versões mais leves; longe da câmera, troca sozinho, sem salto visível.
- [ ] Cena de estresse da cidade (definida pela Thaís) mostra no `forja bench` a queda de triângulos com LOD ligado.

**v1:** terreno por imagem, 2 a 4 texturas, colisão, LOD por versões. **Fase 2:** esculpir o terreno no editor, luz pré-calculada, carregar pedaços do mapa sob demanda.

---

## 8. Sumir aos poucos (Caio)

Aprovado pelo Rodrigo em 16/12 (proposta desta seção, agora itens 8 a 11 do `ROADMAP.md`).

**História:** "Quando junto três produtos, eles somem devagar em vez de desaparecer de uma vez."

**Situação:** script pronto na main (Caio, 40064c6). Falta conferir com a cena de teste (Thaís) e o atalho no inspetor.

### Critérios de aceite
- [ ] `fade_to(id, alvo, segundos[, curva])` leva a transparência de 0 (invisível) a 1 (normal), com as mesmas curvas de `move_to` (linear, smooth, in, out, back, bounce, elastic). `alpha(id)` lê o valor atual.
- [ ] Funciona em Forma 3D, Modelo 3D, Imagem 2D, Texto, Botão, Barra e nas telas do jogo (§2); num pai, os filhos somem juntos.
- [ ] `stop(id)` também para o `fade_to`. Pedir outro `fade_to` troca o anterior, como nos outros movimentos.
- [ ] Objeto invisível por `fade_to` continua existindo e colidindo; para tirar de vez, o script chama `destroy` (de preferência com `after`).
- [ ] A transparência fixa é o alfa da cor (`#rrggbbaa`). No inspetor, o campo "Transparência" (0 a 1) é só um atalho para esse alfa e também vale jogando.
- [ ] No `run`, o relatório mostra a transparência e o `expect` confere; a cena de teste some 30 peças ao mesmo tempo a 60 fps.

## 9. Arrastar com o dedo (Caio no script, André no toque)

**História:** "Arrasto o produto da prateleira e solto em outra; se não couber, ele volta para o lugar."

### Critérios de aceite
- [ ] Tocar num objeto com Colisão chama `on_drag_start`; mexer o dedo chama `on_drag` com a posição; soltar chama `on_drop(alvo)` com o objeto que está embaixo do dedo, ou nada (`()`).
- [ ] Um toque rápido sem mexer continua sendo `on_tap`, sem `on_drag_start`. O limite (alguns pontos de distância) é igual em todos os aparelhos.
- [ ] O script decide o que acontece: seguir o dedo, voltar com `move_to`, encaixar. O Forja não move o objeto sozinho.
- [ ] Funciona com o mouse no computador e na aba Jogo do editor, igual ao dedo.
- [ ] Item de tela por cima (painel que bloqueia toque, §2) impede o arrasto do que está atrás.
- [ ] O bot do `run` consegue arrastar de um objeto para outro (`bot_drag`), e o `expect` confere onde ele ficou.
- [ ] Um dedo de cada vez na v1. **Fase 2:** dois dedos (pinça para zoom, girar).

## 10. Vários idiomas (Caio no core, Lara nos textos)

**História:** "O jogo abre em inglês no celular de quem fala inglês, e o jogador pode trocar para português no menu."

### Como funciona (para quem faz o jogo)
- O projeto ganha a pasta `idiomas/` com um arquivo por idioma: `pt.json`, `en.json`, `es.json`. Cada um é uma lista de chave e texto, por exemplo `"loja.comprar": "Comprar"`.
- Texto na tela e botão podem usar uma chave no lugar do texto (ex.: `@loja.comprar`), e o script usa `t("loja.comprar")`. Textos com valores usam `{nome}`: `t("fase.n", #{n: 3})`.
- O idioma vem do aparelho. O script pode trocar com `set_language("en")`, saber o atual com `language()` e a lista com `languages()`; a escolha do jogador fica gravada.
- O idioma base é `main_language` no `forja.json` (padrão `pt`). Ordem de busca: idioma escolhido, depois o base, por último `[chave]`.
- A IA usa as ferramentas `languages` (o que falta) e `language_set` (grava os textos) pelo MCP; no `run`, `"language": "en"` tira as fotos naquele idioma.

**Situação:** núcleo, script, problemas, `run` e MCP prontos na main (Caio, e5ebff9). Falta: `@chave` aparecer na tela e trocar na hora (André), idioma do aparelho no celular (André e Mateus), seletor na aba Jogo (Fernanda).

### Critérios de aceite
- [ ] Trocar o idioma muda na hora todos os textos de tela que usam chave, sem reiniciar a cena.
- [ ] Idioma do aparelho que o jogo não tem: usa o idioma principal do projeto (`forja.json`).
- [ ] Chave que falta num idioma: mostra o texto do idioma principal e aparece em Problemas, com a lista do que falta por idioma. Chave que não existe em nenhum: mostra a própria chave entre colchetes, nunca vazio.
- [ ] Na aba Jogo do editor, um seletor de idioma mostra o jogo em cada língua sem mexer no celular.
- [ ] No `run`, o plano escolhe o idioma, e as fotos saem nele (para conferir se o texto cabe).
- [ ] A IA consegue listar as chaves que faltam e preencher pelo MCP.
- [ ] Nome do app na loja por idioma fica com os serviços (fase 2).

## 11. Música (André, depois de resolver a CPU parada)

**História:** "A música do menu continua quando entro na fase e troca devagar para a música da fase."

### Critérios de aceite
- [ ] `play_music(arquivo)` toca em loop, sem estalo na emenda. `play_music(arquivo, segundos)` troca da música atual para a nova, abaixando uma e subindo a outra no tempo pedido.
- [ ] `stop_music(segundos)` para devagar. Tocar a mesma música que já está tocando não reinicia.
- [ ] A música continua ao trocar de cena com `load_scene`.
- [ ] `music_volume(v)` e `sound_volume(v)` separados, de 0 a 1, e gravados entre aberturas (para o menu de opções do jogo).
- [ ] A música pausa quando o app vai para o fundo e quando um anúncio aparece (`SERVICOS_MOBILE.md`), e volta depois.
- [ ] No `run`, o relatório diz qual música está tocando e o volume; o bot não precisa de alto-falante.
- [ ] Música não pesa: tocar música não sobe o uso de CPU com o jogo parado (item do André antes deste).
