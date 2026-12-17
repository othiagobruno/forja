# Auditoria visual e de uso do editor (Brasa 2.0)

16/12/2026. Dona: Yasmin (UI/UX do editor). Pedido do Rodrigo. Base: código da main em 528fdc7.

**Resumo:** a toolbar, a árvore, o inspetor, as abas de código e a galeria já estão no 2.0 e ficaram
bons. O que ainda deixa o editor com cara de antigo são as telas que **ninguém passou para o 2.0**
(tela inicial, painel de baixo, abas Cena/Jogo, janela da IA) e a **falta de componentes no `ds`**:
cada painel desenha a sua aba, a sua linha e o seu vazio, então nada combina.

## Fotos

Todas sem abrir janela, pelos testes de foto (`ds::foto`). A cena 3D precisa da placa de vídeo, então
nas fotos da janela inteira o centro mostra só um aviso; o resto é o editor de verdade.

```
FORJA_FOTOS=<pasta> cargo test -p forja_editor fotos   # todas
FORJA_FOTOS=<pasta> cargo test -p forja_editor fotos_da_janela   # só a janela inteira (novo)
```

Pasta: `/Users/thiago/OpenBot/Shared/forja/fotos-yasmin/auditoria/`

| Foto | O que mostra |
|---|---|
| `janela-00-inicio.png` | tela inicial |
| `janela-01-cena.png` | janela inteira, aba Cena, `player` selecionado, Atividade com 4 linhas |
| `janela-02-problemas.png` | aba Problemas vazia |
| `janela-03-ia.png` | janela da IA aberta (sem conexão) |
| `janela-04-codigo.png` | aba de código com dois scripts |
| `janela-05-jogando.png` | jogando |
| `janela-06-build.png` | aba Gerar app no painel de baixo |
| `toolbar-*.png`, `status-*.png` | barra de cima e barra de status nos 3 modos |
| `hierarquia.png`, `inspetor-*.png` | árvore e inspetor em 6 objetos |
| `caio-codigo.png`, `caio-ia.png`, `caio-arquivos.png` | Código, IA e Arquivos (Caio, 2.0) |
| `build-*.png`, `galeria.png` | painel Build e galeria do `ds` |

Antes do 2.0, para comparar: `/Users/thiago/OpenBot/Shared/forja/fotos-base/2026-12-16/auto/` (Thaís).

---

## 1. As 10 coisas que mais deixam o editor antigo ou confuso

Ordem: do que mais pesa para quem abre o editor pela primeira vez.

### 1. A tela inicial ainda é a 1.0
**Foto:** `janela-00-inicio.png`
**O que se vê:** "Forja" em azul de 44 px como se fosse logo, um cartão só com campo + "Criar…",
"Abrir um projeto…" solto embaixo, recentes com o caminho inteiro
(`~/Desktop/projetos/forja/crates/forja_editor/../../projects/ilha`). Metade de cima da tela vazia.
**Por que pesa:** é a primeira impressão. O resto do editor já está no 2.0 e a porta de entrada não.
Os textos novos (`inicio.cartao.*`, `inicio.recente.aberto_em`) já existem no catálogo e não são usados.

```
ANTES                                   DEPOIS
        Forja (azul, 44)                 ◆ Forja                       (logo 22, branco)
  Crie jogos de celular...               Crie jogos de celular junto com a sua IA
 ┌────────────────────────┐
 │ Novo jogo              │             ┌──────────┐ ┌──────────┐ ┌──────────┐
 │ [Meu Jogo     ][Criar…]│             │ ＋        │ │ 📂        │ │ ✦ (lilás) │
 │ [Abrir um projeto…]    │             │ Novo jogo│ │ Abrir    │ │ Conectar │
 │ Recentes               │             │ do zero  │ │ projeto  │ │ IA       │
 │ Ilha das Moedas        │             └──────────┘ └──────────┘ └──────────┘
 │ ~/Desktop/.../../ilha  │              (só o 1º com o acento azul)
 └────────────────────────┘             RECENTES
                                         Ilha das Moedas   ~/…/projects/ilha    há 2 horas
                                         Carro             ~/Jogos/carro         ontem
```
**Proposta:** 3 cartões (UX_FLUXOS §2), recentes em lista de 32 px com nome, pasta encurtada no meio
(`~/…/projects/ilha`) em `text.muted` e tempo relativo à direita, mono. O campo do nome sai do cartão:
"Novo jogo" abre um diálogo pequeno com nome + prévia da pasta (`inicio.novo.previa`).
**Quem:** Yasmin (`welcome.rs`, é só visual; fluxo igual ao de hoje, combinado com a Lara).

### 2. Duas abas diferentes na mesma faixa
**Fotos:** `janela-04-codigo.png`, `janela-06-build.png`
**O que se vê:** "Cena" e "Jogo" são pílulas com fundo azul claro (`selectable_label` do egui); os
scripts ao lado são abas planas com linha azul no topo. Alturas diferentes: o texto de "Cena" fica
7 px acima do de "coin.rhai". À direita, um botão de texto "Salvar" que o ⌘S e o ponto na aba já cobrem.
**Por que pesa:** a faixa de abas é o que o olho mais lê na janela. Dois estilos lado a lado parecem
dois apps colados.
```
ANTES  ( Cena ) Jogo  player.rhai │ coin.rhai │                       [Salvar]
DEPOIS ▔▔▔▔▔▔
       ⬚ Cena │ ▷ Jogo │ </> player.rhai • │ </> coin.rhai ×  │
       (abas planas de 32 px, ícone 14, ativa com fundo bg.app e linha azul de 2 px)
```
**Proposta:** um `ds::Tab` só (o desenho do `code::tab_strip` sobe para o `ds`), usado por Cena, Jogo,
scripts e pelo painel de baixo. Faixa de 32 px exatos, sem a margem de 5 px. "Salvar" sai.
**Quem:** Yasmin faz o `ds::Tab`; Fernanda troca em `toolbar::tabs` e o Caio em `code::tab_strip`.

### 3. Mover, Girar e Escala parecem abas
**Foto:** `janela-01-cena.png` (canto direito da faixa de abas)
**O que se vê:** três palavras na faixa de abas, a ativa como pílula azul igual à aba "Cena".
**Por que pesa:** ferramenta de cena longe da cena, com cara de aba. No Unity 6 e em qualquer editor
atual elas flutuam dentro da cena. O `ds::Segmented` com ícone e atalho já existe na galeria e não é usado.
```
DEPOIS   ┌ cena ──────────────────────────────────────────┐
         │ [✥ ⟳ ⤢]  [Local ▾] [⌗ encaixe]       eixos XYZ │
         │                                                │
```
**Proposta:** `Segmented` só de ícones (dica com nome e atalho W/E/R) flutuando no canto superior
esquerdo da cena, em pílula `bg.elevated` 90%; ao lado, local/global e encaixe. Some quando joga.
**Quem:** André (sobreposição da cena), com o `Segmented` do `ds`.

### 4. Painel da esquerda: pílulas, scripts em dois lugares e largura que pula
**Fotos:** `janela-01-cena.png`, `hierarquia.png`, `caio-arquivos.png`
**O que se vê:** "Hierarquia | Arquivos" como pílulas no topo (provisório até a activity bar). Embaixo
da árvore, outra lista **SCRIPTS** que repete o que já está em Arquivos. O painel muda de largura ao
trocar de pílula (Thaís M7).
**Por que pesa:** duas portas para os scripts confundem ("qual eu uso?"), e a árvore perde 1/4 da altura.
```
DEPOIS
┌──┬──────────────┐
│⋮⋮│ OBJETOS    ＋ │   activity bar de 44 px: Objetos, Arquivos, Buscar
│▢ │ [⌕ Buscar  ] │   ícone 18, ativo com barra azul de 2 px à esquerda
│⌕ │ ▸ camera     │   árvore com a altura toda
│  │ ▾ player     │
└──┴──────────────┘
```
**Proposta:** activity bar (BRASA_2 §2.5), largura do painel fixa ao trocar, e a lista SCRIPTS sai da
hierarquia (fica só em Arquivos; o script do objeto abre pelo inspetor).
**Quem:** Fernanda (casca). Yasmin faz o `ds::ActivityBar`. Lara revisa a saída da lista SCRIPTS.

### 5. A IA é uma janela solta que cobre o inspetor
**Foto:** `janela-03-ia.png`
**O que se vê:** janela flutuante por cima da cena **e** do inspetor, título "IA" centralizado com ×
(cara de diálogo antigo). Os comandos de conexão mostram o caminho do binário de compilação
(`/Users/.../target/debug/build/forja_editor/910d806.../out/forja`) em 6 linhas. Passos 1, 2, 3 em cima
e o "4." lá embaixo. Ícones de copiar à esquerda das ideias, longe do texto que copiam.
**Por que pesa:** é a função que mais vende o Forja e parece um aviso técnico. Caminho de build assusta
quem não programa.
```
DEPOIS (coluna da direita, ⌘L)
 Inspetor │ ✦ IA  ▔▔▔▔                     abas planas no topo da coluna
 ● Aguardando a IA
 1 Escolha   [Claude Code ▾]
 2 Copie     [ forja mcp …/ilha   ⧉ Copiar ]  1 linha, cortada no meio
 3 Cole no terminal e peça algo
 O QUE A IA MUDOU …
```
**Proposta:** a IA vira aba da coluna da direita, ao lado do Inspetor (mesma largura, nada coberto).
Passos numerados num bloco só; um seletor Claude Code/Codex em vez de dois blocos; comando em 1 linha
com o meio cortado e "Copiar" à direita. Na linha do tempo, "Ver" e "Desfazer" como botões ghost `sm`
na mesma linha do texto (hoje ficam numa segunda linha, longe: `caio-ia.png`).
**Quem:** Fernanda (coluna com abas, ⌘L), Caio (conteúdo), Yasmin (desenho e `ds::Tab`).

### 6. O painel de baixo ainda é o da 1.0
**Fotos:** `janela-01-cena.png`, `janela-02-problemas.png`
**O que se vê:** abas pílula ("Atividade", "Problemas (0)", "Gerar app"); a aba se chama "Gerar app",
igual ao menu da barra de cima; cada linha do log pintada inteira de uma cor e o erro sublinhado de
ponta a ponta; sem ícone, sem hora, sem filtro; "Nenhum problema nesta cena" em verde solto; "Limpar"
como botão preenchido. Textos fixos no código, fora do catálogo (`console.titulo` diz "Console").
**Por que pesa:** quatro cores fortes empilhadas viram arco-íris; não dá para bater o olho e achar o erro.
```
ANTES                                        DEPOIS
(Atividade) Problemas (0) Gerar app  [Limpar] Console  Problemas ②  Build        Tudo·Avisos·Erros  ⌫
Projeto aberto: Ilha das Moedas (branco)      ⓘ  Projeto aberto: Ilha das Moedas            12:04
IA: criou moeda              (azul)           ✦  criou moeda                      IA        12:05
A câmera não segue ninguém   (amarelo)        ⚠  A câmera não segue ninguém                 12:05
scripts/player.rhai:10: ...  (vermelho sub.)  ⊗  função set_postion não existe  player.rhai:10 ↗
```
**Proposta:** abas planas (`ds::Tab`) com `Badge` de contagem; linha de 22 px com ícone de 14 na cor
do nível, texto em `text.primary`, origem e hora em `text.muted` mono, link do script só no trecho
`player.rhai:10`. Filtros Tudo/Avisos/Erros (`console.filtro.*`). Vazio com `ds::EmptyState`
(ícone, "Nenhum problema nesta cena", texto secundário). "Limpar" vira ícone. Aba "Gerar app" passa a
"Build" (texto com a Lara).
**Quem:** Yasmin (`console.rs`, visual) com `ds::EmptyState`; Lara para os textos.

### 7. "Gerar app" não parece botão e faltam as Preferências
**Foto:** `toolbar-editando.png`
**O que se vê:** "Gerar app" é texto branco puro, sem ícone e sem seta de menu: parece rótulo. Não há ⚙.
O resto da barra está bom (trilha, desfazer, grupo central).
**Proposta:** `⬆ Gerar app ▾` ghost com ícone e seta; `⚙` (Preferências, ⌘,) no fim; 8 px entre IA e ⚙.
```
[● ● ●] Ilha das Moedas / main  ↶ ↷        [▷ ❚❚ ▢]        ⬆ Gerar app ▾   ✦ IA   ⚙
```
**Quem:** Yasmin (`toolbar.rs`, só visual, combinado com a Fernanda). O ⚙ abre a tela de preferências
quando ela existir (F2, Fernanda); até lá não entra.

### 8. Inspetor: o objeto não tem "cabeçalho" e os números não seguem o padrão
**Fotos:** `inspetor-player.png`, `inspetor-camera.png`
**O que se vê:** o nome do objeto é um campo cinza igual aos outros (nada diz "você está editando o
player"); "Etiquetas" é texto livre; números com ponto e casas diferentes (`0.0` na posição, `1.00` na
escala) quando o catálogo pede vírgula; valores de 0 a 1 (Metálico, Aspereza) como número puro, sem
barra; em Colisão, chaves "Forma" e "Tamanho" que parecem liga/desliga mas querem dizer "usar valor
próprio".
**Proposta:**
```
 ▢ player                       ● ativo     ícone do tipo + nome 15 semibold (clique edita)
 [player] [herói] ＋                         etiquetas como chips
 ── TRANSFORMAÇÃO ────────────────────
 Posição   X 0,00   Y 1,20   Z 2,00          sempre 2 casas, vírgula, mono
 Metálico  ━━━━○─────────  0,00              Slider para 0 a 1, valor à direita
 Forma     Automática ▾                      no lugar da chave "usar próprio"
```
**Quem:** Yasmin faz `ds::Slider`, `ds::Chip` editável e o formato de número (`ds::fields::num`);
Dev Senior/Fernanda trocam no `inspector.rs`. Lara decide o texto de "Automática".

### 9. Barra de status pela metade
**Fotos:** `status-editando.png`, `status-jogando.png`
**O que se vê:** à esquerda, modo e cena; à direita, nada (só FPS jogando). Falta o estado da IA
(`status.ia_*` já está no catálogo) e um "tudo certo" quando não há problema.
**Proposta:** à direita: `⊗ 2  ⚠ 1` clicável (ou `✓` muted quando zero), `✦ IA conectada` (lilás com
ponto verde, clicável abre a IA), FPS jogando. Altura e fonte como estão.
**Quem:** Fernanda (`status.rs`) com o estado da IA do Caio; Yasmin revisa a foto.

### 10. Faltam os componentes de resposta: aviso, vazio, carregando, dica
**Fotos:** `janela-02-problemas.png`, `janela-06-build.png` ("Conferindo…" com um traço girando),
`caio-arquivos.png`
**O que se vê:** não existe aviso flutuante (toast) em lugar nenhum: salvar, APK pronto e "a IA mudou
algo" só aparecem no console. Cada painel faz o seu vazio e o seu "carregando" de um jeito. As dicas
(tooltip) são as do egui, sem a tecla do atalho desenhada.
**Por que pesa:** o princípio 5 do design system ("nunca um clique sem resposta") não se cumpre: a
pessoa salva e nada visível acontece.
**Proposta:** no `ds`: `Toast` (canto inferior direito, 4 s, erro fica, com "Desfazer"), `EmptyState`,
`Spinner` (só anima enquanto aparece, regra LEVE) e `Tooltip` com `Kbd`. Depois cada painel troca o seu.
**Quem:** Yasmin (`ds`); Fernanda liga o Toast nos eventos (salvar, build, IA).

---

## 2. O que falta no Brasa 2.0 para ficar no nível do Cursor e do Unity 6

| Tema | Hoje | Cursor / Unity 6 | O que fazer |
|---|---|---|---|
| **Densidade** | árvore 24 px ✓, inspetor 28 px ✓; painel de baixo com linha de 31 px e margem de 8 | linhas de 22 a 24, margens de 6 a 8 | console e listas em 22 px; margem lateral dos painéis 8 → 6 nas listas |
| **Hierarquia de texto** | quase tudo em 13 regular; o título 15 semibold não aparece em painel nenhum | 3 níveis claros: título do que está aberto, seção, conteúdo | nome do objeto no inspetor e título da aba IA em 15 semibold; seções em 11 caixa alta (✓ já); conteúdo 13; meta (hora, caminho) 11 muted |
| **Ícones** | Phosphor regular 14 ✓; tamanhos soltos (10, 11, 16) em vários painéis; árvore com o mesmo cubo em 30 objetos | um tamanho por lugar; ícone diz o tipo | tokens `ICON_SM 12` / `ICON 14` / `ICON_BAR 18`; ícone por componente principal (forma, luz, partícula, câmera, texto, botão, som) |
| **Estados** | `ds` tem os 6 estados nos botões e campos ✓; mas 12 lugares ainda usam `selectable_label` do egui (abas, pílulas, filtros) e não seguem os estados | todo controle com hover, foco e ativo iguais | tudo que é "escolher um" vira `ds::Tab` ou `ds::Segmented` |
| **Espaços** | múltiplos de 4 ✓ no `ds`; 18 tamanhos soltos nos painéis (`welcome` 7, `inspector` 6, `build` 4) | grade de 4/8 em tudo | só `tokens::space`; a revisão de foto pega |
| **Componentes** | no `ds`: Button, IconButton, Segmented, TextField, Switch, Kbd, Badge, Chip, section, transport | — | faltam: **Tab/Tabs, ActivityBar, PanelHeader, EmptyState, Toast, Tooltip+Kbd, Spinner, ProgressBar, Slider, Select, ColorField, NumberField com unidade, TreeRow, Menu com atalho**. Hoje `files.rs`, `hierarchy.rs` e `code.rs` têm cada um a sua linha e a sua aba |
| **Código** | realce ✓, abas ✓; erro sublinhado em laranja (cor de aviso); sem linha atual destacada; sem marca de erro na margem | linha atual com fundo leve, ponto vermelho na margem | sublinhado `danger` para erro e `warning` para aviso; fundo `bg.hover` na linha do cursor; ponto na margem (Caio) |
| **Movimento** | hover sem transição; janela da IA abre com fade | 120 ms no hover, 160 ms ao abrir | só onde há mudança, e para no fim (LEVE) |
| **Legado** | `theme.rs` ainda exporta `ACCENT`, `PANEL`, `DIM`… usados em `welcome`, `console` e `hierarchy` | — | trocar pelos `tokens` e apagar os nomes antigos |

---

## 3. Inspetores e estilos dos efeitos (luz, câmera, animação, partículas)

Padrão proposto para Júlio, Renan, Heitor e Sabrina, **a combinar com a Fernanda** (dona do inspetor).
Vale para todo componente novo de `EFEITOS.md`.

```
 ⌄ ✸ PARTÍCULAS                     [Estilo ▾]  ⋯     cabeçalho: ícone + nome + estilos + menu
 Estilo      Fogo ▾                                   1ª linha: o estilo (preset), insp.estilo.*
 Quantidade  ━━━━━━○──────  120                       Slider com valor mono à direita
 Duração     [ 1,5      s ]                           número com unidade muted dentro do campo
 Cor         [■] #ff7a3d  →  [■] #3a1a0a              ColorField; gradiente = 2 cores
 Curva       [╭─ Suave ▾]                             Select com miniatura parada da curva
 › Avançado                                           o resto recolhido
 Custo: 0,4 ms por quadro                             rodapé caption muted (insp.custo)
 ⚠ Pesado para o celular. Use Qualidade baixa.        só quando passa do limite
```

Regras:
1. **Estilo primeiro.** Quem não programa escolhe "Fogo", "Pôr do sol", "Tremida leve" e ajusta 2 ou 3
   campos. Aplicar estilo é uma ação só no desfazer.
2. **No máximo 6 campos à vista**; o resto em "Avançado".
3. **Nada se mexe no editor parado** (LEVE): miniaturas de curva e cor são desenhos parados; a prévia ao
   vivo só com "Prévia dos efeitos" ligada na barra da cena (começa desligada, `cena.previa`).
4. **Sem cor nova.** Ícones em `icon.default`; azul só em seleção e foco; lilás só para o que a IA fez.
5. **Linha do tempo** (Heitor): aba "Linha do tempo" no painel de baixo, linhas de 24 px, régua com
   vírgula (`timeline.tempo`), chave como losango 8 px, azul quando selecionada.
6. Componentes do `ds` que isso pede: `Slider`, `NumberField` com unidade, `Select`, `ColorField`,
   `CurveField` (miniatura parada), `PresetMenu`. Faço no `ds` antes, para ninguém desenhar o seu.

---

## 4. Ordem de ataque

| # | O quê | Quem | Tipo |
|---|---|---|---|
| 1 | `ds::Tab`, `ds::EmptyState`, `ds::PanelHeader`, tokens de ícone, galeria e fotos | **Yasmin** | só visual |
| 2 | Painel de baixo no 2.0 (item 6) | **Yasmin** | só visual (textos: Lara) |
| 3 | Tela inicial no 2.0 (item 1) | **Yasmin** | visual; fluxo de criar com a Lara |
| 4 | `ds::Slider`, `NumberField` com unidade, `Select`, `ColorField`, formato de número com vírgula | **Yasmin** | só visual; pede antes de tudo dos efeitos |
| 5 | Toolbar: Gerar app com ícone e seta (item 7) | **Yasmin** | só visual |
| 6 | Abas Cena/Jogo com `ds::Tab`, sem "Salvar" (item 2) | **Fernanda** (Caio no `tab_strip`) | casca |
| 7 | Activity bar e fim da lista SCRIPTS (item 4) | **Fernanda** | casca e fluxo |
| 8 | IA como aba da coluna da direita (item 5) | **Fernanda** + Caio | casca e fluxo |
| 9 | `ds::Toast`, `Tooltip`, `Spinner` (item 10) e ligar nos eventos | **Yasmin** (ds) + **Fernanda** (eventos) | misto |
| 10 | Cabeçalho do objeto, chips, sliders no inspetor (item 8) | **Fernanda**/Dev Senior | inspetor |
| 11 | Status com IA e problemas (item 9) | **Fernanda** + Caio | casca |
| 12 | Ferramentas flutuando na cena (item 3) | **André** | sobreposição |
| 13 | Código: linha atual, erro em vermelho, ponto na margem | **Caio** | código |

Regra para todos: cada troca vem com a foto de antes e depois pelos testes de foto, e nada que anime
fica redesenhando com o editor parado.
