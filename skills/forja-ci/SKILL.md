---
name: forja-ci
description: Monta o pipeline que gera o app de um jogo Forja no GitHub Actions ou no Codemagic (arquivo do pipeline, segredos, versão e tags). Use quando a pessoa quiser gerar o app na nuvem, automatizar o build ou montar CI/CD.
---

# Pipeline de build (GitHub Actions ou Codemagic)

## Requisitos
- O projeto do jogo é a **raiz do repositório git** (o `forja.json` na raiz).
- Uma chave de envio da Play já criada (skill forja-build).

## Montar
1. Ferramenta `ci_setup` do MCP (ou `forja ci github` / `forja ci codemagic`). Ela escreve
   `.github/workflows/forja.yml` ou `codemagic.yaml` e põe `.forja/` no `.gitignore`.
   Use `forja_ref` com uma tag do Forja (ex.: `v0.3.0`) para o build não mudar sozinho; o padrão é `main`.
   Um arquivo que já existe só é trocado com `force`.
2. A resposta lista os segredos. Explique onde cadastrar, sem nunca receber os valores:
   - **GitHub:** Settings > Secrets and variables > Actions > New repository secret.
     `FORJA_ANDROID_KEYSTORE_BASE64` (a pessoa gera com `base64 -i upload.jks | pbcopy` e cola),
     `FORJA_ANDROID_KEY_ALIAS`, `FORJA_ANDROID_STORE_PASSWORD` e `FORJA_ANDROID_KEY_PASSWORD`.
   - **Codemagic:** Team settings > Code signing identities > Android keystores, com a referência
     `forja_upload`.
   - Enquanto o repositório do Forja for privado: `FORJA_ENGINE_TOKEN` (token de leitura dele), no GitHub
     como segredo e no Codemagic no grupo de variáveis `forja`.
3. Commit do arquivo do pipeline (com o aval da pessoa).

## Rodar
- Suba a versão no `forja.json` (skill forja-app), faça commit e crie a tag igual: `v1.2.3`.
  O pipeline para se a tag não bater com a `version`.
- Ou rode à mão: GitHub > Actions > Forja - gerar app > Run workflow; no Codemagic, Start new build.
- Saída: o `.aab` e o `build.log` como artefatos do build. O primeiro build compila o motor (20 a 40 min);
  com o cache, leva uns 10 min.
- **Ainda não provado nesta versão do Forja:** o pipeline ainda não rodou num serviço de verdade. Se
  falhar, leia o passo que parou e o `build.log`, e avise a pessoa sem prometer que vai funcionar de
  primeira.

## Regras
- O pipeline **só gera**. Não adicione envio automático à Play ou ao TestFlight sem a pessoa pedir e
  aprovar (bloco `publishing` comentado no codemagic.yaml).
- Nunca escreva segredo no arquivo do pipeline, no repositório ou no chat.
- iPhone no CI ainda não existe (fase 2).
- Detalhes: docs/PIPELINE_BUILD.md.
