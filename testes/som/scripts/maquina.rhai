// Tres lacos do mesmo motor, gravados em giros diferentes, misturados por um valor de 0 a 1. Vale para qualquer coisa que
// muda de forca: motor, vento, agua, multidao. Com um vehicle, o valor e vehicle_info(id).rpm.
fn on_start() {
    this.valor = 0.0;
    this.sons = [];
    for f in ["lento", "medio", "rapido"] { this.sons.push(play_sound("sounds/motor_" + f + ".ogg", #{looped: true, volume: 0, channel: "maquina"})); }
}
fn on_update(dt) {
    let quer = (axis("giro").y + 1.0) / 2.0;
    this.valor += (quer - this.valor) * 3.0 * dt;
    let x = this.valor * 2.0;
    for i in 0..3 {
        let longe = (x - i).abs();
        // Raiz: a forca do som nao cai no meio da troca. O tom sobe junto com o valor, perto do giro de cada gravacao.
        let peso = if longe < 1.0 { sqrt(1.0 - longe) } else { 0.0 };
        set_sound(this.sons[i], #{volume: peso * 0.7, pitch: 1.0 + (x - i) * 0.25});
    }
    set_var("valor", this.valor);
    set_var("tom", sound_info(this.sons[2]).pitch);
}
