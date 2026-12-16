//! Historico do que mudou por fora do editor (IA pelo MCP, linha de comando).
//! Uma linha JSON por mudanca em `.forja/history.jsonl`, com o antes e o depois, para ver e desfazer.
use crate::{Scene, ops};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{io::Write, path::Path};

pub type Res<T> = Result<T, String>;

/// Caminho do historico, relativo a raiz do projeto.
pub const FILE: &str = ".forja/history.jsonl";
/// Mudancas guardadas. O arquivo e enxugado quando passa do dobro.
pub const KEEP: usize = 100;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Change {
    /// `before` ou `after` vazio = a cena nao existia
    Scene { scene: String, before: Option<Box<Scene>>, after: Option<Box<Scene>>, created: Vec<String>, changed: Vec<String>, removed: Vec<String> },
    /// `before` ou `after` vazio = o arquivo nao existia
    Script { path: String, before: Option<String>, after: Option<String> },
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Entry {
    pub seq: u64,
    /// Milissegundos desde 1970
    pub time: u64,
    /// Quem mudou: mcp, cli, editor
    pub by: String,
    /// Numero da mudanca que esta desfaz
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undoes: Option<u64>,
    pub change: Change,
}

impl Entry {
    /// Resumo sem o conteudo antes/depois, para listas.
    pub fn brief(&self) -> Value {
        let mut v = json!({"seq": self.seq, "time": self.time, "by": self.by});
        if let Some(u) = self.undoes { v["undoes"] = json!(u); }
        match &self.change {
            Change::Scene { scene, before, after, created, changed, removed } => {
                v["kind"] = json!("scene");
                v["scene"] = json!(scene);
                if before.is_none() { v["new"] = json!(true); }
                if after.is_none() { v["deleted"] = json!(true); }
                for (k, l) in [("created", created), ("changed", changed), ("removed", removed)] {
                    if !l.is_empty() { v[k] = json!(l); }
                }
            }
            Change::Script { path, before, after } => {
                v["kind"] = json!("script");
                v["path"] = json!(path);
                if before.is_none() { v["new"] = json!(true); }
                if after.is_none() { v["deleted"] = json!(true); }
            }
        }
        v
    }
}

fn now() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0) }

/// Mudanca de cena, ou nada quando a cena ficou igual.
pub fn scene_change(scene: &str, before: Option<Scene>, after: &Scene, created: &[String], changed: &[String], removed: &[String]) -> Option<Change> {
    if before.as_ref().is_some_and(|b| json!(b) == json!(after)) { return None; }
    Some(Change::Scene { scene: scene.into(), before: before.map(Box::new), after: Some(Box::new(after.clone())), created: created.to_vec(), changed: changed.to_vec(), removed: removed.to_vec() })
}

/// Mudanca de script, ou nada quando o texto ficou igual.
pub fn script_change(path: &str, before: Option<String>, after: &str) -> Option<Change> {
    if before.as_deref() == Some(after) { return None; }
    Some(Change::Script { path: path.into(), before, after: Some(after.into()) })
}

/// Acrescenta uma mudanca e devolve o numero dela.
pub fn record(root: &Path, by: &str, undoes: Option<u64>, change: Change) -> Res<u64> {
    let file = root.join(FILE);
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let seq = lines.iter().rev().find_map(|l| serde_json::from_str::<Entry>(l).ok()).map_or(1, |e| e.seq + 1);
    let line = serde_json::to_string(&Entry { seq, time: now(), by: by.into(), undoes, change }).map_err(|e| e.to_string())?;
    if lines.len() >= KEEP * 2 {
        let mut keep = lines[lines.len() + 1 - KEEP..].join("\n");
        keep.push('\n');
        keep.push_str(&line);
        keep.push('\n');
        ops::write(&file, &keep)?;
    } else {
        if let Some(d) = file.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&file).map_err(|e| format!("nao consegui abrir {}: {e}", file.display()))?;
        f.write_all(format!("{line}\n").as_bytes()).map_err(|e| format!("nao consegui gravar {}: {e}", file.display()))?;
    }
    Ok(seq)
}

/// Todas as mudancas guardadas, da mais antiga para a mais nova. Linhas estragadas sao puladas.
pub fn list(root: &Path) -> Vec<Entry> {
    std::fs::read_to_string(root.join(FILE)).unwrap_or_default().lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}

/// Volta uma mudanca, se o arquivo ainda esta como ela deixou. A volta entra no historico.
pub fn undo(root: &Path, seq: u64, by: &str) -> Res<Entry> {
    let e = list(root).into_iter().find(|e| e.seq == seq).ok_or_else(|| format!("a mudanca {seq} nao esta no historico"))?;
    let later = "mudou depois desta mudanca; desfaca primeiro as mais novas";
    let change = match e.change {
        Change::Scene { scene, before, after, created, changed, removed } => {
            let path = ops::scene_path(root, &scene)?;
            let now = if path.exists() { Some(Box::new(ops::load_scene(root, &scene)?)) } else { None };
            if now.as_ref().map(|s| json!(s)) != after.as_ref().map(|s| json!(s)) { return Err(format!("a cena '{scene}' {later}")); }
            match &before {
                Some(b) => ops::save_scene(root, &scene, b)?,
                None => std::fs::remove_file(&path).map_err(|e| e.to_string())?,
            }
            // O desfazer inverte os papeis: o que foi criado sai, o que saiu volta.
            Change::Scene { scene, before: after, after: before, created: removed, changed, removed: created }
        }
        Change::Script { path, before, after } => {
            let p = ops::inside(root, &path)?;
            if std::fs::read_to_string(&p).ok() != after { return Err(format!("o script '{path}' {later}")); }
            match &before {
                Some(b) => ops::write(&p, b)?,
                None => std::fs::remove_file(&p).map_err(|e| e.to_string())?,
            }
            Change::Script { path, before: after, after: before }
        }
    };
    let seq = record(root, by, Some(seq), change)?;
    list(root).into_iter().find(|e| e.seq == seq).ok_or_else(|| "o historico nao gravou a volta".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn project(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("forja-history-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Teste", "com.teste.jogo").unwrap();
        root
    }
    fn edit(root: &Path, id: &str) -> u64 {
        let before = ops::load_scene(root, "main").unwrap();
        let mut s = before.clone();
        let (created, changed) = ops::upsert(&mut s, &[json!({"id": id, "position": [1, 2, 3]})]).unwrap();
        ops::save_scene(root, "main", &s).unwrap();
        record(root, "mcp", None, scene_change("main", Some(before), &s, &created, &changed, &[]).unwrap()).unwrap()
    }
    fn has(root: &Path, id: &str) -> bool { ops::load_scene(root, "main").unwrap().objects.iter().any(|o| o.id == id) }

    #[test]
    fn records_in_order() {
        let root = project("order");
        assert_eq!(edit(&root, "a"), 1);
        assert_eq!(edit(&root, "b"), 2);
        let l = list(&root);
        assert_eq!(l.iter().map(|e| e.seq).collect::<Vec<_>>(), [1, 2]);
        assert_eq!(l[1].brief()["created"], json!(["b"]));
        assert!(l[1].brief().get("after").is_none(), "o resumo nao leva a cena inteira");
    }
    #[test]
    fn same_content_is_not_a_change() {
        let s = Scene { settings: Default::default(), objects: vec![] };
        assert!(scene_change("main", Some(s.clone()), &s, &[], &[], &[]).is_none());
        assert!(script_change("scripts/a.rhai", Some("x".into()), "x").is_none());
    }
    #[test]
    fn undo_restores_and_is_recorded() {
        let root = project("undo");
        let seq = edit(&root, "torre");
        assert!(has(&root, "torre"));
        let back = undo(&root, seq, "editor").unwrap();
        assert!(!has(&root, "torre"));
        assert_eq!(back.undoes, Some(seq));
        assert_eq!(back.brief()["removed"], json!(["torre"]));
        assert!(undo(&root, seq, "editor").is_err(), "nao desfaz duas vezes");
        undo(&root, back.seq, "editor").unwrap();
        assert!(has(&root, "torre"), "desfazer a volta refaz");
    }
    #[test]
    fn undo_refuses_after_later_change() {
        let root = project("later");
        let first = edit(&root, "a");
        edit(&root, "b");
        let e = undo(&root, first, "editor").unwrap_err();
        assert!(e.contains("mais novas"), "{e}");
        assert!(has(&root, "a") && has(&root, "b"));
    }
    #[test]
    fn undo_new_files_removes_them() {
        let root = project("new");
        let p = root.join("scripts/novo.rhai");
        ops::write(&p, "fn on_start() {}").unwrap();
        let seq = record(&root, "mcp", None, script_change("scripts/novo.rhai", None, "fn on_start() {}").unwrap()).unwrap();
        let back = undo(&root, seq, "editor").unwrap();
        assert!(!p.exists());
        assert_eq!(back.brief()["deleted"], json!(true));
        undo(&root, back.seq, "editor").unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "fn on_start() {}", "refaz o arquivo novo");

        let s = Scene { settings: Default::default(), objects: vec![] };
        ops::save_scene(&root, "fase2", &s).unwrap();
        let seq = record(&root, "mcp", None, scene_change("fase2", None, &s, &[], &[], &[]).unwrap()).unwrap();
        undo(&root, seq, "editor").unwrap();
        assert!(!ops::scene_path(&root, "fase2").unwrap().exists());
    }
    #[test]
    fn keeps_only_recent() {
        let root = project("trim");
        for i in 0..KEEP * 2 + 5 { record(&root, "cli", None, script_change("scripts/a.rhai", None, &i.to_string()).unwrap()).unwrap(); }
        let l = list(&root);
        assert!(l.len() <= KEEP * 2 && l.len() >= KEEP, "{}", l.len());
        assert_eq!(l.last().unwrap().seq as usize, KEEP * 2 + 5, "a numeracao continua depois de enxugar");
    }
}
