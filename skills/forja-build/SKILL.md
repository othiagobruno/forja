---
name: forja-build
description: Builds a Forja game's app (test APK, signed AAB for Google Play, Mac app, Windows, Linux or Web) and solves what is missing (tools, upload key, version). Use when the person asks to build, export, compile or prepare the app for the store or for computers.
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
- `ios_simulator`: app for the iPhone simulator.
- `ios_release`: `.ipa` for the App Store (`.forja/ios/Game.ipa`), signed with the owner's distribution
  certificate and App Store profile. If they are missing, the result lists them with the fix: the `store` plan for
  `apple` makes them, only after the person approves. Sending the `.ipa` is the plan's `build:upload_ipa` action,
  also only with approval. It never goes to a device.
- `mac`: Mac app (`.forja/mac/<Name>.app`) with the game inside, the icon and the name. Needs only what comes
  with the Mac. It is signed only for this Mac: giving it to other people needs a Developer ID signature and
  Apple notarization (Apple account), which Forja does not do.
- `windows`, `linux`: folder with the program and the game files, plus a `.zip` or `.tar.gz` to send.
- `web`: page with the game in WebAssembly (`.forja/web`), to put on any web server.
- `windows`, `linux` and `web` need tools that are not on the computer yet: run `doctor` with the target and
  show the list. **Installing them needs the person's approval.**

**Not proven yet in this Forja version:** the generated app hasn't been checked on an emulator, simulator
or device since the latest changes. Don't promise it runs on the phone; say the file was built and that
the person needs to test it.

The first build compiles the engine and takes a few minutes; the next ones are much faster.

## Upload key (android_release)
- It stays **outside** the project (Forja refuses it inside). Register only the path:
  `forja signing --keystore ~/AndroidKeys/game-upload.jks --alias upload`.
- The person puts the password in the macOS Keychain themselves, in Terminal:
  `security add-generic-password -s forja-android -a <bundle_id> -w` (the Mac asks for the password).
- **Never ask for, repeat or save a password in the chat, in a file or in forja.json.**
- No key yet: guide the person with `docs/guides/android-upload-key.md` and remind them that if the key is
  lost, they must ask Google to replace it.
- In CI, the same information comes through secrets (skill forja-ci).

## Before uploading to the store
- New version for each upload (bump Z). The store refuses a repeated build number.
- Forja **never publishes**. Give the path of the `.aab` and say: Play Console > Internal testing > Create
  new release > upload the file. The first upload of each app is always done by hand.

## When it fails
The result has `stage` and `issues` (with `fix`) or `error` and `log`. Show the problem in plain language,
apply the fix that needs no approval and try again. For a compile error, read the end of the `log`.
