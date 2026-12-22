// Tres campos: um no alto (letras), um no meio (senha) e um embaixo (numeros), onde o teclado do celular cobriria.
// No celular a tela sobe ate o campo de baixo aparecer; no computador e no run nada muda.
fn on_update(dt) {
    if field_done("nome") {
        set_var("nome", field_text("nome"));
        set_text("resposta", "Nome: " + field_text("nome"));
    }
    if field_done("senha") {
        set_var("senha", field_text("senha"));
        set_text("resposta", "Senha com " + field_text("senha").len() + " letras");
    }
    if field_done("codigo") {
        set_var("codigo", field_text("codigo"));
        set_text("resposta", "Código: " + field_text("codigo"));
    }
}
