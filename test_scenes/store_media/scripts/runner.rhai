// Corre pela pista e desvia dos blocos de um lado para o outro.
fn on_update(dt) {
  let t = time();
  set_position(this.id, 2.2 * (t * 1.3).sin(), 0.5, -8.0 * t);
}
