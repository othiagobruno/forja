# Forja: fluxos e critérios de aceite do editor

Versão 1.1, 16/12/2026 (alinhada ao DESIGN_SYSTEM 1.1). Dona: Lara (Produto). Base: `DESIGN_SYSTEM.md` (Brasa) e `PLANO_UI.md`.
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
| Desfazer | ⌘Z desfaz mudanças da pessoa **e** da IA na cena. Scripts: desfazer do próprio editor de texto (fase 2: desfazer script mudado pela IA). |
| Nome do objeto | O nome é o que os scripts usam. Renomear avisa quando algum script cita o nome antigo. |
| Jogo rodando | Enquanto joga, a cena fica travada para edição (como hoje) e isso é dito na tela. |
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
1. **Criar jogo:** digita o nome (`inicio.novo.nome_placeholder`) → escolhe um modelo (v1: só "Em branco 3D"; fase 2: 2D, puzzle, corrida) → `inicio.criar` → escolhe a pasta → abre o projeto na aba Cena com o objeto "Chão" selecionado e um toast `toast.projeto_criado`.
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

**v1:** criar em branco, abrir, recentes em cartões, remover recente, prévia do id.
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
- [ ] Botão Jogar sempre no mesmo lugar, no centro da toolbar; em modo jogo vira Pausar + Parar no mesmo lugar.
- [ ] Jogar com erros na cena: não roda, abre Problemas e mostra `toast.corrija_antes_de_jogar` com a contagem.
- [ ] Jogar salva antes os scripts abertos não salvos (hoje não salva: o jogo roda a versão antiga).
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
- Jogo rodando: viewport congela e mostra `cena.travada_jogando`.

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

### Estados
- Nada selecionado: Inspetor mostra as configurações da cena (`insp.cena.titulo`) com a dica `insp.cena.dica`.
- Jogo rodando: tudo desativado com `insp.pare_para_editar` no topo.
- Campo inválido (cor errada, escala 0): `InlineError` no campo, valor não é aplicado.

### Critérios de aceite
- [ ] Cada linha tem ícone pelo tipo (câmera, luz, forma, interface, script, vazio), seguindo a cor de `inspector::dot` trocada por ícone.
- [ ] Molde aparece com a etiqueta `hier.molde` e texto em `text.muted`.
- [ ] Renomear para um nome que já existe ou vazio: não aplica e mostra `erro.nome_repetido`.
- [ ] Renomear um objeto citado em script: aplica e mostra `toast.renomeou_scripts` com a lista de scripts (fase 2: oferecer trocar nos scripts).
- [ ] Excluir (⌫ ou menu) não pede confirmação, nem com filhos: exclui e mostra `toast.excluido` com a ação Desfazer (DS 1.1 §5). ⌘Z também volta.
- [ ] Arrastar um corpo dinâmico para dentro de outro objeto mostra o aviso `problema.nested_body` na hora.
- [ ] Cartão de componente: título, ícone, menu (Remover, Restaurar padrão, Copiar valores, Colar valores).
- [ ] Rótulos dos campos em português (tabela `TEXTOS.md` §9) e dica ao passar o mouse com a descrição.
- [ ] Seletor de arquivo lista só os tipos certos e mostra `insp.nenhum_arquivo` + ação `insp.importar` quando vazio.
- [ ] Arrastar um número (NumberField) gera **um** passo de desfazer, não um por quadro.

**v1:** busca, arrastar para reordenar e trocar pai, renomear inline, menu de contexto, ícones, cartões com menu, seletores de arquivo e objeto, excluir com toast e Desfazer.
**Fase 2:** multisseleção e edição de vários objetos, ocultar/travar objeto no editor, trocar nome nos scripts automaticamente, colar componente em vários objetos.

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
**Fase 2:** autocompletar completo (v1 aceita só nomes de funções), dica de parâmetros, formatar código, desfazer script mudado pela IA na linha do tempo.

---

## 8. Painel IA (⌘L)

**Dono:** Caio. Sem chat próprio nem chave de API na v1 (decisão do plano).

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

**v1:** passo a passo de conexão, detecção de conectado, linha do tempo com ver/desfazer para cena, sugestões de pedidos.
**Fase 2:** desfazer script na linha do tempo, chat dentro do editor (precisa aprovação do usuário por causa de chave e custo), botão "pedir para a IA consertar" num problema.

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
- [ ] Abas Console, Problemas (com contagem em `Badge`), Build.
- [ ] Problemas mostram texto humano pela chave do problema (`TEXTOS.md` §14), o objeto e um botão `problemas.mostrar` que seleciona e foca.
- [ ] Filtro por nível no Console (tudo, avisos, erros) e `console.limpar`.
- [ ] Sem problemas: `problemas.nenhum` em `success`.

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

## 14. Riscos e dúvidas em aberto

- **R1. "Sem terminal" x conectar IA.** O plano diz que o fluxo completo deve ser feito sem terminal, mas conectar Claude Code ou Codex exige colar um comando no terminal, e o build exige SDKs instalados. Proposta: o aceite v1 aceita esse único passo no terminal; fase 2 avalia um botão que registra o MCP sozinho.
- **R2. Textos do motor.** As mensagens de `forja_core` (problemas, erros de arquivo) estão sem acento e com termos em inglês (`scale`, `collider`). Proposta: o editor traduz pela chave `code` do problema (`TEXTOS.md` §14), sem mudar o que a IA recebe.
- **R3. Salvar e desfazer inconsistentes.** Cena salva sozinha, script não; Jogar não salva scripts; desfazer da IA só cobre a cena; renomear quebra scripts em silêncio. Os critérios acima corrigem o que dá na v1.
- Nota: com o `.forja/history.jsonl` gravado pelo MCP (aprovado para o Caio), a linha do tempo da IA (§8) deve ler dali, e não do vigia de disco: assim ela mostra também as mudanças de script. Se der tempo, "desfazer script mudado pela IA" pode subir de fase 2 para v1.
- Nota: com a lixeira em `.forja/lixeira` (aprovada para o Caio), excluir arquivo em Arquivos não pede confirmação; mostra toast "Movido para a lixeira" com Desfazer.
