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
   `forja_ref` is required: the tag of a Forja release (e.g. `v0.3.0`). The pipeline takes the engine ready from that
   release and never compiles it, so a branch doesn't work. An existing file is only replaced with `force`.
2. The answer lists the secrets. Explain where to register them, without ever receiving the values:
   - **GitHub:** Settings > Secrets and variables > Actions > New repository secret.
     `FORJA_ANDROID_KEYSTORE_BASE64` (the person creates it with `base64 -i upload.jks | pbcopy` and pastes
     it), `FORJA_ANDROID_KEY_ALIAS`, `FORJA_ANDROID_STORE_PASSWORD` and `FORJA_ANDROID_KEY_PASSWORD`.
   - **Codemagic:** Team settings > Code signing identities > Android keystores, with the reference
     `forja_upload`.
   - While the Forja repository is private: `FORJA_ENGINE_TOKEN`, a fine-grained GitHub token for that repository only,
     with Contents: read-only. On GitHub it is a secret; on Codemagic, a variable of the `forja` group.
3. Commit the pipeline file (with the person's OK).

## Run
- Bump the version in `forja.json` (skill forja-app), commit and create the matching tag: `v1.2.3`.
  The pipeline stops if the tag doesn't match `version`.
- Or run it by hand: GitHub > Actions > Forja - build app > Run workflow; on Codemagic, Start new build.
- Output: the `.aab` and `build.log` as build artifacts.
- The step "Forja engine" stops when the release has no ready engine or it doesn't match the game. The message says what to
  change. Never "fix" it by installing Rust in the pipeline.
- To use a newer engine, change `FORJA_REF` to the tag of a newer release.
- **Not proven yet in this Forja version:** the pipeline hasn't run on a real service yet. If it fails,
  read the step that stopped and `build.log`, and tell the person without promising it will work the first
  time.

## Rules
- The pipeline **only builds**. Don't add automatic upload to Play or TestFlight unless the person asks and
  approves (commented `publishing` block in codemagic.yaml).
- Never write a secret in the pipeline file, the repository or the chat.
- iPhone in CI doesn't exist yet (phase 2).
- Details: docs/BUILD_PIPELINE.md.
