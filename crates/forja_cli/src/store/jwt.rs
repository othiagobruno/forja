//! JWT montado na mao, sem crate de JWT: RS256 para a conta de servico do Google e ES256 para a chave .p8 da Apple,
//! assinados com o ring (o mesmo do rustls; Apache-2.0 AND ISC, aprovado pelo CTO).
use base64::Engine;
use ring::{rand::SystemRandom, signature};
use serde_json::{Value, json};

fn b64(b: &[u8]) -> String { base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b) }

/// Bytes DER de uma chave em PEM ("-----BEGIN PRIVATE KEY-----"). So PKCS#8, que e o que o Google e a Apple entregam.
pub fn pem_der(pem: &str) -> Result<Vec<u8>, String> {
    if !pem.contains("-----BEGIN PRIVATE KEY-----") { return Err("the key is not a PKCS#8 private key (BEGIN PRIVATE KEY)".into()); }
    let body: String = pem.lines().map(str::trim).filter(|l| !l.starts_with("-----") && !l.is_empty()).collect();
    base64::engine::general_purpose::STANDARD.decode(body).map_err(|_| "the key text is damaged (it is not valid base64)".to_string())
}

/// Confere a chave sem assinar nada: RSA (Google) ou P-256 (Apple).
pub fn check_rsa(der: &[u8]) -> Result<(), String> { signature::RsaKeyPair::from_pkcs8(der).map(|_| ()).map_err(|_| "the private key is not a valid RSA key".into()) }
pub fn check_ec(der: &[u8]) -> Result<(), String> {
    signature::EcdsaKeyPair::from_pkcs8(&signature::ECDSA_P256_SHA256_FIXED_SIGNING, der, &SystemRandom::new()).map(|_| ()).map_err(|_| "the .p8 key is not a valid P-256 key".into())
}

fn signed(header: Value, claims: &Value, sign: impl FnOnce(&[u8]) -> Result<Vec<u8>, String>) -> Result<String, String> {
    let input = format!("{}.{}", b64(header.to_string().as_bytes()), b64(claims.to_string().as_bytes()));
    let sig = sign(input.as_bytes())?;
    Ok(format!("{input}.{}", b64(&sig)))
}

/// RS256 (RSASSA-PKCS1-v1_5 com SHA-256).
pub fn rs256(claims: &Value, der: &[u8]) -> Result<String, String> {
    signed(json!({"alg": "RS256", "typ": "JWT"}), claims, |m| {
        let k = signature::RsaKeyPair::from_pkcs8(der).map_err(|_| "the private key is not a valid RSA key".to_string())?;
        let mut sig = vec![0; k.public().modulus_len()];
        k.sign(&signature::RSA_PKCS1_SHA256, &SystemRandom::new(), m, &mut sig).map_err(|_| "could not sign with the RSA key".to_string())?;
        Ok(sig)
    })
}

/// ES256 (ECDSA P-256 com SHA-256, assinatura r||s de 64 bytes, como o JWT pede), com o id da chave no cabecalho.
pub fn es256(claims: &Value, kid: &str, der: &[u8]) -> Result<String, String> {
    signed(json!({"alg": "ES256", "kid": kid, "typ": "JWT"}), claims, |m| {
        let rng = SystemRandom::new();
        let k = signature::EcdsaKeyPair::from_pkcs8(&signature::ECDSA_P256_SHA256_FIXED_SIGNING, der, &rng).map_err(|_| "the .p8 key is not a valid P-256 key".to_string())?;
        Ok(k.sign(&rng, m).map_err(|_| "could not sign with the .p8 key".to_string())?.as_ref().to_vec())
    })
}

pub fn now() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }

#[cfg(test)]
mod tests {
    use super::*;
    use ring::signature::KeyPair;

    fn parts(t: &str) -> (Value, Value, Vec<u8>, String) {
        let p: Vec<&str> = t.split('.').collect();
        let d = |s: &str| base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(s).unwrap();
        (serde_json::from_slice(&d(p[0])).unwrap(), serde_json::from_slice(&d(p[1])).unwrap(), d(p[2]), format!("{}.{}", p[0], p[1]))
    }

    #[test]
    fn es256_signs_like_the_apple_api_wants() {
        let rng = SystemRandom::new();
        let der = signature::EcdsaKeyPair::generate_pkcs8(&signature::ECDSA_P256_SHA256_FIXED_SIGNING, &rng).unwrap();
        let pem = format!("-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n", base64::engine::general_purpose::STANDARD.encode(der.as_ref()));
        let der = pem_der(&pem).unwrap();
        check_ec(&der).unwrap();
        assert!(check_rsa(&der).is_err());
        let t = es256(&json!({"iss": "issuer", "aud": "appstoreconnect-v1"}), "KEY123", &der).unwrap();
        let (h, c, sig, input) = parts(&t);
        assert_eq!(h, json!({"alg": "ES256", "kid": "KEY123", "typ": "JWT"}));
        assert_eq!(c["aud"], "appstoreconnect-v1");
        assert_eq!(sig.len(), 64, "r||s");
        let k = signature::EcdsaKeyPair::from_pkcs8(&signature::ECDSA_P256_SHA256_FIXED_SIGNING, &der, &rng).unwrap();
        signature::UnparsedPublicKey::new(&signature::ECDSA_P256_SHA256_FIXED, k.public_key().as_ref()).verify(input.as_bytes(), &sig).unwrap();
    }

    /// RSA: a chave de teste sai do openssl na hora (nenhuma chave fica no repositorio).
    #[test]
    fn rs256_signs_like_google_wants() {
        let f = std::env::temp_dir().join(format!("forja-rsa-{}.pem", std::process::id()));
        let ok = std::process::Command::new("openssl").args(["genpkey", "-algorithm", "RSA", "-pkeyopt", "rsa_keygen_bits:2048", "-out"]).arg(&f).output().is_ok_and(|o| o.status.success());
        if !ok { eprintln!("sem openssl: RS256 nao conferido"); return; }
        let der = pem_der(&std::fs::read_to_string(&f).unwrap()).unwrap();
        let _ = std::fs::remove_file(&f);
        check_rsa(&der).unwrap();
        let t = rs256(&json!({"iss": "bot@x.iam.gserviceaccount.com", "scope": "s"}), &der).unwrap();
        let (h, _, sig, input) = parts(&t);
        assert_eq!(h["alg"], "RS256");
        let k = signature::RsaKeyPair::from_pkcs8(&der).unwrap();
        signature::UnparsedPublicKey::new(&signature::RSA_PKCS1_2048_8192_SHA256, k.public().as_ref()).verify(input.as_bytes(), &sig).unwrap();
        assert!(pem_der("not a key").is_err());
    }
}
