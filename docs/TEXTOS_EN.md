# Forja: English text catalog (EN)

Version 0.2, 2026-12-18. Owner: Lara (Product). User decision (2026-12-17): make the English version in
stages. User rule (2026-12-18): skills, MCP, CLI, README and docs are always in English (`AGENTS.md`).

## 0. How it works

- **Same keys as `TEXTOS.md`.** This file holds only the translation. Portuguese stays the base: a new key
  goes into `TEXTOS.md` first.
- **Missing translation = shows in Portuguese.** The editor never shows the key or an empty text.
- **A key that exists only here is an error:** `gerar_textos.py` stops and the editor test fails.
- **Same variables:** `{nome}`, `{n}` etc. with the same names as in Portuguese. Plural with `_um` and `_varios`,
  as in Portuguese.
- **Scope:** these two catalogs are only for the editor interface, which speaks Portuguese and English
  (Preferences). Everything else the engine says goes in English only, with no catalog.
- **Stages:**
  1. **Done (2026-12-17):** the editor reads this file, with the language selector in Preferences (`prefs.idioma`).
  2. **When the effects front calms down:** translation of the rest of the editor (components, fields, options,
     problems), with review by a native speaker before any launch.
  3. **Now a rule (user, 2026-12-18), no longer "before launch":** MCP (tool descriptions and the AI guide),
     skills, CLI (`forja --help`, outputs and errors), README and docs are always in English. Engine messages
     (`validate`) go out in English; where the editor shows them, it uses the Portuguese from `TEXTOS.md`.
     Owners: Caio (MCP and engine messages), Mateus (CLI), Fernanda (editor in Portuguese), Rodrigo (README,
     `AGENTS.md`, skills), each owner for their docs. File names and paths stay as they are.
     Example games follow later, when they ship.
- **Already translated:** common texts, start screen, top bar, tabs, status bar, hierarchy, palette, console,
  problems, toasts, errors, dialogs, time, preferences, game features (§20) and phase 2 (§23.3). The rest comes
  in stage 2, because it still changes every day.

## 1. Voice in English

1. **Sentence case** everywhere: "Open project", not "Open Project".
2. Verb first on buttons and commands: "Create game", "Open project".
3. Short sentences, no programmer jargon. People who use Forja do not code.
4. Error = what happened + how to fix it. No "Oops!" and no "fatal error".
5. Ellipsis (…) only when it opens another window or asks for more data, as in Portuguese.
6. Inspector field label (`campo.*`): up to 14 characters, as in Portuguese.

## 2. Glossary

| Portuguese | English | Do not use |
|---|---|---|
| jogo / projeto | game / project | workspace |
| cena | scene | level (only for an actual level) |
| objeto | object | GameObject, entity, node |
| nome (do objeto) | name | id |
| componente | component | |
| molde | template | prefab |
| etiqueta | tag | label |
| script | script | source code, behaviour |
| jogar / parar | play / stop | run, execute |
| gerar app | build app | compile |
| problema | problem | issue, warning (in the label) |
| IA | AI | agent, bot, LLM |
| Modo de teste | Test mode | debug mode |

## 3. Texts

| Key | Text | Notes |
|---|---|---|
| `app.nome` | Forja | brand, not translated |
| `app.slogan` | Make mobile games together with your AI | |
| `comum.cancelar` | Cancel | |
| `comum.salvar` | Save | |
| `comum.nao_salvar` | Don't save | |
| `comum.fechar` | Close | |
| `comum.copiar` | Copy | |
| `comum.excluir` | Delete | |
| `comum.renomear` | Rename | |
| `comum.duplicar` | Duplicate | |
| `comum.desfazer` | Undo | |
| `comum.refazer` | Redo | |
| `comum.buscar` | Search | |
| `comum.escolher` | Choose… | |
| `comum.escolher_arquivo` | Choose file… | |
| `comum.trocar` | Change… | |
| `comum.carregando` | Loading… | |
| `comum.ok` | Done | |
| `comum.tentar_de_novo` | Try again | |
| `comum.abrir_pasta` | Open folder | |
| `comum.mostrar_detalhes` | Show details | |
| `comum.ocultar_detalhes` | Hide details | |
| `inicio.novo.titulo` | New game | |
| `inicio.novo.nome_placeholder` | Game name | |
| `inicio.novo.nome_invalido` | Use at least one letter in the name. | |
| `inicio.novo.previa` | Folder: {pasta} · Package: {id} | |
| `inicio.novo.modelo` | Template | |
| `inicio.novo.modelo.branco3d` | Blank 3D | |
| `inicio.criar` | Create game… | |
| `inicio.criar.dialogo` | Where to save the game | |
| `inicio.abrir` | Open project… | |
| `inicio.abrir.dialogo` | Open Forja project | |
| `inicio.abrir_existente` | Open this project | |
| `inicio.recentes` | Recent | |
| `inicio.recente.aberto_em` | Opened {quando} | |
| `inicio.recente.sumiu` | Folder not found | |
| `inicio.recente.remover` | Remove from list | |
| `inicio.vazio.titulo` | Start your first game | |
| `inicio.vazio.texto` | Create a blank game and ask your AI to build the first level. | |
| `inicio.cartao.novo.titulo` | New game | |
| `inicio.cartao.novo.texto` | Start a game from scratch. | |
| `inicio.cartao.abrir.titulo` | Open project | |
| `inicio.cartao.abrir.texto` | Continue a game on this computer. | |
| `inicio.cartao.ia.titulo` | Connect AI | |
| `inicio.cartao.ia.texto` | Connect Claude Code or Codex to Forja. | |
| `tempo.agora` | just now | |
| `tempo.minutos_um` | 1 minute ago | |
| `tempo.minutos_varios` | {n} minutes ago | |
| `tempo.horas_um` | 1 hour ago | |
| `tempo.horas_varios` | {n} hours ago | |
| `tempo.ontem` | yesterday | |
| `tempo.dias_varios` | {n} days ago | |
| `barra.projeto.abrir_outro` | Open another project… | |
| `barra.projeto.configuracoes` | Project settings… | |
| `barra.projeto.tela_inicial` | Back to start screen | |
| `barra.cena` | Scene: {nome} | |
| `barra.cena.nova` | New scene… | |
| `barra.cena.nova.titulo` | Name of the new scene | |
| `barra.desfazer.dica` | Undo (⌘Z). Also undoes what the AI changed | |
| `barra.refazer.dica` | Redo (⇧⌘Z) | |
| `barra.jogar` | Play | |
| `barra.pausar` | Pause | |
| `barra.continuar` | Resume | |
| `barra.parar` | Stop | |
| `barra.gerar_app` | Build app | |
| `barra.gerar_app.android` | Android (test APK) | |
| `barra.gerar_app.ios` | iPhone (simulator) | |
| `barra.gerar_app.android_loja` | Android for the store (AAB) | |
| `barra.gerar_app.iphone_aparelho` | Real iPhone | |
| `barra.gerar_app.iphone_loja` | iPhone for the store (TestFlight) | |
| `barra.ia` | AI | |
| `barra.jogar.dica` | Play (⌘P) | |
| `barra.pausar.dica` | Pause (⌘⇧P) | |
| `barra.continuar.dica` | Resume (⌘⇧P) | |
| `barra.parar.dica` | Stop (⌘P) | |
| `barra.trilha.projeto.dica` | Project: open another, settings, start screen | |
| `barra.trilha.cena.dica` | Switch scene | |
| `barra.prefs.dica` | Preferences (⌘,) | |
| `barra.som.silenciar.dica` | Mute the game (editor only) | |
| `barra.som.ligar.dica` | Unmute the game (editor only) | |
| `aba.cena` | Scene | |
| `aba.jogo` | Game | |
| `aba.nao_salvo.dica` | Unsaved changes | |
| `status.editando` | Editing | |
| `status.jogando` | Playing | |
| `status.pausado` | Paused | |
| `status.objetos_um` | {cena} · 1 object | |
| `status.objetos_varios` | {cena} · {n} objects | |
| `status.problemas.dica` | {e} errors, {a} warnings. Click to see | |
| `status.ia_desconectada` | AI not connected | |
| `status.ia_aguardando` | Waiting for the AI | |
| `status.ia_conectada` | AI connected | |
| `status.fps` | {n} fps | |
| `status.gerando` | Building {alvo}… | |
| `status.gerando_progresso` | {alvo} · {pct}% | |
| `status.ao_vivo` | Playing · edits are saved | |
| `status.celular_conectado` | Phone connected · {ms} ms | |
| `status.celular_conectado.dica` | {aparelho}. Each change arrives in {ms} ms. | |
| `status.celular_reconectando` | Reconnecting to the phone… | |
| `status.celular_desconectado` | Phone disconnected | |
| `hier.titulo` | Hierarchy | |
| `hier.secao.objetos` | Objects | |
| `hier.add.dica` | Add object | |
| `hier.buscar` | Search object | |
| `hier.sem_resultado` | No object with "{busca}" | |
| `hier.molde` | template | |
| `hier.menu.duplicar` | Duplicate | |
| `hier.menu.renomear` | Rename | |
| `hier.menu.excluir` | Delete | |
| `hier.menu.virar_molde` | Turn into template | |
| `hier.menu.desfazer_molde` | Use as a normal object | |
| `hier.menu.ocultar` | Hide in editor | |
| `hier.menu.copiar_nome` | Copy name | |
| `hier.menu.adicionar_filho` | Add inside | |
| `hier.soltar_raiz` | Drop here to take it out of the group | |
| `hier.scripts` | Scripts | |
| `paleta.placeholder` | Search command, object, file or scene | |
| `paleta.dica` | > commands   @ objects   # files | |
| `paleta.vazio` | Nothing found for "{busca}" | |
| `paleta.grupo.recentes` | Recent | |
| `paleta.grupo.comandos` | Commands | |
| `paleta.grupo.objetos` | Objects | |
| `paleta.grupo.arquivos` | Files | |
| `paleta.grupo.cenas` | Scenes | |
| `paleta.indisponivel.sem_selecao` | Select an object first | |
| `paleta.indisponivel.jogando` | Stop the game first | |
| `atalhos.titulo` | Shortcuts | |
| `console.titulo` | Console | |
| `console.limpar` | Clear | |
| `console.filtro.tudo` | All | |
| `console.filtro.avisos` | Warnings | |
| `console.filtro.erros` | Errors | |
| `console.vazio.titulo` | Nothing here yet | |
| `console.vazio.texto` | Messages from the game, scripts and AI show up here. | |
| `console.origem_celular` | phone | |
| `console.vibrou` | Vibration {forca} | |
| `console.musica` | Music: {arquivo} | |
| `problemas.titulo` | Problems | |
| `problemas.nenhum` | No problems in this scene | |
| `problemas.vazio.texto` | All set to play and build the app. | |
| `problemas.mostrar` | Show | |
| `problemas.arquivo_linha` | {arquivo}, line {linha} | |
| `problemas.conserto` | Fix: | |
| `problemas.abrir_dados` | Open the file at this line | |
| `toast.projeto_aberto` | {nome} opened | |
| `toast.projeto_criado` | {nome} created. Connect your AI to start. | |
| `toast.salvo` | Saved | |
| `toast.copiado` | Copied | |
| `toast.corrija_antes_de_jogar` | Fix {n} problems before playing. | |
| `toast.erro_no_script` | Error in {arquivo}, line {l} | |
| `toast.ia_mudou_cena` | The AI {resumo} | {resumo} comes from the engine; Caio moves it to English (stage 3) |
| `toast.ia_mudou_script` | The AI changed {arquivo} | |
| `toast.excluido` | Deleted · Undo | |
| `toast.excluido_varios` | {nome} and {n} more deleted · Undo | |
| `toast.renomeou` | "{antigo}" is now called "{novo}". | |
| `toast.renomeou_scripts` | "{antigo}" is now called "{novo}". Used in: {scripts}. | |
| `erro.pasta_sem_projeto` | This folder has no Forja game. Choose the folder that has the forja.json file. | |
| `erro.projeto_ja_existe` | There is already a game in this folder. | |
| `erro.nome_repetido` | There is already an object called "{nome}". Choose another name. | |
| `erro.nome_vazio` | The name can't be empty. | |
| `erro.nao_gravou` | Couldn't save {arquivo}. Check that the folder exists and the disk has space. | |
| `erro.nao_leu` | Couldn't open {arquivo}. | |
| `erro.cena_com_erro_no_disco` | The scene on disk has an error and wasn't loaded. Ask the AI to fix it or undo the last change. | |
| `erro.id_pacote_invalido` | Use lowercase letters, numbers and dots, like com.studio.game. | |
| `dialogo.salvar_antes.titulo` | Save changes to {arquivo}? | |
| `dialogo.salvar_antes.texto` | If you don't save, the changes will be lost. | |
| `dialogo.desfazer_ate` | Undo this change and the {n} that came after? | |
| `dialogo.restaurar_prefs` | Reset all preferences to default? | |
| `prefs.titulo` | Preferences | |
| `prefs.buscar` | Search preference | |
| `prefs.geral` | General | |
| `prefs.abrir_ultimo` | Open the last project on start | |
| `prefs.idioma` | Editor language | |
| `prefs.idioma.dica` | Changes right away. Text without a translation yet shows in Portuguese. | |
| `prefs.idioma.pt` | Português | always in its own language |
| `prefs.idioma.en` | English | always in its own language |
| `prefs.aparencia` | Appearance | |
| `prefs.tamanho_interface` | Interface size | |
| `prefs.reduzir_movimento` | Reduce motion | |
| `prefs.codigo` | Code editor | |
| `prefs.fonte_codigo` | Code font size | |
| `prefs.salvar_ao_trocar` | Save when switching tabs | |
| `prefs.cena` | Scene | |
| `prefs.velocidade_camera` | Camera speed | |
| `prefs.velocidade.lenta` | Slow | |
| `prefs.velocidade.media` | Medium | |
| `prefs.velocidade.rapida` | Fast | |
| `prefs.atalhos` | Shortcuts | |
| `prefs.restaurar` | Reset to defaults | |
| `imagem.ajustar` | Fit | |
| `imagem.ajustar.dica` | Show the whole image | |
| `imagem.tamanho_real.dica` | Actual size (100%) | |
| `imagem.grade` | Show grid | |
| `imagem.grade.dica` | Frames of {largura} × {altura} px | |
| `imagem.abrir_app` | Open in default app | |
| `imagem.info` | {largura} × {altura} px · {tamanho} · {alfa} | |
| `imagem.com_transparencia` | with transparency | |
| `imagem.sem_transparencia` | no transparency | |
| `imagem.reduzida` | shown reduced to {lado} px | |
| `imagem.erro` | Couldn't open {arquivo}: {erro} | |
| `campo.preset` | Style | Visual, Particles and Animate; the gallery label |
| `campo.clearcoat` | Clear coat | |
| `comp.materials` | Materials by part | |
| `campo.clearcoat_roughness` | Coat roughness | |
| `campo.emissive_color` | Glow color | |
| `campo.unlit` | Unlit | |
| `problema.materials_no_model` | {objeto} has Materials by part but no 3D Model or 3D Shape. | |
| `conserto.materials_no_model` | Move the Materials by part to the model object. | |
| `opcao.low_smoke` | Low smoke | |
| `opcao.flash` | Flash | |
| `opcao.smoke_jet` | Smoke jet | |
| `opcao.flame_jet` | Flame jet | |
| `opcao.contact_sparks` | Contact sparks | |
| `opcao.lightning` | Lightning | |
| `opcao.ground_glow` | Ground glow | |
| `campo.on_floor` | Spawn on floor | |
| `campo.delay` | Delay | |
| `campo.on_hit` | On hit | |
| `campo.blink` | Blink | |
| `campo.bolt` | Lightning bolt | |
| `campo.emit_from` | Emit from | |
| `campo.rate_by_speed` | Rate by speed | |
| `campo.inherit` | Inherit motion | |
| `comp.camera_view` | Camera on screen |  |
| `campo.texture_tile` | Repeat every |  |
| `campo.follow_offset` | Distance from target |  |
| `campo.follow_turn` | Turns with target |  |
| `campo.round` | Round |  |
| `campo.mirror` | Mirrored |  |
| `campo.border_color` | Border color |  |
| `campo.resolution` | Resolution |  |
| `campo.material` | Material | |
| `comp.model_part` | Model part | |
| `campo.block` | Blocks touch | |
| `campo.font_size` | Font size | |
| `campo.item` | Item template | |
| `campo.item_size` | Item size | |
| `campo.labels` | Tab names | |
| `campo.layer` | Layer | |
| `campo.max_length` | Max letters | |
| `campo.of` | Model object | |
| `campo.open` | Open tab | |
| `campo.pages` | Pages | |
| `campo.part` | Part | |
| `campo.selected_color` | Open tab color | |
| `campo.slice_scale` | Corner size | |
| `campo.steer_angle` | Steer angle | |
| `campo.text_color` | Text color | |
| `campo.animations_from` | Animations from | |
| `campo.animation_sets` | Animation sets | |
| `campo.animation_set` | Active set | |
| `opcao.sem_conjunto` | None | |
| `comp.ik` | 2-bone IK | |
| `campo.chains` | Chains | |
| `campo.bone` | Tip bone | |
| `campo.weight` | Weight | |
| `problema.unknown_animation_set` | {objeto} uses an animation set that does not exist. | |
| `conserto.unknown_animation_set` | Pick a set from the Active set list. | |
| `problema.ik_without_model` | {objeto} has 2-bone IK but no 3D Model. | |
| `conserto.ik_without_model` | Move the IK to the character object. | |
| `problema.unknown_bone` | {objeto} asks the IK for a bone the model does not have. | |
| `conserto.unknown_bone` | Type the hand or foot name as it is in the .glb. | |
| `problema.ik_weight` | {objeto} has an IK weight outside 0 to 1. | |
| `conserto.ik_weight` | Use a weight from 0 to 1. | |
| `opcao.object` | Object | |
| `opcao.wheels` | Wheels | |
| `opcao.wheel_slip` | Slipping wheels | |
| `opcao.contacts` | Contact points | |
| `comp.path_graph` | Path network | |
| `campo.links` | Links | |
| `campo.pitch` | Pitch | |
| `campo.channel` | Channel | |
| `campo.near_som` | Full within | |
| `campo.far_som` | Range | |
| `campo.falloff` | Falloff | |
| `campo.far_muffle` | Far muffle | |
| `campo.fade_in_som` | Fade in | |
| `campo.bpm` | Beats/min | |
| `campo.wheel_offset` | Spread | |
| `campo.a` | Point A | |
| `campo.b` | Point B | |
| `campo.one_way` | One way | |
| `campo.priority` | Priority | |
| `campo.side` | Lane offset | |
| `campo.corner` | Corner | |
| `campo.room` | Dodge room | |
| `comp.tilt` | Tilt | |
| `campo.sensitivity` | Sensitivity | |
| `comp.crowd` | Crowd | |
| `campo.graph` | Network | |
| `campo.templates` | Templates | |
| `campo.count` | Count | |
| `campo.near` | Appear from | |
| `campo.far` | Recycle past | |
| `campo.around` | Around | |
| `campo.move_animation` | Moving anim. | |
| `campo.idle_animation` | Idle anim. | |
| `insp.material` | Material | |
| `insp.material.dica` | Changes color, shine and texture at once. You can undo it. | |
| `insp.material.nenhum` | None | |
| `insp.material.personalizado` | Custom | |
| `comp.shader` | Project shader | |
| `insp.shader_exemplos` | Examples | |
| `insp.shader_exemplos.dica` | Copies an example shader into the project's shaders/ folder and uses it on this object. Then it is yours to edit. | |
| `insp.shader_sem_parametros` | This shader has no parameters. Write // @param lines in the file to show them here. | |
| `problema.shader_error` | The shader of "{objeto}" has an error. | |
| `problema.shader_param` | "{objeto}" uses a parameter the shader does not have, or with the wrong type. | |
| `problema.shader_no_mesh` | {objeto} has a Project shader but no 3D Model or 3D Shape. | |
| `campo.style` | Style | |
| `campo.disabled` | Disabled | |
| `estilo.nenhum` | No style | |
| `estilo.do_projeto` | In this project | |
| `estilo.da_biblioteca` | From the library | |
| `estilo.copiado` | {nome} copied to styles/ | |
| `cena.dica_caminhos` | Drag the points (Shift moves up and down). Click a line to add a point. Delete removes the chosen point. | |
| `comp.terrain` | Terrain | |
| `campo.heightmap` | Height map | |
| `campo.layers` | Textures | |
| `campo.splatmap` | Paint mask | |
| `campo.texture_scale` | Repeat every | |
| `campo.lod_distance` | Detail up to | |
| `comp.lod` | Lighter versions | |
| `campo.levels` | Versions | |
| `campo.model` | Model | |
| `campo.distance` | Distance | |
| `add.terreno` | Terrain | |
| `problema.heightmap_missing` | {objeto} is a terrain without a height map. | |
| `conserto.heightmap_missing` | Pick a grayscale image in the Height map field. | |
| `problema.terrain_value` | {objeto} has an invalid size in Terrain. | |
| `conserto.terrain_value` | Use a width and depth greater than zero. | |
| `problema.terrain_layers` | {objeto} has more than 4 textures in Terrain. | |
| `conserto.terrain_layers` | Keep 1 to 4 textures. | |
| `problema.terrain_alone` | {objeto} has Terrain together with a 3D Shape, 3D Model or Tile map. | |
| `conserto.terrain_alone` | Move the other component to a separate object. | |
| `problema.lod_without_model` | {objeto} has Lighter versions but no 3D Model. | |
| `conserto.lod_without_model` | Add a 3D Model or remove Lighter versions. | |
| `jogo.montar.dica` | Drag to move. Pull the corner to resize. | |
| `jogo.montar.encaixe` | Pinned to: {canto} | |
| `opcao.top_left` | Top left | |
| `opcao.top` | Top | |
| `opcao.top_right` | Top right | |
| `opcao.left` | Left | |
| `opcao.center` | Center | |
| `opcao.right` | Right | |
| `opcao.bottom_left` | Bottom left | |
| `opcao.bottom` | Bottom | |
| `opcao.bottom_right` | Bottom right | |
| `jogo.montar` | Build screen | |
| `jogo.montar.ligar.dica` | Build screen (⌘⇧M): the mouse drags screen items instead of touching the game. The game keeps running. | |
| `jogo.montar.desligar.dica` | Back to playing (⌘⇧M): the mouse is the player's finger again. | |
| `comp.image` | Screen image | |
| `comp.panel` | Screen panel | |
| `comp.list` | Screen list | |
| `comp.text_field` | Text field | |
| `comp.tabs` | Screen tabs | |
| `campo.scrollbar` | Scroll bar | |
| `servicos.compras.tipo.consumivel` | Used up (coins, lives) | |
| `servicos.compras.tipo.permanente` | Kept forever (remove ads) | |
| `servicos.compras.tipo.assinatura` | Subscription (renews by itself, like a monthly pass) | |
| `campo.regions` | Regions | |
| `campo.load` | Load within | |
| `campo.sleep` | Sleep beyond | |
| `campo.occlusion` | Cull hidden objects | |
| `campo.baked` | Baked light | |
| `campo.editor_limit` | Editor loads everything up to | |

### Game features (§20: 2D, paths, screens, languages) and phase 2 (§23.3)

| Key | Text | Notes |
|---|---|---|
| `comp.rigidbody` | Physics body | |
| `comp.collider` | Collision | |
| `campo.speed` | Speed | |
| `opcao.dynamic` | Falls and collides | |
| `opcao.static` | Static | |
| `opcao.kinematic` | Moved by script | |
| `campo.animation_speed` | Anim. speed | |
| `campo.columns` | Columns | |
| `campo.rows` | Rows | |
| `campo.fps` | Frames/s | |
| `campo.animations` | Animations | |
| `campo.name` | Name | |
| `campo.from` | First | |
| `campo.to_frame` | Last | |
| `campo.pixel_art` | Sharp pixels | |
| `campo.sem_animacao` | None | |
| `campo.flip_x` | Flip sideways | |
| `campo.flip_y` | Upside down | |
| `comp.tilemap` | Tile map | |
| `campo.tile_size` | Tile size | |
| `campo.map` | Map | |
| `campo.solid_tiles` | Solid tiles | |
| `comp.nav_agent` | Pathfinder | |
| `campo.agent_radius` | Body radius | |
| `campo.agent_height` | Height | |
| `campo.stop_distance` | Stop before | |
| `campo.max_climb` | Max step | |
| `campo.max_slope` | Max slope | |
| `campo.turn` | Auto turn | |
| `campo.slice` | Fixed border | |
| `campo.corner_radius` | Corners | |
| `campo.padding` | Inner margin | |
| `campo.block_touch` | Blocks touch | |
| `campo.items` | Items | |
| `campo.item_height` | Item height | |
| `campo.spacing` | Spacing | |
| `comp.input` | Text field | |
| `campo.placeholder` | Hint text | |
| `campo.max_chars` | Max letters | |
| `campo.keyboard` | Keyboard | |
| `opcao.text` | Letters | |
| `opcao.number` | Numbers | |
| `opcao.vibra_leve` | Light | |
| `opcao.vibra_media` | Medium | |
| `opcao.vibra_forte` | Strong | |
| `campo.opacity` | Opacity | |
| `campo.main_language` | Base language | |
| `opcao.idioma_pt` | Portuguese | |
| `opcao.idioma_en` | English | |
| `opcao.idioma_es` | Spanish | |
| `add.imagem` | Screen image | |
| `add.painel` | Panel | |
| `add.lista` | Scrolling list | |
| `add.campo_texto` | Text field | |
| `add.sprite_animado` | 2D character | |
| `add.mapa_blocos` | Tile map | |
| `add.grupo.dois_d` | 2D | |
| `add.grupo.mundo` | World | |
| `pincel.titulo` | Tiles | |
| `pincel.pintar` | Paint | |
| `pincel.apagar` | Erase | |
| `pincel.preencher` | Fill | |
| `pincel.dica` | Pick a tile and drag in the scene to paint. Right-click erases. | |
| `pincel.sem_tileset` | Choose the tile image in the Inspector to start painting. | |
| `cena.ver_caminhos` | Show where things can walk | |
| `cena.calculando_caminhos` | Working out where things can walk… | |
| `cmd.ver_caminhos` | Show or hide where things can walk | |
| `jogo.idioma` | Language | |
| `jogo.idioma.dica` | Shows the game in this language without changing the project. | |
| `insp.texto_chave.dica` | Start with @ to use a translation key, like @shop.buy. | |
| `insp.texto_chave.mostrando` | Showing in {idioma}: {texto} | |
| `idiomas.titulo` | Languages | |
| `idiomas.adicionar` | Add language | |
| `idiomas.faltam_um` | 1 text missing in {idioma} | |
| `idiomas.faltam_varios` | {n} texts missing in {idioma} | |
| `idiomas.completo` | {idioma} complete | |
| `idiomas.pedir_ia` | Ask the AI to translate | |
| `problema.nav_no_ground` | {objeto} uses Pathfinder, but there is no still ground with Collision to walk on. | |
| `conserto.nav_no_ground` | Add Collision to the ground, with no Physics body or with it set to Static. | |
| `problema.unknown_animation` | {objeto} asks for an animation that doesn't exist. | |
| `conserto.unknown_animation` | Pick an animation from the list in the Inspector. | |
| `problema.tilemap_value` | {objeto} has an invalid value in Tile map. | |
| `conserto.tilemap_value` | Use Columns, Rows and Tile size greater than zero. | |
| `problema.tilemap_letter` | The map of {objeto} uses tiles the image doesn't have. | |
| `conserto.tilemap_letter` | Paint only with tiles from the image, or fix Columns and Rows. | |
| `problema.tilemap_size` | The map of {objeto} is too big. | |
| `conserto.tilemap_size` | Split the map into more than one object. | |
| `problema.tilemap_alone` | {objeto} has a Tile map together with a 3D Shape, 2D Image or 3D Model. | |
| `conserto.tilemap_alone` | Put the other component on a separate object. | |
| `problema.tilemap_collider` | {objeto} already gets collision from the Tile map. | |
| `conserto.tilemap_collider` | Remove Collision; Solid tiles says what blocks. | |
| `problema.nav_value` | {objeto} has an invalid value in Pathfinder. | |
| `conserto.nav_value` | Use Speed, Body radius and Height greater than zero, and Max slope from 0 to 89. | |
| `problema.nav_child` | {objeto} uses Pathfinder, but it is inside another object and won't move. | |
| `conserto.nav_child` | Take the object out of the other one in the Hierarchy. | |
| `problema.nav_static` | {objeto} uses Pathfinder, but its Physics body is Static. | |
| `conserto.nav_static` | Change the Physics body to "Moved by script" or "Falls and collides". | |
| `problema.translation_missing` | The text for {objeto} is missing in some language. | |
| `conserto.translation_missing` | Open Project settings › Languages, or ask the AI to translate. | |
| `problema.translation_unknown_key` | {objeto} uses a translation key that doesn't exist in any language. | |
| `conserto.translation_unknown_key` | Check the key name or create the text in `idiomas/`. | |
| `campo.exposure` | Exposure | |
| `opcao.install_time` | At install | |
| `opcao.fast_follow` | Right after | |
| `opcao.on_demand` | When asked | |
| `build.pacotes` | Extra packs: {n}, {tamanho} in total | |
| `console.pacote_baixando` | Pack {nome}: downloading {p}% | |
| `console.pacote_pronto` | Pack {nome} ready | |
| `console.pacote_falhou` | Pack {nome} didn't arrive: {motivo} | |
| `console.pacote_solto` | Pack {nome} released from memory | |
| `jogo.montar.fora_area` | Outside the safe area of {aparelho} | |
| `pincel.ferramentas.pintar.dica` | Paint (B) | |
| `pincel.ferramentas.apagar.dica` | Erase (D) | |
| `pincel.ferramentas.preencher.dica` | Fill (G) | |
| `pincel.bloco` | Tile {n} | |
| `pincel.bloco.dica` | Tile {n} · letter {letra} | |
| `pincel.bloqueia` | Blocks movement | |
| `pincel.posicao` | column {c}, row {l} | |
| `pincel.recolher` | Collapse | |
| `pincel.conta_gotas` | ⌥ click picks the tile from the scene. | |
| `particulas.do_projeto` | In this project | |
| `particulas.biblioteca` | Library | |
| `particulas.ver_todos` | See all | |
| `particulas.mais.dica` | See all {n} effects | |
| `particulas.janela.titulo` | Particle effects | |
| `particulas.janela.apoio` | Click to use it on the object. Library effects become project files. | |
| `particulas.buscar` | Search effects | |
| `particulas.nenhum` | No effects match “{busca}”. | |
| `particulas.limpar_busca` | Clear search | |
| `particulas.cat.fire_smoke` | Fire and smoke | |
| `particulas.cat.sparks_impact` | Sparks and impact | |
| `particulas.cat.weather` | Weather | |
| `particulas.cat.magic_glow` | Magic and glow | |
| `particulas.cat.ground_light` | Ground light | |
| `particulas.cat.outros` | Other | |
| `particulas.da_biblioteca.dica` | From the library: picking it creates a project file in particles/. | |
| `particulas.copiado` | {nome} copied to particles/ | |
| `insp.miniatura` | Thumbnail | |
| `jogo.idioma.aparelho` | Device language | |
| `console.idioma` | Language: {idioma} | |
| `insp.shader_imagem.nenhuma` | No image | |
| `problema.shader_texture` | The shader of "{objeto}" uses an image that doesn't exist. | |
| `conserto.shader_texture` | Pick a project image in the parameter, or put the file in images/. | |
| `luz_fixa.calcular` | Calculate lighting | |
| `luz_fixa.calcular.dica` | Works out the light and shadows of still objects once. The game gets lighter. | |
| `luz_fixa.calculando` | Calculating lighting… {p}% | |
| `luz_fixa.pronta` | Lighting calculated: {mb} MB | |
| `luz_fixa.apagar` | Delete calculated lighting | |
| `luz_fixa.celular` | Calculated lighting on phones: {mb} MB of {limite} MB | |
| `problema.lightmap_old` | The calculated lighting is out of date: the scene changed after it was calculated. | |
| `conserto.lightmap_old` | Click Calculate lighting again. | |
