// Bolas caem no terreno e rolam. Depois de assentar, confere que cada uma esta apoiada no chao que o desenho
// mostra: a folga entre a base da bola e terrain_height fica perto de zero (colisao e desenho iguais).
fn on_start() { set_var("folga", 99.0); set_var("bolas", 0); }
fn on_update(dt) {
    if time() < 6.0 { return; }
    let pior = 0.0;
    let n = 0;
    for b in find_tag("bola") {
        let p = world_position(b);
        let f = p.y - 0.5 - terrain_height("chao", p.x, p.z);
        if f.abs() > pior { pior = f.abs(); }
        n += 1;
    }
    set_var("folga", pior);
    set_var("bolas", n);
}
