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
/// Files the model needs next to it (`images` and `buffers` with a `uri` that is not `data:`) that do not exist, as
/// written in the model. A missing one used to make the game wait forever. None = unreadable file.
pub fn missing_files(p: &Path) -> Option<Vec<String>> {
    let i = index(p)?;
    let dir = p.parent().unwrap_or(Path::new(""));
    let mut out: Vec<String> = vec![];
    for x in ["images", "buffers"].iter().flat_map(|k| i[*k].as_array().into_iter().flatten()) {
        let Some(u) = x["uri"].as_str().filter(|u| !u.starts_with("data:")) else { continue };
        let u = percent_decode(u);
        if !dir.join(&u).is_file() && !out.contains(&u) { out.push(u); }
    }
    Some(out)
}
/// "%20" and the like in a glTF uri.
pub fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        match (b[i], b.get(i + 1).copied().and_then(hex), b.get(i + 2).copied().and_then(hex)) {
            (b'%', Some(h), Some(l)) => { out.push((h * 16 + l) as u8); i += 3; }
            (c, ..) => { out.push(c); i += 1; }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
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
/// Nomes dos blend shapes (morph targets) das malhas, sem repetir; sem nome, vale o numero. None = arquivo ilegivel.
pub fn blend_shapes(p: &Path) -> Option<Vec<String>> {
    let i = index(p)?;
    let mut all: Vec<String> = vec![];
    for m in i["meshes"].as_array().into_iter().flatten() {
        let n = m["primitives"].as_array().into_iter().flatten().filter_map(|x| x["targets"].as_array().map(Vec::len)).max().unwrap_or(0);
        let names = m["extras"]["targetNames"].as_array();
        for k in 0..n {
            let s = names.and_then(|v| v.get(k)).and_then(Value::as_str).map_or_else(|| k.to_string(), Into::into);
            if !all.contains(&s) { all.push(s); }
        }
    }
    Some(all)
}
/// Blend shapes que alguma animacao do proprio arquivo move (canal "weights"): no editor, o controle deles fica
/// travado, porque a animacao ganha. None = arquivo ilegivel.
pub fn animated_blend_shapes(p: &Path) -> Option<Vec<String>> {
    let i = index(p)?;
    let meshes: Vec<usize> = i["animations"].as_array().into_iter().flatten().flat_map(|a| a["channels"].as_array().into_iter().flatten())
        .filter(|c| c["target"]["path"] == "weights").filter_map(|c| i["nodes"][c["target"]["node"].as_u64()? as usize]["mesh"].as_u64()).map(|m| m as usize).collect();
    let mut all: Vec<String> = vec![];
    for m in i["meshes"].as_array().into_iter().flatten().enumerate().filter(|(k, _)| meshes.contains(k)).map(|(_, m)| m) {
        let n = m["primitives"].as_array().into_iter().flatten().filter_map(|x| x["targets"].as_array().map(Vec::len)).max().unwrap_or(0);
        for t in 0..n {
            let s = m["extras"]["targetNames"].get(t).and_then(Value::as_str).map_or_else(|| t.to_string(), Into::into);
            if !all.contains(&s) { all.push(s); }
        }
    }
    Some(all)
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
