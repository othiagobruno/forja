//! Funcoes que os scripts Rhai enxergam. Fonte unica: o motor confere o registro contra esta lista
//! (teste em forja_runtime), e o manual da IA, o autocompletar do editor e a validacao saem daqui.
//!
//! Nome de parametro diz o tipo: `id`, `id2` e `molde` sao ids de objeto; `acao` e nome de botao ou
//! joystick; `funcao` e uma funcao do proprio script; `curva` e um nome de curva; `tag`, `arquivo`, `nome` (variavel ou progresso) e `cena` sao textos de outro tipo.

/// Uma funcao de script. Funcoes com o mesmo nome e numero diferente de parametros sao entradas separadas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Func {
    pub name: &'static str,
    pub params: &'static [&'static str],
    /// O que devolve, em palavras curtas. Vazio = nada
    pub returns: &'static str,
    pub doc: &'static str,
    pub group: &'static str,
}

impl Func {
    /// `nome(a, b)`
    pub fn signature(&self) -> String { format!("{}({})", self.name, self.params.join(", ")) }
    /// Posicoes dos parametros que recebem id de objeto.
    pub fn object_params(&self) -> impl Iterator<Item = usize> + '_ {
        self.params.iter().enumerate().filter(|(_, p)| matches!(**p, "id" | "id2" | "molde")).map(|(i, _)| i)
    }
}

const fn f(group: &'static str, name: &'static str, params: &'static [&'static str], returns: &'static str, doc: &'static str) -> Func {
    Func { name, params, returns, doc, group }
}
const XYZ: &[&str] = &["id", "x", "y", "z"];

pub const FUNCS: &[Func] = &[
    f("Objeto", "position", &["id"], "#{x, y, z}", "Posição do objeto em metros."),
    f("Objeto", "rotation", &["id"], "#{x, y, z}", "Rotação do objeto em graus."),
    f("Objeto", "alpha", &["id"], "número", "Quanto o objeto aparece: 1 = inteiro, 0 = invisível (muda com fade_to)."),
    f("Objeto", "set_position", XYZ, "", "Teleporta o objeto, sem física."),
    f("Objeto", "translate", XYZ, "", "Move o objeto somando x, y, z à posição, sem física."),
    f("Objeto", "set_rotation", XYZ, "", "Gira o objeto para estes graus."),
    f("Objeto", "set_scale", XYZ, "", "Muda o tamanho; 1 = original. Mínimo 0,001."),
    f("Objeto", "world_position", &["id"], "#{x, y, z}", "Posição no mundo, mesmo de um filho (position de um filho é em relação ao pai)."),
    f("Objeto", "forward", &["id"], "#{x, y, z}", "Direção para onde o objeto aponta (-z dele), com tamanho 1."),
    f("Objeto", "look_at", XYZ, "", "Vira a frente do objeto para este ponto do mundo. Para não inclinar, passe o próprio y."),
    f("Movimento suave", "move_to", &["id", "x", "y", "z", "segundos"], "", "Leva o objeto até esta posição, suave no começo e no fim. Corpo cinemático carrega e empurra quem encosta."),
    f("Movimento suave", "move_to", &["id", "x", "y", "z", "segundos", "curva"], "", "Com curva: linear, smooth, in, out, in_out, cubic_in, cubic_out, cubic_in_out, back_in, back, back_in_out, elastic_in, elastic, bounce_in ou bounce."),
    f("Movimento suave", "rotate_to", &["id", "x", "y", "z", "segundos"], "", "Gira até estes graus pelo caminho mais curto. Volta completa: set_spin."),
    f("Movimento suave", "rotate_to", &["id", "x", "y", "z", "segundos", "curva"], "", "O mesmo, com curva."),
    f("Movimento suave", "scale_to", &["id", "x", "y", "z", "segundos"], "", "Muda o tamanho aos poucos."),
    f("Movimento suave", "scale_to", &["id", "x", "y", "z", "segundos", "curva"], "", "O mesmo, com curva."),
    f("Movimento suave", "fade_to", &["id", "alfa", "segundos"], "", "Some ou aparece aos poucos: alfa 0 = invisível, 1 = inteiro. Vale para o objeto, os filhos e a interface dele."),
    f("Movimento suave", "fade_to", &["id", "alfa", "segundos", "curva"], "", "O mesmo, com curva."),
    f("Movimento suave", "color_to", &["id", "cor", "segundos"], "", "Muda a cor (#rrggbb) aos poucos: mesh, sprite, texto ou luz."),
    f("Movimento suave", "color_to", &["id", "cor", "segundos", "curva"], "", "O mesmo, com curva."),
    f("Movimento suave", "light_to", &["id", "intensidade", "segundos"], "", "Muda a força da luz aos poucos (lux no sol, lumens na pontual e no spot)."),
    f("Movimento suave", "light_to", &["id", "intensidade", "segundos", "curva"], "", "O mesmo, com curva."),
    f("Movimento suave", "tween", &["id", "campo", "valor", "segundos"], "", "Anima um campo: position, rotation, scale ([x, y, z]), color (\"#rrggbb\"), intensity ou alpha (número)."),
    f("Movimento suave", "tween", &["id", "campo", "valor", "segundos", "opcoes"], "", "O mesmo, com #{curve: \"bounce\", delay: 0.5, repeat: 3, yoyo: true, name: \"pulo\"}. repeat 0 = sem fim; yoyo = vai e volta. No fim chama on_tween_end(name)."),
    f("Movimento suave", "sequence", &["id", "passos"], "", "Passos um depois do outro: #{field: \"scale\", to: 1.2, secs: 0.2, curve: \"back\"}, #{wait: 0.5}, ou uma lista de passos que andam juntos. No fim chama on_tween_end(\"sequence\")."),
    f("Movimento suave", "sequence", &["id", "passos", "opcoes"], "", "O mesmo, com as opções do tween (curve vale para os passos sem curva; repeat e yoyo valem para a sequência toda)."),
    f("Movimento suave", "tweening", &["id"], "verdadeiro ou falso", "Tem animação (tween, move_to, sequence ou linha do tempo) andando no objeto."),
    f("Movimento suave", "stop", &["id"], "", "Interrompe go_to, follow, move_to, rotate_to, scale_to, fade_to, color_to, light_to, tween, sequence e a linha do tempo onde estiverem."),
    f("Linha do tempo", "play_timeline", &["id"], "", "Toca do começo a linha do tempo (componente timeline) do objeto. No fim, sem loop, chama on_timeline_end()."),
    f("Linha do tempo", "stop_timeline", &["id"], "", "Para a linha do tempo onde ela está."),
    f("Objeto", "color", &["id"], "texto", "Cor atual (#rrggbb) do mesh, sprite, texto ou luz, mesmo no meio de color_to."),
    f("Objeto", "intensity", &["id"], "número", "Força atual da luz do objeto."),
    f("Câmera", "camera_follow", &["id"], "", "A câmera segue o objeto com suavidade, mantendo a distância de agora. \"\" para de seguir. Ajuste fino no componente camera_rig."),
    f("Câmera", "camera_follow", &["id", "x", "y", "z"], "", "O mesmo, a esta distância do objeto, em metros."),
    f("Câmera", "camera_look_at", &["id"], "", "A câmera vira e continua olhando para o objeto. \"\" para de olhar."),
    f("Câmera", "shake", &["forca", "segundos"], "", "Treme a câmera: força de 0 a 1 (0,3 = leve, 1 = explosão), sumindo até o fim do tempo."),
    f("Câmera", "camera_zoom", &["vezes", "segundos"], "", "Zoom suave: 1 = normal, 2 = aproxima o dobro, 0,5 = afasta."),
    f("Câmera", "camera_to", &["id", "segundos"], "", "Passa suave para o ponto de vista de outro objeto (outra câmera ou um objeto vazio) e fica nele. 0 = corte seco. O id da própria câmera volta ao normal."),
    f("Câmera", "camera_to", &["id", "segundos", "curva"], "", "O mesmo, com curva."),
    f("Câmera", "camera_shot", &["id", "tipo"], "", "Corte seco para um plano pronto que acompanha o objeto: chase (atrás, com atraso), side (lateral), top (de cima), low (rasante), orbit (gira em volta), fixed (parada olhando, tipo câmera de rua), dolly (aproxima), crane (sobe), mount (presa ao objeto, sem atraso) ou free (câmera livre: arrastar gira, pinça aproxima, joystick anda)."),
    f("Câmera", "camera_shot", &["id", "tipo", "segundos"], "", "O mesmo, passando suave em tantos segundos (0 = corte seco)."),
    f("Câmera", "camera_shot", &["id", "tipo", "segundos", "opcoes"], "", "O mesmo, com #{distance: 8, height: 2, fov: 40, to: 3, speed: 4, point: [0, 3, 10], roll: 10, action: \"mover\"}: to é a distância final do dolly ou a altura final do crane; speed, os segundos do movimento (orbit: graus por segundo quando ninguém mexe; arrastar o dedo gira e a pinça aproxima); point, o ponto do fixed ou o deslocamento do mount no objeto (-z é a frente); roll inclina a imagem; action é o joystick que anda com a câmera free."),
    f("Câmera", "shake", &["nome"], "", "Tremida pronta: \"explosao\", \"passo\", \"terremoto\" (segura 3 s), \"batida\" ou \"leve\"."),
    f("Câmera", "hit_stop", &["segundos"], "", "Congela o jogo um instante no impacto (0,05 a 0,15 s dá peso ao golpe) e volta à velocidade de antes."),
    f("Câmera", "camera_director", &["id"], "", "Diretor automático: a câmera escolhe sozinha os cortes entre os planos prontos acompanhando o objeto, com câmera lenta nas curvas fechadas. \"\" desliga."),
    f("Câmera", "camera_director", &["id", "opcoes"], "", "O mesmo, com #{shots: [\"chase\", \"side\", \"top\"], min: 2.5, max: 4.5, slow_motion: true, rivals: [\"policia1\"]}: min e max são os segundos de cada plano; rivals passando raspando também ganham câmera lenta."),
    f("Câmera", "camera_focus", &["id"], "", "Põe este objeto em foco (com desfoque ligado no visual da câmera). \"\" volta ao foco automático no alvo."),
    f("Câmera", "set_time_scale", &["valor"], "", "Câmera lenta: 1 = normal, 0,3 = lenta, 2 = rápida. 0 = pausa do mundo: física, animações e relógio param, mas as telas e os scripts seguem (on_update com dt 0) para a tela de pausa responder. Vale para o jogo todo até mudar de novo."),
    f("Câmera", "play_rail", &["id"], "", "A câmera passeia pelo trilho (camera_rail) deste objeto; no fim volta ao normal em blend_time segundos."),
    f("Câmera", "stop_rail", &[], "", "Para o passeio do trilho e a câmera volta ao normal."),
    f("Câmera", "screenshot", &[], "texto", "Grava o próximo quadro da tela em PNG e devolve o caminho do arquivo. No forja run vai para a pasta de saída e aparece em screenshots; no jogo, na pasta capturas."),
    f("Câmera", "screenshot", &["nome"], "texto", "O mesmo, com o nome do arquivo (sem .png)."),
    f("Câmera", "fade_screen", &["cor", "alfa", "segundos"], "", "Cobre a tela com uma cor (#000000 preto, #ffffff branco): alfa 1 = tela toda, 0 = some. Passa de uma cena para outra."),
    f("Câmera", "camera_info", &[], "#{zoom, shake, fade, view, follow, look, rail, time_scale, director, focus, orbit, pulled}", "Estado da câmera: zoom, tremida, quanto a tela está coberta, que plano mostra, quem segue e olha, trilho, velocidade do tempo, diretor ligado, distância do foco, giro do jogador (graus) e se uma parede puxou a câmera para perto."),
    f("Luz e visual", "set_visual", &["nome"], "", "Troca o estilo da câmera: \"dia\", \"por_do_sol\", \"noite\", \"retro\" ou \"neutro\" (aceita com acento). O sol com time_of_day vai junto para a hora do estilo."),
    f("Luz e visual", "set_time_of_day", &["horas"], "", "Muda a hora do sol (light directional com time_of_day), de 0 a 24: 6 nasce, 12 meio-dia, 18 se põe. O céu e a névoa acompanham."),
    f("Luz e visual", "time_of_day", &[], "número", "Hora atual do sol, de 0 a 24 (anda sozinha com day_seconds). -1 = a cena não tem sol com time_of_day."),
    f("Luz e visual", "light_flicker", &["id", "forca", "velocidade"], "", "A luz pisca como tocha: força de 0 a 1 (1 = apaga de vez), velocidade em vezes por segundo. light_flicker(id, 0, 0) para."),
    f("Luz e visual", "light_flicker", &["id", "forca", "velocidade", "nome"], "", "O mesmo, com o jeito: \"tocha\", \"pulsar\", \"falhando\" ou \"giroflex\" (duas luzes que se revezam, com flicker_offset 0 e 0,5)."),
    f("Luz e visual", "set_quality", &["nome"], "", "Qualidade dos efeitos neste aparelho: \"baixa\", \"media\" ou \"alta\". Para um menu de opções; no celular começa na média."),
    f("Dar vida", "go_path", &["id", "pontos"], "", "Qualquer objeto segue o caminho [[x, y, z], ...]: carro dirige, personagem (nav_agent) anda desviando das paredes, e o resto (pássaro, drone, peixe, plataforma, bola) voa ou desliza com curvas suaves, virado para onde vai. Último ponto igual ao primeiro = dá voltas sem parar; senão para no fim e recebe on_arrive(). Repetir o pedido não recomeça. stop(id) para."),
    f("Dar vida", "go_path", &["id", "pontos", "velocidade"], "", "O mesmo, com velocidade em metros por segundo."),
    f("Dar vida", "chase", &["id", "id2"], "", "Persegue o outro objeto, do jeito de cada um: carro dirige e segue o rastro atrás dos prédios, personagem anda desviando, pássaro ou drone voa. on_arrive() vem cada vez que alcança. Vale até stop(id)."),
    f("Dar vida", "chase", &["id", "id2", "metros"], "", "O mesmo, com a distância que mantém (0 = encosta). Sem isto: carro 7, personagem o stop_distance dele, o resto 1,5."),
    f("Dar vida", "chase", &["id", "id2", "metros", "velocidade"], "", "O mesmo, com velocidade máxima em metros por segundo."),
    f("Dar vida", "flee", &["id", "id2"], "", "Foge do outro objeto pelo rumo mais livre, sem bater nas paredes; pássaro sobe um pouco. A 25 metros de distância descansa (carro não para), e volta a fugir se ele chegar perto."),
    f("Dar vida", "flee", &["id", "id2", "velocidade"], "", "O mesmo, com velocidade máxima em metros por segundo."),
    f("Dar vida", "wander", &["id", "metros"], "", "Passeia sozinho, sem parar, até esta distância de onde estava: pessoa anda e descansa, carro dirige, pássaro plana em curvas. Dá vida ao que está no fundo da cena. Vale até stop(id)."),
    f("Dar vida", "wander", &["id", "metros", "velocidade"], "", "O mesmo, com velocidade em metros por segundo."),
    f("Rede de caminhos", "roam", &["id", "rede"], "", "O objeto anda sem parar pela rede (objeto com path_graph), escolhendo ao acaso em cada ponto. Guarda distância de quem vai na frente, espera a vez no cruzamento e desvia do que está parado; preso por 3 segundos, o script dele recebe on_blocked(id). Pessoa anda, veículo dirige, o resto desliza. Vale até stop(id)."),
    f("Rede de caminhos", "roam", &["id", "rede", "velocidade"], "", "O mesmo, com velocidade em metros por segundo."),
    f("Rede de caminhos", "travel", &["id", "rede", "ponto"], "", "Vai pela rede, pelo trajeto mais rápido, até o ponto: o número dele ou um lugar [x, y, z] (o ponto mais perto). No fim recebe on_arrive(); sem ligação até lá, on_no_path()."),
    f("Rede de caminhos", "travel", &["id", "rede", "ponto", "velocidade"], "", "O mesmo, com velocidade em metros por segundo."),
    f("Rede de caminhos", "hold_path", &["rede", "de", "para", "parado"], "", "true: quem vem do ponto de para o ponto para espera no fim desta ligação (semáforo, portão, cancela). false: libera."),
    f("Rede de caminhos", "find_path", &["rede", "de", "para"], "lista de números", "Pontos do trajeto mais rápido entre dois pontos; [] = não há."),
    f("Rede de caminhos", "path_point", &["rede", "ponto"], "#{x, y, z}", "Lugar do ponto no mundo."),
    f("Rede de caminhos", "nearest_path_point", &["rede", "lugar"], "número", "Ponto da rede mais perto de [x, y, z] ou position(id)."),
    f("Rede de caminhos", "path_links", &["rede", "ponto"], "lista de números", "Para quais pontos dá para ir direto deste."),
    f("Rede de caminhos", "set_crowd", &["id", "quantidade"], "", "Muda quantos a multidão (crowd) mantém por perto; 0 esvazia aos poucos, fora da vista."),
    f("Achar caminho", "go_to", &["id", "x", "y", "z"], "", "Vai até este ponto: com nav_agent anda desviando das paredes; carro dirige; o resto voa ou desliza. No fim, o script do objeto recebe on_arrive() ou on_no_path(). Repetir o pedido não recomeça: pode ficar em on_update."),
    f("Achar caminho", "go_to", &["id", "x", "y", "z", "velocidade"], "", "O mesmo, com outra velocidade em metros por segundo."),
    f("Achar caminho", "follow", &["id", "id2"], "", "Persegue outro objeto desviando das paredes, até stop(id) (o mesmo que chase). on_arrive() vem cada vez que alcança."),
    f("Achar caminho", "follow", &["id", "id2", "velocidade"], "", "O mesmo, com outra velocidade."),
    f("Achar caminho", "going", &["id"], "verdadeiro ou falso", "Está cumprindo um pedido de movimento (go_to, go_path, follow, chase, flee, wander, drive_to ou drive_path); false depois de chegar, sem caminho ou parado."),
    f("Tempo", "after", &["segundos", "funcao"], "", "Chama uma função sem parâmetros deste script uma vez, depois deste tempo: after(2, \"explodir\"). Cada chamada marca mais uma."),
    f("Tempo", "every", &["segundos", "funcao"], "", "Chama a função deste script de tempos em tempos. Repetir o mesmo pedido não reinicia a contagem."),
    f("Tempo", "cancel", &["funcao"], "", "Desmarca after e every desta função neste objeto."),
    f("Física", "velocity", &["id"], "#{x, y, z}", "Velocidade em metros por segundo."),
    f("Física", "set_velocity", XYZ, "", "Define a velocidade de um corpo dinâmico ou cinemático."),
    f("Física", "impulse", XYZ, "", "Empurrão instantâneo; corpos mais pesados mudam menos."),
    f("Física", "impulse_at", &["id", "ponto", "forca"], "", "Empurrão num ponto do mundo, que também faz girar: impulse_at(id, position(\"roda\"), [0, 300, 0]). ponto e forca são [x, y, z]."),
    f("Física", "force", XYZ, "", "Força contínua em newtons (vento, foguete, ímã, turbo): chame em on_update enquanto ela dura."),
    f("Física", "force_at", &["id", "ponto", "forca"], "", "O mesmo, num ponto do mundo: force_at(id, world_position(\"roda\"), [0, 3000, 0])."),
    f("Física", "set_physics", &["id", "ligada"], "", "Desliga (false) ou liga (true) o corpo e o collider do objeto: para ele ser carregado, montar num veículo ou sentar. Ao ligar, volta parado onde está."),
    f("Física", "set_spin", XYZ, "", "Giro contínuo em graus por segundo."),
    f("Física", "grounded", &["id"], "verdadeiro ou falso", "Há chão logo abaixo (só objetos com script e corpo)."),
    f("Veículo", "drive", &["id", "acelerador", "volante", "freio"], "", "Controla um carro (vehicle): acelerador -1 a 1 (negativo = ré), volante -1 a 1 (positivo = direita), freio 0 a 1. Vale até a próxima chamada."),
    f("Veículo", "drive_to", &["id", "ponto"], "", "O carro dirige sozinho até o ponto ([x, y, z] ou position(id)), desviando do que estiver na frente, e freia ao chegar: o script dele recebe on_arrive(). Serve para carro da máquina e para o do jogador em vídeo ou teste. drive() ou stop() tiram o motorista."),
    f("Veículo", "drive_to", &["id", "ponto", "velocidade"], "", "O mesmo, com velocidade máxima em metros por segundo."),
    f("Veículo", "drive_path", &["id", "pontos"], "", "Igual a go_path: o carro segue o caminho [[x, y, z], ...], freia antes das curvas e as faz com o volante de verdade. Desvia só do que se mexe."),
    f("Veículo", "drive_path", &["id", "pontos", "velocidade"], "", "O mesmo, com velocidade máxima em metros por segundo."),
    f("Veículo", "speed", &["id"], "número", "Metros por segundo para a frente do objeto; negativo = de ré."),
    f("Veículo", "set_wheel", &["id", "roda", "opcoes"], "", "Muda a roda com o jogo rodando: #{radius: 0.4, width: 1.2, camber: -8, offset: 0.05, pressure: 0, grip: 0.7, brake: 1, suspension_hz: 3, suspension_damping: 0.6, suspension_travel: 0.3, drive: true, steer: true, steer_angle: -8, model: \"models/roda2.glb\"}. roda: \"todas\", \"frente\", \"tras\", \"esquerda\", \"direita\" ou o id dela. radius em metros; width e grip em vezes; camber em graus (negativo = topo para dentro); offset afasta para fora; pressure: 1 = cheio, 0 = vazio; brake: freio só dela, de 0 a 1. Cada chamada muda só o que traz."),
    f("Veículo", "set_vehicle", &["id", "opcoes"], "", "Muda o veículo com o jogo rodando, com os campos do vehicle: #{engine_force: 14000, max_speed: 45, grip: 2, slide_grip: 0.5, stability: 35, suspension_hz: 3}. Cada chamada muda só o que traz. Serve para turbo, peças, pista molhada, dano."),
    f("Veículo", "vehicle_info", &["id"], "#{rpm, gear, slip, wheels, pressure, throttle}", "Giro do motor, marcha (0 = parado, -1 = ré), slip (graus que ele anda de lado), rodas no chão, pressão do pneu mais vazio e acelerador."),
    f("Veículo", "wheel_info", &["id", "roda"], "#{on_ground, ground, load, skid, spin, radius, grip, x, y, z}", "O que a roda sente (a primeira, se o nome valer para várias): se toca o chão e em que objeto, peso em newtons, skid de 0 (agarra) a 1 (no limite, escorrega), voltas por segundo, raio, aderência e o ponto de contato. Serve para som e marca de pneu, gelo, lama e barro."),
    f("Veículo", "set_ride_height", &["id", "metros"], "", "Levanta (positivo) ou rebaixa (negativo) o carro."),
    f("Aparência", "set_material", &["id", "parte", "mapa"], "", "Troca o material de uma parte do modelo, pelo nome do nó ou do material no .glb (\"*\" = todas; numa forma simples, \"*\"): #{color: \"#ff0000\", metallic: 0.5, roughness: 0.4, clearcoat: 1.0, clearcoat_roughness: 0.05, emissive: 2.0, emissive_color: \"#ffffff\", opacity: 0.4, texture: \"images/x.png\", unlit: false}. Só os campos dados mudam; troca na hora, sem recarregar."),
    f("Aparência", "reset_material", &["id", "parte"], "", "Volta a parte (ou \"*\") ao material original do modelo."),
    f("Aparência", "set_shader_param", &["id", "nome", "valor"], "", "Muda um parâmetro do shader do objeto (linha // @param do .wgsl): número, cor \"#rrggbb\", lista [x, y, z] ou caminho de imagem (parâmetro texture); position(id) também vale. Escreve só o valor, pode ser todo quadro."),
    f("Juntas", "attach", &["id", "id2"], "", "Prende um objeto com joint em outro, na posição em que os dois estão (reboque, gancho, carona)."),
    f("Juntas", "attach", &["id", "id2", "opcoes"], "", "Cria a junta na hora, com os campos do joint: attach(\"porta\", \"parede\", #{kind: \"hinge\", anchor: [-0.5, 0, 0], axis: [0, 1, 0], min: 0, max: 100, motor_speed: 60, motor_force: 200}). kind: fixed (colado, o padrão), hinge (dobradiça), slider (trilho), rope (corda), spring (mola) ou ball (bola). id2 \"\" = prende no mundo. Os dois precisam de rigidbody."),
    f("Juntas", "detach", &["id"], "", "Solta a junta do objeto: corta a corda, desengata o reboque."),
    f("Juntas", "set_motor", &["id", "velocidade"], "", "Move a junta: graus por segundo na dobradiça, metros por segundo no trilho. 0 segura parado."),
    f("Juntas", "split_part", &["id", "parte"], "id novo", "Transforma uma parte do modelo (nó do .glb: porta, tampa, hélice) num objeto, no lugar em que ela está. Devolve o id dele (\"carro/porta\"), que aceita tudo o que um objeto aceita."),
    f("Juntas", "split_part", &["id", "parte", "componentes"], "id novo", "O mesmo, já com componentes: split_part(\"cofre\", \"tampa\", #{rigidbody: #{kind: \"dynamic\", mass: 5}, collider: #{}, joint: #{kind: \"hinge\", to: \"cofre\", axis: [1, 0, 0]}}). Com collider vazio, a colisão vem da forma da parte."),
    f("Busca", "exists", &["id"], "verdadeiro ou falso", "O objeto existe na cena."),
    f("Busca", "has_tag", &["id", "tag"], "verdadeiro ou falso", "O objeto tem esta tag."),
    f("Busca", "find_tag", &["tag"], "lista de ids", "Todos os objetos com esta tag."),
    f("Busca", "distance", &["id", "id2"], "número", "Metros entre dois objetos."),
    f("Busca", "nearby", &["id", "metros"], "lista de ids", "Objetos até esta distância, do mais perto ao mais longe, sem ele mesmo."),
    f("Busca", "raycast", &["id", "x", "y", "z", "metros"], "#{hit, id, distance, x, y, z, normal}", "Raio do centro do objeto na direção x, y, z: diz o primeiro collider no caminho. Não conta ele mesmo, os filhos nem sensores. Sem nada: hit = false."),
    f("Busca", "raycast_from", &["x", "y", "z", "dx", "dy", "dz", "metros"], "#{hit, id, distance, x, y, z, normal}", "O mesmo, a partir de um ponto do mundo."),
    f("Busca", "sees", &["id", "id2"], "verdadeiro ou falso", "Não há nenhum collider entre os centros dos dois."),
    f("Criar", "create", &["molde", "x", "y", "z"], "id novo", "Cria uma cópia de um molde (objeto com active: false), com os filhos."),
    f("Criar", "destroy", &["id"], "", "Remove o objeto e os filhos."),
    f("Objeto", "take", &["molde", "x", "y", "z"], "id", "Como create, mas reaproveita um objeto devolvido com give_back, sem custo de montar outro. Para o que aparece e some o tempo todo: projétil, inimigo, moeda. O script dele começa de novo (on_start); cor, escala e transparência mudadas pelo script ficam."),
    f("Objeto", "give_back", &["id"], "", "Guarda o objeto criado com take ou create para o próximo take: some da cena e para de custar, sem ser destruído."),
    f("Aparência", "set_text", &["id", "valor"], "", "Troca o texto de um text ou button."),
    f("Aparência", "set_text", &["id", "chave", "valores"], "", "Texto de tela com chave e valores, que troca junto com o idioma: set_text(\"placar\", \"@pontos\", #{n: 5})."),
    f("Aparência", "set_color", &["id", "cor"], "", "Troca a cor (#rrggbb) do mesh ou do texto."),
    f("Aparência", "set_bar", &["id", "valor"], "", "Enche uma barra de 0 a 1."),
    f("Tela", "set_list", &["id", "itens"], "", "Enche uma list: um item do molde para cada elemento, por exemplo [#{nome: \"Espada\", preco: 30}]. No molde, \"{nome}\" mostra o campo nome e \"{index}\" o número da linha."),
    f("Tela", "list_tapped", &["id"], "número", "Item da list tocado neste passo (0 em diante), ou -1. Um botão dentro do item também conta em just_pressed(acao)."),
    f("Tela", "scroll_to", &["id", "indice"], "", "Rola a list até este item."),
    f("Tela", "field_text", &["id"], "texto", "O que está escrito no text_field."),
    f("Tela", "set_field_text", &["id", "texto"], "", "Troca o texto do text_field (corta no max_length)."),
    f("Tela", "field_done", &["id"], "verdadeiro ou falso", "O jogador confirmou o text_field (Enter) neste passo."),
    f("Tela", "tab", &["id"], "número", "Aba aberta do tabs, de 0 em diante."),
    f("Tela", "set_tab", &["id", "indice"], "", "Abre esta aba: mostra a página dela e esconde as outras."),
    f("Tela", "ui_to", &["id", "opcoes", "segundos"], "", "Anima os itens de tela do objeto (com os filhos de um panel) no tempo real, mesmo com o jogo em pausa: #{offset: [0, -40], alpha: 0, scale: 1.2}. Para deslizar, aparecer e crescer. No fim chama on_tween_end(\"ui\")."),
    f("Tela", "ui_to", &["id", "opcoes", "segundos", "curva"], "", "O mesmo, com curva (back, bounce, elastic...)."),
    f("Aparência", "set_part", &["id", "parte", "opcoes"], "", "Mexe numa parte do modelo, pelo nome dela no .glb (porta, tampa, torre): #{rotation: [0, 65, 0], position: [0, 0.2, 0], scale: 1, visible: true, secs: 0.4}. Conta a partir da pose do arquivo: rotation [0, 0, 0] volta ao lugar."),
    f("Objeto", "set_parent", &["id", "id2"], "", "Põe o objeto dentro de outro, sem sair do lugar: passa a andar junto com ele. \"\" solta. Com corpo, use antes set_physics(id, false)."),
    f("Aparência", "set_model", &["id", "arquivo"], "", "Troca o modelo 3D do objeto por outro .glb do projeto, com o jogo rodando (roda, carro, roupa). Repetir o mesmo não recarrega."),
    f("Aparência", "set_visible", &["id", "visivel"], "", "Mostra (true) ou esconde (false) o objeto, com os filhos e a tela deles: num panel, abre e fecha a tela inteira."),
    f("Aparência", "set_style", &["id", "estilo"], "", "Troca o estilo dos itens de tela do objeto (styles/<nome>.style.json do projeto ou da biblioteca: button_primary, panel, card, bar, badge...). A tela não é refeita."),
    f("Aparência", "set_theme", &["tema"], "", "Troca o tema das telas (styles/<nome>.theme.json, como light ou dark): todos os estilos que usam $cor mudam de uma vez."),
    f("Aparência", "set_enabled", &["id", "ligado"], "", "Liga (true) ou desliga (false) o botão: desligado não responde ao toque e usa a aparência disabled do estilo."),
    f("Aparência", "emit", &["id", "n"], "", "Solta n partículas do objeto (até 500)."),
    f("Aparência", "emit", &["id", "estilo"], "", "Solta uma vez um efeito pronto no lugar do objeto: fogo, fumaca, faisca, poeira, chuva, explosao ou agua. O objeto não precisa ter particles."),
    f("Aparência", "set_emitter", &["id", "estilo"], "", "Troca as partículas do objeto por um estilo pronto; as que já saíram terminam."),
    f("Aparência", "emitter_on", &["id", "ligado"], "", "Liga (true) ou desliga (false) a saída contínua de partículas do objeto."),
    f("Aparência", "particle_count", &["id"], "número", "Quantas partículas do objeto estão vivas agora (as dele e as de emit(id, estilo))."),
    f("Aparência", "set_wind", &["x", "y", "z"], "", "Vento da cena em metros por segundo: leva fumaça, folhas, neve e chuva. set_wind(0, 0, 0) para."),
    f("Aparência", "set_trail", &["id", "ligado"], "", "Liga (true) ou desliga (false) o rastro (trail) do objeto."),
    f("Animação", "play_animation", &["id", "animacao"], "", "Toca em repetição uma animação do model ou do sprite, com 0,2 s de mistura. Repetir o pedido não recomeça: pode ficar em on_update."),
    f("Animação", "play_animation", &["id", "animacao", "segundos"], "", "O mesmo, com outro tempo de mistura entre as poses (só model)."),
    f("Animação", "play_once", &["id", "animacao"], "", "Toca uma vez e para na última pose. No fim, o script do objeto recebe on_animation_end(animacao)."),
    f("Animação", "play_once", &["id", "animacao", "segundos"], "", "O mesmo, com outro tempo de mistura."),
    f("Animação", "set_animation_speed", &["id", "valor"], "", "Velocidade da animação: 1 = normal, 2 = o dobro, 0 = parada."),
    f("Animação", "animation", &["id"], "texto", "Nome da animação atual, ou vazio."),
    f("Animação", "set_animation_set", &["id", "nome"], "", "Troca o conjunto de animações do model (animation_sets) pelo nome: a animação que está tocando passa na hora para a versão do conjunto novo, com 0,2 s de mistura. \"\" volta às animações do próprio modelo."),
    f("Animação", "set_ik", &["id", "osso", "opcoes"], "", "Muda uma corrente do ik (pelo osso da ponta) com o jogo rodando: #{target: \"alavanca\", weight: 0.5, offset: [0, 0.1, 0]}. target \"\" = pisa no chão; weight de 0 (só a animação) a 1 (ponta no alvo). Só os campos dados mudam."),
    f("Animação", "set_flip", &["id", "x", "y"], "", "Espelha o sprite: x na horizontal, y na vertical (true ou false)."),
    f("Terreno", "terrain_height", &["id", "x", "z"], "número", "Altura do chão do terrain neste ponto do mundo, em metros: para pôr algo em cima dele ou saber se um ponto está no alto."),
    f("Mapa de blocos", "tile", &["id", "coluna", "linha"], "número", "Qual bloco está nesta casa do tilemap: 0 em diante, ou -1 se estiver vazia. Coluna 0 é a da esquerda; linha 0, a de cima."),
    f("Mapa de blocos", "tile_at", &["id", "x", "y"], "#{column, row, tile}", "A casa do tilemap embaixo deste ponto do mundo."),
    f("Mapa de blocos", "tile_center", &["id", "coluna", "linha"], "#{x, y, z}", "O centro desta casa no mundo: para criar uma moeda ou soltar partículas ali."),
    f("Mapa de blocos", "set_tile", &["id", "coluna", "linha", "bloco"], "", "Troca o bloco da casa; -1 apaga. Desenho e colisão mudam juntos."),
    f("Som", "play_sound", &["arquivo"], "número", "Toca um efeito sonoro (.ogg ou .wav). Devolve o número deste som, para set_sound, stop_sound e sound_info."),
    f("Som", "play_sound", &["arquivo", "volume"], "número", "Toca um efeito sonoro com volume de 0 a 1."),
    f("Som", "play_sound", &["arquivo", "opcoes"], "número", "O mesmo, com #{volume: 1, pitch: 1.2, looped: true, channel: \"voice\", secs: 0.5, start: 2, at: \"fogueira\", near: 2, far: 30, falloff: 1, far_muffle: 0.7, muffle: 0, bpm: 120}: pitch 2 = uma oitava acima; secs = sobe do silêncio; at = objeto que ele acompanha ou um ponto [x, y, z], e o som diminui até sumir em far metros (sem isso, 40)."),
    f("Som", "set_sound", &["som", "opcoes"], "", "Muda um som que está tocando, sem estalo: #{volume: 0.5, pitch: 1.3, muffle: 0.6, paused: false, secs: 0.2}. som é o número de play_sound ou o id de um objeto com audio. Pode ficar em on_update: misturar laços de um motor, vento pela velocidade, voz debaixo d'água (muffle)."),
    f("Som", "stop_sound", &["som"], "", "Para o som, sem estalo."),
    f("Som", "stop_sound", &["som", "segundos"], "", "Abaixa até parar, neste tempo."),
    f("Som", "sound_info", &["som"], "#{file, playing, position, length, volume, pitch, level, beat, beat_phase}", "Estado do som: segundo em que está, level = força dele agora (0 a 1, antes do volume) e a batida pelo bpm (beat conta desde o começo do arquivo; beat_phase vai de 0 a 1 entre uma e outra). length 0 = lido aos poucos, sem duração conhecida."),
    f("Som", "play_music", &["arquivo"], "", "Toca a música em repetição, trocando em 1 segundo a que estiver tocando. Continua quando a cena troca. Pedir a mesma de novo não recomeça."),
    f("Som", "play_music", &["arquivo", "segundos"], "", "O mesmo, com o tempo da troca: uma abaixa enquanto a outra sobe."),
    f("Som", "play_music", &["arquivo", "opcoes"], "", "O mesmo, com #{secs: 2, volume: 0.8, bpm: 120, start: 0, looped: true, pitch: 1, muffle: 0}."),
    f("Som", "stop_music", &[], "", "Abaixa a música até parar, em 1 segundo."),
    f("Som", "stop_music", &["segundos"], "", "O mesmo, neste tempo."),
    f("Som", "music_info", &[], "#{file, playing, position, length, volume, pitch, level, beat, beat_phase}", "O mesmo que sound_info, da música que está tocando; file vazio = nenhuma."),
    f("Som", "channel_volume", &["canal"], "número", "Volume do canal, de 0 a 1: effects (efeitos), music (música), voice (voz), master (tudo) ou um nome seu, usado em channel."),
    f("Som", "channel_volume", &["canal", "volume"], "", "Muda o volume do canal, também do que já toca, e deixa salvo para a próxima vez que o jogo abrir. Para o menu de opções."),
    f("Som", "channel_volume", &["canal", "volume", "segundos"], "", "Muda aos poucos e não salva: abaixar a música enquanto alguém fala."),
    f("Som", "sound_volume", &["volume"], "", "O mesmo que channel_volume(\"effects\", volume): todos os efeitos, menos a música."),
    f("Som", "sound_volume", &[], "número", "Volume atual dos efeitos, de 0 a 1."),
    f("Som", "music_volume", &["volume"], "", "O mesmo que channel_volume(\"music\", volume)."),
    f("Som", "music_volume", &[], "número", "Volume atual da música, de 0 a 1."),
    f("Som", "pause_sounds", &["parado"], "", "true: todos os sons e a música param onde estão (menu de pausa). false: continuam."),
    f("Controles", "axis", &["acao"], "#{x, y}", "Joystick: x e y de -1 a 1, y positivo = para cima."),
    f("Controles", "pressed", &["acao"], "verdadeiro ou falso", "O botão está apertado."),
    f("Controles", "just_pressed", &["acao"], "verdadeiro ou falso", "O botão foi apertado neste passo."),
    f("Controles", "touch", &[], "#{x, y, down}", "Dedo livre na tela; x e y de 0 a 1."),
    f("Dados", "get_var", &["nome"], "valor", "Valor global do jogo, mantido entre cenas. Sem valor: ()."),
    f("Dados", "get_var", &["nome", "padrao"], "valor", "Valor global do jogo, ou o padrão se não existir."),
    f("Dados", "set_var", &["nome", "valor"], "", "Guarda um valor global do jogo."),
    f("Idiomas", "t", &["chave"], "texto", "Texto da chave no idioma atual, de idiomas/<idioma>.json. Falta no idioma: usa o idioma base. Falta em todos: \"[chave]\"."),
    f("Idiomas", "t", &["chave", "valores"], "texto", "O mesmo, trocando {nome} pelos valores: t(\"fase.n\", #{n: 3}) com \"fase.n\": \"Fase {n}\"."),
    f("Idiomas", "language", &[], "texto", "Idioma atual, como \"pt\" ou \"en\"."),
    f("Idiomas", "languages", &[], "lista", "Idiomas que o jogo tem (os arquivos da pasta idiomas)."),
    f("Idiomas", "set_language", &["idioma"], "", "Troca o idioma do jogo na hora; a escolha fica gravada no aparelho. Textos com @chave mudam sozinhos."),
    f("Dados", "save", &["nome", "valor"], "", "Grava progresso no aparelho (fica depois de fechar o app)."),
    f("Dados", "load", &["nome", "padrao"], "valor", "Lê progresso gravado, ou o padrão."),
    f("Cena", "load_scene", &["cena"], "", "Troca de cena no fim do passo."),
    f("Utilidades", "time", &[], "número", "Segundos desde o começo da cena."),
    f("Utilidades", "random", &["min", "max"], "número", "Sorteio entre min e max; repetível com a mesma semente."),
    f("Utilidades", "log", &["valor"], "", "Escreve no console."),
    f("Rede", "http_get", &["url"], "número do pedido", "Busca um endereço https:// sem travar o jogo. A resposta chega em on_http(pedido, status, corpo); corpo em JSON vira mapa ou lista."),
    f("Rede", "http_get", &["url", "cabecalhos"], "número do pedido", "Como http_get(url), com cabeçalhos: #{\"Authorization\": \"Bearer ...\"}."),
    f("Rede", "http_post", &["url", "corpo"], "número do pedido", "Envia dados: mapa ou lista vai como JSON, texto vai como texto. A resposta chega em on_http."),
    f("Rede", "http_post", &["url", "corpo", "cabecalhos"], "número do pedido", "Como http_post(url, corpo), com cabeçalhos."),
    f("Rede", "ws_connect", &["url"], "número da conexão", "Abre um WebSocket (wss:// ou ws://). Avisa em on_ws(conexao, \"open\", ()) e reconecta sozinho se cair. Até 4 abertos; fecha ao trocar de cena."),
    f("Rede", "ws_send", &["conexao", "valor"], "", "Envia texto, mapa ou lista (vira JSON) ou blob (bytes, para posição de carro). Enquanto reconecta, guarda até 256 mensagens."),
    f("Rede", "ws_close", &["conexao"], "sim/não", "Fecha a conexão de vez; on_ws recebe \"closed\"."),
    f("Rede", "ws_connected", &["conexao"], "sim/não", "Se a conexão está aberta agora."),
    f("Celular", "vibrate", &["forca"], "", "Vibra o aparelho: \"leve\", \"media\" ou \"forte\" (toque, batida, explosão). Respeita set_vibration. No computador e no run vira uma linha no Console."),
    f("Celular", "vibrate", &["forca", "segundos"], "", "O mesmo, com força de 0 a 1 e duração (até 1 segundo)."),
    f("Celular", "set_vibration", &["ligada"], "", "Liga (true) ou desliga (false) a vibração do jogo, para uma opção do menu; a escolha fica gravada no aparelho."),
    f("Celular", "vibration", &[], "verdadeiro ou falso", "Se a vibração do jogo está ligada."),
    f("Celular", "save_image", &["arquivo"], "número do pedido", "Salva uma imagem na galeria do aparelho: o caminho que screenshot() devolveu ou uma imagem do projeto (images/x.png). A resposta chega em on_native(pedido, \"save_image\", #{ok, error})."),
    f("Celular", "share", &["texto"], "número do pedido", "Abre a janela de compartilhar do aparelho com o texto. A resposta chega em on_native(pedido, \"share\", #{ok})."),
    f("Celular", "share", &["texto", "arquivo"], "número do pedido", "O mesmo, com uma imagem junto (o caminho de screenshot() ou images/x.png)."),
    f("Celular", "native", &["nome", "dados"], "número do pedido", "Chama um serviço nativo do celular pelo nome, com um mapa de dados. A resposta chega em on_native(pedido, nome, resposta). No computador e no run a resposta é simulada (bot_native)."),
    f("Serviços do celular", "track", &["nome"], "", "Evento de Analytics, como fase_concluida (snake_case, até 40 letras). No computador vira uma linha no Console."),
    f("Serviços do celular", "track", &["nome", "dados"], "", "O mesmo, com um mapa de dados: track(\"compra\", #{item: \"espada\", preco: 10})."),
    f("Serviços do celular", "crash_log", &["texto"], "", "Texto que vai junto no próximo travamento (o que a pessoa fazia antes)."),
    f("Serviços do celular", "crash_key", &["chave", "valor"], "", "Valor que vai junto no próximo travamento, como a fase atual."),
    f("Serviços do celular", "remote", &["chave", "padrao"], "número, texto ou sim/não", "Valor da configuração remota. Sem internet ou antes de chegar: services.remote_defaults do forja.json, ou o padrão. Pede ao servidor só na primeira vez."),
    f("Serviços do celular", "ad_ready", &["tipo"], "sim/não", "Se um anúncio está pronto: \"banner\", \"interstitial\" ou \"rewarded\". A primeira pergunta já começa a carregar."),
    f("Serviços do celular", "show_ad", &["tipo"], "", "Mostra um anúncio. O resultado chega em on_ad(tipo, resultado). O consentimento de privacidade aparece antes do primeiro anúncio do jogo."),
    f("Serviços do celular", "hide_banner", &[], "", "Esconde o banner."),
    f("Serviços do celular", "products", &[], "lista de #{id, title, price}", "Produtos de services.store do forja.json, com nome e preço da loja (\"R$ 4,90\") depois que a loja responde; antes, price vazio."),
    f("Serviços do celular", "buy", &["id"], "", "Compra um produto do forja.json. O resultado chega em on_purchase(id, resultado)."),
    f("Serviços do celular", "restore_purchases", &[], "", "Recupera as compras permanentes e assinaturas (celular novo). Cada uma chega em on_purchase(id, \"restored\")."),
    f("Serviços do celular", "owns", &["id"], "sim/não", "Se a compra permanente ou a assinatura ativa já é do jogador (ex.: sem anúncios). Fica gravado no aparelho."),
    f("Serviços do celular", "login", &["provedor"], "", "Entra com \"google\" ou \"apple\". O resultado chega em on_login(jogador)."),
    f("Serviços do celular", "logout", &[], "", "Sai da conta; on_login(()) avisa."),
    f("Serviços do celular", "player", &[], "#{id, name} ou ()", "Jogador que entrou, ou () sem login."),
    f("Serviços do celular", "notify", &["titulo", "texto", "segundos"], "", "Notificação local daqui a tantos segundos (até 30 dias), como \"Suas vidas voltaram\"."),
    f("Serviços do celular", "cancel_notifications", &[], "", "Cancela as notificações locais agendadas."),
    f("Serviços do celular", "ask_push", &[], "", "Pede permissão de notificação, no momento certo do jogo."),
    f("Serviços do celular", "ask_review", &[], "", "Pede ao jogador uma avaliação na loja (a loja decide se mostra)."),
    f("Pacotes", "pack_state", &["nome"], "#{state, progress, ready, bytes, total, error}", "Estado de um pacote extra de arquivos (android.asset_packs do forja.json). state: \"checking\", \"not_installed\", \"pending\", \"downloading\", \"waiting_wifi\" (pacote grande sem Wi-Fi: o aparelho pergunta à pessoa), \"ready\" ou \"failed\"; progress de 0 a 1, para a barra de carregar; error diz o motivo da falha."),
    f("Pacotes", "pack_load", &["nome"], "", "Baixa o pacote (fast_follow ou on_demand) e avisa em on_pack(nome, \"ready\" ou \"failed\"). Já pronto, on_pack chega no próximo passo, então o script segue sempre pelo evento. O de instalação (install_time) já chega pronto com o app."),
    f("Pacotes", "pack_unload", &["nome"], "", "Solta o pacote: os arquivos saem do aparelho e liberam espaço (para a descida, se estava baixando). O de instalação não sai. Use quando o jogador sai de vez de uma fase grande."),
    f("Bot", "bot_native", &["nome", "resposta"], "", "No computador, no editor e no run: o que o serviço nativo responde daqui em diante (#{ok: false, error: \"cancelado\"}). Vale para native, save_image e share."),
    f("Bot", "bot_ad", &["resultado"], "", "No computador e no run: daqui em diante, show_ad termina com \"rewarded\", \"closed\" ou \"failed\"."),
    f("Bot", "bot_pack", &["nome", "segundos"], "", "No computador e no run: o próximo pack_load do pacote leva tantos segundos, com o progresso subindo (sem bot, fica pronto no próximo passo)."),
    f("Bot", "bot_pack", &["nome", "segundos", "erro"], "", "O mesmo, terminando em \"failed\" com este erro (\"sem internet\"), para testar a tela de falha."),
    f("Bot", "bot_purchase", &["resultado"], "", "No computador e no run: daqui em diante, buy termina com \"ok\", \"cancelled\" ou \"failed\"."),
    f("Bot", "remote_set", &["chave", "valor"], "", "No computador e no run: testa outro valor da configuração remota."),
    f("Dados", "data", &["arquivo"], "lista ou mapa", "Conteúdo de data/<arquivo>.json (lido uma vez ao abrir o jogo). Tabela: lista de itens com id, ou objeto em que cada chave é um id. Para tabela grande, guarde numa variável no on_start."),
    f("Dados", "data", &["arquivo", "id"], "mapa ou ()", "Um item da tabela pelo id; () quando não existe: if data(\"itens\", id) == () { ... }."),
    f("Dados", "data_ids", &["arquivo"], "lista", "Ids dos itens da tabela, na ordem do arquivo."),
    f("Data e hora", "now", &[], "inteiro", "Segundos desde 1970 (UTC) no relógio do aparelho. Diferença entre duas datas: now() - antes, em segundos. No forja run, clock no plano fixa o começo."),
    f("Data e hora", "today", &[], "#{year, month, day, hour, minute, second, weekday, yearday, text}", "Data e hora de agora na hora do aparelho. weekday: 0 = domingo a 6 = sábado; text: \"2026-12-17\" (bom para guardar com save)."),
    f("Data e hora", "date", &["segundos"], "#{year, month, day, hour, minute, second, weekday, yearday, text}", "As partes de um instante (de now() ou time_at) na hora do aparelho."),
    f("Data e hora", "days_between", &["de", "ate"], "inteiro", "Dias do calendário entre dois instantes (ate - de): de 23:59 a 00:01 do dia seguinte conta 1. Para prêmio do dia e sequência de dias."),
    f("Data e hora", "time_at", &["ano", "mes", "dia"], "inteiro", "Instante de uma data à meia-noite, na hora do aparelho: time_at(2026, 12, 25)."),
    f("Data e hora", "time_at", &["ano", "mes", "dia", "hora", "minuto"], "inteiro", "Instante de uma data e hora, na hora do aparelho. Fim de evento: time_at(2026, 12, 31, 23, 59) - now() = segundos que faltam."),
    f("Bot", "bot_axis", &["acao", "x", "y"], "", "Só no bot de run: segura o joystick neste passo."),
    f("Bot", "bot_press", &["acao"], "", "Só no bot de run: aperta o botão neste passo."),
];

/// Funcoes que o motor chama no script, todas opcionais.
pub const CALLBACKS: &[Func] = &[
    f("Eventos", "on_start", &[], "", "Uma vez, quando o objeto entra no jogo."),
    f("Eventos", "on_update", &["dt"], "", "A cada passo (60 por segundo); dt em segundos."),
    f("Eventos", "on_collision", &["other"], "", "Quando encosta em outro objeto; other é o id dele."),
    f("Eventos", "on_animation_end", &["animacao"], "", "Quando um play_once deste objeto, ou de um objeto dentro dele, termina."),
    f("Eventos", "on_tween_end", &["nome"], "", "Quando uma animação deste objeto termina: o name das opções, ou o campo (\"position\", \"alpha\"...), ou \"sequence\"."),
    f("Eventos", "on_timeline_end", &[], "", "Quando a linha do tempo deste objeto chega ao fim (sem loop)."),
    f("Eventos", "on_arrive", &[], "", "Quando go_to, go_path, drive_to ou drive_path chega, ou follow ou chase alcança o alvo."),
    f("Eventos", "on_no_path", &[], "", "Quando não há caminho até o alvo. follow continua tentando a cada segundo."),
    f("Eventos", "on_tap", &[], "", "Quando tocam no objeto (precisa de collider)."),
    f("Eventos", "on_http", &["pedido", "status", "corpo"], "", "Resposta de http_get ou http_post. status 200 = deu certo; 0 = não chegou ao servidor (corpo diz o motivo)."),
    f("Eventos", "on_ws", &["conexao", "tipo", "dados"], "", "WebSocket: tipo \"open\", \"message\" (dados = texto, mapa ou blob), \"error\" (caiu, vai tentar de novo) ou \"closed\"."),
    f("Eventos", "on_native", &["pedido", "nome", "resposta"], "", "Resposta de save_image, share ou native: o número do pedido, o nome do serviço e o mapa que ele devolveu (ok = deu certo)."),
    f("Eventos", "on_region", &["regiao", "evento"], "", "Cena em regioes: uma regiao (\"x_z\") entrou (\"entrou\", objetos criados) ou saiu (\"saiu\", objetos soltos). Todos os scripts recebem."),
    f("Eventos", "on_ad", &["tipo", "resultado"], "", "Fim de um show_ad: \"rewarded\" (ganhou o prêmio), \"closed\" ou \"failed\". Chega em todos os scripts com este evento."),
    f("Eventos", "on_purchase", &["id", "resultado"], "", "Fim de buy ou restore_purchases: \"ok\", \"cancelled\", \"failed\" ou \"restored\". Chega em todos os scripts com este evento."),
    f("Eventos", "on_login", &["jogador"], "", "Fim de login ou logout: #{id, name}, ou () quando falhou ou saiu."),
    f("Eventos", "on_pack", &["nome", "estado"], "", "Fim de um pack_load: \"ready\" (arquivos prontos, já pode carregar a cena ou o modelo) ou \"failed\" (pack_state(nome).error diz o motivo). Chega em todos os scripts com este evento."),
    f("Eventos", "on_push", &["dados"], "", "O jogador abriu o jogo por uma notificação; dados é o mapa dela."),
    f("Eventos", "on_reload", &[], "", "Quando o script é salvo com o jogo rodando: as variáveis de this continuam; use para iniciar as novas."),
];

/// A funcao com este nome e numero de parametros.
pub fn find(name: &str, arity: usize) -> Option<&'static Func> { FUNCS.iter().find(|f| f.name == name && f.params.len() == arity) }

/// Nomes sem repeticao, na ordem da tabela.
pub fn names() -> Vec<&'static str> { name_list().to_vec() }
/// Os mesmos nomes, montados uma vez: a conferencia de scripts pergunta a cada chamada.
pub fn name_list() -> &'static [&'static str] {
    static V: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    V.get_or_init(|| { let mut seen = std::collections::HashSet::new(); FUNCS.iter().map(|f| f.name).filter(|n| seen.insert(*n)).collect() })
}
/// Este nome e de uma funcao da tabela?
pub fn is_name(name: &str) -> bool {
    static S: std::sync::OnceLock<std::collections::HashSet<&'static str>> = std::sync::OnceLock::new();
    S.get_or_init(|| FUNCS.iter().map(|f| f.name).collect()).contains(name)
}

/// Tabela em Markdown para o manual: os eventos que o motor chama e uma linha por funcao, agrupada.
pub fn markdown() -> String {
    let mut s = String::from("| Evento | Quando |\n|---|---|\n");
    for f in CALLBACKS { s += &format!("| fn {} | {} |\n", f.signature(), f.doc); }
    s += "\n| Grupo | Funcao | Devolve | O que faz |\n|---|---|---|---|\n";
    for f in FUNCS {
        s += &format!("| {} | {} | {} | {} |\n", f.group, f.signature(), if f.returns.is_empty() { "-" } else { f.returns }, f.doc);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_duplicates() {
        for (i, a) in FUNCS.iter().enumerate() {
            // Mesmo numero de parametros pode existir quando o tipo muda (emit(id, n) e emit(id, estilo)).
            assert!(!FUNCS[i + 1..].iter().any(|b| a.name == b.name && a.params == b.params), "{} repetida", a.signature());
            assert!(!a.doc.is_empty(), "{} sem descricao", a.name);
        }
    }
    #[test]
    fn manual_lists_every_event_and_function() {
        let m = markdown();
        for f in CALLBACKS.iter().chain(FUNCS) { assert!(m.contains(&f.signature()), "{} fora do manual", f.signature()); }
    }
    #[test]
    fn finds_by_arity() {
        assert_eq!(find("play_sound", 2).unwrap().params, ["arquivo", "volume"]);
        assert!(find("play_sound", 3).is_none());
        assert_eq!(find("distance", 2).unwrap().object_params().collect::<Vec<_>>(), [0, 1]);
        assert_eq!(find("has_tag", 2).unwrap().object_params().collect::<Vec<_>>(), [0]);
        assert_eq!(names().iter().filter(|n| **n == "get_var").count(), 1);
    }
    #[test]
    fn markdown_lists_everything() {
        let m = markdown();
        for f in FUNCS { assert!(m.contains(&f.signature()), "{}", f.signature()); }
    }
}
