---
name: forja-app
description: Configures a Forja game's app through forja.json - name (and per language), package id, version, icon, orientation, start scene, splash screen and native Android and iPhone settings (permissions, minimum versions, libraries, links, Info.plist). Use when the person wants to change how the app shows up on the phone or in the stores, or before building the app.
---

# Configure the app (forja.json)

Everything that defines the app lives in the project's `forja.json`. Change it with the MCP tool
`project_update` (or `forja project --set '<json>'`): it checks everything and saves nothing if any field
becomes invalid, returning the problem and the fix for each field. Read the current state with
`project_info` first.

## Fields
- `name`: name under the icon. Keep it short: the phone cuts it after ~12 letters. Forja accepts up to 50,
  but **the Google Play title accepts at most 30 letters**: warn the person before it's time to upload.
- `bundle_id`: store id, format `com.studio.game` (lowercase letters, numbers and dots, 2 parts or more,
  no Java reserved words such as `new` or `class`). **Warn the person: after the 1st upload to a store, it
  can't change anymore.**
- `version`: X.Y.Z. Z for fixes, Y for new features, X for big changes. The build number comes from it
  (1.2.3 becomes 1002003). Each store upload needs a new version: bump at least Z first.
- `icon`: square PNG inside the project (e.g. `images/icon.png`), ideally 1024x1024, no transparency,
  with the art in the center (Android crops it into a circle). `null` goes back to Forja's default icon.
- `orientation`: `portrait` (upright) or `landscape` (sideways).
- `start_scene`: name of a scene in `scenes/`, without folder or extension.

## Splash screen
`"splash": {"color": "#101113", "image": "images/logo.png"}`: background color and logo in the center (PNG
with transparency, ideally 512x512; without `image`, the icon is used). It shows until the first scene starts,
and in a change of scene that takes long. **Always set it: without it, a big game on a slow phone opens with a
black screen for seconds, and people think that it broke.** On iPhone, the phone's own part has only the logo for
now (the color comes with the Xcode project); the game's part has both. An animated opening or a
studio logo is a game scene set as `start_scene`, with a script that calls `load_scene("<game scene>")`.

## Name per language
`"names": {"en": "My Game", "es": "Mi Juego"}`: the phone shows the name in its language; without that
language, `name` is used.

## Android (`android`) and iPhone (`ios`) settings
For big apps. Change only what the person asked for or what a feature requires, and explain each change.
- `android`: `min_sdk` (26), `target_sdk` (36), `abis` (`arm64_v8a`, `armeabi_v7a`, `x86_64`),
  `permissions` (`VIBRATE`, `POST_NOTIFICATIONS`...), `features`, `meta_data` (SDK keys),
  `deep_links`, `dependencies` (`group:name:version`), `keep_screen_on`, `allow_backup`, `large_heap`.
- `ios`: `min_ios` (15.0), `devices` (`iphone`, `ipad`), `status_bar_hidden`, `usage` (reason for each
  permission: camera, microphone, photos, location, tracking...), `url_schemes`, `background_modes`,
  `encryption_exempt`, `info_plist` (other Info.plist keys, in JSON).
- Each new permission needs a reason: on iPhone, in `usage`, as a clear sentence for the person; on Play,
  the owner answers in the Play Console. Say so when adding one.
- More architectures (`abis`) make the app bigger and the build slower: only with a reason.
- What these fields don't cover goes in the project's `native/android/` folder, which is laid over the
  generated Android project. Use it only as a last resort and tell the person.
- Full reference: docs/BUILD_PIPELINE.md §6 and §7. None of this has been proven on a phone yet.

## Phone services (`services`)
Firebase, ads, purchases, sign-in and notifications, through `project_update` with `{"services": {...}}`
(only what changes). Each problem comes back with the field (`services.admob.android_app_id`) and the fix.
- Firebase: bring the file with `file_add` to `config/google-services.json` (Android) or
  `config/GoogleService-Info.plist` (iPhone); that already turns on `services.firebase.android`/`ios`. Then
  turn on `analytics`, `crashlytics` and `remote_config`. `remote_defaults` = Remote Config default values
  (number, text or true/false).
- `admob`: `android_app_id` and `ios_app_id` (`ca-app-pub-...~...`) and `units` `banner`, `interstitial`,
  `rewarded`, each with `android` and `ios` (`ca-app-pub-.../...`). Without a real id, use Google's test ids.
  The test app always shows Google's test ads; the store app shows the real ones. For Apple's tracking question,
  write the reason in `ios.usage.tracking`. The script says who is playing with `set_audience`, before any ad.
- `store.products`: `[{"id": "coins_100", "kind": "consumable"}, {"id": "no_ads", "kind": "permanent"}]`,
  with the same id registered on Google Play and the App Store.
- `login`: `google_web_client_id`, `google_ios_client_id` and `apple` (the App Store requires Apple when
  there is Google).
- `push`: `local` (set by the game). The ones a server sends (`remote`, with `firebase.messaging`) don't work yet.
- `build` puts in the Android and iPhone app the official library of each service that is on, and only them. The
  first iPhone build downloads them (some minutes). Not proven on a phone yet.
- `crashlytics` on the iPhone: Firebase only shows the crashes of a version after it gets the names of its functions. The
  answer of `ios_release` has the command in `crash_names.send`; it sends a file, so ask the person first.
- Full format: docs/MOBILE_SERVICES.md §5. What only the owner can do in each console: §7.

## Signing (`signing`)
`signing` with no fields shows what is missing to sign; with `keystore` (full path, OUTSIDE the project) and
`alias` it registers the Android upload key. The password never goes through the MCP: ask the person to
store it in the editor (Project settings › Signing) or in Terminal, with the command the fix shows.

## Rules
- Never make up a `bundle_id` from another company: use the person's studio or ask.
- After changing, run `validate` and show the result.
