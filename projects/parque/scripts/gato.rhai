// Foge correndo pelo parque, bem no meio dos passaros.
fn on_start() { after(1.8, "foge"); }
fn foge() { go_path(this.id, [[-12.5, 0, 8.6], [-6, 0, 7.2], [2, 0, 6.6], [9, 0, 9.5], [12, 0, 14], [4, 0, 18], [-6, 0, 16], [-14, 0, 12], [-12.5, 0, 8.6]]); }
fn on_update(dt) {
    let v = velocity(this.id);
    play_animation(this.id + "_corpo", if v.x * v.x + v.z * v.z > 1.0 { "correr" } else { "parado" });
}
