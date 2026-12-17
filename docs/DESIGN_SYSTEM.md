# Brasa: design system do Forja (editor desktop)

Versão 1.1, 16/12/2026 (contraste revisado com a Thaís). Dono: Rodrigo (CTO). Implementação: Fernanda (Editor & UX).

Referência de estilo: a sobriedade de editores modernos como o Cursor (fundo quase preto,
bordas discretas, densidade alta, um único acento, IA em painel lateral). **Só a linguagem
visual.** Nada de logo, ícones, nomes, textos ou arquivos do Cursor. Marca, cores de acento,
ícone e nome são do Forja.

## 1. Princípios

1. **O jogo é o protagonista.** O editor é neutro (cinzas); cor só onde há significado
   (acento, estado, eixo, erro).
2. **Denso, mas respirando.** Controles de 28 px, texto de 13 px, espaçamento em múltiplos de 4.
3. **Um acento só.** Laranja Brasa para ação principal, foco e seleção. Nunca para decorar.
4. **Teclado primeiro.** Toda ação tem lugar na paleta de comandos (⌘K) e, se frequente, atalho.
5. **Feedback imediato.** Hover em 120 ms, toasts para resultado, nunca um clique sem resposta.
6. **Simples para quem não é programador.** Textos em português claro, sem jargão.

## 2. Tokens

Todos os valores vivem em um único lugar: `crates/forja_editor/src/ds/tokens.rs`.
Nenhuma tela usa cor, tamanho ou raio "solto": sempre um token. O clippy não pega isso; a revisão pega.

### 2.1 Cores (tema escuro, padrão)

| Token | Hex | Uso |
|---|---|---|
| `bg.app` | `#0E0F11` | fundo da janela, área central vazia |
| `bg.sidebar` | `#131417` | activity bar e barras laterais |
| `bg.panel` | `#17181B` | painéis (inspetor, console, abas) |
| `bg.elevated` | `#1D1F23` | menus, popovers, paleta, diálogos |
| `bg.input` | `#1A1B1F` | campos de texto e número |
| `bg.hover` | branco 4% | linha/botão com mouse em cima |
| `bg.active` | branco 7% | pressionado, aba ativa |
| `bg.selected` | acento 14% | item selecionado (árvore, lista) |
| `border.subtle` | `#232529` | divisórias entre painéis |
| `border.default` | `#2C2F35` | contorno de cartões (decorativo) |
| `border.input` | `#666970` | contorno de campos e controles (3:1, WCAG 1.4.11) |
| `border.strong` | `#82858D` | campo com hover (mais claro que `border.input`) |
| `text.primary` | `#E6E7EA` | texto principal |
| `text.secondary` | `#A1A4AB` | rótulos, descrições |
| `text.muted` | `#82868F` | dicas, placeholders, números de linha |
| `text.disabled` | `#4A4D54` | desativado |
| `accent` | `#FF7A3D` | Brasa: ação principal, foco, seleção |
| `accent.hover` | `#FF8F5C` | |
| `accent.muted` | acento 16% | fundo de chips e seleção |
| `on.accent` | `#140A04` | texto sobre o acento |
| `on.danger / on.success / on.info` | `#140A04` | texto sobre botão de estado (texto claro não passa AA) |
| `focus.ring` | acento 100%, 2 px, afastado 2 px do controle | contorno de foco por teclado (visível também no botão primário e na seleção) |
| `success` | `#3FB97A` | ok, jogar |
| `warning` | `#E5A84B` | avisos |
| `danger` | `#EF5B5B` | erro, parar, excluir |
| `info` | `#5B9BFF` | informação, links |
| `ai` | `#A78BFA` | tudo que a IA fez ou mostra |
| `axis.x / y / z` | `#EF5B5B / #3FB97A / #5B9BFF` | gizmos e campos de vetor |

Contraste mínimo: todo texto com AA (4.5:1) sobre o fundo onde aparece; controles e foco com 3:1.
Tabela calculada em `PLANO_TESTES_UI.md` §1 (Thaís).

Sintaxe (Rhai): palavra-chave `#C792EA`, função `#82AAFF`, texto `#C3E88D`, número `#F78C6C`,
comentário `#7A818E` (itálico), tipo/const `#FFCB6B`, operador `text.secondary`.

Tema claro: fase 2. Os tokens já nascem com nome semântico para permitir isso.

### 2.2 Tipografia

Fontes embutidas no binário (`include_bytes!`), licença OFL: **Inter** (interface) e
**JetBrains Mono** (código e números). Nada lido de `/System/Library` (quebra fora do Mac).

| Token | Tamanho | Peso | Uso |
|---|---|---|---|
| `caption` | 11 | regular | dicas, status bar, badges |
| `small` | 12 | regular | rótulos de campo, abas |
| `body` | 13 | regular | padrão |
| `body.strong` | 13 | semibold | títulos de seção |
| `title` | 15 | semibold | título de painel/diálogo |
| `heading` | 20 | semibold | tela inicial |
| `display` | 32 | bold | logo/boas-vindas |
| `mono` | 12.5 | regular | código, console, valores |

### 2.3 Espaço, raio, tamanhos

- Espaço (px): `2 4 6 8 12 16 20 24 32`.
- Raio: `xs 4` (chips), `sm 6` (botões, campos), `md 8` (cartões, menus), `lg 12` (diálogos), `full` (pílulas).
- Altura de controle: `sm 24`, `md 28` (padrão), `lg 32`.
- Ícones: 14 px dentro de controles, 16 px na activity bar e toolbar.
- Layout fixo: toolbar 40, barra de abas 34, status bar 24, activity bar 44 de largura,
  linha de árvore/lista 26.

### 2.4 Elevação e movimento

- `shadow.popover`: y 8, blur 24, preto 40%. `shadow.dialog`: y 16, blur 48, preto 50%.
- Movimento: hover 120 ms, abrir painel/menu 160 ms, ease-out. Preferência "Reduzir movimento" zera tudo.

### 2.5 Ícones

Um único conjunto de ícones em fonte (sugestão: Phosphor via crate `egui-phosphor`, licença MIT;
Fernanda confirma compatibilidade com a versão do egui do `bevy_egui 0.43`). Proibido emoji e
símbolos Unicode soltos (hoje: `⮪ ⮫ ⟲ ✨ ▶ ■`).

## 3. Componentes

Módulo `crates/forja_editor/src/ds/`. Cada componente é uma função ou struct com builder,
sem estado global, e aparece na **galeria** (`forja-editor --galeria`).

| Grupo | Componentes |
|---|---|
| Ações | `Button` (primary, secondary, ghost, danger; sm/md/lg; com ícone e atalho), `IconButton`, `SplitButton`, `Segmented` (ferramentas W/E/R) |
| Campos | `TextInput`, `SearchInput` (ícone + limpar), `NumberField` (arrastar para mudar), `Vec3Field` (rótulos X/Y/Z com cor de eixo), `Select`, `Checkbox`, `Switch`, `Slider`, `ColorField` (amostra + seletor), `AssetPicker` |
| Navegação | `ActivityBar`, `Tabs` (editor, com sujo e fechar), `Breadcrumb`, `TreeRow` (recuo, seta, ícone, renomear inline, arrastar) |
| Estrutura | `PanelHeader` (título + ações), `Section` (recolhível, com ícone e menu), `Splitter`, `Card`, `EmptyState` (ícone, texto, ação) |
| Sobreposição | `Menu` / `ContextMenu` (com atalhos à direita), `Tooltip` (texto + `Kbd`), `Dialog`, `CommandPalette`, `Toast` |
| Feedback | `Badge` (contagem), `Chip`/`Tag`, `Kbd`, `Spinner`, `ProgressBar`, `StatusItem`, `InlineError` |

Estados obrigatórios para todo controle: normal, hover, ativo, foco (teclado), desativado, erro.

## 4. Layout da janela

```
┌────────────────────────────────────────────────────────────────────────────┐
│ ◆ Meu Jogo ▾ Cena: main ▾  ↶ ↷        ▶ Jogar  ⏸  ■        Gerar app ▾  IA  ⚙ │ toolbar 40
├──┬──────────────┬───────────────────────────────────────┬─────────────────┤
│▣ │ HIERARQUIA   │ Cena │ Jogo │ player.rhai •  ×        │ Inspetor │ IA   │ abas 34
│⌕ │ ▸ player     │                                       │                 │
│▤ │   camera     │        viewport / jogo / código       │  seções         │
│⚙ │ ARQUIVOS     │                                       │  recolhíveis    │
│  │ ▸ scripts    │───────────────────────────────────────│                 │
│  │              │ Console │ Problemas 2 │ Build         │                 │
├──┴──────────────┴───────────────────────────────────────┴─────────────────┤
│ ● Editando  main · 24 objetos   ⚠ 2         IA conectada   60 fps   Forja │ status 24
└────────────────────────────────────────────────────────────────────────────┘
```

Activity bar: Hierarquia, Arquivos, Buscar, (fase 2: Assets). Barras laterais e painel inferior
recolhem (⌘B, ⌘J) e lembram o tamanho entre aberturas (salvo nas preferências do usuário).

## 5. Atalhos

| Ação | Atalho |
|---|---|
| Paleta de comandos (inclui abrir arquivo, objeto, cena) | ⌘K |
| Jogar / parar (mantém fluxo do Unity) | ⌘P |
| Pausar | ⌘⇧P |
| Salvar | ⌘S |
| Desfazer / refazer | ⌘Z / ⇧⌘Z |
| Duplicar / excluir | ⌘D / ⌫ |
| Renomear | F2 ou Enter |
| Focar seleção na cena | F |
| Mover / girar / escala | W / E / R |
| Barra lateral / painel inferior / painel IA | ⌘B / ⌘J / ⌘L |
| Fechar aba / próxima aba | ⌘W / ⌃Tab |
| Buscar no arquivo / substituir | ⌘F / ⌥⌘F |
| Preferências | ⌘, |
| Lista de atalhos | ⌘⇧/ (no ABNT2 vira ⌘?; aceitar os dois) |
| Buscar fora do código (foca a busca do painel ativo) | ⌘F |

Regras de atalho: conferir modificadores exatos (o egui aceita ⌘⇧P como ⌘P); combinações com
⇧/⌥ são testadas antes das simples. ⌫ exclui sem confirmar e mostra toast "Excluído · Desfazer".

## 6. Textos (voz)

Português do Brasil, frases curtas, verbo no começo ("Criar jogo", "Abrir projeto").
Erro diz o que houve e como resolver. Sem "Ops!", sem culpa no usuário. Lara revisa todos.
Catálogo: `TEXTOS.md`, implementado em `ds/textos.rs` (sem crate nova). Problemas do motor são
traduzidos no editor pela chave `code` do problema; o texto que a IA recebe não muda.

## 7. DX (para quem programa o editor)

- `ds::tokens` e `ds::*` são a única porta de cor/tamanho/componente.
- Galeria: `cargo run -p forja_editor -- --galeria` mostra todos os componentes e estados.
- Fotos de regressão: o roteiro `FORJA_EDITOR_TEST` tira fotos das telas principais e da galeria;
  Thaís compara antes/depois em cada PR visual.
- `main.rs` vira só montagem do app; cada painel em `src/panels/<nome>.rs`.
- Checagem antes do merge: `cargo check`, `cargo test`, `cargo clippy -- -D warnings`, roteiro de fotos.
