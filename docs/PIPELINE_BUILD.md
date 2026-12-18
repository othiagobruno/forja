# Pipeline de build do app

16/12/2026. Dono: Mateus (plataformas e builds). Pedido do usuário: quem cria jogos com o Forja precisa
gerar o app fora do próprio computador (GitHub Actions ou Codemagic), com versão, nome, ícones e tela de
abertura definidos de um jeito só, e com tudo isso em skills prontas para a IA usar pelo MCP.

## 1. Resumo

| Parte | Como fica | Estado |
|---|---|---|
| Configuração do app | tudo no `forja.json` do jogo: nome, id, versão, ícone, orientação, cena inicial | pronto |
| Versão e número de build | `version` "1.2.3" gera o número de build 1002003 sozinho | pronto |
| Ícones | um PNG quadrado de 1024 gera todos os tamanhos | pronto |
| Tela de abertura (splash) | campo `splash` com cor e imagem | pronto em código (§6) |
| Ajustes nativos | nome por idioma, blocos `android` e `ios`, pasta `native/` | pronto em código (§7) |
| Assinatura Android | chave de envio fora do projeto; no CI, por segredos | pronto |
| Pipeline | `forja ci github` ou `forja ci codemagic` escreve o arquivo no projeto | pronto, ainda não rodado num serviço |
| Skills para a IA | `skills/` no repositório e tópicos `app`, `build` e `ci` no manual do MCP | pronto |
| iPhone (.ipa e TestFlight) | projeto Xcode e assinatura da Apple | fase 2 (decisão do usuário: nada de aparelho real por enquanto) |
| Envio às lojas | sempre uma pessoa; automático só na fase 2, com aprovação | regra |

## 2. Quem faz o quê

- **Dono do jogo:** cria as contas (Play Console, GitHub ou Codemagic), guarda a chave de envio, cadastra os
  segredos no serviço e decide quando enviar à loja.
- **IA (pelo MCP):** ajusta o `forja.json`, confere o projeto, sobe a versão, gera o arquivo do pipeline e
  explica o passo a passo dos segredos. Nunca pede senha no chat e nunca publica.
- **Forja:** valida tudo antes de compilar, gera ícones e números, assina com a chave informada e entrega o
  `.aab` (Play) ou o `.apk` (teste).

## 3. O `forja.json` controla o app

```json
{
  "name": "Meu Jogo",
  "bundle_id": "com.estudio.meujogo",
  "version": "1.2.3",
  "start_scene": "main",
  "orientation": "portrait",
  "icon": "images/icone.png"
}
```

| Campo | Vira | Regras (o Forja confere antes de compilar) |
|---|---|---|
| `name` | nome embaixo do ícone (Android `android:label`, iPhone `CFBundleDisplayName`) | até 50 letras (o título na Play aceita 30); o celular corta depois de ~12 na tela inicial |
| `bundle_id` | id do pacote nas lojas | 2 partes ou mais, minúsculas, sem palavra reservada do Java; **não muda depois do 1º envio** |
| `version` | versão que a pessoa vê (`versionName`, `CFBundleShortVersionString`) | X.Y.Z, cada parte de 0 a 999 (X até 2099); 1.0 vale como 1.0.0 |
| `icon` | ícone em todos os tamanhos | PNG quadrado dentro do projeto, ideal 1024x1024, sem transparência |
| `orientation` | `portrait` ou `landscape` | |
| `start_scene` | primeira cena | precisa existir em `scenes/` |

Mudar: no editor (Configurações do projeto), na linha de comando (`forja project --set '{"version":"1.2.4"}'`)
ou pela IA (ferramenta `project_update`). Campo inválido não é gravado e vem com o conserto.

## 4. Versão e número de build

- A versão segue X.Y.Z: **Z** para correção, **Y** para novidade, **X** para mudança grande.
- O número de build sai da versão: `X*1.000.000 + Y*1.000 + Z`. Exemplo: 1.2.3 vira 1002003. Ele vai para
  `versionCode` (Android) e `CFBundleVersion` (iPhone). Assim ele sempre cresce quando a versão cresce, e o
  mesmo código gera sempre o mesmo número, no computador ou no CI.
- **Cada envio à loja é uma versão nova.** A Play e a App Store recusam um número de build repetido. Antes
  de enviar, suba pelo menos o Z.
- No git, a versão vira uma tag `v1.2.3`. Criar a tag dispara o pipeline. O pipeline confere se a tag é igual
  à `version` do `forja.json` e para se não for.

## 5. Ícones

- Um PNG quadrado de 1024x1024, sem transparência (a App Store recusa canal alfa), com a arte principal no
  centro: o Android corta o ícone em círculo e mostra só os ~66% do meio.
- O Forja gera os tamanhos: Android 48, 72, 96, 144 e 192 px (mdpi a xxxhdpi); iPhone 120 e 180 px e iPad
  152 px. A versão de 1024 da App Store entra na fase 2, junto com o projeto Xcode.
- Sem `icon`, o jogo sai com a bigorna do Forja (`assets/icon-mobile.png`).
- Ícone adaptativo do Android (frente e fundo separados) fica para a fase 2.

## 6. Tela de abertura (splash)

O que aparece entre tocar no ícone e o primeiro quadro do jogo (sem ela, uma tela preta de 1 a 2 s).

```json
"splash": { "color": "#101113", "image": "images/logo.png" }
```

- **`color`** (obrigatório): fundo da tela inteira, `#rrggbb`.
- **`image`** (opcional): logo no centro, PNG com transparência dentro do projeto, ideal 512x512. Sem
  imagem, usa o ícone.
- **Android:** a cor e o logo viram o fundo da janela do jogo (todas as versões) e, a partir do Android 12,
  a tela de abertura do próprio sistema (`windowSplashScreenBackground` e ícone central).
- **iPhone:** o logo vai no `UILaunchScreen` do Info.plist. A cor de fundo no iPhone pede o catálogo de
  assets do projeto Xcode e entra na fase 2.
- Fica até o primeiro quadro do jogo. Uma abertura animada ou com o logo do estúdio é uma cena do próprio
  jogo (`start_scene`), feita com scripts (`load_scene` para seguir).

## 7. Ajustes nativos (para apps grandes)

Três camadas, da mais segura para a mais livre. A IA e o editor usam só as duas primeiras.

### 7.1 Nome por idioma
```json
"names": { "en": "My Game", "es": "Mi Juego", "pt-BR": "Meu Jogo" }
```
O celular mostra o nome no idioma dele; sem o idioma, vale `name`. Android: `values-<idioma>/strings.xml`.
iPhone: `<idioma>.lproj/InfoPlist.strings` e `CFBundleLocalizations`.

### 7.2 Bloco `android`
```json
"android": {
  "min_sdk": 26, "target_sdk": 36,
  "abis": ["arm64_v8a", "armeabi_v7a", "x86_64"],
  "permissions": ["VIBRATE", "POST_NOTIFICATIONS", "com.google.android.gms.permission.AD_ID"],
  "features": [{ "name": "android.hardware.camera", "required": false }],
  "meta_data": { "com.google.android.gms.ads.APPLICATION_ID": "ca-app-pub-...~..." },
  "deep_links": [{ "scheme": "https", "host": "meujogo.com", "path_prefix": "/convite", "auto_verify": true }],
  "dependencies": ["com.google.android.play:review:2.0.2"],
  "keep_screen_on": true, "allow_backup": false, "large_heap": false
}
```
| Campo | Padrão | Para quê | Regra |
|---|---|---|---|
| `min_sdk` | 26 (Android 8) | celular mais antigo aceito | 26 até o `target_sdk` |
| `target_sdk` | 36 | API alvo (a Play exige recente) | 34 a 36 |
| `abis` | `arm64_v8a` | processadores: `armeabi_v7a` (32 bits antigos), `x86_64` (emuladores, Chromebook) | cada uma aumenta o app e o build; o alvo do Rust precisa estar instalado (o build diz o comando) |
| `permissions` | nenhuma | nome curto (`VIBRATE`) ou completo | repetidas saem uma vez; o resultado do build lista todas, porque a Play pergunta o motivo das sensíveis. `INTERNET` entra sozinha quando algum script usa `http_get`, `http_post` ou `ws_connect`; `VIBRATE`, com `vibrate`; `WRITE_EXTERNAL_STORAGE` só até o Android 9 (`maxSdkVersion` 28), com `save_image`. Com `share`, o manifesto ganha o `FileProvider` que entrega a imagem a outro app |
| `features` | nenhuma | hardware usado; `required: false` deixa instalar sem ele | nome do Android |
| `meta_data` | nenhuma | chaves de SDKs no `application` | nome com pontos |
| `deep_links` | nenhum | links que abrem o jogo | `auto_verify` só com `https` e `host` (o site precisa do `assetlinks.json`) |
| `dependencies` | nenhuma | bibliotecas do Gradle | `grupo:nome:versao` |
| `keep_screen_on` | true | tela não apaga durante o jogo | |
| `allow_backup` | false | backup dos dados no Google Drive | |
| `large_heap` | false | mais memória para jogos grandes | |
| `asset_packs` | nenhum | pacotes extras de arquivos no AAB da Play: `[{"name": "fase2", "folders": ["models/fase2", "sounds/fase2"], "mode": "on_demand"}]` | pacotes de recursos da Play, com 3 entregas (`mode`): `install_time` (padrão, junto com o app), `fast_follow` (logo depois da instalação, sozinho) e `on_demand` (só quando o script pede, `pack_load`). As pastas saem do app base e vão num módulo próprio. O jogo lê pelos mesmos caminhos; `pack_load(nome)`, `pack_unload(nome)`, `pack_state(nome)` e `on_pack(nome, estado)` baixam, soltam e mostram o progresso (peça 22). No APK de teste e no computador tudo fica junto. Cenas e scripts ficam no app base. Limites, biblioteca e licença: §7.6 |
| `compress_textures` | true | texturas de material (campo `texture` nas cenas e em `materials/`) vão para o app em ASTC 4x4 (KTX2): 4 vezes menos memória de vídeo | o astcenc oficial é baixado na primeira vez para `tools/astcenc/` (versão fixa, SHA-256 conferido, `scripts/ferramentas/astcenc.sh`); cada textura é comprimida uma vez e guardada em `.forja/texturas/`. Lado que não é múltiplo de 4, sprites, mapas de blocos, telas e terreno ficam PNG. O registro do build mostra a memória antes e depois |

### 7.3 Bloco `ios`
```json
"ios": {
  "min_ios": "15.0", "devices": ["iphone", "ipad"], "status_bar_hidden": true,
  "usage": { "camera": "Para tirar a foto do seu personagem", "tracking": "Para mostrar anúncios do seu interesse" },
  "url_schemes": ["meujogo"], "background_modes": ["audio"], "encryption_exempt": true,
  "info_plist": { "GADApplicationIdentifier": "ca-app-pub-...~...", "SKAdNetworkItems": [{ "SKAdNetworkIdentifier": "cstr6suwn9.skadnetwork" }] }
}
```
| Campo | Padrão | Para quê | Regra |
|---|---|---|---|
| `min_ios` | 15.0 | iOS mais antigo aceito | 15.0 ou mais |
| `devices` | iphone e ipad | aparelhos | pelo menos um |
| `status_bar_hidden` | true | esconde a barra de cima | |
| `usage` | nenhum | motivo de cada permissão (vira `NS...UsageDescription`) | chaves: camera, microphone, photos, photos_add, location, tracking, contacts, bluetooth, motion, face_id, calendars, speech; motivo claro (a Apple recusa vago) |
| `url_schemes` | nenhum | `meujogo://` abre o jogo | minúsculas |
| `background_modes` | nenhum | audio, fetch, remote-notification, processing, location | |
| `encryption_exempt` | true | só criptografia do sistema (HTTPS): evita a pergunta de exportação | |
| `info_plist` | nenhuma | qualquer outra chave (SDKs, `SKAdNetworkItems`...) em JSON | não troca chave que outro campo controla (id, versão, ícone, `usage`...) |

Links universais (`associated_domains`) e outras permissões especiais da Apple são "entitlements" da
assinatura e entram com o projeto Xcode da fase 2.

### 7.4 Pasta `native/` (saída de emergência)
- `native/android/` vai **por cima** do projeto Android gerado, a cada build: o mesmo caminho de
  `.forja/android/` (por exemplo `native/android/app/src/main/res/xml/network_security_config.xml` ou um
  `native/android/app/src/main/java/...` próprio). O registro do build diz quantos arquivos entraram.
- Trocar um arquivo que o Forja gera (manifesto, `build.gradle`) pela pasta `native/` desliga os campos
  acima para aquele arquivo: só quando não há outro jeito.
- O iPhone usa `info_plist`; uma pasta `native/ios/` entra com o projeto Xcode da fase 2.
- Nada de chave, senha ou `google-services.json` com segredo nessa pasta se o repositório for público.

### 7.5 Como o Forja aplica
- Tudo é validado no `forja project --set`, na ferramenta `project_update` e antes de cada build: campo
  inválido não é gravado e vem com o conserto.
- O manifesto, o `build.gradle`, os recursos e o Info.plist são gerados de novo a cada build. Mexer em
  `.forja/` à mão não adianta: some no próximo build.
- **Provado só em teste:** os arquivos gerados passam no `xmllint` e no `plutil`. O app com esses ajustes
  ainda não rodou em emulador nem simulador (decisão do usuário: nada de celular por enquanto).

### 7.6 Pacotes extras (`android.asset_packs`)
- **Entregas.** `install_time` vai junto na instalação. `fast_follow` a Play baixa sozinha logo depois; o jogo pode
  abrir antes, e `pack_state` diz quando chegou. `on_demand` só desce quando o script chama `pack_load(nome)`.
  `on_pack(nome, estado)` avisa quando fica pronto ou falha (lado do script: Caio, peça 22).
- **Limites da Play** (download comprimido; página oficial "Google Play maximum size limits",
  <https://support.google.com/googleplay/android-developer/answer/9859372>, lida em 17/12/2026): app base 500 MB;
  cada pacote 1,5 GB; app base mais pacotes `install_time` 4 GB; `fast_follow` e `on_demand` somados 30 GB; até
  100 pacotes. O `check`, o `forja project` e o registro do build avisam (sem barrar) qual pacote passou e quanto, contando os
  arquivos como estão; o download comprimido costuma ser um pouco menor. Mais de 100 pacotes é erro.
- **Registro do build:** tamanho de cada pacote, o total ("Pacotes extras: n, X MB no total") e os avisos.
- **Biblioteca do Google.** `fast_follow` e `on_demand` precisam da `com.google.android.play:asset-delivery:2.3.0`
  para pedir o pacote e achar a pasta dele no aparelho. Ela entra **só** no `build.gradle` gerado de um jogo que
  tem um desses pacotes, junto com `ForjaPacks.java` (`templates/android-pacotes`). Nada dela fica no
  repositório nem no binário da engine; o Gradle baixa do maven do Google na hora do build.
  - Licença: "Play Core Software Development Kit Terms of Service"
    (<https://developer.android.com/guide/playcore/license>). São termos próprios do Google, não uma licença
    livre.
  - Vêm junto: `androidx.work:work-runtime` 2.9.1 (Apache-2.0), `com.google.android.gms:play-services-basement`
    18.4.0 e `play-services-tasks` 18.2.0 (termos do Google) e `com.google.android.play:core-common` 2.0.4 (Play
    Core ToS).
  - Publicar um jogo com ela vale pela **exceção da GPL-3 para SDKs das plataformas** (`LICENSE-EXCEPTION`, GPL-3
    §7), escolhida pelo usuário em 17/12/2026. A regra continua: o SDK só entra no projeto Android gerado do jogo
    que usa o recurso, nunca no repositório nem no binário da engine, e cada SDK novo passa pelo CTO antes.
- **Sem a biblioteca** (APK de teste, Modo de teste): os arquivos vão dentro do app, e o lado Java responde na hora:
  "pronto" para `pack.states` e `pack.fetch`, e "não instalado" para `pack.remove`.

## 8. Assinatura

### Android
- **No computador:** `forja signing --keystore ~/ChavesAndroid/jogo-upload.jks --alias upload` registra só o
  caminho, fora do projeto (o Forja recusa chave dentro da pasta do jogo). A senha fica no Chaves do macOS
  (guia `docs/guias/android-chave-de-envio.md`).
- **No CI:** sem Chaves nem arquivo. A chave vem de um segredo e as variáveis
  `FORJA_ANDROID_KEYSTORE`, `FORJA_ANDROID_KEY_ALIAS`, `FORJA_ANDROID_STORE_PASSWORD` e
  `FORJA_ANDROID_KEY_PASSWORD` valem no lugar do registro. Elas chegam ao Gradle só pelo ambiente do
  processo e nunca aparecem no registro do build.
- A chave de envio é do dono do jogo. Perdeu, só a Play troca (pedido no Play Console).

### iPhone (fase 2)
Time da Apple, certificado e perfil de distribuição, mais o projeto Xcode para aparelho. No Codemagic, a
assinatura automática da Apple (chave da API do App Store Connect). Parado por decisão do usuário.

## 9. Pipeline no GitHub Actions ou no Codemagic

```
forja ci github        -> .github/workflows/forja.yml
forja ci codemagic     -> codemagic.yaml
   --forja-ref v0.3.0  fixa a versão do Forja (padrão: main)
   --force             troca um arquivo que já existe
```

O projeto do jogo precisa ser a **raiz do repositório git** (o `forja.json` na raiz). O comando também põe
`.forja/` no `.gitignore` do jogo.

O que o pipeline faz, nos dois serviços:
1. baixa o jogo e o Forja na versão fixada (`FORJA_REF`);
2. instala o Rust do Forja, o alvo do Android e o `cargo-ndk` (com cache entre builds);
3. monta a chave de envio a partir do segredo, numa pasta temporária fora do projeto;
4. confere o projeto (`forja check`) e as ferramentas (`forja doctor android`);
5. gera o AAB assinado (`forja build android_release`);
6. guarda o `.aab` e o registro do build como artefato, e apaga a chave da máquina.

| | GitHub Actions | Codemagic |
|---|---|---|
| Quando roda | tag `v*` ou à mão (Run workflow) | tag `v*` ou à mão |
| Máquina | Linux (Ubuntu 24.04) | Linux (linux_x2) |
| Chave de envio | segredo `FORJA_ANDROID_KEYSTORE_BASE64` + alias e senhas | "Android keystores" com a referência `forja_upload` |
| Saída | artefato `android-aab` do run | artefatos do build |
| Custo | minutos de Linux, os mais baratos | plano do Codemagic |

- **Por que Linux:** os ícones são gerados em Rust (crate `image`, filtro Lanczos3), sem o `sips` do macOS.
  Comparado com o `sips` num ícone de 1024: diferença média de 0,37/255 em 192 px e 0,53/255 em 120 px
  (PSNR 43,8 e 41,1 dB), ou seja, igual a olho nu.
- **Repositório do Forja privado:** hoje o GitHub dele é privado. Enquanto for, cada jogo precisa de um
  segredo `FORJA_ENGINE_TOKEN` com leitura do repositório. Quando ele ficar público, o segredo some.
- **Primeiro build:** compila o motor inteiro (20 a 40 min). Com o cache, os próximos levam uns 10 min.

## 10. Publicar nas lojas

- O pipeline **só gera**. Quem envia o `.aab` é o dono do jogo: o primeiro de cada app sempre à mão, no Play
  Console (teste interno).
- **Fase 2, com aprovação:** envio automático para o teste interno da Play (conta de serviço do Google, bloco
  `publishing` comentado no `codemagic.yaml`) e para o TestFlight.

## 11. Skills e MCP

- `skills/forja-app/SKILL.md`: configurar o app (nome, id, versão, ícone, orientação, tela de abertura).
- `skills/forja-build/SKILL.md`: gerar o app de teste e o da loja, assinatura e o que fazer quando falha.
- `skills/forja-ci/SKILL.md`: montar o pipeline no GitHub Actions ou no Codemagic, segredos e tags.
- `skills/forja-jogo/SKILL.md`: criar ou melhorar o jogo da pessoa (menor versão jogável, duas jogadas de prova, conserto mais barato). No MCP: `guide` com topic `jogo`.
- No MCP, o manual (`guide`) ganha os tópicos `app`, `build` e `ci` com o mesmo texto das skills, e a
  ferramenta `ci_setup` escreve o pipeline no projeto.

## 11b. Modo de teste ("Ver no celular")

Não é o app final: é um app de teste do motor ("Forja Teste", `com.forja.player.dev`, outro id para paisagem), igual para todos os jogos.

- **Primeiro clique:** abre o emulador Android (o primeiro AVD do Android Studio) enquanto gera o app de teste, instala e liga ao editor pela porta do tempo real (`adb reverse tcp:47800`).
- **Projeto:** o app baixa o projeto do editor para uma pasta própria (só o que mudou desde a última vez) e roda dali.
- **Ao vivo:** cena, script (com `on_reload`, mantendo o estado), imagem, modelo e som chegam sem gerar nem reiniciar.
- **Quando gera de novo:** só quando muda o código do motor (`forja_core`, `forja_runtime`, `forja_player`, `templates/android`, `Cargo.lock`). Testes e textos não contam. A impressão digital fica em `~/.forja/devplayer/`.
- **Quando instala de novo:** só quando o emulador não tem aquela versão.
- **Botões:** Reiniciar jogo = `forja device android --restart` (sem reinstalar). Parar = `--stop`, e `--stop --close-emulator` também fecha o emulador.
- **Console:** erros e `log()` do jogo voltam ao Console do editor marcados `[celular]`; sem editor, `forja live` imprime essas mensagens.

Medido em 17/12, num Mac de 18 núcleos com o emulador Medium_Phone_API_37.0:

| O quê | Tempo |
|---|---|
| Primeiro clique (liga o emulador e gera o app) | 76 s |
| Clique depois de o motor mudar (gera e instala) | 9 s a 87 s, conforme o quanto mudou |
| Clique sem mudança no motor | 0,3 a 0,5 s |
| Cena salva → aparece no emulador (mediana / pior) | 34 ms / 70 ms |
| Script salvo → recarregado | 86 ms / 92 ms |
| Imagem trocada → aparece | 90 ms / 92 ms |
| Reiniciar jogo | 0,5 s |

CPU do emulador: cerca de 1 núcleo (95% a 115%) com o jogo aberto, e de 3% a 13% com o jogo parado. Por isso o Parar oferece fechar o emulador.

## 11c. Gerar o app de novo, rápido

Código: `crates/forja_cli/src/quick.rs`. Uma marca em `.forja/android/forja-apk.json` (e `forja-aab.json`)
guarda o que entrou no último build, pela data e pelo tamanho de cada arquivo, como o cargo, sem ler o conteúdo:

| O que mudou desde o último build | O que o Forja faz |
|---|---|
| Nada (projeto, motor, ícone, `forja.json`, chave) | Devolve o APK ou o AAB que já existe, sem cargo nem Gradle (`"unchanged": true`) |
| Só arquivos do jogo (cena, script, imagem, modelo, som) | APK de teste: troca só esses arquivos dentro do APK (`aapt`), alinha (`zipalign -P 16`) e assina de novo com a chave de debug (`apksigner`, v2 + v3). Sem Gradle (`"quick"` no resultado) |
| O motor (`forja_core`, `forja_runtime`, `forja_player`, `Cargo.lock`) | cargo incremental e, no APK de teste, o `.so` novo trocado do mesmo jeito (sem comprimir, alinhado a 16 KB) |
| `forja.json`, ícone, tela de abertura, `templates/android`, `native/android` ou o código do Forja que gera o projeto Android | Gradle, com o daemon quente (fecha sozinho depois de 10 min parado) e o cache de configuração |

- **Recompilar o `forja` não pede o Gradle:** a marca usa o código que gera o Android (`native.rs`, `mobile.rs`), embutido no executável, e não a data do executável.
- **AAB da loja:** o "nada mudou" vale; qualquer mudança passa pelo Gradle, porque a assinatura da loja fica com ele.
- **Quando o caminho rápido não serve,** o registro diz o porquê (por exemplo, "montando com o Gradle: primeiro build deste projeto").

**Onde iam os 5 s (antes).** Cópia de `testes/basico`, sem mudança, Mac de 18 núcleos, 17/12:

| Etapa | Tempo |
|---|---|
| Conferir cenas e scripts | 3 a 6 ms |
| Conferir as ferramentas (`doctor`) | 120 a 170 ms |
| Copiar o modelo do Android e os arquivos do jogo | 20 a 30 ms |
| cargo ndk sem trabalho | 270 a 510 ms |
| Gradle com o daemon frio, sem cache de configuração | **8,1 s** (5,0 s nas medições anteriores) |
| Gradle com o daemon quente, sem cache de configuração | 1,1 s |
| Gradle com o daemon quente e o cache de configuração | 0,83 a 0,85 s |
| Gradle frio, com o cache de configuração | 5,9 s |

Quase todo o tempo era o Gradle subindo do zero. Quando o Gradle ainda é preciso, com o daemon quente, o build inteiro leva de 1,1 s a 1,8 s.

**Depois.** Mesma cópia, cada caso 3 vezes, medido de fora (o processo `forja build android` inteiro):

| Caso | 1ª | 2ª | 3ª |
|---|---|---|---|
| Sem mudança | 0,03 s | 0,03 s | 0,03 s |
| Script mudou | 0,62 s | 0,63 s | 0,61 s |
| Imagem mudou | 0,64 s | 0,59 s | 0,63 s |

No caminho rápido, quase todo o tempo é o `apksigner` (o Java sobe e lê os 80 MB do APK, ~0,45 s). Copiar, tirar e pôr o arquivo levam ~100 ms, e o `zipalign`, ~80 ms.
O APK resultante passa no `aapt dump badging`, no `apksigner verify` (v2 e v3) e no `zipalign -c -P 16 4`, e traz o arquivo novo (mesmo SHA-1 do projeto).

## 12. O que ainda não foi provado

- Música lida de dentro do APK (pelo `ndk`, sem a cópia do Modo de teste): sem prova no aparelho. O usuário
  respondeu "ainda não" para instalar o APK do jogo de teste no emulador. O Modo de teste baixa os arquivos do
  editor e não passa por esse caminho.

- Nenhum pipeline rodou num serviço de verdade: isso exige um repositório do jogo no GitHub ou no Codemagic
  e os segredos do dono. Os arquivos foram conferidos como YAML válido, e o `forja ci` tem teste.
- Build de celular não foi rodado depois destas mudanças (decisão do usuário: nada de celular por enquanto).
  A assinatura por variáveis tem teste próprio.
- Os ajustes nativos (§6 e §7) geram arquivos conferidos por `xmllint` e `plutil` nos testes, mas o app
  com eles ainda não abriu em emulador nem simulador.

## 11d. Luz assada (peça 30)
A luz assada não é feita no build: o build leva os arquivos que já estão em `luz/<cena>/`. Para assar sem o editor
(CI, script), compile o binário do runtime com a feature do assador e chame com a pasta do projeto e a cena:

    scripts/fila.sh cargo build --release -p forja_runtime --features bake --bin forja_assar
    target/release/forja_assar caminho/do/projeto nome_da_cena

Ele mostra o andamento, grava `luz/<cena>/*.luz` e `mapa.lightmap.json` e imprime o relatório (objetos, de fora com o
motivo, bytes, densidade). O `validate` avisa `lightmap_old` quando a cena mudou depois do último assado.
