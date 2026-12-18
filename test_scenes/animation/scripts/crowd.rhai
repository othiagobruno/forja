// Troca o conjunto de animacoes das 40 figuras a cada 2 s: nenhum, alegre, cansado e nenhum de novo.
// A animacao continua a mesma ("parado" ou "andar"); muda so a versao dela.
fn on_update(dt) {
    let fase = if time() > 6.0 { 3 } else if time() > 4.0 { 2 } else if time() > 2.0 { 1 } else { 0 };
    if fase == get_var("fase", 0) { return; }
    set_var("fase", fase);
    let nome = ["", "alegre", "cansado", ""][fase];
    for i in 0..40 { set_animation_set("p" + i, nome); }
    set_var("trocas", get_var("trocas", 0) + 1);
}
