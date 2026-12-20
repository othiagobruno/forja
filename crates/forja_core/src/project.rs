//! Configuracoes do projeto (`forja.json`): nome, id do pacote, versao, orientacao, cena inicial e icone.
//! Cada problema diz o campo, o que esta errado e como consertar, para a CLI, o MCP e a tela do editor.
use crate::{Project, ops};
use serde::Serialize;
use serde_json::{Map, Value};
use std::path::Path;

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Issue {
    pub field: &'static str,
    pub message: String,
    pub fix: String,
}
fn issue(field: &'static str, message: impl Into<String>, fix: impl Into<String>) -> Issue { Issue { field, message: message.into(), fix: fix.into() } }

/// Palavras reservadas do Java: o Android recusa um id de pacote com uma delas num trecho.
const JAVA: &[&str] = &["abstract", "assert", "boolean", "break", "byte", "case", "catch", "char", "class", "const", "continue", "default", "do", "double",
    "else", "enum", "extends", "false", "final", "finally", "float", "for", "goto", "if", "implements", "import", "instanceof", "int", "interface", "long",
    "native", "new", "null", "package", "private", "protected", "public", "return", "short", "static", "strictfp", "super", "switch", "synchronized",
    "this", "throw", "throws", "transient", "true", "try", "void", "volatile", "while"];

/// Problema do id do pacote (com.estudio.jogo), valendo para Android e iOS ao mesmo tempo.
pub fn bundle_id_problem(id: &str) -> Option<String> {
    let parts: Vec<&str> = id.split('.').collect();
    if parts.len() < 2 { return Some("needs at least two parts separated by a dot".into()); }
    if id.len() > 150 { return Some("too long (150 characters at most)".into()); }
    for p in parts {
        if p.is_empty() { return Some("has an empty part (two dots in a row or a dot at the start or end)".into()); }
        if !p.starts_with(|c: char| c.is_ascii_lowercase()) { return Some(format!("the part '{p}' must start with a lowercase letter")); }
        if let Some(c) = p.chars().find(|c| !(c.is_ascii_lowercase() || c.is_ascii_digit())) { return Some(format!("the part '{p}' has '{c}'; use only lowercase letters and numbers")); }
        if JAVA.contains(&p) { return Some(format!("'{p}' is a reserved word and Android does not accept it")); }
    }
    None
}

/// Numero de build crescente a partir da versao: 1.2.3 vira 1002003 (Android versionCode e iOS CFBundleVersion).
pub fn version_code(v: &str) -> Option<u32> {
    let n: Vec<u32> = v.split('.').map(|p| if p.is_empty() || p.len() > 4 { None } else { p.parse().ok() }).collect::<Option<_>>()?;
    if n.is_empty() || n.len() > 3 || n.iter().skip(1).any(|&x| x > 999) || n[0] > 2099 { return None; }
    let get = |i: usize| n.get(i).copied().unwrap_or(0);
    Some(get(0) * 1_000_000 + get(1) * 1000 + get(2)).filter(|&c| c > 0)
}

/// Largura e altura de um PNG, lidas do cabecalho (sem decodificar a imagem).
pub fn png_size(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() < 24 || &b[..8] != b"\x89PNG\r\n\x1a\n" || &b[12..16] != b"IHDR" { return None; }
    let n = |i: usize| u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    Some((n(16), n(20)))
}

/// Confere o projeto inteiro. Lista vazia = pronto para gerar o app.
pub fn check(root: &Path, p: &Project) -> Vec<Issue> {
    let mut v = Vec::new();
    let name = p.name.trim();
    if name.is_empty() { v.push(issue("name", "the name is empty", "Give the game a name, like 'My Game'")); }
    else if name.chars().count() > 50 { v.push(issue("name", "the name is too long (more than 50 characters)", "Use a short name: about 12 characters fit under the icon")); }
    if let Some(m) = bundle_id_problem(&p.bundle_id) {
        v.push(issue("bundle_id", format!("invalid package id '{}': {m}", p.bundle_id), "Use the format com.studio.game: lowercase letters, numbers and dots, with no reserved words like new or class"));
    }
    for e in &p.build.exclude {
        let t = e.trim();
        if t.is_empty() || t.starts_with('/') || t.contains('\\') || t.split('/').any(|x| x == "..") {
            v.push(issue("build.exclude", format!("invalid entry '{e}' in build.exclude"), "Use a folder or file of the project, like \"docs\" or \"art/raw\", or \"*.psd\" for a kind of file"));
        }
    }
    if version_code(&p.version).is_none() {
        v.push(issue("version", format!("invalid version '{}'", p.version), "Use numbers separated by dots, like 1.0 or 1.2.3 (up to 2099.999.999)"));
    }
    if !root.join("scenes").join(format!("{}.scene.json", p.start_scene)).is_file() {
        v.push(issue("start_scene", format!("the start scene '{}' does not exist", p.start_scene), "Choose one of the scenes in the scenes folder"));
    }
    let d = crate::lang::dir(root);
    if !crate::lang::code_ok(&p.main_language) {
        v.push(issue("main_language", format!("invalid main language '{}'", p.main_language), "Use the language code, like pt, en or es"));
    } else if root.join(d).is_dir() && !root.join(d).join(format!("{}.json", p.main_language)).is_file() {
        v.push(issue("main_language", format!("the main language '{}' has no {d}/{}.json", p.main_language, p.main_language), format!("Create this file or choose a language that exists in the {d} folder")));
    }
    if let Some(icon) = &p.icon {
        let path = root.join(icon);
        let inside = !Path::new(icon).is_absolute() && !icon.split(['/', '\\']).any(|s| s == "..");
        match std::fs::read(&path).ok().filter(|_| inside) {
            None => v.push(issue("icon", format!("icon '{icon}' was not found inside the project"), "Put a PNG in the images folder and choose it again")),
            Some(b) => match png_size(&b) {
                None => v.push(issue("icon", format!("'{icon}' is not a PNG"), "Export the icon as PNG")),
                Some((w, h)) if w != h => v.push(issue("icon", format!("the {w}x{h} icon is not square"), "Use a square image, 1024x1024 if possible")),
                Some((w, _)) if w < 512 => v.push(issue("icon", format!("the icon is too small ({w}x{w})"), "Use at least 512x512; 1024x1024 is best")),
                _ => {}
            },
        }
    }
    v.extend(crate::native::check(root, p.splash.as_ref(), &p.names, &p.android, &p.ios));
    v.extend(crate::services::check(root, &p.services));
    v
}

/// Muda campos do `forja.json` (merge: so os campos enviados; `icon: null` tira o icone).
/// Nada e gravado se algum campo ficar invalido.
pub fn update(root: &Path, patch: &Map<String, Value>) -> Result<Project, Vec<Issue>> {
    let fail = |m: String| vec![issue("forja.json", m, "Check the field names: name, bundle_id, version, orientation, start_scene, icon, main_language, splash, names, android, ios, services (firebase, remote_defaults, admob, store, login, push)")];
    let p = ops::load_project(root).map_err(fail)?;
    let mut v = serde_json::to_value(&p).map_err(|e| fail(e.to_string()))?;
    for (k, x) in patch { if x.is_null() { v.as_object_mut().unwrap().remove(k); } else { v[k] = x.clone(); } }
    let p: Project = serde_json::from_value(v).map_err(|e| fail(e.to_string()))?;
    let issues = check(root, &p);
    if !issues.is_empty() { return Err(issues); }
    ops::write(&root.join("forja.json"), &(serde_json::to_string_pretty(&p).unwrap() + "\n")).map_err(fail)?;
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// build.exclude: pasta, arquivo ou "*.ext" do projeto; nada fora da pasta do projeto.
    #[test]
    fn build_exclude_matches_and_is_checked() {
        let b = crate::BuildSettings { exclude: vec!["docs".into(), "art/raw/".into(), "*.PSD".into()], ..Default::default() };
        assert!(b.excludes("docs") && b.excludes("docs/a.md") && b.excludes("art/raw/x.png") && b.excludes("images/capa.psd"));
        assert!(!b.excludes("docsx/a.md") && !b.excludes("art/ok.png") && !b.excludes("images/a.png"));
        let mut p: crate::Project = serde_json::from_str(r#"{"name": "T", "bundle_id": "com.t.t", "start_scene": "main", "build": {"exclude": ["docs", "../x", "/abs", ""]}}"#).unwrap();
        let bad: Vec<_> = check(std::path::Path::new("/"), &p).into_iter().filter(|i| i.field == "build.exclude").collect();
        assert_eq!(bad.len(), 3, "{bad:?}");
        p.build.exclude = vec!["docs".into()];
        assert!(check(std::path::Path::new("/"), &p).iter().all(|i| i.field != "build.exclude"));
        assert!(serde_json::to_string(&crate::Project { build: Default::default(), ..p }).unwrap().find("\"build\"").is_none(), "empty build is not written");
    }

    #[test]
    fn bundle_ids() {
        assert_eq!(bundle_id_problem("com.forja.teste"), None);
        assert_eq!(bundle_id_problem("com.estudio2.jogo_"), Some("the part 'jogo_' has '_'; use only lowercase letters and numbers".into()));
        assert!(bundle_id_problem("jogo").is_some());
        assert!(bundle_id_problem("com..jogo").is_some());
        assert!(bundle_id_problem("com.Estudio.jogo").is_some());
        assert!(bundle_id_problem("com.estudio.2jogo").is_some());
        assert!(bundle_id_problem("com.new.jogo").unwrap().contains("reserved"));
    }

    #[test]
    fn version_codes() {
        assert_eq!(version_code("0.1.0"), Some(1000));
        assert_eq!(version_code("1.2.3"), Some(1_002_003));
        assert_eq!(version_code("2"), Some(2_000_000));
        assert_eq!(version_code("1.10"), Some(1_010_000));
        assert!(version_code("1.2.3") < version_code("1.10.0"));
        for bad in ["", "0", "0.0.0", "1.2.3.4", "1.a", "1.1000", "2100.0", "1..2", "-1"] { assert_eq!(version_code(bad), None, "{bad}"); }
    }

    #[test]
    fn png_header() {
        let mut b = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        b.extend(1024u32.to_be_bytes());
        b.extend(512u32.to_be_bytes());
        assert_eq!(png_size(&b), Some((1024, 512)));
        assert_eq!(png_size(b"GIF89a"), None);
    }

    #[test]
    fn update_validates_before_writing() {
        let root = std::env::temp_dir().join(format!("forja-project-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Teste", "com.forja.teste").unwrap();
        let set = |j: Value| update(&root, j.as_object().unwrap());
        let p = set(serde_json::json!({"name": "Novo", "version": "1.2"})).unwrap();
        assert_eq!((p.name.as_str(), p.version.as_str()), ("Novo", "1.2"));
        let e = set(serde_json::json!({"bundle_id": "Com.X", "version": "x"})).unwrap_err();
        assert_eq!(e.iter().map(|i| i.field).collect::<Vec<_>>(), ["bundle_id", "version"]);
        assert_eq!(ops::load_project(&root).unwrap().bundle_id, "com.forja.teste", "nada gravado quando ha erro");
        assert_eq!(set(serde_json::json!({"icon": "images/nao.png"})).unwrap_err()[0].field, "icon");
        assert_eq!(set(serde_json::json!({"cor": 1})).unwrap_err()[0].field, "forja.json");
        let _ = std::fs::remove_dir_all(&root);
    }
}
