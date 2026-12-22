# Forja: English text catalog (EN)

Version 0.2, 2026-12-18. Owner: Lara (Product). User decision (2026-12-17): make the English version in
stages. User rule (2026-12-18): skills, MCP, CLI, README and docs are always in English (`AGENTS.md`).

## 0. How it works

- **Same keys as `TEXTS.md`.** This file holds only the translation. Portuguese stays the base: a new key
  goes into `TEXTS.md` first.
- **Missing translation = shows in Portuguese.** The editor never shows the key or an empty text.
- **A key that exists only here is an error:** `generate_texts.py` stops and the editor test fails.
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
     (`validate`) go out in English; where the editor shows them, it uses the Portuguese from `TEXTS.md`.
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
| `hier.menu.criar_molde` | Create template |  |
| `hier.menu.abrir_molde` | Open template |  |
| `hier.menu.desligar_molde` | Unlink from template |  |
| `hier.so_nesta_copia` | Only in this copy |  |
| `hier.molde_sumiu` | The template file is gone. This copy stays as it is. |  |
| `molde.titulo` | Template |  |
| `molde.criado` | Template {nome} created. This object is now a copy. |  |
| `molde.aplicado` | Template {nome} updated. Copies that did not change that field follow it. |  |
| `molde.mostrar_arquivo` | Show file |  |
| `molde.desligar` | Unlink from template |  |
| `molde.mudancas_um` | 1 change in this copy |  |
| `molde.mudancas_varios` | {n} changes in this copy |  |
| `molde.reverter_tudo` | Revert all |  |
| `molde.reverter` | Revert |  |
| `molde.aplicar` | Apply to template |  |
| `molde.aplicar_em` | Apply to {nome} |  |
| `molde.campo_diferente` | Different from the template (was {valor}) |  |
| `molde.reverter_campo` | Revert to template ({valor}) |  |
| `molde.so_nesta_copia` | only in this copy |  |
| `molde.componente_tirado` | {componente}: removed in this copy |  |
| `molde.sumiu_barra` | The template file {nome} is gone. This copy stays as it is. |  |
| `hier.secao_molde` | Template |  |
| `molde.abrir` | Open |  |
| `molde.editando` | Editing template {nome} |  |
| `molde.editando_dica` |  · changes go to every copy |  |
| `molde.voltar` | Back to scene |  |
| `molde.nome_do_molde` | The name comes from the template. Rename it in the template, or rename the copy {copia}. |  |
| `molde.copia_de_molde` | Copy of a template |  |
| `molde.nenhum_molde` | No templates yet. Create one by right-clicking an object. |  |
| `molde.solte_para_criar` | Drop to create the template {nome} |  |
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
| `problema.material_tile_model` | {objeto}: Repeat every does nothing on a 3D Model. The image goes where the model's file puts it. | |
| `conserto.material_tile_model` | Clear Repeat every. To repeat the image, change the UVs in the model's file. | |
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
| `campo.divisions` | Divisions |  |
| `campo.follow_offset` | Distance from target |  |
| `campo.follow_turn` | Turns with target |  |
| `campo.round` | Round |  |
| `campo.mirror` | Mirrored |  |
| `campo.border_color` | Border color |  |
| `campo.resolution` | Resolution |  |
| `comp.virtual_camera` | Virtual camera |  |
| `campo.see_through` | See through |  |
| `campo.blend_camera` | Blend time |  |
| `campo.cameras` | Cameras | Timeline |
| `campo.kind` | Type |  |
| `campo.target` | Points at |  |
| `campo.zone` | Zone |  |
| `campo.see_through_alpha` | Fade to | 0 = gone, 1 = solid |
| `campo.camera_blend` | Camera blend | Scene settings |
| `campo.camera_curve` | Camera curve | Scene settings |
| `campo.lens_shift` | Lens shift | Camera and Virtual camera: screen units |
| `campo.camera` | Camera | Timeline |
| `comp.animator` | Animator | |
| `campo.parameters` | Parameters | |
| `campo.animator.layers` | Layers | |
| `campo.animator.from` | From | |
| `campo.animator.to` | To | |
| `campo.additive` | Add on top | |
| `item.item` | Item |  |
| `item.wheels` | Wheel |  |
| `item.animations` | Animation |  |
| `item.chains` | Chain |  |
| `item.colliders` | Body part |  |
| `item.layers` | Texture |  |
| `item.levels` | Version |  |
| `item.animator.parameters` | Parameter |  |
| `item.animator.layers` | Layer |  |
| `item.animator.states` | State |  |
| `item.animator.transitions` | Transition |  |
| `item.animator.conditions` | Condition |  |
| `item.animator.clips` | Animation |  |
| `item.animator.events` | Event |  |
| `campo.mask` | Bones | |
| `campo.start` | Starting state | |
| `campo.states` | States | |
| `campo.clip` | Animation | |
| `campo.speed_param` | Speed param | |
| `campo.events` | Events | |
| `campo.x` | X | |
| `campo.y` | Y | |
| `campo.transitions` | Transitions | |
| `campo.conditions` | Conditions | |
| `campo.exit_time` | Wait until | |
| `campo.param` | Parameter | |
| `campo.op` | Comparison | |
| `campo.blend_shapes` | Shapes | |
| `campo.shapes` | Shapes | |
| `campo.root_motion` | Moves object | |
| `campo.position` | Graph position | |
| `opcao.int` | Whole number | |
| `opcao.bool` | Yes/no | |
| `opcao.trigger` | Trigger | |
| `opcao.if` | is yes | |
| `opcao.not` | is no | |
| `campo.controller` | File | |
| `problema.animator_without_model` | {objeto} has an Animator but no 3D model. | |
| `conserto.animator_without_model` | Put the Animator on the character's object, next to the 3D model. | |
| `problema.animator_value` | {objeto} has an error in the Animator. | |
| `conserto.animator_value` | Fix the part of the Animator that the message points to. | |
| `problema.animator_controller` | The Animator file of {objeto} does not exist or has a typing error. | |
| `conserto.animator_controller` | Check the path in File, or fix the file at the line shown. | |
| `problema.animation_with_animator` | {objeto} has an Animation on the 3D model and also an Animator; the Animator picks the animation. | |
| `conserto.animation_with_animator` | Remove the Animation from the 3D model. The Animator starts with the Starting state of the first layer. | |
| `problema.unknown_blend_shape` | {objeto} asks for a shape the model does not have. | |
| `conserto.unknown_blend_shape` | Use a name from the Shapes list of the 3D model. | |
| `problema.blend_shape_without_model` | {objeto} has Shapes in the Timeline but no 3D model. | |
| `conserto.blend_shape_without_model` | Put the Timeline on the model's object. | |
| `problema.blend_shape_weight` | {objeto} has a shape with a weight outside 0 to 1. | |
| `conserto.blend_shape_weight` | Use a weight from 0 to 1. | |
| `comp.reflection_probe` | Reflection probe | |
| `probe.calcular` | Calculate |  |
| `probe.calcular_dica` | Captures the place now and saves it to {caminho}. Takes a few frames. |  |
| `probe.calculado` | Calculated: {mb} MB |  |
| `probe.nao_calculado` | Not calculated yet: the game captures it when the scene starts |  |
| `comp.decal` | Decal | |
| `campo.update_every` | Update every | |
| `probe.faces_prontas` | Uses the 6 ready-made faces: nothing to calculate | |
| `campo.cast_shadows` | Casts shadows | |
| `campo.render_layer` | Render layer | |
| `campo.render_layers` | Render layers | |
| `campo.faces` | Ready-made faces | |
| `opcao.normal` | Normal | |
| `opcao.additive` | Additive | |
| `opcao.cutout` | Cutout | |
| `campo.antialias` | Smooth edges | |
| `opcao.off` | Off | |
| `opcao.fxaa` | FXAA (fast) | |
| `opcao.smaa` | SMAA (sharp) | |
| `opcao.msaa` | MSAA 4x (best) | |
| `opcao.taa` | TAA (stable) | |
| `campo.sharpen` | Sharpen | |
| `campo.render_scale` | Render scale | |
| `campo.render_scale_min` | Lowest automatic scale | |
| `campo.ambient_occlusion` | Ambient occlusion | |
| `campo.ambient_occlusion_radius` | Occlusion radius | |
| `campo.contact_shadows` | Contact shadows | |
| `campo.motion_blur` | Motion blur | |
| `campo.auto_exposure` | Auto exposure | |
| `campo.auto_exposure_limit` | Exposure limit | |
| `campo.auto_exposure_seconds` | Exposure time | |
| `problema.visual_value` | {objeto} has an invalid value in Visual. | |
| `conserto.visual_value` | Use 0.25 to 1 in Render scale, less than that in Lowest automatic scale, 0 to 1 in Ambient occlusion, in Motion blur and in Auto exposure (with a limit up to 8 and a time up to 60 seconds), 0 to 10 meters in Contact shadows, and more than 0 in Occlusion radius. | |
| `problema.mesh_divisions` | {objeto} has an invalid value in Divisions. | |
| `conserto.mesh_divisions` | Use Divisions only on the plane, from 1 to 256. On other shapes, clear the value. | |
| `campo.fog_density` | Fog density | |
| `campo.fog_height` | Fog height | |
| `campo.fog_thickness` | Fog layer | |
| `campo.light_shafts` | Light shafts | |
| `campo.shadow_distance` | Shadow distance | Scene settings |
| `campo.ambient_from_sky` | Ambient from sky | Scene settings |
| `campo.sky_light` | Sky light | Scene settings |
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
| `problema.unknown_bone` | {objeto} asks for a bone the model does not have. | |
| `conserto.unknown_bone` | Type the bone name as it is in the .glb. | |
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

### Shader graph (U6, §25)

| Key | Text | Notes |
|---|---|---|
| `grafo.aba` | Shader · {nome} | |
| `grafo.novo` | New shader graph | |
| `grafo.novo_dica` | Creates a block shader in shaders/ and uses it on this object. | |
| `grafo.editar` | Edit graph | |
| `grafo.fechar` | Close graph | |
| `grafo.parametros` | Parameters | |
| `grafo.blocos` | Blocks | |
| `grafo.buscar` | Search blocks | |
| `grafo.adicionar` | Add block | |
| `grafo.adicionar_parametro` | Add parameter | |
| `grafo.sem_parametros` | No parameters. Parameters become fields in the object's Inspector. | |
| `grafo.nada_encontrado` | No block with that name | |
| `grafo.vazio` | Right click or press Space to add a block. | |
| `grafo.pronto` | Ready | |
| `grafo.ver_codigo` | View code | |
| `grafo.enquadrar` | Frame all (F) | |
| `grafo.expandir` | Expand (⇧Space) | |
| `grafo.recolher` | Collapse (⇧Space) | |
| `grafo.arquivo_gerado` | This file is made by the graph {nome}. Hand changes are lost the next time. | |
| `grafo.abrir_grafo` | Open graph | |
| `grafo.tipo_nao_encaixa` | {de} doesn't fit into {para}. Use Split. | |
| `grafo.uma_saida` | The graph always has one output | |
| `grafo.ligue_transparente` | Turn on Transparent | |
| `grafo.nao_abriu` | Couldn't open the graph {arquivo}: {erro} | |
| `grafo.nome` | Name | |
| `grafo.padrao` | Default | |
| `grafo.minimo` | Min | |
| `grafo.maximo` | Max | |
| `grafo.textura.leitura` | Read as | |
| `grafo.textura.cor` | Color | |
| `grafo.textura.dado` | Data | |
| `grafo.textura.dado.dica` | Data: normal maps and masks, not shown as color | |
| `grafo.tipo.numero` | Number | |
| `grafo.tipo.vec2` | Vector 2 | |
| `grafo.tipo.vec3` | Vector 3 | |
| `grafo.tipo.cor` | Color | |
| `grafo.tipo.textura` | Texture | |
| `grafo.grupo.input` | Input | |
| `grafo.grupo.parameter` | Parameter | |
| `grafo.grupo.constant` | Constant | |
| `grafo.grupo.math` | Math | |
| `grafo.grupo.noise` | Noise | |
| `grafo.grupo.surface` | Surface | |
| `grafo.grupo.uv` | UV | |
| `grafo.grupo.output` | Output | |
| `grafo.bloco.uv` | UV | |
| `grafo.bloco.position` | Position | |
| `grafo.bloco.normal` | Normal | |
| `grafo.bloco.view` | Camera direction | |
| `grafo.bloco.camera` | Camera position | |
| `grafo.bloco.time` | Time | |
| `grafo.bloco.screen` | Screen position | |
| `grafo.bloco.sun` | Sun | |
| `grafo.bloco.ambient` | Ambient | |
| `grafo.bloco.vertex_color` | Vertex color | |
| `grafo.bloco.local` | Position in object | |
| `grafo.bloco.origin` | Object place | |
| `grafo.bloco.wind` | Wind | |
| `grafo.bloco.param_float` | Number | |
| `grafo.bloco.param_color` | Color | |
| `grafo.bloco.param_vec2` | Vector 2 | |
| `grafo.bloco.param_vec3` | Vector 3 | |
| `grafo.bloco.param_vec4` | Vector 4 | |
| `grafo.bloco.texture` | Texture | |
| `grafo.bloco.float` | Constant number | |
| `grafo.bloco.vec2` | Constant vector 2 | |
| `grafo.bloco.vec3` | Constant vector 3 | |
| `grafo.bloco.color` | Constant color | |
| `grafo.bloco.add` | Add | |
| `grafo.bloco.subtract` | Subtract | |
| `grafo.bloco.multiply` | Multiply | |
| `grafo.bloco.divide` | Divide | |
| `grafo.bloco.power` | Power | |
| `grafo.bloco.min` | Minimum | |
| `grafo.bloco.max` | Maximum | |
| `grafo.bloco.mix` | Mix | |
| `grafo.bloco.clamp` | Clamp | |
| `grafo.bloco.saturate` | Clamp 0 to 1 | |
| `grafo.bloco.one_minus` | 1 − x | |
| `grafo.bloco.negate` | Negate | |
| `grafo.bloco.abs` | Absolute | |
| `grafo.bloco.fract` | Fraction | |
| `grafo.bloco.floor` | Floor | |
| `grafo.bloco.sqrt` | Square root | |
| `grafo.bloco.sin` | Sine | |
| `grafo.bloco.cos` | Cosine | |
| `grafo.bloco.smoothstep` | Smooth step | |
| `grafo.bloco.step` | Step | |
| `grafo.bloco.remap` | Remap | |
| `grafo.bloco.dot` | Dot product | |
| `grafo.bloco.length` | Length | |
| `grafo.bloco.distance` | Distance | |
| `grafo.bloco.normalize` | Normalize | |
| `grafo.bloco.split` | Split | |
| `grafo.bloco.combine` | Combine | |
| `grafo.bloco.noise` | Noise | |
| `grafo.bloco.random` | Random | |
| `grafo.bloco.sample_texture` | Sample texture | |
| `grafo.bloco.fresnel` | Fresnel (edge) | |
| `grafo.bloco.tiling_offset` | Tile and offset | |
| `grafo.bloco.panner` | Scroll over time | |
| `grafo.bloco.rotate_uv` | Rotate UV | |
| `grafo.bloco.output` | Output | |
| `grafo.saida.base` | Base color | |
| `grafo.saida.emission` | Emission | |
| `grafo.saida.metal` | Metal | |
| `grafo.saida.smooth` | Smoothness | |
| `grafo.saida.alpha` | Transparency | |
| `grafo.saida.normal` | Normal |  |
| `grafo.saida.displace` | Move points |  |
| `grafo.novo_vazio` | Empty |  |
| `grafo.exemplo.water_foam` | Water with foam |  |
| `grafo.exemplo.dissolve` | Dissolve |  |
| `grafo.exemplo.edge_light` | Edge light |  |
| `grafo.exemplo.scrolling_image` | Scrolling image |  |
| `grafo.exemplo.flag` | Flag |  |
| `grafo.erro.bad_name` | Parameter name '{name}' is not valid: use letters, numbers and _ |  |
| `grafo.erro.bad_color` | Color '{color}' is not valid: use #rrggbb |  |
| `grafo.erro.image_spaces` | The image path cannot have spaces |  |
| `grafo.erro.repeated_id` | Repeated block number: {id} |  |
| `grafo.erro.unknown_kind` | Block type '{kind}' doesn't exist |  |
| `grafo.erro.no_output` | The graph has no output. Add the Output block. |  |
| `grafo.erro.two_outputs` | The graph has more than one output. Keep one. |  |
| `grafo.erro.missing_block` | A wire points to a block that doesn't exist |  |
| `grafo.erro.no_output_pin` | Block '{kind}' has no output '{pin}' |  |
| `grafo.erro.no_input_pin` | Block '{kind}' has no input '{pin}' |  |
| `grafo.erro.texture_only` | Input '{pin}': a texture only goes into Sample texture |  |
| `grafo.erro.two_wires` | Input '{pin}' has more than one wire |  |
| `grafo.erro.repeated_name` | Parameter name '{name}' is repeated |  |
| `grafo.erro.too_many_params` | More than {n} parameters. Combine some into a vector. |  |
| `grafo.erro.too_many_textures` | More than {n} textures in the same shader |  |
| `grafo.erro.loop` | The wires make a loop: a block cannot read its own result |  |
| `grafo.erro.no_value` | Output '{pin}' has no value |  |
| `grafo.erro.only_pixel` | This block does not work in Move points: it only exists for the colors |  |
| `grafo.erro.only_point` | This block only works in Move points |  |
| `grafo.erro.compile` | The shader didn't compile: {msg} |  |
| `grafo.erro.file` | Couldn't save the file: {msg} |  |
| `grafo.opcao.unlit` | Unlit | |
| `grafo.opcao.blend` | Transparent | |
| `grafo.opcao.cutout` | Cutout | |
| `grafo.opcao.double_sided` | Two sides | |
| `grafo.opcao.no_shadow` | No shadow | |
| `grafo.opcao.reach` | Reach | |
| `grafo.opcao.reach_dica` | How far a point can go. Past it, the object can disappear near the edge of the screen. | |
| `grafo.pino.seconds` | seconds | |
| `grafo.pino.direction` | direction | |
| `grafo.pino.color` | color | |
| `grafo.pino.texture` | texture | |
| `grafo.pino.scale` | scale | |
| `grafo.pino.power` | power | |
| `grafo.pino.tiling` | tiling | |
| `grafo.pino.offset` | offset | |
| `grafo.pino.speed` | speed | |
| `grafo.pino.center` | center | |
| `grafo.pino.degrees` | degrees | |
| `grafo.pino.edge` | edge | |
| `grafo.pino.lo` | min | |
| `grafo.pino.hi` | max | |
| `grafo.pino.in_min` | from min | |
| `grafo.pino.in_max` | from max | |
| `grafo.pino.out_min` | to min | |
| `grafo.pino.out_max` | to max | |
| `grafo.pino.out` | out | |
| `grafo.pino.normal` | normal | |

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
| `campo.avoid` | Avoid others | |
| `comp.net_sync` | Multiplayer | |
| `campo.transfer` | Can be taken | |
| `campo.fields` | Fields | |
| `campo.on_leave` | Owner leaves | |
| `opcao.remove` | Removed | |
| `opcao.host` | Host keeps it | |
| `comp.nav_obstacle` | Obstacle | |
| `campo.still_time` | Still for | |
| `campo.carve` | Blocks path | |
| `campo.clip_panel` | Clip children | |
| `campo.align` | Align | |
| `campo.valign` | Vertical align | |
| `campo.line_spacing` | Line spacing | |
| `campo.shadow` | Shadow | |
| `campo.outline` | Outline | |
| `opcao.middle` | Middle | |
| `opcao.vertical` | Vertical | |
| `opcao.horizontal` | Horizontal | |
| `campo.rotation` | Rotation | |
| `opcao.x` | Width | |
| `opcao.y` | Height | |
| `opcao.both` | Both | |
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
| `campo.password` | Password | |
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
| `problema.net_value` | {objeto} has an invalid value in Multiplayer. | |
| `conserto.net_value` | Use Per second from 1 to 60, Delay from 0 to 1 and up to 16 Fields with letters, digits and _. | |
| `problema.net_child` | {objeto} is multiplayer, but it is inside another object and is not shared. | |
| `conserto.net_child` | Put Multiplayer on the object at the scene root; its children go with it. | |
| `problema.obstacle_collider` | {objeto} is an obstacle with no collider. | |
| `conserto.obstacle_collider` | Add a collider: it is the shape agents go around. | |
| `problema.obstacle_value` | {objeto} has a negative Still for. | |
| `conserto.obstacle_value` | Use 0 seconds or more. | |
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
| `build.alvo.mac` | Mac app | |
| `build.alvo.windows` | Windows game | |
| `build.alvo.linux` | Linux game | |
| `build.alvo.web` | Web game | |
| `build.abrir_jogo` | Open the game | |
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
| `texturas.prontas` | Textures ready for the video card: {n} images, from {antes} MB to {depois} MB. | |
| `texturas.falhou` | Couldn't prepare the textures in the background. The game uses the images as they are. {erro} | |
| `problema.lightmap_old` | The calculated lighting is out of date: the scene changed after it was calculated, or Forja calculates it better now. | |
| `conserto.lightmap_old` | Click Calculate lighting again. | |
| `problema.lightmap_no_grid` | The calculated lighting does not reach what moves: an object stays bright even in the shade of a fixed object. | |
| `conserto.lightmap_no_grid` | Click Calculate lighting again. If the warning stays, the scene is too big: raise max_mb or grid in lightmap, in forja.json. | |
| `problema.audio_distance` | In "{objeto}", the sound fades out before it starts to get quieter. | |
| `conserto.audio_distance` | Make the full-volume distance smaller than the distance where the sound fades out. | |
| `problema.audio_format` | The sound in "{objeto}" is not .ogg or .wav. | |
| `conserto.audio_format` | Convert the sound to .ogg (music) or .wav. | |
| `problema.audio_value` | There is an invalid value in the sound of "{objeto}". | |
| `conserto.audio_value` | Use pitch, falloff and beats per minute above zero, muffle and echo from 0 to 1, Doppler from 0 to 5, and no negative numbers. | |
| `problema.camera_view_value` | There is an invalid value in the Screen camera of "{objeto}". | |
| `conserto.camera_view_value` | Use a size above zero, frames per second that are not negative, and a resolution from 16 to 2048. | |
| `problema.virtual_camera_kind` | The Virtual camera of {objeto} has a type that does not exist, or no target. | |
| `conserto.virtual_camera_kind` | In Type, use chase, side, top, low, orbit, fixed, dolly, crane, mount or free, and in Points at pick the object the camera follows. | |
| `problema.lens_shift` | The camera of {objeto} moves the picture off the screen. | |
| `conserto.lens_shift` | In Lens shift, use values from -2 to 2: 0.3 moves the picture up 15% of the screen. | |
| `problema.crowd_templates` | The Crowd in "{objeto}" has no templates. | |
| `conserto.crowd_templates` | In Templates, pick the objects to copy, turned off in the scene. | |
| `problema.crowd_value` | There is an invalid value in the Crowd of "{objeto}". | |
| `conserto.crowd_value` | Make the fade-out distance larger than the appear distance, speed above zero (minimum before maximum), and count up to 2000. | |
| `problema.light_sun_only` | Time of day and Points at only work on a Sun light ("{objeto}"). | |
| `conserto.light_sun_only` | Change the light type to Sun or clear those fields. | |
| `problema.light_shafts_value` | Light shafts is outside 0 to 1. | Scene settings |
| `conserto.light_shafts_value` | Use 0 to 1: 0 turns it off, 0.3 is a light haze and 1 a place full of dust. | |
| `problema.light_shafts_no_sun` | Light shafts does nothing: the scene has no Sun with shadows. | Scene settings |
| `conserto.light_shafts_no_sun` | Turn on Shadows on the Sun light. | |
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
| `problema.prefab_broken` | The copy "{objeto}" cannot open: its template file is missing or has an error. | |
| `conserto.prefab_broken` | Fix or bring back the file in the prefabs folder, or delete the copy. | |
| `problema.model_file_missing` | The model of "{objeto}" needs a file next to it that does not exist (a texture) and shows without it. | |
| `conserto.model_file_missing` | Copy that file next to the model, or import the model again so its textures go inside the .glb. | |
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
| `cli.build.no_project_folder_to_save_the_probe` | no project folder to save the probe in | |
| `cli.build.the_object_has_no_reflection_probe` | the object has no reflection probe (or the quality is low) | |
| `cli.build.the_probe_uses_ready_made_faces_nothing_to_calculate` | the probe uses ready-made faces: nothing to calculate | |
| `cli.build.compiling_the_game_for_mac` | Compiling the game for Mac (the first time takes a few minutes) | |
| `cli.build.compiling_the_game_for_windows` | Compiling the game for Windows (the first time takes a few minutes) | |
| `cli.build.compiling_the_game_for_linux` | Compiling the game for Linux (the first time takes a few minutes) | |
| `cli.build.compiling_the_game_for_the_web` | Compiling the game for the Web (the first time takes a few minutes) | |
| `cli.build.packaging_the_mac_app_with` | Packaging the Mac app with the game files | |
| `cli.build.packaging_the_windows_game_with` | Packaging the Windows game with the game files | |
| `cli.build.packaging_the_linux_game_with` | Packaging the Linux game with the game files | |
| `cli.build.packaging_the_web_page_with` | Packaging the web page with the game files | |
| `cli.build.signing_for_this_mac_no` | Signing for this Mac (no certificate) | |
| `cli.build.failed_colon` | {what} failed: | |
| `cli.build.compile_for_mac` | compile for Mac | |
| `cli.build.compile_for_windows` | compile for Windows | |
| `cli.build.compile_for_linux` | compile for Linux | |
| `cli.build.compile_for_the_web` | compile for the Web | |
| `cli.build.join_apple_silicon_and_intel` | join Apple Silicon and Intel | |
| `cli.build.sign_the_mac_app` | sign the Mac app | |
| `cli.build.compress_the_game_folder` | compress the game folder | |
| `cli.build.prepare_the_webassembly` | prepare the WebAssembly | |
| `cli.build.warning_could_not_make_the_mac` | warning: could not make the Mac icon from {a} ({erro}); the app keeps the default icon | |
| `cli.build.wasm_opt_mb_to_mb` | wasm-opt: {a} MB to {b} MB | |
| `cli.build.warning_wasm_opt_failed_the` | warning: wasm-opt failed; the page keeps the bigger file | |
| `cli.build.wasm_opt_not_found_the` | wasm-opt not found: the page works, only with a bigger download | |
| `cli.build.built_in_s_mb` | built in {s} s, {mb} MB | |
| `cli.build.done` | Done | |
| `cli.build.rust_target_for_the_other_mac` | Rust target for the other Mac processor (optional: one app for Apple Silicon and Intel) | |
| `cli.build.zig_linker` | zig (linker) | |
| `cli.build.mingw_w64_linker` | mingw-w64 (linker) | |
| `cli.build.linux_sound_library_libasound2_dev` | Linux sound library (libasound2-dev) | |
| `cli.build.sound_library_libasound2_dev` | Sound library (libasound2-dev) | |
| `cli.build.wasm_opt_optional_smaller_download` | wasm-opt (optional: smaller download) | |
| `cli.build.test_mode_is_for_phones` | Test mode is for phones: use the android target. To try the game on this computer, use Play in the editor or `forja play`. | |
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
| `cli.build.phone_services_in_the_app` | phone services in the app: {a} | |
| `cli.build.phone_services_nothing_changed` | phone services: nothing changed since the last build | |
| `cli.build.compiling_the_phone_services` | Compiling the phone services (the first time downloads their libraries) | |
| `cli.build.download_the_libraries_of_the_phone` | download the libraries of the phone services | |
| `cli.build.compile_the_phone_services` | compile the phone services | |
| `cli.build.make_the_phone_services_smaller` | make the phone services smaller (strip) | |
| `cli.build.name_the_phone_services` | name the phone services | |
| `cli.build.sign_what_goes_inside_the_app` | sign what goes inside the app (codesign) | |
| `cli.build.notifications_sent_by_a_server` | notifications sent by a server (Firebase Cloud Messaging) don't work yet; the ones the game schedules with notify() do | |
| `cli.build.the_game_saves_pictures_in_the` | the game saves pictures in the gallery, and the iPhone tells the player why. Write the reason in ios.usage.photos_add, in the language of the game; for now the app goes with a general one | |
| `cli.build.firebase_file` | Firebase file | |
| `cli.build.is_for_not_for` | {a} is for {b}, not for {c} | |
| `cli.build.has_no_android_app` | {a} has no Android app | |
| `cli.build.has_no_bundle_id` | {a} has no BUNDLE_ID of an app | |
| `cli.build.in_the_firebase_console_add_an_android` | In the Firebase console, add an Android app with the package name {a}, download google-services.json and put it in {b} | |
| `cli.build.in_the_firebase_console_add_an_apple` | In the Firebase console, add an Apple app with the bundle ID {a}, download GoogleService-Info.plist and put it in {b} | |
| `cli.build.xcode_needs_or_newer` | Xcode {a}; needs {b} or newer | |
| `cli.script.inside` | inside {f}(): {motivo} | |
| `cli.script.does_not_take_value_s` | {name} does not take {args} value(s) of this type. Use {a} | |
| `cli.script.the_function_does_not_exist` | the function {name} does not exist. Did you mean {n}? | |
| `cli.script.the_function_does_not_exist_2` | the function {name} does not exist (not in the script, not in the Forja API) | |
| `cli.script.the_variable_does_not_exist` | the variable '{v}' does not exist here. Create it with let {v} = ... or keep it in this.{v} to use it in another function | |
| `cli.script.the_field_does_not_exist` | the field '{p}' does not exist | |
| `cli.script.this_does_not_exist_here` | this does not exist here. To use this inside another function of the script, call it with this in front: this.my_function() | |
| `cli.script.expected_got` | expected {tipo}, got {tipo_b} | |
| `cli.script.division_by_zero` | division by zero | |
| `cli.script.the_list_has_item_s` | the list has {n} item(s) and index {i} is out of range | |
| `cli.script.the_key_does_not_exist` | the key {i} does not exist | |
| `cli.script.the_script_took_too_long` | the script took too long in this frame (endless loop?) and was stopped | |
| `cli.script.a_function_called_itself_too` | a function called itself too many times and was stopped | |
| `cli.script.too_big` | {what} too big | |
| `cli.script.a_text_is_too_long` | a text is too long (the most is 65,536 letters; one with an accent counts as 2). Check the loop that adds to it, or split it into a list of texts | |
| `cli.script.a_list_is_too_long` | a list is too long (the most is 1,000,000 items, with the ones of the lists inside it). Check the loop that adds to it, or split it | |
| `cli.script.a_map_is_too_big` | a map is too big (the most is 1,000,000 fields, with the ones of the maps inside it). Check the loop that adds to it, or split it | |
| `cli.script.too_much_text_inside` | a list or a map has too much text inside (the most is 4,000,000 letters; one with an accent counts as 2). Check the loop that adds to it, or split it | |
| `cli.script.the_constant_cannot_be_changed` | the constant {c} cannot be changed | |
| `cli.script.error` | error: {v} | |
| `cli.script.decimal_number` | decimal number | |
| `cli.script.true_false` | true/false | |
| `cli.script.nothing` | nothing | |
| `cli.script.map` | map | |
| `cli.script.the_script_ends_too_early` | The script ends too early: a '}', ')' or ']' is not closed | |
| `cli.script.was_not_expected_here` | '{s}' was not expected here | |
| `cli.script.text_without_closing_quotes_close` | Text without closing quotes: close it with " on the same line | |
| `cli.script.invalid_number` | Invalid number: '{s}' | |
| `cli.script.invalid_name_use_letters_numbers` | Invalid name: '{s}'. Use letters, numbers and _ | |
| `cli.script.invalid_sequence` | Invalid \ sequence: '{s}' | |
| `cli.script.invalid_symbol` | Invalid symbol: '{s}' | |
| `cli.script.unknown_operator` | Unknown operator: '{s}' | |
| `cli.script.between_the_values_passed_to` | between the values passed to {n}(…) | |
| `cli.script.to_close_the_call_to` | to close the call to {n}(…) | |
| `cli.script.to_open_the_function_call` | to open the function call | |
| `cli.script.between_the_parameters_of` | between the parameters of {n} | |
| `cli.script.to_close_the_parameters_of` | to close the parameters of {n} | |
| `cli.script.at_the_end_of_this` | at the end of this statement | |
| `cli.script.to_open_the_block` | to open the block | |
| `cli.script.to_close_the_block` | to close the block | |
| `cli.script.between_the_list_items` | between the list items | |
| `cli.script.to_close_the_list` | to close the list | |
| `cli.script.between_the_map_fields` | between the map fields | |
| `cli.script.to_close_the_map` | to close the map | |
| `cli.script.to_close_the` | to close the '(' | |
| `cli.script.to_close_the_2` | to close the '[' | |
| `cli.script.missing` | Missing '{t}' {motivo} | |
| `cli.script.a_symbol_is_missing_here` | A symbol is missing here | |
| `cli.script.an_expression_is_missing_here` | An expression ({s}) is missing here | |
| `cli.script.the_variable_name_is_missing` | The variable name is missing | |
| `cli.script.the_field_name_is_missing` | The field name is missing after the '.' | |
| `cli.script.reserved_word_in_the_language` | Reserved word in the language: '{s}'. Choose another name | |
| `cli.script.this_name_cannot_be_used` | This name cannot be used for a variable: '{s}' | |
| `cli.script.repeated_variable` | Repeated variable: '{s}' | |
| `cli.script.repeated_field_in_the_map` | Repeated field in the map: '{s}' | |
| `cli.script.the_function_with_parameter_s` | The function {s} with {n} parameter(s) already exists in this script | |
| `cli.script.the_function_name_is_missing` | The function name is missing after 'fn' | |
| `cli.script.parameter_is_repeated_in` | Parameter '{a}' is repeated in {s} | |
| `cli.script.fn_functions_go_outside_other` | 'fn' functions go outside other functions and blocks | |
| `cli.script.the_constant_cannot_be_changed_2` | The constant {s} cannot be changed | |
| `cli.script.a_value_cannot_be_stored` | A value cannot be stored here: the left side of '=' must be a variable or a field | |
| `cli.script.break_only_works_inside_a` | 'break' only works inside a loop | |
| `cli.script.expression_too_complex_split_it` | Expression too complex: split it into smaller parts | |
| `cli.script.expected_got_2` | Expected {r}, got {a} | |
| `cli.script.takes_other_parameters_use` | {a} takes other parameters: use {b} | |
| `cli.script.function_does_not_exist_did` | function '{a}' does not exist; did you mean {near}? | |
| `cli.jogo.animation_sets_only_work_on` | animation sets only work on a model | |
| `cli.jogo.animation_set_doesn_t_exist` | animation set "{name}" doesn't exist. {a} | |
| `cli.jogo.put_the_files_in_animation` | Put the files in animation_sets. | |
| `cli.jogo.the_file_has_no_animations` | The file has no animations. | |
| `cli.jogo.animation_doesn_t_exist_in` | {id}: animation "{name}" doesn't exist in {file}. {motivo} | |
| `cli.jogo.the_object_has_no_model` | the object has no model | |
| `cli.jogo.language_the_game_has_no` | language: the game has no idiomas/{l}.json | |
| `cli.jogo.inputs_key_doesn_t_exist` | inputs: key '{key}' doesn't exist (use KeyW, ArrowUp, Space...) | |
| `cli.jogo.time_is_up_the_run` | time is up: the run went over {a} seconds (raise timeout_s in the plan, up to 3600) | |
| `cli.jogo.the_scene_did_not_start` | the scene did not start: still loading {a} | |
| `cli.jogo.isn_t_on_the_screen` | '{a}' isn't on the screen in this frame | |
| `cli.jogo.capture_wasn_t_saved` | capture wasn't saved: {motivo} | |
| `cli.jogo.no_scene_is_loaded` | no scene is loaded | |
| `cli.jogo.the_scene_has_nothing_to` | the scene has nothing to bake: mark objects as static and a light as baked | |
| `cli.jogo.mesh_didn_t_load` | mesh didn't load | |
| `cli.jogo.mesh_has_no_uv` | mesh has no UV | |
| `cli.jogo.model_has_no_second_uv` | model has no second UV (TEXCOORD_1): it keeps real-time light | |
| `cli.jogo.only_a_shape_or_a` | only a shape or a model gets baked light | |
| `cli.jogo.the_scene_is_too_big_for_the_light` | the scene is too big for the light grid: the points would be more than {a} m apart. Raise lightmap.max_mb or lightmap.grid in forja.json | |
| `cli.jogo.the_scene_didn_t_open` | the scene didn't open (see the errors with forja run) | |
| `cli.jogo.the_game_has_no_data` | the game has no data/{name}.json (the data/ folder is empty or missing) | |
| `cli.jogo.the_game_has_no_data_2` | the game has no data/{name}.json; it has: {a} | |
| `cli.jogo.invalid_date_month_from_1` | invalid date {y}-{mo}-{d} {h}:{mi}:{s}: month from 1 to 12, day from 1 to 31, hour from 0 to 23, minute and second from 0 to 59 | |
| `cli.jogo.has_a_goal` | has a goal | |
| `cli.jogo.couldn_t_build_the_collider` | couldn't build the collider of '{path}'; use collider.shape and collider.size | |
| `cli.jogo.part_of_has_no_mesh` | part '{name}' of '{path}' has no mesh to become a collider; use collider.shape and collider.size | |
| `cli.jogo.the_object_has_no_ik` | the object has no ik component | |
| `cli.jogo.the_ik_has_no_chain` | the ik has no chain with the tip "{bone}". Use: {a}. | |
| `cli.jogo.scene` | scene '{name}': {erro} | |
| `cli.jogo.file_didn_t_load` | file '{p}' didn't load | |
| `cli.jogo.fixed_list` | fixed list | |
| `cli.jogo.invalid_baked_light_image` | invalid baked light image | |
| `cli.jogo.baked_light_image_is_cut` | baked light image is cut short ({w}x{h}) | |
| `cli.jogo.shape_has_no_second_uv` | shape has no second UV (use box, plane, sphere or a model with TEXCOORD_1) | |
| `cli.jogo.lod_the_bevy_depth_shader` | lod: the Bevy depth shader changed; switching may open holes at high quality | |
| `cli.jogo.the_scene_has_no_camera` | the scene has no camera | |
| `cli.jogo.the_material_needs_a_map` | the material needs a map, like #{color} | |
| `cli.jogo.invalid_material` | invalid material: {erro} | |
| `cli.jogo.invalid_color_use_rrggbb` | invalid color '{c}'; use #rrggbb | |
| `cli.jogo.only_with_land` | only with land | |
| `cli.jogo.address_must_start_with` | address '{url}' must start with {a} | |
| `cli.jogo.there_are_already_requests_waiting` | there are already {max_http} requests waiting for an answer; wait for an on_http | |
| `cli.jogo.couldn_t_start_the_request` | couldn't start the request: {erro} | |
| `cli.jogo.there_are_already_open_connections` | there are already {max_ws} open connections; close one with ws_close | |
| `cli.jogo.couldn_t_open_the_connection` | couldn't open the connection: {erro} | |
| `cli.jogo.connection_doesn_t_exist_it` | connection {id} doesn't exist (it closed or never opened) | |
| `cli.jogo.ws_send_needs_text_a` | ws_send needs text, a map, a list or a blob | |
| `cli.jogo.connection_is_already_closed` | connection {id} is already closed | |
| `cli.jogo.the_server_took_too_long` | the server took too long to answer | |
| `cli.jogo.address_not_found_no_internet` | address not found (no internet or wrong name) | |
| `cli.jogo.the_server_refused_the_connection` | the server refused the connection (is it off?) | |
| `cli.jogo.answer_too_big_limit_is` | answer too big (limit is 4 MB) | |
| `cli.jogo.couldn_t_talk_to_the` | couldn't talk to the server | |
| `cli.jogo.at_least_one_point` | at least one point | |
| `cli.jogo.the_model_s_object_doesn` | the model's object doesn't exist | |
| `cli.jogo.has_no_model` | '{a}' has no model | |
| `cli.jogo.model_is_still_loading` | model '{path}' is still loading | |
| `cli.jogo.model_has_no_scene` | model '{path}' has no scene inside, so it doesn't show: export it again with its objects in a scene | |
| `cli.jogo.the_model_of_has_no` | the model of '{a}' has no part '{name}'; it has: {b} | |
| `cli.jogo.was_just_added` | was just added | |
| `cli.jogo.set_part_the_model_of` | set_part: the model of '{a}' has no part '{b}'; it has: {c} | |
| `cli.jogo.regions_the_files_didn_t` | regions: the files didn't arrive in {max} frames; the game went on without waiting | |
| `cli.jogo.not_a_glb_file` | not a .glb file | |
| `cli.jogo.glb_file_is_cut_short` | .glb file is cut short | |
| `cli.jogo.the_glb_has_no_index` | the .glb has no index | |
| `cli.jogo.accessor_without_count` | accessor without count | |
| `cli.jogo.accessor_not_supported` | accessor {t} not supported | |
| `cli.jogo.type_not_supported` | type {ct} not supported | |
| `cli.jogo.accessor_without_data_sparse_is` | accessor without data (sparse is not supported) | |
| `cli.jogo.only_the_first_buffer_of` | only the first buffer of the .glb is read | |
| `cli.jogo.animation_data_outside_the_file` | animation data outside the file | |
| `cli.jogo.the_file_has_no_animations_2` | the file has no animations | |
| `cli.jogo.no_bone_of_the_file` | no bone of the file exists in the model (different skeletons) | |
| `cli.jogo.sampler_without_times` | sampler without times | |
| `cli.jogo.sampler_without_values` | sampler without values | |
| `cli.jogo.only_of_bones_exist_in` | {from}: only {a} of {b} bones exist in {model} | |
| `cli.jogo.director_target_doesn_t_exist` | director: target '{a}' doesn't exist | |
| `cli.jogo.director_shot_type_doesn_t` | director: shot type '{k}' doesn't exist; use {a} | |
| `cli.jogo.has_no_camera_rail` | '{id}' has no camera_rail | |
| `cli.jogo.the_rail_of_has_no` | the rail of '{id}' has no points | |
| `cli.jogo.ensure_just_turned_it_on` | ensure just turned it on | |
| `cli.jogo.shot_is_not_a_type` | shot: '{a}' is not a type ({b}) or an object of the scene | |
| `cli.jogo.shot_the_target_is_missing` | shot {a}: the target is missing | |
| `cli.jogo.shot_target_doesn_t_exist` | shot {a}: target '{t}' doesn't exist | |
| `cli.jogo.screenshot_couldn_t_create` | screenshot: couldn't create {a}: {erro} | |
| `cli.jogo.doesn_t_exist_use` | {what} '{v}' doesn't exist; use {a} | |
| `cli.jogo.test_player` | Test player | |
| `cli.jogo.sound_doesn_t_exist` | sound '{path}' doesn't exist | |
| `cli.jogo.sound_didn_t_open_use` | sound '{path}' didn't open ({erro}); use .ogg (Vorbis) or .wav | |
| `cli.jogo.sound_is_empty` | sound '{path}' is empty | |
| `cli.jogo.the_pack_styles_are_still` | the pack styles are still arriving | |
| `cli.jogo.set_theme_theme_doesn_t` | set_theme: theme '{name}' doesn't exist; did you mean '{c}'? | |
| `cli.jogo.set_theme_theme_doesn_t_2` | set_theme: theme '{name}' doesn't exist; use {a} | |
| `cli.jogo.style_doesn_t_exist_did` | style '{name}' doesn't exist; did you mean '{c}'? | |
| `cli.jogo.style_isn_t_in_styles` | style '{name}' isn't in styles/ or in the library | |
| `cli.jogo.style_image_isn_t_in` | style: image '{path}' isn't in the project | |
| `cli.jogo.heightmap_image_didn_t_load` | '{id}': heightmap image '{a}' didn't load | |
| `cli.jogo.heightmap_image_is_empty_or` | '{id}': heightmap image '{a}' is empty or in a format the terrain can't read | |
| `cli.jogo.timeline_clips_asks_for_but` | {a}: timeline.clips asks for '{name}', but the object has no model or sprite | |
| `cli.jogo.can_t_animate` | {a}: can't animate '{b}' ({c}) | |
| `cli.jogo.was_just_read` | was just read | |
| `cli.jogo.needs_light` | needs light | |
| `cli.jogo.needs_mesh_sprite_text_or` | needs mesh, sprite, light or a screen item with a color | |
| `cli.jogo.invalid_value` | invalid value | |
| `cli.jogo.file_doesn_t_exist` | file '{path}' doesn't exist | |
| `cli.jogo.file_didn_t_load_2` | file '{path}' didn't load{a} | |
| `cli.jogo.shader_parameter_image_doesn_t` | {id}: shader {a}: parameter '{b}': image '{f}' doesn't exist | |
| `cli.jogo.the_object_has_no_shader` | the object has no shader | |
| `cli.jogo.shader_has_an_error_see` | shader {a} has an error; see the Console | |
| `cli.jogo.shader_has_no_parameter_it` | shader {a} has no parameter '{name}' (it has: {b}) | |
| `cli.jogo.parameter_image_doesn_t_exist` | parameter '{name}': image '{f}' doesn't exist | |
| `cli.jogo.parameter` | parameter '{name}': {erro} | |
| `cli.jogo.object_doesn_t_exist` | object '{id}' doesn't exist | |
| `cli.jogo.is_not_an_object_with` | '{id}' is not an object with path_graph | |
| `cli.jogo.speed_must_be_above_zero` | speed must be above zero; to stop, use stop(id) | |
| `cli.jogo.has_no_tilemap` | '{id}' has no tilemap | |
| `cli.jogo.has_no_model_or_sprite` | '{id}' has no model or sprite to animate | |
| `cli.jogo.the_network_only_works_inside` | the network only works inside a script | |
| `cli.jogo.after_and_every_only_work` | after and every only work inside a script | |
| `cli.jogo.this_script_has_no_function` | this script has no function '{f}' without parameters | |
| `cli.jogo.more_than_100_calls_scheduled` | more than 100 calls scheduled on the same object; after inside on_update schedules a new one every step | |
| `cli.jogo.the_game_has_no_language` | the game has no language '{code}'; it has: {a}. Create idiomas/{code}.json | |
| `cli.jogo.was_just_created_use_split` | '{id}' was just created: use split_part in the next step | |
| `cli.jogo.part_of_is_already_the` | part '{part}' of '{id}' is already the object '{name}' | |
| `cli.jogo.expected_the_number_play_sound` | expected the number play_sound returns or the id of an object with audio, got {v} | |
| `cli.jogo.the_http_post_body_must` | the http_post body must be text, a map or a list, got {a} | |
| `cli.jogo.ws_send_needs_text_a_2` | ws_send needs text, a map, a list or a blob, got {a} | |
| `cli.jogo.expected_a_number_got` | expected a number, got {t} | |
| `cli.jogo.invalid_number_infinite_or_nan` | invalid number (infinite or NaN) | |
| `cli.jogo.expected_a_point_x_y` | expected a point [x, y, z] or position(id), got {v} | |
| `cli.jogo.the_network_has_points_0` | the network has points 0 to {a}, got {i} | |
| `cli.jogo.the_path_needs_at_least` | the path needs at least 2 points: [[0, 0, 0], [0, 0, -40]] | |
| `cli.jogo.path_with_more_than_500` | path with more than 500 points | |
| `cli.jogo.particle_effect_isn_t_in` | particle effect '{n}' isn't in particles/ or in the library; use {a} | |
| `cli.jogo.curve_doesn_t_exist_use` | curve '{name}' doesn't exist; use {a} | |
| `cli.jogo.field_doesn_t_exist_use` | field '{name}' doesn't exist; use {a} | |
| `cli.jogo.yoyo_is_true_or_false` | yoyo is true or false | |
| `cli.jogo.option_doesn_t_exist_use` | option '{k}' doesn't exist; use curve, delay, repeat, yoyo and name | |
| `cli.jogo.sequence_takes_up_to_200` | sequence takes up to 200 steps | |
| `cli.jogo.is_true_or_false` | {k} is true or false | |
| `cli.jogo.option_doesn_t_exist_use_2` | option '{k}' doesn't exist; use secs, volume, pitch, looped, start, bpm, channel and muffle | |
| `cli.jogo.option_doesn_t_exist_use_3` | option '{k}' doesn't exist; use volume, pitch, looped, channel, secs, start, bpm, muffle, at, near, far, falloff and far_muffle | |
| `cli.jogo.is_not_a_car_it` | '{a}' is not a car: it needs a vehicle with wheels | |
| `cli.jogo.has_no_wheel_use_all` | '{id}' has no wheel '{which}'; use all, front, rear, left, right or the wheel id | |
| `cli.jogo.drive_is_true_or_false` | drive is true or false | |
| `cli.jogo.steer_is_true_or_false` | steer is true or false | |
| `cli.jogo.option_doesn_t_exist_use_4` | option '{k}' doesn't exist; use radius, width, camber, offset, pressure, grip, brake, suspension_hz, suspension_damping, suspension_travel, steer_angle, drive, steer and model | |
| `cli.jogo.wheels_change_with_set_wheel` | wheels change with set_wheel(id, wheel, options) | |
| `cli.jogo.visible_is_true_or_false` | visible is true or false | |
| `cli.jogo.option_doesn_t_exist_use_5` | option '{k}' doesn't exist; use rotation, position, scale, visible and secs | |
| `cli.jogo.set_model_expects_a_glb` | set_model expects a .glb from the project, got '{path}' | |
| `cli.jogo.has_no_link_from_to` | '{net}' has no link from {a} to {b} | |
| `cli.jogo.the_joint_needs_two_different` | the joint needs two different objects; "" holds it to the world | |
| `cli.jogo.has_no_rigidbody_the_joint` | '{x}' has no rigidbody: the joint needs one on both sides | |
| `cli.jogo.came_from_a_map` | came from a map | |
| `cli.jogo.every_needs_a_time_above` | every needs a time above zero | |
| `cli.jogo.has_no_color_needs_mesh` | '{id}' has no color (needs mesh, sprite, light or a screen item with a color) | |
| `cli.jogo.has_no_light` | '{id}' has no light | |
| `cli.jogo.has_no_timeline` | '{id}' has no timeline | |
| `cli.jogo.camera_zoom_needs_a_value` | camera_zoom needs a value above zero: 1 = normal, 2 = twice as close | |
| `cli.jogo.invalid_color_use_rrggbb_3` | invalid color '{c}', use #rrggbb | |
| `cli.jogo.shot_type_doesn_t_exist` | shot type '{a}' doesn't exist; use {b} | |
| `cli.jogo.shake_doesn_t_exist_use` | shake '{name}' doesn't exist; use {a} | |
| `cli.jogo.set_time_scale_needs_0` | set_time_scale needs 0 or more: 1 = normal, 0.3 = slow motion, 0 = the world pauses | |
| `cli.jogo.style_doesn_t_exist_use` | style '{name}' doesn't exist; use day, sunset, night, retro or neutro | |
| `cli.jogo.kind_doesn_t_exist_use` | kind '{kind}' doesn't exist; use torch, pulse, broken or siren | |
| `cli.jogo.quality_doesn_t_exist_use` | quality '{name}' doesn't exist; use low, medium or high | |
| `cli.jogo.object_isn_t_in_the` | object '{id}' isn't in the scene | |
| `cli.jogo.template_isn_t_in_the` | template '{t}' isn't in the scene | |
| `cli.jogo.didn_t_come_from_take` | '{id}' didn't come from take or create | |
| `cli.jogo.has_no_model_to_change` | '{id}' has no model to change the animation set | |
| `cli.jogo.target_is_the_id_of` | target is the id of an object, or "" to step on the ground | |
| `cli.jogo.option_doesn_t_exist_use_6` | option '{k}' doesn't exist; use target, weight and offset | |
| `cli.jogo.has_no_terrain_or_the` | '{id}' has no terrain (or the heightmap image didn't load) | |
| `cli.jogo.tile_doesn_t_exist_the` | tile {n} doesn't exist: the image has 0 to {a}, and -1 erases | |
| `cli.jogo.column_row_is_outside_the` | column {x}, row {y} is outside the map | |
| `cli.jogo.paused_is_true_or_false` | paused is true or false | |
| `cli.jogo.option_doesn_t_exist_use_7` | option '{k}' doesn't exist; use volume, pitch, muffle, paused and secs | |
| `cli.jogo.has_no` | '{a}' has no {b} | |
| `cli.jogo.offset_is_x_y` | offset is [x, y] | |
| `cli.jogo.option_doesn_t_exist_use_8` | option '{k}' doesn't exist; use offset, alpha and scale | |
| `cli.jogo.vibration_strength_doesn_t_exist` | vibration strength '{n}' doesn't exist; use "light", "medium" or "strong", or vibrate(0.5, 0.04) | |
| `cli.jogo.ad_type` | ad type | |
| `cli.jogo.product_isn_t_in_services` | product '{id}' isn't in services.store.products of forja.json; it has: {a} | |
| `cli.jogo.notify_seconds_from_1_to` | notify: seconds from 1 to 30 days (2592000) | |
| `cli.jogo.ad_result` | ad result | |
| `cli.jogo.app_state` | app state | |
| `cli.jogo.purchase_result` | purchase result | |
| `cli.jogo.script_didn_t_load` | script '{a}' didn't load | |
| `cli.jogo.the_game_keeps_the_previous` | {path}: {a} (the game keeps the previous version) | |
| `cli.jogo.in_on_reload` | {a} ({b}) in on_reload: {c} | |
| `cli.jogo.script_reloaded_on_object_s` | [script] {p} reloaded on {n} object(s) | |
| `cli.jogo.bot_write_fn_on_start` | bot: write fn on_start() { ... } or fn on_update(dt) { ... }; commands outside a function don't run | |
| `cli.jogo.in` | {a} ({b}) in {f}: {erro} | |
| `cli.jogo.invalid_vibration_strength` | invalid vibration strength | |
| `cli.jogo.track_must_be_snake_case` | track: '{name}' must be snake_case (lowercase letters, numbers and _), up to 40 letters, like level_complete | |
| `cli.jogo.phone_pack_states` | phone: pack.states: {erro} | |
| `cli.jogo.the_phone_only_answers_inside` | the phone only answers inside a script | |
| `cli.jogo.screenshot_the_name_is_empty` | screenshot: the name is empty | |
| `cli.jogo.screenshot_this_game_has_no` | screenshot: this game has no folder to save pictures | |
| `cli.jogo.the_game_has_no_language_2` | the game has no language '{code}' | |
| `cli.jogo.progress_wasn_t_saved` | progress wasn't saved: {erro} | |
| `cli.jogo.expects_x_y_z_got` | '{a}' expects [x, y, z], got {v} | |
| `cli.jogo.doesn_t_work_in_a` | '{k}' doesn't work in a step; use field, to, secs and curve, or wait | |
| `cli.jogo.is_inside` | '{to}' is inside '{id}' | |
| `cli.jogo.usage_forja_bake_project_folder` | usage: forja_bake <project folder> <scene> | |
| `cli.jogo.this_device_doesn_t_have` | this device doesn't have this service yet | |
| `cli.jogo.phone_failed` | phone: {a} failed: {b} | |
| `cli.jogo.phone_background_thread` | phone background thread | |
| `cli.jogo.image_doesn_t_exist` | image {a} doesn't exist | |
| `cli.jogo.no_folder_for_the_simulated` | no folder for the simulated gallery | |
| `cli.jogo.invalid_image_path_use_what` | invalid image path: '{arquivo}'; use what screenshot() returns or images/x.png | |
| `cli.jogo.the_phone_background_thread_stopped` | the phone background thread stopped | |
| `cli.jogo.phone_vibrate_for_ms` | phone: vibrate {a} for {ms} ms | |
| `cli.jogo.service_name_is_empty_or` | service name is empty or too long | |
| `cli.jogo.phone_save_to_gallery` | phone: save to gallery {path} | |
| `cli.jogo.phone_share` | phone: share "{text}" {path} | |
| `cli.jogo.phone_native` | phone: native {name} {data} | |
| `cli.jogo.phone_open_link` | phone: open link {url} | |
| `cli.jogo.phone_copy` | phone: copy "{text}" | |
| `cli.jogo.open_url_can_t_be_opened` | open_url: '{url}' can't be opened; use a full address with no spaces, like https://example.com/privacy or mailto:help@example.com | |
| `cli.jogo.open_url_a_link_was_opened` | open_url: a link was opened less than 1 second ago; call it once per tap | |
| `cli.jogo.copy_text_the_text_has` | copy_text: the text has {a} bytes; copy up to {b} | |
| `cli.jogo.set_max_fps_is_out_of` | set_max_fps: {a} is out of range; use {b} to {c} (30 saves battery, 60 is the usual), or 0 for the engine's own | |
| `cli.jogo.no_app_on_this_device_opens` | no app on this device opens this address | |
| `cli.jogo.this_device_didn_t_copy` | this device didn't copy the text | |

### Publish to the stores (§26)

| Key | Text | Notes |
|---|---|---|
| `barra.gerar_app.publicar` | Publish to the stores… | |
| `publicar.titulo` | Publish | |
| `publicar.servidor_teste` | Test server | |
| `publicar.conferir` | Check stores | |
| `publicar.conferido_ha` | Checked {tempo} ago | |
| `publicar.revisar_enviar` | Review and send… | |
| `publicar.motivo.conectar` | Connect a store first | |
| `publicar.motivo.problemas` | Fix {n} problems first | |
| `publicar.motivo.nada` | Nothing to send | |
| `publicar.nav.visao` | Overview | |
| `publicar.nav.textos` | Texts | |
| `publicar.nav.capturas` | Screenshots | |
| `publicar.nav.formularios` | Forms | |
| `publicar.nav.versao` | Version & track | |
| `publicar.nav.mudancas` | Changes | |
| `publicar.nav.envios` | Recent sends | |
| `publicar.loja.nao_conectada` | Not connected | |
| `publicar.loja.conectada` | Connected | |
| `publicar.loja.conectar` | Connect… | |
| `publicar.loja.app_nao_existe` | The app {pacote} does not exist in {loja} yet. | |
| `publicar.loja.criar_no_site` | Only you can create it, on the store site. Then check again. | |
| `publicar.loja.chave_recusada` | {loja} refused the saved key. It may have been removed. Connect again. | |
| `publicar.loja.sem_internet` | No internet. Showing what Forja saw at {hora}. | |
| `publicar.conectar.escolher_chave` | Choose the key file… | |
| `publicar.conectar.ok` | Connected. Forja saved the key in the Mac Keychain. You can delete the downloaded file. | |
| `publicar.salvo_chaves` | Saved in the Keychain | |
| `publicar.trocar` | Replace… | |
| `publicar.pronto.titulo` | Ready to send? | |
| `publicar.campo.longo` | Too long for {loja}: {n} of {max} characters. Cut {resto}. | |
| `publicar.campo.longo_bytes` | Too long for the App Store: {n} of {max} bytes (accented letters count 2). Cut {resto}. | |
| `publicar.campo.falta` | Missing. The store will show the {idioma} text. | |
| `publicar.copiar_de` | Copy from {idioma} | |
| `publicar.mesmas_capturas` | Same screenshots for every language | |
| `publicar.captura.tamanho_errado` | {atual}. This slot needs {certo}. | |
| `publicar.captura.jogando` | Capture by playing… | |
| `publicar.captura.nova` | New | |
| `publicar.captura.cru_nota` | Forja saves the raw game screens. Your AI makes the store images from them. | |
| `publicar.captura.cru_salvas` | {n} raw screenshots saved. Ask your AI to make the store images from them. | |
| `publicar.captura.cru_linha` | {n} raw screenshots for your AI | |
| `publicar.mostrar_pasta` | Show folder | |
| `publicar.trilha.producao_alcance` | Release to | |
| `publicar.trilha.alcance_dica` | You can raise it later or stop it. Players who already got it keep this version. | |
| `publicar.build.ja_usado` | Build {n} was already sent to {loja}. Every send needs a new number. | |
| `publicar.build.subir_para` | Raise to {n} | |
| `publicar.mudancas.comparado_ha` | Compared {tempo} ago | |
| `publicar.mudancas.comparar` | Compare again | |
| `publicar.mudancas.vazio` | The stores already match your project. | |
| `publicar.publico` | public | |
| `publicar.confirmar.titulo` | Send to the stores? | |
| `publicar.confirmar.sem_volta` | This cannot be taken back | |
| `publicar.confirmar.marcar` | I checked the changes. Real people will see the public steps. | |
| `publicar.confirmar.enviar` | Send {n} changes | |
| `publicar.confirmar.enviar_teste` | Send to the test server | |
| `publicar.confirmar.mudou` | Your files changed after this comparison. Compare again to send. | |
| `publicar.enviando` | Sending to the stores · {i} of {n} | |
| `publicar.parar_depois` | Stop after this step | |
| `publicar.fim.ok` | Sent | |
| `publicar.fim.parcial` | Sent {i} of {n} | |
| `publicar.fim.nada` | Nothing was sent | |
| `publicar.fim.resto_ok` | The other changes were sent. Nothing else changed in the store. | |
| `publicar.reenviar` | Send the failed ones again… | |
| `publicar.ia.pede` | The AI wants to send {n} changes to the stores | |
| `publicar.ia.pedido` | Asked by the AI | |
| `publicar.ia.nao_enviar` | Don't send | |
| `publicar.envios.vazio` | No sends yet | |
| `publicar.campo.nome` | App name | |
| `publicar.campo.subtitulo` | Subtitle | |
| `publicar.campo.palavras` | Keywords | |
| `publicar.campo.desc_curta` | Short description | |
| `publicar.campo.desc_completa` | Full description | |
| `publicar.campo.promo` | Promotional text | |
| `publicar.campo.novidades` | What's new | |
| `publicar.campo.url_suporte` | Support URL | |
| `publicar.campo.url_marketing` | Marketing URL | |
| `publicar.campo.url_privacidade` | Privacy policy URL | |
| `publicar.form.idade` | Age rating | |
| `publicar.form.privacidade` | Data safety and privacy | |
| `publicar.form.anuncios` | Ads in the game | |
| `publicar.form.publico_alvo` | Target audience | |
| `publicar.form.cripto` | Encryption (export compliance) | |
| `publicar.form.revisao` | Review information for Apple | |
| `publicar.form.do_projeto` | From your project | |
| `publicar.form.respondido` | Answered {n} of {total} | |
| `publicar.form.nao_respondido` | Not answered | |
| `publicar.form.mudou` | Changed since the last send | |
| `publicar.form.responder` | Answer… | |
| `publicar.form.revisar` | Review… | |
| `publicar.form.por_que` | Why the store asks | |
| `publicar.form.so_voce` | Only you can answer. Forja does not choose for you. | |
| `publicar.form.so_no_site` | Only on the store site | |
| `publicar.form.so_no_site_dica` | Open the site, answer with the answers below and come back to mark it done. | |
| `publicar.form.feito_no_site` | I did it on the site | |
| `publicar.resposta.nao` | None | |
| `publicar.resposta.as_vezes` | Infrequent | |
| `publicar.resposta.frequente` | Frequent | |
| `publicar.idade.advertising` | Advertising | |
| `publicar.idade.alcohol` | Alcohol, tobacco or drugs | |
| `publicar.idade.contests` | Contests | |
| `publicar.idade.gambling` | Gambling | |
| `publicar.idade.gambling_simulated` | Simulated gambling | |
| `publicar.idade.weapons` | Guns or other weapons | |
| `publicar.idade.health` | Health or wellness topics | |
| `publicar.idade.loot_box` | Loot boxes | |
| `publicar.idade.medical` | Medical or treatment information | |
| `publicar.idade.messaging` | Messaging and chat | |
| `publicar.idade.parental` | Parental controls | |
| `publicar.idade.age_assurance` | Age assurance | |
| `publicar.idade.profanity` | Profanity or crude humor | |
| `publicar.idade.sexual` | Sexual content or nudity | |
| `publicar.idade.sexual_graphic` | Graphic sexual content and nudity | |
| `publicar.idade.social` | Social media | |
| `publicar.idade.location` | Shared location | |
| `publicar.idade.dating` | Dating and relationships | |
| `publicar.idade.horror` | Horror or fear themes | |
| `publicar.idade.mature` | Mature or suggestive themes | |
| `publicar.idade.web` | Unrestricted web access | |
| `publicar.idade.ugc` | User-generated content | |
| `publicar.idade.violence_cartoon` | Cartoon or fantasy violence | |
| `publicar.idade.violence_realistic` | Realistic violence | |
| `publicar.idade.violence_graphic` | Prolonged graphic or sadistic realistic violence | |
| `publicar.cripto.usa` | Does the game use encryption? | |
| `publicar.cripto.usa_dica` | HTTPS connections count too. If unsure, open Why the store asks. | |
| `publicar.cripto.isenta` | Is it exempt (only HTTPS and the system's standard encryption)? | |
| `publicar.anuncios.tem` | Does the game show ads? | |
| `publicar.anuncios.tem_dica` | Ads from SDKs, banners and rewarded videos count too. | |
| `publicar.anuncios.rastreio` | Does it use player data for other companies' ads (tracking)? | |
| `publicar.publico_alvo.idades` | Which ages is the game for? | |
| `publicar.publico_alvo.criancas` | Could the game appeal to children? | |
| `publicar.revisao.contato` | Contact for the review | |
| `publicar.revisao.telefone_dica` | With + and the country code, like +1 555 010 0000. | |
| `publicar.revisao.conta_demo` | Does the review need an account to get into the game? | |
| `publicar.revisao.usuario` | Test user | |
| `publicar.revisao.senha` | Test password | |
| `publicar.revisao.senha_dica` | Kept in the Mac Keychain, never in the project. | |
| `publicar.revisao.notas` | Notes for App Review | |

### Performance tab: phone limits (§27)

| Key | Text | Notes |
|---|---|---|
| `desempenho.limite.draw_calls` | Too many draw calls for a phone: {n} (the limit is {max}). Group objects that share a material. | |
| `desempenho.limite.triangles` | Too many triangles for a phone: {n} (the limit is {max}). Use simpler models near the camera, or hide the ones far away (LOD). | |
| `desempenho.limite.objects` | Too many objects drawn at once: {n} (the limit is {max}). Hide what is far away or merge still scenery. | |
| `desempenho.limite.shadow_lights` | More than one light with shadows: {n} (the limit is {max}). Keep shadows only on the main light. | |
| `desempenho.limite.memory_mb` | High memory for a phone: {n} MB (the limit is {max} MB). Shrink big images and long sounds. | |
## U7 Physics: ragdoll and cloth (André; Lara reviews)
| Key | Text | Notes |
|---|---|---|
| `comp.ragdoll` | Ragdoll | |
| `comp.cloth` | Cloth | |
| `campo.active` | Starts on | |
| `campo.looseness` | Joint looseness | |
| `campo.thickness` | Thickness | |
| `campo.pin` | Fixed at | |
| `campo.stiffness` | Stiffness | |
| `campo.gust` | Gusts | |
| `campo.colliders` | Goes around | |
| `opcao.top_corners` | Top corners | |
| `comp.spring_bones` | Spring bones | |
| `campo.first_bone` | First bone | |
| `campo.on_bone` | On bone | |
| `campo.to_bone` | To bone | |
| `campo.damping` | Damping | |
| `campo.max_angle` | Max angle | |
| `problema.spring_without_model` | {objeto} has spring bones but no 3D Model. | |
| `conserto.spring_without_model` | Move the spring bones to the object of the model. | |
| `problema.spring_value` | {objeto} has a value out of range in Spring bones. | |
| `conserto.spring_value` | Use Stiffness and Damping from 0 to 1, Max angle up to 180 and a radius above 0. | |
| `comp.bone_attachment` | Bone attachment | |
| `problema.bone_attachment_without_model` | {objeto} follows a bone, but its parent object has no 3D Model. | |
| `conserto.bone_attachment_without_model` | Put this object inside the object that has the model. | |

## Sound of the place (`reverb_zone`, `doppler`)

| Key | Text | Notes |
|---|---|---|
| `comp.reverb_zone` | Reverb zone | |
| `campo.doppler` | Doppler | |
| `campo.reverb` | Echo | |
| `campo.level` | Level | |
| `campo.fade_zone` | Fade edge | |
| `campo.room_eco` | Room size | |
| `campo.damping_eco` | Damping | |
| `campo.level_eco` | Echo volume | |
| `problema.reverb_value` | {objeto} has a value out of range in Reverb zone. | |
| `conserto.reverb_value` | Use a radius and sides of the area above 0, a fade edge of 0 or more, and room size, damping and echo volume from 0 to 1. | |
| `problema.doppler_without_far` | The sound of {objeto} has Doppler but no place (the distance where it fades out is 0). | |
| `conserto.doppler_without_far` | Give the sound a distance where it fades out, like 40. | |

## U8 Copies spread over an area (`scatter`)

| Key | Text | Notes |
|---|---|---|
| `comp.scatter` | Scatter copies | |
| `campo.random_turn` | Random turn | |
| `campo.tilt` | Lean | |
| `campo.vary_color` | Vary color | |
| `campo.on_ground` | Onto ground | |
| `campo.ground_tag` | Ground tag | |
| `campo.reach` | Reach | |
| `campo.follow_slope` | Follow slope | |
| `campo.sink` | Sink | |
| `campo.mask_image` | Mask | |
| `campo.seed` | Seed | |
| `problema.scatter_value` | {objeto} has an invalid value in Scatter copies. | |
| `conserto.scatter_value` | Fix the value shown. | |
| `problema.scatter_source` | {objeto} has Scatter copies, but nothing to copy. | |
| `conserto.scatter_source` | Add a 3D Shape or a 3D Model to the same object. | |
| `problema.scatter_lod` | The copies of {objeto} do not change with Lighter versions. | |
| `conserto.scatter_lod` | Remove Lighter versions; the Distance of Scatter copies says where they end. | |
| `problema.scatter_collider` | The copies of {objeto} have no collision: only an empty place in the middle of the area would block. | |
| `conserto.scatter_collider` | Remove Collision, or put what blocks in an object of its own. | |
| `problema.scatter_color` | The copies of {objeto} all have the same color: the shader does not read the color of each one. | |
| `conserto.scatter_color` | In the shader, multiply the color by s.color.rgb, or clear Vary color. | |
| `problema.scatter_no_ground` | The copies of {objeto} find no ground, so none shows. | |
| `conserto.scatter_no_ground` | Add Collision to the ground, check the Ground tag, or turn off Onto ground. | |

## Modeling panel (models made from text)

| Key | Text | Notes |
|---|---|---|
| `add.modelo_texto` | Model to shape | |
| `escultura.titulo` | Modeling | |
| `escultura.recolher` | Collapse | |
| `escultura.puxar` | Pull | |
| `escultura.borda` | Inner border | |
| `escultura.arredondar` | Round | |
| `escultura.dica` | Pick a tool and drag a face of the model. | |
| `escultura.dica_puxar` | Drag a face out or in. Shift moves in larger steps. | |
| `escultura.dica_borda` | Drag to the right to make a smaller face inside. | |
| `escultura.dica_arredondar` | Drag to the right to round the edges of the face. Close to an edge, it rounds only that one. | |
| `escultura.dica_copia` | This piece is a copy. To change it, open the text and change the original piece. | |
| `escultura.quanto_puxa` | {n} m | |
| `escultura.quanto_borda` | border of {n} m | |
| `escultura.quanto_arredonda` | rounds {n} m | |
| `escultura.sem_medidas` | This model has no measures to change. Open the text and name a number, like width = 1. | |
| `escultura.erro` | The model could not be built: {erro} | |
| `escultura.abrir_texto` | Open the text | |
| `escultura.peso_um` | 1 part · {t} triangles | |
| `escultura.peso_varios` | {p} parts · {t} triangles | |
