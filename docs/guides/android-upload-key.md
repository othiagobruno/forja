# Android upload key (for Google Play)

Google Play only accepts the game package (an **AAB** file) signed with a key of your own, the **upload
key**. You create this key once and use it for every version of the same game. It takes 10 minutes.

> If you already publish games on Play , you may already have an upload key. Use the
> same one **only** if it's the same app (same package id). For a new game, create a new one.

## 1. Create the key
In the Mac Terminal (Java comes with Android Studio):

```bash
mkdir -p ~/ChavesAndroid
keytool -genkeypair -v -keystore ~/AndroidKeys/mygame-upload.jks \
  -keyalg RSA -keysize 2048 -validity 10000 -alias upload
```

- It asks for a **password**: create a strong one and keep it in your password manager.
- Then it asks for name, company and city: you can fill them in with the studio's details.
- Replace `mygame` with the name of the game.

If the Terminal says `keytool` doesn't exist, use the one from Android Studio:
`"/Applications/Android Studio.app/Contents/jbr/Contents/Home/bin/keytool"` instead of `keytool`.

## 2. Keep it safe
- **Never** put the `.jks` file inside the game folder or on GitHub.
- Make a backup copy of the `.jks` (for example, on a USB drive or in a cloud vault).
- Also save in your password manager: the file path, the password and the alias (`upload`).
- Lost the key? With Play App Signing turned on (step 4), you can ask Play support for a new one,
  but it takes days. Better not to lose it.

## 3. Tell Forja
In Forja, in **Project settings › Signing › Android**, choose the `.jks` file and enter
the alias and the password. Forja:
- saves the password in the **macOS Keychain** (the Keychain Access app), never in the project;
- saves the file path and the alias only on this computer, in `~/.forja/signing/`, and not in
  `forja.json` (which goes to GitHub). Anyone working on another Mac enters the key on their own Mac;
- refuses a `.jks` that is inside the game folder.

From the Terminal, in the game folder, you get the same result:

```bash
forja signing --keystore ~/AndroidKeys/mygame-upload.jks --alias upload
security add-generic-password -s forja-android -a com.studio.mygame -w
```

The second command asks for the password (replace `com.studio.mygame` with the game's package id); nothing
stays in the Terminal history. `forja signing` with nothing after it shows what's still missing.

## 4. Create the app on Google Play (first time)
1. Go to [Play Console](https://play.google.com/console) › **Create app**. Use the same package id
   as the project (for example, `com.studio.mygame`).
2. Leave **Play App Signing** turned on (it's the default). Google keeps the final key;
   yours is only the upload key.
3. In **Testing › Internal testing**, create a release and upload the first AAB built by Forja
   (**Build app › Android for the store (AAB)**, or `forja build android_release` in the Terminal).
   Forja builds the `.aab` file but doesn't upload it: the first upload is always done by hand on the website.
4. In **Testers**, add your email and your team's. Open the test link on the phone and install.

## 5. Note it for later (sign in with Google, Stage 4)
Sign in with Google will ask for the key's **SHA-1**. To see it:

```bash
keytool -list -v -keystore ~/AndroidKeys/mygame-upload.jks -alias upload
```

On Play, the SHA-1 of the final key is in **Setup › App integrity › App signing**.
