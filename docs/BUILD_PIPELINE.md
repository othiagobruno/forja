# App build pipeline

16/12/2026. Owner: Mateus (platforms and builds). User request: people who make games with Forja need to
build the app outside their own computer (GitHub Actions or Codemagic), with version, name, icons and launch
screen set in one single way, and with all of it in ready-made skills for the AI to use through MCP.

## 1. Summary

| Part | How it works | Status |
|---|---|---|
| App settings | everything in the game's `forja.json`: name, id, version, icon, orientation, start scene | ready |
| Version and build number | `version` "1.2.3" makes build number 1002003 on its own | ready |
| Icons | one square 1024 PNG makes all the sizes | ready |
| Launch screen (splash) | `splash` field with color and image | ready in code (§6) |
| Native settings | name per language, `android` and `ios` blocks, `native/` folder | ready in code (§7) |
| Android signing | upload key outside the project; on CI, through secrets | ready |
| Pipeline | `forja ci github` or `forja ci codemagic` writes the file into the project | ready, not yet run on a service |
| Skills for the AI | `skills/` in the repository and the `app`, `build` and `ci` topics in the MCP manual | ready |
| iPhone (.ipa and TestFlight) | `forja build ios_release`: signed `.ipa` for the App Store, sent by the `store` plan after approval (§14.3) | ready, not yet sent to Apple (no real device) |
| Phone services (ads, purchases, login, Firebase) | the `services` block brings only what the game turned on into each app (§7.7) | both apps build; not seen on a phone yet |
| Upload to the stores | always a person; automatic only in phase 2, with approval | rule |
| Mac app (`.app`) | `forja build mac`: the game, icon and name, signed only for this Mac (§13) | ready |
| Windows, Linux, Web | `forja build windows|linux|web`: code ready behind cfg; the user said "not now" to the tools (§13.4) | on hold |

## 2. Who does what

- **Game owner:** creates the accounts (Play Console, GitHub or Codemagic), keeps the upload key, adds the
  secrets to the service and decides when to send to the store.
- **AI (through MCP):** adjusts `forja.json`, checks the project, raises the version, makes the pipeline file and
  explains the secrets step by step. Never asks for a password in the chat and never publishes.
- **Forja:** checks everything before compiling, makes the icons and numbers, signs with the given key and delivers
  the `.aab` (Play) or the `.apk` (test).

## 3. `forja.json` controls the app

```json
{
  "name": "My Game",
  "bundle_id": "com.studio.mygame",
  "version": "1.2.3",
  "start_scene": "main",
  "orientation": "portrait",
  "icon": "images/icon.png"
}
```

| Field | Becomes | Rules (Forja checks before compiling) |
|---|---|---|
| `name` | name under the icon (Android `android:label`, iPhone `CFBundleDisplayName`) | up to 50 letters (the Play title takes 30); the phone cuts it after ~12 on the home screen |
| `bundle_id` | package id in the stores | 2 or more parts, lowercase, no Java reserved word; **does not change after the 1st upload** |
| `version` | version the person sees (`versionName`, `CFBundleShortVersionString`) | X.Y.Z, each part from 0 to 999 (X up to 2099); 1.0 counts as 1.0.0 |
| `icon` | icon in all sizes | square PNG inside the project, ideally 1024x1024, no transparency |
| `orientation` | `portrait` or `landscape` | |
| `start_scene` | first scene | must exist in `scenes/` |

To change it: in the editor (Project settings), on the command line (`forja project --set '{"version":"1.2.4"}'`)
or through the AI (`project_update` tool). An invalid field is not saved and comes with the fix.

## 4. Version and build number

- The version follows X.Y.Z: **Z** for a fix, **Y** for something new, **X** for a big change.
- The build number comes from the version: `X*1.000.000 + Y*1.000 + Z`. Example: 1.2.3 becomes 1002003. It goes to
  `versionCode` (Android) and `CFBundleVersion` (iPhone). This way it always grows when the version grows, and the
  same code always makes the same number, on the computer or on CI.
- **Every upload to the store is a new version.** Play and the App Store reject a repeated build number. Before
  uploading, raise at least Z.
- In git, the version becomes a `v1.2.3` tag. Creating the tag starts the pipeline. The pipeline checks that the tag
  matches the `version` in `forja.json` and stops if it doesn't.

## 5. Icons

- One square 1024x1024 PNG, no transparency (the App Store rejects an alpha channel), with the main art in the
  center: Android cuts the icon into a circle and shows only the middle ~66%.
- Forja makes the sizes: Android 48, 72, 96, 144 and 192 px (mdpi to xxxhdpi); iPhone 120 and 180 px and iPad
  152 px. The 1024 App Store version comes in phase 2, along with the Xcode project.
- Without `icon`, the game ships with the Forja anvil (`assets/icon-mobile.png`).
- The Android adaptive icon (separate front and background) is left for phase 2.

## 6. Launch screen (splash)

What shows between tapping the icon and the start of the first scene. Without it the screen is black meanwhile: 1 to 2 s
in a small game, many more in a big one on a slow phone, and people think that the game broke.

```json
"splash": { "color": "#101113", "image": "images/logo.png" }
```

- **`color`** (required): background of the whole screen, `#rrggbb`.
- **`image`** (optional): logo in the center, PNG with transparency inside the project, ideally 512x512. Without an
  image, it uses the icon.
- **Android:** the color and the logo become the background of the game window (all versions) and, from Android 12
  on, the system's own launch screen (`windowSplashScreenBackground` and center icon).
- **iPhone:** the logo goes in the Info.plist `UILaunchScreen`. The background color on iPhone needs the asset
  catalog of the Xcode project and comes in phase 2.
- It stays until the first scene starts: the phone shows it until the game's first frame, and from there the game draws the
  same color and logo (the image with its longest side at 288, like Android's) while the scene loads and its shaders are made
  (`opening.rs`). A change of scene that takes more than half a second shows it too. An animated opening, or one with the
  studio logo, is a scene of the game itself (`start_scene`), made with scripts (`load_scene` to move on).

## 7. Native settings (for big apps)

Three layers, from the safest to the most open. The AI and the editor use only the first two.

### 7.1 Name per language
```json
"names": { "en": "My Game", "es": "Mi Juego", "pt-BR": "Meu Jogo" }
```
The phone shows the name in its own language; without that language, `name` is used. Android: `values-<idioma>/strings.xml`.
iPhone: `<idioma>.lproj/InfoPlist.strings` and `CFBundleLocalizations`.

### 7.2 `android` block
```json
"android": {
  "min_sdk": 26, "target_sdk": 36,
  "abis": ["arm64_v8a", "armeabi_v7a", "x86_64"],
  "permissions": ["VIBRATE", "POST_NOTIFICATIONS", "com.google.android.gms.permission.AD_ID"],
  "features": [{ "name": "android.hardware.camera", "required": false }],
  "meta_data": { "com.google.android.gms.ads.APPLICATION_ID": "ca-app-pub-...~..." },
  "deep_links": [{ "scheme": "https", "host": "mygame.com", "path_prefix": "/invite", "auto_verify": true }],
  "dependencies": ["com.google.android.play:review:2.0.2"],
  "keep_screen_on": true, "allow_backup": false, "large_heap": false
}
```
**One screen, and no silent closing.** The game's screen is `singleTask`: opening the game again brings back the one that is open
(before, a second screen in the same process stayed black, because the engine starts once). When the engine falls (a Rust panic),
the app closes as a crash of Android with the reason in its abort message, and in the log of Crashlytics when the game has it
(`android::watched`, forja_player). Android only closed the screen before, and no report ever got to Google Play or Crashlytics.
**An error of the graphics card does not close a published game** (`card_errors.rs`, forja_runtime): what the card refused is missing from
the picture, and the reason goes to the log of Crashlytics (`the graphics card refused to draw: ...`). It ends only after 30 errors in a row,
or when the card is lost (`the graphics card stopped: ...`), because the models and the textures are only in it. That is a crash with the
reason, the place in the code, the answer of the driver (a `VkResult`) and the name of the card. The
engine draws only with Vulkan on Android: `"features": [{ "name": "android.hardware.vulkan.level", "required": true }]` keeps Google
Play from offering the game to a phone without it, where it can't open.

| Field | Default | What for | Rule |
|---|---|---|---|
| `min_sdk` | 26 (Android 8) | oldest phone accepted | 26 up to `target_sdk` |
| `target_sdk` | 36 | target API (Play requires a recent one) | 34 to 36 |
| `abis` | `arm64_v8a` | processors: `armeabi_v7a` (old 32-bit ones), `x86_64` (emulators, Chromebook) | each one makes the app and the build bigger; the Rust target must be installed (the build tells you the command) |
| `permissions` | none | short name (`VIBRATE`) or full name | repeats are kept once; the build result lists them all, because Play asks why for the sensitive ones. `INTERNET` is added on its own when a script uses `http_get`, `http_post` or `ws_connect`; `VIBRATE`, with `vibrate`; `WRITE_EXTERNAL_STORAGE` only up to Android 9 (`maxSdkVersion` 28), with `save_image`. With `share`, the manifest gets the `FileProvider` that hands the image to another app |
| `features` | none | hardware used; `required: false` lets it install without it | Android name |
| `meta_data` | none | SDK keys in `application` | name with dots |
| `deep_links` | none | links that open the game | `auto_verify` only with `https` and `host` (the site needs `assetlinks.json`) |
| `dependencies` | none | Gradle libraries | `group:name:version` |
| `keep_screen_on` | true | the screen doesn't turn off during the game | |
| `allow_backup` | false | data backup to Google Drive | |
| `large_heap` | false | more memory for big games | |
| `asset_packs` | none | extra packs of files in the Play AAB: `[{"name": "fase2", "folders": ["models/fase2", "sounds/fase2"], "mode": "on_demand"}]` | Play asset packs, with 3 delivery modes (`mode`): `install_time` (default, together with the app), `fast_follow` (right after install, on its own) and `on_demand` (only when the script asks, `pack_load`). The folders leave the base app and go into their own module. The game reads them by the same paths; `pack_load(name)`, `pack_unload(name)`, `pack_state(name)` and `on_pack(name, state)` download, release and show progress (item 22). In the test APK and on the computer everything stays together. Scenes and scripts stay in the base app. Limits, library and license: §7.6 |
| `compress_textures` | true | the textures of 3D objects (materials, shapes, project shaders and models) go into the app as ASTC (KTX2): 4 to 16 times less video memory. Section 17 | the official astcenc is downloaded the first time to `tools/astcenc/` (fixed version, SHA-256 checked, `scripts/tools/astcenc.sh`); each image is compressed once and kept in `.forja/textures/` |

### 7.3 `ios` block
```json
"ios": {
  "min_ios": "15.0", "devices": ["iphone", "ipad"], "status_bar_hidden": true,
  "usage": { "camera": "To take a photo of your character", "tracking": "To show ads that match your interests" },
  "url_schemes": ["mygame"], "background_modes": ["audio"], "encryption_exempt": true,
  "info_plist": { "GADApplicationIdentifier": "ca-app-pub-...~...", "SKAdNetworkItems": [{ "SKAdNetworkIdentifier": "cstr6suwn9.skadnetwork" }] }
}
```
| Field | Default | What for | Rule |
|---|---|---|---|
| `min_ios` | 15.0 | oldest iOS accepted | 15.0 or higher |
| `devices` | iphone and ipad | devices | at least one |
| `status_bar_hidden` | true | hides the top bar | |
| `usage` | none | reason for each permission (becomes `NS...UsageDescription`) | keys: camera, microphone, photos, photos_add, location, tracking, contacts, bluetooth, motion, face_id, calendars, speech; a clear reason (Apple rejects vague ones) |
| `url_schemes` | none | `mygame://` opens the game | lowercase |
| `background_modes` | none | audio, fetch, remote-notification, processing, location | |
| `encryption_exempt` | true | only system encryption (HTTPS): skips the export question | |
| `info_plist` | none | any other key (SDKs, `SKAdNetworkItems`...) in JSON | doesn't replace a key that another field controls (id, version, icon, `usage`...) |
| `compress_textures` | true | the same step as Android `compress_textures` (section 17). Every iPhone GPU reads ASTC (Apple A8 and later), also the simulator on Apple Silicon | `ios_simulator` and `ios_release` |
| `packs_url` | none | https address of the folder with the `fast_follow` and `on_demand` packs of `android.asset_packs`: they leave the iPhone app, which downloads them from there (section 7.6). Without it, every pack goes inside the app | https, with a pack to download |

The phone services add their own keys (`GADApplicationIdentifier`, `SKAdNetworkItems`, `GIDClientID`, Google's return address); a key
written here wins. `usage.tracking` turns on Apple's tracking question before the first ad, and `usage.photos_add` is for `save_image()`.

The phone shows each reason in its own language when `languages/<language>.json` has that sentence as a key, like any text of the game.
Without the translation, it shows the sentence written in `usage`.

Universal links (`associated_domains`) and other special Apple permissions are signing "entitlements": they come from the App Store
profile of the app. With `services.login.apple` on and a profile without Sign in with Apple, `ios_release` stops before it compiles and
says what to turn on.

### 7.4 `native/` folder (emergency exit)
- `native/android/` goes **on top of** the generated Android project, on every build: the same path as in
  `.forja/android/` (for example `native/android/app/src/main/res/xml/network_security_config.xml` or your own
  `native/android/app/src/main/java/...`). The build log says how many files went in.
- Replacing a file that Forja generates (manifest, `build.gradle`) through the `native/` folder turns off the fields
  above for that file: only when there is no other way.
- iPhone uses `info_plist`. In `native/ios/`, only `PrivacyInfo.xcprivacy` counts: what the game itself declares joins the declarations
  of Forja and of the libraries (§7.7).
- No key, password or `google-services.json` with secrets in this folder if the repository is public.

### 7.5 How Forja applies it
- Everything is checked in `forja project --set`, in the `project_update` tool and before each build: an
  invalid field is not saved and comes with the fix.
- The manifest, `build.gradle`, the resources and Info.plist are generated again on every build. Editing
  `.forja/` by hand doesn't help: it's gone on the next build.
- **Proven only in tests:** the generated files pass `xmllint` and `plutil`. The app with these settings
  hasn't run on an emulator or simulator yet (user decision: no phone for now).

### 7.6 Extra packs (`android.asset_packs`)
- **Delivery.** `install_time` comes with the install. `fast_follow` is downloaded by Play on its own right after; the game can
  open before that, and `pack_state` says when it arrived. `on_demand` only comes down when the script calls `pack_load(name)`.
  `on_pack(name, state)` tells when it's ready or failed (script side: Caio, item 22).
- **Play limits** (compressed download; official page "Google Play maximum size limits",
  <https://support.google.com/googleplay/android-developer/answer/9859372>, read on 17/12/2026): base app 500 MB;
  each pack 1.5 GB; base app plus `install_time` packs 4 GB; `fast_follow` and `on_demand` together 30 GB; up to
  100 packs. `check`, `forja project` and the build log warn (without blocking) which pack went over and by how much, counting the
  files as they are; the compressed download is usually a little smaller. More than 100 packs is an error.
- **Errors.** A failed pack gives `error` as `code: sentence in English`, like
  "no_internet: No internet connection. Try again when the device is online." Scripts compare the code with
  `starts_with`, never the sentence, and show players their own translated text. Codes from the phone:
  `no_internet`, `no_space`, `not_allowed` (Play refused for now, app in the background), `not_from_play`,
  `play_unavailable`, `pack_not_found`, `play_error` (any other Play error, with its number) and `canceled`.
- **Build log:** size of each pack, the total ("Extra packs: n, X MB in total") and the warnings.
- **Google library.** `fast_follow` and `on_demand` need `com.google.android.play:asset-delivery:2.3.0`
  to request the pack and find its folder on the device. It goes **only** into the generated `build.gradle` of a game that
  has one of these packs, together with `ForjaPacks.java` (`templates/android-packs`). None of it stays in the
  repository or in the engine binary; Gradle downloads it from Google's maven at build time.
  - License: "Play Core Software Development Kit Terms of Service"
    (<https://developer.android.com/guide/playcore/license>). These are Google's own terms, not a free
    license.
  - Also pulled in: `androidx.work:work-runtime` 2.9.1 (Apache-2.0), `com.google.android.gms:play-services-basement`
    18.4.0 and `play-services-tasks` 18.2.0 (Google terms) and `com.google.android.play:core-common` 2.0.4 (Play
    Core ToS).
  - Publishing a game with it is allowed: what goes inside the game is MIT OR Apache-2.0 (`LICENSING.md`, user,
    19/12/2026). The rule still holds: the SDK only goes into the generated Android project of the game
    that uses the feature, never into the repository or the engine binary, and every new SDK goes through the CTO first.
- **Without the library** (test APK, Test mode): the files go inside the app, and the Java side answers right away:
  "ready" for `pack.states` and `pack.fetch`, and "not installed" for `pack.remove`.

**iPhone** (`ios.packs_url`, `iphone_packs.rs` and `templates/ios-services/ForjaPacks.swift`). Without this address, every pack goes inside
the app and is ready at once. With it, the `fast_follow` and `on_demand` packs leave the app, and the scripts are the same as on Android.
- **Why an address of the game** (Apple's pages read on 28/12/2026). On-Demand Resources is deprecated in iOS 27, and from early 2027 App
  Store Connect doesn't take it from an app that never used it
  (<https://developer.apple.com/help/app-store-connect/reference/app-uploads/on-demand-resources-size-limits/>). The packs that Apple
  hosts (Background Assets) need iOS 26 and a review of their own, ten packs at a time. An address works from iOS 15 on.
- **Build.** Each pack becomes one file in `.forja/ios/packs`, `<name>-<hash>.aar` (Apple Archive, LZMA, made with macOS's `aa`), and the
  answer of the build has the folder, the number of files, the bytes and the address in `packs`. **Forja doesn't upload them:** put them at the
  address before the app goes to TestFlight or the App Store. The same files make the same pack with the same name. A pack that changed gets
  another name, so leave there the files of the versions that players still have.
- **In the game.** The app has the list with the SHA-256 of each file and doesn't open anything else. The packs stay in Application Support,
  out of the backup; the ones of an earlier version leave when the app opens. `fast_follow` waits for Wi-Fi; `pack_load` uses any connection.
- **Codes** that only the iPhone has: `broken_download` (what arrived is not the file of this version) and `server_error`. It also uses
  `no_internet`, `no_space` and `pack_not_found`.
- **Rules of the App Store.** Only data goes in a pack (2.5.2): scenes and scripts can't. The first level has to work without a download, or
  the game has to say the size and ask first (4.2.3).
- **To try it in the simulator,** where the packs go inside the app: build with `FORJA_PACKS_URL=http://localhost:8000` and serve the folder with
  `python3 -m http.server 8000 -d .forja/ios/packs`.

### 7.7 Phone services (`services`)

What each service is and why, in `MOBILE_SERVICES.md` §3.2. Here, what the build does with it.

**Android** (`PARTS` in `native.rs`). Each service that is on copies its Java file (`templates/android-services`) and writes its libraries
in the generated `build.gradle`; Firebase also takes the game's `google-services.json` (the package name is checked before compiling) and
its two Gradle plugins. The manifest gets the AdMob app id and, in a game with `set_audience`, Analytics turned off: the Java file turns
it on when the game says who is playing. A library that the game already has in `android.dependencies` keeps the game's version.

**iPhone** (`iphone.rs`). The Swift package of `templates/ios` with the files of the services that are on (`templates/ios-services`), in
`.forja/ios-native/`:
1. `xcodebuild` downloads the libraries (versions fixed in the table and in `Package.resolved`) and compiles `ForjaNative.framework`. This
   comes before the engine, so a problem in the services shows up early.
2. The framework goes into the app's `Frameworks` folder and Google's own files (texts, pictures) loose in the app, with
   `GoogleService-Info.plist` (its bundle ID is checked too).
3. The keys of §7.3 go into Info.plist.
4. **Privacy manifest** (`PrivacyInfo.xcprivacy`): Apple refuses an app that doesn't say why it uses some functions of the system. Forja
   writes the one of the app (engine and libraries; `native/ios/PrivacyInfo.xcprivacy` joins it) and the one of the framework.
5. Signing: the framework first, then the app.
6. **Names for the crash reports** (`ios_release`, with `services.firebase.crashlytics`). Crashlytics only shows a crash of the iPhone after
   it gets the names of the app's functions, which are not in the app: they would make it bigger. They go to
   `.forja/ios/Game.dSYMs.zip`, and the answer of the build has in `crash_names.send` the command that sends them to Firebase, with
   Google's own program (`.forja/ios-native/iphoneos/upload-symbols`) and no password. Run it for each version that goes to Apple.

Only the framework stays (and, for the crash reports, the names): the libraries (some 2 GB on disk) are deleted at the end. The next
build uses it again until the services, their files or Xcode change. Times on an 18-core Mac: 2 s without services, 30 s with
everything, plus the download.

**Libraries and licenses.** They go only into the generated project of the game that uses them, never into the repository or the engine
(`LICENSING.md`, "Platform SDKs").

| Service | Android | iPhone | License |
|---|---|---|---|
| Ads, privacy message | `ads-mobile-sdk` 1.7.0, `user-messaging-platform` 4.0.0 | Google Mobile Ads 13.13.0, UMP 3.1.0 | Google's own terms |
| Purchases | Play `billing` 9.2.1 | StoreKit 2 (in the system) | Google's Play terms |
| Google sign-in | AndroidX `credentials` 1.6.0, `googleid` 1.2.1 | GoogleSignIn 10.1.0 | Apache-2.0; `googleid`: Google's own terms |
| Analytics, Crashlytics, Remote Config | Firebase BoM 35.3.0 | Firebase 13.3.0 | Apache-2.0; Analytics: Google's own terms |
| Rating window | Play `review` 2.0.2 | StoreKit | Google's Play terms |

Their notices are not in `THIRD_PARTY_NOTICES.txt`, which covers the engine: they are up to the game (`LICENSING.md`).

## 8. Signing

### Android
- **On the computer:** `forja signing --keystore ~/AndroidKeys/game-upload.jks --alias upload` saves only the
  path, outside the project (Forja refuses a key inside the game folder). The password is kept in the macOS Keychain
  (guide `docs/guides/android-upload-key.md`).
- **On CI:** no Keychain and no file. The key comes from a secret, and the variables
  `FORJA_ANDROID_KEYSTORE`, `FORJA_ANDROID_KEY_ALIAS`, `FORJA_ANDROID_STORE_PASSWORD` and
  `FORJA_ANDROID_KEY_PASSWORD` are used instead of the saved path. They reach Gradle only through the process
  environment and never show up in the build log.
- The upload key belongs to the game owner. If it's lost, only Play can replace it (request in Play Console).

### iPhone
Distribution certificate and App Store profile, saved by `forja store` (§14.3). `forja build ios_release` signs with them; there is no
Xcode project.

## 9. Pipeline on GitHub Actions or Codemagic

```
forja ci github --forja-ref v0.3.0      -> .github/workflows/forja.yml
forja ci codemagic --forja-ref v0.3.0   -> codemagic.yaml
   --forja-ref   the Forja release that builds the app (its tag, required)
   --force       replaces a file that already exists
```

The game project must be the **root of the git repository** (`forja.json` at the root). The command also adds
`.forja/` to the game's `.gitignore`.

What the pipeline does, on both services:
1. downloads the game and Forja at the tag of a release (`FORJA_REF`);
2. takes the engine ready from that release and checks it (`scripts/prebuilt.sh ci`, section 9.1). It never installs Rust
   and never compiles the engine;
3. puts the upload key together from the secret, in a temporary folder outside the project;
4. checks the project (`forja check`);
5. builds the signed AAB (`forja build android_release`, which checks the tools first);
6. keeps the `.aab` and the build log as an artifact, and deletes the key from the machine.

| | GitHub Actions | Codemagic |
|---|---|---|
| When it runs | `v*` tag or by hand (Run workflow) | `v*` tag or by hand |
| Machine | Mac with Apple chip (macos-26) | Mac with Apple chip (mac_mini_m2) |
| Upload key | `FORJA_ANDROID_KEYSTORE_BASE64` secret + alias and passwords | "Android keystores" with the `forja_upload` reference |
| Output | `android-aab` artifact of the run | build artifacts |
| Cost | Mac minutes: 10 times a Linux one in a private repository | Codemagic plan |

- **Why a Mac:** a release has the engine ready for a Mac with Apple chip, which builds both the Android and the iPhone app.
  Linux used to be here, compiling the whole engine for 20 to 40 min.
- **Forja's repository is public:** the pipeline clones it and downloads the release without a key or a token.

### 9.1 The engine ready in each release

User decision (22/12/2026): a deploy **always** uses the ready engine. It never compiles it, not even as a fallback. Only
who works on Forja itself compiles from the source.

A CI machine used to compile the engine on every build, even when only the game had changed. What it compiled does not
depend on the game: the program `forja`, and the player that goes inside the app. Now each release brings them.

| What | Where |
|---|---|
| Who makes it | `.github/workflows/release.yml`, for every tag `v*`. Three machines work at the same time: one for each player (`scripts/prebuilt.sh player`) and one for Forja.app, which then puts the ready engine together (`scripts/prebuilt.sh pack`) |
| File in the release | `Forja-<version>-ready-macos-arm64.tar.gz` (82 MB) and its `.sha256` |
| What is inside | `forja` for Mac (Apple chip), the Android arm64 player, the iPhone player (with the names of its functions, which the crash reports need and the build takes out of the app, §7.7), and a card for each player (`prebuilt.json`) |
| Which games it serves | all: the players are made for Android 8 (API 26) and iOS 15.0, the oldest ones that Forja accepts |
| When one part fails | there is no release: the files go out together or not at all. One of the parts is a check: the phone services of the iPhone (§7.7) are the only code that a game's pipeline compiles, so the release compiles them first, with the same Xcode, once with none and once with all of them (`forja prebuilt --services`) |

**In the game's pipeline.** `FORJA_REF` is the tag of the release. Clone Forja at that tag, then:

```
sh forja/scripts/prebuilt.sh ci <game folder> android_release ios_release
```

It downloads the file of that release, checks its SHA-256, opens it in `~/.forja/ready` and checks that it serves this game.
Then it writes `FORJA`, `FORJA_HOME` and `FORJA_PREBUILT` to `CM_ENV` or `GITHUB_ENV`. With `FORJA_PREBUILT`, `forja build`
only uses the ready engine. The build log says `engine ready, not compiled: <target> (<what made it>)`.
The phone services of the iPhone are not part of it, because each game has its own: Xcode compiles them in the first build (about half a
minute). With `.forja/ios-native` in the cache of the pipeline, only again when they change.

**It stops at the start, and says why, when:**
- `FORJA_REF` is a branch, or the release has no ready engine;
- the download does not match its SHA-256;
- the players go with another version of `forja`, or of the engine in the clone. The card has the SHA-256 of both;
- the Xcode has another iPhone SDK than the one of the player. The App Store compares the two. Use the Xcode of the release
  (26.6, fixed in `release.yml`). **Until April 2027:** from then on the App Store only takes apps made with Xcode 27 or newer
  (it says so when an app is sent, 22/12/2026), so before that comes a release made with Xcode 27, and each game's pipeline
  moves to it together with `FORJA_REF`;
- the game asks for another Android processor. A release has only arm64;
- the build is not `android_release` or `ios_release`.

`forja build` checks all this again before it starts, except the download.

**Textures** are the longest part that is left. `forja build` downloads the converter (astcenc, SHA-256 checked) without Rust,
and in a pipeline it uses every core of the machine. Keep `.forja/textures` of the game in the cache of the pipeline: only
what changed is converted again (section 17).

**Access.** None: Forja's repository is public. The script uses the link of the file and not the GitHub API, which without a
key answers only 60 times an hour for each network, and the machines of a CI service share theirs.

**A new version of the engine for a game:** someone makes a Forja release, and the game changes `FORJA_REF`. A change in
`main` does not reach a game before that.

**Measured** (22/12, engine of commit c74fcc82):

| Part | Before, compiled | Now, ready |
|---|---|---|
| The step that installs Rust and compiles `forja` (Codemagic, Mac mini M2) | 7 min 04 s | no such step |
| `forja` (Mac, 2 cores) | 3 min 26 s | taken from the release |
| Android player (Mac, 2 cores) | 12 min 08 s | 0.1 s |
| iPhone player (Mac, 2 cores) | 17 min 27 s | 0.1 s |
| Getting and checking the engine | - | 1.5 s from a server on the same Mac; on CI, add the download of 82 MB |
| Whole signed `.ipa` of a small test scene | - | 4.8 s |
| Whole AAB of the same scene (unsigned) | - | 19.3 s, 17 s of it in Gradle |

The "now" column was measured on a Mac, not yet on a CI service. `cargo`, `rustc`, `rustup` and `cargo-ndk` were blocked by the
system, and `~/.cargo` and `~/.rustup` could not be read.

**How long a release takes** (22/12). GitHub's machines are not all alike, and the same work took from 1 to 3 times as long:

| Release | Machines | Forja.app | Android player | iPhone player | Whole release |
|---|---|---|---|---|---|
| v0.2.4 | 1, one part after the other | 19 min | 10 min | 13 min | 44 min |
| v0.2.5, slow machine | 1, one part after the other | 51 min | 31 min | cut at 33 min | none: it passed the limit of 120 min |
| v0.2.6, slow machines | 3 at the same time | 59 min | 28 min | 38 min | 63 min, plus 5 min in line (one after the other: about 130) |

**To try it on this computer**, without a release: `sh scripts/prebuilt.sh pack test`, open the file in a folder, and run
that `forja` with `FORJA_PREBUILT=<folder>` and `FORJA_HOME=<this repository>`.

## 10. Publishing to the stores

- The pipeline **only builds**. The game owner uploads the `.aab`: the first one of each app always by hand, in Play
  Console (internal testing).
- **Phase 2, with approval:** automatic upload to Play internal testing (Google service account, `publishing`
  block commented out in `codemagic.yaml`) and to TestFlight.

## 11. Skills and MCP

- `skills/forja-app/SKILL.md`: set up the app (name, id, version, icon, orientation, launch screen).
- `skills/forja-build/SKILL.md`: build the test app and the store app, signing, and what to do when it fails.
- `skills/forja-ci/SKILL.md`: set up the pipeline on GitHub Actions or Codemagic, secrets and tags.
- `skills/forja-game/SKILL.md`: create or improve the person's game (smallest playable version, two test plays, cheapest fix). In MCP: `guide` with topic `jogo`.
- In MCP, the manual (`guide`) gets the `app`, `build` and `ci` topics with the same text as the skills, and the
  `ci_setup` tool writes the pipeline into the project.

## 11b. Test mode ("See on phone")

It isn't the final app: it's an engine test app ("Forja Teste", `com.forja.player.dev`, another id for landscape), the same for every game.

- **First click:** opens the Android emulator (the first Android Studio AVD) while it builds the test app, installs it and connects it to the editor through the live-update port (`adb reverse tcp:47800`).
- **Project:** the app downloads the project from the editor into its own folder (only what changed since last time) and runs from there.
- **Live:** scene, script (with `on_reload`, keeping the state), image, model and sound arrive without building again or restarting.
- **When it builds again:** only when the engine code changes (`forja_core`, `forja_runtime`, `forja_player`, `templates/android`, `Cargo.lock`). Tests and texts don't count. The fingerprint is kept in `~/.forja/devplayer/`.
- **When it installs again:** only when the emulator doesn't have that version.
- **Buttons:** Restart game = `forja device android --restart` (without reinstalling). Stop = `--stop`, and `--stop --close-emulator` also closes the emulator.
- **Console:** errors and `log()` from the game come back to the editor Console marked `[celular]`; without the editor, `forja live` prints these messages.

Measured on 17/12, on an 18-core Mac with the Medium_Phone_API_37.0 emulator:

| What | Time |
|---|---|
| First click (starts the emulator and builds the app) | 76 s |
| Click after the engine changed (builds and installs) | 9 s to 87 s, depending on how much changed |
| Click with no engine change | 0.3 to 0.5 s |
| Scene saved → shows on the emulator (median / worst) | 34 ms / 70 ms |
| Script saved → reloaded | 86 ms / 92 ms |
| Image changed → shows | 90 ms / 92 ms |
| Restart game | 0.5 s |

Emulator CPU: about 1 core (95% to 115%) with the game open, and 3% to 13% with the game stopped. That's why Stop offers to close the emulator.

## 11c. Building the app again, fast

Code: `crates/forja_cli/src/quick.rs`. A marker in `.forja/android/forja-apk.json` (and `forja-aab.json`)
keeps what went into the last build, by the date and size of each file, like cargo does, without reading the content:

| What changed since the last build | What Forja does |
|---|---|
| Nothing (project, engine, icon, `forja.json`, key) | Returns the APK or AAB that already exists, without cargo or Gradle (`"unchanged": true`) |
| Only game files (scene, script, image, model, sound) | Test APK: replaces only those files inside the APK (`aapt`), aligns it (`zipalign -P 16`) and signs it again with the debug key (`apksigner`, v2 + v3). No Gradle (`"quick"` in the result) |
| The engine (`forja_core`, `forja_runtime`, `forja_player`, `Cargo.lock`) | incremental cargo and, in the test APK, the new `.so` swapped in the same way (uncompressed, aligned to 16 KB) |
| `forja.json`, icon, launch screen, `templates/android`, `native/android` or the Forja code that generates the Android project | Gradle, with the warm daemon (closes on its own after 10 min idle) and the configuration cache |

- **Recompiling `forja` doesn't call Gradle:** the marker uses the code that generates Android (`native.rs`, `mobile.rs`), built into the executable, and not the executable's date.
- **Store AAB:** "nothing changed" still applies; any change goes through Gradle, because the store signing stays with it.
- **When the fast path doesn't work,** the log says why (for example, "building with Gradle: first build of this project").

**Where the 5 s went (before).** Copy of `test_scenes/basic`, no change, 18-core Mac, 17/12:

| Step | Time |
|---|---|
| Check scenes and scripts | 3 to 6 ms |
| Check the tools (`doctor`) | 120 to 170 ms |
| Copy the Android template and the game files | 20 to 30 ms |
| cargo ndk with nothing to do | 270 to 510 ms |
| Gradle with a cold daemon, no configuration cache | **8.1 s** (5.0 s in earlier measurements) |
| Gradle with a warm daemon, no configuration cache | 1.1 s |
| Gradle with a warm daemon and the configuration cache | 0.83 to 0.85 s |
| Cold Gradle, with the configuration cache | 5.9 s |

Almost all the time was Gradle starting from zero. When Gradle is still needed, with the warm daemon, the whole build takes 1.1 s to 1.8 s.

**After.** Same copy, each case 3 times, measured from outside (the whole `forja build android` process):

| Case | 1st | 2nd | 3rd |
|---|---|---|---|
| No change | 0.03 s | 0.03 s | 0.03 s |
| Script changed | 0.62 s | 0.63 s | 0.61 s |
| Image changed | 0.64 s | 0.59 s | 0.63 s |

On the fast path, almost all the time is `apksigner` (Java starts and reads the 80 MB APK, ~0.45 s). Copying, removing and adding the file take ~100 ms, and `zipalign`, ~80 ms.
The resulting APK passes `aapt dump badging`, `apksigner verify` (v2 and v3) and `zipalign -c -P 16 4`, and has the new file (same SHA-1 as in the project).

## 12. What hasn't been proven yet

- Music read from inside the APK (through `ndk`, without the Test mode copy): not proven on a device. The user
  answered "not yet" to installing the test game's APK on the emulator. Test mode downloads the files from the
  editor and doesn't go through this path.

- No pipeline has run on a real service: that needs a game repository on GitHub or Codemagic
  and the owner's secrets. The files were checked as valid YAML, and `forja ci` has a test.
- A phone build hasn't been run since these changes (user decision: no phone for now).
  Signing through variables has its own test.
- The native settings (§6 and §7) generate files checked by `xmllint` and `plutil` in the tests, but the app
  with them hasn't opened on an emulator or simulator yet.

## 11d. Baked lighting (item 30)
Baked lighting isn't made during the build: the build takes the files that are already in `lightmaps/<scene>/` (an old project's `luz/<scene>/` is still read until the next bake). To bake without the editor
(CI, script), compile the runtime binary with the baker feature and call it with the project folder and the scene:

    scripts/queue.sh cargo build --release -p forja_runtime --features bake --bin forja_bake
    target/release/forja_bake path/to/project scene_name

It shows the progress, writes `lightmaps/<scene>/*.lightmap` and `map.lightmap.json` (and removes the scene's old `luz/<scene>/`) and prints the report (objects, those left out with the
reason, bytes, density, light grid). `validate` warns `lightmap_old` when the scene changed after the last bake or an older baker made it, and `lightmap_no_grid` when the light has
no grid for what moves (the scene is too big for it: `no_grid` in the report says so).

## 13. Computers and Web (U10)

18/12/2026. Owner: Mateus. Same command, panel and MCP tool as the phone builds: `forja build <target>`,
`build` in the MCP, and `doctor` with the target. Code: `crates/forja_cli/src/desktop.rs`, the player side in
`crates/forja_player/src/lib.rs` (`bundled`, `desktop_window`).

### 13.1 Mac (`mac`)
- Compiles `forja_player` with the `desktop` profile of `Cargo.toml` (release with fat LTO, `opt-level = "s"`
  and `panic = "abort"`, in `target/desktop`) and the `gamepad` feature, without Test mode.
- With the Rust target of the other Mac processor installed (optional), it compiles both and joins them with
  `lipo`: one app for Apple Silicon and Intel.
- Makes `.forja/mac/<Name>.app`:
  - `Contents/MacOS/<Name>`: the program;
  - `Contents/Resources/assets`: the game files, synced, so only what changed is copied;
  - `Contents/Resources/AppIcon.icns`: made in Rust. A full square phone icon gets the Mac shape (824 of 1024,
    round corners); an icon that already has transparent corners stays as it is;
  - `Contents/Info.plist`: name, id, version, build number, and the names per language.
- Signs with `codesign --sign -`: signed only for this Mac, with no certificate or account.
- To give it to other people, it needs a Developer ID signature and Apple notarization (Apple account). Forja
  does not do that.
- The player finds the game in `Contents/Resources/assets` by itself. On a computer, the window takes the game's
  name and lies down when `orientation` is `landscape` (844x390 instead of 390x844). The window can be resized and
  made full screen (green button), and Cmd+Q quits.
- Progress (`save`) goes to the user folder, never inside the app: `~/Library/Application Support/<bundle_id>`
  (Windows `%APPDATA%\<bundle_id>`, Linux `~/.local/share/<bundle_id>`).
- An exported game (Mac, Windows, Linux) is capped at 60 frames per second, like on the phone.
- Gamepad (only in the exported computer game; not in the editor or on the phone): the left stick and the d-pad
  move every `joystick` like WASD. South (A/Cross) presses the `button`s whose `key` is `Space` or `Enter`, East
  (B/Circle) those with `Escape` or `Backspace`, and Start those with `Enter` or `Escape`.
- Every build that works ends the log with `built in <s> s, <MB> MB`.

Measured on 18/12/2026 (Mac M-series with a 120 Hz screen, own `target/`, with other builds of the team running,
so CPU numbers move by about 5 points):

| Measure | Value |
|---|---|
| 1st build, release profile (cold) | 401 s |
| 1st build, desktop profile (cold, fat LTO) | 464 s |
| Build after changing only the player (release) | 86 s |
| Build with nothing changed | 0.7 s (cargo 0.5 s, packaging 22 ms, signing 0.09 s) |
| CPU, `vehicle` (3D, physics) | ~150% before the 60 fps cap, ~55-65% after |
| CPU, `screens` (menu, `list_and_tabs`) | ~50% |
| Memory | ~230 MB (desktop profile), ~250 MB (release) |

Program size per profile (`forja_player`, same code), and frame cost in `run` (600 frames, p50, two rounds):

| Profile | Program | `vehicle` | `terrain` | `particles` |
|---|---|---|---|---|
| release (thin LTO, opt 3) | 80.6 MB | 1.66 / 1.76 ms | 1.46 / 1.74 ms | 1.70 / 1.68 ms |
| fat LTO + panic abort | 58.7 MB | 1.61 / 1.77 ms | 1.31 / 1.39 ms | 1.46 / 1.67 ms |
| **+ opt-level "s" (desktop)** | **43.0 MB** | 1.81 / 1.68 ms | 1.40 / 1.62 ms | 1.65 / 1.60 ms |
| + opt-level "z" | 26.0 MB | 2.17 / 2.08 ms | 2.24 / 2.03 ms | 2.06 / 1.17 ms |

"s" costs the same per frame as release, within the noise. "z" reaches the 30 MB goal, but scripts and physics
got up to ~40% slower, so it was left out (Rodrigo decides). The exported `vehicle` app is 44.5 MB (program
43.3 MB with the gamepad, icon 1.3 MB).

Gamepad, before and after (desktop profile, no controller connected):
- program +0.27 MB;
- frame in `run`: 2.15/2.96/1.46 ms without it and 1.82/2.10/1.23 ms with it (`vehicle`), so no measurable cost;
- CPU of the window, 6 alternating rounds: 61% without it and 63% with it, inside the noise.

U10 goals (GAME_FEATURES) and provisional goals (Rodrigo, 18/12/2026):
- Menu under 5% CPU: not reached (~50%). It needs the runtime to stop drawing when nothing moves (André,
  `idle.rs`). **Provisional: < 50%.**
- Empty game under 30 MB: 44.5 MB with the desktop profile (it was 81.6 MB). **Provisional: < 45 MB**; under 30 MB
  only with "z" or by taking parts out of the player.

### 13.2 Windows and Linux (`windows`, `linux`)
- Windows makes `.forja/windows/<Name>/` with `<Name>.exe` and `assets/`, plus `<Name>-windows.zip`. The
  release `.exe` opens without the black terminal window.
- Linux makes `.forja/linux/<name>/` with the program, `assets/`, `<name>.png` and `<name>.desktop`, plus
  `<name>-linux.tar.gz`.
- On their own system, they use plain `cargo build`. From a Mac, they use `cargo zigbuild`, with zig as the
  linker.
- For Linux from a Mac, the sound library (libasound) comes from a folder with the Debian files:
  `~/.forja/sysroot/linux-x86_64`, or `FORJA_LINUX_SYSROOT`.
- Icon, name and version inside the `.exe`, with no new crate: Forja makes `icon.ico` in Rust and `game.rc`, and
  `zig rc` compiles them into a COFF object (`.forja/windows-icon/game.o`). That object works with both zig and
  mingw. The `build.rs` of `forja_player` links it when `FORJA_WINDOWS_ICON` is set. Without zig, the `.exe`
  keeps the default icon. Checked on this Mac: `zig rc` plus `zig cc -target x86_64-windows-gnu` make an `.exe`
  with a `.rsrc` section. The real `forja_player.exe` was not built (it needs the Windows target).
- Gamepad: same mapping as the Mac (§13.1).

### 13.3 Web (`web`)
- Compiles for `wasm32-unknown-unknown`, then runs `wasm-bindgen --target web`. It makes `.forja/web/` with
  `index.html`, `game.js`, `game_bg.wasm`, `icon.png` and `assets/`.
- `wasm-opt -Oz` runs when it is installed. Without it, the page works with a bigger download.
- The player draws on `<canvas id="forja">`, and the canvas fills the window.
- Opening `index.html` straight from the disk does not work. Use a web server, for example
  `python3 -m http.server 8000 -d .forja/web`.
- Ready in code (Rodrigo's ok on 18/12/2026), but **not compiled for wasm**, because the target is not installed
  (the user said "not now"):
  - `forja_player` turns on bevy's `webgl2` and getrandom's `wasm_js`, only for wasm;
  - script network (`net_web.rs`): the browser's fetch and WebSocket, with the same contract, ids and events as
    `net.rs`. That covers reconnecting, bytes as `ArrayBuffer`, status 0 and the 15 s timeout. Nothing runs
    with no request or connection. `ureq`, `tungstenite` and `rustls` are left out of wasm;
  - the runtime uses `bevy::platform::time::Instant` (`std::time::Instant` stops the game in the browser);
  - sounds (`sound_web.rs`): the page downloads the files listed in `assets/_sounds.json` (written by
    `forja build web`) once at the start. Long sounds are decoded whole, about 10 MB per minute of stereo music,
    because the browser has no thread to read them bit by bit.
- `net_web.rs` and `sound_web.rs` were type-checked on the Mac against the same `web-sys`, `js-sys`,
  `wasm-bindgen` and `wasm-bindgen-futures` versions, in a scratch crate outside the repository.
- Still missing:
  - sound starts only after the first click (a browser rule), and the notice for it;
  - saving in browser storage;
  - the real test in a browser.

### 13.4 What to install (the user said "not now" on 18/12/2026)
Nothing below is installed. Each item says where it would go. Download sizes come from the official servers,
checked on 18/12/2026.

| For | Item | Download | Where it goes |
|---|---|---|---|
| Windows | `rustup target add x86_64-pc-windows-gnu` | 28 MB (about 150 MB on disk) | `~/.rustup/toolchains/1.100.1-aarch64-apple-darwin/lib/rustlib/` |
| Windows, Linux | `cargo install cargo-zigbuild` | 0.1 MB of source, compiled here (a few MB) | `~/.cargo/bin/` |
| Windows, Linux | zig (linker) | already installed (0.17.1, Homebrew) | `/opt/homebrew/` |
| Linux | `rustup target add x86_64-unknown-linux-gnu` | 31 MB (about 150 MB on disk) | `~/.rustup/...` |
| Linux | `brew install pkgconf` | under 1 MB | `/opt/homebrew/` |
| Linux | Debian `libasound2-dev` and `libasound2` (amd64), unpacked | about 1 MB | `~/.forja/sysroot/linux-x86_64` |
| Web | `rustup target add wasm32-unknown-unknown` | 23 MB (about 100 MB on disk) | `~/.rustup/...` |
| Web | `cargo install wasm-bindgen-cli --version 0.2.130` | 0.06 MB of source, compiled here (about 10 MB) | `~/.cargo/bin/` |
| Web (optional) | `brew install binaryen` (wasm-opt) | 10 MB | `/opt/homebrew/` |
| Mac (optional) | `rustup target add x86_64-apple-darwin` (app also runs on Intel Macs) | 30 MB (about 150 MB on disk) | `~/.rustup/...` |

Do not put these targets in `rust-toolchain.toml`: rustup would install them on every computer of the team.

Fallbacks:
- **Windows:** if zig fails, use `brew install mingw-w64` (356 MB download). Forja then uses the
  `x86_64-w64-mingw32-gcc` linker.
- **Linux:** if zig fails, use Docker. The official `rust:1.100.1-bookworm` amd64 image is 573 MB to download,
  and the Docker daemon is off today. Building also works on a Linux computer or in CI, with
  `sudo apt install pkg-config libasound2-dev`.

### 13.5 The program of the phone stores (`phone` profile, 27/12/2026)
`android_release`, `ios_release` and the ready engine (§9.1) compile the player with the `phone` profile of `Cargo.toml`: fat LTO and
`opt-level = "s"`, as `desktop`. What runs in every frame (the ECS, the 3D, the lights, the transforms, the animation, the
physics, the scripts, the commands to the card and `forja_runtime`) stays at 3. The development APK, the emulator and the simulator stay in `release`, which compiles faster after a change.

Android also gets the list of addresses that the system fills in when the game opens packed
(`--pack-dyn-relocs=android`, `crates/forja_player/build.rs`): 7.8 → 1.0 MB. Android reads it like that since version 6.

`libforja_player.so` for arm64, the same code, without the names of the functions:

| | In the phone | Compressed (`zip -9`), about what is downloaded |
|---|---|---|
| `release`, as before | 93.6 MB | 33.0 MB |
| **`phone`, with the packed list** | **81.0 MB** | **28.7 MB** |

- **A panic still unwinds**, unlike in `desktop`: the crash report of Android (`android.rs`) and `sort` of the scripts need it. The
  tables for that take 15 MB in the phone and 4.2 MB compressed. They are the next thing to look at.
- **What runs in every frame stays at 3** (`[profile.phone.package]`). Measured on the Mac like an old phone (`"card": "old_phone"`, medium, 300
  frames, 8 rounds in turns, `release` -> `phone`): big open map, frame p50 4.39 -> 4.19 ms and processor 18.7 -> 19.3 ms; 8,000 objects,
  4.21 -> 4.22 ms and 5.88 -> 5.98 ms. A first list, without the lights, the tasks, wgpu and `forja_runtime`, gave a file of 77.2 MB
  (26.2 MB compressed) and took 5% to 10% more of the processor: heat and battery, so it stayed out.
- The first compile takes about as long as before (8 min for Android, 2 cores).
- Not opened on a phone or on an emulator yet. All the 329,000 addresses are in the packed list (`llvm-readelf -r`).


## 14. Publishing to the stores (S1 to S3)

18/12/2026. Owner: Mateus, with Caio (the `store` MCP tool and the `store/` folder). Plan in `docs/ROADMAP.md`,
"Store publishing". Code: `crates/forja_cli/src/store/`.

### 14.1 Credentials (S1, ready)
- Commands: `forja store login google --json <file>`, `forja store login apple --key <.p8> --key-id <id> --issuer <id>`,
  `forja store check|list|remove <name>`.
- Secret storage:
  - on a Mac, the secret goes to the Keychain (service `forja-store`), given to `security -i` through stdin;
  - elsewhere, or with `FORJA_CREDENTIALS=file`, to `~/.forja/credentials/<name>.secret` (mode 600, folder 700).
- Every result shows only the name, the kind and the service account e-mail (`docs/DESIGN_PUBLISH.md` rule 1).
- Requests are signed with a JWT built by hand and signed with `ring`:
  - Google: RS256, exchanged for an access token;
  - Apple: ES256, 20 minutes, `aud` `appstoreconnect-v1`.
- User steps: `docs/guides/store-credentials.md`.

### 14.2 Google Play (S2, ready against the fake store)
- Android Publisher API v3, through an edit (the Play's draft).
- `forja store plan google`:
  - opens an edit;
  - reads the listing, the uploaded bundles, the track and the images;
  - compares them with the project;
  - throws the edit away. Nothing changes in the store.
- Each difference is an action with a stable `id`: `build:upload_aab`, `release:<track>`,
  `texts:<lang>:title|short|full`, `screenshots:<lang>:<kind>`. Each action also has `store`, `area`, `public`,
  `summary`, `before` and `after`; images show as path, size and SHA-256.
- `forja store push google --approve <ids>`:
  - opens a new edit and plans again;
  - refuses with `store_changed` if an approved action is no longer the same;
  - does only the approved ones (the AAB before the track; the texts of a language in one request);
  - validates and commits.
  - If any step fails, the edit is thrown away and the store stays as it was.
- Release on a track: `internal`, `closed`, `open` or `production`. With `--rollout` under 1, it is a staged
  rollout (`inProgress`, `userFraction`). Notes come per language.
- A version code that is already on the Play with another AAB stops the plan ("raise the version").
- An app that the account cannot see (404) says to create the app in Play Console and to invite the service account.
- For now the CLI plans only the build and the track, from `forja.json` and `forja build android_release`. The
  listing, the images and the notes come from `store/` when S5 (Caio) lands.
- Tests: a fake Play with edits (`store/play.rs`). check.sh never calls a real store. The first real call waits for
  the user.

### 14.3 App Store Connect (S3, API ready against the fake store)
- App Store Connect API with the ES256 JWT. There is no draft like the Play edit, so what was done before an error
  stays done; the result says, per action, what was sent and what was not.
- `forja store plan apple [--testflight <groups>] [--submit]` reads:
  - the app (by bundle id) and the build (version and build number);
  - the App Store version and its texts per language (version texts and app info: name, subtitle);
  - the TestFlight groups and the review state.
- Actions:
  - `build:upload_ipa`;
  - `version:create:<version>`;
  - `texts:<locale>:name|subtitle|keywords|description|promo|whats_new`;
  - `screenshots:<locale>:<display type>` (`APP_IPHONE_67`, `APP_IPHONE_65`, `APP_IPHONE_61`,
    `APP_IPAD_PRO_3GEN_129`, from the store/ folders `iphone_6_9`, `iphone_6_5`, `iphone_6_3`, `ipad_13`);
  - `forms:age_rating` (only the answers that change), `forms:review` (contact and demo account),
    `forms:export_compliance` (`usesNonExemptEncryption` on the build);
  - `testflight:<group>` (`public` when the group is external);
  - `review:submit` (area `review`, so the `store` tool's `submit` finds it).
- `push` plans again, refuses with `store_changed`, and does the approved actions in that order:
  - the build upload uses `buildUploads` (API 4.1): `POST /v1/buildUploads`, then `POST /v1/buildUploadFiles`
    with `fileName`, `fileSize` and `uti`, which returns `uploadOperations`; each part goes to its URL with
    its headers; then `PATCH /v1/buildUploadFiles/{id}` with `uploaded: true` and the SHA-256 in
    `sourceFileChecksums.file`;
  - screenshots compare by MD5 (Apple's `sourceFileChecksum`, written by hand since ring has no MD5). A set
    that changes is replaced whole: the old images are deleted, then each new one is reserved
    (`POST /v1/appScreenshots`), sent to its `uploadOperations` and closed with `uploaded: true` and the MD5;
  - the forms come from `store/forms/*.json` (a form marked `done_on_site` is left alone). The demo account
    password is read from the credential named in `review.json` (`forja store login password --name <name>`, stdin
    only); it reaches Apple and never shows in the plan or the result;
  - the review goes through `reviewSubmissions`: choose the build, create the submission, add the version,
    then `submitted: true`.
- Errors in plain words:
  - the app is not in App Store Connect: create it there first;
  - the build is not there yet: build the `.ipa`;
  - the TestFlight group does not exist;
  - the version is already in review: raise the version;
  - the build is still processing: run push again in a few minutes.
- To confirm on the first real call (it waits for the user): `assetType` `ASSET` and `uti` `com.apple.ipa`.
  Apple's page lists them as plain strings, without the values.
- Signing (`store/signing.rs`): when App Store Connect has no build and no `.ipa` was given, the plan also reads
  the saved certificate (`GET /v1/certificates?filter[serialNumber]=`, still valid), the bundle id and the saved
  profile (`ACTIVE`, same certificate). Missing ones become `signing:certificate` and `signing:profile` (area
  `build`), done first in push:
  - the certificate: `/usr/bin/openssl` makes an RSA 2048 key and a CSR in a 700 temporary folder; `POST
    /v1/certificates` (`DISTRIBUTION`); key and certificate go to the macOS Keychain with `security import`
    (`-T /usr/bin/codesign`), saved as `<credential>-distribution` (serial, expiry and id are kept; with
    `FORJA_CREDENTIALS=file`, the key is a mode 600 secret file);
  - the profile: `POST /v1/profiles` (`IOS_APP_STORE`, the bundle id and the certificate), saved to
    `~/.forja/credentials/profiles/<bundle id>.mobileprovision`;
  - a certificate the user already has: `forja store login apple-cert --p12 <file>`, its password on stdin and
    to `openssl -passin stdin`;
  - if the key cannot read certificates (403), the plan goes on without the `signing:` actions.
- The `.ipa`: `forja build ios_release` (`mobile.rs`, `ios_store`), saved where the plan looks for it
  (`.forja/ios/Game.ipa`):
  - first it checks the signing (`signing::ready`): the `credential.apple` name, the saved certificate and the
    profile. Anything missing comes back as `issues` with the fix, before compiling;
  - compiles `forja_player` for `aarch64-apple-ios` (`phone` profile, §13.5, without `dev`), with `IPHONEOS_DEPLOYMENT_TARGET` =
    `ios.min_ios`, so the binary has the same minimum as the Info.plist. The names of its functions leave when it goes into the app
    (`strip`), after a copy of them for the crash reports (§7.7);
  - packages `.forja/ios-store/Payload/Game.app`: the binary, the game files, the icon in an asset catalog (`actool`,
    a 1024 PNG without alpha, which the App Store asks for), the splash, the Info.plist for `iPhoneOS` plus the keys
    Apple checks on upload (`DTSDKName`, `DTXcode`, `DTPlatformBuild`, `BuildMachineOSBuild`,
    `UIRequiredDeviceCapabilities` arm64);
  - signs (`Ready::sign`): first the framework of the phone services (§7.7), without entitlements, and then the app. The profile goes in as
    `embedded.mobileprovision`; the entitlements come from the
    profile (checked: same bundle id, not expired, made with this certificate, no `get-task-allow`) and the
    wildcard keychain group becomes the app's, as Xcode does; `codesign` with the certificate's SHA-1, then
    `codesign --verify --strict --deep`. A key in the Keychain is found by `codesign` (macOS may ask once to
    allow it). A key in a file (`FORJA_CREDENTIALS=file`) goes into a temporary keychain made through
    `security -i` (random password on stdin, not in the search list) and deleted at the end;
  - zips `Payload` into the `.ipa`. It never installs on a device.
- Measured on this Mac (4 cores, empty test project, throwaway certificate and profile): first compile for the
  new target 8 min 15 s; with only the deployment target changed, 6 min 20 s; nothing changed, 3 s (compile
  0.6 s, package 0.4 s, sign 1.9 s). `.ipa` 31.7 MB (app 84 MB, binary 82 MB: `release` profile, the one of that day; the `phone`
  profile of today is smaller, §13.5). The test `sign_app_with_saved_certificate_and_profile`
  signs a fake app with a throwaway certificate on every `check.sh`.
- To confirm on the first real upload (it waits for the user): Apple's checks of the `.ipa` (icon, keys above).

## 15. Replacing an older app: its data folder
A Forja game can replace an app made with another engine under the same store id (Android package, iOS bundle id).
Its scripts can read, once, the files that the old app left in its own data folder:

- `app_file_exists(name)`, `read_app_file(name)` (the text, or `()`), `delete_app_file(name)` (after moving what you
  need into `save()`), and `parse_json(text)` (a map or list, or `()`). Example in `guide('script')`.
- Only names inside the folder: no `..`, no `/` at the start, no `\`. The game's own `save.json` cannot be deleted.
  Files up to 32 MB, UTF-8 text (a BOM at the start is dropped).

Where each one looks (`app_dirs` in `forja_runtime/src/script.rs`), first folder that has the file:

| Where | Folder | Old Unity app |
|---|---|---|
| Android | `getFilesDir()`: `/data/data/<package>/files` (also `/data/user/0/...`) | `Application.persistentDataPath` on devices without external storage |
| Android | `getExternalFilesDir(null)`: `/storage/emulated/0/Android/data/<package>/files` | `Application.persistentDataPath` on most devices |
| iPhone | the app's `Documents` (`$HOME/Documents`) | `Application.persistentDataPath` |
| Computer, editor | `.forja/app_files/` in the project (or `FORJA_SAVE_DIR/app_files`) | put a copy there to test |
| `forja run` | `.forja/app_files/` in the project; `delete_app_file` keeps the file so the next run finds it again | |

Both platforms keep these folders when the store updates the app (same package or bundle id, same signing key on
Android, same team on iOS). They go away only when the person uninstalls the app. Unity's `PlayerPrefs` are not files
in these folders: `read_app_pref(name)` reads them.

**Preferences** (`forja_runtime/src/app_prefs.rs`). `read_app_pref(name)` gives the number, text or true/false that the old app
kept in the phone's own preferences, or `()`. It reads the system's files once, on the first call, and never writes.

| Where | Files | Old Unity app |
|---|---|---|
| Android | `/data/data/<package>/shared_prefs/*.xml` | `<package>.v2.playerprefs.xml`; its names and texts are written with `android.net.Uri.encode`, and come decoded |
| iPhone | the app's `Library/Preferences/*.plist`, binary or text | `<bundle id>.plist` |
| Computer, editor, `forja run` | `.forja/app_prefs/` in the project | a copy of one of those files, or a `.json` map like `{"Level": 7}` |

When two files have the same name, the `.playerprefs` one wins, then the one with the app's id, then the others in order. A file
that cannot be read is one error in the Console, and the others still count.

Name clash: Forja keeps its own progress in `save.json` in the same folder (Android internal folder, iPhone
`Documents`). If the old app also wrote a file named `save.json` there, Forja reads it as its progress on the first
start. Check the old app's file names before the release.

Proof: `crates/forja_cli/tests/app_files.rs` runs a game with `forja run` that migrates `legacy/progress.json` (with a
BOM) and three preferences into `save()`; the formats have their own tests in `app_prefs.rs` (the binary one with a file made by
Apple's `plutil`). Not tested on a device yet (no device, simulator or store for now).

## 16. What goes into the app
Like Unity, phone apps and computer exports take `forja.json` and **every project folder** (`mobile::Pick`), including
the project's own folders such as `textures/` or `fonts/`. Following only what scenes point to is not enough: scripts
ask for paths in text (`set_image("textures/...")`) that the build cannot see.

Always left out:
- hidden folders and files (`.forja`, with the `forja run` output, `.git`...);
- build outputs and Forja folders the game does not read: `target`, `dist`, `build`, `node_modules`, `store` (store
  page), `native` (goes in through Gradle);
- source files the game does not read: `.psd`, `.psb`, `.kra`, `.xcf`, `.ai`, `.sketch`, `.fig`, `.aseprite`, `.ase`,
  `.spp`, `.sbs`, `.sbsar`, `.blend`, `.blend1`, `.max`, `.ma`, `.mb`, `.fbx`, `.ztl`, `.zpr`, `.c4d`, `.3ds`;
- `.meta` files (20/12): the engine reads a `.meta` next to a file as instructions for opening it, so one left there by
  another tool (a project that came from Unity is full of them) stopped the image from opening in the app.

The project can leave out more in `forja.json`:

```json
"build": { "exclude": ["docs", "tools", "art/raw", "*.wav"] }
```

Every app also gets `assets/THIRD_PARTY_NOTICES.txt`: the licenses of the libraries inside the engine (`LICENSING.md`).
It comes from `scripts/notices.py`, cannot be excluded and adds 222 KB (33 KB compressed). If the file is missing, the
build stops and says how to fix it.

Each entry is a project folder or file (path with `/`, no `..`) or `*.ext` for a kind of file. A folder taken out later
is deleted from the app on the next build. The build log shows how many MB each folder adds, biggest first
(`folders in the app: models 640.2 MB, textures 20.1 MB...`), so nothing big goes in unnoticed. Measured on a large
game project: `models 793.5 MB, sounds 103.3 MB, docs 43.3 MB, images 40.5 MB, textures 21.6 MB...`, where `docs`
and `tools` are the ones to put in `build.exclude`. Compressed textures (section 17) work in any folder. Tests:
`app_takes_project_folders_but_not_excluded_ones` (forja_cli) and `build_exclude_matches_and_is_checked` (forja_core).

## 17. Compressed textures (20/12)
A PNG or JPG takes 4 bytes per point on the video card, plus a third for the smaller versions (mipmaps). Like Unity,
every build now turns the textures of 3D objects, and since 22/12 the images of screens too, into a format the video card reads
without unpacking:

| Build | Format | Bytes per point | Who makes it | Turns it off in `forja.json` |
|---|---|---|---|---|
| Android and iPhone | ASTC in the lightest blocks where nobody can tell: 8x8, 6x6 or 5x5, else 4x4 | 0.25, 0.45, 0.64 or 1 | official astcenc 5.7.1 (`tools/astcenc/`) | `android.compress_textures`, `ios.compress_textures` |
| Mac, Windows and Linux | BC7 | 1 | the engine's own encoder (`forja_core::bc7`) | `build.compress_textures` |
| Mac only for Apple's chips (17.1) | the same files as phones | 0.25, 0.45, 0.64 or 1 | official astcenc | `build.compress_textures` |
| Web | PNG and JPG as they are | 4 | | |

- **Which images:** the `texture` of materials and shapes (scenes, prefabs, `materials/`), the images of project shaders
  (values in the scene and defaults of the `.wgsl`) and the ones inside or next to models (`.glb`, `.gltf`). In a big game
  most of the video memory is in the models. All the other images of the app are for screens, particles and sprites (17.4).
- **What stays as it is:** pixel art and tile maps (hard pixels); the relief of a terrain and the faces of a reflection probe
  (the processor reads their values); images up to 64 x 64; anything that loses too much (next point). An image that is also
  used in one of these places stays too.
- **Any size (21/12):** the sides do not have to be multiples of the block: past the right and bottom edges, the last blocks
  have points that nobody reads. Only DirectX 12 refuses that, so there the engine opens such an image when it arrives (4 times
  the memory, the same picture). `FORJA_X_WHOLE_BLOCKS=1` does the same on any computer, to try it.
- **Quality check, image by image:** the result is compared with the original, in the whole image and in its worst pieces
  (a small logo on a plain texture counts). 4x4 and BC7 need 36 dB. The lighter blocks need 40 dB (45 for a normal map, which
  loses thin lines first) and at most 1% of the pieces below 28 dB. Surveyed with 205 images of models from a real game: 30% pass
  for 8x8, and the video memory goes from 444 MB (PNG) to 111 MB (all 4x4) or 77.5 MB (this rule). BC7 on 64 of them:
  50.8 dB on average, the worst 39.7 dB (colors), 48.9 (normal maps) and 42.9 (data).
- **A few blocks first (21/12):** most images fail with the lightest blocks, and each try costs almost as much as the image
  itself. So 1 block in 8 of a big image (2,048 blocks or more), spread over it, goes first, and the whole image only when
  those are at most 1.5 dB away from passing. The whole image is still checked. In the large game below all the 1,349 images
  got the same blocks as with every try, and the first build takes 7 min 13 s and not 9 min 49 s.
- **Same image, one copy:** an image inside a model leaves it and becomes a file next to it, named after its content.
  Models in the same folder that repeat an image load it once and the download has it once. Sharing stops at the folder
  because an extra pack (`asset_packs`) takes whole folders.
- **An image that no material uses stays out.** The engine loads every texture of a model, so it took memory for nothing (in
  the game measured here, 234 of 379 models had one). The log says how many. Only images inside a model: the ones next to
  it are files of the project.
- **Mipmaps:** each file carries the whole chain down to 1 x 1, made by the rule the engine uses for PNG and JPG (2x2
  average in linear light), so far textures do not look grainy. A cut image (leaf, fence: `"blend": "cutout"`, MASK in a
  model) keeps the same part solid in all of them, so a tree far away does not go bald.
- **Once per image:** the result stays in `.forja/textures/` (phones) and `.forja/textures/pc/` (computers); a build only
  compresses what changed. The log says how many, the video memory before and after and the size of the files.
- **The download can grow.** A compressed texture is bigger on disk than a JPG. In a large game (769 models, 990 MB of files):

  | | Video memory with everything loaded | App files | Zipped, like the download |
  |---|---|---|---|
  | As they are | 4,860 MB | 990 MB | 700 MB |
  | Phone (ASTC) | **651 MB** | 1,495 MB | 941 MB |
  | Computer (BC7) | **800 MB** | 1,645 MB | 943 MB |
  | Phone, with compact models too (17.2) | **651 MB** | 1,176 MB | 807 MB |
  | Computer, with compact models too | **800 MB** | 1,325 MB | 808 MB |

  The blocks of 6x6 and 5x5 came later (21/12), with the same limits as 8x8. The same game some days later, on a phone:

  | | 8x8 and 4x4 | 8x8, 6x6, 5x5 and 4x4 |
  |---|---|---|
  | Video memory with everything loaded | 654 MB | **428 MB** |
  | Files of the textures and their models | 994 MB | **768 MB** |
  | Those textures zipped, like the download | 376 MB | **271 MB** |
  | Images in each size of block | 347 and 1,002 | 347, 564, 244 and 194 |
  | The first build, 1,349 images, 2 cores | 7 min 9 s | 7 min 13 s |

  Both are on by default, so the last two rows of the table before this one are what a build gave until then. When the download
  matters more than the memory, turn the textures off in `forja.json` (last column of the first table).

### 17.1 The same textures while the game is made (`forja textures`)
`forja textures` makes the files for this computer and keeps them in `.forja/textures/pc/` (BC7) or, on a Mac with Apple's
chip, in `.forja/textures/` (ASTC, the ones of phones). From then on `forja play`, `forja run` and the editor open those
instead of the PNG and JPG: the same 4 times less video memory or better, and there is nothing to unpack. The project's own
files do not change. The editor runs it by itself, in the background and with low priority, 3 seconds after a project opens
and 5 seconds after an image, a model or a material changes; never while the game plays or a build runs.

- **A file that changed is read from the original** (its size and date are checked when it opens), so nobody ever sees an
  old texture, even before the next `forja textures`.
- `FORJA_READY_TEXTURES=0` opens the originals, to compare. A video card that does not read the format does the same by itself.
- Only one program prepares the textures of a project at a time; the others wait and then reuse the work.
- **Memory:** a big open map (757 models in the scene) takes 2,033 MB with the originals and 1,304 MB with these. The photo
  changes 0.7 levels of 255 on average (45 dB): nobody can tell.
- **Time:** the first time, 1,345 images take 33 s with 2 cores (412 MB of memory); when nothing changed, 0.06 s. The files
  take 1.3 GB of disk in that game: `.forja/textures/pc/` can be deleted at any time.
- **Speed:** that map opens in 0.98 s instead of 1.03, and a frame takes the same: 14.8 against 14.7 ms (the slowest 5%: 20.9
  against 21.7).
- **Macs with Apple's chip use the textures of phones (21/12).** They read ASTC, which takes about half the memory of BC7 with
  the check of section 17. It works when astcenc is already on the computer (the first build for a phone brings it, and nothing
  is downloaded only for this), else they get BC7. A game that already has a phone build needs no new work and no more disk.
  With all the textures of that game loaded, 803 MB of video memory become **428 MB**, and its app files go from 1,143 to
  768 MB. Playing its big open map in high quality at 1280x576 (the average of 2 runs):

  | | Originals | BC7 | ASTC |
  |---|---|---|---|
  | Memory of the game | 1,882 MB | 1,124 MB | **1,064 MB** |
  | The part of the video card | 1,598 MB | 926 MB | **860 MB** |
  | Difference to the photo with the originals, of 255 | | 0.6 | 0.8 |

  A frame takes the same: 5.2 to 6.5 ms in the six runs, with other programs busy on the computer. The four parts of the photo
  that differ most, 4 times bigger next to the originals, show no loss (the first is a person at another step of the walk).
- A Mac app that also runs on Intel (the Rust target for Intel is installed) stays with BC7, which both read. For the first
  time, ASTC takes longer to make: 7 min for the 1,349 images of that game against 2, with 2 cores and in the background. Until
  it ends, the game goes on with the files that it had.

### 17.2 Compact models (20/12)
Without their images, models are points and triangles. The ready copy of each model (`.glb`, `.gltf`), for phones and
computers, has them in a compact form, and each mesh only once in models that share it:

| 769 models of a game, without their images | In the app |
|---|---|
| As they are | 662 MB |
| Compact | **308 MB** |
| Compact, with the lighter versions (17.3) | **342 MB** |

- **The same look:** the numbers are the ones that the video card uses anyway (`vertices.rs`). The farthest point of those
  769 models moved 0.19 mm. 213 of the 232 photos of the test scenes are equal byte for byte to the ones with the
  originals; in the others, 3 in 10,000 pixels or fewer changed enough to be noticed in the numbers (over 8 of 255).
- **How** (`forja_core::compact`): points that repeat become one; triangles that touch come one after the other, which also
  saves the video card from working on the same point again; each number is stored as the difference to the one before.
- **What nothing in the file uses stays out.** Some programs leave the old triangles there when they cut a model in pieces.
- **Time:** making them takes 2.4 s for the 769 models with 2 cores, once. The game opens the same scene in the same time.
- **What stays as it is:** blend shapes, lines, and models with extensions that the engine does not know.
- The project's own files do not change. Only the engine reads the ready copies: another program shows an empty model.
- **Turn it off:** `"build": { "compress_models": false }` in `forja.json`. The lighter versions go with it.

### 17.3 Lighter versions of the models (20/12)
Like the mesh LODs of Unity and the automatic LODs of Unreal: `forja textures` and every build (not the Web) also make
versions of each model with fewer triangles, and far away the game draws the lightest one that looks the same. Nothing to
set up: it works in every scene, for copies, characters with bones and shadows too.

- **When it changes:** each version says how far it is from the original, and it shows only where that is smaller than a
  pixel (1.5 pixels on medium quality, 2.5 on low). A bigger screen or a lens that brings things closer changes later by
  itself. There is no distance to choose, and no jump to see.
- **How they are made** (`forja_core::simplify`): neighbors become one, the pair that changes least first, counting the
  shape, the image on it, the light and the color. Points never move, so colors and bones stay right. All the materials of a
  mesh go together, so no gap opens between them. Each version has at most 35% of the triangles of the one before.
- **Fences and leaves:** a fence that lost bars, or a tree that lost leaves, is thinner from any distance, even when each bar
  is far smaller than a pixel. So each version is also drawn from four sides, and one that covers over 12% less of the
  picture than the original waits until the whole object is almost nothing on the screen.
- **What stays whole:** meshes with fewer than 1,000 triangles, blend shapes, objects with a decal on them or with baked
  light. With a project shader that moves the points, also until that movement (`@reach`) is under a pixel. Copies of
  `scatter` have them too, but not the small shapes that become one mesh, nor the ones with `vary_color`. Colliders always
  use the whole mesh.
- **Repeated triangles leave:** many models have the same triangle two or three times in the same place.
- The `lod` component goes on being the way to show **another** model, or nothing, from a distance that a person chooses.
- **Turn it off:** `"build": { "auto_lod": false }` in `forja.json`.
- **Measured** in a big open map (757 models): 2.47 -> 0.92 million triangles per frame, and the photo is the same
  (38.8 dB; two runs of the same version, where people walk, give 40.8).
  Making them for 769 models takes 31 s with 2 cores, the first time only. Numbers in `docs/BENCH.md`, "Memory of a
  big open map".

Code: `crates/forja_core/src/texture.rs` (levels, KTX2), `bc7.rs` (encoder), `ready.rs` (list of ready files);
`crates/forja_cli/src/textures.rs` (which images, quality, cache); `crates/forja_runtime/src/ready.rs` (opens the ready
file); `crates/forja_editor/src/textures.rs` (background work). Compact models: `crates/forja_core/src/compact.rs`,
`crates/forja_runtime/src/model_files.rs` (opens them). Lighter versions: `crates/forja_core/src/simplify.rs`,
`crates/forja_cli/src/geometry.rs`, `crates/forja_runtime/src/auto_lod.rs`. Tests: `textures::tests::*`, `bc7::tests::*`,
`simplify::tests::*`, `compact::tests::*`, `geometry::tests::*`, `auto_lod::*` in the engine tests,
`ready::tests::*` and `texture::*` in the engine tests. To measure a real game:
`FORJA_PACK=<a copy of it> scripts/queue.sh cargo test -p forja_cli a_real_project -- --ignored --nocapture`.

### 17.4 Images of screens (22/12)
Menus, buttons, photos, particles and sprites were still 4 bytes per point. Now `forja textures` and every build (not the Web)
compress them too, also the ones that only a script knows: every image that goes to the app counts.

- **A stricter check.** People look at a screen from the front, still and at its full size, so only that size is checked. The
  lighter blocks need 46 dB (a 3D texture 40) and at most 1% of the pieces below 32. 4x4 and BC7 need 38 dB (36) and at most 5%
  below 30. Only the pieces with something in them count: in a big flat panel, all there is to see is its round corners. The color
  of a transparent point next to something visible counts too: an image drawn at another size mixes them at the edge.
- **The blocks go inside a PNG, as its pixels** (`forja_core::texture::sheet`). Most of a screen image is flat or empty, so its PNG
  is small: with the blocks in a KTX2, the app of the game below would grow by 165 MB. The PNG packs them, and the engine
  opens it as any other and finds the blocks (`image_bits.rs`). A photo that was a JPG still gets bigger: the 7 of this game
  add 14 MB, and all the others together get smaller.
- **Only the full size stays in memory**, as with a PNG. The smaller versions are in the file for a script that puts the image on
  a 3D object: the engine reads the file again.
- **What stays as it is**, besides the list of section 17 (`forja_cli/src/screens.rs`): a gray image without transparency, or with 16
  bits per color (it can be the relief of a terrain that a script makes), the images near `pixel_art`, `tilemap`, `cutout`,
  `heightmap`, `splatmap`, `mask_image` or `faces` in a script or a data file, and what `share` and `save_image` hand over to other
  programs, which only open a real picture. The tool follows the path back through the scripts; a photo of the game
  (`screenshot`) keeps nothing. A path that comes from a server cannot be followed: write it once in a script that also has
  `share` or `save_image` with it.
- **A large game**, all its images of screens, on a phone or a Mac with Apple's chip:

  | | PNG and JPG | Compressed |
  |---|---|---|
  | Memory with all 1,923 of them loaded | 777 MB | **138 MB** |
  | Their files | 36 MB | 47 MB |
  | Its big open map while it plays, high quality, 1280x576 | 1,182 MB | **1,145 MB** |
  | The part of the video card | 846 MB | **800 MB** |
  | Its first screen, the same way | 478 MB | **450 MB** |

  106 images with more than 64 x 64 points stay as they are (55 MB): the loss would show, or they are gray. A frame does not take
  longer: 7.1 and 7.6 ms in the map against 8.9 and 11.6, with other programs busy on the computer. In the
  first `forja textures` for a phone, the screens take 2 min 34 s of 10 min 32 s, with 2 cores; after that, only what changed.
- **On Windows and Linux** fewer images pass, because the engine's own BC7 encoder does worse around transparent edges: 1,098 of
  the same game, 532 → 134 MB. The other ones stay as they are.
- **How it looks:** all of them were opened again and compared with the originals, over a gray background. The worst one has 38.9
  dB, half of them 56.7 or more, and the 32 worst pieces, 4 times bigger, look the same as the originals.
- Not tried on a phone.
