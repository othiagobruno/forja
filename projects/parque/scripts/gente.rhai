// Gente do parque: anda pelo caminho ou passeia perto de onde esta, e para quando chega.
fn on_start() {
    if this.params.faz == "caminho" {
        let pontos = [];
        let x = -20.0;
        while x <= 30.0 { pontos.push([x, 0, 5.5 * sin(x * 0.13)]); x += 2.5; }
        go_path(this.id, pontos);
    } else { wander(this.id, 7); }
}
fn on_update(dt) {
    let v = velocity(this.id);
    play_animation(this.id + "_corpo", if v.x * v.x + v.z * v.z > 0.2 { "andar" } else { "parado" });
}
