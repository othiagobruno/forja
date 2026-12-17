fn on_start() { this.y = position(this.id).y; this.t = position(this.id).x; }
fn on_update(dt) {
    this.t += dt;
    let p = position(this.id);
    set_position(this.id, p.x, this.y + (this.t * 3.0).sin() * 0.12, p.z);
    set_rotation(this.id, 90, this.t * 140.0, 0);
}
