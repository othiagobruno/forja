// Drives up the gentle ramp for 3.5 s and brakes on it. Counts wheels off the ground while stopped and the body bounce.
fn on_start() { this.t = 0.0; this.x = position(this.id).x; set_var("car_off", 0); set_var("car_vy", 0.0); }
fn on_update(dt) {
    this.t += dt;
    let stop = this.t > 3.5;
    drive(this.id, if stop { 0.0 } else { 0.6 }, 0, if stop { 1.0 } else { 0.0 });
    set_var("car_moved", (position(this.id).x - this.x).abs());
    if this.t > 6.5 {
        let v = velocity(this.id);
        if v.y.abs() > get_var("car_vy") { set_var("car_vy", v.y.abs()); }
        for w in ["car_w0", "car_w1", "car_w2", "car_w3"] { if !wheel_info(this.id, w).on_ground { set_var("car_off", get_var("car_off") + 1); } }
    }
}
