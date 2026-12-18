# Guides for Forja users

Step by step for the things that **only you** can do (accounts, keys and store dashboards). Forja
checks each item in the "Prepare your computer" list and in the Services panel, and tells you what's missing.

| Guide | What for | When |
|---|---|---|
| [Turn on USB debugging on Android](android-usb-debugging.md) | "See on phone" and installing over the cable | later |
| [Android upload key](android-upload-key.md) | build the package (AAB) for Google Play | works now; uploading to Play is for later |
| [Apple account and iPhone signing](apple-account-and-signing.md) | run on a real iPhone and send to TestFlight | later |
| [Store credentials](store-credentials.md) | Google Play service account and App Store Connect API key, for publishing through MCP | now (`forja store login`) |
| [Choosing store keywords](store-keywords.md) | name, subtitle, keywords and descriptions that people find | before publishing |

> **For now (decision of 16/12/2026), no real phone.** The platform comes first: everything runs on the
> Android emulator, on the iPhone simulator and in `forja run`. You don't
> need an Apple account, TestFlight or Google Play right now. These guides stay ready for when that comes back.
>
> **New (17/12/2026):** Test mode, in the Build app panel, opens the game on the Android emulator and shows
> each change right away. The emulator comes with Android Studio; you don't need a real phone.

Next (stages 1 to 4 of `docs/MOBILE_SERVICES.md`): Firebase, AdMob and consent, purchase products
in the stores, Apple notification key (APNs), sign in with Google and Apple.

Golden rule: **passwords, keys and key files never go in the game folder** (it goes to
GitHub). Forja keeps passwords in the **macOS Keychain** and file paths only on this
computer (`~/.forja/signing/`). Key files stay in a folder outside the project, with a
backup copy.
