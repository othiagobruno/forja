//! Thin shadows where things touch (contact shadows): `visual.contact_shadows` on the camera.
//!
//! The shadow picture of a light has points of some centimeters, and it starts a little away from each thing, or the thing
//! would shade itself. So a pebble, a cable or the sole of a shoe has no shadow, or one that does not touch it. Here every
//! pixel with light walks a few centimeters to the light, over the depth of the picture, and stops at the first thing in the
//! way. The walk is contact_shadows.wesl: shader_fix.rs puts it in the place of the one of Bevy, which needs 5 readings per
//! step, blinks without a smoothing over time, and does not know an orthographic picture nor a camera over part of the screen.
//!
//! - High quality only: it reads the depth that only the high quality draws before the colors (`DepthPrepass`).
//! - For the sun and for each lamp with `shadows`, also the ones over the limit of `visual::shadow_budget`.
//!
//! LEVE: without `contact_shadows`, on low and medium, or on the Web, nothing of this runs.
use crate::*;
use bevy::pbr::ContactShadows;
use forja_core::Quality;

/// The most readings of one walk. An even number: an odd one tells the shader that the grain may move (see `camera`).
const STEPS: u32 = 16;

/// Puts (or removes) it on a camera. Called by `visual::camera`. `temporal`: the camera adds the last frames, so the grain
/// of the walk changes in each one and becomes a soft edge; without it the grain stands still.
pub fn camera(w: &mut EntityWorldMut, meters: Option<f32>, temporal: bool, q: Quality) {
    w.remove::<ContactShadows>();
    let length = meters.filter(|m| m.is_finite()).unwrap_or(0.0).min(10.0);
    // The Web goes without it: in WebGL2 a shader cannot read the depth of the picture this way.
    if length <= 0.0 || q != Quality::High || cfg!(target_arch = "wasm32") { return; }
    // Only the front of things is in the picture: each one counts as this thick.
    w.insert(ContactShadows { linear_steps: STEPS + temporal as u32, thickness: (length / 3.0).max(0.02), length });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_high_quality_walks() {
        let mut world = World::new();
        let e = world.spawn_empty().id();
        let mut on = |meters, temporal, q| { let mut w = world.entity_mut(e); camera(&mut w, meters, temporal, q); w.get::<ContactShadows>().map(|c| (c.linear_steps, c.length, c.thickness)) };
        let (steps, length, thickness) = on(Some(0.3), false, Quality::High).unwrap();
        assert!(steps.is_multiple_of(2) && length == 0.3 && (thickness - 0.1).abs() < 1e-6);
        assert_eq!(on(Some(0.3), true, Quality::High).unwrap().0, steps + 1, "the grain moves");
        assert_eq!(on(Some(0.03), false, Quality::High).unwrap().2, 0.02);
        for (meters, q) in [(Some(0.3), Quality::Medium), (Some(0.3), Quality::Low), (Some(0.0), Quality::High), (Some(-1.0), Quality::High), (Some(f32::NAN), Quality::High), (None, Quality::High)] {
            assert_eq!(on(meters, false, q), None, "{meters:?} {q:?}");
        }
    }
}
