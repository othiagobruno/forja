//! Le so o indice de um .glb ou .gltf: rapido, sem carregar malhas nem texturas.
use serde_json::Value;
use std::{io::Read, path::Path};

fn index(p: &Path) -> Option<Value> {
    let mut f = std::fs::File::open(p).ok()?;
    if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("gltf")) { return serde_json::from_reader(std::io::BufReader::new(f)).ok(); }
    // Cabecalho: "glTF", versao, tamanho total; depois o tamanho e o tipo do primeiro bloco, que e o indice.
    let mut h = [0u8; 20];
    f.read_exact(&mut h).ok()?;
    if &h[..4] != b"glTF" || &h[16..20] != b"JSON" { return None; }
    let mut v = vec![];
    f.take(u32::from_le_bytes(h[12..16].try_into().ok()?) as u64).read_to_end(&mut v).ok()?;
    serde_json::from_slice(&v).ok()
}
/// Nomes das animacoes do modelo, na ordem do arquivo. Sem nome, vale o numero dela. None = arquivo ilegivel.
pub fn animations(p: &Path) -> Option<Vec<String>> {
    let a = index(p)?["animations"].as_array().cloned().unwrap_or_default();
    Some(a.iter().enumerate().map(|(i, x)| x["name"].as_str().map_or_else(|| i.to_string(), Into::into)).collect())
}
/// Nomes dos nos (ossos, partes) do modelo. None = arquivo ilegivel.
pub fn nodes(p: &Path) -> Option<Vec<String>> {
    Some(index(p)?["nodes"].as_array().into_iter().flatten().filter_map(|n| n["name"].as_str().map(Into::into)).collect())
}
/// Nome do osso sem o prefixo do programa: "mixamorig:LeftArm", "mixamorig1:LeftArm", "mixamorig_LeftArm",
/// "Armature|LeftArm" e "Left_Arm" viram "leftarm".
pub fn bone_key(name: &str) -> String {
    let mut s = name.rsplit([':', '|']).next().unwrap_or(name).to_ascii_lowercase();
    if let Some(rest) = s.strip_prefix("mixamorig") {
        let rest = rest.trim_start_matches(|c: char| c.is_ascii_digit());
        s = rest.strip_prefix(['_', '.']).unwrap_or(rest).to_string();
    }
    s.retain(|c| c.is_ascii_alphanumeric());
    s
}

/// O modelo tem o segundo UV (TEXCOORD_1) em todas as malhas? None = arquivo ilegivel. Luz assada (peca 30).
pub fn has_uv1(p: &Path) -> Option<bool> {
    let i = index(p)?;
    let prims: Vec<&Value> = i["meshes"].as_array()?.iter().flat_map(|m| m["primitives"].as_array().into_iter().flatten()).collect();
    Some(!prims.is_empty() && prims.iter().all(|x| x["attributes"].get("TEXCOORD_1").is_some()))
}
