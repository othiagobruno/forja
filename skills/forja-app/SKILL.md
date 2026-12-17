---
name: forja-app
description: Configura o app de um jogo Forja (nome, id do pacote, versão, ícone, orientação, cena inicial e tela de abertura) pelo forja.json. Use quando a pessoa quiser mudar como o app aparece no celular ou nas lojas, ou antes de gerar o app.
---

# Configurar o app (forja.json)

Tudo que define o app fica no `forja.json` do projeto. Mude pela ferramenta `project_update` do MCP
(ou `forja project --set '<json>'`): ela confere tudo e não grava nada se algum campo ficar inválido,
devolvendo o problema e o conserto de cada campo. Leia o estado atual com `project_info` antes.

## Campos
- `name`: nome embaixo do ícone. Curto: o celular corta depois de ~12 letras. O Forja aceita até 50, mas
  **o título na Google Play aceita no máximo 30 letras**: avise antes de a pessoa chegar na hora de enviar.
- `bundle_id`: id nas lojas, formato `com.estudio.jogo` (minúsculas, números e pontos, 2 partes ou mais,
  sem palavras reservadas do Java como `new` ou `class`). **Avise a pessoa: depois do 1º envio a uma loja,
  ele não pode mais mudar.**
- `version`: X.Y.Z. Z para correção, Y para novidade, X para mudança grande. O número de build sai dela
  (1.2.3 vira 1002003). Cada envio a uma loja precisa de versão nova: suba pelo menos o Z antes.
- `icon`: PNG quadrado dentro do projeto (ex.: `images/icone.png`), ideal 1024x1024, sem transparência,
  com a arte no centro (o Android corta em círculo). `null` volta para o ícone padrão do Forja.
- `orientation`: `portrait` (em pé) ou `landscape` (deitado).
- `start_scene`: nome de uma cena de `scenes/`, sem pasta nem extensão.

## Tela de abertura
Ainda não existe no Forja (proposta em docs/PIPELINE_BUILD.md §6, campo `splash` com `color` e `image`).
Se a pessoa pedir hoje, faça uma cena de abertura como `start_scene`, com o logo e um script que chama
`load_scene("<cena do jogo>")` depois de 1 a 2 s, e diga que a tela de abertura do sistema vem depois.

## Regras
- Nunca invente um `bundle_id` de outra empresa: use o estúdio da pessoa ou pergunte.
- Depois de mudar, rode `validate` e mostre como ficou.
