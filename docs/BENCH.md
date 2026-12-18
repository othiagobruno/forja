# Medidas de desempenho (docs/TEMPO_REAL.md §2)

Dono: Thaís (QA). Tabela "antes" de 16/12/2026, na main `c247dc5` mais a suíte `bench`. Tabela "depois" e
comparação com o Unity também de 16/12/2026, mais abaixo.

## Como medir
```sh
# Editor (abre uma cópia de `testes/basico`; a janela não pode estar em uso por outro teste)
FORJA_EDITOR_SUITE=bench FORJA_EDITOR_TEST=/tmp/saida target/debug/forja_editor testes/basico
# cada medida sai como "MEDIDA {...}" e em /tmp/saida/manifest.json (campo bench)
# Runtime sem janela, cena de estresse
target/debug/forja bench            # 1500 objetos, 600 corpos, 300 scripts, 600 quadros
# Prova de escala (80 modelos, 900 texturas, 250 sons), release; --editor mede tambem na janela
scripts/bench-midia.sh
# APK: duas vezes seguidas na mesma cópia (a 2ª é a incremental)
target/debug/forja -p <cópia> build android
```
- **Relógio:** a suíte roda dentro do editor, depois do `work` de cada quadro.
- **Ação da pessoa** (abrir, Jogar, Parar): acorda a janela como um clique faria.
- **Mudança de fora** (IA, disco): não acorda nada; vale o ritmo real do editor parado, que redesenha a cada 300 ms e lê o disco a cada 330 ms.
- **Rodadas:** 5 rodadas, e a tabela usa a mediana. Abrir, Jogar e Parar têm 5 medidas por rodada.
- **Máquina:** Apple M5 Max, 18 núcleos, 48 GB, macOS 27.2.1. A janela fica no monitor de 144 Hz.
- **Build:** perfil dev (`opt-level` 1 no Forja, 3 nas dependências). A versão release seria mais rápida.

## Antes (16/12/2026)
| Ação | Meta | Hoje (mediana; faixa) | Situação |
|---|---|---|---|
| Abrir o app já com o projeto | < 1 s | 494 ms (265–655) | dentro |
| Reabrir projeto | < 1 s | 10 ms (9–40) | dentro |
| Entrar no modo Jogar (`testes/basico`) | < 150 ms | 20 ms (5–121) | dentro |
| Parar e voltar a editar (`testes/basico`) | < 100 ms | 8 ms (3–26) | dentro |
| Mudar valor no inspetor com o jogo rodando | próximo quadro | bloqueado ("Pare o jogo para editar") | não existe |
| Salvar script → efeito no jogo rodando | < 100 ms | não acontece (5 de 5: nada em 3 s) | não existe |
| Mudança da IA (MCP) → visível no editor | < 100 ms | 316 ms (12–327) | fora (3x) |
| Mudança da IA (MCP) → visível no jogo rodando | < 100 ms | não acontece (5 de 5) | não existe |
| Mudança salva → celular/emulador | < 300 ms | não existe (só por build) | não existe |
| Trocar imagem → atualizada | < 200 ms | 264 ms (181–303) | fora |
| **Editor parado, CPU** | **< 2%** | **164% (97–201%)** | **muito fora** |
| Abrir a cena de 1500 objetos | - | 63 ms (47–69) | - |
| Editor com 1500 objetos (janela acordada) | 60 fps, quadro < 8 ms | 126 fps, média 7,9 ms, p95 11,9 ms | fps ok; p95 fora |
| Entrar no Jogar com 1500 objetos | < 150 ms | 29 ms (25–49) | dentro |
| Jogo com 1500 objetos (no editor) | 60 fps, quadro < 8 ms | 131 fps, média 7,6 ms, p95 10,3 ms | fps ok; p95 fora |
| Parar com 1500 objetos | < 100 ms | 22 ms (14–52) | dentro |
| `forja bench` sem janela (1500/600/300) | quadro < 8 ms | média 7,55 ms, p50 6,65, p95 11,44, máx 71; scripts 1,67 ms, física 2,61 ms | média ok; p95 fora |
| Build APK, cópia nova / incremental | < 45 s | 91 s / 12 s | incremental dentro |
| App iOS | < 70 s | ~67 s (medida do Mateus, não refiz) | dentro |

## O que chama atenção
1. **CPU parado em 164%.** O editor aberto em `testes/basico`, sem ninguém mexer, gasta mais de um núcleo e meio. Conferi por fora com `ps` num editor normal, sem teste: 15,6 s de CPU em 10 s. A meta é < 2%, e isso gasta bateria do notebook o tempo todo. É o primeiro ponto a investigar: algo redesenha ou trabalha sem parar, mesmo com `desktop_app`.
2. **A IA leva cerca de 316 ms para aparecer.** O editor parado acorda a cada 300 ms (`request_repaint_after`) e só lê o disco quando já se passaram 330 ms. O valor fica preso nesse ritmo; o watcher com `notify` e o hub resolvem.
3. **Com o jogo rodando nada entra.** Nem o script salvo nem a mudança da IA chegam ao jogo: o `poll()` para fora do modo Editar. É exatamente o que o hub e o runtime ao vivo vão mudar.
4. **Quadro p95 de 10 a 12 ms com 1500 objetos,** acima dos 8 ms. A média passa, mas os picos aparecem (máx 71 ms sem janela).
5. **Comparação com o Unity:** feita depois, num projeto novo em `/tmp` (seção abaixo).

Arquivos das rodadas: `manifest.json` de cada uma e os logs em
`/Users/thiago/OpenBot/Agents/agent-6cd56f8d-42c9-4a2d-82d4-8a291c24cca6/bench/` (antes) e `bench2/` (depois e Unity).

## Depois (16/12/2026, noite) e Forja × Unity

**Forja:** main entre `4af20c8` e `8db7ea0`, com trabalho em andamento dos colegas (hub, editar jogando), perfil dev.
3 rodadas da suíte `bench`, mediana. "Abrir desde o lançamento" usa `FORJA_BENCH_LAUNCH_MS` (hora em que o processo
foi lançado), igual ao que foi medido no Unity.

**Unity:** 6000.6.3f1, projeto NOVO `/tmp/unity-bench/Estresse` criado com `-batchmode -createProject` (nenhum
projeto do usuário foi aberto). Pipeline Built-in, opções padrão: Play com domain reload, Android com IL2CPP e ARM64.
A licença já estava ativa; não pediu login. A cena é gerada por script de editor (`BenchRunner.Generate`) com as
mesmas contas do `forja_core::bench`: 1500 objetos, 600 corpos (caixa/esfera com Rigidbody), 300 cilindros girando
por script (`Spin.cs`, igual ao `spin.rhai`) e 600 enfeites. O Unity não tem cone; os enfeites são cápsulas sem
colisor. Luz direcional com sombra suave. As medidas rodam dentro do editor (`BenchRunner.cs`, máquina de estados
por arquivos), 5 vezes cada, mediana.

| Ação (cena de estresse, salvo dito) | Forja antes | Forja depois | Unity 6000.6.3f1 | Quem ganha |
|---|---|---|---|---|
| Abrir o app já com o projeto (desde o lançamento) | 494 ms¹ | 321 ms (290 sem o lançamento) | 3,7 s (1ª vez, fria: 7,4 s) | Forja, ~11x |
| Criar projeto novo | - | - | 19,7 s (batch) | - |
| Entrar no Jogar | 29 ms | 25 ms | 990 ms (967–1050) | Forja, ~39x |
| Parar e voltar a editar | 22 ms | 12 ms | 95 ms (88–105) | Forja, ~8x |
| Salvar script → efeito, editando | - | (o script só roda no Jogar) | 1,8 s de recompilação (1,7–2,1) | Forja |
| Salvar script → efeito, com o jogo rodando | não acontece | 51 ms, sem reiniciar o jogo | 1,9 s, recompila e recarrega | Forja, ~37x |
| Mudança da IA (MCP) → editor / jogo rodando | 316 ms / não acontece | 5 ms / 5 ms | sem equivalente nativo | Forja |
| Trocar imagem → atualizada (`testes/basico`) | 264 ms | 62 ms | não medido | - |
| Editor parado, CPU | 164% | 204% (179–252); depois do `6bc4b0c`: **~1% (0,0–2,2)** | 1,9% | empate (ver abaixo) |
| Jogo com 1500 objetos, quadro médio / p95 | 7,6 / 10,3 ms (131 fps) | 7,1 / 9,8 ms (141 fps)² | 3,3 / 3,6 ms (304 fps) | Unity, ~2x |
| Editor com 1500 objetos, quadro médio / p95 | 7,9 / 11,9 ms | 6,9 / 8,3 ms (144 fps)² | não medido (Scene view) | - |
| `forja bench` sem janela, média / p95 | 7,55 / 11,44 ms | 5,5 / 6,3 ms (scripts 1,4, física 2,0) | - | - |
| APK, primeira vez | 91 s (`testes/basico`) | 68 s (`testes/basico`) | 57 s (estresse, 118 MB) | Unity, um pouco |
| APK de novo, sem mudança | 12 s | 12 s | 1,7 s | Unity, ~7x |
| APK depois de mudar um script | - | 7–8 s³ | 20,7 s (28 s o processo todo) | Forja, ~3x |

1. "Antes" sem a hora do lançamento (só até a primeira tela pronta); a coluna "depois" tem as duas.
2. Rodadas com 94–144 fps: a janela está presa ao monitor de 144 Hz (6,9 ms), então o Forja não mostra mais que isso.
   O Unity mediu o jogo com o `unscaledDeltaTime` do próprio jogo, sem esse teto. Uma rodada do Forja teve p95 de 29 ms
   (outro cargo compilava em paralelo); as outras duas ficaram em 8–10 ms.
3. Com o build do Mateus (cargo-ndk) rodando em paralelo; sem ele deve cair, não subir.

**Condições que pesam a favor de um ou de outro**
- O Forja estava em perfil dev (`opt-level` 1). O Unity é um motor compilado em release. No quadro com 1500 objetos,
  parte da diferença é isso; o release do Forja precisa ser medido antes de concluir.
- O APK do Forja é de `testes/basico` (cena pequena); o do Unity é da cena de estresse. O tempo de APK quase não depende da cena
  nos dois (é compilar e empacotar), mas não é a mesma cena.
- O Unity tem domain reload ligado (padrão). Desligado, o Jogar do Unity cai bastante, mas aí o estado estático não
  zera; medimos o padrão, que é o que a pessoa usa.
- Mesma máquina (Apple M5 Max), mesmo dia, uma ferramenta por vez, exceto onde a nota 3 diz.

**Resumo**
- O Forja já ganha com folga em tudo que é ciclo de trabalho: abrir (~11x), Jogar (~39x), Parar (~8x), mudar script
  com o jogo rodando (51 ms contra 1,9 s) e APK depois de mudar script (7–8 s contra 21 s).
- **CPU parado:** era ~200% contra 1,9% do Unity. Resolvido no `6bc4b0c` (André): agora ~1%, no nível do Unity.
- O Forja perde em **quadro com 1500 objetos** (~2x) e no **APK sem mudança** (12 s contra 1,7 s: o Unity percebe que
  nada mudou e pula quase tudo).

## Editor parado depois do `6bc4b0c` (16/12/2026, noite)
`scripts/leve.sh` (perfil dev), 6 rodadas, uma janela por vez (sem o `make dev` aberto):

| Rodada | CPU média (pior amostra de 2 s) | Memória |
|---|---|---|
| 1 | 8,8% (81%)¹ | 438 MB |
| 2 | 0,0% (0,1%) | 299 MB |
| 3 | 1,1% (10%) | 444 MB |
| 4 | 1,1% (10%) | 302 MB |
| 5 | 2,2% (21%) | 306 MB |
| 6 | 0,1% (0,1%) | 304 MB |

1. Outro agente abria e fechava janelas do editor ao mesmo tempo.

- **CPU:** mediana ~1%, dentro da meta de 2%. Sobram picos isolados de 10–21% numa amostra de 2 s, em 3 de 6
  rodadas: algo ainda acorda de vez em quando (talvez a conferência de disco a cada 2 s, ou o fim de uma animação).
- **Memória em dois patamares:** ~300 MB em 4 rodadas e ~440 MB em 2, sem mudar nada entre elas. Explica a diferença
  297 × 432 MB que está no LEVE.md. A meta é < 250 MB; o dono é o André.
- `forja run` 600 quadros: pico de 107–111 MB (meta < 150 MB).

Arquivos do Unity: `bench2/unity/` (results.jsonl, logs de criação, abertura, rodada e build; scripts C# usados).

## Custo de reabrir o app no Mac (`thrift::lean`, 16/12/2026)
No Mac, o editor e o player se reabrem uma vez com `MallocSpaceEfficient=1`, para o sistema devolver a memória
liberada. Medido **sem abrir janela**, perfil release, rodadas alternadas, mediana:

| O quê | Com a reabertura | Sem a reabertura | Diferença |
|---|---|---|---|
| Editor, do lançamento até começar o `main` (40 rodadas) | 11,8 ms (10,5–14,1) | 7,0 ms (6,2–8,1) | **+4,8 ms** |
| `forja_player`, `testes/basico` carregado e 1 quadro, sem placa de vídeo (20 rodadas) | 48,3 ms | 40,5 ms (opção em 0) | **+7,8 ms** |

Limite combinado: 50 ms. **Falta:** "Abrir o app já com o projeto" com `FORJA_BENCH_LAUNCH_MS`, com e sem a opção.
Essa medida abre janela e espera o Mac ficar livre.

## Rodada de 17/12/2026 (Rodrigo)

**Forja:** main em `d6ac2aa`, perfil dev, mesma máquina. Outros builds do time rodando em paralelo (load ~10),
com prioridade normal. Unity: números de 16/12 (seção acima), não remedido.

| Medida | 16/12 noite | 17/12 | Unity 6000.6.3f1 |
|---|---|---|---|
| Abrir o app já com o projeto | 321 ms | 381 ms (1 medida; abrir de novo: 7 ms) | 3,7 s |
| Entrar no Jogar (mediana de 5) | 25 ms | 19 ms | 990 ms |
| Parar e voltar a editar (mediana de 5) | 12 ms | 7,8 ms | 95 ms |
| Salvar script → efeito, jogo rodando | 51 ms | 62 ms | 1,9 s |
| Mudança da IA → editor / jogo rodando | 5 / 5 ms | 3,4 / 2,9 ms | — |
| Trocar imagem → atualizada | 62 ms | 56 ms | — |
| Editor parado, CPU (`make leve`, 20 s) | 204% | **0,1%** (footprint 296 MB) | 1,9% |
| Editor com 1500 objetos, quadro médio / p95 | 6,9 / 8,3 ms | 7,1 / 9,2 ms (144 Hz) | — |
| Jogo com 1500 objetos no editor, médio / p95 | 7,1 / 9,8 ms | 6,9 / 7,4 ms (144 Hz) | 3,3 / 3,6 ms |
| `forja bench` sem janela, média / p95 (3 rodadas) | 5,5 / 6,3 ms | **2,3 / 3,3 ms** (scripts 0,5, física 0,75) | — |
| APK, primeira vez (cópia nova de `testes/basico`) | 68 s | 68,5 s | 57 s |
| APK de novo, sem mudança | 12 s | **5,1 s** | 1,7 s |
| APK depois de mudar um script | 7–8 s | **5,0 s** | 20,7 s |

Notas:
- A CPU do editor parado medida pela suíte `bench` do selftest (135%) não vale: a suíte roda um passo por
  quadro e mantém o editor acordado. A medida certa é o `make leve` (editor sozinho, 20 s parado).
- O APK foi só gerado, numa cópia em /tmp; nada foi instalado nem aberto em celular ou emulador.
- Depois desta tabela (17/12, Mateus): APK de novo sem mudança **0,03 s**, depois de mudar um script **0,6 s**
  e depois de trocar uma imagem **0,6 s**, sem o Gradle. Medido 3 vezes cada; veja PIPELINE_BUILD.md §11c.
- Arquivos: `/tmp/forja-bench-0046/manifest.json` e `log.txt`; logs do APK em `/tmp/apk-*.log`.

## Scripts e física com 1500 objetos (17/12/2026, Dev Senior)
`forja bench --frames 800`, sem janela e sem teto, 7 rodadas intercaladas (antes e depois na mesma hora, com outros
builds rodando). Mediana, em ms:

| | quadro p50 | p95 | scripts | física |
|---|---|---|---|---|
| release, antes | 2,18 | 3,16 | 0,48 | 0,67 |
| release, depois | **1,65** | 2,93 | 0,42 | **0,41** |
| debug, antes | 2,42 | 3,42 | 0,53 | 0,78 |
| debug, depois | **1,61** | 2,87 | 0,39 | **0,43** |
| release, 10 mil objetos: antes → depois | 3,72 → **2,99** | 4,96 → 4,20 | 1,41 → 1,25 | 1,44 → **0,78** |

- **Contatos que ninguém ouve:** objeto com script girando encostado no chão recalculava o contato a cada passo (0,3 ms),
  mesmo sem `on_collision`. Agora o par só entra na conta se um dos dois é dinâmico ou tem `on_collision`.
- **Leitura dos scripts:** objeto usado e movido era lido duas vezes, e a busca por nome usa uma conta mais rápida.
- Os 600 corpos dormem de verdade (`bodies_awake` no relatório, 0 depois de ~2,5 s). `physics_parts_ms` separa a
  física em árvore, pares, contatos e solver.
- **Linhas de execução:** 1 a 3 em vez de 18 deram p50 5 a 25% menor nesta cena; com 3000 corpos acordados, 3 ou mais
  empata com 18. Ainda não mudamos o padrão: falta medir desenhando.

## Jogo com 1500 objetos em modo final, desenhando (17/12/2026, Rodrigo)
Main em `7cf4fce`, `cargo build --release -p forja_cli`, roteiro do Júlio (`forja run` na cena de estresse, 600 quadros,
desenha todo quadro a 900x1600, sem janela nem vsync), 5 rodadas intercaladas por qualidade. Mac ocupado (load ~10).

| Qualidade | quadro médio (mediana) | p95 | scripts | física | memória |
|---|---|---|---|---|---|
| média (a do editor) | **3,79 ms** (3,15–3,97) | 5,24 | 0,46 | 0,64 | 206 MB |
| alta | 3,78 ms (3,56–4,15) | 5,50 | 0,47 | 0,62 | 207 MB |
| Unity 6000.6.3f1 (16/12) | 3,3 ms | 3,6 | - | - | - |

Antes (Júlio, mesma medida, antes das melhorias de física e scripts do Dev Senior): média 4,77 ms, alta 5,14 ms.
A diferença para o Unity caiu de ~2x (com o teto de 144 Hz) para ~15%. O p95 ainda é maior que o do Unity.
Falta: medir na janela do editor com o Mac livre, com as chaves do André (abaixo).

## Chaves de teste do jogo com 1500 objetos (17/12/2026, André)
Ajustes atrás de chave, desligados por padrão até a medida provar o ganho (`crates/forja_runtime/src/perf.rs`, `switches`):

| Chave | O que muda |
|---|---|
| `FORJA_X_RETIDO=1` | Todo objeto com malha ganha `NoCpuCulling`: a visibilidade só é revista quando ela muda (o Bevy 0.20 guarda numa tabela, no mundo principal e na fila do render), e o corte pela câmera fica com a placa. |
| `FORJA_X_SEM_INDIRETO=1` | Câmeras com `NoIndirectDrawing`: lotes montados na CPU, sem o passo de computação na placa. Compara o custo de `r_preparar`. |

`scripts/bench-chaves.sh` roda a suíte `bench` só na cena de estresse (`FORJA_BENCH_SO_QUADROS=1`), em debug e em
release, com cada chave (base, retido, sem_indireto, ambos), 3 rodadas intercaladas, e grava `tabela.md` e
`tabela.json` na pasta de saída. `--so-build` compila antes da janela; `--sem-build` só mede (~6 min); `--tabela DIR`
remonta a tabela. Precisa da janela do editor livre na frente e de ninguém compilando.

## Rede de caminhos e multidão (17/12/2026)

`testes/caminhos`, versão release num Mac, sem janela, 1800 quadros (a multidão: mediana de 5
rodadas no antes e depois, de 3 na tabela; o cenário: de 3; o mapa grande: 1 rodada, com 79 ms no quadro em que a cena abre).

| Cena | Quadro p50 | p95 |
|---|---|---|
| Só o cenário (12 x 12 quarteirões) | 0,59 ms | |
| + 60 veículos com física e 100 pessoas | 0,96 ms | 1,1 ms |
| A mesma multidão em 40 x 40 quarteirões (11 vezes mais cenário) | 1,01 ms | 1,1 ms |

A vez onde a rua cruza a calçada não mudou o custo (0,91 ms antes e depois) e levou os contatos entre veículo e
pessoa de 29 (semente 1) para 0 (10 sementes), em 60 s. Para conferir os contatos:
`forja -p testes/caminhos run "$(cat testes/caminhos/prova.json)"`. Não medido em celular.

Curva sem cortar a calçada e resultado igual em toda compilação (60 veículos e 100 pessoas, mediana de 12 rodadas
intercaladas, carga de 14 a 18): p50 2,10 → 2,10 ms, p95 3,79 → 3,81 ms, 35,8 → 35,3 bilhões de instruções. Em 100
sementes, 0 contatos; a menor distância foi de 0,37 m. Antes, 5 de 60 sementes tinham contato.

## Veículo configurável e juntas (T7)

Mac, release, sem janela, 1800 quadros, `testes/veiculo` cena `muitos` (40 veículos com 4 rodas girando), mediana de 15
rodadas intercaladas. "Só o veículo" é a versão de antes mais esta peça; "depois" é a main do dia:

| | p50 | p95 | física por quadro | instruções da rodada inteira |
|---|---|---|---|---|
| antes | 1,21 ms | 1,85 ms | 0,23 ms | 16,0 bilhões |
| só o veículo | 0,99 ms | 1,81 ms | 0,23 ms | 15,8 bilhões |
| depois | 1,06 ms | 1,87 ms | 0,20 ms | 16,2 bilhões |

A primeira medição tinha dado p95 de 2,3 a 2,6 ms antes e de 3,1 a 3,9 ms depois, em três rodadas; com 15 a subida não se
repete. O Mac seguia ocupado (carga de 13 a 16, nunca abaixo de 5), por isso a coluna de instruções, que quase não muda
com a carga: as três versões ficam dentro da variação de uma rodada para outra.
Parte do modelo como objeto (`model_part`) só trabalha quando o modelo chega; depois não custa nada por quadro.

## Som (T9)

Mac, release, sem janela, `testes/som`, 30 s de jogo, 3 rodadas alternadas. No jogo a mistura roda na thread do som, não no
quadro; aqui o `run` a mede em `audio.mix_ms_total`.

| | mistura em 30 s | por quadro de 60 fps | memória do processo |
|---|---|---|---|
| nenhum som | 0 | 0 | 70 MB |
| 1 música de 3 min 12 s (OGG de 2,7 MB), lida aos poucos | 19 a 24 ms | 0,01 ms | 71 a 72 MB |
| 10 músicas dessas, trocando a cada 3 s | 23 a 27 ms | 0,02 ms | 72 a 73 MB |
| 200 laços com distância e abafado (32 somados, o resto só anda) | 437 a 457 ms (1,5% de um núcleo) | 0,25 ms | 71 a 72 MB |

Memória de uma música tocando: até 0,26 MB de som na fila. Antes, o arquivo inteiro ficava na memória (2,7 MB por música
dessas, todas as já tocadas); decodificada inteira seriam 32 MB. Na saída de som do Mac, muda, laço e música andaram
0,98 s em 1 s medido, sem falta de dados. Não medido em celular nem conferido de ouvido.

## Prova de escala: projeto grande com mídia (peça 18, 17/12/2026, Thaís)

`forja bench midia` gera um projeto com **80 modelos .glb, 900 texturas e 250 sons**, copiados dos arquivos reais
do repositório: texturas do Codex da biblioteca de materiais redimensionadas para 256 px (metade), 512 (30%), 1024 (15%) e
2048 (5%), sons do ElevenLabs de `testes/basico` e os modelos de `testes/materiais` e dos testes do runtime. São
609 MB de mídia em três cenas neutras, e cada cena usa a sua parte das texturas e dos sons, então o projeto inteiro
entra na conta:

- `pequena`: 200 peças, 10 modelos, 100 texturas, 27 sons
- `media`: 1000 peças, 40 modelos, 300 texturas, 84 sons
- `cheia`: 3000 peças, 80 modelos, 500 texturas, 139 sons

Para refazer depois de cada frente fechada, em release: `scripts/bench-midia.sh` (sem janela) ou
`scripts/bench-midia.sh --editor` (também abre a janela do editor, suíte `escala`). A tabela sai em `<pasta>/tabela.md`.
Memória = "peak memory footprint" do `/usr/bin/time -l` do macOS, que inclui o que a placa de vídeo usa.

Mac (M5 Max, 48 GB), release, main `ca84fc9` mais esta mudança, mediana de 3 rodadas de 300 quadros. Na hora, o Mac
tinha carga de 47 a 60 com builds dos outros agentes; o p95 do editor tem esse ruído.

Sem janela, com a placa de vídeo ligada (foto no último quadro). Correção de 17/12: o `run` só desenha perto das
fotos, então a carga e a memória abaixo valem, mas o quadro p50/p95 desta tabela é quase todo sem desenho. Desenhando
todo quadro (`"until": "false"`, como o `scripts/bench-midia.sh` faz agora), com o Mac em carga 12: base 3,1 / 4,5 ms,
pequena 3,5 / 4,9 ms, media 4,2 / 5,4 ms, cheia 5,2 / 7,5 ms (p50 / p95):

| Cena | Carga | Quadro p50 | Quadro p95 | Memória |
|---|---|---|---|---|
| `testes/basico` (base) | 310 ms | 2,43 ms | 7,25 ms | 585 MB |
| pequena | 472 ms | 1,56 ms | 5,77 ms | 782 MB |
| media | 751 ms | 1,80 ms | 5,03 ms | 1182 MB |
| cheia | 1090 ms | 2,37 ms | 5,99 ms | 1635 MB |

Checar o projeto inteiro: 8 ms. Ler as 3 cenas: 5 ms. Primeira carga com os shaders ainda não compilados: 7,7 a 11 s
(só na primeira vez no Mac; depois o macOS guarda os shaders e cai para 0,5 s).

No editor (janela 1440 × 900, vsync ligado; pico de memória da sessão: 1684 MB):

| Cena | Abrir a cena | Até a última textura | Entrar no Jogar | Parar | Editor média / p95 | Jogo média / p95 |
|---|---|---|---|---|---|---|
| pequena | 43 ms | 199 ms | 15 ms | 15 ms | 7,7 / 15,3 ms | 8,2 / 19,5 ms |
| media | 16 ms | 475 ms | 40 ms | 31 ms | 7,0 / 12,5 ms | 8,9 / 22,9 ms |
| cheia | 28 ms | 1059 ms | 65 ms | 29 ms | 8,4 / 17,3 ms | 8,8 / 20,8 ms |

Abrir o app com o projeto: 492 ms. "Abrir a cena" é a troca na tela; as texturas chegam depois, sem travar a janela.

Metas (confirmadas pelo Rodrigo, 17/12):

| Meta | Valor | Hoje |
|---|---|---|
| Abrir a cena com tudo carregado | < 2 s | ✓ 1,06 s na cheia |
| Entrar no Jogar | < 300 ms | ✓ até 65 ms |
| Quadro p95 sem janela (release) | < 16,7 ms | ✓ até 6 ms |
| Quadro p95 no editor | < 16,7 ms | ✓ 2,2 a 3,4 ms com o Mac livre (carga 4, 17/12 14:25; jogo na cheia: média 2,5, p95 3,4 ms); com carga 50 tinha dado 19,5 a 22,9 ms |
| Memória | acima da base; o número fixo sai depois da peça 17 (texturas comprimidas) | pequena +197 MB, media +597 MB, cheia +1050 MB |

**Por que a base dá 585 MB aqui e uns 110 MB no `make leve`:** são medidas diferentes, não é regressão. O
`make leve` roda `forja run` sem foto, então o jogo não liga a placa de vídeo, e lê o "maximum resident set size".
Esta prova tira uma foto no último quadro, o que liga a placa de vídeo, e lê o "peak memory footprint", que soma a
memória da placa. O mesmo `forja_player`, na mesma cena básica, em release (17/12, 3 rodadas iguais):

| | Memória residente (o que o leve lê) | Pico de footprint (o que esta prova lê) |
|---|---|---|
| sem desenhar (como no leve) | 80 MB | 22 MB |
| desenhando (como nesta prova) | 181 MB | 559 MB |

No meio da execução desenhando, o `footprint` do macOS mostra 306 MB, e 225 MB disso são memória da placa de vídeo
(alvos de desenho, sombras, pipelines), mais 144 MB que o sistema pode tomar de volta. O pico de 559 MB inclui a
subida (compilar e preparar os pipelines). Por isso a meta de memória daqui conta o que fica acima da base,
sempre com a mesma medida.

O que pesa é a textura sem compressão: a memória acima da base bate com largura × altura × 4 bytes de cada textura
da cena (cheia: cerca de 915 MB previstos, 1050 medidos). As 25 texturas de 2048 px são 5% da cheia e quase metade
da memória dela. Texturas comprimidas (peça 17) devem cortar de 4 a 8 vezes esse peso; a meta de memória faz mais
sentido depois delas, contada acima da base. Sons e modelos quase não aparecem: sem janela o som fica desligado, e
os modelos do repositório são pequenos (10 a 44 KB).

Não testado: celular (regra do usuário), som tocando na prova sem janela, modelos grandes (o repositório só tem
.glb pequenos para copiar), troca de cena pelo script com tudo isso carregado.

## Texturas comprimidas ASTC (peça 17, 17/12/2026, Mateus)

O build do Android grava as texturas de material em ASTC 4x4 (KTX2, `android.compress_textures`, padrão ligado). Para
medir no Mac, `FORJA_TEXTURAS=astc scripts/bench-midia.sh` deixa o projeto da prova de escala igual ao do app. É o
mesmo `forja_player` em release, com 3 rodadas de 300 quadros, e a memória é o "peak memory footprint":

| Cena | Memória PNG (MB) | Memória ASTC (MB) | Acima da base, PNG → ASTC | Carga PNG → ASTC (ms) |
|---|---|---|---|---|
| básica (sem textura) | 586 | 586 | 0 → 0 | 244 → 242 |
| pequena (100 texturas) | 783 | 661 | +197 → +75 | 343 → 326 |
| media (500) | 1184 | 752 | +598 → +166 | 596 → 390 |
| cheia (1500 com textura) | 1654 | 917 | +1068 → +331 (−69%) | 859 → 944 |

A conta das 900 texturas fecha com a medida: 1642 MB sem compressão e 411 MB em ASTC 4x4. A mídia no disco caiu de
609 para 445 MB. Comprimir as 900 levou 67 s na primeira vez (astcenc com 4 núcleos). Depois disso, só a textura que
muda é comprimida de novo. O quadro p50 subiu nas duas colunas, inclusive na cena básica sem textura (1,60 → 2,45 ms):
o Mac estava mais carregado na segunda rodada, e não é custo do ASTC. Em ASTC, a placa lê 4 vezes menos bytes por
textura.

## Telas parada e rolando (peça 1, 17/12/2026, André)
Cena `testes/telas` (janela com abas, lista de 80 itens com molde, campo, pausa), 600 quadros sem desenhar,
release, 5 rodadas intercaladas antes (2a51e2b) e depois (f6269fd), mediana. "Update" é a fase onde rodam os
sistemas das telas; "post" é o layout do Bevy.

| Caso | Quadro antes | Quadro depois | Update antes | Update depois |
|---|---|---|---|---|
| Tela parada | 1,50 ms | 1,21 ms | 0,12 ms | 0,09 ms |
| Lista rolando (8 arrastos) | 1,33 ms | 1,40 ms | 0,14 ms | 0,14 ms |

- Parada, as telas não fazem mais nada: layout, alvos de toque, lista, campo, abas, `ui_to` e transparência só
  rodam quando algo muda. O `Screen` só muda quando a janela muda de tamanho. Mesma cena com e sem as telas
  (depois): Update 0,08 contra 0,10 ms.
- O que sobra é do próprio Bevy, que refaz a pilha e a geometria dos nós de tela todo quadro: post 0,36 ms
  sem telas e 0,75 ms com elas (cerca de 100 nós). Para baixar isso, só com menos nós ou com o Bevy pulando o
  layout parado (não mexi no Bevy).
- Rolando, as linhas que continuam na vista só mudam de posição. A que sai guarda os nós e volta como a próxima
  que entra, trocando só os textos `{campo}`.
- Ruído alto nesta máquina (builds de outros rodando): rodadas isoladas foram de 1,1 a 2,9 ms.

## Cena montada pela câmera: prova do percurso (peça 20, Thaís)

A mesma prova de escala ganhou a cena `percurso`: uma faixa de 1200 × 56 m com 3600 peças (metade modelos, metade
caixas com textura). Texturas, modelos e sons ficam em ordem ao longo dela, e cada trecho usa os seus. A câmera anda
de ponta a ponta em 30 s de jogo (1800 quadros), sempre desenhando. `scripts/bench-midia.sh` mede, por rodada:

- FPS médio e quadro p95;
- maior quadro e em que segundo ele cai (`timing.per_second`, ligado por `FORJA_SERIE=1`);
- malhas que a câmera desenha por quadro (`timing.drawn` do André);
- memória acima da base ao longo do caminho, com amostras do `footprint` a cada 0,5 s. Com regiões, ela tem de subir
  e descer; sem elas, fica parada no máximo.

Rodada lado a lado (17/12, 12:52, release, Mac em carga 9 a 12, 1 rodada cada; números ainda com ruído):
"antes" é a main `3125dc4` mais só a contagem do `cull.rs`; "depois" é a main `15fe86a` (com o `db80f7c` do André).

| Binário, variação | FPS médio | Quadro p95 | Maior quadro | Malhas da câmera (média, máx) | Regiões (entraram / saíram, pior trabalho) | Memória acima da base, do 0% ao 100% |
|---|---|---|---|---|---|---|
| antes, sem regiões | 130 | 9,1 ms | 11,6 ms | 5385, 11295 | — | 1811 → 1806 MB, não solta |
| depois, sem regiões (com oclusão) | 125 | 9,4 ms | 14,8 ms | 5385, 11295 | — | 1823 → 1813 MB, não solta |
| depois, sem regiões, sem oclusão | 176 | 6,7 ms | 10,4 ms | 5385, 11295 | — | 1786 → 1782 MB |
| depois, regiões 64 m, carga 160 m | 217 | 5,7 ms | 8,3 ms | 1268, 1754 | 34 / 32, 2,15 ms | 1718 → 1715 MB, não solta |
| depois, regiões + dormir a 60 m | 225 | 5,5 ms | 8,2 ms | 1268, 1754 | 34 / 32, 2,13 ms (3464 dormindo) | 1717 → 1714 MB |

Depois do conserto da memória e da oclusão desligada por padrão (main `2a4d1ba`, 13:24, carga 13 a 16, 1 rodada):

| Variação | FPS médio | Quadro p95 | Malhas da câmera (média, máx) | Regiões (entraram / saíram, pior trabalho) | Imagens na memória (início / pico / fim) | Memória acima da base (início / pico / fim) |
|---|---|---|---|---|---|---|
| sem regiões | 124 | 9,6 ms | 5385, 11295 | — | — | 1813 / 1813 / 1808 MB |
| regiões 64 m, carga 160 m | 160 | 9,0 ms | 1221, 1705 | 34 / 32, 2,27 ms | 131 / 467 / 290 | 321 / 926 / 632 MB |
| regiões + dormir a 60 m | 184 | 8,0 ms | 1223, 1704 | 34 / 32, 2,18 ms | 131 / 467 / 290 | 325 / 858 / 708 MB |

Memória acima da base ao longo do caminho, com regiões (MB): 321, 514, 629, 773, 858, 856, 889, 926, 749, 774, 632
(de 0% a 100%, a cada 10%). Agora ela sobe e desce. Ela desce menos do que sobe porque o macOS demora a pegar de volta a
memória da placa, e porque os modelos animados ficam no cache de animação (`anim::Rigs`) enquanto a cena estiver
aberta (ressalva do André; metade das peças é modelo, e um dos dois .glb tem animação).

Com o `8fd422e` (a região do começo também sai, modelo animado sai do cache quando ninguém usa, quem sai antes de quem
entra; 14:10, carga 14, 1 rodada):

| Variação | FPS médio | Quadro p95 | Malhas da câmera (média, máx) | Regiões (pior trabalho) | Imagens na memória (início / pico / fim) | Memória acima da base (início / pico / fim) |
|---|---|---|---|---|---|---|
| regiões 64 m, carga 160 m | 168 | 8,4 ms | 1223, 1703 | 34 / 32 (2,31 ms) | 131 / 350 / 173 | 324 / 660 / 511 MB |
| regiões + dormir a 60 m | 190 | 7,8 ms | 1225, 1705 | 34 / 32 (2,24 ms) | 131 / 350 / 173 | 325 / 660 / 575 MB |

Ao longo do caminho, com regiões (MB, a cada 10%): 324, 515, 552, 576, 660, 636, 651, 574, 570, 647, 511. No meio do
caminho a memória fica num patamar (regiões entram e saem na mesma medida) em vez de crescer. Sem regiões: 1812 MB parados.

O maior quadro com carga de 16 a 19 variou entre 15 e 70 ms, em segundos diferentes a cada rodada: é ruído do Mac
carregado, não uma troca de região fixa. O trabalho de região por quadro ficou estável em 2,2 ms (prazo de 2 ms).

O que a prova mostra:
- As regiões cortam o que a câmera desenha em 4 vezes e a memória acompanha o caminho (de +1,8 GB parados para +0,3 a +0,9 GB).
- A oclusão custava cerca de 2,4 ms por quadro aqui; agora só liga com `settings.occlusion: true`.

Rodada oficial, Mac livre (17/12, release, 3 rodadas, mediana; "antes" às 14:18 com carga 7, "depois" às 14:22 com
carga 4; depois = main com o `8fd422e`):

| Binário, variação | FPS médio | Quadro p95 | Maior quadro | Malhas da câmera (média, máx) | Regiões (pior trabalho) | Imagens (início / pico / fim) | Memória acima da base (início / pico / fim) |
|---|---|---|---|---|---|---|---|
| antes, sem regiões | 181 | 7,6 ms | 11,7 ms | 5385, 11295 | — | — | 1805 / 1811 / 1805 MB |
| depois, sem regiões | 197 | 5,8 ms | 9,9 ms | 5385, 11295 | — | — | 1810 / 1814 / 1810 MB |
| depois, regiões 64 m, carga 160 m | 265 | 5,9 ms | 12,2 ms | 1219, 1703 | 34 / 32 (2,14 ms) | 131 / 350 / 173 | 358 / 660 / 510 MB |
| depois, regiões + dormir a 60 m | 267 | 6,1 ms | 11,1 ms | 1219, 1697 | 34 / 32 (2,13 ms), 3464 dormindo | 131 / 350 / 173 | 326 / 658 / 610 MB |

Com regiões: +47% de FPS sobre o "antes", 4,4 vezes menos malhas desenhadas, o maior quadro até 12 ms (sem pico
na troca de região) e um terço da memória, que sobe e desce no caminho. Dormir não muda o FPS aqui: as peças só
giram (script leve) e não têm física. Tabelas completas: `/tmp/thais-p20-antes/tabela.md` e
`/tmp/thais-p20-depois/tabela.md`.

Correções do André depois desta prova (17/12):
- Oclusão desligada por padrão, também na alta. Só liga com `settings.occlusion: true` numa cena que prove ganho.
- A carga pede só os arquivos de quem nasce com a cena (os que ficam sempre e as regiões perto, `region::first`).
  Cada região pede os dela ao entrar, e eles saem da memória quando ela sai. Na cidade de `testes/regioes` (uma
  textura por fileira), as imagens na memória ficavam em 39 → 39 → 39 (início, pico, fim). Agora ficam em
  20 → 39 → 31, e o teste `regioes_nascem_e_saem_pelo_caminho` confere isso.
- No primeiro quadro, a câmera recém-criada ainda estava em zero. Isso carregava o meio do mapa e soltava o começo
  à toa. Agora o motor espera a posição dela. Na cidade, as regiões que entraram caíram de 38 para 32, que é o
  caminho de verdade.
- Editor numa cena enorme (autoteste `regioes`, 8100 caixas, acima de `editor_limit` 5000): a abertura caiu de
  70 ms para 39 a 46 ms, e o motor fica com 2048 objetos em vez de 8100. Um objeto escolhido fora da vista carrega
  em 11 a 14 ms. Salvar com 75% da cena fora do motor grava as 8100 caixas, conferido no disco.

## Câmera na tela (`camera_view`, 17/12/2026, Renan)
Main em `2ecb74e`, versão release, `scripts/camera-view-bench.sh` (`testes/luz`, com sombras e 8 tochas, desenha
todo quadro a 1280x720, sem janela, 600 quadros). A camera_view fica num objeto a 40 m de altura, olhando para baixo,
redonda e ortográfica, com a imagem de 256 px. São 9 rodadas intercaladas. Cada rodada é comparada com a base da
mesma rodada. Mac ocupado (carga ~16, com 2 compilações na fila o tempo todo), então a faixa é larga.

| Variante | quadro p50 | média | p95 | a mais por quadro (mediana; faixa sem os 2 extremos) | redesenhos em 600 quadros |
|---|---|---|---|---|---|
| sem camera_view | 12,42 ms | 12,66 | 13,56 | - | 0 |
| camera_view padrão (10 por segundo) | 12,65 ms | 13,00 | 14,54 | **+0,32 ms** (−0,04 a 0,62) | 86 |
| camera_view com `fps: 0` (todo quadro) | 13,65 ms | 13,81 | 16,23 | +0,94 ms (0,77 a 2,79) | 602 |

- Cada redesenho custa ~0,9 ms, e quase tudo é desenho (a cena inteira de novo, com sombras). A parte de CPU da
  camera_view, fora do desenho, fica em 0,001 ms por quadro.
- No padrão de 10 por segundo, o custo fica perto da meta de 0,3 ms por quadro. Para gastar menos, use `fps` menor
  ou `resolution` menor. Quando a imagem está escondida ou a câmera do jogo está desligada, ela não desenha.
- Não medido: celular, a janela do editor e o Mac livre.

## 30 personagens animados no `forja run` (peça 31, 17/12/2026, Heitor)
Main em `fd1b282`, versão release, `scripts/bench-animacao.sh` (`testes/animacao`, desenha todo quadro a 1920x1080,
sem janela nem vsync, 600 quadros, com sombra). São 30 figuras com esqueleto de 16 ossos e pele (2 corpos
diferentes, animações de outro arquivo adaptadas ao corpo). 18 andam em roda movidas pelo script, 12 ficam paradas,
e todas trocam de conjunto de animações a cada 2,5 s (mistura de 0,2 s). 5 rodadas intercaladas, mediana. Mac
ocupado (carga ~11, com 2 compilações na fila).

| Cena | modelos animados | quadro médio (faixa) | p50 | p95 | esqueleto | IK | scripts | memória |
|---|---|---|---|---|---|---|---|---|
| `trinta_vazio` (só chão, luz e câmera) | 0 | 1,45 ms (1,42–1,56) | 1,37 | 1,81 | - | - | 0,04 | 191 MB |
| `trinta` | 30 | **1,85 ms** (1,73–2,40) | 1,79 | 2,24 | 0,15 | - | 0,12 | 205 MB |
| `trinta_ik` (IK nos dois pés de todas) | 30 | 1,91 ms (1,87–2,87) | 1,85 | 2,23 | 0,15 | 0,04 | 0,13 | 205 MB |

- **Meta de 60 fps (16,7 ms) cumprida com folga:** 30 personagens custam +0,40 ms por quadro e +14 MB. O pior p95
  (2,24 ms) fica em ~13% do orçamento.
- **Onde vão os 0,4 ms:** a animação de esqueleto do Bevy custa 0,15 ms (`skeleton_ms_avg`, novo no relatório do
  `run`). O resto se divide entre levar os ossos para o mundo, o script que move as 18 figuras e preparar as peles
  para a placa. Uma rodada com `FORJA_PERF=1` mostra o post +0,24 ms, o passo fixo +0,37 ms e o preparo do render
  +0,1 ms. Esse modo pesa mais que o normal, então os números servem só como proporção.
- **IK nos 60 pés:** +0,04 ms (raio até o chão em cada pé).
- **Como repetir:** `scripts/bench-animacao.sh` compila pela fila. `--sem-build` só mede. `BIN=` mede uma cópia do
  binário, para outra compilação não trocar o arquivo no meio da medida.
- **Não medido:** celular, a janela do editor e o Mac livre. A meta "no editor" (RECURSOS_JOGO.md) fica para a
  prova da Thaís (34).

## Shader do projeto com sombra e imagem, céu físico (itens 28 e 29 da fase 2, 17/12/2026, Júlio)
`forja run` desenhando todo quadro (foto no último), **release** (`FORJA_PLAYER=target/release/forja_player`), alta,
1280x720, 300 quadros, 5 rodadas intercaladas (cada rodada passa pelas 5 cenas), Mac com carga ~11 (outros builds).
Como repetir: `python3 testes/shader/medir_release.py 5` (compile antes o `forja_player` em release pela fila).

| Cena | p50 (faixa) | p50 mediana | p95 mediana |
|---|---|---|---|
| `testes/shader` `muitos_sem`: 200 objetos, material comum | 1,84 a 2,99 ms | 2,16 ms | 3,03 ms |
| `muitos`: os mesmos com 4 shaders do projeto, com sombra do sol | 1,30 a 3,14 ms | 2,24 ms | 3,13 ms |
| `muitos_tex`: os mesmos com `textured` (imagem 512x512 e sombra) | 1,19 a 3,17 ms | 2,22 ms | 2,84 ms |
| `testes/luz` `main`: céu degradê | 7,32 a 9,48 ms | 7,95 ms | 9,90 ms |
| `testes/luz` `atmosfera`: céu físico | 7,82 a 8,85 ms | 8,23 ms | 9,58 ms |

Dentro do ruído nos dois casos. Detalhe em docs/EFEITOS.md (itens 28 e 29).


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

## Pintar blocos 2D pela IA no MCP (F25, fase 2 item 25, 17/12/2026, Caio)
Teste `api::tests::mcp_paints_tiles_and_editor_follows` (`cargo test -p forja_cli --bin forja mcp_paints -- --nocapture`),
na cena neutra `testes/blocos`, perfil de teste (otimizado com depuração). Cada pedido é um `scene_edit` com `paint`:
grava a cena e o histórico, manda a mudança pela rede local ao hub do editor aberto, e o editor aplica na cópia dele.
O relógio pega tudo isso. 5 rodadas, mediana (faixa). Mac ocupado, com outras compilações na fila.

| Pedido (mapa de 200 × 50) | tempo do pedido |
|---|---|
| Lote de 220 casas (`cells`; o mapa de 16 × 6 cresce para 200 × 50) | 1,48 ms (1,36–1,67) |
| Área de 100 × 15 (`rect`) | 1,15 ms (0,95–1,21) |
| Balde no vazio, ~8 mil casas (`fill`) | 1,25 ms (1,16–1,39) |
| Apagar: balde de volta e 20 casas (`tile: -1`) | 1,05 ms (1,02–1,37) |
| Desfazer cada um dos 4 (`undo`, um passo por pedido) | 0,85 a 1,16 ms |

- **Meta < 100 ms cumprida com folga:** o pior pedido fica em ~1,7% da meta. O teste não tem limite de relógio. Ele
  confere que o editor vê o mesmo mapa que o disco depois de cada pedido e de cada desfazer.
- **LEVE, tamanho do pedido:** antes, a IA reescrevia o `map` inteiro no `upsert` (10.200 bytes para a área). Com
  `paint` são 46 bytes.
- **Memória do desfazer:** o histórico guarda o mapa antes e depois em cada pedido, 70 KB em 4 pedidos (~17 KB cada
  num mapa de 200 × 50). O histórico já tem teto de 100 passos e 4 MB.
- **Não medido:** o desenho na janela do editor (o quadro seguinte à chegada da mudança) e o celular.

## Inimigos sobre terreno (peça 32, 17/12/2026, Dev Senior)
`testes/terreno`, cenas `andar` (relevo de 400 x 400 m com paredões; 20 agentes `nav_agent` kinematic seguindo um alvo
que anda, cada um a 108–235 m dele, com voltas de 200 a 460 m) e `andar_grande` (1 x 1 km, 40 agentes a 120–300 m).
Release, sem janela, 5 rodadas intercaladas, mediana, carga do Mac de 10 a 13. `nav_ms` é novo no relatório do `run`:
tempo de achar caminho e andar por passo (média e o pior).

| Cena | | chegaram | sem caminho | quadro p50 | p95 | `nav_ms` médio | pior passo | instruções | memória |
|---|---|---|---|---|---|---|---|---|---|
| `andar` (90 s) | antes | 4 de 20 | 16 | 4,13 ms | 5,30 ms | 3,16 ms | 7,1 ms | 164 bi | 108 MB |
| | depois | **20 de 20** | 0 | **0,77 ms** | 3,21 ms | **0,37 ms** | 4,9 ms | 62 bi | 39 MB |
| `andar_grande` (90 s) | antes | 40 de 40 | 1 | 0,74 ms | 1,62 ms | 0,04 ms | 12,4 ms | 44,4 bi | 40 MB |
| | depois | 40 de 40 | 0 | 0,71 ms | 1,57 ms | 0,02 ms | 1,0 ms | 42,5 bi | 40 MB |
| 20 agentes a 60–110 m (40 s) | antes | 19 de 20 | 1 | 0,93 ms | 2,04 ms | 0,30 ms | 4,4 ms | 22,8 bi | 54 MB |
| | depois | 20 de 20 | 0 | 0,66 ms | 1,53 ms | 0,04 ms | 4,2 ms | 18,3 bi | 39 MB |

Nos 5 primeiros segundos de `andar`, quando os 20 procuram ao mesmo tempo: `nav_ms` 2,46 → 1,23 ms, pior passo
4,96 → 2,04 ms (4 rodadas).

**Na janela do editor** (suíte `andar`, `FORJA_EDITOR_SUITE=andar forja_editor testes/terreno`, release, carga ~7,
2 rodadas antes e 3 depois, sem contar a 1ª de aquecimento):

| | editor parado na cena | área de andar pronta (botão) | jogo, 5 s procurando | jogo, 20 s andando |
|---|---|---|---|---|
| antes | 1,8–1,9 ms | 65–67 ms | 2,0 ms (p95 3,8) | 2,0–2,1 ms (p95 4,4–4,5) |
| depois | 1,8 ms | 62–64 ms | **1,8 ms** (p95 3,0) | **1,8 ms** (p95 3,0) |

O que mudou:
- **Relevo lido direto da grade.** Altura e inclinação saem da imagem do terreno, sem raio. Onde a encosta é suave
  em volta do corpo, ele cabe sem teste de corpo. O teste de corpo contra o relevo também não funcionava antes:
  a física devolvia "não sei" e o corpo passava por dentro dos paredões.
- **Casas grandes para caminhos longos.** Uma busca com casas de 0,2 m parava em 60 mil casas (uns 50 x 50 m) e
  dizia "sem caminho". Agora tenta primeiro com casas de até 8 m, conferindo cada trecho reto, e as casas pequenas
  ficam para as passagens estreitas.
- **Alvo fora de alcance.** Antes, cada agente procurava de novo a cada 1 s para sempre, gastando o passo inteiro. Agora o
  agente olha em volta do alvo e tenta cada vez mais devagar, até 8 s. Se o alvo ou o cenário muda, tenta logo.
- **No máximo 4 começam a procurar por passo**, e o custo conta os testes de verdade. Por isso caiu o pior passo.
- Na área do botão, as placas acompanham a encosta.
- **Corpo dynamic:** os 20 também chegam, mas pode sair do chão ao passar correndo por cima de um morro (até 3,6 m
  de queda na prova), porque é física de verdade. O kinematic fica colado no chão: no máximo 0,21 m acima e 0,03 m
  abaixo do desenho.

Não medido: celular. As fotos da suíte e do `run` saíram pretas ou não foram gravadas: a tela do Mac estava dormindo.
Agentes ainda não desviam uns dos outros.

## Memória do `forja run`: 16/12 contra 17/12 (Thaís)
Pedido do Rodrigo: o `make leve` da Yasmin deu 112 MB no `forja run` (16/12: 101 MB). Comparação de 581d500 (medida de 16/12) com 2ea4c14
(main de 17/12), em cópias limpas (`git archive`), com o mesmo projeto (o `projects/ilha` de 16/12), rodadas intercaladas e o Mac com carga
10 a 14. RSS = pico de RSS do `/usr/bin/time -l`, o número do `make leve`. Footprint = peak memory footprint do próprio `forja_player`, que
roda embrulhado no `/usr/bin/time -l`.

| Perfil | RSS 581d500 | RSS 2ea4c14 | Footprint do player 581d500 | Footprint do player 2ea4c14 | Código (`__TEXT` do player) |
|---|---|---|---|---|---|
| release (5 rodadas) | 79,2 MB (78,2 a 80,8) | 81,8 MB (81,3 a 82,4) | 41,5 MB | **22,8 MB** | 65,7 → 74,0 MB |
| debug (4 rodadas) | 103,8 MB (102,5 a 105,2) | 106,6 MB (106,4 a 106,9) | 47,8 MB | **27,3 MB** | 93 → 104 MB |

- Os +11 MB não se repetem: o RSS sobe 2,6 a 2,8 MB, e só por causa do código. O código que fica de fato na memória foi de 33 para 37 MB.
  Isso é memória limpa, que o sistema descarta e relê do disco. O código cresceu com as funções novas somadas (rede com rustls, ring e
  webpki-roots, misturador de som, pacotes, idiomas, regiões); nenhum commit sozinho explica.
- A memória suja do player caiu à metade (Malloc Small 31 → 16 MB, Malloc Large 6 → 0). Gráficos não entram: o run sem fotos não usa
  memória de placa.
- O projeto `testes/basico` de hoje dá o mesmo que a ilha de 16/12 (106,9 MB em debug).
- Desde então o `scripts/leve.sh` mostra as duas linhas: o RSS (meta < 150 MB) e o footprint de pico do jogo (não subir da base acima).
  Primeira rodada em release com a linha nova: RSS 87 MB, footprint 23,3 MB.

