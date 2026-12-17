//! `forja project`: le e altera o forja.json com validacao (nome, id do pacote, versao, orientacao, cena inicial, icone).
use crate::api::Res;
use forja_core::{ops, project};
use serde_json::{Map, Value, json};
use std::path::Path;

/// Configuracao atual, os problemas achados (com o conserto) e o numero de build que a versao gera.
pub fn get(root: &Path) -> Res {
    let p = ops::load_project(root)?;
    let issues = project::check(root, &p);
    // Avisos nao impedem o build (tamanho perto dos limites da Play, biblioteca dos pacotes que chegam depois).
    let warnings = forja_core::native::pack_warnings(root, &p.android.asset_packs);
    Ok(json!({"ok": issues.is_empty(), "project": p, "version_code": project::version_code(&p.version), "issues": issues, "warnings": warnings}))
}

/// Muda so os campos enviados; nada e gravado se algum ficar invalido.
pub fn set(root: &Path, patch: &Map<String, Value>) -> Res {
    match project::update(root, patch) {
        Ok(p) => Ok(json!({"ok": true, "project": p, "version_code": project::version_code(&p.version)})),
        Err(issues) => Ok(json!({"ok": false, "issues": issues})),
    }
}
