# Tempo real e desempenho

16/12/2026. Dono: Rodrigo. Pedido do usuário: "tudo deve ser feito em tempo real: desenvolver o
jogo em tempo real e atualizar o player em tempo real, de forma performática; ser pelo menos
5 vezes mais rápido que o Unity".

## 1. Princípio
**Nunca esperar.** Toda mudança (editor, IA pelo MCP, script, arquivo de imagem/som, configuração)
aparece em menos de um quadro no editor, no jogo rodando dentro do editor e no celular ou emulador
conectado, sem reiniciar, sem recompilar e sem perder o estado do jogo.

## 2. Metas (medidas pela Thaís no Mac do time, com a cena básica (`testes/basico`) e com a cena de estresse de 1500 objetos)
| Ação | Meta Forja | Hoje |
|---|---|---|
| Abrir projeto | < 1 s | medir |
| Entrar no modo Jogar | < 150 ms | medir |
| Parar e voltar a editar | < 100 ms | medir |
| Mudar valor no inspetor com o jogo rodando → visível | próximo quadro (< 16 ms) | hoje bloqueado ("Pare o jogo para editar") |
| Salvar script → efeito no jogo rodando, mantendo o estado | < 100 ms | medir |
| Mudança da IA (MCP) → visível no editor e no jogo | < 100 ms | ~330 ms (leitura do disco 3x/s) |
| Mudança salva → aparece no celular/emulador conectado | < 300 ms, sem build | não existe (só por build) |
| Trocar imagem/som/modelo → atualizado | < 200 ms | medir |
| Editor parado | < 2% de CPU | medir |
| Editor com 1500 objetos | 60 fps, quadro < 8 ms | medir |
| Build APK incremental / app iOS | < 45 s / < 70 s (só para publicar) | ~40 s / ~67 s |
Referência de comparação com o Unity (entrar no Play, recompilar script, ver no celular): a Thaís
registra os tempos de um projeto equivalente no Unity, se o usuário disponibilizar um, para provar o
"5 vezes mais rápido". Sem isso, valem as metas absolutas acima.

## 3. Arquitetura
```mermaid
flowchart LR
  ED[Editor] -- patch --> HUB[Live hub<br/>forja_core::live]
  MCP[IA via MCP] -- patch --> HUB
  FS[Arquivos no disco<br/>watcher] -- patch --> HUB
  HUB --> RT[Jogo no editor<br/>forja_runtime aplica sem reiniciar]
  HUB -- TCP na rede local / adb reverse --> PL[Player no celular<br/>modo dev]
```
- **Patch único**: toda mudança vira o mesmo JSON Merge Patch que o MCP já usa (cena, objeto,
  componente, script, arquivo). Um só caminho para editor, IA e celular.
- **Watcher de arquivos** no lugar da leitura 3x/s (crate `notify`, aprovada pelo CTO), com debounce de 30 ms.
- **Runtime aplica patch ao vivo**: cria/remove/altera entidades e componentes no lugar; física
  (avian3d) recebe o novo colisor/corpo sem recriar o mundo; luz, material e câmera mudam no quadro.
- **Script quente (Rhai)**: recompila só o script alterado, troca as funções e mantém as variáveis
  de estado do objeto; erro de compilação mantém a versão anterior rodando e aparece no Console.
- **Editar jogando**: o inspetor e a hierarquia funcionam no modo Jogar. A mudança vai para a cena
  (fica salva) e, ao mesmo tempo, para o objeto vivo. O que o jogo moveu sozinho não é salvo.
- **Player dev no celular**: build de desenvolvimento do `forja_player` que abre conexão com o
  editor (Android: `adb reverse`; simulador iOS: localhost; aparelho físico: IP da rede local com
  código de pareamento), baixa o projeto e depois recebe só patches. Botão "Ver no celular" no editor.
- **Desempenho**: nada de varrer pastas por quadro; índice por id; o editor só redesenha quando
  algo muda (já é desktop_app); medir com `forja bench` antes e depois de cada mudança de runtime.

## 4. Divisão
| Quem | Parte |
|---|---|
| Caio | `forja_core::live` (formato do patch, hub), watcher com `notify`, MCP publica no hub, script quente com estado no Rhai |
| André | runtime aplica patch ao vivo (entidades, componentes, física, luz, material); `forja bench` com a cena de estresse |
| Dev Senior | editar jogando: inspetor e hierarquia ativos no modo Jogar, com o patch indo para o objeto vivo |
| Mateus | player dev (conexão, pareamento, download do projeto, patches), "Ver no celular" para Android e iOS simulador |
| Fernanda | indicadores ao vivo na barra de status (conectado ao celular, latência, fps) |
| Thaís | medir todas as metas da §2, tabela antes/depois em `docs/BENCH.md`, teste automático de latência |
| Lara | fluxo "editar jogando" e "ver no celular" com critérios de aceite |
Ordem: Caio entrega o formato do patch e o hub primeiro (um commit pequeno). André, Dev Senior e
Mateus constroem em cima dele.
