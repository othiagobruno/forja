// Tela de carregar: baixa o pacote da fase 2, mostra o progresso e abre a fase quando chega.
fn on_start() {
    set_var("inicio", pack_state("inicio").state);
    set_var("antes", pack_state("fase2").state);
}
fn on_update(dt) {
    if !get_var("pediu", false) && time() > 0.1 {
        set_var("pediu", true);
        pack_load("fase2");
    }
    let p = pack_state("fase2");
    if p.state == "downloading" { set_var("progresso", p.progress); set_var("baixando", true); }
    set_text("texto", "fase 2: " + p.state + " " + (p.progress * 100.0).to_int() + "%");
}
fn on_pack(nome, estado) {
    set_var("fim_" + nome, estado);
    if estado == "ready" {
        load_scene("level2");
    } else {
        set_var("erro", pack_state(nome).error);
        set_text("texto", "nao deu para baixar: " + pack_state(nome).error);
    }
}
