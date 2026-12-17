# Forja: fluxos e critérios de aceite do editor

Versão 2, 16/12/2026 (Brasa 2.0 e TEMPO_REAL: editar jogando, ver no celular). Dona: Lara (Produto). Base: `DESIGN_SYSTEM.md` (Brasa) e `PLANO_UI.md`.
Textos citados entre crases (`inicio.criar`) são chaves de `TEXTOS.md`.

## 0. Para quem e para quê

**Pessoa principal:** quem cria jogos de celular com ajuda de uma IA e **não programa**
(pense na BrunoGames: puzzle, match-3, corrida 2D). A IA faz o grosso pelo MCP; o editor serve
para **ver, ajustar, jogar e gerar o app**, e para desfazer o que a IA fez.

**Pessoa secundária:** quem programa e quer abrir um script, achar um erro e corrigir rápido.

**Regra de ouro do produto:** toda tela responde a três perguntas sem precisar de manual:
o que estou vendo, o que posso fazer aqui, e como volto atrás.

### Decisões de produto que valem para todas as telas

| Tema | Decisão v1 |
|---|---|
| Salvar | Cena salva sozinha a cada mudança (como hoje). Script salva com ⌘S **e** sozinho ao trocar de aba, ao jogar e ao fechar. Nunca perder trabalho sem perguntar. |
| Desfazer | ⌘Z desfaz mudanças da pessoa **e** da IA na cena. Mudanças da IA em scripts se desfazem pela linha do tempo (`.forja/history.jsonl`, Caio). |
| Nome do objeto | O nome é o que os scripts usam. Renomear avisa quando algum script cita o nome antigo. |
| Jogo rodando | **Tudo continua editável** (TEMPO_REAL). O que a pessoa e a IA mudam fica salvo na cena e aparece no jogo vivo; o que o jogo mexe sozinho (física, scripts) não é salvo. Ver §15. |
| Linguagem | Sem jargão na interface. Termos técnicos aparecem só onde a pessoa precisa deles (nome de arquivo, código). Glossário em `TEXTOS.md` §1. |
| Acento | Toda a interface com acentuação correta. Mensagens do motor (sem acento, pensadas para a IA) ganham versão humana no editor pela chave do problema (`TEXTOS.md` §14). |

## 1. Mapa das telas

```mermaid
flowchart LR
  A[Tela inicial] -->|Criar jogo / Abrir / Recente| B[Janela do projeto]
  B --> C[Aba Cena]
  B --> D[Aba Jogo]
  B --> E[Aba Código]
  C <--> F[Hierarquia + Inspetor]
  B --> G[Painel IA ⌘L]
  B --> H[Painel inferior: Console, Problemas, Build]
  B --> I[Preferências ⌘,]
  B --> J[Configurações do projeto]
  B --> K[Paleta ⌘K]
  B --> L[Editar jogando §15]
  B --> M[Ver no celular §16]
  K -.->|qualquer ação| B
  B -->|Tela inicial| A
```

Fluxo de ponta a ponta (o teste final do plano):

```mermaid
flowchart LR
  N[Criar jogo] --> O[Conectar IA] --> P[IA cria a fase] --> Q[Ajustar no inspetor] --> R[Jogar ⌘P] --> S[Corrigir problemas] --> T[Gerar APK] --> U[Abrir pasta do APK]
```

**Aceite de ponta a ponta (v1):** uma pessoa que não programa, seguindo só o que a tela mostra,
cria um jogo, conecta a IA, joga, corrige um problema apontado e gera o APK de Android em até
15 minutos (sem contar a primeira compilação), sem abrir o terminal **exceto** para colar o comando
de conexão da IA (ver risco R1 no fim).

---

## 2. Tela inicial

**Dono:** Fernanda (F2). **Hoje:** logo, campo "Novo jogo", "Criar…", "Abrir um projeto…", lista de recentes em texto.

### Fluxos
1. **Criar jogo:** clica no cartão Novo jogo → abre um diálogo pequeno (`inicio.novo.titulo`) com o nome (`inicio.novo.nome_placeholder`) e a prévia da pasta (`inicio.novo.previa`) → escolhe um modelo (v1: só "Em branco 3D"; fase 2: 2D, puzzle, corrida) → `inicio.criar` → escolhe a pasta → abre o projeto na aba Cena com o objeto "Chão" selecionado e um toast `toast.projeto_criado`.
2. **Abrir projeto:** `inicio.abrir` → escolhe a pasta → abre. Pasta sem `forja.json` mostra `erro.pasta_sem_projeto`.
3. **Recente:** clica num cartão → abre. Cartão de projeto que sumiu do disco aparece apagado com `inicio.recente.sumiu` e a ação `inicio.recente.remover`.

### Estados
- Primeira vez (sem recentes): `inicio.vazio.titulo` + `inicio.vazio.texto` e os dois botões em destaque.
- Criando ou abrindo: botão com `Spinner` e desativado, sem clique duplo.
- Erro: `InlineError` abaixo do cartão, com o que houve e o que fazer.

### Critérios de aceite
- [ ] Botão Criar desativado com nome vazio ou só com símbolos; dica `inicio.novo.nome_invalido` explica por quê.
- [ ] Nome com acento e espaço ("Ilha das Moedas") vira pasta `ilhadasmoedas` e id `com.estudio.ilhadasmoedas`, mostrados como prévia discreta abaixo do campo (`inicio.novo.previa`).
- [ ] Pasta escolhida que já tem projeto: mostra `erro.projeto_ja_existe` e oferece `inicio.abrir_existente`.
- [ ] Recentes em cartões (nome, pasta encurtada, data da última abertura), no máximo 8, o mais recente primeiro.
- [ ] Enter no campo de nome = Criar. ⌘O = Abrir. ⌘K funciona aqui também.
- [ ] Tudo cabe sem rolagem em 1280×800.

- [ ] (Brasa 2) Três cartões de ação lado a lado: Novo jogo, Abrir projeto, Conectar IA (`inicio.cartao.*`), cada um com ícone, título e uma linha. Só o Novo jogo usa o acento.
- [ ] (Brasa 2) Recentes em lista simples, sem repetir o nome: nome, pasta em `text.muted` e tempo relativo (`tempo.*`: "há 2 horas").

**v1:** criar em branco, abrir, recentes, remover recente, prévia do id, 3 cartões.
**Fase 2:** modelos (2D, puzzle, corrida, a partir dos jogos de exemplo), novidades da versão, abrir exemplo "Ilha das Moedas" com um clique.

---

## 3. Casca da janela (toolbar, activity bar, abas, status bar, toasts)

**Dono:** Fernanda (F1).

### Fluxos
1. **Trocar de cena:** seletor `barra.cena` → lista de cenas → clica → abre. Item final `barra.cena.nova` cria cena com câmera e luz (pede o nome num `Dialog`).
2. **Jogar:** `barra.jogar` (⌘P) → vai para a aba Jogo e roda. `barra.pausar` (⌘⇧P) e `barra.parar` (⌘P de novo) voltam.
3. **Recolher painéis:** ⌘B (lateral), ⌘J (inferior), ⌘L (IA). Tamanhos lembrados na próxima abertura.
4. **Toast:** resultado de ação demorada ou que a pessoa não vê (salvou, IA mudou algo, APK pronto). Some em 4 s; erro fica até fechar.

### Critérios de aceite
- [ ] (Brasa 2) Jogar, Pausar e Parar num grupo de 3 ícones fixo no centro da toolbar, sem texto, com dica e atalho (`barra.*.dica`). Jogando, o Jogar fica verde e o Parar ativo.
- [ ] (Brasa 2) Progresso de "Gerar app" aparece na barra de status (`status.gerando_progresso`), nunca na toolbar.
- [ ] (Brasa 2) Projeto e cena como trilha ("Ilha das Moedas / main"), cada parte com menu.
- [ ] Jogar com erros na cena: não roda, abre Problemas e mostra `toast.corrija_antes_de_jogar` com a contagem.
- [ ] Jogar salva antes os scripts abertos não salvos (hoje não salva: o jogo roda a versão antiga). Dono: Caio.
- [ ] Status bar mostra: modo (`status.editando` / `status.jogando` / `status.pausado`), cena e número de objetos, avisos e erros (clicável → Problemas), estado da IA, FPS quando jogando.
- [ ] Desfazer/refazer na toolbar com dica que inclui o atalho e "também desfaz o que a IA mudou".
- [ ] Nenhum ícone feito com emoji ou símbolo solto (`⮪ ⮫ ⟲ ✨ ▶ ■ ✖` saem).
- [ ] Layout lembrado: fechar e abrir o app mantém larguras, painéis recolhidos e última aba.
- [ ] Janela mínima 1024×640 sem sobreposição de controles.

**v1:** tudo acima. **Fase 2:** arrastar abas para dividir a tela, várias janelas.

---

## 4. Aba Cena (viewport)

**Dono:** André.

### Fluxos
1. **Navegar:** arrastar = girar; botão direito ou Alt + arrastar = mover; rolar = zoom; F ou duplo clique = focar no selecionado.
2. **Selecionar:** clicar num objeto. Objetos sem forma (câmera, luz, partículas) aparecem como etiqueta clicável.
3. **Transformar:** W/E/R ou barra flutuante → arrastar a alça do eixo. Shift encaixa (0,5 m, 15°, escala uniforme).
4. **Adicionar:** `cena.adicionar` (também na hierarquia e na paleta) → o objeto nasce no centro da vista, selecionado.

### Estados
- Cena vazia: `EmptyState` com `cena.vazia.titulo` e ações `cena.adicionar` e `ia.pedir_para_ia`.
- Objeto recém-mudado pela IA: pisca em `ai` por 2,5 s (já existe; trocar azul pelo token `ai`).
- Jogo rodando: a aba Cena mostra o jogo vivo com câmera livre, e as alças funcionam (§15).

### Critérios de aceite
- [ ] A dica de navegação (`cena.dica_navegacao`) aparece nas 3 primeiras aberturas e depois só ao passar o mouse no ícone de ajuda.
- [ ] Alças com cores de eixo do Brasa; a alça sob o mouse fica destacada antes do clique.
- [ ] Soltar a alça grava e gera **um** passo de desfazer.
- [ ] Gizmo de orientação no canto; clicar num eixo muda a vista.
- [ ] Clicar no vazio limpa a seleção. Esc também.
- [ ] Texto, botão, joystick e barra (interface) não mostram alças 3D; mostram aviso `cena.ui_editar_no_jogo` (fase 2: mover na aba Jogo).

**v1:** navegação, seleção, alças, grade, gizmo de orientação, foco, barra flutuante (ferramenta, snap).
**Fase 2:** seleção por retângulo, local/global, mover interface arrastando na aba Jogo, vistas salvas.

---

## 5. Aba Jogo

**Dono:** André.

### Critérios de aceite
- [ ] Moldura do aparelho com seletor (`jogo.aparelho`) e girar tela (`jogo.girar`); orientação inicial = a do projeto.
- [ ] Parado: botão `jogo.jogar_aqui` no centro da tela do aparelho.
- [ ] Mouse vira dedo: clique = toque, arrastar = deslizar.
- [ ] Logs e erros de script aparecem no Console em tempo real; erro de script mostra toast com `toast.erro_no_script` e o link para a linha.
- [ ] Sobreposição opcional de FPS e contagem de objetos (desligada por padrão).

**v1:** acima. **Fase 2:** gravar vídeo curto do jogo, simular entalhe de outros aparelhos, multitoque.

---

## 6. Hierarquia e Inspetor

**Dono:** Dev Senior | Unity Clone.

### Fluxos
1. **Achar objeto:** busca (`hier.buscar`, ⌘F com foco na hierarquia) filtra e destaca o trecho; Esc limpa.
2. **Organizar:** arrastar uma linha para reordenar; soltar sobre outra para virar filho; soltar no topo da lista para voltar à raiz.
3. **Renomear:** F2, Enter ou duplo clique → edita na linha → Enter confirma, Esc cancela.
4. **Ações rápidas:** menu de contexto: Duplicar (⌘D), Renomear (F2), Excluir (⌫), Transformar em molde, Ocultar, Copiar nome.
5. **Editar propriedades:** seleciona → Inspetor mostra nome, molde, posição/rotação/escala, etiquetas e um cartão recolhível por componente.
6. **Adicionar componente:** `insp.add_componente` → lista com busca → o cartão novo abre já expandido.
7. **Abrir o script do objeto:** pelo cartão Script no Inspetor. A lista SCRIPTS embaixo da árvore sai (UI_AUDITORIA 4); todos os scripts ficam em Arquivos.

### Estados
- Nada selecionado: Inspetor mostra as configurações da cena (`insp.cena.titulo`) com a dica `insp.cena.dica`.
- Jogo rodando: tudo continua editável e mostra valores ao vivo (§15).
- Campo inválido (cor errada, escala 0): `InlineError` no campo, valor não é aplicado.

### Critérios de aceite
- [ ] Cada linha tem ícone pelo tipo (câmera, luz, forma, interface, script, vazio), seguindo a cor de `inspector::dot` trocada por ícone.
- [ ] Molde aparece com a etiqueta `hier.molde` e texto em `text.muted`.
- [ ] Renomear para um nome que já existe ou vazio: não aplica e mostra `erro.nome_repetido`.
- [ ] Renomear um objeto citado em script: aplica, lista os scripts afetados e oferece `insp.renomear_nos_scripts` (troca o nome neles, com um passo de desfazer). Dono: Dev Senior.
- [ ] Excluir (⌫ ou menu) não pede confirmação, nem com filhos: exclui e mostra `toast.excluido` com a ação Desfazer (DS 1.1 §5). ⌘Z também volta.
- [ ] Arrastar um corpo dinâmico para dentro de outro objeto mostra o aviso `problema.nested_body` na hora.
- [ ] Cartão de componente: título, ícone, menu (Remover, Restaurar padrão, Copiar valores, Colar valores).
- [ ] Rótulos dos campos em português (tabela `TEXTOS.md` §9) e dica ao passar o mouse com a descrição.
- [ ] Seletor de arquivo lista só os tipos certos e mostra `insp.nenhum_arquivo` + ação `insp.importar` quando vazio.
- [ ] Arrastar um número (NumberField) gera **um** passo de desfazer, não um por quadro.

**v1:** busca, arrastar para reordenar e trocar pai, renomear inline, menu de contexto, ícones, cartões com menu, seletores de arquivo e objeto, excluir com toast e Desfazer.
**Fase 2:** multisseleção e edição de vários objetos, ocultar/travar objeto no editor, colar componente em vários objetos.

---

## 7. Código

**Dono:** Caio.

### Fluxos
1. **Abrir:** clicar num script (Arquivos, Inspetor ou link de erro) → abre em aba; se já aberto, só foca.
2. **Editar e salvar:** digita; a aba mostra • quando não salvo; ⌘S salva; erro de sintaxe aparece sublinhado na linha e numa faixa no topo com linha e coluna.
3. **Achar:** ⌘F busca, ⌥⌘F substitui, ⌃G vai para linha.
4. **Criar script:** em Arquivos ou no Inspetor (`codigo.novo_script`) → pede o nome → cria com o modelo `on_start` / `on_update` comentado em português.

### Critérios de aceite
- [ ] Realce de sintaxe com as cores do §2.1.
- [ ] Fechar aba não salva (⌘W) pergunta: `dialogo.salvar_antes.titulo` com Salvar, Não salvar, Cancelar.
- [ ] Script mudado pela IA com a aba sem mudanças locais: recarrega sozinho e mostra `toast.ia_mudou_script`. Com mudanças locais: barra `codigo.conflito` com "Usar a versão da IA" e "Manter a minha".
- [ ] Clicar num erro de script no Console ou em Problemas abre o arquivo na linha certa.
- [ ] Autocompletar sugere as funções de `script.md` com a descrição em português.
- [ ] Atalhos W/E/R/⌫ não agem na cena enquanto o foco está no código.

**v1:** abas múltiplas, realce, erro na linha, buscar/substituir, ir para linha, salvar automático ao jogar/trocar, conflito com a IA, criar script com modelo.
**Fase 2:** autocompletar completo (v1 aceita só nomes de funções), dica de parâmetros, formatar código.

---

## 8. Painel IA (⌘L)

**Dono:** Caio. Sem chat próprio nem chave de API na v1 (decisão do plano). **Lugar:** aba da coluna da direita, ao lado do Inspetor, mesma largura, sem cobrir nada (⌘L alterna; UI_AUDITORIA 5).

### Fluxos
1. **Conectar:** painel fechado e IA nunca conectada → status bar mostra `status.ia_desconectada` → clicar abre o painel com o passo a passo: escolher Claude Code ou Codex → `ia.copiar_comando` → colar no terminal → o painel muda para conectado sozinho quando a primeira ferramenta é chamada.
2. **Acompanhar:** linha do tempo (`ia.linha_do_tempo`) com cada mudança: hora, resumo ("criou moeda, mudou player"), botões `ia.ver` (seleciona e foca) e `ia.desfazer`.
3. **Pedir ideias:** lista de pedidos prontos copiáveis (`ia.sugestoes.*`) para quem não sabe por onde começar.

### Critérios de aceite
- [ ] Estados claros: nunca conectada, aguardando primeira chamada, conectada (última atividade há X min).
- [ ] "Desfazer" numa mudança antiga desfaz só até ela, com confirmação se houver mudanças depois (`dialogo.desfazer_ate`).
- [ ] Tudo que veio da IA usa a cor `ai` (linha do tempo, piscar na cena, entradas do console).
- [ ] Comando copiado mostra toast `toast.copiado`.
- [ ] Caminho com espaço ou apóstrofo no comando funciona colado no terminal (já tratado hoje; manter teste).

**v1:** passo a passo de conexão, detecção de conectado, linha do tempo (lida do `.forja/history.jsonl`) com ver/desfazer para cena e scripts, sugestões de pedidos.
**Fase 2:** botão que registra o MCP sem terminal, chat dentro do editor (precisa aprovação do usuário por causa de chave e custo), botão "pedir para a IA consertar" num problema.

---

## 9. Build (aba no painel inferior) e Configurações do projeto

**Dono:** Mateus.

### Fluxos
1. **Gerar app:** `barra.gerar_app` ▾ → Android (APK) ou iOS (simulador) → painel Build abre com etapas, progresso e log → fim com `build.pronto` + `build.abrir_pasta` (e `build.instalar` quando houver aparelho/emulador).
2. **Ambiente:** primeira vez ou falha de ambiente → lista de checagem (`build.ambiente.*`): Rust, alvo Android/iOS, SDK, NDK, Java, Xcode. Cada item: ok, falta (com o que fazer) ou checando.
3. **Configurar projeto:** menu do projeto → `proj.titulo` → nome, id do pacote, versão, orientação, ícone → validação na hora.

### Critérios de aceite
- [ ] Durante o build, o botão Gerar app fica desativado e a status bar mostra progresso; o editor continua usável.
- [ ] Primeira compilação avisa `build.primeira_vez` (alguns minutos).
- [ ] Erro mostra a causa em português e o conserto sugerido no topo; o log completo fica recolhido abaixo.
- [ ] Erros de cena bloqueiam o build antes de compilar e levam a Problemas.
- [ ] Botão `build.cancelar` interrompe o processo.
- [ ] Id do pacote inválido: `erro.id_pacote_invalido` com exemplo.
- [ ] Mudar a orientação no projeto atualiza a aba Jogo.

**v1:** Android APK de teste e iOS simulador, etapas + log + abrir pasta, checagem de ambiente, configurações do projeto (sem ícone).
**Fase 2:** ícone do app, AAB/IPA assinados para as lojas, instalar no aparelho conectado, histórico de builds.

---

## 10. Console e Problemas (painel inferior)

**Dono:** Fernanda (casca) + Caio (links de erro).

### Critérios de aceite
- [ ] Abas Console, Problemas (com contagem em `Badge`) e Gerar app (`build.titulo`; "build" não aparece na tela).
- [ ] Problemas mostram texto humano pela chave do problema (`TEXTOS.md` §14), o objeto e um botão `problemas.mostrar` que seleciona e foca.
- [ ] Filtro por nível no Console (tudo, avisos, erros) e `console.limpar`.
- [ ] Sem problemas: vazio com `problemas.nenhum` e `problemas.vazio.texto`. Console vazio: `console.vazio.titulo` e `console.vazio.texto`.

**v1:** acima. **Fase 2:** filtro por origem (IA, jogo, editor), copiar linha.

---

## 11. Preferências (⌘,)

**Dono:** Fernanda (F2).

### Itens v1
| Grupo | Item | Padrão |
|---|---|---|
| Geral | Abrir o último projeto ao iniciar | Ligado |
| Aparência | Tamanho da interface (90%, 100%, 110%, 125%) | 100% |
| Aparência | Reduzir movimento | Desligado |
| Editor de código | Tamanho da fonte do código | 12,5 |
| Editor de código | Salvar ao trocar de aba | Ligado |
| Cena | Velocidade da câmera | Média |
| Atalhos | Lista somente leitura (⌘⇧/) | — |

### Critérios de aceite
- [ ] Mudança vale na hora, sem botão Salvar, e fica guardada entre aberturas.
- [ ] Busca no topo filtra os itens.
- [ ] `prefs.restaurar` volta tudo ao padrão com confirmação.

**Fase 2:** tema claro, editar atalhos, idioma da interface (EN/ES).

---

## 12. Paleta de comandos (⌘K)

**Dono:** Fernanda (F2), registro central usado por todos.

### Fluxos
1. ⌘K → digita → lista mistura comandos, objetos da cena, arquivos e cenas, com grupo à esquerda e atalho à direita → Enter executa.
2. Prefixos: `>` só comandos, `@` só objetos, `#` só arquivos (mostrados na dica `paleta.dica`).

### Critérios de aceite
- [ ] Abre em menos de 100 ms e aceita digitar na hora.
- [ ] Busca tolera erro de digitação e acento ("camera" acha "Câmera").
- [ ] Comandos usados recentemente aparecem primeiro com campo vazio.
- [ ] Comando indisponível no momento (ex.: Duplicar sem seleção) aparece desativado com o motivo, não some.
- [ ] Todo botão e item de menu do editor tem um comando equivalente (lista em `TEXTOS.md` §12).
- [ ] ⌘⇧/ e ⌘? (teclado ABNT2) abrem a lista de atalhos.
- [ ] Esc fecha e devolve o foco para onde estava.

**v1:** comandos, objetos, arquivos, cenas, recentes. **Fase 2:** comandos com argumento ("Ir para linha 40"), ações da IA.

---

## 15. Editar jogando (TEMPO_REAL)

**Donos:** Dev Senior (inspetor e hierarquia no modo Jogar), André (runtime aplica o patch), Caio
(hub e script quente). **Meta:** a mudança aparece no jogo no próximo quadro (< 16 ms) e o script
salvo vale em < 100 ms, sem perder o estado.

### Regras (o que a pessoa precisa entender sem manual)
1. **O que você e a IA mudam fica salvo. O que o jogo mexe sozinho, não.** Física, scripts e
   animações mexem só no objeto vivo; ao parar, tudo volta ao que está na cena salva.
2. **Inspetor jogando mostra o valor vivo** (o que está acontecendo agora). Ao editar um campo, o
   valor novo vai para a cena salva **e** para o objeto vivo no mesmo quadro.
3. **Objeto criado pelo jogo** (cópia de molde, como `coin_3`) aparece na hierarquia em itálico com
   a etiqueta `ao_vivo.criado_pelo_jogo`. Ele é **só leitura** (decisão do Rodrigo): o inspetor mostra
   `ao_vivo.criado_aviso` e o botão `ao_vivo.ver_molde`, que seleciona o molde para editar todos.
   Editar a cópia viva e "Aplicar no molde" ficam para a fase 2. Se o jogo trocou de cena, o
   inspetor avisa `ao_vivo.outra_cena`: a mudança vale na próxima vez que a cena abrir.
4. **Objeto destruído pelo jogo** sai da hierarquia viva; se estava selecionado, a seleção vira o pai
   ou nada, sem erro.
5. **Desfazer jogando** desfaz só o que a pessoa e a IA mudaram (na cena e no vivo), nunca o que o
   jogo fez.
6. **Script quente:** salvar um script troca as funções no jogo rodando e mantém as variáveis
   `this.*`. `on_start` não roda de novo; quem quiser usa `ao_vivo.reiniciar_objeto`. Script com
   erro: o jogo segue com a versão anterior, e o Código mostra `ao_vivo.script_erro`.
7. **Guardar o que o jogo fez** (v1): menu do objeto → `ao_vivo.guardar_estado` copia posição,
   rotação e escala vivas para a cena. Útil para posicionar algo jogando.

### Critérios de aceite
- [ ] Com o jogo rodando, mudar a cor de um objeto no inspetor muda no jogo no próximo quadro e continua a cor nova depois de Parar.
- [ ] Mover um objeto com física enquanto joga: ele vai para o lugar novo, e Parar o devolve a esse lugar novo (foi a pessoa que mudou), não ao antigo.
- [ ] Um objeto que caiu pela física volta à posição salva ao Parar.
- [ ] Mudar `speed` no script do player e salvar: o player muda de velocidade em < 100 ms sem voltar ao início e sem perder moedas (`score` continua).
- [ ] Erro de sintaxe salvo com o jogo rodando: o jogo não para, o Console mostra o erro com linha e o toast `ao_vivo.script_erro`.
- [ ] Mudança da IA pelo MCP com o jogo rodando aparece no jogo em < 100 ms e pisca na hierarquia.
- [ ] Objeto criado pelo jogo não aceita edição: mostra o aviso e "Ver o molde" seleciona o molde; nada é gravado na cena pela cópia.
- [ ] ⌘Z com o jogo rodando desfaz a última mudança da pessoa e não mexe em física nem em placar.
- [ ] Primeira vez que alguém edita jogando: dica única `ao_vivo.primeira_vez`, que não volta depois.
- [ ] Status bar mostra `status.ao_vivo` enquanto joga.
- [ ] Parar volta a editar em < 100 ms, com a cena salva + as mudanças feitas jogando.

**v1:** tudo acima, no jogo dentro do editor. **Fase 2:** avançar um quadro com o jogo pausado, gravar e voltar no tempo, editar jogando no celular pelo inspetor do celular.

## 16. Ver no celular (TEMPO_REAL)

**Donos:** Mateus (player dev, conexão, pareamento), Fernanda (indicador na status bar), Caio (hub).
**Meta:** mudança salva aparece no celular em < 300 ms, sem gerar app e sem perder o estado.

> **Decisão do usuário (17/12/2026): Modo de teste no emulador Android.** "Ver no celular" vira o
> **Modo de teste** dentro do painel Gerar app, separado das 3 opções de gerar: o jogo abre no emulador
> Android e cena, script, imagem, modelo e som mudam ao vivo, sem gerar o app de novo. Dono: Mateus.
> Simulador de iPhone e aparelho real continuam parados; o que fala deles abaixo fica para depois.
>
> Histórico: em 16/12 o usuário parou tudo de celular para terminar a plataforma; antes disso, a v1
> previa emulador e simulador, com cabo USB, Wi-Fi e iPhone de verdade na fase 2.

**Lugar:** painel Gerar app (`build.titulo`), bloco `celular.titulo` "Modo de teste" com `celular.ver.dica`,
os botões `celular.ver`, `celular.reiniciar` e `celular.parar`, e a linha `celular.nao_e_o_app`. Na barra de
status, `status.celular_conectado` com a dica `status.celular_conectado.dica`.

### Fluxos
1. **Primeira vez no aparelho:** `celular.ver` (toolbar, paleta) → painel `celular.titulo` →
   `celular.instalar_player` instala o Player Forja (versão de desenvolvimento) uma vez só
   (emulador Android ou simulador do iPhone; cabo USB na fase 2). Mostra o progresso e `celular.instalar.texto`.
2. **Conectar ao emulador:** o painel lista os emuladores Android abertos, achados sozinho
   (`celular.procurando`), com `celular.abrir_emulador` para abrir um (`celular.abrindo_emulador`; sem emulador instalado, `celular.sem_emulador`). *(depois)* `celular.abrir_simulador`. Clicar num aparelho → o Player abre, baixa o projeto
   (`celular.enviando`) e roda a cena inicial.
3. *(fase 2)* **Conectar pela rede Wi-Fi (Android sem cabo):** `celular.wifi` → o editor mostra um código de 6
   dígitos (`celular.codigo`) → a pessoa digita no Player → conecta. O código vale 2 minutos e só na
   rede local.
4. **Conectado:** status bar mostra `status.celular_conectado` (nome e latência). Toda mudança salva
   (pessoa, IA, script, imagem, som) chega ao celular mantendo o estado. Logs e erros do celular
   vão para o Console com a etiqueta `console.origem_celular`.
5. **Caiu a conexão:** status `status.celular_reconectando`; reconecta sozinho quando o aparelho
   volta, sem perder nada no editor.

### Critérios de aceite
- [ ] Do zero até o jogo rodando no emulador Android em menos de 2 minutos, só com cliques (inclui instalar o Player). *(depois)* O mesmo no simulador de iPhone.
- [ ] Cena, script, imagem, modelo e som mudam no emulador sem gerar o app de novo. Mudança que precisa reiniciar (ex.: Configurações do projeto) avisa com `celular.reiniciar_para_ver`.
- [ ] `celular.parar` encerra o modo de teste e deixa o emulador aberto; toast `celular.parado`.
- [ ] Erros do celular aparecem no Console com a etiqueta `console.origem_celular`.
- [ ] Nada aberto: `celular.nenhum` com o botão `celular.abrir_emulador`, nunca uma lista vazia sem explicação.
- [ ] Mudar uma cor no inspetor aparece no celular em < 300 ms; o jogo no celular não reinicia.
- [ ] Salvar um script atualiza o celular com as mesmas regras do script quente (§15).
- [ ] O Player Forja de desenvolvimento **nunca** vai para a loja: "Gerar app" para publicar não leva o servidor de desenvolvimento, e a validação bloqueia se levar.
- [ ] Fechar o editor derruba a conexão. *(fase 2)* Código de pareamento errado 5 vezes bloqueia por 1 minuto.
- [ ] `celular.reiniciar` reinicia o jogo no celular sem reinstalar nada.
- [ ] *(depois)* Emulador e simulador conectados ao mesmo tempo recebem a mesma mudança (até 3).

**Agora:** Modo de teste no emulador Android. **Depois:** simulador do iPhone. **Fase 2:** Android de verdade pelo cabo e pela rede Wi-Fi, iPhone de verdade (assinatura da Apple, `SERVICOS_MOBILE.md` Etapa 0), inspetor apontando para o objeto vivo do celular, QR code no lugar do código.

## 13. Priorização resumida

| Tela | v1 | Fase 2 |
|---|---|---|
| Tela inicial | criar em branco, abrir, recentes em cartões | modelos de jogo, exemplo com um clique |
| Casca | toolbar, activity bar, abas, status bar, toasts, layout lembrado | dividir tela |
| Cena | alças, gizmo, grade, foco, barra flutuante | seleção por retângulo, mover interface |
| Jogo | aparelho, girar, mouse = dedo, FPS | vídeo, multitoque |
| Hierarquia/Inspetor | arrastar, renomear, menus, ícones, seletores | multisseleção, renomear nos scripts |
| Código | abas, realce, erros, busca, conflito com IA | autocompletar completo, formatar |
| IA | conexão guiada, linha do tempo, ver/desfazer | chat, consertar com IA |
| Build | APK teste, simulador iOS, checagem de ambiente | lojas, ícone, instalar no aparelho |
| Preferências | 6 itens + atalhos | tema claro, editar atalhos, idiomas |
| Paleta | comandos, objetos, arquivos, cenas | argumentos, ações da IA |

## 14. Decisões tomadas (Rodrigo, 16/12/2026)

- **R1. Terminal:** aprovado. O aceite v1 permite um único passo no terminal para conectar a IA (e instalar os SDKs do build). O botão que registra o MCP sozinho fica para a fase 2.
- **R2. Textos do motor:** aprovado. O editor traduz pela chave `code` do problema em `ds/textos.rs` (Fernanda), sem crate nova; a IA continua recebendo o texto atual. Caio é dono das descrições do esquema e dos códigos de problema.
- **R3. Salvar e desfazer:** Jogar salva scripts abertos e desfazer da IA cobre scripts via `.forja/history.jsonl` (Caio). Renomear avisa e oferece atualizar os scripts (Dev Senior).
- Com a lixeira em `.forja/lixeira` (Caio), excluir arquivo em Arquivos não pede confirmação; mostra toast "Movido para a lixeira" com Desfazer.
