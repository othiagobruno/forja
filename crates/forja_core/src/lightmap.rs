//! Luz assada (lightmap, peca 30): o que o assador grava em `luz/<cena>/` e como saber se ficou velho.
//! Assar: editor (Luz, Assar luz). O jogo so le: cada objeto `static` com entrada no mapa ganha a imagem dele.
use crate::{GameObject, Scene};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Pasta da luz assada, dentro do projeto.
pub const DIR: &str = "luz";
/// Extensao das imagens assadas: cabecalho de 16 bytes e os texels em RGB9E5 (HDR em 4 bytes).
pub const EXT: &str = "luz";

/// Luz assada do projeto.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Settings {
    /// Pontos de luz por metro. 2 = um cenario de 500 x 500 m cabe em 4 MB por quadrado de 1000 pontos
    pub density: f32,
    /// Teto da luz assada de uma cena, em MB (4 bytes por ponto). Acima disto o assado avisa e baixa a densidade
    pub max_mb: u32,
    /// Raios de ceu e rebote por ponto: mais = menos granulado, assado mais lento
    pub samples: u32,
}
impl Default for Settings { fn default() -> Self { Self { density: 2.0, max_mb: 32, samples: 64 } } }

/// Onde cada objeto achou a sua luz: arquivo e o retangulo dele no arquivo (de 0 a 1).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Entry { pub file: String, pub rect: [f32; 4] }

/// `luz/<cena>/mapa.lightmap.json`.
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

pub fn map_path(scene: &str) -> String { format!("{DIR}/{scene}/mapa.lightmap.json") }
pub fn load(root: &std::path::Path, scene: &str) -> Option<Map> {
    serde_json::from_slice(&std::fs::read(root.join(map_path(scene))).ok()?).ok()
}

fn fnv(s: &str) -> u64 { s.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }

/// O que entra no assado: objetos `static` (forma, modelo, material, posicao) e luzes `baked`, com o ceu e os ajustes.
pub fn hash(scene: &Scene, s: &Settings) -> String {
    let part = |o: &GameObject| serde_json::json!([o.id, o.parent, o.position, o.rotation, o.scale, o.components.mesh, o.components.model, o.components.materials, o.components.light]);
    let objs: Vec<_> = scene.objects.iter().filter(|o| o.active && (o.fixed || o.components.light.as_ref().is_some_and(|l| l.baked))).map(part).collect();
    let st = &scene.settings;
    let all = serde_json::json!([objs, st.ambient_color, st.ambient_brightness, st.sky_color, s]);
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
