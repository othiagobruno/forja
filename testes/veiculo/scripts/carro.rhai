// Tudo que aparece aqui e do jogo: troca de roda, empurrao e chao liso sao so as pecas genericas do veiculo.
fn on_start() { this.t = 0.0; set_var("virou", false); set_var("solta", 0.0); set_var("firme", 0.0); }
fn on_update(dt) {
    let i = this.id; this.t += dt; let t = this.t;
    let curva = if t > 9.5 { 0.45 } else { 0.0 };
    drive(i, if t < 1.0 { 0.0 } else { 0.7 }, curva, 0);
    // Parado: altura de antes. Depois, roda maior, mais inclinada e suspensao dura, sem o veiculo pular.
    if t < 1.0 { set_var("altura", position(i).y); }
    if t > 1.5 { set_wheel(i, "todas", #{radius: 0.42, camber: -6, width: 1.3, suspension_hz: 3, suspension_travel: 0.25}); }
    if t > 1.5 && t < 4.0 && velocity(i).y.abs() > get_var("pulo", 0.0) { set_var("pulo", velocity(i).y.abs()); }
    // Forca pelo script: empurra por 1 segundo, com a mesma forca do motor.
    if t > 3.0 && t < 4.0 { if get_var("antes") == () { set_var("antes", speed(i)); } let f = forward(i); force(i, f.x * 9000, 0, f.z * 9000); set_var("depois", speed(i)); }
    // Chao liso: cada roda pergunta em que esta e muda a propria aderencia.
    for r in [i + "_r0", i + "_r1", i + "_r2", i + "_r3"] {
        let w = wheel_info(i, r);
        set_wheel(i, r, #{grip: if w.ground == "liso" { 0.25 } else { 1.0 }});
        if w.ground == "liso" { set_var("pisou", true); }
        if w.skid > get_var("patina", 0.0) { set_var("patina", w.skid); }
    }
    let g = rotation(i); if g.x.abs() > 30.0 || g.z.abs() > 30.0 { set_var("virou", true); }
    let d = distance(i, "reboque");
    if d > get_var("longe", 0.0) { set_var("longe", d); }
    if d < get_var("perto", 99.0) { set_var("perto", d); }
    drive("duas_andando", if t < 3.0 { 1 } else { 0.4 }, if t > 3.5 { 0.5 } else { 0 }, 0);
    if t > 5.0 { set_var("inclina", rotation("duas_andando").z); }
    if rotation("duas_parada").z.abs() > 3.0 { set_var("caiu", true); }
}
