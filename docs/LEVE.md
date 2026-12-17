# Forja leve: pouca CPU e pouca memória

16/12/2026. Dono: Rodrigo. Pedido do usuário: **"vamos focar em gastar pouca CPU e memória"**.
Isto vira a **frente 0** do ROADMAP: vem antes de tempo real, visual e recursos novos. Recurso novo
que piora estes números não entra.

## Como medir
`scripts/leve.sh` (ou `BIN=release scripts/leve.sh`): abre o editor numa cópia da Ilha em /tmp, espera
15 s, mede 20 s parado e roda `forja run` de 600 quadros. Abre uma janela por ~35 s.

## Metas
| O quê | Hoje (16/12, perfil dev) | Meta |
|---|---|---|
| Editor parado, CPU | 171% → **0,1–0,7%** (6bc4b0c) ✓ | **< 2%** (0 quadros/s sem nada mudar) |
| Editor parado, memória | 308 MB; ~300 ou ~440 MB conforme a janela (Thaís, BENCH.md); FXAA (af79e08) e sombra 1024 parado (cef5eac): **footprint 294 MB** em debug, gráficos 122, malloc ~132; release ~288 MB (antes da sombra) | **< 250 MB** |
| Editor em segundo plano ou minimizado | redesenha | 0 quadros/s; jogo rodando cai para 10 quadros/s |
| Editor com o jogo rodando (Ilha) | preso a 144 Hz | 60 quadros/s por padrão (opção 30/60/120) |
| `forja run` 600 quadros, memória | 107 → **101 MB** (Bevy só com o que o jogo usa, 6a522dd) ✓ | **< 150 MB** e não pode subir |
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
