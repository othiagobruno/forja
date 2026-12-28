# Forja: editor text catalog (PT-BR)

Version 2.4, 2026-12-16 (scene effects §21; game features §20, no real device for now; Brasa 2, edit while playing, view on the phone, services and signing) (Build app panel, car, joint, new problems; DESIGN_SYSTEM 1.1). Owner: Lara (Product). Voice: `DESIGN_SYSTEM.md` §6. Flows: `UX_FLOWS.md`.

## 0. How to use

- **Key:** `area.element[.variant]`, lowercase, no accents, separated by dots. E.g. `inicio.criar`.
- **Variables:** in braces, `{nome}`, `{n}`. Plural with two keys: `_um` and `_varios`.
- **Where it lives:** `python3 crates/forja_editor/generate_texts.py` turns this file and `TEXTS_EN.md` into
  `crates/forja_editor/src/ds/texts.rs` (one constant per key); commit the three together. English in
  `TEXTS_EN.md` (same keys; user decision, 2026-12-17).
- **Voice rules (for the Portuguese text):**
  1. Verb first on buttons and commands: "Criar jogo", "Abrir projeto".
  2. Short sentences. A period only on full sentences (tooltips, errors), never on buttons.
  3. Error = what happened + how to fix it. No "Ops!", no "você errou", no "falha fatal".
  4. Ellipsis (…) only when the button opens another window or asks for more data.
  5. Shortcuts in Mac format: ⌘ ⇧ ⌥ ⌃ ⌫; never "Ctrl" in v1.
  6. Glossary terms (§1) always the same on every screen.
  7. Inspector field label (`campo.*`): up to 14 characters, because the column is 96 px wide. The full
     explanation goes in the tooltip, which comes from the schema description in `forja_core` (owner: Caio).
- **Outside the catalog:** file names, object names and code. MCP, skills, CLI, README and docs are always in
  English, with no catalog (user rule, 2026-12-18; `AGENTS.md`).

## 1. Glossary

| Term in the UI | Meaning | Do not use |
|---|---|---|
| jogo / projeto | the game folder (`forja.json`) | game, workspace |
| cena | one screen or level of the game | scene, level |
| objeto | an item in the scene | GameObject, entidade, nó |
| nome (do objeto) | the `id`, used in scripts | id, identificador |
| componente | part of an object (shape, light, sound…) | component |
| molde | hidden object that scripts copy | prefab, template, inativo |
| etiqueta | marker that lets scripts find groups | tag |
| script | `.rhai` logic file | código-fonte, behaviour |
| jogar / parar | run the game in the editor | play mode, executar |
| gerar app | build for phones | build, buildar |
| problema | scene or script error or warning | issue, warning |
| IA | Claude Code, Codex or another AI connected through MCP | agente, bot, LLM |

## 2. Common

| Key | Text | Notes |
|---|---|---|
| `app.nome` | Forja | window title |
| `app.slogan` | Crie jogos de celular junto com a sua IA | start screen |
| `comum.cancelar` | Cancelar | |
| `comum.salvar` | Salvar | |
| `comum.nao_salvar` | Não salvar | |
| `comum.fechar` | Fechar | |
| `comum.copiar` | Copiar | |
| `comum.excluir` | Excluir | |
| `comum.renomear` | Renomear | |
| `comum.duplicar` | Duplicar | |
| `comum.desfazer` | Desfazer | |
| `comum.refazer` | Refazer | |
| `comum.buscar` | Buscar | placeholder |
| `comum.escolher` | Escolher… | empty picker |
| `comum.escolher_arquivo` | Escolher arquivo… | button that opens the file picker (Firebase, keys, icon) |
| `comum.trocar` | Trocar… | next to a file already chosen |
| `comum.carregando` | Carregando… | |
| `comum.ok` | Pronto | |
| `comum.tentar_de_novo` | Tentar de novo | |
| `comum.abrir_pasta` | Abrir pasta | |
| `comum.mostrar_detalhes` | Mostrar detalhes | collapsed log |
| `comum.ocultar_detalhes` | Ocultar detalhes | |

## 3. Start screen

| Key | Text | Notes |
|---|---|---|
| `inicio.novo.titulo` | Novo jogo | title of the small dialog opened by the New game card (UI_AUDIT 1) |
| `inicio.novo.nome_placeholder` | Nome do jogo | current default "Meu Jogo" stays |
| `inicio.novo.nome_invalido` | Use pelo menos uma letra no nome. | disabled button |
| `inicio.novo.previa` | Pasta: {pasta} · Pacote: {id} | |
| `inicio.novo.modelo` | Modelo | phase 2 |
| `inicio.novo.modelo.branco3d` | Em branco 3D | |
| `inicio.criar` | Criar jogo… | today "Criar…" |
| `inicio.criar.dialogo` | Onde salvar o jogo | title of the folder picker |
| `inicio.abrir` | Abrir projeto… | today "Abrir um projeto…" |
| `inicio.abrir.dialogo` | Abrir projeto Forja | |
| `inicio.abrir_existente` | Abrir este projeto | |
| `inicio.recentes` | Recentes | |
| `inicio.recente.aberto_em` | Aberto {quando} | "hoje", "ontem", "12/12" |
| `inicio.recente.sumiu` | Pasta não encontrada | faded card |
| `inicio.recente.remover` | Remover da lista | |
| `inicio.vazio.titulo` | Comece seu primeiro jogo | no recent projects |
| `inicio.cartao.novo.titulo` | Novo jogo | Brasa 2: card 1 (accent) |
| `inicio.cartao.novo.texto` | Comece um jogo do zero. | |
| `inicio.cartao.abrir.titulo` | Abrir projeto | card 2 |
| `inicio.cartao.abrir.texto` | Continue um jogo que está no computador. | |
| `inicio.cartao.ia.titulo` | Conectar IA | card 3 (`ai` color) |
| `inicio.cartao.ia.texto` | Ligue o Claude Code ou o Codex ao Forja. | |
| `tempo.agora` | agora há pouco | relative time (Recent) |
| `tempo.minutos_um` | há 1 minuto | |
| `tempo.minutos_varios` | há {n} minutos | |
| `tempo.horas_um` | há 1 hora | |
| `tempo.horas_varios` | há {n} horas | |
| `tempo.ontem` | ontem | |
| `tempo.dias_varios` | há {n} dias | up to 6 days; after that, the date "12/12" |
| `inicio.vazio.texto` | Crie um jogo em branco e peça para a sua IA montar a primeira fase. | |

## 4. Toolbar, activity bar, tabs and status bar

| Key | Text | Notes |
|---|---|---|
| `barra.projeto.abrir_outro` | Abrir outro projeto… | project menu |
| `barra.projeto.configuracoes` | Configurações do projeto… | |
| `barra.projeto.tela_inicial` | Voltar à tela inicial | today "Tela inicial" |
| `barra.cena` | Cena: {nome} | |
| `barra.cena.nova` | Nova cena… | |
| `barra.cena.nova.titulo` | Nome da nova cena | dialog |
| `barra.desfazer.dica` | Desfazer (⌘Z). Também desfaz o que a IA mudou | |
| `barra.refazer.dica` | Refazer (⇧⌘Z) | |
| `barra.jogar` | Jogar | tooltip: "Jogar (⌘P)" |
| `barra.pausar` | Pausar | tooltip "(⌘⇧P)" |
| `barra.continuar` | Continuar | |
| `barra.parar` | Parar | tooltip "(⌘P)" |
| `barra.gerar_app` | Gerar app | |
| `barra.gerar_app.android` | Android (APK de teste) | |
| `barra.gerar_app.ios` | iPhone (simulador) | |
| `barra.ia` | IA | tooltip "Painel da IA (⌘L)"; today "✨ Conectar IA" |
| `barra.jogar.dica` | Jogar (⌘P) | Brasa 2: icon group without text |
| `barra.pausar.dica` | Pausar (⌘⇧P) | |
| `barra.continuar.dica` | Continuar (⌘⇧P) | |
| `barra.parar.dica` | Parar (⌘P) | |
| `barra.trilha.projeto.dica` | Projeto: abrir outro, configurações, tela inicial | breadcrumb "projeto / cena" |
| `barra.trilha.cena.dica` | Trocar de cena | |
| `barra.prefs.dica` | Preferências (⌘,) | |
| `barra.som.silenciar.dica` | Silenciar o jogo (só no editor) | speaker next to Play; like Unity's Mute Audio |
| `barra.som.ligar.dica` | Ligar o som do jogo (só no editor) | the same button, with sound off |
| `atividade.hierarquia` | Hierarquia | |
| `atividade.arquivos` | Arquivos | |
| `atividade.buscar` | Buscar | |
| `aba.cena` | Cena | |
| `aba.jogo` | Jogo | |
| `aba.nao_salvo.dica` | Mudanças não salvas | dot on the tab |
| `status.editando` | Editando | |
| `status.jogando` | Jogando | |
| `status.pausado` | Pausado | |
| `status.objetos_um` | {cena} · 1 objeto | |
| `status.objetos_varios` | {cena} · {n} objetos | |
| `status.problemas.dica` | {e} erros, {a} avisos. Clique para ver | |
| `status.ia_desconectada` | IA não conectada | clickable |
| `status.ia_aguardando` | Aguardando a IA | |
| `status.ia_conectada` | IA conectada | |
| `status.fps` | {n} fps | |
| `status.gerando` | Gerando {alvo}… | |
| `status.gerando_progresso` | {alvo} · {pct}% | Brasa 2: progress leaves the toolbar |
| `status.ao_vivo` | Jogando · edições ficam salvas | edit while playing |
| `status.celular_conectado` | Celular conectado · {ms} ms | status bar; tooltip with the device name |
| `status.celular_reconectando` | Reconectando ao celular… | |
| `status.celular_desconectado` | Celular desconectado | |

## 5. Scene tab

| Key | Text | Notes |
|---|---|---|
| `cena.adicionar` | Adicionar | today "+ Adicionar" (the + becomes an icon) |
| `cena.ferramenta.mover` | Mover | tooltip "(W)" |
| `cena.ferramenta.girar` | Girar | "(E)" |
| `cena.ferramenta.escala` | Escala | "(R)" |
| `cena.encaixar` | Encaixar | snap; tooltip "Segure ⇧ para encaixar" |
| `cena.focar` | Focar na seleção | "(F)" |
| `cena.dica_navegacao` | Arraste para girar · Botão direito ou ⌥ para mover · Role para aproximar · F para focar · ⇧ para encaixar | today with " \| " |
| `cena.vazia.titulo` | Cena vazia | |
| `cena.vazia.texto` | Adicione um objeto ou peça para a sua IA montar a cena. | |
| `cena.travada_jogando` | Pare o jogo para editar a cena | obsolete with edit while playing; do not use |
| `cena.ui_editar_no_jogo` | Itens de interface ficam na tela do aparelho. Ajuste a posição no Inspetor. | |

### 5.1 Add menu (ready-made models)

| Key | Text | Name of the created object |
|---|---|---|
| `add.caixa` | Caixa | box |
| `add.esfera` | Esfera | sphere |
| `add.capsula` | Personagem (cápsula) | capsule |
| `add.cilindro` | Cilindro | cylinder |
| `add.chao` | Chão | ground |
| `add.sol` | Sol | sun |
| `add.lampada` | Lâmpada | lamp |
| `add.camera` | Câmera | camera |
| `add.particulas` | Partículas | particles |
| `add.texto` | Texto na tela | text |
| `add.botao` | Botão na tela | button |
| `add.joystick` | Joystick | joystick |
| `add.barra` | Barra de vida | bar |
| `add.vazio` | Objeto vazio | object |
| `add.grupo.formas` | Formas | separators become titles |
| `add.grupo.luz_camera` | Luz e câmera | |
| `add.grupo.interface` | Interface | |

## 6. Game tab

| Key | Text | Notes |
|---|---|---|
| `jogo.aparelho` | Aparelho | iPhone, iPhone Pro Max, Android, iPad (names stay) |
| `jogo.girar` | Girar a tela | today only "⟲" |
| `jogo.jogar_aqui` | Jogar aqui | |
| `jogo.mostrar_fps` | Mostrar FPS e objetos | |
| `jogo.fps_completo_um` | {fps} fps · {ms} ms · 1 objeto | pill in the corner of the Game tab; ms with a decimal comma and 1 digit (16,7) |
| `jogo.fps_completo_varios` | {fps} fps · {ms} ms · {n} objetos | use `plural()` with the previous one |
| `jogo.fps_curto` | {fps} fps | after clicking the pill |

## 7. Hierarchy

| Key | Text | Notes |
|---|---|---|
| `hier.titulo` | Hierarquia | tooltip of the icon in the activity bar |
| `hier.secao.objetos` | Objetos | Brasa 2: list section header (does not repeat "Hierarquia") |
| `hier.add.dica` | Adicionar objeto | + button in the header |
| `hier.buscar` | Buscar objeto | |
| `hier.sem_resultado` | Nenhum objeto com "{busca}" | |
| `hier.molde` | molde | tag on the row |
| `hier.menu.duplicar` | Duplicar | shortcut ⌘D on the right (no manual spaces) |
| `hier.menu.renomear` | Renomear | F2 |
| `hier.menu.excluir` | Excluir | ⌫ |
| `hier.menu.virar_molde` | Transformar em molde | |
| `hier.menu.desfazer_molde` | Usar como objeto normal | |
| `hier.menu.ocultar` | Ocultar no editor | phase 2 |
| `hier.menu.copiar_nome` | Copiar nome | to use in scripts |
| `hier.menu.adicionar_filho` | Adicionar dentro | |
| `hier.soltar_raiz` | Solte aqui para tirar do grupo | while dragging |
| `hier.scripts` | Scripts | current list; goes away when Files exists |
| `hier.menu.criar_molde` | Criar molde | U1: saves prefabs/<name>.prefab.json; the object becomes a copy |
| `hier.menu.abrir_molde` | Abrir molde | U1: template mode (next part) |
| `hier.menu.desligar_molde` | Desligar do molde | U1: becomes a normal object; one undo step |
| `hier.so_nesta_copia` | Só nesta cópia | U1: tooltip of the + after an object added inside a copy |
| `hier.molde_sumiu` | O arquivo do molde sumiu. Esta cópia continua como está. | U1: tooltip of the broken-link icon |
| `molde.titulo` | Molde | U1 template bar in the Inspector (DESIGN_UNITY_PARITY §1.5) |
| `molde.criado` | Molde {nome} criado. Este objeto agora é uma cópia. |  |
| `molde.aplicado` | Molde {nome} atualizado. As cópias que não mudaram esse campo seguem junto. | after Apply; Undo brings the file back |
| `molde.mostrar_arquivo` | Mostrar arquivo |  |
| `molde.desligar` | Desligar do molde |  |
| `molde.mudancas_um` | 1 mudança nesta cópia |  |
| `molde.mudancas_varios` | {n} mudanças nesta cópia |  |
| `molde.reverter_tudo` | Reverter tudo |  |
| `molde.reverter` | Reverter |  |
| `molde.aplicar` | Aplicar no molde | secondary button: the screen's primary stays Play |
| `molde.aplicar_em` | Aplicar em {nome} | nested copy: one item per template, innermost first |
| `molde.campo_diferente` | Diferente do molde (era {valor}) | tooltip on a changed field |
| `molde.reverter_campo` | Reverter para o molde ({valor}) | right click on a changed field |
| `molde.so_nesta_copia` | só nesta cópia | chip on a component added only in this copy |
| `molde.componente_tirado` | {componente}: removido nesta cópia | row at the end of the Inspector, with Revert |
| `molde.sumiu_barra` | O arquivo do molde {nome} sumiu. Esta cópia continua como está. |  |
| `hier.secao_molde` | Molde | Hierarchy header in template mode |
| `molde.abrir` | Abrir | template bar: opens template mode |
| `molde.editando` | Editando o molde {nome} | template mode bar on the Scene tab |
| `molde.editando_dica` |  · as mudanças vão para todas as cópias | after the name, muted |
| `molde.voltar` | Voltar para a cena | also Esc |
| `molde.nome_do_molde` | O nome vem do molde. Renomeie no molde, ou renomeie a cópia {copia}. | tooltip on the read-only name of a part of a copy |
| `molde.copia_de_molde` | Cópia de um molde | Hierarchy + menu: one item per template file |
| `molde.nenhum_molde` | Nenhum molde ainda. Crie um com o botão direito num objeto. |  |
| `molde.solte_para_criar` | Solte para criar o molde {nome} | Files panel while dragging a Hierarchy row |

## 8. Inspector

| Key | Text | Notes |
|---|---|---|
| `insp.titulo` | Inspetor | |
| `insp.pare_para_editar` | Pare o jogo para editar | obsolete with edit while playing; do not use |
| `insp.secao.transformacao` | Transformação | Brasa 2: section header (the component puts it in uppercase) |
| `insp.cena.titulo` | Cena | |
| `insp.cena.dica` | Selecione um objeto para ver os detalhes dele. | |
| `insp.nome` | Nome | |
| `insp.nome.dica` | Os scripts usam este nome para achar o objeto. | |
| `insp.molde` | Molde | |
| `insp.molde.dica` | Não aparece no jogo. Scripts criam cópias com create("{nome}", x, y, z). | |
| `insp.posicao` | Posição | |
| `insp.rotacao` | Rotação | |
| `insp.escala` | Escala | |
| `insp.etiquetas` | Etiquetas | |
| `insp.etiquetas.placeholder` | moeda, inimigo | today "coin, enemy" |
| `insp.etiquetas.dica` | Separe por vírgula. Os scripts acham grupos com find_tag. | |
| `insp.add_componente` | Adicionar componente | today "+ Componente" |
| `insp.add_componente.buscar` | Buscar componente | |
| `insp.componente.remover` | Remover componente | |
| `insp.componente.restaurar` | Restaurar padrão | |
| `insp.componente.copiar` | Copiar valores | |
| `insp.componente.colar` | Colar valores | |
| `insp.nenhum_arquivo` | Nenhum arquivo deste tipo no projeto | |
| `insp.nenhum_objeto` | Nenhum objeto | empty list when choosing an object |
| `insp.buscar_arquivo` | Buscar arquivo | inside the file list |
| `insp.sem_resultado` | Nada com esse nome | list search with no result |
| `insp.rodas_dica` | Coloque as rodas dentro do carro na Hierarquia | empty wheel list |
| `insp.importar` | Importar arquivo… | phase 2 if it depends on Files |
| `insp.param.titulo` | Parâmetros | |
| `insp.param.novo` | Nome do parâmetro | placeholder; today "novo parâmetro" |
| `insp.param.add_numero` | Adicionar número | today "+ número" |
| `insp.param.add_texto` | Adicionar texto | |
| `insp.param.add_sim_nao` | Adicionar sim/não | |
| `insp.param.remover` | Remover parâmetro | |
| `insp.param.lista_so_ia` | Listas só podem ser editadas pela IA ou no arquivo. | |

## 9. Components, fields and options

Review of the names in `inspector.rs`. The "Old label" column only when it changes.

### 9.1 Components (`comp.<chave>`)

| Key | Text | Old label / where |
|---|---|---|
| `comp.mesh` | Forma 3D | |
| `comp.model` | Modelo 3D | |
| `comp.sprite` | Imagem 2D | |
| `comp.light` | Luz | |
| `comp.camera` | Câmera | |
| `comp.rigidbody` | Corpo físico | |
| `comp.collider` | Colisão | "Colisor" |
| `comp.script` | Script | |
| `comp.audio` | Som | |
| `comp.particles` | Partículas | |
| `comp.trail` | Rastro | |
| `comp.text` | Texto na tela | |
| `comp.button` | Botão na tela | "Botão de toque" |
| `comp.joystick` | Joystick | |
| `comp.bar` | Barra | |
| `comp.vehicle` | Carro | |
| `comp.joint` | Junta | |

### 9.2 Fields (`campo.<chave>`)

| Key | Text | Old label / where |
|---|---|---|
| `campo.shape` | Forma | |
| `campo.size` | Tamanho | |
| `campo.color` | Cor | |
| `campo.metallic` | Metálico | |
| `campo.roughness` | Aspereza | |
| `campo.emissive` | Brilho próprio | |
| `campo.texture` | Textura | |
| `campo.texture_tile` | Repetir a cada | Shape 3D; meters per texture repeat (tiled floor); 0 = stretch the whole image over the object |
| `campo.divisions` | Divisões | Shape 3D, plane only: pieces on each side, for a shader that moves the surface (waves, flag); empty = 1 |
| `campo.path` | Arquivo | |
| `campo.animation` | Animação | |
| `campo.image` | Imagem | |
| `campo.width` | Largura | |
| `campo.height` | Altura | |
| `campo.kind` | Tipo | |
| `campo.intensity` | Intensidade | |
| `campo.range` | Alcance | |
| `campo.angle` | Abertura | |
| `campo.shadows` | Sombras | |
| `campo.fov` | Campo de visão | |
| `campo.orthographic` | Visão 2D | 2D height; was "Visão 2D (altura)" (did not fit in 96 px) |
| `campo.follow` | Seguir | |
| `campo.follow_speed` | Rapidez | Speed; was "Rapidez ao seguir" (did not fit in 96 px) |
| `campo.mass` | Massa | |
| `campo.gravity_scale` | Gravidade | |
| `campo.linear_damping` | Freio ao andar | "Freio linear" |
| `campo.angular_damping` | Freio ao girar | "Freio de giro" |
| `campo.lock_rotation` | Não girar | "Travar giro" |
| `campo.lock_2d` | Só em 2D | "Travar em 2D" |
| `campo.sensor` | Só detectar | |
| `campo.friction` | Atrito | |
| `campo.bounce` | Quique | |
| `campo.params` | Parâmetros | |
| `campo.volume` | Volume | |
| `campo.looped` | Repetir | |
| `campo.pitch` | Tom | Sound: 1 = the file's own pitch, 2 = one octave up |
| `campo.channel` | Canal | Sound: effects, music, voice or a name from the game |
| `campo.near_som` | Cheio até | Sound, field `near`, in meters |
| `campo.far_som` | Alcance | Sound, field `far`, in meters; 0 = same everywhere |
| `campo.falloff` | Queda | Sound: distance curve |
| `campo.far_muffle` | Abafa longe | Sound: 0 = none, 1 = very muffled |
| `campo.fade_in_som` | Sobe em | Sound, field `fade_in`, in seconds |
| `campo.bpm` | Batidas/min | Sound |
| `campo.rate` | Por segundo | Per second; was "Partículas por segundo" (did not fit in 96 px) |
| `campo.lifetime` | Duração | |
| `campo.speed` | Velocidade | |
| `campo.spread` | Abertura | |
| `campo.direction` | Direção | |
| `campo.gravity` | Gravidade | |
| `campo.size_end` | Tamanho final | |
| `campo.text` | Texto | |
| `campo.anchor` | Canto da tela | "Posição" |
| `campo.offset` | Deslocamento | |
| `campo.action` | Nome da ação | "Ação" |
| `campo.label` | Texto do botão | "Rótulo" |
| `campo.key` | Tecla | "Céu" |
| `campo.value` | Valor | |
| `campo.sky_color` | Cor do céu | Key; was "Tecla no computador" (did not fit in 96 px) |
| `campo.ambient_color` | Luz ambiente | Ambient light; was "Cor da luz ambiente" (did not fit in 96 px) |
| `campo.ambient_brightness` | Força ambiente | Ambient strength; was "Força da luz ambiente" (did not fit in 96 px) |
| `campo.fog_end` | Névoa até | |
| `campo.bloom` | Brilho (bloom) | Glow (bloom); was "Brilho extra (bloom)" (did not fit in 96 px) |
| `campo.gravity_cena` | Gravidade | settings.gravity; was "Gravidade da cena" (did not fit in 96 px) |
| `campo.wheels` | Rodas | Car |
| `campo.object` | Objeto da roda | Car; today "Objeto" |
| `campo.steer` | Volante | Car, per wheel; was "Vira com o volante" (did not fit in 96 px) |
| `campo.drive` | Recebe o motor | Car, per wheel |
| `campo.wheel_radius` | Raio da roda | Car |
| `campo.engine_force` | Força do motor | Car |
| `campo.brake_force` | Força do freio | Car |
| `campo.max_speed` | Vel. máxima | Car; was "Velocidade máxima" (did not fit in 96 px) |
| `campo.max_steer` | Giro máximo | Car; today "Giro do volante"; was "Ângulo do volante" (did not fit in 96 px) |
| `campo.grip` | Aderência | Car |
| `campo.suspension_travel` | Curso da mola | Car; was "Curso da suspensão" (did not fit in 96 px) |
| `campo.suspension_hz` | Dureza da mola | Car; was "Dureza da suspensão" (did not fit in 96 px) |
| `campo.suspension_damping` | Amortecimento | Car |
| `campo.slide_grip` | Ader. ao deslizar | Vehicle: share of grip left while sliding; 1 = the same |
| `campo.stability` | Estabilidade | Vehicle: degrees of tilt before it rights itself; 0 = off |
| `campo.balance` | Equilíbrio | 2-wheel vehicle: maximum lean in curves; 0 = off |
| `campo.gears` | Marchas | Vehicle: up to what share of the speed each one applies |
| `campo.rpm` | Giro do motor | Vehicle: at rest and at the limit, per minute |
| `campo.engine_curve` | Curva do motor | Vehicle: points of turning and force, from 0 to 1 |
| `campo.camber` | Cambagem | Car, per wheel, in degrees; negative = top leans in |
| `campo.steer_angle` | Giro da roda | Car, per wheel, in degrees; empty = the vehicle's value, negative = opposite side |
| `campo.wheel_offset` | Afastamento | Car, per wheel, in meters |
| `comp.model_part` | Parte do modelo | a part of another object's 3D model (door, lid) that becomes an object |
| `campo.of` | Do objeto | Model part: the object that has the 3D model |
| `campo.part` | Peça | Model part: name of the part in the 3D file |
| `campo.to` | Preso em | Joint |
| `campo.anchor_junta` | Ponto preso | Joint, field `anchor`. Today it shows "Canto da tela" (bug: same name as the UI field); was "Ponto de encaixe" (did not fit in 96 px) |
| `campo.to_anchor` | Ponto no outro | Joint; today "Ponto no outro"; was "Encaixe no outro objeto" (did not fit in 96 px) |
| `campo.axis` | Eixo | Joint |
| `campo.min` | Limite mínimo | Joint; on the Cinema camera, one corner of the box the camera stays inside |
| `campo.max` | Limite máximo | Joint; on the Cinema camera, the other corner |
| `campo.length` | Comprimento | Joint |
| `campo.motor_speed` | Vel. do motor | Joint; was "Velocidade do motor" (did not fit in 96 px) |
| `campo.motor_force` | Força do motor | Joint |
| `campo.spring_hz` | Dureza da mola | Joint |
| `campo.spring_damping` | Amortecimento | Joint |
| `campo.break_force` | Resistência | Joint; today "Quebra com força"; was "Força para quebrar" (did not fit in 96 px) |
| `campo.collide` | Batem entre si | Joint |
| `campo.width_end` | Largura final | Trail |
| `campo.flat` | No chão | Trail; tire mark; was "Deitado no chão" |
| `campo.on` | Começa ligado | Trail |
| `campo.fit` | Usar o modelo | Collision, only with a 3D model; was "Seguir o modelo" |

Field tooltips come from the schema descriptions in `forja_core` (today without accents). See risk R2.

### 9.3 Options (`opcao.<valor>`)

| Key | Text | Old label / where |
|---|---|---|
| `opcao.box` | Caixa | |
| `opcao.sphere` | Esfera | |
| `opcao.capsule` | Cápsula | |
| `opcao.cylinder` | Cilindro | |
| `opcao.cone` | Cone | |
| `opcao.plane` | Plano | |
| `opcao.torus` | Anel | |
| `opcao.fixed` | Colado | Joint |
| `opcao.hinge` | Dobradiça | Joint |
| `opcao.ball` | Engate de bola | Joint |
| `opcao.slider` | Trilho | Joint |
| `opcao.rope` | Corda | Joint |
| `opcao.spring` | Mola | Joint |
| `opcao.hull` | Contorno simples | Collision > "Usar o modelo" |
| `opcao.exact` | Cada detalhe | Collision > "Usar o modelo"; only for objects that do not move |
| `opcao.directional` | Sol | |
| `opcao.point` | Lâmpada | |
| `opcao.spot` | Holofote | |
| `opcao.dynamic` | Cai e colide | "Dinâmico" |
| `opcao.static` | Parado | |
| `opcao.kinematic` | Movido por script | "Guiado por script" |
| `opcao.top_left` | Cima, esquerda | "Cima esq." |
| `opcao.top` | Cima | |
| `opcao.top_right` | Cima, direita | "Cima dir." |
| `opcao.left` | Esquerda | |
| `opcao.center` | Centro | |
| `opcao.right` | Direita | |
| `opcao.bottom_left` | Baixo, esquerda | "Baixo esq." |
| `opcao.bottom` | Baixo | |
| `opcao.bottom_right` | Baixo, direita | "Baixo dir." |
| `opcao.portrait` | Em pé | project |
| `opcao.do_objeto` | Do objeto | Collision > Shape and Size: uses the object's own shape and size; replaces the "usar próprio" switch (UI_AUDIT 8) |
| `opcao.landscape` | Deitado | project |

## 10. Code and Files

| Key | Text | Notes |
|---|---|---|
| `codigo.salvar` | Salvar | tooltip "(⌘S)" |
| `codigo.erro_linha` | Linha {l}, coluna {c}: {mensagem} | banner at the top |
| `codigo.novo_script` | Novo script… | |
| `codigo.novo_script.titulo` | Nome do script | dialog; suggests `{objeto}.rhai` |
| `codigo.novo_script.modelo` | // Roda uma vez quando o objeto aparece.\nfn on_start() {\n}\n\n// Roda a cada quadro. dt = segundos desde o último quadro.\nfn on_update(dt) {\n}\n | content of the new file |
| `codigo.buscar` | Buscar | |
| `codigo.substituir` | Substituir | |
| `codigo.substituir_tudo` | Substituir tudo | |
| `codigo.ir_para_linha` | Ir para a linha… | |
| `codigo.resultados` | {i} de {n} | |
| `codigo.conflito` | A IA mudou este script enquanto você editava. | bar |
| `codigo.conflito.usar_ia` | Usar a versão da IA | |
| `codigo.conflito.manter` | Manter a minha | |
| `arquivos.titulo` | Arquivos | |
| `arquivos.novo_script` | Novo script… | |
| `arquivos.nova_cena` | Nova cena… | |
| `arquivos.mostrar_finder` | Mostrar no Finder | |
| `arquivos.excluir` | Mover para a lixeira | |
| `arquivos.excluido` | {arquivo} movido para a lixeira | toast with an Undo action |
| `arquivos.vazio` | Nenhum arquivo ainda. Crie um script ou peça para a IA. | |

## 11. AI panel

| Key | Text | Notes |
|---|---|---|
| `ia.titulo` | IA | |
| `ia.conectar.titulo` | Conecte sua IA | today the "Conectar IA" window |
| `ia.conectar.texto` | Copie o comando, cole no terminal e depois peça o que quiser. O que a IA mudar aparece aqui na hora, e ⌘Z desfaz. | |
| `ia.conectar.passo1` | 1. Escolha a sua IA | |
| `ia.conectar.passo2` | 2. Copie o comando | |
| `ia.conectar.passo3` | 3. Cole no terminal e aperte Enter | |
| `ia.conectar.passo4` | 4. Peça algo para a IA. Este painel muda sozinho quando ela se conectar. | |
| `ia.claude_code` | Claude Code | product name |
| `ia.codex` | Codex | product name |
| `ia.copiar_comando` | Copiar comando | |
| `ia.aguardando` | Esperando a primeira mensagem da IA… | |
| `ia.conectada` | Conectada. Última atividade {quando}. | |
| `ia.linha_do_tempo` | O que a IA mudou | |
| `ia.linha_do_tempo.vazia` | Nada ainda. Peça algo para a IA e acompanhe aqui. | |
| `ia.mudanca.criou` | criou {nomes} | |
| `ia.mudanca.mudou` | mudou {nomes} | |
| `ia.mudanca.removeu_um` | removeu 1 objeto | |
| `ia.mudanca.removeu_varios` | removeu {n} objetos | |
| `ia.mudanca.e_mais` | {lista} e mais {n} | |
| `ia.mudanca.configuracoes` | mudou as configurações da cena | |
| `ia.mudanca.arquivo_criado` | criou {arquivo} | today "{f} foi criado" |
| `ia.mudanca.arquivo_mudou` | mudou {arquivo} | today "{f} mudou" |
| `ia.ver` | Ver | |
| `ia.desfazer` | Desfazer | |
| `ia.desfazer.pergunta_um` | Desfazer esta mudança e a que veio depois? | confirmation dialog (`ds::dialogo`), when there is 1 later change |
| `ia.desfazer.pergunta_varios` | Desfazer esta mudança e as {n} que vieram depois? | |
| `ia.desfazer.feito_um` | Mudança da IA desfeita | Console |
| `ia.desfazer.feito_varios` | {n} mudanças da IA desfeitas | |
| `ia.desfazer.parcial_um` | 1 mudança desfeita. O resto parou porque {erro} | warning in the Console |
| `ia.desfazer.parcial_varios` | {n} mudanças desfeitas. O resto parou porque {erro} | |
| `ia.desfazer.falhou` | Não deu para desfazer: {erro} | when nothing was undone |
| `ia.sugestoes.titulo` | Ideias para pedir | |
| `ia.sugestoes.1` | Crie uma fase com 10 moedas e um personagem que pula. | |
| `ia.sugestoes.2` | Adicione um placar no topo e uma tela de vitória. | |
| `ia.sugestoes.3` | Deixe o jogo mais bonito: cores, luz e partículas ao pegar moeda. | |
| `ia.sugestoes.4` | Jogue a fase com um bot e me diga se dá para vencer. | |
| `ia.pedir_para_ia` | Pedir para a IA | shortcut to the panel |

## 12. Command palette and shortcuts

| Key | Text | Notes |
|---|---|---|
| `paleta.placeholder` | Buscar comando, objeto, arquivo ou cena | |
| `paleta.dica` | > comandos   @ objetos   # arquivos | |
| `paleta.vazio` | Nada encontrado para "{busca}" | |
| `paleta.grupo.recentes` | Recentes | |
| `paleta.grupo.comandos` | Comandos | |
| `paleta.grupo.objetos` | Objetos | |
| `paleta.grupo.arquivos` | Arquivos | |
| `paleta.grupo.cenas` | Cenas | |
| `paleta.indisponivel.sem_selecao` | Selecione um objeto primeiro | reason a command is disabled |
| `paleta.indisponivel.jogando` | Pare o jogo primeiro | |
| `atalhos.titulo` | Atalhos | ⌘⇧/ |

### 12.1 Commands (`cmd.*`), one for each action

| Key | Text | Shortcut |
|---|---|---|
| `cmd.paleta` | Abrir paleta de comandos | ⌘K |
| `cmd.jogar` | Jogar ou parar | ⌘P |
| `cmd.pausar` | Pausar ou continuar | ⌘⇧P |
| `cmd.salvar` | Salvar | ⌘S |
| `cmd.desfazer` | Desfazer | ⌘Z |
| `cmd.refazer` | Refazer | ⇧⌘Z |
| `cmd.duplicar` | Duplicar objeto | ⌘D |
| `cmd.excluir` | Excluir objeto | ⌫ |
| `cmd.renomear` | Renomear objeto | F2 |
| `cmd.focar` | Focar na seleção | F |
| `cmd.mover` | Ferramenta Mover | W |
| `cmd.girar` | Ferramenta Girar | E |
| `cmd.escala` | Ferramenta Escala | R |
| `cmd.lateral` | Mostrar ou ocultar barra lateral | ⌘B |
| `cmd.inferior` | Mostrar ou ocultar painel inferior | ⌘J |
| `cmd.ia` | Mostrar ou ocultar painel da IA | ⌘L |
| `cmd.fechar_aba` | Fechar aba | ⌘W |
| `cmd.proxima_aba` | Próxima aba | ⌃Tab |
| `cmd.buscar` | Buscar | ⌘F (in code: in the file; elsewhere: search in the active panel) |
| `cmd.substituir` | Substituir no arquivo | ⌥⌘F |
| `cmd.prefs` | Abrir preferências | ⌘, |
| `cmd.atalhos` | Ver atalhos | ⌘⇧/ (ABNT2: ⌘?) |
| `cmd.adicionar.{modelo}` | Adicionar {modelo do §5.1} | |
| `cmd.add_componente` | Adicionar componente | |
| `cmd.nova_cena` | Nova cena | |
| `cmd.trocar_cena` | Trocar de cena | |
| `cmd.novo_script` | Novo script | |
| `cmd.abrir_projeto` | Abrir projeto | ⌘O |
| `cmd.tela_inicial` | Voltar à tela inicial | |
| `cmd.config_projeto` | Configurações do projeto | |
| `cmd.gerar_android` | Gerar app Android | |
| `cmd.gerar_ios` | Gerar app iPhone (simulador) | |
| `cmd.ver_problemas` | Ver problemas | |
| `cmd.limpar_console` | Limpar console | |
| `cmd.conectar_ia` | Conectar IA | |

## 13. Build and Project settings

| Key | Text | Notes |
|---|---|---|
| `build.titulo` | Gerar app | bottom panel tab; glossary: do not use "build" on screen. Same name as the top bar button on purpose: the button opens this tab |
| `build.gerando` | Gerando {alvo}… | |
| `build.primeira_vez` | A primeira vez leva alguns minutos. | |
| `build.etapa.conferir` | Conferindo o projeto | |
| `build.etapa.compilar` | Compilando o motor | |
| `build.etapa.montar` | Montando o app | |
| `build.pronto` | {alvo} pronto | toast and panel |
| `build.cancelar` | Cancelar | |
| `build.cancelado` | Geração cancelada | |
| `build.falhou` | Não deu para gerar o {alvo}. | followed by the cause |
| `build.conserto` | Como resolver: {conserto} | |
| `build.bloqueado_problemas` | Corrija {n} problemas na cena antes de gerar o app. | |
| `build.instalar` | Instalar no {aparelho} | phase 2 |
| `build.alvo.android` | APK de Android | |
| `build.alvo.ios` | app de iPhone | |
| `build.alvo.mac` | app de Mac | U10; name pending Lara's review |
| `build.alvo.windows` | jogo para Windows | U10; folder and .zip |
| `build.alvo.linux` | jogo para Linux | U10; folder and .tar.gz |
| `build.alvo.web` | jogo para a Web | U10; a folder with the page |
| `build.gerar` | Gerar | main button of the panel |
| `build.resultado` | {alvo}, {tamanho} em {tempo} | result row |
| `build.tamanho` | {n} MB | one decimal digit with a comma: "84,0 MB" |
| `build.tempo_seg` | {s} s | |
| `build.tempo_min` | {m} min {s} s | seconds with 2 digits |
| `build.chip.pronto` | Pronto | result tag |
| `build.chip.falhou` | Falhou | result tag |
| `build.parou_na_etapa` | {alvo}: parou em "{etapa}" | |
| `build.etapa_nome.validate` | Conferir o projeto | name of the step that failed |
| `build.etapa_nome.environment` | Ferramentas do computador | |
| `build.etapa_nome.package` | Montar o pacote | |
| `build.etapa_nome.compile` | Compilar | |
| `build.etapa_nome.gradle` | Preparar o Android (Gradle) | |
| `build.etapa_nome.sign` | Assinar | |
| `build.problemas_antes_um` | 1 problema para resolver antes | today "problema(s)" |
| `build.problemas_antes_varios` | {n} problemas para resolver antes | |
| `build.erro_desconhecido` | A geração parou sem explicar o motivo. Abra o registro para ver os detalhes. | today "erro desconhecido" |
| `build.erro_cli_nao_abriu` | Não deu para abrir a ferramenta de geração ({caminho}). Reinstale o Forja. | today "nao deu para abrir a CLI" |
| `build.erro_cli_sem_resposta` | A geração terminou sem resposta. Abra o registro para ver os detalhes. | today "a CLI terminou sem resposta" |
| `build.registro_vazio` | O registro da geração aparece aqui. | today "O log do build aparece aqui." |
| `build.abrir_registro` | Abrir registro | today "Abrir log" |
| `build.abrir_pasta` | Mostrar no Finder | today "Abrir pasta"; reveals the generated file |
| `build.copiar_instalar` | Copiar comando de instalação | tooltip shows the command |
| `build.abrir_jogo` | Abrir o jogo | Mac result: runs the generated app |
| `build.ambiente.titulo` | Preparar o computador | |
| `build.ambiente.ok` | Pronto | |
| `build.ambiente.falta` | Falta instalar | |
| `build.ambiente.checando` | Conferindo… | |
| `build.ambiente.conferir_de_novo` | Conferir de novo | |
| `build.ambiente.conferir.dica` | Confere o Android SDK, o NDK, o Java, o Xcode e o Rust. | |
| `build.ambiente.opcional` | opcional | tag next to the item |
| `build.ambiente.rust` | Rust | |
| `build.ambiente.alvo_android` | Suporte a Android no Rust | |
| `build.ambiente.sdk` | Android SDK | |
| `build.ambiente.ndk` | Android NDK | |
| `build.ambiente.java` | Java | |
| `build.ambiente.xcode` | Xcode | |
| `proj.titulo` | Configurações do projeto | |
| `proj.nome` | Nome do jogo | |
| `proj.id_pacote` | Id do pacote | |
| `proj.id_pacote.dica` | Identifica o jogo nas lojas. Ex.: com.estudio.jogo | |
| `proj.versao` | Versão | |
| `proj.orientacao` | Orientação da tela | |
| `proj.cena_inicial` | Cena inicial | |
| `proj.icone` | Ícone do app | Project settings |
| `proj.icone.dica` | PNG quadrado, 1024 × 1024, sem transparência | next to the empty icon; the App Store rejects a transparent icon (BUILD_PIPELINE §5) |
| `proj.nav.grupo_projeto` | Projeto | group in the left navigation (large Settings window) |
| `proj.nav.grupo_lojas` | Lojas | |
| `proj.nav.grupo_servicos` | Serviços | |
| `proj.nav.geral` | Geral | name, id, version, icon, orientation, start scene |
| `proj.nav.android` | Android | |
| `proj.nav.iphone` | iPhone | |
| `proj.nav.assinatura` | Assinatura | |
| `proj.nav.firebase` | Firebase | Analytics, crashes and remote values |
| `proj.nav.anuncios` | Anúncios | |
| `proj.nav.compras` | Compras | |
| `proj.nav.notificacoes` | Notificações | |
| `proj.nav.login` | Login | |
| `proj.android.versao_minima` | Versão mínima do Android | `android.min_sdk` |
| `proj.android.versao_minima.dica` | Celulares com Android mais antigo não conseguem instalar o jogo. 26 = Android 8. | |
| `proj.android.tela_ligada` | Manter a tela ligada | `android.keep_screen_on` |
| `proj.android.tela_ligada.dica` | A tela não apaga sozinha enquanto o jogo está aberto. | |
| `proj.ios.versao_minima` | Versão mínima do iOS | `ios.min_ios` |
| `proj.ios.versao_minima.dica` | iPhones com iOS mais antigo não conseguem instalar o jogo. | |
| `proj.ios.aparelhos` | Aparelhos | `ios.devices` |
| `proj.ios.esconder_barra` | Esconder a barra de status | `ios.status_bar_hidden`; clock and battery hide during the game |
| `opcao.iphone` | iPhone | |
| `opcao.ipad` | iPad | |

## 14. Problems (human text per `forja_core::validate` code)

The editor shows `problema.<code>` and, below it, `conserto.<code>`, by the problem's `code` key. The AI still receives the original message. Variable: `{objeto}` = the object with the problem (the engine does not store the target's or wheel's name separately; when you need it, also show the original message).

### 14.1 What happened

| Key | Text |
|---|---|
| `problema.duplicate_id` | Há dois objetos com o nome "{objeto}". |
| `problema.missing_parent` | "{objeto}" está dentro de um objeto que não existe mais. |
| `problema.parent_cycle` | "{objeto}" está dentro dele mesmo. |
| `problema.bad_path` | O arquivo de "{objeto}" está fora da pasta do jogo. |
| `problema.missing_file` | "{objeto}" usa um arquivo que não existe. |
| `problema.script_syntax` | O script de "{objeto}" tem um erro. |
| `problema.bad_color` | Cor inválida em "{objeto}". |
| `problema.bad_scale` | A escala de "{objeto}" precisa ser maior que zero. |
| `problema.bad_size` | O tamanho de "{objeto}" precisa ser maior que zero. |
| `problema.collider_without_shape` | A colisão de "{objeto}" não tem forma. |
| `problema.bad_mass` | A massa de "{objeto}" precisa ser maior que zero. |
| `problema.body_without_collider` | "{objeto}" tem corpo físico sem colisão e vai atravessar tudo. |
| `problema.nested_body` | "{objeto}" cai e colide, mas está dentro de outro objeto. |
| `problema.missing_target` | {objeto} segue ou olha para um objeto que não existe. | camera, Cinema camera (Follow, Look at), Camera rail and Pathfinder |
| `problema.no_camera` | A cena não tem câmera. |
| `problema.many_cameras` | Há mais de uma câmera; só a primeira aparece. |
| `problema.no_light` | A cena não tem luz e vai ficar escura. |
| `problema.mobile_shadows` | {n} luzes com sombra deixam o jogo lento no celular. |
| `problema.joint_body` | "{objeto}" tem junta, mas não tem corpo físico. |
| `problema.joint_self` | A junta de "{objeto}" está presa nele mesmo. |
| `problema.missing_joint_target` | A junta de "{objeto}" está presa num objeto que não existe. |
| `problema.joint_target_body` | A junta de "{objeto}" está presa num objeto sem corpo físico. |
| `problema.joint_static` | Nenhum dos dois lados da junta de "{objeto}" se mexe. |
| `problema.joint_axis` | O eixo da junta de "{objeto}" está zerado. |
| `problema.joint_limits` | Na junta de "{objeto}", o limite mínimo é maior que o máximo. |
| `problema.joint_value` | Há um valor inválido na junta de "{objeto}". |
| `problema.vehicle_body` | O carro "{objeto}" precisa de corpo físico e colisão. |
| `problema.vehicle_wheels` | O carro "{objeto}" tem menos de 2 rodas. |
| `problema.vehicle_no_drive` | Nenhuma roda do carro "{objeto}" recebe o motor. |
| `problema.vehicle_value` | Há um valor inválido no carro "{objeto}". |
| `problema.missing_wheel` | Uma das rodas do carro "{objeto}" não existe. |
| `problema.wheel_parent` | Uma das rodas não está dentro do carro "{objeto}". |
| `problema.fit_without_model` | "{objeto}" está com Usar o modelo ligado, mas não tem Modelo 3D. |
| `problema.exact_dynamic` | A colisão "Cada detalhe" não funciona em "{objeto}", que cai e colide. |
| `problema.trail_value` | Há um valor inválido no rastro de "{objeto}". |
| `problema.wheel_collider` | A roda "{objeto}" tem colisão e atrapalha a suspensão. |
| `problema.desconhecido` | {mensagem original} |

### 14.2 How to fix it

| Key | Text |
|---|---|
| `conserto.duplicate_id` | Renomeie um deles. |
| `conserto.missing_parent` | Arraste-o para outro lugar na Hierarquia. |
| `conserto.parent_cycle` | Arraste-o para fora do grupo na Hierarquia. |
| `conserto.bad_path` | Escolha um arquivo de dentro do projeto. |
| `conserto.missing_file` | Escolha outro arquivo no Inspetor. |
| `conserto.script_syntax` | Abra o script na linha indicada. |
| `conserto.bad_color` | Escolha a cor no seletor. |
| `conserto.bad_scale` | Use números positivos. |
| `conserto.bad_size` | Use números positivos. |
| `conserto.collider_without_shape` | Escolha a forma na Colisão ou adicione uma Forma 3D. |
| `conserto.bad_mass` | Use um número positivo. |
| `conserto.body_without_collider` | Adicione o componente Colisão. |
| `conserto.nested_body` | Tire-o do grupo na Hierarquia. |
| `conserto.missing_target` | Escolha outro objeto em Seguir ou Olhar para. |
| `conserto.no_camera` | Adicione uma Câmera. |
| `conserto.many_cameras` | Deixe só uma câmera ou transforme as outras em molde. |
| `conserto.no_light` | Adicione um Sol. |
| `conserto.mobile_shadows` | Deixe sombra só no Sol. |
| `conserto.joint_body` | Adicione o componente Corpo físico. |
| `conserto.joint_self` | Escolha outro objeto em Preso em. |
| `conserto.missing_joint_target` | Escolha outro objeto em Preso em, ou deixe vazio para prender no mundo. |
| `conserto.joint_target_body` | Adicione Corpo físico no outro objeto (Parado, se ele não se mexe). |
| `conserto.joint_static` | Deixe pelo menos um dos dois como Cai e colide. |
| `conserto.joint_axis` | Use 1 em X, Y ou Z. |
| `conserto.joint_limits` | Troque os dois valores. |
| `conserto.joint_value` | Use valores positivos em dureza, força do motor e resistência. |
| `conserto.vehicle_body` | Adicione Corpo físico (Cai e colide) e Colisão. |
| `conserto.vehicle_wheels` | Adicione as rodas em Rodas. |
| `conserto.vehicle_no_drive` | Marque Recebe o motor nas rodas de tração. |
| `conserto.vehicle_value` | Use valores positivos em raio da roda, velocidade máxima e dureza da mola. |
| `conserto.missing_wheel` | Crie a roda dentro do carro na Hierarquia. |
| `conserto.wheel_parent` | Arraste a roda para dentro do carro na Hierarquia. |
| `conserto.fit_without_model` | Desligue Usar o modelo ou adicione um Modelo 3D. |
| `conserto.exact_dynamic` | Use "Contorno simples" ou uma forma simples na Colisão. |
| `conserto.trail_value` | Use duração e largura maiores que zero, e largura final sem número negativo. |
| `conserto.wheel_collider` | Remova o componente Colisão da roda. |
| `conserto.desconhecido` | {conserto original} |

### 14.3 More codes (Fernanda, 2026-12-18, when the engine switched to English)

| Key | Text |
|---|---|
| `problema.audio_distance` | Em "{objeto}", o som some antes de começar a diminuir. |
| `conserto.audio_distance` | Deixe a distância em que o som toca cheio menor que a distância em que ele some. |
| `problema.audio_format` | O som de "{objeto}" não é .ogg nem .wav. |
| `conserto.audio_format` | Converta o som para .ogg (música) ou .wav. |
| `problema.audio_value` | Há um valor inválido no som de "{objeto}". |
| `conserto.audio_value` | Use tom, queda e batidas por minuto maiores que zero, abafado e eco de 0 a 1, Doppler de 0 a 5 e nada negativo. |
| `problema.camera_view_value` | Há um valor inválido na Câmera na tela de "{objeto}". |
| `conserto.camera_view_value` | Use tamanho maior que zero, quadros por segundo sem número negativo e resolução de 16 a 2048. |
| `problema.crowd_templates` | A Multidão de "{objeto}" não tem moldes. |
| `conserto.crowd_templates` | Escolha em Moldes os objetos a copiar, desligados na cena. |
| `problema.crowd_value` | Há um valor inválido na Multidão de "{objeto}". |
| `conserto.crowd_value` | Use Some depois de maior que Surge a partir, velocidade acima de zero (a mínima antes da máxima) e Quantidade até 2000. |
| `problema.light_sun_only` | Hora do dia e Aponta para só valem na luz Sol ("{objeto}"). |
| `conserto.light_sun_only` | Troque o tipo da luz para Sol ou limpe esses campos. |
| `problema.light_shafts_value` | Raios de luz está fora de 0 a 1. | Scene settings |
| `conserto.light_shafts_value` | Use de 0 a 1: 0 desliga, 0,3 é uma névoa leve e 1 um lugar cheio de poeira. | |
| `problema.light_shafts_no_sun` | Raios de luz não faz nada: a cena não tem um Sol com sombra. | Scene settings |
| `conserto.light_shafts_no_sun` | Ligue Sombras na luz do tipo Sol. | |
| `problema.part_and_model` | "{objeto}" é parte de um modelo e também tem Modelo 3D ou Forma 3D, que aparecem por cima. |
| `conserto.part_and_model` | Remova o Modelo 3D ou a Forma 3D. |
| `problema.part_no_model` | A Parte do modelo de "{objeto}" aponta para um objeto sem Modelo 3D. |
| `conserto.part_no_model` | Escolha o objeto que tem o Modelo 3D. |
| `problema.path_graph_empty` | A Rede caminhos de "{objeto}" precisa de pelo menos 2 pontos e 1 ligação. |
| `conserto.path_graph_empty` | Adicione pontos e ligue dois deles em Ligações. |
| `problema.path_graph_link` | Uma ligação da Rede caminhos de "{objeto}" usa um ponto que não existe. |
| `conserto.path_graph_link` | Ligue dois pontos diferentes da lista Pontos. |
| `problema.path_graph_loose` | Um ponto da Rede caminhos de "{objeto}" não está ligado a nenhum outro. |
| `conserto.path_graph_loose` | Ligue o ponto em Ligações ou tire-o da lista. |
| `problema.path_graph_value` | Há um valor inválido na Rede caminhos de "{objeto}". |
| `conserto.path_graph_value` | Use curva e espaço sem número negativo e velocidade maior que zero. |
| `problema.sprite_frames` | Uma animação da Imagem 2D de "{objeto}" usa quadros que a imagem não tem. |
| `conserto.sprite_frames` | Corrija o primeiro e o último quadro da animação. |
| `problema.sprite_value` | Há um valor inválido na Imagem 2D de "{objeto}". |
| `conserto.sprite_value` | Use colunas, linhas, largura e altura maiores que zero, e quadros por segundo sem número negativo. |
| `problema.style_color` | O estilo de "{objeto}" usa uma cor que o tema não tem. |
| `conserto.style_color` | Adicione a cor no tema ou corrija o nome. |
| `problema.style_file` | Um arquivo da pasta styles tem um erro. |
| `conserto.style_file` | Corrija o arquivo na pasta styles. |
| `problema.unknown_material` | "{objeto}" usa um material que não existe. |
| `conserto.unknown_material` | Escolha um material na galeria. |
| `problema.unknown_style` | "{objeto}" usa um estilo que não existe. |
| `conserto.unknown_style` | Escolha um estilo da pasta styles ou da biblioteca. |
| `problema.wheel_value` | Há um valor inválido na roda "{objeto}". |
| `conserto.wheel_value` | Use raio, largura e mola maiores que zero, e aderência e amortecimento sem número negativo. |
| `problema.lightmap_no_uv` | "{objeto}" não pode receber luz calculada e fica com luz em tempo real. |
| `conserto.lightmap_no_uv` | Use caixa, plano ou esfera, ou exporte o modelo com o segundo UV. |
| `problema.prefab_broken` | A cópia "{objeto}" não abre: o arquivo de molde sumiu ou está com erro. |
| `conserto.prefab_broken` | Conserte ou traga de volta o arquivo na pasta prefabs, ou apague a cópia. |
| `problema.model_file_missing` | O modelo de "{objeto}" precisa de um arquivo ao lado que não existe (uma textura) e aparece sem ele. |
| `conserto.model_file_missing` | Copie esse arquivo para junto do modelo, ou importe o modelo de novo para as texturas irem dentro do .glb. |
| `problema.wrong_arity` | O script de "{objeto}" chama uma função com o número errado de valores. |
| `conserto.wrong_arity` | Corrija a linha indicada. |
| `problema.unknown_function` | O script de "{objeto}" chama uma função que não existe. |
| `conserto.unknown_function` | Corrija o nome da função. |
| `conserto.shader_error` | Abra o shader e corrija a linha indicada. |
| `conserto.shader_param` | Use um parâmetro que o shader tem, com o tipo certo. |
| `conserto.shader_no_mesh` | Adicione um Modelo 3D ou uma Forma 3D, ou tire o Shader do projeto. |

## 15. Console, Problems, toasts, errors and dialogs

| Key | Text | Notes |
|---|---|---|
| `console.titulo` | Console | today "Atividade" |
| `console.limpar` | Limpar | |
| `console.filtro.tudo` | Tudo | |
| `console.filtro.avisos` | Avisos | |
| `console.filtro.erros` | Erros | |
| `problemas.titulo` | Problemas | count in a Badge, not in parentheses |
| `problemas.nenhum` | Nenhum problema nesta cena | empty state title (`ds::EmptyState`) |
| `problemas.vazio.texto` | Tudo certo para jogar e gerar o app. | second line of the empty state |
| `console.vazio.titulo` | Nada por aqui ainda | empty Console |
| `console.vazio.texto` | Mensagens do jogo, dos scripts e da IA aparecem aqui. | |
| `problemas.mostrar` | Mostrar | selects and focuses |
| `problemas.arquivo_linha` | {arquivo}, linha {linha} | problem in the game data (`data/*.json`) |
| `problemas.conserto` | Conserto: | before the suggestion |
| `problemas.abrir_dados` | Abrir o arquivo nesta linha | tooltip of a data problem row |
| `toast.projeto_aberto` | {nome} aberto | today "Projeto aberto: {nome}" |
| `toast.projeto_criado` | {nome} criado. Conecte sua IA para começar. | with the `ia.pedir_para_ia` action |
| `toast.salvo` | Salvo | |
| `toast.copiado` | Copiado | |
| `toast.corrija_antes_de_jogar` | Corrija {n} problemas antes de jogar. | |
| `toast.erro_no_script` | Erro em {arquivo}, linha {l} | "Abrir" action |
| `toast.ia_mudou_cena` | A IA {resumo} | e.g. "A IA criou moeda e mudou player" |
| `toast.ia_mudou_script` | A IA mudou {arquivo} | |
| `toast.excluido` | Excluído · Desfazer | DS 1.1 §5; with children: "{nome} e mais {n} excluídos · Desfazer" |
| `toast.excluido_varios` | {nome} e mais {n} excluídos · Desfazer | |
| `toast.renomeou` | "{antigo}" agora se chama "{novo}". | |
| `insp.renomear_nos_scripts` | Atualizar nos scripts | replaces the old name with the new one in the listed scripts |
| `toast.renomeou_scripts` | "{antigo}" agora se chama "{novo}". Usado em: {scripts}. | with the `insp.renomear_nos_scripts` action |
| `erro.pasta_sem_projeto` | Esta pasta não tem um jogo do Forja. Escolha a pasta que tem o arquivo forja.json. | |
| `erro.projeto_ja_existe` | Já existe um jogo nesta pasta. | |
| `erro.nome_repetido` | Já existe um objeto chamado "{nome}". Escolha outro nome. | today empty and repeated together |
| `erro.nome_vazio` | O nome não pode ficar vazio. | |
| `erro.nao_gravou` | Não deu para salvar {arquivo}. Confira se a pasta existe e se há espaço no disco. | |
| `erro.nao_leu` | Não deu para abrir {arquivo}. | |
| `erro.cena_com_erro_no_disco` | A cena no disco tem um erro e não foi carregada. Peça para a IA corrigir ou desfaça a última mudança. | today without accents |
| `erro.id_pacote_invalido` | Use letras minúsculas, números e pontos, como com.estudio.jogo. | |
| `dialogo.salvar_antes.titulo` | Salvar as mudanças em {arquivo}? | |
| `dialogo.salvar_antes.texto` | Se não salvar, as mudanças serão perdidas. | |
| `dialogo.desfazer_ate` | Desfazer esta mudança e as {n} que vieram depois? | |
| `dialogo.restaurar_prefs` | Voltar todas as preferências ao padrão? | |

## 16. Preferences

| Key | Text |
|---|---|
| `prefs.titulo` | Preferências |
| `prefs.buscar` | Buscar preferência |
| `prefs.geral` | Geral |
| `prefs.abrir_ultimo` | Abrir o último projeto ao iniciar |
| `prefs.idioma` | Idioma do editor | General; list `prefs.idioma.*`; English in `TEXTS_EN.md` |
| `prefs.idioma.dica` | Muda na hora. Texto que ainda não tem tradução aparece em português. | |
| `prefs.idioma.pt` | Português | always in its own language |
| `prefs.idioma.en` | English | always in its own language |
| `prefs.aparencia` | Aparência |
| `prefs.tamanho_interface` | Tamanho da interface |
| `prefs.reduzir_movimento` | Reduzir movimento |
| `prefs.codigo` | Editor de código |
| `prefs.fonte_codigo` | Tamanho da fonte do código |
| `prefs.salvar_ao_trocar` | Salvar ao trocar de aba |
| `prefs.cena` | Cena |
| `prefs.velocidade_camera` | Velocidade da câmera |
| `prefs.velocidade.lenta` | Lenta |
| `prefs.velocidade.media` | Média |
| `prefs.velocidade.rapida` | Rápida |
| `prefs.atalhos` | Atalhos |
| `prefs.restaurar` | Restaurar padrões |

## 18. Edit while playing and view on the phone (REAL_TIME)

Test mode on the Android emulator allowed by the user on 2026-12-17 (owner: Mateus). iPhone simulator and real device stay paused.

| Key | Text | Notes |
|---|---|---|
| `ao_vivo.primeira_vez` | Você pode editar com o jogo rodando. O que você e a IA mudarem fica salvo; o que o jogo mexer sozinho, não. | single tooltip |
| `ao_vivo.valor_vivo.dica` | Valor ao vivo no jogo | Inspector field while playing |
| `ao_vivo.criado_pelo_jogo` | criado pelo jogo | tag in the hierarchy |
| `ao_vivo.criado_aviso` | Este objeto foi criado pelo jogo e some ao parar. Para mudar todos, edite o molde. | Inspector and hierarchy toast; the object becomes read-only |
| `ao_vivo.ver_molde` | Ver o molde | button in the Inspector of an object created by the game |
| `ao_vivo.outra_cena` | O jogo está em outra cena. O que você mudar aqui vale na próxima vez que ela abrir. | Inspector |
| `ao_vivo.aplicar_no_molde` | Aplicar no molde | phase 2 (today an object created by the game is read-only) |
| `ao_vivo.guardar_estado` | Guardar posição atual na cena | object menu while playing |
| `ao_vivo.reiniciar_objeto` | Reiniciar este objeto | runs on_start again |
| `ao_vivo.reiniciar_cena` | Reiniciar a cena | |
| `ao_vivo.script_atualizado` | {arquivo} atualizado no jogo | toast |
| `ao_vivo.script_erro` | {arquivo} tem um erro. O jogo continua com a versão anterior. | toast and bar in Code |
| `celular.ver` | Ver no celular | Test mode, in the Build app panel; also in the palette |
| `celular.ver.dica` | Abre o jogo no emulador Android e mostra cada mudança na hora, sem gerar o app de novo. |  |
| `celular.titulo` | Modo de teste | block separate from the build options, in the Build app panel (user decision, 2026-12-17) |
| `celular.instalar_player` | Instalar o Player Forja | first time on the device |
| `celular.instalar.texto` | Na primeira vez, o celular precisa do Player Forja. Leva cerca de 1 minuto. | |
| `celular.procurando` | Procurando aparelhos… | |
| `celular.nenhum` | Nenhum emulador Android aberto. Abra um para testar o jogo nele. | Android emulator only for now |
| `celular.abrir_emulador` | Abrir emulador Android | |
| `celular.abrir_simulador` | Abrir simulador de iPhone | phase 2 (simulator paused by user decision) |
| `celular.ajuda_usb` | Como ativar a depuração USB | phase 2 (real device) |
| `celular.wifi` | Conectar pela rede Wi-Fi | phase 2 (real device) |
| `celular.codigo` | Digite este código no Player Forja: {codigo} | phase 2 |
| `celular.codigo_expira` | O código vale por 2 minutos. | phase 2 |
| `celular.codigo_bloqueado` | Muitas tentativas erradas. Tente de novo em 1 minuto. | phase 2 |
| `celular.enviando` | Enviando o jogo para o celular… {pct}% | |
| `celular.conectado` | Conectado a {aparelho} | |
| `celular.desconectar` | Desconectar | |
| `celular.reiniciar` | Reiniciar jogo | Test mode button; reinstalls nothing |
| `celular.parar` | Parar | ends Test mode; the emulator stays open |
| `celular.parado` | Modo de teste parado | toast |
| `celular.fechar_emulador` | Fechar o emulador | after Stop |
| `celular.fechar_emulador.dica` | O emulador gasta CPU do Mac. Feche quando terminar de testar. | |
| `celular.deixar_aberto` | Deixar aberto | after Stop |
| `celular.abrindo_emulador` | Abrindo o emulador… Pode levar 1 minuto. | |
| `celular.sem_emulador` | O emulador Android não está instalado. Veja em Preparar o computador. | with a button to `build.ambiente.titulo` |
| `celular.reiniciar_para_ver` | Esta mudança só aparece no celular depois de reiniciar o jogo. | with the `celular.reiniciar` button; e.g. Project settings |
| `celular.nao_e_o_app` | O Modo de teste não é o app final. Para publicar, use Gerar app. | discreet line below the block |
| `status.celular_conectado.dica` | {aparelho}. Cada mudança chega em {ms} ms. | |
| `celular.desconectou` | {aparelho} desconectou. Tentando de novo… | toast |
| `celular.iphone_em_breve` | iPhone fica para depois. Por enquanto, o Modo de teste usa o emulador Android. |  |
| `console.origem_celular` | celular | tag on lines that come from the device |
| `cmd.ver_no_celular` | Ver no celular | palette command |
| `cmd.parar_celular` | Parar o modo de teste | palette command |
| `cmd.reiniciar_celular` | Reiniciar o jogo no celular | palette command |
| `cmd.reiniciar_cena` | Reiniciar a cena | palette command |

## 19. Services and signing (`MOBILE_SERVICES.md`)

| Key | Text | Notes |
|---|---|---|
| `servicos.titulo` | Serviços | panel |
| `servicos.dica` | Firebase, anúncios, compras, notificações e login. Sem configurar, tudo funciona em modo teste. | top of the panel |
| `servicos.estado.desligado` | Desligado | tag |
| `servicos.estado.teste` | Modo teste | tag; service on without a complete setup |
| `servicos.estado.pronto` | Pronto | tag |
| `servicos.estado.falta` | Falta configurar | tag; with the list of what is missing |
| `servicos.ver_guia` | Ver o passo a passo | link to `docs/guides` |
| `servicos.firebase` | Firebase | |
| `servicos.firebase.arquivo_android` | Arquivo do Android (google-services.json) | |
| `servicos.firebase.arquivo_ios` | Arquivo do iPhone (GoogleService-Info.plist) | |
| `servicos.analytics` | Analytics | |
| `servicos.analytics.dica` | Mostra no Firebase o que os jogadores fazem: fases, compras e anúncios. | |
| `servicos.crashlytics` | Relatório de travamentos | Crashlytics |
| `servicos.crashlytics.dica` | Avisa quando e onde o jogo trava no celular. | |
| `servicos.remote` | Valores remotos | Remote Config |
| `servicos.remote.dica` | Mude valores do jogo pelo Firebase, sem publicar versão nova. | |
| `servicos.remote.padroes` | Valores padrão | used without internet |
| `servicos.remote.add` | Adicionar valor | |
| `servicos.push` | Notificações | |
| `servicos.push.local` | Notificações agendadas pelo jogo | |
| `servicos.push.remoto` | Notificações enviadas pelo Firebase | |
| `servicos.anuncios` | Anúncios (AdMob) | |
| `servicos.anuncios.id_app` | Id do app no AdMob | |
| `servicos.anuncios.banner` | Banner | |
| `servicos.anuncios.intersticial` | Tela cheia | interstitial |
| `servicos.anuncios.premiado` | Premiado | rewarded |
| `servicos.anuncios.teste_aviso` | Sem ids, os anúncios usam os anúncios de teste do Google. | |
| `servicos.consentimento` | Consentimento de privacidade | UMP and ATT; always on |
| `servicos.consentimento.dica` | O jogo pede o consentimento antes do primeiro anúncio, como exigem a Europa e a Apple. | |
| `servicos.compras` | Compras no app | |
| `servicos.compras.produto` | Produto | |
| `servicos.compras.id` | Id do produto na loja | |
| `servicos.compras.tipo.consumivel` | Some ao usar (moedas, vidas) | consumable |
| `servicos.compras.tipo.permanente` | Fica para sempre (remover anúncios) | permanent |
| `servicos.compras.tipo.assinatura` | Assinatura (renova sozinha, como um passe do mês) | subscription; only shows when the core supports it |
| `servicos.compras.add` | Adicionar produto | |
| `servicos.compras.loja_teste` | Sem as lojas configuradas, as compras usam uma loja de teste. | |
| `servicos.login` | Login | |
| `servicos.login.google` | Continuar com o Google | also the button text in the game |
| `servicos.login.apple` | Continuar com a Apple | also the button text in the game |
| `servicos.login.google_web` | Client ID web do Google | name Google uses; comes from the Firebase console |
| `servicos.login.google_ios` | Client ID do iPhone | comes from GoogleService-Info.plist |
| `servicos.login.apple_obrigatorio` | No iPhone, a Apple exige o login com Apple quando há login com Google. | |
| `servicos.login.apagar_conta` | Apagar conta | Apple requirement |
| `proj.assinatura` | Assinatura | section of Project settings |
| `proj.assinatura.dica` | Necessária para gerar o app para as lojas e para aparelhos de verdade. | |
| `proj.assinatura.android_chave` | Chave de envio do Android | .jks file |
| `proj.assinatura.android_alias` | Alias da chave | |
| `proj.assinatura.android_senha` | Senha da chave | password field; the value goes straight to the macOS Keychain |
| `proj.assinatura.senha_guardada` | Senha guardada nas Chaves do macOS | state, with `comum.trocar` |
| `proj.assinatura.senha_falta` | Nenhuma senha guardada | state |
| `proj.assinatura.android_senha_dica` | A senha fica guardada nas Chaves do macOS, não no projeto. | Keychain, service forja-android |
| `proj.assinatura.so_neste_mac` | Os caminhos das chaves ficam só neste Mac. Em outro computador, informe de novo. | ~/.forja/signing |
| `proj.assinatura.jks_dentro_do_projeto` | A chave não pode ficar dentro da pasta do jogo, que vai para o GitHub. Mova o arquivo para fora e escolha de novo. | error |
| `proj.assinatura.apple_time` | Time da Apple (Team ID) | |
| `proj.assinatura.apple_envio` | Envio ao TestFlight | API key |
| `proj.assinatura.apple_chave` | Chave da API (.p8) | |
| `proj.assinatura.apple_issuer` | Issuer ID | name Apple uses |
| `proj.assinatura.apple_key_id` | Key ID | name Apple uses |
| `proj.assinatura.fora_do_projeto` | Guarde este arquivo fora da pasta do jogo. | warning if the file is inside the project |
| `barra.gerar_app.android_loja` | Android para a loja (AAB) | Stage 0 |
| `barra.gerar_app.iphone_aparelho` | iPhone de verdade | Stage 0 |
| `barra.gerar_app.iphone_loja` | iPhone para a loja (TestFlight) | Stage 0 |

## 20. Game features (`GAME_FEATURES.md`)

Keys match the delivered schema (2D, tile map and paths, commit e43a50c); the rest
is still a proposal. If the name in the schema changes, tell me and I change the key. Labels up to 14 letters (rule 7).

### 20.1 Components, fields and options

| Key | Text | Notes |
|---|---|---|
| `campo.animation_speed` | Vel. animação | 3D model; 1 = normal |
| `campo.columns` | Colunas | |
| `campo.rows` | Linhas | |
| `campo.fps` | Quadros/s | frame by frame |
| `campo.animations` | Animações | 2D: name + first and last frame (walk, jump) |
| `campo.name` | Nome | |
| `campo.from` | Primeiro | frame, starting at 0 |
| `campo.to_frame` | Último | frame |
| `campo.pixel_art` | Pixels nítidos | 2D |
| `campo.sem_animacao` | Nenhuma | 3D model at rest |
| `campo.flip_x` | Virar de lado | 2D image and frame by frame |
| `campo.flip_y` | Ponta-cabeça | |
| `comp.tilemap` | Mapa de blocos | 2D |
| `campo.tile_size` | Tamanho bloco | side of each block in the game, in meters |
| `campo.map` | Mapa | only shows the size; you paint in the scene |
| `campo.solid_tiles` | Blocos sólidos | which blocks have collision |
| `comp.nav_agent` | Acha caminho | enemies |
| `campo.agent_radius` | Raio do corpo | meters from the center to the side; only goes where it fits |
| `campo.agent_height` | Altura | |
| `campo.stop_distance` | Parar antes | meters before the target |
| `campo.max_climb` | Degrau máximo | meters |
| `campo.max_slope` | Rampa máxima | degrees |
| `campo.turn` | Vira sozinho | the front follows the movement |
| `campo.avoid` | Desviar | steps aside from other agents and from bodies that move |
| `comp.net_sync` | Multijogador | shared with the other players in the room |
| `campo.transfer` | Pode ser pego | another player can take it with net_take |
| `campo.fields` | Campos | script fields that go to the other players |
| `campo.on_leave` | Se o dono sair | removed, or stays with the room host |
| `opcao.remove` | Some | |
| `opcao.host` | Fica com o anfitrião | |
| `comp.nav_obstacle` | Obstáculo | enemies go around it |
| `campo.still_time` | Parado por | seconds still before it blocks the way |
| `campo.carve` | Bloqueia | cuts the walkable area when it stops |
| `campo.clip_panel` | Cortar o que passa | panel.clip: children past the edge show only up to the edge |
| `campo.align` | Alinhar | text lines: left, center or right |
| `campo.valign` | Alinhar na altura | text at the top, middle or bottom of its box |
| `campo.line_spacing` | Espaço entre linhas | 1 = normal |
| `campo.shadow` | Sombra | text shadow |
| `campo.outline` | Contorno | text outline |
| `opcao.middle` | Meio | |
| `opcao.vertical` | Para baixo | list that scrolls up and down |
| `opcao.horizontal` | Para o lado | list that scrolls sideways |
| `campo.rotation` | Giro | screen item turn in degrees, counter-clockwise |
| `opcao.x` | Na largura | stretch: panel or image fills the width |
| `opcao.y` | Na altura | stretch: fills the height |
| `opcao.both` | Nas duas | stretch: fills width and height |
| `comp.terrain` | Terreno | |
| `campo.heightmap` | Relevo | grayscale image: light = high |
| `campo.layers` | Texturas | 2 to 4 |
| `campo.splatmap` | Pintura | image that says where each texture goes |
| `campo.texture_scale` | Repetição | meters per texture repeat |
| `comp.lod` | Versões leves | simpler model when far away |
| `campo.levels` | Versões | list: model + distance |
| `campo.model` | Modelo | .glb file of a light version |
| `campo.distance` | Distância | meters from the camera (light version and camera cut) |
| `campo.lod_distance` | Detalhe até | terrain: meters from the camera; each simpler step is at double the distance |
| `comp.image` | Imagem na tela | game screen |
| `campo.slice` | Borda fixa | border pixels that do not stretch (9-slice) |
| `comp.panel` | Painel na tela | |
| `campo.corner_radius` | Cantos | Screen panel; rounding (proposal) |
| `campo.padding` | Margem interna | |
| `campo.block_touch` | Bloqueia toque | does not let the touch pass through to the game |
| `comp.list` | Lista na tela | with scrolling |
| `campo.items` | Itens | |
| `campo.item_height` | Altura do item | |
| `campo.spacing` | Espaço entre | |
| `comp.input` | Campo de texto | game screen |
| `comp.text_field` | Campo de texto | component name in the runtime (`text_field`) |
| `comp.tabs` | Abas na tela | game screen |
| `campo.placeholder` | Texto de dica | shows while the field is empty |
| `campo.block` | Segura o toque | a touch on the panel does not reach what is behind it |
| `campo.layer` | Camada | higher stays on top; in the Collider, the collision layer |
| `campo.font_size` | Tamanho da letra |  |
| `campo.item` | Molde do item | object copied for each item in the list |
| `campo.item_size` | Tamanho do item | points |
| `campo.labels` | Textos das abas |  |
| `campo.max_length` | Máx. de letras |  |
| `campo.open` | Aba aberta | from 0 up |
| `campo.pages` | Páginas | object shown by each tab |
| `campo.selected_color` | Cor da escolhida |  |
| `campo.slice_scale` | Tamanho dos cantos | points per image pixel |
| `campo.scrollbar` | Barra de rolagem | thin bar on the right of the list |
| `campo.text_color` | Cor do texto |  |
| `campo.max_chars` | Máx. de letras | |
| `campo.keyboard` | Teclado | |
| `campo.password` | Senha | |
| `opcao.text` | Letras | |
| `opcao.number` | Números | |
| `opcao.vibra_leve` | Leve | vibration |
| `opcao.vibra_media` | Média | |
| `opcao.vibra_forte` | Forte | |
| `campo.opacity` | Transparência | item 8; shortcut to the color alpha (#rrggbbaa); 0 = invisible, 1 = normal |
| `campo.main_language` | Idioma base | item 10, `forja.json`; used when a translation is missing |
| `opcao.idioma_pt` | Português | |
| `opcao.idioma_en` | Inglês | |
| `opcao.idioma_es` | Espanhol | |

### 20.2 Add menu

| Key | Text | Name of the created object |
|---|---|---|
| `add.imagem` | Imagem na tela | image |
| `add.painel` | Painel | panel |
| `add.lista` | Lista com rolagem | list |
| `add.campo_texto` | Campo de texto | input |
| `add.sprite_animado` | Personagem 2D | sprite2d |
| `add.mapa_blocos` | Mapa de blocos | tilemap |
| `add.terreno` | Terreno | terrain |
| `add.grupo.dois_d` | 2D | |
| `add.grupo.mundo` | Mundo | |

### 20.3 Editor: brush, paths and screen building

| Key | Text | Notes |
|---|---|---|
| `pincel.titulo` | Blocos | brush panel, with the map selected |
| `pincel.pintar` | Pintar | |
| `pincel.apagar` | Apagar | |
| `pincel.preencher` | Preencher | bucket |
| `pincel.dica` | Escolha um bloco e arraste na cena para pintar. Botão direito apaga. | |
| `pincel.sem_tileset` | Escolha a imagem dos blocos no Inspetor para começar a pintar. | |
| `cena.ver_caminhos` | Mostrar onde dá para andar | scene view button |
| `cena.calculando_caminhos` | Calculando onde dá para andar… | status |
| `cmd.ver_caminhos` | Mostrar ou esconder onde dá para andar | palette |
| `jogo.montar.dica` | Arraste para mover. Puxe o canto para mudar o tamanho. | single tooltip on the Game tab |
| `jogo.montar.encaixe` | Preso em: {canto} | while dragging, {canto} = text from `opcao.*` |
| `jogo.montar` | Montar tela | Game tab bar button, only while playing |
| `jogo.montar.ligar.dica` | Montar tela (⌘⇧M): o mouse arrasta os itens da tela em vez de tocar no jogo. O jogo continua rodando. | |
| `jogo.montar.desligar.dica` | Voltar a jogar (⌘⇧M): o mouse volta a ser o dedo do jogador. | |
| `console.vibrou` | Vibração {forca} | on the computer and in run, {forca} = Leve, Média or Forte |
| `jogo.idioma` | Idioma | picker on the Game tab bar (item 10) |
| `jogo.idioma.dica` | Mostra o jogo neste idioma, sem mudar o projeto. | |
| `insp.texto_chave.dica` | Comece com @ para usar uma chave de tradução, como @loja.comprar. | Text field of text and button |
| `insp.texto_chave.mostrando` | Mostrando em {idioma}: {texto} | below the field when the text is a key |
| `idiomas.titulo` | Idiomas | section in Project settings |
| `idiomas.adicionar` | Adicionar idioma | |
| `idiomas.faltam_um` | Falta 1 texto em {idioma} | |
| `idiomas.faltam_varios` | Faltam {n} textos em {idioma} | |
| `idiomas.completo` | {idioma} completo | |
| `idiomas.pedir_ia` | Pedir para a IA traduzir | only prepares the request; the person sends it |
| `console.musica` | Música: {arquivo} | on the computer and in run (item 11) |

### 20.4 Problems and how to fix them

`validate` codes that already exist for animation, tile map and paths; terrain and light versions (Sabrina, item 10) too.

| Key | Text | Notes |
|---|---|---|
| `problema.heightmap_missing` | {objeto} é um terreno sem a imagem de relevo. | |
| `conserto.heightmap_missing` | Escolha uma imagem em tons de cinza no campo Relevo. | |
| `problema.terrain_value` | {objeto} tem um tamanho inválido no Terreno. | |
| `conserto.terrain_value` | Use largura e profundidade maiores que zero. | |
| `problema.terrain_layers` | {objeto} tem mais de 4 texturas no Terreno. | |
| `conserto.terrain_layers` | Deixe de 1 a 4 texturas. | |
| `problema.terrain_alone` | {objeto} tem Terreno junto com Forma 3D, Modelo 3D ou Mapa de blocos. | |
| `conserto.terrain_alone` | Ponha o outro componente em um objeto separado. | |
| `problema.nav_no_ground` | {objeto} acha caminho, mas não há chão parado com Colisão para andar. | |
| `conserto.nav_no_ground` | Ponha Colisão no chão, sem Corpo físico ou com ele Parado. | |
| `problema.lod_without_model` | {objeto} tem Versões leves sem Modelo 3D. | |
| `conserto.lod_without_model` | Adicione um Modelo 3D ou remova as Versões leves. | |
| `problema.unknown_animation` | {objeto} pede uma animação que não existe. | 3D model and 2D image |
| `conserto.unknown_animation` | Escolha uma animação da lista no Inspetor. | the engine message lists the names |
| `problema.tilemap_value` | {objeto} tem um valor inválido no Mapa de blocos. | |
| `conserto.tilemap_value` | Use Colunas, Linhas e Tamanho bloco maiores que zero. | |
| `problema.tilemap_letter` | O mapa de {objeto} usa blocos que a imagem não tem. | |
| `conserto.tilemap_letter` | Pinte só com os blocos da imagem, ou corrija Colunas e Linhas. | |
| `problema.tilemap_size` | O mapa de {objeto} é grande demais. | |
| `conserto.tilemap_size` | Divida o mapa em mais de um objeto. | |
| `problema.tilemap_alone` | {objeto} tem Mapa de blocos junto com Forma 3D, Imagem 2D ou Modelo 3D. | |
| `conserto.tilemap_alone` | Ponha o outro componente em um objeto separado. | |
| `problema.tilemap_collider` | {objeto} já tem colisão no Mapa de blocos. | warning |
| `conserto.tilemap_collider` | Remova a Colisão; Blocos sólidos diz o que bloqueia. | |
| `problema.net_value` | {objeto} tem um valor inválido em Multijogador. | |
| `conserto.net_value` | Use Por segundo de 1 a 60, Espera de 0 a 1 e até 16 Campos com letras, números e _. | |
| `problema.net_child` | {objeto} é multijogador, mas está dentro de outro objeto e não é compartilhado. | |
| `conserto.net_child` | Coloque Multijogador no objeto da raiz da cena; os filhos vão junto. | |
| `problema.obstacle_collider` | {objeto} é um obstáculo sem Colisão. | |
| `conserto.obstacle_collider` | Adicione uma Colisão: é a forma que os agentes contornam. | |
| `problema.obstacle_value` | {objeto} tem Parado por negativo. | |
| `conserto.obstacle_value` | Use 0 segundo ou mais. | |
| `problema.nav_value` | {objeto} tem um valor inválido em Acha caminho. | |
| `conserto.nav_value` | Use Velocidade, Raio do corpo e Altura maiores que zero, e Rampa máxima de 0 a 89. | |
| `problema.nav_child` | {objeto} acha caminho, mas está dentro de outro objeto e não anda. | |
| `conserto.nav_child` | Tire o objeto de dentro do outro na Hierarquia. | |
| `problema.nav_static` | {objeto} acha caminho, mas o Corpo físico está Parado. | |
| `conserto.nav_static` | Troque o Corpo físico para "Movido por script" ou "Cai e colide". | |
| `problema.translation_missing` | Falta o texto de {objeto} em algum idioma. | {objeto} = the key; the engine message says which languages |
| `conserto.translation_missing` | Abra Configurações do projeto › Idiomas, ou peça para a IA traduzir. | |
| `problema.translation_unknown_key` | {objeto} usa uma chave de tradução que não existe em nenhum idioma. | |
| `conserto.translation_unknown_key` | Confira o nome da chave ou crie o texto em `idiomas/`. | |

## 21. Scene effects: light, camera, animation and particles (`EFFECTS.md`)

Everything here is a **proposal**: the schema does not exist yet. The key uses the likely field name in the schema;
whoever implements it tells me the real name and I change it (Júlio light and visual, Renan camera, Heitor animation,
Sabrina particles, Fernanda screens, Caio scripts). Labels up to 14 letters (rule 7). The 15 curves use the
engine names (`linear`, `smooth`, `in`, `out`, `in_out`, `cubic_*`, `back*`, `elastic*`, `bounce*`), §21.4.

### 21.1 Light and sky (Júlio; real names from the `light` schema and the scene settings)

| Key | Text | Notes |
|---|---|---|
| `campo.time_of_day` | Hora do dia | Sun and sky; 0 to 24; 18 = sunset |
| `campo.sky` | Tipo de céu | Scene settings |
| `opcao.gradient` | Degradê | sky that gets lighter toward the horizon |
| `opcao.atmosphere` | Atmosfera | real sky that changes with the Time of day; high quality |
| `campo.fog_start` | Névoa desde | meters; together with Fog up to |
| `campo.fog_color` | Cor da névoa | |
| `campo.ambient_from_sky` | Ambiente do céu | the ambient light follows the sky color; was "Luz do céu", now the name of `sky_light` |
| `campo.sky_light` | Luz do céu | Scene settings: strength of the light that comes from the sky (0 = off, 1 = like a real sky) |
| `campo.shadow_distance` | Alcance sombra | Scene settings: meters from the camera the sun's shadow goes; empty = by quality |
| `campo.flicker` | Piscar | Light |
| `opcao.none` | Desligado | Flicker and Tones |
| `opcao.torch` | Tocha | irregular flicker, like fire |
| `opcao.pulse` | Pulsar | rises and falls slowly |
| `opcao.broken` | Falhando | faulty lamp |
| `opcao.siren` | Giroflex | two quick blinks per cycle, like a police light |
| `campo.flicker_speed` | Ritmo | times per second |
| `campo.flicker_amount` | Variação | 0 = still, 1 = goes fully dark |
| `campo.flicker_offset` | Atraso | 0 to 1; lights with different delays take turns (police light: red 0, blue 0,5) |
| `campo.target` | Aponta para | Sun light: point the sun aims at; empty = rotation applies |
| `campo.day_seconds` | Duração do dia | seconds for a full day to pass; 0 = time stands still |
| `campo.horizon_color` | Cor horizonte | Gradient sky type |
| `insp.dica_sol` | Arraste o sol na cena para mudar de onde vem a luz. | Sun light, below the header; moving the sun turns the light (Rodrigo's decision) |
| `insp.dica_sol_hora` | A Hora do dia decide de onde vem a luz. Para arrastar o sol, desligue a Hora do dia. | replaces `insp.dica_sol` when `time_of_day` is on |

### 21.2 Camera visual, the post-processing (Júlio; real names from the `visual` schema)

| Key | Text | Notes |
|---|---|---|
| `comp.visual` | Visual | camera profile: color, brightness and image finish |
| `campo.preset` | Estilo | Visual, Particles and Animate; preset button |
| `opcao.dia` | Dia |  |
| `opcao.fim_de_tarde` | Fim de tarde | low golden sun, before sunset |
| `opcao.por_do_sol` | Pôr do sol |  |
| `opcao.noite` | Noite |  |
| `opcao.retro` | Retrô |  |
| `opcao.proprio` | Neutro | default; base with no style effect |
| `insp.estilo.mudado` | Do meu jeito | replaces the Style name when the person fills in any field (`Visual::customized()`) |
| `campo.tonemapping` | Tons | how strong colors are softened |
| `opcao.neutral` | Fiel | default; faithful colors |
| `opcao.aces` | Cinema | high contrast |
| `opcao.agx` | Realista | soft, slightly washed colors |
| `opcao.film` | Moderno | modern, neutral game |
| `opcao.blender` | Filme | filmic |
| `opcao.reinhard` | Antigo | strong colors blow out |
| `campo.exposure` | Exposição | lighter or darker |
| `campo.bloom_intensity` | Força brilho | bloom; 0 = off |
| `campo.bloom_threshold` | Limite brilho | how bright something must be to spread light |
| `campo.saturation` | Saturação | 0 = black and white |
| `campo.contrast` | Contraste | |
| `campo.temperature` | Temperatura | negative = cool (blue), positive = warm (orange) |
| `campo.vignette` | Vinheta | dark edges |
| `campo.chromatic_aberration` | Borda colorida | chromatic aberration; old lens effect |
| `campo.depth_of_field` | Desfoque | what is far from the focus gets blurred |
| `campo.focus_distance` | Distância foco | meters from the camera |
| `campo.quality` | Qualidade | every effect has it; on phones, the game can lower it by itself |
| `opcao.low` | Baixa | light, for simple phones |
| `opcao.medium` | Média |  |
| `opcao.high` | Alta | default; prettier, costs more |

### 21.3 Camera (Renan; real names from the `camera_rig` and `camera_rail` schemas, 1bc272a)

Zoom and camera switching are script-only (`camera_zoom`, `camera_to`). The Cinema camera also uses `follow` (Seguir), `offset` (Deslocamento), `min` and `max` (the box corners) and `look_at`; the Camera rail uses `looped` (Repetir) and `curve` (Curva), already in the catalog.

The tag `never_fade` (typed in Tags, like any tag) keeps an object solid in front of the camera, like the ground. Tags are names the game types, so they are not translated and have no key.

| Key | Text | Notes |
|---|---|---|
| `campo.dead_zone` | Folga | Camera; the player moves a little before the camera moves |
| `comp.camera_rig` | Câmera cinema | camera component that follows, looks, shakes and fades |
| `campo.smooth` | Suavidade | seconds for the camera to reach the target; 0 = stuck to it |
| `campo.behind` | Atrás do alvo | camera that follows the target: stays behind and turns with it when the target turns |
| `campo.turn_smooth` | Curva suave | with Behind the target: seconds to follow the turn; higher = more delay in curves |
| `campo.lean` | Inclinação | degrees the camera tilts in curves, like in a car; 0 = no sway |
| `campo.player_orbit` | Girar no dedo | the player orbits the camera around the target by dragging outside the controls; pinch zooms in |
| `campo.look_action` | Joystick giro | joystick action that orbits the camera around the target |
| `campo.recenter` | Voltar atrás | seconds without input until the camera returns behind the target; 0 = never |
| `campo.auto_focus` | Foco no alvo | with Blur in Visual, the focus follows the target and switches on cuts |
| `campo.focus` | Objeto em foco | empty = the Look at or Follow target |
| `campo.collide_camera` | Não atravessa | Cinema camera, field `collide`: moves closer to the target when a wall gets in between. The Inspector uses this key instead of `campo.collide` (Joint), like `anchor_junta` |
| `campo.look_height` | Altura olhar | meters above the target where the camera looks |
| `campo.look_smooth` | Giro suave | seconds for the camera to turn to the target |
| `campo.fade_in` | Abre do preto | seconds of fade from black when the scene opens |
| `campo.look_ahead` | Olhar à frente | the camera leads toward where the player is going |
| `campo.look_at` | Olhar para | object the camera keeps in the center |
| `campo.blend_time` | Troca suave | Camera rail: seconds to return to the normal camera at the end of the ride |
| `comp.virtual_camera` | Câmera virtual | U9: a spot the game camera goes to; the active one with the highest priority takes the camera, with a smooth switch of Blend time seconds; priority 0 or less is a backup that only camera_use and the timeline call |
| `campo.see_through` | Ver através | Cinema camera and Virtual camera: objects between the camera and the target turn transparent, and the camera does not move |
| `campo.blend_camera` | Troca suave | Virtual camera, field `blend`: seconds of the smooth switch when this camera takes over. The Inspector uses this key instead of `campo.blend` (Particles), like `collide_camera` |
| `campo.cameras` | Câmeras | Timeline: marks that pass the game camera to a Virtual camera at a moment; empty goes back to the priorities |
| `campo.zone` | Zona | Virtual camera: object whose box (position, rotation and scale; scale 1 = 1 m) is the zone; the camera only counts with the target inside: it enters, the camera switches; it leaves, it goes back |
| `campo.see_through_alpha` | Transparência | Cinema camera and Virtual camera: how much whoever stands between the camera and the target fades, from 0 (gone) to 1 (solid); default 0.25. Same word as `campo.opacity` (0 = invisible, 1 = normal) |
| `campo.camera_blend` | Troca câmeras | Scene settings: seconds of the smooth switch for Virtual cameras with no Blend time of their own; default 1 |
| `campo.camera_curve` | Curva câmeras | Scene settings: the pace of that switch |
| `campo.center_of_mass` | Centro de massa | Rigidbody: meters from the object's center, on its own axes; empty = the middle of the collider |
| `campo.ignore_collision` | Camadas que não batem | Scene settings: pairs of collider layers that pass through each other, like Unity's layer collision matrix |
| `campo.lens_shift` | Mover imagem | Camera and Virtual camera: moves the picture on the screen without turning the camera, in screen units (0,3 = 15% up); lines stay straight. Unity "lens shift". Proposed by Renan, Lara to review |
| `campo.camera` | Câmera | Timeline, Cameras mark: the Virtual camera that takes the game camera; empty goes back to the priorities |
| `comp.camera_rail` | Trilho câmera | opening ride |
| `campo.points` | Pontos | where the camera passes |
| `comp.path_graph` | Rede caminhos | linked points where people, vehicles, animals and enemies walk |
| `campo.links` | Ligações | Path network: which point links to which |
| `campo.a` | Ponto A | Path network, link: point number |
| `campo.b` | Ponto B | Path network, link: number of the other point |
| `campo.one_way` | Mão única | Path network: only from A to B |
| `campo.priority` | Prioridade | Path network: at crossings, the bigger one goes first |
| `campo.side` | Faixa direita | Path network: meters to the right of the line, on two-way paths |
| `campo.corner` | Curva | Path network: meters before the point where the curve starts |
| `campo.room` | Desvio | Path network: up to how many meters it leaves the line to dodge; 0 = only waits |
| `comp.tilt` | Inclinação | tilting the device becomes an axis, like the joystick; on the computer, I J K L |
| `campo.sensitivity` | Sensibilidade | Tilt: 1 = 30 degrees goes all the way; 2 = 15 is enough |
| `comp.crowd` | Multidão | fills a path network around the camera, reusing the same objects |
| `campo.graph` | Rede | Crowd: object with the Path network |
| `campo.templates` | Moldes | Crowd: copied objects, picked at random |
| `campo.count` | Quantidade | Crowd: how many at the same time |
| `campo.near` | Surge a partir | Crowd: meters; nobody appears closer |
| `campo.far` | Some depois de | Crowd: meters; farther than this, it reappears close |
| `campo.around` | Em volta de | Crowd: empty = the camera |
| `campo.move_animation` | Anim. andando | Crowd |
| `campo.idle_animation` | Anim. parado | Crowd |
| `campo.duration` | Duração | seconds from start to end |
| `campo.autoplay` | Começa sozinho | when the scene opens |
| `comp.camera_view` | Câmera na tela | extra camera that draws into a frame on the screen: map seen from above, rearview mirror, photo of an object |
| `campo.follow_offset` | Afastamento | where the camera sits relative to the object it follows, in meters |
| `campo.follow_turn` | Gira junto | the camera turns when the object it follows turns |
| `campo.round` | Redonda | circle frame instead of a rectangle |
| `campo.mirror` | Espelhada | flips the image horizontally, like a rearview mirror |
| `campo.border_color` | Cor da borda | |
| `campo.resolution` | Resolução | image size in pixels; smaller = lighter |

### 21.4 Animation (Heitor; real names from the `timeline` schema, commit 48947f3)

There is no "Animar" component: simple movement (tween) is script-only (`tween`, `sequence`,
`color_to`, `light_to`). The timeline uses `campo.autoplay` (Começa sozinho), `campo.looped` (Repetir)
and `campo.value` (Valor), which are already in the catalog.

| Key | Text | Notes |
|---|---|---|
| `comp.timeline` | Linha do tempo | animation with marks, saved in the scene |
| `campo.tracks` | Trilhas | one per thing that changes |
| `campo.field` | O que muda | |
| `campo.keys` | Marcas | keyframes |
| `campo.time` | Segundo | the second where the mark sits |
| `campo.curve` | Curva | until the next mark; default Smooth |
| `campo.clips` | Animações | Timeline: 3D model or 2D image animations that start at a given second |
| `campo.once` | Só uma vez | plays once and stops on the last pose; off = repeats until the next mark |
| `campo.fade` | Mistura | seconds blending with the previous pose; 3D model only |
| `opcao.position` | Posição | What changes |
| `opcao.rotation` | Giro | in degrees: 0 → 720 makes two turns |
| `opcao.scale` | Tamanho | |
| `opcao.color` | Cor | What changes in the timeline and Sky type (a single color) |
| `opcao.intensity` | Força da luz | |
| `opcao.alpha_trilha` | Transparência | What changes = `alpha`; `opcao.alpha` is "Transparente" in the particles' Blend, so the timeline editor uses this key |
| `opcao.linear` | Constante | same speed from start to end |
| `opcao.smooth` | Suave | starts and ends slowly; default |
| `opcao.in` | Sai devagar | |
| `opcao.out` | Freia no fim | |
| `opcao.in_out` | Devagar nas pontas | |
| `opcao.cubic_in` | Sai bem devagar | |
| `opcao.cubic_out` | Freia bem no fim | |
| `opcao.cubic_in_out` | Bem suave | |
| `opcao.back_in` | Recua e vai | pulls back a little before leaving |
| `opcao.back` | Passa e volta | goes a little past the point |
| `opcao.back_in_out` | Recua e passa | |
| `opcao.elastic_in` | Estica e vai | |
| `opcao.elastic` | Elástico | |
| `opcao.bounce_in` | Quica e vai | |
| `opcao.bounce` | Quicando | |
| `timeline.titulo` | Linha do tempo | panel below the Scene tab |
| `timeline.nova` | Nova animação | |
| `timeline.tocar` | Tocar | |
| `timeline.pausar` | Pausar | |
| `timeline.marcar` | Marcar | saves how the object is at this second (keyframe) |
| `timeline.apagar_marca` | Apagar marca | |
| `timeline.vazia` | Nenhuma animação nesta cena. Selecione um objeto e clique em Nova animação. | |
| `timeline.dica` | Mexa no objeto e clique em Marcar para guardar como ele está neste segundo. | |
| `timeline.tempo` | {s} s | ruler; decimal with a comma (1,5 s) |

### 21.5 Particles and effects (Sabrina; real names from the `particles` schema)

| Key | Text | Notes |
|---|---|---|
| `opcao.fire` | Fogo | Particles style; `emit` accepts "fogo" and "fire" |
| `opcao.smoke` | Fumaça | |
| `opcao.sparks` | Faíscas | |
| `opcao.dust` | Poeira | |
| `opcao.rain` | Chuva | |
| `opcao.explosion` | Explosão | |
| `opcao.water` | Água | splash |
| `opcao.low_smoke` | Fumaça baixa | thick smoke close to the ground; with "Sai de: Das rodas que derrapam" it becomes skid smoke (was `tire_smoke`) |
| `opcao.impact` | Impacto | spark and dust when something hits |
| `opcao.flash` | Clarão | short flash forward (was `muzzle_flash`) |
| `opcao.sparkle` | Brilho | coin, item; also the star texture |
| `opcao.magic` | Magia | |
| `opcao.heal` | Cura | |
| `opcao.snow` | Neve | |
| `opcao.leaves` | Folhas | also the leaf texture |
| `opcao.fireflies` | Vaga-lumes | |
| `opcao.mist` | Névoa | waterfall, swamp |
| `opcao.smoke_jet` | Jato de fumaça | puffs backward; on a child object at the exit point (was `exhaust`) |
| `opcao.flame_jet` | Jato de chama | short, strong flame backward, on a child object at the exit point |
| `opcao.contact_sparks` | Faíscas de contato | sparks where the object touches and scrapes |
| `opcao.lightning` | Raio | each burst becomes a bolt down to the ground, with a flash |
| `opcao.ground_glow` | Brilho no chão | spot of colored light on the ground below the object |
| `opcao.ring` | Anel | expanding wave texture |
| `campo.wind` | Vento | Scene settings; x, y, z in meters per second; moves smoke, rain, snow and leaves together |
| `campo.regions` | Regiões | Scene settings; scene built around the camera: regions created and released by distance |
| `campo.load` | Carregar até | meters from the camera; regions leave at 1.25 times this |
| `campo.sleep` | Dormir além de | meters from the camera; physics, scripts and animation stop; 0 = nobody sleeps |
| `campo.occlusion` | Recortar o que está escondido | what is completely behind something solid is not drawn; on by default, on every quality |
| `campo.baked` | Luz assada | item 30: on fixed objects, diffuse light and shadow come from the baked file |
| `campo.editor_limit` | Editor carrega tudo até | objects; above this the editor loads around its camera, and saving keeps the whole scene |
| `campo.max_particles` | Limite | particles alive at the same time; protects the phone |
| `campo.burst` | Rajada | how many come out at once when turned on |
| `campo.color_end` | Cor final | the particle changes color until it fades |
| `campo.hit_ground` | Bate no chão | stops on the ground instead of passing through |
| `campo.on_floor` | Nasce no chão | born on the ground below the object: splash, ring |
| `campo.delay` | Espera | seconds before it starts emitting |
| `campo.on_hit` | Ao bater | when it hits the ground, emits particles from another layer: the spark breaks, the drop splashes |
| `campo.blink` | Piscar | times per second; 0 = does not blink |
| `campo.bolt` | Vira raio | each burst becomes a zigzag bolt from the object to the ground |
| `campo.emit_from` | Sai de | where the particles are born |
| `campo.rate_by_speed` | Pela velocidade | speed (m/s) at which the rate is full; at rest little comes out; 0 = fixed rate |
| `campo.inherit` | Leva movimento | how much of the object's speed the particle takes, from 0 to 1 |
| `opcao.object` | Do objeto | Comes from |
| `opcao.wheels` | Das rodas | Comes from; object with wheels |
| `opcao.wheel_slip` | Das rodas que derrapam | Comes from; only from the wheels that are sliding |
| `opcao.contacts` | De onde encosta | Comes from; points where the object touches another |
| `campo.color_mid` | Cor do meio | color in the middle of its life; fire goes from white to orange and then red |
| `campo.turbulence` | Agitação | irregular sway, like flame and smoke in the wind |
| `campo.light` | Luz ao redor | strength of the light the effect gives off, 0 = none; lights the nearby floor and walls, follows the glow and flickers with the fire |
| `opcao.soft` | Ponto macio | particles Texture field; the other values (smoke, fire, sparks, water) use the style texts |
| `campo.drag` | Freio do ar | the particle loses speed over time |
| `campo.area` | Área | box where the particles are born (x, y, z in meters) |
| `campo.blend` | Mistura | Add light for fire and sparks; Transparent for smoke and dust |
| `campo.stretch` | Esticar | stretches in the direction it moves; sparks and rain |
| `campo.radius` | Raio | Particles: size of the sphere or cone where they are born |
| `opcao.add` | Somar luz | Blend; glows where it overlaps |
| `opcao.alpha` | Transparente | Blend |
| `opcao.point_forma` | Ponto | Particles shape; `opcao.point` stays "Lâmpada" for the light |
| `add.grupo.efeitos` | Efeitos | Add menu |
| `add.fogo` | Fogo | fire |
| `add.fumaca` | Fumaça | smoke |
| `add.chuva` | Chuva | rain |
| `add.explosao` | Explosão | explosion |
| `add.tocha` | Tocha | torch: fire + flickering light |
| `add.trilho_camera` | Trilho de câmera | camera_rail |

### 21.6 Editor: styles, preview and cost (Fernanda)

| Key | Text | Notes |
|---|---|---|
| `insp.estilo.aplicar` | Aplicar estilo | preset button |
| `insp.estilo.dica` | Troca vários campos de uma vez. Dá para desfazer. | |
| `insp.avancado` | Avançado | collapsed group with the fields beyond the first 6, in every effect (particles, visual, light); UI_AUDIT §3 |
| `insp.previa_objeto` | Prévia | switch in the particles Inspector; only this emitter moves in the Scene tab; starts off (LEVE) |
| `insp.previa_objeto.dica` | Mostra só estas partículas se mexendo na cena, sem apertar Jogar. Desligue para o editor ficar leve. | |
| `cena.previa` | Prévia dos efeitos | button on the Scene tab bar |
| `cena.previa.dica` | Mostra partículas, luz piscando e animações sem apertar Jogar. Desligue para o editor ficar leve. | LEVE rule: starts off |
| `cena.ver_pela_camera` | Ver pela câmera | Scene tab button with a camera selected: puts the view in its place |
| `cena.dica_trilho` | Arraste os pontos do trilho. Shift sobe e desce. | shows with a Camera rail selected |
| `cena.dica_caminhos` | Arraste os pontos (Shift sobe e desce). Clique numa linha para pôr um ponto. Delete apaga o ponto escolhido. | shows with a Path network selected |
| `cmd.previa` | Ligar ou desligar a prévia dos efeitos | palette |
| `insp.custo` | Custo: {ms} ms por quadro | component footer; decimal with a comma |
| `insp.custo.alto` | Pesado para o celular. Use Qualidade baixa ou diminua a quantidade. | when it goes over the BENCH limit |
| `insp.material` | Material | gallery in the Shape 3D Inspector, above Color |
| `insp.material.dica` | Troca cor, brilho e textura de uma vez. Dá para desfazer. |  |
| `insp.material.nenhum` | Nenhum | first square in the gallery |
| `insp.material.personalizado` | Personalizado | next to Material when someone changed the fields afterward |
| `comp.shader` | Shader do projeto | project .wgsl file that draws the object instead of the material |
| `insp.shader_exemplos` | Exemplos | menu in the Project shader component |
| `insp.shader_exemplos.dica` | Copia um shader de exemplo para a pasta shaders/ do projeto e usa neste objeto. Depois é seu: dá para editar. |  |
| `insp.shader_sem_parametros` | Este shader não tem parâmetros. Escreva linhas // @param no arquivo para eles aparecerem aqui. |  |
| `problema.shader_error` | O shader de "{objeto}" tem um erro. | the message includes file, line and column |
| `problema.shader_param` | "{objeto}" usa um parâmetro que o shader não tem, ou com o tipo errado. |  |
| `problema.shader_no_mesh` | {objeto} tem Shader do projeto, mas não tem Modelo 3D nem Forma 3D. |  |

### 21.7 Problems and how to fix them

| Key | Text | Notes |
|---|---|---|
| `problema.particles_heavy` | {objeto} solta partículas demais para o celular. | warning |
| `conserto.particles_heavy` | Diminua Por segundo ou Limite, ou use Qualidade baixa. | |
| `problema.rail_points` | {objeto} tem um Trilho câmera com menos de 2 pontos. | |
| `conserto.rail_points` | Adicione pelo menos 2 pontos ao trilho. | |
| `problema.rail_duration` | {objeto} tem um Trilho câmera com Duração zero. | |
| `conserto.rail_duration` | Use os segundos do passeio na Duração, como 6. | |
| `problema.rig_without_camera` | {objeto} tem Câmera cinema, mas não tem Câmera. | |
| `conserto.rig_without_camera` | Adicione uma Câmera ao mesmo objeto. | |
| `problema.rig_bounds` | Os limites da Câmera cinema de {objeto} estão trocados. | Minimum limit is above the maximum |
| `conserto.rig_bounds` | Troque os valores de Limite mínimo e Limite máximo. | |
| `problema.virtual_camera_kind` | A Câmera virtual de {objeto} tem um tipo que não existe ou está sem alvo. | |
| `conserto.virtual_camera_kind` | Em Tipo, use chase, side, top, low, orbit, fixed, dolly, crane, mount ou free, e escolha em Aponta para o objeto que a câmera segue. | |
| `problema.lens_shift` | A câmera de {objeto} move a imagem para fora da tela. | Mover imagem beyond -2 to 2 |
| `conserto.lens_shift` | Em Mover imagem, use valores entre -2 e 2: 0,3 sobe a imagem 15% da tela. | |
| `problema.timeline_value` | {objeto} tem um erro na Linha do tempo. | the engine message says which mark |
| `conserto.timeline_value` | Ponha as marcas em ordem de tempo, com o valor do tipo certo, e sem trilha vazia ou repetida. | |
| `problema.visual_no_camera` | {objeto} tem Visual, mas não é uma câmera. | |
| `conserto.visual_no_camera` | Mova o Visual para a Câmera. | |
| `problema.visual_value` | {objeto} tem um valor inválido em Visual. | `validate` code `visual_value` |
| `conserto.visual_value` | Use de 0,25 a 1 em Escala de resolução, menos que ela em Menor escala automática, de 0 a 1 em Sombra nos cantos, em Borrão de movimento e em Exposição automática (com limite de até 8 e tempo de até 60 segundos), de 0 a 10 metros em Sombras de contato, e mais que 0 em Alcance nos cantos. | 0.75 = 75% of the screen |
| `problema.mesh_divisions` | {objeto} tem um valor inválido em Divisões. | `validate` code `mesh_divisions` |
| `conserto.mesh_divisions` | Use Divisões só no plano, de 1 a 256. Nas outras formas, apague o valor. | 64 is enough for most waves |

### 21.8 Animator and shapes (Heitor, U2; `animator` schema and `Model.blend_shapes`)

Fields reused with the same meaning: kind, value, weight, blend (Mistura, the blend tree), speed, looped, fade, time, name, keys, clips.

| Key | Text | Notes |
|---|---|---|
| `comp.animator` | Animador | U2: state machine for the model's animations (states, transitions, parameters, layers). Tab "Animador · {objeto}" (`DESIGN_UNITY_PARITY.md` §2) |
| `campo.parameters` | Parâmetros | Animator: values the transitions and blend trees read; scripts change them with set_param and set_trigger |
| `campo.animator.layers` | Camadas | Animator, field `layers`. The Inspector looks for `campo.animator.<campo>` before `campo.<campo>` (`campo.layers` is Texturas, terrain) |
| `campo.animator.from` | De | Animator transition: state it leaves; "*" = any state (`campo.from` is Primeiro) |
| `campo.animator.to` | Para | Animator transition: state it goes to (`campo.to` is Preso em) |
| `campo.additive` | Somar | Animator layer: adds its movement to the layers below instead of covering them (Unity layer Blending: Additive) |
| `item.item` | Item | list item with no name of its own: "Item 1" |
| `item.wheels` | Roda | vehicle: "Roda 1" |
| `item.animations` | Animação | model animations list |
| `item.chains` | Corrente | IK and spring bone chains |
| `item.colliders` | Parte do corpo | Spring bones: what the chains go around |
| `item.layers` | Textura | terrain texture layers |
| `item.levels` | Versão | LOD levels |
| `item.animator.parameters` | Parâmetro | U2 animator lists: the Inspector looks for item.animator.<list> first |
| `item.animator.layers` | Camada |  |
| `item.animator.states` | Estado |  |
| `item.animator.transitions` | Transição |  |
| `item.animator.conditions` | Condição |  |
| `item.animator.clips` | Animação | blend tree clip |
| `item.animator.events` | Evento |  |
| `campo.mask` | Ossos | Animator layer: bones this layer moves, each with everything under it; empty = whole body. Design: Body parts, "{n} de {total} ossos" |
| `campo.start` | Estado inicial | Animator layer: state at the start; empty = the first one |
| `campo.states` | Estados | Animator layer |
| `campo.clip` | Animação | Animator state and blend tree: animation it plays, by name |
| `campo.speed_param` | Vel. parâmetro | Animator state: number parameter that multiplies the speed |
| `campo.events` | Eventos | Animator state: script calls at moments of the animation |
| `campo.x` | X | Blend tree: number parameter of the first axis; in each animation, the value of x where it plays alone |
| `campo.y` | Y | Blend tree: parameter of the second axis (2D; empty = 1D); in each animation, the value of y where it plays alone |
| `campo.transitions` | Transições | Animator layer |
| `campo.conditions` | Condições | Animator transition: all must hold; none = leaves as soon as it can |
| `campo.exit_time` | Esperar até | Animator transition: point of the animation it waits for before leaving, 0 to 1 (1 = the end). Design: "Esperar o fim da animação" |
| `campo.param` | Parâmetro | Animator condition |
| `campo.op` | Comparação | Animator condition: é sim, é não, or the symbols >, <, == and != (kept as symbols) |
| `campo.blend_shapes` | Formas | Model: blend shapes of the .glb (smile, blink), 0 to 100%; same word as `insp.formas` |
| `campo.shapes` | Formas | Timeline: keys for the model's blend shapes |
| `campo.root_motion` | Move o objeto | Animator, field `root_motion`: the animation walking forward moves the object (for animations made to move, like Mixamo without In Place) |
| `campo.position` | Lugar no grafo | Animator state: place of the box in the graph; Heitor suggests hiding it in the Inspector |
| `opcao.int` | Número inteiro | Animator parameter kind (`opcao.number` is Números today; the design says Número) |
| `opcao.bool` | Sim/não | Animator parameter kind |
| `opcao.trigger` | Gatilho | Animator parameter kind: turns on with set_trigger and off when a transition uses it |
| `opcao.if` | é sim | Animator condition `op` "if": true, or the trigger is on |
| `opcao.not` | é não | Animator condition `op` "not" |
| `campo.controller` | Arquivo | Animator: the project's animator file (animators/<nome>.animator.json), shared by several characters; Unity's Animator Controller |
| `problema.animator_without_model` | {objeto} tem Animador, mas não tem Modelo 3D. |  |
| `conserto.animator_without_model` | Ponha o Animador no objeto do personagem, junto do Modelo 3D. |  |
| `problema.animator_value` | {objeto} tem um erro no Animador. | the engine message says what: a state or parameter that does not exist, a layer with no states... |
| `conserto.animator_value` | Corrija a parte do Animador que a mensagem aponta. |  |
| `problema.animator_controller` | O arquivo do Animador de {objeto} não existe ou tem um erro de escrita. | the engine message has line:column |
| `conserto.animator_controller` | Confira o caminho em Arquivo, ou corrija o arquivo na linha indicada. |  |
| `problema.animation_with_animator` | {objeto} tem Animação no Modelo 3D e também Animador; quem escolhe a animação é o Animador. | warning |
| `conserto.animation_with_animator` | Tire a Animação do Modelo 3D. O Animador começa pelo Estado inicial da primeira camada. |  |
| `problema.unknown_blend_shape` | {objeto} pede uma forma que o modelo não tem. | blend shape |
| `conserto.unknown_blend_shape` | Use um nome da lista de Formas do Modelo 3D. |  |
| `problema.blend_shape_without_model` | {objeto} tem Formas na Linha do tempo, mas não tem Modelo 3D. |  |
| `conserto.blend_shape_without_model` | Ponha a Linha do tempo no objeto do modelo. |  |
| `problema.blend_shape_weight` | {objeto} tem uma forma com peso fora de 0 a 1. |  |
| `conserto.blend_shape_weight` | Use um peso de 0 a 1. |  |

### 21.9 Light: reflection probe, decal and fog (Júlio, U5)

Fields reused: size (Tamanho), intensity (Intensidade), resolution (Resolução), blend (Mistura), image (Imagem), color (Cor), opacity (Transparência).

| Key | Text | Notes |
|---|---|---|
| `comp.reflection_probe` | Reflexo do lugar | U5: metal and glass inside the box reflect this place; outside every box, the sky |
| `comp.decal` | Decalque | U5: project image projected down onto what is inside the box (stain, mark, footprint) |
| `campo.update_every` | Captura a cada | Reflection probe: captures again every N frames while playing; 0 = never |
| `campo.fog_density` | Densidade | Scene settings: fog thickness per meter (0.02 = light haze, 0.1 = thick) |
| `campo.fog_height` | Altura névoa | Scene settings: up to this height the fog is full; above, it thins out |
| `campo.fog_thickness` | Camada névoa | Scene settings, with Fog height: meters above it for the fog to thin to about a third |
| `campo.light_shafts` | Raios de luz | Scene settings: how much the sun lights the air (light shafts), 0 to 1; 0 = off |
| `probe.calcular` | Calcular | reflection probe card: captures the place now and saves the file |
| `probe.calcular_dica` | Fotografa o lugar agora e grava em {caminho}. Leva alguns quadros. |  |
| `probe.calculado` | Calculado: {mb} MB | the file exists; one decimal digit |
| `probe.nao_calculado` | Ainda não calculado: o jogo fotografa ao começar a cena |  |
| `probe.faces_prontas` | Usa as 6 faces prontas: nada para calcular | reflection probe card when `faces` has the 6 images (cube exported from another engine) |

### 21.10 Render options for a port from Unity (Júlio)

Fields reused: blend (Mistura).

| Key | Text | Notes |
|---|---|---|
| `campo.cast_shadows` | Faz sombra | Object (Inspector, under Tags): off = the mesh and model parts cast no shadow (glowing strip, sign); still receives shadows |
| `campo.render_layer` | Camada de render | Object: 0 to 31; cameras and reflection probes with Render layers only draw their layers |
| `campo.render_layers` | Camadas vistas | Camera and reflection probe: which render layers they draw; empty = all |
| `campo.faces` | Faces prontas | Reflection probe: 6 images (+X, -X, +Y, -Y, +Z, -Z) instead of capturing the place |
| `opcao.normal` | Normal | Material blend: opaque, or transparent with opacity below 1 |
| `opcao.additive` | Somar luz | Material blend: adds its light to what is behind (neon, glow, halo); same words as `opcao.add` of particles |
| `opcao.cutout` | Recortar | Material blend: the transparent parts of the image are holes, in the shadow too (leaf, fence) |

### 21.11 Smooth image: edge smoothing (Júlio)

| Key | Text | Notes |
|---|---|---|
| `campo.antialias` | Suavizar bordas | Camera visual (Advanced): antialiasing; empty = by quality (off on low, FXAA on medium, MSAA on high) |
| `opcao.off` | Desligado | Antialias: no smoothing |
| `opcao.fxaa` | FXAA (rápido) | Antialias: cheap blur of the edges after the image |
| `opcao.smaa` | SMAA (nítido) | Antialias: edge search after the image, a bit more cost |
| `opcao.msaa` | MSAA 4x (melhor) | Antialias: 4 samples per pixel on object edges; heavy on phones (becomes FXAA on Android) |
| `opcao.taa` | TAA (estável) | Antialias: adds the last frames to each new one; thin lines and shiny bumps do not blink; best with a render scale (becomes FXAA on low and in the browser) |
| `campo.sharpen` | Realçar | Camera visual (Advanced): light sharpening (CAS) of the finished image, 0 to 1; 0 = off |
| `campo.render_scale` | Escala de resolução | Camera visual (Advanced): part of the screen's resolution the 3D is drawn at, 0.25 to 1; empty = 1, full. The game's screens stay sharp |
| `campo.render_scale_min` | Menor escala automática | Camera visual (Advanced): how low the game takes the render scale by itself when the graphics card can't keep 60 frames per second, 0.25 to 1; empty = 0.6 on phones and never on a computer |
| `campo.ambient_occlusion` | Sombra nos cantos | Camera visual (Advanced): soft shade in corners and where things touch (ambient occlusion), 0 to 1; 0 or empty = off |
| `campo.ambient_occlusion_radius` | Alcance nos cantos | Camera visual (Advanced): how far that shade reaches, in meters; empty = 0.5 |
| `campo.contact_shadows` | Sombras de contato | Camera visual (Advanced): thin shadows where things touch (contact shadows), and how far they reach, in meters; 0 or empty = off |
| `campo.motion_blur` | Borrão de movimento | Camera visual (Advanced): what moves fast leaves a trail, as on a real camera (motion blur), 0 to 1; 0 or empty = off |
| `campo.auto_exposure` | Exposição automática | Camera visual (Advanced): the picture gets used to the light of the place, as eyes do (auto exposure), 0 to 1; 0 or empty = off |
| `campo.auto_exposure_limit` | Limite da exposição | Camera visual (Advanced): the most that it makes the picture brighter or darker, in stops; empty = 3 |
| `campo.auto_exposure_seconds` | Tempo da exposição | Camera visual (Advanced): seconds to get used to a brighter place (a darker one takes twice that); empty = 1 |

## 22. Bring in files by dragging (3D models, Mixamo, images and sounds)

User request: dragging files into the editor brings them in and converts them for the project (Heitor leads, Fernanda builds the screen).

| Key | Text | Notes |
|---|---|---|
| `importar.solte` | Solte para trazer para o projeto | over the window while dragging |
| `importar.trazendo` | Trazendo {n} de {total}… | |
| `importar.convertendo` | Convertendo {arquivo} para .glb… | |
| `importar.pronto` | {arquivo} entrou em {pasta}. | toast, 1 file |
| `importar.pronto_varios` | {n} arquivos entraram no projeto. | toast, several |
| `importar.na_cena` | {arquivo} entrou na cena. | a model dropped onto the scene becomes an object right away |
| `importar.nao_suportado` | O Forja ainda não lê .{ext} ({arquivo}). Modelos: .glb, .gltf, .fbx, .obj, .stl. Imagens: .png, .jpg. Sons: .ogg, .wav. | |
| `importar.em_breve` | A conversão de .{ext} chega em breve ({arquivo}). Por enquanto, exporte como .glb. | |
| `importar.erro` | Não deu para trazer {arquivo}: {erro} | same voice as `build.falhou` |
| `importar.juntar` | Juntar como animações deste personagem? | Mixamo: several files of the same character |
| `importar.juntar_dica` | {personagem} recebe {n} animações ({nomes}). Cada uma fica com o nome do arquivo. | |
| `importar.juntar_sim` | Juntar | |
| `importar.juntar_nao` | Trazer separados | |
| `imagem.ajustar` | Ajustar | Image tab; shows the whole image |
| `imagem.ajustar.dica` | Mostrar a imagem inteira |  |
| `imagem.tamanho_real.dica` | Tamanho real (100%) | "100%" button |
| `imagem.grade` | Mostrar grade | sprite sheet |
| `imagem.grade.dica` | Quadros de {largura} × {altura} px |  |
| `imagem.abrir_app` | Abrir no app padrão | Preview on the Mac |
| `imagem.info` | {largura} × {altura} px · {tamanho} · {alfa} | tab footer |
| `imagem.com_transparencia` | com transparência |  |
| `imagem.sem_transparencia` | sem transparência |  |
| `imagem.reduzida` | mostrando reduzida para {lado} px | image larger than 4096 px |
| `imagem.erro` | Não deu para abrir {arquivo}: {erro} |  |

## 23. Generic pieces (`GENERIC_PIECES.md`, criteria in `GAME_FEATURES.md`, Generic pieces part)

Texts in PT and EN from the start (Rodrigo's request). Generic names only (`AGENTS.md`).

### 23.1 Materials per part (Júlio; `materials` schema, `MaterialSpec`, item 4)

`AGENTS.md` rule: generic piece. `color`, `metallic`, `roughness`, `emissive`, `texture` and
`opacity` (Transparência) already exist and apply here.

| Key | Text | Notes |
|---|---|---|
| `comp.materials` | Materiais por parte | material of each model part, by node or material name; "*" = all parts |
| `campo.clearcoat` | Verniz | glossy layer on top: 0 = no clear coat, 1 = factory shine |
| `campo.clearcoat_roughness` | Verniz fosco | roughness of the clear coat: 0 = mirror, 1 = matte |
| `campo.emissive_color` | Cor do brilho | color of its own glow; empty = the material color |
| `campo.unlit` | Sem luz | shows the pure color, without light or shadow |
| `problema.materials_no_model` | {objeto} tem Materiais por parte, mas não tem Modelo 3D nem Forma 3D. | |
| `conserto.materials_no_model` | Mova os Materiais por parte para o objeto do modelo. | |
| `problema.material_tile_model` | {objeto}: Repetir a cada não faz nada num modelo 3D. A imagem fica onde o arquivo do modelo manda. | Materials by part, with `texture_tile` |
| `conserto.material_tile_model` | Tire o valor de Repetir a cada. Para repetir a imagem, mude os UVs no arquivo do modelo. | |

Other model fields:

| Key | Text | Notes |
|---|---|---|
| `campo.material` | Material | tag of the ready material on the mesh (stays hidden; the gallery shows it) |
| `campo.animations_from` | Animações de | other .glb files with only animations that play on this model |
| `campo.animation_sets` | Conjuntos de animação | name and .glb file with only animations; the active one overrides those with the same name |
| `campo.animation_set` | Conjunto ativo | which set plays at the start; empty = none |
| `opcao.sem_conjunto` | Nenhum | empty active set |
| `comp.ik` | IK de 2 ossos | hand or foot attached to an object, or stepping on the ground |
| `campo.chains` | Correntes | one per hand or foot |
| `campo.bone` | Osso da ponta | name of the hand or foot in the .glb |
| `campo.weight` | Peso | 0 = animation only, 1 = tip on the target |
| `problema.unknown_animation_set` | {objeto} usa um conjunto de animação que não existe. | |
| `conserto.unknown_animation_set` | Escolha um conjunto da lista em Conjunto ativo. | |
| `problema.ik_without_model` | {objeto} tem IK de 2 ossos, mas não tem Modelo 3D. | |
| `conserto.ik_without_model` | Mova o IK para o objeto do personagem. | |
| `problema.unknown_bone` | {objeto} pede um osso que o modelo não tem. | IK and the Animator layer mask |
| `conserto.unknown_bone` | Escreva o nome do osso como está no .glb. | |
| `problema.ik_weight` | {objeto} tem peso de IK fora de 0 a 1. | |
| `conserto.ik_weight` | Use um peso de 0 a 1. | |

### 23.2 Screen styles and themes (Yasmin; item 3, `styles/<nome>.style.json` and `<nome>.theme.json`)

The names of the 16 styles and 2 themes in the library live in the file itself, in PT and EN (the library is
data). Choosing a style from the library copies the file to the project's `styles/`. `campo.preset`
also says "Estilo", but it belongs to particles and never shows up together.

| Key | Text | Notes |
|---|---|---|
| `campo.style` | Estilo | text, button and bar: screen style by file name in `styles/` |
| `campo.disabled` | Desligado | button that shows but does not respond to touch |
| `estilo.nenhum` | Sem estilo | first option of the style picker |
| `estilo.do_projeto` | Do projeto | picker group: styles already in `styles/` |
| `estilo.da_biblioteca` | Da biblioteca | picker group: choosing copies to `styles/` |
| `estilo.copiado` | {nome} copiado para styles/ | warning below the picker after the copy |

### 23.3 Phase 2 (items 21 to 35; criteria in `GAME_FEATURES.md`, Phase 2 part)

Already existed and still apply: brush (`pincel.*`), screen building (`jogo.montar.*`), language picker
(`jogo.idioma*`, `insp.texto_chave.*`, `idiomas.*`) and keyboard (`campo.keyboard`, `opcao.text`, `opcao.number`), in §20.3 and
§20.1. The ones marked **proposal** change name when the owner settles the schema or the problem code.

| Key | Text | Notes |
|---|---|---|
| `opcao.install_time` | Na instalação | F21, delivery of the extra pack (`android.asset_packs`): ships with the app |
| `opcao.fast_follow` | Logo depois | downloads by itself after install; the game can open before |
| `opcao.on_demand` | Quando pedir | only downloads when the script asks for the pack |
| `build.pacotes` | Pacotes extras: {n}, {tamanho} no total | F21, line in the build log |
| `console.pacote_baixando` | Pacote {nome}: baixando {p}% | F22, on the computer and in run (fake progress) |
| `console.pacote_pronto` | Pacote {nome} pronto | |
| `console.pacote_falhou` | Pacote {nome} não chegou: {motivo} | {motivo} in simple words (no internet, no space) |
| `console.pacote_solto` | Pacote {nome} solto da memória | |
| `jogo.montar.fora_area` | Fora da área segura de {aparelho} | F24, tooltip on the item's warning outline |
| `pincel.ferramentas.pintar.dica` | Pintar (B) | F25, design in `DESIGN_PHASE2.md` (Yasmin); button tooltip |
| `pincel.ferramentas.apagar.dica` | Apagar (D) | |
| `pincel.ferramentas.preencher.dica` | Preencher (G) | |
| `pincel.bloco` | Bloco {n} | block thumbnail |
| `pincel.bloco.dica` | Bloco {n} · letra {letra} | thumbnail tooltip; {letra} = the block's letter in the map |
| `pincel.bloqueia` | Bloqueia passagem | turns on the chosen block in Solid blocks |
| `pincel.posicao` | coluna {c}, linha {l} | under the mouse, in the scene |
| `pincel.recolher` | Recolher | closes the Blocks panel |
| `pincel.conta_gotas` | ⌥ clique pega o bloco da cena. | |
| `particulas.do_projeto` | Do projeto | F26, design in `DESIGN_PHASE2.md` (Yasmin); group: effects in `particles/` |
| `particulas.biblioteca` | Biblioteca | group: choosing copies to `particles/` |
| `particulas.ver_todos` | Ver todos | opens the gallery window |
| `particulas.mais.dica` | Ver os {n} efeitos | |
| `particulas.janela.titulo` | Efeitos de partículas | |
| `particulas.janela.apoio` | Clique para usar no objeto. Os da biblioteca viram arquivo do projeto. | |
| `particulas.buscar` | Buscar efeito | |
| `particulas.nenhum` | Nenhum efeito com “{busca}”. | search with no result |
| `particulas.limpar_busca` | Limpar busca | |
| `particulas.cat.fire_smoke` | Fogo e fumaça | gallery category |
| `particulas.cat.sparks_impact` | Faíscas e impacto | |
| `particulas.cat.weather` | Clima | |
| `particulas.cat.magic_glow` | Magia e brilho | |
| `particulas.cat.ground_light` | Luz no chão | |
| `particulas.cat.outros` | Outros | effect with no category or an unknown category |
| `particulas.da_biblioteca.dica` | Da biblioteca: ao escolher, vira um arquivo do projeto em particles/. | |
| `particulas.copiado` | {nome} copiado para particles/ | warning after the copy (F26 criterion) |
| `insp.miniatura` | Miniatura | |
| `jogo.idioma.aparelho` | Do aparelho | F27, first option of the Game tab language picker; on the computer, the Mac's language |
| `console.idioma` | Idioma: {idioma} | Console line when the game changes language |
| `insp.shader_imagem.nenhuma` | Sem imagem | F28, in use (Júlio): text for the empty image choice in the Project shader parameter |
| `problema.shader_texture` | O shader de "{objeto}" usa uma imagem que não existe. | real code (Júlio), warning level: the game runs and the object turns pink and black checkered; the Console names the parameter and the file |
| `conserto.shader_texture` | Escolha uma imagem do projeto no parâmetro, ou ponha o arquivo em images/. | |
| `luz_fixa.calcular` | Calcular luz | F30, proposal (André): button in the scene settings |
| `luz_fixa.calcular.dica` | Calcula uma vez a luz e a sombra dos objetos parados. O jogo fica mais leve. | |
| `luz_fixa.calculando` | Calculando a luz… {p}% | status, with Cancel (`comum.cancelar`) |
| `luz_fixa.pronta` | Luz calculada: {mb} MB | |
| `luz_fixa.apagar` | Apagar luz calculada | |
| `luz_fixa.celular` | Luz calculada no celular: {mb} MB de {limite} MB | Build app panel |
| `texturas.prontas` | Texturas prontas para a placa de vídeo: {n} imagens, de {antes} MB para {depois} MB. | Console, when the background work ends (20/12); says nothing when nothing changed |
| `texturas.falhou` | Não consegui preparar as texturas em segundo plano. O jogo usa as imagens como estão. {erro} | Console, yellow |
| `problema.lightmap_old` | A luz calculada ficou velha: o cenário mudou depois do cálculo, ou a Forja passou a calcular melhor. | proposal (André); does not block Play or Build app |
| `conserto.lightmap_old` | Clique em Calcular luz de novo. | |
| `problema.lightmap_no_grid` | A luz calculada não vale para o que se move: um objeto fica claro mesmo na sombra de um objeto fixo. | shows only when something in the scene is not fixed |
| `conserto.lightmap_no_grid` | Clique em Calcular luz de novo. Se o aviso continuar, a cena é grande demais: aumente max_mb ou grid em lightmap, no forja.json. | |

### 25. Shader graph (U6, Sabrina; design `DESIGN_UNITY_PARITY.md` §3)

Block names come from `forja_core::shader_graph::KINDS` (`grafo.bloco.<kind>`), pin words from the inputs and outputs (`grafo.pino.<name>`; letters such as a, b, x, uv and rgb stay as they are).

| Key | Text | Notes |
|---|---|---|
| `grafo.aba` | Shader · {nome} | bottom panel tab |
| `grafo.novo` | Novo grafo de shader |  |
| `grafo.novo_dica` | Cria um shader de blocos em shaders/ e usa neste objeto. |  |
| `grafo.editar` | Editar grafo |  |
| `grafo.fechar` | Fechar grafo |  |
| `grafo.parametros` | Parâmetros |  |
| `grafo.blocos` | Blocos |  |
| `grafo.buscar` | Buscar bloco |  |
| `grafo.adicionar` | Adicionar bloco |  |
| `grafo.adicionar_parametro` | Adicionar parâmetro |  |
| `grafo.sem_parametros` | Nenhum parâmetro. Parâmetros viram campos no Inspetor do objeto. |  |
| `grafo.nada_encontrado` | Nenhum bloco com esse nome |  |
| `grafo.vazio` | Clique com o botão direito ou aperte Espaço para adicionar um bloco. |  |
| `grafo.pronto` | Pronto |  |
| `grafo.ver_codigo` | Ver código |  |
| `grafo.enquadrar` | Enquadrar tudo (F) |  |
| `grafo.expandir` | Expandir (⇧Espaço) |  |
| `grafo.recolher` | Recolher (⇧Espaço) |  |
| `grafo.arquivo_gerado` | Este arquivo é feito pelo grafo {nome}. Mudanças à mão se perdem na próxima vez. |  |
| `grafo.abrir_grafo` | Abrir grafo |  |
| `grafo.tipo_nao_encaixa` | {de} não entra em {para}. Use Separar. |  |
| `grafo.uma_saida` | O grafo sempre tem uma saída |  |
| `grafo.ligue_transparente` | Ligue Transparente |  |
| `grafo.nao_abriu` | Não deu para abrir o grafo {arquivo}: {erro} |  |
| `grafo.nome` | Nome | parameter name, used in scripts |
| `grafo.padrao` | Padrão | parameter default value |
| `grafo.minimo` | Mín |  |
| `grafo.maximo` | Máx |  |
| `grafo.textura.leitura` | Leitura |  |
| `grafo.textura.cor` | Cor |  |
| `grafo.textura.dado` | Dado |  |
| `grafo.textura.dado.dica` | Dado: mapas de normal e máscaras, não aparece como cor |  |
| `grafo.tipo.numero` | Número |  |
| `grafo.tipo.vec2` | Vetor 2 |  |
| `grafo.tipo.vec3` | Vetor 3 |  |
| `grafo.tipo.cor` | Cor | color or vector 4 |
| `grafo.tipo.textura` | Textura |  |
| `grafo.grupo.input` | Entrada |  |
| `grafo.grupo.parameter` | Parâmetro |  |
| `grafo.grupo.constant` | Constante |  |
| `grafo.grupo.math` | Matemática |  |
| `grafo.grupo.noise` | Ruído |  |
| `grafo.grupo.surface` | Superfície |  |
| `grafo.grupo.uv` | UV |  |
| `grafo.grupo.output` | Saída |  |
| `grafo.bloco.uv` | UV |  |
| `grafo.bloco.position` | Posição | world position |
| `grafo.bloco.normal` | Normal |  |
| `grafo.bloco.view` | Direção da câmera |  |
| `grafo.bloco.camera` | Posição da câmera |  |
| `grafo.bloco.time` | Tempo |  |
| `grafo.bloco.screen` | Posição na tela |  |
| `grafo.bloco.sun` | Sol |  |
| `grafo.bloco.ambient` | Ambiente |  |
| `grafo.bloco.vertex_color` | Cor dos pontos | color painted on the points of the mesh; white without one |
| `grafo.bloco.local` | Posição no objeto | the point before the size and the turn of the object; only for Mover pontos |
| `grafo.bloco.origin` | Lugar do objeto | only for Mover pontos |
| `grafo.bloco.wind` | Vento | wind of the scene; only for Mover pontos |
| `grafo.bloco.param_float` | Número | parameter |
| `grafo.bloco.param_color` | Cor | parameter |
| `grafo.bloco.param_vec2` | Vetor 2 | parameter |
| `grafo.bloco.param_vec3` | Vetor 3 | parameter |
| `grafo.bloco.param_vec4` | Vetor 4 | parameter |
| `grafo.bloco.texture` | Textura | parameter |
| `grafo.bloco.float` | Número fixo |  |
| `grafo.bloco.vec2` | Vetor 2 fixo |  |
| `grafo.bloco.vec3` | Vetor 3 fixo |  |
| `grafo.bloco.color` | Cor fixa |  |
| `grafo.bloco.add` | Somar |  |
| `grafo.bloco.subtract` | Subtrair |  |
| `grafo.bloco.multiply` | Multiplicar |  |
| `grafo.bloco.divide` | Dividir |  |
| `grafo.bloco.power` | Potência |  |
| `grafo.bloco.min` | Mínimo |  |
| `grafo.bloco.max` | Máximo |  |
| `grafo.bloco.mix` | Misturar | search also finds lerp |
| `grafo.bloco.clamp` | Limitar |  |
| `grafo.bloco.saturate` | Limitar 0 a 1 | saturate |
| `grafo.bloco.one_minus` | 1 − x |  |
| `grafo.bloco.negate` | Inverter sinal |  |
| `grafo.bloco.abs` | Valor absoluto |  |
| `grafo.bloco.fract` | Fração |  |
| `grafo.bloco.floor` | Piso |  |
| `grafo.bloco.sqrt` | Raiz quadrada |  |
| `grafo.bloco.sin` | Seno |  |
| `grafo.bloco.cos` | Cosseno |  |
| `grafo.bloco.smoothstep` | Suavizar |  |
| `grafo.bloco.step` | Degrau |  |
| `grafo.bloco.remap` | Remapear |  |
| `grafo.bloco.dot` | Produto escalar |  |
| `grafo.bloco.length` | Comprimento |  |
| `grafo.bloco.distance` | Distância |  |
| `grafo.bloco.normalize` | Normalizar |  |
| `grafo.bloco.split` | Separar |  |
| `grafo.bloco.combine` | Juntar |  |
| `grafo.bloco.noise` | Ruído |  |
| `grafo.bloco.random` | Aleatório |  |
| `grafo.bloco.sample_texture` | Ler textura |  |
| `grafo.bloco.fresnel` | Fresnel (borda) |  |
| `grafo.bloco.tiling_offset` | Repetir e deslocar |  |
| `grafo.bloco.panner` | Rolar com o tempo |  |
| `grafo.bloco.rotate_uv` | Girar UV |  |
| `grafo.bloco.output` | Saída |  |
| `grafo.saida.base` | Cor base |  |
| `grafo.saida.emission` | Brilho emitido |  |
| `grafo.saida.metal` | Metal |  |
| `grafo.saida.smooth` | Lisura |  |
| `grafo.saida.alpha` | Transparência |  |
| `grafo.saida.normal` | Normal |  |
| `grafo.saida.displace` | Mover pontos | moves the points of the mesh: waves, wind, a flag |
| `grafo.novo_vazio` | Vazio | new graph with only the output |
| `grafo.exemplo.water_foam` | Água com espuma |  |
| `grafo.exemplo.dissolve` | Dissolver |  |
| `grafo.exemplo.edge_light` | Luz de borda |  |
| `grafo.exemplo.scrolling_image` | Imagem rolando |  |
| `grafo.exemplo.flag` | Bandeira |  |
| `grafo.erro.bad_name` | O nome de parâmetro '{name}' não vale: use letras, números e _ |  |
| `grafo.erro.bad_color` | A cor '{color}' não vale: use #rrggbb |  |
| `grafo.erro.image_spaces` | O caminho da imagem não pode ter espaços |  |
| `grafo.erro.repeated_id` | Número de bloco repetido: {id} |  |
| `grafo.erro.unknown_kind` | O tipo de bloco '{kind}' não existe |  |
| `grafo.erro.no_output` | O grafo não tem saída. Adicione o bloco Saída. |  |
| `grafo.erro.two_outputs` | O grafo tem mais de uma saída. Deixe só uma. |  |
| `grafo.erro.missing_block` | Um fio aponta para um bloco que não existe |  |
| `grafo.erro.no_output_pin` | O bloco '{kind}' não tem a saída '{pin}' |  |
| `grafo.erro.no_input_pin` | O bloco '{kind}' não tem a entrada '{pin}' |  |
| `grafo.erro.texture_only` | Entrada '{pin}': textura só liga em Ler textura |  |
| `grafo.erro.two_wires` | A entrada '{pin}' tem mais de um fio |  |
| `grafo.erro.repeated_name` | O nome de parâmetro '{name}' está repetido |  |
| `grafo.erro.too_many_params` | Mais de {n} parâmetros. Junte alguns num vetor. |  |
| `grafo.erro.too_many_textures` | Mais de {n} texturas no mesmo shader |  |
| `grafo.erro.loop` | Os fios formam um laço: um bloco não pode ler o próprio resultado |  |
| `grafo.erro.no_value` | A saída '{pin}' não tem valor |  |
| `grafo.erro.only_pixel` | Este bloco não funciona em Mover pontos: ele só existe para as cores |  |
| `grafo.erro.only_point` | Este bloco só funciona em Mover pontos |  |
| `grafo.erro.compile` | O shader não compilou: {msg} | compiler text stays in English |
| `grafo.erro.file` | Não deu para gravar o arquivo: {msg} |  |
| `grafo.opcao.unlit` | Sem luz |  |
| `grafo.opcao.blend` | Transparente |  |
| `grafo.opcao.cutout` | Recortar | Holes where alpha is below 0.5, in the shadow too |
| `grafo.opcao.double_sided` | Dois lados |  |
| `grafo.opcao.no_shadow` | Sem sombra |  |
| `grafo.opcao.reach` | Alcance | how far a point can go, in meters; shows with Mover pontos |
| `grafo.opcao.reach_dica` | Até onde um ponto pode ir. Passando disso, o objeto pode sumir perto da borda da tela. |  |
| `grafo.pino.seconds` | segundos |  |
| `grafo.pino.direction` | direção |  |
| `grafo.pino.color` | cor |  |
| `grafo.pino.texture` | textura |  |
| `grafo.pino.scale` | escala |  |
| `grafo.pino.power` | potência |  |
| `grafo.pino.tiling` | repetir |  |
| `grafo.pino.offset` | deslocar |  |
| `grafo.pino.speed` | velocidade |  |
| `grafo.pino.center` | centro |  |
| `grafo.pino.degrees` | graus |  |
| `grafo.pino.edge` | limite |  |
| `grafo.pino.lo` | mín |  |
| `grafo.pino.hi` | máx |  |
| `grafo.pino.in_min` | de mín |  |
| `grafo.pino.in_max` | de máx |  |
| `grafo.pino.out_min` | para mín |  |
| `grafo.pino.out_max` | para máx |  |
| `grafo.pino.out` | saída |  |
| `grafo.pino.normal` | normal |  |

## 17. What changes compared to today (summary for the review)

- Symbols used as icons go away: `⮪ ⮫ ⟲ ✨ ▶ ■ ⏸ ✖` and the "+" inside button texts.
- "Objetos" → "Hierarquia"; "Atividade" → "Console"; "Conectar IA" → "IA" (panel).
- "Problemas (n)" → "Problemas" with a Badge.
- English placeholders ("coin, enemy") → Portuguese.
- Context menu with the shortcut aligned by the `Menu` component, no manual spaces ("Duplicar   ⌘D").
- Engine messages without accents only show through the translation in §14.
- Brasa 2: section headers stay in normal case in the catalog ("Hierarquia", "Transformação"); the section component puts them in uppercase (with accents: "TRANSFORMAÇÃO"). No repeated title: the tab already says the name.

## 24. Engine and CLI sentences (`cli.*`, Fernanda, 2026-12-18)

The engine and the CLI write in English (data files, project settings, rename, files, history, build steps and
signing). The editor shows them in Portuguese through these keys: **the English of each key is the exact sentence
the engine writes**, with `{name}` where a value goes (file, number, name). Values named `erro`, `motivo`, `depois`
or `tipo` are sentences too and get translated as well. A sentence that is not here shows as the engine wrote it.
When the engine changes a sentence, change the English here too (test `engine::tests` in `forja_editor`).

| Key | Text |
|---|---|
| `cli.dados.tipo_texto` | texto |
| `cli.dados.tipo_numero` | número |
| `cli.dados.tipo_inteiro` | número inteiro |
| `cli.dados.tipo_sim_nao` | true ou false |
| `cli.dados.tipo_lista` | lista |
| `cli.dados.tipo_objeto` | objeto |
| `cli.dados.json` | JSON inválido: {erro} |
| `cli.dados.json_conserto` | Confira vírgulas, aspas e chaves perto desta linha |
| `cli.dados.regra` | regra inválida: {erro} |
| `cli.dados.nome` | nome '{n}' inválido |
| `cli.dados.nome_conserto` | Use letras, números, _ ou - no nome do arquivo |
| `cli.dados.regra_sem_arquivo` | regra para '{nome}', mas data/{nome}.json não existe |
| `cli.dados.regra_sem_arquivo_conserto` | Crie o arquivo ou apague a regra |
| `cli.dados.quis_dizer` | Você quis dizer '{c}'? |
| `cli.dados.quis_dizer_aspas` | Você quis dizer "{c}"? |
| `cli.dados.ref_sem_arquivo` | '{nome}.{campo}' aponta para '{r}', mas data/{r}.json não existe |
| `cli.dados.ref_sem_arquivo_conserto` | Crie o arquivo ou corrija o ref |
| `cli.dados.min_max` | '{nome}.{campo}': min ({a}) maior que max ({b}) |
| `cli.dados.min_max_conserto` | Troque os dois de lugar |
| `cli.dados.nao_tabela` | não é uma tabela |
| `cli.dados.nao_tabela_conserto` | Use uma lista de objetos, cada um com o campo '{campo}', ou um objeto em que cada chave é o id de um item |
| `cli.dados.id_repetido` | id '{id}' repetido (a primeira vez na linha {linha}) |
| `cli.dados.id_repetido_conserto` | Cada item precisa de um id diferente |
| `cli.dados.item_nao_objeto` | item {i} não é um objeto |
| `cli.dados.item_nao_objeto_conserto` | Cada item da lista é um objeto entre { } |
| `cli.dados.item_sem_id` | item {i} sem '{campo}' |
| `cli.dados.item_sem_id_conserto` | Dê um id em texto a cada item, no campo '{campo}' |
| `cli.dados.falta` | {item}: falta '{campo}' |
| `cli.dados.falta_conserto` | Todo item precisa de '{campo}' |
| `cli.dados.tipo_errado` | {item}: '{campo}' precisa ser {tipo}, está {v} |
| `cli.dados.tipo_errado_conserto` | Troque por um valor do tipo {tipo} |
| `cli.dados.abaixo` | {item}: '{campo}' = {n}, abaixo do mínimo {m} |
| `cli.dados.abaixo_conserto` | Use {m} ou mais |
| `cli.dados.acima` | {item}: '{campo}' = {n}, acima do máximo {m} |
| `cli.dados.acima_conserto` | Use {m} ou menos |
| `cli.dados.nao_aceito` | {item}: '{campo}' = {v} não é um dos valores aceitos |
| `cli.dados.nao_aceito_conserto` | Use um de: {lista} |
| `cli.dados.ref_nao_texto` | {item}: '{campo}' precisa ser um id de {r} (texto), está {x} |
| `cli.dados.ref_nao_texto_conserto` | Use o id em texto |
| `cli.dados.ref_ruim` | {item}: '{campo}' aponta para '{t}', que não existe em data/{r}.json |
| `cli.dados.ref_ruim_conserto` | Use um id de data/{r}.json |
| `cli.dados.mais` | mais {n} problemas neste arquivo |
| `cli.dados.mais_conserto` | Corrija os de cima e confira de novo |
| `cli.projeto.id_dois_trechos` | precisa de pelo menos dois trechos separados por ponto |
| `cli.projeto.id_longo` | longo demais (no máximo 150 letras) |
| `cli.projeto.id_trecho_vazio` | tem um trecho vazio (dois pontos seguidos ou ponto na ponta) |
| `cli.projeto.id_comeco` | o trecho '{p}' precisa começar com letra minúscula |
| `cli.projeto.id_letra` | o trecho '{p}' tem '{c}'; use só letras minúsculas e números |
| `cli.projeto.id_reservada` | '{p}' é palavra reservada e o Android não aceita |
| `cli.projeto.nome_vazio` | o nome está vazio |
| `cli.projeto.nome_vazio_conserto` | Dê um nome ao jogo, como 'Meu Jogo' |
| `cli.projeto.nome_longo` | nome longo demais (mais de 50 letras) |
| `cli.projeto.nome_longo_conserto` | Use um nome curto: embaixo do ícone cabem cerca de 12 letras |
| `cli.projeto.id_invalido` | id do pacote '{id}' inválido: {motivo} |
| `cli.projeto.id_invalido_conserto` | Use o formato com.estudio.jogo: letras minúsculas, números e pontos, sem palavras reservadas como new ou class |
| `cli.projeto.versao` | versão '{v}' inválida |
| `cli.projeto.versao_conserto` | Use números separados por ponto, como 1.0 ou 1.2.3 (até 2099.999.999) |
| `cli.projeto.cena_inicial` | a cena inicial '{cena}' não existe |
| `cli.projeto.cena_inicial_conserto` | Escolha uma das cenas da pasta scenes |
| `cli.projeto.idioma` | idioma base '{codigo}' inválido |
| `cli.projeto.idioma_conserto` | Use o código do idioma, como pt, en ou es |
| `cli.projeto.idioma_sem_arquivo` | o idioma base '{codigo}' não tem idiomas/{arquivo}.json |
| `cli.projeto.idioma_sem_arquivo_conserto` | Crie esse arquivo ou escolha um idioma que exista na pasta idiomas |
| `cli.projeto.icone_sumiu` | ícone '{icone}' não encontrado dentro do projeto |
| `cli.projeto.icone_sumiu_conserto` | Coloque um PNG na pasta images e escolha ele de novo |
| `cli.projeto.icone_png` | '{icone}' não é um PNG |
| `cli.projeto.icone_png_conserto` | Exporte o ícone como PNG |
| `cli.projeto.icone_quadrado` | ícone {w}x{h} não é quadrado |
| `cli.projeto.icone_quadrado_conserto` | Use uma imagem quadrada, de preferência 1024x1024 |
| `cli.projeto.icone_pequeno` | ícone pequeno demais ({w}x{h}) |
| `cli.projeto.icone_pequeno_conserto` | Use pelo menos 512x512; o ideal é 1024x1024 |
| `cli.renomear.vazio` | O nome não pode ficar vazio. |
| `cli.renomear.caractere` | O nome não pode ter o caractere {c}. |
| `cli.renomear.sumiu` | O objeto "{nome}" não existe. |
| `cli.renomear.repetido` | Já existe um objeto chamado "{nome}". Escolha outro nome. |
| `cli.historico.abrir` | não consegui abrir {arquivo}: {erro} |
| `cli.historico.mudanca_sumiu` | a mudança {n} não está no histórico |
| `cli.historico.mudou_depois` | mudou depois desta mudança; desfaça primeiro as mais novas |
| `cli.historico.cena` | a cena '{cena}' {depois} |
| `cli.historico.script` | o script '{arquivo}' {depois} |
| `cli.historico.nao_gravou` | o histórico não gravou a volta |
| `cli.historico.ja_desfeita` | a mudança {n} não está no histórico ou já foi desfeita |
| `cli.arquivos.nome` | nome inválido '{nome}': use letras, números, _ ou - |
| `cli.arquivos.ja_existe` | já existe {arquivo} |
| `cli.arquivos.cena_existe` | a cena '{nome}' já existe |
| `cli.arquivos.nao_arquivo` | '{arquivo}' não é um arquivo |
| `cli.arquivos.so_pastas` | só arquivos dentro das pastas do projeto |
| `cli.arquivos.nao_existe` | '{arquivo}' não existe |
| `cli.arquivos.pasta_do_projeto` | a pasta {arquivo} faz parte do projeto |
| `cli.arquivos.cena_inicial` | '{cena}' é a cena inicial; escolha outra cena inicial antes |
| `cli.arquivos.mover` | não consegui mover {arquivo}: {erro} |
| `cli.arquivos.fora_lixeira` | não está na lixeira |
| `cli.arquivos.lixeira_invalida` | caminho da lixeira inválido |
| `cli.arquivos.outro_existe` | já existe outro {arquivo} |
| `cli.ops.caminho` | caminho inválido: '{arquivo}'. Use um caminho relativo dentro do projeto |
| `cli.ops.ler` | não consegui ler {arquivo}: {erro} |
| `cli.ops.gravar` | não consegui gravar {arquivo}: {erro} |
| `cli.ops.sem_id` | item {i}: falta o campo "id" |
| `cli.ops.objeto` | objeto '{id}': {erro} |
| `cli.ops.objeto_sumiu` | objeto '{id}' não existe |
| `cli.ops.projeto_existe` | já existe um projeto em {pasta} |
| `cli.idiomas.texto` | "{chave}" precisa ser texto, veio {v} |
| `cli.idiomas.codigo` | código de idioma inválido: '{codigo}'. Use como pt, en, es ou pt-br |
| `cli.idiomas.chave_vazia` | chave vazia |
| `cli.tempo_real.porta` | tempo real: não consegui abrir a porta local: {erro} |
| `cli.tempo_real.endereco` | endereço vazio |
| `cli.tempo_real.outro` | não é o editor da Forja: {erro} |
| `cli.build.could_not_run` | {what}: não deu para rodar ({erro}) |
| `cli.build.failed` | {what} falhou: {a} |
| `cli.build.the_store_package_does_not` | O pacote da loja não abre no modo de teste. Use o alvo android. |
| `cli.build.open_the_project_in_the` | Abra o projeto no editor (ou rode `forja live`) para o celular receber as mudanças ao vivo. |
| `cli.build.warning` | aviso: {motivo} |
| `cli.build.opening_the_game_on_the` | Abrindo o jogo no celular |
| `cli.build.change_something_in_the_editor` | Mude algo no editor: a cena e os scripts mudam no celular na hora. |
| `cli.build.preparing_the_test_app_only` | Preparando o app de teste (só na primeira vez ou quando o motor muda) |
| `cli.build.the_test_app_was_not` | o app de teste não gerou: {motivo} |
| `cli.build.the_build_finished_without_an` | o build terminou sem APK. Abra o registro do build para ver o motivo |
| `cli.build.looking_for_the_android_emulator` | Procurando o emulador Android |
| `cli.build.installing_the_test_app_on` | Instalando o app de teste no emulador |
| `cli.build.install_the_test_app` | instalar o app de teste |
| `cli.build.connecting_the_app_to_the` | Ligando o app ao editor |
| `cli.build.connect_the_app_to_the` | ligar o app ao editor |
| `cli.build.open_the_game` | abrir o jogo |
| `cli.build.opening_the_game_on_the_2` | Abrindo o jogo no emulador |
| `cli.build.change_something_in_the_editor_2` | Mude algo no editor: cena, scripts, imagens e sons chegam ao emulador na hora. |
| `cli.build.the_test_app_is_not` | O app de teste não está instalado. Clique em Ver no celular. |
| `cli.build.no_android_emulator_is_running` | Nenhum emulador Android ligado e o emulador do SDK não foi encontrado. Rode: forja doctor android |
| `cli.build.no_emulator_has_been_created` | Nenhum emulador criado. No Android Studio: Device Manager > Create Virtual Device. |
| `cli.build.starting_the_emulator_it_can` | Ligando o emulador {avd} (pode levar um minuto) |
| `cli.build.start_the_emulator` | ligar o emulador: {erro} |
| `cli.build.waiting_for_the_emulator_to` | Esperando o emulador {avd} terminar de ligar |
| `cli.build.the_emulator_did_not_finish` | O emulador {avd} não terminou de iniciar em 4 minutos. Feche-o e clique em Ver no celular de novo. |
| `cli.build.no_iphone_simulator_is_installed` | Nenhum simulador de iPhone instalado. No Xcode: Settings > Components. |
| `cli.build.starting_the_simulator` | Ligando o simulador {name} |
| `cli.build.start_the_simulator` | ligar o simulador |
| `cli.build.looking_for_the_iphone_simulator` | Procurando o simulador de iPhone |
| `cli.build.installing_on_the_simulator` | Instalando no simulador |
| `cli.build.install_the_app` | instalar o app |
| `cli.build.to_see_the_iphone_on` | Para ver o iPhone na tela, instale o Simulator no Xcode (Settings > Components). O jogo já está rodando no simulador, sem janela. |
| `cli.build.an_editor_or_forja_live` | Já tem um editor (ou forja live) aberto neste projeto, na porta {port}. Feche-o ou use esse. |
| `cli.build.leave_this_open_in_another` | Deixe aberto. Em outra janela: forja device android (ou ios_simulator). |
| `cli.build.failed_2` | {cmd} falhou |
| `cli.build.installed` | {t} instalado |
| `cli.build.not_installed` | {t} não instalado |
| `cli.build.rust_target` | Alvo do Rust |
| `cli.build.in_the_engine_folder_rustup` | Na pasta da engine: rustup target add {t} |
| `cli.build.nothing_in` | nada em {a} |
| `cli.build.install_android_studio_and_the` | Instale o Android Studio e o Android SDK pelo SDK Manager, ou defina ANDROID_HOME |
| `cli.build.android_platform` | Plataforma Android |
| `cli.build.not_installed_gradle_tries_to` | não instalada; o Gradle tenta baixar sozinho |
| `cli.build.no_ndk_found` | nenhum NDK encontrado |
| `cli.build.java_needs_17_or_newer` | Java {motivo}; precisa do 17 ou mais novo |
| `cli.build.java_not_found_in` | Java não encontrado em {a} |
| `cli.build.install_android_studio_it_comes` | Instale o Android Studio (já traz o Java) ou defina JAVA_HOME com um JDK 17+ |
| `cli.build.adb_install_on_a_device` | adb (instalar no aparelho) |
| `cli.build.android_emulator` | Emulador Android |
| `cli.build.virtual_device` | aparelho virtual: {l} |
| `cli.build.no_virtual_device` | nenhum aparelho virtual |
| `cli.build.android_studio_device_manager_create` | Android Studio > Device Manager > criar um aparelho virtual |
| `cli.build.the_ios_app_can_only` | o app de iOS só pode ser gerado num Mac |
| `cli.build.use_a_mac_with_xcode` | Use um Mac com Xcode |
| `cli.build.only_the_command_line_tools` | só as Command Line Tools ({p}) |
| `cli.build.install_xcode_from_the_app` | Instale o Xcode pela App Store e rode: sudo xcode-select -s /Applications/Xcode.app |
| `cli.build.ios_simulator_sdk` | SDK do simulador iOS |
| `cli.build.open_xcode_settings_components_and` | Abra o Xcode > Settings > Components e instale a plataforma iOS |
| `cli.build.simulator_open` | Simulador aberto |
| `cli.build.simulator_s_running` | {booted} simulador(es) ligado(s) |
| `cli.build.open_the_simulator_app_xcode` | Abra o app Simulator (Xcode > Open Developer Tool > Simulator) |
| `cli.build.install_rust_https_rustup_rs` | Instale o Rust (https://rustup.rs) e, na pasta da engine, rode: rustup show |
| `cli.build.extra_pack_mb_files_copied` | pacote extra '{a}' ({b}): {c} MB, {d} arquivos copiados, {f} iguais |
| `cli.build.extra_packs_mb_in_total` | Pacotes extras: {a}, {b} MB no total |
| `cli.build.checking_scenes_and_scripts` | Conferindo cenas e scripts |
| `cli.build.nothing_changed_since_the_last` | nada mudou desde o último build: o mesmo arquivo, sem compilar nem montar de novo |
| `cli.build.fast_path_did_not_work` | caminho rápido não deu ({erro}); montando com o Gradle |
| `cli.build.building_with_gradle` | montando com o Gradle: {motivo} |
| `cli.build.checking_the_tools_on_this` | Conferindo as ferramentas do computador |
| `cli.build.compiling_the_game_for_ios` | Compilando o jogo para iOS (a primeira vez leva alguns minutos) |
| `cli.build.compile_for_ios` | compilar para iOS |
| `cli.build.packaging_the_app_with_the` | Montando o app com os arquivos do jogo |
| `cli.build.game_files_copied_unchanged_deleted` | arquivos do jogo: {a} copiados, {b} iguais, {c} apagados |
| `cli.build.signing_for_the_simulator` | Assinando para o simulador |
| `cli.build.sign_for_the_simulator` | assinar para o simulador |
| `cli.build.preparing_the_android_project_with` | Preparando o projeto Android com os arquivos do jogo |
| `cli.build.native_android_files_placed_over` | native/android: {a} arquivos por cima do que o Forja gerou |
| `cli.build.rust_target_for` | Alvo do Rust para {a} |
| `cli.build.not_installed_2` | não instalado |
| `cli.build.building_an_unsigned_aab_for` | Montando o AAB sem assinatura, só para prova local (Gradle) |
| `cli.build.building_the_signed_aab_for` | Montando o AAB assinado para a Play (Gradle) |
| `cli.build.building_the_apk_gradle` | Montando o APK (Gradle) |
| `cli.build.build_the_aab` | montar o AAB |
| `cli.build.build_the_apk` | montar o APK |
| `cli.build.gradle_finished_without_making_the` | o Gradle terminou sem gerar o AAB |
| `cli.build.unsigned_aab_only_for_local` | AAB sem assinatura: só para prova local com o bundletool; a Play não aceita. |
| `cli.build.gradle_finished_without_making_the_2` | o Gradle terminou sem gerar o APK |
| `cli.build.upload_the_aab_in_the` | Envie o .aab na Play Console (teste interno). O Forja não publica sozinho. |
| `cli.build.android_ndk_not_found_run` | NDK do Android não encontrado. Rode: forja doctor android |
| `cli.build.compiling_the_game_for_android` | Compilando o jogo para Android (a primeira vez leva alguns minutos) |
| `cli.build.compile_for_android` | compilar para Android |
| `cli.build.updating_the_game_files` | Atualizando os arquivos do jogo |
| `cli.build.replacing_what_changed_inside_the` | Trocando o que mudou dentro do APK e assinando |
| `cli.build.no_gradle_game_files_replaced` | sem Gradle: {a} arquivos do jogo trocados{b} |
| `cli.build.warning_could_not_make_the` | aviso: não deu para gerar o ícone {px}x{px} de {a} ({erro}); o app fica com o ícone padrão |
| `cli.build.build_failed` | montar falhou |
| `cli.build.forja_signing_keystore_path_outside` | forja signing --keystore /caminho/fora/do/projeto/upload.jks --alias upload (para {bundle}) |
| `cli.build.does_not_exist` | {a} não existe |
| `cli.build.no_upload_key_saved` | nenhuma chave de envio registrada |
| `cli.build.android_upload_key` | Chave de envio do Android |
| `cli.build.save_the_key_it_stays` | Registre a chave (fica fora do projeto): {set}. No CI: FORJA_ANDROID_KEYSTORE com o caminho da chave decodificada |
| `cli.build.key_name_alias` | Nome (alias) da chave |
| `cli.build.not_set` | não informado |
| `cli.build.set_the_alias_on_ci` | Informe o alias: {set}. No CI: FORJA_ANDROID_KEY_ALIAS |
| `cli.build.key_password` | Senha da chave |
| `cli.build.not_found_in_the_macos` | não achada no Chaves do macOS nem em FORJA_ANDROID_STORE_PASSWORD |
| `cli.build.save_the_password_in_project` | Guarde a senha em Configurações do projeto > Assinatura, ou no Terminal (ele pergunta, nada fica no histórico): security add-generic-password -s {keychain_android} -a {bundle} -w |
| `cli.build.saving_the_password_only_works` | guardar a senha só funciona no macOS. No Linux e no CI, use a variável FORJA_ANDROID_STORE_PASSWORD |
| `cli.build.the_password_is_empty_type` | A senha está vazia. Digite a senha da chave |
| `cli.build.the_password_has_a_line` | A senha tem quebra de linha. Digite tudo numa linha só |
| `cli.build.the_macos_keychain_did_not` | o Chaves do macOS não guardou a senha ({a}) |
| `cli.build.no_details` | sem detalhe |
| `cli.build.the_macos_keychain_did_not_2` | o Chaves do macOS não guardou a senha |
| `cli.build.apple_team_id` | Team ID da Apple |
| `cli.build.copy_it_from_developer_apple` | Copie em developer.apple.com > Membership (10 letras e números) |
| `cli.build.does_not_look_like_a` | {t} não parece um Team ID |
| `cli.build.it_has_10_capital_letters` | São 10 letras maiúsculas e números, como A1B2C3D4E5 |
| `cli.build.api_key_p8` | Chave da API (.p8) |
| `cli.build.download_the_key_in_app` | Baixe a chave em App Store Connect > Usuários e acesso > Integrações e guarde fora do projeto |
| `cli.build.check_the_path_of_the` | Confira o caminho do arquivo AuthKey_XXXX.p8 |
| `cli.build.is_inside_the_project` | está dentro do projeto |
| `cli.build.move_the_p8_outside_the` | Mova o .p8 para fora do projeto (iria para o repositório) |
| `cli.build.copy_it_from_app_store` | Copie em App Store Connect > Usuários e acesso > Integrações (um UUID) |
| `cli.build.does_not_look_like_an` | {t} não parece um Issuer ID |
| `cli.build.it_is_a_uuid_like` | É um UUID, como 57246542-96fe-1a63-e053-0824d011072a |
| `cli.build.it_shows_next_to_the` | Aparece ao lado da chave em Integrações (10 letras e números) |
| `cli.build.does_not_look_like_a_2` | {t} não parece um Key ID |
| `cli.build.it_has_10_capital_letters_2` | São 10 letras maiúsculas e números |
| `cli.build.cannot_be_inside_the_project` | {what} não pode ficar dentro do projeto (iria para o repositório). Guarde fora, como em ~/chaves/ |
| `cli.build.the_upload_key` | a chave de envio |
| `cli.build.the_apple_api_key` | a chave da API da Apple |
| `cli.build.pack_has_google_play_accepts` | pacote '{a}' tem {b}; a Play aceita até {c} por pacote: divida as pastas em dois pacotes |
| `cli.build.the_base_app_has_google` | o app base fica com {a}; a Play aceita até {b}: mande mais pastas para pacotes |
| `cli.build.the_base_app_and_install` | app base e pacotes de instalação somam {a}; a Play aceita até {b}: passe pacotes para fast_follow ou on_demand |
| `cli.build.fast_follow_and_on_demand` | pacotes fast_follow e on_demand somam {a}; a Play aceita até {b}: tire pastas dos pacotes |
| `cli.build.extra_packs_google_play_accepts` | {a} pacotes extras; a Play aceita até {play_packs} |
| `cli.build.merge_folders_into_fewer_packs` | Junte pastas em menos pacotes |
| `cli.build.pack_has_an_invalid_name` | pacote '{a}' com nome inválido |
| `cli.build.use_lowercase_letters_digits_and` | Use letras minúsculas, números e _, começando por letra, como cenario_2 (não app nem base) |
| `cli.build.no_project_folder_to_save_the_probe` | sem pasta de projeto para gravar o reflexo |
| `cli.build.the_object_has_no_reflection_probe` | o objeto não tem reflexo do lugar (ou a qualidade está baixa) |
| `cli.build.the_probe_uses_ready_made_faces_nothing_to_calculate` | o reflexo usa faces prontas: nada para calcular |
| `cli.build.compiling_the_game_for_mac` | Compilando o jogo para Mac (a primeira vez leva alguns minutos) |
| `cli.build.compiling_the_game_for_windows` | Compilando o jogo para Windows (a primeira vez leva alguns minutos) |
| `cli.build.compiling_the_game_for_linux` | Compilando o jogo para Linux (a primeira vez leva alguns minutos) |
| `cli.build.compiling_the_game_for_the_web` | Compilando o jogo para a Web (a primeira vez leva alguns minutos) |
| `cli.build.packaging_the_mac_app_with` | Montando o app de Mac com os arquivos do jogo |
| `cli.build.packaging_the_windows_game_with` | Montando o jogo para Windows com os arquivos do jogo |
| `cli.build.packaging_the_linux_game_with` | Montando o jogo para Linux com os arquivos do jogo |
| `cli.build.packaging_the_web_page_with` | Montando a página Web com os arquivos do jogo |
| `cli.build.signing_for_this_mac_no` | Assinando para este Mac (sem certificado) |
| `cli.build.failed_colon` | {what} falhou: |
| `cli.build.compile_for_mac` | compilar para Mac |
| `cli.build.compile_for_windows` | compilar para Windows |
| `cli.build.compile_for_linux` | compilar para Linux |
| `cli.build.compile_for_the_web` | compilar para a Web |
| `cli.build.join_apple_silicon_and_intel` | juntar Apple Silicon e Intel |
| `cli.build.sign_the_mac_app` | assinar o app de Mac |
| `cli.build.compress_the_game_folder` | compactar a pasta do jogo |
| `cli.build.prepare_the_webassembly` | preparar o WebAssembly |
| `cli.build.warning_could_not_make_the_mac` | aviso: não deu para gerar o ícone do Mac de {a} ({erro}); o app fica com o ícone padrão |
| `cli.build.wasm_opt_mb_to_mb` | wasm-opt: de {a} MB para {b} MB |
| `cli.build.warning_wasm_opt_failed_the` | aviso: o wasm-opt falhou; a página fica com o arquivo maior |
| `cli.build.wasm_opt_not_found_the` | wasm-opt não encontrado: a página funciona, só com um download maior |
| `cli.build.built_in_s_mb` | gerado em {s} s, {mb} MB |
| `cli.build.done` | Pronto |
| `cli.build.rust_target_for_the_other_mac` | Alvo do Rust para o outro processador do Mac (opcional: um app só para Apple Silicon e Intel) |
| `cli.build.zig_linker` | zig (ligador) |
| `cli.build.mingw_w64_linker` | mingw-w64 (ligador) |
| `cli.build.linux_sound_library_libasound2_dev` | Biblioteca de som do Linux (libasound2-dev) |
| `cli.build.sound_library_libasound2_dev` | Biblioteca de som (libasound2-dev) |
| `cli.build.wasm_opt_optional_smaller_download` | wasm-opt (opcional: download menor) |
| `cli.build.test_mode_is_for_phones` | O modo de teste é para celular: use o alvo android. Para testar o jogo neste computador, use o Jogar do editor ou `forja play`. |
| `cli.build.pack_is_repeated` | pacote '{a}' repetido |
| `cli.build.give_each_pack_a_different` | Dê um nome diferente a cada pacote |
| `cli.build.pack_has_no_folders` | pacote '{a}' sem pastas |
| `cli.build.list_the_game_folders_that` | Liste as pastas do jogo que vão nele, como models/cidade |
| `cli.build.pack_folder_cannot_go_in` | pacote '{a}': pasta '{f}' não pode ir num pacote |
| `cli.build.use_a_game_file_folder` | Use uma pasta de arquivos do jogo, como models/cidade, images/fase2 ou sounds/musicas (cenas e scripts ficam no app base) |
| `cli.build.pack_folder_does_not_exist` | pacote '{a}': a pasta '{f}' não existe |
| `cli.build.create_the_folder_or_remove` | Crie a pasta ou tire ela da lista |
| `cli.build.folder_is_in_two_packs` | pasta '{f}' em dois pacotes |
| `cli.build.put_each_folder_in_only` | Cada pasta vai num pacote só |
| `cli.build.not_found_inside_the_project` | '{rel}' não encontrado dentro do projeto |
| `cli.build.is_not_a_png` | '{rel}' não é um PNG |
| `cli.build.invalid_color` | cor '{a}' inválida |
| `cli.build.use_rrggbb_like_101113` | Use #rrggbb, como #101113 |
| `cli.build.splash_image` | imagem da abertura: {motivo} |
| `cli.build.put_a_png_in_the` | Coloque um PNG na pasta images e use o caminho dele, como images/logo.png |
| `cli.build.invalid_language` | idioma '{lang}' inválido |
| `cli.build.use_the_language_code_like` | Use o código do idioma, como en, es ou pt-BR |
| `cli.build.name_in_is_empty_or` | nome em '{lang}' vazio ou com mais de 50 letras |
| `cli.build.use_a_short_name_google` | Use um nome curto; a Play aceita até 30 letras no título |
| `cli.build.min_sdk_is_outside_26` | min_sdk {a} fora de 26 a {b} |
| `cli.build.use_26_android_8_or` | Use 26 (Android 8) ou mais, até o target_sdk |
| `cli.build.target_sdk_is_outside_34` | target_sdk {a} fora de 34 a 36 |
| `cli.build.use_36_google_play_asks` | Use 36: a Play pede uma API recente |
| `cli.build.no_architecture_in_abis` | nenhuma arquitetura em abis |
| `cli.build.use_at_least_arm64_v8a` | Use pelo menos arm64_v8a |
| `cli.build.repeated_architecture_in_abis` | arquitetura repetida em abis |
| `cli.build.list_each_one_only_once` | Liste cada uma uma vez só |
| `cli.build.invalid_permission` | permissão '{p}' inválida |
| `cli.build.use_the_short_name_like` | Use o nome curto, como VIBRATE, ou o completo, como com.google.android.gms.permission.AD_ID |
| `cli.build.invalid_feature` | recurso '{a}' inválido |
| `cli.build.use_the_android_name_like` | Use o nome do Android, como android.hardware.camera |
| `cli.build.invalid_meta_data` | meta_data '{k}' inválido |
| `cli.build.use_letters_digits_and_dots` | Use letras, números, _ e pontos, como com.google.android.gms.ads.APPLICATION_ID |
| `cli.build.deep_link_with_invalid_scheme` | deep link com esquema '{a}' inválido |
| `cli.build.use_https_or_your_own` | Use https ou um esquema próprio em minúsculas, como meujogo |
| `cli.build.auto_verify_only_works_for` | auto_verify só vale para https com host |
| `cli.build.use_scheme_https_and_a` | Use scheme https e host, como meujogo.com |
| `cli.build.invalid_library` | biblioteca '{d}' inválida |
| `cli.build.use_group_name_version_like` | Use grupo:nome:versão, como com.google.android.play:review:2.0.2 |
| `cli.build.invalid_min_ios` | min_ios '{a}' inválido |
| `cli.build.use_15_0_or_higher` | Use 15.0 ou mais, como 16.0 |
| `cli.build.no_device_in_devices` | nenhum aparelho em devices |
| `cli.build.use_iphone_ipad_or_both` | Use iphone, ipad ou os dois |
| `cli.build.unknown_permission_in_usage` | permissão '{k}' desconhecida em usage |
| `cli.build.use_one_of_these` | Use uma destas: {a} |
| `cli.build.reason_for_is_too_short` | motivo de '{k}' curto demais |
| `cli.build.tell_the_player_why_the` | Explique para a pessoa por que o jogo precisa disso; a Apple recusa motivo vago |
| `cli.build.invalid_scheme` | esquema '{s}' inválido |
| `cli.build.use_lowercase_letters_digits_or` | Use letras minúsculas, números, +, . ou -, como meujogo |
| `cli.build.unknown_background_mode` | modo em segundo plano '{motivo}' desconhecido |
| `cli.build.info_plist_cannot_change` | info_plist não pode trocar '{k}' |
| `cli.build.this_key_comes_from_another` | Essa chave sai de outro campo do forja.json (nome, versão, ícone, usage, url_schemes...) |
| `cli.build.invalid_key_in_info_plist` | chave '{k}' inválida em info_plist |
| `cli.build.use_the_info_plist_key` | Use o nome da chave do Info.plist, como GADApplicationIdentifier |
| `cli.build.is_null` | '{k}' tem null |
| `cli.build.info_plist_has_no_null` | O Info.plist não tem null; tire o campo ou use texto, número, true/false, lista ou objeto |
| `cli.build.phone_services_in_the_app` | serviços do celular no app: {a} |
| `cli.build.phone_services_nothing_changed` | serviços do celular: nada mudou desde o último build |
| `cli.build.compiling_the_phone_services` | Compilando os serviços do celular (na primeira vez, baixa as bibliotecas deles) |
| `cli.build.download_the_libraries_of_the_phone` | baixar as bibliotecas dos serviços do celular |
| `cli.build.compile_the_phone_services` | compilar os serviços do celular |
| `cli.build.make_the_phone_services_smaller` | diminuir os serviços do celular (strip) |
| `cli.build.name_the_phone_services` | dar nome aos serviços do celular |
| `cli.build.sign_what_goes_inside_the_app` | assinar o que vai dentro do app (codesign) |
| `cli.build.notifications_sent_by_a_server` | os avisos enviados por um servidor (Firebase Cloud Messaging) ainda não funcionam; os que o jogo agenda com notify() funcionam |
| `cli.build.the_game_saves_pictures_in_the` | o jogo guarda fotos na galeria, e o iPhone diz o motivo ao jogador. Escreva o motivo em ios.usage.photos_add, no idioma do jogo; por enquanto o app vai com um motivo geral |
| `cli.build.firebase_file` | Arquivo do Firebase |
| `cli.build.is_for_not_for` | {a} é de {b}, não de {c} |
| `cli.build.has_no_android_app` | {a} não tem nenhum app Android |
| `cli.build.has_no_bundle_id` | {a} não tem o BUNDLE_ID de um app |
| `cli.build.in_the_firebase_console_add_an_android` | No console do Firebase, adicione um app Android com o nome do pacote {a}, baixe o google-services.json e ponha em {b} |
| `cli.build.in_the_firebase_console_add_an_apple` | No console do Firebase, adicione um app da Apple com o ID do pacote {a}, baixe o GoogleService-Info.plist e ponha em {b} |
| `cli.build.xcode_needs_or_newer` | Xcode {a}; precisa do {b} ou mais novo |
| `cli.script.inside` | dentro de {f}(): {motivo} |
| `cli.script.does_not_take_value_s` | {name} não recebe {args} valor(es) desse tipo. Use {a} |
| `cli.script.the_function_does_not_exist` | a função {name} não existe. Quis dizer {n}? |
| `cli.script.the_function_does_not_exist_2` | a função {name} não existe (nem no script, nem na API da Forja) |
| `cli.script.the_variable_does_not_exist` | a variável '{v}' não existe aqui. Crie com let {v} = ... ou guarde em this.{v} para usar em outra função |
| `cli.script.the_field_does_not_exist` | o campo '{p}' não existe |
| `cli.script.this_does_not_exist_here` | this não existe aqui. Para usar this dentro de outra função do script, chame com this na frente: this.minha_função() |
| `cli.script.expected_got` | esperava {tipo}, veio {tipo_b} |
| `cli.script.division_by_zero` | divisão por zero |
| `cli.script.the_list_has_item_s` | a lista tem {n} item(ns) e o índice {i} está fora |
| `cli.script.the_key_does_not_exist` | a chave {i} não existe |
| `cli.script.the_script_took_too_long` | o script demorou demais neste quadro (loop sem fim?) e foi parado |
| `cli.script.a_function_called_itself_too` | uma função chamou a si mesma vezes demais e foi parada |
| `cli.script.too_big` | {what} grande demais |
| `cli.script.a_text_is_too_long` | um texto ficou longo demais (o máximo é 65.536 letras; uma com acento conta como 2). Confira o loop que aumenta esse texto, ou divida em uma lista de textos |
| `cli.script.a_list_is_too_long` | uma lista ficou longa demais (o máximo é 1.000.000 de itens, com os das listas dentro dela). Confira o loop que aumenta essa lista, ou divida em partes |
| `cli.script.a_map_is_too_big` | um mapa ficou grande demais (o máximo é 1.000.000 de campos, com os dos mapas dentro dele). Confira o loop que aumenta esse mapa, ou divida em partes |
| `cli.script.too_much_text_inside` | uma lista ou um mapa tem texto demais dentro (o máximo é 4.000.000 de letras; uma com acento conta como 2). Confira o loop que aumenta esse texto, ou divida em partes |
| `cli.script.the_constant_cannot_be_changed` | não dá para mudar a constante {c} |
| `cli.script.error` | erro: {v} |
| `cli.script.decimal_number` | número com vírgula |
| `cli.script.true_false` | verdadeiro/falso |
| `cli.script.nothing` | nada |
| `cli.script.map` | mapa |
| `cli.script.the_script_ends_too_early` | O script termina no meio: falta fechar algum '}', ')' ou ']' |
| `cli.script.was_not_expected_here` | '{s}' não era esperado aqui |
| `cli.script.text_without_closing_quotes_close` | Texto sem aspas de fechamento: feche com " na mesma linha |
| `cli.script.invalid_number` | Número inválido: '{s}' |
| `cli.script.invalid_name_use_letters_numbers` | Nome inválido: '{s}'. Use letras, números e _ |
| `cli.script.invalid_sequence` | Sequência com \ inválida: '{s}' |
| `cli.script.invalid_symbol` | Símbolo inválido: '{s}' |
| `cli.script.unknown_operator` | Operador desconhecido: '{s}' |
| `cli.script.between_the_values_passed_to` | entre os valores passados para {n}(…) |
| `cli.script.to_close_the_call_to` | para fechar a chamada de {n}(…) |
| `cli.script.to_open_the_function_call` | para abrir a chamada da função |
| `cli.script.between_the_parameters_of` | entre os parâmetros de {n} |
| `cli.script.to_close_the_parameters_of` | para fechar os parâmetros de {n} |
| `cli.script.at_the_end_of_this` | no fim desta instrução |
| `cli.script.to_open_the_block` | para abrir o bloco |
| `cli.script.to_close_the_block` | para fechar o bloco |
| `cli.script.between_the_list_items` | entre os itens da lista |
| `cli.script.to_close_the_list` | para fechar a lista |
| `cli.script.between_the_map_fields` | entre os campos do mapa |
| `cli.script.to_close_the_map` | para fechar o mapa |
| `cli.script.to_close_the` | para fechar o '(' |
| `cli.script.to_close_the_2` | para fechar o '[' |
| `cli.script.missing` | Falta '{t}' {motivo} |
| `cli.script.a_symbol_is_missing_here` | Falta um símbolo aqui |
| `cli.script.an_expression_is_missing_here` | Falta uma expressão ({s}) aqui |
| `cli.script.the_variable_name_is_missing` | Falta o nome da variável |
| `cli.script.the_field_name_is_missing` | Falta o nome do campo depois do '.' |
| `cli.script.reserved_word_in_the_language` | Palavra reservada da linguagem: '{s}'. Escolha outro nome |
| `cli.script.this_name_cannot_be_used` | Este nome não pode ser usado em variável: '{s}' |
| `cli.script.repeated_variable` | Variável repetida: '{s}' |
| `cli.script.repeated_field_in_the_map` | Campo repetido no mapa: '{s}' |
| `cli.script.the_function_with_parameter_s` | A função {s} com {n} parâmetro(s) já existe neste script |
| `cli.script.the_function_name_is_missing` | Falta o nome da função depois de 'fn' |
| `cli.script.parameter_is_repeated_in` | Parâmetro '{a}' repetido em {s} |
| `cli.script.fn_functions_go_outside_other` | Funções 'fn' ficam fora de outras funções e blocos |
| `cli.script.the_constant_cannot_be_changed_2` | Não dá para mudar a constante {s} |
| `cli.script.a_value_cannot_be_stored` | Não dá para guardar um valor aqui: o lado esquerdo do '=' precisa ser uma variável ou campo |
| `cli.script.break_only_works_inside_a` | 'break' só funciona dentro de um loop |
| `cli.script.expression_too_complex_split_it` | Expressão complicada demais: quebre em partes menores |
| `cli.script.expected_got_2` | Esperava {r}, veio {a} |
| `cli.script.takes_other_parameters_use` | {a} recebe outros parâmetros: use {b} |
| `cli.script.function_does_not_exist_did` | função '{a}' não existe; quis dizer {near}? |
| `cli.jogo.animation_sets_only_work_on` | conjuntos de animação só valem em model |
| `cli.jogo.animation_set_doesn_t_exist` | o conjunto de animação "{name}" não existe. {a} |
| `cli.jogo.put_the_files_in_animation` | Ponha os arquivos em animation_sets. |
| `cli.jogo.the_file_has_no_animations` | O arquivo não tem animações. |
| `cli.jogo.animation_doesn_t_exist_in` | {id}: a animação "{name}" não existe em {file}. {motivo} |
| `cli.jogo.the_object_has_no_model` | o objeto não tem model |
| `cli.jogo.language_the_game_has_no` | language: o jogo não tem idiomas/{l}.json |
| `cli.jogo.inputs_key_doesn_t_exist` | inputs: tecla '{key}' não existe (use KeyW, ArrowUp, Space...) |
| `cli.jogo.time_is_up_the_run` | tempo esgotado: a execução passou de {a} segundos (aumente timeout_s no plano, até 3600) |
| `cli.jogo.the_scene_did_not_start` | a cena não começou: ainda carregando {a} |
| `cli.jogo.isn_t_on_the_screen` | '{a}' não aparece na tela neste quadro |
| `cli.jogo.capture_wasn_t_saved` | captura não foi gravada: {motivo} |
| `cli.jogo.no_scene_is_loaded` | nenhuma cena carregada |
| `cli.jogo.the_scene_has_nothing_to` | a cena não tem o que assar: marque objetos como static e uma luz com baked |
| `cli.jogo.mesh_didn_t_load` | malha não carregou |
| `cli.jogo.mesh_has_no_uv` | malha sem UV |
| `cli.jogo.model_has_no_second_uv` | modelo sem segundo UV (TEXCOORD_1): fica com luz em tempo real |
| `cli.jogo.only_a_shape_or_a` | só forma ou modelo recebem luz assada |
| `cli.jogo.the_scene_is_too_big_for_the_light` | a cena é grande demais para a luz do que se move: os pontos ficariam a mais de {a} m um do outro. Aumente max_mb ou grid em lightmap, no forja.json |
| `cli.jogo.the_scene_didn_t_open` | a cena não abriu (veja os erros com forja run) |
| `cli.jogo.the_game_has_no_data` | o jogo não tem data/{name}.json (a pasta data/ está vazia ou não existe) |
| `cli.jogo.the_game_has_no_data_2` | o jogo não tem data/{name}.json; tem: {a} |
| `cli.jogo.invalid_date_month_from_1` | data inválida {y}-{mo}-{d} {h}:{mi}:{s}: mês de 1 a 12, dia de 1 a 31, hora de 0 a 23, minuto e segundo de 0 a 59 |
| `cli.jogo.has_a_goal` | tem destino |
| `cli.jogo.couldn_t_build_the_collider` | não deu para criar o collider de '{path}'; use collider.shape e collider.size |
| `cli.jogo.part_of_has_no_mesh` | a parte '{name}' de '{path}' não tem malha para virar collider; use collider.shape e collider.size |
| `cli.jogo.the_object_has_no_ik` | o objeto não tem o componente ik |
| `cli.jogo.the_ik_has_no_chain` | o ik não tem corrente com a ponta "{bone}". Use: {a}. |
| `cli.jogo.scene` | cena '{name}': {erro} |
| `cli.jogo.file_didn_t_load` | arquivo '{p}' não carregou |
| `cli.jogo.fixed_list` | lista fixa |
| `cli.jogo.invalid_baked_light_image` | imagem de luz assada inválida |
| `cli.jogo.baked_light_image_is_cut` | imagem de luz assada cortada ({w}x{h}) |
| `cli.jogo.shape_has_no_second_uv` | forma sem segundo UV (use caixa, plano, esfera ou modelo com TEXCOORD_1) |
| `cli.jogo.lod_the_bevy_depth_shader` | versões leves: o shader de profundidade da Bevy mudou; a troca pode abrir buracos na qualidade alta |
| `cli.jogo.the_scene_has_no_camera` | a cena não tem câmera |
| `cli.jogo.the_material_needs_a_map` | o material precisa de um mapa, como #{color} |
| `cli.jogo.invalid_material` | material inválido: {erro} |
| `cli.jogo.invalid_color_use_rrggbb` | cor inválida '{c}'; use #rrggbb |
| `cli.jogo.only_with_land` | só com land |
| `cli.jogo.address_must_start_with` | endereço '{url}' precisa começar com {a} |
| `cli.jogo.there_are_already_requests_waiting` | já há {max_http} pedidos esperando resposta; espere o on_http de algum |
| `cli.jogo.couldn_t_start_the_request` | não deu para começar o pedido: {erro} |
| `cli.jogo.there_are_already_open_connections` | já há {max_ws} conexões abertas; feche uma com ws_close |
| `cli.jogo.couldn_t_open_the_connection` | não deu para abrir a conexão: {erro} |
| `cli.jogo.connection_doesn_t_exist_it` | conexão {id} não existe (já fechou ou nunca abriu) |
| `cli.jogo.ws_send_needs_text_a` | ws_send precisa de texto, mapa, lista ou blob |
| `cli.jogo.connection_is_already_closed` | conexão {id} já fechou |
| `cli.jogo.the_server_took_too_long` | o servidor demorou demais para responder |
| `cli.jogo.address_not_found_no_internet` | endereço não encontrado (sem internet ou nome errado) |
| `cli.jogo.the_server_refused_the_connection` | o servidor recusou a conexão (está desligado?) |
| `cli.jogo.answer_too_big_limit_is` | resposta grande demais (limite de 4 MB) |
| `cli.jogo.couldn_t_talk_to_the` | não deu para falar com o servidor |
| `cli.jogo.at_least_one_point` | ao menos um ponto |
| `cli.jogo.the_model_s_object_doesn` | o objeto do modelo não existe |
| `cli.jogo.has_no_model` | '{a}' não tem model |
| `cli.jogo.model_is_still_loading` | o modelo '{path}' ainda está carregando |
| `cli.jogo.model_has_no_scene` | o modelo '{path}' não tem nenhuma cena dentro, então não aparece: exporte de novo com os objetos dentro de uma cena | o modelo '{path}' ainda está carregando |
| `cli.jogo.the_model_of_has_no` | o modelo de '{a}' não tem a parte '{name}'; tem: {b} |
| `cli.jogo.was_just_added` | acabou de entrar |
| `cli.jogo.set_part_the_model_of` | set_part: o modelo de '{a}' não tem a parte '{b}'; tem: {c} |
| `cli.jogo.regions_the_files_didn_t` | regiões: os arquivos não chegaram em {max} quadros; o jogo seguiu sem esperar |
| `cli.jogo.not_a_glb_file` | não é um arquivo .glb |
| `cli.jogo.glb_file_is_cut_short` | arquivo .glb cortado |
| `cli.jogo.the_glb_has_no_index` | o .glb não tem índice |
| `cli.jogo.accessor_without_count` | accessor sem count |
| `cli.jogo.accessor_not_supported` | accessor {t} não suportado |
| `cli.jogo.type_not_supported` | tipo {ct} não suportado |
| `cli.jogo.accessor_without_data_sparse_is` | accessor sem dados (esparso não é suportado) |
| `cli.jogo.only_the_first_buffer_of` | só o primeiro buffer do .glb é lido |
| `cli.jogo.animation_data_outside_the_file` | dados da animação fora do arquivo |
| `cli.jogo.the_file_has_no_animations_2` | o arquivo não tem animações |
| `cli.jogo.no_bone_of_the_file` | nenhum osso do arquivo existe no modelo (esqueletos diferentes) |
| `cli.jogo.sampler_without_times` | sampler sem tempo |
| `cli.jogo.sampler_without_values` | sampler sem valores |
| `cli.jogo.only_of_bones_exist_in` | {from}: só {a} de {b} ossos existem em {model} |
| `cli.jogo.director_target_doesn_t_exist` | diretor: o alvo '{a}' não existe |
| `cli.jogo.director_shot_type_doesn_t` | diretor: tipo de plano '{k}' não existe; use {a} |
| `cli.jogo.has_no_camera_rail` | '{id}' não tem camera_rail |
| `cli.jogo.the_rail_of_has_no` | o trilho de '{id}' não tem pontos |
| `cli.jogo.ensure_just_turned_it_on` | ensure acabou de ligar |
| `cli.jogo.shot_is_not_a_type` | plano: '{a}' não é um tipo ({b}) nem um objeto da cena |
| `cli.jogo.shot_the_target_is_missing` | plano {a}: falta o alvo (target) |
| `cli.jogo.shot_target_doesn_t_exist` | plano {a}: o alvo '{t}' não existe |
| `cli.jogo.screenshot_couldn_t_create` | screenshot: não deu para criar {a}: {erro} |
| `cli.jogo.doesn_t_exist_use` | {what} '{v}' não existe; use {a} |
| `cli.jogo.test_player` | Jogador de teste |
| `cli.jogo.sound_doesn_t_exist` | som '{path}' não existe |
| `cli.jogo.sound_didn_t_open_use` | som '{path}' não abriu ({erro}); use .ogg (Vorbis) ou .wav |
| `cli.jogo.sound_is_empty` | som '{path}' está vazio |
| `cli.jogo.the_pack_styles_are_still` | os estilos do pacote ainda estão chegando |
| `cli.jogo.set_theme_theme_doesn_t` | set_theme: o tema '{name}' não existe; quis dizer '{c}'? |
| `cli.jogo.set_theme_theme_doesn_t_2` | set_theme: o tema '{name}' não existe; use {a} |
| `cli.jogo.style_doesn_t_exist_did` | o estilo '{name}' não existe; quis dizer '{c}'? |
| `cli.jogo.style_isn_t_in_styles` | o estilo '{name}' não existe em styles/ nem na biblioteca |
| `cli.jogo.style_image_isn_t_in` | estilo: a imagem '{path}' não existe no projeto |
| `cli.jogo.heightmap_image_didn_t_load` | '{id}': a imagem de relevo '{a}' não carregou |
| `cli.jogo.heightmap_image_is_empty_or` | '{id}': a imagem de relevo '{a}' está vazia ou num formato que o terreno não lê |
| `cli.jogo.timeline_clips_asks_for_but` | {a}: timeline.clips pede '{name}', mas o objeto não tem model nem sprite |
| `cli.jogo.can_t_animate` | {a}: não dá para animar '{b}' ({c}) |
| `cli.jogo.was_just_read` | acabou de ler |
| `cli.jogo.needs_light` | precisa de light |
| `cli.jogo.needs_mesh_sprite_text_or` | precisa de mesh, sprite, light ou um item de tela com cor |
| `cli.jogo.invalid_value` | valor inválido |
| `cli.jogo.file_doesn_t_exist` | arquivo '{path}' não existe |
| `cli.jogo.file_didn_t_load_2` | arquivo '{path}' não carregou{a} |
| `cli.jogo.shader_parameter_image_doesn_t` | {id}: shader {a}: parâmetro '{b}': imagem '{f}' não existe |
| `cli.jogo.the_object_has_no_shader` | o objeto não tem shader |
| `cli.jogo.shader_has_an_error_see` | o shader {a} está com erro; veja o Console |
| `cli.jogo.shader_has_no_parameter_it` | o shader {a} não tem o parâmetro '{name}' (tem: {b}) |
| `cli.jogo.parameter_image_doesn_t_exist` | parâmetro '{name}': imagem '{f}' não existe |
| `cli.jogo.parameter` | parâmetro '{name}': {erro} |
| `cli.jogo.object_doesn_t_exist` | objeto '{id}' não existe |
| `cli.jogo.is_not_an_object_with` | '{id}' não é um objeto com path_graph |
| `cli.jogo.speed_must_be_above_zero` | a velocidade precisa ser maior que zero; para parar, use stop(id) |
| `cli.jogo.has_no_tilemap` | '{id}' não tem tilemap |
| `cli.jogo.has_no_model_or_sprite` | '{id}' não tem model nem sprite para animar |
| `cli.jogo.the_network_only_works_inside` | a rede só funciona dentro de um script |
| `cli.jogo.after_and_every_only_work` | after e every só funcionam dentro de um script |
| `cli.jogo.this_script_has_no_function` | este script não tem a função '{f}' sem parametros |
| `cli.jogo.more_than_100_calls_scheduled` | mais de 100 chamadas marcadas no mesmo objeto; after dentro de on_update marca uma nova a cada passo |
| `cli.jogo.the_game_has_no_language` | o jogo não tem o idioma '{code}'; tem: {a}. Crie idiomas/{code}.json |
| `cli.jogo.was_just_created_use_split` | '{id}' acabou de ser criado: use split_part no próximo passo |
| `cli.jogo.part_of_is_already_the` | a parte '{part}' de '{id}' já é o objeto '{name}' |
| `cli.jogo.expected_the_number_play_sound` | esperava o número que play_sound devolve ou o id de um objeto com áudio, recebi {v} |
| `cli.jogo.the_http_post_body_must` | o corpo do http_post precisa ser texto, mapa ou lista, recebi {a} |
| `cli.jogo.ws_send_needs_text_a_2` | ws_send precisa de texto, mapa, lista ou blob, recebi {a} |
| `cli.jogo.expected_a_number_got` | esperava um número, recebi {t} |
| `cli.jogo.invalid_number_infinite_or_nan` | número inválido (infinito ou NaN) |
| `cli.jogo.expected_a_point_x_y` | esperava um ponto [x, y, z] ou position(id), recebi {v} |
| `cli.jogo.the_network_has_points_0` | a rede tem os pontos 0 a {a}, recebi {i} |
| `cli.jogo.the_path_needs_at_least` | o caminho precisa de pelo menos 2 pontos: [[0, 0, 0], [0, 0, -40]] |
| `cli.jogo.path_with_more_than_500` | caminho com mais de 500 pontos |
| `cli.jogo.particle_effect_isn_t_in` | efeito de partículas '{n}' não existe em particles/ nem na biblioteca; use {a} |
| `cli.jogo.curve_doesn_t_exist_use` | curva '{name}' não existe; use {a} |
| `cli.jogo.field_doesn_t_exist_use` | campo '{name}' não existe; use {a} |
| `cli.jogo.yoyo_is_true_or_false` | yoyo é true ou false |
| `cli.jogo.option_doesn_t_exist_use` | opção '{k}' não existe; use curve, delay, repeat, yoyo é name |
| `cli.jogo.sequence_takes_up_to_200` | sequence aceita até 200 passos |
| `cli.jogo.is_true_or_false` | {k} é true ou false |
| `cli.jogo.option_doesn_t_exist_use_2` | opção '{k}' não existe; use secs, volume, pitch, looped, start, bpm, channel e muffle |
| `cli.jogo.option_doesn_t_exist_use_3` | opção '{k}' não existe; use volume, pitch, looped, channel, secs, start, bpm, muffle, at, near, far, falloff e far_muffle |
| `cli.jogo.is_not_a_car_it` | '{a}' não é um carro: falta o vehicle com rodas |
| `cli.jogo.has_no_wheel_use_all` | '{id}' não tem a roda '{which}'; use todas, frente, trás, esquerda, direita ou o id dela |
| `cli.jogo.drive_is_true_or_false` | drive é true ou false |
| `cli.jogo.steer_is_true_or_false` | steer é true ou false |
| `cli.jogo.option_doesn_t_exist_use_4` | opção '{k}' não existe; use radius, width, camber, offset, pressure, grip, brake, suspension_hz, suspension_damping, suspension_travel, steer_angle, drive, steer é model |
| `cli.jogo.wheels_change_with_set_wheel` | as rodas mudam com set_wheel(id, roda, opções) |
| `cli.jogo.visible_is_true_or_false` | visible é true ou false |
| `cli.jogo.option_doesn_t_exist_use_5` | opção '{k}' não existe; use rotation, position, scale, visible é secs |
| `cli.jogo.set_model_expects_a_glb` | set_model espera um .glb do projeto, recebi '{path}' |
| `cli.jogo.has_no_link_from_to` | '{net}' não tem ligação de {a} para {b} |
| `cli.jogo.the_joint_needs_two_different` | a junta precisa de dois objetos diferentes; "" prende no mundo |
| `cli.jogo.has_no_rigidbody_the_joint` | '{x}' não tem rigidbody: a junta precisa dele nos dois lados |
| `cli.jogo.came_from_a_map` | veio de um mapa |
| `cli.jogo.every_needs_a_time_above` | every precisa de um tempo maior que zero |
| `cli.jogo.has_no_color_needs_mesh` | '{id}' não tem cor (precisa de mesh, sprite, light ou um item de tela com cor) |
| `cli.jogo.has_no_light` | '{id}' não tem light |
| `cli.jogo.has_no_timeline` | '{id}' não tem timeline |
| `cli.jogo.camera_zoom_needs_a_value` | camera_zoom precisa de um valor maior que zero: 1 = normal, 2 = aproxima o dobro |
| `cli.jogo.invalid_color_use_rrggbb_3` | cor inválida '{c}', use #rrggbb |
| `cli.jogo.shot_type_doesn_t_exist` | tipo de plano '{a}' não existe; use {b} |
| `cli.jogo.shake_doesn_t_exist_use` | tremida '{name}' não existe; use {a} |
| `cli.jogo.set_time_scale_needs_0` | set_time_scale precisa de 0 ou mais: 1 = normal, 0,3 = câmera lenta, 0 = pausa do mundo |
| `cli.jogo.style_doesn_t_exist_use` | estilo '{name}' não existe; use dia, por_do_sol, noite, retro ou neutro |
| `cli.jogo.kind_doesn_t_exist_use` | jeito '{kind}' não existe; use tocha, pulsar, falhando ou giroflex |
| `cli.jogo.quality_doesn_t_exist_use` | qualidade '{name}' não existe; use baixa, média ou alta |
| `cli.jogo.object_isn_t_in_the` | objeto '{id}' não existe na cena |
| `cli.jogo.template_isn_t_in_the` | molde '{t}' não existe na cena |
| `cli.jogo.didn_t_come_from_take` | '{id}' não veio de take nem de create |
| `cli.jogo.has_no_model_to_change` | '{id}' não tem model para trocar o conjunto de animações |
| `cli.jogo.target_is_the_id_of` | target é o id de um objeto, ou "" para pisar no chão |
| `cli.jogo.option_doesn_t_exist_use_6` | opção '{k}' não existe; use target, weight e offset |
| `cli.jogo.has_no_terrain_or_the` | '{id}' não tem terrain (ou a imagem de relevo não carregou) |
| `cli.jogo.tile_doesn_t_exist_the` | o bloco {n} não existe: a imagem tem de 0 a {a}, e -1 apaga |
| `cli.jogo.column_row_is_outside_the` | a coluna {x}, linha {y} fica fora do mapa |
| `cli.jogo.paused_is_true_or_false` | paused é true ou false |
| `cli.jogo.option_doesn_t_exist_use_7` | opção '{k}' não existe; use volume, pitch, muffle, paused é secs |
| `cli.jogo.has_no` | '{a}' não tem {b} |
| `cli.jogo.offset_is_x_y` | offset é [x, y] |
| `cli.jogo.option_doesn_t_exist_use_8` | opção '{k}' não existe; use offset, alpha e scale |
| `cli.jogo.vibration_strength_doesn_t_exist` | força de vibração '{n}' não existe; use "leve", "média" ou "forte", ou vibrate(0.5, 0.04) |
| `cli.jogo.ad_type` | tipo de anúncio |
| `cli.jogo.product_isn_t_in_services` | o produto '{id}' não está em services.store.products do forja.json; tem: {a} |
| `cli.jogo.notify_seconds_from_1_to` | notify: segundos de 1 a 30 dias (2592000) |
| `cli.jogo.ad_result` | resultado de anúncio |
| `cli.jogo.app_state` | estado do app |
| `cli.jogo.purchase_result` | resultado de compra |
| `cli.jogo.script_didn_t_load` | script '{a}' não carregou |
| `cli.jogo.the_game_keeps_the_previous` | {path}: {a} (o jogo segue com a versão anterior) |
| `cli.jogo.in_on_reload` | {a} ({b}) em on_reload: {c} |
| `cli.jogo.script_reloaded_on_object_s` | [script] {p} recarregado em {n} objeto(s) |
| `cli.jogo.bot_write_fn_on_start` | bot: escreva fn on_start() { ... } ou fn on_update(dt) { ... }; comandos fora de uma função não rodam |
| `cli.jogo.in` | {a} ({b}) em {f}: {erro} |
| `cli.jogo.invalid_vibration_strength` | força de vibração inválida |
| `cli.jogo.track_must_be_snake_case` | track: '{name}' precisa ser em snake_case (letras minúsculas, números e _), até 40 letras, como fase_concluida |
| `cli.jogo.phone_pack_states` | celular: pack.states: {erro} |
| `cli.jogo.the_phone_only_answers_inside` | o celular só responde dentro de um script |
| `cli.jogo.screenshot_the_name_is_empty` | screenshot: o nome está vazio |
| `cli.jogo.screenshot_this_game_has_no` | screenshot: este jogo não tem pasta para gravar fotos |
| `cli.jogo.the_game_has_no_language_2` | o jogo não tem o idioma '{code}' |
| `cli.jogo.progress_wasn_t_saved` | progresso não foi salvo: {erro} |
| `cli.jogo.expects_x_y_z_got` | '{a}' espera [x, y, z], recebi {v} |
| `cli.jogo.doesn_t_work_in_a` | '{k}' não vale num passo; use field, to, secs e curve, ou wait |
| `cli.jogo.is_inside` | '{to}' está dentro de '{id}' |
| `cli.jogo.usage_forja_bake_project_folder` | uso: forja_bake <pasta do projeto> <cena> |
| `cli.jogo.this_device_doesn_t_have` | este aparelho ainda não tem este serviço |
| `cli.jogo.phone_failed` | celular: {a} falhou: {b} |
| `cli.jogo.phone_background_thread` | linha de fundo do celular |
| `cli.jogo.image_doesn_t_exist` | a imagem {a} não existe |
| `cli.jogo.no_folder_for_the_simulated` | sem pasta para a galeria simulada |
| `cli.jogo.invalid_image_path_use_what` | caminho de imagem inválido: '{arquivo}'; use o que screenshot() devolve ou images/x.png |
| `cli.jogo.the_phone_background_thread_stopped` | a linha de fundo do celular parou |
| `cli.jogo.phone_vibrate_for_ms` | celular: vibrar {a} por {ms} ms |
| `cli.jogo.service_name_is_empty_or` | nome de serviço vazio ou longo demais |
| `cli.jogo.phone_save_to_gallery` | celular: salvar na galeria {path} |
| `cli.jogo.phone_share` | celular: compartilhar "{text}" {path} |
| `cli.jogo.phone_native` | celular: native {name} {data} |
| `cli.jogo.phone_open_link` | celular: abrir link {url} |
| `cli.jogo.phone_copy` | celular: copiar "{text}" |
| `cli.jogo.open_url_can_t_be_opened` | open_url: '{url}' não abre; use um endereço completo e sem espaços, como https://example.com/privacy ou mailto:help@example.com |
| `cli.jogo.open_url_a_link_was_opened` | open_url: um link foi aberto há menos de 1 segundo; chame uma vez por toque |
| `cli.jogo.copy_text_the_text_has` | copy_text: o texto tem {a} bytes; copie até {b} |
| `cli.jogo.set_max_fps_is_out_of` | set_max_fps: {a} está fora do limite; use de {b} a {c} (30 poupa bateria, 60 é o comum), ou 0 para o do próprio motor |
| `cli.jogo.no_app_on_this_device_opens` | nenhum app deste aparelho abre este endereço |
| `cli.jogo.this_device_didn_t_copy` | este aparelho não copiou o texto |

## 26. Publish to the stores (S6 screen by Fernanda, design `DESIGN_PUBLISH.md` by Yasmin; S7 forms by Lara)

Screen texts from Yasmin's proposal (§10), in the final voice. Store fields and forms follow `STORE_RULES.md`. Track is "faixa" and screenshots are "capturas de tela", the words Play Console uses in Portuguese. Privacy data types come when Caio settles `store/forms/privacy.json`.

| Key | Text | Notes |
|---|---|---|
| `barra.gerar_app.publicar` | Publicar nas lojas… |  |
| `publicar.titulo` | Publicar | screen title |
| `publicar.servidor_teste` | Servidor de teste | the local fake store server |
| `publicar.conferir` | Conferir lojas |  |
| `publicar.conferido_ha` | Conferido há {tempo} |  |
| `publicar.revisar_enviar` | Revisar e enviar… |  |
| `publicar.motivo.conectar` | Conecte uma loja primeiro | why Send is disabled |
| `publicar.motivo.problemas` | Corrija {n} problemas primeiro |  |
| `publicar.motivo.nada` | Nada para enviar |  |
| `publicar.nav.visao` | Visão geral |  |
| `publicar.nav.textos` | Textos |  |
| `publicar.nav.capturas` | Capturas de tela | Play Console in Portuguese says Capturas de tela |
| `publicar.nav.formularios` | Formulários |  |
| `publicar.nav.versao` | Versão e faixa | Play Console in Portuguese calls a track faixa |
| `publicar.nav.mudancas` | Mudanças |  |
| `publicar.nav.envios` | Últimos envios |  |
| `publicar.loja.nao_conectada` | Não conectada |  |
| `publicar.loja.conectada` | Conectada |  |
| `publicar.loja.conectar` | Conectar… |  |
| `publicar.loja.app_nao_existe` | O app {pacote} ainda não existe na {loja}. |  |
| `publicar.loja.criar_no_site` | Só você pode criá-lo, no site da loja. Depois confira de novo. | no API creates the app record (STORE_RULES.md §3) |
| `publicar.loja.chave_recusada` | A {loja} recusou a chave salva. Ela pode ter sido apagada. Conecte de novo. |  |
| `publicar.loja.sem_internet` | Sem internet. Mostrando o que o Forja viu às {hora}. |  |
| `publicar.conectar.escolher_chave` | Escolher o arquivo da chave… |  |
| `publicar.conectar.ok` | Conectado. O Forja guardou a chave nas Chaves do Mac. Pode apagar o arquivo baixado. |  |
| `publicar.salvo_chaves` | Guardado nas Chaves do Mac |  |
| `publicar.trocar` | Trocar… |  |
| `publicar.pronto.titulo` | Pronto para enviar? |  |
| `publicar.campo.longo` | Longo demais para a {loja}: {n} de {max} caracteres. Corte {resto}. |  |
| `publicar.campo.longo_bytes` | Longo demais para a App Store: {n} de {max} bytes (letras com acento contam 2). Corte {resto}. | Apple keywords count UTF-8 bytes (STORE_RULES.md §1) |
| `publicar.campo.falta` | Falta. A loja vai mostrar o texto em {idioma}. |  |
| `publicar.copiar_de` | Copiar de {idioma} |  |
| `publicar.mesmas_capturas` | Mesmas capturas em todos os idiomas |  |
| `publicar.captura.tamanho_errado` | {atual}. Este espaço precisa de {certo}. |  |
| `publicar.captura.jogando` | Capturar jogando… |  |
| `publicar.captura.nova` | Nova |  |
| `publicar.captura.cru_nota` | O Forja salva as telas cruas do jogo. A sua IA monta as imagens da loja a partir delas. | note in the Capture by playing dialog (STORE_RULES.md §2, raw prints) |
| `publicar.captura.cru_salvas` | {n} capturas cruas salvas. Peça à sua IA para montar as imagens da loja a partir delas. | toast at the end, with Show folder |
| `publicar.captura.cru_linha` | {n} capturas cruas para a sua IA | row under each device; does not count as a store slot |
| `publicar.mostrar_pasta` | Mostrar pasta |  |
| `publicar.trilha.producao_alcance` | Liberar para | staged rollout percentage |
| `publicar.trilha.alcance_dica` | Você pode aumentar depois ou parar. Quem já recebeu fica com esta versão. |  |
| `publicar.build.ja_usado` | O build {n} já foi enviado à {loja}. Cada envio precisa de um número novo. |  |
| `publicar.build.subir_para` | Subir para {n} |  |
| `publicar.mudancas.comparado_ha` | Comparado há {tempo} |  |
| `publicar.mudancas.comparar` | Comparar de novo |  |
| `publicar.mudancas.vazio` | As lojas já estão iguais ao seu projeto. |  |
| `publicar.publico` | público | chip on a step real people will see |
| `publicar.confirmar.titulo` | Enviar para as lojas? |  |
| `publicar.confirmar.sem_volta` | Isto não tem volta |  |
| `publicar.confirmar.marcar` | Conferi as mudanças. Pessoas reais vão ver os passos públicos. |  |
| `publicar.confirmar.enviar` | Enviar {n} mudanças |  |
| `publicar.confirmar.enviar_teste` | Enviar ao servidor de teste |  |
| `publicar.confirmar.mudou` | Seus arquivos mudaram depois desta comparação. Compare de novo para enviar. |  |
| `publicar.enviando` | Enviando para as lojas · {i} de {n} |  |
| `publicar.parar_depois` | Parar depois deste passo |  |
| `publicar.fim.ok` | Enviado |  |
| `publicar.fim.parcial` | Enviadas {i} de {n} |  |
| `publicar.fim.nada` | Nada foi enviado |  |
| `publicar.fim.resto_ok` | As outras mudanças foram enviadas. Nada mais mudou na loja. |  |
| `publicar.reenviar` | Enviar de novo as que falharam… |  |
| `publicar.ia.pede` | A IA quer enviar {n} mudanças para as lojas |  |
| `publicar.ia.pedido` | Pedido pela IA |  |
| `publicar.ia.nao_enviar` | Não enviar |  |
| `publicar.envios.vazio` | Nenhum envio ainda |  |
| `publicar.campo.nome` | Nome do app |  |
| `publicar.campo.subtitulo` | Subtítulo | App Store |
| `publicar.campo.palavras` | Palavras-chave | App Store; comma-separated, no spaces |
| `publicar.campo.desc_curta` | Descrição curta | Google Play |
| `publicar.campo.desc_completa` | Descrição completa |  |
| `publicar.campo.promo` | Texto promocional | App Store; changes any time, does not count for search |
| `publicar.campo.novidades` | Novidades desta versão |  |
| `publicar.campo.url_suporte` | Link de suporte |  |
| `publicar.campo.url_marketing` | Link do site |  |
| `publicar.campo.url_privacidade` | Link da política de privacidade |  |
| `publicar.form.idade` | Classificação etária |  |
| `publicar.form.privacidade` | Dados e privacidade | Play Data safety and Apple App Privacy |
| `publicar.form.anuncios` | Anúncios no jogo |  |
| `publicar.form.publico_alvo` | Público-alvo | Google Play |
| `publicar.form.cripto` | Criptografia (exportação) | App Store |
| `publicar.form.revisao` | Informações para a revisão da Apple |  |
| `publicar.form.do_projeto` | Do seu projeto | answer suggested from forja.json; the person still saves it |
| `publicar.form.respondido` | Respondido {n} de {total} |  |
| `publicar.form.nao_respondido` | Não respondido |  |
| `publicar.form.mudou` | Mudou desde o último envio |  |
| `publicar.form.responder` | Responder… |  |
| `publicar.form.revisar` | Revisar… |  |
| `publicar.form.por_que` | Por que a loja pergunta |  |
| `publicar.form.so_voce` | Só você pode responder. O Forja não escolhe por você. |  |
| `publicar.form.so_no_site` | Só no site da loja | form with no API (STORE_RULES.md §3) |
| `publicar.form.so_no_site_dica` | Abra o site, responda com as respostas abaixo e volte para marcar como feito. |  |
| `publicar.form.feito_no_site` | Já fiz no site |  |
| `publicar.resposta.nao` | Não tem | age rating answer |
| `publicar.resposta.as_vezes` | Às vezes |  |
| `publicar.resposta.frequente` | Com frequência |  |
| `publicar.idade.advertising` | Anúncios |  |
| `publicar.idade.alcohol` | Álcool, tabaco ou drogas |  |
| `publicar.idade.contests` | Concursos |  |
| `publicar.idade.gambling` | Apostas com dinheiro |  |
| `publicar.idade.gambling_simulated` | Apostas de mentira |  |
| `publicar.idade.weapons` | Armas |  |
| `publicar.idade.health` | Saúde e bem-estar |  |
| `publicar.idade.loot_box` | Caixas de prêmio pagas (loot box) |  |
| `publicar.idade.medical` | Informação médica |  |
| `publicar.idade.messaging` | Mensagens e chat |  |
| `publicar.idade.parental` | Controle dos pais |  |
| `publicar.idade.age_assurance` | Confirmação de idade |  |
| `publicar.idade.profanity` | Palavrões ou humor grosseiro |  |
| `publicar.idade.sexual` | Conteúdo sexual ou nudez |  |
| `publicar.idade.sexual_graphic` | Conteúdo sexual explícito |  |
| `publicar.idade.social` | Rede social |  |
| `publicar.idade.location` | Compartilha a localização |  |
| `publicar.idade.dating` | Namoro e relacionamentos |  |
| `publicar.idade.horror` | Terror ou medo |  |
| `publicar.idade.mature` | Temas adultos ou sugestivos |  |
| `publicar.idade.web` | Acesso livre à internet |  |
| `publicar.idade.ugc` | Conteúdo criado por jogadores |  |
| `publicar.idade.violence_cartoon` | Violência de desenho ou fantasia |  |
| `publicar.idade.violence_realistic` | Violência realista |  |
| `publicar.idade.violence_graphic` | Violência realista intensa ou prolongada |  |
| `publicar.cripto.usa` | O jogo usa criptografia? |  |
| `publicar.cripto.usa_dica` | Conexões HTTPS também contam. Na dúvida, abra Por que a loja pergunta. |  |
| `publicar.cripto.isenta` | Ela é isenta (só HTTPS e a criptografia padrão do sistema)? |  |
| `publicar.anuncios.tem` | O jogo mostra anúncios? |  |
| `publicar.anuncios.tem_dica` | Conta também anúncio de SDK, banner e vídeo com recompensa. |  |
| `publicar.anuncios.rastreio` | Usa dados do jogador para anúncios de outras empresas (rastreamento)? |  |
| `publicar.publico_alvo.idades` | Para quais idades é o jogo? |  |
| `publicar.publico_alvo.criancas` | O jogo pode atrair crianças? |  |
| `publicar.revisao.contato` | Contato para a revisão |  |
| `publicar.revisao.telefone_dica` | Com + e o código do país, como +55 11 90000-0000. |  |
| `publicar.revisao.conta_demo` | A revisão precisa de uma conta para entrar no jogo? |  |
| `publicar.revisao.usuario` | Usuário de teste |  |
| `publicar.revisao.senha` | Senha de teste |  |
| `publicar.revisao.senha_dica` | Fica nas Chaves do Mac, nunca no projeto. |  |
| `publicar.revisao.notas` | Notas para a revisão | up to 4,000 bytes |

## 27. Performance tab: phone limits (U3, André; limits in `forja_runtime::profiler::PHONE`)

Warning tips when a frame goes over a phone limit (`over_phone_limits` in the `run` summary). `{n}` is the measured value and `{max}` the limit (150 draw calls, 200,000 triangles, 1,000 objects, 1 light with shadows, 500 MB). The other `desempenho.*` keys come with the panel (Yasmin's proposal, `DESIGN_UNITY_PARITY.md` §4.6).

| Key | Text | Notes |
|---|---|---|
| `desempenho.limite.draw_calls` | Muitas chamadas de desenho para um celular: {n} (o limite é {max}). Junte objetos com o mesmo material. | |
| `desempenho.limite.triangles` | Triângulos demais para um celular: {n} (o limite é {max}). Use modelos mais simples perto da câmera ou esconda os que estão longe (LOD). | |
| `desempenho.limite.objects` | Objetos demais desenhados ao mesmo tempo: {n} (o limite é {max}). Esconda o que está longe ou junte cenário parado. | |
| `desempenho.limite.shadow_lights` | Mais de uma luz com sombra: {n} (o limite é {max}). Deixe a sombra só na luz principal. | |
| `desempenho.limite.memory_mb` | Memória alta para um celular: {n} MB (o limite é {max} MB). Diminua imagens grandes e sons longos. | |
## U7 Física: ragdoll e tecido (André; Lara revisa)
| Chave | Texto | Obs. |
|---|---|---|
| `comp.ragdoll` | Boneco de pano | Unity "Ragdoll": the skeleton becomes bodies and joints; the script turns it on and off |
| `comp.cloth` | Tecido | flag, cape, curtain; draws itself |
| `campo.active` | Começa ligado | Ragdoll: starts fallen instead of animated |
| `campo.looseness` | Juntas soltas | 1 = like a person, less = stiffer |
| `campo.thickness` | Grossura | Ragdoll limbs, fraction of their length |
| `campo.pin` | Preso em | Cloth: top, left, top corners, none |
| `campo.stiffness` | Firmeza | Cloth: 0 stretches, 1 stiff like canvas |
| `campo.gust` | Rajadas | Cloth: how much the wind varies, 0 to 1 |
| `campo.colliders` | Encosta em | Cloth: objects with a sphere or capsule it goes around |
| `opcao.top_corners` | Cantos de cima | Cloth pin |
| `comp.spring_bones` | Ossos que balançam | hair, tail, ears, antenna, strap; Unity "Dynamic Bone" |
| `campo.first_bone` | Primeiro osso | Spring bones: the first one that sways; the ones below it sway too |
| `campo.on_bone` | No osso | Spring bones: part of the body the chains go around |
| `campo.to_bone` | Até o osso | Spring bones: that part goes from one bone to another |
| `campo.damping` | Amortecimento | Spring bones: 0 swings for a long time, 1 goes back without swinging |
| `campo.max_angle` | Ângulo máximo | Spring bones: the most each bone turns away from the animation |
| `problema.spring_without_model` | {objeto} tem ossos que balançam, mas não tem Modelo 3D. | |
| `conserto.spring_without_model` | Mova Ossos que balançam para o objeto do modelo. | |
| `problema.spring_value` | {objeto} tem um valor fora da faixa em Ossos que balançam. | |
| `conserto.spring_value` | Use Firmeza e Amortecimento de 0 a 1, Ângulo máximo até 180 e raio maior que 0. | |
| `comp.bone_attachment` | Preso a um osso | sword in the hand, hat on the head; Godot "BoneAttachment3D", Unreal "socket" |
| `problema.bone_attachment_without_model` | {objeto} segue um osso, mas o objeto pai não tem Modelo 3D. | |
| `conserto.bone_attachment_without_model` | Coloque este objeto dentro do objeto que tem o modelo. | |

## Sound of the place (`reverb_zone`, `doppler`)

| Key | Text | Notes |
|---|---|---|
| `comp.reverb_zone` | Zona de eco | cave, hall, bathroom, forest; Unity "Audio Reverb Zone" |
| `campo.doppler` | Doppler | Sound: the pitch rises while it comes closer and drops while it goes away; 0 = never, 1 = as in real life |
| `campo.reverb` | Eco | Sound: how much of it echoes in a Zona de eco, 0 to 1 |
| `campo.level` | Nível | general name of a level from 0 to 1 |
| `campo.fade_zone` | Borda | Zona de eco: meters past the edge where the echo fades out |
| `campo.room_eco` | Tamanho do lugar | Zona de eco: 0 = a small room, 1 = a huge cave |
| `campo.damping_eco` | Abafamento | Zona de eco: 0 = stone and tiles, 1 = curtains, plants and snow |
| `campo.level_eco` | Volume do eco | Zona de eco: 0 = none, 1 = as loud as the sound |
| `problema.reverb_value` | {objeto} tem um valor fora da faixa na Zona de eco. |  |
| `conserto.reverb_value` | Use raio e lados da área maiores que 0, borda de 0 ou mais, e tamanho do lugar, abafamento e volume do eco de 0 a 1. |  |
| `problema.doppler_without_far` | O som de {objeto} tem Doppler, mas não tem lugar (a distância em que some é 0). |  |
| `conserto.doppler_without_far` | Dê ao som uma distância em que ele some, como 40. |  |

## U8 Copies spread over an area (`scatter`)

| Key | Text | Notes |
|---|---|---|
| `comp.scatter` | Espalhar cópias | Unity "Terrain Detail / Trees": grass, stones, trees over an area, all drawn together |
| `campo.random_turn` | Giro ao acaso | Scatter: each copy faces a different side |
| `campo.tilt` | Inclinação | Scatter: how much a copy can lean |
| `campo.vary_color` | Varia a cor | Scatter: each copy gets a color between the object's and the object's times this one |
| `campo.on_ground` | Desce ao chão | Scatter: the copies come down on the terrain or on a fixed collider |
| `campo.ground_tag` | Etiqueta chão | Scatter: only objects with this tag get copies |
| `campo.reach` | Alcance | Scatter: how far above or below the object the ground can be |
| `campo.follow_slope` | Segue a rampa | Scatter: the copies lean with the ground |
| `campo.sink` | Afunda | Scatter: how deep the copies go into the ground |
| `campo.mask_image` | Máscara | Scatter: white = copies, black = none |
| `campo.seed` | Sorteio | Scatter: another number, other places |
| `problema.scatter_value` | {objeto} tem um valor inválido em Espalhar cópias. | the engine message says which one |
| `conserto.scatter_value` | Corrija o valor mostrado. | |
| `problema.scatter_source` | {objeto} tem Espalhar cópias, mas nada para copiar. | |
| `conserto.scatter_source` | Ponha uma Forma 3D ou um Modelo 3D no mesmo objeto. | |
| `problema.scatter_lod` | As cópias de {objeto} não trocam com as Versões leves. | |
| `conserto.scatter_lod` | Remova Versões leves; a Distância de Espalhar cópias diz onde elas acabam. | |
| `problema.scatter_collider` | As cópias de {objeto} não têm colisão: só um lugar vazio no meio da área barraria. | |
| `conserto.scatter_collider` | Remova a Colisão, ou ponha o que barra em um objeto separado. | |
| `problema.scatter_color` | As cópias de {objeto} ficam todas da mesma cor: o shader não lê a cor de cada uma. | |
| `conserto.scatter_color` | No shader, multiplique a cor por s.color.rgb, ou apague Varia a cor. | |
| `problema.scatter_no_ground` | As cópias de {objeto} não acham chão, e nenhuma aparece. | |
| `conserto.scatter_no_ground` | Ponha Colisão no chão, confira a Etiqueta chão ou desligue Desce ao chão. | |

## Modeling panel (models made from text)

| Key | Text | Notes |
|---|---|---|
| `add.modelo_texto` | Modelo para moldar | Add menu: a box with its measures, ready for the Modeling panel |
| `escultura.titulo` | Modelagem | panel of a model made from text (`models/x.sculta`), in the Scene tab |
| `escultura.recolher` | Recolher | closes the panel |
| `escultura.puxar` | Puxar | tool; key P |
| `escultura.borda` | Borda por dentro | tool; key I |
| `escultura.arredondar` | Arredondar | tool; key B |
| `escultura.dica` | Escolha uma ferramenta e arraste uma face do modelo. | no tool chosen |
| `escultura.dica_puxar` | Arraste uma face para fora ou para dentro. Shift anda mais rápido. |  |
| `escultura.dica_borda` | Arraste para a direita para criar uma face menor por dentro. |  |
| `escultura.dica_arredondar` | Arraste para a direita para arredondar as bordas da face. Perto de uma borda, arredonda só ela. |  |
| `escultura.dica_copia` | Esta peça é uma cópia. Para mudar, abra o texto e mude a peça original. | a tool is on and the mouse is over a piece made with inst() |
| `escultura.quanto_puxa` | {n} m | beside the mouse while pulling |
| `escultura.quanto_borda` | borda de {n} m | beside the mouse |
| `escultura.quanto_arredonda` | arredonda {n} m | beside the mouse |
| `escultura.sem_medidas` | Este modelo não tem medidas para mudar. Abra o texto e dê um nome a um número, como width = 1. |  |
| `escultura.erro` | Não deu para montar o modelo: {erro} | {erro} comes from the engine |
| `escultura.abrir_texto` | Abrir o texto | opens the code tab |
| `escultura.peso_um` | 1 peça · {t} triângulos |  |
| `escultura.peso_varios` | {p} peças · {t} triângulos |  |
