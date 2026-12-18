//! Materiais prontos (docs/MATERIALS.md, Parte C). Regra do AGENTS.md: biblioteca e DADO, nao codigo.
//!
//! Um material pronto e um arquivo `materials/<nome>.material.json` do projeto, com o nome na tela por idioma e
//! um `MaterialSpec` (o mesmo formato do componente `materials` e do set_material). A biblioteca
//! (`library/materials/`, nomes genericos) e o que o editor e o MCP copiam para o projeto, junto com a textura
//! (`images/materials/<nome>.png`), so se ainda nao existirem. O runtime nao conhece materiais: aplicar num
//! `mesh` copia os valores para os campos dele e grava `material` como etiqueta; num modelo, vira
//! `materials[parte]`.
use crate::{Mesh, material::MaterialSpec};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Final dos arquivos: `materials/ouro.material.json`.
pub const EXT: &str = "material.json";
/// Pasta dos materiais no projeto.
pub const DIR: &str = "materials";
/// Pasta das texturas copiadas da biblioteca.
pub const TEXTURES: &str = "images/materials";
/// Folder of the library textures in projects made before the rename. A material that still points here can still bring its texture.
pub const OLD_TEXTURES: &str = "images/materiais";

/// Ready-made material file.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MaterialPreset {
    /// Name on the screen per language: {"pt": "Ouro", "en": "Gold"}
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub names: BTreeMap<String, String>,
    pub material: MaterialSpec,
}

impl MaterialPreset {
    pub fn parse(text: &str) -> Result<Self, String> { serde_json::from_str(text).map_err(|e| e.to_string()) }
    /// Nome na tela no idioma pedido; sem ele, pt, en ou a chave.
    pub fn title(&self, key: &str, lang: &str) -> String {
        [lang, "pt", "en"].iter().find_map(|l| self.names.get(*l)).cloned().unwrap_or_else(|| key.to_string())
    }
}

macro_rules! lib { ($($n:literal),* $(,)?) => { &[$(($n, include_str!(concat!("../library/materials/", $n, ".material.json")))),*] } }
const LIBRARY: &[(&str, &str)] = lib!("gold", "silver", "iron", "copper", "chrome", "plastic", "rubber", "glass", "glow",
    "grass", "dirt", "sand", "stone", "snow", "wood", "planks", "brick", "concrete", "asphalt", "tiles", "lava");

/// Nomes da biblioteca, na ordem da galeria.
pub fn library_names() -> Vec<&'static str> { LIBRARY.iter().map(|(n, _)| *n).collect() }
/// Texto do arquivo da biblioteca, para copiar para materials/ do projeto.
pub fn library_file(name: &str) -> Option<&'static str> { LIBRARY.iter().find(|(n, _)| *n == name).map(|(_, t)| *t) }
pub fn library_preset(name: &str) -> Option<MaterialPreset> { library_file(name).and_then(|t| MaterialPreset::parse(t).ok()) }

/// Textura da biblioteca (PNG). So no editor e na linha de comando (feature "library"); o jogo leva a copia do projeto.
#[cfg(feature = "library")]
pub fn library_texture(name: &str) -> Option<&'static [u8]> {
    macro_rules! tex { ($($n:literal),*) => { match name { $($n => Some(&include_bytes!(concat!("../../forja_editor/assets/materials/textures/", $n, ".png"))[..]),)* _ => None } } }
    tex!("asphalt", "brick", "concrete", "dirt", "grass", "lava", "planks", "sand", "snow", "stone", "tiles", "wood")
}

pub fn project_file(root: &Path, name: &str) -> PathBuf { root.join(DIR).join(format!("{name}.{EXT}")) }

/// Materiais do projeto (materials/*.material.json), em ordem de nome, e os erros de leitura por arquivo.
pub fn read_project(root: &Path) -> (Vec<(String, MaterialPreset)>, Vec<String>) {
    let (mut ok, mut bad) = (vec![], vec![]);
    let Ok(rd) = std::fs::read_dir(root.join(DIR)) else { return (ok, bad) };
    for e in rd.flatten() {
        let f = e.file_name().to_string_lossy().to_string();
        let Some(name) = f.strip_suffix(&format!(".{EXT}")) else { continue };
        match std::fs::read_to_string(e.path()).map_err(|e| e.to_string()).and_then(|t| MaterialPreset::parse(&t)) {
            Ok(p) => ok.push((name.to_string(), p)),
            Err(err) => bad.push(format!("{DIR}/{f}: {err}")),
        }
    }
    ok.sort_by(|a, b| a.0.cmp(&b.0));
    (ok, bad)
}

/// Um material que da para escolher: do projeto, da biblioteca ou dos dois (a copia do projeto vale).
#[derive(Serialize, Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub names: BTreeMap<String, String>,
    pub in_project: bool,
    pub in_library: bool,
    pub material: MaterialSpec,
}

/// Tudo o que da para escolher: os do projeto primeiro (com a copia dele), depois o resto da biblioteca.
pub fn list(root: &Path) -> Vec<Entry> {
    let (own, _) = read_project(root);
    let mut v: Vec<Entry> = own.into_iter().map(|(n, p)| Entry { in_library: library_file(&n).is_some(), name: n, names: p.names, in_project: true, material: p.material }).collect();
    for n in library_names() {
        if v.iter().any(|e| e.name == n) { continue; }
        let p = library_preset(n).unwrap_or_default();
        v.push(Entry { name: n.into(), names: p.names, in_project: false, in_library: true, material: p.material });
    }
    v
}

/// Acha pelo nome do arquivo ou pelo nome na tela ("Ouro", "gold", "OURO"): projeto primeiro, depois biblioteca.
pub fn find(root: &Path, name: &str) -> Option<(String, MaterialPreset)> {
    let k = crate::visual::fold(name.trim());
    if k.is_empty() { return None; }
    list(root).into_iter().find(|e| crate::visual::fold(&e.name) == k || e.names.values().any(|t| crate::visual::fold(t) == k))
        .map(|e| (e.name, MaterialPreset { names: e.names, material: e.material }))
}

/// Nome mais parecido (ate 3 letras de diferenca), para "quis dizer ...?".
pub fn closest(root: &Path, name: &str) -> Option<String> {
    let k = crate::visual::fold(name);
    list(root).into_iter()
        .flat_map(|e| { let mut c: Vec<(String, String)> = e.names.values().map(|t| (crate::visual::fold(t), e.name.clone())).collect(); c.push((e.name.clone(), e.name)); c })
        .map(|(cand, n)| (crate::rhai_lex::distance(&cand, &k), n))
        .filter(|(d, _)| *d <= 3).min_by_key(|(d, _)| *d).map(|(_, n)| n)
}

/// O que `install` copiou para o projeto.
#[derive(Serialize, Debug, Default)]
pub struct Installed {
    pub name: String,
    /// Arquivos criados agora (vazio quando o projeto ja tinha tudo)
    pub created: Vec<String>,
}

/// Garante que o material esta no projeto: copia o preset da biblioteca para materials/ e a textura para
/// images/materials/, so o que ainda nao existe. `texture` da os bytes de uma textura da biblioteca pelo nome.
pub fn install(root: &Path, name: &str, texture: &dyn Fn(&str) -> Option<Vec<u8>>) -> Result<(Installed, MaterialPreset), String> {
    let Some((key, preset)) = find(root, name) else {
        return Err(match closest(root, name) { Some(n) => format!("material '{name}' doesn't exist; did you mean '{n}'?"), None => format!("material '{name}' doesn't exist (see material_list)") });
    };
    let mut out = Installed { name: key.clone(), created: vec![] };
    let file = project_file(root, &key);
    if !file.exists() && let Some(text) = library_file(&key) {
        std::fs::create_dir_all(root.join(DIR)).map_err(|e| e.to_string())?;
        std::fs::write(&file, text).map_err(|e| e.to_string())?;
        out.created.push(format!("{DIR}/{key}.{EXT}"));
    }
    if let Some(t) = &preset.material.texture && !root.join(t).exists() {
        // So a textura da biblioteca (images/materials/<nome>.png, ou images/materiais/ num material antigo) da para trazer; outra imagem e do projeto.
        let file = [TEXTURES, OLD_TEXTURES].into_iter().find_map(|d| t.strip_prefix(d)?.strip_prefix('/'));
        let lib = file.and_then(|f| f.strip_suffix(".png")).and_then(texture);
        let Some(bytes) = lib else { return Err(format!("the material '{key}' uses the image '{t}', which is not in the project")) };
        let dest = crate::ops::inside(root, t)?;
        if let Some(d) = dest.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
        std::fs::write(&dest, bytes).map_err(|e| e.to_string())?;
        out.created.push(t.clone());
    }
    Ok((out, preset))
}

/// Campos do `mesh` com os valores do material (o que o material nao diz volta ao padrao). `null` apaga o campo.
pub fn mesh_patch(name: &str, m: &MaterialSpec) -> Value {
    json!({
        "color": m.color.clone().unwrap_or_else(|| "#ffffff".into()),
        "metallic": m.metallic.unwrap_or(0.0),
        "roughness": m.roughness.unwrap_or(0.7),
        "emissive": m.emissive.unwrap_or(0.0),
        "texture": m.texture,
        "texture_tile": m.texture_tile.filter(|t| *t > 0.0),
        "material": name,
    })
}

/// O `mesh` ainda tem os valores do material da etiqueta? Se nao, o editor mostra "Personalizado".
pub fn mesh_matches(mesh: &Mesh, m: &MaterialSpec) -> bool {
    let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
    mesh.color.eq_ignore_ascii_case(m.color.as_deref().unwrap_or("#ffffff")) && near(mesh.metallic, m.metallic.unwrap_or(0.0))
        && near(mesh.roughness, m.roughness.unwrap_or(0.7)) && near(mesh.emissive, m.emissive.unwrap_or(0.0))
        && mesh.texture == m.texture && near(mesh.texture_tile, m.texture_tile.unwrap_or(0.0))
}

/// Nomes de material pedidos numa edicao de cena (mesh.material e materials com texto), com o objeto.
fn names_in(patch: &Value) -> Vec<String> {
    let c = &patch["components"];
    let mut v: Vec<String> = c["mesh"]["material"].as_str().map(str::to_string).into_iter().collect();
    if let Some(m) = c["materials"].as_object() { v.extend(m.values().filter_map(Value::as_str).map(str::to_string)); }
    v
}

/// Confere os nomes de material de todos os pedidos antes de copiar qualquer arquivo: um nome errado recusa a
/// edicao inteira sem deixar nada no projeto.
pub fn check_names(root: &Path, patches: &[Value]) -> Result<(), String> {
    for p in patches {
        for n in names_in(p) {
            if find(root, &n).is_some() { continue; }
            let id = p["id"].as_str().unwrap_or("");
            return Err(match closest(root, &n) { Some(c) => format!("object '{id}': material '{n}' doesn't exist; did you mean '{c}'?"), None => format!("object '{id}': material '{n}' doesn't exist (see material_list)") });
        }
    }
    Ok(())
}

/// Troca nomes de material por valores numa edicao de cena (MCP e linha de comando):
/// - `"mesh": {"material": "brick"}` instala o tijolo e preenche cor, metalico, aspereza, brilho, textura e
///   repeticao; campos escritos junto no mesmo pedido continuam valendo.
/// - `"materials": {"*": "gold", "rodas": "rubber"}` vira o MaterialSpec de cada um.
///
/// Devolve os arquivos criados no projeto.
pub fn expand(root: &Path, patch: &mut Value, texture: &dyn Fn(&str) -> Option<Vec<u8>>) -> Result<Vec<String>, String> {
    let id = patch.get("id").and_then(Value::as_str).unwrap_or("").to_string();
    let Some(c) = patch.get_mut("components").and_then(Value::as_object_mut) else { return Ok(vec![]) };
    let mut created = vec![];
    if let Some(mesh) = c.get_mut("mesh").and_then(Value::as_object_mut)
        && let Some(name) = mesh.get("material").and_then(Value::as_str).map(str::to_string) {
        let (inst, p) = install(root, &name, texture).map_err(|e| format!("object '{id}': {e}"))?;
        created.extend(inst.created);
        let Value::Object(fields) = mesh_patch(&inst.name, &p.material) else { unreachable!() };
        for (k, v) in fields { if k == "material" || !mesh.contains_key(&k) { mesh.insert(k, v); } }
    }
    if let Some(parts) = c.get_mut("materials").and_then(Value::as_object_mut) {
        for (part, v) in parts.iter_mut() {
            let Some(name) = v.as_str().map(str::to_string) else { continue };
            let (inst, p) = install(root, &name, texture).map_err(|e| format!("object '{id}', part '{part}': {e}"))?;
            created.extend(inst.created);
            *v = serde_json::to_value(&p.material).map_err(|e| e.to_string())?;
        }
    }
    Ok(created)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_files_are_valid_and_generic() {
        assert_eq!(library_names().len(), 21);
        for n in library_names() {
            let p = MaterialPreset::parse(library_file(n).unwrap()).unwrap_or_else(|e| panic!("{n}: {e}"));
            assert!(p.names.contains_key("pt") && p.names.contains_key("en"), "{n} sem nome em pt e en");
            if let Some(t) = &p.material.texture {
                assert_eq!(t, &format!("{TEXTURES}/{n}.png"), "{n}: textura com o nome do material");
                assert!(p.material.texture_tile.is_some_and(|x| x > 0.0), "{n}: textura que repete precisa de texture_tile");
            }
        }
    }

    #[test]
    fn find_install_expand_and_suggest() {
        let root = std::env::temp_dir().join(format!("forja-materials-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let tex = |n: &str| if n == "brick" { Some(vec![1, 2, 3]) } else { None };
        assert_eq!(find(&root, "Tijolo").unwrap().0, "brick");
        assert_eq!(find(&root, "OURO").unwrap().0, "gold");
        assert_eq!(closest(&root, "tijlo").as_deref(), Some("brick"));
        assert!(install(&root, "tijlo", &tex).unwrap_err().contains("did you mean 'brick'"));
        // Um nome errado recusa tudo antes de copiar qualquer arquivo.
        let bad = [json!({"id": "a", "components": {"mesh": {"material": "gold"}}}), json!({"id": "b", "components": {"materials": {"*": "cromadoo"}}})];
        assert!(check_names(&root, &bad).unwrap_err().contains("object 'b': material 'cromadoo' doesn't exist; did you mean 'chrome'?"));
        // Projeto sem material nao tem nenhum arquivo a mais.
        assert!(!root.join(DIR).exists());

        let mut p = json!({"id": "parede", "components": {"mesh": {"shape": "box", "material": "Tijolo", "roughness": 0.5}, "materials": {"porta": "gold"}}});
        let created = expand(&root, &mut p, &tex).unwrap();
        assert_eq!(created, vec!["materials/brick.material.json", "images/materials/brick.png", "materials/gold.material.json"]);
        let m = &p["components"]["mesh"];
        assert_eq!((m["material"].as_str(), m["texture"].as_str(), m["texture_tile"].as_f64(), m["roughness"].as_f64()),
            (Some("brick"), Some("images/materials/brick.png"), Some(2.0), Some(0.5)), "o que veio no pedido vale: {m}");
        assert_eq!(p["components"]["materials"]["porta"], json!({"color": "#ffcf6b", "metallic": 1.0, "roughness": 0.25}));
        assert_eq!(std::fs::read(root.join("images/materials/brick.png")).unwrap(), vec![1, 2, 3]);

        // A copia do projeto vale e nao e sobrescrita: o jogo edita a dele.
        std::fs::write(project_file(&root, "brick"), r##"{"names": {"pt": "Tijolo velho"}, "material": {"color": "#aa5533"}}"##).unwrap();
        let (inst, pr) = install(&root, "brick", &tex).unwrap();
        assert!(inst.created.is_empty());
        assert_eq!(pr.material.color.as_deref(), Some("#aa5533"));
        assert_eq!(find(&root, "tijolo velho").unwrap().0, "brick");
        // Material antigo, que aponta para images/materiais/: ainda traz a textura da biblioteca que falta.
        std::fs::write(project_file(&root, "brick"), r##"{"material": {"texture": "images/materiais/brick.png"}}"##).unwrap();
        let (inst, _) = install(&root, "brick", &tex).unwrap();
        assert_eq!(inst.created, vec!["images/materiais/brick.png"]);
        assert_eq!(std::fs::read(root.join("images/materiais/brick.png")).unwrap(), vec![1, 2, 3]);
        let e = list(&root);
        assert!(e[0].in_project && e[0].in_library && e.len() == 21);

        // Aplicar e conferir "Personalizado".
        let mut mesh: Mesh = serde_json::from_value(json!({"shape": "box"})).unwrap();
        let gold = library_preset("gold").unwrap().material;
        let mut v = serde_json::to_value(&mesh).unwrap();
        crate::ops::merge(&mut v, &mesh_patch("gold", &gold));
        mesh = serde_json::from_value(v).unwrap();
        assert!(mesh_matches(&mesh, &gold) && mesh.material.as_deref() == Some("gold") && mesh.texture.is_none());
        mesh.roughness = 0.9;
        assert!(!mesh_matches(&mesh, &gold));
        let _ = std::fs::remove_dir_all(&root);
    }
}
