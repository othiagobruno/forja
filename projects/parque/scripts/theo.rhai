// Corre atras da bola e chuta toda vez que alcanca.
fn on_start() { chase(this.id, "bola", 0.75); }
fn on_update(dt) {
    let v = velocity(this.id);
    let r = v.x * v.x + v.z * v.z;
    play_animation(this.id + "_corpo", if r > 5.0 { "correr" } else if r > 0.2 { "andar" } else { "parado" });
}
fn on_arrive() {
    // Chuta para a frente, voltando para o meio do gramado.
    let p = position(this.id); let b = position("bola");
    let dx = b.x - p.x + (-12.0 - b.x) * 0.12; let dz = b.z - p.z + (-12.0 - b.z) * 0.12;
    let n = max(sqrt(dx * dx + dz * dz), 0.1);
    impulse("bola", dx / n * 3.6, 1.3, dz / n * 3.6);
    play_sound("sounds/chute.wav", 0.5);
}
