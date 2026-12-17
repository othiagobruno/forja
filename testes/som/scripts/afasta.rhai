// O som acompanha o objeto: diminui e abafa com a distancia da camera.
fn on_start() { this.t = 0.0; }
fn on_update(dt) {
    this.t += dt;
    if this.t > 4.0 { translate(this.id, 0, 0, -8.0 * dt); }
    let s = sound_info(this.id);
    if this.t > 1.0 && this.t < 1.1 { set_var("caixa_toca", s.playing && s.level > 0.02); }
}
