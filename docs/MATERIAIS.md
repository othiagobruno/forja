# Materiais prontos, visualizador de imagens e galerias com imagem

17/12/2026. Dona: Lara (produto). Pedidos do usuário:
- "criar uma pasta de assets reutilizáveis para os usuários... tipo grama, metal, ouro";
- "abrir imagens direto pelo editor";
- "esse menu [galeria de estilos das partículas] tá horrível... jogar a imagem mais realista, gerada pelo Codex".

Regras que valem para tudo aqui:
- **LEVE (docs/LEVE.md):** nada roda por quadro com o editor parado; imagem só é lida quando aparece e
  sai da memória quando some; o jogo do usuário só leva o que usa.
- **Assets (docs/ASSETS.md):** imagens saem do Codex (`scripts/assets/codex/run.sh`), nunca desenhadas por código.
- Texto de tela novo entra no `docs/TEXTOS.md` e no `docs/TEXTOS_EN.md` (Lara escreve; peçam as chaves).

## Parte A. Galerias com imagem do Codex (prioridade 1, é o que o usuário viu)

> **Mudança (AGENTS.md, 17/12):** os estilos de partícula saem do código e viram presets em dados
> (`particles/*.json`). A miniatura passa a morar ao lado do preset na biblioteca, e a galeria lista o
> que há na biblioteca e no projeto, não um enum fixo. A biblioteca só tem estilos neutros: os com cara de
> um jogo só (fumaça de pneu, escapamento) saem dela e ficam com o jogo que precisar (`AGENTS.md`: nada de
> jogo específico no repositório).

Hoje a galeria de estilos das partículas mostra bolinhas coloridas. As capturas do motor em
`crates/forja_editor/assets/particulas/` ficaram escuras e pequenas e não estão ligadas.

- **Imagens:** 18 miniaturas novas, uma por estilo, com o mesmo nome de arquivo de hoje (`fire.png`,
  `magic.png`...), 112×112 PNG opaco, fundo #121316. Pedido pronto em `scripts/assets/codex/particulas/prompt.txt`.
- **Quem:** Yasmin roda o Codex e aprova o visual (o conjunto precisa parecer uma família só);
  Fernanda troca as bolinhas pelas imagens no inspetor.
- **Comportamento:** a imagem carrega quando a galeria aparece e sai da memória quando o componente
  fecha. Nome embaixo continua igual. Selecionado com a borda azul de hoje.
- **Cuidado de honestidade:** a imagem é ilustração do estilo, não promessa. Sabrina confere se cada
  uma lembra o efeito que o motor desenha (ex.: "Neve" não pode parecer nevasca de filme se o efeito
  é leve). Se alguma enganar, refaz o prompt dela.
- **Pronto quando:** as 18 aparecem no inspetor, a foto da galeria pelo teste de fotos mostra as
  imagens, memória do editor parado não sobe mais que 2 MB com a galeria aberta, CPU parada continua ~0.
- As capturas antigas do motor saem do repositório (ou ficam só na vitrine da Sabrina), para não haver
  dois conjuntos.

## Parte B. Visualizador de imagens no editor (prioridade 2)

Hoje, clicar duas vezes numa imagem no painel Arquivos não faz nada (só `.rhai` e cenas abrem).

- **Abrir:** duas vezes numa `.png` ou `.jpg` do painel Arquivos abre uma aba "Imagem" no centro,
  como os scripts abrem. Uma aba por arquivo; abrir de novo só foca a aba.
- **Na aba:**
  - imagem centralizada, ajustada à área; fundo xadrez onde é transparente;
  - zoom com a roda/pinça e botões "Ajustar" e "100%"; acima de 100% os pixels ficam nítidos
    (sem borrar), porque os sprites do Forja são pixel art de 32 px;
  - linha de informação: "512 × 512 px · 340 KB · com transparência" (ou "sem transparência");
  - para folha de sprite (componente com quadros), opção "Mostrar grade" com o tamanho do quadro;
  - botão "Abrir no app padrão" (Pré-visualização do Mac).
- **Arquivo mudou no disco** (Codex, outro app): a aba relê sozinha, pelo vigia de arquivos que já existe.
- **LEVE:** lê e cria a textura só ao abrir a aba; libera ao fechar; imagem maior que 4096 px é
  reduzida só para mostrar; sem redesenho sem entrada do usuário.
- **JPG:** o editor hoje só lê PNG (`image` com feature `png`). Ligar `jpeg` no editor; o motor já lê.
- **Quem:** Fernanda.
- **Depois (não agora):** miniatura ao passar o mouse no painel Arquivos e miniatura ao lado do campo
  Imagem/Textura no inspetor.

## Parte C. Biblioteca de materiais prontos (prioridade 3)

Quem baixa o Forja escolhe "Ouro", "Grama" ou "Tijolo" num objeto 3D e pronto. A IA faz o mesmo pelo MCP.

### C1. Antes de tudo: textura que se repete (André)
Hoje a textura estica: num chão de 20 m, a grama vira um borrão. Precisa de um campo novo em `mesh`:
- `texture_tile` (metros por repetição; 0 = esticar como hoje, para não mudar cenas antigas).
  Ex.: chão 20×20 com `texture_tile: 2` repete a grama 10×10 vezes.
- Imagem com amostragem que repete. A mesma imagem em vários objetos continua sendo uma só na memória.
- Pronto quando: uma cena com a grama repetindo não fica mais lenta nem mais pesada (medir
  com `scripts/leve.sh` antes e depois).
- **Feito (André, 17/12):** `mesh.texture_tile` na main (7c17ab3; teste `spawn::tests::textura_repete_pelo_tamanho_do_objeto`
  em bb9dbab). A imagem usada com repetição é marcada em `thrift::tile` e lida repetindo, sem cópia: continua uma só
  na memória. Cada face da forma vai de 0 a 1; a largura conta o x e a outra direção conta a profundidade no plano
  (no cubo, o maior entre altura e profundidade). Numa cena de exemplo, 121 placas de grama viraram um gramado só de 132 m
  com `texture_tile: 12`, igual na foto. Medidas (debug, outros builds rodando):

  | | antes | depois |
  |---|---|---|
  | cena do gramado no `forja run` (900x1600, alta, 300 quadros, mediana de 3) | 2,81 ms, p95 3,32, 257 MB | 2,64 ms, p95 3,11, 250 MB |
  | `scripts/leve.sh`, `forja run` 600 quadros | 106 MB | 107 MB |
  | `scripts/leve.sh`, editor parado | 137% (teclado de outra pessoa caiu na janela do teste) | 0,1%, 332 MB |

### C2. Os materiais (Lara escreve a lista; Yasmin roda o Codex)
Um material é só um conjunto de valores que já existem em `mesh`: cor, metálico, aspereza, brilho
próprio, textura e `texture_tile`. Valores iniciais (ajustar olhando no editor):

| Nome (chave) | Na tela | Cor | Metálico | Aspereza | Brilho | Textura (512 px, repete) | Repete a cada |
|---|---|---|---|---|---|---|---|
| gold | Ouro | #ffcf6b | 1 | 0,25 | 0 | — | — |
| silver | Prata | #f0f0f0 | 1 | 0,2 | 0 | — | — |
| iron | Ferro | #8a8a8a | 1 | 0,55 | 0 | — | — |
| copper | Cobre | #d98c5f | 1 | 0,35 | 0 | — | — |
| chrome | Cromado | #ffffff | 1 | 0,05 | 0 | — | — |
| plastic | Plástico | #e84a4a | 0 | 0,4 | 0 | — | — |
| rubber | Borracha | #222222 | 0 | 0,95 | 0 | — | — |
| glass | Vidro | #cfe8ff59 | 0 | 0,05 | 0 | — | — |
| neon | Neon | #39ff88 | 0 | 0,5 | 3 | — | — |
| grass | Grama | #ffffff | 0 | 0,9 | 0 | grass.png | 2 m |
| dirt | Terra | #ffffff | 0 | 0,95 | 0 | dirt.png | 2 m |
| sand | Areia | #ffffff | 0 | 0,9 | 0 | sand.png | 2 m |
| stone | Pedra | #ffffff | 0 | 0,8 | 0 | stone.png | 2 m |
| snow | Neve | #ffffff | 0 | 0,7 | 0 | snow.png | 2 m |
| wood | Madeira | #ffffff | 0 | 0,7 | 0 | wood.png | 1 m |
| planks | Tábuas | #ffffff | 0 | 0,75 | 0 | planks.png | 2 m |
| brick | Tijolo | #ffffff | 0 | 0,85 | 0 | brick.png | 2 m |
| concrete | Concreto | #ffffff | 0 | 0,9 | 0 | concrete.png | 2 m |
| asphalt | Asfalto | #ffffff | 0 | 0,9 | 0 | asphalt.png | 2 m |
| tiles | Azulejo | #ffffff | 0 | 0,3 | 0 | tiles.png | 1 m |
| lava | Lava | #ffffff | 0 | 0,6 | 1,5 | lava.png | 2 m |

- Cada material tem também uma miniatura 112×112 (esfera com o material, fundo #121316) para a galeria.
- Pedido pronto em `scripts/assets/codex/materiais/prompt.txt`.
- Água fica de fora agora: água parada sem movimento fica feia; entra quando houver textura que anda.

### C3. Onde ficam e como entram no jogo
- A biblioteca mora no editor: `crates/forja_editor/assets/materiais/` (`texturas/<nome>.png` e
  `miniaturas/<nome>.png`, com o nome da chave; já estão na main, veja o ORIGEM.md da pasta).
- **Regra do `AGENTS.md` (usuário, 17/12): biblioteca pronta é DADO, não código.** Cada material é um
  arquivo de preset (`<nome>.json`, no mesmo formato do material genérico do Júlio, TCR item 4:
  cor, metálico, aspereza, verniz, emissivo, tingido, textura, repetição), com o nome na tela em PT e EN
  dentro do próprio arquivo. A engine só lê o formato; nada de lista de materiais com nome no `forja_core`.
- Ao escolher um material, o editor copia o preset para `materials/<nome>.json` do projeto e a textura
  para `images/materiais/<nome>.png`, só se ainda não existirem. Cada jogo edita a sua cópia. O jogo e o
  app só levam o que foi copiado. Nada muda no runtime além do C1.
- **Aplicar copia os valores** para os campos do `mesh` e grava `material: "gold"` só como etiqueta
  (um passo de desfazer). Mexer em qualquer desses campos depois troca a etiqueta para "Personalizado".
  Assim cena antiga continua igual, o runtime não precisa conhecer materiais e o usuário pode ajustar.

### C4. Editor (Fernanda; visual da Yasmin)
- No inspetor de "Forma 3D", acima de Cor: galeria "Material", igual à de partículas (miniatura + nome),
  com "Nenhum" no começo. Mesma regra de memória da Parte A.
- Etiqueta "Personalizado" quando o objeto foi ajustado depois.

### C5. IA pelo MCP (Caio)
- A IA escolhe pelo nome: aplicar `material: "brick"` num objeto faz o mesmo que o clique (copia o
  preset e a textura, preenche os campos). A IA lista o que há na biblioteca e no projeto por uma
  ferramenta do MCP, em vez de uma lista fixa no manual.
- `validate` avisa material com nome desconhecido e sugere o mais parecido.

### Pronto quando (Parte C inteira)
- Um cubo, um chão e uma esfera com Ouro, Grama e Tijolo, feitos pelo editor e pela IA, aparecem
  iguais no editor e no `forja run`.
- Projeto novo sem material não ganha nenhum arquivo a mais.
- Editor parado: CPU ~0 e memória dentro da meta do LEVE com a galeria aberta e fechada.
- Thaís: teste de que aplicar e desfazer volta exatamente aos valores antigos.

## Ordem
1. Parte A (Yasmin + Fernanda), já.
2. Parte B (Fernanda), depois da A.
3. C1 (André) em paralelo; depois C2 (imagens), C3/C5 (Caio), C4 (Fernanda).
Rodrigo arbitra se algo disputar com a frente LEVE.
