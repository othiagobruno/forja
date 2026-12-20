//! Models written as text: `models/<name>.sculta` builds `models/<name>.glb` (forja_import::sculpt). Same actions in the
//! MCP server (`model_sculpt`) and in the command line (`forja sculpt`).
use crate::api::{Res, record, writing};
use forja_core::{files, history, live, ops};
use forja_import::sculpt;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path, time::Instant};

#[derive(Deserialize, JsonSchema, Default)]
#[serde(deny_unknown_fields, default)]
pub struct SculptCall {
    /// list (models made from text), get (the text and its numbers), write (save the text and build the model), set
    /// (change numbers of the text), build (build again a text changed outside Forja)
    pub action: String,
    /// Model name: "crate" is models/crate.sculta, which builds models/crate.glb
    pub name: String,
    /// write: the whole text of the model. Read guide('sculpt') first
    pub source: String,
    /// set: numbers to change, like {"width": 1.4, "height": 2}
    pub values: BTreeMap<String, f64>,
    /// write, set, build: also returns a picture of the model from four sides
    pub preview: bool,
}

/// "crate", "props/crate", "models/crate.glb" and "models/crate.sculta" are the same model.
fn source_of(name: &str) -> Result<String, String> {
    let n = name.trim();
    let n = n.strip_suffix(".sculta").or_else(|| n.strip_suffix(".glb")).unwrap_or(n);
    let n = n.strip_prefix("models/").unwrap_or(n);
    let ok = !n.is_empty() && n.split('/').all(|s| !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | ' ')));
    if ok { Ok(format!("models/{n}.{}", sculpt::EXT)) } else { Err(format!("invalid name '{name}': use letters, digits, _ or -, like crate or props/crate")) }
}

fn read(root: &Path, rel: &str) -> Result<String, String> {
    std::fs::read_to_string(ops::inside(root, rel)?).map_err(|_| format!("{rel} does not exist. Use action list to see the models made from text, or write to create it"))
}

pub fn sculpt(root: &Path, by: &str, a: SculptCall) -> Res {
    let _w = writing();
    ops::load_project(root)?;
    match a.action.as_str() {
        "list" => Ok(json!({"models": list(root)})),
        "get" => {
            let rel = source_of(&a.name)?;
            let text = read(root, &rel)?;
            Ok(json!({"source": rel, "model": sculpt::glb_path(&rel), "params": sculpt::params(&text), "text": text}))
        }
        "write" => {
            let rel = source_of(&a.name)?;
            if a.source.trim().is_empty() { return Err("source is missing: the text of the model. Read guide('sculpt')".into()); }
            save(root, by, &rel, &a.source, a.preview)
        }
        "set" => {
            let rel = source_of(&a.name)?;
            if a.values.is_empty() { return Err("values is missing, like {\"width\": 1.4}".into()); }
            let mut text = read(root, &rel)?;
            for (k, v) in &a.values { text = sculpt::set_param(&text, k, *v)?; }
            save(root, by, &rel, &text, a.preview)
        }
        "build" => {
            let rel = source_of(&a.name)?;
            let text = read(root, &rel)?;
            save(root, by, &rel, &text, a.preview)
        }
        other => Err(format!("action '{other}' does not exist. Use list, get, write, set or build")),
    }
}

/// Builds first and saves after: a text with an error changes nothing.
fn save(root: &Path, by: &str, rel: &str, text: &str, preview: bool) -> Res {
    let src = ops::inside(root, rel)?;
    let t = Instant::now();
    let built = sculpt::build(text).map_err(|e| format!("{rel}: {e}. Nothing was saved"))?;
    let ms = (t.elapsed().as_secs_f64() * 10_000.0).round() / 10.0;
    let (glb, changed) = sculpt::write_glb(root, rel, &built)?;
    let before = std::fs::read_to_string(&src).ok();
    if before.as_deref() != Some(text) { ops::write(&src, text)?; }
    if changed { live::net::send(root, by, live::Change::Asset { path: glb.clone() }); }
    let mut out = json!({"model": glb, "source": rel, "parts": built.parts, "params": sculpt::params(text), "bytes": built.glb.len(), "build_ms": ms,
        "hint": format!("use {{\"model\": {{\"path\": \"{glb}\"}}}} on an object; the open game and editor change it at once")});
    if !built.warnings.is_empty() { out["warnings"] = json!(built.warnings); }
    if preview {
        let p = std::env::temp_dir().join(format!("forja-sculpt-{}-{}.png", std::process::id(), history::now_ms()));
        match built.preview(768).and_then(|b| std::fs::write(&p, b).map_err(|e| e.to_string())) {
            Ok(()) => out["screenshots"] = json!([p]),
            Err(e) => out["preview_error"] = json!(e),
        }
    }
    record(root, by, history::script_change(rel, before, text), &mut out);
    Ok(out)
}

/// An undo gave back the old text of a model: the .glb follows it. A text that no longer exists takes its .glb to the trash.
pub fn after_undo(root: &Path, by: &str, e: &history::Entry, out: &mut Value) {
    let history::Change::Script { path, after, .. } = &e.change else { return };
    let Some(glb) = sculpt::glb_path(path) else { return };
    let done = match after {
        Some(text) => sculpt::build(text).and_then(|b| sculpt::write_glb(root, path, &b)).map(|_| live::Change::Asset { path: glb.clone() }),
        None if root.join(&glb).exists() && sculpt::made_here(&root.join(&glb)) => files::trash(root, &glb).map(|_| live::Change::Removed { path: glb.clone() }),
        None => return,
    };
    match done { Ok(c) => { live::net::send(root, by, c); } Err(e) => out["model_error"] = json!(e) }
}

fn list(root: &Path) -> Vec<Value> {
    fn walk(root: &Path, d: &Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let p = e.path();
            if e.file_name().to_string_lossy().starts_with('.') { continue; }
            if p.is_dir() { walk(root, &p, out); } else if let Ok(r) = p.strip_prefix(root) { out.push(r.to_string_lossy().replace('\\', "/")); }
        }
    }
    let mut all = vec![];
    walk(root, &root.join("models"), &mut all);
    all.sort();
    all.into_iter().filter_map(|rel| {
        let glb = sculpt::glb_path(&rel)?;
        let text = std::fs::read_to_string(root.join(&rel)).ok()?;
        Some(json!({"source": rel, "built": root.join(&glb).is_file(), "model": glb, "params": sculpt::params(&text)}))
    }).collect()
}
