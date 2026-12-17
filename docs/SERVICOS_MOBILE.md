# Forja: serviços mobile (Firebase, anúncios, compras, push e login)

Versão 1.1, 16/12/2026 (sem aparelho real por enquanto, §6.1). Dona: Lara (Produto). Pedido do usuário em 16/12/2026.
Para aprovar: Rodrigo (CTO). Referência: os jogos da BrunoGames em `/Users/thiago/Desktop/jogos`
(Shelf Pop, Potion Pop, Tesouros do Mar e TCR usam todos estes serviços no Unity).

## 1. O que o usuário pediu

| # | Serviço | Para quê |
|---|---|---|
| 1 | Firebase Analytics | saber o que os jogadores fazem (fases, compras, anúncios) |
| 2 | Firebase Crashlytics | saber quando e onde o jogo trava no celular |
| 3 | Firebase Remote Config | mudar valores do jogo sem publicar versão nova |
| 4 | Notificações push | configurar e mandar notificações (locais e pelo Firebase) |
| 5 | AdMob | anúncios: banner, tela cheia (intersticial) e premiado (rewarded) |
| 6 | Compras no app | moedas, remover anúncios, pacotes (App Store e Google Play) |
| 7 | Login com Google | conta do jogador no Android e no iPhone |
| 8 | Login com Apple | conta do jogador no iPhone (obrigatório pela Apple quando há login com Google) |

**Meta:** a IA (pelo MCP) e quem não programa (pelo editor) ligam tudo isso num jogo Forja com
poucos passos. O jogo funciona igual sem os serviços: sem configuração, cada serviço vira
"modo teste" e nada quebra.

## 2. O que existe hoje e o que falta antes

| Peça | Hoje | Precisa |
|---|---|---|
| iPhone | `.app` montado à mão, **só simulador**, sem projeto Xcode, assinatura falsa | projeto Xcode gerado pelo Forja, aparelho real, assinatura com o time da Apple, envio ao TestFlight |
| Android | APK de teste assinado com chave de debug | AAB assinado com a chave de envio do usuário, pronto para a Play |
| Ponte nativa | nenhuma: o jogo (Rust) não fala com Java nem com Swift | ponte Rust ↔ Java (JNI) e Rust ↔ Swift, com mensagens nos dois sentidos |
| Scripts | sem eventos de serviço | funções Rhai e eventos (`on_purchase`, `on_ad`…) |
| Teste automático | `run` com bot | os serviços **simulados** no `run`: o bot compra, vê anúncio e recebe valor remoto, sempre igual |

Por isso a **Etapa 0 (base nativa)** vem antes de qualquer serviço.

## 3. Decisões de produto (propostas)

1. **Um bloco `services` no `forja.json`**, editado pelo editor (painel Serviços) ou pela IA (MCP).
   Ids públicos ficam ali (ids de anúncio, ids de produto, ids do OAuth). Segredos **não** ficam
   no projeto: chave de assinatura do Android e chave de API da Apple ficam no Vault do usuário ou
   fora da pasta, e o Forja só guarda o caminho.
2. **Arquivos do Firebase** (`google-services.json` e `GoogleService-Info.plist`) ficam em
   `config/` no projeto. O build copia cada um para o lugar certo.
3. **Modo teste por padrão.** Sem configuração: anúncios usam os ids de teste do Google; compras
   usam uma loja falsa; Analytics e Crashlytics só escrevem no Console do editor; Remote Config
   devolve os valores padrão; login devolve um jogador de teste. No `run`, tudo é simulado e
   determinístico (mesma semente, mesmo resultado).
4. **Consentimento embutido, não opcional.** O Forja já mostra o formulário de privacidade do
   Google (UMP) antes do primeiro anúncio e o pedido de rastreamento da Apple (ATT) no iPhone.
   Lição do Shelf Pop: sem o UMP publicado, a Europa cai em "anúncios limitados" e o eCPM cai 2,4×.
5. **Login pelo Firebase Auth via REST**, com a janela nativa do Google ou da Apple (o mesmo
   desenho que funciona no Shelf Pop e no TCR). Assim não há SDK de Auth no app.
6. **SDK nativo oficial** para Analytics, Crashlytics, Remote Config, Messaging, AdMob, StoreKit 2 e
   Google Play Billing. No iPhone, pelo Swift Package Manager (no TCR, o CocoaPods duplicava
   dependências do Google).
7. **Validação de compra:** na v1, no aparelho (StoreKit 2 verifica a assinatura; Play Billing
   reconhece a compra). Validação em servidor fica para a fase 2 (ver risco R3).
8. **Nada é publicado nem pago pelo Forja.** Criar produto na loja, subir versão e mandar push em
   massa são ações do usuário, com confirmação.

### 3.1 Decisões do CTO (Rodrigo, 16/12/2026)
Aprovadas as 8 decisões acima, com estes ajustes técnicos:
- **Ponte única por mensagens**: um só canal Rust ↔ nativo (`native_call(servico, json)` e eventos
  JSON de volta para o script), não uma função JNI/Swift por recurso. Android pela crate `jni`
  (aprovada); iPhone por funções `@_cdecl` em Swift chamadas por `extern "C"` no Rust.
- **Só entra o que está ligado**: dependências do Gradle e pacotes SPM são incluídos pelo build só
  para os serviços marcados em `services` (controle do tamanho, risco R2).
- **Projeto Xcode gerado pelo próprio Forja** a partir de `templates/ios`, sem instalar ferramenta
  global (nada de XcodeGen/CocoaPods sem aprovação do usuário).
- **Tempo real também no aparelho**: o build de aparelho da Etapa 0 já inclui o modo dev do player
  (`docs/TEMPO_REAL.md` §3), para "Ver no celular" funcionar num iPhone e num Android reais.
- **Ordem**: a Etapa 0 começa já com o Mateus, em paralelo ao editor. As etapas 1 a 4 começam depois
  da Etapa 0 e depois do hub de tempo real do Caio. Brasa 2.0 e tempo real continuam prioridade da
  Fernanda, do Caio, do André e do Dev Senior.
- Donos da §6 confirmados.

## 4. API para scripts (Rhai) — proposta para o Caio

Funções e eventos novos. Todas funcionam no modo teste e no `run`.

| Função | O que faz |
|---|---|
| `track(nome, #{...})` | evento de Analytics; nomes em `snake_case`, até 40 letras |
| `crash_log(texto)`, `crash_key(chave, valor)` | contexto que vai junto no próximo travamento |
| `remote(chave, padrao)` | valor do Remote Config (número, texto ou sim/não); padrão sem internet |
| `ad_ready(tipo)`, `show_ad(tipo)` | tipo = `"banner"`, `"interstitial"`, `"rewarded"`; resultado chega em `on_ad` |
| `hide_banner()` | esconde o banner |
| `products()` | lista `#{id, title, price}` com o preço já no formato da loja ("R$ 4,90") |
| `buy(id)`, `restore_purchases()` | resultado chega em `on_purchase` |
| `owns(id)` | compra permanente já feita (ex.: remover anúncios) |
| `login(provedor)`, `logout()`, `player()` | provedor = `"google"` ou `"apple"`; `player()` devolve `#{id, name}` ou `()` |
| `notify(titulo, texto, segundos)` | notificação local agendada (ex.: "Suas vidas voltaram") |
| `cancel_notifications()` | cancela as locais |
| `ask_push()` | pede permissão de notificação no momento certo do jogo |

| Evento | Quando |
|---|---|
| `on_ad(tipo, resultado)` | resultado = `"rewarded"` (ganhou o prêmio), `"closed"`, `"failed"` |
| `on_purchase(id, resultado)` | `"ok"`, `"cancelled"`, `"failed"`, `"restored"` |
| `on_login(jogador)` | `()` quando falhou ou saiu |
| `on_push(dados)` | o jogador abriu o jogo por uma notificação |

No `run`: `bot_ad(resultado)` e `bot_purchase(resultado)` escolhem o que a loja e o anúncio
simulados respondem; `remote_set(chave, valor)` testa variantes do Remote Config.

## 5. Bloco `services` no `forja.json` (exemplo)

```json
"services": {
  "firebase": { "android": "config/google-services.json", "ios": "config/GoogleService-Info.plist",
                "analytics": true, "crashlytics": true, "messaging": true },
  "remote_defaults": { "lives_max": 5, "ad_every_levels": 3 },
  "admob": { "android_app_id": "ca-app-pub-…~…", "ios_app_id": "ca-app-pub-…~…",
             "units": { "banner": {"android": "…", "ios": "…"},
                        "interstitial": {"android": "…", "ios": "…"},
                        "rewarded": {"android": "…", "ios": "…"} } },
  "store": { "products": [ {"id": "coins_100", "kind": "consumable"},
                           {"id": "no_ads", "kind": "permanent"} ] },
  "login": { "google_web_client_id": "….apps.googleusercontent.com",
             "google_ios_client_id": "…", "apple": true },
  "push": { "local": true, "remote": true }
}
```

Validação (`forja_core::validate`) com texto humano no editor (§14 de `TEXTOS.md`), por exemplo:
id de anúncio de produção em build de teste, produto usado em script e não listado, login com
Google sem login com Apple no iPhone, Firebase ligado sem o arquivo de configuração.

## 6. Etapas, donos e critério de pronto

```mermaid
flowchart LR
  E0[Etapa 0<br/>Base nativa] --> E1[Etapa 1<br/>Medir: Analytics + Crashlytics + consentimento]
  E1 --> E2[Etapa 2<br/>Receita: AdMob + compras]
  E1 --> E3[Etapa 3<br/>Operar: Remote Config + push]
  E2 & E3 --> E4[Etapa 4<br/>Contas: Google + Apple]
```

Donos sugeridos (Rodrigo confirma): **Mateus** = base nativa e SDKs Android/iOS; **Caio** = API
Rhai, MCP, `forja.json`, validação e simulação no `run`; **André** = pausar e retomar o jogo e o
som em volta de anúncio e notificação; **Fernanda** = painel Serviços no editor; **Dev Senior** =
jogo de demonstração usando tudo; **Thaís** = testes em sandbox; **Lara** = textos, guias do usuário
e critérios.

### 6.1 Por enquanto: só emulador, simulador e `forja run` (decisão do usuário, 16/12/2026)

> **Atualização do usuário:** primeiro terminar a plataforma. Nem emulador nem simulador agora; a
> coluna "Prova agora" abaixo vale quando o usuário pedir o celular. Até lá, só a simulação no `run`.
>
> **Exceção (usuário, 17/12/2026):** o **Modo de teste** no emulador Android, no painel Gerar app, está liberado
> (dono: Mateus; `UX_FLUXOS.md` §16). Só para esse recurso. Simulador de iPhone e aparelho real continuam parados. Os serviços
> (Firebase, anúncios, compras) continuam sem prova no emulador até o usuário pedir.

Nada de iPhone físico, TestFlight, Google Play ou conta da Apple até a plataforma estar pronta, e
serviços vêm depois de tempo real, visual 2.0 e recursos de jogo. Cada etapa abaixo tem agora duas
provas: **agora** (emulador Android, simulador de iPhone e bot do `run`) e **depois** (aparelho
real e lojas). O AAB assinado que já existe fica como está.

| Etapa | Prova agora | Fica para depois |
|---|---|---|
| 0. Base nativa | projeto Xcode gerado roda no **simulador**; ponte Rust → nativo → evento no script nos dois | assinar com o time da Apple, `.ipa`, TestFlight, Play |
| 1. Medir | Analytics no DebugView e travamento no Crashlytics a partir do emulador e do simulador | ATT e UMP vistos num aparelho real |
| 2. Receita | anúncios com ids de teste nos dois; compra no simulador com arquivo de teste do StoreKit; no Android, compra simulada no `run` | compra real no sandbox da Apple e com testador da Play (a Play exige o app na loja) |
| 3. Operar | Remote Config; notificação local nos dois; push do Firebase no emulador; no simulador, push de teste (`xcrun simctl push`) | push pela APNs (precisa de conta da Apple) |
| 4. Contas | login com o Google no emulador e no simulador | login com a Apple (precisa de conta da Apple) |

O projeto Firebase é uma conta Google gratuita, não da Apple nem da Play. Mesmo assim, criar ou não
o projeto agora é decisão do usuário (§7).

### Etapa 0. Base nativa (pré-requisito)
- `forja build ios` gera um projeto Xcode (modelo em `templates/ios`), compila para **aparelho**,
  assina com o time da Apple do usuário e exporta o `.ipa` para o TestFlight. O simulador continua.
- `forja build android --release` gera **AAB** assinado com a chave de envio do usuário.
- Ponte: Rust chama Java/Swift e recebe respostas como eventos do script.
- `forja doctor` confere Xcode, conta da Apple, perfil de assinatura e chave do Android.

**Pronto agora quando:** a Ilha das Moedas roda no simulador de iPhone a partir do projeto Xcode
gerado e no emulador Android, e uma chamada de teste Rust → nativo → evento no script aparece no
Console nos dois. **Depois:** iPhone real pelo TestFlight e Android real pela faixa de teste interno
da Play.

### Etapa 1. Medir (Analytics + Crashlytics + consentimento)
**Pronto quando:**
- [ ] `track("level_end", #{level: 3, win: true})` aparece no DebugView do Firebase nos dois sistemas.
- [ ] Eventos automáticos: `level_start`, `level_end`, `ad_impression` (com receita, `ad_paid`) e `purchase`.
- [ ] Um travamento forçado no build de teste aparece no Crashlytics com sistema, versão e `crash_key`.
- [ ] UMP aparece para um aparelho na Europa; ATT aparece no iPhone antes do primeiro anúncio; sem
      consentimento, o Analytics fica só com sinais permitidos.
- [ ] Sem configuração, nada quebra e os eventos aparecem no Console do editor.

### Etapa 2. Receita (AdMob + compras)
**Pronto quando:**
- [ ] Banner, intersticial e premiado aparecem com ids de teste nos dois sistemas; o premiado só dá
      o prêmio com `on_ad("rewarded", "rewarded")`.
- [ ] O jogo pausa (som e física) enquanto o anúncio está na tela e volta igual depois.
- [ ] Anúncio é carregado antes e recarregado depois de cada exibição (como no Shelf Pop).
- [ ] Compra de consumível e de permanente funciona no sandbox da Apple e com testador da Play;
      "Restaurar compras" devolve a permanente num aparelho novo.
- [ ] `owns("no_ads")` desliga banner e intersticial sem precisar de script extra.
- [ ] O bot do `run` compra e vê anúncio simulados, e `expect` confere o saldo.

### Etapa 3. Operar (Remote Config + push)
**Pronto quando:**
- [ ] Mudar `ad_every_levels` no console do Firebase muda o jogo na próxima abertura, sem versão nova.
- [ ] Notificação local agendada chega com o app fechado nos dois sistemas.
- [ ] Mensagem de teste enviada pelo console do Firebase chega no aparelho (APNs ligado no iPhone);
      tocar nela abre o jogo e dispara `on_push`.
- [ ] O pedido de permissão só aparece quando o script chama `ask_push()`, nunca na abertura.

### Etapa 4. Contas (Google + Apple)
**Pronto quando:**
- [ ] "Continuar com o Google" funciona no Android e no iPhone; "Continuar com a Apple" no iPhone.
- [ ] O jogador vira usuário do Firebase Auth e `player()` devolve o mesmo id nos dois aparelhos.
- [ ] Sair e entrar de novo mantém a conta. Cancelar a janela devolve `on_login(())` sem erro.
- [ ] Opção "Apagar conta" disponível (exigência da Apple para apps com login).

**Fase 2 (depois destas etapas):** salvar progresso na nuvem (Firestore), ranking, validação de
compra em servidor, assinaturas, mediação de anúncios, teste A/B do Remote Config, login por e-mail.

## 7. O que só o usuário pode fazer (o Forja guia, mas não faz sozinho)

| Item | Onde | Quando |
|---|---|---|
| Criar ou escolher o projeto Firebase e registrar os apps Android e iOS | console do Firebase | Etapa 1 |
| Baixar `google-services.json` e `GoogleService-Info.plist` | console do Firebase | Etapa 1 |
| Publicar a mensagem de consentimento GDPR (UMP) | AdMob › Privacidade e mensagens | Etapa 2 |
| Criar o app no AdMob e os blocos de anúncio | AdMob | Etapa 2 |
| Criar os produtos de compra | App Store Connect e Play Console | Etapa 2 |
| Testadores de compra (sandbox Apple, testadores de licença Play) | App Store Connect e Play Console | Etapa 2 |
| Chave APNs (.p8) enviada ao Firebase | Apple Developer + Firebase | Etapa 3 |
| Ativar login Google e Apple; SHA-1 do Android; Sign in with Apple no id do app | Firebase, Google Cloud, Apple Developer | Etapa 4 |
| Chave de assinatura do Android e time da Apple | máquina do usuário / Vault | Etapa 0 |

Cada item vira um guia passo a passo em `docs/guias/` (Lara), no formato do
`Firebase-Setup.md` do Shelf Pop, e uma linha na checagem do painel Serviços.

## 8. Riscos

- **R1. iPhone real é a maior obra.** Sem projeto Xcode, nenhum SDK da Apple ou do Google entra. A
  Etapa 0 pode levar mais do que todas as outras juntas. Mitigação: começar por ela já, com o Mateus.
- **R2. Tamanho do app.** O Firebase e o AdMob somam dezenas de MB, e o app de iPhone já tem 77 MB.
  Medir a cada etapa; ligar só os serviços marcados no `services`.
- **R3. Compra sem servidor pode ser fraudada.** É aceitável para jogos casuais na v1 (é o que os
  jogos da BrunoGames fazem hoje). Validação em servidor fica para a fase 2.
- **R4. Regras das lojas.** Login com Google no iPhone exige login com Apple; app com login exige
  apagar conta; anúncio no iPhone exige ATT; Europa exige UMP. Tudo isso está nos critérios acima.
- **R5. Custo.** Firebase (plano gratuito), Crashlytics e AdMob não cobram. A conta de
  desenvolvedor da Apple (paga) o usuário já tem. Nenhuma etapa gasta dinheiro sem aprovação.
