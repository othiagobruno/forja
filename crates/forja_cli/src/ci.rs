//! `forja ci github|codemagic`: poe no projeto do jogo o pipeline que gera o app fora deste
//! computador (docs/PIPELINE_BUILD.md). So escreve o arquivo: nao cria segredo, nao envia nada e nao
//! publica em loja. O projeto do jogo precisa ser a raiz do repositorio git.
use serde_json::{Value, json};
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Debug, clap::ValueEnum, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[value(rename_all = "snake_case")]
pub enum Service { Github, Codemagic }

const GITHUB: &str = include_str!("../../../templates/ci/github.yml");
const CODEMAGIC: &str = include_str!("../../../templates/ci/codemagic.yaml");

/// Onde o arquivo fica no projeto e o modelo dele.
fn target(s: Service) -> (&'static str, &'static str) {
    match s { Service::Github => (".github/workflows/forja.yml", GITHUB), Service::Codemagic => ("codemagic.yaml", CODEMAGIC) }
}

/// Segredos que a pessoa precisa cadastrar no servico (nome, o que e). Nenhum valor passa por aqui.
fn secrets(s: Service) -> Value {
    match s {
        Service::Github => json!([
            {"name": "FORJA_ANDROID_KEYSTORE_BASE64", "what": "upload key in base64 (base64 -i upload.jks | pbcopy)"},
            {"name": "FORJA_ANDROID_KEY_ALIAS", "what": "key name (alias), for example upload"},
            {"name": "FORJA_ANDROID_STORE_PASSWORD", "what": "key password"},
            {"name": "FORJA_ANDROID_KEY_PASSWORD", "what": "alias password (can be the same)"},
            {"name": "FORJA_ENGINE_TOKEN", "what": "only while the Forja repository is private: a token that can read it"},
        ]),
        Service::Codemagic => json!([
            {"name": "forja_upload", "what": "Code signing identities > Android keystores: the upload key with this reference"},
            {"name": "FORJA_ENGINE_TOKEN", "what": "forja variable group; only while the Forja repository is private"},
        ]),
    }
}

pub fn setup(root: &Path, s: Service, forja_ref: Option<String>, force: bool) -> Result<Value, String> {
    let root = root.canonicalize().map_err(|e| format!("{}: {e}", root.display()))?;
    forja_core::ops::load_project(&root)?;
    let (rel, model) = target(s);
    let file = root.join(rel);
    if file.exists() && !force {
        return Ok(json!({"ok": false, "file": file, "error": "The file already exists. Use --force to replace it with the Forja template"}));
    }
    let r = forja_ref.filter(|r| !r.trim().is_empty()).unwrap_or_else(|| "main".into());
    if !r.chars().all(|c| c.is_ascii_alphanumeric() || "._-/".contains(c)) { return Err(format!("Invalid Forja version: {r}. Use a tag, branch or commit, like v1.0.0")); }
    forja_core::ops::write(&file, &model.replace("__FORJA_REF__", &r))?;
    // O que o Forja gera (build, registro, app) nao vai para o repositorio do jogo.
    let ignore = root.join(".gitignore");
    let cur = std::fs::read_to_string(&ignore).unwrap_or_default();
    if !cur.lines().any(|l| matches!(l.trim(), ".forja" | ".forja/" | "/.forja" | "/.forja/")) {
        let sep = if cur.is_empty() || cur.ends_with('\n') { "" } else { "\n" };
        forja_core::ops::write(&ignore, &format!("{cur}{sep}.forja/\n"))?;
    }
    let git = root.join(".git").exists();
    Ok(json!({"ok": true, "file": file, "forja_ref": r, "secrets": secrets(s), "git_root": git,
        "next": if git { "Add the secrets in the service, commit the file and create a v1.0.0 tag (or run it by hand). The app comes out as an artifact; nothing is published on its own." }
                else { "This project is not a git repository yet. The pipeline only runs with the game project at the root of the repository." }}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escreve_o_modelo_e_nao_troca_sem_force() {
        let d = std::env::temp_dir().join(format!("forja-ci-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        forja_core::ops::create_project(&d, "Teste", "com.teste.jogo").unwrap();
        let v = setup(&d, Service::Github, Some("v0.3.0".into()), false).unwrap();
        assert_eq!(v["ok"], true);
        let y = std::fs::read_to_string(d.join(".github/workflows/forja.yml")).unwrap();
        assert!(y.contains("FORJA_REF: v0.3.0") && !y.contains("__"));
        assert!(y.contains("build android_release") && !y.contains("publishing:"), "so gera, nao publica");
        assert_eq!(setup(&d, Service::Github, None, false).unwrap()["ok"], false, "nao troca sem --force");
        assert_eq!(std::fs::read_to_string(d.join(".gitignore")).unwrap(), ".forja/\n");
        let c = setup(&d, Service::Codemagic, None, false).unwrap();
        assert!(std::fs::read_to_string(d.join("codemagic.yaml")).unwrap().contains("FORJA_REF: main"));
        assert!(c["secrets"].as_array().unwrap().iter().any(|s| s["name"] == "forja_upload"));
        assert!(setup(&d, Service::Github, Some("x; rm -rf /".into()), true).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}
