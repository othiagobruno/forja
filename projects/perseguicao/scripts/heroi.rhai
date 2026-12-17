// Carro do jogador: quem dirige e a pessoa, ou o bot do video (video.json).
fn on_start() { this.canto = 0.0; this.risca = true; }
fn on_update(dt) {
    // Pneu cantando quando o carro anda de lado.
    this.canto -= dt;
    let v = velocity(this.id);
    let frente = speed(this.id);
    // Marca no asfalto so enquanto derrapa.
    let lado = sqrt(max(0.0, v.x * v.x + v.z * v.z - frente * frente));
    let risca = lado > 0.5;
    if risca != this.risca { this.risca = risca; set_trail("marca_heroi_te", risca); set_trail("marca_heroi_td", risca); }
    if lado > 0.8 && this.canto <= 0.0 { play_sound("sounds/derrapada.wav", 0.3); this.canto = 1.1; }
}
fn on_collision(outro) {
    if outro.starts_with("caixa") && get_var("bateu") == () { set_var("bateu", true); play_sound("sounds/batida.wav", 0.9); shake(0.35, 0.6); }
}
