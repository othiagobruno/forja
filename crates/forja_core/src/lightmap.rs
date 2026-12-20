//! Luz assada (lightmap, peca 30): o que o assador grava em `lightmaps/<cena>/` e como saber se ficou velho.
//! Assar: editor (Luz, Assar luz). O jogo so le: cada objeto `static` com entrada no mapa ganha a imagem dele.
use crate::{GameObject, Scene};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Pasta da luz assada, dentro do projeto.
pub const DIR: &str = "lightmaps";
/// Extensao das imagens assadas: cabecalho de 16 bytes e os texels em RGB9E5 (HDR em 4 bytes).
pub const EXT: &str = "lightmap";
/// Mapa da cena, dentro de `DIR/<cena>/`.
pub const MAP: &str = "map.lightmap.json";
/// Nomes de antes de 18/12 (`luz/<cena>/mapa.lightmap.json` e imagens `.luz`): so leitura, e so quando o novo
/// nao existe. O assador grava sempre o novo e apaga o velho da cena.
pub const OLD_DIR: &str = "luz";
pub const OLD_EXT: &str = "luz";
pub const OLD_MAP: &str = "mapa.lightmap.json";

/// Project baked light.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Settings {
    /// Light points per meter. 2 = a 500 x 500 m scene fits in 4 MB per square of 1000 points
    pub density: f32,
    /// Cap for a scene's baked light, in MB (4 bytes per point). Above this, baking warns and lowers the density
    pub max_mb: u32,
    /// Sky and bounce rays per point: more = less grain, slower bake
    pub samples: u32,
}
impl Default for Settings { fn default() -> Self { Self { density: 2.0, max_mb: 32, samples: 64 } } }

/// Onde cada objeto achou a sua luz: arquivo e o retangulo dele no arquivo (de 0 a 1).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Entry { pub file: String, pub rect: [f32; 4] }

/// `lightmaps/<cena>/map.lightmap.json`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Map {
    /// Assinatura da cena quando foi assada (objetos `static`, luzes `baked`, ceu e ajustes): diferente = velho.
    pub hash: String,
    pub objects: BTreeMap<String, Entry>,
    /// Objetos `static` que ficaram de fora, com o motivo (sem segundo UV, forma sem desdobra).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub skipped: BTreeMap<String, String>,
    /// Tamanho de todas as imagens, em bytes.
    pub bytes: u64,
}

pub fn map_path(scene: &str) -> String { format!("{DIR}/{scene}/{MAP}") }
pub fn old_map_path(scene: &str) -> String { format!("{OLD_DIR}/{scene}/{OLD_MAP}") }
/// Mapa da cena e a pasta das imagens dele (relativa ao projeto): o novo; sem ele, o de um projeto antigo.
pub fn find(root: &std::path::Path, scene: &str) -> Option<(Map, String)> {
    let read = |p: String| serde_json::from_slice::<Map>(&std::fs::read(root.join(p)).ok()?).ok();
    if let Some(m) = read(map_path(scene)) { return Some((m, format!("{DIR}/{scene}"))); }
    read(old_map_path(scene)).map(|m| (m, format!("{OLD_DIR}/{scene}")))
}
pub fn load(root: &std::path::Path, scene: &str) -> Option<Map> { find(root, scene).map(|(m, _)| m) }

fn fnv(s: &str) -> u64 { s.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }

/// Goes up when the baker itself gives another light: what was baked before is old then, and `validate` asks to bake again.
/// 1: the light that bounces has the color of what it hits.
const BAKER: u32 = 1;

/// O que entra no assado: objetos `static` (forma, modelo, material, posicao) e luzes `baked`, com o ceu e os ajustes.
pub fn hash(scene: &Scene, s: &Settings) -> String {
    let part = |o: &GameObject| serde_json::json!([o.id, o.parent, o.position, o.rotation, o.scale, o.components.mesh, o.components.model, o.components.materials, o.components.light]);
    let objs: Vec<_> = scene.objects.iter().filter(|o| o.active && (o.fixed || o.components.light.as_ref().is_some_and(|l| l.baked))).map(part).collect();
    let st = &scene.settings;
    let mut all = serde_json::json!([BAKER, objs, st.ambient_color, st.ambient_brightness, st.sky_color, s]);
    // Only with the sky's light: without it, its colors do not make a map old.
    if st.sky_light > 0.0 && let Some(a) = all.as_array_mut() { a.push(serde_json::json!([st.sky_light, st.sky, st.horizon_color])); }
    format!("{:016x}", fnv(&all.to_string()))
}

/// A cena tem o que assar: objeto `static` e luz `baked`.
pub fn wanted(scene: &Scene) -> bool {
    scene.objects.iter().any(|o| o.active && o.fixed) && scene.objects.iter().any(|o| o.active && o.components.light.as_ref().is_some_and(|l| l.baked))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn assinatura_muda_so_com_o_que_entra_no_assado() {
        let s: Scene = serde_json::from_value(serde_json::json!({"objects": [
            {"id": "chao", "static": true, "components": {"mesh": {"shape": "plane"}}},
            {"id": "sol", "components": {"light": {"kind": "directional", "intensity": 8000, "baked": true}}},
            {"id": "bola", "position": [0, 1, 0], "components": {"mesh": {"shape": "sphere"}}}]})).unwrap();
        let h = hash(&s, &Settings::default());
        assert!(wanted(&s));
        let mut b = s.clone();
        b.objects[2].position = [5.0, 1.0, 0.0];
        assert_eq!(hash(&b, &Settings::default()), h, "objeto que se mexe nao deixa a luz velha");
        b.objects[0].position = [0.0, 1.0, 0.0];
        assert_ne!(hash(&b, &Settings::default()), h, "chao fixo mudou: luz velha");
        assert_ne!(hash(&s, &Settings { density: 4.0, ..Default::default() }), h);
    }
}
