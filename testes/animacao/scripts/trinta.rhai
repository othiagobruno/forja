// 30 personagens: a0..a7 andam num circulo de 2,5 m, a8..a17 num de 4 m no outro sentido, b0..b11 ficam paradas.
// Todas trocam de conjunto de animacoes a cada 2,5 s (nenhum, alegre, cansado, nenhum...).
fn on_update(dt) {
    let t = time();
    for i in 0..18 {
        let fora = i >= 8;
        let r = if fora { 4.0 } else { 2.5 };
        let n = if fora { 10.0 } else { 8.0 };
        let k = if fora { i - 8 } else { i };
        let w = if fora { -0.22 } else { 0.32 };
        let a = k.to_float() * 6.2832 / n + w * t;
        let hx = -a.sin() * w;
        let hz = a.cos() * w;
        set_position("a" + i, r * a.cos(), 0.0, r * a.sin());
        set_rotation("a" + i, 0.0, atan(-hx, -hz) * 57.2958, 0.0);
    }
    let fase = (t / 2.5).floor().to_int() % 3;
    if fase == get_var("fase", 0) { return; }
    set_var("fase", fase);
    let nome = ["", "alegre", "cansado"][fase];
    for i in 0..18 { set_animation_set("a" + i, nome); }
    for i in 0..12 { set_animation_set("b" + i, nome); }
    set_var("trocas", get_var("trocas", 0) + 1);
}
