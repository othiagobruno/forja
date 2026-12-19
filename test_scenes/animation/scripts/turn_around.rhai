// Camera de costas para as 40 figuras (ninguem e visto) e, depois de 1 s, virada para elas.
fn on_update(dt) {
    if time() > 1.0 && !get_var("virou", false) { set_rotation("camera", -20, 180, 0); set_var("virou", true); }
}
