// Prova dos estilos e temas (docs/KIT_TELAS.md): menu e pausa so com estilos de styles/, nos temas light e dark.
fn on_start() {
    set_var("tema", "light");
    set_var("toques_bloqueado", 0);
    set_var("pausas", 0);
    mostrar_pausa(false);
}

fn on_update(dt) {
    if just_pressed("tema") {
        let novo = if get_var("tema") == "light" { "dark" } else { "light" };
        set_theme(novo);
        set_var("tema", novo);
    }
    if just_pressed("bloqueado") { set_var("toques_bloqueado", get_var("toques_bloqueado") + 1); }
    if just_pressed("pausa") { mostrar_pausa(true); set_var("pausas", get_var("pausas") + 1); }
    if just_pressed("continuar") { mostrar_pausa(false); }
    if just_pressed("jogar") { set_bar("progresso", 1.0); set_text("legenda", "Pronto"); set_style("selo", "label"); }
}

// A pausa aparece por cima e o menu atras fica desligado (aparencia disabled do estilo).
fn mostrar_pausa(sim) {
    for id in ["pausa_veu", "pausa_fundo", "pausa_titulo", "continuar", "voltar"] { set_visible(id, sim); }
    set_enabled("continuar", sim);
    set_enabled("voltar", sim);
    for id in ["pausa", "jogar", "opcoes", "tema", "moldura", "sair"] { set_enabled(id, !sim); }
    set_var("pausado", sim);
}
