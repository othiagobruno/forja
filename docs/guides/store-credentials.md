# Store credentials: Google Play and App Store Connect

Forja publishes to the stores through their official APIs (`docs/ROADMAP.md`, "Store publishing"). To do that it
needs one key for each store. **Only you can create them**, on the store sites. You do it once, and then Forja
keeps them safe and refers to them only by name.

## Where the secret goes
- `forja store login ...` reads the key file once and saves the secret:
  - on a Mac, in the **macOS Keychain** (item "Forja store: <name>");
  - elsewhere, in `~/.forja/credentials/<name>.secret`, readable only by you (mode 600, folder 700).
- What is not secret (kind, service account e-mail, key id, issuer id) goes to `~/.forja/credentials/<name>.json`.
  Forja uses it to sign the requests. After saving, it never shows the key id, the issuer id or the key file path
  again; only the service account e-mail can show.
- The game project, `forja.json`, `store/store.json`, the MCP, the editor Console and the logs only ever see the
  **name**, for example `google` or `apple`.
- After the login works, you may delete the downloaded key file, or keep it in a safe place outside the game
  folder (a password manager is a good place). **Never put it in the game folder:** that folder goes to GitHub.
- Nothing reaches a store without you approving that action. Checking a credential is a read-only call.

## Google Play: service account JSON

The Google Play Developer API uses a *service account*: a robot user with its own key.

1. **Create the app in Play Console first** (Create app). The API cannot create it.
2. In **Google Cloud Console** (console.cloud.google.com), pick or create a project.
   - **APIs & Services > Library**: turn on **Google Play Android Developer API**.
3. **IAM & Admin > Service accounts > Create service account**.
   - The name can be anything, for example `forja-publisher`.
   - Leave the roles empty: access is given in Play Console, not in Google Cloud.
4. Open the new service account, go to **Keys > Add key > Create new key > JSON**. A `.json` file downloads.
   It is the only copy of the key.
5. In **Play Console > Users and permissions > Invite new users**:
   - paste the service account e-mail (`...@<project>.iam.gserviceaccount.com`);
   - under **App permissions**, add your game and allow at least: *Release to production, exclude devices, and use
     Play App Signing*, *Release apps to testing tracks*, and *Manage store presence*;
   - click **Invite user**. Access can take a few minutes, sometimes longer, to start working.
6. On your computer:

       forja store login google --json ~/Downloads/<file>.json

   Forja checks that the file is a service account key and asks Google for an access token. Use `--name <name>` to
   keep more than one account. The default name is `google`.

## App Store Connect: API key (.p8)

1. **Create the app in App Store Connect first** (Apps > + > New App, with the bundle id). The API cannot create it.
2. **App Store Connect > Users and Access > Integrations > App Store Connect API**.
   - On the first visit, an Account Holder must click **Request Access**.
3. In **Team Keys**, click **+** (Generate API Key). Give it a name, for example `Forja`, and the **App Manager**
   access.
4. Click **Download API Key**. The `AuthKey_<KEYID>.p8` file **can be downloaded only once**.
   - The **Key ID** is in the key's row.
   - The **Issuer ID** is at the top of the page.
5. On your computer:

       forja store login apple --key ~/Downloads/AuthKey_<KEYID>.p8 --key-id <KEYID> --issuer <ISSUER-ID>

   Forja checks the key and makes one read-only call (the list of apps). The default name is `apple`.

### Distribution certificate and profile (to sign the iPhone build)
Signing the `.ipa` needs a distribution certificate and an App Store provisioning profile. Forja makes both
through the API. You approve it like any other change to your account:

1. Run `forja store plan apple` (or the MCP `store` plan) before the first iPhone build. While App Store Connect
   has no build yet, the plan shows `signing:certificate` and `signing:profile`.
2. Approve them. Forja makes the private key on this Mac and sends Apple only the certificate request (CSR). The
   key goes to the macOS Keychain, usable only by `codesign`. The profile goes to
   `~/.forja/credentials/profiles/<bundle id>.mobileprovision`.
3. The key needs access to certificates. Apple's API pages do not say which role that takes; **Admin** has it. If
   the plan shows no `signing:` actions, or Apple answers 403, use an Admin key for this step, or import a
   certificate you already have (below).

Apple allows only a few distribution certificates per account. If creation fails because of that limit, revoke an
old one in **Certificates, Identifiers & Profiles**, or import yours.

**Import a certificate you already have.** In Keychain Access on the Mac that has it, export the certificate with
its key as a `.p12`, then:

    forja store login apple-cert --p12 ~/Downloads/dist.p12

Type the `.p12` password and press Enter. Like the other passwords, it is read only from the keyboard (stdin). The
certificate is saved as `apple-distribution`. Then delete the `.p12` or keep it outside the game folder.

**Build the `.ipa`.** With both saved, run `forja build ios_release` (or the MCP `build` with `ios_release`). It
signs the app with them and saves `.forja/ios/Game.ipa`. The first time, macOS may ask whether `codesign` can use
the key: choose **Always Allow**. If the certificate or the profile is missing, the build says so before compiling
and tells you which plan action makes it. The `.ipa` goes to Apple only through the plan's `build:upload_ipa`
action, after you approve it.

## Demo account password for App Review

When the game needs a sign-in, Apple's reviewers need a demo account. Save its password as a credential:

    forja store login password --name demo

Type the password and press Enter. Forja reads it only from the keyboard (stdin), never from an argument, so
it does not show in the process list or in the shell history. Then put only the name in
`store/forms/review.json`: `"demo_account_password_credential": "demo"`. Forja sends the password to Apple
with the review details. The plan shows only "(from credential demo)".

## Other commands

    forja store list           # names, kind and service account e-mail; never the key, key id or issuer id
    forja store check google   # read-only check again
    forja store remove google  # delete it from the Keychain and from ~/.forja/credentials

## When the check fails
- **Google "invalid_grant":** the key was deleted in Google Cloud, or the computer clock is wrong.
- **Google works, but later the app is "not found" or "permission denied":** the service account was not invited
  in Play Console, or it has no permission for that app.
- **Apple 401:** wrong Key ID or Issuer ID, or the key was revoked.
- **Apple 403:** the key's access is too low. Use App Manager.
- The credential stays saved even when the check fails, so you can fix it on the site and run
  `forja store check <name>`.

## What only the store sites do
Some steps have no API, so you do them on the site:
- creating the app record;
- Apple: App Privacy;
- Google Play: the IARC content rating questionnaire, "Contains ads", target audience and the app access (login)
  details.

`docs/STORE_RULES.md` (Lara) lists them all.
