---
name: forja-build
description: Gera o app de um jogo Forja - APK de teste ou AAB assinado para a Google Play - e resolve o que falta (ferramentas, chave de envio, versao). Use quando a pessoa pedir para gerar, exportar, compilar ou preparar o app para a loja.
---

# Gerar o app

## Antes
1. `validate`: cenas e scripts sem erro.
2. `project_info`: nome, `bundle_id`, `version` e icone certos (skill forja-app).
3. `doctor` com o alvo: o que falta no computador vem com o comando que resolve. Nao instale nada sem a
   pessoa aprovar.

## Alvos (`build` no MCP, ou `forja build <alvo>`)
- `android`: APK de teste, assinado com a chave de debug. Para instalar em emulador ou aparelho.
- `android_release`: AAB para a Google Play, assinado com a **chave de envio** do dono do jogo.
- `ios_simulator`: app para o simulador de iPhone. iPhone de verdade e TestFlight ainda nao existem.

O primeiro build compila o motor e leva alguns minutos; os proximos sao bem mais rapidos.

## Chave de envio (android_release)
- Fica **fora** do projeto (o Forja recusa dentro). Registre so o caminho:
  `forja signing --keystore ~/ChavesAndroid/jogo-upload.jks --alias upload`.
- A senha vai para o Chaves do macOS pela propria pessoa, no terminal:
  `security add-generic-password -s forja-android -a <bundle_id> -w` (o Mac pergunta a senha).
- **Nunca peca, repita ou grave senha no chat, em arquivo ou no forja.json.**
- Sem chave ainda: guie pelo `docs/guias/android-chave-de-envio.md` e lembre que perder a chave obriga a
  pedir troca a Google.
- No CI as mesmas informacoes chegam por segredos (skill forja-ci).

## Antes de enviar a loja
- Versao nova a cada envio (suba o Z). A loja recusa numero de build repetido.
- O Forja **nunca publica**. Entregue o caminho do `.aab` e diga: Play Console > Teste interno > Criar
  versao > enviar o arquivo. O primeiro envio de cada app e sempre a mao.

## Quando falha
O resultado traz `stage` e `issues` (com `fix`) ou `error` e `log`. Mostre o problema em linguagem
simples, aplique o conserto que nao precisa de aprovacao e repita. Para erro de compilacao, leia o fim
do `log`.
