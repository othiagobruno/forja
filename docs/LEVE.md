# Forja leve: pouca CPU e pouca memória

16/12/2026. Dono: Rodrigo. Pedido do usuário: **"vamos focar em gastar pouca CPU e memória"**.
Isto vira a **frente 0** do ROADMAP: vem antes de tempo real, visual e recursos novos. Recurso novo
que piora estes números não entra.

## Como medir
`scripts/leve.sh` (ou `BIN=release scripts/leve.sh`): abre o editor numa cópia da cena básica (`testes/basico`) em /tmp, espera
15 s, mede 20 s parado e roda `forja run` de 600 quadros. Abre uma janela por ~35 s.

## Metas
| O quê | Hoje (16/12, perfil dev) | Meta |
|---|---|---|
| Editor parado, CPU | 171% → **0,1–0,7%** (6bc4b0c) ✓ | **< 2%** (0 quadros/s sem nada mudar) |
| Editor parado, memória | 308 MB; ~300 ou ~440 MB conforme a janela (Thaís, BENCH.md); FXAA (af79e08) e sombra 1024 parado (cef5eac): **footprint 294 MB** em debug, gráficos 122, malloc ~132; release ~288 MB (antes da sombra) | **< 250 MB** |
| Editor em segundo plano ou minimizado | redesenha | 0 quadros/s; jogo rodando cai para 10 quadros/s |
| Editor com o jogo rodando (cena básica) | preso a 144 Hz | 60 quadros/s por padrão (opção 30/60/120) |
| `forja run` 600 quadros, memória (RSS) | 107 → **101 MB** (Bevy só com o que o jogo usa, 6a522dd) ✓; 17/12: 106,6 MB debug, 81,8 MB release (+2,6 MB vindos só do código, que é memória limpa; BENCH.md "Memória do `forja run`") | **< 150 MB** |
| `forja run` 600 quadros, footprint de pico do `forja_player` (memória suja, a que o celular cobra) | 17/12 (2ea4c14): **27,3 MB** debug, **22,8 MB** release; em 16/12 eram 47,8 e 41,5 | **não pode subir da base de 17/12** |
| `forja mcp` / `forja live` parados | não medido | ~0% de CPU, < 40 MB |
| Jogo no celular | depois: o usuário pediu para não testar em emulador nem simulador agora | código pronto para teto de 60 quadros/s e parar em segundo plano; medir quando ele pedir |
| Histórico (`history.jsonl`) | cresce sem limite | limite por tamanho, painel da IA sem reler cenas inteiras |

Ordem do usuário (16/12, noite): **ninguém roda nada no celular** (simulador, emulador, aparelho,
`forja build ios|android`, `forja device`, adb, simctl) até ele pedir. Só `forja run` e o editor no Mac.

## Divisão
1. **André (runtime e editor parado):** fechar o editor parado (TextInputPlugin desligado e despertador
   do `repaint.rs`), tirar o `DIAG-TEMP` antes de commitar, viewport só renderiza quando algo muda,
   jogo no editor com teto de 60 quadros/s, segundo plano a 0/10 quadros/s, medir em release.
2. **Fernanda (painéis):** nenhum `request_repaint_after` sem condição. O painel da IA (500 ms sempre) só
   acorda com aviso do hub; o item de status do Gerar app (250 ms) só com build rodando; o aviso de
   arquivo excluído (1 s) só enquanto aparece. Animações de UI param quando terminam.
3. **Caio (núcleo, hub, MCP):** `history.jsonl` com limite e compactação; o painel da IA lê só o resumo
   (sem `timeline` com centenas de cenas inteiras na memória); hub, watcher e MCP sem thread em espera
   ocupada; medir `forja mcp` e `forja live` parados.
4. **Mateus (player e builds):** recursos do Bevy só os que cada binário usa (`default-features = false`
   no player, medir memória no `forja run` antes e depois; tamanho do APK só quando o usuário pedir o celular); no Android e no iPhone, parar de desenhar
   em segundo plano e teto de 60 quadros/s (só código e `forja run`; nada de emulador ou simulador até o usuário pedir).
5. **Dev Senior (assets e animação):** imagem e modelo carregados uma vez e compartilhados, descarregar
   o que saiu da cena, folhas de sprite e animações sem cópia por objeto.
6. **Rodrigo:** `scripts/leve.sh`, revisão de cada commit desta frente e a tabela "hoje" atualizada.

Cada commit desta frente diz no texto o número antes e depois (saída do `scripts/leve.sh`).

## Projetos grandes (pedido do usuário, 16/12 noite)
"Vamos focar mais no desempenho, principalmente em projetos grandes." Regra: **o custo de uma ação
depende do que mudou, não do tamanho do projeto.** Objeto parado não custa nada por quadro; editar um
objeto não relê, revalida, regrava nem remonta a cena inteira.

Projeto de medida (release, sem janela): cena de 10 mil objetos, 60 cenas de mil, 200 scripts. O gerador
é o `forja bench grande` (com `--keep pasta`, o projeto fica para outras medidas).

| O quê | Hoje | Meta |
|---|---|---|
| Scripts por quadro, 300 scripts, 20 mil objetos | 4,39 → **0,44 ms** (1.500 objetos: 0,34); quadro 6,49 → 2,27 ms ✓ | **< 1 ms**, quase igual com 1.500 ou 20 mil |
| `forja edit` de 1 objeto na cena de 10 mil | 690 → 140 ms na CLI (processo novo compila os 200 scripts); **~30 ms** no MCP, que fica aberto | **< 30 ms** |
| `forja check` do projeto todo | 2,5 s → **134 ms** ✓; depois de mudar 1 arquivo, 41 ms no MCP | **< 300 ms**; depois de mudar 1 arquivo, só ele (< 20 ms) |
| Histórico por edição | 3,6 MB e 21,5 ms → **~0,3 KB e 7,4 ms** (91ad0fe, 602fa57) ✓; desfazer 76 → 28 ms | **só o que mudou** (< 10 KB numa edição pequena) |
| Editor: mudar 1 objeto (inspetor, IA ou disco) → tela | não remonta mais: parte do motor 38 → **11 ms**; falta medir na janela | **< 16 ms**, sem remontar |
| Editor: desfazer | cópia da cena inteira | só a diferença |
| Editor: lista de objetos e painéis com 10 mil linhas | desenha tudo | só as linhas visíveis, < 2 ms |
| Abrir projeto com a cena de 10 mil | não medido | **< 1 s**, memória < 500 MB |
| Jogo com 20 mil objetos | não medido | 60 quadros/s (instâncias, corte fora da câmera, LOD) |

| Dono | Parte |
|---|---|
| Dev Senior | `forja bench grande`; scripts só olham objetos com script ou que mudaram (`script.rs`, `live.rs`, `spawn.rs`); `ops` e `validate` incrementais (edit e check); `Act::Show` do editor usa `live::apply` em vez de remontar |
| Caio | `history.jsonl` guardando só a diferença (JSON Merge Patch do `live`); painel da IA e desfazer da IA em cima disso |
| Fernanda | desfazer do editor sem copiar a cena; lista de objetos, arquivos e console desenhando só as linhas visíveis; `Doc::poll` sem revalidar tudo |
| André | desenho de 20 mil objetos (instâncias, corte, LOD) e física com muitos corpos parados dormindo |
| Mateus | build e `forja run` do projeto grande sem reler o que não mudou |
| Rodrigo | tabela "hoje" atualizada, revisão de cada commit |
