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

A coluna "Serve para" mostra exemplos de uso em qualquer gênero.

| # | Recurso | Dono | Serve para |
|---|---|---|---|
| 1 | Animação de personagem | Dev Senior | personagens, criaturas e pilotos |
| 2 | Telas do jogo | André (runtime), Fernanda (editor) | todos: loja, mapa de fases, pausa, vitória, perfil |
| 3 | Ganhar dinheiro | Mateus (nativo), Caio (script) | todos (ver `SERVICOS_MOBILE.md`) |
| 4 | 2D: quadro a quadro, espelhar, mapa de blocos | Dev Senior (runtime), Fernanda (pincel) | jogos 2D e puzzles |
| 5 | Inimigos que acham caminho | Dev Senior | inimigos, multidões e veículos da máquina |
| 6 | Vibração | Mateus | todos (combo, vitória, batida) |
| 7 | Cenário grande (terreno e LOD) | André | mundos abertos |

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

**Situação:** pronto na main (Dev Senior, e43a50c): componente `nav_agent`, funções `go_to`, `follow`, `going`, `stop`, eventos `on_arrive` e `on_no_path`, `show_nav` no `run` e o botão na Cena que mostra onde dá para andar (só pede quadro enquanto calcula). Com terreno (peça 32): anda sobre o relevo e dá a volta nos paredões, 20 agentes no `run` e na janela do editor (BENCH.md, "Inimigos sobre terreno").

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
- [x] `play_music(arquivo)` toca em loop, sem estalo na emenda. `play_music(arquivo, segundos)` troca da música atual para a nova, abaixando uma e subindo a outra no tempo pedido.
- [x] `stop_music(segundos)` para devagar. Tocar a mesma música que já está tocando não reinicia.
- [x] A música continua ao trocar de cena com `load_scene`.
- [x] `music_volume(v)` e `sound_volume(v)` separados, de 0 a 1, e gravados entre aberturas (para o menu de opções do jogo).
- [ ] A música pausa quando o app vai para o fundo (feito, não conferido em aparelho) e quando um anúncio aparece (`SERVICOS_MOBILE.md`), e volta depois.
- [x] No `run`, o relatório diz qual música está tocando e o volume; o bot não precisa de alto-falante.
- [x] Música não pesa: tocar música não sobe o uso de CPU com o jogo parado (item do André antes deste).

---

# Peças genéricas: critérios de aceite (`PECAS_GENERICAS.md`)

Versão 3, 17/12/2026. Plano e donos: `docs/PECAS_GENERICAS.md` (Rodrigo). **Regra do usuário (`AGENTS.md`): o Forja é
genérico e configurável para qualquer jogo, e nada de jogo específico entra no repositório** (nem no código,
nem nos documentos, nem nos testes). Os jogos de exemplo ficam fora do repositório, em `../forja-exemplos`. Cada item abaixo é uma peça que serve a qualquer gênero. O que for de um jogo só (efeitos, telas, câmeras e regras dele) mora no
repositório desse jogo, feito com scripts, dados e presets em cima destas peças.

**Valem para todos os itens T1 a T19** (além da regra para todo recurso, no topo deste arquivo):
- [ ] **Teste dos 3 gêneros:** o commit diz em uma linha como um puzzle, um plataforma e um corrida usariam a peça.
      Se só um usaria, não entra.
- [ ] **Nomes genéricos em tudo:** componente, campo, função, opção, preset da biblioteca, texto do catálogo, cena
      de teste e exemplo do manual da IA ("força", "junta", "material por parte"), nunca nome de um jogo.
- [ ] **Biblioteca é dado:** estilos, materiais e partículas prontos são arquivos que o editor copia para o projeto;
      a engine só lê o formato, e o jogo edita a sua cópia. A biblioteca só tem coisas neutras.
- [ ] **Prova numa cena de teste neutra em `testes/<nome>`** (como `testes/basico`, `testes/luz`, `testes/materiais`,
      `testes/telas`), que roda no `run` com `expect` e fotos. Os jogos de exemplo ficam fora do repositório, em
      `../forja-exemplos`, e não servem de prova.
- [ ] Commit cita `make leve` (e `forja bench grande` quando mexe no jogo) antes e depois; não pode piorar.
- [ ] A IA usa a peça pelo MCP sem ajuda; o manual mostra exemplos de mais de um gênero.
- [ ] Erro de quem faz o jogo vira Problema e linha no Console com o conserto; o jogo não para.
- [ ] O que é do celular responde com resposta falsa no `run` e no editor, e o relatório mostra a chamada.
- [ ] Textos de tela: o dono me pede as chaves quando o esquema fechar; entrego PT e EN no mesmo dia.

Itens marcados **(lacuna)** são necessidades que achei e que o primeiro plano não tinha, já escritas como peça genérica.

## T1. Telas do jogo no runtime (André) — completa a §2
- [ ] Tudo da §2 (runtime) acima.
- [ ] **Imagem com 9 fatias:** a mesma imagem em botão de 120 e de 300 pontos fica com cantos iguais.
- [ ] **Abas:** um grupo mostra uma página por vez; o script sabe qual está aberta e troca.
- [ ] **Lista com molde:** a lista repete um item-molde (qualquer combinação de imagem, texto, botão) para cada
      linha de uma lista de dados do script, e só desenha os visíveis. Em lista e em grade (2 a 4 colunas).
- [ ] **Animação de entrada e saída** de item e de grupo (deslizar, aparecer, crescer) com as curvas de `move_to`,
      que continua com o jogo em pausa.
- [ ] **Pausa do mundo:** o script pausa física, animações e scripts do mundo; as telas seguem respondendo.
- [ ] Prova (`testes/telas`): lista de 80 itens com molde rolando a 60 fps no `run`; o bot troca de aba, rola até o
      item 60, toca num botão e digita num campo.

## T2. Montar a tela arrastando (Fernanda)
- [ ] Tudo da §2 (editor) acima, também para lista com molde, abas e grupo com filhos.
- [ ] Ver a tela nos 4 aparelhos da aba Jogo, em pé e deitado, sem item saindo da área segura.
- [ ] Item escondido pelo script continua selecionável na Hierarquia.

## T3. Estilos e temas de tela (Yasmin)
- [ ] Um estilo é um arquivo do projeto (`styles/*.json`) com a aparência de qualquer item de tela (imagem 9 fatias,
      cor, fonte, tamanho, estados tocado e desligado); o item usa o estilo pelo nome.
- [ ] O editor oferece uma **biblioteca neutra** (botão principal, secundário, perigo; painel; barra de progresso;
      selo; campo de texto), copiada para o projeto ao escolher.
- [ ] Imagens da biblioteca saem do Codex, com as 9 fatias marcadas.
- [ ] Tema (conjunto de estilos) trocado por uma linha de script, sem refazer a tela.
- [ ] Mudar o arquivo de estilo com o jogo rodando atualiza na hora.
- [ ] Prova (`testes/telas`): uma tela de menu, uma de pausa e uma lista usam só estilos do projeto e ficam boas nos
      4 aparelhos e nos 2 temas (fotos do `run` aprovadas por mim).

## T4. Material completo e por parte do modelo (Júlio)
- [ ] Componente "Materiais por parte" e `set_material(id, parte, {...})` / `reset_material(id, parte)`: a parte é o
      nome de um nó ou de um material do `.glb` (sem lista de nomes fixos), e "*" vale para todas. Campos: cor,
      metálico, aspereza, verniz, aspereza do verniz, brilho próprio e cor do brilho, transparência, textura, sem luz.
- [ ] O inspetor mostra as partes que o modelo tem e deixa ajustar cada uma; a IA lista as partes pelo MCP.
- [ ] Trocar pelo script não recarrega o modelo; objetos com o mesmo material dividem a memória até alguém mudar um.
- [ ] **Máscara de cores (lacuna):** uma imagem diz onde cada uma de 2 a 4 cores vale numa parte (faixas, padrões).
- [ ] **Texto em superfície (lacuna):** um texto do script vira imagem numa parte do modelo e muda enquanto o jogador
      digita (placa, nome numa camisa, letreiro).
- [ ] **Luz presa a um nó (lacuna):** qualquer luz pode seguir um nó do modelo (lanterna na mão, luz de um robô).
- [ ] O estado dos materiais cabe num valor salvável (`save`) e enviável pela rede (T13).
- [ ] Prova (`testes/materiais`): um modelo com 4 partes troca 6 combinações pelo script, com fotos no `run`; 30 cópias
      com materiais diferentes não passam de +1 ms por quadro.

## T5. Shader do projeto (Júlio)
- [x] Um `.wgsl` do projeto vira material; os parâmetros declarados nele aparecem no inspetor com nome, faixa e
      cor, e o script muda pelo nome.
- [x] Shader com erro: linha e mensagem no Console e em Problemas; o objeto fica com um material de aviso.
- [x] Salvar o `.wgsl` com o jogo rodando atualiza na hora.
- [x] Exemplos neutros (água com espuma na margem, céu com nuvens e estrelas, superfície que reflete, pintura com
      brilho em pontinhos) são **arquivos de exemplo** que o editor copia para o projeto; nenhum embutido.
- [x] **Abrir em volta de um ponto (lacuna):** um exemplo deixa a superfície transparente num raio em volta de um ponto
      dado pelo script (folhagem ou parede entre a câmera e o personagem).
- [x] A IA cria um shader simples (cor que pulsa) pelo MCP e vê o erro se errar.

## T6. Partículas por dados (Sabrina)
- [ ] Um efeito é um arquivo do projeto (`particles/*.json`) com todos os parâmetros abertos; o componente usa o
      efeito pelo nome do arquivo. O enum de estilos sai do código.
- [ ] A biblioteca neutra (fogo, fumaça, faíscas, poeira, chuva, neve, explosão, água, brilho, folhas, névoa...) é
      copiada para o projeto quando escolhida, com a miniatura do Codex; a galeria lista biblioteca + projeto.
- [ ] Emissor que segue um nó do modelo e liga pelo que o script mandar (velocidade, contato, um valor qualquer).
- [ ] Mudar o arquivo com o jogo rodando atualiza na hora; cenas antigas que usavam um estilo continuam iguais.
- [ ] Prova (`testes/particulas`): os presets da biblioteca rodam juntos a 60 fps; custo de cada um no `EFEITOS.md`.
      Nenhum preset com nome de jogo no código nem na biblioteca.

## T7. Veículo genérico e juntas (Dev Senior)
- [x] Rodas configuráveis (raio, largura, cambagem, suspensão, aderência, tração, direção), mudadas com o jogo
      rodando sem o veículo pular.
- [x] Motor e marchas por curva (força pelo giro); o script lê giro, marcha e velocidade.
- [x] O script aplica força e impulso no corpo ou numa roda, e muda a aderência de cada roda (turbo, gelo, pneu
      gasto e saltos são o jogo que decide, com essas três coisas).
- [x] **Juntas:** fixa, bola e **dobradiça com limites e motor** (porta, alavanca, ponte levadiça), criadas pelo
      inspetor e pelo script; engatar e soltar.
- [x] **Parte do modelo como objeto (lacuna):** um nó do `.glb` pode ser tratado como objeto (mover, girar, pôr
      junta), sem separar o arquivo.
- [x] Equilíbrio para 2 rodas: não cai parado, inclina na curva.
- [x] Prova (`testes/veiculo`): um veículo de 4 rodas muda roda e cambagem pelo script e segue estável; recebe força e
      perde aderência atrás pelo script; puxa um reboque numa curva; uma porta abre pela dobradiça; um de 2 rodas
      fica de pé parado no `run`. Nenhum efeito ou regra de um jogo embutido no veículo.

## T8. Caminhos e reaproveitamento (Dev Senior)
- [x] Grafo de caminhos (pontos ligados, mão única ou dupla, prioridade nas junções) desenhado no editor e lido
      pelo script; objetos seguem o caminho, esperam na junção e desviam de obstáculos.
- [x] Reaproveitar objetos (pool): pegar e devolver um objeto pronto sem criar nem destruir.
- [x] Só perto da câmera: objetos longe param de calcular e voltam quando a câmera chega.
- [ ] Prova (`testes/caminhos`): 60 veículos + 100 pessoas andando num grafo a 60 fps no `run`, custo pelo que está
      perto. Serve igual para inimigos de tower defense e animais de fazenda.

## T9. Som (Dev Senior) — completa a §11
- [ ] Tudo da §11 acima (falta o anúncio pausar a música, com o T15).
- [x] Tom e volume por som tocando, mudados a cada quadro sem estalo; misturar laços pelo script.
- [x] Música lida do arquivo aos poucos; 10 músicas cadastradas sem passar de +5 MB.
- [x] Canais de volume (música, efeitos, voz e os que o jogo criar) com volume salvo.
- [x] **Volume por distância (lacuna):** o som de um objeto diminui com a distância por uma curva ajustável e pode
      perder os agudos de longe (filtro).
- [x] **Nível e batida (lacuna):** o script lê o nível atual e a batida (BPM) do som tocando (jogo de ritmo, luz que
      pulsa com a música).
- [x] Prova (`testes/som`): um motor genérico com 3 laços misturados pelo valor de um controle deslizante troca sem
      estalo; uma lista de músicas troca com fade; um som se afasta e abafa.

## T10. Terreno, LOD e cenário grande (André) — completa a §7
- [ ] Tudo da §7 acima.
- [ ] **Ativar por distância (lacuna):** um grupo de objetos só aparece com a câmera a menos de X metros, conferido
      poucas vezes por segundo.
- [ ] **Juntar cenário parado (lacuna):** objetos parados com o mesmo material viram um desenho só, sem a pessoa
      fazer nada; o `bench` mostra a queda de chamadas de desenho.
- [ ] Distância de visão ajustável pelo jogo (opção gráfica).

## T11. Peças de câmera (Renan)
- [ ] Câmera presa a um objeto ou nó com deslocamento e suavização.
- [ ] Órbita em volta de um alvo por toque (dedo e pinça; mouse e roda no computador), com limites.
- [ ] Câmera livre controlada pelo script.
- [ ] **Câmera numa imagem da tela:** uma segunda câmera desenha numa imagem usada por um item de tela, com tamanho
      e frequência ajustáveis; custa < 0,3 ms a 256 px (mapa de cima, retrovisor, foto de um objeto para um ícone).
- [ ] `screenshot()` grava a tela (com ou sem as telas do jogo) em PNG no `run`; no celular, galeria pelo T16.
- [ ] Troca suave entre duas câmeras; **objetos entre a câmera e o alvo** podem ficar transparentes (lacuna, com o T5).
- [ ] Prova (`testes/camera`): as quatro peças e o screenshot numa cena só; os tipos antigos de câmera saem da engine.

## T12. Animação (Heitor) — completa a §1
- [x] Animação de um arquivo (ex.: Mixamo) toca em outro modelo com outro esqueleto humano.
- [x] Conjuntos de animação trocáveis pelo nome (um pacote de várias animações).
- [x] IK de 2 ossos: pé no chão em rampa, mão presa a um ponto que se move.
- [x] Prova (`testes/animacao`): 40 personagens com animações compartilhadas na memória a 60 fps no `run`; um deles
      com a mão presa a uma alavanca que gira.

## T13. Rede (Caio)
- [ ] HTTP (GET/POST com JSON) e WebSocket (texto e binário pequeno) pelo script; a resposta chega num evento,
      nunca trava o quadro. Reconecta com espera crescente e avisa o script.
- [ ] Tempo limite e erro de rede viram evento com mensagem simples. `https`/`wss` funcionam; certificado inválido
      é recusado e avisado.
- [ ] No editor, as chamadas aparecem no Console (endereço e tempo), sem mostrar senha ou token.
- [ ] Peso no binário medido no commit.
- [ ] Prova (teste com servidor local de eco no `run`): 20 mensagens por segundo sem pico de quadro; posições de
      8 objetos remotos suavizadas.

## T14. Dados do projeto (Caio)
- [ ] Arquivos JSON em `data/` lidos pelo script como tabelas.
- [ ] Um arquivo de regras diz campos obrigatórios, tipos e referências entre arquivos; `check` e editor apontam
      erro com arquivo e linha.
- [ ] Data e hora reais, dia da semana e diferença entre datas.
- [ ] 300 scripts no projeto sem o editor ficar lento ao abrir nem o jogo ao começar (medir).
- [ ] A IA edita um arquivo de dados pelo MCP e vê o erro de validação.
- [ ] Prova (`testes/dados`): um catálogo neutro de 80 itens validado em < 1 s, com uma referência quebrada apontada.

## T15. Serviços do celular (Mateus no nativo, Caio no script)
- [ ] Os critérios de `SERVICOS_MOBILE.md` etapas 0 a 4, com respostas falsas no `run` e no editor: anúncios
      (premiado, intersticial, banner), compras (consumível, permanente, assinatura, restaurar), analytics, crash,
      config remota, login Google e Apple, notificação local, consentimento antes de anúncio, pedir avaliação.
- [ ] Música pausa durante o anúncio e volta depois (§11).
- [ ] Nada em aparelho real nem loja até o usuário pedir.

## T16. Sensores e saída nativa (Mateus) — completa a §6
- [ ] Tudo da §6 acima.
- [ ] Inclinação do aparelho (com sensibilidade e zona morta); simulada por teclas no computador e pelo plano do bot no `run`.
- [ ] Salvar imagem na galeria e compartilhar texto + imagem, com resposta falsa no `run` e no editor.

## T17. Jogo grande (Mateus)
- [ ] Texturas comprimidas para celular na hora do build, sem a pessoa converter nada; tamanho antes e depois no registro.
- [ ] Pacotes extras de arquivos (Play e iOS) para passar de 150 MB; o jogo sabe se um pacote já baixou e o progresso.
- [ ] Carregar e soltar um conjunto de arquivos sob demanda pelo script.
- [ ] **Carregar cena em segundo plano (lacuna):** trocar de cena sem congelar, com a porcentagem para uma barra de progresso.
- [ ] Projeto de teste de 1,5 GB gera AAB válido; no emulador só no Modo de teste.

## T18. Prova de escala (Thaís)
- [ ] Projeto gerado com assets de teste neutros: 80 modelos, 900 texturas, 250 sons, 3 cenas.
- [ ] Tabela no `BENCH.md` com meta e resultado: abrir o editor, abrir cada cena, Jogar, memória do editor e do
      `run`, tempo de quadro com 30 veículos e o T8 ligado.
- [ ] Roda de novo a cada item fechado; piora vira aviso para o dono e o Rodrigo.

## T19. Critérios e textos (Lara)
- [x] Critérios de T1 a T18 genéricos, com prova em cena neutra (versão 3, 17/12/2026).
- [ ] Textos PT e EN de cada campo, componente e mensagem nova, no dia em que o dono pedir, só com nomes genéricos.
- [ ] Nomes de presets (materiais, partículas, estilos) moram no próprio arquivo do preset, em PT e EN, e não no
      catálogo do editor. Quando cada dono converter, tiro do catálogo as chaves antigas que ficaram sem uso.
- [ ] Revisar a foto do `run` de cada cena de prova antes de marcar o item como pronto.

---

# Fase 2: critérios de aceite (itens 21 a 35 do `PECAS_GENERICAS.md`)

Versão 1, 17/12/2026. Pedido do usuário: "bora seguir com todos". Donos e estado: `docs/PECAS_GENERICAS.md`, seção
Fase 2 (Rodrigo). **Valem todos os gerais de T1 a T19** (teste dos 3 gêneros, nomes genéricos, prova em `testes/<nome>`
com `run`, `expect` e fotos, `make leve` antes e depois, IA pelo MCP, erro vira Problema e linha no Console, o que é do
celular responde com resposta falsa no `run` e no editor). Textos de tela: `TEXTOS.md` §23.3 (PT) e `TEXTOS_EN.md` (EN);
as chaves marcadas "proposta" trocam pelo nome real quando o dono fechar o esquema.

O item só vira "pronto" com: commit na main, teste automático no `check.sh`, prova na janela do editor (Thaís, item 34)
e fotos do `run` aprovadas por mim.

## F21. Pacotes que chegam depois (Mateus) — completa o T17
- [ ] `android.asset_packs` aceita as 3 entregas: `install_time` (junto com o app), `fast_follow` (logo depois da
      instalação, sozinho) e `on_demand` (só quando o script pedir). O Problema "entrega ainda não existe" sai.
- [ ] O `check` confere os limites de tamanho da Play antes do build (por pacote e no total), com os números da
      documentação oficial citados no commit, e avisa em palavras simples qual pacote passou e quanto.
- [ ] Prova local com AAB de 1,5 GB: `bundletool` valida o AAB e lista um módulo por pacote com a entrega certa; o
      teste local do `bundletool` (`--local-testing`) mostra o jogo achando cada pacote. **Nada enviado à Play** e o APK
      do jogo de teste não é instalado no emulador (o usuário disse "ainda não").
- [ ] Os arquivos de enchimento do projeto de 1,5 GB são neutros (imagens do Codex que já existem, repetidas); nada
      com nome de jogo.
- [ ] Tempo do build e tamanho de cada pacote entram no registro do build.
- [ ] Biblioteca Play Asset Delivery ou outra dependência do Gradle só depois do OK do Rodrigo (nome, versão e licença).
- [ ] Prova (`testes/pacotes`): um pacote de cada entrega.

## F22. Carregar e soltar pacotes pelo script (Caio no script, Mateus no nativo)
- [ ] `pack_load(nome)` pede o pacote; `pack_state(nome)` devolve o estado (esperando, baixando, esperando Wi-Fi,
      pronto, falhou) e o progresso de 0 a 1; um evento avisa o script quando o pacote fica pronto ou falha. Os nomes
      finais ficam na tabela única `script_api` (Caio).
- [ ] `pack_unload(nome)` solta da memória os arquivos de um pacote `on_demand`; o relatório do `run` mostra a
      memória antes e depois.
- [ ] Pedir um pacote que já está pronto chama o evento logo, sem baixar de novo. Pedir de novo enquanto baixa não
      começa outro download.
- [ ] Sem internet ou sem espaço: estado "falhou" com o motivo em palavras simples; o jogo não para.
- [ ] Download grande no 4G: o jogo só pede; a confirmação que aparece é a da Play.
- [ ] Usar um arquivo de pacote que ainda não chegou: Problema e Console com o nome do pacote e do arquivo; o objeto
      fica com aviso e o jogo não para.
- [ ] No computador e no `run`: resposta falsa com progresso andando num tempo que o plano do bot escolhe (ex.: 3 s),
      linha no Console; o `expect` confere os estados e o evento.
- [ ] Prova (`testes/pacotes`): tela com barra de progresso feita só com estilos da biblioteca; fotos em 0%, no meio e
      pronto.

## F23. Teclado do celular no campo de texto (Mateus)
- [ ] Tocar num `text_field` abre o teclado do aparelho. Se o teclado cobrir o campo, a tela sobe até o campo ficar
      visível, e desce quando o teclado fecha.
- [ ] O campo Teclado escolhe o tipo (Letras ou Números). O limite de letras (`max_length`) vale ao digitar e ao colar.
- [ ] Confirmar no teclado fecha o teclado e entrega o texto ao script (o mesmo evento do computador). Tocar fora
      fecha sem perder o que foi digitado. O botão Voltar do Android fecha primeiro o teclado.
- [ ] Acentos e ç aparecem certos; letra que a fonte não tem não quebra o jogo.
- [ ] No computador e no `run` nada muda: teclado do computador e o bot digitando.
- [ ] Prova: emulador só pelo **Modo de teste** do painel Gerar app, um emulador por vez, fechado ao terminar; fotos com
      o teclado aberto em pé e deitado, e o campo visível nas duas.

## F24. Montar telas arrastando com o jogo rodando (Fernanda) — completa o T2
- [ ] Botão **Montar tela** (⌘⇧M) na barra da aba Jogo, só jogando. Ligado, o mouse arrasta os itens de tela em vez de
      tocar no jogo, e o jogo continua rodando. Desligado, o mouse volta a ser o dedo do jogador.
- [ ] Clicar num item seleciona também na Hierarquia e no Inspetor; arrastar muda `offset`; puxar o canto muda `size`.
- [ ] Perto de um canto ou do centro, o item encaixa com uma linha guia, o `anchor` muda sozinho e aparece
      "Preso em: {canto}".
- [ ] O que se monta assim fica salvo na cena ao parar (regra 1 do editar jogando, `UX_FLUXOS.md` §15). Um passo de
      desfazer por arrasto.
- [ ] Vale para lista com molde, abas e grupo com filhos (move o grupo inteiro). Item escondido pelo script continua
      selecionável na Hierarquia.
- [ ] Item fora da área segura do aparelho escolhido fica com contorno de aviso.
- [ ] LEVE: o modo Montar não pede quadro sozinho com o jogo pausado; editor parado continua < 2% de CPU.
- [ ] Prova (`testes/telas`): na janela do editor, mover o botão de pausa para o outro canto e mudar o tamanho de um
      card com o jogo rodando; fotos nos 4 aparelhos da aba Jogo.

## F25. Pincel do mapa de blocos 2D (Fernanda; desenho da Yasmin) — completa a §4
- [ ] Com um Mapa de blocos selecionado, o painel **Blocos** mostra as miniaturas dos blocos da imagem de blocos, e os
      modos Pintar, Apagar e Preencher. Botão direito apaga. Sem imagem de blocos, o painel diz como começar.
- [ ] O bloco escolhido aparece por cima da grade embaixo do mouse antes do clique. Arrastar rápido pinta uma linha
      sem buracos.
- [ ] Uma pincelada (do clique até soltar) é um passo de desfazer. Preencher num mapa de 200 × 50 termina em < 100 ms.
- [ ] Pelo painel dá para marcar um bloco como sólido ("Bloqueia passagem", o campo Blocos sólidos). ⌥ clique na cena
      pega o bloco (conta-gotas). Desenho e atalhos em `DESENHO_FASE2.md` (Yasmin).
- [ ] Jogando, pintar um bloco sólido faz o personagem colidir com ele no próximo quadro.
- [x] A IA pinta pelo MCP no mesmo formato e a mudança aparece no editor em < 100 ms. (Caio: `paint` no `scene_edit`,
      ~1,5 ms por pedido e um passo de desfazer cada; `docs/BENCH.md`, teste `mcp_paints_tiles_and_editor_follows`.)
- [ ] LEVE: painel aberto e parado não pede quadro; o commit traz a memória do desfazer depois de 100 pinceladas.
- [ ] Prova: cena 2D neutra em `testes/` com um mapa de blocos; pintar uma plataforma, preencher uma área, apagar e
      desfazer, com fotos na janela do editor.

## F26. Galeria de partículas com miniaturas (Sabrina; desenho da Yasmin) — completa o T6
- [ ] No inspetor das Partículas, uma galeria em grade mostra cada efeito com miniatura e nome (o nome PT e EN vem do
      próprio arquivo do efeito), em dois grupos: **Do projeto** e **Biblioteca**, com "Ver todos" abrindo a janela com
      busca pelo nome e as categorias do desenho (`DESENHO_FASE2.md`, Yasmin); efeito sem categoria cai em Outros.
- [ ] Escolher da biblioteca copia o efeito para `particles/` e avisa; escolher do projeto só troca. Dá para desfazer.
- [ ] Miniatura da biblioteca é a imagem do Codex. Efeito do projeto sem miniatura mostra um ícone neutro (ou uma foto
      do próprio efeito tirada uma vez e guardada); nada desenhado por código.
- [x] Miniatura **parada**: passar o mouse só destaca a borda (1 px `BORDER_STRONG`) e a dica mostra nome e
      descrição inteiros; nada anima no hover nem na janela (`DESENHO_FASE2.md` §26). **Galeria aberta e parada não
      pede quadro** (editor parado < 2% de CPU). Decisão do Rodrigo (17/12): prévia animada faria o editor pedir quadro
      sem parar, contra a LEVE. Atendido na entrega da Sabrina (1b99cc2), teste
      `janela_parada_nao_pede_quadro_e_abre_rapido`.
- [ ] Com 30 efeitos, a galeria abre em < 200 ms e só carrega as miniaturas visíveis; o commit traz a memória a mais.
- [ ] Prova (`testes/particulas`): foto da galeria com o editor em português e em inglês.

## F27. Idiomas completos (André na tela, Mateus no aparelho, Fernanda no seletor) — completa a §10
- [ ] Texto e botão com `@chave` mostram o texto do idioma atual no `run`, no editor e no celular. `set_language`
      troca na hora, sem reiniciar a cena, também dentro de lista com molde e abas. Texto com valores (`{n}`) também
      troca.
- [ ] Na primeira abertura o jogo usa o idioma do aparelho; se o jogo não tem esse idioma, usa `main_language`. A
      escolha do jogador, depois de gravada, vale mais que o aparelho.
- [ ] No computador e no `run`, o idioma vem do plano do bot ou do seletor da aba Jogo (aparelho simulado).
- [ ] Seletor **Idioma** na barra da aba Jogo, com os idiomas do projeto e "Do aparelho". Muda só a vista: não mexe no
      projeto nem na escolha gravada do jogador.
- [ ] No Inspetor, campo Texto que começa com @ mostra embaixo "Mostrando em {idioma}: {texto}".
- [ ] LEVE: só o idioma atual e o base ficam na memória; trocar de idioma não sobe a memória.
- [ ] Prova (`testes/telas`): a mesma tela em português e em inglês, fotos do `run` dos dois; trocar pelo seletor com o
      jogo rodando.

## F28. Shader do projeto recebe sombra e aceita imagem (Júlio) — completa o T5
- [ ] Objeto com Shader do projeto recebe a sombra do Sol, igual ao material normal. `@no_shadow` continua tirando.
      **Falta anotada (Júlio, 17/12):** lâmpada e spot ainda não iluminam o shader do projeto, então não fazem sombra nele.
- [ ] Parâmetro do tipo imagem aparece no Inspetor com o seletor de imagens do projeto; o script troca pelo nome do
      arquivo.
- [ ] Imagem que não existe: **aviso** em Problemas (`shader_texture`, não erro) e linha no Console com o parâmetro e o
      arquivo; o objeto fica xadrez rosa e preto e o jogo não para.
- [ ] Trocar a imagem jogando atualiza na hora. A mesma imagem em vários objetos fica uma vez só na memória.
- [ ] Pelo menos um shader de exemplo usa imagem e mostra sombra; a IA cria um shader com imagem pelo MCP.
- [ ] Prova (`testes/shader`): foto com a sombra de um cubo caindo sobre um objeto com shader do projeto e um parâmetro
      de imagem trocado pelo script; custo da sombra no commit.

## F29. Céu físico sem clarear demais (Júlio)
- [ ] Com Tipo de céu **Atmosfera**, a cena ao meio-dia fica com brilho parecido com o do céu Degradê; o commit traz o
      brilho médio das duas fotos.
- [ ] Objeto branco ao meio-dia não vira branco chapado; pôr do sol e noite ficam escuros sem perder o céu.
- [ ] O conserto é no fundo do céu, sem correção automática de exposição e sem campo novo (Júlio, 17/12). O campo
      Exposição continua valendo como antes. Cena antiga com Atmosfera muda pouco (fotos antes e depois no commit).
- [ ] Com a hora do dia andando (Duração do dia), o brilho muda suave, sem piscar.
- [ ] Prova (`testes/luz`): fotos às 6 h, 12 h, 18 h e 22 h, com Atmosfera e com Degradê lado a lado.

## F30. Luz pré-calculada para cenário grande (André; proposta ao Rodrigo antes de começar)
- [ ] Um botão calcula a luz dos objetos parados da cena, com porcentagem e Cancelar; o editor continua usável
      enquanto calcula.
- [ ] O resultado fica em arquivos do projeto (formato da proposta aprovada) e volta ao abrir; objeto que se mexe
      continua com a luz normal.
- [ ] Mudou o cenário depois de calcular: aviso em Problemas de que a luz ficou velha (não bloqueia Jogar nem Gerar
      app).
- [ ] Antes de Gerar app, o painel mostra quanto a luz calculada ocupa (MB) e o limite para celular da proposta.
- [ ] O jogo fica mais leve com a luz calculada: `forja bench grande` antes e depois no `BENCH.md`.
- [ ] Prova (`testes/terreno` ou `testes/regioes`): fotos com e sem a luz calculada, e o tempo para calcular.

## F31. 30 personagens animados no `forja run` (Heitor) — mede a §1
- [ ] Cena de prova em `testes/animacao` com 30 personagens animados ao mesmo tempo.
- [ ] Número no `BENCH.md`: FPS, p95 do quadro e memória, com o Mac livre (sem outra compilação na fila).
- [ ] Meta da §1: 60 fps. Se não bater, o commit diz onde gasta e o que propõe.

## F32. Inimigos andando sobre terreno (Dev Senior) — completa a §5 e o T10
- [ ] `nav_agent` calcula onde dá para andar sobre o Terreno, respeitando Rampa máxima e Degrau máximo, e desvia dos
      objetos parados em cima dele.
- [ ] O botão "Mostrar onde dá para andar" desenha a área por cima do relevo.
- [ ] Calcular a área não trava o quadro (fica em segundo plano); tempo e memória no commit, com terreno de 1 km².
- [ ] 20 agentes perseguindo o jogador sobre o terreno a 60 fps no `run` e no editor.
- [ ] Prova (`testes/terreno` ou `testes/caminhos`): com `track` e `expect`, um agente sai do pé de um morro, sobe
      pela rampa que dá e chega ao jogador sem cortar pela parte íngreme.

## F33. `make leve` do editor parado (Yasmin)
- [ ] `make leve` mede o editor parado com um projeto aberto: CPU < 2% e memória < 250 MB; número no `LEVE.md`.
- [ ] Mede também parado com cada painel novo da fase 2 aberto (pincel, galeria de partículas, montar tela).
- [ ] Passa pela fila (`scripts/fila.sh`) e termina com erro quando passa da meta.

## F34. Prova na janela do editor (Thaís)
- [ ] Peças 1 a 20 e cada item F21 a F33 conferidos na janela do editor no Mac, com foto e data.
- [ ] Um teste automático por entrega, rodando no `check.sh`.
- [ ] Falha vira aviso para o dono e para o Rodrigo.

## F35. Critérios e textos da fase 2 (Lara)
- [x] Critérios F21 a F35 genéricos, com prova em cena neutra (versão 1, 17/12/2026).
- [x] Textos PT e EN da fase 2 no catálogo (`TEXTOS.md` §23.3) e o inglês da §20 (2D, caminhos, telas e idiomas).
- [ ] Trocar as chaves "proposta" pelo nome real quando cada dono fechar o esquema, no mesmo dia.
- [ ] Revisar as fotos do `run` de cada prova antes de o item virar "pronto".
