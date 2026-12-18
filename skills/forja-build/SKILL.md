---
name: forja-build
description: Builds a Forja game's app (test APK or signed AAB for Google Play) and solves what is missing (tools, upload key, version). Use when the person asks to build, export, compile or prepare the app for the store.
---

# Build the app

## Before
1. `validate`: scenes and scripts without errors.
2. `project_info`: correct name, `bundle_id`, `version` and icon (skill forja-app).
3. `doctor` with the target: what is missing on the computer comes with the command that fixes it. Don't
   install anything without the person's approval.

## Targets (`build` in the MCP, or `forja build <target>`)
- `android`: test APK, signed with the debug key, to install on an emulator or a device.
- `android_release`: AAB for Google Play, signed with the game owner's **upload key**.
- `ios_simulator`: app for the iPhone simulator. Real iPhone and TestFlight don't exist yet.

**Not proven yet in this Forja version:** the generated app hasn't been checked on an emulator, simulator
or device since the latest changes. Don't promise it runs on the phone; say the file was built and that
the person needs to test it.

The first build compiles the engine and takes a few minutes; the next ones are much faster.

## Upload key (android_release)
- It stays **outside** the project (Forja refuses it inside). Register only the path:
  `forja signing --keystore ~/ChavesAndroid/jogo-upload.jks --alias upload`.
- The person puts the password in the macOS Keychain themselves, in Terminal:
  `security add-generic-password -s forja-android -a <bundle_id> -w` (the Mac asks for the password).
- **Never ask for, repeat or save a password in the chat, in a file or in forja.json.**
- No key yet: guide the person with `docs/guias/android-chave-de-envio.md` and remind them that if the key is
  lost, they must ask Google to replace it.
- In CI, the same information comes through secrets (skill forja-ci).

## Before uploading to the store
- New version for each upload (bump Z). The store refuses a repeated build number.
- Forja **never publishes**. Give the path of the `.aab` and say: Play Console > Internal testing > Create
  new release > upload the file. The first upload of each app is always done by hand.

## When it fails
The result has `stage` and `issues` (with `fix`) or `error` and `log`. Show the problem in plain language,
apply the fix that needs no approval and try again. For a compile error, read the end of the `log`.
