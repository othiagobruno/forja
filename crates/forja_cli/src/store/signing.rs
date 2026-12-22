//! Assinatura do iPhone pela API do App Store Connect (S3): o certificado de distribuicao e o perfil App Store viram
//! acoes do plano da Apple. Criar certificado muda a conta da pessoa, entao so acontece com a aprovacao dela.
//! - A chave privada nasce aqui (openssl do macOS, numa pasta temporaria 700) e vai para o Keychain como identidade de
//!   assinatura, liberada so para o codesign (cred::save_identity). A Apple recebe so o pedido de certificado (CSR).
//! - Quem ja tem certificado importa o .p12 com `forja store login apple-cert` (senha so pelo stdin).
//! - O perfil (.mobileprovision) nao e segredo: fica em ~/.forja/credentials/profiles/<bundle id>.mobileprovision.
//!
//! A identidade se chama "<credencial>-distribution". Nenhuma chave, senha ou certificado aparece no resultado.
use super::{apple::{Api, enc, rel}, cred::{self, Vault}, jwt};
use base64::Engine;
use serde_json::{Value, json};
use std::{fs, path::{Path, PathBuf}, process::Command};

pub fn identity_name(credential: &str) -> String { format!("{credential}-distribution") }
fn profile_path(v: &Vault, bundle: &str, ext: &str) -> PathBuf { v.dir.join("profiles").join(format!("{bundle}.{ext}")) }
/// O perfil App Store do bundle id, para o build do iPhone assinar o .ipa.
pub fn profile_file(v: &Vault, bundle: &str) -> Option<PathBuf> { Some(profile_path(v, bundle, "mobileprovision")).filter(|p| p.is_file()) }

/// O que a conta da Apple ja tem para assinar.
#[derive(Debug, Default, Clone)]
pub struct State {
    /// Id na Apple do certificado salvo aqui, se ainda vale
    pub cert: Option<String>,
    /// Id do bundle id registrado
    pub bundle: Option<String>,
    /// O perfil salvo aqui esta ativo e usa esse certificado
    pub profile_ok: bool,
}

/// Agora em ISO 8601 (UTC), para comparar com o `expirationDate` da Apple.
pub(crate) fn iso_now() -> String {
    let t = jwt::now() as i64;
    let (days, s) = (t.div_euclid(86400), t.rem_euclid(86400));
    // Data civil a partir dos dias desde 1970 (algoritmo de Howard Hinnant).
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}", s / 3600, s % 3600 / 60, s % 60)
}

/// Le o estado, so lendo: o certificado salvo (pelo numero de serie), o bundle id e o perfil salvo.
pub(super) fn read(a: &Api, v: &Vault, credential: &str, bundle: &str) -> Result<State, String> {
    let mut s = State::default();
    if let Ok(m) = cred::identity(v, &identity_name(credential)) {
        let serial = m["serial"].as_str().unwrap_or("");
        let r = a.get(&format!("/v1/certificates?filter[serialNumber]={}&limit=1", enc(serial)), "read the certificates")?;
        let c = &r["data"][0];
        if let Some(id) = c["id"].as_str() && c["attributes"]["expirationDate"].as_str().is_some_and(|e| e > iso_now().as_str()) { s.cert = Some(id.to_string()); }
    }
    let b = a.get(&format!("/v1/bundleIds?filter[identifier]={}&limit=50", enc(bundle)), "read the bundle ids")?;
    s.bundle = b["data"].as_array().into_iter().flatten().find(|x| x["attributes"]["identifier"] == bundle).and_then(|x| x["id"].as_str()).map(String::from);
    let saved: Option<Value> = fs::read_to_string(profile_path(v, bundle, "json")).ok().and_then(|t| serde_json::from_str(&t).ok());
    if let (Some(cert), Some(p), Some(_)) = (&s.cert, saved, profile_file(v, bundle)) && p["certificate_id"] == cert.as_str() {
        let id = p["id"].as_str().unwrap_or("");
        s.profile_ok = a.get(&format!("/v1/profiles/{}", enc(id)), "read the profile").is_ok_and(|r| r["data"]["attributes"]["profileState"] == "ACTIVE");
    }
    Ok(s)
}

/// As acoes que faltam para assinar o .ipa.
pub(super) fn actions(s: &State, bundle: &str) -> Vec<Value> {
    let mut out = Vec::new();
    if s.cert.is_none() {
        out.push(json!({"id": "signing:certificate", "store": "apple", "area": "build", "public": false, "reaches_store": true,
            "summary": "Create an Apple distribution certificate for this Mac. The private key stays in the macOS Keychain; Apple gets only the request",
            "before": Value::Null, "after": {"certificateType": "DISTRIBUTION"}}));
    }
    if s.bundle.is_some() && (s.cert.is_none() || !s.profile_ok) {
        out.push(json!({"id": "signing:profile", "store": "apple", "area": "build", "public": false, "reaches_store": true,
            "summary": format!("Create the App Store provisioning profile for {bundle}"), "before": Value::Null, "after": {"profileType": "IOS_APP_STORE", "bundle_id": bundle}}));
    }
    out
}

/// Cria o certificado: chave e CSR aqui, certificado na Apple, identidade no Keychain.
pub(super) fn create_certificate(a: &Api, v: &Vault, credential: &str, s: &mut State) -> Result<(), String> {
    let d = cred::private_dir()?;
    let made = (|| -> Result<(String, String), String> {
        let (k, c) = (d.join("key.pem"), d.join("csr.pem"));
        cred::run(cred::openssl().args(["genrsa", "-out"]).arg(&k).arg("2048"), None, "make the signing key")?;
        cred::run(cred::openssl().args(["req", "-new", "-subj", "/CN=Forja Distribution", "-key"]).arg(&k).arg("-out").arg(&c), None, "make the certificate request")?;
        Ok((fs::read_to_string(&k).map_err(|e| e.to_string())?, fs::read_to_string(&c).map_err(|e| e.to_string())?))
    })();
    let _ = fs::remove_dir_all(&d);
    let (key, csr) = made?;
    let r = a.call("POST", "/v1/certificates", Some(&json!({"data": {"type": "certificates", "attributes": {"certificateType": "DISTRIBUTION", "csrContent": csr}}})),
        "create the distribution certificate (Apple allows only a few per account: revoke an old one in Certificates, Identifiers & Profiles, or import yours with forja store login apple-cert)")?;
    let at = &r["data"]["attributes"];
    let id = r["data"]["id"].as_str().ok_or("App Store Connect did not return the certificate id")?.to_string();
    let der = base64::engine::general_purpose::STANDARD.decode(at["certificateContent"].as_str().unwrap_or("")).map_err(|_| "App Store Connect sent a certificate Forja cannot read")?;
    cred::save_identity(v, &identity_name(credential), &key, &der, json!({"serial": at["serialNumber"], "expires": at["expirationDate"], "certificate_id": id, "source": "api"}))?;
    s.cert = Some(id);
    s.profile_ok = false;
    Ok(())
}

/// Cria o perfil App Store do bundle id com o certificado e salva o .mobileprovision.
pub(super) fn create_profile(a: &Api, v: &Vault, bundle: &str, s: &mut State) -> Result<(), String> {
    let cert = s.cert.clone().ok_or("there is no distribution certificate yet: approve signing:certificate too")?;
    let bid = s.bundle.clone().ok_or_else(|| format!("{bundle} is not registered in Certificates, Identifiers & Profiles"))?;
    // O nome do perfil e unico na conta: leva a data.
    let name = format!("Forja {bundle} {}", &iso_now()[..10]);
    let r = a.call("POST", "/v1/profiles", Some(&json!({"data": {"type": "profiles", "attributes": {"name": name, "profileType": "IOS_APP_STORE"},
        "relationships": {"bundleId": rel("bundleIds", &bid), "certificates": {"data": [{"type": "certificates", "id": cert}]}}}})), "create the App Store profile")?;
    let id = r["data"]["id"].as_str().ok_or("App Store Connect did not return the profile id")?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(r["data"]["attributes"]["profileContent"].as_str().unwrap_or("")).map_err(|_| "App Store Connect sent a profile Forja cannot read")?;
    let dir = v.dir.join("profiles");
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    fs::write(profile_path(v, bundle, "mobileprovision"), bytes).map_err(|e| e.to_string())?;
    fs::write(profile_path(v, bundle, "json"), json!({"id": id, "certificate_id": cert, "name": name}).to_string()).map_err(|e| e.to_string())?;
    s.profile_ok = true;
    Ok(())
}

/// O que o build do iPhone precisa para assinar o .ipa: o certificado salvo e o perfil App Store do bundle id.
pub struct Ready { v: Vault, name: String, file_key: bool, cert: Vec<u8>, profile: PathBuf }

/// Confere, sem falar com a Apple, se da para assinar. Sem: a lista do que falta com o conserto (como o doctor).
pub fn ready(v: &Vault, credential: &str, bundle: &str) -> Result<Ready, Vec<Value>> {
    let issue = |id: &str, label: &str, detail: String, fix: &str| json!({"id": id, "label": label, "detail": detail, "fix": fix});
    if credential.is_empty() {
        return Err(vec![issue("store_no_credential", "App Store credential", "no App Store credential name in store/store.json (credential.apple)".into(),
            "Save the App Store API key with forja store login apple and write its name in credential.apple")]);
    }
    let name = identity_name(credential);
    let m = cred::identity(v, &name);
    let profile = profile_file(v, bundle);
    let mut out = Vec::new();
    if m.is_err() {
        out.push(issue("signing_certificate", "Distribution certificate", format!("no distribution certificate saved for '{credential}'"),
            "Run forja store plan apple and approve signing:certificate (Apple makes it for your account), or import yours with forja store login apple-cert"));
    }
    if profile.is_none() {
        out.push(issue("signing_profile", "App Store profile", format!("no App Store profile saved for {bundle}"), "Run forja store plan apple and approve signing:profile"));
    }
    let (Ok(m), Some(profile)) = (m, profile) else { return Err(out) };
    let cert = base64::engine::general_purpose::STANDARD.decode(m["certificate"].as_str().unwrap_or("")).unwrap_or_default();
    if cert.is_empty() { return Err(vec![issue("signing_certificate", "Distribution certificate", format!("the certificate saved as '{name}' is damaged"), "Import it again with forja store login apple-cert")]); }
    Ok(Ready { v: v.clone(), name, file_key: m["storage"] == "file", cert, profile })
}

impl Ready {
    /// Whether the App Store profile gives the app this permission. `sign` copies what the profile has: nothing else says that one is missing.
    pub fn allows(&self, permission: &str) -> bool {
        let key = format!("<key>{permission}</key>");
        fs::read(&self.profile).unwrap_or_default().windows(key.len()).any(|w| w == key.as_bytes())
    }

    /// Poe o perfil no app e assina com o codesign: entitlements do perfil, identidade pelo SHA-1 do certificado.
    /// Chave no Keychain da pessoa: o codesign acha sozinho (o macOS pode pedir licenca na 1a vez). Chave em arquivo:
    /// vai para um keychain temporario, fora da lista de busca, apagado no fim.
    pub fn sign(&self, app: &Path, bundle: &str) -> Result<(), String> {
        let d = cred::private_dir()?;
        let kc = d.join("sign.keychain-db");
        let r = (|| -> Result<(), String> {
            let ent = entitlements(&self.profile, bundle, &self.cert, &d)?;
            fs::copy(&self.profile, app.join("embedded.mobileprovision")).map_err(|e| format!("embedded.mobileprovision: {e}"))?;
            let sha: String = ring::digest::digest(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY, &self.cert).as_ref().iter().map(|b| format!("{b:02X}")).collect();
            let mut c = Command::new("codesign");
            c.args(["--force", "--sign", &sha]);
            if self.file_key { temp_keychain(&self.v, &self.name, &self.cert, &d, &kc)?; c.arg("--keychain").arg(&kc); }
            // What is inside comes first (the phone services, crate::iphone), without entitlements: they are the app's. The app's signature covers it.
            let inside: Vec<PathBuf> = fs::read_dir(app.join("Frameworks")).into_iter().flatten().flatten().map(|e| e.path()).collect();
            if !inside.is_empty() {
                let mut c = Command::new("codesign");
                c.args(["--force", "--sign", &sha]);
                if self.file_key { c.arg("--keychain").arg(&kc); }
                cred::run(c.args(&inside), None, "sign what goes inside the app (codesign)")?;
            }
            cred::run(c.args(["--generate-entitlement-der", "--entitlements"]).arg(&ent).arg(app), None, "sign the app (codesign)")?;
            cred::run(Command::new("codesign").args(["--verify", "--strict", "--deep"]).arg(app), None, "check the app signature").map(|_| ())
        })();
        if kc.exists() { let _ = Command::new("security").arg("delete-keychain").arg(&kc).output(); }
        let _ = fs::remove_dir_all(&d);
        r
    }
}

/// Keychain so para esta assinatura, com senha aleatoria entregue pelo stdin. `security -i` nao poe o keychain na
/// lista de busca; o codesign recebe o caminho com --keychain.
fn temp_keychain(v: &Vault, name: &str, cert: &[u8], d: &Path, kc: &Path) -> Result<(), String> {
    let mut b = [0u8; 16];
    ring::rand::SecureRandom::fill(&ring::rand::SystemRandom::new(), &mut b).map_err(|_| "no random numbers")?;
    let pw: String = b.iter().map(|x| format!("{x:02x}")).collect();
    let (k, c) = (d.join("key.pem"), d.join("cert.cer"));
    let i = |cmd: String, what: &str| cred::run(Command::new("security").arg("-i"), Some(&cmd), what);
    i(format!("create-keychain -p {pw} \"{}\"", kc.display()), "make a temporary keychain")?;
    fs::write(&k, cred::identity_key(v, name)?).map_err(|e| e.to_string())?;
    fs::write(&c, cert).map_err(|e| e.to_string())?;
    let imported = cred::run(Command::new("security").arg("import").arg(&k).arg("-k").arg(kc).args(["-t", "priv", "-f", "openssl", "-T", "/usr/bin/codesign"]), None, "put the signing key in the temporary keychain");
    let _ = fs::remove_file(&k);
    imported?;
    cred::run(Command::new("security").arg("import").arg(&c).arg("-k").arg(kc).args(["-t", "cert", "-f", "x509"]), None, "put the certificate in the temporary keychain")?;
    // Sem a lista de particao, o macOS abre uma janela pedindo licenca para o codesign usar a chave.
    i(format!("set-key-partition-list -S apple-tool:,apple: -s -k {pw} \"{}\"", kc.display()), "let codesign use the temporary keychain").map(|_| ())
}

/// Entitlements do perfil, conferidos: perfil App Store (sem get-task-allow), do bundle id, valido e feito com este
/// certificado. O grupo de keychain curinga (TIME.*) vira o do app, como o Xcode faz.
fn entitlements(profile: &Path, bundle: &str, cert: &[u8], d: &Path) -> Result<PathBuf, String> {
    let again = "run forja store plan apple and approve signing:profile";
    let bytes = fs::read(profile).map_err(|e| format!("could not read the App Store profile: {e}"))?;
    let at = |pat: &[u8]| bytes.windows(pat.len()).position(|w| w == pat);
    // O .mobileprovision e o plist dentro de uma assinatura CMS da Apple: o texto do plist fica inteiro no arquivo.
    let (Some(a), Some(b)) = (at(b"<?xml"), at(b"</plist>")) else { return Err(format!("the App Store profile is damaged: {again}")) };
    let pl = d.join("profile.plist");
    fs::write(&pl, &bytes[a..b + 8]).map_err(|e| e.to_string())?;
    let read = |file: &Path, key: &str, fmt: &str| cred::run(Command::new("plutil").args(["-extract", key, fmt, "-o", "-"]).arg(file), None, "read the App Store profile")
        .map(|o| String::from_utf8_lossy(&o).trim().to_string());
    let expires = read(&pl, "ExpirationDate", "raw")?;
    if expires.as_str() < iso_now().as_str() { return Err(format!("the App Store profile expired on {}: {again}", &expires[..expires.len().min(10)])); }
    let certs: String = read(&pl, "DeveloperCertificates", "xml1")?.split_whitespace().collect();
    if !certs.contains(&base64::engine::general_purpose::STANDARD.encode(cert)) { return Err(format!("the App Store profile was made for another certificate: {again}")); }
    let ent = d.join("entitlements.plist");
    cred::run(Command::new("plutil").args(["-extract", "Entitlements", "xml1", "-o"]).arg(&ent).arg(&pl), None, "read the App Store profile")?;
    let app_id = read(&ent, "application-identifier", "raw")?;
    // O prefixo e o id do time na Apple: nao aparece na mensagem.
    let for_bundle = app_id.split_once('.').map_or("", |x| x.1);
    if for_bundle != bundle { return Err(format!("the App Store profile is for {for_bundle}, not {bundle}: {again}")); }
    if read(&ent, "get-task-allow", "raw").is_ok_and(|x| x == "true") { return Err(format!("this is a development profile, not an App Store one: {again}")); }
    if read(&ent, "keychain-access-groups", "json").is_ok() {
        cred::run(Command::new("plutil").args(["-replace", "keychain-access-groups", "-json", &json!([app_id]).to_string()]).arg(&ent), None, "write the entitlements")?;
    }
    Ok(ent)
}

#[cfg(test)]
mod tests {
    use crate::store::cred::{self, tests::vault};
    use base64::Engine;
    use serde_json::json;
    use std::{fs, process::Command};

    /// Perfil falso no formato do da Apple: o plist no meio de bytes binarios (a assinatura CMS).
    fn profile(cert: &[u8], app_id: &str, expires: &str) -> Vec<u8> {
        let b = base64::engine::general_purpose::STANDARD.encode(cert);
        let p = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><plist version=\"1.0\"><dict><key>ExpirationDate</key><date>{expires}</date>\
            <key>DeveloperCertificates</key><array><data>{b}</data></array><key>Entitlements</key><dict><key>application-identifier</key><string>{app_id}</string>\
            <key>get-task-allow</key><false/><key>beta-reports-active</key><true/><key>keychain-access-groups</key><array><string>ABCDE12345.*</string></array></dict></dict></plist>");
        [&[0x30u8, 0x80, 0x06, 0x09][..], p.as_bytes(), &[0u8, 0xa0, 0x82][..]].concat()
    }

    /// Assina um app de mentira com um certificado de teste descartavel (chave em arquivo, keychain temporario):
    /// perfil dentro, entitlements do perfil com o grupo do app, assinatura que o codesign aceita. O keychain
    /// temporario nao entra na lista de busca e some no fim; erros nao mostram o id do time.
    #[test]
    #[cfg(target_os = "macos")]
    fn sign_app_with_saved_certificate_and_profile() {
        let list = || String::from_utf8(Command::new("security").args(["list-keychains", "-d", "user"]).output().unwrap().stdout).unwrap();
        let before = list();
        let v = vault("ipa-sign", "http://127.0.0.1:9");
        let d = v.dir.join("work");
        fs::create_dir_all(&d).unwrap();
        assert_eq!(super::ready(&v, "", "com.test.game").err().unwrap()[0]["id"], "store_no_credential");
        let ids: Vec<_> = super::ready(&v, "asc", "com.test.game").err().unwrap().iter().map(|i| i["id"].clone()).collect();
        assert_eq!(ids, ["signing_certificate", "signing_profile"]);

        fs::write(d.join("c.cnf"), "[req]\ndistinguished_name=dn\nprompt=no\n[dn]\nCN=Forja Test Distribution\n[ext]\nkeyUsage=critical,digitalSignature\nextendedKeyUsage=critical,codeSigning\nbasicConstraints=critical,CA:false\n").unwrap();
        cred::run(cred::openssl().args(["genrsa", "-out"]).arg(d.join("k.pem")).arg("2048"), None, "key").unwrap();
        let der = cred::run(cred::openssl().args(["req", "-x509", "-new", "-days", "2", "-extensions", "ext", "-outform", "DER", "-config"]).arg(d.join("c.cnf")).arg("-key").arg(d.join("k.pem")), None, "cert").unwrap();
        cred::save_identity(&v, "asc-distribution", &fs::read_to_string(d.join("k.pem")).unwrap(), &der, json!({"serial": "1"})).unwrap();
        fs::create_dir_all(v.dir.join("profiles")).unwrap();
        let prof = v.dir.join("profiles/com.test.game.mobileprovision");
        fs::write(&prof, profile(&der, "ABCDE12345.com.test.game", "2999-01-01T00:00:00Z")).unwrap();

        let app = d.join("Payload/Game.app");
        fs::create_dir_all(&app).unwrap();
        fs::copy("/usr/bin/true", app.join("Game")).unwrap();
        fs::write(app.join("Info.plist"), "<?xml version=\"1.0\" encoding=\"UTF-8\"?><plist version=\"1.0\"><dict><key>CFBundleExecutable</key><string>Game</string>\
            <key>CFBundleIdentifier</key><string>com.test.game</string><key>CFBundlePackageType</key><string>APPL</string></dict></plist>").unwrap();
        // The phone services, a framework inside the app (crate::iphone).
        let inside = app.join("Frameworks/ForjaNative.framework");
        fs::create_dir_all(&inside).unwrap();
        fs::copy("/usr/bin/true", inside.join("ForjaNative")).unwrap();
        fs::write(inside.join("Info.plist"), "<?xml version=\"1.0\" encoding=\"UTF-8\"?><plist version=\"1.0\"><dict><key>CFBundleExecutable</key><string>ForjaNative</string>\
            <key>CFBundleIdentifier</key><string>com.forja.native</string><key>CFBundlePackageType</key><string>FMWK</string></dict></plist>").unwrap();
        let r = super::ready(&v, "asc", "com.test.game").unwrap();
        assert!(r.allows("beta-reports-active") && !r.allows(crate::iphone::APPLE_SIGN_IN));
        r.sign(&app, "com.test.game").unwrap();
        assert!(app.join("embedded.mobileprovision").is_file() && app.join("_CodeSignature/CodeResources").is_file());
        let ent = String::from_utf8_lossy(&Command::new("codesign").args(["-d", "--entitlements", "-", "--xml"]).arg(&app).output().unwrap().stdout).to_string();
        assert!(ent.contains("ABCDE12345.com.test.game") && !ent.contains("ABCDE12345.*") && ent.contains("beta-reports-active"), "{ent}");
        let info = String::from_utf8_lossy(&Command::new("codesign").args(["-dvv"]).arg(&app).output().unwrap().stderr).to_string();
        assert!(info.contains("Authority=Forja Test Distribution"), "{info}");
        // The one inside has the same signature and none of the app's permissions.
        let (info, ent) = (Command::new("codesign").arg("-dvv").arg(&inside).output().unwrap().stderr, Command::new("codesign").args(["-d", "--entitlements", "-", "--xml"]).arg(&inside).output().unwrap().stdout);
        assert!(String::from_utf8_lossy(&info).contains("Authority=Forja Test Distribution") && !String::from_utf8_lossy(&ent).contains("ABCDE12345"));

        // Perfil de outro app, vencido ou de outro certificado: erro com o conserto, sem o id do time.
        fs::write(&prof, profile(&der, "ABCDE12345.com.other.game", "2999-01-01T00:00:00Z")).unwrap();
        let e = r.sign(&app, "com.test.game").unwrap_err();
        assert!(e.contains("is for com.other.game, not com.test.game") && e.contains("signing:profile") && !e.contains("ABCDE12345"), "{e}");
        fs::write(&prof, profile(&der, "ABCDE12345.com.test.game", "2020-01-01T00:00:00Z")).unwrap();
        assert!(r.sign(&app, "com.test.game").unwrap_err().contains("expired on 2020-01-01"));
        fs::write(&prof, profile(b"other", "ABCDE12345.com.test.game", "2999-01-01T00:00:00Z")).unwrap();
        assert!(r.sign(&app, "com.test.game").unwrap_err().contains("another certificate"));
        assert_eq!(list(), before, "the temporary keychain never joins the search list");
        let _ = fs::remove_dir_all(&v.dir);
    }

    #[test]
    fn iso_now_looks_like_apple_dates() {
        let n = super::iso_now();
        assert_eq!((n.len(), &n[4..5], &n[10..11]), (19, "-", "T"), "{n}");
        assert!(n.as_str() > "2026-01-01T00:00:00" && n.as_str() < "2200-01-01T00:00:00");
    }
}
