//! Texturas comprimidas no build do Android (peca 17). As imagens usadas como textura de material (campo `texture`
//! nas cenas e em materials/) viram ASTC 4x4 em KTX2 pelo astcenc (scripts/tools/astcenc.sh baixa a versao
//! fixa, com checksum, em tools/astcenc/). No app, cada uma fica no caminho do PNG com um `.meta` ao lado
//! (forja_core::texture): cenas, materiais e scripts nao mudam. Sprites, mapas de blocos, telas e terreno ficam PNG
//! (pixel art e o relevo, que o processador le, nao aguentam a perda do ASTC).
//!
//! Cada textura e comprimida uma vez: o resultado fica em .forja/textures/ e so volta a ser feito quando o arquivo muda.
use forja_core::{live::net::file_hash, ops, texture};
use serde_json::{Value, json};
use std::{collections::{BTreeMap, BTreeSet, HashMap}, fs, path::{Path, PathBuf}, process::Command, time::{Instant, UNIX_EPOCH}};

/// Arquivo original -> textura comprimida pronta (KTX2), para o `mobile::sync` copiar no lugar.
pub type Swap = HashMap<PathBuf, PathBuf>;

/// Quanto o build fez e quanto a placa de video economiza.
#[derive(Default, Debug)]
pub struct Report { pub textures: usize, pub encoded: usize, pub skipped: usize, pub gpu_before: u64, pub gpu_after: u64, pub ms: u128 }
impl Report {
    pub fn line(&self) -> String {
        let mb = |b: u64| b as f64 / 1_048_576.0;
        let skip = if self.skipped > 0 { format!("; {} stay PNG (side not a multiple of 4)", self.skipped) } else { String::new() };
        format!("ASTC textures: {} ({} compressed now), video memory {:.1} MB -> {:.1} MB, {} ms{skip}", self.textures, self.encoded, mb(self.gpu_before), mb(self.gpu_after), self.ms)
    }
    pub fn json(&self) -> Value { json!({"textures": self.textures, "encoded": self.encoded, "skipped": self.skipped, "gpu_bytes_before": self.gpu_before, "gpu_bytes_after": self.gpu_after, "ms": self.ms}) }
}

/// Imagens usadas como textura de material: valores de `texture` nas cenas e nos materiais do projeto.
pub fn referenced(root: &Path) -> BTreeSet<String> {
    fn visit(v: &Value, out: &mut BTreeSet<String>) {
        match v {
            Value::Object(m) => for (k, x) in m {
                if k == "texture" && let Some(s) = x.as_str() && [".png", ".jpg", ".jpeg"].iter().any(|e| s.to_ascii_lowercase().ends_with(e)) { out.insert(s.replace('\\', "/")); }
                visit(x, out);
            },
            Value::Array(a) => for x in a { visit(x, out) },
            _ => {}
        }
    }
    fn walk(d: &Path, out: &mut BTreeSet<String>) {
        let Ok(rd) = fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() { walk(&p, out); continue; }
            if p.extension().is_some_and(|x| x == "json") && let Ok(t) = fs::read_to_string(&p) && let Ok(v) = serde_json::from_str::<Value>(&t) { visit(&v, out); }
        }
    }
    let mut out = BTreeSet::new();
    for d in ["scenes", "materials"] { walk(&root.join(d), &mut out); }
    out
}

/// Caminho do astcenc; baixa na primeira vez (scripts/tools/astcenc.sh: versao fixa, SHA-256 conferido).
fn astcenc() -> Result<PathBuf, String> {
    let engine = crate::mobile::engine_dir();
    let o = Command::new("sh").arg(engine.join("scripts/tools/astcenc.sh")).current_dir(&engine).env("FORJA_TOOLS", crate::mobile::tools_dir()).output().map_err(|e| format!("astcenc: {e}"))?;
    if !o.status.success() { return Err(format!("astcenc: {}", String::from_utf8_lossy(&o.stderr).trim())); }
    let p = PathBuf::from(String::from_utf8_lossy(&o.stdout).trim());
    if p.is_file() { Ok(p) } else { Err(format!("astcenc: program not found in {}", p.display())) }
}

/// Comprime (ou reaproveita) cada textura usada e devolve onde esta cada uma.
pub fn prepare(root: &Path) -> Result<(Swap, Report), String> {
    let t0 = Instant::now();
    let list = referenced(root);
    let mut r = Report::default();
    let mut swap = Swap::new();
    if list.is_empty() { return Ok((swap, r)); }
    let cache = root.join(".forja/textures");
    fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
    let index_file = cache.join("indice.json");
    let old: BTreeMap<String, Value> = fs::read_to_string(&index_file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let mut index = BTreeMap::new();
    let mut exe = None;
    for rel in list {
        let Ok(src) = ops::inside(root, &rel) else { continue };
        let Ok(m) = fs::metadata(&src) else { continue };
        let stamp = format!("{}:{}:{}x{}", m.len(), m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos()), texture::BLOCK.0, texture::BLOCK.1);
        let out = cache.join(format!("{}.ktx2", file_hash(rel.as_bytes())));
        let reuse = old.get(&rel).filter(|v| v["stamp"] == stamp.as_str() && (out.is_file() || !texture::fits(v["w"].as_u64().unwrap_or(0) as u32, v["h"].as_u64().unwrap_or(0) as u32))).cloned();
        let entry = match reuse {
            Some(v) => v,
            None => {
                let exe = match &exe { Some(e) => e, None => exe.insert(astcenc()?) };
                let tmp = cache.join("tmp.astc");
                // -j 4: o build nao toma a maquina inteira (AGENTS.md).
                let o = Command::new(exe).arg("-cs").arg(&src).arg(&tmp).args([&format!("{}x{}", texture::BLOCK.0, texture::BLOCK.1), "-medium", "-j", "4", "-silent"])
                    .output().map_err(|e| format!("astcenc: {e}"))?;
                if !o.status.success() { return Err(format!("astcenc could not compress {rel}: {}", String::from_utf8_lossy(&o.stdout).trim())); }
                let astc = fs::read(&tmp).map_err(|e| e.to_string())?;
                let (_, w, h, _) = texture::parse_astc(&astc)?;
                let _ = fs::remove_file(&tmp);
                // Lado fora do bloco: a placa recusaria; fica PNG (e o registro diz quantas).
                if texture::fits(w, h) { fs::write(&out, texture::ktx2_from_astc(&astc, true)?).map_err(|e| e.to_string())?; r.encoded += 1; }
                json!({"stamp": stamp, "w": w, "h": h})
            }
        };
        let (w, h) = (entry["w"].as_u64().unwrap_or(0) as u32, entry["h"].as_u64().unwrap_or(0) as u32);
        if !texture::fits(w, h) { r.skipped += 1; index.insert(rel, entry); continue; }
        let (before, after) = texture::gpu_bytes(w, h);
        r.gpu_before += before;
        r.gpu_after += after;
        r.textures += 1;
        swap.insert(src, out);
        index.insert(rel, entry);
    }
    let _ = fs::write(&index_file, serde_json::to_string(&index).unwrap_or_default());
    r.ms = t0.elapsed().as_millis();
    Ok((swap, r))
}

/// O projeto passa a ter as texturas como no app: o KTX2 no lugar do arquivo e o .meta ao lado. Para medir no
/// computador (`FORJA_TEXTURAS=astc forja bench midia`); o build do app nunca mexe no projeto.
pub fn in_place(root: &Path) -> Result<Report, String> {
    let (swap, r) = prepare(root)?;
    for (src, c) in swap {
        fs::copy(&c, &src).map_err(|e| format!("{}: {e}", src.display()))?;
        let mut m = src.into_os_string();
        m.push(".meta");
        fs::write(PathBuf::from(m), texture::meta(true)).map_err(|e| e.to_string())?;
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acha_texturas_de_material_e_deixa_sprites() {
        let d = std::env::temp_dir().join(format!("forja-textures-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        ops::create_project(&d, "Textures", "com.test.textures").unwrap();
        let mut s = ops::load_scene(&d, "main").unwrap();
        ops::upsert(&mut s, &[json!({"id": "crate", "components": {"mesh": {"shape": "box", "texture": "images/wood.png"}}}),
            json!({"id": "character", "components": {"sprite": {"image": "images/character.png"}}})]).unwrap();
        ops::save_scene(&d, "main", &s).unwrap();
        fs::create_dir_all(d.join("materials")).unwrap();
        fs::write(d.join("materials/stone.material.json"), r##"{"color": "#ffffff", "texture": "images/stone.jpg"}"##).unwrap();
        let r = referenced(&d);
        assert_eq!(r.into_iter().collect::<Vec<_>>(), ["images/stone.jpg", "images/wood.png"]);
        let _ = fs::remove_dir_all(&d);
    }
}
