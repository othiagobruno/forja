//! Decal (U5, docs/EFFECTS.md): an image from the project projected onto what is under the object (floor, terrain,
//! models): stain, tire mark, footprint, sign painted on the street. The runtime cuts the surfaces inside the box once,
//! when the decal appears, and draws all decals of the same image in one go.
use crate::V3;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Component: decal. The image goes down along the object's -Y onto what is inside the box.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Decal {
    /// Project image (textures/stain.png). Its transparency says where it shows. Empty = nothing yet
    #[serde(default)]
    pub image: String,
    /// Width (X), how far it reaches up and down (Y) and length (Z), in meters. Turn the object to turn the decal
    #[serde(default = "size")]
    pub size: V3,
    /// Tint color
    #[serde(default = "crate::white")]
    pub color: String,
    /// How much it shows, from 0 to 1
    #[serde(default = "crate::one")]
    pub opacity: f32,
}
fn size() -> V3 { [1.0, 1.0, 1.0] }
impl Default for Decal {
    fn default() -> Self { Self { image: String::new(), size: size(), color: crate::white(), opacity: 1.0 } }
}

/// Most decals made by scripts per image; the oldest one fades out to make room.
pub const MAX_DEFAULT: u32 = 50;
/// Seconds the oldest decal takes to fade out.
pub const FADE_SECS: f32 = 1.0;
