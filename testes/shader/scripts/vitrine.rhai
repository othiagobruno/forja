// Anda de um lado para o outro atras da parede; a parede abre em volta dele.
fn on_update(dt) {
    if this.t == () { this.t = 0.0; }
    this.t += dt;
    set_position("personagem", 3.6 + sin(this.t * 0.8) * 1.2, 1.0, 0.8);
    set_shader_param("parede", "centro", position("personagem"));
}
