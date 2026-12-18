# Efeitos de cena: luz, câmera e animação

16/12/2026. Dono: Rodrigo. Pedido do usuário: **"focar agora em efeitos de cena, efeitos de luz, de câmera
e animações, vamos tentar criar alguma coisa legal."**

Esta é a frente principal agora. A frente 0 (LEVE.md) continua como **regra**: efeito novo não pode
deixar o editor parado gastando CPU, e cada efeito tem custo medido e um jeito de desligar no celular
(qualidade baixa/média/alta). Nada de celular nem simulador até o usuário pedir: provas no `forja run`
(fotos) e no editor.

## O que é "legal" (a vitrine)
Uma cena nova `projects/vitrine` que mostra tudo junto e serve de prova:
pôr do sol com céu e neblina, brilho (bloom) nas moedas e lanternas, luzes de tocha piscando com sombra,
água e poeira em partículas, câmera que segue o jogador com suavidade, tremida ao pular, corte de cena com
fade e uma câmera de abertura que passeia pela cena. Antes e depois em foto, lado a lado no README.

## Peças
| Área | O que entra | Dono |
|---|---|---|
| Luz | luz do sol com hora do dia, céu (atmosfera), neblina por distância, luz pontual e spot com sombra, luz que pisca/pulsa, ambiente que acompanha o céu | **Júlio** (novo) com André |
| Pós-processamento | perfil "Visual" da câmera: tonemapping, bloom, exposição, cor (saturação, contraste, temperatura), vinheta, aberração, profundidade de campo; presets prontos (Dia, Pôr do sol, Noite, Retrô) | **Júlio** |
| Câmera | seguir com suavidade e limites, olhar para, tremida (shake) com força e duração, zoom suave, transição entre câmeras, trilho de câmera (passeio) e fade/corte de tela | **Renan** (novo) |
| Animação | tweens com curvas (ease in/out, elástico, quique) para posição, giro, escala, cor, luz e transparência; sequência e paralelo; linha do tempo simples (keyframes) salva na cena | **Heitor** (novo) com Dev Senior |
| Partículas e VFX | emissores (fogo, fumaça, faísca, poeira, chuva, explosão, rastro), presets, colisão simples com o chão, custo por partícula medido | **Sabrina** (nova) |
| Script | funções na tabela única (`script_api`): `shake`, `camera_follow`, `fade_screen`, `tween`, `light_flicker`, `emit`, `set_visual("pôr do sol")` | Caio, com cada dono |
| Editor | inspetor para cada componente novo, botão de preset, prévia ao vivo na aba Cena sem Jogar, linha do tempo simples | Fernanda |
| Vitrine e textos | cena `projects/vitrine`, textos no catálogo | Lara (textos), Rodrigo (vitrine) |

## Como cada peça entra
Componente no esquema (`forja_core`), funções na `script_api`, campos no inspetor, textos (Lara),
teste no `forja run` com foto e `expect`, custo em `forja bench` (ms por quadro e memória) e nível de
qualidade para celular. Crate nova só com ok do Rodrigo e licença compatível com GPL-3 (prefira o que o
Bevy 0.20 já traz).

## Luz e visual (Júlio), entrega 1, 17/12
Código: `forja_core/src/visual.rs` (esquema, hora do dia, cores do céu, piscar, estilos) e
`forja_runtime/src/visual.rs` (motor). Prova: `scripts/efeitos.sh` (cena `projects/luz`, sem janela).

- **Luz** (`light`): `time_of_day` (0 a 24) gira o sol, deixa a luz laranja no fim da tarde e vira lua azul
  fraca à noite; `day_seconds` faz o dia passar. Sem hora, o sol aponta da posição dele para `target`, e mover
  o objeto muda a luz e a sombra (sem rotação salva, mira o [0,0,0]; cena antiga com rotação continua igual).
  `flicker`: `torch`, `pulse`, `broken`, com `flicker_speed` e `flicker_amount`.
- **Céu e névoa** (configurações da cena): `sky` = `color` (como antes), `gradient` (cúpula em degradê que
  acompanha a hora) ou `atmosphere` (céu físico do Bevy, só na alta; na média e na baixa vira degradê);
  `horizon_color`, `fog_start`, `fog_color` (sem cor, a névoa segue o horizonte) e `ambient_from_sky`.
- **Visual da câmera** (componente `visual`): `preset` (`dia`, `por_do_sol`, `noite`, `retro`; `proprio` =
  neutro) e campos por cima (tonemapping, exposure, bloom_intensity/threshold, saturation, contrast,
  temperature, vignette, chromatic_aberration, depth_of_field + focus_distance, quality). Sem o componente,
  a câmera fica como era.
- **Script**: `set_visual(nome)` (o sol vai junto para a hora do estilo), `set_time_of_day(h)`,
  `time_of_day()`, `light_flicker(id, forca, velocidade[, jeito])`, `set_quality(nome)`.
- **Editor parado**: nada roda por quadro. Céu e névoa só são recalculados quando algo muda; o sol só
  recalcula a mira quando é movido.

### Qualidade
| | baixa | média (celular) | alta (Mac) |
|---|---|---|---|
| Brilho (bloom), vinheta, borda colorida | — | ✓ (bloom em 256) | ✓ |
| Desfoque (profundidade de campo) | — | rápido (gaussiano) | de lente (bokeh) |
| Sombra do sol | 1024, 1 cascata | 1024 | 2048 |
| Sombra de spot | — | ✓ | ✓ |
| Sombra de lâmpada (point) | — | — | ✓ |
| Atmosfera | degradê | degradê | ✓ |
| MSAA 4x | — | — | ✓ (não no Android) |
| Cor, tonemapping, névoa, piscar, hora do dia | ✓ | ✓ | ✓ |
As partículas da Sabrina seguem a mesma qualidade (`particles::Quality`).

### Custo (17/12, debug, sem janela, 1280x720, 300 quadros, M5 Max com outros builds rodando)
Cena `projects/luz`: sol com sombra, 4 tochas e 1 spot com sombra e piscando, 37 objetos. Quadro p50 em ms
e pico de memória do processo. "base" = mesma cena sem o componente visual.

| | baixa | média | alta |
|---|---|---|---|
| base | 4,5 ms · 199 MB | 4,4 ms · 216 MB | 13,6 ms · 307 MB |
| Dia | 4,5 · 194 | 6,0 · 210 | 15,8 · 304 |
| Pôr do sol | 3,6 · 196 | 6,0 · 213 | 15,7 · 306 |
| Noite | 4,6 · 200 | 4,9 · 213 | 14,9 · 305 |
| Retrô | 3,9 · 199 | 6,1 · 214 | 15,6 · 307 |

O visual custa ~1,5 a 2 ms. O mais caro são as **sombras de lâmpada**: 4 tochas com sombra custam ~9 ms e
~90 MB, porque cada uma desenha a cena 6 vezes. Por isso elas só existem na alta.

Fotos (alta): `docs/img/efeitos/{dia,por_do_sol,noite,retro}_alta.jpg`; baixa: `por_do_sol_baixa.jpg`;
sol movido de lado: `sol_alvo_direita.jpg` e `sol_alvo_esquerda.jpg` (a sombra troca de lado).

### Falta / limites
- ~~A atmosfera fica clara demais~~: resolvido na fase 2, item 29 (seção "Céu físico sem clarear demais").
- A cúpula do degradê tem 800 m de raio: o que estiver mais longe que isso some atrás do céu.
- Prévia do visual na aba Cena e os campos do inspetor: Fernanda (`visual::camera` é pública para a câmera do editor).

## Luzes que se revezam (siren) e estilo fim de tarde (Júlio), 17/12
- **Revezamento**: `flicker: "siren"` faz duas piscadas rápidas por ciclo. Duas luzes no mesmo objeto, uma com
  `flicker_offset: 0` e outra com `0.5`, se revezam e nunca acendem juntas (sinalizador, alarme, aviso de perigo).
  A malha com brilho (`emissive`) no mesmo objeto da luz pisca junto, com um material só dela. No script:
  `light_flicker(id, 1, 1.6, "giroflex")` (aceita também `"siren"`).
- **Fim de tarde**: estilo `fim_de_tarde` do visual (sol às 16,9, dourado, brilho 0,15). `set_visual("fim_de_tarde")`
  leva o sol junto. Para um caminho longo ficar no sol, gire o sol (rotação Y) para ele se pôr no sentido do caminho.
- **Custo** (debug, sem janela, 1080x1920, cena `testes/luz` `giroflex`, p50): sem as luzes 6,3/5,8 ms (média/alta),
  com as duas luzes 4,5/6,4 ms. A diferença fica dentro do ruído, e a memória não muda (~223 MB). São 2 luzes sem sombra.
- Fotos: `docs/img/efeitos/giroflex_vermelho.jpg` e `giroflex_azul.jpg`.

Receita (dois filhos de um objeto qualquer, aqui `sinalizador`):
```json
{"id": "luz_vermelha", "parent": "sinalizador", "position": [-0.35, 1.12, -0.2],
 "components": {"mesh": {"shape": "box", "size": [0.45, 0.14, 0.25], "color": "#ff2a2a", "roughness": 0.3, "emissive": 30},
   "light": {"kind": "point", "color": "#ff2a2a", "intensity": 150000, "range": 14,
     "flicker": "siren", "flicker_speed": 1.6, "flicker_amount": 1.0, "flicker_offset": 0.0}}},
{"id": "luz_azul", "parent": "sinalizador", "position": [0.35, 1.12, -0.2],
 "components": {"mesh": {"shape": "box", "size": [0.45, 0.14, 0.25], "color": "#2a5bff", "roughness": 0.3, "emissive": 30},
   "light": {"kind": "point", "color": "#2a5bff", "intensity": 150000, "range": 14,
     "flicker": "siren", "flicker_speed": 1.6, "flicker_amount": 1.0, "flicker_offset": 0.5}}}
```
Cena: `"sky": "gradient"`, `"horizon_color": "#f3d2a6"`, `"fog_start": 30`, `"fog_end": 140`, `"ambient_from_sky": true`;
sol `time_of_day: 16.9`; câmera com `"visual": {"preset": "fim_de_tarde"}`.

## Qualidade no editor (Júlio), 17/12
O jogo rodando na aba Jogo usa a qualidade **média** (`QualityLevel::editor()`); `FORJA_QUALITY=high` pede a alta.
O jogo exportado no Mac continua na alta e o celular na média.
Medida: cena de estresse do `forja bench` (1500 objetos, 600 corpos, 300 scripts), `forja run` desenhando todo
quadro a 900x1600, sem janela nem vsync, 600 quadros, mediana de 5 rodadas intercaladas, com outros builds rodando
no Mac (ruído de ±0,4 ms). "Resto" = quadro menos scripts e física, ou seja, quase só o desenho.

| Release | quadro médio | p95 | resto | memória |
|---|---|---|---|---|
| alta (MSAA 4x, sol 2048, 2 cascatas) | 5,14 ms | 6,72 | 3,35 | 207 MB |
| média (sem MSAA, sol 1024, 2 cascatas) | 4,77 | 6,32 | 3,09 | 206 MB |
| baixa (sem MSAA, sol 1024, 1 cascata) | 4,57 | 6,00 | 2,89 | 205 MB |
| baixa sem sombra nenhuma | 4,56 | 6,10 | 2,84 | 206 MB |

Debug (3 rodadas): alta 5,39 / p95 7,29 → média 5,30 / p95 6,89.
Conclusão: no M5 Max, sombra, MSAA e bloom pesam pouco: alta → média tira ~0,4 ms, e a sombra do sol com 1
cascata quase não custa. FXAA no lugar do MSAA custa o mesmo que o MSAA (testado), então a média fica sem
suavizar bordas. O grosso do quadro é CPU: scripts, física, extração e egui (André e Dev Senior).

## Reflexo do céu nos metais (Júlio), 17/12

Pedido da Lara: Cromado, Ouro e Prata da biblioteca saíam cinza e foscos no `forja run`, porque não havia nada para
refletir. Agora a câmera ganha um reflexo do céu (`envmap.rs`): um cubo de 32 px por lado, pintado com as cores do
céu da cena (alto, horizonte e um chão escuro), usado só no especular. A parte difusa é preta, então paredes, chão
e plástico ficam com a mesma luz de antes. O cubo só é repintado quando a cor do céu muda (hora do dia, `set_visual`),
e nada roda por quadro. Funciona na qualidade média e na alta; a baixa fica como antes. `FORJA_X_SEM_REFLEXO=1` tira,
só para medir.

Prova: `testes/materiais`, cena `metais` (céu padrão, esferas com Cromado, Ouro, Prata, Cobre e Plástico da
biblioteca). Foto `docs/img/efeitos/reflexo_ceu.jpg`: em cima sem reflexo, embaixo com reflexo.

| debug, alta, 300 quadros desenhando todos, mediana de 5 rodadas (Mac com carga 13 a 14) | sem reflexo | com reflexo |
|---|---|---|
| `metais` (5 esferas) | 0,56 ms | 0,57 ms |
| `muitos` (30 luminárias) | 0,62 ms | 0,64 ms |

A diferença é de 0,01 a 0,02 ms, dentro do ruído. A memória sobe 24 KB (o cubo).

## Material por parte do modelo, item 4 (Júlio), 17/12

Peça genérica (AGENTS.md). Substitui o `paint` de carro, que saiu da engine. Componente `materials` no objeto
de um modelo ou de uma forma: a chave é o nome do nó ou do material no .glb (sem ligar para maiúscula e acento),
e `"*"` vale para todas as partes (numa forma simples, só existe `"*"`). Não há nenhuma lista de nomes fixos na
engine. Cada parte recebe um `MaterialSpec` (`forja_core::material`), com campos opcionais: `color`,
`metallic`, `roughness`, `clearcoat`, `clearcoat_roughness`, `emissive`, `emissive_color`, `opacity`, `texture`
e `unlit`. O campo vazio fica como veio do modelo, e a parte pelo nome vale por cima do `"*"`. A biblioteca de
materiais da MATERIAIS.md (Caio) usa o mesmo formato.

- **Script:** `set_material(id, parte, #{...})` junta os campos e `reset_material(id, parte)` volta ao original.
  Troca na hora, sem recarregar o modelo.
- **Luzes:** são componentes normais (objeto filho com `light`); o script liga com `tween(id, "intensity", ...)`.
- **LEVE:** só trabalha quando o componente muda ou o modelo termina de carregar. Partes com a mesma origem e
  os mesmos campos dividem o material.
- **Depois (item 5, shader do projeto):** máscara de cor e camadas de imagem por cima do material.

Prova neutra: `testes/materiais`, uma luminária gerada por `gerar.py` (base, haste, cúpula, lâmpada, vidro).
A cena `main` troca 6 aparências em 4,5 s (foto `docs/img/efeitos/materiais_partes.jpg`). As cenas `muitos`
(30 luminárias com materiais, 10 com luz acesa) e `muitos_sem` (as mesmas, sem materiais nem luzes) medem o custo.
O teste `material::tests` roda `set_material` e `reset_material` no `forja run`, sem erros.

| 30 luminárias, debug, qualidade alta, 300 quadros, mediana de 5 rodadas (Mac com carga 18) | Média | Mediana |
|---|---|---|
| Sem materiais | 1,38 ms | 1,38 ms |
| Com materiais e 10 luzes | 1,55 ms | 1,30 ms |

A diferença fica abaixo de 0,2 ms e dentro do ruído, longe da meta de +1 ms. A medida em release fica para
quando o Mac estiver com menos builds rodando.

## Shader do projeto, peça 5 (Júlio), 17/12

Peça genérica (`PECAS_GENERICAS.md`, item 5). Um arquivo `.wgsl` da pasta do projeto vira o material do objeto
(a forma ou todas as partes do modelo): componente `shader` com `path` e `params`. O arquivo escreve só
`fn surface(s: Surface, p: Params) -> vec4<f32>`; a Forja monta o resto em volta (`forja_core::shader::compose`):
a entrada, os parâmetros, a névoa e o tonemapping da câmera.

- **Entrada (`s`):** `position`, `normal`, `uv`, `view` (direção para a câmera), `camera`, `time`, `sun_dir`,
  `sun_color` (já com a exposição), `ambient`, `screen` e `quality` (0 baixa, 1 média, 2 alta). Ajudas:
  `forja_light(s, cor, brilho)`, `forja_noise(v2)` e `forja_hash(v2)`.
- **Parâmetros:** uma linha de comentário por parâmetro, `// @param velocidade float = 1 0..4 Texto de ajuda`
  (tipos `float`, `color`, `vec2`, `vec3` e `vec4`; até 16). No inspetor, cada um aparece com o nome, a ajuda e o
  controle do tipo: com faixa vira barra, cor vira cor, vetor vira X Y Z. A cena grava só o que difere do padrão.
  No script, `set_shader_param(id, nome, valor)` aceita número, `"#rrggbb"`, lista ou `position(id)`, e escreve só
  o valor (pode ser todo quadro).
- **Opções do arquivo:** `// @blend` deixa transparente pelo alfa, `// @double_sided` desenha os dois lados e
  `// @no_shadow` tira a sombra.
- **Erro:** o `check` (CLI, MCP, aba Problemas) compila o arquivo com o naga (feature `shader_check`, só no
  editor e no CLI) e mostra `arquivo:linha:coluna` do arquivo do usuário. Com o jogo rodando, o objeto fica xadrez
  rosa e preto e o Console mostra a linha; os outros objetos seguem normais. O Jogar recusa cena com erro, como
  nos scripts.
- **Tempo real:** salvar o `.wgsl` (editor, IA pelo `script_write` ou outro programa) troca o shader na hora,
  parado ou rodando. Cada arquivo tem um lugar fixo de shader, e todos os objetos com ele dividem o pipeline.
- **Exemplos neutros (nenhum embutido no jogo):** `pulse` (cor que pulsa), `water` (ondas, reflexo do céu e
  espuma na borda), `sky` (degradê, nuvens e estrelas, numa esfera em volta da câmera), `reflection` (poça ou chão
  molhado), `sparkle_paint` (pintura com brilho em pontinhos) e `see_through` (abre em volta de um ponto que o
  script manda, para folhagem ou parede entre a câmera e o personagem). Ficam em
  `crates/forja_core/library/shaders`; o menu Exemplos do componente copia para `shaders/` do projeto.
- **IA:** `script_write` também grava `.wgsl` e devolve os parâmetros ou o erro com linha e coluna. O guia do MCP
  explica o formato.

Prova neutra: `testes/shader`. A cena `main` mostra os seis exemplos e uma esfera comum (`prova.json`); a cena
`erro` troca um objeto para `shaders/quebrado.wgsl` com o jogo rodando (`prova_erro.json`) e o relatório mostra
`quebrado.wgsl:6:23`. Foto `docs/img/efeitos/shader_projeto.jpg`: em cima a vitrine, embaixo o xadrez de aviso. O inspetor com a água
(`docs/img/efeitos/shader_inspetor.jpg`) mostra os oito parâmetros do arquivo, cada um no controle do tipo.
Testes: `shader::tests` (cabeçalho, valores, montagem, erro na linha certa, os seis exemplos compilam),
`inspector::tests::shader_mostra_os_parametros_do_arquivo` (olhar não muda a cena; exemplo copiado vira arquivo) e
`wgsl::tests` (salvar o arquivo monta de novo; no `forja run`, parâmetro pelo script, nome errado e arquivo com
erro aparecem com a linha).

| 200 objetos, debug, alta, 1280x720, 300 quadros desenhando todos, 3 rodadas (Mac com carga 39) | p50 | média |
|---|---|---|
| Material comum (`muitos_sem`) | 0,92 a 0,98 ms | 2,0 a 3,3 ms |
| Shader do projeto, 4 exemplos misturados (`muitos`) | 0,94 a 0,98 ms | 1,6 a 1,9 ms |
| Mesma cena, qualidade baixa | 0,96 ms | 2,0 ms |

A diferença fica dentro do ruído. Carregar a cena também não muda (23 a 66 ms nas duas). Memória: 272 bytes de
uniform por objeto. Conferir um `.wgsl` custa 0,5 ms por arquivo (`forja check`, debug) e só acontece quando ele
muda. Compilação: o naga já vinha no Bevy (mesma versão, o `Cargo.lock` ganhou só a ligação com o `forja_core`),
então nenhuma crate nova é compilada.

### Falta / limites
- ~~O shader não recebe sombra~~ e ~~sem textura nos parâmetros~~: feitos na fase 2, item 28 (seção abaixo).
- No jogo empacotado (player sem o naga), um arquivo com erro some em vez de ficar xadrez; o `check` do build
  barra antes.
- Medida em release fica para quando o Mac estiver com menos builds rodando.

## Shader do projeto com sombra e textura, fase 2 item 28 (Júlio), 17/12
- **Sombra do sol:** `s.shadow` (1 no sol, 0 na sombra) vem do mesmo mapa de sombra do material comum, com as
  cascatas e o filtro da qualidade. A `forja_light` já usa, então `water`, `reflection` e os arquivos que chamam
  ela escurecem sozinhos. Só lê a sombra o arquivo que usa (`forja_light` ou `.shadow` no texto): os outros não
  pagam nada.
- **Textura nos parâmetros:** `// @param pedra texture = textures/pedra.png Ajuda` (ou `= white`), até 4 por
  arquivo, fora dos 16 números. O arquivo lê com `tex_pedra(uv)` ou `tex_pedra_level(uv, nivel)` (este vale dentro
  de `if` que depende do pixel). A imagem repete nas bordas e é a mesma na memória para todos que usam. Na cena o
  valor é o caminho; no inspetor, escolha de arquivo (vazio = "Sem imagem", branca); no script,
  `set_shader_param(id, "pedra", "textures/outra.png")` troca a imagem (a antiga fica na tela até a nova carregar).
  Imagem que não existe: aviso `shader_texture` em Problemas, Console com o parâmetro, e o objeto fica xadrez rosa e
  preto (o jogo segue). Vale também no jogo empacotado, quando a imagem falha ao carregar.
- **`@no_shadow`** agora tira também a sombra recebida (céu, vidro).
- **Exemplo novo:** `textured` (imagem repetida, tinta, sol, sombra e ambiente, e uma máscara de dados
  `brilho_mapa` que diz onde o sol brilha), ponto de partida para chão e parede.
- **Imagem de dados (`linear`):** `// @param relevo texture linear = textures/relevo.png`. Relevo, máscara, normal
  map e ruído são números, não cores: o shader recebe o valor gravado no arquivo. A Bevy não carrega o mesmo
  arquivo de dois jeitos (a segunda pedida ignora o jeito, bevy#11111), então a imagem é uma só, e o runtime anota,
  quando ela chega, se a placa lê como cor (PNG de 8 bits) ou não (cinza de 16 bits); só nas de cor o shader desfaz a
  conversão (bits em `forja_values[16].y`). Custo: uma conta por leitura, só nas imagens `linear`.
  Prova: `prova_dados.json` (relevo, cinza 16 bits) e `prova_dados8.json` (tábuas, 8 bits), cenas `dados` e
  `dados8`: mesma imagem lida como dado (esquerda) e como cor (direita), sem luz nem tonemapping. Valor que chegou ao
  shader, tirado da foto, contra o arquivo:

  | imagem, ponto | arquivo | `linear` | sem `linear` |
  |---|---|---|---|
  | tábuas 8 bits, (0,75; 0,75) | 0,584 | 0,591 | 0,305 |
  | tábuas 8 bits, (0,3; 0,6) | 0,627 | 0,631 | 0,352 |
  | relevo 16 bits, (0,75; 0,75) | 0,318 | 0,319 | 0,319 |
  | relevo 16 bits, (0,3; 0,6) | 0,055 | 0,058 | 0,056 |

  Foto `docs/img/efeitos/shader_dados.jpg` (em cima o relevo, embaixo as tábuas).

Prova: `testes/shader`, plano `prova_textura.json` na cena `textura` (piso de tábuas e parede de tijolos com o
`textured`; o pilar e a bola, de material comum, fazem sombra nos dois; o cubo azul começa sem imagem e o script
troca para tijolos; com o jogo rodando entra um cubo com imagem que não existe). Foto
`docs/img/efeitos/shader_textura_sombra.jpg`: em cima o quadro 10, embaixo o 55 (imagem trocada pelo script); à
esquerda o xadrez, e o relatório traz `parametro 'imagem': imagem 'textures/nao_existe.png' nao existe`. Na foto, a parede na
sombra do pilar fica em (79, 32, 6) contra (205, 107, 59) no sol; o piso na sombra da bola, (84, 47, 3).
Testes: `shader::tests::textura_no_parametro` e `textura_e_sombra_compilam`, mais o inspetor
(`shader_mostra_os_parametros_do_arquivo` agora abre o `textured` e confere a escolha de imagem).

| 200 objetos, **release**, alta, 1280x720, 300 quadros desenhando, 5 rodadas intercaladas (Mac com carga ~11) | p50 (faixa) | p50 mediana | p95 mediana |
|---|---|---|---|
| Material comum (`muitos_sem`) | 1,84 a 2,99 ms | 2,16 ms | 3,03 ms |
| 4 exemplos misturados, com sombra onde usa `forja_light` (`muitos`) | 1,30 a 3,14 ms | 2,24 ms | 3,13 ms |
| Todos com `textured`: imagem 512x512 e sombra (`muitos_tex`) | 1,19 a 3,17 ms | 2,22 ms | 2,84 ms |

A diferença fica dentro do ruído (+0,06 a +0,08 ms na mediana; a faixa de cada um cobre a dos outros). Em debug,
3 rodadas, tinha dado 1,92-2,41 / 2,38-2,63 / 2,33-2,56 ms. Medida: `python3 testes/shader/medir_release.py` (forja run com
`FORJA_PLAYER=target/release/forja_player`, uma rodada passa pelas 5 cenas antes da próxima). Memória: as duas imagens da cena
(512x512) uma vez só, ~2 MB na placa; nada por objeto além dos 272 bytes do uniform. Celular: igual em todas as
qualidades (a sombra segue a do sol: na baixa, uma cascata de 1024), como o material comum.

Falta: sombra de lâmpada e holofote no shader (só o sol); imagem de parâmetro do shader não entra na compressão ASTC
do build (fica PNG); a névoa e o reflexo nos metais ainda usam as cores do degradê, não as do céu físico (item 29).

## Céu físico sem clarear demais, fase 2 item 29 (Júlio), 17/12
A atmosfera (céu físico da Bevy, só na qualidade alta) saía branca acinzentada. A causa não era a exposição: o
céu físico é somado por cima da cor de fundo, e o fundo era a cor do horizonte, clara. Somado, tudo ficava perto
do branco, e baixar a exposição só deixava o cinza mais escuro (medido: -1, -2 e -3 de exposição continuavam
cinza). Agora, com a atmosfera ligada, o fundo é preto de dia e o céu é só o físico: azul em cima, claro no
horizonte, com o mesmo sol de ~9000 lux e sem mexer na exposição dos objetos (o chão e as casas ficam iguais ao
degradê). Com o sol no horizonte (o sol da Forja apaga perto dele), o céu físico some; aí o fundo ganha a cor do
crepúsculo do degradê, entrando aos poucos conforme o sol desce, sem pulo com a hora andando. Não há correção
automática de exposição: o campo Exposição vale como antes, por cima.

| céu no alto da foto (RGB) | antes | depois |
|---|---|---|
| Dia, câmera olhando o caminho | (179, 185, 192) cinza | (120, 155, 187) azul |
| Dia, câmera olhando 35° para cima | (175, 184, 192) | (72, 111, 153) |

Brilho médio da foto inteira (0 a 255), `python3 prova_horas.py` em `testes/luz` (alta, 640x360):

| hora | Degradê | Atmosfera antes | Atmosfera agora |
|---|---|---|---|
| 6 h | 51,7 | — | 29,2 |
| 12 h | 146,9 | céu cinza (foto antes) | 140,8 |
| 18 h | 49,6 | — | 29,2 |
| 22 h | 40,5 | — | 43,6 |

Sem o fundo do crepúsculo, 6 h e 18 h davam 10 (céu preto). Foto `docs/img/efeitos/atmosfera_horas.jpg`: em cima o
degradê, embaixo a atmosfera, às 6, 12, 18 e 22 h. Mais `atmosfera_antes.jpg`, `atmosfera_depois.jpg` (cena
`atmosfera`, dia) e `atmosfera_tarde.jpg` (cena `atmosfera_tarde`). Teste: `visual::tests::fundo_da_atmosfera_so_no_crepusculo`.
Custo: só a cor de fundo mudou (calculada junto com o céu, quando a hora anda), nada novo por quadro. Medido em
release (alta, 1280x720, 300 quadros desenhando, 5 rodadas intercaladas com as do item 28, cena `testes/luz`):
degradê p50 7,32 a 9,48 ms (mediana 7,95, p95 9,90), atmosfera 7,82 a 8,85 ms (mediana 8,23, p95 9,58). A
atmosfera em si (tabelas de luz e o passe do céu) custa ~0,3 ms na mediana; a mudança do item 29 não muda nada. Celular: continua degradê na média e na baixa.
Falta: a névoa por distância e o reflexo nos metais ainda usam as cores do degradê (horizonte), não as do céu
físico; num cenário com névoa forte, o horizonte do céu e a névoa podem não casar.

## Partículas, rodada 2 (Sabrina), 17/12
Pedido do usuário: "vamos implementar tudo" (as 8 melhorias propostas).
- **Fogo e fumaça animados**: a imagem dos desenhos prontos passou a 8x4 (1024x512, gerada pelo motor). Fumaça,
  fogo e bola de fogo têm 8 quadros cada, tocados ao longo da vida da partícula, com mistura entre dois quadros
  (sem salto). A chama é uma língua que ondula e afina; a fumaça se enrola e se desfaz.
- **Leve**: longe da câmera sai menos (cheio até 25 m, um quarto a 60 m, nada depois de 120 m). Fora da tela
  sai um quarto e não monta o desenho nem ordena. Sem câmera ativa (teste) vale tudo.
- **Vento**: `settings.wind` e `set_wind(x, y, z)`. O ar puxa a velocidade no plano; a queda não muda.
- **Respingo**: faísca que bate no chão se parte em duas menores; gota respinga.
- **Fumaça com luz de verdade**: conta a luz do próprio efeito (fumaça do fogo e da explosão fica laranja) e
  a sombra do sol (um raio por emissor; atrás de um prédio, sol a 25%).
- **10 estilos novos** (hoje na biblioteca de dados, ver abaixo): impact, flash, sparkle, magic, heal, snow,
  leaves, fireflies, mist, smoke_jet. Desenhos novos: folha, estrela de quatro pontas e anel. O anel fica deitado
  no chão. Vaga-lume e estrelinha piscam.
- **Macio em qualquer objeto**: com `DepthPrepass` na camera (so qualidade alta, quem liga e o André no
  visual), o desenho le a profundidade da cena e some macio em parede, veículo e prédio. Sem ela, fica o macio so
  no chao. O anel deitado no chao fica de fora. Prova: cena `macio` da vitrine, com e sem.
- **Galeria com miniaturas no editor**: pronta (Sabrina, F26), veja "Galeria de partículas" abaixo.

## Efeitos viram dados (Sabrina), 17/12
Regra da engine genérica (AGENTS.md): nenhum efeito com nome mora no código.
- **Formato**: `particles/<nome>.particles.json` no projeto, `{"aliases": [...], "layers": [{...}, ...]}`. Cada
  camada tem todos os campos do `particles`, inclusive os que antes eram escondidos: `on_floor`, `delay`,
  `on_hit` ([camada, n]), `blink`, `flat`, `follow`, `bolt`, e os genéricos novos `emit_from` (object, wheels,
  wheel_slip, contacts), `rate_by_speed` (m/s da taxa cheia) e `inherit` (0 a 1 da velocidade do objeto).
- **Na cena**: `{"preset": "<nome>"}` usa o arquivo; os campos escritos junto mudam só a camada principal. O nome
  vale sem acento e sem maiúscula, e pelos `aliases` do arquivo (`emit(id, "explosao")`).
- **Onde procura**: primeiro em `particles/` do projeto, depois na biblioteca (`crates/forja_core/library/particles/`,
  22 efeitos com nomes genéricos). O editor copia da biblioteca para o projeto ao escolher; até lá, vale a da
  biblioteca, e as cenas antigas continuam abrindo (`tire_smoke` é apelido de `low_smoke`).
- **Carregamento**: editor lê a pasta do disco ao abrir; `forja run` e celular carregam a pasta inteira
  (`load_folder`) antes da cena, porque a cena usa os nomes.
- **Biblioteca**: fire, smoke, sparks, dust, rain, explosion, water, impact, flash, sparkle, magic, heal, snow,
  leaves, fireflies, mist, lightning, low_smoke (rodas que derrapam), smoke_jet, flame_jet (jato preso que segue o
  objeto), contact_sparks (pontos de contato deslizando), ground_glow (manchas deitadas que seguem o objeto).
- **Prova**: `testes/particulas`, cena `contato` (veículo raspando em duas paredes: faíscas de contato, brilho no
  chão, jato e um efeito do próprio projeto, `fumaca_rapida`, que sai pela velocidade) e cena `raio`.
- **Custo**: igual ao de antes (mesma simulação; só mudou de onde vêm os valores). Carregar 22 efeitos: < 1 ms.

## Galeria de partículas (Sabrina, F26), 17/12
Desenho da Yasmin (`docs/DESENHO_FASE2.md`, seção 26); código em `crates/forja_editor/src/panels/efeitos.rs`.
- **Dados no arquivo do efeito** (o jogo não usa nenhum destes): `names {pt, en}`, `description {pt, en}` (uma
  linha), `category` (`fire_smoke`, `sparks_impact`, `weather`, `magic_glow`, `ground_light`; outro valor ou sem
  valor cai em "Outros") e `thumbnail` (imagem do projeto mostrada na galeria). Os 22 da biblioteca têm nome,
  descrição e grupo.
- **Inspetor**: "Estilo" com "Ver todos" à direita; grupos "Do projeto" e "Biblioteca" com no máximo 2 linhas de
  quadradinhos de 56; passou disso, o último lugar vira "+N" e abre a janela. O efeito em uso sempre aparece.
  Efeito do projeto ganha o campo **Miniatura** (escolhe uma imagem do projeto e grava `thumbnail` no arquivo).
  Escolher da biblioteca copia para `particles/` e avisa no Console ("fire copiado para particles/").
- **Janela "Efeitos de partículas"**: 680 de largura, altura fixa na abertura (80% da tela, até 600), busca com
  foco (nome PT/EN, nome do arquivo, apelidos e descrição, sem acento), "Do projeto" e as 5 categorias, cartões de
  112 em 5 colunas com nome e descrição, check no efeito em uso. Setas andam, Enter aplica, ⌘F volta à busca, Esc
  fecha. Clicar aplica e fecha (um passo de desfazer).
- **Miniaturas**: 22 do Codex em 224 px (`assets/particulas/ORIGEM.md`). Efeito sem imagem mostra o ícone de
  brilho apagado; nada desenhado por código.
- **LEVE**: nada anima. A imagem só é lida quando o cartão aparece e é reduzida ao tamanho da tela antes de ir para
  a placa (112 px no inspetor, 224 na janela); sai da memória no quadro seguinte ao que a galeria some.
  Medida (teste `janela_parada_nao_pede_quadro_e_abre_rapido`, 30 efeitos): inspetor **0,86 → 0,43 MB** (antes as
  18 imagens de 112 sempre carregadas; agora só as 9 que aparecem); janela aberta 0,96 MB com 5 cartões à vista
  (no máximo 4,2 MB com tudo rolado), abre em ~5 ms, e **aberta e parada não pede quadro** (cursor da busca sem
  piscar, barra de rolagem parada invisível). Fechou: 0 MB.
- **Prova**: `FORJA_FOTOS=pasta cargo test -p forja_editor fotos_da_galeria_de_particulas` (inspetor e janela vazia,
  com "fog" e sem resultado, em PT e EN); testes `secoes_e_busca`, `duas_linhas_e_o_mais`,
  `miniatura_propria_no_arquivo`, `toda_a_biblioteca_tem_miniatura` e o do core
  `biblioteca_tem_grupo_e_projeto_pode_ter_imagem`.
- **Não entrou**: animar o quadrado ao passar o mouse (critério F26 da Lara). O desenho aprovado pela Yasmin é parado
  (LEVE) e não há folha de quadros do Codex para cada efeito; fica para quando houver.

## Profundidade da cena para partículas macias (André), 17/12
Na qualidade **alta**, as câmeras do jogo ganham `DepthPrepass` (`visual::camera`); a câmera da aba Cena só com
`FORJA_QUALITY=high`. Média e baixa ficam sem (celular, LEVE). A profundidade chega ao shader das partículas pelo
bind group da view (`SetMeshViewBindGroup<0>`, chave `DEPTH_PREPASS`/`MULTISAMPLED`), sem bind group próprio.
`FORJA_X_SEM_PREPASS=1` tira, só para medir.

Custo: `forja run` desenhando todo quadro a 900x1600, sem janela, 600 quadros, alta, debug, 5 rodadas intercaladas,
mediana, com outros builds rodando (ruído de ±0,3 ms):

| Cena | sem prepass (média / p95) | com prepass (média / p95) | diferença pareada | memória |
|---|---|---|---|---|
| vitrine `macio` (Sabrina) | 1,56 / 1,99 ms | 1,73 / 2,17 ms | +0,14 ms | 217 MB nos dois |
| exemplo com veículos (fora do repositório) | 2,15 / 2,54 ms | 2,11 / 2,51 ms | +0,02 ms (ruído) | 261 MB nos dois |

Com o prepass, a névoa e a fumaça da cena `macio` param de cortar reto na caixa e na parede.


## Luz assada (peça 30, 17/12/2026, André)
Recurso opcional: só paga quem marca objetos `static` e uma luz `baked`; cena sem `luz/` fica igual (os sistemas não rodam).
Assar: `forja_assar <projeto> <cena>` (ou o botão do editor), 4 núcleos, determinístico; o bairro levou 1,4 s.
`forja run` em release, 600 quadros, 3 rodadas alternadas:

| Cena `testes/luz_fixa` (257 blocos fixos, sol assado) | p50 | p95 | Malhas | Sombras desenhadas | Memória |
|---|---|---|---|---|---|
| Luz em tempo real (sem `luz/`) | 1,5 a 2,9 ms | 2,4 a 3,4 ms | 102 | 24 | 173 MB |
| Luz assada (3 MB em `luz/bairro/`) | 2,6 a 3,2 ms | 3,3 a 3,9 ms | 102 | 0 | 185 MB |

No Mac custa ~0,5 ms de CPU no preparo; o ganho esperado é na GPU do celular, ainda sem prova no aparelho. Pelo `FORJA_PERF`, a diferença é o preparo do render (`r_preparar` 0,92 -> 1,41 ms). Estado: pronto, opcional;
falta prova no aparelho.
