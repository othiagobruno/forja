// Policia: espera o carro sair e persegue sozinha, com a sirene ligada.
fn on_start() {
    this.risca = true;
    after(if this.id == "policia1" { 0.9 } else { 1.3 }, "vai");
}
fn vai() {
    if this.id == "policia1" { create("sirene", 0, 0, 0); }
    chase(this.id, "heroi", if this.id == "policia1" { 7 } else { 13 });
}
fn on_update(dt) {
    // Marca de pneu so enquanto derrapa.
    let v = velocity(this.id);
    let frente = speed(this.id);
    let risca = sqrt(max(0.0, v.x * v.x + v.z * v.z - frente * frente)) > 0.5;
    if risca != this.risca { this.risca = risca; set_trail("marca_" + this.id + "_te", risca); set_trail("marca_" + this.id + "_td", risca); }
}
