# Rename map: Portuguese file and folder names to English

Version 1, 2026-12-18. Owner: Lara (Product). Status: **done (2026-12-18): no Portuguese file or folder name left in the repository.** Approved by Rodrigo (2026-12-18), with 3 decisions: `BRASA_2.md` → `EDITOR_THEME.md`; `crates/forja_import` →
Caio; `make leve` → `make lightweight`. Rodrigo's part is done (docs, scripts, Makefile; also `docs/guias/README.md` →
`docs/guides/README.md` and `docs/img/efeitos/camera.jpg` → `docs/img/effects/camera.jpg`, added after this map). The other
owners can start, each on their own paths.
User rule (2026-12-18): file and folder names are in English too, like docs, MCP, skills and CLI (`AGENTS.md`).

## 0. Rules

- Names: short, lowercase `snake_case` like today; scripts keep `kebab-case` where they have it; docs keep `UPPER_CASE.md`.
- Rename with `git mv` (history follows the file) and update every reference in the same commit: links, `include_str!`,
  `mod`, `Cargo.toml`, `Makefile`, scripts, tests, skills, guide and plans (`*_plan.json`).
- Only names change. No behavior change, except §2 (project folders), which keeps reading the old name.
- Order and owners: Rodrigo first (all `docs/` except `TEXTOS*.md`, plus `scripts/` and `Makefile`, in one commit; then he
  warns the team about the new script names). Then in parallel, each on their own paths (column **Owner**).
- Done = no Portuguese file or folder name in the repo, links and scripts working, `check.sh` OK in a clean copy.
- Size: 425 tracked paths change. 44 folders (§3), 271 files with a new name (§4); the other 154 only move with their folder.

**Kept on purpose:** `forja` and `forja_*` (brand); `pt.json`, `en.json`, `dicas_pt` → `tips_pt` keeps the language code.

## 1. Short glossary used

| Portuguese | English |
|---|---|
| testes/ (neutral test projects) | test_scenes/ (does not clash with each crate's tests/) |
| prova | proof |
| dados | data |
| telas | screens |
| estilos | styles |
| idiomas | languages |
| luz / luz_fixa | light / baked_light |
| som | sound |
| terreno / relevo | terrain / heightmap |
| caminhos / regioes | paths / regions |
| celular | phone |
| pacotes | packs |
| efeitos / particulas | effects / particles |
| miniaturas | thumbnails |
| blocos | tilemap (folder), tileset image |
| veiculo | vehicle |
| fila | queue |
| guarda-generico | guard-generic |
| leve / LEVE | lightweight / LIGHTWEIGHT |
| motor (editor module) | engine |

## 2. Project format folders (engine reads or writes them in a user's game)

| Old | New | Who | Note |
|---|---|---|---|
| `idiomas/` (read, `forja_core::lang::DIR`) | `languages/` | Caio | Engine reads `languages/`; if missing, still reads `idiomas/` from old projects. Zero cost (LEVE): one check when the project opens. MCP, guide, skills and new projects use only `languages/`. |
| `.forja/capturas/` (written, photos from `screenshot`, also on Android internal storage) | `.forja/captures/` | André | Written only; old photos stay where they are. |
| `galeria/` (written by `forja run`, simulated phone gallery) | `gallery/` | André | Output folder of `run`; tests updated. |
| `saida/` (temp folder created by tests) | `out/` | André, Fernanda | Only inside tests, not part of the format. |

All other format folders are already English: `scenes/`, `scripts/`, `models/`, `images/`, `sounds/`, `textures/`, `styles/`, `materials/`, `particles/`, `shaders/`, `data/`, `config/`.

## 3. Folders

| Old | New | Owner |
|---|---|---|
| `crates/forja_editor/assets/materiais/` | `crates/forja_editor/assets/materials/` | Fernanda |
| `crates/forja_editor/assets/materiais/miniaturas/` | `crates/forja_editor/assets/materials/thumbnails/` | Fernanda |
| `crates/forja_editor/assets/materiais/texturas/` | `crates/forja_editor/assets/materials/textures/` | Fernanda |
| `crates/forja_editor/assets/particulas/` | `crates/forja_editor/assets/particles/` | Fernanda |
| `crates/forja_editor/assets/terreno/` | `crates/forja_editor/assets/terrain/` | Fernanda |
| `crates/forja_runtime/tests/dados/` | `crates/forja_runtime/tests/data/` | André |
| `crates/forja_runtime/tests/dados/basico/` | `crates/forja_runtime/tests/data/basic/` | André |
| `docs/guias/` | `docs/guides/` | Rodrigo |
| `docs/img/efeitos/` | `docs/img/effects/` | Rodrigo |
| `scripts/assets/codex/blocos/` | `scripts/assets/codex/tilemap/` | Rodrigo |
| `scripts/assets/codex/boneco/` | `scripts/assets/codex/character/` | Rodrigo |
| `scripts/assets/codex/estilos/` | `scripts/assets/codex/styles/` | Rodrigo |
| `scripts/assets/codex/materiais/` | `scripts/assets/codex/materials/` | Rodrigo |
| `scripts/assets/codex/particulas/` | `scripts/assets/codex/particles/` | Rodrigo |
| `scripts/assets/codex/particulas224/` | `scripts/assets/codex/particles224/` | Rodrigo |
| `scripts/assets/codex/particulas_refazer/` | `scripts/assets/codex/particles_redo/` | Rodrigo |
| `scripts/assets/codex/terreno/` | `scripts/assets/codex/terrain/` | Rodrigo |
| `scripts/ferramentas/` | `scripts/tools/` | Rodrigo |
| `skills/forja-jogo/` | `skills/forja-game/` | Caio |
| `templates/android-pacotes/` | `templates/android-packs/` | Mateus |
| `testes/` | `test_scenes/` | Thaís |
| `testes/animacao/` | `test_scenes/animation/` | Thaís |
| `testes/animacao/animacoes/` | `test_scenes/animation/animations/` | Thaís |
| `testes/basico/` | `test_scenes/basic/` | Thaís |
| `testes/blocos/` | `test_scenes/tilemap/` | Thaís |
| `testes/caminhos/` | `test_scenes/paths/` | Thaís |
| `testes/celular/` | `test_scenes/phone/` | Thaís |
| `testes/dados/` | `test_scenes/data/` | Thaís |
| `testes/luz/` | `test_scenes/light/` | Thaís |
| `testes/luz_fixa/` | `test_scenes/baked_light/` | Thaís |
| `testes/materiais/` | `test_scenes/materials/` | Thaís |
| `testes/pacotes/` | `test_scenes/packs/` | Thaís |
| `testes/pacotes/images/cena2/` | `test_scenes/packs/images/scene2/` | Thaís |
| `testes/pacotes/images/fase2/` | `test_scenes/packs/images/level2/` | Thaís |
| `testes/pacotes/images/inicio/` | `test_scenes/packs/images/start/` | Thaís |
| `testes/particulas/` | `test_scenes/particles/` | Thaís |
| `testes/regioes/` | `test_scenes/regions/` | Thaís |
| `testes/regioes/animacoes/` | `test_scenes/regions/animations/` | Thaís |
| `testes/servicos/` | `test_scenes/services/` | Thaís |
| `testes/som/` | `test_scenes/sound/` | Thaís |
| `testes/telas/` | `test_scenes/screens/` | Thaís |
| `testes/telas/idiomas/` | `test_scenes/screens/languages/` | Thaís |
| `testes/terreno/` | `test_scenes/terrain/` | Thaís |
| `testes/veiculo/` | `test_scenes/vehicle/` | Thaís |

## 4. Rust modules, test targets, examples and binaries

Change the file, the `mod` line and every `use`/path. Test targets keep `cargo test --test <name>` working with the new name;
`Cargo.toml` entries (`[[test]] name = "luz_fixa"`, `[[bin]] name = "forja_assar"`) change in the same commit.

| Crate | Kind | Old | New |
|---|---|---|---|
| forja_editor | example | `compara_fotos` | `compare_photos` |
| forja_editor | mod | `controles` | `controls` |
| forja_editor | mod | `dialogo` | `dialog` |
| forja_editor | mod | `foto` | `photo` |
| forja_editor | mod | `miniaturas` | `thumbnails` |
| forja_editor | mod | `textos` | `texts` |
| forja_editor | mod | `motor` | `engine` |
| forja_editor | mod | `caminhos` | `paths` |
| forja_editor | mod | `efeitos` | `effects` |
| forja_editor | mod | `imagem` | `image_view` (not `image`: it would clash with the `image` crate inside `panels`) |
| forja_editor | mod | `luz` | `light` |
| forja_editor | mod | `pincel` | `brush` |
| forja_editor | mod | `telas` | `screens` |
| forja_import | example | `importar` | `import` |
| forja_import | example | `medir` | `measure` |
| forja_runtime | bin | `forja_assar` | `forja_bake` |
| forja_runtime | test target | `animacao` | `animation_scene` |
| forja_runtime | test target | `basico` | `basic` |
| forja_runtime | test target | `celular` | `phone` |
| forja_runtime | test target | `dados` | `data` |
| forja_runtime | test target | `estilos` | `styles` |
| forja_runtime | test target | `fumaca_pneu` | `tire_smoke` |
| forja_runtime | test target | `idiomas` | `languages` |
| forja_runtime | test target | `luz_fixa` | `baked_light` |
| forja_runtime | test target | `pacotes` | `packs` |
| forja_runtime | test target | `regioes` | `regions` |
| forja_runtime | test target | `servicos` | `services` |
| forja_runtime | test target | `som` | `sound` |
| forja_runtime | test target | `telas` | `screens` |
| forja_runtime | test target | `terreno` | `terrain` |
| forja_runtime | test target | `textura` | `texture` |

## 5. Every file with a new name (full old path → full new path)

### Rodrigo (54)

| Old | New |
|---|---|
| `docs/DESENHO_FASE2.md` | `docs/DESIGN_PHASE2.md` |
| `docs/EFEITOS.md` | `docs/EFFECTS.md` |
| `docs/KIT_TELAS.md` | `docs/SCREEN_KIT.md` |
| `docs/LEVE.md` | `docs/LIGHTWEIGHT.md` |
| `docs/MATERIAIS.md` | `docs/MATERIALS.md` |
| `docs/PECAS_GENERICAS.md` | `docs/GENERIC_PIECES.md` |
| `docs/PIPELINE_BUILD.md` | `docs/BUILD_PIPELINE.md` |
| `docs/PLANO_TESTES_UI.md` | `docs/UI_TEST_PLAN.md` |
| `docs/PLANO_UI.md` | `docs/UI_PLAN.md` |
| `docs/RECURSOS_JOGO.md` | `docs/GAME_FEATURES.md` |
| `docs/SERVICOS_MOBILE.md` | `docs/MOBILE_SERVICES.md` |
| `docs/TEMPO_REAL.md` | `docs/REAL_TIME.md` |
| `docs/UI_AUDITORIA.md` | `docs/UI_AUDIT.md` |
| `docs/UX_FLUXOS.md` | `docs/UX_FLOWS.md` |
| `docs/guias/android-chave-de-envio.md` | `docs/guides/android-upload-key.md` |
| `docs/guias/android-depuracao-usb.md` | `docs/guides/android-usb-debugging.md` |
| `docs/guias/apple-conta-e-assinatura.md` | `docs/guides/apple-account-and-signing.md` |
| `docs/img/cena.png` | `docs/img/scene.png` |
| `docs/img/codigo.png` | `docs/img/code.png` |
| `docs/img/efeitos/atmosfera_antes.jpg` | `docs/img/effects/atmosphere_before.jpg` |
| `docs/img/efeitos/atmosfera_depois.jpg` | `docs/img/effects/atmosphere_after.jpg` |
| `docs/img/efeitos/atmosfera_horas.jpg` | `docs/img/effects/atmosphere_hours.jpg` |
| `docs/img/efeitos/atmosfera_tarde.jpg` | `docs/img/effects/atmosphere_afternoon.jpg` |
| `docs/img/efeitos/dia_alta.jpg` | `docs/img/effects/day_high.jpg` |
| `docs/img/efeitos/giroflex_azul.jpg` | `docs/img/effects/beacon_blue.jpg` |
| `docs/img/efeitos/giroflex_vermelho.jpg` | `docs/img/effects/beacon_red.jpg` |
| `docs/img/efeitos/materiais_30.jpg` | `docs/img/effects/materials_30.jpg` |
| `docs/img/efeitos/materiais_partes.jpg` | `docs/img/effects/materials_parts.jpg` |
| `docs/img/efeitos/noite_alta.jpg` | `docs/img/effects/night_high.jpg` |
| `docs/img/efeitos/particulas.jpg` | `docs/img/effects/particles.jpg` |
| `docs/img/efeitos/por_do_sol_alta.jpg` | `docs/img/effects/sunset_high.jpg` |
| `docs/img/efeitos/por_do_sol_baixa.jpg` | `docs/img/effects/sunset_low.jpg` |
| `docs/img/efeitos/reflexo_ceu.jpg` | `docs/img/effects/sky_reflection.jpg` |
| `docs/img/efeitos/retro_alta.jpg` | `docs/img/effects/retro_high.jpg` |
| `docs/img/efeitos/shader_dados.jpg` | `docs/img/effects/shader_data.jpg` |
| `docs/img/efeitos/shader_inspetor.jpg` | `docs/img/effects/shader_inspector.jpg` |
| `docs/img/efeitos/shader_projeto.jpg` | `docs/img/effects/shader_project.jpg` |
| `docs/img/efeitos/shader_textura_sombra.jpg` | `docs/img/effects/shader_texture_shadow.jpg` |
| `docs/img/efeitos/sol_alvo_direita.jpg` | `docs/img/effects/sun_target_right.jpg` |
| `docs/img/efeitos/sol_alvo_esquerda.jpg` | `docs/img/effects/sun_target_left.jpg` |
| `docs/img/ia.png` | `docs/img/ai.png` |
| `docs/img/icone.png` | `docs/img/icon.png` |
| `docs/img/inicio.png` | `docs/img/start.png` |
| `docs/img/jogando.png` | `docs/img/playing.png` |
| `scripts/bench-animacao.sh` | `scripts/bench-animation.sh` |
| `scripts/bench-chaves.sh` | `scripts/bench-keys.sh` |
| `scripts/bench-midia.sh` | `scripts/bench-media.sh` |
| `scripts/efeitos.sh` | `scripts/effects.sh` |
| `scripts/fila.sh` | `scripts/queue.sh` |
| `scripts/guarda-generico.excecoes` | `scripts/guard-generic.exceptions` |
| `scripts/guarda-generico.sh` | `scripts/guard-generic.sh` |
| `scripts/icone-mobile.swift` | `scripts/icon-mobile.swift` |
| `scripts/leve.sh` | `scripts/lightweight.sh` |
| `scripts/prova-editor.sh` | `scripts/proof-editor.sh` |

### Fernanda (24)

| Old | New |
|---|---|
| `crates/forja_editor/assets/2d/blocos.png` | `crates/forja_editor/assets/2d/tilemap.png` |
| `crates/forja_editor/assets/2d/boneco.png` | `crates/forja_editor/assets/2d/character.png` |
| `crates/forja_editor/assets/dicas_pt.json` | `crates/forja_editor/assets/tips_pt.json` |
| `crates/forja_editor/assets/materiais/ORIGEM.md` | `crates/forja_editor/assets/materials/ORIGIN.md` |
| `crates/forja_editor/assets/particulas/ORIGEM.md` | `crates/forja_editor/assets/particles/ORIGIN.md` |
| `crates/forja_editor/assets/terreno/ORIGEM.md` | `crates/forja_editor/assets/terrain/ORIGIN.md` |
| `crates/forja_editor/assets/terreno/relevo.png` | `crates/forja_editor/assets/terrain/heightmap.png` |
| `crates/forja_editor/examples/compara_fotos.rs` | `crates/forja_editor/examples/compare_photos.rs` |
| `crates/forja_editor/gerar_textos.py` | `crates/forja_editor/generate_texts.py` |
| `crates/forja_editor/src/ds/controles.rs` | `crates/forja_editor/src/ds/controls.rs` |
| `crates/forja_editor/src/ds/dialogo.rs` | `crates/forja_editor/src/ds/dialog.rs` |
| `crates/forja_editor/src/ds/foto.rs` | `crates/forja_editor/src/ds/photo.rs` |
| `crates/forja_editor/src/ds/miniaturas.rs` | `crates/forja_editor/src/ds/thumbnails.rs` |
| `crates/forja_editor/src/ds/textos.rs` | `crates/forja_editor/src/ds/texts.rs` |
| `crates/forja_editor/src/motor.rs` | `crates/forja_editor/src/engine.rs` |
| `crates/forja_editor/src/panels/caminhos.rs` | `crates/forja_editor/src/panels/paths.rs` |
| `crates/forja_editor/src/panels/efeitos.rs` | `crates/forja_editor/src/panels/effects.rs` |
| `crates/forja_editor/src/panels/imagem.rs` | `crates/forja_editor/src/panels/image_view.rs` |
| `crates/forja_editor/src/panels/luz.rs` | `crates/forja_editor/src/panels/light.rs` |
| `crates/forja_editor/src/panels/pincel.rs` | `crates/forja_editor/src/panels/brush.rs` |
| `crates/forja_editor/src/panels/telas.rs` | `crates/forja_editor/src/panels/screens.rs` |
| `crates/forja_editor/src/panels/unidades_esquema.txt` | `crates/forja_editor/src/panels/schema_units.txt` |
| `docs/TEXTOS.md` | `docs/TEXTS.md` |
| `docs/TEXTOS_EN.md` | `docs/TEXTS_EN.md` |

### André (23)

| Old | New |
|---|---|
| `crates/forja_runtime/src/bin/forja_assar.rs` | `crates/forja_runtime/src/bin/forja_bake.rs` |
| `crates/forja_runtime/tests/animacao.rs` | `crates/forja_runtime/tests/animation_scene.rs` |
| `crates/forja_runtime/tests/basico.rs` | `crates/forja_runtime/tests/basic.rs` |
| `crates/forja_runtime/tests/basico_plan.json` | `crates/forja_runtime/tests/basic_plan.json` |
| `crates/forja_runtime/tests/celular.rs` | `crates/forja_runtime/tests/phone.rs` |
| `crates/forja_runtime/tests/dados.rs` | `crates/forja_runtime/tests/data.rs` |
| `crates/forja_runtime/tests/dados/basico/scripts/mover.rhai` | `crates/forja_runtime/tests/data/basic/scripts/move.rhai` |
| `crates/forja_runtime/tests/dados/blocos.png` | `crates/forja_runtime/tests/data/tilemap.png` |
| `crates/forja_runtime/tests/dados/boneco.png` | `crates/forja_runtime/tests/data/character.png` |
| `crates/forja_runtime/tests/dados/gerar.py` | `crates/forja_runtime/tests/data/generate.py` |
| `crates/forja_runtime/tests/dados/robo.glb` | `crates/forja_runtime/tests/data/robot.glb` |
| `crates/forja_runtime/tests/estilos.rs` | `crates/forja_runtime/tests/styles.rs` |
| `crates/forja_runtime/tests/fumaca_pneu.rs` | `crates/forja_runtime/tests/tire_smoke.rs` |
| `crates/forja_runtime/tests/idiomas.rs` | `crates/forja_runtime/tests/languages.rs` |
| `crates/forja_runtime/tests/luz_fixa.rs` | `crates/forja_runtime/tests/baked_light.rs` |
| `crates/forja_runtime/tests/pacotes.rs` | `crates/forja_runtime/tests/packs.rs` |
| `crates/forja_runtime/tests/regioes.rs` | `crates/forja_runtime/tests/regions.rs` |
| `crates/forja_runtime/tests/servicos.rs` | `crates/forja_runtime/tests/services.rs` |
| `crates/forja_runtime/tests/som.rs` | `crates/forja_runtime/tests/sound.rs` |
| `crates/forja_runtime/tests/telas.rs` | `crates/forja_runtime/tests/screens.rs` |
| `crates/forja_runtime/tests/telas_plan.json` | `crates/forja_runtime/tests/screens_plan.json` |
| `crates/forja_runtime/tests/terreno.rs` | `crates/forja_runtime/tests/terrain.rs` |
| `crates/forja_runtime/tests/textura.rs` | `crates/forja_runtime/tests/texture.rs` |

### Caio (1)

| Old | New |
|---|---|
| `crates/forja_core/library/styles/images/ORIGEM.md` | `crates/forja_core/library/styles/images/ORIGIN.md` |

### Caio (confirm) (2)

| Old | New |
|---|---|
| `crates/forja_import/examples/importar.rs` | `crates/forja_import/examples/import.rs` |
| `crates/forja_import/examples/medir.rs` | `crates/forja_import/examples/measure.rs` |

### Thaís (167)

| Old | New |
|---|---|
| `testes/animacao/animacoes/alegre.glb` | `test_scenes/animation/animations/happy.glb` |
| `testes/animacao/animacoes/cansado.glb` | `test_scenes/animation/animations/tired.glb` |
| `testes/animacao/gerar.py` | `test_scenes/animation/generate.py` |
| `testes/animacao/models/figura.glb` | `test_scenes/animation/models/figure.glb` |
| `testes/animacao/models/figura_alta.glb` | `test_scenes/animation/models/figure_tall.glb` |
| `testes/animacao/prova.json` | `test_scenes/animation/proof.json` |
| `testes/animacao/scenes/multidao.scene.json` | `test_scenes/animation/scenes/crowd.scene.json` |
| `testes/animacao/scenes/multidao_sem_ik.scene.json` | `test_scenes/animation/scenes/crowd_no_ik.scene.json` |
| `testes/animacao/scenes/trinta.scene.json` | `test_scenes/animation/scenes/thirty.scene.json` |
| `testes/animacao/scenes/trinta_ik.scene.json` | `test_scenes/animation/scenes/thirty_ik.scene.json` |
| `testes/animacao/scenes/trinta_vazio.scene.json` | `test_scenes/animation/scenes/thirty_empty.scene.json` |
| `testes/animacao/scripts/manivela.rhai` | `test_scenes/animation/scripts/crank.rhai` |
| `testes/animacao/scripts/multidao.rhai` | `test_scenes/animation/scripts/crowd.rhai` |
| `testes/animacao/scripts/trinta.rhai` | `test_scenes/animation/scripts/thirty.rhai` |
| `testes/basico/scripts/mover.rhai` | `test_scenes/basic/scripts/move.rhai` |
| `testes/blocos/images/blocos.png` | `test_scenes/tilemap/images/tilemap.png` |
| `testes/blocos/images/boneco.png` | `test_scenes/tilemap/images/character.png` |
| `testes/caminhos/gerar.py` | `test_scenes/paths/generate.py` |
| `testes/caminhos/prova.json` | `test_scenes/paths/proof.json` |
| `testes/caminhos/scenes/vazia.scene.json` | `test_scenes/paths/scenes/empty.scene.json` |
| `testes/caminhos/scripts/passeio.rhai` | `test_scenes/paths/scripts/stroll.rhai` |
| `testes/celular/scripts/bola.rhai` | `test_scenes/phone/scripts/ball.rhai` |
| `testes/celular/scripts/painel.rhai` | `test_scenes/phone/scripts/panel.rhai` |
| `testes/dados/data/grupos.json` | `test_scenes/data/data/groups.json` |
| `testes/dados/data/itens.json` | `test_scenes/data/data/items.json` |
| `testes/dados/data/regras_do_dia.json` | `test_scenes/data/data/day_rules.json` |
| `testes/dados/escala.py` | `test_scenes/data/scale.py` |
| `testes/dados/gerar.py` | `test_scenes/data/generate.py` |
| `testes/dados/prova.json` | `test_scenes/data/proof.json` |
| `testes/dados/scripts/catalogo.rhai` | `test_scenes/data/scripts/catalog.rhai` |
| `testes/luz/prova_horas.py` | `test_scenes/light/proof_hours.py` |
| `testes/luz/scenes/atmosfera.scene.json` | `test_scenes/light/scenes/atmosphere.scene.json` |
| `testes/luz/scenes/atmosfera_tarde.scene.json` | `test_scenes/light/scenes/atmosphere_afternoon.scene.json` |
| `testes/luz/scenes/giroflex.scene.json` | `test_scenes/light/scenes/beacon.scene.json` |
| `testes/luz_fixa/gerar.py` | `test_scenes/baked_light/generate.py` |
| `testes/luz_fixa/scenes/bairro.scene.json` | `test_scenes/baked_light/scenes/neighborhood.scene.json` |
| `testes/luz_fixa/scripts/vai_e_volta.rhai` | `test_scenes/baked_light/scripts/back_and_forth.rhai` |
| `testes/materiais/gerar.py` | `test_scenes/materials/generate.py` |
| `testes/materiais/models/luminaria.glb` | `test_scenes/materials/models/lamp.glb` |
| `testes/materiais/scenes/metais.scene.json` | `test_scenes/materials/scenes/metals.scene.json` |
| `testes/materiais/scenes/muitos.scene.json` | `test_scenes/materials/scenes/many.scene.json` |
| `testes/materiais/scenes/muitos_sem.scene.json` | `test_scenes/materials/scenes/many_without.scene.json` |
| `testes/materiais/scripts/aparencias.rhai` | `test_scenes/materials/scripts/looks.rhai` |
| `testes/pacotes/images/cena2/blocos.png` | `test_scenes/packs/images/scene2/tilemap.png` |
| `testes/pacotes/images/fase2/blocos.png` | `test_scenes/packs/images/level2/tilemap.png` |
| `testes/pacotes/images/inicio/tijolo.png` | `test_scenes/packs/images/start/brick.png` |
| `testes/pacotes/prova.json` | `test_scenes/packs/proof.json` |
| `testes/pacotes/scenes/fase2.scene.json` | `test_scenes/packs/scenes/level2.scene.json` |
| `testes/pacotes/scripts/carregar.rhai` | `test_scenes/packs/scripts/load.rhai` |
| `testes/pacotes/scripts/fase.rhai` | `test_scenes/packs/scripts/level.rhai` |
| `testes/particulas/particles/fumaca_rapida.particles.json` | `test_scenes/particles/particles/fast_smoke.particles.json` |
| `testes/particulas/scenes/contato.scene.json` | `test_scenes/particles/scenes/contact.scene.json` |
| `testes/particulas/scenes/raio.scene.json` | `test_scenes/particles/scenes/lightning.scene.json` |
| `testes/particulas/scripts/veiculo.rhai` | `test_scenes/particles/scripts/vehicle.rhai` |
| `testes/regioes/gerar.py` | `test_scenes/regions/generate.py` |
| `testes/regioes/images/fachada_0.png` | `test_scenes/regions/images/facade_0.png` |
| `testes/regioes/images/fachada_1.png` | `test_scenes/regions/images/facade_1.png` |
| `testes/regioes/images/fachada_10.png` | `test_scenes/regions/images/facade_10.png` |
| `testes/regioes/images/fachada_11.png` | `test_scenes/regions/images/facade_11.png` |
| `testes/regioes/images/fachada_12.png` | `test_scenes/regions/images/facade_12.png` |
| `testes/regioes/images/fachada_13.png` | `test_scenes/regions/images/facade_13.png` |
| `testes/regioes/images/fachada_14.png` | `test_scenes/regions/images/facade_14.png` |
| `testes/regioes/images/fachada_15.png` | `test_scenes/regions/images/facade_15.png` |
| `testes/regioes/images/fachada_16.png` | `test_scenes/regions/images/facade_16.png` |
| `testes/regioes/images/fachada_17.png` | `test_scenes/regions/images/facade_17.png` |
| `testes/regioes/images/fachada_18.png` | `test_scenes/regions/images/facade_18.png` |
| `testes/regioes/images/fachada_19.png` | `test_scenes/regions/images/facade_19.png` |
| `testes/regioes/images/fachada_2.png` | `test_scenes/regions/images/facade_2.png` |
| `testes/regioes/images/fachada_20.png` | `test_scenes/regions/images/facade_20.png` |
| `testes/regioes/images/fachada_21.png` | `test_scenes/regions/images/facade_21.png` |
| `testes/regioes/images/fachada_22.png` | `test_scenes/regions/images/facade_22.png` |
| `testes/regioes/images/fachada_23.png` | `test_scenes/regions/images/facade_23.png` |
| `testes/regioes/images/fachada_24.png` | `test_scenes/regions/images/facade_24.png` |
| `testes/regioes/images/fachada_25.png` | `test_scenes/regions/images/facade_25.png` |
| `testes/regioes/images/fachada_26.png` | `test_scenes/regions/images/facade_26.png` |
| `testes/regioes/images/fachada_27.png` | `test_scenes/regions/images/facade_27.png` |
| `testes/regioes/images/fachada_28.png` | `test_scenes/regions/images/facade_28.png` |
| `testes/regioes/images/fachada_29.png` | `test_scenes/regions/images/facade_29.png` |
| `testes/regioes/images/fachada_3.png` | `test_scenes/regions/images/facade_3.png` |
| `testes/regioes/images/fachada_4.png` | `test_scenes/regions/images/facade_4.png` |
| `testes/regioes/images/fachada_5.png` | `test_scenes/regions/images/facade_5.png` |
| `testes/regioes/images/fachada_6.png` | `test_scenes/regions/images/facade_6.png` |
| `testes/regioes/images/fachada_7.png` | `test_scenes/regions/images/facade_7.png` |
| `testes/regioes/images/fachada_8.png` | `test_scenes/regions/images/facade_8.png` |
| `testes/regioes/images/fachada_9.png` | `test_scenes/regions/images/facade_9.png` |
| `testes/regioes/models/figura.glb` | `test_scenes/regions/models/figure.glb` |
| `testes/regioes/models/figura_alta.glb` | `test_scenes/regions/models/figure_tall.glb` |
| `testes/regioes/models/poste.glb` | `test_scenes/regions/models/pole.glb` |
| `testes/regioes/scenes/cidade.scene.json` | `test_scenes/regions/scenes/city.scene.json` |
| `testes/regioes/scenes/cidade_regioes.scene.json` | `test_scenes/regions/scenes/city_regions.scene.json` |
| `testes/regioes/scripts/gerente.rhai` | `test_scenes/regions/scripts/manager.rhai` |
| `testes/servicos/prova.json` | `test_scenes/services/proof.json` |
| `testes/servicos/scripts/placar.rhai` | `test_scenes/services/scripts/scoreboard.rhai` |
| `testes/servicos/scripts/servicos.rhai` | `test_scenes/services/scripts/services.rhai` |
| `testes/shader/gerar.py` | `test_scenes/shader/generate.py` |
| `testes/shader/medir_release.py` | `test_scenes/shader/measure_release.py` |
| `testes/shader/prova.json` | `test_scenes/shader/proof.json` |
| `testes/shader/prova_dados.json` | `test_scenes/shader/proof_data.json` |
| `testes/shader/prova_dados8.json` | `test_scenes/shader/proof_data8.json` |
| `testes/shader/prova_erro.json` | `test_scenes/shader/proof_error.json` |
| `testes/shader/prova_textura.json` | `test_scenes/shader/proof_texture.json` |
| `testes/shader/scenes/dados.scene.json` | `test_scenes/shader/scenes/data.scene.json` |
| `testes/shader/scenes/dados8.scene.json` | `test_scenes/shader/scenes/data8.scene.json` |
| `testes/shader/scenes/erro.scene.json` | `test_scenes/shader/scenes/error.scene.json` |
| `testes/shader/scenes/muitos.scene.json` | `test_scenes/shader/scenes/many.scene.json` |
| `testes/shader/scenes/muitos_sem.scene.json` | `test_scenes/shader/scenes/many_without.scene.json` |
| `testes/shader/scenes/muitos_tex.scene.json` | `test_scenes/shader/scenes/many_tex.scene.json` |
| `testes/shader/scenes/textura.scene.json` | `test_scenes/shader/scenes/texture.scene.json` |
| `testes/shader/scripts/troca_imagem.rhai` | `test_scenes/shader/scripts/swap_image.rhai` |
| `testes/shader/scripts/vitrine.rhai` | `test_scenes/shader/scripts/showcase.rhai` |
| `testes/shader/shaders/mostra_dado.wgsl` | `test_scenes/shader/shaders/show_data.wgsl` |
| `testes/shader/shaders/quebrado.wgsl` | `test_scenes/shader/shaders/broken.wgsl` |
| `testes/shader/textures/relevo.png` | `test_scenes/shader/textures/heightmap.png` |
| `testes/shader/textures/tabuas.png` | `test_scenes/shader/textures/planks.png` |
| `testes/shader/textures/tijolo.png` | `test_scenes/shader/textures/brick.png` |
| `testes/som/gerar.py` | `test_scenes/sound/generate.py` |
| `testes/som/prova.json` | `test_scenes/sound/proof.json` |
| `testes/som/scenes/muitos.scene.json` | `test_scenes/sound/scenes/many.scene.json` |
| `testes/som/scenes/muitos_sem.scene.json` | `test_scenes/sound/scenes/many_without.scene.json` |
| `testes/som/scenes/outra.scene.json` | `test_scenes/sound/scenes/other.scene.json` |
| `testes/som/scripts/afasta.rhai` | `test_scenes/sound/scripts/push_away.rhai` |
| `testes/som/scripts/batida.rhai` | `test_scenes/sound/scripts/crash.rhai` |
| `testes/som/scripts/continua.rhai` | `test_scenes/sound/scripts/keep_going.rhai` |
| `testes/som/scripts/maquina.rhai` | `test_scenes/sound/scripts/machine.rhai` |
| `testes/som/scripts/musica.rhai` | `test_scenes/sound/scripts/music.rhai` |
| `testes/som/sounds/agitada.ogg` | `test_scenes/sound/sounds/upbeat.ogg` |
| `testes/som/sounds/calma.ogg` | `test_scenes/sound/sounds/calm.ogg` |
| `testes/som/sounds/motor_lento.ogg` | `test_scenes/sound/sounds/engine_slow.ogg` |
| `testes/som/sounds/motor_medio.ogg` | `test_scenes/sound/sounds/engine_mid.ogg` |
| `testes/som/sounds/motor_rapido.ogg` | `test_scenes/sound/sounds/engine_fast.ogg` |
| `testes/telas/images/moldura_botao.png` | `test_scenes/screens/images/button_frame.png` |
| `testes/telas/scenes/estilos.scene.json` | `test_scenes/screens/scenes/styles.scene.json` |
| `testes/telas/scenes/idiomas.scene.json` | `test_scenes/screens/scenes/languages.scene.json` |
| `testes/telas/scenes/lista_e_abas.scene.json` | `test_scenes/screens/scenes/list_and_tabs.scene.json` |
| `testes/telas/scenes/teclado.scene.json` | `test_scenes/screens/scenes/keyboard.scene.json` |
| `testes/telas/scripts/estilos.rhai` | `test_scenes/screens/scripts/styles.rhai` |
| `testes/telas/scripts/idiomas.rhai` | `test_scenes/screens/scripts/languages.rhai` |
| `testes/telas/scripts/pausa.rhai` | `test_scenes/screens/scripts/pause.rhai` |
| `testes/telas/scripts/teclado.rhai` | `test_scenes/screens/scripts/keyboard.rhai` |
| `testes/telas/scripts/telas.rhai` | `test_scenes/screens/scripts/screens.rhai` |
| `testes/terreno/images/pintura.png` | `test_scenes/terrain/images/paint.png` |
| `testes/terreno/images/relevo.png` | `test_scenes/terrain/images/heightmap.png` |
| `testes/terreno/models/luminaria.glb` | `test_scenes/terrain/models/lamp.glb` |
| `testes/terreno/models/robo.glb` | `test_scenes/terrain/models/robot.glb` |
| `testes/terreno/prova.json` | `test_scenes/terrain/proof.json` |
| `testes/terreno/prova_andar.json` | `test_scenes/terrain/proof_walk.json` |
| `testes/terreno/scenes/andar.scene.json` | `test_scenes/terrain/scenes/walk.scene.json` |
| `testes/terreno/scenes/andar_grande.scene.json` | `test_scenes/terrain/scenes/walk_large.scene.json` |
| `testes/terreno/scenes/grande.scene.json` | `test_scenes/terrain/scenes/large.scene.json` |
| `testes/terreno/scenes/grande_sem_lod.scene.json` | `test_scenes/terrain/scenes/large_no_lod.scene.json` |
| `testes/terreno/scenes/relevo.scene.json` | `test_scenes/terrain/scenes/heightmap.scene.json` |
| `testes/terreno/scenes/vale.scene.json` | `test_scenes/terrain/scenes/valley.scene.json` |
| `testes/terreno/scenes/veiculo.scene.json` | `test_scenes/terrain/scenes/vehicle.scene.json` |
| `testes/terreno/scenes/versoes.scene.json` | `test_scenes/terrain/scenes/versions.scene.json` |
| `testes/terreno/scripts/andar_agente.rhai` | `test_scenes/terrain/scripts/walk_agent.rhai` |
| `testes/terreno/scripts/andar_alvo.rhai` | `test_scenes/terrain/scripts/walk_target.rhai` |
| `testes/terreno/scripts/andar_juiz.rhai` | `test_scenes/terrain/scripts/walk_judge.rhai` |
| `testes/terreno/scripts/camera_baixa.rhai` | `test_scenes/terrain/scripts/camera_low.rhai` |
| `testes/terreno/scripts/juiz.rhai` | `test_scenes/terrain/scripts/judge.rhai` |
| `testes/terreno/scripts/veiculo.rhai` | `test_scenes/terrain/scripts/vehicle.rhai` |
| `testes/veiculo/gerar.py` | `test_scenes/vehicle/generate.py` |
| `testes/veiculo/models/armario.glb` | `test_scenes/vehicle/models/cabinet.glb` |
| `testes/veiculo/prova.json` | `test_scenes/vehicle/proof.json` |
| `testes/veiculo/scenes/muitos.scene.json` | `test_scenes/vehicle/scenes/many.scene.json` |
| `testes/veiculo/scripts/armario.rhai` | `test_scenes/vehicle/scripts/cabinet.rhai` |
| `testes/veiculo/scripts/carro.rhai` | `test_scenes/vehicle/scripts/car.rhai` |
| `testes/veiculo/scripts/circulo.rhai` | `test_scenes/vehicle/scripts/circle.rhai` |

## 6. Check after each commit

```sh
git ls-files | tr '/' '\n' | sort -u   # read the list: no Portuguese name left in your paths
sh scripts/check.sh                     # new name after Rodrigo's commit: see §5
```
