// Fecha tudo no quadro 20 e abre no 30: texto solto, sem largura, dentro de painel, em painel com layer, imagem,
// botao e barra tem que voltar iguais (teste por foto).
fn on_update(dt) {
    let n = get_var("n", 0) + 1;
    set_var("n", n);
    for id in ["loose", "plain", "box", "layered", "picture", "push", "meter"] {
        if n == 20 { set_visible(id, false); }
        if n == 30 { set_visible(id, true); }
    }
}
