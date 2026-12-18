# Peças genéricas da plataforma

17/12/2026. Dono: Rodrigo. Objetivo: o Forja ter as peças que um jogo mobile completo precisa (telas, materiais,
shaders, partículas, veículos, som, câmera, animação, rede, dados, serviços do celular, jogos grandes), todas
**genéricas e configuráveis para qualquer jogo** (`AGENTS.md`). Nada de jogo específico entra no repositório: cada
jogo monta o que é dele (efeitos, telas, câmeras, regras) com scripts, dados e presets em cima destas peças.

Regras de sempre: LEVE vem antes de tudo (commit cita antes/depois). Cada peça entra com componente no esquema,
funções na tabela única (`script_api`), campos no inspetor, textos no catálogo (PT e EN), cena de teste neutra e
teste no `forja run`. Crate nova só com ok do Rodrigo e licença compatível com GPL-3. Nada em aparelho, simulador
ou loja; emulador só no Modo de teste. Critérios de aceite: `RECURSOS_JOGO.md`, parte "Peças genéricas".

| # | Peça genérica | Dono | Estado |
|---|---|---|---|
| 1 | Telas: `image` (9 fatias), `panel`, `list` com rolagem, `text_field`, `tabs`, mostrar/esconder grupos, tween de itens | André | pronto (prova `testes/telas` cena lista_e_abas, com pausa do mundo, roda do mouse e barra de rolagem); falta o teclado do celular (ponte nativa do Mateus) |
| 2 | Montar telas arrastando no editor | Fernanda | pronto: parado, em pausa (fb2be06) e com o jogo rodando (item 24) |
| 3 | Estilos e temas de tela como arquivos do projeto (`styles/*.json`); biblioteca neutra que o editor copia para o projeto | Yasmin | pronto (prova `testes/telas` cena estilos, fotos aprovadas pela Lara; `docs/KIT_TELAS.md`); falta `make leve` do editor parado (abre janela) |
| 4 | Material completo e por parte do modelo (cor, metálico, aspereza, verniz, emissivo, tingido, textura, máscara), trocado pelo script por nó ou material do `.glb`; luzes como componentes normais presas a nós | Júlio | pronto |
| 5 | Shader do projeto (`.wgsl`) com parâmetros no inspetor; exemplos (água, céu, poça) como arquivos de exemplo | Júlio | pronto: componente `shader`, `set_shader_param`, 6 exemplos em `library/shaders`, prova em `testes/shader` (EFEITOS.md) |
| 6 | Partículas definidas por dados do projeto (`particles/*.json`, todos os parâmetros abertos); biblioteca neutra copiada para o projeto | Sabrina | pronto |
| 7 | Veículo configurável: rodas (raio, largura, cambagem, suspensão, aderência, tração, direção), motor e marchas por curva, forças e aderência pelo script, juntas para engatar objetos, equilíbrio de 2 rodas | Dev Senior | pronto |
| 8 | Grafo de caminhos com seguir caminho, desvio e prioridade; reaproveitar objetos (pool); calcular só perto da câmera | Dev Senior | pronto |
| 9 | Som: tom e volume por som tocando, misturar laços, música lida do arquivo aos poucos com troca suave, canais de volume | Dev Senior | pronto |
| 10 | Terreno por imagem de relevo com texturas misturadas; LOD por distância | Sabrina | pronto (LOD: 20 mil triângulos contra 524 mil sem LOD) |
| 11 | Câmera presa a um objeto com deslocamento, órbita por toque, câmera livre, câmera desenhando numa imagem da tela, foto da tela (`screenshot`) | Renan | pronto |
| 12 | Animação: retarget entre modelos, conjuntos de animação trocáveis, IK de 2 ossos | Heitor | pronto (prova em `testes/animacao`) |
| 13 | Rede: HTTP e WebSocket pelo script, sem travar o quadro | Caio | pronto |
| 14 | Dados do projeto em JSON com referências validadas pelo `check`; data e hora reais | Caio | pronto |
| 15 | Serviços do celular: anúncios, compras, analytics, crash, config remota, login, notificações, consentimento, avaliação | Mateus (nativo), Caio (script) | script pronto; nativo sem SDK pronto (notificações, pedir push, pausa quando outra tela cobre o jogo, d918b45); falta o que precisa de SDK e conta (anúncios, compras, analytics, crash, config remota, login, consentimento, avaliação): responde `sem_sdk` |
| 16 | Sensores e saída nativa: inclinação, vibração, salvar na galeria, compartilhar | Mateus | pronto (visto no emulador: inclinação, vibração, galeria, compartilhar) |
| 17 | Jogo grande: texturas comprimidas, pacotes extras de arquivos, carregar sob demanda | Mateus | texturas ASTC (dcce64e) e pacotes extras `install_time` (f5d0775) prontos; falta `fast_follow`/`on_demand`, carregar e soltar pacotes pelo script e a prova com AAB de 1,5 GB |
| 18 | Prova de escala com um projeto gerado grande (muitos modelos, texturas e sons) | Thaís | pronto: `forja bench midia`, `scripts/bench-midia.sh` (suíte `escala` no editor), medidas em docs/BENCH.md |
| 19 | Critérios de aceite em termos genéricos e textos PT/EN | Lara | pronto |
| 20 | Cena montada pela câmera: desenhar só o que a câmera vê (recorte pela visão em todo tipo de objeto, recorte do que está escondido atrás de outro onde a placa aguenta), cena em regiões carregadas e soltas pela distância em segundo plano, objetos longe dormem (física, script, animação) | André (motor), Thaís (prova) | pronto (83f3ad3: 181 → 265 FPS, memória sobe e desce com a câmera) |

## Fase 2: completar a plataforma (usuário, 17/12: "bora seguir com todos")
Mesmas regras de cima (LEVE com antes/depois, genérico, fila de 2 compilações, cena de teste neutra, textos PT/EN).

| # | O que falta | Dono | Estado |
|---|---|---|---|
| 21 | Jogo grande, resto da 17: pacotes `fast_follow` e `on_demand`, prova local com AAB de 1,5 GB (bundletool, nada enviado) | Mateus | pronto: as 3 entregas no `android.asset_packs`, biblioteca `asset-delivery` 2.3.0 só no Gradle do jogo que usa (exceção de SDKs), limites da Play no `check`, `forja project` e registro do build (PIPELINE_BUILD §7.6); prova: AAB de 1,5 GB sem assinatura validado pelo `bundletool` |
| 22 | Carregar e soltar pacotes pelo script (`pack_load`, `pack_unload`, progresso, evento quando termina) | Caio (script), Mateus (nativo) | pronto: script do Caio; nativo do Mateus (`ForjaPacks.java` com a Play: `pack.states`, `pack.fetch`, `pack.remove`, `onPack` -> `packs::report`; leitor de arquivos e som do celular passam por `packs::find`). Download de verdade da Play sem prova: precisa do app na Play |
| 23 | Teclado do celular no `text_field` (ponte nativa), prova no emulador do Modo de teste | Mateus | pronto no Android: teclado do aparelho (letras ou números, campo `keyboard`), limite ao digitar e colar, Concluir confirma, Voltar fecha sem perder o texto, a tela sobe quando o teclado cobre o campo; prova no emulador do Modo de teste em pé e deitado (cena `testes/telas/teclado`). iPhone fica para a ponte do iOS |
| 24 | Montar telas arrastando com o jogo rodando | Fernanda | pronto (cb4d28d): Montar tela (⌘⇧M) jogando; item fora da área segura ganha contorno de aviso e etiqueta. LEVE: desligado 0, ligado jogando 0,08 ms |
| 25 | Pincel do mapa de blocos 2D no editor | Fernanda (Yasmin no desenho) | pronto (c80c3aa, aprovado pela Yasmin): Pintar, Apagar, Preencher, paleta, Bloqueia passagem, desfazer por pincelada, parado e jogando; cena `testes/blocos`. Balde 200×50 em 0,55 ms. Falta: a IA pintando pelo MCP em < 100 ms (Caio) |
| 26 | Galeria de partículas com miniaturas no editor | Sabrina (Yasmin no desenho) | pronta: grade no inspetor (Do projeto / Biblioteca, 2 linhas e "+N") e janela "Ver todos" com busca e categorias; nome, descrição, grupo e miniatura no arquivo do efeito; 22 miniaturas do Codex em 224 px; aberta e parada não pede quadro; inspetor 0,86 → 0,43 MB (`panels/efeitos.rs`, EFEITOS.md). Falta: animar ao passar o mouse (fora do desenho, LEVE) |
| 27 | Idiomas: `@chave` na tela trocando na hora, idioma do aparelho, seletor na aba Jogo | André (tela), Mateus (aparelho), Fernanda (seletor) | tela pronta (André): `@chave` em texto, botão, campo, abas, lista e `set_text` (também com valores) troca no mesmo quadro do `set_language`; prova `testes/telas` cena `idiomas` e `tests/idiomas.rs`. Aparelho pronto (Mateus): idioma do celular ao abrir e trocando com o jogo aberto, sem reiniciar (Android), `sys-locale` no Mac, Windows, Linux e iPhone, idiomas lidos do pacote no celular; prova no emulador do Modo de teste. Seletor pronto (Fernanda, f37a029): barra da aba Jogo com "Do aparelho" e os idiomas do projeto, parado e jogando. Falta: iPhone (ponte do iOS) |
| 28 | Shader do projeto recebe sombra e aceita textura nos parâmetros | Júlio | pronto (EFEITOS.md, `testes/shader` cena `textura`) |
| 29 | Céu físico sem clarear demais (exposição com a atmosfera ligada) | Júlio | pronto (EFEITOS.md, `testes/luz` cena `atmosfera`) |
| 30 | Luz pré-calculada (lightmap) para cenário grande, assada no editor ou no build | André | pronto, opcional; falta prova no aparelho (`forja_runtime::bake`, `forja_assar`, `tests/luz_fixa.rs`, cena `testes/luz_fixa`; medida em BENCH.md). Botão no editor: Fernanda |
| 31 | Medir 30 personagens animados no `forja run` | Heitor | pronto: 30 personagens a 1920x1080 em 1,85 ms por quadro (vazio 1,45 ms, p95 2,24 ms); BENCH.md, `scripts/bench-animacao.sh`, `testes/animacao` cena `trinta`. Falta o editor (Thaís, 34) e o celular |
| 32 | Inimigos andando sobre terreno (`nav_agent` com terreno) e medida no `run` e no editor | Dev Senior | pronto: relevo lido direto da grade (sem raio nem teste de corpo onde a encosta é suave), busca com casas grandes para caminhos longos e casas pequenas para passagens estreitas, alvo fora de alcance sem gastar, `nav_ms` no relatório do `run` e suíte `andar` do editor; 20 agentes com voltas de 200 a 460 m: 4 → 20 chegam, quadro p50 4,1 → 0,8 ms (BENCH.md). Falta: agentes desviando uns dos outros |
| 33 | `make leve` do editor parado | Yasmin | pronto (main 6e76c9b, debug, 17/12 19:51, usuário fora e Mac com carga ~10-13 de 18 núcleos): editor parado **CPU 0,1%** (máx 0,1), footprint **197 MB** (gráficos 64, malloc 72, imagens 32; RSS 352 MB) — metas < 2% e < 250 MB ✓; `forja run` 600 quadros pico 112 MB (meta < 150 ✓, mas era 101 MB em 16/12) e 1,27 s de CPU |
| 34 | Prova na janela do editor das peças 1 a 20 e da fase 2 | Thaís | em andamento: `scripts/prova-editor.sh` (suíte `pecas` do autoteste) abre cada cena dos 15 projetos de `testes/` no editor, joga, para e confere o log, com fotos da janela, da cena e do jogo e `folha.png`; 37 de 37 cenas sem erro (testes/celular passa desde o 497f510 do Renan, `screenshot()` no editor), mais `montar`, `montar-telas` e `regioes`; itens 28 e 29 provados (shader e luz, 10 cenas). Falta: fotos da janela e da imagem do jogo saem pretas com a tela do Mac bloqueada (refazer com a tela livre); 13, 17, 18 e 19 não são de janela (testes automáticos, build, `bench-midia.sh --editor`, docs); itens 21 a 33 conforme chegam |
| 35 | Critérios de aceite e textos PT/EN da fase 2 | Lara | pronto (045e415): F21 a F35 em `RECURSOS_JOGO.md`, textos em `TEXTOS.md` §23.3 e EN; segue trocando as chaves "proposta" e revisando as fotos de cada item |

Fica esperando o usuário: SDKs com conta (anúncios, compras, Firebase, login, avaliação), iPhone, aparelho real e lojas.

## Onde fica a prova
Só cenas de teste neutras, com nomes genéricos ("veiculo", "materiais", "telas", "som", "camera"). Os jogos de
exemplo moram fora do repositório, em `../forja-exemplos`.
