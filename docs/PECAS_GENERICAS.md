# Peças genéricas da plataforma

17/12/2026. Dono: Rodrigo. Objetivo: o Forja ter as peças que um jogo mobile completo precisa (telas, materiais,
shaders, partículas, veículos, som, câmera, animação, rede, dados, serviços do celular, jogos grandes), todas
**genéricas e configuráveis para qualquer jogo** (`AGENTS.md`). Nada de jogo específico entra no repositório: cada
jogo monta o que é dele (efeitos, telas, câmeras, regras) com scripts, dados e presets em cima destas peças.

Regras de sempre: LEVE vem antes de tudo (commit cita antes/depois). Cada peça entra com componente no esquema,
funções na tabela única (`script_api`), campos no inspetor, textos no catálogo (PT e EN), cena de teste neutra e
teste no `forja run`. Crate nova só com ok do Rodrigo e licença compatível com GPL-3. Nada em aparelho, simulador
ou loja; emulador só no Modo de teste. Critérios de aceite: `RECURSOS_JOGO.md`, parte "Peças genéricas".

| # | Peça genérica | Dono |
|---|---|---|
| 1 | Telas: `image` (9 fatias), `panel`, `list` com rolagem, `text_field`, `tabs`, mostrar/esconder grupos, tween de itens | André |
| 2 | Montar telas arrastando no editor | Fernanda |
| 3 | Estilos e temas de tela como arquivos do projeto (`styles/*.json`); biblioteca neutra que o editor copia para o projeto | Yasmin |
| 4 | Material completo e por parte do modelo (cor, metálico, aspereza, verniz, emissivo, tingido, textura, máscara), trocado pelo script por nó ou material do `.glb`; luzes como componentes normais presas a nós | Júlio |
| 5 | Shader do projeto (`.wgsl`) com parâmetros no inspetor; exemplos (água, céu, poça) como arquivos de exemplo | Júlio |
| 6 | Partículas definidas por dados do projeto (`particles/*.json`, todos os parâmetros abertos); biblioteca neutra copiada para o projeto | Sabrina |
| 7 | Veículo configurável: rodas (raio, largura, cambagem, suspensão, aderência, tração, direção), motor e marchas por curva, forças e aderência pelo script, juntas para engatar objetos, equilíbrio de 2 rodas | Dev Senior |
| 8 | Grafo de caminhos com seguir caminho, desvio e prioridade; reaproveitar objetos (pool); calcular só perto da câmera | Dev Senior |
| 9 | Som: tom e volume por som tocando, misturar laços, música lida do arquivo aos poucos com troca suave, canais de volume | André (base), Dev Senior (exemplo de som por velocidade numa cena de teste) |
| 10 | Terreno por imagem de relevo com texturas misturadas; LOD por distância | André |
| 11 | Câmera presa a um objeto com deslocamento, órbita por toque, câmera livre, câmera desenhando numa imagem da tela, foto da tela (`screenshot`) | Renan |
| 12 | Animação: retarget entre modelos, conjuntos de animação trocáveis, IK de 2 ossos | Heitor |
| 13 | Rede: HTTP e WebSocket pelo script, sem travar o quadro | Caio |
| 14 | Dados do projeto em JSON com referências validadas pelo `check`; data e hora reais | Caio |
| 15 | Serviços do celular: anúncios, compras, analytics, crash, config remota, login, notificações, consentimento, avaliação | Mateus (nativo), Caio (script) |
| 16 | Sensores e saída nativa: inclinação, vibração, salvar na galeria, compartilhar | Mateus |
| 17 | Jogo grande: texturas comprimidas, pacotes extras de arquivos, carregar sob demanda | Mateus |
| 18 | Prova de escala com um projeto gerado grande (muitos modelos, texturas e sons) | Thaís |
| 19 | Critérios de aceite em termos genéricos e textos PT/EN | Lara |

## Onde fica a prova
Só cenas de teste neutras, com nomes genéricos ("veiculo", "materiais", "telas", "som", "camera"). Os jogos de
exemplo moram fora do repositório, em `../forja-exemplos`.
