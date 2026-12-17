// Textos com @chave: titulo, abas, lista com molde, campo, botoes e placar com valor. O botao "trocar" alterna
// entre portugues e ingles com a cena rodando; todos os textos com chave trocam no mesmo quadro.
fn on_start() {
    set_text("placar", "@pontos", #{ n: 120 });
    set_list("lista", [#{ nome: "@fruta.maca" }, #{ nome: "@fruta.uva" }, #{ nome: "@fruta.pera" }]);
}

fn on_update(dt) {
    if just_pressed("trocar") {
        set_language(if language() == "pt" { "en" } else { "pt" });
        set_var("idioma", language());
    }
}
