// Mede o quanto cada pe sai do chao que o desenho mostra: enterrado (negativo) e no ar (positivo).
fn on_start() { set_var("enterrado", 0.0); set_var("no_ar", 0.0); set_var("chegaram", 0); set_var("sem_caminho", 0); }
fn on_update(dt) {
    let baixo = get_var("enterrado");
    let alto = get_var("no_ar");
    for a in find_tag("agente") {
        let p = world_position(a);
        let f = p.y - 0.9 - terrain_height("chao", p.x, p.z);
        if f < baixo { baixo = f; }
        if f > alto { alto = f; }
    }
    set_var("enterrado", baixo);
    set_var("no_ar", alto);
}
