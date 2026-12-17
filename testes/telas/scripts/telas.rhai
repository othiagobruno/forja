// Lista de 80 itens com molde, abas, campo de nome e tela de pausa por cima (pausa do mundo).
fn on_start() {
    let itens = [];
    for i in 0..80 { itens.push(#{ nome: "Item " + (i + 1), preco: (i + 1) * 10 }); }
    set_list("lista", itens);
    set_visible("pausa", false);
    ui_to("pausa", #{ alpha: 0.0, scale: 0.8 }, 0.0);
}

fn on_update(dt) {
    let t = list_tapped("lista");
    if t >= 0 {
        set_var("tocado", t);
        if get_var("primeiro", -1) < 0 { set_var("primeiro", t); }
        else if get_var("segundo", -1) < 0 { set_var("segundo", t); }
        if just_pressed("comprar") { set_var("comprado", t); }
    }
    if pressed("atras") { set_var("atras", true); }
    if field_done("campo") {
        set_var("nome", field_text("campo"));
        set_text("saudacao", "Olá, " + field_text("campo"));
    }
    set_var("aba", tab("abas"));
    if just_pressed("pausar") {
        // O mundo para; a tela de pausa e este script continuam.
        set_time_scale(0.0);
        set_var("t_pausa", time());
        set_visible("pausa", true);
        ui_to("pausa", #{ alpha: 1.0, scale: 1.0 }, 0.3, "back");
    }
    if just_pressed("voltar") {
        set_var("dt_pausado", dt);
        set_var("t_volta", time());
        set_visible("pausa", false);
        set_time_scale(1.0);
        set_var("voltou", true);
    }
}
