// A bola anda para onde o aparelho inclina e vibra ao bater na borda.
fn on_update(dt) {
    let t = axis("inclinar");
    let p = position(this.id);
    let x = (p.x + t.x * 4.0 * dt).max(-4.5).min(4.5);
    let z = (p.z - t.y * 4.0 * dt).max(-4.5).min(4.5);
    if (x.abs() == 4.5 || z.abs() == 4.5) && !this.contains("bateu") { this.bateu = true; vibrate("forte"); set_var("bateu", time()); }
    set_position(this.id, x, p.y, z);
}
