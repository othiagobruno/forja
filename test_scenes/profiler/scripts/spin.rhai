// Light: turns the box a little each frame.
fn on_update(dt) { let r = rotation(this.id); set_rotation(this.id, r.x, r.y + 90.0 * dt, r.z); }
