// Painel que estica (stretch): o botao ancorado a direita da barra acompanha a largura da tela.
fn on_update(dt) {
    if just_pressed("right") { set_var("right", get_var("right", 0) + 1); }
}
