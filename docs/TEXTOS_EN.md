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
| `problema.audio_distance` | In "{objeto}", the sound fades out before it starts to get quieter. | |
| `conserto.audio_distance` | Make the full-volume distance smaller than the distance where the sound fades out. | |
| `problema.audio_format` | The sound in "{objeto}" is not .ogg or .wav. | |
| `conserto.audio_format` | Convert the sound to .ogg (music) or .wav. | |
| `problema.audio_value` | There is an invalid value in the sound of "{objeto}". | |
| `conserto.audio_value` | Use pitch, falloff and beats per minute above zero, muffle from 0 to 1, and no negative numbers. | |
| `problema.camera_view_value` | There is an invalid value in the Screen camera of "{objeto}". | |
| `conserto.camera_view_value` | Use a size above zero, frames per second that are not negative, and a resolution from 16 to 2048. | |
| `problema.crowd_templates` | The Crowd in "{objeto}" has no templates. | |
| `conserto.crowd_templates` | In Templates, pick the objects to copy, turned off in the scene. | |
| `problema.crowd_value` | There is an invalid value in the Crowd of "{objeto}". | |
| `conserto.crowd_value` | Make the fade-out distance larger than the appear distance, speed above zero (minimum before maximum), and count up to 2000. | |
| `problema.light_sun_only` | Time of day and Points at only work on a Sun light ("{objeto}"). | |
| `conserto.light_sun_only` | Change the light type to Sun or clear those fields. | |
| `problema.part_and_model` | "{objeto}" is part of a model and also has a 3D model or 3D shape, which shows on top. | |
| `conserto.part_and_model` | Remove the 3D model or the 3D shape. | |
| `problema.part_no_model` | The Model part in "{objeto}" points to an object with no 3D model. | |
| `conserto.part_no_model` | Pick the object that has the 3D model. | |
| `problema.path_graph_empty` | The Path network in "{objeto}" needs at least 2 points and 1 link. | |
| `conserto.path_graph_empty` | Add points and link two of them in Links. | |
| `problema.path_graph_link` | A link in the Path network of "{objeto}" uses a point that does not exist. | |
| `conserto.path_graph_link` | Link two different points from the Points list. | |
| `problema.path_graph_loose` | A point in the Path network of "{objeto}" is not linked to any other. | |
| `conserto.path_graph_loose` | Link the point in Links or remove it from the list. | |
| `problema.path_graph_value` | There is an invalid value in the Path network of "{objeto}". | |
| `conserto.path_graph_value` | Use corner and room values that are not negative, and a speed above zero. | |
| `problema.sprite_frames` | An animation in the 2D image of "{objeto}" uses frames the image does not have. | |
| `conserto.sprite_frames` | Fix the first and last frame of the animation. | |
| `problema.sprite_value` | There is an invalid value in the 2D image of "{objeto}". | |
| `conserto.sprite_value` | Use columns, rows, width and height above zero, and frames per second that are not negative. | |
| `problema.style_color` | The style of "{objeto}" uses a color the theme does not have. | |
| `conserto.style_color` | Add the color to the theme or fix the name. | |
| `problema.style_file` | A file in the styles folder has an error. | |
| `conserto.style_file` | Fix the file in the styles folder. | |
| `problema.unknown_material` | "{objeto}" uses a material that does not exist. | |
| `conserto.unknown_material` | Pick a material from the gallery. | |
| `problema.unknown_style` | "{objeto}" uses a style that does not exist. | |
| `conserto.unknown_style` | Pick a style from the styles folder or the library. | |
| `problema.wheel_value` | There is an invalid value in the wheel "{objeto}". | |
| `conserto.wheel_value` | Use radius, width and spring above zero, and grip and damping that are not negative. | |
| `problema.lightmap_no_uv` | "{objeto}" cannot get calculated lighting, so it keeps real-time lighting. | |
| `conserto.lightmap_no_uv` | Use a box, plane or sphere, or export the model with a second UV. | |
| `problema.wrong_arity` | The script of "{objeto}" calls a function with the wrong number of values. | |
| `conserto.wrong_arity` | Fix the line shown. | |
| `problema.unknown_function` | The script of "{objeto}" calls a function that does not exist. | |
| `conserto.unknown_function` | Fix the function name. | |
| `conserto.shader_error` | Open the shader and fix the line shown. | |
| `conserto.shader_param` | Use a parameter the shader has, with the right type. | |
| `conserto.shader_no_mesh` | Add a 3D model or a 3D shape, or remove the project shader. | |
| `cli.dados.tipo_texto` | text | |
| `cli.dados.tipo_numero` | number | |
| `cli.dados.tipo_inteiro` | whole number | |
| `cli.dados.tipo_sim_nao` | true or false | |
| `cli.dados.tipo_lista` | list | |
| `cli.dados.tipo_objeto` | object | |
| `cli.dados.json` | invalid JSON: {erro} | |
| `cli.dados.json_conserto` | Check commas, quotes and braces near this line | |
| `cli.dados.regra` | invalid rule: {erro} | |
| `cli.dados.nome` | invalid name '{n}' | |
| `cli.dados.nome_conserto` | Use letters, numbers, _ or - in the file name | |
| `cli.dados.regra_sem_arquivo` | rule for '{nome}', but data/{nome}.json does not exist | |
| `cli.dados.regra_sem_arquivo_conserto` | Create the file or delete the rule | |
| `cli.dados.quis_dizer` | Did you mean '{c}'? | |
| `cli.dados.quis_dizer_aspas` | Did you mean "{c}"? | |
| `cli.dados.ref_sem_arquivo` | '{nome}.{campo}' points to '{r}', but data/{r}.json does not exist | |
| `cli.dados.ref_sem_arquivo_conserto` | Create the file or fix the ref | |
| `cli.dados.min_max` | '{nome}.{campo}': min ({a}) is greater than max ({b}) | |
| `cli.dados.min_max_conserto` | Swap the two values | |
| `cli.dados.nao_tabela` | is not a table | |
| `cli.dados.nao_tabela_conserto` | Use a list of objects, each with the field '{campo}', or an object where each key is the id of an item | |
| `cli.dados.id_repetido` | id '{id}' is repeated (first time on line {linha}) | |
| `cli.dados.id_repetido_conserto` | Each item needs a different id | |
| `cli.dados.item_nao_objeto` | item {i} is not an object | |
| `cli.dados.item_nao_objeto_conserto` | Each item in the list is an object between { } | |
| `cli.dados.item_sem_id` | item {i} has no '{campo}' | |
| `cli.dados.item_sem_id_conserto` | Give each item a text id in the field '{campo}' | |
| `cli.dados.falta` | {item}: '{campo}' is missing | |
| `cli.dados.falta_conserto` | Every item needs '{campo}' | |
| `cli.dados.tipo_errado` | {item}: '{campo}' must be {tipo}, but is {v} | |
| `cli.dados.tipo_errado_conserto` | Change it to a value of type {tipo} | |
| `cli.dados.abaixo` | {item}: '{campo}' = {n}, below the minimum {m} | |
| `cli.dados.abaixo_conserto` | Use {m} or more | |
| `cli.dados.acima` | {item}: '{campo}' = {n}, above the maximum {m} | |
| `cli.dados.acima_conserto` | Use {m} or less | |
| `cli.dados.nao_aceito` | {item}: '{campo}' = {v} is not one of the allowed values | |
| `cli.dados.nao_aceito_conserto` | Use one of: {lista} | |
| `cli.dados.ref_nao_texto` | {item}: '{campo}' must be an id from {r} (text), but is {x} | |
| `cli.dados.ref_nao_texto_conserto` | Use the id as text | |
| `cli.dados.ref_ruim` | {item}: '{campo}' points to '{t}', which does not exist in data/{r}.json | |
| `cli.dados.ref_ruim_conserto` | Use an id from data/{r}.json | |
| `cli.dados.mais` | {n} more problems in this file | |
| `cli.dados.mais_conserto` | Fix the ones above and check again | |
| `cli.projeto.id_dois_trechos` | needs at least two parts separated by a dot | |
| `cli.projeto.id_longo` | too long (150 characters at most) | |
| `cli.projeto.id_trecho_vazio` | has an empty part (two dots in a row or a dot at the start or end) | |
| `cli.projeto.id_comeco` | the part '{p}' must start with a lowercase letter | |
| `cli.projeto.id_letra` | the part '{p}' has '{c}'; use only lowercase letters and numbers | |
| `cli.projeto.id_reservada` | '{p}' is a reserved word and Android does not accept it | |
| `cli.projeto.nome_vazio` | the name is empty | |
| `cli.projeto.nome_vazio_conserto` | Give the game a name, like 'My Game' | |
| `cli.projeto.nome_longo` | the name is too long (more than 50 characters) | |
| `cli.projeto.nome_longo_conserto` | Use a short name: about 12 characters fit under the icon | |
| `cli.projeto.id_invalido` | invalid package id '{id}': {motivo} | |
| `cli.projeto.id_invalido_conserto` | Use the format com.studio.game: lowercase letters, numbers and dots, with no reserved words like new or class | |
| `cli.projeto.versao` | invalid version '{v}' | |
| `cli.projeto.versao_conserto` | Use numbers separated by dots, like 1.0 or 1.2.3 (up to 2099.999.999) | |
| `cli.projeto.cena_inicial` | the start scene '{cena}' does not exist | |
| `cli.projeto.cena_inicial_conserto` | Choose one of the scenes in the scenes folder | |
| `cli.projeto.idioma` | invalid main language '{codigo}' | |
| `cli.projeto.idioma_conserto` | Use the language code, like pt, en or es | |
| `cli.projeto.idioma_sem_arquivo` | the main language '{codigo}' has no idiomas/{arquivo}.json | |
| `cli.projeto.idioma_sem_arquivo_conserto` | Create this file or choose a language that exists in the idiomas folder | |
| `cli.projeto.icone_sumiu` | icon '{icone}' was not found inside the project | |
| `cli.projeto.icone_sumiu_conserto` | Put a PNG in the images folder and choose it again | |
| `cli.projeto.icone_png` | '{icone}' is not a PNG | |
| `cli.projeto.icone_png_conserto` | Export the icon as PNG | |
| `cli.projeto.icone_quadrado` | the {w}x{h} icon is not square | |
| `cli.projeto.icone_quadrado_conserto` | Use a square image, 1024x1024 if possible | |
| `cli.projeto.icone_pequeno` | the icon is too small ({w}x{h}) | |
| `cli.projeto.icone_pequeno_conserto` | Use at least 512x512; 1024x1024 is best | |
| `cli.renomear.vazio` | The name cannot be empty. | |
| `cli.renomear.caractere` | The name cannot have the character {c}. | |
| `cli.renomear.sumiu` | The object "{nome}" does not exist. | |
| `cli.renomear.repetido` | There is already an object named "{nome}". Choose another name. | |
| `cli.historico.abrir` | could not open {arquivo}: {erro} | |
| `cli.historico.mudanca_sumiu` | change {n} is not in the history | |
| `cli.historico.mudou_depois` | changed after this change; undo the newer ones first | |
| `cli.historico.cena` | the scene '{cena}' {depois} | |
| `cli.historico.script` | the script '{arquivo}' {depois} | |
| `cli.historico.nao_gravou` | the history did not save the undo | |
| `cli.historico.ja_desfeita` | change {n} is not in the history or was already undone | |
| `cli.arquivos.nome` | invalid name '{nome}': use letters, numbers, _ or - | |
| `cli.arquivos.ja_existe` | {arquivo} already exists | |
| `cli.arquivos.cena_existe` | the scene '{nome}' already exists | |
| `cli.arquivos.nao_arquivo` | '{arquivo}' is not a file | |
| `cli.arquivos.so_pastas` | only files inside the project folders | |
| `cli.arquivos.nao_existe` | '{arquivo}' does not exist | |
| `cli.arquivos.pasta_do_projeto` | the folder {arquivo} is part of the project | |
| `cli.arquivos.cena_inicial` | '{cena}' is the start scene; choose another start scene first | |
| `cli.arquivos.mover` | could not move {arquivo}: {erro} | |
| `cli.arquivos.fora_lixeira` | not in the trash | |
| `cli.arquivos.lixeira_invalida` | invalid trash path | |
| `cli.arquivos.outro_existe` | another {arquivo} already exists | |
| `cli.ops.caminho` | invalid path: '{arquivo}'. Use a relative path inside the project | |
| `cli.ops.ler` | could not read {arquivo}: {erro} | |
| `cli.ops.gravar` | could not save {arquivo}: {erro} | |
| `cli.ops.sem_id` | item {i}: the "id" field is missing | |
| `cli.ops.objeto` | object '{id}': {erro} | |
| `cli.ops.objeto_sumiu` | object '{id}' does not exist | |
| `cli.ops.projeto_existe` | there is already a project in {pasta} | |
| `cli.idiomas.texto` | "{chave}" must be text, got {v} | |
| `cli.idiomas.codigo` | invalid language code: '{codigo}'. Use one like pt, en, es or pt-br | |
| `cli.idiomas.chave_vazia` | empty key | |
| `cli.tempo_real.porta` | live editing: could not open the local port: {erro} | |
| `cli.tempo_real.endereco` | empty address | |
| `cli.tempo_real.outro` | this is not the Forja editor: {erro} | |
| `cli.build.could_not_run` | {what}: could not run ({erro}) | |
| `cli.build.failed` | {what} failed: {a} | |
| `cli.build.the_store_package_does_not` | The store package does not open in Test mode. Use the android target. | |
| `cli.build.open_the_project_in_the` | Open the project in the editor (or run `forja live`) so the phone gets your changes live. | |
| `cli.build.warning` | warning: {motivo} | |
| `cli.build.opening_the_game_on_the` | Opening the game on the phone | |
| `cli.build.change_something_in_the_editor` | Change something in the editor: the scene and scripts update on the phone right away. | |
| `cli.build.preparing_the_test_app_only` | Preparing the test app (only the first time or when the engine changes) | |
| `cli.build.the_test_app_was_not` | the test app was not built: {motivo} | |
| `cli.build.the_build_finished_without_an` | the build finished without an APK. Open the build log to see why | |
| `cli.build.looking_for_the_android_emulator` | Looking for the Android emulator | |
| `cli.build.installing_the_test_app_on` | Installing the test app on the emulator | |
| `cli.build.install_the_test_app` | install the test app | |
| `cli.build.connecting_the_app_to_the` | Connecting the app to the editor | |
| `cli.build.connect_the_app_to_the` | connect the app to the editor | |
| `cli.build.open_the_game` | open the game | |
| `cli.build.opening_the_game_on_the_2` | Opening the game on the emulator | |
| `cli.build.change_something_in_the_editor_2` | Change something in the editor: scenes, scripts, images and sounds reach the emulator right away. | |
| `cli.build.the_test_app_is_not` | The test app is not installed. Click See on phone. | |
| `cli.build.no_android_emulator_is_running` | No Android emulator is running and the SDK emulator was not found. Run: forja doctor android | |
| `cli.build.no_emulator_has_been_created` | No emulator has been created. In Android Studio: Device Manager > Create Virtual Device. | |
| `cli.build.starting_the_emulator_it_can` | Starting the {avd} emulator (it can take a minute) | |
| `cli.build.start_the_emulator` | start the emulator: {erro} | |
| `cli.build.waiting_for_the_emulator_to` | Waiting for the {avd} emulator to finish starting | |
| `cli.build.the_emulator_did_not_finish` | The {avd} emulator did not finish starting in 4 minutes. Close it and click See on phone again. | |
| `cli.build.no_iphone_simulator_is_installed` | No iPhone simulator is installed. In Xcode: Settings > Components. | |
| `cli.build.starting_the_simulator` | Starting the {name} simulator | |
| `cli.build.start_the_simulator` | start the simulator | |
| `cli.build.looking_for_the_iphone_simulator` | Looking for the iPhone simulator | |
| `cli.build.installing_on_the_simulator` | Installing on the simulator | |
| `cli.build.install_the_app` | install the app | |
| `cli.build.to_see_the_iphone_on` | To see the iPhone on screen, install Simulator in Xcode (Settings > Components). The game is already running on the simulator, without a window. | |
| `cli.build.an_editor_or_forja_live` | An editor (or forja live) is already open for this project, on port {port}. Close it or use that one. | |
| `cli.build.leave_this_open_in_another` | Leave this open. In another window: forja device android (or ios_simulator). | |
| `cli.build.phone` | [phone] {text} | |
| `cli.build.failed_2` | {cmd} failed | |
| `cli.build.installed` | {t} installed | |
| `cli.build.not_installed` | {t} not installed | |
| `cli.build.rust_target` | Rust target | |
| `cli.build.in_the_engine_folder_rustup` | In the engine folder: rustup target add {t} | |
| `cli.build.nothing_in` | nothing in {a} | |
| `cli.build.install_android_studio_and_the` | Install Android Studio and the Android SDK from the SDK Manager, or set ANDROID_HOME | |
| `cli.build.android_platform` | Android platform | |
| `cli.build.not_installed_gradle_tries_to` | not installed; Gradle tries to download it on its own | |
| `cli.build.no_ndk_found` | no NDK found | |
| `cli.build.java_needs_17_or_newer` | Java {motivo}; needs 17 or newer | |
| `cli.build.java_not_found_in` | Java not found in {a} | |
| `cli.build.install_android_studio_it_comes` | Install Android Studio (it comes with Java) or set JAVA_HOME to a JDK 17+ | |
| `cli.build.adb_install_on_a_device` | adb (install on a device) | |
| `cli.build.android_emulator` | Android emulator | |
| `cli.build.virtual_device` | virtual device: {l} | |
| `cli.build.no_virtual_device` | no virtual device | |
| `cli.build.android_studio_device_manager_create` | Android Studio > Device Manager > create a virtual device | |
| `cli.build.the_ios_app_can_only` | the iOS app can only be built on a Mac | |
| `cli.build.use_a_mac_with_xcode` | Use a Mac with Xcode | |
| `cli.build.only_the_command_line_tools` | only the Command Line Tools ({p}) | |
| `cli.build.install_xcode_from_the_app` | Install Xcode from the App Store and run: sudo xcode-select -s /Applications/Xcode.app | |
| `cli.build.ios_simulator_sdk` | iOS simulator SDK | |
| `cli.build.open_xcode_settings_components_and` | Open Xcode > Settings > Components and install the iOS platform | |
| `cli.build.simulator_open` | Simulator open | |
| `cli.build.simulator_s_running` | {booted} simulator(s) running | |
| `cli.build.open_the_simulator_app_xcode` | Open the Simulator app (Xcode > Open Developer Tool > Simulator) | |
| `cli.build.install_rust_https_rustup_rs` | Install Rust (https://rustup.rs) and, in the engine folder, run: rustup show | |
| `cli.build.extra_pack_mb_files_copied` | extra pack '{a}' ({b}): {c} MB, {d} files copied, {f} unchanged | |
| `cli.build.extra_packs_mb_in_total` | Extra packs: {a}, {b} MB in total | |
| `cli.build.checking_scenes_and_scripts` | Checking scenes and scripts | |
| `cli.build.nothing_changed_since_the_last` | nothing changed since the last build: same file, no new compile or packaging | |
| `cli.build.fast_path_did_not_work` | fast path did not work ({erro}); building with Gradle | |
| `cli.build.building_with_gradle` | building with Gradle: {motivo} | |
| `cli.build.checking_the_tools_on_this` | Checking the tools on this computer | |
| `cli.build.compiling_the_game_for_ios` | Compiling the game for iOS (the first time takes a few minutes) | |
| `cli.build.compile_for_ios` | compile for iOS | |
| `cli.build.packaging_the_app_with_the` | Packaging the app with the game files | |
| `cli.build.game_files_copied_unchanged_deleted` | game files: {a} copied, {b} unchanged, {c} deleted | |
| `cli.build.signing_for_the_simulator` | Signing for the simulator | |
| `cli.build.sign_for_the_simulator` | sign for the simulator | |
| `cli.build.preparing_the_android_project_with` | Preparing the Android project with the game files | |
| `cli.build.native_android_files_placed_over` | native/android: {a} files placed over what Forja generated | |
| `cli.build.rust_target_for` | Rust target for {a} | |
| `cli.build.not_installed_2` | not installed | |
| `cli.build.building_an_unsigned_aab_for` | Building an unsigned AAB, for local testing only (Gradle) | |
| `cli.build.building_the_signed_aab_for` | Building the signed AAB for Google Play (Gradle) | |
| `cli.build.building_the_apk_gradle` | Building the APK (Gradle) | |
| `cli.build.build_the_aab` | build the AAB | |
| `cli.build.build_the_apk` | build the APK | |
| `cli.build.gradle_finished_without_making_the` | Gradle finished without making the AAB. Open the build log to see why | |
| `cli.build.unsigned_aab_only_for_local` | Unsigned AAB: only for local testing with bundletool. Google Play does not accept it. | |
| `cli.build.gradle_finished_without_making_the_2` | Gradle finished without making the APK. Open the build log to see why | |
| `cli.build.upload_the_aab_in_the` | Upload the .aab in the Play Console (internal testing). Forja does not publish on its own. | |
| `cli.build.android_ndk_not_found_run` | Android NDK not found. Run: forja doctor android | |
| `cli.build.compiling_the_game_for_android` | Compiling the game for Android (the first time takes a few minutes) | |
| `cli.build.compile_for_android` | compile for Android | |
| `cli.build.updating_the_game_files` | Updating the game files | |
| `cli.build.replacing_what_changed_inside_the` | Replacing what changed inside the APK and signing | |
| `cli.build.no_gradle_game_files_replaced` | no Gradle: {a} game files replaced{b} | |
| `cli.build.warning_could_not_make_the` | warning: could not make the {px}x{px} icon from {a} ({erro}); the app keeps the default icon | |
| `cli.build.build_failed` | build failed | |
| `cli.build.forja_signing_keystore_path_outside` | forja signing --keystore /path/outside/the/project/upload.jks --alias upload (for {bundle}) | |
| `cli.build.does_not_exist` | {a} does not exist | |
| `cli.build.no_upload_key_saved` | no upload key saved | |
| `cli.build.android_upload_key` | Android upload key | |
| `cli.build.save_the_key_it_stays` | Save the key (it stays outside the project): {set}. On CI: FORJA_ANDROID_KEYSTORE with the path of the decoded key | |
| `cli.build.key_name_alias` | Key name (alias) | |
| `cli.build.not_set` | not set | |
| `cli.build.set_the_alias_on_ci` | Set the alias: {set}. On CI: FORJA_ANDROID_KEY_ALIAS | |
| `cli.build.key_password` | Key password | |
| `cli.build.not_found_in_the_macos` | not found in the macOS Keychain or in FORJA_ANDROID_STORE_PASSWORD | |
| `cli.build.save_the_password_in_project` | Save the password in Project settings > Signing, or in Terminal (it asks for it, nothing stays in the history): security add-generic-password -s {keychain_android} -a {bundle} -w | |
| `cli.build.saving_the_password_only_works` | Saving the password only works on macOS. On Linux and on CI, use the FORJA_ANDROID_STORE_PASSWORD variable | |
| `cli.build.the_password_is_empty_type` | The password is empty. Type the key password | |
| `cli.build.the_password_has_a_line` | The password has a line break. Type it on a single line | |
| `cli.build.the_macos_keychain_did_not` | the macOS Keychain did not save the password ({a}) | |
| `cli.build.no_details` | no details | |
| `cli.build.the_macos_keychain_did_not_2` | the macOS Keychain did not save the password | |
| `cli.build.apple_team_id` | Apple Team ID | |
| `cli.build.copy_it_from_developer_apple` | Copy it from developer.apple.com > Membership (10 letters and digits) | |
| `cli.build.does_not_look_like_a` | {t} does not look like a Team ID | |
| `cli.build.it_has_10_capital_letters` | It has 10 capital letters and digits, like A1B2C3D4E5 | |
| `cli.build.api_key_p8` | API key (.p8) | |
| `cli.build.download_the_key_in_app` | Download the key in App Store Connect > Users and Access > Integrations and keep it outside the project | |
| `cli.build.check_the_path_of_the` | Check the path of the AuthKey_XXXX.p8 file | |
| `cli.build.is_inside_the_project` | is inside the project | |
| `cli.build.move_the_p8_outside_the` | Move the .p8 outside the project (it would go into the repository) | |
| `cli.build.copy_it_from_app_store` | Copy it from App Store Connect > Users and Access > Integrations (a UUID) | |
| `cli.build.does_not_look_like_an` | {t} does not look like an Issuer ID | |
| `cli.build.it_is_a_uuid_like` | It is a UUID, like 57246542-96fe-1a63-e053-0824d011072a | |
| `cli.build.it_shows_next_to_the` | It shows next to the key in Integrations (10 letters and digits) | |
| `cli.build.does_not_look_like_a_2` | {t} does not look like a Key ID | |
| `cli.build.it_has_10_capital_letters_2` | It has 10 capital letters and digits | |
| `cli.build.cannot_be_inside_the_project` | {what} cannot be inside the project (it would go into the repository). Keep it outside, like in ~/keys/ | |
| `cli.build.the_upload_key` | The upload key | |
| `cli.build.the_apple_api_key` | The Apple API key | |
| `cli.build.pack_has_google_play_accepts` | pack '{a}' has {b}; Google Play accepts up to {c} per pack. Split its folders into two packs | |
| `cli.build.the_base_app_has_google` | the base app has {a}; Google Play accepts up to {b}. Move more folders into packs | |
| `cli.build.the_base_app_and_install` | the base app and install-time packs add up to {a}; Google Play accepts up to {b}. Switch some packs to fast_follow or on_demand | |
| `cli.build.fast_follow_and_on_demand` | fast_follow and on_demand packs add up to {a}; Google Play accepts up to {b}. Remove folders from the packs | |
| `cli.build.extra_packs_google_play_accepts` | {a} extra packs; Google Play accepts up to {play_packs} | |
| `cli.build.merge_folders_into_fewer_packs` | Merge folders into fewer packs | |
| `cli.build.pack_has_an_invalid_name` | pack '{a}' has an invalid name | |
| `cli.build.use_lowercase_letters_digits_and` | Use lowercase letters, digits and _, starting with a letter, like level_2 (not app or base) | |
| `cli.build.pack_is_repeated` | pack '{a}' is repeated | |
| `cli.build.give_each_pack_a_different` | Give each pack a different name | |
| `cli.build.pack_has_no_folders` | pack '{a}' has no folders | |
| `cli.build.list_the_game_folders_that` | List the game folders that go in it, like models/city | |
| `cli.build.pack_folder_cannot_go_in` | pack '{a}': folder '{f}' cannot go in a pack | |
| `cli.build.use_a_game_file_folder` | Use a game file folder, like models/city, images/level2 or sounds/music (scenes and scripts stay in the base app) | |
| `cli.build.pack_folder_does_not_exist` | pack '{a}': folder '{f}' does not exist | |
| `cli.build.create_the_folder_or_remove` | Create the folder or remove it from the list | |
| `cli.build.folder_is_in_two_packs` | folder '{f}' is in two packs | |
| `cli.build.put_each_folder_in_only` | Put each folder in only one pack | |
| `cli.build.not_found_inside_the_project` | '{rel}' not found inside the project | |
| `cli.build.is_not_a_png` | '{rel}' is not a PNG | |
| `cli.build.invalid_color` | invalid color '{a}' | |
| `cli.build.use_rrggbb_like_101113` | Use #rrggbb, like #101113 | |
| `cli.build.splash_image` | splash image: {motivo} | |
| `cli.build.put_a_png_in_the` | Put a PNG in the images folder and use its path, like images/logo.png | |
| `cli.build.invalid_language` | invalid language '{lang}' | |
| `cli.build.use_the_language_code_like` | Use the language code, like en, es or pt-BR | |
| `cli.build.name_in_is_empty_or` | name in '{lang}' is empty or longer than 50 characters | |
| `cli.build.use_a_short_name_google` | Use a short name; Google Play accepts up to 30 characters in the title | |
| `cli.build.min_sdk_is_outside_26` | min_sdk {a} is outside 26 to {b} | |
| `cli.build.use_26_android_8_or` | Use 26 (Android 8) or higher, up to target_sdk | |
| `cli.build.target_sdk_is_outside_34` | target_sdk {a} is outside 34 to 36 | |
| `cli.build.use_36_google_play_asks` | Use 36: Google Play asks for a recent API level | |
| `cli.build.no_architecture_in_abis` | no architecture in abis | |
| `cli.build.use_at_least_arm64_v8a` | Use at least arm64_v8a | |
| `cli.build.repeated_architecture_in_abis` | repeated architecture in abis | |
| `cli.build.list_each_one_only_once` | List each one only once | |
| `cli.build.invalid_permission` | invalid permission '{p}' | |
| `cli.build.use_the_short_name_like` | Use the short name, like VIBRATE, or the full one, like com.google.android.gms.permission.AD_ID | |
| `cli.build.invalid_feature` | invalid feature '{a}' | |
| `cli.build.use_the_android_name_like` | Use the Android name, like android.hardware.camera | |
| `cli.build.invalid_meta_data` | invalid meta_data '{k}' | |
| `cli.build.use_letters_digits_and_dots` | Use letters, digits, _ and dots, like com.google.android.gms.ads.APPLICATION_ID | |
| `cli.build.deep_link_with_invalid_scheme` | deep link with invalid scheme '{a}' | |
| `cli.build.use_https_or_your_own` | Use https or your own lowercase scheme, like mygame | |
| `cli.build.auto_verify_only_works_for` | auto_verify only works for https with a host | |
| `cli.build.use_scheme_https_and_a` | Use scheme https and a host, like mygame.com | |
| `cli.build.invalid_library` | invalid library '{d}' | |
| `cli.build.use_group_name_version_like` | Use group:name:version, like com.google.android.play:review:2.0.2 | |
| `cli.build.invalid_min_ios` | invalid min_ios '{a}' | |
| `cli.build.use_15_0_or_higher` | Use 15.0 or higher, like 16.0 | |
| `cli.build.no_device_in_devices` | no device in devices | |
| `cli.build.use_iphone_ipad_or_both` | Use iphone, ipad or both | |
| `cli.build.unknown_permission_in_usage` | unknown permission '{k}' in usage | |
| `cli.build.use_one_of_these` | Use one of these: {a} | |
| `cli.build.reason_for_is_too_short` | reason for '{k}' is too short | |
| `cli.build.tell_the_player_why_the` | Tell the player why the game needs this; Apple rejects vague reasons | |
| `cli.build.invalid_scheme` | invalid scheme '{s}' | |
| `cli.build.use_lowercase_letters_digits_or` | Use lowercase letters, digits, +, . or -, like mygame | |
| `cli.build.unknown_background_mode` | unknown background mode '{motivo}' | |
| `cli.build.info_plist_cannot_change` | info_plist cannot change '{k}' | |
| `cli.build.this_key_comes_from_another` | This key comes from another forja.json field (name, version, icon, usage, url_schemes...) | |
| `cli.build.invalid_key_in_info_plist` | invalid key '{k}' in info_plist | |
| `cli.build.use_the_info_plist_key` | Use the Info.plist key name, like GADApplicationIdentifier | |
| `cli.build.is_null` | '{k}' is null | |
| `cli.build.info_plist_has_no_null` | Info.plist has no null; remove the field or use text, a number, true/false, a list or an object | |
