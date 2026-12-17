# Desenho da fase 2: pincel de blocos (25) e galeria de partículas (26)

17/12/2026. Dona do desenho: Yasmin. Código: Fernanda (25) e Sabrina (26). Textos finais PT/EN: Lara (item 35);
as chaves novas abaixo são proposta. Tokens do Brasa 2.0 (`ds/tokens.rs`). O destaque é **azul** (`ACCENT`
#2F6FEB); laranja foi descartado.

Regras que valem para as duas peças:
- **LEVE:** nada anima. Contorno, quadrado sob o mouse e miniaturas só mudam quando o mouse mexe ou a pessoa clica.
  Imagem de miniatura ou de bloco é lida quando aparece e sai da memória no quadro seguinte ao que some
  (`ds::miniaturas`; cada galeria nova entra em `GRUPOS`).
- Estados de todo controle: normal, hover, escolhido, foco de teclado (`FOCUS_RING` 2 px) e desativado.
- Nenhum nome de jogo em texto, ícone ou exemplo.

---

## 25. Pincel do mapa de blocos

Aparece com **um** objeto que tem `tilemap` selecionado, na aba Cena, com o jogo parado. Some ao jogar, ao
trocar de aba ou ao selecionar outro objeto.

### Painel flutuante "Blocos"

```
 aba Cena                                                   12 ┐
┌───────────────────────────────────────────────┬──────────────────────────┐
│                                               │ ▦ Blocos          Esc  ⌄ │ cabeçalho 32
│                                               ├──────────────────────────┤
│                                               │ [✎][⌫][◍]   ▣ Bloco 3    │ ferramentas 28
│        ┌ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┐              │ ┌──┬──┬──┬──┐           │
│        │ ▒▒▒▒▒▒   ┏━━┓          │              │ │▒▒│▓▓│░░│██│           │ paleta
│        │ ▒▒▒▒▒▒   ┃▓▓┃ ← mouse  │              │ ├──┼──┼──┼──┤  (blocos  │
│        │ ██████████┗━━┛██████  │              │ │  │╳╳│  │  │   da      │
│        └ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┘              │ └──┴──┴──┘──┘   imagem)  │
│                                               │ ☑ Bloqueia passagem      │ 24
│                                               │ Escolha um bloco e arraste│ dica
│ coluna 12, linha 4                            │ na cena para pintar. ... │
└───────────────────────────────────────────────┴──────────────────────────┘
```

| Parte | Medida e token |
|---|---|
| Lugar | lado direito da aba Cena, 12 pt da borda direita e **104 pt do topo**, abaixo da bússola dos eixos (não cobre a bússola nem o W/E/R). Altura máxima = altura da cena − 104 − 12; quando falta espaço, a paleta encolhe e rola primeiro |
| Caixa | largura fixa **232**; fundo `BG_ELEVATED`, borda 1 px `BORDER_DEFAULT`, raio `md` 8, sombra `shadow.popover`; preenchimento 12 |
| Pincel ligado | borda vira 1 px `ACCENT`, e o cabeçalho mostra `Kbd` "Esc" em `TEXT_MUTED` (é o jeito de sair) |
| Cabeçalho | 32 de alto: ícone `GRID_FOUR` 14 em `ICON`, "Blocos" (`pincel.titulo`) 12 semibold `TEXT_PRIMARY`; à direita, botão ícone `CARET_DOWN` que recolhe o painel até só o cabeçalho (lembra na sessão) |
| Ferramentas | `Segmented` compacto **só com ícones** (igual ao W/E/R da barra), 28 × 28 cada: `PAINT_BRUSH` Pintar (B), `ERASER` Apagar (D), `PAINT_BUCKET` Preencher (G). Dica de cada um: "Pintar (B)". Pincel desligado = nenhum escolhido |
| Bloco atual | à direita das ferramentas: o bloco em 20 × 20 (raio 4) + "Bloco 3" 12 `TEXT_SECONDARY` |
| Paleta | a imagem cortada em colunas × linhas. Lado do bloco = `clamp(floor((208 − 2 × (colunas − 1)) / colunas), 20, 40)`; espaço 2. Fundo xadrez 8 px (`BG_INPUT`/`BG_CONTROL`) para o transparente aparecer. Mais de 6 linhas: rola por dentro, altura máxima 6 blocos |
| Bloco na paleta | hover: 1 px `BORDER_STRONG`; escolhido: 2 px `ACCENT` por dentro. Dica: "Bloco 3 · letra 3 · bloqueia" |
| Bloqueia passagem | `Checkbox` do bloco escolhido. Escreve `solid_tiles` (sem `solid_tiles` todos bloqueiam: ao desmarcar o primeiro, o campo nasce com todas as letras menos essa). Substitui digitar letras no Inspetor |
| Bloqueia passagem (visual) | o `Checkbox` do ds: caixa 16, `ACCENT` cheia com o visto branco quando marcada, rótulo 12 `TEXT_PRIMARY` |
| Dica | `pincel.dica`, 12 `TEXT_MUTED`, quebra linha. O conta-gotas (`pincel.conta_gotas`) vai numa linha própria logo abaixo, com espaço que não quebra entre ⌥ e "clique" |
| Sem imagem | só o cabeçalho e `pincel.sem_tileset` em `TEXT_SECONDARY`; nada de paleta vazia |

### Na cena

| O quê | Como fica |
|---|---|
| Contorno do mapa | sempre que o painel aparece: retângulo tracejado 1 px `BORDER_STRONG` a 70% no tamanho atual do mapa |
| Grade | só com o pincel ligado: linhas brancas a 6% dentro do contorno. Só as linhas que estão na tela; some quando o bloco fica menor que 6 px na tela |
| Sob o mouse, Pintar | o bloco escolhido a 60% + contorno 1,5 px `ACCENT` |
| Sob o mouse, Apagar (ou botão direito) | contorno 1,5 px `DANGER` + preenchimento `DANGER` a 18% |
| Sob o mouse, Preencher | contorno 1,5 px `ACCENT` + `ACCENT_MUTED`. Sem prévia da área inteira (custa em mapa grande) |
| Fora do mapa, à esquerda ou acima | contorno 1,5 px `TEXT_DISABLED` e não pinta (o mapa só cresce para a direita e para baixo). Desejável numa v2: crescer para esses lados movendo o objeto um bloco para cada coluna ou linha acrescentada, para nada sair do lugar |
| Cursor | `Crosshair` sobre o plano do mapa com o pincel ligado |
| Posição | chip no canto esquerdo de baixo da cena, 11 mono `TEXT_SECONDARY` em fundo `BG_ELEVATED` a 90%: "coluna 12, linha 4" (`pincel.posicao`). Ajuda quem usa `tile_at` no script |

### Comportamento
- Escolher um bloco ou uma ferramenta liga o pincel; **Esc** desliga e o arrastar volta a girar a câmera.
  W, E ou R também desligam e trocam a ferramenta.
- Botão esquerdo arrastando: pinta (ou apaga/preenche conforme a ferramenta). Botão direito arrastando: apaga.
- Arrasto rápido não deixa buraco: liga a célula anterior à atual (linha entre as duas).
- **⌥ clique** pega o bloco que está na cena (conta-gotas) e volta para Pintar. **[** e **]** passam para o bloco
  anterior e o próximo.
- Uma pincelada (apertar até soltar) é **um** passo de desfazer; o arquivo é gravado ao soltar.
- Atalhos B, D, G, [, ] e Esc valem só com o painel na tela e sem campo de texto em foco.
- Rolagem e botão do meio continuam mexendo a câmera com o pincel ligado.

### Textos novos (proposta para a Lara)
| Chave | PT | EN |
|---|---|---|
| `pincel.ferramentas.pintar.dica` | Pintar (B) | Paint (B) |
| `pincel.ferramentas.apagar.dica` | Apagar (D) | Erase (D) |
| `pincel.ferramentas.preencher.dica` | Preencher (G) | Fill (G) |
| `pincel.bloco` | Bloco {n} | Tile {n} |
| `pincel.bloco.dica` | Bloco {n} · letra {letra} | Tile {n} · letter {letter} |
| `pincel.bloqueia` | Bloqueia passagem | Blocks movement |
| `pincel.posicao` | coluna {c}, linha {l} | column {c}, row {r} |
| `pincel.recolher` | Recolher | Collapse |
| `pincel.conta_gotas` | ⌥ clique pega o bloco da cena | ⌥ click picks the tile from the scene |

---

## 26. Galeria de partículas

Parte da proposta da Sabrina (17/12), com estas decisões.

### No Inspetor (componente Partículas)

```
 Estilo                               ⊞ Ver todos
 DO PROJETO
 ┌────┐ ┌────┐
 │ ░░ │ │ ▓▓ │
 └────┘ └────┘
 fumaça  meu_fogo
 BIBLIOTECA
 ┌────┐ ┌────┐ ┌────┐ ┌────┐
 │    │ │    │ │    │ │    │
 └────┘ └────┘ └────┘ └────┘
 ┌────┐ ┌────┐ ┌────┐ ┌────┐
 │    │ │    │ │    │ │+14 │   ← o último lugar abre a janela
 └────┘ └────┘ └────┘ └────┘
```

- **Grupos:** "Do projeto" e "Biblioteca", título 11 `TEXT_MUTED` em maiúsculas com `SECTION_TRACKING`, 8 acima e 4
  abaixo. Grupo vazio não aparece. A biblioteca só mostra o que o projeto ainda não tem (como hoje).
- **Quadradinho:** continua o `gallery_tile` de 56 pt, espaço 4.
- **Limite:** cada grupo mostra no máximo **2 linhas** no Inspetor. Passou disso, o último lugar vira um quadradinho
  "+N" (fundo `BG_CONTROL`, "+14" 13 semibold `TEXT_SECONDARY`, hover `BG_CONTROL_HOVER`) que abre a janela.
- **Ver todos:** botão ghost pequeno (`sm`, 24 de alto) com ícone `SQUARES_FOUR` + "Ver todos", à direita na mesma
  linha do rótulo "Estilo". Sempre aparece.
- **Sem busca no Inspetor.** Com 2 linhas por grupo ela não paga o espaço; a busca fica na janela.
- Efeito escolhido que ficou fora das 2 linhas: entra no primeiro lugar do seu grupo, para a pessoa sempre ver o que
  está usando.

### Janela "Efeitos de partículas"

Usa o `Dialog` do ds (mesmo padrão de modal), com ícone `SPARKLE`.

```
┌──────────────────────────────────────────────────────────────────────────┐
│ [✦]  Efeitos de partículas                                             × │
│      Clique para usar no objeto. Os da biblioteca viram arquivo do projeto│
├──────────────────────────────────────────────────────────────────────────┤
│ [⌕ Buscar efeito                                                       ] │
│                                                                          │
│ DO PROJETO  2                                                            │
│ ┌──────────┐ ┌──────────┐                                                │
│ │  112×112 │ │          │                                                │
│ └──────────┘ └──────────┘                                                │
│ Fumaça       Meu fogo                                                    │
│ Sobe devagar Chama alta e…                                               │
│                                                                          │
│ FOGO E FUMAÇA  4                                                         │
│ ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐                      │
│ ...                                                         (rola)       │
└──────────────────────────────────────────────────────────────────────────┘
```

| Parte | Medida e token |
|---|---|
| Janela | largura **680**; altura até 80% da janela do editor (no máximo 600), **fixa enquanto aberta** (a busca não pode encolher a janela e tirar o campo de baixo do cursor); o corpo rola com 20 de folga embaixo, cabeçalho e busca ficam parados |
| Busca | `SearchInput` largura toda, 28 de alto, com foco ao abrir (digitar já busca). Procura no nome PT/EN, no nome do arquivo, nos `aliases` e na descrição |
| Seções | "Do projeto" primeiro, depois as categorias da biblioteca: **Fogo e fumaça, Faíscas e impacto, Clima, Magia e brilho, Luz no chão**, e "Outros" para o que não tem categoria. Título 11 `TEXT_MUTED` maiúsculo + quantidade em `TEXT_DISABLED`; 20 acima, 8 abaixo. Seção vazia some. Sem filtro por chips: com busca e seções basta |
| Grade | **5 colunas** de 112 (5 × 112 + 4 × 12 = 608, cabe nos 640 úteis); espaço 12 na horizontal e 16 na vertical |
| Cartão | miniatura 112 × 112, raio 8, fundo #121316; 6 abaixo o nome 13 semibold `TEXT_PRIMARY` numa linha com "…"; 2 abaixo a descrição 12 `TEXT_MUTED` numa linha com "…" (inteira na dica) |
| Hover | borda 1 px `BORDER_STRONG` na miniatura |
| Em uso | borda 2 px `ACCENT` + `CHECK_CIRCLE` 14 `ACCENT` no canto direito de cima da miniatura, sobre um círculo `BG_ELEVATED` |
| Teclado | setas andam entre os cartões (foco: 2 px `FOCUS_RING`), seta para baixo na busca entra na grade, Enter na busca aplica o primeiro resultado, ⌘F volta para a busca, Esc fecha |
| Clique | aplica no objeto e fecha. Da biblioteca: copia o arquivo para `particles/` como hoje. Um passo de desfazer |
| Sem resultado | `EmptyState`: ícone `MAGNIFYING_GLASS`, "Nenhum efeito com “{busca}”." e botão ghost "Limpar busca" |
| Rodapé | não tem: o clique já aplica, e Esc, × e clique fora fecham (padrão do `Dialog`) |

### Miniaturas
- **Tamanho:** a janela mostra 112 pt, que são 224 px na tela retina. As de hoje têm 112 px e ficariam borradas.
  Pedir as novas ao Codex com **224 px** (as 4 que faltam e as 18 de hoje refeitas no mesmo tamanho); o Inspetor usa
  a mesma imagem reduzida. Memória com a janela aberta: 22 × 224 × 224 × 4 B ≈ 4,4 MB, que saem ao fechar.
- **Do projeto:** campo opcional `thumbnail` no arquivo do efeito, apontando para uma imagem do projeto (lida do
  disco, então o `ds::miniaturas` precisa de uma entrada por caminho, além da embutida). Sem ela, a da biblioteca
  com o mesmo nome; sem nenhuma, o ícone `SPARKLE` em `TEXT_DISABLED` no centro (critério F26: nada desenhado por código).
  O Inspetor guarda a imagem reduzida a 112 px; a janela guarda 224 px só dos cartões que aparecem.
- **Descrição e categoria** moram no arquivo do efeito, como os estilos de tela: `names {pt, en}`,
  `description {pt, en}` e `category` com um destes valores neutros: `fire_smoke`, `sparks_impact`, `weather`,
  `magic_glow`, `ground_light`.
- Nada anima no hover nem na janela (LEVE). Sem prévia rodando.

### Textos novos (proposta para a Lara)
| Chave | PT | EN |
|---|---|---|
| `particulas.do_projeto` | Do projeto | In this project |
| `particulas.biblioteca` | Biblioteca | Library |
| `particulas.ver_todos` | Ver todos | See all |
| `particulas.mais.dica` | Ver os {n} efeitos | See all {n} effects |
| `particulas.janela.titulo` | Efeitos de partículas | Particle effects |
| `particulas.janela.apoio` | Clique para usar no objeto. Os da biblioteca viram arquivo do projeto. | Click to use it on the object. Library effects become project files. |
| `particulas.buscar` | Buscar efeito | Search effects |
| `particulas.nenhum` | Nenhum efeito com “{busca}”. | No effects match “{query}”. |
| `particulas.limpar_busca` | Limpar busca | Clear search |
| `particulas.cat.fire_smoke` | Fogo e fumaça | Fire and smoke |
| `particulas.cat.sparks_impact` | Faíscas e impacto | Sparks and impact |
| `particulas.cat.weather` | Clima | Weather |
| `particulas.cat.magic_glow` | Magia e brilho | Magic and glow |
| `particulas.cat.ground_light` | Luz no chão | Ground light |
| `particulas.cat.outros` | Outros | Other |
| `particulas.da_biblioteca.dica` | Da biblioteca: ao escolher, vira um arquivo do projeto em particles/. | From the library: picking it creates a project file in particles/. |
| `insp.miniatura` | Miniatura | Thumbnail |

### Como conferir
Foto sem janela (`FORJA_FOTOS`) do Inspetor com 2 efeitos do projeto e a biblioteca cortada em "+N", e da janela
com busca vazia, com busca "fog" e sem resultado. Eu reviso as fotos antes do commit final.
