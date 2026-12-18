// Prova dos estilos e temas (docs/SCREEN_KIT.md): menu, pausa e lista de opcoes so com estilos de styles/,
// nos temas light e dark. Pausa e opcoes abrem por cima de um veu (panel com layer e block).
fn on_start() {
    set_var("tema", "light");
    set_var("toques_bloqueado", 0);
    set_var("jogadas", 0);
    set_var("pausas", 0);
    set_var("listas", 0);
    set_list("lista", [
        #{nome: "Som", valor: "Ligado"}, #{nome: "Música", valor: "70%"}, #{nome: "Vibração", valor: "Ligada"},
        #{nome: "Idioma", valor: "PT"}, #{nome: "Qualidade", valor: "Alta"}, #{nome: "Mostrar FPS", valor: "Não"},
        #{nome: "Sensibilidade", valor: "5"}, #{nome: "Legendas", valor: "Sim"}, #{nome: "Notificações", valor: "Sim"},
        #{nome: "Conta", valor: "Visitante"}, #{nome: "Privacidade", valor: "Ver"}, #{nome: "Sobre", valor: "1.0"},
    ]);
    janela("pausa_janela", false);
    janela("opcoes_janela", false);
}

fn on_update(dt) {
    if just_pressed("tema") {
        let novo = if get_var("tema") == "light" { "dark" } else { "light" };
        set_theme(novo);
        set_var("tema", novo);
    }
    if just_pressed("bloqueado") { set_var("toques_bloqueado", get_var("toques_bloqueado") + 1); }
    if just_pressed("jogar") {
        set_var("jogadas", get_var("jogadas") + 1);
        set_bar("progresso", 1.0);
        set_text("legenda", "Pronto");
        set_style("legenda", "badge");
    }
    if just_pressed("pausa") { janela("pausa_janela", true); set_var("pausas", get_var("pausas") + 1); }
    if just_pressed("continuar") { janela("pausa_janela", false); }
    if just_pressed("opcoes") { janela("opcoes_janela", true); set_var("listas", get_var("listas") + 1); }
    if just_pressed("fechar") { janela("opcoes_janela", false); }
}

// Mostra ou esconde uma janela com o veu atras.
fn janela(id, sim) {
    set_visible("veu", sim);
    set_visible(id, sim);
    set_var("aberta", if sim { id } else { "" });
}
