# Preparar o Forja para o TCR, sem nichar a engine

17/12/2026. Dono: Rodrigo. Pedido do usuário: o Forja precisa ter tudo o que o TCR (jogo de carro em Unity,
`Desktop/jogos/CarrosRebaixados`) vai usar quando for migrado. A migração não é agora.
**Regra (usuário, 17/12):** a engine é genérica e configurável para qualquer jogo (ver `AGENTS.md`). O TCR
só serve de lista de necessidades: cada linha abaixo é uma **peça genérica** da engine, e o que é do TCR
(nitro, neon, garagem, rádio, trânsito, loja) será feito **no projeto do jogo**, com scripts, dados e presets.

## Peças genéricas, por dono

| # | Peça genérica da engine | Dono | No TCR, vira (no projeto do jogo) |
|---|---|---|---|
| 1 | Telas: `image` (9 fatias), `panel`, `list` com rolagem, `text_field`, `tabs`, mostrar/esconder grupos, tween de itens | André | garagem, loja, HUD |
| 2 | Montar telas arrastando no editor | Fernanda | todas as telas |
| 3 | Sistema de estilos e temas de tela: estilos são **arquivos do projeto** (`styles/*.json`), a engine só lê; o editor oferece uma biblioteca neutra que copia para o projeto | Yasmin | cartão da loja, barra de XP, selo de preço (estilos do jogo) |
| 4 | Material completo e por parte do modelo: cor, metálico, aspereza, verniz, emissivo, transparência/tingido, textura e máscara, trocado pelo script por nó ou material do `.glb` (`set_material(id, parte, {...})`); luzes como componentes normais presas a nós | Júlio | lataria, peças, insulfilm, faróis, neon (scripts do jogo) |
| 5 | Shader do projeto (`.wgsl`) com parâmetros no inspetor; exemplos (mar, céu, poça) como **arquivos de exemplo**, não embutidos | Júlio | pintura perolada, livery, adesivos, mar, céu |
| 6 | Partículas definidas por **dados do projeto** (`particles/*.json`, todos os parâmetros abertos); a biblioteca pronta é copiada para o projeto quando escolhida; nenhum efeito com nome de jogo no código | Sabrina | nitro, faísca no chão, pneu furado, brilho do neon |
| 7 | Veículo genérico: rodas configuráveis (raio, largura, cambagem, suspensão, aderência, tração, direção), motor e marchas por curva, forças e aderência ajustáveis pelo script, juntas para engatar objetos, equilíbrio para 2 rodas | Dev Senior | nitro (força), drift (aderência), reboque, moto |
| 8 | Grafo de caminhos (pontos ligados) com seguir caminho, desvio e prioridade; reaproveitar objetos (pool); calcular só perto da câmera | Dev Senior | trânsito, pedestres, polícia |
| 9 | Som: tom e volume por som tocando, misturar laços, música lida do arquivo aos poucos com troca suave, canais de volume | André (base), Dev Senior (exemplo de motor por giro num projeto) | ronco pelo RPM, rádio, paredão |
| 10 | Terreno por imagem de relevo com texturas misturadas; LOD por distância | André | parque off-road, cidade grande |
| 11 | Câmera: presa a um objeto com deslocamento, órbita por toque, câmera livre, renderizar uma câmera numa imagem da tela, foto da tela (`screenshot`) | Renan | câmera do capô, garagem, modo foto, minimapa (scripts do jogo) |
| 12 | Animação: retarget entre modelos, conjuntos de animação trocáveis, IK de 2 ossos | Heitor | pedestres, danças, mãos no volante |
| 13 | Rede: HTTP e WebSocket pelo script, sem travar o quadro | Caio | login, salas, chat, ranking (servidor Node do TCR) |
| 14 | Dados do projeto em JSON com referências validadas pelo `check`; data e hora reais | Caio | catálogo de carros e peças, prêmio diário |
| 15 | Serviços do celular genéricos: anúncios, compras, analytics, crash, config remota, login, notificações, consentimento, avaliação | Mateus (nativo), Caio (script) | economia e receita do TCR |
| 16 | Sensores e saída nativa: inclinação, vibração, salvar na galeria, compartilhar | Mateus | virar inclinando, modo foto |
| 17 | Jogo grande: texturas comprimidas, pacotes extras de arquivos, carregar sob demanda | Mateus | 81 carros, 1,7 GB |
| 18 | Prova de escala com projeto gerado do tamanho do TCR | Thaís | — |
| 19 | Critérios de aceite escritos em termos genéricos e textos PT/EN | Lara | — |

## Onde fica a prova
No repositório do Forja só entram cenas de teste neutras ("veiculo", "materiais", "telas"), com nomes genéricos.
Nada do TCR (nitro, neon, faróis, garagem, loja) entra aqui, nem em `projects/`: isso será feito no repositório do
TCR, usando as peças acima.

## O que já entrou nichado e precisa voltar a ser genérico
Do commit 7c17ab3 e anteriores: `paint` com `set_paint`, `set_part_color`, `set_tint`, `set_headlights`, `set_neon`
(→ item 4); estilos de partícula no código como `Nitro`, `Scrape`, `FlatTire`, `NeonGlow`, `TireSmoke`, `Exhaust`,
`MuzzleFlash`, `Magic`, `Heal` (→ item 6, viram presets em dados); `photo_mode`/`take_photo` e `minimap` (→ item 11);
`set_vehicle`/`car_info`/nitro/drift embutidos (→ item 7). Cada dono converte o seu e prova com uma cena de teste
neutra, sem quebrar os projetos de exemplo.
