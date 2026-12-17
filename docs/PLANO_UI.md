# Plano: editor desktop completo com o design system Brasa

Versão 1, 16/12/2026. Dono: Rodrigo (CTO). Design system: `DESIGN_SYSTEM.md` (mesma pasta).

## Situação hoje

- Editor em egui (`bevy_egui 0.43`), ~1.300 linhas, quase tudo em `main.rs`.
- Tem: tela inicial, toolbar, hierarquia simples, inspetor por schema, cena/jogo/código em abas,
  console + problemas, janela "Conectar IA", gerar APK/iOS, desfazer (inclusive da IA).
- Falta: design system, ícones, fontes próprias, paleta de comandos, navegador de arquivos,
  arrastar e soltar na hierarquia, multi-seleção, realce de sintaxe, várias abas de código,
  busca, painel de build, preferências, layout que se lembra, status bar, toasts, galeria.

## Regras do time (valem para todos)

Decisão do usuário (16/12/2026): **todos trabalham juntos na mesma pasta, na main**. Sem worktree,
sem cópia do projeto, sem PR. Remoto: GitHub privado `othiagobruno/forja`; tudo sobe com push.

- Pasta única: `/Users/thiago/Desktop/projetos/forja`, branch `main`. Um `target/` só.
- Mexa só nos arquivos da sua área. Como outros editam a mesma pasta ao mesmo tempo, é **proibido**:
  `git add -A`, `git add .`, `git commit -a`, `git stash`, `git reset --hard`, `git checkout -- .`,
  `git restore` em arquivo alheio, `git clean`, `git rebase`, `cargo fmt` no projeto todo, `--force`.
- Commit e push **só de dentro de `/Users/thiago/Desktop/projetos/forja`** (nada de worktree, clone ou /tmp).
  Assim a main local fica sempre igual ou à frente da origin.
- A cada commit (o índice do git é um só para todos; por isso o commit SEMPRE leva os caminhos):
  1. `git pull --ff-only origin main` (antes de tudo)
  2. `scripts/check.sh` (check + test + clippy -D warnings)
  3. Arquivo novo: `git add <arquivo novo>` (só os seus). Arquivo que já existe: não precisa de `git add`.
  4. `git commit -m "<área>: ..." -- <seus caminhos>` (`editor:`, `core:`, `runtime:`, `cli:`, `player:`, `docs:`, `test:`).
     Nunca `git commit` sem `-- <caminhos>`: ele levaria o que os outros deixaram no índice.
  5. `git push origin main`
  - Push recusado ou pull "Not possible to fast-forward": `git pull --no-rebase origin main` (merge,
    sem reescrever nada) e push de novo. Se o merge acusar conflito em arquivo de outra área, pare e
    avise o Rodrigo.
  - Commite cedo: mudança parada muito tempo sem commit trava o pull dos outros.
- **Arquivos compartilhados** (`forja_editor/src/{doc,app,main,theme}.rs`, `panels/{mod,toolbar,console}.rs`,
  `Cargo.toml`, `Cargo.lock`): o `commit -- <arquivo>` leva o arquivo inteiro. Antes, `git diff -- <arquivo>`;
  se houver trecho alheio, não commite: combine com o dono. Sua mudança neles entra no mesmo commit do
  código que a usa, em minutos. Prefira guardar o estado do painel no seu próprio arquivo.
- Erro `index.lock`: outro bot está commitando; espere 5 s e repita. Não apague o lock.
- `check.sh` falhou em arquivo de outra pessoa: não conserte, avise o dono e espere.
  Mantenha os seus arquivos sempre compilando (salve em passos pequenos).
- Abrir o editor (janela): um por vez. O roteiro de fotos roda só com a Thaís.
- Mudança visual: fotos do roteiro de teste com a Thaís.
- Rodrigo revisa os commits na main depois do push e pede correção quando precisar.
- Quebrou a main: quem quebrou conserta na hora, antes de qualquer outra coisa.
- Commits pequenos (até ~400 linhas). Nada de dependência nova sem avisar o Rodrigo.
  Nada de publicar, instalar globalmente ou gastar dinheiro.

## Fases e ordem

```mermaid
flowchart LR
  F0[F0 Fundação<br/>Fernanda] --> F1[F1 Casca<br/>Fernanda]
  F0 --> H[Hierarquia+Inspetor<br/>Dev Senior]
  F0 --> C[Código+IA+Arquivos<br/>Caio]
  F0 --> V[Viewport<br/>André]
  F0 --> B[Build+Projeto<br/>Mateus]
  F1 --> P[Paleta+Prefs<br/>Fernanda]
  H & C & V & B & P --> Q[Polimento+QA<br/>Thaís]
  L[Lara: fluxos, textos, critérios] -.-> F0 & H & C & V & B
```

**F0 é o gargalo**: só ela mexe na estrutura de `main.rs`. Até o merge dela, os outros estudam
o código, escrevem a lógica isolada e não tocam em `main.rs`.

## Tarefas por pessoa

### Fernanda (Editor & UX), caminho crítico
- **F0.1** Separar `main.rs` em `app.rs` + `panels/{toolbar,hierarchy,inspector,viewport,code,console,welcome,ai}.rs`, sem mudar comportamento (roteiro de teste continua passando).
- **F0.2** `ds/tokens.rs` + fontes Inter/JetBrains Mono embutidas + ícones + `theme::apply` novo.
- **F0.3** Componentes base do `DESIGN_SYSTEM.md` §3 + galeria `--galeria`.
- **F1** Casca: toolbar nova, activity bar, abas do editor, painéis recolhíveis que lembram tamanho, status bar, toasts.
- **F2** Paleta de comandos (⌘K, registro central de comandos que os outros usam), tela de preferências (⌘,), lista de atalhos (⌘⇧/), tela inicial nova (recentes em cartões, modelos).

### Dev Senior | Unity Clone: Hierarquia e Inspetor
- Hierarquia: ícone por tipo, arrastar para reordenar e mudar o pai, multi-seleção (⇧/⌘), renomear inline (F2), mostrar/ocultar, menu de contexto completo, busca com destaque.
- Inspetor: seções recolhíveis com ícone, menu do componente (remover, resetar, copiar/colar valores), `Vec3Field`, `ColorField`, seletores de arquivo/objeto, edição de vários objetos ao mesmo tempo (fase 2).

### Caio (Scripts, Core & MCP): Código, IA e Arquivos
- Editor de código: realce de sintaxe Rhai, várias abas com indicador de não salvo, buscar/substituir, ir para linha, sublinhar erro na linha, autocompletar com a API dos scripts (`script.md`).
- Painel IA (direita, ⌘L): status da conexão MCP, comandos prontos para Claude Code/Codex, linha do tempo do que a IA mudou com "ver" e "desfazer". Sem chat próprio com chave de API (precisa aprovação do usuário).
- Navegador de arquivos (activity bar): árvore do projeto, criar script/cena, renomear, excluir (com confirmação), abrir no Finder. Operações em `forja_core::ops` com testes.

### André (Runtime, Render & Física): Viewport
- Grade infinita discreta, gizmos com cores de eixo do Brasa, gizmo de orientação no canto (clicar = vista), barra flutuante da cena (ferramenta, local/global, snap, vista).
- Foco na seleção (F), contorno de seleção, clicar para selecionar na cena.
- Aba Jogo: moldura do aparelho mais limpa, sobreposição opcional de FPS/objetos/física.

### Mateus (Mobile & Builds): Build e Projeto
- Painel Build (aba no painel inferior): escolher alvo, barra de progresso, log ao vivo, "abrir pasta", erro com o conserto sugerido.
- Configurações do projeto: nome, id do pacote, ícone, orientação, versão, com validação.
- Diagnóstico de ambiente (SDK Android, Xcode) mostrado como lista de checagem.

### Lara (Produto)
- Mapa de fluxos e critérios de aceite por tela (tela inicial, cena, código, IA, build, preferências).
- Todos os textos da interface (catálogo único), revisão de voz.
- Priorização: o que é v1 e o que fica para fase 2.

### Thaís (QA)
- Plano de testes por componente e por tela, checagem de contraste AA.
- Estender o roteiro `FORJA_EDITOR_TEST` com fotos de todas as telas e da galeria; comparar em cada PR visual.
- Teste de atalhos e de fluxos completos (criar jogo → editar → jogar → gerar APK).

### Rodrigo (CTO)
- Dono do `DESIGN_SYSTEM.md`, API do `ds`, revisão e merge, desbloqueio de conflitos.

## Pronto quando

- Nenhuma cor/tamanho fora de `ds::tokens`; nenhum emoji/símbolo solto como ícone.
- Todas as ações na paleta de comandos; atalhos da tabela funcionando.
- Roteiro de teste com fotos passando; contraste AA; clippy limpo.
- Fluxo completo feito só com o editor, sem terminal, por alguém que não programa.
