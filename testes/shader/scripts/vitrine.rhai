// Anda de um lado para o outro atras da parede; a parede abre em volta dele.
fn on_update(dt) {
    if this.t == () { this.t = 0.0; }
    this.t += dt;
    set_position("personagem", sin(this.t * 0.8) * 2.0, 1.0, 1.5);
    set_shader_param("parede", "centro", position("personagem"));
}
