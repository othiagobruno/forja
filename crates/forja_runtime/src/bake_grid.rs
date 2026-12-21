//! The light grid of a baked scene (format in core/lightmap.rs, `Grid`; feature "bake"). For each point of a box over the
//! `static` objects: the light that gets there from the 6 sides, and how much is seen of the baked sun, of the sky and of the
//! baked lamps. It gives whatever moves the shade of a baked wall and the color of the floor below it. The direct light of the
//! lamps is not in it: the game still works that one out, and the grid says where it does not arrive.
//! Same rays, colors and sky as the images (bake.rs), and what the rays find is the light of the finished images: whatever moves is
//! as bright as the walls around it.
use crate::{bake::{Input, Lamp, Part, Shown, World3, direct}, core::{LightKind, lightmap::{GRID_FILE, Grid, Settings}}, *};
use std::sync::atomic::{AtomicBool, Ordering};

/// Places around a point where the shade of the lamps is looked at: its edge is as wide as the space between two points.
const PLACES: usize = 16;
/// Points to spare around the objects: there the grid ends little by little.
const SPARE: u32 = 2;
/// Longest side of the image. Almost every graphics card takes 2048 (the game checks it).
const MAX_SIDE: u32 = 1024;
/// Rays that tell whether a place right outside a wall is open, and how much of the sky it sees: only to choose it.
const PROBE: usize = 32;

/// What gets to one point: the light of each side, as in the images (cd/m2 that a white surface facing that side gives back),
/// and how much is seen from 0 to 1: of the sun, of the sky, of the lamps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point { pub light: [Vec3; 6], pub seen: [f32; 3] }

/// Where the points go, or why there is no grid. A room gets them at 1/4 of `grid` from each other and a bigger place up to
/// `grid`, while they fit in 1/64 of `max_mb`; a huge one goes on, up to 4 times `grid`, while they fit in 1/8 of it.
pub fn plan(parts: &[Part], s: &Settings) -> Result<Grid, String> {
    let mut all = parts.iter().flat_map(|p| &p.pos);
    let first = *all.next().ok_or("no object got baked light")?;
    let (lo, hi) = all.fold((first, first), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
    let at = |step: f32| {
        let n = ((hi - lo) / step).ceil().as_uvec3() + SPARE * 2;
        let mut min = (lo + hi) / 2.0 - n.as_vec3() * step / 2.0;
        // The lowest floor stays halfway between two points: none falls on it.
        min.y = lo.y - SPARE as f32 * step;
        Grid { file: GRID_FILE.into(), min: min.to_array(), step, points: n.to_array(), peak: 0.0 }
    };
    let room = s.max_mb as u64 * 1024 * 1024;
    let mut step = s.grid / 4.0;
    loop {
        let (g, part) = (at(step), if step < s.grid { 64 } else { 8 });
        if g.bytes() <= room / part && g.image().iter().all(|n| *n <= MAX_SIDE) { return Ok(g); }
        let next = step * 1.1;
        step = if step < s.grid { next.min(s.grid) } else { next };
        if step > s.grid * 4.0 {
            return Err(format!("the scene is too big for the light grid: the points would be more than {} m apart. Raise lightmap.max_mb or lightmap.grid in forja.json", s.grid * 4.0));
        }
    }
}

/// Directions all around, at the same distance from each other. The same ones for every point: no grain between neighbors.
fn around(n: usize) -> Vec<Vec3> {
    let turn = std::f32::consts::PI * (3.0 - 5f32.sqrt());
    (0..n).map(|i| {
        let y = 1.0 - (2 * i + 1) as f32 / n as f32;
        let (s, c) = (turn * i as f32).sin_cos();
        Vec3::new(c, 0.0, s) * (1.0 - y * y).sqrt() + Vec3::Y * y
    }).collect()
}
/// Places spread in a cube of side 1 around the point (the R3 sequence: no two are near).
fn places() -> Vec<Vec3> {
    (1..=PLACES).map(|i| (Vec3::splat(0.5) + i as f32 * Vec3::new(0.819_172_5, 0.671_043_6, 0.549_700_5)).fract() - 0.5).collect()
}
pub fn rays(s: &Settings) -> usize { (s.samples as usize * 2).clamp(32, 1024) }

/// The ways out of a wall: on each side (+X, -X, +Y, -Y, +Z, -Z), how far the nearest surface seen from behind is, and the way to it.
type Exits = [Option<(f32, Vec3)>; 6];

/// The light at `p`, if the point is inside something, and from there the ways out.
fn look(w: &World3, shown: Option<&Shown>, inp: &Input, dirs: &[Vec3], p: Vec3) -> ([Vec3; 6], f32, bool, Exits) {
    let (mut sum, mut part) = ([Vec3::ZERO; 6], [0.0f32; 6]);
    let (mut sky, mut up) = (0.0, 0.0);
    let (mut front, mut back) = (0, 0);
    let mut out: Exits = [None; 6];
    for &d in dirs {
        let light = match w.hit(p, d, 1e4) {
            None => { sky += d.y.max(0.0); inp.sky.flat + inp.sky.light.toward(d.y) }
            Some((far, f)) => {
                let mut n = w.normal[f];
                let behind = n.dot(d) > 0.0;
                if behind { n = -n; }
                if behind && !w.thin[f] {
                    back += 1;
                    let a = d.abs();
                    let axis = if a.x >= a.y && a.x >= a.z { 0 } else if a.y >= a.z { 1 } else { 2 };
                    let side = &mut out[axis * 2 + (d[axis] < 0.0) as usize];
                    if side.is_none_or(|(o, _)| far < o) { *side = Some((far, d)); }
                } else { front += 1; }
                let q = p + d * far;
                // The images have the light of the front of each triangle. The back of one drawn on one side sends nothing back.
                let there = if behind { (!w.thin[f]).then_some(Vec3::ZERO) } else { shown.and_then(|s| s.light(w, f, q)) };
                w.albedo[f] * there.unwrap_or_else(|| direct(w, &inp.lamps, q, n))
            }
        };
        up += d.y.max(0.0);
        for (axis, c) in d.to_array().into_iter().enumerate() {
            let side = axis * 2 + (c < 0.0) as usize;
            sum[side] += light * c.abs();
            part[side] += c.abs();
        }
    }
    (std::array::from_fn(|i| sum[i] / part[i].max(1e-6)), sky / up.max(1e-6), shut(back, front, dirs.len()), out)
}

/// Inside something: most rays see the back of a surface. Under a floor there is nothing in front; a room whose ceiling has only
/// the upper side still has its floor and walls.
fn shut(back: usize, front: usize, rays: usize) -> bool { back * 4 > rays && back > front }

/// Whether `p` is inside something, and how much of the sky is seen from there: `look` without the light, with few rays.
fn probe(w: &World3, dirs: &[Vec3], p: Vec3) -> (bool, f32) {
    let (mut front, mut back, mut sky, mut up) = (0, 0, 0.0f32, 0.0f32);
    for &d in dirs {
        match w.hit(p, d, 1e4) {
            None => sky += d.y.max(0.0),
            Some((_, f)) => if w.normal[f].dot(d) > 0.0 && !w.thin[f] { back += 1 } else { front += 1 },
        }
        up += d.y.max(0.0);
    }
    (shut(back, front, dirs.len()), sky / up.max(1e-6))
}

/// Whether something is under a place: a floor, the ground. Under the world there is nothing, nor beside a wall over nothing.
fn ground(w: &World3, p: Vec3) -> bool {
    [(0.0, 0.0), (0.2, 0.0), (-0.2, 0.0), (0.0, 0.2), (0.0, -0.2)].into_iter()
        .filter(|&(x, z)| w.hit(p, Vec3::new(x, -1.0, z).normalize(), 1e4).is_some()).count() >= 3
}

/// How much of the baked sun and of the baked lamps is seen from around `p`, weighted by the light of each one (1 = no lamp).
fn seen(w: &World3, lamps: &[Lamp], places: &[Vec3], p: Vec3, step: f32) -> [f32; 2] {
    let (mut got, mut all) = ([0.0f32; 2], [0.0f32; 2]);
    if lamps.is_empty() { return [1.0; 2]; }
    for o in places {
        let o = *o * step;
        // On the other side of a wall: not a place for whoever is here.
        if w.blocked(p, o.normalize_or(Vec3::Y), o.length()) { continue; }
        let q = p + o;
        for l in lamps {
            let kind = (l.kind != LightKind::Directional) as usize;
            let (to, far, k) = l.reach(q);
            let k = k * l.color.element_sum();
            if k <= 0.0 { continue; }
            all[kind] += k;
            if !w.blocked(q, to, far - 0.03) { got[kind] += k; }
        }
    }
    std::array::from_fn(|i| if all[i] > 0.0 { got[i] / all[i] } else { 1.0 })
}

/// Everything that gets to each point of the grid. `tick` hears how many points are done.
pub fn points(w: &World3, shown: Option<&Shown>, inp: &Input, grid: &Grid, cancel: &AtomicBool, tick: impl Fn(u64) + Sync) -> Vec<Point> {
    use rayon::prelude::*;
    let (dirs, few, places) = (around(rays(&inp.settings)), around(PROBE), places());
    let n = UVec3::from(grid.points);
    let mut all: Vec<Option<Point>> = (0..n.element_product()).into_par_iter().map(|i| {
        if cancel.load(Ordering::Relaxed) { return None; }
        let at = UVec3::new(i % n.x, i / n.x % n.y, i / (n.x * n.y));
        let mut p = Vec3::from(grid.min) + (at.as_vec3() + 0.5) * grid.step;
        let (mut light, mut sky, mut inside, out) = look(w, shown, inp, &dirs, p);
        // Just under a floor or inside a wall: the point takes a place right outside, if one is near. The card mixes it with the
        // points on both sides, so it takes the side with something under it (never the empty space under the world) that is the
        // most closed in: a room gets none of the sun and the sky outside its walls, and the ground none of the dark under it.
        if inside {
            let near: Vec<Vec3> = out.into_iter().flatten().filter(|(far, _)| *far < grid.step).map(|(far, d)| p + d * (far + 0.05)).collect();
            let best = if near.len() < 2 { near.first().copied() } else {
                near.into_iter().filter_map(|q| { let (ins, s) = probe(w, &few, q); (!ins).then(|| (!ground(w, q), s, q)) })
                    .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))).map(|b| b.2)
            };
            if let Some(q) = best { p = q; (light, sky, inside, _) = look(w, shown, inp, &dirs, p); }
        }
        tick(1);
        (!inside).then(|| { let [sun, lamps] = seen(w, &inp.lamps, &places, p, grid.step); Point { light, seen: [sun, sky, lamps] } })
    }).collect();
    fill(&mut all, n);
    let open = Point { light: std::array::from_fn(|i| inp.sky.flat + inp.sky.light.at([0.0, 0.0, 1.0, -1.0, 0.0, 0.0][i])), seen: [1.0; 3] };
    all.into_iter().map(|p| p.unwrap_or(open)).collect()
}

/// A point inside something takes the mean of its neighbors: the graphics card mixes the 8 points around a place, and some of
/// them may be inside the wall next to it.
fn fill(all: &mut [Option<Point>], n: UVec3) {
    let index = |p: IVec3| (p.x + n.x as i32 * (p.y + n.y as i32 * p.z)) as usize;
    let mut empty: Vec<IVec3> = (0..n.z).flat_map(|z| (0..n.y).flat_map(move |y| (0..n.x).map(move |x| IVec3::new(x as i32, y as i32, z as i32)))).filter(|p| all[index(*p)].is_none()).collect();
    for _ in 0..8 {
        let found: Vec<(IVec3, Option<Point>)> = empty.iter().map(|&p| {
            let near = [IVec3::X, IVec3::NEG_X, IVec3::Y, IVec3::NEG_Y, IVec3::Z, IVec3::NEG_Z].map(|d| p + d).into_iter()
                .filter(|q| q.min_element() >= 0 && q.cmplt(n.as_ivec3()).all()).filter_map(|q| all[index(q)]);
            let (mut sum, mut k) = (Point { light: [Vec3::ZERO; 6], seen: [0.0; 3] }, 0.0);
            for q in near {
                k += 1.0;
                for (a, b) in sum.light.iter_mut().zip(q.light) { *a += b; }
                for (a, b) in sum.seen.iter_mut().zip(q.seen) { *a += b; }
            }
            (p, (k > 0.0).then(|| Point { light: sum.light.map(|c| c / k), seen: sum.seen.map(|v| v / k) }))
        }).collect();
        if found.iter().all(|f| f.1.is_none()) { break; }
        empty = found.iter().filter(|f| f.1.is_none()).map(|f| f.0).collect();
        for (p, v) in found { if v.is_some() { all[index(p)] = v; } }
    }
}

/// The image of the grid, 4 bytes per side of each point. Sets the brightest light of the grid: a lamp right next to a point
/// does not take the precision of the others.
pub fn image(grid: &mut Grid, all: &[Point]) -> Vec<u8> {
    let (mut top, mut sum) = (0.0f32, 0.0f64);
    for c in all.iter().flat_map(|p| p.light) { top = top.max(c.max_element()); sum += c.max_element() as f64; }
    grid.peak = top.min((sum / (all.len() * 6).max(1) as f64 * 16.0) as f32).max(1e-3);
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let [nx, ny, nz] = grid.points.map(|n| n as usize);
    let mut out = Vec::with_capacity(all.len() * 24);
    for z in 0..nz { for side in 0..6 { for y in 0..ny { for x in 0..nx {
        let p = &all[x + nx * (y + ny * z)];
        out.extend(p.light[side].to_array().map(|v| byte((v / grid.peak).max(0.0).sqrt())));
        out.push(byte(p.seen[side / 2]));
    } } } }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::Dome;

    /// A flat rectangle: its upper side is the one of `a` x `b`.
    fn sheet(id: &str, center: [f32; 3], a: [f32; 3], b: [f32; 3], albedo: [f32; 3], thin: bool) -> Part {
        let (c, a, b) = (Vec3::from(center), Vec3::from(a), Vec3::from(b));
        Part { id: id.into(), cell: None, pos: vec![c - a - b, c + a - b, c + a + b, c - a + b], nor: vec![a.cross(b).normalize(); 4], uv: vec![[0.0; 2]; 4], idx: vec![[0, 1, 2], [0, 2, 3]], albedo: albedo.into(), thin, boxed: false }
    }
    fn floor(side: f32, albedo: [f32; 3]) -> Part { sheet("floor", [0.0; 3], [0.0, 0.0, side / 2.0], [side / 2.0, 0.0, 0.0], albedo, false) }
    fn block(center: [f32; 3], half: f32) -> Part { slab(center, [half; 3]) }
    /// A box, `half` of its size on each side.
    fn slab(center: [f32; 3], half: [f32; 3]) -> Part {
        let (c, h) = (Vec3::from(center), Vec3::from(half));
        let mut all = Part { id: "block".into(), cell: None, pos: vec![], nor: vec![], uv: vec![], idx: vec![], albedo: Vec3::splat(0.5), thin: false, boxed: false };
        for (a, b) in [(Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Z), (Vec3::Z, Vec3::X)] { for s in [1.0, -1.0] {
            let n = a.cross(b) * s;
            let p = sheet("", (c + n * h).to_array(), (a * h).to_array(), (b * h * s).to_array(), [0.5; 3], false);
            let base = all.pos.len() as u32;
            all.pos.extend(p.pos); all.nor.extend(p.nor); all.uv.extend(p.uv);
            all.idx.extend(p.idx.iter().map(|t| t.map(|i| i + base)));
        } }
        all
    }
    fn sun(dir: [f32; 3]) -> Lamp { Lamp { kind: LightKind::Directional, color: Vec3::splat(1000.0), pos: Vec3::ZERO, dir: Vec3::from(dir).normalize(), range: 0.0, cos_out: 0.0, cos_in: 0.0 } }
    fn input(parts: Vec<Part>, lamps: Vec<Lamp>, flat: f32) -> Input {
        Input { scene: "t".into(), hash: String::new(), settings: Settings { grid: 4.0, ..Default::default() }, parts, lamps, sky: Dome { flat: Vec3::splat(flat), light: default() }, skipped: default() }
    }
    fn bake(inp: &Input) -> (Grid, Vec<Point>) {
        let g = plan(&inp.parts, &inp.settings).unwrap();
        let p = points(&World3::new(&inp.parts), None, inp, &g, &AtomicBool::new(false), |_| {});
        assert_eq!(p.len(), g.points.iter().product::<u32>() as usize);
        (g, p)
    }
    /// Where the point `i` is.
    fn place(g: &Grid, i: usize) -> Vec3 {
        let [nx, ny, _] = g.points.map(|n| n as usize);
        Vec3::from(g.min) + (Vec3::new((i % nx) as f32, (i / nx % ny) as f32, (i / (nx * ny)) as f32) + 0.5) * g.step
    }
    /// The points inside a box, with where they are.
    fn within((g, all): &(Grid, Vec<Point>), lo: [f32; 3], hi: [f32; 3]) -> Vec<(Vec3, Point)> {
        all.iter().enumerate().map(|(i, p)| (place(g, i), *p)).filter(|(at, _)| at.cmpgt(Vec3::from(lo)).all() && at.cmplt(Vec3::from(hi)).all()).collect()
    }
    /// The point nearest to a place.
    fn near((g, all): &(Grid, Vec<Point>), p: [f32; 3]) -> Point {
        let at = ((Vec3::from(p) - Vec3::from(g.min)) / g.step).floor().as_uvec3().min(UVec3::from(g.points) - 1);
        all[(at.x + g.points[0] * (at.y + g.points[1] * at.z)) as usize]
    }

    #[test]
    fn a_wall_hides_the_sun_and_part_of_the_sky() {
        let wall = sheet("wall", [0.0, 2.0, 0.0], [0.0, 0.0, 10.0], [0.0, 2.0, 0.0], [0.5; 3], true);
        let g = bake(&input(vec![floor(20.0, [0.5; 3]), wall], vec![sun([-1.0, -1.0, 0.0])], 100.0));
        let (shade, light) = (near(&g, [-1.5, 1.0, 0.5]), near(&g, [1.5, 1.0, 0.5]));
        assert!(shade.seen[0] < 0.1 && light.seen[0] > 0.9, "sun seen behind the wall {} and in front {}", shade.seen[0], light.seen[0]);
        assert!((shade.seen[1] - light.seen[1]).abs() < 0.1 && shade.seen[1] < 0.9 && shade.seen[1] > 0.5, "the wall hides the same part of the sky on both sides: {:?} {:?}", shade.seen, light.seen);
        assert!(light.light[3].x > shade.light[3].x + 50.0, "the floor in the sun gives light back from below: {:?} {:?}", light.light[3], shade.light[3]);
        assert_eq!(shade.seen[2], 1.0, "no lamp");
        assert!(near(&g, [-9.0, 7.0, 0.5]).seen[0] > 0.9, "far above, the sun is back");
    }

    #[test]
    fn a_red_floor_gives_red_light_from_below() {
        let g = bake(&input(vec![floor(20.0, [0.8, 0.1, 0.1])], vec![sun([0.0, -1.0, 0.0])], 100.0));
        let p = near(&g, [0.5, 0.7, 0.5]);
        assert!((p.light[2] - Vec3::splat(100.0)).length() < 1.0, "from above, only the sky: {:?}", p.light[2]);
        assert!(p.light[3].x > p.light[3].y * 5.0 && p.light[3].x > 200.0, "from below, the floor: {:?}", p.light[3]);
        assert!(p.light[0].x > p.light[0].y, "from the side, half of each: {:?}", p.light[0]);
    }

    /// Where nobody can be, the light is the one of the nearest free place: the card mixes it with what is next to it.
    #[test]
    fn points_under_the_floor_and_inside_a_block_do_not_darken_the_others() {
        let inp = input(vec![floor(20.0, [0.5; 3]), block([4.0, 2.0, 4.0], 2.0)], vec![sun([0.0, -1.0, 0.0])], 100.0);
        let g = bake(&inp);
        assert!(g.0.step < 1.5, "{:?}", g.0);
        let (below, above) = (near(&g, [-4.5, -0.1, -4.5]), near(&g, [-4.5, 0.1, -4.5]));
        assert_eq!(below.seen[0], 1.0);
        assert!((below.light[2] - above.light[2]).length() < 5.0, "{:?} {:?}", below.light, above.light);
        let inside = near(&g, [4.0, 2.0, 4.0]);
        assert!(inside.light.iter().all(|c| c.x > 20.0), "{inside:?}");
    }

    /// A point inside a wall between a closed room and the sun outside takes the room, even where the outside is nearer: the card
    /// mixes it with the points of the room, and the floor at the foot of the wall took the sun and the sky of the outside.
    #[test]
    fn points_inside_a_wall_take_the_closed_room() {
        // 8 x 3 x 8 m inside, closed by boxes. The points of the grid are 1 m apart, 0.3 m from the outside of the walls.
        let parts = vec![
            slab([0.0, -0.5, 0.0], [5.0, 0.5, 5.0]), slab([0.0, 3.5, 0.0], [5.0, 0.5, 5.0]),
            slab([-4.4, 1.5, 0.0], [0.4, 1.5, 5.0]), slab([4.4, 1.5, 0.0], [0.4, 1.5, 5.0]),
            slab([0.0, 1.5, -4.4], [4.0, 1.5, 0.4]), slab([0.0, 1.5, 4.4], [4.0, 1.5, 0.4]),
        ];
        let g = bake(&input(parts, vec![sun([1.0, -1.0, 0.3])], 100.0));
        let walls = [within(&g, [-4.8, 0.0, -4.0], [-4.0, 3.0, 4.0]), within(&g, [4.0, 0.0, -4.0], [4.8, 3.0, 4.0]),
            within(&g, [-4.0, 0.0, -4.8], [4.0, 3.0, -4.0]), within(&g, [-4.0, 0.0, 4.0], [4.0, 3.0, 4.8])].concat();
        assert!(g.0.step == 1.0 && walls.len() == 96, "{:?}, {} points", g.0, walls.len());
        for (at, p) in walls { assert!(p.seen[0] < 0.05 && p.seen[1] < 0.05, "inside the wall at {at}: {p:?}"); }
    }

    /// A point inside the ground takes the open air above it, never the empty space under the world: what stands on it keeps the sun.
    #[test]
    fn points_inside_the_ground_take_the_air_above_it() {
        let g = bake(&input(vec![slab([0.0, -0.5, 0.0], [8.0, 0.5, 8.0])], vec![sun([0.3, -1.0, 0.2])], 100.0));
        let ground = within(&g, [-7.0, -1.0, -7.0], [7.0, 0.0, 7.0]);
        assert!(ground.len() == 196, "{:?}, {} points", g.0, ground.len());
        for (at, p) in ground { assert!(p.seen[0] > 0.9 && p.seen[1] > 0.9, "inside the ground at {at}: {p:?}"); }
    }

    /// A ceiling that only exists from above (a plane) over a room: the room is not "inside something".
    #[test]
    fn a_room_with_a_ceiling_of_one_side_stays_dark() {
        let side = |x: f32, z: f32| sheet("side", [x, 1.5, z], [z, 0.0, x], [0.0, 1.5, 0.0], [0.5; 3], true);
        let top = sheet("top", [0.0, 3.0, 0.0], [0.0, 0.0, 3.0], [3.0, 0.0, 0.0], [0.5; 3], false);
        let g = bake(&input(vec![floor(20.0, [0.5; 3]), side(3.0, 0.0), side(-3.0, 0.0), side(0.0, 3.0), side(0.0, -3.0), top], vec![sun([0.3, -1.0, 0.2])], 100.0));
        for y in [0.3, 1.5, 2.4] {
            let p = near(&g, [0.2, y, 0.2]);
            assert!(p.seen[0] == 0.0 && p.seen[1] < 0.02 && p.light[2].x < 60.0, "at {y} m: {p:?}");
        }
    }

    #[test]
    fn lamps_behind_a_wall_are_not_seen() {
        let wall = sheet("wall", [0.0, 2.0, 0.0], [0.0, 0.0, 10.0], [0.0, 2.0, 0.0], [0.5; 3], true);
        let lamp = Lamp { kind: LightKind::Point, color: Vec3::splat(100.0), pos: Vec3::new(3.0, 1.0, 0.0), dir: Vec3::NEG_Y, range: 8.0, cos_out: -1.0, cos_in: -1.0 };
        let g = bake(&input(vec![floor(20.0, [0.5; 3]), wall], vec![lamp], 10.0));
        assert!(near(&g, [-1.5, 1.0, 0.5]).seen[2] < 0.1 && near(&g, [1.5, 1.0, 0.5]).seen[2] > 0.9);
        assert_eq!(near(&g, [-1.5, 1.0, 0.5]).seen[0], 1.0, "no sun");
        assert_eq!(near(&g, [-9.5, 0.5, 9.0]).seen[2], 1.0, "no lamp reaches");
    }

    #[test]
    fn the_points_get_farther_apart_in_a_bigger_scene() {
        let s = Settings::default();
        let of = |side: f32, s: &Settings| plan(&[floor(side, [0.5; 3]), block([0.0, 2.0, 0.0], 2.0)], s);
        let steps: Vec<f32> = [8.0, 60.0, 200.0, 700.0].iter().map(|side| of(*side, &s).unwrap().step).collect();
        assert!(steps[0] == 0.5 && steps[1] > 0.5 && steps[1] < 2.0 && steps[2] == 2.0 && steps[3] > 2.0, "{steps:?}");
        for side in [8.0, 60.0, 200.0, 700.0] {
            let g = of(side, &s).unwrap();
            assert!(g.bytes() <= 4 * 1024 * 1024, "{g:?}");
            for i in [0, 2] { assert!(g.min[i] <= -side / 2.0 - 1.9 * g.step && g.min[i] + g.size()[i] >= side / 2.0 + 1.9 * g.step, "{g:?}"); }
            assert!((g.min[1] + 2.0 * g.step).abs() < 1e-4, "the floor is halfway between two points: {g:?}");
        }
        assert!(of(9000.0, &s).unwrap_err().contains("too big"));
        assert!(of(9000.0, &Settings { grid: 40.0, ..s.clone() }).is_ok());
        assert!(plan(&[], &s).is_err());
    }

    /// What goes into the file comes back on the card, side by side.
    #[test]
    fn the_image_has_the_6_sides_of_each_point() {
        let mut g = Grid { file: GRID_FILE.into(), min: [0.0; 3], step: 1.0, points: [2, 3, 4], peak: 0.0 };
        let all: Vec<Point> = (0..24).map(|i| Point { light: std::array::from_fn(|s| Vec3::new(i as f32, s as f32, 24.0)), seen: [0.0, i as f32 / 23.0, 1.0] }).collect();
        let px = image(&mut g, &all);
        assert_eq!((g.peak, px.len() as u64), (24.0, g.bytes()));
        let img = lightmap::decode(lightmap::encode_grid(g.image(), &px)).unwrap();
        assert_eq!(img.texture_descriptor.size.depth_or_array_layers, 4);
        let data = img.data.unwrap();
        for (i, p) in all.iter().enumerate() {
            let (x, y, z) = (i % 2, i / 2 % 3, i / 6);
            for side in 0..6 {
                let at = (x + 2 * (side * 3 + y + 18 * z)) * 4;
                let got = Vec3::from_array(std::array::from_fn(|c| (data[at + c] as f32 / 255.0).powi(2) * g.peak));
                assert!((got - p.light[side]).abs().max_element() < 0.2, "point {i} side {side}: {got} instead of {}", p.light[side]);
                assert_eq!(data[at + 3], (p.seen[side / 2] * 255.0).round() as u8);
            }
        }
        assert!(lightmap::decode(lightmap::encode_grid(g.image(), &px[4..])).is_err(), "cut short");
    }
}
