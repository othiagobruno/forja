//! Textos da interface, gerados de docs/TEXTOS.md por crates/forja_editor/gerar_textos.py.
//! Nao edite a mao: mude o catalogo (Lara) e rode o script. `{nome}` e trocado por `preencher`.
// O catalogo cobre todas as telas; cada tela passa a usar o seu texto conforme e refeita.
#![allow(dead_code)]

pub mod aba {
    /// `aba.cena`
    pub const CENA: &str = "Cena";
    /// `aba.jogo`
    pub const JOGO: &str = "Jogo";
    /// `aba.nao_salvo.dica`
    pub const NAO_SALVO_DICA: &str = "Mudanças não salvas";
}

pub mod add {
    /// `add.caixa`
    pub const CAIXA: &str = "Caixa";
    /// `add.esfera`
    pub const ESFERA: &str = "Esfera";
    /// `add.capsula`
    pub const CAPSULA: &str = "Personagem (cápsula)";
    /// `add.cilindro`
    pub const CILINDRO: &str = "Cilindro";
    /// `add.chao`
    pub const CHAO: &str = "Chão";
    /// `add.sol`
    pub const SOL: &str = "Sol";
    /// `add.lampada`
    pub const LAMPADA: &str = "Lâmpada";
    /// `add.camera`
    pub const CAMERA: &str = "Câmera";
    /// `add.particulas`
    pub const PARTICULAS: &str = "Partículas";
    /// `add.texto`
    pub const TEXTO: &str = "Texto na tela";
    /// `add.botao`
    pub const BOTAO: &str = "Botão na tela";
    /// `add.joystick`
    pub const JOYSTICK: &str = "Joystick";
    /// `add.barra`
    pub const BARRA: &str = "Barra de vida";
    /// `add.vazio`
    pub const VAZIO: &str = "Objeto vazio";
    /// `add.grupo.formas`
    pub const GRUPO_FORMAS: &str = "Formas";
    /// `add.grupo.luz_camera`
    pub const GRUPO_LUZ_CAMERA: &str = "Luz e câmera";
    /// `add.grupo.interface`
    pub const GRUPO_INTERFACE: &str = "Interface";
    /// `add.imagem`
    pub const IMAGEM: &str = "Imagem na tela";
    /// `add.painel`
    pub const PAINEL: &str = "Painel";
    /// `add.lista`
    pub const LISTA: &str = "Lista com rolagem";
    /// `add.campo_texto`
    pub const CAMPO_TEXTO: &str = "Campo de texto";
    /// `add.sprite_animado`
    pub const SPRITE_ANIMADO: &str = "Personagem 2D";
    /// `add.mapa_blocos`
    pub const MAPA_BLOCOS: &str = "Mapa de blocos";
    /// `add.terreno`
    pub const TERRENO: &str = "Terreno";
    /// `add.grupo.dois_d`
    pub const GRUPO_DOIS_D: &str = "2D";
    /// `add.grupo.mundo`
    pub const GRUPO_MUNDO: &str = "Mundo";
    /// `add.grupo.efeitos`
    pub const GRUPO_EFEITOS: &str = "Efeitos";
    /// `add.fogo`
    pub const FOGO: &str = "Fogo";
    /// `add.fumaca`
    pub const FUMACA: &str = "Fumaça";
    /// `add.chuva`
    pub const CHUVA: &str = "Chuva";
    /// `add.explosao`
    pub const EXPLOSAO: &str = "Explosão";
    /// `add.tocha`
    pub const TOCHA: &str = "Tocha";
    /// `add.trilho_camera`
    pub const TRILHO_CAMERA: &str = "Trilho de câmera";
}

pub mod ao_vivo {
    /// `ao_vivo.primeira_vez`
    pub const PRIMEIRA_VEZ: &str = "Você pode editar com o jogo rodando. O que você e a IA mudarem fica salvo; o que o jogo mexer sozinho, não.";
    /// `ao_vivo.valor_vivo.dica`
    pub const VALOR_VIVO_DICA: &str = "Valor ao vivo no jogo";
    /// `ao_vivo.criado_pelo_jogo`
    pub const CRIADO_PELO_JOGO: &str = "criado pelo jogo";
    /// `ao_vivo.criado_aviso`
    pub const CRIADO_AVISO: &str = "Este objeto foi criado pelo jogo e some ao parar. Para mudar todos, edite o molde.";
    /// `ao_vivo.ver_molde`
    pub const VER_MOLDE: &str = "Ver o molde";
    /// `ao_vivo.outra_cena`
    pub const OUTRA_CENA: &str = "O jogo está em outra cena. O que você mudar aqui vale na próxima vez que ela abrir.";
    /// `ao_vivo.aplicar_no_molde`
    pub const APLICAR_NO_MOLDE: &str = "Aplicar no molde";
    /// `ao_vivo.guardar_estado`
    pub const GUARDAR_ESTADO: &str = "Guardar posição atual na cena";
    /// `ao_vivo.reiniciar_objeto`
    pub const REINICIAR_OBJETO: &str = "Reiniciar este objeto";
    /// `ao_vivo.reiniciar_cena`
    pub const REINICIAR_CENA: &str = "Reiniciar a cena";
    /// `ao_vivo.script_atualizado`
    pub const SCRIPT_ATUALIZADO: &str = "{arquivo} atualizado no jogo";
    /// `ao_vivo.script_erro`
    pub const SCRIPT_ERRO: &str = "{arquivo} tem um erro. O jogo continua com a versão anterior.";
}

pub mod app {
    /// `app.nome`
    pub const NOME: &str = "Forja";
    /// `app.slogan`
    pub const SLOGAN: &str = "Crie jogos de celular junto com a sua IA";
}

pub mod arquivos {
    /// `arquivos.titulo`
    pub const TITULO: &str = "Arquivos";
    /// `arquivos.novo_script`
    pub const NOVO_SCRIPT: &str = "Novo script…";
    /// `arquivos.nova_cena`
    pub const NOVA_CENA: &str = "Nova cena…";
    /// `arquivos.mostrar_finder`
    pub const MOSTRAR_FINDER: &str = "Mostrar no Finder";
    /// `arquivos.excluir`
    pub const EXCLUIR: &str = "Mover para a lixeira";
    /// `arquivos.excluido`
    pub const EXCLUIDO: &str = "{arquivo} movido para a lixeira";
    /// `arquivos.vazio`
    pub const VAZIO: &str = "Nenhum arquivo ainda. Crie um script ou peça para a IA.";
}

pub mod atalhos {
    /// `atalhos.titulo`
    pub const TITULO: &str = "Atalhos";
}

pub mod atividade {
    /// `atividade.hierarquia`
    pub const HIERARQUIA: &str = "Hierarquia";
    /// `atividade.arquivos`
    pub const ARQUIVOS: &str = "Arquivos";
    /// `atividade.buscar`
    pub const BUSCAR: &str = "Buscar";
}

pub mod barra {
    /// `barra.projeto.abrir_outro`
    pub const PROJETO_ABRIR_OUTRO: &str = "Abrir outro projeto…";
    /// `barra.projeto.configuracoes`
    pub const PROJETO_CONFIGURACOES: &str = "Configurações do projeto…";
    /// `barra.projeto.tela_inicial`
    pub const PROJETO_TELA_INICIAL: &str = "Voltar à tela inicial";
    /// `barra.cena`
    pub const CENA: &str = "Cena: {nome}";
    /// `barra.cena.nova`
    pub const CENA_NOVA: &str = "Nova cena…";
    /// `barra.cena.nova.titulo`
    pub const CENA_NOVA_TITULO: &str = "Nome da nova cena";
    /// `barra.desfazer.dica`
    pub const DESFAZER_DICA: &str = "Desfazer (⌘Z). Também desfaz o que a IA mudou";
    /// `barra.refazer.dica`
    pub const REFAZER_DICA: &str = "Refazer (⇧⌘Z)";
    /// `barra.jogar`
    pub const JOGAR: &str = "Jogar";
    /// `barra.pausar`
    pub const PAUSAR: &str = "Pausar";
    /// `barra.continuar`
    pub const CONTINUAR: &str = "Continuar";
    /// `barra.parar`
    pub const PARAR: &str = "Parar";
    /// `barra.gerar_app`
    pub const GERAR_APP: &str = "Gerar app";
    /// `barra.gerar_app.android`
    pub const GERAR_APP_ANDROID: &str = "Android (APK de teste)";
    /// `barra.gerar_app.ios`
    pub const GERAR_APP_IOS: &str = "iPhone (simulador)";
    /// `barra.ia`
    pub const IA: &str = "IA";
    /// `barra.jogar.dica`
    pub const JOGAR_DICA: &str = "Jogar (⌘P)";
    /// `barra.pausar.dica`
    pub const PAUSAR_DICA: &str = "Pausar (⌘⇧P)";
    /// `barra.continuar.dica`
    pub const CONTINUAR_DICA: &str = "Continuar (⌘⇧P)";
    /// `barra.parar.dica`
    pub const PARAR_DICA: &str = "Parar (⌘P)";
    /// `barra.trilha.projeto.dica`
    pub const TRILHA_PROJETO_DICA: &str = "Projeto: abrir outro, configurações, tela inicial";
    /// `barra.trilha.cena.dica`
    pub const TRILHA_CENA_DICA: &str = "Trocar de cena";
    /// `barra.prefs.dica`
    pub const PREFS_DICA: &str = "Preferências (⌘,)";
    /// `barra.gerar_app.android_loja`
    pub const GERAR_APP_ANDROID_LOJA: &str = "Android para a loja (AAB)";
    /// `barra.gerar_app.iphone_aparelho`
    pub const GERAR_APP_IPHONE_APARELHO: &str = "iPhone de verdade";
    /// `barra.gerar_app.iphone_loja`
    pub const GERAR_APP_IPHONE_LOJA: &str = "iPhone para a loja (TestFlight)";
}

pub mod build {
    /// `build.titulo`
    pub const TITULO: &str = "Gerar app";
    /// `build.gerando`
    pub const GERANDO: &str = "Gerando {alvo}…";
    /// `build.primeira_vez`
    pub const PRIMEIRA_VEZ: &str = "A primeira vez leva alguns minutos.";
    /// `build.etapa.conferir`
    pub const ETAPA_CONFERIR: &str = "Conferindo o projeto";
    /// `build.etapa.compilar`
    pub const ETAPA_COMPILAR: &str = "Compilando o motor";
    /// `build.etapa.montar`
    pub const ETAPA_MONTAR: &str = "Montando o app";
    /// `build.pronto`
    pub const PRONTO: &str = "{alvo} pronto";
    /// `build.cancelar`
    pub const CANCELAR: &str = "Cancelar";
    /// `build.cancelado`
    pub const CANCELADO: &str = "Geração cancelada";
    /// `build.falhou`
    pub const FALHOU: &str = "Não deu para gerar o {alvo}.";
    /// `build.conserto`
    pub const CONSERTO: &str = "Como resolver: {conserto}";
    /// `build.bloqueado_problemas`
    pub const BLOQUEADO_PROBLEMAS: &str = "Corrija {n} problemas na cena antes de gerar o app.";
    /// `build.instalar`
    pub const INSTALAR: &str = "Instalar no {aparelho}";
    /// `build.alvo.android`
    pub const ALVO_ANDROID: &str = "APK de Android";
    /// `build.alvo.ios`
    pub const ALVO_IOS: &str = "app de iPhone";
    /// `build.gerar`
    pub const GERAR: &str = "Gerar";
    /// `build.resultado`
    pub const RESULTADO: &str = "{alvo}, {tamanho} em {tempo}";
    /// `build.tamanho`
    pub const TAMANHO: &str = "{n} MB";
    /// `build.tempo_seg`
    pub const TEMPO_SEG: &str = "{s} s";
    /// `build.tempo_min`
    pub const TEMPO_MIN: &str = "{m} min {s} s";
    /// `build.chip.pronto`
    pub const CHIP_PRONTO: &str = "Pronto";
    /// `build.chip.falhou`
    pub const CHIP_FALHOU: &str = "Falhou";
    /// `build.parou_na_etapa`
    pub const PAROU_NA_ETAPA: &str = "{alvo}: parou em \"{etapa}\"";
    /// `build.etapa_nome.validate`
    pub const ETAPA_NOME_VALIDATE: &str = "Conferir o projeto";
    /// `build.etapa_nome.environment`
    pub const ETAPA_NOME_ENVIRONMENT: &str = "Ferramentas do computador";
    /// `build.etapa_nome.package`
    pub const ETAPA_NOME_PACKAGE: &str = "Montar o pacote";
    /// `build.etapa_nome.compile`
    pub const ETAPA_NOME_COMPILE: &str = "Compilar";
    /// `build.etapa_nome.gradle`
    pub const ETAPA_NOME_GRADLE: &str = "Preparar o Android (Gradle)";
    /// `build.etapa_nome.sign`
    pub const ETAPA_NOME_SIGN: &str = "Assinar";
    /// `build.problemas_antes_um`
    pub const PROBLEMAS_ANTES_UM: &str = "1 problema para resolver antes";
    /// `build.problemas_antes_varios`
    pub const PROBLEMAS_ANTES_VARIOS: &str = "{n} problemas para resolver antes";
    /// `build.erro_desconhecido`
    pub const ERRO_DESCONHECIDO: &str = "A geração parou sem explicar o motivo. Abra o registro para ver os detalhes.";
    /// `build.erro_cli_nao_abriu`
    pub const ERRO_CLI_NAO_ABRIU: &str = "Não deu para abrir a ferramenta de geração ({caminho}). Reinstale o Forja.";
    /// `build.erro_cli_sem_resposta`
    pub const ERRO_CLI_SEM_RESPOSTA: &str = "A geração terminou sem resposta. Abra o registro para ver os detalhes.";
    /// `build.registro_vazio`
    pub const REGISTRO_VAZIO: &str = "O registro da geração aparece aqui.";
    /// `build.abrir_registro`
    pub const ABRIR_REGISTRO: &str = "Abrir registro";
    /// `build.abrir_pasta`
    pub const ABRIR_PASTA: &str = "Mostrar no Finder";
    /// `build.copiar_instalar`
    pub const COPIAR_INSTALAR: &str = "Copiar comando de instalação";
    /// `build.ambiente.titulo`
    pub const AMBIENTE_TITULO: &str = "Preparar o computador";
    /// `build.ambiente.ok`
    pub const AMBIENTE_OK: &str = "Pronto";
    /// `build.ambiente.falta`
    pub const AMBIENTE_FALTA: &str = "Falta instalar";
    /// `build.ambiente.checando`
    pub const AMBIENTE_CHECANDO: &str = "Conferindo…";
    /// `build.ambiente.conferir_de_novo`
    pub const AMBIENTE_CONFERIR_DE_NOVO: &str = "Conferir de novo";
    /// `build.ambiente.conferir.dica`
    pub const AMBIENTE_CONFERIR_DICA: &str = "Confere o Android SDK, o NDK, o Java, o Xcode e o Rust.";
    /// `build.ambiente.opcional`
    pub const AMBIENTE_OPCIONAL: &str = "opcional";
    /// `build.ambiente.rust`
    pub const AMBIENTE_RUST: &str = "Rust";
    /// `build.ambiente.alvo_android`
    pub const AMBIENTE_ALVO_ANDROID: &str = "Suporte a Android no Rust";
    /// `build.ambiente.sdk`
    pub const AMBIENTE_SDK: &str = "Android SDK";
    /// `build.ambiente.ndk`
    pub const AMBIENTE_NDK: &str = "Android NDK";
    /// `build.ambiente.java`
    pub const AMBIENTE_JAVA: &str = "Java";
    /// `build.ambiente.xcode`
    pub const AMBIENTE_XCODE: &str = "Xcode";
}

pub mod campo {
    /// `campo.shape`
    pub const SHAPE: &str = "Forma";
    /// `campo.size`
    pub const SIZE: &str = "Tamanho";
    /// `campo.color`
    pub const COLOR: &str = "Cor";
    /// `campo.metallic`
    pub const METALLIC: &str = "Metálico";
    /// `campo.roughness`
    pub const ROUGHNESS: &str = "Aspereza";
    /// `campo.emissive`
    pub const EMISSIVE: &str = "Brilho próprio";
    /// `campo.texture`
    pub const TEXTURE: &str = "Textura";
    /// `campo.path`
    pub const PATH: &str = "Arquivo";
    /// `campo.animation`
    pub const ANIMATION: &str = "Animação";
    /// `campo.image`
    pub const IMAGE: &str = "Imagem";
    /// `campo.width`
    pub const WIDTH: &str = "Largura";
    /// `campo.height`
    pub const HEIGHT: &str = "Altura";
    /// `campo.kind`
    pub const KIND: &str = "Tipo";
    /// `campo.intensity`
    pub const INTENSITY: &str = "Intensidade";
    /// `campo.range`
    pub const RANGE: &str = "Alcance";
    /// `campo.angle`
    pub const ANGLE: &str = "Abertura";
    /// `campo.shadows`
    pub const SHADOWS: &str = "Sombras";
    /// `campo.fov`
    pub const FOV: &str = "Campo de visão";
    /// `campo.orthographic`
    pub const ORTHOGRAPHIC: &str = "Visão 2D";
    /// `campo.follow`
    pub const FOLLOW: &str = "Seguir";
    /// `campo.follow_speed`
    pub const FOLLOW_SPEED: &str = "Rapidez";
    /// `campo.mass`
    pub const MASS: &str = "Massa";
    /// `campo.gravity_scale`
    pub const GRAVITY_SCALE: &str = "Gravidade";
    /// `campo.linear_damping`
    pub const LINEAR_DAMPING: &str = "Freio ao andar";
    /// `campo.angular_damping`
    pub const ANGULAR_DAMPING: &str = "Freio ao girar";
    /// `campo.lock_rotation`
    pub const LOCK_ROTATION: &str = "Não girar";
    /// `campo.lock_2d`
    pub const LOCK_2D: &str = "Só em 2D";
    /// `campo.sensor`
    pub const SENSOR: &str = "Só detectar";
    /// `campo.friction`
    pub const FRICTION: &str = "Atrito";
    /// `campo.bounce`
    pub const BOUNCE: &str = "Quique";
    /// `campo.params`
    pub const PARAMS: &str = "Parâmetros";
    /// `campo.volume`
    pub const VOLUME: &str = "Volume";
    /// `campo.looped`
    pub const LOOPED: &str = "Repetir";
    /// `campo.rate`
    pub const RATE: &str = "Por segundo";
    /// `campo.lifetime`
    pub const LIFETIME: &str = "Duração";
    /// `campo.speed`
    pub const SPEED: &str = "Velocidade";
    /// `campo.spread`
    pub const SPREAD: &str = "Abertura";
    /// `campo.direction`
    pub const DIRECTION: &str = "Direção";
    /// `campo.gravity`
    pub const GRAVITY: &str = "Gravidade";
    /// `campo.size_end`
    pub const SIZE_END: &str = "Tamanho final";
    /// `campo.text`
    pub const TEXT: &str = "Texto";
    /// `campo.anchor`
    pub const ANCHOR: &str = "Canto da tela";
    /// `campo.offset`
    pub const OFFSET: &str = "Deslocamento";
    /// `campo.action`
    pub const ACTION: &str = "Nome da ação";
    /// `campo.label`
    pub const LABEL: &str = "Texto do botão";
    /// `campo.key`
    pub const KEY: &str = "Tecla";
    /// `campo.value`
    pub const VALUE: &str = "Valor";
    /// `campo.sky_color`
    pub const SKY_COLOR: &str = "Cor do céu";
    /// `campo.ambient_color`
    pub const AMBIENT_COLOR: &str = "Luz ambiente";
    /// `campo.ambient_brightness`
    pub const AMBIENT_BRIGHTNESS: &str = "Força ambiente";
    /// `campo.fog_end`
    pub const FOG_END: &str = "Névoa até";
    /// `campo.bloom`
    pub const BLOOM: &str = "Brilho (bloom)";
    /// `campo.gravity_cena`
    pub const GRAVITY_CENA: &str = "Gravidade";
    /// `campo.wheels`
    pub const WHEELS: &str = "Rodas";
    /// `campo.object`
    pub const OBJECT: &str = "Objeto da roda";
    /// `campo.steer`
    pub const STEER: &str = "Volante";
    /// `campo.drive`
    pub const DRIVE: &str = "Recebe o motor";
    /// `campo.wheel_radius`
    pub const WHEEL_RADIUS: &str = "Raio da roda";
    /// `campo.engine_force`
    pub const ENGINE_FORCE: &str = "Força do motor";
    /// `campo.brake_force`
    pub const BRAKE_FORCE: &str = "Força do freio";
    /// `campo.max_speed`
    pub const MAX_SPEED: &str = "Vel. máxima";
    /// `campo.max_steer`
    pub const MAX_STEER: &str = "Giro máximo";
    /// `campo.grip`
    pub const GRIP: &str = "Aderência";
    /// `campo.suspension_travel`
    pub const SUSPENSION_TRAVEL: &str = "Curso da mola";
    /// `campo.suspension_hz`
    pub const SUSPENSION_HZ: &str = "Dureza da mola";
    /// `campo.suspension_damping`
    pub const SUSPENSION_DAMPING: &str = "Amortecimento";
    /// `campo.to`
    pub const TO: &str = "Preso em";
    /// `campo.anchor_junta`
    pub const ANCHOR_JUNTA: &str = "Ponto preso";
    /// `campo.to_anchor`
    pub const TO_ANCHOR: &str = "Ponto no outro";
    /// `campo.axis`
    pub const AXIS: &str = "Eixo";
    /// `campo.min`
    pub const MIN: &str = "Limite mínimo";
    /// `campo.max`
    pub const MAX: &str = "Limite máximo";
    /// `campo.length`
    pub const LENGTH: &str = "Comprimento";
    /// `campo.motor_speed`
    pub const MOTOR_SPEED: &str = "Vel. do motor";
    /// `campo.motor_force`
    pub const MOTOR_FORCE: &str = "Força do motor";
    /// `campo.spring_hz`
    pub const SPRING_HZ: &str = "Dureza da mola";
    /// `campo.spring_damping`
    pub const SPRING_DAMPING: &str = "Amortecimento";
    /// `campo.break_force`
    pub const BREAK_FORCE: &str = "Resistência";
    /// `campo.collide`
    pub const COLLIDE: &str = "Batem entre si";
    /// `campo.width_end`
    pub const WIDTH_END: &str = "Largura final";
    /// `campo.flat`
    pub const FLAT: &str = "No chão";
    /// `campo.on`
    pub const ON: &str = "Começa ligado";
    /// `campo.fit`
    pub const FIT: &str = "Usar o modelo";
    /// `campo.animation_speed`
    pub const ANIMATION_SPEED: &str = "Vel. animação";
    /// `campo.columns`
    pub const COLUMNS: &str = "Colunas";
    /// `campo.rows`
    pub const ROWS: &str = "Linhas";
    /// `campo.fps`
    pub const FPS: &str = "Quadros/s";
    /// `campo.animations`
    pub const ANIMATIONS: &str = "Animações";
    /// `campo.name`
    pub const NAME: &str = "Nome";
    /// `campo.from`
    pub const FROM: &str = "Primeiro";
    /// `campo.to_frame`
    pub const TO_FRAME: &str = "Último";
    /// `campo.pixel_art`
    pub const PIXEL_ART: &str = "Pixels nítidos";
    /// `campo.sem_animacao`
    pub const SEM_ANIMACAO: &str = "Nenhuma";
    /// `campo.flip_x`
    pub const FLIP_X: &str = "Virar de lado";
    /// `campo.flip_y`
    pub const FLIP_Y: &str = "Ponta-cabeça";
    /// `campo.tile_size`
    pub const TILE_SIZE: &str = "Tamanho bloco";
    /// `campo.map`
    pub const MAP: &str = "Mapa";
    /// `campo.solid_tiles`
    pub const SOLID_TILES: &str = "Blocos sólidos";
    /// `campo.agent_radius`
    pub const AGENT_RADIUS: &str = "Raio do corpo";
    /// `campo.agent_height`
    pub const AGENT_HEIGHT: &str = "Altura";
    /// `campo.stop_distance`
    pub const STOP_DISTANCE: &str = "Parar antes";
    /// `campo.max_climb`
    pub const MAX_CLIMB: &str = "Degrau máximo";
    /// `campo.max_slope`
    pub const MAX_SLOPE: &str = "Rampa máxima";
    /// `campo.turn`
    pub const TURN: &str = "Vira sozinho";
    /// `campo.heightmap`
    pub const HEIGHTMAP: &str = "Relevo";
    /// `campo.max_height`
    pub const MAX_HEIGHT: &str = "Altura máxima";
    /// `campo.layers`
    pub const LAYERS: &str = "Texturas";
    /// `campo.splatmap`
    pub const SPLATMAP: &str = "Pintura";
    /// `campo.texture_scale`
    pub const TEXTURE_SCALE: &str = "Repetição";
    /// `campo.lod_levels`
    pub const LOD_LEVELS: &str = "Versões";
    /// `campo.lod_distance`
    pub const LOD_DISTANCE: &str = "Distância";
    /// `campo.slice`
    pub const SLICE: &str = "Borda fixa";
    /// `campo.corner_radius`
    pub const CORNER_RADIUS: &str = "Cantos";
    /// `campo.padding`
    pub const PADDING: &str = "Margem interna";
    /// `campo.block_touch`
    pub const BLOCK_TOUCH: &str = "Bloqueia toque";
    /// `campo.items`
    pub const ITEMS: &str = "Itens";
    /// `campo.item_height`
    pub const ITEM_HEIGHT: &str = "Altura do item";
    /// `campo.spacing`
    pub const SPACING: &str = "Espaço entre";
    /// `campo.placeholder`
    pub const PLACEHOLDER: &str = "Texto de dica";
    /// `campo.max_chars`
    pub const MAX_CHARS: &str = "Máx. de letras";
    /// `campo.keyboard`
    pub const KEYBOARD: &str = "Teclado";
    /// `campo.opacity`
    pub const OPACITY: &str = "Transparência";
    /// `campo.main_language`
    pub const MAIN_LANGUAGE: &str = "Idioma base";
    /// `campo.time_of_day`
    pub const TIME_OF_DAY: &str = "Hora do dia";
    /// `campo.sky`
    pub const SKY: &str = "Tipo de céu";
    /// `campo.fog_start`
    pub const FOG_START: &str = "Névoa desde";
    /// `campo.fog_color`
    pub const FOG_COLOR: &str = "Cor da névoa";
    /// `campo.ambient_from_sky`
    pub const AMBIENT_FROM_SKY: &str = "Luz do céu";
    /// `campo.flicker`
    pub const FLICKER: &str = "Piscar";
    /// `campo.flicker_speed`
    pub const FLICKER_SPEED: &str = "Ritmo";
    /// `campo.flicker_amount`
    pub const FLICKER_AMOUNT: &str = "Variação";
    /// `campo.flicker_offset`
    pub const FLICKER_OFFSET: &str = "Atraso";
    /// `campo.target`
    pub const TARGET: &str = "Aponta para";
    /// `campo.day_seconds`
    pub const DAY_SECONDS: &str = "Duração do dia";
    /// `campo.horizon_color`
    pub const HORIZON_COLOR: &str = "Cor horizonte";
    /// `campo.preset`
    pub const PRESET: &str = "Estilo";
    /// `campo.tonemapping`
    pub const TONEMAPPING: &str = "Tons";
    /// `campo.exposure`
    pub const EXPOSURE: &str = "Exposição";
    /// `campo.bloom_intensity`
    pub const BLOOM_INTENSITY: &str = "Força brilho";
    /// `campo.bloom_threshold`
    pub const BLOOM_THRESHOLD: &str = "Limite brilho";
    /// `campo.saturation`
    pub const SATURATION: &str = "Saturação";
    /// `campo.contrast`
    pub const CONTRAST: &str = "Contraste";
    /// `campo.temperature`
    pub const TEMPERATURE: &str = "Temperatura";
    /// `campo.vignette`
    pub const VIGNETTE: &str = "Vinheta";
    /// `campo.chromatic_aberration`
    pub const CHROMATIC_ABERRATION: &str = "Borda colorida";
    /// `campo.depth_of_field`
    pub const DEPTH_OF_FIELD: &str = "Desfoque";
    /// `campo.focus_distance`
    pub const FOCUS_DISTANCE: &str = "Distância foco";
    /// `campo.quality`
    pub const QUALITY: &str = "Qualidade";
    /// `campo.dead_zone`
    pub const DEAD_ZONE: &str = "Folga";
    /// `campo.smooth`
    pub const SMOOTH: &str = "Suavidade";
    /// `campo.behind`
    pub const BEHIND: &str = "Atrás do alvo";
    /// `campo.turn_smooth`
    pub const TURN_SMOOTH: &str = "Curva suave";
    /// `campo.lean`
    pub const LEAN: &str = "Inclinação";
    /// `campo.player_orbit`
    pub const PLAYER_ORBIT: &str = "Girar no dedo";
    /// `campo.look_action`
    pub const LOOK_ACTION: &str = "Joystick giro";
    /// `campo.recenter`
    pub const RECENTER: &str = "Voltar atrás";
    /// `campo.auto_focus`
    pub const AUTO_FOCUS: &str = "Foco no alvo";
    /// `campo.focus`
    pub const FOCUS: &str = "Objeto em foco";
    /// `campo.collide_camera`
    pub const COLLIDE_CAMERA: &str = "Não atravessa";
    /// `campo.look_height`
    pub const LOOK_HEIGHT: &str = "Altura olhar";
    /// `campo.look_smooth`
    pub const LOOK_SMOOTH: &str = "Giro suave";
    /// `campo.fade_in`
    pub const FADE_IN: &str = "Abre do preto";
    /// `campo.look_ahead`
    pub const LOOK_AHEAD: &str = "Olhar à frente";
    /// `campo.look_at`
    pub const LOOK_AT: &str = "Olhar para";
    /// `campo.blend_time`
    pub const BLEND_TIME: &str = "Troca suave";
    /// `campo.points`
    pub const POINTS: &str = "Pontos";
    /// `campo.duration`
    pub const DURATION: &str = "Duração";
    /// `campo.autoplay`
    pub const AUTOPLAY: &str = "Começa sozinho";
    /// `campo.tracks`
    pub const TRACKS: &str = "Trilhas";
    /// `campo.field`
    pub const FIELD: &str = "O que muda";
    /// `campo.keys`
    pub const KEYS: &str = "Marcas";
    /// `campo.time`
    pub const TIME: &str = "Segundo";
    /// `campo.curve`
    pub const CURVE: &str = "Curva";
    /// `campo.clips`
    pub const CLIPS: &str = "Animações";
    /// `campo.once`
    pub const ONCE: &str = "Só uma vez";
    /// `campo.fade`
    pub const FADE: &str = "Mistura";
    /// `campo.wind`
    pub const WIND: &str = "Vento";
    /// `campo.max_particles`
    pub const MAX_PARTICLES: &str = "Limite";
    /// `campo.burst`
    pub const BURST: &str = "Rajada";
    /// `campo.color_end`
    pub const COLOR_END: &str = "Cor final";
    /// `campo.hit_ground`
    pub const HIT_GROUND: &str = "Bate no chão";
    /// `campo.color_mid`
    pub const COLOR_MID: &str = "Cor do meio";
    /// `campo.turbulence`
    pub const TURBULENCE: &str = "Agitação";
    /// `campo.light`
    pub const LIGHT: &str = "Luz ao redor";
    /// `campo.drag`
    pub const DRAG: &str = "Freio do ar";
    /// `campo.area`
    pub const AREA: &str = "Área";
    /// `campo.blend`
    pub const BLEND: &str = "Mistura";
    /// `campo.stretch`
    pub const STRETCH: &str = "Esticar";
    /// `campo.radius`
    pub const RADIUS: &str = "Raio";
}

pub mod celular {
    /// `celular.ver`
    pub const VER: &str = "Ver no celular";
    /// `celular.ver.dica`
    pub const VER_DICA: &str = "Abre o jogo no emulador Android e mostra cada mudança na hora, sem gerar o app de novo.";
    /// `celular.titulo`
    pub const TITULO: &str = "Modo de teste";
    /// `celular.instalar_player`
    pub const INSTALAR_PLAYER: &str = "Instalar o Player Forja";
    /// `celular.instalar.texto`
    pub const INSTALAR_TEXTO: &str = "Na primeira vez, o celular precisa do Player Forja. Leva cerca de 1 minuto.";
    /// `celular.procurando`
    pub const PROCURANDO: &str = "Procurando aparelhos…";
    /// `celular.nenhum`
    pub const NENHUM: &str = "Nenhum emulador Android aberto. Abra um para testar o jogo nele.";
    /// `celular.abrir_emulador`
    pub const ABRIR_EMULADOR: &str = "Abrir emulador Android";
    /// `celular.abrir_simulador`
    pub const ABRIR_SIMULADOR: &str = "Abrir simulador de iPhone";
    /// `celular.ajuda_usb`
    pub const AJUDA_USB: &str = "Como ativar a depuração USB";
    /// `celular.wifi`
    pub const WIFI: &str = "Conectar pela rede Wi-Fi";
    /// `celular.codigo`
    pub const CODIGO: &str = "Digite este código no Player Forja: {codigo}";
    /// `celular.codigo_expira`
    pub const CODIGO_EXPIRA: &str = "O código vale por 2 minutos.";
    /// `celular.codigo_bloqueado`
    pub const CODIGO_BLOQUEADO: &str = "Muitas tentativas erradas. Tente de novo em 1 minuto.";
    /// `celular.enviando`
    pub const ENVIANDO: &str = "Enviando o jogo para o celular… {pct}%";
    /// `celular.conectado`
    pub const CONECTADO: &str = "Conectado a {aparelho}";
    /// `celular.desconectar`
    pub const DESCONECTAR: &str = "Desconectar";
    /// `celular.reiniciar`
    pub const REINICIAR: &str = "Reiniciar jogo";
    /// `celular.parar`
    pub const PARAR: &str = "Parar";
    /// `celular.parado`
    pub const PARADO: &str = "Modo de teste parado";
    /// `celular.fechar_emulador`
    pub const FECHAR_EMULADOR: &str = "Fechar o emulador";
    /// `celular.fechar_emulador.dica`
    pub const FECHAR_EMULADOR_DICA: &str = "O emulador gasta CPU do Mac. Feche quando terminar de testar.";
    /// `celular.deixar_aberto`
    pub const DEIXAR_ABERTO: &str = "Deixar aberto";
    /// `celular.abrindo_emulador`
    pub const ABRINDO_EMULADOR: &str = "Abrindo o emulador… Pode levar 1 minuto.";
    /// `celular.sem_emulador`
    pub const SEM_EMULADOR: &str = "O emulador Android não está instalado. Veja em Preparar o computador.";
    /// `celular.reiniciar_para_ver`
    pub const REINICIAR_PARA_VER: &str = "Esta mudança só aparece no celular depois de reiniciar o jogo.";
    /// `celular.nao_e_o_app`
    pub const NAO_E_O_APP: &str = "O Modo de teste não é o app final. Para publicar, use Gerar app.";
    /// `celular.desconectou`
    pub const DESCONECTOU: &str = "{aparelho} desconectou. Tentando de novo…";
    /// `celular.iphone_em_breve`
    pub const IPHONE_EM_BREVE: &str = "iPhone fica para depois. Por enquanto, o Modo de teste usa o emulador Android.";
}

pub mod cena {
    /// `cena.adicionar`
    pub const ADICIONAR: &str = "Adicionar";
    /// `cena.ferramenta.mover`
    pub const FERRAMENTA_MOVER: &str = "Mover";
    /// `cena.ferramenta.girar`
    pub const FERRAMENTA_GIRAR: &str = "Girar";
    /// `cena.ferramenta.escala`
    pub const FERRAMENTA_ESCALA: &str = "Escala";
    /// `cena.encaixar`
    pub const ENCAIXAR: &str = "Encaixar";
    /// `cena.focar`
    pub const FOCAR: &str = "Focar na seleção";
    /// `cena.dica_navegacao`
    pub const DICA_NAVEGACAO: &str = "Arraste para girar · Botão direito ou ⌥ para mover · Role para aproximar · F para focar · ⇧ para encaixar";
    /// `cena.vazia.titulo`
    pub const VAZIA_TITULO: &str = "Cena vazia";
    /// `cena.vazia.texto`
    pub const VAZIA_TEXTO: &str = "Adicione um objeto ou peça para a sua IA montar a cena.";
    /// `cena.travada_jogando`
    pub const TRAVADA_JOGANDO: &str = "Pare o jogo para editar a cena";
    /// `cena.ui_editar_no_jogo`
    pub const UI_EDITAR_NO_JOGO: &str = "Itens de interface ficam na tela do aparelho. Ajuste a posição no Inspetor.";
    /// `cena.ver_caminhos`
    pub const VER_CAMINHOS: &str = "Mostrar onde dá para andar";
    /// `cena.calculando_caminhos`
    pub const CALCULANDO_CAMINHOS: &str = "Calculando onde dá para andar…";
    /// `cena.previa`
    pub const PREVIA: &str = "Prévia dos efeitos";
    /// `cena.previa.dica`
    pub const PREVIA_DICA: &str = "Mostra partículas, luz piscando e animações sem apertar Jogar. Desligue para o editor ficar leve.";
    /// `cena.ver_pela_camera`
    pub const VER_PELA_CAMERA: &str = "Ver pela câmera";
    /// `cena.dica_trilho`
    pub const DICA_TRILHO: &str = "Arraste os pontos do trilho. Shift sobe e desce.";
}

pub mod cmd {
    /// `cmd.paleta`
    pub const PALETA: &str = "Abrir paleta de comandos";
    /// `cmd.jogar`
    pub const JOGAR: &str = "Jogar ou parar";
    /// `cmd.pausar`
    pub const PAUSAR: &str = "Pausar ou continuar";
    /// `cmd.salvar`
    pub const SALVAR: &str = "Salvar";
    /// `cmd.desfazer`
    pub const DESFAZER: &str = "Desfazer";
    /// `cmd.refazer`
    pub const REFAZER: &str = "Refazer";
    /// `cmd.duplicar`
    pub const DUPLICAR: &str = "Duplicar objeto";
    /// `cmd.excluir`
    pub const EXCLUIR: &str = "Excluir objeto";
    /// `cmd.renomear`
    pub const RENOMEAR: &str = "Renomear objeto";
    /// `cmd.focar`
    pub const FOCAR: &str = "Focar na seleção";
    /// `cmd.mover`
    pub const MOVER: &str = "Ferramenta Mover";
    /// `cmd.girar`
    pub const GIRAR: &str = "Ferramenta Girar";
    /// `cmd.escala`
    pub const ESCALA: &str = "Ferramenta Escala";
    /// `cmd.lateral`
    pub const LATERAL: &str = "Mostrar ou ocultar barra lateral";
    /// `cmd.inferior`
    pub const INFERIOR: &str = "Mostrar ou ocultar painel inferior";
    /// `cmd.ia`
    pub const IA: &str = "Mostrar ou ocultar painel da IA";
    /// `cmd.fechar_aba`
    pub const FECHAR_ABA: &str = "Fechar aba";
    /// `cmd.proxima_aba`
    pub const PROXIMA_ABA: &str = "Próxima aba";
    /// `cmd.buscar`
    pub const BUSCAR: &str = "Buscar";
    /// `cmd.substituir`
    pub const SUBSTITUIR: &str = "Substituir no arquivo";
    /// `cmd.prefs`
    pub const PREFS: &str = "Abrir preferências";
    /// `cmd.atalhos`
    pub const ATALHOS: &str = "Ver atalhos";
    /// `cmd.add_componente`
    pub const ADD_COMPONENTE: &str = "Adicionar componente";
    /// `cmd.nova_cena`
    pub const NOVA_CENA: &str = "Nova cena";
    /// `cmd.trocar_cena`
    pub const TROCAR_CENA: &str = "Trocar de cena";
    /// `cmd.novo_script`
    pub const NOVO_SCRIPT: &str = "Novo script";
    /// `cmd.abrir_projeto`
    pub const ABRIR_PROJETO: &str = "Abrir projeto";
    /// `cmd.tela_inicial`
    pub const TELA_INICIAL: &str = "Voltar à tela inicial";
    /// `cmd.config_projeto`
    pub const CONFIG_PROJETO: &str = "Configurações do projeto";
    /// `cmd.gerar_android`
    pub const GERAR_ANDROID: &str = "Gerar app Android";
    /// `cmd.gerar_ios`
    pub const GERAR_IOS: &str = "Gerar app iPhone (simulador)";
    /// `cmd.ver_problemas`
    pub const VER_PROBLEMAS: &str = "Ver problemas";
    /// `cmd.limpar_console`
    pub const LIMPAR_CONSOLE: &str = "Limpar console";
    /// `cmd.conectar_ia`
    pub const CONECTAR_IA: &str = "Conectar IA";
    /// `cmd.ver_no_celular`
    pub const VER_NO_CELULAR: &str = "Ver no celular";
    /// `cmd.parar_celular`
    pub const PARAR_CELULAR: &str = "Parar o modo de teste";
    /// `cmd.reiniciar_celular`
    pub const REINICIAR_CELULAR: &str = "Reiniciar o jogo no celular";
    /// `cmd.reiniciar_cena`
    pub const REINICIAR_CENA: &str = "Reiniciar a cena";
    /// `cmd.ver_caminhos`
    pub const VER_CAMINHOS: &str = "Mostrar ou esconder onde dá para andar";
    /// `cmd.previa`
    pub const PREVIA: &str = "Ligar ou desligar a prévia dos efeitos";
}

pub mod codigo {
    /// `codigo.salvar`
    pub const SALVAR: &str = "Salvar";
    /// `codigo.erro_linha`
    pub const ERRO_LINHA: &str = "Linha {l}, coluna {c}: {mensagem}";
    /// `codigo.novo_script`
    pub const NOVO_SCRIPT: &str = "Novo script…";
    /// `codigo.novo_script.titulo`
    pub const NOVO_SCRIPT_TITULO: &str = "Nome do script";
    /// `codigo.novo_script.modelo`
    pub const NOVO_SCRIPT_MODELO: &str = "// Roda uma vez quando o objeto aparece.\nfn on_start() {\n}\n\n// Roda a cada quadro. dt = segundos desde o último quadro.\nfn on_update(dt) {\n}\n";
    /// `codigo.buscar`
    pub const BUSCAR: &str = "Buscar";
    /// `codigo.substituir`
    pub const SUBSTITUIR: &str = "Substituir";
    /// `codigo.substituir_tudo`
    pub const SUBSTITUIR_TUDO: &str = "Substituir tudo";
    /// `codigo.ir_para_linha`
    pub const IR_PARA_LINHA: &str = "Ir para a linha…";
    /// `codigo.resultados`
    pub const RESULTADOS: &str = "{i} de {n}";
    /// `codigo.conflito`
    pub const CONFLITO: &str = "A IA mudou este script enquanto você editava.";
    /// `codigo.conflito.usar_ia`
    pub const CONFLITO_USAR_IA: &str = "Usar a versão da IA";
    /// `codigo.conflito.manter`
    pub const CONFLITO_MANTER: &str = "Manter a minha";
}

pub mod comp {
    /// `comp.mesh`
    pub const MESH: &str = "Forma 3D";
    /// `comp.model`
    pub const MODEL: &str = "Modelo 3D";
    /// `comp.sprite`
    pub const SPRITE: &str = "Imagem 2D";
    /// `comp.light`
    pub const LIGHT: &str = "Luz";
    /// `comp.camera`
    pub const CAMERA: &str = "Câmera";
    /// `comp.rigidbody`
    pub const RIGIDBODY: &str = "Corpo físico";
    /// `comp.collider`
    pub const COLLIDER: &str = "Colisão";
    /// `comp.script`
    pub const SCRIPT: &str = "Script";
    /// `comp.audio`
    pub const AUDIO: &str = "Som";
    /// `comp.particles`
    pub const PARTICLES: &str = "Partículas";
    /// `comp.trail`
    pub const TRAIL: &str = "Rastro";
    /// `comp.text`
    pub const TEXT: &str = "Texto na tela";
    /// `comp.button`
    pub const BUTTON: &str = "Botão na tela";
    /// `comp.joystick`
    pub const JOYSTICK: &str = "Joystick";
    /// `comp.bar`
    pub const BAR: &str = "Barra";
    /// `comp.vehicle`
    pub const VEHICLE: &str = "Carro";
    /// `comp.joint`
    pub const JOINT: &str = "Junta";
    /// `comp.tilemap`
    pub const TILEMAP: &str = "Mapa de blocos";
    /// `comp.nav_agent`
    pub const NAV_AGENT: &str = "Acha caminho";
    /// `comp.terrain`
    pub const TERRAIN: &str = "Terreno";
    /// `comp.lod`
    pub const LOD: &str = "Versões leves";
    /// `comp.image`
    pub const IMAGE: &str = "Imagem na tela";
    /// `comp.panel`
    pub const PANEL: &str = "Painel na tela";
    /// `comp.list`
    pub const LIST: &str = "Lista na tela";
    /// `comp.input`
    pub const INPUT: &str = "Campo de texto";
    /// `comp.visual`
    pub const VISUAL: &str = "Visual";
    /// `comp.camera_rig`
    pub const CAMERA_RIG: &str = "Câmera cinema";
    /// `comp.camera_rail`
    pub const CAMERA_RAIL: &str = "Trilho câmera";
    /// `comp.timeline`
    pub const TIMELINE: &str = "Linha do tempo";
}

pub mod comum {
    /// `comum.cancelar`
    pub const CANCELAR: &str = "Cancelar";
    /// `comum.salvar`
    pub const SALVAR: &str = "Salvar";
    /// `comum.nao_salvar`
    pub const NAO_SALVAR: &str = "Não salvar";
    /// `comum.fechar`
    pub const FECHAR: &str = "Fechar";
    /// `comum.copiar`
    pub const COPIAR: &str = "Copiar";
    /// `comum.excluir`
    pub const EXCLUIR: &str = "Excluir";
    /// `comum.renomear`
    pub const RENOMEAR: &str = "Renomear";
    /// `comum.duplicar`
    pub const DUPLICAR: &str = "Duplicar";
    /// `comum.desfazer`
    pub const DESFAZER: &str = "Desfazer";
    /// `comum.refazer`
    pub const REFAZER: &str = "Refazer";
    /// `comum.buscar`
    pub const BUSCAR: &str = "Buscar";
    /// `comum.escolher`
    pub const ESCOLHER: &str = "Escolher…";
    /// `comum.escolher_arquivo`
    pub const ESCOLHER_ARQUIVO: &str = "Escolher arquivo…";
    /// `comum.trocar`
    pub const TROCAR: &str = "Trocar…";
    /// `comum.carregando`
    pub const CARREGANDO: &str = "Carregando…";
    /// `comum.ok`
    pub const OK: &str = "Pronto";
    /// `comum.tentar_de_novo`
    pub const TENTAR_DE_NOVO: &str = "Tentar de novo";
    /// `comum.abrir_pasta`
    pub const ABRIR_PASTA: &str = "Abrir pasta";
    /// `comum.mostrar_detalhes`
    pub const MOSTRAR_DETALHES: &str = "Mostrar detalhes";
    /// `comum.ocultar_detalhes`
    pub const OCULTAR_DETALHES: &str = "Ocultar detalhes";
}

pub mod conserto {
    /// `conserto.duplicate_id`
    pub const DUPLICATE_ID: &str = "Renomeie um deles.";
    /// `conserto.missing_parent`
    pub const MISSING_PARENT: &str = "Arraste-o para outro lugar na Hierarquia.";
    /// `conserto.parent_cycle`
    pub const PARENT_CYCLE: &str = "Arraste-o para fora do grupo na Hierarquia.";
    /// `conserto.bad_path`
    pub const BAD_PATH: &str = "Escolha um arquivo de dentro do projeto.";
    /// `conserto.missing_file`
    pub const MISSING_FILE: &str = "Escolha outro arquivo no Inspetor.";
    /// `conserto.script_syntax`
    pub const SCRIPT_SYNTAX: &str = "Abra o script na linha indicada.";
    /// `conserto.bad_color`
    pub const BAD_COLOR: &str = "Escolha a cor no seletor.";
    /// `conserto.bad_scale`
    pub const BAD_SCALE: &str = "Use números positivos.";
    /// `conserto.bad_size`
    pub const BAD_SIZE: &str = "Use números positivos.";
    /// `conserto.collider_without_shape`
    pub const COLLIDER_WITHOUT_SHAPE: &str = "Escolha a forma na Colisão ou adicione uma Forma 3D.";
    /// `conserto.bad_mass`
    pub const BAD_MASS: &str = "Use um número positivo.";
    /// `conserto.body_without_collider`
    pub const BODY_WITHOUT_COLLIDER: &str = "Adicione o componente Colisão.";
    /// `conserto.nested_body`
    pub const NESTED_BODY: &str = "Tire-o do grupo na Hierarquia.";
    /// `conserto.missing_target`
    pub const MISSING_TARGET: &str = "Escolha outro objeto em Seguir ou Olhar para.";
    /// `conserto.no_camera`
    pub const NO_CAMERA: &str = "Adicione uma Câmera.";
    /// `conserto.many_cameras`
    pub const MANY_CAMERAS: &str = "Deixe só uma câmera ou transforme as outras em molde.";
    /// `conserto.no_light`
    pub const NO_LIGHT: &str = "Adicione um Sol.";
    /// `conserto.mobile_shadows`
    pub const MOBILE_SHADOWS: &str = "Deixe sombra só no Sol.";
    /// `conserto.joint_body`
    pub const JOINT_BODY: &str = "Adicione o componente Corpo físico.";
    /// `conserto.joint_self`
    pub const JOINT_SELF: &str = "Escolha outro objeto em Preso em.";
    /// `conserto.missing_joint_target`
    pub const MISSING_JOINT_TARGET: &str = "Escolha outro objeto em Preso em, ou deixe vazio para prender no mundo.";
    /// `conserto.joint_target_body`
    pub const JOINT_TARGET_BODY: &str = "Adicione Corpo físico no outro objeto (Parado, se ele não se mexe).";
    /// `conserto.joint_static`
    pub const JOINT_STATIC: &str = "Deixe pelo menos um dos dois como Cai e colide.";
    /// `conserto.joint_axis`
    pub const JOINT_AXIS: &str = "Use 1 em X, Y ou Z.";
    /// `conserto.joint_limits`
    pub const JOINT_LIMITS: &str = "Troque os dois valores.";
    /// `conserto.joint_value`
    pub const JOINT_VALUE: &str = "Use valores positivos em dureza, força do motor e resistência.";
    /// `conserto.vehicle_body`
    pub const VEHICLE_BODY: &str = "Adicione Corpo físico (Cai e colide) e Colisão.";
    /// `conserto.vehicle_wheels`
    pub const VEHICLE_WHEELS: &str = "Adicione as rodas em Rodas.";
    /// `conserto.vehicle_no_drive`
    pub const VEHICLE_NO_DRIVE: &str = "Marque Recebe o motor nas rodas de tração.";
    /// `conserto.vehicle_value`
    pub const VEHICLE_VALUE: &str = "Use valores positivos em raio da roda, velocidade máxima e dureza da mola.";
    /// `conserto.missing_wheel`
    pub const MISSING_WHEEL: &str = "Crie a roda dentro do carro na Hierarquia.";
    /// `conserto.wheel_parent`
    pub const WHEEL_PARENT: &str = "Arraste a roda para dentro do carro na Hierarquia.";
    /// `conserto.fit_without_model`
    pub const FIT_WITHOUT_MODEL: &str = "Desligue Usar o modelo ou adicione um Modelo 3D.";
    /// `conserto.exact_dynamic`
    pub const EXACT_DYNAMIC: &str = "Use \"Contorno simples\" ou uma forma simples na Colisão.";
    /// `conserto.trail_value`
    pub const TRAIL_VALUE: &str = "Use duração e largura maiores que zero, e largura final sem número negativo.";
    /// `conserto.wheel_collider`
    pub const WHEEL_COLLIDER: &str = "Remova o componente Colisão da roda.";
    /// `conserto.desconhecido`
    pub const DESCONHECIDO: &str = "{conserto original}";
    /// `conserto.heightmap_missing`
    pub const HEIGHTMAP_MISSING: &str = "Escolha uma imagem em tons de cinza no campo Relevo.";
    /// `conserto.nav_no_ground`
    pub const NAV_NO_GROUND: &str = "Ponha Colisão no chão, sem Corpo físico ou com ele Parado.";
    /// `conserto.lod_without_model`
    pub const LOD_WITHOUT_MODEL: &str = "Adicione um Modelo 3D ou remova as Versões leves.";
    /// `conserto.unknown_animation`
    pub const UNKNOWN_ANIMATION: &str = "Escolha uma animação da lista no Inspetor.";
    /// `conserto.tilemap_value`
    pub const TILEMAP_VALUE: &str = "Use Colunas, Linhas e Tamanho bloco maiores que zero.";
    /// `conserto.tilemap_letter`
    pub const TILEMAP_LETTER: &str = "Pinte só com os blocos da imagem, ou corrija Colunas e Linhas.";
    /// `conserto.tilemap_size`
    pub const TILEMAP_SIZE: &str = "Divida o mapa em mais de um objeto.";
    /// `conserto.tilemap_alone`
    pub const TILEMAP_ALONE: &str = "Ponha o outro componente em um objeto separado.";
    /// `conserto.tilemap_collider`
    pub const TILEMAP_COLLIDER: &str = "Remova a Colisão; Blocos sólidos diz o que bloqueia.";
    /// `conserto.nav_value`
    pub const NAV_VALUE: &str = "Use Velocidade, Raio do corpo e Altura maiores que zero, e Rampa máxima de 0 a 89.";
    /// `conserto.nav_child`
    pub const NAV_CHILD: &str = "Tire o objeto de dentro do outro na Hierarquia.";
    /// `conserto.nav_static`
    pub const NAV_STATIC: &str = "Troque o Corpo físico para \"Movido por script\" ou \"Cai e colide\".";
    /// `conserto.translation_missing`
    pub const TRANSLATION_MISSING: &str = "Abra Configurações do projeto › Idiomas, ou peça para a IA traduzir.";
    /// `conserto.translation_unknown_key`
    pub const TRANSLATION_UNKNOWN_KEY: &str = "Confira o nome da chave ou crie o texto em `idiomas/`.";
    /// `conserto.particles_heavy`
    pub const PARTICLES_HEAVY: &str = "Diminua Por segundo ou Limite, ou use Qualidade baixa.";
    /// `conserto.rail_points`
    pub const RAIL_POINTS: &str = "Adicione pelo menos 2 pontos ao trilho.";
    /// `conserto.rail_duration`
    pub const RAIL_DURATION: &str = "Use os segundos do passeio na Duração, como 6.";
    /// `conserto.rig_without_camera`
    pub const RIG_WITHOUT_CAMERA: &str = "Adicione uma Câmera ao mesmo objeto.";
    /// `conserto.rig_bounds`
    pub const RIG_BOUNDS: &str = "Troque os valores de Limite mínimo e Limite máximo.";
    /// `conserto.timeline_value`
    pub const TIMELINE_VALUE: &str = "Ponha as marcas em ordem de tempo, com o valor do tipo certo, e sem trilha vazia ou repetida.";
    /// `conserto.visual_no_camera`
    pub const VISUAL_NO_CAMERA: &str = "Mova o Visual para a Câmera.";
}

pub mod console {
    /// `console.titulo`
    pub const TITULO: &str = "Console";
    /// `console.limpar`
    pub const LIMPAR: &str = "Limpar";
    /// `console.filtro.tudo`
    pub const FILTRO_TUDO: &str = "Tudo";
    /// `console.filtro.avisos`
    pub const FILTRO_AVISOS: &str = "Avisos";
    /// `console.filtro.erros`
    pub const FILTRO_ERROS: &str = "Erros";
    /// `console.vazio.titulo`
    pub const VAZIO_TITULO: &str = "Nada por aqui ainda";
    /// `console.vazio.texto`
    pub const VAZIO_TEXTO: &str = "Mensagens do jogo, dos scripts e da IA aparecem aqui.";
    /// `console.origem_celular`
    pub const ORIGEM_CELULAR: &str = "celular";
    /// `console.vibrou`
    pub const VIBROU: &str = "Vibração {forca}";
    /// `console.musica`
    pub const MUSICA: &str = "Música: {arquivo}";
}

pub mod dialogo {
    /// `dialogo.salvar_antes.titulo`
    pub const SALVAR_ANTES_TITULO: &str = "Salvar as mudanças em {arquivo}?";
    /// `dialogo.salvar_antes.texto`
    pub const SALVAR_ANTES_TEXTO: &str = "Se não salvar, as mudanças serão perdidas.";
    /// `dialogo.desfazer_ate`
    pub const DESFAZER_ATE: &str = "Desfazer esta mudança e as {n} que vieram depois?";
    /// `dialogo.restaurar_prefs`
    pub const RESTAURAR_PREFS: &str = "Voltar todas as preferências ao padrão?";
}

pub mod erro {
    /// `erro.pasta_sem_projeto`
    pub const PASTA_SEM_PROJETO: &str = "Esta pasta não tem um jogo do Forja. Escolha a pasta que tem o arquivo forja.json.";
    /// `erro.projeto_ja_existe`
    pub const PROJETO_JA_EXISTE: &str = "Já existe um jogo nesta pasta.";
    /// `erro.nome_repetido`
    pub const NOME_REPETIDO: &str = "Já existe um objeto chamado \"{nome}\". Escolha outro nome.";
    /// `erro.nome_vazio`
    pub const NOME_VAZIO: &str = "O nome não pode ficar vazio.";
    /// `erro.nao_gravou`
    pub const NAO_GRAVOU: &str = "Não deu para salvar {arquivo}. Confira se a pasta existe e se há espaço no disco.";
    /// `erro.nao_leu`
    pub const NAO_LEU: &str = "Não deu para abrir {arquivo}.";
    /// `erro.cena_com_erro_no_disco`
    pub const CENA_COM_ERRO_NO_DISCO: &str = "A cena no disco tem um erro e não foi carregada. Peça para a IA corrigir ou desfaça a última mudança.";
    /// `erro.id_pacote_invalido`
    pub const ID_PACOTE_INVALIDO: &str = "Use letras minúsculas, números e pontos, como com.estudio.jogo.";
}

pub mod hier {
    /// `hier.titulo`
    pub const TITULO: &str = "Hierarquia";
    /// `hier.secao.objetos`
    pub const SECAO_OBJETOS: &str = "Objetos";
    /// `hier.add.dica`
    pub const ADD_DICA: &str = "Adicionar objeto";
    /// `hier.buscar`
    pub const BUSCAR: &str = "Buscar objeto";
    /// `hier.sem_resultado`
    pub const SEM_RESULTADO: &str = "Nenhum objeto com \"{busca}\"";
    /// `hier.molde`
    pub const MOLDE: &str = "molde";
    /// `hier.menu.duplicar`
    pub const MENU_DUPLICAR: &str = "Duplicar";
    /// `hier.menu.renomear`
    pub const MENU_RENOMEAR: &str = "Renomear";
    /// `hier.menu.excluir`
    pub const MENU_EXCLUIR: &str = "Excluir";
    /// `hier.menu.virar_molde`
    pub const MENU_VIRAR_MOLDE: &str = "Transformar em molde";
    /// `hier.menu.desfazer_molde`
    pub const MENU_DESFAZER_MOLDE: &str = "Usar como objeto normal";
    /// `hier.menu.ocultar`
    pub const MENU_OCULTAR: &str = "Ocultar no editor";
    /// `hier.menu.copiar_nome`
    pub const MENU_COPIAR_NOME: &str = "Copiar nome";
    /// `hier.menu.adicionar_filho`
    pub const MENU_ADICIONAR_FILHO: &str = "Adicionar dentro";
    /// `hier.soltar_raiz`
    pub const SOLTAR_RAIZ: &str = "Solte aqui para tirar do grupo";
    /// `hier.scripts`
    pub const SCRIPTS: &str = "Scripts";
}

pub mod ia {
    /// `ia.titulo`
    pub const TITULO: &str = "IA";
    /// `ia.conectar.titulo`
    pub const CONECTAR_TITULO: &str = "Conecte sua IA";
    /// `ia.conectar.texto`
    pub const CONECTAR_TEXTO: &str = "Copie o comando, cole no terminal e depois peça o que quiser. O que a IA mudar aparece aqui na hora, e ⌘Z desfaz.";
    /// `ia.conectar.passo1`
    pub const CONECTAR_PASSO1: &str = "1. Escolha a sua IA";
    /// `ia.conectar.passo2`
    pub const CONECTAR_PASSO2: &str = "2. Copie o comando";
    /// `ia.conectar.passo3`
    pub const CONECTAR_PASSO3: &str = "3. Cole no terminal e aperte Enter";
    /// `ia.conectar.passo4`
    pub const CONECTAR_PASSO4: &str = "4. Peça algo para a IA. Este painel muda sozinho quando ela se conectar.";
    /// `ia.claude_code`
    pub const CLAUDE_CODE: &str = "Claude Code";
    /// `ia.codex`
    pub const CODEX: &str = "Codex";
    /// `ia.copiar_comando`
    pub const COPIAR_COMANDO: &str = "Copiar comando";
    /// `ia.aguardando`
    pub const AGUARDANDO: &str = "Esperando a primeira mensagem da IA…";
    /// `ia.conectada`
    pub const CONECTADA: &str = "Conectada. Última atividade {quando}.";
    /// `ia.linha_do_tempo`
    pub const LINHA_DO_TEMPO: &str = "O que a IA mudou";
    /// `ia.linha_do_tempo.vazia`
    pub const LINHA_DO_TEMPO_VAZIA: &str = "Nada ainda. Peça algo para a IA e acompanhe aqui.";
    /// `ia.mudanca.criou`
    pub const MUDANCA_CRIOU: &str = "criou {nomes}";
    /// `ia.mudanca.mudou`
    pub const MUDANCA_MUDOU: &str = "mudou {nomes}";
    /// `ia.mudanca.removeu_um`
    pub const MUDANCA_REMOVEU_UM: &str = "removeu 1 objeto";
    /// `ia.mudanca.removeu_varios`
    pub const MUDANCA_REMOVEU_VARIOS: &str = "removeu {n} objetos";
    /// `ia.mudanca.e_mais`
    pub const MUDANCA_E_MAIS: &str = "{lista} e mais {n}";
    /// `ia.mudanca.configuracoes`
    pub const MUDANCA_CONFIGURACOES: &str = "mudou as configurações da cena";
    /// `ia.mudanca.arquivo_criado`
    pub const MUDANCA_ARQUIVO_CRIADO: &str = "criou {arquivo}";
    /// `ia.mudanca.arquivo_mudou`
    pub const MUDANCA_ARQUIVO_MUDOU: &str = "mudou {arquivo}";
    /// `ia.ver`
    pub const VER: &str = "Ver";
    /// `ia.desfazer`
    pub const DESFAZER: &str = "Desfazer";
    /// `ia.desfazer.pergunta_um`
    pub const DESFAZER_PERGUNTA_UM: &str = "Desfazer esta mudança e a que veio depois?";
    /// `ia.desfazer.pergunta_varios`
    pub const DESFAZER_PERGUNTA_VARIOS: &str = "Desfazer esta mudança e as {n} que vieram depois?";
    /// `ia.desfazer.feito_um`
    pub const DESFAZER_FEITO_UM: &str = "Mudança da IA desfeita";
    /// `ia.desfazer.feito_varios`
    pub const DESFAZER_FEITO_VARIOS: &str = "{n} mudanças da IA desfeitas";
    /// `ia.desfazer.parcial_um`
    pub const DESFAZER_PARCIAL_UM: &str = "1 mudança desfeita. O resto parou porque {erro}";
    /// `ia.desfazer.parcial_varios`
    pub const DESFAZER_PARCIAL_VARIOS: &str = "{n} mudanças desfeitas. O resto parou porque {erro}";
    /// `ia.desfazer.falhou`
    pub const DESFAZER_FALHOU: &str = "Não deu para desfazer: {erro}";
    /// `ia.sugestoes.titulo`
    pub const SUGESTOES_TITULO: &str = "Ideias para pedir";
    /// `ia.sugestoes.1`
    pub const SUGESTOES_1: &str = "Crie uma fase com 10 moedas e um personagem que pula.";
    /// `ia.sugestoes.2`
    pub const SUGESTOES_2: &str = "Adicione um placar no topo e uma tela de vitória.";
    /// `ia.sugestoes.3`
    pub const SUGESTOES_3: &str = "Deixe o jogo mais bonito: cores, luz e partículas ao pegar moeda.";
    /// `ia.sugestoes.4`
    pub const SUGESTOES_4: &str = "Jogue a fase com um bot e me diga se dá para vencer.";
    /// `ia.pedir_para_ia`
    pub const PEDIR_PARA_IA: &str = "Pedir para a IA";
}

pub mod idiomas {
    /// `idiomas.titulo`
    pub const TITULO: &str = "Idiomas";
    /// `idiomas.adicionar`
    pub const ADICIONAR: &str = "Adicionar idioma";
    /// `idiomas.faltam_um`
    pub const FALTAM_UM: &str = "Falta 1 texto em {idioma}";
    /// `idiomas.faltam_varios`
    pub const FALTAM_VARIOS: &str = "Faltam {n} textos em {idioma}";
    /// `idiomas.completo`
    pub const COMPLETO: &str = "{idioma} completo";
    /// `idiomas.pedir_ia`
    pub const PEDIR_IA: &str = "Pedir para a IA traduzir";
}

pub mod importar {
    /// `importar.solte`
    pub const SOLTE: &str = "Solte para trazer para o projeto";
    /// `importar.trazendo`
    pub const TRAZENDO: &str = "Trazendo {n} de {total}…";
    /// `importar.convertendo`
    pub const CONVERTENDO: &str = "Convertendo {arquivo} para .glb…";
    /// `importar.pronto`
    pub const PRONTO: &str = "{arquivo} entrou em {pasta}.";
    /// `importar.pronto_varios`
    pub const PRONTO_VARIOS: &str = "{n} arquivos entraram no projeto.";
    /// `importar.na_cena`
    pub const NA_CENA: &str = "{arquivo} entrou na cena.";
    /// `importar.nao_suportado`
    pub const NAO_SUPORTADO: &str = "O Forja ainda não lê .{ext} ({arquivo}). Modelos: .glb, .gltf, .fbx, .obj, .stl. Imagens: .png, .jpg. Sons: .ogg, .wav.";
    /// `importar.em_breve`
    pub const EM_BREVE: &str = "A conversão de .{ext} chega em breve ({arquivo}). Por enquanto, exporte como .glb.";
    /// `importar.erro`
    pub const ERRO: &str = "Não deu para trazer {arquivo}: {erro}";
    /// `importar.juntar`
    pub const JUNTAR: &str = "Juntar como animações deste personagem?";
    /// `importar.juntar_dica`
    pub const JUNTAR_DICA: &str = "{personagem} recebe {n} animações ({nomes}). Cada uma fica com o nome do arquivo.";
    /// `importar.juntar_sim`
    pub const JUNTAR_SIM: &str = "Juntar";
    /// `importar.juntar_nao`
    pub const JUNTAR_NAO: &str = "Trazer separados";
}

pub mod inicio {
    /// `inicio.novo.titulo`
    pub const NOVO_TITULO: &str = "Novo jogo";
    /// `inicio.novo.nome_placeholder`
    pub const NOVO_NOME_PLACEHOLDER: &str = "Nome do jogo";
    /// `inicio.novo.nome_invalido`
    pub const NOVO_NOME_INVALIDO: &str = "Use pelo menos uma letra no nome.";
    /// `inicio.novo.previa`
    pub const NOVO_PREVIA: &str = "Pasta: {pasta} · Pacote: {id}";
    /// `inicio.novo.modelo`
    pub const NOVO_MODELO: &str = "Modelo";
    /// `inicio.novo.modelo.branco3d`
    pub const NOVO_MODELO_BRANCO3D: &str = "Em branco 3D";
    /// `inicio.criar`
    pub const CRIAR: &str = "Criar jogo…";
    /// `inicio.criar.dialogo`
    pub const CRIAR_DIALOGO: &str = "Onde salvar o jogo";
    /// `inicio.abrir`
    pub const ABRIR: &str = "Abrir projeto…";
    /// `inicio.abrir.dialogo`
    pub const ABRIR_DIALOGO: &str = "Abrir projeto Forja";
    /// `inicio.abrir_existente`
    pub const ABRIR_EXISTENTE: &str = "Abrir este projeto";
    /// `inicio.recentes`
    pub const RECENTES: &str = "Recentes";
    /// `inicio.recente.aberto_em`
    pub const RECENTE_ABERTO_EM: &str = "Aberto {quando}";
    /// `inicio.recente.sumiu`
    pub const RECENTE_SUMIU: &str = "Pasta não encontrada";
    /// `inicio.recente.remover`
    pub const RECENTE_REMOVER: &str = "Remover da lista";
    /// `inicio.vazio.titulo`
    pub const VAZIO_TITULO: &str = "Comece seu primeiro jogo";
    /// `inicio.cartao.novo.titulo`
    pub const CARTAO_NOVO_TITULO: &str = "Novo jogo";
    /// `inicio.cartao.novo.texto`
    pub const CARTAO_NOVO_TEXTO: &str = "Comece um jogo do zero.";
    /// `inicio.cartao.abrir.titulo`
    pub const CARTAO_ABRIR_TITULO: &str = "Abrir projeto";
    /// `inicio.cartao.abrir.texto`
    pub const CARTAO_ABRIR_TEXTO: &str = "Continue um jogo que está no computador.";
    /// `inicio.cartao.ia.titulo`
    pub const CARTAO_IA_TITULO: &str = "Conectar IA";
    /// `inicio.cartao.ia.texto`
    pub const CARTAO_IA_TEXTO: &str = "Ligue o Claude Code ou o Codex ao Forja.";
    /// `inicio.vazio.texto`
    pub const VAZIO_TEXTO: &str = "Crie um jogo em branco e peça para a sua IA montar a primeira fase.";
}

pub mod insp {
    /// `insp.titulo`
    pub const TITULO: &str = "Inspetor";
    /// `insp.pare_para_editar`
    pub const PARE_PARA_EDITAR: &str = "Pare o jogo para editar";
    /// `insp.secao.transformacao`
    pub const SECAO_TRANSFORMACAO: &str = "Transformação";
    /// `insp.cena.titulo`
    pub const CENA_TITULO: &str = "Cena";
    /// `insp.cena.dica`
    pub const CENA_DICA: &str = "Selecione um objeto para ver os detalhes dele.";
    /// `insp.nome`
    pub const NOME: &str = "Nome";
    /// `insp.nome.dica`
    pub const NOME_DICA: &str = "Os scripts usam este nome para achar o objeto.";
    /// `insp.molde`
    pub const MOLDE: &str = "Molde";
    /// `insp.molde.dica`
    pub const MOLDE_DICA: &str = "Não aparece no jogo. Scripts criam cópias com create(\"{nome}\", x, y, z).";
    /// `insp.posicao`
    pub const POSICAO: &str = "Posição";
    /// `insp.rotacao`
    pub const ROTACAO: &str = "Rotação";
    /// `insp.escala`
    pub const ESCALA: &str = "Escala";
    /// `insp.etiquetas`
    pub const ETIQUETAS: &str = "Etiquetas";
    /// `insp.etiquetas.placeholder`
    pub const ETIQUETAS_PLACEHOLDER: &str = "moeda, inimigo";
    /// `insp.etiquetas.dica`
    pub const ETIQUETAS_DICA: &str = "Separe por vírgula. Os scripts acham grupos com find_tag.";
    /// `insp.add_componente`
    pub const ADD_COMPONENTE: &str = "Adicionar componente";
    /// `insp.add_componente.buscar`
    pub const ADD_COMPONENTE_BUSCAR: &str = "Buscar componente";
    /// `insp.componente.remover`
    pub const COMPONENTE_REMOVER: &str = "Remover componente";
    /// `insp.componente.restaurar`
    pub const COMPONENTE_RESTAURAR: &str = "Restaurar padrão";
    /// `insp.componente.copiar`
    pub const COMPONENTE_COPIAR: &str = "Copiar valores";
    /// `insp.componente.colar`
    pub const COMPONENTE_COLAR: &str = "Colar valores";
    /// `insp.nenhum_arquivo`
    pub const NENHUM_ARQUIVO: &str = "Nenhum arquivo deste tipo no projeto";
    /// `insp.nenhum_objeto`
    pub const NENHUM_OBJETO: &str = "Nenhum objeto";
    /// `insp.buscar_arquivo`
    pub const BUSCAR_ARQUIVO: &str = "Buscar arquivo";
    /// `insp.sem_resultado`
    pub const SEM_RESULTADO: &str = "Nada com esse nome";
    /// `insp.rodas_dica`
    pub const RODAS_DICA: &str = "Coloque as rodas dentro do carro na Hierarquia";
    /// `insp.importar`
    pub const IMPORTAR: &str = "Importar arquivo…";
    /// `insp.param.titulo`
    pub const PARAM_TITULO: &str = "Parâmetros";
    /// `insp.param.novo`
    pub const PARAM_NOVO: &str = "Nome do parâmetro";
    /// `insp.param.add_numero`
    pub const PARAM_ADD_NUMERO: &str = "Adicionar número";
    /// `insp.param.add_texto`
    pub const PARAM_ADD_TEXTO: &str = "Adicionar texto";
    /// `insp.param.add_sim_nao`
    pub const PARAM_ADD_SIM_NAO: &str = "Adicionar sim/não";
    /// `insp.param.remover`
    pub const PARAM_REMOVER: &str = "Remover parâmetro";
    /// `insp.param.lista_so_ia`
    pub const PARAM_LISTA_SO_IA: &str = "Listas só podem ser editadas pela IA ou no arquivo.";
    /// `insp.renomear_nos_scripts`
    pub const RENOMEAR_NOS_SCRIPTS: &str = "Atualizar nos scripts";
    /// `insp.texto_chave.dica`
    pub const TEXTO_CHAVE_DICA: &str = "Comece com @ para usar uma chave de tradução, como @loja.comprar.";
    /// `insp.texto_chave.mostrando`
    pub const TEXTO_CHAVE_MOSTRANDO: &str = "Mostrando em {idioma}: {texto}";
    /// `insp.dica_sol`
    pub const DICA_SOL: &str = "Arraste o sol na cena para mudar de onde vem a luz.";
    /// `insp.dica_sol_hora`
    pub const DICA_SOL_HORA: &str = "A Hora do dia decide de onde vem a luz. Para arrastar o sol, desligue a Hora do dia.";
    /// `insp.estilo.mudado`
    pub const ESTILO_MUDADO: &str = "Do meu jeito";
    /// `insp.estilo.aplicar`
    pub const ESTILO_APLICAR: &str = "Aplicar estilo";
    /// `insp.estilo.dica`
    pub const ESTILO_DICA: &str = "Troca vários campos de uma vez. Dá para desfazer.";
    /// `insp.avancado`
    pub const AVANCADO: &str = "Avançado";
    /// `insp.previa_objeto`
    pub const PREVIA_OBJETO: &str = "Prévia";
    /// `insp.previa_objeto.dica`
    pub const PREVIA_OBJETO_DICA: &str = "Mostra só estas partículas se mexendo na cena, sem apertar Jogar. Desligue para o editor ficar leve.";
    /// `insp.custo`
    pub const CUSTO: &str = "Custo: {ms} ms por quadro";
    /// `insp.custo.alto`
    pub const CUSTO_ALTO: &str = "Pesado para o celular. Use Qualidade baixa ou diminua a quantidade.";
}

pub mod jogo {
    /// `jogo.aparelho`
    pub const APARELHO: &str = "Aparelho";
    /// `jogo.girar`
    pub const GIRAR: &str = "Girar a tela";
    /// `jogo.jogar_aqui`
    pub const JOGAR_AQUI: &str = "Jogar aqui";
    /// `jogo.mostrar_fps`
    pub const MOSTRAR_FPS: &str = "Mostrar FPS e objetos";
    /// `jogo.fps_completo_um`
    pub const FPS_COMPLETO_UM: &str = "{fps} fps · {ms} ms · 1 objeto";
    /// `jogo.fps_completo_varios`
    pub const FPS_COMPLETO_VARIOS: &str = "{fps} fps · {ms} ms · {n} objetos";
    /// `jogo.fps_curto`
    pub const FPS_CURTO: &str = "{fps} fps";
    /// `jogo.montar.dica`
    pub const MONTAR_DICA: &str = "Arraste para mover. Puxe o canto para mudar o tamanho.";
    /// `jogo.montar.encaixe`
    pub const MONTAR_ENCAIXE: &str = "Preso em: {canto}";
    /// `jogo.idioma`
    pub const IDIOMA: &str = "Idioma";
    /// `jogo.idioma.dica`
    pub const IDIOMA_DICA: &str = "Mostra o jogo neste idioma, sem mudar o projeto.";
}

pub mod opcao {
    /// `opcao.box`
    pub const BOX: &str = "Caixa";
    /// `opcao.sphere`
    pub const SPHERE: &str = "Esfera";
    /// `opcao.capsule`
    pub const CAPSULE: &str = "Cápsula";
    /// `opcao.cylinder`
    pub const CYLINDER: &str = "Cilindro";
    /// `opcao.cone`
    pub const CONE: &str = "Cone";
    /// `opcao.plane`
    pub const PLANE: &str = "Plano";
    /// `opcao.torus`
    pub const TORUS: &str = "Anel";
    /// `opcao.fixed`
    pub const FIXED: &str = "Colado";
    /// `opcao.hinge`
    pub const HINGE: &str = "Dobradiça";
    /// `opcao.slider`
    pub const SLIDER: &str = "Trilho";
    /// `opcao.rope`
    pub const ROPE: &str = "Corda";
    /// `opcao.spring`
    pub const SPRING: &str = "Mola";
    /// `opcao.hull`
    pub const HULL: &str = "Contorno simples";
    /// `opcao.exact`
    pub const EXACT: &str = "Cada detalhe";
    /// `opcao.directional`
    pub const DIRECTIONAL: &str = "Sol";
    /// `opcao.point`
    pub const POINT: &str = "Lâmpada";
    /// `opcao.spot`
    pub const SPOT: &str = "Holofote";
    /// `opcao.dynamic`
    pub const DYNAMIC: &str = "Cai e colide";
    /// `opcao.static`
    pub const STATIC: &str = "Parado";
    /// `opcao.kinematic`
    pub const KINEMATIC: &str = "Movido por script";
    /// `opcao.top_left`
    pub const TOP_LEFT: &str = "Cima, esquerda";
    /// `opcao.top`
    pub const TOP: &str = "Cima";
    /// `opcao.top_right`
    pub const TOP_RIGHT: &str = "Cima, direita";
    /// `opcao.left`
    pub const LEFT: &str = "Esquerda";
    /// `opcao.center`
    pub const CENTER: &str = "Centro";
    /// `opcao.right`
    pub const RIGHT: &str = "Direita";
    /// `opcao.bottom_left`
    pub const BOTTOM_LEFT: &str = "Baixo, esquerda";
    /// `opcao.bottom`
    pub const BOTTOM: &str = "Baixo";
    /// `opcao.bottom_right`
    pub const BOTTOM_RIGHT: &str = "Baixo, direita";
    /// `opcao.portrait`
    pub const PORTRAIT: &str = "Em pé";
    /// `opcao.do_objeto`
    pub const DO_OBJETO: &str = "Do objeto";
    /// `opcao.landscape`
    pub const LANDSCAPE: &str = "Deitado";
    /// `opcao.iphone`
    pub const IPHONE: &str = "iPhone";
    /// `opcao.ipad`
    pub const IPAD: &str = "iPad";
    /// `opcao.teclado_texto`
    pub const TECLADO_TEXTO: &str = "Letras";
    /// `opcao.teclado_numero`
    pub const TECLADO_NUMERO: &str = "Números";
    /// `opcao.vibra_leve`
    pub const VIBRA_LEVE: &str = "Leve";
    /// `opcao.vibra_media`
    pub const VIBRA_MEDIA: &str = "Média";
    /// `opcao.vibra_forte`
    pub const VIBRA_FORTE: &str = "Forte";
    /// `opcao.idioma_pt`
    pub const IDIOMA_PT: &str = "Português";
    /// `opcao.idioma_en`
    pub const IDIOMA_EN: &str = "Inglês";
    /// `opcao.idioma_es`
    pub const IDIOMA_ES: &str = "Espanhol";
    /// `opcao.gradient`
    pub const GRADIENT: &str = "Degradê";
    /// `opcao.atmosphere`
    pub const ATMOSPHERE: &str = "Atmosfera";
    /// `opcao.none`
    pub const NONE: &str = "Desligado";
    /// `opcao.torch`
    pub const TORCH: &str = "Tocha";
    /// `opcao.pulse`
    pub const PULSE: &str = "Pulsar";
    /// `opcao.broken`
    pub const BROKEN: &str = "Falhando";
    /// `opcao.siren`
    pub const SIREN: &str = "Giroflex";
    /// `opcao.dia`
    pub const DIA: &str = "Dia";
    /// `opcao.fim_de_tarde`
    pub const FIM_DE_TARDE: &str = "Fim de tarde";
    /// `opcao.por_do_sol`
    pub const POR_DO_SOL: &str = "Pôr do sol";
    /// `opcao.noite`
    pub const NOITE: &str = "Noite";
    /// `opcao.retro`
    pub const RETRO: &str = "Retrô";
    /// `opcao.proprio`
    pub const PROPRIO: &str = "Neutro";
    /// `opcao.neutral`
    pub const NEUTRAL: &str = "Fiel";
    /// `opcao.aces`
    pub const ACES: &str = "Cinema";
    /// `opcao.agx`
    pub const AGX: &str = "Realista";
    /// `opcao.film`
    pub const FILM: &str = "Moderno";
    /// `opcao.blender`
    pub const BLENDER: &str = "Filme";
    /// `opcao.reinhard`
    pub const REINHARD: &str = "Antigo";
    /// `opcao.low`
    pub const LOW: &str = "Baixa";
    /// `opcao.medium`
    pub const MEDIUM: &str = "Média";
    /// `opcao.high`
    pub const HIGH: &str = "Alta";
    /// `opcao.position`
    pub const POSITION: &str = "Posição";
    /// `opcao.rotation`
    pub const ROTATION: &str = "Giro";
    /// `opcao.scale`
    pub const SCALE: &str = "Tamanho";
    /// `opcao.color`
    pub const COLOR: &str = "Cor";
    /// `opcao.intensity`
    pub const INTENSITY: &str = "Força da luz";
    /// `opcao.alpha_trilha`
    pub const ALPHA_TRILHA: &str = "Transparência";
    /// `opcao.linear`
    pub const LINEAR: &str = "Constante";
    /// `opcao.smooth`
    pub const SMOOTH: &str = "Suave";
    /// `opcao.in`
    pub const IN: &str = "Sai devagar";
    /// `opcao.out`
    pub const OUT: &str = "Freia no fim";
    /// `opcao.in_out`
    pub const IN_OUT: &str = "Devagar nas pontas";
    /// `opcao.cubic_in`
    pub const CUBIC_IN: &str = "Sai bem devagar";
    /// `opcao.cubic_out`
    pub const CUBIC_OUT: &str = "Freia bem no fim";
    /// `opcao.cubic_in_out`
    pub const CUBIC_IN_OUT: &str = "Bem suave";
    /// `opcao.back_in`
    pub const BACK_IN: &str = "Recua e vai";
    /// `opcao.back`
    pub const BACK: &str = "Passa e volta";
    /// `opcao.back_in_out`
    pub const BACK_IN_OUT: &str = "Recua e passa";
    /// `opcao.elastic_in`
    pub const ELASTIC_IN: &str = "Estica e vai";
    /// `opcao.elastic`
    pub const ELASTIC: &str = "Elástico";
    /// `opcao.bounce_in`
    pub const BOUNCE_IN: &str = "Quica e vai";
    /// `opcao.bounce`
    pub const BOUNCE: &str = "Quicando";
    /// `opcao.fire`
    pub const FIRE: &str = "Fogo";
    /// `opcao.smoke`
    pub const SMOKE: &str = "Fumaça";
    /// `opcao.sparks`
    pub const SPARKS: &str = "Faíscas";
    /// `opcao.dust`
    pub const DUST: &str = "Poeira";
    /// `opcao.rain`
    pub const RAIN: &str = "Chuva";
    /// `opcao.explosion`
    pub const EXPLOSION: &str = "Explosão";
    /// `opcao.water`
    pub const WATER: &str = "Água";
    /// `opcao.tire_smoke`
    pub const TIRE_SMOKE: &str = "Fumaça de pneu";
    /// `opcao.impact`
    pub const IMPACT: &str = "Impacto";
    /// `opcao.muzzle_flash`
    pub const MUZZLE_FLASH: &str = "Clarão de tiro";
    /// `opcao.sparkle`
    pub const SPARKLE: &str = "Brilho";
    /// `opcao.magic`
    pub const MAGIC: &str = "Magia";
    /// `opcao.heal`
    pub const HEAL: &str = "Cura";
    /// `opcao.snow`
    pub const SNOW: &str = "Neve";
    /// `opcao.leaves`
    pub const LEAVES: &str = "Folhas";
    /// `opcao.fireflies`
    pub const FIREFLIES: &str = "Vaga-lumes";
    /// `opcao.mist`
    pub const MIST: &str = "Névoa";
    /// `opcao.exhaust`
    pub const EXHAUST: &str = "Escapamento";
    /// `opcao.ring`
    pub const RING: &str = "Anel";
    /// `opcao.soft`
    pub const SOFT: &str = "Ponto macio";
    /// `opcao.add`
    pub const ADD: &str = "Somar luz";
    /// `opcao.alpha`
    pub const ALPHA: &str = "Transparente";
    /// `opcao.point_forma`
    pub const POINT_FORMA: &str = "Ponto";
}

pub mod paleta {
    /// `paleta.placeholder`
    pub const PLACEHOLDER: &str = "Buscar comando, objeto, arquivo ou cena";
    /// `paleta.dica`
    pub const DICA: &str = "> comandos   @ objetos   # arquivos";
    /// `paleta.vazio`
    pub const VAZIO: &str = "Nada encontrado para \"{busca}\"";
    /// `paleta.grupo.recentes`
    pub const GRUPO_RECENTES: &str = "Recentes";
    /// `paleta.grupo.comandos`
    pub const GRUPO_COMANDOS: &str = "Comandos";
    /// `paleta.grupo.objetos`
    pub const GRUPO_OBJETOS: &str = "Objetos";
    /// `paleta.grupo.arquivos`
    pub const GRUPO_ARQUIVOS: &str = "Arquivos";
    /// `paleta.grupo.cenas`
    pub const GRUPO_CENAS: &str = "Cenas";
    /// `paleta.indisponivel.sem_selecao`
    pub const INDISPONIVEL_SEM_SELECAO: &str = "Selecione um objeto primeiro";
    /// `paleta.indisponivel.jogando`
    pub const INDISPONIVEL_JOGANDO: &str = "Pare o jogo primeiro";
}

pub mod pincel {
    /// `pincel.titulo`
    pub const TITULO: &str = "Blocos";
    /// `pincel.pintar`
    pub const PINTAR: &str = "Pintar";
    /// `pincel.apagar`
    pub const APAGAR: &str = "Apagar";
    /// `pincel.preencher`
    pub const PREENCHER: &str = "Preencher";
    /// `pincel.dica`
    pub const DICA: &str = "Escolha um bloco e arraste na cena para pintar. Botão direito apaga.";
    /// `pincel.sem_tileset`
    pub const SEM_TILESET: &str = "Escolha a imagem dos blocos no Inspetor para começar a pintar.";
}

pub mod prefs {
    /// `prefs.titulo`
    pub const TITULO: &str = "Preferências";
    /// `prefs.buscar`
    pub const BUSCAR: &str = "Buscar preferência";
    /// `prefs.geral`
    pub const GERAL: &str = "Geral";
    /// `prefs.abrir_ultimo`
    pub const ABRIR_ULTIMO: &str = "Abrir o último projeto ao iniciar";
    /// `prefs.idioma`
    pub const IDIOMA: &str = "Idioma do editor";
    /// `prefs.idioma.dica`
    pub const IDIOMA_DICA: &str = "Muda na hora. Texto que ainda não tem tradução aparece em português.";
    /// `prefs.idioma.pt`
    pub const IDIOMA_PT: &str = "Português";
    /// `prefs.idioma.en`
    pub const IDIOMA_EN: &str = "English";
    /// `prefs.aparencia`
    pub const APARENCIA: &str = "Aparência";
    /// `prefs.tamanho_interface`
    pub const TAMANHO_INTERFACE: &str = "Tamanho da interface";
    /// `prefs.reduzir_movimento`
    pub const REDUZIR_MOVIMENTO: &str = "Reduzir movimento";
    /// `prefs.codigo`
    pub const CODIGO: &str = "Editor de código";
    /// `prefs.fonte_codigo`
    pub const FONTE_CODIGO: &str = "Tamanho da fonte do código";
    /// `prefs.salvar_ao_trocar`
    pub const SALVAR_AO_TROCAR: &str = "Salvar ao trocar de aba";
    /// `prefs.cena`
    pub const CENA: &str = "Cena";
    /// `prefs.velocidade_camera`
    pub const VELOCIDADE_CAMERA: &str = "Velocidade da câmera";
    /// `prefs.velocidade.lenta`
    pub const VELOCIDADE_LENTA: &str = "Lenta";
    /// `prefs.velocidade.media`
    pub const VELOCIDADE_MEDIA: &str = "Média";
    /// `prefs.velocidade.rapida`
    pub const VELOCIDADE_RAPIDA: &str = "Rápida";
    /// `prefs.atalhos`
    pub const ATALHOS: &str = "Atalhos";
    /// `prefs.restaurar`
    pub const RESTAURAR: &str = "Restaurar padrões";
}

pub mod problema {
    /// `problema.duplicate_id`
    pub const DUPLICATE_ID: &str = "Há dois objetos com o nome \"{objeto}\".";
    /// `problema.missing_parent`
    pub const MISSING_PARENT: &str = "\"{objeto}\" está dentro de um objeto que não existe mais.";
    /// `problema.parent_cycle`
    pub const PARENT_CYCLE: &str = "\"{objeto}\" está dentro dele mesmo.";
    /// `problema.bad_path`
    pub const BAD_PATH: &str = "O arquivo de \"{objeto}\" está fora da pasta do jogo.";
    /// `problema.missing_file`
    pub const MISSING_FILE: &str = "\"{objeto}\" usa um arquivo que não existe.";
    /// `problema.script_syntax`
    pub const SCRIPT_SYNTAX: &str = "O script de \"{objeto}\" tem um erro.";
    /// `problema.bad_color`
    pub const BAD_COLOR: &str = "Cor inválida em \"{objeto}\".";
    /// `problema.bad_scale`
    pub const BAD_SCALE: &str = "A escala de \"{objeto}\" precisa ser maior que zero.";
    /// `problema.bad_size`
    pub const BAD_SIZE: &str = "O tamanho de \"{objeto}\" precisa ser maior que zero.";
    /// `problema.collider_without_shape`
    pub const COLLIDER_WITHOUT_SHAPE: &str = "A colisão de \"{objeto}\" não tem forma.";
    /// `problema.bad_mass`
    pub const BAD_MASS: &str = "A massa de \"{objeto}\" precisa ser maior que zero.";
    /// `problema.body_without_collider`
    pub const BODY_WITHOUT_COLLIDER: &str = "\"{objeto}\" tem corpo físico sem colisão e vai atravessar tudo.";
    /// `problema.nested_body`
    pub const NESTED_BODY: &str = "\"{objeto}\" cai e colide, mas está dentro de outro objeto.";
    /// `problema.missing_target`
    pub const MISSING_TARGET: &str = "{objeto} segue ou olha para um objeto que não existe.";
    /// `problema.no_camera`
    pub const NO_CAMERA: &str = "A cena não tem câmera.";
    /// `problema.many_cameras`
    pub const MANY_CAMERAS: &str = "Há mais de uma câmera; só a primeira aparece.";
    /// `problema.no_light`
    pub const NO_LIGHT: &str = "A cena não tem luz e vai ficar escura.";
    /// `problema.mobile_shadows`
    pub const MOBILE_SHADOWS: &str = "{n} luzes com sombra deixam o jogo lento no celular.";
    /// `problema.joint_body`
    pub const JOINT_BODY: &str = "\"{objeto}\" tem junta, mas não tem corpo físico.";
    /// `problema.joint_self`
    pub const JOINT_SELF: &str = "A junta de \"{objeto}\" está presa nele mesmo.";
    /// `problema.missing_joint_target`
    pub const MISSING_JOINT_TARGET: &str = "A junta de \"{objeto}\" está presa num objeto que não existe.";
    /// `problema.joint_target_body`
    pub const JOINT_TARGET_BODY: &str = "A junta de \"{objeto}\" está presa num objeto sem corpo físico.";
    /// `problema.joint_static`
    pub const JOINT_STATIC: &str = "Nenhum dos dois lados da junta de \"{objeto}\" se mexe.";
    /// `problema.joint_axis`
    pub const JOINT_AXIS: &str = "O eixo da junta de \"{objeto}\" está zerado.";
    /// `problema.joint_limits`
    pub const JOINT_LIMITS: &str = "Na junta de \"{objeto}\", o limite mínimo é maior que o máximo.";
    /// `problema.joint_value`
    pub const JOINT_VALUE: &str = "Há um valor inválido na junta de \"{objeto}\".";
    /// `problema.vehicle_body`
    pub const VEHICLE_BODY: &str = "O carro \"{objeto}\" precisa de corpo físico e colisão.";
    /// `problema.vehicle_wheels`
    pub const VEHICLE_WHEELS: &str = "O carro \"{objeto}\" tem menos de 2 rodas.";
    /// `problema.vehicle_no_drive`
    pub const VEHICLE_NO_DRIVE: &str = "Nenhuma roda do carro \"{objeto}\" recebe o motor.";
    /// `problema.vehicle_value`
    pub const VEHICLE_VALUE: &str = "Há um valor inválido no carro \"{objeto}\".";
    /// `problema.missing_wheel`
    pub const MISSING_WHEEL: &str = "Uma das rodas do carro \"{objeto}\" não existe.";
    /// `problema.wheel_parent`
    pub const WHEEL_PARENT: &str = "Uma das rodas não está dentro do carro \"{objeto}\".";
    /// `problema.fit_without_model`
    pub const FIT_WITHOUT_MODEL: &str = "\"{objeto}\" está com Usar o modelo ligado, mas não tem Modelo 3D.";
    /// `problema.exact_dynamic`
    pub const EXACT_DYNAMIC: &str = "A colisão \"Cada detalhe\" não funciona em \"{objeto}\", que cai e colide.";
    /// `problema.trail_value`
    pub const TRAIL_VALUE: &str = "Há um valor inválido no rastro de \"{objeto}\".";
    /// `problema.wheel_collider`
    pub const WHEEL_COLLIDER: &str = "A roda \"{objeto}\" tem colisão e atrapalha a suspensão.";
    /// `problema.desconhecido`
    pub const DESCONHECIDO: &str = "{mensagem original}";
    /// `problema.heightmap_missing`
    pub const HEIGHTMAP_MISSING: &str = "{objeto} é um terreno sem a imagem de relevo.";
    /// `problema.nav_no_ground`
    pub const NAV_NO_GROUND: &str = "{objeto} acha caminho, mas não há chão parado com Colisão para andar.";
    /// `problema.lod_without_model`
    pub const LOD_WITHOUT_MODEL: &str = "{objeto} tem Versões leves sem Modelo 3D.";
    /// `problema.unknown_animation`
    pub const UNKNOWN_ANIMATION: &str = "{objeto} pede uma animação que não existe.";
    /// `problema.tilemap_value`
    pub const TILEMAP_VALUE: &str = "{objeto} tem um valor inválido no Mapa de blocos.";
    /// `problema.tilemap_letter`
    pub const TILEMAP_LETTER: &str = "O mapa de {objeto} usa blocos que a imagem não tem.";
    /// `problema.tilemap_size`
    pub const TILEMAP_SIZE: &str = "O mapa de {objeto} é grande demais.";
    /// `problema.tilemap_alone`
    pub const TILEMAP_ALONE: &str = "{objeto} tem Mapa de blocos junto com Forma 3D, Imagem 2D ou Modelo 3D.";
    /// `problema.tilemap_collider`
    pub const TILEMAP_COLLIDER: &str = "{objeto} já tem colisão no Mapa de blocos.";
    /// `problema.nav_value`
    pub const NAV_VALUE: &str = "{objeto} tem um valor inválido em Acha caminho.";
    /// `problema.nav_child`
    pub const NAV_CHILD: &str = "{objeto} acha caminho, mas está dentro de outro objeto e não anda.";
    /// `problema.nav_static`
    pub const NAV_STATIC: &str = "{objeto} acha caminho, mas o Corpo físico está Parado.";
    /// `problema.translation_missing`
    pub const TRANSLATION_MISSING: &str = "Falta o texto de {objeto} em algum idioma.";
    /// `problema.translation_unknown_key`
    pub const TRANSLATION_UNKNOWN_KEY: &str = "{objeto} usa uma chave de tradução que não existe em nenhum idioma.";
    /// `problema.particles_heavy`
    pub const PARTICLES_HEAVY: &str = "{objeto} solta partículas demais para o celular.";
    /// `problema.rail_points`
    pub const RAIL_POINTS: &str = "{objeto} tem um Trilho câmera com menos de 2 pontos.";
    /// `problema.rail_duration`
    pub const RAIL_DURATION: &str = "{objeto} tem um Trilho câmera com Duração zero.";
    /// `problema.rig_without_camera`
    pub const RIG_WITHOUT_CAMERA: &str = "{objeto} tem Câmera cinema, mas não tem Câmera.";
    /// `problema.rig_bounds`
    pub const RIG_BOUNDS: &str = "Os limites da Câmera cinema de {objeto} estão trocados.";
    /// `problema.timeline_value`
    pub const TIMELINE_VALUE: &str = "{objeto} tem um erro na Linha do tempo.";
    /// `problema.visual_no_camera`
    pub const VISUAL_NO_CAMERA: &str = "{objeto} tem Visual, mas não é uma câmera.";
}

pub mod problemas {
    /// `problemas.titulo`
    pub const TITULO: &str = "Problemas";
    /// `problemas.nenhum`
    pub const NENHUM: &str = "Nenhum problema nesta cena";
    /// `problemas.vazio.texto`
    pub const VAZIO_TEXTO: &str = "Tudo certo para jogar e gerar o app.";
    /// `problemas.mostrar`
    pub const MOSTRAR: &str = "Mostrar";
}

pub mod proj {
    /// `proj.titulo`
    pub const TITULO: &str = "Configurações do projeto";
    /// `proj.nome`
    pub const NOME: &str = "Nome do jogo";
    /// `proj.id_pacote`
    pub const ID_PACOTE: &str = "Id do pacote";
    /// `proj.id_pacote.dica`
    pub const ID_PACOTE_DICA: &str = "Identifica o jogo nas lojas. Ex.: com.estudio.jogo";
    /// `proj.versao`
    pub const VERSAO: &str = "Versão";
    /// `proj.orientacao`
    pub const ORIENTACAO: &str = "Orientação da tela";
    /// `proj.cena_inicial`
    pub const CENA_INICIAL: &str = "Cena inicial";
    /// `proj.icone`
    pub const ICONE: &str = "Ícone do app";
    /// `proj.icone.dica`
    pub const ICONE_DICA: &str = "PNG quadrado, 1024 × 1024, sem transparência";
    /// `proj.nav.grupo_projeto`
    pub const NAV_GRUPO_PROJETO: &str = "Projeto";
    /// `proj.nav.grupo_lojas`
    pub const NAV_GRUPO_LOJAS: &str = "Lojas";
    /// `proj.nav.grupo_servicos`
    pub const NAV_GRUPO_SERVICOS: &str = "Serviços";
    /// `proj.nav.geral`
    pub const NAV_GERAL: &str = "Geral";
    /// `proj.nav.android`
    pub const NAV_ANDROID: &str = "Android";
    /// `proj.nav.iphone`
    pub const NAV_IPHONE: &str = "iPhone";
    /// `proj.nav.assinatura`
    pub const NAV_ASSINATURA: &str = "Assinatura";
    /// `proj.nav.firebase`
    pub const NAV_FIREBASE: &str = "Firebase";
    /// `proj.nav.anuncios`
    pub const NAV_ANUNCIOS: &str = "Anúncios";
    /// `proj.nav.compras`
    pub const NAV_COMPRAS: &str = "Compras";
    /// `proj.nav.notificacoes`
    pub const NAV_NOTIFICACOES: &str = "Notificações";
    /// `proj.nav.login`
    pub const NAV_LOGIN: &str = "Login";
    /// `proj.android.versao_minima`
    pub const ANDROID_VERSAO_MINIMA: &str = "Versão mínima do Android";
    /// `proj.android.versao_minima.dica`
    pub const ANDROID_VERSAO_MINIMA_DICA: &str = "Celulares com Android mais antigo não conseguem instalar o jogo. 26 = Android 8.";
    /// `proj.android.tela_ligada`
    pub const ANDROID_TELA_LIGADA: &str = "Manter a tela ligada";
    /// `proj.android.tela_ligada.dica`
    pub const ANDROID_TELA_LIGADA_DICA: &str = "A tela não apaga sozinha enquanto o jogo está aberto.";
    /// `proj.ios.versao_minima`
    pub const IOS_VERSAO_MINIMA: &str = "Versão mínima do iOS";
    /// `proj.ios.versao_minima.dica`
    pub const IOS_VERSAO_MINIMA_DICA: &str = "iPhones com iOS mais antigo não conseguem instalar o jogo.";
    /// `proj.ios.aparelhos`
    pub const IOS_APARELHOS: &str = "Aparelhos";
    /// `proj.ios.esconder_barra`
    pub const IOS_ESCONDER_BARRA: &str = "Esconder a barra de status";
    /// `proj.assinatura`
    pub const ASSINATURA: &str = "Assinatura";
    /// `proj.assinatura.dica`
    pub const ASSINATURA_DICA: &str = "Necessária para gerar o app para as lojas e para aparelhos de verdade.";
    /// `proj.assinatura.android_chave`
    pub const ASSINATURA_ANDROID_CHAVE: &str = "Chave de envio do Android";
    /// `proj.assinatura.android_alias`
    pub const ASSINATURA_ANDROID_ALIAS: &str = "Alias da chave";
    /// `proj.assinatura.android_senha`
    pub const ASSINATURA_ANDROID_SENHA: &str = "Senha da chave";
    /// `proj.assinatura.senha_guardada`
    pub const ASSINATURA_SENHA_GUARDADA: &str = "Senha guardada nas Chaves do macOS";
    /// `proj.assinatura.senha_falta`
    pub const ASSINATURA_SENHA_FALTA: &str = "Nenhuma senha guardada";
    /// `proj.assinatura.android_senha_dica`
    pub const ASSINATURA_ANDROID_SENHA_DICA: &str = "A senha fica guardada nas Chaves do macOS, não no projeto.";
    /// `proj.assinatura.so_neste_mac`
    pub const ASSINATURA_SO_NESTE_MAC: &str = "Os caminhos das chaves ficam só neste Mac. Em outro computador, informe de novo.";
    /// `proj.assinatura.jks_dentro_do_projeto`
    pub const ASSINATURA_JKS_DENTRO_DO_PROJETO: &str = "A chave não pode ficar dentro da pasta do jogo, que vai para o GitHub. Mova o arquivo para fora e escolha de novo.";
    /// `proj.assinatura.apple_time`
    pub const ASSINATURA_APPLE_TIME: &str = "Time da Apple (Team ID)";
    /// `proj.assinatura.apple_envio`
    pub const ASSINATURA_APPLE_ENVIO: &str = "Envio ao TestFlight";
    /// `proj.assinatura.apple_chave`
    pub const ASSINATURA_APPLE_CHAVE: &str = "Chave da API (.p8)";
    /// `proj.assinatura.apple_issuer`
    pub const ASSINATURA_APPLE_ISSUER: &str = "Issuer ID";
    /// `proj.assinatura.apple_key_id`
    pub const ASSINATURA_APPLE_KEY_ID: &str = "Key ID";
    /// `proj.assinatura.fora_do_projeto`
    pub const ASSINATURA_FORA_DO_PROJETO: &str = "Guarde este arquivo fora da pasta do jogo.";
}

pub mod servicos {
    /// `servicos.titulo`
    pub const TITULO: &str = "Serviços";
    /// `servicos.dica`
    pub const DICA: &str = "Firebase, anúncios, compras, notificações e login. Sem configurar, tudo funciona em modo teste.";
    /// `servicos.estado.desligado`
    pub const ESTADO_DESLIGADO: &str = "Desligado";
    /// `servicos.estado.teste`
    pub const ESTADO_TESTE: &str = "Modo teste";
    /// `servicos.estado.pronto`
    pub const ESTADO_PRONTO: &str = "Pronto";
    /// `servicos.estado.falta`
    pub const ESTADO_FALTA: &str = "Falta configurar";
    /// `servicos.ver_guia`
    pub const VER_GUIA: &str = "Ver o passo a passo";
    /// `servicos.firebase`
    pub const FIREBASE: &str = "Firebase";
    /// `servicos.firebase.arquivo_android`
    pub const FIREBASE_ARQUIVO_ANDROID: &str = "Arquivo do Android (google-services.json)";
    /// `servicos.firebase.arquivo_ios`
    pub const FIREBASE_ARQUIVO_IOS: &str = "Arquivo do iPhone (GoogleService-Info.plist)";
    /// `servicos.analytics`
    pub const ANALYTICS: &str = "Analytics";
    /// `servicos.analytics.dica`
    pub const ANALYTICS_DICA: &str = "Mostra no Firebase o que os jogadores fazem: fases, compras e anúncios.";
    /// `servicos.crashlytics`
    pub const CRASHLYTICS: &str = "Relatório de travamentos";
    /// `servicos.crashlytics.dica`
    pub const CRASHLYTICS_DICA: &str = "Avisa quando e onde o jogo trava no celular.";
    /// `servicos.remote`
    pub const REMOTE: &str = "Valores remotos";
    /// `servicos.remote.dica`
    pub const REMOTE_DICA: &str = "Mude valores do jogo pelo Firebase, sem publicar versão nova.";
    /// `servicos.remote.padroes`
    pub const REMOTE_PADROES: &str = "Valores padrão";
    /// `servicos.remote.add`
    pub const REMOTE_ADD: &str = "Adicionar valor";
    /// `servicos.push`
    pub const PUSH: &str = "Notificações";
    /// `servicos.push.local`
    pub const PUSH_LOCAL: &str = "Notificações agendadas pelo jogo";
    /// `servicos.push.remoto`
    pub const PUSH_REMOTO: &str = "Notificações enviadas pelo Firebase";
    /// `servicos.anuncios`
    pub const ANUNCIOS: &str = "Anúncios (AdMob)";
    /// `servicos.anuncios.id_app`
    pub const ANUNCIOS_ID_APP: &str = "Id do app no AdMob";
    /// `servicos.anuncios.banner`
    pub const ANUNCIOS_BANNER: &str = "Banner";
    /// `servicos.anuncios.intersticial`
    pub const ANUNCIOS_INTERSTICIAL: &str = "Tela cheia";
    /// `servicos.anuncios.premiado`
    pub const ANUNCIOS_PREMIADO: &str = "Premiado";
    /// `servicos.anuncios.teste_aviso`
    pub const ANUNCIOS_TESTE_AVISO: &str = "Sem ids, os anúncios usam os anúncios de teste do Google.";
    /// `servicos.consentimento`
    pub const CONSENTIMENTO: &str = "Consentimento de privacidade";
    /// `servicos.consentimento.dica`
    pub const CONSENTIMENTO_DICA: &str = "O jogo pede o consentimento antes do primeiro anúncio, como exigem a Europa e a Apple.";
    /// `servicos.compras`
    pub const COMPRAS: &str = "Compras no app";
    /// `servicos.compras.produto`
    pub const COMPRAS_PRODUTO: &str = "Produto";
    /// `servicos.compras.id`
    pub const COMPRAS_ID: &str = "Id do produto na loja";
    /// `servicos.compras.tipo.consumivel`
    pub const COMPRAS_TIPO_CONSUMIVEL: &str = "Some ao usar (moedas, vidas)";
    /// `servicos.compras.tipo.permanente`
    pub const COMPRAS_TIPO_PERMANENTE: &str = "Fica para sempre (remover anúncios)";
    /// `servicos.compras.add`
    pub const COMPRAS_ADD: &str = "Adicionar produto";
    /// `servicos.compras.loja_teste`
    pub const COMPRAS_LOJA_TESTE: &str = "Sem as lojas configuradas, as compras usam uma loja de teste.";
    /// `servicos.login`
    pub const LOGIN: &str = "Login";
    /// `servicos.login.google`
    pub const LOGIN_GOOGLE: &str = "Continuar com o Google";
    /// `servicos.login.apple`
    pub const LOGIN_APPLE: &str = "Continuar com a Apple";
    /// `servicos.login.google_web`
    pub const LOGIN_GOOGLE_WEB: &str = "Client ID web do Google";
    /// `servicos.login.google_ios`
    pub const LOGIN_GOOGLE_IOS: &str = "Client ID do iPhone";
    /// `servicos.login.apple_obrigatorio`
    pub const LOGIN_APPLE_OBRIGATORIO: &str = "No iPhone, a Apple exige o login com Apple quando há login com Google.";
    /// `servicos.login.apagar_conta`
    pub const LOGIN_APAGAR_CONTA: &str = "Apagar conta";
}

pub mod status {
    /// `status.editando`
    pub const EDITANDO: &str = "Editando";
    /// `status.jogando`
    pub const JOGANDO: &str = "Jogando";
    /// `status.pausado`
    pub const PAUSADO: &str = "Pausado";
    /// `status.objetos_um`
    pub const OBJETOS_UM: &str = "{cena} · 1 objeto";
    /// `status.objetos_varios`
    pub const OBJETOS_VARIOS: &str = "{cena} · {n} objetos";
    /// `status.problemas.dica`
    pub const PROBLEMAS_DICA: &str = "{e} erros, {a} avisos. Clique para ver";
    /// `status.ia_desconectada`
    pub const IA_DESCONECTADA: &str = "IA não conectada";
    /// `status.ia_aguardando`
    pub const IA_AGUARDANDO: &str = "Aguardando a IA";
    /// `status.ia_conectada`
    pub const IA_CONECTADA: &str = "IA conectada";
    /// `status.fps`
    pub const FPS: &str = "{n} fps";
    /// `status.gerando`
    pub const GERANDO: &str = "Gerando {alvo}…";
    /// `status.gerando_progresso`
    pub const GERANDO_PROGRESSO: &str = "{alvo} · {pct}%";
    /// `status.ao_vivo`
    pub const AO_VIVO: &str = "Jogando · edições ficam salvas";
    /// `status.celular_conectado`
    pub const CELULAR_CONECTADO: &str = "Celular conectado · {ms} ms";
    /// `status.celular_reconectando`
    pub const CELULAR_RECONECTANDO: &str = "Reconectando ao celular…";
    /// `status.celular_desconectado`
    pub const CELULAR_DESCONECTADO: &str = "Celular desconectado";
    /// `status.celular_conectado.dica`
    pub const CELULAR_CONECTADO_DICA: &str = "{aparelho}. Cada mudança chega em {ms} ms.";
}

pub mod tempo {
    /// `tempo.agora`
    pub const AGORA: &str = "agora há pouco";
    /// `tempo.minutos_um`
    pub const MINUTOS_UM: &str = "há 1 minuto";
    /// `tempo.minutos_varios`
    pub const MINUTOS_VARIOS: &str = "há {n} minutos";
    /// `tempo.horas_um`
    pub const HORAS_UM: &str = "há 1 hora";
    /// `tempo.horas_varios`
    pub const HORAS_VARIOS: &str = "há {n} horas";
    /// `tempo.ontem`
    pub const ONTEM: &str = "ontem";
    /// `tempo.dias_varios`
    pub const DIAS_VARIOS: &str = "há {n} dias";
}

pub mod timeline {
    /// `timeline.titulo`
    pub const TITULO: &str = "Linha do tempo";
    /// `timeline.nova`
    pub const NOVA: &str = "Nova animação";
    /// `timeline.tocar`
    pub const TOCAR: &str = "Tocar";
    /// `timeline.pausar`
    pub const PAUSAR: &str = "Pausar";
    /// `timeline.marcar`
    pub const MARCAR: &str = "Marcar";
    /// `timeline.apagar_marca`
    pub const APAGAR_MARCA: &str = "Apagar marca";
    /// `timeline.vazia`
    pub const VAZIA: &str = "Nenhuma animação nesta cena. Selecione um objeto e clique em Nova animação.";
    /// `timeline.dica`
    pub const DICA: &str = "Mexa no objeto e clique em Marcar para guardar como ele está neste segundo.";
    /// `timeline.tempo`
    pub const TEMPO: &str = "{s} s";
}

pub mod toast {
    /// `toast.projeto_aberto`
    pub const PROJETO_ABERTO: &str = "{nome} aberto";
    /// `toast.projeto_criado`
    pub const PROJETO_CRIADO: &str = "{nome} criado. Conecte sua IA para começar.";
    /// `toast.salvo`
    pub const SALVO: &str = "Salvo";
    /// `toast.copiado`
    pub const COPIADO: &str = "Copiado";
    /// `toast.corrija_antes_de_jogar`
    pub const CORRIJA_ANTES_DE_JOGAR: &str = "Corrija {n} problemas antes de jogar.";
    /// `toast.erro_no_script`
    pub const ERRO_NO_SCRIPT: &str = "Erro em {arquivo}, linha {l}";
    /// `toast.ia_mudou_cena`
    pub const IA_MUDOU_CENA: &str = "A IA {resumo}";
    /// `toast.ia_mudou_script`
    pub const IA_MUDOU_SCRIPT: &str = "A IA mudou {arquivo}";
    /// `toast.excluido`
    pub const EXCLUIDO: &str = "Excluído · Desfazer";
    /// `toast.excluido_varios`
    pub const EXCLUIDO_VARIOS: &str = "{nome} e mais {n} excluídos · Desfazer";
    /// `toast.renomeou`
    pub const RENOMEOU: &str = "\"{antigo}\" agora se chama \"{novo}\".";
    /// `toast.renomeou_scripts`
    pub const RENOMEOU_SCRIPTS: &str = "\"{antigo}\" agora se chama \"{novo}\". Usado em: {scripts}.";
}

/// Todas as chaves com o texto, na ordem do catalogo. Usado pelo teste e pela paleta de comandos.
pub const TODOS: &[(&str, &str)] = &[
    ("app.nome", app::NOME),
    ("app.slogan", app::SLOGAN),
    ("comum.cancelar", comum::CANCELAR),
    ("comum.salvar", comum::SALVAR),
    ("comum.nao_salvar", comum::NAO_SALVAR),
    ("comum.fechar", comum::FECHAR),
    ("comum.copiar", comum::COPIAR),
    ("comum.excluir", comum::EXCLUIR),
    ("comum.renomear", comum::RENOMEAR),
    ("comum.duplicar", comum::DUPLICAR),
    ("comum.desfazer", comum::DESFAZER),
    ("comum.refazer", comum::REFAZER),
    ("comum.buscar", comum::BUSCAR),
    ("comum.escolher", comum::ESCOLHER),
    ("comum.escolher_arquivo", comum::ESCOLHER_ARQUIVO),
    ("comum.trocar", comum::TROCAR),
    ("comum.carregando", comum::CARREGANDO),
    ("comum.ok", comum::OK),
    ("comum.tentar_de_novo", comum::TENTAR_DE_NOVO),
    ("comum.abrir_pasta", comum::ABRIR_PASTA),
    ("comum.mostrar_detalhes", comum::MOSTRAR_DETALHES),
    ("comum.ocultar_detalhes", comum::OCULTAR_DETALHES),
    ("inicio.novo.titulo", inicio::NOVO_TITULO),
    ("inicio.novo.nome_placeholder", inicio::NOVO_NOME_PLACEHOLDER),
    ("inicio.novo.nome_invalido", inicio::NOVO_NOME_INVALIDO),
    ("inicio.novo.previa", inicio::NOVO_PREVIA),
    ("inicio.novo.modelo", inicio::NOVO_MODELO),
    ("inicio.novo.modelo.branco3d", inicio::NOVO_MODELO_BRANCO3D),
    ("inicio.criar", inicio::CRIAR),
    ("inicio.criar.dialogo", inicio::CRIAR_DIALOGO),
    ("inicio.abrir", inicio::ABRIR),
    ("inicio.abrir.dialogo", inicio::ABRIR_DIALOGO),
    ("inicio.abrir_existente", inicio::ABRIR_EXISTENTE),
    ("inicio.recentes", inicio::RECENTES),
    ("inicio.recente.aberto_em", inicio::RECENTE_ABERTO_EM),
    ("inicio.recente.sumiu", inicio::RECENTE_SUMIU),
    ("inicio.recente.remover", inicio::RECENTE_REMOVER),
    ("inicio.vazio.titulo", inicio::VAZIO_TITULO),
    ("inicio.cartao.novo.titulo", inicio::CARTAO_NOVO_TITULO),
    ("inicio.cartao.novo.texto", inicio::CARTAO_NOVO_TEXTO),
    ("inicio.cartao.abrir.titulo", inicio::CARTAO_ABRIR_TITULO),
    ("inicio.cartao.abrir.texto", inicio::CARTAO_ABRIR_TEXTO),
    ("inicio.cartao.ia.titulo", inicio::CARTAO_IA_TITULO),
    ("inicio.cartao.ia.texto", inicio::CARTAO_IA_TEXTO),
    ("tempo.agora", tempo::AGORA),
    ("tempo.minutos_um", tempo::MINUTOS_UM),
    ("tempo.minutos_varios", tempo::MINUTOS_VARIOS),
    ("tempo.horas_um", tempo::HORAS_UM),
    ("tempo.horas_varios", tempo::HORAS_VARIOS),
    ("tempo.ontem", tempo::ONTEM),
    ("tempo.dias_varios", tempo::DIAS_VARIOS),
    ("inicio.vazio.texto", inicio::VAZIO_TEXTO),
    ("barra.projeto.abrir_outro", barra::PROJETO_ABRIR_OUTRO),
    ("barra.projeto.configuracoes", barra::PROJETO_CONFIGURACOES),
    ("barra.projeto.tela_inicial", barra::PROJETO_TELA_INICIAL),
    ("barra.cena", barra::CENA),
    ("barra.cena.nova", barra::CENA_NOVA),
    ("barra.cena.nova.titulo", barra::CENA_NOVA_TITULO),
    ("barra.desfazer.dica", barra::DESFAZER_DICA),
    ("barra.refazer.dica", barra::REFAZER_DICA),
    ("barra.jogar", barra::JOGAR),
    ("barra.pausar", barra::PAUSAR),
    ("barra.continuar", barra::CONTINUAR),
    ("barra.parar", barra::PARAR),
    ("barra.gerar_app", barra::GERAR_APP),
    ("barra.gerar_app.android", barra::GERAR_APP_ANDROID),
    ("barra.gerar_app.ios", barra::GERAR_APP_IOS),
    ("barra.ia", barra::IA),
    ("barra.jogar.dica", barra::JOGAR_DICA),
    ("barra.pausar.dica", barra::PAUSAR_DICA),
    ("barra.continuar.dica", barra::CONTINUAR_DICA),
    ("barra.parar.dica", barra::PARAR_DICA),
    ("barra.trilha.projeto.dica", barra::TRILHA_PROJETO_DICA),
    ("barra.trilha.cena.dica", barra::TRILHA_CENA_DICA),
    ("barra.prefs.dica", barra::PREFS_DICA),
    ("atividade.hierarquia", atividade::HIERARQUIA),
    ("atividade.arquivos", atividade::ARQUIVOS),
    ("atividade.buscar", atividade::BUSCAR),
    ("aba.cena", aba::CENA),
    ("aba.jogo", aba::JOGO),
    ("aba.nao_salvo.dica", aba::NAO_SALVO_DICA),
    ("status.editando", status::EDITANDO),
    ("status.jogando", status::JOGANDO),
    ("status.pausado", status::PAUSADO),
    ("status.objetos_um", status::OBJETOS_UM),
    ("status.objetos_varios", status::OBJETOS_VARIOS),
    ("status.problemas.dica", status::PROBLEMAS_DICA),
    ("status.ia_desconectada", status::IA_DESCONECTADA),
    ("status.ia_aguardando", status::IA_AGUARDANDO),
    ("status.ia_conectada", status::IA_CONECTADA),
    ("status.fps", status::FPS),
    ("status.gerando", status::GERANDO),
    ("status.gerando_progresso", status::GERANDO_PROGRESSO),
    ("status.ao_vivo", status::AO_VIVO),
    ("status.celular_conectado", status::CELULAR_CONECTADO),
    ("status.celular_reconectando", status::CELULAR_RECONECTANDO),
    ("status.celular_desconectado", status::CELULAR_DESCONECTADO),
    ("cena.adicionar", cena::ADICIONAR),
    ("cena.ferramenta.mover", cena::FERRAMENTA_MOVER),
    ("cena.ferramenta.girar", cena::FERRAMENTA_GIRAR),
    ("cena.ferramenta.escala", cena::FERRAMENTA_ESCALA),
    ("cena.encaixar", cena::ENCAIXAR),
    ("cena.focar", cena::FOCAR),
    ("cena.dica_navegacao", cena::DICA_NAVEGACAO),
    ("cena.vazia.titulo", cena::VAZIA_TITULO),
    ("cena.vazia.texto", cena::VAZIA_TEXTO),
    ("cena.travada_jogando", cena::TRAVADA_JOGANDO),
    ("cena.ui_editar_no_jogo", cena::UI_EDITAR_NO_JOGO),
    ("add.caixa", add::CAIXA),
    ("add.esfera", add::ESFERA),
    ("add.capsula", add::CAPSULA),
    ("add.cilindro", add::CILINDRO),
    ("add.chao", add::CHAO),
    ("add.sol", add::SOL),
    ("add.lampada", add::LAMPADA),
    ("add.camera", add::CAMERA),
    ("add.particulas", add::PARTICULAS),
    ("add.texto", add::TEXTO),
    ("add.botao", add::BOTAO),
    ("add.joystick", add::JOYSTICK),
    ("add.barra", add::BARRA),
    ("add.vazio", add::VAZIO),
    ("add.grupo.formas", add::GRUPO_FORMAS),
    ("add.grupo.luz_camera", add::GRUPO_LUZ_CAMERA),
    ("add.grupo.interface", add::GRUPO_INTERFACE),
    ("jogo.aparelho", jogo::APARELHO),
    ("jogo.girar", jogo::GIRAR),
    ("jogo.jogar_aqui", jogo::JOGAR_AQUI),
    ("jogo.mostrar_fps", jogo::MOSTRAR_FPS),
    ("jogo.fps_completo_um", jogo::FPS_COMPLETO_UM),
    ("jogo.fps_completo_varios", jogo::FPS_COMPLETO_VARIOS),
    ("jogo.fps_curto", jogo::FPS_CURTO),
    ("hier.titulo", hier::TITULO),
    ("hier.secao.objetos", hier::SECAO_OBJETOS),
    ("hier.add.dica", hier::ADD_DICA),
    ("hier.buscar", hier::BUSCAR),
    ("hier.sem_resultado", hier::SEM_RESULTADO),
    ("hier.molde", hier::MOLDE),
    ("hier.menu.duplicar", hier::MENU_DUPLICAR),
    ("hier.menu.renomear", hier::MENU_RENOMEAR),
    ("hier.menu.excluir", hier::MENU_EXCLUIR),
    ("hier.menu.virar_molde", hier::MENU_VIRAR_MOLDE),
    ("hier.menu.desfazer_molde", hier::MENU_DESFAZER_MOLDE),
    ("hier.menu.ocultar", hier::MENU_OCULTAR),
    ("hier.menu.copiar_nome", hier::MENU_COPIAR_NOME),
    ("hier.menu.adicionar_filho", hier::MENU_ADICIONAR_FILHO),
    ("hier.soltar_raiz", hier::SOLTAR_RAIZ),
    ("hier.scripts", hier::SCRIPTS),
    ("insp.titulo", insp::TITULO),
    ("insp.pare_para_editar", insp::PARE_PARA_EDITAR),
    ("insp.secao.transformacao", insp::SECAO_TRANSFORMACAO),
    ("insp.cena.titulo", insp::CENA_TITULO),
    ("insp.cena.dica", insp::CENA_DICA),
    ("insp.nome", insp::NOME),
    ("insp.nome.dica", insp::NOME_DICA),
    ("insp.molde", insp::MOLDE),
    ("insp.molde.dica", insp::MOLDE_DICA),
    ("insp.posicao", insp::POSICAO),
    ("insp.rotacao", insp::ROTACAO),
    ("insp.escala", insp::ESCALA),
    ("insp.etiquetas", insp::ETIQUETAS),
    ("insp.etiquetas.placeholder", insp::ETIQUETAS_PLACEHOLDER),
    ("insp.etiquetas.dica", insp::ETIQUETAS_DICA),
    ("insp.add_componente", insp::ADD_COMPONENTE),
    ("insp.add_componente.buscar", insp::ADD_COMPONENTE_BUSCAR),
    ("insp.componente.remover", insp::COMPONENTE_REMOVER),
    ("insp.componente.restaurar", insp::COMPONENTE_RESTAURAR),
    ("insp.componente.copiar", insp::COMPONENTE_COPIAR),
    ("insp.componente.colar", insp::COMPONENTE_COLAR),
    ("insp.nenhum_arquivo", insp::NENHUM_ARQUIVO),
    ("insp.nenhum_objeto", insp::NENHUM_OBJETO),
    ("insp.buscar_arquivo", insp::BUSCAR_ARQUIVO),
    ("insp.sem_resultado", insp::SEM_RESULTADO),
    ("insp.rodas_dica", insp::RODAS_DICA),
    ("insp.importar", insp::IMPORTAR),
    ("insp.param.titulo", insp::PARAM_TITULO),
    ("insp.param.novo", insp::PARAM_NOVO),
    ("insp.param.add_numero", insp::PARAM_ADD_NUMERO),
    ("insp.param.add_texto", insp::PARAM_ADD_TEXTO),
    ("insp.param.add_sim_nao", insp::PARAM_ADD_SIM_NAO),
    ("insp.param.remover", insp::PARAM_REMOVER),
    ("insp.param.lista_so_ia", insp::PARAM_LISTA_SO_IA),
    ("comp.mesh", comp::MESH),
    ("comp.model", comp::MODEL),
    ("comp.sprite", comp::SPRITE),
    ("comp.light", comp::LIGHT),
    ("comp.camera", comp::CAMERA),
    ("comp.rigidbody", comp::RIGIDBODY),
    ("comp.collider", comp::COLLIDER),
    ("comp.script", comp::SCRIPT),
    ("comp.audio", comp::AUDIO),
    ("comp.particles", comp::PARTICLES),
    ("comp.trail", comp::TRAIL),
    ("comp.text", comp::TEXT),
    ("comp.button", comp::BUTTON),
    ("comp.joystick", comp::JOYSTICK),
    ("comp.bar", comp::BAR),
    ("comp.vehicle", comp::VEHICLE),
    ("comp.joint", comp::JOINT),
    ("campo.shape", campo::SHAPE),
    ("campo.size", campo::SIZE),
    ("campo.color", campo::COLOR),
    ("campo.metallic", campo::METALLIC),
    ("campo.roughness", campo::ROUGHNESS),
    ("campo.emissive", campo::EMISSIVE),
    ("campo.texture", campo::TEXTURE),
    ("campo.path", campo::PATH),
    ("campo.animation", campo::ANIMATION),
    ("campo.image", campo::IMAGE),
    ("campo.width", campo::WIDTH),
    ("campo.height", campo::HEIGHT),
    ("campo.kind", campo::KIND),
    ("campo.intensity", campo::INTENSITY),
    ("campo.range", campo::RANGE),
    ("campo.angle", campo::ANGLE),
    ("campo.shadows", campo::SHADOWS),
    ("campo.fov", campo::FOV),
    ("campo.orthographic", campo::ORTHOGRAPHIC),
    ("campo.follow", campo::FOLLOW),
    ("campo.follow_speed", campo::FOLLOW_SPEED),
    ("campo.mass", campo::MASS),
    ("campo.gravity_scale", campo::GRAVITY_SCALE),
    ("campo.linear_damping", campo::LINEAR_DAMPING),
    ("campo.angular_damping", campo::ANGULAR_DAMPING),
    ("campo.lock_rotation", campo::LOCK_ROTATION),
    ("campo.lock_2d", campo::LOCK_2D),
    ("campo.sensor", campo::SENSOR),
    ("campo.friction", campo::FRICTION),
    ("campo.bounce", campo::BOUNCE),
    ("campo.params", campo::PARAMS),
    ("campo.volume", campo::VOLUME),
    ("campo.looped", campo::LOOPED),
    ("campo.rate", campo::RATE),
    ("campo.lifetime", campo::LIFETIME),
    ("campo.speed", campo::SPEED),
    ("campo.spread", campo::SPREAD),
    ("campo.direction", campo::DIRECTION),
    ("campo.gravity", campo::GRAVITY),
    ("campo.size_end", campo::SIZE_END),
    ("campo.text", campo::TEXT),
    ("campo.anchor", campo::ANCHOR),
    ("campo.offset", campo::OFFSET),
    ("campo.action", campo::ACTION),
    ("campo.label", campo::LABEL),
    ("campo.key", campo::KEY),
    ("campo.value", campo::VALUE),
    ("campo.sky_color", campo::SKY_COLOR),
    ("campo.ambient_color", campo::AMBIENT_COLOR),
    ("campo.ambient_brightness", campo::AMBIENT_BRIGHTNESS),
    ("campo.fog_end", campo::FOG_END),
    ("campo.bloom", campo::BLOOM),
    ("campo.gravity_cena", campo::GRAVITY_CENA),
    ("campo.wheels", campo::WHEELS),
    ("campo.object", campo::OBJECT),
    ("campo.steer", campo::STEER),
    ("campo.drive", campo::DRIVE),
    ("campo.wheel_radius", campo::WHEEL_RADIUS),
    ("campo.engine_force", campo::ENGINE_FORCE),
    ("campo.brake_force", campo::BRAKE_FORCE),
    ("campo.max_speed", campo::MAX_SPEED),
    ("campo.max_steer", campo::MAX_STEER),
    ("campo.grip", campo::GRIP),
    ("campo.suspension_travel", campo::SUSPENSION_TRAVEL),
    ("campo.suspension_hz", campo::SUSPENSION_HZ),
    ("campo.suspension_damping", campo::SUSPENSION_DAMPING),
    ("campo.to", campo::TO),
    ("campo.anchor_junta", campo::ANCHOR_JUNTA),
    ("campo.to_anchor", campo::TO_ANCHOR),
    ("campo.axis", campo::AXIS),
    ("campo.min", campo::MIN),
    ("campo.max", campo::MAX),
    ("campo.length", campo::LENGTH),
    ("campo.motor_speed", campo::MOTOR_SPEED),
    ("campo.motor_force", campo::MOTOR_FORCE),
    ("campo.spring_hz", campo::SPRING_HZ),
    ("campo.spring_damping", campo::SPRING_DAMPING),
    ("campo.break_force", campo::BREAK_FORCE),
    ("campo.collide", campo::COLLIDE),
    ("campo.width_end", campo::WIDTH_END),
    ("campo.flat", campo::FLAT),
    ("campo.on", campo::ON),
    ("campo.fit", campo::FIT),
    ("opcao.box", opcao::BOX),
    ("opcao.sphere", opcao::SPHERE),
    ("opcao.capsule", opcao::CAPSULE),
    ("opcao.cylinder", opcao::CYLINDER),
    ("opcao.cone", opcao::CONE),
    ("opcao.plane", opcao::PLANE),
    ("opcao.torus", opcao::TORUS),
    ("opcao.fixed", opcao::FIXED),
    ("opcao.hinge", opcao::HINGE),
    ("opcao.slider", opcao::SLIDER),
    ("opcao.rope", opcao::ROPE),
    ("opcao.spring", opcao::SPRING),
    ("opcao.hull", opcao::HULL),
    ("opcao.exact", opcao::EXACT),
    ("opcao.directional", opcao::DIRECTIONAL),
    ("opcao.point", opcao::POINT),
    ("opcao.spot", opcao::SPOT),
    ("opcao.dynamic", opcao::DYNAMIC),
    ("opcao.static", opcao::STATIC),
    ("opcao.kinematic", opcao::KINEMATIC),
    ("opcao.top_left", opcao::TOP_LEFT),
    ("opcao.top", opcao::TOP),
    ("opcao.top_right", opcao::TOP_RIGHT),
    ("opcao.left", opcao::LEFT),
    ("opcao.center", opcao::CENTER),
    ("opcao.right", opcao::RIGHT),
    ("opcao.bottom_left", opcao::BOTTOM_LEFT),
    ("opcao.bottom", opcao::BOTTOM),
    ("opcao.bottom_right", opcao::BOTTOM_RIGHT),
    ("opcao.portrait", opcao::PORTRAIT),
    ("opcao.do_objeto", opcao::DO_OBJETO),
    ("opcao.landscape", opcao::LANDSCAPE),
    ("codigo.salvar", codigo::SALVAR),
    ("codigo.erro_linha", codigo::ERRO_LINHA),
    ("codigo.novo_script", codigo::NOVO_SCRIPT),
    ("codigo.novo_script.titulo", codigo::NOVO_SCRIPT_TITULO),
    ("codigo.novo_script.modelo", codigo::NOVO_SCRIPT_MODELO),
    ("codigo.buscar", codigo::BUSCAR),
    ("codigo.substituir", codigo::SUBSTITUIR),
    ("codigo.substituir_tudo", codigo::SUBSTITUIR_TUDO),
    ("codigo.ir_para_linha", codigo::IR_PARA_LINHA),
    ("codigo.resultados", codigo::RESULTADOS),
    ("codigo.conflito", codigo::CONFLITO),
    ("codigo.conflito.usar_ia", codigo::CONFLITO_USAR_IA),
    ("codigo.conflito.manter", codigo::CONFLITO_MANTER),
    ("arquivos.titulo", arquivos::TITULO),
    ("arquivos.novo_script", arquivos::NOVO_SCRIPT),
    ("arquivos.nova_cena", arquivos::NOVA_CENA),
    ("arquivos.mostrar_finder", arquivos::MOSTRAR_FINDER),
    ("arquivos.excluir", arquivos::EXCLUIR),
    ("arquivos.excluido", arquivos::EXCLUIDO),
    ("arquivos.vazio", arquivos::VAZIO),
    ("ia.titulo", ia::TITULO),
    ("ia.conectar.titulo", ia::CONECTAR_TITULO),
    ("ia.conectar.texto", ia::CONECTAR_TEXTO),
    ("ia.conectar.passo1", ia::CONECTAR_PASSO1),
    ("ia.conectar.passo2", ia::CONECTAR_PASSO2),
    ("ia.conectar.passo3", ia::CONECTAR_PASSO3),
    ("ia.conectar.passo4", ia::CONECTAR_PASSO4),
    ("ia.claude_code", ia::CLAUDE_CODE),
    ("ia.codex", ia::CODEX),
    ("ia.copiar_comando", ia::COPIAR_COMANDO),
    ("ia.aguardando", ia::AGUARDANDO),
    ("ia.conectada", ia::CONECTADA),
    ("ia.linha_do_tempo", ia::LINHA_DO_TEMPO),
    ("ia.linha_do_tempo.vazia", ia::LINHA_DO_TEMPO_VAZIA),
    ("ia.mudanca.criou", ia::MUDANCA_CRIOU),
    ("ia.mudanca.mudou", ia::MUDANCA_MUDOU),
    ("ia.mudanca.removeu_um", ia::MUDANCA_REMOVEU_UM),
    ("ia.mudanca.removeu_varios", ia::MUDANCA_REMOVEU_VARIOS),
    ("ia.mudanca.e_mais", ia::MUDANCA_E_MAIS),
    ("ia.mudanca.configuracoes", ia::MUDANCA_CONFIGURACOES),
    ("ia.mudanca.arquivo_criado", ia::MUDANCA_ARQUIVO_CRIADO),
    ("ia.mudanca.arquivo_mudou", ia::MUDANCA_ARQUIVO_MUDOU),
    ("ia.ver", ia::VER),
    ("ia.desfazer", ia::DESFAZER),
    ("ia.desfazer.pergunta_um", ia::DESFAZER_PERGUNTA_UM),
    ("ia.desfazer.pergunta_varios", ia::DESFAZER_PERGUNTA_VARIOS),
    ("ia.desfazer.feito_um", ia::DESFAZER_FEITO_UM),
    ("ia.desfazer.feito_varios", ia::DESFAZER_FEITO_VARIOS),
    ("ia.desfazer.parcial_um", ia::DESFAZER_PARCIAL_UM),
    ("ia.desfazer.parcial_varios", ia::DESFAZER_PARCIAL_VARIOS),
    ("ia.desfazer.falhou", ia::DESFAZER_FALHOU),
    ("ia.sugestoes.titulo", ia::SUGESTOES_TITULO),
    ("ia.sugestoes.1", ia::SUGESTOES_1),
    ("ia.sugestoes.2", ia::SUGESTOES_2),
    ("ia.sugestoes.3", ia::SUGESTOES_3),
    ("ia.sugestoes.4", ia::SUGESTOES_4),
    ("ia.pedir_para_ia", ia::PEDIR_PARA_IA),
    ("paleta.placeholder", paleta::PLACEHOLDER),
    ("paleta.dica", paleta::DICA),
    ("paleta.vazio", paleta::VAZIO),
    ("paleta.grupo.recentes", paleta::GRUPO_RECENTES),
    ("paleta.grupo.comandos", paleta::GRUPO_COMANDOS),
    ("paleta.grupo.objetos", paleta::GRUPO_OBJETOS),
    ("paleta.grupo.arquivos", paleta::GRUPO_ARQUIVOS),
    ("paleta.grupo.cenas", paleta::GRUPO_CENAS),
    ("paleta.indisponivel.sem_selecao", paleta::INDISPONIVEL_SEM_SELECAO),
    ("paleta.indisponivel.jogando", paleta::INDISPONIVEL_JOGANDO),
    ("atalhos.titulo", atalhos::TITULO),
    ("cmd.paleta", cmd::PALETA),
    ("cmd.jogar", cmd::JOGAR),
    ("cmd.pausar", cmd::PAUSAR),
    ("cmd.salvar", cmd::SALVAR),
    ("cmd.desfazer", cmd::DESFAZER),
    ("cmd.refazer", cmd::REFAZER),
    ("cmd.duplicar", cmd::DUPLICAR),
    ("cmd.excluir", cmd::EXCLUIR),
    ("cmd.renomear", cmd::RENOMEAR),
    ("cmd.focar", cmd::FOCAR),
    ("cmd.mover", cmd::MOVER),
    ("cmd.girar", cmd::GIRAR),
    ("cmd.escala", cmd::ESCALA),
    ("cmd.lateral", cmd::LATERAL),
    ("cmd.inferior", cmd::INFERIOR),
    ("cmd.ia", cmd::IA),
    ("cmd.fechar_aba", cmd::FECHAR_ABA),
    ("cmd.proxima_aba", cmd::PROXIMA_ABA),
    ("cmd.buscar", cmd::BUSCAR),
    ("cmd.substituir", cmd::SUBSTITUIR),
    ("cmd.prefs", cmd::PREFS),
    ("cmd.atalhos", cmd::ATALHOS),
    ("cmd.add_componente", cmd::ADD_COMPONENTE),
    ("cmd.nova_cena", cmd::NOVA_CENA),
    ("cmd.trocar_cena", cmd::TROCAR_CENA),
    ("cmd.novo_script", cmd::NOVO_SCRIPT),
    ("cmd.abrir_projeto", cmd::ABRIR_PROJETO),
    ("cmd.tela_inicial", cmd::TELA_INICIAL),
    ("cmd.config_projeto", cmd::CONFIG_PROJETO),
    ("cmd.gerar_android", cmd::GERAR_ANDROID),
    ("cmd.gerar_ios", cmd::GERAR_IOS),
    ("cmd.ver_problemas", cmd::VER_PROBLEMAS),
    ("cmd.limpar_console", cmd::LIMPAR_CONSOLE),
    ("cmd.conectar_ia", cmd::CONECTAR_IA),
    ("build.titulo", build::TITULO),
    ("build.gerando", build::GERANDO),
    ("build.primeira_vez", build::PRIMEIRA_VEZ),
    ("build.etapa.conferir", build::ETAPA_CONFERIR),
    ("build.etapa.compilar", build::ETAPA_COMPILAR),
    ("build.etapa.montar", build::ETAPA_MONTAR),
    ("build.pronto", build::PRONTO),
    ("build.cancelar", build::CANCELAR),
    ("build.cancelado", build::CANCELADO),
    ("build.falhou", build::FALHOU),
    ("build.conserto", build::CONSERTO),
    ("build.bloqueado_problemas", build::BLOQUEADO_PROBLEMAS),
    ("build.instalar", build::INSTALAR),
    ("build.alvo.android", build::ALVO_ANDROID),
    ("build.alvo.ios", build::ALVO_IOS),
    ("build.gerar", build::GERAR),
    ("build.resultado", build::RESULTADO),
    ("build.tamanho", build::TAMANHO),
    ("build.tempo_seg", build::TEMPO_SEG),
    ("build.tempo_min", build::TEMPO_MIN),
    ("build.chip.pronto", build::CHIP_PRONTO),
    ("build.chip.falhou", build::CHIP_FALHOU),
    ("build.parou_na_etapa", build::PAROU_NA_ETAPA),
    ("build.etapa_nome.validate", build::ETAPA_NOME_VALIDATE),
    ("build.etapa_nome.environment", build::ETAPA_NOME_ENVIRONMENT),
    ("build.etapa_nome.package", build::ETAPA_NOME_PACKAGE),
    ("build.etapa_nome.compile", build::ETAPA_NOME_COMPILE),
    ("build.etapa_nome.gradle", build::ETAPA_NOME_GRADLE),
    ("build.etapa_nome.sign", build::ETAPA_NOME_SIGN),
    ("build.problemas_antes_um", build::PROBLEMAS_ANTES_UM),
    ("build.problemas_antes_varios", build::PROBLEMAS_ANTES_VARIOS),
    ("build.erro_desconhecido", build::ERRO_DESCONHECIDO),
    ("build.erro_cli_nao_abriu", build::ERRO_CLI_NAO_ABRIU),
    ("build.erro_cli_sem_resposta", build::ERRO_CLI_SEM_RESPOSTA),
    ("build.registro_vazio", build::REGISTRO_VAZIO),
    ("build.abrir_registro", build::ABRIR_REGISTRO),
    ("build.abrir_pasta", build::ABRIR_PASTA),
    ("build.copiar_instalar", build::COPIAR_INSTALAR),
    ("build.ambiente.titulo", build::AMBIENTE_TITULO),
    ("build.ambiente.ok", build::AMBIENTE_OK),
    ("build.ambiente.falta", build::AMBIENTE_FALTA),
    ("build.ambiente.checando", build::AMBIENTE_CHECANDO),
    ("build.ambiente.conferir_de_novo", build::AMBIENTE_CONFERIR_DE_NOVO),
    ("build.ambiente.conferir.dica", build::AMBIENTE_CONFERIR_DICA),
    ("build.ambiente.opcional", build::AMBIENTE_OPCIONAL),
    ("build.ambiente.rust", build::AMBIENTE_RUST),
    ("build.ambiente.alvo_android", build::AMBIENTE_ALVO_ANDROID),
    ("build.ambiente.sdk", build::AMBIENTE_SDK),
    ("build.ambiente.ndk", build::AMBIENTE_NDK),
    ("build.ambiente.java", build::AMBIENTE_JAVA),
    ("build.ambiente.xcode", build::AMBIENTE_XCODE),
    ("proj.titulo", proj::TITULO),
    ("proj.nome", proj::NOME),
    ("proj.id_pacote", proj::ID_PACOTE),
    ("proj.id_pacote.dica", proj::ID_PACOTE_DICA),
    ("proj.versao", proj::VERSAO),
    ("proj.orientacao", proj::ORIENTACAO),
    ("proj.cena_inicial", proj::CENA_INICIAL),
    ("proj.icone", proj::ICONE),
    ("proj.icone.dica", proj::ICONE_DICA),
    ("proj.nav.grupo_projeto", proj::NAV_GRUPO_PROJETO),
    ("proj.nav.grupo_lojas", proj::NAV_GRUPO_LOJAS),
    ("proj.nav.grupo_servicos", proj::NAV_GRUPO_SERVICOS),
    ("proj.nav.geral", proj::NAV_GERAL),
    ("proj.nav.android", proj::NAV_ANDROID),
    ("proj.nav.iphone", proj::NAV_IPHONE),
    ("proj.nav.assinatura", proj::NAV_ASSINATURA),
    ("proj.nav.firebase", proj::NAV_FIREBASE),
    ("proj.nav.anuncios", proj::NAV_ANUNCIOS),
    ("proj.nav.compras", proj::NAV_COMPRAS),
    ("proj.nav.notificacoes", proj::NAV_NOTIFICACOES),
    ("proj.nav.login", proj::NAV_LOGIN),
    ("proj.android.versao_minima", proj::ANDROID_VERSAO_MINIMA),
    ("proj.android.versao_minima.dica", proj::ANDROID_VERSAO_MINIMA_DICA),
    ("proj.android.tela_ligada", proj::ANDROID_TELA_LIGADA),
    ("proj.android.tela_ligada.dica", proj::ANDROID_TELA_LIGADA_DICA),
    ("proj.ios.versao_minima", proj::IOS_VERSAO_MINIMA),
    ("proj.ios.versao_minima.dica", proj::IOS_VERSAO_MINIMA_DICA),
    ("proj.ios.aparelhos", proj::IOS_APARELHOS),
    ("proj.ios.esconder_barra", proj::IOS_ESCONDER_BARRA),
    ("opcao.iphone", opcao::IPHONE),
    ("opcao.ipad", opcao::IPAD),
    ("problema.duplicate_id", problema::DUPLICATE_ID),
    ("problema.missing_parent", problema::MISSING_PARENT),
    ("problema.parent_cycle", problema::PARENT_CYCLE),
    ("problema.bad_path", problema::BAD_PATH),
    ("problema.missing_file", problema::MISSING_FILE),
    ("problema.script_syntax", problema::SCRIPT_SYNTAX),
    ("problema.bad_color", problema::BAD_COLOR),
    ("problema.bad_scale", problema::BAD_SCALE),
    ("problema.bad_size", problema::BAD_SIZE),
    ("problema.collider_without_shape", problema::COLLIDER_WITHOUT_SHAPE),
    ("problema.bad_mass", problema::BAD_MASS),
    ("problema.body_without_collider", problema::BODY_WITHOUT_COLLIDER),
    ("problema.nested_body", problema::NESTED_BODY),
    ("problema.missing_target", problema::MISSING_TARGET),
    ("problema.no_camera", problema::NO_CAMERA),
    ("problema.many_cameras", problema::MANY_CAMERAS),
    ("problema.no_light", problema::NO_LIGHT),
    ("problema.mobile_shadows", problema::MOBILE_SHADOWS),
    ("problema.joint_body", problema::JOINT_BODY),
    ("problema.joint_self", problema::JOINT_SELF),
    ("problema.missing_joint_target", problema::MISSING_JOINT_TARGET),
    ("problema.joint_target_body", problema::JOINT_TARGET_BODY),
    ("problema.joint_static", problema::JOINT_STATIC),
    ("problema.joint_axis", problema::JOINT_AXIS),
    ("problema.joint_limits", problema::JOINT_LIMITS),
    ("problema.joint_value", problema::JOINT_VALUE),
    ("problema.vehicle_body", problema::VEHICLE_BODY),
    ("problema.vehicle_wheels", problema::VEHICLE_WHEELS),
    ("problema.vehicle_no_drive", problema::VEHICLE_NO_DRIVE),
    ("problema.vehicle_value", problema::VEHICLE_VALUE),
    ("problema.missing_wheel", problema::MISSING_WHEEL),
    ("problema.wheel_parent", problema::WHEEL_PARENT),
    ("problema.fit_without_model", problema::FIT_WITHOUT_MODEL),
    ("problema.exact_dynamic", problema::EXACT_DYNAMIC),
    ("problema.trail_value", problema::TRAIL_VALUE),
    ("problema.wheel_collider", problema::WHEEL_COLLIDER),
    ("problema.desconhecido", problema::DESCONHECIDO),
    ("conserto.duplicate_id", conserto::DUPLICATE_ID),
    ("conserto.missing_parent", conserto::MISSING_PARENT),
    ("conserto.parent_cycle", conserto::PARENT_CYCLE),
    ("conserto.bad_path", conserto::BAD_PATH),
    ("conserto.missing_file", conserto::MISSING_FILE),
    ("conserto.script_syntax", conserto::SCRIPT_SYNTAX),
    ("conserto.bad_color", conserto::BAD_COLOR),
    ("conserto.bad_scale", conserto::BAD_SCALE),
    ("conserto.bad_size", conserto::BAD_SIZE),
    ("conserto.collider_without_shape", conserto::COLLIDER_WITHOUT_SHAPE),
    ("conserto.bad_mass", conserto::BAD_MASS),
    ("conserto.body_without_collider", conserto::BODY_WITHOUT_COLLIDER),
    ("conserto.nested_body", conserto::NESTED_BODY),
    ("conserto.missing_target", conserto::MISSING_TARGET),
    ("conserto.no_camera", conserto::NO_CAMERA),
    ("conserto.many_cameras", conserto::MANY_CAMERAS),
    ("conserto.no_light", conserto::NO_LIGHT),
    ("conserto.mobile_shadows", conserto::MOBILE_SHADOWS),
    ("conserto.joint_body", conserto::JOINT_BODY),
    ("conserto.joint_self", conserto::JOINT_SELF),
    ("conserto.missing_joint_target", conserto::MISSING_JOINT_TARGET),
    ("conserto.joint_target_body", conserto::JOINT_TARGET_BODY),
    ("conserto.joint_static", conserto::JOINT_STATIC),
    ("conserto.joint_axis", conserto::JOINT_AXIS),
    ("conserto.joint_limits", conserto::JOINT_LIMITS),
    ("conserto.joint_value", conserto::JOINT_VALUE),
    ("conserto.vehicle_body", conserto::VEHICLE_BODY),
    ("conserto.vehicle_wheels", conserto::VEHICLE_WHEELS),
    ("conserto.vehicle_no_drive", conserto::VEHICLE_NO_DRIVE),
    ("conserto.vehicle_value", conserto::VEHICLE_VALUE),
    ("conserto.missing_wheel", conserto::MISSING_WHEEL),
    ("conserto.wheel_parent", conserto::WHEEL_PARENT),
    ("conserto.fit_without_model", conserto::FIT_WITHOUT_MODEL),
    ("conserto.exact_dynamic", conserto::EXACT_DYNAMIC),
    ("conserto.trail_value", conserto::TRAIL_VALUE),
    ("conserto.wheel_collider", conserto::WHEEL_COLLIDER),
    ("conserto.desconhecido", conserto::DESCONHECIDO),
    ("console.titulo", console::TITULO),
    ("console.limpar", console::LIMPAR),
    ("console.filtro.tudo", console::FILTRO_TUDO),
    ("console.filtro.avisos", console::FILTRO_AVISOS),
    ("console.filtro.erros", console::FILTRO_ERROS),
    ("problemas.titulo", problemas::TITULO),
    ("problemas.nenhum", problemas::NENHUM),
    ("problemas.vazio.texto", problemas::VAZIO_TEXTO),
    ("console.vazio.titulo", console::VAZIO_TITULO),
    ("console.vazio.texto", console::VAZIO_TEXTO),
    ("problemas.mostrar", problemas::MOSTRAR),
    ("toast.projeto_aberto", toast::PROJETO_ABERTO),
    ("toast.projeto_criado", toast::PROJETO_CRIADO),
    ("toast.salvo", toast::SALVO),
    ("toast.copiado", toast::COPIADO),
    ("toast.corrija_antes_de_jogar", toast::CORRIJA_ANTES_DE_JOGAR),
    ("toast.erro_no_script", toast::ERRO_NO_SCRIPT),
    ("toast.ia_mudou_cena", toast::IA_MUDOU_CENA),
    ("toast.ia_mudou_script", toast::IA_MUDOU_SCRIPT),
    ("toast.excluido", toast::EXCLUIDO),
    ("toast.excluido_varios", toast::EXCLUIDO_VARIOS),
    ("toast.renomeou", toast::RENOMEOU),
    ("insp.renomear_nos_scripts", insp::RENOMEAR_NOS_SCRIPTS),
    ("toast.renomeou_scripts", toast::RENOMEOU_SCRIPTS),
    ("erro.pasta_sem_projeto", erro::PASTA_SEM_PROJETO),
    ("erro.projeto_ja_existe", erro::PROJETO_JA_EXISTE),
    ("erro.nome_repetido", erro::NOME_REPETIDO),
    ("erro.nome_vazio", erro::NOME_VAZIO),
    ("erro.nao_gravou", erro::NAO_GRAVOU),
    ("erro.nao_leu", erro::NAO_LEU),
    ("erro.cena_com_erro_no_disco", erro::CENA_COM_ERRO_NO_DISCO),
    ("erro.id_pacote_invalido", erro::ID_PACOTE_INVALIDO),
    ("dialogo.salvar_antes.titulo", dialogo::SALVAR_ANTES_TITULO),
    ("dialogo.salvar_antes.texto", dialogo::SALVAR_ANTES_TEXTO),
    ("dialogo.desfazer_ate", dialogo::DESFAZER_ATE),
    ("dialogo.restaurar_prefs", dialogo::RESTAURAR_PREFS),
    ("prefs.titulo", prefs::TITULO),
    ("prefs.buscar", prefs::BUSCAR),
    ("prefs.geral", prefs::GERAL),
    ("prefs.abrir_ultimo", prefs::ABRIR_ULTIMO),
    ("prefs.idioma", prefs::IDIOMA),
    ("prefs.idioma.dica", prefs::IDIOMA_DICA),
    ("prefs.idioma.pt", prefs::IDIOMA_PT),
    ("prefs.idioma.en", prefs::IDIOMA_EN),
    ("prefs.aparencia", prefs::APARENCIA),
    ("prefs.tamanho_interface", prefs::TAMANHO_INTERFACE),
    ("prefs.reduzir_movimento", prefs::REDUZIR_MOVIMENTO),
    ("prefs.codigo", prefs::CODIGO),
    ("prefs.fonte_codigo", prefs::FONTE_CODIGO),
    ("prefs.salvar_ao_trocar", prefs::SALVAR_AO_TROCAR),
    ("prefs.cena", prefs::CENA),
    ("prefs.velocidade_camera", prefs::VELOCIDADE_CAMERA),
    ("prefs.velocidade.lenta", prefs::VELOCIDADE_LENTA),
    ("prefs.velocidade.media", prefs::VELOCIDADE_MEDIA),
    ("prefs.velocidade.rapida", prefs::VELOCIDADE_RAPIDA),
    ("prefs.atalhos", prefs::ATALHOS),
    ("prefs.restaurar", prefs::RESTAURAR),
    ("ao_vivo.primeira_vez", ao_vivo::PRIMEIRA_VEZ),
    ("ao_vivo.valor_vivo.dica", ao_vivo::VALOR_VIVO_DICA),
    ("ao_vivo.criado_pelo_jogo", ao_vivo::CRIADO_PELO_JOGO),
    ("ao_vivo.criado_aviso", ao_vivo::CRIADO_AVISO),
    ("ao_vivo.ver_molde", ao_vivo::VER_MOLDE),
    ("ao_vivo.outra_cena", ao_vivo::OUTRA_CENA),
    ("ao_vivo.aplicar_no_molde", ao_vivo::APLICAR_NO_MOLDE),
    ("ao_vivo.guardar_estado", ao_vivo::GUARDAR_ESTADO),
    ("ao_vivo.reiniciar_objeto", ao_vivo::REINICIAR_OBJETO),
    ("ao_vivo.reiniciar_cena", ao_vivo::REINICIAR_CENA),
    ("ao_vivo.script_atualizado", ao_vivo::SCRIPT_ATUALIZADO),
    ("ao_vivo.script_erro", ao_vivo::SCRIPT_ERRO),
    ("celular.ver", celular::VER),
    ("celular.ver.dica", celular::VER_DICA),
    ("celular.titulo", celular::TITULO),
    ("celular.instalar_player", celular::INSTALAR_PLAYER),
    ("celular.instalar.texto", celular::INSTALAR_TEXTO),
    ("celular.procurando", celular::PROCURANDO),
    ("celular.nenhum", celular::NENHUM),
    ("celular.abrir_emulador", celular::ABRIR_EMULADOR),
    ("celular.abrir_simulador", celular::ABRIR_SIMULADOR),
    ("celular.ajuda_usb", celular::AJUDA_USB),
    ("celular.wifi", celular::WIFI),
    ("celular.codigo", celular::CODIGO),
    ("celular.codigo_expira", celular::CODIGO_EXPIRA),
    ("celular.codigo_bloqueado", celular::CODIGO_BLOQUEADO),
    ("celular.enviando", celular::ENVIANDO),
    ("celular.conectado", celular::CONECTADO),
    ("celular.desconectar", celular::DESCONECTAR),
    ("celular.reiniciar", celular::REINICIAR),
    ("celular.parar", celular::PARAR),
    ("celular.parado", celular::PARADO),
    ("celular.fechar_emulador", celular::FECHAR_EMULADOR),
    ("celular.fechar_emulador.dica", celular::FECHAR_EMULADOR_DICA),
    ("celular.deixar_aberto", celular::DEIXAR_ABERTO),
    ("celular.abrindo_emulador", celular::ABRINDO_EMULADOR),
    ("celular.sem_emulador", celular::SEM_EMULADOR),
    ("celular.reiniciar_para_ver", celular::REINICIAR_PARA_VER),
    ("celular.nao_e_o_app", celular::NAO_E_O_APP),
    ("status.celular_conectado.dica", status::CELULAR_CONECTADO_DICA),
    ("celular.desconectou", celular::DESCONECTOU),
    ("celular.iphone_em_breve", celular::IPHONE_EM_BREVE),
    ("console.origem_celular", console::ORIGEM_CELULAR),
    ("cmd.ver_no_celular", cmd::VER_NO_CELULAR),
    ("cmd.parar_celular", cmd::PARAR_CELULAR),
    ("cmd.reiniciar_celular", cmd::REINICIAR_CELULAR),
    ("cmd.reiniciar_cena", cmd::REINICIAR_CENA),
    ("servicos.titulo", servicos::TITULO),
    ("servicos.dica", servicos::DICA),
    ("servicos.estado.desligado", servicos::ESTADO_DESLIGADO),
    ("servicos.estado.teste", servicos::ESTADO_TESTE),
    ("servicos.estado.pronto", servicos::ESTADO_PRONTO),
    ("servicos.estado.falta", servicos::ESTADO_FALTA),
    ("servicos.ver_guia", servicos::VER_GUIA),
    ("servicos.firebase", servicos::FIREBASE),
    ("servicos.firebase.arquivo_android", servicos::FIREBASE_ARQUIVO_ANDROID),
    ("servicos.firebase.arquivo_ios", servicos::FIREBASE_ARQUIVO_IOS),
    ("servicos.analytics", servicos::ANALYTICS),
    ("servicos.analytics.dica", servicos::ANALYTICS_DICA),
    ("servicos.crashlytics", servicos::CRASHLYTICS),
    ("servicos.crashlytics.dica", servicos::CRASHLYTICS_DICA),
    ("servicos.remote", servicos::REMOTE),
    ("servicos.remote.dica", servicos::REMOTE_DICA),
    ("servicos.remote.padroes", servicos::REMOTE_PADROES),
    ("servicos.remote.add", servicos::REMOTE_ADD),
    ("servicos.push", servicos::PUSH),
    ("servicos.push.local", servicos::PUSH_LOCAL),
    ("servicos.push.remoto", servicos::PUSH_REMOTO),
    ("servicos.anuncios", servicos::ANUNCIOS),
    ("servicos.anuncios.id_app", servicos::ANUNCIOS_ID_APP),
    ("servicos.anuncios.banner", servicos::ANUNCIOS_BANNER),
    ("servicos.anuncios.intersticial", servicos::ANUNCIOS_INTERSTICIAL),
    ("servicos.anuncios.premiado", servicos::ANUNCIOS_PREMIADO),
    ("servicos.anuncios.teste_aviso", servicos::ANUNCIOS_TESTE_AVISO),
    ("servicos.consentimento", servicos::CONSENTIMENTO),
    ("servicos.consentimento.dica", servicos::CONSENTIMENTO_DICA),
    ("servicos.compras", servicos::COMPRAS),
    ("servicos.compras.produto", servicos::COMPRAS_PRODUTO),
    ("servicos.compras.id", servicos::COMPRAS_ID),
    ("servicos.compras.tipo.consumivel", servicos::COMPRAS_TIPO_CONSUMIVEL),
    ("servicos.compras.tipo.permanente", servicos::COMPRAS_TIPO_PERMANENTE),
    ("servicos.compras.add", servicos::COMPRAS_ADD),
    ("servicos.compras.loja_teste", servicos::COMPRAS_LOJA_TESTE),
    ("servicos.login", servicos::LOGIN),
    ("servicos.login.google", servicos::LOGIN_GOOGLE),
    ("servicos.login.apple", servicos::LOGIN_APPLE),
    ("servicos.login.google_web", servicos::LOGIN_GOOGLE_WEB),
    ("servicos.login.google_ios", servicos::LOGIN_GOOGLE_IOS),
    ("servicos.login.apple_obrigatorio", servicos::LOGIN_APPLE_OBRIGATORIO),
    ("servicos.login.apagar_conta", servicos::LOGIN_APAGAR_CONTA),
    ("proj.assinatura", proj::ASSINATURA),
    ("proj.assinatura.dica", proj::ASSINATURA_DICA),
    ("proj.assinatura.android_chave", proj::ASSINATURA_ANDROID_CHAVE),
    ("proj.assinatura.android_alias", proj::ASSINATURA_ANDROID_ALIAS),
    ("proj.assinatura.android_senha", proj::ASSINATURA_ANDROID_SENHA),
    ("proj.assinatura.senha_guardada", proj::ASSINATURA_SENHA_GUARDADA),
    ("proj.assinatura.senha_falta", proj::ASSINATURA_SENHA_FALTA),
    ("proj.assinatura.android_senha_dica", proj::ASSINATURA_ANDROID_SENHA_DICA),
    ("proj.assinatura.so_neste_mac", proj::ASSINATURA_SO_NESTE_MAC),
    ("proj.assinatura.jks_dentro_do_projeto", proj::ASSINATURA_JKS_DENTRO_DO_PROJETO),
    ("proj.assinatura.apple_time", proj::ASSINATURA_APPLE_TIME),
    ("proj.assinatura.apple_envio", proj::ASSINATURA_APPLE_ENVIO),
    ("proj.assinatura.apple_chave", proj::ASSINATURA_APPLE_CHAVE),
    ("proj.assinatura.apple_issuer", proj::ASSINATURA_APPLE_ISSUER),
    ("proj.assinatura.apple_key_id", proj::ASSINATURA_APPLE_KEY_ID),
    ("proj.assinatura.fora_do_projeto", proj::ASSINATURA_FORA_DO_PROJETO),
    ("barra.gerar_app.android_loja", barra::GERAR_APP_ANDROID_LOJA),
    ("barra.gerar_app.iphone_aparelho", barra::GERAR_APP_IPHONE_APARELHO),
    ("barra.gerar_app.iphone_loja", barra::GERAR_APP_IPHONE_LOJA),
    ("campo.animation_speed", campo::ANIMATION_SPEED),
    ("campo.columns", campo::COLUMNS),
    ("campo.rows", campo::ROWS),
    ("campo.fps", campo::FPS),
    ("campo.animations", campo::ANIMATIONS),
    ("campo.name", campo::NAME),
    ("campo.from", campo::FROM),
    ("campo.to_frame", campo::TO_FRAME),
    ("campo.pixel_art", campo::PIXEL_ART),
    ("campo.sem_animacao", campo::SEM_ANIMACAO),
    ("campo.flip_x", campo::FLIP_X),
    ("campo.flip_y", campo::FLIP_Y),
    ("comp.tilemap", comp::TILEMAP),
    ("campo.tile_size", campo::TILE_SIZE),
    ("campo.map", campo::MAP),
    ("campo.solid_tiles", campo::SOLID_TILES),
    ("comp.nav_agent", comp::NAV_AGENT),
    ("campo.agent_radius", campo::AGENT_RADIUS),
    ("campo.agent_height", campo::AGENT_HEIGHT),
    ("campo.stop_distance", campo::STOP_DISTANCE),
    ("campo.max_climb", campo::MAX_CLIMB),
    ("campo.max_slope", campo::MAX_SLOPE),
    ("campo.turn", campo::TURN),
    ("comp.terrain", comp::TERRAIN),
    ("campo.heightmap", campo::HEIGHTMAP),
    ("campo.max_height", campo::MAX_HEIGHT),
    ("campo.layers", campo::LAYERS),
    ("campo.splatmap", campo::SPLATMAP),
    ("campo.texture_scale", campo::TEXTURE_SCALE),
    ("comp.lod", comp::LOD),
    ("campo.lod_levels", campo::LOD_LEVELS),
    ("campo.lod_distance", campo::LOD_DISTANCE),
    ("comp.image", comp::IMAGE),
    ("campo.slice", campo::SLICE),
    ("comp.panel", comp::PANEL),
    ("campo.corner_radius", campo::CORNER_RADIUS),
    ("campo.padding", campo::PADDING),
    ("campo.block_touch", campo::BLOCK_TOUCH),
    ("comp.list", comp::LIST),
    ("campo.items", campo::ITEMS),
    ("campo.item_height", campo::ITEM_HEIGHT),
    ("campo.spacing", campo::SPACING),
    ("comp.input", comp::INPUT),
    ("campo.placeholder", campo::PLACEHOLDER),
    ("campo.max_chars", campo::MAX_CHARS),
    ("campo.keyboard", campo::KEYBOARD),
    ("opcao.teclado_texto", opcao::TECLADO_TEXTO),
    ("opcao.teclado_numero", opcao::TECLADO_NUMERO),
    ("opcao.vibra_leve", opcao::VIBRA_LEVE),
    ("opcao.vibra_media", opcao::VIBRA_MEDIA),
    ("opcao.vibra_forte", opcao::VIBRA_FORTE),
    ("campo.opacity", campo::OPACITY),
    ("campo.main_language", campo::MAIN_LANGUAGE),
    ("opcao.idioma_pt", opcao::IDIOMA_PT),
    ("opcao.idioma_en", opcao::IDIOMA_EN),
    ("opcao.idioma_es", opcao::IDIOMA_ES),
    ("add.imagem", add::IMAGEM),
    ("add.painel", add::PAINEL),
    ("add.lista", add::LISTA),
    ("add.campo_texto", add::CAMPO_TEXTO),
    ("add.sprite_animado", add::SPRITE_ANIMADO),
    ("add.mapa_blocos", add::MAPA_BLOCOS),
    ("add.terreno", add::TERRENO),
    ("add.grupo.dois_d", add::GRUPO_DOIS_D),
    ("add.grupo.mundo", add::GRUPO_MUNDO),
    ("pincel.titulo", pincel::TITULO),
    ("pincel.pintar", pincel::PINTAR),
    ("pincel.apagar", pincel::APAGAR),
    ("pincel.preencher", pincel::PREENCHER),
    ("pincel.dica", pincel::DICA),
    ("pincel.sem_tileset", pincel::SEM_TILESET),
    ("cena.ver_caminhos", cena::VER_CAMINHOS),
    ("cena.calculando_caminhos", cena::CALCULANDO_CAMINHOS),
    ("cmd.ver_caminhos", cmd::VER_CAMINHOS),
    ("jogo.montar.dica", jogo::MONTAR_DICA),
    ("jogo.montar.encaixe", jogo::MONTAR_ENCAIXE),
    ("console.vibrou", console::VIBROU),
    ("jogo.idioma", jogo::IDIOMA),
    ("jogo.idioma.dica", jogo::IDIOMA_DICA),
    ("insp.texto_chave.dica", insp::TEXTO_CHAVE_DICA),
    ("insp.texto_chave.mostrando", insp::TEXTO_CHAVE_MOSTRANDO),
    ("idiomas.titulo", idiomas::TITULO),
    ("idiomas.adicionar", idiomas::ADICIONAR),
    ("idiomas.faltam_um", idiomas::FALTAM_UM),
    ("idiomas.faltam_varios", idiomas::FALTAM_VARIOS),
    ("idiomas.completo", idiomas::COMPLETO),
    ("idiomas.pedir_ia", idiomas::PEDIR_IA),
    ("console.musica", console::MUSICA),
    ("problema.heightmap_missing", problema::HEIGHTMAP_MISSING),
    ("conserto.heightmap_missing", conserto::HEIGHTMAP_MISSING),
    ("problema.nav_no_ground", problema::NAV_NO_GROUND),
    ("conserto.nav_no_ground", conserto::NAV_NO_GROUND),
    ("problema.lod_without_model", problema::LOD_WITHOUT_MODEL),
    ("conserto.lod_without_model", conserto::LOD_WITHOUT_MODEL),
    ("problema.unknown_animation", problema::UNKNOWN_ANIMATION),
    ("conserto.unknown_animation", conserto::UNKNOWN_ANIMATION),
    ("problema.tilemap_value", problema::TILEMAP_VALUE),
    ("conserto.tilemap_value", conserto::TILEMAP_VALUE),
    ("problema.tilemap_letter", problema::TILEMAP_LETTER),
    ("conserto.tilemap_letter", conserto::TILEMAP_LETTER),
    ("problema.tilemap_size", problema::TILEMAP_SIZE),
    ("conserto.tilemap_size", conserto::TILEMAP_SIZE),
    ("problema.tilemap_alone", problema::TILEMAP_ALONE),
    ("conserto.tilemap_alone", conserto::TILEMAP_ALONE),
    ("problema.tilemap_collider", problema::TILEMAP_COLLIDER),
    ("conserto.tilemap_collider", conserto::TILEMAP_COLLIDER),
    ("problema.nav_value", problema::NAV_VALUE),
    ("conserto.nav_value", conserto::NAV_VALUE),
    ("problema.nav_child", problema::NAV_CHILD),
    ("conserto.nav_child", conserto::NAV_CHILD),
    ("problema.nav_static", problema::NAV_STATIC),
    ("conserto.nav_static", conserto::NAV_STATIC),
    ("problema.translation_missing", problema::TRANSLATION_MISSING),
    ("conserto.translation_missing", conserto::TRANSLATION_MISSING),
    ("problema.translation_unknown_key", problema::TRANSLATION_UNKNOWN_KEY),
    ("conserto.translation_unknown_key", conserto::TRANSLATION_UNKNOWN_KEY),
    ("campo.time_of_day", campo::TIME_OF_DAY),
    ("campo.sky", campo::SKY),
    ("opcao.gradient", opcao::GRADIENT),
    ("opcao.atmosphere", opcao::ATMOSPHERE),
    ("campo.fog_start", campo::FOG_START),
    ("campo.fog_color", campo::FOG_COLOR),
    ("campo.ambient_from_sky", campo::AMBIENT_FROM_SKY),
    ("campo.flicker", campo::FLICKER),
    ("opcao.none", opcao::NONE),
    ("opcao.torch", opcao::TORCH),
    ("opcao.pulse", opcao::PULSE),
    ("opcao.broken", opcao::BROKEN),
    ("opcao.siren", opcao::SIREN),
    ("campo.flicker_speed", campo::FLICKER_SPEED),
    ("campo.flicker_amount", campo::FLICKER_AMOUNT),
    ("campo.flicker_offset", campo::FLICKER_OFFSET),
    ("campo.target", campo::TARGET),
    ("campo.day_seconds", campo::DAY_SECONDS),
    ("campo.horizon_color", campo::HORIZON_COLOR),
    ("insp.dica_sol", insp::DICA_SOL),
    ("insp.dica_sol_hora", insp::DICA_SOL_HORA),
    ("comp.visual", comp::VISUAL),
    ("campo.preset", campo::PRESET),
    ("opcao.dia", opcao::DIA),
    ("opcao.fim_de_tarde", opcao::FIM_DE_TARDE),
    ("opcao.por_do_sol", opcao::POR_DO_SOL),
    ("opcao.noite", opcao::NOITE),
    ("opcao.retro", opcao::RETRO),
    ("opcao.proprio", opcao::PROPRIO),
    ("insp.estilo.mudado", insp::ESTILO_MUDADO),
    ("campo.tonemapping", campo::TONEMAPPING),
    ("opcao.neutral", opcao::NEUTRAL),
    ("opcao.aces", opcao::ACES),
    ("opcao.agx", opcao::AGX),
    ("opcao.film", opcao::FILM),
    ("opcao.blender", opcao::BLENDER),
    ("opcao.reinhard", opcao::REINHARD),
    ("campo.exposure", campo::EXPOSURE),
    ("campo.bloom_intensity", campo::BLOOM_INTENSITY),
    ("campo.bloom_threshold", campo::BLOOM_THRESHOLD),
    ("campo.saturation", campo::SATURATION),
    ("campo.contrast", campo::CONTRAST),
    ("campo.temperature", campo::TEMPERATURE),
    ("campo.vignette", campo::VIGNETTE),
    ("campo.chromatic_aberration", campo::CHROMATIC_ABERRATION),
    ("campo.depth_of_field", campo::DEPTH_OF_FIELD),
    ("campo.focus_distance", campo::FOCUS_DISTANCE),
    ("campo.quality", campo::QUALITY),
    ("opcao.low", opcao::LOW),
    ("opcao.medium", opcao::MEDIUM),
    ("opcao.high", opcao::HIGH),
    ("campo.dead_zone", campo::DEAD_ZONE),
    ("comp.camera_rig", comp::CAMERA_RIG),
    ("campo.smooth", campo::SMOOTH),
    ("campo.behind", campo::BEHIND),
    ("campo.turn_smooth", campo::TURN_SMOOTH),
    ("campo.lean", campo::LEAN),
    ("campo.player_orbit", campo::PLAYER_ORBIT),
    ("campo.look_action", campo::LOOK_ACTION),
    ("campo.recenter", campo::RECENTER),
    ("campo.auto_focus", campo::AUTO_FOCUS),
    ("campo.focus", campo::FOCUS),
    ("campo.collide_camera", campo::COLLIDE_CAMERA),
    ("campo.look_height", campo::LOOK_HEIGHT),
    ("campo.look_smooth", campo::LOOK_SMOOTH),
    ("campo.fade_in", campo::FADE_IN),
    ("campo.look_ahead", campo::LOOK_AHEAD),
    ("campo.look_at", campo::LOOK_AT),
    ("campo.blend_time", campo::BLEND_TIME),
    ("comp.camera_rail", comp::CAMERA_RAIL),
    ("campo.points", campo::POINTS),
    ("campo.duration", campo::DURATION),
    ("campo.autoplay", campo::AUTOPLAY),
    ("comp.timeline", comp::TIMELINE),
    ("campo.tracks", campo::TRACKS),
    ("campo.field", campo::FIELD),
    ("campo.keys", campo::KEYS),
    ("campo.time", campo::TIME),
    ("campo.curve", campo::CURVE),
    ("campo.clips", campo::CLIPS),
    ("campo.once", campo::ONCE),
    ("campo.fade", campo::FADE),
    ("opcao.position", opcao::POSITION),
    ("opcao.rotation", opcao::ROTATION),
    ("opcao.scale", opcao::SCALE),
    ("opcao.color", opcao::COLOR),
    ("opcao.intensity", opcao::INTENSITY),
    ("opcao.alpha_trilha", opcao::ALPHA_TRILHA),
    ("opcao.linear", opcao::LINEAR),
    ("opcao.smooth", opcao::SMOOTH),
    ("opcao.in", opcao::IN),
    ("opcao.out", opcao::OUT),
    ("opcao.in_out", opcao::IN_OUT),
    ("opcao.cubic_in", opcao::CUBIC_IN),
    ("opcao.cubic_out", opcao::CUBIC_OUT),
    ("opcao.cubic_in_out", opcao::CUBIC_IN_OUT),
    ("opcao.back_in", opcao::BACK_IN),
    ("opcao.back", opcao::BACK),
    ("opcao.back_in_out", opcao::BACK_IN_OUT),
    ("opcao.elastic_in", opcao::ELASTIC_IN),
    ("opcao.elastic", opcao::ELASTIC),
    ("opcao.bounce_in", opcao::BOUNCE_IN),
    ("opcao.bounce", opcao::BOUNCE),
    ("timeline.titulo", timeline::TITULO),
    ("timeline.nova", timeline::NOVA),
    ("timeline.tocar", timeline::TOCAR),
    ("timeline.pausar", timeline::PAUSAR),
    ("timeline.marcar", timeline::MARCAR),
    ("timeline.apagar_marca", timeline::APAGAR_MARCA),
    ("timeline.vazia", timeline::VAZIA),
    ("timeline.dica", timeline::DICA),
    ("timeline.tempo", timeline::TEMPO),
    ("opcao.fire", opcao::FIRE),
    ("opcao.smoke", opcao::SMOKE),
    ("opcao.sparks", opcao::SPARKS),
    ("opcao.dust", opcao::DUST),
    ("opcao.rain", opcao::RAIN),
    ("opcao.explosion", opcao::EXPLOSION),
    ("opcao.water", opcao::WATER),
    ("opcao.tire_smoke", opcao::TIRE_SMOKE),
    ("opcao.impact", opcao::IMPACT),
    ("opcao.muzzle_flash", opcao::MUZZLE_FLASH),
    ("opcao.sparkle", opcao::SPARKLE),
    ("opcao.magic", opcao::MAGIC),
    ("opcao.heal", opcao::HEAL),
    ("opcao.snow", opcao::SNOW),
    ("opcao.leaves", opcao::LEAVES),
    ("opcao.fireflies", opcao::FIREFLIES),
    ("opcao.mist", opcao::MIST),
    ("opcao.exhaust", opcao::EXHAUST),
    ("opcao.ring", opcao::RING),
    ("campo.wind", campo::WIND),
    ("campo.max_particles", campo::MAX_PARTICLES),
    ("campo.burst", campo::BURST),
    ("campo.color_end", campo::COLOR_END),
    ("campo.hit_ground", campo::HIT_GROUND),
    ("campo.color_mid", campo::COLOR_MID),
    ("campo.turbulence", campo::TURBULENCE),
    ("campo.light", campo::LIGHT),
    ("opcao.soft", opcao::SOFT),
    ("campo.drag", campo::DRAG),
    ("campo.area", campo::AREA),
    ("campo.blend", campo::BLEND),
    ("campo.stretch", campo::STRETCH),
    ("campo.radius", campo::RADIUS),
    ("opcao.add", opcao::ADD),
    ("opcao.alpha", opcao::ALPHA),
    ("opcao.point_forma", opcao::POINT_FORMA),
    ("add.grupo.efeitos", add::GRUPO_EFEITOS),
    ("add.fogo", add::FOGO),
    ("add.fumaca", add::FUMACA),
    ("add.chuva", add::CHUVA),
    ("add.explosao", add::EXPLOSAO),
    ("add.tocha", add::TOCHA),
    ("add.trilho_camera", add::TRILHO_CAMERA),
    ("insp.estilo.aplicar", insp::ESTILO_APLICAR),
    ("insp.estilo.dica", insp::ESTILO_DICA),
    ("insp.avancado", insp::AVANCADO),
    ("insp.previa_objeto", insp::PREVIA_OBJETO),
    ("insp.previa_objeto.dica", insp::PREVIA_OBJETO_DICA),
    ("cena.previa", cena::PREVIA),
    ("cena.previa.dica", cena::PREVIA_DICA),
    ("cena.ver_pela_camera", cena::VER_PELA_CAMERA),
    ("cena.dica_trilho", cena::DICA_TRILHO),
    ("cmd.previa", cmd::PREVIA),
    ("insp.custo", insp::CUSTO),
    ("insp.custo.alto", insp::CUSTO_ALTO),
    ("problema.particles_heavy", problema::PARTICLES_HEAVY),
    ("conserto.particles_heavy", conserto::PARTICLES_HEAVY),
    ("problema.rail_points", problema::RAIL_POINTS),
    ("conserto.rail_points", conserto::RAIL_POINTS),
    ("problema.rail_duration", problema::RAIL_DURATION),
    ("conserto.rail_duration", conserto::RAIL_DURATION),
    ("problema.rig_without_camera", problema::RIG_WITHOUT_CAMERA),
    ("conserto.rig_without_camera", conserto::RIG_WITHOUT_CAMERA),
    ("problema.rig_bounds", problema::RIG_BOUNDS),
    ("conserto.rig_bounds", conserto::RIG_BOUNDS),
    ("problema.timeline_value", problema::TIMELINE_VALUE),
    ("conserto.timeline_value", conserto::TIMELINE_VALUE),
    ("problema.visual_no_camera", problema::VISUAL_NO_CAMERA),
    ("conserto.visual_no_camera", conserto::VISUAL_NO_CAMERA),
    ("importar.solte", importar::SOLTE),
    ("importar.trazendo", importar::TRAZENDO),
    ("importar.convertendo", importar::CONVERTENDO),
    ("importar.pronto", importar::PRONTO),
    ("importar.pronto_varios", importar::PRONTO_VARIOS),
    ("importar.na_cena", importar::NA_CENA),
    ("importar.nao_suportado", importar::NAO_SUPORTADO),
    ("importar.em_breve", importar::EM_BREVE),
    ("importar.erro", importar::ERRO),
    ("importar.juntar", importar::JUNTAR),
    ("importar.juntar_dica", importar::JUNTAR_DICA),
    ("importar.juntar_sim", importar::JUNTAR_SIM),
    ("importar.juntar_nao", importar::JUNTAR_NAO),
];


/// Troca cada `{nome}` do texto pelo valor: `preencher(status::FPS, &[("n", &60)])`.
pub fn preencher(texto: &str, valores: &[(&str, &dyn std::fmt::Display)]) -> String {
    let mut t = texto.to_string();
    for (k, v) in valores { t = t.replace(&format!("{{{k}}}"), &v.to_string()); }
    t
}
/// Escolhe a forma `_um` ou `_varios` pela quantidade.
pub fn plural<'a>(n: usize, um: &'a str, varios: &'a str) -> &'a str { if n == 1 { um } else { varios } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn igual_ao_catalogo() {
        let doc = include_str!("../../../../docs/TEXTOS.md");
        let linhas: Vec<(String, String)> = doc.lines().filter_map(|l| {
            let r = l.strip_prefix("| `")?;
            let (k, resto) = r.split_once("` | ")?;
            let t = resto.split(" |").next()?.trim().replace("\\n", "\n");
            k.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.').then(|| (k.to_string(), t))
        }).collect();
        let gerado: Vec<(String, String)> = TODOS.iter().map(|(k, t)| (k.to_string(), t.to_string())).collect();
        assert_eq!(gerado, linhas, "docs/TEXTOS.md mudou: rode python3 crates/forja_editor/gerar_textos.py");
    }
    #[test]
    fn preenche_e_escolhe_plural() {
        assert_eq!(preencher("{cena} · {n} objetos", &[("cena", &"main"), ("n", &3)]), "main · 3 objetos");
        assert_eq!(plural(1, "um", "varios"), "um");
    }
    #[test]
    fn quebra_de_linha_do_catalogo_vira_quebra_de_verdade() {
        assert!(codigo::NOVO_SCRIPT_MODELO.contains("\nfn on_start()"));
        assert!(!codigo::NOVO_SCRIPT_MODELO.contains("\\n"));
    }
}
