# Estilos e temas de tela

Dona: Yasmin (peça 3 de `PECAS_GENERICAS.md`). Regra do `AGENTS.md`: estilo é **dado do projeto**, não código. A
engine só lê o formato; a biblioteca é neutra e o editor (ou o MCP) copia para o projeto, que edita a sua cópia.

## Como um jogo usa
- Qualquer item de tela (`text`, `button`, `bar` e os da peça 1: `image`, `panel`, `list`, `text_field`, `tabs`)
  tem o campo `style` com o nome de um estilo: `"button": {"action": "jogar", "label": "Jogar", "style": "button_primary"}`.
- Com estilo, o estilo manda na aparência. O que ele não diz fica sem (sem fundo, sem borda, sem sombra); a cor e o
  tamanho do texto, sem o estilo dizer, ficam os do item.
- O tema dá nome às cores. O estilo escreve `"$primary"` e o tema diz qual é. `set_theme("dark")` repinta a tela
  toda de uma vez, sem refazer nada.
- No script: `set_theme(tema)`, `set_style(id, estilo)` e `set_enabled(id, ligado)` (botão desligado não responde
  ao toque e usa a aparência `disabled`).
- Salvar um arquivo de `styles/` com o jogo rodando (ou o editor parado) repinta na hora.

## Arquivos
- `styles/<nome>.style.json`: um estilo. Nome do arquivo = nome do estilo.
- `styles/<nome>.theme.json`: um tema.
- `styles/images/<nome>.png`: imagens das molduras que vieram da biblioteca (imagens próprias podem ficar em qualquer pasta).
- Nome na tela de cada estilo e tema mora no próprio arquivo, em `names` (`{"pt": "...", "en": "..."}`).

### Estilo
| Campo | O que é |
|---|---|
| `names` | Nome na tela por idioma |
| `for` | Itens para os quais foi pensado (`button`, `bar`, `text`, `panel`...). Só filtra a lista do editor |
| `background` | Cor de fundo: `#rrggbb`, `#rrggbbaa` ou `$cor` do tema |
| `border_color`, `border_width` | Borda; espessura em pontos |
| `radius` | Cantos, em pontos. Metade da altura ou mais vira pílula (a biblioteca usa 999) |
| `shadow` | `{color, x, y, blur, spread}`, em pontos. Em texto sem fundo, vira sombra das letras |
| `text_color`, `font_size`, `font` | Texto do item; `font` é um `.ttf`/`.otf` do projeto |
| `image`, `slices`, `image_color` | Imagem de fundo em 9 fatias: `slices` = `[cima, direita, baixo, esquerda]` em pixels da imagem (os cantos não esticam); `image_color` pinta a imagem (multiplica), então uma imagem clara vira qualquer cor do tema |
| `fill` | Cor do que enche: parte cheia da barra, alça da rolagem |
| `placeholder_color` | Texto de exemplo de um campo vazio |
| `padding` | Respiro de um texto (selo, rótulo) `[lados, cima e baixo]`, em pontos. Num `panel`, vale o `padding` do próprio panel |
| `opacity` | 0 a 1, o item inteiro |
| `scale` | 1 = normal; 0,96 no tocado dá um afundar leve |
| `pressed`, `disabled`, `selected` | Estados: os mesmos campos de aparência, mudam só o que escrevem. Ordem: escolhido, tocado, desligado |

### Tema
`{"names": {...}, "default": true, "colors": {"primary": "#2f6feb", ...}}`. O jogo começa no tema do projeto
marcado com `default` (sem nenhum, o primeiro em ordem de nome; sem tema no projeto, o `light` da biblioteca).

Cores da biblioteca (os dois temas têm todas): `primary`, `primary_pressed`, `on_primary`, `secondary`,
`secondary_pressed`, `on_secondary`, `danger`, `danger_pressed`, `on_danger`, `surface`, `on_surface`, `background`,
`on_background`, `muted`, `border`, `track`, `accent`, `shadow`, `field`, `selected`, `disabled`, `on_disabled`.
Texto sobre botão (`on_*`) passa contraste AA (texto grande) nos dois temas.

## Biblioteca neutra
`crates/forja_core/library/styles/`: 16 estilos e 2 temas.

| Estilo | Para | Observação |
|---|---|---|
| `button_primary`, `button_secondary`, `button_danger`, `button_ghost`, `button_round` | botão | tocado afunda; desligado fica cinza |
| `button_framed`, `panel_framed`, `field_framed` | botão, painel, campo | moldura em 9 fatias do Codex, pintada pelo tema |
| `panel`, `card` | painel, item de lista | `card` tem `selected` com borda na cor principal |
| `bar` | barra | trilho e enchimento |
| `badge` | texto | selo em pílula |
| `text_field` | campo | `selected` = com foco |
| `tab` | abas | `selected` = aba aberta |
| `title`, `label` | texto | título e texto comum |

Imagens: `library/styles/images/` (3 PNG, 3,3 KB), geradas pelo Codex com `scripts/assets/codex/estilos/prompt.txt`
(`docs/ASSETS.md`). Brancas e cinzas, sem matiz, para o tema pintar.

## Erros
O `check` (e o painel Problemas) avisa, com o conserto: arquivo de `styles/` que não lê, estilo que não existe (com
o nome parecido: "quis dizer 'button_primary'?"), cor `$x` que algum tema não tem, imagem ou fonte que falta. Com
o jogo rodando, o mesmo erro vai uma vez para o Console e o item fica como estava; o jogo não para.

## Editor e IA
- Inspetor: o campo Estilo lista os do projeto e depois os da biblioteca que servem para aquele item; escolher um
  da biblioteca copia o arquivo, a imagem e os temas para `styles/`, só o que falta.
- MCP: `style_list` (estilos e temas com valores), `guide` tópico `styles` (formato) e `scene_edit` com `"style"`
  copia da biblioteca na primeira vez; nome errado recusa a edição com sugestão.

## LEVE
Nada roda por quadro. Um item só é pintado quando muda o estilo dele, o estado, o tema ou o tamanho da tela (teste
`parado_nao_repinta`). Medida (`forja run`, 600 quadros, sem janela, debug, 3 vezes): cena básica antes 0,73 a
1,15 s / 101 MB, depois 0,82 a 0,95 s / 101 MB; tela de prova sem estilo 0,68 a 0,74 s / 95 MB, com estilo 0,59 a
0,69 s / 100 MB.

## Prova
`testes/telas`, cena `estilos`, só com estilos de `styles/` do projeto: menu (título, selo, botões de todos os tipos,
um desligado, barra), pausa (painel com moldura) e opções (painel com lista de 12 cartões que rola), as duas janelas
por cima de um véu (`panel` com `layer` 10 e `block`) que escurece o menu e segura o toque.
`crates/forja_runtime/tests/estilos.rs` roda nos 4 aparelhos da aba Jogo: troca o tema duas vezes, abre e fecha a
pausa duas vezes, toca no Jogar atrás do véu (não conta), abre as opções e rola a lista, e toca no botão desligado,
que não responde. `FORJA_FOTOS=pasta` grava menu, pausa e opções nos 2 temas.

Pendente: `make leve` do editor parado (abre janela; rodar quando o Mac estiver livre).
