# Roadmap da plataforma

16/12/2026. Dono: Rodrigo. Decisão do usuário: **primeiro terminar toda a plataforma**; nada em
iPhone ou Android físico, TestFlight ou Play por enquanto. Decisão do usuário (16/12, noite): **nada de simulador de iPhone nem emulador Android até ele pedir**.
As provas são só o `forja run` e a janela do editor no Mac.

## Frentes em andamento (prioridade nesta ordem)
**Foco agora (usuário, 16/12 noite): efeitos de cena, luz, câmera e animação** ([EFEITOS.md](EFEITOS.md)), com 4 devs novos
(Júlio, Renan, Heitor, Sabrina). Quem já está em projetos grandes termina essa parte e depois ajuda nos efeitos.
**Regra (usuário, 17/12): engine genérica, configurável para qualquer jogo** ([AGENTS.md](../AGENTS.md)). O que é de um
jogo específico fica no repositório desse jogo, em scripts, dados e presets.
**Frente nova (usuário, 17/12): peças genéricas** ([PECAS_GENERICAS.md](PECAS_GENERICAS.md)): telas, materiais, shader do
projeto, partículas por dados, veículo configurável, som, rede, serviços do celular, com dono por item. A migração em si não é agora.
0. (regra para tudo) **Forja leve** ([LEVE.md](LEVE.md)): pouca CPU e pouca memória, e **desempenho em projetos grandes** (custo pelo que mudou, não pelo tamanho). Pedido do usuário. Vem antes de tudo.
1. **Tempo real** ([TEMPO_REAL.md](TEMPO_REAL.md)): hub, watcher, aplicar ao vivo, editar jogando, script quente. **Modo de teste** (pedido do usuário, 17/12): "Ver no celular" abre o jogo no emulador Android com mudanças ao vivo (cena, script, imagem, modelo, som), sem gerar app de novo. Dono: Mateus. Simulador de iPhone e aparelho real continuam parados.
2. **Visual 2.0** ([BRASA_2.md](BRASA_2.md)).
3. **Recursos de jogo** (pedido do usuário, abaixo).
4. **Serviços mobile** ([SERVICOS_MOBILE.md](SERVICOS_MOBILE.md)): código e testes no `forja run`; nada em emulador ou simulador por enquanto.

## Recursos de jogo
| # | Recurso | O que falta | Dono | Arquivos |
|---|---|---|---|---|
| 1 | Animação | **pronto** (30 personagens no `forja run`: 1,85 ms por quadro, BENCH.md): animação pelo nome, com mistura de 0,2 s | Dev Senior | `runtime/anim.rs` |
| 2 | Telas do jogo | imagem, painel, lista com rolagem, campo de texto (runtime); montar a tela arrastando no editor | André (runtime), Fernanda (editor) | `runtime/fx`/`ui`, aba Jogo |
| 3 | Ganhar dinheiro | anúncios, compras, Firebase, push, login | Mateus (nativo), Caio (API de script) | ver SERVICOS_MOBILE |
| 4 | 2D | **runtime pronto**: quadro a quadro, espelhar, mapa de blocos; falta pintar no editor | Dev Senior (runtime), Fernanda (pincel) | `core/tiles.rs`, `runtime/tilemap.rs`, `flat.rs` |
| 5 | Inimigos espertos | **pronto**, também sobre terreno e medido no `forja run` e no editor (BENCH.md): `nav_agent`, `go_to`, `follow` e botão que mostra onde dá para andar | Dev Senior | `runtime/nav.rs` |
| 6 | Celular | vibração (só código; prova em emulador ou aparelho fica para quando o usuário pedir) | Mateus | ponte nativa |
| 7 | Cenário grande | terreno, LOD (modelo mais leve longe); luz pré-calculada depois | André | `runtime/terrain.rs` |
| 8 | Sumir aos poucos | `fade_to(alvo, segundos)` igual a `move_to`/`scale_to`; componente de transparência | Caio | `script_api`, `runtime/script.rs` |
| 9 | Arrastar com o dedo | `on_drag_start`/`on_drag`/`on_drop(alvo)` no objeto tocado, mesmo raio do `on_tap`; mouse no editor | Caio (script), André (toque) | `runtime/input.rs` |
| 10 | Vários idiomas | `idiomas/pt.json` (e en, es) no projeto, `t("chave")` no script e na tela; idioma do aparelho com troca manual | Caio (core), Lara (textos) | `core/idioma.rs` |
| 11 | Música | trilha em loop, troca suave entre músicas, volume separado de efeitos (`play_music`, `music_volume`) | André, depois da CPU parada | `runtime/audio.rs` |
Itens 8 a 11 vêm de RECURSOS_JOGO §8 (Lara): os jogos mobile mais comuns usam. Decisão do Rodrigo
(16/12): entram na v1, depois dos itens 1 a 7 de cada dono. Critérios em RECURSOS_JOGO.
Fora por agora: efeitos próprios (água, contorno) e jogo online.

Cada recurso entra com: componente no esquema, funções de script na tabela única (`script_api`),
campos no inspetor, textos no catálogo (Lara), cena de teste e teste no `run` (Thaís).
Crate nova só com ok do Rodrigo e licença compatível com GPL-3.
