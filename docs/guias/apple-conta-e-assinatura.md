# Apple account and iPhone signing

For the game to run on a real iPhone and go to TestFlight, it must be signed with your
**Apple team**. Forja generates the Xcode project and signs it on its own; you only connect the account once.
It takes about 15 minutes.

## What you need
- An **Apple Developer Program** account (paid, yearly). If you already publish games on the App Store, you have one.
- Xcode installed (Forja checks it in **Prepare your computer**).

## 1. Connect the account in Xcode
1. Open **Xcode › Settings › Accounts**.
2. Click **+** › **Apple ID** and sign in with the Apple Developer account.
3. Select the team and check that **Role: Admin** or **App Manager** shows up.

## 2. Find the Team ID
1. Go to [developer.apple.com/account](https://developer.apple.com/account) › **Membership details**.
2. Copy the **Team ID** (10 letters and numbers, like `AB12CD34EF`).
3. In Forja: **Project settings › Signing › iPhone › Apple team** and paste the Team ID.
   It isn't a secret; it's kept in `forja.json`.

## 3. Prepare the iPhone (only to run straight from the Mac)
1. Connect the iPhone to the Mac with the cable and tap **Trust** on the iPhone.
2. On the iPhone: **Settings › Privacy & Security › Developer Mode › on**. The iPhone restarts;
   confirm turning it on.
3. The first time Forja installs, Xcode registers the device in your team automatically.

## 4. Create the app in App Store Connect (for TestFlight)
1. Go to [App Store Connect](https://appstoreconnect.apple.com) › **Apps** › **+** › **New App**.
2. iOS platform, game name, language, and the **Bundle ID** the same as the project's
   (for example, `com.studio.mygame`). If it doesn't show up in the list, build once with Forja
   (**Build app › iPhone for the store**): Xcode registers the id.
3. In **TestFlight › Internal Testing**, add yourself and your team as testers.

## 5. App Store Connect API key (so Forja can send to TestFlight on its own)
1. In App Store Connect: **Users and Access › Integrations › App Store Connect API › Team Keys**.
2. **Generate API Key**, name "Forja", **App Manager** access.
3. Write down the **Issuer ID** and the **Key ID**, and download the **`.p8`** file. It can only be downloaded
   **once**: keep it in a folder outside the project, with a backup copy.
4. In Forja: **Project settings › Signing › iPhone › TestFlight upload**: choose the
   `.p8` and paste the two ids. The `.p8` path stays only on this computer (`~/.forja/signing/`),
   never in `forja.json`, and the file stays outside the game folder.

## Got an error?
- "No signing certificate" or "No account": do step 1 again and open Xcode once.
- "Device not registered": connect the iPhone with the cable, confirm Trust and Developer Mode, and build again.
- TestFlight upload rejected because of a repeated version: raise the build number in **Project settings**.
