---
name: forja-app
description: Configura o app de um jogo Forja pelo forja.json - nome (e por idioma), id do pacote, versão, ícone, orientação, cena inicial, tela de abertura e ajustes nativos do Android e do iPhone (permissões, versões mínimas, bibliotecas, links, Info.plist). Use quando a pessoa quiser mudar como o app aparece no celular ou nas lojas, ou antes de gerar o app.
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
`"splash": {"color": "#101113", "image": "images/logo.png"}`: cor de fundo e logo no centro (PNG com
transparência, ideal 512x512; sem `image`, usa o ícone). Aparece até o primeiro quadro do jogo. No iPhone,
por enquanto só o logo (a cor entra com o projeto Xcode). Abertura animada ou com logo do estúdio é uma
cena do jogo como `start_scene`, com um script que chama `load_scene("<cena do jogo>")`.

## Nome por idioma
`"names": {"en": "Coin Island", "es": "Isla de Monedas"}`: o celular mostra o nome no idioma dele; sem o
idioma, vale `name`.

## Ajustes do Android (`android`) e do iPhone (`ios`)
Para apps grandes. Mude só o que a pessoa pediu ou o que um recurso exige, e explique cada mudança.
- `android`: `min_sdk` (26), `target_sdk` (36), `abis` (`arm64_v8a`, `armeabi_v7a`, `x86_64`),
  `permissions` (`VIBRATE`, `POST_NOTIFICATIONS`...), `features`, `meta_data` (chaves de SDKs),
  `deep_links`, `dependencies` (`grupo:nome:versao`), `keep_screen_on`, `allow_backup`, `large_heap`.
- `ios`: `min_ios` (15.0), `devices` (`iphone`, `ipad`), `status_bar_hidden`, `usage` (motivo de cada
  permissão: camera, microphone, photos, location, tracking...), `url_schemes`, `background_modes`,
  `encryption_exempt`, `info_plist` (outras chaves do Info.plist, em JSON).
- Cada permissão nova precisa de motivo: no iPhone, em `usage`, em frase clara para a pessoa; na Play, o
  dono responde no Play Console. Avise isso ao adicionar.
- Mais arquiteturas (`abis`) deixam o app maior e o build mais lento: só com motivo.
- O que esses campos não cobrem vai na pasta `native/android/` do projeto, que entra por cima do projeto
  Android gerado. Use só como último recurso e avise a pessoa.
- Referência completa: docs/PIPELINE_BUILD.md §6 e §7. Nada disso foi provado ainda em celular.

## Servicos do celular (`services`)
Firebase, anuncios, compras, login e notificacoes, por `project_update` com `{"services": {...}}` (so o que
mudar). Cada problema volta com o campo (`services.admob.android_app_id`) e o conserto.
- Firebase: traga o arquivo com `file_add` em `config/google-services.json` (Android) ou
  `config/GoogleService-Info.plist` (iPhone); isso ja liga `services.firebase.android`/`ios`. Depois ligue
  `analytics`, `crashlytics`, `remote_config` e `messaging`. `remote_defaults` = valores padrao do Remote
  Config (numero, texto ou true/false).
- `admob`: `android_app_id` e `ios_app_id` (`ca-app-pub-...~...`) e `units` `banner`, `interstitial`,
  `rewarded`, cada um com `android` e `ios` (`ca-app-pub-.../...`). Sem id real, use os ids de teste do Google.
- `store.products`: `[{"id": "coins_100", "kind": "consumable"}, {"id": "no_ads", "kind": "permanent"}]`, com
  o mesmo id cadastrado na Google Play e na App Store.
- `login`: `google_web_client_id`, `google_ios_client_id` e `apple` (a App Store exige Apple quando ha Google).
- `push`: `local` (o jogo marca) e `remote` (pelo servidor; precisa de `firebase.messaging`).
- Formato completo: docs/SERVICOS_MOBILE.md §5. Ligar cada servico no app e etapa do build, ainda em andamento.

## Assinatura (`signing`)
`signing` sem campos mostra o que falta para assinar; com `keystore` (caminho completo, FORA do projeto) e
`alias` registra a chave de envio do Android. A senha nunca passa pelo MCP: peca a pessoa para guardar no
editor (Configuracoes do projeto > Assinatura) ou no Terminal, com o comando que o conserto mostra.

## Regras
- Nunca invente um `bundle_id` de outra empresa: use o estúdio da pessoa ou pergunte.
- Depois de mudar, rode `validate` e mostre como ficou.
