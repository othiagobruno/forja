<p align="center">
  <img src="docs/img/icone.png" width="128" alt="Ícone do Forja">
</p>

<h1 align="center">Forja</h1>

<p align="center">
  <b>Motor de jogos mobile em Rust, feito para criar junto com a sua IA.</b><br>
  Editor de computador, cenas em JSON, scripts em Rhai, física e geração do app para Android e iPhone.
</p>

<p align="center">
  <a href="LICENSE"><img alt="Licença GPL-3.0-or-later" src="https://img.shields.io/badge/licen%C3%A7a-GPL--3.0--or--later-blue"></a>
  <img alt="Rust 1.100" src="https://img.shields.io/badge/rust-1.100-orange">
  <img alt="Bevy 0.20" src="https://img.shields.io/badge/bevy-0.20-232326">
  <img alt="Estado: em desenvolvimento" src="https://img.shields.io/badge/estado-em%20desenvolvimento-yellow">
</p>

> **English summary:** Forja is a free and open source (GPL-3.0-or-later) mobile game engine written
> in Rust. It has a desktop editor inspired by the Unity workflow (scenes, components, scripts,
> play mode, mobile builds), plain-text projects (JSON scenes, Rhai scripts) and a built-in MCP
> server, so AI agents such as Claude Code or Codex can build, test and fix games alongside you.

---

![Editor do Forja: cena de teste, hierarquia e inspetor](docs/img/cena.png)

## Por que o Forja

- **Feito para trabalhar com IA.** Todo o projeto é texto: cenas em JSON e lógica em Rhai. A IA
  conecta pelo MCP, cria e muda objetos, escreve scripts, joga o jogo sem janela e confere o
  resultado. O que ela muda aparece no editor na hora, e **⌘Z desfaz**.
- **Fluxo conhecido.** Quem já usou Unity se sente em casa: hierarquia, inspetor, componentes, cena e jogo,
  Jogar/Pausar/Parar, mover/girar/escala (W/E/R).
- **Feito para celular.** O mesmo projeto gera o app de Android (APK para testar e AAB para a
  Google Play) e o app para o simulador do iPhone, com joystick, botões, texto e barras prontos
  para tela de toque. iPhone de verdade e envio às lojas estão em andamento.
- **Rápido no dia a dia.** Rust + Bevy, física avian3d, scripts com limite de tempo e memória.
  Jogar, parar e mudar script com o jogo rodando levam milissegundos (veja abaixo).
- **Livre.** Código aberto sob GPL-3.0-or-later.

## Forja × Unity

Mesma cena de estresse (1500 objetos, 600 corpos com física, 300 girando por script), mesma máquina
(Apple M5 Max). Forja medido de novo em 17/12/2026 (perfil de desenvolvimento, mediana de 5 rodadas);
Unity 6000.6.3f1 medido em 16/12/2026, opções padrão, projeto novo.

| O que você faz | Forja | Unity | Quem ganha |
|---|---|---|---|
| Abrir o editor já com o projeto | 0,38 s | 3,7 s | **Forja, ~10x** |
| Apertar Jogar | 19 ms | 990 ms | **Forja, ~52x** |
| Parar e voltar a editar | 8 ms | 95 ms | **Forja, ~12x** |
| Salvar script com o jogo rodando → efeito na tela | 62 ms, sem reiniciar o jogo | 1,9 s, recompila e recarrega | **Forja, ~31x** |
| Mudança feita pela IA → aparece no editor | 3 ms | sem equivalente nativo | **Forja** |
| Gerar o APK depois de mudar um script | 0,6 s² | 21 s | **Forja, ~35x** |
| Gerar o APK de novo, sem mudança | 0,03 s² | 1,7 s | **Forja, ~57x** |
| Gerar o APK pela primeira vez | 68 s | 57 s | Unity, um pouco |
| Editor parado, uso de CPU | 0,1% | 1,9% | **Forja, ~19x** |
| Jogo com 1500 objetos, tempo por quadro | 3,8 ms¹ | 3,3 ms | Unity, ~15% |

1. Medido em 17/12/2026 com o código da main em modo final (release), sem o teto do monitor, desenhando todo
   quadro a 900x1600 na qualidade média, que é a do editor (`forja run`, 600 quadros, mediana de 5 rodadas;
   p95 5,2 ms; na qualidade alta, 3,8 ms). Antes: 6,9 ms com o teto de 144 Hz e 4,8 ms em modo final
   sem teto. O que mudou: física e scripts mais leves (só calcula contato quem precisa) e qualidade média
   no editor. Scripts custam 0,5 ms e física 0,6 ms por quadro. O Mac estava ocupado com outros builds;
   o Unity foi medido com ele livre. Falta a medida dentro da janela do editor.
2. Medido em 17/12/2026 num projeto de teste pequeno, 3 vezes cada (antes: 5 s nos dois casos). Sem mudança, o Forja
   devolve o APK que já existe. Com cena, script, imagem ou som mudados, troca só esses arquivos dentro do
   APK e assina de novo, sem o Gradle. Trocar uma imagem também leva 0,6 s. Ícone, versão e permissões
   ainda passam pelo Gradle, com o daemon já aberto (1,1 a 1,8 s). O AAB da loja só aproveita o caso
   "sem mudança". Detalhes em [docs/PIPELINE_BUILD.md](docs/PIPELINE_BUILD.md) §11c.

**Projeto grande** (cena de 10 mil objetos, 61 cenas, 200 scripts): scripts custam 0,44 ms por quadro
com 20 mil objetos, conferir o projeto inteiro leva 0,14 s e mudar 1 objeto pela IA ~30 ms. O custo
depende do que mudou, não do tamanho do projeto ([docs/LEVE.md](docs/LEVE.md)).
Condições, notas e números completos em [docs/BENCH.md](docs/BENCH.md).

## Telas

| Tela inicial: novo jogo, abrir, conectar a IA e recentes | Jogo rodando dentro da tela de um celular |
|---|---|
| ![Tela inicial do Forja](docs/img/inicio.png) | ![Aba Jogo com a cena de teste rodando](docs/img/jogando.png) |

| Código com realce, autocompletar e erro na linha | Painel da IA: o que ela mudou, com Ver e Desfazer |
|---|---|
| ![Editor de código](docs/img/codigo.png) | ![Painel da IA](docs/img/ia.png) |

| Gerar app: APK de teste, AAB da loja, app de iPhone e Ver no celular |
|---|
| ![Painel Gerar app](docs/img/build.png) |

## Vídeos feitos pelo próprio motor

A IA monta a cena, dá vida a ela (dirigir, andar, voar, perseguir, fugir), escolhe os ângulos de câmera e grava o
vídeo vertical com som em um comando, sem abrir janela. Clique na prévia para abrir o vídeo com som.

Os jogos de exemplo ficam fora deste repositório, em `forja-exemplos` (o Forja não leva jogo dentro).

## Efeitos de cena

Luz com hora do dia, céu e névoa, estilos visuais prontos, partículas e câmera de cinema. Cada efeito tem
custo medido e qualidade baixa, média (celular) e alta (computador). Detalhes em [docs/EFEITOS.md](docs/EFEITOS.md).

| Dia | Pôr do sol | Noite | Retrô |
|---|---|---|---|
| ![Estilo Dia](docs/img/efeitos/dia_alta.jpg) | ![Estilo Pôr do sol](docs/img/efeitos/por_do_sol_alta.jpg) | ![Estilo Noite](docs/img/efeitos/noite_alta.jpg) | ![Estilo Retrô](docs/img/efeitos/retro_alta.jpg) |

| Partículas: fogo, faísca, fumaça, explosão e chuva | Câmera: abrir do preto, seguir, tremida, zoom e troca de câmera |
|---|---|
| ![Partículas](docs/img/efeitos/particulas.jpg) | ![Câmera em 9 quadros](docs/img/efeitos/camera.jpg) |

## O que já tem

| Área | Recursos |
|---|---|
| Editor | tela inicial com recentes, hierarquia com arrastar e soltar, renomear (F2) corrigindo os scripts, busca, inspetor gerado pelo esquema dos componentes, desfazer/refazer, painel Arquivos com lixeira, console e Problemas com link para a linha |
| Cena | câmera livre, alças de mover/girar/escala, grade, eixos de orientação clicáveis, foco na seleção (F) |
| Jogo | aba Jogo dentro de uma tela de celular (iPhone, Android, iPad), retrato ou paisagem |
| Código | várias abas, realce de Rhai, buscar e substituir, ir para linha, autocompletar com a assinatura de cada função, aviso de função inexistente |
| Componentes | `mesh`, `model` (glTF), `sprite`, `tilemap`, `light`, `camera`, `camera_rig`, `camera_rail`, `visual`, `rigidbody`, `collider`, `vehicle`, `joint`, `nav_agent`, `script`, `audio`, `particles`, `trail`, `timeline`, `text`, `button`, `joystick`, `bar` |
| Efeitos | luz com hora do dia e alvo (arrastar o sol muda a luz), tochas que piscam, céu em degradê ou atmosfera, névoa, estilos Dia/Pôr do sol/Noite/Retrô, partículas em camadas (fogo, fumaça, faísca, poeira, chuva, explosão, água) |
| Câmera e animação | seguir com suavidade, tremida, zoom, troca de câmera, fade, trilho de câmera; 15 curvas de movimento, tween de posição/giro/escala/cor/luz/transparência, linha do tempo com keyframes |
| Recursos de jogo | 2D com quadro a quadro e mapa de blocos, inimigos que acham caminho, vários idiomas, sumir aos poucos |
| IA | servidor MCP (`forja mcp`) com 25 ferramentas: criar projeto, ler e editar cena, arquivos com lixeira, scripts, conferir, jogar passo a passo, ver a tela e os elementos, fotos e vídeo com som, histórico e desfazer, build e pipeline |
| Gerar app | APK de Android para testar, AAB assinado para a Google Play, app para o simulador do iPhone, ícone e versão do projeto, pipeline no GitHub Actions ou Codemagic (`forja ci`), diagnóstico do computador (`forja doctor`) |
| Testes | `forja run` joga sem janela com um roteiro (ou um bot) e confere expressões; mesma semente, mesmo resultado; `forja bench grande` mede um projeto de 10 mil objetos |

Em andamento: modo de teste no emulador com mudanças ao vivo (Ver no celular), vídeos cinematográficos
feitos pela IA (planos de câmera, carros dirigidos por roteiro), inspetores dos efeitos no editor e
serviços mobile: Firebase, AdMob, compras e login ([`docs/SERVICOS_MOBILE.md`](docs/SERVICOS_MOBILE.md)).

## Começando

### Requisitos

- macOS (testado em Apple Silicon). Linux e Windows ainda não são testados.
- [Rust](https://rustup.rs) instalado pelo `rustup`. A versão certa (1.100.1) é escolhida sozinha
  pelo `rust-toolchain.toml`.
- Para Android: Android Studio com SDK e NDK, Java 17+ e `cargo-ndk`.
- Para iPhone: Xcode.
- `forja doctor` diz o que falta no seu computador e como resolver.
- Contas, chaves e lojas (Apple, Google Play, celular no cabo): passo a passo em
  [`docs/guias/`](docs/guias/README.md).

### Rodar o editor

```sh
git clone https://github.com/othiagobruno/forja.git
cd forja
make dev                       # compila, abre o editor na tela inicial e reabre quando os commits param de chegar
```

Outras formas:

```sh
make dev P=testes/basico        # abre direto um projeto (aqui, a cena de teste básica)
make dev-arquivos              # reabre a cada arquivo salvo
cargo run -p forja_editor -- testes/basico
make app                       # gera dist/Forja.app
```

### Conectar a sua IA

No editor, clique em **Conectar IA** e copie o comando. Ele é assim:

```sh
claude mcp add forja -- /caminho/para/forja -p /caminho/do/jogo mcp   # Claude Code
codex mcp add forja -- /caminho/para/forja -p /caminho/do/jogo mcp    # Codex
```

Depois é só pedir, por exemplo: *"crie uma fase com 10 moedas e um inimigo que patrulha"*.

### Linha de comando

A saída é sempre JSON (código de saída 0 = certo, 1 = problema).

```sh
forja -p meujogo new "Meu Jogo" com.estudio.meujogo  # cria o projeto na pasta meujogo
forja -p meujogo info                      # cenas e arquivos
forja -p meujogo guide script              # manual dos scripts
forja -p meujogo check                     # confere cenas e scripts
forja -p meujogo run '{"frames": 300}'     # joga 5 s sem janela e devolve erros e fotos
forja -p meujogo play                      # abre o jogo numa janela
forja -p meujogo build android             # gera o APK para testar (ou ios_simulator)
forja -p meujogo signing --keystore ~/ChavesAndroid/meujogo.jks --alias upload  # chave da Play
forja -p meujogo build android_release     # gera o AAB assinado para a Google Play (não envia)
forja doctor                               # o que falta no computador para gerar o app
forja -p meujogo mcp                       # servidor MCP para a IA
```

## Como é um projeto

```
meujogo/
├── forja.json              nome, id do pacote, versão, orientação, cena inicial, ícone
├── scenes/main.scene.json  objetos com posição, rotação, escala e componentes
├── scripts/*.rhai          lógica do jogo
├── images/ models/ sounds/ arquivos usados pelo jogo
└── .forja/                 gerado (builds, histórico da IA); fora do git
```

Um script Rhai (uma moeda girando e flutuando):

```rust
fn on_start() { this.y = position(this.id).y; this.t = position(this.id).x; }
fn on_update(dt) {
    this.t += dt;
    let p = position(this.id);
    set_position(this.id, p.x, this.y + (this.t * 3.0).sin() * 0.12, p.z);
    set_rotation(this.id, 90, this.t * 140.0, 0);
}
```

## Arquitetura

| Crate | Papel |
|---|---|
| `forja_core` | modelo de projeto e cena, edição por JSON Merge Patch, validação, histórico, tabela da API de scripts, hub de tempo real; sem Bevy |
| `forja_runtime` | o jogo rodando: Bevy 0.20, física avian3d, scripts Rhai, entrada de toque, interface, efeitos |
| `forja_editor` | o app de computador (bevy_egui) com o design system Brasa |
| `forja_player` | o executor do jogo para computador, Android e iPhone |
| `forja_cli` | o binário `forja`: linha de comando, servidor MCP e build mobile |

Documentos de projeto ficam em [`docs/`](docs/): design system, plano da interface, fluxos de UX,
textos, plano de testes, tempo real e serviços mobile. Os guias para quem usa o Forja ficam em
[`docs/guias/`](docs/guias/README.md).

## Contribuindo

1. Antes de cada envio, rode `make check` (`cargo check`, `cargo test` e
   `cargo clippy -- -D warnings`). Nada entra com aviso do clippy.
2. Commits pequenos, mensagem começando pela área: `editor:`, `core:`, `runtime:`, `cli:`,
   `player:`, `docs:`, `test:`.
3. Interface em português do Brasil, com os textos do catálogo [`docs/TEXTOS.md`](docs/TEXTOS.md)
   e as cores e tamanhos de `ds::tokens`.
4. Mudança visual vem com fotos do roteiro de teste (`FORJA_EDITOR_TEST=pasta forja_editor testes/basico`).

Ao contribuir, você concorda que a sua contribuição é licenciada sob a mesma licença do projeto, com a
exceção para SDKs das plataformas ([`LICENSE-EXCEPTION`](LICENSE-EXCEPTION)).

## Licença

Copyright (C) 2026 Thiago Bruno Miranda e colaboradores do Forja.

O Forja é software livre: você pode redistribuí-lo e/ou modificá-lo sob os termos da
**GNU General Public License**, como publicada pela Free Software Foundation, na **versão 3** da
licença ou (a seu critério) qualquer versão posterior.

O Forja é distribuído na esperança de ser útil, mas **sem nenhuma garantia**, nem mesmo a garantia
implícita de comercialização ou de adequação a um propósito específico. Veja a GNU General Public
License para mais detalhes. Você deve ter recebido uma cópia dela junto com este programa, no
arquivo [`LICENSE`](LICENSE); se não, veja <https://www.gnu.org/licenses/>.

Identificador SPDX: `GPL-3.0-or-later`.

**Exceção para SDKs das plataformas** ([`LICENSE-EXCEPTION`](LICENSE-EXCEPTION), GPL-3 §7): um jogo feito com o
Forja pode ser publicado junto com as bibliotecas oficiais das plataformas e lojas (Android, iPhone, Google Play,
anúncios, compras, Firebase, login, notificações), mesmo que elas não sejam livres. O código do Forja continua GPL-3.

### Componentes de terceiros

| Componente | Licença |
|---|---|
| [Bevy](https://bevyengine.org), [egui](https://github.com/emilk/egui) / bevy_egui, [avian3d](https://github.com/Jondolf/avian), [Rhai](https://rhai.rs) e demais crates do `Cargo.lock` | MIT e/ou Apache-2.0 (cada crate traz a sua) |
| Ícones [Phosphor](https://phosphoricons.com) (via `egui-phosphor`) | MIT |
| Fontes Inter e JetBrains Mono (`crates/forja_editor/assets/fonts`) | SIL Open Font License 1.1 |
| Fonte Nunito (`crates/forja_runtime/assets`) | SIL Open Font License 1.1 |

As licenças das fontes estão ao lado de cada arquivo de fonte.
