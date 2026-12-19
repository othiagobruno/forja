// Tela fechada e aberta de novo: o botao de dentro volta no mesmo lugar e responde; fechada, nao pega o toque.
fn on_update(dt) {
    if just_pressed("ok") { set_var("ok", get_var("ok", 0) + 1); set_visible("menu", false); }
    if just_pressed("open") { set_visible("menu", true); }
}
