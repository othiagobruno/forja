// Carro do jogador: quem dirige e a pessoa (volante na tela, WASD ou setas; freio no espaco; som no M),
// ou o bot do video (video.json).
fn on_start() {
    this.canto = 0.0; this.risca = true;
    // Quem dirige e o bot do video ate a pessoa mexer no volante, no freio ou no teclado.
    this.manual = false;
    // Som ligado ou desligado, como a pessoa deixou da ultima vez.
    let v = load("som", 1.0);
    sound_volume(v);
    set_text("som", if v > 0.0 { "Som: ligado" } else { "Som: desligado" });
}
fn on_update(dt) {
    // Volante na tela, WASD ou setas: frente/re e direcao. Freio: botao ou espaco.
    let a = axis("dirigir");
    let freio = pressed("freio");
    if a.x != 0.0 || a.y != 0.0 || freio { this.manual = true; }
    if this.manual { drive(this.id, a.y, a.x, if freio { 1.0 } else { 0.0 }); }
    if just_pressed("som") {
        let v = if sound_volume() > 0.0 { 0.0 } else { 1.0 };
        sound_volume(v);
        save("som", v);
        set_text("som", if v > 0.0 { "Som: ligado" } else { "Som: desligado" });
    }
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
