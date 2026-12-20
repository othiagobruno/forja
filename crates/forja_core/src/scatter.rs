//! Copies of an object spread over an area: grass, stones, trees, debris, a crowd. Only the maths of where each copy goes,
//! without Bevy: the game, the editor and the tests use the same, and the same `seed` always gives the same places.
use crate::{Components, V3};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// More than this does not fit in the memory of a phone.
pub const MAX_COUNT: u32 = 200_000;
/// The copies are split in this many groups, and each one ends at its own distance: the farther, the fewer.
pub const GROUPS: usize = 4;

/// Spreads copies of this object's mesh or model over an area, all drawn together: thousands cost little. The object
/// marks the center of the area and is not drawn itself. The copies have no collision and no script.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Scatter {
    /// How many copies, up to 200000
    pub count: u32,
    /// Width (X) and depth (Z) of the area, in meters, around the object
    pub area: [f32; 2],
    /// Smallest and largest copy: 1 = the object's own size
    pub size: [f32; 2],
    /// Each copy faces a different side
    pub random_turn: bool,
    /// How much a copy can lean, in degrees
    pub tilt: f32,
    /// Each copy gets a color of its own, between the object's and the object's times this one: dry tufts in green grass,
    /// darker stones. Empty = all alike
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vary_color: Option<String>,
    /// The copies come down on the terrain, and what stands on it stays clear of them. Without a terrain, they come down on
    /// any fixed collider. A mesh rests on its lowest point, a model on its origin. Off = all at the object's height
    pub on_ground: bool,
    /// Only objects with this tag get copies, terrain or not; the others stay clear of them
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ground_tag: Option<String>,
    /// How far above or below the object the ground can be, in meters. The copies come down from the top of it
    pub reach: f32,
    /// Steepest ground that gets copies, in degrees
    pub max_slope: f32,
    /// The copies lean with the ground (stones, debris). Off = they stand straight up (grass, trees)
    pub follow_slope: bool,
    /// How deep the copies go into the ground, in meters. Negative = above it
    pub sink: f32,
    /// Grayscale image over the area, seen from above, with its top facing forward (-Z): white = copies, black = none
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mask_image: Option<String>,
    /// Meters from the camera where the last copies end. They thin out on the way. 0 = always all of them
    pub distance: f32,
    /// Another number, other places
    pub seed: u32,
}
impl Default for Scatter {
    fn default() -> Self {
        Scatter {
            count: 500, area: [20.0, 20.0], size: [0.8, 1.2], random_turn: true, tilt: 5.0, vary_color: None, on_ground: true, ground_tag: None, reach: 50.0, max_slope: 40.0,
            follow_slope: false, sink: 0.0, mask_image: None, distance: 60.0, seed: 1,
        }
    }
}

/// One copy: where it goes, from the center of the area, and how it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub x: f32,
    pub z: f32,
    pub size: f32,
    /// Radians around Y.
    pub turn: f32,
    /// Radians it leans, and to which side (radians around Y).
    pub lean: f32,
    pub lean_to: f32,
    /// How much of `vary_color` it takes, 0 to 1.
    pub tint: f32,
    /// Which of the `GROUPS` it is in.
    pub group: usize,
}

/// A number from 0 to 1 (never 1) for item `i`, use `k`. No state: any copy can be worked out alone.
fn roll(seed: u32, i: u32, k: u32) -> f32 {
    // splitmix64
    let mut z = ((seed as u64) << 40 ^ (i as u64) << 8 ^ k as u64).wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}

impl Scatter {
    /// Where every copy goes. `keep(u, v)` is the mask, 0 to 1, at a point of the area (0, 0 = -X, -Z): gray keeps part.
    /// The area is cut in equal squares with one copy in each, out of its center: even cover, without holes or piles.
    pub fn spots(&self, keep: impl Fn(f32, f32) -> f32) -> Vec<Spot> {
        let (n, w, d) = (self.count.min(MAX_COUNT), self.area[0].max(0.01), self.area[1].max(0.01));
        if n == 0 { return vec![]; }
        let nx = ((n as f32 * w / d).sqrt().round() as u32).clamp(1, n);
        let nz = n.div_ceil(nx);
        let all = nx as u64 * nz as u64;
        let [small, large] = [self.size[0].min(self.size[1]), self.size[0].max(self.size[1])];
        (0..n).filter_map(|i| {
            // With more squares than copies, the empty ones are spread over the area too.
            let k = (i as u64 * all / n as u64) as u32;
            let r = |use_: u32| roll(self.seed, i, use_);
            let (u, v) = (((k % nx) as f32 + r(0)) / nx as f32, ((k / nx) as f32 + r(1)) / nz as f32);
            (r(2) < keep(u, v)).then(|| Spot {
                x: (u - 0.5) * w,
                z: (v - 0.5) * d,
                size: small + (large - small) * r(3),
                turn: if self.random_turn { r(4) * std::f32::consts::TAU } else { 0.0 },
                lean: self.tilt.clamp(0.0, 90.0).to_radians() * r(5),
                lean_to: r(6) * std::f32::consts::TAU,
                tint: r(8),
                group: (r(7) * GROUPS as f32) as usize,
            })
        }).collect()
    }

    /// Meters from the camera where each group ends: the first goes all the way, the last one 40% of it.
    pub fn ends(&self) -> [f32; GROUPS] { std::array::from_fn(|g| self.distance.max(0.0) * (5 - g) as f32 / 5.0) }

    /// Side of the pieces the area is cut in, in meters: each piece leaves the screen, or ends with the distance, alone.
    pub fn piece(&self) -> f32 {
        let far = if self.distance > 0.0 { self.distance / 4.0 } else { f32::INFINITY };
        // No more than 16 pieces on a side.
        far.clamp(4.0, 32.0).max(self.area[0].max(self.area[1]) / 16.0)
    }

    /// What is wrong, with the field, for `validate`.
    pub fn problems(&self) -> Vec<(&'static str, String)> {
        let mut v = vec![];
        if self.count > MAX_COUNT { v.push(("count", format!("{} copies; the limit is {MAX_COUNT}. Use a smaller area around the camera, or fewer copies", self.count))); }
        if self.area.iter().any(|a| *a <= 0.0) { v.push(("area", "the width and the depth have to be above 0".into())); }
        if self.size.iter().any(|s| *s <= 0.0) { v.push(("size", "the smallest and the largest size have to be above 0".into())); }
        for (name, d) in [("tilt", self.tilt), ("max_slope", self.max_slope)] {
            if !(0.0..=90.0).contains(&d) { v.push((name, format!("{d} degrees; use 0 to 90"))); }
        }
        if let Some(c) = self.vary_color.as_ref().filter(|c| crate::parse_color(c).is_none()) { v.push(("vary_color", format!("'{c}' is not a color; use #rrggbb"))); }
        if self.reach <= 0.0 { v.push(("reach", "has to be above 0: the copies come down from this height".into())); }
        if self.distance < 0.0 { v.push(("distance", "cannot be negative; 0 = the copies never end".into())); }
        v
    }
}

/// Files it uses.
pub fn files(c: &Components) -> impl Iterator<Item = &String> { c.scatter.iter().filter_map(|s| s.mask_image.as_ref()) }
/// The same, to change when a file gets another name.
pub fn paths(c: &mut Components, f: &mut impl FnMut(&mut String)) { if let Some(m) = c.scatter.as_mut().and_then(|s| s.mask_image.as_mut()) { f(m) } }

/// Is the ground flat enough? `normal` = where the ground faces.
pub fn holds(normal: V3, max_slope: f32) -> bool {
    let len = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
    len > 0.0 && (normal[1] / len).clamp(-1.0, 1.0).acos().to_degrees() <= max_slope + 0.01
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every copy inside the area, at the same places each time, with the cover even: no quarter has much more than a
    /// quarter of them, and no two sit in the same square.
    #[test]
    fn the_copies_cover_the_area() {
        let s = Scatter { count: 1000, area: [40.0, 10.0], ..Default::default() };
        let all = s.spots(|_, _| 1.0);
        assert_eq!(all.len(), 1000);
        assert_eq!(all, s.spots(|_, _| 1.0), "the same seed gives the same places");
        assert_ne!(all, Scatter { seed: 2, ..s.clone() }.spots(|_, _| 1.0));
        assert!(all.iter().all(|p| p.x.abs() <= 20.0 && p.z.abs() <= 5.0 && (0.8..=1.2).contains(&p.size) && p.lean <= 5f32.to_radians()));
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let n = all.iter().filter(|p| p.x * x > 0.0 && p.z * z > 0.0).count();
            assert!((225..=275).contains(&n), "{n} copies in one quarter of the area");
        }
        for g in 0..GROUPS { assert!((190..=310).contains(&all.iter().filter(|p| p.group == g).count())); }
    }

    /// White keeps all, black none, gray part; half the image black leaves that half of the area empty.
    #[test]
    fn the_mask_says_where() {
        let s = Scatter { count: 2000, ..Default::default() };
        let half = s.spots(|u, _| if u < 0.5 { 1.0 } else { 0.0 });
        assert!(half.iter().all(|p| p.x <= 0.0) && (950..=1050).contains(&half.len()), "{}", half.len());
        let gray = s.spots(|_, _| 0.25).len();
        assert!((430..=570).contains(&gray), "{gray}");
        assert!(s.spots(|_, _| 0.0).is_empty());
    }

    /// The farther, the fewer: each group ends before the one in front of it, and a distance of 0 never ends.
    #[test]
    fn far_away_there_are_fewer() {
        assert_eq!(Scatter { distance: 100.0, ..Default::default() }.ends(), [100.0, 80.0, 60.0, 40.0]);
        assert_eq!(Scatter { distance: 0.0, ..Default::default() }.ends(), [0.0; 4]);
        assert_eq!(Scatter { distance: 60.0, ..Default::default() }.piece(), 15.0);
        assert_eq!(Scatter { distance: 60.0, area: [400.0, 100.0], ..Default::default() }.piece(), 25.0);
    }

    #[test]
    fn steep_ground_gets_none() {
        assert!(holds([0.0, 1.0, 0.0], 0.0) && holds([1.0, 1.0, 0.0], 45.0) && !holds([1.0, 1.0, 0.0], 40.0) && !holds([0.0, -1.0, 0.0], 90.0));
    }

    #[test]
    fn wrong_values_say_what_to_do() {
        let bad = Scatter { count: MAX_COUNT + 1, area: [0.0, 5.0], size: [0.0, 1.0], tilt: -1.0, max_slope: 120.0, vary_color: Some("dry".into()), reach: 0.0, distance: -1.0, ..Default::default() };
        assert_eq!(bad.problems().iter().map(|p| p.0).collect::<Vec<_>>(), ["count", "area", "size", "tilt", "max_slope", "vary_color", "reach", "distance"]);
        assert!(Scatter::default().problems().is_empty());
    }
}
