//! Arquivos do projeto pelo MCP: ler (imagem volta como imagem), trazer imagens, sons e modelos,
//! renomear, mandar para a lixeira e trazer de volta, e renomear objetos sem quebrar quem os cita.
use crate::api::{Res, writing};
use forja_core::{files, history, live, ops, rename};
use serde_json::{Value, json};
use std::path::Path;

/// Pastas que aceitam arquivos trazidos de fora e as extensoes que o motor sabe abrir.
pub const ASSETS: [(&str, &[&str]); 3] = [("images", &["png", "jpg", "jpeg"]), ("sounds", &["ogg", "wav"]), ("models", &["glb", "gltf", "bin"])];
/// Maior arquivo aceito, em bytes.
const MAX: u64 = 50 << 20;
/// Texto devolvido por inteiro ate este tamanho.
const TEXT_MAX: usize = 200_000;

fn ext(path: &str) -> String { path.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default() }
pub fn is_image(path: &str) -> bool { matches!(ext(path).as_str(), "png" | "jpg" | "jpeg") }

/// Le um arquivo do projeto. Texto volta inteiro; imagem volta com `image: true` (o MCP anexa a imagem);
/// o resto, so o tamanho.
pub fn read(root: &Path, path: &str) -> Res {
    ops::load_project(root)?;
    let p = ops::inside(root, path)?;
    if p.is_dir() { return Ok(json!({"path": path, "dir": true, "files": list(root, path)})); }
    let bytes = std::fs::read(&p).map_err(|e| format!("could not read '{path}': {e}"))?;
    if is_image(path) { return Ok(json!({"path": path, "bytes": bytes.len(), "image": true})); }
    match String::from_utf8(bytes) {
        Ok(t) if t.len() <= TEXT_MAX => Ok(json!({"path": path, "text": t})),
        Ok(t) => {
            let cut = (0..=TEXT_MAX).rev().find(|i| t.is_char_boundary(*i)).unwrap_or(0);
            Ok(json!({"path": path, "text": &t[..cut], "truncated": true, "bytes": t.len()}))
        }
        Err(e) => Ok(json!({"path": path, "bytes": e.as_bytes().len(), "binary": true})),
    }
}

fn list(root: &Path, dir: &str) -> Vec<String> {
    fn walk(root: &Path, d: &Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let p = e.path();
            if e.file_name().to_string_lossy().starts_with('.') { continue; }
            if p.is_dir() { walk(root, &p, out); } else if let Ok(r) = p.strip_prefix(root) { out.push(r.to_string_lossy().replace('\\', "/")); }
        }
    }
    let mut out = vec![];
    walk(root, &root.join(dir), &mut out);
    out.sort();
    out
}

/// Confere a pasta, o nome e a extensao de um arquivo trazido de fora.
fn check_target(path: &str) -> Result<(), String> {
    if path.starts_with("models/") && convertible(path) { return Ok(()); }
    let (dir, exts) = ASSETS.iter().find(|(d, _)| path.starts_with(&format!("{d}/"))).copied()
        .ok_or_else(|| format!("'{path}': only images/, sounds/ or models/ (scripts: script_write; scenes: scene_edit; texts: language_set)"))?;
    if !exts.contains(&ext(path).as_str()) { return Err(format!("'{path}': em {dir}/ use {}", exts.join(", "))); }
    let ok = path.split('/').all(|s| !s.is_empty() && !s.starts_with('.') && s.len() <= 64 && s.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | ' ' | '.')));
    if ok { Ok(()) } else { Err(format!("invalid name '{path}': use letters, digits, _ or -")) }
}

/// O conteudo combina com a extensao? Pega pagina de erro salva como .png e afins.
fn check_content(path: &str, b: &[u8]) -> Result<(), String> {
    let ok = match ext(path).as_str() {
        "png" => b.starts_with(b"\x89PNG"),
        "jpg" | "jpeg" => b.starts_with(&[0xFF, 0xD8]),
        "ogg" => b.starts_with(b"OggS"),
        "wav" => b.len() > 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WAVE",
        "glb" => b.starts_with(b"glTF"),
        "gltf" => serde_json::from_slice::<Value>(b).is_ok(),
        _ => true,
    };
    if ok { Ok(()) } else { Err(format!("the content is not a real {} (it starts with {:?})", ext(path), String::from_utf8_lossy(&b[..b.len().min(16)]))) }
}

/// Bytes de uma fonte: endereco http(s), arquivo no computador ou base64.
fn fetch(from: Option<&str>, base64: Option<&str>) -> Result<Vec<u8>, String> {
    use base64::Engine;
    match (from.map(str::trim).filter(|s| !s.is_empty()), base64.map(str::trim).filter(|s| !s.is_empty())) {
        (Some(_), Some(_)) => Err("use from or base64, not both".into()),
        (None, None) => Err("say where the file comes from: from (a web address or a path on this computer) or base64".into()),
        (None, Some(b)) => {
            let b = b.split_once("base64,").map(|(_, r)| r).unwrap_or(b);
            base64::engine::general_purpose::STANDARD.decode(b.split_whitespace().collect::<String>()).map_err(|e| format!("invalid base64: {e}"))
        }
        (Some(u), None) if u.starts_with("https://") || u.starts_with("http://") => {
            let tmp = std::env::temp_dir().join(format!("forja-baixar-{}-{}", std::process::id(), history::now_ms()));
            let st = std::process::Command::new("curl").args(["-fsSL", "--max-time", "120", "--max-filesize", &MAX.to_string(), "-o"]).arg(&tmp).arg(u)
                .status().map_err(|e| format!("could not run curl: {e}"))?;
            let b = std::fs::read(&tmp);
            let _ = std::fs::remove_file(&tmp);
            if !st.success() { return Err(format!("could not download {u} (curl exited with {st}). Check the address and the internet connection")); }
            b.map_err(|e| e.to_string())
        }
        (Some(p), None) => {
            let p = Path::new(p);
            if !p.is_absolute() { return Err("from must be an https:// address or a full path on this computer".into()); }
            if std::fs::metadata(p).map(|m| m.len()).unwrap_or(0) > MAX { return Err(format!("file is larger than {} MB", MAX >> 20)); }
            std::fs::read(p).map_err(|e| format!("could not read {}: {e}", p.display()))
        }
    }
}

/// Arquivos do Firebase e a plataforma de cada um (o nome e o que o console do Firebase baixa).
const FIREBASE: [(&str, &str); 2] = [("config/google-services.json", "android"), ("config/GoogleService-Info.plist", "ios")];

/// Grava o arquivo de configuracao do Firebase em config/ e liga `services.firebase.<android|ios>` no forja.json.
fn firebase(root: &Path, path: &str, os: &str, b: &[u8]) -> Res {
    let _w = writing();
    let mut p = ops::load_project(root)?;
    let ok = match os {
        "android" => serde_json::from_slice::<Value>(b).is_ok_and(|v| v.get("project_info").is_some() && v.get("client").is_some()),
        _ => (b.starts_with(b"<?xml") || b.starts_with(b"bplist")) && String::from_utf8_lossy(b).contains("GOOGLE_APP_ID"),
    };
    if !ok { return Err(format!("this is not the Firebase {}; download it from the Firebase console, in Project settings > Your apps", path.trim_start_matches("config/"))); }
    let f = ops::inside(root, path)?;
    let mut out = json!({"written": path});
    if f.exists() { out["old_in_trash"] = json!(files::trash(root, path)?); }
    if let Some(d) = f.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    std::fs::write(&f, b).map_err(|e| format!("could not save {path}: {e}"))?;
    if os == "android" { p.services.firebase.android = Some(path.into()) } else { p.services.firebase.ios = Some(path.into()) }
    ops::write(&root.join("forja.json"), &(serde_json::to_string_pretty(&p).unwrap() + "\n"))?;
    out["linked"] = json!(format!("services.firebase.{os}"));
    out["hint"] = json!("turn the services on with project_update: {\"services\": {\"firebase\": {\"analytics\": true, \"crashlytics\": true}}}");
    Ok(out)
}

/// Modelos que viram .glb na entrada (o jogo so le glTF).
fn convertible(path: &str) -> bool { matches!(forja_import::kind(Path::new(path)), Some(k) if k != forja_import::Kind::Gltf) }

/// Traz uma imagem, som ou modelo para o projeto. Se ja existe, o antigo vai para a lixeira. Modelo FBX,
/// OBJ, STL (ou .blend, .dae, .3ds, .ply com o Blender instalado) vira um .glb com o mesmo nome.
pub fn add(root: &Path, by: &str, path: &str, from: Option<&str>, base64: Option<&str>) -> Res {
    if let Some((_, os)) = FIREBASE.iter().find(|(p, _)| *p == path) { return firebase(root, path, os, &fetch(from, base64)?); }
    if path.starts_with("models/") && convertible(path) {
        let bytes = fetch(from, base64)?;
        let tmp = std::env::temp_dir().join(format!("forja-modelo-{}-{}", std::process::id(), history::now_ms()));
        std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
        let src = tmp.join(path.rsplit('/').next().unwrap_or("modelo"));
        std::fs::write(&src, &bytes).map_err(|e| e.to_string())?;
        let to = format!("{}.glb", path.rsplit_once('.').map(|(a, _)| a).unwrap_or(path));
        let r = import(root, by, &[src], Some(&to), forja_import::Options::default());
        let _ = std::fs::remove_dir_all(&tmp);
        return r;
    }
    let _w = writing();
    ops::load_project(root)?;
    check_target(path)?;
    let bytes = fetch(from, base64)?;
    if bytes.is_empty() { return Err("the file is empty".into()); }
    if bytes.len() as u64 > MAX { return Err(format!("file is larger than {} MB", MAX >> 20)); }
    check_content(path, &bytes)?;
    let p = ops::inside(root, path)?;
    let mut out = json!({"written": path, "bytes": bytes.len()});
    if p.exists() { out["old_in_trash"] = json!(files::trash(root, path)?); }
    if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    std::fs::write(&p, &bytes).map_err(|e| format!("could not save {path}: {e}"))?;
    live::net::send(root, by, live::Change::Asset { path: path.into() });
    Ok(out)
}

/// Converte um ou varios modelos do computador num .glb dentro de models/. Varios FBX do mesmo esqueleto
/// (personagem do Mixamo e as animacoes) viram um modelo so, com uma animacao por arquivo, nomeada pelo
/// arquivo. `to` sem isto: models/<nome do personagem>.glb. Se ja existe, o antigo vai para a lixeira.
pub fn import(root: &Path, by: &str, inputs: &[std::path::PathBuf], to: Option<&str>, mut opt: forja_import::Options) -> Res {
    let _w = writing();
    ops::load_project(root)?;
    if inputs.is_empty() { return Err("the model file is missing".into()); }
    for i in inputs {
        if !i.is_file() { return Err(format!("{} does not exist", i.display())); }
        if forja_import::kind(i).is_none() { return Err(format!("{}: format not supported; use glb, gltf, fbx, obj, stl (or blend, dae, 3ds, ply with Blender)", i.display())); }
    }
    let group = forja_import::mixamo_group(inputs);
    if inputs.len() > 1 {
        if group.is_none() { return Err("several files only merge when they are FBX files of the same skeleton, with one character with a mesh (Mixamo: 1 'With Skin' and the 'Without Skin' animations). Import one at a time".into()); }
        opt.merge_animations = true;
    }
    let skin = group.as_ref().map_or(&inputs[0], |g| &g.skin);
    let stem: String = skin.file_stem().and_then(|s| s.to_str()).unwrap_or("modelo").chars().map(|c| if c.is_alphanumeric() || c == '-' { c } else { '_' }).collect();
    let rel = to.map(str::to_string).unwrap_or_else(|| format!("models/{stem}.glb"));
    if !rel.starts_with("models/") || !rel.ends_with(".glb") { return Err(format!("'{rel}': the model goes in models/ and ends in .glb")); }
    check_target(&rel)?;
    let dst = ops::inside(root, &rel)?;
    let tmp = std::env::temp_dir().join(format!("forja-import-{}-{}.glb", std::process::id(), history::now_ms()));
    let rep = forja_import::to_glb(inputs, &tmp, &opt)?;
    let mut out = serde_json::to_value(&rep).map_err(|e| e.to_string())?;
    if dst.exists() { out["old_in_trash"] = json!(files::trash(root, &rel)?); }
    if let Some(d) = dst.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    if std::fs::rename(&tmp, &dst).is_err() {
        std::fs::copy(&tmp, &dst).map_err(|e| format!("could not save {rel}: {e}"))?;
        let _ = std::fs::remove_file(&tmp);
    }
    live::net::send(root, by, live::Change::Asset { path: rel.clone() });
    out["glb"] = json!(rel);
    out["clips"] = json!(rep.clips.iter().map(|(n, s)| json!({"name": n, "seconds": (*s as f64 * 100.0).round() / 100.0})).collect::<Vec<_>>());
    out["hint"] = json!(format!("use {{\"model\": {{\"path\": \"{rel}\"}}}} on the object and play_animation(id, name) with the clip names"));
    Ok(out)
}

/// Como [`import`], com arquivos do computador (caminho completo) ou enderecos https:// (baixados antes).
pub fn import_from(root: &Path, by: &str, files: &[String], to: Option<&str>, opt: forja_import::Options) -> Res {
    let tmp = std::env::temp_dir().join(format!("forja-baixados-{}-{}", std::process::id(), history::now_ms()));
    let mut paths = vec![];
    for f in files {
        if f.starts_with("https://") || f.starts_with("http://") {
            let name = f.split(['?', '#']).next().unwrap_or(f).rsplit('/').next().filter(|n| !n.is_empty()).unwrap_or("modelo").to_string();
            std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
            let p = tmp.join(&name);
            std::fs::write(&p, fetch(Some(f), None)?).map_err(|e| e.to_string())?;
            paths.push(p);
        } else {
            let p = std::path::PathBuf::from(f);
            if !p.is_absolute() { return Err(format!("'{f}': use the full path on this computer or an https:// address")); }
            paths.push(p);
        }
    }
    let r = import(root, by, &paths, to, opt);
    let _ = std::fs::remove_dir_all(&tmp);
    r
}

/// Objetos (cena/id) cujos campos citam este arquivo.
fn users(root: &Path, path: &str) -> Vec<String> {
    let needle = json!(path).to_string();
    ops::list_scenes(root).into_iter().flat_map(|n| {
        let objs = ops::load_scene(root, &n).map(|s| s.objects).unwrap_or_default();
        objs.into_iter().filter(|o| serde_json::to_string(&o.components).is_ok_and(|t| t.contains(&needle))).map(move |o| format!("{n}/{}", o.id)).collect::<Vec<_>>()
    }).collect()
}

/// Renomeia um arquivo na mesma pasta e corrige as cenas que apontam para ele.
pub fn rename_file(root: &Path, by: &str, from: &str, to: &str) -> Res {
    let _w = writing();
    ops::load_project(root)?;
    let r = files::rename(root, from, to)?;
    if r.path != from {
        live::net::send(root, by, live::Change::Removed { path: from.into() });
        live::net::send(root, by, live::Change::Asset { path: r.path.clone() });
    }
    let mut out = json!({"path": r.path, "scenes_fixed": r.scenes});
    if !r.scripts.is_empty() { out["scripts_citing_old_path"] = json!(r.scripts); out["hint"] = json!("these scripts mention the old path as text; fix them with script_write"); }
    Ok(out)
}

/// Manda para a lixeira (.forja/lixeira). Avisa quem ainda usa o arquivo.
pub fn delete(root: &Path, by: &str, path: &str) -> Res {
    let _w = writing();
    ops::load_project(root)?;
    let used = users(root, path);
    let t = files::trash(root, path)?;
    live::net::send(root, by, live::Change::Removed { path: path.into() });
    let mut out = json!({"trashed": t, "hint": "file_restore with this path brings it back"});
    if !used.is_empty() { out["still_used_by"] = json!(used); }
    Ok(out)
}

pub fn restore(root: &Path, by: &str, trashed: &str) -> Res {
    let _w = writing();
    ops::load_project(root)?;
    let p = files::restore(root, trashed)?;
    live::net::send(root, by, live::Change::Asset { path: p.clone() });
    Ok(json!({"restored": p}))
}

/// Renomeia um objeto e corrige quem o cita: pai, camera, juntas, rodas, parametros de script e, com
/// `scripts`, o texto dos scripts que usam o nome (como no editor).
pub fn rename_object(root: &Path, by: &str, scene: &str, from: &str, to: &str, scripts: bool) -> Res {
    let _w = writing();
    ops::load_project(root)?;
    let to = to.trim();
    let before = ops::load_scene(root, scene)?;
    let mut s = before.clone();
    rename::object(&mut s, from, to)?;
    let params: Vec<String> = s.objects.iter_mut().filter_map(|o| (rename::params(o, from, Some(to)) > 0).then(|| o.id.clone())).collect();
    ops::save_scene(root, scene, &s)?;
    let change = history::scene_change(scene, Some(before), &s, &[], &[], &[]);
    if let Some(history::Change::SceneEdit { redo, .. }) = &change { live::net::send(root, by, (**redo).clone()); }
    let mut out = json!({"scene": scene, "renamed": [from, to], "params_fixed_in": params});
    if let Some(c) = change { match history::record(root, by, None, c) { Ok(n) => out["history"] = json!(n), Err(e) => out["history_error"] = json!(e) } }
    let citing: Vec<String> = list(root, "scripts").into_iter().filter(|f| f.ends_with(".rhai") && std::fs::read_to_string(root.join(f)).is_ok_and(|t| !rename::uses(&t, from).is_empty())).collect();
    let others: Vec<String> = ops::list_scenes(root).into_iter().filter(|n| n != scene && ops::load_scene(root, n).is_ok_and(|x| x.objects.iter().any(|o| o.id == from))).collect();
    if scripts {
        let mut fixed = vec![];
        for f in &citing {
            let p = root.join(f);
            let Ok(old) = std::fs::read_to_string(&p) else { continue };
            let new = rename::replace(&old, from, to);
            ops::write(&p, &new)?;
            live::net::send(root, by, live::Change::Script { path: f.clone(), source: new.clone() });
            if let Some(c) = history::script_change(f, Some(old), &new) { let _ = history::record(root, by, None, c); }
            fixed.push(f.clone());
        }
        out["scripts_fixed"] = json!(fixed);
    } else if !citing.is_empty() {
        out["scripts_citing_old_name"] = json!(citing);
    }
    if !others.is_empty() { out["other_scenes_with_old_name"] = json!(others); out["hint"] = json!("other scenes have an object with the old name; the fixed scripts also apply to them"); }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine;

    fn project(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("forja-cli-files-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Teste", "com.teste.jogo").unwrap();
        root
    }
    const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 13, 10, 26, 10, 0, 0, 0, 13];

    #[test]
    fn add_read_rename_delete_restore() {
        let root = project("ciclo");
        let b64 = base64::engine::general_purpose::STANDARD.encode(PNG);
        assert!(add(&root, "mcp", "images/moeda.png", None, Some("isto nao e base64!")).is_err());
        assert!(add(&root, "mcp", "images/moeda.png", None, Some(&base64::engine::general_purpose::STANDARD.encode(b"<html>"))).unwrap_err().contains("not a real png"));
        assert!(add(&root, "mcp", "scripts/a.png", None, Some(&b64)).is_err(), "so nas pastas de arquivos");
        assert!(add(&root, "mcp", "images/a.gif", None, Some(&b64)).is_err(), "extensao que o motor nao abre");
        assert!(add(&root, "mcp", "images/../forja.json", None, Some(&b64)).is_err());
        assert_eq!(add(&root, "mcp", "images/moeda.png", None, Some(&format!("data:image/png;base64,{b64}"))).unwrap()["bytes"], json!(PNG.len()));
        // De um arquivo no computador, por cima do anterior: o antigo vai para a lixeira.
        let src = root.join("fora.png");
        std::fs::write(&src, PNG).unwrap();
        let r = add(&root, "mcp", "images/moeda.png", Some(src.to_str().unwrap()), None).unwrap();
        assert!(r["old_in_trash"].as_str().unwrap().starts_with(".forja/lixeira/"));
        assert!(add(&root, "mcp", "images/b.png", Some("fora.png"), None).is_err(), "caminho relativo nao");
        assert_eq!(read(&root, "images/moeda.png").unwrap()["image"], json!(true));
        assert!(read(&root, "scripts").unwrap()["dir"] == json!(true));

        let mut s = ops::load_scene(&root, "main").unwrap();
        ops::upsert(&mut s, &[json!({"id": "moeda", "components": {"sprite": {"image": "images/moeda.png"}}})]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        let r = rename_file(&root, "mcp", "images/moeda.png", "ouro").unwrap();
        assert_eq!(r["path"], json!("images/ouro.png"));
        assert_eq!(r["scenes_fixed"], json!(["main"]));
        let d = delete(&root, "mcp", "images/ouro.png").unwrap();
        assert_eq!(d["still_used_by"], json!(["main/moeda"]));
        assert!(!root.join("images/ouro.png").exists());
        assert_eq!(restore(&root, "mcp", d["trashed"].as_str().unwrap()).unwrap()["restored"], json!("images/ouro.png"));
        assert!(root.join("images/ouro.png").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn firebase_files_go_to_config_and_link_the_project() {
        let root = project("firebase");
        let json = br#"{"project_info": {"project_id": "jogo"}, "client": []}"#;
        let b64 = base64::engine::general_purpose::STANDARD.encode(json);
        assert!(add(&root, "mcp", "config/google-services.json", None, Some(&base64::engine::general_purpose::STANDARD.encode("{}"))).unwrap_err().contains("Firebase"));
        assert_eq!(add(&root, "mcp", "config/google-services.json", None, Some(&b64)).unwrap()["linked"], json!("services.firebase.android"));
        let plist = "<?xml version=\"1.0\"?><plist><dict><key>GOOGLE_APP_ID</key><string>1:2:ios:3</string></dict></plist>";
        add(&root, "mcp", "config/GoogleService-Info.plist", None, Some(&base64::engine::general_purpose::STANDARD.encode(plist))).unwrap();
        let p = ops::load_project(&root).unwrap();
        assert_eq!((p.services.firebase.android.as_deref(), p.services.firebase.ios.as_deref()), (Some("config/google-services.json"), Some("config/GoogleService-Info.plist")));
        assert!(forja_core::services::check(&root, &p.services).is_empty());
        assert!(add(&root, "mcp", "config/outro.json", None, Some(&b64)).is_err(), "so os dois arquivos do Firebase");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn models_become_glb() {
        let root = project("modelo");
        let obj = "v 0 0 0\nv 1 0 0\nv 0 1 0\nv 0 0 1\nf 1 2 3\nf 1 2 4\nf 1 3 4\nf 2 3 4\n";
        let b64 = base64::engine::general_purpose::STANDARD.encode(obj);
        let r = add(&root, "mcp", "models/piramide.obj", None, Some(&b64)).unwrap();
        assert_eq!(r["glb"], json!("models/piramide.glb"), "{r:#}");
        assert!(root.join("models/piramide.glb").is_file() && !root.join("models/piramide.obj").exists());
        assert_eq!(r["size"], json!([1.0, 1.0, 1.0]));
        // Pelo caminho no computador, com outro nome; de novo por cima: o antigo vai para a lixeira.
        let src = root.join("fora.obj");
        std::fs::write(&src, obj).unwrap();
        let r = import_from(&root, "mcp", &[src.to_string_lossy().into()], Some("models/forma.glb"), Default::default()).unwrap();
        assert_eq!(r["glb"], json!("models/forma.glb"));
        assert!(import_from(&root, "mcp", &[src.to_string_lossy().into()], Some("models/forma.glb"), Default::default()).unwrap()["old_in_trash"].is_string());
        assert!(import_from(&root, "mcp", &["fora.obj".into()], None, Default::default()).is_err(), "caminho relativo nao");
        assert!(import_from(&root, "mcp", &[src.to_string_lossy().into(), src.to_string_lossy().into()], None, Default::default()).unwrap_err().contains("same skeleton"));
        assert!(import(&root, "mcp", std::slice::from_ref(&src), Some("images/x.glb"), Default::default()).is_err(), "modelo so em models/");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rename_object_fixes_scripts_and_params() {
        let root = project("objeto");
        ops::write(&root.join("scripts/juiz.rhai"), "fn on_update(dt) {\n  if position(\"heroi\").y < -5.0 { set_var(\"heroi\", 1); destroy(\"heroi\"); }\n}\n").unwrap();
        let mut s = ops::load_scene(&root, "main").unwrap();
        ops::upsert(&mut s, &[json!({"id": "heroi"}), json!({"id": "juiz", "components": {"script": {"path": "scripts/juiz.rhai", "params": {"alvo": "heroi"}}}}),
            json!({"id": "espada", "parent": "heroi"})]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        let r = rename_object(&root, "mcp", "main", "heroi", "jogador", true).unwrap();
        assert_eq!(r["params_fixed_in"], json!(["juiz"]));
        assert_eq!(r["scripts_fixed"], json!(["scripts/juiz.rhai"]));
        let t = std::fs::read_to_string(root.join("scripts/juiz.rhai")).unwrap();
        assert!(t.contains("position(\"jogador\")") && t.contains("destroy(\"jogador\")") && t.contains("set_var(\"heroi\""), "{t}");
        let s = ops::load_scene(&root, "main").unwrap();
        assert_eq!(s.objects.iter().find(|o| o.id == "espada").unwrap().parent.as_deref(), Some("jogador"));
        assert!(rename_object(&root, "mcp", "main", "nada", "x", true).is_err());
        assert!(history::briefs(&root).len() >= 2, "cena e script entram no historico");
        let _ = std::fs::remove_dir_all(&root);
    }
}
