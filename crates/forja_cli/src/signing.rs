//! Assinatura para as lojas. Onde fica a chave de cada app e como achar a senha, sempre fora do projeto:
//! - `~/.forja/signing/<bundle_id>.json` guarda so caminhos e nomes (nunca senha);
//! - a senha vem da variavel FORJA_ANDROID_STORE_PASSWORD ou do Chaves do macOS
//!   (servico `forja-android`, conta = bundle_id) e passa ao Gradle so pelo ambiente do processo.
//! - em CI (GitHub Actions, Codemagic) nao ha arquivo nem Chaves: FORJA_ANDROID_KEYSTORE (caminho da
//!   chave, decodificada de um segredo) e FORJA_ANDROID_KEY_ALIAS valem no lugar do arquivo.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{path::{Path, PathBuf}, process::Command};

pub const KEYCHAIN_ANDROID: &str = "forja-android";

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct Config {
    /// Chave de envio da Play (.jks ou .keystore), fora da pasta do projeto
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub android_keystore: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub android_alias: Option<String>,
}

/// Pasta das configuracoes de assinatura (FORJA_SIGNING_DIR troca, para testes).
fn dir() -> PathBuf {
    std::env::var_os("FORJA_SIGNING_DIR").map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".forja/signing"))
}
fn file(bundle: &str) -> PathBuf { dir().join(format!("{bundle}.json")) }

pub fn load(bundle: &str) -> Config { std::fs::read(file(bundle)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }

fn save(bundle: &str, c: &Config) -> Result<(), String> {
    std::fs::create_dir_all(dir()).map_err(|e| e.to_string())?;
    std::fs::write(file(bundle), serde_json::to_string_pretty(c).unwrap() + "\n").map_err(|e| e.to_string())
}

/// Senha da chave do Android: variavel de ambiente ou Chaves do macOS. Nunca e impressa.
fn password(bundle: &str, var: &str) -> Option<String> {
    if let Some(p) = std::env::var(var).ok().filter(|p| !p.is_empty()) { return Some(p); }
    if !cfg!(target_os = "macos") { return None; }
    let o = Command::new("security").args(["find-generic-password", "-s", KEYCHAIN_ANDROID, "-a", bundle, "-w"]).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).trim_end_matches('\n').to_string()).filter(|p| !p.is_empty())
}

/// O que o Gradle precisa para assinar o AAB, ou os problemas com o conserto.
pub struct Android { pub keystore: PathBuf, pub alias: String, pub store_password: String, pub key_password: String }
/// Registro do arquivo, com as variaveis do CI por cima.
fn effective(bundle: &str) -> Config {
    let mut c = load(bundle);
    let var = |n: &str| std::env::var(n).ok().filter(|v| !v.is_empty());
    if let Some(k) = var("FORJA_ANDROID_KEYSTORE") { c.android_keystore = Some(k.into()); }
    if let Some(a) = var("FORJA_ANDROID_KEY_ALIAS") { c.android_alias = Some(a); }
    c
}

pub fn android(bundle: &str) -> Result<Android, Vec<Value>> {
    let c = effective(bundle);
    let mut issues = Vec::new();
    let issue = |id: &str, label: &str, detail: String, fix: String| json!({"id": id, "label": label, "detail": detail, "fix": fix});
    let set = format!("forja signing --keystore /caminho/fora/do/projeto/upload.jks --alias upload (para {bundle})");
    let keystore = c.android_keystore.clone().filter(|k| k.is_file());
    if keystore.is_none() {
        let detail = match &c.android_keystore { Some(k) => format!("{} nao existe", k.display()), None => "nenhuma chave de envio registrada".into() };
        issues.push(issue("android_keystore", "Chave de envio do Android", detail, format!("Registre a chave (fica fora do projeto): {set}. No CI: FORJA_ANDROID_KEYSTORE com o caminho da chave decodificada")));
    }
    if c.android_alias.as_deref().unwrap_or("").is_empty() {
        issues.push(issue("android_alias", "Nome (alias) da chave", "nao informado".into(), format!("Informe o alias: {set}. No CI: FORJA_ANDROID_KEY_ALIAS")));
    }
    let store = password(bundle, "FORJA_ANDROID_STORE_PASSWORD");
    if store.is_none() {
        issues.push(issue("android_password", "Senha da chave", "nao achada no Chaves do macOS nem em FORJA_ANDROID_STORE_PASSWORD".into(),
            format!("Guarde a senha no Chaves (ele pergunta, nada fica no historico): security add-generic-password -s {KEYCHAIN_ANDROID} -a {bundle} -w")));
    }
    if !issues.is_empty() { return Err(issues); }
    let store = store.unwrap();
    let key = password(bundle, "FORJA_ANDROID_KEY_PASSWORD").unwrap_or_else(|| store.clone());
    Ok(Android { keystore: keystore.unwrap(), alias: c.android_alias.unwrap(), store_password: store, key_password: key })
}

/// `forja signing`: sem argumentos mostra o que esta registrado; com --keystore/--alias registra.
pub fn command(root: &Path, keystore: Option<PathBuf>, alias: Option<String>) -> Result<Value, String> {
    let bundle = forja_core::ops::load_project(root)?.bundle_id;
    let mut c = load(&bundle);
    if keystore.is_some() || alias.is_some() {
        if let Some(k) = keystore {
            let k = k.canonicalize().map_err(|e| format!("{}: {e}", k.display()))?;
            if k.starts_with(root.canonicalize().map_err(|e| e.to_string())?) {
                return Err("a chave de envio nao pode ficar dentro do projeto (iria para o repositorio). Guarde-a fora, como em ~/chaves/".into());
            }
            c.android_keystore = Some(k);
        }
        if let Some(a) = alias { c.android_alias = Some(a); }
        save(&bundle, &c)?;
    }
    let ready = android(&bundle);
    Ok(json!({"ok": ready.is_ok(), "bundle_id": bundle, "file": file(&bundle), "android": c,
        "android_password": password(&bundle, "FORJA_ANDROID_STORE_PASSWORD").is_some(), "issues": ready.err().unwrap_or_default()}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sem_registro_diz_o_que_falta_e_nao_imprime_senha() {
        // SAFETY: os testes deste modulo sao os unicos que mexem nestas variaveis.
        unsafe { std::env::set_var("FORJA_SIGNING_DIR", std::env::temp_dir().join(format!("forja-sign-{}", std::process::id()))); }
        let e = android("com.teste.semchave").err().unwrap();
        let ids: Vec<&str> = e.iter().filter_map(|i| i["id"].as_str()).collect();
        assert!(ids.contains(&"android_keystore") && ids.contains(&"android_alias"), "{ids:?}");
        assert!(e.iter().all(|i| i["fix"].as_str().is_some_and(|f| !f.is_empty())));
        // CI: chave, alias e senha so por variaveis, sem arquivo nem Chaves.
        let ks = std::env::temp_dir().join(format!("forja-sign-{}-ci.jks", std::process::id()));
        std::fs::write(&ks, b"chave de teste").unwrap();
        unsafe {
            std::env::set_var("FORJA_ANDROID_KEYSTORE", &ks);
            std::env::set_var("FORJA_ANDROID_KEY_ALIAS", "upload");
            std::env::set_var("FORJA_ANDROID_STORE_PASSWORD", "segredo-de-teste");
        }
        let Ok(a) = android("com.teste.ci") else { panic!("CI assina so com variaveis") };
        assert_eq!((a.keystore, a.alias.as_str(), a.key_password.as_str()), (ks.clone(), "upload", "segredo-de-teste"));
        unsafe { for v in ["FORJA_ANDROID_KEYSTORE", "FORJA_ANDROID_KEY_ALIAS", "FORJA_ANDROID_STORE_PASSWORD"] { std::env::remove_var(v); } }
        let _ = std::fs::remove_file(ks);
    }
}
