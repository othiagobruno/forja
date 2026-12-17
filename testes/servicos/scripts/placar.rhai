// Outro script tambem recebe os eventos: o placar mostra quem entrou.
fn on_login(jogador) { if jogador != () { set_text("texto", "Ola, " + jogador.name); set_var("placar_viu", true); } }
