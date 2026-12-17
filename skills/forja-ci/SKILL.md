---
name: forja-ci
description: Monta o pipeline que gera o app de um jogo Forja no GitHub Actions ou no Codemagic - arquivo do pipeline, segredos, versao e tags. Use quando a pessoa quiser gerar o app na nuvem, automatizar o build ou montar CI/CD.
---

# Pipeline de build (GitHub Actions ou Codemagic)

## Requisitos
- O projeto do jogo e a **raiz do repositorio git** (o `forja.json` na raiz).
- Uma chave de envio da Play ja criada (skill forja-build).

## Montar
1. Ferramenta `ci_setup` do MCP (ou `forja ci github` / `forja ci codemagic`). Ela escreve
   `.github/workflows/forja.yml` ou `codemagic.yaml` e poe `.forja/` no `.gitignore`.
   Use `forja_ref` com uma tag do Forja (ex.: `v0.3.0`) para o build nao mudar sozinho; o padrao e `main`.
   Arquivo que ja existe so e trocado com `force`.
2. A resposta lista os segredos. Explique onde cadastrar, sem nunca receber os valores:
   - **GitHub:** Settings > Secrets and variables > Actions > New repository secret.
     `FORJA_ANDROID_KEYSTORE_BASE64` (a pessoa gera com `base64 -i upload.jks | pbcopy` e cola),
     `FORJA_ANDROID_KEY_ALIAS`, `FORJA_ANDROID_STORE_PASSWORD`, `FORJA_ANDROID_KEY_PASSWORD`.
   - **Codemagic:** Team settings > Code signing identities > Android keystores, referencia `forja_upload`.
   - Enquanto o repositorio do Forja for privado: `FORJA_ENGINE_TOKEN` (token de leitura dele), no GitHub
     como segredo e no Codemagic no grupo de variaveis `forja`.
3. Commit do arquivo do pipeline (com o aval da pessoa).

## Rodar
- Suba a versao no `forja.json` (skill forja-app), faca commit e crie a tag igual: `v1.2.3`.
  O pipeline para se a tag nao bater com a `version`.
- Ou rode a mao: GitHub > Actions > Forja - gerar app > Run workflow; no Codemagic, Start new build.
- Saida: o `.aab` e o `build.log` como artefatos do build. O primeiro build compila o motor (20 a 40 min);
  com o cache, uns 10 min.

## Regras
- O pipeline **so gera**. Nao adicione envio automatico a Play ou ao TestFlight sem a pessoa pedir e
  aprovar (bloco `publishing` comentado no codemagic.yaml).
- Nunca escreva segredo no arquivo do pipeline, no repositorio ou no chat.
- iPhone no CI ainda nao existe (fase 2).
- Detalhes: docs/PIPELINE_BUILD.md.
