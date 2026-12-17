# Plano de testes da interface do editor (Brasa)

Versão 1, 16/12/2026. Dona: Thaís (QA). Base: `DESIGN_SYSTEM.md` v1 e `PLANO_UI.md` v1.
Lido em modo somente leitura: `crates/forja_editor/src` (main.rs, doc.rs, theme.rs, view.rs, inspector.rs).

Como usar: cada item é uma caixa para marcar no PR. **[A]** = coberto pelo roteiro automático
(`FORJA_EDITOR_TEST`), **[M]** = manual, **[F]** = foto de regressão.
Ambiente padrão: macOS, janela 1440×900, escala 1× e 2× (Retina), mouse e trackpad, teclado
ABNT2 e US.

---

## 1. Contraste AA dos tokens (§2.1)

Fórmula WCAG 2.x (luminância relativa sRGB). Cores com transparência foram misturadas sobre
`bg.panel` (ou `bg.sidebar` onde indicado). Limites: **texto 4,5:1**, texto grande (≥ 18,66 px
semibold) 3:1, **contornos de controle e foco 3:1** (WCAG 1.4.11). Script da conta:
pode ser refeito por qualquer um a partir desta tabela (valores reproduzíveis).

### 1.1 Texto sobre fundos

| texto \ fundo | bg.app | bg.sidebar | bg.panel | bg.elevated | bg.input | hover (panel) | active (panel) | selected (panel) | accent.muted (panel) | selected (sidebar) |
|---|---|---|---|---|---|---|---|---|---|---|
| `text.primary` | 15.51 | 14.90 | 14.36 | 13.35 | 13.92 | 13.02 | 11.92 | 11.63 | 11.20 | 12.20 |
| `text.secondary` | 7.68 | 7.38 | 7.11 | 6.61 | 6.89 | 6.45 | 5.91 | 5.76 | 5.55 | 6.05 |
| `text.muted` | **3.81** | **3.66** | **3.53** | **3.28** | **3.42** | **3.20** | **2.93** | **2.86** | **2.75** | **3.00** |
| `text.disabled` | 2.27 | 2.18 | 2.10 | 1.95 | 2.03 | 1.90 | 1.74 | 1.70 | 1.64 | 1.78 |
| `accent` | 7.40 | 7.11 | 6.85 | 6.37 | 6.64 | 6.21 | 5.69 | 5.55 | 5.34 | 5.82 |
| `accent.hover` | 8.52 | 8.19 | 7.89 | 7.34 | 7.65 | 7.16 | 6.55 | 6.39 | 6.16 | 6.71 |
| `success` | 7.70 | 7.40 | 7.13 | 6.63 | 6.91 | 6.46 | 5.92 | 5.77 | 5.56 | 6.06 |
| `warning` | 9.16 | 8.80 | 8.48 | 7.89 | 8.22 | 7.69 | 7.04 | 6.87 | 6.62 | 7.21 |
| `danger` | 5.77 | 5.54 | 5.34 | 4.96 | 5.18 | 4.84 | **4.43** | **4.33** | **4.17** | 4.54 |
| `info` | 6.92 | 6.65 | 6.41 | 5.95 | 6.21 | 5.81 | 5.32 | 5.19 | 5.00 | 5.45 |
| `ai` | 7.05 | 6.77 | 6.52 | 6.06 | 6.32 | 5.92 | 5.42 | 5.28 | 5.09 | 5.55 |

**Requisito do §2.1 cumprido:** `text.primary` (14.36) e `text.secondary` (7.11) passam com folga sobre `bg.panel`, e também sobre todos os outros fundos.

### 1.2 Texto sobre cor sólida (botões, badges)

| Par | Razão | Resultado |
|---|---|---|
| `on.accent` sobre `accent` | 7.54 | passa |
| `on.accent` sobre `accent.hover` | 8.68 | passa |
| `text.primary` sobre `accent` | **2.10** | falha: o botão primário precisa usar `on.accent` |
| `text.primary` sobre `danger` (botão Excluir/Parar) | **2.69** | falha |
| `text.primary` sobre `success` (botão Jogar) | **2.01** | falha |
| `text.primary` sobre `info` | **2.24** | falha |
| texto escuro `#140A04` sobre `danger` / `success` / `info` | 5.88 / 7.84 / 7.05 | passa |

### 1.3 Contornos, foco e código

| Par | Razão | Resultado (mínimo 3:1) |
|---|---|---|
| `border.subtle` sobre panel | 1.16 | divisória decorativa: isenta |
| `border.default` sobre `bg.input` | **1.28** | falha: o campo de texto não se distingue do painel |
| `border.strong` (hover) sobre `bg.input` | **1.58** | falha |
| `focus.ring` (acento 60%) sobre app / panel / input / elevated | 3.31 / 3.22 / 3.17 / 3.13 | passa, mas por pouco |
| `focus.ring` sobre linha selecionada (`bg.selected`) | **2.92** | falha |
| `focus.ring` sobre botão primário (laranja sobre laranja) | **1.00** | falha: o foco fica invisível |
| Sintaxe: comentário `#5C6370` sobre app / panel | **3.17 / 2.94** | falha |
| Sintaxe: palavra-chave, função, texto, número, tipo, operador | 7.1 a 13.9 | passa |
| Eixos X / Y / Z sobre `bg.app` | 5.77 / 7.70 / 6.92 | passa |

### 1.4 O que falha e sugestões

> **Decidido pelo Rodrigo (DESIGN_SYSTEM 1.1):** tudo aceito. `text.muted #82868F`, comentário
> `#7A818E`, `on.danger/on.success/on.info #140A04`, `border.input #666970` em campos e controles
> (`border.default` fica decorativo, `border.strong #82858D` no hover), `focus.ring` 100%, 2 px,
> afastado 2 px. O teste agora é conferir que o código usa esses tokens (§6).

| # | Problema | Sugestão | Efeito |
|---|---|---|---|
| C1 | `text.muted` 3.53 sobre panel. É usado em dicas e placeholders, que contam como texto. | `#82868F` (4.87 panel, 4.52 elevated, 4.72 input) ou `#90949D` (passa em todos, inclusive seleção, mas fica perto do `secondary`) | Números de linha podem continuar em `muted` (são decorativos) |
| C2 | Texto claro sobre `danger`/`success`/`info` | Criar `on.danger`, `on.success` e `on.info` = `#140A04`; ou usar botão "danger" vazado (texto `danger` sobre `bg.panel`, 5.34) | Evita botão Jogar/Excluir ilegível |
| C3 | Campos sem contorno visível (1.28) | Contorno de campo em `#666970` (3.13 sobre input) **ou** aceitar como no Cursor e garantir que todo campo tenha rótulo visível ao lado | 1.4.11 é AA |
| C4 | Foco invisível sobre o acento e fraco na seleção | Anel 100% acento (5.55 sobre a seleção) com 2 px de afastamento (anel externo); no botão primário, um anel `text.primary` 1 px por dentro + acento por fora | Teclado primeiro (§1.4) depende disso |
| C5 | `danger` sobre seleção 4.17 a 4.43 | Erro dentro de linha selecionada: usar ícone + `text.primary`, ou `danger` `#F66262` | Caso raro (objeto com erro selecionado) |
| C6 | Comentário de código 2.94 | `#7A818E` (4.53 sobre panel) | Itálico fino piora a leitura, por isso vale subir |
| C7 | `text.disabled` 2.10 | WCAG isenta controles desativados. Manter, mas **todo desativado precisa de tooltip dizendo o porquê** | Item do checklist §2 |

Recheque obrigatório quando: mudar qualquer hex do §2.1, criar o tema claro (fase 2) ou mudar a
opacidade de hover/active/selected.

---

## 2. Checklist por componente (galeria `--galeria`)

### 2.1 Regras que valem para todo controle

Para cada componente, a galeria mostra uma linha por estado. Marcar todos:

| Estado | O que conferir |
|---|---|
| Normal | cores só de `ds::tokens`; altura `md 28` (ou sm 24 / lg 32); raio do token; texto 13 px Inter |
| Hover | muda em ≤ 120 ms (0 ms com "Reduzir movimento"); cursor de mão em clicáveis; tooltip após ~500 ms quando houver |
| Ativo (pressionado) | `bg.active`; não "pula" de tamanho; ação dispara no soltar, e arrastar para fora cancela |
| Foco (teclado) | chega por Tab/⇧Tab na ordem visual; anel visível (ver C4); Enter/Espaço ativa; Esc fecha/cancela |
| Desativado | `text.disabled`; não reage a hover nem a clique; tooltip explica o motivo; não recebe foco |
| Erro | contorno/realce `danger` + `InlineError` com texto que diz o conserto; o erro some ao corrigir |

Também para todos: [M] texto longo (nome de 80 caracteres, acentos "ação, pôr, ü"), [M] nada é
cortado em 1×, 2× e janela mínima, [F] foto de cada estado na galeria.

### 2.2 Específico por componente

**Ações**
- `Button` primary/secondary/ghost/danger × sm/md/lg: texto `on.accent` no primary (C2); com ícone à esquerda; atalho à direita em `Kbd`; só 1 primary por área.
- `IconButton`: tooltip obrigatório (sem texto visível); área clicável ≥ 24 px mesmo com ícone de 14.
- `SplitButton` ("Gerar app ▾"): clique na parte principal ≠ clique na seta; menu abre por teclado (↓); o último alvo usado fica lembrado.
- `Segmented` (W/E/R): exatamente 1 ativo; W/E/R no teclado mudam o selecionado; setas ←/→ com foco.

**Campos**
- `TextInput`: placeholder em `muted` (C1); seleciona tudo ao focar por Tab; ⌘A/⌘C/⌘V/⌘Z dentro do campo **não** disparam ações do editor; Enter confirma e Esc desfaz.
- `SearchInput`: botão limpar só aparece com texto; Esc limpa e depois sai; busca sem acento acha "Câmera" digitando "camera".
- `NumberField`: arrastar muda o valor (⇧ = fino, ⌥ = grosso); digitar "1,5" e "1.5" dão 1.5; texto inválido mostra erro e volta ao valor anterior; aceita expressões? (decidir); limites min/max respeitados; um arrasto inteiro vira **1** passo de desfazer.
- `Vec3Field`: rótulos X/Y/Z com cor de eixo; Tab vai de X→Y→Z; colar "1, 2, 3" preenche os três (desejável).
- `Select`: abre com Espaço/↓; digitar letra pula para a opção; fecha com Esc sem mudar.
- `Checkbox` / `Switch`: Espaço alterna; rótulo clicável; estado misto (multi-seleção, fase 2).
- `Slider`: ←/→ mudam um passo; valor numérico visível; arrastar além do fim trava no limite.
- `ColorField`: aceita `#rrggbb` e `#rrggbbaa` (igual à validação do core); amostra com xadrez quando há alfa; cor inválida = erro.
- `AssetPicker`: lista só os arquivos do tipo certo; arquivo que sumiu do disco aparece em erro (`missing_file` do validador); limpar volta a "nenhum".

**Navegação**
- `ActivityBar`: item ativo com indicador; clicar de novo no ativo recolhe a barra (como ⌘B); `Badge` de contagem.
- `Tabs`: ponto de "não salvo"; × aparece no hover e na aba ativa; fechar aba suja pergunta (Salvar / Descartar / Cancelar); clique do meio fecha; muitas abas = rolagem, nunca sobrepostas.
- `Breadcrumb`: cada parte clicável; trunca no meio com "…".
- `TreeRow`: recuo de 12 px por nível; seta expande/recolhe (←/→ no teclado); renomear inline (F2/Enter, Esc cancela, nome repetido = erro); arrastar mostra linha de destino (antes/dentro/depois); não deixa soltar um objeto dentro do próprio filho (ciclo, `parent_cycle`).

**Estrutura**
- `PanelHeader`: título em `title`; ações aparecem sempre (não só no hover) se forem as únicas formas de acessar.
- `Section`: recolher lembra o estado por componente; menu (remover, resetar, copiar/colar).
- `Splitter`: cursor de redimensionar; limite mínimo/máximo; duplo clique volta ao padrão; tamanho salvo nas preferências.
- `Card`, `EmptyState`: estado vazio sempre com ação ("Criar objeto", "Abrir projeto").

**Sobreposição**
- `Menu`/`ContextMenu`: atalhos alinhados à direita **iguais** aos da §5; ↑/↓/Enter/Esc; desativados com motivo; não sai da tela perto da borda.
- `Tooltip`: não cobre o próprio controle; some ao clicar; mostra `Kbd`.
- `Dialog`: foco preso dentro; Esc = cancelar; Enter = ação principal; ação destrutiva **não** é o padrão do Enter.
- `CommandPalette`: ver tela §3.10.
- `Toast`: some sozinho (~4 s) exceto erro; pilha máxima de 3; não cobre o botão Jogar; ação "Desfazer" quando fizer sentido.

**Feedback**
- `Badge`, `Chip`/`Tag`, `Kbd`: contraste (texto `primary` ou `on.*`); "99+" acima de 99.
- `Spinner`, `ProgressBar`: some com "Reduzir movimento" → vira texto "Carregando…"; progresso indeterminado quando não há porcentagem.
- `StatusItem`: clique leva ao painel certo (⚠ 2 → Problemas).
- `InlineError`: texto diz o que houve e como resolver (voz §6).

---

## 3. Checklist por tela

### 3.1 Tela inicial
- [A][F] abre sem projeto; recentes em cartões; recente que sumiu do disco aparece desativado com "Remover da lista".
- [M] "Criar jogo": nome vazio e id de pacote inválido mostram erro com exemplo (`com.estudio.jogo`, mesma regra do `api::create`); pasta que já tem projeto = erro claro.
- [M] "Abrir projeto": pasta sem `forja.json` = erro claro; abrir arrastando a pasta para a janela (desejável).

### 3.2 Toolbar e status bar
- [A][F] nome do projeto, cena, desfazer/refazer (desativados quando não há o que desfazer), Jogar/Pausar/Parar, Gerar app, IA, preferências.
- [M] Jogar troca para Parar e o resto da edição fica bloqueado (hoje `edit` ignora no modo jogo: conferir aviso visível).
- [A] status bar: modo, cena, nº de objetos, ⚠ problemas, IA conectada/desconectada, fps. Para foto, o fps é escondido (ver §5).

### 3.3 Cena (viewport)
- [A][F] grade, gizmo de eixos com cores de eixo, gizmo de orientação; W/E/R trocam ferramenta.
- [M] clicar seleciona; clicar no vazio limpa; F foca a seleção; arrastar o gizmo gera **1** passo de desfazer.
- [M] objeto que a IA mudou pisca (flash de 2,5 s em `doc.rs`) e aparece no painel IA.

### 3.4 Hierarquia
- [A] criar, duplicar (⌘D copia filhos: já testado no selftest), excluir (⌫ leva os filhos), renomear (F2).
- [M] arrastar para mudar o pai e reordenar; desfazer volta a ordem; multi-seleção ⇧/⌘.
- [M] busca com destaque; mostrar/ocultar; menu de contexto com todos os itens e atalhos.
- [M] cena com 1.500 objetos: rolagem fluida (a meta de desempenho do runtime é 1.500 objetos).

### 3.5 Inspetor
- [A][F] objeto com todos os componentes (mesh, collider, rigidbody, script, light, camera, audio, particles, text, button, bar).
- [M] cada campo nos 6 estados; valor inválido mostra o erro do validador (`bad_scale`, `bad_color`, `missing_file`…) ao lado do campo, e não só no console.
- [M] remover componente, resetar, copiar/colar valores; desfazer de cada um.

### 3.6 Código
- [A][F] script aberto com realce; [A][F] script com erro mostra sublinhado na linha e a mensagem do Rhai com linha e coluna.
- [M] várias abas, ponto de não salvo, ⌘S salva só a aba ativa, fechar com alteração pergunta.
- [M] buscar/substituir, ir para linha, autocompletar com a API de `script.md`.
- [M] IA altera um script aberto **sem** alterações locais → recarrega sozinho; **com** alterações locais → não sobrescreve e avisa (hoje `doc.rs` só recarrega se `text == saved`: conferir o aviso).

### 3.7 Painel IA (⌘L)
- [A][F] status da conexão MCP; comandos prontos para copiar; linha do tempo das mudanças da IA.
- [A] "desfazer" de uma mudança da IA volta o disco (selftest atual, passo 7).
- [M] "ver" leva ao objeto/arquivo; IA desconectada = estado vazio com instrução.

### 3.8 Console e Problemas
- [A][F] cores por nível (`tint`: Info, IA, Ok, Aviso, Erro) com contraste do §1.
- [M] clicar num problema seleciona o objeto; filtro por nível; limite de 500 linhas não trava.

### 3.9 Build (aba do painel inferior)
- [M] escolher alvo, progresso, log ao vivo, "Abrir pasta", erro com conserto sugerido; cancelar build.
- [M] ambiente sem Android SDK/Xcode: checklist de diagnóstico, sem travar o editor.

### 3.10 Paleta de comandos (⌘K)
- [A][F] abre focada; busca aproximada ("jgr" acha "Jogar"); ↑/↓/Enter/Esc; mostra atalho de cada comando.
- [A] **todo** comando registrado aparece (comparar o registro central com a tabela §5: teste automático).
- [M] abre objeto, arquivo e cena; comando desativado aparece com motivo.

### 3.11 Preferências (⌘,) e lista de atalhos (⌘⇧/)
- [M] "Reduzir movimento" zera animações na hora; tamanhos de painel lembrados entre aberturas (fechar e abrir o app).
- [M] preferência corrompida no disco → volta ao padrão sem travar (hoje `recent.json` já segue isso; conferir o novo arquivo).
- [A][F] lista de atalhos mostra a tabela da §5 inteira.

### 3.12 Diálogos e toasts
- [F] confirmar exclusão, fechar aba suja, sair com alteração não salva (⌘Q).

---

## 4. Atalhos (§5)

Testar cada um em 4 contextos: **(a)** foco na cena, **(b)** foco num campo de texto, **(c)** aba
de código, **(d)** jogando. Marcar o resultado esperado:

| Ação | Atalho | (a) cena | (b) campo | (c) código | (d) jogando |
|---|---|---|---|---|---|
| Paleta | ⌘K | abre | abre | abre | abre |
| Jogar/parar | ⌘P | joga | joga | joga | para |
| Pausar | ⌘⇧P | — | — | — | pausa (**não** pode parar o jogo, ver R1) |
| Salvar | ⌘S | salva cena | salva | salva arquivo | ignorado |
| Desfazer/refazer | ⌘Z / ⇧⌘Z | cena | **texto do campo** | **texto do código** | ignorado |
| Duplicar / excluir | ⌘D / ⌫ | objeto | **não** exclui objeto | **não** | ignorado |
| Renomear | F2 / Enter | renomeia | — | — | — |
| Focar | F | foca | digita "f" | digita "f" | — |
| Mover/girar/escala | W/E/R | troca | digita | digita | — |
| Barra lateral/painel/IA | ⌘B / ⌘J / ⌘L | alterna | alterna | alterna | alterna |
| Fechar/próxima aba | ⌘W / ⌃Tab | aba | aba | aba | aba (**não** fecha a janela) |
| Buscar/substituir | ⌘F / ⌥⌘F | busca na hierarquia? (definir) | — | busca no arquivo | — |
| Preferências | ⌘, | abre | abre | abre | abre |
| Atalhos | ⌘⇧/ | abre | abre | abre | abre |

**Decidido (DESIGN_SYSTEM 1.1):** modificadores exatos, com ⇧/⌥ testados antes; ⌘⇧/ aceita
também `Key::Questionmark`; ⌘F fora do código foca a busca do painel ativo; ⌫ exclui sem
confirmar e mostra o toast "Excluído · Desfazer".

Testes extras:
- [A] **Ordem de checagem dos modificadores.** No egui, `consume_key(⌘, P)` também aceita ⌘⇧P, porque Shift e Alt que não estão no padrão são ignorados. O código atual já trata isso para ⌘Z/⇧⌘Z, testando o com Shift primeiro. O mesmo vale para ⌘P/⌘⇧P e ⌘F/⌥⌘F. Teste automático: mandar ⌘⇧P e conferir que o jogo **pausa e não para**.
- [M] **Teclado ABNT2:** ⌘⇧/ no ABNT2 é a tecla `;/` com Shift, que gera "?". Conferir que abre a lista; senão, aceitar `Key::Questionmark` também.
- [M] Atalho do sistema não pode ser engolido: ⌘Q, ⌘H, ⌘M, ⌘` (trocar janela).
- [M] Hoje ⌫ fora de campo exclui o objeto **sem confirmar**. Com desfazer, ok; conferir que gera toast com "Desfazer".
- [A] O texto do atalho nos menus, tooltips, paleta e lista vem da **mesma** fonte que o código que trata a tecla (evita "menu diz ⌘L, tecla é outra").

---

## 5. Roteiro automático com fotos: proposta para `FORJA_EDITOR_TEST`

### 5.1 Como está hoje (`main.rs:532-559`)
- 13 passos disparados por **tempo de relógio** (`steps = [3.0, 4.0, …]` segundos), 4 fotos (`1-cena`, `2-ia`, `3-jogando`, `4-fim`) e `TESTE OK` no fim.
- Edita o **projeto real** aberto (grava `scenes/main.scene.json`): se o teste cair no meio, o projeto fica alterado.
- Chama a CLI de forma síncrona dentro do `Update` (passo 5), o que congela o quadro.
- Problema conhecido: "desfazer a IA" falha em 1 de 6 execuções.
  - **Hipótese, ainda não confirmada:** antes do passo 7, uma edição silenciosa (`edit_quiet`) ou a leitura do disco a cada 330 ms deixa um `base` pendente. Aí `step(true)` primeiro faz commit desse `base` e desfaz ele, e não a mudança da IA.
  - Em qualquer caso, o horário fixo é frágil: depende da velocidade da máquina.

### 5.2 Proposta (aprovada pelo Rodrigo)

Decidido: fotos base em `/Users/thiago/OpenBot/Shared/forja/fotos-base`; comparação com o crate
`image` 0.25 (já no Cargo.lock) num binário/teste do `forja_editor`; sem CI por enquanto, roda
local com a Thaís. Começa depois que o F0 da Fernanda entrar na main.
1. **Passos por condição, não por relógio.** Trocar o vetor de tempos por uma lista de passos:
   `Do(ação)`, `Wait(condição, tempo_máximo)`, `Settle(n_quadros)`, `Shot(nome)`, `Check(condição, mensagem)`.
   Exemplo: "IA editou" → `Wait(|ed| tem "torre" && doc.base.is_none(), 5 s)` → `Do(desfazer)`.
   Estourou o tempo máximo = falha com mensagem clara, nunca espera infinita.
2. **Projeto descartável.** O roteiro copia `testes/basico` para uma pasta temporária e abre a cópia. O repositório nunca é alterado.
3. **Foto estável:**
   - janela fixa de 1440×900 e escala forçada (uma rodada em 1×, outra opcional em 2×);
   - fontes embutidas (o `theme.rs` atual lê `/System/Library/Fonts/SFNS.ttf`, o que muda a foto de máquina para máquina; o F0.2 já resolve);
   - "Reduzir movimento" ligado e cursor de texto sem piscar;
   - fps, relógio e tempos escondidos ou trocados por "--";
   - semente fixa e mouse estacionado fora da janela;
   - `Settle(3)` quadros antes de cada foto.
4. **Suítes por variável:** `FORJA_EDITOR_TEST=<pasta>` + `FORJA_EDITOR_SUITE=fluxo|telas|galeria|tudo` (padrão `tudo`).
   - `fluxo`: o roteiro atual (editar, desfazer, duplicar, IA, jogar), agora por condição.
   - `telas`: uma foto por tela e estado:
     `01-inicio`, `02-inicio-criar-erro`, `03-cena`, `04-cena-selecao`, `05-hierarquia-menu`, `06-hierarquia-renomear`, `07-inspetor-completo`, `08-inspetor-erro`, `09-codigo`, `10-codigo-erro`, `11-ia`, `12-console`, `13-problemas`, `14-build`, `15-preferencias`, `16-paleta`, `17-atalhos`, `18-dialogo-excluir`, `19-toast`, `20-jogando`, `21-paineis-recolhidos`, `22-janela-minima`.
   - `galeria`: `--galeria` com um parâmetro para **forçar o estado** (hover, foco, ativo, desativado, erro) sem depender do mouse. Uma foto por grupo da §3 do design system, por exemplo `g-acoes.png`, `g-campos.png`, `g-navegacao.png`, `g-estrutura.png`, `g-sobreposicao.png` e `g-feedback.png`. Cada foto é uma grade componente × estado.
   - Atalhos: passo que injeta as teclas da §4 por eventos de teclado e confere o efeito (inclui o caso ⌘⇧P).
   - No fim, `manifest.json` com nome, tela, tamanho e hash de cada foto, e `TESTE OK`.
5. **Comparar antes/depois** (Thaís, em cada PR visual):
   - Rodar a suíte na `main` para gerar a base e na branch do PR para gerar o resultado novo.
   - Comparação por pixel com tolerância: diferença de até 2 por canal é ignorada, e a foto falha se mais de 0,1% dos pixels mudar.
   - Gera `diff-<nome>.png` com as mudanças em magenta e um `RELATORIO.md` com a lista "igual / mudou / nova / sumiu", que vai no comentário do PR.
   - Ferramenta: um pequeno binário de teste no workspace usando o crate `image` (0.25, que **já está no Cargo.lock** via Bevy). Nenhuma dependência nova, mas confirmo com o Rodrigo antes.
   - Mudança visual intencional: o PR atualiza a base e o relatório mostra o antes e o depois.
6. **Onde guardar a base:** opção A, `tests/shots/` no git (cerca de 30 PNGs de 200 a 400 KB, uns 10 MB, que crescem a cada atualização); opção B, `/Users/thiago/OpenBot/Shared/forja/shots/<commit>/`, fora do git, regerada da `main`. Recomendo **B** enquanto o design mexe muito e **A** depois de estabilizar.
7. **Onde rodar:** local, **um de cada vez** (vários bots compilando ao mesmo tempo travam o Mac). No CI do GitHub, as fotos precisam de GPU/Metal no runner macOS, o que não está garantido. No começo, o CI roda só `fluxo` sem comparar fotos.

### 5.2.1 Como rodar (já implementado: `crates/forja_editor/src/selftest.rs`)

```sh
# 1. Compilar (o roteiro usa a CLI `forja` para simular a IA)
cargo build -p forja_cli -p forja_editor -p forja_player
# 2. Rodar (um editor com janela por vez); fotos e manifest.json vão para a pasta
FORJA_EDITOR_TEST=/tmp/fotos-novas target/debug/forja_editor testes/basico
#    FORJA_EDITOR_SUITE=fluxo,telas,build inclui gerar o APK (minutos)
# 3. Comparar com a base (sai 1 se alguma foto mudou ou sumiu)
cargo run -p forja_editor --example compara_fotos -- /Users/thiago/OpenBot/Shared/forja/fotos-base/<commit> /tmp/fotos-novas
#    relatório e diff-*.png (magenta = mudou) em /tmp/fotos-novas/comparacao
```

Fotos de hoje (12): `00-inicio`, `01-cena`, `02-ia`, `03-jogando`, `10-cena-sem-selecao`,
`11-cena-de-cima`, `12-jogo-parado`, `13-codigo`, `14-codigo-erro`, `15-problemas`, `16-ia`,
`17-build-ambiente` (+ `20/21-build-*` na suíte build). Em 4 rodadas seguidas, 10 saem idênticas
pixel a pixel; `02-ia`, `03-jogando` e `16-ia` variam por natureza e só geram aviso.
Mudança visual intencional: rodar, conferir o relatório e copiar as fotos para uma nova pasta
`fotos-base/<commit>`.

### 5.3 Fluxo completo (ponta a ponta) [M] depois [A]
Criar jogo → adicionar objeto → mudar cor no inspetor → escrever script → ver erro → corrigir →
Jogar → Parar → desfazer → Gerar APK. Tudo **sem terminal**, feito por alguém que não programa,
cronometrado. É o critério "Pronto quando" do `PLANO_UI.md`.

---

## 6. Critério para aprovar um PR visual
- [ ] `cargo check`, `cargo test`, `cargo clippy -- -D warnings`
- [ ] roteiro `fluxo` passa 5 vezes seguidas (mira no flake de 1/6)
- [ ] relatório de fotos sem mudança inesperada
- [ ] nenhum hex/tamanho fora de `ds::tokens` (busca por `Color32::from_rgb` e números soltos fora de `ds/`)
- [ ] nenhum emoji/símbolo solto como ícone (`⮪ ⮫ ⟲ ✨ ▶ ■`)
- [ ] checklist §2 dos componentes tocados
