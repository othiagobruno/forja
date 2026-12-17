# Efeitos de cena: luz, câmera e animação

16/12/2026. Dono: Rodrigo. Pedido do usuário: **"focar agora em efeitos de cena, efeitos de luz, de câmera
e animações, vamos tentar criar alguma coisa legal."**

Esta é a frente principal agora. A frente 0 (LEVE.md) continua como **regra**: efeito novo não pode
deixar o editor parado gastando CPU, e cada efeito tem custo medido e um jeito de desligar no celular
(qualidade baixa/média/alta). Nada de celular nem simulador até o usuário pedir: provas no `forja run`
(fotos) e no editor.

## O que é "legal" (a vitrine)
Uma cena nova `projects/vitrine` que mostra tudo junto e serve de prova:
pôr do sol com céu e neblina, brilho (bloom) nas moedas e lanternas, luzes de tocha piscando com sombra,
água e poeira em partículas, câmera que segue o jogador com suavidade, tremida ao pular, corte de cena com
fade e uma câmera de abertura que passeia pela ilha. Antes e depois em foto, lado a lado no README.

## Peças
| Área | O que entra | Dono |
|---|---|---|
| Luz | luz do sol com hora do dia, céu (atmosfera), neblina por distância, luz pontual e spot com sombra, luz que pisca/pulsa, ambiente que acompanha o céu | **Júlio** (novo) com André |
| Pós-processamento | perfil "Visual" da câmera: tonemapping, bloom, exposição, cor (saturação, contraste, temperatura), vinheta, aberração, profundidade de campo; presets prontos (Dia, Pôr do sol, Noite, Retrô) | **Júlio** |
| Câmera | seguir com suavidade e limites, olhar para, tremida (shake) com força e duração, zoom suave, transição entre câmeras, trilho de câmera (passeio) e fade/corte de tela | **Renan** (novo) |
| Animação | tweens com curvas (ease in/out, elástico, quique) para posição, giro, escala, cor, luz e transparência; sequência e paralelo; linha do tempo simples (keyframes) salva na cena | **Heitor** (novo) com Dev Senior |
| Partículas e VFX | emissores (fogo, fumaça, faísca, poeira, chuva, explosão, rastro), presets, colisão simples com o chão, custo por partícula medido | **Sabrina** (nova) |
| Script | funções na tabela única (`script_api`): `shake`, `camera_follow`, `fade_screen`, `tween`, `light_flicker`, `emit`, `set_visual("pôr do sol")` | Caio, com cada dono |
| Editor | inspetor para cada componente novo, botão de preset, prévia ao vivo na aba Cena sem Jogar, linha do tempo simples | Fernanda |
| Vitrine e textos | cena `projects/vitrine`, textos no catálogo | Lara (textos), Rodrigo (vitrine) |

## Como cada peça entra
Componente no esquema (`forja_core`), funções na `script_api`, campos no inspetor, textos (Lara),
teste no `forja run` com foto e `expect`, custo em `forja bench` (ms por quadro e memória) e nível de
qualidade para celular. Crate nova só com ok do Rodrigo e licença compatível com GPL-3 (prefira o que o
Bevy 0.20 já traz).
