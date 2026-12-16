// Vai e volta. Usa velocidade para carregar quem estiver em cima.
fn on_start() { this.o = position(this.id); this.t = 0.0; }
fn on_update(dt) {
    let w = 6.2832 / this.params.period;
    let c = (this.t * w).cos() * w;
    set_velocity(this.id, this.params.x * c, 0, this.params.z * c);
    this.t += dt;
    if this.params.spin != () { set_spin(this.id, 0, this.params.spin, 0); }
}
