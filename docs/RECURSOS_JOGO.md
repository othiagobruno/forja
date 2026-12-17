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

---

# Parte TCR: critérios de aceite da frente "preparar o Forja para o TCR"

17/12/2026. Plano e donos: `docs/TCR.md` (Rodrigo). Aqui, o **pronto** de cada linha daquela tabela, escrito
antes do código. A migração do TCR **não** é agora: nenhuma arte, cena ou código do TCR entra no repositório; as
cenas de teste usam assets nossos (Codex e ElevenLabs, `ASSETS.md`).

**Valem para todos os itens T1 a T19** (além da regra para todo recurso, no topo deste arquivo):
- [ ] Commit cita `make leve` (e `forja bench grande` quando mexe no jogo) antes e depois; não pode piorar.
- [ ] Componente, campo e função novos aparecem no manual da IA e a IA consegue usar pelo MCP sem ajuda.
- [ ] Erro de quem faz o jogo (arquivo que falta, nome errado, valor fora da faixa) vira Problema e linha no Console
      com o conserto sugerido; o jogo não para.
- [ ] O que é do celular responde com resposta falsa no `run` e no editor, e o relatório do `run` mostra a chamada.
- [ ] Textos de tela: o dono me pede as chaves quando o esquema estiver fechado; eu entrego PT e EN no mesmo dia.

Lacunas que achei no TCR e não estão na tabela do `TCR.md` aparecem marcadas **(lacuna)**; o Rodrigo decide se entram
e com quem. As que pus num item já existente seguem o dono dele.

## T1. Telas do jogo no runtime (André) — completa a §2

**História:** "A loja do TCR tem abas (Carros, Rodas, Pintura), 80 cartões que rolam com o dedo, cada um com foto,
preço e botão, e as telas entram deslizando."

- [ ] Tudo da §2 (runtime) acima.
- [ ] **9 fatias:** botão de 120 e de 300 pontos de largura com a mesma imagem ficam com os cantos iguais.
- [ ] **Abas:** um grupo de abas mostra uma página por vez; o script sabe qual está aberta e pode trocar.
- [ ] **Lista com cartões:** a lista repete um "molde" de cartão (imagem, texto, preço, botão) por item de uma lista
      de dados do script, e só desenha os cartões visíveis. 80 cartões rolando a 60 fps no `run`.
- [ ] **Grade:** a lista também pode ser em grade (2 a 4 colunas), para a loja de rodas.
- [ ] **Entrada animada:** item e tela entram e saem deslizando, aparecendo ou crescendo, com as curvas de `move_to`.
      A animação de tela continua com o jogo em pausa.
- [ ] **Pausa:** o script pausa o jogo (física, IA, animações do mundo) e a tela de pausa continua respondendo.
- [ ] O bot do `run` troca de aba, rola até o item 60, toca em "Comprar" e digita a placa.

## T2. Montar a tela arrastando (Fernanda)
- [ ] Tudo da §2 (editor) acima, também para lista, abas e painel com filhos.
- [ ] Ver a tela nos 4 aparelhos da aba Jogo, em pé e deitado, sem item saindo da área segura.
- [ ] Item escondido pelo script continua selecionável na Hierarquia (com o olho para mostrar no editor).

## T3. Kit visual das telas do jogo (Yasmin)
- [ ] Estilos prontos, aplicados com um clique no inspetor e pelo nome na IA: botão (principal, secundário, perigo,
      desligado), painel, cartão de item, barra de progresso de XP, selo de preço/moeda, selo "novo".
- [ ] Imagens do kit saem do Codex, com 9 fatias marcadas; nada desenhado por código.
- [ ] Tema claro e escuro do jogo trocado por uma linha de script, sem refazer a tela.
- [ ] A tela de loja de teste (T1) usa só o kit e fica boa nos 4 aparelhos (foto do `run` aprovada por mim).
- [ ] Botão com toque tem resposta visual (afunda) e som opcional.

## T4. Materiais de carro (Júlio)

**História:** "Na oficina o jogador pinta o capô de preto fosco, o resto de vermelho perolado, põe adesivo de chama,
insulfilm escuro e neon azul embaixo, e vê o carro mudar na hora."

- [ ] **Pintura com verniz:** brilho de verniz por cima da cor, com quantidade ajustável (fosco, acetinado, brilhante).
- [ ] **Perolado/metálico:** pontinhos de brilho (flakes) com cor e tamanho ajustáveis; somem de longe sem piscar.
- [ ] **Cor por peça:** capô, teto, para-choques, rodas e pinças com cores próprias, a partir de uma máscara de peças do modelo.
- [ ] **Livery por máscara:** padrões prontos (faixa, degradê, chamas) com 2 a 3 cores escolhidas.
- [ ] **Adesivos:** até 8 camadas com posição, tamanho, giro e cor; imagem do projeto.
- [ ] **Texto na lataria/placa (lacuna do TCR: placa digitada):** texto do script vira imagem na peça (placa Mercosul
      com até 8 letras), trocando enquanto o jogador digita.
- [ ] **Vidro com insulfilm:** escurecimento de 0 a 1 só nos vidros.
- [ ] **Luzes do carro:** farol, lanterna, freio e seta acendem pelo script e brilham com o bloom; farol ilumina à noite.
- [ ] **Neon embaixo:** cor e força; acende o chão (junto com T6).
- [ ] Tudo trocado pelo script sem recarregar o modelo; 6 pinturas trocadas em sequência no `run` com fotos.
- [ ] 30 carros pintados diferentes na cena sem passar de +1 ms por quadro e sem uma cópia de textura por carro
      além das máscaras.
- [ ] O que o jogador escolheu cabe num valor salvável (`save`) e enviável pela rede (T13).

## T5. Shaders do projeto (Júlio)
- [ ] Um arquivo `.wgsl` do projeto vira material; os parâmetros declarados nele aparecem no inspetor com nome,
      faixa e cor, e o script muda pelo nome.
- [ ] Shader com erro: linha e mensagem no Console e em Problemas; o objeto fica com um material de aviso, o jogo segue.
- [ ] Salvar o `.wgsl` com o jogo rodando atualiza na hora (editar jogando).
- [ ] Prontos de fábrica: **mar** com ondas e espuma na margem; **céu** com nuvens que andam e estrelas à noite (segue
      o dia e noite que já existe); **poça** que reflete. Os três numa cena do porto a 60 fps no `run`.
- [ ] **Folhagem que abre (lacuna do TCR: SeeThrough):** copa de árvore e grade abrem em volta do alvo quando ficam
      entre a câmera e o carro (fica com o Renan no T11 se for pela câmera).
- [ ] A IA consegue criar um shader simples (cor que pulsa) pelo MCP e ver o erro se errar.

## T6. Efeitos do carro (Sabrina)
- [ ] Estilos novos na galeria, com miniatura do Codex (como `MATERIAIS.md` parte A): chama do nitro, faísca de
      raspar no chão, raio da tempestade, fumaça do pneu furado, brilho do neon no chão.
- [ ] Nitro e faísca saem dos pontos certos do carro (escapamento, fundo) sem configurar à mão, como a fumaça de pneu.
- [ ] Faísca de raspar só aparece quando o carro rebaixado encosta no chão (quebra-molas, rampa).
- [ ] Raio clareia a cena por um instante e combina com o trovão (T9).
- [ ] Custo de cada estilo medido e anotado no `EFEITOS.md`; 10 carros com nitro ao mesmo tempo a 60 fps.

## T7. Física do carro (Dev Senior)
- [ ] Cambagem, largura de eixo, tamanho e largura de roda mudados pelo script com o jogo rodando; o carro continua
      estável e não pula ao trocar.
- [ ] **Pneu furado:** a roda furada abaixa, puxa para o lado e tem menos aderência; trocar volta ao normal.
- [ ] **Nitro:** empurrão por tempo, com quantidade que acaba e recarrega; o script sabe quanto resta.
- [ ] **Freio de mão e drift:** o traseiro escorrega controlável; o script lê o ângulo de drift (para pontuar).
- [ ] **Suspensão que pula (lacuna do TCR: "pula-pula" no ritmo do som):** o script dá um impulso por roda ou por eixo,
      para a suspensão saltar no ritmo da música (com o T9).
- [ ] **Portas, capô e porta-malas (lacuna do TCR):** partes do modelo abrem e fecham pelo script, girando na
      dobradiça, pelo nome da parte no `.glb`.
- [ ] **Reboque:** um reboque engata, segue nas curvas sem atravessar e solta pelo script.
- [ ] **Moto:** 2 rodas, inclina na curva, não cai parada no `run`, piloto montado (com T12).
- [ ] Entrar e sair do carro a pé (lacuna do TCR): o script troca o controle do personagem para o carro e volta.

## T8. Trânsito e multidão (Dev Senior)
- [ ] Rede de ruas desenhada no editor (pontos e ligações, com mão e contramão) e lida pelo script.
- [ ] Carros, motos e pedestres reaproveitados: só existem perto do jogador; os de longe somem e voltam em outro lugar.
- [ ] Param no cruzamento e no semáforo, desviam do jogador e de outros, buzinam se bloqueados (evento no script).
- [ ] Pedestres andam na calçada (usa a §5) e fogem do carro que chega rápido.
- [ ] 60 carros + 100 pedestres na cidade de teste a 60 fps no `run`; custo cresce com quem está perto, não com o total.
- [ ] A IA monta uma rede simples (um quarteirão) pelo MCP.

## T9. Som do motor e música (André na base, Dev Senior no motor) — completa a §11
- [ ] Tudo da §11 acima.
- [ ] `set_pitch` e volume por som tocando, mudados a cada quadro sem estalo.
- [ ] **Motor pelo giro:** laços gravados (lenta, médio, alto, com carga e sem carga) se misturam pelo RPM; acelerando
      e soltando soam diferente; troca de marcha audível. Sons do ElevenLabs (pedir ao Rodrigo).
- [ ] Carros do mesmo tipo dividem os mesmos sons na memória.
- [ ] **Música do arquivo aos poucos:** começa a tocar antes de carregar inteira; 10 estações cadastradas sem passar de
      +5 MB de memória.
- [ ] **Rádio:** trocar de estação com chiado curto opcional; a estação continua "andando" enquanto o jogador ouve outra.
- [ ] **Paredão (lacuna do TCR):** som de um objeto abafa com a distância (de longe só o grave) e atrás de paredes
      opcional; o script lê a batida (BPM) da música tocando para mexer suspensão, neon e dança.
- [ ] No `run`, o relatório mostra estação, faixa, volume e RPM do motor.

## T10. Terreno e LOD (André) — completa a §7
- [ ] Tudo da §7 acima.
- [ ] **Ligar só perto (lacuna do TCR: NearbyOnly):** um grupo de objetos pesados só aparece com a câmera a menos de
      X metros, conferido poucas vezes por segundo.
- [ ] **Juntar cenário parado (lacuna do TCR: CityMesh):** objetos parados com o mesmo material viram um desenho só,
      sem a pessoa fazer nada; a cidade de teste do T18 mostra a queda de chamadas de desenho no `bench`.
- [ ] Distância de visão ajustável pelo jogo (opção gráfica baixa/média/alta).

## T11. Câmeras do TCR (Renan)
- [ ] **Capô:** câmera presa no carro, olhando à frente, sem tremer com a suspensão.
- [ ] **Garagem:** gira em volta do carro com o dedo, com zoom de pinça (no computador, roda do mouse), com limites.
- [ ] **Modo foto:** câmera livre, esconde as telas, ajuste de foco e filtro, tira foto em PNG (no `run`, grava o
      arquivo; no celular, galeria pelo T16).
- [ ] **Foto para a loja (lacuna do TCR: CarPhotoStudio):** tira a foto de um carro ou personagem num fundo limpo e
      usa como imagem num cartão de tela (T1), sem precisar de arquivo pronto.
- [ ] **Minimapa:** visão de cima num quadro da tela, com ícones de jogador, polícia e objetivo; custa < 0,3 ms.
- [ ] Câmera a pé (lacuna do TCR: WalkCamera) passa para a de perseguição ao entrar no carro com troca suave.

## T12. Gente animada (Heitor) — completa a §1
- [ ] Animação de um arquivo (ex.: do Mixamo) toca em outro personagem com outro esqueleto humano.
- [ ] Conjuntos de animação trocáveis pelo nome (danças, lutas, comemorações), como um pacote.
- [ ] Pés no chão em rampa e escada; mãos presas no volante e no guidão (IK de 2 ossos) enquanto o volante gira.
- [ ] Personagem sentado no carro e montado na moto, com as mãos certas.
- [ ] 40 pedestres com animações compartilhadas na memória a 60 fps no `run`.
- [ ] Dança no ritmo da música (usa a batida do T9).

## T13. Online (Caio)
- [ ] `http_get` e `http_post` com JSON; a resposta chega num evento, com código e corpo; nunca trava o quadro.
- [ ] WebSocket: conectar, mandar, receber (texto e binário pequeno) e saber quando caiu; reconecta sozinho com espera
      crescente, e o script fica sabendo.
- [ ] Tempo limite e erro de rede viram evento com mensagem simples, nunca travam o jogo.
- [ ] Endereço com `https`/`wss` funciona; certificado inválido é recusado e avisado (não há como desligar a checagem).
- [ ] Teste com servidor local de eco no `run`: 20 mensagens por segundo sem pico de quadro; posições de 8 carros
      suavizadas (o carro dos outros não pula).
- [ ] Peso no binário medido e anotado no commit.
- [ ] No editor, as chamadas aparecem no Console (endereço e tempo), sem mostrar senha ou token.
- Fica no servidor do TCR (Node), não no Forja: placar, chat com moderação, salvar na nuvem; o Forja só precisa do HTTP e do WebSocket.

## T14. Dados do jogo (Caio)
- [ ] Arquivos JSON na pasta `dados/` do projeto lidos pelo script como tabelas (`data("carros")`).
- [ ] Um arquivo de regras ao lado diz os campos obrigatórios e as ligações (peça → carro); o `check` e o editor
      apontam campo que falta, tipo errado e peça que não existe, com o arquivo e a linha.
- [ ] Catálogo de 80 carros validado em menos de 1 s.
- [ ] Data e hora reais (`now()`), dia da semana, e diferença entre datas, para prêmio diário e evento da semana.
- [ ] 300 arquivos de script no projeto sem o editor ficar lento ao abrir nem o jogo ao começar (medir).
- [ ] A IA edita um catálogo pelo MCP e vê o erro de validação.

## T15. Serviços do celular (Mateus no nativo, Caio no script)
- [ ] Os critérios de `SERVICOS_MOBILE.md` etapas 0 a 4, com respostas falsas no `run` e no editor.
- [ ] Anúncio premiado, intersticial e banner; compra consumível, permanente e assinatura (com restaurar); Analytics,
      Crashlytics e Remote Config; login Google e Apple; notificação local agendada; consentimento UMP e ATT antes de
      qualquer anúncio; pedir avaliação na loja.
- [ ] Música pausa durante o anúncio e volta depois (§11).
- [ ] O painel de Configurações do projeto (feito) mostra cada serviço como pronto, modo teste ou falta configurar.
- [ ] Nada em aparelho real nem loja até o usuário pedir.

## T16. Sensores e saída nativa (Mateus) — completa a §6
- [ ] Tudo da §6 acima (vibração em 3 forças).
- [ ] Inclinar o celular para virar, com sensibilidade e zona morta; no computador e no `run`, simulado pelas setas
      ou pelo plano do bot.
- [ ] Salvar foto na galeria e compartilhar (texto + imagem) com resposta falsa no `run` e no editor.

## T17. Jogo grande no celular (Mateus)
- [ ] Texturas comprimidas para celular na hora do build, sem a pessoa converter nada; o tamanho antes e depois sai no
      registro do Gerar app.
- [ ] Pacotes extras de arquivos (Play Asset Delivery; no iOS, o equivalente) para passar de 150 MB; o jogo sabe se um
      pacote já baixou e mostra o progresso.
- [ ] Carregar carro (modelo + texturas + sons) sob demanda e soltar da memória quando não precisa.
- [ ] **Tela de carregamento (lacuna do TCR: LoadingScreen/LoadingSteps):** trocar de cena carregando aos poucos, com
      porcentagem para uma barra de progresso, sem congelar a tela.
- [ ] Projeto de teste de 1,5 GB gera AAB válido; abre no emulador só no Modo de teste.

## T18. Provas de escala (Thaís)
- [ ] Projeto "cidade grande" gerado por script (assets de teste, não do TCR): 80 carros `.glb`, 900 texturas, 250 sons,
      3 cenas.
- [ ] Tabela no `BENCH.md` com meta e resultado de: abrir o editor, abrir cada cena, apertar Jogar, memória do editor e
      do `run`, tempo de quadro com 30 carros e trânsito.
- [ ] Roda de novo a cada frente fechada da tabela do `TCR.md`; piora vira aviso para o dono e o Rodrigo.

## T19. Critérios e textos (Lara)
- [x] Critérios de T1 a T18 neste arquivo, antes do código (17/12/2026).
- [ ] Textos PT e EN de cada campo, componente e mensagem nova, no dia em que o dono pedir.
- [ ] Revisar a foto do `run` de cada tela nova (T1, T3) e de cada cena de teste antes de marcar a frente como pronta.
