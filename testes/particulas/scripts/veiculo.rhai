// Anda reto encostando nas duas paredes: as faiscas de contato saem de onde a lateral raspa.
// Conta o maximo de particulas vivas de cada efeito para o expect do forja run.
fn on_start() { this.t = 0.0; for k in ["contato", "brilho", "fumaca", "jato"] { set_var(k, 0); } }
fn on_update(dt) {
    this.t += dt; drive(this.id, 1, 0.15, 0);
    for k in ["contato", "brilho", "fumaca", "jato"] {
        let id = if k == "contato" { this.id } else { k };
        let n = particle_count(id);
        if n > get_var(k) { set_var(k, n); }
    }
}
