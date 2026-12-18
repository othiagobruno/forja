// 30 personagens com animator: a0..a17 andam em circulos (como thirty.rhai) com a velocidade no parametro speed,
// b0..b11 ficam paradas. A cada 2,5 s metade delas liga ou desliga o aceno (camada do braco).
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
        set_param("a" + i, "speed", w.abs() * r * 1.5);
    }
    let fase = (t / 2.5).floor().to_int() % 2;
    if fase == get_var("fase", 0) { return; }
    set_var("fase", fase);
    for i in 0..18 { if i % 2 == 0 { set_param("a" + i, "wave", fase == 1); } }
    for i in 0..12 { if i % 2 == 1 { set_param("b" + i, "wave", fase == 1); } }
    set_var("trocas", get_var("trocas", 0) + 1);
}
