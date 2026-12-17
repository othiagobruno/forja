# Guias para quem usa o Forja

Passo a passo das coisas que **só você** pode fazer (contas, chaves e painéis das lojas). O Forja
confere cada item na lista "Preparar o computador" e no painel Serviços e avisa o que falta.

| Guia | Para quê | Quando |
|---|---|---|
| [Ligar a depuração USB no Android](android-depuracao-usb.md) | "Ver no celular" e instalar pelo cabo | para depois |
| [Chave de envio do Android](android-chave-de-envio.md) | gerar o pacote (AAB) para a Google Play | já funciona; envio à Play fica para depois |
| [Conta da Apple e assinatura do iPhone](apple-conta-e-assinatura.md) | rodar num iPhone de verdade e mandar ao TestFlight | para depois |

> **Por enquanto (decisão de 16/12/2026), nada de celular de verdade.** Primeiro termina a
> plataforma: tudo roda no emulador Android, no simulador de iPhone e no `forja run`. Você não
> precisa de conta da Apple, TestFlight nem Google Play agora. Estes guias ficam prontos para a volta.
>
> **Novo (17/12/2026):** o Modo de teste, no painel Gerar app, abre o jogo no emulador Android e mostra
> cada mudança na hora. O emulador vem com o Android Studio; não precisa de celular de verdade.

Próximos (etapas 1 a 4 de `docs/SERVICOS_MOBILE.md`): Firebase, AdMob e consentimento, produtos de
compra nas lojas, chave de notificação da Apple (APNs), login com Google e Apple.

Regra de ouro: **senha, chave e arquivo de chave nunca ficam na pasta do jogo** (ela vai para o
GitHub). O Forja guarda as senhas nas **Chaves do macOS** e os caminhos dos arquivos só neste
computador (`~/.forja/signing/`). Os arquivos de chave ficam numa pasta fora do projeto, com cópia
de segurança.
