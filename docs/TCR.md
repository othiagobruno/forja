# Preparar o Forja para o TCR

17/12/2026. Dono: Rodrigo. Pedido do usuário: **implementar no Forja tudo o que o TCR (Carros Rebaixados,
Unity 6, `Desktop/jogos/CarrosRebaixados`) precisa para ser migrado no futuro**. A migração em si não é agora:
nada de copiar código, cenas ou arte do TCR para o repositório do Forja.

Regras de sempre: LEVE vem antes de tudo (recurso que piora `make leve` ou `forja bench grande` não entra; commit
cita antes/depois). Cada item entra com componente no esquema, funções na tabela única (`script_api`), campos no
inspetor, textos no catálogo (Lara, PT e EN), cena de teste e teste no `forja run` (Thaís). Crate nova só com ok do
Rodrigo e licença compatível com GPL-3. Nada em aparelho, simulador ou loja; emulador só no Modo de teste (Mateus).
Sem gastar dinheiro nem instalar nada global sem o usuário aprovar.

## O que o TCR usa e o Forja já tem
Carro com rebaixamento (`vehicle`, `set_ride_height`), câmera de perseguição (`camera_rig`), polícia e carros com IA
(`drive_to`, `chase`), dia e noite, chuva, marcas de pneu, pós-processamento com 3 qualidades, salvar (`save`/`load`),
idiomas (`t()`), modelos `.glb` com animação, build Android/iOS. O servidor do TCR (Node, `Server/`) fica como está.

## O que falta, por dono

| # | Frente | O que construir | Dono | Pronto quando |
|---|---|---|---|---|
| 1 | Telas do jogo (runtime) | imagem com 9 fatias, painel com cantos e margem, lista com rolagem e inércia, campo de texto, abas, mostrar/esconder tela inteira, animação de entrada (tween) dos itens | André | RECURSOS_JOGO §2; loja de 80 itens rolando a 60 fps no `run`, bot toca e digita |
| 2 | Telas do jogo (editor) | montar a tela arrastando na aba Jogo, encaixe nas âncoras, um desfazer por arrasto | Fernanda | RECURSOS_JOGO §2 (editor) |
| 3 | Kit visual das telas | estilos prontos de botão, painel, cartão de item, barra de XP, selo de preço, ícones; tema claro/escuro do jogo | Yasmin | catálogo de estilos usado pela tela de loja de teste |
| 4 | Materiais de carro | pintura com verniz e perolado (flakes), cor por peça (capô, teto...), pintura por máscara (livery), adesivos em camadas, vidro com insulfilm, luzes de farol e lanterna que acendem, neon embaixo do carro | Júlio | carro de teste com 6 pinturas trocadas pelo script sem recarregar; 30 carros pintados na cena sem passar de +1 ms |
| 5 | Shaders próprios | material com shader do projeto (`.wgsl`) e parâmetros no inspetor; prontos: mar com espuma na margem, céu com nuvens e estrelas, poça que reflete | Júlio | cena do porto com mar, céu e poças; shader com erro mostra a linha no Console sem derrubar o jogo |
| 6 | Efeitos do carro | chama do nitro, faísca de raspar no chão, raio da tempestade, fumaça do pneu furado, brilho do neon no chão | Sabrina | estilos novos na galeria, custo medido |
| 7 | Física do carro | cambagem, largura de eixo e tamanho de roda trocados com o jogo rodando, pneu furado, nitro, freio de mão com drift, reboque engatado (junta), moto (2 rodas) | Dev Senior | carro de teste muda roda e cambagem pelo script e continua estável; reboque segue em curva; moto não cai parada no `run` |
| 8 | Trânsito e multidão | rede de ruas (grafo), carros, motos e pedestres reaproveitados (pool) andando nela, parando no cruzamento, desviando do jogador | Dev Senior | 60 carros + 100 pedestres na cidade de teste a 60 fps, custo pelo que está perto |
| 9 | Som do motor e música | tom e volume por som tocando (`set_pitch`), motor pelo giro (laços gravados que se misturam pelo RPM), música tocada do arquivo aos poucos, `play_music` com troca suave, `music_volume`, rádio com estações | André (base de som), Dev Senior (motor pelo giro) | RECURSOS_JOGO §11; carro acelerando troca de laço sem estalo; 10 estações sem passar de +5 MB de memória |
| 10 | Terreno e LOD | terreno por imagem de relevo com 2+ texturas, carro andando nele; modelo com versões leves que trocam pela distância | André | RECURSOS_JOGO §7 |
| 11 | Câmeras do TCR | câmera do capô, câmera da garagem que gira com o dedo, modo foto (câmera livre, esconder telas, tirar foto), minimapa (câmera de cima numa imagem da tela) | Renan | modo foto salva PNG no `run`; minimapa custa < 0,3 ms |
| 12 | Gente animada | animação de um modelo usada em outro (retarget, Mixamo), conjuntos de animação trocáveis (dança, luta), pés no chão e mãos no volante (IK de 2 ossos) | Heitor | 40 pedestres com animações compartilhadas; personagem sentado com as mãos no volante |
| 13 | Online | HTTP (GET/POST com JSON) e WebSocket pelo script, sem travar o quadro (resposta chega num evento); reconexão; dados binários pequenos para posição de carro | Caio | teste com servidor local de eco no `run`; 20 mensagens por segundo sem pico no quadro |
| 14 | Dados do jogo | catálogos em JSON no projeto (carros, peças, preços, níveis) lidos pelo script e conferidos pelo `check`; data e hora reais (prêmio diário, evento da semana); scripts grandes (300 arquivos) sem pesar | Caio | catálogo de 80 carros validado; `check` aponta peça que não existe |
| 15 | Serviços do celular | AdMob (premiado, intersticial, banner), compras (consumível, permanente, assinatura), Firebase (Analytics, Crashlytics, Remote Config), login Google e Apple, notificação local, consentimento (UMP e ATT), pedir avaliação na loja | Mateus (nativo), Caio (funções de script) | SERVICOS_MOBILE etapas 0 a 4, com respostas falsas no `run`; nada em aparelho |
| 16 | Sensores e saída nativa | inclinar o celular para virar, vibração em 3 forças, salvar foto na galeria, compartilhar | Mateus | funções com resposta falsa no `run` e no editor; no emulador só quando o usuário pedir |
| 17 | Jogo grande no celular | texturas comprimidas para celular (ASTC/KTX2), pacotes extras de arquivos na Play (Play Asset Delivery) e no iOS para passar de 150 MB, carregar carro sob demanda | Mateus | projeto de teste com 1,5 GB gera AAB válido e abre no emulador no Modo de teste |
| 18 | Provas de escala | projeto de teste "cidade grande": 80 carros `.glb`, 900 texturas, 250 sons, 3 cenas; medir abrir, Jogar, memória e quadro | Thaís | tabela em BENCH.md com metas e resultado; roda a cada frente fechada |
| 19 | Critérios e textos | critérios de aceite de cada item acima (RECURSOS_JOGO), textos PT e EN de tudo que aparece na tela | Lara | cada item com critério antes do código |

**Ordem:** cada dono termina o que está fazendo agora e começa pelo primeiro item seu desta tabela. Os itens 1, 4, 9
e 13 são os que mais travam a migração. Fora: copiar o TCR, aparelho real, loja, publicar.
