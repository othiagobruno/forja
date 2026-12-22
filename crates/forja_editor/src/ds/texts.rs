//! Textos da interface, gerados de docs/TEXTS.md e docs/TEXTS_EN.md por crates/forja_editor/generate_texts.py.
//! Nao edite a mao: mude o catalogo (Lara) e rode o script. `{nome}` e trocado por `preencher`.
// O catalogo cobre todas as telas; cada tela passa a usar o seu texto conforme e refeita.
#![allow(dead_code)]

pub mod aba {
    use super::Txt;
    /// `aba.cena`
    pub const CENA: Txt = Txt(["Cena", "Scene"]);
    /// `aba.jogo`
    pub const JOGO: Txt = Txt(["Jogo", "Game"]);
    /// `aba.nao_salvo.dica`
    pub const NAO_SALVO_DICA: Txt = Txt(["Mudanças não salvas", "Unsaved changes"]);
}

pub mod add {
    use super::Txt;
    /// `add.caixa`
    pub const CAIXA: Txt = Txt(["Caixa", "Caixa"]);
    /// `add.esfera`
    pub const ESFERA: Txt = Txt(["Esfera", "Esfera"]);
    /// `add.capsula`
    pub const CAPSULA: Txt = Txt(["Personagem (cápsula)", "Personagem (cápsula)"]);
    /// `add.cilindro`
    pub const CILINDRO: Txt = Txt(["Cilindro", "Cilindro"]);
    /// `add.chao`
    pub const CHAO: Txt = Txt(["Chão", "Chão"]);
    /// `add.sol`
    pub const SOL: Txt = Txt(["Sol", "Sol"]);
    /// `add.lampada`
    pub const LAMPADA: Txt = Txt(["Lâmpada", "Lâmpada"]);
    /// `add.camera`
    pub const CAMERA: Txt = Txt(["Câmera", "Câmera"]);
    /// `add.particulas`
    pub const PARTICULAS: Txt = Txt(["Partículas", "Partículas"]);
    /// `add.texto`
    pub const TEXTO: Txt = Txt(["Texto na tela", "Texto na tela"]);
    /// `add.botao`
    pub const BOTAO: Txt = Txt(["Botão na tela", "Botão na tela"]);
    /// `add.joystick`
    pub const JOYSTICK: Txt = Txt(["Joystick", "Joystick"]);
    /// `add.barra`
    pub const BARRA: Txt = Txt(["Barra de vida", "Barra de vida"]);
    /// `add.vazio`
    pub const VAZIO: Txt = Txt(["Objeto vazio", "Objeto vazio"]);
    /// `add.grupo.formas`
    pub const GRUPO_FORMAS: Txt = Txt(["Formas", "Formas"]);
    /// `add.grupo.luz_camera`
    pub const GRUPO_LUZ_CAMERA: Txt = Txt(["Luz e câmera", "Luz e câmera"]);
    /// `add.grupo.interface`
    pub const GRUPO_INTERFACE: Txt = Txt(["Interface", "Interface"]);
    /// `add.imagem`
    pub const IMAGEM: Txt = Txt(["Imagem na tela", "Screen image"]);
    /// `add.painel`
    pub const PAINEL: Txt = Txt(["Painel", "Panel"]);
    /// `add.lista`
    pub const LISTA: Txt = Txt(["Lista com rolagem", "Scrolling list"]);
    /// `add.campo_texto`
    pub const CAMPO_TEXTO: Txt = Txt(["Campo de texto", "Text field"]);
    /// `add.sprite_animado`
    pub const SPRITE_ANIMADO: Txt = Txt(["Personagem 2D", "2D character"]);
    /// `add.mapa_blocos`
    pub const MAPA_BLOCOS: Txt = Txt(["Mapa de blocos", "Tile map"]);
    /// `add.terreno`
    pub const TERRENO: Txt = Txt(["Terreno", "Terrain"]);
    /// `add.grupo.dois_d`
    pub const GRUPO_DOIS_D: Txt = Txt(["2D", "2D"]);
    /// `add.grupo.mundo`
    pub const GRUPO_MUNDO: Txt = Txt(["Mundo", "World"]);
    /// `add.grupo.efeitos`
    pub const GRUPO_EFEITOS: Txt = Txt(["Efeitos", "Efeitos"]);
    /// `add.fogo`
    pub const FOGO: Txt = Txt(["Fogo", "Fogo"]);
    /// `add.fumaca`
    pub const FUMACA: Txt = Txt(["Fumaça", "Fumaça"]);
    /// `add.chuva`
    pub const CHUVA: Txt = Txt(["Chuva", "Chuva"]);
    /// `add.explosao`
    pub const EXPLOSAO: Txt = Txt(["Explosão", "Explosão"]);
    /// `add.tocha`
    pub const TOCHA: Txt = Txt(["Tocha", "Tocha"]);
    /// `add.trilho_camera`
    pub const TRILHO_CAMERA: Txt = Txt(["Trilho de câmera", "Trilho de câmera"]);
    /// `add.modelo_texto`
    pub const MODELO_TEXTO: Txt = Txt(["Modelo para moldar", "Model to shape"]);
}

pub mod ao_vivo {
    use super::Txt;
    /// `ao_vivo.primeira_vez`
    pub const PRIMEIRA_VEZ: Txt = Txt(["Você pode editar com o jogo rodando. O que você e a IA mudarem fica salvo; o que o jogo mexer sozinho, não.", "Você pode editar com o jogo rodando. O que você e a IA mudarem fica salvo; o que o jogo mexer sozinho, não."]);
    /// `ao_vivo.valor_vivo.dica`
    pub const VALOR_VIVO_DICA: Txt = Txt(["Valor ao vivo no jogo", "Valor ao vivo no jogo"]);
    /// `ao_vivo.criado_pelo_jogo`
    pub const CRIADO_PELO_JOGO: Txt = Txt(["criado pelo jogo", "criado pelo jogo"]);
    /// `ao_vivo.criado_aviso`
    pub const CRIADO_AVISO: Txt = Txt(["Este objeto foi criado pelo jogo e some ao parar. Para mudar todos, edite o molde.", "Este objeto foi criado pelo jogo e some ao parar. Para mudar todos, edite o molde."]);
    /// `ao_vivo.ver_molde`
    pub const VER_MOLDE: Txt = Txt(["Ver o molde", "Ver o molde"]);
    /// `ao_vivo.outra_cena`
    pub const OUTRA_CENA: Txt = Txt(["O jogo está em outra cena. O que você mudar aqui vale na próxima vez que ela abrir.", "O jogo está em outra cena. O que você mudar aqui vale na próxima vez que ela abrir."]);
    /// `ao_vivo.aplicar_no_molde`
    pub const APLICAR_NO_MOLDE: Txt = Txt(["Aplicar no molde", "Aplicar no molde"]);
    /// `ao_vivo.guardar_estado`
    pub const GUARDAR_ESTADO: Txt = Txt(["Guardar posição atual na cena", "Guardar posição atual na cena"]);
    /// `ao_vivo.reiniciar_objeto`
    pub const REINICIAR_OBJETO: Txt = Txt(["Reiniciar este objeto", "Reiniciar este objeto"]);
    /// `ao_vivo.reiniciar_cena`
    pub const REINICIAR_CENA: Txt = Txt(["Reiniciar a cena", "Reiniciar a cena"]);
    /// `ao_vivo.script_atualizado`
    pub const SCRIPT_ATUALIZADO: Txt = Txt(["{arquivo} atualizado no jogo", "{arquivo} atualizado no jogo"]);
    /// `ao_vivo.script_erro`
    pub const SCRIPT_ERRO: Txt = Txt(["{arquivo} tem um erro. O jogo continua com a versão anterior.", "{arquivo} tem um erro. O jogo continua com a versão anterior."]);
}

pub mod app {
    use super::Txt;
    /// `app.nome`
    pub const NOME: Txt = Txt(["Forja", "Forja"]);
    /// `app.slogan`
    pub const SLOGAN: Txt = Txt(["Crie jogos de celular junto com a sua IA", "Make mobile games together with your AI"]);
}

pub mod arquivos {
    use super::Txt;
    /// `arquivos.titulo`
    pub const TITULO: Txt = Txt(["Arquivos", "Arquivos"]);
    /// `arquivos.novo_script`
    pub const NOVO_SCRIPT: Txt = Txt(["Novo script…", "Novo script…"]);
    /// `arquivos.nova_cena`
    pub const NOVA_CENA: Txt = Txt(["Nova cena…", "Nova cena…"]);
    /// `arquivos.mostrar_finder`
    pub const MOSTRAR_FINDER: Txt = Txt(["Mostrar no Finder", "Mostrar no Finder"]);
    /// `arquivos.excluir`
    pub const EXCLUIR: Txt = Txt(["Mover para a lixeira", "Mover para a lixeira"]);
    /// `arquivos.excluido`
    pub const EXCLUIDO: Txt = Txt(["{arquivo} movido para a lixeira", "{arquivo} movido para a lixeira"]);
    /// `arquivos.vazio`
    pub const VAZIO: Txt = Txt(["Nenhum arquivo ainda. Crie um script ou peça para a IA.", "Nenhum arquivo ainda. Crie um script ou peça para a IA."]);
}

pub mod atalhos {
    use super::Txt;
    /// `atalhos.titulo`
    pub const TITULO: Txt = Txt(["Atalhos", "Shortcuts"]);
}

pub mod atividade {
    use super::Txt;
    /// `atividade.hierarquia`
    pub const HIERARQUIA: Txt = Txt(["Hierarquia", "Hierarquia"]);
    /// `atividade.arquivos`
    pub const ARQUIVOS: Txt = Txt(["Arquivos", "Arquivos"]);
    /// `atividade.buscar`
    pub const BUSCAR: Txt = Txt(["Buscar", "Buscar"]);
}

pub mod barra {
    use super::Txt;
    /// `barra.projeto.abrir_outro`
    pub const PROJETO_ABRIR_OUTRO: Txt = Txt(["Abrir outro projeto…", "Open another project…"]);
    /// `barra.projeto.configuracoes`
    pub const PROJETO_CONFIGURACOES: Txt = Txt(["Configurações do projeto…", "Project settings…"]);
    /// `barra.projeto.tela_inicial`
    pub const PROJETO_TELA_INICIAL: Txt = Txt(["Voltar à tela inicial", "Back to start screen"]);
    /// `barra.cena`
    pub const CENA: Txt = Txt(["Cena: {nome}", "Scene: {nome}"]);
    /// `barra.cena.nova`
    pub const CENA_NOVA: Txt = Txt(["Nova cena…", "New scene…"]);
    /// `barra.cena.nova.titulo`
    pub const CENA_NOVA_TITULO: Txt = Txt(["Nome da nova cena", "Name of the new scene"]);
    /// `barra.desfazer.dica`
    pub const DESFAZER_DICA: Txt = Txt(["Desfazer (⌘Z). Também desfaz o que a IA mudou", "Undo (⌘Z). Also undoes what the AI changed"]);
    /// `barra.refazer.dica`
    pub const REFAZER_DICA: Txt = Txt(["Refazer (⇧⌘Z)", "Redo (⇧⌘Z)"]);
    /// `barra.jogar`
    pub const JOGAR: Txt = Txt(["Jogar", "Play"]);
    /// `barra.pausar`
    pub const PAUSAR: Txt = Txt(["Pausar", "Pause"]);
    /// `barra.continuar`
    pub const CONTINUAR: Txt = Txt(["Continuar", "Resume"]);
    /// `barra.parar`
    pub const PARAR: Txt = Txt(["Parar", "Stop"]);
    /// `barra.gerar_app`
    pub const GERAR_APP: Txt = Txt(["Gerar app", "Build app"]);
    /// `barra.gerar_app.android`
    pub const GERAR_APP_ANDROID: Txt = Txt(["Android (APK de teste)", "Android (test APK)"]);
    /// `barra.gerar_app.ios`
    pub const GERAR_APP_IOS: Txt = Txt(["iPhone (simulador)", "iPhone (simulator)"]);
    /// `barra.ia`
    pub const IA: Txt = Txt(["IA", "AI"]);
    /// `barra.jogar.dica`
    pub const JOGAR_DICA: Txt = Txt(["Jogar (⌘P)", "Play (⌘P)"]);
    /// `barra.pausar.dica`
    pub const PAUSAR_DICA: Txt = Txt(["Pausar (⌘⇧P)", "Pause (⌘⇧P)"]);
    /// `barra.continuar.dica`
    pub const CONTINUAR_DICA: Txt = Txt(["Continuar (⌘⇧P)", "Resume (⌘⇧P)"]);
    /// `barra.parar.dica`
    pub const PARAR_DICA: Txt = Txt(["Parar (⌘P)", "Stop (⌘P)"]);
    /// `barra.trilha.projeto.dica`
    pub const TRILHA_PROJETO_DICA: Txt = Txt(["Projeto: abrir outro, configurações, tela inicial", "Project: open another, settings, start screen"]);
    /// `barra.trilha.cena.dica`
    pub const TRILHA_CENA_DICA: Txt = Txt(["Trocar de cena", "Switch scene"]);
    /// `barra.prefs.dica`
    pub const PREFS_DICA: Txt = Txt(["Preferências (⌘,)", "Preferences (⌘,)"]);
    /// `barra.som.silenciar.dica`
    pub const SOM_SILENCIAR_DICA: Txt = Txt(["Silenciar o jogo (só no editor)", "Mute the game (editor only)"]);
    /// `barra.som.ligar.dica`
    pub const SOM_LIGAR_DICA: Txt = Txt(["Ligar o som do jogo (só no editor)", "Unmute the game (editor only)"]);
    /// `barra.gerar_app.android_loja`
    pub const GERAR_APP_ANDROID_LOJA: Txt = Txt(["Android para a loja (AAB)", "Android for the store (AAB)"]);
    /// `barra.gerar_app.iphone_aparelho`
    pub const GERAR_APP_IPHONE_APARELHO: Txt = Txt(["iPhone de verdade", "Real iPhone"]);
    /// `barra.gerar_app.iphone_loja`
    pub const GERAR_APP_IPHONE_LOJA: Txt = Txt(["iPhone para a loja (TestFlight)", "iPhone for the store (TestFlight)"]);
    /// `barra.gerar_app.publicar`
    pub const GERAR_APP_PUBLICAR: Txt = Txt(["Publicar nas lojas…", "Publish to the stores…"]);
}

pub mod build {
    use super::Txt;
    /// `build.titulo`
    pub const TITULO: Txt = Txt(["Gerar app", "Gerar app"]);
    /// `build.gerando`
    pub const GERANDO: Txt = Txt(["Gerando {alvo}…", "Gerando {alvo}…"]);
    /// `build.primeira_vez`
    pub const PRIMEIRA_VEZ: Txt = Txt(["A primeira vez leva alguns minutos.", "A primeira vez leva alguns minutos."]);
    /// `build.etapa.conferir`
    pub const ETAPA_CONFERIR: Txt = Txt(["Conferindo o projeto", "Conferindo o projeto"]);
    /// `build.etapa.compilar`
    pub const ETAPA_COMPILAR: Txt = Txt(["Compilando o motor", "Compilando o motor"]);
    /// `build.etapa.montar`
    pub const ETAPA_MONTAR: Txt = Txt(["Montando o app", "Montando o app"]);
    /// `build.pronto`
    pub const PRONTO: Txt = Txt(["{alvo} pronto", "{alvo} pronto"]);
    /// `build.cancelar`
    pub const CANCELAR: Txt = Txt(["Cancelar", "Cancelar"]);
    /// `build.cancelado`
    pub const CANCELADO: Txt = Txt(["Geração cancelada", "Geração cancelada"]);
    /// `build.falhou`
    pub const FALHOU: Txt = Txt(["Não deu para gerar o {alvo}.", "Não deu para gerar o {alvo}."]);
    /// `build.conserto`
    pub const CONSERTO: Txt = Txt(["Como resolver: {conserto}", "Como resolver: {conserto}"]);
    /// `build.bloqueado_problemas`
    pub const BLOQUEADO_PROBLEMAS: Txt = Txt(["Corrija {n} problemas na cena antes de gerar o app.", "Corrija {n} problemas na cena antes de gerar o app."]);
    /// `build.instalar`
    pub const INSTALAR: Txt = Txt(["Instalar no {aparelho}", "Instalar no {aparelho}"]);
    /// `build.alvo.android`
    pub const ALVO_ANDROID: Txt = Txt(["APK de Android", "APK de Android"]);
    /// `build.alvo.ios`
    pub const ALVO_IOS: Txt = Txt(["app de iPhone", "app de iPhone"]);
    /// `build.alvo.mac`
    pub const ALVO_MAC: Txt = Txt(["app de Mac", "Mac app"]);
    /// `build.alvo.windows`
    pub const ALVO_WINDOWS: Txt = Txt(["jogo para Windows", "Windows game"]);
    /// `build.alvo.linux`
    pub const ALVO_LINUX: Txt = Txt(["jogo para Linux", "Linux game"]);
    /// `build.alvo.web`
    pub const ALVO_WEB: Txt = Txt(["jogo para a Web", "Web game"]);
    /// `build.gerar`
    pub const GERAR: Txt = Txt(["Gerar", "Gerar"]);
    /// `build.resultado`
    pub const RESULTADO: Txt = Txt(["{alvo}, {tamanho} em {tempo}", "{alvo}, {tamanho} em {tempo}"]);
    /// `build.tamanho`
    pub const TAMANHO: Txt = Txt(["{n} MB", "{n} MB"]);
    /// `build.tempo_seg`
    pub const TEMPO_SEG: Txt = Txt(["{s} s", "{s} s"]);
    /// `build.tempo_min`
    pub const TEMPO_MIN: Txt = Txt(["{m} min {s} s", "{m} min {s} s"]);
    /// `build.chip.pronto`
    pub const CHIP_PRONTO: Txt = Txt(["Pronto", "Pronto"]);
    /// `build.chip.falhou`
    pub const CHIP_FALHOU: Txt = Txt(["Falhou", "Falhou"]);
    /// `build.parou_na_etapa`
    pub const PAROU_NA_ETAPA: Txt = Txt(["{alvo}: parou em \"{etapa}\"", "{alvo}: parou em \"{etapa}\""]);
    /// `build.etapa_nome.validate`
    pub const ETAPA_NOME_VALIDATE: Txt = Txt(["Conferir o projeto", "Conferir o projeto"]);
    /// `build.etapa_nome.environment`
    pub const ETAPA_NOME_ENVIRONMENT: Txt = Txt(["Ferramentas do computador", "Ferramentas do computador"]);
    /// `build.etapa_nome.package`
    pub const ETAPA_NOME_PACKAGE: Txt = Txt(["Montar o pacote", "Montar o pacote"]);
    /// `build.etapa_nome.compile`
    pub const ETAPA_NOME_COMPILE: Txt = Txt(["Compilar", "Compilar"]);
    /// `build.etapa_nome.gradle`
    pub const ETAPA_NOME_GRADLE: Txt = Txt(["Preparar o Android (Gradle)", "Preparar o Android (Gradle)"]);
    /// `build.etapa_nome.sign`
    pub const ETAPA_NOME_SIGN: Txt = Txt(["Assinar", "Assinar"]);
    /// `build.problemas_antes_um`
    pub const PROBLEMAS_ANTES_UM: Txt = Txt(["1 problema para resolver antes", "1 problema para resolver antes"]);
    /// `build.problemas_antes_varios`
    pub const PROBLEMAS_ANTES_VARIOS: Txt = Txt(["{n} problemas para resolver antes", "{n} problemas para resolver antes"]);
    /// `build.erro_desconhecido`
    pub const ERRO_DESCONHECIDO: Txt = Txt(["A geração parou sem explicar o motivo. Abra o registro para ver os detalhes.", "A geração parou sem explicar o motivo. Abra o registro para ver os detalhes."]);
    /// `build.erro_cli_nao_abriu`
    pub const ERRO_CLI_NAO_ABRIU: Txt = Txt(["Não deu para abrir a ferramenta de geração ({caminho}). Reinstale o Forja.", "Não deu para abrir a ferramenta de geração ({caminho}). Reinstale o Forja."]);
    /// `build.erro_cli_sem_resposta`
    pub const ERRO_CLI_SEM_RESPOSTA: Txt = Txt(["A geração terminou sem resposta. Abra o registro para ver os detalhes.", "A geração terminou sem resposta. Abra o registro para ver os detalhes."]);
    /// `build.registro_vazio`
    pub const REGISTRO_VAZIO: Txt = Txt(["O registro da geração aparece aqui.", "O registro da geração aparece aqui."]);
    /// `build.abrir_registro`
    pub const ABRIR_REGISTRO: Txt = Txt(["Abrir registro", "Abrir registro"]);
    /// `build.abrir_pasta`
    pub const ABRIR_PASTA: Txt = Txt(["Mostrar no Finder", "Mostrar no Finder"]);
    /// `build.copiar_instalar`
    pub const COPIAR_INSTALAR: Txt = Txt(["Copiar comando de instalação", "Copiar comando de instalação"]);
    /// `build.abrir_jogo`
    pub const ABRIR_JOGO: Txt = Txt(["Abrir o jogo", "Open the game"]);
    /// `build.ambiente.titulo`
    pub const AMBIENTE_TITULO: Txt = Txt(["Preparar o computador", "Preparar o computador"]);
    /// `build.ambiente.ok`
    pub const AMBIENTE_OK: Txt = Txt(["Pronto", "Pronto"]);
    /// `build.ambiente.falta`
    pub const AMBIENTE_FALTA: Txt = Txt(["Falta instalar", "Falta instalar"]);
    /// `build.ambiente.checando`
    pub const AMBIENTE_CHECANDO: Txt = Txt(["Conferindo…", "Conferindo…"]);
    /// `build.ambiente.conferir_de_novo`
    pub const AMBIENTE_CONFERIR_DE_NOVO: Txt = Txt(["Conferir de novo", "Conferir de novo"]);
    /// `build.ambiente.conferir.dica`
    pub const AMBIENTE_CONFERIR_DICA: Txt = Txt(["Confere o Android SDK, o NDK, o Java, o Xcode e o Rust.", "Confere o Android SDK, o NDK, o Java, o Xcode e o Rust."]);
    /// `build.ambiente.opcional`
    pub const AMBIENTE_OPCIONAL: Txt = Txt(["opcional", "opcional"]);
    /// `build.ambiente.rust`
    pub const AMBIENTE_RUST: Txt = Txt(["Rust", "Rust"]);
    /// `build.ambiente.alvo_android`
    pub const AMBIENTE_ALVO_ANDROID: Txt = Txt(["Suporte a Android no Rust", "Suporte a Android no Rust"]);
    /// `build.ambiente.sdk`
    pub const AMBIENTE_SDK: Txt = Txt(["Android SDK", "Android SDK"]);
    /// `build.ambiente.ndk`
    pub const AMBIENTE_NDK: Txt = Txt(["Android NDK", "Android NDK"]);
    /// `build.ambiente.java`
    pub const AMBIENTE_JAVA: Txt = Txt(["Java", "Java"]);
    /// `build.ambiente.xcode`
    pub const AMBIENTE_XCODE: Txt = Txt(["Xcode", "Xcode"]);
    /// `build.pacotes`
    pub const PACOTES: Txt = Txt(["Pacotes extras: {n}, {tamanho} no total", "Extra packs: {n}, {tamanho} in total"]);
}

pub mod campo {
    use super::Txt;
    /// `campo.shape`
    pub const SHAPE: Txt = Txt(["Forma", "Forma"]);
    /// `campo.size`
    pub const SIZE: Txt = Txt(["Tamanho", "Tamanho"]);
    /// `campo.color`
    pub const COLOR: Txt = Txt(["Cor", "Cor"]);
    /// `campo.metallic`
    pub const METALLIC: Txt = Txt(["Metálico", "Metálico"]);
    /// `campo.roughness`
    pub const ROUGHNESS: Txt = Txt(["Aspereza", "Aspereza"]);
    /// `campo.emissive`
    pub const EMISSIVE: Txt = Txt(["Brilho próprio", "Brilho próprio"]);
    /// `campo.texture`
    pub const TEXTURE: Txt = Txt(["Textura", "Textura"]);
    /// `campo.texture_tile`
    pub const TEXTURE_TILE: Txt = Txt(["Repetir a cada", "Repeat every"]);
    /// `campo.divisions`
    pub const DIVISIONS: Txt = Txt(["Divisões", "Divisions"]);
    /// `campo.path`
    pub const PATH: Txt = Txt(["Arquivo", "Arquivo"]);
    /// `campo.animation`
    pub const ANIMATION: Txt = Txt(["Animação", "Animação"]);
    /// `campo.image`
    pub const IMAGE: Txt = Txt(["Imagem", "Imagem"]);
    /// `campo.width`
    pub const WIDTH: Txt = Txt(["Largura", "Largura"]);
    /// `campo.height`
    pub const HEIGHT: Txt = Txt(["Altura", "Altura"]);
    /// `campo.kind`
    pub const KIND: Txt = Txt(["Tipo", "Type"]);
    /// `campo.intensity`
    pub const INTENSITY: Txt = Txt(["Intensidade", "Intensidade"]);
    /// `campo.range`
    pub const RANGE: Txt = Txt(["Alcance", "Alcance"]);
    /// `campo.angle`
    pub const ANGLE: Txt = Txt(["Abertura", "Abertura"]);
    /// `campo.shadows`
    pub const SHADOWS: Txt = Txt(["Sombras", "Sombras"]);
    /// `campo.fov`
    pub const FOV: Txt = Txt(["Campo de visão", "Campo de visão"]);
    /// `campo.orthographic`
    pub const ORTHOGRAPHIC: Txt = Txt(["Visão 2D", "Visão 2D"]);
    /// `campo.follow`
    pub const FOLLOW: Txt = Txt(["Seguir", "Seguir"]);
    /// `campo.follow_speed`
    pub const FOLLOW_SPEED: Txt = Txt(["Rapidez", "Rapidez"]);
    /// `campo.mass`
    pub const MASS: Txt = Txt(["Massa", "Massa"]);
    /// `campo.gravity_scale`
    pub const GRAVITY_SCALE: Txt = Txt(["Gravidade", "Gravidade"]);
    /// `campo.linear_damping`
    pub const LINEAR_DAMPING: Txt = Txt(["Freio ao andar", "Freio ao andar"]);
    /// `campo.angular_damping`
    pub const ANGULAR_DAMPING: Txt = Txt(["Freio ao girar", "Freio ao girar"]);
    /// `campo.lock_rotation`
    pub const LOCK_ROTATION: Txt = Txt(["Não girar", "Não girar"]);
    /// `campo.lock_2d`
    pub const LOCK_2D: Txt = Txt(["Só em 2D", "Só em 2D"]);
    /// `campo.sensor`
    pub const SENSOR: Txt = Txt(["Só detectar", "Só detectar"]);
    /// `campo.friction`
    pub const FRICTION: Txt = Txt(["Atrito", "Atrito"]);
    /// `campo.bounce`
    pub const BOUNCE: Txt = Txt(["Quique", "Quique"]);
    /// `campo.params`
    pub const PARAMS: Txt = Txt(["Parâmetros", "Parâmetros"]);
    /// `campo.volume`
    pub const VOLUME: Txt = Txt(["Volume", "Volume"]);
    /// `campo.looped`
    pub const LOOPED: Txt = Txt(["Repetir", "Repetir"]);
    /// `campo.pitch`
    pub const PITCH: Txt = Txt(["Tom", "Pitch"]);
    /// `campo.channel`
    pub const CHANNEL: Txt = Txt(["Canal", "Channel"]);
    /// `campo.near_som`
    pub const NEAR_SOM: Txt = Txt(["Cheio até", "Full within"]);
    /// `campo.far_som`
    pub const FAR_SOM: Txt = Txt(["Alcance", "Range"]);
    /// `campo.falloff`
    pub const FALLOFF: Txt = Txt(["Queda", "Falloff"]);
    /// `campo.far_muffle`
    pub const FAR_MUFFLE: Txt = Txt(["Abafa longe", "Far muffle"]);
    /// `campo.fade_in_som`
    pub const FADE_IN_SOM: Txt = Txt(["Sobe em", "Fade in"]);
    /// `campo.bpm`
    pub const BPM: Txt = Txt(["Batidas/min", "Beats/min"]);
    /// `campo.rate`
    pub const RATE: Txt = Txt(["Por segundo", "Por segundo"]);
    /// `campo.lifetime`
    pub const LIFETIME: Txt = Txt(["Duração", "Duração"]);
    /// `campo.speed`
    pub const SPEED: Txt = Txt(["Velocidade", "Speed"]);
    /// `campo.spread`
    pub const SPREAD: Txt = Txt(["Abertura", "Abertura"]);
    /// `campo.direction`
    pub const DIRECTION: Txt = Txt(["Direção", "Direção"]);
    /// `campo.gravity`
    pub const GRAVITY: Txt = Txt(["Gravidade", "Gravidade"]);
    /// `campo.size_end`
    pub const SIZE_END: Txt = Txt(["Tamanho final", "Tamanho final"]);
    /// `campo.text`
    pub const TEXT: Txt = Txt(["Texto", "Texto"]);
    /// `campo.anchor`
    pub const ANCHOR: Txt = Txt(["Canto da tela", "Canto da tela"]);
    /// `campo.offset`
    pub const OFFSET: Txt = Txt(["Deslocamento", "Deslocamento"]);
    /// `campo.action`
    pub const ACTION: Txt = Txt(["Nome da ação", "Nome da ação"]);
    /// `campo.label`
    pub const LABEL: Txt = Txt(["Texto do botão", "Texto do botão"]);
    /// `campo.key`
    pub const KEY: Txt = Txt(["Tecla", "Tecla"]);
    /// `campo.value`
    pub const VALUE: Txt = Txt(["Valor", "Valor"]);
    /// `campo.sky_color`
    pub const SKY_COLOR: Txt = Txt(["Cor do céu", "Cor do céu"]);
    /// `campo.ambient_color`
    pub const AMBIENT_COLOR: Txt = Txt(["Luz ambiente", "Luz ambiente"]);
    /// `campo.ambient_brightness`
    pub const AMBIENT_BRIGHTNESS: Txt = Txt(["Força ambiente", "Força ambiente"]);
    /// `campo.fog_end`
    pub const FOG_END: Txt = Txt(["Névoa até", "Névoa até"]);
    /// `campo.bloom`
    pub const BLOOM: Txt = Txt(["Brilho (bloom)", "Brilho (bloom)"]);
    /// `campo.gravity_cena`
    pub const GRAVITY_CENA: Txt = Txt(["Gravidade", "Gravidade"]);
    /// `campo.wheels`
    pub const WHEELS: Txt = Txt(["Rodas", "Rodas"]);
    /// `campo.object`
    pub const OBJECT: Txt = Txt(["Objeto da roda", "Objeto da roda"]);
    /// `campo.steer`
    pub const STEER: Txt = Txt(["Volante", "Volante"]);
    /// `campo.drive`
    pub const DRIVE: Txt = Txt(["Recebe o motor", "Recebe o motor"]);
    /// `campo.wheel_radius`
    pub const WHEEL_RADIUS: Txt = Txt(["Raio da roda", "Raio da roda"]);
    /// `campo.engine_force`
    pub const ENGINE_FORCE: Txt = Txt(["Força do motor", "Força do motor"]);
    /// `campo.brake_force`
    pub const BRAKE_FORCE: Txt = Txt(["Força do freio", "Força do freio"]);
    /// `campo.max_speed`
    pub const MAX_SPEED: Txt = Txt(["Vel. máxima", "Vel. máxima"]);
    /// `campo.max_steer`
    pub const MAX_STEER: Txt = Txt(["Giro máximo", "Giro máximo"]);
    /// `campo.grip`
    pub const GRIP: Txt = Txt(["Aderência", "Aderência"]);
    /// `campo.suspension_travel`
    pub const SUSPENSION_TRAVEL: Txt = Txt(["Curso da mola", "Curso da mola"]);
    /// `campo.suspension_hz`
    pub const SUSPENSION_HZ: Txt = Txt(["Dureza da mola", "Dureza da mola"]);
    /// `campo.suspension_damping`
    pub const SUSPENSION_DAMPING: Txt = Txt(["Amortecimento", "Amortecimento"]);
    /// `campo.slide_grip`
    pub const SLIDE_GRIP: Txt = Txt(["Ader. ao deslizar", "Ader. ao deslizar"]);
    /// `campo.stability`
    pub const STABILITY: Txt = Txt(["Estabilidade", "Estabilidade"]);
    /// `campo.balance`
    pub const BALANCE: Txt = Txt(["Equilíbrio", "Equilíbrio"]);
    /// `campo.gears`
    pub const GEARS: Txt = Txt(["Marchas", "Marchas"]);
    /// `campo.rpm`
    pub const RPM: Txt = Txt(["Giro do motor", "Giro do motor"]);
    /// `campo.engine_curve`
    pub const ENGINE_CURVE: Txt = Txt(["Curva do motor", "Curva do motor"]);
    /// `campo.camber`
    pub const CAMBER: Txt = Txt(["Cambagem", "Cambagem"]);
    /// `campo.steer_angle`
    pub const STEER_ANGLE: Txt = Txt(["Giro da roda", "Steer angle"]);
    /// `campo.wheel_offset`
    pub const WHEEL_OFFSET: Txt = Txt(["Afastamento", "Spread"]);
    /// `campo.of`
    pub const OF: Txt = Txt(["Do objeto", "Model object"]);
    /// `campo.part`
    pub const PART: Txt = Txt(["Peça", "Part"]);
    /// `campo.to`
    pub const TO: Txt = Txt(["Preso em", "Preso em"]);
    /// `campo.anchor_junta`
    pub const ANCHOR_JUNTA: Txt = Txt(["Ponto preso", "Ponto preso"]);
    /// `campo.to_anchor`
    pub const TO_ANCHOR: Txt = Txt(["Ponto no outro", "Ponto no outro"]);
    /// `campo.axis`
    pub const AXIS: Txt = Txt(["Eixo", "Eixo"]);
    /// `campo.min`
    pub const MIN: Txt = Txt(["Limite mínimo", "Limite mínimo"]);
    /// `campo.max`
    pub const MAX: Txt = Txt(["Limite máximo", "Limite máximo"]);
    /// `campo.length`
    pub const LENGTH: Txt = Txt(["Comprimento", "Comprimento"]);
    /// `campo.motor_speed`
    pub const MOTOR_SPEED: Txt = Txt(["Vel. do motor", "Vel. do motor"]);
    /// `campo.motor_force`
    pub const MOTOR_FORCE: Txt = Txt(["Força do motor", "Força do motor"]);
    /// `campo.spring_hz`
    pub const SPRING_HZ: Txt = Txt(["Dureza da mola", "Dureza da mola"]);
    /// `campo.spring_damping`
    pub const SPRING_DAMPING: Txt = Txt(["Amortecimento", "Amortecimento"]);
    /// `campo.break_force`
    pub const BREAK_FORCE: Txt = Txt(["Resistência", "Resistência"]);
    /// `campo.collide`
    pub const COLLIDE: Txt = Txt(["Batem entre si", "Batem entre si"]);
    /// `campo.width_end`
    pub const WIDTH_END: Txt = Txt(["Largura final", "Largura final"]);
    /// `campo.flat`
    pub const FLAT: Txt = Txt(["No chão", "No chão"]);
    /// `campo.on`
    pub const ON: Txt = Txt(["Começa ligado", "Começa ligado"]);
    /// `campo.fit`
    pub const FIT: Txt = Txt(["Usar o modelo", "Usar o modelo"]);
    /// `campo.animation_speed`
    pub const ANIMATION_SPEED: Txt = Txt(["Vel. animação", "Anim. speed"]);
    /// `campo.columns`
    pub const COLUMNS: Txt = Txt(["Colunas", "Columns"]);
    /// `campo.rows`
    pub const ROWS: Txt = Txt(["Linhas", "Rows"]);
    /// `campo.fps`
    pub const FPS: Txt = Txt(["Quadros/s", "Frames/s"]);
    /// `campo.animations`
    pub const ANIMATIONS: Txt = Txt(["Animações", "Animations"]);
    /// `campo.name`
    pub const NAME: Txt = Txt(["Nome", "Name"]);
    /// `campo.from`
    pub const FROM: Txt = Txt(["Primeiro", "First"]);
    /// `campo.to_frame`
    pub const TO_FRAME: Txt = Txt(["Último", "Last"]);
    /// `campo.pixel_art`
    pub const PIXEL_ART: Txt = Txt(["Pixels nítidos", "Sharp pixels"]);
    /// `campo.sem_animacao`
    pub const SEM_ANIMACAO: Txt = Txt(["Nenhuma", "None"]);
    /// `campo.flip_x`
    pub const FLIP_X: Txt = Txt(["Virar de lado", "Flip sideways"]);
    /// `campo.flip_y`
    pub const FLIP_Y: Txt = Txt(["Ponta-cabeça", "Upside down"]);
    /// `campo.tile_size`
    pub const TILE_SIZE: Txt = Txt(["Tamanho bloco", "Tile size"]);
    /// `campo.map`
    pub const MAP: Txt = Txt(["Mapa", "Map"]);
    /// `campo.solid_tiles`
    pub const SOLID_TILES: Txt = Txt(["Blocos sólidos", "Solid tiles"]);
    /// `campo.agent_radius`
    pub const AGENT_RADIUS: Txt = Txt(["Raio do corpo", "Body radius"]);
    /// `campo.agent_height`
    pub const AGENT_HEIGHT: Txt = Txt(["Altura", "Height"]);
    /// `campo.stop_distance`
    pub const STOP_DISTANCE: Txt = Txt(["Parar antes", "Stop before"]);
    /// `campo.max_climb`
    pub const MAX_CLIMB: Txt = Txt(["Degrau máximo", "Max step"]);
    /// `campo.max_slope`
    pub const MAX_SLOPE: Txt = Txt(["Rampa máxima", "Max slope"]);
    /// `campo.turn`
    pub const TURN: Txt = Txt(["Vira sozinho", "Auto turn"]);
    /// `campo.avoid`
    pub const AVOID: Txt = Txt(["Desviar", "Avoid others"]);
    /// `campo.transfer`
    pub const TRANSFER: Txt = Txt(["Pode ser pego", "Can be taken"]);
    /// `campo.fields`
    pub const FIELDS: Txt = Txt(["Campos", "Fields"]);
    /// `campo.on_leave`
    pub const ON_LEAVE: Txt = Txt(["Se o dono sair", "Owner leaves"]);
    /// `campo.still_time`
    pub const STILL_TIME: Txt = Txt(["Parado por", "Still for"]);
    /// `campo.carve`
    pub const CARVE: Txt = Txt(["Bloqueia", "Blocks path"]);
    /// `campo.clip_panel`
    pub const CLIP_PANEL: Txt = Txt(["Cortar o que passa", "Clip children"]);
    /// `campo.align`
    pub const ALIGN: Txt = Txt(["Alinhar", "Align"]);
    /// `campo.valign`
    pub const VALIGN: Txt = Txt(["Alinhar na altura", "Vertical align"]);
    /// `campo.line_spacing`
    pub const LINE_SPACING: Txt = Txt(["Espaço entre linhas", "Line spacing"]);
    /// `campo.shadow`
    pub const SHADOW: Txt = Txt(["Sombra", "Shadow"]);
    /// `campo.outline`
    pub const OUTLINE: Txt = Txt(["Contorno", "Outline"]);
    /// `campo.rotation`
    pub const ROTATION: Txt = Txt(["Giro", "Rotation"]);
    /// `campo.heightmap`
    pub const HEIGHTMAP: Txt = Txt(["Relevo", "Height map"]);
    /// `campo.layers`
    pub const LAYERS: Txt = Txt(["Texturas", "Textures"]);
    /// `campo.splatmap`
    pub const SPLATMAP: Txt = Txt(["Pintura", "Paint mask"]);
    /// `campo.texture_scale`
    pub const TEXTURE_SCALE: Txt = Txt(["Repetição", "Repeat every"]);
    /// `campo.levels`
    pub const LEVELS: Txt = Txt(["Versões", "Versions"]);
    /// `campo.model`
    pub const MODEL: Txt = Txt(["Modelo", "Model"]);
    /// `campo.distance`
    pub const DISTANCE: Txt = Txt(["Distância", "Distance"]);
    /// `campo.lod_distance`
    pub const LOD_DISTANCE: Txt = Txt(["Detalhe até", "Detail up to"]);
    /// `campo.slice`
    pub const SLICE: Txt = Txt(["Borda fixa", "Fixed border"]);
    /// `campo.corner_radius`
    pub const CORNER_RADIUS: Txt = Txt(["Cantos", "Corners"]);
    /// `campo.padding`
    pub const PADDING: Txt = Txt(["Margem interna", "Inner margin"]);
    /// `campo.block_touch`
    pub const BLOCK_TOUCH: Txt = Txt(["Bloqueia toque", "Blocks touch"]);
    /// `campo.items`
    pub const ITEMS: Txt = Txt(["Itens", "Items"]);
    /// `campo.item_height`
    pub const ITEM_HEIGHT: Txt = Txt(["Altura do item", "Item height"]);
    /// `campo.spacing`
    pub const SPACING: Txt = Txt(["Espaço entre", "Spacing"]);
    /// `campo.placeholder`
    pub const PLACEHOLDER: Txt = Txt(["Texto de dica", "Hint text"]);
    /// `campo.block`
    pub const BLOCK: Txt = Txt(["Segura o toque", "Blocks touch"]);
    /// `campo.layer`
    pub const LAYER: Txt = Txt(["Camada", "Layer"]);
    /// `campo.font_size`
    pub const FONT_SIZE: Txt = Txt(["Tamanho da letra", "Font size"]);
    /// `campo.item`
    pub const ITEM: Txt = Txt(["Molde do item", "Item template"]);
    /// `campo.item_size`
    pub const ITEM_SIZE: Txt = Txt(["Tamanho do item", "Item size"]);
    /// `campo.labels`
    pub const LABELS: Txt = Txt(["Textos das abas", "Tab names"]);
    /// `campo.max_length`
    pub const MAX_LENGTH: Txt = Txt(["Máx. de letras", "Max letters"]);
    /// `campo.open`
    pub const OPEN: Txt = Txt(["Aba aberta", "Open tab"]);
    /// `campo.pages`
    pub const PAGES: Txt = Txt(["Páginas", "Pages"]);
    /// `campo.selected_color`
    pub const SELECTED_COLOR: Txt = Txt(["Cor da escolhida", "Open tab color"]);
    /// `campo.slice_scale`
    pub const SLICE_SCALE: Txt = Txt(["Tamanho dos cantos", "Corner size"]);
    /// `campo.scrollbar`
    pub const SCROLLBAR: Txt = Txt(["Barra de rolagem", "Scroll bar"]);
    /// `campo.text_color`
    pub const TEXT_COLOR: Txt = Txt(["Cor do texto", "Text color"]);
    /// `campo.max_chars`
    pub const MAX_CHARS: Txt = Txt(["Máx. de letras", "Max letters"]);
    /// `campo.keyboard`
    pub const KEYBOARD: Txt = Txt(["Teclado", "Keyboard"]);
    /// `campo.password`
    pub const PASSWORD: Txt = Txt(["Senha", "Password"]);
    /// `campo.opacity`
    pub const OPACITY: Txt = Txt(["Transparência", "Opacity"]);
    /// `campo.main_language`
    pub const MAIN_LANGUAGE: Txt = Txt(["Idioma base", "Base language"]);
    /// `campo.time_of_day`
    pub const TIME_OF_DAY: Txt = Txt(["Hora do dia", "Hora do dia"]);
    /// `campo.sky`
    pub const SKY: Txt = Txt(["Tipo de céu", "Tipo de céu"]);
    /// `campo.fog_start`
    pub const FOG_START: Txt = Txt(["Névoa desde", "Névoa desde"]);
    /// `campo.fog_color`
    pub const FOG_COLOR: Txt = Txt(["Cor da névoa", "Cor da névoa"]);
    /// `campo.ambient_from_sky`
    pub const AMBIENT_FROM_SKY: Txt = Txt(["Ambiente do céu", "Ambient from sky"]);
    /// `campo.sky_light`
    pub const SKY_LIGHT: Txt = Txt(["Luz do céu", "Sky light"]);
    /// `campo.shadow_distance`
    pub const SHADOW_DISTANCE: Txt = Txt(["Alcance sombra", "Shadow distance"]);
    /// `campo.flicker`
    pub const FLICKER: Txt = Txt(["Piscar", "Piscar"]);
    /// `campo.flicker_speed`
    pub const FLICKER_SPEED: Txt = Txt(["Ritmo", "Ritmo"]);
    /// `campo.flicker_amount`
    pub const FLICKER_AMOUNT: Txt = Txt(["Variação", "Variação"]);
    /// `campo.flicker_offset`
    pub const FLICKER_OFFSET: Txt = Txt(["Atraso", "Atraso"]);
    /// `campo.target`
    pub const TARGET: Txt = Txt(["Aponta para", "Points at"]);
    /// `campo.day_seconds`
    pub const DAY_SECONDS: Txt = Txt(["Duração do dia", "Duração do dia"]);
    /// `campo.horizon_color`
    pub const HORIZON_COLOR: Txt = Txt(["Cor horizonte", "Cor horizonte"]);
    /// `campo.preset`
    pub const PRESET: Txt = Txt(["Estilo", "Style"]);
    /// `campo.tonemapping`
    pub const TONEMAPPING: Txt = Txt(["Tons", "Tons"]);
    /// `campo.exposure`
    pub const EXPOSURE: Txt = Txt(["Exposição", "Exposure"]);
    /// `campo.bloom_intensity`
    pub const BLOOM_INTENSITY: Txt = Txt(["Força brilho", "Força brilho"]);
    /// `campo.bloom_threshold`
    pub const BLOOM_THRESHOLD: Txt = Txt(["Limite brilho", "Limite brilho"]);
    /// `campo.saturation`
    pub const SATURATION: Txt = Txt(["Saturação", "Saturação"]);
    /// `campo.contrast`
    pub const CONTRAST: Txt = Txt(["Contraste", "Contraste"]);
    /// `campo.temperature`
    pub const TEMPERATURE: Txt = Txt(["Temperatura", "Temperatura"]);
    /// `campo.vignette`
    pub const VIGNETTE: Txt = Txt(["Vinheta", "Vinheta"]);
    /// `campo.chromatic_aberration`
    pub const CHROMATIC_ABERRATION: Txt = Txt(["Borda colorida", "Borda colorida"]);
    /// `campo.depth_of_field`
    pub const DEPTH_OF_FIELD: Txt = Txt(["Desfoque", "Desfoque"]);
    /// `campo.focus_distance`
    pub const FOCUS_DISTANCE: Txt = Txt(["Distância foco", "Distância foco"]);
    /// `campo.quality`
    pub const QUALITY: Txt = Txt(["Qualidade", "Qualidade"]);
    /// `campo.dead_zone`
    pub const DEAD_ZONE: Txt = Txt(["Folga", "Folga"]);
    /// `campo.smooth`
    pub const SMOOTH: Txt = Txt(["Suavidade", "Suavidade"]);
    /// `campo.behind`
    pub const BEHIND: Txt = Txt(["Atrás do alvo", "Atrás do alvo"]);
    /// `campo.turn_smooth`
    pub const TURN_SMOOTH: Txt = Txt(["Curva suave", "Curva suave"]);
    /// `campo.lean`
    pub const LEAN: Txt = Txt(["Inclinação", "Inclinação"]);
    /// `campo.player_orbit`
    pub const PLAYER_ORBIT: Txt = Txt(["Girar no dedo", "Girar no dedo"]);
    /// `campo.look_action`
    pub const LOOK_ACTION: Txt = Txt(["Joystick giro", "Joystick giro"]);
    /// `campo.recenter`
    pub const RECENTER: Txt = Txt(["Voltar atrás", "Voltar atrás"]);
    /// `campo.auto_focus`
    pub const AUTO_FOCUS: Txt = Txt(["Foco no alvo", "Foco no alvo"]);
    /// `campo.focus`
    pub const FOCUS: Txt = Txt(["Objeto em foco", "Objeto em foco"]);
    /// `campo.collide_camera`
    pub const COLLIDE_CAMERA: Txt = Txt(["Não atravessa", "Não atravessa"]);
    /// `campo.look_height`
    pub const LOOK_HEIGHT: Txt = Txt(["Altura olhar", "Altura olhar"]);
    /// `campo.look_smooth`
    pub const LOOK_SMOOTH: Txt = Txt(["Giro suave", "Giro suave"]);
    /// `campo.fade_in`
    pub const FADE_IN: Txt = Txt(["Abre do preto", "Abre do preto"]);
    /// `campo.look_ahead`
    pub const LOOK_AHEAD: Txt = Txt(["Olhar à frente", "Olhar à frente"]);
    /// `campo.look_at`
    pub const LOOK_AT: Txt = Txt(["Olhar para", "Olhar para"]);
    /// `campo.blend_time`
    pub const BLEND_TIME: Txt = Txt(["Troca suave", "Troca suave"]);
    /// `campo.see_through`
    pub const SEE_THROUGH: Txt = Txt(["Ver através", "See through"]);
    /// `campo.blend_camera`
    pub const BLEND_CAMERA: Txt = Txt(["Troca suave", "Blend time"]);
    /// `campo.cameras`
    pub const CAMERAS: Txt = Txt(["Câmeras", "Cameras"]);
    /// `campo.zone`
    pub const ZONE: Txt = Txt(["Zona", "Zone"]);
    /// `campo.see_through_alpha`
    pub const SEE_THROUGH_ALPHA: Txt = Txt(["Transparência", "Fade to"]);
    /// `campo.camera_blend`
    pub const CAMERA_BLEND: Txt = Txt(["Troca câmeras", "Camera blend"]);
    /// `campo.camera_curve`
    pub const CAMERA_CURVE: Txt = Txt(["Curva câmeras", "Camera curve"]);
    /// `campo.center_of_mass`
    pub const CENTER_OF_MASS: Txt = Txt(["Centro de massa", "Centro de massa"]);
    /// `campo.ignore_collision`
    pub const IGNORE_COLLISION: Txt = Txt(["Camadas que não batem", "Camadas que não batem"]);
    /// `campo.lens_shift`
    pub const LENS_SHIFT: Txt = Txt(["Mover imagem", "Lens shift"]);
    /// `campo.camera`
    pub const CAMERA: Txt = Txt(["Câmera", "Camera"]);
    /// `campo.points`
    pub const POINTS: Txt = Txt(["Pontos", "Pontos"]);
    /// `campo.links`
    pub const LINKS: Txt = Txt(["Ligações", "Links"]);
    /// `campo.a`
    pub const A: Txt = Txt(["Ponto A", "Point A"]);
    /// `campo.b`
    pub const B: Txt = Txt(["Ponto B", "Point B"]);
    /// `campo.one_way`
    pub const ONE_WAY: Txt = Txt(["Mão única", "One way"]);
    /// `campo.priority`
    pub const PRIORITY: Txt = Txt(["Prioridade", "Priority"]);
    /// `campo.side`
    pub const SIDE: Txt = Txt(["Faixa direita", "Lane offset"]);
    /// `campo.corner`
    pub const CORNER: Txt = Txt(["Curva", "Corner"]);
    /// `campo.room`
    pub const ROOM: Txt = Txt(["Desvio", "Dodge room"]);
    /// `campo.sensitivity`
    pub const SENSITIVITY: Txt = Txt(["Sensibilidade", "Sensitivity"]);
    /// `campo.graph`
    pub const GRAPH: Txt = Txt(["Rede", "Network"]);
    /// `campo.templates`
    pub const TEMPLATES: Txt = Txt(["Moldes", "Templates"]);
    /// `campo.count`
    pub const COUNT: Txt = Txt(["Quantidade", "Count"]);
    /// `campo.near`
    pub const NEAR: Txt = Txt(["Surge a partir", "Appear from"]);
    /// `campo.far`
    pub const FAR: Txt = Txt(["Some depois de", "Recycle past"]);
    /// `campo.around`
    pub const AROUND: Txt = Txt(["Em volta de", "Around"]);
    /// `campo.move_animation`
    pub const MOVE_ANIMATION: Txt = Txt(["Anim. andando", "Moving anim."]);
    /// `campo.idle_animation`
    pub const IDLE_ANIMATION: Txt = Txt(["Anim. parado", "Idle anim."]);
    /// `campo.duration`
    pub const DURATION: Txt = Txt(["Duração", "Duração"]);
    /// `campo.autoplay`
    pub const AUTOPLAY: Txt = Txt(["Começa sozinho", "Começa sozinho"]);
    /// `campo.follow_offset`
    pub const FOLLOW_OFFSET: Txt = Txt(["Afastamento", "Distance from target"]);
    /// `campo.follow_turn`
    pub const FOLLOW_TURN: Txt = Txt(["Gira junto", "Turns with target"]);
    /// `campo.round`
    pub const ROUND: Txt = Txt(["Redonda", "Round"]);
    /// `campo.mirror`
    pub const MIRROR: Txt = Txt(["Espelhada", "Mirrored"]);
    /// `campo.border_color`
    pub const BORDER_COLOR: Txt = Txt(["Cor da borda", "Border color"]);
    /// `campo.resolution`
    pub const RESOLUTION: Txt = Txt(["Resolução", "Resolution"]);
    /// `campo.tracks`
    pub const TRACKS: Txt = Txt(["Trilhas", "Trilhas"]);
    /// `campo.field`
    pub const FIELD: Txt = Txt(["O que muda", "O que muda"]);
    /// `campo.keys`
    pub const KEYS: Txt = Txt(["Marcas", "Marcas"]);
    /// `campo.time`
    pub const TIME: Txt = Txt(["Segundo", "Segundo"]);
    /// `campo.curve`
    pub const CURVE: Txt = Txt(["Curva", "Curva"]);
    /// `campo.clips`
    pub const CLIPS: Txt = Txt(["Animações", "Animações"]);
    /// `campo.once`
    pub const ONCE: Txt = Txt(["Só uma vez", "Só uma vez"]);
    /// `campo.fade`
    pub const FADE: Txt = Txt(["Mistura", "Mistura"]);
    /// `campo.wind`
    pub const WIND: Txt = Txt(["Vento", "Vento"]);
    /// `campo.regions`
    pub const REGIONS: Txt = Txt(["Regiões", "Regions"]);
    /// `campo.load`
    pub const LOAD: Txt = Txt(["Carregar até", "Load within"]);
    /// `campo.sleep`
    pub const SLEEP: Txt = Txt(["Dormir além de", "Sleep beyond"]);
    /// `campo.occlusion`
    pub const OCCLUSION: Txt = Txt(["Recortar o que está escondido", "Cull hidden objects"]);
    /// `campo.baked`
    pub const BAKED: Txt = Txt(["Luz assada", "Baked light"]);
    /// `campo.editor_limit`
    pub const EDITOR_LIMIT: Txt = Txt(["Editor carrega tudo até", "Editor loads everything up to"]);
    /// `campo.max_particles`
    pub const MAX_PARTICLES: Txt = Txt(["Limite", "Limite"]);
    /// `campo.burst`
    pub const BURST: Txt = Txt(["Rajada", "Rajada"]);
    /// `campo.color_end`
    pub const COLOR_END: Txt = Txt(["Cor final", "Cor final"]);
    /// `campo.hit_ground`
    pub const HIT_GROUND: Txt = Txt(["Bate no chão", "Bate no chão"]);
    /// `campo.on_floor`
    pub const ON_FLOOR: Txt = Txt(["Nasce no chão", "Spawn on floor"]);
    /// `campo.delay`
    pub const DELAY: Txt = Txt(["Espera", "Delay"]);
    /// `campo.on_hit`
    pub const ON_HIT: Txt = Txt(["Ao bater", "On hit"]);
    /// `campo.blink`
    pub const BLINK: Txt = Txt(["Piscar", "Blink"]);
    /// `campo.bolt`
    pub const BOLT: Txt = Txt(["Vira raio", "Lightning bolt"]);
    /// `campo.emit_from`
    pub const EMIT_FROM: Txt = Txt(["Sai de", "Emit from"]);
    /// `campo.rate_by_speed`
    pub const RATE_BY_SPEED: Txt = Txt(["Pela velocidade", "Rate by speed"]);
    /// `campo.inherit`
    pub const INHERIT: Txt = Txt(["Leva movimento", "Inherit motion"]);
    /// `campo.color_mid`
    pub const COLOR_MID: Txt = Txt(["Cor do meio", "Cor do meio"]);
    /// `campo.turbulence`
    pub const TURBULENCE: Txt = Txt(["Agitação", "Agitação"]);
    /// `campo.light`
    pub const LIGHT: Txt = Txt(["Luz ao redor", "Luz ao redor"]);
    /// `campo.drag`
    pub const DRAG: Txt = Txt(["Freio do ar", "Freio do ar"]);
    /// `campo.area`
    pub const AREA: Txt = Txt(["Área", "Área"]);
    /// `campo.blend`
    pub const BLEND: Txt = Txt(["Mistura", "Mistura"]);
    /// `campo.stretch`
    pub const STRETCH: Txt = Txt(["Esticar", "Esticar"]);
    /// `campo.radius`
    pub const RADIUS: Txt = Txt(["Raio", "Raio"]);
    /// `campo.parameters`
    pub const PARAMETERS: Txt = Txt(["Parâmetros", "Parameters"]);
    /// `campo.animator.layers`
    pub const ANIMATOR_LAYERS: Txt = Txt(["Camadas", "Layers"]);
    /// `campo.animator.from`
    pub const ANIMATOR_FROM: Txt = Txt(["De", "From"]);
    /// `campo.animator.to`
    pub const ANIMATOR_TO: Txt = Txt(["Para", "To"]);
    /// `campo.additive`
    pub const ADDITIVE: Txt = Txt(["Somar", "Add on top"]);
    /// `campo.mask`
    pub const MASK: Txt = Txt(["Ossos", "Bones"]);
    /// `campo.start`
    pub const START: Txt = Txt(["Estado inicial", "Starting state"]);
    /// `campo.states`
    pub const STATES: Txt = Txt(["Estados", "States"]);
    /// `campo.clip`
    pub const CLIP: Txt = Txt(["Animação", "Animation"]);
    /// `campo.speed_param`
    pub const SPEED_PARAM: Txt = Txt(["Vel. parâmetro", "Speed param"]);
    /// `campo.events`
    pub const EVENTS: Txt = Txt(["Eventos", "Events"]);
    /// `campo.x`
    pub const X: Txt = Txt(["X", "X"]);
    /// `campo.y`
    pub const Y: Txt = Txt(["Y", "Y"]);
    /// `campo.transitions`
    pub const TRANSITIONS: Txt = Txt(["Transições", "Transitions"]);
    /// `campo.conditions`
    pub const CONDITIONS: Txt = Txt(["Condições", "Conditions"]);
    /// `campo.exit_time`
    pub const EXIT_TIME: Txt = Txt(["Esperar até", "Wait until"]);
    /// `campo.param`
    pub const PARAM: Txt = Txt(["Parâmetro", "Parameter"]);
    /// `campo.op`
    pub const OP: Txt = Txt(["Comparação", "Comparison"]);
    /// `campo.blend_shapes`
    pub const BLEND_SHAPES: Txt = Txt(["Formas", "Shapes"]);
    /// `campo.shapes`
    pub const SHAPES: Txt = Txt(["Formas", "Shapes"]);
    /// `campo.root_motion`
    pub const ROOT_MOTION: Txt = Txt(["Move o objeto", "Moves object"]);
    /// `campo.position`
    pub const POSITION: Txt = Txt(["Lugar no grafo", "Graph position"]);
    /// `campo.controller`
    pub const CONTROLLER: Txt = Txt(["Arquivo", "File"]);
    /// `campo.update_every`
    pub const UPDATE_EVERY: Txt = Txt(["Captura a cada", "Update every"]);
    /// `campo.fog_density`
    pub const FOG_DENSITY: Txt = Txt(["Densidade", "Fog density"]);
    /// `campo.fog_height`
    pub const FOG_HEIGHT: Txt = Txt(["Altura névoa", "Fog height"]);
    /// `campo.fog_thickness`
    pub const FOG_THICKNESS: Txt = Txt(["Camada névoa", "Fog layer"]);
    /// `campo.light_shafts`
    pub const LIGHT_SHAFTS: Txt = Txt(["Raios de luz", "Light shafts"]);
    /// `campo.cast_shadows`
    pub const CAST_SHADOWS: Txt = Txt(["Faz sombra", "Casts shadows"]);
    /// `campo.render_layer`
    pub const RENDER_LAYER: Txt = Txt(["Camada de render", "Render layer"]);
    /// `campo.render_layers`
    pub const RENDER_LAYERS: Txt = Txt(["Camadas vistas", "Render layers"]);
    /// `campo.faces`
    pub const FACES: Txt = Txt(["Faces prontas", "Ready-made faces"]);
    /// `campo.antialias`
    pub const ANTIALIAS: Txt = Txt(["Suavizar bordas", "Smooth edges"]);
    /// `campo.sharpen`
    pub const SHARPEN: Txt = Txt(["Realçar", "Sharpen"]);
    /// `campo.render_scale`
    pub const RENDER_SCALE: Txt = Txt(["Escala de resolução", "Render scale"]);
    /// `campo.render_scale_min`
    pub const RENDER_SCALE_MIN: Txt = Txt(["Menor escala automática", "Lowest automatic scale"]);
    /// `campo.ambient_occlusion`
    pub const AMBIENT_OCCLUSION: Txt = Txt(["Sombra nos cantos", "Ambient occlusion"]);
    /// `campo.ambient_occlusion_radius`
    pub const AMBIENT_OCCLUSION_RADIUS: Txt = Txt(["Alcance nos cantos", "Occlusion radius"]);
    /// `campo.contact_shadows`
    pub const CONTACT_SHADOWS: Txt = Txt(["Sombras de contato", "Contact shadows"]);
    /// `campo.motion_blur`
    pub const MOTION_BLUR: Txt = Txt(["Borrão de movimento", "Motion blur"]);
    /// `campo.auto_exposure`
    pub const AUTO_EXPOSURE: Txt = Txt(["Exposição automática", "Auto exposure"]);
    /// `campo.auto_exposure_limit`
    pub const AUTO_EXPOSURE_LIMIT: Txt = Txt(["Limite da exposição", "Exposure limit"]);
    /// `campo.auto_exposure_seconds`
    pub const AUTO_EXPOSURE_SECONDS: Txt = Txt(["Tempo da exposição", "Exposure time"]);
    /// `campo.clearcoat`
    pub const CLEARCOAT: Txt = Txt(["Verniz", "Clear coat"]);
    /// `campo.clearcoat_roughness`
    pub const CLEARCOAT_ROUGHNESS: Txt = Txt(["Verniz fosco", "Coat roughness"]);
    /// `campo.emissive_color`
    pub const EMISSIVE_COLOR: Txt = Txt(["Cor do brilho", "Glow color"]);
    /// `campo.unlit`
    pub const UNLIT: Txt = Txt(["Sem luz", "Unlit"]);
    /// `campo.material`
    pub const MATERIAL: Txt = Txt(["Material", "Material"]);
    /// `campo.animations_from`
    pub const ANIMATIONS_FROM: Txt = Txt(["Animações de", "Animations from"]);
    /// `campo.animation_sets`
    pub const ANIMATION_SETS: Txt = Txt(["Conjuntos de animação", "Animation sets"]);
    /// `campo.animation_set`
    pub const ANIMATION_SET: Txt = Txt(["Conjunto ativo", "Active set"]);
    /// `campo.chains`
    pub const CHAINS: Txt = Txt(["Correntes", "Chains"]);
    /// `campo.bone`
    pub const BONE: Txt = Txt(["Osso da ponta", "Tip bone"]);
    /// `campo.weight`
    pub const WEIGHT: Txt = Txt(["Peso", "Weight"]);
    /// `campo.style`
    pub const STYLE: Txt = Txt(["Estilo", "Style"]);
    /// `campo.disabled`
    pub const DISABLED: Txt = Txt(["Desligado", "Disabled"]);
    /// `campo.active`
    pub const ACTIVE: Txt = Txt(["Começa ligado", "Starts on"]);
    /// `campo.looseness`
    pub const LOOSENESS: Txt = Txt(["Juntas soltas", "Joint looseness"]);
    /// `campo.thickness`
    pub const THICKNESS: Txt = Txt(["Grossura", "Thickness"]);
    /// `campo.pin`
    pub const PIN: Txt = Txt(["Preso em", "Fixed at"]);
    /// `campo.stiffness`
    pub const STIFFNESS: Txt = Txt(["Firmeza", "Stiffness"]);
    /// `campo.gust`
    pub const GUST: Txt = Txt(["Rajadas", "Gusts"]);
    /// `campo.colliders`
    pub const COLLIDERS: Txt = Txt(["Encosta em", "Goes around"]);
    /// `campo.first_bone`
    pub const FIRST_BONE: Txt = Txt(["Primeiro osso", "First bone"]);
    /// `campo.on_bone`
    pub const ON_BONE: Txt = Txt(["No osso", "On bone"]);
    /// `campo.to_bone`
    pub const TO_BONE: Txt = Txt(["Até o osso", "To bone"]);
    /// `campo.damping`
    pub const DAMPING: Txt = Txt(["Amortecimento", "Damping"]);
    /// `campo.max_angle`
    pub const MAX_ANGLE: Txt = Txt(["Ângulo máximo", "Max angle"]);
    /// `campo.doppler`
    pub const DOPPLER: Txt = Txt(["Doppler", "Doppler"]);
    /// `campo.reverb`
    pub const REVERB: Txt = Txt(["Eco", "Echo"]);
    /// `campo.level`
    pub const LEVEL: Txt = Txt(["Nível", "Level"]);
    /// `campo.fade_zone`
    pub const FADE_ZONE: Txt = Txt(["Borda", "Fade edge"]);
    /// `campo.room_eco`
    pub const ROOM_ECO: Txt = Txt(["Tamanho do lugar", "Room size"]);
    /// `campo.damping_eco`
    pub const DAMPING_ECO: Txt = Txt(["Abafamento", "Damping"]);
    /// `campo.level_eco`
    pub const LEVEL_ECO: Txt = Txt(["Volume do eco", "Echo volume"]);
    /// `campo.random_turn`
    pub const RANDOM_TURN: Txt = Txt(["Giro ao acaso", "Random turn"]);
    /// `campo.tilt`
    pub const TILT: Txt = Txt(["Inclinação", "Lean"]);
    /// `campo.vary_color`
    pub const VARY_COLOR: Txt = Txt(["Varia a cor", "Vary color"]);
    /// `campo.on_ground`
    pub const ON_GROUND: Txt = Txt(["Desce ao chão", "Onto ground"]);
    /// `campo.ground_tag`
    pub const GROUND_TAG: Txt = Txt(["Etiqueta chão", "Ground tag"]);
    /// `campo.reach`
    pub const REACH: Txt = Txt(["Alcance", "Reach"]);
    /// `campo.follow_slope`
    pub const FOLLOW_SLOPE: Txt = Txt(["Segue a rampa", "Follow slope"]);
    /// `campo.sink`
    pub const SINK: Txt = Txt(["Afunda", "Sink"]);
    /// `campo.mask_image`
    pub const MASK_IMAGE: Txt = Txt(["Máscara", "Mask"]);
    /// `campo.seed`
    pub const SEED: Txt = Txt(["Sorteio", "Seed"]);
}

pub mod celular {
    use super::Txt;
    /// `celular.ver`
    pub const VER: Txt = Txt(["Ver no celular", "Ver no celular"]);
    /// `celular.ver.dica`
    pub const VER_DICA: Txt = Txt(["Abre o jogo no emulador Android e mostra cada mudança na hora, sem gerar o app de novo.", "Abre o jogo no emulador Android e mostra cada mudança na hora, sem gerar o app de novo."]);
    /// `celular.titulo`
    pub const TITULO: Txt = Txt(["Modo de teste", "Modo de teste"]);
    /// `celular.instalar_player`
    pub const INSTALAR_PLAYER: Txt = Txt(["Instalar o Player Forja", "Instalar o Player Forja"]);
    /// `celular.instalar.texto`
    pub const INSTALAR_TEXTO: Txt = Txt(["Na primeira vez, o celular precisa do Player Forja. Leva cerca de 1 minuto.", "Na primeira vez, o celular precisa do Player Forja. Leva cerca de 1 minuto."]);
    /// `celular.procurando`
    pub const PROCURANDO: Txt = Txt(["Procurando aparelhos…", "Procurando aparelhos…"]);
    /// `celular.nenhum`
    pub const NENHUM: Txt = Txt(["Nenhum emulador Android aberto. Abra um para testar o jogo nele.", "Nenhum emulador Android aberto. Abra um para testar o jogo nele."]);
    /// `celular.abrir_emulador`
    pub const ABRIR_EMULADOR: Txt = Txt(["Abrir emulador Android", "Abrir emulador Android"]);
    /// `celular.abrir_simulador`
    pub const ABRIR_SIMULADOR: Txt = Txt(["Abrir simulador de iPhone", "Abrir simulador de iPhone"]);
    /// `celular.ajuda_usb`
    pub const AJUDA_USB: Txt = Txt(["Como ativar a depuração USB", "Como ativar a depuração USB"]);
    /// `celular.wifi`
    pub const WIFI: Txt = Txt(["Conectar pela rede Wi-Fi", "Conectar pela rede Wi-Fi"]);
    /// `celular.codigo`
    pub const CODIGO: Txt = Txt(["Digite este código no Player Forja: {codigo}", "Digite este código no Player Forja: {codigo}"]);
    /// `celular.codigo_expira`
    pub const CODIGO_EXPIRA: Txt = Txt(["O código vale por 2 minutos.", "O código vale por 2 minutos."]);
    /// `celular.codigo_bloqueado`
    pub const CODIGO_BLOQUEADO: Txt = Txt(["Muitas tentativas erradas. Tente de novo em 1 minuto.", "Muitas tentativas erradas. Tente de novo em 1 minuto."]);
    /// `celular.enviando`
    pub const ENVIANDO: Txt = Txt(["Enviando o jogo para o celular… {pct}%", "Enviando o jogo para o celular… {pct}%"]);
    /// `celular.conectado`
    pub const CONECTADO: Txt = Txt(["Conectado a {aparelho}", "Conectado a {aparelho}"]);
    /// `celular.desconectar`
    pub const DESCONECTAR: Txt = Txt(["Desconectar", "Desconectar"]);
    /// `celular.reiniciar`
    pub const REINICIAR: Txt = Txt(["Reiniciar jogo", "Reiniciar jogo"]);
    /// `celular.parar`
    pub const PARAR: Txt = Txt(["Parar", "Parar"]);
    /// `celular.parado`
    pub const PARADO: Txt = Txt(["Modo de teste parado", "Modo de teste parado"]);
    /// `celular.fechar_emulador`
    pub const FECHAR_EMULADOR: Txt = Txt(["Fechar o emulador", "Fechar o emulador"]);
    /// `celular.fechar_emulador.dica`
    pub const FECHAR_EMULADOR_DICA: Txt = Txt(["O emulador gasta CPU do Mac. Feche quando terminar de testar.", "O emulador gasta CPU do Mac. Feche quando terminar de testar."]);
    /// `celular.deixar_aberto`
    pub const DEIXAR_ABERTO: Txt = Txt(["Deixar aberto", "Deixar aberto"]);
    /// `celular.abrindo_emulador`
    pub const ABRINDO_EMULADOR: Txt = Txt(["Abrindo o emulador… Pode levar 1 minuto.", "Abrindo o emulador… Pode levar 1 minuto."]);
    /// `celular.sem_emulador`
    pub const SEM_EMULADOR: Txt = Txt(["O emulador Android não está instalado. Veja em Preparar o computador.", "O emulador Android não está instalado. Veja em Preparar o computador."]);
    /// `celular.reiniciar_para_ver`
    pub const REINICIAR_PARA_VER: Txt = Txt(["Esta mudança só aparece no celular depois de reiniciar o jogo.", "Esta mudança só aparece no celular depois de reiniciar o jogo."]);
    /// `celular.nao_e_o_app`
    pub const NAO_E_O_APP: Txt = Txt(["O Modo de teste não é o app final. Para publicar, use Gerar app.", "O Modo de teste não é o app final. Para publicar, use Gerar app."]);
    /// `celular.desconectou`
    pub const DESCONECTOU: Txt = Txt(["{aparelho} desconectou. Tentando de novo…", "{aparelho} desconectou. Tentando de novo…"]);
    /// `celular.iphone_em_breve`
    pub const IPHONE_EM_BREVE: Txt = Txt(["iPhone fica para depois. Por enquanto, o Modo de teste usa o emulador Android.", "iPhone fica para depois. Por enquanto, o Modo de teste usa o emulador Android."]);
}

pub mod cena {
    use super::Txt;
    /// `cena.adicionar`
    pub const ADICIONAR: Txt = Txt(["Adicionar", "Adicionar"]);
    /// `cena.ferramenta.mover`
    pub const FERRAMENTA_MOVER: Txt = Txt(["Mover", "Mover"]);
    /// `cena.ferramenta.girar`
    pub const FERRAMENTA_GIRAR: Txt = Txt(["Girar", "Girar"]);
    /// `cena.ferramenta.escala`
    pub const FERRAMENTA_ESCALA: Txt = Txt(["Escala", "Escala"]);
    /// `cena.encaixar`
    pub const ENCAIXAR: Txt = Txt(["Encaixar", "Encaixar"]);
    /// `cena.focar`
    pub const FOCAR: Txt = Txt(["Focar na seleção", "Focar na seleção"]);
    /// `cena.dica_navegacao`
    pub const DICA_NAVEGACAO: Txt = Txt(["Arraste para girar · Botão direito ou ⌥ para mover · Role para aproximar · F para focar · ⇧ para encaixar", "Arraste para girar · Botão direito ou ⌥ para mover · Role para aproximar · F para focar · ⇧ para encaixar"]);
    /// `cena.vazia.titulo`
    pub const VAZIA_TITULO: Txt = Txt(["Cena vazia", "Cena vazia"]);
    /// `cena.vazia.texto`
    pub const VAZIA_TEXTO: Txt = Txt(["Adicione um objeto ou peça para a sua IA montar a cena.", "Adicione um objeto ou peça para a sua IA montar a cena."]);
    /// `cena.travada_jogando`
    pub const TRAVADA_JOGANDO: Txt = Txt(["Pare o jogo para editar a cena", "Pare o jogo para editar a cena"]);
    /// `cena.ui_editar_no_jogo`
    pub const UI_EDITAR_NO_JOGO: Txt = Txt(["Itens de interface ficam na tela do aparelho. Ajuste a posição no Inspetor.", "Itens de interface ficam na tela do aparelho. Ajuste a posição no Inspetor."]);
    /// `cena.ver_caminhos`
    pub const VER_CAMINHOS: Txt = Txt(["Mostrar onde dá para andar", "Show where things can walk"]);
    /// `cena.calculando_caminhos`
    pub const CALCULANDO_CAMINHOS: Txt = Txt(["Calculando onde dá para andar…", "Working out where things can walk…"]);
    /// `cena.previa`
    pub const PREVIA: Txt = Txt(["Prévia dos efeitos", "Prévia dos efeitos"]);
    /// `cena.previa.dica`
    pub const PREVIA_DICA: Txt = Txt(["Mostra partículas, luz piscando e animações sem apertar Jogar. Desligue para o editor ficar leve.", "Mostra partículas, luz piscando e animações sem apertar Jogar. Desligue para o editor ficar leve."]);
    /// `cena.ver_pela_camera`
    pub const VER_PELA_CAMERA: Txt = Txt(["Ver pela câmera", "Ver pela câmera"]);
    /// `cena.dica_trilho`
    pub const DICA_TRILHO: Txt = Txt(["Arraste os pontos do trilho. Shift sobe e desce.", "Arraste os pontos do trilho. Shift sobe e desce."]);
    /// `cena.dica_caminhos`
    pub const DICA_CAMINHOS: Txt = Txt(["Arraste os pontos (Shift sobe e desce). Clique numa linha para pôr um ponto. Delete apaga o ponto escolhido.", "Drag the points (Shift moves up and down). Click a line to add a point. Delete removes the chosen point."]);
}

pub mod cli {
    use super::Txt;
    /// `cli.dados.tipo_texto`
    pub const DADOS_TIPO_TEXTO: Txt = Txt(["texto", "text"]);
    /// `cli.dados.tipo_numero`
    pub const DADOS_TIPO_NUMERO: Txt = Txt(["número", "number"]);
    /// `cli.dados.tipo_inteiro`
    pub const DADOS_TIPO_INTEIRO: Txt = Txt(["número inteiro", "whole number"]);
    /// `cli.dados.tipo_sim_nao`
    pub const DADOS_TIPO_SIM_NAO: Txt = Txt(["true ou false", "true or false"]);
    /// `cli.dados.tipo_lista`
    pub const DADOS_TIPO_LISTA: Txt = Txt(["lista", "list"]);
    /// `cli.dados.tipo_objeto`
    pub const DADOS_TIPO_OBJETO: Txt = Txt(["objeto", "object"]);
    /// `cli.dados.json`
    pub const DADOS_JSON: Txt = Txt(["JSON inválido: {erro}", "invalid JSON: {erro}"]);
    /// `cli.dados.json_conserto`
    pub const DADOS_JSON_CONSERTO: Txt = Txt(["Confira vírgulas, aspas e chaves perto desta linha", "Check commas, quotes and braces near this line"]);
    /// `cli.dados.regra`
    pub const DADOS_REGRA: Txt = Txt(["regra inválida: {erro}", "invalid rule: {erro}"]);
    /// `cli.dados.nome`
    pub const DADOS_NOME: Txt = Txt(["nome '{n}' inválido", "invalid name '{n}'"]);
    /// `cli.dados.nome_conserto`
    pub const DADOS_NOME_CONSERTO: Txt = Txt(["Use letras, números, _ ou - no nome do arquivo", "Use letters, numbers, _ or - in the file name"]);
    /// `cli.dados.regra_sem_arquivo`
    pub const DADOS_REGRA_SEM_ARQUIVO: Txt = Txt(["regra para '{nome}', mas data/{nome}.json não existe", "rule for '{nome}', but data/{nome}.json does not exist"]);
    /// `cli.dados.regra_sem_arquivo_conserto`
    pub const DADOS_REGRA_SEM_ARQUIVO_CONSERTO: Txt = Txt(["Crie o arquivo ou apague a regra", "Create the file or delete the rule"]);
    /// `cli.dados.quis_dizer`
    pub const DADOS_QUIS_DIZER: Txt = Txt(["Você quis dizer '{c}'?", "Did you mean '{c}'?"]);
    /// `cli.dados.quis_dizer_aspas`
    pub const DADOS_QUIS_DIZER_ASPAS: Txt = Txt(["Você quis dizer \"{c}\"?", "Did you mean \"{c}\"?"]);
    /// `cli.dados.ref_sem_arquivo`
    pub const DADOS_REF_SEM_ARQUIVO: Txt = Txt(["'{nome}.{campo}' aponta para '{r}', mas data/{r}.json não existe", "'{nome}.{campo}' points to '{r}', but data/{r}.json does not exist"]);
    /// `cli.dados.ref_sem_arquivo_conserto`
    pub const DADOS_REF_SEM_ARQUIVO_CONSERTO: Txt = Txt(["Crie o arquivo ou corrija o ref", "Create the file or fix the ref"]);
    /// `cli.dados.min_max`
    pub const DADOS_MIN_MAX: Txt = Txt(["'{nome}.{campo}': min ({a}) maior que max ({b})", "'{nome}.{campo}': min ({a}) is greater than max ({b})"]);
    /// `cli.dados.min_max_conserto`
    pub const DADOS_MIN_MAX_CONSERTO: Txt = Txt(["Troque os dois de lugar", "Swap the two values"]);
    /// `cli.dados.nao_tabela`
    pub const DADOS_NAO_TABELA: Txt = Txt(["não é uma tabela", "is not a table"]);
    /// `cli.dados.nao_tabela_conserto`
    pub const DADOS_NAO_TABELA_CONSERTO: Txt = Txt(["Use uma lista de objetos, cada um com o campo '{campo}', ou um objeto em que cada chave é o id de um item", "Use a list of objects, each with the field '{campo}', or an object where each key is the id of an item"]);
    /// `cli.dados.id_repetido`
    pub const DADOS_ID_REPETIDO: Txt = Txt(["id '{id}' repetido (a primeira vez na linha {linha})", "id '{id}' is repeated (first time on line {linha})"]);
    /// `cli.dados.id_repetido_conserto`
    pub const DADOS_ID_REPETIDO_CONSERTO: Txt = Txt(["Cada item precisa de um id diferente", "Each item needs a different id"]);
    /// `cli.dados.item_nao_objeto`
    pub const DADOS_ITEM_NAO_OBJETO: Txt = Txt(["item {i} não é um objeto", "item {i} is not an object"]);
    /// `cli.dados.item_nao_objeto_conserto`
    pub const DADOS_ITEM_NAO_OBJETO_CONSERTO: Txt = Txt(["Cada item da lista é um objeto entre { }", "Each item in the list is an object between { }"]);
    /// `cli.dados.item_sem_id`
    pub const DADOS_ITEM_SEM_ID: Txt = Txt(["item {i} sem '{campo}'", "item {i} has no '{campo}'"]);
    /// `cli.dados.item_sem_id_conserto`
    pub const DADOS_ITEM_SEM_ID_CONSERTO: Txt = Txt(["Dê um id em texto a cada item, no campo '{campo}'", "Give each item a text id in the field '{campo}'"]);
    /// `cli.dados.falta`
    pub const DADOS_FALTA: Txt = Txt(["{item}: falta '{campo}'", "{item}: '{campo}' is missing"]);
    /// `cli.dados.falta_conserto`
    pub const DADOS_FALTA_CONSERTO: Txt = Txt(["Todo item precisa de '{campo}'", "Every item needs '{campo}'"]);
    /// `cli.dados.tipo_errado`
    pub const DADOS_TIPO_ERRADO: Txt = Txt(["{item}: '{campo}' precisa ser {tipo}, está {v}", "{item}: '{campo}' must be {tipo}, but is {v}"]);
    /// `cli.dados.tipo_errado_conserto`
    pub const DADOS_TIPO_ERRADO_CONSERTO: Txt = Txt(["Troque por um valor do tipo {tipo}", "Change it to a value of type {tipo}"]);
    /// `cli.dados.abaixo`
    pub const DADOS_ABAIXO: Txt = Txt(["{item}: '{campo}' = {n}, abaixo do mínimo {m}", "{item}: '{campo}' = {n}, below the minimum {m}"]);
    /// `cli.dados.abaixo_conserto`
    pub const DADOS_ABAIXO_CONSERTO: Txt = Txt(["Use {m} ou mais", "Use {m} or more"]);
    /// `cli.dados.acima`
    pub const DADOS_ACIMA: Txt = Txt(["{item}: '{campo}' = {n}, acima do máximo {m}", "{item}: '{campo}' = {n}, above the maximum {m}"]);
    /// `cli.dados.acima_conserto`
    pub const DADOS_ACIMA_CONSERTO: Txt = Txt(["Use {m} ou menos", "Use {m} or less"]);
    /// `cli.dados.nao_aceito`
    pub const DADOS_NAO_ACEITO: Txt = Txt(["{item}: '{campo}' = {v} não é um dos valores aceitos", "{item}: '{campo}' = {v} is not one of the allowed values"]);
    /// `cli.dados.nao_aceito_conserto`
    pub const DADOS_NAO_ACEITO_CONSERTO: Txt = Txt(["Use um de: {lista}", "Use one of: {lista}"]);
    /// `cli.dados.ref_nao_texto`
    pub const DADOS_REF_NAO_TEXTO: Txt = Txt(["{item}: '{campo}' precisa ser um id de {r} (texto), está {x}", "{item}: '{campo}' must be an id from {r} (text), but is {x}"]);
    /// `cli.dados.ref_nao_texto_conserto`
    pub const DADOS_REF_NAO_TEXTO_CONSERTO: Txt = Txt(["Use o id em texto", "Use the id as text"]);
    /// `cli.dados.ref_ruim`
    pub const DADOS_REF_RUIM: Txt = Txt(["{item}: '{campo}' aponta para '{t}', que não existe em data/{r}.json", "{item}: '{campo}' points to '{t}', which does not exist in data/{r}.json"]);
    /// `cli.dados.ref_ruim_conserto`
    pub const DADOS_REF_RUIM_CONSERTO: Txt = Txt(["Use um id de data/{r}.json", "Use an id from data/{r}.json"]);
    /// `cli.dados.mais`
    pub const DADOS_MAIS: Txt = Txt(["mais {n} problemas neste arquivo", "{n} more problems in this file"]);
    /// `cli.dados.mais_conserto`
    pub const DADOS_MAIS_CONSERTO: Txt = Txt(["Corrija os de cima e confira de novo", "Fix the ones above and check again"]);
    /// `cli.projeto.id_dois_trechos`
    pub const PROJETO_ID_DOIS_TRECHOS: Txt = Txt(["precisa de pelo menos dois trechos separados por ponto", "needs at least two parts separated by a dot"]);
    /// `cli.projeto.id_longo`
    pub const PROJETO_ID_LONGO: Txt = Txt(["longo demais (no máximo 150 letras)", "too long (150 characters at most)"]);
    /// `cli.projeto.id_trecho_vazio`
    pub const PROJETO_ID_TRECHO_VAZIO: Txt = Txt(["tem um trecho vazio (dois pontos seguidos ou ponto na ponta)", "has an empty part (two dots in a row or a dot at the start or end)"]);
    /// `cli.projeto.id_comeco`
    pub const PROJETO_ID_COMECO: Txt = Txt(["o trecho '{p}' precisa começar com letra minúscula", "the part '{p}' must start with a lowercase letter"]);
    /// `cli.projeto.id_letra`
    pub const PROJETO_ID_LETRA: Txt = Txt(["o trecho '{p}' tem '{c}'; use só letras minúsculas e números", "the part '{p}' has '{c}'; use only lowercase letters and numbers"]);
    /// `cli.projeto.id_reservada`
    pub const PROJETO_ID_RESERVADA: Txt = Txt(["'{p}' é palavra reservada e o Android não aceita", "'{p}' is a reserved word and Android does not accept it"]);
    /// `cli.projeto.nome_vazio`
    pub const PROJETO_NOME_VAZIO: Txt = Txt(["o nome está vazio", "the name is empty"]);
    /// `cli.projeto.nome_vazio_conserto`
    pub const PROJETO_NOME_VAZIO_CONSERTO: Txt = Txt(["Dê um nome ao jogo, como 'Meu Jogo'", "Give the game a name, like 'My Game'"]);
    /// `cli.projeto.nome_longo`
    pub const PROJETO_NOME_LONGO: Txt = Txt(["nome longo demais (mais de 50 letras)", "the name is too long (more than 50 characters)"]);
    /// `cli.projeto.nome_longo_conserto`
    pub const PROJETO_NOME_LONGO_CONSERTO: Txt = Txt(["Use um nome curto: embaixo do ícone cabem cerca de 12 letras", "Use a short name: about 12 characters fit under the icon"]);
    /// `cli.projeto.id_invalido`
    pub const PROJETO_ID_INVALIDO: Txt = Txt(["id do pacote '{id}' inválido: {motivo}", "invalid package id '{id}': {motivo}"]);
    /// `cli.projeto.id_invalido_conserto`
    pub const PROJETO_ID_INVALIDO_CONSERTO: Txt = Txt(["Use o formato com.estudio.jogo: letras minúsculas, números e pontos, sem palavras reservadas como new ou class", "Use the format com.studio.game: lowercase letters, numbers and dots, with no reserved words like new or class"]);
    /// `cli.projeto.versao`
    pub const PROJETO_VERSAO: Txt = Txt(["versão '{v}' inválida", "invalid version '{v}'"]);
    /// `cli.projeto.versao_conserto`
    pub const PROJETO_VERSAO_CONSERTO: Txt = Txt(["Use números separados por ponto, como 1.0 ou 1.2.3 (até 2099.999.999)", "Use numbers separated by dots, like 1.0 or 1.2.3 (up to 2099.999.999)"]);
    /// `cli.projeto.cena_inicial`
    pub const PROJETO_CENA_INICIAL: Txt = Txt(["a cena inicial '{cena}' não existe", "the start scene '{cena}' does not exist"]);
    /// `cli.projeto.cena_inicial_conserto`
    pub const PROJETO_CENA_INICIAL_CONSERTO: Txt = Txt(["Escolha uma das cenas da pasta scenes", "Choose one of the scenes in the scenes folder"]);
    /// `cli.projeto.idioma`
    pub const PROJETO_IDIOMA: Txt = Txt(["idioma base '{codigo}' inválido", "invalid main language '{codigo}'"]);
    /// `cli.projeto.idioma_conserto`
    pub const PROJETO_IDIOMA_CONSERTO: Txt = Txt(["Use o código do idioma, como pt, en ou es", "Use the language code, like pt, en or es"]);
    /// `cli.projeto.idioma_sem_arquivo`
    pub const PROJETO_IDIOMA_SEM_ARQUIVO: Txt = Txt(["o idioma base '{codigo}' não tem idiomas/{arquivo}.json", "the main language '{codigo}' has no idiomas/{arquivo}.json"]);
    /// `cli.projeto.idioma_sem_arquivo_conserto`
    pub const PROJETO_IDIOMA_SEM_ARQUIVO_CONSERTO: Txt = Txt(["Crie esse arquivo ou escolha um idioma que exista na pasta idiomas", "Create this file or choose a language that exists in the idiomas folder"]);
    /// `cli.projeto.icone_sumiu`
    pub const PROJETO_ICONE_SUMIU: Txt = Txt(["ícone '{icone}' não encontrado dentro do projeto", "icon '{icone}' was not found inside the project"]);
    /// `cli.projeto.icone_sumiu_conserto`
    pub const PROJETO_ICONE_SUMIU_CONSERTO: Txt = Txt(["Coloque um PNG na pasta images e escolha ele de novo", "Put a PNG in the images folder and choose it again"]);
    /// `cli.projeto.icone_png`
    pub const PROJETO_ICONE_PNG: Txt = Txt(["'{icone}' não é um PNG", "'{icone}' is not a PNG"]);
    /// `cli.projeto.icone_png_conserto`
    pub const PROJETO_ICONE_PNG_CONSERTO: Txt = Txt(["Exporte o ícone como PNG", "Export the icon as PNG"]);
    /// `cli.projeto.icone_quadrado`
    pub const PROJETO_ICONE_QUADRADO: Txt = Txt(["ícone {w}x{h} não é quadrado", "the {w}x{h} icon is not square"]);
    /// `cli.projeto.icone_quadrado_conserto`
    pub const PROJETO_ICONE_QUADRADO_CONSERTO: Txt = Txt(["Use uma imagem quadrada, de preferência 1024x1024", "Use a square image, 1024x1024 if possible"]);
    /// `cli.projeto.icone_pequeno`
    pub const PROJETO_ICONE_PEQUENO: Txt = Txt(["ícone pequeno demais ({w}x{h})", "the icon is too small ({w}x{h})"]);
    /// `cli.projeto.icone_pequeno_conserto`
    pub const PROJETO_ICONE_PEQUENO_CONSERTO: Txt = Txt(["Use pelo menos 512x512; o ideal é 1024x1024", "Use at least 512x512; 1024x1024 is best"]);
    /// `cli.renomear.vazio`
    pub const RENOMEAR_VAZIO: Txt = Txt(["O nome não pode ficar vazio.", "The name cannot be empty."]);
    /// `cli.renomear.caractere`
    pub const RENOMEAR_CARACTERE: Txt = Txt(["O nome não pode ter o caractere {c}.", "The name cannot have the character {c}."]);
    /// `cli.renomear.sumiu`
    pub const RENOMEAR_SUMIU: Txt = Txt(["O objeto \"{nome}\" não existe.", "The object \"{nome}\" does not exist."]);
    /// `cli.renomear.repetido`
    pub const RENOMEAR_REPETIDO: Txt = Txt(["Já existe um objeto chamado \"{nome}\". Escolha outro nome.", "There is already an object named \"{nome}\". Choose another name."]);
    /// `cli.historico.abrir`
    pub const HISTORICO_ABRIR: Txt = Txt(["não consegui abrir {arquivo}: {erro}", "could not open {arquivo}: {erro}"]);
    /// `cli.historico.mudanca_sumiu`
    pub const HISTORICO_MUDANCA_SUMIU: Txt = Txt(["a mudança {n} não está no histórico", "change {n} is not in the history"]);
    /// `cli.historico.mudou_depois`
    pub const HISTORICO_MUDOU_DEPOIS: Txt = Txt(["mudou depois desta mudança; desfaça primeiro as mais novas", "changed after this change; undo the newer ones first"]);
    /// `cli.historico.cena`
    pub const HISTORICO_CENA: Txt = Txt(["a cena '{cena}' {depois}", "the scene '{cena}' {depois}"]);
    /// `cli.historico.script`
    pub const HISTORICO_SCRIPT: Txt = Txt(["o script '{arquivo}' {depois}", "the script '{arquivo}' {depois}"]);
    /// `cli.historico.nao_gravou`
    pub const HISTORICO_NAO_GRAVOU: Txt = Txt(["o histórico não gravou a volta", "the history did not save the undo"]);
    /// `cli.historico.ja_desfeita`
    pub const HISTORICO_JA_DESFEITA: Txt = Txt(["a mudança {n} não está no histórico ou já foi desfeita", "change {n} is not in the history or was already undone"]);
    /// `cli.arquivos.nome`
    pub const ARQUIVOS_NOME: Txt = Txt(["nome inválido '{nome}': use letras, números, _ ou -", "invalid name '{nome}': use letters, numbers, _ or -"]);
    /// `cli.arquivos.ja_existe`
    pub const ARQUIVOS_JA_EXISTE: Txt = Txt(["já existe {arquivo}", "{arquivo} already exists"]);
    /// `cli.arquivos.cena_existe`
    pub const ARQUIVOS_CENA_EXISTE: Txt = Txt(["a cena '{nome}' já existe", "the scene '{nome}' already exists"]);
    /// `cli.arquivos.nao_arquivo`
    pub const ARQUIVOS_NAO_ARQUIVO: Txt = Txt(["'{arquivo}' não é um arquivo", "'{arquivo}' is not a file"]);
    /// `cli.arquivos.so_pastas`
    pub const ARQUIVOS_SO_PASTAS: Txt = Txt(["só arquivos dentro das pastas do projeto", "only files inside the project folders"]);
    /// `cli.arquivos.nao_existe`
    pub const ARQUIVOS_NAO_EXISTE: Txt = Txt(["'{arquivo}' não existe", "'{arquivo}' does not exist"]);
    /// `cli.arquivos.pasta_do_projeto`
    pub const ARQUIVOS_PASTA_DO_PROJETO: Txt = Txt(["a pasta {arquivo} faz parte do projeto", "the folder {arquivo} is part of the project"]);
    /// `cli.arquivos.cena_inicial`
    pub const ARQUIVOS_CENA_INICIAL: Txt = Txt(["'{cena}' é a cena inicial; escolha outra cena inicial antes", "'{cena}' is the start scene; choose another start scene first"]);
    /// `cli.arquivos.mover`
    pub const ARQUIVOS_MOVER: Txt = Txt(["não consegui mover {arquivo}: {erro}", "could not move {arquivo}: {erro}"]);
    /// `cli.arquivos.fora_lixeira`
    pub const ARQUIVOS_FORA_LIXEIRA: Txt = Txt(["não está na lixeira", "not in the trash"]);
    /// `cli.arquivos.lixeira_invalida`
    pub const ARQUIVOS_LIXEIRA_INVALIDA: Txt = Txt(["caminho da lixeira inválido", "invalid trash path"]);
    /// `cli.arquivos.outro_existe`
    pub const ARQUIVOS_OUTRO_EXISTE: Txt = Txt(["já existe outro {arquivo}", "another {arquivo} already exists"]);
    /// `cli.ops.caminho`
    pub const OPS_CAMINHO: Txt = Txt(["caminho inválido: '{arquivo}'. Use um caminho relativo dentro do projeto", "invalid path: '{arquivo}'. Use a relative path inside the project"]);
    /// `cli.ops.ler`
    pub const OPS_LER: Txt = Txt(["não consegui ler {arquivo}: {erro}", "could not read {arquivo}: {erro}"]);
    /// `cli.ops.gravar`
    pub const OPS_GRAVAR: Txt = Txt(["não consegui gravar {arquivo}: {erro}", "could not save {arquivo}: {erro}"]);
    /// `cli.ops.sem_id`
    pub const OPS_SEM_ID: Txt = Txt(["item {i}: falta o campo \"id\"", "item {i}: the \"id\" field is missing"]);
    /// `cli.ops.objeto`
    pub const OPS_OBJETO: Txt = Txt(["objeto '{id}': {erro}", "object '{id}': {erro}"]);
    /// `cli.ops.objeto_sumiu`
    pub const OPS_OBJETO_SUMIU: Txt = Txt(["objeto '{id}' não existe", "object '{id}' does not exist"]);
    /// `cli.ops.projeto_existe`
    pub const OPS_PROJETO_EXISTE: Txt = Txt(["já existe um projeto em {pasta}", "there is already a project in {pasta}"]);
    /// `cli.idiomas.texto`
    pub const IDIOMAS_TEXTO: Txt = Txt(["\"{chave}\" precisa ser texto, veio {v}", "\"{chave}\" must be text, got {v}"]);
    /// `cli.idiomas.codigo`
    pub const IDIOMAS_CODIGO: Txt = Txt(["código de idioma inválido: '{codigo}'. Use como pt, en, es ou pt-br", "invalid language code: '{codigo}'. Use one like pt, en, es or pt-br"]);
    /// `cli.idiomas.chave_vazia`
    pub const IDIOMAS_CHAVE_VAZIA: Txt = Txt(["chave vazia", "empty key"]);
    /// `cli.tempo_real.porta`
    pub const TEMPO_REAL_PORTA: Txt = Txt(["tempo real: não consegui abrir a porta local: {erro}", "live editing: could not open the local port: {erro}"]);
    /// `cli.tempo_real.endereco`
    pub const TEMPO_REAL_ENDERECO: Txt = Txt(["endereço vazio", "empty address"]);
    /// `cli.tempo_real.outro`
    pub const TEMPO_REAL_OUTRO: Txt = Txt(["não é o editor da Forja: {erro}", "this is not the Forja editor: {erro}"]);
    /// `cli.build.could_not_run`
    pub const BUILD_COULD_NOT_RUN: Txt = Txt(["{what}: não deu para rodar ({erro})", "{what}: could not run ({erro})"]);
    /// `cli.build.failed`
    pub const BUILD_FAILED: Txt = Txt(["{what} falhou: {a}", "{what} failed: {a}"]);
    /// `cli.build.the_store_package_does_not`
    pub const BUILD_THE_STORE_PACKAGE_DOES_NOT: Txt = Txt(["O pacote da loja não abre no modo de teste. Use o alvo android.", "The store package does not open in Test mode. Use the android target."]);
    /// `cli.build.open_the_project_in_the`
    pub const BUILD_OPEN_THE_PROJECT_IN_THE: Txt = Txt(["Abra o projeto no editor (ou rode `forja live`) para o celular receber as mudanças ao vivo.", "Open the project in the editor (or run `forja live`) so the phone gets your changes live."]);
    /// `cli.build.warning`
    pub const BUILD_WARNING: Txt = Txt(["aviso: {motivo}", "warning: {motivo}"]);
    /// `cli.build.opening_the_game_on_the`
    pub const BUILD_OPENING_THE_GAME_ON_THE: Txt = Txt(["Abrindo o jogo no celular", "Opening the game on the phone"]);
    /// `cli.build.change_something_in_the_editor`
    pub const BUILD_CHANGE_SOMETHING_IN_THE_EDITOR: Txt = Txt(["Mude algo no editor: a cena e os scripts mudam no celular na hora.", "Change something in the editor: the scene and scripts update on the phone right away."]);
    /// `cli.build.preparing_the_test_app_only`
    pub const BUILD_PREPARING_THE_TEST_APP_ONLY: Txt = Txt(["Preparando o app de teste (só na primeira vez ou quando o motor muda)", "Preparing the test app (only the first time or when the engine changes)"]);
    /// `cli.build.the_test_app_was_not`
    pub const BUILD_THE_TEST_APP_WAS_NOT: Txt = Txt(["o app de teste não gerou: {motivo}", "the test app was not built: {motivo}"]);
    /// `cli.build.the_build_finished_without_an`
    pub const BUILD_THE_BUILD_FINISHED_WITHOUT_AN: Txt = Txt(["o build terminou sem APK. Abra o registro do build para ver o motivo", "the build finished without an APK. Open the build log to see why"]);
    /// `cli.build.looking_for_the_android_emulator`
    pub const BUILD_LOOKING_FOR_THE_ANDROID_EMULATOR: Txt = Txt(["Procurando o emulador Android", "Looking for the Android emulator"]);
    /// `cli.build.installing_the_test_app_on`
    pub const BUILD_INSTALLING_THE_TEST_APP_ON: Txt = Txt(["Instalando o app de teste no emulador", "Installing the test app on the emulator"]);
    /// `cli.build.install_the_test_app`
    pub const BUILD_INSTALL_THE_TEST_APP: Txt = Txt(["instalar o app de teste", "install the test app"]);
    /// `cli.build.connecting_the_app_to_the`
    pub const BUILD_CONNECTING_THE_APP_TO_THE: Txt = Txt(["Ligando o app ao editor", "Connecting the app to the editor"]);
    /// `cli.build.connect_the_app_to_the`
    pub const BUILD_CONNECT_THE_APP_TO_THE: Txt = Txt(["ligar o app ao editor", "connect the app to the editor"]);
    /// `cli.build.open_the_game`
    pub const BUILD_OPEN_THE_GAME: Txt = Txt(["abrir o jogo", "open the game"]);
    /// `cli.build.opening_the_game_on_the_2`
    pub const BUILD_OPENING_THE_GAME_ON_THE_2: Txt = Txt(["Abrindo o jogo no emulador", "Opening the game on the emulator"]);
    /// `cli.build.change_something_in_the_editor_2`
    pub const BUILD_CHANGE_SOMETHING_IN_THE_EDITOR_2: Txt = Txt(["Mude algo no editor: cena, scripts, imagens e sons chegam ao emulador na hora.", "Change something in the editor: scenes, scripts, images and sounds reach the emulator right away."]);
    /// `cli.build.the_test_app_is_not`
    pub const BUILD_THE_TEST_APP_IS_NOT: Txt = Txt(["O app de teste não está instalado. Clique em Ver no celular.", "The test app is not installed. Click See on phone."]);
    /// `cli.build.no_android_emulator_is_running`
    pub const BUILD_NO_ANDROID_EMULATOR_IS_RUNNING: Txt = Txt(["Nenhum emulador Android ligado e o emulador do SDK não foi encontrado. Rode: forja doctor android", "No Android emulator is running and the SDK emulator was not found. Run: forja doctor android"]);
    /// `cli.build.no_emulator_has_been_created`
    pub const BUILD_NO_EMULATOR_HAS_BEEN_CREATED: Txt = Txt(["Nenhum emulador criado. No Android Studio: Device Manager > Create Virtual Device.", "No emulator has been created. In Android Studio: Device Manager > Create Virtual Device."]);
    /// `cli.build.starting_the_emulator_it_can`
    pub const BUILD_STARTING_THE_EMULATOR_IT_CAN: Txt = Txt(["Ligando o emulador {avd} (pode levar um minuto)", "Starting the {avd} emulator (it can take a minute)"]);
    /// `cli.build.start_the_emulator`
    pub const BUILD_START_THE_EMULATOR: Txt = Txt(["ligar o emulador: {erro}", "start the emulator: {erro}"]);
    /// `cli.build.waiting_for_the_emulator_to`
    pub const BUILD_WAITING_FOR_THE_EMULATOR_TO: Txt = Txt(["Esperando o emulador {avd} terminar de ligar", "Waiting for the {avd} emulator to finish starting"]);
    /// `cli.build.the_emulator_did_not_finish`
    pub const BUILD_THE_EMULATOR_DID_NOT_FINISH: Txt = Txt(["O emulador {avd} não terminou de iniciar em 4 minutos. Feche-o e clique em Ver no celular de novo.", "The {avd} emulator did not finish starting in 4 minutes. Close it and click See on phone again."]);
    /// `cli.build.no_iphone_simulator_is_installed`
    pub const BUILD_NO_IPHONE_SIMULATOR_IS_INSTALLED: Txt = Txt(["Nenhum simulador de iPhone instalado. No Xcode: Settings > Components.", "No iPhone simulator is installed. In Xcode: Settings > Components."]);
    /// `cli.build.starting_the_simulator`
    pub const BUILD_STARTING_THE_SIMULATOR: Txt = Txt(["Ligando o simulador {name}", "Starting the {name} simulator"]);
    /// `cli.build.start_the_simulator`
    pub const BUILD_START_THE_SIMULATOR: Txt = Txt(["ligar o simulador", "start the simulator"]);
    /// `cli.build.looking_for_the_iphone_simulator`
    pub const BUILD_LOOKING_FOR_THE_IPHONE_SIMULATOR: Txt = Txt(["Procurando o simulador de iPhone", "Looking for the iPhone simulator"]);
    /// `cli.build.installing_on_the_simulator`
    pub const BUILD_INSTALLING_ON_THE_SIMULATOR: Txt = Txt(["Instalando no simulador", "Installing on the simulator"]);
    /// `cli.build.install_the_app`
    pub const BUILD_INSTALL_THE_APP: Txt = Txt(["instalar o app", "install the app"]);
    /// `cli.build.to_see_the_iphone_on`
    pub const BUILD_TO_SEE_THE_IPHONE_ON: Txt = Txt(["Para ver o iPhone na tela, instale o Simulator no Xcode (Settings > Components). O jogo já está rodando no simulador, sem janela.", "To see the iPhone on screen, install Simulator in Xcode (Settings > Components). The game is already running on the simulator, without a window."]);
    /// `cli.build.an_editor_or_forja_live`
    pub const BUILD_AN_EDITOR_OR_FORJA_LIVE: Txt = Txt(["Já tem um editor (ou forja live) aberto neste projeto, na porta {port}. Feche-o ou use esse.", "An editor (or forja live) is already open for this project, on port {port}. Close it or use that one."]);
    /// `cli.build.leave_this_open_in_another`
    pub const BUILD_LEAVE_THIS_OPEN_IN_ANOTHER: Txt = Txt(["Deixe aberto. Em outra janela: forja device android (ou ios_simulator).", "Leave this open. In another window: forja device android (or ios_simulator)."]);
    /// `cli.build.failed_2`
    pub const BUILD_FAILED_2: Txt = Txt(["{cmd} falhou", "{cmd} failed"]);
    /// `cli.build.installed`
    pub const BUILD_INSTALLED: Txt = Txt(["{t} instalado", "{t} installed"]);
    /// `cli.build.not_installed`
    pub const BUILD_NOT_INSTALLED: Txt = Txt(["{t} não instalado", "{t} not installed"]);
    /// `cli.build.rust_target`
    pub const BUILD_RUST_TARGET: Txt = Txt(["Alvo do Rust", "Rust target"]);
    /// `cli.build.in_the_engine_folder_rustup`
    pub const BUILD_IN_THE_ENGINE_FOLDER_RUSTUP: Txt = Txt(["Na pasta da engine: rustup target add {t}", "In the engine folder: rustup target add {t}"]);
    /// `cli.build.nothing_in`
    pub const BUILD_NOTHING_IN: Txt = Txt(["nada em {a}", "nothing in {a}"]);
    /// `cli.build.install_android_studio_and_the`
    pub const BUILD_INSTALL_ANDROID_STUDIO_AND_THE: Txt = Txt(["Instale o Android Studio e o Android SDK pelo SDK Manager, ou defina ANDROID_HOME", "Install Android Studio and the Android SDK from the SDK Manager, or set ANDROID_HOME"]);
    /// `cli.build.android_platform`
    pub const BUILD_ANDROID_PLATFORM: Txt = Txt(["Plataforma Android", "Android platform"]);
    /// `cli.build.not_installed_gradle_tries_to`
    pub const BUILD_NOT_INSTALLED_GRADLE_TRIES_TO: Txt = Txt(["não instalada; o Gradle tenta baixar sozinho", "not installed; Gradle tries to download it on its own"]);
    /// `cli.build.no_ndk_found`
    pub const BUILD_NO_NDK_FOUND: Txt = Txt(["nenhum NDK encontrado", "no NDK found"]);
    /// `cli.build.java_needs_17_or_newer`
    pub const BUILD_JAVA_NEEDS_17_OR_NEWER: Txt = Txt(["Java {motivo}; precisa do 17 ou mais novo", "Java {motivo}; needs 17 or newer"]);
    /// `cli.build.java_not_found_in`
    pub const BUILD_JAVA_NOT_FOUND_IN: Txt = Txt(["Java não encontrado em {a}", "Java not found in {a}"]);
    /// `cli.build.install_android_studio_it_comes`
    pub const BUILD_INSTALL_ANDROID_STUDIO_IT_COMES: Txt = Txt(["Instale o Android Studio (já traz o Java) ou defina JAVA_HOME com um JDK 17+", "Install Android Studio (it comes with Java) or set JAVA_HOME to a JDK 17+"]);
    /// `cli.build.adb_install_on_a_device`
    pub const BUILD_ADB_INSTALL_ON_A_DEVICE: Txt = Txt(["adb (instalar no aparelho)", "adb (install on a device)"]);
    /// `cli.build.android_emulator`
    pub const BUILD_ANDROID_EMULATOR: Txt = Txt(["Emulador Android", "Android emulator"]);
    /// `cli.build.virtual_device`
    pub const BUILD_VIRTUAL_DEVICE: Txt = Txt(["aparelho virtual: {l}", "virtual device: {l}"]);
    /// `cli.build.no_virtual_device`
    pub const BUILD_NO_VIRTUAL_DEVICE: Txt = Txt(["nenhum aparelho virtual", "no virtual device"]);
    /// `cli.build.android_studio_device_manager_create`
    pub const BUILD_ANDROID_STUDIO_DEVICE_MANAGER_CREATE: Txt = Txt(["Android Studio > Device Manager > criar um aparelho virtual", "Android Studio > Device Manager > create a virtual device"]);
    /// `cli.build.the_ios_app_can_only`
    pub const BUILD_THE_IOS_APP_CAN_ONLY: Txt = Txt(["o app de iOS só pode ser gerado num Mac", "the iOS app can only be built on a Mac"]);
    /// `cli.build.use_a_mac_with_xcode`
    pub const BUILD_USE_A_MAC_WITH_XCODE: Txt = Txt(["Use um Mac com Xcode", "Use a Mac with Xcode"]);
    /// `cli.build.only_the_command_line_tools`
    pub const BUILD_ONLY_THE_COMMAND_LINE_TOOLS: Txt = Txt(["só as Command Line Tools ({p})", "only the Command Line Tools ({p})"]);
    /// `cli.build.install_xcode_from_the_app`
    pub const BUILD_INSTALL_XCODE_FROM_THE_APP: Txt = Txt(["Instale o Xcode pela App Store e rode: sudo xcode-select -s /Applications/Xcode.app", "Install Xcode from the App Store and run: sudo xcode-select -s /Applications/Xcode.app"]);
    /// `cli.build.ios_simulator_sdk`
    pub const BUILD_IOS_SIMULATOR_SDK: Txt = Txt(["SDK do simulador iOS", "iOS simulator SDK"]);
    /// `cli.build.open_xcode_settings_components_and`
    pub const BUILD_OPEN_XCODE_SETTINGS_COMPONENTS_AND: Txt = Txt(["Abra o Xcode > Settings > Components e instale a plataforma iOS", "Open Xcode > Settings > Components and install the iOS platform"]);
    /// `cli.build.simulator_open`
    pub const BUILD_SIMULATOR_OPEN: Txt = Txt(["Simulador aberto", "Simulator open"]);
    /// `cli.build.simulator_s_running`
    pub const BUILD_SIMULATOR_S_RUNNING: Txt = Txt(["{booted} simulador(es) ligado(s)", "{booted} simulator(s) running"]);
    /// `cli.build.open_the_simulator_app_xcode`
    pub const BUILD_OPEN_THE_SIMULATOR_APP_XCODE: Txt = Txt(["Abra o app Simulator (Xcode > Open Developer Tool > Simulator)", "Open the Simulator app (Xcode > Open Developer Tool > Simulator)"]);
    /// `cli.build.install_rust_https_rustup_rs`
    pub const BUILD_INSTALL_RUST_HTTPS_RUSTUP_RS: Txt = Txt(["Instale o Rust (https://rustup.rs) e, na pasta da engine, rode: rustup show", "Install Rust (https://rustup.rs) and, in the engine folder, run: rustup show"]);
    /// `cli.build.extra_pack_mb_files_copied`
    pub const BUILD_EXTRA_PACK_MB_FILES_COPIED: Txt = Txt(["pacote extra '{a}' ({b}): {c} MB, {d} arquivos copiados, {f} iguais", "extra pack '{a}' ({b}): {c} MB, {d} files copied, {f} unchanged"]);
    /// `cli.build.extra_packs_mb_in_total`
    pub const BUILD_EXTRA_PACKS_MB_IN_TOTAL: Txt = Txt(["Pacotes extras: {a}, {b} MB no total", "Extra packs: {a}, {b} MB in total"]);
    /// `cli.build.checking_scenes_and_scripts`
    pub const BUILD_CHECKING_SCENES_AND_SCRIPTS: Txt = Txt(["Conferindo cenas e scripts", "Checking scenes and scripts"]);
    /// `cli.build.nothing_changed_since_the_last`
    pub const BUILD_NOTHING_CHANGED_SINCE_THE_LAST: Txt = Txt(["nada mudou desde o último build: o mesmo arquivo, sem compilar nem montar de novo", "nothing changed since the last build: same file, no new compile or packaging"]);
    /// `cli.build.fast_path_did_not_work`
    pub const BUILD_FAST_PATH_DID_NOT_WORK: Txt = Txt(["caminho rápido não deu ({erro}); montando com o Gradle", "fast path did not work ({erro}); building with Gradle"]);
    /// `cli.build.building_with_gradle`
    pub const BUILD_BUILDING_WITH_GRADLE: Txt = Txt(["montando com o Gradle: {motivo}", "building with Gradle: {motivo}"]);
    /// `cli.build.checking_the_tools_on_this`
    pub const BUILD_CHECKING_THE_TOOLS_ON_THIS: Txt = Txt(["Conferindo as ferramentas do computador", "Checking the tools on this computer"]);
    /// `cli.build.compiling_the_game_for_ios`
    pub const BUILD_COMPILING_THE_GAME_FOR_IOS: Txt = Txt(["Compilando o jogo para iOS (a primeira vez leva alguns minutos)", "Compiling the game for iOS (the first time takes a few minutes)"]);
    /// `cli.build.compile_for_ios`
    pub const BUILD_COMPILE_FOR_IOS: Txt = Txt(["compilar para iOS", "compile for iOS"]);
    /// `cli.build.packaging_the_app_with_the`
    pub const BUILD_PACKAGING_THE_APP_WITH_THE: Txt = Txt(["Montando o app com os arquivos do jogo", "Packaging the app with the game files"]);
    /// `cli.build.game_files_copied_unchanged_deleted`
    pub const BUILD_GAME_FILES_COPIED_UNCHANGED_DELETED: Txt = Txt(["arquivos do jogo: {a} copiados, {b} iguais, {c} apagados", "game files: {a} copied, {b} unchanged, {c} deleted"]);
    /// `cli.build.signing_for_the_simulator`
    pub const BUILD_SIGNING_FOR_THE_SIMULATOR: Txt = Txt(["Assinando para o simulador", "Signing for the simulator"]);
    /// `cli.build.sign_for_the_simulator`
    pub const BUILD_SIGN_FOR_THE_SIMULATOR: Txt = Txt(["assinar para o simulador", "sign for the simulator"]);
    /// `cli.build.preparing_the_android_project_with`
    pub const BUILD_PREPARING_THE_ANDROID_PROJECT_WITH: Txt = Txt(["Preparando o projeto Android com os arquivos do jogo", "Preparing the Android project with the game files"]);
    /// `cli.build.native_android_files_placed_over`
    pub const BUILD_NATIVE_ANDROID_FILES_PLACED_OVER: Txt = Txt(["native/android: {a} arquivos por cima do que o Forja gerou", "native/android: {a} files placed over what Forja generated"]);
    /// `cli.build.rust_target_for`
    pub const BUILD_RUST_TARGET_FOR: Txt = Txt(["Alvo do Rust para {a}", "Rust target for {a}"]);
    /// `cli.build.not_installed_2`
    pub const BUILD_NOT_INSTALLED_2: Txt = Txt(["não instalado", "not installed"]);
    /// `cli.build.building_an_unsigned_aab_for`
    pub const BUILD_BUILDING_AN_UNSIGNED_AAB_FOR: Txt = Txt(["Montando o AAB sem assinatura, só para prova local (Gradle)", "Building an unsigned AAB, for local testing only (Gradle)"]);
    /// `cli.build.building_the_signed_aab_for`
    pub const BUILD_BUILDING_THE_SIGNED_AAB_FOR: Txt = Txt(["Montando o AAB assinado para a Play (Gradle)", "Building the signed AAB for Google Play (Gradle)"]);
    /// `cli.build.building_the_apk_gradle`
    pub const BUILD_BUILDING_THE_APK_GRADLE: Txt = Txt(["Montando o APK (Gradle)", "Building the APK (Gradle)"]);
    /// `cli.build.build_the_aab`
    pub const BUILD_BUILD_THE_AAB: Txt = Txt(["montar o AAB", "build the AAB"]);
    /// `cli.build.build_the_apk`
    pub const BUILD_BUILD_THE_APK: Txt = Txt(["montar o APK", "build the APK"]);
    /// `cli.build.gradle_finished_without_making_the`
    pub const BUILD_GRADLE_FINISHED_WITHOUT_MAKING_THE: Txt = Txt(["o Gradle terminou sem gerar o AAB", "Gradle finished without making the AAB. Open the build log to see why"]);
    /// `cli.build.unsigned_aab_only_for_local`
    pub const BUILD_UNSIGNED_AAB_ONLY_FOR_LOCAL: Txt = Txt(["AAB sem assinatura: só para prova local com o bundletool; a Play não aceita.", "Unsigned AAB: only for local testing with bundletool. Google Play does not accept it."]);
    /// `cli.build.gradle_finished_without_making_the_2`
    pub const BUILD_GRADLE_FINISHED_WITHOUT_MAKING_THE_2: Txt = Txt(["o Gradle terminou sem gerar o APK", "Gradle finished without making the APK. Open the build log to see why"]);
    /// `cli.build.upload_the_aab_in_the`
    pub const BUILD_UPLOAD_THE_AAB_IN_THE: Txt = Txt(["Envie o .aab na Play Console (teste interno). O Forja não publica sozinho.", "Upload the .aab in the Play Console (internal testing). Forja does not publish on its own."]);
    /// `cli.build.android_ndk_not_found_run`
    pub const BUILD_ANDROID_NDK_NOT_FOUND_RUN: Txt = Txt(["NDK do Android não encontrado. Rode: forja doctor android", "Android NDK not found. Run: forja doctor android"]);
    /// `cli.build.compiling_the_game_for_android`
    pub const BUILD_COMPILING_THE_GAME_FOR_ANDROID: Txt = Txt(["Compilando o jogo para Android (a primeira vez leva alguns minutos)", "Compiling the game for Android (the first time takes a few minutes)"]);
    /// `cli.build.compile_for_android`
    pub const BUILD_COMPILE_FOR_ANDROID: Txt = Txt(["compilar para Android", "compile for Android"]);
    /// `cli.build.updating_the_game_files`
    pub const BUILD_UPDATING_THE_GAME_FILES: Txt = Txt(["Atualizando os arquivos do jogo", "Updating the game files"]);
    /// `cli.build.replacing_what_changed_inside_the`
    pub const BUILD_REPLACING_WHAT_CHANGED_INSIDE_THE: Txt = Txt(["Trocando o que mudou dentro do APK e assinando", "Replacing what changed inside the APK and signing"]);
    /// `cli.build.no_gradle_game_files_replaced`
    pub const BUILD_NO_GRADLE_GAME_FILES_REPLACED: Txt = Txt(["sem Gradle: {a} arquivos do jogo trocados{b}", "no Gradle: {a} game files replaced{b}"]);
    /// `cli.build.warning_could_not_make_the`
    pub const BUILD_WARNING_COULD_NOT_MAKE_THE: Txt = Txt(["aviso: não deu para gerar o ícone {px}x{px} de {a} ({erro}); o app fica com o ícone padrão", "warning: could not make the {px}x{px} icon from {a} ({erro}); the app keeps the default icon"]);
    /// `cli.build.build_failed`
    pub const BUILD_BUILD_FAILED: Txt = Txt(["montar falhou", "build failed"]);
    /// `cli.build.forja_signing_keystore_path_outside`
    pub const BUILD_FORJA_SIGNING_KEYSTORE_PATH_OUTSIDE: Txt = Txt(["forja signing --keystore /caminho/fora/do/projeto/upload.jks --alias upload (para {bundle})", "forja signing --keystore /path/outside/the/project/upload.jks --alias upload (for {bundle})"]);
    /// `cli.build.does_not_exist`
    pub const BUILD_DOES_NOT_EXIST: Txt = Txt(["{a} não existe", "{a} does not exist"]);
    /// `cli.build.no_upload_key_saved`
    pub const BUILD_NO_UPLOAD_KEY_SAVED: Txt = Txt(["nenhuma chave de envio registrada", "no upload key saved"]);
    /// `cli.build.android_upload_key`
    pub const BUILD_ANDROID_UPLOAD_KEY: Txt = Txt(["Chave de envio do Android", "Android upload key"]);
    /// `cli.build.save_the_key_it_stays`
    pub const BUILD_SAVE_THE_KEY_IT_STAYS: Txt = Txt(["Registre a chave (fica fora do projeto): {set}. No CI: FORJA_ANDROID_KEYSTORE com o caminho da chave decodificada", "Save the key (it stays outside the project): {set}. On CI: FORJA_ANDROID_KEYSTORE with the path of the decoded key"]);
    /// `cli.build.key_name_alias`
    pub const BUILD_KEY_NAME_ALIAS: Txt = Txt(["Nome (alias) da chave", "Key name (alias)"]);
    /// `cli.build.not_set`
    pub const BUILD_NOT_SET: Txt = Txt(["não informado", "not set"]);
    /// `cli.build.set_the_alias_on_ci`
    pub const BUILD_SET_THE_ALIAS_ON_CI: Txt = Txt(["Informe o alias: {set}. No CI: FORJA_ANDROID_KEY_ALIAS", "Set the alias: {set}. On CI: FORJA_ANDROID_KEY_ALIAS"]);
    /// `cli.build.key_password`
    pub const BUILD_KEY_PASSWORD: Txt = Txt(["Senha da chave", "Key password"]);
    /// `cli.build.not_found_in_the_macos`
    pub const BUILD_NOT_FOUND_IN_THE_MACOS: Txt = Txt(["não achada no Chaves do macOS nem em FORJA_ANDROID_STORE_PASSWORD", "not found in the macOS Keychain or in FORJA_ANDROID_STORE_PASSWORD"]);
    /// `cli.build.save_the_password_in_project`
    pub const BUILD_SAVE_THE_PASSWORD_IN_PROJECT: Txt = Txt(["Guarde a senha em Configurações do projeto > Assinatura, ou no Terminal (ele pergunta, nada fica no histórico): security add-generic-password -s {keychain_android} -a {bundle} -w", "Save the password in Project settings > Signing, or in Terminal (it asks for it, nothing stays in the history): security add-generic-password -s {keychain_android} -a {bundle} -w"]);
    /// `cli.build.saving_the_password_only_works`
    pub const BUILD_SAVING_THE_PASSWORD_ONLY_WORKS: Txt = Txt(["guardar a senha só funciona no macOS. No Linux e no CI, use a variável FORJA_ANDROID_STORE_PASSWORD", "Saving the password only works on macOS. On Linux and on CI, use the FORJA_ANDROID_STORE_PASSWORD variable"]);
    /// `cli.build.the_password_is_empty_type`
    pub const BUILD_THE_PASSWORD_IS_EMPTY_TYPE: Txt = Txt(["A senha está vazia. Digite a senha da chave", "The password is empty. Type the key password"]);
    /// `cli.build.the_password_has_a_line`
    pub const BUILD_THE_PASSWORD_HAS_A_LINE: Txt = Txt(["A senha tem quebra de linha. Digite tudo numa linha só", "The password has a line break. Type it on a single line"]);
    /// `cli.build.the_macos_keychain_did_not`
    pub const BUILD_THE_MACOS_KEYCHAIN_DID_NOT: Txt = Txt(["o Chaves do macOS não guardou a senha ({a})", "the macOS Keychain did not save the password ({a})"]);
    /// `cli.build.no_details`
    pub const BUILD_NO_DETAILS: Txt = Txt(["sem detalhe", "no details"]);
    /// `cli.build.the_macos_keychain_did_not_2`
    pub const BUILD_THE_MACOS_KEYCHAIN_DID_NOT_2: Txt = Txt(["o Chaves do macOS não guardou a senha", "the macOS Keychain did not save the password"]);
    /// `cli.build.apple_team_id`
    pub const BUILD_APPLE_TEAM_ID: Txt = Txt(["Team ID da Apple", "Apple Team ID"]);
    /// `cli.build.copy_it_from_developer_apple`
    pub const BUILD_COPY_IT_FROM_DEVELOPER_APPLE: Txt = Txt(["Copie em developer.apple.com > Membership (10 letras e números)", "Copy it from developer.apple.com > Membership (10 letters and digits)"]);
    /// `cli.build.does_not_look_like_a`
    pub const BUILD_DOES_NOT_LOOK_LIKE_A: Txt = Txt(["{t} não parece um Team ID", "{t} does not look like a Team ID"]);
    /// `cli.build.it_has_10_capital_letters`
    pub const BUILD_IT_HAS_10_CAPITAL_LETTERS: Txt = Txt(["São 10 letras maiúsculas e números, como A1B2C3D4E5", "It has 10 capital letters and digits, like A1B2C3D4E5"]);
    /// `cli.build.api_key_p8`
    pub const BUILD_API_KEY_P8: Txt = Txt(["Chave da API (.p8)", "API key (.p8)"]);
    /// `cli.build.download_the_key_in_app`
    pub const BUILD_DOWNLOAD_THE_KEY_IN_APP: Txt = Txt(["Baixe a chave em App Store Connect > Usuários e acesso > Integrações e guarde fora do projeto", "Download the key in App Store Connect > Users and Access > Integrations and keep it outside the project"]);
    /// `cli.build.check_the_path_of_the`
    pub const BUILD_CHECK_THE_PATH_OF_THE: Txt = Txt(["Confira o caminho do arquivo AuthKey_XXXX.p8", "Check the path of the AuthKey_XXXX.p8 file"]);
    /// `cli.build.is_inside_the_project`
    pub const BUILD_IS_INSIDE_THE_PROJECT: Txt = Txt(["está dentro do projeto", "is inside the project"]);
    /// `cli.build.move_the_p8_outside_the`
    pub const BUILD_MOVE_THE_P8_OUTSIDE_THE: Txt = Txt(["Mova o .p8 para fora do projeto (iria para o repositório)", "Move the .p8 outside the project (it would go into the repository)"]);
    /// `cli.build.copy_it_from_app_store`
    pub const BUILD_COPY_IT_FROM_APP_STORE: Txt = Txt(["Copie em App Store Connect > Usuários e acesso > Integrações (um UUID)", "Copy it from App Store Connect > Users and Access > Integrations (a UUID)"]);
    /// `cli.build.does_not_look_like_an`
    pub const BUILD_DOES_NOT_LOOK_LIKE_AN: Txt = Txt(["{t} não parece um Issuer ID", "{t} does not look like an Issuer ID"]);
    /// `cli.build.it_is_a_uuid_like`
    pub const BUILD_IT_IS_A_UUID_LIKE: Txt = Txt(["É um UUID, como 57246542-96fe-1a63-e053-0824d011072a", "It is a UUID, like 57246542-96fe-1a63-e053-0824d011072a"]);
    /// `cli.build.it_shows_next_to_the`
    pub const BUILD_IT_SHOWS_NEXT_TO_THE: Txt = Txt(["Aparece ao lado da chave em Integrações (10 letras e números)", "It shows next to the key in Integrations (10 letters and digits)"]);
    /// `cli.build.does_not_look_like_a_2`
    pub const BUILD_DOES_NOT_LOOK_LIKE_A_2: Txt = Txt(["{t} não parece um Key ID", "{t} does not look like a Key ID"]);
    /// `cli.build.it_has_10_capital_letters_2`
    pub const BUILD_IT_HAS_10_CAPITAL_LETTERS_2: Txt = Txt(["São 10 letras maiúsculas e números", "It has 10 capital letters and digits"]);
    /// `cli.build.cannot_be_inside_the_project`
    pub const BUILD_CANNOT_BE_INSIDE_THE_PROJECT: Txt = Txt(["{what} não pode ficar dentro do projeto (iria para o repositório). Guarde fora, como em ~/chaves/", "{what} cannot be inside the project (it would go into the repository). Keep it outside, like in ~/keys/"]);
    /// `cli.build.the_upload_key`
    pub const BUILD_THE_UPLOAD_KEY: Txt = Txt(["a chave de envio", "The upload key"]);
    /// `cli.build.the_apple_api_key`
    pub const BUILD_THE_APPLE_API_KEY: Txt = Txt(["a chave da API da Apple", "The Apple API key"]);
    /// `cli.build.pack_has_google_play_accepts`
    pub const BUILD_PACK_HAS_GOOGLE_PLAY_ACCEPTS: Txt = Txt(["pacote '{a}' tem {b}; a Play aceita até {c} por pacote: divida as pastas em dois pacotes", "pack '{a}' has {b}; Google Play accepts up to {c} per pack. Split its folders into two packs"]);
    /// `cli.build.the_base_app_has_google`
    pub const BUILD_THE_BASE_APP_HAS_GOOGLE: Txt = Txt(["o app base fica com {a}; a Play aceita até {b}: mande mais pastas para pacotes", "the base app has {a}; Google Play accepts up to {b}. Move more folders into packs"]);
    /// `cli.build.the_base_app_and_install`
    pub const BUILD_THE_BASE_APP_AND_INSTALL: Txt = Txt(["app base e pacotes de instalação somam {a}; a Play aceita até {b}: passe pacotes para fast_follow ou on_demand", "the base app and install-time packs add up to {a}; Google Play accepts up to {b}. Switch some packs to fast_follow or on_demand"]);
    /// `cli.build.fast_follow_and_on_demand`
    pub const BUILD_FAST_FOLLOW_AND_ON_DEMAND: Txt = Txt(["pacotes fast_follow e on_demand somam {a}; a Play aceita até {b}: tire pastas dos pacotes", "fast_follow and on_demand packs add up to {a}; Google Play accepts up to {b}. Remove folders from the packs"]);
    /// `cli.build.extra_packs_google_play_accepts`
    pub const BUILD_EXTRA_PACKS_GOOGLE_PLAY_ACCEPTS: Txt = Txt(["{a} pacotes extras; a Play aceita até {play_packs}", "{a} extra packs; Google Play accepts up to {play_packs}"]);
    /// `cli.build.merge_folders_into_fewer_packs`
    pub const BUILD_MERGE_FOLDERS_INTO_FEWER_PACKS: Txt = Txt(["Junte pastas em menos pacotes", "Merge folders into fewer packs"]);
    /// `cli.build.pack_has_an_invalid_name`
    pub const BUILD_PACK_HAS_AN_INVALID_NAME: Txt = Txt(["pacote '{a}' com nome inválido", "pack '{a}' has an invalid name"]);
    /// `cli.build.use_lowercase_letters_digits_and`
    pub const BUILD_USE_LOWERCASE_LETTERS_DIGITS_AND: Txt = Txt(["Use letras minúsculas, números e _, começando por letra, como cenario_2 (não app nem base)", "Use lowercase letters, digits and _, starting with a letter, like level_2 (not app or base)"]);
    /// `cli.build.no_project_folder_to_save_the_probe`
    pub const BUILD_NO_PROJECT_FOLDER_TO_SAVE_THE_PROBE: Txt = Txt(["sem pasta de projeto para gravar o reflexo", "no project folder to save the probe in"]);
    /// `cli.build.the_object_has_no_reflection_probe`
    pub const BUILD_THE_OBJECT_HAS_NO_REFLECTION_PROBE: Txt = Txt(["o objeto não tem reflexo do lugar (ou a qualidade está baixa)", "the object has no reflection probe (or the quality is low)"]);
    /// `cli.build.the_probe_uses_ready_made_faces_nothing_to_calculate`
    pub const BUILD_THE_PROBE_USES_READY_MADE_FACES_NOTHING_TO_CALCULATE: Txt = Txt(["o reflexo usa faces prontas: nada para calcular", "the probe uses ready-made faces: nothing to calculate"]);
    /// `cli.build.compiling_the_game_for_mac`
    pub const BUILD_COMPILING_THE_GAME_FOR_MAC: Txt = Txt(["Compilando o jogo para Mac (a primeira vez leva alguns minutos)", "Compiling the game for Mac (the first time takes a few minutes)"]);
    /// `cli.build.compiling_the_game_for_windows`
    pub const BUILD_COMPILING_THE_GAME_FOR_WINDOWS: Txt = Txt(["Compilando o jogo para Windows (a primeira vez leva alguns minutos)", "Compiling the game for Windows (the first time takes a few minutes)"]);
    /// `cli.build.compiling_the_game_for_linux`
    pub const BUILD_COMPILING_THE_GAME_FOR_LINUX: Txt = Txt(["Compilando o jogo para Linux (a primeira vez leva alguns minutos)", "Compiling the game for Linux (the first time takes a few minutes)"]);
    /// `cli.build.compiling_the_game_for_the_web`
    pub const BUILD_COMPILING_THE_GAME_FOR_THE_WEB: Txt = Txt(["Compilando o jogo para a Web (a primeira vez leva alguns minutos)", "Compiling the game for the Web (the first time takes a few minutes)"]);
    /// `cli.build.packaging_the_mac_app_with`
    pub const BUILD_PACKAGING_THE_MAC_APP_WITH: Txt = Txt(["Montando o app de Mac com os arquivos do jogo", "Packaging the Mac app with the game files"]);
    /// `cli.build.packaging_the_windows_game_with`
    pub const BUILD_PACKAGING_THE_WINDOWS_GAME_WITH: Txt = Txt(["Montando o jogo para Windows com os arquivos do jogo", "Packaging the Windows game with the game files"]);
    /// `cli.build.packaging_the_linux_game_with`
    pub const BUILD_PACKAGING_THE_LINUX_GAME_WITH: Txt = Txt(["Montando o jogo para Linux com os arquivos do jogo", "Packaging the Linux game with the game files"]);
    /// `cli.build.packaging_the_web_page_with`
    pub const BUILD_PACKAGING_THE_WEB_PAGE_WITH: Txt = Txt(["Montando a página Web com os arquivos do jogo", "Packaging the web page with the game files"]);
    /// `cli.build.signing_for_this_mac_no`
    pub const BUILD_SIGNING_FOR_THIS_MAC_NO: Txt = Txt(["Assinando para este Mac (sem certificado)", "Signing for this Mac (no certificate)"]);
    /// `cli.build.failed_colon`
    pub const BUILD_FAILED_COLON: Txt = Txt(["{what} falhou:", "{what} failed:"]);
    /// `cli.build.compile_for_mac`
    pub const BUILD_COMPILE_FOR_MAC: Txt = Txt(["compilar para Mac", "compile for Mac"]);
    /// `cli.build.compile_for_windows`
    pub const BUILD_COMPILE_FOR_WINDOWS: Txt = Txt(["compilar para Windows", "compile for Windows"]);
    /// `cli.build.compile_for_linux`
    pub const BUILD_COMPILE_FOR_LINUX: Txt = Txt(["compilar para Linux", "compile for Linux"]);
    /// `cli.build.compile_for_the_web`
    pub const BUILD_COMPILE_FOR_THE_WEB: Txt = Txt(["compilar para a Web", "compile for the Web"]);
    /// `cli.build.join_apple_silicon_and_intel`
    pub const BUILD_JOIN_APPLE_SILICON_AND_INTEL: Txt = Txt(["juntar Apple Silicon e Intel", "join Apple Silicon and Intel"]);
    /// `cli.build.sign_the_mac_app`
    pub const BUILD_SIGN_THE_MAC_APP: Txt = Txt(["assinar o app de Mac", "sign the Mac app"]);
    /// `cli.build.compress_the_game_folder`
    pub const BUILD_COMPRESS_THE_GAME_FOLDER: Txt = Txt(["compactar a pasta do jogo", "compress the game folder"]);
    /// `cli.build.prepare_the_webassembly`
    pub const BUILD_PREPARE_THE_WEBASSEMBLY: Txt = Txt(["preparar o WebAssembly", "prepare the WebAssembly"]);
    /// `cli.build.warning_could_not_make_the_mac`
    pub const BUILD_WARNING_COULD_NOT_MAKE_THE_MAC: Txt = Txt(["aviso: não deu para gerar o ícone do Mac de {a} ({erro}); o app fica com o ícone padrão", "warning: could not make the Mac icon from {a} ({erro}); the app keeps the default icon"]);
    /// `cli.build.wasm_opt_mb_to_mb`
    pub const BUILD_WASM_OPT_MB_TO_MB: Txt = Txt(["wasm-opt: de {a} MB para {b} MB", "wasm-opt: {a} MB to {b} MB"]);
    /// `cli.build.warning_wasm_opt_failed_the`
    pub const BUILD_WARNING_WASM_OPT_FAILED_THE: Txt = Txt(["aviso: o wasm-opt falhou; a página fica com o arquivo maior", "warning: wasm-opt failed; the page keeps the bigger file"]);
    /// `cli.build.wasm_opt_not_found_the`
    pub const BUILD_WASM_OPT_NOT_FOUND_THE: Txt = Txt(["wasm-opt não encontrado: a página funciona, só com um download maior", "wasm-opt not found: the page works, only with a bigger download"]);
    /// `cli.build.built_in_s_mb`
    pub const BUILD_BUILT_IN_S_MB: Txt = Txt(["gerado em {s} s, {mb} MB", "built in {s} s, {mb} MB"]);
    /// `cli.build.done`
    pub const BUILD_DONE: Txt = Txt(["Pronto", "Done"]);
    /// `cli.build.rust_target_for_the_other_mac`
    pub const BUILD_RUST_TARGET_FOR_THE_OTHER_MAC: Txt = Txt(["Alvo do Rust para o outro processador do Mac (opcional: um app só para Apple Silicon e Intel)", "Rust target for the other Mac processor (optional: one app for Apple Silicon and Intel)"]);
    /// `cli.build.zig_linker`
    pub const BUILD_ZIG_LINKER: Txt = Txt(["zig (ligador)", "zig (linker)"]);
    /// `cli.build.mingw_w64_linker`
    pub const BUILD_MINGW_W64_LINKER: Txt = Txt(["mingw-w64 (ligador)", "mingw-w64 (linker)"]);
    /// `cli.build.linux_sound_library_libasound2_dev`
    pub const BUILD_LINUX_SOUND_LIBRARY_LIBASOUND2_DEV: Txt = Txt(["Biblioteca de som do Linux (libasound2-dev)", "Linux sound library (libasound2-dev)"]);
    /// `cli.build.sound_library_libasound2_dev`
    pub const BUILD_SOUND_LIBRARY_LIBASOUND2_DEV: Txt = Txt(["Biblioteca de som (libasound2-dev)", "Sound library (libasound2-dev)"]);
    /// `cli.build.wasm_opt_optional_smaller_download`
    pub const BUILD_WASM_OPT_OPTIONAL_SMALLER_DOWNLOAD: Txt = Txt(["wasm-opt (opcional: download menor)", "wasm-opt (optional: smaller download)"]);
    /// `cli.build.test_mode_is_for_phones`
    pub const BUILD_TEST_MODE_IS_FOR_PHONES: Txt = Txt(["O modo de teste é para celular: use o alvo android. Para testar o jogo neste computador, use o Jogar do editor ou `forja play`.", "Test mode is for phones: use the android target. To try the game on this computer, use Play in the editor or `forja play`."]);
    /// `cli.build.pack_is_repeated`
    pub const BUILD_PACK_IS_REPEATED: Txt = Txt(["pacote '{a}' repetido", "pack '{a}' is repeated"]);
    /// `cli.build.give_each_pack_a_different`
    pub const BUILD_GIVE_EACH_PACK_A_DIFFERENT: Txt = Txt(["Dê um nome diferente a cada pacote", "Give each pack a different name"]);
    /// `cli.build.pack_has_no_folders`
    pub const BUILD_PACK_HAS_NO_FOLDERS: Txt = Txt(["pacote '{a}' sem pastas", "pack '{a}' has no folders"]);
    /// `cli.build.list_the_game_folders_that`
    pub const BUILD_LIST_THE_GAME_FOLDERS_THAT: Txt = Txt(["Liste as pastas do jogo que vão nele, como models/cidade", "List the game folders that go in it, like models/city"]);
    /// `cli.build.pack_folder_cannot_go_in`
    pub const BUILD_PACK_FOLDER_CANNOT_GO_IN: Txt = Txt(["pacote '{a}': pasta '{f}' não pode ir num pacote", "pack '{a}': folder '{f}' cannot go in a pack"]);
    /// `cli.build.use_a_game_file_folder`
    pub const BUILD_USE_A_GAME_FILE_FOLDER: Txt = Txt(["Use uma pasta de arquivos do jogo, como models/cidade, images/fase2 ou sounds/musicas (cenas e scripts ficam no app base)", "Use a game file folder, like models/city, images/level2 or sounds/music (scenes and scripts stay in the base app)"]);
    /// `cli.build.pack_folder_does_not_exist`
    pub const BUILD_PACK_FOLDER_DOES_NOT_EXIST: Txt = Txt(["pacote '{a}': a pasta '{f}' não existe", "pack '{a}': folder '{f}' does not exist"]);
    /// `cli.build.create_the_folder_or_remove`
    pub const BUILD_CREATE_THE_FOLDER_OR_REMOVE: Txt = Txt(["Crie a pasta ou tire ela da lista", "Create the folder or remove it from the list"]);
    /// `cli.build.folder_is_in_two_packs`
    pub const BUILD_FOLDER_IS_IN_TWO_PACKS: Txt = Txt(["pasta '{f}' em dois pacotes", "folder '{f}' is in two packs"]);
    /// `cli.build.put_each_folder_in_only`
    pub const BUILD_PUT_EACH_FOLDER_IN_ONLY: Txt = Txt(["Cada pasta vai num pacote só", "Put each folder in only one pack"]);
    /// `cli.build.not_found_inside_the_project`
    pub const BUILD_NOT_FOUND_INSIDE_THE_PROJECT: Txt = Txt(["'{rel}' não encontrado dentro do projeto", "'{rel}' not found inside the project"]);
    /// `cli.build.is_not_a_png`
    pub const BUILD_IS_NOT_A_PNG: Txt = Txt(["'{rel}' não é um PNG", "'{rel}' is not a PNG"]);
    /// `cli.build.invalid_color`
    pub const BUILD_INVALID_COLOR: Txt = Txt(["cor '{a}' inválida", "invalid color '{a}'"]);
    /// `cli.build.use_rrggbb_like_101113`
    pub const BUILD_USE_RRGGBB_LIKE_101113: Txt = Txt(["Use #rrggbb, como #101113", "Use #rrggbb, like #101113"]);
    /// `cli.build.splash_image`
    pub const BUILD_SPLASH_IMAGE: Txt = Txt(["imagem da abertura: {motivo}", "splash image: {motivo}"]);
    /// `cli.build.put_a_png_in_the`
    pub const BUILD_PUT_A_PNG_IN_THE: Txt = Txt(["Coloque um PNG na pasta images e use o caminho dele, como images/logo.png", "Put a PNG in the images folder and use its path, like images/logo.png"]);
    /// `cli.build.invalid_language`
    pub const BUILD_INVALID_LANGUAGE: Txt = Txt(["idioma '{lang}' inválido", "invalid language '{lang}'"]);
    /// `cli.build.use_the_language_code_like`
    pub const BUILD_USE_THE_LANGUAGE_CODE_LIKE: Txt = Txt(["Use o código do idioma, como en, es ou pt-BR", "Use the language code, like en, es or pt-BR"]);
    /// `cli.build.name_in_is_empty_or`
    pub const BUILD_NAME_IN_IS_EMPTY_OR: Txt = Txt(["nome em '{lang}' vazio ou com mais de 50 letras", "name in '{lang}' is empty or longer than 50 characters"]);
    /// `cli.build.use_a_short_name_google`
    pub const BUILD_USE_A_SHORT_NAME_GOOGLE: Txt = Txt(["Use um nome curto; a Play aceita até 30 letras no título", "Use a short name; Google Play accepts up to 30 characters in the title"]);
    /// `cli.build.min_sdk_is_outside_26`
    pub const BUILD_MIN_SDK_IS_OUTSIDE_26: Txt = Txt(["min_sdk {a} fora de 26 a {b}", "min_sdk {a} is outside 26 to {b}"]);
    /// `cli.build.use_26_android_8_or`
    pub const BUILD_USE_26_ANDROID_8_OR: Txt = Txt(["Use 26 (Android 8) ou mais, até o target_sdk", "Use 26 (Android 8) or higher, up to target_sdk"]);
    /// `cli.build.target_sdk_is_outside_34`
    pub const BUILD_TARGET_SDK_IS_OUTSIDE_34: Txt = Txt(["target_sdk {a} fora de 34 a 36", "target_sdk {a} is outside 34 to 36"]);
    /// `cli.build.use_36_google_play_asks`
    pub const BUILD_USE_36_GOOGLE_PLAY_ASKS: Txt = Txt(["Use 36: a Play pede uma API recente", "Use 36: Google Play asks for a recent API level"]);
    /// `cli.build.no_architecture_in_abis`
    pub const BUILD_NO_ARCHITECTURE_IN_ABIS: Txt = Txt(["nenhuma arquitetura em abis", "no architecture in abis"]);
    /// `cli.build.use_at_least_arm64_v8a`
    pub const BUILD_USE_AT_LEAST_ARM64_V8A: Txt = Txt(["Use pelo menos arm64_v8a", "Use at least arm64_v8a"]);
    /// `cli.build.repeated_architecture_in_abis`
    pub const BUILD_REPEATED_ARCHITECTURE_IN_ABIS: Txt = Txt(["arquitetura repetida em abis", "repeated architecture in abis"]);
    /// `cli.build.list_each_one_only_once`
    pub const BUILD_LIST_EACH_ONE_ONLY_ONCE: Txt = Txt(["Liste cada uma uma vez só", "List each one only once"]);
    /// `cli.build.invalid_permission`
    pub const BUILD_INVALID_PERMISSION: Txt = Txt(["permissão '{p}' inválida", "invalid permission '{p}'"]);
    /// `cli.build.use_the_short_name_like`
    pub const BUILD_USE_THE_SHORT_NAME_LIKE: Txt = Txt(["Use o nome curto, como VIBRATE, ou o completo, como com.google.android.gms.permission.AD_ID", "Use the short name, like VIBRATE, or the full one, like com.google.android.gms.permission.AD_ID"]);
    /// `cli.build.invalid_feature`
    pub const BUILD_INVALID_FEATURE: Txt = Txt(["recurso '{a}' inválido", "invalid feature '{a}'"]);
    /// `cli.build.use_the_android_name_like`
    pub const BUILD_USE_THE_ANDROID_NAME_LIKE: Txt = Txt(["Use o nome do Android, como android.hardware.camera", "Use the Android name, like android.hardware.camera"]);
    /// `cli.build.invalid_meta_data`
    pub const BUILD_INVALID_META_DATA: Txt = Txt(["meta_data '{k}' inválido", "invalid meta_data '{k}'"]);
    /// `cli.build.use_letters_digits_and_dots`
    pub const BUILD_USE_LETTERS_DIGITS_AND_DOTS: Txt = Txt(["Use letras, números, _ e pontos, como com.google.android.gms.ads.APPLICATION_ID", "Use letters, digits, _ and dots, like com.google.android.gms.ads.APPLICATION_ID"]);
    /// `cli.build.deep_link_with_invalid_scheme`
    pub const BUILD_DEEP_LINK_WITH_INVALID_SCHEME: Txt = Txt(["deep link com esquema '{a}' inválido", "deep link with invalid scheme '{a}'"]);
    /// `cli.build.use_https_or_your_own`
    pub const BUILD_USE_HTTPS_OR_YOUR_OWN: Txt = Txt(["Use https ou um esquema próprio em minúsculas, como meujogo", "Use https or your own lowercase scheme, like mygame"]);
    /// `cli.build.auto_verify_only_works_for`
    pub const BUILD_AUTO_VERIFY_ONLY_WORKS_FOR: Txt = Txt(["auto_verify só vale para https com host", "auto_verify only works for https with a host"]);
    /// `cli.build.use_scheme_https_and_a`
    pub const BUILD_USE_SCHEME_HTTPS_AND_A: Txt = Txt(["Use scheme https e host, como meujogo.com", "Use scheme https and a host, like mygame.com"]);
    /// `cli.build.invalid_library`
    pub const BUILD_INVALID_LIBRARY: Txt = Txt(["biblioteca '{d}' inválida", "invalid library '{d}'"]);
    /// `cli.build.use_group_name_version_like`
    pub const BUILD_USE_GROUP_NAME_VERSION_LIKE: Txt = Txt(["Use grupo:nome:versão, como com.google.android.play:review:2.0.2", "Use group:name:version, like com.google.android.play:review:2.0.2"]);
    /// `cli.build.invalid_min_ios`
    pub const BUILD_INVALID_MIN_IOS: Txt = Txt(["min_ios '{a}' inválido", "invalid min_ios '{a}'"]);
    /// `cli.build.use_15_0_or_higher`
    pub const BUILD_USE_15_0_OR_HIGHER: Txt = Txt(["Use 15.0 ou mais, como 16.0", "Use 15.0 or higher, like 16.0"]);
    /// `cli.build.no_device_in_devices`
    pub const BUILD_NO_DEVICE_IN_DEVICES: Txt = Txt(["nenhum aparelho em devices", "no device in devices"]);
    /// `cli.build.use_iphone_ipad_or_both`
    pub const BUILD_USE_IPHONE_IPAD_OR_BOTH: Txt = Txt(["Use iphone, ipad ou os dois", "Use iphone, ipad or both"]);
    /// `cli.build.unknown_permission_in_usage`
    pub const BUILD_UNKNOWN_PERMISSION_IN_USAGE: Txt = Txt(["permissão '{k}' desconhecida em usage", "unknown permission '{k}' in usage"]);
    /// `cli.build.use_one_of_these`
    pub const BUILD_USE_ONE_OF_THESE: Txt = Txt(["Use uma destas: {a}", "Use one of these: {a}"]);
    /// `cli.build.reason_for_is_too_short`
    pub const BUILD_REASON_FOR_IS_TOO_SHORT: Txt = Txt(["motivo de '{k}' curto demais", "reason for '{k}' is too short"]);
    /// `cli.build.tell_the_player_why_the`
    pub const BUILD_TELL_THE_PLAYER_WHY_THE: Txt = Txt(["Explique para a pessoa por que o jogo precisa disso; a Apple recusa motivo vago", "Tell the player why the game needs this; Apple rejects vague reasons"]);
    /// `cli.build.invalid_scheme`
    pub const BUILD_INVALID_SCHEME: Txt = Txt(["esquema '{s}' inválido", "invalid scheme '{s}'"]);
    /// `cli.build.use_lowercase_letters_digits_or`
    pub const BUILD_USE_LOWERCASE_LETTERS_DIGITS_OR: Txt = Txt(["Use letras minúsculas, números, +, . ou -, como meujogo", "Use lowercase letters, digits, +, . or -, like mygame"]);
    /// `cli.build.unknown_background_mode`
    pub const BUILD_UNKNOWN_BACKGROUND_MODE: Txt = Txt(["modo em segundo plano '{motivo}' desconhecido", "unknown background mode '{motivo}'"]);
    /// `cli.build.info_plist_cannot_change`
    pub const BUILD_INFO_PLIST_CANNOT_CHANGE: Txt = Txt(["info_plist não pode trocar '{k}'", "info_plist cannot change '{k}'"]);
    /// `cli.build.this_key_comes_from_another`
    pub const BUILD_THIS_KEY_COMES_FROM_ANOTHER: Txt = Txt(["Essa chave sai de outro campo do forja.json (nome, versão, ícone, usage, url_schemes...)", "This key comes from another forja.json field (name, version, icon, usage, url_schemes...)"]);
    /// `cli.build.invalid_key_in_info_plist`
    pub const BUILD_INVALID_KEY_IN_INFO_PLIST: Txt = Txt(["chave '{k}' inválida em info_plist", "invalid key '{k}' in info_plist"]);
    /// `cli.build.use_the_info_plist_key`
    pub const BUILD_USE_THE_INFO_PLIST_KEY: Txt = Txt(["Use o nome da chave do Info.plist, como GADApplicationIdentifier", "Use the Info.plist key name, like GADApplicationIdentifier"]);
    /// `cli.build.is_null`
    pub const BUILD_IS_NULL: Txt = Txt(["'{k}' tem null", "'{k}' is null"]);
    /// `cli.build.info_plist_has_no_null`
    pub const BUILD_INFO_PLIST_HAS_NO_NULL: Txt = Txt(["O Info.plist não tem null; tire o campo ou use texto, número, true/false, lista ou objeto", "Info.plist has no null; remove the field or use text, a number, true/false, a list or an object"]);
    /// `cli.build.phone_services_in_the_app`
    pub const BUILD_PHONE_SERVICES_IN_THE_APP: Txt = Txt(["serviços do celular no app: {a}", "phone services in the app: {a}"]);
    /// `cli.build.phone_services_nothing_changed`
    pub const BUILD_PHONE_SERVICES_NOTHING_CHANGED: Txt = Txt(["serviços do celular: nada mudou desde o último build", "phone services: nothing changed since the last build"]);
    /// `cli.build.compiling_the_phone_services`
    pub const BUILD_COMPILING_THE_PHONE_SERVICES: Txt = Txt(["Compilando os serviços do celular (na primeira vez, baixa as bibliotecas deles)", "Compiling the phone services (the first time downloads their libraries)"]);
    /// `cli.build.download_the_libraries_of_the_phone`
    pub const BUILD_DOWNLOAD_THE_LIBRARIES_OF_THE_PHONE: Txt = Txt(["baixar as bibliotecas dos serviços do celular", "download the libraries of the phone services"]);
    /// `cli.build.compile_the_phone_services`
    pub const BUILD_COMPILE_THE_PHONE_SERVICES: Txt = Txt(["compilar os serviços do celular", "compile the phone services"]);
    /// `cli.build.make_the_phone_services_smaller`
    pub const BUILD_MAKE_THE_PHONE_SERVICES_SMALLER: Txt = Txt(["diminuir os serviços do celular (strip)", "make the phone services smaller (strip)"]);
    /// `cli.build.name_the_phone_services`
    pub const BUILD_NAME_THE_PHONE_SERVICES: Txt = Txt(["dar nome aos serviços do celular", "name the phone services"]);
    /// `cli.build.sign_what_goes_inside_the_app`
    pub const BUILD_SIGN_WHAT_GOES_INSIDE_THE_APP: Txt = Txt(["assinar o que vai dentro do app (codesign)", "sign what goes inside the app (codesign)"]);
    /// `cli.build.notifications_sent_by_a_server`
    pub const BUILD_NOTIFICATIONS_SENT_BY_A_SERVER: Txt = Txt(["os avisos enviados por um servidor (Firebase Cloud Messaging) ainda não funcionam; os que o jogo agenda com notify() funcionam", "notifications sent by a server (Firebase Cloud Messaging) don't work yet; the ones the game schedules with notify() do"]);
    /// `cli.build.the_game_saves_pictures_in_the`
    pub const BUILD_THE_GAME_SAVES_PICTURES_IN_THE: Txt = Txt(["o jogo guarda fotos na galeria, e o iPhone diz o motivo ao jogador. Escreva o motivo em ios.usage.photos_add, no idioma do jogo; por enquanto o app vai com um motivo geral", "the game saves pictures in the gallery, and the iPhone tells the player why. Write the reason in ios.usage.photos_add, in the language of the game; for now the app goes with a general one"]);
    /// `cli.build.firebase_file`
    pub const BUILD_FIREBASE_FILE: Txt = Txt(["Arquivo do Firebase", "Firebase file"]);
    /// `cli.build.is_for_not_for`
    pub const BUILD_IS_FOR_NOT_FOR: Txt = Txt(["{a} é de {b}, não de {c}", "{a} is for {b}, not for {c}"]);
    /// `cli.build.has_no_android_app`
    pub const BUILD_HAS_NO_ANDROID_APP: Txt = Txt(["{a} não tem nenhum app Android", "{a} has no Android app"]);
    /// `cli.build.has_no_bundle_id`
    pub const BUILD_HAS_NO_BUNDLE_ID: Txt = Txt(["{a} não tem o BUNDLE_ID de um app", "{a} has no BUNDLE_ID of an app"]);
    /// `cli.build.in_the_firebase_console_add_an_android`
    pub const BUILD_IN_THE_FIREBASE_CONSOLE_ADD_AN_ANDROID: Txt = Txt(["No console do Firebase, adicione um app Android com o nome do pacote {a}, baixe o google-services.json e ponha em {b}", "In the Firebase console, add an Android app with the package name {a}, download google-services.json and put it in {b}"]);
    /// `cli.build.in_the_firebase_console_add_an_apple`
    pub const BUILD_IN_THE_FIREBASE_CONSOLE_ADD_AN_APPLE: Txt = Txt(["No console do Firebase, adicione um app da Apple com o ID do pacote {a}, baixe o GoogleService-Info.plist e ponha em {b}", "In the Firebase console, add an Apple app with the bundle ID {a}, download GoogleService-Info.plist and put it in {b}"]);
    /// `cli.build.xcode_needs_or_newer`
    pub const BUILD_XCODE_NEEDS_OR_NEWER: Txt = Txt(["Xcode {a}; precisa do {b} ou mais novo", "Xcode {a}; needs {b} or newer"]);
    /// `cli.script.inside`
    pub const SCRIPT_INSIDE: Txt = Txt(["dentro de {f}(): {motivo}", "inside {f}(): {motivo}"]);
    /// `cli.script.does_not_take_value_s`
    pub const SCRIPT_DOES_NOT_TAKE_VALUE_S: Txt = Txt(["{name} não recebe {args} valor(es) desse tipo. Use {a}", "{name} does not take {args} value(s) of this type. Use {a}"]);
    /// `cli.script.the_function_does_not_exist`
    pub const SCRIPT_THE_FUNCTION_DOES_NOT_EXIST: Txt = Txt(["a função {name} não existe. Quis dizer {n}?", "the function {name} does not exist. Did you mean {n}?"]);
    /// `cli.script.the_function_does_not_exist_2`
    pub const SCRIPT_THE_FUNCTION_DOES_NOT_EXIST_2: Txt = Txt(["a função {name} não existe (nem no script, nem na API da Forja)", "the function {name} does not exist (not in the script, not in the Forja API)"]);
    /// `cli.script.the_variable_does_not_exist`
    pub const SCRIPT_THE_VARIABLE_DOES_NOT_EXIST: Txt = Txt(["a variável '{v}' não existe aqui. Crie com let {v} = ... ou guarde em this.{v} para usar em outra função", "the variable '{v}' does not exist here. Create it with let {v} = ... or keep it in this.{v} to use it in another function"]);
    /// `cli.script.the_field_does_not_exist`
    pub const SCRIPT_THE_FIELD_DOES_NOT_EXIST: Txt = Txt(["o campo '{p}' não existe", "the field '{p}' does not exist"]);
    /// `cli.script.this_does_not_exist_here`
    pub const SCRIPT_THIS_DOES_NOT_EXIST_HERE: Txt = Txt(["this não existe aqui. Para usar this dentro de outra função do script, chame com this na frente: this.minha_função()", "this does not exist here. To use this inside another function of the script, call it with this in front: this.my_function()"]);
    /// `cli.script.expected_got`
    pub const SCRIPT_EXPECTED_GOT: Txt = Txt(["esperava {tipo}, veio {tipo_b}", "expected {tipo}, got {tipo_b}"]);
    /// `cli.script.division_by_zero`
    pub const SCRIPT_DIVISION_BY_ZERO: Txt = Txt(["divisão por zero", "division by zero"]);
    /// `cli.script.the_list_has_item_s`
    pub const SCRIPT_THE_LIST_HAS_ITEM_S: Txt = Txt(["a lista tem {n} item(ns) e o índice {i} está fora", "the list has {n} item(s) and index {i} is out of range"]);
    /// `cli.script.the_key_does_not_exist`
    pub const SCRIPT_THE_KEY_DOES_NOT_EXIST: Txt = Txt(["a chave {i} não existe", "the key {i} does not exist"]);
    /// `cli.script.the_script_took_too_long`
    pub const SCRIPT_THE_SCRIPT_TOOK_TOO_LONG: Txt = Txt(["o script demorou demais neste quadro (loop sem fim?) e foi parado", "the script took too long in this frame (endless loop?) and was stopped"]);
    /// `cli.script.a_function_called_itself_too`
    pub const SCRIPT_A_FUNCTION_CALLED_ITSELF_TOO: Txt = Txt(["uma função chamou a si mesma vezes demais e foi parada", "a function called itself too many times and was stopped"]);
    /// `cli.script.too_big`
    pub const SCRIPT_TOO_BIG: Txt = Txt(["{what} grande demais", "{what} too big"]);
    /// `cli.script.a_text_is_too_long`
    pub const SCRIPT_A_TEXT_IS_TOO_LONG: Txt = Txt(["um texto ficou longo demais (o máximo é 65.536 letras; uma com acento conta como 2). Confira o loop que aumenta esse texto, ou divida em uma lista de textos", "a text is too long (the most is 65,536 letters; one with an accent counts as 2). Check the loop that adds to it, or split it into a list of texts"]);
    /// `cli.script.a_list_is_too_long`
    pub const SCRIPT_A_LIST_IS_TOO_LONG: Txt = Txt(["uma lista ficou longa demais (o máximo é 1.000.000 de itens, com os das listas dentro dela). Confira o loop que aumenta essa lista, ou divida em partes", "a list is too long (the most is 1,000,000 items, with the ones of the lists inside it). Check the loop that adds to it, or split it"]);
    /// `cli.script.a_map_is_too_big`
    pub const SCRIPT_A_MAP_IS_TOO_BIG: Txt = Txt(["um mapa ficou grande demais (o máximo é 1.000.000 de campos, com os dos mapas dentro dele). Confira o loop que aumenta esse mapa, ou divida em partes", "a map is too big (the most is 1,000,000 fields, with the ones of the maps inside it). Check the loop that adds to it, or split it"]);
    /// `cli.script.too_much_text_inside`
    pub const SCRIPT_TOO_MUCH_TEXT_INSIDE: Txt = Txt(["uma lista ou um mapa tem texto demais dentro (o máximo é 4.000.000 de letras; uma com acento conta como 2). Confira o loop que aumenta esse texto, ou divida em partes", "a list or a map has too much text inside (the most is 4,000,000 letters; one with an accent counts as 2). Check the loop that adds to it, or split it"]);
    /// `cli.script.the_constant_cannot_be_changed`
    pub const SCRIPT_THE_CONSTANT_CANNOT_BE_CHANGED: Txt = Txt(["não dá para mudar a constante {c}", "the constant {c} cannot be changed"]);
    /// `cli.script.error`
    pub const SCRIPT_ERROR: Txt = Txt(["erro: {v}", "error: {v}"]);
    /// `cli.script.decimal_number`
    pub const SCRIPT_DECIMAL_NUMBER: Txt = Txt(["número com vírgula", "decimal number"]);
    /// `cli.script.true_false`
    pub const SCRIPT_TRUE_FALSE: Txt = Txt(["verdadeiro/falso", "true/false"]);
    /// `cli.script.nothing`
    pub const SCRIPT_NOTHING: Txt = Txt(["nada", "nothing"]);
    /// `cli.script.map`
    pub const SCRIPT_MAP: Txt = Txt(["mapa", "map"]);
    /// `cli.script.the_script_ends_too_early`
    pub const SCRIPT_THE_SCRIPT_ENDS_TOO_EARLY: Txt = Txt(["O script termina no meio: falta fechar algum '}', ')' ou ']'", "The script ends too early: a '}', ')' or ']' is not closed"]);
    /// `cli.script.was_not_expected_here`
    pub const SCRIPT_WAS_NOT_EXPECTED_HERE: Txt = Txt(["'{s}' não era esperado aqui", "'{s}' was not expected here"]);
    /// `cli.script.text_without_closing_quotes_close`
    pub const SCRIPT_TEXT_WITHOUT_CLOSING_QUOTES_CLOSE: Txt = Txt(["Texto sem aspas de fechamento: feche com \" na mesma linha", "Text without closing quotes: close it with \" on the same line"]);
    /// `cli.script.invalid_number`
    pub const SCRIPT_INVALID_NUMBER: Txt = Txt(["Número inválido: '{s}'", "Invalid number: '{s}'"]);
    /// `cli.script.invalid_name_use_letters_numbers`
    pub const SCRIPT_INVALID_NAME_USE_LETTERS_NUMBERS: Txt = Txt(["Nome inválido: '{s}'. Use letras, números e _", "Invalid name: '{s}'. Use letters, numbers and _"]);
    /// `cli.script.invalid_sequence`
    pub const SCRIPT_INVALID_SEQUENCE: Txt = Txt(["Sequência com \\ inválida: '{s}'", "Invalid \\ sequence: '{s}'"]);
    /// `cli.script.invalid_symbol`
    pub const SCRIPT_INVALID_SYMBOL: Txt = Txt(["Símbolo inválido: '{s}'", "Invalid symbol: '{s}'"]);
    /// `cli.script.unknown_operator`
    pub const SCRIPT_UNKNOWN_OPERATOR: Txt = Txt(["Operador desconhecido: '{s}'", "Unknown operator: '{s}'"]);
    /// `cli.script.between_the_values_passed_to`
    pub const SCRIPT_BETWEEN_THE_VALUES_PASSED_TO: Txt = Txt(["entre os valores passados para {n}(…)", "between the values passed to {n}(…)"]);
    /// `cli.script.to_close_the_call_to`
    pub const SCRIPT_TO_CLOSE_THE_CALL_TO: Txt = Txt(["para fechar a chamada de {n}(…)", "to close the call to {n}(…)"]);
    /// `cli.script.to_open_the_function_call`
    pub const SCRIPT_TO_OPEN_THE_FUNCTION_CALL: Txt = Txt(["para abrir a chamada da função", "to open the function call"]);
    /// `cli.script.between_the_parameters_of`
    pub const SCRIPT_BETWEEN_THE_PARAMETERS_OF: Txt = Txt(["entre os parâmetros de {n}", "between the parameters of {n}"]);
    /// `cli.script.to_close_the_parameters_of`
    pub const SCRIPT_TO_CLOSE_THE_PARAMETERS_OF: Txt = Txt(["para fechar os parâmetros de {n}", "to close the parameters of {n}"]);
    /// `cli.script.at_the_end_of_this`
    pub const SCRIPT_AT_THE_END_OF_THIS: Txt = Txt(["no fim desta instrução", "at the end of this statement"]);
    /// `cli.script.to_open_the_block`
    pub const SCRIPT_TO_OPEN_THE_BLOCK: Txt = Txt(["para abrir o bloco", "to open the block"]);
    /// `cli.script.to_close_the_block`
    pub const SCRIPT_TO_CLOSE_THE_BLOCK: Txt = Txt(["para fechar o bloco", "to close the block"]);
    /// `cli.script.between_the_list_items`
    pub const SCRIPT_BETWEEN_THE_LIST_ITEMS: Txt = Txt(["entre os itens da lista", "between the list items"]);
    /// `cli.script.to_close_the_list`
    pub const SCRIPT_TO_CLOSE_THE_LIST: Txt = Txt(["para fechar a lista", "to close the list"]);
    /// `cli.script.between_the_map_fields`
    pub const SCRIPT_BETWEEN_THE_MAP_FIELDS: Txt = Txt(["entre os campos do mapa", "between the map fields"]);
    /// `cli.script.to_close_the_map`
    pub const SCRIPT_TO_CLOSE_THE_MAP: Txt = Txt(["para fechar o mapa", "to close the map"]);
    /// `cli.script.to_close_the`
    pub const SCRIPT_TO_CLOSE_THE: Txt = Txt(["para fechar o '('", "to close the '('"]);
    /// `cli.script.to_close_the_2`
    pub const SCRIPT_TO_CLOSE_THE_2: Txt = Txt(["para fechar o '['", "to close the '['"]);
    /// `cli.script.missing`
    pub const SCRIPT_MISSING: Txt = Txt(["Falta '{t}' {motivo}", "Missing '{t}' {motivo}"]);
    /// `cli.script.a_symbol_is_missing_here`
    pub const SCRIPT_A_SYMBOL_IS_MISSING_HERE: Txt = Txt(["Falta um símbolo aqui", "A symbol is missing here"]);
    /// `cli.script.an_expression_is_missing_here`
    pub const SCRIPT_AN_EXPRESSION_IS_MISSING_HERE: Txt = Txt(["Falta uma expressão ({s}) aqui", "An expression ({s}) is missing here"]);
    /// `cli.script.the_variable_name_is_missing`
    pub const SCRIPT_THE_VARIABLE_NAME_IS_MISSING: Txt = Txt(["Falta o nome da variável", "The variable name is missing"]);
    /// `cli.script.the_field_name_is_missing`
    pub const SCRIPT_THE_FIELD_NAME_IS_MISSING: Txt = Txt(["Falta o nome do campo depois do '.'", "The field name is missing after the '.'"]);
    /// `cli.script.reserved_word_in_the_language`
    pub const SCRIPT_RESERVED_WORD_IN_THE_LANGUAGE: Txt = Txt(["Palavra reservada da linguagem: '{s}'. Escolha outro nome", "Reserved word in the language: '{s}'. Choose another name"]);
    /// `cli.script.this_name_cannot_be_used`
    pub const SCRIPT_THIS_NAME_CANNOT_BE_USED: Txt = Txt(["Este nome não pode ser usado em variável: '{s}'", "This name cannot be used for a variable: '{s}'"]);
    /// `cli.script.repeated_variable`
    pub const SCRIPT_REPEATED_VARIABLE: Txt = Txt(["Variável repetida: '{s}'", "Repeated variable: '{s}'"]);
    /// `cli.script.repeated_field_in_the_map`
    pub const SCRIPT_REPEATED_FIELD_IN_THE_MAP: Txt = Txt(["Campo repetido no mapa: '{s}'", "Repeated field in the map: '{s}'"]);
    /// `cli.script.the_function_with_parameter_s`
    pub const SCRIPT_THE_FUNCTION_WITH_PARAMETER_S: Txt = Txt(["A função {s} com {n} parâmetro(s) já existe neste script", "The function {s} with {n} parameter(s) already exists in this script"]);
    /// `cli.script.the_function_name_is_missing`
    pub const SCRIPT_THE_FUNCTION_NAME_IS_MISSING: Txt = Txt(["Falta o nome da função depois de 'fn'", "The function name is missing after 'fn'"]);
    /// `cli.script.parameter_is_repeated_in`
    pub const SCRIPT_PARAMETER_IS_REPEATED_IN: Txt = Txt(["Parâmetro '{a}' repetido em {s}", "Parameter '{a}' is repeated in {s}"]);
    /// `cli.script.fn_functions_go_outside_other`
    pub const SCRIPT_FN_FUNCTIONS_GO_OUTSIDE_OTHER: Txt = Txt(["Funções 'fn' ficam fora de outras funções e blocos", "'fn' functions go outside other functions and blocks"]);
    /// `cli.script.the_constant_cannot_be_changed_2`
    pub const SCRIPT_THE_CONSTANT_CANNOT_BE_CHANGED_2: Txt = Txt(["Não dá para mudar a constante {s}", "The constant {s} cannot be changed"]);
    /// `cli.script.a_value_cannot_be_stored`
    pub const SCRIPT_A_VALUE_CANNOT_BE_STORED: Txt = Txt(["Não dá para guardar um valor aqui: o lado esquerdo do '=' precisa ser uma variável ou campo", "A value cannot be stored here: the left side of '=' must be a variable or a field"]);
    /// `cli.script.break_only_works_inside_a`
    pub const SCRIPT_BREAK_ONLY_WORKS_INSIDE_A: Txt = Txt(["'break' só funciona dentro de um loop", "'break' only works inside a loop"]);
    /// `cli.script.expression_too_complex_split_it`
    pub const SCRIPT_EXPRESSION_TOO_COMPLEX_SPLIT_IT: Txt = Txt(["Expressão complicada demais: quebre em partes menores", "Expression too complex: split it into smaller parts"]);
    /// `cli.script.expected_got_2`
    pub const SCRIPT_EXPECTED_GOT_2: Txt = Txt(["Esperava {r}, veio {a}", "Expected {r}, got {a}"]);
    /// `cli.script.takes_other_parameters_use`
    pub const SCRIPT_TAKES_OTHER_PARAMETERS_USE: Txt = Txt(["{a} recebe outros parâmetros: use {b}", "{a} takes other parameters: use {b}"]);
    /// `cli.script.function_does_not_exist_did`
    pub const SCRIPT_FUNCTION_DOES_NOT_EXIST_DID: Txt = Txt(["função '{a}' não existe; quis dizer {near}?", "function '{a}' does not exist; did you mean {near}?"]);
    /// `cli.jogo.animation_sets_only_work_on`
    pub const JOGO_ANIMATION_SETS_ONLY_WORK_ON: Txt = Txt(["conjuntos de animação só valem em model", "animation sets only work on a model"]);
    /// `cli.jogo.animation_set_doesn_t_exist`
    pub const JOGO_ANIMATION_SET_DOESN_T_EXIST: Txt = Txt(["o conjunto de animação \"{name}\" não existe. {a}", "animation set \"{name}\" doesn't exist. {a}"]);
    /// `cli.jogo.put_the_files_in_animation`
    pub const JOGO_PUT_THE_FILES_IN_ANIMATION: Txt = Txt(["Ponha os arquivos em animation_sets.", "Put the files in animation_sets."]);
    /// `cli.jogo.the_file_has_no_animations`
    pub const JOGO_THE_FILE_HAS_NO_ANIMATIONS: Txt = Txt(["O arquivo não tem animações.", "The file has no animations."]);
    /// `cli.jogo.animation_doesn_t_exist_in`
    pub const JOGO_ANIMATION_DOESN_T_EXIST_IN: Txt = Txt(["{id}: a animação \"{name}\" não existe em {file}. {motivo}", "{id}: animation \"{name}\" doesn't exist in {file}. {motivo}"]);
    /// `cli.jogo.the_object_has_no_model`
    pub const JOGO_THE_OBJECT_HAS_NO_MODEL: Txt = Txt(["o objeto não tem model", "the object has no model"]);
    /// `cli.jogo.language_the_game_has_no`
    pub const JOGO_LANGUAGE_THE_GAME_HAS_NO: Txt = Txt(["language: o jogo não tem idiomas/{l}.json", "language: the game has no idiomas/{l}.json"]);
    /// `cli.jogo.inputs_key_doesn_t_exist`
    pub const JOGO_INPUTS_KEY_DOESN_T_EXIST: Txt = Txt(["inputs: tecla '{key}' não existe (use KeyW, ArrowUp, Space...)", "inputs: key '{key}' doesn't exist (use KeyW, ArrowUp, Space...)"]);
    /// `cli.jogo.time_is_up_the_run`
    pub const JOGO_TIME_IS_UP_THE_RUN: Txt = Txt(["tempo esgotado: a execução passou de {a} segundos (aumente timeout_s no plano, até 3600)", "time is up: the run went over {a} seconds (raise timeout_s in the plan, up to 3600)"]);
    /// `cli.jogo.the_scene_did_not_start`
    pub const JOGO_THE_SCENE_DID_NOT_START: Txt = Txt(["a cena não começou: ainda carregando {a}", "the scene did not start: still loading {a}"]);
    /// `cli.jogo.isn_t_on_the_screen`
    pub const JOGO_ISN_T_ON_THE_SCREEN: Txt = Txt(["'{a}' não aparece na tela neste quadro", "'{a}' isn't on the screen in this frame"]);
    /// `cli.jogo.capture_wasn_t_saved`
    pub const JOGO_CAPTURE_WASN_T_SAVED: Txt = Txt(["captura não foi gravada: {motivo}", "capture wasn't saved: {motivo}"]);
    /// `cli.jogo.no_scene_is_loaded`
    pub const JOGO_NO_SCENE_IS_LOADED: Txt = Txt(["nenhuma cena carregada", "no scene is loaded"]);
    /// `cli.jogo.the_scene_has_nothing_to`
    pub const JOGO_THE_SCENE_HAS_NOTHING_TO: Txt = Txt(["a cena não tem o que assar: marque objetos como static e uma luz com baked", "the scene has nothing to bake: mark objects as static and a light as baked"]);
    /// `cli.jogo.mesh_didn_t_load`
    pub const JOGO_MESH_DIDN_T_LOAD: Txt = Txt(["malha não carregou", "mesh didn't load"]);
    /// `cli.jogo.mesh_has_no_uv`
    pub const JOGO_MESH_HAS_NO_UV: Txt = Txt(["malha sem UV", "mesh has no UV"]);
    /// `cli.jogo.model_has_no_second_uv`
    pub const JOGO_MODEL_HAS_NO_SECOND_UV: Txt = Txt(["modelo sem segundo UV (TEXCOORD_1): fica com luz em tempo real", "model has no second UV (TEXCOORD_1): it keeps real-time light"]);
    /// `cli.jogo.only_a_shape_or_a`
    pub const JOGO_ONLY_A_SHAPE_OR_A: Txt = Txt(["só forma ou modelo recebem luz assada", "only a shape or a model gets baked light"]);
    /// `cli.jogo.the_scene_is_too_big_for_the_light`
    pub const JOGO_THE_SCENE_IS_TOO_BIG_FOR_THE_LIGHT: Txt = Txt(["a cena é grande demais para a luz do que se move: os pontos ficariam a mais de {a} m um do outro. Aumente max_mb ou grid em lightmap, no forja.json", "the scene is too big for the light grid: the points would be more than {a} m apart. Raise lightmap.max_mb or lightmap.grid in forja.json"]);
    /// `cli.jogo.the_scene_didn_t_open`
    pub const JOGO_THE_SCENE_DIDN_T_OPEN: Txt = Txt(["a cena não abriu (veja os erros com forja run)", "the scene didn't open (see the errors with forja run)"]);
    /// `cli.jogo.the_game_has_no_data`
    pub const JOGO_THE_GAME_HAS_NO_DATA: Txt = Txt(["o jogo não tem data/{name}.json (a pasta data/ está vazia ou não existe)", "the game has no data/{name}.json (the data/ folder is empty or missing)"]);
    /// `cli.jogo.the_game_has_no_data_2`
    pub const JOGO_THE_GAME_HAS_NO_DATA_2: Txt = Txt(["o jogo não tem data/{name}.json; tem: {a}", "the game has no data/{name}.json; it has: {a}"]);
    /// `cli.jogo.invalid_date_month_from_1`
    pub const JOGO_INVALID_DATE_MONTH_FROM_1: Txt = Txt(["data inválida {y}-{mo}-{d} {h}:{mi}:{s}: mês de 1 a 12, dia de 1 a 31, hora de 0 a 23, minuto e segundo de 0 a 59", "invalid date {y}-{mo}-{d} {h}:{mi}:{s}: month from 1 to 12, day from 1 to 31, hour from 0 to 23, minute and second from 0 to 59"]);
    /// `cli.jogo.has_a_goal`
    pub const JOGO_HAS_A_GOAL: Txt = Txt(["tem destino", "has a goal"]);
    /// `cli.jogo.couldn_t_build_the_collider`
    pub const JOGO_COULDN_T_BUILD_THE_COLLIDER: Txt = Txt(["não deu para criar o collider de '{path}'; use collider.shape e collider.size", "couldn't build the collider of '{path}'; use collider.shape and collider.size"]);
    /// `cli.jogo.part_of_has_no_mesh`
    pub const JOGO_PART_OF_HAS_NO_MESH: Txt = Txt(["a parte '{name}' de '{path}' não tem malha para virar collider; use collider.shape e collider.size", "part '{name}' of '{path}' has no mesh to become a collider; use collider.shape and collider.size"]);
    /// `cli.jogo.the_object_has_no_ik`
    pub const JOGO_THE_OBJECT_HAS_NO_IK: Txt = Txt(["o objeto não tem o componente ik", "the object has no ik component"]);
    /// `cli.jogo.the_ik_has_no_chain`
    pub const JOGO_THE_IK_HAS_NO_CHAIN: Txt = Txt(["o ik não tem corrente com a ponta \"{bone}\". Use: {a}.", "the ik has no chain with the tip \"{bone}\". Use: {a}."]);
    /// `cli.jogo.scene`
    pub const JOGO_SCENE: Txt = Txt(["cena '{name}': {erro}", "scene '{name}': {erro}"]);
    /// `cli.jogo.file_didn_t_load`
    pub const JOGO_FILE_DIDN_T_LOAD: Txt = Txt(["arquivo '{p}' não carregou", "file '{p}' didn't load"]);
    /// `cli.jogo.fixed_list`
    pub const JOGO_FIXED_LIST: Txt = Txt(["lista fixa", "fixed list"]);
    /// `cli.jogo.invalid_baked_light_image`
    pub const JOGO_INVALID_BAKED_LIGHT_IMAGE: Txt = Txt(["imagem de luz assada inválida", "invalid baked light image"]);
    /// `cli.jogo.baked_light_image_is_cut`
    pub const JOGO_BAKED_LIGHT_IMAGE_IS_CUT: Txt = Txt(["imagem de luz assada cortada ({w}x{h})", "baked light image is cut short ({w}x{h})"]);
    /// `cli.jogo.shape_has_no_second_uv`
    pub const JOGO_SHAPE_HAS_NO_SECOND_UV: Txt = Txt(["forma sem segundo UV (use caixa, plano, esfera ou modelo com TEXCOORD_1)", "shape has no second UV (use box, plane, sphere or a model with TEXCOORD_1)"]);
    /// `cli.jogo.lod_the_bevy_depth_shader`
    pub const JOGO_LOD_THE_BEVY_DEPTH_SHADER: Txt = Txt(["versões leves: o shader de profundidade da Bevy mudou; a troca pode abrir buracos na qualidade alta", "lod: the Bevy depth shader changed; switching may open holes at high quality"]);
    /// `cli.jogo.the_scene_has_no_camera`
    pub const JOGO_THE_SCENE_HAS_NO_CAMERA: Txt = Txt(["a cena não tem câmera", "the scene has no camera"]);
    /// `cli.jogo.the_material_needs_a_map`
    pub const JOGO_THE_MATERIAL_NEEDS_A_MAP: Txt = Txt(["o material precisa de um mapa, como #{color}", "the material needs a map, like #{color}"]);
    /// `cli.jogo.invalid_material`
    pub const JOGO_INVALID_MATERIAL: Txt = Txt(["material inválido: {erro}", "invalid material: {erro}"]);
    /// `cli.jogo.invalid_color_use_rrggbb`
    pub const JOGO_INVALID_COLOR_USE_RRGGBB: Txt = Txt(["cor inválida '{c}'; use #rrggbb", "invalid color '{c}'; use #rrggbb"]);
    /// `cli.jogo.only_with_land`
    pub const JOGO_ONLY_WITH_LAND: Txt = Txt(["só com land", "only with land"]);
    /// `cli.jogo.address_must_start_with`
    pub const JOGO_ADDRESS_MUST_START_WITH: Txt = Txt(["endereço '{url}' precisa começar com {a}", "address '{url}' must start with {a}"]);
    /// `cli.jogo.there_are_already_requests_waiting`
    pub const JOGO_THERE_ARE_ALREADY_REQUESTS_WAITING: Txt = Txt(["já há {max_http} pedidos esperando resposta; espere o on_http de algum", "there are already {max_http} requests waiting for an answer; wait for an on_http"]);
    /// `cli.jogo.couldn_t_start_the_request`
    pub const JOGO_COULDN_T_START_THE_REQUEST: Txt = Txt(["não deu para começar o pedido: {erro}", "couldn't start the request: {erro}"]);
    /// `cli.jogo.there_are_already_open_connections`
    pub const JOGO_THERE_ARE_ALREADY_OPEN_CONNECTIONS: Txt = Txt(["já há {max_ws} conexões abertas; feche uma com ws_close", "there are already {max_ws} open connections; close one with ws_close"]);
    /// `cli.jogo.couldn_t_open_the_connection`
    pub const JOGO_COULDN_T_OPEN_THE_CONNECTION: Txt = Txt(["não deu para abrir a conexão: {erro}", "couldn't open the connection: {erro}"]);
    /// `cli.jogo.connection_doesn_t_exist_it`
    pub const JOGO_CONNECTION_DOESN_T_EXIST_IT: Txt = Txt(["conexão {id} não existe (já fechou ou nunca abriu)", "connection {id} doesn't exist (it closed or never opened)"]);
    /// `cli.jogo.ws_send_needs_text_a`
    pub const JOGO_WS_SEND_NEEDS_TEXT_A: Txt = Txt(["ws_send precisa de texto, mapa, lista ou blob", "ws_send needs text, a map, a list or a blob"]);
    /// `cli.jogo.connection_is_already_closed`
    pub const JOGO_CONNECTION_IS_ALREADY_CLOSED: Txt = Txt(["conexão {id} já fechou", "connection {id} is already closed"]);
    /// `cli.jogo.the_server_took_too_long`
    pub const JOGO_THE_SERVER_TOOK_TOO_LONG: Txt = Txt(["o servidor demorou demais para responder", "the server took too long to answer"]);
    /// `cli.jogo.address_not_found_no_internet`
    pub const JOGO_ADDRESS_NOT_FOUND_NO_INTERNET: Txt = Txt(["endereço não encontrado (sem internet ou nome errado)", "address not found (no internet or wrong name)"]);
    /// `cli.jogo.the_server_refused_the_connection`
    pub const JOGO_THE_SERVER_REFUSED_THE_CONNECTION: Txt = Txt(["o servidor recusou a conexão (está desligado?)", "the server refused the connection (is it off?)"]);
    /// `cli.jogo.answer_too_big_limit_is`
    pub const JOGO_ANSWER_TOO_BIG_LIMIT_IS: Txt = Txt(["resposta grande demais (limite de 4 MB)", "answer too big (limit is 4 MB)"]);
    /// `cli.jogo.couldn_t_talk_to_the`
    pub const JOGO_COULDN_T_TALK_TO_THE: Txt = Txt(["não deu para falar com o servidor", "couldn't talk to the server"]);
    /// `cli.jogo.at_least_one_point`
    pub const JOGO_AT_LEAST_ONE_POINT: Txt = Txt(["ao menos um ponto", "at least one point"]);
    /// `cli.jogo.the_model_s_object_doesn`
    pub const JOGO_THE_MODEL_S_OBJECT_DOESN: Txt = Txt(["o objeto do modelo não existe", "the model's object doesn't exist"]);
    /// `cli.jogo.has_no_model`
    pub const JOGO_HAS_NO_MODEL: Txt = Txt(["'{a}' não tem model", "'{a}' has no model"]);
    /// `cli.jogo.model_is_still_loading`
    pub const JOGO_MODEL_IS_STILL_LOADING: Txt = Txt(["o modelo '{path}' ainda está carregando", "model '{path}' is still loading"]);
    /// `cli.jogo.model_has_no_scene`
    pub const JOGO_MODEL_HAS_NO_SCENE: Txt = Txt(["o modelo '{path}' não tem nenhuma cena dentro, então não aparece: exporte de novo com os objetos dentro de uma cena", "model '{path}' has no scene inside, so it doesn't show: export it again with its objects in a scene"]);
    /// `cli.jogo.the_model_of_has_no`
    pub const JOGO_THE_MODEL_OF_HAS_NO: Txt = Txt(["o modelo de '{a}' não tem a parte '{name}'; tem: {b}", "the model of '{a}' has no part '{name}'; it has: {b}"]);
    /// `cli.jogo.was_just_added`
    pub const JOGO_WAS_JUST_ADDED: Txt = Txt(["acabou de entrar", "was just added"]);
    /// `cli.jogo.set_part_the_model_of`
    pub const JOGO_SET_PART_THE_MODEL_OF: Txt = Txt(["set_part: o modelo de '{a}' não tem a parte '{b}'; tem: {c}", "set_part: the model of '{a}' has no part '{b}'; it has: {c}"]);
    /// `cli.jogo.regions_the_files_didn_t`
    pub const JOGO_REGIONS_THE_FILES_DIDN_T: Txt = Txt(["regiões: os arquivos não chegaram em {max} quadros; o jogo seguiu sem esperar", "regions: the files didn't arrive in {max} frames; the game went on without waiting"]);
    /// `cli.jogo.not_a_glb_file`
    pub const JOGO_NOT_A_GLB_FILE: Txt = Txt(["não é um arquivo .glb", "not a .glb file"]);
    /// `cli.jogo.glb_file_is_cut_short`
    pub const JOGO_GLB_FILE_IS_CUT_SHORT: Txt = Txt(["arquivo .glb cortado", ".glb file is cut short"]);
    /// `cli.jogo.the_glb_has_no_index`
    pub const JOGO_THE_GLB_HAS_NO_INDEX: Txt = Txt(["o .glb não tem índice", "the .glb has no index"]);
    /// `cli.jogo.accessor_without_count`
    pub const JOGO_ACCESSOR_WITHOUT_COUNT: Txt = Txt(["accessor sem count", "accessor without count"]);
    /// `cli.jogo.accessor_not_supported`
    pub const JOGO_ACCESSOR_NOT_SUPPORTED: Txt = Txt(["accessor {t} não suportado", "accessor {t} not supported"]);
    /// `cli.jogo.type_not_supported`
    pub const JOGO_TYPE_NOT_SUPPORTED: Txt = Txt(["tipo {ct} não suportado", "type {ct} not supported"]);
    /// `cli.jogo.accessor_without_data_sparse_is`
    pub const JOGO_ACCESSOR_WITHOUT_DATA_SPARSE_IS: Txt = Txt(["accessor sem dados (esparso não é suportado)", "accessor without data (sparse is not supported)"]);
    /// `cli.jogo.only_the_first_buffer_of`
    pub const JOGO_ONLY_THE_FIRST_BUFFER_OF: Txt = Txt(["só o primeiro buffer do .glb é lido", "only the first buffer of the .glb is read"]);
    /// `cli.jogo.animation_data_outside_the_file`
    pub const JOGO_ANIMATION_DATA_OUTSIDE_THE_FILE: Txt = Txt(["dados da animação fora do arquivo", "animation data outside the file"]);
    /// `cli.jogo.the_file_has_no_animations_2`
    pub const JOGO_THE_FILE_HAS_NO_ANIMATIONS_2: Txt = Txt(["o arquivo não tem animações", "the file has no animations"]);
    /// `cli.jogo.no_bone_of_the_file`
    pub const JOGO_NO_BONE_OF_THE_FILE: Txt = Txt(["nenhum osso do arquivo existe no modelo (esqueletos diferentes)", "no bone of the file exists in the model (different skeletons)"]);
    /// `cli.jogo.sampler_without_times`
    pub const JOGO_SAMPLER_WITHOUT_TIMES: Txt = Txt(["sampler sem tempo", "sampler without times"]);
    /// `cli.jogo.sampler_without_values`
    pub const JOGO_SAMPLER_WITHOUT_VALUES: Txt = Txt(["sampler sem valores", "sampler without values"]);
    /// `cli.jogo.only_of_bones_exist_in`
    pub const JOGO_ONLY_OF_BONES_EXIST_IN: Txt = Txt(["{from}: só {a} de {b} ossos existem em {model}", "{from}: only {a} of {b} bones exist in {model}"]);
    /// `cli.jogo.director_target_doesn_t_exist`
    pub const JOGO_DIRECTOR_TARGET_DOESN_T_EXIST: Txt = Txt(["diretor: o alvo '{a}' não existe", "director: target '{a}' doesn't exist"]);
    /// `cli.jogo.director_shot_type_doesn_t`
    pub const JOGO_DIRECTOR_SHOT_TYPE_DOESN_T: Txt = Txt(["diretor: tipo de plano '{k}' não existe; use {a}", "director: shot type '{k}' doesn't exist; use {a}"]);
    /// `cli.jogo.has_no_camera_rail`
    pub const JOGO_HAS_NO_CAMERA_RAIL: Txt = Txt(["'{id}' não tem camera_rail", "'{id}' has no camera_rail"]);
    /// `cli.jogo.the_rail_of_has_no`
    pub const JOGO_THE_RAIL_OF_HAS_NO: Txt = Txt(["o trilho de '{id}' não tem pontos", "the rail of '{id}' has no points"]);
    /// `cli.jogo.ensure_just_turned_it_on`
    pub const JOGO_ENSURE_JUST_TURNED_IT_ON: Txt = Txt(["ensure acabou de ligar", "ensure just turned it on"]);
    /// `cli.jogo.shot_is_not_a_type`
    pub const JOGO_SHOT_IS_NOT_A_TYPE: Txt = Txt(["plano: '{a}' não é um tipo ({b}) nem um objeto da cena", "shot: '{a}' is not a type ({b}) or an object of the scene"]);
    /// `cli.jogo.shot_the_target_is_missing`
    pub const JOGO_SHOT_THE_TARGET_IS_MISSING: Txt = Txt(["plano {a}: falta o alvo (target)", "shot {a}: the target is missing"]);
    /// `cli.jogo.shot_target_doesn_t_exist`
    pub const JOGO_SHOT_TARGET_DOESN_T_EXIST: Txt = Txt(["plano {a}: o alvo '{t}' não existe", "shot {a}: target '{t}' doesn't exist"]);
    /// `cli.jogo.screenshot_couldn_t_create`
    pub const JOGO_SCREENSHOT_COULDN_T_CREATE: Txt = Txt(["screenshot: não deu para criar {a}: {erro}", "screenshot: couldn't create {a}: {erro}"]);
    /// `cli.jogo.doesn_t_exist_use`
    pub const JOGO_DOESN_T_EXIST_USE: Txt = Txt(["{what} '{v}' não existe; use {a}", "{what} '{v}' doesn't exist; use {a}"]);
    /// `cli.jogo.test_player`
    pub const JOGO_TEST_PLAYER: Txt = Txt(["Jogador de teste", "Test player"]);
    /// `cli.jogo.sound_doesn_t_exist`
    pub const JOGO_SOUND_DOESN_T_EXIST: Txt = Txt(["som '{path}' não existe", "sound '{path}' doesn't exist"]);
    /// `cli.jogo.sound_didn_t_open_use`
    pub const JOGO_SOUND_DIDN_T_OPEN_USE: Txt = Txt(["som '{path}' não abriu ({erro}); use .ogg (Vorbis) ou .wav", "sound '{path}' didn't open ({erro}); use .ogg (Vorbis) or .wav"]);
    /// `cli.jogo.sound_is_empty`
    pub const JOGO_SOUND_IS_EMPTY: Txt = Txt(["som '{path}' está vazio", "sound '{path}' is empty"]);
    /// `cli.jogo.the_pack_styles_are_still`
    pub const JOGO_THE_PACK_STYLES_ARE_STILL: Txt = Txt(["os estilos do pacote ainda estão chegando", "the pack styles are still arriving"]);
    /// `cli.jogo.set_theme_theme_doesn_t`
    pub const JOGO_SET_THEME_THEME_DOESN_T: Txt = Txt(["set_theme: o tema '{name}' não existe; quis dizer '{c}'?", "set_theme: theme '{name}' doesn't exist; did you mean '{c}'?"]);
    /// `cli.jogo.set_theme_theme_doesn_t_2`
    pub const JOGO_SET_THEME_THEME_DOESN_T_2: Txt = Txt(["set_theme: o tema '{name}' não existe; use {a}", "set_theme: theme '{name}' doesn't exist; use {a}"]);
    /// `cli.jogo.style_doesn_t_exist_did`
    pub const JOGO_STYLE_DOESN_T_EXIST_DID: Txt = Txt(["o estilo '{name}' não existe; quis dizer '{c}'?", "style '{name}' doesn't exist; did you mean '{c}'?"]);
    /// `cli.jogo.style_isn_t_in_styles`
    pub const JOGO_STYLE_ISN_T_IN_STYLES: Txt = Txt(["o estilo '{name}' não existe em styles/ nem na biblioteca", "style '{name}' isn't in styles/ or in the library"]);
    /// `cli.jogo.style_image_isn_t_in`
    pub const JOGO_STYLE_IMAGE_ISN_T_IN: Txt = Txt(["estilo: a imagem '{path}' não existe no projeto", "style: image '{path}' isn't in the project"]);
    /// `cli.jogo.heightmap_image_didn_t_load`
    pub const JOGO_HEIGHTMAP_IMAGE_DIDN_T_LOAD: Txt = Txt(["'{id}': a imagem de relevo '{a}' não carregou", "'{id}': heightmap image '{a}' didn't load"]);
    /// `cli.jogo.heightmap_image_is_empty_or`
    pub const JOGO_HEIGHTMAP_IMAGE_IS_EMPTY_OR: Txt = Txt(["'{id}': a imagem de relevo '{a}' está vazia ou num formato que o terreno não lê", "'{id}': heightmap image '{a}' is empty or in a format the terrain can't read"]);
    /// `cli.jogo.timeline_clips_asks_for_but`
    pub const JOGO_TIMELINE_CLIPS_ASKS_FOR_BUT: Txt = Txt(["{a}: timeline.clips pede '{name}', mas o objeto não tem model nem sprite", "{a}: timeline.clips asks for '{name}', but the object has no model or sprite"]);
    /// `cli.jogo.can_t_animate`
    pub const JOGO_CAN_T_ANIMATE: Txt = Txt(["{a}: não dá para animar '{b}' ({c})", "{a}: can't animate '{b}' ({c})"]);
    /// `cli.jogo.was_just_read`
    pub const JOGO_WAS_JUST_READ: Txt = Txt(["acabou de ler", "was just read"]);
    /// `cli.jogo.needs_light`
    pub const JOGO_NEEDS_LIGHT: Txt = Txt(["precisa de light", "needs light"]);
    /// `cli.jogo.needs_mesh_sprite_text_or`
    pub const JOGO_NEEDS_MESH_SPRITE_TEXT_OR: Txt = Txt(["precisa de mesh, sprite, light ou um item de tela com cor", "needs mesh, sprite, light or a screen item with a color"]);
    /// `cli.jogo.invalid_value`
    pub const JOGO_INVALID_VALUE: Txt = Txt(["valor inválido", "invalid value"]);
    /// `cli.jogo.file_doesn_t_exist`
    pub const JOGO_FILE_DOESN_T_EXIST: Txt = Txt(["arquivo '{path}' não existe", "file '{path}' doesn't exist"]);
    /// `cli.jogo.file_didn_t_load_2`
    pub const JOGO_FILE_DIDN_T_LOAD_2: Txt = Txt(["arquivo '{path}' não carregou{a}", "file '{path}' didn't load{a}"]);
    /// `cli.jogo.shader_parameter_image_doesn_t`
    pub const JOGO_SHADER_PARAMETER_IMAGE_DOESN_T: Txt = Txt(["{id}: shader {a}: parâmetro '{b}': imagem '{f}' não existe", "{id}: shader {a}: parameter '{b}': image '{f}' doesn't exist"]);
    /// `cli.jogo.the_object_has_no_shader`
    pub const JOGO_THE_OBJECT_HAS_NO_SHADER: Txt = Txt(["o objeto não tem shader", "the object has no shader"]);
    /// `cli.jogo.shader_has_an_error_see`
    pub const JOGO_SHADER_HAS_AN_ERROR_SEE: Txt = Txt(["o shader {a} está com erro; veja o Console", "shader {a} has an error; see the Console"]);
    /// `cli.jogo.shader_has_no_parameter_it`
    pub const JOGO_SHADER_HAS_NO_PARAMETER_IT: Txt = Txt(["o shader {a} não tem o parâmetro '{name}' (tem: {b})", "shader {a} has no parameter '{name}' (it has: {b})"]);
    /// `cli.jogo.parameter_image_doesn_t_exist`
    pub const JOGO_PARAMETER_IMAGE_DOESN_T_EXIST: Txt = Txt(["parâmetro '{name}': imagem '{f}' não existe", "parameter '{name}': image '{f}' doesn't exist"]);
    /// `cli.jogo.parameter`
    pub const JOGO_PARAMETER: Txt = Txt(["parâmetro '{name}': {erro}", "parameter '{name}': {erro}"]);
    /// `cli.jogo.object_doesn_t_exist`
    pub const JOGO_OBJECT_DOESN_T_EXIST: Txt = Txt(["objeto '{id}' não existe", "object '{id}' doesn't exist"]);
    /// `cli.jogo.is_not_an_object_with`
    pub const JOGO_IS_NOT_AN_OBJECT_WITH: Txt = Txt(["'{id}' não é um objeto com path_graph", "'{id}' is not an object with path_graph"]);
    /// `cli.jogo.speed_must_be_above_zero`
    pub const JOGO_SPEED_MUST_BE_ABOVE_ZERO: Txt = Txt(["a velocidade precisa ser maior que zero; para parar, use stop(id)", "speed must be above zero; to stop, use stop(id)"]);
    /// `cli.jogo.has_no_tilemap`
    pub const JOGO_HAS_NO_TILEMAP: Txt = Txt(["'{id}' não tem tilemap", "'{id}' has no tilemap"]);
    /// `cli.jogo.has_no_model_or_sprite`
    pub const JOGO_HAS_NO_MODEL_OR_SPRITE: Txt = Txt(["'{id}' não tem model nem sprite para animar", "'{id}' has no model or sprite to animate"]);
    /// `cli.jogo.the_network_only_works_inside`
    pub const JOGO_THE_NETWORK_ONLY_WORKS_INSIDE: Txt = Txt(["a rede só funciona dentro de um script", "the network only works inside a script"]);
    /// `cli.jogo.after_and_every_only_work`
    pub const JOGO_AFTER_AND_EVERY_ONLY_WORK: Txt = Txt(["after e every só funcionam dentro de um script", "after and every only work inside a script"]);
    /// `cli.jogo.this_script_has_no_function`
    pub const JOGO_THIS_SCRIPT_HAS_NO_FUNCTION: Txt = Txt(["este script não tem a função '{f}' sem parametros", "this script has no function '{f}' without parameters"]);
    /// `cli.jogo.more_than_100_calls_scheduled`
    pub const JOGO_MORE_THAN_100_CALLS_SCHEDULED: Txt = Txt(["mais de 100 chamadas marcadas no mesmo objeto; after dentro de on_update marca uma nova a cada passo", "more than 100 calls scheduled on the same object; after inside on_update schedules a new one every step"]);
    /// `cli.jogo.the_game_has_no_language`
    pub const JOGO_THE_GAME_HAS_NO_LANGUAGE: Txt = Txt(["o jogo não tem o idioma '{code}'; tem: {a}. Crie idiomas/{code}.json", "the game has no language '{code}'; it has: {a}. Create idiomas/{code}.json"]);
    /// `cli.jogo.was_just_created_use_split`
    pub const JOGO_WAS_JUST_CREATED_USE_SPLIT: Txt = Txt(["'{id}' acabou de ser criado: use split_part no próximo passo", "'{id}' was just created: use split_part in the next step"]);
    /// `cli.jogo.part_of_is_already_the`
    pub const JOGO_PART_OF_IS_ALREADY_THE: Txt = Txt(["a parte '{part}' de '{id}' já é o objeto '{name}'", "part '{part}' of '{id}' is already the object '{name}'"]);
    /// `cli.jogo.expected_the_number_play_sound`
    pub const JOGO_EXPECTED_THE_NUMBER_PLAY_SOUND: Txt = Txt(["esperava o número que play_sound devolve ou o id de um objeto com áudio, recebi {v}", "expected the number play_sound returns or the id of an object with audio, got {v}"]);
    /// `cli.jogo.the_http_post_body_must`
    pub const JOGO_THE_HTTP_POST_BODY_MUST: Txt = Txt(["o corpo do http_post precisa ser texto, mapa ou lista, recebi {a}", "the http_post body must be text, a map or a list, got {a}"]);
    /// `cli.jogo.ws_send_needs_text_a_2`
    pub const JOGO_WS_SEND_NEEDS_TEXT_A_2: Txt = Txt(["ws_send precisa de texto, mapa, lista ou blob, recebi {a}", "ws_send needs text, a map, a list or a blob, got {a}"]);
    /// `cli.jogo.expected_a_number_got`
    pub const JOGO_EXPECTED_A_NUMBER_GOT: Txt = Txt(["esperava um número, recebi {t}", "expected a number, got {t}"]);
    /// `cli.jogo.invalid_number_infinite_or_nan`
    pub const JOGO_INVALID_NUMBER_INFINITE_OR_NAN: Txt = Txt(["número inválido (infinito ou NaN)", "invalid number (infinite or NaN)"]);
    /// `cli.jogo.expected_a_point_x_y`
    pub const JOGO_EXPECTED_A_POINT_X_Y: Txt = Txt(["esperava um ponto [x, y, z] ou position(id), recebi {v}", "expected a point [x, y, z] or position(id), got {v}"]);
    /// `cli.jogo.the_network_has_points_0`
    pub const JOGO_THE_NETWORK_HAS_POINTS_0: Txt = Txt(["a rede tem os pontos 0 a {a}, recebi {i}", "the network has points 0 to {a}, got {i}"]);
    /// `cli.jogo.the_path_needs_at_least`
    pub const JOGO_THE_PATH_NEEDS_AT_LEAST: Txt = Txt(["o caminho precisa de pelo menos 2 pontos: [[0, 0, 0], [0, 0, -40]]", "the path needs at least 2 points: [[0, 0, 0], [0, 0, -40]]"]);
    /// `cli.jogo.path_with_more_than_500`
    pub const JOGO_PATH_WITH_MORE_THAN_500: Txt = Txt(["caminho com mais de 500 pontos", "path with more than 500 points"]);
    /// `cli.jogo.particle_effect_isn_t_in`
    pub const JOGO_PARTICLE_EFFECT_ISN_T_IN: Txt = Txt(["efeito de partículas '{n}' não existe em particles/ nem na biblioteca; use {a}", "particle effect '{n}' isn't in particles/ or in the library; use {a}"]);
    /// `cli.jogo.curve_doesn_t_exist_use`
    pub const JOGO_CURVE_DOESN_T_EXIST_USE: Txt = Txt(["curva '{name}' não existe; use {a}", "curve '{name}' doesn't exist; use {a}"]);
    /// `cli.jogo.field_doesn_t_exist_use`
    pub const JOGO_FIELD_DOESN_T_EXIST_USE: Txt = Txt(["campo '{name}' não existe; use {a}", "field '{name}' doesn't exist; use {a}"]);
    /// `cli.jogo.yoyo_is_true_or_false`
    pub const JOGO_YOYO_IS_TRUE_OR_FALSE: Txt = Txt(["yoyo é true ou false", "yoyo is true or false"]);
    /// `cli.jogo.option_doesn_t_exist_use`
    pub const JOGO_OPTION_DOESN_T_EXIST_USE: Txt = Txt(["opção '{k}' não existe; use curve, delay, repeat, yoyo é name", "option '{k}' doesn't exist; use curve, delay, repeat, yoyo and name"]);
    /// `cli.jogo.sequence_takes_up_to_200`
    pub const JOGO_SEQUENCE_TAKES_UP_TO_200: Txt = Txt(["sequence aceita até 200 passos", "sequence takes up to 200 steps"]);
    /// `cli.jogo.is_true_or_false`
    pub const JOGO_IS_TRUE_OR_FALSE: Txt = Txt(["{k} é true ou false", "{k} is true or false"]);
    /// `cli.jogo.option_doesn_t_exist_use_2`
    pub const JOGO_OPTION_DOESN_T_EXIST_USE_2: Txt = Txt(["opção '{k}' não existe; use secs, volume, pitch, looped, start, bpm, channel e muffle", "option '{k}' doesn't exist; use secs, volume, pitch, looped, start, bpm, channel and muffle"]);
    /// `cli.jogo.option_doesn_t_exist_use_3`
    pub const JOGO_OPTION_DOESN_T_EXIST_USE_3: Txt = Txt(["opção '{k}' não existe; use volume, pitch, looped, channel, secs, start, bpm, muffle, at, near, far, falloff e far_muffle", "option '{k}' doesn't exist; use volume, pitch, looped, channel, secs, start, bpm, muffle, at, near, far, falloff and far_muffle"]);
    /// `cli.jogo.is_not_a_car_it`
    pub const JOGO_IS_NOT_A_CAR_IT: Txt = Txt(["'{a}' não é um carro: falta o vehicle com rodas", "'{a}' is not a car: it needs a vehicle with wheels"]);
    /// `cli.jogo.has_no_wheel_use_all`
    pub const JOGO_HAS_NO_WHEEL_USE_ALL: Txt = Txt(["'{id}' não tem a roda '{which}'; use todas, frente, trás, esquerda, direita ou o id dela", "'{id}' has no wheel '{which}'; use all, front, rear, left, right or the wheel id"]);
    /// `cli.jogo.drive_is_true_or_false`
    pub const JOGO_DRIVE_IS_TRUE_OR_FALSE: Txt = Txt(["drive é true ou false", "drive is true or false"]);
    /// `cli.jogo.steer_is_true_or_false`
    pub const JOGO_STEER_IS_TRUE_OR_FALSE: Txt = Txt(["steer é true ou false", "steer is true or false"]);
    /// `cli.jogo.option_doesn_t_exist_use_4`
    pub const JOGO_OPTION_DOESN_T_EXIST_USE_4: Txt = Txt(["opção '{k}' não existe; use radius, width, camber, offset, pressure, grip, brake, suspension_hz, suspension_damping, suspension_travel, steer_angle, drive, steer é model", "option '{k}' doesn't exist; use radius, width, camber, offset, pressure, grip, brake, suspension_hz, suspension_damping, suspension_travel, steer_angle, drive, steer and model"]);
    /// `cli.jogo.wheels_change_with_set_wheel`
    pub const JOGO_WHEELS_CHANGE_WITH_SET_WHEEL: Txt = Txt(["as rodas mudam com set_wheel(id, roda, opções)", "wheels change with set_wheel(id, wheel, options)"]);
    /// `cli.jogo.visible_is_true_or_false`
    pub const JOGO_VISIBLE_IS_TRUE_OR_FALSE: Txt = Txt(["visible é true ou false", "visible is true or false"]);
    /// `cli.jogo.option_doesn_t_exist_use_5`
    pub const JOGO_OPTION_DOESN_T_EXIST_USE_5: Txt = Txt(["opção '{k}' não existe; use rotation, position, scale, visible é secs", "option '{k}' doesn't exist; use rotation, position, scale, visible and secs"]);
    /// `cli.jogo.set_model_expects_a_glb`
    pub const JOGO_SET_MODEL_EXPECTS_A_GLB: Txt = Txt(["set_model espera um .glb do projeto, recebi '{path}'", "set_model expects a .glb from the project, got '{path}'"]);
    /// `cli.jogo.has_no_link_from_to`
    pub const JOGO_HAS_NO_LINK_FROM_TO: Txt = Txt(["'{net}' não tem ligação de {a} para {b}", "'{net}' has no link from {a} to {b}"]);
    /// `cli.jogo.the_joint_needs_two_different`
    pub const JOGO_THE_JOINT_NEEDS_TWO_DIFFERENT: Txt = Txt(["a junta precisa de dois objetos diferentes; \"\" prende no mundo", "the joint needs two different objects; \"\" holds it to the world"]);
    /// `cli.jogo.has_no_rigidbody_the_joint`
    pub const JOGO_HAS_NO_RIGIDBODY_THE_JOINT: Txt = Txt(["'{x}' não tem rigidbody: a junta precisa dele nos dois lados", "'{x}' has no rigidbody: the joint needs one on both sides"]);
    /// `cli.jogo.came_from_a_map`
    pub const JOGO_CAME_FROM_A_MAP: Txt = Txt(["veio de um mapa", "came from a map"]);
    /// `cli.jogo.every_needs_a_time_above`
    pub const JOGO_EVERY_NEEDS_A_TIME_ABOVE: Txt = Txt(["every precisa de um tempo maior que zero", "every needs a time above zero"]);
    /// `cli.jogo.has_no_color_needs_mesh`
    pub const JOGO_HAS_NO_COLOR_NEEDS_MESH: Txt = Txt(["'{id}' não tem cor (precisa de mesh, sprite, light ou um item de tela com cor)", "'{id}' has no color (needs mesh, sprite, light or a screen item with a color)"]);
    /// `cli.jogo.has_no_light`
    pub const JOGO_HAS_NO_LIGHT: Txt = Txt(["'{id}' não tem light", "'{id}' has no light"]);
    /// `cli.jogo.has_no_timeline`
    pub const JOGO_HAS_NO_TIMELINE: Txt = Txt(["'{id}' não tem timeline", "'{id}' has no timeline"]);
    /// `cli.jogo.camera_zoom_needs_a_value`
    pub const JOGO_CAMERA_ZOOM_NEEDS_A_VALUE: Txt = Txt(["camera_zoom precisa de um valor maior que zero: 1 = normal, 2 = aproxima o dobro", "camera_zoom needs a value above zero: 1 = normal, 2 = twice as close"]);
    /// `cli.jogo.invalid_color_use_rrggbb_3`
    pub const JOGO_INVALID_COLOR_USE_RRGGBB_3: Txt = Txt(["cor inválida '{c}', use #rrggbb", "invalid color '{c}', use #rrggbb"]);
    /// `cli.jogo.shot_type_doesn_t_exist`
    pub const JOGO_SHOT_TYPE_DOESN_T_EXIST: Txt = Txt(["tipo de plano '{a}' não existe; use {b}", "shot type '{a}' doesn't exist; use {b}"]);
    /// `cli.jogo.shake_doesn_t_exist_use`
    pub const JOGO_SHAKE_DOESN_T_EXIST_USE: Txt = Txt(["tremida '{name}' não existe; use {a}", "shake '{name}' doesn't exist; use {a}"]);
    /// `cli.jogo.set_time_scale_needs_0`
    pub const JOGO_SET_TIME_SCALE_NEEDS_0: Txt = Txt(["set_time_scale precisa de 0 ou mais: 1 = normal, 0,3 = câmera lenta, 0 = pausa do mundo", "set_time_scale needs 0 or more: 1 = normal, 0.3 = slow motion, 0 = the world pauses"]);
    /// `cli.jogo.style_doesn_t_exist_use`
    pub const JOGO_STYLE_DOESN_T_EXIST_USE: Txt = Txt(["estilo '{name}' não existe; use dia, por_do_sol, noite, retro ou neutro", "style '{name}' doesn't exist; use day, sunset, night, retro or neutro"]);
    /// `cli.jogo.kind_doesn_t_exist_use`
    pub const JOGO_KIND_DOESN_T_EXIST_USE: Txt = Txt(["jeito '{kind}' não existe; use tocha, pulsar, falhando ou giroflex", "kind '{kind}' doesn't exist; use torch, pulse, broken or siren"]);
    /// `cli.jogo.quality_doesn_t_exist_use`
    pub const JOGO_QUALITY_DOESN_T_EXIST_USE: Txt = Txt(["qualidade '{name}' não existe; use baixa, média ou alta", "quality '{name}' doesn't exist; use low, medium or high"]);
    /// `cli.jogo.object_isn_t_in_the`
    pub const JOGO_OBJECT_ISN_T_IN_THE: Txt = Txt(["objeto '{id}' não existe na cena", "object '{id}' isn't in the scene"]);
    /// `cli.jogo.template_isn_t_in_the`
    pub const JOGO_TEMPLATE_ISN_T_IN_THE: Txt = Txt(["molde '{t}' não existe na cena", "template '{t}' isn't in the scene"]);
    /// `cli.jogo.didn_t_come_from_take`
    pub const JOGO_DIDN_T_COME_FROM_TAKE: Txt = Txt(["'{id}' não veio de take nem de create", "'{id}' didn't come from take or create"]);
    /// `cli.jogo.has_no_model_to_change`
    pub const JOGO_HAS_NO_MODEL_TO_CHANGE: Txt = Txt(["'{id}' não tem model para trocar o conjunto de animações", "'{id}' has no model to change the animation set"]);
    /// `cli.jogo.target_is_the_id_of`
    pub const JOGO_TARGET_IS_THE_ID_OF: Txt = Txt(["target é o id de um objeto, ou \"\" para pisar no chão", "target is the id of an object, or \"\" to step on the ground"]);
    /// `cli.jogo.option_doesn_t_exist_use_6`
    pub const JOGO_OPTION_DOESN_T_EXIST_USE_6: Txt = Txt(["opção '{k}' não existe; use target, weight e offset", "option '{k}' doesn't exist; use target, weight and offset"]);
    /// `cli.jogo.has_no_terrain_or_the`
    pub const JOGO_HAS_NO_TERRAIN_OR_THE: Txt = Txt(["'{id}' não tem terrain (ou a imagem de relevo não carregou)", "'{id}' has no terrain (or the heightmap image didn't load)"]);
    /// `cli.jogo.tile_doesn_t_exist_the`
    pub const JOGO_TILE_DOESN_T_EXIST_THE: Txt = Txt(["o bloco {n} não existe: a imagem tem de 0 a {a}, e -1 apaga", "tile {n} doesn't exist: the image has 0 to {a}, and -1 erases"]);
    /// `cli.jogo.column_row_is_outside_the`
    pub const JOGO_COLUMN_ROW_IS_OUTSIDE_THE: Txt = Txt(["a coluna {x}, linha {y} fica fora do mapa", "column {x}, row {y} is outside the map"]);
    /// `cli.jogo.paused_is_true_or_false`
    pub const JOGO_PAUSED_IS_TRUE_OR_FALSE: Txt = Txt(["paused é true ou false", "paused is true or false"]);
    /// `cli.jogo.option_doesn_t_exist_use_7`
    pub const JOGO_OPTION_DOESN_T_EXIST_USE_7: Txt = Txt(["opção '{k}' não existe; use volume, pitch, muffle, paused é secs", "option '{k}' doesn't exist; use volume, pitch, muffle, paused and secs"]);
    /// `cli.jogo.has_no`
    pub const JOGO_HAS_NO: Txt = Txt(["'{a}' não tem {b}", "'{a}' has no {b}"]);
    /// `cli.jogo.offset_is_x_y`
    pub const JOGO_OFFSET_IS_X_Y: Txt = Txt(["offset é [x, y]", "offset is [x, y]"]);
    /// `cli.jogo.option_doesn_t_exist_use_8`
    pub const JOGO_OPTION_DOESN_T_EXIST_USE_8: Txt = Txt(["opção '{k}' não existe; use offset, alpha e scale", "option '{k}' doesn't exist; use offset, alpha and scale"]);
    /// `cli.jogo.vibration_strength_doesn_t_exist`
    pub const JOGO_VIBRATION_STRENGTH_DOESN_T_EXIST: Txt = Txt(["força de vibração '{n}' não existe; use \"leve\", \"média\" ou \"forte\", ou vibrate(0.5, 0.04)", "vibration strength '{n}' doesn't exist; use \"light\", \"medium\" or \"strong\", or vibrate(0.5, 0.04)"]);
    /// `cli.jogo.ad_type`
    pub const JOGO_AD_TYPE: Txt = Txt(["tipo de anúncio", "ad type"]);
    /// `cli.jogo.product_isn_t_in_services`
    pub const JOGO_PRODUCT_ISN_T_IN_SERVICES: Txt = Txt(["o produto '{id}' não está em services.store.products do forja.json; tem: {a}", "product '{id}' isn't in services.store.products of forja.json; it has: {a}"]);
    /// `cli.jogo.notify_seconds_from_1_to`
    pub const JOGO_NOTIFY_SECONDS_FROM_1_TO: Txt = Txt(["notify: segundos de 1 a 30 dias (2592000)", "notify: seconds from 1 to 30 days (2592000)"]);
    /// `cli.jogo.ad_result`
    pub const JOGO_AD_RESULT: Txt = Txt(["resultado de anúncio", "ad result"]);
    /// `cli.jogo.app_state`
    pub const JOGO_APP_STATE: Txt = Txt(["estado do app", "app state"]);
    /// `cli.jogo.purchase_result`
    pub const JOGO_PURCHASE_RESULT: Txt = Txt(["resultado de compra", "purchase result"]);
    /// `cli.jogo.script_didn_t_load`
    pub const JOGO_SCRIPT_DIDN_T_LOAD: Txt = Txt(["script '{a}' não carregou", "script '{a}' didn't load"]);
    /// `cli.jogo.the_game_keeps_the_previous`
    pub const JOGO_THE_GAME_KEEPS_THE_PREVIOUS: Txt = Txt(["{path}: {a} (o jogo segue com a versão anterior)", "{path}: {a} (the game keeps the previous version)"]);
    /// `cli.jogo.in_on_reload`
    pub const JOGO_IN_ON_RELOAD: Txt = Txt(["{a} ({b}) em on_reload: {c}", "{a} ({b}) in on_reload: {c}"]);
    /// `cli.jogo.script_reloaded_on_object_s`
    pub const JOGO_SCRIPT_RELOADED_ON_OBJECT_S: Txt = Txt(["[script] {p} recarregado em {n} objeto(s)", "[script] {p} reloaded on {n} object(s)"]);
    /// `cli.jogo.bot_write_fn_on_start`
    pub const JOGO_BOT_WRITE_FN_ON_START: Txt = Txt(["bot: escreva fn on_start() { ... } ou fn on_update(dt) { ... }; comandos fora de uma função não rodam", "bot: write fn on_start() { ... } or fn on_update(dt) { ... }; commands outside a function don't run"]);
    /// `cli.jogo.in`
    pub const JOGO_IN: Txt = Txt(["{a} ({b}) em {f}: {erro}", "{a} ({b}) in {f}: {erro}"]);
    /// `cli.jogo.invalid_vibration_strength`
    pub const JOGO_INVALID_VIBRATION_STRENGTH: Txt = Txt(["força de vibração inválida", "invalid vibration strength"]);
    /// `cli.jogo.track_must_be_snake_case`
    pub const JOGO_TRACK_MUST_BE_SNAKE_CASE: Txt = Txt(["track: '{name}' precisa ser em snake_case (letras minúsculas, números e _), até 40 letras, como fase_concluida", "track: '{name}' must be snake_case (lowercase letters, numbers and _), up to 40 letters, like level_complete"]);
    /// `cli.jogo.phone_pack_states`
    pub const JOGO_PHONE_PACK_STATES: Txt = Txt(["celular: pack.states: {erro}", "phone: pack.states: {erro}"]);
    /// `cli.jogo.the_phone_only_answers_inside`
    pub const JOGO_THE_PHONE_ONLY_ANSWERS_INSIDE: Txt = Txt(["o celular só responde dentro de um script", "the phone only answers inside a script"]);
    /// `cli.jogo.screenshot_the_name_is_empty`
    pub const JOGO_SCREENSHOT_THE_NAME_IS_EMPTY: Txt = Txt(["screenshot: o nome está vazio", "screenshot: the name is empty"]);
    /// `cli.jogo.screenshot_this_game_has_no`
    pub const JOGO_SCREENSHOT_THIS_GAME_HAS_NO: Txt = Txt(["screenshot: este jogo não tem pasta para gravar fotos", "screenshot: this game has no folder to save pictures"]);
    /// `cli.jogo.the_game_has_no_language_2`
    pub const JOGO_THE_GAME_HAS_NO_LANGUAGE_2: Txt = Txt(["o jogo não tem o idioma '{code}'", "the game has no language '{code}'"]);
    /// `cli.jogo.progress_wasn_t_saved`
    pub const JOGO_PROGRESS_WASN_T_SAVED: Txt = Txt(["progresso não foi salvo: {erro}", "progress wasn't saved: {erro}"]);
    /// `cli.jogo.expects_x_y_z_got`
    pub const JOGO_EXPECTS_X_Y_Z_GOT: Txt = Txt(["'{a}' espera [x, y, z], recebi {v}", "'{a}' expects [x, y, z], got {v}"]);
    /// `cli.jogo.doesn_t_work_in_a`
    pub const JOGO_DOESN_T_WORK_IN_A: Txt = Txt(["'{k}' não vale num passo; use field, to, secs e curve, ou wait", "'{k}' doesn't work in a step; use field, to, secs and curve, or wait"]);
    /// `cli.jogo.is_inside`
    pub const JOGO_IS_INSIDE: Txt = Txt(["'{to}' está dentro de '{id}'", "'{to}' is inside '{id}'"]);
    /// `cli.jogo.usage_forja_bake_project_folder`
    pub const JOGO_USAGE_FORJA_BAKE_PROJECT_FOLDER: Txt = Txt(["uso: forja_bake <pasta do projeto> <cena>", "usage: forja_bake <project folder> <scene>"]);
    /// `cli.jogo.this_device_doesn_t_have`
    pub const JOGO_THIS_DEVICE_DOESN_T_HAVE: Txt = Txt(["este aparelho ainda não tem este serviço", "this device doesn't have this service yet"]);
    /// `cli.jogo.phone_failed`
    pub const JOGO_PHONE_FAILED: Txt = Txt(["celular: {a} falhou: {b}", "phone: {a} failed: {b}"]);
    /// `cli.jogo.phone_background_thread`
    pub const JOGO_PHONE_BACKGROUND_THREAD: Txt = Txt(["linha de fundo do celular", "phone background thread"]);
    /// `cli.jogo.image_doesn_t_exist`
    pub const JOGO_IMAGE_DOESN_T_EXIST: Txt = Txt(["a imagem {a} não existe", "image {a} doesn't exist"]);
    /// `cli.jogo.no_folder_for_the_simulated`
    pub const JOGO_NO_FOLDER_FOR_THE_SIMULATED: Txt = Txt(["sem pasta para a galeria simulada", "no folder for the simulated gallery"]);
    /// `cli.jogo.invalid_image_path_use_what`
    pub const JOGO_INVALID_IMAGE_PATH_USE_WHAT: Txt = Txt(["caminho de imagem inválido: '{arquivo}'; use o que screenshot() devolve ou images/x.png", "invalid image path: '{arquivo}'; use what screenshot() returns or images/x.png"]);
    /// `cli.jogo.the_phone_background_thread_stopped`
    pub const JOGO_THE_PHONE_BACKGROUND_THREAD_STOPPED: Txt = Txt(["a linha de fundo do celular parou", "the phone background thread stopped"]);
    /// `cli.jogo.phone_vibrate_for_ms`
    pub const JOGO_PHONE_VIBRATE_FOR_MS: Txt = Txt(["celular: vibrar {a} por {ms} ms", "phone: vibrate {a} for {ms} ms"]);
    /// `cli.jogo.service_name_is_empty_or`
    pub const JOGO_SERVICE_NAME_IS_EMPTY_OR: Txt = Txt(["nome de serviço vazio ou longo demais", "service name is empty or too long"]);
    /// `cli.jogo.phone_save_to_gallery`
    pub const JOGO_PHONE_SAVE_TO_GALLERY: Txt = Txt(["celular: salvar na galeria {path}", "phone: save to gallery {path}"]);
    /// `cli.jogo.phone_share`
    pub const JOGO_PHONE_SHARE: Txt = Txt(["celular: compartilhar \"{text}\" {path}", "phone: share \"{text}\" {path}"]);
    /// `cli.jogo.phone_native`
    pub const JOGO_PHONE_NATIVE: Txt = Txt(["celular: native {name} {data}", "phone: native {name} {data}"]);
    /// `cli.jogo.phone_open_link`
    pub const JOGO_PHONE_OPEN_LINK: Txt = Txt(["celular: abrir link {url}", "phone: open link {url}"]);
    /// `cli.jogo.phone_copy`
    pub const JOGO_PHONE_COPY: Txt = Txt(["celular: copiar \"{text}\"", "phone: copy \"{text}\""]);
    /// `cli.jogo.open_url_can_t_be_opened`
    pub const JOGO_OPEN_URL_CAN_T_BE_OPENED: Txt = Txt(["open_url: '{url}' não abre; use um endereço completo e sem espaços, como https://example.com/privacy ou mailto:help@example.com", "open_url: '{url}' can't be opened; use a full address with no spaces, like https://example.com/privacy or mailto:help@example.com"]);
    /// `cli.jogo.open_url_a_link_was_opened`
    pub const JOGO_OPEN_URL_A_LINK_WAS_OPENED: Txt = Txt(["open_url: um link foi aberto há menos de 1 segundo; chame uma vez por toque", "open_url: a link was opened less than 1 second ago; call it once per tap"]);
    /// `cli.jogo.copy_text_the_text_has`
    pub const JOGO_COPY_TEXT_THE_TEXT_HAS: Txt = Txt(["copy_text: o texto tem {a} bytes; copie até {b}", "copy_text: the text has {a} bytes; copy up to {b}"]);
    /// `cli.jogo.set_max_fps_is_out_of`
    pub const JOGO_SET_MAX_FPS_IS_OUT_OF: Txt = Txt(["set_max_fps: {a} está fora do limite; use de {b} a {c} (30 poupa bateria, 60 é o comum), ou 0 para o do próprio motor", "set_max_fps: {a} is out of range; use {b} to {c} (30 saves battery, 60 is the usual), or 0 for the engine's own"]);
    /// `cli.jogo.no_app_on_this_device_opens`
    pub const JOGO_NO_APP_ON_THIS_DEVICE_OPENS: Txt = Txt(["nenhum app deste aparelho abre este endereço", "no app on this device opens this address"]);
    /// `cli.jogo.this_device_didn_t_copy`
    pub const JOGO_THIS_DEVICE_DIDN_T_COPY: Txt = Txt(["este aparelho não copiou o texto", "this device didn't copy the text"]);
}

pub mod cmd {
    use super::Txt;
    /// `cmd.paleta`
    pub const PALETA: Txt = Txt(["Abrir paleta de comandos", "Abrir paleta de comandos"]);
    /// `cmd.jogar`
    pub const JOGAR: Txt = Txt(["Jogar ou parar", "Jogar ou parar"]);
    /// `cmd.pausar`
    pub const PAUSAR: Txt = Txt(["Pausar ou continuar", "Pausar ou continuar"]);
    /// `cmd.salvar`
    pub const SALVAR: Txt = Txt(["Salvar", "Salvar"]);
    /// `cmd.desfazer`
    pub const DESFAZER: Txt = Txt(["Desfazer", "Desfazer"]);
    /// `cmd.refazer`
    pub const REFAZER: Txt = Txt(["Refazer", "Refazer"]);
    /// `cmd.duplicar`
    pub const DUPLICAR: Txt = Txt(["Duplicar objeto", "Duplicar objeto"]);
    /// `cmd.excluir`
    pub const EXCLUIR: Txt = Txt(["Excluir objeto", "Excluir objeto"]);
    /// `cmd.renomear`
    pub const RENOMEAR: Txt = Txt(["Renomear objeto", "Renomear objeto"]);
    /// `cmd.focar`
    pub const FOCAR: Txt = Txt(["Focar na seleção", "Focar na seleção"]);
    /// `cmd.mover`
    pub const MOVER: Txt = Txt(["Ferramenta Mover", "Ferramenta Mover"]);
    /// `cmd.girar`
    pub const GIRAR: Txt = Txt(["Ferramenta Girar", "Ferramenta Girar"]);
    /// `cmd.escala`
    pub const ESCALA: Txt = Txt(["Ferramenta Escala", "Ferramenta Escala"]);
    /// `cmd.lateral`
    pub const LATERAL: Txt = Txt(["Mostrar ou ocultar barra lateral", "Mostrar ou ocultar barra lateral"]);
    /// `cmd.inferior`
    pub const INFERIOR: Txt = Txt(["Mostrar ou ocultar painel inferior", "Mostrar ou ocultar painel inferior"]);
    /// `cmd.ia`
    pub const IA: Txt = Txt(["Mostrar ou ocultar painel da IA", "Mostrar ou ocultar painel da IA"]);
    /// `cmd.fechar_aba`
    pub const FECHAR_ABA: Txt = Txt(["Fechar aba", "Fechar aba"]);
    /// `cmd.proxima_aba`
    pub const PROXIMA_ABA: Txt = Txt(["Próxima aba", "Próxima aba"]);
    /// `cmd.buscar`
    pub const BUSCAR: Txt = Txt(["Buscar", "Buscar"]);
    /// `cmd.substituir`
    pub const SUBSTITUIR: Txt = Txt(["Substituir no arquivo", "Substituir no arquivo"]);
    /// `cmd.prefs`
    pub const PREFS: Txt = Txt(["Abrir preferências", "Abrir preferências"]);
    /// `cmd.atalhos`
    pub const ATALHOS: Txt = Txt(["Ver atalhos", "Ver atalhos"]);
    /// `cmd.add_componente`
    pub const ADD_COMPONENTE: Txt = Txt(["Adicionar componente", "Adicionar componente"]);
    /// `cmd.nova_cena`
    pub const NOVA_CENA: Txt = Txt(["Nova cena", "Nova cena"]);
    /// `cmd.trocar_cena`
    pub const TROCAR_CENA: Txt = Txt(["Trocar de cena", "Trocar de cena"]);
    /// `cmd.novo_script`
    pub const NOVO_SCRIPT: Txt = Txt(["Novo script", "Novo script"]);
    /// `cmd.abrir_projeto`
    pub const ABRIR_PROJETO: Txt = Txt(["Abrir projeto", "Abrir projeto"]);
    /// `cmd.tela_inicial`
    pub const TELA_INICIAL: Txt = Txt(["Voltar à tela inicial", "Voltar à tela inicial"]);
    /// `cmd.config_projeto`
    pub const CONFIG_PROJETO: Txt = Txt(["Configurações do projeto", "Configurações do projeto"]);
    /// `cmd.gerar_android`
    pub const GERAR_ANDROID: Txt = Txt(["Gerar app Android", "Gerar app Android"]);
    /// `cmd.gerar_ios`
    pub const GERAR_IOS: Txt = Txt(["Gerar app iPhone (simulador)", "Gerar app iPhone (simulador)"]);
    /// `cmd.ver_problemas`
    pub const VER_PROBLEMAS: Txt = Txt(["Ver problemas", "Ver problemas"]);
    /// `cmd.limpar_console`
    pub const LIMPAR_CONSOLE: Txt = Txt(["Limpar console", "Limpar console"]);
    /// `cmd.conectar_ia`
    pub const CONECTAR_IA: Txt = Txt(["Conectar IA", "Conectar IA"]);
    /// `cmd.ver_no_celular`
    pub const VER_NO_CELULAR: Txt = Txt(["Ver no celular", "Ver no celular"]);
    /// `cmd.parar_celular`
    pub const PARAR_CELULAR: Txt = Txt(["Parar o modo de teste", "Parar o modo de teste"]);
    /// `cmd.reiniciar_celular`
    pub const REINICIAR_CELULAR: Txt = Txt(["Reiniciar o jogo no celular", "Reiniciar o jogo no celular"]);
    /// `cmd.reiniciar_cena`
    pub const REINICIAR_CENA: Txt = Txt(["Reiniciar a cena", "Reiniciar a cena"]);
    /// `cmd.ver_caminhos`
    pub const VER_CAMINHOS: Txt = Txt(["Mostrar ou esconder onde dá para andar", "Show or hide where things can walk"]);
    /// `cmd.previa`
    pub const PREVIA: Txt = Txt(["Ligar ou desligar a prévia dos efeitos", "Ligar ou desligar a prévia dos efeitos"]);
}

pub mod codigo {
    use super::Txt;
    /// `codigo.salvar`
    pub const SALVAR: Txt = Txt(["Salvar", "Salvar"]);
    /// `codigo.erro_linha`
    pub const ERRO_LINHA: Txt = Txt(["Linha {l}, coluna {c}: {mensagem}", "Linha {l}, coluna {c}: {mensagem}"]);
    /// `codigo.novo_script`
    pub const NOVO_SCRIPT: Txt = Txt(["Novo script…", "Novo script…"]);
    /// `codigo.novo_script.titulo`
    pub const NOVO_SCRIPT_TITULO: Txt = Txt(["Nome do script", "Nome do script"]);
    /// `codigo.novo_script.modelo`
    pub const NOVO_SCRIPT_MODELO: Txt = Txt(["// Roda uma vez quando o objeto aparece.\nfn on_start() {\n}\n\n// Roda a cada quadro. dt = segundos desde o último quadro.\nfn on_update(dt) {\n}\n", "// Roda uma vez quando o objeto aparece.\nfn on_start() {\n}\n\n// Roda a cada quadro. dt = segundos desde o último quadro.\nfn on_update(dt) {\n}\n"]);
    /// `codigo.buscar`
    pub const BUSCAR: Txt = Txt(["Buscar", "Buscar"]);
    /// `codigo.substituir`
    pub const SUBSTITUIR: Txt = Txt(["Substituir", "Substituir"]);
    /// `codigo.substituir_tudo`
    pub const SUBSTITUIR_TUDO: Txt = Txt(["Substituir tudo", "Substituir tudo"]);
    /// `codigo.ir_para_linha`
    pub const IR_PARA_LINHA: Txt = Txt(["Ir para a linha…", "Ir para a linha…"]);
    /// `codigo.resultados`
    pub const RESULTADOS: Txt = Txt(["{i} de {n}", "{i} de {n}"]);
    /// `codigo.conflito`
    pub const CONFLITO: Txt = Txt(["A IA mudou este script enquanto você editava.", "A IA mudou este script enquanto você editava."]);
    /// `codigo.conflito.usar_ia`
    pub const CONFLITO_USAR_IA: Txt = Txt(["Usar a versão da IA", "Usar a versão da IA"]);
    /// `codigo.conflito.manter`
    pub const CONFLITO_MANTER: Txt = Txt(["Manter a minha", "Manter a minha"]);
}

pub mod comp {
    use super::Txt;
    /// `comp.mesh`
    pub const MESH: Txt = Txt(["Forma 3D", "Forma 3D"]);
    /// `comp.model`
    pub const MODEL: Txt = Txt(["Modelo 3D", "Modelo 3D"]);
    /// `comp.sprite`
    pub const SPRITE: Txt = Txt(["Imagem 2D", "Imagem 2D"]);
    /// `comp.light`
    pub const LIGHT: Txt = Txt(["Luz", "Luz"]);
    /// `comp.camera`
    pub const CAMERA: Txt = Txt(["Câmera", "Câmera"]);
    /// `comp.rigidbody`
    pub const RIGIDBODY: Txt = Txt(["Corpo físico", "Physics body"]);
    /// `comp.collider`
    pub const COLLIDER: Txt = Txt(["Colisão", "Collision"]);
    /// `comp.script`
    pub const SCRIPT: Txt = Txt(["Script", "Script"]);
    /// `comp.audio`
    pub const AUDIO: Txt = Txt(["Som", "Som"]);
    /// `comp.particles`
    pub const PARTICLES: Txt = Txt(["Partículas", "Partículas"]);
    /// `comp.trail`
    pub const TRAIL: Txt = Txt(["Rastro", "Rastro"]);
    /// `comp.text`
    pub const TEXT: Txt = Txt(["Texto na tela", "Texto na tela"]);
    /// `comp.button`
    pub const BUTTON: Txt = Txt(["Botão na tela", "Botão na tela"]);
    /// `comp.joystick`
    pub const JOYSTICK: Txt = Txt(["Joystick", "Joystick"]);
    /// `comp.bar`
    pub const BAR: Txt = Txt(["Barra", "Barra"]);
    /// `comp.vehicle`
    pub const VEHICLE: Txt = Txt(["Carro", "Carro"]);
    /// `comp.joint`
    pub const JOINT: Txt = Txt(["Junta", "Junta"]);
    /// `comp.model_part`
    pub const MODEL_PART: Txt = Txt(["Parte do modelo", "Model part"]);
    /// `comp.tilemap`
    pub const TILEMAP: Txt = Txt(["Mapa de blocos", "Tile map"]);
    /// `comp.nav_agent`
    pub const NAV_AGENT: Txt = Txt(["Acha caminho", "Pathfinder"]);
    /// `comp.net_sync`
    pub const NET_SYNC: Txt = Txt(["Multijogador", "Multiplayer"]);
    /// `comp.nav_obstacle`
    pub const NAV_OBSTACLE: Txt = Txt(["Obstáculo", "Obstacle"]);
    /// `comp.terrain`
    pub const TERRAIN: Txt = Txt(["Terreno", "Terrain"]);
    /// `comp.lod`
    pub const LOD: Txt = Txt(["Versões leves", "Lighter versions"]);
    /// `comp.image`
    pub const IMAGE: Txt = Txt(["Imagem na tela", "Screen image"]);
    /// `comp.panel`
    pub const PANEL: Txt = Txt(["Painel na tela", "Screen panel"]);
    /// `comp.list`
    pub const LIST: Txt = Txt(["Lista na tela", "Screen list"]);
    /// `comp.input`
    pub const INPUT: Txt = Txt(["Campo de texto", "Text field"]);
    /// `comp.text_field`
    pub const TEXT_FIELD: Txt = Txt(["Campo de texto", "Text field"]);
    /// `comp.tabs`
    pub const TABS: Txt = Txt(["Abas na tela", "Screen tabs"]);
    /// `comp.visual`
    pub const VISUAL: Txt = Txt(["Visual", "Visual"]);
    /// `comp.camera_rig`
    pub const CAMERA_RIG: Txt = Txt(["Câmera cinema", "Câmera cinema"]);
    /// `comp.virtual_camera`
    pub const VIRTUAL_CAMERA: Txt = Txt(["Câmera virtual", "Virtual camera"]);
    /// `comp.camera_rail`
    pub const CAMERA_RAIL: Txt = Txt(["Trilho câmera", "Trilho câmera"]);
    /// `comp.path_graph`
    pub const PATH_GRAPH: Txt = Txt(["Rede caminhos", "Path network"]);
    /// `comp.tilt`
    pub const TILT: Txt = Txt(["Inclinação", "Tilt"]);
    /// `comp.crowd`
    pub const CROWD: Txt = Txt(["Multidão", "Crowd"]);
    /// `comp.camera_view`
    pub const CAMERA_VIEW: Txt = Txt(["Câmera na tela", "Camera on screen"]);
    /// `comp.timeline`
    pub const TIMELINE: Txt = Txt(["Linha do tempo", "Linha do tempo"]);
    /// `comp.shader`
    pub const SHADER: Txt = Txt(["Shader do projeto", "Project shader"]);
    /// `comp.animator`
    pub const ANIMATOR: Txt = Txt(["Animador", "Animator"]);
    /// `comp.reflection_probe`
    pub const REFLECTION_PROBE: Txt = Txt(["Reflexo do lugar", "Reflection probe"]);
    /// `comp.decal`
    pub const DECAL: Txt = Txt(["Decalque", "Decal"]);
    /// `comp.materials`
    pub const MATERIALS: Txt = Txt(["Materiais por parte", "Materials by part"]);
    /// `comp.ik`
    pub const IK: Txt = Txt(["IK de 2 ossos", "2-bone IK"]);
    /// `comp.ragdoll`
    pub const RAGDOLL: Txt = Txt(["Boneco de pano", "Ragdoll"]);
    /// `comp.cloth`
    pub const CLOTH: Txt = Txt(["Tecido", "Cloth"]);
    /// `comp.spring_bones`
    pub const SPRING_BONES: Txt = Txt(["Ossos que balançam", "Spring bones"]);
    /// `comp.bone_attachment`
    pub const BONE_ATTACHMENT: Txt = Txt(["Preso a um osso", "Bone attachment"]);
    /// `comp.reverb_zone`
    pub const REVERB_ZONE: Txt = Txt(["Zona de eco", "Reverb zone"]);
    /// `comp.scatter`
    pub const SCATTER: Txt = Txt(["Espalhar cópias", "Scatter copies"]);
}

pub mod comum {
    use super::Txt;
    /// `comum.cancelar`
    pub const CANCELAR: Txt = Txt(["Cancelar", "Cancel"]);
    /// `comum.salvar`
    pub const SALVAR: Txt = Txt(["Salvar", "Save"]);
    /// `comum.nao_salvar`
    pub const NAO_SALVAR: Txt = Txt(["Não salvar", "Don't save"]);
    /// `comum.fechar`
    pub const FECHAR: Txt = Txt(["Fechar", "Close"]);
    /// `comum.copiar`
    pub const COPIAR: Txt = Txt(["Copiar", "Copy"]);
    /// `comum.excluir`
    pub const EXCLUIR: Txt = Txt(["Excluir", "Delete"]);
    /// `comum.renomear`
    pub const RENOMEAR: Txt = Txt(["Renomear", "Rename"]);
    /// `comum.duplicar`
    pub const DUPLICAR: Txt = Txt(["Duplicar", "Duplicate"]);
    /// `comum.desfazer`
    pub const DESFAZER: Txt = Txt(["Desfazer", "Undo"]);
    /// `comum.refazer`
    pub const REFAZER: Txt = Txt(["Refazer", "Redo"]);
    /// `comum.buscar`
    pub const BUSCAR: Txt = Txt(["Buscar", "Search"]);
    /// `comum.escolher`
    pub const ESCOLHER: Txt = Txt(["Escolher…", "Choose…"]);
    /// `comum.escolher_arquivo`
    pub const ESCOLHER_ARQUIVO: Txt = Txt(["Escolher arquivo…", "Choose file…"]);
    /// `comum.trocar`
    pub const TROCAR: Txt = Txt(["Trocar…", "Change…"]);
    /// `comum.carregando`
    pub const CARREGANDO: Txt = Txt(["Carregando…", "Loading…"]);
    /// `comum.ok`
    pub const OK: Txt = Txt(["Pronto", "Done"]);
    /// `comum.tentar_de_novo`
    pub const TENTAR_DE_NOVO: Txt = Txt(["Tentar de novo", "Try again"]);
    /// `comum.abrir_pasta`
    pub const ABRIR_PASTA: Txt = Txt(["Abrir pasta", "Open folder"]);
    /// `comum.mostrar_detalhes`
    pub const MOSTRAR_DETALHES: Txt = Txt(["Mostrar detalhes", "Show details"]);
    /// `comum.ocultar_detalhes`
    pub const OCULTAR_DETALHES: Txt = Txt(["Ocultar detalhes", "Hide details"]);
}

pub mod conserto {
    use super::Txt;
    /// `conserto.duplicate_id`
    pub const DUPLICATE_ID: Txt = Txt(["Renomeie um deles.", "Renomeie um deles."]);
    /// `conserto.missing_parent`
    pub const MISSING_PARENT: Txt = Txt(["Arraste-o para outro lugar na Hierarquia.", "Arraste-o para outro lugar na Hierarquia."]);
    /// `conserto.parent_cycle`
    pub const PARENT_CYCLE: Txt = Txt(["Arraste-o para fora do grupo na Hierarquia.", "Arraste-o para fora do grupo na Hierarquia."]);
    /// `conserto.bad_path`
    pub const BAD_PATH: Txt = Txt(["Escolha um arquivo de dentro do projeto.", "Escolha um arquivo de dentro do projeto."]);
    /// `conserto.missing_file`
    pub const MISSING_FILE: Txt = Txt(["Escolha outro arquivo no Inspetor.", "Escolha outro arquivo no Inspetor."]);
    /// `conserto.script_syntax`
    pub const SCRIPT_SYNTAX: Txt = Txt(["Abra o script na linha indicada.", "Abra o script na linha indicada."]);
    /// `conserto.bad_color`
    pub const BAD_COLOR: Txt = Txt(["Escolha a cor no seletor.", "Escolha a cor no seletor."]);
    /// `conserto.bad_scale`
    pub const BAD_SCALE: Txt = Txt(["Use números positivos.", "Use números positivos."]);
    /// `conserto.bad_size`
    pub const BAD_SIZE: Txt = Txt(["Use números positivos.", "Use números positivos."]);
    /// `conserto.collider_without_shape`
    pub const COLLIDER_WITHOUT_SHAPE: Txt = Txt(["Escolha a forma na Colisão ou adicione uma Forma 3D.", "Escolha a forma na Colisão ou adicione uma Forma 3D."]);
    /// `conserto.bad_mass`
    pub const BAD_MASS: Txt = Txt(["Use um número positivo.", "Use um número positivo."]);
    /// `conserto.body_without_collider`
    pub const BODY_WITHOUT_COLLIDER: Txt = Txt(["Adicione o componente Colisão.", "Adicione o componente Colisão."]);
    /// `conserto.nested_body`
    pub const NESTED_BODY: Txt = Txt(["Tire-o do grupo na Hierarquia.", "Tire-o do grupo na Hierarquia."]);
    /// `conserto.missing_target`
    pub const MISSING_TARGET: Txt = Txt(["Escolha outro objeto em Seguir ou Olhar para.", "Escolha outro objeto em Seguir ou Olhar para."]);
    /// `conserto.no_camera`
    pub const NO_CAMERA: Txt = Txt(["Adicione uma Câmera.", "Adicione uma Câmera."]);
    /// `conserto.many_cameras`
    pub const MANY_CAMERAS: Txt = Txt(["Deixe só uma câmera ou transforme as outras em molde.", "Deixe só uma câmera ou transforme as outras em molde."]);
    /// `conserto.no_light`
    pub const NO_LIGHT: Txt = Txt(["Adicione um Sol.", "Adicione um Sol."]);
    /// `conserto.mobile_shadows`
    pub const MOBILE_SHADOWS: Txt = Txt(["Deixe sombra só no Sol.", "Deixe sombra só no Sol."]);
    /// `conserto.joint_body`
    pub const JOINT_BODY: Txt = Txt(["Adicione o componente Corpo físico.", "Adicione o componente Corpo físico."]);
    /// `conserto.joint_self`
    pub const JOINT_SELF: Txt = Txt(["Escolha outro objeto em Preso em.", "Escolha outro objeto em Preso em."]);
    /// `conserto.missing_joint_target`
    pub const MISSING_JOINT_TARGET: Txt = Txt(["Escolha outro objeto em Preso em, ou deixe vazio para prender no mundo.", "Escolha outro objeto em Preso em, ou deixe vazio para prender no mundo."]);
    /// `conserto.joint_target_body`
    pub const JOINT_TARGET_BODY: Txt = Txt(["Adicione Corpo físico no outro objeto (Parado, se ele não se mexe).", "Adicione Corpo físico no outro objeto (Parado, se ele não se mexe)."]);
    /// `conserto.joint_static`
    pub const JOINT_STATIC: Txt = Txt(["Deixe pelo menos um dos dois como Cai e colide.", "Deixe pelo menos um dos dois como Cai e colide."]);
    /// `conserto.joint_axis`
    pub const JOINT_AXIS: Txt = Txt(["Use 1 em X, Y ou Z.", "Use 1 em X, Y ou Z."]);
    /// `conserto.joint_limits`
    pub const JOINT_LIMITS: Txt = Txt(["Troque os dois valores.", "Troque os dois valores."]);
    /// `conserto.joint_value`
    pub const JOINT_VALUE: Txt = Txt(["Use valores positivos em dureza, força do motor e resistência.", "Use valores positivos em dureza, força do motor e resistência."]);
    /// `conserto.vehicle_body`
    pub const VEHICLE_BODY: Txt = Txt(["Adicione Corpo físico (Cai e colide) e Colisão.", "Adicione Corpo físico (Cai e colide) e Colisão."]);
    /// `conserto.vehicle_wheels`
    pub const VEHICLE_WHEELS: Txt = Txt(["Adicione as rodas em Rodas.", "Adicione as rodas em Rodas."]);
    /// `conserto.vehicle_no_drive`
    pub const VEHICLE_NO_DRIVE: Txt = Txt(["Marque Recebe o motor nas rodas de tração.", "Marque Recebe o motor nas rodas de tração."]);
    /// `conserto.vehicle_value`
    pub const VEHICLE_VALUE: Txt = Txt(["Use valores positivos em raio da roda, velocidade máxima e dureza da mola.", "Use valores positivos em raio da roda, velocidade máxima e dureza da mola."]);
    /// `conserto.missing_wheel`
    pub const MISSING_WHEEL: Txt = Txt(["Crie a roda dentro do carro na Hierarquia.", "Crie a roda dentro do carro na Hierarquia."]);
    /// `conserto.wheel_parent`
    pub const WHEEL_PARENT: Txt = Txt(["Arraste a roda para dentro do carro na Hierarquia.", "Arraste a roda para dentro do carro na Hierarquia."]);
    /// `conserto.fit_without_model`
    pub const FIT_WITHOUT_MODEL: Txt = Txt(["Desligue Usar o modelo ou adicione um Modelo 3D.", "Desligue Usar o modelo ou adicione um Modelo 3D."]);
    /// `conserto.exact_dynamic`
    pub const EXACT_DYNAMIC: Txt = Txt(["Use \"Contorno simples\" ou uma forma simples na Colisão.", "Use \"Contorno simples\" ou uma forma simples na Colisão."]);
    /// `conserto.trail_value`
    pub const TRAIL_VALUE: Txt = Txt(["Use duração e largura maiores que zero, e largura final sem número negativo.", "Use duração e largura maiores que zero, e largura final sem número negativo."]);
    /// `conserto.wheel_collider`
    pub const WHEEL_COLLIDER: Txt = Txt(["Remova o componente Colisão da roda.", "Remova o componente Colisão da roda."]);
    /// `conserto.desconhecido`
    pub const DESCONHECIDO: Txt = Txt(["{conserto original}", "{conserto original}"]);
    /// `conserto.audio_distance`
    pub const AUDIO_DISTANCE: Txt = Txt(["Deixe a distância em que o som toca cheio menor que a distância em que ele some.", "Make the full-volume distance smaller than the distance where the sound fades out."]);
    /// `conserto.audio_format`
    pub const AUDIO_FORMAT: Txt = Txt(["Converta o som para .ogg (música) ou .wav.", "Convert the sound to .ogg (music) or .wav."]);
    /// `conserto.audio_value`
    pub const AUDIO_VALUE: Txt = Txt(["Use tom, queda e batidas por minuto maiores que zero, abafado e eco de 0 a 1, Doppler de 0 a 5 e nada negativo.", "Use pitch, falloff and beats per minute above zero, muffle and echo from 0 to 1, Doppler from 0 to 5, and no negative numbers."]);
    /// `conserto.camera_view_value`
    pub const CAMERA_VIEW_VALUE: Txt = Txt(["Use tamanho maior que zero, quadros por segundo sem número negativo e resolução de 16 a 2048.", "Use a size above zero, frames per second that are not negative, and a resolution from 16 to 2048."]);
    /// `conserto.crowd_templates`
    pub const CROWD_TEMPLATES: Txt = Txt(["Escolha em Moldes os objetos a copiar, desligados na cena.", "In Templates, pick the objects to copy, turned off in the scene."]);
    /// `conserto.crowd_value`
    pub const CROWD_VALUE: Txt = Txt(["Use Some depois de maior que Surge a partir, velocidade acima de zero (a mínima antes da máxima) e Quantidade até 2000.", "Make the fade-out distance larger than the appear distance, speed above zero (minimum before maximum), and count up to 2000."]);
    /// `conserto.light_sun_only`
    pub const LIGHT_SUN_ONLY: Txt = Txt(["Troque o tipo da luz para Sol ou limpe esses campos.", "Change the light type to Sun or clear those fields."]);
    /// `conserto.light_shafts_value`
    pub const LIGHT_SHAFTS_VALUE: Txt = Txt(["Use de 0 a 1: 0 desliga, 0,3 é uma névoa leve e 1 um lugar cheio de poeira.", "Use 0 to 1: 0 turns it off, 0.3 is a light haze and 1 a place full of dust."]);
    /// `conserto.light_shafts_no_sun`
    pub const LIGHT_SHAFTS_NO_SUN: Txt = Txt(["Ligue Sombras na luz do tipo Sol.", "Turn on Shadows on the Sun light."]);
    /// `conserto.part_and_model`
    pub const PART_AND_MODEL: Txt = Txt(["Remova o Modelo 3D ou a Forma 3D.", "Remove the 3D model or the 3D shape."]);
    /// `conserto.part_no_model`
    pub const PART_NO_MODEL: Txt = Txt(["Escolha o objeto que tem o Modelo 3D.", "Pick the object that has the 3D model."]);
    /// `conserto.path_graph_empty`
    pub const PATH_GRAPH_EMPTY: Txt = Txt(["Adicione pontos e ligue dois deles em Ligações.", "Add points and link two of them in Links."]);
    /// `conserto.path_graph_link`
    pub const PATH_GRAPH_LINK: Txt = Txt(["Ligue dois pontos diferentes da lista Pontos.", "Link two different points from the Points list."]);
    /// `conserto.path_graph_loose`
    pub const PATH_GRAPH_LOOSE: Txt = Txt(["Ligue o ponto em Ligações ou tire-o da lista.", "Link the point in Links or remove it from the list."]);
    /// `conserto.path_graph_value`
    pub const PATH_GRAPH_VALUE: Txt = Txt(["Use curva e espaço sem número negativo e velocidade maior que zero.", "Use corner and room values that are not negative, and a speed above zero."]);
    /// `conserto.sprite_frames`
    pub const SPRITE_FRAMES: Txt = Txt(["Corrija o primeiro e o último quadro da animação.", "Fix the first and last frame of the animation."]);
    /// `conserto.sprite_value`
    pub const SPRITE_VALUE: Txt = Txt(["Use colunas, linhas, largura e altura maiores que zero, e quadros por segundo sem número negativo.", "Use columns, rows, width and height above zero, and frames per second that are not negative."]);
    /// `conserto.style_color`
    pub const STYLE_COLOR: Txt = Txt(["Adicione a cor no tema ou corrija o nome.", "Add the color to the theme or fix the name."]);
    /// `conserto.style_file`
    pub const STYLE_FILE: Txt = Txt(["Corrija o arquivo na pasta styles.", "Fix the file in the styles folder."]);
    /// `conserto.unknown_material`
    pub const UNKNOWN_MATERIAL: Txt = Txt(["Escolha um material na galeria.", "Pick a material from the gallery."]);
    /// `conserto.unknown_style`
    pub const UNKNOWN_STYLE: Txt = Txt(["Escolha um estilo da pasta styles ou da biblioteca.", "Pick a style from the styles folder or the library."]);
    /// `conserto.wheel_value`
    pub const WHEEL_VALUE: Txt = Txt(["Use raio, largura e mola maiores que zero, e aderência e amortecimento sem número negativo.", "Use radius, width and spring above zero, and grip and damping that are not negative."]);
    /// `conserto.lightmap_no_uv`
    pub const LIGHTMAP_NO_UV: Txt = Txt(["Use caixa, plano ou esfera, ou exporte o modelo com o segundo UV.", "Use a box, plane or sphere, or export the model with a second UV."]);
    /// `conserto.prefab_broken`
    pub const PREFAB_BROKEN: Txt = Txt(["Conserte ou traga de volta o arquivo na pasta prefabs, ou apague a cópia.", "Fix or bring back the file in the prefabs folder, or delete the copy."]);
    /// `conserto.model_file_missing`
    pub const MODEL_FILE_MISSING: Txt = Txt(["Copie esse arquivo para junto do modelo, ou importe o modelo de novo para as texturas irem dentro do .glb.", "Copy that file next to the model, or import the model again so its textures go inside the .glb."]);
    /// `conserto.wrong_arity`
    pub const WRONG_ARITY: Txt = Txt(["Corrija a linha indicada.", "Fix the line shown."]);
    /// `conserto.unknown_function`
    pub const UNKNOWN_FUNCTION: Txt = Txt(["Corrija o nome da função.", "Fix the function name."]);
    /// `conserto.shader_error`
    pub const SHADER_ERROR: Txt = Txt(["Abra o shader e corrija a linha indicada.", "Open the shader and fix the line shown."]);
    /// `conserto.shader_param`
    pub const SHADER_PARAM: Txt = Txt(["Use um parâmetro que o shader tem, com o tipo certo.", "Use a parameter the shader has, with the right type."]);
    /// `conserto.shader_no_mesh`
    pub const SHADER_NO_MESH: Txt = Txt(["Adicione um Modelo 3D ou uma Forma 3D, ou tire o Shader do projeto.", "Add a 3D model or a 3D shape, or remove the project shader."]);
    /// `conserto.heightmap_missing`
    pub const HEIGHTMAP_MISSING: Txt = Txt(["Escolha uma imagem em tons de cinza no campo Relevo.", "Pick a grayscale image in the Height map field."]);
    /// `conserto.terrain_value`
    pub const TERRAIN_VALUE: Txt = Txt(["Use largura e profundidade maiores que zero.", "Use a width and depth greater than zero."]);
    /// `conserto.terrain_layers`
    pub const TERRAIN_LAYERS: Txt = Txt(["Deixe de 1 a 4 texturas.", "Keep 1 to 4 textures."]);
    /// `conserto.terrain_alone`
    pub const TERRAIN_ALONE: Txt = Txt(["Ponha o outro componente em um objeto separado.", "Move the other component to a separate object."]);
    /// `conserto.nav_no_ground`
    pub const NAV_NO_GROUND: Txt = Txt(["Ponha Colisão no chão, sem Corpo físico ou com ele Parado.", "Add Collision to the ground, with no Physics body or with it set to Static."]);
    /// `conserto.lod_without_model`
    pub const LOD_WITHOUT_MODEL: Txt = Txt(["Adicione um Modelo 3D ou remova as Versões leves.", "Add a 3D Model or remove Lighter versions."]);
    /// `conserto.unknown_animation`
    pub const UNKNOWN_ANIMATION: Txt = Txt(["Escolha uma animação da lista no Inspetor.", "Pick an animation from the list in the Inspector."]);
    /// `conserto.tilemap_value`
    pub const TILEMAP_VALUE: Txt = Txt(["Use Colunas, Linhas e Tamanho bloco maiores que zero.", "Use Columns, Rows and Tile size greater than zero."]);
    /// `conserto.tilemap_letter`
    pub const TILEMAP_LETTER: Txt = Txt(["Pinte só com os blocos da imagem, ou corrija Colunas e Linhas.", "Paint only with tiles from the image, or fix Columns and Rows."]);
    /// `conserto.tilemap_size`
    pub const TILEMAP_SIZE: Txt = Txt(["Divida o mapa em mais de um objeto.", "Split the map into more than one object."]);
    /// `conserto.tilemap_alone`
    pub const TILEMAP_ALONE: Txt = Txt(["Ponha o outro componente em um objeto separado.", "Put the other component on a separate object."]);
    /// `conserto.tilemap_collider`
    pub const TILEMAP_COLLIDER: Txt = Txt(["Remova a Colisão; Blocos sólidos diz o que bloqueia.", "Remove Collision; Solid tiles says what blocks."]);
    /// `conserto.net_value`
    pub const NET_VALUE: Txt = Txt(["Use Por segundo de 1 a 60, Espera de 0 a 1 e até 16 Campos com letras, números e _.", "Use Per second from 1 to 60, Delay from 0 to 1 and up to 16 Fields with letters, digits and _."]);
    /// `conserto.net_child`
    pub const NET_CHILD: Txt = Txt(["Coloque Multijogador no objeto da raiz da cena; os filhos vão junto.", "Put Multiplayer on the object at the scene root; its children go with it."]);
    /// `conserto.obstacle_collider`
    pub const OBSTACLE_COLLIDER: Txt = Txt(["Adicione uma Colisão: é a forma que os agentes contornam.", "Add a collider: it is the shape agents go around."]);
    /// `conserto.obstacle_value`
    pub const OBSTACLE_VALUE: Txt = Txt(["Use 0 segundo ou mais.", "Use 0 seconds or more."]);
    /// `conserto.nav_value`
    pub const NAV_VALUE: Txt = Txt(["Use Velocidade, Raio do corpo e Altura maiores que zero, e Rampa máxima de 0 a 89.", "Use Speed, Body radius and Height greater than zero, and Max slope from 0 to 89."]);
    /// `conserto.nav_child`
    pub const NAV_CHILD: Txt = Txt(["Tire o objeto de dentro do outro na Hierarquia.", "Take the object out of the other one in the Hierarchy."]);
    /// `conserto.nav_static`
    pub const NAV_STATIC: Txt = Txt(["Troque o Corpo físico para \"Movido por script\" ou \"Cai e colide\".", "Change the Physics body to \"Moved by script\" or \"Falls and collides\"."]);
    /// `conserto.translation_missing`
    pub const TRANSLATION_MISSING: Txt = Txt(["Abra Configurações do projeto › Idiomas, ou peça para a IA traduzir.", "Open Project settings › Languages, or ask the AI to translate."]);
    /// `conserto.translation_unknown_key`
    pub const TRANSLATION_UNKNOWN_KEY: Txt = Txt(["Confira o nome da chave ou crie o texto em `idiomas/`.", "Check the key name or create the text in `idiomas/`."]);
    /// `conserto.particles_heavy`
    pub const PARTICLES_HEAVY: Txt = Txt(["Diminua Por segundo ou Limite, ou use Qualidade baixa.", "Diminua Por segundo ou Limite, ou use Qualidade baixa."]);
    /// `conserto.rail_points`
    pub const RAIL_POINTS: Txt = Txt(["Adicione pelo menos 2 pontos ao trilho.", "Adicione pelo menos 2 pontos ao trilho."]);
    /// `conserto.rail_duration`
    pub const RAIL_DURATION: Txt = Txt(["Use os segundos do passeio na Duração, como 6.", "Use os segundos do passeio na Duração, como 6."]);
    /// `conserto.rig_without_camera`
    pub const RIG_WITHOUT_CAMERA: Txt = Txt(["Adicione uma Câmera ao mesmo objeto.", "Adicione uma Câmera ao mesmo objeto."]);
    /// `conserto.rig_bounds`
    pub const RIG_BOUNDS: Txt = Txt(["Troque os valores de Limite mínimo e Limite máximo.", "Troque os valores de Limite mínimo e Limite máximo."]);
    /// `conserto.virtual_camera_kind`
    pub const VIRTUAL_CAMERA_KIND: Txt = Txt(["Em Tipo, use chase, side, top, low, orbit, fixed, dolly, crane, mount ou free, e escolha em Aponta para o objeto que a câmera segue.", "In Type, use chase, side, top, low, orbit, fixed, dolly, crane, mount or free, and in Points at pick the object the camera follows."]);
    /// `conserto.lens_shift`
    pub const LENS_SHIFT: Txt = Txt(["Em Mover imagem, use valores entre -2 e 2: 0,3 sobe a imagem 15% da tela.", "In Lens shift, use values from -2 to 2: 0.3 moves the picture up 15% of the screen."]);
    /// `conserto.timeline_value`
    pub const TIMELINE_VALUE: Txt = Txt(["Ponha as marcas em ordem de tempo, com o valor do tipo certo, e sem trilha vazia ou repetida.", "Ponha as marcas em ordem de tempo, com o valor do tipo certo, e sem trilha vazia ou repetida."]);
    /// `conserto.visual_no_camera`
    pub const VISUAL_NO_CAMERA: Txt = Txt(["Mova o Visual para a Câmera.", "Mova o Visual para a Câmera."]);
    /// `conserto.visual_value`
    pub const VISUAL_VALUE: Txt = Txt(["Use de 0,25 a 1 em Escala de resolução, menos que ela em Menor escala automática, de 0 a 1 em Sombra nos cantos, em Borrão de movimento e em Exposição automática (com limite de até 8 e tempo de até 60 segundos), de 0 a 10 metros em Sombras de contato, e mais que 0 em Alcance nos cantos.", "Use 0.25 to 1 in Render scale, less than that in Lowest automatic scale, 0 to 1 in Ambient occlusion, in Motion blur and in Auto exposure (with a limit up to 8 and a time up to 60 seconds), 0 to 10 meters in Contact shadows, and more than 0 in Occlusion radius."]);
    /// `conserto.mesh_divisions`
    pub const MESH_DIVISIONS: Txt = Txt(["Use Divisões só no plano, de 1 a 256. Nas outras formas, apague o valor.", "Use Divisions only on the plane, from 1 to 256. On other shapes, clear the value."]);
    /// `conserto.animator_without_model`
    pub const ANIMATOR_WITHOUT_MODEL: Txt = Txt(["Ponha o Animador no objeto do personagem, junto do Modelo 3D.", "Put the Animator on the character's object, next to the 3D model."]);
    /// `conserto.animator_value`
    pub const ANIMATOR_VALUE: Txt = Txt(["Corrija a parte do Animador que a mensagem aponta.", "Fix the part of the Animator that the message points to."]);
    /// `conserto.animator_controller`
    pub const ANIMATOR_CONTROLLER: Txt = Txt(["Confira o caminho em Arquivo, ou corrija o arquivo na linha indicada.", "Check the path in File, or fix the file at the line shown."]);
    /// `conserto.animation_with_animator`
    pub const ANIMATION_WITH_ANIMATOR: Txt = Txt(["Tire a Animação do Modelo 3D. O Animador começa pelo Estado inicial da primeira camada.", "Remove the Animation from the 3D model. The Animator starts with the Starting state of the first layer."]);
    /// `conserto.unknown_blend_shape`
    pub const UNKNOWN_BLEND_SHAPE: Txt = Txt(["Use um nome da lista de Formas do Modelo 3D.", "Use a name from the Shapes list of the 3D model."]);
    /// `conserto.blend_shape_without_model`
    pub const BLEND_SHAPE_WITHOUT_MODEL: Txt = Txt(["Ponha a Linha do tempo no objeto do modelo.", "Put the Timeline on the model's object."]);
    /// `conserto.blend_shape_weight`
    pub const BLEND_SHAPE_WEIGHT: Txt = Txt(["Use um peso de 0 a 1.", "Use a weight from 0 to 1."]);
    /// `conserto.materials_no_model`
    pub const MATERIALS_NO_MODEL: Txt = Txt(["Mova os Materiais por parte para o objeto do modelo.", "Move the Materials by part to the model object."]);
    /// `conserto.material_tile_model`
    pub const MATERIAL_TILE_MODEL: Txt = Txt(["Tire o valor de Repetir a cada. Para repetir a imagem, mude os UVs no arquivo do modelo.", "Clear Repeat every. To repeat the image, change the UVs in the model's file."]);
    /// `conserto.unknown_animation_set`
    pub const UNKNOWN_ANIMATION_SET: Txt = Txt(["Escolha um conjunto da lista em Conjunto ativo.", "Pick a set from the Active set list."]);
    /// `conserto.ik_without_model`
    pub const IK_WITHOUT_MODEL: Txt = Txt(["Mova o IK para o objeto do personagem.", "Move the IK to the character object."]);
    /// `conserto.unknown_bone`
    pub const UNKNOWN_BONE: Txt = Txt(["Escreva o nome do osso como está no .glb.", "Type the bone name as it is in the .glb."]);
    /// `conserto.ik_weight`
    pub const IK_WEIGHT: Txt = Txt(["Use um peso de 0 a 1.", "Use a weight from 0 to 1."]);
    /// `conserto.shader_texture`
    pub const SHADER_TEXTURE: Txt = Txt(["Escolha uma imagem do projeto no parâmetro, ou ponha o arquivo em images/.", "Pick a project image in the parameter, or put the file in images/."]);
    /// `conserto.lightmap_old`
    pub const LIGHTMAP_OLD: Txt = Txt(["Clique em Calcular luz de novo.", "Click Calculate lighting again."]);
    /// `conserto.lightmap_no_grid`
    pub const LIGHTMAP_NO_GRID: Txt = Txt(["Clique em Calcular luz de novo. Se o aviso continuar, a cena é grande demais: aumente max_mb ou grid em lightmap, no forja.json.", "Click Calculate lighting again. If the warning stays, the scene is too big: raise max_mb or grid in lightmap, in forja.json."]);
    /// `conserto.spring_without_model`
    pub const SPRING_WITHOUT_MODEL: Txt = Txt(["Mova Ossos que balançam para o objeto do modelo.", "Move the spring bones to the object of the model."]);
    /// `conserto.spring_value`
    pub const SPRING_VALUE: Txt = Txt(["Use Firmeza e Amortecimento de 0 a 1, Ângulo máximo até 180 e raio maior que 0.", "Use Stiffness and Damping from 0 to 1, Max angle up to 180 and a radius above 0."]);
    /// `conserto.bone_attachment_without_model`
    pub const BONE_ATTACHMENT_WITHOUT_MODEL: Txt = Txt(["Coloque este objeto dentro do objeto que tem o modelo.", "Put this object inside the object that has the model."]);
    /// `conserto.reverb_value`
    pub const REVERB_VALUE: Txt = Txt(["Use raio e lados da área maiores que 0, borda de 0 ou mais, e tamanho do lugar, abafamento e volume do eco de 0 a 1.", "Use a radius and sides of the area above 0, a fade edge of 0 or more, and room size, damping and echo volume from 0 to 1."]);
    /// `conserto.doppler_without_far`
    pub const DOPPLER_WITHOUT_FAR: Txt = Txt(["Dê ao som uma distância em que ele some, como 40.", "Give the sound a distance where it fades out, like 40."]);
    /// `conserto.scatter_value`
    pub const SCATTER_VALUE: Txt = Txt(["Corrija o valor mostrado.", "Fix the value shown."]);
    /// `conserto.scatter_source`
    pub const SCATTER_SOURCE: Txt = Txt(["Ponha uma Forma 3D ou um Modelo 3D no mesmo objeto.", "Add a 3D Shape or a 3D Model to the same object."]);
    /// `conserto.scatter_lod`
    pub const SCATTER_LOD: Txt = Txt(["Remova Versões leves; a Distância de Espalhar cópias diz onde elas acabam.", "Remove Lighter versions; the Distance of Scatter copies says where they end."]);
    /// `conserto.scatter_collider`
    pub const SCATTER_COLLIDER: Txt = Txt(["Remova a Colisão, ou ponha o que barra em um objeto separado.", "Remove Collision, or put what blocks in an object of its own."]);
    /// `conserto.scatter_color`
    pub const SCATTER_COLOR: Txt = Txt(["No shader, multiplique a cor por s.color.rgb, ou apague Varia a cor.", "In the shader, multiply the color by s.color.rgb, or clear Vary color."]);
    /// `conserto.scatter_no_ground`
    pub const SCATTER_NO_GROUND: Txt = Txt(["Ponha Colisão no chão, confira a Etiqueta chão ou desligue Desce ao chão.", "Add Collision to the ground, check the Ground tag, or turn off Onto ground."]);
}

pub mod console {
    use super::Txt;
    /// `console.titulo`
    pub const TITULO: Txt = Txt(["Console", "Console"]);
    /// `console.limpar`
    pub const LIMPAR: Txt = Txt(["Limpar", "Clear"]);
    /// `console.filtro.tudo`
    pub const FILTRO_TUDO: Txt = Txt(["Tudo", "All"]);
    /// `console.filtro.avisos`
    pub const FILTRO_AVISOS: Txt = Txt(["Avisos", "Warnings"]);
    /// `console.filtro.erros`
    pub const FILTRO_ERROS: Txt = Txt(["Erros", "Errors"]);
    /// `console.vazio.titulo`
    pub const VAZIO_TITULO: Txt = Txt(["Nada por aqui ainda", "Nothing here yet"]);
    /// `console.vazio.texto`
    pub const VAZIO_TEXTO: Txt = Txt(["Mensagens do jogo, dos scripts e da IA aparecem aqui.", "Messages from the game, scripts and AI show up here."]);
    /// `console.origem_celular`
    pub const ORIGEM_CELULAR: Txt = Txt(["celular", "phone"]);
    /// `console.vibrou`
    pub const VIBROU: Txt = Txt(["Vibração {forca}", "Vibration {forca}"]);
    /// `console.musica`
    pub const MUSICA: Txt = Txt(["Música: {arquivo}", "Music: {arquivo}"]);
    /// `console.pacote_baixando`
    pub const PACOTE_BAIXANDO: Txt = Txt(["Pacote {nome}: baixando {p}%", "Pack {nome}: downloading {p}%"]);
    /// `console.pacote_pronto`
    pub const PACOTE_PRONTO: Txt = Txt(["Pacote {nome} pronto", "Pack {nome} ready"]);
    /// `console.pacote_falhou`
    pub const PACOTE_FALHOU: Txt = Txt(["Pacote {nome} não chegou: {motivo}", "Pack {nome} didn't arrive: {motivo}"]);
    /// `console.pacote_solto`
    pub const PACOTE_SOLTO: Txt = Txt(["Pacote {nome} solto da memória", "Pack {nome} released from memory"]);
    /// `console.idioma`
    pub const IDIOMA: Txt = Txt(["Idioma: {idioma}", "Language: {idioma}"]);
}

pub mod desempenho {
    use super::Txt;
    /// `desempenho.limite.draw_calls`
    pub const LIMITE_DRAW_CALLS: Txt = Txt(["Muitas chamadas de desenho para um celular: {n} (o limite é {max}). Junte objetos com o mesmo material.", "Too many draw calls for a phone: {n} (the limit is {max}). Group objects that share a material."]);
    /// `desempenho.limite.triangles`
    pub const LIMITE_TRIANGLES: Txt = Txt(["Triângulos demais para um celular: {n} (o limite é {max}). Use modelos mais simples perto da câmera ou esconda os que estão longe (LOD).", "Too many triangles for a phone: {n} (the limit is {max}). Use simpler models near the camera, or hide the ones far away (LOD)."]);
    /// `desempenho.limite.objects`
    pub const LIMITE_OBJECTS: Txt = Txt(["Objetos demais desenhados ao mesmo tempo: {n} (o limite é {max}). Esconda o que está longe ou junte cenário parado.", "Too many objects drawn at once: {n} (the limit is {max}). Hide what is far away or merge still scenery."]);
    /// `desempenho.limite.shadow_lights`
    pub const LIMITE_SHADOW_LIGHTS: Txt = Txt(["Mais de uma luz com sombra: {n} (o limite é {max}). Deixe a sombra só na luz principal.", "More than one light with shadows: {n} (the limit is {max}). Keep shadows only on the main light."]);
    /// `desempenho.limite.memory_mb`
    pub const LIMITE_MEMORY_MB: Txt = Txt(["Memória alta para um celular: {n} MB (o limite é {max} MB). Diminua imagens grandes e sons longos.", "High memory for a phone: {n} MB (the limit is {max} MB). Shrink big images and long sounds."]);
}

pub mod dialogo {
    use super::Txt;
    /// `dialogo.salvar_antes.titulo`
    pub const SALVAR_ANTES_TITULO: Txt = Txt(["Salvar as mudanças em {arquivo}?", "Save changes to {arquivo}?"]);
    /// `dialogo.salvar_antes.texto`
    pub const SALVAR_ANTES_TEXTO: Txt = Txt(["Se não salvar, as mudanças serão perdidas.", "If you don't save, the changes will be lost."]);
    /// `dialogo.desfazer_ate`
    pub const DESFAZER_ATE: Txt = Txt(["Desfazer esta mudança e as {n} que vieram depois?", "Undo this change and the {n} that came after?"]);
    /// `dialogo.restaurar_prefs`
    pub const RESTAURAR_PREFS: Txt = Txt(["Voltar todas as preferências ao padrão?", "Reset all preferences to default?"]);
}

pub mod erro {
    use super::Txt;
    /// `erro.pasta_sem_projeto`
    pub const PASTA_SEM_PROJETO: Txt = Txt(["Esta pasta não tem um jogo do Forja. Escolha a pasta que tem o arquivo forja.json.", "This folder has no Forja game. Choose the folder that has the forja.json file."]);
    /// `erro.projeto_ja_existe`
    pub const PROJETO_JA_EXISTE: Txt = Txt(["Já existe um jogo nesta pasta.", "There is already a game in this folder."]);
    /// `erro.nome_repetido`
    pub const NOME_REPETIDO: Txt = Txt(["Já existe um objeto chamado \"{nome}\". Escolha outro nome.", "There is already an object called \"{nome}\". Choose another name."]);
    /// `erro.nome_vazio`
    pub const NOME_VAZIO: Txt = Txt(["O nome não pode ficar vazio.", "The name can't be empty."]);
    /// `erro.nao_gravou`
    pub const NAO_GRAVOU: Txt = Txt(["Não deu para salvar {arquivo}. Confira se a pasta existe e se há espaço no disco.", "Couldn't save {arquivo}. Check that the folder exists and the disk has space."]);
    /// `erro.nao_leu`
    pub const NAO_LEU: Txt = Txt(["Não deu para abrir {arquivo}.", "Couldn't open {arquivo}."]);
    /// `erro.cena_com_erro_no_disco`
    pub const CENA_COM_ERRO_NO_DISCO: Txt = Txt(["A cena no disco tem um erro e não foi carregada. Peça para a IA corrigir ou desfaça a última mudança.", "The scene on disk has an error and wasn't loaded. Ask the AI to fix it or undo the last change."]);
    /// `erro.id_pacote_invalido`
    pub const ID_PACOTE_INVALIDO: Txt = Txt(["Use letras minúsculas, números e pontos, como com.estudio.jogo.", "Use lowercase letters, numbers and dots, like com.studio.game."]);
}

pub mod escultura {
    use super::Txt;
    /// `escultura.titulo`
    pub const TITULO: Txt = Txt(["Modelagem", "Modeling"]);
    /// `escultura.recolher`
    pub const RECOLHER: Txt = Txt(["Recolher", "Collapse"]);
    /// `escultura.puxar`
    pub const PUXAR: Txt = Txt(["Puxar", "Pull"]);
    /// `escultura.borda`
    pub const BORDA: Txt = Txt(["Borda por dentro", "Inner border"]);
    /// `escultura.arredondar`
    pub const ARREDONDAR: Txt = Txt(["Arredondar", "Round"]);
    /// `escultura.dica`
    pub const DICA: Txt = Txt(["Escolha uma ferramenta e arraste uma face do modelo.", "Pick a tool and drag a face of the model."]);
    /// `escultura.dica_puxar`
    pub const DICA_PUXAR: Txt = Txt(["Arraste uma face para fora ou para dentro. Shift anda mais rápido.", "Drag a face out or in. Shift moves in larger steps."]);
    /// `escultura.dica_borda`
    pub const DICA_BORDA: Txt = Txt(["Arraste para a direita para criar uma face menor por dentro.", "Drag to the right to make a smaller face inside."]);
    /// `escultura.dica_arredondar`
    pub const DICA_ARREDONDAR: Txt = Txt(["Arraste para a direita para arredondar as bordas da face. Perto de uma borda, arredonda só ela.", "Drag to the right to round the edges of the face. Close to an edge, it rounds only that one."]);
    /// `escultura.dica_copia`
    pub const DICA_COPIA: Txt = Txt(["Esta peça é uma cópia. Para mudar, abra o texto e mude a peça original.", "This piece is a copy. To change it, open the text and change the original piece."]);
    /// `escultura.quanto_puxa`
    pub const QUANTO_PUXA: Txt = Txt(["{n} m", "{n} m"]);
    /// `escultura.quanto_borda`
    pub const QUANTO_BORDA: Txt = Txt(["borda de {n} m", "border of {n} m"]);
    /// `escultura.quanto_arredonda`
    pub const QUANTO_ARREDONDA: Txt = Txt(["arredonda {n} m", "rounds {n} m"]);
    /// `escultura.sem_medidas`
    pub const SEM_MEDIDAS: Txt = Txt(["Este modelo não tem medidas para mudar. Abra o texto e dê um nome a um número, como width = 1.", "This model has no measures to change. Open the text and name a number, like width = 1."]);
    /// `escultura.erro`
    pub const ERRO: Txt = Txt(["Não deu para montar o modelo: {erro}", "The model could not be built: {erro}"]);
    /// `escultura.abrir_texto`
    pub const ABRIR_TEXTO: Txt = Txt(["Abrir o texto", "Open the text"]);
    /// `escultura.peso_um`
    pub const PESO_UM: Txt = Txt(["1 peça · {t} triângulos", "1 part · {t} triangles"]);
    /// `escultura.peso_varios`
    pub const PESO_VARIOS: Txt = Txt(["{p} peças · {t} triângulos", "{p} parts · {t} triangles"]);
}

pub mod estilo {
    use super::Txt;
    /// `estilo.nenhum`
    pub const NENHUM: Txt = Txt(["Sem estilo", "No style"]);
    /// `estilo.do_projeto`
    pub const DO_PROJETO: Txt = Txt(["Do projeto", "In this project"]);
    /// `estilo.da_biblioteca`
    pub const DA_BIBLIOTECA: Txt = Txt(["Da biblioteca", "From the library"]);
    /// `estilo.copiado`
    pub const COPIADO: Txt = Txt(["{nome} copiado para styles/", "{nome} copied to styles/"]);
}

pub mod grafo {
    use super::Txt;
    /// `grafo.aba`
    pub const ABA: Txt = Txt(["Shader · {nome}", "Shader · {nome}"]);
    /// `grafo.novo`
    pub const NOVO: Txt = Txt(["Novo grafo de shader", "New shader graph"]);
    /// `grafo.novo_dica`
    pub const NOVO_DICA: Txt = Txt(["Cria um shader de blocos em shaders/ e usa neste objeto.", "Creates a block shader in shaders/ and uses it on this object."]);
    /// `grafo.editar`
    pub const EDITAR: Txt = Txt(["Editar grafo", "Edit graph"]);
    /// `grafo.fechar`
    pub const FECHAR: Txt = Txt(["Fechar grafo", "Close graph"]);
    /// `grafo.parametros`
    pub const PARAMETROS: Txt = Txt(["Parâmetros", "Parameters"]);
    /// `grafo.blocos`
    pub const BLOCOS: Txt = Txt(["Blocos", "Blocks"]);
    /// `grafo.buscar`
    pub const BUSCAR: Txt = Txt(["Buscar bloco", "Search blocks"]);
    /// `grafo.adicionar`
    pub const ADICIONAR: Txt = Txt(["Adicionar bloco", "Add block"]);
    /// `grafo.adicionar_parametro`
    pub const ADICIONAR_PARAMETRO: Txt = Txt(["Adicionar parâmetro", "Add parameter"]);
    /// `grafo.sem_parametros`
    pub const SEM_PARAMETROS: Txt = Txt(["Nenhum parâmetro. Parâmetros viram campos no Inspetor do objeto.", "No parameters. Parameters become fields in the object's Inspector."]);
    /// `grafo.nada_encontrado`
    pub const NADA_ENCONTRADO: Txt = Txt(["Nenhum bloco com esse nome", "No block with that name"]);
    /// `grafo.vazio`
    pub const VAZIO: Txt = Txt(["Clique com o botão direito ou aperte Espaço para adicionar um bloco.", "Right click or press Space to add a block."]);
    /// `grafo.pronto`
    pub const PRONTO: Txt = Txt(["Pronto", "Ready"]);
    /// `grafo.ver_codigo`
    pub const VER_CODIGO: Txt = Txt(["Ver código", "View code"]);
    /// `grafo.enquadrar`
    pub const ENQUADRAR: Txt = Txt(["Enquadrar tudo (F)", "Frame all (F)"]);
    /// `grafo.expandir`
    pub const EXPANDIR: Txt = Txt(["Expandir (⇧Espaço)", "Expand (⇧Space)"]);
    /// `grafo.recolher`
    pub const RECOLHER: Txt = Txt(["Recolher (⇧Espaço)", "Collapse (⇧Space)"]);
    /// `grafo.arquivo_gerado`
    pub const ARQUIVO_GERADO: Txt = Txt(["Este arquivo é feito pelo grafo {nome}. Mudanças à mão se perdem na próxima vez.", "This file is made by the graph {nome}. Hand changes are lost the next time."]);
    /// `grafo.abrir_grafo`
    pub const ABRIR_GRAFO: Txt = Txt(["Abrir grafo", "Open graph"]);
    /// `grafo.tipo_nao_encaixa`
    pub const TIPO_NAO_ENCAIXA: Txt = Txt(["{de} não entra em {para}. Use Separar.", "{de} doesn't fit into {para}. Use Split."]);
    /// `grafo.uma_saida`
    pub const UMA_SAIDA: Txt = Txt(["O grafo sempre tem uma saída", "The graph always has one output"]);
    /// `grafo.ligue_transparente`
    pub const LIGUE_TRANSPARENTE: Txt = Txt(["Ligue Transparente", "Turn on Transparent"]);
    /// `grafo.nao_abriu`
    pub const NAO_ABRIU: Txt = Txt(["Não deu para abrir o grafo {arquivo}: {erro}", "Couldn't open the graph {arquivo}: {erro}"]);
    /// `grafo.nome`
    pub const NOME: Txt = Txt(["Nome", "Name"]);
    /// `grafo.padrao`
    pub const PADRAO: Txt = Txt(["Padrão", "Default"]);
    /// `grafo.minimo`
    pub const MINIMO: Txt = Txt(["Mín", "Min"]);
    /// `grafo.maximo`
    pub const MAXIMO: Txt = Txt(["Máx", "Max"]);
    /// `grafo.textura.leitura`
    pub const TEXTURA_LEITURA: Txt = Txt(["Leitura", "Read as"]);
    /// `grafo.textura.cor`
    pub const TEXTURA_COR: Txt = Txt(["Cor", "Color"]);
    /// `grafo.textura.dado`
    pub const TEXTURA_DADO: Txt = Txt(["Dado", "Data"]);
    /// `grafo.textura.dado.dica`
    pub const TEXTURA_DADO_DICA: Txt = Txt(["Dado: mapas de normal e máscaras, não aparece como cor", "Data: normal maps and masks, not shown as color"]);
    /// `grafo.tipo.numero`
    pub const TIPO_NUMERO: Txt = Txt(["Número", "Number"]);
    /// `grafo.tipo.vec2`
    pub const TIPO_VEC2: Txt = Txt(["Vetor 2", "Vector 2"]);
    /// `grafo.tipo.vec3`
    pub const TIPO_VEC3: Txt = Txt(["Vetor 3", "Vector 3"]);
    /// `grafo.tipo.cor`
    pub const TIPO_COR: Txt = Txt(["Cor", "Color"]);
    /// `grafo.tipo.textura`
    pub const TIPO_TEXTURA: Txt = Txt(["Textura", "Texture"]);
    /// `grafo.grupo.input`
    pub const GRUPO_INPUT: Txt = Txt(["Entrada", "Input"]);
    /// `grafo.grupo.parameter`
    pub const GRUPO_PARAMETER: Txt = Txt(["Parâmetro", "Parameter"]);
    /// `grafo.grupo.constant`
    pub const GRUPO_CONSTANT: Txt = Txt(["Constante", "Constant"]);
    /// `grafo.grupo.math`
    pub const GRUPO_MATH: Txt = Txt(["Matemática", "Math"]);
    /// `grafo.grupo.noise`
    pub const GRUPO_NOISE: Txt = Txt(["Ruído", "Noise"]);
    /// `grafo.grupo.surface`
    pub const GRUPO_SURFACE: Txt = Txt(["Superfície", "Surface"]);
    /// `grafo.grupo.uv`
    pub const GRUPO_UV: Txt = Txt(["UV", "UV"]);
    /// `grafo.grupo.output`
    pub const GRUPO_OUTPUT: Txt = Txt(["Saída", "Output"]);
    /// `grafo.bloco.uv`
    pub const BLOCO_UV: Txt = Txt(["UV", "UV"]);
    /// `grafo.bloco.position`
    pub const BLOCO_POSITION: Txt = Txt(["Posição", "Position"]);
    /// `grafo.bloco.normal`
    pub const BLOCO_NORMAL: Txt = Txt(["Normal", "Normal"]);
    /// `grafo.bloco.view`
    pub const BLOCO_VIEW: Txt = Txt(["Direção da câmera", "Camera direction"]);
    /// `grafo.bloco.camera`
    pub const BLOCO_CAMERA: Txt = Txt(["Posição da câmera", "Camera position"]);
    /// `grafo.bloco.time`
    pub const BLOCO_TIME: Txt = Txt(["Tempo", "Time"]);
    /// `grafo.bloco.screen`
    pub const BLOCO_SCREEN: Txt = Txt(["Posição na tela", "Screen position"]);
    /// `grafo.bloco.sun`
    pub const BLOCO_SUN: Txt = Txt(["Sol", "Sun"]);
    /// `grafo.bloco.ambient`
    pub const BLOCO_AMBIENT: Txt = Txt(["Ambiente", "Ambient"]);
    /// `grafo.bloco.vertex_color`
    pub const BLOCO_VERTEX_COLOR: Txt = Txt(["Cor dos pontos", "Vertex color"]);
    /// `grafo.bloco.local`
    pub const BLOCO_LOCAL: Txt = Txt(["Posição no objeto", "Position in object"]);
    /// `grafo.bloco.origin`
    pub const BLOCO_ORIGIN: Txt = Txt(["Lugar do objeto", "Object place"]);
    /// `grafo.bloco.wind`
    pub const BLOCO_WIND: Txt = Txt(["Vento", "Wind"]);
    /// `grafo.bloco.param_float`
    pub const BLOCO_PARAM_FLOAT: Txt = Txt(["Número", "Number"]);
    /// `grafo.bloco.param_color`
    pub const BLOCO_PARAM_COLOR: Txt = Txt(["Cor", "Color"]);
    /// `grafo.bloco.param_vec2`
    pub const BLOCO_PARAM_VEC2: Txt = Txt(["Vetor 2", "Vector 2"]);
    /// `grafo.bloco.param_vec3`
    pub const BLOCO_PARAM_VEC3: Txt = Txt(["Vetor 3", "Vector 3"]);
    /// `grafo.bloco.param_vec4`
    pub const BLOCO_PARAM_VEC4: Txt = Txt(["Vetor 4", "Vector 4"]);
    /// `grafo.bloco.texture`
    pub const BLOCO_TEXTURE: Txt = Txt(["Textura", "Texture"]);
    /// `grafo.bloco.float`
    pub const BLOCO_FLOAT: Txt = Txt(["Número fixo", "Constant number"]);
    /// `grafo.bloco.vec2`
    pub const BLOCO_VEC2: Txt = Txt(["Vetor 2 fixo", "Constant vector 2"]);
    /// `grafo.bloco.vec3`
    pub const BLOCO_VEC3: Txt = Txt(["Vetor 3 fixo", "Constant vector 3"]);
    /// `grafo.bloco.color`
    pub const BLOCO_COLOR: Txt = Txt(["Cor fixa", "Constant color"]);
    /// `grafo.bloco.add`
    pub const BLOCO_ADD: Txt = Txt(["Somar", "Add"]);
    /// `grafo.bloco.subtract`
    pub const BLOCO_SUBTRACT: Txt = Txt(["Subtrair", "Subtract"]);
    /// `grafo.bloco.multiply`
    pub const BLOCO_MULTIPLY: Txt = Txt(["Multiplicar", "Multiply"]);
    /// `grafo.bloco.divide`
    pub const BLOCO_DIVIDE: Txt = Txt(["Dividir", "Divide"]);
    /// `grafo.bloco.power`
    pub const BLOCO_POWER: Txt = Txt(["Potência", "Power"]);
    /// `grafo.bloco.min`
    pub const BLOCO_MIN: Txt = Txt(["Mínimo", "Minimum"]);
    /// `grafo.bloco.max`
    pub const BLOCO_MAX: Txt = Txt(["Máximo", "Maximum"]);
    /// `grafo.bloco.mix`
    pub const BLOCO_MIX: Txt = Txt(["Misturar", "Mix"]);
    /// `grafo.bloco.clamp`
    pub const BLOCO_CLAMP: Txt = Txt(["Limitar", "Clamp"]);
    /// `grafo.bloco.saturate`
    pub const BLOCO_SATURATE: Txt = Txt(["Limitar 0 a 1", "Clamp 0 to 1"]);
    /// `grafo.bloco.one_minus`
    pub const BLOCO_ONE_MINUS: Txt = Txt(["1 − x", "1 − x"]);
    /// `grafo.bloco.negate`
    pub const BLOCO_NEGATE: Txt = Txt(["Inverter sinal", "Negate"]);
    /// `grafo.bloco.abs`
    pub const BLOCO_ABS: Txt = Txt(["Valor absoluto", "Absolute"]);
    /// `grafo.bloco.fract`
    pub const BLOCO_FRACT: Txt = Txt(["Fração", "Fraction"]);
    /// `grafo.bloco.floor`
    pub const BLOCO_FLOOR: Txt = Txt(["Piso", "Floor"]);
    /// `grafo.bloco.sqrt`
    pub const BLOCO_SQRT: Txt = Txt(["Raiz quadrada", "Square root"]);
    /// `grafo.bloco.sin`
    pub const BLOCO_SIN: Txt = Txt(["Seno", "Sine"]);
    /// `grafo.bloco.cos`
    pub const BLOCO_COS: Txt = Txt(["Cosseno", "Cosine"]);
    /// `grafo.bloco.smoothstep`
    pub const BLOCO_SMOOTHSTEP: Txt = Txt(["Suavizar", "Smooth step"]);
    /// `grafo.bloco.step`
    pub const BLOCO_STEP: Txt = Txt(["Degrau", "Step"]);
    /// `grafo.bloco.remap`
    pub const BLOCO_REMAP: Txt = Txt(["Remapear", "Remap"]);
    /// `grafo.bloco.dot`
    pub const BLOCO_DOT: Txt = Txt(["Produto escalar", "Dot product"]);
    /// `grafo.bloco.length`
    pub const BLOCO_LENGTH: Txt = Txt(["Comprimento", "Length"]);
    /// `grafo.bloco.distance`
    pub const BLOCO_DISTANCE: Txt = Txt(["Distância", "Distance"]);
    /// `grafo.bloco.normalize`
    pub const BLOCO_NORMALIZE: Txt = Txt(["Normalizar", "Normalize"]);
    /// `grafo.bloco.split`
    pub const BLOCO_SPLIT: Txt = Txt(["Separar", "Split"]);
    /// `grafo.bloco.combine`
    pub const BLOCO_COMBINE: Txt = Txt(["Juntar", "Combine"]);
    /// `grafo.bloco.noise`
    pub const BLOCO_NOISE: Txt = Txt(["Ruído", "Noise"]);
    /// `grafo.bloco.random`
    pub const BLOCO_RANDOM: Txt = Txt(["Aleatório", "Random"]);
    /// `grafo.bloco.sample_texture`
    pub const BLOCO_SAMPLE_TEXTURE: Txt = Txt(["Ler textura", "Sample texture"]);
    /// `grafo.bloco.fresnel`
    pub const BLOCO_FRESNEL: Txt = Txt(["Fresnel (borda)", "Fresnel (edge)"]);
    /// `grafo.bloco.tiling_offset`
    pub const BLOCO_TILING_OFFSET: Txt = Txt(["Repetir e deslocar", "Tile and offset"]);
    /// `grafo.bloco.panner`
    pub const BLOCO_PANNER: Txt = Txt(["Rolar com o tempo", "Scroll over time"]);
    /// `grafo.bloco.rotate_uv`
    pub const BLOCO_ROTATE_UV: Txt = Txt(["Girar UV", "Rotate UV"]);
    /// `grafo.bloco.output`
    pub const BLOCO_OUTPUT: Txt = Txt(["Saída", "Output"]);
    /// `grafo.saida.base`
    pub const SAIDA_BASE: Txt = Txt(["Cor base", "Base color"]);
    /// `grafo.saida.emission`
    pub const SAIDA_EMISSION: Txt = Txt(["Brilho emitido", "Emission"]);
    /// `grafo.saida.metal`
    pub const SAIDA_METAL: Txt = Txt(["Metal", "Metal"]);
    /// `grafo.saida.smooth`
    pub const SAIDA_SMOOTH: Txt = Txt(["Lisura", "Smoothness"]);
    /// `grafo.saida.alpha`
    pub const SAIDA_ALPHA: Txt = Txt(["Transparência", "Transparency"]);
    /// `grafo.saida.normal`
    pub const SAIDA_NORMAL: Txt = Txt(["Normal", "Normal"]);
    /// `grafo.saida.displace`
    pub const SAIDA_DISPLACE: Txt = Txt(["Mover pontos", "Move points"]);
    /// `grafo.novo_vazio`
    pub const NOVO_VAZIO: Txt = Txt(["Vazio", "Empty"]);
    /// `grafo.exemplo.water_foam`
    pub const EXEMPLO_WATER_FOAM: Txt = Txt(["Água com espuma", "Water with foam"]);
    /// `grafo.exemplo.dissolve`
    pub const EXEMPLO_DISSOLVE: Txt = Txt(["Dissolver", "Dissolve"]);
    /// `grafo.exemplo.edge_light`
    pub const EXEMPLO_EDGE_LIGHT: Txt = Txt(["Luz de borda", "Edge light"]);
    /// `grafo.exemplo.scrolling_image`
    pub const EXEMPLO_SCROLLING_IMAGE: Txt = Txt(["Imagem rolando", "Scrolling image"]);
    /// `grafo.exemplo.flag`
    pub const EXEMPLO_FLAG: Txt = Txt(["Bandeira", "Flag"]);
    /// `grafo.erro.bad_name`
    pub const ERRO_BAD_NAME: Txt = Txt(["O nome de parâmetro '{name}' não vale: use letras, números e _", "Parameter name '{name}' is not valid: use letters, numbers and _"]);
    /// `grafo.erro.bad_color`
    pub const ERRO_BAD_COLOR: Txt = Txt(["A cor '{color}' não vale: use #rrggbb", "Color '{color}' is not valid: use #rrggbb"]);
    /// `grafo.erro.image_spaces`
    pub const ERRO_IMAGE_SPACES: Txt = Txt(["O caminho da imagem não pode ter espaços", "The image path cannot have spaces"]);
    /// `grafo.erro.repeated_id`
    pub const ERRO_REPEATED_ID: Txt = Txt(["Número de bloco repetido: {id}", "Repeated block number: {id}"]);
    /// `grafo.erro.unknown_kind`
    pub const ERRO_UNKNOWN_KIND: Txt = Txt(["O tipo de bloco '{kind}' não existe", "Block type '{kind}' doesn't exist"]);
    /// `grafo.erro.no_output`
    pub const ERRO_NO_OUTPUT: Txt = Txt(["O grafo não tem saída. Adicione o bloco Saída.", "The graph has no output. Add the Output block."]);
    /// `grafo.erro.two_outputs`
    pub const ERRO_TWO_OUTPUTS: Txt = Txt(["O grafo tem mais de uma saída. Deixe só uma.", "The graph has more than one output. Keep one."]);
    /// `grafo.erro.missing_block`
    pub const ERRO_MISSING_BLOCK: Txt = Txt(["Um fio aponta para um bloco que não existe", "A wire points to a block that doesn't exist"]);
    /// `grafo.erro.no_output_pin`
    pub const ERRO_NO_OUTPUT_PIN: Txt = Txt(["O bloco '{kind}' não tem a saída '{pin}'", "Block '{kind}' has no output '{pin}'"]);
    /// `grafo.erro.no_input_pin`
    pub const ERRO_NO_INPUT_PIN: Txt = Txt(["O bloco '{kind}' não tem a entrada '{pin}'", "Block '{kind}' has no input '{pin}'"]);
    /// `grafo.erro.texture_only`
    pub const ERRO_TEXTURE_ONLY: Txt = Txt(["Entrada '{pin}': textura só liga em Ler textura", "Input '{pin}': a texture only goes into Sample texture"]);
    /// `grafo.erro.two_wires`
    pub const ERRO_TWO_WIRES: Txt = Txt(["A entrada '{pin}' tem mais de um fio", "Input '{pin}' has more than one wire"]);
    /// `grafo.erro.repeated_name`
    pub const ERRO_REPEATED_NAME: Txt = Txt(["O nome de parâmetro '{name}' está repetido", "Parameter name '{name}' is repeated"]);
    /// `grafo.erro.too_many_params`
    pub const ERRO_TOO_MANY_PARAMS: Txt = Txt(["Mais de {n} parâmetros. Junte alguns num vetor.", "More than {n} parameters. Combine some into a vector."]);
    /// `grafo.erro.too_many_textures`
    pub const ERRO_TOO_MANY_TEXTURES: Txt = Txt(["Mais de {n} texturas no mesmo shader", "More than {n} textures in the same shader"]);
    /// `grafo.erro.loop`
    pub const ERRO_LOOP: Txt = Txt(["Os fios formam um laço: um bloco não pode ler o próprio resultado", "The wires make a loop: a block cannot read its own result"]);
    /// `grafo.erro.no_value`
    pub const ERRO_NO_VALUE: Txt = Txt(["A saída '{pin}' não tem valor", "Output '{pin}' has no value"]);
    /// `grafo.erro.only_pixel`
    pub const ERRO_ONLY_PIXEL: Txt = Txt(["Este bloco não funciona em Mover pontos: ele só existe para as cores", "This block does not work in Move points: it only exists for the colors"]);
    /// `grafo.erro.only_point`
    pub const ERRO_ONLY_POINT: Txt = Txt(["Este bloco só funciona em Mover pontos", "This block only works in Move points"]);
    /// `grafo.erro.compile`
    pub const ERRO_COMPILE: Txt = Txt(["O shader não compilou: {msg}", "The shader didn't compile: {msg}"]);
    /// `grafo.erro.file`
    pub const ERRO_FILE: Txt = Txt(["Não deu para gravar o arquivo: {msg}", "Couldn't save the file: {msg}"]);
    /// `grafo.opcao.unlit`
    pub const OPCAO_UNLIT: Txt = Txt(["Sem luz", "Unlit"]);
    /// `grafo.opcao.blend`
    pub const OPCAO_BLEND: Txt = Txt(["Transparente", "Transparent"]);
    /// `grafo.opcao.cutout`
    pub const OPCAO_CUTOUT: Txt = Txt(["Recortar", "Cutout"]);
    /// `grafo.opcao.double_sided`
    pub const OPCAO_DOUBLE_SIDED: Txt = Txt(["Dois lados", "Two sides"]);
    /// `grafo.opcao.no_shadow`
    pub const OPCAO_NO_SHADOW: Txt = Txt(["Sem sombra", "No shadow"]);
    /// `grafo.opcao.reach`
    pub const OPCAO_REACH: Txt = Txt(["Alcance", "Reach"]);
    /// `grafo.opcao.reach_dica`
    pub const OPCAO_REACH_DICA: Txt = Txt(["Até onde um ponto pode ir. Passando disso, o objeto pode sumir perto da borda da tela.", "How far a point can go. Past it, the object can disappear near the edge of the screen."]);
    /// `grafo.pino.seconds`
    pub const PINO_SECONDS: Txt = Txt(["segundos", "seconds"]);
    /// `grafo.pino.direction`
    pub const PINO_DIRECTION: Txt = Txt(["direção", "direction"]);
    /// `grafo.pino.color`
    pub const PINO_COLOR: Txt = Txt(["cor", "color"]);
    /// `grafo.pino.texture`
    pub const PINO_TEXTURE: Txt = Txt(["textura", "texture"]);
    /// `grafo.pino.scale`
    pub const PINO_SCALE: Txt = Txt(["escala", "scale"]);
    /// `grafo.pino.power`
    pub const PINO_POWER: Txt = Txt(["potência", "power"]);
    /// `grafo.pino.tiling`
    pub const PINO_TILING: Txt = Txt(["repetir", "tiling"]);
    /// `grafo.pino.offset`
    pub const PINO_OFFSET: Txt = Txt(["deslocar", "offset"]);
    /// `grafo.pino.speed`
    pub const PINO_SPEED: Txt = Txt(["velocidade", "speed"]);
    /// `grafo.pino.center`
    pub const PINO_CENTER: Txt = Txt(["centro", "center"]);
    /// `grafo.pino.degrees`
    pub const PINO_DEGREES: Txt = Txt(["graus", "degrees"]);
    /// `grafo.pino.edge`
    pub const PINO_EDGE: Txt = Txt(["limite", "edge"]);
    /// `grafo.pino.lo`
    pub const PINO_LO: Txt = Txt(["mín", "min"]);
    /// `grafo.pino.hi`
    pub const PINO_HI: Txt = Txt(["máx", "max"]);
    /// `grafo.pino.in_min`
    pub const PINO_IN_MIN: Txt = Txt(["de mín", "from min"]);
    /// `grafo.pino.in_max`
    pub const PINO_IN_MAX: Txt = Txt(["de máx", "from max"]);
    /// `grafo.pino.out_min`
    pub const PINO_OUT_MIN: Txt = Txt(["para mín", "to min"]);
    /// `grafo.pino.out_max`
    pub const PINO_OUT_MAX: Txt = Txt(["para máx", "to max"]);
    /// `grafo.pino.out`
    pub const PINO_OUT: Txt = Txt(["saída", "out"]);
    /// `grafo.pino.normal`
    pub const PINO_NORMAL: Txt = Txt(["normal", "normal"]);
}

pub mod hier {
    use super::Txt;
    /// `hier.titulo`
    pub const TITULO: Txt = Txt(["Hierarquia", "Hierarchy"]);
    /// `hier.secao.objetos`
    pub const SECAO_OBJETOS: Txt = Txt(["Objetos", "Objects"]);
    /// `hier.add.dica`
    pub const ADD_DICA: Txt = Txt(["Adicionar objeto", "Add object"]);
    /// `hier.buscar`
    pub const BUSCAR: Txt = Txt(["Buscar objeto", "Search object"]);
    /// `hier.sem_resultado`
    pub const SEM_RESULTADO: Txt = Txt(["Nenhum objeto com \"{busca}\"", "No object with \"{busca}\""]);
    /// `hier.molde`
    pub const MOLDE: Txt = Txt(["molde", "template"]);
    /// `hier.menu.duplicar`
    pub const MENU_DUPLICAR: Txt = Txt(["Duplicar", "Duplicate"]);
    /// `hier.menu.renomear`
    pub const MENU_RENOMEAR: Txt = Txt(["Renomear", "Rename"]);
    /// `hier.menu.excluir`
    pub const MENU_EXCLUIR: Txt = Txt(["Excluir", "Delete"]);
    /// `hier.menu.virar_molde`
    pub const MENU_VIRAR_MOLDE: Txt = Txt(["Transformar em molde", "Turn into template"]);
    /// `hier.menu.desfazer_molde`
    pub const MENU_DESFAZER_MOLDE: Txt = Txt(["Usar como objeto normal", "Use as a normal object"]);
    /// `hier.menu.ocultar`
    pub const MENU_OCULTAR: Txt = Txt(["Ocultar no editor", "Hide in editor"]);
    /// `hier.menu.copiar_nome`
    pub const MENU_COPIAR_NOME: Txt = Txt(["Copiar nome", "Copy name"]);
    /// `hier.menu.adicionar_filho`
    pub const MENU_ADICIONAR_FILHO: Txt = Txt(["Adicionar dentro", "Add inside"]);
    /// `hier.soltar_raiz`
    pub const SOLTAR_RAIZ: Txt = Txt(["Solte aqui para tirar do grupo", "Drop here to take it out of the group"]);
    /// `hier.scripts`
    pub const SCRIPTS: Txt = Txt(["Scripts", "Scripts"]);
    /// `hier.menu.criar_molde`
    pub const MENU_CRIAR_MOLDE: Txt = Txt(["Criar molde", "Create template"]);
    /// `hier.menu.abrir_molde`
    pub const MENU_ABRIR_MOLDE: Txt = Txt(["Abrir molde", "Open template"]);
    /// `hier.menu.desligar_molde`
    pub const MENU_DESLIGAR_MOLDE: Txt = Txt(["Desligar do molde", "Unlink from template"]);
    /// `hier.so_nesta_copia`
    pub const SO_NESTA_COPIA: Txt = Txt(["Só nesta cópia", "Only in this copy"]);
    /// `hier.molde_sumiu`
    pub const MOLDE_SUMIU: Txt = Txt(["O arquivo do molde sumiu. Esta cópia continua como está.", "The template file is gone. This copy stays as it is."]);
    /// `hier.secao_molde`
    pub const SECAO_MOLDE: Txt = Txt(["Molde", "Template"]);
}

pub mod ia {
    use super::Txt;
    /// `ia.titulo`
    pub const TITULO: Txt = Txt(["IA", "IA"]);
    /// `ia.conectar.titulo`
    pub const CONECTAR_TITULO: Txt = Txt(["Conecte sua IA", "Conecte sua IA"]);
    /// `ia.conectar.texto`
    pub const CONECTAR_TEXTO: Txt = Txt(["Copie o comando, cole no terminal e depois peça o que quiser. O que a IA mudar aparece aqui na hora, e ⌘Z desfaz.", "Copie o comando, cole no terminal e depois peça o que quiser. O que a IA mudar aparece aqui na hora, e ⌘Z desfaz."]);
    /// `ia.conectar.passo1`
    pub const CONECTAR_PASSO1: Txt = Txt(["1. Escolha a sua IA", "1. Escolha a sua IA"]);
    /// `ia.conectar.passo2`
    pub const CONECTAR_PASSO2: Txt = Txt(["2. Copie o comando", "2. Copie o comando"]);
    /// `ia.conectar.passo3`
    pub const CONECTAR_PASSO3: Txt = Txt(["3. Cole no terminal e aperte Enter", "3. Cole no terminal e aperte Enter"]);
    /// `ia.conectar.passo4`
    pub const CONECTAR_PASSO4: Txt = Txt(["4. Peça algo para a IA. Este painel muda sozinho quando ela se conectar.", "4. Peça algo para a IA. Este painel muda sozinho quando ela se conectar."]);
    /// `ia.claude_code`
    pub const CLAUDE_CODE: Txt = Txt(["Claude Code", "Claude Code"]);
    /// `ia.codex`
    pub const CODEX: Txt = Txt(["Codex", "Codex"]);
    /// `ia.copiar_comando`
    pub const COPIAR_COMANDO: Txt = Txt(["Copiar comando", "Copiar comando"]);
    /// `ia.aguardando`
    pub const AGUARDANDO: Txt = Txt(["Esperando a primeira mensagem da IA…", "Esperando a primeira mensagem da IA…"]);
    /// `ia.conectada`
    pub const CONECTADA: Txt = Txt(["Conectada. Última atividade {quando}.", "Conectada. Última atividade {quando}."]);
    /// `ia.linha_do_tempo`
    pub const LINHA_DO_TEMPO: Txt = Txt(["O que a IA mudou", "O que a IA mudou"]);
    /// `ia.linha_do_tempo.vazia`
    pub const LINHA_DO_TEMPO_VAZIA: Txt = Txt(["Nada ainda. Peça algo para a IA e acompanhe aqui.", "Nada ainda. Peça algo para a IA e acompanhe aqui."]);
    /// `ia.mudanca.criou`
    pub const MUDANCA_CRIOU: Txt = Txt(["criou {nomes}", "criou {nomes}"]);
    /// `ia.mudanca.mudou`
    pub const MUDANCA_MUDOU: Txt = Txt(["mudou {nomes}", "mudou {nomes}"]);
    /// `ia.mudanca.removeu_um`
    pub const MUDANCA_REMOVEU_UM: Txt = Txt(["removeu 1 objeto", "removeu 1 objeto"]);
    /// `ia.mudanca.removeu_varios`
    pub const MUDANCA_REMOVEU_VARIOS: Txt = Txt(["removeu {n} objetos", "removeu {n} objetos"]);
    /// `ia.mudanca.e_mais`
    pub const MUDANCA_E_MAIS: Txt = Txt(["{lista} e mais {n}", "{lista} e mais {n}"]);
    /// `ia.mudanca.configuracoes`
    pub const MUDANCA_CONFIGURACOES: Txt = Txt(["mudou as configurações da cena", "mudou as configurações da cena"]);
    /// `ia.mudanca.arquivo_criado`
    pub const MUDANCA_ARQUIVO_CRIADO: Txt = Txt(["criou {arquivo}", "criou {arquivo}"]);
    /// `ia.mudanca.arquivo_mudou`
    pub const MUDANCA_ARQUIVO_MUDOU: Txt = Txt(["mudou {arquivo}", "mudou {arquivo}"]);
    /// `ia.ver`
    pub const VER: Txt = Txt(["Ver", "Ver"]);
    /// `ia.desfazer`
    pub const DESFAZER: Txt = Txt(["Desfazer", "Desfazer"]);
    /// `ia.desfazer.pergunta_um`
    pub const DESFAZER_PERGUNTA_UM: Txt = Txt(["Desfazer esta mudança e a que veio depois?", "Desfazer esta mudança e a que veio depois?"]);
    /// `ia.desfazer.pergunta_varios`
    pub const DESFAZER_PERGUNTA_VARIOS: Txt = Txt(["Desfazer esta mudança e as {n} que vieram depois?", "Desfazer esta mudança e as {n} que vieram depois?"]);
    /// `ia.desfazer.feito_um`
    pub const DESFAZER_FEITO_UM: Txt = Txt(["Mudança da IA desfeita", "Mudança da IA desfeita"]);
    /// `ia.desfazer.feito_varios`
    pub const DESFAZER_FEITO_VARIOS: Txt = Txt(["{n} mudanças da IA desfeitas", "{n} mudanças da IA desfeitas"]);
    /// `ia.desfazer.parcial_um`
    pub const DESFAZER_PARCIAL_UM: Txt = Txt(["1 mudança desfeita. O resto parou porque {erro}", "1 mudança desfeita. O resto parou porque {erro}"]);
    /// `ia.desfazer.parcial_varios`
    pub const DESFAZER_PARCIAL_VARIOS: Txt = Txt(["{n} mudanças desfeitas. O resto parou porque {erro}", "{n} mudanças desfeitas. O resto parou porque {erro}"]);
    /// `ia.desfazer.falhou`
    pub const DESFAZER_FALHOU: Txt = Txt(["Não deu para desfazer: {erro}", "Não deu para desfazer: {erro}"]);
    /// `ia.sugestoes.titulo`
    pub const SUGESTOES_TITULO: Txt = Txt(["Ideias para pedir", "Ideias para pedir"]);
    /// `ia.sugestoes.1`
    pub const SUGESTOES_1: Txt = Txt(["Crie uma fase com 10 moedas e um personagem que pula.", "Crie uma fase com 10 moedas e um personagem que pula."]);
    /// `ia.sugestoes.2`
    pub const SUGESTOES_2: Txt = Txt(["Adicione um placar no topo e uma tela de vitória.", "Adicione um placar no topo e uma tela de vitória."]);
    /// `ia.sugestoes.3`
    pub const SUGESTOES_3: Txt = Txt(["Deixe o jogo mais bonito: cores, luz e partículas ao pegar moeda.", "Deixe o jogo mais bonito: cores, luz e partículas ao pegar moeda."]);
    /// `ia.sugestoes.4`
    pub const SUGESTOES_4: Txt = Txt(["Jogue a fase com um bot e me diga se dá para vencer.", "Jogue a fase com um bot e me diga se dá para vencer."]);
    /// `ia.pedir_para_ia`
    pub const PEDIR_PARA_IA: Txt = Txt(["Pedir para a IA", "Pedir para a IA"]);
}

pub mod idiomas {
    use super::Txt;
    /// `idiomas.titulo`
    pub const TITULO: Txt = Txt(["Idiomas", "Languages"]);
    /// `idiomas.adicionar`
    pub const ADICIONAR: Txt = Txt(["Adicionar idioma", "Add language"]);
    /// `idiomas.faltam_um`
    pub const FALTAM_UM: Txt = Txt(["Falta 1 texto em {idioma}", "1 text missing in {idioma}"]);
    /// `idiomas.faltam_varios`
    pub const FALTAM_VARIOS: Txt = Txt(["Faltam {n} textos em {idioma}", "{n} texts missing in {idioma}"]);
    /// `idiomas.completo`
    pub const COMPLETO: Txt = Txt(["{idioma} completo", "{idioma} complete"]);
    /// `idiomas.pedir_ia`
    pub const PEDIR_IA: Txt = Txt(["Pedir para a IA traduzir", "Ask the AI to translate"]);
}

pub mod imagem {
    use super::Txt;
    /// `imagem.ajustar`
    pub const AJUSTAR: Txt = Txt(["Ajustar", "Fit"]);
    /// `imagem.ajustar.dica`
    pub const AJUSTAR_DICA: Txt = Txt(["Mostrar a imagem inteira", "Show the whole image"]);
    /// `imagem.tamanho_real.dica`
    pub const TAMANHO_REAL_DICA: Txt = Txt(["Tamanho real (100%)", "Actual size (100%)"]);
    /// `imagem.grade`
    pub const GRADE: Txt = Txt(["Mostrar grade", "Show grid"]);
    /// `imagem.grade.dica`
    pub const GRADE_DICA: Txt = Txt(["Quadros de {largura} × {altura} px", "Frames of {largura} × {altura} px"]);
    /// `imagem.abrir_app`
    pub const ABRIR_APP: Txt = Txt(["Abrir no app padrão", "Open in default app"]);
    /// `imagem.info`
    pub const INFO: Txt = Txt(["{largura} × {altura} px · {tamanho} · {alfa}", "{largura} × {altura} px · {tamanho} · {alfa}"]);
    /// `imagem.com_transparencia`
    pub const COM_TRANSPARENCIA: Txt = Txt(["com transparência", "with transparency"]);
    /// `imagem.sem_transparencia`
    pub const SEM_TRANSPARENCIA: Txt = Txt(["sem transparência", "no transparency"]);
    /// `imagem.reduzida`
    pub const REDUZIDA: Txt = Txt(["mostrando reduzida para {lado} px", "shown reduced to {lado} px"]);
    /// `imagem.erro`
    pub const ERRO: Txt = Txt(["Não deu para abrir {arquivo}: {erro}", "Couldn't open {arquivo}: {erro}"]);
}

pub mod importar {
    use super::Txt;
    /// `importar.solte`
    pub const SOLTE: Txt = Txt(["Solte para trazer para o projeto", "Solte para trazer para o projeto"]);
    /// `importar.trazendo`
    pub const TRAZENDO: Txt = Txt(["Trazendo {n} de {total}…", "Trazendo {n} de {total}…"]);
    /// `importar.convertendo`
    pub const CONVERTENDO: Txt = Txt(["Convertendo {arquivo} para .glb…", "Convertendo {arquivo} para .glb…"]);
    /// `importar.pronto`
    pub const PRONTO: Txt = Txt(["{arquivo} entrou em {pasta}.", "{arquivo} entrou em {pasta}."]);
    /// `importar.pronto_varios`
    pub const PRONTO_VARIOS: Txt = Txt(["{n} arquivos entraram no projeto.", "{n} arquivos entraram no projeto."]);
    /// `importar.na_cena`
    pub const NA_CENA: Txt = Txt(["{arquivo} entrou na cena.", "{arquivo} entrou na cena."]);
    /// `importar.nao_suportado`
    pub const NAO_SUPORTADO: Txt = Txt(["O Forja ainda não lê .{ext} ({arquivo}). Modelos: .glb, .gltf, .fbx, .obj, .stl. Imagens: .png, .jpg. Sons: .ogg, .wav.", "O Forja ainda não lê .{ext} ({arquivo}). Modelos: .glb, .gltf, .fbx, .obj, .stl. Imagens: .png, .jpg. Sons: .ogg, .wav."]);
    /// `importar.em_breve`
    pub const EM_BREVE: Txt = Txt(["A conversão de .{ext} chega em breve ({arquivo}). Por enquanto, exporte como .glb.", "A conversão de .{ext} chega em breve ({arquivo}). Por enquanto, exporte como .glb."]);
    /// `importar.erro`
    pub const ERRO: Txt = Txt(["Não deu para trazer {arquivo}: {erro}", "Não deu para trazer {arquivo}: {erro}"]);
    /// `importar.juntar`
    pub const JUNTAR: Txt = Txt(["Juntar como animações deste personagem?", "Juntar como animações deste personagem?"]);
    /// `importar.juntar_dica`
    pub const JUNTAR_DICA: Txt = Txt(["{personagem} recebe {n} animações ({nomes}). Cada uma fica com o nome do arquivo.", "{personagem} recebe {n} animações ({nomes}). Cada uma fica com o nome do arquivo."]);
    /// `importar.juntar_sim`
    pub const JUNTAR_SIM: Txt = Txt(["Juntar", "Juntar"]);
    /// `importar.juntar_nao`
    pub const JUNTAR_NAO: Txt = Txt(["Trazer separados", "Trazer separados"]);
}

pub mod inicio {
    use super::Txt;
    /// `inicio.novo.titulo`
    pub const NOVO_TITULO: Txt = Txt(["Novo jogo", "New game"]);
    /// `inicio.novo.nome_placeholder`
    pub const NOVO_NOME_PLACEHOLDER: Txt = Txt(["Nome do jogo", "Game name"]);
    /// `inicio.novo.nome_invalido`
    pub const NOVO_NOME_INVALIDO: Txt = Txt(["Use pelo menos uma letra no nome.", "Use at least one letter in the name."]);
    /// `inicio.novo.previa`
    pub const NOVO_PREVIA: Txt = Txt(["Pasta: {pasta} · Pacote: {id}", "Folder: {pasta} · Package: {id}"]);
    /// `inicio.novo.modelo`
    pub const NOVO_MODELO: Txt = Txt(["Modelo", "Template"]);
    /// `inicio.novo.modelo.branco3d`
    pub const NOVO_MODELO_BRANCO3D: Txt = Txt(["Em branco 3D", "Blank 3D"]);
    /// `inicio.criar`
    pub const CRIAR: Txt = Txt(["Criar jogo…", "Create game…"]);
    /// `inicio.criar.dialogo`
    pub const CRIAR_DIALOGO: Txt = Txt(["Onde salvar o jogo", "Where to save the game"]);
    /// `inicio.abrir`
    pub const ABRIR: Txt = Txt(["Abrir projeto…", "Open project…"]);
    /// `inicio.abrir.dialogo`
    pub const ABRIR_DIALOGO: Txt = Txt(["Abrir projeto Forja", "Open Forja project"]);
    /// `inicio.abrir_existente`
    pub const ABRIR_EXISTENTE: Txt = Txt(["Abrir este projeto", "Open this project"]);
    /// `inicio.recentes`
    pub const RECENTES: Txt = Txt(["Recentes", "Recent"]);
    /// `inicio.recente.aberto_em`
    pub const RECENTE_ABERTO_EM: Txt = Txt(["Aberto {quando}", "Opened {quando}"]);
    /// `inicio.recente.sumiu`
    pub const RECENTE_SUMIU: Txt = Txt(["Pasta não encontrada", "Folder not found"]);
    /// `inicio.recente.remover`
    pub const RECENTE_REMOVER: Txt = Txt(["Remover da lista", "Remove from list"]);
    /// `inicio.vazio.titulo`
    pub const VAZIO_TITULO: Txt = Txt(["Comece seu primeiro jogo", "Start your first game"]);
    /// `inicio.cartao.novo.titulo`
    pub const CARTAO_NOVO_TITULO: Txt = Txt(["Novo jogo", "New game"]);
    /// `inicio.cartao.novo.texto`
    pub const CARTAO_NOVO_TEXTO: Txt = Txt(["Comece um jogo do zero.", "Start a game from scratch."]);
    /// `inicio.cartao.abrir.titulo`
    pub const CARTAO_ABRIR_TITULO: Txt = Txt(["Abrir projeto", "Open project"]);
    /// `inicio.cartao.abrir.texto`
    pub const CARTAO_ABRIR_TEXTO: Txt = Txt(["Continue um jogo que está no computador.", "Continue a game on this computer."]);
    /// `inicio.cartao.ia.titulo`
    pub const CARTAO_IA_TITULO: Txt = Txt(["Conectar IA", "Connect AI"]);
    /// `inicio.cartao.ia.texto`
    pub const CARTAO_IA_TEXTO: Txt = Txt(["Ligue o Claude Code ou o Codex ao Forja.", "Connect Claude Code or Codex to Forja."]);
    /// `inicio.vazio.texto`
    pub const VAZIO_TEXTO: Txt = Txt(["Crie um jogo em branco e peça para a sua IA montar a primeira fase.", "Create a blank game and ask your AI to build the first level."]);
}

pub mod insp {
    use super::Txt;
    /// `insp.titulo`
    pub const TITULO: Txt = Txt(["Inspetor", "Inspetor"]);
    /// `insp.pare_para_editar`
    pub const PARE_PARA_EDITAR: Txt = Txt(["Pare o jogo para editar", "Pare o jogo para editar"]);
    /// `insp.secao.transformacao`
    pub const SECAO_TRANSFORMACAO: Txt = Txt(["Transformação", "Transformação"]);
    /// `insp.cena.titulo`
    pub const CENA_TITULO: Txt = Txt(["Cena", "Cena"]);
    /// `insp.cena.dica`
    pub const CENA_DICA: Txt = Txt(["Selecione um objeto para ver os detalhes dele.", "Selecione um objeto para ver os detalhes dele."]);
    /// `insp.nome`
    pub const NOME: Txt = Txt(["Nome", "Nome"]);
    /// `insp.nome.dica`
    pub const NOME_DICA: Txt = Txt(["Os scripts usam este nome para achar o objeto.", "Os scripts usam este nome para achar o objeto."]);
    /// `insp.molde`
    pub const MOLDE: Txt = Txt(["Molde", "Molde"]);
    /// `insp.molde.dica`
    pub const MOLDE_DICA: Txt = Txt(["Não aparece no jogo. Scripts criam cópias com create(\"{nome}\", x, y, z).", "Não aparece no jogo. Scripts criam cópias com create(\"{nome}\", x, y, z)."]);
    /// `insp.posicao`
    pub const POSICAO: Txt = Txt(["Posição", "Posição"]);
    /// `insp.rotacao`
    pub const ROTACAO: Txt = Txt(["Rotação", "Rotação"]);
    /// `insp.escala`
    pub const ESCALA: Txt = Txt(["Escala", "Escala"]);
    /// `insp.etiquetas`
    pub const ETIQUETAS: Txt = Txt(["Etiquetas", "Etiquetas"]);
    /// `insp.etiquetas.placeholder`
    pub const ETIQUETAS_PLACEHOLDER: Txt = Txt(["moeda, inimigo", "moeda, inimigo"]);
    /// `insp.etiquetas.dica`
    pub const ETIQUETAS_DICA: Txt = Txt(["Separe por vírgula. Os scripts acham grupos com find_tag.", "Separe por vírgula. Os scripts acham grupos com find_tag."]);
    /// `insp.add_componente`
    pub const ADD_COMPONENTE: Txt = Txt(["Adicionar componente", "Adicionar componente"]);
    /// `insp.add_componente.buscar`
    pub const ADD_COMPONENTE_BUSCAR: Txt = Txt(["Buscar componente", "Buscar componente"]);
    /// `insp.componente.remover`
    pub const COMPONENTE_REMOVER: Txt = Txt(["Remover componente", "Remover componente"]);
    /// `insp.componente.restaurar`
    pub const COMPONENTE_RESTAURAR: Txt = Txt(["Restaurar padrão", "Restaurar padrão"]);
    /// `insp.componente.copiar`
    pub const COMPONENTE_COPIAR: Txt = Txt(["Copiar valores", "Copiar valores"]);
    /// `insp.componente.colar`
    pub const COMPONENTE_COLAR: Txt = Txt(["Colar valores", "Colar valores"]);
    /// `insp.nenhum_arquivo`
    pub const NENHUM_ARQUIVO: Txt = Txt(["Nenhum arquivo deste tipo no projeto", "Nenhum arquivo deste tipo no projeto"]);
    /// `insp.nenhum_objeto`
    pub const NENHUM_OBJETO: Txt = Txt(["Nenhum objeto", "Nenhum objeto"]);
    /// `insp.buscar_arquivo`
    pub const BUSCAR_ARQUIVO: Txt = Txt(["Buscar arquivo", "Buscar arquivo"]);
    /// `insp.sem_resultado`
    pub const SEM_RESULTADO: Txt = Txt(["Nada com esse nome", "Nada com esse nome"]);
    /// `insp.rodas_dica`
    pub const RODAS_DICA: Txt = Txt(["Coloque as rodas dentro do carro na Hierarquia", "Coloque as rodas dentro do carro na Hierarquia"]);
    /// `insp.importar`
    pub const IMPORTAR: Txt = Txt(["Importar arquivo…", "Importar arquivo…"]);
    /// `insp.param.titulo`
    pub const PARAM_TITULO: Txt = Txt(["Parâmetros", "Parâmetros"]);
    /// `insp.param.novo`
    pub const PARAM_NOVO: Txt = Txt(["Nome do parâmetro", "Nome do parâmetro"]);
    /// `insp.param.add_numero`
    pub const PARAM_ADD_NUMERO: Txt = Txt(["Adicionar número", "Adicionar número"]);
    /// `insp.param.add_texto`
    pub const PARAM_ADD_TEXTO: Txt = Txt(["Adicionar texto", "Adicionar texto"]);
    /// `insp.param.add_sim_nao`
    pub const PARAM_ADD_SIM_NAO: Txt = Txt(["Adicionar sim/não", "Adicionar sim/não"]);
    /// `insp.param.remover`
    pub const PARAM_REMOVER: Txt = Txt(["Remover parâmetro", "Remover parâmetro"]);
    /// `insp.param.lista_so_ia`
    pub const PARAM_LISTA_SO_IA: Txt = Txt(["Listas só podem ser editadas pela IA ou no arquivo.", "Listas só podem ser editadas pela IA ou no arquivo."]);
    /// `insp.renomear_nos_scripts`
    pub const RENOMEAR_NOS_SCRIPTS: Txt = Txt(["Atualizar nos scripts", "Atualizar nos scripts"]);
    /// `insp.texto_chave.dica`
    pub const TEXTO_CHAVE_DICA: Txt = Txt(["Comece com @ para usar uma chave de tradução, como @loja.comprar.", "Start with @ to use a translation key, like @shop.buy."]);
    /// `insp.texto_chave.mostrando`
    pub const TEXTO_CHAVE_MOSTRANDO: Txt = Txt(["Mostrando em {idioma}: {texto}", "Showing in {idioma}: {texto}"]);
    /// `insp.dica_sol`
    pub const DICA_SOL: Txt = Txt(["Arraste o sol na cena para mudar de onde vem a luz.", "Arraste o sol na cena para mudar de onde vem a luz."]);
    /// `insp.dica_sol_hora`
    pub const DICA_SOL_HORA: Txt = Txt(["A Hora do dia decide de onde vem a luz. Para arrastar o sol, desligue a Hora do dia.", "A Hora do dia decide de onde vem a luz. Para arrastar o sol, desligue a Hora do dia."]);
    /// `insp.estilo.mudado`
    pub const ESTILO_MUDADO: Txt = Txt(["Do meu jeito", "Do meu jeito"]);
    /// `insp.estilo.aplicar`
    pub const ESTILO_APLICAR: Txt = Txt(["Aplicar estilo", "Aplicar estilo"]);
    /// `insp.estilo.dica`
    pub const ESTILO_DICA: Txt = Txt(["Troca vários campos de uma vez. Dá para desfazer.", "Troca vários campos de uma vez. Dá para desfazer."]);
    /// `insp.avancado`
    pub const AVANCADO: Txt = Txt(["Avançado", "Avançado"]);
    /// `insp.previa_objeto`
    pub const PREVIA_OBJETO: Txt = Txt(["Prévia", "Prévia"]);
    /// `insp.previa_objeto.dica`
    pub const PREVIA_OBJETO_DICA: Txt = Txt(["Mostra só estas partículas se mexendo na cena, sem apertar Jogar. Desligue para o editor ficar leve.", "Mostra só estas partículas se mexendo na cena, sem apertar Jogar. Desligue para o editor ficar leve."]);
    /// `insp.custo`
    pub const CUSTO: Txt = Txt(["Custo: {ms} ms por quadro", "Custo: {ms} ms por quadro"]);
    /// `insp.custo.alto`
    pub const CUSTO_ALTO: Txt = Txt(["Pesado para o celular. Use Qualidade baixa ou diminua a quantidade.", "Pesado para o celular. Use Qualidade baixa ou diminua a quantidade."]);
    /// `insp.material`
    pub const MATERIAL: Txt = Txt(["Material", "Material"]);
    /// `insp.material.dica`
    pub const MATERIAL_DICA: Txt = Txt(["Troca cor, brilho e textura de uma vez. Dá para desfazer.", "Changes color, shine and texture at once. You can undo it."]);
    /// `insp.material.nenhum`
    pub const MATERIAL_NENHUM: Txt = Txt(["Nenhum", "None"]);
    /// `insp.material.personalizado`
    pub const MATERIAL_PERSONALIZADO: Txt = Txt(["Personalizado", "Custom"]);
    /// `insp.shader_exemplos`
    pub const SHADER_EXEMPLOS: Txt = Txt(["Exemplos", "Examples"]);
    /// `insp.shader_exemplos.dica`
    pub const SHADER_EXEMPLOS_DICA: Txt = Txt(["Copia um shader de exemplo para a pasta shaders/ do projeto e usa neste objeto. Depois é seu: dá para editar.", "Copies an example shader into the project's shaders/ folder and uses it on this object. Then it is yours to edit."]);
    /// `insp.shader_sem_parametros`
    pub const SHADER_SEM_PARAMETROS: Txt = Txt(["Este shader não tem parâmetros. Escreva linhas // @param no arquivo para eles aparecerem aqui.", "This shader has no parameters. Write // @param lines in the file to show them here."]);
    /// `insp.miniatura`
    pub const MINIATURA: Txt = Txt(["Miniatura", "Thumbnail"]);
    /// `insp.shader_imagem.nenhuma`
    pub const SHADER_IMAGEM_NENHUMA: Txt = Txt(["Sem imagem", "No image"]);
}

pub mod item {
    use super::Txt;
    /// `item.item`
    pub const ITEM: Txt = Txt(["Item", "Item"]);
    /// `item.wheels`
    pub const WHEELS: Txt = Txt(["Roda", "Wheel"]);
    /// `item.animations`
    pub const ANIMATIONS: Txt = Txt(["Animação", "Animation"]);
    /// `item.chains`
    pub const CHAINS: Txt = Txt(["Corrente", "Chain"]);
    /// `item.colliders`
    pub const COLLIDERS: Txt = Txt(["Parte do corpo", "Body part"]);
    /// `item.layers`
    pub const LAYERS: Txt = Txt(["Textura", "Texture"]);
    /// `item.levels`
    pub const LEVELS: Txt = Txt(["Versão", "Version"]);
    /// `item.animator.parameters`
    pub const ANIMATOR_PARAMETERS: Txt = Txt(["Parâmetro", "Parameter"]);
    /// `item.animator.layers`
    pub const ANIMATOR_LAYERS: Txt = Txt(["Camada", "Layer"]);
    /// `item.animator.states`
    pub const ANIMATOR_STATES: Txt = Txt(["Estado", "State"]);
    /// `item.animator.transitions`
    pub const ANIMATOR_TRANSITIONS: Txt = Txt(["Transição", "Transition"]);
    /// `item.animator.conditions`
    pub const ANIMATOR_CONDITIONS: Txt = Txt(["Condição", "Condition"]);
    /// `item.animator.clips`
    pub const ANIMATOR_CLIPS: Txt = Txt(["Animação", "Animation"]);
    /// `item.animator.events`
    pub const ANIMATOR_EVENTS: Txt = Txt(["Evento", "Event"]);
}

pub mod jogo {
    use super::Txt;
    /// `jogo.aparelho`
    pub const APARELHO: Txt = Txt(["Aparelho", "Aparelho"]);
    /// `jogo.girar`
    pub const GIRAR: Txt = Txt(["Girar a tela", "Girar a tela"]);
    /// `jogo.jogar_aqui`
    pub const JOGAR_AQUI: Txt = Txt(["Jogar aqui", "Jogar aqui"]);
    /// `jogo.mostrar_fps`
    pub const MOSTRAR_FPS: Txt = Txt(["Mostrar FPS e objetos", "Mostrar FPS e objetos"]);
    /// `jogo.fps_completo_um`
    pub const FPS_COMPLETO_UM: Txt = Txt(["{fps} fps · {ms} ms · 1 objeto", "{fps} fps · {ms} ms · 1 objeto"]);
    /// `jogo.fps_completo_varios`
    pub const FPS_COMPLETO_VARIOS: Txt = Txt(["{fps} fps · {ms} ms · {n} objetos", "{fps} fps · {ms} ms · {n} objetos"]);
    /// `jogo.fps_curto`
    pub const FPS_CURTO: Txt = Txt(["{fps} fps", "{fps} fps"]);
    /// `jogo.montar.dica`
    pub const MONTAR_DICA: Txt = Txt(["Arraste para mover. Puxe o canto para mudar o tamanho.", "Drag to move. Pull the corner to resize."]);
    /// `jogo.montar.encaixe`
    pub const MONTAR_ENCAIXE: Txt = Txt(["Preso em: {canto}", "Pinned to: {canto}"]);
    /// `jogo.montar`
    pub const MONTAR: Txt = Txt(["Montar tela", "Build screen"]);
    /// `jogo.montar.ligar.dica`
    pub const MONTAR_LIGAR_DICA: Txt = Txt(["Montar tela (⌘⇧M): o mouse arrasta os itens da tela em vez de tocar no jogo. O jogo continua rodando.", "Build screen (⌘⇧M): the mouse drags screen items instead of touching the game. The game keeps running."]);
    /// `jogo.montar.desligar.dica`
    pub const MONTAR_DESLIGAR_DICA: Txt = Txt(["Voltar a jogar (⌘⇧M): o mouse volta a ser o dedo do jogador.", "Back to playing (⌘⇧M): the mouse is the player's finger again."]);
    /// `jogo.idioma`
    pub const IDIOMA: Txt = Txt(["Idioma", "Language"]);
    /// `jogo.idioma.dica`
    pub const IDIOMA_DICA: Txt = Txt(["Mostra o jogo neste idioma, sem mudar o projeto.", "Shows the game in this language without changing the project."]);
    /// `jogo.montar.fora_area`
    pub const MONTAR_FORA_AREA: Txt = Txt(["Fora da área segura de {aparelho}", "Outside the safe area of {aparelho}"]);
    /// `jogo.idioma.aparelho`
    pub const IDIOMA_APARELHO: Txt = Txt(["Do aparelho", "Device language"]);
}

pub mod luz_fixa {
    use super::Txt;
    /// `luz_fixa.calcular`
    pub const CALCULAR: Txt = Txt(["Calcular luz", "Calculate lighting"]);
    /// `luz_fixa.calcular.dica`
    pub const CALCULAR_DICA: Txt = Txt(["Calcula uma vez a luz e a sombra dos objetos parados. O jogo fica mais leve.", "Works out the light and shadows of still objects once. The game gets lighter."]);
    /// `luz_fixa.calculando`
    pub const CALCULANDO: Txt = Txt(["Calculando a luz… {p}%", "Calculating lighting… {p}%"]);
    /// `luz_fixa.pronta`
    pub const PRONTA: Txt = Txt(["Luz calculada: {mb} MB", "Lighting calculated: {mb} MB"]);
    /// `luz_fixa.apagar`
    pub const APAGAR: Txt = Txt(["Apagar luz calculada", "Delete calculated lighting"]);
    /// `luz_fixa.celular`
    pub const CELULAR: Txt = Txt(["Luz calculada no celular: {mb} MB de {limite} MB", "Calculated lighting on phones: {mb} MB of {limite} MB"]);
}

pub mod molde {
    use super::Txt;
    /// `molde.titulo`
    pub const TITULO: Txt = Txt(["Molde", "Template"]);
    /// `molde.criado`
    pub const CRIADO: Txt = Txt(["Molde {nome} criado. Este objeto agora é uma cópia.", "Template {nome} created. This object is now a copy."]);
    /// `molde.aplicado`
    pub const APLICADO: Txt = Txt(["Molde {nome} atualizado. As cópias que não mudaram esse campo seguem junto.", "Template {nome} updated. Copies that did not change that field follow it."]);
    /// `molde.mostrar_arquivo`
    pub const MOSTRAR_ARQUIVO: Txt = Txt(["Mostrar arquivo", "Show file"]);
    /// `molde.desligar`
    pub const DESLIGAR: Txt = Txt(["Desligar do molde", "Unlink from template"]);
    /// `molde.mudancas_um`
    pub const MUDANCAS_UM: Txt = Txt(["1 mudança nesta cópia", "1 change in this copy"]);
    /// `molde.mudancas_varios`
    pub const MUDANCAS_VARIOS: Txt = Txt(["{n} mudanças nesta cópia", "{n} changes in this copy"]);
    /// `molde.reverter_tudo`
    pub const REVERTER_TUDO: Txt = Txt(["Reverter tudo", "Revert all"]);
    /// `molde.reverter`
    pub const REVERTER: Txt = Txt(["Reverter", "Revert"]);
    /// `molde.aplicar`
    pub const APLICAR: Txt = Txt(["Aplicar no molde", "Apply to template"]);
    /// `molde.aplicar_em`
    pub const APLICAR_EM: Txt = Txt(["Aplicar em {nome}", "Apply to {nome}"]);
    /// `molde.campo_diferente`
    pub const CAMPO_DIFERENTE: Txt = Txt(["Diferente do molde (era {valor})", "Different from the template (was {valor})"]);
    /// `molde.reverter_campo`
    pub const REVERTER_CAMPO: Txt = Txt(["Reverter para o molde ({valor})", "Revert to template ({valor})"]);
    /// `molde.so_nesta_copia`
    pub const SO_NESTA_COPIA: Txt = Txt(["só nesta cópia", "only in this copy"]);
    /// `molde.componente_tirado`
    pub const COMPONENTE_TIRADO: Txt = Txt(["{componente}: removido nesta cópia", "{componente}: removed in this copy"]);
    /// `molde.sumiu_barra`
    pub const SUMIU_BARRA: Txt = Txt(["O arquivo do molde {nome} sumiu. Esta cópia continua como está.", "The template file {nome} is gone. This copy stays as it is."]);
    /// `molde.abrir`
    pub const ABRIR: Txt = Txt(["Abrir", "Open"]);
    /// `molde.editando`
    pub const EDITANDO: Txt = Txt(["Editando o molde {nome}", "Editing template {nome}"]);
    /// `molde.editando_dica`
    pub const EDITANDO_DICA: Txt = Txt(["· as mudanças vão para todas as cópias", "· changes go to every copy"]);
    /// `molde.voltar`
    pub const VOLTAR: Txt = Txt(["Voltar para a cena", "Back to scene"]);
    /// `molde.nome_do_molde`
    pub const NOME_DO_MOLDE: Txt = Txt(["O nome vem do molde. Renomeie no molde, ou renomeie a cópia {copia}.", "The name comes from the template. Rename it in the template, or rename the copy {copia}."]);
    /// `molde.copia_de_molde`
    pub const COPIA_DE_MOLDE: Txt = Txt(["Cópia de um molde", "Copy of a template"]);
    /// `molde.nenhum_molde`
    pub const NENHUM_MOLDE: Txt = Txt(["Nenhum molde ainda. Crie um com o botão direito num objeto.", "No templates yet. Create one by right-clicking an object."]);
    /// `molde.solte_para_criar`
    pub const SOLTE_PARA_CRIAR: Txt = Txt(["Solte para criar o molde {nome}", "Drop to create the template {nome}"]);
}

pub mod opcao {
    use super::Txt;
    /// `opcao.box`
    pub const BOX: Txt = Txt(["Caixa", "Caixa"]);
    /// `opcao.sphere`
    pub const SPHERE: Txt = Txt(["Esfera", "Esfera"]);
    /// `opcao.capsule`
    pub const CAPSULE: Txt = Txt(["Cápsula", "Cápsula"]);
    /// `opcao.cylinder`
    pub const CYLINDER: Txt = Txt(["Cilindro", "Cilindro"]);
    /// `opcao.cone`
    pub const CONE: Txt = Txt(["Cone", "Cone"]);
    /// `opcao.plane`
    pub const PLANE: Txt = Txt(["Plano", "Plano"]);
    /// `opcao.torus`
    pub const TORUS: Txt = Txt(["Anel", "Anel"]);
    /// `opcao.fixed`
    pub const FIXED: Txt = Txt(["Colado", "Colado"]);
    /// `opcao.hinge`
    pub const HINGE: Txt = Txt(["Dobradiça", "Dobradiça"]);
    /// `opcao.ball`
    pub const BALL: Txt = Txt(["Engate de bola", "Engate de bola"]);
    /// `opcao.slider`
    pub const SLIDER: Txt = Txt(["Trilho", "Trilho"]);
    /// `opcao.rope`
    pub const ROPE: Txt = Txt(["Corda", "Corda"]);
    /// `opcao.spring`
    pub const SPRING: Txt = Txt(["Mola", "Mola"]);
    /// `opcao.hull`
    pub const HULL: Txt = Txt(["Contorno simples", "Contorno simples"]);
    /// `opcao.exact`
    pub const EXACT: Txt = Txt(["Cada detalhe", "Cada detalhe"]);
    /// `opcao.directional`
    pub const DIRECTIONAL: Txt = Txt(["Sol", "Sol"]);
    /// `opcao.point`
    pub const POINT: Txt = Txt(["Lâmpada", "Lâmpada"]);
    /// `opcao.spot`
    pub const SPOT: Txt = Txt(["Holofote", "Holofote"]);
    /// `opcao.dynamic`
    pub const DYNAMIC: Txt = Txt(["Cai e colide", "Falls and collides"]);
    /// `opcao.static`
    pub const STATIC: Txt = Txt(["Parado", "Static"]);
    /// `opcao.kinematic`
    pub const KINEMATIC: Txt = Txt(["Movido por script", "Moved by script"]);
    /// `opcao.top_left`
    pub const TOP_LEFT: Txt = Txt(["Cima, esquerda", "Top left"]);
    /// `opcao.top`
    pub const TOP: Txt = Txt(["Cima", "Top"]);
    /// `opcao.top_right`
    pub const TOP_RIGHT: Txt = Txt(["Cima, direita", "Top right"]);
    /// `opcao.left`
    pub const LEFT: Txt = Txt(["Esquerda", "Left"]);
    /// `opcao.center`
    pub const CENTER: Txt = Txt(["Centro", "Center"]);
    /// `opcao.right`
    pub const RIGHT: Txt = Txt(["Direita", "Right"]);
    /// `opcao.bottom_left`
    pub const BOTTOM_LEFT: Txt = Txt(["Baixo, esquerda", "Bottom left"]);
    /// `opcao.bottom`
    pub const BOTTOM: Txt = Txt(["Baixo", "Bottom"]);
    /// `opcao.bottom_right`
    pub const BOTTOM_RIGHT: Txt = Txt(["Baixo, direita", "Bottom right"]);
    /// `opcao.portrait`
    pub const PORTRAIT: Txt = Txt(["Em pé", "Em pé"]);
    /// `opcao.do_objeto`
    pub const DO_OBJETO: Txt = Txt(["Do objeto", "Do objeto"]);
    /// `opcao.landscape`
    pub const LANDSCAPE: Txt = Txt(["Deitado", "Deitado"]);
    /// `opcao.iphone`
    pub const IPHONE: Txt = Txt(["iPhone", "iPhone"]);
    /// `opcao.ipad`
    pub const IPAD: Txt = Txt(["iPad", "iPad"]);
    /// `opcao.remove`
    pub const REMOVE: Txt = Txt(["Some", "Removed"]);
    /// `opcao.host`
    pub const HOST: Txt = Txt(["Fica com o anfitrião", "Host keeps it"]);
    /// `opcao.middle`
    pub const MIDDLE: Txt = Txt(["Meio", "Middle"]);
    /// `opcao.vertical`
    pub const VERTICAL: Txt = Txt(["Para baixo", "Vertical"]);
    /// `opcao.horizontal`
    pub const HORIZONTAL: Txt = Txt(["Para o lado", "Horizontal"]);
    /// `opcao.x`
    pub const X: Txt = Txt(["Na largura", "Width"]);
    /// `opcao.y`
    pub const Y: Txt = Txt(["Na altura", "Height"]);
    /// `opcao.both`
    pub const BOTH: Txt = Txt(["Nas duas", "Both"]);
    /// `opcao.text`
    pub const TEXT: Txt = Txt(["Letras", "Letters"]);
    /// `opcao.number`
    pub const NUMBER: Txt = Txt(["Números", "Numbers"]);
    /// `opcao.vibra_leve`
    pub const VIBRA_LEVE: Txt = Txt(["Leve", "Light"]);
    /// `opcao.vibra_media`
    pub const VIBRA_MEDIA: Txt = Txt(["Média", "Medium"]);
    /// `opcao.vibra_forte`
    pub const VIBRA_FORTE: Txt = Txt(["Forte", "Strong"]);
    /// `opcao.idioma_pt`
    pub const IDIOMA_PT: Txt = Txt(["Português", "Portuguese"]);
    /// `opcao.idioma_en`
    pub const IDIOMA_EN: Txt = Txt(["Inglês", "English"]);
    /// `opcao.idioma_es`
    pub const IDIOMA_ES: Txt = Txt(["Espanhol", "Spanish"]);
    /// `opcao.gradient`
    pub const GRADIENT: Txt = Txt(["Degradê", "Degradê"]);
    /// `opcao.atmosphere`
    pub const ATMOSPHERE: Txt = Txt(["Atmosfera", "Atmosfera"]);
    /// `opcao.none`
    pub const NONE: Txt = Txt(["Desligado", "Desligado"]);
    /// `opcao.torch`
    pub const TORCH: Txt = Txt(["Tocha", "Tocha"]);
    /// `opcao.pulse`
    pub const PULSE: Txt = Txt(["Pulsar", "Pulsar"]);
    /// `opcao.broken`
    pub const BROKEN: Txt = Txt(["Falhando", "Falhando"]);
    /// `opcao.siren`
    pub const SIREN: Txt = Txt(["Giroflex", "Giroflex"]);
    /// `opcao.dia`
    pub const DIA: Txt = Txt(["Dia", "Dia"]);
    /// `opcao.fim_de_tarde`
    pub const FIM_DE_TARDE: Txt = Txt(["Fim de tarde", "Fim de tarde"]);
    /// `opcao.por_do_sol`
    pub const POR_DO_SOL: Txt = Txt(["Pôr do sol", "Pôr do sol"]);
    /// `opcao.noite`
    pub const NOITE: Txt = Txt(["Noite", "Noite"]);
    /// `opcao.retro`
    pub const RETRO: Txt = Txt(["Retrô", "Retrô"]);
    /// `opcao.proprio`
    pub const PROPRIO: Txt = Txt(["Neutro", "Neutro"]);
    /// `opcao.neutral`
    pub const NEUTRAL: Txt = Txt(["Fiel", "Fiel"]);
    /// `opcao.aces`
    pub const ACES: Txt = Txt(["Cinema", "Cinema"]);
    /// `opcao.agx`
    pub const AGX: Txt = Txt(["Realista", "Realista"]);
    /// `opcao.film`
    pub const FILM: Txt = Txt(["Moderno", "Moderno"]);
    /// `opcao.blender`
    pub const BLENDER: Txt = Txt(["Filme", "Filme"]);
    /// `opcao.reinhard`
    pub const REINHARD: Txt = Txt(["Antigo", "Antigo"]);
    /// `opcao.low`
    pub const LOW: Txt = Txt(["Baixa", "Baixa"]);
    /// `opcao.medium`
    pub const MEDIUM: Txt = Txt(["Média", "Média"]);
    /// `opcao.high`
    pub const HIGH: Txt = Txt(["Alta", "Alta"]);
    /// `opcao.position`
    pub const POSITION: Txt = Txt(["Posição", "Posição"]);
    /// `opcao.rotation`
    pub const ROTATION: Txt = Txt(["Giro", "Giro"]);
    /// `opcao.scale`
    pub const SCALE: Txt = Txt(["Tamanho", "Tamanho"]);
    /// `opcao.color`
    pub const COLOR: Txt = Txt(["Cor", "Cor"]);
    /// `opcao.intensity`
    pub const INTENSITY: Txt = Txt(["Força da luz", "Força da luz"]);
    /// `opcao.alpha_trilha`
    pub const ALPHA_TRILHA: Txt = Txt(["Transparência", "Transparência"]);
    /// `opcao.linear`
    pub const LINEAR: Txt = Txt(["Constante", "Constante"]);
    /// `opcao.smooth`
    pub const SMOOTH: Txt = Txt(["Suave", "Suave"]);
    /// `opcao.in`
    pub const IN: Txt = Txt(["Sai devagar", "Sai devagar"]);
    /// `opcao.out`
    pub const OUT: Txt = Txt(["Freia no fim", "Freia no fim"]);
    /// `opcao.in_out`
    pub const IN_OUT: Txt = Txt(["Devagar nas pontas", "Devagar nas pontas"]);
    /// `opcao.cubic_in`
    pub const CUBIC_IN: Txt = Txt(["Sai bem devagar", "Sai bem devagar"]);
    /// `opcao.cubic_out`
    pub const CUBIC_OUT: Txt = Txt(["Freia bem no fim", "Freia bem no fim"]);
    /// `opcao.cubic_in_out`
    pub const CUBIC_IN_OUT: Txt = Txt(["Bem suave", "Bem suave"]);
    /// `opcao.back_in`
    pub const BACK_IN: Txt = Txt(["Recua e vai", "Recua e vai"]);
    /// `opcao.back`
    pub const BACK: Txt = Txt(["Passa e volta", "Passa e volta"]);
    /// `opcao.back_in_out`
    pub const BACK_IN_OUT: Txt = Txt(["Recua e passa", "Recua e passa"]);
    /// `opcao.elastic_in`
    pub const ELASTIC_IN: Txt = Txt(["Estica e vai", "Estica e vai"]);
    /// `opcao.elastic`
    pub const ELASTIC: Txt = Txt(["Elástico", "Elástico"]);
    /// `opcao.bounce_in`
    pub const BOUNCE_IN: Txt = Txt(["Quica e vai", "Quica e vai"]);
    /// `opcao.bounce`
    pub const BOUNCE: Txt = Txt(["Quicando", "Quicando"]);
    /// `opcao.fire`
    pub const FIRE: Txt = Txt(["Fogo", "Fogo"]);
    /// `opcao.smoke`
    pub const SMOKE: Txt = Txt(["Fumaça", "Fumaça"]);
    /// `opcao.sparks`
    pub const SPARKS: Txt = Txt(["Faíscas", "Faíscas"]);
    /// `opcao.dust`
    pub const DUST: Txt = Txt(["Poeira", "Poeira"]);
    /// `opcao.rain`
    pub const RAIN: Txt = Txt(["Chuva", "Chuva"]);
    /// `opcao.explosion`
    pub const EXPLOSION: Txt = Txt(["Explosão", "Explosão"]);
    /// `opcao.water`
    pub const WATER: Txt = Txt(["Água", "Água"]);
    /// `opcao.low_smoke`
    pub const LOW_SMOKE: Txt = Txt(["Fumaça baixa", "Low smoke"]);
    /// `opcao.impact`
    pub const IMPACT: Txt = Txt(["Impacto", "Impacto"]);
    /// `opcao.flash`
    pub const FLASH: Txt = Txt(["Clarão", "Flash"]);
    /// `opcao.sparkle`
    pub const SPARKLE: Txt = Txt(["Brilho", "Brilho"]);
    /// `opcao.magic`
    pub const MAGIC: Txt = Txt(["Magia", "Magia"]);
    /// `opcao.heal`
    pub const HEAL: Txt = Txt(["Cura", "Cura"]);
    /// `opcao.snow`
    pub const SNOW: Txt = Txt(["Neve", "Neve"]);
    /// `opcao.leaves`
    pub const LEAVES: Txt = Txt(["Folhas", "Folhas"]);
    /// `opcao.fireflies`
    pub const FIREFLIES: Txt = Txt(["Vaga-lumes", "Vaga-lumes"]);
    /// `opcao.mist`
    pub const MIST: Txt = Txt(["Névoa", "Névoa"]);
    /// `opcao.smoke_jet`
    pub const SMOKE_JET: Txt = Txt(["Jato de fumaça", "Smoke jet"]);
    /// `opcao.flame_jet`
    pub const FLAME_JET: Txt = Txt(["Jato de chama", "Flame jet"]);
    /// `opcao.contact_sparks`
    pub const CONTACT_SPARKS: Txt = Txt(["Faíscas de contato", "Contact sparks"]);
    /// `opcao.lightning`
    pub const LIGHTNING: Txt = Txt(["Raio", "Lightning"]);
    /// `opcao.ground_glow`
    pub const GROUND_GLOW: Txt = Txt(["Brilho no chão", "Ground glow"]);
    /// `opcao.ring`
    pub const RING: Txt = Txt(["Anel", "Anel"]);
    /// `opcao.object`
    pub const OBJECT: Txt = Txt(["Do objeto", "Object"]);
    /// `opcao.wheels`
    pub const WHEELS: Txt = Txt(["Das rodas", "Wheels"]);
    /// `opcao.wheel_slip`
    pub const WHEEL_SLIP: Txt = Txt(["Das rodas que derrapam", "Slipping wheels"]);
    /// `opcao.contacts`
    pub const CONTACTS: Txt = Txt(["De onde encosta", "Contact points"]);
    /// `opcao.soft`
    pub const SOFT: Txt = Txt(["Ponto macio", "Ponto macio"]);
    /// `opcao.add`
    pub const ADD: Txt = Txt(["Somar luz", "Somar luz"]);
    /// `opcao.alpha`
    pub const ALPHA: Txt = Txt(["Transparente", "Transparente"]);
    /// `opcao.point_forma`
    pub const POINT_FORMA: Txt = Txt(["Ponto", "Ponto"]);
    /// `opcao.int`
    pub const INT: Txt = Txt(["Número inteiro", "Whole number"]);
    /// `opcao.bool`
    pub const BOOL: Txt = Txt(["Sim/não", "Yes/no"]);
    /// `opcao.trigger`
    pub const TRIGGER: Txt = Txt(["Gatilho", "Trigger"]);
    /// `opcao.if`
    pub const IF: Txt = Txt(["é sim", "is yes"]);
    /// `opcao.not`
    pub const NOT: Txt = Txt(["é não", "is no"]);
    /// `opcao.normal`
    pub const NORMAL: Txt = Txt(["Normal", "Normal"]);
    /// `opcao.additive`
    pub const ADDITIVE: Txt = Txt(["Somar luz", "Additive"]);
    /// `opcao.cutout`
    pub const CUTOUT: Txt = Txt(["Recortar", "Cutout"]);
    /// `opcao.off`
    pub const OFF: Txt = Txt(["Desligado", "Off"]);
    /// `opcao.fxaa`
    pub const FXAA: Txt = Txt(["FXAA (rápido)", "FXAA (fast)"]);
    /// `opcao.smaa`
    pub const SMAA: Txt = Txt(["SMAA (nítido)", "SMAA (sharp)"]);
    /// `opcao.msaa`
    pub const MSAA: Txt = Txt(["MSAA 4x (melhor)", "MSAA 4x (best)"]);
    /// `opcao.taa`
    pub const TAA: Txt = Txt(["TAA (estável)", "TAA (stable)"]);
    /// `opcao.sem_conjunto`
    pub const SEM_CONJUNTO: Txt = Txt(["Nenhum", "None"]);
    /// `opcao.install_time`
    pub const INSTALL_TIME: Txt = Txt(["Na instalação", "At install"]);
    /// `opcao.fast_follow`
    pub const FAST_FOLLOW: Txt = Txt(["Logo depois", "Right after"]);
    /// `opcao.on_demand`
    pub const ON_DEMAND: Txt = Txt(["Quando pedir", "When asked"]);
    /// `opcao.top_corners`
    pub const TOP_CORNERS: Txt = Txt(["Cantos de cima", "Top corners"]);
}

pub mod paleta {
    use super::Txt;
    /// `paleta.placeholder`
    pub const PLACEHOLDER: Txt = Txt(["Buscar comando, objeto, arquivo ou cena", "Search command, object, file or scene"]);
    /// `paleta.dica`
    pub const DICA: Txt = Txt(["> comandos   @ objetos   # arquivos", "> commands   @ objects   # files"]);
    /// `paleta.vazio`
    pub const VAZIO: Txt = Txt(["Nada encontrado para \"{busca}\"", "Nothing found for \"{busca}\""]);
    /// `paleta.grupo.recentes`
    pub const GRUPO_RECENTES: Txt = Txt(["Recentes", "Recent"]);
    /// `paleta.grupo.comandos`
    pub const GRUPO_COMANDOS: Txt = Txt(["Comandos", "Commands"]);
    /// `paleta.grupo.objetos`
    pub const GRUPO_OBJETOS: Txt = Txt(["Objetos", "Objects"]);
    /// `paleta.grupo.arquivos`
    pub const GRUPO_ARQUIVOS: Txt = Txt(["Arquivos", "Files"]);
    /// `paleta.grupo.cenas`
    pub const GRUPO_CENAS: Txt = Txt(["Cenas", "Scenes"]);
    /// `paleta.indisponivel.sem_selecao`
    pub const INDISPONIVEL_SEM_SELECAO: Txt = Txt(["Selecione um objeto primeiro", "Select an object first"]);
    /// `paleta.indisponivel.jogando`
    pub const INDISPONIVEL_JOGANDO: Txt = Txt(["Pare o jogo primeiro", "Stop the game first"]);
}

pub mod particulas {
    use super::Txt;
    /// `particulas.do_projeto`
    pub const DO_PROJETO: Txt = Txt(["Do projeto", "In this project"]);
    /// `particulas.biblioteca`
    pub const BIBLIOTECA: Txt = Txt(["Biblioteca", "Library"]);
    /// `particulas.ver_todos`
    pub const VER_TODOS: Txt = Txt(["Ver todos", "See all"]);
    /// `particulas.mais.dica`
    pub const MAIS_DICA: Txt = Txt(["Ver os {n} efeitos", "See all {n} effects"]);
    /// `particulas.janela.titulo`
    pub const JANELA_TITULO: Txt = Txt(["Efeitos de partículas", "Particle effects"]);
    /// `particulas.janela.apoio`
    pub const JANELA_APOIO: Txt = Txt(["Clique para usar no objeto. Os da biblioteca viram arquivo do projeto.", "Click to use it on the object. Library effects become project files."]);
    /// `particulas.buscar`
    pub const BUSCAR: Txt = Txt(["Buscar efeito", "Search effects"]);
    /// `particulas.nenhum`
    pub const NENHUM: Txt = Txt(["Nenhum efeito com “{busca}”.", "No effects match “{busca}”."]);
    /// `particulas.limpar_busca`
    pub const LIMPAR_BUSCA: Txt = Txt(["Limpar busca", "Clear search"]);
    /// `particulas.cat.fire_smoke`
    pub const CAT_FIRE_SMOKE: Txt = Txt(["Fogo e fumaça", "Fire and smoke"]);
    /// `particulas.cat.sparks_impact`
    pub const CAT_SPARKS_IMPACT: Txt = Txt(["Faíscas e impacto", "Sparks and impact"]);
    /// `particulas.cat.weather`
    pub const CAT_WEATHER: Txt = Txt(["Clima", "Weather"]);
    /// `particulas.cat.magic_glow`
    pub const CAT_MAGIC_GLOW: Txt = Txt(["Magia e brilho", "Magic and glow"]);
    /// `particulas.cat.ground_light`
    pub const CAT_GROUND_LIGHT: Txt = Txt(["Luz no chão", "Ground light"]);
    /// `particulas.cat.outros`
    pub const CAT_OUTROS: Txt = Txt(["Outros", "Other"]);
    /// `particulas.da_biblioteca.dica`
    pub const DA_BIBLIOTECA_DICA: Txt = Txt(["Da biblioteca: ao escolher, vira um arquivo do projeto em particles/.", "From the library: picking it creates a project file in particles/."]);
    /// `particulas.copiado`
    pub const COPIADO: Txt = Txt(["{nome} copiado para particles/", "{nome} copied to particles/"]);
}

pub mod pincel {
    use super::Txt;
    /// `pincel.titulo`
    pub const TITULO: Txt = Txt(["Blocos", "Tiles"]);
    /// `pincel.pintar`
    pub const PINTAR: Txt = Txt(["Pintar", "Paint"]);
    /// `pincel.apagar`
    pub const APAGAR: Txt = Txt(["Apagar", "Erase"]);
    /// `pincel.preencher`
    pub const PREENCHER: Txt = Txt(["Preencher", "Fill"]);
    /// `pincel.dica`
    pub const DICA: Txt = Txt(["Escolha um bloco e arraste na cena para pintar. Botão direito apaga.", "Pick a tile and drag in the scene to paint. Right-click erases."]);
    /// `pincel.sem_tileset`
    pub const SEM_TILESET: Txt = Txt(["Escolha a imagem dos blocos no Inspetor para começar a pintar.", "Choose the tile image in the Inspector to start painting."]);
    /// `pincel.ferramentas.pintar.dica`
    pub const FERRAMENTAS_PINTAR_DICA: Txt = Txt(["Pintar (B)", "Paint (B)"]);
    /// `pincel.ferramentas.apagar.dica`
    pub const FERRAMENTAS_APAGAR_DICA: Txt = Txt(["Apagar (D)", "Erase (D)"]);
    /// `pincel.ferramentas.preencher.dica`
    pub const FERRAMENTAS_PREENCHER_DICA: Txt = Txt(["Preencher (G)", "Fill (G)"]);
    /// `pincel.bloco`
    pub const BLOCO: Txt = Txt(["Bloco {n}", "Tile {n}"]);
    /// `pincel.bloco.dica`
    pub const BLOCO_DICA: Txt = Txt(["Bloco {n} · letra {letra}", "Tile {n} · letter {letra}"]);
    /// `pincel.bloqueia`
    pub const BLOQUEIA: Txt = Txt(["Bloqueia passagem", "Blocks movement"]);
    /// `pincel.posicao`
    pub const POSICAO: Txt = Txt(["coluna {c}, linha {l}", "column {c}, row {l}"]);
    /// `pincel.recolher`
    pub const RECOLHER: Txt = Txt(["Recolher", "Collapse"]);
    /// `pincel.conta_gotas`
    pub const CONTA_GOTAS: Txt = Txt(["⌥ clique pega o bloco da cena.", "⌥ click picks the tile from the scene."]);
}

pub mod prefs {
    use super::Txt;
    /// `prefs.titulo`
    pub const TITULO: Txt = Txt(["Preferências", "Preferences"]);
    /// `prefs.buscar`
    pub const BUSCAR: Txt = Txt(["Buscar preferência", "Search preference"]);
    /// `prefs.geral`
    pub const GERAL: Txt = Txt(["Geral", "General"]);
    /// `prefs.abrir_ultimo`
    pub const ABRIR_ULTIMO: Txt = Txt(["Abrir o último projeto ao iniciar", "Open the last project on start"]);
    /// `prefs.idioma`
    pub const IDIOMA: Txt = Txt(["Idioma do editor", "Editor language"]);
    /// `prefs.idioma.dica`
    pub const IDIOMA_DICA: Txt = Txt(["Muda na hora. Texto que ainda não tem tradução aparece em português.", "Changes right away. Text without a translation yet shows in Portuguese."]);
    /// `prefs.idioma.pt`
    pub const IDIOMA_PT: Txt = Txt(["Português", "Português"]);
    /// `prefs.idioma.en`
    pub const IDIOMA_EN: Txt = Txt(["English", "English"]);
    /// `prefs.aparencia`
    pub const APARENCIA: Txt = Txt(["Aparência", "Appearance"]);
    /// `prefs.tamanho_interface`
    pub const TAMANHO_INTERFACE: Txt = Txt(["Tamanho da interface", "Interface size"]);
    /// `prefs.reduzir_movimento`
    pub const REDUZIR_MOVIMENTO: Txt = Txt(["Reduzir movimento", "Reduce motion"]);
    /// `prefs.codigo`
    pub const CODIGO: Txt = Txt(["Editor de código", "Code editor"]);
    /// `prefs.fonte_codigo`
    pub const FONTE_CODIGO: Txt = Txt(["Tamanho da fonte do código", "Code font size"]);
    /// `prefs.salvar_ao_trocar`
    pub const SALVAR_AO_TROCAR: Txt = Txt(["Salvar ao trocar de aba", "Save when switching tabs"]);
    /// `prefs.cena`
    pub const CENA: Txt = Txt(["Cena", "Scene"]);
    /// `prefs.velocidade_camera`
    pub const VELOCIDADE_CAMERA: Txt = Txt(["Velocidade da câmera", "Camera speed"]);
    /// `prefs.velocidade.lenta`
    pub const VELOCIDADE_LENTA: Txt = Txt(["Lenta", "Slow"]);
    /// `prefs.velocidade.media`
    pub const VELOCIDADE_MEDIA: Txt = Txt(["Média", "Medium"]);
    /// `prefs.velocidade.rapida`
    pub const VELOCIDADE_RAPIDA: Txt = Txt(["Rápida", "Fast"]);
    /// `prefs.atalhos`
    pub const ATALHOS: Txt = Txt(["Atalhos", "Shortcuts"]);
    /// `prefs.restaurar`
    pub const RESTAURAR: Txt = Txt(["Restaurar padrões", "Reset to defaults"]);
}

pub mod probe {
    use super::Txt;
    /// `probe.calcular`
    pub const CALCULAR: Txt = Txt(["Calcular", "Calculate"]);
    /// `probe.calcular_dica`
    pub const CALCULAR_DICA: Txt = Txt(["Fotografa o lugar agora e grava em {caminho}. Leva alguns quadros.", "Captures the place now and saves it to {caminho}. Takes a few frames."]);
    /// `probe.calculado`
    pub const CALCULADO: Txt = Txt(["Calculado: {mb} MB", "Calculated: {mb} MB"]);
    /// `probe.nao_calculado`
    pub const NAO_CALCULADO: Txt = Txt(["Ainda não calculado: o jogo fotografa ao começar a cena", "Not calculated yet: the game captures it when the scene starts"]);
    /// `probe.faces_prontas`
    pub const FACES_PRONTAS: Txt = Txt(["Usa as 6 faces prontas: nada para calcular", "Uses the 6 ready-made faces: nothing to calculate"]);
}

pub mod problema {
    use super::Txt;
    /// `problema.duplicate_id`
    pub const DUPLICATE_ID: Txt = Txt(["Há dois objetos com o nome \"{objeto}\".", "Há dois objetos com o nome \"{objeto}\"."]);
    /// `problema.missing_parent`
    pub const MISSING_PARENT: Txt = Txt(["\"{objeto}\" está dentro de um objeto que não existe mais.", "\"{objeto}\" está dentro de um objeto que não existe mais."]);
    /// `problema.parent_cycle`
    pub const PARENT_CYCLE: Txt = Txt(["\"{objeto}\" está dentro dele mesmo.", "\"{objeto}\" está dentro dele mesmo."]);
    /// `problema.bad_path`
    pub const BAD_PATH: Txt = Txt(["O arquivo de \"{objeto}\" está fora da pasta do jogo.", "O arquivo de \"{objeto}\" está fora da pasta do jogo."]);
    /// `problema.missing_file`
    pub const MISSING_FILE: Txt = Txt(["\"{objeto}\" usa um arquivo que não existe.", "\"{objeto}\" usa um arquivo que não existe."]);
    /// `problema.script_syntax`
    pub const SCRIPT_SYNTAX: Txt = Txt(["O script de \"{objeto}\" tem um erro.", "O script de \"{objeto}\" tem um erro."]);
    /// `problema.bad_color`
    pub const BAD_COLOR: Txt = Txt(["Cor inválida em \"{objeto}\".", "Cor inválida em \"{objeto}\"."]);
    /// `problema.bad_scale`
    pub const BAD_SCALE: Txt = Txt(["A escala de \"{objeto}\" precisa ser maior que zero.", "A escala de \"{objeto}\" precisa ser maior que zero."]);
    /// `problema.bad_size`
    pub const BAD_SIZE: Txt = Txt(["O tamanho de \"{objeto}\" precisa ser maior que zero.", "O tamanho de \"{objeto}\" precisa ser maior que zero."]);
    /// `problema.collider_without_shape`
    pub const COLLIDER_WITHOUT_SHAPE: Txt = Txt(["A colisão de \"{objeto}\" não tem forma.", "A colisão de \"{objeto}\" não tem forma."]);
    /// `problema.bad_mass`
    pub const BAD_MASS: Txt = Txt(["A massa de \"{objeto}\" precisa ser maior que zero.", "A massa de \"{objeto}\" precisa ser maior que zero."]);
    /// `problema.body_without_collider`
    pub const BODY_WITHOUT_COLLIDER: Txt = Txt(["\"{objeto}\" tem corpo físico sem colisão e vai atravessar tudo.", "\"{objeto}\" tem corpo físico sem colisão e vai atravessar tudo."]);
    /// `problema.nested_body`
    pub const NESTED_BODY: Txt = Txt(["\"{objeto}\" cai e colide, mas está dentro de outro objeto.", "\"{objeto}\" cai e colide, mas está dentro de outro objeto."]);
    /// `problema.missing_target`
    pub const MISSING_TARGET: Txt = Txt(["{objeto} segue ou olha para um objeto que não existe.", "{objeto} segue ou olha para um objeto que não existe."]);
    /// `problema.no_camera`
    pub const NO_CAMERA: Txt = Txt(["A cena não tem câmera.", "A cena não tem câmera."]);
    /// `problema.many_cameras`
    pub const MANY_CAMERAS: Txt = Txt(["Há mais de uma câmera; só a primeira aparece.", "Há mais de uma câmera; só a primeira aparece."]);
    /// `problema.no_light`
    pub const NO_LIGHT: Txt = Txt(["A cena não tem luz e vai ficar escura.", "A cena não tem luz e vai ficar escura."]);
    /// `problema.mobile_shadows`
    pub const MOBILE_SHADOWS: Txt = Txt(["{n} luzes com sombra deixam o jogo lento no celular.", "{n} luzes com sombra deixam o jogo lento no celular."]);
    /// `problema.joint_body`
    pub const JOINT_BODY: Txt = Txt(["\"{objeto}\" tem junta, mas não tem corpo físico.", "\"{objeto}\" tem junta, mas não tem corpo físico."]);
    /// `problema.joint_self`
    pub const JOINT_SELF: Txt = Txt(["A junta de \"{objeto}\" está presa nele mesmo.", "A junta de \"{objeto}\" está presa nele mesmo."]);
    /// `problema.missing_joint_target`
    pub const MISSING_JOINT_TARGET: Txt = Txt(["A junta de \"{objeto}\" está presa num objeto que não existe.", "A junta de \"{objeto}\" está presa num objeto que não existe."]);
    /// `problema.joint_target_body`
    pub const JOINT_TARGET_BODY: Txt = Txt(["A junta de \"{objeto}\" está presa num objeto sem corpo físico.", "A junta de \"{objeto}\" está presa num objeto sem corpo físico."]);
    /// `problema.joint_static`
    pub const JOINT_STATIC: Txt = Txt(["Nenhum dos dois lados da junta de \"{objeto}\" se mexe.", "Nenhum dos dois lados da junta de \"{objeto}\" se mexe."]);
    /// `problema.joint_axis`
    pub const JOINT_AXIS: Txt = Txt(["O eixo da junta de \"{objeto}\" está zerado.", "O eixo da junta de \"{objeto}\" está zerado."]);
    /// `problema.joint_limits`
    pub const JOINT_LIMITS: Txt = Txt(["Na junta de \"{objeto}\", o limite mínimo é maior que o máximo.", "Na junta de \"{objeto}\", o limite mínimo é maior que o máximo."]);
    /// `problema.joint_value`
    pub const JOINT_VALUE: Txt = Txt(["Há um valor inválido na junta de \"{objeto}\".", "Há um valor inválido na junta de \"{objeto}\"."]);
    /// `problema.vehicle_body`
    pub const VEHICLE_BODY: Txt = Txt(["O carro \"{objeto}\" precisa de corpo físico e colisão.", "O carro \"{objeto}\" precisa de corpo físico e colisão."]);
    /// `problema.vehicle_wheels`
    pub const VEHICLE_WHEELS: Txt = Txt(["O carro \"{objeto}\" tem menos de 2 rodas.", "O carro \"{objeto}\" tem menos de 2 rodas."]);
    /// `problema.vehicle_no_drive`
    pub const VEHICLE_NO_DRIVE: Txt = Txt(["Nenhuma roda do carro \"{objeto}\" recebe o motor.", "Nenhuma roda do carro \"{objeto}\" recebe o motor."]);
    /// `problema.vehicle_value`
    pub const VEHICLE_VALUE: Txt = Txt(["Há um valor inválido no carro \"{objeto}\".", "Há um valor inválido no carro \"{objeto}\"."]);
    /// `problema.missing_wheel`
    pub const MISSING_WHEEL: Txt = Txt(["Uma das rodas do carro \"{objeto}\" não existe.", "Uma das rodas do carro \"{objeto}\" não existe."]);
    /// `problema.wheel_parent`
    pub const WHEEL_PARENT: Txt = Txt(["Uma das rodas não está dentro do carro \"{objeto}\".", "Uma das rodas não está dentro do carro \"{objeto}\"."]);
    /// `problema.fit_without_model`
    pub const FIT_WITHOUT_MODEL: Txt = Txt(["\"{objeto}\" está com Usar o modelo ligado, mas não tem Modelo 3D.", "\"{objeto}\" está com Usar o modelo ligado, mas não tem Modelo 3D."]);
    /// `problema.exact_dynamic`
    pub const EXACT_DYNAMIC: Txt = Txt(["A colisão \"Cada detalhe\" não funciona em \"{objeto}\", que cai e colide.", "A colisão \"Cada detalhe\" não funciona em \"{objeto}\", que cai e colide."]);
    /// `problema.trail_value`
    pub const TRAIL_VALUE: Txt = Txt(["Há um valor inválido no rastro de \"{objeto}\".", "Há um valor inválido no rastro de \"{objeto}\"."]);
    /// `problema.wheel_collider`
    pub const WHEEL_COLLIDER: Txt = Txt(["A roda \"{objeto}\" tem colisão e atrapalha a suspensão.", "A roda \"{objeto}\" tem colisão e atrapalha a suspensão."]);
    /// `problema.desconhecido`
    pub const DESCONHECIDO: Txt = Txt(["{mensagem original}", "{mensagem original}"]);
    /// `problema.audio_distance`
    pub const AUDIO_DISTANCE: Txt = Txt(["Em \"{objeto}\", o som some antes de começar a diminuir.", "In \"{objeto}\", the sound fades out before it starts to get quieter."]);
    /// `problema.audio_format`
    pub const AUDIO_FORMAT: Txt = Txt(["O som de \"{objeto}\" não é .ogg nem .wav.", "The sound in \"{objeto}\" is not .ogg or .wav."]);
    /// `problema.audio_value`
    pub const AUDIO_VALUE: Txt = Txt(["Há um valor inválido no som de \"{objeto}\".", "There is an invalid value in the sound of \"{objeto}\"."]);
    /// `problema.camera_view_value`
    pub const CAMERA_VIEW_VALUE: Txt = Txt(["Há um valor inválido na Câmera na tela de \"{objeto}\".", "There is an invalid value in the Screen camera of \"{objeto}\"."]);
    /// `problema.crowd_templates`
    pub const CROWD_TEMPLATES: Txt = Txt(["A Multidão de \"{objeto}\" não tem moldes.", "The Crowd in \"{objeto}\" has no templates."]);
    /// `problema.crowd_value`
    pub const CROWD_VALUE: Txt = Txt(["Há um valor inválido na Multidão de \"{objeto}\".", "There is an invalid value in the Crowd of \"{objeto}\"."]);
    /// `problema.light_sun_only`
    pub const LIGHT_SUN_ONLY: Txt = Txt(["Hora do dia e Aponta para só valem na luz Sol (\"{objeto}\").", "Time of day and Points at only work on a Sun light (\"{objeto}\")."]);
    /// `problema.light_shafts_value`
    pub const LIGHT_SHAFTS_VALUE: Txt = Txt(["Raios de luz está fora de 0 a 1.", "Light shafts is outside 0 to 1."]);
    /// `problema.light_shafts_no_sun`
    pub const LIGHT_SHAFTS_NO_SUN: Txt = Txt(["Raios de luz não faz nada: a cena não tem um Sol com sombra.", "Light shafts does nothing: the scene has no Sun with shadows."]);
    /// `problema.part_and_model`
    pub const PART_AND_MODEL: Txt = Txt(["\"{objeto}\" é parte de um modelo e também tem Modelo 3D ou Forma 3D, que aparecem por cima.", "\"{objeto}\" is part of a model and also has a 3D model or 3D shape, which shows on top."]);
    /// `problema.part_no_model`
    pub const PART_NO_MODEL: Txt = Txt(["A Parte do modelo de \"{objeto}\" aponta para um objeto sem Modelo 3D.", "The Model part in \"{objeto}\" points to an object with no 3D model."]);
    /// `problema.path_graph_empty`
    pub const PATH_GRAPH_EMPTY: Txt = Txt(["A Rede caminhos de \"{objeto}\" precisa de pelo menos 2 pontos e 1 ligação.", "The Path network in \"{objeto}\" needs at least 2 points and 1 link."]);
    /// `problema.path_graph_link`
    pub const PATH_GRAPH_LINK: Txt = Txt(["Uma ligação da Rede caminhos de \"{objeto}\" usa um ponto que não existe.", "A link in the Path network of \"{objeto}\" uses a point that does not exist."]);
    /// `problema.path_graph_loose`
    pub const PATH_GRAPH_LOOSE: Txt = Txt(["Um ponto da Rede caminhos de \"{objeto}\" não está ligado a nenhum outro.", "A point in the Path network of \"{objeto}\" is not linked to any other."]);
    /// `problema.path_graph_value`
    pub const PATH_GRAPH_VALUE: Txt = Txt(["Há um valor inválido na Rede caminhos de \"{objeto}\".", "There is an invalid value in the Path network of \"{objeto}\"."]);
    /// `problema.sprite_frames`
    pub const SPRITE_FRAMES: Txt = Txt(["Uma animação da Imagem 2D de \"{objeto}\" usa quadros que a imagem não tem.", "An animation in the 2D image of \"{objeto}\" uses frames the image does not have."]);
    /// `problema.sprite_value`
    pub const SPRITE_VALUE: Txt = Txt(["Há um valor inválido na Imagem 2D de \"{objeto}\".", "There is an invalid value in the 2D image of \"{objeto}\"."]);
    /// `problema.style_color`
    pub const STYLE_COLOR: Txt = Txt(["O estilo de \"{objeto}\" usa uma cor que o tema não tem.", "The style of \"{objeto}\" uses a color the theme does not have."]);
    /// `problema.style_file`
    pub const STYLE_FILE: Txt = Txt(["Um arquivo da pasta styles tem um erro.", "A file in the styles folder has an error."]);
    /// `problema.unknown_material`
    pub const UNKNOWN_MATERIAL: Txt = Txt(["\"{objeto}\" usa um material que não existe.", "\"{objeto}\" uses a material that does not exist."]);
    /// `problema.unknown_style`
    pub const UNKNOWN_STYLE: Txt = Txt(["\"{objeto}\" usa um estilo que não existe.", "\"{objeto}\" uses a style that does not exist."]);
    /// `problema.wheel_value`
    pub const WHEEL_VALUE: Txt = Txt(["Há um valor inválido na roda \"{objeto}\".", "There is an invalid value in the wheel \"{objeto}\"."]);
    /// `problema.lightmap_no_uv`
    pub const LIGHTMAP_NO_UV: Txt = Txt(["\"{objeto}\" não pode receber luz calculada e fica com luz em tempo real.", "\"{objeto}\" cannot get calculated lighting, so it keeps real-time lighting."]);
    /// `problema.prefab_broken`
    pub const PREFAB_BROKEN: Txt = Txt(["A cópia \"{objeto}\" não abre: o arquivo de molde sumiu ou está com erro.", "The copy \"{objeto}\" cannot open: its template file is missing or has an error."]);
    /// `problema.model_file_missing`
    pub const MODEL_FILE_MISSING: Txt = Txt(["O modelo de \"{objeto}\" precisa de um arquivo ao lado que não existe (uma textura) e aparece sem ele.", "The model of \"{objeto}\" needs a file next to it that does not exist (a texture) and shows without it."]);
    /// `problema.wrong_arity`
    pub const WRONG_ARITY: Txt = Txt(["O script de \"{objeto}\" chama uma função com o número errado de valores.", "The script of \"{objeto}\" calls a function with the wrong number of values."]);
    /// `problema.unknown_function`
    pub const UNKNOWN_FUNCTION: Txt = Txt(["O script de \"{objeto}\" chama uma função que não existe.", "The script of \"{objeto}\" calls a function that does not exist."]);
    /// `problema.heightmap_missing`
    pub const HEIGHTMAP_MISSING: Txt = Txt(["{objeto} é um terreno sem a imagem de relevo.", "{objeto} is a terrain without a height map."]);
    /// `problema.terrain_value`
    pub const TERRAIN_VALUE: Txt = Txt(["{objeto} tem um tamanho inválido no Terreno.", "{objeto} has an invalid size in Terrain."]);
    /// `problema.terrain_layers`
    pub const TERRAIN_LAYERS: Txt = Txt(["{objeto} tem mais de 4 texturas no Terreno.", "{objeto} has more than 4 textures in Terrain."]);
    /// `problema.terrain_alone`
    pub const TERRAIN_ALONE: Txt = Txt(["{objeto} tem Terreno junto com Forma 3D, Modelo 3D ou Mapa de blocos.", "{objeto} has Terrain together with a 3D Shape, 3D Model or Tile map."]);
    /// `problema.nav_no_ground`
    pub const NAV_NO_GROUND: Txt = Txt(["{objeto} acha caminho, mas não há chão parado com Colisão para andar.", "{objeto} uses Pathfinder, but there is no still ground with Collision to walk on."]);
    /// `problema.lod_without_model`
    pub const LOD_WITHOUT_MODEL: Txt = Txt(["{objeto} tem Versões leves sem Modelo 3D.", "{objeto} has Lighter versions but no 3D Model."]);
    /// `problema.unknown_animation`
    pub const UNKNOWN_ANIMATION: Txt = Txt(["{objeto} pede uma animação que não existe.", "{objeto} asks for an animation that doesn't exist."]);
    /// `problema.tilemap_value`
    pub const TILEMAP_VALUE: Txt = Txt(["{objeto} tem um valor inválido no Mapa de blocos.", "{objeto} has an invalid value in Tile map."]);
    /// `problema.tilemap_letter`
    pub const TILEMAP_LETTER: Txt = Txt(["O mapa de {objeto} usa blocos que a imagem não tem.", "The map of {objeto} uses tiles the image doesn't have."]);
    /// `problema.tilemap_size`
    pub const TILEMAP_SIZE: Txt = Txt(["O mapa de {objeto} é grande demais.", "The map of {objeto} is too big."]);
    /// `problema.tilemap_alone`
    pub const TILEMAP_ALONE: Txt = Txt(["{objeto} tem Mapa de blocos junto com Forma 3D, Imagem 2D ou Modelo 3D.", "{objeto} has a Tile map together with a 3D Shape, 2D Image or 3D Model."]);
    /// `problema.tilemap_collider`
    pub const TILEMAP_COLLIDER: Txt = Txt(["{objeto} já tem colisão no Mapa de blocos.", "{objeto} already gets collision from the Tile map."]);
    /// `problema.net_value`
    pub const NET_VALUE: Txt = Txt(["{objeto} tem um valor inválido em Multijogador.", "{objeto} has an invalid value in Multiplayer."]);
    /// `problema.net_child`
    pub const NET_CHILD: Txt = Txt(["{objeto} é multijogador, mas está dentro de outro objeto e não é compartilhado.", "{objeto} is multiplayer, but it is inside another object and is not shared."]);
    /// `problema.obstacle_collider`
    pub const OBSTACLE_COLLIDER: Txt = Txt(["{objeto} é um obstáculo sem Colisão.", "{objeto} is an obstacle with no collider."]);
    /// `problema.obstacle_value`
    pub const OBSTACLE_VALUE: Txt = Txt(["{objeto} tem Parado por negativo.", "{objeto} has a negative Still for."]);
    /// `problema.nav_value`
    pub const NAV_VALUE: Txt = Txt(["{objeto} tem um valor inválido em Acha caminho.", "{objeto} has an invalid value in Pathfinder."]);
    /// `problema.nav_child`
    pub const NAV_CHILD: Txt = Txt(["{objeto} acha caminho, mas está dentro de outro objeto e não anda.", "{objeto} uses Pathfinder, but it is inside another object and won't move."]);
    /// `problema.nav_static`
    pub const NAV_STATIC: Txt = Txt(["{objeto} acha caminho, mas o Corpo físico está Parado.", "{objeto} uses Pathfinder, but its Physics body is Static."]);
    /// `problema.translation_missing`
    pub const TRANSLATION_MISSING: Txt = Txt(["Falta o texto de {objeto} em algum idioma.", "The text for {objeto} is missing in some language."]);
    /// `problema.translation_unknown_key`
    pub const TRANSLATION_UNKNOWN_KEY: Txt = Txt(["{objeto} usa uma chave de tradução que não existe em nenhum idioma.", "{objeto} uses a translation key that doesn't exist in any language."]);
    /// `problema.shader_error`
    pub const SHADER_ERROR: Txt = Txt(["O shader de \"{objeto}\" tem um erro.", "The shader of \"{objeto}\" has an error."]);
    /// `problema.shader_param`
    pub const SHADER_PARAM: Txt = Txt(["\"{objeto}\" usa um parâmetro que o shader não tem, ou com o tipo errado.", "\"{objeto}\" uses a parameter the shader does not have, or with the wrong type."]);
    /// `problema.shader_no_mesh`
    pub const SHADER_NO_MESH: Txt = Txt(["{objeto} tem Shader do projeto, mas não tem Modelo 3D nem Forma 3D.", "{objeto} has a Project shader but no 3D Model or 3D Shape."]);
    /// `problema.particles_heavy`
    pub const PARTICLES_HEAVY: Txt = Txt(["{objeto} solta partículas demais para o celular.", "{objeto} solta partículas demais para o celular."]);
    /// `problema.rail_points`
    pub const RAIL_POINTS: Txt = Txt(["{objeto} tem um Trilho câmera com menos de 2 pontos.", "{objeto} tem um Trilho câmera com menos de 2 pontos."]);
    /// `problema.rail_duration`
    pub const RAIL_DURATION: Txt = Txt(["{objeto} tem um Trilho câmera com Duração zero.", "{objeto} tem um Trilho câmera com Duração zero."]);
    /// `problema.rig_without_camera`
    pub const RIG_WITHOUT_CAMERA: Txt = Txt(["{objeto} tem Câmera cinema, mas não tem Câmera.", "{objeto} tem Câmera cinema, mas não tem Câmera."]);
    /// `problema.rig_bounds`
    pub const RIG_BOUNDS: Txt = Txt(["Os limites da Câmera cinema de {objeto} estão trocados.", "Os limites da Câmera cinema de {objeto} estão trocados."]);
    /// `problema.virtual_camera_kind`
    pub const VIRTUAL_CAMERA_KIND: Txt = Txt(["A Câmera virtual de {objeto} tem um tipo que não existe ou está sem alvo.", "The Virtual camera of {objeto} has a type that does not exist, or no target."]);
    /// `problema.lens_shift`
    pub const LENS_SHIFT: Txt = Txt(["A câmera de {objeto} move a imagem para fora da tela.", "The camera of {objeto} moves the picture off the screen."]);
    /// `problema.timeline_value`
    pub const TIMELINE_VALUE: Txt = Txt(["{objeto} tem um erro na Linha do tempo.", "{objeto} tem um erro na Linha do tempo."]);
    /// `problema.visual_no_camera`
    pub const VISUAL_NO_CAMERA: Txt = Txt(["{objeto} tem Visual, mas não é uma câmera.", "{objeto} tem Visual, mas não é uma câmera."]);
    /// `problema.visual_value`
    pub const VISUAL_VALUE: Txt = Txt(["{objeto} tem um valor inválido em Visual.", "{objeto} has an invalid value in Visual."]);
    /// `problema.mesh_divisions`
    pub const MESH_DIVISIONS: Txt = Txt(["{objeto} tem um valor inválido em Divisões.", "{objeto} has an invalid value in Divisions."]);
    /// `problema.animator_without_model`
    pub const ANIMATOR_WITHOUT_MODEL: Txt = Txt(["{objeto} tem Animador, mas não tem Modelo 3D.", "{objeto} has an Animator but no 3D model."]);
    /// `problema.animator_value`
    pub const ANIMATOR_VALUE: Txt = Txt(["{objeto} tem um erro no Animador.", "{objeto} has an error in the Animator."]);
    /// `problema.animator_controller`
    pub const ANIMATOR_CONTROLLER: Txt = Txt(["O arquivo do Animador de {objeto} não existe ou tem um erro de escrita.", "The Animator file of {objeto} does not exist or has a typing error."]);
    /// `problema.animation_with_animator`
    pub const ANIMATION_WITH_ANIMATOR: Txt = Txt(["{objeto} tem Animação no Modelo 3D e também Animador; quem escolhe a animação é o Animador.", "{objeto} has an Animation on the 3D model and also an Animator; the Animator picks the animation."]);
    /// `problema.unknown_blend_shape`
    pub const UNKNOWN_BLEND_SHAPE: Txt = Txt(["{objeto} pede uma forma que o modelo não tem.", "{objeto} asks for a shape the model does not have."]);
    /// `problema.blend_shape_without_model`
    pub const BLEND_SHAPE_WITHOUT_MODEL: Txt = Txt(["{objeto} tem Formas na Linha do tempo, mas não tem Modelo 3D.", "{objeto} has Shapes in the Timeline but no 3D model."]);
    /// `problema.blend_shape_weight`
    pub const BLEND_SHAPE_WEIGHT: Txt = Txt(["{objeto} tem uma forma com peso fora de 0 a 1.", "{objeto} has a shape with a weight outside 0 to 1."]);
    /// `problema.materials_no_model`
    pub const MATERIALS_NO_MODEL: Txt = Txt(["{objeto} tem Materiais por parte, mas não tem Modelo 3D nem Forma 3D.", "{objeto} has Materials by part but no 3D Model or 3D Shape."]);
    /// `problema.material_tile_model`
    pub const MATERIAL_TILE_MODEL: Txt = Txt(["{objeto}: Repetir a cada não faz nada num modelo 3D. A imagem fica onde o arquivo do modelo manda.", "{objeto}: Repeat every does nothing on a 3D Model. The image goes where the model's file puts it."]);
    /// `problema.unknown_animation_set`
    pub const UNKNOWN_ANIMATION_SET: Txt = Txt(["{objeto} usa um conjunto de animação que não existe.", "{objeto} uses an animation set that does not exist."]);
    /// `problema.ik_without_model`
    pub const IK_WITHOUT_MODEL: Txt = Txt(["{objeto} tem IK de 2 ossos, mas não tem Modelo 3D.", "{objeto} has 2-bone IK but no 3D Model."]);
    /// `problema.unknown_bone`
    pub const UNKNOWN_BONE: Txt = Txt(["{objeto} pede um osso que o modelo não tem.", "{objeto} asks for a bone the model does not have."]);
    /// `problema.ik_weight`
    pub const IK_WEIGHT: Txt = Txt(["{objeto} tem peso de IK fora de 0 a 1.", "{objeto} has an IK weight outside 0 to 1."]);
    /// `problema.shader_texture`
    pub const SHADER_TEXTURE: Txt = Txt(["O shader de \"{objeto}\" usa uma imagem que não existe.", "The shader of \"{objeto}\" uses an image that doesn't exist."]);
    /// `problema.lightmap_old`
    pub const LIGHTMAP_OLD: Txt = Txt(["A luz calculada ficou velha: o cenário mudou depois do cálculo, ou a Forja passou a calcular melhor.", "The calculated lighting is out of date: the scene changed after it was calculated, or Forja calculates it better now."]);
    /// `problema.lightmap_no_grid`
    pub const LIGHTMAP_NO_GRID: Txt = Txt(["A luz calculada não vale para o que se move: um objeto fica claro mesmo na sombra de um objeto fixo.", "The calculated lighting does not reach what moves: an object stays bright even in the shade of a fixed object."]);
    /// `problema.spring_without_model`
    pub const SPRING_WITHOUT_MODEL: Txt = Txt(["{objeto} tem ossos que balançam, mas não tem Modelo 3D.", "{objeto} has spring bones but no 3D Model."]);
    /// `problema.spring_value`
    pub const SPRING_VALUE: Txt = Txt(["{objeto} tem um valor fora da faixa em Ossos que balançam.", "{objeto} has a value out of range in Spring bones."]);
    /// `problema.bone_attachment_without_model`
    pub const BONE_ATTACHMENT_WITHOUT_MODEL: Txt = Txt(["{objeto} segue um osso, mas o objeto pai não tem Modelo 3D.", "{objeto} follows a bone, but its parent object has no 3D Model."]);
    /// `problema.reverb_value`
    pub const REVERB_VALUE: Txt = Txt(["{objeto} tem um valor fora da faixa na Zona de eco.", "{objeto} has a value out of range in Reverb zone."]);
    /// `problema.doppler_without_far`
    pub const DOPPLER_WITHOUT_FAR: Txt = Txt(["O som de {objeto} tem Doppler, mas não tem lugar (a distância em que some é 0).", "The sound of {objeto} has Doppler but no place (the distance where it fades out is 0)."]);
    /// `problema.scatter_value`
    pub const SCATTER_VALUE: Txt = Txt(["{objeto} tem um valor inválido em Espalhar cópias.", "{objeto} has an invalid value in Scatter copies."]);
    /// `problema.scatter_source`
    pub const SCATTER_SOURCE: Txt = Txt(["{objeto} tem Espalhar cópias, mas nada para copiar.", "{objeto} has Scatter copies, but nothing to copy."]);
    /// `problema.scatter_lod`
    pub const SCATTER_LOD: Txt = Txt(["As cópias de {objeto} não trocam com as Versões leves.", "The copies of {objeto} do not change with Lighter versions."]);
    /// `problema.scatter_collider`
    pub const SCATTER_COLLIDER: Txt = Txt(["As cópias de {objeto} não têm colisão: só um lugar vazio no meio da área barraria.", "The copies of {objeto} have no collision: only an empty place in the middle of the area would block."]);
    /// `problema.scatter_color`
    pub const SCATTER_COLOR: Txt = Txt(["As cópias de {objeto} ficam todas da mesma cor: o shader não lê a cor de cada uma.", "The copies of {objeto} all have the same color: the shader does not read the color of each one."]);
    /// `problema.scatter_no_ground`
    pub const SCATTER_NO_GROUND: Txt = Txt(["As cópias de {objeto} não acham chão, e nenhuma aparece.", "The copies of {objeto} find no ground, so none shows."]);
}

pub mod problemas {
    use super::Txt;
    /// `problemas.titulo`
    pub const TITULO: Txt = Txt(["Problemas", "Problems"]);
    /// `problemas.nenhum`
    pub const NENHUM: Txt = Txt(["Nenhum problema nesta cena", "No problems in this scene"]);
    /// `problemas.vazio.texto`
    pub const VAZIO_TEXTO: Txt = Txt(["Tudo certo para jogar e gerar o app.", "All set to play and build the app."]);
    /// `problemas.mostrar`
    pub const MOSTRAR: Txt = Txt(["Mostrar", "Show"]);
    /// `problemas.arquivo_linha`
    pub const ARQUIVO_LINHA: Txt = Txt(["{arquivo}, linha {linha}", "{arquivo}, line {linha}"]);
    /// `problemas.conserto`
    pub const CONSERTO: Txt = Txt(["Conserto:", "Fix:"]);
    /// `problemas.abrir_dados`
    pub const ABRIR_DADOS: Txt = Txt(["Abrir o arquivo nesta linha", "Open the file at this line"]);
}

pub mod proj {
    use super::Txt;
    /// `proj.titulo`
    pub const TITULO: Txt = Txt(["Configurações do projeto", "Configurações do projeto"]);
    /// `proj.nome`
    pub const NOME: Txt = Txt(["Nome do jogo", "Nome do jogo"]);
    /// `proj.id_pacote`
    pub const ID_PACOTE: Txt = Txt(["Id do pacote", "Id do pacote"]);
    /// `proj.id_pacote.dica`
    pub const ID_PACOTE_DICA: Txt = Txt(["Identifica o jogo nas lojas. Ex.: com.estudio.jogo", "Identifica o jogo nas lojas. Ex.: com.estudio.jogo"]);
    /// `proj.versao`
    pub const VERSAO: Txt = Txt(["Versão", "Versão"]);
    /// `proj.orientacao`
    pub const ORIENTACAO: Txt = Txt(["Orientação da tela", "Orientação da tela"]);
    /// `proj.cena_inicial`
    pub const CENA_INICIAL: Txt = Txt(["Cena inicial", "Cena inicial"]);
    /// `proj.icone`
    pub const ICONE: Txt = Txt(["Ícone do app", "Ícone do app"]);
    /// `proj.icone.dica`
    pub const ICONE_DICA: Txt = Txt(["PNG quadrado, 1024 × 1024, sem transparência", "PNG quadrado, 1024 × 1024, sem transparência"]);
    /// `proj.nav.grupo_projeto`
    pub const NAV_GRUPO_PROJETO: Txt = Txt(["Projeto", "Projeto"]);
    /// `proj.nav.grupo_lojas`
    pub const NAV_GRUPO_LOJAS: Txt = Txt(["Lojas", "Lojas"]);
    /// `proj.nav.grupo_servicos`
    pub const NAV_GRUPO_SERVICOS: Txt = Txt(["Serviços", "Serviços"]);
    /// `proj.nav.geral`
    pub const NAV_GERAL: Txt = Txt(["Geral", "Geral"]);
    /// `proj.nav.android`
    pub const NAV_ANDROID: Txt = Txt(["Android", "Android"]);
    /// `proj.nav.iphone`
    pub const NAV_IPHONE: Txt = Txt(["iPhone", "iPhone"]);
    /// `proj.nav.assinatura`
    pub const NAV_ASSINATURA: Txt = Txt(["Assinatura", "Assinatura"]);
    /// `proj.nav.firebase`
    pub const NAV_FIREBASE: Txt = Txt(["Firebase", "Firebase"]);
    /// `proj.nav.anuncios`
    pub const NAV_ANUNCIOS: Txt = Txt(["Anúncios", "Anúncios"]);
    /// `proj.nav.compras`
    pub const NAV_COMPRAS: Txt = Txt(["Compras", "Compras"]);
    /// `proj.nav.notificacoes`
    pub const NAV_NOTIFICACOES: Txt = Txt(["Notificações", "Notificações"]);
    /// `proj.nav.login`
    pub const NAV_LOGIN: Txt = Txt(["Login", "Login"]);
    /// `proj.android.versao_minima`
    pub const ANDROID_VERSAO_MINIMA: Txt = Txt(["Versão mínima do Android", "Versão mínima do Android"]);
    /// `proj.android.versao_minima.dica`
    pub const ANDROID_VERSAO_MINIMA_DICA: Txt = Txt(["Celulares com Android mais antigo não conseguem instalar o jogo. 26 = Android 8.", "Celulares com Android mais antigo não conseguem instalar o jogo. 26 = Android 8."]);
    /// `proj.android.tela_ligada`
    pub const ANDROID_TELA_LIGADA: Txt = Txt(["Manter a tela ligada", "Manter a tela ligada"]);
    /// `proj.android.tela_ligada.dica`
    pub const ANDROID_TELA_LIGADA_DICA: Txt = Txt(["A tela não apaga sozinha enquanto o jogo está aberto.", "A tela não apaga sozinha enquanto o jogo está aberto."]);
    /// `proj.ios.versao_minima`
    pub const IOS_VERSAO_MINIMA: Txt = Txt(["Versão mínima do iOS", "Versão mínima do iOS"]);
    /// `proj.ios.versao_minima.dica`
    pub const IOS_VERSAO_MINIMA_DICA: Txt = Txt(["iPhones com iOS mais antigo não conseguem instalar o jogo.", "iPhones com iOS mais antigo não conseguem instalar o jogo."]);
    /// `proj.ios.aparelhos`
    pub const IOS_APARELHOS: Txt = Txt(["Aparelhos", "Aparelhos"]);
    /// `proj.ios.esconder_barra`
    pub const IOS_ESCONDER_BARRA: Txt = Txt(["Esconder a barra de status", "Esconder a barra de status"]);
    /// `proj.assinatura`
    pub const ASSINATURA: Txt = Txt(["Assinatura", "Assinatura"]);
    /// `proj.assinatura.dica`
    pub const ASSINATURA_DICA: Txt = Txt(["Necessária para gerar o app para as lojas e para aparelhos de verdade.", "Necessária para gerar o app para as lojas e para aparelhos de verdade."]);
    /// `proj.assinatura.android_chave`
    pub const ASSINATURA_ANDROID_CHAVE: Txt = Txt(["Chave de envio do Android", "Chave de envio do Android"]);
    /// `proj.assinatura.android_alias`
    pub const ASSINATURA_ANDROID_ALIAS: Txt = Txt(["Alias da chave", "Alias da chave"]);
    /// `proj.assinatura.android_senha`
    pub const ASSINATURA_ANDROID_SENHA: Txt = Txt(["Senha da chave", "Senha da chave"]);
    /// `proj.assinatura.senha_guardada`
    pub const ASSINATURA_SENHA_GUARDADA: Txt = Txt(["Senha guardada nas Chaves do macOS", "Senha guardada nas Chaves do macOS"]);
    /// `proj.assinatura.senha_falta`
    pub const ASSINATURA_SENHA_FALTA: Txt = Txt(["Nenhuma senha guardada", "Nenhuma senha guardada"]);
    /// `proj.assinatura.android_senha_dica`
    pub const ASSINATURA_ANDROID_SENHA_DICA: Txt = Txt(["A senha fica guardada nas Chaves do macOS, não no projeto.", "A senha fica guardada nas Chaves do macOS, não no projeto."]);
    /// `proj.assinatura.so_neste_mac`
    pub const ASSINATURA_SO_NESTE_MAC: Txt = Txt(["Os caminhos das chaves ficam só neste Mac. Em outro computador, informe de novo.", "Os caminhos das chaves ficam só neste Mac. Em outro computador, informe de novo."]);
    /// `proj.assinatura.jks_dentro_do_projeto`
    pub const ASSINATURA_JKS_DENTRO_DO_PROJETO: Txt = Txt(["A chave não pode ficar dentro da pasta do jogo, que vai para o GitHub. Mova o arquivo para fora e escolha de novo.", "A chave não pode ficar dentro da pasta do jogo, que vai para o GitHub. Mova o arquivo para fora e escolha de novo."]);
    /// `proj.assinatura.apple_time`
    pub const ASSINATURA_APPLE_TIME: Txt = Txt(["Time da Apple (Team ID)", "Time da Apple (Team ID)"]);
    /// `proj.assinatura.apple_envio`
    pub const ASSINATURA_APPLE_ENVIO: Txt = Txt(["Envio ao TestFlight", "Envio ao TestFlight"]);
    /// `proj.assinatura.apple_chave`
    pub const ASSINATURA_APPLE_CHAVE: Txt = Txt(["Chave da API (.p8)", "Chave da API (.p8)"]);
    /// `proj.assinatura.apple_issuer`
    pub const ASSINATURA_APPLE_ISSUER: Txt = Txt(["Issuer ID", "Issuer ID"]);
    /// `proj.assinatura.apple_key_id`
    pub const ASSINATURA_APPLE_KEY_ID: Txt = Txt(["Key ID", "Key ID"]);
    /// `proj.assinatura.fora_do_projeto`
    pub const ASSINATURA_FORA_DO_PROJETO: Txt = Txt(["Guarde este arquivo fora da pasta do jogo.", "Guarde este arquivo fora da pasta do jogo."]);
}

pub mod publicar {
    use super::Txt;
    /// `publicar.titulo`
    pub const TITULO: Txt = Txt(["Publicar", "Publish"]);
    /// `publicar.servidor_teste`
    pub const SERVIDOR_TESTE: Txt = Txt(["Servidor de teste", "Test server"]);
    /// `publicar.conferir`
    pub const CONFERIR: Txt = Txt(["Conferir lojas", "Check stores"]);
    /// `publicar.conferido_ha`
    pub const CONFERIDO_HA: Txt = Txt(["Conferido há {tempo}", "Checked {tempo} ago"]);
    /// `publicar.revisar_enviar`
    pub const REVISAR_ENVIAR: Txt = Txt(["Revisar e enviar…", "Review and send…"]);
    /// `publicar.motivo.conectar`
    pub const MOTIVO_CONECTAR: Txt = Txt(["Conecte uma loja primeiro", "Connect a store first"]);
    /// `publicar.motivo.problemas`
    pub const MOTIVO_PROBLEMAS: Txt = Txt(["Corrija {n} problemas primeiro", "Fix {n} problems first"]);
    /// `publicar.motivo.nada`
    pub const MOTIVO_NADA: Txt = Txt(["Nada para enviar", "Nothing to send"]);
    /// `publicar.nav.visao`
    pub const NAV_VISAO: Txt = Txt(["Visão geral", "Overview"]);
    /// `publicar.nav.textos`
    pub const NAV_TEXTOS: Txt = Txt(["Textos", "Texts"]);
    /// `publicar.nav.capturas`
    pub const NAV_CAPTURAS: Txt = Txt(["Capturas de tela", "Screenshots"]);
    /// `publicar.nav.formularios`
    pub const NAV_FORMULARIOS: Txt = Txt(["Formulários", "Forms"]);
    /// `publicar.nav.versao`
    pub const NAV_VERSAO: Txt = Txt(["Versão e faixa", "Version & track"]);
    /// `publicar.nav.mudancas`
    pub const NAV_MUDANCAS: Txt = Txt(["Mudanças", "Changes"]);
    /// `publicar.nav.envios`
    pub const NAV_ENVIOS: Txt = Txt(["Últimos envios", "Recent sends"]);
    /// `publicar.loja.nao_conectada`
    pub const LOJA_NAO_CONECTADA: Txt = Txt(["Não conectada", "Not connected"]);
    /// `publicar.loja.conectada`
    pub const LOJA_CONECTADA: Txt = Txt(["Conectada", "Connected"]);
    /// `publicar.loja.conectar`
    pub const LOJA_CONECTAR: Txt = Txt(["Conectar…", "Connect…"]);
    /// `publicar.loja.app_nao_existe`
    pub const LOJA_APP_NAO_EXISTE: Txt = Txt(["O app {pacote} ainda não existe na {loja}.", "The app {pacote} does not exist in {loja} yet."]);
    /// `publicar.loja.criar_no_site`
    pub const LOJA_CRIAR_NO_SITE: Txt = Txt(["Só você pode criá-lo, no site da loja. Depois confira de novo.", "Only you can create it, on the store site. Then check again."]);
    /// `publicar.loja.chave_recusada`
    pub const LOJA_CHAVE_RECUSADA: Txt = Txt(["A {loja} recusou a chave salva. Ela pode ter sido apagada. Conecte de novo.", "{loja} refused the saved key. It may have been removed. Connect again."]);
    /// `publicar.loja.sem_internet`
    pub const LOJA_SEM_INTERNET: Txt = Txt(["Sem internet. Mostrando o que o Forja viu às {hora}.", "No internet. Showing what Forja saw at {hora}."]);
    /// `publicar.conectar.escolher_chave`
    pub const CONECTAR_ESCOLHER_CHAVE: Txt = Txt(["Escolher o arquivo da chave…", "Choose the key file…"]);
    /// `publicar.conectar.ok`
    pub const CONECTAR_OK: Txt = Txt(["Conectado. O Forja guardou a chave nas Chaves do Mac. Pode apagar o arquivo baixado.", "Connected. Forja saved the key in the Mac Keychain. You can delete the downloaded file."]);
    /// `publicar.salvo_chaves`
    pub const SALVO_CHAVES: Txt = Txt(["Guardado nas Chaves do Mac", "Saved in the Keychain"]);
    /// `publicar.trocar`
    pub const TROCAR: Txt = Txt(["Trocar…", "Replace…"]);
    /// `publicar.pronto.titulo`
    pub const PRONTO_TITULO: Txt = Txt(["Pronto para enviar?", "Ready to send?"]);
    /// `publicar.campo.longo`
    pub const CAMPO_LONGO: Txt = Txt(["Longo demais para a {loja}: {n} de {max} caracteres. Corte {resto}.", "Too long for {loja}: {n} of {max} characters. Cut {resto}."]);
    /// `publicar.campo.longo_bytes`
    pub const CAMPO_LONGO_BYTES: Txt = Txt(["Longo demais para a App Store: {n} de {max} bytes (letras com acento contam 2). Corte {resto}.", "Too long for the App Store: {n} of {max} bytes (accented letters count 2). Cut {resto}."]);
    /// `publicar.campo.falta`
    pub const CAMPO_FALTA: Txt = Txt(["Falta. A loja vai mostrar o texto em {idioma}.", "Missing. The store will show the {idioma} text."]);
    /// `publicar.copiar_de`
    pub const COPIAR_DE: Txt = Txt(["Copiar de {idioma}", "Copy from {idioma}"]);
    /// `publicar.mesmas_capturas`
    pub const MESMAS_CAPTURAS: Txt = Txt(["Mesmas capturas em todos os idiomas", "Same screenshots for every language"]);
    /// `publicar.captura.tamanho_errado`
    pub const CAPTURA_TAMANHO_ERRADO: Txt = Txt(["{atual}. Este espaço precisa de {certo}.", "{atual}. This slot needs {certo}."]);
    /// `publicar.captura.jogando`
    pub const CAPTURA_JOGANDO: Txt = Txt(["Capturar jogando…", "Capture by playing…"]);
    /// `publicar.captura.nova`
    pub const CAPTURA_NOVA: Txt = Txt(["Nova", "New"]);
    /// `publicar.captura.cru_nota`
    pub const CAPTURA_CRU_NOTA: Txt = Txt(["O Forja salva as telas cruas do jogo. A sua IA monta as imagens da loja a partir delas.", "Forja saves the raw game screens. Your AI makes the store images from them."]);
    /// `publicar.captura.cru_salvas`
    pub const CAPTURA_CRU_SALVAS: Txt = Txt(["{n} capturas cruas salvas. Peça à sua IA para montar as imagens da loja a partir delas.", "{n} raw screenshots saved. Ask your AI to make the store images from them."]);
    /// `publicar.captura.cru_linha`
    pub const CAPTURA_CRU_LINHA: Txt = Txt(["{n} capturas cruas para a sua IA", "{n} raw screenshots for your AI"]);
    /// `publicar.mostrar_pasta`
    pub const MOSTRAR_PASTA: Txt = Txt(["Mostrar pasta", "Show folder"]);
    /// `publicar.trilha.producao_alcance`
    pub const TRILHA_PRODUCAO_ALCANCE: Txt = Txt(["Liberar para", "Release to"]);
    /// `publicar.trilha.alcance_dica`
    pub const TRILHA_ALCANCE_DICA: Txt = Txt(["Você pode aumentar depois ou parar. Quem já recebeu fica com esta versão.", "You can raise it later or stop it. Players who already got it keep this version."]);
    /// `publicar.build.ja_usado`
    pub const BUILD_JA_USADO: Txt = Txt(["O build {n} já foi enviado à {loja}. Cada envio precisa de um número novo.", "Build {n} was already sent to {loja}. Every send needs a new number."]);
    /// `publicar.build.subir_para`
    pub const BUILD_SUBIR_PARA: Txt = Txt(["Subir para {n}", "Raise to {n}"]);
    /// `publicar.mudancas.comparado_ha`
    pub const MUDANCAS_COMPARADO_HA: Txt = Txt(["Comparado há {tempo}", "Compared {tempo} ago"]);
    /// `publicar.mudancas.comparar`
    pub const MUDANCAS_COMPARAR: Txt = Txt(["Comparar de novo", "Compare again"]);
    /// `publicar.mudancas.vazio`
    pub const MUDANCAS_VAZIO: Txt = Txt(["As lojas já estão iguais ao seu projeto.", "The stores already match your project."]);
    /// `publicar.publico`
    pub const PUBLICO: Txt = Txt(["público", "public"]);
    /// `publicar.confirmar.titulo`
    pub const CONFIRMAR_TITULO: Txt = Txt(["Enviar para as lojas?", "Send to the stores?"]);
    /// `publicar.confirmar.sem_volta`
    pub const CONFIRMAR_SEM_VOLTA: Txt = Txt(["Isto não tem volta", "This cannot be taken back"]);
    /// `publicar.confirmar.marcar`
    pub const CONFIRMAR_MARCAR: Txt = Txt(["Conferi as mudanças. Pessoas reais vão ver os passos públicos.", "I checked the changes. Real people will see the public steps."]);
    /// `publicar.confirmar.enviar`
    pub const CONFIRMAR_ENVIAR: Txt = Txt(["Enviar {n} mudanças", "Send {n} changes"]);
    /// `publicar.confirmar.enviar_teste`
    pub const CONFIRMAR_ENVIAR_TESTE: Txt = Txt(["Enviar ao servidor de teste", "Send to the test server"]);
    /// `publicar.confirmar.mudou`
    pub const CONFIRMAR_MUDOU: Txt = Txt(["Seus arquivos mudaram depois desta comparação. Compare de novo para enviar.", "Your files changed after this comparison. Compare again to send."]);
    /// `publicar.enviando`
    pub const ENVIANDO: Txt = Txt(["Enviando para as lojas · {i} de {n}", "Sending to the stores · {i} of {n}"]);
    /// `publicar.parar_depois`
    pub const PARAR_DEPOIS: Txt = Txt(["Parar depois deste passo", "Stop after this step"]);
    /// `publicar.fim.ok`
    pub const FIM_OK: Txt = Txt(["Enviado", "Sent"]);
    /// `publicar.fim.parcial`
    pub const FIM_PARCIAL: Txt = Txt(["Enviadas {i} de {n}", "Sent {i} of {n}"]);
    /// `publicar.fim.nada`
    pub const FIM_NADA: Txt = Txt(["Nada foi enviado", "Nothing was sent"]);
    /// `publicar.fim.resto_ok`
    pub const FIM_RESTO_OK: Txt = Txt(["As outras mudanças foram enviadas. Nada mais mudou na loja.", "The other changes were sent. Nothing else changed in the store."]);
    /// `publicar.reenviar`
    pub const REENVIAR: Txt = Txt(["Enviar de novo as que falharam…", "Send the failed ones again…"]);
    /// `publicar.ia.pede`
    pub const IA_PEDE: Txt = Txt(["A IA quer enviar {n} mudanças para as lojas", "The AI wants to send {n} changes to the stores"]);
    /// `publicar.ia.pedido`
    pub const IA_PEDIDO: Txt = Txt(["Pedido pela IA", "Asked by the AI"]);
    /// `publicar.ia.nao_enviar`
    pub const IA_NAO_ENVIAR: Txt = Txt(["Não enviar", "Don't send"]);
    /// `publicar.envios.vazio`
    pub const ENVIOS_VAZIO: Txt = Txt(["Nenhum envio ainda", "No sends yet"]);
    /// `publicar.campo.nome`
    pub const CAMPO_NOME: Txt = Txt(["Nome do app", "App name"]);
    /// `publicar.campo.subtitulo`
    pub const CAMPO_SUBTITULO: Txt = Txt(["Subtítulo", "Subtitle"]);
    /// `publicar.campo.palavras`
    pub const CAMPO_PALAVRAS: Txt = Txt(["Palavras-chave", "Keywords"]);
    /// `publicar.campo.desc_curta`
    pub const CAMPO_DESC_CURTA: Txt = Txt(["Descrição curta", "Short description"]);
    /// `publicar.campo.desc_completa`
    pub const CAMPO_DESC_COMPLETA: Txt = Txt(["Descrição completa", "Full description"]);
    /// `publicar.campo.promo`
    pub const CAMPO_PROMO: Txt = Txt(["Texto promocional", "Promotional text"]);
    /// `publicar.campo.novidades`
    pub const CAMPO_NOVIDADES: Txt = Txt(["Novidades desta versão", "What's new"]);
    /// `publicar.campo.url_suporte`
    pub const CAMPO_URL_SUPORTE: Txt = Txt(["Link de suporte", "Support URL"]);
    /// `publicar.campo.url_marketing`
    pub const CAMPO_URL_MARKETING: Txt = Txt(["Link do site", "Marketing URL"]);
    /// `publicar.campo.url_privacidade`
    pub const CAMPO_URL_PRIVACIDADE: Txt = Txt(["Link da política de privacidade", "Privacy policy URL"]);
    /// `publicar.form.idade`
    pub const FORM_IDADE: Txt = Txt(["Classificação etária", "Age rating"]);
    /// `publicar.form.privacidade`
    pub const FORM_PRIVACIDADE: Txt = Txt(["Dados e privacidade", "Data safety and privacy"]);
    /// `publicar.form.anuncios`
    pub const FORM_ANUNCIOS: Txt = Txt(["Anúncios no jogo", "Ads in the game"]);
    /// `publicar.form.publico_alvo`
    pub const FORM_PUBLICO_ALVO: Txt = Txt(["Público-alvo", "Target audience"]);
    /// `publicar.form.cripto`
    pub const FORM_CRIPTO: Txt = Txt(["Criptografia (exportação)", "Encryption (export compliance)"]);
    /// `publicar.form.revisao`
    pub const FORM_REVISAO: Txt = Txt(["Informações para a revisão da Apple", "Review information for Apple"]);
    /// `publicar.form.do_projeto`
    pub const FORM_DO_PROJETO: Txt = Txt(["Do seu projeto", "From your project"]);
    /// `publicar.form.respondido`
    pub const FORM_RESPONDIDO: Txt = Txt(["Respondido {n} de {total}", "Answered {n} of {total}"]);
    /// `publicar.form.nao_respondido`
    pub const FORM_NAO_RESPONDIDO: Txt = Txt(["Não respondido", "Not answered"]);
    /// `publicar.form.mudou`
    pub const FORM_MUDOU: Txt = Txt(["Mudou desde o último envio", "Changed since the last send"]);
    /// `publicar.form.responder`
    pub const FORM_RESPONDER: Txt = Txt(["Responder…", "Answer…"]);
    /// `publicar.form.revisar`
    pub const FORM_REVISAR: Txt = Txt(["Revisar…", "Review…"]);
    /// `publicar.form.por_que`
    pub const FORM_POR_QUE: Txt = Txt(["Por que a loja pergunta", "Why the store asks"]);
    /// `publicar.form.so_voce`
    pub const FORM_SO_VOCE: Txt = Txt(["Só você pode responder. O Forja não escolhe por você.", "Only you can answer. Forja does not choose for you."]);
    /// `publicar.form.so_no_site`
    pub const FORM_SO_NO_SITE: Txt = Txt(["Só no site da loja", "Only on the store site"]);
    /// `publicar.form.so_no_site_dica`
    pub const FORM_SO_NO_SITE_DICA: Txt = Txt(["Abra o site, responda com as respostas abaixo e volte para marcar como feito.", "Open the site, answer with the answers below and come back to mark it done."]);
    /// `publicar.form.feito_no_site`
    pub const FORM_FEITO_NO_SITE: Txt = Txt(["Já fiz no site", "I did it on the site"]);
    /// `publicar.resposta.nao`
    pub const RESPOSTA_NAO: Txt = Txt(["Não tem", "None"]);
    /// `publicar.resposta.as_vezes`
    pub const RESPOSTA_AS_VEZES: Txt = Txt(["Às vezes", "Infrequent"]);
    /// `publicar.resposta.frequente`
    pub const RESPOSTA_FREQUENTE: Txt = Txt(["Com frequência", "Frequent"]);
    /// `publicar.idade.advertising`
    pub const IDADE_ADVERTISING: Txt = Txt(["Anúncios", "Advertising"]);
    /// `publicar.idade.alcohol`
    pub const IDADE_ALCOHOL: Txt = Txt(["Álcool, tabaco ou drogas", "Alcohol, tobacco or drugs"]);
    /// `publicar.idade.contests`
    pub const IDADE_CONTESTS: Txt = Txt(["Concursos", "Contests"]);
    /// `publicar.idade.gambling`
    pub const IDADE_GAMBLING: Txt = Txt(["Apostas com dinheiro", "Gambling"]);
    /// `publicar.idade.gambling_simulated`
    pub const IDADE_GAMBLING_SIMULATED: Txt = Txt(["Apostas de mentira", "Simulated gambling"]);
    /// `publicar.idade.weapons`
    pub const IDADE_WEAPONS: Txt = Txt(["Armas", "Guns or other weapons"]);
    /// `publicar.idade.health`
    pub const IDADE_HEALTH: Txt = Txt(["Saúde e bem-estar", "Health or wellness topics"]);
    /// `publicar.idade.loot_box`
    pub const IDADE_LOOT_BOX: Txt = Txt(["Caixas de prêmio pagas (loot box)", "Loot boxes"]);
    /// `publicar.idade.medical`
    pub const IDADE_MEDICAL: Txt = Txt(["Informação médica", "Medical or treatment information"]);
    /// `publicar.idade.messaging`
    pub const IDADE_MESSAGING: Txt = Txt(["Mensagens e chat", "Messaging and chat"]);
    /// `publicar.idade.parental`
    pub const IDADE_PARENTAL: Txt = Txt(["Controle dos pais", "Parental controls"]);
    /// `publicar.idade.age_assurance`
    pub const IDADE_AGE_ASSURANCE: Txt = Txt(["Confirmação de idade", "Age assurance"]);
    /// `publicar.idade.profanity`
    pub const IDADE_PROFANITY: Txt = Txt(["Palavrões ou humor grosseiro", "Profanity or crude humor"]);
    /// `publicar.idade.sexual`
    pub const IDADE_SEXUAL: Txt = Txt(["Conteúdo sexual ou nudez", "Sexual content or nudity"]);
    /// `publicar.idade.sexual_graphic`
    pub const IDADE_SEXUAL_GRAPHIC: Txt = Txt(["Conteúdo sexual explícito", "Graphic sexual content and nudity"]);
    /// `publicar.idade.social`
    pub const IDADE_SOCIAL: Txt = Txt(["Rede social", "Social media"]);
    /// `publicar.idade.location`
    pub const IDADE_LOCATION: Txt = Txt(["Compartilha a localização", "Shared location"]);
    /// `publicar.idade.dating`
    pub const IDADE_DATING: Txt = Txt(["Namoro e relacionamentos", "Dating and relationships"]);
    /// `publicar.idade.horror`
    pub const IDADE_HORROR: Txt = Txt(["Terror ou medo", "Horror or fear themes"]);
    /// `publicar.idade.mature`
    pub const IDADE_MATURE: Txt = Txt(["Temas adultos ou sugestivos", "Mature or suggestive themes"]);
    /// `publicar.idade.web`
    pub const IDADE_WEB: Txt = Txt(["Acesso livre à internet", "Unrestricted web access"]);
    /// `publicar.idade.ugc`
    pub const IDADE_UGC: Txt = Txt(["Conteúdo criado por jogadores", "User-generated content"]);
    /// `publicar.idade.violence_cartoon`
    pub const IDADE_VIOLENCE_CARTOON: Txt = Txt(["Violência de desenho ou fantasia", "Cartoon or fantasy violence"]);
    /// `publicar.idade.violence_realistic`
    pub const IDADE_VIOLENCE_REALISTIC: Txt = Txt(["Violência realista", "Realistic violence"]);
    /// `publicar.idade.violence_graphic`
    pub const IDADE_VIOLENCE_GRAPHIC: Txt = Txt(["Violência realista intensa ou prolongada", "Prolonged graphic or sadistic realistic violence"]);
    /// `publicar.cripto.usa`
    pub const CRIPTO_USA: Txt = Txt(["O jogo usa criptografia?", "Does the game use encryption?"]);
    /// `publicar.cripto.usa_dica`
    pub const CRIPTO_USA_DICA: Txt = Txt(["Conexões HTTPS também contam. Na dúvida, abra Por que a loja pergunta.", "HTTPS connections count too. If unsure, open Why the store asks."]);
    /// `publicar.cripto.isenta`
    pub const CRIPTO_ISENTA: Txt = Txt(["Ela é isenta (só HTTPS e a criptografia padrão do sistema)?", "Is it exempt (only HTTPS and the system's standard encryption)?"]);
    /// `publicar.anuncios.tem`
    pub const ANUNCIOS_TEM: Txt = Txt(["O jogo mostra anúncios?", "Does the game show ads?"]);
    /// `publicar.anuncios.tem_dica`
    pub const ANUNCIOS_TEM_DICA: Txt = Txt(["Conta também anúncio de SDK, banner e vídeo com recompensa.", "Ads from SDKs, banners and rewarded videos count too."]);
    /// `publicar.anuncios.rastreio`
    pub const ANUNCIOS_RASTREIO: Txt = Txt(["Usa dados do jogador para anúncios de outras empresas (rastreamento)?", "Does it use player data for other companies' ads (tracking)?"]);
    /// `publicar.publico_alvo.idades`
    pub const PUBLICO_ALVO_IDADES: Txt = Txt(["Para quais idades é o jogo?", "Which ages is the game for?"]);
    /// `publicar.publico_alvo.criancas`
    pub const PUBLICO_ALVO_CRIANCAS: Txt = Txt(["O jogo pode atrair crianças?", "Could the game appeal to children?"]);
    /// `publicar.revisao.contato`
    pub const REVISAO_CONTATO: Txt = Txt(["Contato para a revisão", "Contact for the review"]);
    /// `publicar.revisao.telefone_dica`
    pub const REVISAO_TELEFONE_DICA: Txt = Txt(["Com + e o código do país, como +55 11 90000-0000.", "With + and the country code, like +1 555 010 0000."]);
    /// `publicar.revisao.conta_demo`
    pub const REVISAO_CONTA_DEMO: Txt = Txt(["A revisão precisa de uma conta para entrar no jogo?", "Does the review need an account to get into the game?"]);
    /// `publicar.revisao.usuario`
    pub const REVISAO_USUARIO: Txt = Txt(["Usuário de teste", "Test user"]);
    /// `publicar.revisao.senha`
    pub const REVISAO_SENHA: Txt = Txt(["Senha de teste", "Test password"]);
    /// `publicar.revisao.senha_dica`
    pub const REVISAO_SENHA_DICA: Txt = Txt(["Fica nas Chaves do Mac, nunca no projeto.", "Kept in the Mac Keychain, never in the project."]);
    /// `publicar.revisao.notas`
    pub const REVISAO_NOTAS: Txt = Txt(["Notas para a revisão", "Notes for App Review"]);
}

pub mod servicos {
    use super::Txt;
    /// `servicos.titulo`
    pub const TITULO: Txt = Txt(["Serviços", "Serviços"]);
    /// `servicos.dica`
    pub const DICA: Txt = Txt(["Firebase, anúncios, compras, notificações e login. Sem configurar, tudo funciona em modo teste.", "Firebase, anúncios, compras, notificações e login. Sem configurar, tudo funciona em modo teste."]);
    /// `servicos.estado.desligado`
    pub const ESTADO_DESLIGADO: Txt = Txt(["Desligado", "Desligado"]);
    /// `servicos.estado.teste`
    pub const ESTADO_TESTE: Txt = Txt(["Modo teste", "Modo teste"]);
    /// `servicos.estado.pronto`
    pub const ESTADO_PRONTO: Txt = Txt(["Pronto", "Pronto"]);
    /// `servicos.estado.falta`
    pub const ESTADO_FALTA: Txt = Txt(["Falta configurar", "Falta configurar"]);
    /// `servicos.ver_guia`
    pub const VER_GUIA: Txt = Txt(["Ver o passo a passo", "Ver o passo a passo"]);
    /// `servicos.firebase`
    pub const FIREBASE: Txt = Txt(["Firebase", "Firebase"]);
    /// `servicos.firebase.arquivo_android`
    pub const FIREBASE_ARQUIVO_ANDROID: Txt = Txt(["Arquivo do Android (google-services.json)", "Arquivo do Android (google-services.json)"]);
    /// `servicos.firebase.arquivo_ios`
    pub const FIREBASE_ARQUIVO_IOS: Txt = Txt(["Arquivo do iPhone (GoogleService-Info.plist)", "Arquivo do iPhone (GoogleService-Info.plist)"]);
    /// `servicos.analytics`
    pub const ANALYTICS: Txt = Txt(["Analytics", "Analytics"]);
    /// `servicos.analytics.dica`
    pub const ANALYTICS_DICA: Txt = Txt(["Mostra no Firebase o que os jogadores fazem: fases, compras e anúncios.", "Mostra no Firebase o que os jogadores fazem: fases, compras e anúncios."]);
    /// `servicos.crashlytics`
    pub const CRASHLYTICS: Txt = Txt(["Relatório de travamentos", "Relatório de travamentos"]);
    /// `servicos.crashlytics.dica`
    pub const CRASHLYTICS_DICA: Txt = Txt(["Avisa quando e onde o jogo trava no celular.", "Avisa quando e onde o jogo trava no celular."]);
    /// `servicos.remote`
    pub const REMOTE: Txt = Txt(["Valores remotos", "Valores remotos"]);
    /// `servicos.remote.dica`
    pub const REMOTE_DICA: Txt = Txt(["Mude valores do jogo pelo Firebase, sem publicar versão nova.", "Mude valores do jogo pelo Firebase, sem publicar versão nova."]);
    /// `servicos.remote.padroes`
    pub const REMOTE_PADROES: Txt = Txt(["Valores padrão", "Valores padrão"]);
    /// `servicos.remote.add`
    pub const REMOTE_ADD: Txt = Txt(["Adicionar valor", "Adicionar valor"]);
    /// `servicos.push`
    pub const PUSH: Txt = Txt(["Notificações", "Notificações"]);
    /// `servicos.push.local`
    pub const PUSH_LOCAL: Txt = Txt(["Notificações agendadas pelo jogo", "Notificações agendadas pelo jogo"]);
    /// `servicos.push.remoto`
    pub const PUSH_REMOTO: Txt = Txt(["Notificações enviadas pelo Firebase", "Notificações enviadas pelo Firebase"]);
    /// `servicos.anuncios`
    pub const ANUNCIOS: Txt = Txt(["Anúncios (AdMob)", "Anúncios (AdMob)"]);
    /// `servicos.anuncios.id_app`
    pub const ANUNCIOS_ID_APP: Txt = Txt(["Id do app no AdMob", "Id do app no AdMob"]);
    /// `servicos.anuncios.banner`
    pub const ANUNCIOS_BANNER: Txt = Txt(["Banner", "Banner"]);
    /// `servicos.anuncios.intersticial`
    pub const ANUNCIOS_INTERSTICIAL: Txt = Txt(["Tela cheia", "Tela cheia"]);
    /// `servicos.anuncios.premiado`
    pub const ANUNCIOS_PREMIADO: Txt = Txt(["Premiado", "Premiado"]);
    /// `servicos.anuncios.teste_aviso`
    pub const ANUNCIOS_TESTE_AVISO: Txt = Txt(["Sem ids, os anúncios usam os anúncios de teste do Google.", "Sem ids, os anúncios usam os anúncios de teste do Google."]);
    /// `servicos.consentimento`
    pub const CONSENTIMENTO: Txt = Txt(["Consentimento de privacidade", "Consentimento de privacidade"]);
    /// `servicos.consentimento.dica`
    pub const CONSENTIMENTO_DICA: Txt = Txt(["O jogo pede o consentimento antes do primeiro anúncio, como exigem a Europa e a Apple.", "O jogo pede o consentimento antes do primeiro anúncio, como exigem a Europa e a Apple."]);
    /// `servicos.compras`
    pub const COMPRAS: Txt = Txt(["Compras no app", "Compras no app"]);
    /// `servicos.compras.produto`
    pub const COMPRAS_PRODUTO: Txt = Txt(["Produto", "Produto"]);
    /// `servicos.compras.id`
    pub const COMPRAS_ID: Txt = Txt(["Id do produto na loja", "Id do produto na loja"]);
    /// `servicos.compras.tipo.consumivel`
    pub const COMPRAS_TIPO_CONSUMIVEL: Txt = Txt(["Some ao usar (moedas, vidas)", "Used up (coins, lives)"]);
    /// `servicos.compras.tipo.permanente`
    pub const COMPRAS_TIPO_PERMANENTE: Txt = Txt(["Fica para sempre (remover anúncios)", "Kept forever (remove ads)"]);
    /// `servicos.compras.tipo.assinatura`
    pub const COMPRAS_TIPO_ASSINATURA: Txt = Txt(["Assinatura (renova sozinha, como um passe do mês)", "Subscription (renews by itself, like a monthly pass)"]);
    /// `servicos.compras.add`
    pub const COMPRAS_ADD: Txt = Txt(["Adicionar produto", "Adicionar produto"]);
    /// `servicos.compras.loja_teste`
    pub const COMPRAS_LOJA_TESTE: Txt = Txt(["Sem as lojas configuradas, as compras usam uma loja de teste.", "Sem as lojas configuradas, as compras usam uma loja de teste."]);
    /// `servicos.login`
    pub const LOGIN: Txt = Txt(["Login", "Login"]);
    /// `servicos.login.google`
    pub const LOGIN_GOOGLE: Txt = Txt(["Continuar com o Google", "Continuar com o Google"]);
    /// `servicos.login.apple`
    pub const LOGIN_APPLE: Txt = Txt(["Continuar com a Apple", "Continuar com a Apple"]);
    /// `servicos.login.google_web`
    pub const LOGIN_GOOGLE_WEB: Txt = Txt(["Client ID web do Google", "Client ID web do Google"]);
    /// `servicos.login.google_ios`
    pub const LOGIN_GOOGLE_IOS: Txt = Txt(["Client ID do iPhone", "Client ID do iPhone"]);
    /// `servicos.login.apple_obrigatorio`
    pub const LOGIN_APPLE_OBRIGATORIO: Txt = Txt(["No iPhone, a Apple exige o login com Apple quando há login com Google.", "No iPhone, a Apple exige o login com Apple quando há login com Google."]);
    /// `servicos.login.apagar_conta`
    pub const LOGIN_APAGAR_CONTA: Txt = Txt(["Apagar conta", "Apagar conta"]);
}

pub mod status {
    use super::Txt;
    /// `status.editando`
    pub const EDITANDO: Txt = Txt(["Editando", "Editing"]);
    /// `status.jogando`
    pub const JOGANDO: Txt = Txt(["Jogando", "Playing"]);
    /// `status.pausado`
    pub const PAUSADO: Txt = Txt(["Pausado", "Paused"]);
    /// `status.objetos_um`
    pub const OBJETOS_UM: Txt = Txt(["{cena} · 1 objeto", "{cena} · 1 object"]);
    /// `status.objetos_varios`
    pub const OBJETOS_VARIOS: Txt = Txt(["{cena} · {n} objetos", "{cena} · {n} objects"]);
    /// `status.problemas.dica`
    pub const PROBLEMAS_DICA: Txt = Txt(["{e} erros, {a} avisos. Clique para ver", "{e} errors, {a} warnings. Click to see"]);
    /// `status.ia_desconectada`
    pub const IA_DESCONECTADA: Txt = Txt(["IA não conectada", "AI not connected"]);
    /// `status.ia_aguardando`
    pub const IA_AGUARDANDO: Txt = Txt(["Aguardando a IA", "Waiting for the AI"]);
    /// `status.ia_conectada`
    pub const IA_CONECTADA: Txt = Txt(["IA conectada", "AI connected"]);
    /// `status.fps`
    pub const FPS: Txt = Txt(["{n} fps", "{n} fps"]);
    /// `status.gerando`
    pub const GERANDO: Txt = Txt(["Gerando {alvo}…", "Building {alvo}…"]);
    /// `status.gerando_progresso`
    pub const GERANDO_PROGRESSO: Txt = Txt(["{alvo} · {pct}%", "{alvo} · {pct}%"]);
    /// `status.ao_vivo`
    pub const AO_VIVO: Txt = Txt(["Jogando · edições ficam salvas", "Playing · edits are saved"]);
    /// `status.celular_conectado`
    pub const CELULAR_CONECTADO: Txt = Txt(["Celular conectado · {ms} ms", "Phone connected · {ms} ms"]);
    /// `status.celular_reconectando`
    pub const CELULAR_RECONECTANDO: Txt = Txt(["Reconectando ao celular…", "Reconnecting to the phone…"]);
    /// `status.celular_desconectado`
    pub const CELULAR_DESCONECTADO: Txt = Txt(["Celular desconectado", "Phone disconnected"]);
    /// `status.celular_conectado.dica`
    pub const CELULAR_CONECTADO_DICA: Txt = Txt(["{aparelho}. Cada mudança chega em {ms} ms.", "{aparelho}. Each change arrives in {ms} ms."]);
}

pub mod tempo {
    use super::Txt;
    /// `tempo.agora`
    pub const AGORA: Txt = Txt(["agora há pouco", "just now"]);
    /// `tempo.minutos_um`
    pub const MINUTOS_UM: Txt = Txt(["há 1 minuto", "1 minute ago"]);
    /// `tempo.minutos_varios`
    pub const MINUTOS_VARIOS: Txt = Txt(["há {n} minutos", "{n} minutes ago"]);
    /// `tempo.horas_um`
    pub const HORAS_UM: Txt = Txt(["há 1 hora", "1 hour ago"]);
    /// `tempo.horas_varios`
    pub const HORAS_VARIOS: Txt = Txt(["há {n} horas", "{n} hours ago"]);
    /// `tempo.ontem`
    pub const ONTEM: Txt = Txt(["ontem", "yesterday"]);
    /// `tempo.dias_varios`
    pub const DIAS_VARIOS: Txt = Txt(["há {n} dias", "{n} days ago"]);
}

pub mod texturas {
    use super::Txt;
    /// `texturas.prontas`
    pub const PRONTAS: Txt = Txt(["Texturas prontas para a placa de vídeo: {n} imagens, de {antes} MB para {depois} MB.", "Textures ready for the video card: {n} images, from {antes} MB to {depois} MB."]);
    /// `texturas.falhou`
    pub const FALHOU: Txt = Txt(["Não consegui preparar as texturas em segundo plano. O jogo usa as imagens como estão. {erro}", "Couldn't prepare the textures in the background. The game uses the images as they are. {erro}"]);
}

pub mod timeline {
    use super::Txt;
    /// `timeline.titulo`
    pub const TITULO: Txt = Txt(["Linha do tempo", "Linha do tempo"]);
    /// `timeline.nova`
    pub const NOVA: Txt = Txt(["Nova animação", "Nova animação"]);
    /// `timeline.tocar`
    pub const TOCAR: Txt = Txt(["Tocar", "Tocar"]);
    /// `timeline.pausar`
    pub const PAUSAR: Txt = Txt(["Pausar", "Pausar"]);
    /// `timeline.marcar`
    pub const MARCAR: Txt = Txt(["Marcar", "Marcar"]);
    /// `timeline.apagar_marca`
    pub const APAGAR_MARCA: Txt = Txt(["Apagar marca", "Apagar marca"]);
    /// `timeline.vazia`
    pub const VAZIA: Txt = Txt(["Nenhuma animação nesta cena. Selecione um objeto e clique em Nova animação.", "Nenhuma animação nesta cena. Selecione um objeto e clique em Nova animação."]);
    /// `timeline.dica`
    pub const DICA: Txt = Txt(["Mexa no objeto e clique em Marcar para guardar como ele está neste segundo.", "Mexa no objeto e clique em Marcar para guardar como ele está neste segundo."]);
    /// `timeline.tempo`
    pub const TEMPO: Txt = Txt(["{s} s", "{s} s"]);
}

pub mod toast {
    use super::Txt;
    /// `toast.projeto_aberto`
    pub const PROJETO_ABERTO: Txt = Txt(["{nome} aberto", "{nome} opened"]);
    /// `toast.projeto_criado`
    pub const PROJETO_CRIADO: Txt = Txt(["{nome} criado. Conecte sua IA para começar.", "{nome} created. Connect your AI to start."]);
    /// `toast.salvo`
    pub const SALVO: Txt = Txt(["Salvo", "Saved"]);
    /// `toast.copiado`
    pub const COPIADO: Txt = Txt(["Copiado", "Copied"]);
    /// `toast.corrija_antes_de_jogar`
    pub const CORRIJA_ANTES_DE_JOGAR: Txt = Txt(["Corrija {n} problemas antes de jogar.", "Fix {n} problems before playing."]);
    /// `toast.erro_no_script`
    pub const ERRO_NO_SCRIPT: Txt = Txt(["Erro em {arquivo}, linha {l}", "Error in {arquivo}, line {l}"]);
    /// `toast.ia_mudou_cena`
    pub const IA_MUDOU_CENA: Txt = Txt(["A IA {resumo}", "The AI {resumo}"]);
    /// `toast.ia_mudou_script`
    pub const IA_MUDOU_SCRIPT: Txt = Txt(["A IA mudou {arquivo}", "The AI changed {arquivo}"]);
    /// `toast.excluido`
    pub const EXCLUIDO: Txt = Txt(["Excluído · Desfazer", "Deleted · Undo"]);
    /// `toast.excluido_varios`
    pub const EXCLUIDO_VARIOS: Txt = Txt(["{nome} e mais {n} excluídos · Desfazer", "{nome} and {n} more deleted · Undo"]);
    /// `toast.renomeou`
    pub const RENOMEOU: Txt = Txt(["\"{antigo}\" agora se chama \"{novo}\".", "\"{antigo}\" is now called \"{novo}\"."]);
    /// `toast.renomeou_scripts`
    pub const RENOMEOU_SCRIPTS: Txt = Txt(["\"{antigo}\" agora se chama \"{novo}\". Usado em: {scripts}.", "\"{antigo}\" is now called \"{novo}\". Used in: {scripts}."]);
}

/// Todas as chaves com o texto, na ordem do catalogo. Usado pelo teste e pela paleta de comandos.
pub const TODOS: &[(&str, Txt)] = &[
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
    ("barra.som.silenciar.dica", barra::SOM_SILENCIAR_DICA),
    ("barra.som.ligar.dica", barra::SOM_LIGAR_DICA),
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
    ("hier.menu.criar_molde", hier::MENU_CRIAR_MOLDE),
    ("hier.menu.abrir_molde", hier::MENU_ABRIR_MOLDE),
    ("hier.menu.desligar_molde", hier::MENU_DESLIGAR_MOLDE),
    ("hier.so_nesta_copia", hier::SO_NESTA_COPIA),
    ("hier.molde_sumiu", hier::MOLDE_SUMIU),
    ("molde.titulo", molde::TITULO),
    ("molde.criado", molde::CRIADO),
    ("molde.aplicado", molde::APLICADO),
    ("molde.mostrar_arquivo", molde::MOSTRAR_ARQUIVO),
    ("molde.desligar", molde::DESLIGAR),
    ("molde.mudancas_um", molde::MUDANCAS_UM),
    ("molde.mudancas_varios", molde::MUDANCAS_VARIOS),
    ("molde.reverter_tudo", molde::REVERTER_TUDO),
    ("molde.reverter", molde::REVERTER),
    ("molde.aplicar", molde::APLICAR),
    ("molde.aplicar_em", molde::APLICAR_EM),
    ("molde.campo_diferente", molde::CAMPO_DIFERENTE),
    ("molde.reverter_campo", molde::REVERTER_CAMPO),
    ("molde.so_nesta_copia", molde::SO_NESTA_COPIA),
    ("molde.componente_tirado", molde::COMPONENTE_TIRADO),
    ("molde.sumiu_barra", molde::SUMIU_BARRA),
    ("hier.secao_molde", hier::SECAO_MOLDE),
    ("molde.abrir", molde::ABRIR),
    ("molde.editando", molde::EDITANDO),
    ("molde.editando_dica", molde::EDITANDO_DICA),
    ("molde.voltar", molde::VOLTAR),
    ("molde.nome_do_molde", molde::NOME_DO_MOLDE),
    ("molde.copia_de_molde", molde::COPIA_DE_MOLDE),
    ("molde.nenhum_molde", molde::NENHUM_MOLDE),
    ("molde.solte_para_criar", molde::SOLTE_PARA_CRIAR),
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
    ("campo.texture_tile", campo::TEXTURE_TILE),
    ("campo.divisions", campo::DIVISIONS),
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
    ("campo.pitch", campo::PITCH),
    ("campo.channel", campo::CHANNEL),
    ("campo.near_som", campo::NEAR_SOM),
    ("campo.far_som", campo::FAR_SOM),
    ("campo.falloff", campo::FALLOFF),
    ("campo.far_muffle", campo::FAR_MUFFLE),
    ("campo.fade_in_som", campo::FADE_IN_SOM),
    ("campo.bpm", campo::BPM),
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
    ("campo.slide_grip", campo::SLIDE_GRIP),
    ("campo.stability", campo::STABILITY),
    ("campo.balance", campo::BALANCE),
    ("campo.gears", campo::GEARS),
    ("campo.rpm", campo::RPM),
    ("campo.engine_curve", campo::ENGINE_CURVE),
    ("campo.camber", campo::CAMBER),
    ("campo.steer_angle", campo::STEER_ANGLE),
    ("campo.wheel_offset", campo::WHEEL_OFFSET),
    ("comp.model_part", comp::MODEL_PART),
    ("campo.of", campo::OF),
    ("campo.part", campo::PART),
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
    ("opcao.ball", opcao::BALL),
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
    ("build.alvo.mac", build::ALVO_MAC),
    ("build.alvo.windows", build::ALVO_WINDOWS),
    ("build.alvo.linux", build::ALVO_LINUX),
    ("build.alvo.web", build::ALVO_WEB),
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
    ("build.abrir_jogo", build::ABRIR_JOGO),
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
    ("problema.audio_distance", problema::AUDIO_DISTANCE),
    ("conserto.audio_distance", conserto::AUDIO_DISTANCE),
    ("problema.audio_format", problema::AUDIO_FORMAT),
    ("conserto.audio_format", conserto::AUDIO_FORMAT),
    ("problema.audio_value", problema::AUDIO_VALUE),
    ("conserto.audio_value", conserto::AUDIO_VALUE),
    ("problema.camera_view_value", problema::CAMERA_VIEW_VALUE),
    ("conserto.camera_view_value", conserto::CAMERA_VIEW_VALUE),
    ("problema.crowd_templates", problema::CROWD_TEMPLATES),
    ("conserto.crowd_templates", conserto::CROWD_TEMPLATES),
    ("problema.crowd_value", problema::CROWD_VALUE),
    ("conserto.crowd_value", conserto::CROWD_VALUE),
    ("problema.light_sun_only", problema::LIGHT_SUN_ONLY),
    ("conserto.light_sun_only", conserto::LIGHT_SUN_ONLY),
    ("problema.light_shafts_value", problema::LIGHT_SHAFTS_VALUE),
    ("conserto.light_shafts_value", conserto::LIGHT_SHAFTS_VALUE),
    ("problema.light_shafts_no_sun", problema::LIGHT_SHAFTS_NO_SUN),
    ("conserto.light_shafts_no_sun", conserto::LIGHT_SHAFTS_NO_SUN),
    ("problema.part_and_model", problema::PART_AND_MODEL),
    ("conserto.part_and_model", conserto::PART_AND_MODEL),
    ("problema.part_no_model", problema::PART_NO_MODEL),
    ("conserto.part_no_model", conserto::PART_NO_MODEL),
    ("problema.path_graph_empty", problema::PATH_GRAPH_EMPTY),
    ("conserto.path_graph_empty", conserto::PATH_GRAPH_EMPTY),
    ("problema.path_graph_link", problema::PATH_GRAPH_LINK),
    ("conserto.path_graph_link", conserto::PATH_GRAPH_LINK),
    ("problema.path_graph_loose", problema::PATH_GRAPH_LOOSE),
    ("conserto.path_graph_loose", conserto::PATH_GRAPH_LOOSE),
    ("problema.path_graph_value", problema::PATH_GRAPH_VALUE),
    ("conserto.path_graph_value", conserto::PATH_GRAPH_VALUE),
    ("problema.sprite_frames", problema::SPRITE_FRAMES),
    ("conserto.sprite_frames", conserto::SPRITE_FRAMES),
    ("problema.sprite_value", problema::SPRITE_VALUE),
    ("conserto.sprite_value", conserto::SPRITE_VALUE),
    ("problema.style_color", problema::STYLE_COLOR),
    ("conserto.style_color", conserto::STYLE_COLOR),
    ("problema.style_file", problema::STYLE_FILE),
    ("conserto.style_file", conserto::STYLE_FILE),
    ("problema.unknown_material", problema::UNKNOWN_MATERIAL),
    ("conserto.unknown_material", conserto::UNKNOWN_MATERIAL),
    ("problema.unknown_style", problema::UNKNOWN_STYLE),
    ("conserto.unknown_style", conserto::UNKNOWN_STYLE),
    ("problema.wheel_value", problema::WHEEL_VALUE),
    ("conserto.wheel_value", conserto::WHEEL_VALUE),
    ("problema.lightmap_no_uv", problema::LIGHTMAP_NO_UV),
    ("conserto.lightmap_no_uv", conserto::LIGHTMAP_NO_UV),
    ("problema.prefab_broken", problema::PREFAB_BROKEN),
    ("conserto.prefab_broken", conserto::PREFAB_BROKEN),
    ("problema.model_file_missing", problema::MODEL_FILE_MISSING),
    ("conserto.model_file_missing", conserto::MODEL_FILE_MISSING),
    ("problema.wrong_arity", problema::WRONG_ARITY),
    ("conserto.wrong_arity", conserto::WRONG_ARITY),
    ("problema.unknown_function", problema::UNKNOWN_FUNCTION),
    ("conserto.unknown_function", conserto::UNKNOWN_FUNCTION),
    ("conserto.shader_error", conserto::SHADER_ERROR),
    ("conserto.shader_param", conserto::SHADER_PARAM),
    ("conserto.shader_no_mesh", conserto::SHADER_NO_MESH),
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
    ("problemas.arquivo_linha", problemas::ARQUIVO_LINHA),
    ("problemas.conserto", problemas::CONSERTO),
    ("problemas.abrir_dados", problemas::ABRIR_DADOS),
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
    ("servicos.compras.tipo.assinatura", servicos::COMPRAS_TIPO_ASSINATURA),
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
    ("campo.avoid", campo::AVOID),
    ("comp.net_sync", comp::NET_SYNC),
    ("campo.transfer", campo::TRANSFER),
    ("campo.fields", campo::FIELDS),
    ("campo.on_leave", campo::ON_LEAVE),
    ("opcao.remove", opcao::REMOVE),
    ("opcao.host", opcao::HOST),
    ("comp.nav_obstacle", comp::NAV_OBSTACLE),
    ("campo.still_time", campo::STILL_TIME),
    ("campo.carve", campo::CARVE),
    ("campo.clip_panel", campo::CLIP_PANEL),
    ("campo.align", campo::ALIGN),
    ("campo.valign", campo::VALIGN),
    ("campo.line_spacing", campo::LINE_SPACING),
    ("campo.shadow", campo::SHADOW),
    ("campo.outline", campo::OUTLINE),
    ("opcao.middle", opcao::MIDDLE),
    ("opcao.vertical", opcao::VERTICAL),
    ("opcao.horizontal", opcao::HORIZONTAL),
    ("campo.rotation", campo::ROTATION),
    ("opcao.x", opcao::X),
    ("opcao.y", opcao::Y),
    ("opcao.both", opcao::BOTH),
    ("comp.terrain", comp::TERRAIN),
    ("campo.heightmap", campo::HEIGHTMAP),
    ("campo.layers", campo::LAYERS),
    ("campo.splatmap", campo::SPLATMAP),
    ("campo.texture_scale", campo::TEXTURE_SCALE),
    ("comp.lod", comp::LOD),
    ("campo.levels", campo::LEVELS),
    ("campo.model", campo::MODEL),
    ("campo.distance", campo::DISTANCE),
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
    ("comp.text_field", comp::TEXT_FIELD),
    ("comp.tabs", comp::TABS),
    ("campo.placeholder", campo::PLACEHOLDER),
    ("campo.block", campo::BLOCK),
    ("campo.layer", campo::LAYER),
    ("campo.font_size", campo::FONT_SIZE),
    ("campo.item", campo::ITEM),
    ("campo.item_size", campo::ITEM_SIZE),
    ("campo.labels", campo::LABELS),
    ("campo.max_length", campo::MAX_LENGTH),
    ("campo.open", campo::OPEN),
    ("campo.pages", campo::PAGES),
    ("campo.selected_color", campo::SELECTED_COLOR),
    ("campo.slice_scale", campo::SLICE_SCALE),
    ("campo.scrollbar", campo::SCROLLBAR),
    ("campo.text_color", campo::TEXT_COLOR),
    ("campo.max_chars", campo::MAX_CHARS),
    ("campo.keyboard", campo::KEYBOARD),
    ("campo.password", campo::PASSWORD),
    ("opcao.text", opcao::TEXT),
    ("opcao.number", opcao::NUMBER),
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
    ("jogo.montar", jogo::MONTAR),
    ("jogo.montar.ligar.dica", jogo::MONTAR_LIGAR_DICA),
    ("jogo.montar.desligar.dica", jogo::MONTAR_DESLIGAR_DICA),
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
    ("problema.terrain_value", problema::TERRAIN_VALUE),
    ("conserto.terrain_value", conserto::TERRAIN_VALUE),
    ("problema.terrain_layers", problema::TERRAIN_LAYERS),
    ("conserto.terrain_layers", conserto::TERRAIN_LAYERS),
    ("problema.terrain_alone", problema::TERRAIN_ALONE),
    ("conserto.terrain_alone", conserto::TERRAIN_ALONE),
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
    ("problema.net_value", problema::NET_VALUE),
    ("conserto.net_value", conserto::NET_VALUE),
    ("problema.net_child", problema::NET_CHILD),
    ("conserto.net_child", conserto::NET_CHILD),
    ("problema.obstacle_collider", problema::OBSTACLE_COLLIDER),
    ("conserto.obstacle_collider", conserto::OBSTACLE_COLLIDER),
    ("problema.obstacle_value", problema::OBSTACLE_VALUE),
    ("conserto.obstacle_value", conserto::OBSTACLE_VALUE),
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
    ("campo.sky_light", campo::SKY_LIGHT),
    ("campo.shadow_distance", campo::SHADOW_DISTANCE),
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
    ("comp.virtual_camera", comp::VIRTUAL_CAMERA),
    ("campo.see_through", campo::SEE_THROUGH),
    ("campo.blend_camera", campo::BLEND_CAMERA),
    ("campo.cameras", campo::CAMERAS),
    ("campo.zone", campo::ZONE),
    ("campo.see_through_alpha", campo::SEE_THROUGH_ALPHA),
    ("campo.camera_blend", campo::CAMERA_BLEND),
    ("campo.camera_curve", campo::CAMERA_CURVE),
    ("campo.center_of_mass", campo::CENTER_OF_MASS),
    ("campo.ignore_collision", campo::IGNORE_COLLISION),
    ("campo.lens_shift", campo::LENS_SHIFT),
    ("campo.camera", campo::CAMERA),
    ("comp.camera_rail", comp::CAMERA_RAIL),
    ("campo.points", campo::POINTS),
    ("comp.path_graph", comp::PATH_GRAPH),
    ("campo.links", campo::LINKS),
    ("campo.a", campo::A),
    ("campo.b", campo::B),
    ("campo.one_way", campo::ONE_WAY),
    ("campo.priority", campo::PRIORITY),
    ("campo.side", campo::SIDE),
    ("campo.corner", campo::CORNER),
    ("campo.room", campo::ROOM),
    ("comp.tilt", comp::TILT),
    ("campo.sensitivity", campo::SENSITIVITY),
    ("comp.crowd", comp::CROWD),
    ("campo.graph", campo::GRAPH),
    ("campo.templates", campo::TEMPLATES),
    ("campo.count", campo::COUNT),
    ("campo.near", campo::NEAR),
    ("campo.far", campo::FAR),
    ("campo.around", campo::AROUND),
    ("campo.move_animation", campo::MOVE_ANIMATION),
    ("campo.idle_animation", campo::IDLE_ANIMATION),
    ("campo.duration", campo::DURATION),
    ("campo.autoplay", campo::AUTOPLAY),
    ("comp.camera_view", comp::CAMERA_VIEW),
    ("campo.follow_offset", campo::FOLLOW_OFFSET),
    ("campo.follow_turn", campo::FOLLOW_TURN),
    ("campo.round", campo::ROUND),
    ("campo.mirror", campo::MIRROR),
    ("campo.border_color", campo::BORDER_COLOR),
    ("campo.resolution", campo::RESOLUTION),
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
    ("opcao.low_smoke", opcao::LOW_SMOKE),
    ("opcao.impact", opcao::IMPACT),
    ("opcao.flash", opcao::FLASH),
    ("opcao.sparkle", opcao::SPARKLE),
    ("opcao.magic", opcao::MAGIC),
    ("opcao.heal", opcao::HEAL),
    ("opcao.snow", opcao::SNOW),
    ("opcao.leaves", opcao::LEAVES),
    ("opcao.fireflies", opcao::FIREFLIES),
    ("opcao.mist", opcao::MIST),
    ("opcao.smoke_jet", opcao::SMOKE_JET),
    ("opcao.flame_jet", opcao::FLAME_JET),
    ("opcao.contact_sparks", opcao::CONTACT_SPARKS),
    ("opcao.lightning", opcao::LIGHTNING),
    ("opcao.ground_glow", opcao::GROUND_GLOW),
    ("opcao.ring", opcao::RING),
    ("campo.wind", campo::WIND),
    ("campo.regions", campo::REGIONS),
    ("campo.load", campo::LOAD),
    ("campo.sleep", campo::SLEEP),
    ("campo.occlusion", campo::OCCLUSION),
    ("campo.baked", campo::BAKED),
    ("campo.editor_limit", campo::EDITOR_LIMIT),
    ("campo.max_particles", campo::MAX_PARTICLES),
    ("campo.burst", campo::BURST),
    ("campo.color_end", campo::COLOR_END),
    ("campo.hit_ground", campo::HIT_GROUND),
    ("campo.on_floor", campo::ON_FLOOR),
    ("campo.delay", campo::DELAY),
    ("campo.on_hit", campo::ON_HIT),
    ("campo.blink", campo::BLINK),
    ("campo.bolt", campo::BOLT),
    ("campo.emit_from", campo::EMIT_FROM),
    ("campo.rate_by_speed", campo::RATE_BY_SPEED),
    ("campo.inherit", campo::INHERIT),
    ("opcao.object", opcao::OBJECT),
    ("opcao.wheels", opcao::WHEELS),
    ("opcao.wheel_slip", opcao::WHEEL_SLIP),
    ("opcao.contacts", opcao::CONTACTS),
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
    ("cena.dica_caminhos", cena::DICA_CAMINHOS),
    ("cmd.previa", cmd::PREVIA),
    ("insp.custo", insp::CUSTO),
    ("insp.custo.alto", insp::CUSTO_ALTO),
    ("insp.material", insp::MATERIAL),
    ("insp.material.dica", insp::MATERIAL_DICA),
    ("insp.material.nenhum", insp::MATERIAL_NENHUM),
    ("insp.material.personalizado", insp::MATERIAL_PERSONALIZADO),
    ("comp.shader", comp::SHADER),
    ("insp.shader_exemplos", insp::SHADER_EXEMPLOS),
    ("insp.shader_exemplos.dica", insp::SHADER_EXEMPLOS_DICA),
    ("insp.shader_sem_parametros", insp::SHADER_SEM_PARAMETROS),
    ("problema.shader_error", problema::SHADER_ERROR),
    ("problema.shader_param", problema::SHADER_PARAM),
    ("problema.shader_no_mesh", problema::SHADER_NO_MESH),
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
    ("problema.virtual_camera_kind", problema::VIRTUAL_CAMERA_KIND),
    ("conserto.virtual_camera_kind", conserto::VIRTUAL_CAMERA_KIND),
    ("problema.lens_shift", problema::LENS_SHIFT),
    ("conserto.lens_shift", conserto::LENS_SHIFT),
    ("problema.timeline_value", problema::TIMELINE_VALUE),
    ("conserto.timeline_value", conserto::TIMELINE_VALUE),
    ("problema.visual_no_camera", problema::VISUAL_NO_CAMERA),
    ("conserto.visual_no_camera", conserto::VISUAL_NO_CAMERA),
    ("problema.visual_value", problema::VISUAL_VALUE),
    ("conserto.visual_value", conserto::VISUAL_VALUE),
    ("problema.mesh_divisions", problema::MESH_DIVISIONS),
    ("conserto.mesh_divisions", conserto::MESH_DIVISIONS),
    ("comp.animator", comp::ANIMATOR),
    ("campo.parameters", campo::PARAMETERS),
    ("campo.animator.layers", campo::ANIMATOR_LAYERS),
    ("campo.animator.from", campo::ANIMATOR_FROM),
    ("campo.animator.to", campo::ANIMATOR_TO),
    ("campo.additive", campo::ADDITIVE),
    ("item.item", item::ITEM),
    ("item.wheels", item::WHEELS),
    ("item.animations", item::ANIMATIONS),
    ("item.chains", item::CHAINS),
    ("item.colliders", item::COLLIDERS),
    ("item.layers", item::LAYERS),
    ("item.levels", item::LEVELS),
    ("item.animator.parameters", item::ANIMATOR_PARAMETERS),
    ("item.animator.layers", item::ANIMATOR_LAYERS),
    ("item.animator.states", item::ANIMATOR_STATES),
    ("item.animator.transitions", item::ANIMATOR_TRANSITIONS),
    ("item.animator.conditions", item::ANIMATOR_CONDITIONS),
    ("item.animator.clips", item::ANIMATOR_CLIPS),
    ("item.animator.events", item::ANIMATOR_EVENTS),
    ("campo.mask", campo::MASK),
    ("campo.start", campo::START),
    ("campo.states", campo::STATES),
    ("campo.clip", campo::CLIP),
    ("campo.speed_param", campo::SPEED_PARAM),
    ("campo.events", campo::EVENTS),
    ("campo.x", campo::X),
    ("campo.y", campo::Y),
    ("campo.transitions", campo::TRANSITIONS),
    ("campo.conditions", campo::CONDITIONS),
    ("campo.exit_time", campo::EXIT_TIME),
    ("campo.param", campo::PARAM),
    ("campo.op", campo::OP),
    ("campo.blend_shapes", campo::BLEND_SHAPES),
    ("campo.shapes", campo::SHAPES),
    ("campo.root_motion", campo::ROOT_MOTION),
    ("campo.position", campo::POSITION),
    ("opcao.int", opcao::INT),
    ("opcao.bool", opcao::BOOL),
    ("opcao.trigger", opcao::TRIGGER),
    ("opcao.if", opcao::IF),
    ("opcao.not", opcao::NOT),
    ("campo.controller", campo::CONTROLLER),
    ("problema.animator_without_model", problema::ANIMATOR_WITHOUT_MODEL),
    ("conserto.animator_without_model", conserto::ANIMATOR_WITHOUT_MODEL),
    ("problema.animator_value", problema::ANIMATOR_VALUE),
    ("conserto.animator_value", conserto::ANIMATOR_VALUE),
    ("problema.animator_controller", problema::ANIMATOR_CONTROLLER),
    ("conserto.animator_controller", conserto::ANIMATOR_CONTROLLER),
    ("problema.animation_with_animator", problema::ANIMATION_WITH_ANIMATOR),
    ("conserto.animation_with_animator", conserto::ANIMATION_WITH_ANIMATOR),
    ("problema.unknown_blend_shape", problema::UNKNOWN_BLEND_SHAPE),
    ("conserto.unknown_blend_shape", conserto::UNKNOWN_BLEND_SHAPE),
    ("problema.blend_shape_without_model", problema::BLEND_SHAPE_WITHOUT_MODEL),
    ("conserto.blend_shape_without_model", conserto::BLEND_SHAPE_WITHOUT_MODEL),
    ("problema.blend_shape_weight", problema::BLEND_SHAPE_WEIGHT),
    ("conserto.blend_shape_weight", conserto::BLEND_SHAPE_WEIGHT),
    ("comp.reflection_probe", comp::REFLECTION_PROBE),
    ("comp.decal", comp::DECAL),
    ("campo.update_every", campo::UPDATE_EVERY),
    ("campo.fog_density", campo::FOG_DENSITY),
    ("campo.fog_height", campo::FOG_HEIGHT),
    ("campo.fog_thickness", campo::FOG_THICKNESS),
    ("campo.light_shafts", campo::LIGHT_SHAFTS),
    ("probe.calcular", probe::CALCULAR),
    ("probe.calcular_dica", probe::CALCULAR_DICA),
    ("probe.calculado", probe::CALCULADO),
    ("probe.nao_calculado", probe::NAO_CALCULADO),
    ("probe.faces_prontas", probe::FACES_PRONTAS),
    ("campo.cast_shadows", campo::CAST_SHADOWS),
    ("campo.render_layer", campo::RENDER_LAYER),
    ("campo.render_layers", campo::RENDER_LAYERS),
    ("campo.faces", campo::FACES),
    ("opcao.normal", opcao::NORMAL),
    ("opcao.additive", opcao::ADDITIVE),
    ("opcao.cutout", opcao::CUTOUT),
    ("campo.antialias", campo::ANTIALIAS),
    ("opcao.off", opcao::OFF),
    ("opcao.fxaa", opcao::FXAA),
    ("opcao.smaa", opcao::SMAA),
    ("opcao.msaa", opcao::MSAA),
    ("opcao.taa", opcao::TAA),
    ("campo.sharpen", campo::SHARPEN),
    ("campo.render_scale", campo::RENDER_SCALE),
    ("campo.render_scale_min", campo::RENDER_SCALE_MIN),
    ("campo.ambient_occlusion", campo::AMBIENT_OCCLUSION),
    ("campo.ambient_occlusion_radius", campo::AMBIENT_OCCLUSION_RADIUS),
    ("campo.contact_shadows", campo::CONTACT_SHADOWS),
    ("campo.motion_blur", campo::MOTION_BLUR),
    ("campo.auto_exposure", campo::AUTO_EXPOSURE),
    ("campo.auto_exposure_limit", campo::AUTO_EXPOSURE_LIMIT),
    ("campo.auto_exposure_seconds", campo::AUTO_EXPOSURE_SECONDS),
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
    ("imagem.ajustar", imagem::AJUSTAR),
    ("imagem.ajustar.dica", imagem::AJUSTAR_DICA),
    ("imagem.tamanho_real.dica", imagem::TAMANHO_REAL_DICA),
    ("imagem.grade", imagem::GRADE),
    ("imagem.grade.dica", imagem::GRADE_DICA),
    ("imagem.abrir_app", imagem::ABRIR_APP),
    ("imagem.info", imagem::INFO),
    ("imagem.com_transparencia", imagem::COM_TRANSPARENCIA),
    ("imagem.sem_transparencia", imagem::SEM_TRANSPARENCIA),
    ("imagem.reduzida", imagem::REDUZIDA),
    ("imagem.erro", imagem::ERRO),
    ("comp.materials", comp::MATERIALS),
    ("campo.clearcoat", campo::CLEARCOAT),
    ("campo.clearcoat_roughness", campo::CLEARCOAT_ROUGHNESS),
    ("campo.emissive_color", campo::EMISSIVE_COLOR),
    ("campo.unlit", campo::UNLIT),
    ("problema.materials_no_model", problema::MATERIALS_NO_MODEL),
    ("conserto.materials_no_model", conserto::MATERIALS_NO_MODEL),
    ("problema.material_tile_model", problema::MATERIAL_TILE_MODEL),
    ("conserto.material_tile_model", conserto::MATERIAL_TILE_MODEL),
    ("campo.material", campo::MATERIAL),
    ("campo.animations_from", campo::ANIMATIONS_FROM),
    ("campo.animation_sets", campo::ANIMATION_SETS),
    ("campo.animation_set", campo::ANIMATION_SET),
    ("opcao.sem_conjunto", opcao::SEM_CONJUNTO),
    ("comp.ik", comp::IK),
    ("campo.chains", campo::CHAINS),
    ("campo.bone", campo::BONE),
    ("campo.weight", campo::WEIGHT),
    ("problema.unknown_animation_set", problema::UNKNOWN_ANIMATION_SET),
    ("conserto.unknown_animation_set", conserto::UNKNOWN_ANIMATION_SET),
    ("problema.ik_without_model", problema::IK_WITHOUT_MODEL),
    ("conserto.ik_without_model", conserto::IK_WITHOUT_MODEL),
    ("problema.unknown_bone", problema::UNKNOWN_BONE),
    ("conserto.unknown_bone", conserto::UNKNOWN_BONE),
    ("problema.ik_weight", problema::IK_WEIGHT),
    ("conserto.ik_weight", conserto::IK_WEIGHT),
    ("campo.style", campo::STYLE),
    ("campo.disabled", campo::DISABLED),
    ("estilo.nenhum", estilo::NENHUM),
    ("estilo.do_projeto", estilo::DO_PROJETO),
    ("estilo.da_biblioteca", estilo::DA_BIBLIOTECA),
    ("estilo.copiado", estilo::COPIADO),
    ("opcao.install_time", opcao::INSTALL_TIME),
    ("opcao.fast_follow", opcao::FAST_FOLLOW),
    ("opcao.on_demand", opcao::ON_DEMAND),
    ("build.pacotes", build::PACOTES),
    ("console.pacote_baixando", console::PACOTE_BAIXANDO),
    ("console.pacote_pronto", console::PACOTE_PRONTO),
    ("console.pacote_falhou", console::PACOTE_FALHOU),
    ("console.pacote_solto", console::PACOTE_SOLTO),
    ("jogo.montar.fora_area", jogo::MONTAR_FORA_AREA),
    ("pincel.ferramentas.pintar.dica", pincel::FERRAMENTAS_PINTAR_DICA),
    ("pincel.ferramentas.apagar.dica", pincel::FERRAMENTAS_APAGAR_DICA),
    ("pincel.ferramentas.preencher.dica", pincel::FERRAMENTAS_PREENCHER_DICA),
    ("pincel.bloco", pincel::BLOCO),
    ("pincel.bloco.dica", pincel::BLOCO_DICA),
    ("pincel.bloqueia", pincel::BLOQUEIA),
    ("pincel.posicao", pincel::POSICAO),
    ("pincel.recolher", pincel::RECOLHER),
    ("pincel.conta_gotas", pincel::CONTA_GOTAS),
    ("particulas.do_projeto", particulas::DO_PROJETO),
    ("particulas.biblioteca", particulas::BIBLIOTECA),
    ("particulas.ver_todos", particulas::VER_TODOS),
    ("particulas.mais.dica", particulas::MAIS_DICA),
    ("particulas.janela.titulo", particulas::JANELA_TITULO),
    ("particulas.janela.apoio", particulas::JANELA_APOIO),
    ("particulas.buscar", particulas::BUSCAR),
    ("particulas.nenhum", particulas::NENHUM),
    ("particulas.limpar_busca", particulas::LIMPAR_BUSCA),
    ("particulas.cat.fire_smoke", particulas::CAT_FIRE_SMOKE),
    ("particulas.cat.sparks_impact", particulas::CAT_SPARKS_IMPACT),
    ("particulas.cat.weather", particulas::CAT_WEATHER),
    ("particulas.cat.magic_glow", particulas::CAT_MAGIC_GLOW),
    ("particulas.cat.ground_light", particulas::CAT_GROUND_LIGHT),
    ("particulas.cat.outros", particulas::CAT_OUTROS),
    ("particulas.da_biblioteca.dica", particulas::DA_BIBLIOTECA_DICA),
    ("particulas.copiado", particulas::COPIADO),
    ("insp.miniatura", insp::MINIATURA),
    ("jogo.idioma.aparelho", jogo::IDIOMA_APARELHO),
    ("console.idioma", console::IDIOMA),
    ("insp.shader_imagem.nenhuma", insp::SHADER_IMAGEM_NENHUMA),
    ("problema.shader_texture", problema::SHADER_TEXTURE),
    ("conserto.shader_texture", conserto::SHADER_TEXTURE),
    ("luz_fixa.calcular", luz_fixa::CALCULAR),
    ("luz_fixa.calcular.dica", luz_fixa::CALCULAR_DICA),
    ("luz_fixa.calculando", luz_fixa::CALCULANDO),
    ("luz_fixa.pronta", luz_fixa::PRONTA),
    ("luz_fixa.apagar", luz_fixa::APAGAR),
    ("luz_fixa.celular", luz_fixa::CELULAR),
    ("texturas.prontas", texturas::PRONTAS),
    ("texturas.falhou", texturas::FALHOU),
    ("problema.lightmap_old", problema::LIGHTMAP_OLD),
    ("conserto.lightmap_old", conserto::LIGHTMAP_OLD),
    ("problema.lightmap_no_grid", problema::LIGHTMAP_NO_GRID),
    ("conserto.lightmap_no_grid", conserto::LIGHTMAP_NO_GRID),
    ("grafo.aba", grafo::ABA),
    ("grafo.novo", grafo::NOVO),
    ("grafo.novo_dica", grafo::NOVO_DICA),
    ("grafo.editar", grafo::EDITAR),
    ("grafo.fechar", grafo::FECHAR),
    ("grafo.parametros", grafo::PARAMETROS),
    ("grafo.blocos", grafo::BLOCOS),
    ("grafo.buscar", grafo::BUSCAR),
    ("grafo.adicionar", grafo::ADICIONAR),
    ("grafo.adicionar_parametro", grafo::ADICIONAR_PARAMETRO),
    ("grafo.sem_parametros", grafo::SEM_PARAMETROS),
    ("grafo.nada_encontrado", grafo::NADA_ENCONTRADO),
    ("grafo.vazio", grafo::VAZIO),
    ("grafo.pronto", grafo::PRONTO),
    ("grafo.ver_codigo", grafo::VER_CODIGO),
    ("grafo.enquadrar", grafo::ENQUADRAR),
    ("grafo.expandir", grafo::EXPANDIR),
    ("grafo.recolher", grafo::RECOLHER),
    ("grafo.arquivo_gerado", grafo::ARQUIVO_GERADO),
    ("grafo.abrir_grafo", grafo::ABRIR_GRAFO),
    ("grafo.tipo_nao_encaixa", grafo::TIPO_NAO_ENCAIXA),
    ("grafo.uma_saida", grafo::UMA_SAIDA),
    ("grafo.ligue_transparente", grafo::LIGUE_TRANSPARENTE),
    ("grafo.nao_abriu", grafo::NAO_ABRIU),
    ("grafo.nome", grafo::NOME),
    ("grafo.padrao", grafo::PADRAO),
    ("grafo.minimo", grafo::MINIMO),
    ("grafo.maximo", grafo::MAXIMO),
    ("grafo.textura.leitura", grafo::TEXTURA_LEITURA),
    ("grafo.textura.cor", grafo::TEXTURA_COR),
    ("grafo.textura.dado", grafo::TEXTURA_DADO),
    ("grafo.textura.dado.dica", grafo::TEXTURA_DADO_DICA),
    ("grafo.tipo.numero", grafo::TIPO_NUMERO),
    ("grafo.tipo.vec2", grafo::TIPO_VEC2),
    ("grafo.tipo.vec3", grafo::TIPO_VEC3),
    ("grafo.tipo.cor", grafo::TIPO_COR),
    ("grafo.tipo.textura", grafo::TIPO_TEXTURA),
    ("grafo.grupo.input", grafo::GRUPO_INPUT),
    ("grafo.grupo.parameter", grafo::GRUPO_PARAMETER),
    ("grafo.grupo.constant", grafo::GRUPO_CONSTANT),
    ("grafo.grupo.math", grafo::GRUPO_MATH),
    ("grafo.grupo.noise", grafo::GRUPO_NOISE),
    ("grafo.grupo.surface", grafo::GRUPO_SURFACE),
    ("grafo.grupo.uv", grafo::GRUPO_UV),
    ("grafo.grupo.output", grafo::GRUPO_OUTPUT),
    ("grafo.bloco.uv", grafo::BLOCO_UV),
    ("grafo.bloco.position", grafo::BLOCO_POSITION),
    ("grafo.bloco.normal", grafo::BLOCO_NORMAL),
    ("grafo.bloco.view", grafo::BLOCO_VIEW),
    ("grafo.bloco.camera", grafo::BLOCO_CAMERA),
    ("grafo.bloco.time", grafo::BLOCO_TIME),
    ("grafo.bloco.screen", grafo::BLOCO_SCREEN),
    ("grafo.bloco.sun", grafo::BLOCO_SUN),
    ("grafo.bloco.ambient", grafo::BLOCO_AMBIENT),
    ("grafo.bloco.vertex_color", grafo::BLOCO_VERTEX_COLOR),
    ("grafo.bloco.local", grafo::BLOCO_LOCAL),
    ("grafo.bloco.origin", grafo::BLOCO_ORIGIN),
    ("grafo.bloco.wind", grafo::BLOCO_WIND),
    ("grafo.bloco.param_float", grafo::BLOCO_PARAM_FLOAT),
    ("grafo.bloco.param_color", grafo::BLOCO_PARAM_COLOR),
    ("grafo.bloco.param_vec2", grafo::BLOCO_PARAM_VEC2),
    ("grafo.bloco.param_vec3", grafo::BLOCO_PARAM_VEC3),
    ("grafo.bloco.param_vec4", grafo::BLOCO_PARAM_VEC4),
    ("grafo.bloco.texture", grafo::BLOCO_TEXTURE),
    ("grafo.bloco.float", grafo::BLOCO_FLOAT),
    ("grafo.bloco.vec2", grafo::BLOCO_VEC2),
    ("grafo.bloco.vec3", grafo::BLOCO_VEC3),
    ("grafo.bloco.color", grafo::BLOCO_COLOR),
    ("grafo.bloco.add", grafo::BLOCO_ADD),
    ("grafo.bloco.subtract", grafo::BLOCO_SUBTRACT),
    ("grafo.bloco.multiply", grafo::BLOCO_MULTIPLY),
    ("grafo.bloco.divide", grafo::BLOCO_DIVIDE),
    ("grafo.bloco.power", grafo::BLOCO_POWER),
    ("grafo.bloco.min", grafo::BLOCO_MIN),
    ("grafo.bloco.max", grafo::BLOCO_MAX),
    ("grafo.bloco.mix", grafo::BLOCO_MIX),
    ("grafo.bloco.clamp", grafo::BLOCO_CLAMP),
    ("grafo.bloco.saturate", grafo::BLOCO_SATURATE),
    ("grafo.bloco.one_minus", grafo::BLOCO_ONE_MINUS),
    ("grafo.bloco.negate", grafo::BLOCO_NEGATE),
    ("grafo.bloco.abs", grafo::BLOCO_ABS),
    ("grafo.bloco.fract", grafo::BLOCO_FRACT),
    ("grafo.bloco.floor", grafo::BLOCO_FLOOR),
    ("grafo.bloco.sqrt", grafo::BLOCO_SQRT),
    ("grafo.bloco.sin", grafo::BLOCO_SIN),
    ("grafo.bloco.cos", grafo::BLOCO_COS),
    ("grafo.bloco.smoothstep", grafo::BLOCO_SMOOTHSTEP),
    ("grafo.bloco.step", grafo::BLOCO_STEP),
    ("grafo.bloco.remap", grafo::BLOCO_REMAP),
    ("grafo.bloco.dot", grafo::BLOCO_DOT),
    ("grafo.bloco.length", grafo::BLOCO_LENGTH),
    ("grafo.bloco.distance", grafo::BLOCO_DISTANCE),
    ("grafo.bloco.normalize", grafo::BLOCO_NORMALIZE),
    ("grafo.bloco.split", grafo::BLOCO_SPLIT),
    ("grafo.bloco.combine", grafo::BLOCO_COMBINE),
    ("grafo.bloco.noise", grafo::BLOCO_NOISE),
    ("grafo.bloco.random", grafo::BLOCO_RANDOM),
    ("grafo.bloco.sample_texture", grafo::BLOCO_SAMPLE_TEXTURE),
    ("grafo.bloco.fresnel", grafo::BLOCO_FRESNEL),
    ("grafo.bloco.tiling_offset", grafo::BLOCO_TILING_OFFSET),
    ("grafo.bloco.panner", grafo::BLOCO_PANNER),
    ("grafo.bloco.rotate_uv", grafo::BLOCO_ROTATE_UV),
    ("grafo.bloco.output", grafo::BLOCO_OUTPUT),
    ("grafo.saida.base", grafo::SAIDA_BASE),
    ("grafo.saida.emission", grafo::SAIDA_EMISSION),
    ("grafo.saida.metal", grafo::SAIDA_METAL),
    ("grafo.saida.smooth", grafo::SAIDA_SMOOTH),
    ("grafo.saida.alpha", grafo::SAIDA_ALPHA),
    ("grafo.saida.normal", grafo::SAIDA_NORMAL),
    ("grafo.saida.displace", grafo::SAIDA_DISPLACE),
    ("grafo.novo_vazio", grafo::NOVO_VAZIO),
    ("grafo.exemplo.water_foam", grafo::EXEMPLO_WATER_FOAM),
    ("grafo.exemplo.dissolve", grafo::EXEMPLO_DISSOLVE),
    ("grafo.exemplo.edge_light", grafo::EXEMPLO_EDGE_LIGHT),
    ("grafo.exemplo.scrolling_image", grafo::EXEMPLO_SCROLLING_IMAGE),
    ("grafo.exemplo.flag", grafo::EXEMPLO_FLAG),
    ("grafo.erro.bad_name", grafo::ERRO_BAD_NAME),
    ("grafo.erro.bad_color", grafo::ERRO_BAD_COLOR),
    ("grafo.erro.image_spaces", grafo::ERRO_IMAGE_SPACES),
    ("grafo.erro.repeated_id", grafo::ERRO_REPEATED_ID),
    ("grafo.erro.unknown_kind", grafo::ERRO_UNKNOWN_KIND),
    ("grafo.erro.no_output", grafo::ERRO_NO_OUTPUT),
    ("grafo.erro.two_outputs", grafo::ERRO_TWO_OUTPUTS),
    ("grafo.erro.missing_block", grafo::ERRO_MISSING_BLOCK),
    ("grafo.erro.no_output_pin", grafo::ERRO_NO_OUTPUT_PIN),
    ("grafo.erro.no_input_pin", grafo::ERRO_NO_INPUT_PIN),
    ("grafo.erro.texture_only", grafo::ERRO_TEXTURE_ONLY),
    ("grafo.erro.two_wires", grafo::ERRO_TWO_WIRES),
    ("grafo.erro.repeated_name", grafo::ERRO_REPEATED_NAME),
    ("grafo.erro.too_many_params", grafo::ERRO_TOO_MANY_PARAMS),
    ("grafo.erro.too_many_textures", grafo::ERRO_TOO_MANY_TEXTURES),
    ("grafo.erro.loop", grafo::ERRO_LOOP),
    ("grafo.erro.no_value", grafo::ERRO_NO_VALUE),
    ("grafo.erro.only_pixel", grafo::ERRO_ONLY_PIXEL),
    ("grafo.erro.only_point", grafo::ERRO_ONLY_POINT),
    ("grafo.erro.compile", grafo::ERRO_COMPILE),
    ("grafo.erro.file", grafo::ERRO_FILE),
    ("grafo.opcao.unlit", grafo::OPCAO_UNLIT),
    ("grafo.opcao.blend", grafo::OPCAO_BLEND),
    ("grafo.opcao.cutout", grafo::OPCAO_CUTOUT),
    ("grafo.opcao.double_sided", grafo::OPCAO_DOUBLE_SIDED),
    ("grafo.opcao.no_shadow", grafo::OPCAO_NO_SHADOW),
    ("grafo.opcao.reach", grafo::OPCAO_REACH),
    ("grafo.opcao.reach_dica", grafo::OPCAO_REACH_DICA),
    ("grafo.pino.seconds", grafo::PINO_SECONDS),
    ("grafo.pino.direction", grafo::PINO_DIRECTION),
    ("grafo.pino.color", grafo::PINO_COLOR),
    ("grafo.pino.texture", grafo::PINO_TEXTURE),
    ("grafo.pino.scale", grafo::PINO_SCALE),
    ("grafo.pino.power", grafo::PINO_POWER),
    ("grafo.pino.tiling", grafo::PINO_TILING),
    ("grafo.pino.offset", grafo::PINO_OFFSET),
    ("grafo.pino.speed", grafo::PINO_SPEED),
    ("grafo.pino.center", grafo::PINO_CENTER),
    ("grafo.pino.degrees", grafo::PINO_DEGREES),
    ("grafo.pino.edge", grafo::PINO_EDGE),
    ("grafo.pino.lo", grafo::PINO_LO),
    ("grafo.pino.hi", grafo::PINO_HI),
    ("grafo.pino.in_min", grafo::PINO_IN_MIN),
    ("grafo.pino.in_max", grafo::PINO_IN_MAX),
    ("grafo.pino.out_min", grafo::PINO_OUT_MIN),
    ("grafo.pino.out_max", grafo::PINO_OUT_MAX),
    ("grafo.pino.out", grafo::PINO_OUT),
    ("grafo.pino.normal", grafo::PINO_NORMAL),
    ("cli.dados.tipo_texto", cli::DADOS_TIPO_TEXTO),
    ("cli.dados.tipo_numero", cli::DADOS_TIPO_NUMERO),
    ("cli.dados.tipo_inteiro", cli::DADOS_TIPO_INTEIRO),
    ("cli.dados.tipo_sim_nao", cli::DADOS_TIPO_SIM_NAO),
    ("cli.dados.tipo_lista", cli::DADOS_TIPO_LISTA),
    ("cli.dados.tipo_objeto", cli::DADOS_TIPO_OBJETO),
    ("cli.dados.json", cli::DADOS_JSON),
    ("cli.dados.json_conserto", cli::DADOS_JSON_CONSERTO),
    ("cli.dados.regra", cli::DADOS_REGRA),
    ("cli.dados.nome", cli::DADOS_NOME),
    ("cli.dados.nome_conserto", cli::DADOS_NOME_CONSERTO),
    ("cli.dados.regra_sem_arquivo", cli::DADOS_REGRA_SEM_ARQUIVO),
    ("cli.dados.regra_sem_arquivo_conserto", cli::DADOS_REGRA_SEM_ARQUIVO_CONSERTO),
    ("cli.dados.quis_dizer", cli::DADOS_QUIS_DIZER),
    ("cli.dados.quis_dizer_aspas", cli::DADOS_QUIS_DIZER_ASPAS),
    ("cli.dados.ref_sem_arquivo", cli::DADOS_REF_SEM_ARQUIVO),
    ("cli.dados.ref_sem_arquivo_conserto", cli::DADOS_REF_SEM_ARQUIVO_CONSERTO),
    ("cli.dados.min_max", cli::DADOS_MIN_MAX),
    ("cli.dados.min_max_conserto", cli::DADOS_MIN_MAX_CONSERTO),
    ("cli.dados.nao_tabela", cli::DADOS_NAO_TABELA),
    ("cli.dados.nao_tabela_conserto", cli::DADOS_NAO_TABELA_CONSERTO),
    ("cli.dados.id_repetido", cli::DADOS_ID_REPETIDO),
    ("cli.dados.id_repetido_conserto", cli::DADOS_ID_REPETIDO_CONSERTO),
    ("cli.dados.item_nao_objeto", cli::DADOS_ITEM_NAO_OBJETO),
    ("cli.dados.item_nao_objeto_conserto", cli::DADOS_ITEM_NAO_OBJETO_CONSERTO),
    ("cli.dados.item_sem_id", cli::DADOS_ITEM_SEM_ID),
    ("cli.dados.item_sem_id_conserto", cli::DADOS_ITEM_SEM_ID_CONSERTO),
    ("cli.dados.falta", cli::DADOS_FALTA),
    ("cli.dados.falta_conserto", cli::DADOS_FALTA_CONSERTO),
    ("cli.dados.tipo_errado", cli::DADOS_TIPO_ERRADO),
    ("cli.dados.tipo_errado_conserto", cli::DADOS_TIPO_ERRADO_CONSERTO),
    ("cli.dados.abaixo", cli::DADOS_ABAIXO),
    ("cli.dados.abaixo_conserto", cli::DADOS_ABAIXO_CONSERTO),
    ("cli.dados.acima", cli::DADOS_ACIMA),
    ("cli.dados.acima_conserto", cli::DADOS_ACIMA_CONSERTO),
    ("cli.dados.nao_aceito", cli::DADOS_NAO_ACEITO),
    ("cli.dados.nao_aceito_conserto", cli::DADOS_NAO_ACEITO_CONSERTO),
    ("cli.dados.ref_nao_texto", cli::DADOS_REF_NAO_TEXTO),
    ("cli.dados.ref_nao_texto_conserto", cli::DADOS_REF_NAO_TEXTO_CONSERTO),
    ("cli.dados.ref_ruim", cli::DADOS_REF_RUIM),
    ("cli.dados.ref_ruim_conserto", cli::DADOS_REF_RUIM_CONSERTO),
    ("cli.dados.mais", cli::DADOS_MAIS),
    ("cli.dados.mais_conserto", cli::DADOS_MAIS_CONSERTO),
    ("cli.projeto.id_dois_trechos", cli::PROJETO_ID_DOIS_TRECHOS),
    ("cli.projeto.id_longo", cli::PROJETO_ID_LONGO),
    ("cli.projeto.id_trecho_vazio", cli::PROJETO_ID_TRECHO_VAZIO),
    ("cli.projeto.id_comeco", cli::PROJETO_ID_COMECO),
    ("cli.projeto.id_letra", cli::PROJETO_ID_LETRA),
    ("cli.projeto.id_reservada", cli::PROJETO_ID_RESERVADA),
    ("cli.projeto.nome_vazio", cli::PROJETO_NOME_VAZIO),
    ("cli.projeto.nome_vazio_conserto", cli::PROJETO_NOME_VAZIO_CONSERTO),
    ("cli.projeto.nome_longo", cli::PROJETO_NOME_LONGO),
    ("cli.projeto.nome_longo_conserto", cli::PROJETO_NOME_LONGO_CONSERTO),
    ("cli.projeto.id_invalido", cli::PROJETO_ID_INVALIDO),
    ("cli.projeto.id_invalido_conserto", cli::PROJETO_ID_INVALIDO_CONSERTO),
    ("cli.projeto.versao", cli::PROJETO_VERSAO),
    ("cli.projeto.versao_conserto", cli::PROJETO_VERSAO_CONSERTO),
    ("cli.projeto.cena_inicial", cli::PROJETO_CENA_INICIAL),
    ("cli.projeto.cena_inicial_conserto", cli::PROJETO_CENA_INICIAL_CONSERTO),
    ("cli.projeto.idioma", cli::PROJETO_IDIOMA),
    ("cli.projeto.idioma_conserto", cli::PROJETO_IDIOMA_CONSERTO),
    ("cli.projeto.idioma_sem_arquivo", cli::PROJETO_IDIOMA_SEM_ARQUIVO),
    ("cli.projeto.idioma_sem_arquivo_conserto", cli::PROJETO_IDIOMA_SEM_ARQUIVO_CONSERTO),
    ("cli.projeto.icone_sumiu", cli::PROJETO_ICONE_SUMIU),
    ("cli.projeto.icone_sumiu_conserto", cli::PROJETO_ICONE_SUMIU_CONSERTO),
    ("cli.projeto.icone_png", cli::PROJETO_ICONE_PNG),
    ("cli.projeto.icone_png_conserto", cli::PROJETO_ICONE_PNG_CONSERTO),
    ("cli.projeto.icone_quadrado", cli::PROJETO_ICONE_QUADRADO),
    ("cli.projeto.icone_quadrado_conserto", cli::PROJETO_ICONE_QUADRADO_CONSERTO),
    ("cli.projeto.icone_pequeno", cli::PROJETO_ICONE_PEQUENO),
    ("cli.projeto.icone_pequeno_conserto", cli::PROJETO_ICONE_PEQUENO_CONSERTO),
    ("cli.renomear.vazio", cli::RENOMEAR_VAZIO),
    ("cli.renomear.caractere", cli::RENOMEAR_CARACTERE),
    ("cli.renomear.sumiu", cli::RENOMEAR_SUMIU),
    ("cli.renomear.repetido", cli::RENOMEAR_REPETIDO),
    ("cli.historico.abrir", cli::HISTORICO_ABRIR),
    ("cli.historico.mudanca_sumiu", cli::HISTORICO_MUDANCA_SUMIU),
    ("cli.historico.mudou_depois", cli::HISTORICO_MUDOU_DEPOIS),
    ("cli.historico.cena", cli::HISTORICO_CENA),
    ("cli.historico.script", cli::HISTORICO_SCRIPT),
    ("cli.historico.nao_gravou", cli::HISTORICO_NAO_GRAVOU),
    ("cli.historico.ja_desfeita", cli::HISTORICO_JA_DESFEITA),
    ("cli.arquivos.nome", cli::ARQUIVOS_NOME),
    ("cli.arquivos.ja_existe", cli::ARQUIVOS_JA_EXISTE),
    ("cli.arquivos.cena_existe", cli::ARQUIVOS_CENA_EXISTE),
    ("cli.arquivos.nao_arquivo", cli::ARQUIVOS_NAO_ARQUIVO),
    ("cli.arquivos.so_pastas", cli::ARQUIVOS_SO_PASTAS),
    ("cli.arquivos.nao_existe", cli::ARQUIVOS_NAO_EXISTE),
    ("cli.arquivos.pasta_do_projeto", cli::ARQUIVOS_PASTA_DO_PROJETO),
    ("cli.arquivos.cena_inicial", cli::ARQUIVOS_CENA_INICIAL),
    ("cli.arquivos.mover", cli::ARQUIVOS_MOVER),
    ("cli.arquivos.fora_lixeira", cli::ARQUIVOS_FORA_LIXEIRA),
    ("cli.arquivos.lixeira_invalida", cli::ARQUIVOS_LIXEIRA_INVALIDA),
    ("cli.arquivos.outro_existe", cli::ARQUIVOS_OUTRO_EXISTE),
    ("cli.ops.caminho", cli::OPS_CAMINHO),
    ("cli.ops.ler", cli::OPS_LER),
    ("cli.ops.gravar", cli::OPS_GRAVAR),
    ("cli.ops.sem_id", cli::OPS_SEM_ID),
    ("cli.ops.objeto", cli::OPS_OBJETO),
    ("cli.ops.objeto_sumiu", cli::OPS_OBJETO_SUMIU),
    ("cli.ops.projeto_existe", cli::OPS_PROJETO_EXISTE),
    ("cli.idiomas.texto", cli::IDIOMAS_TEXTO),
    ("cli.idiomas.codigo", cli::IDIOMAS_CODIGO),
    ("cli.idiomas.chave_vazia", cli::IDIOMAS_CHAVE_VAZIA),
    ("cli.tempo_real.porta", cli::TEMPO_REAL_PORTA),
    ("cli.tempo_real.endereco", cli::TEMPO_REAL_ENDERECO),
    ("cli.tempo_real.outro", cli::TEMPO_REAL_OUTRO),
    ("cli.build.could_not_run", cli::BUILD_COULD_NOT_RUN),
    ("cli.build.failed", cli::BUILD_FAILED),
    ("cli.build.the_store_package_does_not", cli::BUILD_THE_STORE_PACKAGE_DOES_NOT),
    ("cli.build.open_the_project_in_the", cli::BUILD_OPEN_THE_PROJECT_IN_THE),
    ("cli.build.warning", cli::BUILD_WARNING),
    ("cli.build.opening_the_game_on_the", cli::BUILD_OPENING_THE_GAME_ON_THE),
    ("cli.build.change_something_in_the_editor", cli::BUILD_CHANGE_SOMETHING_IN_THE_EDITOR),
    ("cli.build.preparing_the_test_app_only", cli::BUILD_PREPARING_THE_TEST_APP_ONLY),
    ("cli.build.the_test_app_was_not", cli::BUILD_THE_TEST_APP_WAS_NOT),
    ("cli.build.the_build_finished_without_an", cli::BUILD_THE_BUILD_FINISHED_WITHOUT_AN),
    ("cli.build.looking_for_the_android_emulator", cli::BUILD_LOOKING_FOR_THE_ANDROID_EMULATOR),
    ("cli.build.installing_the_test_app_on", cli::BUILD_INSTALLING_THE_TEST_APP_ON),
    ("cli.build.install_the_test_app", cli::BUILD_INSTALL_THE_TEST_APP),
    ("cli.build.connecting_the_app_to_the", cli::BUILD_CONNECTING_THE_APP_TO_THE),
    ("cli.build.connect_the_app_to_the", cli::BUILD_CONNECT_THE_APP_TO_THE),
    ("cli.build.open_the_game", cli::BUILD_OPEN_THE_GAME),
    ("cli.build.opening_the_game_on_the_2", cli::BUILD_OPENING_THE_GAME_ON_THE_2),
    ("cli.build.change_something_in_the_editor_2", cli::BUILD_CHANGE_SOMETHING_IN_THE_EDITOR_2),
    ("cli.build.the_test_app_is_not", cli::BUILD_THE_TEST_APP_IS_NOT),
    ("cli.build.no_android_emulator_is_running", cli::BUILD_NO_ANDROID_EMULATOR_IS_RUNNING),
    ("cli.build.no_emulator_has_been_created", cli::BUILD_NO_EMULATOR_HAS_BEEN_CREATED),
    ("cli.build.starting_the_emulator_it_can", cli::BUILD_STARTING_THE_EMULATOR_IT_CAN),
    ("cli.build.start_the_emulator", cli::BUILD_START_THE_EMULATOR),
    ("cli.build.waiting_for_the_emulator_to", cli::BUILD_WAITING_FOR_THE_EMULATOR_TO),
    ("cli.build.the_emulator_did_not_finish", cli::BUILD_THE_EMULATOR_DID_NOT_FINISH),
    ("cli.build.no_iphone_simulator_is_installed", cli::BUILD_NO_IPHONE_SIMULATOR_IS_INSTALLED),
    ("cli.build.starting_the_simulator", cli::BUILD_STARTING_THE_SIMULATOR),
    ("cli.build.start_the_simulator", cli::BUILD_START_THE_SIMULATOR),
    ("cli.build.looking_for_the_iphone_simulator", cli::BUILD_LOOKING_FOR_THE_IPHONE_SIMULATOR),
    ("cli.build.installing_on_the_simulator", cli::BUILD_INSTALLING_ON_THE_SIMULATOR),
    ("cli.build.install_the_app", cli::BUILD_INSTALL_THE_APP),
    ("cli.build.to_see_the_iphone_on", cli::BUILD_TO_SEE_THE_IPHONE_ON),
    ("cli.build.an_editor_or_forja_live", cli::BUILD_AN_EDITOR_OR_FORJA_LIVE),
    ("cli.build.leave_this_open_in_another", cli::BUILD_LEAVE_THIS_OPEN_IN_ANOTHER),
    ("cli.build.failed_2", cli::BUILD_FAILED_2),
    ("cli.build.installed", cli::BUILD_INSTALLED),
    ("cli.build.not_installed", cli::BUILD_NOT_INSTALLED),
    ("cli.build.rust_target", cli::BUILD_RUST_TARGET),
    ("cli.build.in_the_engine_folder_rustup", cli::BUILD_IN_THE_ENGINE_FOLDER_RUSTUP),
    ("cli.build.nothing_in", cli::BUILD_NOTHING_IN),
    ("cli.build.install_android_studio_and_the", cli::BUILD_INSTALL_ANDROID_STUDIO_AND_THE),
    ("cli.build.android_platform", cli::BUILD_ANDROID_PLATFORM),
    ("cli.build.not_installed_gradle_tries_to", cli::BUILD_NOT_INSTALLED_GRADLE_TRIES_TO),
    ("cli.build.no_ndk_found", cli::BUILD_NO_NDK_FOUND),
    ("cli.build.java_needs_17_or_newer", cli::BUILD_JAVA_NEEDS_17_OR_NEWER),
    ("cli.build.java_not_found_in", cli::BUILD_JAVA_NOT_FOUND_IN),
    ("cli.build.install_android_studio_it_comes", cli::BUILD_INSTALL_ANDROID_STUDIO_IT_COMES),
    ("cli.build.adb_install_on_a_device", cli::BUILD_ADB_INSTALL_ON_A_DEVICE),
    ("cli.build.android_emulator", cli::BUILD_ANDROID_EMULATOR),
    ("cli.build.virtual_device", cli::BUILD_VIRTUAL_DEVICE),
    ("cli.build.no_virtual_device", cli::BUILD_NO_VIRTUAL_DEVICE),
    ("cli.build.android_studio_device_manager_create", cli::BUILD_ANDROID_STUDIO_DEVICE_MANAGER_CREATE),
    ("cli.build.the_ios_app_can_only", cli::BUILD_THE_IOS_APP_CAN_ONLY),
    ("cli.build.use_a_mac_with_xcode", cli::BUILD_USE_A_MAC_WITH_XCODE),
    ("cli.build.only_the_command_line_tools", cli::BUILD_ONLY_THE_COMMAND_LINE_TOOLS),
    ("cli.build.install_xcode_from_the_app", cli::BUILD_INSTALL_XCODE_FROM_THE_APP),
    ("cli.build.ios_simulator_sdk", cli::BUILD_IOS_SIMULATOR_SDK),
    ("cli.build.open_xcode_settings_components_and", cli::BUILD_OPEN_XCODE_SETTINGS_COMPONENTS_AND),
    ("cli.build.simulator_open", cli::BUILD_SIMULATOR_OPEN),
    ("cli.build.simulator_s_running", cli::BUILD_SIMULATOR_S_RUNNING),
    ("cli.build.open_the_simulator_app_xcode", cli::BUILD_OPEN_THE_SIMULATOR_APP_XCODE),
    ("cli.build.install_rust_https_rustup_rs", cli::BUILD_INSTALL_RUST_HTTPS_RUSTUP_RS),
    ("cli.build.extra_pack_mb_files_copied", cli::BUILD_EXTRA_PACK_MB_FILES_COPIED),
    ("cli.build.extra_packs_mb_in_total", cli::BUILD_EXTRA_PACKS_MB_IN_TOTAL),
    ("cli.build.checking_scenes_and_scripts", cli::BUILD_CHECKING_SCENES_AND_SCRIPTS),
    ("cli.build.nothing_changed_since_the_last", cli::BUILD_NOTHING_CHANGED_SINCE_THE_LAST),
    ("cli.build.fast_path_did_not_work", cli::BUILD_FAST_PATH_DID_NOT_WORK),
    ("cli.build.building_with_gradle", cli::BUILD_BUILDING_WITH_GRADLE),
    ("cli.build.checking_the_tools_on_this", cli::BUILD_CHECKING_THE_TOOLS_ON_THIS),
    ("cli.build.compiling_the_game_for_ios", cli::BUILD_COMPILING_THE_GAME_FOR_IOS),
    ("cli.build.compile_for_ios", cli::BUILD_COMPILE_FOR_IOS),
    ("cli.build.packaging_the_app_with_the", cli::BUILD_PACKAGING_THE_APP_WITH_THE),
    ("cli.build.game_files_copied_unchanged_deleted", cli::BUILD_GAME_FILES_COPIED_UNCHANGED_DELETED),
    ("cli.build.signing_for_the_simulator", cli::BUILD_SIGNING_FOR_THE_SIMULATOR),
    ("cli.build.sign_for_the_simulator", cli::BUILD_SIGN_FOR_THE_SIMULATOR),
    ("cli.build.preparing_the_android_project_with", cli::BUILD_PREPARING_THE_ANDROID_PROJECT_WITH),
    ("cli.build.native_android_files_placed_over", cli::BUILD_NATIVE_ANDROID_FILES_PLACED_OVER),
    ("cli.build.rust_target_for", cli::BUILD_RUST_TARGET_FOR),
    ("cli.build.not_installed_2", cli::BUILD_NOT_INSTALLED_2),
    ("cli.build.building_an_unsigned_aab_for", cli::BUILD_BUILDING_AN_UNSIGNED_AAB_FOR),
    ("cli.build.building_the_signed_aab_for", cli::BUILD_BUILDING_THE_SIGNED_AAB_FOR),
    ("cli.build.building_the_apk_gradle", cli::BUILD_BUILDING_THE_APK_GRADLE),
    ("cli.build.build_the_aab", cli::BUILD_BUILD_THE_AAB),
    ("cli.build.build_the_apk", cli::BUILD_BUILD_THE_APK),
    ("cli.build.gradle_finished_without_making_the", cli::BUILD_GRADLE_FINISHED_WITHOUT_MAKING_THE),
    ("cli.build.unsigned_aab_only_for_local", cli::BUILD_UNSIGNED_AAB_ONLY_FOR_LOCAL),
    ("cli.build.gradle_finished_without_making_the_2", cli::BUILD_GRADLE_FINISHED_WITHOUT_MAKING_THE_2),
    ("cli.build.upload_the_aab_in_the", cli::BUILD_UPLOAD_THE_AAB_IN_THE),
    ("cli.build.android_ndk_not_found_run", cli::BUILD_ANDROID_NDK_NOT_FOUND_RUN),
    ("cli.build.compiling_the_game_for_android", cli::BUILD_COMPILING_THE_GAME_FOR_ANDROID),
    ("cli.build.compile_for_android", cli::BUILD_COMPILE_FOR_ANDROID),
    ("cli.build.updating_the_game_files", cli::BUILD_UPDATING_THE_GAME_FILES),
    ("cli.build.replacing_what_changed_inside_the", cli::BUILD_REPLACING_WHAT_CHANGED_INSIDE_THE),
    ("cli.build.no_gradle_game_files_replaced", cli::BUILD_NO_GRADLE_GAME_FILES_REPLACED),
    ("cli.build.warning_could_not_make_the", cli::BUILD_WARNING_COULD_NOT_MAKE_THE),
    ("cli.build.build_failed", cli::BUILD_BUILD_FAILED),
    ("cli.build.forja_signing_keystore_path_outside", cli::BUILD_FORJA_SIGNING_KEYSTORE_PATH_OUTSIDE),
    ("cli.build.does_not_exist", cli::BUILD_DOES_NOT_EXIST),
    ("cli.build.no_upload_key_saved", cli::BUILD_NO_UPLOAD_KEY_SAVED),
    ("cli.build.android_upload_key", cli::BUILD_ANDROID_UPLOAD_KEY),
    ("cli.build.save_the_key_it_stays", cli::BUILD_SAVE_THE_KEY_IT_STAYS),
    ("cli.build.key_name_alias", cli::BUILD_KEY_NAME_ALIAS),
    ("cli.build.not_set", cli::BUILD_NOT_SET),
    ("cli.build.set_the_alias_on_ci", cli::BUILD_SET_THE_ALIAS_ON_CI),
    ("cli.build.key_password", cli::BUILD_KEY_PASSWORD),
    ("cli.build.not_found_in_the_macos", cli::BUILD_NOT_FOUND_IN_THE_MACOS),
    ("cli.build.save_the_password_in_project", cli::BUILD_SAVE_THE_PASSWORD_IN_PROJECT),
    ("cli.build.saving_the_password_only_works", cli::BUILD_SAVING_THE_PASSWORD_ONLY_WORKS),
    ("cli.build.the_password_is_empty_type", cli::BUILD_THE_PASSWORD_IS_EMPTY_TYPE),
    ("cli.build.the_password_has_a_line", cli::BUILD_THE_PASSWORD_HAS_A_LINE),
    ("cli.build.the_macos_keychain_did_not", cli::BUILD_THE_MACOS_KEYCHAIN_DID_NOT),
    ("cli.build.no_details", cli::BUILD_NO_DETAILS),
    ("cli.build.the_macos_keychain_did_not_2", cli::BUILD_THE_MACOS_KEYCHAIN_DID_NOT_2),
    ("cli.build.apple_team_id", cli::BUILD_APPLE_TEAM_ID),
    ("cli.build.copy_it_from_developer_apple", cli::BUILD_COPY_IT_FROM_DEVELOPER_APPLE),
    ("cli.build.does_not_look_like_a", cli::BUILD_DOES_NOT_LOOK_LIKE_A),
    ("cli.build.it_has_10_capital_letters", cli::BUILD_IT_HAS_10_CAPITAL_LETTERS),
    ("cli.build.api_key_p8", cli::BUILD_API_KEY_P8),
    ("cli.build.download_the_key_in_app", cli::BUILD_DOWNLOAD_THE_KEY_IN_APP),
    ("cli.build.check_the_path_of_the", cli::BUILD_CHECK_THE_PATH_OF_THE),
    ("cli.build.is_inside_the_project", cli::BUILD_IS_INSIDE_THE_PROJECT),
    ("cli.build.move_the_p8_outside_the", cli::BUILD_MOVE_THE_P8_OUTSIDE_THE),
    ("cli.build.copy_it_from_app_store", cli::BUILD_COPY_IT_FROM_APP_STORE),
    ("cli.build.does_not_look_like_an", cli::BUILD_DOES_NOT_LOOK_LIKE_AN),
    ("cli.build.it_is_a_uuid_like", cli::BUILD_IT_IS_A_UUID_LIKE),
    ("cli.build.it_shows_next_to_the", cli::BUILD_IT_SHOWS_NEXT_TO_THE),
    ("cli.build.does_not_look_like_a_2", cli::BUILD_DOES_NOT_LOOK_LIKE_A_2),
    ("cli.build.it_has_10_capital_letters_2", cli::BUILD_IT_HAS_10_CAPITAL_LETTERS_2),
    ("cli.build.cannot_be_inside_the_project", cli::BUILD_CANNOT_BE_INSIDE_THE_PROJECT),
    ("cli.build.the_upload_key", cli::BUILD_THE_UPLOAD_KEY),
    ("cli.build.the_apple_api_key", cli::BUILD_THE_APPLE_API_KEY),
    ("cli.build.pack_has_google_play_accepts", cli::BUILD_PACK_HAS_GOOGLE_PLAY_ACCEPTS),
    ("cli.build.the_base_app_has_google", cli::BUILD_THE_BASE_APP_HAS_GOOGLE),
    ("cli.build.the_base_app_and_install", cli::BUILD_THE_BASE_APP_AND_INSTALL),
    ("cli.build.fast_follow_and_on_demand", cli::BUILD_FAST_FOLLOW_AND_ON_DEMAND),
    ("cli.build.extra_packs_google_play_accepts", cli::BUILD_EXTRA_PACKS_GOOGLE_PLAY_ACCEPTS),
    ("cli.build.merge_folders_into_fewer_packs", cli::BUILD_MERGE_FOLDERS_INTO_FEWER_PACKS),
    ("cli.build.pack_has_an_invalid_name", cli::BUILD_PACK_HAS_AN_INVALID_NAME),
    ("cli.build.use_lowercase_letters_digits_and", cli::BUILD_USE_LOWERCASE_LETTERS_DIGITS_AND),
    ("cli.build.no_project_folder_to_save_the_probe", cli::BUILD_NO_PROJECT_FOLDER_TO_SAVE_THE_PROBE),
    ("cli.build.the_object_has_no_reflection_probe", cli::BUILD_THE_OBJECT_HAS_NO_REFLECTION_PROBE),
    ("cli.build.the_probe_uses_ready_made_faces_nothing_to_calculate", cli::BUILD_THE_PROBE_USES_READY_MADE_FACES_NOTHING_TO_CALCULATE),
    ("cli.build.compiling_the_game_for_mac", cli::BUILD_COMPILING_THE_GAME_FOR_MAC),
    ("cli.build.compiling_the_game_for_windows", cli::BUILD_COMPILING_THE_GAME_FOR_WINDOWS),
    ("cli.build.compiling_the_game_for_linux", cli::BUILD_COMPILING_THE_GAME_FOR_LINUX),
    ("cli.build.compiling_the_game_for_the_web", cli::BUILD_COMPILING_THE_GAME_FOR_THE_WEB),
    ("cli.build.packaging_the_mac_app_with", cli::BUILD_PACKAGING_THE_MAC_APP_WITH),
    ("cli.build.packaging_the_windows_game_with", cli::BUILD_PACKAGING_THE_WINDOWS_GAME_WITH),
    ("cli.build.packaging_the_linux_game_with", cli::BUILD_PACKAGING_THE_LINUX_GAME_WITH),
    ("cli.build.packaging_the_web_page_with", cli::BUILD_PACKAGING_THE_WEB_PAGE_WITH),
    ("cli.build.signing_for_this_mac_no", cli::BUILD_SIGNING_FOR_THIS_MAC_NO),
    ("cli.build.failed_colon", cli::BUILD_FAILED_COLON),
    ("cli.build.compile_for_mac", cli::BUILD_COMPILE_FOR_MAC),
    ("cli.build.compile_for_windows", cli::BUILD_COMPILE_FOR_WINDOWS),
    ("cli.build.compile_for_linux", cli::BUILD_COMPILE_FOR_LINUX),
    ("cli.build.compile_for_the_web", cli::BUILD_COMPILE_FOR_THE_WEB),
    ("cli.build.join_apple_silicon_and_intel", cli::BUILD_JOIN_APPLE_SILICON_AND_INTEL),
    ("cli.build.sign_the_mac_app", cli::BUILD_SIGN_THE_MAC_APP),
    ("cli.build.compress_the_game_folder", cli::BUILD_COMPRESS_THE_GAME_FOLDER),
    ("cli.build.prepare_the_webassembly", cli::BUILD_PREPARE_THE_WEBASSEMBLY),
    ("cli.build.warning_could_not_make_the_mac", cli::BUILD_WARNING_COULD_NOT_MAKE_THE_MAC),
    ("cli.build.wasm_opt_mb_to_mb", cli::BUILD_WASM_OPT_MB_TO_MB),
    ("cli.build.warning_wasm_opt_failed_the", cli::BUILD_WARNING_WASM_OPT_FAILED_THE),
    ("cli.build.wasm_opt_not_found_the", cli::BUILD_WASM_OPT_NOT_FOUND_THE),
    ("cli.build.built_in_s_mb", cli::BUILD_BUILT_IN_S_MB),
    ("cli.build.done", cli::BUILD_DONE),
    ("cli.build.rust_target_for_the_other_mac", cli::BUILD_RUST_TARGET_FOR_THE_OTHER_MAC),
    ("cli.build.zig_linker", cli::BUILD_ZIG_LINKER),
    ("cli.build.mingw_w64_linker", cli::BUILD_MINGW_W64_LINKER),
    ("cli.build.linux_sound_library_libasound2_dev", cli::BUILD_LINUX_SOUND_LIBRARY_LIBASOUND2_DEV),
    ("cli.build.sound_library_libasound2_dev", cli::BUILD_SOUND_LIBRARY_LIBASOUND2_DEV),
    ("cli.build.wasm_opt_optional_smaller_download", cli::BUILD_WASM_OPT_OPTIONAL_SMALLER_DOWNLOAD),
    ("cli.build.test_mode_is_for_phones", cli::BUILD_TEST_MODE_IS_FOR_PHONES),
    ("cli.build.pack_is_repeated", cli::BUILD_PACK_IS_REPEATED),
    ("cli.build.give_each_pack_a_different", cli::BUILD_GIVE_EACH_PACK_A_DIFFERENT),
    ("cli.build.pack_has_no_folders", cli::BUILD_PACK_HAS_NO_FOLDERS),
    ("cli.build.list_the_game_folders_that", cli::BUILD_LIST_THE_GAME_FOLDERS_THAT),
    ("cli.build.pack_folder_cannot_go_in", cli::BUILD_PACK_FOLDER_CANNOT_GO_IN),
    ("cli.build.use_a_game_file_folder", cli::BUILD_USE_A_GAME_FILE_FOLDER),
    ("cli.build.pack_folder_does_not_exist", cli::BUILD_PACK_FOLDER_DOES_NOT_EXIST),
    ("cli.build.create_the_folder_or_remove", cli::BUILD_CREATE_THE_FOLDER_OR_REMOVE),
    ("cli.build.folder_is_in_two_packs", cli::BUILD_FOLDER_IS_IN_TWO_PACKS),
    ("cli.build.put_each_folder_in_only", cli::BUILD_PUT_EACH_FOLDER_IN_ONLY),
    ("cli.build.not_found_inside_the_project", cli::BUILD_NOT_FOUND_INSIDE_THE_PROJECT),
    ("cli.build.is_not_a_png", cli::BUILD_IS_NOT_A_PNG),
    ("cli.build.invalid_color", cli::BUILD_INVALID_COLOR),
    ("cli.build.use_rrggbb_like_101113", cli::BUILD_USE_RRGGBB_LIKE_101113),
    ("cli.build.splash_image", cli::BUILD_SPLASH_IMAGE),
    ("cli.build.put_a_png_in_the", cli::BUILD_PUT_A_PNG_IN_THE),
    ("cli.build.invalid_language", cli::BUILD_INVALID_LANGUAGE),
    ("cli.build.use_the_language_code_like", cli::BUILD_USE_THE_LANGUAGE_CODE_LIKE),
    ("cli.build.name_in_is_empty_or", cli::BUILD_NAME_IN_IS_EMPTY_OR),
    ("cli.build.use_a_short_name_google", cli::BUILD_USE_A_SHORT_NAME_GOOGLE),
    ("cli.build.min_sdk_is_outside_26", cli::BUILD_MIN_SDK_IS_OUTSIDE_26),
    ("cli.build.use_26_android_8_or", cli::BUILD_USE_26_ANDROID_8_OR),
    ("cli.build.target_sdk_is_outside_34", cli::BUILD_TARGET_SDK_IS_OUTSIDE_34),
    ("cli.build.use_36_google_play_asks", cli::BUILD_USE_36_GOOGLE_PLAY_ASKS),
    ("cli.build.no_architecture_in_abis", cli::BUILD_NO_ARCHITECTURE_IN_ABIS),
    ("cli.build.use_at_least_arm64_v8a", cli::BUILD_USE_AT_LEAST_ARM64_V8A),
    ("cli.build.repeated_architecture_in_abis", cli::BUILD_REPEATED_ARCHITECTURE_IN_ABIS),
    ("cli.build.list_each_one_only_once", cli::BUILD_LIST_EACH_ONE_ONLY_ONCE),
    ("cli.build.invalid_permission", cli::BUILD_INVALID_PERMISSION),
    ("cli.build.use_the_short_name_like", cli::BUILD_USE_THE_SHORT_NAME_LIKE),
    ("cli.build.invalid_feature", cli::BUILD_INVALID_FEATURE),
    ("cli.build.use_the_android_name_like", cli::BUILD_USE_THE_ANDROID_NAME_LIKE),
    ("cli.build.invalid_meta_data", cli::BUILD_INVALID_META_DATA),
    ("cli.build.use_letters_digits_and_dots", cli::BUILD_USE_LETTERS_DIGITS_AND_DOTS),
    ("cli.build.deep_link_with_invalid_scheme", cli::BUILD_DEEP_LINK_WITH_INVALID_SCHEME),
    ("cli.build.use_https_or_your_own", cli::BUILD_USE_HTTPS_OR_YOUR_OWN),
    ("cli.build.auto_verify_only_works_for", cli::BUILD_AUTO_VERIFY_ONLY_WORKS_FOR),
    ("cli.build.use_scheme_https_and_a", cli::BUILD_USE_SCHEME_HTTPS_AND_A),
    ("cli.build.invalid_library", cli::BUILD_INVALID_LIBRARY),
    ("cli.build.use_group_name_version_like", cli::BUILD_USE_GROUP_NAME_VERSION_LIKE),
    ("cli.build.invalid_min_ios", cli::BUILD_INVALID_MIN_IOS),
    ("cli.build.use_15_0_or_higher", cli::BUILD_USE_15_0_OR_HIGHER),
    ("cli.build.no_device_in_devices", cli::BUILD_NO_DEVICE_IN_DEVICES),
    ("cli.build.use_iphone_ipad_or_both", cli::BUILD_USE_IPHONE_IPAD_OR_BOTH),
    ("cli.build.unknown_permission_in_usage", cli::BUILD_UNKNOWN_PERMISSION_IN_USAGE),
    ("cli.build.use_one_of_these", cli::BUILD_USE_ONE_OF_THESE),
    ("cli.build.reason_for_is_too_short", cli::BUILD_REASON_FOR_IS_TOO_SHORT),
    ("cli.build.tell_the_player_why_the", cli::BUILD_TELL_THE_PLAYER_WHY_THE),
    ("cli.build.invalid_scheme", cli::BUILD_INVALID_SCHEME),
    ("cli.build.use_lowercase_letters_digits_or", cli::BUILD_USE_LOWERCASE_LETTERS_DIGITS_OR),
    ("cli.build.unknown_background_mode", cli::BUILD_UNKNOWN_BACKGROUND_MODE),
    ("cli.build.info_plist_cannot_change", cli::BUILD_INFO_PLIST_CANNOT_CHANGE),
    ("cli.build.this_key_comes_from_another", cli::BUILD_THIS_KEY_COMES_FROM_ANOTHER),
    ("cli.build.invalid_key_in_info_plist", cli::BUILD_INVALID_KEY_IN_INFO_PLIST),
    ("cli.build.use_the_info_plist_key", cli::BUILD_USE_THE_INFO_PLIST_KEY),
    ("cli.build.is_null", cli::BUILD_IS_NULL),
    ("cli.build.info_plist_has_no_null", cli::BUILD_INFO_PLIST_HAS_NO_NULL),
    ("cli.build.phone_services_in_the_app", cli::BUILD_PHONE_SERVICES_IN_THE_APP),
    ("cli.build.phone_services_nothing_changed", cli::BUILD_PHONE_SERVICES_NOTHING_CHANGED),
    ("cli.build.compiling_the_phone_services", cli::BUILD_COMPILING_THE_PHONE_SERVICES),
    ("cli.build.download_the_libraries_of_the_phone", cli::BUILD_DOWNLOAD_THE_LIBRARIES_OF_THE_PHONE),
    ("cli.build.compile_the_phone_services", cli::BUILD_COMPILE_THE_PHONE_SERVICES),
    ("cli.build.make_the_phone_services_smaller", cli::BUILD_MAKE_THE_PHONE_SERVICES_SMALLER),
    ("cli.build.name_the_phone_services", cli::BUILD_NAME_THE_PHONE_SERVICES),
    ("cli.build.sign_what_goes_inside_the_app", cli::BUILD_SIGN_WHAT_GOES_INSIDE_THE_APP),
    ("cli.build.notifications_sent_by_a_server", cli::BUILD_NOTIFICATIONS_SENT_BY_A_SERVER),
    ("cli.build.the_game_saves_pictures_in_the", cli::BUILD_THE_GAME_SAVES_PICTURES_IN_THE),
    ("cli.build.firebase_file", cli::BUILD_FIREBASE_FILE),
    ("cli.build.is_for_not_for", cli::BUILD_IS_FOR_NOT_FOR),
    ("cli.build.has_no_android_app", cli::BUILD_HAS_NO_ANDROID_APP),
    ("cli.build.has_no_bundle_id", cli::BUILD_HAS_NO_BUNDLE_ID),
    ("cli.build.in_the_firebase_console_add_an_android", cli::BUILD_IN_THE_FIREBASE_CONSOLE_ADD_AN_ANDROID),
    ("cli.build.in_the_firebase_console_add_an_apple", cli::BUILD_IN_THE_FIREBASE_CONSOLE_ADD_AN_APPLE),
    ("cli.build.xcode_needs_or_newer", cli::BUILD_XCODE_NEEDS_OR_NEWER),
    ("cli.script.inside", cli::SCRIPT_INSIDE),
    ("cli.script.does_not_take_value_s", cli::SCRIPT_DOES_NOT_TAKE_VALUE_S),
    ("cli.script.the_function_does_not_exist", cli::SCRIPT_THE_FUNCTION_DOES_NOT_EXIST),
    ("cli.script.the_function_does_not_exist_2", cli::SCRIPT_THE_FUNCTION_DOES_NOT_EXIST_2),
    ("cli.script.the_variable_does_not_exist", cli::SCRIPT_THE_VARIABLE_DOES_NOT_EXIST),
    ("cli.script.the_field_does_not_exist", cli::SCRIPT_THE_FIELD_DOES_NOT_EXIST),
    ("cli.script.this_does_not_exist_here", cli::SCRIPT_THIS_DOES_NOT_EXIST_HERE),
    ("cli.script.expected_got", cli::SCRIPT_EXPECTED_GOT),
    ("cli.script.division_by_zero", cli::SCRIPT_DIVISION_BY_ZERO),
    ("cli.script.the_list_has_item_s", cli::SCRIPT_THE_LIST_HAS_ITEM_S),
    ("cli.script.the_key_does_not_exist", cli::SCRIPT_THE_KEY_DOES_NOT_EXIST),
    ("cli.script.the_script_took_too_long", cli::SCRIPT_THE_SCRIPT_TOOK_TOO_LONG),
    ("cli.script.a_function_called_itself_too", cli::SCRIPT_A_FUNCTION_CALLED_ITSELF_TOO),
    ("cli.script.too_big", cli::SCRIPT_TOO_BIG),
    ("cli.script.a_text_is_too_long", cli::SCRIPT_A_TEXT_IS_TOO_LONG),
    ("cli.script.a_list_is_too_long", cli::SCRIPT_A_LIST_IS_TOO_LONG),
    ("cli.script.a_map_is_too_big", cli::SCRIPT_A_MAP_IS_TOO_BIG),
    ("cli.script.too_much_text_inside", cli::SCRIPT_TOO_MUCH_TEXT_INSIDE),
    ("cli.script.the_constant_cannot_be_changed", cli::SCRIPT_THE_CONSTANT_CANNOT_BE_CHANGED),
    ("cli.script.error", cli::SCRIPT_ERROR),
    ("cli.script.decimal_number", cli::SCRIPT_DECIMAL_NUMBER),
    ("cli.script.true_false", cli::SCRIPT_TRUE_FALSE),
    ("cli.script.nothing", cli::SCRIPT_NOTHING),
    ("cli.script.map", cli::SCRIPT_MAP),
    ("cli.script.the_script_ends_too_early", cli::SCRIPT_THE_SCRIPT_ENDS_TOO_EARLY),
    ("cli.script.was_not_expected_here", cli::SCRIPT_WAS_NOT_EXPECTED_HERE),
    ("cli.script.text_without_closing_quotes_close", cli::SCRIPT_TEXT_WITHOUT_CLOSING_QUOTES_CLOSE),
    ("cli.script.invalid_number", cli::SCRIPT_INVALID_NUMBER),
    ("cli.script.invalid_name_use_letters_numbers", cli::SCRIPT_INVALID_NAME_USE_LETTERS_NUMBERS),
    ("cli.script.invalid_sequence", cli::SCRIPT_INVALID_SEQUENCE),
    ("cli.script.invalid_symbol", cli::SCRIPT_INVALID_SYMBOL),
    ("cli.script.unknown_operator", cli::SCRIPT_UNKNOWN_OPERATOR),
    ("cli.script.between_the_values_passed_to", cli::SCRIPT_BETWEEN_THE_VALUES_PASSED_TO),
    ("cli.script.to_close_the_call_to", cli::SCRIPT_TO_CLOSE_THE_CALL_TO),
    ("cli.script.to_open_the_function_call", cli::SCRIPT_TO_OPEN_THE_FUNCTION_CALL),
    ("cli.script.between_the_parameters_of", cli::SCRIPT_BETWEEN_THE_PARAMETERS_OF),
    ("cli.script.to_close_the_parameters_of", cli::SCRIPT_TO_CLOSE_THE_PARAMETERS_OF),
    ("cli.script.at_the_end_of_this", cli::SCRIPT_AT_THE_END_OF_THIS),
    ("cli.script.to_open_the_block", cli::SCRIPT_TO_OPEN_THE_BLOCK),
    ("cli.script.to_close_the_block", cli::SCRIPT_TO_CLOSE_THE_BLOCK),
    ("cli.script.between_the_list_items", cli::SCRIPT_BETWEEN_THE_LIST_ITEMS),
    ("cli.script.to_close_the_list", cli::SCRIPT_TO_CLOSE_THE_LIST),
    ("cli.script.between_the_map_fields", cli::SCRIPT_BETWEEN_THE_MAP_FIELDS),
    ("cli.script.to_close_the_map", cli::SCRIPT_TO_CLOSE_THE_MAP),
    ("cli.script.to_close_the", cli::SCRIPT_TO_CLOSE_THE),
    ("cli.script.to_close_the_2", cli::SCRIPT_TO_CLOSE_THE_2),
    ("cli.script.missing", cli::SCRIPT_MISSING),
    ("cli.script.a_symbol_is_missing_here", cli::SCRIPT_A_SYMBOL_IS_MISSING_HERE),
    ("cli.script.an_expression_is_missing_here", cli::SCRIPT_AN_EXPRESSION_IS_MISSING_HERE),
    ("cli.script.the_variable_name_is_missing", cli::SCRIPT_THE_VARIABLE_NAME_IS_MISSING),
    ("cli.script.the_field_name_is_missing", cli::SCRIPT_THE_FIELD_NAME_IS_MISSING),
    ("cli.script.reserved_word_in_the_language", cli::SCRIPT_RESERVED_WORD_IN_THE_LANGUAGE),
    ("cli.script.this_name_cannot_be_used", cli::SCRIPT_THIS_NAME_CANNOT_BE_USED),
    ("cli.script.repeated_variable", cli::SCRIPT_REPEATED_VARIABLE),
    ("cli.script.repeated_field_in_the_map", cli::SCRIPT_REPEATED_FIELD_IN_THE_MAP),
    ("cli.script.the_function_with_parameter_s", cli::SCRIPT_THE_FUNCTION_WITH_PARAMETER_S),
    ("cli.script.the_function_name_is_missing", cli::SCRIPT_THE_FUNCTION_NAME_IS_MISSING),
    ("cli.script.parameter_is_repeated_in", cli::SCRIPT_PARAMETER_IS_REPEATED_IN),
    ("cli.script.fn_functions_go_outside_other", cli::SCRIPT_FN_FUNCTIONS_GO_OUTSIDE_OTHER),
    ("cli.script.the_constant_cannot_be_changed_2", cli::SCRIPT_THE_CONSTANT_CANNOT_BE_CHANGED_2),
    ("cli.script.a_value_cannot_be_stored", cli::SCRIPT_A_VALUE_CANNOT_BE_STORED),
    ("cli.script.break_only_works_inside_a", cli::SCRIPT_BREAK_ONLY_WORKS_INSIDE_A),
    ("cli.script.expression_too_complex_split_it", cli::SCRIPT_EXPRESSION_TOO_COMPLEX_SPLIT_IT),
    ("cli.script.expected_got_2", cli::SCRIPT_EXPECTED_GOT_2),
    ("cli.script.takes_other_parameters_use", cli::SCRIPT_TAKES_OTHER_PARAMETERS_USE),
    ("cli.script.function_does_not_exist_did", cli::SCRIPT_FUNCTION_DOES_NOT_EXIST_DID),
    ("cli.jogo.animation_sets_only_work_on", cli::JOGO_ANIMATION_SETS_ONLY_WORK_ON),
    ("cli.jogo.animation_set_doesn_t_exist", cli::JOGO_ANIMATION_SET_DOESN_T_EXIST),
    ("cli.jogo.put_the_files_in_animation", cli::JOGO_PUT_THE_FILES_IN_ANIMATION),
    ("cli.jogo.the_file_has_no_animations", cli::JOGO_THE_FILE_HAS_NO_ANIMATIONS),
    ("cli.jogo.animation_doesn_t_exist_in", cli::JOGO_ANIMATION_DOESN_T_EXIST_IN),
    ("cli.jogo.the_object_has_no_model", cli::JOGO_THE_OBJECT_HAS_NO_MODEL),
    ("cli.jogo.language_the_game_has_no", cli::JOGO_LANGUAGE_THE_GAME_HAS_NO),
    ("cli.jogo.inputs_key_doesn_t_exist", cli::JOGO_INPUTS_KEY_DOESN_T_EXIST),
    ("cli.jogo.time_is_up_the_run", cli::JOGO_TIME_IS_UP_THE_RUN),
    ("cli.jogo.the_scene_did_not_start", cli::JOGO_THE_SCENE_DID_NOT_START),
    ("cli.jogo.isn_t_on_the_screen", cli::JOGO_ISN_T_ON_THE_SCREEN),
    ("cli.jogo.capture_wasn_t_saved", cli::JOGO_CAPTURE_WASN_T_SAVED),
    ("cli.jogo.no_scene_is_loaded", cli::JOGO_NO_SCENE_IS_LOADED),
    ("cli.jogo.the_scene_has_nothing_to", cli::JOGO_THE_SCENE_HAS_NOTHING_TO),
    ("cli.jogo.mesh_didn_t_load", cli::JOGO_MESH_DIDN_T_LOAD),
    ("cli.jogo.mesh_has_no_uv", cli::JOGO_MESH_HAS_NO_UV),
    ("cli.jogo.model_has_no_second_uv", cli::JOGO_MODEL_HAS_NO_SECOND_UV),
    ("cli.jogo.only_a_shape_or_a", cli::JOGO_ONLY_A_SHAPE_OR_A),
    ("cli.jogo.the_scene_is_too_big_for_the_light", cli::JOGO_THE_SCENE_IS_TOO_BIG_FOR_THE_LIGHT),
    ("cli.jogo.the_scene_didn_t_open", cli::JOGO_THE_SCENE_DIDN_T_OPEN),
    ("cli.jogo.the_game_has_no_data", cli::JOGO_THE_GAME_HAS_NO_DATA),
    ("cli.jogo.the_game_has_no_data_2", cli::JOGO_THE_GAME_HAS_NO_DATA_2),
    ("cli.jogo.invalid_date_month_from_1", cli::JOGO_INVALID_DATE_MONTH_FROM_1),
    ("cli.jogo.has_a_goal", cli::JOGO_HAS_A_GOAL),
    ("cli.jogo.couldn_t_build_the_collider", cli::JOGO_COULDN_T_BUILD_THE_COLLIDER),
    ("cli.jogo.part_of_has_no_mesh", cli::JOGO_PART_OF_HAS_NO_MESH),
    ("cli.jogo.the_object_has_no_ik", cli::JOGO_THE_OBJECT_HAS_NO_IK),
    ("cli.jogo.the_ik_has_no_chain", cli::JOGO_THE_IK_HAS_NO_CHAIN),
    ("cli.jogo.scene", cli::JOGO_SCENE),
    ("cli.jogo.file_didn_t_load", cli::JOGO_FILE_DIDN_T_LOAD),
    ("cli.jogo.fixed_list", cli::JOGO_FIXED_LIST),
    ("cli.jogo.invalid_baked_light_image", cli::JOGO_INVALID_BAKED_LIGHT_IMAGE),
    ("cli.jogo.baked_light_image_is_cut", cli::JOGO_BAKED_LIGHT_IMAGE_IS_CUT),
    ("cli.jogo.shape_has_no_second_uv", cli::JOGO_SHAPE_HAS_NO_SECOND_UV),
    ("cli.jogo.lod_the_bevy_depth_shader", cli::JOGO_LOD_THE_BEVY_DEPTH_SHADER),
    ("cli.jogo.the_scene_has_no_camera", cli::JOGO_THE_SCENE_HAS_NO_CAMERA),
    ("cli.jogo.the_material_needs_a_map", cli::JOGO_THE_MATERIAL_NEEDS_A_MAP),
    ("cli.jogo.invalid_material", cli::JOGO_INVALID_MATERIAL),
    ("cli.jogo.invalid_color_use_rrggbb", cli::JOGO_INVALID_COLOR_USE_RRGGBB),
    ("cli.jogo.only_with_land", cli::JOGO_ONLY_WITH_LAND),
    ("cli.jogo.address_must_start_with", cli::JOGO_ADDRESS_MUST_START_WITH),
    ("cli.jogo.there_are_already_requests_waiting", cli::JOGO_THERE_ARE_ALREADY_REQUESTS_WAITING),
    ("cli.jogo.couldn_t_start_the_request", cli::JOGO_COULDN_T_START_THE_REQUEST),
    ("cli.jogo.there_are_already_open_connections", cli::JOGO_THERE_ARE_ALREADY_OPEN_CONNECTIONS),
    ("cli.jogo.couldn_t_open_the_connection", cli::JOGO_COULDN_T_OPEN_THE_CONNECTION),
    ("cli.jogo.connection_doesn_t_exist_it", cli::JOGO_CONNECTION_DOESN_T_EXIST_IT),
    ("cli.jogo.ws_send_needs_text_a", cli::JOGO_WS_SEND_NEEDS_TEXT_A),
    ("cli.jogo.connection_is_already_closed", cli::JOGO_CONNECTION_IS_ALREADY_CLOSED),
    ("cli.jogo.the_server_took_too_long", cli::JOGO_THE_SERVER_TOOK_TOO_LONG),
    ("cli.jogo.address_not_found_no_internet", cli::JOGO_ADDRESS_NOT_FOUND_NO_INTERNET),
    ("cli.jogo.the_server_refused_the_connection", cli::JOGO_THE_SERVER_REFUSED_THE_CONNECTION),
    ("cli.jogo.answer_too_big_limit_is", cli::JOGO_ANSWER_TOO_BIG_LIMIT_IS),
    ("cli.jogo.couldn_t_talk_to_the", cli::JOGO_COULDN_T_TALK_TO_THE),
    ("cli.jogo.at_least_one_point", cli::JOGO_AT_LEAST_ONE_POINT),
    ("cli.jogo.the_model_s_object_doesn", cli::JOGO_THE_MODEL_S_OBJECT_DOESN),
    ("cli.jogo.has_no_model", cli::JOGO_HAS_NO_MODEL),
    ("cli.jogo.model_is_still_loading", cli::JOGO_MODEL_IS_STILL_LOADING),
    ("cli.jogo.model_has_no_scene", cli::JOGO_MODEL_HAS_NO_SCENE),
    ("cli.jogo.the_model_of_has_no", cli::JOGO_THE_MODEL_OF_HAS_NO),
    ("cli.jogo.was_just_added", cli::JOGO_WAS_JUST_ADDED),
    ("cli.jogo.set_part_the_model_of", cli::JOGO_SET_PART_THE_MODEL_OF),
    ("cli.jogo.regions_the_files_didn_t", cli::JOGO_REGIONS_THE_FILES_DIDN_T),
    ("cli.jogo.not_a_glb_file", cli::JOGO_NOT_A_GLB_FILE),
    ("cli.jogo.glb_file_is_cut_short", cli::JOGO_GLB_FILE_IS_CUT_SHORT),
    ("cli.jogo.the_glb_has_no_index", cli::JOGO_THE_GLB_HAS_NO_INDEX),
    ("cli.jogo.accessor_without_count", cli::JOGO_ACCESSOR_WITHOUT_COUNT),
    ("cli.jogo.accessor_not_supported", cli::JOGO_ACCESSOR_NOT_SUPPORTED),
    ("cli.jogo.type_not_supported", cli::JOGO_TYPE_NOT_SUPPORTED),
    ("cli.jogo.accessor_without_data_sparse_is", cli::JOGO_ACCESSOR_WITHOUT_DATA_SPARSE_IS),
    ("cli.jogo.only_the_first_buffer_of", cli::JOGO_ONLY_THE_FIRST_BUFFER_OF),
    ("cli.jogo.animation_data_outside_the_file", cli::JOGO_ANIMATION_DATA_OUTSIDE_THE_FILE),
    ("cli.jogo.the_file_has_no_animations_2", cli::JOGO_THE_FILE_HAS_NO_ANIMATIONS_2),
    ("cli.jogo.no_bone_of_the_file", cli::JOGO_NO_BONE_OF_THE_FILE),
    ("cli.jogo.sampler_without_times", cli::JOGO_SAMPLER_WITHOUT_TIMES),
    ("cli.jogo.sampler_without_values", cli::JOGO_SAMPLER_WITHOUT_VALUES),
    ("cli.jogo.only_of_bones_exist_in", cli::JOGO_ONLY_OF_BONES_EXIST_IN),
    ("cli.jogo.director_target_doesn_t_exist", cli::JOGO_DIRECTOR_TARGET_DOESN_T_EXIST),
    ("cli.jogo.director_shot_type_doesn_t", cli::JOGO_DIRECTOR_SHOT_TYPE_DOESN_T),
    ("cli.jogo.has_no_camera_rail", cli::JOGO_HAS_NO_CAMERA_RAIL),
    ("cli.jogo.the_rail_of_has_no", cli::JOGO_THE_RAIL_OF_HAS_NO),
    ("cli.jogo.ensure_just_turned_it_on", cli::JOGO_ENSURE_JUST_TURNED_IT_ON),
    ("cli.jogo.shot_is_not_a_type", cli::JOGO_SHOT_IS_NOT_A_TYPE),
    ("cli.jogo.shot_the_target_is_missing", cli::JOGO_SHOT_THE_TARGET_IS_MISSING),
    ("cli.jogo.shot_target_doesn_t_exist", cli::JOGO_SHOT_TARGET_DOESN_T_EXIST),
    ("cli.jogo.screenshot_couldn_t_create", cli::JOGO_SCREENSHOT_COULDN_T_CREATE),
    ("cli.jogo.doesn_t_exist_use", cli::JOGO_DOESN_T_EXIST_USE),
    ("cli.jogo.test_player", cli::JOGO_TEST_PLAYER),
    ("cli.jogo.sound_doesn_t_exist", cli::JOGO_SOUND_DOESN_T_EXIST),
    ("cli.jogo.sound_didn_t_open_use", cli::JOGO_SOUND_DIDN_T_OPEN_USE),
    ("cli.jogo.sound_is_empty", cli::JOGO_SOUND_IS_EMPTY),
    ("cli.jogo.the_pack_styles_are_still", cli::JOGO_THE_PACK_STYLES_ARE_STILL),
    ("cli.jogo.set_theme_theme_doesn_t", cli::JOGO_SET_THEME_THEME_DOESN_T),
    ("cli.jogo.set_theme_theme_doesn_t_2", cli::JOGO_SET_THEME_THEME_DOESN_T_2),
    ("cli.jogo.style_doesn_t_exist_did", cli::JOGO_STYLE_DOESN_T_EXIST_DID),
    ("cli.jogo.style_isn_t_in_styles", cli::JOGO_STYLE_ISN_T_IN_STYLES),
    ("cli.jogo.style_image_isn_t_in", cli::JOGO_STYLE_IMAGE_ISN_T_IN),
    ("cli.jogo.heightmap_image_didn_t_load", cli::JOGO_HEIGHTMAP_IMAGE_DIDN_T_LOAD),
    ("cli.jogo.heightmap_image_is_empty_or", cli::JOGO_HEIGHTMAP_IMAGE_IS_EMPTY_OR),
    ("cli.jogo.timeline_clips_asks_for_but", cli::JOGO_TIMELINE_CLIPS_ASKS_FOR_BUT),
    ("cli.jogo.can_t_animate", cli::JOGO_CAN_T_ANIMATE),
    ("cli.jogo.was_just_read", cli::JOGO_WAS_JUST_READ),
    ("cli.jogo.needs_light", cli::JOGO_NEEDS_LIGHT),
    ("cli.jogo.needs_mesh_sprite_text_or", cli::JOGO_NEEDS_MESH_SPRITE_TEXT_OR),
    ("cli.jogo.invalid_value", cli::JOGO_INVALID_VALUE),
    ("cli.jogo.file_doesn_t_exist", cli::JOGO_FILE_DOESN_T_EXIST),
    ("cli.jogo.file_didn_t_load_2", cli::JOGO_FILE_DIDN_T_LOAD_2),
    ("cli.jogo.shader_parameter_image_doesn_t", cli::JOGO_SHADER_PARAMETER_IMAGE_DOESN_T),
    ("cli.jogo.the_object_has_no_shader", cli::JOGO_THE_OBJECT_HAS_NO_SHADER),
    ("cli.jogo.shader_has_an_error_see", cli::JOGO_SHADER_HAS_AN_ERROR_SEE),
    ("cli.jogo.shader_has_no_parameter_it", cli::JOGO_SHADER_HAS_NO_PARAMETER_IT),
    ("cli.jogo.parameter_image_doesn_t_exist", cli::JOGO_PARAMETER_IMAGE_DOESN_T_EXIST),
    ("cli.jogo.parameter", cli::JOGO_PARAMETER),
    ("cli.jogo.object_doesn_t_exist", cli::JOGO_OBJECT_DOESN_T_EXIST),
    ("cli.jogo.is_not_an_object_with", cli::JOGO_IS_NOT_AN_OBJECT_WITH),
    ("cli.jogo.speed_must_be_above_zero", cli::JOGO_SPEED_MUST_BE_ABOVE_ZERO),
    ("cli.jogo.has_no_tilemap", cli::JOGO_HAS_NO_TILEMAP),
    ("cli.jogo.has_no_model_or_sprite", cli::JOGO_HAS_NO_MODEL_OR_SPRITE),
    ("cli.jogo.the_network_only_works_inside", cli::JOGO_THE_NETWORK_ONLY_WORKS_INSIDE),
    ("cli.jogo.after_and_every_only_work", cli::JOGO_AFTER_AND_EVERY_ONLY_WORK),
    ("cli.jogo.this_script_has_no_function", cli::JOGO_THIS_SCRIPT_HAS_NO_FUNCTION),
    ("cli.jogo.more_than_100_calls_scheduled", cli::JOGO_MORE_THAN_100_CALLS_SCHEDULED),
    ("cli.jogo.the_game_has_no_language", cli::JOGO_THE_GAME_HAS_NO_LANGUAGE),
    ("cli.jogo.was_just_created_use_split", cli::JOGO_WAS_JUST_CREATED_USE_SPLIT),
    ("cli.jogo.part_of_is_already_the", cli::JOGO_PART_OF_IS_ALREADY_THE),
    ("cli.jogo.expected_the_number_play_sound", cli::JOGO_EXPECTED_THE_NUMBER_PLAY_SOUND),
    ("cli.jogo.the_http_post_body_must", cli::JOGO_THE_HTTP_POST_BODY_MUST),
    ("cli.jogo.ws_send_needs_text_a_2", cli::JOGO_WS_SEND_NEEDS_TEXT_A_2),
    ("cli.jogo.expected_a_number_got", cli::JOGO_EXPECTED_A_NUMBER_GOT),
    ("cli.jogo.invalid_number_infinite_or_nan", cli::JOGO_INVALID_NUMBER_INFINITE_OR_NAN),
    ("cli.jogo.expected_a_point_x_y", cli::JOGO_EXPECTED_A_POINT_X_Y),
    ("cli.jogo.the_network_has_points_0", cli::JOGO_THE_NETWORK_HAS_POINTS_0),
    ("cli.jogo.the_path_needs_at_least", cli::JOGO_THE_PATH_NEEDS_AT_LEAST),
    ("cli.jogo.path_with_more_than_500", cli::JOGO_PATH_WITH_MORE_THAN_500),
    ("cli.jogo.particle_effect_isn_t_in", cli::JOGO_PARTICLE_EFFECT_ISN_T_IN),
    ("cli.jogo.curve_doesn_t_exist_use", cli::JOGO_CURVE_DOESN_T_EXIST_USE),
    ("cli.jogo.field_doesn_t_exist_use", cli::JOGO_FIELD_DOESN_T_EXIST_USE),
    ("cli.jogo.yoyo_is_true_or_false", cli::JOGO_YOYO_IS_TRUE_OR_FALSE),
    ("cli.jogo.option_doesn_t_exist_use", cli::JOGO_OPTION_DOESN_T_EXIST_USE),
    ("cli.jogo.sequence_takes_up_to_200", cli::JOGO_SEQUENCE_TAKES_UP_TO_200),
    ("cli.jogo.is_true_or_false", cli::JOGO_IS_TRUE_OR_FALSE),
    ("cli.jogo.option_doesn_t_exist_use_2", cli::JOGO_OPTION_DOESN_T_EXIST_USE_2),
    ("cli.jogo.option_doesn_t_exist_use_3", cli::JOGO_OPTION_DOESN_T_EXIST_USE_3),
    ("cli.jogo.is_not_a_car_it", cli::JOGO_IS_NOT_A_CAR_IT),
    ("cli.jogo.has_no_wheel_use_all", cli::JOGO_HAS_NO_WHEEL_USE_ALL),
    ("cli.jogo.drive_is_true_or_false", cli::JOGO_DRIVE_IS_TRUE_OR_FALSE),
    ("cli.jogo.steer_is_true_or_false", cli::JOGO_STEER_IS_TRUE_OR_FALSE),
    ("cli.jogo.option_doesn_t_exist_use_4", cli::JOGO_OPTION_DOESN_T_EXIST_USE_4),
    ("cli.jogo.wheels_change_with_set_wheel", cli::JOGO_WHEELS_CHANGE_WITH_SET_WHEEL),
    ("cli.jogo.visible_is_true_or_false", cli::JOGO_VISIBLE_IS_TRUE_OR_FALSE),
    ("cli.jogo.option_doesn_t_exist_use_5", cli::JOGO_OPTION_DOESN_T_EXIST_USE_5),
    ("cli.jogo.set_model_expects_a_glb", cli::JOGO_SET_MODEL_EXPECTS_A_GLB),
    ("cli.jogo.has_no_link_from_to", cli::JOGO_HAS_NO_LINK_FROM_TO),
    ("cli.jogo.the_joint_needs_two_different", cli::JOGO_THE_JOINT_NEEDS_TWO_DIFFERENT),
    ("cli.jogo.has_no_rigidbody_the_joint", cli::JOGO_HAS_NO_RIGIDBODY_THE_JOINT),
    ("cli.jogo.came_from_a_map", cli::JOGO_CAME_FROM_A_MAP),
    ("cli.jogo.every_needs_a_time_above", cli::JOGO_EVERY_NEEDS_A_TIME_ABOVE),
    ("cli.jogo.has_no_color_needs_mesh", cli::JOGO_HAS_NO_COLOR_NEEDS_MESH),
    ("cli.jogo.has_no_light", cli::JOGO_HAS_NO_LIGHT),
    ("cli.jogo.has_no_timeline", cli::JOGO_HAS_NO_TIMELINE),
    ("cli.jogo.camera_zoom_needs_a_value", cli::JOGO_CAMERA_ZOOM_NEEDS_A_VALUE),
    ("cli.jogo.invalid_color_use_rrggbb_3", cli::JOGO_INVALID_COLOR_USE_RRGGBB_3),
    ("cli.jogo.shot_type_doesn_t_exist", cli::JOGO_SHOT_TYPE_DOESN_T_EXIST),
    ("cli.jogo.shake_doesn_t_exist_use", cli::JOGO_SHAKE_DOESN_T_EXIST_USE),
    ("cli.jogo.set_time_scale_needs_0", cli::JOGO_SET_TIME_SCALE_NEEDS_0),
    ("cli.jogo.style_doesn_t_exist_use", cli::JOGO_STYLE_DOESN_T_EXIST_USE),
    ("cli.jogo.kind_doesn_t_exist_use", cli::JOGO_KIND_DOESN_T_EXIST_USE),
    ("cli.jogo.quality_doesn_t_exist_use", cli::JOGO_QUALITY_DOESN_T_EXIST_USE),
    ("cli.jogo.object_isn_t_in_the", cli::JOGO_OBJECT_ISN_T_IN_THE),
    ("cli.jogo.template_isn_t_in_the", cli::JOGO_TEMPLATE_ISN_T_IN_THE),
    ("cli.jogo.didn_t_come_from_take", cli::JOGO_DIDN_T_COME_FROM_TAKE),
    ("cli.jogo.has_no_model_to_change", cli::JOGO_HAS_NO_MODEL_TO_CHANGE),
    ("cli.jogo.target_is_the_id_of", cli::JOGO_TARGET_IS_THE_ID_OF),
    ("cli.jogo.option_doesn_t_exist_use_6", cli::JOGO_OPTION_DOESN_T_EXIST_USE_6),
    ("cli.jogo.has_no_terrain_or_the", cli::JOGO_HAS_NO_TERRAIN_OR_THE),
    ("cli.jogo.tile_doesn_t_exist_the", cli::JOGO_TILE_DOESN_T_EXIST_THE),
    ("cli.jogo.column_row_is_outside_the", cli::JOGO_COLUMN_ROW_IS_OUTSIDE_THE),
    ("cli.jogo.paused_is_true_or_false", cli::JOGO_PAUSED_IS_TRUE_OR_FALSE),
    ("cli.jogo.option_doesn_t_exist_use_7", cli::JOGO_OPTION_DOESN_T_EXIST_USE_7),
    ("cli.jogo.has_no", cli::JOGO_HAS_NO),
    ("cli.jogo.offset_is_x_y", cli::JOGO_OFFSET_IS_X_Y),
    ("cli.jogo.option_doesn_t_exist_use_8", cli::JOGO_OPTION_DOESN_T_EXIST_USE_8),
    ("cli.jogo.vibration_strength_doesn_t_exist", cli::JOGO_VIBRATION_STRENGTH_DOESN_T_EXIST),
    ("cli.jogo.ad_type", cli::JOGO_AD_TYPE),
    ("cli.jogo.product_isn_t_in_services", cli::JOGO_PRODUCT_ISN_T_IN_SERVICES),
    ("cli.jogo.notify_seconds_from_1_to", cli::JOGO_NOTIFY_SECONDS_FROM_1_TO),
    ("cli.jogo.ad_result", cli::JOGO_AD_RESULT),
    ("cli.jogo.app_state", cli::JOGO_APP_STATE),
    ("cli.jogo.purchase_result", cli::JOGO_PURCHASE_RESULT),
    ("cli.jogo.script_didn_t_load", cli::JOGO_SCRIPT_DIDN_T_LOAD),
    ("cli.jogo.the_game_keeps_the_previous", cli::JOGO_THE_GAME_KEEPS_THE_PREVIOUS),
    ("cli.jogo.in_on_reload", cli::JOGO_IN_ON_RELOAD),
    ("cli.jogo.script_reloaded_on_object_s", cli::JOGO_SCRIPT_RELOADED_ON_OBJECT_S),
    ("cli.jogo.bot_write_fn_on_start", cli::JOGO_BOT_WRITE_FN_ON_START),
    ("cli.jogo.in", cli::JOGO_IN),
    ("cli.jogo.invalid_vibration_strength", cli::JOGO_INVALID_VIBRATION_STRENGTH),
    ("cli.jogo.track_must_be_snake_case", cli::JOGO_TRACK_MUST_BE_SNAKE_CASE),
    ("cli.jogo.phone_pack_states", cli::JOGO_PHONE_PACK_STATES),
    ("cli.jogo.the_phone_only_answers_inside", cli::JOGO_THE_PHONE_ONLY_ANSWERS_INSIDE),
    ("cli.jogo.screenshot_the_name_is_empty", cli::JOGO_SCREENSHOT_THE_NAME_IS_EMPTY),
    ("cli.jogo.screenshot_this_game_has_no", cli::JOGO_SCREENSHOT_THIS_GAME_HAS_NO),
    ("cli.jogo.the_game_has_no_language_2", cli::JOGO_THE_GAME_HAS_NO_LANGUAGE_2),
    ("cli.jogo.progress_wasn_t_saved", cli::JOGO_PROGRESS_WASN_T_SAVED),
    ("cli.jogo.expects_x_y_z_got", cli::JOGO_EXPECTS_X_Y_Z_GOT),
    ("cli.jogo.doesn_t_work_in_a", cli::JOGO_DOESN_T_WORK_IN_A),
    ("cli.jogo.is_inside", cli::JOGO_IS_INSIDE),
    ("cli.jogo.usage_forja_bake_project_folder", cli::JOGO_USAGE_FORJA_BAKE_PROJECT_FOLDER),
    ("cli.jogo.this_device_doesn_t_have", cli::JOGO_THIS_DEVICE_DOESN_T_HAVE),
    ("cli.jogo.phone_failed", cli::JOGO_PHONE_FAILED),
    ("cli.jogo.phone_background_thread", cli::JOGO_PHONE_BACKGROUND_THREAD),
    ("cli.jogo.image_doesn_t_exist", cli::JOGO_IMAGE_DOESN_T_EXIST),
    ("cli.jogo.no_folder_for_the_simulated", cli::JOGO_NO_FOLDER_FOR_THE_SIMULATED),
    ("cli.jogo.invalid_image_path_use_what", cli::JOGO_INVALID_IMAGE_PATH_USE_WHAT),
    ("cli.jogo.the_phone_background_thread_stopped", cli::JOGO_THE_PHONE_BACKGROUND_THREAD_STOPPED),
    ("cli.jogo.phone_vibrate_for_ms", cli::JOGO_PHONE_VIBRATE_FOR_MS),
    ("cli.jogo.service_name_is_empty_or", cli::JOGO_SERVICE_NAME_IS_EMPTY_OR),
    ("cli.jogo.phone_save_to_gallery", cli::JOGO_PHONE_SAVE_TO_GALLERY),
    ("cli.jogo.phone_share", cli::JOGO_PHONE_SHARE),
    ("cli.jogo.phone_native", cli::JOGO_PHONE_NATIVE),
    ("cli.jogo.phone_open_link", cli::JOGO_PHONE_OPEN_LINK),
    ("cli.jogo.phone_copy", cli::JOGO_PHONE_COPY),
    ("cli.jogo.open_url_can_t_be_opened", cli::JOGO_OPEN_URL_CAN_T_BE_OPENED),
    ("cli.jogo.open_url_a_link_was_opened", cli::JOGO_OPEN_URL_A_LINK_WAS_OPENED),
    ("cli.jogo.copy_text_the_text_has", cli::JOGO_COPY_TEXT_THE_TEXT_HAS),
    ("cli.jogo.set_max_fps_is_out_of", cli::JOGO_SET_MAX_FPS_IS_OUT_OF),
    ("cli.jogo.no_app_on_this_device_opens", cli::JOGO_NO_APP_ON_THIS_DEVICE_OPENS),
    ("cli.jogo.this_device_didn_t_copy", cli::JOGO_THIS_DEVICE_DIDN_T_COPY),
    ("barra.gerar_app.publicar", barra::GERAR_APP_PUBLICAR),
    ("publicar.titulo", publicar::TITULO),
    ("publicar.servidor_teste", publicar::SERVIDOR_TESTE),
    ("publicar.conferir", publicar::CONFERIR),
    ("publicar.conferido_ha", publicar::CONFERIDO_HA),
    ("publicar.revisar_enviar", publicar::REVISAR_ENVIAR),
    ("publicar.motivo.conectar", publicar::MOTIVO_CONECTAR),
    ("publicar.motivo.problemas", publicar::MOTIVO_PROBLEMAS),
    ("publicar.motivo.nada", publicar::MOTIVO_NADA),
    ("publicar.nav.visao", publicar::NAV_VISAO),
    ("publicar.nav.textos", publicar::NAV_TEXTOS),
    ("publicar.nav.capturas", publicar::NAV_CAPTURAS),
    ("publicar.nav.formularios", publicar::NAV_FORMULARIOS),
    ("publicar.nav.versao", publicar::NAV_VERSAO),
    ("publicar.nav.mudancas", publicar::NAV_MUDANCAS),
    ("publicar.nav.envios", publicar::NAV_ENVIOS),
    ("publicar.loja.nao_conectada", publicar::LOJA_NAO_CONECTADA),
    ("publicar.loja.conectada", publicar::LOJA_CONECTADA),
    ("publicar.loja.conectar", publicar::LOJA_CONECTAR),
    ("publicar.loja.app_nao_existe", publicar::LOJA_APP_NAO_EXISTE),
    ("publicar.loja.criar_no_site", publicar::LOJA_CRIAR_NO_SITE),
    ("publicar.loja.chave_recusada", publicar::LOJA_CHAVE_RECUSADA),
    ("publicar.loja.sem_internet", publicar::LOJA_SEM_INTERNET),
    ("publicar.conectar.escolher_chave", publicar::CONECTAR_ESCOLHER_CHAVE),
    ("publicar.conectar.ok", publicar::CONECTAR_OK),
    ("publicar.salvo_chaves", publicar::SALVO_CHAVES),
    ("publicar.trocar", publicar::TROCAR),
    ("publicar.pronto.titulo", publicar::PRONTO_TITULO),
    ("publicar.campo.longo", publicar::CAMPO_LONGO),
    ("publicar.campo.longo_bytes", publicar::CAMPO_LONGO_BYTES),
    ("publicar.campo.falta", publicar::CAMPO_FALTA),
    ("publicar.copiar_de", publicar::COPIAR_DE),
    ("publicar.mesmas_capturas", publicar::MESMAS_CAPTURAS),
    ("publicar.captura.tamanho_errado", publicar::CAPTURA_TAMANHO_ERRADO),
    ("publicar.captura.jogando", publicar::CAPTURA_JOGANDO),
    ("publicar.captura.nova", publicar::CAPTURA_NOVA),
    ("publicar.captura.cru_nota", publicar::CAPTURA_CRU_NOTA),
    ("publicar.captura.cru_salvas", publicar::CAPTURA_CRU_SALVAS),
    ("publicar.captura.cru_linha", publicar::CAPTURA_CRU_LINHA),
    ("publicar.mostrar_pasta", publicar::MOSTRAR_PASTA),
    ("publicar.trilha.producao_alcance", publicar::TRILHA_PRODUCAO_ALCANCE),
    ("publicar.trilha.alcance_dica", publicar::TRILHA_ALCANCE_DICA),
    ("publicar.build.ja_usado", publicar::BUILD_JA_USADO),
    ("publicar.build.subir_para", publicar::BUILD_SUBIR_PARA),
    ("publicar.mudancas.comparado_ha", publicar::MUDANCAS_COMPARADO_HA),
    ("publicar.mudancas.comparar", publicar::MUDANCAS_COMPARAR),
    ("publicar.mudancas.vazio", publicar::MUDANCAS_VAZIO),
    ("publicar.publico", publicar::PUBLICO),
    ("publicar.confirmar.titulo", publicar::CONFIRMAR_TITULO),
    ("publicar.confirmar.sem_volta", publicar::CONFIRMAR_SEM_VOLTA),
    ("publicar.confirmar.marcar", publicar::CONFIRMAR_MARCAR),
    ("publicar.confirmar.enviar", publicar::CONFIRMAR_ENVIAR),
    ("publicar.confirmar.enviar_teste", publicar::CONFIRMAR_ENVIAR_TESTE),
    ("publicar.confirmar.mudou", publicar::CONFIRMAR_MUDOU),
    ("publicar.enviando", publicar::ENVIANDO),
    ("publicar.parar_depois", publicar::PARAR_DEPOIS),
    ("publicar.fim.ok", publicar::FIM_OK),
    ("publicar.fim.parcial", publicar::FIM_PARCIAL),
    ("publicar.fim.nada", publicar::FIM_NADA),
    ("publicar.fim.resto_ok", publicar::FIM_RESTO_OK),
    ("publicar.reenviar", publicar::REENVIAR),
    ("publicar.ia.pede", publicar::IA_PEDE),
    ("publicar.ia.pedido", publicar::IA_PEDIDO),
    ("publicar.ia.nao_enviar", publicar::IA_NAO_ENVIAR),
    ("publicar.envios.vazio", publicar::ENVIOS_VAZIO),
    ("publicar.campo.nome", publicar::CAMPO_NOME),
    ("publicar.campo.subtitulo", publicar::CAMPO_SUBTITULO),
    ("publicar.campo.palavras", publicar::CAMPO_PALAVRAS),
    ("publicar.campo.desc_curta", publicar::CAMPO_DESC_CURTA),
    ("publicar.campo.desc_completa", publicar::CAMPO_DESC_COMPLETA),
    ("publicar.campo.promo", publicar::CAMPO_PROMO),
    ("publicar.campo.novidades", publicar::CAMPO_NOVIDADES),
    ("publicar.campo.url_suporte", publicar::CAMPO_URL_SUPORTE),
    ("publicar.campo.url_marketing", publicar::CAMPO_URL_MARKETING),
    ("publicar.campo.url_privacidade", publicar::CAMPO_URL_PRIVACIDADE),
    ("publicar.form.idade", publicar::FORM_IDADE),
    ("publicar.form.privacidade", publicar::FORM_PRIVACIDADE),
    ("publicar.form.anuncios", publicar::FORM_ANUNCIOS),
    ("publicar.form.publico_alvo", publicar::FORM_PUBLICO_ALVO),
    ("publicar.form.cripto", publicar::FORM_CRIPTO),
    ("publicar.form.revisao", publicar::FORM_REVISAO),
    ("publicar.form.do_projeto", publicar::FORM_DO_PROJETO),
    ("publicar.form.respondido", publicar::FORM_RESPONDIDO),
    ("publicar.form.nao_respondido", publicar::FORM_NAO_RESPONDIDO),
    ("publicar.form.mudou", publicar::FORM_MUDOU),
    ("publicar.form.responder", publicar::FORM_RESPONDER),
    ("publicar.form.revisar", publicar::FORM_REVISAR),
    ("publicar.form.por_que", publicar::FORM_POR_QUE),
    ("publicar.form.so_voce", publicar::FORM_SO_VOCE),
    ("publicar.form.so_no_site", publicar::FORM_SO_NO_SITE),
    ("publicar.form.so_no_site_dica", publicar::FORM_SO_NO_SITE_DICA),
    ("publicar.form.feito_no_site", publicar::FORM_FEITO_NO_SITE),
    ("publicar.resposta.nao", publicar::RESPOSTA_NAO),
    ("publicar.resposta.as_vezes", publicar::RESPOSTA_AS_VEZES),
    ("publicar.resposta.frequente", publicar::RESPOSTA_FREQUENTE),
    ("publicar.idade.advertising", publicar::IDADE_ADVERTISING),
    ("publicar.idade.alcohol", publicar::IDADE_ALCOHOL),
    ("publicar.idade.contests", publicar::IDADE_CONTESTS),
    ("publicar.idade.gambling", publicar::IDADE_GAMBLING),
    ("publicar.idade.gambling_simulated", publicar::IDADE_GAMBLING_SIMULATED),
    ("publicar.idade.weapons", publicar::IDADE_WEAPONS),
    ("publicar.idade.health", publicar::IDADE_HEALTH),
    ("publicar.idade.loot_box", publicar::IDADE_LOOT_BOX),
    ("publicar.idade.medical", publicar::IDADE_MEDICAL),
    ("publicar.idade.messaging", publicar::IDADE_MESSAGING),
    ("publicar.idade.parental", publicar::IDADE_PARENTAL),
    ("publicar.idade.age_assurance", publicar::IDADE_AGE_ASSURANCE),
    ("publicar.idade.profanity", publicar::IDADE_PROFANITY),
    ("publicar.idade.sexual", publicar::IDADE_SEXUAL),
    ("publicar.idade.sexual_graphic", publicar::IDADE_SEXUAL_GRAPHIC),
    ("publicar.idade.social", publicar::IDADE_SOCIAL),
    ("publicar.idade.location", publicar::IDADE_LOCATION),
    ("publicar.idade.dating", publicar::IDADE_DATING),
    ("publicar.idade.horror", publicar::IDADE_HORROR),
    ("publicar.idade.mature", publicar::IDADE_MATURE),
    ("publicar.idade.web", publicar::IDADE_WEB),
    ("publicar.idade.ugc", publicar::IDADE_UGC),
    ("publicar.idade.violence_cartoon", publicar::IDADE_VIOLENCE_CARTOON),
    ("publicar.idade.violence_realistic", publicar::IDADE_VIOLENCE_REALISTIC),
    ("publicar.idade.violence_graphic", publicar::IDADE_VIOLENCE_GRAPHIC),
    ("publicar.cripto.usa", publicar::CRIPTO_USA),
    ("publicar.cripto.usa_dica", publicar::CRIPTO_USA_DICA),
    ("publicar.cripto.isenta", publicar::CRIPTO_ISENTA),
    ("publicar.anuncios.tem", publicar::ANUNCIOS_TEM),
    ("publicar.anuncios.tem_dica", publicar::ANUNCIOS_TEM_DICA),
    ("publicar.anuncios.rastreio", publicar::ANUNCIOS_RASTREIO),
    ("publicar.publico_alvo.idades", publicar::PUBLICO_ALVO_IDADES),
    ("publicar.publico_alvo.criancas", publicar::PUBLICO_ALVO_CRIANCAS),
    ("publicar.revisao.contato", publicar::REVISAO_CONTATO),
    ("publicar.revisao.telefone_dica", publicar::REVISAO_TELEFONE_DICA),
    ("publicar.revisao.conta_demo", publicar::REVISAO_CONTA_DEMO),
    ("publicar.revisao.usuario", publicar::REVISAO_USUARIO),
    ("publicar.revisao.senha", publicar::REVISAO_SENHA),
    ("publicar.revisao.senha_dica", publicar::REVISAO_SENHA_DICA),
    ("publicar.revisao.notas", publicar::REVISAO_NOTAS),
    ("desempenho.limite.draw_calls", desempenho::LIMITE_DRAW_CALLS),
    ("desempenho.limite.triangles", desempenho::LIMITE_TRIANGLES),
    ("desempenho.limite.objects", desempenho::LIMITE_OBJECTS),
    ("desempenho.limite.shadow_lights", desempenho::LIMITE_SHADOW_LIGHTS),
    ("desempenho.limite.memory_mb", desempenho::LIMITE_MEMORY_MB),
    ("comp.ragdoll", comp::RAGDOLL),
    ("comp.cloth", comp::CLOTH),
    ("campo.active", campo::ACTIVE),
    ("campo.looseness", campo::LOOSENESS),
    ("campo.thickness", campo::THICKNESS),
    ("campo.pin", campo::PIN),
    ("campo.stiffness", campo::STIFFNESS),
    ("campo.gust", campo::GUST),
    ("campo.colliders", campo::COLLIDERS),
    ("opcao.top_corners", opcao::TOP_CORNERS),
    ("comp.spring_bones", comp::SPRING_BONES),
    ("campo.first_bone", campo::FIRST_BONE),
    ("campo.on_bone", campo::ON_BONE),
    ("campo.to_bone", campo::TO_BONE),
    ("campo.damping", campo::DAMPING),
    ("campo.max_angle", campo::MAX_ANGLE),
    ("problema.spring_without_model", problema::SPRING_WITHOUT_MODEL),
    ("conserto.spring_without_model", conserto::SPRING_WITHOUT_MODEL),
    ("problema.spring_value", problema::SPRING_VALUE),
    ("conserto.spring_value", conserto::SPRING_VALUE),
    ("comp.bone_attachment", comp::BONE_ATTACHMENT),
    ("problema.bone_attachment_without_model", problema::BONE_ATTACHMENT_WITHOUT_MODEL),
    ("conserto.bone_attachment_without_model", conserto::BONE_ATTACHMENT_WITHOUT_MODEL),
    ("comp.reverb_zone", comp::REVERB_ZONE),
    ("campo.doppler", campo::DOPPLER),
    ("campo.reverb", campo::REVERB),
    ("campo.level", campo::LEVEL),
    ("campo.fade_zone", campo::FADE_ZONE),
    ("campo.room_eco", campo::ROOM_ECO),
    ("campo.damping_eco", campo::DAMPING_ECO),
    ("campo.level_eco", campo::LEVEL_ECO),
    ("problema.reverb_value", problema::REVERB_VALUE),
    ("conserto.reverb_value", conserto::REVERB_VALUE),
    ("problema.doppler_without_far", problema::DOPPLER_WITHOUT_FAR),
    ("conserto.doppler_without_far", conserto::DOPPLER_WITHOUT_FAR),
    ("comp.scatter", comp::SCATTER),
    ("campo.random_turn", campo::RANDOM_TURN),
    ("campo.tilt", campo::TILT),
    ("campo.vary_color", campo::VARY_COLOR),
    ("campo.on_ground", campo::ON_GROUND),
    ("campo.ground_tag", campo::GROUND_TAG),
    ("campo.reach", campo::REACH),
    ("campo.follow_slope", campo::FOLLOW_SLOPE),
    ("campo.sink", campo::SINK),
    ("campo.mask_image", campo::MASK_IMAGE),
    ("campo.seed", campo::SEED),
    ("problema.scatter_value", problema::SCATTER_VALUE),
    ("conserto.scatter_value", conserto::SCATTER_VALUE),
    ("problema.scatter_source", problema::SCATTER_SOURCE),
    ("conserto.scatter_source", conserto::SCATTER_SOURCE),
    ("problema.scatter_lod", problema::SCATTER_LOD),
    ("conserto.scatter_lod", conserto::SCATTER_LOD),
    ("problema.scatter_collider", problema::SCATTER_COLLIDER),
    ("conserto.scatter_collider", conserto::SCATTER_COLLIDER),
    ("problema.scatter_color", problema::SCATTER_COLOR),
    ("conserto.scatter_color", conserto::SCATTER_COLOR),
    ("problema.scatter_no_ground", problema::SCATTER_NO_GROUND),
    ("conserto.scatter_no_ground", conserto::SCATTER_NO_GROUND),
    ("add.modelo_texto", add::MODELO_TEXTO),
    ("escultura.titulo", escultura::TITULO),
    ("escultura.recolher", escultura::RECOLHER),
    ("escultura.puxar", escultura::PUXAR),
    ("escultura.borda", escultura::BORDA),
    ("escultura.arredondar", escultura::ARREDONDAR),
    ("escultura.dica", escultura::DICA),
    ("escultura.dica_puxar", escultura::DICA_PUXAR),
    ("escultura.dica_borda", escultura::DICA_BORDA),
    ("escultura.dica_arredondar", escultura::DICA_ARREDONDAR),
    ("escultura.dica_copia", escultura::DICA_COPIA),
    ("escultura.quanto_puxa", escultura::QUANTO_PUXA),
    ("escultura.quanto_borda", escultura::QUANTO_BORDA),
    ("escultura.quanto_arredonda", escultura::QUANTO_ARREDONDA),
    ("escultura.sem_medidas", escultura::SEM_MEDIDAS),
    ("escultura.erro", escultura::ERRO),
    ("escultura.abrir_texto", escultura::ABRIR_TEXTO),
    ("escultura.peso_um", escultura::PESO_UM),
    ("escultura.peso_varios", escultura::PESO_VARIOS),
];


/// Idioma do editor: 0 = portugues, 1 = ingles. Muda na hora (Preferencias > Geral); nada roda por quadro.
#[cfg(not(test))]
static IDIOMA: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
#[cfg(not(test))]
pub fn idioma() -> usize { IDIOMA.load(std::sync::atomic::Ordering::Relaxed) as usize }
#[cfg(not(test))]
pub fn trocar_idioma(i: usize) { IDIOMA.store(i.min(1) as u8, std::sync::atomic::Ordering::Relaxed); }
// Nos testes, o idioma vale so na linha de execucao do teste: a foto em ingles nao troca o texto dos outros.
#[cfg(test)]
thread_local! { static IDIOMA: std::cell::Cell<u8> = const { std::cell::Cell::new(0) }; }
#[cfg(test)]
pub fn idioma() -> usize { IDIOMA.with(|i| i.get()) as usize }
#[cfg(test)]
pub fn trocar_idioma(i: usize) { IDIOMA.with(|c| c.set(i.min(1) as u8)); }

/// Um texto da interface em portugues e ingles. Vira `&str` sozinho (Deref) no idioma atual; onde precisa
/// de `&'static str`, use `.get()`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Txt(pub [&'static str; 2]);
impl Txt {
    pub fn get(self) -> &'static str { self.0[idioma()] }
    pub fn pt(self) -> &'static str { self.0[0] }
}
impl std::ops::Deref for Txt { type Target = str; fn deref(&self) -> &str { self.get() } }
impl AsRef<str> for Txt { fn as_ref(&self) -> &str { self.get() } }
impl std::fmt::Display for Txt { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(self.get()) } }
impl From<Txt> for String { fn from(t: Txt) -> String { t.get().into() } }
impl From<Txt> for &'static str { fn from(t: Txt) -> &'static str { t.get() } }
impl From<Txt> for bevy_egui::egui::WidgetText { fn from(t: Txt) -> Self { t.get().into() } }
impl From<Txt> for bevy_egui::egui::RichText { fn from(t: Txt) -> Self { t.get().into() } }
impl PartialEq<str> for Txt { fn eq(&self, o: &str) -> bool { self.get() == o } }
impl PartialEq<&str> for Txt { fn eq(&self, o: &&str) -> bool { self.get() == *o } }
impl PartialEq<Txt> for &str { fn eq(&self, o: &Txt) -> bool { *self == o.get() } }
impl serde::Serialize for Txt { fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> { s.serialize_str(self.get()) } }

/// Troca cada `{nome}` do texto pelo valor: `preencher(status::FPS, &[("n", &60)])`.
pub fn preencher(texto: impl AsRef<str>, valores: &[(&str, &dyn std::fmt::Display)]) -> String {
    let mut t = texto.as_ref().to_string();
    for (k, v) in valores { t = t.replace(&format!("{{{k}}}"), &v.to_string()); }
    t
}
/// Escolhe a forma `_um` ou `_varios` pela quantidade.
pub fn plural<T>(n: usize, um: T, varios: T) -> T { if n == 1 { um } else { varios } }

#[cfg(test)]
mod tests {
    use super::*;
    fn catalogo(doc: &str) -> Vec<(String, String)> {
        doc.lines().filter_map(|l| {
            let r = l.strip_prefix("| `")?;
            let (k, resto) = r.split_once("` | ")?;
            let t = resto.split(" |").next()?.trim().replace("\\n", "\n");
            k.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.').then(|| (k.to_string(), t))
        }).collect()
    }
    #[test]
    fn igual_ao_catalogo() {
        let linhas = catalogo(include_str!("../../../../docs/TEXTS.md"));
        let gerado: Vec<(String, String)> = TODOS.iter().map(|(k, t)| (k.to_string(), t.pt().to_string())).collect();
        assert_eq!(gerado, linhas, "docs/TEXTS.md mudou: rode python3 crates/forja_editor/generate_texts.py");
    }
    /// Ingles: so chaves que existem no portugues, as mesmas {variaveis} e nunca vazio; o que falta cai no
    /// portugues.
    #[test]
    fn ingles_bate_com_o_portugues() {
        let en = catalogo(include_str!("../../../../docs/TEXTS_EN.md"));
        let vars = |t: &str| { let mut v: Vec<String> = t.split('{').skip(1).filter_map(|x| x.split_once('}').map(|y| y.0.to_string())).collect(); v.sort(); v };
        for (k, t) in &en {
            let Some((_, pt)) = TODOS.iter().find(|(c, _)| c == k) else { panic!("{k} existe so no TEXTS_EN.md") };
            assert_eq!(vars(t), vars(pt.pt()), "{k}: as variaveis do ingles e do portugues sao diferentes");
            assert_eq!(pt.0[1], t, "{k}: rode python3 crates/forja_editor/generate_texts.py");
        }
        for (k, t) in TODOS { assert!(!t.0[0].is_empty() && !t.0[1].is_empty(), "{k} vazio"); }
    }
    /// Sem mexer no idioma global (os testes rodam juntos): cada texto guarda os dois idiomas.
    #[test]
    fn cada_texto_tem_os_dois_idiomas() {
        assert_eq!(comum::CANCELAR.0, ["Cancelar", "Cancel"]);
        assert_eq!(comum::CANCELAR.0[idioma()], comum::CANCELAR.get());
        trocar_idioma(1);
        assert_eq!(&*comum::CANCELAR, "Cancel");
        trocar_idioma(0);
        assert_eq!(comum::CANCELAR.to_string(), "Cancelar");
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
