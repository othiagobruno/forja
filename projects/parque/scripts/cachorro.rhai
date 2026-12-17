// Ve o gato, late e corre atras.
fn on_start() { after(1.6, "vai"); }
fn vai() { chase(this.id, "gato", 1.2); play_sound("sounds/latido.wav", 0.45); every(2.7, "late"); }
fn late() { play_sound("sounds/latido.wav", 0.35); }
fn on_update(dt) {
    let v = velocity(this.id);
    let r = v.x * v.x + v.z * v.z;
    play_animation(this.id + "_corpo", if r > 6.0 { "correr" } else if r > 0.2 { "andar" } else { "parado" });
}
