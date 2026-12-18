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
use std::{fs, path::PathBuf};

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
fn iso_now() -> String {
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

#[cfg(test)]
mod tests {
    #[test]
    fn iso_now_looks_like_apple_dates() {
        let n = super::iso_now();
        assert_eq!((n.len(), &n[4..5], &n[10..11]), (19, "-", "T"), "{n}");
        assert!(n.as_str() > "2026-01-01T00:00:00" && n.as_str() < "2200-01-01T00:00:00");
    }
}
