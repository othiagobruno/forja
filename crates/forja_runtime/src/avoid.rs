//! Local avoidance between moving things (ORCA, the method behind RVO2): each agent picks the velocity closest to the
//! one it wants that does not hit anyone in the next `horizon` seconds, assuming the others do their half of the
//! work. Pure 2D math, no world access, so it is cheap and easy to test.
//!
//! LIGHTWEIGHT: nothing here runs when no nav_agent is walking. Cost is linear in the neighbors each agent sees
//! (at most `MAX_NEAR`).
use bevy::math::Vec2;

/// Neighbors each agent looks at, nearest first.
pub const MAX_NEAR: usize = 10;
const EPS: f32 = 1e-5;
/// Everyone leans this much (radians) to the right of where they want to go when someone is near. Two walking
/// straight at each other, or a whole circle meeting in the middle, would otherwise wait for each other forever.
const KEEP_RIGHT: f32 = 0.06;

/// Someone near the agent, relative to nothing: absolute position and velocity in the walking plane.
#[derive(Clone, Copy, Debug)]
pub struct Near {
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    /// 0.5 = the other one also avoids (agents); 1.0 = it does not (players, cars, crates, parked agents).
    pub share: f32,
}

#[derive(Clone, Copy, Debug)]
struct Line { point: Vec2, dir: Vec2 }

fn det(a: Vec2, b: Vec2) -> f32 { a.x * b.y - a.y * b.x }

/// New velocity for an agent at `pos` with `vel` now, that wants `want`, cannot pass `top` and looks `horizon`
/// seconds ahead. `dt` is the step: someone already touching is pushed out within it.
#[allow(clippy::too_many_arguments)]
pub fn velocity(pos: Vec2, vel: Vec2, radius: f32, want: Vec2, top: f32, horizon: f32, dt: f32, near: &[Near]) -> Vec2 {
    if near.is_empty() { return want; }
    let want = Vec2::from_angle(-KEEP_RIGHT).rotate(want);
    let inv = 1.0 / horizon.max(0.05);
    let mut lines = Vec::with_capacity(near.len());
    for n in near {
        let rel_pos = n.pos - pos;
        let rel_vel = vel - n.vel;
        let dist_sq = rel_pos.length_squared();
        let r = radius + n.radius;
        let r_sq = r * r;
        let (dir, u);
        if dist_sq > r_sq {
            let w = rel_vel - inv * rel_pos;
            let w_sq = w.length_squared();
            let dot = w.dot(rel_pos);
            if dot < 0.0 && dot * dot > r_sq * w_sq {
                // Closest to the cut-off circle.
                let wl = w_sq.sqrt();
                let unit = w / wl.max(EPS);
                dir = Vec2::new(unit.y, -unit.x);
                u = (r * inv - wl) * unit;
            } else {
                // Closest to one of the two legs of the cone.
                let leg = (dist_sq - r_sq).sqrt();
                dir = if det(rel_pos, w) > 0.0 {
                    Vec2::new(rel_pos.x * leg - rel_pos.y * r, rel_pos.x * r + rel_pos.y * leg) / dist_sq
                } else {
                    -Vec2::new(rel_pos.x * leg + rel_pos.y * r, -rel_pos.x * r + rel_pos.y * leg) / dist_sq
                };
                u = rel_vel.dot(dir) * dir - rel_vel;
            }
        } else {
            // Already touching: get out within this step.
            let inv_dt = 1.0 / dt.max(1e-3);
            let w = rel_vel - inv_dt * rel_pos;
            let wl = w.length();
            let unit = if wl > EPS { w / wl } else { (-rel_pos).try_normalize().unwrap_or(Vec2::X) };
            dir = Vec2::new(unit.y, -unit.x);
            u = (r * inv_dt - wl) * unit;
        }
        lines.push(Line { point: vel + n.share * u, dir });
    }
    let mut out = Vec2::ZERO;
    let fail = program2(&lines, top, want, false, &mut out);
    if fail < lines.len() { program3(&lines, fail, top, &mut out); }
    if out.is_finite() { out } else { want }
}

fn program1(lines: &[Line], no: usize, top: f32, opt: Vec2, dir_opt: bool, out: &mut Vec2) -> bool {
    let l = lines[no];
    let dot = l.point.dot(l.dir);
    let disc = dot * dot + top * top - l.point.length_squared();
    if disc < 0.0 { return false; }
    let sq = disc.sqrt();
    let (mut left, mut right) = (-dot - sq, -dot + sq);
    for o in &lines[..no] {
        let den = det(l.dir, o.dir);
        let num = det(o.dir, l.point - o.point);
        if den.abs() <= EPS {
            if num < 0.0 { return false; }
            continue;
        }
        let t = num / den;
        if den >= 0.0 { right = right.min(t); } else { left = left.max(t); }
        if left > right { return false; }
    }
    *out = if dir_opt {
        if opt.dot(l.dir) > 0.0 { l.point + right * l.dir } else { l.point + left * l.dir }
    } else {
        let t = l.dir.dot(opt - l.point);
        l.point + t.clamp(left, right) * l.dir
    };
    true
}

fn program2(lines: &[Line], top: f32, opt: Vec2, dir_opt: bool, out: &mut Vec2) -> usize {
    *out = if dir_opt { opt * top } else if opt.length_squared() > top * top { opt.normalize_or_zero() * top } else { opt };
    for i in 0..lines.len() {
        if det(lines[i].dir, lines[i].point - *out) > 0.0 {
            let keep = *out;
            if !program1(lines, i, top, opt, dir_opt, out) { *out = keep; return i; }
        }
    }
    lines.len()
}

/// No velocity fits every line: the one that breaks the least.
fn program3(lines: &[Line], begin: usize, top: f32, out: &mut Vec2) {
    let mut dist = 0.0;
    for i in begin..lines.len() {
        if det(lines[i].dir, lines[i].point - *out) <= dist { continue; }
        let mut proj = Vec::with_capacity(i);
        for j in 0..i {
            let d = det(lines[i].dir, lines[j].dir);
            let point = if d.abs() <= EPS {
                if lines[i].dir.dot(lines[j].dir) > 0.0 { continue; }
                0.5 * (lines[i].point + lines[j].point)
            } else {
                lines[i].point + (det(lines[j].dir, lines[i].point - lines[j].point) / d) * lines[i].dir
            };
            proj.push(Line { point, dir: (lines[j].dir - lines[i].dir).normalize_or_zero() });
        }
        let keep = *out;
        if program2(&proj, top, Vec2::new(-lines[i].dir.y, lines[i].dir.x), true, out) < proj.len() { *out = keep; }
        dist = det(lines[i].dir, lines[i].point - *out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Steps everyone at once, like the game does: each one sees the others as they were at the start of the step.
    fn simulate(start: &[Vec2], goal: &[Vec2], radius: f32, speed: f32, steps: usize) -> (Vec<Vec2>, f32) {
        let (dt, mut pos, mut vel) = (1.0 / 60.0, start.to_vec(), vec![Vec2::ZERO; start.len()]);
        let mut closest = f32::MAX;
        for _ in 0..steps {
            let (p0, v0) = (pos.clone(), vel.clone());
            for i in 0..pos.len() {
                let to = goal[i] - p0[i];
                let want = if to.length() < 0.05 { Vec2::ZERO } else { to.normalize() * speed.min(to.length() / dt) };
                let mut near: Vec<Near> = (0..pos.len()).filter(|j| *j != i && p0[*j].distance(p0[i]) < 6.0)
                    .map(|j| Near { pos: p0[j], vel: v0[j], radius, share: 0.5 }).collect();
                near.sort_by(|a, b| a.pos.distance(p0[i]).total_cmp(&b.pos.distance(p0[i])));
                near.truncate(MAX_NEAR);
                vel[i] = velocity(p0[i], v0[i], radius, want, speed, 1.5, dt, &near);
            }
            for i in 0..pos.len() { pos[i] += vel[i] * dt; }
            for i in 0..pos.len() { for j in i + 1..pos.len() { closest = closest.min(pos[i].distance(pos[j])); } }
        }
        (pos, closest)
    }

    #[test]
    fn two_walking_at_each_other_pass_by() {
        let (end, closest) = simulate(&[Vec2::new(-5.0, 0.0), Vec2::new(5.0, 0.01)], &[Vec2::new(5.0, 0.0), Vec2::new(-5.0, 0.0)], 0.4, 2.0, 600);
        assert!(closest > 0.8 * 0.95, "they touched: {closest}");
        assert!(end[0].distance(Vec2::new(5.0, 0.0)) < 0.1 && end[1].distance(Vec2::new(-5.0, 0.0)) < 0.1, "{end:?}");
    }

    #[test]
    fn a_circle_of_24_swaps_sides_without_touching() {
        let n = 24;
        let start: Vec<Vec2> = (0..n).map(|i| Vec2::from_angle(i as f32 / n as f32 * std::f32::consts::TAU) * 8.0).collect();
        let goal: Vec<Vec2> = start.iter().map(|p| -*p).collect();
        let (end, closest) = simulate(&start, &goal, 0.4, 2.5, 1800);
        assert!(closest > 0.8 * 0.9, "they overlapped: {closest}");
        let late = end.iter().zip(&goal).filter(|(a, b)| a.distance(**b) > 0.3).count();
        assert_eq!(late, 0, "{late} did not arrive");
    }

    #[test]
    fn steps_aside_from_one_that_does_not_avoid() {
        // A player standing in the way: the agent goes around it on its own.
        let player = Near { pos: Vec2::new(0.0, 0.0), vel: Vec2::ZERO, radius: 0.5, share: 1.0 };
        let (mut p, mut v, dt) = (Vec2::new(-4.0, 0.05), Vec2::ZERO, 1.0 / 60.0);
        let mut closest = f32::MAX;
        for _ in 0..400 {
            v = velocity(p, v, 0.4, (Vec2::new(4.0, 0.0) - p).clamp_length_max(3.0), 3.0, 1.5, dt, &[player]);
            p += v * dt;
            closest = closest.min(p.length());
        }
        assert!(closest > 0.9 * 0.95, "{closest}");
        assert!(p.distance(Vec2::new(4.0, 0.0)) < 0.2, "{p}");
    }

    #[test]
    fn nothing_near_keeps_the_wanted_velocity() {
        assert_eq!(velocity(Vec2::ZERO, Vec2::ZERO, 0.4, Vec2::new(1.0, 2.0), 3.0, 1.5, 1.0 / 60.0, &[]), Vec2::new(1.0, 2.0));
        // Someone far behind does not change anything either, besides the lean to the right.
        let far = Near { pos: Vec2::new(-30.0, 0.0), vel: Vec2::ZERO, radius: 0.4, share: 0.5 };
        let v = velocity(Vec2::ZERO, Vec2::new(2.0, 0.0), 0.4, Vec2::new(2.0, 0.0), 3.0, 1.5, 1.0 / 60.0, &[far]);
        assert!((v.length() - 2.0).abs() < 1e-4 && v.y.abs() < 0.13, "{v}");
    }
}
