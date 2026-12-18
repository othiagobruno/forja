---
name: forja-ci
description: Sets up the pipeline that builds a Forja game's app on GitHub Actions or Codemagic (pipeline file, secrets, version and tags). Use when the person wants to build the app in the cloud, automate the build or set up CI/CD.
---

# Build pipeline (GitHub Actions or Codemagic)

## Requirements
- The game project is the **root of the git repository** (`forja.json` at the root).
- A Play upload key already created (skill forja-build).

## Set up
1. MCP tool `ci_setup` (or `forja ci github` / `forja ci codemagic`). It writes
   `.github/workflows/forja.yml` or `codemagic.yaml` and adds `.forja/` to `.gitignore`.
   Use `forja_ref` with a Forja tag (e.g. `v0.3.0`) so the build doesn't change by itself; the default is
   `main`. An existing file is only replaced with `force`.
2. The answer lists the secrets. Explain where to register them, without ever receiving the values:
   - **GitHub:** Settings > Secrets and variables > Actions > New repository secret.
     `FORJA_ANDROID_KEYSTORE_BASE64` (the person creates it with `base64 -i upload.jks | pbcopy` and pastes
     it), `FORJA_ANDROID_KEY_ALIAS`, `FORJA_ANDROID_STORE_PASSWORD` and `FORJA_ANDROID_KEY_PASSWORD`.
   - **Codemagic:** Team settings > Code signing identities > Android keystores, with the reference
     `forja_upload`.
   - While the Forja repository is private: `FORJA_ENGINE_TOKEN` (a read token for it), on GitHub as a
     secret and on Codemagic in the `forja` variable group.
3. Commit the pipeline file (with the person's OK).

## Run
- Bump the version in `forja.json` (skill forja-app), commit and create the matching tag: `v1.2.3`.
  The pipeline stops if the tag doesn't match `version`.
- Or run it by hand: GitHub > Actions > Forja - build app > Run workflow; on Codemagic, Start new build.
- Output: the `.aab` and `build.log` as build artifacts. The first build compiles the engine (20 to 40 min);
  with the cache, it takes about 10 min.
- **Not proven yet in this Forja version:** the pipeline hasn't run on a real service yet. If it fails,
  read the step that stopped and `build.log`, and tell the person without promising it will work the first
  time.

## Rules
- The pipeline **only builds**. Don't add automatic upload to Play or TestFlight unless the person asks and
  approves (commented `publishing` block in codemagic.yaml).
- Never write a secret in the pipeline file, the repository or the chat.
- iPhone in CI doesn't exist yet (phase 2).
- Details: docs/PIPELINE_BUILD.md.
