//! Leitura, escrita e edicao de projetos. Toda edicao passa por JSON Merge Patch (RFC 7396).
use crate::*;
use serde_json::{Value, json};
use std::path::{Component, Path, PathBuf};

pub type Res<T> = Result<T, String>;

pub fn merge(target: &mut Value, patch: &Value) {
    let Value::Object(p) = patch else { *target = patch.clone(); return };
    if !target.is_object() { *target = json!({}); }
    let t = target.as_object_mut().unwrap();
    for (k, v) in p {
        if v.is_null() { t.shift_remove(k); } else { merge(t.entry(k.clone()).or_insert(Value::Null), v); }
    }
}

/// Caminho dentro do projeto. Recusa caminhos absolutos e "..".
pub fn inside(root: &Path, rel: &str) -> Res<PathBuf> {
    let p = Path::new(rel);
    if rel.is_empty() || !p.components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(format!("caminho invalido: '{rel}'. Use um caminho relativo dentro do projeto"));
    }
    Ok(root.join(p))
}

pub fn scene_path(root: &Path, name: &str) -> Res<PathBuf> { inside(root, &format!("scenes/{name}.scene.json")) }

fn read<T: serde::de::DeserializeOwned>(p: &Path) -> Res<T> {
    let s = std::fs::read_to_string(p).map_err(|e| format!("nao consegui ler {}: {e}", p.display()))?;
    serde_json::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))
}

/// Grava num arquivo temporario e troca, para nunca deixar um arquivo pela metade.
pub fn write(p: &Path, text: &str) -> Res<()> {
    if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    let tmp = p.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, p)).map_err(|e| format!("nao consegui gravar {}: {e}", p.display()))
}

pub fn load_project(root: &Path) -> Res<Project> { read(&root.join("forja.json")) }
pub fn load_scene(root: &Path, name: &str) -> Res<Scene> { read(&scene_path(root, name)?) }
pub fn save_scene(root: &Path, name: &str, s: &Scene) -> Res<()> {
    write(&scene_path(root, name)?, &(serde_json::to_string_pretty(s).unwrap() + "\n"))
}
pub fn list_scenes(root: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(root.join("scenes")).into_iter().flatten().flatten()
        .filter_map(|e| e.file_name().to_str()?.strip_suffix(".scene.json").map(String::from)).collect();
    v.sort();
    v
}

/// Cria ou altera objetos. Cada item precisa de "id"; null remove um campo ou componente.
/// Tudo ou nada: se um item falhar, a cena nao muda.
pub fn upsert(scene: &mut Scene, patches: &[Value]) -> Res<(Vec<String>, Vec<String>)> {
    let mut work = scene.clone();
    let (mut created, mut changed) = (vec![], vec![]);
    for (i, p) in patches.iter().enumerate() {
        let id = p.get("id").and_then(Value::as_str).filter(|s| !s.is_empty())
            .ok_or_else(|| format!("item {i}: falta o campo \"id\""))?.to_string();
        let slot = work.objects.iter().position(|o| o.id == id);
        let mut v = match slot { Some(n) => serde_json::to_value(&work.objects[n]).unwrap(), None => json!({}) };
        merge(&mut v, p);
        let obj: GameObject = serde_json::from_value(v).map_err(|e| format!("objeto '{id}': {e}"))?;
        match slot { Some(n) => { work.objects[n] = obj; changed.push(id) } None => { work.objects.push(obj); created.push(id) } }
    }
    *scene = work;
    Ok((created, changed))
}

/// Remove objetos e tudo que esta dentro deles.
pub fn remove(scene: &mut Scene, ids: &[String]) -> Res<Vec<String>> {
    for id in ids {
        if !scene.objects.iter().any(|o| &o.id == id) { return Err(format!("objeto '{id}' nao existe")); }
    }
    let mut gone = ids.to_vec();
    loop {
        let more: Vec<_> = scene.objects.iter()
            .filter(|o| !gone.contains(&o.id) && o.parent.as_ref().is_some_and(|p| gone.contains(p))).map(|o| o.id.clone()).collect();
        if more.is_empty() { break; }
        gone.extend(more);
    }
    scene.objects.retain(|o| !gone.contains(&o.id));
    Ok(gone)
}

/// Resumo curto, para uma IA entender a cena sem ler o arquivo todo.
pub fn summary(scene: &Scene) -> Value {
    json!({ "settings": scene.settings, "count": scene.objects.len(),
        "objects": scene.objects.iter().map(|o| {
            let mut v = json!({"id": o.id, "position": o.position, "components": o.components.names()});
            if let Some(p) = &o.parent { v["parent"] = json!(p); }
            if !o.active { v["template"] = json!(true); }
            if !o.tags.is_empty() { v["tags"] = json!(o.tags); }
            v
        }).collect::<Vec<_>>() })
}

pub fn create_project(root: &Path, name: &str, bundle_id: &str) -> Res<()> {
    if root.join("forja.json").exists() { return Err(format!("ja existe um projeto em {}", root.display())); }
    let p = Project { name: name.into(), bundle_id: bundle_id.into(), version: version(), start_scene: "main".into(), orientation: Orientation::Portrait, icon: None, main_language: "pt".into() };
    let mut s = Scene { settings: Default::default(), objects: vec![] };
    upsert(&mut s, &[
        json!({"id":"camera","position":[0,4,9],"rotation":[-18,0,0],"components":{"camera":{}}}),
        json!({"id":"sun","rotation":[-50,35,0],"components":{"light":{"kind":"directional","intensity":9000,"shadows":true}}}),
        json!({"id":"ground","position":[0,-0.5,0],"components":{"mesh":{"shape":"box","size":[20,1,20],"color":"#6fae5c"},"rigidbody":{"kind":"static"},"collider":{}}}),
    ])?;
    for d in ["scripts", "sounds", "models", "images"] { std::fs::create_dir_all(root.join(d)).map_err(|e| e.to_string())?; }
    save_scene(root, "main", &s)?;
    write(&root.join("forja.json"), &(serde_json::to_string_pretty(&p).unwrap() + "\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> Scene { Scene { settings: Default::default(), objects: vec![] } }

    #[test]
    fn patch_changes_only_what_was_sent() {
        let mut s = scene();
        upsert(&mut s, &[json!({"id":"a","position":[1,2,3],"components":{"mesh":{"shape":"box","color":"#ff0000"},"collider":{}}})]).unwrap();
        upsert(&mut s, &[json!({"id":"a","components":{"mesh":{"metallic":0.5},"collider":null}})]).unwrap();
        let o = &s.objects[0];
        assert_eq!(o.position, [1.0, 2.0, 3.0]);
        assert_eq!(o.components.mesh.as_ref().unwrap().color, "#ff0000");
        assert_eq!(o.components.mesh.as_ref().unwrap().metallic, 0.5);
        assert!(o.components.collider.is_none());
    }
    #[test]
    fn bad_item_leaves_scene_untouched() {
        let mut s = scene();
        let e = upsert(&mut s, &[json!({"id":"ok"}), json!({"id":"bad","components":{"mesh":{"shap":"box"}}})]).unwrap_err();
        assert!(e.contains("bad") && e.contains("shap"), "{e}");
        assert!(s.objects.is_empty());
    }
    #[test]
    fn remove_takes_children() {
        let mut s = scene();
        upsert(&mut s, &[json!({"id":"a"}), json!({"id":"b","parent":"a"}), json!({"id":"c","parent":"b"}), json!({"id":"d"})]).unwrap();
        remove(&mut s, &["a".into()]).unwrap();
        assert_eq!(s.objects.len(), 1);
    }
    #[test]
    fn paths_stay_inside() {
        for p in ["../x", "/etc/passwd", "a/../../b", ""] { assert!(inside(Path::new("/p"), p).is_err(), "{p}"); }
        assert!(inside(Path::new("/p"), "scripts/a.rhai").is_ok());
    }
    #[test]
    fn colors() {
        assert_eq!(parse_color("#ff0000"), Some([1.0, 0.0, 0.0, 1.0]));
        assert_eq!(parse_color("red"), None);
        assert_eq!(parse_color("#é0000"), None);
    }
}
