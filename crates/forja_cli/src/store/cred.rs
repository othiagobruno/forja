//! Credenciais das lojas (S1), guardadas por nome.
//! - Google Play: a chave privada da conta de servico (o JSON que o Google entrega). Fica so a chave; o e-mail da
//!   conta e o endereco do token vao para os dados sem segredo.
//! - Apple: a chave .p8 da API do App Store Connect, com o key id e o issuer id.
//!
//! Onde fica o segredo: no Mac, no Keychain (servico "forja-store", conta = nome), entregue ao `security` pelo stdin
//! (nunca em argumento, que aparece na lista de processos). Fora do Mac, ou com FORJA_CREDENTIALS=file, em
//! ~/.forja/credentials/<nome>.secret com modo 600 (pasta 700). Os dados sem segredo ficam em <nome>.json, na mesma pasta.
//! Nada que sai daqui (resultado, erro, Console, log) leva o segredo: so o nome, o tipo e o e-mail ou o key id.
use super::{http, jwt};
use base64::Engine;
use serde_json::{Value, json};
use std::{fs, io::Write, path::{Path, PathBuf}, process::{Command, Stdio}};

const SERVICE: &str = "forja-store";
const GOOGLE_SCOPE: &str = "https://www.googleapis.com/auth/androidpublisher";
const GOOGLE_TOKEN: &str = "https://oauth2.googleapis.com/token";

/// Onde as credenciais moram e com quem as lojas falam. `from_env` no uso normal; os testes montam um com pasta
/// propria, sem Keychain e com o servidor falso.
#[derive(Clone, Debug)]
pub struct Vault { pub dir: PathBuf, pub keychain: bool, pub apple_api: String, pub play_api: String }
impl Vault {
    pub fn from_env() -> Vault {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
        Vault {
            dir: std::env::var_os("FORJA_CREDENTIALS_DIR").map(PathBuf::from).unwrap_or_else(|| home.join(".forja/credentials")),
            keychain: cfg!(target_os = "macos") && std::env::var("FORJA_CREDENTIALS").as_deref() != Ok("file"),
            apple_api: std::env::var("FORJA_ASC_API").unwrap_or_else(|_| "https://api.appstoreconnect.apple.com".into()),
            play_api: std::env::var("FORJA_PLAY_API").unwrap_or_else(|_| "https://androidpublisher.googleapis.com".into()),
        }
    }
    fn meta_path(&self, name: &str) -> PathBuf { self.dir.join(format!("{name}.json")) }
    fn secret_path(&self, name: &str) -> PathBuf { self.dir.join(format!("{name}.secret")) }
}

fn valid(name: &str) -> Result<(), String> {
    let ok = !name.is_empty() && name.len() <= 40 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if ok { Ok(()) } else { Err(format!("invalid credential name '{name}': use letters, numbers, - and _ (up to 40)")) }
}

/// Pasta 700 e arquivo 600 (so a pessoa le), gravado de uma vez.
fn write_private(v: &Vault, path: &Path, text: &str) -> Result<(), String> {
    fs::create_dir_all(&v.dir).map_err(|e| format!("{}: {e}", v.dir.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        fs::set_permissions(&v.dir, fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("tmp");
        let mut f = fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&tmp).map_err(|e| e.to_string())?;
        f.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        drop(f);
        fs::rename(&tmp, path).map_err(|e| e.to_string())
    }
    #[cfg(not(unix))]
    { fs::write(path, text).map_err(|e| e.to_string()) }
}

fn save_secret(v: &Vault, name: &str, secret: &str) -> Result<&'static str, String> {
    if !v.keychain { write_private(v, &v.secret_path(name), secret)?; return Ok("file"); }
    // `security -i` le os comandos do stdin: o segredo nao aparece na lista de processos. Vai em base64 para nao
    // precisar escapar aspas e quebras de linha.
    let b = base64::engine::general_purpose::STANDARD.encode(secret);
    let mut c = Command::new("security").arg("-i").stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn()
        .map_err(|e| format!("could not open the macOS Keychain: {e}"))?;
    c.stdin.take().ok_or("no stdin")?.write_all(format!("add-generic-password -U -a {name} -s {SERVICE} -l \"Forja store: {name}\" -w \"{b}\"\n").as_bytes())
        .map_err(|e| e.to_string())?;
    let o = c.wait_with_output().map_err(|e| e.to_string())?;
    let err = String::from_utf8_lossy(&o.stderr).trim().to_string();
    if !o.status.success() || !err.is_empty() { return Err(format!("the macOS Keychain refused to save it ({})", if err.is_empty() { "no reason given".into() } else { err })); }
    let _ = fs::remove_file(v.secret_path(name));
    Ok("keychain")
}

/// O segredo, so para assinar aqui dentro. Nunca vai para o resultado.
fn read_secret(v: &Vault, name: &str, storage: &str) -> Result<String, String> {
    if storage != "keychain" {
        return fs::read_to_string(v.secret_path(name)).map_err(|_| format!("the secret of credential '{name}' is missing; run forja store login again"));
    }
    let o = Command::new("security").args(["find-generic-password", "-a", name, "-s", SERVICE, "-w"]).stdin(Stdio::null()).output()
        .map_err(|e| format!("could not open the macOS Keychain: {e}"))?;
    if !o.status.success() { return Err(format!("credential '{name}' is not in the macOS Keychain; run forja store login again")); }
    let b = base64::engine::general_purpose::STANDARD.decode(String::from_utf8_lossy(&o.stdout).trim()).map_err(|_| format!("the Keychain item of '{name}' is damaged"))?;
    String::from_utf8(b).map_err(|_| format!("the Keychain item of '{name}' is damaged"))
}

fn meta(v: &Vault, name: &str) -> Result<Value, String> {
    valid(name)?;
    let t = fs::read_to_string(v.meta_path(name)).map_err(|_| format!("no credential named '{name}'. Save one with: forja store login google|apple --name {name}"))?;
    serde_json::from_str(&t).map_err(|_| format!("the data of credential '{name}' is damaged; run forja store login again"))
}

fn save(v: &Vault, name: &str, secret: &str, mut m: Value) -> Result<Value, String> {
    let storage = save_secret(v, name, secret)?;
    m["name"] = json!(name);
    m["storage"] = json!(storage);
    m["saved"] = json!(jwt::now());
    write_private(v, &v.meta_path(name), &serde_json::to_string_pretty(&m).map_err(|e| e.to_string())?)?;
    Ok(m)
}

/// O que pode aparecer de uma credencial (regra 1 do docs/DESIGN_PUBLISH.md): nome, tipo, onde esta e o e-mail da
/// conta de servico. Nunca a chave, o caminho do arquivo, o key id, o issuer id ou o token.
fn public(m: &Value) -> Value {
    let mut o = json!({"name": m["name"], "kind": m["kind"], "storage": m["storage"]});
    for k in ["account", "project_id"] { if !m[k].is_null() { o[k] = m[k].clone(); } }
    o
}

/// Salva a conta de servico do Google (JSON) com o nome dado e confere com o servidor de token do Google.
pub fn login_google(v: &Vault, name: &str, file: &Path) -> Result<Value, String> {
    valid(name)?;
    let t = fs::read_to_string(file).map_err(|_| format!("could not read {}", file.display()))?;
    let j: Value = serde_json::from_str(&t).map_err(|_| format!("{} is not a JSON file", file.display()))?;
    if j["type"] != "service_account" { return Err("this JSON is not a Google service account key (type must be service_account). See docs/guides/store-credentials.md".into()); }
    let (Some(email), Some(key)) = (j["client_email"].as_str(), j["private_key"].as_str()) else { return Err("the JSON has no client_email or private_key".into()) };
    jwt::check_rsa(&jwt::pem_der(key)?)?;
    let token_uri = j["token_uri"].as_str().unwrap_or(GOOGLE_TOKEN);
    save(v, name, key, json!({"kind": "google", "account": email, "project_id": j["project_id"], "token_uri": token_uri}))?;
    check(v, name)
}

/// Salva a chave .p8 da Apple com o key id e o issuer id e confere com uma leitura da API.
pub fn login_apple(v: &Vault, name: &str, file: &Path, key_id: &str, issuer: &str) -> Result<Value, String> {
    valid(name)?;
    if key_id.len() != 10 || !key_id.chars().all(|c| c.is_ascii_alphanumeric()) { return Err(format!("key id '{key_id}' should have 10 letters and numbers, like 2X9R4HXF34")); }
    if issuer.len() != 36 || issuer.matches('-').count() != 4 { return Err(format!("issuer id '{issuer}' should look like 57246542-96fe-1a63-e053-0824d011072a")); }
    let t = fs::read_to_string(file).map_err(|_| format!("could not read {}", file.display()))?;
    jwt::check_ec(&jwt::pem_der(&t)?)?;
    save(v, name, &t, json!({"kind": "apple", "key_id": key_id, "issuer": issuer}))?;
    check(v, name)
}

/// Salva um segredo simples por nome, como a senha da conta de demonstracao que a revisao da Apple usa
/// (store/forms/review.json guarda so o nome). A senha chega pelo stdin, nunca em argumento.
pub fn login_password(v: &Vault, name: &str, password: &str) -> Result<Value, String> {
    valid(name)?;
    if password.is_empty() { return Err("the password is empty: type it and press Enter".into()); }
    let m = save(v, name, password, json!({"kind": "password"}))?;
    Ok(json!({"ok": true, "name": name, "kind": "password", "storage": m["storage"]}))
}

/// A senha salva, so para mandar a loja (dados da revisao). Nunca vai para o resultado.
pub(crate) fn password(v: &Vault, name: &str) -> Result<String, String> {
    let m = meta(v, name)?;
    if m["kind"] != "password" { return Err(format!("credential '{name}' is not a password")); }
    read_secret(v, name, m["storage"].as_str().unwrap_or("file"))
}

/// openssl do proprio macOS (LibreSSL): a chave sai em PKCS#1, o formato que o `security import -f openssl` aceita.
pub(crate) fn openssl() -> Command { Command::new(if cfg!(target_os = "macos") { "/usr/bin/openssl" } else { "openssl" }) }

/// Roda um comando e devolve a saida; o erro diz o que se tentava fazer, sem repetir argumentos.
pub(crate) fn run(c: &mut Command, input: Option<&str>, what: &str) -> Result<Vec<u8>, String> {
    let mut ch = c.stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
        .map_err(|e| format!("could not {what}: {e}"))?;
    if let Some(i) = input { ch.stdin.take().ok_or("no stdin")?.write_all(format!("{i}\n").as_bytes()).map_err(|e| e.to_string())?; }
    let o = ch.wait_with_output().map_err(|e| e.to_string())?;
    if o.status.success() { Ok(o.stdout) } else { Err(format!("could not {what} ({})", String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or("no reason given").trim())) }
}

/// Pasta temporaria so da pessoa (700), para a chave existir em arquivo o minimo de tempo. Quem chama apaga.
pub(crate) fn private_dir() -> Result<PathBuf, String> {
    let d = std::env::temp_dir().join(format!("forja-sign-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|x| x.as_nanos()).unwrap_or(0)));
    fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&d, fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?; }
    Ok(d)
}

/// Guarda o certificado de distribuicao da Apple com a chave privada. No Mac, chave e certificado vao para o Keychain
/// como identidade de assinatura, liberada so para o codesign; fora dele (ou FORJA_CREDENTIALS=file), a chave fica
/// em <nome>.secret com modo 600. `m` leva o que nao e segredo (numero de serie, validade, id na Apple).
pub(crate) fn save_identity(v: &Vault, name: &str, key_pem: &str, cert_der: &[u8], mut m: Value) -> Result<Value, String> {
    valid(name)?;
    let storage = if v.keychain {
        let d = private_dir()?;
        let r = (|| -> Result<(), String> {
            let (k, c) = (d.join("key.pem"), d.join("cert.cer"));
            let w = Vault { dir: d.clone(), ..v.clone() };
            write_private(&w, &k, key_pem)?;
            fs::write(&c, cert_der).map_err(|e| e.to_string())?;
            run(Command::new("security").arg("import").arg(&k).args(["-t", "priv", "-f", "openssl", "-T", "/usr/bin/codesign"]), None, "put the signing key in the macOS Keychain")?;
            run(Command::new("security").arg("import").arg(&c).args(["-t", "cert", "-f", "x509"]), None, "put the certificate in the macOS Keychain").map(|_| ())
        })();
        let _ = fs::remove_dir_all(&d);
        r?;
        "keychain-identity"
    } else {
        write_private(v, &v.secret_path(name), key_pem)?;
        "file"
    };
    m["kind"] = json!("certificate");
    m["name"] = json!(name);
    m["storage"] = json!(storage);
    m["saved"] = json!(jwt::now());
    m["certificate"] = json!(base64::engine::general_purpose::STANDARD.encode(cert_der));
    write_private(v, &v.meta_path(name), &serde_json::to_string_pretty(&m).map_err(|e| e.to_string())?)?;
    Ok(m)
}

/// Os dados sem segredo do certificado de distribuicao salvo.
pub(crate) fn identity(v: &Vault, name: &str) -> Result<Value, String> {
    let m = meta(v, name)?;
    if m["kind"] != "certificate" { return Err(format!("credential '{name}' is not a signing certificate")); }
    Ok(m)
}

/// A chave do certificado guardada em arquivo (sem Keychain), so para o build do iPhone assinar num keychain
/// temporario (crate::store::signing). Nunca vai para o resultado.
pub(crate) fn identity_key(v: &Vault, name: &str) -> Result<String, String> {
    let m = identity(v, name)?;
    if m["storage"] != "file" { return Err(format!("the key of '{name}' is in the macOS Keychain")); }
    read_secret(v, name, "file")
}

/// Importa um certificado de distribuicao que a pessoa ja tem (.p12 exportado do Keychain de outro Mac). A senha do
/// .p12 chega pelo stdin e vai para o openssl tambem pelo stdin. Fica com o nome "<credencial>-distribution".
pub fn login_apple_cert(v: &Vault, credential: &str, p12: &Path, password: &str) -> Result<Value, String> {
    let name = format!("{credential}-distribution");
    valid(&name)?;
    if !p12.is_file() { return Err(format!("could not read {}", p12.display())); }
    let d = private_dir()?;
    let r = (|| -> Result<Value, String> {
        let open = "open the .p12 (check the password)";
        run(openssl().args(["pkcs12", "-nocerts", "-nodes", "-passin", "stdin", "-in"]).arg(p12).arg("-out").arg(d.join("k.pem")), Some(password), open)?;
        run(openssl().args(["rsa", "-in"]).arg(d.join("k.pem")).arg("-out").arg(d.join("key.pem")), None, "read the key in the .p12")?;
        run(openssl().args(["pkcs12", "-nokeys", "-clcerts", "-passin", "stdin", "-in"]).arg(p12).arg("-out").arg(d.join("cert.pem")), Some(password), open)?;
        let der = run(openssl().args(["x509", "-outform", "DER", "-in"]).arg(d.join("cert.pem")), None, "read the certificate in the .p12")?;
        let serial = String::from_utf8_lossy(&run(openssl().args(["x509", "-noout", "-serial", "-in"]).arg(d.join("cert.pem")), None, "read the certificate serial number")?)
            .trim().trim_start_matches("serial=").to_string();
        let key = fs::read_to_string(d.join("key.pem")).map_err(|e| e.to_string())?;
        let m = save_identity(v, &name, &key, &der, json!({"serial": serial, "source": "p12"}))?;
        Ok(json!({"ok": true, "name": name, "kind": "certificate", "storage": m["storage"], "next": "The next forja store plan apple checks it with Apple and makes the App Store profile."}))
    })();
    let _ = fs::remove_dir_all(&d);
    r
}

/// Token de acesso do Google Play (OAuth com o JWT da conta de servico). Vale 1 hora.
pub fn google_token(v: &Vault, name: &str) -> Result<String, String> {
    let m = meta(v, name)?;
    if m["kind"] != "google" { return Err(format!("credential '{name}' is not a Google Play one")); }
    let key = jwt::pem_der(&read_secret(v, name, m["storage"].as_str().unwrap_or("file"))?)?;
    let uri = m["token_uri"].as_str().unwrap_or(GOOGLE_TOKEN);
    let now = jwt::now();
    let assertion = jwt::rs256(&json!({"iss": m["account"], "scope": GOOGLE_SCOPE, "aud": uri, "iat": now, "exp": now + 3600}), &key)?;
    let body = format!("grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Ajwt-bearer&assertion={assertion}");
    let (status, r) = http::read(http::agent().post(uri).header("content-type", "application/x-www-form-urlencoded").send(body.as_str()))?;
    match r["access_token"].as_str() {
        Some(t) if status == 200 => Ok(t.to_string()),
        _ => Err(format!("Google refused the service account ({status}): {}. Check that the key is active in Google Cloud",
            r["error_description"].as_str().or(r["error"].as_str()).unwrap_or("no reason given"))),
    }
}

/// JWT da API do App Store Connect: ES256, 20 minutos (o maximo que a Apple aceita), aud appstoreconnect-v1.
pub fn apple_token(v: &Vault, name: &str) -> Result<String, String> {
    let m = meta(v, name)?;
    if m["kind"] != "apple" { return Err(format!("credential '{name}' is not an App Store Connect one")); }
    let key = jwt::pem_der(&read_secret(v, name, m["storage"].as_str().unwrap_or("file"))?)?;
    let now = jwt::now();
    jwt::es256(&json!({"iss": m["issuer"], "iat": now, "exp": now + 1200, "aud": "appstoreconnect-v1"}), m["key_id"].as_str().unwrap_or(""), &key)
}

/// Confere a credencial com uma chamada so de leitura. Google: pede o token de acesso (o acesso a cada app aparece no
/// primeiro `plan`). Apple: le a lista de apps (GET /v1/apps?limit=1).
pub fn check(v: &Vault, name: &str) -> Result<Value, String> {
    let m = meta(v, name)?;
    let mut out = public(&m);
    if m["kind"] == "password" { out["ok"] = json!(true); out["check"] = json!("saved; it is checked when a store uses it"); return Ok(out); }
    if m["kind"] == "certificate" { out["ok"] = json!(true); out["check"] = json!("saved; forja store plan apple checks it with Apple"); return Ok(out); }
    let r = if m["kind"] == "google" {
        google_token(v, name).map(|_| "Google gave an access token for the Play Developer API".to_string())
    } else {
        apple_token(v, name).and_then(|t| {
            let (status, r) = http::read(http::agent().get(format!("{}/v1/apps?limit=1", v.apple_api.trim_end_matches('/'))).header("authorization", format!("Bearer {t}")).call())?;
            match status {
                200 => Ok(format!("App Store Connect answered; apps visible to this key: {}", r["meta"]["paging"]["total"].as_u64().map_or_else(|| r["data"].as_array().map_or(0, Vec::len).to_string(), |n| n.to_string()))),
                401 => Err("App Store Connect refused the key (401): check the key id, the issuer id and that the key was not revoked".into()),
                403 => Err("the key has no access (403): give it the App Manager role in Users and Access > Integrations".into()),
                s => Err(format!("App Store Connect answered {s}: {}", r["errors"][0]["detail"].as_str().unwrap_or("no reason given"))),
            }
        })
    };
    match r {
        Ok(msg) => { out["ok"] = json!(true); out["check"] = json!(msg); }
        Err(e) => { out["ok"] = json!(false); out["error"] = json!(e); out["next"] = json!("The credential is saved. Fix what the error says and run: forja store check"); }
    }
    Ok(out)
}

/// Credenciais salvas: nome, tipo, onde estao e a conta. Sem segredo.
pub fn list(v: &Vault) -> Value {
    let mut all: Vec<Value> = fs::read_dir(&v.dir).into_iter().flatten().flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| fs::read_to_string(e.path()).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok())).map(|m| public(&m)).collect();
    all.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    json!({"ok": true, "credentials": all})
}

/// Apaga a credencial (Keychain e arquivos).
pub fn remove(v: &Vault, name: &str) -> Result<Value, String> {
    let m = meta(v, name)?;
    if m["storage"] == "keychain" { let _ = Command::new("security").args(["delete-generic-password", "-a", name, "-s", SERVICE]).stdout(Stdio::null()).stderr(Stdio::null()).status(); }
    let _ = fs::remove_file(v.secret_path(name));
    fs::remove_file(v.meta_path(name)).map_err(|e| e.to_string())?;
    if m["storage"] == "keychain-identity" {
        return Ok(json!({"ok": true, "removed": name, "note": "The signing certificate and its key stay in the macOS Keychain (Keychain Access > My Certificates). Delete them there if you want."}));
    }
    Ok(json!({"ok": true, "removed": name}))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read};
    use std::net::TcpListener;

    /// Servidor falso das lojas: token do Google e /v1/apps da Apple. Confere o formato do pedido.
    pub(crate) fn fake_store() -> String {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || for s in l.incoming().flatten() {
            std::thread::spawn(move || {
                let mut r = BufReader::new(s.try_clone().unwrap());
                let mut first = String::new();
                if r.read_line(&mut first).is_err() { return; }
                let (mut len, mut auth) = (0usize, String::new());
                loop {
                    let mut h = String::new();
                    if r.read_line(&mut h).unwrap_or(0) == 0 || h == "\r\n" { break; }
                    let l = h.to_lowercase();
                    if let Some(v) = l.strip_prefix("content-length:") { len = v.trim().parse().unwrap_or(0); }
                    if l.starts_with("authorization:") { auth = h.trim().to_string(); }
                }
                let mut body = vec![0; len];
                let _ = r.read_exact(&mut body);
                let body = String::from_utf8_lossy(&body);
                let jwt_ok = |t: &str| t.split('.').count() == 3;
                let (code, out) = if first.starts_with("POST /token") {
                    let a = body.split("assertion=").nth(1).unwrap_or("");
                    if body.contains("grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Ajwt-bearer") && jwt_ok(a) { (200, r#"{"access_token":"tok-123","expires_in":3600}"#) }
                    else { (400, r#"{"error":"invalid_grant","error_description":"bad assertion"}"#) }
                } else if first.starts_with("GET /v1/apps") {
                    if auth.strip_prefix("authorization: Bearer ").or(auth.strip_prefix("Authorization: Bearer ")).is_some_and(jwt_ok) { (200, r#"{"data":[{"id":"1"}],"meta":{"paging":{"total":3}}}"#) }
                    else { (401, r#"{"errors":[{"detail":"no token"}]}"#) }
                } else { (404, "{}") };
                let mut s = s;
                let _ = write!(s, "HTTP/1.1 {code} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{out}", out.len());
            });
        });
        format!("http://127.0.0.1:{port}")
    }

    pub(crate) fn vault(tag: &str, api: &str) -> Vault {
        let dir = std::env::temp_dir().join(format!("forja-cred-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        Vault { dir, keychain: false, apple_api: api.into(), play_api: api.into() }
    }

    fn p8() -> (String, String) {
        let rng = ring::rand::SystemRandom::new();
        let der = ring::signature::EcdsaKeyPair::generate_pkcs8(&ring::signature::ECDSA_P256_SHA256_FIXED_SIGNING, &rng).unwrap();
        let b = base64::engine::general_purpose::STANDARD.encode(der.as_ref());
        (format!("-----BEGIN PRIVATE KEY-----\n{b}\n-----END PRIVATE KEY-----\n"), b)
    }

    /// Apple: salva, confere no servidor falso, lista e apaga. O segredo nao aparece em nenhum resultado e o
    /// arquivo fica so para a pessoa (600, pasta 700).
    #[test]
    fn apple_login_check_list_remove_without_leaking() {
        let api = fake_store();
        let v = vault("apple", &api);
        let (pem, b64) = p8();
        let f = v.dir.with_extension("p8");
        fs::write(&f, &pem).unwrap();
        let r = login_apple(&v, "apple", &f, "2X9R4HXF34", "57246542-96fe-1a63-e053-0824d011072a").unwrap();
        assert_eq!(r["ok"], true, "{r}");
        assert!(r["check"].as_str().unwrap().contains("3"), "{r}");
        let l = list(&v);
        assert_eq!(l["credentials"][0]["kind"], "apple");
        let fragment = &b64[10..40];
        // Regra 1: nem a chave, nem o key id, o issuer id ou o caminho do arquivo.
        for out in [r.to_string(), l.to_string(), check(&v, "apple").unwrap().to_string()] {
            for bad in [fragment, "PRIVATE KEY", "2X9R4HXF34", "57246542-96fe", f.to_str().unwrap()] { assert!(!out.contains(bad), "{bad} apareceu: {out}"); }
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(v.secret_path("apple")).unwrap().permissions().mode() & 0o777, 0o600);
            assert_eq!(fs::metadata(&v.dir).unwrap().permissions().mode() & 0o777, 0o700);
        }
        assert!(login_apple(&v, "apple", &f, "short", "x").unwrap_err().contains("key id"));
        assert!(login_apple(&v, "bad name!", &f, "2X9R4HXF34", "57246542-96fe-1a63-e053-0824d011072a").is_err());
        // Servidor fora do ar: a credencial fica salva e o resultado explica, sem erro de programa.
        let off = Vault { apple_api: "http://127.0.0.1:1".into(), ..v.clone() };
        let r = check(&off, "apple").unwrap();
        assert_eq!(r["ok"], false);
        assert!(r["error"].as_str().unwrap().contains("could not reach"), "{r}");
        remove(&v, "apple").unwrap();
        assert!(check(&v, "apple").unwrap_err().contains("no credential named"));
        let _ = (fs::remove_dir_all(&v.dir), fs::remove_file(f));
    }

    #[test]
    fn password_is_saved_and_never_shown() {
        let v = vault("pass", "http://127.0.0.1:1");
        let r = login_password(&v, "review-demo", "s3cr3t-Pass").unwrap();
        let all = format!("{r}{}{}", list(&v), check(&v, "review-demo").unwrap());
        assert!(!all.contains("s3cr3t"), "{all}");
        assert_eq!(password(&v, "review-demo").unwrap(), "s3cr3t-Pass");
        assert!(login_password(&v, "x", "").is_err());
        let _ = fs::remove_dir_all(&v.dir);
    }

    /// Google: a conta de servico assina o JWT e o servidor falso de token devolve o acesso. Sem openssl, so o formato.
    #[test]
    fn google_login_gets_a_token_without_leaking() {
        let api = fake_store();
        let v = vault("google", &api);
        let k = std::env::temp_dir().join(format!("forja-gkey-{}.pem", std::process::id()));
        let ok = Command::new("openssl").args(["genpkey", "-algorithm", "RSA", "-pkeyopt", "rsa_keygen_bits:2048", "-out"]).arg(&k).output().is_ok_and(|o| o.status.success());
        if !ok { eprintln!("sem openssl: login do Google nao conferido"); return; }
        let pem = fs::read_to_string(&k).unwrap();
        let _ = fs::remove_file(&k);
        let f = v.dir.with_extension("json");
        let j = json!({"type": "service_account", "project_id": "p", "client_email": "bot@p.iam.gserviceaccount.com", "private_key": pem, "token_uri": format!("{api}/token")});
        fs::write(&f, j.to_string()).unwrap();
        let r = login_google(&v, "play", &f).unwrap();
        assert_eq!(r["ok"], true, "{r}");
        assert_eq!(r["account"], "bot@p.iam.gserviceaccount.com");
        assert_eq!(google_token(&v, "play").unwrap(), "tok-123");
        let line = pem.lines().nth(3).unwrap();
        assert!(!r.to_string().contains(line) && !list(&v).to_string().contains(line));
        assert!(!fs::read_to_string(v.meta_path("play")).unwrap().contains(line), "o segredo nao vai para o .json");
        fs::write(&f, json!({"type": "user"}).to_string()).unwrap();
        assert!(login_google(&v, "x", &f).unwrap_err().contains("service_account"));
        assert!(apple_token(&v, "play").unwrap_err().contains("not an App Store Connect"));
        let _ = (fs::remove_dir_all(&v.dir), fs::remove_file(f));
    }
}
