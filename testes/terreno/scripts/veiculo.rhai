// Veiculo de 4 rodas sobe metade do morro, para na subida, segue por cima do morro e para de novo na descida. Confere que cada roda toca o chao do
// relevo (o ponto de contato fica na altura de terrain_height), que a carroceria nao afunda e que, parada na
// encosta, ela nao quica.
fn on_start() {
    let p = position(this.id);
    set_position(this.id, p.x, terrain_height("chao", p.x, p.z) + 1.3, p.z);
    this.t = 0.0;
    for k in ["folga", "fora", "fora_parado", "rodas", "alto", "parado_vy", "parado_vel"] { set_var(k, 0.0); }
    set_var("baixo_altura", 99.0); set_var("alto_altura", -99.0);
}
fn on_update(dt) {
    let i = this.id; this.t += dt; let t = this.t;
    if t < 1.0 { drive(i, 0, 0, 1); return; }
    if t < 1.5 { set_var("inicio", position(i).y); }
    let freia = (t > 6.0 && t < 9.0) || t > 15.0;
    let parado = (t > 7.5 && t < 9.0) || t > 17.0;
    drive(i, if freia { 0.0 } else { 0.55 }, 0, if freia { 1.0 } else { 0.0 });
    let y = position(i).y;
    if y - get_var("inicio") > get_var("alto") { set_var("alto", y - get_var("inicio")); set_var("topo", y); }
    if t > 1.5 {
        let soma = 0.0; let n = 0;
        for r in [i + "_r0", i + "_r1", i + "_r2", i + "_r3"] {
            let w = wheel_info(i, r);
            set_var("rodas", get_var("rodas") + 1.0);
            if !w.on_ground { set_var("fora", get_var("fora") + 1.0); if parado { set_var("fora_parado", get_var("fora_parado") + 1.0); } continue; }
            let f = (w.y - terrain_height("chao", w.x, w.z)).abs();
            if f > get_var("folga") { set_var("folga", f); }
            soma += w.y; n += 1;
        }
        // Altura da carroceria sobre os pontos de contato: muda pouco se nao afunda nem salta.
        if n == 4 {
            let a = y - soma / 4.0;
            if a < get_var("baixo_altura") { set_var("baixo_altura", a); }
            if a > get_var("alto_altura") { set_var("alto_altura", a); }
        }
    }
    if t > 9.0 { set_var("desceu", get_var("topo") - y); }
    // Paradas na encosta (subindo e descendo): depois de 1,5 s de freio, nada de pulo nem de deslizar.
    if parado && t < 9.0 { set_var("subida", rotation(i).x); }
    if parado {
        let v = velocity(i);
        if v.y.abs() > get_var("parado_vy") { set_var("parado_vy", v.y.abs()); }
        if speed(i).abs() > get_var("parado_vel") { set_var("parado_vel", speed(i).abs()); }
        let k = if t < 9.0 { "vel_subida" } else { "vel_descida" };
        if speed(i).abs() > get_var(k, 0.0) { set_var(k, speed(i).abs()); }
        if t > 18.0 { set_var("vel_fim", speed(i)); }
        set_var("descida", rotation(i).x);
    }
}
