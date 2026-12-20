//! Leitura, escrita e edicao de projetos. Toda edicao passa por JSON Merge Patch (RFC 7396).
use crate::*;
use serde_json::{Value, json};
use std::{collections::{HashMap, HashSet}, path::{Component, Path, PathBuf}};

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
        return Err(format!("invalid path: '{rel}'. Use a relative path inside the project"));
    }
    Ok(root.join(p))
}

pub fn scene_path(root: &Path, name: &str) -> Res<PathBuf> { inside(root, &format!("scenes/{name}.scene.json")) }

fn read<T: serde::de::DeserializeOwned>(p: &Path) -> Res<T> {
    let s = std::fs::read_to_string(p).map_err(|e| format!("could not read {}: {e}", p.display()))?;
    serde_json::from_str(&s).map_err(|e| format!("{}: {e}", p.display()))
}

/// Grava num arquivo temporario e troca, para nunca deixar um arquivo pela metade.
pub fn write(p: &Path, text: &str) -> Res<()> {
    if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    let tmp = p.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, p)).map_err(|e| format!("could not save {}: {e}", p.display()))
}

pub fn load_project(root: &Path) -> Res<Project> { read(&root.join("forja.json")) }
pub fn load_scene(root: &Path, name: &str) -> Res<Scene> {
    let p = scene_path(root, name)?;
    let s = std::fs::read_to_string(&p).map_err(|e| format!("could not read {}: {e}", p.display()))?;
    parse_scene(root, &s).map_err(|e| format!("{}: {e}", p.display()))
}
pub fn save_scene(root: &Path, name: &str, s: &Scene) -> Res<()> { write(&scene_path(root, name)?, &scene_text(root, s)?) }
/// Scene from the file text, with the prefab instances expanded. A scene without prefabs is read as before, at no extra cost.
pub fn parse_scene(root: &Path, text: &str) -> Res<Scene> {
    if !text.contains("\"prefab\"") { return serde_json::from_str(text).map_err(|e| e.to_string()); }
    prefab::expand(serde_json::from_str(text).map_err(|e| e.to_string())?, &mut prefab::Prefabs::new(root))
}
/// The exact text that save_scene writes: instances keep only their root and what changed.
pub fn scene_text(root: &Path, s: &Scene) -> Res<String> {
    if !s.objects.iter().any(|o| o.prefab.is_some()) { return Ok(serde_json::to_string_pretty(s).unwrap() + "\n"); }
    Ok(serde_json::to_string_pretty(&prefab::collapse(s, &mut prefab::Prefabs::new(root))?).unwrap() + "\n")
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
    // Indice por nome: com milhares de objetos, procurar um por um custa mais que a edicao.
    let mut at: HashMap<String, usize> = scene.objects.iter().enumerate().rev().map(|(n, o)| (o.id.clone(), n)).collect();
    // As mudancas ficam a parte ate todas darem certo: nao precisa copiar a cena.
    let (old, mut edited, mut fresh) = (scene.objects.len(), HashMap::<usize, GameObject>::new(), Vec::<GameObject>::new());
    let (mut created, mut changed) = (vec![], vec![]);
    for (i, p) in patches.iter().enumerate() {
        let id = p.get("id").and_then(Value::as_str).filter(|s| !s.is_empty())
            .ok_or_else(|| format!("item {i}: the \"id\" field is missing"))?.to_string();
        let slot = at.get(&id).copied();
        let mut v = match slot { Some(n) => serde_json::to_value(if n < old { edited.get(&n).unwrap_or(&scene.objects[n]) } else { &fresh[n - old] }).unwrap(), None => json!({}) };
        merge(&mut v, p);
        let obj: GameObject = serde_json::from_value(v).map_err(|e| format!("object '{id}': {e}"))?;
        match slot {
            Some(n) if n < old => { edited.insert(n, obj); changed.push(id) }
            Some(n) => { fresh[n - old] = obj; changed.push(id) }
            None => { at.insert(id.clone(), old + fresh.len()); fresh.push(obj); created.push(id) }
        }
    }
    for (n, o) in edited { scene.objects[n] = o; }
    scene.objects.append(&mut fresh);
    Ok((created, changed))
}

/// Remove objetos e tudo que esta dentro deles.
pub fn remove(scene: &mut Scene, ids: &[String]) -> Res<Vec<String>> {
    let all: HashSet<&str> = scene.objects.iter().map(|o| o.id.as_str()).collect();
    for id in ids {
        if !all.contains(id.as_str()) { return Err(format!("object '{id}' does not exist")); }
    }
    let mut kids: HashMap<&str, Vec<&str>> = HashMap::new();
    for o in &scene.objects { if let Some(p) = &o.parent { kids.entry(p).or_default().push(&o.id); } }
    let (mut gone, mut seen) = (ids.to_vec(), ids.iter().cloned().collect::<HashSet<String>>());
    let mut i = 0;
    while i < gone.len() {
        for k in kids.get(gone[i].as_str()).into_iter().flatten() { if seen.insert(k.to_string()) { gone.push(k.to_string()); } }
        i += 1;
    }
    scene.objects.retain(|o| !seen.contains(&o.id));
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
    if root.join("forja.json").exists() { return Err(format!("there is already a project in {}", root.display())); }
    let p = Project { name: name.into(), bundle_id: bundle_id.into(), version: version(), start_scene: "main".into(), orientation: Orientation::Portrait, icon: None, main_language: "pt".into(), splash: None, names: Default::default(), android: Default::default(), ios: Default::default(), services: Default::default(), lightmap: Default::default(), ui_blend: Default::default(), build: Default::default() };
    let mut s = Scene { settings: SceneSettings::fresh(), objects: vec![] };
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
