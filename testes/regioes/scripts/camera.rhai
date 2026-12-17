// Atravessa a cidade de ponta a ponta (380 m em 10 s) e para.
fn on_update(dt) {
    if position("camera").z > -190.0 { translate("camera", 0.0, 0.0, -38.0 * dt); }
}
