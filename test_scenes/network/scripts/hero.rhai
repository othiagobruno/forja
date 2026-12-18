// Each player's character. Ours moves at once (prediction); the others' copies follow the network.
fn on_start() { this.hp = 100; this.t = 0.0; this.last = (); }
fn on_update(dt) {
    if !net_mine(this.id) { return; }
    let p = position(this.id);
    // Own character: it already moved on the step after the order, with 150 ms of delay to the server.
    if type_of(this.last) == "map" && this.t > 0.1 && (p.x - this.last.x).abs() + (p.z - this.last.z).abs() < 1.0 * dt { set_var("own_lag_steps", get_var("own_lag_steps", 0) + 1); }
    if get_var("own_lag_steps", ()) == () { set_var("own_lag_steps", 0); }
    this.last = p;
    this.t += dt;
    if net_is_host() { translate(this.id, 2.0 * dt, 0, 0); } else { translate(this.id, 0, 0, 2.0 * dt); }
    if this.t > 2.0 { this.hp = 77; }
}
