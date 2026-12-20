//! Arquivos do projeto para o navegador do editor: listar, criar script e cena, renomear (corrigindo
//! as cenas que apontam para o arquivo) e lixeira em `.forja/trash`, com volta.
use crate::{Components, Scene, SceneSettings, ops};
use serde_json::json;
use std::path::Path;

pub type Res<T> = Result<T, String>;

/// Pastas do projeto que o navegador mostra, nesta ordem.
pub const DIRS: [&str; 7] = ["scenes", "scripts", "models", "images", "sounds", crate::data::DIR, crate::prefab::DIR];
/// Pastas que o jogo le: vao para o app do celular e para o Modo de teste. As que nao existem ficam de fora.
pub const GAME_DIRS: [&str; 14] = ["scenes", "scripts", "models", "animations", "animators", "images", "sounds", crate::lang::DIR, "particles", crate::material_lib::DIR, "styles", crate::data::DIR, crate::lang::OLD_DIR, crate::prefab::DIR];
pub const TRASH: &str = ".forja/trash";
/// Trash folder of projects made before the rename. `restore` still brings files back from it.
pub const OLD_TRASH: &str = ".forja/lixeira";
/// Conteudo de um script novo (TEXTS `codigo.novo_script.modelo`).
pub const SCRIPT_TEMPLATE: &str = "// Runs once when the object appears.\nfn on_start() {\n}\n\n// Runs every frame. dt = seconds since the last frame.\nfn on_update(dt) {\n}\n";

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    /// Caminho relativo a raiz, com `/`
    pub path: String,
    pub name: String,
    pub dir: bool,
    pub children: Vec<Node>,
}

/// Arvore das pastas do projeto. Pastas antes de arquivos; arquivos escondidos ficam de fora.
pub fn tree(root: &Path) -> Vec<Node> {
    DIRS.iter().filter(|d| root.join(d).is_dir()).map(|d| Node { path: d.to_string(), name: d.to_string(), dir: true, children: walk(root, d) }).collect()
}
fn walk(root: &Path, rel: &str) -> Vec<Node> {
    let mut v: Vec<Node> = std::fs::read_dir(root.join(rel)).into_iter().flatten().flatten().filter_map(|e| {
        let name = e.file_name().to_str()?.to_string();
        if name.starts_with('.') || name.contains(".tmp") { return None; }
        let path = format!("{rel}/{name}");
        let dir = e.path().is_dir();
        Some(Node { children: if dir { walk(root, &path) } else { vec![] }, path, name, dir })
    }).collect();
    v.sort_by(|a, b| b.dir.cmp(&a.dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    v
}

/// Nome de arquivo aceito: letras, numeros, `_`, `-` e espaco, sem comecar com ponto.
fn check_name(name: &str) -> Res<()> {
    let ok = !name.trim().is_empty() && name.len() <= 64 && !name.starts_with('.')
        && name.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | ' ' | '.'));
    if ok { Ok(()) } else { Err(format!("invalid name '{name}': use letters, numbers, _ or -")) }
}

/// Cria `scripts/<nome>.rhai` com o modelo. Devolve o caminho relativo.
pub fn new_script(root: &Path, name: &str) -> Res<String> {
    let name = name.trim().trim_end_matches(".rhai");
    check_name(name)?;
    let rel = format!("scripts/{name}.rhai");
    let p = ops::inside(root, &rel)?;
    if p.exists() { return Err(format!("{rel} already exists")); }
    ops::write(&p, SCRIPT_TEMPLATE)?;
    Ok(rel)
}

/// Cria `scenes/<nome>.scene.json` com camera e luz. Devolve o nome da cena.
pub fn new_scene(root: &Path, name: &str) -> Res<String> {
    let name = name.trim().trim_end_matches(".scene.json");
    check_name(name)?;
    if ops::scene_path(root, name)?.exists() { return Err(format!("the scene '{name}' already exists")); }
    let mut s = Scene { settings: SceneSettings::fresh(), objects: vec![] };
    ops::upsert(&mut s, &[
        json!({"id":"camera","position":[0,4,9],"rotation":[-18,0,0],"components":{"camera":{}}}),
        json!({"id":"sun","rotation":[-50,35,0],"components":{"light":{"kind":"directional","intensity":9000,"shadows":true}}}),
    ])?;
    ops::save_scene(root, name, &s)?;
    Ok(name.to_string())
}

/// Caminhos de arquivo que um objeto usa, para trocar ao renomear.
fn paths(c: &mut Components, f: &mut impl FnMut(&mut String)) {
    if let Some(m) = &mut c.model { f(&mut m.path); m.animations_from.iter_mut().chain(m.animation_sets.values_mut()).for_each(&mut *f); }
    if let Some(m) = &mut c.sprite { f(&mut m.image); }
    if let Some(m) = &mut c.tilemap { f(&mut m.image); }
    if let Some(m) = &mut c.mesh && let Some(t) = &mut m.texture { f(t); }
    if let Some(m) = &mut c.script { f(&mut m.path); }
    if let Some(m) = &mut c.audio { f(&mut m.path); }
    if let Some(a) = &mut c.animator && let Some(p) = &mut a.controller { f(p); }
    crate::terrain::paths(c, f);
    crate::scatter::paths(c, f);
}

/// Resultado de renomear: caminho novo, cenas corrigidas e scripts que citam o nome antigo em texto.
#[derive(Debug, Clone, PartialEq)]
pub struct Renamed { pub path: String, pub scenes: Vec<String>, pub scripts: Vec<String> }

/// Renomeia um arquivo na mesma pasta. `to` e o nome novo; sem extensao, mantem a antiga.
/// Cenas que apontam para o arquivo sao corrigidas; renomear a cena inicial atualiza o forja.json.
pub fn rename(root: &Path, from: &str, to: &str) -> Res<Renamed> {
    let src = ops::inside(root, from)?;
    if !src.is_file() { return Err(format!("'{from}' is not a file")); }
    let (dir, old) = from.rsplit_once('/').ok_or("only files inside the project folders")?;
    let ext = [".scene.json", ".rhai"].into_iter().find(|e| old.ends_with(e)).map(String::from)
        .or_else(|| old.rsplit_once('.').map(|(_, e)| format!(".{e}"))).unwrap_or_default();
    let to = to.trim();
    let new = if !ext.is_empty() && !to.ends_with(&ext) { format!("{to}{ext}") } else { to.to_string() };
    check_name(new.trim_end_matches(&ext))?;
    let rel = format!("{dir}/{new}");
    if rel == from { return Ok(Renamed { path: rel, scenes: vec![], scripts: vec![] }); }
    let dst = ops::inside(root, &rel)?;
    if dst.exists() { return Err(format!("{rel} already exists")); }
    std::fs::rename(&src, &dst).map_err(|e| e.to_string())?;
    // A model made from text (<name>.sculta builds <name>.glb) keeps its text beside it, with the same name.
    let pair = |p: &Path| p.extension().is_some_and(|e| e == "glb").then(|| p.with_extension("sculta"));
    if let (Some(a), Some(b)) = (pair(&src), pair(&dst)) && a.is_file() && !b.exists() { std::fs::rename(&a, &b).map_err(|e| e.to_string())?; }

    let mut scenes = vec![];
    if let (Some(a), Some(b)) = (from.strip_prefix("scenes/").and_then(|s| s.strip_suffix(".scene.json")), rel.strip_prefix("scenes/").and_then(|s| s.strip_suffix(".scene.json"))) {
        let mut p = ops::load_project(root)?;
        if p.start_scene == a {
            p.start_scene = b.into();
            ops::write(&root.join("forja.json"), &(serde_json::to_string_pretty(&p).unwrap() + "\n"))?;
        }
    }
    for name in ops::list_scenes(root) {
        let Ok(mut s) = ops::load_scene(root, &name) else { continue };
        let mut hit = false;
        for o in &mut s.objects { paths(&mut o.components, &mut |p| if p == from { *p = rel.clone(); hit = true; }); }
        if hit { ops::save_scene(root, &name, &s)?; scenes.push(name); }
    }
    let mut scripts = vec![];
    for n in tree(root).iter().filter(|n| n.path == "scripts").flat_map(|n| flatten(&n.children)) {
        if std::fs::read_to_string(root.join(&n)).is_ok_and(|t| t.contains(from)) { scripts.push(n); }
    }
    Ok(Renamed { path: rel, scenes, scripts })
}
fn flatten(v: &[Node]) -> Vec<String> { v.iter().flat_map(|n| if n.dir { flatten(&n.children) } else { vec![n.path.clone()] }).collect() }

/// Move para `.forja/trash/<hora>/<caminho>`. Devolve o caminho na lixeira, para `restore`.
pub fn trash(root: &Path, rel: &str) -> Res<String> {
    let src = ops::inside(root, rel)?;
    if !src.exists() { return Err(format!("'{rel}' does not exist")); }
    if DIRS.contains(&rel) { return Err(format!("the folder {rel} is part of the project")); }
    if let Some(s) = rel.strip_prefix("scenes/").and_then(|s| s.strip_suffix(".scene.json")) && ops::load_project(root).is_ok_and(|p| p.start_scene == s) {
        return Err(format!("'{s}' is the start scene; choose another start scene first"));
    }
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let to = format!("{TRASH}/{stamp}/{rel}");
    let dst = root.join(&to);
    std::fs::create_dir_all(dst.parent().unwrap()).map_err(|e| e.to_string())?;
    std::fs::rename(&src, &dst).map_err(|e| format!("could not move {rel}: {e}"))?;
    Ok(to)
}

/// Devolve da lixeira para o lugar de origem. Devolve o caminho original.
pub fn restore(root: &Path, trashed: &str) -> Res<String> {
    let rest = [TRASH, OLD_TRASH].into_iter().find_map(|t| trashed.strip_prefix(t)?.strip_prefix('/')).ok_or("not in the trash")?;
    let rel = rest.split_once('/').map(|(_, r)| r).ok_or("invalid trash path")?;
    let dst = ops::inside(root, rel)?;
    if dst.exists() { return Err(format!("another {rel} already exists")); }
    if let Some(d) = dst.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    std::fs::rename(root.join(trashed), &dst).map_err(|e| e.to_string())?;
    Ok(rel.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("forja-files-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Teste", "com.teste.jogo").unwrap();
        root
    }

    #[test]
    fn lists_folders_and_files() {
        let root = project("tree");
        new_script(&root, "player").unwrap();
        std::fs::write(root.join("scripts/.escondido"), "").unwrap();
        std::fs::create_dir_all(root.join(crate::prefab::DIR)).unwrap();
        std::fs::write(root.join("prefabs/coin.prefab.json"), r#"{"objects":[{"id":"coin"}]}"#).unwrap();
        let t = tree(&root);
        assert_eq!(t.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["scenes", "scripts", "models", "images", "sounds", "prefabs"]);
        assert_eq!(t[5].children[0].path, "prefabs/coin.prefab.json");
        assert!(trash(&root, "prefabs").is_err(), "a pasta do projeto fica");
        assert_eq!(t[1].children.iter().map(|n| n.path.as_str()).collect::<Vec<_>>(), ["scripts/player.rhai"]);
        assert_eq!(t[0].children[0].path, "scenes/main.scene.json");
    }
    #[test]
    fn creates_script_and_scene() {
        let root = project("create");
        assert_eq!(new_script(&root, "inimigo.rhai").unwrap(), "scripts/inimigo.rhai");
        assert_eq!(std::fs::read_to_string(root.join("scripts/inimigo.rhai")).unwrap(), SCRIPT_TEMPLATE);
        assert!(crate::validate::syntax_error(SCRIPT_TEMPLATE).is_none());
        assert!(new_script(&root, "inimigo").is_err(), "ja existe");
        assert!(new_script(&root, "../fora").is_err());
        assert_eq!(new_scene(&root, "fase2").unwrap(), "fase2");
        let s = ops::load_scene(&root, "fase2").unwrap();
        assert!(crate::validate::validate(&root, &s).iter().all(|i| i.level != "error"));
    }
    #[test]
    fn rename_fixes_scenes() {
        let root = project("rename");
        let rel = new_script(&root, "player").unwrap();
        let mut s = ops::load_scene(&root, "main").unwrap();
        ops::upsert(&mut s, &[json!({"id": "p", "components": {"script": {"path": rel}}})]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        std::fs::write(root.join("scripts/outro.rhai"), "// usa scripts/player.rhai").unwrap();
        let r = rename(&root, "scripts/player.rhai", "jogador").unwrap();
        assert_eq!(r.path, "scripts/jogador.rhai");
        assert_eq!(r.scenes, ["main"]);
        assert_eq!(r.scripts, ["scripts/outro.rhai"]);
        let s = ops::load_scene(&root, "main").unwrap();
        assert_eq!(s.objects.iter().find(|o| o.id == "p").unwrap().components.script.as_ref().unwrap().path, "scripts/jogador.rhai");
        assert!(rename(&root, "scripts/jogador.rhai", "outro").is_err(), "nome ocupado");
    }
    #[test]
    fn rename_start_scene_updates_project() {
        let root = project("rename_start");
        rename(&root, "scenes/main.scene.json", "inicio").unwrap();
        assert_eq!(ops::load_project(&root).unwrap().start_scene, "inicio");
        assert!(ops::scene_path(&root, "inicio").unwrap().exists());
    }
    #[test]
    fn trash_and_restore() {
        let root = project("trash");
        let rel = new_script(&root, "velho").unwrap();
        let t = trash(&root, &rel).unwrap();
        assert!(!root.join(&rel).exists() && root.join(&t).exists());
        assert_eq!(restore(&root, &t).unwrap(), rel);
        assert!(root.join(&rel).exists());
        assert!(trash(&root, "scenes/main.scene.json").is_err(), "cena inicial fica");
        assert!(trash(&root, "scripts").is_err(), "pasta do projeto fica");
        assert!(trash(&root, "../fora").is_err());
        assert!(t.starts_with(".forja/trash/"), "{t}");
        // Old project: what was trashed in .forja/lixeira still comes back.
        let old = format!("{OLD_TRASH}/1765900000000/{rel}");
        std::fs::create_dir_all(root.join(&old).parent().unwrap()).unwrap();
        std::fs::rename(root.join(&rel), root.join(&old)).unwrap();
        assert_eq!(restore(&root, &old).unwrap(), rel);
        assert!(root.join(&rel).exists());
        assert!(restore(&root, "scripts/velho.rhai").is_err(), "outside the trash");
    }
}
