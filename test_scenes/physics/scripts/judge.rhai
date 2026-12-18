// Dynamic bodies on the relief. Measures, for each body, how far its lowest point goes below the ground the
// drawing shows (falling through), and for the boxes that rest on the ramps, how much they still move after
// settling (shaking). The balls must roll down the hill.
fn inner(id) {
    switch id {
        "ball_big" => 0.5, "ball_small" => 0.15, "ball_side" => 0.3, "ball_fast" => 0.2,
        "box_steep" => 0.5, "box_gentle" => 0.5, "box_flat" => 0.3, "box_long" => 0.25, "capsule" => 0.3,
        _ => 0.0
    }
}
fn on_start() {
    for k in ["sink", "shake", "drift", "fast_sink"] { set_var(k, 0.0); }
    set_var("start_big", position("ball_big").y);
}
fn on_update(dt) {
    let t = time();
    for b in find_tag("body") {
        let p = world_position(b);
        // Off the edge of the terrain nothing holds it: only bodies over the relief count.
        if p.x.abs() > 39.0 || p.z.abs() > 39.0 { continue; }
        // Below zero: the body is inside the ground.
        let gap = p.y - inner(b) - terrain_height("ground", p.x, p.z);
        if -gap > get_var("sink") { set_var("sink", -gap); set_var("sink_at", `${b} t=${t}`); }
        if b == "ball_fast" && -gap > get_var("fast_sink") { set_var("fast_sink", -gap); }
        if b.starts_with("box_") {
            if t < 3.0 { this[b] = p; continue; }
            let v = velocity(b);
            let s = (v.x * v.x + v.y * v.y + v.z * v.z).sqrt();
            if s > get_var("shake") { set_var("shake", s); set_var("shake_at", `${b} t=${t}`); }
            let o = this[b];
            let d = ((p.x - o.x) * (p.x - o.x) + (p.y - o.y) * (p.y - o.y) + (p.z - o.z) * (p.z - o.z)).sqrt();
            if d > get_var("drift") { set_var("drift", d); set_var("drift_at", `${b} t=${t}`); }
        }
    }
    set_var("big_down", get_var("start_big") - position("ball_big").y);
    set_var("fast_y", position("ball_fast").y - terrain_height("ground", position("ball_fast").x, position("ball_fast").z));
}
