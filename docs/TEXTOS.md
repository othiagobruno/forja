# Forja: catálogo de textos do editor (PT-BR)

Versão 2.4, 16/12/2026 (efeitos de cena §21; recursos de jogo §20, sem aparelho real por enquanto; Brasa 2, editar jogando, ver no celular, serviços e assinatura) (painel Gerar app, carro, junta, problemas novos; DESIGN_SYSTEM 1.1). Dona: Lara (Produto). Voz: `DESIGN_SYSTEM.md` §6. Fluxos: `UX_FLUXOS.md`.

## 0. Como usar

- **Chave:** `area.elemento[.variante]`, minúsculas, sem acento, separada por ponto. Ex.: `inicio.criar`.
- **Variáveis:** entre chaves, `{nome}`, `{n}`. Plural com duas chaves: `_um` e `_varios`.
- **Onde mora:** sugestão para a Fernanda: `crates/forja_editor/src/ds/textos.rs`, com uma constante
  ou função por chave (sem dependência nova). Inglês em `TEXTOS_EN.md` (mesmas chaves; decisão do usuário, 17/12/2026).
- **Regras de voz:**
  1. Verbo no começo nos botões e comandos: "Criar jogo", "Abrir projeto".
  2. Frases curtas. Ponto final só em frases completas (dicas, erros), nunca em botões.
  3. Erro = o que houve + como resolver. Sem "Ops!", sem "você errou", sem "falha fatal".
  4. Reticências (…) só quando o botão abre outra janela ou pede mais dados.
  5. Atalhos no formato do Mac: ⌘ ⇧ ⌥ ⌃ ⌫; nunca "Ctrl" na v1.
  6. Termos do glossário (§1) sempre iguais em todas as telas.
  7. Rótulo de campo do inspetor (`campo.*`): até 14 caracteres, porque a coluna tem 96 px. A explicação
     completa vai na dica, que vem da descrição do esquema em `forja_core` (dono: Caio).
- **Fora do catálogo:** nomes de arquivo, nomes de objeto, código e o texto que a IA recebe pelo MCP.

## 1. Glossário

| Termo na interface | Significa | Não usar |
|---|---|---|
| jogo / projeto | a pasta do jogo (`forja.json`) | game, workspace |
| cena | uma tela ou fase do jogo | scene, level |
| objeto | item da cena | GameObject, entidade, nó |
| nome (do objeto) | o `id`, usado nos scripts | id, identificador |
| componente | parte de um objeto (forma, luz, som…) | component |
| molde | objeto escondido que os scripts copiam | prefab, template, inativo |
| etiqueta | marcador para os scripts acharem grupos | tag |
| script | arquivo de lógica `.rhai` | código-fonte, behaviour |
| jogar / parar | rodar o jogo no editor | play mode, executar |
| gerar app | compilar para celular | build, buildar |
| problema | erro ou aviso de cena ou script | issue, warning |
| IA | Claude Code, Codex ou outra ligada pelo MCP | agente, bot, LLM |

## 2. Comuns

| Chave | Texto | Obs. |
|---|---|---|
| `app.nome` | Forja | título da janela |
| `app.slogan` | Crie jogos de celular junto com a sua IA | tela inicial |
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
| `comum.escolher` | Escolher… | seletor vazio |
| `comum.escolher_arquivo` | Escolher arquivo… | botão que abre o seletor de arquivo (Firebase, chaves, ícone) |
| `comum.trocar` | Trocar… | ao lado de um arquivo já escolhido |
| `comum.carregando` | Carregando… | |
| `comum.ok` | Pronto | |
| `comum.tentar_de_novo` | Tentar de novo | |
| `comum.abrir_pasta` | Abrir pasta | |
| `comum.mostrar_detalhes` | Mostrar detalhes | log recolhido |
| `comum.ocultar_detalhes` | Ocultar detalhes | |

## 3. Tela inicial

| Chave | Texto | Obs. |
|---|---|---|
| `inicio.novo.titulo` | Novo jogo | título do diálogo pequeno aberto pelo cartão Novo jogo (UI_AUDITORIA 1) |
| `inicio.novo.nome_placeholder` | Nome do jogo | padrão atual "Meu Jogo" continua |
| `inicio.novo.nome_invalido` | Use pelo menos uma letra no nome. | botão desativado |
| `inicio.novo.previa` | Pasta: {pasta} · Pacote: {id} | |
| `inicio.novo.modelo` | Modelo | fase 2 |
| `inicio.novo.modelo.branco3d` | Em branco 3D | |
| `inicio.criar` | Criar jogo… | hoje "Criar…" |
| `inicio.criar.dialogo` | Onde salvar o jogo | título do seletor de pasta |
| `inicio.abrir` | Abrir projeto… | hoje "Abrir um projeto…" |
| `inicio.abrir.dialogo` | Abrir projeto Forja | |
| `inicio.abrir_existente` | Abrir este projeto | |
| `inicio.recentes` | Recentes | |
| `inicio.recente.aberto_em` | Aberto {quando} | "hoje", "ontem", "12/12" |
| `inicio.recente.sumiu` | Pasta não encontrada | cartão apagado |
| `inicio.recente.remover` | Remover da lista | |
| `inicio.vazio.titulo` | Comece seu primeiro jogo | sem recentes |
| `inicio.cartao.novo.titulo` | Novo jogo | Brasa 2: cartão 1 (acento) |
| `inicio.cartao.novo.texto` | Comece um jogo do zero. | |
| `inicio.cartao.abrir.titulo` | Abrir projeto | cartão 2 |
| `inicio.cartao.abrir.texto` | Continue um jogo que está no computador. | |
| `inicio.cartao.ia.titulo` | Conectar IA | cartão 3 (cor `ai`) |
| `inicio.cartao.ia.texto` | Ligue o Claude Code ou o Codex ao Forja. | |
| `tempo.agora` | agora há pouco | tempo relativo (Recentes) |
| `tempo.minutos_um` | há 1 minuto | |
| `tempo.minutos_varios` | há {n} minutos | |
| `tempo.horas_um` | há 1 hora | |
| `tempo.horas_varios` | há {n} horas | |
| `tempo.ontem` | ontem | |
| `tempo.dias_varios` | há {n} dias | até 6 dias; depois, a data "12/12" |
| `inicio.vazio.texto` | Crie um jogo em branco e peça para a sua IA montar a primeira fase. | |

## 4. Toolbar, activity bar, abas e status bar

| Chave | Texto | Obs. |
|---|---|---|
| `barra.projeto.abrir_outro` | Abrir outro projeto… | menu do projeto |
| `barra.projeto.configuracoes` | Configurações do projeto… | |
| `barra.projeto.tela_inicial` | Voltar à tela inicial | hoje "Tela inicial" |
| `barra.cena` | Cena: {nome} | |
| `barra.cena.nova` | Nova cena… | |
| `barra.cena.nova.titulo` | Nome da nova cena | diálogo |
| `barra.desfazer.dica` | Desfazer (⌘Z). Também desfaz o que a IA mudou | |
| `barra.refazer.dica` | Refazer (⇧⌘Z) | |
| `barra.jogar` | Jogar | dica: "Jogar (⌘P)" |
| `barra.pausar` | Pausar | dica "(⌘⇧P)" |
| `barra.continuar` | Continuar | |
| `barra.parar` | Parar | dica "(⌘P)" |
| `barra.gerar_app` | Gerar app | |
| `barra.gerar_app.android` | Android (APK de teste) | |
| `barra.gerar_app.ios` | iPhone (simulador) | |
| `barra.ia` | IA | dica "Painel da IA (⌘L)"; hoje "✨ Conectar IA" |
| `barra.jogar.dica` | Jogar (⌘P) | Brasa 2: grupo de ícones sem texto |
| `barra.pausar.dica` | Pausar (⌘⇧P) | |
| `barra.continuar.dica` | Continuar (⌘⇧P) | |
| `barra.parar.dica` | Parar (⌘P) | |
| `barra.trilha.projeto.dica` | Projeto: abrir outro, configurações, tela inicial | trilha "projeto / cena" |
| `barra.trilha.cena.dica` | Trocar de cena | |
| `barra.prefs.dica` | Preferências (⌘,) | |
| `barra.som.silenciar.dica` | Silenciar o jogo (só no editor) | alto-falante ao lado do Jogar; como o Mute Audio do Unity |
| `barra.som.ligar.dica` | Ligar o som do jogo (só no editor) | o mesmo botão, com o som desligado |
| `atividade.hierarquia` | Hierarquia | |
| `atividade.arquivos` | Arquivos | |
| `atividade.buscar` | Buscar | |
| `aba.cena` | Cena | |
| `aba.jogo` | Jogo | |
| `aba.nao_salvo.dica` | Mudanças não salvas | ponto na aba |
| `status.editando` | Editando | |
| `status.jogando` | Jogando | |
| `status.pausado` | Pausado | |
| `status.objetos_um` | {cena} · 1 objeto | |
| `status.objetos_varios` | {cena} · {n} objetos | |
| `status.problemas.dica` | {e} erros, {a} avisos. Clique para ver | |
| `status.ia_desconectada` | IA não conectada | clicável |
| `status.ia_aguardando` | Aguardando a IA | |
| `status.ia_conectada` | IA conectada | |
| `status.fps` | {n} fps | |
| `status.gerando` | Gerando {alvo}… | |
| `status.gerando_progresso` | {alvo} · {pct}% | Brasa 2: progresso sai da toolbar |
| `status.ao_vivo` | Jogando · edições ficam salvas | editar jogando |
| `status.celular_conectado` | Celular conectado · {ms} ms | barra de status; dica com o nome do aparelho |
| `status.celular_reconectando` | Reconectando ao celular… | |
| `status.celular_desconectado` | Celular desconectado | |

## 5. Aba Cena

| Chave | Texto | Obs. |
|---|---|---|
| `cena.adicionar` | Adicionar | hoje "+ Adicionar" (o + vira ícone) |
| `cena.ferramenta.mover` | Mover | dica "(W)" |
| `cena.ferramenta.girar` | Girar | "(E)" |
| `cena.ferramenta.escala` | Escala | "(R)" |
| `cena.encaixar` | Encaixar | snap; dica "Segure ⇧ para encaixar" |
| `cena.focar` | Focar na seleção | "(F)" |
| `cena.dica_navegacao` | Arraste para girar · Botão direito ou ⌥ para mover · Role para aproximar · F para focar · ⇧ para encaixar | hoje com " \| " |
| `cena.vazia.titulo` | Cena vazia | |
| `cena.vazia.texto` | Adicione um objeto ou peça para a sua IA montar a cena. | |
| `cena.travada_jogando` | Pare o jogo para editar a cena | obsoleto com editar jogando; não usar |
| `cena.ui_editar_no_jogo` | Itens de interface ficam na tela do aparelho. Ajuste a posição no Inspetor. | |

### 5.1 Menu Adicionar (modelos prontos)

| Chave | Texto | Nome do objeto criado |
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
| `add.grupo.formas` | Formas | separadores viram títulos |
| `add.grupo.luz_camera` | Luz e câmera | |
| `add.grupo.interface` | Interface | |

## 6. Aba Jogo

| Chave | Texto | Obs. |
|---|---|---|
| `jogo.aparelho` | Aparelho | iPhone, iPhone Pro Max, Android, iPad (nomes ficam) |
| `jogo.girar` | Girar a tela | hoje só "⟲" |
| `jogo.jogar_aqui` | Jogar aqui | |
| `jogo.mostrar_fps` | Mostrar FPS e objetos | |
| `jogo.fps_completo_um` | {fps} fps · {ms} ms · 1 objeto | pílula no canto da aba Jogo; ms com vírgula e 1 casa (16,7) |
| `jogo.fps_completo_varios` | {fps} fps · {ms} ms · {n} objetos | usar `plural()` com o anterior |
| `jogo.fps_curto` | {fps} fps | depois do clique na pílula |

## 7. Hierarquia

| Chave | Texto | Obs. |
|---|---|---|
| `hier.titulo` | Hierarquia | dica do ícone na activity bar |
| `hier.secao.objetos` | Objetos | Brasa 2: cabeçalho de seção da lista (não repete "Hierarquia") |
| `hier.add.dica` | Adicionar objeto | botão + do cabeçalho |
| `hier.buscar` | Buscar objeto | |
| `hier.sem_resultado` | Nenhum objeto com "{busca}" | |
| `hier.molde` | molde | etiqueta na linha |
| `hier.menu.duplicar` | Duplicar | atalho ⌘D à direita (sem espaços manuais) |
| `hier.menu.renomear` | Renomear | F2 |
| `hier.menu.excluir` | Excluir | ⌫ |
| `hier.menu.virar_molde` | Transformar em molde | |
| `hier.menu.desfazer_molde` | Usar como objeto normal | |
| `hier.menu.ocultar` | Ocultar no editor | fase 2 |
| `hier.menu.copiar_nome` | Copiar nome | para usar em script |
| `hier.menu.adicionar_filho` | Adicionar dentro | |
| `hier.soltar_raiz` | Solte aqui para tirar do grupo | arrastando |
| `hier.scripts` | Scripts | lista atual; some quando Arquivos existir |

## 8. Inspetor

| Chave | Texto | Obs. |
|---|---|---|
| `insp.titulo` | Inspetor | |
| `insp.pare_para_editar` | Pare o jogo para editar | obsoleto com editar jogando; não usar |
| `insp.secao.transformacao` | Transformação | Brasa 2: cabeçalho de seção (o componente põe em caixa alta) |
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
| `insp.etiquetas.placeholder` | moeda, inimigo | hoje "coin, enemy" |
| `insp.etiquetas.dica` | Separe por vírgula. Os scripts acham grupos com find_tag. | |
| `insp.add_componente` | Adicionar componente | hoje "+ Componente" |
| `insp.add_componente.buscar` | Buscar componente | |
| `insp.componente.remover` | Remover componente | |
| `insp.componente.restaurar` | Restaurar padrão | |
| `insp.componente.copiar` | Copiar valores | |
| `insp.componente.colar` | Colar valores | |
| `insp.nenhum_arquivo` | Nenhum arquivo deste tipo no projeto | |
| `insp.nenhum_objeto` | Nenhum objeto | lista vazia ao escolher objeto |
| `insp.buscar_arquivo` | Buscar arquivo | dentro da lista de arquivos |
| `insp.sem_resultado` | Nada com esse nome | busca da lista sem resultado |
| `insp.rodas_dica` | Coloque as rodas dentro do carro na Hierarquia | lista de rodas vazia |
| `insp.importar` | Importar arquivo… | fase 2 se depender de Arquivos |
| `insp.param.titulo` | Parâmetros | |
| `insp.param.novo` | Nome do parâmetro | placeholder; hoje "novo parâmetro" |
| `insp.param.add_numero` | Adicionar número | hoje "+ número" |
| `insp.param.add_texto` | Adicionar texto | |
| `insp.param.add_sim_nao` | Adicionar sim/não | |
| `insp.param.remover` | Remover parâmetro | |
| `insp.param.lista_so_ia` | Listas só podem ser editadas pela IA ou no arquivo. | |

## 9. Componentes, campos e opções

Revisão dos nomes de `inspector.rs`. Coluna "Hoje" só quando muda.

### 9.1 Componentes (`comp.<chave>`)

| Chave | Texto | Hoje |
|---|---|---|
| `comp.mesh` | Forma 3D | |
| `comp.model` | Modelo 3D | |
| `comp.sprite` | Imagem 2D | |
| `comp.light` | Luz | |
| `comp.camera` | Câmera | |
| `comp.rigidbody` | Corpo físico | |
| `comp.collider` | Colisão | Colisor |
| `comp.script` | Script | |
| `comp.audio` | Som | |
| `comp.particles` | Partículas | |
| `comp.trail` | Rastro | |
| `comp.text` | Texto na tela | |
| `comp.button` | Botão na tela | Botão de toque |
| `comp.joystick` | Joystick | |
| `comp.bar` | Barra | |
| `comp.vehicle` | Carro | |
| `comp.joint` | Junta | |

### 9.2 Campos (`campo.<chave>`)

| Chave | Texto | Hoje |
|---|---|---|
| `campo.shape` | Forma | |
| `campo.size` | Tamanho | |
| `campo.color` | Cor | |
| `campo.metallic` | Metálico | |
| `campo.roughness` | Aspereza | |
| `campo.emissive` | Brilho próprio | |
| `campo.texture` | Textura | |
| `campo.texture_tile` | Repetir a cada | Forma 3D; metros por repetição da textura (piso de azulejo); 0 = esticar a imagem inteira no objeto |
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
| `campo.orthographic` | Visão 2D | Altura 2D; antes "Visão 2D (altura)" (não cabia em 96 px) |
| `campo.follow` | Seguir | |
| `campo.follow_speed` | Rapidez | Rapidez; antes "Rapidez ao seguir" (não cabia em 96 px) |
| `campo.mass` | Massa | |
| `campo.gravity_scale` | Gravidade | |
| `campo.linear_damping` | Freio ao andar | Freio linear |
| `campo.angular_damping` | Freio ao girar | Freio de giro |
| `campo.lock_rotation` | Não girar | Travar giro |
| `campo.lock_2d` | Só em 2D | Travar em 2D |
| `campo.sensor` | Só detectar | |
| `campo.friction` | Atrito | |
| `campo.bounce` | Quique | |
| `campo.params` | Parâmetros | |
| `campo.volume` | Volume | |
| `campo.looped` | Repetir | |
| `campo.pitch` | Tom | Som: 1 = o do arquivo, 2 = uma oitava acima |
| `campo.channel` | Canal | Som: effects, music, voice ou um nome do jogo |
| `campo.near_som` | Cheio até | Som, campo `near`, em metros |
| `campo.far_som` | Alcance | Som, campo `far`, em metros; 0 = igual em todo lugar |
| `campo.falloff` | Queda | Som: curva da distância |
| `campo.far_muffle` | Abafa longe | Som: 0 = nada, 1 = bem abafado |
| `campo.fade_in_som` | Sobe em | Som, campo `fade_in`, em segundos |
| `campo.bpm` | Batidas/min | Som |
| `campo.rate` | Por segundo | Por segundo; antes "Partículas por segundo" (não cabia em 96 px) |
| `campo.lifetime` | Duração | |
| `campo.speed` | Velocidade | |
| `campo.spread` | Abertura | |
| `campo.direction` | Direção | |
| `campo.gravity` | Gravidade | |
| `campo.size_end` | Tamanho final | |
| `campo.text` | Texto | |
| `campo.anchor` | Canto da tela | Posição |
| `campo.offset` | Deslocamento | |
| `campo.action` | Nome da ação | Ação |
| `campo.label` | Texto do botão | Rótulo |
| `campo.key` | Tecla | Tecla; antes "Tecla no computador" (não cabia em 96 px) |
| `campo.value` | Valor | |
| `campo.sky_color` | Cor do céu | Céu |
| `campo.ambient_color` | Luz ambiente | Luz ambiente; antes "Cor da luz ambiente" (não cabia em 96 px) |
| `campo.ambient_brightness` | Força ambiente | Força ambiente; antes "Força da luz ambiente" (não cabia em 96 px) |
| `campo.fog_end` | Névoa até | |
| `campo.bloom` | Brilho (bloom) | Brilho (bloom); antes "Brilho extra (bloom)" (não cabia em 96 px) |
| `campo.gravity_cena` | Gravidade | settings.gravity; antes "Gravidade da cena" (não cabia em 96 px) |
| `campo.wheels` | Rodas | Carro |
| `campo.object` | Objeto da roda | Carro; hoje "Objeto" |
| `campo.steer` | Volante | Carro, por roda; antes "Vira com o volante" (não cabia em 96 px) |
| `campo.drive` | Recebe o motor | Carro, por roda |
| `campo.wheel_radius` | Raio da roda | Carro |
| `campo.engine_force` | Força do motor | Carro |
| `campo.brake_force` | Força do freio | Carro |
| `campo.max_speed` | Vel. máxima | Carro; antes "Velocidade máxima" (não cabia em 96 px) |
| `campo.max_steer` | Giro máximo | Carro; hoje "Giro do volante"; antes "Ângulo do volante" (não cabia em 96 px) |
| `campo.grip` | Aderência | Carro |
| `campo.suspension_travel` | Curso da mola | Carro; antes "Curso da suspensão" (não cabia em 96 px) |
| `campo.suspension_hz` | Dureza da mola | Carro; antes "Dureza da suspensão" (não cabia em 96 px) |
| `campo.suspension_damping` | Amortecimento | Carro |
| `campo.slide_grip` | Ader. ao deslizar | Veículo: parte da aderência que sobra escorregando; 1 = a mesma |
| `campo.stability` | Estabilidade | Veículo: graus de lado antes de se endireitar; 0 = desligado |
| `campo.balance` | Equilíbrio | Veículo de 2 rodas: inclinação máxima na curva; 0 = desligado |
| `campo.gears` | Marchas | Veículo: até que parte da velocidade vai cada uma |
| `campo.rpm` | Giro do motor | Veículo: parado e no limite, por minuto |
| `campo.engine_curve` | Curva do motor | Veículo: pontos de giro e força, de 0 a 1 |
| `campo.camber` | Cambagem | Carro, por roda, em graus; negativo = topo para dentro |
| `campo.steer_angle` | Giro da roda | Carro, por roda, em graus; vazio = o do veículo, negativo = lado contrário |
| `campo.wheel_offset` | Afastamento | Carro, por roda, em metros |
| `comp.model_part` | Parte do modelo | uma peça do modelo 3D de outro objeto (porta, tampa) que vira objeto |
| `campo.of` | Do objeto | Parte do modelo: quem tem o modelo 3D |
| `campo.part` | Peça | Parte do modelo: nome da peça no arquivo 3D |
| `campo.to` | Preso em | Junta |
| `campo.anchor_junta` | Ponto preso | Junta, campo `anchor`. Hoje aparece "Canto da tela" (bug: mesmo nome do campo de interface); antes "Ponto de encaixe" (não cabia em 96 px) |
| `campo.to_anchor` | Ponto no outro | Junta; hoje "Ponto no outro"; antes "Encaixe no outro objeto" (não cabia em 96 px) |
| `campo.axis` | Eixo | Junta |
| `campo.min` | Limite mínimo | Junta; na Câmera cinema, um canto da caixa de onde a câmera não sai |
| `campo.max` | Limite máximo | Junta; na Câmera cinema, o outro canto |
| `campo.length` | Comprimento | Junta |
| `campo.motor_speed` | Vel. do motor | Junta; antes "Velocidade do motor" (não cabia em 96 px) |
| `campo.motor_force` | Força do motor | Junta |
| `campo.spring_hz` | Dureza da mola | Junta |
| `campo.spring_damping` | Amortecimento | Junta |
| `campo.break_force` | Resistência | Junta; hoje "Quebra com força"; antes "Força para quebrar" (não cabia em 96 px) |
| `campo.collide` | Batem entre si | Junta |
| `campo.width_end` | Largura final | Rastro |
| `campo.flat` | No chão | Rastro; marca de pneu; antes "Deitado no chão" |
| `campo.on` | Começa ligado | Rastro |
| `campo.fit` | Usar o modelo | Colisão, só com Modelo 3D; antes "Seguir o modelo" |

As dicas dos campos vêm das descrições do esquema em `forja_core` (hoje sem acento). Ver risco R2.

### 9.3 Opções (`opcao.<valor>`)

| Chave | Texto | Hoje |
|---|---|---|
| `opcao.box` | Caixa | |
| `opcao.sphere` | Esfera | |
| `opcao.capsule` | Cápsula | |
| `opcao.cylinder` | Cilindro | |
| `opcao.cone` | Cone | |
| `opcao.plane` | Plano | |
| `opcao.torus` | Anel | |
| `opcao.fixed` | Colado | Junta |
| `opcao.hinge` | Dobradiça | Junta |
| `opcao.ball` | Engate de bola | Junta |
| `opcao.slider` | Trilho | Junta |
| `opcao.rope` | Corda | Junta |
| `opcao.spring` | Mola | Junta |
| `opcao.hull` | Contorno simples | Colisão > Usar o modelo |
| `opcao.exact` | Cada detalhe | Colisão > Usar o modelo; só para objeto parado |
| `opcao.directional` | Sol | |
| `opcao.point` | Lâmpada | |
| `opcao.spot` | Holofote | |
| `opcao.dynamic` | Cai e colide | Dinâmico |
| `opcao.static` | Parado | |
| `opcao.kinematic` | Movido por script | Guiado por script |
| `opcao.top_left` | Cima, esquerda | Cima esq. |
| `opcao.top` | Cima | |
| `opcao.top_right` | Cima, direita | Cima dir. |
| `opcao.left` | Esquerda | |
| `opcao.center` | Centro | |
| `opcao.right` | Direita | |
| `opcao.bottom_left` | Baixo, esquerda | Baixo esq. |
| `opcao.bottom` | Baixo | |
| `opcao.bottom_right` | Baixo, direita | Baixo dir. |
| `opcao.portrait` | Em pé | projeto |
| `opcao.do_objeto` | Do objeto | Colisão > Forma e Tamanho: usa a forma e o tamanho do próprio objeto; no lugar da chave "usar próprio" (UI_AUDITORIA 8) |
| `opcao.landscape` | Deitado | projeto |

## 10. Código e Arquivos

| Chave | Texto | Obs. |
|---|---|---|
| `codigo.salvar` | Salvar | dica "(⌘S)" |
| `codigo.erro_linha` | Linha {l}, coluna {c}: {mensagem} | faixa no topo |
| `codigo.novo_script` | Novo script… | |
| `codigo.novo_script.titulo` | Nome do script | diálogo; sugere `{objeto}.rhai` |
| `codigo.novo_script.modelo` | // Roda uma vez quando o objeto aparece.\nfn on_start() {\n}\n\n// Roda a cada quadro. dt = segundos desde o último quadro.\nfn on_update(dt) {\n}\n | conteúdo do arquivo novo |
| `codigo.buscar` | Buscar | |
| `codigo.substituir` | Substituir | |
| `codigo.substituir_tudo` | Substituir tudo | |
| `codigo.ir_para_linha` | Ir para a linha… | |
| `codigo.resultados` | {i} de {n} | |
| `codigo.conflito` | A IA mudou este script enquanto você editava. | barra |
| `codigo.conflito.usar_ia` | Usar a versão da IA | |
| `codigo.conflito.manter` | Manter a minha | |
| `arquivos.titulo` | Arquivos | |
| `arquivos.novo_script` | Novo script… | |
| `arquivos.nova_cena` | Nova cena… | |
| `arquivos.mostrar_finder` | Mostrar no Finder | |
| `arquivos.excluir` | Mover para a lixeira | |
| `arquivos.excluido` | {arquivo} movido para a lixeira | toast com ação Desfazer |
| `arquivos.vazio` | Nenhum arquivo ainda. Crie um script ou peça para a IA. | |

## 11. Painel IA

| Chave | Texto | Obs. |
|---|---|---|
| `ia.titulo` | IA | |
| `ia.conectar.titulo` | Conecte sua IA | hoje janela "Conectar IA" |
| `ia.conectar.texto` | Copie o comando, cole no terminal e depois peça o que quiser. O que a IA mudar aparece aqui na hora, e ⌘Z desfaz. | |
| `ia.conectar.passo1` | 1. Escolha a sua IA | |
| `ia.conectar.passo2` | 2. Copie o comando | |
| `ia.conectar.passo3` | 3. Cole no terminal e aperte Enter | |
| `ia.conectar.passo4` | 4. Peça algo para a IA. Este painel muda sozinho quando ela se conectar. | |
| `ia.claude_code` | Claude Code | nome do produto |
| `ia.codex` | Codex | nome do produto |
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
| `ia.mudanca.arquivo_criado` | criou {arquivo} | hoje "{f} foi criado" |
| `ia.mudanca.arquivo_mudou` | mudou {arquivo} | hoje "{f} mudou" |
| `ia.ver` | Ver | |
| `ia.desfazer` | Desfazer | |
| `ia.desfazer.pergunta_um` | Desfazer esta mudança e a que veio depois? | diálogo de confirmação (`ds::dialogo`), quando há 1 mudança depois |
| `ia.desfazer.pergunta_varios` | Desfazer esta mudança e as {n} que vieram depois? | |
| `ia.desfazer.feito_um` | Mudança da IA desfeita | Console |
| `ia.desfazer.feito_varios` | {n} mudanças da IA desfeitas | |
| `ia.desfazer.parcial_um` | 1 mudança desfeita. O resto parou porque {erro} | aviso no Console |
| `ia.desfazer.parcial_varios` | {n} mudanças desfeitas. O resto parou porque {erro} | |
| `ia.desfazer.falhou` | Não deu para desfazer: {erro} | quando nada foi desfeito |
| `ia.sugestoes.titulo` | Ideias para pedir | |
| `ia.sugestoes.1` | Crie uma fase com 10 moedas e um personagem que pula. | |
| `ia.sugestoes.2` | Adicione um placar no topo e uma tela de vitória. | |
| `ia.sugestoes.3` | Deixe o jogo mais bonito: cores, luz e partículas ao pegar moeda. | |
| `ia.sugestoes.4` | Jogue a fase com um bot e me diga se dá para vencer. | |
| `ia.pedir_para_ia` | Pedir para a IA | atalho para o painel |

## 12. Paleta de comandos e atalhos

| Chave | Texto | Obs. |
|---|---|---|
| `paleta.placeholder` | Buscar comando, objeto, arquivo ou cena | |
| `paleta.dica` | > comandos   @ objetos   # arquivos | |
| `paleta.vazio` | Nada encontrado para "{busca}" | |
| `paleta.grupo.recentes` | Recentes | |
| `paleta.grupo.comandos` | Comandos | |
| `paleta.grupo.objetos` | Objetos | |
| `paleta.grupo.arquivos` | Arquivos | |
| `paleta.grupo.cenas` | Cenas | |
| `paleta.indisponivel.sem_selecao` | Selecione um objeto primeiro | motivo de comando desativado |
| `paleta.indisponivel.jogando` | Pare o jogo primeiro | |
| `atalhos.titulo` | Atalhos | ⌘⇧/ |

### 12.1 Comandos (`cmd.*`), um para cada ação

| Chave | Texto | Atalho |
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
| `cmd.buscar` | Buscar | ⌘F (no código: no arquivo; fora: busca do painel ativo) |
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

## 13. Build e Configurações do projeto

| Chave | Texto | Obs. |
|---|---|---|
| `build.titulo` | Gerar app | aba do painel inferior; glossário: não usar "build" na tela. Mesmo nome do botão da barra de cima de propósito: o botão abre esta aba |
| `build.gerando` | Gerando {alvo}… | |
| `build.primeira_vez` | A primeira vez leva alguns minutos. | |
| `build.etapa.conferir` | Conferindo o projeto | |
| `build.etapa.compilar` | Compilando o motor | |
| `build.etapa.montar` | Montando o app | |
| `build.pronto` | {alvo} pronto | toast e painel |
| `build.cancelar` | Cancelar | |
| `build.cancelado` | Geração cancelada | |
| `build.falhou` | Não deu para gerar o {alvo}. | seguido da causa |
| `build.conserto` | Como resolver: {conserto} | |
| `build.bloqueado_problemas` | Corrija {n} problemas na cena antes de gerar o app. | |
| `build.instalar` | Instalar no {aparelho} | fase 2 |
| `build.alvo.android` | APK de Android | |
| `build.alvo.ios` | app de iPhone | |
| `build.gerar` | Gerar | botão principal do painel |
| `build.resultado` | {alvo}, {tamanho} em {tempo} | linha do resultado |
| `build.tamanho` | {n} MB | uma casa decimal com vírgula: "84,0 MB" |
| `build.tempo_seg` | {s} s | |
| `build.tempo_min` | {m} min {s} s | segundos com 2 dígitos |
| `build.chip.pronto` | Pronto | etiqueta do resultado |
| `build.chip.falhou` | Falhou | etiqueta do resultado |
| `build.parou_na_etapa` | {alvo}: parou em "{etapa}" | |
| `build.etapa_nome.validate` | Conferir o projeto | nome da etapa que falhou |
| `build.etapa_nome.environment` | Ferramentas do computador | |
| `build.etapa_nome.package` | Montar o pacote | |
| `build.etapa_nome.compile` | Compilar | |
| `build.etapa_nome.gradle` | Preparar o Android (Gradle) | |
| `build.etapa_nome.sign` | Assinar | |
| `build.problemas_antes_um` | 1 problema para resolver antes | hoje "problema(s)" |
| `build.problemas_antes_varios` | {n} problemas para resolver antes | |
| `build.erro_desconhecido` | A geração parou sem explicar o motivo. Abra o registro para ver os detalhes. | hoje "erro desconhecido" |
| `build.erro_cli_nao_abriu` | Não deu para abrir a ferramenta de geração ({caminho}). Reinstale o Forja. | hoje "nao deu para abrir a CLI" |
| `build.erro_cli_sem_resposta` | A geração terminou sem resposta. Abra o registro para ver os detalhes. | hoje "a CLI terminou sem resposta" |
| `build.registro_vazio` | O registro da geração aparece aqui. | hoje "O log do build aparece aqui." |
| `build.abrir_registro` | Abrir registro | hoje "Abrir log" |
| `build.abrir_pasta` | Mostrar no Finder | hoje "Abrir pasta"; revela o arquivo gerado |
| `build.copiar_instalar` | Copiar comando de instalação | dica mostra o comando |
| `build.ambiente.titulo` | Preparar o computador | |
| `build.ambiente.ok` | Pronto | |
| `build.ambiente.falta` | Falta instalar | |
| `build.ambiente.checando` | Conferindo… | |
| `build.ambiente.conferir_de_novo` | Conferir de novo | |
| `build.ambiente.conferir.dica` | Confere o Android SDK, o NDK, o Java, o Xcode e o Rust. | |
| `build.ambiente.opcional` | opcional | etiqueta ao lado do item |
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
| `proj.icone` | Ícone do app | Configurações do projeto |
| `proj.icone.dica` | PNG quadrado, 1024 × 1024, sem transparência | ao lado do ícone vazio; a App Store recusa ícone transparente (PIPELINE_BUILD §5) |
| `proj.nav.grupo_projeto` | Projeto | grupo da navegação à esquerda (janela grande de Configurações) |
| `proj.nav.grupo_lojas` | Lojas | |
| `proj.nav.grupo_servicos` | Serviços | |
| `proj.nav.geral` | Geral | nome, id, versão, ícone, orientação, cena inicial |
| `proj.nav.android` | Android | |
| `proj.nav.iphone` | iPhone | |
| `proj.nav.assinatura` | Assinatura | |
| `proj.nav.firebase` | Firebase | Analytics, travamentos e valores remotos |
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
| `proj.ios.esconder_barra` | Esconder a barra de status | `ios.status_bar_hidden`; hora e bateria somem durante o jogo |
| `opcao.iphone` | iPhone | |
| `opcao.ipad` | iPad | |

## 14. Problemas (texto humano por código de `forja_core::validate`)

O editor mostra `problema.<code>` e, abaixo, `conserto.<code>`, pela chave `code` do problema. A IA continua recebendo a mensagem original. Variável: `{objeto}` = objeto do problema (o motor não guarda à parte o nome do alvo ou da roda; quando precisar dele, mostre também a mensagem original).

### 14.1 O que houve

| Chave | Texto |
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
| `problema.missing_target` | {objeto} segue ou olha para um objeto que não existe. | câmera, Câmera cinema (Seguir, Olhar para), Trilho câmera e Acha caminho |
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

### 14.2 Como resolver

| Chave | Texto |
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

## 15. Console, Problemas, toasts, erros e diálogos

| Chave | Texto | Obs. |
|---|---|---|
| `console.titulo` | Console | hoje "Atividade" |
| `console.limpar` | Limpar | |
| `console.filtro.tudo` | Tudo | |
| `console.filtro.avisos` | Avisos | |
| `console.filtro.erros` | Erros | |
| `problemas.titulo` | Problemas | contagem em Badge, não entre parênteses |
| `problemas.nenhum` | Nenhum problema nesta cena | título do vazio (`ds::EmptyState`) |
| `problemas.vazio.texto` | Tudo certo para jogar e gerar o app. | linha de baixo do vazio |
| `console.vazio.titulo` | Nada por aqui ainda | vazio do Console |
| `console.vazio.texto` | Mensagens do jogo, dos scripts e da IA aparecem aqui. | |
| `problemas.mostrar` | Mostrar | seleciona e foca |
| `problemas.arquivo_linha` | {arquivo}, linha {linha} | problema nos dados do jogo (`data/*.json`) |
| `problemas.conserto` | Conserto: | antes da sugestão |
| `problemas.abrir_dados` | Abrir o arquivo nesta linha | dica da linha de um problema de dados |
| `toast.projeto_aberto` | {nome} aberto | hoje "Projeto aberto: {nome}" |
| `toast.projeto_criado` | {nome} criado. Conecte sua IA para começar. | com ação `ia.pedir_para_ia` |
| `toast.salvo` | Salvo | |
| `toast.copiado` | Copiado | |
| `toast.corrija_antes_de_jogar` | Corrija {n} problemas antes de jogar. | |
| `toast.erro_no_script` | Erro em {arquivo}, linha {l} | ação "Abrir" |
| `toast.ia_mudou_cena` | A IA {resumo} | ex.: "A IA criou moeda e mudou player" |
| `toast.ia_mudou_script` | A IA mudou {arquivo} | |
| `toast.excluido` | Excluído · Desfazer | DS 1.1 §5; com filhos: "{nome} e mais {n} excluídos · Desfazer" |
| `toast.excluido_varios` | {nome} e mais {n} excluídos · Desfazer | |
| `toast.renomeou` | "{antigo}" agora se chama "{novo}". | |
| `insp.renomear_nos_scripts` | Atualizar nos scripts | troca o nome antigo pelo novo nos scripts listados |
| `toast.renomeou_scripts` | "{antigo}" agora se chama "{novo}". Usado em: {scripts}. | com ação `insp.renomear_nos_scripts` |
| `erro.pasta_sem_projeto` | Esta pasta não tem um jogo do Forja. Escolha a pasta que tem o arquivo forja.json. | |
| `erro.projeto_ja_existe` | Já existe um jogo nesta pasta. | |
| `erro.nome_repetido` | Já existe um objeto chamado "{nome}". Escolha outro nome. | hoje junta vazio e repetido |
| `erro.nome_vazio` | O nome não pode ficar vazio. | |
| `erro.nao_gravou` | Não deu para salvar {arquivo}. Confira se a pasta existe e se há espaço no disco. | |
| `erro.nao_leu` | Não deu para abrir {arquivo}. | |
| `erro.cena_com_erro_no_disco` | A cena no disco tem um erro e não foi carregada. Peça para a IA corrigir ou desfaça a última mudança. | hoje sem acento |
| `erro.id_pacote_invalido` | Use letras minúsculas, números e pontos, como com.estudio.jogo. | |
| `dialogo.salvar_antes.titulo` | Salvar as mudanças em {arquivo}? | |
| `dialogo.salvar_antes.texto` | Se não salvar, as mudanças serão perdidas. | |
| `dialogo.desfazer_ate` | Desfazer esta mudança e as {n} que vieram depois? | |
| `dialogo.restaurar_prefs` | Voltar todas as preferências ao padrão? | |

## 16. Preferências

| Chave | Texto |
|---|---|
| `prefs.titulo` | Preferências |
| `prefs.buscar` | Buscar preferência |
| `prefs.geral` | Geral |
| `prefs.abrir_ultimo` | Abrir o último projeto ao iniciar |
| `prefs.idioma` | Idioma do editor | Geral; lista `prefs.idioma.*`; inglês em `TEXTOS_EN.md` |
| `prefs.idioma.dica` | Muda na hora. Texto que ainda não tem tradução aparece em português. | |
| `prefs.idioma.pt` | Português | sempre no próprio idioma |
| `prefs.idioma.en` | English | sempre no próprio idioma |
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

## 18. Editar jogando e ver no celular (TEMPO_REAL)

Modo de teste no emulador Android liberado pelo usuário em 17/12/2026 (dono: Mateus). Simulador de iPhone e aparelho real continuam parados.

| Chave | Texto | Obs. |
|---|---|---|
| `ao_vivo.primeira_vez` | Você pode editar com o jogo rodando. O que você e a IA mudarem fica salvo; o que o jogo mexer sozinho, não. | dica única |
| `ao_vivo.valor_vivo.dica` | Valor ao vivo no jogo | campo do inspetor jogando |
| `ao_vivo.criado_pelo_jogo` | criado pelo jogo | etiqueta na hierarquia |
| `ao_vivo.criado_aviso` | Este objeto foi criado pelo jogo e some ao parar. Para mudar todos, edite o molde. | inspetor e toast da hierarquia; o objeto fica só leitura |
| `ao_vivo.ver_molde` | Ver o molde | botão no inspetor do objeto criado pelo jogo |
| `ao_vivo.outra_cena` | O jogo está em outra cena. O que você mudar aqui vale na próxima vez que ela abrir. | inspetor |
| `ao_vivo.aplicar_no_molde` | Aplicar no molde | fase 2 (hoje o objeto criado pelo jogo é só leitura) |
| `ao_vivo.guardar_estado` | Guardar posição atual na cena | menu do objeto jogando |
| `ao_vivo.reiniciar_objeto` | Reiniciar este objeto | roda on_start de novo |
| `ao_vivo.reiniciar_cena` | Reiniciar a cena | |
| `ao_vivo.script_atualizado` | {arquivo} atualizado no jogo | toast |
| `ao_vivo.script_erro` | {arquivo} tem um erro. O jogo continua com a versão anterior. | toast e barra no Código |
| `celular.ver` | Ver no celular | Modo de teste, no painel Gerar app; também na paleta |
| `celular.ver.dica` | Abre o jogo no emulador Android e mostra cada mudança na hora, sem gerar o app de novo. |  |
| `celular.titulo` | Modo de teste | bloco separado das opções de gerar, no painel Gerar app (decisão do usuário, 17/12) |
| `celular.instalar_player` | Instalar o Player Forja | primeira vez no aparelho |
| `celular.instalar.texto` | Na primeira vez, o celular precisa do Player Forja. Leva cerca de 1 minuto. | |
| `celular.procurando` | Procurando aparelhos… | |
| `celular.nenhum` | Nenhum emulador Android aberto. Abra um para testar o jogo nele. | só emulador Android por enquanto |
| `celular.abrir_emulador` | Abrir emulador Android | |
| `celular.abrir_simulador` | Abrir simulador de iPhone | fase 2 (simulador parado por decisão do usuário) |
| `celular.ajuda_usb` | Como ativar a depuração USB | fase 2 (aparelho real) |
| `celular.wifi` | Conectar pela rede Wi-Fi | fase 2 (aparelho real) |
| `celular.codigo` | Digite este código no Player Forja: {codigo} | fase 2 |
| `celular.codigo_expira` | O código vale por 2 minutos. | fase 2 |
| `celular.codigo_bloqueado` | Muitas tentativas erradas. Tente de novo em 1 minuto. | fase 2 |
| `celular.enviando` | Enviando o jogo para o celular… {pct}% | |
| `celular.conectado` | Conectado a {aparelho} | |
| `celular.desconectar` | Desconectar | |
| `celular.reiniciar` | Reiniciar jogo | botão do Modo de teste; não reinstala nada |
| `celular.parar` | Parar | encerra o Modo de teste; o emulador continua aberto |
| `celular.parado` | Modo de teste parado | toast |
| `celular.fechar_emulador` | Fechar o emulador | depois de Parar |
| `celular.fechar_emulador.dica` | O emulador gasta CPU do Mac. Feche quando terminar de testar. | |
| `celular.deixar_aberto` | Deixar aberto | depois de Parar |
| `celular.abrindo_emulador` | Abrindo o emulador… Pode levar 1 minuto. | |
| `celular.sem_emulador` | O emulador Android não está instalado. Veja em Preparar o computador. | com botão para `build.ambiente.titulo` |
| `celular.reiniciar_para_ver` | Esta mudança só aparece no celular depois de reiniciar o jogo. | com o botão `celular.reiniciar`; ex.: Configurações do projeto |
| `celular.nao_e_o_app` | O Modo de teste não é o app final. Para publicar, use Gerar app. | linha discreta embaixo do bloco |
| `status.celular_conectado.dica` | {aparelho}. Cada mudança chega em {ms} ms. | |
| `celular.desconectou` | {aparelho} desconectou. Tentando de novo… | toast |
| `celular.iphone_em_breve` | iPhone fica para depois. Por enquanto, o Modo de teste usa o emulador Android. |  |
| `console.origem_celular` | celular | etiqueta das linhas vindas do aparelho |
| `cmd.ver_no_celular` | Ver no celular | comando da paleta |
| `cmd.parar_celular` | Parar o modo de teste | comando da paleta |
| `cmd.reiniciar_celular` | Reiniciar o jogo no celular | comando da paleta |
| `cmd.reiniciar_cena` | Reiniciar a cena | comando da paleta |

## 19. Serviços e assinatura (`SERVICOS_MOBILE.md`)

| Chave | Texto | Obs. |
|---|---|---|
| `servicos.titulo` | Serviços | painel |
| `servicos.dica` | Firebase, anúncios, compras, notificações e login. Sem configurar, tudo funciona em modo teste. | topo do painel |
| `servicos.estado.desligado` | Desligado | etiqueta |
| `servicos.estado.teste` | Modo teste | etiqueta; serviço ligado sem configuração completa |
| `servicos.estado.pronto` | Pronto | etiqueta |
| `servicos.estado.falta` | Falta configurar | etiqueta; com a lista do que falta |
| `servicos.ver_guia` | Ver o passo a passo | link para `docs/guias` |
| `servicos.firebase` | Firebase | |
| `servicos.firebase.arquivo_android` | Arquivo do Android (google-services.json) | |
| `servicos.firebase.arquivo_ios` | Arquivo do iPhone (GoogleService-Info.plist) | |
| `servicos.analytics` | Analytics | |
| `servicos.analytics.dica` | Mostra no Firebase o que os jogadores fazem: fases, compras e anúncios. | |
| `servicos.crashlytics` | Relatório de travamentos | Crashlytics |
| `servicos.crashlytics.dica` | Avisa quando e onde o jogo trava no celular. | |
| `servicos.remote` | Valores remotos | Remote Config |
| `servicos.remote.dica` | Mude valores do jogo pelo Firebase, sem publicar versão nova. | |
| `servicos.remote.padroes` | Valores padrão | usados sem internet |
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
| `servicos.consentimento` | Consentimento de privacidade | UMP e ATT; sempre ligado |
| `servicos.consentimento.dica` | O jogo pede o consentimento antes do primeiro anúncio, como exigem a Europa e a Apple. | |
| `servicos.compras` | Compras no app | |
| `servicos.compras.produto` | Produto | |
| `servicos.compras.id` | Id do produto na loja | |
| `servicos.compras.tipo.consumivel` | Some ao usar (moedas, vidas) | consumable |
| `servicos.compras.tipo.permanente` | Fica para sempre (remover anúncios) | permanent |
| `servicos.compras.tipo.assinatura` | Assinatura (renova sozinha, como um passe do mês) | subscription; só aparece quando o core aceita |
| `servicos.compras.add` | Adicionar produto | |
| `servicos.compras.loja_teste` | Sem as lojas configuradas, as compras usam uma loja de teste. | |
| `servicos.login` | Login | |
| `servicos.login.google` | Continuar com o Google | também o texto do botão no jogo |
| `servicos.login.apple` | Continuar com a Apple | também o texto do botão no jogo |
| `servicos.login.google_web` | Client ID web do Google | nome que o Google usa; vem do console do Firebase |
| `servicos.login.google_ios` | Client ID do iPhone | vem do GoogleService-Info.plist |
| `servicos.login.apple_obrigatorio` | No iPhone, a Apple exige o login com Apple quando há login com Google. | |
| `servicos.login.apagar_conta` | Apagar conta | exigência da Apple |
| `proj.assinatura` | Assinatura | seção das Configurações do projeto |
| `proj.assinatura.dica` | Necessária para gerar o app para as lojas e para aparelhos de verdade. | |
| `proj.assinatura.android_chave` | Chave de envio do Android | arquivo .jks |
| `proj.assinatura.android_alias` | Alias da chave | |
| `proj.assinatura.android_senha` | Senha da chave | campo de senha; o valor vai direto para as Chaves do macOS |
| `proj.assinatura.senha_guardada` | Senha guardada nas Chaves do macOS | estado, com `comum.trocar` |
| `proj.assinatura.senha_falta` | Nenhuma senha guardada | estado |
| `proj.assinatura.android_senha_dica` | A senha fica guardada nas Chaves do macOS, não no projeto. | Keychain, serviço forja-android |
| `proj.assinatura.so_neste_mac` | Os caminhos das chaves ficam só neste Mac. Em outro computador, informe de novo. | ~/.forja/signing |
| `proj.assinatura.jks_dentro_do_projeto` | A chave não pode ficar dentro da pasta do jogo, que vai para o GitHub. Mova o arquivo para fora e escolha de novo. | erro |
| `proj.assinatura.apple_time` | Time da Apple (Team ID) | |
| `proj.assinatura.apple_envio` | Envio ao TestFlight | chave da API |
| `proj.assinatura.apple_chave` | Chave da API (.p8) | |
| `proj.assinatura.apple_issuer` | Issuer ID | nome usado pela Apple |
| `proj.assinatura.apple_key_id` | Key ID | nome usado pela Apple |
| `proj.assinatura.fora_do_projeto` | Guarde este arquivo fora da pasta do jogo. | aviso se o arquivo estiver dentro do projeto |
| `barra.gerar_app.android_loja` | Android para a loja (AAB) | Etapa 0 |
| `barra.gerar_app.iphone_aparelho` | iPhone de verdade | Etapa 0 |
| `barra.gerar_app.iphone_loja` | iPhone para a loja (TestFlight) | Etapa 0 |

## 20. Recursos de jogo (`RECURSOS_JOGO.md`)

Chaves alinhadas ao esquema entregue (2D, mapa de blocos e caminhos, commit e43a50c); o resto
ainda é proposta. Se o nome no esquema mudar, me avise que eu troco a chave. Rótulos com até 14 letras (regra 7).

### 20.1 Componentes, campos e opções

| Chave | Texto | Obs. |
|---|---|---|
| `campo.animation_speed` | Vel. animação | Modelo 3D; 1 = normal |
| `campo.columns` | Colunas | |
| `campo.rows` | Linhas | |
| `campo.fps` | Quadros/s | quadro a quadro |
| `campo.animations` | Animações | 2D: nome + primeiro e último quadro (andar, pular) |
| `campo.name` | Nome | |
| `campo.from` | Primeiro | quadro, a partir de 0 |
| `campo.to_frame` | Último | quadro |
| `campo.pixel_art` | Pixels nítidos | 2D |
| `campo.sem_animacao` | Nenhuma | Modelo 3D parado |
| `campo.flip_x` | Virar de lado | Imagem 2D e quadro a quadro |
| `campo.flip_y` | Ponta-cabeça | |
| `comp.tilemap` | Mapa de blocos | 2D |
| `campo.tile_size` | Tamanho bloco | lado de cada bloco no jogo, em metros |
| `campo.map` | Mapa | só mostra o tamanho; pinta-se na cena |
| `campo.solid_tiles` | Blocos sólidos | quais blocos têm colisão |
| `comp.nav_agent` | Acha caminho | inimigos |
| `campo.agent_radius` | Raio do corpo | metros do centro até o lado; só passa onde cabe |
| `campo.agent_height` | Altura | |
| `campo.stop_distance` | Parar antes | metros antes do alvo |
| `campo.max_climb` | Degrau máximo | metros |
| `campo.max_slope` | Rampa máxima | graus |
| `campo.turn` | Vira sozinho | a frente acompanha o movimento |
| `comp.terrain` | Terreno | |
| `campo.heightmap` | Relevo | imagem em tons de cinza: claro = alto |
| `campo.layers` | Texturas | 2 a 4 |
| `campo.splatmap` | Pintura | imagem que diz onde vai cada textura |
| `campo.texture_scale` | Repetição | metros por repetição da textura |
| `comp.lod` | Versões leves | modelo mais simples de longe |
| `campo.levels` | Versões | lista: modelo + distância |
| `campo.model` | Modelo | arquivo .glb de uma versão leve |
| `campo.distance` | Distância | metros da câmera (versão leve e corte de câmera) |
| `campo.lod_distance` | Detalhe até | terreno: metros da câmera; cada degrau mais simples fica ao dobro |
| `comp.image` | Imagem na tela | tela do jogo |
| `campo.slice` | Borda fixa | pixels da borda que não esticam (9 fatias) |
| `comp.panel` | Painel na tela | |
| `campo.corner_radius` | Cantos | Painel na tela; arredondamento (proposta) |
| `campo.padding` | Margem interna | |
| `campo.block_touch` | Bloqueia toque | não deixa o toque passar para o jogo |
| `comp.list` | Lista na tela | com rolagem |
| `campo.items` | Itens | |
| `campo.item_height` | Altura do item | |
| `campo.spacing` | Espaço entre | |
| `comp.input` | Campo de texto | tela do jogo |
| `comp.text_field` | Campo de texto | nome do componente no runtime (`text_field`) |
| `comp.tabs` | Abas na tela | tela do jogo |
| `campo.placeholder` | Texto de dica | aparece com o campo vazio |
| `campo.block` | Segura o toque | o toque no painel não passa para o que está atrás |
| `campo.layer` | Camada | maior fica por cima |
| `campo.font_size` | Tamanho da letra |  |
| `campo.item` | Molde do item | objeto copiado para cada item da lista |
| `campo.item_size` | Tamanho do item | pontos |
| `campo.labels` | Textos das abas |  |
| `campo.max_length` | Máx. de letras |  |
| `campo.open` | Aba aberta | de 0 em diante |
| `campo.pages` | Páginas | objeto mostrado por cada aba |
| `campo.selected_color` | Cor da escolhida |  |
| `campo.slice_scale` | Tamanho dos cantos | pontos por pixel da imagem |
| `campo.scrollbar` | Barra de rolagem | barra fina na direita da lista |
| `campo.text_color` | Cor do texto |  |
| `campo.max_chars` | Máx. de letras | |
| `campo.keyboard` | Teclado | |
| `opcao.text` | Letras | |
| `opcao.number` | Números | |
| `opcao.vibra_leve` | Leve | vibração |
| `opcao.vibra_media` | Média | |
| `opcao.vibra_forte` | Forte | |
| `campo.opacity` | Transparência | item 8; atalho para o alfa da cor (#rrggbbaa); 0 = invisível, 1 = normal |
| `campo.main_language` | Idioma base | item 10, `forja.json`; usado quando falta tradução |
| `opcao.idioma_pt` | Português | |
| `opcao.idioma_en` | Inglês | |
| `opcao.idioma_es` | Espanhol | |

### 20.2 Menu Adicionar

| Chave | Texto | Nome do objeto criado |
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

### 20.3 Editor: pincel, caminhos e montar a tela

| Chave | Texto | Obs. |
|---|---|---|
| `pincel.titulo` | Blocos | painel do pincel, com o mapa selecionado |
| `pincel.pintar` | Pintar | |
| `pincel.apagar` | Apagar | |
| `pincel.preencher` | Preencher | balde |
| `pincel.dica` | Escolha um bloco e arraste na cena para pintar. Botão direito apaga. | |
| `pincel.sem_tileset` | Escolha a imagem dos blocos no Inspetor para começar a pintar. | |
| `cena.ver_caminhos` | Mostrar onde dá para andar | botão de ver da cena |
| `cena.calculando_caminhos` | Calculando onde dá para andar… | status |
| `cmd.ver_caminhos` | Mostrar ou esconder onde dá para andar | paleta |
| `jogo.montar.dica` | Arraste para mover. Puxe o canto para mudar o tamanho. | dica única na aba Jogo |
| `jogo.montar.encaixe` | Preso em: {canto} | durante o arrasto, {canto} = texto de `opcao.*` |
| `jogo.montar` | Montar tela | botão da barra da aba Jogo, só jogando |
| `jogo.montar.ligar.dica` | Montar tela (⌘⇧M): o mouse arrasta os itens da tela em vez de tocar no jogo. O jogo continua rodando. | |
| `jogo.montar.desligar.dica` | Voltar a jogar (⌘⇧M): o mouse volta a ser o dedo do jogador. | |
| `console.vibrou` | Vibração {forca} | no computador e no run, {forca} = Leve, Média ou Forte |
| `jogo.idioma` | Idioma | seletor na barra da aba Jogo (item 10) |
| `jogo.idioma.dica` | Mostra o jogo neste idioma, sem mudar o projeto. | |
| `insp.texto_chave.dica` | Comece com @ para usar uma chave de tradução, como @loja.comprar. | campo Texto de texto e botão |
| `insp.texto_chave.mostrando` | Mostrando em {idioma}: {texto} | abaixo do campo quando o texto é uma chave |
| `idiomas.titulo` | Idiomas | seção nas Configurações do projeto |
| `idiomas.adicionar` | Adicionar idioma | |
| `idiomas.faltam_um` | Falta 1 texto em {idioma} | |
| `idiomas.faltam_varios` | Faltam {n} textos em {idioma} | |
| `idiomas.completo` | {idioma} completo | |
| `idiomas.pedir_ia` | Pedir para a IA traduzir | só monta o pedido; a pessoa envia |
| `console.musica` | Música: {arquivo} | no computador e no run (item 11) |

### 20.4 Problemas e como resolver

Códigos de `validate` já existentes para animação, mapa de blocos e caminhos; terreno e versões leves (Sabrina, peça 10) também.

| Chave | Texto | Obs. |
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
| `problema.unknown_animation` | {objeto} pede uma animação que não existe. | Modelo 3D e Imagem 2D |
| `conserto.unknown_animation` | Escolha uma animação da lista no Inspetor. | a mensagem do motor lista os nomes |
| `problema.tilemap_value` | {objeto} tem um valor inválido no Mapa de blocos. | |
| `conserto.tilemap_value` | Use Colunas, Linhas e Tamanho bloco maiores que zero. | |
| `problema.tilemap_letter` | O mapa de {objeto} usa blocos que a imagem não tem. | |
| `conserto.tilemap_letter` | Pinte só com os blocos da imagem, ou corrija Colunas e Linhas. | |
| `problema.tilemap_size` | O mapa de {objeto} é grande demais. | |
| `conserto.tilemap_size` | Divida o mapa em mais de um objeto. | |
| `problema.tilemap_alone` | {objeto} tem Mapa de blocos junto com Forma 3D, Imagem 2D ou Modelo 3D. | |
| `conserto.tilemap_alone` | Ponha o outro componente em um objeto separado. | |
| `problema.tilemap_collider` | {objeto} já tem colisão no Mapa de blocos. | aviso |
| `conserto.tilemap_collider` | Remova a Colisão; Blocos sólidos diz o que bloqueia. | |
| `problema.nav_value` | {objeto} tem um valor inválido em Acha caminho. | |
| `conserto.nav_value` | Use Velocidade, Raio do corpo e Altura maiores que zero, e Rampa máxima de 0 a 89. | |
| `problema.nav_child` | {objeto} acha caminho, mas está dentro de outro objeto e não anda. | |
| `conserto.nav_child` | Tire o objeto de dentro do outro na Hierarquia. | |
| `problema.nav_static` | {objeto} acha caminho, mas o Corpo físico está Parado. | |
| `conserto.nav_static` | Troque o Corpo físico para "Movido por script" ou "Cai e colide". | |
| `problema.translation_missing` | Falta o texto de {objeto} em algum idioma. | {objeto} = a chave; a mensagem do motor diz quais idiomas |
| `conserto.translation_missing` | Abra Configurações do projeto › Idiomas, ou peça para a IA traduzir. | |
| `problema.translation_unknown_key` | {objeto} usa uma chave de tradução que não existe em nenhum idioma. | |
| `conserto.translation_unknown_key` | Confira o nome da chave ou crie o texto em `idiomas/`. | |

## 21. Efeitos de cena: luz, câmera, animação e partículas (`EFEITOS.md`)

Tudo aqui é **proposta**: o esquema ainda não existe. A chave usa o nome provável do campo no esquema;
quem implementar me avisa o nome real que eu troco (Júlio luz e visual, Renan câmera, Heitor animação,
Sabrina partículas, Fernanda telas, Caio script). Rótulos com até 14 letras (regra 7). As 15 curvas usam os
nomes do motor (`linear`, `smooth`, `in`, `out`, `in_out`, `cubic_*`, `back*`, `elastic*`, `bounce*`), §21.4.

### 21.1 Luz e céu (Júlio; nomes reais do esquema `light` e das configurações da cena)

| Chave | Texto | Obs. |
|---|---|---|
| `campo.time_of_day` | Hora do dia | Sol e céu; 0 a 24; 18 = pôr do sol |
| `campo.sky` | Tipo de céu | Configurações da cena |
| `opcao.gradient` | Degradê | céu que clareia até o horizonte |
| `opcao.atmosphere` | Atmosfera | céu de verdade que muda com a Hora do dia; qualidade alta |
| `campo.fog_start` | Névoa desde | metros; junto de Névoa até |
| `campo.fog_color` | Cor da névoa | |
| `campo.ambient_from_sky` | Luz do céu | a luz ambiente acompanha a cor do céu |
| `campo.flicker` | Piscar | Luz |
| `opcao.none` | Desligado | Piscar e Tons |
| `opcao.torch` | Tocha | tremido irregular, como fogo |
| `opcao.pulse` | Pulsar | sobe e desce devagar |
| `opcao.broken` | Falhando | lâmpada com defeito |
| `opcao.siren` | Giroflex | duas piscadas rápidas por ciclo, como a luz da polícia |
| `campo.flicker_speed` | Ritmo | vezes por segundo |
| `campo.flicker_amount` | Variação | 0 = parado, 1 = apaga de vez |
| `campo.flicker_offset` | Atraso | 0 a 1; luzes com atrasos diferentes se revezam (giroflex: vermelho 0, azul 0,5) |
| `campo.target` | Aponta para | Luz tipo Sol: ponto para onde o sol aponta; vazio = vale a rotação |
| `campo.day_seconds` | Duração do dia | segundos para passar um dia inteiro; 0 = a hora fica parada |
| `campo.horizon_color` | Cor horizonte | Tipo de céu Degradê |
| `insp.dica_sol` | Arraste o sol na cena para mudar de onde vem a luz. | Luz tipo Sol, abaixo do cabeçalho; mover o sol gira a luz (decisão do Rodrigo) |
| `insp.dica_sol_hora` | A Hora do dia decide de onde vem a luz. Para arrastar o sol, desligue a Hora do dia. | no lugar de `insp.dica_sol` quando `time_of_day` está ligado |

### 21.2 Visual da câmera, o pós-processamento (Júlio; nomes reais do esquema `visual`)

| Chave | Texto | Obs. |
|---|---|---|
| `comp.visual` | Visual | perfil da câmera: cor, brilho e acabamento da imagem |
| `campo.preset` | Estilo | Visual, Partículas e Animar; botão de preset |
| `opcao.dia` | Dia |  |
| `opcao.fim_de_tarde` | Fim de tarde | sol baixo e dourado, antes do pôr do sol |
| `opcao.por_do_sol` | Pôr do sol |  |
| `opcao.noite` | Noite |  |
| `opcao.retro` | Retrô |  |
| `opcao.proprio` | Neutro | padrão; base sem efeito de estilo |
| `insp.estilo.mudado` | Do meu jeito | no lugar do nome do Estilo quando a pessoa preenche algum campo (`Visual::customized()`) |
| `campo.tonemapping` | Tons | como as cores fortes são suavizadas |
| `opcao.neutral` | Fiel | padrão; cores fiéis |
| `opcao.aces` | Cinema | contraste alto |
| `opcao.agx` | Realista | suave, cores um pouco lavadas |
| `opcao.film` | Moderno | jogo moderno, neutro |
| `opcao.blender` | Filme | filmic |
| `opcao.reinhard` | Antigo | cores fortes estouram |
| `campo.exposure` | Exposição | mais claro ou mais escuro |
| `campo.bloom_intensity` | Força brilho | bloom; 0 = desligado |
| `campo.bloom_threshold` | Limite brilho | o quanto algo precisa brilhar para espalhar luz |
| `campo.saturation` | Saturação | 0 = preto e branco |
| `campo.contrast` | Contraste | |
| `campo.temperature` | Temperatura | negativo = frio (azul), positivo = quente (laranja) |
| `campo.vignette` | Vinheta | bordas escuras |
| `campo.chromatic_aberration` | Borda colorida | aberração cromática; efeito de lente velha |
| `campo.depth_of_field` | Desfoque | o que está longe do foco fica borrado |
| `campo.focus_distance` | Distância foco | metros da câmera |
| `campo.quality` | Qualidade | todo efeito tem; no celular, o jogo pode baixar sozinho |
| `opcao.low` | Baixa | leve, para celular simples |
| `opcao.medium` | Média |  |
| `opcao.high` | Alta | padrão; mais bonito, gasta mais |

### 21.3 Câmera (Renan; nomes reais do esquema `camera_rig` e `camera_rail`, 1bc272a)

Zoom e troca de câmera são só por script (`camera_zoom`, `camera_to`). A Câmera cinema também usa `follow` (Seguir), `offset` (Deslocamento), `min` e `max` (os cantos da caixa) e `look_at`; o Trilho câmera usa `looped` (Repetir) e `curve` (Curva), já no catálogo.

| Chave | Texto | Obs. |
|---|---|---|
| `campo.dead_zone` | Folga | Câmera; o jogador anda um pouco antes de a câmera mexer |
| `comp.camera_rig` | Câmera cinema | componente da câmera que segue, olha, treme e faz fade |
| `campo.smooth` | Suavidade | segundos para a câmera alcançar o alvo; 0 = colada |
| `campo.behind` | Atrás do alvo | câmera que segue o alvo: fica atrás e gira junto quando o alvo vira |
| `campo.turn_smooth` | Curva suave | com Atrás do alvo: segundos para acompanhar a virada; maior = mais atraso na curva |
| `campo.lean` | Inclinação | graus que a câmera tomba na curva, como num carro; 0 = sem balanço |
| `campo.player_orbit` | Girar no dedo | o jogador gira a câmera em volta do alvo arrastando fora dos controles; pinça aproxima |
| `campo.look_action` | Joystick giro | ação do joystick que gira a câmera em volta do alvo |
| `campo.recenter` | Voltar atrás | segundos sem mexer até a câmera voltar para trás do alvo; 0 = nunca |
| `campo.auto_focus` | Foco no alvo | com Desfoque no Visual, o foco acompanha o alvo e troca nos cortes |
| `campo.focus` | Objeto em foco | vazio = o alvo de Olhar para ou Seguir |
| `campo.collide_camera` | Não atravessa | Câmera cinema, campo `collide`: chega mais perto do alvo quando uma parede fica no meio. O inspetor usa esta chave no lugar de `campo.collide` (Junta), como `anchor_junta` |
| `campo.look_height` | Altura olhar | metros acima do alvo para onde a câmera olha |
| `campo.look_smooth` | Giro suave | segundos para a câmera virar até o alvo |
| `campo.fade_in` | Abre do preto | segundos de fade do preto ao abrir a cena |
| `campo.look_ahead` | Olhar à frente | a câmera adianta para onde o jogador vai |
| `campo.look_at` | Olhar para | objeto que a câmera mantém no centro |
| `campo.blend_time` | Troca suave | Trilho câmera: segundos para voltar à câmera normal no fim do passeio |
| `comp.camera_rail` | Trilho câmera | passeio de abertura |
| `campo.points` | Pontos | por onde a câmera passa |
| `comp.path_graph` | Rede caminhos | pontos ligados por onde pessoas, veículos, animais e inimigos andam |
| `campo.links` | Ligações | Rede caminhos: que ponto liga com qual |
| `campo.a` | Ponto A | Rede caminhos, ligação: número do ponto |
| `campo.b` | Ponto B | Rede caminhos, ligação: número do outro ponto |
| `campo.one_way` | Mão única | Rede caminhos: só de A para B |
| `campo.priority` | Prioridade | Rede caminhos: no cruzamento, o maior passa primeiro |
| `campo.side` | Faixa direita | Rede caminhos: metros à direita da linha, em mão dupla |
| `campo.corner` | Curva | Rede caminhos: metros antes do ponto onde a curva começa |
| `campo.room` | Desvio | Rede caminhos: até quantos metros sai da linha para desviar; 0 = só espera |
| `comp.tilt` | Inclinação | inclinar o aparelho vira um eixo, como o joystick; no computador, I J K L |
| `campo.sensitivity` | Sensibilidade | Inclinação: 1 = 30 graus vai até o fim; 2 = bastam 15 |
| `comp.crowd` | Multidão | povoa uma rede de caminhos em volta da câmera, reaproveitando os mesmos objetos |
| `campo.graph` | Rede | Multidão: objeto com a Rede caminhos |
| `campo.templates` | Moldes | Multidão: objetos copiados, sorteados |
| `campo.count` | Quantidade | Multidão: quantos ao mesmo tempo |
| `campo.near` | Surge a partir | Multidão: metros; ninguém aparece mais perto |
| `campo.far` | Some depois de | Multidão: metros; mais longe que isto, reaparece perto |
| `campo.around` | Em volta de | Multidão: vazio = a câmera |
| `campo.move_animation` | Anim. andando | Multidão |
| `campo.idle_animation` | Anim. parado | Multidão |
| `campo.duration` | Duração | segundos do começo ao fim |
| `campo.autoplay` | Começa sozinho | ao abrir a cena |
| `comp.camera_view` | Câmera na tela | câmera extra que desenha num quadro da tela: mapa visto de cima, retrovisor, foto de um objeto |
| `campo.follow_offset` | Afastamento | onde a câmera fica em relação ao objeto que segue, em metros |
| `campo.follow_turn` | Gira junto | a câmera vira quando o objeto que ela segue vira |
| `campo.round` | Redonda | quadro em círculo em vez de retângulo |
| `campo.mirror` | Espelhada | inverte a imagem na horizontal, como um retrovisor |
| `campo.border_color` | Cor da borda | |
| `campo.resolution` | Resolução | tamanho da imagem em pixels; menor = mais leve |

### 21.4 Animação (Heitor; nomes reais do esquema `timeline`, commit 48947f3)

Não existe componente "Animar": o movimento simples (tween) é só por script (`tween`, `sequence`,
`color_to`, `light_to`). A linha do tempo usa `campo.autoplay` (Começa sozinho), `campo.looped` (Repetir)
e `campo.value` (Valor), que já estão no catálogo.

| Chave | Texto | Obs. |
|---|---|---|
| `comp.timeline` | Linha do tempo | animação com marcas, salva na cena |
| `campo.tracks` | Trilhas | uma por coisa que muda |
| `campo.field` | O que muda | |
| `campo.keys` | Marcas | keyframes |
| `campo.time` | Segundo | em que segundo a marca fica |
| `campo.curve` | Curva | até a próxima marca; padrão Suave |
| `campo.clips` | Animações | Linha do tempo: animações do Modelo 3D ou da Imagem 2D que começam em certo segundo |
| `campo.once` | Só uma vez | toca uma vez e para na última pose; desligado = repete até a próxima marca |
| `campo.fade` | Mistura | segundos misturando com a pose anterior; só Modelo 3D |
| `opcao.position` | Posição | O que muda |
| `opcao.rotation` | Giro | em graus: 0 → 720 dá duas voltas |
| `opcao.scale` | Tamanho | |
| `opcao.color` | Cor | O que muda da linha do tempo e Tipo de céu (uma cor só) |
| `opcao.intensity` | Força da luz | |
| `opcao.alpha_trilha` | Transparência | O que muda = `alpha`; `opcao.alpha` é "Transparente" na Mistura das partículas, então o editor da linha do tempo usa esta chave |
| `opcao.linear` | Constante | mesma velocidade do começo ao fim |
| `opcao.smooth` | Suave | começa e termina devagar; padrão |
| `opcao.in` | Sai devagar | |
| `opcao.out` | Freia no fim | |
| `opcao.in_out` | Devagar nas pontas | |
| `opcao.cubic_in` | Sai bem devagar | |
| `opcao.cubic_out` | Freia bem no fim | |
| `opcao.cubic_in_out` | Bem suave | |
| `opcao.back_in` | Recua e vai | recua um pouco antes de sair |
| `opcao.back` | Passa e volta | passa um pouco do ponto |
| `opcao.back_in_out` | Recua e passa | |
| `opcao.elastic_in` | Estica e vai | |
| `opcao.elastic` | Elástico | |
| `opcao.bounce_in` | Quica e vai | |
| `opcao.bounce` | Quicando | |
| `timeline.titulo` | Linha do tempo | painel embaixo da aba Cena |
| `timeline.nova` | Nova animação | |
| `timeline.tocar` | Tocar | |
| `timeline.pausar` | Pausar | |
| `timeline.marcar` | Marcar | guarda como o objeto está neste segundo (keyframe) |
| `timeline.apagar_marca` | Apagar marca | |
| `timeline.vazia` | Nenhuma animação nesta cena. Selecione um objeto e clique em Nova animação. | |
| `timeline.dica` | Mexa no objeto e clique em Marcar para guardar como ele está neste segundo. | |
| `timeline.tempo` | {s} s | régua; decimal com vírgula (1,5 s) |

### 21.5 Partículas e efeitos (Sabrina; nomes reais do esquema `particles`)

| Chave | Texto | Obs. |
|---|---|---|
| `opcao.fire` | Fogo | Estilo das Partículas; `emit` aceita "fogo" e "fire" |
| `opcao.smoke` | Fumaça | |
| `opcao.sparks` | Faíscas | |
| `opcao.dust` | Poeira | |
| `opcao.rain` | Chuva | |
| `opcao.explosion` | Explosão | |
| `opcao.water` | Água | respingo |
| `opcao.low_smoke` | Fumaça baixa | fumaça grossa rente ao chão; com "Sai de: Das rodas que derrapam" vira fumaça de derrapagem (antes `tire_smoke`) |
| `opcao.impact` | Impacto | faísca e poeira quando algo bate |
| `opcao.flash` | Clarão | clarão curto para a frente (antes `muzzle_flash`) |
| `opcao.sparkle` | Brilho | moeda, item; também a textura estrela |
| `opcao.magic` | Magia | |
| `opcao.heal` | Cura | |
| `opcao.snow` | Neve | |
| `opcao.leaves` | Folhas | também a textura folha |
| `opcao.fireflies` | Vaga-lumes | |
| `opcao.mist` | Névoa | cachoeira, pântano |
| `opcao.smoke_jet` | Jato de fumaça | baforadas para trás; num objeto filho no ponto de saída (antes `exhaust`) |
| `opcao.flame_jet` | Jato de chama | chama curta e forte para trás, num objeto filho no ponto de saída |
| `opcao.contact_sparks` | Faíscas de contato | faíscas onde o objeto encosta e raspa |
| `opcao.lightning` | Raio | cada rajada vira um raio até o chão, com clarão |
| `opcao.ground_glow` | Brilho no chão | mancha de luz colorida no chão embaixo do objeto |
| `opcao.ring` | Anel | textura de onda que abre |
| `campo.wind` | Vento | Configurações da cena; x, y, z em metros por segundo; move fumaça, chuva, neve e folhas juntos |
| `campo.regions` | Regiões | Configurações da cena; cena montada pela câmera: regiões criadas e soltas pela distância |
| `campo.load` | Carregar até | metros da câmera; as regiões saem a 1,25 vez isso |
| `campo.sleep` | Dormir além de | metros da câmera; física, script e animação param; 0 = ninguém dorme |
| `campo.occlusion` | Recortar o que está escondido | só na qualidade alta; ligue só se a cena provar ganho (custa tempo de placa) |
| `campo.baked` | Luz assada | peça 30: nos objetos fixos a luz difusa e a sombra vêm do arquivo assado |
| `campo.editor_limit` | Editor carrega tudo até | objetos; acima disso o editor carrega em volta da câmera dele, e salvar guarda a cena inteira |
| `campo.max_particles` | Limite | partículas vivas ao mesmo tempo; protege o celular |
| `campo.burst` | Rajada | quantas saem de uma vez ao ligar |
| `campo.color_end` | Cor final | a partícula muda de cor até sumir |
| `campo.hit_ground` | Bate no chão | para no chão em vez de atravessar |
| `campo.on_floor` | Nasce no chão | nasce no chão embaixo do objeto: respingo, anel |
| `campo.delay` | Espera | segundos antes de começar a soltar |
| `campo.on_hit` | Ao bater | ao bater no chão, solta partículas de outra camada: a faísca se parte, a gota respinga |
| `campo.blink` | Piscar | vezes por segundo; 0 = não pisca |
| `campo.bolt` | Vira raio | cada rajada vira um raio em zigue-zague do objeto até o chão |
| `campo.emit_from` | Sai de | de onde as partículas nascem |
| `campo.rate_by_speed` | Pela velocidade | velocidade (m/s) em que a taxa fica cheia; parado sai pouco; 0 = taxa fixa |
| `campo.inherit` | Leva movimento | quanto da velocidade do objeto a partícula leva, de 0 a 1 |
| `opcao.object` | Do objeto | Sai de |
| `opcao.wheels` | Das rodas | Sai de; objeto com rodas |
| `opcao.wheel_slip` | Das rodas que derrapam | Sai de; só das rodas que estão escorregando |
| `opcao.contacts` | De onde encosta | Sai de; pontos onde o objeto toca outro |
| `campo.color_mid` | Cor do meio | cor no meio da vida; o fogo vai de branco para laranja e depois vermelho |
| `campo.turbulence` | Agitação | balanço irregular, como chama e fumaça ao vento |
| `campo.light` | Luz ao redor | força da luz que o efeito solta, 0 = nenhuma; ilumina o chão e as paredes perto, acompanha o brilho e pisca com o fogo |
| `opcao.soft` | Ponto macio | campo Textura das partículas; os outros valores (smoke, fire, sparks, water) usam os textos dos estilos |
| `campo.drag` | Freio do ar | a partícula perde velocidade com o tempo |
| `campo.area` | Área | caixa onde as partículas nascem (x, y, z em metros) |
| `campo.blend` | Mistura | Somar luz para fogo e faísca; Transparente para fumaça e poeira |
| `campo.stretch` | Esticar | alonga na direção em que anda; faísca e chuva |
| `campo.radius` | Raio | Partículas: tamanho da esfera ou do cone onde nascem |
| `opcao.add` | Somar luz | Mistura; brilha onde se sobrepõe |
| `opcao.alpha` | Transparente | Mistura |
| `opcao.point_forma` | Ponto | Forma das Partículas; `opcao.point` continua "Lâmpada" para a luz |
| `add.grupo.efeitos` | Efeitos | Menu Adicionar |
| `add.fogo` | Fogo | fire |
| `add.fumaca` | Fumaça | smoke |
| `add.chuva` | Chuva | rain |
| `add.explosao` | Explosão | explosion |
| `add.tocha` | Tocha | torch: fogo + luz piscando |
| `add.trilho_camera` | Trilho de câmera | camera_rail |

### 21.6 Editor: estilos, prévia e custo (Fernanda)

| Chave | Texto | Obs. |
|---|---|---|
| `insp.estilo.aplicar` | Aplicar estilo | botão de preset |
| `insp.estilo.dica` | Troca vários campos de uma vez. Dá para desfazer. | |
| `insp.avancado` | Avançado | grupo recolhido com os campos além dos 6 primeiros, em todo efeito (partículas, visual, luz); UI_AUDITORIA §3 |
| `insp.previa_objeto` | Prévia | chave no inspetor das partículas; só este emissor se mexe na aba Cena; começa desligada (LEVE) |
| `insp.previa_objeto.dica` | Mostra só estas partículas se mexendo na cena, sem apertar Jogar. Desligue para o editor ficar leve. | |
| `cena.previa` | Prévia dos efeitos | botão na barra da aba Cena |
| `cena.previa.dica` | Mostra partículas, luz piscando e animações sem apertar Jogar. Desligue para o editor ficar leve. | regra LEVE: começa desligada |
| `cena.ver_pela_camera` | Ver pela câmera | botão da aba Cena com uma câmera selecionada: põe a vista no lugar dela |
| `cena.dica_trilho` | Arraste os pontos do trilho. Shift sobe e desce. | aparece com um Trilho câmera selecionado |
| `cena.dica_caminhos` | Arraste os pontos (Shift sobe e desce). Clique numa linha para pôr um ponto. Delete apaga o ponto escolhido. | aparece com uma Rede de caminhos selecionada |
| `cmd.previa` | Ligar ou desligar a prévia dos efeitos | paleta |
| `insp.custo` | Custo: {ms} ms por quadro | rodapé do componente; decimal com vírgula |
| `insp.custo.alto` | Pesado para o celular. Use Qualidade baixa ou diminua a quantidade. | quando passa do limite do BENCH |
| `insp.material` | Material | galeria no inspetor da Forma 3D, acima de Cor |
| `insp.material.dica` | Troca cor, brilho e textura de uma vez. Dá para desfazer. |  |
| `insp.material.nenhum` | Nenhum | primeiro quadrado da galeria |
| `insp.material.personalizado` | Personalizado | ao lado de Material quando alguém mexeu nos campos depois |
| `comp.shader` | Shader do projeto | arquivo .wgsl do projeto que desenha o objeto no lugar do material |
| `insp.shader_exemplos` | Exemplos | menu no componente Shader do projeto |
| `insp.shader_exemplos.dica` | Copia um shader de exemplo para a pasta shaders/ do projeto e usa neste objeto. Depois é seu: dá para editar. |  |
| `insp.shader_sem_parametros` | Este shader não tem parâmetros. Escreva linhas // @param no arquivo para eles aparecerem aqui. |  |
| `problema.shader_error` | O shader de "{objeto}" tem um erro. | a mensagem traz arquivo, linha e coluna |
| `problema.shader_param` | "{objeto}" usa um parâmetro que o shader não tem, ou com o tipo errado. |  |
| `problema.shader_no_mesh` | {objeto} tem Shader do projeto, mas não tem Modelo 3D nem Forma 3D. |  |

### 21.7 Problemas e como resolver

| Chave | Texto | Obs. |
|---|---|---|
| `problema.particles_heavy` | {objeto} solta partículas demais para o celular. | aviso |
| `conserto.particles_heavy` | Diminua Por segundo ou Limite, ou use Qualidade baixa. | |
| `problema.rail_points` | {objeto} tem um Trilho câmera com menos de 2 pontos. | |
| `conserto.rail_points` | Adicione pelo menos 2 pontos ao trilho. | |
| `problema.rail_duration` | {objeto} tem um Trilho câmera com Duração zero. | |
| `conserto.rail_duration` | Use os segundos do passeio na Duração, como 6. | |
| `problema.rig_without_camera` | {objeto} tem Câmera cinema, mas não tem Câmera. | |
| `conserto.rig_without_camera` | Adicione uma Câmera ao mesmo objeto. | |
| `problema.rig_bounds` | Os limites da Câmera cinema de {objeto} estão trocados. | Limite mínimo passa do máximo |
| `conserto.rig_bounds` | Troque os valores de Limite mínimo e Limite máximo. | |
| `problema.timeline_value` | {objeto} tem um erro na Linha do tempo. | a mensagem do motor diz qual marca |
| `conserto.timeline_value` | Ponha as marcas em ordem de tempo, com o valor do tipo certo, e sem trilha vazia ou repetida. | |
| `problema.visual_no_camera` | {objeto} tem Visual, mas não é uma câmera. | |
| `conserto.visual_no_camera` | Mova o Visual para a Câmera. | |

## 22. Trazer arquivos arrastando (modelos 3D, Mixamo, imagens e sons)

Pedido do usuário: arrastar arquivos para o editor traz e converte para o projeto (Heitor lidera, Fernanda faz a tela).

| Chave | Texto | Obs. |
|---|---|---|
| `importar.solte` | Solte para trazer para o projeto | por cima da janela enquanto arrasta |
| `importar.trazendo` | Trazendo {n} de {total}… | |
| `importar.convertendo` | Convertendo {arquivo} para .glb… | |
| `importar.pronto` | {arquivo} entrou em {pasta}. | toast, 1 arquivo |
| `importar.pronto_varios` | {n} arquivos entraram no projeto. | toast, vários |
| `importar.na_cena` | {arquivo} entrou na cena. | modelo solto em cima da cena já vira objeto |
| `importar.nao_suportado` | O Forja ainda não lê .{ext} ({arquivo}). Modelos: .glb, .gltf, .fbx, .obj, .stl. Imagens: .png, .jpg. Sons: .ogg, .wav. | |
| `importar.em_breve` | A conversão de .{ext} chega em breve ({arquivo}). Por enquanto, exporte como .glb. | |
| `importar.erro` | Não deu para trazer {arquivo}: {erro} | mesma voz de `build.falhou` |
| `importar.juntar` | Juntar como animações deste personagem? | Mixamo: vários arquivos do mesmo boneco |
| `importar.juntar_dica` | {personagem} recebe {n} animações ({nomes}). Cada uma fica com o nome do arquivo. | |
| `importar.juntar_sim` | Juntar | |
| `importar.juntar_nao` | Trazer separados | |
| `imagem.ajustar` | Ajustar | aba Imagem; mostra a imagem inteira |
| `imagem.ajustar.dica` | Mostrar a imagem inteira |  |
| `imagem.tamanho_real.dica` | Tamanho real (100%) | botão "100%" |
| `imagem.grade` | Mostrar grade | folha de sprite |
| `imagem.grade.dica` | Quadros de {largura} × {altura} px |  |
| `imagem.abrir_app` | Abrir no app padrão | Pré-visualização no Mac |
| `imagem.info` | {largura} × {altura} px · {tamanho} · {alfa} | rodapé da aba |
| `imagem.com_transparencia` | com transparência |  |
| `imagem.sem_transparencia` | sem transparência |  |
| `imagem.reduzida` | mostrando reduzida para {lado} px | imagem maior que 4096 px |
| `imagem.erro` | Não deu para abrir {arquivo}: {erro} |  |

## 23. Peças genéricas (`PECAS_GENERICAS.md`, critérios em `RECURSOS_JOGO.md`, parte Peças genéricas)

Textos em PT e EN desde o começo (pedido do Rodrigo). Só nomes genéricos (`AGENTS.md`).

### 23.1 Materiais por parte (Júlio; esquema `materials`, `MaterialSpec`, item 4)

Regra do `AGENTS.md`: peça genérica. `color`, `metallic`, `roughness`, `emissive`, `texture` e
`opacity` (Transparência) já existem e valem aqui.

| Chave | Texto | Obs. |
|---|---|---|
| `comp.materials` | Materiais por parte | material de cada parte do modelo, pelo nome do nó ou do material; "*" = todas as partes |
| `campo.clearcoat` | Verniz | camada de brilho por cima: 0 = sem verniz, 1 = brilho de fábrica |
| `campo.clearcoat_roughness` | Verniz fosco | aspereza do verniz: 0 = espelho, 1 = fosco |
| `campo.emissive_color` | Cor do brilho | cor do brilho próprio; vazio = a cor do material |
| `campo.unlit` | Sem luz | mostra a cor pura, sem luz nem sombra |
| `problema.materials_no_model` | {objeto} tem Materiais por parte, mas não tem Modelo 3D nem Forma 3D. | |
| `conserto.materials_no_model` | Mova os Materiais por parte para o objeto do modelo. | |

Outros campos de modelo:

| Chave | Texto | Obs. |
|---|---|---|
| `campo.material` | Material | etiqueta do material pronto no mesh (fica escondida; a galeria mostra) |
| `campo.animations_from` | Animações de | outros .glb só com animações que tocam neste modelo |
| `campo.animation_sets` | Conjuntos de animação | nome e arquivo .glb só com animações; o ativo vale por cima das de mesmo nome |
| `campo.animation_set` | Conjunto ativo | qual conjunto toca no começo; vazio = nenhum |
| `opcao.sem_conjunto` | Nenhum | conjunto ativo vazio |
| `comp.ik` | IK de 2 ossos | mão ou pé preso a um objeto, ou pisando no chão |
| `campo.chains` | Correntes | uma por mão ou pé |
| `campo.bone` | Osso da ponta | nome da mão ou do pé no .glb |
| `campo.weight` | Peso | 0 = só a animação, 1 = ponta no alvo |
| `problema.unknown_animation_set` | {objeto} usa um conjunto de animação que não existe. | |
| `conserto.unknown_animation_set` | Escolha um conjunto da lista em Conjunto ativo. | |
| `problema.ik_without_model` | {objeto} tem IK de 2 ossos, mas não tem Modelo 3D. | |
| `conserto.ik_without_model` | Mova o IK para o objeto do personagem. | |
| `problema.unknown_bone` | {objeto} pede no IK um osso que o modelo não tem. | |
| `conserto.unknown_bone` | Escreva o nome da mão ou do pé como está no .glb. | |
| `problema.ik_weight` | {objeto} tem peso de IK fora de 0 a 1. | |
| `conserto.ik_weight` | Use um peso de 0 a 1. | |

### 23.2 Estilos e temas de tela (Yasmin; peça 3, `styles/<nome>.style.json` e `<nome>.theme.json`)

Os nomes dos 16 estilos e 2 temas da biblioteca moram no próprio arquivo, em PT e EN (biblioteca é
dado). Escolher um estilo da biblioteca copia o arquivo para `styles/` do projeto. `campo.preset`
também diz "Estilo", mas é das partículas e nunca aparece junto.

| Chave | Texto | Obs. |
|---|---|---|
| `campo.style` | Estilo | text, button e bar: estilo de tela pelo nome do arquivo em `styles/` |
| `campo.disabled` | Desligado | botão que aparece, mas não responde ao toque |
| `estilo.nenhum` | Sem estilo | primeira opção do seletor de estilo |
| `estilo.do_projeto` | Do projeto | grupo do seletor: estilos que já estão em `styles/` |
| `estilo.da_biblioteca` | Da biblioteca | grupo do seletor: escolher copia para `styles/` |
| `estilo.copiado` | {nome} copiado para styles/ | aviso embaixo do seletor depois da cópia |

### 23.3 Fase 2 (itens 21 a 35; critérios em `RECURSOS_JOGO.md`, parte Fase 2)

Já existiam e continuam valendo: pincel (`pincel.*`), montar tela (`jogo.montar.*`), seletor de idioma
(`jogo.idioma*`, `insp.texto_chave.*`, `idiomas.*`) e teclado (`campo.keyboard`, `opcao.text`, `opcao.number`), na §20.3 e
na §20.1. As marcadas **proposta** trocam de nome quando o dono fechar o esquema ou o código do problema.

| Chave | Texto | Obs. |
|---|---|---|
| `opcao.install_time` | Na instalação | F21, entrega do pacote extra (`android.asset_packs`): vai junto com o app |
| `opcao.fast_follow` | Logo depois | baixa sozinho depois de instalar; o jogo pode abrir antes |
| `opcao.on_demand` | Quando pedir | só baixa quando o script pede o pacote |
| `build.pacotes` | Pacotes extras: {n}, {tamanho} no total | F21, linha no registro do build |
| `console.pacote_baixando` | Pacote {nome}: baixando {p}% | F22, no computador e no run (progresso falso) |
| `console.pacote_pronto` | Pacote {nome} pronto | |
| `console.pacote_falhou` | Pacote {nome} não chegou: {motivo} | {motivo} em palavras simples (sem internet, sem espaço) |
| `console.pacote_solto` | Pacote {nome} solto da memória | |
| `jogo.montar.fora_area` | Fora da área segura de {aparelho} | F24, dica no contorno de aviso do item |
| `pincel.ferramentas.pintar.dica` | Pintar (B) | F25, desenho em `DESENHO_FASE2.md` (Yasmin); dica do botão |
| `pincel.ferramentas.apagar.dica` | Apagar (D) | |
| `pincel.ferramentas.preencher.dica` | Preencher (G) | |
| `pincel.bloco` | Bloco {n} | miniatura do bloco |
| `pincel.bloco.dica` | Bloco {n} · letra {letra} | dica da miniatura; {letra} = a letra do bloco no mapa |
| `pincel.bloqueia` | Bloqueia passagem | liga o bloco escolhido em Blocos sólidos |
| `pincel.posicao` | coluna {c}, linha {l} | embaixo do mouse, na cena |
| `pincel.recolher` | Recolher | fecha o painel Blocos |
| `pincel.conta_gotas` | ⌥ clique pega o bloco da cena. | |
| `particulas.do_projeto` | Do projeto | F26, desenho em `DESENHO_FASE2.md` (Yasmin); grupo: efeitos em `particles/` |
| `particulas.biblioteca` | Biblioteca | grupo: escolher copia para `particles/` |
| `particulas.ver_todos` | Ver todos | abre a janela da galeria |
| `particulas.mais.dica` | Ver os {n} efeitos | |
| `particulas.janela.titulo` | Efeitos de partículas | |
| `particulas.janela.apoio` | Clique para usar no objeto. Os da biblioteca viram arquivo do projeto. | |
| `particulas.buscar` | Buscar efeito | |
| `particulas.nenhum` | Nenhum efeito com “{busca}”. | busca sem resultado |
| `particulas.limpar_busca` | Limpar busca | |
| `particulas.cat.fire_smoke` | Fogo e fumaça | categoria da galeria |
| `particulas.cat.sparks_impact` | Faíscas e impacto | |
| `particulas.cat.weather` | Clima | |
| `particulas.cat.magic_glow` | Magia e brilho | |
| `particulas.cat.ground_light` | Luz no chão | |
| `particulas.cat.outros` | Outros | efeito sem categoria ou de categoria desconhecida |
| `particulas.da_biblioteca.dica` | Da biblioteca: ao escolher, vira um arquivo do projeto em particles/. | |
| `particulas.copiado` | {nome} copiado para particles/ | aviso depois da cópia (critério F26) |
| `insp.miniatura` | Miniatura | |
| `jogo.idioma.aparelho` | Do aparelho | F27, primeira opção do seletor de idioma da aba Jogo; no computador, o idioma do Mac |
| `console.idioma` | Idioma: {idioma} | linha no Console quando o jogo troca de idioma |
| `insp.shader_imagem.nenhuma` | Sem imagem | F28, em uso (Júlio): texto da escolha de imagem vazia no parâmetro do Shader do projeto |
| `problema.shader_texture` | O shader de "{objeto}" usa uma imagem que não existe. | código real (Júlio), nível aviso: o jogo roda e o objeto fica xadrez rosa e preto; o Console diz o parâmetro e o arquivo |
| `conserto.shader_texture` | Escolha uma imagem do projeto no parâmetro, ou ponha o arquivo em images/. | |
| `luz_fixa.calcular` | Calcular luz | F30, proposta (André): botão nas configurações da cena |
| `luz_fixa.calcular.dica` | Calcula uma vez a luz e a sombra dos objetos parados. O jogo fica mais leve. | |
| `luz_fixa.calculando` | Calculando a luz… {p}% | status, com Cancelar (`comum.cancelar`) |
| `luz_fixa.pronta` | Luz calculada: {mb} MB | |
| `luz_fixa.apagar` | Apagar luz calculada | |
| `luz_fixa.celular` | Luz calculada no celular: {mb} MB de {limite} MB | painel Gerar app |
| `problema.lightmap_old` | A luz calculada ficou velha: o cenário mudou depois do cálculo. | proposta (André); não bloqueia Jogar nem Gerar app |
| `conserto.lightmap_old` | Clique em Calcular luz de novo. | |

## 17. O que muda em relação a hoje (resumo para a revisão)

- Saem os símbolos como ícone: `⮪ ⮫ ⟲ ✨ ▶ ■ ⏸ ✖` e o "+" dentro dos textos dos botões.
- "Objetos" → "Hierarquia"; "Atividade" → "Console"; "Conectar IA" → "IA" (painel).
- "Problemas (n)" → "Problemas" com Badge.
- Placeholders em inglês ("coin, enemy") → português.
- Menu de contexto com atalho alinhado pelo componente `Menu`, sem espaços manuais ("Duplicar   ⌘D").
- Mensagens do motor sem acento passam a aparecer só pela tradução da §14.
- Brasa 2: cabeçalhos de seção ficam no catálogo em caixa normal ("Hierarquia", "Transformação"); o componente de seção põe em caixa alta (com acento: "TRANSFORMAÇÃO"). Nada de título repetido: a aba já diz o nome.
