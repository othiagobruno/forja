// Duas vistas para as fotos: a manivela de perto ate 2,5 s, depois os pes na rampa.
fn on_update(dt) {
    if time() < 2.5 {
        set_position("camera", 0.75, 1.05, -1.7);
        set_rotation("camera", -12, 180, 0);
    } else {
        set_position("camera", -1.45, 0.95, -2.4);
        set_rotation("camera", -8, 180, 0);
    }
}
