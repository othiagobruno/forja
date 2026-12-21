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
    /// Meters between the points of the light grid: it gives what moves the light and the shade of its place. 0 = no grid.
    /// It takes up to 1/8 of max_mb: in a bigger scene the points are farther apart
    #[serde(skip_serializing_if = "standard_grid")]
    pub grid: f32,
    /// Times the light bounces between surfaces: more = lighter corners, and rooms lit through a door or by a lamp, slower bake.
    /// 1 = only once, and the light of the sky does not bounce
    #[serde(skip_serializing_if = "standard_bounces")]
    pub bounces: u32,
}
/// Meters between the points of the light grid, when the project does not say.
const GRID: f32 = 2.0;
// Not written when it is the standard one: the file of a project does not change by itself.
fn standard_grid(v: &f32) -> bool { *v == GRID }
/// Times the light bounces, when the project does not say.
pub const BOUNCES: u32 = 3;
fn standard_bounces(v: &u32) -> bool { *v == BOUNCES }
impl Default for Settings { fn default() -> Self { Self { density: 2.0, max_mb: 32, samples: 64, grid: GRID, bounces: BOUNCES } } }

/// Where an object found its light: the file, and its rectangle there (from 0 to 1).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Entry {
    pub file: String,
    pub rect: [f32; 4],
    /// Of a box: how many points the side of its square has. Its 6 faces share the square, each one with half a point to spare all
    /// around. None = baked before that: the gap was a fixed part of the square, and the light of a face showed on the next one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<u32>,
}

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
    /// Light grid: the light of each place, for what has no baked image (whatever moves). None = baked before it existed,
    /// or turned off (`Settings::grid` 0).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grid: Option<Grid>,
}

/// File of the light grid, in the folder of the map.
pub const GRID_FILE: &str = "grid.lightmap";
/// The light grid of a scene: a box full of points, and what reaches each one. The image has 6 colors per point, one for
/// each side it can face (+X, -X, +Y, -Y, +Z, -Z), one above the other, as the square root of the part of `peak`. The fourth
/// number of each color is how much is seen from there: of the baked sun (X), of the sky (Y) and of the baked lamps (Z).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Grid {
    pub file: String,
    /// Corner of the box with the smallest coordinates, in meters.
    pub min: [f32; 3],
    /// Meters between two points. The first one is half a step from the corner.
    pub step: f32,
    pub points: [u32; 3],
    /// The brightest light of the grid, in cd/m2.
    pub peak: f32,
}
impl Grid {
    /// Size of the image: the points, with the 6 sides stacked in Y (a scene is rarely tall, and a card limits each measure).
    pub fn image(&self) -> [u32; 3] { [self.points[0], self.points[1] * 6, self.points[2]] }
    pub fn size(&self) -> [f32; 3] { self.points.map(|n| n as f32 * self.step) }
    pub fn bytes(&self) -> u64 { self.image().iter().map(|n| *n as u64).product::<u64>() * 4 }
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
/// 1: the light that bounces has the color of what it hits. 2: no daylight at the edges of the inside of a wall. 3: the light
/// bounces as many times as `bounces` says, and none of the sky gets into a closed room. 4: a point of the light grid inside a
/// wall takes the closed room, not the sky and the sun outside.
const BAKER: u32 = 4;

/// O que entra no assado: objetos `static` (forma, modelo, material, posicao) e luzes `baked`, com o ceu e os ajustes.
pub fn hash(scene: &Scene, s: &Settings) -> String {
    let part = |o: &GameObject| serde_json::json!([o.id, o.parent, o.position, o.rotation, o.scale, o.components.mesh, o.components.model, o.components.materials, o.components.light]);
    let objs: Vec<_> = scene.objects.iter().filter(|o| o.active && (o.fixed || o.components.light.as_ref().is_some_and(|l| l.baked))).map(part).collect();
    let st = &scene.settings;
    let mut all = serde_json::json!([BAKER, objs, st.ambient_color, st.ambient_brightness, st.sky_color, s]);
    // Only with the sky's light: without it, its colors do not make a map old.
    if st.sky_light > 0.0 && let Some(a) = all.as_array_mut() { a.push(serde_json::json!([st.sky_light, st.sky, st.horizon_color])); }
    // A ball now has its poles up, and before they were at its front and its back: a light baked then lies on its side.
    let ball = |o: &GameObject| o.active && o.fixed && o.components.mesh.as_ref().is_some_and(|m| m.shape == crate::Shape::Sphere);
    if scene.objects.iter().any(ball) && let Some(a) = all.as_array_mut() { a.push("balls with the poles up".into()); }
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
        assert_ne!(hash(&s, &Settings { grid: 1.0, ..Default::default() }), h);
        assert_ne!(hash(&s, &Settings { bounces: 1, ..Default::default() }), h);
    }

    /// The mesh of a ball turned: only the scenes with a still one have to bake again.
    #[test]
    fn a_light_baked_for_a_ball_that_lay_on_its_side_is_old() {
        let scene = |shape: &str, still: bool| serde_json::from_value::<Scene>(serde_json::json!({"objects": [{"id": "thing", "static": still, "components": {"mesh": {"shape": shape}}}]})).unwrap();
        // What the baker wrote before the turn.
        let before = |s: &Scene| {
            let part = |o: &GameObject| serde_json::json!([o.id, o.parent, o.position, o.rotation, o.scale, o.components.mesh, o.components.model, o.components.materials, o.components.light]);
            let objs: Vec<_> = s.objects.iter().filter(|o| o.fixed).map(part).collect();
            format!("{:016x}", fnv(&serde_json::json!([BAKER, objs, s.settings.ambient_color, s.settings.ambient_brightness, s.settings.sky_color, Settings::default()]).to_string()))
        };
        for (shape, still, same) in [("sphere", true, false), ("sphere", false, true), ("box", true, true), ("plane", true, true)] {
            let s = scene(shape, still);
            assert_eq!(hash(&s, &Settings::default()) == before(&s), same, "{shape}, still: {still}");
        }
    }

    /// The grid came later: a project that does not mention it stays as it was, and a map baked before it still opens.
    #[test]
    fn a_light_baked_before_the_grid_still_opens() {
        let old: Settings = serde_json::from_str(r#"{"density": 2.0, "max_mb": 32, "samples": 64}"#).unwrap();
        assert_eq!(old, Settings::default());
        assert_eq!(serde_json::to_string(&old).unwrap(), r#"{"density":2.0,"max_mb":32,"samples":64}"#);
        let map: Map = serde_json::from_str(r#"{"hash": "a", "objects": {}, "bytes": 4}"#).unwrap();
        assert!(map.grid.is_none() && !serde_json::to_string(&map).unwrap().contains("grid"));
        let g = Grid { file: GRID_FILE.into(), min: [0.0; 3], step: 2.0, points: [4, 3, 5], peak: 1.0 };
        assert_eq!((g.image(), g.size(), g.bytes()), ([4, 18, 5], [8.0, 6.0, 10.0], 1440));
    }
}
