//! Assinatura para as lojas. Onde fica a chave de cada app e como achar a senha, sempre fora do projeto:
//! - `~/.forja/signing/<bundle_id>.json` guarda so caminhos e nomes (nunca senha);
//! - a senha vem da variavel FORJA_ANDROID_STORE_PASSWORD ou do Chaves do macOS
//!   (servico `forja-android`, conta = bundle_id) e passa ao Gradle so pelo ambiente do processo.
//! - em CI (GitHub Actions, Codemagic) nao ha arquivo nem Chaves: FORJA_ANDROID_KEYSTORE (caminho da
//!   chave, decodificada de um segredo) e FORJA_ANDROID_KEY_ALIAS valem no lugar do arquivo.
//! - `--password-stdin` guarda a senha no Chaves sem Terminal (o editor manda pelo stdin); ela nao
//!   aparece na linha de comando de nenhum processo e nunca volta na resposta.
//! - Apple (App Store Connect): Team ID, chave da API (.p8, fora do projeto), Issuer ID e Key ID. So
//!   caminhos e ids no arquivo; o .p8 fica onde a pessoa guardou.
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
    /// Team ID da Apple (10 letras e numeros), em developer.apple.com > Membership
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apple_team_id: Option<String>,
    /// Chave da API do App Store Connect (AuthKey_XXXX.p8), fora da pasta do projeto
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apple_key_p8: Option<PathBuf>,
    /// Issuer ID da chave (um UUID), em App Store Connect > Usuarios e acesso > Integracoes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apple_issuer_id: Option<String>,
    /// Key ID da chave (10 letras e numeros)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apple_key_id: Option<String>,
}

/// O que o `forja signing` (ou o editor, ou o MCP) quer gravar. `None` deixa como esta; texto vazio apaga.
#[derive(Default)]
pub struct Set {
    pub keystore: Option<PathBuf>,
    pub alias: Option<String>,
    pub apple_team: Option<String>,
    pub apple_key: Option<PathBuf>,
    pub apple_issuer: Option<String>,
    pub apple_key_id: Option<String>,
    /// Senha da chave do Android, lida do stdin (nunca da linha de comando)
    pub password: Option<String>,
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

/// Chave usada no AAB (caminho, alias, data e tamanho), sem senha: trocar de chave pede build novo.
pub(crate) fn fingerprint(bundle: &str) -> String {
    let c = effective(bundle);
    let m = c.android_keystore.as_ref().and_then(|k| std::fs::metadata(k).ok()).map(|m| (m.len(), m.modified().ok()));
    format!("{:?}|{:?}|{m:?}", c.android_keystore, c.android_alias)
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
            format!("Guarde a senha em Configuracoes do projeto > Assinatura, ou no Terminal (ele pergunta, nada fica no historico): security add-generic-password -s {KEYCHAIN_ANDROID} -a {bundle} -w")));
    }
    if !issues.is_empty() { return Err(issues); }
    let store = store.unwrap();
    let key = password(bundle, "FORJA_ANDROID_KEY_PASSWORD").unwrap_or_else(|| store.clone());
    Ok(Android { keystore: keystore.unwrap(), alias: c.android_alias.unwrap(), store_password: store, key_password: key })
}

/// Guarda a senha no Chaves do macOS. Pelo modo interativo do `security`: a senha vai pelo stdin
/// dele, nao pelos argumentos (que qualquer processo do usuario veria no `ps`).
fn store_password(bundle: &str, pw: &str) -> Result<(), String> {
    if !cfg!(target_os = "macos") { return Err("guardar a senha so funciona no macOS. No Linux e no CI, use a variavel FORJA_ANDROID_STORE_PASSWORD".into()); }
    if pw.is_empty() { return Err("senha vazia".into()); }
    if pw.contains(['\n', '\r']) { return Err("a senha tem quebra de linha".into()); }
    let q = |t: &str| format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\""));
    let mut c = Command::new("security").arg("-i").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::piped()).spawn().map_err(|e| e.to_string())?;
    {
        use std::io::Write;
        let mut i = c.stdin.take().ok_or("security sem entrada")?;
        writeln!(i, "add-generic-password -U -s {} -a {} -w {}", q(KEYCHAIN_ANDROID), q(bundle), q(pw)).map_err(|e| e.to_string())?;
    }
    let o = c.wait_with_output().map_err(|e| e.to_string())?;
    let err = String::from_utf8_lossy(&o.stderr).trim().to_string();
    if !o.status.success() || !err.is_empty() { return Err(format!("o Chaves do macOS nao guardou a senha ({})", if err.is_empty() { "sem detalhe".into() } else { err })); }
    password(bundle, "").is_some().then_some(()).ok_or_else(|| "o Chaves do macOS nao guardou a senha".into())
}

/// Conferencia dos campos da Apple. Sem nada preenchido, nao ha problema (o app pode ser so Android).
fn apple_issues(c: &Config, root: &Path) -> Vec<Value> {
    let mut v = vec![];
    let any = c.apple_team_id.is_some() || c.apple_key_p8.is_some() || c.apple_issuer_id.is_some() || c.apple_key_id.is_some();
    if !any { return v; }
    let issue = |id: &str, label: &str, detail: String, fix: &str| json!({"id": id, "label": label, "detail": detail, "fix": fix});
    let id10 = |s: &str| s.len() == 10 && s.chars().all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit());
    match c.apple_team_id.as_deref() {
        None | Some("") => v.push(issue("apple_team_id", "Team ID da Apple", "nao informado".into(), "Copie em developer.apple.com > Membership (10 letras e numeros)")),
        Some(t) if !id10(t) => v.push(issue("apple_team_id", "Team ID da Apple", format!("{t} nao parece um Team ID"), "Sao 10 letras maiusculas e numeros, como A1B2C3D4E5")),
        _ => {}
    }
    match &c.apple_key_p8 {
        None => v.push(issue("apple_key_p8", "Chave da API (.p8)", "nao informada".into(), "Baixe a chave em App Store Connect > Usuarios e acesso > Integracoes e guarde fora do projeto")),
        Some(k) if !k.is_file() => v.push(issue("apple_key_p8", "Chave da API (.p8)", format!("{} nao existe", k.display()), "Confira o caminho do arquivo AuthKey_XXXX.p8")),
        Some(k) if root.canonicalize().is_ok_and(|r| k.starts_with(r)) => v.push(issue("apple_key_p8", "Chave da API (.p8)", "esta dentro do projeto".into(), "Mova o .p8 para fora do projeto (iria para o repositorio)")),
        _ => {}
    }
    let uuid = |s: &str| s.len() == 36 && s.split('-').map(str::len).collect::<Vec<_>>() == [8, 4, 4, 4, 12] && s.chars().all(|ch| ch == '-' || ch.is_ascii_hexdigit());
    match c.apple_issuer_id.as_deref() {
        None | Some("") => v.push(issue("apple_issuer_id", "Issuer ID", "nao informado".into(), "Copie em App Store Connect > Usuarios e acesso > Integracoes (um UUID)")),
        Some(t) if !uuid(t) => v.push(issue("apple_issuer_id", "Issuer ID", format!("{t} nao parece um Issuer ID"), "E um UUID, como 57246542-96fe-1a63-e053-0824d011072a")),
        _ => {}
    }
    match c.apple_key_id.as_deref() {
        None | Some("") => v.push(issue("apple_key_id", "Key ID", "nao informado".into(), "Aparece ao lado da chave em Integracoes (10 letras e numeros)")),
        Some(t) if !id10(t) => v.push(issue("apple_key_id", "Key ID", format!("{t} nao parece um Key ID"), "Sao 10 letras maiusculas e numeros")),
        _ => {}
    }
    v
}

/// `forja signing`: sem argumentos mostra o que esta registrado; com campos, grava. Resposta:
/// {ok (Android pronto), file, android{android_keystore, android_alias}, android_password, password_stdin, issues,
/// apple{team, key, issuer, key_id, ok, issues}}.
pub fn command(root: &Path, set: Set) -> Result<Value, String> {
    let bundle = forja_core::ops::load_project(root)?.bundle_id;
    let root_abs = root.canonicalize().map_err(|e| e.to_string())?;
    let outside = |k: PathBuf, what: &str| -> Result<PathBuf, String> {
        let k = k.canonicalize().map_err(|e| format!("{}: {e}", k.display()))?;
        if k.starts_with(&root_abs) { return Err(format!("{what} nao pode ficar dentro do projeto (iria para o repositorio). Guarde fora, como em ~/chaves/")); }
        Ok(k)
    };
    let text = |t: String| Some(t.trim().to_string()).filter(|t| !t.is_empty());
    let mut c = load(&bundle);
    let mut changed = false;
    if let Some(k) = set.keystore { c.android_keystore = Some(outside(k, "a chave de envio")?); changed = true; }
    if let Some(a) = set.alias { c.android_alias = text(a); changed = true; }
    if let Some(t) = set.apple_team { c.apple_team_id = text(t).map(|t| t.to_uppercase()); changed = true; }
    if let Some(k) = set.apple_key { c.apple_key_p8 = if k.as_os_str().is_empty() { None } else { Some(outside(k, "a chave da API da Apple")?) }; changed = true; }
    if let Some(t) = set.apple_issuer { c.apple_issuer_id = text(t).map(|t| t.to_lowercase()); changed = true; }
    if let Some(t) = set.apple_key_id { c.apple_key_id = text(t).map(|t| t.to_uppercase()); changed = true; }
    if changed { save(&bundle, &c)?; }
    if let Some(pw) = set.password { store_password(&bundle, &pw)?; }
    let ready = android(&bundle);
    let ai = apple_issues(&c, root);
    Ok(json!({"ok": ready.is_ok(), "bundle_id": bundle, "file": file(&bundle),
        "android": {"android_keystore": c.android_keystore, "android_alias": c.android_alias},
        "android_password": password(&bundle, "FORJA_ANDROID_STORE_PASSWORD").is_some(),
        "password_stdin": cfg!(target_os = "macos"),
        "issues": ready.err().unwrap_or_default(),
        // Mesmos nomes das opcoes (--apple-team, --apple-key, --apple-issuer, --apple-key-id), como a tela le.
        "apple": {"team": c.apple_team_id, "key": c.apple_key_p8, "issuer": c.apple_issuer_id, "key_id": c.apple_key_id,
            "ok": c.apple_team_id.is_some() && ai.is_empty(), "issues": ai}}))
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

    #[test]
    fn apple_confere_cada_campo_e_o_p8_fica_fora_do_projeto() {
        let d = std::env::temp_dir().join(format!("forja-sign-apple-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        forja_core::ops::create_project(&d, "Apple", "com.teste.apple").unwrap();
        let mut c = Config { apple_team_id: Some("abc".into()), ..Default::default() };
        let ids = |v: Vec<Value>| v.iter().filter_map(|i| i["id"].as_str().map(String::from)).collect::<Vec<_>>();
        assert_eq!(ids(apple_issues(&c, &d)), ["apple_team_id", "apple_key_p8", "apple_issuer_id", "apple_key_id"]);
        let p8 = std::env::temp_dir().join(format!("AuthKey_{}.p8", std::process::id()));
        std::fs::write(&p8, b"chave de teste").unwrap();
        c = Config { apple_team_id: Some("A1B2C3D4E5".into()), apple_key_p8: Some(p8.clone()), apple_issuer_id: Some("57246542-96fe-1a63-e053-0824d011072a".into()), apple_key_id: Some("2X9R4HXF34".into()), ..Default::default() };
        assert!(apple_issues(&c, &d).is_empty());
        assert!(apple_issues(&Config::default(), &d).is_empty(), "sem Apple, sem problema");
        let dentro = d.join("AuthKey.p8");
        std::fs::write(&dentro, b"x").unwrap();
        c.apple_key_p8 = Some(dentro.canonicalize().unwrap());
        assert_eq!(ids(apple_issues(&c, &d)), ["apple_key_p8"]);
        let _ = std::fs::remove_dir_all(&d);
        let _ = std::fs::remove_file(p8);
    }
}
