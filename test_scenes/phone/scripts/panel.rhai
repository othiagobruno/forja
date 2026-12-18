// Foto da tela na galeria, compartilhar e um servico nativo qualquer; as respostas chegam em on_native.
fn on_start() {
    vibrate("leve");
    after(0.5, "fotografar");
    after(2.0, "silenciar");
}
fn fotografar() {
    let foto = screenshot("foto");
    set_var("galeria", save_image(foto));
    set_var("compartilhar", share("Meu Jogo", foto));
    set_var("servico", native("servico.teste", #{valor: 1}));
}
// Opcao do menu: com a vibracao desligada, vibrate nao faz nada.
fn silenciar() {
    set_vibration(false);
    vibrate("forte");
}
fn on_native(pedido, nome, resposta) {
    set_var("resposta_" + nome, resposta);
    set_var("pedido_" + nome, pedido);
}
