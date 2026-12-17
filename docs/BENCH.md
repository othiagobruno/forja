# Medidas de desempenho (docs/TEMPO_REAL.md §2)

Dono: Thaís (QA). Tabela "antes" de 16/12/2026, na main `c247dc5` mais a suíte `bench`. Cada linha
nova de "depois" entra numa coluna ao lado, com o commit.

## Como medir
```sh
# Editor (abre uma cópia da Ilha; a janela não pode estar em uso por outro teste)
FORJA_EDITOR_SUITE=bench FORJA_EDITOR_TEST=/tmp/saida target/debug/forja_editor projects/ilha
# cada medida sai como "MEDIDA {...}" e em /tmp/saida/manifest.json (campo bench)
# Runtime sem janela, cena de estresse
target/debug/forja bench            # 1500 objetos, 600 corpos, 300 scripts, 600 quadros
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
| Entrar no modo Jogar (Ilha) | < 150 ms | 20 ms (5–121) | dentro |
| Parar e voltar a editar (Ilha) | < 100 ms | 8 ms (3–26) | dentro |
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
1. **CPU parado em 164%.** O editor aberto na Ilha, sem ninguém mexer, gasta mais de um núcleo e meio. Conferi por fora com `ps` num editor normal, sem teste: 15,6 s de CPU em 10 s. A meta é < 2%, e isso gasta bateria do notebook o tempo todo. É o primeiro ponto a investigar: algo redesenha ou trabalha sem parar, mesmo com `desktop_app`.
2. **A IA leva cerca de 316 ms para aparecer.** O editor parado acorda a cada 300 ms (`request_repaint_after`) e só lê o disco quando já se passaram 330 ms. O valor fica preso nesse ritmo; o watcher com `notify` e o hub resolvem.
3. **Com o jogo rodando nada entra.** Nem o script salvo nem a mudança da IA chegam ao jogo: o `poll()` para fora do modo Editar. É exatamente o que o hub e o runtime ao vivo vão mudar.
4. **Quadro p95 de 10 a 12 ms com 1500 objetos,** acima dos 8 ms. A média passa, mas os picos aparecem (máx 71 ms sem janela).
5. **Comparação com o Unity:** não houve, porque falta um projeto equivalente do usuário. Valem as metas absolutas.

Arquivos das rodadas: `manifest.json` de cada uma e os logs em
`/Users/thiago/OpenBot/Agents/agent-6cd56f8d-42c9-4a2d-82d4-8a291c24cca6/bench/`.
