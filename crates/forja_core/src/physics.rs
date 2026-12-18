//! Physics pieces of U7: ragdoll (a character's skeleton turned into bodies and joints) and cloth (flag, cape,
//! curtain). Only the data here; the runtime simulates (forja_runtime ragdoll.rs and cloth.rs).
use crate::V3;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Ragdoll: bodies and joints made from the model's skeleton (hips, spine, head, arms and legs, found by name),
/// with limits like a person's. The character plays its animation until the script turns the ragdoll on; then it
/// falls with the pose and the speed it had. Turning it off gets up with a blend back to the animation.
/// In scripts: ragdoll(id, on), ragdoll_hit(id, bone, x, y, z) and is_ragdoll(id). Needs model
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ragdoll {
    /// Starts as a ragdoll (falls at once) instead of playing the animation
    #[serde(default)]
    pub active: bool,
    /// Weight of the whole body in kg, split among the parts by their size
    #[serde(default = "mass")]
    pub mass: f32,
    /// How far the joints bend: 1 = like a person, less = stiffer, more = looser
    #[serde(default = "one")]
    pub looseness: f32,
    /// Seconds to blend from the fallen pose back to the animation when getting up
    #[serde(default = "blend")]
    pub blend: f32,
    /// Thickness of the limbs as a fraction of their length (0.1 to 0.5)
    #[serde(default = "thickness")]
    pub thickness: f32,
}
fn mass() -> f32 { 70.0 }
fn one() -> f32 { 1.0 }
fn blend() -> f32 { 0.6 }
fn thickness() -> f32 { 0.22 }
impl Default for Ragdoll {
    fn default() -> Self { Self { active: false, mass: mass(), looseness: 1.0, blend: blend(), thickness: thickness() } }
}

/// Cloth: a sheet of points that falls, swings in the wind and wraps around the character (flag, cape, curtain).
/// The fixed edge follows the object, so a cape on a character's back goes with it. Draws itself; no mesh needed.
/// In scripts: set_cloth_wind(id, x, y, z) and cloth_pin(id, on)
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Cloth {
    /// Width and height in meters
    #[serde(default = "size")]
    pub size: [f32; 2],
    /// Points across and down (2 to 64 each). 20 × 20 = 400 points is light on a phone
    #[serde(default = "points")]
    pub points: [u32; 2],
    /// Which points stay fixed to the object: top (curtain, cape), left (flag on a pole), top_corners, none
    #[serde(default)]
    pub pin: ClothPin,
    /// Color (#RRGGBB)
    #[serde(default = "color")]
    pub color: String,
    /// Image on the cloth (optional)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture: Option<String>,
    /// From 0 (stretches like rubber) to 1 (stiff like canvas)
    #[serde(default = "stiffness")]
    pub stiffness: f32,
    /// Wind in the world, m/s
    #[serde(default)]
    pub wind: V3,
    /// Gusts: how much the wind varies, from 0 (steady) to 1
    #[serde(default)]
    pub gust: f32,
    /// Weight of the whole cloth in kg (heavier = less pushed by the wind)
    #[serde(default = "cloth_mass")]
    pub mass: f32,
    /// Objects whose collider (sphere or capsule) pushes the cloth: the character's body, legs, a pole
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colliders: Vec<String>,
}
fn size() -> [f32; 2] { [1.0, 1.0] }
fn points() -> [u32; 2] { [20, 20] }
fn color() -> String { "#c0392b".into() }
fn stiffness() -> f32 { 0.9 }
fn cloth_mass() -> f32 { 0.5 }
impl Default for Cloth {
    fn default() -> Self {
        Self { size: size(), points: points(), pin: ClothPin::Top, color: color(), texture: None, stiffness: stiffness(), wind: [0.0; 3], gust: 0.0, mass: cloth_mass(), colliders: vec![] }
    }
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ClothPin { #[default] Top, Left, TopCorners, None }

impl Cloth {
    /// Points across and down, inside the limits.
    pub fn grid(&self) -> (usize, usize) { (self.points[0].clamp(2, 64) as usize, self.points[1].clamp(2, 64) as usize) }
    /// Point (column, row) stays fixed to the object. Row 0 is the top, column 0 the left.
    pub fn pinned(&self, c: usize, r: usize) -> bool {
        let (w, _) = self.grid();
        match self.pin { ClothPin::Top => r == 0, ClothPin::Left => c == 0, ClothPin::TopCorners => r == 0 && (c == 0 || c == w - 1), ClothPin::None => false }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_json_takes_the_defaults() {
        let c: Cloth = serde_json::from_str("{}").unwrap();
        assert_eq!(c, Cloth::default());
        let r: Ragdoll = serde_json::from_str("{}").unwrap();
        assert_eq!(r, Ragdoll::default());
        let f: Cloth = serde_json::from_str(r#"{"pin": "left", "points": [200, 1]}"#).unwrap();
        assert_eq!(f.grid(), (64, 2));
        assert!(f.pinned(0, 1) && !f.pinned(1, 0));
    }
}
