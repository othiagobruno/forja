# Brasa 2.0: refinamento visual do editor

16/12/2026. Dono: Rodrigo. Pedido do usuário: "o design system ainda está estranho; melhorar
tipografia, painéis, cores, a janela e organizar os botões; mais atual".
Base: fotos da Thaís em `/Users/thiago/OpenBot/Shared/forja/fotos-base/2026-12-16/`.
Este documento **substitui** o que conflitar em `DESIGN_SYSTEM.md` 1.1.

## 1. O que está estranho hoje (diagnóstico)

| # | Problema visto nas fotos | Por que parece velho |
|---|---|---|
| 1 | Barra de título nativa do macOS separada, com a toolbar embaixo | apps atuais integram a toolbar na barra de título |
| 2 | Todo botão e campo com contorno claro (`border.input #666970`) | "caixinhas" por toda parte: ruído visual |
| 3 | Botão Jogar verde grande e texto do build passando por cima dele | o centro da barra virou bagunça |
| 4 | Abas (Cena, Jogo, script) e "Hierarquia/Arquivos" como pílulas com contorno | parece formulário, não editor |
| 5 | Títulos repetidos ("Hierarquia" na aba e no cabeçalho), todos com o mesmo peso | sem hierarquia tipográfica |
| 6 | Painéis laterais, centro e rodapé com o mesmo fundo, sem divisória clara | tudo "gruda" |
| 7 | Ícones da árvore coloridos em arco-íris | compete com a cena |
| 8 | Laranja em muitos lugares (Conectar IA, Criar, abas ativas) | o acento perde força |
| 9 | Tela inicial: um cartão com campo + lista de recentes repetida | vazia e sem ação clara |
| 10 | Sem barra de status; status do build vai para a toolbar | informação no lugar errado |

## 2. Decisões

### 2.1 Janela
- Barra de título transparente com conteúdo em tela cheia (macOS): `titlebar_transparent`,
  `fullsize_content_view`, sem título. Os 3 botões do macOS ficam dentro da toolbar, que reserva
  78 px à esquerda. (Fernanda confirma os nomes dos campos do `Window` no Bevy 0.20.)
- Toolbar de 44 px, fundo `bg.sidebar`, arrastável para mover a janela (área vazia).
- Barra de status de 24 px no rodapé, fundo `bg.sidebar`.

### 2.2a Cor de destaque: AZUL (decisão do usuário, 16/12/2026)
O acento deixa de ser laranja. Vale para tudo que dizia "acento"/"Brasa" neste documento.
| Token | Antes | Agora | Uso |
|---|---|---|---|
| `accent` | `#FF7A3D` | `#2F6FEB` | botão primário, foco, barra de seleção, progresso (texto branco em cima: 4,7:1) |
| `accent.hover` | `#FF8F5C` | `#3F7DF0` | |
| `accent.text` | - | `#6CA0FF` | texto e ícone no acento sobre fundo escuro (links, aba ativa) |
| `accent.muted` | laranja 16% | azul 18% | fundo de seleção e chips |
| `on.accent` | `#140A04` | `#FFFFFF` | texto sobre o botão primário |
| `focus.ring` | laranja | `#6CA0FF`, 2 px, afastado 2 px | |
| `info` | `#5B9BFF` | `#38BDF8` | para não confundir com o acento |

**Azul da marca cheio (pedido do usuário, 16/12 noite):** "tirar esse azul fraquinho e colocar o azul da marca".
| Token | Antes | Agora |
|---|---|---|
| `bg.selected` (linha da árvore, pílula escolhida, opção do segmented, chip de acento) | azul 18% | `#2F6FEB` cheio, texto e ícone `on.selected` branco (4,6:1) |
| `focus.ring` | `#6CA0FF` | `#2F6FEB` (3,9:1 sobre as laterais) |
| `accent.text` | texto, ícone e foco | **só** texto azul sobre fundo escuro (link), onde o azul da marca não passa AA |
| `accent.muted` | seleção e chips | **só** marca de busca dentro do código (30%) |
| `bg.control` (novo) | - | `#2A2B30`, hover `#33353B`: fundo dos botões secundários e do egui, um degrau acima do campo |
| `border.subtle` | `#26272B` | `#2A2B30`: divisória entre painéis mais visível |
| `bg.hover` / `bg.active` | 5% / 7% | 6% / 9% |
Botão primário e perigoso com o texto em SemiBold. Abas de painel (Console, Problemas, Build): `ds::tab`, planas, linha de 2 px do azul embaixo.

`warning` (`#E5A84B`) continua laranja-amarelo para avisos; `ai` continua lilás; eixos X/Y/Z não mudam.

### 2.2 Cores (troca em relação à 1.1)
| Token | 1.1 | 2.0 | Motivo |
|---|---|---|---|
| `bg.app` (centro, cena) | `#0E0F11` | `#101113` | |
| `bg.sidebar` (toolbar, laterais, status) | `#131417` | `#16171A` | laterais um pouco mais claras que o centro |
| `bg.panel` (cabeçalhos, abas inativas) | `#17181B` | `#1A1B1F` | |
| `bg.input` | `#1A1B1F` | `#222327` | campo **preenchido**, sem contorno |
| `bg.hover` | branco 4% | branco 5% | |
| `border.subtle` (divisórias) | `#232529` | `#26272B` | 1 px entre painéis, sempre |
| `border.input` | `#666970` | **só no hover** `#3A3C42`; no foco vira o acento | fim das caixinhas |
| `text.primary` | `#E6E7EA` | `#E4E5E9` | |
| `icon.default` | - | `#8B8F98` | ícones neutros; cor só em estado |

Contraste (Thaís, §1.4 do plano de testes): o campo deixa de ter contorno 3:1 e passa a ser
identificado pelo preenchimento + rótulo sempre visível + anel de foco 2 px. Aceito pelo CTO como
no Cursor e no VS Code.

Acento laranja só em: ação primária da tela (1 por tela), foco, item selecionado (barra de 2 px à
esquerda + fundo `accent.muted`), progresso. "Conectar IA" usa a cor `ai` (lilás), sem contorno.

### 2.3 Tipografia
| Uso | Fonte | Tamanho/peso | Cor |
|---|---|---|---|
| Cabeçalho de seção ("HIERARQUIA", "TRANSFORMAÇÃO") | Inter | 11 / SemiBold, CAIXA ALTA, espaçamento +0.6 | `text.muted` |
| Texto de interface | Inter | 13 / Regular | `text.primary` |
| Rótulo de campo | Inter | 12 / Regular | `text.secondary` |
| Título de diálogo e da tela inicial | Inter | 15 e 22 / SemiBold | `text.primary` |
| Números (posição, cor hex, %) e código | JetBrains Mono | 12 / Regular, algarismos de largura fixa | `text.primary` |
| Barra de status, dicas | Inter | 11 / Regular | `text.muted` |
Nada de título repetido: a aba já diz o nome; o cabeçalho do painel só tem ações.

### 2.4 Botões e organização da toolbar
```
[● ● ●]  Ilha das Moedas ▾ / main ▾   ↶ ↷          [ ▶ ❚❚ ■ ]          ⬆ Gerar app   ✦ IA   ⚙
 78 px   projeto / cena (breadcrumb)  desfazer   grupo central fixo      ações à direita (ghost)
```
- Variantes: `primary` (acento, 1 por tela), `secondary` (preenchido `bg.input`), `ghost` (sem
  fundo, hover `bg.hover`), `icon` (28×28, ghost), `danger`. **Nenhuma** variante com contorno.
- Grupo Jogar/Pausar/Parar: 3 ícones num bloco único `bg.input`, raio 6; jogando, o Jogar vira
  verde `success` preenchido e o Parar fica ativo. Sem texto, com dica + atalho.
- Progresso do build sai da toolbar e vai para a barra de status (texto + barra fina).
- Ferramentas Mover/Girar/Escala: segmented de ícones flutuando no canto superior esquerdo da cena.

### 2.5 Painéis
- Laterais e rodapé em `bg.sidebar`, centro em `bg.app`, divisória `border.subtle` de 1 px.
- Abas (editor e painel inferior): planas, 32 px, texto `text.secondary`; ativa com `text.primary`,
  fundo `bg.app` e linha de 2 px do acento no topo. Fechar (×) aparece no hover ou se não salvo (•).
- Activity bar vertical de 44 px à esquerda (Hierarquia, Arquivos, Buscar), ícones 18 px, ativo com
  barra de 2 px do acento. Substitui as pílulas "Hierarquia | Arquivos".
- Cabeçalho de painel: 32 px, título em seção (11 caixa alta) + ícones de ação à direita.
- Árvore: linha 24 px, ícone 14 px `icon.default`, selecionado com fundo `accent.muted` e barra.
- Inspetor: seções planas com cabeçalho recolhível (sem cartão), separadas por `border.subtle`.
  Linhas de 28 px, rótulo à esquerda (96 px), valor à direita. Vec3 com X/Y/Z dentro do campo,
  letra na cor do eixo. Caixas de seleção viram `Switch`.
- Sobreposições da cena (dicas, rótulos de objeto): pílula `bg.elevated` 90%, texto 11.

### 2.6 Tela inicial
Logo + frase; 3 cartões de ação lado a lado (Novo jogo, Abrir projeto, Conectar IA) com ícone,
título e uma linha; abaixo, Recentes sem repetição: nome, pasta em `text.muted`, "há 2 horas".

## 3. Divisão
| Quem | Parte |
|---|---|
| Fernanda | tokens 2.0, janela (titlebar), toolbar, activity bar, abas, barra de status, variantes de botão/campo/switch/segmented no `ds`, tela inicial, galeria atualizada |
| Dev Senior | hierarquia e inspetor no estilo 2.0 (seções planas, Vec3, switch) |
| André | sobreposições da cena e segmented de ferramentas flutuante |
| Caio | Código (abas planas), IA e Arquivos no estilo 2.0 |
| Mateus | Build: progresso na barra de status, painel no estilo 2.0 |
| Thaís | fotos antes/depois de cada tela, contraste do novo conjunto |
| Lara | textos novos (activity bar, status, tela inicial) |
Ordem: Fernanda sobe primeiro tokens 2.0 + variantes do `ds` (os outros esperam esse commit para
trocar), depois cada um troca o seu painel.
