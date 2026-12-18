// Anda de um lado para o outro atras do muro (a camera do jogo ve o muro transparente); no fim vai para a zona.
fn on_update(dt) {
  if get_var("ir_zona", false) { set_position(this.id, 0.0, 1.0, -12.0); } else { set_position(this.id, 2.5 * (time() * 0.6).sin(), 1.0, 0.0); }
}
