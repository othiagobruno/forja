// Cisca no chao ate alguem chegar perto; ai voa para longe e entra na revoada.
fn on_start() { this.voando = false; }
fn on_update(dt) {
    if this.voando { return; }
    for bicho in ["gato", "cachorro"] {
        if distance(this.id, bicho) < 3.2 {
            this.voando = true;
            play_animation(this.id, "voar", 0.05);
            flee(this.id, bicho, 5.5 + (this.params.n % 4) * 0.4);
            if get_var("revoada") == () { set_var("revoada", true); play_sound("sounds/asas.wav", 0.7); }
            after(1.3 + (this.params.n % 5) * 0.12, "revoada");
            return;
        }
    }
}
fn revoada() {
    // Uma volta grande no ceu; cada um no seu lugar do bando.
    let k = this.params.n;
    let dx = (k % 4) * 1.1 - 1.6; let dy = (k % 3) * 0.7; let dz = (k % 5) * 0.9 - 1.8;
    let volta = [];
    for i in 0..13 {
        let a = i * 6.28318 / 12.0;
        volta.push([2 + dx + cos(a) * 15, 7 + dy + sin(a * 2) * 1.6, -4 + dz + sin(a) * 13]);
    }
    go_path(this.id, volta, 8.5);
}
