---
name: forja-app
description: Configura o app de um jogo Forja (nome, id do pacote, versao, icone, orientacao, cena inicial e tela de abertura) pelo forja.json. Use quando a pessoa quiser mudar como o app aparece no celular ou nas lojas, ou antes de gerar o app.
---

# Configurar o app (forja.json)

Tudo que define o app fica no `forja.json` do projeto. Mude pela ferramenta `project_update` do MCP
(ou `forja project --set '<json>'`): ela confere tudo e nao grava nada se algum campo ficar invalido,
devolvendo o problema e o conserto de cada campo. Leia o estado atual com `project_info` antes.

## Campos
- `name`: nome embaixo do icone. Curto: o celular corta depois de ~12 letras (o limite e 50).
- `bundle_id`: id nas lojas, formato `com.estudio.jogo` (minusculas, numeros e pontos, 2 partes ou mais,
  sem palavras reservadas do Java como `new` ou `class`). **Avise a pessoa: depois do 1o envio a uma loja
  ele nao pode mais mudar.**
- `version`: X.Y.Z. Z para correcao, Y para novidade, X para mudanca grande. O numero de build sai dela
  (1.2.3 vira 1002003). Cada envio a uma loja precisa de versao nova: suba pelo menos o Z antes.
- `icon`: PNG quadrado dentro do projeto (ex.: `images/icone.png`), ideal 1024x1024, sem transparencia,
  com a arte no centro (o Android corta em circulo). `null` volta para o icone padrao do Forja.
- `orientation`: `portrait` ou `landscape`.
- `start_scene`: nome de uma cena de `scenes/`, sem pasta nem extensao.

## Tela de abertura
Ainda nao existe no Forja (proposta em docs/PIPELINE_BUILD.md §6, campo `splash` com `color` e `image`).
Se a pessoa pedir hoje, faca uma cena de abertura como `start_scene`, com o logo e um script que chama
`load_scene("<cena do jogo>")` depois de 1 a 2 s, e diga que a tela de abertura do sistema vem depois.

## Regras
- Nunca invente um `bundle_id` de outra empresa; use o estudio da pessoa ou pergunte.
- Depois de mudar, rode `validate` e mostre o que ficou.
