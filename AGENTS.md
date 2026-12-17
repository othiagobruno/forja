# Regras do Forja para quem mexe no código (pessoas e IAs)

## O Forja é uma engine genérica
Decisão do usuário (17/12/2026): "não quero nossa engine nichada, ela deve ser configurável para qualquer jogo".

- A engine (`crates/`) só ganha **peças genéricas**: componentes, parâmetros e funções de script que servem para
  qualquer gênero (corrida, plataforma, puzzle, tiro, simulação). Como no Unity: WheelCollider, Material, Camera,
  AudioSource, UI, rede, nunca uma mecânica, efeito, tela ou item que só um jogo usa.
- **Nada com nome ou regra de um jogo** em `crates/`: sem funções, componentes, estilos, presets ou textos que
  descrevam uma mecânica, um efeito, uma tela, um modo ou um item de um jogo específico (a lista de palavras
  barradas fica no guarda, `scripts/guarda-generico.sh`).
  Isso é **configuração do jogo** e mora no projeto dele: scripts (`scripts/*.rhai`), dados (`data/*.json`),
  presets (`particles/`, `materials/`, `styles/`), cenas e assets.
- Teste rápido antes de criar algo na engine: "um jogo de puzzle, um de plataforma e um de corrida usariam isso
  do mesmo jeito?" Se só um usaria, é do jogo. Se todos usariam com parâmetros diferentes, é da engine, com o
  nome genérico e os parâmetros abertos.
- Bibliotecas prontas (materiais, partículas, estilos de tela) são **dados**, não código: a engine lê o formato,
  e o editor copia o preset para o projeto quando a pessoa escolhe. Cada jogo edita a sua cópia.
- **Nada de jogo específico no repositório inteiro** (usuário, 17/12): nem em `crates/`, nem em `projects/`, nem em
  testes. A prova de uma peça genérica é uma cena de teste neutra, com nomes genéricos ("veiculo", "materiais",
  "telas"). Os jogos de verdade moram nos repositórios deles e usam o Forja.

## Outras regras
- LEVE vem antes de tudo (`docs/LEVE.md`): commit cita antes/depois.
- Sons do ElevenLabs e imagens do Codex (`docs/ASSETS.md`); nada sintetizado ou desenhado por código.
- Git: todos na `main` da pasta única; commit só dos próprios caminhos, `git pull --no-rebase`,
  `scripts/check.sh` passando, `git push`. Proibido stash, reset --hard, rebase, --force, clean.
- No máximo 2 compilações ao mesmo tempo no Mac, nunca usar a máquina inteira: toda compilação
  (`cargo build/check/test/clippy/run`, `cargo ndk`, gradle), de qualquer pasta, cópia ou worktree, passa por
  `scripts/fila.sh` (ex.: `scripts/fila.sh cargo test -p forja_core`; `scripts/fila.sh --ver` mostra as vagas).
  O `check.sh`, o `dev.sh` e os scripts de medida já usam. Cada uma usa no máximo 6 núcleos (`.cargo/config.toml`).
- Cada worktree ou cópia usa um `target/` só dela (`CARGO_TARGET_DIR` próprio). Dividir o mesmo `target/` entre
  pastas mistura os crates do projeto e quebra a compilação. Para não compilar tudo de novo, copie com
  `cp -c` (rápido no APFS).
- Crate nova só com OK do CTO (Rodrigo) e licença compatível com GPL-3.
- SDK de plataforma ou loja (Google Play, anúncios, compras, Firebase, StoreKit...): permitido pela exceção do
  `LICENSE-EXCEPTION` (usuário, 17/12), sempre com OK do CTO. Entra só no projeto Android/iOS gerado de um jogo e só
  quando o `forja.json` dele usa o recurso; nunca no repositório nem no binário da engine. Conta, chave e cadastro
  continuam esperando o usuário.
- Nada em aparelho, simulador, loja ou publicação sem o usuário pedir.
